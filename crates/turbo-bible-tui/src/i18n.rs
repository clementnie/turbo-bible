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

// Fields may be quoted to make leading and trailing display spaces visible.
fn catalog_field(value: &'static str) -> &'static str {
    value
        .strip_prefix('"')
        .and_then(|field| field.strip_suffix('"'))
        .unwrap_or(value)
}

fn parse_catalog(source: &'static str) -> HashMap<&'static str, &'static str> {
    source
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(key, value)| (catalog_field(key), catalog_field(value)))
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

/// Substitute numbered parameters in one pass. Parameter text is emitted
/// literally, so it can itself contain braces, whitespace, or non-Latin text.
pub fn tr_format(english: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    use std::fmt::Write;
    let mut template = tr(english);
    let mut output = String::with_capacity(template.len());
    while let Some((prefix, placeholder)) = template.split_once('{') {
        output.push_str(prefix);
        let Some((index, rest)) = placeholder.split_once('}') else {
            output.push('{');
            template = placeholder;
            break;
        };
        if let Some(arg) = index.parse::<usize>().ok().and_then(|i| args.get(i)) {
            let _ = write!(output, "{arg}");
        } else {
            output.push('{');
            output.push_str(index);
            output.push('}');
        }
        template = rest;
    }
    output.push_str(template);
    output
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
    fn chinese_catalogs_have_matching_keys_and_template_parameters() {
        let sources = [
            include_str!("locales/zh-CN.tsv"),
            include_str!("locales/zh-TW.tsv"),
        ];
        let catalogs = sources.map(parse_catalog);
        assert_eq!(catalogs[0].len(), catalogs[1].len());
        for (source, catalog) in sources.iter().zip(&catalogs) {
            assert_eq!(
                source.lines().count(),
                catalog.len(),
                "duplicate or empty message"
            );
        }
        fn parameters(template: &str) -> Vec<usize> {
            let mut values: Vec<_> = template
                .split('{')
                .skip(1)
                .map(|part| part.split_once('}').unwrap().0.parse::<usize>().unwrap())
                .collect();
            values.sort_unstable();
            values
        }
        for (english, simplified) in &catalogs[0] {
            let traditional = catalogs[1]
                .get(english)
                .expect("Traditional Chinese message missing");
            assert_eq!(parameters(english), parameters(simplified), "{english}");
            assert_eq!(parameters(english), parameters(traditional), "{english}");
        }
        assert_eq!(tr_format("{1}: {0}", &[&"{1}", &"示例"]), "示例: {1}");
    }

    #[test]
    fn english_fallback_and_empty_entries() {
        let catalog = parse_catalog("Help\t帮助\nMissing\t  \n");
        assert_eq!(catalog.get("Help"), Some(&"帮助"));
        assert_eq!(catalog.get("Missing"), None);
        assert_eq!(tr("Untranslated message"), "Untranslated message");
    }
}
