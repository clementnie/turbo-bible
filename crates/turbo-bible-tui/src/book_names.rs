//! Presentation labels for the canonical OSIS books.

pub type Label = (&'static str, &'static str);
type Entry = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

/// OSIS code, then full name and abbreviation for English, Simplified
/// Chinese, and Traditional Chinese. Chinese labels follow familiar Union
/// Version usage. The app's built-in import canon supplies the English labels.
#[rustfmt::skip]
const NAMES: &[Entry] = &[
    ("GEN", "Genesis", "Gen", "创世记", "创", "創世記", "創"),
    ("EXO", "Exodus", "Exo", "出埃及记", "出", "出埃及記", "出"),
    ("LEV", "Leviticus", "Lev", "利未记", "利", "利未記", "利"),
    ("NUM", "Numbers", "Num", "民数记", "民", "民數記", "民"),
    ("DEU", "Deuteronomy", "Deut", "申命记", "申", "申命記", "申"),
    ("JOS", "Joshua", "Josh", "约书亚记", "书", "約書亞記", "書"),
    ("JDG", "Judges", "Judg", "士师记", "士", "士師記", "士"),
    ("RUT", "Ruth", "Ruth", "路得记", "得", "路得記", "得"),
    ("1SA", "1 Samuel", "1 Sam", "撒母耳记上", "撒上", "撒母耳記上", "撒上"),
    ("2SA", "2 Samuel", "2 Sam", "撒母耳记下", "撒下", "撒母耳記下", "撒下"),
    ("1KI", "1 Kings", "1 Kgs", "列王纪上", "王上", "列王紀上", "王上"),
    ("2KI", "2 Kings", "2 Kgs", "列王纪下", "王下", "列王紀下", "王下"),
    ("1CH", "1 Chronicles", "1 Chr", "历代志上", "代上", "歷代志上", "代上"),
    ("2CH", "2 Chronicles", "2 Chr", "历代志下", "代下", "歷代志下", "代下"),
    ("EZR", "Ezra", "Ezra", "以斯拉记", "拉", "以斯拉記", "拉"),
    ("NEH", "Nehemiah", "Neh", "尼希米记", "尼", "尼希米記", "尼"),
    ("EST", "Esther", "Esth", "以斯帖记", "斯", "以斯帖記", "斯"),
    ("JOB", "Job", "Job", "约伯记", "伯", "約伯記", "伯"),
    ("PSA", "Psalms", "Ps", "诗篇", "诗", "詩篇", "詩"),
    ("PRO", "Proverbs", "Prov", "箴言", "箴", "箴言", "箴"),
    ("ECC", "Ecclesiastes", "Eccl", "传道书", "传", "傳道書", "傳"),
    ("SNG", "Song of Solomon", "Song", "雅歌", "歌", "雅歌", "歌"),
    ("ISA", "Isaiah", "Isa", "以赛亚书", "赛", "以賽亞書", "賽"),
    ("JER", "Jeremiah", "Jer", "耶利米书", "耶", "耶利米書", "耶"),
    ("LAM", "Lamentations", "Lam", "耶利米哀歌", "哀", "耶利米哀歌", "哀"),
    ("EZK", "Ezekiel", "Ezek", "以西结书", "结", "以西結書", "結"),
    ("DAN", "Daniel", "Dan", "但以理书", "但", "但以理書", "但"),
    ("HOS", "Hosea", "Hos", "何西阿书", "何", "何西阿書", "何"),
    ("JOL", "Joel", "Joel", "约珥书", "珥", "約珥書", "珥"),
    ("AMO", "Amos", "Amos", "阿摩司书", "摩", "阿摩司書", "摩"),
    ("OBA", "Obadiah", "Obad", "俄巴底亚书", "俄", "俄巴底亞書", "俄"),
    ("JON", "Jonah", "Jonah", "约拿书", "拿", "約拿書", "拿"),
    ("MIC", "Micah", "Mic", "弥迦书", "弥", "彌迦書", "彌"),
    ("NAM", "Nahum", "Nah", "那鸿书", "鸿", "那鴻書", "鴻"),
    ("HAB", "Habakkuk", "Hab", "哈巴谷书", "哈", "哈巴谷書", "哈"),
    ("ZEP", "Zephaniah", "Zeph", "西番雅书", "番", "西番雅書", "番"),
    ("HAG", "Haggai", "Hag", "哈该书", "该", "哈該書", "該"),
    ("ZEC", "Zechariah", "Zech", "撒迦利亚书", "亚", "撒迦利亞書", "亞"),
    ("MAL", "Malachi", "Mal", "玛拉基书", "玛", "瑪拉基書", "瑪"),
    ("MAT", "Matthew", "Matt", "马太福音", "太", "馬太福音", "太"),
    ("MRK", "Mark", "Mark", "马可福音", "可", "馬可福音", "可"),
    ("LUK", "Luke", "Luke", "路加福音", "路", "路加福音", "路"),
    ("JHN", "John", "John", "约翰福音", "约", "約翰福音", "約"),
    ("ACT", "Acts", "Acts", "使徒行传", "徒", "使徒行傳", "徒"),
    ("ROM", "Romans", "Rom", "罗马书", "罗", "羅馬書", "羅"),
    ("1CO", "1 Corinthians", "1 Cor", "哥林多前书", "林前", "哥林多前書", "林前"),
    ("2CO", "2 Corinthians", "2 Cor", "哥林多后书", "林后", "哥林多後書", "林後"),
    ("GAL", "Galatians", "Gal", "加拉太书", "加", "加拉太書", "加"),
    ("EPH", "Ephesians", "Eph", "以弗所书", "弗", "以弗所書", "弗"),
    ("PHP", "Philippians", "Phil", "腓立比书", "腓", "腓立比書", "腓"),
    ("COL", "Colossians", "Col", "歌罗西书", "西", "歌羅西書", "西"),
    ("1TH", "1 Thessalonians", "1 Thess", "帖撒罗尼迦前书", "帖前", "帖撒羅尼迦前書", "帖前"),
    ("2TH", "2 Thessalonians", "2 Thess", "帖撒罗尼迦后书", "帖后", "帖撒羅尼迦後書", "帖後"),
    ("1TI", "1 Timothy", "1 Tim", "提摩太前书", "提前", "提摩太前書", "提前"),
    ("2TI", "2 Timothy", "2 Tim", "提摩太后书", "提后", "提摩太後書", "提後"),
    ("TIT", "Titus", "Titus", "提多书", "多", "提多書", "多"),
    ("PHM", "Philemon", "Phlm", "腓利门书", "门", "腓利門書", "門"),
    ("HEB", "Hebrews", "Heb", "希伯来书", "来", "希伯來書", "來"),
    ("JAS", "James", "Jas", "雅各书", "雅", "雅各書", "雅"),
    ("1PE", "1 Peter", "1 Pet", "彼得前书", "彼前", "彼得前書", "彼前"),
    ("2PE", "2 Peter", "2 Pet", "彼得后书", "彼后", "彼得後書", "彼後"),
    ("1JN", "1 John", "1 John", "约翰一书", "约一", "約翰一書", "約一"),
    ("2JN", "2 John", "2 John", "约翰二书", "约二", "約翰二書", "約二"),
    ("3JN", "3 John", "3 John", "约翰三书", "约三", "約翰三書", "約三"),
    ("JUD", "Jude", "Jude", "犹大书", "犹", "猶大書", "猶"),
    ("REV", "Revelation", "Rev", "启示录", "启", "啟示錄", "啟"),
];

pub fn labels(code: &str) -> Option<[Label; 3]> {
    NAMES.iter().find(|row| row.0 == code).map(
        |&(_, en, en_abbr, hans, hans_abbr, hant, hant_abbr)| {
            [(en, en_abbr), (hans, hans_abbr), (hant, hant_abbr)]
        },
    )
}

fn selected_labels(code: &str) -> Option<Label> {
    use crate::i18n::Language;
    let index = match crate::i18n::explicit_language()? {
        Language::En => 0,
        Language::ZhCn => 1,
        Language::ZhTw => 2,
        Language::Auto => return None,
    };
    labels(code).map(|labels| labels[index])
}

pub fn name<'a>(code: &str, fallback: &'a str) -> &'a str {
    selected_labels(code).map_or(fallback, |(name, _)| name)
}

pub fn abbreviation<'a>(code: &str, fallback: &'a str) -> &'a str {
    selected_labels(code).map_or(fallback, |(_, abbr)| abbr)
}

pub fn aliases(code: &str) -> impl Iterator<Item = &'static str> {
    let variants: &[_] = match code {
        "1JN" => &["约壹", "約壹", "约翰壹书", "約翰壹書"],
        "2JN" => &["约贰", "約貳", "约翰贰书", "約翰貳書"],
        "3JN" => &["约叁", "約參", "约翰叁书", "約翰參書"],
        _ => &[],
    };
    labels(code)
        .into_iter()
        .flatten()
        .flat_map(|(name, abbr)| [name, abbr])
        .chain(variants.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_matches_the_import_canon() {
        let canonical = crate::import::canonical_book_codes().collect::<HashSet<_>>();
        let localized = NAMES.iter().map(|row| row.0).collect::<HashSet<_>>();
        assert_eq!(NAMES.len(), 66);
        assert_eq!(localized, canonical);
        for language in 0..3 {
            let abbreviations = NAMES
                .iter()
                .map(|row| labels(row.0).unwrap()[language].1)
                .collect::<HashSet<_>>();
            assert_eq!(abbreviations.len(), 66);
        }
    }
}
