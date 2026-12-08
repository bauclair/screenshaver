//! Recording confirmation and release lookup shared by playback and artwork.
use super::LyricsTrackMetadata;
use reqwest::{blocking::Client, StatusCode, Url};
use serde::{Deserialize, Serialize};
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    io::Read,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};

fn info(message: &str) {
    crate::logger::information(&crate::locate_paths::runtime_log_path(), &format!("[ALBUM ART] {message}"));
}

const MAX_DOWNLOAD: u64 = 8 * 1024 * 1024;
const NEGATIVE_CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
static YOUTUBE_CONFIRMATION: Mutex<()> = Mutex::new(());
static MUSICBRAINZ: Mutex<Option<Instant>> = Mutex::new(None);

#[derive(Deserialize, Serialize)]
pub(crate) struct CoverRelease {
    pub(crate) id: String,
    pub(crate) album: Option<String>,
    pub(crate) year: Option<String>,
}

pub(crate) fn has_artwork_lookup_metadata(track: &LyricsTrackMetadata) -> bool {
    let artist = track.artist.trim();
    // Some players publish a commercial title and duration without an artist.
    !track.title.trim().is_empty()
        && !artist.is_empty()
        && !artist.eq_ignore_ascii_case("[unknown]")
        && !track.media_url.as_deref().is_some_and(|url| url.starts_with("spotify:ad:"))
}

pub(crate) fn cache_path(key: impl Hash, tier: u16, extension: &str) -> Option<PathBuf> {
    let dir = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?
        .join("screenshaver/album-art");
    let mut hash = DefaultHasher::new();
    key.hash(&mut hash);
    Some(dir.join(format!("{:016x}-{tier}.{extension}", hash.finish())))
}

pub(crate) fn read_limited(reader: impl Read) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(MAX_DOWNLOAD + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= MAX_DOWNLOAD).then_some(bytes)
}

pub(crate) fn reserve(gate: &Mutex<Option<Instant>>) -> bool {
    let Ok(mut next) = gate.lock() else { return false };
    if next.is_some_and(|time| Instant::now() < time) { return false }
    *next = Some(Instant::now() + Duration::from_millis(1100));
    true
}

pub(crate) fn back_off(gate: &Mutex<Option<Instant>>, response: &reqwest::blocking::Response) {
    let delay = response.headers().get("retry-after").and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok()).unwrap_or(60).max(60);
    if let Ok(mut next) = gate.lock() {
        *next = Some(Instant::now() + Duration::from_secs(delay.min(86_400)));
    }
}

#[derive(Deserialize)]
struct Search { recordings: Vec<Recording> }
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Recording {
    title: String,
    length: Option<u64>,
    #[serde(default)]
    artist_credit: Vec<Credit>,
    #[serde(default)]
    releases: Vec<Release>,
}
#[derive(Deserialize)]
struct Credit { name: String, #[serde(default)] joinphrase: String }
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Release { id: String, title: Option<String>, date: Option<String>, release_group: Option<ReleaseGroup> }
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct ReleaseGroup {
    primary_type: Option<String>,
    first_release_date: Option<String>,
    #[serde(default)]
    secondary_types: Vec<String>,
}

fn original_release(search: Search, track: &LyricsTrackMetadata) -> Option<CoverRelease> {
    let equivalent = |a: &str, b: &str| a.trim().to_lowercase() == b.trim().to_lowercase();
    let album_matches = |recording: &Recording| {
        !track.album.trim().is_empty() && recording.releases.iter().any(|release| {
            release.title.as_deref().is_some_and(|title| equivalent(title, &track.album))
        })
    };
    let matches: Vec<_> = search.recordings.into_iter().filter(|recording| {
        let artist: String = recording.artist_credit.iter()
            .map(|credit| format!("{}{}", credit.name, credit.joinphrase)).collect();
        equivalent(&recording.title, &track.title) && equivalent(&artist, &track.artist)
            && match recording.length {
                Some(length) if track.duration_ms > 0 => length.abs_diff(track.duration_ms) <= 4000,
                _ => album_matches(recording),
            }
    }).collect();
    let recording = match matches.as_slice() {
        [only] => only,
        _ => {
            let mut exact_album = matches.iter().filter(|recording| album_matches(recording));
            let selected = exact_album.next()?;
            if exact_album.next().is_some() { return None }
            selected
        }
    };
    recording.releases.iter()
        .filter_map(|release| {
            let group = release.release_group.as_ref()?;
            if !group.secondary_types.is_empty() { return None }
            let rank = match group.primary_type.as_deref()? { "Album" => 0, "Single" => 1, _ => return None };
            let date = release.date.as_deref()?;
            let group_date = group.first_release_date.as_deref().unwrap_or(date);
            Some(((rank, group_date, date, release.id.as_str()), release))
        })
        .min_by(|(a, _), (b, _)| a.cmp(b))
        .map(|((_, _, date, _), release)| CoverRelease {
            id: release.id.clone(),
            album: release.title.clone(),
            year: date.get(..4).filter(|year| year.bytes().all(|byte| byte.is_ascii_digit())).map(str::to_owned),
        })
}

// None means a transient failure. Some(None) means no confident match.
pub(crate) fn search_original(client: &Client, track: &LyricsTrackMetadata) -> Option<Option<CoverRelease>> {
    if track.duration_ms == 0 && track.album.trim().is_empty() { return Some(None) }
    if !reserve(&MUSICBRAINZ) {
        info("MusicBrainz lookup skipped during cooldown.");
        return None;
    }
    let escape = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
    let query = format!(r#"recording:"{}" AND artist:"{}""#, escape(&track.title), escape(&track.artist));
    let response = client.get("https://musicbrainz.org/ws/2/recording")
        .query(&[("query", query.as_str()), ("fmt", "json"), ("limit", "12")]).send()
        .map_err(|error| info(&format!("MusicBrainz request failed: {}", error.without_url()))).ok()?;
    info(&format!("MusicBrainz returned HTTP {}.", response.status()));
    if matches!(response.status(), StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE) {
        back_off(&MUSICBRAINZ, &response);
        return None;
    }
    let response = response.error_for_status().ok()?;
    let search = serde_json::from_slice(&read_limited(response)?)
        .map_err(|error| info(&format!("Unable to read MusicBrainz response: {error}"))).ok()?;
    Some(original_release(search, track))
}

pub(crate) fn remember(path: &PathBuf, id: &str) {
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_ok() { let _ = fs::write(path, id); }
    }
}

pub(crate) fn read_release_decision(path: Option<&PathBuf>) -> Option<String> {
    path.and_then(|path| {
        let value = fs::read_to_string(path).ok()?;
        if value.is_empty() && path.metadata().ok()?.modified().ok()?.elapsed().ok()? > NEGATIVE_CACHE_TTL {
            return None;
        }
        Some(value)
    })
}

pub(crate) fn artwork_client() -> Result<Client, reqwest::Error> {
    Client::builder().user_agent(concat!(
        "Screenshaver/", env!("CARGO_PKG_VERSION"), " ( https://github.com/bauclair/screenshaver )"
    )).timeout(Duration::from_secs(5)).build()
}

pub(crate) fn requires_youtube_confirmation(track: &LyricsTrackMetadata) -> bool {
    track.album.trim().is_empty()
        && [track.media_url.as_deref(), track.art_url.as_deref()].into_iter().flatten().any(|url| {
            let Ok(url) = Url::parse(url) else { return false };
            if !matches!(url.scheme(), "http" | "https") { return false }
            url.host_str().is_some_and(|host| {
                ["youtube.com", "youtu.be", "youtube-nocookie.com", "ytimg.com", "googlevideo.com"]
                    .iter().any(|&domain| host == domain || host.strip_suffix(domain).is_some_and(|prefix| prefix.ends_with('.')))
            })
        })
}

pub(crate) fn confirmed_youtube_release(client: &Client, track: &LyricsTrackMetadata) -> Option<CoverRelease> {
    if !has_artwork_lookup_metadata(track) { return None }
    // Lyrics and artwork use the same decision. A missing cover does not
    // invalidate a confirmed recording.
    let _guard = YOUTUBE_CONFIRMATION.lock().ok()?;
    let path = cache_path(("youtube-recording-v1", &track.artist, &track.title, track.duration_ms), 0, "txt");
    if let Some(value) = read_release_decision(path.as_ref()) {
        return serde_json::from_str(&value).ok();
    }
    match search_original(client, track)? {
        Some(release) => {
            if let (Some(path), Ok(value)) = (&path, serde_json::to_string(&release)) {
                remember(path, &value);
            }
            Some(release)
        }
        None => {
            if let Some(path) = &path { remember(path, ""); }
            None
        }
    }
}

pub(crate) fn allows_lyric_lookup(track: &LyricsTrackMetadata) -> bool {
    if !requires_youtube_confirmation(track) { return true }
    let Ok(client) = artwork_client() else { return false };
    confirmed_youtube_release(&client, track).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_album_precedes_earlier_single_and_compilation() {
        let search = serde_json::from_str(r#"{"recordings":[{
          "title":"Song","length":180000,"artist-credit":[{"name":"Band"}],
          "releases":[
            {"id":"hits","date":"1990","release-group":{"primary-type":"Album","secondary-types":["Compilation"]}},
            {"id":"single","date":"1991","release-group":{"primary-type":"Single"}},
            {"id":"reissue","date":"2010","release-group":{"primary-type":"Album","first-release-date":"1992"}},
            {"id":"original","title":"Original Album","date":"1992","release-group":{"primary-type":"Album","first-release-date":"1992"}}
          ]}]}"#).unwrap();
        let mut track = LyricsTrackMetadata {
            title: "Song".into(), artist: "Band".into(), album: "Hits".into(),
            duration_ms: 180000, playing: true, art_url: None, media_url: None,
        };
        let selected = original_release(search, &track).unwrap();
        assert_eq!(selected.id, "original");
        assert_eq!(selected.album.as_deref(), Some("Original Album"));
        assert_eq!(selected.year.as_deref(), Some("1992"));
        track.duration_ms = 250000;
        let different_recording = serde_json::from_str(
            r#"{"recordings":[{"title":"Song","length":180000,"artist-credit":[{"name":"Band"}]}]}"#
        ).unwrap();
        assert!(original_release(different_recording, &track).is_none());
    }

    #[test]
    fn albumless_youtube_requires_confirmation_from_media_or_art_url() {
        let mut track = LyricsTrackMetadata {
            title: "Medisana Pulse Oximeter - LK89".into(),
            artist: "Buy 2 free shipping".into(),
            album: String::new(),
            duration_ms: 30_000, playing: true, art_url: None,
            media_url: Some("https://www.youtube.com/watch?v=example".into()),
        };
        assert!(requires_youtube_confirmation(&track));
        track.media_url = None;
        track.art_url = Some("https://i.ytimg.com/vi/example/hqdefault.jpg".into());
        assert!(requires_youtube_confirmation(&track));
        track.album = "Music album".into();
        assert!(!requires_youtube_confirmation(&track));
        track.album.clear();
        track.art_url = Some("https://notyoutube.com/cover.jpg".into());
        assert!(!requires_youtube_confirmation(&track));
        track.media_url = Some("spotify:track:example".into());
        assert!(!requires_youtube_confirmation(&track));
    }

    #[test]
    fn artwork_skips_unattributed_tracks_and_explicit_ads() {
        let mut track = LyricsTrackMetadata {
            title: "Car Problems?".into(), artist: " ".into(), album: String::new(),
            duration_ms: 30_000, playing: true, art_url: None, media_url: None,
        };
        assert!(!has_artwork_lookup_metadata(&track));
        track.artist = "[unknown]".into();
        assert!(!has_artwork_lookup_metadata(&track));
        track.artist = "A known artist".into();
        assert!(has_artwork_lookup_metadata(&track));
        track.media_url = Some("spotify:ad:example".into());
        assert!(!has_artwork_lookup_metadata(&track));
    }

}
