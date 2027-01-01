//! Persistent language preferences; independent of TOML and rendering.
use rusqlite::{Connection};

pub fn interface_locale(connection: &Connection) -> Result<String, String> {
    connection.query_row(
        "SELECT COALESCE((SELECT locale FROM languages WHERE locale = a.interface_language AND enabled = 1), 'en-US') FROM app_defaults a WHERE defaults_id = 1",
        [], |row| row.get(0),
    ).map_err(|e| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("language.preferences.unable_to_load_interface_language_error"), &[("error", &e.to_string())]))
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
        // Use the configured representative locale for supported languages.
        let language = value.split('-').next().unwrap_or("");
        // An explicit Traditional Chinese script or region selects Taiwan's catalog.
        // Do not silently substitute Traditional Chinese for an explicit Simplified
        // Chinese preference, or for an unspecified Chinese script.
        if language == "zh" {
            let parts: Vec<_> = value.split('-').collect();
            let traditional = !parts.contains(&"hans")
                && (parts.contains(&"hant") || parts.iter().any(|p| matches!(*p, "tw" | "hk" | "mo")));
            if traditional {
                if let Some(locale) = locales.iter().find(|v| v.as_str() == "zh-TW") {
                    return locale.clone();
                }
            }
            continue;
        }
        let fallback = match language { "en" => "en-US", "es" => "es-US", "fr" => "fr-FR", "ja" => "ja-JP", "hi" => "hi-IN", "de" => "de-DE", _ => continue };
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
        let locales = vec!["en-US".into(), "es-US".into(), "fr-FR".into(), "ja-JP".into(), "hi-IN".into(), "de-DE".into(), "zh-TW".into()];
        for (input, expected) in [("fr_CA.UTF-8", "fr-FR"), ("es_MX", "es-US"), ("en_GB", "en-US"), ("ja", "ja-JP"), ("ja_JP.UTF-8", "ja-JP"), ("hi", "hi-IN"), ("hi_IN.UTF-8", "hi-IN"), ("de", "de-DE"), ("de_DE.UTF-8", "de-DE"), ("de_AT.UTF-8", "de-DE"), ("de_CH", "de-DE"), ("zh_Hant", "zh-TW"), ("zh_TW.UTF-8", "zh-TW"), ("zh_HK.UTF-8", "zh-TW"), ("zh_MO", "zh-TW"), ("zh-Hant-HK", "zh-TW"), ("zh_Hans", "en-US"), ("zh_CN.UTF-8", "en-US"), ("zh_SG", "en-US"), ("zh-Hans-TW", "en-US"), ("zh", "en-US"), ("C.UTF-8", "en-US")] {
            assert_eq!(choose_locale(&[input.into()], &locales), expected);
        }
    }
}

/// Enabled interface languages, with language-independent bilingual names.
pub fn interface_choices(connection: &Connection) -> Result<Vec<(String, String)>, String> {
    let mut stmt = connection.prepare("SELECT locale, english_name || ' / ' || native_name FROM languages WHERE enabled = 1 ORDER BY english_name COLLATE NOCASE, locale").map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}
