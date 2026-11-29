//! Interface locale and message catalogs, independent of Bible translations.

use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum,
)]
pub enum Language {
    #[serde(rename = "zh-CN")]
    #[value(name = "zh-CN")]
    ZhCn,
    #[serde(rename = "zh-TW")]
    #[value(name = "zh-TW")]
    ZhTw,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "en", other)]
    En,
}

static LOCALE: OnceLock<Option<Language>> = OnceLock::new();
static CATALOG: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

pub fn init(preference: Option<Language>) {
    let _ = LOCALE.set(preference.map(|preference| {
        match preference {
            Language::Auto => ["LC_ALL", "LC_MESSAGES", "LANG"]
                .iter()
                .find_map(|key| {
                    std::env::var(key)
                        .ok()
                        .filter(|value| !value.trim().is_empty())
                })
                .as_deref()
                .map_or(Language::En, system_language),
            choice => choice,
        }
    }));
}

fn system_language(locale: &str) -> Language {
    let locale = locale
        .trim()
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut subtags = locale.split(['-', '_']);
    if subtags.next() != Some("zh") {
        return Language::En;
    }
    let mut traditional_region = false;
    for subtag in subtags {
        match subtag {
            "hant" => return Language::ZhTw,
            "hans" => return Language::ZhCn,
            "tw" | "hk" | "mo" => traditional_region = true,
            _ => {}
        }
    }
    if traditional_region {
        Language::ZhTw
    } else {
        Language::ZhCn
    }
}

/// An unset preference preserves edition-supplied book labels. The rest of
/// the interface defaults to English whether the preference is unset or en.
pub fn explicit_language() -> Option<Language> {
    LOCALE.get().copied().flatten()
}

fn parse_catalog(source: &'static str) -> HashMap<&'static str, &'static str> {
    source
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(_, value)| !value.trim().is_empty())
        .collect()
}

/// English source text doubles as the fallback for a missing catalog entry.
pub fn tr(english: &'static str) -> &'static str {
    let source = match explicit_language() {
        Some(Language::ZhCn) => include_str!("locales/zh-CN.tsv"),
        Some(Language::ZhTw) => include_str!("locales/zh-TW.tsv"),
        _ => return english,
    };
    CATALOG
        .get_or_init(|| parse_catalog(source))
        .get(english)
        .copied()
        .unwrap_or(english)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_locales_resolve_by_script_then_region() {
        for locale in ["zh", "zh_CN.UTF-8", "zh-Hans-TW", "zh_SG"] {
            assert_eq!(system_language(locale), Language::ZhCn);
        }
        for locale in ["zh_TW.UTF-8", "zh-HK", "zh_MO", "zh-Hant-CN"] {
            assert_eq!(system_language(locale), Language::ZhTw);
        }
        assert_eq!(system_language("C.UTF-8"), Language::En);
        assert_eq!(system_language("de_DE"), Language::En);
    }

    #[test]
    fn english_fallback_and_empty_entries() {
        let catalog = parse_catalog("Help\t帮助\nMissing\t  \n");
        assert_eq!(catalog.get("Help"), Some(&"帮助"));
        assert_eq!(catalog.get("Missing"), None);
        assert_eq!(tr("Untranslated message"), "Untranslated message");
    }
}
