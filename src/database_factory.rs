//
// Screenshaver current-version database factory infrastructure.
//
// Factory objects are constructed from the current executable and installed
// resources.  Fresh database initialization and reconstruction migration must
// share these constructors so factory semantics cannot drift between paths.
//

use std::fs;

use rusqlite::{
    params,
    Connection,
};



pub(crate) fn register_default_shader(
    connection: &mut Connection,
) -> Result<i64, String> {

    let shader_path =
        crate::locate_paths::shader_dir()
            .join(
                "default.glsl"
            );


    let source_bytes =
        fs::read(
            &shader_path
        )
        .map_err(
            |error| {
                format!(
                    "Unable to read default shader '{}': {}",
                    shader_path.display(),
                    error,
                )
            }
        )?;


    let source =
        String::from_utf8(
            source_bytes.clone()
        )
        .map_err(
            |error| {
                format!(
                    "Default shader '{}' is not valid UTF-8: {}",
                    shader_path.display(),
                    error,
                )
            }
        )?;


    let shader_kind =
        crate::classify_shader::classify_shader(
            &source
        );


    let shader_type =
        match shader_kind {

            crate::classify_shader::ShaderKind::NativeGLSL => {
                "native"
            }

            crate::classify_shader::ShaderKind::ShaderToy => {
                return Err(
                    format!(
                        "Default shader '{}' was unexpectedly classified as ShaderToy",
                        shader_path.display(),
                    )
                );
            }

            crate::classify_shader::ShaderKind::Isf => {
                return Err(
                    format!(
                        "Default shader '{}' was unexpectedly classified as ISF",
                        shader_path.display(),
                    )
                );
            }
        };


    let (
        _warnings,
        rejection_reasons,
    ) =
        crate::preprocess_shader::analyze_native_shader(
            &source
        );


    let channel_usage =
        crate::preprocess_shader::analyze_native_channel_usage(
            &source
        );


    let channel_usage_mask: i64 =
        (if channel_usage.channels[0] { 1 } else { 0 })
        | (if channel_usage.channels[1] { 1 << 1 } else { 0 })
        | (if channel_usage.channels[2] { 1 << 2 } else { 0 })
        | (if channel_usage.channels[3] { 1 << 3 } else { 0 })
        | (if channel_usage.requires_mipmaps { 1 << 4 } else { 0 });


    let shader_inputs_json =
        "[]";


    let (
        validation_status,
        validation_reason,
        validation_message,
    ) =
        if rejection_reasons.is_empty() {

            (
                "valid",
                None::<String>,
                None::<String>,
            )

        } else {

            (
                "rejected",
                Some(
                    "static_analysis_failed"
                        .to_string()
                ),
                Some(
                    rejection_reasons
                        .join(
                            "; "
                        )
                ),
            )
        };


    let source_hash =
        crate::hash_shader::hash_source(
            &source_bytes
        );


    let filename =
        shader_path
            .file_name()
            .and_then(
                |value| {
                    value.to_str()
                }
            )
            .ok_or_else(
                || {
                    format!(
                        "Default shader path '{}' has no valid UTF-8 filename",
                        shader_path.display(),
                    )
                }
            )?
            .to_string();


    let source_path =
        shader_path
            .parent()
            .ok_or_else(
                || {
                    format!(
                        "Default shader path '{}' has no parent directory",
                        shader_path.display(),
                    )
                }
            )?
            .to_string_lossy()
            .to_string();


    connection
        .execute(
            "INSERT INTO shaders (
                 shader_added_at,
                 filename,
                 source_path,
                 shader_type,
                 source_hash,
                 file_status,
                 validation_status,
                 validation_reason,
                 validation_message,
                 preprocessed_source,
                 preprocessor_version,
                 channel_usage_mask,
                 shader_inputs_json
             )
             VALUES (
                 strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
                 ?1,
                 ?2,
                 ?3,
                 ?4,
                 'present',
                 ?5,
                 ?6,
                 ?7,
                 ?8,
                 ?9,
                 ?10,
                 ?11
             )",
            params![
                filename,
                source_path,
                shader_type,
                source_hash,
                validation_status,
                validation_reason,
                validation_message,
                source_bytes,
                crate::runtime_source_version::RUNTIME_SOURCE_PREPARATION_VERSION,
                channel_usage_mask,
                shader_inputs_json,
            ],
        )
        .map_err(
            |error| {
                format!(
                    "Unable to register default shader '{}': {}",
                    shader_path.display(),
                    error,
                )
            }
        )?;


    Ok(
        connection.last_insert_rowid()
    )
}




// Keep localization catalog data separate from database-factory mechanics.
// The explicit path allows this refactor without requiring a crate-root module
// declaration elsewhere in Screenshaver.
#[path = "localization_catalog/mod.rs"]
mod localization_catalog;

use localization_catalog::keys;

// Preserve the existing database_factory catalog interface for validation and
// other current callers while the actual catalog data lives in
// localization_catalog/.
pub(crate) use localization_catalog::FACTORY_LANGUAGES;
pub(crate) use localization_catalog::keys::TRANSLATION_KEYS as FACTORY_TRANSLATION_KEYS;

pub(crate) fn seed_localization_catalog(
    connection: &mut Connection,
) -> Result<(), String> {

    synchronize_localization_catalog(
        connection
    )
}


pub(crate) fn synchronize_localization_catalog(
    connection: &mut Connection,
) -> Result<(), String> {

    let transaction =
        connection
            .transaction()
            .map_err(
                |error| {
                    format!(
                        "Unable to begin localization-catalog synchronization transaction: {}",
                        error,
                    )
                }
            )?;


    {
        let mut statement =
            transaction
                .prepare(
                    "INSERT INTO languages (
                         locale,
                         english_name,
                         native_name,
                         text_direction,
                         enabled
                     )
                     VALUES (?1, ?2, ?3, ?4, 1)
                     ON CONFLICT(locale) DO UPDATE SET
                         english_name = excluded.english_name,
                         native_name = excluded.native_name,
                         text_direction = excluded.text_direction,
                         enabled = excluded.enabled"
                )
                .map_err(
                    |error| {
                        format!(
                            "Unable to prepare language-catalog synchronization: {}",
                            error,
                        )
                    }
                )?;


        for language in FACTORY_LANGUAGES {
            statement
                .execute(
                    params![
                        language.locale,
                        language.english_name,
                        language.native_name,
                        language.text_direction,
                    ]
                )
                .map_err(
                    |error| {
                        format!(
                            "Unable to synchronize factory language '{}': {}",
                            language.locale,
                            error,
                        )
                    }
                )?;
        }
    }


    {
        let mut statement =
            transaction
                .prepare(
                    "INSERT INTO translation_keys (
                         translation_key,
                         english_text,
                         translator_context
                     )
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(translation_key) DO UPDATE SET
                         english_text = excluded.english_text,
                         translator_context = excluded.translator_context"
                )
                .map_err(
                    |error| {
                        format!(
                            "Unable to prepare translation-key synchronization: {}",
                            error,
                        )
                    }
                )?;


        for entry in keys::TRANSLATION_KEYS {
            statement
                .execute(
                    params![
                        entry.key,
                        entry.english_text,
                        entry.translator_context,
                    ]
                )
                .map_err(
                    |error| {
                        format!(
                            "Unable to synchronize factory translation key '{}': {}",
                            entry.key,
                            error,
                        )
                    }
                )?;
        }
    }


    {
        let mut statement =
            transaction
                .prepare(
                    "INSERT INTO translations (
                         locale,
                         translation_key,
                         translated_text
                     )
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(locale, translation_key) DO UPDATE SET
                         translated_text = excluded.translated_text"
                )
                .map_err(
                    |error| {
                        format!(
                            "Unable to prepare translation synchronization: {}",
                            error,
                        )
                    }
                )?;


        for catalog in localization_catalog::FACTORY_TRANSLATION_CATALOGS {
            for entry in *catalog {
                statement
                    .execute(
                        params![
                            entry.locale,
                            entry.key,
                            entry.translated_text,
                        ]
                    )
                    .map_err(
                        |error| {
                            format!(
                                "Unable to synchronize factory translation '{}:{}': {}",
                                entry.locale,
                                entry.key,
                                error,
                            )
                        }
                    )?;
            }
        }
    }


    synchronize_lyrics_rows(&transaction)?;

    transaction
        .commit()
        .map_err(
            |error| {
                format!(
                    "Unable to commit localization factory catalog synchronization: {}",
                    error,
                )
            }
        )
}


// Candidate destinations based on provider language-code documentation.
// Live endpoint qualification remains separate from catalog provisioning.
pub(crate) const FACTORY_LYRIC_LANGUAGES: &[(&str, &str, &str, &str, &str)] = &[
    ("ar", "Arabic", "العربية", "ar-SA", "ar"),
    ("bg", "Bulgarian", "Български", "bg-BG", "bg"),
    ("ca", "Catalan", "Català", "ca-ES", "ca"),
    ("zh-Hans", "Chinese (Simplified)", "简体中文", "zh-CN", "zh-CN"),
    ("zh-Hant", "Chinese (Traditional)", "繁體中文", "zh-TW", "zh-TW"),
    ("cs", "Czech", "Čeština", "cs-CZ", "cs"),
    ("da", "Danish", "Dansk", "da-DK", "da"),
    ("nl", "Dutch", "Nederlands", "nl-NL", "nl"),
    ("en", "English", "English", "en", "en"),
    ("fi", "Finnish", "Suomi", "fi-FI", "fi"),
    ("fr", "French", "Français", "fr", "fr"),
    ("de", "German", "Deutsch", "de-DE", "de"),
    ("el", "Greek", "Ελληνικά", "el-GR", "el"),
    ("he", "Hebrew", "עברית", "he-IL", "iw"),
    ("hi", "Hindi", "हिन्दी", "hi-IN", "hi"),
    ("hu", "Hungarian", "Magyar", "hu-HU", "hu"),
    ("id", "Indonesian", "Bahasa Indonesia", "id-ID", "id"),
    ("it", "Italian", "Italiano", "it", "it"),
    ("ja", "Japanese", "日本語", "ja-JP", "ja"),
    ("ko", "Korean", "한국어", "ko-KR", "ko"),
    ("pl", "Polish", "Polski", "pl-PL", "pl"),
    ("pt", "Portuguese", "Português", "pt-PT", "pt"),
    ("ro", "Romanian", "Română", "ro-RO", "ro"),
    ("ru", "Russian", "Русский", "ru-RU", "ru"),
    ("es", "Spanish", "Español", "es", "es"),
    ("sv", "Swedish", "Svenska", "sv-SE", "sv"),
    ("th", "Thai", "ไทย", "th-TH", "th"),
    ("tr", "Turkish", "Türkçe", "tr-TR", "tr"),
    ("uk", "Ukrainian", "Українська", "uk-UA", "uk"),
    ("vi", "Vietnamese", "Tiếng Việt", "vi-VN", "vi"),
];

pub(crate) fn seed_lyrics_translation_catalog(connection: &mut Connection) -> Result<(), String> {
    let tx = connection.transaction().map_err(|e| e.to_string())?;
    synchronize_lyrics_rows(&tx)?;
    tx.commit().map_err(|e| e.to_string())
}

fn synchronize_lyrics_rows(connection: &Connection) -> Result<(), String> {
    for &(code, english, native, mymemory, google) in FACTORY_LYRIC_LANGUAGES {
        connection.execute(
            "INSERT INTO translation_languages (language_code, english_name, native_name) VALUES (?1, ?2, ?3) ON CONFLICT(language_code) DO UPDATE SET english_name = excluded.english_name, native_name = excluded.native_name WHERE english_name <> excluded.english_name OR native_name <> excluded.native_name",
            params![code, english, native],
        ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("database.lyrics.sync.language"), &[("code", code), ("error", &e.to_string())]))?;
        for (provider, provider_code) in [("mymemory", mymemory), ("google", google)] {
            connection.execute(
                "INSERT INTO translation_provider_languages (language_code, provider_id, provider_language_code) VALUES (?1, ?2, ?3) ON CONFLICT(language_code, provider_id) DO UPDATE SET provider_language_code = excluded.provider_language_code WHERE provider_language_code <> excluded.provider_language_code",
                params![code, provider, provider_code],
            ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("database.lyrics.sync.mapping"), &[("code", code), ("provider", provider), ("error", &e.to_string())]))?;
        }
    }
    Ok(())
}
