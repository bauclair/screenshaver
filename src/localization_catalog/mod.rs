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
];

pub(crate) const FACTORY_TRANSLATION_CATALOGS: &[&[FactoryTranslation]] = &[
    es_us::TRANSLATIONS,
    fr_fr::TRANSLATIONS,
    ja_jp::TRANSLATIONS,
    hi_in::TRANSLATIONS,
];