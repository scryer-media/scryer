//! Experimental: naming conventions, decided once per name before any field
//! rule or lattice construction.
//!
//! `detect` reads only script and marker evidence (never a title or group
//! name) and returns the top two conventions with their scores. English is
//! the default. Each convention maps to one `Branch`, and every
//! convention-specific word table, numbering rule and layout rule lives in its
//! branch module and is reached only through `active()` naming that branch:
//!
//! - `english`: no foreign tables; language words count only after the title
//!   and two-letter codes only inside a language list.
//! - `french`, `german`, `hispanic`, `lusophone`: their language words and
//!   season words.
//! - `russian`: rutor tracker layout (bracketed `NxN-N из N`, `[S01]`,
//!   `[ТВ-N]`, `выпуск`, voice codes after `|`).
//! - `cjk`: Chinese and Japanese fansub layout (`【】`, `第N话`, `第N季`,
//!   number-only brackets, `合集`, subtitle and dub words).
//! - `Generic`: conventions without a branch yet keep the permissive v2
//!   behaviour (every marker-gated table).
//!
//! Universal rules (resolution, codec, container, hashes) stay shared. With no
//! active branch (`active() == None`) every function here answers exactly as
//! the v2 lattice did, so the `lattice` mode is unchanged.

pub(crate) mod cjk;
pub mod detect;
pub(crate) mod english;
pub(crate) mod french;
pub(crate) mod german;
pub(crate) mod groups;
pub(crate) mod hispanic;
pub(crate) mod lusophone;
pub(crate) mod russian;
pub(crate) mod titles;

#[cfg(test)]
mod integration_fix_tests;
#[cfg(test)]
mod isolation_tests;
#[cfg(test)]
mod reading_tests;
#[cfg(test)]
mod season_fix_tests;

use crate::lex::Token;
use crate::model::{ParseFamily, ReleaseIdentity};
use std::cell::{Cell, RefCell};

/// Naming convention of a whole name (the corpus detector's dialects).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Convention {
    EnScene,
    EnP2p,
    AnimeFansub,
    JaRaw,
    ZhFansub,
    Ko,
    RuTracker,
    Uk,
    Fr,
    De,
    It,
    Es,
    EsLatam,
    PtBr,
    Tr,
    Pl,
    Nl,
    Nordic,
    CsSk,
    Hu,
    El,
    Indic,
    Ar,
    He,
    Th,
    Vi,
    Id,
}

impl Convention {
    pub const fn name(self) -> &'static str {
        match self {
            Self::EnScene => "en_scene",
            Self::EnP2p => "en_p2p",
            Self::AnimeFansub => "anime_fansub",
            Self::JaRaw => "ja_raw",
            Self::ZhFansub => "zh_fansub",
            Self::Ko => "ko",
            Self::RuTracker => "ru_tracker",
            Self::Uk => "uk",
            Self::Fr => "fr",
            Self::De => "de",
            Self::It => "it",
            Self::Es => "es",
            Self::EsLatam => "es_latam",
            Self::PtBr => "pt_br",
            Self::Tr => "tr",
            Self::Pl => "pl",
            Self::Nl => "nl",
            Self::Nordic => "nordic",
            Self::CsSk => "cs_sk",
            Self::Hu => "hu",
            Self::El => "el",
            Self::Indic => "indic",
            Self::Ar => "ar",
            Self::He => "he",
            Self::Th => "th",
            Self::Vi => "vi",
            Self::Id => "id",
        }
    }

    pub const fn branch(self) -> Branch {
        match self {
            Self::EnScene | Self::EnP2p | Self::AnimeFansub => Branch::English,
            Self::Fr => Branch::French,
            Self::Es | Self::EsLatam => Branch::Hispanic,
            Self::PtBr => Branch::Lusophone,
            Self::RuTracker => Branch::RussianTracker,
            Self::ZhFansub | Self::JaRaw => Branch::CjkFansub,
            _ => Branch::Generic,
        }
    }
}

/// The rule set a convention selects.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Branch {
    English,
    French,
    Hispanic,
    Lusophone,
    RussianTracker,
    CjkFansub,
    /// A convention without its own branch: the v2 permissive tables.
    Generic,
}

/// Result of the convention detector.
#[derive(Clone, Debug)]
pub struct Detection {
    pub primary: Convention,
    /// The runner-up when it also clears the threshold (a mixed name).
    pub secondary: Option<(Convention, f32)>,
}

// ---------------------------------------------------------------- active decode

thread_local! {
    static ACTIVE: Cell<Option<Branch>> = const { Cell::new(None) };
    static INPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The branch the current decode runs under (None outside a decode).
pub(crate) fn active_branch() -> Option<Branch> {
    ACTIVE.with(Cell::get)
}

/// A decode outside the Russian and CJK branches, which segment their titles
/// with their own rules.
pub(crate) fn general_title_rules() -> bool {
    active_branch()
        .is_some_and(|branch| !matches!(branch, Branch::RussianTracker | Branch::CjkFansub))
}

/// Run one decode with `branch` active; `input` is the text the lexer reads.
pub(crate) fn with_active<R>(branch: Branch, input: &str, f: impl FnOnce() -> R) -> R {
    let previous = ACTIVE.with(|a| a.replace(Some(branch)));
    let previous_input = INPUT.with(|i| std::mem::replace(&mut *i.borrow_mut(), input.to_string()));
    let out = f();
    ACTIVE.with(|a| a.set(previous));
    INPUT.with(|i| *i.borrow_mut() = previous_input);
    out
}

/// `Title.2049.2017.2160p`: digit-free title words, then exactly two
/// four-digit years (1900-2099) that are not a hyphenated span, then a word
/// that is not a bare number (a date such as `2024.2024.02.06` is no run).
pub(crate) fn title_year_run(text: &str) -> bool {
    let words: Vec<&str> = text
        .split(|ch: char| ch == '.' || ch == ' ' || ch == '_')
        .filter(|word| !word.is_empty())
        .collect();
    let year = |word: &str| {
        word.len() == 4
            && word.chars().all(|ch| ch.is_ascii_digit())
            && (1900..=2099).contains(&word.parse::<u32>().unwrap_or(0))
    };
    let Some(index) = words
        .iter()
        .position(|word| word.chars().any(|ch| ch.is_ascii_digit()))
    else {
        return false;
    };
    index >= 1
        && index + 2 < words.len()
        && year(words[index])
        && year(words[index + 1])
        && !words[index + 2].chars().all(|ch| ch.is_ascii_digit())
}

/// Run `f` on the whole lexed input.
pub(crate) fn with_input<R>(f: impl FnOnce(&str) -> R) -> R {
    INPUT.with(|i| f(&i.borrow()))
}

/// The text of `tokens[first..=last]` in the lexed input, separators included.
pub(crate) fn input_slice(tokens: &[Token], first: usize, last: usize) -> String {
    INPUT.with(|i| {
        let input = i.borrow();
        input
            .get(tokens[first].span.start..tokens[last].span.end)
            .unwrap_or_default()
            .to_string()
    })
}

// ---------------------------------------------------------------- pre-lex

/// Rewrite the sanitized name before lexing: the branch's layout rules and the
/// shared container fix.
pub(crate) fn prelex(sanitized: &str, branch: Branch) -> String {
    let mut out = sanitized.to_string();
    if branch == Branch::CjkFansub {
        out = cjk::split_glued_season(&out);
        out = cjk::fold_brackets(&out, true);

        out = cjk::star_fields(&out);
        out = cjk::split_range_suffix(&out);
    }
    split_glued_definition(&out)
}

/// `Title - 03SD`, `Title 05HD`: an episode number glued to the SD or HD
/// label of the encode is split from it, so the number is its own token. Only
/// a two- or three-digit number that starts a word (after a space) and whose
/// label ends the word; resolutions (`480`, `576`, `720`) stay as they are.
pub(crate) fn split_glued_definition(name: &str) -> String {
    let b = name.as_bytes();
    let mut out = String::with_capacity(name.len() + 4);
    let mut last = 0;
    let mut i = 0;
    while i < b.len() {
        if (i == 0 || b[i - 1] == b' ') && b[i].is_ascii_digit() {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let digits = j - i;
            let label = b
                .get(j..j + 2)
                .is_some_and(|l| l.eq_ignore_ascii_case(b"SD") || l.eq_ignore_ascii_case(b"HD"));
            let ends = b
                .get(j + 2)
                .is_none_or(|c| matches!(c, b' ' | b'[' | b'(' | b'.' | b'_'));
            if (2..=3).contains(&digits)
                && label
                && ends
                && !matches!(&name[i..j], "480" | "576" | "720")
            {
                out.push_str(&name[last..j]);
                out.push(' ');
                last = j;
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out.push_str(&name[last..]);
    out
}

// ---------------------------------------------------------------- token rewrites

/// Season words of the active branch for the lexer's `Word 2` -> `SEASON2`
/// rewrite. v2 (no branch) and Generic keep every word.
pub(crate) fn season_words() -> &'static [&'static str] {
    const ALL: &[&str] = &["SAISON", "STAGIONE", "TEMPORADA", "SEZON"];
    match active_branch() {
        // The English branch keeps every localized season word: they sit in
        // the general season-naming path (`Saison 2`, `2a temporada`), which
        // a branch must not narrow.
        None | Some(Branch::Generic | Branch::English) => ALL,
        Some(Branch::French) => french::SEASON_WORDS,
        Some(Branch::Hispanic) => hispanic::SEASON_WORDS,
        Some(Branch::Lusophone) => lusophone::SEASON_WORDS,
        Some(Branch::RussianTracker | Branch::CjkFansub) => &[],
    }
}

/// Branch token rewrites after lexing (only `normalized` changes).
pub(crate) fn rewrite_tokens(tokens: &mut [Token]) {
    if active_branch() == Some(Branch::RussianTracker) {
        russian::fold_cyrillic_x(tokens);
    }
}

/// A convention word the annotation table lists as a language atom.
/// Without a branch every one counts; under a branch only its own.
pub(crate) fn foreign_language_atom_allowed(token: &str) -> bool {
    match active_branch() {
        None | Some(Branch::Generic) => true,
        Some(branch) => match token {
            "TRUEFRENCH" | "VFF" | "VFQ" | "VOSTFR" => branch == Branch::French,
            "PTBR" => branch == Branch::Lusophone,
            _ => true,
        },
    }
}

// ---------------------------------------------------------------- numbering

/// A numbering reading proposed by a branch rule.
#[derive(Clone, Debug)]
pub(crate) struct Proposal {
    pub start: usize,
    pub last: usize,
    pub family: ParseFamily,
    pub identity: ReleaseIdentity,
    pub evidence: &'static str,
    pub bonus: i32,
}

/// Branch numbering: proposals, and token ranges the branch's layout owns (no
/// other recogniser reads numbering inside them).
#[derive(Clone, Debug, Default)]
pub(crate) struct Numbering {
    pub proposals: Vec<Proposal>,
    pub claimed: Vec<(usize, usize)>,
    /// Season markers the branch read (`第2期`, `S2`); a title-owned marker is
    /// title text only when it is the name's one season marker.
    pub season_marks: usize,
    /// Latin season phrases among the claims (`S2`, `2nd Season`): written
    /// season numbering, never title text.
    pub latin_seasons: Vec<(usize, usize)>,
}

/// The token span a branch reading covers. `pieces` are the claimed pieces
/// that fed it, `(first, last, carries_episodes)`. The span starts on the
/// episode pieces (all pieces when none carries episodes) and takes in another
/// piece only when every token between them is claimed too, so title text, a
/// year or a tag between a season marker and the episode stays outside the
/// identity (`Title 第5季 [Alias][2022][138]`: the season still feeds the
/// reading, the span is `[138]`).
pub(crate) fn identity_span(
    pieces: &[(usize, usize, bool)],
    claimed: &[(usize, usize)],
) -> Option<(usize, usize)> {
    let with_episodes = pieces.iter().any(|p| p.2);
    let core = pieces.iter().filter(|p| p.2 || !with_episodes);
    let mut start = core.clone().map(|p| p.0).min()?;
    let mut last = core.map(|p| p.1).max()?;
    let in_claimed = |i: usize| claimed.iter().any(|(a, b)| *a <= i && i <= *b);
    loop {
        let mut grew = false;
        for &(first, end, _) in pieces {
            if first >= start && end <= last {
                continue;
            }
            let joins = if end < start {
                (end + 1..start).all(in_claimed)
            } else if first > last {
                (last + 1..first).all(in_claimed)
            } else {
                true
            };
            if joins {
                start = start.min(first);
                last = last.max(end);
                grew = true;
            }
        }
        if !grew {
            return Some((start, last));
        }
    }
}

/// `catalog`: the decode has a catalog facet (a targeted search).
pub(crate) fn numbering(tokens: &[Token], catalog: bool) -> Option<Numbering> {
    match active_branch()? {
        Branch::RussianTracker => Some(russian::numbering(tokens)),
        Branch::CjkFansub => Some(cjk::numbering(tokens, catalog)),
        _ => None,
    }
}

// ---------------------------------------------------------------- languages

/// Branch language extras read from eligible tokens (voice codes, fused CJK tags).
pub(crate) fn extra_languages(
    tokens: &[Token],
    eligible: &[bool],
    audio: &mut Vec<String>,
    subs: &mut Vec<String>,
) {
    match active_branch() {
        Some(Branch::RussianTracker) => russian::languages(tokens, eligible, audio, subs),
        Some(Branch::CjkFansub) => cjk::languages(tokens, eligible, audio, subs),
        _ => {}
    }
}

/// A branch word for the shared language reader: `Some(Some(word))` reads it,
/// `Some(None)` blocks the shared tables for it, `None` falls through to them.
pub(crate) fn branch_language_word(
    word: &str,
) -> Option<Option<crate::lattice_attrs::words::LangWord>> {
    match active_branch()? {
        Branch::RussianTracker => russian::language_word(word).map(Some),
        Branch::CjkFansub => cjk::language_word(word),
        _ => None,
    }
}

pub(crate) fn push_unique(list: &mut Vec<String>, code: &str) {
    if !list.iter().any(|c| c == code) {
        list.push(code.to_string());
    }
}

// ---------------------------------------------------------------- shared helpers

pub(crate) fn ascii_number(text: &str) -> Option<u32> {
    (!text.is_empty() && text.len() <= 4 && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// Token ranges of bracket groups: (first token, last token, opened by `[`).
pub(crate) fn bracket_groups(tokens: &[Token]) -> Vec<(usize, usize, bool)> {
    let mut out: Vec<(usize, usize, bool)> = Vec::new();
    let mut k = 0;
    while k < tokens.len() {
        let Some(group) = tokens[k].group_id else {
            k += 1;
            continue;
        };
        let depth = tokens[k].bracket_depth;
        let mut last = k;
        while last + 1 < tokens.len()
            && tokens[last + 1].group_id == Some(group)
            && tokens[last + 1].bracket_depth == depth
        {
            last += 1;
        }
        let square = tokens[k].separator_before == crate::lex::SeparatorKind::OpenBracket;
        out.push((k, last, square));
        k = last + 1;
    }
    out
}
