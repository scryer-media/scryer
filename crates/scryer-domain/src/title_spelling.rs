//! In-memory title comparisons. These are deliberately independent of persisted
//! catalog ordering: sorting may remove articles, identity matching must not.

use crate::title_normalization::{self, LanguageRules, romanization_key};
use icu_collator::{
    Collator, CollatorBorrowed,
    options::{CollatorOptions, Strength},
};
use icu_locale::Locale;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellingEquivalence {
    Exact,
    Locale(&'static str),
    Different,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleScript {
    Latin,
    Cyrillic,
    Cjk,
    Other,
}

impl TitleScript {
    /// Stable spelling for a persisted column. Parsed back by
    /// [`TitleScript::parse`], so the two must move together.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Latin => "latin",
            Self::Cyrillic => "cyrillic",
            Self::Cjk => "cjk",
            Self::Other => "other",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "latin" => Self::Latin,
            "cyrillic" => Self::Cyrillic,
            "cjk" => Self::Cjk,
            _ => Self::Other,
        }
    }
}

/// `Title (Year)` and bare `Title` are the same identity for collision
/// purposes: the matching loop bridges the two shapes, so the collision
/// detector and the persisted collision key must too, or a year-suffixed
/// alias reads as "unique".
pub fn strip_trailing_year(key: &str) -> &str {
    if let Some((head, tail)) = key.rsplit_once(' ')
        && tail.len() == 4
        && tail.chars().all(|c| c.is_ascii_digit())
        && (tail.starts_with("19") || tail.starts_with("20"))
        && !head.is_empty()
    {
        return head;
    }
    key
}

/// The form a name is *compared* in, and the year it then carries.
///
/// A name that ends in its own year (`Tide Chart 2023`) is compared without it
/// and asserts that year; every other name is compared whole and inherits the
/// title's year. The trailing four digits are only read as a year when they
/// agree with the title's own year, or when the name is not simply the title's
/// name with a year glued on — otherwise `Blade Runner 2049` would lose its
/// number.
///
/// One function because two places need the same answer: the persisted search
/// projection stores this form, and the matcher compares against it. A
/// disagreement between them is a silent lookup miss.
pub fn title_match_form(
    name: &str,
    title_name: &str,
    title_year: Option<i32>,
) -> (String, Option<i32>) {
    let key = title_lookup_form(name);
    let stripped = strip_trailing_year(&key);
    let canonical = title_lookup_form(title_name);
    let canonical_shape = strip_trailing_year(&canonical);
    let explicit_year = (stripped != key)
        .then(|| key.rsplit_once(' ').and_then(|(_, year)| year.parse().ok()))
        .flatten()
        .filter(|year| {
            Some(*year) == title_year || (key != canonical && stripped != canonical_shape)
        });
    match explicit_year {
        Some(year) => (stripped.to_string(), Some(year)),
        None => (key, title_year),
    }
}

/// The form a catalog name is *spelled* in for a locale comparison: its
/// [`title_match_form`] with the name's own letters kept, so `Päpste` still
/// equals `Paepste` under German rules and `Över` still differs from `Over`
/// under Swedish ones. `match_term` is the name's match form; the year it
/// dropped is dropped here too.
pub fn title_spelling_text(raw_name: &str, match_term: &str) -> String {
    let written = lookup_form_as_written(raw_name);
    let stripped = strip_trailing_year(&written);
    if stripped != written && title_lookup_form(stripped) == match_term {
        return stripped.to_string();
    }
    written
}

pub fn title_script(value: &str) -> TitleScript {
    let mut script = None;
    for ch in value.chars().filter(|ch| ch.is_alphabetic()) {
        let current = match ch as u32 {
            0x41..=0x7a | 0xc0..=0x24f | 0x1e00..=0x1eff => TitleScript::Latin,
            0x400..=0x52f => TitleScript::Cyrillic,
            0x1100..=0x11ff
            | 0x2e80..=0x2fff
            | 0x3040..=0x30ff
            | 0x3100..=0x318f
            | 0x31a0..=0x31ff
            | 0x3400..=0x9fff
            | 0xa960..=0xa97f
            | 0xac00..=0xd7ff
            | 0xf900..=0xfaff
            | 0x20000..=0x323af => TitleScript::Cjk,
            _ => TitleScript::Other,
        };
        script = Some(match (script, current) {
            (None, next) => next,
            (Some(previous), next) if previous == next => next,
            (Some(TitleScript::Latin), TitleScript::Cjk)
            | (Some(TitleScript::Cjk), TitleScript::Latin) => TitleScript::Cjk,
            _ => TitleScript::Other,
        });
    }
    script.unwrap_or(TitleScript::Other)
}

/// The writing system of a name, finer than [`TitleScript`]: it tells kana
/// from Hangul from Han, and names the alphabets [`TitleScript::Other`]
/// lumps together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NameScript {
    Latin,
    Kana,
    Hangul,
    Han,
    Cyrillic,
    Greek,
    Hebrew,
    /// Arabic letters. `extended` is set when the name uses a letter outside
    /// the Arabic language's own alphabet (Persian `پ`, Urdu `ے`, ...).
    Arabic {
        extended: bool,
    },
    Thai,
    Georgian,
    Armenian,
}

fn letter_script(ch: char) -> Option<NameScript> {
    Some(match ch as u32 {
        0x41..=0x7a | 0xc0..=0x24f | 0x1e00..=0x1eff | 0xff21..=0xff5a => NameScript::Latin,
        0x3040..=0x30ff | 0x31f0..=0x31ff | 0xff66..=0xff9f => NameScript::Kana,
        0x1100..=0x11ff | 0x3130..=0x318f | 0xa960..=0xa97f | 0xac00..=0xd7ff | 0xffa0..=0xffdc => {
            NameScript::Hangul
        }
        0x2e80..=0x2fdf
        | 0x3005..=0x3007
        | 0x3400..=0x4dbf
        | 0x4e00..=0x9fff
        | 0xf900..=0xfaff
        | 0x20000..=0x323af => NameScript::Han,
        0x400..=0x52f => NameScript::Cyrillic,
        0x370..=0x3ff | 0x1f00..=0x1fff => NameScript::Greek,
        0x590..=0x5ff | 0xfb1d..=0xfb4f => NameScript::Hebrew,
        // The Arabic alphabet proper and its vowel marks.
        0x621..=0x65f | 0x670 => NameScript::Arabic { extended: false },
        0x600..=0x6ff | 0x750..=0x77f | 0x8a0..=0x8ff | 0xfb50..=0xfdff | 0xfe70..=0xfeff => {
            NameScript::Arabic { extended: true }
        }
        0xe00..=0xe7f => NameScript::Thai,
        0x10a0..=0x10ff | 0x1c90..=0x1cbf | 0x2d00..=0x2d2f => NameScript::Georgian,
        0x530..=0x58f | 0xfb13..=0xfb17 => NameScript::Armenian,
        _ => return None,
    })
}

/// The one non-Latin script of a name, `Latin` for a name in Latin letters
/// only, or `None` when it mixes scripts no single language writes or uses a
/// letter outside the scripts above. Latin letters beside another script
/// (`ハーバー Lantern 2`) are carried along: release-style names mix them.
fn name_script(value: &str) -> Option<NameScript> {
    let mut latin = false;
    let mut kana = false;
    let mut hangul = false;
    let mut han = false;
    let mut other: Option<NameScript> = None;
    for ch in value.chars().filter(|ch| ch.is_alphabetic()) {
        match letter_script(ch)? {
            NameScript::Latin => latin = true,
            NameScript::Kana => kana = true,
            NameScript::Hangul => hangul = true,
            NameScript::Han => han = true,
            script => {
                other = Some(match (other, script) {
                    (None, script) => script,
                    (
                        Some(NameScript::Arabic { extended: left }),
                        NameScript::Arabic { extended: right },
                    ) => NameScript::Arabic {
                        extended: left || right,
                    },
                    (Some(previous), script) if previous == script => script,
                    _ => return None,
                });
            }
        }
    }
    match (other, kana, hangul, han) {
        (Some(script), false, false, false) => Some(script),
        (Some(_), ..) => None,
        // Japanese writes kana beside kanji; Korean writes Hangul beside
        // hanja. No language writes kana and Hangul together.
        (None, true, true, _) => None,
        (None, true, false, _) => Some(NameScript::Kana),
        (None, false, true, _) => Some(NameScript::Hangul),
        (None, false, false, true) => Some(NameScript::Han),
        (None, false, false, false) => latin.then_some(NameScript::Latin),
    }
}

/// The language a country's catalog names are corroborated as, used only to
/// settle a script several languages write.
fn country_language(country: &str) -> Option<&'static str> {
    Some(match country.trim().to_ascii_uppercase().as_str() {
        "JP" => "jpn",
        "KR" => "kor",
        "CN" | "TW" | "HK" | "MO" | "SG" => "zho",
        "RU" => "rus",
        "UA" => "ukr",
        "BG" => "bul",
        "RS" => "srp",
        "MK" => "mkd",
        "IR" => "fas",
        "PK" => "urd",
        _ => return None,
    })
}

/// Whether `language` writes names in `script`. For Latin this is only the
/// romanizations release groups name titles by, so a country cannot turn an
/// English-looking name into a German or French one.
fn language_writes(language: &str, script: NameScript) -> bool {
    match script {
        NameScript::Latin => matches!(language, "jpn" | "kor"),
        NameScript::Kana => language == "jpn",
        NameScript::Hangul => language == "kor",
        NameScript::Han => matches!(language, "jpn" | "zho"),
        NameScript::Cyrillic => matches!(language, "rus" | "ukr" | "bul" | "srp" | "mkd"),
        NameScript::Arabic { .. } => matches!(language, "ara" | "fas" | "urd"),
        NameScript::Greek | NameScript::Hebrew | NameScript::Thai => false,
        NameScript::Georgian | NameScript::Armenian => false,
    }
}

/// The language (ISO 639-2/T) an alias that carries no language tag is
/// attributed to, from the script it is written in, or `None` when the script
/// does not settle it.
///
/// Catalogs serve some aliases untagged (alternative titles that carry only a
/// country), so this is what lets a search language reach them. The rule:
///
/// * A script only one search language writes settles it: kana is Japanese,
///   Hangul Korean, and Greek, Hebrew, Thai, Georgian and Armenian their own
///   language. Arabic letters default to Arabic; a letter of the Persian or
///   Urdu alphabets leaves the name open.
/// * Han characters without kana are not Japanese by default: a kanji-only
///   Japanese name and a Chinese name are written alike, and untagged Han
///   aliases are as often a Chinese market's title. Cyrillic is shared by
///   Russian, Ukrainian, Bulgarian, Serbian and Macedonian. Latin letters
///   name no language at all. All three stay unattributed.
/// * `country`, when the catalog supplies one, only corroborates: it settles
///   a shared script for the language that country names titles in (Han with
///   `JP` is Japanese, with `CN` or `TW` Chinese; Cyrillic with `UA` is
///   Ukrainian; Arabic letters with `IR` are Persian), and a Latin name with
///   `JP` or `KR` is read as a romanization. A country whose language does not
///   write the name's script is ignored (kana with `CN` is still Japanese),
///   and a country is never required.
pub fn untagged_name_language(value: &str, country: Option<&str>) -> Option<&'static str> {
    let script = name_script(value)?;
    if let Some(language) = country
        .and_then(country_language)
        .filter(|language| language_writes(language, script))
    {
        return Some(language);
    }
    match script {
        NameScript::Kana => Some("jpn"),
        NameScript::Hangul => Some("kor"),
        NameScript::Greek => Some("ell"),
        NameScript::Hebrew => Some("heb"),
        NameScript::Thai => Some("tha"),
        NameScript::Georgian => Some("kat"),
        NameScript::Armenian => Some("hye"),
        NameScript::Arabic { extended: false } => Some("ara"),
        NameScript::Arabic { extended: true }
        | NameScript::Han
        | NameScript::Cyrillic
        | NameScript::Latin => None,
    }
}

/// Preserve diacritics and native letters; normalize only representation and
/// word separators. Remaining combining marks belong to the preceding letter.
pub fn normalize_title_spelling(value: &str) -> String {
    let mut result = String::new();
    for ch in value.nfkc().flat_map(char::to_lowercase) {
        if is_word_separator(ch) {
            if !result.ends_with(' ') && !result.is_empty() {
                result.push(' ');
            }
        } else if ch.is_alphanumeric() || is_combining_mark(ch) {
            result.push(ch);
        }
    }
    result.trim().to_string()
}

/// Punctuation and whitespace that end a word. Checked before the
/// alphanumeric test: the modifier letter apostrophe (U+02BC), the recommended
/// Ukrainian apostrophe (`пʼять`), is a letter to Unicode, but it separates
/// words here the same way the ASCII and typographic apostrophes do, so every
/// spelling of the apostrophe is one lookup form. The decorative `∞` inside a
/// name (`Kettle∞Line`) separates words too; hearts and stars do not, since
/// catalog names glue with them as often as they separate.
fn is_word_separator(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(
            ch,
            '∞' | '.'
                | ','
                | ':'
                | ';'
                | '-'
                | '_'
                | '/'
                | '\\'
                | '&'
                | '+'
                | '('
                | ')'
                | '['
                | ']'
                | '{'
                | '}'
                | '\''
                | '"'
                | '!'
                | '?'
                | '~'
                | '\u{02bc}'
                | '’'
                | '‘'
                | '“'
                | '”'
                | '–'
                | '—'
                | '−'
                | '・'
                | '。'
                | '、'
        )
}

/// Articles a catalog writes at the end of a name (`Lantern, The`). The
/// lookup form moves them back to the front so both spellings are one key.
const TRAILING_ARTICLES: &[&str] = &["a", "an", "the"];

/// Spellings a release name and the catalog write for the same name, folded
/// to one on both sides: `ё` reads as `е` (`Алёша`/`Алеша`), and a diacritic on
/// a Latin letter is dropped (`réveil`/`reveil`). Diacritics on other scripts'
/// letters stay.
fn fold_interchangeable_spellings(value: &str) -> std::borrow::Cow<'_, str> {
    if value.is_ascii() {
        return std::borrow::Cow::Borrowed(value);
    }
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            'ё' => out.push('е'),
            'Ё' => out.push('Е'),
            other => out.push(other),
        }
    }
    let mut folded = String::with_capacity(out.len());
    let mut last_ascii_letter = false;
    for ch in out.nfd() {
        if is_combining_mark(ch) {
            if last_ascii_letter {
                continue;
            }
        } else {
            last_ascii_letter = ch.is_ascii_alphabetic();
        }
        folded.push(ch);
    }
    std::borrow::Cow::Owned(folded.nfc().collect())
}

/// The catalog's lookup form for one name: [`normalize_title_spelling`] with a
/// trailing article moved to the front.
///
/// This is *the* normalizer. Release/import resolution keys its identities on
/// this form, the persisted search projection stores it verbatim, and the UI's
/// lenient form ([`title_search_lenient_form`]) is derived from it rather than
/// computed by a second routine. Native letters and the diacritics of
/// non-Latin scripts survive: two such spellings that differ only by an accent
/// are equated by collation, not by throwing the accent away.
///
/// Distinct from `catalog_sort_key`, which *drops* leading articles for
/// display ordering. Reordering is reversible and identity-preserving;
/// dropping is not.
///
/// Two spellings release names write interchangeably with the catalog's are
/// folded first (see [`fold_interchangeable_spellings`]).
pub fn title_lookup_form(value: &str) -> String {
    lookup_form_as_written(&fold_interchangeable_spellings(value))
}

/// The lookup form without the [`fold_interchangeable_spellings`] step: the
/// name's own letters, for a comparison that must tell `ä` from `a`.
fn lookup_form_as_written(value: &str) -> String {
    let mut tokens = normalize_title_spelling(value)
        .split_whitespace()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if tokens.len() < 2 {
        return tokens.join(" ");
    }
    if let Some(article) = tokens.last().cloned()
        && TRAILING_ARTICLES.contains(&article.as_str())
    {
        tokens.pop();
        let mut reordered = vec![article];
        reordered.extend(tokens);
        return reordered.join(" ");
    }
    tokens.join(" ")
}

/// The lookup form of `value` written without its word-internal apostrophes,
/// when it has any: `Cartographer's Key` gives `cartographers key`.
///
/// Release names usually drop an apostrophe, while [`title_lookup_form`]
/// reads one as a word break (`cartographer s key`), so a matcher offers this
/// spelling beside the lookup form. It never replaces it: stored keys stay put,
/// and a release that keeps the apostrophe still meets the lookup form. Only an
/// apostrophe between two letters or digits is dropped; a quote around a word
/// still separates it.
pub fn title_lookup_form_without_apostrophes(value: &str) -> Option<String> {
    let chars = value.nfkc().collect::<Vec<_>>();
    let mut elided = String::with_capacity(value.len());
    let mut changed = false;
    for (index, ch) in chars.iter().copied().enumerate() {
        let joins_word = matches!(ch, '\'' | '\u{2019}' | '\u{02bc}')
            && index > 0
            && chars[index - 1].is_alphanumeric()
            && chars
                .get(index + 1)
                .is_some_and(|next| next.is_alphanumeric());
        if joins_word {
            changed = true;
        } else {
            elided.push(ch);
        }
    }
    if !changed {
        return None;
    }
    let form = title_lookup_form(&elided);
    (!form.is_empty() && form != title_lookup_form(value)).then_some(form)
}

/// The words a release name writes where a catalog name in `language` has
/// `&`: that language's own conjunction, then English `and`.
///
/// English is always offered because release names are sanitized in English:
/// a literal `&` in one is read as `and` whatever the title's language. A
/// language without an entry, or no language, gives `and` alone, so a short
/// word such as `e` or `y` is a conjunction only for a name tagged with the
/// language that uses it.
pub fn ampersand_words(language: Option<&str>) -> &'static [&'static str] {
    let language = language
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-");
    let root = language.split('-').next().unwrap_or("");
    AMPERSAND_WORDS
        .iter()
        .find(|(codes, _)| codes.contains(&root))
        .map_or(&["and"], |(_, words)| words)
}

/// Each language's `&` words, keyed by the codes a catalog tags it with.
const AMPERSAND_WORDS: &[(&[&str], &[&str])] = &[
    (&["de", "deu", "ger"], &["und", "and"]),
    (&["fr", "fra", "fre"], &["et", "and"]),
    (&["es", "spa"], &["y", "and"]),
    (&["it", "ita", "pt", "por", "pob"], &["e", "and"]),
    (&["nl", "nld", "dut"], &["en", "and"]),
    (&["sv", "swe"], &["och", "and"]),
    (
        &["da", "dan", "nb", "nob", "nn", "nno", "no", "nor"],
        &["og", "and"],
    ),
    (&["fi", "fin"], &["ja", "and"]),
    (&["pl", "pol"], &["i", "and"]),
    (&["cs", "ces", "cze"], &["a", "and"]),
    (&["hu", "hun"], &["és", "and"]),
    (&["ro", "ron", "rum"], &["și", "and"]),
    (&["tr", "tur"], &["ve", "and"]),
    (&["el", "ell", "gre"], &["και", "and"]),
    (&["ru", "rus", "bg", "bul", "sr", "srp"], &["и", "and"]),
    (&["uk", "ukr"], &["і", "and"]),
];

/// Whether `word`, a word of a [`title_lookup_form`], is one that
/// [`ampersand_words`] gives for `language`.
pub fn is_ampersand_word(word: &str, language: Option<&str>) -> bool {
    ampersand_words(language)
        .iter()
        .any(|written| ampersand_lookup_word(written) == word)
}

/// Every language's own `&` word as a [`title_lookup_form`] writes it, with
/// the codes that language is tagged by. `and` belongs to all of them.
pub fn ampersand_lookup_words() -> impl Iterator<Item = (&'static str, &'static str)> {
    AMPERSAND_WORDS
        .iter()
        .map(|(codes, words)| (codes[0], ampersand_lookup_word(words[0])))
}

/// The lookup form drops a Latin letter's diacritic.
fn ampersand_lookup_word(word: &'static str) -> &'static str {
    match word {
        "és" => "es",
        "și" => "si",
        other => other,
    }
}

/// `value` with every `&` written as each of [`ampersand_words`] for
/// `language`, one spelling per word. Empty when the name has no `&`.
pub fn ampersand_written_forms(value: &str, language: Option<&str>) -> Vec<String> {
    if !value.contains('&') {
        return Vec::new();
    }
    ampersand_words(language)
        .iter()
        .map(|word| value.replace('&', &format!(" {word} ")))
        .collect()
}

/// A German name with its umlauts and `ß` written out (`Die Müller Straße` as
/// `Die Mueller Strasse`), the way release groups commonly name it. `None`
/// when the name has none of those letters, or is not tagged German: `ü` is
/// not `ue` in Turkish or Spanish.
pub fn german_written_out_form(value: &str, language: Option<&str>) -> Option<String> {
    if profile(language, TitleScript::Latin) != Some("de") {
        return None;
    }
    let mut written = String::with_capacity(value.len());
    let mut changed = false;
    for ch in value.nfc() {
        let letters = match ch {
            'ä' => "ae",
            'ö' => "oe",
            'ü' => "ue",
            'ß' => "ss",
            'Ä' => "Ae",
            'Ö' => "Oe",
            'Ü' => "Ue",
            'ẞ' => "SS",
            other => {
                written.push(other);
                continue;
            }
        };
        written.push_str(letters);
        changed = true;
    }
    changed.then_some(written)
}

/// The form a person typing into the library search box is matched against:
/// [`normalize_title_spelling`] with diacritics folded away and two
/// affordances a keyboard needs.
///
/// The deliberate differences from [`title_lookup_form`]:
///
/// * Combining marks are dropped (NFD, then discard), so `muller` finds
///   `Müller` without the typist reaching for an umlaut. The lookup form keeps
///   them, because `ano` and `año` are different words and identity matching
///   must not conflate them.
/// * `ß` becomes `ss`. NFD leaves it alone — it has no decomposition — so a
///   searcher typing `Strasse` would otherwise never reach `Straße` in this
///   lane. The lookup form keeps `ß`; the German phonebook collation key is
///   what equates the two spellings for identity matching.
/// * `&` becomes the word `and`, because that is what people type.
/// * Every other symbol the normalizer does not list as a separator (`#`,
///   `%`, `@`, …) becomes a space rather than vanishing, so `Title#2` is two
///   tokens to a searcher. The lookup form leaves them out entirely; changing
///   that would move every resolver key.
/// * Runs of single characters are joined (`s h i e l d` -> `shield`), so an
///   initialism typed either way finds the title.
///
/// No article reordering: a searcher typing `lantern` expects a prefix hit on
/// `Lantern, The`, and reordering would demote it to a substring hit.
pub fn title_search_lenient_form(value: &str) -> String {
    let mut widened = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch == '&' {
            widened.push_str(" and ");
        } else if ch.is_alphanumeric() || is_combining_mark(ch) || ch.is_whitespace() {
            widened.push(ch);
        } else {
            widened.push(' ');
        }
    }
    let mut stripped = String::with_capacity(widened.len());
    for ch in normalize_title_spelling(&widened)
        .nfd()
        .filter(|ch| !is_combining_mark(*ch))
    {
        // `normalize_title_spelling` has already lowercased, so `ẞ` arrives
        // here as `ß`.
        if ch == 'ß' {
            stripped.push_str("ss");
        } else {
            stripped.push(ch);
        }
    }
    collapse_initialisms(&stripped)
}

/// A deliberately loose spelling of a name, for asking whether two names
/// denote the same thing rather than for looking anything up.
///
/// NFKD, combining marks dropped, lowercased, and every run of anything that
/// is not a letter or digit collapsed to one space. So `Mein*Star`,
/// `Mein Star` and `Mein：Star` are one form, `I`ll` and `I'll` are one form,
/// and `Éclair` is `eclair`. Words stay apart, so a caller can still ask
/// whether one name is a leading run of another's words.
///
/// Never persist this form or key an index on it: it conflates spellings
/// that [`title_lookup_form`] keeps apart on purpose (`año` and `ano`). It
/// exists for the comparisons where a missed equality is the dangerous
/// outcome, such as refusing to read a franchise's own name as naming one of
/// its seasons.
pub fn title_identity_loose_form(value: &str) -> String {
    let mut result = String::with_capacity(value.len());
    let mut pending_space = false;
    for ch in value
        .nfkd()
        .filter(|ch| !is_combining_mark(*ch))
        .flat_map(char::to_lowercase)
    {
        if ch.is_alphanumeric() {
            if pending_space && !result.is_empty() {
                result.push(' ');
            }
            pending_space = false;
            result.push(ch);
        } else {
            pending_space = true;
        }
    }
    result
}

fn collapse_initialisms(raw: &str) -> String {
    let tokens = raw.split_whitespace().collect::<Vec<_>>();
    let is_initial = |token: &str| {
        token.chars().count() == 1 && token.chars().next().is_some_and(char::is_alphanumeric)
    };
    let mut collapsed: Vec<String> = Vec::with_capacity(tokens.len());
    let mut index = 0usize;
    while index < tokens.len() {
        if !is_initial(tokens[index]) {
            collapsed.push(tokens[index].to_string());
            index += 1;
            continue;
        }
        let start = index;
        while index < tokens.len() && is_initial(tokens[index]) {
            index += 1;
        }
        if index - start >= 2 {
            collapsed.push(tokens[start..index].concat());
        } else {
            collapsed.push(tokens[start].to_string());
        }
    }
    collapsed.join(" ")
}

/// Words that introduce a lower-case Roman numeral in a title.
const NUMERAL_CONTEXT_WORDS: &[&str] = &["part", "season", "chapter", "vol"];

/// Every number a name carries, in the shape the resolver guards on: bare
/// digit runs, plus Roman numerals tagged so `II` cannot be edited into `I`.
///
/// **Pass the name as written.** The Roman-numeral rule reads letter case, so
/// a lowercased lookup form answers differently from the source spelling, and
/// the two sides of one comparison must be fed the same way. The digit half
/// is case-free, so it does not care.
///
/// A token counts as a Roman numeral only when the Roman pattern matches *and*
/// one of these holds:
///
/// * every letter in it is upper case in the source — `Rocky II`, `Part III`;
/// * it is a run of one `i`, `v` or `x` directly after `part`, `season`,
///   `chapter` or `vol` — `part ii`, `season iv` is not a run and is caught by
///   the upper-case rule instead when written `IV`.
///
/// Without that, the pattern alone reads ordinary words as numerals: `mix` is
/// a valid Roman numeral (1009), and a spurious number in the guard splits a
/// title from its own aliases. Known residue: a name shouted in full upper
/// case (`MIX`) still reads as a numeral, because at that point the source
/// carries no signal to tell the two apart.
///
/// NFKC has already folded Unicode Roman numerals into the ASCII spelling by
/// the time a name reaches this.
pub fn title_numbers(value: &str) -> Vec<String> {
    static ROMAN: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"^m{0,3}(cm|cd|d?c{0,3})(xc|xl|l?x{0,3})(ix|iv|v?i{0,3})$")
            .expect("valid Roman numeral pattern")
    });

    fn word(token: &str) -> &str {
        token.trim_matches(|ch: char| !ch.is_alphanumeric())
    }

    let tokens = value.split_whitespace().collect::<Vec<_>>();
    let mut romans = Vec::new();
    for (position, token) in tokens.iter().enumerate() {
        let token = word(token);
        if token.is_empty() {
            continue;
        }
        let lowered = token.to_lowercase();
        if !ROMAN.is_match(&lowered) {
            continue;
        }
        let shouted = token
            .chars()
            .all(|ch| !ch.is_alphabetic() || ch.is_uppercase());
        let repeated_letter = lowered
            .chars()
            .next()
            .is_some_and(|first| matches!(first, 'i' | 'v' | 'x'))
            && lowered.chars().all(|ch| lowered.starts_with(ch));
        let after_context = position > 0
            && NUMERAL_CONTEXT_WORDS
                .iter()
                .any(|marker| word(tokens[position - 1]).eq_ignore_ascii_case(marker));
        if shouted || (repeated_letter && after_context) {
            romans.push(format!("roman:{lowered}"));
        }
    }

    value
        .split(|ch: char| !ch.is_numeric())
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .chain(romans)
        .collect()
}

/// [`title_numbers`] with consecutive all-digit numbers joined into one
/// (`Portmere 1 2 3` and `Portmere 123` both read `123`). This is the numbers
/// guard the spelling comparison applies.
pub fn title_numbers_folded(value: &str) -> Vec<String> {
    let mut folded: Vec<String> = Vec::new();
    let mut previous_digits = false;
    for number in title_numbers(value) {
        let digits = !number.is_empty() && number.chars().all(|ch| ch.is_ascii_digit());
        match folded.last_mut() {
            Some(last) if digits && previous_digits => last.push_str(&number),
            _ => folded.push(number),
        }
        previous_digits = digits;
    }
    folded
}

/// [`title_numbers_folded`] as one comparable string, for a persisted column
/// and an index. Order follows [`title_numbers_folded`], which is what the
/// in-memory guard compares, so equality of this key is equality of that
/// guard.
///
/// Takes the name as written, for the reason [`title_numbers`] gives.
pub fn title_numbers_key(value: &str) -> String {
    title_numbers_folded(value).join("\u{1f}")
}

/// Fingerprint of the collation data this build will produce sort keys with.
///
/// Persisting [`title_spelling_key`] output is only sound while the ICU/CLDR
/// data behind it is unchanged: an `icu_collator` bump can silently move every
/// stored key, and a lookup computed with new data would then miss rows
/// written with the old. Rather than trusting a hand-maintained constant, this
/// hashes the actual sort keys of a probe corpus across every profile the
/// catalog uses. Any change to the data, the strength options, or the profile
/// list moves the fingerprint, and the consumer that stamped its rows with the
/// old one rebuilds them.
///
/// This is what makes persisting [`title_spelling_key`] output sound: the
/// keys are stored *with* this stamp, and a mismatch is a rebuild rather than
/// a silent miss.
///
/// Limitation: the probes are a sample, so a data change that leaves every
/// probe's key byte-identical while moving some other name's key is not
/// detected. The dependency versions below narrow that: the build script
/// reads `icu_collator` and `icu_collator_data` out of `Cargo.lock` and they
/// go into the hash, so a crate bump moves the fingerprint whether or not the
/// probes notice. What neither covers is a data change with no version change,
/// which the registry does not permit for a published crate.
///
/// The index also persists the romanization key, so the fingerprint hashes
/// every registered [`LanguageRules`] set's tag and its probes' keys; each
/// set's probes exercise every rule it has. Changing a rule changes some
/// probe's key and rebuilds the index.
pub fn title_collation_data_version() -> &'static str {
    static VERSION: LazyLock<String> =
        LazyLock::new(|| title_spelling_fingerprint(title_normalization::RULES));
    VERSION.as_str()
}

/// Bumped whenever the fingerprint must move for a reason its probes cannot
/// show, so every installed index rebuilds once.
const TITLE_SPELLING_SEED: &[u8] = b"title-spelling-collation-v6";

pub(crate) fn title_spelling_fingerprint(romanization: &[&dyn LanguageRules]) -> String {
    title_spelling_fingerprint_seeded(TITLE_SPELLING_SEED, COLLATION_PROFILES, romanization)
}

fn title_spelling_fingerprint_seeded(
    seed: &[u8],
    profiles: &[&'static str],
    romanization: &[&dyn LanguageRules],
) -> String {
    const PROBES: &[&str] = &[
        "muller",
        "müller",
        "strasse",
        "straße",
        "grüße",
        "le cœur de chloé",
        "майский вечер",
        "ґанок їжака",
        "流浪地球2",
        "ガラスの城",
        "한글",
    ];
    let mut hasher = blake3::Hasher::new();
    hasher.update(seed);
    hasher.update(env!("SCRYER_ICU_COLLATOR_VERSIONS").as_bytes());
    for tag in profiles {
        hasher.update(tag.as_bytes());
        for probe in PROBES {
            match title_spelling_key(probe, tag) {
                Some(key) => {
                    hasher.update(&(key.len() as u32).to_le_bytes());
                    hasher.update(&key);
                }
                None => {
                    hasher.update(b"\xff");
                }
            }
        }
    }
    for rules in romanization {
        hasher.update(rules.equivalence_tag().as_bytes());
        for probe in rules.probes() {
            let key = rules.fold(probe);
            hasher.update(&(key.len() as u32).to_le_bytes());
            hasher.update(key.as_bytes());
        }
    }
    hasher.finalize().to_hex()[..16].to_string()
}

/// Every profile tag [`title_spelling_profiles`] can return. Kept next to it:
/// a new tag there must be added here or the fingerprint stops covering it.
pub const COLLATION_PROFILES: &[&str] = &[
    "sv",
    "latin-accents",
    "en",
    "de",
    "fr",
    "es",
    "it",
    "pt",
    "ru",
    "uk",
    "ja",
    "ko",
    "zh",
    "und",
    "de-u-co-phonebk",
];

type MatchCollator = Arc<CollatorBorrowed<'static>>;
static COLLATOR_CACHE: LazyLock<Mutex<HashMap<&'static str, MatchCollator>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn collator(tag: &'static str) -> Option<MatchCollator> {
    if let Some(cached) = COLLATOR_CACHE.lock().ok()?.get(tag) {
        return Some(cached.clone());
    }
    let mut options = CollatorOptions::default();
    // Ukrainian stays at primary strength: its tailoring gives `ґ` and `ї`
    // primary weights of their own (the root order files them under `г` and
    // `і` with a mark), so primary already keeps every Ukrainian letter apart
    // and equates only case and marks such as stress accents.
    options.strength = Some(match tag {
        "ru" => Strength::Secondary,
        "ja" | "ko" | "zh" => Strength::Tertiary,
        _ => Strength::Primary,
    });
    let locale: Locale = tag.parse().ok()?;
    let value = Arc::new(Collator::try_new(locale.into(), options).ok()?);
    COLLATOR_CACHE.lock().ok()?.insert(tag, value.clone());
    Some(value)
}

fn profile(language: Option<&str>, script: TitleScript) -> Option<&'static str> {
    let language = language
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-");
    let root = language.split('-').next().unwrap_or("");
    match root {
        "en" | "eng" => Some("en"),
        "sv" | "swe" => Some("sv"),
        "de" | "deu" | "ger" => Some("de"),
        "fr" | "fra" | "fre" => Some("fr"),
        "es" | "spa" => Some("es"),
        "it" | "ita" => Some("it"),
        "pt" | "por" | "pob" => Some("pt"),
        "ru" | "rus" => Some("ru"),
        "uk" | "ukr" => Some("uk"),
        "ja" | "jpn" => Some("ja"),
        "ko" | "kor" => Some("ko"),
        "zh" | "zho" | "chi" => Some("zh"),
        _ if script == TitleScript::Latin => Some("und"),
        _ => None,
    }
}

/// Profiles used for a catalog spelling. Discovery and proof must use the
/// same collations, including the German phonebook expansion fallback.
pub fn title_spelling_profiles(value: &str, language: Option<&str>) -> Vec<&'static str> {
    let script = title_script(value);
    let Some(tag) = profile(language, script) else {
        return Vec::new();
    };
    if script == TitleScript::Other
        || (script == TitleScript::Cyrillic && !matches!(tag, "ru" | "uk"))
        || (script == TitleScript::Cjk && !matches!(tag, "ja" | "ko" | "zh"))
    {
        return Vec::new();
    }
    let mut profiles = vec![tag];
    if script == TitleScript::Latin {
        profiles.push("latin-accents");
        if tag == "de" {
            profiles.push("de-u-co-phonebk");
        }
    }
    profiles
}

/// Lookup key for spelling discovery. Never use catalog-sort keys here: their
/// article handling has different semantics.
///
/// These bytes are only comparable against keys written by the same collation
/// data. Persisting them is sound only alongside
/// [`title_collation_data_version`], which fingerprints that data so a
/// projection written by another build is rebuilt rather than silently
/// mis-compared; `title_search_meta.collation_version` is where the projection
/// records it.
pub fn title_spelling_key(value: &str, profile: &'static str) -> Option<Vec<u8>> {
    if profile == "latin-accents" {
        return Some(
            value
                .nfd()
                .filter(|ch| !is_combining_mark(*ch))
                .collect::<String>()
                .into_bytes(),
        );
    }
    let mut key = Vec::new();
    collator(profile)?.write_sort_key_to(value, &mut key).ok()?;
    Some(key)
}

/// `None` means no supported profile/data; callers must not turn that failure
/// into an unguarded fuzzy match. Inputs are complete normalized title strings.
pub fn compare_title_spelling(
    left: &str,
    right: &str,
    language: Option<&str>,
) -> Option<SpellingEquivalence> {
    if left == right {
        return Some(SpellingEquivalence::Exact);
    }
    let script = title_script(right);
    let left_script = title_script(left);
    if script == TitleScript::Other {
        return None;
    }
    if left_script != script {
        // Two scripts are comparable only through a rule set that reads the
        // catalog name in one and the observed name in the other.
        let rules = title_normalization::rules_for(language)
            .filter(|rules| rules.observed_script() == left_script)?;
        let agrees = romanization_agrees(rules, left, right, language)?;
        return agrees.then(|| SpellingEquivalence::Locale(rules.equivalence_tag()));
    }
    let profiles = title_spelling_profiles(right, language);
    if profiles.is_empty() {
        return None;
    }
    for tag in profiles.into_iter().filter(|tag| *tag != "latin-accents") {
        if title_spelling_key(left, tag)? == title_spelling_key(right, tag)? {
            return Some(SpellingEquivalence::Locale(tag));
        }
    }
    if let Some(rules) = title_normalization::rules_for(language)
        && rules.observed_script() == script
        && romanization_agrees(rules, left, right, language) == Some(true)
    {
        return Some(SpellingEquivalence::Locale(rules.equivalence_tag()));
    }
    Some(SpellingEquivalence::Different)
}

/// Whether an observed name's keys meet the catalog name's romanization key,
/// read from the name as written and from its lookup form (`ё` as `yo` and as
/// `e`). `None` when the rule set refuses the catalog name.
fn romanization_agrees(
    rules: &dyn LanguageRules,
    observed: &str,
    catalog: &str,
    language: Option<&str>,
) -> Option<bool> {
    let folded = fold_interchangeable_spellings(catalog);
    let keys = [
        romanization_key(catalog, language),
        romanization_key(&folded, language),
    ];
    if keys.iter().all(Option::is_none) {
        return None;
    }
    let observed = title_normalization::observed_keys(rules, observed);
    Some(keys.iter().flatten().any(|key| observed.contains(key)))
}

/// Candidate equivalence for identity resolution. Accent omission is not a
/// linguistic equality: callers must prove that no other local title claims
/// the equivalent spelling before accepting it.
pub fn compare_title_spelling_for_resolution(
    left: &str,
    right: &str,
    language: Option<&str>,
) -> Option<SpellingEquivalence> {
    let result = compare_title_spelling(left, right, language)?;
    if result == SpellingEquivalence::Different
        && title_script(left) == TitleScript::Latin
        && title_script(right) == TitleScript::Latin
        && title_spelling_key(left, "latin-accents") == title_spelling_key(right, "latin-accents")
    {
        return Some(SpellingEquivalence::Locale("latin-accents"));
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ampersand_lookup_words_are_the_lookup_forms_of_the_written_words() {
        for (codes, words) in AMPERSAND_WORDS {
            for word in *words {
                assert_eq!(title_lookup_form(word), ampersand_lookup_word(word));
                assert!(is_ampersand_word(&title_lookup_form(word), Some(codes[0])));
            }
            for code in *codes {
                assert_eq!(ampersand_words(Some(code)), *words, "{code}");
            }
        }
        assert!(is_ampersand_word("and", None));
        assert!(!is_ampersand_word("und", None));
        assert!(!is_ampersand_word("e", Some("de")));
    }

    #[test]
    fn an_ampersand_is_written_as_the_conjunction_of_the_names_language() {
        for (language, expected) in [
            (None, vec!["Copper and Slate"]),
            (Some("en"), vec!["Copper and Slate"]),
            (Some("xx"), vec!["Copper and Slate"]),
            (Some("de"), vec!["Copper und Slate", "Copper and Slate"]),
            (Some("deu"), vec!["Copper und Slate", "Copper and Slate"]),
            (Some("fr-FR"), vec!["Copper et Slate", "Copper and Slate"]),
            (Some("es"), vec!["Copper y Slate", "Copper and Slate"]),
            (Some("pt_BR"), vec!["Copper e Slate", "Copper and Slate"]),
            (Some("ru"), vec!["Copper и Slate", "Copper and Slate"]),
        ] {
            let forms = ampersand_written_forms("Copper & Slate", language)
                .iter()
                .map(|form| form.split_whitespace().collect::<Vec<_>>().join(" "))
                .collect::<Vec<_>>();
            assert_eq!(forms, expected, "{language:?}");
        }
        assert!(ampersand_written_forms("Copper and Slate", Some("de")).is_empty());
        assert_eq!(
            title_lookup_form(&ampersand_written_forms("Copper&Slate", None)[0]),
            "copper and slate"
        );
    }
    use std::assert_matches;

    #[test]
    fn a_german_name_is_written_out_only_when_tagged_german() {
        for language in ["de", "deu", "ger", "de-AT"] {
            assert_eq!(
                german_written_out_form("Die Müller Straße", Some(language)).as_deref(),
                Some("Die Mueller Strasse"),
                "{language}"
            );
        }
        // Each mark as its own code point reads the same.
        assert_eq!(
            german_written_out_form("A\u{0308}rger im O\u{0308}l", Some("deu")).as_deref(),
            Some("Aerger im Oel")
        );
        for (name, language) in [
            ("Die Müller Straße", None),
            ("Die Müller Straße", Some("eng")),
            ("Güneşin Gülü", Some("tur")),
            ("Der Hafen", Some("deu")),
            ("Café am Hafen", Some("deu")),
        ] {
            assert_eq!(german_written_out_form(name, language), None, "{name}");
        }
        // What is searched is a spelling the matcher takes for the same name.
        let searched = german_written_out_form("Die Müller Straße", Some("deu")).unwrap();
        assert_matches!(
            compare_title_spelling(
                &title_lookup_form(&searched),
                &title_spelling_text("Die Müller Straße", &title_lookup_form("Die Müller Straße")),
                Some("deu")
            ),
            Some(SpellingEquivalence::Locale(_))
        );
    }

    #[test]
    fn swedish_resolution_keeps_collation_distinct_from_accent_omission() {
        assert_eq!(
            title_spelling_profiles("över atlanten", Some("swe")),
            vec!["sv", "latin-accents"]
        );
        assert_eq!(
            compare_title_spelling("over atlanten", "över atlanten", Some("swe")),
            Some(SpellingEquivalence::Different)
        );
        assert_eq!(
            compare_title_spelling_for_resolution("over atlanten", "över atlanten", Some("swe")),
            Some(SpellingEquivalence::Locale("latin-accents"))
        );
        assert_ne!(
            title_spelling_key("over atlanten", "sv"),
            title_spelling_key("över atlanten", "sv")
        );
        assert_eq!(
            title_spelling_key("over atlanten", "latin-accents"),
            title_spelling_key("över atlanten", "latin-accents")
        );
        assert_eq!(
            compare_title_spelling_for_resolution("oever atlanten", "över atlanten", Some("swe")),
            Some(SpellingEquivalence::Different)
        );
        assert_eq!(
            compare_title_spelling_for_resolution(
                "over atlanten 2",
                "över atlanten 3",
                Some("swe")
            ),
            Some(SpellingEquivalence::Different)
        );
    }

    #[test]
    fn title_identity_loose_form_collapses_punctuation_between_words() {
        for (left, right) in [
            ("[Lantern Verge] - [Mein*Star]", "Lantern Verge: Mein Star"),
            ("Cinder Atlas：Second Tide", "Cinder Atlas - Second Tide"),
            ("I`ll Hold the Lantern", "I'll Hold the Lantern"),
            ("I’ll Hold the Lantern", "I'll Hold the Lantern"),
            ("Éclair Verge", "eclair verge"),
            ("ＬＡＮＴＥＲＮ　ＶＥＲＧＥ", "Lantern Verge"),
        ] {
            assert_eq!(
                title_identity_loose_form(left),
                title_identity_loose_form(right),
                "{left} vs {right}"
            );
        }
        assert_eq!(
            title_identity_loose_form("[Lantern Verge] - [Mein*Star]"),
            "lantern verge mein star"
        );
        assert_eq!(title_identity_loose_form("  --  "), "");
        assert_ne!(
            title_identity_loose_form("Lantern Verge 2"),
            title_identity_loose_form("Lantern Verge")
        );
        assert_eq!(title_identity_loose_form("Фонарь"), "фонарь");
    }
    use crate::title_normalization::JAPANESE_ROMANIZATION_TAG;
    use crate::title_normalization::japanese::{FoldedWith, JapaneseRomanization, Switches};

    /// The Japanese rule set with its fold replaced, to show the fingerprint
    /// notices a fold change.
    struct FoldWith(fn(&str) -> String);

    impl LanguageRules for FoldWith {
        fn equivalence_tag(&self) -> &'static str {
            JapaneseRomanization.equivalence_tag()
        }
        fn applies_to(&self, language: &str) -> bool {
            JapaneseRomanization.applies_to(language)
        }
        fn sample_tags(&self) -> &'static [&'static str] {
            JapaneseRomanization.sample_tags()
        }
        fn script(&self) -> TitleScript {
            JapaneseRomanization.script()
        }
        fn fold(&self, value: &str) -> String {
            (self.0)(value)
        }
        fn probes(&self) -> &'static [&'static str] {
            JapaneseRomanization.probes()
        }
    }

    #[test]
    fn japanese_romanization_variance_is_one_spelling() {
        for (left, right) in [
            (
                "hagane no renkinjutsushi saigo no gasshou wo utau toki no hikari to kage no uta",
                "hagane no renkinjutsushi saigo no gassho o utau toki no hikari to kage no uta",
            ),
            ("yuusha no shimbun", "yusha no shinbun"),
            ("toukyou monogatari", "tōkyō monogatari"),
            ("hoshizora de wa nemurenai", "hoshizora dewa nemurenai"),
            ("hoshizora dewa nemurenai", "hoshizora de wa nemurenai"),
            ("kumori to wa iwanai", "kumori towa iwanai"),
            ("kumori towa iwanai", "kumori to wa iwanai"),
            ("machi ni wa kaeranai", "machi niwa kaeranai"),
            ("machi niwa kaeranai", "machi ni wa kaeranai"),
            ("sorairo e wa todokanai", "sorairo ewa todokanai"),
            ("sorairo ewa todokanai", "sorairo e wa todokanai"),
        ] {
            for language in ["x-jat", "ja", "jpn", "ja-Latn"] {
                assert_eq!(
                    compare_title_spelling(left, right, Some(language)),
                    Some(SpellingEquivalence::Locale(JAPANESE_ROMANIZATION_TAG)),
                    "{language}: {left} / {right}"
                );
            }
        }
    }

    #[test]
    fn roman_numerals_are_read_from_the_source_spelling() {
        // Upper case in the source is the signal.
        assert_eq!(title_numbers("Rocky II"), vec!["roman:ii".to_string()]);
        assert_eq!(title_numbers("Part III"), vec!["roman:iii".to_string()]);
        assert_eq!(title_numbers("Season IV"), vec!["roman:iv".to_string()]);
        // Lower case needs a counting word in front of a single-letter run.
        assert_eq!(title_numbers("part ii"), vec!["roman:ii".to_string()]);
        assert_eq!(title_numbers("vol iii"), vec!["roman:iii".to_string()]);
        assert_eq!(title_numbers("chapter x"), vec!["roman:x".to_string()]);
        // Ordinary words are not numerals, whatever the pattern says. `mix`
        // parses as 1009 and used to poison the guard.
        for word in [
            "Mix",
            "Did",
            "Mid",
            "Dim",
            "Civil",
            "The Mix Tape",
            "A Civil Action",
        ] {
            assert!(
                title_numbers(word).is_empty(),
                "{word} must not read as a numeral"
            );
        }
        // Neither is a lower-case numeral with no counting word.
        assert!(title_numbers("rocky ii").is_empty());
        // Digits never depend on case.
        assert_eq!(title_numbers("Rocky 4"), vec!["4".to_string()]);
        assert_eq!(title_numbers("Blade Runner 2049"), vec!["2049".to_string()]);
        // The guard that started all this: II cannot be edited into I.
        assert_ne!(title_numbers("Rocky II"), title_numbers("Rocky I"));
    }

    #[test]
    fn the_numbers_key_is_the_folded_guard() {
        assert_eq!(
            title_numbers_folded("Portmere 1 2 3"),
            vec!["123".to_string()]
        );
        assert_eq!(
            title_numbers_key("Portmere 1 2 3"),
            title_numbers_key("Portmere 123")
        );
        assert_eq!(
            title_numbers_key("Portmere 1 2 3"),
            title_numbers_folded("Portmere 123").join("\u{1f}")
        );
        assert_ne!(
            title_numbers_key("Portmere 12"),
            title_numbers_key("Portmere 123")
        );
    }

    #[test]
    fn the_lenient_form_folds_eszett_and_the_lookup_form_keeps_it() {
        assert_eq!(title_search_lenient_form("Straße"), "strasse");
        assert_eq!(title_search_lenient_form("Strasse"), "strasse");
        assert_eq!(title_lookup_form("Straße"), "straße");
        assert_ne!(title_lookup_form("Strasse"), title_lookup_form("Straße"));
        // Folding is confined to ß; other German spellings stay distinct in
        // the lookup form and are equated by the phonebook collation instead.
        assert_eq!(title_search_lenient_form("Grüße"), "grusse");
    }

    #[test]
    fn romanization_folding_stays_off_other_languages_and_other_names() {
        // Folding is scoped to Japanese-romanized names.
        assert_eq!(
            compare_title_spelling("yuusha no shimbun", "yusha no shinbun", Some("eng")),
            Some(SpellingEquivalence::Different)
        );
        // And it never equates two different names.
        assert_eq!(
            compare_title_spelling("hikari no uta", "kage no uta", Some("x-jat")),
            Some(SpellingEquivalence::Different)
        );
    }

    #[test]
    fn a_latin_spelling_agrees_with_a_russian_name_only_through_its_rule_set() {
        let russian = Some(SpellingEquivalence::Locale(
            title_normalization::RUSSIAN_ROMANIZATION_TAG,
        ));
        // Observed name on the left, catalog name on the right.
        for language in ["ru", "rus", "ru-RU"] {
            assert_eq!(
                compare_title_spelling("iiskra v nochi", "иискра в ночи", Some(language)),
                russian,
                "{language}"
            );
        }
        assert_eq!(
            compare_title_spelling_for_resolution("zhukhar 7", "жухарь 7", Some("ru")),
            russian
        );
        // Another transliteration of the same letters is not folded.
        for observed in ["zhuhar", "zhuxar", "juhar", "zhukharr"] {
            assert_eq!(
                compare_title_spelling(observed, "жухарь", Some("ru")),
                None,
                "{observed}"
            );
        }
        // A different name, an extra word, a missing word.
        for observed in ["iskra", "iiskra", "iiskra v nochi dva", "tikhiy"] {
            assert_eq!(
                compare_title_spelling(observed, "иискра в ночи", Some("ru")),
                None,
                "{observed}"
            );
        }
        // Only a Russian catalog name is read this way, and only in this
        // direction.
        for language in [None, Some("uk"), Some("bg"), Some("eng"), Some("ja")] {
            assert_eq!(
                compare_title_spelling("iiskra", "иискра", language),
                None,
                "{language:?}"
            );
        }
        assert_eq!(compare_title_spelling("иискра", "iiskra", Some("ru")), None);
        // A catalog name the rule set refuses has no key to agree with.
        assert_eq!(compare_title_spelling("gabur", "ґабур", Some("ru")), None);
        // Two Cyrillic spellings are still compared as Cyrillic.
        assert_eq!(
            compare_title_spelling("искра", "иискра", Some("ru")),
            Some(SpellingEquivalence::Different)
        );
        // And two Latin spellings of a Russian-tagged name gain nothing.
        assert_eq!(
            compare_title_spelling("iiskra", "iskra", Some("ru")),
            Some(SpellingEquivalence::Different)
        );
        // The Japanese rule set still reads only Latin against Latin.
        assert_eq!(
            compare_title_spelling("hoshikage", "ほしかげ", Some("ja")),
            None
        );
    }

    #[test]
    fn collation_fingerprint_covers_the_romanization_fold() {
        let current = title_spelling_fingerprint(title_normalization::RULES);
        assert_eq!(current, title_collation_data_version());
        // No fold at all, and the fold without its word join (what it did
        // before names split into words and joined became one key), both
        // persist different keys, so the fingerprint must move for each. The
        // Japanese rule set's own tests turn off every other rule in turn.
        let no_fold: fn(&str) -> String = |value| value.to_string();
        assert_ne!(current, title_spelling_fingerprint(&[&FoldWith(no_fold)]));
        let unjoined = Switches::one_rule_off()
            .into_iter()
            .find_map(|(rule, switches)| (rule == "word join").then_some(switches))
            .expect("the word join is a rule");
        assert_ne!(
            current,
            title_spelling_fingerprint(&[&FoldedWith(unjoined)])
        );
        assert_eq!(
            JapaneseRomanization.fold("gasshou wo shimbun sampo"),
            "gasshooshinbunsanpo"
        );
        assert_eq!(
            JapaneseRomanization.fold("kāsan onīsan sūji onēsan"),
            "kasanonisansujionesan"
        );
    }

    #[test]
    fn interchangeable_spellings_share_a_lookup_form() {
        assert_eq!(title_lookup_form("Kettle∞Line"), "kettle line");
        assert_eq!(
            title_lookup_form("Réveil Doré"),
            title_lookup_form("Reveil Dore")
        );
        assert_eq!(title_lookup_form("Алёша"), title_lookup_form("Алеша"));
        // Hearts and stars still glue, and accents on other scripts stay.
        assert_eq!(title_lookup_form("Dream♥Line"), "dreamline");
        assert_ne!(title_lookup_form("Йорк"), title_lookup_form("Иорк"));
    }

    #[test]
    fn the_fingerprint_moves_off_every_v2_stamp() {
        let current = title_collation_data_version();
        // The stamp the v2 fold wrote with this build's collation data.
        assert_ne!(current, "a50088d190aa24f7");
        // And the seed alone moves it, whatever the collation data.
        assert_ne!(
            current,
            title_spelling_fingerprint_seeded(
                b"title-spelling-collation-v2",
                COLLATION_PROFILES,
                title_normalization::RULES
            )
        );
    }

    #[test]
    fn the_fingerprint_covers_every_registered_rule_set() {
        struct Other;
        impl LanguageRules for Other {
            fn equivalence_tag(&self) -> &'static str {
                "zz-latn"
            }
            fn applies_to(&self, language: &str) -> bool {
                language == "zz"
            }
            fn sample_tags(&self) -> &'static [&'static str] {
                &["zz"]
            }
            fn script(&self) -> TitleScript {
                TitleScript::Latin
            }
            fn fold(&self, value: &str) -> String {
                value.replace('q', "k")
            }
            fn probes(&self) -> &'static [&'static str] {
                &["qara"]
            }
        }
        let with_other: &[&dyn LanguageRules] = &[&JapaneseRomanization, &Other];
        assert_ne!(
            title_spelling_fingerprint(with_other),
            title_spelling_fingerprint(title_normalization::RULES)
        );
    }

    #[test]
    fn word_spacing_folds_only_inside_the_japanese_lane() {
        for (left, right) in [
            ("hoshizora de wa nemurenai", "hoshizora dewa nemurenai"),
            ("kumori to wa iwanai", "kumori towa iwanai"),
        ] {
            for language in [Some("eng"), None] {
                assert_eq!(
                    compare_title_spelling(left, right, language),
                    Some(SpellingEquivalence::Different),
                    "{language:?}: {left} / {right}"
                );
            }
        }
    }

    #[test]
    fn a_wa_word_joins_like_any_other_word() {
        // A `wa` particle, or `wa` inside a word, joins its neighbours through
        // the word join: a romanized name written as one word or two is one
        // name.
        assert_eq!(
            compare_title_spelling("minato kawa", "minatokawa", Some("x-jat")),
            Some(SpellingEquivalence::Locale(JAPANESE_ROMANIZATION_TAG))
        );
        assert_eq!(
            compare_title_spelling("sora wa aoi", "sorawa aoi", Some("x-jat")),
            Some(SpellingEquivalence::Locale(JAPANESE_ROMANIZATION_TAG))
        );
        assert_eq!(
            compare_title_spelling("hoshizora de wa", "hoshizora dewa", Some("x-jat")),
            Some(SpellingEquivalence::Locale(JAPANESE_ROMANIZATION_TAG))
        );
    }

    #[test]
    fn multilingual_equivalents_and_distinctions() {
        for (language, left, right) in [
            ("en", "Ｔｈｅ　Harbor", "the harbor"),
            ("de", "Die zwei Paepste", "Die zwei Päpste"),
            ("de", "Goetter ueber der Strasse", "Götter über der Straße"),
            ("fr", "Le coeur de Chloe", "Le cœur de Chloé"),
            ("es", "El ultimo dia", "El último día"),
            ("it", "L’amore in città", "L'amore in citta"),
            ("pt", "Coracao de acucar", "Coração de açúcar"),
            ("ru", "Маи\u{306}скии\u{306} вечер", "Майский вечер"),
            ("zh", "流浪地球２", "流浪地球2"),
            ("ja", "ｶﾞﾗｽの城", "ガラスの城"),
            ("ko", "한글", "한글"),
        ] {
            let result = compare_title_spelling(
                &normalize_title_spelling(left),
                &normalize_title_spelling(right),
                Some(language),
            );
            assert_matches!(
                result,
                Some(SpellingEquivalence::Exact | SpellingEquivalence::Locale(_)),
                "{language}: {left} / {right}: {result:?}"
            );
        }
        for (language, left, right) in [
            ("es", "ano", "año"),
            ("ru", "маи", "май"),
            ("ja", "かく", "がく"),
            ("ja", "つき", "っき"),
            ("ko", "달", "탈"),
            ("zh", "大地", "天地"),
        ] {
            assert_eq!(
                compare_title_spelling(left, right, Some(language)),
                Some(SpellingEquivalence::Different),
                "{language}: {left} / {right}"
            );
        }
        assert_eq!(compare_title_spelling("harbor", "hаrbor", Some("en")), None);
        assert_eq!(compare_title_spelling("かく", "がく", Some("ru")), None);
        assert_eq!(compare_title_spelling("маи", "май", Some("ja")), None);
    }

    #[test]
    fn ukrainian_collation_data_is_bundled_and_tailored() {
        // An unknown locale silently falls back to the root order, so a
        // `Some` key alone proves nothing. The Ukrainian tailoring is what
        // gives `ґ` and `ї` their own primary weights; root and Russian file
        // them under `г` and `і`, so under root `ґа` sorts before `гя`.
        let order = |tag: &'static str, left: &str, right: &str| {
            let left = title_spelling_key(left, tag).expect("key");
            let right = title_spelling_key(right, tag).expect("key");
            left.cmp(&right)
        };
        assert_eq!(order("uk", "ґа", "гя"), std::cmp::Ordering::Greater);
        assert_eq!(order("und", "ґа", "гя"), std::cmp::Ordering::Less);
        assert_eq!(order("uk", "їа", "ія"), std::cmp::Ordering::Greater);
        assert_eq!(order("und", "їа", "ія"), std::cmp::Ordering::Less);
        assert_ne!(
            title_spelling_key("ґанок їжака", "uk"),
            title_spelling_key("ґанок їжака", "ru")
        );
    }

    #[test]
    fn ukrainian_names_use_the_ukrainian_profile() {
        for language in ["uk", "ukr", "uk-UA", "UKR"] {
            assert_eq!(
                title_spelling_profiles("Вигадана річка", Some(language)),
                vec!["uk"],
                "{language}"
            );
        }
        // Cyrillic without a Cyrillic-language tag still has no profile.
        assert!(title_spelling_profiles("Вигадана річка", Some("pl")).is_empty());

        for (left, right) in [
            // Stress accents and case are not spelling differences.
            ("За\u{301}мок на ґа\u{301}нку", "замок на ґанку"),
            ("ЇЖАК І ЄНОТ", "їжак і єнот"),
            // A decomposed `ї` is the same letter.
            ("і\u{308}жак", "їжак"),
        ] {
            let result = compare_title_spelling(
                &normalize_title_spelling(left),
                &normalize_title_spelling(right),
                Some("uk"),
            );
            assert_matches!(
                result,
                Some(SpellingEquivalence::Exact | SpellingEquivalence::Locale("uk")),
                "{left} / {right}: {result:?}"
            );
        }
        for (left, right) in [
            ("гава", "ґава"),
            ("іжак", "їжак"),
            ("синій", "сіній"),
            ("есень", "єсень"),
            ("мій", "міи"),
        ] {
            assert_eq!(
                compare_title_spelling(left, right, Some("uk")),
                Some(SpellingEquivalence::Different),
                "{left} / {right}"
            );
        }
    }

    #[test]
    fn the_apostrophe_free_spelling_joins_only_word_internal_apostrophes() {
        for apostrophe in ['\'', '\u{2019}', '\u{02bc}'] {
            assert_eq!(
                title_lookup_form_without_apostrophes(&format!(
                    "Wren Halloway and the Cartographer{apostrophe}s Key"
                ))
                .as_deref(),
                Some("wren halloway and the cartographers key"),
                "{apostrophe:?}"
            );
        }
        assert_eq!(
            title_lookup_form_without_apostrophes("Тінь м'ятного саду").as_deref(),
            Some("тінь мятного саду")
        );
        assert_eq!(
            title_lookup_form_without_apostrophes("Tavern 'Copper' Kettle").as_deref(),
            None
        );
        assert_eq!(title_lookup_form_without_apostrophes("Copper Kettle"), None);
        // The existing lookup form is unchanged.
        assert_eq!(
            title_lookup_form("Cartographer's Key"),
            "cartographer s key"
        );
    }

    #[test]
    fn ukrainian_apostrophes_in_the_lookup_form() {
        // A word-internal apostrophe is written with the ASCII, the
        // typographic or the modifier-letter mark; all separate words, so
        // every spelling is one key.
        for apostrophe in ['\'', '\u{2019}', '\u{02bc}'] {
            assert_eq!(
                title_lookup_form(&format!("Тінь м{apostrophe}ятного саду")),
                "тінь м ятного саду",
                "{apostrophe:?}"
            );
        }
        assert_eq!(
            title_search_lenient_form("Тінь м\u{02bc}ятного саду"),
            title_search_lenient_form("Тінь м'ятного саду")
        );
    }

    #[test]
    fn every_profile_a_name_can_select_is_fingerprinted() {
        // The fingerprint only covers `COLLATION_PROFILES`; a tag `profile()`
        // or the phonebook fallback can return outside it would persist keys
        // no fingerprint change ever invalidates.
        let languages = [
            None,
            Some(""),
            Some("en"),
            Some("eng"),
            Some("en-GB"),
            Some("de"),
            Some("deu"),
            Some("ger"),
            Some("fr"),
            Some("fra"),
            Some("fre"),
            Some("es"),
            Some("spa"),
            Some("it"),
            Some("ita"),
            Some("pt"),
            Some("por"),
            Some("pob"),
            Some("pt_BR"),
            Some("ru"),
            Some("rus"),
            Some("uk"),
            Some("ukr"),
            Some("uk-UA"),
            Some("ja"),
            Some("jpn"),
            Some("ja-Latn"),
            Some("x-jat"),
            Some("ko"),
            Some("kor"),
            Some("zh"),
            Some("zho"),
            Some("chi"),
            Some("zh-Hant"),
            Some("pl"),
            Some("und"),
        ];
        let scripts = [
            TitleScript::Latin,
            TitleScript::Cyrillic,
            TitleScript::Cjk,
            TitleScript::Other,
        ];
        let names = [
            "Lantern Orchard",
            "Müller Straße",
            "Вигадана річка",
            "ガラスの城",
            "한글",
            "Ελληνικά",
        ];
        for language in languages {
            for script in scripts {
                if let Some(tag) = profile(language, script) {
                    assert!(
                        COLLATION_PROFILES.contains(&tag),
                        "{language:?} {script:?} -> {tag}"
                    );
                }
            }
            for name in names {
                for tag in title_spelling_profiles(name, language) {
                    assert!(
                        COLLATION_PROFILES.contains(&tag),
                        "{language:?} {name} -> {tag}"
                    );
                }
            }
        }
    }

    /// The romanization axes a catalog and a release group each choose
    /// independently for one Japanese name. Every pair here is the same name,
    /// so a consumer that resolves one spelling must resolve all of them.
    ///
    /// Measured and not folded, and so not asserted here: kunrei-shiki
    /// consonants (`si`/`shi`, `ti`/`chi`, `tu`/`tsu`, `zi`/`ji`, `sya`/`sha`,
    /// `hu`/`fu`), the particles written `ha`/`wa` and `he`/`e`, `dzu`/`zu`,
    /// `v`/`b` for katakana `v`, the syllabic apostrophe in `jun'ichi`, and
    /// hyphenation. Release groups overwhelmingly write Hepburn, so those stay
    /// out of the fold rather than widening it. What the fold's own doc
    /// comment promises and the code does not deliver is pinned separately, in
    /// `the_fold_covers_every_spelling_its_doc_claims`.
    #[test]
    fn japanese_romanization_folds_the_axes_it_implements() {
        for (axis, left, right) in [
            // Long o: macron, `ou`, `oo` and bare are one vowel.
            (
                "macron o against ou",
                "toukyou monogatari",
                "tōkyō monogatari",
            ),
            (
                "macron o against bare",
                "tokyo monogatari",
                "tōkyō monogatari",
            ),
            ("ou against bare", "gasshou no uta", "gassho no uta"),
            ("oo against bare", "gasshoo no uta", "gassho no uta"),
            ("ou against oo", "gasshou no uta", "gasshoo no uta"),
            // The same `ou` inside ordinary words, which is where a group
            // meets it rather than in a constructed stem.
            ("ou in sayounara", "sayounara no uta", "sayonara no uta"),
            ("ou against oo in ohayou", "ohayou no uta", "ohayoo no uta"),
            // A long vowel that opens the word, where the `oo` spelling is the
            // one a group reaches for. All three spellings of Ōsaka agree.
            ("word-initial oo", "oosaka monogatari", "osaka monogatari"),
            (
                "word-initial macron against oo",
                "ōsaka monogatari",
                "oosaka monogatari",
            ),
            (
                "word-initial macron against bare",
                "ōsaka monogatari",
                "osaka monogatari",
            ),
            // Long u: macron, `uu` and bare.
            ("macron u against uu", "yuusha no uta", "yūsha no uta"),
            ("macron u against bare", "yusha no uta", "yūsha no uta"),
            ("uu against bare", "yuusha no uta", "yusha no uta"),
            // The particle written `wo` and the particle written `o`.
            ("wo particle", "hikari wo utau", "hikari o utau"),
            // `m` before a labial is the same syllable as `n`.
            ("m before b", "yuusha no shimbun", "yusha no shinbun"),
            ("m before p", "sempai no uta", "senpai no uta"),
            // Several axes at once, which is what a real name looks like.
            (
                "every axis together",
                "saigo no gasshou wo utau yuusha no shimbun",
                "saigo no gassho o utau yūsha no shinbun",
            ),
        ] {
            for language in ["x-jat", "ja", "jpn", "ja-Latn"] {
                let result = compare_title_spelling(left, right, Some(language));
                assert_matches!(
                    result,
                    Some(SpellingEquivalence::Exact | SpellingEquivalence::Locale(_)),
                    "{language} / {axis}: {left} / {right}: {result:?}"
                );
            }
        }

        // The axes no diacritic fold can answer — a doubled vowel, a particle
        // spelled two ways, a labial `m` — are the romanization lane's own, so
        // they must be reported as such and not merely equated by collation.
        for (axis, left, right) in [
            ("ou against bare", "gasshou no uta", "gassho no uta"),
            ("oo against bare", "gasshoo no uta", "gassho no uta"),
            ("uu against bare", "yuusha no uta", "yusha no uta"),
            ("ou in sayounara", "sayounara no uta", "sayonara no uta"),
            ("word-initial oo", "oosaka monogatari", "osaka monogatari"),
            ("wo particle", "hikari wo utau", "hikari o utau"),
            ("m before b", "yuusha no shimbun", "yusha no shinbun"),
            ("m before p", "sempai no uta", "senpai no uta"),
        ] {
            assert_eq!(
                compare_title_spelling(left, right, Some("x-jat")),
                Some(SpellingEquivalence::Locale(JAPANESE_ROMANIZATION_TAG)),
                "{axis}: {left} / {right} is the romanization lane's answer"
            );
        }

        // A circumflex is the other way a macron gets typed, and the
        // transliteration tag an anime catalog actually carries reads it. The
        // plain `ja` tag does not; that inconsistency is pinned in
        // `doubled_long_vowels_fold_for_every_vowel`.
        assert_matches!(
            compare_title_spelling("tôkyô monogatari", "tōkyō monogatari", Some("x-jat")),
            Some(SpellingEquivalence::Exact | SpellingEquivalence::Locale(_)),
            "a circumflex is a macron under the romanization tag"
        );

        // The fold equates spellings of one name, never two names. A vowel
        // length that is the whole difference between two words stays a
        // difference.
        for (left, right) in [
            ("hikari no uta", "kage no uta"),
            ("yuusha no uta", "yuurei no uta"),
            ("toukyou monogatari", "toukyou monogatori"),
        ] {
            assert_eq!(
                compare_title_spelling(left, right, Some("x-jat")),
                Some(SpellingEquivalence::Different),
                "{left} / {right} are different names"
            );
        }
    }

    /// Where the Japanese romanization fold did less than its own doc comment
    /// says. It claims to fold "long vowels written with a macron, doubled, or
    /// bare (`Gasshō` / `Gasshou` / `Gassho`), the `wo`/`o` particle, and `m`
    /// before a labial (`Shimbun` / `Shinbun`)". Two of those three are
    /// narrower in the code than in the sentence.
    ///
    /// *Doubled long vowels.* The macron arm folds all five vowels; the
    /// doubling arm matches only `('o', 'u' | 'o')` and `('u', 'u')`. So `ā`
    /// equals `a` while `aa` does not:
    ///
    /// * `okāsan` folds to `okasan`, `okaasan` stays `okaasan`
    /// * `nīsan` folds to `nisan`, `niisan` stays `niisan`
    /// * `onēsan` folds to `onesan`, `oneesan` stays `oneesan`
    ///
    /// Long `e` written `ei` is not read as a long vowel at all, so `sensei`,
    /// `sensee` and `sensē` are three spellings of one word that compare as
    /// three different words; so do `keiki` and `kēki`. This is the harder
    /// half: `ei` is a true diphthong in some words, so folding it costs
    /// precision. That cost is already being paid by the rule next to it — the
    /// `ou` arm equates `koui` (行為) with `koi` (恋), two unrelated words — so
    /// consistency with the rest of the fold is not an argument for leaving
    /// `ei` alone.
    ///
    /// *`m` before a labial.* The arm matches `('m', Some('b' | 'p'))`. `m` is
    /// itself a labial, so `mm` is missed and `Gumma`, the traditional Hepburn
    /// spelling of 群馬, does not reach `Gunma`.
    ///
    /// Ignored until the code covers what the sentence promises; the
    /// assertions below are what it should answer.
    #[test]
    #[ignore = "doubled aa/ii/ee, long e written ei, and m before m are not folded; see the comment above"]
    fn the_fold_covers_every_spelling_its_doc_claims() {
        for (axis, language, left, right) in [
            (
                "macron a against aa",
                "x-jat",
                "okaasan no uta",
                "okāsan no uta",
            ),
            (
                "aa against bare",
                "x-jat",
                "okaasan no uta",
                "okasan no uta",
            ),
            (
                "macron i against ii",
                "x-jat",
                "niisan no uta",
                "nīsan no uta",
            ),
            ("ii against bare", "x-jat", "niisan no uta", "nisan no uta"),
            (
                "macron e against ee",
                "x-jat",
                "oneesan no uta",
                "onēsan no uta",
            ),
            (
                "ee against bare",
                "x-jat",
                "oneesan no uta",
                "onesan no uta",
            ),
            // Long e written `ei`, the Hepburn spelling and so the one a
            // group ships.
            (
                "ei against macron e",
                "x-jat",
                "sensei no uta",
                "sensē no uta",
            ),
            ("ei against ee", "x-jat", "sensei no uta", "sensee no uta"),
            (
                "ee against macron e",
                "x-jat",
                "sensee no uta",
                "sensē no uta",
            ),
            ("ei against macron e in keiki", "x-jat", "keiki", "kēki"),
            // `m` before `m`, which is a labial like `b` and `p`.
            ("m before m", "x-jat", "gumma no uta", "gunma no uta"),
            // And a circumflex should read as a macron under every Japanese
            // tag, not only `x-jat`.
            ("circumflex", "ja", "tôkyô monogatari", "tōkyō monogatari"),
        ] {
            assert_matches!(
                compare_title_spelling(left, right, Some(language)),
                Some(SpellingEquivalence::Exact | SpellingEquivalence::Locale(_)),
                "{axis} under {language}: {left} / {right}"
            );
        }
    }

    #[test]
    fn untagged_name_language_reads_scripts_one_language_writes() {
        for (name, language) in [
            ("ほしぞらのかなた", "jpn"),
            ("ハーバーランタン", "jpn"),
            ("星空のカナタ", "jpn"),
            ("ハーバー Lantern 2", "jpn"),
            ("항구의 등불", "kor"),
            ("Φανός του Λιμανιού", "ell"),
            ("פנס הנמל", "heb"),
            ("โคมไฟท่าเรือ", "tha"),
            ("ნავსადგურის ფარანი", "kat"),
            ("Նավահանգստի լապտեր", "hye"),
            ("فانوس الميناء", "ara"),
        ] {
            assert_eq!(untagged_name_language(name, None), Some(language), "{name}");
        }
    }

    #[test]
    fn untagged_name_language_leaves_shared_scripts_open() {
        for name in [
            // Han without kana: a kanji-only Japanese name or a Chinese one.
            "星空彼方",
            // Cyrillic: Russian, Ukrainian, Bulgarian, Serbian, Macedonian.
            "Фонарь гавани",
            // Latin names no language.
            "Harbor Lantern",
            "Hoshizora no Kanata",
            // A Persian-alphabet letter leaves Arabic letters open.
            "چراغ بندر",
            // Kana and Hangul together, and a script outside the table.
            "ほし 항구",
            "बंदरगाह",
            "",
            "2024",
        ] {
            assert_eq!(untagged_name_language(name, None), None, "{name:?}");
        }
    }

    #[test]
    fn untagged_name_language_takes_a_country_only_as_corroboration() {
        assert_eq!(untagged_name_language("星空彼方", Some("JP")), Some("jpn"));
        assert_eq!(untagged_name_language("星空彼方", Some("tw")), Some("zho"));
        assert_eq!(untagged_name_language("星空彼方", Some("KR")), None);
        assert_eq!(
            untagged_name_language("Фонарь гавани", Some("UA")),
            Some("ukr")
        );
        assert_eq!(untagged_name_language("چراغ بندر", Some("IR")), Some("fas"));
        assert_eq!(
            untagged_name_language("Hoshizora no Kanata", Some("JP")),
            Some("jpn")
        );
        // A country never makes a Latin name a non-romanized language, and
        // never overrides a script its language does not write.
        assert_eq!(untagged_name_language("Harbor Lantern", Some("DE")), None);
        assert_eq!(untagged_name_language("Harbor Lantern", Some("RU")), None);
        assert_eq!(
            untagged_name_language("ほしぞらのかなた", Some("CN")),
            Some("jpn")
        );
        assert_eq!(
            untagged_name_language("항구의 등불", Some("JP")),
            Some("kor")
        );
    }
}
