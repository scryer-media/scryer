//! Experimental: release attributes for the lattice reading (source, languages,
//! edition, revision).
//!
//! Runs after `build_candidate` on the lattice path only. It reads the tokens
//! outside the chosen title span (and outside the release group and any
//! context-title match), so a word the lattice placed in the title is never an
//! attribute.
//!
//! Layout:
//! - `words`: convention-neutral tables (English language names, ISO codes,
//!   source words, edition words, sub/dub markers). Compiled `match` tables.
//! - `conventions`: naming conventions with their own words. Each convention
//!   module has a gate computed once per name from that convention's own
//!   markers; its words are consulted only when its gate is open, so a word of
//!   one convention cannot fire on a name of another.

pub(crate) mod conventions;
pub(crate) mod words;

use crate::lex::{SeparatorKind, Token};
use crate::model::{CandidateZones, ContextTitleMatch, ParsedReleaseMetadata, ReleaseSource};
use conventions::Conventions;
use words::{CodeStrength, LangWord, Marker};

/// One '+'-split part of an eligible token.
#[derive(Debug)]
pub(crate) struct Item<'a> {
    pub(crate) token: usize,
    pub(crate) norm: &'a str,
    pub(crate) raw: &'a str,
    /// Joined to the previous item without whitespace by '+', '-', '_', '/' or ','.
    pub(crate) joined_to_prev: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Case {
    Upper,
    Lower,
    Mixed,
}

pub(crate) fn case_of(raw: &str) -> Case {
    let mut upper = false;
    let mut lower = false;
    for ch in raw.chars().filter(|c| c.is_alphabetic()) {
        upper |= ch.is_uppercase();
        lower |= ch.is_lowercase();
    }
    match (upper, lower) {
        (true, false) => Case::Upper,
        (false, true) => Case::Lower,
        _ => Case::Mixed,
    }
}

fn in_ranges(index: usize, ranges: &[crate::model::TokenRange]) -> bool {
    ranges
        .iter()
        .any(|r| index >= r.start_token && index < r.end_token)
}

fn eligible_mask(
    tokens: &[Token],
    zones: &CandidateZones,
    matches: &[ContextTitleMatch],
) -> Vec<bool> {
    (0..tokens.len())
        .map(|i| {
            !in_ranges(i, &zones.title_zones)
                && !zones
                    .release_group_span
                    .is_some_and(|r| in_ranges(i, &[r]) && !bracketed_language_tag(tokens, r))
                && !matches
                    .iter()
                    .any(|m| i >= m.token_range.start_token && i < m.token_range.end_token)
        })
        .collect()
}

/// `… [PL].mkv`: a group span that is one upper-case language code alone in
/// a bracket is a language tag, not a group (the group pick refuses it too).
fn bracketed_language_tag(tokens: &[Token], r: crate::model::TokenRange) -> bool {
    if r.end_token != r.start_token + 1 {
        return false;
    }
    let Some(t) = tokens.get(r.start_token) else {
        return false;
    };
    let alone = |o: Option<&Token>| o.is_none_or(|o| o.group_id != t.group_id);
    t.bracket_depth > 0
        && t.group_id.is_some()
        && alone(r.start_token.checked_sub(1).and_then(|i| tokens.get(i)))
        && alone(tokens.get(r.start_token + 1))
        && (2..=3).contains(&t.raw.len())
        && t.raw.chars().all(|c| c.is_ascii_uppercase())
        && words::language_word(&t.normalized).is_some_and(|w| {
            !w.ambiguous && matches!(w.strength, CodeStrength::Code2 | CodeStrength::Code3)
        })
}

fn joinable(sep: SeparatorKind) -> bool {
    matches!(
        sep,
        SeparatorKind::Hyphen
            | SeparatorKind::Underscore
            | SeparatorKind::Slash
            | SeparatorKind::Other
    )
}

fn items<'a>(tokens: &'a [Token], eligible: &[bool]) -> Vec<Item<'a>> {
    let mut out = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if !eligible[i] {
            continue;
        }
        let norm_parts: Vec<&str> = token.normalized.split('+').collect();
        let raw_parts: Vec<&str> = token.raw.split('+').collect();
        let same = norm_parts.len() == raw_parts.len();
        for (k, part) in norm_parts.iter().enumerate() {
            if part.is_empty() {
                continue;
            }
            let joined_to_prev = if k > 0 {
                true
            } else {
                i > 0
                    && eligible[i - 1]
                    && joinable(token.separator_before)
                    && !token.separator_before_has_space
                    && tokens[i - 1].group_id == token.group_id
                    && tokens[i - 1].bracket_depth == token.bracket_depth
            };
            out.push(Item {
                token: i,
                norm: part,
                raw: if same { raw_parts[k] } else { &token.raw },
                joined_to_prev,
            });
        }
    }
    out
}

/// Convention gates of the whole name: french, german, hispanic, lusophone.
pub(crate) fn convention_gates(tokens: &[Token]) -> [bool; 4] {
    whole_name_conventions(tokens).gates()
}

/// Convention gates: marker-detected on the general path, the active branch's own otherwise.
fn whole_name_conventions(tokens: &[Token]) -> Conventions {
    let all = items(tokens, &vec![true; tokens.len()]);
    match crate::convention::active_branch() {
        None => Conventions::detect(&all),
        Some(branch) => Conventions::for_branch(branch, &all),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Scope {
    Audio,
    Subtitle,
}

/// Refine source, languages, edition and revision of the candidate's projection.
///
/// `zones` and `matches` are the winning reading's own title, group and context-title spans.
pub(crate) fn refine(
    tokens: &[Token],
    zones: &CandidateZones,
    matches: &[ContextTitleMatch],
    projected: &mut ParsedReleaseMetadata,
) {
    if tokens.is_empty() {
        return;
    }
    let eligible = eligible_mask(tokens, zones, matches);
    let items = items(tokens, &eligible);
    let whole_name_lower = tokens
        .iter()
        .all(|t| case_of(&t.raw) != Case::Upper && case_of(&t.raw) != Case::Mixed);
    // Convention gates look at the whole name: a convention tag the reading put in
    // the title (`Title [PT-BR]` read as part of the title) still marks the convention.
    let conventions = whole_name_conventions(tokens);
    // The leading bracket group (`[Group-Name] Title ...`) names the group, not a language.
    let leading_group = (tokens[0].bracket_depth > 0)
        .then_some(tokens[0].group_id)
        .flatten();
    let lang_items: Vec<Item<'_>> = items
        .iter()
        .filter(|it| leading_group.is_none() || tokens[it.token].group_id != leading_group)
        .map(|it| Item {
            token: it.token,
            norm: it.norm,
            raw: it.raw,
            joined_to_prev: it.joined_to_prev,
        })
        .collect();
    refine_languages(
        tokens,
        &lang_items,
        &conventions,
        whole_name_lower,
        zones.release_group_span.map(|r| r.start_token),
        projected,
    );
    {
        let mut lang_eligible = vec![false; tokens.len()];
        for it in &lang_items {
            lang_eligible[it.token] = true;
        }
        crate::convention::extra_languages(
            tokens,
            &lang_eligible,
            &mut projected.languages_audio,
            &mut projected.languages_subtitles,
        );
    }
    refine_source(tokens, &items, zones, projected);
    refine_edition(&items, projected);
    refine_title_edition(tokens, zones, matches, projected);
    if items.iter().any(|it| words::remux_word(it.norm)) {
        projected.is_remux = true;
    }
    refine_revision(&items, projected);
    refine_disc(&items, projected);
    refine_resolution(tokens, &items, projected);
}

/// `[4K HEVC 10Bit]`: `4K` beside a codec or alone in a bracket names 2160p
/// when no resolution is written.
fn refine_resolution(tokens: &[Token], items: &[Item<'_>], projected: &mut ParsedReleaseMetadata) {
    if projected.quality.is_some() {
        return;
    }
    // `S01E01576p`: a resolution fused onto a whole `SxxEyy` marker.
    if let Some(quality) = tokens.iter().find_map(|t| {
        let norm = t.normalized.as_str();
        let head = crate::parse::strip_trailing_quality_suffix(norm)?;
        let rest = head.strip_prefix('S')?;
        let (season, episode) = rest.split_once('E')?;
        (!season.is_empty()
            && !episode.is_empty()
            && season.bytes().all(|b| b.is_ascii_digit())
            && episode.bytes().all(|b| b.is_ascii_digit()))
        .then(|| crate::parse::trailing_quality_suffix(norm))
        .flatten()
    }) {
        projected.quality = Some(quality);
        return;
    }
    let codec = |w: &str| {
        matches!(
            w,
            "HEVC" | "AVC" | "X264" | "X265" | "H264" | "H265" | "AV1" | "10BIT" | "HDR"
        )
    };
    let hit = items.iter().enumerate().any(|(k, it)| {
        it.norm == "4K"
            && (tokens[it.token].bracket_depth > 0
                || items.get(k + 1).is_some_and(|n| codec(n.norm))
                || k.checked_sub(1).is_some_and(|p| codec(items[p].norm)))
    });
    if hit {
        projected.quality = Some("2160p".to_string());
    }
}

// ------------------------------------------------------------------ full disc

/// An untouched Blu-ray disc: a Blu-ray source with the disc's own video
/// format named (`BluRay.AVC`, `Blu-ray.VC-1`, `BluRay.2160p.HEVC`) and no
/// encoder, remux or rip word; or `Full Blu-ray`, `COMPLETE ... BLURAY`,
/// `BD ISO`.
fn refine_disc(items: &[Item<'_>], projected: &mut ParsedReleaseMetadata) {
    if projected.is_bd_disk {
        return;
    }
    let n: Vec<&str> = items.iter().map(|it| it.norm).collect();
    let next_is = |k: usize, w: &[&str]| n.get(k + 1).is_some_and(|x| w.contains(x));
    let bluray = |k: usize| n[k] == "BLURAY" || (n[k] == "BLU" && next_is(k, &["RAY"]));
    let has_bluray = (0..n.len()).any(bluray);
    let disc_word = (0..n.len()).any(|k| {
        (n[k] == "FULL"
            && (next_is(k, &["BLURAY"]) || (next_is(k, &["BLU"]) && n.get(k + 2) == Some(&"RAY"))))
            || (n[k] == "BD" && next_is(k, &["ISO"]))
    }) || (has_bluray && n.contains(&"COMPLETE"));
    let format = (0..n.len()).any(|k| {
        matches!(n[k], "AVC" | "HEVC" | "VC1" | "MVC" | "MPEG2")
            || (n[k] == "VC" && next_is(k, &["1"]))
            || (n[k] == "MPEG" && next_is(k, &["2"]))
    });
    let blocked = n.iter().any(|w| {
        matches!(
            *w,
            "X264" | "X265" | "H264" | "H265" | "REMUX" | "BDREMUX" | "BDRIP" | "BRRIP" | "720P" | "MKV" | "XVID" | "DVD"
                | "DVDRIP"
        )
    }) || (n.contains(&"1080P") && n.contains(&"HEVC"))
        // German scene encodes name the codec format (`GERMAN.DL.1080p.BluRay.AVC`).
        || (n.contains(&"GERMAN") && (n.contains(&"DL") || n.contains(&"ML")))
        // `3D AVC MVC`: a stereo video stream, carried by encodes as well.
        || (n.contains(&"MVC"));
    if disc_word || (has_bluray && format && !blocked) {
        projected.is_bd_disk = true;
    }
}

// ------------------------------------------------------------------ languages

fn refine_languages(
    tokens: &[Token],
    items: &[Item<'_>],
    conventions: &Conventions,
    whole_name_lower: bool,
    group_start: Option<usize>,
    projected: &mut ParsedReleaseMetadata,
) {
    // Classify every item once.
    let words: Vec<Option<LangWord>> = items
        .iter()
        .enumerate()
        .map(|(k, it)| {
            if let Some(word) = crate::convention::english::language_word(items, k) {
                return Some(word);
            }
            match crate::convention::branch_language_word(it.norm) {
                Some(branch_word) => branch_word,
                None => conventions
                    .language_word(it.norm)
                    .or_else(|| words::language_word(it.norm))
                    .or_else(|| words::language_with_track_affix(it.norm)),
            }
        })
        .collect();
    // Items per bracket group, to spot a group that holds only one language tag (`[PL]`, `(esp)`).
    let mut group_items: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for it in items {
        if let Some(g) = tokens[it.token].group_id {
            *group_items.entry(g).or_default() += 1;
        }
    }
    let mut markers: Vec<Option<Marker>> = items.iter().map(|it| words::marker(it.norm)).collect();
    // Shared fix: a voice-over word right after a language (`UKR MVO`, `Ukr DVO`)
    // marks that language's audio track; it is not a language of its own.
    let mut words = words;

    for k in 1..items.len() {
        if matches!(items[k].norm, "DVO" | "MVO" | "AVO" | "VO" | "VOICEOVER")
            && items[k - 1].token + 1 == items[k].token
            && words[k - 1].is_some()
            && !matches!(
                items[k - 1].norm,
                "DVO" | "MVO" | "AVO" | "VO" | "VOICEOVER"
            )
        {
            words[k] = None;
            markers[k] = Some(Marker::Audio);
        }
    }

    // Runs of joined items; a language in a run with another language is a list member.
    let mut run_id = vec![0usize; items.len()];
    let mut run = 0usize;
    for (k, it) in items.iter().enumerate() {
        if k > 0 && !it.joined_to_prev {
            run += 1;
        }
        run_id[k] = run;
    }
    let mut langs_in_run = vec![0usize; run + 1];
    for (k, w) in words.iter().enumerate() {
        if w.is_some() {
            langs_in_run[run_id[k]] += 1;
        }
    }

    // Bracket groups that carry a subtitle marker and no audio marker.
    let mut sub_groups: Vec<usize> = Vec::new();
    let mut audio_groups: Vec<usize> = Vec::new();
    for (k, it) in items.iter().enumerate() {
        if let (Some(m), Some(g)) = (markers[k], tokens[it.token].group_id) {
            match m {
                Marker::Subtitle => sub_groups.push(g),
                Marker::Audio => audio_groups.push(g),
            }
        }
    }

    // A bracket group whose other items are all technical words (`[1080p rus]`).
    let in_technical_bracket = |k: usize| {
        let Some(g) = tokens[items[k].token].group_id else {
            return false;
        };
        if tokens[items[k].token].bracket_depth == 0 {
            return false;
        }
        let others: Vec<usize> = (0..items.len())
            .filter(|&j| j != k && tokens[items[j].token].group_id == Some(g))
            .collect();
        !others.is_empty()
            && others
                .iter()
                .all(|&j| words::is_technical_word(items[j].norm))
    };
    let mut audio: Vec<&'static str> = Vec::new();
    let mut subs: Vec<&'static str> = Vec::new();
    let mut france_french = false;
    for (k, it) in items.iter().enumerate() {
        let Some(word) = words[k] else { continue };
        let case = case_of(it.raw);
        let list_member = langs_in_run[run_id[k]] >= 2;
        let alone_in_bracket = tokens[it.token]
            .group_id
            .is_some_and(|g| group_items.get(&g) == Some(&1) && tokens[it.token].bracket_depth > 0)
            && !word.ambiguous;
        // The next item is an ordinary word (`Czech.Clock.Commotion`, `Thai ver.`): the
        // language word is part of a phrase, not a tag.
        let next_in_same_group = |n: &Item<'_>| {
            n.token == it.token + 1
                && tokens[n.token].group_id == tokens[it.token].group_id
                && tokens[n.token].bracket_depth == tokens[it.token].bracket_depth
        };
        // `Spa.Eng`: two adjacent language codes are a list whatever joins them.

        // The pair must end at the tag tail (`Spa.Eng.1080p`), not run into words (`Ice.Ice.Baby`).
        let listable = |w: Option<LangWord>| w.is_some_and(|w| w.strength == CodeStrength::Code3);
        let adjacent = |a: usize, b: usize| {
            items[a].token + 1 == items[b].token
                && tokens[items[a].token].group_id == tokens[items[b].token].group_id
                && tokens[items[a].token].bracket_depth == tokens[items[b].token].bracket_depth
        };
        let tail_after = |mut last: usize| {
            while last + 1 < items.len() && adjacent(last, last + 1) && listable(words[last + 1]) {
                last += 1;
            }
            items.get(last + 1).is_none_or(|n| {
                !adjacent(last, last + 1)
                    || words::is_technical_word(n.norm)
                    || markers[last + 1].is_some()
            })
        };
        let distinct = |a: usize, b: usize| words[a].map(|w| w.code) != words[b].map(|w| w.code);
        let list_member = list_member
            || (listable(Some(word))
                && ((k > 0
                    && listable(words[k - 1])
                    && adjacent(k - 1, k)
                    && distinct(k - 1, k)
                    && tail_after(k))
                    || (k + 1 < items.len()
                        && listable(words[k + 1])
                        && adjacent(k, k + 1)
                        && distinct(k, k + 1)
                        && tail_after(k + 1))));
        // `PL.DUAL`, `PL.DL`: an upper-case code right before an audio marker.
        let before_audio_marker = items.get(k + 1).is_some_and(|n| {
            next_in_same_group(n) && (markers[k + 1] == Some(Marker::Audio) || n.norm == "DL")
        });
        // `English & Korean Subbed`: `and` joins two languages, it is not a phrase word.
        let and_list = items
            .get(k + 1)
            .is_some_and(|n| matches!(n.norm, "AND" | "&"))
            && words.get(k + 2).is_some_and(Option::is_some);
        // `Esp LA`, `Español Neutro`: a regional qualifier right after the language.
        let before_region = items
            .get(k + 1)
            .is_some_and(|n| next_in_same_group(n) && words::region_qualifier(n.norm));
        // `HebDub.also.English`: a language fused with its track marker
        // (`HebDub`, `KORSUB`) says what it is, whatever word follows.
        let next_is_plain_word = !and_list
            && !before_region
            && words::language_with_track_affix(it.norm).is_none()
            && items.get(k + 1).is_some_and(|n| {
                next_in_same_group(n)
                    && !list_member
                    && words[k + 1].is_none()
                    && words::is_plain_word(n.norm, n.raw)
            });
        // `x264.CZ-Group`: an upper-case code that closes the technical tail,
        // hyphen-joined to the release group.
        let tail_before_group = k > 0
            && items[k - 1].token + 1 == it.token
            && tokens[items[k - 1].token].group_id == tokens[it.token].group_id
            && words::is_technical_word(items[k - 1].norm)
            && group_start == Some(it.token + 1)
            && tokens.get(it.token + 1).is_some_and(|g| {
                g.separator_before == SeparatorKind::Hyphen && !g.separator_before_has_space
            });
        // `… BDRip 720p Rus`, `… [1987] Rus`: a code that ends the name right
        // after a technical tag or a bracket.
        let closes_tag_tail = it.token + 1 == tokens.len()
            && it.token > 0
            && tokens[it.token].bracket_depth == 0
            && {
                let prev = &tokens[it.token - 1];
                prev.bracket_depth > 0 || words::is_technical_word(prev.normalized.as_str())
            };
        let next_is_technical = items
            .get(k + 1)
            .is_some_and(|n| next_in_same_group(n) && words::is_technical_word(n.norm));
        // `Eng Hardsub`, `Eng Subs`: a code written right before a subtitle
        // marker names that track whatever its case.
        let before_sub_marker = !word.ambiguous
            && items
                .get(k + 1)
                .is_some_and(|n| next_in_same_group(n) && markers[k + 1] == Some(Marker::Subtitle));
        // A language before a voice-over word names the audio language.
        let before_voiceover = !word.ambiguous
            && matches!(word.strength, CodeStrength::Code3 | CodeStrength::Name)
            && items.get(k + 1).is_some_and(|n| {
                n.token == it.token + 1
                    && matches!(n.norm, "DVO" | "MVO" | "AVO" | "VO" | "VOICEOVER")
            });
        let accepted = before_voiceover
            || !next_is_plain_word
                && match word.strength {
                    CodeStrength::Name => true,
                    CodeStrength::Code3 => {
                        (case == Case::Upper && !word.ambiguous)
                            || (list_member && case != Case::Lower)
                            || alone_in_bracket
                            || (!word.ambiguous && in_technical_bracket(k))
                            || (!word.ambiguous && before_region && case != Case::Lower)
                            || (!word.ambiguous && closes_tag_tail && case != Case::Lower)
                            || (before_sub_marker && case != Case::Lower)
                    }
                    CodeStrength::Code2 => {
                        case == Case::Upper
                            && (list_member
                                || (before_audio_marker && !word.ambiguous)
                                || (!word.ambiguous
                                    && (alone_in_bracket
                                        || next_is_technical
                                        || tail_before_group)))
                    }
                    CodeStrength::Convention => true,
                };
        let _ = whole_name_lower;
        let accepted = accepted && !(false);
        if !accepted {
            continue;
        }
        let mut scope = if word.subtitle {
            Scope::Subtitle
        } else {
            Scope::Audio
        };
        // A subtitle marker right after the language (or after its list) names subtitles.
        let mut j = k + 1;
        while j < items.len() && run_id[j] == run_id[k] && words[j].is_some() {
            j += 1;
        }
        let next_marker =
            if j < items.len() && (run_id[j] == run_id[k] || items[j].token == it.token + 1) {
                markers[j]
            } else {
                None
            };
        // ... or a subtitle marker right before it ("SUB ENG").
        let mut p = k;
        while p > 0 && run_id[p - 1] == run_id[k] && words[p - 1].is_some() {
            p -= 1;
        }
        let prev_marker =
            if p > 0 && (run_id[p - 1] == run_id[k] || items[p - 1].token + 1 == items[p].token) {
                markers[p - 1]
            } else {
                None
            };
        if next_marker == Some(Marker::Subtitle) || prev_marker == Some(Marker::Subtitle) {
            scope = Scope::Subtitle;
        }
        // A fansub subtitle name names audio outside a bracket
        // (`Title.2026.Tagalog.WEB-DL`) or beside an audio marker (`Tagalog Dub`);
        // a written subtitle tag (`VOSTFR`, `KORSUB`) stays a subtitle.
        if word.subtitle
            && word.strength == CodeStrength::Name
            && (tokens[it.token].bracket_depth == 0
                || next_marker == Some(Marker::Audio)
                || prev_marker == Some(Marker::Audio))
        {
            scope = Scope::Audio;
        }
        // `SUB (Rus, Eng)`: a subtitle marker right before an adjacent code pair.
        if list_member {
            let mut q = k;
            while q > 0 && adjacent(q - 1, q) && listable(words[q - 1]) {
                q -= 1;
            }
            if q > 0
                && markers[q - 1] == Some(Marker::Subtitle)
                && items[q - 1].token + 1 == items[q].token
            {
                scope = Scope::Subtitle;
            }
        }
        // Shared fix: every language of a list of adjacent language tokens that a
        // subtitle marker opens or closes is a subtitle language (`SUBS.ENG.FRE`).
        if adjacent_list_marker(tokens, items, &words, &markers, k) == Some(Marker::Subtitle) {
            scope = Scope::Subtitle;
        }
        // `[RO-TRSub]`: a code hyphen-joined to a fused subtitle word
        // (`TRSub`) shares its subtitle scope.
        if items.get(k + 1).is_some_and(|n| {
            n.token == it.token + 1
                && tokens[n.token].separator_before == SeparatorKind::Hyphen
                && !tokens[n.token].separator_before_has_space
                && words::language_with_track_affix(n.norm).is_some_and(|w| w.subtitle)
        }) {
            scope = Scope::Subtitle;
        }
        if let Some(g) = tokens[it.token].group_id
            && sub_groups.contains(&g)
            && !audio_groups.contains(&g)
        {
            scope = Scope::Subtitle;
        }
        // Shared fix: `[Multiple Subtitle] [ENG][SPA][RUS]`: a row of one-language
        // brackets right after a subtitle marker lists subtitle languages.
        if alone_in_bracket {
            let alone = |q: usize| {
                tokens[items[q].token].bracket_depth > 0
                    && tokens[items[q].token]
                        .group_id
                        .is_some_and(|g| group_items.get(&g) == Some(&1))
            };
            let mut q = k;
            while q > 0
                && words[q - 1].is_some()
                && items[q - 1].token + 1 == items[q].token
                && alone(q - 1)
            {
                q -= 1;
            }
            if q > 0
                && markers[q - 1] == Some(Marker::Subtitle)
                && items[q - 1].token + 1 == items[q].token
            {
                scope = Scope::Subtitle;
            }
        }
        // `[CHS-ENG]`: a language joined to a subtitle script code (`CHS`, `CHT`)
        // is listed with it as a subtitle language.
        if (0..items.len()).any(|j| {
            j != k
                && run_id[j] == run_id[k]
                && words[j].is_some_and(|w| w.subtitle)
                && matches!(items[j].norm, "CHS" | "CHT" | "BIG5" | "GB")
        }) {
            scope = Scope::Subtitle;
        }
        if scope == Scope::Audio && conventions.subtitled_release(word.code) {
            scope = Scope::Subtitle;
        }
        // `[Group] Title [PT-BR]` with no dub word: Brazilian Portuguese subtitles.
        let next_token_is = |w: &str| tokens.get(it.token + 1).is_some_and(|t| t.normalized == w);
        let prev_token_is = |w: &str| it.token > 0 && tokens[it.token - 1].normalized == w;
        let pt_br_subtitles = scope == Scope::Audio
            && word.code == "por"
            && (it.norm == "PTBR"
                || (it.norm == "BR" && prev_token_is("PT"))
                || (it.norm == "PT" && next_token_is("BR")))
            && tokens[0].bracket_depth > 0
            && !tokens.iter().any(|t| {
                matches!(
                    t.normalized.as_str(),
                    "DUAL"
                        | "DUALAUDIO"
                        | "DUBLADO"
                        | "DUBLAGEM"
                        | "DUB"
                        | "DUBS"
                        | "DUBBED"
                        | "MULTIAUDIO"
                ) || (t.normalized == "AUDIO" && tokens.iter().any(|u| u.normalized == "MULTI"))
            });
        if pt_br_subtitles {
            if !subs.contains(&"por-BR") {
                subs.push("por-BR");
            }
            continue;
        }
        let target = match scope {
            Scope::Audio => &mut audio,
            Scope::Subtitle => &mut subs,
        };
        // A regional tag names a regional audio track; a subtitle tag stays
        // the base language.
        let regional = if scope == Scope::Audio {
            regional_codes(items, k, word.code)
        } else {
            None
        };
        for code in regional
            .unwrap_or(&[])
            .iter()
            .copied()
            .chain(regional.is_none().then_some(word.code))
        {
            if !target.contains(&code) {
                target.push(code);
            }
        }
        if regional.is_some_and(|codes| codes.contains(&"fra")) {
            france_french = true;
        } else if word.code == "fra"
            && scope == Scope::Audio
            && matches!(it.norm, "VFF" | "VFI" | "TRUEFRENCH")
        {
            france_french = true;
        }
    }
    {
        // The regional variant replaces its base language (`Spanish.Latino`
        // is spa-419 only); a France-French tag keeps fra beside fra-CA.
        let has = |audio: &Vec<&'static str>, code: &str| audio.contains(&code);
        if has(&audio, "spa-419") {
            audio.retain(|code| *code != "spa");
        }
        if has(&audio, "por-BR") {
            audio.retain(|code| *code != "por");
        }
        if has(&audio, "fra-CA") && !france_french {
            audio.retain(|code| *code != "fra");
        }
    }
    projected.languages_audio = audio.into_iter().map(str::to_string).collect();
    projected.languages_subtitles = subs.into_iter().map(str::to_string).collect();
}

/// The regional audio codes an accepted language word names, if it is a
/// regional tag: `LATINO` / `LAT` / `es-419` spa-419; `PTBR`, `PT-BR`,
/// `DUBLADO`, `Brazilian Portuguese` por-BR; `VFQ` fra-CA; `VF2` fra and fra-CA.
fn regional_codes(items: &[Item<'_>], k: usize, code: &str) -> Option<&'static [&'static str]> {
    let norm = items[k].norm;
    let after_pt = k > 0 && items[k].joined_to_prev && items[k - 1].norm == "PT";
    match (code, norm) {
        ("spa", "LATINO" | "LAT") => Some(&["spa-419"]),
        ("por", "PTBR" | "DUBLADO" | "BRAZILIAN") => Some(&["por-BR"]),
        ("por", "BR") if after_pt => Some(&["por-BR"]),
        ("por", "PORTUGUESE") if k > 0 && items[k - 1].norm == "BRAZILIAN" => Some(&["por-BR"]),
        ("spa", "ES")
            if items
                .get(k + 1)
                .is_some_and(|next| next.joined_to_prev && next.norm == "419") =>
        {
            Some(&["spa-419"])
        }
        ("fra", "VFQ") => Some(&["fra-CA"]),
        ("fra", "VF2") => Some(&["fra", "fra-CA"]),
        _ => None,
    }
}

/// The marker that opens or closes the list of adjacent language items around
/// item `k` (adjacent tokens of one bracket group and depth).
fn adjacent_list_marker(
    tokens: &[Token],
    items: &[Item<'_>],
    words: &[Option<LangWord>],
    markers: &[Option<Marker>],
    k: usize,
) -> Option<Marker> {
    let adjacent = |a: usize, b: usize| {
        let (ta, tb) = (items[a].token, items[b].token);
        (tb == ta || tb == ta + 1)
            && tokens[ta].group_id == tokens[tb].group_id
            && tokens[ta].bracket_depth == tokens[tb].bracket_depth
    };
    let mut first = k;
    while first > 0 && adjacent(first - 1, first) && words[first - 1].is_some() {
        first -= 1;
    }
    let mut last = k;
    while last + 1 < items.len() && adjacent(last, last + 1) && words[last + 1].is_some() {
        last += 1;
    }
    let before = (first > 0 && adjacent(first - 1, first))
        .then(|| markers[first - 1])
        .flatten();
    let after = (last + 1 < items.len() && adjacent(last, last + 1))
        .then(|| markers[last + 1])
        .flatten();
    // The marker that opens the list wins; a closing marker counts when none opens it.
    before.or(after)
}

// ------------------------------------------------------------------ source

fn refine_source(
    tokens: &[Token],
    items: &[Item<'_>],
    zones: &CandidateZones,
    projected: &mut ParsedReleaseMetadata,
) {
    let last = tokens.len() - 1;
    let mut found: Vec<(usize, ReleaseSource)> = Vec::new();
    let mut weak: Vec<(usize, ReleaseSource)> = Vec::new();
    for it in items {
        // A trailing `.ts` is a file extension, not a source.
        if it.token == last
            && tokens[last].separator_before == SeparatorKind::Dot
            && words::is_container_word(it.norm)
        {
            continue;
        }
        // A source word is written as one alphanumeric word (`[T#S]` is not `TS`);
        // on the convention path a comma closing a list entry (`DVDRip, HDTVRip`,
        // `[1080p,BluRay,DTS]`) is not part of it, and a comma list written
        // without spaces (`1080p,BluRay,DTS,x264`, one token) is read entry by
        // entry.
        let (raw, norm) = { (it.raw.trim_end_matches(','), it.norm.trim_end_matches(',')) };
        let listed = (raw.contains(','))
            .then(|| {
                raw.split(',')
                    .filter(|entry| !entry.is_empty() && entry.chars().all(char::is_alphanumeric))
                    .find_map(|entry| {
                        let upper = entry.to_uppercase();
                        words::source_word(&upper)
                            .or_else(|| words::source_with_resolution(&upper))
                            .map(|source| (entry, source))
                    })
            })
            .flatten();
        if let Some((entry, source)) = listed {
            if words::weak_source_word(entry) {
                weak.push((it.token, source));
            } else {
                found.push((it.token, source));
            }
            continue;
        }
        if raw.is_empty() || !raw.chars().all(char::is_alphanumeric) {
            continue;
        }
        if let Some(source) =
            words::source_word(norm).or_else(|| words::source_with_resolution(norm))
        {
            if words::weak_source_word(raw) {
                weak.push((it.token, source));
            } else {
                found.push((it.token, source));
            }
        } else if it.norm == "DTV" {
            // `dTV` is the TV source only where it ends the tag region: after it
            // come technical words, the release group or an `от`/`by` credit.
            let in_group = |token: usize| {
                zones
                    .release_group_span
                    .is_some_and(|span| (span.start_token..span.end_token).contains(&token))
            };
            let later: Vec<&Item<'_>> = items.iter().filter(|o| o.token > it.token).collect();
            let credit = later.first().is_some_and(|o| matches!(o.norm, "ОТ" | "BY"));
            if credit
                || later
                    .iter()
                    .all(|o| words::is_technical_word(o.norm) || in_group(o.token))
            {
                found.push((it.token, ReleaseSource::Hdtv));
            }
        }
    }
    // A weak source word counts only when no other source word is written.
    if found.is_empty() {
        found = weak;
    }
    // `WEB-Rip` (two tokens) is WEBRip.
    for pair in items.windows(2) {
        if pair[0].norm == "WEB" && pair[1].norm == "RIP" && pair[1].joined_to_prev {
            if let Some(entry) = found.iter_mut().find(|(t, _)| *t == pair[0].token) {
                entry.1 = ReleaseSource::WebRip;
            }
        }
    }
    let Some(&(first_token, first)) = found.first() else {
        // A source the enrichment pass read from a fused word (`webri6ch`, `BD3D`) stays.
        if let Some(current) = projected.source
            && items.iter().any(|it| fused_source_word(it.norm, current))
        {
            return;
        }
        // Nothing in the attribute zone backs a source (a `Webisode` title word,
        // a `.ts` extension, a word inside the title).
        projected.source = None;
        return;
    };
    // Two different sources, each a bracket field of its own
    // (`[WEB-DL] [BluRay]`), conflict: the source stays unset. A source list
    // inside one field or in running text (`BDRip 720p, DVDRip-AVC`,
    // `[DVD & BD 1080p]`) keeps its first source.
    if projected.source.is_none()
        && found.iter().any(|(_, f)| *f != first)
        && found.iter().all(|(t, _)| alone_in_field(tokens, *t))
    {
        return;
    }
    // A running-text source followed by a different source alone in its own
    // bracket field (`720p WEB-DL [1080p] [BluRay]`) conflicts too.
    if found.iter().any(|(_, f)| *f != first)
        && found[1..]
            .iter()
            .all(|(t, f)| *f == first || alone_in_field(tokens, *t))
        && found[1..]
            .iter()
            .any(|(t, f)| *f != first && alone_in_field(tokens, *t))
    {
        projected.source = None;
        return;
    }
    let chosen = match projected.source {
        Some(current) if found.iter().any(|(_, f)| *f == current) => {
            *found.iter().find(|(_, f)| *f == current).expect("present")
        }
        // An earlier pass may have turned WEBRip into WEB-DL for a service tag
        // anywhere in the name; re-decide below with the adjacency rule.
        Some(ReleaseSource::WebDl) if found.iter().any(|(_, f)| *f == ReleaseSource::WebRip) => {
            *found
                .iter()
                .find(|(_, f)| *f == ReleaseSource::WebRip)
                .expect("present")
        }
        _ => (first_token, first),
    };
    // A written WEBRip stays WEBRip after a streaming-service tag; only a
    // bare `WEB` reads as WEB-DL.
    let (_, source) = chosen;
    let _ = zones;
    projected.source = Some(source);
}

/// The token opens a bracket field that holds only it (hyphen-joined parts
/// such as `WEB-DL` included).
fn alone_in_field(tokens: &[Token], token: usize) -> bool {
    let open =
        |k: SeparatorKind| matches!(k, SeparatorKind::OpenBracket | SeparatorKind::OpenParen);
    let close =
        |k: SeparatorKind| matches!(k, SeparatorKind::CloseBracket | SeparatorKind::CloseParen);
    if !open(tokens[token].separator_before) {
        return false;
    }
    let mut end = token;
    while !close(tokens[end].separator_after)
        && tokens
            .get(end + 1)
            .is_some_and(|next| next.separator_before == SeparatorKind::Hyphen)
    {
        end += 1;
    }
    close(tokens[end].separator_after)
}

/// A word fusing a source with other text (`WEBRI6CH`, `BD3D`, `BLURAY3D`).
fn fused_source_word(norm: &str, source: ReleaseSource) -> bool {
    if words::source_word(norm).is_some() {
        return false;
    }
    match source {
        ReleaseSource::WebRip => norm.starts_with("WEBRI"),
        ReleaseSource::BluRay => norm.starts_with("BLURAY") || norm.starts_with("BD"),
        ReleaseSource::WebDl => norm.starts_with("WEBDL"),
        _ => false,
    }
}

// ------------------------------------------------------------------ edition

fn refine_edition(items: &[Item<'_>], projected: &mut ParsedReleaseMetadata) {
    let norms: Vec<&str> = items.iter().map(|it| it.norm).collect();
    let mut editions: Vec<&'static str> = Vec::new();
    let mut k = 0;
    while k < norms.len() {
        if let Some((edition, used)) = words::edition_at(&norms, k) {
            if !editions.contains(&edition) {
                editions.push(edition);
            }
            k += used;
        } else {
            k += 1;
        }
    }
    // `Hybrid` names a mixed-source encode, not a cut of the work.
    let read = projected
        .edition
        .take()
        .filter(|e| !e.eq_ignore_ascii_case("hybrid"));
    let mut out: Vec<String> = Vec::new();
    // An alternate-cut edition (`Alternate Ending`, `Alternate Cut`) is the
    // whole edition: another edition word beside it is not appended.
    if let Some(e) = read.as_deref().filter(|e| {
        // Alternate cuts only: `Extended`, `Unrated` and the like keep other
        // edition words beside them (`EXTENDED.REMASTERED`).
        let lower = e.to_ascii_lowercase();
        crate::enrichment::is_alternate_cut_edition(e)
            && ["alternate", "ultimate", "redux", "fan edit", "assembly"]
                .iter()
                .any(|w| lower.contains(w))
    }) {
        projected.edition = Some(e.to_string());
        return;
    }
    if let Some(e) = read {
        out.push(e);
    }
    // An alternate-cut edition already read (`Extended` before
    // `Alternate Ending`) is the whole edition; a second one is not appended.
    let alt_cut = out
        .iter()
        .any(|o| crate::enrichment::is_alternate_cut_edition(o));
    for e in editions {
        if alt_cut && crate::enrichment::is_alternate_cut_edition(e) {
            continue;
        }
        if !out.iter().any(|o| words::same_edition(o, e)) {
            out.push(e.to_string());
        }
    }
    projected.edition = (!out.is_empty()).then(|| out.join(" "));
}

/// Editions written in the title zone: an edition word that closes the title
/// before the year or tags (`Title Unrated [2025]`, `Title.REMASTERED.DVDRip`),
/// or a two-word edition phrase (`Theatrical Feature Title`). The title keeps
/// its words; the edition is read as well.
fn refine_title_edition(
    tokens: &[Token],
    zones: &CandidateZones,
    matches: &[ContextTitleMatch],
    projected: &mut ParsedReleaseMetadata,
) {
    let mut found: Vec<&'static str> = Vec::new();
    for r in &zones.title_zones {
        if r.end_token >= tokens.len() || r.end_token <= r.start_token + 1 {
            continue;
        }
        let norms: Vec<&str> = (r.start_token..r.end_token)
            .map(|i| tokens[i].normalized.as_str())
            .collect();
        let mut k = 0;
        while k < norms.len() {
            if let Some((edition, used)) = words::edition_at(&norms, k) {
                // Never the whole title; `Final Cut` is a common title
                // (`FINAL CUT EP01`); `HD Remaster` is a release line, not
                // the `Remastered` edition.
                let whole = used == norms.len();
                let closes = k > 0 && k + used == norms.len() && norms[k] != "REMASTER";
                // Words the catalog title itself holds (`The Alternate Ending`)
                // are that title, not an edition. An alias that lists an
                // edition (`Title (Extended Edition)`) does not make it title.
                let (first, last) = (r.start_token + k, r.start_token + k + used);
                let catalog_words = matches.iter().any(|m| {
                    m.kind == crate::model::ContextTitleMatchKind::CanonicalTitle
                        && m.token_range.start_token <= first
                        && last <= m.token_range.end_token
                });
                if !whole && !catalog_words && ((used == 2 && norms[k] != "FINAL") || closes) {
                    found.push(edition);
                }
                k += used;
            } else {
                k += 1;
            }
        }
    }
    if found.is_empty() {
        return;
    }
    let mut out: Vec<String> = projected
        .edition
        .take()
        .map(|e| vec![e])
        .unwrap_or_default();
    for e in found {
        if !out.iter().any(|o| words::same_edition(o, e)) {
            out.push(e.to_string());
        }
    }
    projected.edition = Some(out.join(" "));
}

// ------------------------------------------------------------------ revision

fn refine_revision(items: &[Item<'_>], projected: &mut ParsedReleaseMetadata) {
    // An anime version vN (fused `05v3` or standalone `v3`) is revision N-1.

    let count = |v: i32| v - 1;
    let mut best = projected.revision;
    if let Some(v) = projected.anime_version.filter(|v| (2..=20).contains(v)) {
        best = best.max(count(v as i32));
    }
    for it in items {
        if let Some(v) = words::standalone_version(it.norm) {
            best = best.max(count(v));
            // The same word is the upload's version and marks it a proper
            // (`S01E92.v2`, `S01 v2`, `[V2]`), as a fused `05v2` does.
            projected.is_proper_upload = true;
            projected.anime_version.get_or_insert(v as u32);
        }
    }
    // Each fix token adds one revision (`REPACK.PROPER` = 2), and so does a
    // capital `REAL` outside the title (`REAL.PROPER` = 2, bare `REAL` = 1).
    {
        let mut total = 0i32;
        let mut numbered = 0i32;
        // Only tag-cased tokens stack: `Proper` in a title and a lower-case
        // group (`-get.proper`) are words, not fix tokens.
        // A fix word '+'-joined to a tag (`H.264+Repack`) is a fix token in any case.
        let plus_joined = |k: usize| k > 0 && items[k - 1].token == items[k].token;
        for (k, it) in items
            .iter()
            .enumerate()
            .filter(|(k, it)| !it.raw.chars().any(char::is_lowercase) || plus_joined(*k))
        {
            if let Some((revision, repack)) = crate::enrichment::parse_revision_token(it.norm) {
                // Each fix token adds one; a numbered one (`REPACK3`)
                // sets its number and does not add (`REPACK3.REPACK2` is 3).
                if it.norm.ends_with(|c: char| c.is_ascii_digit()) {
                    numbered = numbered.max(revision);
                } else {
                    total = total.saturating_add(revision);
                }
                if plus_joined(k) {
                    projected.is_proper_upload = true;
                    projected.is_repack |= repack;
                }
            } else if it.raw == "REAL" {
                total = total.saturating_add(1);
            }
        }
        best = best.max(total).max(numbered);
    }
    projected.revision = best;
}
