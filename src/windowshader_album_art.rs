//! Track-scoped album artwork. Network and image decoding stay off the GL thread.
use crate::display_overlay::OpenGlOverlay;
use crate::manage_lyrics::LyricsTrackMetadata;
use image::{ImageReader, RgbaImage};
use reqwest::{blocking::Client, StatusCode, Url};
use crate::manage_lyrics::music_recording_lookup::{
    artwork_client, back_off, cache_path, confirmed_youtube_release, has_artwork_lookup_metadata, read_limited, read_release_decision, remember, requires_youtube_confirmation, reserve, search_original, CoverRelease,
};
use std::{
    fs,
    io::{Cursor, Read},
    path::PathBuf,
    sync::{mpsc, Mutex},
    time::{Duration, Instant},
};

const SETTLE: Duration = Duration::from_millis(700);
static COVER_ARCHIVE: Mutex<Option<Instant>> = Mutex::new(None);

thread_local! {
    static POINTER: std::cell::Cell<Option<(f64, f64)>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn set_pointer(position: Option<(f64, f64)>) {
    POINTER.with(|slot| slot.set(position));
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
    overlay: Option<OpenGlOverlay>,
}

impl WindowAlbumArt {
    pub(crate) fn draw(&mut self, track: Option<&LyricsTrackMetadata>, width: u32, height: u32) {
        let track = track.filter(|track| track.playing && has_artwork_lookup_metadata(track));
        if !self.started || self.track.as_ref() != track {
            if track.is_none() {
                info("Waiting for playing track metadata from the lyrics manager.");
            }
            *self = Self {
                started: true,
                track: track.cloned(),
                ..Self::default()
            };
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
                        width, height, pixels: image.into_raw(), lyrics_navigation_width: 0,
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

fn decode(bytes: Vec<u8>, tier: u16) -> Option<RgbaImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    Some(reader.decode().ok()?.thumbnail(tier.into(), tier.into()).to_rgba8())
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

fn source_image(client: &Client, source: &str, tier: u16) -> Result<RgbaImage, String> {
    if let Some(path) = local_path(source) { return read_local_image(&path, tier) }
    let url = Url::parse(source).map_err(|_| "Artwork URL is invalid.")?;
    if !matches!(url.scheme(), "https" | "http") {
        return Err(format!("Unsupported artwork URL scheme: {}.", url.scheme()));
    }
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

fn resolve(track: &LyricsTrackMetadata, tier: u16, sender: &mpsc::Sender<Artwork>) {
    let Ok(client) = artwork_client() else { return };
    let key = (&track.artist, &track.title, track.duration_ms);
    let decision = cache_path(("original-release-v2", key, &track.album), 0, "txt");
    info(&format!("Resolving artwork for '{}' by '{}' (album '{}', {tier}px, player artwork {}).",
        track.title, track.artist, track.album, if track.art_url.is_some() { "present" } else { "absent" }));
    let youtube = requires_youtube_confirmation(track);
    let confirmed = if youtube {
        let Some(release) = confirmed_youtube_release(&client, track) else {
            info("YouTube artwork withheld because the recording could not be confirmed.");
            return;
        };
        Some(release)
    } else { None };
    let choice = if youtube { None } else { read_release_decision(decision.as_ref()) };
    let cached_release = confirmed.or_else(|| choice.as_deref().filter(|value| !value.is_empty()).map(|value| {
        serde_json::from_str::<CoverRelease>(value).unwrap_or_else(|_| CoverRelease {
            id: value.to_owned(), album: None, year: None,
        })
    }));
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
            match source_image(&client, url, tier) {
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
    if let Some((source, image)) = fallback {
        info(&format!("Using {source} artwork while checking for the original release."));
        if sender.send(Artwork { image, album: Some(track.album.clone()), year: None }).is_err() { return }
    } else {
        info("No usable player or local album-folder artwork.");
    }
    let release = if youtube {
        let Some(release) = cached_release else { return };
        release
    } else {
        match choice {
            Some(id) if id.is_empty() => {
                info("No confident original release in the recent lookup cache.");
                return;
            }
            Some(_) => match cached_release { Some(release) => release, None => return },
            None => match search_original(&client, track) {
                Some(Some(release)) => {
                    if let (Some(path), Ok(value)) = (&decision, serde_json::to_string(&release)) {
                        remember(path, &value);
                    }
                    release
                }
                Some(None) => {
                    info("MusicBrainz did not identify a confident original release.");
                    if let Some(path) = &decision { remember(path, ""); }
                    return;
                }
                None => return,
            },
        }
    };
    let id = &release.id;
    if id.len() != 36 || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') { return }
    let path = cache_path(("cover", id), tier, "png");
    if let Some(image) = cached(&path, tier) {
        let _ = sender.send(Artwork { image, album: release.album, year: release.year });
        return;
    }
    if !reserve(&COVER_ARCHIVE) {
        info("Cover Art Archive lookup skipped during cooldown.");
        return;
    }
    let url = format!("https://coverartarchive.org/release/{id}/front-{tier}");
    let response = match client.get(url).send() {
        Ok(response) => response,
        Err(error) => {
            info(&format!("Cover Art Archive request failed: {}", error.without_url()));
            return;
        }
    };
    info(&format!("Cover Art Archive returned HTTP {} for {id}.", response.status()));
    if matches!(response.status(), StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE) {
        back_off(&COVER_ARCHIVE, &response);
        return;
    }
    if response.status() == StatusCode::NOT_FOUND {
        if !youtube {
            if let Some(path) = &decision { remember(path, ""); }
        }
        return;
    }
    if let Some(image) = response.error_for_status().ok().and_then(read_limited).and_then(|data| decode(data, tier)) {
        save(&path, &image);
        let _ = sender.send(Artwork { image, album: release.album, year: release.year });
    } else {
        info("Cover Art Archive artwork could not be downloaded or decoded.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
