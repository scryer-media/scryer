//! Bilingual titles in the Russian tracker and CJK fansub branches.
//!
//! A name in these conventions often states its title more than once:
//! `Кириллица / Latin`, `Native / Romaji`, `Romaji | English | Кириллица`,
//! `A / B / C`, or a native run followed by its romaji with no separator.
//! The parse keeps one title as the primary and the others as variants:
//!
//! - Russian tracker: with `|` separators the first title; with `/` the last
//!   title written in Latin script, else the first. A title starting outside
//!   brackets ends at the first square bracket (`Шоу [эфир от 14.07]`).
//! - CJK fansub: the first title. A trailing season marker (`第三季`, `S2`,
//!   `2nd Season`) is not part of a title.
//!
//! Outside these two branches nothing here runs.

use super::{Branch, active_branch};
use crate::lex::Token;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Script {
    Latin,
    Cyrillic,
    Cjk,
    Neutral,
}

fn is_cjk_char(c: char) -> bool {
    matches!(c,
        '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}'
        | '\u{F900}'..='\u{FAFF}' | '\u{AC00}'..='\u{D7AF}' | '\u{FF66}'..='\u{FF9F}')
}

fn script_of(text: &str) -> Script {
    if text.chars().any(is_cjk_char) {
        Script::Cjk
    } else if text.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c)) {
        Script::Cyrillic
    } else if text.chars().any(char::is_alphabetic) {
        Script::Latin
    } else {
        Script::Neutral
    }
}

/// Splits the title tokens into the primary title and its alternates.
/// None when the active branch has no rule.
pub(crate) fn split_title_alternates(
    tokens: &[Token],
    title_indices: &[usize],
) -> Option<(Vec<usize>, Vec<Vec<usize>>)> {
    let branch = active_branch()?;
    if !matches!(branch, Branch::RussianTracker | Branch::CjkFansub) || title_indices.is_empty() {
        return None;
    }
    // Token spans index the lexed text (folded brackets, split fields), not
    // the name as written.
    let lexed = super::with_input(str::to_string);
    let raw = { lexed.as_str() };
    let mut indices = title_indices.to_vec();
    if branch == Branch::RussianTracker
        && tokens
            .get(indices[0])
            .is_some_and(|token| token.bracket_depth == 0)
        && let Some(position) = indices.iter().position(|index| {
            tokens
                .get(*index)
                .is_some_and(|token| token.bracket_depth > 0)
                && raw_between_has(tokens, raw, *index, '[')
        })
        && position > 0
    {
        indices.truncate(position);
    }
    let mut groups: Vec<Vec<usize>> = vec![Vec::new()];
    let mut pipe = false;
    for (n, index) in indices.iter().enumerate() {
        // A token that is only a `|` or `/` separates two titles.
        let raw_token = tokens[*index].raw.trim();
        if tokens[*index].normalized.is_empty()
            && !raw_token.is_empty()
            && raw_token
                .chars()
                .all(|c| matches!(c, '/' | '|' | '／' | '｜'))
        {
            pipe |= raw_token.contains(['|', '｜']);
            groups.push(Vec::new());
            continue;
        }
        if n > 0 {
            if let Some(separator) = title_separator(tokens, raw, indices[n - 1], *index) {
                pipe |= separator == '|';
                groups.push(Vec::new());
            } else if branch == Branch::CjkFansub
                && tokens[indices[n - 1]].group_id != tokens[*index].group_id
                && (closes_then_opens(raw_gap(tokens, raw, indices[n - 1], *index))
                    || (lenticular_token(&tokens[indices[n - 1]])
                        && raw_gap(tokens, raw, indices[n - 1], *index).contains(['[', '【'])))
            {
                // `[群花绽放、彷如修罗][Hana wa Saku]`: each bracket states a title.
                groups.push(Vec::new());
            }
        }
        groups.last_mut().expect("one group").push(*index);
    }
    groups.retain(|group| !group.is_empty());
    if branch == Branch::CjkFansub {
        // `★10月新番★`, `[ViuTV粵語]`: a season or dub tag ahead of the title.
        for group in &mut groups {
            while group.len() > 1 && is_cjk_tag_token(&tokens[group[0]].normalized) {
                group.remove(0);
            }
        }
        groups
            .retain(|group| !(group.len() == 1 && is_cjk_tag_token(&tokens[group[0]].normalized)));
        // `【今晚月色真美】[青之箱 …]`: a lenticular group ahead of the titled
        // bracket names the group, not the title.
        if groups.len() >= 2
            && (lenticular_group(tokens, raw, &groups[0])
                || (groups[0].len() == 1
                    && groups[0].first().is_some_and(|first| first == &0)
                    && lenticular_token(&tokens[groups[0][0]])))
        {
            groups.remove(0);
        }
    }
    if groups.len() == 1 && branch == Branch::CjkFansub {
        groups = script_split(tokens, &groups[0]);
    }
    let groups: Vec<Vec<usize>> = groups
        .into_iter()
        .map(|group| strip_season_tail(tokens, strip_version_note(tokens, group), branch))
        .filter(|group| !group.is_empty())
        .collect();
    if groups.len() < 2 {
        return groups.into_iter().next().map(|group| (group, Vec::new()));
    }
    let primary = match branch {
        Branch::RussianTracker if !pipe => groups
            .iter()
            .rposition(|group| {
                let scripts: Vec<Script> = group
                    .iter()
                    .map(|index| script_of(&tokens[*index].normalized))
                    .collect();
                scripts.contains(&Script::Latin)
                    && !scripts.contains(&Script::Cyrillic)
                    && !scripts.contains(&Script::Cjk)
            })
            .unwrap_or(0),
        _ => 0,
    };
    let mut others = groups.clone();
    let first = others.remove(primary);
    Some((first, others))
}

/// The complete titles a name states, for the title keys, on every branch.
///
/// The title region holds the title tokens up to the first bracket that holds
/// numbering (a year, a range, `[TV-2]`, `(season 2)`, `[15 из 24]`): numbering
/// is never key text. A separator after such a bracket opens the next title
/// (`Title (2024) / Other Title (2024)`); otherwise the region ends there.
/// Inside the region, ` / `, `|`, `／` and a native run followed by its romaji
/// separate titles, and each title loses a trailing season marker. A leading
/// `Channel.` or `Channel:` word is also offered without it.
pub(crate) fn title_parts(tokens: &[Token], title_indices: &[usize]) -> Vec<Vec<usize>> {
    if title_indices.is_empty() {
        return Vec::new();
    }
    let raw = super::with_input(str::to_string);
    let first_group = tokens[title_indices[0]].group_id;
    let numbering_group = |group: Option<usize>| {
        let Some(group) = group else { return false };
        if Some(group) == first_group {
            return false;
        }
        let inner: Vec<&Token> = tokens
            .iter()
            .filter(|token| token.group_id == Some(group))
            .collect();
        let numbered = inner
            .iter()
            .any(|token| token.normalized.chars().any(|c| c.is_ascii_digit()));
        let words = inner
            .iter()
            .filter(|token| {
                token.normalized.chars().any(char::is_alphabetic)
                    && !token.normalized.chars().any(|c| c.is_ascii_digit())
            })
            .count();
        numbered && words <= 2
    };
    let mut parts: Vec<Vec<usize>> = vec![Vec::new()];
    let mut closed = false;
    let mut previous: Option<usize> = None;
    for index in title_indices {
        let token = &tokens[*index];
        let raw_token = token.raw.trim();
        if token.normalized.is_empty()
            && !raw_token.is_empty()
            && raw_token
                .chars()
                .all(|c| matches!(c, '/' | '|' | '／' | '｜'))
        {
            parts.push(Vec::new());
            closed = false;
            continue;
        }
        if numbering_group(token.group_id) {
            closed = true;
            continue;
        }
        // A bracket of only language or type words (`[English + Français]`,
        // `(TV)`) is a tag, never title text.
        if tag_group(tokens, token.group_id) || version_note_group(tokens, token.group_id) {
            continue;
        }
        // Numbering and track words end the title region (`Title - 01`,
        // `Title 01 a 12`, `Title S00 (...)`, `Title S1+OVA`, `Title Sub Español`).
        if !parts.last().expect("one part").is_empty() && region_end(tokens, *index) {
            closed = true;
            continue;
        }
        if let Some(left) = previous {
            // The close of a leading bracket separates it from the title after
            // it (`[Group x Group] Title`).
            let bracketed = tokens[left].group_id.is_some()
                && tokens[left].group_id == tokens[0].group_id
                && token.group_id != tokens[left].group_id;
            let separated = bracketed || title_separator(tokens, &raw, left, *index).is_some();
            if closed && !separated {
                break;
            }
            if separated {
                parts.push(Vec::new());
            }
        }
        closed = false;
        parts.last_mut().expect("one part").push(*index);
        previous = Some(*index);
    }
    parts.retain(|part| !part.is_empty());
    // A leading bracket ahead of the title is the group position, not a title.
    if parts.len() > 1
        && parts[0].first() == Some(&0)
        && tokens[0].group_id.is_some()
        && parts[0]
            .iter()
            .all(|index| tokens[*index].group_id == tokens[0].group_id)
    {
        parts.remove(0);
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    for part in parts {
        for piece in script_split(tokens, &part) {
            let mut piece = strip_season_marker(tokens, piece);
            while piece.len() > 1 && is_cjk_tag_token(&tokens[piece[0]].normalized) {
                piece.remove(0);
            }
            if piece.is_empty()
                || (piece.len() == 1 && is_cjk_tag_token(&tokens[piece[0]].normalized))
            {
                continue;
            }
            // `Discovery. Title`, `Channel: Title`: also offered without the prefix.
            let prefix = (1..=2).find(|&cut| {
                piece.len() >= cut + 2
                    // `Love (ft. Name)`: a dot inside a bracket is no channel prefix.
                    && piece[..=cut].iter().all(|index| tokens[*index].bracket_depth == 0)
                    && {
                    let gap = raw_gap(tokens, &raw, piece[cut - 1], piece[cut]);
                    // Cleaning turns `: ` into two spaces before lexing.
                    (gap.trim_start().starts_with('.') && gap.ends_with(' ')) || gap == "  "
                }
            });
            let rest = prefix.map(|cut| piece[cut..].to_vec());
            if !out.contains(&piece) {
                out.push(piece);
            }
            if let Some(rest) = rest
                && !out.contains(&rest)
            {
                out.push(rest);
            }
        }
    }
    out
}

/// `Name A (Name B)` with the parenthesis closing the
/// title gives Name A as the title and Name B as a variant. A year, a
/// country or language code, a number or a technical word in the
/// parenthesis keeps it as written.
pub(crate) fn split_paren_alternate(
    tokens: &[Token],
    title_indices: &[usize],
) -> Option<(Vec<usize>, Vec<Vec<usize>>)> {
    use crate::lex::SeparatorKind;
    if title_indices.len() < 2 {
        return None;
    }
    let last = *title_indices.last()?;
    let group = tokens[last].group_id?;
    let at = title_indices
        .iter()
        .position(|index| tokens[*index].group_id == Some(group))?;
    if at == 0
        || title_indices[at..]
            .iter()
            .any(|index| tokens[*index].group_id != Some(group))
    {
        return None;
    }
    let inner: Vec<usize> = (0..tokens.len())
        .filter(|index| tokens[*index].group_id == Some(group))
        .collect();
    if inner != title_indices[at..]
        || tokens[inner[0]].separator_before != SeparatorKind::OpenParen
        || tokens[title_indices[at - 1]].bracket_depth >= tokens[inner[0]].bracket_depth
    {
        return None;
    }
    const CODES: &[&str] = &[
        "US", "UK", "AU", "NZ", "CA", "JP", "KR", "FR", "DE", "IT", "ES", "BR", "MX", "IN", "CN",
        "TW", "HK",
    ];
    let plain = inner.iter().all(|index| {
        let norm = tokens[*index].normalized.as_str();
        !norm.is_empty()
            && norm.chars().any(char::is_alphabetic)
            && !crate::lattice_attrs::words::is_technical_word(norm)
            && crate::lattice_attrs::words::language_word(norm).is_none()
            && crate::lattice_attrs::words::marker(norm).is_none()
    }) && !(inner.len() == 1
        && (CODES.contains(&tokens[inner[0]].normalized.as_str())
            || tokens[inner[0]].normalized.len() < 3));
    // A qualifier (`(ft. Name)`, `(Featuring Name)`) is part of one title.
    let qualifier = matches!(
        tokens[inner[0]].normalized.as_str(),
        "FT" | "FEAT" | "FEATURING"
    );
    if !plain || qualifier {
        return None;
    }
    Some((title_indices[..at].to_vec(), vec![inner]))
}

fn raw_gap<'a>(tokens: &[Token], raw: &'a str, left: usize, right: usize) -> &'a str {
    let start = tokens[left].span.end;
    let end = tokens[right].span.start;
    raw.get(start.min(end)..end).unwrap_or("")
}

fn raw_between_has(tokens: &[Token], raw: &str, index: usize, needle: char) -> bool {
    index > 0 && raw_gap(tokens, raw, index - 1, index).contains(needle)
}

/// A `/` or `|` between two title tokens that separates two titles: spaced on
/// a side, or between different scripts, or between two CJK runs. `Fate/stay`
/// and `AC/DC` stay one title.
fn title_separator(tokens: &[Token], raw: &str, left: usize, right: usize) -> Option<char> {
    let gap = raw_gap(tokens, raw, left, right);
    let separator = gap.chars().find(|c| matches!(c, '/' | '|' | '／' | '｜'))?;
    let separator = if matches!(separator, '|' | '｜') {
        '|'
    } else {
        '/'
    };
    if gap.contains(char::is_whitespace) || separator == '|' {
        return Some(separator);
    }
    let a = script_of(&tokens[left].normalized);
    let b = script_of(&tokens[right].normalized);
    (a != b || a == Script::Cjk).then_some(separator)
}

/// A native run followed by its romaji (or the reverse) with no separator.
fn script_split(tokens: &[Token], group: &[usize]) -> Vec<Vec<usize>> {
    let scripts: Vec<Script> = group
        .iter()
        .map(|index| script_of(&tokens[*index].normalized))
        .collect();
    let classes: Vec<(usize, Script)> = scripts
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, script)| matches!(script, Script::Latin | Script::Cjk))
        .collect();
    let Some(&(_, first)) = classes.first() else {
        return vec![group.to_vec()];
    };
    let Some(change) = classes.iter().position(|(_, script)| *script != first) else {
        return vec![group.to_vec()];
    };
    let second = classes[change].1;
    // Only a native run followed by its romaji; `Romaji ネイティブ` stays one title.
    if first != Script::Cjk {
        return vec![group.to_vec()];
    }
    // Exactly two runs, the second at least two words when it is Latin.
    if classes[change..]
        .iter()
        .any(|(_, script)| *script != second)
        || (second == Script::Latin && classes[change..].len() < 2)
        || (first == Script::Latin && classes[..change].len() < 2)
    {
        return vec![group.to_vec()];
    }
    let at = classes[change].0;
    vec![group[..at].to_vec(), group[at..].to_vec()]
}

/// Native runs followed by a Latin run with only a space between them, as two
/// stated title parts (`魔法少女奈葉 EXCEEDS Gun Blaze Vengeance`): the run as
/// written, for a catalog that names the whole. Returns the joined indices and
/// the index of the longer part.
pub(crate) fn script_split_wholes(
    tokens: &[Token],
    parts: &[Vec<usize>],
) -> Vec<(Vec<usize>, usize)> {
    let raw = super::with_input(str::to_string);
    parts
        .windows(2)
        .enumerate()
        .filter_map(|(n, pair)| {
            let (left, right) = (&pair[0], &pair[1]);
            let (&last, &first) = (left.last()?, right.first()?);
            (first == last + 1
                && script_of(&tokens[last].normalized) == Script::Cjk
                && script_of(&tokens[first].normalized) == Script::Latin
                && raw_gap(tokens, &raw, last, first)
                    .chars()
                    .all(char::is_whitespace))
            .then(|| {
                let joined = left.iter().chain(right.iter()).copied().collect();
                let longer = if right.len() >= left.len() { n + 1 } else { n };
                (joined, longer)
            })
        })
        .collect()
}

fn is_season_tail_token(text: &str) -> bool {
    let upper = text.to_uppercase();
    let cjk_marker = (upper.ends_with('季') || upper.ends_with('期'))
        && upper.chars().count() >= 2
        && upper
            .chars()
            .all(|c| c.is_ascii_digit() || "第一二三四五六七八九十季期".contains(c));
    let s_marker = upper.len() >= 2
        && upper.len() <= 3
        && upper.starts_with('S')
        && upper[1..].chars().all(|c| c.is_ascii_digit());
    cjk_marker || s_marker || matches!(upper.as_str(), "SEASON" | "СЕЗОН")
}

/// The title tokens the name-only keys are built from: every complete title
/// the name states, without numbering, season markers or tags. Falls back to
/// the title tokens when the region is empty.
pub(crate) fn title_region(tokens: &[Token], title_indices: &[usize]) -> Vec<usize> {
    let mut region: Vec<usize> = title_parts(tokens, title_indices)
        .into_iter()
        .flatten()
        .collect();
    region.sort_unstable();
    region.dedup();
    if region.is_empty() {
        title_indices.to_vec()
    } else {
        region
    }
}

/// A bracket group whose words are all language names, `+`, or release-type
/// words: a tag, not title text.
/// A closing bracket that names the cut of the release, not the title:
/// `（放送版）`, `(中配版)`, `(On-air version)`, `(Partial-CENSORED)`. A film
/// marker (`劇場版`) names a different work and stays.
fn version_note_group(tokens: &[Token], group: Option<usize>) -> bool {
    let Some(group) = group else { return false };
    let words: Vec<&str> = tokens
        .iter()
        .filter(|token| {
            token.group_id == Some(group) && token.normalized.chars().any(char::is_alphanumeric)
        })
        .map(|token| token.normalized.as_str())
        .collect();
    let Some(last) = words.last() else {
        return false;
    };
    let cut =
        last.ends_with('版') && last.chars().count() >= 2 && !matches!(*last, "劇場版" | "剧场版");
    let censor = words
        .iter()
        .all(|word| matches!(*word, "CENSORED" | "UNCENSORED" | "PARTIAL" | "UNCUT"))
        && words.iter().any(|word| word.ends_with("CENSORED"));
    cut || *last == "VERSION" || censor
}

/// Drops a version note closing one title's tokens.
fn strip_version_note(tokens: &[Token], mut group: Vec<usize>) -> Vec<usize> {
    while group.len() > 1 {
        let last = tokens[group[group.len() - 1]].group_id;
        if last.is_none() || last == tokens[group[0]].group_id || !version_note_group(tokens, last)
        {
            break;
        }
        group.retain(|index| tokens[*index].group_id != last);
    }
    group
}

fn tag_group(tokens: &[Token], group: Option<usize>) -> bool {
    let Some(group) = group else { return false };
    let words: Vec<&str> = tokens
        .iter()
        .filter(|token| {
            token.group_id == Some(group) && token.normalized.chars().any(char::is_alphanumeric)
        })
        .map(|token| token.normalized.as_str())
        .collect();
    // `(UK)`, `(US)`: a country qualifier closing a title is part of it.
    let country = words.len() == 1 && matches!(words[0], "UK" | "US" | "AU" | "NZ");
    !words.is_empty()
        && !country
        && words.iter().all(|word| {
            crate::lattice_attrs::words::language_word(word).is_some()
                || matches!(
                    *word,
                    "FRANCAIS"
                        | "FRANÇAIS"
                        | "ESPANOL"
                        | "ESPAÑOL"
                        | "DEUTSCH"
                        | "ITALIANO"
                        | "PORTUGUES"
                        | "PORTUGUÊS"
                        | "CASTELLANO"
                )
                || matches!(*word, "TV" | "OVA" | "ONA" | "OAD")
        })
}

/// A token that ends the title region: a season marker (`S00`, `S1+OVA`), a
/// bare number after a spaced dash (`Title - 01`), the first number of a
/// worded range (`01 a 12`), or a subtitle or audio track word.
fn region_end(tokens: &[Token], index: usize) -> bool {
    let token = &tokens[index];
    let word = token.normalized.as_str();
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let season_marker = word
        .strip_prefix('S')
        .map(|rest| rest.split_once('+').map_or(rest, |(number, _)| number))
        .is_some_and(|number| (1..=2).contains(&number.len()) && digits(number));
    // `Title - 3-nen Z-gumi`: a number hyphen-joined to the word after it is
    // one compound word of the title, not a dashed episode number.
    let compound = tokens.get(index + 1).is_some_and(|next| {
        next.separator_before == crate::lex::SeparatorKind::Hyphen
            && !next.separator_before_has_space
            && next
                .normalized
                .chars()
                .next()
                .is_some_and(char::is_alphabetic)
    });
    let dashed_number = digits(word)
        && token.separator_before == crate::lex::SeparatorKind::Hyphen
        && token.separator_before_has_space
        && !compound;
    let worded_range = digits(word)
        && tokens.get(index + 1).is_some_and(|next| {
            matches!(next.normalized.as_str(), "A" | "TO" | "AL" | "AU" | "BIS")
        })
        && tokens
            .get(index + 2)
            .is_some_and(|last| digits(&last.normalized));
    // `Volume 2`, `215 Remaster`, `439. rész`: a volume number, or a number
    // that an edition or episode word follows.
    let next_word = tokens.get(index + 1).map(|next| next.normalized.as_str());
    let volume = matches!(word, "VOL" | "VOLUME") && next_word.is_some_and(digits);
    let numbered_word = digits(word)
        && next_word
            .is_some_and(|next| matches!(next, "REMASTER" | "REMASTERED" | "RESZ" | "BOLUM"));
    // `Subtitle`, `Audio`: a noun that is a track word only beside a language
    // (`Subtitle English`); in running text it is a title word.
    let noun = matches!(
        word,
        "SUBTITLE" | "SUBTITLES" | "AUDIO" | "DUAL" | "FORCED" | "CC"
    );
    let language_beside = [index.checked_sub(1), Some(index + 1)]
        .into_iter()
        .flatten()
        .filter_map(|at| tokens.get(at))
        .any(|t| crate::lattice_attrs::words::language_word(&t.normalized).is_some());
    // At the end of the name (`Twins Subtitle Indonesia`) it is a track word.
    let name_end = index + 2 >= tokens.len();
    let track_word = (crate::lattice_attrs::words::marker(word).is_some()
        && (!noun || language_beside || name_end))
        || matches!(
            word,
            "LEGENDADO" | "DUBLADO" | "VOSTFR" | "SUBFRENCH" | "VOSTA"
        );
    season_marker || dashed_number || worded_range || track_word || volume || numbered_word
}

/// A season word (`Season`, `Sezon`, `Saison`, `Temporada`, `Staffel`).
pub(crate) fn season_word(text: &str) -> bool {
    matches!(
        text.to_uppercase().as_str(),
        "SEASON"
            | "SEASONS"
            | "СЕЗОН"
            | "СЕЗОНЫ"
            | "SEZON"
            | "SEZONY"
            | "SAISON"
            | "SAISONS"
            | "TEMPORADA"
            | "TEMPORADAS"
            | "STAFFEL"
            | "STAFFELN"
            | "SEIZOEN"
            | "SEIZOENEN"
    )
}

fn is_ordinal_or_number(text: &str) -> bool {
    let upper = text.to_uppercase();
    let digits = upper.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit())
        && matches!(&upper[digits.len()..], "" | "ST" | "ND" | "RD" | "TH")
}

/// Drops a trailing season marker (`第三季`, `S2`, `2nd Season`, `Season 2`)
/// from a CJK fansub title.
fn strip_season_tail(tokens: &[Token], group: Vec<usize>, branch: Branch) -> Vec<usize> {
    if branch != Branch::CjkFansub {
        return group;
    }
    strip_season_marker(tokens, group)
}

/// Drops a trailing season marker from one title's tokens.
fn strip_season_marker(tokens: &[Token], mut group: Vec<usize>) -> Vec<usize> {
    // The season a later marker writes (`S2E05`, `S02`): a tail that names a
    // different season (`3rd Season S2E05`) is title text, not a season.
    let written = group.last().and_then(|last| {
        tokens[last + 1..].iter().find_map(|token| {
            let rest = token.normalized.strip_prefix('S')?;
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            let after = &rest[digits.len()..];
            ((1..=2).contains(&digits.len())
                && (after.is_empty()
                    || after
                        .strip_prefix('E')
                        .is_some_and(|e| !e.is_empty() && e.bytes().all(|b| b.is_ascii_digit()))))
            .then(|| digits.parse::<u32>().ok())
            .flatten()
        })
    });
    let number_of = |text: &str| -> Option<u32> {
        let upper = text.to_uppercase();
        let digits = upper.trim_start_matches('S');
        let digits = digits.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        digits.parse().ok()
    };
    let disagrees = |text: &str| written.is_some_and(|w| number_of(text).is_some_and(|n| n != w));
    loop {
        let n = group.len();
        if n < 2 {
            return group;
        }
        let last = tokens[group[n - 1]].normalized.as_str();
        let before = tokens[group[n - 2]].normalized.as_str();
        if disagrees(last) || (last.eq_ignore_ascii_case("SEASON") && disagrees(before)) {
            return group;
        }
        if is_season_tail_token(last) && !last.eq_ignore_ascii_case("SEASON") {
            group.pop();
        } else if last.eq_ignore_ascii_case("SEASON") && is_ordinal_or_number(before) && n >= 3 {
            group.truncate(n - 2);
        } else if last.eq_ignore_ascii_case("SEASON") {
            group.pop();
        } else if is_ordinal_or_number(last) && season_word(before) && n >= 3 {
            group.truncate(n - 2);
        } else {
            return group;
        }
    }
}

fn is_cjk_tag_token(text: &str) -> bool {
    text.contains("新番")
        || ["粵語", "粤语", "國語", "国语", "台配", "搬運", "搬运"]
            .iter()
            .any(|tag| text.ends_with(tag))
}

fn lenticular_group(tokens: &[Token], raw: &str, group: &[usize]) -> bool {
    let (Some(first), Some(last)) = (group.first(), group.last()) else {
        return false;
    };
    let before = raw.get(..tokens[*first].span.start).unwrap_or("");
    let after = raw.get(tokens[*last].span.end..).unwrap_or("");
    before.trim_end().ends_with('【') && after.trim_start().starts_with('】')
}

/// `【Group】` lexed as one token: the name kept its lenticular brackets.
fn lenticular_token(token: &Token) -> bool {
    token.bracket_depth == 0 && token.raw.starts_with('【') && token.raw.ends_with('】')
}

fn is_cjk_punctuation(c: char) -> bool {
    matches!(c, '\u{3000}'..='\u{3004}' | '\u{3008}'..='\u{3030}' | '\u{3036}'..='\u{303F}' | '\u{FF01}'..='\u{FF0F}' | '\u{FF1A}'..='\u{FF20}'
        | '\u{FF3B}'..='\u{FF40}' | '\u{FF5B}'..='\u{FF65}' | '・' | '·' | '―' | '—')
}

/// The normalized title of these tokens; CJK punctuation inside a token
/// (`拜托请穿上，鹰峰同学`) separates words.
pub(crate) fn normalized_title(tokens: &[Token], indices: &[usize]) -> String {
    let mut words = Vec::new();
    for index in indices {
        let token = &tokens[*index];
        if token.raw.chars().any(is_cjk_punctuation) {
            for piece in token.raw.split(is_cjk_punctuation) {
                let word = crate::lex::normalize_token(piece);
                if !word.is_empty() {
                    words.push(word);
                }
            }
        } else if !token.normalized.is_empty() {
            words.push(token.normalized.clone());
        }
    }
    words.join(" ")
}

/// `][`, `】[`: one bracket closes and the next opens.
fn closes_then_opens(gap: &str) -> bool {
    let close = gap.find([']', '】', ')', '）']);
    let open = gap.rfind(['[', '【', '(', '（']);
    matches!((close, open), (Some(c), Some(o)) if c < o)
}
