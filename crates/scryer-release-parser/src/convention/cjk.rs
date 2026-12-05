//! Chinese and Japanese fansub branch:
//! `【Group】Title 第2季 第07话 [1080p][简繁内封]`,
//! `[Group][Title][07][1080p][CHS]`, `[Group] Title - 07 [GB]`.
//!
//! Layout: `【】`, `〖〗` and full-width brackets delimit like `[]`, and the
//! numbering words are split from the Han text around them before lexing.
//!
//! Numbering (the episode list is what counts; multi-episode and batch are
//! not told apart):
//! - `第N话/話/集/回/夜` and ranges `第01-12话` (Arabic or Han numerals);
//! - `第N季`, `N季`, `第N期`/`N期` (below 10 a season, otherwise an issue,
//!   i.e. an episode), `1-2季`;
//! - a bracket holding only a number after the title is the episode (a year
//!   in its own bracket is the year); `07v2`, `07 END`, `07(79)` and
//!   `17 - 总第83` read the episode (the absolute number is not kept: the
//!   identity holds one numbering);
//! - a bracketed range `01-12`, optionally with `合集`/`TV全集`;
//! - `S01 | 01-12`; ` - 07` between spaces;
//! - a parenthesised number right after a Japanese programme name, only when
//!   nothing else gives numbering.
//!
//! Languages: `简`/`簡`/`繁`/`CHS`/`CHT`/`GB`/`BIG5` and `双语` tags are
//! subtitles (Simplified and Traditional together give one `zho`; `简体双语`
//! records Chinese only); `国语`/`粤语`/`台配`/`中配`/`日配` are audio;
//! `无字幕`/`生肉`/`RAW` mean no subtitles; a bare `JPN`/`JP` records nothing.

use super::detect::{is_han, is_kana};
use super::{Numbering, Proposal, bracket_groups, push_unique};
use crate::lattice_attrs::conventions::subtitle;
use crate::lattice_attrs::words::LangWord;
use crate::lex::Token;
use crate::model::{ParseFamily, ReleaseIdentity};

// ---------------------------------------------------------------- numerals

const HAN_DIGITS: &str = "零〇一二两兩三四五六七八九十百";

fn han_int(s: &[char]) -> Option<u32> {
    let (mut total, mut cur) = (0u32, 0u32);
    for ch in s {
        let d = match ch {
            '零' | '〇' => Some(0),
            '一' => Some(1),
            '二' | '两' | '兩' => Some(2),
            '三' => Some(3),
            '四' => Some(4),
            '五' => Some(5),
            '六' => Some(6),
            '七' => Some(7),
            '八' => Some(8),
            '九' => Some(9),
            _ => None,
        };
        match (d, ch) {
            (Some(d), _) => cur = d,
            (None, '十') => {
                total += cur.max(1) * 10;
                cur = 0;
            }
            (None, '百') => {
                total += cur.max(1) * 100;
                cur = 0;
            }
            _ => return None,
        }
    }
    Some(total + cur)
}

/// A number at `i`: 1-4 ASCII digits or a run of Han numerals. (value, end, is_arabic)
fn number_at(s: &[char], i: usize) -> Option<(u32, usize, bool)> {
    let d = s[i.min(s.len())..]
        .iter()
        .take_while(|c| c.is_ascii_digit())
        .count();
    if d > 0 {
        if d > 4 {
            return None;
        }
        let v: String = s[i..i + d].iter().collect();
        return Some((v.parse().ok()?, i + d, true));
    }
    let h = s[i.min(s.len())..]
        .iter()
        .take_while(|c| HAN_DIGITS.contains(**c))
        .count();
    if h == 0 {
        return None;
    }
    Some((han_int(&s[i..i + h])?, i + h, false))
}

fn skip_space(s: &[char], mut i: usize) -> usize {
    while i < s.len() && s[i] == ' ' {
        i += 1;
    }
    i
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    Episodes(u32, u32),
    Season(u32),
    Seasons(u32, u32),
}

/// `第二季`, `第2季`, `2期`: one token that is exactly one season marker.
pub(crate) fn token_season(text: &str) -> Option<u32> {
    let s: Vec<char> = text.chars().collect();
    if s.is_empty() {
        return None;
    }
    match marker_at(&s, 0)? {
        (Mark::Season(n), end) if end == s.len() && (1..=50).contains(&n) => Some(n),
        _ => None,
    }
}

/// A `第…` / `N季` / `N期` marker starting at `i`: (mark, end).
fn marker_at(s: &[char], i: usize) -> Option<(Mark, usize)> {
    // `全两季`, `全3季`: all N seasons, i.e. seasons 1 to N.
    if s[i] == '全'
        && let Some((n, j, _)) = number_at(s, skip_space(s, i + 1))
        && s.get(skip_space(s, j)) == Some(&'季')
        && (2..=30).contains(&n)
    {
        return Some((Mark::Seasons(1, n), skip_space(s, j) + 1));
    }
    if s[i] == '第' {
        let j = skip_space(s, i + 1);
        let (n1, mut j, arabic1) = number_at(s, j)?;
        j = skip_space(s, j);
        let mut n2 = n1;
        if j < s.len() && "-~～、&".contains(s[j]) {
            let mut k = skip_space(s, j + 1);
            if s.get(k) == Some(&'第') {
                k += 1;
            }
            if let Some((v, end, _)) = number_at(s, skip_space(s, k)) {
                n2 = v;
                j = skip_space(s, end);
            }
        }
        let c = *s.get(j)?;
        let next_is_word = s.get(j + 1).is_some_and(|c| is_han(*c) || is_kana(*c));
        return match c {
            '话' | '話' | '集' | '回' | '夜' => {
                // An ordinal glued to a following word (`第二回転生`) is title text.
                if !arabic1 && next_is_word {
                    return None;
                }
                (n2 >= n1).then_some((Mark::Episodes(n1, n2), j + 1))
            }
            '季' => Some((
                if n2 > n1 {
                    Mark::Seasons(n1, n2)
                } else {
                    Mark::Season(n1)
                },
                j + 1,
            )),
            '期' => Some((
                if n1 >= 10 {
                    Mark::Episodes(n1, n1)
                } else {
                    Mark::Season(n1)
                },
                j + 1,
            )),
            _ => None,
        };
    }
    // `2季`, `2期`, `1-2季` with Arabic digits not glued to a preceding digit.
    if !s[i].is_ascii_digit() || (i > 0 && s[i - 1].is_ascii_digit()) {
        return None;
    }
    let (n1, j, _) = number_at(s, i)?;
    let mut j2 = skip_space(s, j);
    let mut n2 = n1;
    if j2 < s.len() && "-~".contains(s[j2]) {
        let k = skip_space(s, j2 + 1);
        if let Some((v, end, true)) = number_at(s, k)
            && s.get(skip_space(s, end)) == Some(&'季')
        {
            n2 = v;
            j2 = skip_space(s, end);
        }
    }
    match s.get(j2) {
        Some('季') if !s.get(j2 + 1).is_some_and(|c| "节節度".contains(*c)) => Some((
            if n2 > n1 {
                Mark::Seasons(n1, n2)
            } else {
                Mark::Season(n1)
            },
            j2 + 1,
        )),
        Some('期')
            if n2 == n1
                && !(i > 0 && is_han(s[i - 1]))
                && !s.get(j2 + 1).is_some_and(|c| "间間待".contains(*c)) =>
        {
            Some((
                if n1 >= 10 {
                    Mark::Episodes(n1, n1)
                } else {
                    Mark::Season(n1)
                },
                j2 + 1,
            ))
        }
        _ => None,
    }
}

// ---------------------------------------------------------------- pre-lex layout

/// Full-width and lenticular brackets delimit like `[]` / `()`, and the
/// numbering words are split from neighbouring Han text so each is its own token.
pub(crate) fn fold_brackets(name: &str, fold_latin: bool) -> String {
    // A name with a Latin season, part or cour phrase keeps the v2 text: its
    // numbering and title stay with the general season and cour readers.
    let words: Vec<String> = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_uppercase)
        .collect();
    let latin = latin_season_words(&words.iter().map(String::as_str).collect::<Vec<_>>());
    // With the fix, a name whose full-width brackets are its fields (two written
    // back to back, `】【`) folds them; one that only wraps its group keeps them.
    if latin && !(fold_latin && name.contains("】【")) {
        return name.to_string();
    }
    // A full-width bracket glued to the text before it (`Title【別名】`) is
    // title text, as on the general path; one after a space, a bracket or the start
    // is a field and folds to ASCII.
    let raw: Vec<char> = name.chars().collect();
    let mut folded_open = false;
    let s: Vec<char> = raw
        .iter()
        .enumerate()
        .map(|(i, &c)| match c {
            '【' | '〖' | '［' | '〔' | '（' => {
                folded_open = i == 0
                    || raw[i - 1].is_whitespace()
                    || matches!(
                        raw[i - 1],
                        ']' | ')' | '】' | '〗' | '］' | '〕' | '）' | '/' | '／'
                    );
                match (folded_open, c) {
                    (false, c) => c,
                    (true, '（') => '(',
                    (true, _) => '[',
                }
            }
            '】' | '〗' | '］' | '〕' | '）' => match (folded_open, c) {
                (false, c) => c,
                (true, '）') => ')',
                (true, _) => ']',
            },
            c => c,
        })
        .collect();
    // A Latin season phrase keeps its own words: only the brackets fold.
    if latin {
        return s.into_iter().collect();
    }
    let mut out = String::with_capacity(name.len() + 8);
    let mut i = 0;
    while i < s.len() {
        if let Some((_, end)) = marker_at(&s, i) {
            out.push(' ');
            out.extend(&s[i..end]);
            out.push(' ');
            i = end;
            continue;
        }
        for word in ["TV全集", "合集", "全集"] {
            let w: Vec<char> = word.chars().collect();
            if s[i..].starts_with(&w) {
                out.push(' ');
                out.extend(&w);
                out.push(' ');
                i += w.len();
                break;
            }
        }
        if i < s.len() {
            out.push(s[i]);
            i += 1;
        }
    }
    // The inserted spaces next to an existing separator are harmless to the lexer,
    // but keep the edges clean.
    out.trim().to_string()
}

/// `暗殺教室S2` / `TitleS2`: a season marker glued to the end of the title
/// (after Han or kana text, or after a lowercase letter, so `PS2`, `ATLAS2`
/// and `Atlas2` stay words) is split off, so the general season readers see
/// `S2` as its own token.
/// `[Title 第三部][第01-24话]`: a leading bracket that states a season or part
/// (`第三部`, `第2季`, `第二期`) names the work; a fansub group's name never
/// carries one.
pub(crate) fn leading_bracket_names_work(tokens: &[Token]) -> bool {
    let Some(range) = crate::parse::leading_release_group_token_range(tokens) else {
        return false;
    };
    tokens[range.start_token..range.end_token]
        .iter()
        .any(|token| {
            let s = chars_of(token);
            s.first() == Some(&'第')
                && number_at(&s, skip_space(&s, 1)).is_some_and(|(_, end, _)| {
                    matches!(s.get(skip_space(&s, end)), Some('部' | '季' | '期'))
                        && skip_space(&s, end) + 1 == s.len()
                })
        })
}

/// `Group★Title★07★1920x1080★AVC AAC MP4★繁體中文`: three or more stars
/// separate fields; each field reads as a bracket (`[Group][Title][07]…`).
pub(crate) fn star_fields(name: &str) -> String {
    // A name that opens with a bracket already states its fields in
    // brackets; its stars are part of words (`[ANi] Classic★Stars`).
    if name.matches('★').count() < 3
        || name.starts_with('★')
        || name.trim_start().starts_with(['[', '【'])
    {
        return name.to_string();
    }
    name.split('★')
        .map(str::trim)
        .filter(|field| !field.is_empty())
        .map(|field| format!("[{field}]"))
        .collect()
}

/// `01-12Fin`, `05-08TV`: a range with a fused end or TV marker reads as
/// `01-12 Fin`, `05-08 TV`. A marker glued to more text (`01-13TV全集`) stays.
pub(crate) fn split_range_suffix(name: &str) -> String {
    let s: Vec<char> = name.chars().collect();
    let mut out = String::with_capacity(name.len() + 4);
    let mut i = 0;
    while i < s.len() {
        out.push(s[i]);
        if s[i].is_ascii_digit() && s.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic()) {
            let suffix: String = s[i + 1..]
                .iter()
                .take_while(|c| c.is_ascii_alphabetic())
                .collect();
            let end = i + 1 + suffix.chars().count();
            let mut k = i;
            while k > 0 && s[k - 1].is_ascii_digit() {
                k -= 1;
            }
            let ranged = k >= 2 && matches!(s[k - 1], '-' | '~') && s[k - 2].is_ascii_digit();
            if ranged
                && matches!(suffix.to_ascii_uppercase().as_str(), "FIN" | "TV")
                && s.get(end).is_none_or(|c| !c.is_alphanumeric())
            {
                out.push(' ');
            }
        }
        i += 1;
    }
    out
}

pub(crate) fn split_glued_season(name: &str) -> String {
    // Another season statement in the name (`灵笼S2 / Ling Long 2nd Season - 12`)
    // already numbers it; the glued marker then stays title text.
    let stated = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_uppercase)
        .filter(|w| {
            matches!(w.as_str(), "SEASON" | "SEASONS")
                || crate::parse::parse_season_token(w).is_some()
        })
        .count();
    if stated > 1 {
        return name.to_string();
    }
    let s: Vec<char> = name.chars().collect();
    let mut out = String::with_capacity(name.len() + 4);
    for (i, &c) in s.iter().enumerate() {
        if c == 'S' && i > 0 {
            let before = s[i - 1];
            let digits: String = s[i + 1..]
                .iter()
                .take_while(|d| d.is_ascii_digit())
                .collect();
            let after = s.get(i + 1 + digits.len());
            let season = digits
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=30).contains(n) && digits.len() <= 2);
            if season.is_some()
                && (is_han(before) || is_kana(before) || before.is_ascii_lowercase())
                && after.is_none_or(|a| !a.is_alphanumeric())
            {
                out.push(' ');
            }
        }
        out.push(c);
    }
    out
}

// ---------------------------------------------------------------- numbering

/// Bonus of a branch reading over the shared recognisers' readings of the same name.
const BONUS: i32 = 36;

fn chars_of(token: &Token) -> Vec<char> {
    token.raw.chars().collect()
}

/// A bracket field that is only numbering: episodes (first, last).
fn field_episodes(text: &str) -> Option<(u32, u32, bool)> {
    let s: Vec<char> = text.trim().chars().collect();
    let (n1, mut j, true) = number_at(&s, 0)? else {
        return None;
    };
    // A year in its own bracket.
    if j == 4 && (1930..=2039).contains(&n1) {
        return None;
    }
    j = skip_space(&s, j);
    // `07v2`
    if s.get(j).is_some_and(|c| *c == 'v' || *c == 'V')
        && s.get(j + 1).is_some_and(char::is_ascii_digit)
    {
        j = skip_space(&s, j + 2);
    }
    if j == s.len() {
        return Some((n1, n1, false));
    }
    let rest: String = s[j..].iter().collect();
    let rest_t = rest.trim();
    // `07 END`, `07 Fin`, `07完`
    if [
        "END",
        "End",
        "end",
        "FIN",
        "Fin",
        "fin",
        "完",
        "Final",
        "最终话",
        "最終話",
        "最終回",
    ]
    .contains(&rest_t)
    {
        return Some((n1, n1, false));
    }
    // `07(79)`: episode with the absolute number in parentheses.
    if let Some(inner) = rest_t.strip_prefix('(').and_then(|r| r.strip_suffix(')'))
        && inner.trim().chars().all(|c| c.is_ascii_digit())
        && !inner.trim().is_empty()
    {
        return Some((n1, n1, false));
    }
    // `17 - 总第83`
    let r: Vec<char> = rest_t.chars().collect();
    if r.first() == Some(&'-') {
        let k = skip_space(&r, 1);
        if r.get(k).is_some_and(|c| *c == '总' || *c == '總') && r.get(k + 1) == Some(&'第') {
            return Some((n1, n1, false));
        }
        // `01-12`, `01-12话`, `01-12 合集`, `01-12 Fin`
        if let Some((n2, end, true)) = number_at(&r, k) {
            let tail: String = r[end..].iter().collect();
            let tail = tail
                .trim()
                .trim_start_matches(['话', '話', '集', '回'])
                .trim();
            let ok_tail = tail.is_empty()
                || [
                    "合集",
                    "全集",
                    "TV全集",
                    "Fin",
                    "FIN",
                    "END",
                    "完",
                    "精校合集",
                ]
                .contains(&tail)
                || tail.starts_with('v') && tail[1..].chars().all(|c| c.is_ascii_digit());
            if ok_tail && n2 > n1 && !(n1 >= 1900 && n2 >= 1900) {
                return Some((n1, n2, true));
            }
        }
    }
    None
}

/// The version of a one-episode field or dash number (`07v2` -> 2).
fn version_after(s: &[char], j: usize) -> Option<u32> {
    let j = skip_space(s, j);
    (s.get(j).is_some_and(|c| *c == 'v' || *c == 'V'))
        .then(|| s.get(j + 1).and_then(|c| c.to_digit(10)))
        .flatten()
}

fn field_version(text: &str) -> Option<u32> {
    let s: Vec<char> = text.trim().chars().collect();
    let (_, j, true) = number_at(&s, 0)? else {
        return None;
    };
    version_after(&s, j)
}

thread_local! {
    /// The season-marker token of the last branch reading that kept a
    /// season (for the title-plus-marker variant).
    static SEASON_MARKER: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    /// A year token the last season-and-episode reading spanned over
    /// (`Title Season 3 (2019) - 09`): the release year all the same.
    static SPAN_YEAR: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// The year token the last CJK season-and-episode reading spanned over.
pub(crate) fn span_year() -> Option<usize> {
    SPAN_YEAR.with(std::cell::Cell::get)
}

/// The season-marker token the last CJK reading stated a season from.
pub(crate) fn season_marker() -> Option<usize> {
    SEASON_MARKER.with(std::cell::Cell::get)
}

fn token_range_of(tokens: &[Token], start: usize, end: usize) -> Option<(usize, usize)> {
    let first = tokens
        .iter()
        .position(|t| t.span.end > start && t.span.start < end)?;
    let last = tokens
        .iter()
        .rposition(|t| t.span.end > start && t.span.start < end)?;
    Some((first, last))
}

pub(crate) fn numbering(tokens: &[Token], catalog: bool) -> Numbering {
    let mut out = Numbering::default();
    SEASON_MARKER.with(|m| m.set(None));
    SPAN_YEAR.with(|m| m.set(None));
    if tokens.is_empty() {
        return out;
    }
    let mut version: Option<u32> = None;
    let mut seasons: Vec<u32> = Vec::new();
    let mut episodes: Vec<u32> = Vec::new();
    let mut pieces: Vec<(usize, usize, bool)> = Vec::new();
    // 1. Marker words, one per token (the pre-lex pass split them out).
    for (index, token) in tokens.iter().enumerate() {
        let s = chars_of(token);
        if !s
            .first()
            .is_some_and(|c| *c == '第' || *c == '全' || c.is_ascii_digit())
        {
            continue;
        }
        let Some((mark, end)) = marker_at(&s, 0) else {
            continue;
        };
        if end < s.len() {
            continue;
        }
        let carries = matches!(mark, Mark::Episodes(..));
        match mark {
            Mark::Episodes(a, b) => episodes.extend(a..=b),
            Mark::Season(n) => {
                seasons.push(n);
                out.season_marks += 1;
            }
            Mark::Seasons(a, b) => {
                seasons.extend(a..=b);
                out.season_marks += 1;
            }
        }
        out.claimed.push((index, index));
        pieces.push((index, index, carries));
    }
    // `第01-12话` split by the lexer into `第01` and `12话`.
    for index in 0..tokens.len().saturating_sub(1) {
        let (a, b) = (chars_of(&tokens[index]), chars_of(&tokens[index + 1]));
        if a.first() != Some(&'第')
            || tokens[index + 1].separator_before != crate::lex::SeparatorKind::Hyphen
        {
            continue;
        }
        let joined: Vec<char> = a
            .iter()
            .chain(['-'].iter())
            .chain(b.iter())
            .copied()
            .collect();
        if let Some((Mark::Episodes(x, y), end)) = marker_at(&joined, 0)
            && end == joined.len()
        {
            episodes.extend(x..=y);
            out.claimed.push((index, index + 1));
            pieces.push((index, index + 1, true));
        }
    }
    // A Latin season, part or cour phrase (`2nd Season`, `S2`, `Season 3 Part 2`,
    // `Cour 2`) belongs to the general season and cour readers: the branch then
    // proposes no numbering at all, so those names decode as on the general path.
    // A numbered Latin season phrase before one episode number is the
    // exception: `S2 [06]`, `Season 2 - 18`, `2nd Season - 175` are that
    // episode of that season. Any other outcome keeps the general reading.
    let mut latin: Vec<(usize, usize, u32)> = Vec::new();
    if latin_season_phrase(tokens) {
        match latin_season_episode_scope(tokens) {
            Some(found) => latin = found,
            None => return out,
        }
    }
    let fallback = out.clone();
    for &(first, last, season) in &latin {
        seasons.push(season);
        out.season_marks += 1;
        out.latin_seasons.push((first, last));
        out.claimed.push((first, last));
        pieces.push((first, last, false));
    }
    // 2. Bracket fields holding only numbering, after the first bracket (the group).
    //    A name with a bracketed full date (`[1554][2026.11.01]`) keeps the v2
    //    reading: the lattice holds one identity, and the date is the daily one.
    let groups = bracket_groups(tokens);
    let dated = groups.iter().any(|&(first, last, square)| {
        square && full_date(&super::input_slice(tokens, first, last))
    });
    for (first, last, square) in groups {
        if dated || !square || first == 0 {
            continue;
        }
        let text = super::input_slice(tokens, first, last);
        if let Some((a, b, _range)) = field_episodes(&text) {
            if a == b {
                version = version.or(field_version(&text));
            }
            episodes.extend(a..=b);
            out.claimed.push((first, last));
            pieces.push((first, last, true));
        }
    }
    // 3. ` - 07` / ` - 01-12` between spaces, and `S01 | 01-12`.
    super::with_input(|input| {
        let s: Vec<(usize, char)> = input.char_indices().collect();
        let chars: Vec<char> = s.iter().map(|(_, c)| *c).collect();
        let byte = |i: usize| s.get(i).map_or(input.len(), |(b, _)| *b);
        for i in 0..chars.len() {
            let dash =
                chars[i] == '-' && i > 0 && chars[i - 1] == ' ' && chars.get(i + 1) == Some(&' ');
            let pipe = chars[i] == '|';
            if !(dash || pipe) {
                continue;
            }
            let k = skip_space(&chars, i + 1);
            let Some((n1, mut end, true)) = number_at(&chars, k) else {
                continue;
            };
            if end - k == 4 && (1930..=2039).contains(&n1) {
                continue;
            }
            let mut n2 = n1;
            if chars.get(end) == Some(&'-')
                && let Some((v, e2, true)) = number_at(&chars, end + 1)
                && v > n1
            {
                n2 = v;
                end = e2;
            }
            let dash_version = (n1 == n2).then(|| version_after(&chars, end)).flatten();
            if chars.get(end).is_some_and(|c| *c == 'v' || *c == 'V')
                && chars.get(end + 1).is_some_and(char::is_ascii_digit)
            {
                end += 2;
            }
            if !chars
                .get(end)
                .is_none_or(|c| *c == ' ' || *c == '[' || *c == '(' || *c == ']')
            {
                continue;
            }
            if pipe {
                // `S01 | 01-12`: the season right before the bar.
                let mut p = i;
                while p > 0 && chars[p - 1] == ' ' {
                    p -= 1;
                }
                let digits = chars[..p]
                    .iter()
                    .rev()
                    .take_while(|c| c.is_ascii_digit())
                    .count();
                if digits == 0
                    || digits > 2
                    || p < digits + 1
                    || !matches!(chars[p - digits - 1], 'S' | 's')
                {
                    continue;
                }
                let season: String = chars[p - digits..p].iter().collect();
                if let Ok(season) = season.parse::<u32>() {
                    seasons.push(season);
                }
                if let Some((a, _)) = token_range_of(tokens, byte(p - digits - 1), byte(p)) {
                    out.claimed.push((a, a));
                    pieces.push((a, a, false));
                }
            }
            if let Some((a, b)) = token_range_of(tokens, byte(k), byte(end)) {
                if out.claimed.iter().any(|(x, y)| *x <= b && a <= *y) {
                    continue;
                }
                version = version.or(dash_version);
                episodes.extend(n1..=n2);
                out.claimed.push((a, b));
                pieces.push((a, b, true));
            }
        }
    });
    // 4. `番組名(12)`: a parenthesised number after a Japanese programme name,
    //    only when nothing else gives numbering.
    if seasons.is_empty() && episodes.is_empty() {
        for (first, last, square) in bracket_groups(tokens) {
            if square || first != last || first == 0 {
                continue;
            }
            let prev_cjk = tokens[first - 1]
                .raw
                .chars()
                .last()
                .is_some_and(|c| is_han(c) || is_kana(c));
            if let Some(n) = super::ascii_number(&tokens[first].raw)
                && prev_cjk
                && (1..1000).contains(&n)
                && tokens[first].raw.len() <= 3
            {
                episodes.push(n);
                out.claimed.push((first, first));
                pieces.push((first, first, true));
                break;
            }
        }
    }
    seasons.sort_unstable();
    seasons.dedup();
    episodes.sort_unstable();
    episodes.dedup();
    let version = if episodes.len() == 1 { version } else { None };
    if !latin.is_empty() {
        let Some(first) = latin.iter().map(|l| l.0).min() else {
            return fallback;
        };
        let episode_pieces: Vec<_> = pieces.iter().filter(|p| p.2).copied().collect();
        let (Some(ep_first), Some(ep_last)) = (
            episode_pieces.iter().map(|p| p.0).min(),
            episode_pieces.iter().map(|p| p.1).max(),
        ) else {
            return fallback;
        };
        let [season] = seasons.as_slice() else {
            return fallback;
        };
        if episodes.len() != 1 || first > ep_first {
            return fallback;
        }
        let identity = ReleaseIdentity::StandardEpisodeIdentity {
            season: Some(*season),
            episode_numbers: episodes,
        };
        let identity_for_running = identity.clone();
        // `第2季 / 日本語 season2 / Latin Title Season 2 [01]`: when the last
        // ' / ' title before the last season phrase is a Latin one, the
        // reading starts at that phrase, so every title stays in front of it.
        let last_phrase = latin
            .iter()
            .map(|l| l.0)
            .filter(|s| *s < ep_first)
            .max()
            .unwrap_or(first);
        let first = if last_phrase > first
            && let Some((_, tail)) =
                super::input_slice(tokens, first, last_phrase).rsplit_once(" / ")
            && tail
                .split_whitespace()
                .filter(|w| w.chars().any(|c| c.is_ascii_alphabetic()))
                .count()
                >= 3
            && tail.chars().all(|c| c.is_ascii())
        {
            last_phrase
        } else {
            first
        };
        // A year between the season phrase and the episode is still the
        // release year (`Season 3 (2019) - 09`, `[4th Season][2026][09]`).
        if let Some(y) = (first + 1..ep_first).find(|&i| {
            !latin.iter().any(|l| l.0 <= i && i <= l.1)
                && tokens[i].normalized.len() == 4
                && super::ascii_number(&tokens[i].normalized)
                    .is_some_and(|y| (1930..=2039).contains(&y))
        }) {
            SPAN_YEAR.with(|m| m.set(Some(y)));
        }
        // The reading spans from the season phrase, so the title ends where
        // the season-pack reading ended it. With catalog context the catalog
        // names the title, and the narrow span is offered too (a known title
        // between the season phrase and the episode).
        out.proposals.push(Proposal {
            start: first,
            last: ep_last,
            family: ParseFamily::StandardEpisode,
            identity: identity.clone(),
            evidence: "conv:cjk_numbering",
            bonus: BONUS,
        });
        if catalog
            && let Some((start, last)) = super::identity_span(&pieces, &out.claimed)
            && start != first
        {
            out.proposals.push(Proposal {
                start,
                last,
                family: ParseFamily::StandardEpisode,
                identity,
                evidence: "conv:cjk_numbering",
                bonus: BONUS,
            });
        }
        // `Latin Title S2 - 漢字題 第二季 - 28`: a restated CJK title, after a
        // dash, between the Latin season phrase and a running number past
        // the first cour.
        if *season > 1
            && let ReleaseIdentity::StandardEpisodeIdentity { episode_numbers, .. } = &identity_for_running
            && let [episode] = episode_numbers.as_slice()
            && *episode > 12
            && ep_first == ep_last
            && tokens[ep_first].separator_before == crate::lex::SeparatorKind::Hyphen
            && let Some(phrase_last) = latin.iter().find(|l| l.0 == first).map(|l| l.1)
            // A dash restates the title; a slash between two names of one
            // season (`Title S02 / 漢字題 第二季 - 44`) keeps the season.
            && tokens.get(phrase_last + 1).is_some_and(|t| t.separator_before == crate::lex::SeparatorKind::Hyphen)
            && (phrase_last + 1..ep_first).any(|i| {
                !pieces.iter().any(|p| p.0 <= i && i <= p.1)
                    && tokens[i].raw.chars().any(|c| is_han(c) || is_kana(c))
            })
        {
            out.proposals.push(Proposal {
                start: ep_first,
                last: ep_last,
                family: ParseFamily::AnimeAbsolute,
                identity: ReleaseIdentity::AbsoluteIdentity {
                    absolute_episode_numbers: vec![*episode],
                    version,
                    season_hint: Some(*season),
                },
                evidence: "conv:cjk_numbering_season_hint",
                bonus: BONUS,
            });
        }
        let _ = ep_first;
        return out;
    }
    // A season marker before episode numbers that may be a running count
    // (season 2 and later, every episode past 12: `第2季 第30话`, `第三季 [40]`)
    // does not number them: the reading keeps the number as it stands and the
    // season travels as a hint (the marker still leaves the title and stays
    // available as a title variant). Season 1, or a run that starts within
    // the first cour (`第二季 [01-24]`), reads as season and episode.
    let season_over_abs = catalog && episodes.len() == 1;
    if let [season] = seasons.as_slice()
        && *season > 1
        && episodes.first().is_some_and(|e| *e > 12)
        && !season_over_abs
    {
        let season = *season;
        let Some((start, last)) = super::identity_span(&pieces, &out.claimed) else {
            return out;
        };
        if let [(marker, _, _)] = pieces
            .iter()
            .filter(|p| !p.2)
            .copied()
            .collect::<Vec<_>>()
            .as_slice()
        {
            SEASON_MARKER.with(|m| m.set(Some(*marker)));
        }
        out.proposals.push(Proposal {
            start,
            last,
            family: ParseFamily::AnimeAbsolute,
            identity: ReleaseIdentity::AbsoluteIdentity {
                absolute_episode_numbers: episodes,
                version,
                season_hint: Some(season),
            },
            evidence: "conv:cjk_numbering_season_hint",
            bonus: BONUS,
        });
        return out;
    }
    let Some((start, last)) = super::identity_span(&pieces, &out.claimed) else {
        return out;
    };
    let contiguous = episodes.len() >= 2 && episodes.windows(2).all(|w| w[1] == w[0] + 1);
    let (family, identity) = match (seasons.as_slice(), episodes.is_empty()) {
        ([], true) => return out,
        ([], false) => (
            ParseFamily::AnimeAbsolute,
            ReleaseIdentity::AbsoluteIdentity {
                absolute_episode_numbers: episodes,
                version,
                season_hint: None,
            },
        ),
        // A bounded run in one season is a range pack (`第二季 [01-12]`).
        ([season], false) if contiguous => (
            ParseFamily::EpisodeRangePack,
            ReleaseIdentity::RangePackIdentity {
                season: Some(*season),
                range_start: episodes[0],
                range_end: episodes[episodes.len() - 1],
            },
        ),
        ([season], false) => (
            ParseFamily::StandardEpisode,
            ReleaseIdentity::StandardEpisodeIdentity {
                season: Some(*season),
                episode_numbers: episodes,
            },
        ),
        (_, _) => (
            ParseFamily::SeasonPack,
            ReleaseIdentity::SeasonPackIdentity {
                seasons,
                is_partial: false,
                season_part: None,
                is_series_pack: false,
            },
        ),
    };
    if matches!(
        identity,
        ReleaseIdentity::StandardEpisodeIdentity { .. } | ReleaseIdentity::RangePackIdentity { .. }
    ) && let [(marker, _, _)] = pieces
        .iter()
        .filter(|p| !p.2)
        .copied()
        .collect::<Vec<_>>()
        .as_slice()
    {
        SEASON_MARKER.with(|m| m.set(Some(*marker)));
    }
    out.proposals.push(Proposal {
        start,
        last,
        family,
        identity,
        evidence: "conv:cjk_numbering",
        bonus: BONUS,
    });
    out
}

/// A head tag bracket's text: a content or carrier banner (`国漫`, `搬運`,
/// `新番`), a season banner (`2026夏季日剧`, `7月新番`) or a one-mark tag (`新`).
pub(crate) fn lead_tag_text(text: &str) -> bool {
    let t = text.trim();
    const WORDS: &[&str] = &[
        "国漫",
        "國漫",
        "国创",
        "國創",
        "国产动画",
        "國產動畫",
        "搬运",
        "搬運",
        "转载",
        "轉載",
        "新番",
        "月番",
        "日剧",
        "日劇",
        "韩剧",
        "韓劇",
        "美剧",
        "美劇",
        "动画",
        "動畫",
        "番剧",
        "番劇",
        "新",
        "生",
        "初",
        "转",
        "轉",
    ];
    if WORDS.contains(&t) {
        return true;
    }
    // `2026夏季日剧`, `2025年10月新番`, `7月新番`, `2026冬季`.
    let rest = t.trim_start_matches(|c: char| c.is_ascii_digit() || c == '年');
    let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '月');
    let rest = rest
        .trim_start_matches(['春', '夏', '秋', '冬'])
        .trim_start_matches('季');
    rest.len() < t.len()
        && (rest.is_empty() || WORDS.contains(&rest))
        && t.chars()
            .any(|c| c.is_ascii_digit() || "春夏秋冬".contains(c))
}

/// `YYYY.MM.DD` / `YYYY-MM-DD` / `YYYY/MM/DD` alone in a bracket.
fn full_date(text: &str) -> bool {
    let parts: Vec<&str> = text.trim().split(['.', '-', '/']).collect();
    parts.len() == 3
        && parts[0].len() == 4
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 4 && p.chars().all(|c| c.is_ascii_digit()))
        && parts[0]
            .parse::<u32>()
            .is_ok_and(|y| (1930..=2039).contains(&y))
        && parts[1].parse::<u32>().is_ok_and(|m| (1..=12).contains(&m))
        && parts[2].parse::<u32>().is_ok_and(|d| (1..=31).contains(&d))
}

/// A Latin season, part or cour phrase the general readers handle: a season
/// token (`S2`, `Season2`), `SEASON N`, an ordinal before `SEASON`, `FINAL
/// SEASON`, or `PART`/`PT`/`COUR` before a number (fused or not).
fn latin_season_phrase(tokens: &[Token]) -> bool {
    latin_season_words(
        &tokens
            .iter()
            .map(|t| t.normalized.as_str())
            .collect::<Vec<_>>(),
    )
}

/// The numbered Latin season phrases of a name whose Latin season wording is
/// only that (no part, cour, final-season or `SxxEyy` marker), all naming the
/// same season: (first token, last token, season).
fn latin_season_episode_scope(tokens: &[Token]) -> Option<Vec<(usize, usize, u32)>> {
    use crate::parse::{parse_ordinal_season_token, parse_season_token};
    let words: Vec<&str> = tokens.iter().map(|t| t.normalized.as_str()).collect();
    let number = |i: usize| {
        words
            .get(i)
            .filter(|t| !t.is_empty() && t.len() <= 2 && t.chars().all(|c| c.is_ascii_digit()))
            .and_then(|t| t.parse::<u32>().ok())
    };
    let mut found = Vec::new();
    // The leading bracket names the group (`[S1.O.F.S x FLsnow]`).
    let lead = (tokens[0].bracket_depth > 0)
        .then_some(tokens[0].group_id)
        .flatten();
    for (i, w) in words.iter().enumerate() {
        if lead.is_some() && tokens[i].group_id == lead {
            continue;
        }
        let next_is = |x: &str| words.get(i + 1).is_some_and(|t| *t == x);
        // `S01 E03`, `S1 - EP05`: an episode word is the general readers' own.
        if ["E", "EP"].iter().any(|p| {
            w.strip_prefix(p)
                .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
        }) {
            return None;
        }
        if matches!(*w, "PART" | "PT" | "COUR" | "SEASONS")
            || ["PART", "COUR"].iter().any(|p| {
                w.strip_prefix(p)
                    .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
            })
            || (*w == "FINAL" && next_is("SEASON"))
            || standard_episode_token(w)
        {
            return None;
        }
        if let Some(season) = parse_season_token(w) {
            found.push((i, i, season));
        } else if *w == "SEASON"
            && tokens
                .get(i + 1)
                .is_some_and(|t| t.separator_before != crate::lex::SeparatorKind::Hyphen)
            && let Some(season) = number(i + 1)
        {
            found.push((i, i + 1, season));
        } else if next_is("SEASON")
            && let Some(season) = parse_ordinal_season_token(w)
        {
            found.push((i, i + 1, season));
        }
    }
    let season = found.first()?.2;
    (found.iter().all(|f| f.2 == season) && (1..=30).contains(&season)).then_some(found)
}

/// `S01E05`, `S1E05E06`: a season-and-episode token.
fn standard_episode_token(word: &str) -> bool {
    let Some(rest) = word.strip_prefix('S') else {
        return false;
    };
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    digits > 0
        && rest[digits..]
            .strip_prefix('E')
            .is_some_and(|e| e.chars().next().is_some_and(|c| c.is_ascii_digit()))
}

fn latin_season_words(words: &[&str]) -> bool {
    use crate::parse::{parse_ordinal_season_token, parse_season_token};
    let number = |t: Option<&&str>| {
        t.is_some_and(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()))
    };
    words.iter().enumerate().any(|(i, n)| {
        let n = *n;
        let next = words.get(i + 1);
        let next_is = |w: &str| next.is_some_and(|t| *t == w);
        parse_season_token(n).is_some()
            || (n == "SEASON" && number(next))
            || ((parse_ordinal_season_token(n).is_some() || n == "FINAL") && next_is("SEASON"))
            || (matches!(n, "PART" | "PT" | "COUR") && number(next))
            || ["PART", "COUR"].iter().any(|w| {
                n.strip_prefix(w)
                    .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
            })
    })
}

// ---------------------------------------------------------------- languages

/// Branch words for the shared language reader: ASCII subtitle tags, and a
/// bare Japanese code that records nothing.
pub(crate) fn language_word(word: &str) -> Option<Option<LangWord>> {
    match word {
        "CHS" | "CHT" | "BIG5" | "GB" | "SC" | "TC" => Some(subtitle("zho")),
        "JP" | "JPN" | "JAP" => Some(None),
        _ => None,
    }
}

const AUDIO_WORDS: &[(&str, &[&str])] = &[
    ("国粤双语", &["zho"]),
    ("國粵雙語", &["zho"]),
    ("国粤", &["zho"]),
    ("國粵", &["zho"]),
    ("国日双语", &["zho", "jpn"]),
    ("國日雙語", &["zho", "jpn"]),
    ("中日双音轨", &["zho", "jpn"]),
    ("中日雙音軌", &["zho", "jpn"]),
    ("国语配音", &["zho"]),
    ("國語配音", &["zho"]),
    ("国语", &["zho"]),
    ("國語", &["zho"]),
    ("普通话", &["zho"]),
    ("普通話", &["zho"]),
    ("国配", &["zho"]),
    ("國配", &["zho"]),
    ("台配", &["zho"]),
    ("陆配", &["zho"]),
    ("陸配", &["zho"]),
    ("粤语", &["zho"]),
    ("粵語", &["zho"]),
    ("粤配", &["zho"]),
    ("粵配", &["zho"]),
    ("中文配音", &["zho"]),
    ("中配", &["zho"]),
    ("华语", &["zho"]),
    ("華語", &["zho"]),
    ("日语音轨", &["jpn"]),
    ("日語音軌", &["jpn"]),
    ("日文配音", &["jpn"]),
    ("日语", &["jpn"]),
    ("日語", &["jpn"]),
    ("日配", &["jpn"]),
    ("英配", &["eng"]),
    ("韩配", &["kor"]),
    ("韓配", &["kor"]),
];

const SUB_WORDS: &[&str] = &[
    "字幕",
    "中字",
    "双语",
    "雙語",
    "双字",
    "雙字",
    "内封",
    "內封",
    "内挂",
    "內掛",
    "内嵌",
    "內嵌",
    "外挂",
    "外掛",
    "硬字幕",
    "软字幕",
    "軟字幕",
];

fn strip_all(text: &mut String, word: &str) -> bool {
    if text.contains(word) {
        *text = text.replace(word, " ");
        true
    } else {
        false
    }
}

/// Fused CJK language tags on eligible tokens.
pub(crate) fn languages(
    tokens: &[Token],
    eligible: &[bool],
    audio: &mut Vec<String>,
    subs: &mut Vec<String>,
) {
    let mut no_subs = false;
    let mut found_subs: Vec<&'static str> = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        // A dub tag (`[中文配音]`, `（泰配版）`) is read wherever the reading put it.
        let dub_tag = dub_word(&token.raw).is_some();
        if !eligible.get(index).copied().unwrap_or(false) && !dub_tag {
            continue;
        }
        if dub_tag && let Some(langs) = dub_word(&token.raw) {
            for l in langs {
                push_unique(audio, l);
            }
            continue;
        }
        let mut text = token.raw.clone();
        // A group's own name (`XX字幕组`) is not a language tag.
        if ["字幕组", "字幕組", "字幕社"]
            .iter()
            .any(|w| text.contains(w))
        {
            continue;
        }
        for w in [
            "无字幕",
            "無字幕",
            "无中文字幕",
            "無中文字幕",
            "无中字",
            "無中字",
            "生肉",
        ] {
            no_subs |= strip_all(&mut text, w);
        }
        if token.normalized == "RAW" || token.normalized == "RAWS" {
            no_subs = true;
        }
        for (word, langs) in AUDIO_WORDS {
            if strip_all(&mut text, word) {
                for l in *langs {
                    push_unique(audio, l);
                }
            }
        }
        let has_script = text.chars().any(|c| "简簡繁".contains(c));
        let has_word = SUB_WORDS.iter().any(|w| text.contains(w));
        if !(has_script || has_word) {
            continue;
        }
        for c in text.chars() {
            let code = match c {
                '简' | '簡' | '繁' | '中' => Some("zho"),
                '日' => Some("jpn"),
                '英' => Some("eng"),
                '韩' | '韓' => Some("kor"),
                _ => None,
            };
            if let Some(code) = code
                && !found_subs.contains(&code)
            {
                found_subs.push(code);
            }
        }
    }
    if no_subs {
        subs.clear();
        return;
    }
    for code in found_subs {
        push_unique(subs, code);
    }
    // Subtitle words are never audio.
    if subs.iter().any(|s| s == "zho") && !audio_named_zho(tokens, eligible) {
        audio.retain(|a| a != "zho");
    }
}

/// A token that is only a dub word: the audio languages it names.
fn dub_word(raw: &str) -> Option<&'static [&'static str]> {
    let text = raw.trim_matches(|c: char| !c.is_alphanumeric());
    match text {
        "泰配版" | "泰配" | "泰语配音" | "泰語配音" => Some(&["tha"]),
        _ => AUDIO_WORDS
            .iter()
            .find(|(w, _)| *w == text && w.contains('配'))
            .map(|(_, l)| *l),
    }
}

fn audio_named_zho(tokens: &[Token], eligible: &[bool]) -> bool {
    tokens.iter().enumerate().any(|(i, t)| {
        (eligible.get(i).copied().unwrap_or(false) || (dub_word(&t.raw).is_some()))
            && AUDIO_WORDS
                .iter()
                .any(|(w, langs)| langs.contains(&"zho") && t.raw.contains(w))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers() {
        let s: Vec<char> = "第2季".chars().collect();
        assert_eq!(marker_at(&s, 0), Some((Mark::Season(2), 3)));
        let s: Vec<char> = "第07话".chars().collect();
        assert_eq!(marker_at(&s, 0), Some((Mark::Episodes(7, 7), 4)));
        let s: Vec<char> = "第十二集".chars().collect();
        assert_eq!(marker_at(&s, 0), Some((Mark::Episodes(12, 12), 4)));
        let s: Vec<char> = "第12期".chars().collect();
        assert_eq!(marker_at(&s, 0), Some((Mark::Episodes(12, 12), 4)));
        let s: Vec<char> = "第2期".chars().collect();
        assert_eq!(marker_at(&s, 0), Some((Mark::Season(2), 3)));
        let s: Vec<char> = "第01-12话".chars().collect();
        assert_eq!(marker_at(&s, 0), Some((Mark::Episodes(1, 12), 7)));
        assert_eq!(field_episodes("07"), Some((7, 7, false)));
        assert_eq!(field_episodes("2024"), None);
        assert_eq!(field_episodes("01-12 合集"), Some((1, 12, true)));
        assert_eq!(field_episodes("17 - 总第83"), Some((17, 17, false)));
        assert_eq!(field_episodes("07(79)"), Some((7, 7, false)));
    }

    #[test]
    fn folding() {
        assert_eq!(
            fold_brackets("【A】B第2季第07话 【1080p】", false),
            "[A]B 第2季  第07话  [1080p]"
        );
        // Glued to the title: title text, as on the general path.
        assert_eq!(
            fold_brackets("【A】Title【別名】 [07]", false),
            "[A]Title【別名】 [07]"
        );
        // A Latin season phrase keeps the name unchanged.
        assert_eq!(
            fold_brackets("【A】B 2nd Season 第07话", false),
            "【A】B 2nd Season 第07话"
        );
        // With the fix, back-to-back field brackets fold; the words stay as written.
        assert_eq!(
            fold_brackets("【A】【B 2nd Season】【07】", true),
            "[A][B 2nd Season][07]"
        );
        // Only the group in full-width brackets: unchanged.
        assert_eq!(
            fold_brackets("【A】[B 2nd Season][07]", true),
            "【A】[B 2nd Season][07]"
        );
    }
}
