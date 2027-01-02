use chrono::NaiveDate;
use scryer_domain::{Collection, Episode, MediaFacet, Title};
use std::collections::HashMap;

pub use scryer_release_parser::{
    AudioCodec, ContextAlias, ContextEpisode, ContextFacetHint, ContextTitle,
    ContextTitleMatchKind, ExternalIdSource, ParseDisposition, ParsedEpisodeMetadata,
    ParsedEpisodeReleaseType, ParsedReleaseMetadata, ParsedSpecialKind, ParsedStereoscopy,
    ReleaseParseAnalysis, ReleaseParseContext, ReleaseSource, StereoEncoding, StereoLayout,
    StereoPresentation, StereoSampling, StreamingService, TargetedReleaseParseAnalysis, VideoCodec,
    analyze_release_against_targets, analyze_release_for_target, best_parse_for_target,
};

pub fn parse_release_metadata(raw: &str) -> ParsedReleaseMetadata {
    project_analysis(raw, &neutral_release_analysis(raw))
}

pub(crate) fn neutral_release_analysis(raw: &str) -> ReleaseParseAnalysis {
    analyze_release_for_target(raw, &neutral_release_parse_context(raw))
}

/// The context of the neutral (first) parse: the synthesized context, with
/// its guessed title cut at the first season, episode, air-date or episode
/// counter mark. A guess that carries a banner, a date or numbering otherwise
/// pulls the parser's title to it. A leading banner is dropped only together
/// with such a cut; a guess with no mark is left as it is.
fn neutral_release_parse_context(raw: &str) -> ReleaseParseContext {
    let mut context = synthesize_release_parse_context(raw);
    let tokens: Vec<&str> = context.title.name.split_whitespace().collect();
    let start = tokens
        .iter()
        .take_while(|token| is_banner_token(token))
        .count();
    let cut = (start..tokens.len()).find(|at| {
        season_mark_at(&tokens, *at) || air_date_at(&tokens, *at) || counter_mark_at(&tokens, *at)
    });
    if let Some(cut) = cut {
        context.title = ContextTitle {
            name: tokens[start..cut].join(" "),
        };
    }
    context
}

pub(crate) fn parsed_release_source_type(parsed: &ParsedReleaseMetadata) -> Option<String> {
    if parsed.is_remux {
        return Some("Remux".to_string());
    }

    parsed.source.as_ref().map(ToString::to_string)
}

pub fn parse_release_metadata_for_target(
    raw: &str,
    context: &ReleaseParseContext,
) -> ParsedReleaseMetadata {
    project_analysis(raw, &analyze_release_for_target(raw, context))
}

pub fn build_release_parse_context(
    title: &Title,
    episode: Option<&Episode>,
    _collection: Option<&Collection>,
    facet_hint: Option<&str>,
) -> ReleaseParseContext {
    build_release_parse_context_from_episodes(title, episode, facet_hint, &HashMap::new())
}

/// [`build_release_parse_context`] with the season each season-scoped name
/// of the title stands for, keyed by lookup key.
pub(crate) fn build_release_parse_context_with_alias_seasons(
    title: &Title,
    episode: Option<&Episode>,
    facet_hint: Option<&str>,
    alias_seasons: &HashMap<String, u32>,
) -> ReleaseParseContext {
    build_release_parse_context_from_episodes(title, episode, facet_hint, alias_seasons)
}

pub fn build_release_parse_context_for_title(
    title: &Title,
    episodes: &[Episode],
    facet_hint: Option<&str>,
) -> ReleaseParseContext {
    build_release_parse_context_from_episodes(title, episodes.iter(), facet_hint, &HashMap::new())
}

pub(crate) fn build_release_parse_context_from_episodes<'a>(
    title: &Title,
    episodes: impl IntoIterator<Item = &'a Episode>,
    facet_hint: Option<&str>,
    alias_seasons: &HashMap<String, u32>,
) -> ReleaseParseContext {
    let title = title.with_custom_search_aliases();
    let aliases = title
        .aliases
        .iter()
        .map(|alias| ContextAlias {
            name: alias.clone(),
            season: alias_seasons
                .get(&crate::title_matching::canonical_lookup_key(alias))
                .copied(),
        })
        .chain(title.tagged_aliases.iter().map(|alias| ContextAlias {
            name: alias.name.clone(),
            season: None,
        }))
        .collect::<Vec<_>>();

    let imdb_ids = title
        .external_ids
        .iter()
        .filter(|external_id| external_id.source.eq_ignore_ascii_case("imdb"))
        .map(|external_id| external_id.value.clone())
        .collect::<Vec<_>>();

    let episodes = episodes
        .into_iter()
        .map(domain_episode_to_parse_context)
        .collect::<Vec<_>>();

    ReleaseParseContext {
        facet_hint: parse_context_facet_hint(facet_hint, &title.facet),
        title: ContextTitle {
            name: title.name.clone(),
        },
        aliases,
        known_years: title.year.into_iter().collect(),
        imdb_ids,
        episodes,
    }
}

/// Marks each alias that one of the series' season names spells with that
/// season, and adds the season names the title does not already carry. A
/// name that is also the title's own name stays season-free.
pub fn apply_season_names(
    context: &mut ReleaseParseContext,
    season_names: &[crate::reference_bundle::SeasonName],
) {
    let title_key = crate::title_matching::canonical_lookup_key(&context.title.name);
    let mut alias_keys = context
        .aliases
        .iter()
        .map(|alias| crate::title_matching::canonical_lookup_key(&alias.name))
        .collect::<Vec<_>>();
    for season_name in season_names {
        let Ok(season) = u32::try_from(season_name.season) else {
            continue;
        };
        let key = crate::title_matching::canonical_lookup_key(&season_name.name);
        if key.is_empty() || key == title_key {
            continue;
        }
        let mut found = false;
        for (alias, alias_key) in context.aliases.iter_mut().zip(&alias_keys) {
            if *alias_key == key {
                found = true;
                alias.season.get_or_insert(season);
            }
        }
        if !found {
            context.aliases.push(ContextAlias {
                name: season_name.name.clone(),
                season: Some(season),
            });
            alias_keys.push(key);
        }
    }
}

fn domain_episode_to_parse_context(episode: &Episode) -> ContextEpisode {
    ContextEpisode {
        season: episode
            .season_number
            .as_deref()
            .and_then(|value| value.parse::<u32>().ok()),
        episode: episode
            .episode_number
            .as_deref()
            .and_then(|value| value.parse::<u32>().ok()),
        absolute_number: episode
            .absolute_number
            .as_deref()
            .and_then(|value| value.parse::<u32>().ok()),
        air_date: episode
            .air_date
            .as_deref()
            .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()),
        title: episode.title.clone(),
        title_aliases: episode.title.clone().into_iter().collect(),
    }
}

pub fn build_candidate_bank_contexts<'a>(
    titles: impl IntoIterator<Item = &'a Title>,
    episode: Option<&Episode>,
    collection: Option<&Collection>,
    facet_hint: Option<&str>,
    limit: usize,
) -> Vec<ReleaseParseContext> {
    titles
        .into_iter()
        .take(limit)
        .map(|title| build_release_parse_context(title, episode, collection, facet_hint))
        .collect()
}

fn parse_context_facet_hint(facet_hint: Option<&str>, facet: &MediaFacet) -> ContextFacetHint {
    match facet_hint.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if value.eq_ignore_ascii_case("movie") => ContextFacetHint::Movie,
        Some(value) if value.eq_ignore_ascii_case("anime") => ContextFacetHint::Anime,
        Some(value) if value.eq_ignore_ascii_case("series") || value.eq_ignore_ascii_case("tv") => {
            ContextFacetHint::Series
        }
        _ => match facet {
            MediaFacet::Movie => ContextFacetHint::Movie,
            MediaFacet::Series => ContextFacetHint::Series,
            MediaFacet::Anime => ContextFacetHint::Anime,
        },
    }
}

pub(crate) fn project_analysis(
    raw: &str,
    analysis: &ReleaseParseAnalysis,
) -> ParsedReleaseMetadata {
    let mut projected = analysis
        .best_candidate()
        .map(|candidate| candidate.projected.clone())
        .unwrap_or_else(|| ParsedReleaseMetadata::empty(raw, analysis.parser_version));

    projected.ambiguity_margin = analysis.ambiguity_margin;
    projected.is_ambiguous = analysis.is_ambiguous;
    projected.disposition = analysis.disposition;
    projected.scoring_model_version = analysis.scoring_model_version;

    merge_analysis_hints(&mut projected, analysis);
    projected
}

fn merge_analysis_hints(parsed: &mut ParsedReleaseMetadata, analysis: &ReleaseParseAnalysis) {
    for hint in &analysis.parse_hints {
        push_unique_hint(&mut parsed.parse_hints, hint.clone());
    }

    push_unique_hint(
        &mut parsed.parse_hints,
        format!(
            "parse_status:{}",
            match parsed.disposition {
                ParseDisposition::Parsed => "parsed",
                ParseDisposition::Ambiguous => "ambiguous",
                ParseDisposition::Unparseable => "unparseable",
            }
        ),
    );
    push_unique_hint(
        &mut parsed.parse_hints,
        format!("parse_ambiguity_margin:{}", analysis.ambiguity_margin),
    );
    push_unique_hint(
        &mut parsed.parse_hints,
        format!("scoring_model_version:{}", analysis.scoring_model_version),
    );
    if parsed.is_ambiguous {
        push_unique_hint(&mut parsed.parse_hints, "v2:ambiguous".to_string());
    }
    if matches!(parsed.disposition, ParseDisposition::Unparseable) {
        push_unique_hint(&mut parsed.parse_hints, "v2:unparseable".to_string());
    }
}

fn push_unique_hint(hints: &mut Vec<String>, value: String) {
    if !hints.iter().any(|existing| existing == &value) {
        hints.push(value);
    }
}

/// Strip leading `[group]` tags (and separator noise after them) from a raw
/// release name, returning the remainder and each stripped group's content so
/// a bracket-styled *title* can still be recovered from it.
fn strip_leading_bracket_groups(raw_title: &str) -> (&str, Vec<&str>) {
    let mut groups = Vec::new();
    let mut rest = raw_title.trim_start();
    loop {
        if let Some(stripped) = rest.strip_prefix('[')
            && let Some(end) = stripped.find(']')
        {
            groups.push(stripped[..end].trim());
            rest = stripped[end + 1..]
                .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '-' | '_' | '.'));
            continue;
        }
        return (rest, groups);
    }
}

/// A leading banner in a guessed title (`1月新番`, `2019日影`).
fn is_banner_token(token: &str) -> bool {
    let token = token.trim_matches(|ch: char| !ch.is_alphanumeric());
    [
        "新番", "月番", "日影", "日剧", "日劇", "合集", "搬运", "搬運",
    ]
    .iter()
    .any(|word| token.ends_with(word))
}

/// A season or episode mark that cuts the guessed title: `s2`, `s01e05`, `s01v2`, `e05`, `ep05`, a season
/// word before a number, `2nd season`, `第二季`/`第3期`/`第5話`/`第5集`, `35sd`.
/// No bare OVA/OAD/ONA, no `ova2`/`sp1`/`act2`, no `v2`, no `episode 5` and
/// no `part`.
fn season_mark_at(tokens: &[&str], at: usize) -> bool {
    let clean = |token: &str| {
        token
            .to_lowercase()
            .trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '°')
            .to_string()
    };
    let lower = clean(tokens[at]);
    if lower.is_empty() {
        return false;
    }
    let next = tokens
        .get(at + 1)
        .map(|token| clean(token))
        .unwrap_or_default();
    const SEASON_WORDS: &[&str] = &["season", "temporada", "saison", "staffel", "stagione"];
    let small_number =
        |value: &str| (1..=3).contains(&value.len()) && value.chars().all(|ch| ch.is_ascii_digit());
    if SEASON_WORDS.contains(&lower.as_str()) {
        return small_number(&next);
    }
    let digits = lower.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 {
        let rest = &lower[digits..];
        if matches!(rest, "st" | "nd" | "rd" | "th" | "°") {
            return SEASON_WORDS.contains(&next.as_str());
        }
        if rest == "sd" {
            return true;
        }
    }
    if let Some(rest) = lower.strip_prefix('s') {
        let season = rest.chars().take_while(char::is_ascii_digit).count();
        if season > 0 && season <= 3 {
            let tail = &rest[season..];
            if tail.is_empty() || digits_then_v(tail) {
                return true;
            }
            if let Some(episode) = tail.strip_prefix('e') {
                return !episode.is_empty() && episode.chars().all(|ch| ch.is_ascii_digit());
            }
        }
    }
    for prefix in ["ep", "e"] {
        if let Some(rest) = lower.strip_prefix(prefix)
            && (2..=4).contains(&rest.len())
            && rest.chars().all(|ch| ch.is_ascii_digit())
        {
            return true;
        }
    }
    lower.starts_with('第')
        && ["季", "期", "話", "话", "集"]
            .iter()
            .any(|end| lower.ends_with(end))
}

/// A daily show's air date, written as an ordinal day, a month name and a
/// four-digit year ("10th Sep 2024"), an `episode 2` / `episodio 2` mark, or an
/// `03HD` episode tag.
fn air_date_at(tokens: &[&str], at: usize) -> bool {
    let clean = |token: &str| {
        token
            .to_lowercase()
            .trim_matches(|ch: char| !ch.is_alphanumeric())
            .to_string()
    };
    let day = clean(tokens[at]);
    let next = tokens
        .get(at + 1)
        .map(|token| clean(token))
        .unwrap_or_default();
    let small =
        |value: &str| (1..=3).contains(&value.len()) && value.chars().all(|ch| ch.is_ascii_digit());
    if matches!(day.as_str(), "episode" | "episodio") && small(&next) {
        return true;
    }
    if let Some(number) = day.strip_suffix("hd")
        && small(number)
    {
        return true;
    }
    let digits = day.chars().take_while(char::is_ascii_digit).count();
    if !(1..=2).contains(&digits) || !matches!(&day[digits..], "st" | "nd" | "rd" | "th") {
        return false;
    }
    if !day[..digits]
        .parse::<u32>()
        .is_ok_and(|value| (1..=31).contains(&value))
    {
        return false;
    }
    const MONTHS: &[&str] = &[
        "jan",
        "january",
        "feb",
        "february",
        "mar",
        "march",
        "apr",
        "april",
        "may",
        "jun",
        "june",
        "jul",
        "july",
        "aug",
        "august",
        "sep",
        "sept",
        "september",
        "oct",
        "october",
        "nov",
        "november",
        "dec",
        "december",
    ];
    let month = tokens
        .get(at + 1)
        .map(|token| clean(token))
        .unwrap_or_default();
    let year = tokens
        .get(at + 2)
        .map(|token| clean(token))
        .unwrap_or_default();
    // The guessed title usually has the year already taken out, so the month
    // may be its last token; otherwise a four-digit year must follow it.
    let year_ok = tokens.len() == at + 2
        || (year.len() == 4
            && year
                .parse::<u32>()
                .is_ok_and(|value| (1950..=2100).contains(&value)));
    MONTHS.contains(&month.as_str()) && year_ok
}

/// A Japanese episode counter, a 1-3 digit number (ASCII or full-width)
/// followed by 歩め/話/话/回/集/夜 (`１０歩め`), or an OVA/OAD/ONA/SP number
/// (`OVA2`, `OAD 1`).
fn counter_mark_at(tokens: &[&str], at: usize) -> bool {
    let token = tokens[at];
    let digits: String = token
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || ('０'..='９').contains(ch))
        .collect();
    let count = digits.chars().count();
    if (1..=3).contains(&count) {
        let rest = &token[digits.len()..];
        if ["歩め", "話", "话", "回", "集", "夜"].contains(&rest) {
            return true;
        }
    }
    {
        let lower = token.to_lowercase();
        let lower = lower.trim_matches(|ch: char| !ch.is_alphanumeric());
        for prefix in ["ova", "oad", "ona", "sp"] {
            if let Some(rest) = lower.strip_prefix(prefix) {
                let number = if rest.is_empty() {
                    tokens
                        .get(at + 1)
                        .map(|next| {
                            next.trim_matches(|ch: char| !ch.is_alphanumeric())
                                .to_string()
                        })
                        .unwrap_or_default()
                } else {
                    rest.to_string()
                };
                if (1..=2).contains(&number.len()) && number.chars().all(|ch| ch.is_ascii_digit()) {
                    return true;
                }
            }
        }
    }
    false
}

fn digits_then_v(rest: &str) -> bool {
    rest.strip_prefix('v')
        .is_some_and(|tail| !tail.is_empty() && tail.chars().all(|ch| ch.is_ascii_digit()))
}

fn synthesize_release_parse_context(raw: &str) -> ReleaseParseContext {
    let tokenize = |value: &str| {
        value
            .split(|ch: char| {
                matches!(
                    ch,
                    '.' | '_' | ' ' | '-' | '/' | '[' | ']' | '(' | ')' | '{' | '}'
                )
            })
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let tokens = tokenize(raw);

    // Leading `[group]` tags (including multi-token ones like `[Erai-raws]` or
    // `[Anime Time]`, and stacked tags) are release provenance, not title text.
    // Strip them bracket-aware before guessing the title span; a token-count
    // skip cannot know how many tokens the bracket group spans.
    let (stripped, leading_groups) = strip_leading_bracket_groups(raw);
    let stripped_tokens = tokenize(stripped);
    let (scan_tokens, title_start) = if stripped_tokens.is_empty() {
        // Nothing but bracket groups — fall back to the raw token stream.
        let title_start = usize::from(raw.trim_start().starts_with('[') && tokens.len() > 1);
        (&tokens, title_start)
    } else {
        (&stripped_tokens, 0)
    };
    let scan_separators = if stripped_tokens.is_empty() {
        token_leading_separators(raw)
    } else {
        token_leading_separators(stripped)
    };
    let title_boundary = scan_tokens
        .iter()
        .enumerate()
        .skip(title_start)
        .find(|(index, token)| {
            looks_like_release_metadata_token(token, scan_tokens)
                && !is_title_embedded_number(*index, scan_tokens, &scan_separators)
        })
        .map(|(index, _)| index)
        .unwrap_or(scan_tokens.len());
    let title_tokens = scan_tokens
        .iter()
        .skip(title_start)
        .take(title_boundary.saturating_sub(title_start))
        .take(12)
        .cloned()
        .collect::<Vec<_>>();
    // A name whose only title text lives in a leading bracket group is a
    // bracket-styled title (`[Nagi no Ko].S02E01...`), not a group tag — a
    // group tag is always followed by title text. Prefer the last such group
    // that carries non-metadata tokens (tags stack before the title).
    let bracket_styled_title = if title_tokens.is_empty() {
        leading_groups.iter().rev().find_map(|group| {
            let group_tokens = tokenize(group);
            (!group_tokens.is_empty()
                && group_tokens
                    .iter()
                    .any(|token| !looks_like_release_metadata_token(token, &group_tokens)))
            .then(|| group_tokens.join(" "))
        })
    } else {
        None
    };
    let title = if let Some(bracket_styled_title) = bracket_styled_title {
        bracket_styled_title
    } else if title_tokens.is_empty() {
        scan_tokens
            .get(title_start)
            .or_else(|| scan_tokens.first())
            .or_else(|| tokens.first())
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    } else {
        title_tokens.join(" ")
    };

    ReleaseParseContext {
        facet_hint: guess_context_facet(raw, &tokens),
        title: ContextTitle { name: title },
        aliases: Vec::new(),
        known_years: tokens
            .iter()
            .filter_map(|token| parse_context_year(token))
            .collect(),
        imdb_ids: tokens
            .iter()
            .filter_map(|token| normalize_context_imdb_id(token))
            .collect(),
        episodes: Vec::new(),
    }
}

/// The separator run in front of each token, split exactly as
/// `synthesize_release_parse_context` tokenizes.
fn token_leading_separators(value: &str) -> Vec<String> {
    let mut separators = Vec::new();
    let mut previous_end = 0;
    let mut piece_start = 0;
    for (offset, ch) in value
        .char_indices()
        .chain(std::iter::once((value.len(), ' ')))
    {
        if !matches!(
            ch,
            '.' | '_' | ' ' | '-' | '/' | '[' | ']' | '(' | ')' | '{' | '}'
        ) {
            continue;
        }
        let piece = &value[piece_start..offset];
        let trimmed = piece.trim();
        if !trimmed.is_empty() {
            let token_start = piece_start + (piece.len() - piece.trim_start().len());
            separators.push(value[previous_end..token_start].to_string());
            previous_end = token_start + trimmed.len();
        }
        piece_start = offset + ch.len_utf8();
    }
    separators
}

/// A spaced dash (`Show - 12`) introduces an episode number in anime names.
fn is_spaced_dash(separator: &str) -> bool {
    separator.contains('-') && separator.chars().any(char::is_whitespace)
}

/// A bare number that belongs to the show's name (`The.140.Lanterns...S02E01`,
/// `Quiet Meridian 140 III - 01`) rather than numbering this release. It counts as
/// title text only when the release numbers itself later with an unmistakable
/// marker: `SxxEyy`, `Sxx`, a spelled season, or a dash-led episode number with
/// title words in between. A number introduced by a spaced dash is the episode.
fn is_title_embedded_number(index: usize, tokens: &[String], separators: &[String]) -> bool {
    let Some(token) = tokens.get(index) else {
        return false;
    };
    if !(2..=4).contains(&token.len())
        || !token.chars().all(|ch| ch.is_ascii_digit())
        || parse_context_year(token).is_some()
        || looks_like_release_provenance_normalized(token)
        || separators.get(index).is_some_and(|sep| is_spaced_dash(sep))
    {
        return false;
    }
    let mut saw_word = false;
    for (later_index, later) in tokens.iter().enumerate().skip(index + 1) {
        let normalized = later
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_uppercase();
        if looks_like_resolution_dimensions(&normalized) {
            return false;
        }
        if looks_like_standard_episode_token(&normalized)
            || looks_like_bare_season_token(&normalized)
            || spelled_season_marker(&normalized, tokens)
        {
            // `Show 25 (S02E01)`: a bracketed marker is alternate numbering for
            // the bare number, which is then this release's absolute episode.
            return !separators
                .get(later_index)
                .is_some_and(|sep| sep.contains(['(', '[', '{']));
        }
        if looks_like_absolute_episode_token(&normalized)
            && later.chars().all(|ch| ch.is_ascii_digit())
        {
            return saw_word
                && separators
                    .get(later_index)
                    .is_some_and(|sep| is_spaced_dash(sep));
        }
        if looks_like_release_metadata_token(later, tokens) {
            return false;
        }
        if later.chars().any(char::is_alphabetic) {
            saw_word = true;
        }
    }
    false
}

/// `1920x1080` reads as `NxM` episode numbering but is a frame size.
fn looks_like_resolution_dimensions(normalized: &str) -> bool {
    normalized.split_once('X').is_some_and(|(width, height)| {
        (3..=4).contains(&width.len())
            && (3..=4).contains(&height.len())
            && width.chars().all(|ch| ch.is_ascii_digit())
            && height.chars().all(|ch| ch.is_ascii_digit())
    })
}

fn guess_context_facet(raw: &str, tokens: &[String]) -> ContextFacetHint {
    if tokens
        .iter()
        .any(|token| looks_like_standard_episode_token(token))
        || tokens.iter().any(|token| looks_like_daily_token(token))
        || looks_like_daily_token_sequence(tokens)
        || looks_like_season_pack_release(tokens)
        || tokens.iter().any(|token| {
            looks_like_season_pack_marker(&normalize_alphanumeric_upper(token), tokens)
        })
    {
        return ContextFacetHint::Series;
    }
    if raw.contains('[')
        && tokens
            .iter()
            .any(|token| looks_like_absolute_episode_token(token))
        && !tokens
            .iter()
            .any(|token| parse_context_year(token).is_some())
    {
        return ContextFacetHint::Anime;
    }
    if tokens
        .iter()
        .any(|token| parse_context_year(token).is_some())
    {
        return ContextFacetHint::Movie;
    }
    ContextFacetHint::Unknown
}

fn parse_context_year(token: &str) -> Option<i32> {
    let normalized = token
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .collect::<String>();
    (normalized.len() == 4)
        .then(|| normalized.parse::<i32>().ok())
        .flatten()
        .filter(|year| (1900..=2099).contains(year))
}

fn normalize_context_imdb_id(token: &str) -> Option<String> {
    let normalized = token
        .trim()
        .trim_matches(|ch| matches!(ch, '{' | '}' | '[' | ']'));
    let imdb = normalized.trim_prefix("tt");
    (!imdb.is_empty() && imdb.chars().all(|ch| ch.is_ascii_digit())).then(|| format!("tt{imdb}"))
}

fn looks_like_release_metadata_token(token: &str, tokens: &[String]) -> bool {
    let normalized = token
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_uppercase();

    parse_context_year(&normalized).is_some()
        || looks_like_standard_episode_token(&normalized)
        || looks_like_daily_token(&normalized)
        || looks_like_absolute_episode_token(&normalized)
        || looks_like_season_pack_marker(&normalized, tokens)
        || spelled_season_marker(&normalized, tokens)
        || looks_like_release_provenance_normalized(&normalized)
}

fn looks_like_release_provenance_normalized(normalized: &str) -> bool {
    matches!(
        normalized,
        "WEB"
            | "WEBDL"
            | "WEBRIP"
            | "BLURAY"
            | "BDRIP"
            | "BRRIP"
            | "HDTV"
            | "CAM"
            | "HQCAM"
            | "TS"
            | "TC"
            | "TELESYNC"
            | "TELECINE"
            | "DVDSCR"
            | "WORKPRINT"
            | "DVDRIP"
            | "NF"
            | "AMZN"
            | "DSNP"
            | "CR"
            | "HULU"
            | "MAX"
            | "HEVC"
            | "AVC"
            | "X265"
            | "X264"
            | "H265"
            | "H264"
            | "AAC"
            | "DDP"
            | "DTS"
            | "DTSX"
            | "DTSHD"
            | "DTSMA"
            | "TRUEHD"
            | "FLAC"
            | "DUAL"
            | "DUALAUDIO"
            | "AUDIO"
            | "DUB"
            | "DUBS"
            | "DUBBED"
            | "SUB"
            | "SUBS"
            | "MULTI"
            | "MULTIAUDIO"
            | "MULTISUB"
            | "MULTISUBS"
            | "EN"
            | "ENG"
            | "ENGLISH"
            | "JP"
            | "JPN"
            | "JAPANESE"
            | "HDR"
            | "HDR10"
            | "HDR10PLUS"
            | "HDR10P"
            | "HLG"
            | "DV"
            | "DOVI"
            | "ATMOS"
            | "PROPER"
            | "REPACK"
            | "REMUX"
            | "UNCENSORED"
    ) || normalized.contains("2160")
        || normalized.contains("1080")
        || normalized.contains("720")
        || normalized.contains("480")
}

fn looks_like_season_pack_release(tokens: &[String]) -> bool {
    let normalized = tokens
        .iter()
        .map(|token| {
            token
                .chars()
                .filter(|ch| ch.is_ascii_alphanumeric())
                .collect::<String>()
                .to_ascii_uppercase()
        })
        .collect::<Vec<_>>();
    (normalized
        .iter()
        .any(|token| looks_like_bare_season_token(token))
        && normalized
            .iter()
            .any(|token| matches!(token.as_str(), "COMPLETE" | "SEASON" | "PACK" | "BATCH")))
        || spelled_season_marker("SEASON", tokens)
}

/// A spelled-out season marker — `SEASON` followed within a short window by a
/// small integer — is a title boundary just as `Sxx` is:
/// `[Group] Quiet Meridian - Season 1 - The Arc Name ...` must not read its
/// neutral title as "Quiet Meridian Season 1 The Arc Name". The numeric
/// successor is mandatory, which is what keeps a title that merely contains the
/// word ("Season of the ...") intact. `PART` deliberately does not participate:
/// "Part 2" is identity-bearing in sequel and multi-part titles, and bounding
/// there would strip it from the neutral title. The window leaves room for one
/// intervening separator artifact.
fn spelled_season_marker(normalized: &str, tokens: &[String]) -> bool {
    const SUCCESSOR_WINDOW: usize = 2;
    if normalized != "SEASON" {
        return false;
    }
    tokens.iter().enumerate().any(|(index, candidate)| {
        normalize_alphanumeric_upper(candidate) == normalized
            && tokens
                .iter()
                .skip(index + 1)
                .take(SUCCESSOR_WINDOW)
                .any(|next| looks_like_small_season_number(&normalize_alphanumeric_upper(next)))
    })
}

fn looks_like_small_season_number(normalized: &str) -> bool {
    matches!(normalized.len(), 1 | 2) && normalized.chars().all(|ch| ch.is_ascii_digit())
}

fn looks_like_season_pack_marker(token: &str, tokens: &[String]) -> bool {
    if !looks_like_bare_season_token(token) {
        return false;
    }
    looks_like_season_pack_release(tokens)
        || tokens.iter().any(|candidate| {
            candidate
                .chars()
                .filter(|ch| ch.is_ascii_alphanumeric())
                .collect::<String>()
                .eq_ignore_ascii_case("COMPLETE")
        })
        || bare_season_followed_by_release_metadata(token, tokens)
}

/// A bare `Sxx` trailed within a short window by unmistakable release metadata
/// (`MULTI`, a resolution, a source, a codec, a year) is a season-pack marker
/// and therefore a title boundary — `Just.Beyond.S01.iTALiAN.MULTi.1080p...`
/// must not read its neutral title as "Just Beyond S01 iTALiAN" (issue #170).
/// An isolated `Sxx` with no such trailer keeps the stricter companion-keyword
/// requirement: a title's own token that merely looks like a season must not
/// truncate the title.
fn bare_season_followed_by_release_metadata(token: &str, tokens: &[String]) -> bool {
    const METADATA_WINDOW: usize = 3;
    let target = normalize_alphanumeric_upper(token);
    tokens.iter().enumerate().any(|(index, candidate)| {
        normalize_alphanumeric_upper(candidate) == target
            && (tokens.get(index + 1).is_some_and(|next| {
                matches!(normalize_alphanumeric_upper(next).as_str(), "BD" | "JPBD")
            }) || tokens
                .iter()
                .skip(index + 1)
                .take(METADATA_WINDOW)
                .any(|next| {
                    let normalized = normalize_alphanumeric_upper(next);
                    looks_like_release_provenance_normalized(&normalized)
                        || parse_context_year(&normalized).is_some()
                }))
    })
}

fn normalize_alphanumeric_upper(token: &str) -> String {
    token
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_uppercase()
}

fn looks_like_bare_season_token(token: &str) -> bool {
    let Some(rest) = token.strip_prefix('S') else {
        return false;
    };
    !rest.is_empty()
        && rest.len() <= 3
        && rest.chars().all(|ch| ch.is_ascii_digit())
        && !token.contains('E')
}

fn looks_like_standard_episode_token(token: &str) -> bool {
    let normalized = token.to_ascii_uppercase();
    normalized.contains('E')
        && normalized.starts_with('S')
        && normalized.chars().any(|ch| ch.is_ascii_digit())
        || normalized
            .strip_prefix("EPISODE")
            .or_else(|| normalized.strip_prefix("EP"))
            .is_some_and(|episode| {
                !episode.is_empty() && episode.chars().all(|character| character.is_ascii_digit())
            })
        || normalized.split_once('X').is_some_and(|(left, right)| {
            !left.is_empty()
                && !right.is_empty()
                && left.chars().all(|ch| ch.is_ascii_digit())
                && right.chars().all(|ch| ch.is_ascii_digit())
        })
}

fn looks_like_daily_token(token: &str) -> bool {
    let normalized = token.trim();
    matches!(normalized.len(), 8 | 10)
        && normalized
            .chars()
            .all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | '-'))
        && normalized.chars().filter(|ch| ch.is_ascii_digit()).count() >= 8
}

fn looks_like_daily_token_sequence(tokens: &[String]) -> bool {
    tokens.windows(3).any(|window| {
        let [year, month, day] = window else {
            return false;
        };
        let Some(year) = parse_context_year(year) else {
            return false;
        };
        let Some(month) = month.parse::<u32>().ok() else {
            return false;
        };
        let Some(day) = day.parse::<u32>().ok() else {
            return false;
        };
        (1900..=2099).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day)
    })
}

fn looks_like_absolute_episode_token(token: &str) -> bool {
    let normalized = token.to_ascii_uppercase();
    if let Some((number, version)) = normalized.split_once('V')
        && !number.is_empty()
        && !version.is_empty()
        && number.chars().all(|ch| ch.is_ascii_digit())
        && version.chars().all(|ch| ch.is_ascii_digit())
    {
        return true;
    }
    normalized
        .split_once('-')
        .map(|(left, right)| {
            !left.is_empty()
                && !right.is_empty()
                && left.chars().all(|ch| ch.is_ascii_digit())
                && right.chars().all(|ch| ch.is_ascii_digit())
        })
        .unwrap_or_else(|| {
            (2..=4).contains(&normalized.len()) && normalized.chars().all(|ch| ch.is_ascii_digit())
        })
}

#[cfg(all(test, unit_test_group = "6"))]
mod season_name_tests {
    use super::*;
    use crate::reference_bundle::SeasonName;

    fn context(title: &str, aliases: &[&str]) -> ReleaseParseContext {
        ReleaseParseContext {
            title: ContextTitle {
                name: title.to_string(),
            },
            aliases: aliases
                .iter()
                .map(|name| ContextAlias {
                    name: (*name).to_string(),
                    season: None,
                })
                .collect(),
            facet_hint: ContextFacetHint::default(),
            known_years: Vec::new(),
            imdb_ids: Vec::new(),
            episodes: Vec::new(),
        }
    }

    fn season_name(name: &str, season: i32) -> SeasonName {
        SeasonName {
            name: name.to_string(),
            season,
        }
    }

    #[test]
    fn season_names_mark_matching_aliases_and_add_missing_ones() {
        let mut ctx = context(
            "Lantern Harbor",
            &["Lantern Harbour", "Lantern Harbor Tides"],
        );
        apply_season_names(
            &mut ctx,
            &[
                season_name("lantern harbor: tides", 2),
                season_name("Lantern Harbor Ebb", 3),
                season_name("Lantern Harbor", 1),
                season_name("Lantern Harbor Prelude", -1),
            ],
        );
        let seasons = ctx
            .aliases
            .iter()
            .map(|alias| (alias.name.as_str(), alias.season))
            .collect::<Vec<_>>();
        assert_eq!(
            seasons,
            vec![
                ("Lantern Harbour", None),
                ("Lantern Harbor Tides", Some(2)),
                ("Lantern Harbor Ebb", Some(3)),
            ]
        );
    }
}
