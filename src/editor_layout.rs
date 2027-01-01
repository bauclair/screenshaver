//! Graphical layout and input handling for the Screenshaver Control Center.
//!
//! This module owns the egui window, controls, layout, styling, and SDL-to-egui
//! input translation. Rendering and shader-session behavior remain in
//! `edit_shader`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{
    Duration,
    Instant,
};

use crate::editor_theme::{self, EditorMetrics};

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;

// The multi-tabbed editor is intentionally compact so that as much of the
// live shader as possible remains visible around it.  These reference
// dimensions come directly from the approved Qt Designer mock-up.
const EDIT_WINDOW_REFERENCE_WIDTH: f32 =
    645.0;

pub(crate) const EDIT_WINDOW_REFERENCE_HEIGHT_PIXELS: f32 =
    720.0;

pub(crate) const EDIT_WINDOW_REFERENCE_DISPLAY_HEIGHT: f32 =
    1080.0;

pub(crate) const EDIT_WINDOW_SCALE_MIN: f32 =
    0.85;

pub(crate) const EDIT_WINDOW_SCALE_MAX: f32 =
    1.25;

const EDIT_TABBED_CONTENT_HEIGHT: f32 =
    367.0;

pub const STARTING_OFFSET_MIN: f32 =
    0.0;

pub const STARTING_OFFSET_MAX: f32 =
    10.0;


// First Textures-tab thumbnail sizing experiment.  The Control Center itself
// remains fixed-size; this is only an upper bound on the preview image.
const TEXTURE_THUMBNAIL_MAX_SIZE: f32 =
    240.0;

const TEXTURE_THUMBNAIL_SEED: u64 =
    0x5343_5245_454E_5348;


const CONTROL_CENTER_BRANDING_IMAGE: &[u8] =
    include_bytes!(
        "../assets/screenshaver-splash.png"
    );


#[derive(Clone, Copy)]
pub(crate) struct SliderDragState {
    anchor_value: f32,
    anchor_pointer_x: f32,
    shift_held: bool,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyTarget {
    Screensaver,
    Wallpaper,
    Windowshader,
    Unassigned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditorTab {
    Policies,
    Playlists,
    Rendering,
    Textures,
    PostProcessing,
    Config,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PolicySortColumn {
    Filename,
    Status,
    Texture,
    PolicyType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlaylistSortColumn {
    PolicyName,
    PolicyTarget,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PolicyNavigation {
    First,
    Last,
    Previous,
    Next,
    PagePrevious,
    PageNext,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureSelection {
    Marble,
    Clouds,
    Cellular,
    Mesh,
    Radial,
    Noise,
    Bricks,
    Hexagons,
    Facets,
    Skulls,
    Scales,
    Eyes,
}


impl TextureSelection {
    pub fn from_family(
        family: crate::generate_textures::TextureFamily,
    ) -> Self {
        match family {
            crate::generate_textures::TextureFamily::Marble => Self::Marble,
            crate::generate_textures::TextureFamily::Clouds => Self::Clouds,
            crate::generate_textures::TextureFamily::Cellular => Self::Cellular,
            crate::generate_textures::TextureFamily::Mesh => Self::Mesh,
            crate::generate_textures::TextureFamily::Radial => Self::Radial,
            crate::generate_textures::TextureFamily::Noise => Self::Noise,
            crate::generate_textures::TextureFamily::Bricks => Self::Bricks,
            crate::generate_textures::TextureFamily::Hexagons => Self::Hexagons,
            crate::generate_textures::TextureFamily::Facets => Self::Facets,
            crate::generate_textures::TextureFamily::Skulls => Self::Skulls,
            crate::generate_textures::TextureFamily::Scales => Self::Scales,
            crate::generate_textures::TextureFamily::Eyes => Self::Eyes,
        }
    }


    pub fn family(
        self,
    ) -> crate::generate_textures::TextureFamily {
        match self {
            Self::Marble => crate::generate_textures::TextureFamily::Marble,
            Self::Clouds => crate::generate_textures::TextureFamily::Clouds,
            Self::Cellular => crate::generate_textures::TextureFamily::Cellular,
            Self::Mesh => crate::generate_textures::TextureFamily::Mesh,
            Self::Radial => crate::generate_textures::TextureFamily::Radial,
            Self::Noise => crate::generate_textures::TextureFamily::Noise,
            Self::Bricks => crate::generate_textures::TextureFamily::Bricks,
            Self::Hexagons => crate::generate_textures::TextureFamily::Hexagons,
            Self::Facets => crate::generate_textures::TextureFamily::Facets,
            Self::Skulls => crate::generate_textures::TextureFamily::Skulls,
            Self::Scales => crate::generate_textures::TextureFamily::Scales,
            Self::Eyes => crate::generate_textures::TextureFamily::Eyes,
        }
    }


    pub fn name(
        self,
    ) -> &'static str {
        self.family().name()
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaletteSelection(
    crate::palettes::PaletteColor
);


impl PaletteSelection {
    pub const fn from_palette(
        palette: crate::palettes::PaletteColor,
    ) -> Self {

        Self(
            palette
        )
    }


    pub const fn palette(
        self,
    ) -> crate::palettes::PaletteColor {

        self.0
    }


    pub fn name(
        self,
    ) -> String {

        self.0.to_hex()
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AntiAliasingSelection {
    Off,
    Fxaa,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BloomSelection {
    Off,
    Audio,
    Spectral,
    Loudness,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DitheringSelection {
    Off,
    Subtle,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorPrecisionSelection {
    Automatic,
    High,
    Standard,
}


impl ColorPrecisionSelection {
    pub fn from_policy(
        policy: crate::select_render_precision::ColorPrecisionPolicy,
    ) -> Self {
        match policy {
            crate::select_render_precision::ColorPrecisionPolicy::Auto => {
                Self::Automatic
            }

            crate::select_render_precision::ColorPrecisionPolicy::High => {
                Self::High
            }

            crate::select_render_precision::ColorPrecisionPolicy::Standard => {
                Self::Standard
            }
        }
    }


    pub fn policy(
        self,
    ) -> crate::select_render_precision::ColorPrecisionPolicy {
        match self {
            Self::Automatic => {
                crate::select_render_precision::ColorPrecisionPolicy::Auto
            }

            Self::High => {
                crate::select_render_precision::ColorPrecisionPolicy::High
            }

            Self::Standard => {
                crate::select_render_precision::ColorPrecisionPolicy::Standard
            }
        }
    }


    pub fn display_name(
        self,
    ) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::High => "High Precision",
            Self::Standard => "Standard Precision",
        }
    }
}


#[derive(Clone, Debug)]
pub struct ShaderInformation {
    pub policy_name: String,
    pub filename: String,
    pub folder: String,
    pub shader_type: String,
    pub texture_usage: String,
    pub status: String,
}




#[derive(Clone, Debug, PartialEq)]
pub struct ControlConfiguration {
    pub show_splash: bool,
    pub screensaver_enabled: bool,
    pub subtitles: bool,
    pub subtitle_placement: String,
    pub screensaver_display: String,
    pub screensaver_interval_seconds: u64,
    pub screensaver_single_policy_id: Option<i64>,
    pub screensaver_single_policy_name: String,
    pub screensaver_playlist_id: Option<i64>,
    pub screensaver_playlist_name: String,
    pub screensaver_idle_timeout_value: i64,
    pub screensaver_idle_timeout_unit: String,
    pub screensaver_animation_speed: f64,
    pub screensaver_global_texture: String,
    pub screensaver_texture_primitives: i64,
    pub screensaver_global_palette: String,
    pub wallpaper_enabled: bool,
    pub windowshader_enabled: bool,
    pub notifications: bool,
    pub lyrics_enabled: bool,
    pub wallpaper_display_format:
        crate::manage_configuration::WallpaperDisplayFormat,
    pub windowshader_display: String,
    pub windowshader_interval_seconds: u64,
    pub windowshader_single_policy_id: Option<i64>,
    pub windowshader_single_policy_name: String,
    pub windowshader_playlist_id: Option<i64>,
    pub windowshader_playlist_name: String,
    pub windowshader_animation_speed: f64,
    pub windowshader_global_texture: String,
    pub windowshader_texture_primitives: i64,
    pub windowshader_global_palette: String,
    pub wallpaper_display: String,
    pub wallpaper_interval_seconds: u64,
    pub wallpaper_single_policy_id: Option<i64>,
    pub wallpaper_single_policy_name: String,
    pub wallpaper_playlist_id: Option<i64>,
    pub wallpaper_playlist_name: String,
    pub wallpaper_animation_speed: f64,
    pub wallpaper_global_texture: String,
    pub wallpaper_texture_primitives: i64,
    pub wallpaper_global_palette: String,
    pub rendered_fps: i64,
    pub anti_aliasing: String,
    pub dithering: String,
    pub color_precision: String,
    pub render_scale: f64,
}

impl ControlConfiguration {
    pub fn from_config(config: &crate::load_config::Config) -> Self {
        let (
            screensaver_display,
            screensaver_interval_seconds,
            screensaver_single_policy_id,
            screensaver_playlist_id,
        ) = split_display_mode(&config.mode);
        let (
            wallpaper_display,
            wallpaper_interval_seconds,
            wallpaper_single_policy_id,
            wallpaper_playlist_id,
        ) = split_display_mode(&config.wallpaper_mode);

        let (windowshader_display, windowshader_interval_seconds, windowshader_single_policy_id, windowshader_playlist_id) =
            split_display_mode(&config.windowshader_mode);

        let screensaver_single_policy_name =
            policy_name_for_id(&config.screensaver_policies, screensaver_single_policy_id);
        let wallpaper_single_policy_name =
            policy_name_for_id(&config.wallpaper_policies, wallpaper_single_policy_id);
        let windowshader_single_policy_name =
            policy_name_for_id(&config.windowshader_policies, windowshader_single_policy_id);

        let screensaver_playlist_name =
            playlist_name_for_id(screensaver_playlist_id);
        let wallpaper_playlist_name =
            playlist_name_for_id(wallpaper_playlist_id);

        let app_defaults = crate::manage_configuration::load_app_defaults().ok();
        let screensaver_defaults =
            crate::manage_configuration::load_target_defaults("screensaver").ok();
        let wallpaper_defaults =
            crate::manage_configuration::load_target_defaults("wallpaper").ok();
        let windowshader_defaults =
            crate::manage_configuration::load_target_defaults("windowshader").ok();

        let target_texture = |defaults: Option<&crate::manage_configuration::TargetDefaults>,
                              legacy: String| {
            defaults
                .map(|defaults| {
                    if defaults.texture_mode == "specific" {
                        defaults.texture_family.clone().unwrap_or_else(|| "random".to_string())
                    } else {
                        "random".to_string()
                    }
                })
                .unwrap_or(legacy)
        };

        let target_palette = |defaults: Option<&crate::manage_configuration::TargetDefaults>,
                              legacy: String| {
            defaults
                .map(|defaults| {
                    if defaults.palette_mode == "specific" {
                        defaults.palette_color.clone().unwrap_or_else(|| "random".to_string())
                    } else {
                        "random".to_string()
                    }
                })
                .unwrap_or(legacy)
        };

        Self {
            show_splash: app_defaults.as_ref().map(|d| d.show_splash).unwrap_or(true),
            screensaver_enabled: config.screensaver_enabled,
            subtitles: app_defaults.as_ref().map(|d| d.screensaver_subtitles).unwrap_or(config.subtitles),
            subtitle_placement: app_defaults.as_ref().map(|d| d.subtitle_placement.clone()).unwrap_or_else(|| "bottom:center".to_string()),
            screensaver_display,
            screensaver_interval_seconds,
            screensaver_single_policy_id,
            screensaver_single_policy_name,
            screensaver_playlist_id,
            screensaver_playlist_name,
            screensaver_idle_timeout_value: screensaver_defaults.as_ref().and_then(|d| d.idle_timeout_value).unwrap_or(5),
            screensaver_idle_timeout_unit: screensaver_defaults.as_ref().and_then(|d| d.idle_timeout_unit.clone()).unwrap_or_else(|| "minutes".to_string()),
            screensaver_animation_speed: screensaver_defaults.as_ref().map(|d| d.animation_speed).unwrap_or(1.0),
            screensaver_global_texture: target_texture(
                screensaver_defaults.as_ref(),
                config.texture_policy.global_texture.as_ref().map(format_texture_specification).unwrap_or_else(|| "random".to_string()),
            ),
            screensaver_texture_primitives: screensaver_defaults.as_ref().map(|d| d.texture_primitives).unwrap_or(64),
            screensaver_global_palette: target_palette(
                screensaver_defaults.as_ref(),
                config.texture_policy.global_palette.map(|palette| palette.to_hex()).unwrap_or_else(|| "random".to_string()),
            ),
            wallpaper_enabled: config.wallpaper_enabled,
            windowshader_enabled: config.windowshader_enabled,
            windowshader_display,
            windowshader_interval_seconds,
            windowshader_single_policy_id,
            windowshader_single_policy_name,
            windowshader_playlist_id,
            windowshader_playlist_name: playlist_name_for_id(windowshader_playlist_id),
            windowshader_animation_speed: windowshader_defaults.as_ref().map(|d| d.animation_speed).unwrap_or(0.30),
            windowshader_global_texture: target_texture(windowshader_defaults.as_ref(), "random".to_string()),
            windowshader_texture_primitives: windowshader_defaults.as_ref().map(|d| d.texture_primitives).unwrap_or(64),
            windowshader_global_palette: target_palette(windowshader_defaults.as_ref(), "random".to_string()),
            notifications: app_defaults.as_ref().map(|d| d.wallpaper_notifications).unwrap_or(config.wallpaper.notifications),
            lyrics_enabled: app_defaults.as_ref().map(|d| d.lyrics_enabled).unwrap_or(config.lyrics_enabled),
            // Legacy presentation compatibility until the independent target editor lands.
            // Schema v004 no longer stores this field in app_defaults.
            wallpaper_display_format: config.wallpaper_display_format,
            wallpaper_display,
            wallpaper_interval_seconds,
            wallpaper_single_policy_id,
            wallpaper_single_policy_name,
            wallpaper_playlist_id,
            wallpaper_playlist_name,
            wallpaper_animation_speed: wallpaper_defaults.as_ref().map(|d| d.animation_speed).unwrap_or(0.03),
            wallpaper_global_texture: target_texture(
                wallpaper_defaults.as_ref(),
                config.wallpaper_texture_policy.global_texture.as_ref().map(format_texture_specification).unwrap_or_else(|| "random".to_string()),
            ),
            wallpaper_texture_primitives: wallpaper_defaults.as_ref().map(|d| d.texture_primitives).unwrap_or(64),
            wallpaper_global_palette: target_palette(
                wallpaper_defaults.as_ref(),
                config.wallpaper_texture_policy.global_palette.map(|palette| palette.to_hex()).unwrap_or_else(|| "random".to_string()),
            ),
            rendered_fps: app_defaults.as_ref().map(|d| d.rendered_fps).unwrap_or(30),
            anti_aliasing: app_defaults.as_ref().map(|d| d.anti_aliasing.clone()).unwrap_or_else(|| "fxaa".to_string()),
            dithering: app_defaults.as_ref().map(|d| d.dithering.clone()).unwrap_or_else(|| "subtle".to_string()),
            color_precision: app_defaults.as_ref().map(|d| d.color_precision.clone()).unwrap_or_else(|| "auto".to_string()),
            render_scale: app_defaults.as_ref().map(|d| d.render_scale).unwrap_or(1.0),
        }
    }
}

fn policy_name_for_id(
    policies: &[crate::load_config::ShaderPolicy],
    policy_id: Option<i64>,
) -> String {

    let Some(policy_id) =
        policy_id
    else {
        return String::new();
    };

    policies
        .iter()
        .find(
            |policy| {
                policy.policy_id == policy_id
            }
        )
        .map(
            |policy| {
                policy.policy_key.clone()
            }
        )
        .unwrap_or_default()
}


fn playlist_name_for_id(
    playlist_id: Option<i64>,
) -> String {
    let Some(playlist_id) = playlist_id else {
        return String::new();
    };

    crate::manage_playlists::list_playlists()
        .ok()
        .and_then(
            |playlists| {
                playlists
                    .into_iter()
                    .find(
                        |playlist| {
                            playlist.playlist_id == playlist_id
                        }
                    )
            }
        )
        .map(
            |playlist| {
                playlist.playlist_name
            }
        )
        .unwrap_or_default()
}


fn split_display_mode(
    mode: &str,
) -> (String, u64, Option<i64>, Option<i64>) {

    const DEFAULT_INTERVAL_SECONDS: u64 =
        600;

    let parts: Vec<&str> =
        mode.split(':').collect();

    let name =
        parts
            .first()
            .copied()
            .unwrap_or("random")
            .trim()
            .to_ascii_lowercase();

    match name.as_str() {
        "ordered"
        | "random" => (
            name,
            parts
                .get(1)
                .and_then(
                    |value| {
                        value.trim().parse::<u64>().ok()
                    }
                )
                .filter(
                    |value| {
                        *value > 0
                    }
                )
                .unwrap_or(
                    DEFAULT_INTERVAL_SECONDS
                ),
            None,
            None,
        ),

        "single" => (
            "single".to_string(),
            DEFAULT_INTERVAL_SECONDS,
            parts
                .get(1)
                .and_then(
                    |value| {
                        value.trim().parse::<i64>().ok()
                    }
                )
                .filter(
                    |value| {
                        *value > 0
                    }
                ),
            None,
        ),

        "playlist" => (
            "playlist".to_string(),
            parts
                .get(2)
                .and_then(
                    |value| {
                        value.trim().parse::<u64>().ok()
                    }
                )
                .filter(
                    |value| {
                        *value > 0
                    }
                )
                .unwrap_or(
                    DEFAULT_INTERVAL_SECONDS
                ),
            None,
            parts
                .get(1)
                .and_then(
                    |value| {
                        value.trim().parse::<i64>().ok()
                    }
                )
                .filter(
                    |value| {
                        *value > 0
                    }
                ),
        ),

        _ => (
            "random".to_string(),
            DEFAULT_INTERVAL_SECONDS,
            None,
            None,
        ),
    }
}

fn format_texture_specification(
    texture: &crate::parse_texture_specification::TextureSpecification,
) -> String {
    if texture.count_was_explicit {
        format!(
            "{}:{}",
            texture.family.name(),
            texture.requested_primitive_count,
        )
    } else {
        texture.family.name().to_string()
    }
}

#[derive(Clone, Debug)]
pub struct PolicyDisplayRow {
    pub policy_id: i64,
    pub shader_id: i64,
    pub source_hash: Option<String>,
    pub policy_key: String,
    pub filename: String,
    pub full_path: String,
    pub accessible: bool,
    pub validation_status: String,
    pub validation_reason: Option<String>,
    pub validation_message: Option<String>,
    pub texture: bool,
    pub policy_target: PolicyTarget,
    pub unassigned: bool,
    pub shader_added_local: String,
    pub policy_created_local: String,
    pub policy_modified_local: String,
}

fn display_local_timestamp(value: &str) -> String {
    let Some((date, time)) = value.split_once(' ') else {
        return value.to_string();
    };

    let mut parts = time.split(':');
    let Some(hour_text) = parts.next() else {
        return value.to_string();
    };
    let Some(minute) = parts.next() else {
        return value.to_string();
    };
    let Some(second) = parts.next() else {
        return value.to_string();
    };

    let Ok(hour) = hour_text.parse::<u32>() else {
        return value.to_string();
    };

    if hour > 23 {
        return value.to_string();
    }

    let suffix = if hour < 12 { "AM" } else { "PM" };
    let display_hour = match hour % 12 {
        0 => 12,
        other => other,
    };

    format!(
        "{} {}:{}:{} {}",
        date, display_hour, minute, second, suffix,
    )
}

fn editor_runtime_text_with_values(
    key: &str,
    values: &[String],
) -> String {
    const PARAMETER_NAMES: [&str; 6] = [
        "value1",
        "value2",
        "value3",
        "value4",
        "value5",
        "value6",
    ];

    let parameters: Vec<(&str, &str)> =
        PARAMETER_NAMES
            .iter()
            .copied()
            .zip(values.iter().map(String::as_str))
            .collect();

    crate::manage_localization::runtime_text_with_params(
        key,
        &parameters,
    )
}


impl PolicyDisplayRow {
    pub fn shader_renderable(&self) -> bool {
        self.accessible
            && self.validation_status.eq_ignore_ascii_case("valid")
    }

    pub fn shader_status_tooltip(&self) -> String {
        if !self.accessible {
            return editor_runtime_text_with_values("editor.shader_file_cannot_be_accessed", &[format!("{}", self.full_path)]);
        }

        if self.validation_status.eq_ignore_ascii_case("rejected") {
            let compile_error =
                self.validation_reason
                    .as_deref()
                    .is_some_and(
                        |reason| {
                            reason.eq_ignore_ascii_case("compile_error")
                        }
                    );

            let status =
                if compile_error {
                    "Compile Error"
                } else {
                    "Rejected"
                };

            let reason = self.validation_message.clone()
                .or_else(|| self.validation_reason.clone())
                .unwrap_or_else(|| crate::manage_localization::runtime_text("editor.shader_validation_failed"));

            return editor_runtime_text_with_values("editor.shader_cannot_be_rendered_status_reason_see_screenshaver_log_for", &[format!("{}", status), format!("{}", reason)]);
        }

        if !self.validation_status.eq_ignore_ascii_case("valid") {
            let reason = self.validation_message.clone()
                .or_else(|| self.validation_reason.clone())
                .unwrap_or_else(|| crate::manage_localization::runtime_text("editor.shader_validation_state_is_unavailable"));

            return editor_runtime_text_with_values("editor.shader_cannot_be_rendered_status_reason_see_screenshaver_log_for", &[format!("{}", self.validation_status), format!("{}", reason)]);
        }

        if self.unassigned {
            return crate::manage_localization::runtime_text("editor.unassigned_policy_this_shader_cannot_be_rendered_until_its_policy")
                .to_string();
        }

        editor_runtime_text_with_values("editor.shader_is_accessible_and_validated", &[format!("{}", self.full_path)])
    }
}

#[derive(Clone, Debug)]
pub struct BulkCreateCandidate {
    pub path: PathBuf,
    pub forced_target: Option<PolicyTarget>,
    pub texture_required: bool,
}


#[derive(Clone, Debug)]
pub struct BulkCreateRequest {
    pub candidates: Vec<BulkCreateCandidate>,
    pub external_target: Option<PolicyTarget>,
    pub rejected_count: usize,
}


#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyRowReference {
    pub policy_id: i64,
    pub policy_key: String,
    pub filename: String,
    pub full_path: String,
    pub policy_target: PolicyTarget,
    pub unassigned: bool,
}


#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyListStateSnapshot {
    pub sort_column: String,
    pub sort_ascending: bool,
    pub selected_policy_row: Option<PolicyRowReference>,
    pub window_x: Option<i32>,
    pub window_y: Option<i32>,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyRowCommand {
    Edit,
    ClonePolicy,
    RenamePolicy,
    RefreshShader,
    MoveToScreensavers,
    MoveToWallpapers,
    DeletePolicy,
    DeleteShader,
}


#[derive(Clone, Debug)]
struct PendingConfirmation {
    row: PolicyRowReference,
    command: PolicyRowCommand,
}


#[derive(Clone, Debug)]
struct PendingPolicyClone {
    row: PolicyRowReference,
    policy_name: String,
    validation_message: String,
}


#[derive(Clone, Debug)]
struct PendingPolicyRename {
    row: PolicyRowReference,
    policy_name: String,
    validation_message: String,
}


#[derive(Clone, Debug)]
struct PendingPlaylistCreate {
    playlist_name: String,
    description: String,
    validation_message: String,
}


#[derive(Clone, Debug)]
struct PendingPlaylistEdit {
    playlist_id: i64,
    playlist_name: String,
    description: String,
    validation_message: String,
}


#[derive(Clone, Debug)]
struct PendingPlaylistDelete {
    playlist_id: i64,
    playlist_name: String,
}

#[derive(Clone, Debug)]
struct PendingPlaylistAddPolicy {
    choose_destination: bool,
    playlist_id: Option<i64>,
    playlist_name: String,
    description: String,
    validation_message: String,
    selected_ids: std::collections::HashSet<i64>,
    existing_ids: std::collections::HashSet<i64>,
    filter: String,
    available_only: bool,
}


#[derive(Clone, Debug)]
struct PendingPolicyAddToPlaylist {
    row: PolicyRowReference,
    playlist_id: Option<i64>,
}


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BulkBooleanSelection {
    #[default]
    Unchanged,
    True,
    False,
}

impl BulkBooleanSelection {
    fn display_name(self) -> String {
        match self {
            Self::Unchanged => crate::manage_localization::runtime_text("post.common.unchanged"),
            Self::True => crate::manage_localization::runtime_text("qbe.boolean.true"),
            Self::False => crate::manage_localization::runtime_text("qbe.boolean.false"),
        }
    }

    fn value(self) -> Option<bool> {
        match self {
            Self::Unchanged => None,
            Self::True => Some(true),
            Self::False => Some(false),
        }
    }

    fn applies(self) -> bool {
        !matches!(self, Self::Unchanged)
    }
}


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BulkEditChanges {
    pub policy_target: bool,
    pub fps: bool,
    pub animation_speed: bool,
    pub starting_offset: bool,
    pub render_scale: bool,
    pub texture: bool,
    pub palette: bool,
    pub primitive_count: bool,
    pub anti_aliasing: bool,
    pub dithering: bool,
    pub color_precision: bool,
    pub bloom: bool,
    pub audio_motion: bool,
    pub bloom_intensity: bool,
    pub bloom_saturation: bool,
    pub bloom_threshold: bool,
    pub bloom_frequency_rotation: bool,
    pub bloom_frequency_invert: bool,
    pub invert_colors: bool,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub hue_rotation: bool,
}

impl BulkEditChanges {
    pub fn any(self) -> bool {
        self.policy_target
            || self.fps
            || self.animation_speed
            || self.starting_offset
            || self.render_scale
            || self.texture
            || self.palette
            || self.primitive_count
            || self.anti_aliasing
            || self.dithering
            || self.color_precision
            || self.bloom
            || self.audio_motion
            || self.bloom_intensity
            || self.bloom_saturation
            || self.bloom_threshold
            || self.bloom_frequency_rotation
            || self.bloom_frequency_invert
            || self.invert_colors
            || self.flip_horizontal
            || self.flip_vertical
            || self.hue_rotation
    }
}


#[derive(Clone, Debug)]
pub struct EditorOutput {
    pub fps: u32,
    pub animation_speed: f32,
    pub starting_offset_seconds: f32,

    // Transient Control Center interaction state. True only while the
    // Starting Offset slider is actively being dragged.
    pub starting_offset_dragging: bool,

    pub render_scale: f32,
    pub policy_target: Option<PolicyTarget>,
    pub texture: TextureSelection,
    pub palette: PaletteSelection,
    pub primitive_count: u32,
    pub anti_aliasing: AntiAliasingSelection,
    pub dithering: DitheringSelection,
    pub color_precision: ColorPrecisionSelection,
    pub bloom: BloomSelection,
    pub audio_motion: crate::render_audio_motion::AudioMotionEffect,
    pub bloom_intensity: f32,
    pub bloom_saturation: f32,
    pub bloom_threshold: f32,
    pub bloom_frequency_rotation: f32,
    pub bloom_frequency_invert: bool,
    pub invert_colors: bool,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub hue_rotation: f32,
    pub policy_target_change_requested: Option<PolicyTarget>,
    pub save_requested: bool,
    pub bulk_save_requested: bool,
    pub bulk_edit_changes: BulkEditChanges,
    pub bulk_selected_policy_rows:
        Vec<PolicyRowReference>,
    pub cancel_requested: bool,
    pub delete_requested: bool,
    pub browse_shader_requested: bool,
    pub export_destination_browse_requested: Option<PathBuf>,
    pub import_archive_browse_requested: Option<PathBuf>,
    pub restore_archive_browse_requested: Option<PathBuf>,
    pub manage_assignments_open_requested: bool,
    pub manage_assignments_create_requested: Option<Vec<crate::assign_shader_policies::ManagedAssignmentRow>>,
    pub bulk_create_browse_requested: bool,
    pub bulk_create_requested:
        Option<BulkCreateRequest>,
    pub recent_shader_requested: Option<usize>,
    pub clear_recent_files_requested: bool,
    pub refresh_shader_requested: bool,
    pub policy_row_command_requested:
        Option<(PolicyRowReference, PolicyRowCommand)>,
    pub clone_policy_requested:
        Option<(PolicyRowReference, String)>,
    pub rename_policy_requested:
        Option<(PolicyRowReference, String)>,
    pub control_configuration: Option<ControlConfiguration>,
    pub policy_dirty: bool,
    pub control_configuration_dirty: bool,
    pub control_configuration_save_requested: bool,
    pub exit_after_save_requested: bool,
    pub exit_discard_requested: bool,
    pub window_open: bool,
}


#[derive(Clone, Copy)]
struct EditorConfiguration {
    fps: u32,
    animation_speed: f32,
    starting_offset_seconds: f32,
    render_scale: f32,
    policy_target: Option<PolicyTarget>,
    texture: TextureSelection,
    palette: PaletteSelection,
    primitive_count: u32,
    anti_aliasing: AntiAliasingSelection,
    dithering: DitheringSelection,
    color_precision: ColorPrecisionSelection,
    bloom: BloomSelection,
    audio_motion: crate::render_audio_motion::AudioMotionEffect,
    bloom_intensity: f32,
    bloom_saturation: f32,
    bloom_threshold: f32,
    bloom_frequency_rotation: f32,
    bloom_frequency_invert: bool,
    invert_colors: bool,
    flip_horizontal: bool,
    flip_vertical: bool,
    hue_rotation: f32,
}


impl EditorConfiguration {
    fn new(
        fps: u32,
        animation_speed: f32,
        starting_offset_seconds: f32,
        render_scale: f32,
        policy_target: Option<PolicyTarget>,
        texture: TextureSelection,
        palette: PaletteSelection,
        primitive_count: u32,
        anti_aliasing: AntiAliasingSelection,
        dithering: DitheringSelection,
        color_precision: ColorPrecisionSelection,
        bloom: BloomSelection,
        audio_motion: crate::render_audio_motion::AudioMotionEffect,
        bloom_intensity: f32,
        bloom_saturation: f32,
        bloom_threshold: f32,
        bloom_frequency_rotation: f32,
        bloom_frequency_invert: bool,
        invert_colors: bool,
        flip_horizontal: bool,
        flip_vertical: bool,
        hue_rotation: f32,
    ) -> Self {

        Self {
            fps,
            animation_speed:
                normalize_editor_float(
                    animation_speed
                ),
            starting_offset_seconds:
                normalize_starting_offset(
                    starting_offset_seconds
                ),
            render_scale:
                normalize_editor_float(
                    render_scale
                ),
            policy_target,
            texture,
            palette,
            primitive_count,
            anti_aliasing,
            dithering,
            color_precision,
            bloom,
            audio_motion,
            bloom_intensity:
                normalize_editor_float(
                    bloom_intensity
                ),
            bloom_saturation:
                normalize_editor_float(
                    bloom_saturation
                ),
            bloom_threshold:
                normalize_editor_float(
                    bloom_threshold
                ),
            bloom_frequency_rotation:
                normalize_editor_float(
                    bloom_frequency_rotation
                ),
            bloom_frequency_invert,
            invert_colors,
            flip_horizontal,
            flip_vertical,
            hue_rotation:
                normalize_editor_float(hue_rotation),
        }
    }


    fn bulk_changes_from(
        self,
        baseline: Self,
    ) -> BulkEditChanges {
        BulkEditChanges {
            policy_target:
                self.policy_target != baseline.policy_target,
            fps:
                self.fps != baseline.fps,
            animation_speed:
                (self.animation_speed - baseline.animation_speed).abs() > 0.0001,
            starting_offset:
                (self.starting_offset_seconds - baseline.starting_offset_seconds).abs() > 0.0001,
            render_scale:
                (self.render_scale - baseline.render_scale).abs() > 0.0001,
            texture:
                self.texture != baseline.texture,
            palette:
                self.palette != baseline.palette,
            primitive_count:
                self.primitive_count != baseline.primitive_count,
            anti_aliasing:
                self.anti_aliasing != baseline.anti_aliasing,
            dithering:
                self.dithering != baseline.dithering,
            color_precision:
                self.color_precision != baseline.color_precision,
            bloom:
                self.bloom != baseline.bloom,
            audio_motion:
                self.audio_motion != baseline.audio_motion,
            bloom_intensity:
                (self.bloom_intensity - baseline.bloom_intensity).abs() > 0.0001,
            bloom_saturation:
                (self.bloom_saturation - baseline.bloom_saturation).abs() > 0.0001,
            bloom_threshold:
                (self.bloom_threshold - baseline.bloom_threshold).abs() > 0.0001,
            bloom_frequency_rotation:
                (self.bloom_frequency_rotation - baseline.bloom_frequency_rotation).abs() > 0.0001,
            bloom_frequency_invert:
                self.bloom_frequency_invert != baseline.bloom_frequency_invert,
            invert_colors:
                self.invert_colors != baseline.invert_colors,
            flip_horizontal:
                self.flip_horizontal != baseline.flip_horizontal,
            flip_vertical:
                self.flip_vertical != baseline.flip_vertical,
            hue_rotation:
                (self.hue_rotation - baseline.hue_rotation).abs() > 0.0001,
        }
    }


    fn differs_from(
        self,
        other: Self,
    ) -> bool {

        self.fps
            != other.fps
            || (
                self.animation_speed
                    - other.animation_speed
            )
                .abs()
                > 0.0001
            || (
                self.starting_offset_seconds
                    - other.starting_offset_seconds
            )
                .abs()
                > 0.0001
            || (
                self.render_scale
                    - other.render_scale
            )
                .abs()
                > 0.0001
            || self.policy_target
                != other.policy_target
            || self.texture
                != other.texture
            || self.palette
                != other.palette
            || self.primitive_count
                != other.primitive_count
            || self.anti_aliasing
                != other.anti_aliasing
            || self.dithering
                != other.dithering
            || self.color_precision
                != other.color_precision
            || self.bloom
                != other.bloom
            || self.audio_motion
                != other.audio_motion
            || (self.bloom_intensity
                - other.bloom_intensity)
                .abs()
                > 0.0001
            || (self.bloom_saturation
                - other.bloom_saturation)
                .abs()
                > 0.0001
            || (self.bloom_threshold
                - other.bloom_threshold)
                .abs()
                > 0.0001
            || (self.bloom_frequency_rotation
                - other.bloom_frequency_rotation)
                .abs()
                > 0.0001
            || self.bloom_frequency_invert != other.bloom_frequency_invert
            || self.invert_colors != other.invert_colors
            || self.flip_horizontal != other.flip_horizontal
            || self.flip_vertical != other.flip_vertical
            || (self.hue_rotation - other.hue_rotation).abs() > 0.0001
    }
}


/// Minimal egui integration for the first graphical-window checkpoint.
///
/// This owns only the egui context, OpenGL painter, pointer events, and the
/// empty movable/resizable window. Shader controls are intentionally omitted.
pub struct EditWindowOverlay {
    context:
        egui::Context,

    painter:
        egui_glow::Painter,

    branding_texture:
        egui::TextureHandle,

    branding_aspect_ratio:
        f32,

    texture_thumbnail:
        Option<egui::TextureHandle>,

    texture_thumbnail_key:
        Option<(TextureSelection, PaletteSelection, u32)>,

    pending_events:
        Vec<egui::Event>,

    pointer_position:
        egui::Pos2,

    opened_at:
        Instant,

    window_open:
        bool,

    window_position:
        Option<egui::Pos2>,

    persisted_window_position:
        Option<(i32, i32)>,

    window_position_changed_at:
        Option<Instant>,

    close_requested:
        bool,

    pending_exit_confirmation:
        bool,

    pending_bulk_save_confirmation:
        bool,

    manage_assignments: Option<Vec<crate::assign_shader_policies::ManagedAssignmentRow>>,
    manage_filter: String,
    manage_missing_only: bool,
    manage_confirmation_open: bool,

    pending_bulk_create_candidates:
        Option<Vec<BulkCreateCandidate>>,

    pending_bulk_create_rejected_count:
        usize,

    pending_bulk_create_external_target:
        Option<PolicyTarget>,

    policy_creation_pending:
        bool,

    pixels_per_point:
        f32,

    dock_height: f32,

    displayed_fps:
        Option<u32>,

    displayed_animation_speed:
        Option<f32>,

    displayed_starting_offset_seconds:
        Option<f32>,

    displayed_render_scale:
        Option<f32>,

    initial_configuration:
        Option<EditorConfiguration>,

    policy_target:
        Option<PolicyTarget>,

    status_message:
        String,

    texture:
        TextureSelection,

    palette:
        PaletteSelection,

    palette_hex_input:
        String,

    color_picker_preview:
        egui::Color32,

    primitive_count:
        u32,

    anti_aliasing:
        AntiAliasingSelection,

    dithering:
        DitheringSelection,

    color_precision:
        ColorPrecisionSelection,

    bloom:
        BloomSelection,

    audio_motion:
        crate::render_audio_motion::AudioMotionEffect,

    bloom_intensity:
        f32,

    bloom_saturation:
        f32,

    bloom_threshold:
        f32,

    bloom_frequency_rotation:
        f32,

    bloom_frequency_invert:
        bool,

    invert_colors:
        bool,

    flip_horizontal:
        bool,

    flip_vertical:
        bool,

    hue_rotation:
        f32,

    active_tab:
        EditorTab,

    selected_playlist_id:
        Option<i64>,

    pending_playlist_create:
        Option<PendingPlaylistCreate>,

    pending_playlist_edit:
        Option<PendingPlaylistEdit>,

    pending_playlist_delete:
        Option<PendingPlaylistDelete>,

    selected_playlist_policy_id:
        Option<i64>,

    playlist_sort_primary:
        Option<PlaylistSortColumn>,

    playlist_sort_primary_ascending:
        bool,

    playlist_sort_secondary:
        Option<PlaylistSortColumn>,

    playlist_sort_secondary_ascending:
        bool,

    pending_playlist_add_policy:
        Option<PendingPlaylistAddPolicy>,

    policy_sort_column:
        PolicySortColumn,

    policy_sort_ascending:
        bool,

    selected_policy_row:
        Option<PolicyRowReference>,

    // When a clone is created, Control Center temporarily focuses the new
    // policy without changing the persisted last-edited policy in state.json.
    // Outer Some means transient focus is active; the inner Option preserves
    // the selection that was persistent before cloning.
    transient_policy_selection_persisted_row:
        Option<Option<PolicyRowReference>>,

    restore_selected_policy_scroll:
        bool,

    bulk_selected_policy_rows:
        Vec<PolicyRowReference>,

    bulk_edit_baseline:
        Option<EditorConfiguration>,

    bulk_bloom_frequency_invert:
        BulkBooleanSelection,

    bulk_invert_colors:
        BulkBooleanSelection,

    bulk_flip_horizontal:
        BulkBooleanSelection,

    bulk_flip_vertical:
        BulkBooleanSelection,

    // Bulk Edit intent for numeric slider controls is independent of the
    // displayed numeric value.  The value cell explicitly opts each field
    // into or out of the bulk operation; its slider remains disabled until
    // that intent is active.
    bulk_fps_selected:
        bool,

    bulk_animation_speed_selected:
        bool,

    bulk_starting_offset_selected:
        bool,

    bulk_render_scale_selected:
        bool,

    bulk_bloom_intensity_selected:
        bool,

    bulk_bloom_saturation_selected:
        bool,

    bulk_bloom_threshold_selected:
        bool,

    bulk_bloom_frequency_rotation_selected:
        bool,

    // Bulk Edit intent for categorical post-processing controls.
    bulk_anti_aliasing_selected:
        bool,

    bulk_dithering_selected:
        bool,

    bulk_color_precision_selected:
        bool,

    bulk_bloom_selected:
        bool,

    bulk_audio_motion_selected:
        bool,

    bulk_hue_rotation_selected:
        bool,

    pending_policy_navigation:
        Option<PolicyNavigation>,

    pending_confirmation:
        Option<PendingConfirmation>,

    pending_policy_clone:
        Option<PendingPolicyClone>,

    pending_policy_rename:
        Option<PendingPolicyRename>,

    pending_policy_add_to_playlist:
        Option<PendingPolicyAddToPlaylist>,

    qbe_state:
        crate::qbe_layout::QbeLayoutState,

    quick_policy_target: Option<PolicyTarget>,

    qbe_policy_ids:
        Option<Vec<i64>>,

    qbe_returned_count:
        usize,

    qbe_total_count:
        usize,

    control_configuration:
        Option<ControlConfiguration>,

    control_configuration_baseline:
        Option<ControlConfiguration>,

    shift_held:
        bool,

    fps_drag_state:
        Option<SliderDragState>,

    animation_speed_drag_state:
        Option<SliderDragState>,

    starting_offset_drag_state:
        Option<SliderDragState>,

    render_scale_drag_state:
        Option<SliderDragState>,

    bloom_intensity_drag_state:
        Option<SliderDragState>,

    bloom_saturation_drag_state:
        Option<SliderDragState>,

    bloom_threshold_drag_state:
        Option<SliderDragState>,

    bloom_frequency_rotation_drag_state:
        Option<SliderDragState>,

    hue_rotation_drag_state:
        Option<SliderDragState>,
}


// ============================================================
// MAIN WINDOW
// ============================================================
// Copy/paste replacement boundary for this editor section.

impl EditWindowOverlay {
    pub fn new(
        video: &sdl2::VideoSubsystem,
    ) -> Result<Self, String> {

        let glow_context =
            unsafe {
                glow::Context::from_loader_function(
                    |symbol| {
                        video.gl_get_proc_address(
                            symbol
                        ) as *const _
                    }
                )
            };


        let painter =
            egui_glow::Painter::new(
                Arc::new(
                    glow_context
                ),
                "",
                None,
                false,
            )
            .map_err(
                |error| {
                    editor_runtime_text_with_values("editor.unable_to_create_egui_opengl_painter", &[format!("{}", error)])
                }
            )?;


        let context =
            egui::Context::default();

        configure_editor_fonts(&context, "EFFECTS");



        #[cfg(debug_assertions)]
        {
            context.style_mut(
                |style| {
                    style.debug.show_unaligned =
                        false;
                }
            );
        }


        let branding_image =
            image::load_from_memory(
                CONTROL_CENTER_BRANDING_IMAGE
            )
            .map_err(
                |error| {
                    editor_runtime_text_with_values("editor.unable_to_decode_embedded_control_center_branding_image", &[format!("{}", error)])
                }
            )?
            .to_rgba8();


        let branding_width =
            branding_image.width();

        let branding_height =
            branding_image.height();


        if branding_width == 0
            || branding_height == 0
        {
            return Err(
                crate::manage_localization::runtime_text("editor.embedded_control_center_branding_image_has_invalid_dimensions")
                    .to_string()
            );
        }


        let branding_aspect_ratio =
            branding_width as f32
                / branding_height as f32;


        let branding_color_image =
            egui::ColorImage::from_rgba_unmultiplied(
                [
                    branding_width as usize,
                    branding_height as usize,
                ],
                branding_image.as_raw(),
            );


        let branding_texture =
            context.load_texture(
                "screenshaver_control_center_branding",
                branding_color_image,
                egui::TextureOptions::LINEAR,
            );


        Ok(
            Self {
                context,

                painter,

                branding_texture,

                branding_aspect_ratio,

                texture_thumbnail:
                    None,

                texture_thumbnail_key:
                    None,

                pending_events:
                    Vec::new(),

                pointer_position:
                    egui::Pos2::ZERO,

                opened_at:
                    Instant::now(),

                window_open:
                    true,

                window_position:
                    None,

                persisted_window_position:
                    None,

                window_position_changed_at:
                    None,

                close_requested:
                    false,

                pending_exit_confirmation:
                    false,

                pending_bulk_save_confirmation:
                    false,

                manage_assignments: None,
            manage_filter: String::new(),
            manage_missing_only: false,
            manage_confirmation_open: false,
            pending_bulk_create_candidates:
                    None,

                pending_bulk_create_rejected_count:
                    0,

                pending_bulk_create_external_target:
                    None,

                policy_creation_pending:
                    false,

                pixels_per_point:
                    1.0,

                dock_height: crate::edit_shader::CONTROL_CENTER_DOCK_HEIGHT as f32,

                displayed_fps:
                    None,

                displayed_animation_speed:
                    None,

                displayed_starting_offset_seconds:
                    None,

                displayed_render_scale:
                    None,

                initial_configuration:
                    None,

                policy_target:
                    None,

                status_message:
                    "Ready".to_string(),

                texture:
                    TextureSelection::Marble,

                palette:
                    PaletteSelection::from_palette(
                        crate::palettes::PaletteColor::new(
                            99,
                            119,
                            134,
                        )
                    ),

                palette_hex_input:
                    crate::palettes::PaletteColor::new(
                        99,
                        119,
                        134,
                    )
                    .to_hex(),

                color_picker_preview:
                    egui::Color32::from_rgb(
                        99,
                        119,
                        134,
                    ),

                primitive_count:
                    32,

                anti_aliasing:
                    AntiAliasingSelection::Off,

                dithering:
                    DitheringSelection::Off,

                color_precision:
                    ColorPrecisionSelection::Automatic,

                bloom:
                    BloomSelection::Off,

                audio_motion:
                    crate::render_audio_motion::AudioMotionEffect::Off,

                bloom_intensity:
                    crate::render_bloom::BLOOM_INTENSITY_DEFAULT,
                bloom_saturation:
                    crate::render_bloom::BLOOM_SATURATION_DEFAULT,
                bloom_threshold:
                    crate::render_bloom::BLOOM_THRESHOLD_DEFAULT,
                bloom_frequency_rotation:
                    crate::render_bloom::BLOOM_FREQUENCY_ROTATION_DEFAULT,
                bloom_frequency_invert:
                    crate::render_bloom::BLOOM_FREQUENCY_INVERT_DEFAULT,
                invert_colors:
                    false,

                flip_horizontal:
                    false,

                flip_vertical:
                    false,

                hue_rotation:
                    crate::postprocess_shader::HUE_ROTATION_DEFAULT,

                active_tab:
                    EditorTab::Policies,

                selected_playlist_id:
                    None,

                pending_playlist_create:
                    None,

                pending_playlist_edit:
                    None,

                pending_playlist_delete:
                    None,

                selected_playlist_policy_id:
                    None,

                playlist_sort_primary:
                    None,

                playlist_sort_primary_ascending:
                    true,

                playlist_sort_secondary:
                    None,

                playlist_sort_secondary_ascending:
                    true,

                pending_playlist_add_policy:
                    None,

                policy_sort_column:
                    PolicySortColumn::Filename,

                policy_sort_ascending:
                    true,

                selected_policy_row:
                    None,

                transient_policy_selection_persisted_row:
                    None,

                restore_selected_policy_scroll:
                    false,

                bulk_selected_policy_rows:
                    Vec::new(),

                bulk_edit_baseline:
                    None,

                bulk_bloom_frequency_invert:
                    BulkBooleanSelection::Unchanged,

                bulk_invert_colors:
                    BulkBooleanSelection::Unchanged,

                bulk_flip_horizontal:
                    BulkBooleanSelection::Unchanged,

                bulk_flip_vertical:
                    BulkBooleanSelection::Unchanged,

                bulk_fps_selected:
                    false,

                bulk_animation_speed_selected:
                    false,

                bulk_starting_offset_selected:
                    false,

                bulk_render_scale_selected:
                    false,

                bulk_bloom_intensity_selected:
                    false,

                bulk_bloom_saturation_selected:
                    false,

                bulk_bloom_threshold_selected:
                    false,

                bulk_bloom_frequency_rotation_selected:
                    false,

                bulk_anti_aliasing_selected:
                    false,

                bulk_dithering_selected:
                    false,

                bulk_color_precision_selected:
                    false,

                bulk_bloom_selected:
                    false,

                bulk_audio_motion_selected:
                    false,

                bulk_hue_rotation_selected:
                    false,

                pending_policy_navigation:
                    None,

                pending_confirmation:
                    None,

                pending_policy_clone:
                    None,

                pending_policy_rename:
                    None,

                pending_policy_add_to_playlist:
                    None,

                qbe_state:
                    crate::qbe_layout::QbeLayoutState::default(),

                quick_policy_target: None,

                qbe_policy_ids:
                    None,

                qbe_returned_count:
                    0,

                qbe_total_count:
                    0,

                control_configuration:
                    None,

                control_configuration_baseline:
                    None,

                shift_held:
                    false,

                fps_drag_state:
                    None,

                animation_speed_drag_state:
                    None,

                starting_offset_drag_state:
                    None,

                render_scale_drag_state:
                    None,

                bloom_intensity_drag_state:
                    None,
                bloom_saturation_drag_state:
                    None,
                bloom_threshold_drag_state:
                    None,

                bloom_frequency_rotation_drag_state:
                    None,

                hue_rotation_drag_state:
                    None,
            }
        )
    }


    pub fn handle_event(
        &mut self,
        event: &Event,
    ) {

        match *event {
            Event::MouseMotion {
                x,
                y,
                ..
            } => {
                self.pointer_position =
                    egui::pos2(
                        x as f32
                            / self.pixels_per_point,
                        y as f32
                            / self.pixels_per_point,
                    );

                self.pending_events.push(
                    egui::Event::PointerMoved(
                        self.pointer_position
                    )
                );
            }

            Event::MouseButtonDown {
                mouse_btn,
                x,
                y,
                ..
            } => {
                self.push_pointer_button(
                    mouse_btn,
                    x,
                    y,
                    true,
                );
            }

            Event::MouseButtonUp {
                mouse_btn,
                x,
                y,
                ..
            } => {
                self.push_pointer_button(
                    mouse_btn,
                    x,
                    y,
                    false,
                );
            }

            Event::MouseWheel {
                y,
                ..
            } => {
                self.pending_events.push(
                    egui::Event::MouseWheel {
                        unit:
                            egui::MouseWheelUnit::Line,

                        delta:
                            egui::vec2(
                                0.0,
                                y as f32,
                            ),

                        modifiers:
                            egui::Modifiers {
                                shift:
                                    self.shift_held,

                                ..Default::default()
                            },
                    }
                );
            }

            Event::KeyDown {
                keycode:
                    Some(keycode),
                repeat,
                ..
            } if self.active_tab == EditorTab::Policies
                && matches!(
                    keycode,
                    Keycode::Home
                        | Keycode::End
                        | Keycode::Up
                        | Keycode::Down
                        | Keycode::PageUp
                        | Keycode::PageDown
                ) =>
            {
                let navigation =
                    match keycode {
                        Keycode::Home =>
                            PolicyNavigation::First,

                        Keycode::End =>
                            PolicyNavigation::Last,

                        Keycode::Up =>
                            PolicyNavigation::Previous,

                        Keycode::Down =>
                            PolicyNavigation::Next,

                        Keycode::PageUp =>
                            PolicyNavigation::PagePrevious,

                        Keycode::PageDown =>
                            PolicyNavigation::PageNext,

                        _ =>
                            unreachable!(),
                    };

                // SDL key-repeat is useful here: holding an arrow key should
                // continue moving through the policy list.
                let _ =
                    repeat;

                self.pending_policy_navigation =
                    Some(
                        navigation
                    );
            }

            Event::TextInput {
                ref text,
                ..
            } => {
                self.pending_events.push(
                    egui::Event::Text(
                        text.clone()
                    )
                );
            }

            Event::KeyDown {
                keycode:
                    Some(keycode),
                repeat,
                ..
            } if matches!(
                keycode,
                Keycode::Backspace
                    | Keycode::Delete
                    | Keycode::Left
                    | Keycode::Right
                    | Keycode::Return
                    | Keycode::KpEnter
                    | Keycode::Escape
                    | Keycode::Tab
            ) =>
            {
                let key =
                    match keycode {
                        Keycode::Backspace =>
                            egui::Key::Backspace,

                        Keycode::Delete =>
                            egui::Key::Delete,

                        Keycode::Left =>
                            egui::Key::ArrowLeft,

                        Keycode::Right =>
                            egui::Key::ArrowRight,

                        Keycode::Return
                        | Keycode::KpEnter =>
                            egui::Key::Enter,

                        Keycode::Escape =>
                            egui::Key::Escape,

                        Keycode::Tab =>
                            egui::Key::Tab,

                        _ =>
                            unreachable!(),
                    };

                self.pending_events.push(
                    egui::Event::Key {
                        key,
                        physical_key:
                            None,
                        pressed:
                            true,
                        repeat,
                        modifiers:
                            egui::Modifiers {
                                shift:
                                    self.shift_held,

                                ..Default::default()
                            },
                    }
                );
            }

            Event::KeyUp {
                keycode:
                    Some(keycode),
                ..
            } if matches!(
                keycode,
                Keycode::Backspace
                    | Keycode::Delete
                    | Keycode::Left
                    | Keycode::Right
                    | Keycode::Return
                    | Keycode::KpEnter
                    | Keycode::Escape
                    | Keycode::Tab
            ) =>
            {
                let key =
                    match keycode {
                        Keycode::Backspace =>
                            egui::Key::Backspace,

                        Keycode::Delete =>
                            egui::Key::Delete,

                        Keycode::Left =>
                            egui::Key::ArrowLeft,

                        Keycode::Right =>
                            egui::Key::ArrowRight,

                        Keycode::Return
                        | Keycode::KpEnter =>
                            egui::Key::Enter,

                        Keycode::Escape =>
                            egui::Key::Escape,

                        Keycode::Tab =>
                            egui::Key::Tab,

                        _ =>
                            unreachable!(),
                    };

                self.pending_events.push(
                    egui::Event::Key {
                        key,
                        physical_key:
                            None,
                        pressed:
                            false,
                        repeat:
                            false,
                        modifiers:
                            egui::Modifiers {
                                shift:
                                    self.shift_held,

                                ..Default::default()
                            },
                    }
                );
            }

            Event::KeyDown {
                keycode:
                    Some(
                        Keycode::LShift
                        | Keycode::RShift
                    ),
                repeat: false,
                ..
            } => {
                self.shift_held =
                    true;
            }

            Event::KeyUp {
                keycode:
                    Some(
                        Keycode::LShift
                        | Keycode::RShift
                    ),
                ..
            } => {
                self.shift_held =
                    false;
            }

            _ => {}
        }
    }


    fn push_pointer_button(
        &mut self,
        mouse_button: MouseButton,
        x: i32,
        y: i32,
        pressed: bool,
    ) {

        let Some(button) =
            egui_pointer_button(
                mouse_button
            )
        else {
            return;
        };


        self.pointer_position =
            egui::pos2(
                x as f32
                    / self.pixels_per_point,
                y as f32
                    / self.pixels_per_point,
            );


        self.pending_events.push(
            egui::Event::PointerButton {
                pos:
                    self.pointer_position,

                button,

                pressed,

                modifiers:
                    egui::Modifiers {
                        shift:
                            self.shift_held,

                        ..Default::default()
                    },
            }
        );
    }


    pub(crate) fn dock_height(&self) -> f32 {
        self.dock_height
    }

    pub fn display(
        &mut self,
        window: &sdl2::video::Window,
        reserve_preview: bool,
        resolved_fps: u32,
        resolved_animation_speed: f32,
        resolved_starting_offset_seconds: f32,
        resolved_render_scale: f32,
        resolved_anti_aliasing: AntiAliasingSelection,
        resolved_dithering: DitheringSelection,
        resolved_color_precision: ColorPrecisionSelection,
        resolved_bloom: BloomSelection,
        resolved_audio_motion: crate::render_audio_motion::AudioMotionEffect,
        resolved_bloom_intensity: f32,
        resolved_bloom_saturation: f32,
        resolved_bloom_threshold: f32,
        resolved_bloom_frequency_rotation: f32,
        resolved_bloom_frequency_invert: bool,
        resolved_invert_colors: bool,
        resolved_flip_horizontal: bool,
        resolved_flip_vertical: bool,
        resolved_hue_rotation: f32,
        active_texture_selection: Option<(
            crate::parse_texture_specification::TextureSpecification,
            crate::palettes::PaletteColor,
        )>,
        shader_loaded: bool,
        texture_required: bool,
        screensaver_policy_exists: bool,
        wallpaper_policy_exists: bool,
        screensaver_target_available: bool,
        wallpaper_target_available: bool,
        screensaver_target_session_restricted: bool,
        wallpaper_target_session_restricted: bool,
        recent_shader_paths: &[PathBuf],
        shader_information: Option<&ShaderInformation>,
        policy_rows: &[PolicyDisplayRow],
        loaded_configuration: Option<&crate::load_config::Config>,
    ) -> EditorOutput {

        let (
            window_width,
            window_height,
        ) =
            window.size();


        let (
            drawable_width,
            drawable_height,
        ) =
            window.drawable_size();


        let pixels_per_point =
            if window_width == 0 {
                1.0
            } else {
                (
                    drawable_width as f32
                        / window_width as f32
                )
                    .max(1.0)
            };


        let screen_size_points =
            egui::vec2(
                drawable_width as f32
                    / pixels_per_point,
                drawable_height as f32
                    / pixels_per_point,
            );


        self.pixels_per_point =
            pixels_per_point;


        let mut raw_input =
            egui::RawInput::default();

        raw_input.modifiers =
            egui::Modifiers {
                shift:
                    self.shift_held,

                ..Default::default()
            };

        let screen_rect =
            egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                screen_size_points,
            );


        raw_input.screen_rect =
            Some(
                screen_rect
            );


        raw_input.viewports.insert(
            egui::ViewportId::ROOT,
            egui::ViewportInfo {
                native_pixels_per_point:
                    Some(
                        pixels_per_point
                    ),

                inner_rect:
                    Some(
                        screen_rect
                    ),

                outer_rect:
                    Some(
                        screen_rect
                    ),

                ..Default::default()
            },
        );


        raw_input.max_texture_side =
            Some(
                self.painter.max_texture_side()
            );

        raw_input.time =
            Some(
                self.opened_at.elapsed()
                    .as_secs_f64()
            );

        raw_input.events =
            std::mem::take(
                &mut self.pending_events
            );


        // The dock does not rescale when the canvas/window width changes.
        let resolution_scale = 1.0_f32;


        editor_theme::configure_editor_style(
            &self.context,
            resolution_scale,
        );

        let metrics =
            EditorMetrics::new(
                resolution_scale
            );


        let requested_size =
            egui::vec2(
                EDIT_WINDOW_REFERENCE_WIDTH
                    * resolution_scale,
                EDIT_WINDOW_REFERENCE_HEIGHT_PIXELS
                    * resolution_scale,
            );

        let available_size =
            egui::vec2(
                (screen_size_points.x
                    - 0.0 * resolution_scale)
                    .max(320.0),
                (screen_size_points.y
                    - 0.0 * resolution_scale)
                    .max(320.0),
            );

        let initial_size =
            requested_size.min(
                available_size
            );

        // Keep this checkpoint faithful to the Qt mock-up.  Tabs are being
        // introduced specifically to reduce the editor footprint, so the
        // window is deliberately non-resizable for this first format test.
        let minimum_size =
            initial_size;

        let maximum_size =
            initial_size;

        // Dock foundation: anchor the existing editor at the left edge.
        // The shader canvas will receive its own viewport in the next batch.
        // Do not restore a previously floating editor position.
        let initial_position =
            egui::pos2(
                0.0,
                0.0,
            );

        let mut observed_window_position:
            Option<egui::Pos2> =
            None;

        let mut window_open =
            self.window_open;

        let mut displayed_fps =
            self.displayed_fps
                .unwrap_or(
                    resolved_fps.clamp(
                        crate::define_constants::MIN_RENDER_FPS,
                        crate::define_constants::MAX_RENDER_FPS,
                    )
                );

        let mut displayed_animation_speed =
            self.displayed_animation_speed
                .unwrap_or(
                    resolved_animation_speed.clamp(
                        crate::define_constants::POLICY_SPEED_MIN,
                        crate::define_constants::POLICY_SPEED_MAX,
                    )
                );

        let mut displayed_starting_offset_seconds =
            self.displayed_starting_offset_seconds
                .unwrap_or(
                    resolved_starting_offset_seconds.clamp(
                        STARTING_OFFSET_MIN,
                        STARTING_OFFSET_MAX,
                    )
                );

        let mut displayed_render_scale =
            self.displayed_render_scale
                .unwrap_or(
                    resolved_render_scale.clamp(
                        crate::define_constants::RENDER_SCALE_MIN,
                        crate::define_constants::RENDER_SCALE_MAX,
                    )
                );


        let mut fps_drag_state =
            self.fps_drag_state;

        let mut animation_speed_drag_state =
            self.animation_speed_drag_state;

        let mut starting_offset_drag_state =
            self.starting_offset_drag_state;

        let mut bloom_intensity_drag_state =
            self.bloom_intensity_drag_state;

        let mut bloom_saturation_drag_state =
            self.bloom_saturation_drag_state;

        let mut bloom_threshold_drag_state =
            self.bloom_threshold_drag_state;

        let mut bloom_frequency_rotation_drag_state =
            self.bloom_frequency_rotation_drag_state;

        let mut policy_target =
            self.policy_target;

        let mut status_message =
            self.status_message.clone();

        let mut texture =
            self.texture;

        let mut palette =
            self.palette;

        let mut palette_hex_input =
            self.palette_hex_input.clone();

        let mut color_picker_preview =
            self.color_picker_preview;

        let mut primitive_count =
            self.primitive_count;

        let mut anti_aliasing =
            self.anti_aliasing;

        let mut dithering =
            self.dithering;

        let mut color_precision =
            self.color_precision;

        let mut bloom =
            self.bloom;

        let mut audio_motion =
            self.audio_motion;

        let mut bloom_intensity =
            self.bloom_intensity;

        let mut bloom_saturation =
            self.bloom_saturation;

        let mut bloom_threshold =
            self.bloom_threshold;

        let mut bloom_frequency_rotation =
            self.bloom_frequency_rotation;

        let mut bloom_frequency_invert =
            self.bloom_frequency_invert;

        let mut invert_colors =
            self.invert_colors;

        let mut flip_horizontal =
            self.flip_horizontal;

        let mut flip_vertical =
            self.flip_vertical;

        let mut hue_rotation =
            self.hue_rotation;

        let mut hue_rotation_drag_state =
            self.hue_rotation_drag_state;

        let mut bulk_bloom_frequency_invert =
            self.bulk_bloom_frequency_invert;

        let mut bulk_invert_colors =
            self.bulk_invert_colors;

        let mut bulk_flip_horizontal =
            self.bulk_flip_horizontal;

        let mut bulk_flip_vertical =
            self.bulk_flip_vertical;

        let mut bulk_fps_selected =
            self.bulk_fps_selected;

        let mut bulk_animation_speed_selected =
            self.bulk_animation_speed_selected;

        let mut bulk_starting_offset_selected =
            false;

        let mut bulk_render_scale_selected =
            self.bulk_render_scale_selected;

        let mut bulk_bloom_intensity_selected =
            self.bulk_bloom_intensity_selected;

        let mut bulk_bloom_saturation_selected =
            self.bulk_bloom_saturation_selected;

        let mut bulk_bloom_threshold_selected =
            self.bulk_bloom_threshold_selected;

        let mut bulk_bloom_frequency_rotation_selected =
            self.bulk_bloom_frequency_rotation_selected;

        let mut bulk_anti_aliasing_selected =
            self.bulk_anti_aliasing_selected;

        let mut bulk_dithering_selected =
            self.bulk_dithering_selected;

        let mut bulk_color_precision_selected =
            self.bulk_color_precision_selected;

        let mut bulk_bloom_selected =
            self.bulk_bloom_selected;

        let mut bulk_audio_motion_selected =
            self.bulk_audio_motion_selected;

        let mut bulk_hue_rotation_selected =
            self.bulk_hue_rotation_selected;


        // A shader physically located in one of Screenshaver's managed
        // runtime folders has exactly one available policy target.  Enforce
        // that target here as well as in edit_shader.rs so the Control Center
        // cannot display the Select placeholder or retain a stale opposite target.
        let forced_policy_target =
            match (
                screensaver_target_available,
                wallpaper_target_available,
            ) {
                (
                    true,
                    false,
                ) => {
                    Some(
                        PolicyTarget::Screensaver
                    )
                }

                (
                    false,
                    true,
                ) => {
                    Some(
                        PolicyTarget::Wallpaper
                    )
                }

                _ => {
                    None
                }
            };


        if let Some(
            forced_policy_target
        ) =
            forced_policy_target
        {
            policy_target =
                Some(
                    forced_policy_target
                );

            self.policy_target =
                Some(
                    forced_policy_target
                );


            let forced_policy_exists =
                match forced_policy_target {
                    PolicyTarget::Screensaver => {
                        screensaver_policy_exists
                    }

                    PolicyTarget::Wallpaper => {
                        wallpaper_policy_exists
                    }

                    PolicyTarget::Windowshader => {
                        self.selected_policy_row.as_ref().is_some_and(|row| row.policy_target == PolicyTarget::Windowshader)
                    }

                    PolicyTarget::Unassigned => {
                        self.selected_policy_row
                            .as_ref()
                            .is_some_and(
                                |row| row.unassigned
                            )
                    }
                };


            self.policy_creation_pending =
                !forced_policy_exists;
        }


        if self.initial_configuration.is_none() {
            anti_aliasing =
                resolved_anti_aliasing;

            dithering =
                resolved_dithering;

            color_precision =
                resolved_color_precision;

            bloom =
                resolved_bloom;

            audio_motion =
                resolved_audio_motion;

            bloom_intensity =
                resolved_bloom_intensity;

            bloom_saturation =
                resolved_bloom_saturation;

            bloom_threshold =
                resolved_bloom_threshold;

            bloom_frequency_rotation =
                resolved_bloom_frequency_rotation;

            bloom_frequency_invert =
                resolved_bloom_frequency_invert;

            invert_colors =
                resolved_invert_colors;

            flip_horizontal =
                resolved_flip_horizontal;

            flip_vertical =
                resolved_flip_vertical;

            hue_rotation =
                resolved_hue_rotation;

            if let Some((
                specification,
                active_palette,
            )) = active_texture_selection
            {
                texture =
                    TextureSelection::from_family(
                        specification.family
                    );

                palette =
                    PaletteSelection::from_palette(
                        active_palette
                    );

                palette_hex_input =
                    palette.name();

                primitive_count =
                    specification
                        .requested_primitive_count
                        .clamp(
                            2,
                            1024,
                        ) as u32;
            }
        }


        let mut policy_target_change_requested =
            None;

        let mut save_requested =
            false;

        let mut bulk_save_requested =
            false;

        let mut cancel_requested =
            false;

        let mut delete_requested =
            false;

        let mut browse_shader_requested =
            false;

        let mut export_destination_browse_requested =
            None;

        let mut import_archive_browse_requested =
            None;

        let mut restore_archive_browse_requested =
            None;

        let mut manage_assignments_open_requested = false;
        let mut manage_assignments_create_requested = None;
        let mut bulk_create_browse_requested =
            false;

        let mut bulk_create_requested:
            Option<BulkCreateRequest> =
            None;

        let mut recent_shader_requested =
            None;

        let mut clear_recent_files_requested =
            false;

        let mut refresh_shader_requested =
            false;


        let baseline_configuration =
            *self.initial_configuration
                .get_or_insert_with(
                    || {
                        EditorConfiguration::new(
                            displayed_fps,
                            displayed_animation_speed,
                            displayed_starting_offset_seconds,
                            displayed_render_scale,
                            policy_target,
                            texture,
                            palette,
                            primitive_count,
                            anti_aliasing,
                            dithering,
                            color_precision,
                            bloom,
                            audio_motion,
                            bloom_intensity,
                            bloom_saturation,
                            bloom_threshold,
                            bloom_frequency_rotation,
                            bloom_frequency_invert,
                            invert_colors,
                            flip_horizontal,
                            flip_vertical,
                            hue_rotation,
                        )
                    }
                );


        let mut render_scale_drag_state =
            self.render_scale_drag_state;

        let shift_held =
            self.shift_held;

        let mut active_tab =
            self.active_tab;

        let mut selected_playlist_id =
            self.selected_playlist_id;

        let mut selected_playlist_policy_id =
            self.selected_playlist_policy_id;

        let mut playlist_sort_primary =
            self.playlist_sort_primary;

        let mut playlist_sort_primary_ascending =
            self.playlist_sort_primary_ascending;

        let mut playlist_sort_secondary =
            self.playlist_sort_secondary;

        let mut playlist_sort_secondary_ascending =
            self.playlist_sort_secondary_ascending;

        let mut pending_playlist_add_policy =
            self.pending_playlist_add_policy.clone();

        let mut pending_playlist_create =
            self.pending_playlist_create.clone();

        let mut pending_playlist_edit =
            self.pending_playlist_edit.clone();

        let mut pending_playlist_delete =
            self.pending_playlist_delete.clone();

        let mut policy_sort_column =
            self.policy_sort_column;

        let mut policy_sort_ascending =
            self.policy_sort_ascending;

        let mut selected_policy_row =
            self.selected_policy_row.clone();

        let mut restore_selected_policy_scroll =
            self.restore_selected_policy_scroll;

        let mut bulk_selected_policy_rows =
            self.bulk_selected_policy_rows.clone();

        let mut pending_policy_navigation =
            self.pending_policy_navigation.take();

        let mut pending_confirmation =
            self.pending_confirmation.clone();

        let mut qbe_state =
            self.qbe_state.clone();

        let mut quick_policy_target = self.quick_policy_target;

        let mut qbe_policy_ids =
            self.qbe_policy_ids.clone();

        let mut qbe_returned_count =
            self.qbe_returned_count;

        let mut qbe_total_count =
            self.qbe_total_count;

        let mut pending_policy_clone =
            self.pending_policy_clone.clone();

        let mut pending_policy_rename =
            self.pending_policy_rename.clone();

        let mut pending_policy_add_to_playlist =
            self.pending_policy_add_to_playlist.clone();

        let mut policy_row_command_requested:
            Option<(PolicyRowReference, PolicyRowCommand)> =
            None;

        let mut clone_policy_requested:
            Option<(PolicyRowReference, String)> =
            None;

        let mut rename_policy_requested:
            Option<(PolicyRowReference, String)> =
            None;

        let mut control_configuration_save_requested =
            false;

        let mut exit_after_save_requested =
            false;

        let mut exit_discard_requested =
            false;

        if self.control_configuration.is_none() {
            if let Some(config) = loaded_configuration {
                let snapshot = ControlConfiguration::from_config(config);
                self.control_configuration = Some(snapshot.clone());
                self.control_configuration_baseline = Some(snapshot);
            }
        }

        let mut control_configuration =
            self.control_configuration.clone();

        let control_configuration_baseline =
            self.control_configuration_baseline.clone();

        let mut texture_thumbnail =
            self.texture_thumbnail.clone();

        let mut texture_thumbnail_key =
            self.texture_thumbnail_key;


        let editor_title =
            crate::manage_localization::runtime_text("edit.control_center");


        let bulk_edit_mode =
            bulk_selected_policy_rows.len() > 1;


        if bulk_edit_mode {
            if self.bulk_edit_baseline.is_none() {
                self.bulk_edit_baseline =
                    Some(
                        EditorConfiguration::new(
                            displayed_fps,
                            displayed_animation_speed,
                            displayed_starting_offset_seconds,
                            displayed_render_scale,
                            policy_target,
                            texture,
                            palette,
                            primitive_count,
                            anti_aliasing,
                            dithering,
                            color_precision,
                            bloom,
                            audio_motion,
                            bloom_intensity,
                            bloom_saturation,
                            bloom_threshold,
                            bloom_frequency_rotation,
                            bloom_frequency_invert,
                            invert_colors,
                            flip_horizontal,
                            flip_vertical,
                            hue_rotation,
                        )
                    );

                bulk_bloom_frequency_invert =
                    BulkBooleanSelection::Unchanged;

                bulk_invert_colors =
                    BulkBooleanSelection::Unchanged;

                bulk_flip_horizontal =
                    BulkBooleanSelection::Unchanged;

                bulk_flip_vertical =
                    BulkBooleanSelection::Unchanged;

                // Policy Target has special Bulk Edit semantics.  A blank
                // target means "leave every checked policy's target unchanged."
                // The original loaded-policy target remains in the baseline
                // and is restored when Bulk Edit ends.
                policy_target =
                    None;

                policy_target_change_requested =
                    None;

                // Bulk Edit begins with no numeric-slider apply intent,
                // even though each control displays a legitimate value.
                bulk_fps_selected = false;
                bulk_animation_speed_selected = false;
                bulk_render_scale_selected = false;
                bulk_bloom_intensity_selected = false;
                bulk_bloom_saturation_selected = false;
                bulk_bloom_threshold_selected = false;
                bulk_bloom_frequency_rotation_selected = false;
                bulk_anti_aliasing_selected = false;
                bulk_dithering_selected = false;
                bulk_color_precision_selected = false;
                bulk_bloom_selected = false;
                bulk_audio_motion_selected = false;
                bulk_hue_rotation_selected = false;

                status_message =
                    crate::manage_localization::runtime_text("editor.bulk_edit_mode_active_click_cancel_to_return_to_single")
                        .to_string();
            }
        } else {
            if let Some(
                suspended_baseline
            ) =
                self.bulk_edit_baseline
                    .take()
            {
                // Bulk Edit ended because fewer than two policy rows remain
                // checked.  Discard unsaved Bulk Edit working values and
                // restore the exact single-policy editor state that existed
                // before Bulk Edit began.
                displayed_fps =
                    suspended_baseline.fps;

                displayed_animation_speed =
                    suspended_baseline.animation_speed;

                displayed_render_scale =
                    suspended_baseline.render_scale;

                policy_target =
                    suspended_baseline.policy_target;

                texture =
                    suspended_baseline.texture;

                palette =
                    suspended_baseline.palette;

                primitive_count =
                    suspended_baseline.primitive_count;

                anti_aliasing =
                    suspended_baseline.anti_aliasing;

                dithering =
                    suspended_baseline.dithering;

                color_precision =
                    suspended_baseline.color_precision;

                bloom =
                    suspended_baseline.bloom;

                audio_motion =
                    suspended_baseline.audio_motion;

                bloom_intensity =
                    suspended_baseline.bloom_intensity;

                bloom_saturation =
                    suspended_baseline.bloom_saturation;

                bloom_threshold =
                    suspended_baseline.bloom_threshold;
                bloom_frequency_rotation =
                    suspended_baseline.bloom_frequency_rotation;

                bloom_frequency_invert =
                    suspended_baseline.bloom_frequency_invert;

                invert_colors =
                    suspended_baseline.invert_colors;

                flip_horizontal =
                    suspended_baseline.flip_horizontal;

                flip_vertical =
                    suspended_baseline.flip_vertical;

                hue_rotation =
                    suspended_baseline.hue_rotation;

                palette_hex_input =
                    palette
                        .palette()
                        .to_hex();

                let palette_color =
                    palette
                        .palette();

                color_picker_preview =
                    egui::Color32::from_rgb(
                        palette_color.red(),
                        palette_color.green(),
                        palette_color.blue(),
                    );

                fps_drag_state =
                    None;

                animation_speed_drag_state =
                    None;

                render_scale_drag_state =
                    None;

                bloom_intensity_drag_state =
                    None;

                bloom_saturation_drag_state =
                    None;

                bloom_threshold_drag_state =
                    None;

                bloom_frequency_rotation_drag_state =
                    None;

                hue_rotation_drag_state =
                    None;

                bulk_fps_selected = false;
                bulk_animation_speed_selected = false;
                bulk_render_scale_selected = false;
                bulk_bloom_intensity_selected = false;
                bulk_bloom_saturation_selected = false;
                bulk_bloom_threshold_selected = false;
                bulk_bloom_frequency_rotation_selected = false;
                bulk_anti_aliasing_selected = false;
                bulk_dithering_selected = false;
                bulk_color_precision_selected = false;
                bulk_bloom_selected = false;
                bulk_audio_motion_selected = false;
                bulk_hue_rotation_selected = false;
            }

            bulk_bloom_frequency_invert =
                BulkBooleanSelection::Unchanged;

            bulk_invert_colors =
                BulkBooleanSelection::Unchanged;

            bulk_flip_horizontal =
                BulkBooleanSelection::Unchanged;

            bulk_flip_vertical =
                BulkBooleanSelection::Unchanged;
        }

        let bulk_edit_baseline =
            self.bulk_edit_baseline;


        let bulk_texture_required =
            if bulk_edit_mode {
                bulk_selected_policy_rows
                    .iter()
                    .any(
                        |selected| {
                            policy_rows
                                .iter()
                                .any(
                                    |row| {
                                        row.policy_id == selected.policy_id
                                            && row.texture
                                    }
                                )
                        }
                    )
            } else {
                texture_required
            };


        let dock_height = if reserve_preview {
            let (_, preview_pixels) =
                crate::edit_shader::control_center_preview_size(window, self.dock_height);
            drawable_height.saturating_sub(preview_pixels) as f32 / pixels_per_point
        } else {
            screen_size_points.y
        };
        let dock_height_delta =
            dock_height - crate::edit_shader::CONTROL_CENTER_DOCK_HEIGHT as f32;
        let mut next_dock_height = self.dock_height;

        crate::nested_tabs::expire_language_preview(&self.context);
        let full_output =
            self.context.run(
                raw_input,
                |context| {
                    crate::nested_tabs::draw_language_dialogs(context);
                    let main_window_response =
                        egui::TopBottomPanel::top("screenshaver_control_center_dock")
                            .resizable(false)
                            .exact_height(dock_height)
                            .frame(
                                egui::Frame::side_top_panel(&context.style())
                                    .inner_margin(egui::Margin::same(8))
                            )
                            .show(context, |ui| {
                                let divider_height = 12.0;
                                let divider_space = if reserve_preview {
                                    divider_height + ui.spacing().item_spacing.y
                                } else {
                                    0.0
                                };
                                let controls_height = (ui.available_height() - divider_space).max(0.0);
                                egui::ScrollArea::vertical()
                                    .id_salt("effects_manager_controls_scroll")
                                    .auto_shrink([false, false])
                                    .max_height(controls_height)
                                    .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&editor_title).heading());
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("✕").clicked() {
                                                crate::nested_tabs::cancel_language_preview(context);
                                                self.close_requested = true;
                                            }
                                            if ui.small_button("🌐 EN").on_hover_text("Language / Langue / Idioma").clicked() {
                                                crate::nested_tabs::open_language_recovery(context);
                                            }
                                        },
                                    );
                                });
                            ui.set_enabled(
                                pending_confirmation
                                    .is_none()
                                    && !self.pending_exit_confirmation
                                    && !self.pending_bulk_save_confirmation
                                    && self.pending_bulk_create_candidates.is_none()
                            );

                            let mut hover_help_message:
                                Option<String> =
                                None;

                            let current_configuration =
                                EditorConfiguration::new(
                                    displayed_fps,
                                    displayed_animation_speed,
                                    displayed_starting_offset_seconds,
                                    displayed_render_scale,
                                    policy_target,
                                    texture,
                                    palette,
                                    primitive_count,
                                    anti_aliasing,
                                    dithering,
                                    color_precision,
                                    bloom,
                                    audio_motion,
                                    bloom_intensity,
                                    bloom_saturation,
                                    bloom_threshold,
                                    bloom_frequency_rotation,
                                    bloom_frequency_invert,
                                    invert_colors,
                                    flip_horizontal,
                                    flip_vertical,
                                    hue_rotation,
                                );

                            let configuration_changed =
                                current_configuration
                                    .differs_from(
                                        baseline_configuration
                                    );

                            let mandatory_information_complete =
                                shader_loaded
                                    && policy_target.is_some();

                            let current_policy_exists =
                                match policy_target {
                                    Some(PolicyTarget::Screensaver) => {
                                        screensaver_policy_exists
                                    }

                                    Some(PolicyTarget::Wallpaper) => {
                                        wallpaper_policy_exists
                                    }

                                    Some(PolicyTarget::Windowshader) => {
                                        selected_policy_row
                                            .as_ref()
                                            .is_some_and(|row| {
                                                row.policy_target == PolicyTarget::Windowshader
                                            })
                                    }

                                    Some(PolicyTarget::Unassigned) => {
                                        selected_policy_row
                                            .as_ref()
                                            .is_some_and(
                                                |row| {
                                                    row.unassigned
                                                }
                                            )
                                    }

                                    None => {
                                        false
                                    }
                                };

                            let mut pending_bulk_changes =
                                bulk_edit_baseline
                                    .map(
                                        |baseline| {
                                            current_configuration
                                                .bulk_changes_from(
                                                    baseline
                                                )
                                        }
                                    )
                                    .unwrap_or_default();

                            // Blank is the Bulk Edit "no Policy Target change"
                            // sentinel.  Any explicit target choice is dirty.
                            pending_bulk_changes.policy_target =
                                bulk_edit_mode
                                    && policy_target.is_some();

                            pending_bulk_changes.bloom_frequency_invert =
                                bulk_edit_mode
                                    && bulk_bloom_frequency_invert.applies();

                            pending_bulk_changes.invert_colors =
                                bulk_edit_mode
                                    && bulk_invert_colors.applies();

                            pending_bulk_changes.flip_horizontal =
                                bulk_edit_mode
                                    && bulk_flip_horizontal.applies();

                            pending_bulk_changes.flip_vertical =
                                bulk_edit_mode
                                    && bulk_flip_vertical.applies();

                            // Numeric slider fields use explicit Bulk Edit
                            // intent rather than comparison with the suspended
                            // single-policy baseline.
                            pending_bulk_changes.fps =
                                bulk_edit_mode && bulk_fps_selected;
                            pending_bulk_changes.animation_speed =
                                bulk_edit_mode && bulk_animation_speed_selected;
                            pending_bulk_changes.render_scale =
                                bulk_edit_mode && bulk_render_scale_selected;
                            pending_bulk_changes.bloom_intensity =
                                bulk_edit_mode && bulk_bloom_intensity_selected;
                            pending_bulk_changes.bloom_saturation =
                                bulk_edit_mode && bulk_bloom_saturation_selected;
                            pending_bulk_changes.bloom_threshold =
                                bulk_edit_mode && bulk_bloom_threshold_selected;
                            pending_bulk_changes.bloom_frequency_rotation =
                                bulk_edit_mode && bulk_bloom_frequency_rotation_selected;
                            pending_bulk_changes.anti_aliasing =
                                bulk_edit_mode && bulk_anti_aliasing_selected;
                            pending_bulk_changes.dithering =
                                bulk_edit_mode && bulk_dithering_selected;
                            pending_bulk_changes.color_precision =
                                bulk_edit_mode && bulk_color_precision_selected;
                            pending_bulk_changes.bloom =
                                bulk_edit_mode && bulk_bloom_selected;
                            pending_bulk_changes.audio_motion =
                                bulk_edit_mode
                                    && (
                                        bulk_audio_motion_selected
                                            || bulk_edit_baseline
                                                .is_some_and(
                                                    |baseline| {
                                                        audio_motion
                                                            != baseline.audio_motion
                                                    }
                                                )
                                    );
                            pending_bulk_changes.hue_rotation =
                                bulk_edit_mode && bulk_hue_rotation_selected;


                            let policy_dirty =
                                if bulk_edit_mode {
                                    pending_bulk_changes.any()
                                } else {
                                    configuration_changed
                                        || self.policy_creation_pending
                                };


                            let can_save =
                                if bulk_edit_mode {
                                    pending_bulk_changes.any()
                                } else {
                                    mandatory_information_complete
                                        && (
                                            configuration_changed
                                                || !current_policy_exists
                                        )
                                };


                            let can_cancel =
                                if bulk_edit_mode {
                                    true
                                } else {
                                    configuration_changed
                                };

                            // -----------------------------------------------------------------
                            // Permanent header: Policy Target + Shader Information + branding
                            // -----------------------------------------------------------------
                            draw_compact_header(
                                ui,
                                metrics,
                                shader_information,
                                selected_policy_row.as_ref(),
                                &self.branding_texture,
                                self.branding_aspect_ratio,
                                configuration_changed,
                                recent_shader_paths,
                                &mut policy_target,
                                bulk_edit_mode,
                                bulk_edit_baseline,
                                screensaver_target_available,
                                wallpaper_target_available,
                                screensaver_target_session_restricted,
                                wallpaper_target_session_restricted,
                                &mut browse_shader_requested,
                                &mut bulk_create_browse_requested,
                                &mut recent_shader_requested,
                                &mut clear_recent_files_requested,
                                &mut policy_target_change_requested,
                                &mut status_message,
                                &mut hover_help_message,
                            );

                            let policy_controls_enabled =
                                policy_target.is_some()
                                    || bulk_edit_mode;

                            // -------------------------------------------------------------
                            // Embedded notebook corresponding to the Qt Designer QTabWidget.
                            // -------------------------------------------------------------
                            draw_editor_tab_bar(
                                ui,
                                metrics,
                                &mut active_tab,
                                bulk_edit_mode,
                            );

                            editor_theme::panel_frame(
                                ui,
                                metrics,
                            )
                            .show(
                                ui,
                                |ui| {
                                    ui.set_min_height(
                                        EDIT_TABBED_CONTENT_HEIGHT * resolution_scale
                                    );

                                    match active_tab {
                                        EditorTab::Policies => {
                                            draw_policies_tab(
                                                ui,
                                                metrics,
                                                dock_height_delta,
                                                policy_rows,
                                                &mut policy_sort_column,
                                                &mut policy_sort_ascending,
                                                &mut selected_policy_row,
                                                &mut restore_selected_policy_scroll,
                                                &mut bulk_selected_policy_rows,
                                                &mut pending_policy_navigation,
                                                &mut pending_confirmation,
                                                &mut pending_policy_add_to_playlist,
                                                &mut policy_row_command_requested,
                                                &mut qbe_state,
                                                &mut quick_policy_target,
                                                &mut qbe_policy_ids,
                                                &mut qbe_returned_count,
                                                &mut qbe_total_count,
                                                &mut status_message,
                                                &mut manage_assignments_open_requested,
                                                &mut pending_playlist_add_policy,
                                            );
                                        }

                                        EditorTab::Playlists => {
                                            draw_playlists_tab(
                                                ui,
                                                metrics,
                                                dock_height_delta,
                                                policy_rows,
                                                &mut selected_policy_row,
                                                &mut selected_playlist_id,
                                                &mut selected_playlist_policy_id,
                                                &mut playlist_sort_primary,
                                                &mut playlist_sort_primary_ascending,
                                                &mut playlist_sort_secondary,
                                                &mut playlist_sort_secondary_ascending,
                                                &mut pending_playlist_create,
                                                &mut pending_playlist_edit,
                                                &mut pending_playlist_delete,
                                                &mut pending_playlist_add_policy,
                                                &mut policy_row_command_requested,
                                                &mut status_message,
                                            );
                                        }

                                        EditorTab::Rendering => {
                                            ui.add_enabled_ui(
                                                policy_controls_enabled,
                                                |ui| {
                                                    draw_render_panel(
                                                        ui,
                                                        metrics,
                                                        shift_held,
                                                        &mut displayed_fps,
                                                        &mut displayed_animation_speed,
                                                        &mut displayed_starting_offset_seconds,
                                                        &mut displayed_render_scale,
                                                        &mut fps_drag_state,
                                                        &mut animation_speed_drag_state,
                                                        &mut starting_offset_drag_state,
                                                        &mut render_scale_drag_state,
                                                        &mut bulk_fps_selected,
                                                        &mut bulk_animation_speed_selected,
                                                        &mut bulk_starting_offset_selected,
                                                        &mut bulk_render_scale_selected,
                                                        bulk_edit_baseline,
                                                        &mut hover_help_message,
                                                    );
                                                },
                                            );
                                        }

                                        EditorTab::Textures => {
                                            ui.add_enabled_ui(
                                                policy_controls_enabled,
                                                |ui| {
                                                    draw_texture_panel(
                                                        ui,
                                                        metrics,
                                                        bulk_texture_required,
                                                        &mut texture,
                                                        &mut palette,
                                                        &mut primitive_count,
                                                        bulk_edit_baseline,
                                                        &mut hover_help_message,
                                                    );

                                                    ui.add_space(
                                                        metrics.row_gap
                                                    );


                                                    ui.add_enabled_ui(
                                                        bulk_texture_required,
                                                        |ui| {
                                                            if palette
                                                                != self.palette
                                                            {
                                                                palette_hex_input =
                                                                    palette.name();
                                                            }


                                                            ensure_texture_thumbnail(
                                                                context,
                                                                texture,
                                                                palette,
                                                                primitive_count,
                                                                &mut texture_thumbnail,
                                                                &mut texture_thumbnail_key,
                                                                &mut status_message,
                                                            );


                                                            let palette_scope =
                                                                ui.scope(
                                                                    |ui| {
                                                                        draw_color_picker_placeholder(
                                                                            ui,
                                                                            metrics,
                                                                            &mut palette,
                                                                            &mut palette_hex_input,
                                                                            &mut color_picker_preview,
                                                                            texture_thumbnail.as_ref(),
                                                                            &mut hover_help_message,
                                                                        );
                                                                    },
                                                                );

                                                            if bulk_edit_baseline
                                                                .is_some_and(
                                                                    |baseline| {
                                                                        palette != baseline.palette
                                                                    }
                                                                )
                                                            {
                                                                editor_theme::paint_bulk_edit_border(
                                                                    ui,
                                                                    palette_scope.response.rect,
                                                                    metrics.scale,
                                                                );
                                                            }
                                                        },
                                                    );
                                                },
                                            );
                                        }

                                        EditorTab::PostProcessing => {
                                            ui.add_enabled_ui(
                                                policy_controls_enabled,
                                                |ui| {
                                                    crate::nested_tabs::draw_post_processing(
                                                        ui,
                                                        metrics.scale,
                                                        shift_held,
                                                        &mut anti_aliasing,
                                                        &mut dithering,
                                                        &mut color_precision,
                                                        &mut invert_colors,
                                                        &mut flip_horizontal,
                                                        &mut flip_vertical,
                                                        &mut hue_rotation,
                                                        &mut hue_rotation_drag_state,
                                                        &mut bloom,
                                                        &mut audio_motion,
                                                        &mut bulk_audio_motion_selected,
                                                        &mut bloom_intensity,
                                                        &mut bloom_intensity_drag_state,
                                                        &mut bloom_saturation,
                                                        &mut bloom_saturation_drag_state,
                                                        &mut bloom_threshold,
                                                        &mut bloom_threshold_drag_state,
                                                        &mut bloom_frequency_rotation,
                                                        &mut bloom_frequency_rotation_drag_state,
                                                        &mut bloom_frequency_invert,
                                                        bulk_edit_mode,
                                                        &mut bulk_invert_colors,
                                                        &mut bulk_flip_horizontal,
                                                        &mut bulk_flip_vertical,
                                                        &mut bulk_anti_aliasing_selected,
                                                        &mut bulk_dithering_selected,
                                                        &mut bulk_color_precision_selected,
                                                        &mut bulk_bloom_selected,
                                                        &mut bulk_bloom_intensity_selected,
                                                        &mut bulk_bloom_saturation_selected,
                                                        &mut bulk_bloom_threshold_selected,
                                                        &mut bulk_bloom_frequency_rotation_selected,
                                                        &mut bulk_bloom_frequency_invert,
                                                        &mut bulk_hue_rotation_selected,
                                                    );
                                                },
                                            );
                                        }

                                        EditorTab::Config => {
                                            ui.add_enabled_ui(
                                                !bulk_edit_mode,
                                                |ui| {
                                                    crate::nested_tabs::draw_configuration(
                                                        ui,
                                                        &mut control_configuration,
                                                        control_configuration_baseline.as_ref(),
                                                        policy_rows,
                                                        &mut control_configuration_save_requested,
                                                        &mut status_message,
                                                        &mut export_destination_browse_requested,
                                                        &mut import_archive_browse_requested,
                                                        &mut restore_archive_browse_requested,
                                                    );
                                                },
                                            );
                                        }
                                    }

                                    if !policy_controls_enabled
                                        && active_tab
                                            != EditorTab::Policies
                                        && active_tab
                                            != EditorTab::Playlists
                                        && active_tab
                                            != EditorTab::Config
                                        && hover_help_message.is_none()
                                    {
                                        hover_help_message =
                                            Some(
                                                "Select a Policy Target before changing shader settings.".to_string()
                                            );
                                    }
                                },
                            );

                            displayed_animation_speed =
                                normalize_editor_float(
                                    displayed_animation_speed
                                );

                            displayed_render_scale =
                                normalize_editor_float(
                                    displayed_render_scale
                                );

                            if !bulk_edit_mode
                                && !can_save
                                && configuration_changed
                                && policy_target.is_none()
                            {
                                status_message =
                                    "Select a policy target before saving"
                                        .to_string();
                            }

                            ui.add_space(
                                7.0 * metrics.scale
                            );

                            let control_configuration_dirty =
                                control_configuration.as_ref()
                                    .zip(control_configuration_baseline.as_ref())
                                    .map(|(current, baseline)| current != baseline)
                                    .unwrap_or(false);


                            // --------------------------------------------------------
                            // Permanent command row from the approved Qt mock-up.
                            // Policy/Config state is shown in a compact text box on
                            // the right side of this same row.
                            // --------------------------------------------------------
                            let bulk_edit_mode =
                                bulk_selected_policy_rows.len() > 1;


                            draw_compact_action_row(
                                ui,
                                metrics,
                                can_save,
                                can_cancel,
                                bulk_edit_mode,
                                &mut bulk_selected_policy_rows,
                                &mut self.pending_bulk_save_confirmation,
                                &mut save_requested,
                                &mut cancel_requested,
                                &mut displayed_fps,
                                &mut displayed_animation_speed,
                                &mut displayed_starting_offset_seconds,
                                &mut displayed_render_scale,
                                &mut policy_target,
                                &mut policy_target_change_requested,
                                &mut texture,
                                &mut palette,
                                &mut primitive_count,
                                &mut anti_aliasing,
                                &mut dithering,
                                &mut color_precision,
                                &mut bloom,
                                &mut bloom_intensity,
                                &mut bloom_threshold,
                                &mut bloom_frequency_rotation,
                                &mut bloom_frequency_invert,
                                &mut invert_colors,
                                &mut flip_horizontal,
                                &mut flip_vertical,
                                &mut hue_rotation,
                                baseline_configuration,
                                &mut fps_drag_state,
                                &mut animation_speed_drag_state,
                                &mut starting_offset_drag_state,
                                &mut render_scale_drag_state,
                                &mut bloom_threshold_drag_state,
                                &mut status_message,
                                &mut hover_help_message,
                                shader_information,
                                policy_dirty,
                                control_configuration_dirty,
                            );

                            ui.add_space(
                                5.0 * metrics.scale
                            );

                            let displayed_status: &str =
                                hover_help_message
                                    .as_deref()
                                    .unwrap_or(
                                        status_message.as_str()
                                    );

                            draw_compact_status_row(
                                ui,
                                metrics,
                                displayed_status,
                            );
                                });

                                if reserve_preview {
                                    let (handle, response) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width(), divider_height),
                                        egui::Sense::drag(),
                                    );
                                    let response = response.on_hover_and_drag_cursor(egui::CursorIcon::ResizeVertical);
                                    let visuals = ui.style().interact(&response);
                                    let center = handle.center();
                                    let grip = egui::Rect::from_center_size(center, egui::vec2(44.0, 4.0));
                                    ui.painter().rect_filled(grip, 2.0, visuals.fg_stroke.color);
                                    let delta = response.drag_delta().y;
                                    if delta != 0.0 {
                                        next_dock_height = crate::edit_shader::clamp_control_center_dock_height(
                                            dock_height + delta,
                                            screen_size_points.y,
                                        );
                                    }
                                }
                            });

                    observed_window_position =
                        Some(main_window_response.response.rect.min);

                    draw_policy_confirmation_modal(
                        context,
                        &mut pending_confirmation,
                        &mut policy_row_command_requested,
                    );


                    draw_policy_clone_modal(
                        context,
                        &mut pending_policy_clone,
                        &mut clone_policy_requested,
                    );


                    draw_policy_rename_modal(
                        context,
                        &mut pending_policy_rename,
                        &mut rename_policy_requested,
                    );


                    draw_policy_add_to_playlist_modal(
                        context,
                        &mut pending_policy_add_to_playlist,
                        &mut status_message,
                    );


                    draw_playlist_create_modal(
                        context,
                        &mut pending_playlist_create,
                        &mut selected_playlist_id,
                        &mut status_message,
                    );


                    draw_playlist_edit_modal(
                        context,
                        &mut pending_playlist_edit,
                        &mut status_message,
                    );


                    draw_playlist_delete_modal(
                        context,
                        &mut pending_playlist_delete,
                        &mut selected_playlist_id,
                        &mut status_message,
                    );


                    draw_playlist_add_policy_modal(
                        context,
                        policy_rows,
                        &mut pending_playlist_add_policy,
                        &mut selected_playlist_id,
                        &mut selected_playlist_policy_id,
                        &mut status_message,
                    );


                    draw_bulk_save_confirmation_modal(
                        context,
                        &mut self.pending_bulk_save_confirmation,
                        &mut bulk_selected_policy_rows,
                        policy_rows,
                        &mut bulk_save_requested,
                    );


                    draw_bulk_create_confirmation_modal(
                        context,
                        &mut self.pending_bulk_create_candidates,
                        &mut self.pending_bulk_create_external_target,
                        self.pending_bulk_create_rejected_count,
                        &mut bulk_create_requested,
                    );

                    draw_manage_assignments_modal(
                        context,
                        &mut self.manage_assignments,
                        &mut self.manage_filter,
                        &mut self.manage_missing_only,
                        &mut self.manage_confirmation_open,
                        &mut manage_assignments_create_requested,
                    );


                    let policy_dirty =
                        EditorConfiguration::new(
                            displayed_fps,
                            displayed_animation_speed,
                            displayed_starting_offset_seconds,
                            displayed_render_scale,
                            policy_target,
                            texture,
                            palette,
                            primitive_count,
                            anti_aliasing,
                            dithering,
                            color_precision,
                            bloom,
                            audio_motion,
                            bloom_intensity,
                            bloom_saturation,
                            bloom_threshold,
                            bloom_frequency_rotation,
                            bloom_frequency_invert,
                            invert_colors,
                            flip_horizontal,
                            flip_vertical,
                            hue_rotation,
                        )
                        .differs_from(
                            baseline_configuration
                        )
                        || self.policy_creation_pending;


                    let control_configuration_dirty =
                        control_configuration.as_ref()
                            .zip(control_configuration_baseline.as_ref())
                            .map(
                                |(
                                    current,
                                    baseline,
                                )| {
                                    current != baseline
                                }
                            )
                            .unwrap_or(false);


                    if self.close_requested
                        || !window_open
                    {
                        self.close_requested =
                            false;


                        if policy_dirty
                            || control_configuration_dirty
                        {
                            window_open =
                                true;

                            self.pending_exit_confirmation =
                                true;
                        } else {
                            window_open =
                                false;
                        }
                    }


                    draw_exit_confirmation_modal(
                        context,
                        &mut self.pending_exit_confirmation,
                        policy_dirty,
                        control_configuration_dirty,
                        policy_target.is_some(),
                        bulk_edit_mode,
                        &mut save_requested,
                        &mut bulk_save_requested,
                        &mut control_configuration_save_requested,
                        &mut exit_after_save_requested,
                        &mut exit_discard_requested,
                    );
                }
            );


        // Apply the divider movement on the next frame so the dock and the
        // preview renderer use the same split throughout the current frame.
        self.dock_height = next_dock_height;

        if let Some(position) =
            observed_window_position
        {
            let normalized_position =
                egui::pos2(
                    position.x.round(),
                    position.y.round(),
                );

            let position_changed =
                self.window_position
                    .map(
                        |previous| {
                            (previous.x
                                - normalized_position.x)
                                .abs()
                                >= 0.5
                                || (previous.y
                                    - normalized_position.y)
                                    .abs()
                                    >= 0.5
                        }
                    )
                    .unwrap_or(true);

            if position_changed {
                self.window_position =
                    Some(
                        normalized_position
                    );

                self.window_position_changed_at =
                    Some(
                        Instant::now()
                    );
            }
        }


        if let (
            Some(position),
            Some(changed_at),
        ) = (
            self.window_position,
            self.window_position_changed_at,
        ) {
            if Instant::now()
                .saturating_duration_since(
                    changed_at
                )
                >= Duration::from_millis(
                    250
                )
            {
                self.persisted_window_position =
                    Some(
                        (
                            position.x.round()
                                as i32,
                            position.y.round()
                                as i32,
                        )
                    );

                self.window_position_changed_at =
                    None;
            }
        }



        self.window_open =
            window_open;

        self.active_tab =
            active_tab;

        self.selected_playlist_id =
            selected_playlist_id;

        self.selected_playlist_policy_id =
            selected_playlist_policy_id;

        self.playlist_sort_primary =
            playlist_sort_primary;

        self.playlist_sort_primary_ascending =
            playlist_sort_primary_ascending;

        self.playlist_sort_secondary =
            playlist_sort_secondary;

        self.playlist_sort_secondary_ascending =
            playlist_sort_secondary_ascending;

        self.pending_playlist_add_policy =
            pending_playlist_add_policy;

        self.pending_playlist_create =
            pending_playlist_create;

        self.pending_playlist_edit =
            pending_playlist_edit;

        self.pending_playlist_delete =
            pending_playlist_delete;

        self.policy_sort_column =
            policy_sort_column;

        self.policy_sort_ascending =
            policy_sort_ascending;

        self.qbe_state =
            qbe_state;

        self.quick_policy_target = quick_policy_target;

        self.qbe_policy_ids =
            qbe_policy_ids;

        self.qbe_returned_count =
            qbe_returned_count;

        self.qbe_total_count =
            qbe_total_count;

        self.selected_policy_row =
            selected_policy_row;

        self.restore_selected_policy_scroll =
            restore_selected_policy_scroll;

        let bulk_selected_policy_rows_for_output =
            bulk_selected_policy_rows.clone();


        if bulk_edit_mode {
            if let Some(value) = bulk_bloom_frequency_invert.value() {
                bloom_frequency_invert = value;
            }

            if let Some(value) = bulk_invert_colors.value() {
                invert_colors = value;
            }

            if let Some(value) = bulk_flip_horizontal.value() {
                flip_horizontal = value;
            }

            if let Some(value) = bulk_flip_vertical.value() {
                flip_vertical = value;
            }
        }

        let current_editor_configuration =
            EditorConfiguration::new(
                displayed_fps,
                displayed_animation_speed,
                displayed_starting_offset_seconds,
                displayed_render_scale,
                policy_target,
                texture,
                palette,
                primitive_count,
                anti_aliasing,
                dithering,
                color_precision,
                bloom,
                audio_motion,
                bloom_intensity,
                bloom_saturation,
                bloom_threshold,
                bloom_frequency_rotation,
                bloom_frequency_invert,
                invert_colors,
                flip_horizontal,
                flip_vertical,
                hue_rotation,
            );

        let mut bulk_edit_changes =
            bulk_edit_baseline
                .map(
                    |baseline| {
                        current_editor_configuration
                            .bulk_changes_from(baseline)
                    }
                )
                .unwrap_or_default();

        // Policy Target uses a deliberate blank sentinel in Bulk Edit.
        // Blank means "no target change"; any explicit target is pending.
        bulk_edit_changes.policy_target =
            bulk_edit_mode
                && policy_target.is_some();

        bulk_edit_changes.bloom_frequency_invert =
            bulk_edit_mode
                && bulk_bloom_frequency_invert.applies();

        bulk_edit_changes.invert_colors =
            bulk_edit_mode
                && bulk_invert_colors.applies();

        bulk_edit_changes.flip_horizontal =
            bulk_edit_mode
                && bulk_flip_horizontal.applies();

        bulk_edit_changes.flip_vertical =
            bulk_edit_mode
                && bulk_flip_vertical.applies();

        bulk_edit_changes.fps =
            bulk_edit_mode && bulk_fps_selected;
        bulk_edit_changes.animation_speed =
            bulk_edit_mode && bulk_animation_speed_selected;
        bulk_edit_changes.starting_offset =
            false;
        bulk_edit_changes.render_scale =
            bulk_edit_mode && bulk_render_scale_selected;
        bulk_edit_changes.bloom_intensity =
            bulk_edit_mode && bulk_bloom_intensity_selected;
        bulk_edit_changes.bloom_saturation =
            bulk_edit_mode && bulk_bloom_saturation_selected;
        bulk_edit_changes.bloom_threshold =
            bulk_edit_mode && bulk_bloom_threshold_selected;
        bulk_edit_changes.bloom_frequency_rotation =
            bulk_edit_mode && bulk_bloom_frequency_rotation_selected;
        bulk_edit_changes.anti_aliasing =
            bulk_edit_mode && bulk_anti_aliasing_selected;
        bulk_edit_changes.dithering =
            bulk_edit_mode && bulk_dithering_selected;
        bulk_edit_changes.color_precision =
            bulk_edit_mode && bulk_color_precision_selected;
        bulk_edit_changes.bloom =
            bulk_edit_mode && bulk_bloom_selected;
        bulk_edit_changes.audio_motion =
            bulk_edit_mode
                && (
                    bulk_audio_motion_selected
                        || bulk_edit_baseline
                            .is_some_and(
                                |baseline| {
                                    audio_motion
                                        != baseline.audio_motion
                                }
                            )
                );
        bulk_edit_changes.hue_rotation =
            bulk_edit_mode && bulk_hue_rotation_selected;


        self.bulk_selected_policy_rows =
            bulk_selected_policy_rows;

        self.pending_confirmation =
            pending_confirmation;

        self.pending_policy_clone =
            pending_policy_clone;

        self.pending_policy_rename =
            pending_policy_rename;

        self.pending_policy_add_to_playlist =
            pending_policy_add_to_playlist;

        self.control_configuration =
            control_configuration.clone();

        self.displayed_fps =
            Some(
                displayed_fps
            );

        self.displayed_animation_speed =
            Some(
                displayed_animation_speed
            );

        self.displayed_starting_offset_seconds =
            Some(
                displayed_starting_offset_seconds
            );

        self.displayed_render_scale =
            Some(
                displayed_render_scale
            );

        self.fps_drag_state =
            fps_drag_state;

        self.animation_speed_drag_state =
            animation_speed_drag_state;

        self.starting_offset_drag_state =
            starting_offset_drag_state;

        self.render_scale_drag_state =
            render_scale_drag_state;

        self.bloom_intensity_drag_state =
            bloom_intensity_drag_state;

        self.bloom_saturation_drag_state =
            bloom_saturation_drag_state;

        self.bloom_threshold_drag_state =
            bloom_threshold_drag_state;

        self.bloom_frequency_rotation_drag_state =
            bloom_frequency_rotation_drag_state;

        self.policy_target =
            policy_target;

        self.status_message =
            status_message;

        self.texture =
            texture;

        self.texture_thumbnail =
            texture_thumbnail;

        self.texture_thumbnail_key =
            texture_thumbnail_key;

        self.palette =
            palette;

        self.palette_hex_input =
            palette_hex_input;

        self.color_picker_preview =
            color_picker_preview;

        self.primitive_count =
            primitive_count;

        self.anti_aliasing =
            anti_aliasing;

        self.dithering =
            dithering;

        self.color_precision =
            color_precision;

        self.bloom =
            bloom;

        self.audio_motion =
            audio_motion;

        self.bloom_intensity =
            bloom_intensity;

        self.bloom_saturation =
            bloom_saturation;

        self.bloom_threshold =
            bloom_threshold;
        self.bloom_frequency_rotation =
            bloom_frequency_rotation;
        self.bloom_frequency_invert =
            bloom_frequency_invert;
        self.invert_colors =
            invert_colors;

        self.flip_horizontal =
            flip_horizontal;

        self.flip_vertical =
            flip_vertical;

        self.bulk_bloom_frequency_invert =
            bulk_bloom_frequency_invert;

        self.bulk_invert_colors =
            bulk_invert_colors;

        self.bulk_flip_horizontal =
            bulk_flip_horizontal;

        self.bulk_flip_vertical =
            bulk_flip_vertical;

        self.hue_rotation =
            hue_rotation;

        self.hue_rotation_drag_state =
            hue_rotation_drag_state;

        self.bulk_fps_selected =
            bulk_fps_selected;
        self.bulk_animation_speed_selected =
            bulk_animation_speed_selected;
        self.bulk_starting_offset_selected =
            bulk_starting_offset_selected;
        self.bulk_render_scale_selected =
            bulk_render_scale_selected;
        self.bulk_bloom_intensity_selected =
            bulk_bloom_intensity_selected;
        self.bulk_bloom_saturation_selected =
            bulk_bloom_saturation_selected;
        self.bulk_bloom_threshold_selected =
            bulk_bloom_threshold_selected;
        self.bulk_bloom_frequency_rotation_selected =
            bulk_bloom_frequency_rotation_selected;
        self.bulk_anti_aliasing_selected =
            bulk_anti_aliasing_selected;
        self.bulk_dithering_selected =
            bulk_dithering_selected;
        self.bulk_color_precision_selected =
            bulk_color_precision_selected;
        self.bulk_bloom_selected =
            bulk_bloom_selected;
        self.bulk_audio_motion_selected =
            bulk_audio_motion_selected;
        self.bulk_hue_rotation_selected =
            bulk_hue_rotation_selected;

        let clipped_primitives =
            self.context.tessellate(
                full_output.shapes,
                full_output.pixels_per_point,
            );


        self.painter.paint_and_update_textures(
            [
                drawable_width,
                drawable_height,
            ],
            full_output.pixels_per_point,
            &clipped_primitives,
            &full_output.textures_delta,
        );


        EditorOutput {
            fps:
                displayed_fps,

            animation_speed:
                displayed_animation_speed,

            starting_offset_seconds:
                displayed_starting_offset_seconds,

            starting_offset_dragging:
                starting_offset_drag_state.is_some(),

            render_scale:
                displayed_render_scale,

            policy_target,

            texture,

            palette,

            primitive_count,

            anti_aliasing,

            dithering,

            color_precision,

            bloom,

            audio_motion,

            bloom_intensity,

            bloom_saturation,

            bloom_threshold,

            bloom_frequency_rotation,

            bloom_frequency_invert,

            invert_colors,

            flip_horizontal,

            flip_vertical,

            hue_rotation,

            policy_target_change_requested,

            save_requested,

            bulk_save_requested,

            bulk_edit_changes,

            bulk_selected_policy_rows:
                bulk_selected_policy_rows_for_output,

            cancel_requested,

            delete_requested,

            browse_shader_requested,

            export_destination_browse_requested,

            import_archive_browse_requested,
            restore_archive_browse_requested,

            manage_assignments_open_requested,
            manage_assignments_create_requested,
            bulk_create_browse_requested,

            bulk_create_requested,

            recent_shader_requested,

            clear_recent_files_requested,

            refresh_shader_requested,

            policy_row_command_requested,

            clone_policy_requested,

            rename_policy_requested,

            policy_dirty:
                if bulk_edit_mode {
                    bulk_edit_changes.any()
                } else {
                    EditorConfiguration::new(
                        displayed_fps,
                        displayed_animation_speed,
                        displayed_starting_offset_seconds,
                        displayed_render_scale,
                        policy_target,
                        texture,
                        palette,
                        primitive_count,
                        anti_aliasing,
                        dithering,
                        color_precision,
                        bloom,
                        audio_motion,
                        bloom_intensity,
                        bloom_saturation,
                        bloom_threshold,
                        bloom_frequency_rotation,
                        bloom_frequency_invert,
                        invert_colors,
                        flip_horizontal,
                        flip_vertical,
                        hue_rotation,
                    )
                    .differs_from(
                        baseline_configuration
                    )
                    || self.policy_creation_pending
                },

            control_configuration_dirty:
                control_configuration.as_ref()
                    .zip(control_configuration_baseline.as_ref())
                    .map(|(current, baseline)| current != baseline)
                    .unwrap_or(false),

            control_configuration,

            control_configuration_save_requested,

            exit_after_save_requested,

            exit_discard_requested,

            window_open:
                self.window_open,
        }
    }


    pub fn restore_policy_list_state(
        &mut self,
        sort_column: &str,
        sort_ascending: bool,
        selected_policy_row: Option<PolicyRowReference>,
        window_x: Option<i32>,
        window_y: Option<i32>,
    ) {
        self.policy_sort_column =
            match sort_column {
                "status" => {
                    PolicySortColumn::Status
                }

                "texture" => {
                    PolicySortColumn::Texture
                }

                "policy_type" => {
                    PolicySortColumn::PolicyType
                }

                _ => {
                    PolicySortColumn::Filename
                }
            };

        self.policy_sort_ascending =
            sort_ascending;

        self.selected_policy_row =
            selected_policy_row;

        self.transient_policy_selection_persisted_row =
            None;

        self.restore_selected_policy_scroll =
            self.selected_policy_row.is_some();

        self.persisted_window_position =
            window_x.zip(
                window_y
            );

        self.window_position =
            self.persisted_window_position
                .map(
                    |(
                        x,
                        y,
                    )| {
                        egui::pos2(
                            x as f32,
                            y as f32,
                        )
                    }
                );

        self.window_position_changed_at =
            None;
    }


    pub fn select_policy_row_transiently(
        &mut self,
        row: PolicyRowReference,
    ) {
        // Clone focus is now treated as an ordinary selection so state.json
        // follows the newly-created policy instead of preserving the original.
        self.transient_policy_selection_persisted_row =
            None;

        self.selected_policy_row =
            Some(
                row
            );

        self.restore_selected_policy_scroll =
            true;
    }


    pub fn active_selected_policy_row(
        &self,
    ) -> Option<PolicyRowReference> {
        self.selected_policy_row.clone()
    }


    pub fn policy_list_state_snapshot(
        &self,
    ) -> PolicyListStateSnapshot {
        PolicyListStateSnapshot {
            sort_column:
                match self.policy_sort_column {
                    PolicySortColumn::Filename =>
                        "filename",

                    PolicySortColumn::Status =>
                        "status",

                    PolicySortColumn::Texture =>
                        "texture",

                    PolicySortColumn::PolicyType =>
                        "policy_type",
                }
                .to_string(),

            sort_ascending:
                self.policy_sort_ascending,

            selected_policy_row:
                self.selected_policy_row.clone(),

            window_x:
                self.persisted_window_position
                    .map(
                        |(
                            x,
                            _,
                        )| {
                            x
                        }
                    ),

            window_y:
                self.persisted_window_position
                    .map(
                        |(
                            _,
                            y,
                        )| {
                            y
                        }
                    ),
        }
    }


    pub fn request_close(
        &mut self,
    ) {

        crate::nested_tabs::cancel_language_preview(&self.context);
        self.commit_window_position();

        self.close_requested =
            true;
    }


    fn commit_window_position(
        &mut self,
    ) {

        if let Some(position) =
            self.window_position
        {
            self.persisted_window_position =
                Some(
                    (
                        position.x.round()
                            as i32,
                        position.y.round()
                            as i32,
                    )
                );

            self.window_position_changed_at =
                None;
        }
    }


    pub fn begin_policy_clone(
        &mut self,
        row: PolicyRowReference,
        suggested_name: String,
    ) {
        self.pending_policy_clone =
            Some(
                PendingPolicyClone {
                    row,
                    policy_name:
                        suggested_name,
                    validation_message:
                        String::new(),
                }
            );
    }


    pub fn complete_policy_clone(
        &mut self,
    ) {
        self.pending_policy_clone =
            None;
    }


    pub fn set_policy_clone_validation_message(
        &mut self,
        message: impl Into<String>,
    ) {
        if let Some(
            pending
        ) =
            self.pending_policy_clone
                .as_mut()
        {
            pending.validation_message =
                message.into();
        }
    }


    pub fn begin_policy_rename(
        &mut self,
        row: PolicyRowReference,
    ) {
        self.pending_policy_rename =
            Some(
                PendingPolicyRename {
                    policy_name:
                        row.policy_key.clone(),
                    row,
                    validation_message:
                        String::new(),
                }
            );
    }


    pub fn complete_policy_rename(
        &mut self,
    ) {
        self.pending_policy_rename =
            None;
    }


    pub fn set_policy_rename_validation_message(
        &mut self,
        message: impl Into<String>,
    ) {
        if let Some(
            pending
        ) =
            self.pending_policy_rename
                .as_mut()
        {
            pending.validation_message =
                message.into();
        }
    }


    pub fn select_policy_row_persistently(
        &mut self,
        row: PolicyRowReference,
    ) {
        self.transient_policy_selection_persisted_row =
            None;

        self.selected_policy_row =
            Some(
                row
            );

        self.restore_selected_policy_scroll =
            true;
    }


    pub fn set_status_message(
        &mut self,
        message: impl Into<String>,
    ) {
        self.status_message =
            message.into();
    }


    pub fn set_export_destination(
        &self,
        destination: &std::path::Path,
    ) {
        crate::export_data::set_destination(
            &self.context,
            destination,
        );
    }


    pub fn set_import_archive(
        &self,
        archive: &std::path::Path,
    ) {
        crate::import_data::set_archive(
            &self.context,
            archive,
        );
    }


    pub fn set_restore_archive(
        &self,
        archive: &std::path::Path,
    ) {
        crate::manage_backup::set_restore_archive(
            &self.context,
            archive,
        );
    }


    pub fn initialize_configuration(
        &mut self,
        fps: u32,
        animation_speed: f32,
        starting_offset_seconds: f32,
        render_scale: f32,
        policy_target: Option<PolicyTarget>,
        anti_aliasing: AntiAliasingSelection,
        dithering: DitheringSelection,
        color_precision: ColorPrecisionSelection,
        bloom: BloomSelection,
        audio_motion: crate::render_audio_motion::AudioMotionEffect,
        bloom_intensity: f32,
        bloom_saturation: f32,
        bloom_threshold: f32,
        bloom_frequency_rotation: f32,
        bloom_frequency_invert: bool,
        invert_colors: bool,
        flip_horizontal: bool,
        flip_vertical: bool,
        hue_rotation: f32,
        active_texture_selection: Option<(
            crate::parse_texture_specification::TextureSpecification,
            crate::palettes::PaletteColor,
        )>,
        policy_exists: bool,
        status_message: impl Into<String>,
    ) {
        self.displayed_fps =
            Some(
                fps.clamp(
                    crate::define_constants::MIN_RENDER_FPS,
                    crate::define_constants::MAX_RENDER_FPS,
                )
            );

        self.displayed_animation_speed =
            Some(
                normalize_editor_float(
                    animation_speed
                )
            );

        self.displayed_starting_offset_seconds =
            Some(
                normalize_starting_offset(
                    starting_offset_seconds.clamp(
                        STARTING_OFFSET_MIN,
                        STARTING_OFFSET_MAX,
                    )
                )
            );

        self.displayed_render_scale =
            Some(
                normalize_editor_float(
                    render_scale
                )
            );

        self.policy_target =
            policy_target;

        self.anti_aliasing =
            anti_aliasing;

        self.dithering =
            dithering;

        self.color_precision =
            color_precision;

        self.bloom =
            bloom;

        self.audio_motion =
            audio_motion;

        self.bloom_intensity =
            bloom_intensity.clamp(
                crate::render_bloom::BLOOM_INTENSITY_MIN,
                crate::render_bloom::BLOOM_INTENSITY_MAX,
            );

        self.bloom_saturation =
            bloom_saturation.clamp(
                crate::render_bloom::BLOOM_SATURATION_MIN,
                crate::render_bloom::BLOOM_SATURATION_MAX,
            );

        self.invert_colors = invert_colors;

        self.flip_horizontal = flip_horizontal;

        self.flip_vertical = flip_vertical;

        self.hue_rotation =
            crate::postprocess_shader::validate_hue_rotation(hue_rotation)
                .unwrap_or(crate::postprocess_shader::HUE_ROTATION_DEFAULT);

        self.bloom_threshold =
            bloom_threshold.clamp(
                crate::render_bloom::BLOOM_THRESHOLD_MIN,
                crate::render_bloom::BLOOM_THRESHOLD_MAX,
            );

        self.bloom_frequency_rotation =
            bloom_frequency_rotation.clamp(
                crate::render_bloom::BLOOM_FREQUENCY_ROTATION_MIN,
                crate::render_bloom::BLOOM_FREQUENCY_ROTATION_MAX,
            );

        self.bloom_frequency_invert =
            bloom_frequency_invert;

        if let Some((
            specification,
            palette,
        )) = active_texture_selection
        {
            self.texture =
                TextureSelection::from_family(
                    specification.family
                );

            self.palette =
                PaletteSelection::from_palette(
                    palette
                );

            self.palette_hex_input =
                self.palette.name();

            self.primitive_count =
                specification
                    .requested_primitive_count
                    .clamp(
                        2,
                        1024,
                    ) as u32;
        }

        self.fps_drag_state =
            None;

        self.animation_speed_drag_state =
            None;

        self.starting_offset_drag_state =
            None;

        self.render_scale_drag_state =
            None;

        self.bloom_intensity_drag_state =
            None;

        self.bloom_threshold_drag_state =
            None;

        self.bloom_frequency_rotation_drag_state =
            None;

        self.status_message =
            status_message.into();

        self.policy_creation_pending =
            self.policy_target.is_some()
                && !policy_exists;

        self.initial_configuration =
            Some(
                EditorConfiguration::new(
                    self.displayed_fps
                        .unwrap_or(fps),
                    self.displayed_animation_speed
                        .unwrap_or(animation_speed),
                    self.displayed_starting_offset_seconds
                        .unwrap_or(starting_offset_seconds),
                    self.displayed_render_scale
                        .unwrap_or(render_scale),
                    self.policy_target,
                    self.texture,
                    self.palette,
                    self.primitive_count,
                    self.anti_aliasing,
                    self.dithering,
                    self.color_precision,
                    self.bloom,
                    self.audio_motion,
                    self.bloom_intensity,
                    self.bloom_saturation,
                    self.bloom_threshold,
                    self.bloom_frequency_rotation,
                    self.bloom_frequency_invert,
                    self.invert_colors,
                    self.flip_horizontal,
                    self.flip_vertical,
                    self.hue_rotation,
                )
            );
    }


    pub fn begin_manage_assignments(&mut self, rows: Vec<crate::assign_shader_policies::ManagedAssignmentRow>) {
        self.manage_assignments = Some(rows);
        self.manage_filter.clear();
        self.manage_missing_only = false;
        self.manage_confirmation_open = false;
    }

    pub fn begin_bulk_policy_creation(
        &mut self,
        candidates: Vec<BulkCreateCandidate>,
        rejected_count: usize,
    ) {
        self.pending_bulk_create_candidates =
            Some(
                candidates
            );

        self.pending_bulk_create_rejected_count =
            rejected_count;

        self.pending_bulk_create_external_target =
            None;
    }


    pub fn complete_bulk_policy_creation(
        &mut self,
    ) {
        self.pending_bulk_create_candidates =
            None;

        self.pending_bulk_create_rejected_count =
            0;

        self.pending_bulk_create_external_target =
            None;
    }


    pub fn complete_bulk_save(
        &mut self,
        active_policy_was_selected: bool,
    ) {
        // Preserve the exact editor state that existed when Bulk Edit began.
        // This may contain unsaved single-policy changes and therefore must
        // not be replaced with initial_configuration after a successful
        // Bulk Edit operation.
        let suspended_editor_state =
            self.bulk_edit_baseline;

        self.bulk_fps_selected = false;
        self.bulk_animation_speed_selected = false;
        self.bulk_starting_offset_selected = false;
        self.bulk_render_scale_selected = false;
        self.bulk_bloom_intensity_selected = false;
        self.bulk_bloom_saturation_selected = false;
        self.bulk_bloom_threshold_selected = false;
        self.bulk_bloom_frequency_rotation_selected = false;
        self.bulk_anti_aliasing_selected = false;
        self.bulk_dithering_selected = false;
        self.bulk_color_precision_selected = false;
        self.bulk_bloom_selected = false;
        self.bulk_audio_motion_selected = false;
        self.bulk_hue_rotation_selected = false;

        self.bulk_selected_policy_rows.clear();

        self.pending_bulk_save_confirmation =
            false;

        self.bulk_edit_baseline =
            None;

        self.bulk_bloom_frequency_invert =
            BulkBooleanSelection::Unchanged;

        self.bulk_invert_colors =
            BulkBooleanSelection::Unchanged;

        self.bulk_flip_horizontal =
            BulkBooleanSelection::Unchanged;

        self.bulk_flip_vertical =
            BulkBooleanSelection::Unchanged;


        if active_policy_was_selected {
            self.accept_current_configuration();
            return;
        }


        let Some(
            baseline
        ) =
            suspended_editor_state
        else {
            return;
        };


        self.displayed_fps =
            Some(
                baseline.fps
            );

        self.displayed_animation_speed =
            Some(
                baseline.animation_speed
            );

        self.displayed_starting_offset_seconds =
            Some(
                baseline.starting_offset_seconds
            );

        self.displayed_render_scale =
            Some(
                baseline.render_scale
            );

        self.policy_target =
            baseline.policy_target;

        self.texture =
            baseline.texture;

        self.palette =
            baseline.palette;

        self.palette_hex_input =
            baseline.palette
                .palette()
                .to_hex();

        self.color_picker_preview =
            egui::Color32::from_rgb(
                baseline.palette
                    .palette()
                    .red(),
                baseline.palette
                    .palette()
                    .green(),
                baseline.palette
                    .palette()
                    .blue(),
            );

        self.primitive_count =
            baseline.primitive_count;

        self.anti_aliasing =
            baseline.anti_aliasing;

        self.dithering =
            baseline.dithering;

        self.color_precision =
            baseline.color_precision;

        self.bloom =
            baseline.bloom;

        self.audio_motion =
            baseline.audio_motion;

        self.bloom_intensity =
            baseline.bloom_intensity;

        self.bloom_saturation =
            baseline.bloom_saturation;

        self.bloom_threshold =
            baseline.bloom_threshold;
        self.bloom_frequency_rotation =
            baseline.bloom_frequency_rotation;

        self.bloom_frequency_invert =
            baseline.bloom_frequency_invert;

        self.invert_colors =
            baseline.invert_colors;

        self.flip_horizontal =
            baseline.flip_horizontal;

        self.flip_vertical =
            baseline.flip_vertical;

        self.hue_rotation =
            baseline.hue_rotation;

        self.fps_drag_state =
            None;

        self.animation_speed_drag_state =
            None;

        self.starting_offset_drag_state =
            None;

        self.render_scale_drag_state =
            None;

        self.bloom_intensity_drag_state =
            None;

        self.bloom_saturation_drag_state =
            None;

        self.bloom_threshold_drag_state =
            None;

        self.bloom_frequency_rotation_drag_state =
            None;

        self.hue_rotation_drag_state =
            None;

        self.bulk_fps_selected = false;
        self.bulk_animation_speed_selected = false;
        self.bulk_starting_offset_selected = false;
        self.bulk_render_scale_selected = false;
        self.bulk_bloom_intensity_selected = false;
        self.bulk_bloom_saturation_selected = false;
        self.bulk_bloom_threshold_selected = false;
        self.bulk_bloom_frequency_rotation_selected = false;
        self.bulk_anti_aliasing_selected = false;
        self.bulk_dithering_selected = false;
        self.bulk_color_precision_selected = false;
        self.bulk_bloom_selected = false;
        self.bulk_audio_motion_selected = false;
        self.bulk_hue_rotation_selected = false;
    }


    pub fn accept_current_configuration(
        &mut self,
    ) {
        self.policy_creation_pending =
            false;


        if let (
            Some(fps),
            Some(animation_speed),
            Some(starting_offset_seconds),
            Some(render_scale),
        ) = (
            self.displayed_fps,
            self.displayed_animation_speed,
            self.displayed_starting_offset_seconds,
            self.displayed_render_scale,
        ) {
            self.initial_configuration =
                Some(
                    EditorConfiguration::new(
                        fps,
                        animation_speed,
                        starting_offset_seconds,
                        render_scale,
                        self.policy_target,
                        self.texture,
                        self.palette,
                        self.primitive_count,
                        self.anti_aliasing,
                        self.dithering,
                        self.color_precision,
                        self.bloom,
                        self.audio_motion,
                        self.bloom_intensity,
                        self.bloom_saturation,
                        self.bloom_threshold,
                        self.bloom_frequency_rotation,
                        self.bloom_frequency_invert,
                        self.invert_colors,
                        self.flip_horizontal,
                        self.flip_vertical,
                        self.hue_rotation,
                    )
                );
        }
    }

    pub fn accept_control_configuration(
        &mut self,
    ) {
        self.control_configuration_baseline =
            self.control_configuration.clone();
    }


    pub fn destroy(
        &mut self,
    ) {
        self.painter.destroy();
    }
}


fn normalize_editor_float(
    value: f32,
) -> f32 {

    (value * 100.0)
        .round()
        / 100.0
}


fn normalize_starting_offset(
    value: f32,
) -> f32 {

    (value * 1000.0)
        .round()
        / 1000.0
}


fn update_hover_help(
    response: &egui::Response,
    hover_help_message: &mut Option<String>,
    message: impl Into<String>,
) {
    if response.hovered() {
        *hover_help_message =
            Some(message.into());
    }
}



fn draw_editor_tab_bar(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    active_tab: &mut EditorTab,
    bulk_edit_mode: bool,
) {
    // One horizontal parent-tab rail. The space previously occupied by the
    // second rail is returned to the tab content panel.
    const TABS: [EditorTab; 6] = [
        EditorTab::Policies,
        EditorTab::Playlists,
        EditorTab::Rendering,
        EditorTab::Textures,
        EditorTab::PostProcessing,
        EditorTab::Config,
    ];

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0 * metrics.scale;
        for &tab in &TABS {
            let label = match tab {
                EditorTab::Policies => crate::manage_localization::runtime_text("editor.tab.policies"),
                EditorTab::Playlists => crate::manage_localization::runtime_text("editor.tab.playlists"),
                EditorTab::Rendering => crate::manage_localization::runtime_text("editor.tab.rendering"),
                EditorTab::Textures => crate::manage_localization::runtime_text("editor.tab.textures"),
                EditorTab::PostProcessing => crate::manage_localization::runtime_text("editor.tab.post_processing"),
                EditorTab::Config => crate::manage_localization::runtime_text("editor.tab.configuration"),
            };
            let selected = *active_tab == tab;
            let enabled = !bulk_edit_mode || tab != EditorTab::Config;
            let visuals = &ui.visuals().widgets;
            let fill = if selected {
                visuals.active.bg_fill
            } else {
                visuals.inactive.bg_fill
            };
            let stroke = if selected {
                visuals.active.bg_stroke
            } else {
                visuals.inactive.bg_stroke
            };
            let button = egui::Button::new(
                egui::RichText::new(label).strong()
            )
            .fill(fill)
            .stroke(stroke)
            .min_size(egui::vec2(0.0, 27.0 * metrics.scale));
            if ui.add_enabled(enabled, button).clicked() {
                *active_tab = tab;
            }
        }
    });
}


#[allow(clippy::too_many_arguments)]
fn draw_compact_header(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    shader_information: Option<&ShaderInformation>,
    selected_policy_row: Option<&PolicyRowReference>,
    branding_texture: &egui::TextureHandle,
    branding_aspect_ratio: f32,
    configuration_changed: bool,
    recent_shader_paths: &[PathBuf],
    policy_target: &mut Option<PolicyTarget>,
    bulk_edit_mode: bool,
    bulk_edit_baseline: Option<EditorConfiguration>,
    screensaver_target_available: bool,
    wallpaper_target_available: bool,
    screensaver_target_session_restricted: bool,
    wallpaper_target_session_restricted: bool,
    browse_shader_requested: &mut bool,
    bulk_create_browse_requested: &mut bool,
    recent_shader_requested: &mut Option<usize>,
    clear_recent_files_requested: &mut bool,
    policy_target_change_requested: &mut Option<PolicyTarget>,
    status_message: &mut String,
    hover_help_message: &mut Option<String>,
) {
    // The branding thumbnail is deliberately positioned independently of
    // the left-side header flow so its height cannot push Policy Name /
    // Filename / Folder / Type downward.
    let branding_width =
        130.0 * metrics.scale;

    let branding_height =
        branding_width
            / branding_aspect_ratio
                .max(0.001);

    let branding_rect =
        egui::Rect::from_min_size(
            egui::pos2(
                ui.max_rect().right()
                    - branding_width,
                ui.cursor().top(),
            ),
            egui::vec2(
                branding_width,
                branding_height,
            ),
        );

    ui.painter().image(
        branding_texture.id(),
        branding_rect,
        egui::Rect::from_min_max(
            egui::pos2(
                0.0,
                0.0,
            ),
            egui::pos2(
                1.0,
                1.0,
            ),
        ),
        egui::Color32::WHITE,
    );

    ui.horizontal(
        |ui| {
            ui.with_layout(
                egui::Layout::left_to_right(
                    egui::Align::Center
                ),
                |ui| {
                    let selected_text =
                        match *policy_target {
                            Some(
                                PolicyTarget::Screensaver
                            ) =>
                                crate::manage_localization::runtime_text(
                                    "target.screensaver"
                                ),
                            Some(
                                PolicyTarget::Wallpaper
                            ) =>
                                crate::manage_localization::runtime_text(
                                    "target.wallpaper"
                                ),
                            Some(
                                PolicyTarget::Windowshader
                            ) =>
                                "Windowshader".to_string(),
                            Some(
                                PolicyTarget::Unassigned
                            ) =>
                                crate::manage_localization::runtime_text(
                                    "target.unassigned"
                                ),
                            None if bulk_edit_mode =>
                                String::new(),

                            None =>
                                crate::manage_localization::runtime_text("editor.select"),
                        };

                    // The canonical default.glsl policies are fallbacks.
                    // Their rendering settings remain editable, but their
                    // Policy Target assignments are immutable. Bulk Edit is
                    // intentionally not disabled here because other checked
                    // policies may still be retargeted.
                    let policy_target_locked =
                        !bulk_edit_mode
                            && selected_policy_row
                                .map(
                                    |row| {
                                        crate::manage_policies::is_protected_default_policy(
                                            row.policy_id
                                        )
                                        .unwrap_or(false)
                                    }
                                )
                                .unwrap_or(false);


                    ui.label(
                        egui::RichText::new(
                            crate::manage_localization::runtime_text("editor.policy_target")
                        )
                        .strong(),
                    );

                    let target_response =
                        ui.add_enabled_ui(
                            !policy_target_locked,
                            |ui| {
                                                egui::ComboBox::from_id_source(
                                                    "editor_compact_policy_target"
                                                )
                                                .selected_text(
                                                    selected_text
                                                )
                                                .width(
                                                    130.0 * metrics.scale
                                                )
                                                .show_ui(
                                                    ui,
                                                    |ui| {
                                                        if bulk_edit_mode {
                                                            let no_change_response =
                                                                ui.selectable_label(
                                                                    policy_target.is_none(),
                                                                    crate::manage_localization::runtime_text("editor.no_change"),
                                                                );

                                                            update_hover_help(
                                                                &no_change_response,
                                                                hover_help_message,
                                                                crate::manage_localization::runtime_text("editor.leave_policy_target_unchanged_for_every_checked_policy"),
                                                            );

                                                            if no_change_response.clicked() {
                                                                *policy_target =
                                                                    None;

                                                                *policy_target_change_requested =
                                                                    None;

                                                                ui.close();
                                                            }

                                                            ui.separator();
                                                        }

                                                        let screensaver_response =
                                                            ui.add_enabled(
                                                                bulk_edit_mode
                                                                    || screensaver_target_available,
                                                                egui::SelectableLabel::new(
                                                                    *policy_target
                                                                        == Some(
                                                                            PolicyTarget::Screensaver
                                                                        ),
                                                                    crate::manage_localization::runtime_text("target.screensaver"),
                                                                ),
                                                            );

                                                        update_hover_help(
                                                            &screensaver_response,
                                                            hover_help_message,
                                                            if screensaver_target_available {
                                                                crate::manage_localization::runtime_text("editor.load_or_create_the_policy_used_for_screensaver_rendering")
                                                            } else if screensaver_target_session_restricted {
                                                                crate::manage_localization::runtime_text("editor.this_editing_session_was_opened_for_the_active_wallpaper_only")
                                                            } else {
                                                                crate::manage_localization::runtime_text("editor.this_shader_is_unavailable_for_screensaver_use_because_it_does")
                                                            },
                                                        );

                                                        if screensaver_response.clicked()
                                                            && *policy_target
                                                                != Some(
                                                                    PolicyTarget::Screensaver
                                                                )
                                                        {
                                                            if bulk_edit_mode {
                                                                *policy_target =
                                                                    Some(
                                                                        PolicyTarget::Screensaver
                                                                    );

                                                                // Bulk Edit target dirty-state is derived from
                                                                // the persistent target versus the Bulk baseline.
                                                                // Do not emit a single-policy target-switch event.
                                                                *policy_target_change_requested =
                                                                    None;
                                                            } else if configuration_changed
                                                                && policy_target.is_some()
                                                            {
                                                                *status_message =
                                                                    crate::manage_localization::runtime_text("editor.save_or_cancel_the_current_changes_before_switching_policy_targets")
                                                                        .to_string();
                                                            } else {
                                                                *policy_target_change_requested =
                                                                    Some(
                                                                        PolicyTarget::Screensaver
                                                                    );
                                                            }

                                                            ui.close();
                                                        }

                                                        let wallpaper_response =
                                                            ui.add_enabled(
                                                                bulk_edit_mode
                                                                    || wallpaper_target_available,
                                                                egui::SelectableLabel::new(
                                                                    *policy_target
                                                                        == Some(
                                                                            PolicyTarget::Wallpaper
                                                                        ),
                                                                    crate::manage_localization::runtime_text("target.wallpaper"),
                                                                ),
                                                            );

                                                        update_hover_help(
                                                            &wallpaper_response,
                                                            hover_help_message,
                                                            if wallpaper_target_available {
                                                                crate::manage_localization::runtime_text("editor.load_or_create_the_policy_used_for_wallpaper_rendering")
                                                            } else if wallpaper_target_session_restricted {
                                                                crate::manage_localization::runtime_text("editor.this_editing_session_was_opened_for_the_active_screensaver_only")
                                                            } else {
                                                                crate::manage_localization::runtime_text("editor.this_shader_is_unavailable_for_wallpaper_use_because_it_does")
                                                            },
                                                        );

                                                        if wallpaper_response.clicked()
                                                            && *policy_target
                                                                != Some(
                                                                    PolicyTarget::Wallpaper
                                                                )
                                                        {
                                                            if bulk_edit_mode {
                                                                *policy_target =
                                                                    Some(
                                                                        PolicyTarget::Wallpaper
                                                                    );

                                                                // Bulk Edit target dirty-state is derived from
                                                                // the persistent target versus the Bulk baseline.
                                                                // Do not emit a single-policy target-switch event.
                                                                *policy_target_change_requested =
                                                                    None;
                                                            } else if configuration_changed
                                                                && policy_target.is_some()
                                                            {
                                                                *status_message =
                                                                    crate::manage_localization::runtime_text("editor.save_or_cancel_the_current_changes_before_switching_policy_targets")
                                                                        .to_string();
                                                            } else {
                                                                *policy_target_change_requested =
                                                                    Some(
                                                                        PolicyTarget::Wallpaper
                                                                    );
                                                            }

                                                            ui.close();
                                                        }

                                                        let unassigned_response =
                                                            ui.selectable_label(
                                                                *policy_target
                                                                    == Some(
                                                                        PolicyTarget::Unassigned
                                                                    ),
                                                                "Unassigned",
                                                            );

                                                        update_hover_help(
                                                            &unassigned_response,
                                                            hover_help_message,
                                                            crate::manage_localization::runtime_text("editor.keep_this_policy_and_all_of_its_settings_but_exclude"),
                                                        );

                                                        if unassigned_response.clicked()
                                                            && *policy_target
                                                                != Some(
                                                                    PolicyTarget::Unassigned
                                                                )
                                                        {
                                                            if bulk_edit_mode {
                                                                *policy_target =
                                                                    Some(
                                                                        PolicyTarget::Unassigned
                                                                    );

                                                                // Bulk Edit target dirty-state is derived from
                                                                // the persistent target versus the Bulk baseline.
                                                                // Do not emit a single-policy target-switch event.
                                                                *policy_target_change_requested =
                                                                    None;
                                                            } else if configuration_changed
                                                                && policy_target.is_some()
                                                            {
                                                                *status_message =
                                                                    crate::manage_localization::runtime_text("editor.save_or_cancel_the_current_changes_before_switching_policy_targets")
                                                                        .to_string();
                                                            } else {
                                                                *policy_target_change_requested =
                                                                    Some(
                                                                        PolicyTarget::Unassigned
                                                                    );
                                                            }

                                                            ui.close();
                                                        }
                                                    },
                                                );

                            },
                        );


                    let bulk_policy_target_changed =
                        bulk_edit_mode
                            && policy_target.is_some();


                    if bulk_policy_target_changed {
                        editor_theme::paint_bulk_edit_border(
                            ui,
                            target_response.response.rect,
                            metrics.scale,
                        );
                    }


                    if policy_target_locked {
                        update_hover_help(
                            &target_response.response,
                            hover_help_message,
                            "default.glsl provides Screenshaver's guaranteed fallback policy. Its Policy Target cannot be changed.",
                        );
                    }


                },
            );


        },
    );


    let (
        policy_name,
        filename,
        folder,
        shader_type,
    ) =
        if let Some(information) =
            shader_information
        {
            (
                information.policy_name.clone(),
                information.filename.clone(),
                information.folder.clone(),
                information.shader_type.clone(),
            )
        } else {
            (
                "—".to_string(),
                crate::manage_localization::runtime_text("editor.no_shader_loaded"),
                "—".to_string(),
                "—".to_string(),
            )
        };

    ui.vertical(
        |ui| {
            ui.set_max_width(
                (ui.available_width()
                    - 150.0 * metrics.scale)
                    .max(260.0 * metrics.scale)
            );

                    egui::Grid::new(
                        "editor_compact_shader_information"
                    )
                    .num_columns(2)
                    .min_col_width(
                        82.0 * metrics.scale
                    )
                    .spacing(
                        egui::vec2(
                            8.0 * metrics.scale,
                            1.0 * metrics.scale,
                        )
                    )
                    .show(
                        ui,
                        |ui| {
                            ui.label(crate::manage_localization::runtime_text("editor.policy_name"));
                            ui.label(policy_name);
                            ui.end_row();

                            ui.label(crate::manage_localization::runtime_text("editor.filename"));
                            ui.label(filename);
                            ui.end_row();

                            ui.label(crate::manage_localization::runtime_text("editor.folder"));
                            let folder_response =
                                ui.label(
                                    truncate_middle(
                                        &folder,
                                        66,
                                    )
                                );
                            folder_response.on_hover_text(
                                &folder
                            );
                            ui.end_row();

                            ui.label(crate::manage_localization::runtime_text("editor.type"));
                            ui.label(shader_type);
                            ui.end_row();
                        },
                    );
        },
    );
}


// ------------------------------------------------------------
// MAIN WINDOW SUPPORT
// ------------------------------------------------------------

fn draw_compact_action_row(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    can_save: bool,
    can_cancel: bool,
    bulk_edit_mode: bool,
    bulk_selected_policy_rows: &mut Vec<PolicyRowReference>,
    pending_bulk_save_confirmation: &mut bool,
    save_requested: &mut bool,
    cancel_requested: &mut bool,
    displayed_fps: &mut u32,
    displayed_animation_speed: &mut f32,
    displayed_starting_offset_seconds: &mut f32,
    displayed_render_scale: &mut f32,
    policy_target: &mut Option<PolicyTarget>,
    policy_target_change_requested: &mut Option<PolicyTarget>,
    texture: &mut TextureSelection,
    palette: &mut PaletteSelection,
    primitive_count: &mut u32,
    anti_aliasing: &mut AntiAliasingSelection,
    dithering: &mut DitheringSelection,
    color_precision: &mut ColorPrecisionSelection,
    bloom: &mut BloomSelection,
    bloom_intensity: &mut f32,
    bloom_threshold: &mut f32,
    bloom_frequency_rotation: &mut f32,
    bloom_frequency_invert: &mut bool,
    invert_colors: &mut bool,
    flip_horizontal: &mut bool,
    flip_vertical: &mut bool,
    hue_rotation: &mut f32,
    baseline_configuration: EditorConfiguration,
    fps_drag_state: &mut Option<SliderDragState>,
    animation_speed_drag_state: &mut Option<SliderDragState>,
    starting_offset_drag_state: &mut Option<SliderDragState>,
    render_scale_drag_state: &mut Option<SliderDragState>,
    bloom_threshold_drag_state: &mut Option<SliderDragState>,
    status_message: &mut String,
    hover_help_message: &mut Option<String>,
    shader_information: Option<&ShaderInformation>,
    policy_changed: bool,
    control_configuration_dirty: bool,
) {
    let button_size =
        egui::vec2(
            103.0 * metrics.scale,
            28.0 * metrics.scale,
        );

    ui.horizontal(
        |ui| {
            let save_response =
                ui.add_enabled(
                    if bulk_edit_mode {
                        true
                    } else {
                        can_save
                    },
                    egui::Button::new(
                        crate::manage_localization::runtime_text("editor.save_policy")
                    )
                    .min_size(
                        button_size
                    )
                    .fill(
                        egui::Color32::from_rgb(
                            44,
                            126,
                            72,
                        )
                    ),
                );

            update_hover_help(
                &save_response,
                hover_help_message,
                crate::manage_localization::runtime_text("editor.save_the_current_per_shader_policy"),
            );

            if save_response.clicked() {
                if bulk_edit_mode {
                    *pending_bulk_save_confirmation =
                        true;
                } else {
                    *save_requested =
                        true;

                    *status_message =
                        crate::manage_localization::runtime_text("editor.saving_policy")
                            .to_string();
                }
            }

            let cancel_response =
                ui.add_enabled(
                    if bulk_edit_mode {
                        true
                    } else {
                        can_cancel
                    },
                    egui::Button::new(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .min_size(
                        egui::vec2(
                            72.0 * metrics.scale,
                            button_size.y,
                        )
                    ),
                );

            update_hover_help(
                &cancel_response,
                hover_help_message,
                crate::manage_localization::runtime_text("editor.discard_changes_made_during_this_editor_session"),
            );

            if cancel_response.clicked() {
                *cancel_requested =
                    true;

                *displayed_fps =
                    baseline_configuration.fps;
                *displayed_animation_speed =
                    baseline_configuration.animation_speed;
                *displayed_starting_offset_seconds =
                    baseline_configuration.starting_offset_seconds;
                *displayed_render_scale =
                    baseline_configuration.render_scale;
                *policy_target =
                    baseline_configuration.policy_target;
                *texture =
                    baseline_configuration.texture;
                *palette =
                    baseline_configuration.palette;
                *primitive_count =
                    baseline_configuration.primitive_count;
                *anti_aliasing =
                    baseline_configuration.anti_aliasing;
                *dithering =
                    baseline_configuration.dithering;
                *color_precision =
                    baseline_configuration.color_precision;
                *bloom =
                    baseline_configuration.bloom;
                *bloom_intensity =
                    baseline_configuration.bloom_intensity;

                *bloom_threshold =
                    baseline_configuration.bloom_threshold;
                *bloom_frequency_rotation =
                    baseline_configuration.bloom_frequency_rotation;
                *bloom_frequency_invert =
                    baseline_configuration.bloom_frequency_invert;
                *invert_colors =
                    baseline_configuration.invert_colors;

                *flip_horizontal =
                    baseline_configuration.flip_horizontal;

                *flip_vertical =
                    baseline_configuration.flip_vertical;

                *hue_rotation =
                    baseline_configuration.hue_rotation;
                *fps_drag_state =
                    None;
                *animation_speed_drag_state =
                    None;
                *starting_offset_drag_state =
                    None;
                *render_scale_drag_state =
                    None;
                *bloom_threshold_drag_state =
                    None;
                if bulk_edit_mode {
                    *pending_bulk_save_confirmation =
                        false;

                    bulk_selected_policy_rows.clear();

                    *policy_target_change_requested =
                        None;

                    *status_message =
                        crate::manage_localization::runtime_text("editor.bulk_edit_mode_canceled")
                            .to_string();
                } else {
                    *status_message =
                        crate::manage_localization::runtime_text("editor.changes_canceled")
                            .to_string();
                }
            }



            let policy_text =
                if shader_information.is_none() {
                    crate::manage_localization::runtime_text("editor.policy")
                } else if policy_changed {
                    crate::manage_localization::runtime_text("editor.policy_modified")
                } else {
                    crate::manage_localization::runtime_text("editor.policy_unchanged")
                };


            let config_text =
                if control_configuration_dirty {
                    crate::manage_localization::runtime_text("editor.config_modified")
                } else {
                    crate::manage_localization::runtime_text("editor.config_unchanged")
                };


            ui.with_layout(
                egui::Layout::right_to_left(
                    egui::Align::Center
                ),
                |ui| {
                    egui::Frame::group(
                        ui.style()
                    )
                    .inner_margin(
                        egui::Margin::symmetric(
                            (8.0 * metrics.scale)
                                .round()
                                .clamp(
                                    i8::MIN as f32,
                                    i8::MAX as f32,
                                ) as i8,
                            (3.0 * metrics.scale)
                                .round()
                                .clamp(
                                    i8::MIN as f32,
                                    i8::MAX as f32,
                                ) as i8,
                        )
                    )
                    .show(
                        ui,
                        |ui| {
                            ui.label(
                                egui::RichText::new(
                                    format!(
                                        "{}   {}",
                                        policy_text,
                                        config_text,
                                    )
                                )
                                .strong(),
                            );
                        },
                    );
                },
            );
        },
    );
}


fn draw_compact_status_row(
    ui: &mut egui::Ui,
    _metrics: EditorMetrics,
    displayed_status: &str,
) {
    ui.separator();

    // The status bar is now reserved exclusively for transient
    // Information / Warning / Error messages.  Persistent Policy and Config
    // dirty-state indicators are drawn in a dedicated text box beside
    // the Save/Cancel controls.
    let informational_status =
        if displayed_status
            .eq_ignore_ascii_case(
                "Ready"
            )
            || displayed_status
                .to_ascii_lowercase()
                .contains(
                    &crate::manage_localization::runtime_text("editor.loaded_and_rendering")
                )
        {
            ""
        } else {
            displayed_status
        };

    ui.label(
        truncate_middle(
            informational_status,
            96,
        )
    );
}




fn truncate_middle(
    value: &str,
    maximum_characters: usize,
) -> String {
    let character_count =
        value.chars().count();

    if character_count
        <= maximum_characters
        || maximum_characters < 7
    {
        return value.to_string();
    }

    let retained_characters =
        maximum_characters - 3;

    let leading_characters =
        retained_characters / 2;

    let trailing_characters =
        retained_characters
            - leading_characters;

    let leading =
        value.chars()
            .take(
                leading_characters
            )
            .collect::<String>();

    let trailing =
        value.chars()
            .rev()
            .take(
                trailing_characters
            )
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>();

    format!(
        "{}...{}",
        leading,
        trailing,
    )
}


// ======================== END MAIN WINDOW ===================

// ============================================================
// POLICIES TAB
// ============================================================
// Copy/paste replacement boundary for this editor section.
//
// One egui::Grid owns BOTH headers and data.  Every grid cell allocates an
// explicitly left-to-right child UI so neither the header nor data text can
// be centered by add_sized().
//
// Row interaction:
//   single left-click  = select row
//   double left-click  = request Edit Policy
//   right-click        = context menu
//
// Destructive context-menu choices never execute directly.  They open a
// modal confirmation dialog containing the row-specific filename and target.

fn draw_policies_tab(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    dock_height_delta: f32,
    policy_rows: &[PolicyDisplayRow],
    sort_column: &mut PolicySortColumn,
    sort_ascending: &mut bool,
    selected_row: &mut Option<PolicyRowReference>,
    restore_selected_policy_scroll: &mut bool,
    bulk_selected_rows: &mut Vec<PolicyRowReference>,
    pending_navigation: &mut Option<PolicyNavigation>,
    pending_confirmation: &mut Option<PendingConfirmation>,
    pending_policy_add_to_playlist:
        &mut Option<PendingPolicyAddToPlaylist>,
    command_requested:
        &mut Option<(PolicyRowReference, PolicyRowCommand)>,
    qbe_state:
        &mut crate::qbe_layout::QbeLayoutState,
    quick_policy_target: &mut Option<PolicyTarget>,
    qbe_policy_ids:
        &mut Option<Vec<i64>>,
    qbe_returned_count:
        &mut usize,
    qbe_total_count:
        &mut usize,
    status_message:
        &mut String,
    manage_requested: &mut bool,
    pending_playlist_add_policy: &mut Option<PendingPlaylistAddPolicy>,
) {
    let add_to_playlist = ui.horizontal(|ui| {
        for (label, target) in [
            ("editor.quick_policy_filter.all", None),
            ("editor.quick_policy_filter.screensavers", Some(PolicyTarget::Screensaver)),
            ("editor.quick_policy_filter.wallpapers", Some(PolicyTarget::Wallpaper)),
            ("editor.quick_policy_filter.windowshaders", Some(PolicyTarget::Windowshader)),
        ] {
            let active = qbe_policy_ids.is_none() && *quick_policy_target == target;
            if ui.selectable_label(active, crate::manage_localization::runtime_text(label)).clicked() {
                *quick_policy_target = target;
                *qbe_policy_ids = None;
                *qbe_total_count = policy_rows.len();
                *qbe_returned_count = policy_rows.iter()
                    .filter(|row| target.is_none_or(|target| row.policy_target == target))
                    .count();
                *status_message = editor_runtime_text_with_values(
                    "editor.policy_query_returned_policies",
                    &[qbe_returned_count.to_string(), qbe_total_count.to_string()],
                );
            }
        }
        if ui.button(crate::manage_localization::runtime_text("editor.status.manage_policies")).clicked() {
            *manage_requested = true;
        }
        ui.button(crate::manage_localization::runtime_text("editor.add_to_playlist_2")).clicked()
    }).inner;

    fn header_text(
        label: &str,
        column: PolicySortColumn,
        sort_column: PolicySortColumn,
        sort_ascending: bool,
    ) -> String {
        if column == sort_column {
            format!(
                "{} {}",
                label,
                if sort_ascending {
                    "▲"
                } else {
                    "▼"
                },
            )
        } else {
            label.to_string()
        }
    }

    fn row_is_bulk_selected(
        selected_rows: &[PolicyRowReference],
        row: &PolicyRowReference,
    ) -> bool {
        selected_rows.iter()
            .any(
                |selected| {
                    selected.policy_id == row.policy_id
                }
            )
    }


    fn apply_sort_request(
        requested_column: PolicySortColumn,
        sort_column: &mut PolicySortColumn,
        sort_ascending: &mut bool,
    ) {
        if *sort_column == requested_column {
            *sort_ascending =
                !*sort_ascending;
        } else {
            *sort_column =
                requested_column;

            *sort_ascending =
                true;
        }
    }

    fn left_aligned_cell(
        ui: &mut egui::Ui,
        width: f32,
        height: f32,
        text: impl Into<egui::WidgetText>,
        sense: egui::Sense,
        selected: bool,
    ) -> egui::Response {
        ui.allocate_ui_with_layout(
            egui::vec2(
                width,
                height,
            ),
            egui::Layout::left_to_right(
                egui::Align::Center
            ),
            |ui| {
                let response =
                    ui.selectable_label(
                        selected,
                        text,
                    );

                if sense
                    == egui::Sense::hover()
                {
                    response
                        .interact(
                            egui::Sense::hover()
                        )
                } else {
                    response
                }
            },
        )
        .inner
    }

    let fps_poll_interval = std::time::Duration::from_secs(2);
    let fps_cache_id = ui.id().with("policy_fps_warnings");
    let now = std::time::Instant::now();
    type FpsCache = (std::time::Instant, std::sync::Arc<Vec<crate::fps_warnings::Warning>>);
    let cached = ui.ctx().data_mut(|data| data.get_temp::<FpsCache>(fps_cache_id));
    let fps_warnings = match cached {
        Some((loaded, warnings)) if now.duration_since(loaded) < fps_poll_interval => warnings,
        _ => {
            let warnings = std::sync::Arc::new(crate::fps_warnings::warnings());
            ui.ctx().data_mut(|data| data.insert_temp(fps_cache_id, (now, warnings.clone())));
            warnings
        }
    };
    ui.ctx().request_repaint_after(fps_poll_interval);

    let mut rows: Vec<_> = policy_rows.iter()
        .filter(|row| quick_policy_target.is_none_or(|target| row.policy_target == target))
        .filter(|row| qbe_policy_ids.as_ref().is_none_or(|ids| ids.contains(&row.policy_id)))
        .cloned()
        .collect();

    if add_to_playlist {
        // Only checked policies that are visible in the current results may transfer.
        let visible_ids: std::collections::HashSet<_> = rows.iter()
            .map(|row| row.policy_id)
            .collect();
        let selected_ids = bulk_selected_rows.iter()
            .map(|row| row.policy_id)
            .filter(|id| visible_ids.contains(id))
            .collect();
        *pending_playlist_add_policy = Some(PendingPlaylistAddPolicy {
            choose_destination: true,
            playlist_id: None,
            playlist_name: String::new(),
            description: String::new(),
            validation_message: String::new(),
            selected_ids,
            existing_ids: std::collections::HashSet::new(),
            filter: String::new(),
            available_only: false,
        });
    }

    rows.sort_by(
        |left, right| {
            let ordering =
                match *sort_column {
                    PolicySortColumn::Filename =>
                        left.policy_key
                            .to_ascii_lowercase()
                            .cmp(
                                &right.policy_key
                                    .to_ascii_lowercase()
                            ),

                    PolicySortColumn::Status => {
                        let status_rank =
                            |row: &PolicyDisplayRow| -> u8 {
                                if !row.shader_renderable() {
                                    0
                                } else if row.unassigned {
                                    1
                                } else {
                                    2
                                }
                            };

                        status_rank(left).cmp(
                            &status_rank(right)
                        )
                    },

                    PolicySortColumn::Texture =>
                        left.texture.cmp(
                            &right.texture
                        ),

                    PolicySortColumn::PolicyType => {
                        let left_name =
                            if left.unassigned {
                                "Unassigned"
                            } else {
                                policy_target_name(
                                    left.policy_target
                                )
                            };

                        let right_name =
                            if right.unassigned {
                                "Unassigned"
                            } else {
                                policy_target_name(
                                    right.policy_target
                                )
                            };

                        left_name.cmp(
                            right_name
                        )
                    },
                };

            let ordering =
                ordering.then_with(
                    || {
                        left.policy_id.cmp(
                            &right.policy_id
                        )
                    }
                );

            if *sort_ascending {
                ordering
            } else {
                ordering.reverse()
            }
        },
    );


    let mut keyboard_selected_row:
        Option<PolicyRowReference> =
        None;

    if bulk_selected_rows.len() <= 1 {
        if let Some(navigation) =
            pending_navigation.take()
        {
        if !rows.is_empty() {
            const PAGE_STEP: usize =
                10;

            let current_index =
                selected_row
                    .as_ref()
                    .and_then(
                        |selected| {
                            rows.iter()
                                .position(
                                    |row| {
                                        row.policy_id == selected.policy_id
                                    }
                                )
                        }
                    );

            let new_index =
                match navigation {
                    PolicyNavigation::First =>
                        0,

                    PolicyNavigation::Last =>
                        rows.len() - 1,

                    PolicyNavigation::Previous =>
                        current_index
                            .unwrap_or(0)
                            .saturating_sub(1),

                    PolicyNavigation::Next =>
                        current_index
                            .map(
                                |index| {
                                    (index + 1)
                                        .min(
                                            rows.len() - 1
                                        )
                                }
                            )
                            .unwrap_or(0),

                    PolicyNavigation::PagePrevious =>
                        current_index
                            .unwrap_or(0)
                            .saturating_sub(
                                PAGE_STEP
                            ),

                    PolicyNavigation::PageNext =>
                        current_index
                            .map(
                                |index| {
                                    (index + PAGE_STEP)
                                        .min(
                                            rows.len() - 1
                                        )
                                }
                            )
                            .unwrap_or(0),
                };

            let row =
                &rows[new_index];

            let row_reference =
                PolicyRowReference {
                    policy_id:
                        row.policy_id,

                    policy_key:
                        row.policy_key.clone(),

                    filename:
                        row.filename.clone(),

                    full_path:
                        row.full_path.clone(),

                    policy_target:
                        row.policy_target,

                    unassigned:
                        row.unassigned,
                };

            *selected_row =
                Some(
                    row_reference.clone()
                );

            keyboard_selected_row =
                Some(
                    row_reference
                );
            }
        }
    } else {
        pending_navigation.take();
    }

    let spacing =
        10.0 * metrics.scale;

    let checkbox_width =
        28.0 * metrics.scale;


    let usable_width =
        (
            ui.available_width()
                - 18.0 * metrics.scale
                - checkbox_width
                - spacing * 4.0
        )
        .max(
            320.0 * metrics.scale
        );

    let filename_width =
        usable_width * 0.48;

    let status_width =
        usable_width * 0.12;

    let texture_width =
        usable_width * 0.15;

    let policy_width =
        usable_width
            - filename_width
            - status_width
            - texture_width;

    // Curated color rows do not need the full standard interactive-control
    // height.  Use a compact row so more swatches fit in the popup without
    // crowding the Textures-tab action buttons below it.
    let row_height =
        (
            ui.spacing()
                .interact_size
                .y
            - 5.0 * metrics.scale
        )
        .max(
            18.0 * metrics.scale
        );

    // Preserve the default layout's space for the header, query controls,
    // and footer. Give the table the change in height from the divider.
    let policy_list_height =
        (270.0 * metrics.scale + dock_height_delta).max(3.0 * row_height);

    egui::ScrollArea::vertical()
        .auto_shrink(
            [
                false,
                false,
            ]
        )
        .max_height(policy_list_height)
        .show(
            ui,
            |ui| {
                egui::Grid::new(
                    "editor_policy_table_grid"
                )
                .num_columns(5)
                .spacing(
                    egui::vec2(
                        spacing,
                        3.0 * metrics.scale,
                    )
                )
                .min_col_width(0.0)
                .striped(true)
                .show(
                    ui,
                    |ui| {
                        let all_rows_checked =
                            !rows.is_empty()
                                && rows.iter()
                                    .all(
                                        |row| {
                                            row_is_bulk_selected(
                                                bulk_selected_rows,
                                                &PolicyRowReference {
                                                    policy_id:
                                                        row.policy_id,

                                                    policy_key:
                                                        row.policy_key.clone(),
                                                    filename:
                                                        row.filename.clone(),
                                                    full_path:
                                                        row.full_path.clone(),
                                                    policy_target:
                                                        row.policy_target,

                                                    unassigned:
                                                        row.unassigned,
                                                },
                                            )
                                        }
                                    );


                        let mut header_checked =
                            all_rows_checked;


                        let header_checkbox =
                            ui.allocate_ui_with_layout(
                                egui::vec2(
                                    checkbox_width,
                                    row_height,
                                ),
                                egui::Layout::left_to_right(
                                    egui::Align::Center
                                ),
                                |ui| {
                                    ui.checkbox(
                                        &mut header_checked,
                                        ""
                                    )
                                },
                            )
                            .inner
                            .on_hover_text(
                                if all_rows_checked {
                                    crate::manage_localization::runtime_text("editor.clear_all_policy_selections")
                                } else {
                                    "Select all policies".to_string()
                                }
                            );


                        if header_checkbox.changed() {
                            if header_checked {
                                bulk_selected_rows.clear();

                                bulk_selected_rows.extend(
                                    rows.iter()
                                        .map(
                                            |row| {
                                                PolicyRowReference {
                                                    policy_id:
                                                        row.policy_id,

                                                    policy_key:
                                                        row.policy_key.clone(),

                                                    filename:
                                                        row.filename.clone(),

                                                    full_path:
                                                        row.full_path.clone(),

                                                    policy_target:
                                                        row.policy_target,

                                                    unassigned:
                                                        row.unassigned,
                                                }
                                            }
                                        )
                                );
                            } else {
                                bulk_selected_rows.clear();
                            }
                        }


                        let filename_header =
                            left_aligned_cell(
                                ui,
                                filename_width,
                                row_height,
                                egui::RichText::new(
                                    header_text(
                                        &crate::manage_localization::runtime_text("editor.policy_name_2"),
                                        PolicySortColumn::Filename,
                                        *sort_column,
                                        *sort_ascending,
                                    )
                                )
                                .strong(),
                                egui::Sense::click(),
                                false,
                            );

                        let status_header =
                            left_aligned_cell(
                                ui,
                                status_width,
                                row_height,
                                egui::RichText::new(
                                    header_text(
                                        &crate::manage_localization::runtime_text("qbe.field.status"),
                                        PolicySortColumn::Status,
                                        *sort_column,
                                        *sort_ascending,
                                    )
                                )
                                .strong(),
                                egui::Sense::click(),
                                false,
                            );

                        let texture_header =
                            left_aligned_cell(
                                ui,
                                texture_width,
                                row_height,
                                egui::RichText::new(
                                    header_text(
                                        &crate::manage_localization::runtime_text("qbe.field.texture"),
                                        PolicySortColumn::Texture,
                                        *sort_column,
                                        *sort_ascending,
                                    )
                                )
                                .strong(),
                                egui::Sense::click(),
                                false,
                            );

                        let policy_header =
                            left_aligned_cell(
                                ui,
                                policy_width,
                                row_height,
                                egui::RichText::new(
                                    header_text(
                                        &crate::manage_localization::runtime_text("editor.policy_type"),
                                        PolicySortColumn::PolicyType,
                                        *sort_column,
                                        *sort_ascending,
                                    )
                                )
                                .strong(),
                                egui::Sense::click(),
                                false,
                            );

                        ui.end_row();

                        if bulk_selected_rows.len() <= 1
                            && filename_header.clicked()
                        {
                            apply_sort_request(
                                PolicySortColumn::Filename,
                                sort_column,
                                sort_ascending,
                            );
                        }

                        if bulk_selected_rows.len() <= 1
                            && status_header.clicked()
                        {
                            apply_sort_request(
                                PolicySortColumn::Status,
                                sort_column,
                                sort_ascending,
                            );
                        }

                        if bulk_selected_rows.len() <= 1
                            && texture_header.clicked()
                        {
                            apply_sort_request(
                                PolicySortColumn::Texture,
                                sort_column,
                                sort_ascending,
                            );
                        }

                        if bulk_selected_rows.len() <= 1
                            && policy_header.clicked()
                        {
                            apply_sort_request(
                                PolicySortColumn::PolicyType,
                                sort_column,
                                sort_ascending,
                            );
                        }

                        if rows.is_empty() {
                            ui.allocate_ui_with_layout(
                                egui::vec2(
                                    checkbox_width,
                                    row_height,
                                ),
                                egui::Layout::left_to_right(
                                    egui::Align::Center
                                ),
                                |_ui| {},
                            );

                            left_aligned_cell(
                                ui,
                                filename_width,
                                row_height,
                                egui::RichText::new(
                                    crate::manage_localization::runtime_text("editor.no_shader_policies_are_currently_defined")
                                )
                                .weak(),
                                egui::Sense::hover(),
                                false,
                            );

                            left_aligned_cell(
                                ui,
                                status_width,
                                row_height,
                                "",
                                egui::Sense::hover(),
                                false,
                            );

                            left_aligned_cell(
                                ui,
                                texture_width,
                                row_height,
                                "",
                                egui::Sense::hover(),
                                false,
                            );

                            left_aligned_cell(
                                ui,
                                policy_width,
                                row_height,
                                "",
                                egui::Sense::hover(),
                                false,
                            );

                            ui.end_row();
                            return;
                        }

                        for row in rows {
                            let row_reference =
                                PolicyRowReference {
                                    policy_id:
                                        row.policy_id,

                                    policy_key:
                                        row.policy_key.clone(),

                                    filename:
                                        row.filename.clone(),

                                    full_path:
                                        row.full_path.clone(),

                                    policy_target:
                                        row.policy_target,

                                    unassigned:
                                        row.unassigned,
                                };

                            let mut bulk_checked =
                                row_is_bulk_selected(
                                    bulk_selected_rows,
                                    &row_reference,
                                );


                            let checkbox_response =
                                ui.allocate_ui_with_layout(
                                    egui::vec2(
                                        checkbox_width,
                                        row_height,
                                    ),
                                    egui::Layout::left_to_right(
                                        egui::Align::Center
                                    ),
                                    |ui| {
                                        ui.checkbox(
                                            &mut bulk_checked,
                                            ""
                                        )
                                    },
                                )
                                .inner
                                .on_hover_text(
                                    crate::manage_localization::runtime_text("editor.include_this_policy_in_bulk_edit_mode")
                                );


                            if checkbox_response.changed() {
                                if bulk_checked {
                                    if !row_is_bulk_selected(
                                        bulk_selected_rows,
                                        &row_reference,
                                    ) {
                                        bulk_selected_rows.push(
                                            row_reference.clone()
                                        );
                                    }
                                } else {
                                    bulk_selected_rows.retain(
                                        |selected| {
                                            !(
                                                selected.policy_id == row_reference.policy_id
                                            )
                                        }
                                    );
                                }
                            }


                            let row_selected =
                                selected_row
                                    .as_ref()
                                    .is_some_and(
                                        |selected| {
                                            selected.policy_id == row_reference.policy_id
                                        }
                                    );

                            let filename_response =
                                left_aligned_cell(
                                    ui,
                                    filename_width,
                                    row_height,
                                    &row.policy_key,
                                    egui::Sense::click(),
                                    row_selected,
                                )
                                .on_hover_text(
                                    editor_runtime_text_with_values("editor.policy_name_shader_path_shader_added_policy_created_policy_modified", &[format!("{}", row.policy_key), format!("{}", row.filename), format!("{}", row.full_path), format!("{}", display_local_timestamp(&row.shader_added_local)), format!("{}", display_local_timestamp(&row.policy_created_local)), format!("{}", display_local_timestamp(&row.policy_modified_local))])
                                );

                            if *restore_selected_policy_scroll
                                && row_selected
                            {
                                filename_response.scroll_to_me(
                                    Some(
                                        egui::Align::Center
                                    )
                                );

                                *restore_selected_policy_scroll =
                                    false;
                            }


                            if keyboard_selected_row
                                .as_ref()
                                .is_some_and(
                                    |selected| {
                                        selected.policy_id == row_reference.policy_id
                                    }
                                )
                            {
                                filename_response.scroll_to_me(
                                    Some(
                                        egui::Align::Center
                                    )
                                );
                            }

                            let warning = fps_warnings.iter()
                                .filter(|warning| row.source_hash.as_deref().is_some_and(|hash| {
                                    warning.matches(row.shader_id, hash)
                                }))
                                .max_by_key(|warning| warning.observed_at);
                            let status = if !row.shader_renderable() {
                                "❌"
                            } else if row.unassigned {
                                "X"
                            } else {
                                "✅"
                            };
                            let mut tooltip = row.shader_status_tooltip();
                            let mut label = egui::text::LayoutJob::default();
                            label.append(status, 0.0, egui::TextFormat::simple(
                                egui::TextStyle::Body.resolve(ui.style()), ui.visuals().text_color(),
                            ));
                            if let Some(warning) = warning {
                                label.append(" ▲", 0.0, egui::TextFormat::simple(
                                    egui::TextStyle::Body.resolve(ui.style()),
                                    egui::Color32::from_rgb(210, 157, 0),
                                ));
                                let target_key = match warning.target() {
                                    "screensaver" => "target.screensaver",
                                    "wallpaper" => "target.wallpaper",
                                    _ => "target.windowshader",
                                };
                                tooltip.push_str("\n\n");
                                tooltip.push_str(&editor_runtime_text_with_values(
                                    "editor.shader_fps_warning",
                                    &[
                                        crate::manage_localization::runtime_text(target_key),
                                        warning.policy_name.clone(),
                                        warning.observed_fps.to_string(),
                                        warning.target_fps.to_string(),
                                        format!("{}×{}", warning.width, warning.height),
                                        crate::logger::format_local_unix_timestamp(warning.observed_at),
                                    ],
                                ));
                            }
                            let status_response = left_aligned_cell(
                                ui, status_width, row_height, label,
                                egui::Sense::click(), row_selected,
                            ).on_hover_text(tooltip);

                            let texture_response =
                                left_aligned_cell(
                                    ui,
                                    texture_width,
                                    row_height,
                                    if row.texture {
                                        crate::manage_localization::runtime_text("common.yes")
                                    } else {
                                        crate::manage_localization::runtime_text("common.no")
                                    },
                                    egui::Sense::click(),
                                    row_selected,
                                );

                            let policy_response =
                                left_aligned_cell(
                                    ui,
                                    policy_width,
                                    row_height,
                                    if row.unassigned {
                                        "Unassigned"
                                    } else {
                                        policy_target_name(
                                            row.policy_target
                                        )
                                    },
                                    egui::Sense::click(),
                                    row_selected,
                                );

                            ui.end_row();

                            let row_clicked =
                                filename_response.clicked()
                                    || status_response.clicked()
                                    || texture_response.clicked()
                                    || policy_response.clicked();

                            let row_double_clicked =
                                filename_response.double_clicked()
                                    || status_response.double_clicked()
                                    || texture_response.double_clicked()
                                    || policy_response.double_clicked();

                            if bulk_selected_rows.len() <= 1
                                && row_clicked
                            {
                                *selected_row =
                                    Some(
                                        row_reference.clone()
                                    );
                            }

                            if bulk_selected_rows.len() <= 1
                                && row_double_clicked
                            {
                                *selected_row =
                                    Some(
                                        row_reference.clone()
                                    );

                                if row.shader_renderable() {
                                    *command_requested =
                                        Some(
                                            (
                                                row_reference.clone(),
                                                PolicyRowCommand::Edit,
                                            )
                                        );
                                }
                            }

                            // Any cell may open the same row context menu in
                            // Single Edit mode.  Bulk Edit keeps only the
                            // selection checkboxes interactive.
                            let mut show_context_menu =
                                |response: &egui::Response,
                                 allow_clone: bool| {
                                    if bulk_selected_rows.len() > 1 {
                                        return;
                                    }

                                    response.context_menu(
                                        |ui| {
                                            if ui.add_enabled(
                                                row.shader_renderable(),
                                                egui::Button::new(
                                                    crate::manage_localization::runtime_text("editor.edit_policy")
                                                ),
                                            )
                                            .clicked()
                                            {
                                                *selected_row =
                                                    Some(
                                                        row_reference.clone()
                                                    );

                                                *command_requested =
                                                    Some(
                                                        (
                                                            row_reference.clone(),
                                                            PolicyRowCommand::Edit,
                                                        )
                                                    );

                                                ui.close();
                                            }

                                            if allow_clone {
                                                if ui.button(
                                                    crate::manage_localization::runtime_text("editor.clone_policy")
                                                )
                                                .clicked()
                                                {
                                                    *selected_row =
                                                        Some(
                                                            row_reference.clone()
                                                        );

                                                    *command_requested =
                                                        Some(
                                                            (
                                                                row_reference.clone(),
                                                                PolicyRowCommand::ClonePolicy,
                                                            )
                                                        );

                                                    ui.close();
                                                }

                                                if ui.button(
                                                    crate::manage_localization::runtime_text("editor.rename_policy")
                                                )
                                                .clicked()
                                                {
                                                    *selected_row =
                                                        Some(
                                                            row_reference.clone()
                                                        );

                                                    *command_requested =
                                                        Some(
                                                            (
                                                                row_reference.clone(),
                                                                PolicyRowCommand::RenamePolicy,
                                                            )
                                                        );

                                                    ui.close();
                                                }

                                                if ui.button(
                                                    crate::manage_localization::runtime_text("editor.add_to_playlist")
                                                )
                                                .clicked()
                                                {
                                                    *selected_row =
                                                        Some(
                                                            row_reference.clone()
                                                        );

                                                    *pending_policy_add_to_playlist =
                                                        Some(
                                                            PendingPolicyAddToPlaylist {
                                                                row:
                                                                    row_reference.clone(),
                                                                playlist_id:
                                                                    None,
                                                            }
                                                        );

                                                    ui.close();
                                                }
                                            }

                                            if ui.button(
                                                crate::manage_localization::runtime_text("editor.refresh_shader")
                                            )
                                            .clicked()
                                            {
                                                *selected_row =
                                                    Some(
                                                        row_reference.clone()
                                                    );

                                                *command_requested =
                                                    Some(
                                                        (
                                                            row_reference.clone(),
                                                            PolicyRowCommand::RefreshShader,
                                                        )
                                                    );

                                                ui.close();
                                            }

                                            ui.separator();

                                            // Managed shaders now live in one canonical
                                            // /shaders directory. Policy target changes
                                            // are policy operations, not filesystem moves.
                                            ui.separator();

                                            if ui.button(
                                                crate::manage_localization::runtime_text("editor.delete_policy_menu")
                                            )
                                            .clicked()
                                            {
                                                *selected_row =
                                                    Some(
                                                        row_reference.clone()
                                                    );

                                                *pending_confirmation =
                                                    Some(
                                                        PendingConfirmation {
                                                            row:
                                                                row_reference.clone(),

                                                            command:
                                                                PolicyRowCommand::DeletePolicy,
                                                        }
                                                    );

                                                ui.close();
                                            }

                                            if ui.button(
                                                crate::manage_localization::runtime_text("editor.delete_shader_menu")
                                            )
                                            .clicked()
                                            {
                                                *selected_row =
                                                    Some(
                                                        row_reference.clone()
                                                    );

                                                *pending_confirmation =
                                                    Some(
                                                        PendingConfirmation {
                                                            row:
                                                                row_reference.clone(),

                                                            command:
                                                                PolicyRowCommand::DeleteShader,
                                                        }
                                                    );

                                                ui.close();
                                            }
                                        },
                                    );
                                };

                            show_context_menu(
                                &filename_response,
                                true,
                            );
                            show_context_menu(
                                &status_response,
                                false,
                            );
                            show_context_menu(
                                &texture_response,
                                false,
                            );
                            show_context_menu(
                                &policy_response,
                                false,
                            );
                        }
                    },
                );
            },
        );

    // Keep the QBE strip close to the Policy List. The Policies tab already
    // has a fixed content height, so avoid consuming ui.available_height()
    // here; doing so can enlarge the enclosing Control Center window.
    ui.add_space(
        4.0 * metrics.scale
    );

    let qbe_action =
        crate::qbe_layout::draw_qbe_strip(
            ui,
            metrics.scale,
            qbe_state,
        );


    match qbe_action {
        crate::qbe_layout::QbeStripAction::None => {}

        crate::qbe_layout::QbeStripAction::Clear => {
            *quick_policy_target = None;
            *qbe_policy_ids =
                None;

            *qbe_returned_count =
                policy_rows.len();

            *qbe_total_count =
                policy_rows.len();

            *status_message =
                editor_runtime_text_with_values("editor.policy_query_cleared_displaying_all_policies", &[format!("{}", policy_rows.len())]);
        }

        crate::qbe_layout::QbeStripAction::Query => {
            match crate::query_database::execute_policy_qbe_state(
                qbe_state
            ) {
                Ok(result) => {
                    *quick_policy_target = None;
                    *qbe_policy_ids =
                        Some(
                            result
                                .rows
                                .iter()
                                .map(
                                    |row| {
                                        row.policy_id
                                    }
                                )
                                .collect()
                        );

                    *qbe_returned_count =
                        result.returned_count;

                    *qbe_total_count =
                        result.total_count;

                    *status_message =
                        editor_runtime_text_with_values("editor.policy_query_returned_policies", &[format!("{}", result.returned_count), format!("{}", result.total_count)]);
                }

                Err(error) => {
                    *status_message =
                        editor_runtime_text_with_values("editor.policy_query_failed", &[format!("{}", error)]);
                }
            }
        }
    }
}


fn draw_manage_assignments_modal(
    context: &egui::Context,
    pending: &mut Option<Vec<crate::assign_shader_policies::ManagedAssignmentRow>>,
    filter: &mut String,
    missing_only: &mut bool,
    confirmation_open: &mut bool,
    requested: &mut Option<Vec<crate::assign_shader_policies::ManagedAssignmentRow>>,
) {
    let Some(rows) = pending.as_mut() else { return; };
    let mut cancel = false;
    let mut review = false;
    let mut apply = false;
    const SHADER_WIDTH: f32 = 290.0;
    const TARGET_WIDTH: f32 = 132.0;
    egui::Window::new(crate::manage_localization::runtime_text("editor.policy_assignments.title"))
        .id(egui::Id::new("manage_shader_policies_modal"))
        .collapsible(false).resizable(true).default_width(900.0).min_width(850.0)
        .show(context, |ui| {
            ui.horizontal(|ui| {
                ui.label(crate::manage_localization::runtime_text("editor.policy_assignments.filter"));
                ui.text_edit_singleline(filter);
                ui.checkbox(missing_only, crate::manage_localization::runtime_text("editor.policy_assignments.missing_only"));
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height(390.0).show(ui, |ui| {
                egui::Grid::new("manage_assignments_grid")
                    .num_columns(5).spacing([12.0, 5.0]).striped(true).show(ui, |ui| {
                        ui.allocate_ui_with_layout(egui::vec2(SHADER_WIDTH, 22.0),
                            egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(crate::manage_localization::runtime_text("import.object_type.shader")).strong());
                            });
                        for (index, title) in [crate::manage_localization::runtime_text("target.screensaver"), crate::manage_localization::runtime_text("target.wallpaper"), crate::manage_localization::runtime_text("target.windowshader"), crate::manage_localization::runtime_text("target.unassigned")].into_iter().enumerate() {
                            let mut all_selected = rows.iter().all(|row| row.selected[index]);
                            ui.allocate_ui_with_layout(egui::vec2(TARGET_WIDTH, 22.0),
                                egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    if ui.checkbox(&mut all_selected, title).changed() {
                                        for row in rows.iter_mut() { row.set_target(index, all_selected); }
                                    }
                                });
                        }
                        ui.end_row();
                        let filter_lower = filter.to_lowercase();
                        for row in rows.iter_mut() {
                            if !filter_lower.is_empty() && !row.filename.to_lowercase().contains(&filter_lower) { continue; }
                            if *missing_only && !row.has_no_policies { continue; }
                            ui.allocate_ui_with_layout(egui::vec2(SHADER_WIDTH, 22.0),
                                egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    if row.has_no_policies {
                                        ui.label(egui::RichText::new(editor_runtime_text_with_values("editor.policy_assignments.new_filename", &[row.filename.clone()]))
                                            .strong().color(egui::Color32::from_rgb(255, 190, 75)))
                                            .on_hover_text(crate::manage_localization::runtime_text("editor.policy_assignments.new_tooltip"));
                                    } else if row.existing[3] {
                                        ui.label(egui::RichText::new(&row.filename)
                                            .strong().color(egui::Color32::from_rgb(128, 0, 128)))
                                            .on_hover_text(crate::manage_localization::runtime_text("editor.policy_assignments.unassigned_tooltip"));
                                    } else {
                                        ui.label(&row.filename).on_hover_text(&row.filename);
                                    }
                                });
                            for index in 0..4 {
                                ui.allocate_ui_with_layout(egui::vec2(TARGET_WIDTH, 22.0),
                                    egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        let mut checked = row.selected[index];
                                        if ui.checkbox(&mut checked, "").changed() {
                                            row.set_target(index, checked);
                                        }
                                    });
                            }
                            ui.end_row();
                        }
                    });
            });
            let counts = crate::assign_shader_policies::assignment_change_counts(rows);
            ui.separator();
            ui.label(editor_runtime_text_with_values("editor.policy_assignments.staged",
                &[counts.additions().to_string(), counts.deletions().to_string()]));
            ui.horizontal(|ui| {
                if ui.add_enabled(counts.has_changes(), egui::Button::new(crate::manage_localization::runtime_text("editor.policy_assignments.review"))).clicked() {
                    review = true;
                }
                if ui.button(crate::manage_localization::runtime_text("editor.policy_assignments.cancel_close")).clicked() { cancel = true; }
            });
        });
    if cancel { *confirmation_open = false; }
    if review && !cancel { *confirmation_open = true; }
    if *confirmation_open && !cancel {
        let mut back = false;
        let mut discard = false;
        egui::Window::new(crate::manage_localization::runtime_text("editor.policy_assignments.confirm_title"))
            .id(egui::Id::new("manage_shader_policies_confirmation"))
            .collapsible(false).resizable(false).default_width(530.0)
            .show(context, |ui| {
                let counts = crate::assign_shader_policies::assignment_change_counts(rows);
                ui.label(crate::manage_localization::runtime_text("editor.policy_assignments.review_counts"));
                ui.add_space(8.0);
                egui::Grid::new("policy_change_confirmation_counts")
                    .num_columns(3).spacing([24.0, 7.0]).striped(true).show(ui, |ui| {
                        ui.strong(crate::manage_localization::runtime_text("editor.policy_assignments.target")); ui.strong(crate::manage_localization::runtime_text("editor.policy_assignments.added")); ui.strong(crate::manage_localization::runtime_text("editor.policy_assignments.deleted")); ui.end_row();
                        for (i, name) in [crate::manage_localization::runtime_text("target.screensaver"), crate::manage_localization::runtime_text("target.wallpaper"), crate::manage_localization::runtime_text("target.windowshader"), crate::manage_localization::runtime_text("target.unassigned")].into_iter().enumerate() {
                            ui.label(name);
                            ui.label(counts.added[i].to_string());
                            ui.label(counts.deleted[i].to_string());
                            ui.end_row();
                        }
                        ui.strong(crate::manage_localization::runtime_text("editor.policy_assignments.total"));
                        ui.strong(counts.additions().to_string());
                        ui.strong(counts.deletions().to_string());
                        ui.end_row();
                    });
                ui.add_space(10.0);
                ui.label(crate::manage_localization::runtime_text("editor.policy_assignments.backup_required"));
                ui.label(crate::manage_localization::runtime_text("editor.policy_assignments.deletion_warning"));
                ui.label(crate::manage_localization::runtime_text("editor.policy_assignments.files_preserved"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(crate::manage_localization::runtime_text("editor.policy_assignments.back")).clicked() { back = true; }
                    if ui.add_enabled(counts.has_changes(), egui::Button::new(crate::manage_localization::runtime_text("editor.policy_assignments.apply"))).clicked() { apply = true; }
                    if ui.button(crate::manage_localization::runtime_text("editor.policy_assignments.cancel_close")).clicked() { discard = true; }
                });
            });
        if back { *confirmation_open = false; }
        if discard { *confirmation_open = false; cancel = true; }
    }
    // Defer clearing the option until the mutable row borrow is no longer used.
    if apply && !cancel { *requested = Some(rows.clone()); }
    if cancel || apply { *pending = None; *confirmation_open = false; }
}

fn draw_bulk_create_confirmation_modal(
    context: &egui::Context,
    pending_candidates: &mut Option<Vec<BulkCreateCandidate>>,
    external_target: &mut Option<PolicyTarget>,
    rejected_count: usize,
    bulk_create_requested: &mut Option<BulkCreateRequest>,
) {
    let Some(candidates) =
        pending_candidates.as_ref()
    else {
        return;
    };


    let total_count =
        candidates.len();

    let screensaver_count =
        candidates
            .iter()
            .filter(
                |candidate| {
                    candidate.forced_target
                        == Some(
                            PolicyTarget::Screensaver
                        )
                }
            )
            .count();

    let wallpaper_count =
        candidates
            .iter()
            .filter(
                |candidate| {
                    candidate.forced_target
                        == Some(
                            PolicyTarget::Wallpaper
                        )
                }
            )
            .count();

    let external_count =
        candidates
            .iter()
            .filter(
                |candidate| {
                    candidate.forced_target
                        .is_none()
                }
            )
            .count();

    let texture_count =
        candidates
            .iter()
            .filter(
                |candidate| {
                    candidate.texture_required
                }
            )
            .count();


    let mut keep_open =
        true;

    let mut create_clicked =
        false;

    let mut cancel_clicked =
        false;


    egui::Window::new(
        "Create Multiple Policies"
    )
    .id(
        egui::Id::new(
            "editor_bulk_create_confirmation"
        )
    )
    .order(
        egui::Order::Foreground
    )
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(
        &mut keep_open
    )
    .show(
        context,
        |ui| {
            ui.label(
                editor_runtime_text_with_values(
                    if total_count == 1 { "editor.bulk_create.usable_shader_selected_one" } else { "editor.bulk_create.usable_shaders_selected_many" },
                    &[format!("{}", total_count)],
                )
            );

            ui.label(
                editor_runtime_text_with_values(
                    if texture_count == 1 { "editor.bulk_create.texture_shader_detected_one" } else { "editor.bulk_create.texture_shaders_detected_many" },
                    &[format!("{}", texture_count)],
                )
            );

            ui.add_space(
                6.0
            );

            ui.label(
                editor_runtime_text_with_values("editor.managed_targets_screensaver_wallpaper", &[format!("{}", screensaver_count), format!("{}", wallpaper_count)])
            );

            ui.label(
                editor_runtime_text_with_values("editor.external_shaders_requiring_a_target", &[format!("{}", external_count)])
            );


            if rejected_count > 0 {
                ui.label(
                    editor_runtime_text_with_values(
                        if rejected_count == 1 { "editor.bulk_create.rejected_shader_one" } else { "editor.bulk_create.rejected_shaders_many" },
                        &[format!("{}", rejected_count)],
                    )
                );
            }


            if external_count > 0 {
                ui.add_space(
                    10.0
                );

                ui.label(
                    crate::manage_localization::runtime_text("editor.policy_target_for_all_external_shaders")
                );

                ui.horizontal(
                    |ui| {
                        ui.selectable_value(
                            external_target,
                            Some(
                                PolicyTarget::Screensaver
                            ),
                            crate::manage_localization::runtime_text("target.screensaver"),
                        );

                        ui.selectable_value(
                            external_target,
                            Some(
                                PolicyTarget::Wallpaper
                            ),
                            crate::manage_localization::runtime_text("target.wallpaper"),
                        );
                    },
                );
            }


            ui.add_space(
                12.0
            );


            let target_complete =
                external_count == 0
                    || external_target.is_some();


            ui.horizontal(
                |ui| {
                    if ui.add_enabled(
                        target_complete
                            && total_count > 0,
                        egui::Button::new(
                            "Create Policies"
                        ),
                    )
                    .clicked()
                    {
                        create_clicked =
                            true;
                    }


                    if ui.button(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .clicked()
                    {
                        cancel_clicked =
                            true;
                    }
                },
            );
        },
    );


    if create_clicked {
        *bulk_create_requested =
            Some(
                BulkCreateRequest {
                    candidates:
                        candidates.clone(),

                    external_target:
                        *external_target,

                    rejected_count,
                }
            );

        *pending_candidates =
            None;

        *external_target =
            None;

        return;
    }


    if cancel_clicked
        || !keep_open
    {
        *pending_candidates =
            None;

        *external_target =
            None;
    }
}


fn draw_bulk_save_confirmation_modal(
    context: &egui::Context,
    pending_bulk_save_confirmation: &mut bool,
    selected_rows: &mut Vec<PolicyRowReference>,
    policy_rows: &[PolicyDisplayRow],
    bulk_save_requested: &mut bool,
) {
    if !*pending_bulk_save_confirmation {
        return;
    }


    let selected_count =
        selected_rows.len();


    let row_is_accessible =
        |selected: &PolicyRowReference| {
            policy_rows
                .iter()
                .find(
                    |row| {
                        row.policy_id == selected.policy_id
                    }
                )
                .map(
                    |row| {
                        row.accessible
                    }
                )
                .unwrap_or(false)
        };


    let eligible_count =
        selected_rows
            .iter()
            .filter(
                |selected| {
                    row_is_accessible(
                        selected
                    )
                }
            )
            .count();


    let excluded_rows =
        selected_rows
            .iter()
            .filter(
                |selected| {
                    !row_is_accessible(
                        selected
                    )
                }
            )
            .cloned()
            .collect::<Vec<_>>();


    let excluded_count =
        excluded_rows.len();


    let texture_enabled_count =
        selected_rows
            .iter()
            .filter(
                |selected| {
                    row_is_accessible(
                        selected
                    )
                }
            )
            .filter(
                |selected| {
                    policy_rows
                        .iter()
                        .find(
                            |row| {
                                row.policy_id == selected.policy_id
                            }
                        )
                        .map(
                            |row| {
                                row.texture
                            }
                        )
                        .unwrap_or(false)
                }
            )
            .count();


    let mut keep_open =
        true;


    egui::Window::new(
        crate::manage_localization::runtime_text("editor.confirm_bulk_policy_changes")
    )
    .id(
        egui::Id::new(
            "editor_bulk_save_confirmation"
        )
    )
    .order(
        egui::Order::Foreground
    )
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(
        &mut keep_open
    )
    .show(
        context,
        |ui| {
            if excluded_count == 0 {
                ui.label(
                    editor_runtime_text_with_values("editor.changes_will_be_applied_to_policies_click_ok_to_continue", &[format!("{}", selected_count)])
                );
            } else {
                ui.label(
                    editor_runtime_text_with_values("editor.policies_were_selected_will_be_updated_and_will_be_skipped", &[format!("{}", selected_count), format!("{}", eligible_count), format!("{}", excluded_count)])
                );


                ui.add_space(
                    6.0
                );


                ui.label(
                    if excluded_count == 1 {
                        crate::manage_localization::runtime_text("editor.excluded_policy")
                    } else {
                        crate::manage_localization::runtime_text("editor.excluded_policies")
                    }
                );


                for selected in
                    &excluded_rows
                {
                    ui.label(
                        format!(
                            "  {} ({})",
                            selected.filename,
                            policy_target_name(
                                selected.policy_target
                            ),
                        )
                    );
                }
            }


            ui.add_space(
                6.0
            );


            if eligible_count > 0 {
                ui.label(
                    editor_runtime_text_with_values("editor.texture_and_palette_settings_will_apply_to_texture_enabled_shader", &[format!("{}", texture_enabled_count), format!("{}", if texture_enabled_count == 1 {
                            ""
                        } else {
                            "s"
                        })])
                );
            } else {
                ui.label(
                    crate::manage_localization::runtime_text("editor.no_selected_policies_are_eligible_for_bulk_edit_because_their")
                );
            }


            ui.add_space(
                12.0
            );


            ui.horizontal(
                |ui| {
                    if ui.add_enabled(
                        eligible_count > 0,
                        egui::Button::new(
                            "OK"
                        ),
                    )
                    .clicked()
                    {
                        selected_rows.retain(
                            |selected| {
                                row_is_accessible(
                                    selected
                                )
                            }
                        );

                        *bulk_save_requested =
                            true;

                        *pending_bulk_save_confirmation =
                            false;
                    }


                    if ui.button(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .clicked()
                    {
                        *pending_bulk_save_confirmation =
                            false;
                    }
                },
            );
        },
    );


    if !keep_open {
        *pending_bulk_save_confirmation =
            false;
    }
}


fn draw_exit_confirmation_modal(
    context: &egui::Context,
    pending_exit_confirmation: &mut bool,
    policy_dirty: bool,
    control_configuration_dirty: bool,
    policy_target_selected: bool,
    bulk_edit_mode: bool,
    save_requested: &mut bool,
    bulk_save_requested: &mut bool,
    control_configuration_save_requested: &mut bool,
    exit_after_save_requested: &mut bool,
    exit_discard_requested: &mut bool,
) {
    if !*pending_exit_confirmation {
        return;
    }


    let mut keep_open =
        true;


    egui::Window::new(
        crate::manage_localization::runtime_text("editor.unsaved_changes")
    )
    .id(
        egui::Id::new(
            "editor_exit_confirmation"
        )
    )
    .order(
        egui::Order::Foreground
    )
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(
        &mut keep_open
    )
    .show(
        context,
        |ui| {
            ui.label(
                crate::manage_localization::runtime_text("editor.the_screenshaver_control_center_has_unsaved_changes")
            );

            ui.add_space(
                6.0
            );

            ui.label(
                crate::manage_localization::runtime_text("editor.would_you_like_to_save_those_changes_before_exiting")
            );

            ui.add_space(
                12.0
            );


            let save_exit_enabled =
                bulk_edit_mode
                    || !policy_dirty
                    || policy_target_selected;


            ui.horizontal(
                |ui| {
                    let save_response =
                        ui.add_enabled(
                            save_exit_enabled,
                            egui::Button::new(
                                crate::manage_localization::runtime_text("editor.save_and_exit")
                            ),
                        );


                    if save_response.clicked() {
                        if policy_dirty {
                            if bulk_edit_mode {
                                *bulk_save_requested =
                                    true;
                            } else {
                                *save_requested =
                                    true;
                            }
                        }

                        if control_configuration_dirty {
                            *control_configuration_save_requested =
                                true;
                        }

                        *exit_after_save_requested =
                            true;

                        *pending_exit_confirmation =
                            false;
                    }


                    if ui.button(
                        crate::manage_localization::runtime_text("editor.exit_without_saving")
                    )
                    .clicked()
                    {
                        *exit_discard_requested =
                            true;

                        *pending_exit_confirmation =
                            false;
                    }


                    if ui.button(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .clicked()
                    {
                        *pending_exit_confirmation =
                            false;
                    }
                },
            );


            if !save_exit_enabled {
                ui.add_space(
                    6.0
                );

                ui.label(
                    egui::RichText::new(
                        crate::manage_localization::runtime_text("editor.select_policy_target_before_saving_modified_policy")
                    )
                    .weak(),
                );
            }
        },
    );


    if !keep_open {
        *pending_exit_confirmation =
            false;
    }
}


fn draw_policy_rename_modal(
    context: &egui::Context,
    pending_rename: &mut Option<PendingPolicyRename>,
    rename_requested:
        &mut Option<(PolicyRowReference, String)>,
) {
    let Some(rename) =
        pending_rename.as_mut()
    else {
        return;
    };

    let mut keep_open = true;
    let mut save_clicked = false;
    let mut cancel_clicked = false;

    egui::Window::new(
        crate::manage_localization::runtime_text("editor.rename_policy_2")
    )
    .id(
        egui::Id::new(
            "editor_rename_policy"
        )
    )
    .order(
        egui::Order::Foreground
    )
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(
        &mut keep_open
    )
    .show(
        context,
        |ui| {
            ui.label(
                crate::manage_localization::runtime_text("editor.change_the_user_facing_policy_name_the_shader_and_policy")
            );

            ui.add_space(8.0);

            ui.label(
                crate::manage_localization::runtime_text("editor.policy_name")
            );

            let response =
                ui.add(
                    egui::TextEdit::singleline(
                        &mut rename.policy_name
                    )
                    .desired_width(
                        320.0
                    )
                );

            if response.changed() {
                rename.validation_message.clear();
            }

            if !rename.validation_message.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    &rename.validation_message
                );
            }

            ui.add_space(12.0);

            ui.horizontal(
                |ui| {
                    if ui.button(
                        crate::manage_localization::runtime_text("common.save")
                    )
                    .clicked()
                    {
                        save_clicked = true;
                    }

                    if ui.button(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .clicked()
                    {
                        cancel_clicked = true;
                    }
                },
            );
        },
    );

    if save_clicked {
        let proposed =
            rename.policy_name.trim();

        let length =
            proposed.chars().count();

        if !(1..=128).contains(
            &length
        ) {
            rename.validation_message =
                editor_runtime_text_with_values("editor.policy_name_must_contain_between_1_and_128_characters_found", &[format!("{}", length)]);
        } else {
            *rename_requested =
                Some(
                    (
                        rename.row.clone(),
                        proposed.to_string(),
                    )
                );
        }
    } else if cancel_clicked
        || !keep_open
    {
        *pending_rename = None;
    }
}


fn draw_policy_clone_modal(
    context: &egui::Context,
    pending_clone: &mut Option<PendingPolicyClone>,
    clone_requested:
        &mut Option<(PolicyRowReference, String)>,
) {
    let Some(clone) =
        pending_clone.as_mut()
    else {
        return;
    };

    let mut keep_open =
        true;

    let mut save_clicked =
        false;

    let mut cancel_clicked =
        false;

    egui::Window::new(
        crate::manage_localization::runtime_text("editor.clone_policy_2")
    )
    .id(
        egui::Id::new(
            "editor_clone_policy"
        )
    )
    .order(
        egui::Order::Foreground
    )
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(
        &mut keep_open
    )
    .show(
        context,
        |ui| {
            ui.label(
                crate::manage_localization::runtime_text("editor.clone_policy_description")
            );

            ui.add_space(8.0);

            ui.label(
                crate::manage_localization::runtime_text("editor.policy_name")
            );

            let response =
                ui.add(
                    egui::TextEdit::singleline(
                        &mut clone.policy_name
                    )
                    .desired_width(
                        320.0
                    )
                );

            if response.changed() {
                clone.validation_message.clear();
            }

            if !clone.validation_message.is_empty() {
                ui.add_space(4.0);

                ui.label(
                    &clone.validation_message
                );
            }

            ui.add_space(12.0);

            ui.horizontal(
                |ui| {
                    if ui.button(
                        crate::manage_localization::runtime_text("common.save")
                    )
                    .clicked()
                    {
                        save_clicked = true;
                    }

                    if ui.button(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .clicked()
                    {
                        cancel_clicked = true;
                    }
                },
            );
        },
    );

    if save_clicked {
        let proposed =
            clone.policy_name.trim();

        let length =
            proposed.chars().count();

        if !(1..=128).contains(
            &length
        ) {
            clone.validation_message =
                editor_runtime_text_with_values("editor.policy_name_must_contain_between_1_and_128_characters_found", &[format!("{}", length)]);
        } else {
            *clone_requested =
                Some(
                    (
                        clone.row.clone(),
                        proposed.to_string(),
                    )
                );
        }
    } else if cancel_clicked
        || !keep_open
    {
        *pending_clone = None;
    }
}


fn draw_policy_confirmation_modal(
    context: &egui::Context,
    pending_confirmation: &mut Option<PendingConfirmation>,
    command_requested:
        &mut Option<(PolicyRowReference, PolicyRowCommand)>,
) {
    let Some(confirmation) =
        pending_confirmation.clone()
    else {
        return;
    };

    let target_name =
        policy_target_name(
            confirmation.row.policy_target
        );

    let title =
        match confirmation.command {
            PolicyRowCommand::MoveToScreensavers =>
                crate::manage_localization::runtime_text("editor.move_shader"),

            PolicyRowCommand::MoveToWallpapers =>
                crate::manage_localization::runtime_text("editor.move_shader"),

            PolicyRowCommand::DeletePolicy =>
                "Delete Policy?".to_string(),

            PolicyRowCommand::DeleteShader =>
                "Delete Shader?".to_string(),

            _ =>
                return,
        };

    let mut keep_open =
        true;

    egui::Window::new(
        title
    )
    .id(
        egui::Id::new(
            "editor_destructive_confirmation"
        )
    )
    .order(
        egui::Order::Foreground
    )
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(
        &mut keep_open
    )
    .show(
        context,
        |ui| {
            match confirmation.command {
                PolicyRowCommand::MoveToScreensavers
                | PolicyRowCommand::MoveToWallpapers => {
                    let destination =
                        match confirmation.command {
                            PolicyRowCommand::MoveToScreensavers =>
                                "/screensavers",

                            PolicyRowCommand::MoveToWallpapers =>
                                "/wallpapers",

                            _ =>
                                unreachable!(),
                        };

                    ui.label(
                        editor_runtime_text_with_values("editor.move_this_shader_to", &[format!("{}", destination)])
                    );

                    ui.add_space(6.0);

                    ui.strong(
                        &confirmation.row.filename
                    );

                    ui.add_space(8.0);

                    let destination_target =
                        match confirmation.command {
                            PolicyRowCommand::MoveToScreensavers =>
                                PolicyTarget::Screensaver,

                            PolicyRowCommand::MoveToWallpapers =>
                                PolicyTarget::Wallpaper,

                            _ =>
                                unreachable!(),
                        };


                    if confirmation.row.policy_target
                        != destination_target
                    {
                        ui.label(
                            editor_runtime_text_with_values("editor.the_existing_policy_will_be_changed_to_a_policy_all", &[format!("{}", policy_target_name(
                                    confirmation.row.policy_target
                                )), format!("{}", policy_target_name(
                                    destination_target
                                ))])
                        );
                    } else {
                        ui.label(
                            editor_runtime_text_with_values("editor.the_existing_policy_will_be_retained_and_its_path_will", &[format!("{}", policy_target_name(
                                    confirmation.row.policy_target
                                ))])
                        );
                    }
                }

                PolicyRowCommand::DeletePolicy => {
                    ui.label(
                        format!(
                            "{}",
                            editor_runtime_text_with_values("editor.delete_this_policy", &[target_name.to_string()]),
                        )
                    );

                    ui.add_space(6.0);

                    ui.strong(
                        &confirmation.row.policy_key
                    );

                    ui.add_space(8.0);

                    ui.label(
                        crate::manage_localization::runtime_text("editor.the_shader_file_will_not_be_deleted")
                    );
                }

                PolicyRowCommand::DeleteShader => {
                    ui.label(
                        editor_runtime_text_with_values("editor.permanently_delete_this_shader", &[format!("{}", target_name)])
                    );

                    ui.add_space(6.0);

                    ui.strong(
                        &confirmation.row.filename
                    );

                    ui.add_space(8.0);

                    ui.label(
                        editor_runtime_text_with_values("editor.the_associated_policy_will_also_be_deleted", &[format!("{}", target_name)])
                    );

                    ui.label(
                        match confirmation.row.policy_target {
                            PolicyTarget::Screensaver =>
                                crate::manage_localization::runtime_text("editor.any_wallpaper_shader_or_wallpaper_policy_with_the_same_filename"),

                            PolicyTarget::Wallpaper =>
                                crate::manage_localization::runtime_text("editor.any_screensaver_shader_or_screensaver_policy_with_the_same_filename"),

                            PolicyTarget::Windowshader =>
                                crate::manage_localization::runtime_text("editor.the_shader_file_will_not_be_changed"),

                            PolicyTarget::Unassigned =>
                                crate::manage_localization::runtime_text("editor.the_shader_file_will_not_be_changed"),
                        }
                    );
                }

                _ => {}
            }

            ui.add_space(14.0);

            ui.horizontal(
                |ui| {
                    if ui.button(
                        crate::manage_localization::runtime_text("common.yes")
                    )
                    .clicked()
                    {
                        *command_requested =
                            Some(
                                (
                                    confirmation.row.clone(),
                                    confirmation.command,
                                )
                            );

                        *pending_confirmation =
                            None;
                    }

                    if ui.button(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .clicked()
                    {
                        *pending_confirmation =
                            None;
                    }
                },
            );
        },
    );

    if !keep_open {
        *pending_confirmation =
            None;
    }
}


fn policy_target_name(
    target: PolicyTarget,
) -> &'static str {
    match target {
        PolicyTarget::Screensaver =>
            "Screensaver",

        PolicyTarget::Wallpaper =>
            "Wallpaper",

        PolicyTarget::Windowshader =>
            "Windowshader",

        PolicyTarget::Unassigned =>
            "Unassigned",
    }
}


// ======================== END POLICIES TAB ==================

// ============================================================
// PLAYLISTS TAB
// ============================================================
// The first Playlist UI increment intentionally exposes only the master list.
// Membership editing and persistent member ordering will be added after this
// inventory/selection surface has been validated in the Control Center.

fn update_playlist_sort_selection(
    column: PlaylistSortColumn,
    shift: bool,
    primary: &mut Option<PlaylistSortColumn>,
    primary_ascending: &mut bool,
    secondary: &mut Option<PlaylistSortColumn>,
    secondary_ascending: &mut bool,
) {
    if shift {
        if *primary == Some(column) {
            *primary_ascending = !*primary_ascending;
            return;
        }

        if *secondary == Some(column) {
            *secondary_ascending = !*secondary_ascending;
            return;
        }

        if primary.is_none() {
            *primary = Some(column);
            *primary_ascending = true;
            *secondary = None;
            *secondary_ascending = true;
        } else {
            *secondary = Some(column);
            *secondary_ascending = true;
        }

        return;
    }

    if *primary == Some(column) {
        *primary_ascending = !*primary_ascending;
    } else {
        *primary = Some(column);
        *primary_ascending = true;
    }

    *secondary = None;
    *secondary_ascending = true;
}


fn compare_playlist_members(
    left: &crate::manage_playlists::PlaylistMember,
    right: &crate::manage_playlists::PlaylistMember,
    column: PlaylistSortColumn,
) -> std::cmp::Ordering {
    match column {
        PlaylistSortColumn::PolicyName => left
            .policy_name
            .to_lowercase()
            .cmp(&right.policy_name.to_lowercase())
            .then_with(|| left.policy_name.cmp(&right.policy_name)),

        PlaylistSortColumn::PolicyTarget => left
            .policy_target
            .to_lowercase()
            .cmp(&right.policy_target.to_lowercase())
            .then_with(|| left.policy_target.cmp(&right.policy_target)),
    }
}


fn sorted_playlist_policy_ids(
    members: &[crate::manage_playlists::PlaylistMember],
    primary: Option<PlaylistSortColumn>,
    primary_ascending: bool,
    secondary: Option<PlaylistSortColumn>,
    secondary_ascending: bool,
) -> Vec<i64> {
    let mut sorted = members.to_vec();

    sorted.sort_by(|left, right| {
        let mut ordering = primary
            .map(|column| compare_playlist_members(left, right, column))
            .unwrap_or(std::cmp::Ordering::Equal);

        if !primary_ascending {
            ordering = ordering.reverse();
        }

        if ordering == std::cmp::Ordering::Equal {
            if let Some(column) = secondary {
                ordering = compare_playlist_members(left, right, column);
                if !secondary_ascending {
                    ordering = ordering.reverse();
                }
            }
        }

        ordering
            .then_with(|| left.position.cmp(&right.position))
            .then_with(|| left.policy_id.cmp(&right.policy_id))
    });

    sorted
        .into_iter()
        .map(|member| member.policy_id)
        .collect()
}


fn draw_playlists_tab(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    dock_height_delta: f32,
    policy_rows: &[PolicyDisplayRow],
    selected_policy_row: &mut Option<PolicyRowReference>,
    selected_playlist_id: &mut Option<i64>,
    selected_playlist_policy_id: &mut Option<i64>,
    playlist_sort_primary: &mut Option<PlaylistSortColumn>,
    playlist_sort_primary_ascending: &mut bool,
    playlist_sort_secondary: &mut Option<PlaylistSortColumn>,
    playlist_sort_secondary_ascending: &mut bool,
    pending_playlist_create: &mut Option<PendingPlaylistCreate>,
    pending_playlist_edit: &mut Option<PendingPlaylistEdit>,
    pending_playlist_delete: &mut Option<PendingPlaylistDelete>,
    pending_playlist_add_policy: &mut Option<PendingPlaylistAddPolicy>,
    command_requested: &mut Option<(PolicyRowReference, PolicyRowCommand)>,
    status_message: &mut String,
) {
    let playlists = match crate::manage_playlists::list_playlists() {
        Ok(playlists) => playlists,
        Err(error) => {
            *status_message = editor_runtime_text_with_values("editor.unable_to_load_playlists", &[format!("{}", error)]);
            ui.label(crate::manage_localization::runtime_text("editor.unable_to_load_the_playlist_inventory"));
            return;
        }
    };

    if let Some(selected_id) = *selected_playlist_id {
        if !playlists
            .iter()
            .any(|playlist| playlist.playlist_id == selected_id)
        {
            *selected_playlist_id = None;
            *selected_playlist_policy_id = None;
        }
    }

    let selected_playlist = selected_playlist_id.and_then(|selected_id| {
        playlists
            .iter()
            .find(|playlist| playlist.playlist_id == selected_id)
    });

    let members = if let Some(selected_id) = *selected_playlist_id {
        match crate::manage_playlists::playlist_members(selected_id) {
            Ok(members) => members,
            Err(error) => {
                *status_message =
                    editor_runtime_text_with_values("editor.unable_to_load_playlist_policies", &[format!("{}", error)]);
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };

    if let Some(policy_id) = *selected_playlist_policy_id {
        if !members
            .iter()
            .any(|member| member.policy_id == policy_id)
        {
            *selected_playlist_policy_id = None;
        }
    }

    let available_width = ui.available_width();
    let available_height =
        (EDIT_TABBED_CONTENT_HEIGHT * metrics.scale + dock_height_delta).max(160.0 * metrics.scale);
    let separator_allowance = 18.0 * metrics.scale;
    let master_width = (available_width * 0.30)
        .clamp(150.0 * metrics.scale, 220.0 * metrics.scale);
    let detail_width =
        (available_width - master_width - separator_allowance)
            .max(260.0 * metrics.scale);

    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(master_width, available_height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.label(
                    egui::RichText::new(crate::manage_localization::runtime_text("editor.playlist_name"))
                        .strong(),
                );
                ui.add_space(metrics.row_gap);

                if playlists.is_empty() {
                    ui.label(crate::manage_localization::runtime_text("editor.no_playlists_have_been_created"));
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(ui.available_height())
                        .id_source("playlist_master_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for playlist in &playlists {
                                let selected =
                                    *selected_playlist_id
                                        == Some(playlist.playlist_id);

                                let response = ui
                                    .allocate_ui_with_layout(
                                        egui::vec2(
                                            ui.available_width(),
                                            0.0,
                                        ),
                                        egui::Layout::left_to_right(
                                            egui::Align::Center,
                                        ),
                                        |ui| {
                                            ui.add(
                                                egui::SelectableLabel::new(
                                                    selected,
                                                    &playlist.playlist_name,
                                                ),
                                            )
                                        },
                                    )
                                    .inner
                                    .on_hover_text(editor_runtime_text_with_values("editor.playlist_created_playlist_modified", &[format!("{}", display_local_timestamp(&playlist.playlist_created_local)), format!("{}", display_local_timestamp(&playlist.playlist_modified_local))]));

                                if response.clicked() {
                                    if *selected_playlist_id
                                        != Some(playlist.playlist_id)
                                    {
                                        *selected_playlist_policy_id = None;
                                        *playlist_sort_primary = None;
                                        *playlist_sort_secondary = None;
                                    }

                                    *selected_playlist_id =
                                        Some(playlist.playlist_id);
                                    *status_message = editor_runtime_text_with_values("editor.selected_playlist", &[format!("{}", playlist.playlist_name)]);
                                }

                                if response.double_clicked() {
                                    *selected_playlist_id =
                                        Some(playlist.playlist_id);
                                    *selected_playlist_policy_id = None;
                                    *pending_playlist_edit =
                                        Some(PendingPlaylistEdit {
                                            playlist_id:
                                                playlist.playlist_id,
                                            playlist_name:
                                                playlist.playlist_name.clone(),
                                            description:
                                                playlist
                                                    .description
                                                    .clone()
                                                    .unwrap_or_default(),
                                            validation_message:
                                                String::new(),
                                        });
                                }
                            }
                        });
                }
            },
        );

        ui.separator();

        ui.allocate_ui_with_layout(
            egui::vec2(detail_width, available_height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                // Playlist-record controls stay fixed at the top of the Detail pane.
                ui.horizontal(|ui| {
                    if ui.button(crate::manage_localization::runtime_text("editor.new_playlist")).clicked() {
                        *pending_playlist_add_policy = Some(PendingPlaylistAddPolicy {
                            choose_destination: false,
                            playlist_id: None,
                            playlist_name: String::new(),
                            description: String::new(),
                            validation_message: String::new(),
                            selected_ids: std::collections::HashSet::new(),
                            existing_ids: std::collections::HashSet::new(),
                            filter: String::new(),
                            available_only: false,
                        });
                    }

                    if ui
                        .add_enabled(
                            selected_playlist.is_some(),
                            egui::Button::new(crate::manage_localization::runtime_text("editor.edit_playlist_info")),
                        )
                        .clicked()
                    {
                        if let Some(playlist) = selected_playlist {
                            *pending_playlist_edit =
                                Some(PendingPlaylistEdit {
                                    playlist_id: playlist.playlist_id,
                                    playlist_name:
                                        playlist.playlist_name.clone(),
                                    description:
                                        playlist
                                            .description
                                            .clone()
                                            .unwrap_or_default(),
                                    validation_message: String::new(),
                                });
                        }
                    }

                    if ui
                        .add_enabled(
                            selected_playlist.is_some(),
                            egui::Button::new(crate::manage_localization::runtime_text("editor.delete_playlist")),
                        )
                        .clicked()
                    {
                        if let Some(playlist) = selected_playlist {
                            *pending_playlist_delete =
                                Some(PendingPlaylistDelete {
                                    playlist_id: playlist.playlist_id,
                                    playlist_name:
                                        playlist.playlist_name.clone(),
                                });
                        }
                    }
                });

                ui.add_space(8.0 * metrics.scale);

                // Description is a single context-sensitive field for the selected playlist.
                ui.label(
                    egui::RichText::new(crate::manage_localization::runtime_text("editor.description"))
                        .strong(),
                );

                let description = selected_playlist
                    .and_then(|playlist| playlist.description.as_deref())
                    .unwrap_or("");

                ui.add(
                    egui::Label::new(description)
                        .wrap(),
                );

                ui.add_space(8.0 * metrics.scale);

                ui.separator();

                ui.add_space(8.0 * metrics.scale);

                let selected_id = *selected_playlist_id;
                let selected_name = selected_playlist
                    .map(|playlist| playlist.playlist_name.clone())
                    .unwrap_or_else(|| crate::manage_localization::runtime_text("editor.selected_playlist_2"));

                let selected_member =
                    selected_playlist_policy_id.and_then(|policy_id| {
                        members
                            .iter()
                            .find(|member| member.policy_id == policy_id)
                    });

                let can_move_up = selected_member
                    .map(|member| member.position > 1)
                    .unwrap_or(false);
                let can_move_down = selected_member
                    .map(|member| {
                        (member.position as usize) < members.len()
                    })
                    .unwrap_or(false);

                // Reserve room for the stationary membership-control row at the bottom.
                let bottom_controls_height =
                    34.0 * metrics.scale;
                let list_height =
                    (ui.available_height() - bottom_controls_height)
                        .max(40.0 * metrics.scale);

                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), list_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        if selected_id.is_none() {
                            ui.label(
                                crate::manage_localization::runtime_text("editor.select_playlist_to_view_policies"),
                            );
                            return;
                        }

                        if members.is_empty() {
                            ui.label(
                                crate::manage_localization::runtime_text("editor.this_playlist_contains_no_policies"),
                            );
                            return;
                        }

                        let target_width = 110.0 * metrics.scale;
                        let policy_name_width =
                            (ui.available_width()
                                - target_width
                                - 8.0 * metrics.scale)
                                .max(150.0 * metrics.scale);

                        egui::ScrollArea::vertical()
                            .max_height(list_height)
                            .id_source("playlist_detail_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui::Grid::new("playlist_detail_grid")
                                    .num_columns(2)
                                    .striped(true)
                                    .spacing(egui::vec2(
                                        8.0 * metrics.scale,
                                        4.0 * metrics.scale,
                                    ))
                                    .show(ui, |ui| {
                                        for (width, heading, column) in [
                                            (
                                                policy_name_width,
                                                crate::manage_localization::runtime_text("editor.policy_name_2"),
                                                PlaylistSortColumn::PolicyName,
                                            ),
                                            (
                                                target_width,
                                                crate::manage_localization::runtime_text("editor.policy_target_2"),
                                                PlaylistSortColumn::PolicyTarget,
                                            ),
                                        ] {
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(width, 0.0),
                                                egui::Layout::left_to_right(
                                                    egui::Align::Center,
                                                ),
                                                |ui| {
                                                    let mut label = heading.to_string();

                                                    if *playlist_sort_primary == Some(column) {
                                                        label.push_str(
                                                            if *playlist_sort_primary_ascending {
                                                                " ▲"
                                                            } else {
                                                                " ▼"
                                                            },
                                                        );
                                                    } else if *playlist_sort_secondary == Some(column) {
                                                        label.push_str(
                                                            if *playlist_sort_secondary_ascending {
                                                                " △"
                                                            } else {
                                                                " ▽"
                                                            },
                                                        );
                                                    }

                                                    let response = ui.add(
                                                        egui::Button::new(
                                                            egui::RichText::new(label).strong(),
                                                        )
                                                        .frame(false),
                                                    );

                                                    if response.clicked() {
                                                        let shift = ui.input(|input| {
                                                            input.modifiers.shift
                                                        });

                                                        update_playlist_sort_selection(
                                                            column,
                                                            shift,
                                                            playlist_sort_primary,
                                                            playlist_sort_primary_ascending,
                                                            playlist_sort_secondary,
                                                            playlist_sort_secondary_ascending,
                                                        );

                                                        let ordered_policy_ids =
                                                            sorted_playlist_policy_ids(
                                                                &members,
                                                                *playlist_sort_primary,
                                                                *playlist_sort_primary_ascending,
                                                                *playlist_sort_secondary,
                                                                *playlist_sort_secondary_ascending,
                                                            );

                                                        if let Some(playlist_id) = selected_id {
                                                            match crate::manage_playlists::replace_member_order(
                                                                playlist_id,
                                                                &ordered_policy_ids,
                                                            ) {
                                                                Ok(()) => {
                                                                    *status_message = if shift {
                                                                        editor_runtime_text_with_values("editor.sorted_playlist_by_compound_criteria", &[format!("{}", selected_name)])
                                                                    } else {
                                                                        editor_runtime_text_with_values("editor.sorted_playlist_by", &[format!("{}", selected_name), format!("{}", heading)])
                                                                    };
                                                                }
                                                                Err(error) => {
                                                                    *status_message = editor_runtime_text_with_values("editor.unable_to_sort_playlist", &[format!("{}", error)]);
                                                                }
                                                            }
                                                        }
                                                    }

                                                    response.on_hover_text(
                                                        crate::manage_localization::runtime_text("editor.click_to_sort_and_persist_playlist_order_shift_click_adds"),
                                                    );
                                                },
                                            );
                                        }
                                        ui.end_row();

                                        for member in &members {
                                            let selected =
                                                *selected_playlist_policy_id
                                                    == Some(member.policy_id);
                                            let shader_path = policy_rows
                                                .iter()
                                                .find(|row| {
                                                    row.policy_id
                                                        == member.policy_id
                                                })
                                                .map(|row| {
                                                    row.full_path.as_str()
                                                })
                                                .unwrap_or(
                                                    member
                                                        .shader_filename
                                                        .as_str(),
                                                );

                                            let response = ui
                                                .allocate_ui_with_layout(
                                                    egui::vec2(
                                                        policy_name_width,
                                                        0.0,
                                                    ),
                                                    egui::Layout::left_to_right(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        ui.add(
                                                            egui::SelectableLabel::new(
                                                                selected,
                                                                &member.policy_name,
                                                            ),
                                                        )
                                                    },
                                                )
                                                .inner
                                                .on_hover_text(
                                                    if let Some(row) = policy_rows
                                                        .iter()
                                                        .find(|row| row.policy_id == member.policy_id)
                                                    {
                                                        editor_runtime_text_with_values("editor.policy_name_shader_path_shader_added_policy_created_policy_modified", &[format!("{}", member.policy_name), format!("{}", member.shader_filename), format!("{}", shader_path), format!("{}", display_local_timestamp(&row.shader_added_local)), format!("{}", display_local_timestamp(&row.policy_created_local)), format!("{}", display_local_timestamp(&row.policy_modified_local))])
                                                    } else {
                                                        editor_runtime_text_with_values("editor.policy_name_shader_path", &[format!("{}", member.policy_name), format!("{}", member.shader_filename), format!("{}", shader_path)])
                                                    }
                                                );

                                            if response.clicked() {
                                                *selected_playlist_policy_id =
                                                    Some(member.policy_id);

                                                *status_message = editor_runtime_text_with_values("editor.selected_policy_in_playlist", &[format!("{}", member.policy_name), format!("{}", selected_name)]);
                                            }

                                            let row = policy_rows
                                                .iter()
                                                .find(|row| {
                                                    row.policy_id
                                                        == member.policy_id
                                                });

                                            let row_reference = row.map(|row| {
                                                PolicyRowReference {
                                                    policy_id: row.policy_id,
                                                    policy_key: row.policy_key.clone(),
                                                    filename: row.filename.clone(),
                                                    full_path: row.full_path.clone(),
                                                    policy_target: row.policy_target,
                                                    unassigned: row.unassigned,
                                                }
                                            });

                                            if response.double_clicked() {
                                                if let (Some(row), Some(row_reference)) =
                                                    (row, row_reference.as_ref())
                                                {
                                                    *selected_playlist_policy_id =
                                                        Some(member.policy_id);
                                                    *selected_policy_row =
                                                        Some(row_reference.clone());

                                                    if row.shader_renderable() {
                                                        *command_requested = Some((
                                                            row_reference.clone(),
                                                            PolicyRowCommand::Edit,
                                                        ));
                                                    }
                                                }
                                            }

                                            response.context_menu(|ui| {
                                                let edit_enabled = row
                                                    .map(|row| row.shader_renderable())
                                                    .unwrap_or(false);

                                                if ui
                                                    .add_enabled(
                                                        edit_enabled,
                                                        egui::Button::new(
                                                            crate::manage_localization::runtime_text("editor.edit_policy")
                                                        ),
                                                    )
                                                    .clicked()
                                                {
                                                    if let Some(row_reference) =
                                                        row_reference.as_ref()
                                                    {
                                                        *selected_playlist_policy_id =
                                                            Some(member.policy_id);
                                                        *selected_policy_row =
                                                            Some(row_reference.clone());
                                                        *command_requested = Some((
                                                            row_reference.clone(),
                                                            PolicyRowCommand::Edit,
                                                        ));
                                                    }

                                                    ui.close();
                                                }

                                                if ui
                                                    .button(
                                                        crate::manage_localization::runtime_text("editor.remove_policy")
                                                    )
                                                    .clicked()
                                                {
                                                    if let Some(playlist_id) =
                                                        *selected_playlist_id
                                                    {
                                                        match crate::manage_playlists::remove_policy(
                                                            playlist_id,
                                                            member.policy_id,
                                                        ) {
                                                            Ok(true) => {
                                                                *status_message =
                                                                    editor_runtime_text_with_values("editor.removed_policy_from_playlist", &[format!("{}", member.policy_name)]);

                                                                if *selected_playlist_policy_id
                                                                    == Some(member.policy_id)
                                                                {
                                                                    *selected_playlist_policy_id =
                                                                        None;
                                                                }
                                                            }

                                                            Ok(false) => {
                                                                *status_message =
                                                                    crate::manage_localization::runtime_text("editor.policy_is_no_longer_a_member_of_this_playlist")
                                                                        .to_string();
                                                            }

                                                            Err(error) => {
                                                                *status_message =
                                                                    editor_runtime_text_with_values("editor.unable_to_remove_policy_from_playlist", &[format!("{}", error)]);
                                                            }
                                                        }
                                                    }

                                                    ui.close();
                                                }
                                            });

                                            ui.allocate_ui_with_layout(
                                                egui::vec2(
                                                    target_width,
                                                    0.0,
                                                ),
                                                egui::Layout::left_to_right(
                                                    egui::Align::Center,
                                                ),
                                                |ui| {
                                                    ui.label(
                                                        &member.policy_target,
                                                    );
                                                },
                                            );
                                            ui.end_row();
                                        }
                                    });
                            });
                    },
                );

                // Membership controls stay fixed at the bottom of the Detail pane.
                ui.horizontal(|ui| {
                    let can_add = selected_id.is_some();
                    if ui
                        .add_enabled(
                            can_add,
                            egui::Button::new(crate::manage_localization::runtime_text("editor.add_policy")),
                        )
                        .clicked()
                    {
                        if let Some(playlist_id) = selected_id {
                            *playlist_sort_primary = None;
                            *playlist_sort_secondary = None;

                            let existing_ids: std::collections::HashSet<i64> =
                                members.iter().map(|member| member.policy_id).collect();
                            *pending_playlist_add_policy =
                                Some(PendingPlaylistAddPolicy {
                                    choose_destination: false,
                                    playlist_id: Some(playlist_id),
                                    playlist_name: selected_playlist.map(|p| p.playlist_name.clone()).unwrap_or_default(),
                                    description: String::new(),
                                    validation_message: String::new(),
                                    selected_ids: existing_ids.clone(),
                                    existing_ids,
                                    filter: String::new(),
                                    available_only: false,
                                });
                        }
                    }

                    if ui
                        .add_enabled(
                            selected_member.is_some(),
                            egui::Button::new(crate::manage_localization::runtime_text("editor.remove_policy")),
                        )
                        .clicked()
                    {
                        if let (Some(playlist_id), Some(member)) =
                            (selected_id, selected_member)
                        {
                            match crate::manage_playlists::remove_policy(
                                playlist_id,
                                member.policy_id,
                            ) {
                                Ok(true) => {
                                    *status_message = editor_runtime_text_with_values("editor.removed_policy_from_playlist_2", &[format!("{}", member.policy_name), format!("{}", selected_name)]);
                                    *selected_playlist_policy_id = None;
                                    *playlist_sort_primary = None;
                                    *playlist_sort_secondary = None;
                                }
                                Ok(false) => {
                                    *status_message = editor_runtime_text_with_values("editor.policy_was_not_present_in_playlist", &[format!("{}", member.policy_name), format!("{}", selected_name)]);
                                    *selected_playlist_policy_id = None;
                                }
                                Err(error) => {
                                    *status_message = editor_runtime_text_with_values("editor.unable_to_remove_policy_from_playlist", &[format!("{}", error)]);
                                }
                            }
                        }
                    }

                    if ui
                        .add_enabled(
                            can_move_up,
                            egui::Button::new(crate::manage_localization::runtime_text("editor.move_up")),
                        )
                        .clicked()
                    {
                        if let (Some(playlist_id), Some(member)) =
                            (selected_id, selected_member)
                        {
                            let new_position =
                                (member.position - 1) as usize;
                            *playlist_sort_primary = None;
                            *playlist_sort_secondary = None;
                            match crate::manage_playlists::move_policy(
                                playlist_id,
                                member.policy_id,
                                new_position,
                            ) {
                                Ok(()) => {
                                    *status_message = editor_runtime_text_with_values("editor.moved_policy_up", &[format!("{}", member.policy_name)]);
                                }
                                Err(error) => {
                                    *status_message = editor_runtime_text_with_values("editor.unable_to_move_policy", &[format!("{}", error)]);
                                }
                            }
                        }
                    }

                    if ui
                        .add_enabled(
                            can_move_down,
                            egui::Button::new(crate::manage_localization::runtime_text("editor.move_down")),
                        )
                        .clicked()
                    {
                        if let (Some(playlist_id), Some(member)) =
                            (selected_id, selected_member)
                        {
                            let new_position =
                                (member.position + 1) as usize;
                            *playlist_sort_primary = None;
                            *playlist_sort_secondary = None;
                            match crate::manage_playlists::move_policy(
                                playlist_id,
                                member.policy_id,
                                new_position,
                            ) {
                                Ok(()) => {
                                    *status_message = editor_runtime_text_with_values("editor.moved_policy_down", &[format!("{}", member.policy_name)]);
                                }
                                Err(error) => {
                                    *status_message = editor_runtime_text_with_values("editor.unable_to_move_policy", &[format!("{}", error)]);
                                }
                            }
                        }
                    }
                });
            },
        );
    });
}


fn draw_policy_add_to_playlist_modal(
    context: &egui::Context,
    pending_add: &mut Option<PendingPolicyAddToPlaylist>,
    status_message: &mut String,
) {
    let Some(add) = pending_add.as_mut() else {
        return;
    };

    let playlists =
        crate::manage_playlists::list_playlists()
            .unwrap_or_default();

    let existing_playlist_ids =
        crate::manage_playlists::playlists_for_policy(
            add.row.policy_id
        )
        .map(
            |memberships| {
                memberships
                    .into_iter()
                    .map(
                        |playlist| {
                            playlist.playlist_id
                        }
                    )
                    .collect::<std::collections::HashSet<_>>()
            }
        )
        .unwrap_or_default();

    let available_playlists: Vec<&crate::manage_playlists::PlaylistSummary> =
        playlists
            .iter()
            .filter(
                |playlist| {
                    !existing_playlist_ids.contains(
                        &playlist.playlist_id
                    )
                }
            )
            .collect();

    if add.playlist_id.is_none() {
        add.playlist_id =
            available_playlists
                .first()
                .map(
                    |playlist| {
                        playlist.playlist_id
                    }
                );
    }

    let selected_label =
        add.playlist_id
            .and_then(
                |playlist_id| {
                    available_playlists
                        .iter()
                        .find(
                            |playlist| {
                                playlist.playlist_id
                                    == playlist_id
                            }
                        )
                        .copied()
                }
            )
            .map(
                |playlist| {
                    playlist.playlist_name.clone()
                }
            )
            .unwrap_or_else(
                || {
                    crate::manage_localization::runtime_text(
                        "target.no_playlists"
                    )
                }
            );

    let mut keep_open =
        true;

    let mut add_clicked =
        false;

    let mut cancel_clicked =
        false;

    egui::Window::new(
        crate::manage_localization::runtime_text("editor.add_to_playlist_2")
    )
    .id(
        egui::Id::new(
            "editor_policy_add_to_playlist"
        )
    )
    .order(
        egui::Order::Foreground
    )
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(
        &mut keep_open
    )
    .show(
        context,
        |ui| {
            ui.label(
                editor_runtime_text_with_values("editor.add_policy_to_an_existing_playlist", &[format!("{}", add.row.policy_key)])
            );

            ui.add_space(
                8.0
            );

            egui::ComboBox::from_label(
                "Playlist"
            )
            .selected_text(
                selected_label
            )
            .width(
                320.0
            )
            .show_ui(
                ui,
                |ui| {
                    for playlist in &available_playlists {
                        ui.selectable_value(
                            &mut add.playlist_id,
                            Some(
                                playlist.playlist_id
                            ),
                            &playlist.playlist_name,
                        );
                    }
                }
            );

            if playlists.is_empty() {
                ui.add_space(
                    6.0
                );

                ui.label(
                    crate::manage_localization::runtime_text("editor.no_playlists_have_been_created")
                );
            } else if available_playlists.is_empty() {
                ui.add_space(
                    6.0
                );

                ui.label(
                    crate::manage_localization::runtime_text("editor.this_policy_is_already_a_member_of_every_playlist")
                );
            }

            ui.add_space(
                12.0
            );

            ui.horizontal(
                |ui| {
                    if ui.add_enabled(
                        add.playlist_id.is_some(),
                        egui::Button::new(
                            crate::manage_localization::runtime_text("common.add")
                        ),
                    )
                    .clicked()
                    {
                        add_clicked =
                            true;
                    }

                    if ui.button(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .clicked()
                    {
                        cancel_clicked =
                            true;
                    }
                }
            );
        }
    );

    if add_clicked {
        if let Some(playlist_id) =
            add.playlist_id
        {
            let playlist_name =
                playlists
                    .iter()
                    .find(
                        |playlist| {
                            playlist.playlist_id
                                == playlist_id
                        }
                    )
                    .map(
                        |playlist| {
                            playlist.playlist_name.clone()
                        }
                    )
                    .unwrap_or_else(
                        || {
                            crate::manage_localization::runtime_text("editor.selected_playlist_3")
                                .to_string()
                        }
                    );

            match crate::manage_playlists::add_policy(
                playlist_id,
                add.row.policy_id,
            ) {
                Ok(true) => {
                    *status_message =
                        editor_runtime_text_with_values("editor.added_policy_to_playlist", &[format!("{}", add.row.policy_key), format!("{}", playlist_name)]);

                    *pending_add =
                        None;
                }

                Ok(false) => {
                    *status_message =
                        editor_runtime_text_with_values("editor.policy_is_already_a_member_of_playlist", &[format!("{}", add.row.policy_key), format!("{}", playlist_name)]);

                    *pending_add =
                        None;
                }

                Err(error) => {
                    *status_message =
                        editor_runtime_text_with_values("editor.unable_to_add_policy_to_playlist", &[format!("{}", error)]);
                }
            }
        }
    } else if cancel_clicked
        || !keep_open
    {
        *pending_add =
            None;
    }
}


fn draw_playlist_add_policy_modal(
    context: &egui::Context,
    policy_rows: &[PolicyDisplayRow],
    pending_add: &mut Option<PendingPlaylistAddPolicy>,
    selected_playlist_id: &mut Option<i64>,
    selected_playlist_policy_id: &mut Option<i64>,
    status_message: &mut String,
) {
    let Some(add) = pending_add.as_mut() else { return; };
    let mut keep_open = true;
    let mut apply = false;
    let mut cancel = false;
    // The selection is stored independently of the visible filtered rows.
    // Existing memberships remain checked and cannot be removed here.
    egui::Window::new(if add.playlist_id.is_some() { crate::manage_localization::runtime_text("editor.playlist_assignment.title") } else { crate::manage_localization::runtime_text("editor.playlist_assignment.new") })
        .id(egui::Id::new("editor_add_policy_to_playlist"))
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(true)
        .default_width(780.0)
        .min_width(600.0)
        .open(&mut keep_open)
        .show(context, |ui| {
            if add.choose_destination {
                let mut create_new = add.playlist_id.is_none();
                ui.horizontal(|ui| {
                    ui.label(crate::manage_localization::runtime_text("editor.playlist_assignment.destination"));
                    ui.radio_value(&mut create_new, true, crate::manage_localization::runtime_text("editor.playlist_assignment.new"));
                    ui.radio_value(&mut create_new, false, crate::manage_localization::runtime_text("editor.playlist_assignment.existing"));
                });
                if create_new && add.playlist_id.is_some() {
                    add.playlist_id = None;
                    add.playlist_name.clear();
                    add.existing_ids.clear();
                    add.validation_message.clear();
                } else if !create_new && add.playlist_id.is_none() {
                    match crate::manage_playlists::list_playlists() {
                        Ok(playlists) => {
                            if let Some(playlist) = playlists.first() {
                                add.playlist_id = Some(playlist.playlist_id);
                                add.playlist_name = playlist.playlist_name.clone();
                            }
                        }
                        Err(error) => add.validation_message = error,
                    }
                }
                if !create_new {
                    match crate::manage_playlists::list_playlists() {
                        Ok(playlists) => {
                            let previous_id = add.playlist_id;
                            egui::ComboBox::from_id_source("playlist_add_destination")
                                .selected_text(if add.playlist_id.is_some() {
                                    add.playlist_name.clone()
                                } else { crate::manage_localization::runtime_text("editor.playlist_assignment.select") })
                                .show_ui(ui, |ui| {
                                    for playlist in &playlists {
                                        if ui.selectable_value(&mut add.playlist_id,
                                            Some(playlist.playlist_id), &playlist.playlist_name).clicked() {
                                            add.playlist_name = playlist.playlist_name.clone();
                                        }
                                    }
                                });
                            if add.playlist_id != previous_id || add.existing_ids.is_empty() {
                                if add.playlist_id != previous_id {
                                    // Drop locked memberships from the previous destination.
                                    for id in &add.existing_ids { add.selected_ids.remove(id); }
                                    add.existing_ids.clear();
                                }
                                if let Some(id) = add.playlist_id {
                                    match crate::manage_playlists::playlist_members(id) {
                                        Ok(members) => {
                                            add.existing_ids = members.iter().map(|m| m.policy_id).collect();
                                            add.selected_ids.extend(add.existing_ids.iter().copied());
                                            add.validation_message.clear();
                                        }
                                        Err(error) => add.validation_message = error,
                                    }
                                }
                            }
                        }
                        Err(error) => add.validation_message = error,
                    }
                }
                ui.separator();
            }
            ui.horizontal(|ui| {
                ui.label(crate::manage_localization::runtime_text("editor.playlist_assignment.name"));
                if add.playlist_id.is_some() {
                    ui.add_enabled(false, egui::TextEdit::singleline(&mut add.playlist_name).desired_width(360.0));
                } else if ui.add(egui::TextEdit::singleline(&mut add.playlist_name).desired_width(360.0)).changed() {
                    add.validation_message.clear();
                }
            });
            if add.playlist_id.is_none() {
                ui.horizontal(|ui| {
                    ui.label(crate::manage_localization::runtime_text("editor.playlist_assignment.description"));
                    ui.text_edit_singleline(&mut add.description);
                });
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(crate::manage_localization::runtime_text("editor.playlist_assignment.filter"));
                ui.text_edit_singleline(&mut add.filter);
                ui.checkbox(&mut add.available_only, crate::manage_localization::runtime_text("editor.playlist_assignment.not_in_playlist"));
            });
            let filter_lower = add.filter.to_lowercase();
            let visible: Vec<&PolicyDisplayRow> = policy_rows.iter().filter(|row| {
                (!add.available_only || !add.existing_ids.contains(&row.policy_id))
                    && (filter_lower.is_empty()
                        || row.policy_key.to_lowercase().contains(&filter_lower)
                        || row.filename.to_lowercase().contains(&filter_lower))
            }).collect();
            let eligible: Vec<i64> = visible.iter()
                .filter(|row| !add.existing_ids.contains(&row.policy_id))
                .map(|row| row.policy_id).collect();
            let all_checked = !eligible.is_empty()
                && eligible.iter().all(|id| add.selected_ids.contains(id));
            ui.separator();
            ui.label(editor_runtime_text_with_values("editor.playlist_assignment.showing", &[visible.len().to_string(), policy_rows.len().to_string()]));
            ui.separator();
            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                egui::Grid::new("playlist_add_policies_grid")
                    .num_columns(3).striped(true).spacing([16.0, 6.0]).show(ui, |ui| {
                        let mut select_all = all_checked;
                        if ui.add_enabled(!eligible.is_empty(),
                            egui::Checkbox::new(&mut select_all, ""))
                            .on_hover_text(crate::manage_localization::runtime_text("editor.playlist_assignment.toggle_visible"))
                            .changed() {
                            for id in &eligible {
                                if select_all { add.selected_ids.insert(*id); }
                                else { add.selected_ids.remove(id); }
                            }
                        }
                        ui.strong(crate::manage_localization::runtime_text("editor.playlist_assignment.policy_shader")); ui.strong("Target"); ui.end_row();
                        for row in &visible {
                            let existing = add.existing_ids.contains(&row.policy_id);
                            let mut checked = add.selected_ids.contains(&row.policy_id);
                            if ui.add_enabled(!existing,
                                egui::Checkbox::new(&mut checked, "")).changed() {
                                if checked { add.selected_ids.insert(row.policy_id); }
                                else { add.selected_ids.remove(&row.policy_id); }
                            }
                            let label = if existing {
                                editor_runtime_text_with_values("editor.playlist_assignment.already_member", &[row.policy_key.to_string(), row.filename.to_string()])
                            } else {
                                format!("{} — {}", row.policy_key, row.filename)
                            };
                            ui.label(label).on_hover_text(&row.full_path);
                            ui.label(match row.policy_target {
                                PolicyTarget::Screensaver => crate::manage_localization::runtime_text("target.screensaver"),
                                PolicyTarget::Wallpaper => crate::manage_localization::runtime_text("target.wallpaper"),
                                PolicyTarget::Windowshader => crate::manage_localization::runtime_text("target.windowshader"),
                                PolicyTarget::Unassigned => crate::manage_localization::runtime_text("target.unassigned"),
                            });
                            ui.end_row();
                        }
                    });
            });
            let pending = add.selected_ids.difference(&add.existing_ids).count();
            ui.separator();
            ui.label(editor_runtime_text_with_values("editor.playlist_assignment.member_counts", &[add.existing_ids.len().to_string(), pending.to_string()]));
            if !add.validation_message.is_empty() {
                ui.colored_label(egui::Color32::LIGHT_RED, &add.validation_message);
            }
            ui.horizontal(|ui| {
                let creating = add.playlist_id.is_none();
                let enabled = if creating { !add.playlist_name.trim().is_empty() } else { pending > 0 };
                let button_text = if creating { crate::manage_localization::runtime_text("editor.playlist_assignment.create") } else { crate::manage_localization::runtime_text("editor.playlist_assignment.apply") };
                if ui.add_enabled(enabled, egui::Button::new(button_text))
                    .clicked() { apply = true; }
                if ui.button(crate::manage_localization::runtime_text("common.cancel")).clicked() { cancel = true; }
            });
        });

    if apply {
        // Stable append order is the current policy-list order, not hash-set order.
        let policy_ids: Vec<i64> = policy_rows.iter()
            .filter(|row| add.selected_ids.contains(&row.policy_id)
                && !add.existing_ids.contains(&row.policy_id))
            .map(|row| row.policy_id).collect();
        if let Some(playlist_id) = add.playlist_id {
            match crate::manage_playlists::add_policies(playlist_id, &policy_ids) {
                Ok(result) => {
                    if let Some(id) = policy_ids.last() { *selected_playlist_policy_id = Some(*id); }
                    *status_message = editor_runtime_text_with_values("editor.playlist_assignment.added", &[result.added.to_string(), result.skipped_existing.to_string()]);
                    *pending_add = None;
                }
                Err(error) => { add.validation_message = error; }
            }
        } else {
            let description = if add.description.trim().is_empty() { None } else { Some(add.description.as_str()) };
            match crate::manage_playlists::create_playlist_with_policies(
                &add.playlist_name, description, &policy_ids,
            ) {
                Ok(playlist_id) => {
                    *selected_playlist_id = Some(playlist_id);
                    *selected_playlist_policy_id = policy_ids.last().copied();
                    *status_message = editor_runtime_text_with_values("editor.playlist_assignment.created", &[add.playlist_name.trim().to_owned(), policy_ids.len().to_string()]);
                    *pending_add = None;
                }
                Err(error) => { add.validation_message = error; }
            }
        }
    } else if cancel || !keep_open {
        *pending_add = None;
    }
}

fn draw_playlist_create_modal(
    context: &egui::Context,
    pending_create: &mut Option<PendingPlaylistCreate>,
    selected_playlist_id: &mut Option<i64>,
    status_message: &mut String,
) {
    let Some(create) =
        pending_create.as_mut()
    else {
        return;
    };

    let mut keep_open = true;
    let mut create_clicked = false;
    let mut cancel_clicked = false;

    egui::Window::new(
        crate::manage_localization::runtime_text("editor.new_playlist")
    )
    .id(
        egui::Id::new(
            "editor_create_playlist"
        )
    )
    .order(
        egui::Order::Foreground
    )
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(
        &mut keep_open
    )
    .show(
        context,
        |ui| {
            ui.label(
                crate::manage_localization::runtime_text("editor.create_playlist_description")
            );

            ui.add_space(8.0);

            ui.label(
                crate::manage_localization::runtime_text("editor.playlist_name_2")
            );

            let name_response =
                ui.add(
                    egui::TextEdit::singleline(
                        &mut create.playlist_name
                    )
                    .desired_width(320.0)
                );

            if name_response.changed() {
                create.validation_message.clear();
            }

            ui.add_space(8.0);

            ui.label(
                crate::manage_localization::runtime_text("editor.description_optional")
            );

            let description_response =
                ui.add(
                    egui::TextEdit::multiline(
                        &mut create.description
                    )
                    .desired_width(320.0)
                    .desired_rows(3)
                );

            if description_response.changed() {
                create.validation_message.clear();
            }

            if !create.validation_message.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    &create.validation_message
                );
            }

            ui.add_space(12.0);

            ui.horizontal(
                |ui| {
                    if ui.button(
                        crate::manage_localization::runtime_text("common.create")
                    )
                    .clicked()
                    {
                        create_clicked = true;
                    }

                    if ui.button(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .clicked()
                    {
                        cancel_clicked = true;
                    }
                },
            );
        },
    );

    if create_clicked {
        let playlist_name =
            create.playlist_name.clone();

        let description =
            if create.description.trim().is_empty() {
                None
            } else {
                Some(
                    create.description.as_str()
                )
            };

        match crate::manage_playlists::create_playlist(
            &playlist_name,
            description,
        ) {
            Ok(playlist_id) => {
                *selected_playlist_id =
                    Some(playlist_id);

                *status_message =
                    editor_runtime_text_with_values("editor.created_playlist", &[format!("{}", playlist_name.trim())]);

                *pending_create = None;
            }

            Err(error) => {
                create.validation_message =
                    error;
            }
        }
    } else if cancel_clicked
        || !keep_open
    {
        *pending_create = None;
    }
}


fn draw_playlist_edit_modal(
    context: &egui::Context,
    pending_edit: &mut Option<PendingPlaylistEdit>,
    status_message: &mut String,
) {
    let Some(edit) =
        pending_edit.as_mut()
    else {
        return;
    };

    let mut keep_open = true;
    let mut save_clicked = false;
    let mut cancel_clicked = false;

    egui::Window::new(
        crate::manage_localization::runtime_text("editor.edit_playlist_info")
    )
    .id(
        egui::Id::new(
            "editor_edit_playlist_info"
        )
    )
    .order(egui::Order::Foreground)
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(&mut keep_open)
    .show(
        context,
        |ui| {
            ui.label(
                crate::manage_localization::runtime_text("editor.edit_the_playlist_name_and_description_playlist_membership_and_policy")
            );

            ui.add_space(8.0);
            ui.label(crate::manage_localization::runtime_text("editor.playlist_name_2"));

            let name_response =
                ui.add(
                    egui::TextEdit::singleline(
                        &mut edit.playlist_name
                    )
                    .desired_width(320.0)
                );

            if name_response.changed() {
                edit.validation_message.clear();
            }

            ui.add_space(8.0);
            ui.label(crate::manage_localization::runtime_text("editor.description_optional"));

            let description_response =
                ui.add(
                    egui::TextEdit::multiline(
                        &mut edit.description
                    )
                    .desired_width(320.0)
                    .desired_rows(3)
                );

            if description_response.changed() {
                edit.validation_message.clear();
            }

            if !edit.validation_message.is_empty() {
                ui.add_space(6.0);
                ui.label(&edit.validation_message);
            }

            ui.add_space(12.0);

            ui.horizontal(
                |ui| {
                    if ui.button(crate::manage_localization::runtime_text("common.save")).clicked() {
                        save_clicked = true;
                    }

                    if ui.button(crate::manage_localization::runtime_text("common.cancel")).clicked() {
                        cancel_clicked = true;
                    }
                },
            );
        },
    );

    if save_clicked {
        let playlist_id = edit.playlist_id;
        let playlist_name = edit.playlist_name.clone();
        let description_owned = edit.description.clone();
        let description =
            if description_owned.trim().is_empty() {
                None
            } else {
                Some(description_owned.as_str())
            };

        match crate::manage_playlists::rename_playlist(
            playlist_id,
            &playlist_name,
        ) {
            Ok(()) => {
                match crate::manage_playlists::update_playlist_description(
                    playlist_id,
                    description,
                ) {
                    Ok(()) => {
                        *status_message =
                            editor_runtime_text_with_values("editor.updated_playlist", &[format!("{}", playlist_name.trim())]);

                        *pending_edit = None;
                    }

                    Err(error) => {
                        edit.validation_message = error;
                    }
                }
            }

            Err(error) => {
                edit.validation_message = error;
            }
        }
    } else if cancel_clicked
        || !keep_open
    {
        *pending_edit = None;
    }
}


fn draw_playlist_delete_modal(
    context: &egui::Context,
    pending_delete: &mut Option<PendingPlaylistDelete>,
    selected_playlist_id: &mut Option<i64>,
    status_message: &mut String,
) {
    let Some(delete) =
        pending_delete.as_ref()
    else {
        return;
    };

    let playlist_id = delete.playlist_id;
    let playlist_name = delete.playlist_name.clone();
    let mut keep_open = true;
    let mut delete_clicked = false;
    let mut cancel_clicked = false;

    egui::Window::new(
        crate::manage_localization::runtime_text("editor.delete_playlist")
    )
    .id(
        egui::Id::new(
            "editor_delete_playlist"
        )
    )
    .order(egui::Order::Foreground)
    .collapsible(false)
    .resizable(false)
    .movable(false)
    .anchor(
        egui::Align2::CENTER_CENTER,
        egui::Vec2::ZERO,
    )
    .open(&mut keep_open)
    .show(
        context,
        |ui| {
            ui.label(
                crate::manage_localization::runtime_text("editor.delete_this_playlist")
            );

            ui.add_space(6.0);
            ui.strong(&playlist_name);
            ui.add_space(8.0);

            ui.label(
                crate::manage_localization::runtime_text("editor.shader_policies_and_shader_files_will_not_be_deleted")
            );

            ui.add_space(14.0);

            ui.horizontal(
                |ui| {
                    if ui.button(crate::manage_localization::runtime_text("common.delete")).clicked() {
                        delete_clicked = true;
                    }

                    if ui.button(crate::manage_localization::runtime_text("common.cancel")).clicked() {
                        cancel_clicked = true;
                    }
                },
            );
        },
    );

    if delete_clicked {
        match crate::manage_playlists::delete_playlist(
            playlist_id
        ) {
            Ok(()) => {
                if *selected_playlist_id == Some(playlist_id) {
                    *selected_playlist_id = None;
                }

                *status_message =
                    editor_runtime_text_with_values("editor.deleted_playlist", &[format!("{}", playlist_name)]);

                *pending_delete = None;
            }

            Err(error) => {
                *status_message =
                    editor_runtime_text_with_values("editor.unable_to_delete_playlist", &[format!("{}", playlist_name), format!("{}", error)]);

                *pending_delete = None;
            }
        }
    } else if cancel_clicked
        || !keep_open
    {
        *pending_delete = None;
    }
}


// ======================== END PLAYLISTS TAB =================

// ============================================================
// RENDERING TAB
// ============================================================
// Copy/paste replacement boundary for this editor section.
//
// Rendering uses one common three-column Grid:
//     description | slider | value
//
// Animation Speed uses a split logarithmic scale.  The midpoint is exactly
// 1.0x.  The left half covers minimum speed through 1.0x; the right half
// covers 1.0x through maximum speed (currently 10.0x).

fn draw_render_panel(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    shift_held: bool,
    displayed_fps: &mut u32,
    displayed_animation_speed: &mut f32,
    displayed_starting_offset_seconds: &mut f32,
    displayed_render_scale: &mut f32,
    fps_drag_state: &mut Option<SliderDragState>,
    animation_speed_drag_state: &mut Option<SliderDragState>,
    starting_offset_drag_state: &mut Option<SliderDragState>,
    render_scale_drag_state: &mut Option<SliderDragState>,
    bulk_fps_selected: &mut bool,
    bulk_animation_speed_selected: &mut bool,
    bulk_starting_offset_selected: &mut bool,
    bulk_render_scale_selected: &mut bool,
    bulk_edit_baseline: Option<EditorConfiguration>,
    hover_help_message: &mut Option<String>,
) {
    editor_theme::section_heading(
        ui,
        &crate::manage_localization::runtime_text("editor.render_controls"),
    );

    ui.add_space(
        metrics.row_gap
    );

    let horizontal_spacing =
        10.0 * metrics.scale;

    let available_width =
        ui.available_width();

    let label_width =
        128.0 * metrics.scale;

    let value_width =
        74.0 * metrics.scale;

    let slider_width =
        (
            available_width
                - label_width
                - value_width
                - horizontal_spacing * 2.0
        )
        .max(
            180.0 * metrics.scale
        );

    let bulk_edit_mode =
        bulk_edit_baseline.is_some();

    egui::Grid::new(
        "editor_render_controls_grid"
    )
    .num_columns(3)
    .spacing(
        egui::vec2(
            horizontal_spacing,
            metrics.row_gap,
        )
    )
    .min_col_width(0.0)
    .show(
        ui,
        |ui| {
            let mut fps_value =
                *displayed_fps as f32;

            let (fps_response, fps_value_response) =
                draw_aligned_slider_grid_row(
                    ui,
                    &crate::manage_localization::runtime_text("editor.fps_max"),
                    &editor_runtime_text_with_values("editor.fps", &[format!("{}", *displayed_fps)]),
                    &mut fps_value,
                    crate::define_constants::MIN_RENDER_FPS as f32,
                    crate::define_constants::MAX_RENDER_FPS as f32,
                    shift_held,
                    metrics,
                    label_width,
                    slider_width,
                    value_width,
                    fps_drag_state,
                    bulk_edit_mode,
                    *bulk_fps_selected,
                    &crate::manage_localization::runtime_text("editor.click_to_include_fps_in_bulk_edit"),
                    &crate::manage_localization::runtime_text("editor.click_to_exclude_fps_from_bulk_edit"),
                );

            update_hover_help(
                &fps_response,
                hover_help_message,
                if bulk_edit_mode && !*bulk_fps_selected {
                    crate::manage_localization::runtime_text("editor.click_the_numeric_fps_value_to_enable_this_slider_for")
                } else {
                    crate::manage_localization::runtime_text("editor.set_the_maximum_rendering_frame_rate_hold_shift_for_fine")
                },
            );

            *displayed_fps =
                fps_value.round()
                    .clamp(
                        crate::define_constants::MIN_RENDER_FPS as f32,
                        crate::define_constants::MAX_RENDER_FPS as f32,
                    ) as u32;

            if bulk_edit_mode && fps_value_response.clicked() {
                *bulk_fps_selected =
                    !*bulk_fps_selected;
            }

            if bulk_edit_mode && *bulk_fps_selected {
                editor_theme::paint_bulk_edit_border(
                    ui,
                    fps_value_response.rect,
                    metrics.scale,
                );
            }

            let (speed_response, speed_value_response) =
                draw_aligned_log_speed_grid_row(
                    ui,
                    &crate::manage_localization::runtime_text("editor.animation_speed"),
                    &format!(
                        "{:.2}x",
                        *displayed_animation_speed,
                    ),
                    displayed_animation_speed,
                    crate::define_constants::POLICY_SPEED_MIN,
                    crate::define_constants::POLICY_SPEED_MAX,
                    shift_held,
                    metrics,
                    label_width,
                    slider_width,
                    value_width,
                    animation_speed_drag_state,
                    bulk_edit_mode,
                    *bulk_animation_speed_selected,
                    &crate::manage_localization::runtime_text("editor.click_to_include_animation_speed_in_bulk_edit"),
                    &crate::manage_localization::runtime_text("editor.click_to_exclude_animation_speed_from_bulk_edit"),
                );

            update_hover_help(
                &speed_response,
                hover_help_message,
                if bulk_edit_mode && !*bulk_animation_speed_selected {
                    crate::manage_localization::runtime_text("editor.click_the_numeric_animation_speed_value_to_enable_this_slider")
                } else {
                    crate::manage_localization::runtime_text("editor.adjust_animation_speed_on_a_logarithmic_scale_the_slider_midpoint")
                },
            );

            if bulk_edit_mode && speed_value_response.clicked() {
                *bulk_animation_speed_selected =
                    !*bulk_animation_speed_selected;
            }

            if bulk_edit_mode && *bulk_animation_speed_selected {
                editor_theme::paint_bulk_edit_border(
                    ui,
                    speed_value_response.rect,
                    metrics.scale,
                );
            }

            let starting_offset_display =
                format!(
                    "{:.3}s",
                    *displayed_starting_offset_seconds,
                );

            let starting_offset_response =
                if bulk_edit_mode {
                    draw_slider_label_cell(
                        ui,
                        &crate::manage_localization::runtime_text("editor.starting_offset"),
                        label_width,
                    );

                    let response =
                        ui.allocate_ui_with_layout(
                            egui::vec2(
                                slider_width,
                                ui.spacing().interact_size.y,
                            ),
                            egui::Layout::left_to_right(
                                egui::Align::Center
                            ),
                            |ui| {
                                ui.set_width(
                                    slider_width
                                );

                                ui.add_enabled_ui(
                                    false,
                                    |ui| {
                                        draw_fine_slider(
                                            ui,
                                            displayed_starting_offset_seconds,
                                            STARTING_OFFSET_MIN,
                                            STARTING_OFFSET_MAX,
                                            shift_held,
                                            metrics.scale,
                                            starting_offset_drag_state,
                                        )
                                    },
                                )
                                .inner
                            },
                        )
                        .inner;

                    ui.allocate_ui_with_layout(
                        egui::vec2(
                            value_width,
                            ui.spacing().interact_size.y,
                        ),
                        egui::Layout::left_to_right(
                            egui::Align::Center
                        ),
                        |ui| {
                            ui.add_enabled(
                                false,
                                egui::Label::new(
                                    &starting_offset_display
                                ),
                            );
                        },
                    );

                    ui.end_row();

                    response
                } else {
                    draw_aligned_slider_grid_row(
                        ui,
                        &crate::manage_localization::runtime_text("editor.starting_offset"),
                        &starting_offset_display,
                        displayed_starting_offset_seconds,
                        STARTING_OFFSET_MIN,
                        STARTING_OFFSET_MAX,
                        shift_held,
                        metrics,
                        label_width,
                        slider_width,
                        value_width,
                        starting_offset_drag_state,
                        false,
                        false,
                        "",
                        "",
                    )
                    .0
                };

            update_hover_help(
                &starting_offset_response,
                hover_help_message,
                if bulk_edit_mode {
                    crate::manage_localization::runtime_text("editor.starting_offset_is_not_available_during_bulk_edit")
                } else {
                    crate::manage_localization::runtime_text("editor.drag_to_choose_where_the_shader_begins_hold_shift_while")
                },
            );

            let (scale_response, scale_value_response) =
                draw_aligned_slider_grid_row(
                    ui,
                    &crate::manage_localization::runtime_text("editor.render_scale"),
                    &format!(
                        "{:.2}x",
                        *displayed_render_scale,
                    ),
                    displayed_render_scale,
                    crate::define_constants::RENDER_SCALE_MIN,
                    crate::define_constants::RENDER_SCALE_MAX,
                    shift_held,
                    metrics,
                    label_width,
                    slider_width,
                    value_width,
                    render_scale_drag_state,
                    bulk_edit_mode,
                    *bulk_render_scale_selected,
                    &crate::manage_localization::runtime_text("editor.click_to_include_render_scale_in_bulk_edit"),
                    &crate::manage_localization::runtime_text("editor.click_to_exclude_render_scale_from_bulk_edit"),
                );

            update_hover_help(
                &scale_response,
                hover_help_message,
                if bulk_edit_mode && !*bulk_render_scale_selected {
                    crate::manage_localization::runtime_text("editor.click_the_numeric_render_scale_value_to_enable_this_slider")
                } else {
                    crate::manage_localization::runtime_text("editor.change_internal_rendering_resolution_lower_values_improve_performance_higher_values")
                },
            );

            if bulk_edit_mode && scale_value_response.clicked() {
                *bulk_render_scale_selected =
                    !*bulk_render_scale_selected;
            }

            if bulk_edit_mode && *bulk_render_scale_selected {
                editor_theme::paint_bulk_edit_border(
                    ui,
                    scale_value_response.rect,
                    metrics.scale,
                );
            }
        },
    );
}


fn draw_aligned_slider_grid_row(
    ui: &mut egui::Ui,
    label: &str,
    displayed_value: &str,
    value: &mut f32,
    minimum: f32,
    maximum: f32,
    shift_held: bool,
    metrics: EditorMetrics,
    label_width: f32,
    slider_width: f32,
    value_width: f32,
    drag_state: &mut Option<SliderDragState>,
    bulk_edit_mode: bool,
    bulk_selected: bool,
    bulk_include_help: &str,
    bulk_exclude_help: &str,
) -> (egui::Response, egui::Response) {
    draw_slider_label_cell(
        ui,
        label,
        label_width,
    );

    let response =
        ui.allocate_ui_with_layout(
            egui::vec2(
                slider_width,
                ui.spacing().interact_size.y,
            ),
            egui::Layout::left_to_right(
                egui::Align::Center
            ),
            |ui| {
                ui.set_width(
                    slider_width
                );

                ui.add_enabled_ui(
                    !bulk_edit_mode || bulk_selected,
                    |ui| {
                        draw_fine_slider(
                            ui,
                            value,
                            minimum,
                            maximum,
                            shift_held,
                            metrics.scale,
                            drag_state,
                        )
                    },
                )
                .inner
            },
        )
        .inner;

    let value_response =
        draw_slider_value_cell(
            ui,
            displayed_value,
            value_width,
            bulk_edit_mode,
            bulk_selected,
            bulk_include_help,
            bulk_exclude_help,
        );

    ui.end_row();

    (response, value_response)
}


fn draw_aligned_log_speed_grid_row(
    ui: &mut egui::Ui,
    label: &str,
    displayed_value: &str,
    value: &mut f32,
    minimum: f32,
    maximum: f32,
    shift_held: bool,
    metrics: EditorMetrics,
    label_width: f32,
    slider_width: f32,
    value_width: f32,
    drag_state: &mut Option<SliderDragState>,
    bulk_edit_mode: bool,
    bulk_selected: bool,
    bulk_include_help: &str,
    bulk_exclude_help: &str,
) -> (egui::Response, egui::Response) {
    draw_slider_label_cell(
        ui,
        label,
        label_width,
    );

    let response =
        ui.allocate_ui_with_layout(
            egui::vec2(
                slider_width,
                ui.spacing().interact_size.y,
            ),
            egui::Layout::left_to_right(
                egui::Align::Center
            ),
            |ui| {
                ui.set_width(
                    slider_width
                );

                ui.add_enabled_ui(
                    !bulk_edit_mode || bulk_selected,
                    |ui| {
                        draw_log_animation_speed_slider(
                            ui,
                            value,
                            minimum,
                            maximum,
                            shift_held,
                            metrics.scale,
                            drag_state,
                        )
                    },
                )
                .inner
            },
        )
        .inner;

    let value_response =
        draw_slider_value_cell(
            ui,
            displayed_value,
            value_width,
            bulk_edit_mode,
            bulk_selected,
            bulk_include_help,
            bulk_exclude_help,
        );

    ui.end_row();

    (response, value_response)
}


fn draw_slider_label_cell(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
) {
    ui.allocate_ui_with_layout(
        egui::vec2(
            width,
            ui.spacing().interact_size.y,
        ),
        egui::Layout::left_to_right(
            egui::Align::Center
        ),
        |ui| {
            ui.label(label);
        },
    );
}


fn draw_slider_value_cell(
    ui: &mut egui::Ui,
    displayed_value: &str,
    width: f32,
    bulk_edit_mode: bool,
    bulk_selected: bool,
    bulk_include_help: &str,
    bulk_exclude_help: &str,
) -> egui::Response {
    ui.allocate_ui_with_layout(
        egui::vec2(
            width,
            ui.spacing().interact_size.y,
        ),
        egui::Layout::left_to_right(
            egui::Align::Center
        ),
        |ui| {
            if bulk_edit_mode {
                ui.add_sized(
                    egui::vec2(
                        width,
                        ui.spacing().interact_size.y,
                    ),
                    egui::Button::new(displayed_value),
                )
                .on_hover_cursor(
                    egui::CursorIcon::PointingHand
                )
                .on_hover_text(
                    if bulk_selected {
                        bulk_exclude_help
                    } else {
                        bulk_include_help
                    }
                )
            } else {
                ui.label(displayed_value)
            }
        },
    )
    .inner
}


// Standard linear slider used by FPS and Render Scale.

pub(crate) fn draw_fine_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    minimum: f32,
    maximum: f32,
    shift_held: bool,
    resolution_scale: f32,
    drag_state: &mut Option<SliderDragState>,
) -> egui::Response {
    let desired_size =
        egui::vec2(
            ui.available_width(),
            ui.spacing().interact_size.y,
        );

    let (rect, response) =
        ui.allocate_exact_size(
            desired_size,
            egui::Sense::click_and_drag(),
        );

    let pointer_position =
        response.interact_pointer_pos();

    if response.drag_started() {
        if let Some(pointer_position) =
            pointer_position
        {
            *drag_state =
                Some(
                    SliderDragState {
                        anchor_value:
                            *value,

                        anchor_pointer_x:
                            pointer_position.x,

                        shift_held,
                    }
                );
        }
    }

    if response.dragged() {
        if let (
            Some(pointer_position),
            Some(state),
        ) = (
            pointer_position,
            drag_state.as_mut(),
        ) {
            if state.shift_held
                != shift_held
            {
                state.anchor_value =
                    *value;

                state.anchor_pointer_x =
                    pointer_position.x;

                state.shift_held =
                    shift_held;
            }

            let sensitivity =
                if shift_held {
                    0.1
                } else {
                    1.0
                };

            let value_delta =
                (pointer_position.x
                    - state.anchor_pointer_x)
                    / rect.width().max(1.0)
                    * (maximum - minimum)
                    * sensitivity;

            *value =
                (state.anchor_value
                    + value_delta)
                    .clamp(
                        minimum,
                        maximum,
                    );
        }
    } else if response.clicked() {
        if let Some(pointer_position) =
            pointer_position
        {
            let fraction =
                ((pointer_position.x - rect.left())
                    / rect.width().max(1.0))
                    .clamp(
                        0.0,
                        1.0,
                    );

            *value =
                minimum
                    + fraction
                        * (maximum - minimum);
        }
    } else {
        *drag_state =
            None;
    }

    paint_slider(
        ui,
        rect,
        response.clone(),
        ((*value - minimum)
            / (maximum - minimum).max(f32::EPSILON))
            .clamp(
                0.0,
                1.0,
            ),
        resolution_scale,
    );

    response
}


// Animation-speed slider. Position is symmetric around 0x:
//   0.00 .. 0.50 = -maximum .. 0x
//   0.50 .. 1.00 = 0x .. +maximum
// Each side uses the same nonlinear magnitude curve, with mirrored ±1x points.

fn draw_log_animation_speed_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    minimum: f32,
    maximum: f32,
    shift_held: bool,
    resolution_scale: f32,
    drag_state: &mut Option<SliderDragState>,
) -> egui::Response {
    let desired_size =
        egui::vec2(
            ui.available_width(),
            ui.spacing().interact_size.y,
        );

    let (rect, response) =
        ui.allocate_exact_size(
            desired_size,
            egui::Sense::click_and_drag(),
        );

    let pointer_position =
        response.interact_pointer_pos();

    let current_fraction =
        animation_speed_to_slider_fraction(
            *value,
            minimum,
            maximum,
        );

    if response.drag_started() {
        if let Some(pointer_position) =
            pointer_position
        {
            *drag_state =
                Some(
                    SliderDragState {
                        // For this slider, anchor_value stores the normalized
                        // slider position rather than the animation speed.
                        anchor_value:
                            current_fraction,

                        anchor_pointer_x:
                            pointer_position.x,

                        shift_held,
                    }
                );
        }
    }

    if response.dragged() {
        if let (
            Some(pointer_position),
            Some(state),
        ) = (
            pointer_position,
            drag_state.as_mut(),
        ) {
            if state.shift_held
                != shift_held
            {
                state.anchor_value =
                    animation_speed_to_slider_fraction(
                        *value,
                        minimum,
                        maximum,
                    );

                state.anchor_pointer_x =
                    pointer_position.x;

                state.shift_held =
                    shift_held;
            }

            let sensitivity =
                if shift_held {
                    0.1
                } else {
                    1.0
                };

            let fraction_delta =
                (pointer_position.x
                    - state.anchor_pointer_x)
                    / rect.width().max(1.0)
                    * sensitivity;

            let new_fraction =
                (state.anchor_value
                    + fraction_delta)
                    .clamp(
                        0.0,
                        1.0,
                    );

            *value =
                animation_speed_from_slider_fraction(
                    new_fraction,
                    minimum,
                    maximum,
                );
        }
    } else if response.clicked() {
        if let Some(pointer_position) =
            pointer_position
        {
            let fraction =
                ((pointer_position.x - rect.left())
                    / rect.width().max(1.0))
                    .clamp(
                        0.0,
                        1.0,
                    );

            *value =
                animation_speed_from_slider_fraction(
                    fraction,
                    minimum,
                    maximum,
                );
        }
    } else {
        *drag_state =
            None;
    }

    paint_slider(
        ui,
        rect,
        response.clone(),
        animation_speed_to_slider_fraction(
            *value,
            minimum,
            maximum,
        ),
        resolution_scale,
    );

    response
}


fn animation_speed_to_slider_fraction(
    value: f32,
    minimum: f32,
    maximum: f32,
) -> f32 {
    let maximum_magnitude =
        minimum
            .abs()
            .max(
                maximum.abs()
            )
            .max(
                1.0
            );

    let value =
        value.clamp(
            -maximum_magnitude,
            maximum_magnitude,
        );

    if value.abs()
        <= f32::EPSILON
    {
        return 0.5;
    }

    let magnitude_fraction =
        signed_animation_speed_magnitude_to_fraction(
            value.abs(),
            maximum_magnitude,
        );

    if value.is_sign_negative() {
        (0.5 - magnitude_fraction * 0.5)
            .clamp(
                0.0,
                0.5,
            )
    } else {
        (0.5 + magnitude_fraction * 0.5)
            .clamp(
                0.5,
                1.0,
            )
    }
}


fn animation_speed_from_slider_fraction(
    fraction: f32,
    minimum: f32,
    maximum: f32,
) -> f32 {
    let fraction =
        fraction.clamp(
            0.0,
            1.0,
        );

    let maximum_magnitude =
        minimum
            .abs()
            .max(
                maximum.abs()
            )
            .max(
                1.0
            );

    let signed_position =
        (fraction - 0.5)
            * 2.0;

    // Give the physical midpoint a small stable zero region. This makes 0x
    // selectable despite the logarithmic magnitude curve and prevents tiny
    // pointer jitter around center from changing animation direction.
    const ZERO_POSITION_EPSILON: f32 =
        0.0025;

    if signed_position.abs()
        <= ZERO_POSITION_EPSILON
    {
        return 0.0;
    }

    let magnitude =
        signed_animation_speed_fraction_to_magnitude(
            signed_position.abs(),
            maximum_magnitude,
        );

    if signed_position.is_sign_negative() {
        -magnitude
    } else {
        magnitude
    }
}


fn signed_animation_speed_magnitude_to_fraction(
    magnitude: f32,
    maximum: f32,
) -> f32 {
    // Preserve the useful feel of the old logarithmic slider: 1x is a
    // prominent reference point, while still allowing a continuous approach
    // to the special 0x midpoint. The 0..1x half uses a quadratic curve;
    // 1..maximum retains logarithmic scaling.
    if magnitude <= 1.0 {
        magnitude
            .sqrt()
            .clamp(
                0.0,
                1.0,
            )
            * 0.5
    } else {
        if maximum <= 1.0 {
            return 1.0;
        }

        let ratio =
            magnitude.ln()
                / maximum.ln();

        (0.5 + ratio * 0.5)
            .clamp(
                0.5,
                1.0,
            )
    }
}


fn signed_animation_speed_fraction_to_magnitude(
    fraction: f32,
    maximum: f32,
) -> f32 {
    let fraction =
        fraction.clamp(
            0.0,
            1.0,
        );

    if fraction <= 0.5 {
        let local =
            fraction / 0.5;

        local * local
    } else {
        if maximum <= 1.0 {
            return 1.0;
        }

        let local =
            (fraction - 0.5)
                / 0.5;

        maximum.powf(
            local
        )
    }
}

fn paint_slider(
    ui: &egui::Ui,
    rect: egui::Rect,
    response: egui::Response,
    fraction: f32,
    resolution_scale: f32,
) {
    let track_rect =
        egui::Rect::from_center_size(
            rect.center(),
            egui::vec2(
                rect.width(),
                4.0 * resolution_scale,
            ),
        );

    let widget_visuals =
        if response.dragged() {
            ui.visuals().widgets.active
        } else if response.hovered() {
            ui.visuals().widgets.hovered
        } else {
            ui.visuals().widgets.inactive
        };

    ui.painter().rect_filled(
        track_rect,
        track_rect.height() * 0.5,
        widget_visuals.bg_fill,
    );

    let knob_center =
        egui::pos2(
            egui::lerp(
                rect.left()..=rect.right(),
                fraction.clamp(
                    0.0,
                    1.0,
                ),
            ),
            rect.center().y,
        );

    ui.painter().circle_filled(
        knob_center,
        7.0 * resolution_scale,
        widget_visuals.fg_stroke.color,
    );
}


// ======================== END RENDERING TAB =================

// ============================================================
// TEXTURES TAB
// ============================================================
// Copy/paste replacement boundary for this editor section.
//
// Texture and palette selectors remain compact.  Primitives uses nearly the
// full tab width.  egui's slider_width setting is explicitly overridden here
// because add_sized() alone does not reliably lengthen an egui::Slider.

fn draw_texture_panel(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    texture_required: bool,
    texture: &mut TextureSelection,
    _palette: &mut PaletteSelection,
    primitive_count: &mut u32,
    bulk_edit_baseline: Option<EditorConfiguration>,
    hover_help_message: &mut Option<String>,
) {
    ui.add_enabled_ui(
        texture_required,
        |ui| {
            const PRIMITIVE_VALUES: [u32; 10] = [
                2,
                4,
                8,
                16,
                32,
                64,
                128,
                256,
                512,
                1024,
            ];


            let current_index =
                PRIMITIVE_VALUES
                    .iter()
                    .position(
                        |value| {
                            value
                                == primitive_count
                        }
                    )
                    .unwrap_or(0);


            let mut primitive_index =
                current_index as f32;


            let label_width =
                120.0 * metrics.scale;

            let dropdown_width =
                130.0 * metrics.scale;

            let primitives_label_width =
                58.0 * metrics.scale;

            let primitive_value_width =
                42.0 * metrics.scale;

            let inter_control_gap =
                12.0 * metrics.scale;


            ui.set_width(
                ui.available_width()
            );


            ui.horizontal(
                |ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(
                            label_width,
                            ui.spacing()
                                .interact_size
                                .y,
                        ),
                        egui::Layout::left_to_right(
                            egui::Align::Center
                        ),
                        |ui| {
                            ui.label(
                                crate::manage_localization::runtime_text(
                                    "target.texture"
                                )
                            );
                        },
                    );


                    let texture_response =
                        egui::ComboBox::from_id_source(
                            "editor_texture_selection"
                        )
                        .selected_text(
                            texture.name()
                        )
                        .width(
                            dropdown_width
                        )
                        .show_ui(
                            ui,
                            |ui| {
                                for selection in [
                                    TextureSelection::Bricks,
                                    TextureSelection::Cellular,
                                    TextureSelection::Clouds,
                                    TextureSelection::Eyes,
                                    TextureSelection::Facets,
                                    TextureSelection::Hexagons,
                                    TextureSelection::Marble,
                                    TextureSelection::Mesh,
                                    TextureSelection::Noise,
                                    TextureSelection::Radial,
                                    TextureSelection::Scales,
                                    TextureSelection::Skulls,
                                ] {
                                    ui.selectable_value(
                                        texture,
                                        selection,
                                        selection.name(),
                                    );
                                }
                            },
                        )
                        .response;


                    update_hover_help(
                        &texture_response,
                        hover_help_message,
                        "Select the procedural texture family generated in memory for this shader.",
                    );

                    if bulk_edit_baseline.is_some_and(|baseline| *texture != baseline.texture) {
                        editor_theme::paint_bulk_edit_border(ui, texture_response.rect, metrics.scale);
                    }


                    ui.add_space(
                        inter_control_gap
                    );


                    ui.allocate_ui_with_layout(
                        egui::vec2(
                            primitives_label_width,
                            ui.spacing()
                                .interact_size
                                .y,
                        ),
                        egui::Layout::left_to_right(
                            egui::Align::Center
                        ),
                        |ui| {
                            ui.label(
                                crate::manage_localization::runtime_text("editor.primitives")
                            );
                        },
                    );


                    let primitive_slider_width =
                        (
                            ui.available_width()
                                - primitive_value_width
                                - ui.spacing()
                                    .item_spacing
                                    .x
                        )
                        .max(
                            90.0 * metrics.scale
                        );


                    let primitive_response =
                        ui.allocate_ui_with_layout(
                            egui::vec2(
                                primitive_slider_width,
                                ui.spacing()
                                    .interact_size
                                    .y,
                            ),
                            egui::Layout::left_to_right(
                                egui::Align::Center
                            ),
                            |ui| {
                                ui.spacing_mut()
                                    .slider_width =
                                    primitive_slider_width;


                                ui.add(
                                    egui::Slider::new(
                                        &mut primitive_index,
                                        0.0..=(
                                            PRIMITIVE_VALUES.len()
                                                - 1
                                        ) as f32,
                                    )
                                    .show_value(false),
                                )
                            },
                        )
                        .inner;


                    let selected_index =
                        primitive_index
                            .round()
                            .clamp(
                                0.0,
                                (
                                    PRIMITIVE_VALUES.len()
                                        - 1
                                ) as f32,
                            ) as usize;


                    *primitive_count =
                        PRIMITIVE_VALUES[
                            selected_index
                        ];


                    ui.allocate_ui_with_layout(
                        egui::vec2(
                            primitive_value_width,
                            ui.spacing()
                                .interact_size
                                .y,
                        ),
                        egui::Layout::left_to_right(
                            egui::Align::Center
                        ),
                        |ui| {
                            ui.label(
                                primitive_count
                                    .to_string()
                            );
                        },
                    );


                    update_hover_help(
                        &primitive_response,
                        hover_help_message,
                        crate::manage_localization::runtime_text("editor.set_the_number_of_graphical_elements_used_to_generate_the"),
                    );

                    if bulk_edit_baseline.is_some_and(
                        |baseline| *primitive_count != baseline.primitive_count
                    ) {
                        editor_theme::paint_bulk_edit_border(ui, primitive_response.rect, metrics.scale);
                    }
                },
            );
        },
    );
}

fn ensure_texture_thumbnail(
    context: &egui::Context,
    texture: TextureSelection,
    palette: PaletteSelection,
    primitive_count: u32,
    thumbnail: &mut Option<egui::TextureHandle>,
    thumbnail_key: &mut Option<(TextureSelection, PaletteSelection, u32)>,
    status_message: &mut String,
) {

    let key =
        (
            texture,
            palette,
            primitive_count,
        );


    if *thumbnail_key
        == Some(key)
        && thumbnail.is_some()
    {
        return;
    }


    let specification =
        crate::parse_texture_specification::TextureSpecification {
            family:
                texture.family(),

            requested_primitive_count:
                primitive_count as usize,

            count_was_explicit:
                true,
        };


    match crate::preview_texture_thumbnail::generate(
        &specification,
        palette.palette(),
        TEXTURE_THUMBNAIL_SEED,
        TEXTURE_THUMBNAIL_MAX_SIZE as u32,
    ) {
        Ok(generated) => {
            *thumbnail =
                Some(
                    context.load_texture(
                        "screenshaver_texture_thumbnail",
                        generated.color_image,
                        egui::TextureOptions::LINEAR,
                    )
                );

            *thumbnail_key =
                Some(
                    key
                );
        }

        Err(error) => {
            *thumbnail =
                None;

            *thumbnail_key =
                None;

            *status_message =
                editor_runtime_text_with_values("editor.unable_to_generate_texture_thumbnail", &[format!("{}", error)]);
        }
    }
}


fn draw_texture_thumbnail(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    texture_thumbnail: Option<&egui::TextureHandle>,
) {

    let available_width =
        ui.available_width();


    // Do not use ui.available_height() here.  This thumbnail lives inside a
    // nested horizontal/vertical layout whose child height is content-driven.
    // At this point egui can legitimately report essentially zero remaining
    // height even though the parent Textures tab still has visible room.  The
    // previous experiment therefore collapsed the requested thumbnail to a
    // nearly invisible 1x1 image.
    //
    // The Control Center and tab dimensions are already fixed.  For this
    // sizing experiment, constrain only by the width of this column and by the
    // explicit thumbnail maximum.  The surrounding fixed tab remains the hard
    // vertical boundary.
    let preview_size =
        (
            TEXTURE_THUMBNAIL_MAX_SIZE
                * metrics.scale
        )
        .min(
            available_width
        )
        .max(
            1.0
        );


    let desired_size =
        egui::vec2(
            preview_size,
            preview_size,
        );


    if let Some(texture_thumbnail) =
        texture_thumbnail
    {
        ui.add(
            egui::Image::new(
                texture_thumbnail
            )
            .fit_to_exact_size(
                desired_size
            ),
        );

    } else {
        ui.allocate_ui_with_layout(
            desired_size,
            egui::Layout::centered_and_justified(
                egui::Direction::TopDown
            ),
            |ui| {
                ui.label(
                    crate::manage_localization::runtime_text("editor.texture_preview_unavailable")
                );
            },
        );
    }
}


fn curated_palette_color_button(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    entry: &crate::palettes::CuratedPaletteColor,
    selected: bool,
) -> egui::Response {

    let row_height =
        ui.spacing()
            .interact_size
            .y;


    let desired_size =
        egui::vec2(
            128.0 * metrics.scale,
            row_height,
        );


    let (
        rect,
        response,
    ) =
        ui.allocate_exact_size(
            desired_size,
            egui::Sense::click(),
        );


    if ui.is_rect_visible(
        rect
    ) {
        let visuals =
            ui.style()
                .interact_selectable(
                    &response,
                    selected,
                );


        ui.painter()
            .rect_filled(
                rect,
                visuals.rounding(),
                visuals.bg_fill,
            );


        ui.painter()
            .rect_stroke(
                rect,
                visuals.rounding(),
                visuals.bg_stroke,
                egui::StrokeKind::Inside,
            );


        let swatch_size =
            14.0 * metrics.scale;


        let swatch_rect =
            egui::Rect::from_min_size(
                egui::pos2(
                    rect.left()
                        + 6.0 * metrics.scale,
                    rect.center().y
                        - swatch_size * 0.5,
                ),
                egui::vec2(
                    swatch_size,
                    swatch_size,
                ),
            );


        let color =
            entry.color;


        ui.painter()
            .rect_filled(
                swatch_rect,
                2.0 * metrics.scale,
                egui::Color32::from_rgb(
                    color.red(),
                    color.green(),
                    color.blue(),
                ),
            );


        ui.painter()
            .rect_stroke(
                swatch_rect,
                2.0 * metrics.scale,
                egui::Stroke::new(
                    1.0,
                    ui.visuals()
                        .widgets
                        .noninteractive
                        .fg_stroke
                        .color,
                ),
                egui::StrokeKind::Inside,
            );


        let mut entry_font =
            egui::TextStyle::Button.resolve(
                ui.style()
            );


        entry_font.size =
            (
                entry_font.size - 1.0
            )
            .max(
                1.0
            );


        ui.painter()
            .text(
                egui::pos2(
                    swatch_rect.right()
                        + 7.0 * metrics.scale,
                    rect.center().y,
                ),
                egui::Align2::LEFT_CENTER,
                entry.name,
                entry_font,
                visuals.text_color(),
            );
    }


    response
}


fn draw_standalone_visual_color_picker(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    color: &mut egui::Color32,
    palette: &mut PaletteSelection,
    palette_hex_input: &mut String,
) {
    let active_palette_color =
        palette.palette();


    let active_picker_color =
        egui::Color32::from_rgb(
            active_palette_color.red(),
            active_palette_color.green(),
            active_palette_color.blue(),
        );


    if active_picker_color
        != *color
    {
        *color =
            active_picker_color;
    }


    let mut hsva =
        egui::ecolor::Hsva::from(
            *color
        );


    let hue_width =
        18.0 * metrics.scale;

    let gap =
        8.0 * metrics.scale;


    // Keep the picker inside a predictable horizontal footprint so the
    // Textures tab cannot widen the Control Center window.
    let picker_total_width =
        220.0 * metrics.scale;


    let field_width =
        (
            picker_total_width
                - hue_width
                - gap
        )
        .max(
            140.0 * metrics.scale
        );

    let field_height =
        field_width;


    ui.horizontal(
        |ui| {
            draw_saturation_value_field(
                ui,
                egui::vec2(
                    field_width,
                    field_height,
                ),
                &mut hsva,
            );


            ui.add_space(
                gap
            );


            draw_hue_strip(
                ui,
                egui::vec2(
                    hue_width,
                    field_height,
                ),
                &mut hsva,
            );
        },
    );


    let selected_color =
        egui::Color32::from(
            hsva
        );


    if selected_color
        != *color
    {
        *color =
            selected_color;


        let palette_color =
            crate::palettes::PaletteColor::new(
                selected_color.r(),
                selected_color.g(),
                selected_color.b(),
            );


        *palette =
            PaletteSelection::from_palette(
                palette_color
            );


        *palette_hex_input =
            palette_color.to_hex();
    }


}


fn draw_palette_color_swatch(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    color: egui::Color32,
) {
    let swatch_size =
        egui::vec2(
            72.0 * metrics.scale,
            24.0 * metrics.scale,
        );


    let (
        swatch_rect,
        _swatch_response,
    ) =
        ui.allocate_exact_size(
            swatch_size,
            egui::Sense::hover(),
        );


    ui.painter()
        .rect_filled(
            swatch_rect,
            3.0 * metrics.scale,
            color,
        );


    ui.painter()
        .rect_stroke(
            swatch_rect,
            3.0 * metrics.scale,
            egui::Stroke::new(
                1.0,
                ui.visuals()
                    .widgets
                    .noninteractive
                    .fg_stroke
                    .color,
            ),
            egui::StrokeKind::Inside,
        );
}


fn draw_saturation_value_field(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    hsva: &mut egui::ecolor::Hsva,
) {
    let (
        rect,
        response,
    ) =
        ui.allocate_exact_size(
            size,
            egui::Sense::click_and_drag(),
        );


    let mesh_resolution =
        24_usize;


    if ui.is_rect_visible(
        rect
    ) {
        let mut mesh =
            egui::Mesh::default();


        for y_index in
            0..=mesh_resolution
        {
            let y_fraction =
                y_index as f32
                    / mesh_resolution as f32;

            let value =
                1.0 - y_fraction;


            for x_index in
                0..=mesh_resolution
            {
                let x_fraction =
                    x_index as f32
                        / mesh_resolution as f32;

                let saturation =
                    x_fraction;


                let position =
                    egui::pos2(
                        egui::lerp(
                            rect.x_range(),
                            x_fraction,
                        ),
                        egui::lerp(
                            rect.y_range(),
                            y_fraction,
                        ),
                    );


                let color =
                    egui::Color32::from(
                        egui::ecolor::Hsva::new(
                            hsva.h,
                            saturation,
                            value,
                            1.0,
                        )
                    );


                mesh.vertices.push(
                    egui::epaint::Vertex {
                        pos:
                            position,
                        uv:
                            egui::Pos2::ZERO,
                        color,
                    }
                );
            }
        }


        for y_index in
            0..mesh_resolution
        {
            for x_index in
                0..mesh_resolution
            {
                let row_width =
                    mesh_resolution + 1;

                let top_left =
                    (
                        y_index * row_width
                            + x_index
                    ) as u32;

                let top_right =
                    top_left + 1;

                let bottom_left =
                    top_left
                        + row_width as u32;

                let bottom_right =
                    bottom_left + 1;


                mesh.add_triangle(
                    top_left,
                    top_right,
                    bottom_right,
                );

                mesh.add_triangle(
                    top_left,
                    bottom_right,
                    bottom_left,
                );
            }
        }


        ui.painter()
            .add(
                egui::Shape::mesh(
                    mesh
                )
            );


        ui.painter()
            .rect_stroke(
                rect,
                2.0,
                egui::Stroke::new(
                    1.0,
                    ui.visuals()
                        .widgets
                        .noninteractive
                        .bg_stroke
                        .color,
                ),
                egui::StrokeKind::Inside,
            );


        let marker_position =
            egui::pos2(
                egui::lerp(
                    rect.x_range(),
                    hsva.s,
                ),
                egui::lerp(
                    rect.y_range(),
                    1.0 - hsva.v,
                ),
            );


        ui.painter()
            .circle_stroke(
                marker_position,
                5.0,
                egui::Stroke::new(
                    2.0,
                    if hsva.v > 0.55 {
                        egui::Color32::BLACK
                    } else {
                        egui::Color32::WHITE
                    },
                ),
            );
    }


    if response.dragged()
        || response.clicked()
    {
        if let Some(pointer) =
            response.interact_pointer_pos()
        {
            hsva.s =
                (
                    (
                        pointer.x
                            - rect.left()
                    )
                        / rect.width()
                )
                .clamp(
                    0.0,
                    1.0,
                );

            hsva.v =
                (
                    1.0
                        - (
                            (
                                pointer.y
                                    - rect.top()
                            )
                                / rect.height()
                        )
                )
                .clamp(
                    0.0,
                    1.0,
                );
        }
    }
}


fn draw_hue_strip(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    hsva: &mut egui::ecolor::Hsva,
) {
    let (
        rect,
        response,
    ) =
        ui.allocate_exact_size(
            size,
            egui::Sense::click_and_drag(),
        );


    if ui.is_rect_visible(
        rect
    ) {
        let segments =
            36_usize;


        for index in
            0..segments
        {
            let top_fraction =
                index as f32
                    / segments as f32;

            let bottom_fraction =
                (
                    index + 1
                ) as f32
                    / segments as f32;


            let segment_rect =
                egui::Rect::from_min_max(
                    egui::pos2(
                        rect.left(),
                        egui::lerp(
                            rect.y_range(),
                            top_fraction,
                        ),
                    ),
                    egui::pos2(
                        rect.right(),
                        egui::lerp(
                            rect.y_range(),
                            bottom_fraction,
                        ),
                    ),
                );


            let color =
                egui::Color32::from(
                    egui::ecolor::Hsva::new(
                        top_fraction,
                        1.0,
                        1.0,
                        1.0,
                    )
                );


            ui.painter()
                .rect_filled(
                    segment_rect,
                    0.0,
                    color,
                );
        }


        ui.painter()
            .rect_stroke(
                rect,
                2.0,
                egui::Stroke::new(
                    1.0,
                    ui.visuals()
                        .widgets
                        .noninteractive
                        .bg_stroke
                        .color,
                ),
                egui::StrokeKind::Inside,
            );


        let marker_y =
            egui::lerp(
                rect.y_range(),
                hsva.h,
            );


        ui.painter()
            .line_segment(
                [
                    egui::pos2(
                        rect.left() - 3.0,
                        marker_y,
                    ),
                    egui::pos2(
                        rect.right() + 3.0,
                        marker_y,
                    ),
                ],
                egui::Stroke::new(
                    2.0,
                    ui.visuals()
                        .widgets
                        .active
                        .fg_stroke
                        .color,
                ),
            );
    }


    if response.dragged()
        || response.clicked()
    {
        if let Some(pointer) =
            response.interact_pointer_pos()
        {
            hsva.h =
                (
                    (
                        pointer.y
                            - rect.top()
                    )
                        / rect.height()
                )
                .clamp(
                    0.0,
                    1.0,
                );
        }
    }
}


// Texture-tab curated palette selector and authoritative hexadecimal field.

fn draw_color_picker_placeholder(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    palette: &mut PaletteSelection,
    palette_hex_input: &mut String,
    color_picker_preview: &mut egui::Color32,
    texture_thumbnail: Option<&egui::TextureHandle>,
    hover_help_message: &mut Option<String>,
) {
    let label_width =
        120.0 * metrics.scale;

    let dropdown_width =
        130.0 * metrics.scale;


    ui.set_width(
        ui.available_width()
    );


    ui.horizontal(
        |ui| {
            ui.vertical(
                |ui| {
                    ui.horizontal(
                        |ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(
                                    label_width,
                                    ui.spacing()
                                        .interact_size
                                        .y,
                                ),
                                egui::Layout::left_to_right(
                                    egui::Align::Center
                                ),
                                |ui| {
                                    ui.label(
                                        crate::manage_localization::runtime_text("editor.palette_color")
                                    );
                                },
                            );


            let selected_curated_color =
                crate::palettes::curated_color_for_palette(
                    palette.palette()
                );


            let curated_selected_text =
                selected_curated_color
                    .map(
                        |entry| {
                            entry.name.to_string()
                        }
                    )
                    .unwrap_or(
                        crate::manage_localization::runtime_text("editor.custom_color")
                    );


            let curated_button_response =
                ui.add_sized(
                    [
                        dropdown_width,
                        ui.spacing()
                            .interact_size
                            .y,
                    ],
                    egui::Button::new(
                        curated_selected_text
                    ),
                );


            let popup_id =
                egui::Popup::default_response_id(
                    &curated_button_response
                );


            let _ =
                egui::Popup::menu(
                    &curated_button_response
                )
                .id(
                    popup_id
                )
                .align(
                    egui::RectAlign::BOTTOM_START
                )
                .align_alternatives(
                    &[]
                )
                .width(
                    dropdown_width
                )
                .show(
                    |ui| {
                        ui.spacing_mut()
                            .item_spacing
                            .y =
                            0.0;


                        egui::ScrollArea::vertical()
                            .max_height(
                                235.0 * metrics.scale
                            )
                            .show(
                                ui,
                                |ui| {
                                    for family in [
                                        crate::palettes::CuratedColorFamily::Red,
                                        crate::palettes::CuratedColorFamily::Orange,
                                        crate::palettes::CuratedColorFamily::Yellow,
                                        crate::palettes::CuratedColorFamily::Green,
                                        crate::palettes::CuratedColorFamily::Blue,
                                        crate::palettes::CuratedColorFamily::Indigo,
                                        crate::palettes::CuratedColorFamily::Violet,
                                        crate::palettes::CuratedColorFamily::Grayscale,
                                    ] {
                                        for entry in
                                            crate::palettes::curated_colors_for_family(
                                                family
                                            )
                                        {
                                            let selected =
                                                entry.color
                                                    == palette.palette();


                                            let response =
                                                curated_palette_color_button(
                                                    ui,
                                                    metrics,
                                                    entry,
                                                    selected,
                                                );


                                            if response.clicked() {
                                                *palette =
                                                    PaletteSelection::from_palette(
                                                        entry.color
                                                    );

                                                *palette_hex_input =
                                                    entry.color.to_hex();

                                                egui::Popup::close_id(
                                                    ui.ctx(),
                                                    popup_id,
                                                );
                                            }
                                        }
                                    }
                                },
                            );
                    },
                );


            let curated_response =
                curated_button_response;


            update_hover_help(
                &curated_response,
                hover_help_message,
                crate::manage_localization::runtime_text("editor.choose_a_curated_palette_color_the_selected_color_is_written"),
            );
                        },
                    );


                    ui.add_space(
                        8.0 * metrics.scale
                    );


                    draw_texture_thumbnail(
                        ui,
                        metrics,
                        texture_thumbnail,
                    );
                },
            );

            ui.vertical(
                |ui| {
                    let hex_response =
                        ui.add(
                            egui::TextEdit::singleline(
                                palette_hex_input
                            )
                            .desired_width(
                                74.0 * metrics.scale
                            )
                            .hint_text(
                                "#rrggbb"
                            ),
                        );

                    update_hover_help(
                        &hex_response,
                        hover_help_message,
                        crate::manage_localization::runtime_text("editor.enter_a_palette_color_using_six_digit_hexadecimal_notation_rrggbb"),
                    );

                    if hex_response.changed() {
                        // Do not reject intermediate text while the user is typing.
                        // As soon as the field contains a valid #rrggbb value, make
                        // that color authoritative and allow the live shader preview
                        // to regenerate its texture immediately.
                        if let Ok(color) =
                            crate::palettes::PaletteColor::parse_hex(
                                palette_hex_input
                            )
                        {
                            *palette =
                                PaletteSelection::from_palette(
                                    color
                                );
                        }
                    }

                    if hex_response.lost_focus() {
                        match crate::palettes::PaletteColor::parse_hex(
                            palette_hex_input
                        ) {
                            Ok(color) => {
                                *palette =
                                    PaletteSelection::from_palette(
                                        color
                                    );

                                *palette_hex_input =
                                    color.to_hex();
                            }

                            Err(_) => {
                                // Never leave an invalid string displayed as though it
                                // were the active palette.  Revert to the last valid
                                // palette value when editing finishes.
                                *palette_hex_input =
                                    palette.name();
                            }
                        }
                    }


                    ui.add_space(
                        6.0 * metrics.scale
                    );


                    draw_palette_color_swatch(
                        ui,
                        metrics,
                        *color_picker_preview,
                    );
                },
            );


            ui.allocate_ui_with_layout(
                egui::vec2(
                    220.0 * metrics.scale,
                    ui.available_height(),
                ),
                egui::Layout::top_down(
                    egui::Align::LEFT
                ),
                |ui| {
                    draw_standalone_visual_color_picker(
                        ui,
                        metrics,
                        color_picker_preview,
                        palette,
                        palette_hex_input,
                    );
                },
            );
        },
    );
}


// ======================== END TEXTURES TAB ==================

// ============================================================
// POST-PROCESSING TAB
// ============================================================
// Copy/paste replacement boundary for this editor section.

fn draw_bulk_boolean_selector(
    ui: &mut egui::Ui,
    id_source: &'static str,
    selection: &mut BulkBooleanSelection,
    metrics: EditorMetrics,
) -> egui::Response {
    egui::ComboBox::from_id_source(id_source)
        .selected_text(selection.display_name())
        .width(metrics.dropdown_width)
        .show_ui(
            ui,
            |ui| {
                ui.selectable_value(
                    selection,
                    BulkBooleanSelection::Unchanged,
                    crate::manage_localization::runtime_text("post.common.unchanged"),
                );
                ui.selectable_value(
                    selection,
                    BulkBooleanSelection::True,
                    crate::manage_localization::runtime_text("qbe.boolean.true"),
                );
                ui.selectable_value(
                    selection,
                    BulkBooleanSelection::False,
                    crate::manage_localization::runtime_text("qbe.boolean.false"),
                );
            },
        )
        .response
}


#[allow(clippy::too_many_arguments)]




// ============================================================
// CONFIGURATION TAB
// ============================================================
// The live Configuration UI is implemented in nested_tabs.rs and invoked
// directly from the EditorTab::Config branch above.

// ==================== END POST-PROCESSING TAB ===============

// ------------------------------------------------------------
// LEGACY / SHARED SUPPORT
// ------------------------------------------------------------
// Retained for compatibility while the multi-tabbed editor settles.
// These helpers are not part of the tab replacement blocks above.

fn draw_policy_target_panel(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    policy_target: Option<PolicyTarget>,
    configuration_changed: bool,
    screensaver_target_available: bool,
    wallpaper_target_available: bool,
    screensaver_target_session_restricted: bool,
    wallpaper_target_session_restricted: bool,
    policy_target_change_requested: &mut Option<PolicyTarget>,
    status_message: &mut String,
    hover_help_message: &mut Option<String>,
) {
    editor_theme::panel_frame(
        ui,
        metrics,
    )
    .show(
        ui,
        |ui| {
            editor_theme::section_heading(
                ui,
                &crate::manage_localization::runtime_text("editor.policy_target_2"),
            );

            ui.add_space(
                metrics.row_gap
            );

            let screensaver_response =
                ui.add_enabled(
                    screensaver_target_available,
                    egui::RadioButton::new(
                        policy_target
                            == Some(
                                PolicyTarget::Screensaver
                            ),
                        crate::manage_localization::runtime_text("target.screensaver"),
                    ),
                );

            update_hover_help(
                &screensaver_response,
                hover_help_message,
                if screensaver_target_available {
                    crate::manage_localization::runtime_text("editor.load_or_create_the_policy_used_for_screensaver_rendering")
                } else if screensaver_target_session_restricted {
                    crate::manage_localization::runtime_text("editor.this_editing_session_was_opened_for_the_active_wallpaper_only")
                } else {
                    crate::manage_localization::runtime_text("editor.this_shader_is_unavailable_for_screensaver_use_because_it_does")
                },
            );

            if screensaver_response.clicked()
                && policy_target
                    != Some(
                        PolicyTarget::Screensaver
                    )
            {
                if configuration_changed
                    && policy_target.is_some()
                {
                    *status_message =
                        crate::manage_localization::runtime_text("editor.save_or_cancel_the_current_changes_before_switching_policy_targets")
                            .to_string();
                } else {
                    *policy_target_change_requested =
                        Some(
                            PolicyTarget::Screensaver
                        );
                }
            }

            let wallpaper_response =
                ui.add_enabled(
                    wallpaper_target_available,
                    egui::RadioButton::new(
                        policy_target
                            == Some(
                                PolicyTarget::Wallpaper
                            ),
                        crate::manage_localization::runtime_text("target.wallpaper"),
                    ),
                );

            update_hover_help(
                &wallpaper_response,
                hover_help_message,
                if wallpaper_target_available {
                    crate::manage_localization::runtime_text("editor.load_or_create_the_policy_used_for_wallpaper_rendering")
                } else if wallpaper_target_session_restricted {
                    crate::manage_localization::runtime_text("editor.this_editing_session_was_opened_for_the_active_screensaver_only")
                } else {
                    crate::manage_localization::runtime_text("editor.this_shader_is_unavailable_for_wallpaper_use_because_it_does")
                },
            );

            if wallpaper_response.clicked()
                && policy_target
                    != Some(
                        PolicyTarget::Wallpaper
                    )
            {
                if configuration_changed
                    && policy_target.is_some()
                {
                    *status_message =
                        crate::manage_localization::runtime_text("editor.save_or_cancel_the_current_changes_before_switching_policy_targets")
                            .to_string();
                } else {
                    *policy_target_change_requested =
                        Some(
                            PolicyTarget::Wallpaper
                        );
                }
            }
        },
    );
}


#[allow(clippy::too_many_arguments)]
fn draw_policy_actions_panel(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    can_save: bool,
    can_cancel: bool,
    can_delete_shader: bool,
    save_requested: &mut bool,
    cancel_requested: &mut bool,
    delete_requested: &mut bool,
    displayed_fps: &mut u32,
    displayed_animation_speed: &mut f32,
    displayed_render_scale: &mut f32,
    policy_target: &mut Option<PolicyTarget>,
    texture: &mut TextureSelection,
    palette: &mut PaletteSelection,
    primitive_count: &mut u32,
    anti_aliasing: &mut AntiAliasingSelection,
    dithering: &mut DitheringSelection,
    color_precision: &mut ColorPrecisionSelection,
    baseline_configuration: EditorConfiguration,
    fps_drag_state: &mut Option<SliderDragState>,
    animation_speed_drag_state: &mut Option<SliderDragState>,
    render_scale_drag_state: &mut Option<SliderDragState>,
    status_message: &mut String,
    hover_help_message: &mut Option<String>,
) {
    editor_theme::panel_frame(
        ui,
        metrics,
    )
    .show(
        ui,
        |ui| {
            editor_theme::section_heading(
                ui,
                &crate::manage_localization::runtime_text("editor.policy_actions"),
            );

            ui.add_space(
                metrics.row_gap
            );

            let save_response =
                ui.add_enabled(
                    can_save,
                    egui::Button::new(
                        crate::manage_localization::runtime_text("editor.save_policy")
                    )
                    .min_size(
                        egui::vec2(
                            metrics.action_button_width,
                            0.0,
                        )
                    )
                    .fill(
                        egui::Color32::from_rgb(
                            30,
                            100,
                            180,
                        )
                    ),
                );

            update_hover_help(
                &save_response,
                hover_help_message,
                crate::manage_localization::runtime_text("editor.save_the_current_per_shader_policy_after_all_mandatory_information"),
            );

            if save_response.clicked() {
                *save_requested =
                    true;

                *status_message =
                    crate::manage_localization::runtime_text("editor.saving_policy")
                        .to_string();
            }

            let cancel_response =
                ui.add_enabled(
                    can_cancel,
                    egui::Button::new(
                        crate::manage_localization::runtime_text("common.cancel")
                    )
                    .min_size(
                        egui::vec2(
                            metrics.action_button_width,
                            0.0,
                        )
                    ),
                );

            update_hover_help(
                &cancel_response,
                hover_help_message,
                crate::manage_localization::runtime_text("editor.discard_changes_made_during_this_editor_session"),
            );

            if cancel_response.clicked() {
                *cancel_requested =
                    true;

                *displayed_fps =
                    baseline_configuration.fps;
                *displayed_animation_speed =
                    baseline_configuration.animation_speed;
                *displayed_render_scale =
                    baseline_configuration.render_scale;
                *policy_target =
                    baseline_configuration.policy_target;
                *texture =
                    baseline_configuration.texture;
                *palette =
                    baseline_configuration.palette;
                *primitive_count =
                    baseline_configuration.primitive_count;
                *anti_aliasing =
                    baseline_configuration.anti_aliasing;
                *dithering =
                    baseline_configuration.dithering;
                *color_precision =
                    baseline_configuration.color_precision;
                *fps_drag_state =
                    None;
                *animation_speed_drag_state =
                    None;
                *render_scale_drag_state =
                    None;
                *status_message =
                    crate::manage_localization::runtime_text("editor.changes_canceled")
                        .to_string();
            }

            let delete_response =
                ui.add_enabled(
                    can_delete_shader,
                    egui::Button::new(
                        "Delete Shader"
                    )
                    .min_size(
                        egui::vec2(
                            metrics.action_button_width,
                            0.0,
                        )
                    )
                    .fill(
                        egui::Color32::from_rgb(
                            150,
                            40,
                            40,
                        )
                    ),
                );

            update_hover_help(
                &delete_response,
                hover_help_message,
                crate::manage_localization::runtime_text("editor.permanently_remove_the_shader_file_after_confirmation"),
            );

            if delete_response.clicked() {
                *delete_requested =
                    true;

                *status_message =
                    "Delete Shader is not implemented"
                        .to_string();
            }
        },
    );
}


fn draw_about_panel(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
) {
    editor_theme::panel_frame(
        ui,
        metrics,
    )
    .show(
        ui,
        |ui| {
            editor_theme::section_heading(
                ui,
                &crate::manage_localization::runtime_text("editor.about_shader_policies"),
            );

            ui.add_space(
                metrics.row_gap
            );

            ui.label(
                crate::manage_localization::runtime_text("editor.a_shader_policy_determines_how_the_selected_shader_is_rendered")
            );
        },
    );
}


fn draw_status_panel(
    ui: &mut egui::Ui,
    metrics: EditorMetrics,
    message: &str,
    configuration_changed: bool,
) {
    editor_theme::panel_frame(
        ui,
        metrics,
    )
    .show(
        ui,
        |ui| {
            ui.set_min_height(
                metrics.status_height
            );

            ui.horizontal(
                |ui| {
                    ui.label(
                        message
                    );

                    ui.with_layout(
                        egui::Layout::right_to_left(
                            egui::Align::Center
                        ),
                        |ui| {
                            ui.label(
                                if configuration_changed {
                                    crate::manage_localization::runtime_text("editor.policy_unsaved_changes")
                                } else {
                                    crate::manage_localization::runtime_text("editor.policy_unchanged")
                                }
                            );
                        },
                    );
                },
            );
        },
    );
}




fn egui_pointer_button(
    button: MouseButton,
) -> Option<egui::PointerButton> {

    match button {
        MouseButton::Left => {
            Some(
                egui::PointerButton::Primary
            )
        }

        MouseButton::Right => {
            Some(
                egui::PointerButton::Secondary
            )
        }

        MouseButton::Middle => {
            Some(
                egui::PointerButton::Middle
            )
        }

        _ => {
            None
        }
    }
}




/// Shared font configuration for both egui editors.
pub(crate) fn configure_editor_fonts(context: &egui::Context, diagnostic: &str) {
    // Keep egui's built-in fonts first. Select additional faces by actual
    // catalog glyph coverage, not just Fontconfig's language preference.
    let mut fonts = egui::FontDefinitions::default();
    let mut bundled_ui_fonts: [(&str, &[u8]); 3] = [
        ("screenshaver-japanese-ui", include_bytes!("../assets/fonts/ScreenshaverJapaneseUI-Regular.otf")),
        ("screenshaver-traditional-chinese-ui", include_bytes!("../assets/fonts/ScreenshaverTraditionalChineseUI-Regular.otf")),
        ("screenshaver-hindi-ui", include_bytes!("../assets/fonts/ScreenshaverHindiUI-Regular.ttf")),
    ];
    if crate::manage_localization::runtime_locale().eq_ignore_ascii_case("zh-TW") {
        bundled_ui_fonts.swap(0, 1);
    }
    for (name, bytes) in bundled_ui_fonts {
        fonts.font_data.insert(name.to_owned(), egui::FontData::from_static(bytes).into());
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push(name.to_owned());
        }
    }
    let mut seen = std::collections::HashSet::<(String, u32)>::new();
    let mut covered = std::collections::HashSet::<u32>::new();
    for &(code, _, native, _, _) in crate::database_factory::FACTORY_LYRIC_LANGUAGES {
        let language = match code {
            "zh-Hans" => "zh-cn",
            "zh-Hant" => "zh-tw",
            other => other,
        };
        let mut required: Vec<u32> = native.chars()
            .filter(|c| !c.is_ascii() && !c.is_whitespace() && !c.is_control())
            .map(|c| c as u32).collect();
        required.sort_unstable();
        required.dedup();
        required.retain(|c| !covered.contains(c));
        if required.is_empty() { continue; }
        let charset = required.iter().map(|c| format!("{c:x}"))
            .collect::<Vec<_>>().join(" ");
        let pattern = format!("sans-serif:lang={language}:charset={charset}");
        let output = match std::process::Command::new("fc-match")
            .args(["-s", "-f", "%{file}\t%{index}\t%{charset}\n", &pattern]).output() {
            Ok(output) if output.status.success() => output,
            Ok(output) => {
                eprintln!("[{diagnostic} FONT] Fontconfig failed for {code}: {}", String::from_utf8_lossy(&output.stderr));
                continue;
            }
            Err(error) => {
                eprintln!("[{diagnostic} FONT] Unable to run fc-match for {code}: {error}");
                continue;
            }
        };
        let result = String::from_utf8_lossy(&output.stdout);
        for line in result.lines() {
            let mut fields = line.splitn(3, '\t');
            let (Some(path), Some(index), Some(charset)) = (fields.next(), fields.next(), fields.next()) else { continue; };
            let Ok(index) = index.parse::<u32>() else { continue; };
            // Named variable-font instances encode extra bits in the index;
            // egui expects the actual collection face index.
            let index = index & 0xffff;
            let ranges: Vec<(u32, u32)> = charset.split_whitespace().filter_map(|range| {
                let (lo, hi) = range.split_once('-').unwrap_or((range, range));
                Some((u32::from_str_radix(lo, 16).ok()?, u32::from_str_radix(hi, 16).ok()?))
            }).collect();
            let contains = |c: u32| ranges.iter().any(|&(lo, hi)| lo <= c && c <= hi);
            if !required.iter().any(|&c| contains(c)) { continue; }
            if !seen.contains(&(path.to_owned(), index)) {
                let bytes = match std::fs::read(path) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        eprintln!("[{diagnostic} FONT] Cannot read {path}: {error}");
                        continue;
                    }
                };
                // Only register sfnt fonts/collections, not bitmap fonts.
                if ![b"\x00\x01\x00\x00", b"OTTO", b"ttcf", b"true"].iter().any(|magic| bytes.starts_with(*magic)) {
                    continue;
                }
                let name = format!("screenshaver-fallback-{}", seen.len());
                let mut data = egui::FontData::from_owned(bytes);
                data.index = index;
                fonts.font_data.insert(name.clone(), data.into());
                for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                    fonts.families.entry(family).or_default().push(name.clone());
                }
                seen.insert((path.to_owned(), index));
                eprintln!("[{diagnostic} FONT] Registered {code}: {path} face={index}");
            }
            // Only catalog codepoints are needed for cross-language reuse.
            for &(_, _, label, _, _) in crate::database_factory::FACTORY_LYRIC_LANGUAGES {
                covered.extend(label.chars().map(|c| c as u32).filter(|&c| contains(c)));
            }
            required.retain(|c| !covered.contains(c));
            if required.is_empty() { break; }
        }
        if !required.is_empty() {
            eprintln!("[{diagnostic} FONT] Missing catalog glyphs for {code}: {:?}", required.iter().map(|c| format!("U+{c:04X}")).collect::<Vec<_>>());
        }
    }
    context.set_fonts(fonts);
}
