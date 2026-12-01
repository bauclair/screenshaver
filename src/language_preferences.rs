//! Persistent language preferences; independent of TOML and rendering.
use rusqlite::{Connection};

pub fn interface_locale(connection: &Connection) -> Result<String, String> {
    connection.query_row(
        "SELECT COALESCE((SELECT locale FROM languages WHERE locale = a.interface_language AND enabled = 1), 'en-US') FROM app_defaults a WHERE defaults_id = 1",
        [], |row| row.get(0),
    ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("language.preferences.unable_to_load_interface_language_error"), &[("error", &e.to_string())]))
}

pub fn lyrics(connection: &Connection) -> Result<(Option<String>, bool), String> {
    connection.query_row(
        "SELECT (SELECT language_code FROM translation_languages WHERE language_code = a.translate_lyrics AND enabled = 1), show_original_lyrics FROM app_defaults a WHERE defaults_id = 1",
        [], |row| Ok((row.get(0)?, row.get::<_, i64>(1)? != 0)),
    ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("language.preferences.unable_to_load_lyrics_preferences_error"), &[("error", &e.to_string())]))
}

fn enabled_locales(connection: &Connection) -> Result<Vec<String>, String> {
    let mut stmt = connection.prepare("SELECT locale FROM languages WHERE enabled = 1 ORDER BY locale").map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(0)).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn set_interface_locale(connection: &Connection, requested: &str) -> Result<String, String> {
    let locales = enabled_locales(connection)?;
    let locale = locales.iter().find(|v| v.eq_ignore_ascii_case(requested.trim()))
        .ok_or_else(|| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("language.preferences.unsupported_interface_locale_locale_available_available"), &[("locale", requested), ("available", &locales.join(", "))]))?;
    let count = connection.execute("UPDATE app_defaults SET interface_language = ?1 WHERE defaults_id = 1", [locale.as_str()]).map_err(|e| e.to_string())?;
    if count != 1 { return Err(crate::manage_localization::runtime_text_or_factory_english("language.preferences.application_defaults_row_missing")); }
    Ok(locale.clone())
}

fn normalize(value: &str) -> String {
    value.trim().split(['.', '@']).next().unwrap_or("").replace('_', "-").to_ascii_lowercase()
}

fn choose_locale(preferences: &[String], locales: &[String]) -> String {
    for preference in preferences {
        let value = normalize(preference);
        if value.is_empty() || value == "c" || value == "posix" { continue; }
        if let Some(exact) = locales.iter().find(|v| v.eq_ignore_ascii_case(&value)) { return exact.clone(); }
        // Only the currently supported Latin-script languages receive regional fallback.
        // Future script-sensitive catalogs require explicit matching rules.
        let language = value.split('-').next().unwrap_or("");
        let fallback = match language { "en" => "en-US", "es" => "es-US", "fr" => "fr-FR", _ => continue };
        if let Some(locale) = locales.iter().find(|v| v.as_str() == fallback) { return locale.clone(); }
    }
    "en-US".into()
}

pub fn initialize_system_locale(connection: &Connection) -> Result<(), String> {
    let effective = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|key| std::env::var(key).ok().filter(|v| !v.trim().is_empty())).unwrap_or_else(|| "C".into());
    let mut preferences = Vec::new();
    if !matches!(normalize(&effective).as_str(), "c" | "posix") {
        if let Ok(language) = std::env::var("LANGUAGE") { preferences.extend(language.split(':').map(str::to_owned)); }
    }
    preferences.push(effective);
    let selected = choose_locale(&preferences, &enabled_locales(connection)?);
    set_interface_locale(connection, &selected)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regional_matching() {
        let locales = vec!["en-US".into(), "es-US".into(), "fr-FR".into()];
        for (input, expected) in [("fr_CA.UTF-8", "fr-FR"), ("es_MX", "es-US"), ("en_GB", "en-US"), ("zh_Hant", "en-US"), ("C.UTF-8", "en-US")] {
            assert_eq!(choose_locale(&[input.into()], &locales), expected);
        }
    }
}

#[derive(Clone, Debug)]
pub struct TranslationMapping {
    pub mymemory: String,
    pub google: String,
}

pub fn translation_mapping(connection: &Connection, code: &str) -> Result<TranslationMapping, String> {
    connection.query_row(
        "SELECT m.provider_language_code, g.provider_language_code FROM translation_languages l
         JOIN translation_provider_languages m ON m.language_code = l.language_code AND m.provider_id = 'mymemory'
         JOIN translation_provider_languages g ON g.language_code = l.language_code AND g.provider_id = 'google'
         WHERE l.language_code = ?1 AND l.enabled = 1",
        [code], |row| Ok(TranslationMapping { mymemory: row.get(0)?, google: row.get(1)? }),
    ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("language.preferences.no_enabled_translation_mapping_for_code_error"), &[("code", code), ("error", &e.to_string())]))
}

/// Enabled lyrics destinations with mappings for both production providers.
pub fn translation_choices(connection: &Connection) -> Result<Vec<(String, String)>, String> {
    let mut stmt = connection.prepare("SELECT l.language_code, l.english_name || ' / ' || l.native_name FROM translation_languages l WHERE l.enabled = 1 AND EXISTS (SELECT 1 FROM translation_provider_languages m WHERE m.language_code = l.language_code AND m.provider_id = 'mymemory') AND EXISTS (SELECT 1 FROM translation_provider_languages g WHERE g.language_code = l.language_code AND g.provider_id = 'google') ORDER BY l.english_name COLLATE NOCASE, l.language_code").map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// Enabled interface languages, with language-independent bilingual names.
pub fn interface_choices(connection: &Connection) -> Result<Vec<(String, String)>, String> {
    let mut stmt = connection.prepare("SELECT locale, english_name || ' / ' || native_name FROM languages WHERE enabled = 1 ORDER BY english_name COLLATE NOCASE, locale").map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}
