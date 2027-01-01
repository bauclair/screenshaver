use std::path::{Path, PathBuf};
use std::process::Command;

use sdl2::pixels::{Color, PixelFormatEnum};
use sdl2::ttf::FontStyle;

pub use crate::fps_monitor::FpsWarningState;

const BASELINE_HEIGHT: f32 = 1080.0;
const MINIMUM_SCALE: f32 = 0.75;
const MAXIMUM_SCALE: f32 = 2.0;
const BASE_FONT_SIZE: f32 = 18.0;
const BASE_HORIZONTAL_PADDING: f32 = 16.0;
const BASE_VERTICAL_PADDING: f32 = 9.0;
const MAXIMUM_WIDTH_RATIO: f32 = 0.80;
const BACKGROUND_RGBA: [u8; 4] = [0, 0, 0, 150];
const TEXT_COLOR: Color = Color::RGBA(245, 245, 245, 255);
const FPS_WARNING_COLOR: Color = Color::RGBA(255, 221, 64, 255);
const FPS_CRITICAL_COLOR: Color = Color::RGBA(255, 72, 72, 255);

#[derive(Debug, Clone, Default)]
pub struct OverlayDescriptor {
    pub shader: Option<String>,
    pub texture: Option<String>,
    pub palette: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ConstructedTextOverlay {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    /// Width of each lyrics navigation end cap; zero for other overlays.
    pub lyrics_navigation_width: u32,
    pub(crate) lyrics_credits: Option<crate::manage_lyrics::presentation::CreditHitboxes>,
}

pub fn construct(
    descriptor: &OverlayDescriptor,
    output_width: u32,
    output_height: u32,
) -> Result<ConstructedTextOverlay, String> {
    construct_with_fps(
        descriptor,
        None,
        output_width,
        output_height,
    )
}

pub fn construct_with_fps(
    descriptor: &OverlayDescriptor,
    rendered_fps: Option<u32>,
    output_width: u32,
    output_height: u32,
) -> Result<ConstructedTextOverlay, String> {
    construct_with_fps_warning(
        descriptor,
        rendered_fps,
        FpsWarningState::Normal,
        output_width,
        output_height,
    )
}

pub fn construct_with_fps_warning(
    descriptor: &OverlayDescriptor,
    rendered_fps: Option<u32>,
    warning_state: FpsWarningState,
    output_width: u32,
    output_height: u32,
) -> Result<ConstructedTextOverlay, String> {
    let scale = calculate_scale(output_height);
    let font_size = (BASE_FONT_SIZE * scale).round().clamp(10.0, 72.0) as u16;
    let padding_x = (BASE_HORIZONTAL_PADDING * scale).round().max(8.0) as u32;
    let padding_y = (BASE_VERTICAL_PADDING * scale).round().max(5.0) as u32;
    let maximum_width = (output_width as f32 * MAXIMUM_WIDTH_RATIO)
        .round()
        .max(1.0) as u32;

    let ttf_context = sdl2::ttf::init()
        .map_err(|error| format!("Unable to initialize SDL_ttf: {}", error))?;
    let bundled_font = [&descriptor.shader, &descriptor.texture, &descriptor.palette]
        .into_iter().flatten().find_map(|text| bundled_overlay_font(text));
    let normal_font = load_overlay_font(&ttf_context, font_size, bundled_font)?;
    let mut critical_font = load_overlay_font(&ttf_context, font_size, bundled_font)?;
    critical_font.set_style(FontStyle::BOLD);

    let fps_font = if matches!(
        warning_state,
        FpsWarningState::Critical
            | FpsWarningState::CriticalHidden
    ) {
        &critical_font
    } else {
        &normal_font
    };

    let available_text_width = maximum_width
        .saturating_sub(padding_x.saturating_mul(2))
        .max(1);
    let text = fit_descriptor_text(
        descriptor,
        rendered_fps,
        &normal_font,
        fps_font,
        available_text_width,
    )?;

    if text.is_empty() {
        return Err("Cannot construct a text overlay without content".to_string());
    }

    let (prefix_text, fps_text) = split_fps_segment(&text, rendered_fps);

    let prefix_surface = if prefix_text.is_empty() {
        None
    } else {
        Some(
            normal_font
                .render(prefix_text)
                .blended(TEXT_COLOR)
                .map_err(|error| format!("Unable to render subtitle text: {}", error))?
                .convert_format(PixelFormatEnum::RGBA32)
                .map_err(|error| format!("Unable to convert subtitle text surface: {}", error))?,
        )
    };

    let fps_color = match warning_state {
        FpsWarningState::Normal => TEXT_COLOR,
        FpsWarningState::Warning => FPS_WARNING_COLOR,
        FpsWarningState::Critical
        | FpsWarningState::CriticalHidden => FPS_CRITICAL_COLOR,
    };
    let fps_surface = if fps_text.is_empty() {
        None
    } else {
        Some(
            fps_font
                .render(fps_text)
                .blended(fps_color)
                .map_err(|error| format!("Unable to render FPS subtitle text: {}", error))?
                .convert_format(PixelFormatEnum::RGBA32)
                .map_err(|error| format!("Unable to convert FPS subtitle surface: {}", error))?,
        )
    };

    let prefix_width = prefix_surface.as_ref().map_or(0, |surface| surface.width());
    let fps_width = fps_surface.as_ref().map_or(0, |surface| surface.width());
    let text_width = prefix_width.saturating_add(fps_width);
    let text_height = prefix_surface
        .as_ref()
        .map_or(0, |surface| surface.height())
        .max(fps_surface.as_ref().map_or(0, |surface| surface.height()));
    let height = text_height.saturating_add(padding_y.saturating_mul(2)).max(1);
    let width = text_width
        .saturating_add(padding_x.saturating_mul(2))
        .max(height)
        .min(maximum_width)
        .max(1);

    let byte_count = usize::try_from(width)
        .ok()
        .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| "Subtitle overlay dimensions overflow".to_string())?;

    let mut pixels = vec![0_u8; byte_count];
    draw_capsule_background(&mut pixels, width, height);

    if let Some(surface) = prefix_surface.as_ref() {
        composite_surface(
            &mut pixels,
            width,
            height,
            surface,
            padding_x,
            padding_y.saturating_add((text_height.saturating_sub(surface.height())) / 2),
        )?;
    }

    if warning_state != FpsWarningState::CriticalHidden {
        if let Some(surface) = fps_surface.as_ref() {
            composite_surface(
                &mut pixels,
                width,
                height,
                surface,
                padding_x.saturating_add(prefix_width),
                padding_y.saturating_add((text_height.saturating_sub(surface.height())) / 2),
            )?;
        }
    }

    Ok(ConstructedTextOverlay {
        width,
        height,
        pixels,
        lyrics_navigation_width: 0,
        lyrics_credits: None,
    })
}


pub fn construct_message(
    message: &str,
    output_width: u32,
    output_height: u32,
) -> Result<ConstructedTextOverlay, String> {
    construct_message_with_background(message, output_width, output_height, BACKGROUND_RGBA)
}

/// Opaque capsule exclusively for --show-renderer-status diagnostics.
pub fn construct_renderer_status_message(
    message: &str,
    output_width: u32,
    output_height: u32,
) -> Result<ConstructedTextOverlay, String> {
    construct_message_with_background(message, output_width, output_height, [0, 0, 0, 255])
}

fn construct_message_with_background(
    message: &str,
    output_width: u32,
    output_height: u32,
    background_rgba: [u8; 4],
) -> Result<ConstructedTextOverlay, String> {
    let message =
        message.trim();


    if message.is_empty() {
        return Err(
            "Cannot construct a message overlay without content"
                .to_string()
        );
    }


    let scale =
        calculate_scale(
            output_height
        );

    let font_size =
        (
            BASE_FONT_SIZE
                * scale
        )
        .round()
        .clamp(
            10.0,
            72.0,
        ) as u16;

    let padding_x =
        (
            BASE_HORIZONTAL_PADDING
                * scale
        )
        .round()
        .max(
            8.0
        ) as u32;

    let padding_y =
        (
            BASE_VERTICAL_PADDING
                * scale
        )
        .round()
        .max(
            5.0
        ) as u32;

    let maximum_width =
        (
            output_width as f32
                * MAXIMUM_WIDTH_RATIO
        )
        .round()
        .max(
            1.0
        ) as u32;


    let ttf_context =
        sdl2::ttf::init()
            .map_err(
                |error| {
                    format!(
                        "Unable to initialize SDL_ttf: {}",
                        error,
                    )
                }
            )?;


    let font = load_overlay_font(&ttf_context, font_size, bundled_overlay_font(message))?;

    let available_text_width =
        maximum_width
            .saturating_sub(
                padding_x.saturating_mul(
                    2
                )
            )
            .max(
                1
            );


    let fitted_message =
        if text_fits(
            &font,
            message,
            available_text_width,
        )? {
            message.to_string()
        } else {
            truncate_plain_text(
                message,
                &font,
                available_text_width,
            )?
        };


    let text_surface =
        font
            .render(
                &fitted_message
            )
            .blended(
                TEXT_COLOR
            )
            .map_err(
                |error| {
                    format!(
                        "Unable to render message-overlay text: {}",
                        error,
                    )
                }
            )?
            .convert_format(
                PixelFormatEnum::RGBA32
            )
            .map_err(
                |error| {
                    format!(
                        "Unable to convert message-overlay text surface: {}",
                        error,
                    )
                }
            )?;


    let text_width =
        text_surface.width();

    let text_height =
        text_surface.height();

    let height =
        text_height
            .saturating_add(
                padding_y.saturating_mul(
                    2
                )
            )
            .max(
                1
            );

    let width =
        text_width
            .saturating_add(
                padding_x.saturating_mul(
                    2
                )
            )
            .max(
                height
            )
            .min(
                maximum_width
            )
            .max(
                1
            );


    let byte_count =
        usize::try_from(
            width
        )
        .ok()
        .and_then(
            |w| {
                usize::try_from(
                    height
                )
                .ok()
                .and_then(
                    |h| {
                        w.checked_mul(
                            h
                        )
                    }
                )
            }
        )
        .and_then(
            |pixels| {
                pixels.checked_mul(
                    4
                )
            }
        )
        .ok_or_else(
            || {
                "Message overlay dimensions overflow"
                    .to_string()
            }
        )?;


    let mut pixels =
        vec![
            0_u8;
            byte_count
        ];


    draw_capsule_background_rgba(
        &mut pixels,
        width,
        height,
        background_rgba,
    );


    composite_surface(
        &mut pixels,
        width,
        height,
        &text_surface,
        padding_x,
        padding_y
            .saturating_add(
                (
                    text_height
                        .saturating_sub(
                            text_surface.height()
                        )
                )
                    / 2
            ),
    )?;


    Ok(
        ConstructedTextOverlay {
            width,
            height,
            pixels,
            lyrics_navigation_width: 0,
        lyrics_credits: None,
        }
    )
}

pub fn calculate_scale(output_height: u32) -> f32 {
    (output_height as f32 / BASELINE_HEIGHT).clamp(MINIMUM_SCALE, MAXIMUM_SCALE)
}

pub fn edge_margin(output_height: u32) -> u32 {
    (24.0 * calculate_scale(output_height)).round().max(12.0) as u32
}

fn format_descriptor(
    descriptor: &OverlayDescriptor,
    rendered_fps: Option<u32>,
) -> String {
    let mut fields = Vec::new();

    if let Some(value) = nonempty(descriptor.shader.as_deref()) {
        fields.push(format!("P: {}", value));
    }
    if let Some(value) = nonempty(descriptor.texture.as_deref()) {
        fields.push(format!("T: {}", value));
    }
    if let Some(value) = nonempty(descriptor.palette.as_deref()) {
        fields.push(format!("P: {}", value));
    }
    if let Some(value) = rendered_fps {
        fields.push(format!("FPS: {}", value));
    }

    fields.join(" | ")
}

fn nonempty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn fit_descriptor_text(
    descriptor: &OverlayDescriptor,
    rendered_fps: Option<u32>,
    normal_font: &sdl2::ttf::Font<'_, '_>,
    fps_font: &sdl2::ttf::Font<'_, '_>,
    maximum_width: u32,
) -> Result<String, String> {
    let full = format_descriptor(descriptor, rendered_fps);

    if segmented_text_fits(
        normal_font,
        fps_font,
        &full,
        rendered_fps,
        maximum_width,
    )? {
        return Ok(full);
    }

    let Some(shader) = descriptor.shader.as_deref() else {
        return truncate_plain_text(&full, normal_font, maximum_width);
    };

    let path = Path::new(shader);
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| format!(".{}", value))
        .unwrap_or_default();
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or(shader);
    let characters = stem.chars().collect::<Vec<_>>();

    for keep in (0..=characters.len()).rev() {
        let shortened = format!(
            "{}...{}",
            characters[..keep].iter().collect::<String>(),
            extension
        );
        let candidate = OverlayDescriptor {
            shader: Some(shortened),
            texture: descriptor.texture.clone(),
            palette: descriptor.palette.clone(),
        };
        let candidate_text = format_descriptor(&candidate, rendered_fps);

        if segmented_text_fits(
            normal_font,
            fps_font,
            &candidate_text,
            rendered_fps,
            maximum_width,
        )? {
            return Ok(candidate_text);
        }
    }

    truncate_plain_text(&full, normal_font, maximum_width)
}

fn split_fps_segment(text: &str, rendered_fps: Option<u32>) -> (&str, &str) {
    let Some(rendered_fps) = rendered_fps else {
        return (text, "");
    };

    let suffix = format!("FPS: {}", rendered_fps);
    let Some(prefix) = text.strip_suffix(&suffix) else {
        return (text, "");
    };

    (prefix, &text[prefix.len()..])
}

fn segmented_text_fits(
    normal_font: &sdl2::ttf::Font<'_, '_>,
    fps_font: &sdl2::ttf::Font<'_, '_>,
    text: &str,
    rendered_fps: Option<u32>,
    maximum_width: u32,
) -> Result<bool, String> {
    let (prefix, fps) = split_fps_segment(text, rendered_fps);
    let prefix_width = if prefix.is_empty() {
        0
    } else {
        normal_font
            .size_of(prefix)
            .map_err(|error| format!("Unable to measure subtitle text: {}", error))?
            .0
    };
    let fps_width = if fps.is_empty() {
        0
    } else {
        fps_font
            .size_of(fps)
            .map_err(|error| format!("Unable to measure FPS subtitle text: {}", error))?
            .0
    };

    Ok(prefix_width.saturating_add(fps_width) <= maximum_width)
}

fn truncate_plain_text(
    text: &str,
    font: &sdl2::ttf::Font<'_, '_>,
    maximum_width: u32,
) -> Result<String, String> {
    let characters = text.chars().collect::<Vec<_>>();

    for keep in (0..=characters.len()).rev() {
        let candidate = format!(
            "{}...",
            characters[..keep].iter().collect::<String>()
        );

        if text_fits(font, &candidate, maximum_width)? {
            return Ok(candidate);
        }
    }

    Ok("...".to_string())
}

fn text_fits(
    font: &sdl2::ttf::Font<'_, '_>,
    text: &str,
    maximum_width: u32,
) -> Result<bool, String> {
    let (width, _) = font
        .size_of(text)
        .map_err(|error| format!("Unable to measure subtitle text: {}", error))?;
    Ok(width <= maximum_width)
}

fn bundled_overlay_font(text: &str) -> Option<&'static [u8]> {
    if text.chars().any(|c| matches!(c, '\u{0900}'..='\u{097f}' | '\u{a8e0}'..='\u{a8ff}')) {
        Some(include_bytes!("../assets/fonts/ScreenshaverHindiUI-Regular.ttf"))
    } else if text.chars().any(|c| matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}')) {
        if crate::manage_localization::runtime_locale().eq_ignore_ascii_case("zh-TW")
            && !text.chars().any(|c| matches!(c, '\u{3040}'..='\u{30ff}'))
        {
            Some(include_bytes!("../assets/fonts/ScreenshaverTraditionalChineseUI-Regular.otf"))
        } else {
            Some(include_bytes!("../assets/fonts/ScreenshaverJapaneseUI-Regular.otf"))
        }
    } else {
        None
    }
}

fn load_overlay_font<'ttf>(
    ttf: &'ttf sdl2::ttf::Sdl2TtfContext,
    size: u16,
    bundled: Option<&'static [u8]>,
) -> Result<sdl2::ttf::Font<'ttf, 'static>, String> {
    if let Some(bytes) = bundled
        && !std::env::var_os("SCREENSHAVER_SUBTITLE_FONT")
            .is_some_and(|path| Path::new(&path).is_file())
    {
        let stream = sdl2::rwops::RWops::from_bytes(bytes)?;
        return ttf.load_font_from_rwops(stream, size);
    }
    let path = locate_subtitle_font()?;
    ttf.load_font(&path, size)
        .map_err(|error| format!("Unable to load overlay font '{}': {}", path.display(), error))
}

fn locate_subtitle_font() -> Result<PathBuf, String> {
    if let Ok(value) = std::env::var("SCREENSHAVER_SUBTITLE_FONT") {
        let path = PathBuf::from(value);
        if path.is_file() {
            return Ok(path);
        }
    }

    if let Ok(output) = Command::new("fc-match")
        .args(["-f", "%{file}\n", "DejaVu Sans:style=Book"])
        .output()
    {
        if output.status.success() {
            if let Some(value) = String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
            {
                let path = PathBuf::from(value);
                if path.is_file() {
                    return Ok(path);
                }
            }
        }
    }

    for value in [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/local/share/fonts/DejaVuSans.ttf",
    ] {
        let path = PathBuf::from(value);
        if path.is_file() {
            return Ok(path);
        }
    }

    Err(
        "Unable to locate DejaVu Sans; set SCREENSHAVER_SUBTITLE_FONT to a sans-serif TTF file"
            .to_string(),
    )
}

// Resolve a whole lyric line to one face, retaining the existing face whenever
// it covers the text. Cache bounded fontconfig results across overlay updates.
fn lyrics_line_face(text: &str, bold: bool) -> Option<(PathBuf, u32)> {
    use std::sync::{Mutex, OnceLock};
    type Cache = std::collections::HashMap<(String, bool), Option<(PathBuf, u32)>>;
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let mut chars: Vec<u32> = text.chars().filter(|c| !c.is_whitespace() && !c.is_control()).map(|c| c as u32).collect();
    chars.sort_unstable(); chars.dedup();
    let charset = chars.iter().map(|c| format!("{c:x}")).collect::<Vec<_>>().join(" ");
    let key = (charset.clone(), bold);
    let mut cache = CACHE.get_or_init(|| Mutex::new(Cache::new())).lock().ok()?;
    if let Some(face) = cache.get(&key) { return face.clone(); }
    let pattern = format!("sans-serif:style={}:charset={charset}", if bold { "Bold" } else { "Regular" });
    let face = (|| {
        let output = Command::new("fc-match").args(["-f", "%{file}\n%{index}\n", &pattern]).output().ok()?;
        if !output.status.success() { return None; }
        let result = String::from_utf8_lossy(&output.stdout);
        let mut lines = result.lines();
        let path = PathBuf::from(lines.next()?);
        let index = lines.next()?.parse::<u32>().ok()?;
        if path.is_file() { Some((path, index)) } else { None }
    })();
    if cache.len() >= 256 { cache.clear(); }
    cache.insert(key, face.clone());
    face
}

fn locate_lyrics_font(bold: bool) -> Result<PathBuf, String> {
    let environment_variable = if bold {
        "SCREENSHAVER_LYRICS_BOLD_FONT"
    } else {
        "SCREENSHAVER_LYRICS_FONT"
    };

    if let Ok(value) = std::env::var(environment_variable) {
        let path = PathBuf::from(value);
        if path.is_file() {
            return Ok(path);
        }
    }

    static REGULAR:std::sync::OnceLock<PathBuf>=std::sync::OnceLock::new();
    static BOLD:std::sync::OnceLock<PathBuf>=std::sync::OnceLock::new();
    let cache=if bold{&BOLD}else{&REGULAR};
    if let Some(path)=cache.get().filter(|p|p.is_file()){return Ok(path.clone())}
    let fontconfig_pattern = if bold {
        "DejaVu Sans Condensed:style=Bold"
    } else {
        "DejaVu Sans Condensed:style=Book"
    };

    if let Ok(output) = Command::new("fc-match")
        .args(["-f", "%{file}\n", fontconfig_pattern])
        .output()
    {
        if output.status.success() {
            if let Some(value) = String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
            {
                let path = PathBuf::from(value);
                if path.is_file() {
                    let _=cache.set(path.clone());
                    return Ok(path);
                }
            }
        }
    }

    let candidates: &[&str] = if bold {
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSansCondensed-Bold.ttf",
            "/usr/share/fonts/dejavu/DejaVuSansCondensed-Bold.ttf",
            "/usr/share/fonts/TTF/DejaVuSansCondensed-Bold.ttf",
            "/usr/local/share/fonts/DejaVuSansCondensed-Bold.ttf",
        ]
    } else {
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSansCondensed.ttf",
            "/usr/share/fonts/dejavu/DejaVuSansCondensed.ttf",
            "/usr/share/fonts/TTF/DejaVuSansCondensed.ttf",
            "/usr/local/share/fonts/DejaVuSansCondensed.ttf",
        ]
    };

    for value in candidates {
        let path = PathBuf::from(value);
        if path.is_file() {
            let _=cache.set(path.clone());
            return Ok(path);
        }
    }

    Err(format!(
        "Unable to locate {}; set {} to the corresponding TTF file",
        if bold { "DejaVu Sans Condensed Bold" } else { "DejaVu Sans Condensed" },
        environment_variable,
    ))
}

fn draw_capsule_background(pixels: &mut [u8], width: u32, height: u32) {
    draw_capsule_background_rgba(pixels, width, height, BACKGROUND_RGBA);
}

fn draw_capsule_background_rgba(
    pixels: &mut [u8], width: u32, height: u32, background_rgba: [u8; 4],
) {
    let radius = height as f32 / 2.0;
    let left_center = radius;
    let right_center = width as f32 - radius;
    let center_y = radius;

    for y in 0..height {
        for x in 0..width {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;

            let inside = if px < left_center {
                distance_squared(px, py, left_center, center_y) <= radius * radius
            } else if px > right_center {
                distance_squared(px, py, right_center, center_y) <= radius * radius
            } else {
                true
            };

            if inside {
                let index = ((y as usize * width as usize) + x as usize) * 4;
                pixels[index..index + 4].copy_from_slice(&background_rgba);
            }
        }
    }
}

fn distance_squared(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let dx = x1 - x2;
    let dy = y1 - y2;
    dx * dx + dy * dy
}

fn composite_surface(
    destination: &mut [u8],
    destination_width: u32,
    destination_height: u32,
    surface: &sdl2::surface::Surface<'_>,
    offset_x: u32,
    offset_y: u32,
) -> Result<(), String> {
    let source = surface
        .without_lock()
        .ok_or_else(|| "Unable to access rendered subtitle pixels".to_string())?;
    let source_pitch = usize::try_from(surface.pitch())
        .map_err(|_| "Subtitle surface pitch cannot be represented as usize".to_string())?;

    composite_text(
        destination,
        destination_width,
        destination_height,
        source,
        source_pitch,
        surface.width(),
        surface.height(),
        offset_x,
        offset_y,
    );

    Ok(())
}

fn composite_text(
    destination: &mut [u8],
    destination_width: u32,
    destination_height: u32,
    source: &[u8],
    source_pitch: usize,
    source_width: u32,
    source_height: u32,
    offset_x: u32,
    offset_y: u32,
) {
    for y in 0..source_height {
        for x in 0..source_width {
            let destination_x = offset_x + x;
            let destination_y = offset_y + y;

            if destination_x >= destination_width || destination_y >= destination_height {
                continue;
            }

            let source_index = y as usize * source_pitch + x as usize * 4;
            let destination_index =
                ((destination_y as usize * destination_width as usize) + destination_x as usize) * 4;

            let alpha = source[source_index + 3] as f32 / 255.0;
            let inverse = 1.0 - alpha;

            for channel in 0..3 {
                destination[destination_index + channel] = (
                    source[source_index + channel] as f32 * alpha
                        + destination[destination_index + channel] as f32 * inverse
                )
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }

            let destination_alpha = destination[destination_index + 3] as f32 / 255.0;
            destination[destination_index + 3] =
                ((alpha + destination_alpha * inverse) * 255.0)
                    .round()
                    .clamp(0.0, 255.0) as u8;
        }
    }
}


// -----------------------------------------------------------------------------
// Experimental synchronized-lyrics marquee used by --test-lyrics.
// This is intentionally separate from the normal description/FPS capsule.
// -----------------------------------------------------------------------------

const LYRICS_BASE_FONT_SIZE: f32 = 24.0;
const LYRICS_MIN_FONT_SIZE: f32 = 16.0;
const LYRICS_MAX_FONT_SIZE: f32 = 28.0;
const LYRICS_BASELINE_WIDTH: f32 = 1920.0;
const LYRICS_BASELINE_HEIGHT: f32 = 1080.0;
const LYRICS_BACKGROUND_RGBA: [u8; 4] = [0, 0, 0, 255];
const LYRICS_CONTEXT_COLOR: Color = Color::RGBA(155, 155, 150, 230);
const LYRICS_CURRENT_COLOR: Color = Color::RGBA(255, 95, 31, 255);

// The navigation regions are full-height charcoal end caps. Their width
// is two-thirds of the minimum single-line panel height (a one-third
// reduction), independent of translations.
// Shared with the OpenGL progress indicator so its track stays between caps.
pub(crate) fn lyrics_navigation_inset(panel_width: u32, minimum_panel_height: u32) -> u32 {
    ((minimum_panel_height as u64 * 2) / 3).max(1).min((panel_width / 2) as u64) as u32
}

fn draw_lyrics_navigation_chevrons(pixels: &mut [u8], width: u32, height: u32, inset: u32, can_previous: bool, can_next: bool) {
    if inset == 0 { return; }
    let center_y = (height.saturating_sub(4) / 2) as i32;
    let glyph_radius = (inset.min(height.saturating_sub(4)) / 5).max(1) as i32;
    for (left, direction, enabled) in [(true, -1_i32, can_previous), (false, 1_i32, can_next)] {
        let start_x = if left { 0 } else { width - inset };
        // Fill the entire height, including the bottom four pixels.
        for y in 0..height {
            for x in start_x..start_x + inset {
                let index = ((y as usize * width as usize) + x as usize) * 4;
                pixels[index..index + 4].copy_from_slice(&[78, 78, 78, 255]);
            }
        }
        let center_x = (start_x + inset / 2) as i32;
        for dy in -glyph_radius..=glyph_radius {
            let dx = direction * (glyph_radius - dy.abs());
            let x = center_x + dx;
            let y = center_y + dy;
            if x < start_x as i32 || x >= (start_x + inset) as i32
                || y < 0 || y >= height as i32 - 4 { continue; }
            let index = ((y as usize * width as usize) + x as usize) * 4;
            pixels[index..index + 4].copy_from_slice(if enabled { &[245, 245, 245, 255] } else { &[125, 125, 125, 255] });
        }
    }
}

pub fn construct_lyrics_panel(
    previous: Option<&str>,
    current: Option<&str>,
    next: Option<&str>,
    output_width: u32,
    output_height: u32,
) -> Result<ConstructedTextOverlay, String> {
    construct_lyrics_panel_with_navigation(previous, current, next, output_width, output_height, true, true)
}

pub fn construct_lyrics_panel_with_navigation(
    previous: Option<&str>,
    current: Option<&str>,
    next: Option<&str>,
    output_width: u32,
    output_height: u32,
    can_previous: bool,
    can_next: bool,
) -> Result<ConstructedTextOverlay, String> {
    construct_lyrics_panel_detailed(previous,current,next,output_width,output_height,can_previous,can_next,None)
}

/// All production and diagnostic lyrics overlays consume the same projected state.
pub(crate) fn construct_lyrics_panel_for_state(
    state:&crate::manage_lyrics::LyricsState,output_width:u32,output_height:u32,
)->Result<ConstructedTextOverlay,String>{
    construct_lyrics_panel_detailed(state.previous.as_deref(),state.current.as_deref(),state.next.as_deref(),
        output_width,output_height,state.can_go_previous,state.can_go_next,state.panel_details.as_ref())
}

fn construct_lyrics_panel_detailed(
    previous:Option<&str>,current:Option<&str>,next:Option<&str>,
    output_width:u32,output_height:u32,can_previous:bool,can_next:bool,
    details:Option<&crate::manage_lyrics::presentation::PanelDetails>,
)->Result<ConstructedTextOverlay,String>{
    use crate::manage_lyrics::presentation::{CreditHitboxes,CreditRect};
    if output_width == 0 || output_height == 0 {
        return Err("Cannot construct a lyrics panel for a zero-sized viewport".to_string());
    }

    let viewport_scale =
        (output_width as f32 / LYRICS_BASELINE_WIDTH)
            .min(output_height as f32 / LYRICS_BASELINE_HEIGHT)
            .clamp(0.60, 2.0);

    let requested_font_size =
        (LYRICS_BASE_FONT_SIZE * viewport_scale)
            .round()
            .clamp(LYRICS_MIN_FONT_SIZE, LYRICS_MAX_FONT_SIZE) as u16;

    let panel_width = output_width.max(1);
    let outer_padding = ((requested_font_size as f32 * 0.55).round() as u32).max(8);
    let column_padding = ((requested_font_size as f32 * 0.60).round() as u32).max(8);
    let padding_y = ((requested_font_size as f32 * 0.38).round() as u32).max(5);

    let ttf_context = sdl2::ttf::init()
        .map_err(|error| format!("Unable to initialize SDL_ttf for lyrics: {}", error))?;
    let normal_font_path = locate_lyrics_font(false)?;
    let bold_font_path = locate_lyrics_font(true)?;

    let load_line_font = |text: &str, bold: bool, size: u16| -> Result<sdl2::ttf::Font<'_, 'static>, String> {
        let path = if bold { &bold_font_path } else { &normal_font_path };
        let base = ttf_context.load_font(path, size).map_err(|e| e.to_string())?;
        let covers = |font: &sdl2::ttf::Font<'_, '_>| text.chars().all(|c| c.is_whitespace() || c.is_control() || font.find_glyph(c).is_some());
        if covers(&base) { return Ok(base); }
        if let Some((path, index)) = lyrics_line_face(text, bold) {
            if let Ok(font) = ttf_context.load_font_at_index(path, index, size) {
                if covers(&font) { return Ok(font); }
            }
        }
        Ok(base)
    };

    // The highlighted lyric is never truncated. If an unusually long current
    // lyric would exceed the viewport, reduce only the marquee font size until
    // the complete highlighted line fits between the outer margins.
    let current_text = current.unwrap_or("").trim();
    if current_text.len()>8192{return Err("Lyrics line exceeds the display size limit".into())}
    let previous=previous.filter(|text|text.len()<=8192);
    let next=next.filter(|text|text.len()<=8192);
    let navigation_inset = lyrics_navigation_inset(panel_width, (requested_font_size as u32).saturating_mul(3));
    let available_current_width = panel_width.saturating_sub(outer_padding.max(navigation_inset).saturating_mul(2)).max(1);
    let mut font_size = requested_font_size;
    if !current_text.is_empty() {
        loop {
            let probe_font = load_line_font(current_text, true, font_size)?;
            let (text_width, _) = probe_font
                .size_of(current_text)
                .map_err(|error| format!("Unable to measure current lyrics text: {}", error))?;

            if text_width <= available_current_width || font_size <= LYRICS_MIN_FONT_SIZE as u16 {
                break;
            }
            font_size -= 1;
        }
    }

    let normal_font = load_line_font(previous.unwrap_or(""), false, font_size)?;
    let current_font = load_line_font(current_text, true, font_size)?;
    let next_font = load_line_font(next.unwrap_or(""), false, font_size)?;

    let render_line =
        |font: &sdl2::ttf::Font<'_, '_>, text: Option<&str>, color: Color|
         -> Result<Option<sdl2::surface::Surface<'static>>, String> {
            let text = text.unwrap_or("").trim();
            if text.is_empty() {
                return Ok(None);
            }

            font.render(text)
                .blended(color)
                .map_err(|error| format!("Unable to render lyrics text: {}", error))?
                .convert_format(PixelFormatEnum::RGBA32)
                .map(Some)
                .map_err(|error| format!("Unable to convert lyrics text surface: {}", error))
        };

    let surfaces = [
        render_line(&normal_font, previous, LYRICS_CONTEXT_COLOR)?,
        render_highlighted_lyrics(&current_font,current.unwrap_or(""),details.and_then(|d|d.highlights.as_deref()))?,
        render_line(&next_font, next, LYRICS_CONTEXT_COLOR)?,
    ];

    let mut secondary_surfaces=Vec::new();
    if let Some(details)=details {
        for voice in details.secondary.iter().filter(|v|v.text.len()<=8192) {
            let mut size=font_size.saturating_sub(2).max(12);
            loop {
                let font=load_line_font(&voice.text,false,size)?;
                let (w,_)=font.size_of(voice.text.trim()).map_err(|e|e.to_string())?;
                if w<=available_current_width||size<=12{
                    if let Some(surface)=render_highlighted_lyrics(&font,&voice.text,voice.highlights.as_deref())? {
                        secondary_surfaces.push(surface);
                    }
                    break;
                }
                size-=1;
            }
        }
    }
    let mut credit_surfaces=Vec::new();
    if let Some(credits)=details.and_then(|d|d.credits.as_ref()){
        // Required credits take precedence over contextual lyrics. Wrap rather
        // than truncate the contributor name, including at narrow window sizes.
        let source=crate::manage_localization::runtime_text_or_factory_english("lyrics.unison_credit");
        let contributor=format!("{} {}",crate::manage_localization::runtime_text_or_factory_english("lyrics.unison_contributor"),credits.contributor);
        for text in [&source,&contributor]{
            let mut font=load_line_font(text,false,(font_size.saturating_sub(5)).clamp(12,18))?;
            font.set_style(FontStyle::UNDERLINE);
            let max_width=panel_width.saturating_sub(12).max(1);
            let surface=font.render(text).blended_wrapped(Color::RGBA(122,204,255,255),max_width)
                .map_err(|e|e.to_string())?.convert_format(PixelFormatEnum::RGBA32).map_err(|e|e.to_string())?;
            if surface.width()>max_width {return Err("Unison credit cannot fit in the lyric viewport".into())}
            credit_surfaces.push(surface);
        }
    }

    let fallback_line_height = normal_font.height().max(1) as u32;
    let line_height = surfaces
        .iter()
        .filter_map(|surface| surface.as_ref().map(|surface| surface.height()))
        .max()
        .unwrap_or(fallback_line_height)
        .max(fallback_line_height);

    // No feathering: the texture is exactly one lyric row plus modest vertical
    // padding, with a single hard boundary against the shader above it.
    let base_height=line_height.saturating_add(padding_y.saturating_mul(2)).max(1);
    let credit_height=credit_surfaces.iter().fold(0u32,|h,s|h.saturating_add(s.height().saturating_add(4)));
    if credit_height>0 && credit_height.saturating_add(base_height)>output_height{
        // Never display Unison lyrics with clipped mandatory credits.
        return Err("Viewport too short for linked Unison credits".into())
    }
    // Background rows are optional on a vertically constrained viewport.
    let mut secondary_height=0u32;
    secondary_surfaces.retain(|s|{
        let h=s.height().saturating_add(2);
        if credit_height.saturating_add(base_height).saturating_add(secondary_height).saturating_add(h)>output_height {false}
        else {secondary_height=secondary_height.saturating_add(h);true}
    });
    let panel_height=credit_height.saturating_add(base_height).saturating_add(secondary_height).min(output_height).max(1);
    let navigation_inset=lyrics_navigation_inset(panel_width,base_height.min(output_height));

    let byte_count = usize::try_from(panel_width)
        .ok()
        .and_then(|w| usize::try_from(panel_height).ok().and_then(|h| w.checked_mul(h)))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| "Lyrics panel dimensions overflow".to_string())?;

    let mut pixels = vec![0_u8; byte_count];
    draw_solid_background(&mut pixels, panel_width, panel_height, LYRICS_BACKGROUND_RGBA);

    let text_y = credit_height.saturating_add(padding_y);

    // Reserve the complete centered current lyric first. It is allowed to grow
    // beyond the middle third. Previous/next lyrics retain their nominal thirds,
    // but are clipped further whenever necessary so they can never cover the
    // highlighted lyric.
    let current_bounds = surfaces[1].as_ref().map(|surface| {
        let start = panel_width.saturating_sub(surface.width()) / 2;
        let end = start.saturating_add(surface.width()).min(panel_width);
        (start, end)
    });

    // Previous lyric: nominal left third, truncated at both the column padding
    // and the protected highlighted-lyric region.
    if let Some(surface) = surfaces[0].as_ref() {
        let column_end = panel_width / 3;
        let content_start = column_padding.max(navigation_inset).min(column_end);
        let mut content_end = column_end.saturating_sub(column_padding).max(content_start);
        if let Some((current_start, _)) = current_bounds {
            content_end = content_end.min(current_start.saturating_sub(column_padding));
        }
        let line_y = text_y.saturating_add(line_height.saturating_sub(surface.height()) / 2);
        composite_surface_centered_clipped(
            &mut pixels, panel_width, panel_height, surface,
            content_start, content_end.max(content_start), line_y,
        )?;
    }

    // Next lyric: nominal right third, with the same protection around the
    // complete highlighted lyric.
    if let Some(surface) = surfaces[2].as_ref() {
        let column_start = (panel_width as u64 * 2 / 3) as u32;
        let mut content_start = column_start.saturating_add(column_padding).min(panel_width);
        let content_end = panel_width.saturating_sub(column_padding.max(navigation_inset)).max(content_start);
        if let Some((_, current_end)) = current_bounds {
            content_start = content_start.max(current_end.saturating_add(column_padding).min(panel_width));
        }
        let line_y = text_y.saturating_add(line_height.saturating_sub(surface.height()) / 2);
        composite_surface_centered_clipped(
            &mut pixels, panel_width, panel_height, surface,
            content_start.min(content_end), content_end, line_y,
        )?;
    }

    // Draw the highlighted lyric last and without horizontal clipping. It is
    // always centered and always shown in full.
    if let Some(surface) = surfaces[1].as_ref() {
        let line_y = text_y.saturating_add(line_height.saturating_sub(surface.height()) / 2);
        composite_surface_centered_full(
            &mut pixels, panel_width, panel_height, surface, line_y,
        )?;
    }

    // Navigation glyphs live entirely inside the pre-existing text-derived
    // panel height; the 4px bottom progress strip remains untouched.
    let mut row_y=text_y.saturating_add(line_height).saturating_add(2);
    for surface in &secondary_surfaces {
        composite_surface_centered_clipped(&mut pixels,panel_width,panel_height,surface,
            navigation_inset,panel_width.saturating_sub(navigation_inset),row_y)?;
        row_y=row_y.saturating_add(surface.height()).saturating_add(2);
    }
    // Navigation end caps occupy just the lyric/progress area; each credit
    // above it has its own independent full-width link region.
    let credit_bytes=(panel_width as usize)*(credit_height as usize)*4;
    draw_lyrics_navigation_chevrons(&mut pixels[credit_bytes..],panel_width,panel_height.saturating_sub(credit_height),navigation_inset,can_previous,can_next);
    let lyrics_credits=if let Some(credits)=details.and_then(|d|d.credits.as_ref()){
        let mut rects=Vec::new();let mut y=0u32;
        for surface in &credit_surfaces {
            let h=surface.height().saturating_add(4);
            composite_surface_centered_full(&mut pixels,panel_width,panel_height,surface,y.saturating_add(2))?;
            rects.push(CreditRect{x:0,y,width:panel_width,height:h});y=y.saturating_add(h);
        }
        if rects.len()!=2{return Err("Missing required Unison link".into())}
        Some(CreditHitboxes{credits:credits.clone(),song:rects[0],contributor:rects[1]})
    }else{None};

    Ok(ConstructedTextOverlay {
        width: panel_width,
        height: panel_height,
        pixels,
        lyrics_navigation_width: navigation_inset,
        lyrics_credits,
    })
}

// The renderer uses a single shaped surface for each line, preserving kerning
// and alpha coverage; the shared projection chooses safe logical ranges.

fn render_highlighted_lyrics(
    font:&sdl2::ttf::Font<'_, '_>,text:&str,
    highlights:Option<&[crate::manage_lyrics::presentation::HighlightRange]>,
)->Result<Option<sdl2::surface::Surface<'static>>,String>{
    use crate::manage_lyrics::presentation::HighlightPhase;
    let trimmed=text.trim();
    if trimmed.is_empty(){return Ok(None)}
    let highlights=highlights.filter(|_|crate::manage_lyrics::presentation::logical_highlight_safe(trimmed));
    let mut surface=font.render(trimmed).blended(if highlights.is_some(){Color::RGBA(180,180,180,255)}else{LYRICS_CURRENT_COLOR})
        .map_err(|e|e.to_string())?.convert_format(PixelFormatEnum::RGBA32).map_err(|e|e.to_string())?;
    if let Some(highlights)=highlights{
        let offset=text.len()-text.trim_start().len();let end=offset+trimmed.len();
        let width=surface.width() as usize;let height=surface.height() as usize;let pitch=surface.pitch() as usize;
        let mut colors=vec![[180,180,180];width];
        for h in highlights{
            let a=h.range.start.max(offset).min(end)-offset;let b=h.range.end.max(offset).min(end)-offset;
            if a>=b||!trimmed.is_char_boundary(a)||!trimmed.is_char_boundary(b){continue}
            let measure=|n:usize|->Result<usize,String>{if n==0{Ok(0)}else if n==trimmed.len(){Ok(width)}
                else{font.size_of(&trimmed[..n]).map(|(w,_)|(w as usize).min(width)).map_err(|e|e.to_string())}};
            let (left,right)=(measure(a)?,measure(b)?);
            if left>=right{continue}
            let rgb=match h.phase{HighlightPhase::Sung=>[219,139,80],HighlightPhase::Active=>[255,95,31]};
            colors[left..right].fill(rgb);
        }
        surface.with_lock_mut(|pixels|{
            for y in 0..height{for (x,rgb) in colors.iter().enumerate(){
                let i=y*pitch+x*4;pixels[i..i+3].copy_from_slice(rgb);
            }}
        });
    }
    Ok(Some(surface))
}

fn composite_surface_centered_clipped(
    destination: &mut [u8],
    destination_width: u32,
    destination_height: u32,
    surface: &sdl2::surface::Surface<'_>,
    clip_start_x: u32,
    clip_end_x: u32,
    offset_y: u32,
) -> Result<(), String> {
    if clip_end_x <= clip_start_x {
        return Ok(());
    }

    let source = surface
        .without_lock()
        .ok_or_else(|| "Unable to access rendered lyrics pixels".to_string())?;
    let source_pitch = usize::try_from(surface.pitch())
        .map_err(|_| "Lyrics surface pitch cannot be represented as usize".to_string())?;

    let available_width = clip_end_x - clip_start_x;
    let visible_width = surface.width().min(available_width);
    let source_start_x = surface.width().saturating_sub(visible_width) / 2;
    let destination_start_x = clip_start_x + available_width.saturating_sub(visible_width) / 2;

    for y in 0..surface.height() {
        let destination_y = offset_y.saturating_add(y);
        if destination_y >= destination_height { continue; }
        for visible_x in 0..visible_width {
            let source_x = source_start_x + visible_x;
            let destination_x = destination_start_x + visible_x;
            if destination_x >= destination_width || destination_x >= clip_end_x { continue; }
            blend_lyrics_pixel(destination, destination_width, source, source_pitch,
                source_x, y, destination_x, destination_y);
        }
    }
    Ok(())
}

fn composite_surface_centered_full(
    destination: &mut [u8],
    destination_width: u32,
    destination_height: u32,
    surface: &sdl2::surface::Surface<'_>,
    offset_y: u32,
) -> Result<(), String> {
    let source = surface
        .without_lock()
        .ok_or_else(|| "Unable to access rendered lyrics pixels".to_string())?;
    let source_pitch = usize::try_from(surface.pitch())
        .map_err(|_| "Lyrics surface pitch cannot be represented as usize".to_string())?;
    let destination_start_x = destination_width.saturating_sub(surface.width()) / 2;

    for y in 0..surface.height() {
        let destination_y = offset_y.saturating_add(y);
        if destination_y >= destination_height { continue; }
        for source_x in 0..surface.width() {
            let destination_x = destination_start_x.saturating_add(source_x);
            if destination_x >= destination_width { continue; }
            blend_lyrics_pixel(destination, destination_width, source, source_pitch,
                source_x, y, destination_x, destination_y);
        }
    }
    Ok(())
}

fn blend_lyrics_pixel(
    destination: &mut [u8],
    destination_width: u32,
    source: &[u8],
    source_pitch: usize,
    source_x: u32,
    source_y: u32,
    destination_x: u32,
    destination_y: u32,
) {
    let source_index = source_y as usize * source_pitch + source_x as usize * 4;
    let destination_index =
        ((destination_y as usize * destination_width as usize) + destination_x as usize) * 4;

    let alpha = source[source_index + 3] as f32 / 255.0;
    let inverse = 1.0 - alpha;
    for channel in 0..3 {
        destination[destination_index + channel] = (
            source[source_index + channel] as f32 * alpha
                + destination[destination_index + channel] as f32 * inverse
        ).round().clamp(0.0, 255.0) as u8;
    }
    let destination_alpha = destination[destination_index + 3] as f32 / 255.0;
    destination[destination_index + 3] =
        ((alpha + destination_alpha * inverse) * 255.0)
            .round().clamp(0.0, 255.0) as u8;
}

fn draw_solid_background(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    rgba: [u8; 4],
) {
    for y in 0..height {
        for x in 0..width {
            let index = ((y * width + x) * 4) as usize;
            if index + 3 >= pixels.len() { continue; }
            pixels[index] = rgba[0];
            pixels[index + 1] = rgba[1];
            pixels[index + 2] = rgba[2];
            pixels[index + 3] = rgba[3];
        }
    }
}


#[cfg(test)]
mod lyrics_panel_batch5_tests{
    use super::*;
    use crate::manage_lyrics::{LyricsState,presentation::{PanelDetails,UnisonCredits,HighlightRange,HighlightPhase},timing::TimingGranularity};
    #[test]
    #[ignore = "requires SDL_ttf and installed fonts"]
    fn synthetic_panel_renders_highlights_and_both_link_rows(){
        let details=PanelDetails{source:"Unison".into(),quality:TimingGranularity::Word,
            highlights:Some(vec![HighlightRange{range:0..7,phase:HighlightPhase::Active}]),secondary:vec![],
            credits:Some(UnisonCredits{song_url:"https://unison.betterlyrics.org/song/AbcDEF123_-".into(),
                contributor:"Synthetic fixture contributor".into(),contributor_url:"https://unison.betterlyrics.org/curator/fixture-key".into()})};
        let mut state=LyricsState{current:Some("Fixture example".into()),panel_details:Some(details),..Default::default()};
        let panel=construct_lyrics_panel_for_state(&state,640,360).unwrap();
        let credits=panel.lyrics_credits.as_ref().unwrap();
        assert!(credits.song.height>0&&credits.contributor.height>0);
        assert_eq!(credits.url_at(10.,1.),Some("https://unison.betterlyrics.org/song/AbcDEF123_-"));
        assert_eq!(credits.url_at(10.,f64::from(credits.contributor.y)+1.),Some("https://unison.betterlyrics.org/curator/fixture-key"));
        assert!(panel.pixels.chunks_exact(4).any(|p|p==[255,95,31,255]));
        assert!(panel.pixels.chunks_exact(4).any(|p|p==[180,180,180,255]));
        assert!(construct_lyrics_panel_for_state(&state,640,12).is_err());
        state.panel_details=None;
        let plain=construct_lyrics_panel_for_state(&state,640,360).unwrap();
        assert!(plain.lyrics_credits.is_none());assert!(plain.height<panel.height);
    }
}
