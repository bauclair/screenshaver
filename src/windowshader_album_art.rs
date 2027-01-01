//! Track-scoped album artwork. Network and image decoding stay off the GL thread.
use crate::display_overlay::OpenGlOverlay;
use crate::manage_lyrics::LyricsTrackMetadata;
use image::{ImageReader, RgbaImage};
use reqwest::{blocking::Client, StatusCode, Url};
use serde::{Deserialize, Serialize};
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    io::{Cursor, Read},
    path::PathBuf,
    sync::{mpsc, Mutex},
    time::{Duration, Instant},
};

mod embedded;

const MAX_DOWNLOAD: u64 = 8 * 1024 * 1024;
const SETTLE: Duration = Duration::from_millis(700);
const NEGATIVE_CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
static MUSICBRAINZ: Mutex<Option<Instant>> = Mutex::new(None);
static COVER_ARCHIVE: Mutex<Option<Instant>> = Mutex::new(None);

thread_local! {
    static POINTER: std::cell::Cell<Option<(f64, f64)>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn set_pointer(position: Option<(f64, f64)>) {
    POINTER.with(|slot| slot.set(position));
}

#[derive(Deserialize, Serialize)]
struct CoverRelease {
    id: String,
    album: Option<String>,
    year: Option<String>,
}

struct Artwork {
    image: RgbaImage,
    album: Option<String>,
    year: Option<String>,
}

#[derive(Default)]
pub(crate) struct WindowAlbumArt {
    started: bool,
    track: Option<LyricsTrackMetadata>,
    requested: u16,
    size_candidate: Option<(u16, Instant)>,
    incoming: Option<mpsc::Receiver<Artwork>>,
    album: Option<String>,
    year: Option<String>,
    tooltip: Option<((u32, u32), Vec<OpenGlOverlay>)>,
    // Separate from artwork: the provider hover must work even without a cover.
    lyrics_tooltip: Option<((u32, u32), String, Option<OpenGlOverlay>)>,
    overlay: Option<OpenGlOverlay>,
}

impl WindowAlbumArt {
    pub(crate) fn draw(&mut self, track: Option<&LyricsTrackMetadata>, width: u32, height: u32) {
        let track = track.filter(|track| track.playing && has_artwork_lookup_metadata(track));
        if !self.started || self.track.as_ref() != track {
            if track.is_none() {
                info("Waiting for playing track metadata from the lyrics manager.");
            }
            *self = Self { started: true, track: track.cloned(), ..Self::default() };
        }
        let Some(track) = track else { return };
        if width == 0 || height == 0 { return }

        // Render dimensions are already physical drawable pixels.
        let side = artwork_display_side(width.min(height));
        let tier = thumbnail_tier(side);
        if !self.size_candidate.is_some_and(|(candidate, _)| candidate == tier) {
            self.size_candidate = Some((tier, Instant::now()));
        }
        if let Some(incoming) = self.incoming.as_ref() {
            while let Ok(Artwork { image, album, year }) = incoming.try_recv() {
                use crate::parse_subtitle_placement::*;
                let (width, height) = image.dimensions();
                match OpenGlOverlay::new_from_constructed(
                    crate::construct_text_overlay::ConstructedTextOverlay {
                        width, height, pixels: image.into_raw(), lyrics_navigation_width: 0, lyrics_credits: None,
                    },
                    SubtitlePlacement { horizontal: SubtitleHorizontalPosition::Left, vertical: SubtitleVerticalPosition::Top },
                ) {
                    Ok(overlay) => {
                        self.overlay = Some(overlay);
                        self.album = album;
                        self.year = year;
                        self.tooltip = None;
                        info(&format!("Uploaded {width}x{height} artwork to the Windowshader overlay."));
                    }
                    Err(error) => info(&format!("Unable to create the Windowshader overlay: {error}")),
                }
            }
        }
        if tier > self.requested && self.size_candidate.is_some_and(|(_, since)| since.elapsed() >= SETTLE) {
            let (sender, receiver) = mpsc::channel();
            let track = track.clone();
            self.requested = tier;
            if std::thread::Builder::new().name("screenshaver-album-art".into())
                .spawn(move || resolve(&track, tier, &sender)).is_ok()
            {
                self.incoming = Some(receiver);
            }
        }
        let Some(bounds) = self.overlay.as_ref()
            .and_then(|overlay| overlay.display_scaled_top_left(width, height, side))
        else { return };
        if POINTER.with(|slot| slot.get()).is_some_and(|position| within_artwork(bounds, position)) {
            self.draw_tooltip(track, width, height, bounds);
        }
    }

    /// Draw an informational tooltip above the actual lyrics panel. All
    /// windowshader backends already publish pointer coordinates through set_pointer.
    /// Use the selected, presented provider, never the independent vocal gate.
    pub(crate) fn draw_lyrics_provider(
        &mut self, source: Option<&str>,
        bounds: &crate::manage_lyrics::presentation::PanelBounds,
        width: u32, height: u32,
    ) {
        let Some(source) = source.filter(|s| !s.trim().is_empty()) else {
            self.lyrics_tooltip = None;
            return;
        };
        if bounds.width != width || bounds.surface_height != height { return; }
        let Some(pointer) = POINTER.with(|slot| slot.get()).filter(|&(x,y)| bounds.contains(x,y)) else { return };
        let size = (width, height);
        if self.lyrics_tooltip.as_ref().is_none_or(|(old_size, old_source, _)| *old_size != size || old_source.as_str() != source) {
            use crate::parse_subtitle_placement::*;
            let provider = lyrics_provider_name(source);
            let label = crate::manage_localization::runtime_text_with_params(
                "windowshader.lyrics.provider", &[("value", provider.as_str())]);
            // Cache failed constructions too, so a very small window cannot
            // trigger font loading or GL allocation on every frame.
            let row = OpenGlOverlay::new_message(&label, SubtitlePlacement {
                horizontal: SubtitleHorizontalPosition::Left,
                vertical: SubtitleVerticalPosition::Top,
            }, width, height).ok();
            self.lyrics_tooltip = Some((size, source.to_owned(), row));
        }
        let Some((_, _, Some(row))) = self.lyrics_tooltip.as_ref() else { return };
        if let Some((left, top)) = lyrics_tooltip_position(bounds, pointer, row.tooltip_row_height()) {
            row.display_tooltip_row(width, height, left, top);
        }
    }

    fn draw_tooltip(&mut self, track: &LyricsTrackMetadata, width: u32, height: u32, bounds: [f32; 4]) {
        if self.tooltip.as_ref().is_none_or(|(size, _)| *size != (width, height)) {
            use crate::parse_subtitle_placement::*;
            let fields = [
                ("windowshader.artwork.artist", Some(track.artist.as_str())),
                ("windowshader.artwork.album", self.album.as_deref()),
                ("windowshader.artwork.track", Some(track.title.as_str())),
                ("windowshader.artwork.year", self.year.as_deref()),
            ];
            let rows = fields.into_iter()
                .filter_map(|(key, value)| {
                    let value = value?.trim();
                    if value.is_empty() { return None; }
                    let label = crate::manage_localization::runtime_text_with_params(key, &[("value", value)]);
                    OpenGlOverlay::new_message(&label, SubtitlePlacement {
                        horizontal: SubtitleHorizontalPosition::Left,
                        vertical: SubtitleVerticalPosition::Top,
                    }, width, height).ok()
                })
                .collect();
            self.tooltip = Some(((width, height), rows));
        }
        let Some((_, rows)) = self.tooltip.as_ref() else { return };
        let [x, y, art_width, art_height] = bounds;
        let total: f32 = rows.iter().map(OpenGlOverlay::tooltip_row_height).sum();
        let below = y + art_height + 6.0;
        let (left, mut top) = if below + total <= height as f32 {
            (x, below)
        } else {
            (x + art_width + 6.0, y)
        };
        for row in rows {
            if top + row.tooltip_row_height() > height as f32 { break }
            row.display_tooltip_row(width, height, left, top);
            top += row.tooltip_row_height();
        }
    }
}

// Keep provider branding distinct from the acquisition route (Dux cache
// or LRCMUX). The source name is bounded, plain text, never interpreted as markup.
fn lyrics_provider_name(source: &str) -> String {
    fn provider_id(id: &str) -> &str {
        match id {
            "lrclib" => "LRCLIB",
            "betterlyrics" | "better_lyrics" => "Better Lyrics",
            "unison" => "Unison",
            "lyricsplus" => "LyricsPlus",
            "kugou" => "KuGou",
            "deezer" => "Deezer",
            "youtubemusic" | "youtube_music" => "YouTube Music",
            _ => id,
        }
    }
    let label = match source {
        "Local LRC" => crate::manage_localization::runtime_text("lyrics.local_source"),
        "Local TTML" => crate::manage_localization::runtime_text("lyrics.local_ttml_source"),
        _ => {
            if let Some(id) = source.strip_prefix("Dux/") {
                format!("Dux Shell / {}", provider_id(id))
            } else if let Some(id) = source.strip_prefix("LRCMUX/") {
                format!("LRCMUX / {}", provider_id(id))
            } else {
                source.to_owned()
            }
        }
    };
    label.chars().filter(|c| !c.is_control()).take(96).collect()
}

fn lyrics_tooltip_position(
    bounds: &crate::manage_lyrics::presentation::PanelBounds,
    pointer: (f64, f64), row_height: f32,
) -> Option<(f32, f32)> {
    if !bounds.contains(pointer.0, pointer.1) || !row_height.is_finite() || row_height <= 0.0 {
        return None;
    }
    let panel_top = bounds.surface_height.saturating_sub(bounds.panel_height) as f32;
    let top = panel_top - row_height - 6.0;
    // No overlap with lyrics, progress bar or mandatory linked credits.
    (top >= 0.0).then_some((pointer.0 as f32, top))
}

fn has_artwork_lookup_metadata(track: &LyricsTrackMetadata) -> bool {
    let artist = track.artist.trim();
    // Some players publish a commercial title and duration without an artist.
    !track.title.trim().is_empty()
        && !artist.is_empty()
        && !artist.eq_ignore_ascii_case("[unknown]")
        && !track.media_url.as_deref().is_some_and(|url| url.starts_with("spotify:ad:"))
}

fn within_artwork([left, top, width, height]: [f32; 4], (x, y): (f64, f64)) -> bool {
    x >= f64::from(left) && x < f64::from(left + width)
        && y >= f64::from(top) && y < f64::from(top + height)
}

fn info(message: &str) {
    crate::logger::information(&crate::locate_paths::runtime_log_path(), &format!("[ALBUM ART] {message}"));
}

const ARTWORK_DISPLAY_SIDE: u32 = 160;

fn artwork_display_side(short_edge: u32) -> u32 {
    // Match the overlay's margins, reducing the cover only if it cannot fit.
    let margin = 8_u32.min(short_edge / 8);
    ARTWORK_DISPLAY_SIDE.min(short_edge.saturating_sub(2 * margin))
}

fn thumbnail_tier(side: u32) -> u16 {
    if side > 250 { 500 } else { 250 }
}

fn cache_path(key: impl Hash, tier: u16, extension: &str) -> Option<PathBuf> {
    let dir = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?
        .join("screenshaver/album-art");
    let mut hash = DefaultHasher::new();
    key.hash(&mut hash);
    Some(dir.join(format!("{:016x}-{tier}.{extension}", hash.finish())))
}

fn decode(bytes: Vec<u8>, tier: u16) -> Option<RgbaImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    Some(reader.decode().ok()?.thumbnail(tier.into(), tier.into()).to_rgba8())
}

fn read_limited(reader: impl Read) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(MAX_DOWNLOAD + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= MAX_DOWNLOAD).then_some(bytes)
}

fn cached(path: &Option<PathBuf>, tier: u16) -> Option<RgbaImage> {
    decode(read_limited(fs::File::open(path.as_ref()?).ok()?)?, tier)
}

fn save(path: &Option<PathBuf>, image: &RgbaImage) {
    if let Some(path) = path {
        if let Some(parent) = path.parent() {
            if fs::create_dir_all(parent).is_ok() {
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
                let temporary = path.with_extension(format!("{}-{stamp}.tmp", std::process::id()));
                if image.save_with_format(&temporary, image::ImageFormat::Png).is_ok() {
                    let _ = fs::rename(&temporary, path);
                }
                let _ = fs::remove_file(temporary);
            }
        }
    }
}

fn local_path(value: &str) -> Option<PathBuf> {
    match Url::parse(value) {
        Ok(url) if url.scheme() == "file" => url.to_file_path().ok(),
        Ok(_) => None,
        Err(_) => {
            let path = PathBuf::from(value);
            path.is_absolute().then_some(path)
        }
    }
}

fn read_local_image(path: &std::path::Path, tier: u16) -> Result<RgbaImage, String> {
    let metadata = path.metadata().map_err(|error| format!("opening local artwork: {error}"))?;
    if !metadata.is_file() { return Err("Local artwork is not a regular file.".into()) }
    let file = fs::File::open(path).map_err(|error| format!("opening local artwork: {error}"))?;
    let bytes = read_limited(file).ok_or("Could not read local artwork within the byte limit.")?;
    decode_source(bytes, tier)
}

fn decode_source(bytes: Vec<u8>, tier: u16) -> Result<RgbaImage, String> {
    let format = image::guess_format(&bytes).map_err(|error| format!("image format: {error}"))?;
    decode(bytes, tier).ok_or_else(|| format!("{format:?} image could not be decoded within the supported dimension and memory limits."))
}

fn source_image(client: Option<&Client>, source: &str, tier: u16) -> Result<RgbaImage, String> {
    if let Some(path) = local_path(source) { return read_local_image(&path, tier) }
    let url = Url::parse(source).map_err(|_| "Artwork URL is invalid.")?;
    if !matches!(url.scheme(), "https" | "http") {
        return Err(format!("Unsupported artwork URL scheme: {}.", url.scheme()));
    }
    let client = client.ok_or("Artwork HTTP client unavailable.")?;
    let response = client.get(url).send()
        .map_err(|error| format!("Artwork download failed: {}", error.without_url()))?;
    if !response.status().is_success() {
        return Err(format!("Artwork server returned HTTP {}.", response.status()));
    }
    let bytes = read_limited(response).ok_or("Could not read downloaded artwork within the byte limit.")?;
    decode_source(bytes, tier)
}

fn album_folder_art(track: &LyricsTrackMetadata, tier: u16) -> Option<RgbaImage> {
    let media = local_path(track.media_url.as_deref()?)?;
    let directory = media.parent()?;
    for name in ["cover", "folder", "front"] {
        for extension in ["jpg", "jpeg", "png", "webp", "bmp"] {
            let path = directory.join(format!("{name}.{extension}"));
            if let Ok(image) = read_local_image(&path, tier) { return Some(image) }
        }
    }
    None
}

/// The media URL must be an exact local file. Never follow remote URLs or
/// interpret untrusted MPRIS metadata as a command or a search path.
fn embedded_media_path(source: &str) -> Option<PathBuf> {
    match Url::parse(source) {
        Ok(url) if url.scheme() == "file" && url.query().is_none() && url.fragment().is_none() => {
            url.to_file_path().ok().filter(|path| path.is_absolute() && path.file_name().is_some())
        }
        Ok(_) => None,
        Err(_) => {
            let path = PathBuf::from(source);
            (path.is_absolute() && path.file_name().is_some()).then_some(path)
        }
    }
}

fn embedded_stamp(metadata: &fs::Metadata) -> (u64, u64, u64, i64, i64, i64, i64) {
    use std::os::unix::fs::MetadataExt;
    (metadata.dev(), metadata.ino(), metadata.len(), metadata.mtime(), metadata.mtime_nsec(),
        metadata.ctime(), metadata.ctime_nsec())
}

fn embedded_album_art(track: &LyricsTrackMetadata, tier: u16) -> Option<Artwork> {
    use std::os::unix::fs::OpenOptionsExt;
    let path = embedded_media_path(track.media_url.as_deref()?)?;
    // The nonblocking open and fstat prevent special files (FIFOs, devices)
    // from turning a metadata fallback into a blocking read. Refuse final
    // symlinks; intermediate library directories may themselves be links.
    let mut file = fs::OpenOptions::new().read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(&path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() { return None }
    let stamp = embedded_stamp(&metadata);
    let cache = cache_path(("embedded-front-v1", &path, stamp), tier, "png");
    let image = if let Some(image) = cached(&cache, tier) {
        info("Using cached embedded album artwork as a last resort.");
        image
    } else {
        let Some(image) = embedded::extract(&mut file, MAX_DOWNLOAD as usize, |bytes| {
            decode(bytes.to_vec(), tier)
        }) else {
            info("No supported embedded front-cover artwork in the local media file.");
            return None;
        };
        // Don't cache an image if the track was retagged while it was being read.
        if embedded_stamp(&file.metadata().ok()?) != stamp { return None }
        save(&cache, &image);
        info("Using embedded album artwork as a last resort.");
        image
    };
    if embedded_stamp(&file.metadata().ok()?) != stamp { return None }
    Some(Artwork { image, album: Some(track.album.clone()), year: None })
}

fn reserve(gate: &Mutex<Option<Instant>>) -> bool {
    let Ok(mut next) = gate.lock() else { return false };
    if next.is_some_and(|time| Instant::now() < time) { return false }
    *next = Some(Instant::now() + Duration::from_millis(1100));
    true
}

fn back_off(gate: &Mutex<Option<Instant>>, response: &reqwest::blocking::Response) {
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
fn search_original(client: &Client, track: &LyricsTrackMetadata) -> Option<Option<CoverRelease>> {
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

fn remember(path: &PathBuf, id: &str) {
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_ok() { let _ = fs::write(path, id); }
    }
}

fn resolve_original_cover(
    client: &Client,
    track: &LyricsTrackMetadata,
    tier: u16,
    decision: &Option<PathBuf>,
    choice: Option<String>,
    cached_release: Option<CoverRelease>,
) -> Option<Artwork> {
    let release = match choice {
        Some(id) if id.is_empty() => {
            info("No confident original release in the recent lookup cache.");
            return None;
        }
        Some(_) => cached_release?,
        None => match search_original(client, track) {
            Some(Some(release)) => {
                if let (Some(path), Ok(value)) = (decision, serde_json::to_string(&release)) {
                    remember(path, &value);
                }
                release
            }
            Some(None) => {
                info("MusicBrainz did not identify a confident original release.");
                if let Some(path) = decision { remember(path, ""); }
                return None;
            }
            None => return None,
        },
    };
    let id = &release.id;
    if id.len() != 36 || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') { return None }
    let path = cache_path(("cover", id), tier, "png");
    if let Some(image) = cached(&path, tier) {
        return Some(Artwork { image, album: release.album, year: release.year });
    }
    if !reserve(&COVER_ARCHIVE) {
        info("Cover Art Archive lookup skipped during cooldown.");
        return None;
    }
    let url = format!("https://coverartarchive.org/release/{id}/front-{tier}");
    let response = match client.get(url).send() {
        Ok(response) => response,
        Err(error) => {
            info(&format!("Cover Art Archive request failed: {}", error.without_url()));
            return None;
        }
    };
    info(&format!("Cover Art Archive returned HTTP {} for {id}.", response.status()));
    if matches!(response.status(), StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE) {
        back_off(&COVER_ARCHIVE, &response);
        return None;
    }
    if response.status() == StatusCode::NOT_FOUND {
        if let Some(path) = decision { remember(path, ""); }
        return None;
    }
    if let Some(image) = response.error_for_status().ok().and_then(read_limited).and_then(|data| decode(data, tier)) {
        save(&path, &image);
        Some(Artwork { image, album: release.album, year: release.year })
    } else {
        info("Cover Art Archive artwork could not be downloaded or decoded.");
        None
    }
}

/// Resolve the final image only once. A front cover extracted from an audio
/// file is accepted only if neither earlier provisional artwork nor the
/// final original-release lookup succeeded.
fn final_artwork(
    had_fallback: bool,
    original: Option<Artwork>,
    embedded: impl FnOnce() -> Option<Artwork>,
) -> Option<Artwork> {
    original.or_else(|| if had_fallback { None } else { embedded() })
}

fn resolve(track: &LyricsTrackMetadata, tier: u16, sender: &mpsc::Sender<Artwork>) {
    let client = Client::builder().user_agent(concat!(
        "Screenshaver/", env!("CARGO_PKG_VERSION"), " ( https://github.com/bauclair/screenshaver )"
    )).timeout(Duration::from_secs(5)).build().ok();
    let key = (&track.artist, &track.title, track.duration_ms);
    let decision = cache_path(("original-release-v2", key, &track.album), 0, "txt");
    info(&format!("Resolving artwork for '{}' by '{}' (album '{}', {tier}px, player artwork {}).",
        track.title, track.artist, track.album, if track.art_url.is_some() { "present" } else { "absent" }));
    let choice = decision.as_ref().and_then(|path| {
        let value = fs::read_to_string(path).ok()?;
        if value.is_empty() && path.metadata().ok()?.modified().ok()?.elapsed().ok()? > NEGATIVE_CACHE_TTL {
            return None;
        }
        Some(value)
    });
    let cached_release = choice.as_deref().filter(|value| !value.is_empty()).map(|value| {
        serde_json::from_str::<CoverRelease>(value).unwrap_or_else(|_| CoverRelease {
            id: value.to_owned(), album: None, year: None,
        })
    });
    if let Some(release) = cached_release.as_ref() {
        if let Some(image) = cached(&cache_path(("cover", &release.id), 500, "png"), tier)
            .or_else(|| cached(&cache_path(("cover", &release.id), tier, "png"), tier)) {
            info("Using cached original release artwork.");
            let _ = sender.send(Artwork { image, album: release.album.clone(), year: release.year.clone() });
            return;
        }
    }
    let player_image = track.art_url.as_deref().and_then(|url| {
        let path = cache_path(("player", url), tier, "png");
        cached(&path, tier).or_else(|| {
            match source_image(client.as_ref(), url, tier) {
                Ok(image) => {
                    save(&path, &image);
                    Some(image)
                }
                Err(error) => {
                    info(&format!("Player artwork unavailable: {error}"));
                    None
                }
            }
        })
    });
    let fallback = player_image.map(|image| ("player", image))
        .or_else(|| album_folder_art(track, tier).map(|image| ("album folder", image)));
    let had_fallback = fallback.is_some();
    if let Some((source, image)) = fallback {
        info(&format!("Using {source} artwork while checking for the original release."));
        if sender.send(Artwork { image, album: Some(track.album.clone()), year: None }).is_err() { return }
    } else {
        info("No usable player or local album-folder artwork.");
    }

    let original = client.as_ref().and_then(|client| {
        resolve_original_cover(client, track, tier, &decision, choice, cached_release)
    });
    if let Some(artwork) = final_artwork(had_fallback, original, || embedded_album_art(track, tier)) {
        let _ = sender.send(artwork);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_artwork_only_runs_after_all_higher_priority_sources_miss() {
        let sample = || Artwork { image: RgbaImage::new(1, 1), album: None, year: None };
        assert!(final_artwork(false, Some(sample()), || panic!("embedded called despite online hit")).is_some());
        assert!(final_artwork(true, None, || panic!("embedded called despite player/folder hit")).is_none());
        let result = final_artwork(false, None, || Some(sample()));
        assert!(result.is_some());
        assert!(final_artwork(false, None, || None).is_none());
    }

    #[test]
    fn embedded_artwork_only_accepts_exact_local_media_paths() {
        assert_eq!(embedded_media_path("file:///tmp/My%20Album/track.flac"),
            Some(PathBuf::from("/tmp/My Album/track.flac")));
        assert_eq!(embedded_media_path("/tmp/track.mp3"), Some(PathBuf::from("/tmp/track.mp3")));
        for remote in ["https://example.invalid/track.flac", "spotify:track:test",
            "file://remote-host/track.flac", "file:///tmp/track.flac?x=1",
            "file:///tmp/track.flac#x", "track.flac"] {
            assert!(embedded_media_path(remote).is_none(), "{remote}");
        }
    }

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

    #[test]
    fn lyrics_provider_names_identify_the_acquisition_route() {
        assert_eq!(lyrics_provider_name("LRCLIB"), "LRCLIB");
        assert_eq!(lyrics_provider_name("Better Lyrics"), "Better Lyrics");
        assert_eq!(lyrics_provider_name("Dux/lrclib"), "Dux Shell / LRCLIB");
        assert_eq!(lyrics_provider_name("Dux/lyricsplus"), "Dux Shell / LyricsPlus");
        assert_eq!(lyrics_provider_name("Dux/betterlyrics"), "Dux Shell / Better Lyrics");
        assert_eq!(lyrics_provider_name("LRCMUX/deezer"), "LRCMUX / Deezer");
        assert_eq!(lyrics_provider_name("Unison"), "Unison");
    }

    #[test]
    fn lyrics_provider_hover_uses_panel_bounds_and_leaves_room_for_credits() {
        let bounds = crate::manage_lyrics::presentation::PanelBounds {
            width: 640, surface_height: 360, panel_height: 80,
            navigation_width: 32, credits: None,
        };
        assert_eq!(lyrics_tooltip_position(&bounds, (75.0, 280.0), 30.0), Some((75.0, 244.0)));
        assert_eq!(lyrics_tooltip_position(&bounds, (0.0, 359.9), 30.0), Some((0.0, 244.0)));
        assert!(lyrics_tooltip_position(&bounds, (75.0, 279.9), 30.0).is_none());
        assert!(lyrics_tooltip_position(&bounds, (640.0, 300.0), 30.0).is_none());
        assert!(lyrics_tooltip_position(&bounds, (0.0, 360.0), 30.0).is_none());
        assert!(lyrics_tooltip_position(&bounds, (75.0, 300.0), 300.0).is_none());
        assert!(lyrics_tooltip_position(&bounds, (f64::NAN, 300.0), 30.0).is_none());
    }

    #[test]
    fn hover_uses_the_actual_cover_rectangle() {
        let bounds = [8.0, 8.0, 96.0, 64.0];
        assert!(within_artwork(bounds, (8.0, 8.0)));
        assert!(within_artwork(bounds, (103.0, 71.0)));
        assert!(!within_artwork(bounds, (104.0, 71.0)));
        assert!(!within_artwork(bounds, (100.0, 72.0)));
    }

    #[test]
    fn artwork_uses_a_fixed_size_when_it_fits() {
        assert_eq!(artwork_display_side(0), 0);
        assert_eq!(artwork_display_side(150), 134);
        assert_eq!(artwork_display_side(240), 160);
        assert_eq!(artwork_display_side(360), 160);
        assert_eq!(artwork_display_side(208), 160);
        assert_eq!(artwork_display_side(540), 160);
        assert_eq!(artwork_display_side(3000), 160);
    }

    #[test]
    fn artwork_size_uses_available_thumbnail_tiers() {
        assert_eq!(thumbnail_tier(112), 250);
        assert_eq!(thumbnail_tier(250), 250);
        assert_eq!(thumbnail_tier(251), 500);
    }
}
