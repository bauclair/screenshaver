// Screenshaver factory localization catalog.
//
// Canonical English text and translator context live in keys.rs.
// Locale-specific translations live in one module per locale.
// Database synchronization mechanics remain in database_factory.rs.

#[derive(Debug, Clone, Copy)]
pub(crate) struct FactoryLanguage {
    pub locale: &'static str,
    pub english_name: &'static str,
    pub native_name: &'static str,
    pub text_direction: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct FactoryTranslationKey {
    pub key: &'static str,
    pub english_text: &'static str,
    pub translator_context: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct FactoryTranslation {
    pub locale: &'static str,
    pub key: &'static str,
    pub translated_text: &'static str,
}

pub(crate) mod keys;
pub(crate) mod es_us;
pub(crate) mod fr_fr;
pub(crate) mod ja_jp;
pub(crate) mod hi_in;
pub(crate) mod de_de;
pub(crate) mod zh_tw;

pub(crate) const FACTORY_LANGUAGES: &[FactoryLanguage] = &[
    FactoryLanguage {
        locale: "en-US",
        english_name: "English (United States)",
        native_name: "English (United States)",
        text_direction: "ltr",
    },

    FactoryLanguage {
        locale: "es-US",
        english_name: "Spanish (United States)",
        native_name: "Español (Estados Unidos)",
        text_direction: "ltr",
    },

    FactoryLanguage {
        locale: "fr-FR",
        english_name: "French (France)",
        native_name: "Français (France)",
        text_direction: "ltr",
    },
    FactoryLanguage {
        locale: "ja-JP",
        english_name: "Japanese (Japan)",
        native_name: "日本語（日本）",
        text_direction: "ltr",
    },
    FactoryLanguage {
        locale: "hi-IN",
        english_name: "Hindi (India)",
        native_name: "हिन्दी (भारत)",
        text_direction: "ltr",
    },
    FactoryLanguage {
        locale: "de-DE",
        english_name: "German (Germany)",
        native_name: "Deutsch (Deutschland)",
        text_direction: "ltr",
    },
    FactoryLanguage {
        locale: "zh-TW",
        english_name: "Chinese (Traditional, Taiwan)",
        native_name: "繁體中文（臺灣）",
        text_direction: "ltr",
    },
];

pub(crate) const FACTORY_TRANSLATION_CATALOGS: &[&[FactoryTranslation]] = &[
    es_us::TRANSLATIONS,
    fr_fr::TRANSLATIONS,
    ja_jp::TRANSLATIONS,
    hi_in::TRANSLATIONS,
    de_de::TRANSLATIONS,
    zh_tw::TRANSLATIONS,
];
#[cfg(test)]
mod german_catalog_tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    // The same named/positional placeholders are substituted by the runtime.
    // Retain multiplicity because a translated sentence can reorder arguments.
    pub(super) fn placeholders(text: &str) -> BTreeMap<&str, usize> {
        let mut result = BTreeMap::new();
        let mut remaining = text;
        while let Some(start) = remaining.find('{') {
            remaining = &remaining[start + 1..];
            let end = remaining.find('}').expect("unclosed localization placeholder");
            assert!(!remaining[..end].contains('{'), "nested placeholder");
            *result.entry(&remaining[..end]).or_insert(0) += 1;
            remaining = &remaining[end + 1..];
        }
        result
    }

    #[test]
    fn german_catalog_matches_every_canonical_key() {
        let english: BTreeMap<_, _> = keys::TRANSLATION_KEYS.iter()
            .map(|entry| (entry.key, entry.english_text)).collect();
        let language = FACTORY_LANGUAGES.iter().find(|entry| entry.locale == "de-DE")
            .expect("German interface locale missing");
        assert_eq!(language.text_direction, "ltr");
        assert_eq!(language.native_name, "Deutsch (Deutschland)");
        let mut seen = BTreeSet::new();
        for entry in de_de::TRANSLATIONS {
            assert_eq!(entry.locale, "de-DE");
            assert!(seen.insert(entry.key), "duplicate German key {}", entry.key);
            let original = english.get(entry.key)
                .unwrap_or_else(|| panic!("unknown German key {}", entry.key));
            assert!(!entry.translated_text.trim().is_empty(), "blank {}", entry.key);
            assert_eq!(placeholders(original), placeholders(entry.translated_text),
                "mismatched placeholders for {}", entry.key);
        }
        assert_eq!(seen, english.keys().copied().collect());
    }
}

#[cfg(test)]
mod traditional_chinese_catalog_tests {
    use super::*;
    use super::german_catalog_tests::placeholders;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn traditional_chinese_catalog_matches_every_canonical_key() {
        let english: BTreeMap<_, _> = keys::TRANSLATION_KEYS.iter()
            .map(|entry| (entry.key, entry.english_text)).collect();
        let language = FACTORY_LANGUAGES.iter().find(|entry| entry.locale == "zh-TW")
            .expect("Traditional Chinese interface locale missing");
        assert_eq!(language.text_direction, "ltr");
        assert_eq!(language.native_name, "繁體中文（臺灣）");
        let mut seen = BTreeSet::new();
        for entry in zh_tw::TRANSLATIONS {
            assert_eq!(entry.locale, "zh-TW");
            assert!(seen.insert(entry.key), "duplicate Traditional Chinese key {}", entry.key);
            let original = english.get(entry.key)
                .unwrap_or_else(|| panic!("unknown Traditional Chinese key {}", entry.key));
            assert!(!entry.translated_text.trim().is_empty(), "blank {}", entry.key);
            assert_eq!(placeholders(original), placeholders(entry.translated_text),
                "mismatched placeholders for {}", entry.key);
        }
        assert_eq!(seen, english.keys().copied().collect());
    }
}
