//! Russian tracker branch (rutor-style names):
//! `Русское название / Original [S01] (2020) WEB-DL 1080p от Group | P`.
//!
//! Numbering lives in square brackets before the year. Each bracket is read
//! whole by a small grammar:
//! - seasons: `[S1]`, `[S1-3]`, `[S1-S3]`, `[1 сезон]`, `[1-й сезон]`,
//!   `[Сезон 1]`, `[Сезон: 1]`, `[Сезоны 1-3]` (a multi-season pack);
//! - season and episodes: `[1x05]`, `[1х05-08 из 10]` (Cyrillic х),
//!   `[S1x05-08]`, `[S01E05-08 из 10]`, `[S1 05-08 из 10]`,
//!   `[1x01-04, 06-08 из 10]`, `[1-3x01-10 из 10]` (several seasons);
//! - episodes without a season: `[05 из 10]`, `[01-04 из 10]`,
//!   `[01-04 серии из 10]`, `[Серия 5]`, `[01-04 серии]`, `[01-04, 06]`,
//!   `[5 выпуск]`, `[выпуск 5]`;
//! - `из T` is the total, never an episode; `[N серии]` alone is a film in N
//!   parts (a movie); `[ТВ-N]` / `[TV-N]` is season N when nothing else names one.
//!
//! Undecided shapes are claimed and left unread: a bare `[N]`, and air dates
//! (`[эфир от 12.05]`, `[12.05]`). Seasons above 100 are refused.
//!
//! Languages: the rutor voice codes after `|` (`P`, `D`, `L`, `L1`, `L2`,
//! `A`, `P1`, `P2`, Cyrillic look-alikes), the MVO/DVO/AVO words and dubbing
//! studios mean Russian audio; `Sub` means Russian subtitles.

use super::{Numbering, Proposal, bracket_groups, input_slice, push_unique};
use crate::lattice_attrs::conventions::audio;
use crate::lattice_attrs::words::LangWord;
use crate::lex::Token;
use crate::model::{ParseFamily, ReleaseIdentity};

/// Fold a Cyrillic `х` between digits to `x` (`01х05` -> `01X05`).
pub(crate) fn fold_cyrillic_x(tokens: &mut [Token]) {
    for token in tokens {
        let chars: Vec<char> = token.normalized.chars().collect();
        if chars.len() < 3 {
            continue;
        }
        let folded: String = chars
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let between_digits = i > 0
                    && i + 1 < chars.len()
                    && chars[i - 1].is_ascii_digit()
                    && chars[i + 1].is_ascii_digit();
                if between_digits && matches!(c, 'Х' | 'х') {
                    'X'
                } else {
                    *c
                }
            })
            .collect();
        if folded != token.normalized {
            token.normalized = folded;
        }
    }
}

/// Branch words for the shared language reader.
pub(crate) fn language_word(word: &str) -> Option<LangWord> {
    match word {
        // multi-, two- and one-voice over (professional or author)
        "MVO" | "DVO" | "AVO" | "VO" => audio("rus"),
        _ if is_studio(word) => audio("rus"),
        _ => None,
    }
}

fn is_studio(word: &str) -> bool {
    matches!(
        word,
        "LOSTFILM"
            | "NEWSTUDIO"
            | "HDREZKA"
            | "ANILIBRIA"
            | "KUBIK"
            | "JASKIER"
            | "BAIBAKO"
            | "COLDFILM"
            | "ALEXFILM"
            | "IDEAFILM"
            | "NOVAFILM"
            | "RUDUB"
            | "TVSHOWS"
            | "SOUNDDUB"
    )
}

// ---------------------------------------------------------------- bracket grammar

#[derive(Clone, Debug, PartialEq)]
enum Tk {
    Num(u32),
    X,
    Dash,
    Comma,
    Plus,
    Colon,
    Dot,
    Slash,
    Word(String),
    Other,
}

fn lex_bracket(text: &str) -> Vec<Tk> {
    let lower = text.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let digits: String = chars[start..i].iter().collect();
            if digits.len() > 4 {
                out.push(Tk::Other);
            } else {
                out.push(Tk::Num(digits.parse().unwrap_or(0)));
            }
        } else if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_alphabetic() {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            // `x` / `х` between numbers separates season and episode.
            let between_numbers = matches!(out.last(), Some(Tk::Num(_)))
                && chars.get(i).is_some_and(|c| c.is_ascii_digit());
            if (word == "x" || word == "х") && between_numbers {
                out.push(Tk::X);
            } else if between_numbers && word == "e" {
                // `S01E05`: the season number then the episode marker.
                out.push(Tk::Word(word));
            } else {
                out.push(Tk::Word(word));
            }
        } else {
            out.push(match c {
                '-' | '–' | '—' | '−' | '~' => Tk::Dash,
                ',' => Tk::Comma,
                '+' => Tk::Plus,
                ':' => Tk::Colon,
                '.' => Tk::Dot,
                '/' => Tk::Slash,
                _ => Tk::Other,
            });
            i += 1;
        }
    }
    out
}

#[derive(Clone, Debug, Default)]
struct Reading {
    seasons: Vec<u32>,
    episodes: Vec<u32>,
    parts: Option<u32>,
    tv: Option<u32>,
    /// A numbering shape whose reading is undecided: claimed, not read.
    unread: bool,
}

fn range(a: u32, b: u32) -> Option<Vec<u32>> {
    (b >= a && b - a <= 2000).then(|| (a..=b).collect())
}

fn is_word(tk: &Tk, words: &[&str]) -> bool {
    matches!(tk, Tk::Word(w) if words.contains(&w.as_str()))
}

const OF: &[&str] = &["из", "із", "of"];
const SERIES: &[&str] = &["серии", "серия", "серий", "серию", "сери"];
const ISSUE: &[&str] = &["выпуск", "выпуски", "выпуска"];

/// Read one bracket's content. None: not numbering.
fn read_bracket(text: &str) -> Option<Reading> {
    let mut v = lex_bracket(text);
    if v.is_empty() {
        return None;
    }
    // `[ТВ-2]` / `[TV 2]`: the season of a TV series entry.
    if is_word(&v[0], &["tv", "тв"]) {
        let rest: Vec<&Tk> = v[1..].iter().filter(|t| **t != Tk::Dash).collect();
        if let [Tk::Num(n)] = rest.as_slice()
            && (1..=99).contains(n)
        {
            return Some(Reading {
                tv: Some(*n),
                ..Reading::default()
            });
        }
        return None;
    }
    // Air dates (`эфир от 12.05`, `12.05`, `12-14.05`, `12/05/2024`): undecided, left unread.
    let has_date_word = v.iter().any(|t| is_word(t, &["эфир"]));
    let numeric_date = v
        .windows(3)
        .any(|w| matches!(w, [Tk::Num(_), Tk::Dot | Tk::Slash, Tk::Num(_)]));
    if has_date_word
        || (numeric_date
            && v.iter().all(|t| {
                matches!(t, Tk::Num(_) | Tk::Dot | Tk::Slash | Tk::Dash) || is_word(t, &["от"])
            }))
    {
        return Some(Reading {
            unread: true,
            ..Reading::default()
        });
    }
    // `<numbering> + extras`: the extras do not count.
    if let Some(plus) = v.iter().position(|t| *t == Tk::Plus)
        && plus > 0
        && matches!(v[plus - 1], Tk::Num(_))
    {
        v.truncate(plus);
    }
    // `... из T` (optionally `серий` after the total, or `серии` before `из`).
    let mut has_total = false;
    if let Some(of) = v.iter().position(|t| is_word(t, OF))
        && of > 0
    {
        let tail = &v[of + 1..];
        let total_ok = match tail {
            [Tk::Num(_)] | [Tk::Num(_), Tk::Word(_)] => {
                tail.len() == 1 || is_word(&tail[1], SERIES)
            }
            [Tk::Word(w)] => w.chars().all(|c| matches!(c, 'x' | 'х')),
            [Tk::Other, ..] => tail.iter().all(|t| *t == Tk::Other),
            _ => false,
        };
        if !total_ok {
            return None;
        }
        has_total = true;
        v.truncate(of);
        if v.last().is_some_and(|t| is_word(t, SERIES)) {
            v.pop();
        }
    }
    let r = |seasons: Vec<u32>, episodes: Vec<u32>| {
        Some(Reading {
            seasons,
            episodes,
            ..Reading::default()
        })
    };
    let s_word = |t: &Tk| is_word(t, &["s"]);
    let e_word = |t: &Tk| is_word(t, &["e"]);
    let reading = match v.as_slice() {
        // seasons
        [s, Tk::Num(a)] if s_word(s) && !has_total => r(vec![*a], vec![]),
        [s, Tk::Num(a), Tk::Dash, Tk::Num(b)] if s_word(s) && !has_total => {
            r(range(*a, *b)?, vec![])
        }
        [s, Tk::Num(a), Tk::Dash, s2, Tk::Num(b)] if s_word(s) && s_word(s2) && !has_total => {
            r(range(*a, *b)?, vec![])
        }
        [Tk::Num(a), Tk::Word(w)] if w == "сезон" => r(vec![*a], vec![]),
        [Tk::Num(a), Tk::Word(y), Tk::Word(w)] if y == "й" && w == "сезон" => {
            r(vec![*a], vec![])
        }
        [Tk::Num(a), Tk::Dash, Tk::Word(y), Tk::Word(w)] if y == "й" && w == "сезон" => {
            r(vec![*a], vec![])
        }
        [Tk::Word(w), Tk::Num(a)] if w == "сезон" => r(vec![*a], vec![]),
        [Tk::Word(w), Tk::Colon, Tk::Num(a)] if w == "сезон" => r(vec![*a], vec![]),
        [Tk::Word(w), Tk::Num(a), Tk::Dash, Tk::Num(b)] if w == "сезоны" => {
            r(range(*a, *b)?, vec![])
        }
        [Tk::Word(w), Tk::Colon, Tk::Num(a), Tk::Dash, Tk::Num(b)] if w == "сезоны" => {
            r(range(*a, *b)?, vec![])
        }
        // season x episodes
        [Tk::Num(s), Tk::X, Tk::Num(e)] => r(vec![*s], vec![*e]),
        [Tk::Num(s), Tk::X, Tk::Num(e1), Tk::Dash, Tk::Num(e2)] => r(vec![*s], range(*e1, *e2)?),
        [Tk::Num(s), Tk::X, Tk::Num(e), Tk::Dash, Tk::Word(_), ..] if !has_total => {
            r(vec![*s], vec![*e])
        }
        [s, Tk::Num(a), Tk::X, Tk::Num(e)] if s_word(s) => r(vec![*a], vec![*e]),
        [s, Tk::Num(a), Tk::X, Tk::Num(e1), Tk::Dash, Tk::Num(e2)] if s_word(s) => {
            r(vec![*a], range(*e1, *e2)?)
        }
        [s, Tk::Num(a), e, Tk::Num(e1)] if s_word(s) && e_word(e) => r(vec![*a], vec![*e1]),
        [s, Tk::Num(a), e, Tk::Num(e1), Tk::Dash, Tk::Num(e2)] if s_word(s) && e_word(e) => {
            r(vec![*a], range(*e1, *e2)?)
        }
        [s, Tk::Num(a), e, Tk::Num(e1), Tk::Dash, e2w, Tk::Num(e2)]
            if s_word(s) && e_word(e) && e_word(e2w) =>
        {
            r(vec![*a], range(*e1, *e2)?)
        }
        [
            Tk::Num(s1),
            Tk::Dash,
            Tk::Num(s2),
            Tk::X,
            Tk::Num(e1),
            Tk::Dash,
            Tk::Num(e2),
        ] => r(range(*s1, *s2)?, range(*e1, *e2)?),
        [
            s,
            Tk::Num(s1),
            Tk::Dash,
            Tk::Num(s2),
            Tk::X,
            Tk::Num(e1),
            Tk::Dash,
            Tk::Num(e2),
        ] if s_word(s) => r(range(*s1, *s2)?, range(*e1, *e2)?),
        [s, Tk::Num(a), Tk::Num(e1)] if s_word(s) => r(vec![*a], vec![*e1]),
        [s, Tk::Num(a), Tk::Num(e1), Tk::Dash, Tk::Num(e2)] if s_word(s) => {
            r(vec![*a], range(*e1, *e2)?)
        }
        [Tk::Num(s), Tk::X, rest @ ..] if rest.contains(&Tk::Comma) => {
            r(vec![*s], episode_list(rest)?)
        }
        // episodes without a season
        [Tk::Num(e1), Tk::Dash, Tk::Num(e2), w] if is_word(w, SERIES) => {
            r(vec![], range(*e1, *e2)?)
        }
        [w, Tk::Num(e)] if is_word(w, SERIES) => r(vec![], vec![*e]),
        [w, Tk::Num(e1), Tk::Dash, Tk::Num(e2)] if is_word(w, SERIES) => {
            r(vec![], range(*e1, *e2)?)
        }
        [Tk::Num(e)] if has_total => r(vec![], vec![*e]),
        [Tk::Num(e1), Tk::Dash, Tk::Num(e2)] if has_total || *e2 < 1900 => {
            r(vec![], range(*e1, *e2)?)
        }
        [Tk::Num(_), Tk::Comma, ..] | [Tk::Num(_), Tk::Dash, Tk::Num(_), Tk::Comma, ..] => {
            r(vec![], episode_list(&v)?)
        }
        // issues (`выпуск N` is an episode)
        [Tk::Num(e), w] if is_word(w, ISSUE) => r(vec![], vec![*e]),
        [Tk::Num(e), Tk::Word(y), w] if y == "й" && is_word(w, ISSUE) => r(vec![], vec![*e]),
        [Tk::Num(e), Tk::Dash, Tk::Word(y), w] if y == "й" && is_word(w, ISSUE) => {
            r(vec![], vec![*e])
        }
        [Tk::Num(e1), Tk::Dash, Tk::Num(e2), w] if is_word(w, ISSUE) => r(vec![], range(*e1, *e2)?),
        [w, Tk::Num(e)] if is_word(w, ISSUE) => r(vec![], vec![*e]),
        [w, Tk::Num(e1), Tk::Dash, Tk::Num(e2)] if is_word(w, ISSUE) => r(vec![], range(*e1, *e2)?),
        // a film in N parts
        [Tk::Num(p), w] if is_word(w, SERIES) && !has_total => Some(Reading {
            parts: Some(*p),
            ..Reading::default()
        }),
        // a bare number: undecided, left unread (a year is not numbering)
        [Tk::Num(n)] if !(1900..=2099).contains(n) => Some(Reading {
            unread: true,
            ..Reading::default()
        }),
        _ => None,
    }?;
    // Seasons above 100 are refused.
    if reading.seasons.iter().any(|s| *s > 100) {
        return None;
    }
    Some(reading)
}

/// `01-04, 06, 08-09`
fn episode_list(v: &[Tk]) -> Option<Vec<u32>> {
    let mut out = Vec::new();
    for piece in v.split(|t| *t == Tk::Comma) {
        match piece {
            [Tk::Num(e)] => out.push(*e),
            [Tk::Num(a), Tk::Dash, Tk::Num(b)] => out.extend(range(*a, *b)?),
            _ => return None,
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Bonus of a branch reading over the shared recognisers' readings of the same name.
const BONUS: i32 = 40;

pub(crate) fn numbering(tokens: &[Token]) -> Numbering {
    let mut out = Numbering::default();
    let mut seasons: Vec<u32> = Vec::new();
    let mut episodes: Vec<u32> = Vec::new();
    let mut parts = None;
    let mut tv: Option<(u32, usize, usize)> = None;
    let mut pieces: Vec<(usize, usize, bool)> = Vec::new();
    let mut date: Option<((u32, u32), usize, usize)> = None;
    for (first, last, square) in bracket_groups(tokens) {
        if !square {
            continue;
        }
        let text = input_slice(tokens, first, last);
        let Some(reading) = read_bracket(&text) else {
            continue;
        };
        out.claimed.push((first, last));
        if reading.unread {
            if let Some(day_month) = day_month(&text) {
                date.get_or_insert((day_month, first, last));
            }
            continue;
        }
        if let Some(n) = reading.tv {
            tv.get_or_insert((n, first, last));
            continue;
        }
        if reading.parts.is_some() {
            parts = reading.parts;
            continue;
        }
        pieces.push((first, last, !reading.episodes.is_empty()));
        seasons.extend(reading.seasons);
        episodes.extend(reading.episodes);
    }
    // `[эфир от 27.09] (2020)`: a broadcast on that day of the bracketed year.
    // A name with no bracketed year (or only a year span) has no year to
    // complete the date, and the identity cannot carry a date without one.
    if pieces.is_empty()
        && parts.is_none()
        && tv.is_none()
        && let Some(((day, month), first, last)) = date
        && let Some(year) = bracketed_year(tokens)
        && let Some(air_date) = chrono::NaiveDate::from_ymd_opt(year, month, day)
    {
        out.proposals.push(Proposal {
            start: first,
            last,
            family: ParseFamily::DailyEpisode,
            identity: ReleaseIdentity::DailyIdentity {
                air_date,
                part: None,
            },
            evidence: "conv:ru_air_date",
            bonus: BONUS,
        });
        return out;
    }
    if pieces.is_empty()
        && parts.is_none()
        && tv.is_none()
        && let Some(proposal) = season_episode_phrase(tokens)
    {
        out.claimed.push((proposal.start, proposal.last));
        out.proposals.push(proposal);
        return out;
    }
    if parts.is_some() && seasons.is_empty() && episodes.is_empty() {
        // A film in parts: nothing to propose; the claimed bracket keeps other readers out.
        return out;
    }
    if let Some((n, first, last)) = tv
        && seasons.is_empty()
    {
        seasons.push(n);
        pieces.push((first, last, false));
    }
    // A Latin season phrase right before the first numbering bracket
    // (`2nd Season [02x01-04 из 23]`, `Season 2 [...]`, `S2 [...]`) stays with
    // the reading, as the general ordinal-season reader keeps it out of the title.
    if let Some(first) = pieces.iter().map(|p| p.0).min()
        && let Some(lead) = latin_season_lead(tokens, first)
    {
        out.claimed.push((lead, first - 1));
        pieces.push((lead, first - 1, false));
    }
    seasons.sort_unstable();
    seasons.dedup();
    episodes.sort_unstable();
    episodes.dedup();
    let Some((start, last)) = super::identity_span(&pieces, &out.claimed) else {
        return out;
    };
    let (family, identity) = match (seasons.as_slice(), episodes.is_empty()) {
        ([], true) => return out,
        ([], false) => (
            ParseFamily::AnimeAbsolute,
            ReleaseIdentity::AbsoluteIdentity {
                absolute_episode_numbers: episodes,
                version: None,
                season_hint: None,
            },
        ),
        ([season], false) => (
            ParseFamily::StandardEpisode,
            ReleaseIdentity::StandardEpisodeIdentity {
                season: Some(*season),
                episode_numbers: episodes,
            },
        ),
        (_, _) => {
            // Two or more seasons are a series pack; episode numbers beside
            // them (`S01-03x01-45`) cover only part of it.
            let multi = seasons.len() > 1;
            let is_partial = multi && !episodes.is_empty();
            (
                ParseFamily::SeasonPack,
                ReleaseIdentity::SeasonPackIdentity {
                    seasons,
                    is_partial,
                    season_part: None,
                    is_series_pack: multi,
                },
            )
        }
    };
    out.proposals.push(Proposal {
        start,
        last,
        family,
        identity,
        evidence: "conv:ru_bracket",
        bonus: BONUS,
    });
    out
}

/// `[01-04x01-67 из 92]`: the episodes a bracket writes beside two or more
/// seasons, when exactly one bracket writes such a span.
pub(crate) fn multi_season_episodes(tokens: &[Token]) -> Option<Vec<u32>> {
    let mut found = None;
    for (first, last, _) in bracket_groups(tokens) {
        let Some(reading) = read_bracket(&input_slice(tokens, first, last)) else {
            continue;
        };
        if reading.seasons.len() > 1 && !reading.episodes.is_empty() {
            if found.is_some() {
                return None;
            }
            found = Some(reading.episodes);
        }
    }
    found
}

/// `эфир от 27.09`, `Эфир 04.12`, `27.09`: day and month, no year.
fn day_month(text: &str) -> Option<(u32, u32)> {
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    let date = match words.as_slice() {
        [date] => date,
        [first, date] if first == "эфир" => date,
        [first, second, date] if first == "эфир" && second == "от" => date,
        _ => return None,
    };
    let (day, month) = date.split_once('.')?;
    let digits =
        |part: &str| (1..=2).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(day) || !digits(month) {
        return None;
    }
    let (day, month) = (day.parse().ok()?, month.parse().ok()?);
    ((1..=31).contains(&day) && (1..=12).contains(&month)).then_some((day, month))
}

/// The year in round brackets after the title (`(2020)`), the first one. A
/// year span (`(2024-2025)`) is not one year.
fn bracketed_year(tokens: &[Token]) -> Option<i32> {
    bracket_groups(tokens)
        .into_iter()
        .find_map(|(first, last, square)| {
            let text = input_slice(tokens, first, last);
            let text = text.trim();
            (!square
                && first == last
                && tokens[first].separator_before == crate::lex::SeparatorKind::OpenParen
                && text.len() == 4
                && text.bytes().all(|b| b.is_ascii_digit()))
            .then(|| text.parse::<i32>().ok())
            .flatten()
            .filter(|year| (1900..=2100).contains(year))
        })
}

/// `2 сезон 3 серия`, `2 сезон 3 (15) серия` outside brackets, when no
/// bracket carries numbering: season 2, episode 3 (the bracketed running
/// count is not read).
fn season_episode_phrase(tokens: &[Token]) -> Option<Proposal> {
    let number = |i: usize| -> Option<u32> {
        let token = tokens.get(i)?;
        (token.bracket_depth == 0
            && token.normalized.len() <= 3
            && token.normalized.chars().all(|c| c.is_ascii_digit()))
        .then(|| token.normalized.parse().ok())
        .flatten()
    };
    let word = |i: usize, words: &[&str]| {
        tokens.get(i).is_some_and(|token| {
            token.bracket_depth == 0 && words.iter().any(|w| token.normalized.to_lowercase() == *w)
        })
    };
    let mut found = None;
    for i in 0..tokens.len() {
        let (Some(season), true, Some(episode)) =
            (number(i), word(i + 1, &["сезон"]), number(i + 2))
        else {
            continue;
        };
        if !(1..=100).contains(&season) || episode == 0 {
            continue;
        }
        let mut end = i + 3;
        // `3 (15) серия`: a running count in parentheses before the word.
        if tokens.get(end).is_some_and(|token| {
            token.bracket_depth == 1
                && token.separator_before == crate::lex::SeparatorKind::OpenParen
                && token.separator_after == crate::lex::SeparatorKind::CloseParen
                && token.normalized.chars().all(|c| c.is_ascii_digit())
        }) {
            end += 1;
        }
        if !word(end, SERIES) {
            continue;
        }
        if found.is_some() {
            // Two phrases: undecided.
            return None;
        }
        found = Some(Proposal {
            start: i,
            last: end,
            family: ParseFamily::StandardEpisode,
            identity: ReleaseIdentity::StandardEpisodeIdentity {
                season: Some(season),
                episode_numbers: vec![episode],
            },
            evidence: "conv:ru_bracket",
            bonus: BONUS,
        });
    }
    found
}

/// Start of a Latin season phrase that ends right before token `first`.
fn latin_season_lead(tokens: &[Token], first: usize) -> Option<usize> {
    use crate::parse::{parse_ordinal_season_token, parse_season_token};
    let word = |i: usize| tokens[i].normalized.as_str();
    if first >= 2
        && word(first - 1) == "SEASON"
        && parse_ordinal_season_token(word(first - 2)).is_some()
    {
        return Some(first - 2);
    }
    if first >= 2
        && word(first - 2) == "SEASON"
        && word(first - 1).chars().all(|c| c.is_ascii_digit())
    {
        return Some(first - 2);
    }
    (first >= 1 && parse_season_token(word(first - 1)).is_some()).then(|| first - 1)
}

// ---------------------------------------------------------------- languages

/// A voice code token (`D`, `P2`, `MVO`, Cyrillic look-alikes folded); `SUB`
/// for a Russian subtitle mark.
fn voice_code(token: &Token) -> Option<String> {
    let code: String = token
        .raw
        .chars()
        .map(|c| match c {
            'Р' => 'P',
            'А' => 'A',
            'Д' => 'D',
            'Л' => 'L',
            'С' => 'C',
            'П' => 'P',
            c => c,
        })
        .collect::<String>()
        .to_uppercase();
    match code.as_str() {
        "D" | "P" | "P1" | "P2" | "L" | "L1" | "L2" | "A" | "PRO" | "PM" | "MVO" | "DVO"
        | "AVO" | "VO" => Some(code),
        "SUB" | "SUBS" => Some("SUB".to_string()),
        _ => None,
    }
}

/// Voice codes after the `|` separator: Russian audio (`Sub`: Russian subtitles).
pub(crate) fn languages(
    tokens: &[Token],
    _eligible: &[bool],
    audio: &mut Vec<String>,
    subs: &mut Vec<String>,
) {
    let Some(pipe) = tokens.iter().position(|t| t.raw == "|") else {
        return;
    };
    // `| A Copper Paradox S01`: a segment that is not a voice list holds no codes.
    let last = tokens.iter().rposition(|t| t.raw == "|").unwrap_or(pipe);
    let segment = &tokens[last + 1..];
    let is_code = |token: &Token| {
        token.normalized.is_empty()
            || voice_code(token).is_some()
            || is_studio(&token.normalized)
            || !token.normalized.chars().any(char::is_alphabetic)
    };
    if !segment.iter().all(is_code) {
        return;
    }
    for token in segment {
        match voice_code(token).as_deref() {
            Some("SUB") => push_unique(subs, "rus"),
            Some(_) => push_unique(audio, "rus"),
            None if is_studio(&token.normalized) => push_unique(audio, "rus"),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::read_bracket;

    fn read(text: &str) -> Option<(Vec<u32>, Vec<u32>)> {
        read_bracket(text).map(|r| (r.seasons, r.episodes))
    }

    #[test]
    fn bracket_grammar() {
        assert_eq!(read("S01"), Some((vec![1], vec![])));
        assert_eq!(read("S01-03"), Some((vec![1, 2, 3], vec![])));
        assert_eq!(read("1 сезон"), Some((vec![1], vec![])));
        assert_eq!(read("Сезон: 2"), Some((vec![2], vec![])));
        assert_eq!(read("Сезоны 1-2"), Some((vec![1, 2], vec![])));
        assert_eq!(read("01х05-07 из 10"), Some((vec![1], vec![5, 6, 7])));
        assert_eq!(read("1x05"), Some((vec![1], vec![5])));
        assert_eq!(read("S02E03-04 из 08"), Some((vec![2], vec![3, 4])));
        assert_eq!(read("1-2x01-02 из 02"), Some((vec![1, 2], vec![1, 2])));
        assert_eq!(read("05 из 10"), Some((vec![], vec![5])));
        assert_eq!(read("01-03 серии из 10"), Some((vec![], vec![1, 2, 3])));
        assert_eq!(read("1x01-02, 04 из 06"), Some((vec![1], vec![1, 2, 4])));
        assert_eq!(read("3 выпуск"), Some((vec![], vec![3])));
        assert_eq!(read("Сезон 2025"), None);
        assert_eq!(read("2 серии").map(|r| r.0), Some(vec![]));
        assert!(read_bracket("2 серии").unwrap().parts == Some(2));
        assert!(read_bracket("07").unwrap().unread);
        assert!(read_bracket("эфир от 12.05").unwrap().unread);
        assert_eq!(read_bracket("ТВ-2").unwrap().tv, Some(2));
        assert_eq!(read("2019"), None);
    }
}

/// `… BDRip 720p by Group`: the name after the last `by`.
pub(crate) fn by_release_group(tokens: &[Token], raw: &str) -> Option<String> {
    let at = tokens
        .iter()
        .rposition(|token| token.raw.eq_ignore_ascii_case("by"))?;
    let next = tokens.get(at + 1)?;
    let rest = raw.get(next.span.start..)?;
    // `by Group| L | Studio`: with the fix on, a pipe ends the credit even
    // when it is glued to the name.
    let group = { rest.split('|').next() }?.trim();
    (!group.is_empty() && !group.contains(char::is_whitespace)).then(|| group.to_string())
}
