//! Application-level configuration persistence for the Screenshaver Control Center.
//!
//! Runtime display-mode state and inherited rendering defaults are stored in
//! screenshaver.db. The TOML file retains only startup/recovery settings that must
//! remain manually editable even when database-backed configuration is unavailable.

use std::fs;
use std::path::Path;

use toml_edit::{
    value,
    DocumentMut,
    Item,
    Table,
};


//
// ------------------------------------------------------------
// Public configuration structure
// ------------------------------------------------------------
//

#[derive(Debug, Clone)]
pub struct ConfigurationUpdates {

    // Screensaver settings.
    pub screensaver_enabled: bool,

    pub subtitles: bool,

    /// Complete Screenshaver mode string as stored in screenshaver.toml.
    ///
    /// Examples:
    ///     random:60
    ///     ordered:10
    ///     single:<policy_id> (internal runtime representation only)
    pub screensaver_mode:
        String,

    /// Screensaver idle timeout represented as a duration string for the UI.
    /// Persistence authority is target_defaults.idle_timeout_value + idle_timeout_unit.
    pub idle_timeout:
        String,

    /// None means "random".
    pub screensaver_global_texture:
        Option<
            crate::parse_texture_specification::TextureSpecification
        >,

    /// None means "random".
    pub screensaver_global_palette:
        Option<
            crate::palettes::PaletteColor
        >,


    // Wallpaper settings.
    pub wallpaper_enabled: bool,

    // Independent Windowshader startup toggle (TOML, not SQLite).
    pub windowshader_enabled: bool,

    pub mymemory_email: String,

    pub notifications: bool,

    /// Canonical Wallpaper runtime-mode string backed by runtime_targets.
    pub wallpaper_mode:
        String,

    /// Independent Windowshader runtime mode in schema v004.
    pub windowshader_mode: String,

    /// None means "random".
    pub wallpaper_global_texture:
        Option<
            crate::parse_texture_specification::TextureSpecification
        >,

    /// None means "random".
    pub wallpaper_global_palette:
        Option<
            crate::palettes::PaletteColor
        >,
}


impl ConfigurationUpdates {

    /// Build the legacy configuration-save snapshot from the already-loaded
    /// runtime configuration.
    ///
    /// Database-backed application/target defaults are persisted through
    /// AppDefaults and TargetDefaults. This structure remains responsible for
    /// the retained TOML enable flags and runtime-target mode strings used by
    /// save_configuration().
    pub fn from_config(
        config: &crate::load_config::Config,
    ) -> Self {

        Self {
            screensaver_enabled:
                config.screensaver_enabled,

            subtitles:
                config.subtitles,

            screensaver_mode:
                config.mode.clone(),

            idle_timeout:
                config.idle_timeout.clone(),

            screensaver_global_texture:
                config
                    .texture_policy
                    .global_texture
                    .clone(),

            screensaver_global_palette:
                config
                    .texture_policy
                    .global_palette
                    .clone(),

            wallpaper_enabled:
                config.wallpaper_enabled,

            windowshader_enabled:
                config.windowshader_enabled,

            mymemory_email: config.mymemory_email.clone().unwrap_or_default(),

            notifications:
                config.wallpaper.notifications,

            wallpaper_mode:
                config.wallpaper_mode.clone(),

            windowshader_mode: config.windowshader_mode.clone(),

            wallpaper_global_texture:
                config
                    .wallpaper_texture_policy
                    .global_texture
                    .clone(),

            wallpaper_global_palette:
                config
                    .wallpaper_texture_policy
                    .global_palette
                    .clone(),
        }
    }
}


//
// ------------------------------------------------------------
// Database-backed application / target defaults
// ------------------------------------------------------------
//

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallpaperDisplayFormat {
    FullScreen,
    Windowed,
}


impl WallpaperDisplayFormat {
    pub const fn database_value(
        self,
    ) -> &'static str {
        match self {
            Self::FullScreen => "full_screen",
            Self::Windowed => "windowed",
        }
    }


    pub fn parse_database_value(
        value: &str,
    ) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "full_screen" => Ok(Self::FullScreen),
            "windowed" => Ok(Self::Windowed),
            other => Err(
                format!(
                    "Unsupported wallpaper display format '{}'; expected 'full_screen' or 'windowed'",
                    other,
                )
            ),
        }
    }
}


#[derive(Debug, Clone)]
pub struct AppDefaults {
    pub show_splash: bool,
    pub screensaver_subtitles: bool,
    pub subtitle_placement: String,
    pub wallpaper_notifications: bool,
    pub lyrics_enabled: bool,
    pub translate_lyrics: Option<String>,
    pub show_original_lyrics: bool,
    pub rendered_fps: i64,
    pub anti_aliasing: String,
    pub dithering: String,
    pub color_precision: String,
    pub render_scale: f64,
}


#[derive(Debug, Clone)]
pub struct CuratedPaletteChoice {
    pub color_hex: String,
    pub description: String,
}


#[derive(Debug, Clone)]
pub struct TargetDefaults {
    pub target: String,
    pub idle_timeout_value: Option<i64>,
    pub idle_timeout_unit: Option<String>,
    pub animation_speed: f64,
    pub texture_mode: String,
    pub texture_family: Option<String>,
    pub texture_primitives: i64,
    pub palette_mode: String,
    pub palette_color: Option<String>,
}


pub fn load_app_defaults() -> Result<AppDefaults, String> {
    let connection =
        crate::open_database::open()
            .map_err(
                |error| {
                    format!(
                        "Unable to open database while loading application defaults: {}",
                        error,
                    )
                }
            )?;

    connection
        .query_row(
            "SELECT
                 show_splash,
                 screensaver_subtitles,
                 subtitle_placement,
                 wallpaper_notifications,
                 lyrics_enabled,
                 rendered_fps,
                 anti_aliasing,
                 dithering,
                 color_precision,
                 render_scale, translate_lyrics, show_original_lyrics
             FROM app_defaults
             WHERE defaults_id = 1",
            [],
            |row| {
                Ok(
                    AppDefaults {
                         show_splash:
                            row.get::<_, i64>(0)? != 0,
                        screensaver_subtitles:
                             row.get::<_, i64>(1)? != 0,
                        subtitle_placement:
                            row.get(2)?,
                        wallpaper_notifications:
                            row.get::<_, i64>(3)? != 0,
                        lyrics_enabled:
                            row.get::<_, i64>(4)? != 0,
                        rendered_fps:
                            row.get(5)?,
                        anti_aliasing:
                            row.get(6)?,
                        dithering:
                            row.get(7)?,
                        color_precision:
                            row.get(8)?,
                        render_scale:
                            row.get(9)?,
                        translate_lyrics: row.get(10)?,
                        show_original_lyrics: row.get::<_, i64>(11)? != 0,
                    }
                )
            },
        )
        .map_err(
            |error| {
                format!(
                    "Unable to load application defaults: {}",
                    error,
                )
            }
        )
}


pub fn load_texture_choices(
) -> Result<Vec<String>, String> {

    let connection =
        crate::open_database::open()
            .map_err(
                |error| {
                    format!(
                        "Unable to open database while loading texture choices: {}",
                        error,
                    )
                }
            )?;


    let mut statement =
        connection
            .prepare(
                "SELECT texture_name
                 FROM textures
                 ORDER BY lower(texture_name),
                          texture_name"
            )
            .map_err(
                |error| {
                    format!(
                        "Unable to prepare texture-catalog query: {}",
                        error,
                    )
                }
            )?;


    let rows =
        statement
            .query_map(
                [],
                |row| row.get::<_, String>(0),
            )
            .map_err(
                |error| {
                    format!(
                        "Unable to query texture choices: {}",
                        error,
                    )
                }
            )?;


    let mut choices = Vec::new();


    for row in rows {
        choices.push(
            row.map_err(
                |error| {
                    format!(
                        "Unable to decode texture-catalog row: {}",
                        error,
                    )
                }
            )?
        );
    }


    Ok(choices)
}


pub fn load_curated_palette_choices(
) -> Result<Vec<CuratedPaletteChoice>, String> {
    let connection = crate::open_database::open()
        .map_err(|error| format!("Unable to open database while loading curated palette choices: {}", error))?;

    let mut statement = connection.prepare(
        "SELECT color_hex, description FROM curated_palette ORDER BY lower(description), color_hex"
    ).map_err(|error| format!("Unable to prepare curated palette query: {}", error))?;

    let rows = statement.query_map([], |row| {
        Ok(CuratedPaletteChoice {
            color_hex: row.get(0)?,
            description: row.get(1)?,
        })
    }).map_err(|error| format!("Unable to query curated palette choices: {}", error))?;

    let mut choices = Vec::new();
    for row in rows {
        choices.push(row.map_err(|error| format!("Unable to decode curated palette row: {}", error))?);
    }

    Ok(choices)
}


pub fn parse_idle_timeout_duration(
    text: &str,
) -> Result<(i64, String, i64), String> {
    let normalized = text.trim().to_ascii_lowercase();

    if normalized.is_empty() {
        return Err("Idle timeout cannot be empty.".to_string());
    }

    let split_at = normalized
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(normalized.len());

    let (number_text, unit_text) = normalized.split_at(split_at);

    if number_text.is_empty() {
        return Err(format!("Invalid idle timeout '{}'.", text));
    }

    let value = number_text
        .parse::<i64>()
        .map_err(|_| format!("Invalid idle timeout '{}'.", text))?;

    if value <= 0 {
        return Err("Idle timeout must be greater than zero.".to_string());
    }

    let (unit, multiplier) = match unit_text.trim() {
        "s" | "sec" | "secs" | "second" | "seconds" => ("seconds", 1_i64),
        "m" | "min" | "mins" | "minute" | "minutes" => ("minutes", 60_i64),
        "h" | "hr" | "hrs" | "hour" | "hours" => ("hours", 3600_i64),
        "" => ("seconds", 1_i64),
        other => {
            return Err(format!(
                "Invalid idle-timeout unit '{}'; use seconds (s), minutes (m), or hours (h).",
                other,
            ));
        }
    };

    let seconds = value
        .checked_mul(multiplier)
        .ok_or_else(|| "Idle timeout is too large.".to_string())?;

    Ok((value, unit.to_string(), seconds))
}


pub fn reset_screensaver_idle_timeout(
    requested: &str,
    screen_lock_enabled: bool,
) -> Result<(i64, String, bool), String> {
    const SCREEN_LOCK_MIN_IDLE_SECONDS: i64 = 60;

    let (mut value, mut unit, seconds) =
        parse_idle_timeout_duration(requested)?;

    let clamped = screen_lock_enabled
        && seconds < SCREEN_LOCK_MIN_IDLE_SECONDS;

    if clamped {
        value = SCREEN_LOCK_MIN_IDLE_SECONDS;
        unit = "seconds".to_string();
    }

    let connection = crate::open_database::open()
        .map_err(|error| {
            format!(
                "Unable to open database while resetting screensaver idle timeout: {}",
                error,
            )
        })?;

    let changed = connection
        .execute(
            "UPDATE target_defaults
             SET idle_timeout_value = ?1,
                 idle_timeout_unit = ?2
             WHERE target = 'screensaver'",
            rusqlite::params![value, unit],
        )
        .map_err(|error| {
            format!("Unable to reset screensaver idle timeout: {}", error)
        })?;

    if changed != 1 {
        return Err(format!(
            "Unable to reset screensaver idle timeout: expected one row, updated {}",
            changed,
        ));
    }

    Ok((value, unit, clamped))
}


pub fn load_target_defaults(
    target: &str,
) -> Result<TargetDefaults, String> {
    validate_target_name(
        target
    )?;

    let connection =
        crate::open_database::open()
            .map_err(
                |error| {
                    format!(
                        "Unable to open database while loading {} defaults: {}",
                        target,
                        error,
                    )
                }
            )?;

    connection
        .query_row(
            "SELECT
                 target,
                 idle_timeout_value,
                 idle_timeout_unit,
                 animation_speed,
                 texture_mode,
                 texture_family,
                 texture_primitives,
                 palette_mode,
                 palette_color
             FROM target_defaults
             WHERE target = ?1",
            [target],
            |row| {
                Ok(
                    TargetDefaults {
                         target:
                            row.get(0)?,
                        idle_timeout_value:
                            row.get(1)?,
                        idle_timeout_unit:
                            row.get(2)?,
                        animation_speed:
                            row.get(3)?,
                        texture_mode:
                            row.get(4)?,
                        texture_family:
                            row.get(5)?,
                        texture_primitives:
                            row.get(6)?,
                        palette_mode:
                            row.get(7)?,
                        palette_color:
                            row.get(8)?,
                    }
                )
            },
        )
        .map_err(
            |error| {
                format!(
                    "Unable to load {} defaults: {}",
                    target,
                    error,
                )
            }
        )
}


pub fn save_app_defaults(
    defaults: &AppDefaults,
) -> Result<(), String> {
    let connection =
        crate::open_database::open()
            .map_err(
                |error| {
                    format!(
                        "Unable to open database while saving application defaults: {}",
                        error,
                    )
                }
            )?;

    let changed =
        connection
            .execute(
                "UPDATE app_defaults
                 SET show_splash = ?1,
                     screensaver_subtitles = ?2,
                     subtitle_placement = ?3,
                     wallpaper_notifications = ?4,
                     lyrics_enabled = ?5,
                     rendered_fps = ?6,
                     anti_aliasing = ?7,
                     dithering = ?8,
                     color_precision = ?9,
                     render_scale = ?10,
                     translate_lyrics = ?11,
                     show_original_lyrics = ?12
                 WHERE defaults_id = 1",
                rusqlite::params![
                    defaults.show_splash,
                    defaults.screensaver_subtitles,
                    defaults.subtitle_placement,
                    defaults.wallpaper_notifications,
                    defaults.lyrics_enabled,
                    defaults.rendered_fps,
                    defaults.anti_aliasing,
                    defaults.dithering,
                    defaults.color_precision,
                    defaults.render_scale,
                    defaults.translate_lyrics,
                    defaults.show_original_lyrics,
                ],
            )
            .map_err(
                |error| {
                    format!(
                        "Unable to save application defaults: {}",
                        error,
                    )
                }
            )?;

    if changed != 1 {
        return Err(
            format!(
                "Unable to save application defaults: expected one row, updated {}",
                changed,
            )
        );
    }

    Ok(())
}


pub fn save_target_defaults(
    defaults: &TargetDefaults,
) -> Result<(), String> {
    validate_target_name(
        &defaults.target
    )?;

    let connection =
        crate::open_database::open()
            .map_err(
                |error| {
                    format!(
                        "Unable to open database while saving {} defaults: {}",
                        defaults.target,
                        error,
                    )
                }
            )?;

    let changed =
        connection
            .execute(
                "UPDATE target_defaults
                 SET idle_timeout_value = ?1,
                     idle_timeout_unit = ?2,
                     animation_speed = ?3,
                     texture_mode = ?4,
                     texture_family = ?5,
                     texture_primitives = ?6,
                     palette_mode = ?7,
                     palette_color = ?8
                 WHERE target = ?9",
                rusqlite::params![
                    defaults.idle_timeout_value,
                    defaults.idle_timeout_unit,
                    defaults.animation_speed,
                    defaults.texture_mode,
                    defaults.texture_family,
                    defaults.texture_primitives,
                    defaults.palette_mode,
                    defaults.palette_color,
                    defaults.target,
                ],
            )
            .map_err(
                |error| {
                    format!(
                        "Unable to save {} defaults: {}",
                        defaults.target,
                        error,
                    )
                }
            )?;

    if changed != 1 {
        return Err(
            format!(
                "Unable to save {} defaults: expected one row, updated {}",
                defaults.target,
                changed,
            )
        );
    }

    Ok(())
}


fn validate_target_name(
    target: &str,
) -> Result<(), String> {
    if matches!(
        target,
        "screensaver" | "wallpaper" | "windowshader"
    ) {
        Ok(())
    } else {
        Err(
            format!(
                "Unsupported configuration target '{}'",
                target,
            )
        )
    }
}


//
// ------------------------------------------------------------
// Runtime-target database helpers
// ------------------------------------------------------------
//

pub fn load_runtime_mode(
    target: &str,
) -> Result<String, String> {

    validate_target_name(
        target
    )?;


    let connection =
        crate::open_database::open()
            .map_err(
                |error| {
                    format!(
                        "Unable to open database while loading {} runtime mode: {}",
                        target,
                        error,
                    )
                }
            )?;


    let (
        display_mode,
        interval_seconds,
        single_policy_id,
        playlist_id,
    ): (
        String,
        Option<i64>,
        Option<i64>,
        Option<i64>,
    ) =
        connection
            .query_row(
                "SELECT
                     display_mode,
                     interval_seconds,
                     single_policy_id,
                     playlist_id
                 FROM runtime_targets
                 WHERE target = ?1",
                [target],
                |row| {
                    Ok(
                        (
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                        )
                    )
                },
            )
            .map_err(
                |error| {
                    format!(
                        "Unable to load {} runtime target configuration: {}",
                        target,
                        error,
                    )
                }
            )?;


    let interval_seconds =
        interval_seconds
            .map(
                |value| {
                    u64::try_from(
                        value
                    )
                    .map_err(
                        |_| {
                            format!(
                                "Invalid negative {} runtime interval_seconds value {}",
                                target,
                                value,
                            )
                        }
                    )
                }
            )
            .transpose()?;


    match display_mode.as_str() {
        "single" => {
            if let Some(policy_id) =
                single_policy_id
            {
                Ok(
                    format!(
                        "single:{}",
                        policy_id,
                    )
                )
            } else {
                crate::logger::warning(
                    &crate::locate_paths::runtime_log_path(),
                    &format!(
                        "[CONFIG] {} runtime target is Single but has no selected policy; allowing startup so Single-mode recovery can select a random eligible policy without changing the saved configuration",
                        target,
                    ),
                );

                // Preserve Single mode while carrying an intentionally unresolved
                // selector to ShaderManager. The runtime selector treats this as
                // unavailable and performs the normal random Single-mode fallback.
                Ok(
                    "single:".to_string()
                )
            }
        }

        "playlist" => {
            let playlist_id =
                playlist_id
                    .ok_or_else(
                        || {
                            format!(
                                "{} runtime target is Playlist but has no selected playlist",
                                target,
                            )
                        }
                    )?;

            let interval =
                interval_seconds
                    .filter(
                        |value| {
                            *value > 0
                        }
                    )
                    .ok_or_else(
                        || {
                            format!(
                                "{} runtime target Playlist mode has no valid interval",
                                target,
                            )
                        }
                    )?;

            Ok(
                format!(
                    "playlist:{}:{}",
                    playlist_id,
                    interval,
                )
            )
        }

        "random"
        | "ordered" => {
            let interval =
                interval_seconds
                    .filter(
                        |value| {
                            *value > 0
                        }
                    )
                    .ok_or_else(
                        || {
                            format!(
                                "{} runtime target '{}' mode has no valid interval",
                                target,
                                display_mode,
                            )
                        }
                    )?;

            Ok(
                format!(
                    "{}:{}",
                    display_mode,
                    interval,
                )
            )
        }

        other => {
            Err(
                format!(
                    "{} runtime target contains unsupported display mode '{}'",
                    target,
                    other,
                )
            )
        }
    }
}


fn write_runtime_modes(
    screensaver_mode: &str,
    wallpaper_mode: &str,
    windowshader_mode: &str,
) -> Result<(), String> {

    let screensaver =
        parse_runtime_mode(
            "screensaver",
            screensaver_mode,
        )?;

    let wallpaper =
        parse_runtime_mode(
            "wallpaper",
            wallpaper_mode,
        )?;


    let windowshader = parse_runtime_mode("windowshader", windowshader_mode)?;

    let mut connection =
        crate::open_database::open()
            .map_err(
                |error| {
                    format!(
                        "Unable to open database while saving runtime target configuration: {}",
                        error,
                    )
                }
            )?;


    let transaction =
        connection
            .transaction()
            .map_err(
                |error| {
                    format!(
                        "Unable to begin runtime-target configuration transaction: {}",
                        error,
                    )
                }
            )?;


    for runtime in [
        screensaver,
        wallpaper,
        windowshader,
    ] {
        if let Some(policy_id) =
            runtime.single_policy_id
        {
            let matching_count: i64 =
                transaction
                    .query_row(
                        "SELECT COUNT(*)
                         FROM shader_policies
                         WHERE policy_id = ?1
                           AND policy_target = ?2",
                        rusqlite::params![
                            policy_id,
                            runtime.target,
                        ],
                        |row| {
                            row.get(0)
                        },
                    )
                    .map_err(
                        |error| {
                            format!(
                                "Unable to validate selected {} Single policy ID {}: {}",
                                runtime.target,
                                policy_id,
                                error,
                            )
                        }
                    )?;

            if matching_count != 1 {
                return Err(
                    format!(
                        "Selected {} Single policy ID {} does not exist with the required target",
                        runtime.target,
                        policy_id,
                    )
                );
            }
        }


        if let Some(playlist_id) =
            runtime.playlist_id
        {
            let matching_count: i64 =
                transaction
                    .query_row(
                        "SELECT COUNT(*)
                         FROM playlists
                         WHERE playlist_id = ?1",
                        [playlist_id],
                        |row| {
                            row.get(0)
                        },
                    )
                    .map_err(
                        |error| {
                            format!(
                                "Unable to validate selected {} Playlist ID {}: {}",
                                runtime.target,
                                playlist_id,
                                error,
                            )
                        }
                    )?;

            if matching_count != 1 {
                return Err(
                    format!(
                        "Selected {} Playlist ID {} does not exist",
                        runtime.target,
                        playlist_id,
                    )
                );
            }
        }


        let changed =
            transaction
                .execute(
                    "UPDATE runtime_targets
                     SET display_mode = ?1,
                         interval_seconds = ?2,
                         single_policy_id = ?3,
                         playlist_id = ?4
                     WHERE target = ?5",
                    rusqlite::params![
                        runtime.display_mode,
                        runtime.interval_seconds
                            .map(
                                |value| {
                                    i64::try_from(
                                        value
                                    )
                                }
                            )
                            .transpose()
                            .map_err(
                                |_| {
                                    format!(
                                        "{} runtime interval_seconds value is too large for SQLite",
                                        runtime.target,
                                    )
                                }
                            )?,
                        runtime.single_policy_id,
                        runtime.playlist_id,
                        runtime.target,
                    ],
                )
                .map_err(
                    |error| {
                        format!(
                            "Unable to save {} runtime target configuration: {}",
                            runtime.target,
                            error,
                        )
                    }
                )?;

        if changed != 1 {
            return Err(
                format!(
                    "Unable to save {} runtime target configuration: expected one row, updated {}",
                    runtime.target,
                    changed,
                )
            );
        }
    }


    transaction
        .commit()
        .map_err(
            |error| {
                format!(
                    "Unable to commit runtime-target configuration: {}",
                    error,
                )
            }
        )
}


struct ParsedRuntimeMode<'a> {
    target: &'a str,
    display_mode: &'a str,
    interval_seconds: Option<u64>,
    single_policy_id: Option<i64>,
    playlist_id: Option<i64>,
}


fn parse_runtime_mode<'a>(
    target: &'a str,
    mode: &'a str,
) -> Result<ParsedRuntimeMode<'a>, String> {

    let trimmed =
        mode.trim();

    let mut parts =
        trimmed.splitn(
            2,
            ':'
        );

    let display_mode =
        parts
            .next()
            .unwrap_or("")
            .trim();

    let argument =
        parts
            .next()
            .unwrap_or("")
            .trim();


    match display_mode {
        "single" => {
            // A disabled, newly introduced target can legitimately have no
            // policy selected yet. Schema v004 permits this NULL selection.
            let policy_id = if argument.is_empty() {
                None
            } else {
                Some(argument.parse::<i64>().ok().filter(|id| *id > 0)
                    .ok_or_else(|| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.invalid_single"), &[("target", &target.to_string())]))?)
            };

            Ok(ParsedRuntimeMode {
                target,
                display_mode,
                interval_seconds: None,
                single_policy_id: policy_id,
                playlist_id: None,
            })
        }

        "random"
        | "ordered" => {
            let interval_seconds =
                argument
                    .parse::<u64>()
                    .ok()
                    .filter(
                        |value| {
                            *value > 0
                        }
                    )
                    .ok_or_else(
                        || {
                            format!(
                                "{} {} mode requires a positive interval",
                                target,
                                display_mode,
                            )
                        }
                    )?;

            Ok(
                ParsedRuntimeMode {
                    target,
                    display_mode,
                    interval_seconds:
                        Some(interval_seconds),
                    single_policy_id:
                        None,
                    playlist_id:
                        None,
                }
            )
        }

        "playlist" => {
            let mut arguments =
                argument.splitn(
                    2,
                    ':'
                );

            let playlist_id =
                arguments
                    .next()
                    .unwrap_or("")
                    .trim()
                    .parse::<i64>()
                    .ok()
                    .filter(
                        |value| {
                            *value > 0
                        }
                    )
                    .ok_or_else(
                        || {
                            format!(
                                "{} Playlist mode requires a valid playlist selection",
                                target,
                            )
                        }
                    )?;

            let interval_seconds =
                arguments
                    .next()
                    .unwrap_or("")
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .filter(
                        |value| {
                            *value > 0
                        }
                    )
                    .ok_or_else(
                        || {
                            format!(
                                "{} Playlist mode requires a positive interval",
                                target,
                            )
                        }
                    )?;

            Ok(
                ParsedRuntimeMode {
                    target,
                    display_mode,
                    interval_seconds:
                        Some(interval_seconds),
                    single_policy_id:
                        None,
                    playlist_id:
                        Some(playlist_id),
                }
            )
        }

        _ => {
            Err(
                format!(
                    "Unsupported {} display mode '{}'",
                    target,
                    display_mode,
                )
            )
        }
    }
}


//
// ------------------------------------------------------------
// Display-mode helpers
// ------------------------------------------------------------
//

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
)]
pub enum RotationMode {

    Random,

    Ordered,
}


impl RotationMode {

    pub fn name(
        self,
    ) -> &'static str {

        match self {
            Self::Random => {
                "random"
            }

            Self::Ordered => {
                "ordered"
            }
        }
    }
}


/// Build the canonical mode string used by a rotating shader target.
///
/// Examples:
///     format_rotation_mode(RotationMode::Random, 60)  -> "random:60"
///     format_rotation_mode(RotationMode::Ordered, 10) -> "ordered:10"
pub fn format_rotation_mode(
    mode: RotationMode,
    interval_seconds: u64,
) -> Result<String, String> {

    if interval_seconds
        == 0
    {
        return Err(
            "Shader display interval must be greater than zero"
                .to_string()
        );
    }


    Ok(
        format!(
            "{}:{}",
            mode.name(),
            interval_seconds,
        )
    )
}


/// Split an existing rotating mode string into the values needed by the Config
/// tab's "Display" and "Every" controls.
///
/// Single-shader mode intentionally returns None because it does not have a
/// rotation interval.  The caller may preserve the complete mode string until
/// the user explicitly selects Random or Ordered.
pub fn parse_rotation_mode(
    mode: &str,
) -> Result<Option<(RotationMode, u64)>, String> {

    let trimmed =
        mode.trim();


    if trimmed.is_empty() {
        return Err(
            "Shader display mode may not be empty"
                .to_string()
        );
    }


    let mut parts =
        trimmed.splitn(
            2,
            ':'
        );


    let mode_name =
        parts
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();


    let argument =
        parts
            .next()
            .map(
                str::trim
            );


    match mode_name.as_str() {

        "random"
        | "ordered" => {

            let interval_text =
                argument
                    .ok_or_else(
                        || {
                            format!(
                                "Display mode '{}' requires an interval",
                                mode_name,
                            )
                        }
                    )?;


            let interval_seconds =
                interval_text
                    .parse::<u64>()
                    .map_err(
                        |_| {
                            format!(
                                "Invalid interval '{}' in display mode '{}'",
                                interval_text,
                                trimmed,
                            )
                        }
                    )?;


            if interval_seconds
                == 0
            {
                return Err(
                    "Shader display interval must be greater than zero"
                        .to_string()
                );
            }


            let parsed_mode =
                if mode_name
                    == "random"
                {
                    RotationMode::Random
                } else {
                    RotationMode::Ordered
                };


            Ok(
                Some(
                    (
                        parsed_mode,
                        interval_seconds,
                    )
                )
            )
        }


        "single" => {

            let policy_id =
                argument
                    .unwrap_or("")
                    .trim()
                    .parse::<i64>()
                    .ok()
                    .filter(
                        |policy_id| {
                            *policy_id > 0
                        }
                    );


            if policy_id.is_none() {
                return Err(
                    "Single display mode requires a valid policy ID"
                        .to_string()
                );
            }


            Ok(
                None
            )
        }


        "playlist" => {
            let mut arguments =
                argument
                    .unwrap_or("")
                    .splitn(
                        2,
                        ':'
                    );

            let playlist_id =
                arguments
                    .next()
                    .unwrap_or("")
                    .trim()
                    .parse::<i64>()
                    .ok()
                    .filter(
                        |playlist_id| {
                            *playlist_id > 0
                        }
                    );

            let interval_seconds =
                arguments
                    .next()
                    .unwrap_or("")
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .filter(
                        |interval_seconds| {
                            *interval_seconds > 0
                        }
                    );

            if playlist_id.is_none() || interval_seconds.is_none() {
                return Err(
                    "Playlist display mode requires a valid playlist ID and interval"
                        .to_string()
                );
            }

            Ok(
                None
            )
        }


        _ => {
            Err(
                format!(
                    "Unsupported shader display mode '{}'",
                    mode_name,
                )
            )
        }
    }
}


//
// ------------------------------------------------------------
// Public save operation
// ------------------------------------------------------------
//

/// Save the retained TOML enable flags and database-backed runtime modes.
///
/// Runtime display modes are written to runtime_targets. The existing TOML
/// document is then loaded and the three independent target enable flags
/// are changed. All database-backed defaults remain outside this function.
pub fn save_configuration(
    config_path: &Path,
    updates: &ConfigurationUpdates,
) -> Result<(), String> {

    validate_updates(
        updates
    )?;

    // Resolve selections against currently available policies before persisting.
    // The Control Center reloads the saved configuration after this operation,
    // so its displayed selection will match the actual renderer mode.
    let screensaver_mode = validated_save_mode("screensaver", &updates.screensaver_mode)?;
    let wallpaper_mode = validated_save_mode("wallpaper", &updates.wallpaper_mode)?;
    let windowshader_mode = validated_save_mode("windowshader", &updates.windowshader_mode)?;

    write_runtime_modes(
        &screensaver_mode,
        &wallpaper_mode,
        &windowshader_mode,
    )?;

    let mut document =
        load_document(
            config_path
        )?;

    {
        let screensaver =
            section_table_mut(
                &mut document,
                "screensaver",
            )?;

        screensaver["enabled"] =
            value(
                updates.screensaver_enabled
            );

        // Runtime display-mode state belongs to screenshaver.db.
        let _ = screensaver.remove("mode");

        // Database-backed defaults are deliberately not written to TOML.
    }

    {
        let wallpaper =
            section_table_mut(
                &mut document,
                "wallpaper",
            )?;

        wallpaper["enabled"] =
            value(
                updates.wallpaper_enabled
            );

        // Runtime display-mode state belongs to screenshaver.db.
        let _ = wallpaper.remove("mode");

        // Database-backed defaults are deliberately not written to TOML.
    }

    {
        let windowshader = section_table_mut(&mut document, "windowshader")?;
        windowshader["enabled"] = value(updates.windowshader_enabled);
    }

    let email = updates.mymemory_email.trim();
    if !email.is_empty() || document.get("lyrics").is_some() {
        let lyrics = section_table_mut(&mut document, "lyrics")?;
        if email.is_empty() {
            lyrics.remove("mymemory_email");
        } else {
            lyrics["mymemory_email"] = value(email);
        }
    }

    save_document(
        config_path,
        &document,
    )
}


//
// ------------------------------------------------------------
// Validation
// ------------------------------------------------------------
//

fn validate_updates(
    updates: &ConfigurationUpdates,
) -> Result<(), String> {

    validate_mode_string(
        "screensaver.mode",
        &updates.screensaver_mode,
    )?;

    validate_mode_string(
        "wallpaper.mode",
        &updates.wallpaper_mode,
    )?;

    validate_mode_string("windowshader.mode", &updates.windowshader_mode)
}


fn validate_mode_string(
    field_name: &str,
    mode: &str,
) -> Result<(), String> {

    let trimmed =
        mode.trim();


    if trimmed.is_empty() {
        return Err(
            format!(
                "{} may not be empty",
                field_name,
            )
        );
    }


    let mut parts =
        trimmed.splitn(
            2,
            ':'
        );


    let mode_name =
        parts
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();


    let argument =
        parts
            .next()
            .unwrap_or("")
            .trim();


    match mode_name.as_str() {

        "random"
        | "ordered" => {

            if argument.is_empty() {
                return Err(
                    format!(
                        "{} '{}' requires an interval",
                        field_name,
                        mode_name,
                    )
                );
            }


            let interval =
                argument
                    .parse::<u64>()
                    .map_err(
                        |_| {
                            format!(
                                "{} interval '{}' is not a positive integer",
                                field_name,
                                argument,
                            )
                        }
                    )?;


            if interval
                == 0
            {
                return Err(
                    format!(
                        "{} interval must be greater than zero",
                        field_name,
                    )
                );
            }
        }


        "single" => {
            // A disabled target may retain an unselected Single mode.
            // The Control Center validates enabled targets before saving.
            if argument.is_empty() {
                return Ok(());
            }

            let valid_policy_id =
                argument
                    .parse::<i64>()
                    .ok()
                    .is_some_and(
                        |policy_id| {
                            policy_id > 0
                        }
                    );

            if !valid_policy_id {
                return Err(
                    format!(
                        "{} single mode requires a valid policy selection",
                        field_name,
                    )
                );
            }
        }


        "playlist" => {
            let mut arguments =
                argument.splitn(
                    2,
                    ':'
                );

            let valid_playlist_id =
                arguments
                    .next()
                    .unwrap_or("")
                    .trim()
                    .parse::<i64>()
                    .ok()
                    .is_some_and(
                        |playlist_id| {
                            playlist_id > 0
                        }
                    );

            let valid_interval =
                arguments
                    .next()
                    .unwrap_or("")
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .is_some_and(
                        |interval_seconds| {
                            interval_seconds > 0
                        }
                    );

            if !valid_playlist_id || !valid_interval {
                return Err(
                    format!(
                        "{} playlist mode requires a valid playlist selection and positive interval",
                        field_name,
                    )
                );
            }
        }


        _ => {
            return Err(
                format!(
                    "{} contains unsupported mode '{}'; expected single, random, ordered, or playlist",
                    field_name,
                    mode_name,
                )
            );
        }
    }


    Ok(())
}


//
// ------------------------------------------------------------
// TOML document handling
// ------------------------------------------------------------
//

fn load_document(
    path: &Path,
) -> Result<DocumentMut, String> {

    let text =
        fs::read_to_string(
            path
        )
        .map_err(
            |error| {
                format!(
                    "Unable to read configuration file {} ({})",
                    path.display(),
                    error,
                )
            }
        )?;


    text.parse::<DocumentMut>()
        .map_err(
            |error| {
                format!(
                    "Unable to parse configuration file {} ({})",
                    path.display(),
                    error,
                )
            }
        )
}


fn save_document(
    path: &Path,
    document: &DocumentMut,
) -> Result<(), String> {

    fs::write(
        path,
        document.to_string(),
    )
    .map_err(
        |error| {
            format!(
                "Unable to write configuration file {} ({})",
                path.display(),
                error,
            )
        }
    )
}


fn section_table_mut<'a>(
    document: &'a mut DocumentMut,
    section_name: &str,
) -> Result<&'a mut Table, String> {

    if !document.contains_key(
        section_name
    ) {
        let mut table =
            Table::new();


        table.set_implicit(
            false
        );


        document[
            section_name
        ] =
            Item::Table(
                table
            );
    }


    document[
        section_name
    ]
        .as_table_mut()
        .ok_or_else(
            || {
                format!(
                    "[{}] exists but is not a TOML table",
                    section_name,
                )
            }
        )
}


//
// ------------------------------------------------------------
// Full-backup scheduling
// ------------------------------------------------------------
//

#[derive(Debug, Clone)]
pub struct BackupSettings {
    pub automatic_backups: bool,
    pub backup_interval_days: i64,
    pub last_backup: String,
}


pub fn load_backup_settings() -> Result<BackupSettings, String> {
    let connection = crate::open_database::open()
        .map_err(|error| format!("Unable to open database while loading backup settings: {}", error))?;

    connection.query_row(
        "SELECT automatic_backups, backup_interval_days, last_backup
         FROM app_defaults
         WHERE defaults_id = 1",
        [],
        |row| {
            Ok(BackupSettings {
                automatic_backups: row.get::<_, i64>(0)? != 0,
                backup_interval_days: row.get(1)?,
                last_backup: row.get(2)?,
            })
        },
    )
    .map_err(|error| format!("Unable to load backup settings: {}", error))
}


pub fn save_backup_settings(
    automatic_backups: bool,
    backup_interval_days: i64,
) -> Result<(), String> {
    if backup_interval_days < 1 {
        return Err("Backup interval must be at least one day.".to_string());
    }

    let connection = crate::open_database::open()
        .map_err(|error| format!("Unable to open database while saving backup settings: {}", error))?;

    let changed = connection.execute(
        "UPDATE app_defaults
         SET automatic_backups = ?1,
             backup_interval_days = ?2
         WHERE defaults_id = 1",
        rusqlite::params![automatic_backups, backup_interval_days],
    )
    .map_err(|error| format!("Unable to save backup settings: {}", error))?;

    if changed != 1 {
        return Err(format!("Unable to save backup settings: expected one row, updated {}", changed));
    }

    Ok(())
}


pub fn mark_backup_completed() -> Result<String, String> {
    let connection = crate::open_database::open()
        .map_err(|error| format!("Unable to open database while recording backup completion: {}", error))?;

    let timestamp: String = connection.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
        [],
        |row| row.get(0),
    )
    .map_err(|error| format!("Unable to determine backup completion time: {}", error))?;

    let changed = connection.execute(
        "UPDATE app_defaults SET last_backup = ?1 WHERE defaults_id = 1",
        [&timestamp],
    )
    .map_err(|error| format!("Unable to record backup completion time: {}", error))?;

    if changed != 1 {
        return Err(format!("Unable to record backup completion time: expected one row, updated {}", changed));
    }

    Ok(timestamp)
}


pub fn automatic_backup_due() -> Result<bool, String> {
    let connection = crate::open_database::open()
        .map_err(|error| format!("Unable to open database while checking backup schedule: {}", error))?;

    connection.query_row(
        "SELECT CASE
             WHEN automatic_backups = 0 THEN 0
             WHEN datetime('now') >= datetime(last_backup, '+' || backup_interval_days || ' days') THEN 1
             ELSE 0
         END
         FROM app_defaults
         WHERE defaults_id = 1",
        [],
        |row| Ok(row.get::<_, i64>(0)? != 0),
    )
    .map_err(|error| format!("Unable to evaluate automatic backup schedule: {}", error))
}


/// Phase 4B.1: repair invalid saved rendering selections before config hydration.
/// A playlist must contain at least one eligible, available policy for its target.
/// Repairs are atomic across all three independent runtime targets.
pub fn repair_invalid_runtime_modes_at_startup() -> Result<Vec<String>, String> {
    let mut db = crate::open_database::open()
        .map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.open"), &[("error", &e.to_string())]))?;
    let tx = db.transaction()
        .map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.begin"), &[("error", &e.to_string())]))?;
    let repairs = repair_invalid_runtime_modes_in_connection(&tx)?;
    tx.commit().map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.commit"), &[("error", &e.to_string())]))?;
    Ok(repairs)
}

/// Revalidate active runtime selections inside the caller's existing write
/// transaction. Used after policy/playlist changes so cleanup and fallback
/// either commit together or roll back together.
pub(crate) fn repair_invalid_runtime_modes_in_connection(
    db: &rusqlite::Connection,
) -> Result<Vec<String>, String> {
    let mut repairs = Vec::new();

    for target in ["screensaver", "wallpaper", "windowshader"] {
        let (mode, single_id, playlist_id): (String, Option<i64>, Option<i64>) = db.query_row(
            "SELECT display_mode, single_policy_id, playlist_id
             FROM runtime_targets WHERE target = ?1",
            [target],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.read_mode"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;

        let eligible_sql =
            "SELECT COUNT(*) FROM shader_policies p
             JOIN shaders s ON s.shader_id = p.shader_id
             WHERE p.policy_target = ?1
               AND s.file_status NOT IN ('missing', 'unreadable', 'invalid', 'rejected')
               AND (?2 IS NULL OR p.policy_id = ?2)";
        let invalid = match mode.as_str() {
            "playlist" => {
                match playlist_id {
                    Some(id) if id > 0 => {
                        let count: i64 = db.query_row(
                            "SELECT COUNT(*) FROM playlist_members pm
                             JOIN shader_policies p ON p.policy_id = pm.policy_id
                             JOIN shaders s ON s.shader_id = p.shader_id
                             JOIN playlists pl ON pl.playlist_id = pm.playlist_id
                             WHERE pm.playlist_id = ?1 AND p.policy_target = ?2
                               AND s.file_status NOT IN ('missing', 'unreadable', 'invalid', 'rejected')",
                            rusqlite::params![id, target], |r| r.get(0),
                        ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.playlist"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;
                        count == 0
                    }
                    _ => true,
                }
            }
            "single" => {
                match single_id {
                    Some(id) if id > 0 => {
                        let count: i64 = db.query_row(
                            eligible_sql, rusqlite::params![target, id], |r| r.get(0),
                        ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.single"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;
                        count == 0
                    }
                    _ => true,
                }
            }
            "ordered" | "random" => {
                let count: i64 = db.query_row(
                    eligible_sql, rusqlite::params![target, Option::<i64>::None],
                    |r| r.get(0),
                ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.rotation"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;
                count == 0
            }
            other => return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.mode"), &[("target", &target.to_string()), ("mode", &other.to_string())])),
        };
        if !invalid { continue; }

        let fallback_id: i64 = db.query_row(
            "SELECT p.policy_id FROM shader_policies p
             JOIN shaders s ON s.shader_id = p.shader_id
             WHERE p.policy_target = ?1 AND s.filename = 'default.glsl' COLLATE NOCASE
               AND p.policy_name_key = CASE ?1
                   WHEN 'screensaver' THEN 'screensaver default'
                   WHEN 'wallpaper' THEN 'wallpaper default'
                   WHEN 'windowshader' THEN 'windowshader default'
               END
               AND s.file_status NOT IN ('missing', 'unreadable', 'invalid', 'rejected')
             ORDER BY p.policy_id LIMIT 1",
            [target], |r| r.get(0),
        ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.protected"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;

        let changed = db.execute(
            "UPDATE runtime_targets SET display_mode='single', interval_seconds=NULL,
             single_policy_id=?1, playlist_id=NULL WHERE target=?2",
            rusqlite::params![fallback_id, target],
        ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.repair"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;
        if changed != 1 {
            return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.row_count"), &[("target", &target.to_string()), ("count", &changed.to_string())]));
        }
        repairs.push(format!("{}: {} -> single:{} (default.glsl)", target, mode, fallback_id));
    }
    Ok(repairs)
}


/// Validate a Control Center mode selection before writing it. Empty playlists
/// remain legal database objects; they simply cannot be selected for rendering.
fn validated_save_mode(target: &str, requested: &str) -> Result<String, String> {
    let mode = parse_runtime_mode(target, requested)?;
    let db = crate::open_database::open()
        .map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.selection"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;
    let invalid = match mode.display_mode {
        "playlist" => {
            let playlist_id = mode.playlist_id.ok_or_else(||
                crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.playlist_id"), &[("target", &target.to_string())]))?;
            let eligible: i64 = db.query_row(
                "SELECT COUNT(*) FROM playlist_members pm
                 JOIN shader_policies p ON p.policy_id = pm.policy_id
                 JOIN shaders s ON s.shader_id = p.shader_id
                 JOIN playlists pl ON pl.playlist_id = pm.playlist_id
                 WHERE pm.playlist_id = ?1 AND p.policy_target = ?2
                   AND s.file_status NOT IN ('missing', 'unreadable', 'invalid', 'rejected')",
                rusqlite::params![playlist_id, target], |r| r.get(0),
            ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.playlist"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;
            eligible == 0
        }
        "single" => {
            match mode.single_policy_id {
                Some(id) => {
                    let eligible: i64 = db.query_row(
                        "SELECT COUNT(*) FROM shader_policies p
                         JOIN shaders s ON s.shader_id = p.shader_id
                         WHERE p.policy_id = ?1 AND p.policy_target = ?2
                           AND s.file_status NOT IN ('missing', 'unreadable', 'invalid', 'rejected')",
                        rusqlite::params![id, target], |r| r.get(0),
                    ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.single"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;
                    eligible == 0
                }
                None => true,
            }
        }
        "random" | "ordered" => {
            let eligible: i64 = db.query_row(
                "SELECT COUNT(*) FROM shader_policies p
                 JOIN shaders s ON s.shader_id = p.shader_id
                 WHERE p.policy_target = ?1
                   AND s.file_status NOT IN ('missing', 'unreadable', 'invalid', 'rejected')",
                [target], |r| r.get(0),
            ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("runtime.selection.rotation"), &[("target", &target.to_string()), ("error", &e.to_string())]))?;
            eligible == 0
        }
        _ => false,
    };
    if !invalid { return Ok(requested.to_string()); }

    let fallback_id: i64 = db.query_row(
        "SELECT p.policy_id FROM shader_policies p
         JOIN shaders s ON s.shader_id = p.shader_id
         WHERE p.policy_target = ?1 AND s.filename = 'default.glsl' COLLATE NOCASE
               AND p.policy_name_key = CASE ?1
                   WHEN 'screensaver' THEN 'screensaver default'
                   WHEN 'wallpaper' THEN 'wallpaper default'
                   WHEN 'windowshader' THEN 'windowshader default'
               END
           AND s.file_status NOT IN ('missing', 'unreadable', 'invalid', 'rejected')
         ORDER BY p.policy_id LIMIT 1",
        [target], |r| r.get(0),
    ).map_err(|e| format!("Cannot save {} rendering fallback: protected default.glsl policy unavailable: {}", target, e))?;
    let fallback = format!("single:{}", fallback_id);
    crate::logger::warning(
        &crate::locate_paths::runtime_log_path(),
        &format!("[RUNTIME FALLBACK] Control Center {} mode '{}' has no eligible policies; saving '{}' instead", target, requested, fallback),
    );
    Ok(fallback)
}
