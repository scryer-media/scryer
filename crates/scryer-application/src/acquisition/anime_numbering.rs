//! Translating anime release numbering into the catalog's TVDB official order.
//!
//! Scryer's catalog follows TVDB's official order. For a large share of anime
//! that order carries one long season where the community (AniDB/AniList/MAL —
//! and therefore the release groups) carries one season per cour. A group that
//! releases `S04E20` means community season 4 episode 20, which TVDB records as
//! `S01E56`. Today that parse positively contradicts the wanted episode, so the
//! release is vetoed and nothing is ever grabbed.
//!
//! SMG hands Scryer an [`AnimeNumberingBridge`] describing the community layout.
//! This module is the pure translator over it: given a bridge, the title's
//! catalog episodes and a parsed release, it produces every numbering
//! interpretation that lands on real catalog episodes and picks between them.
//!
//! Since 0240 the same machinery also serves ordinary series: Scryer derives a
//! bridge from the alternate (or DVD) episode order TVDB publishes whenever it
//! numbers the series differently from the official order the catalog follows.
//! Those readings are ranked lower and have to be corroborated before they may
//! move an import; see [`NumberingCandidateKind::Alternate`].
//!
//! Everything here is a pure function of its inputs. The lanes that use it
//! (grab, import, library scan, search-query building) own the gating: this
//! module is only ever entered for a title that has a stored bridge, so every
//! other title keeps exactly today's behaviour.

use chrono::NaiveDate;
use scryer_domain::{AbsoluteScale, AnimeCommunitySeason, AnimeNumberingBridge, Episode, Title};

use crate::ParsedEpisodeMetadata;
use crate::release_parser::ParsedEpisodeReleaseType;

/// How a numbering interpretation was arrived at. The order is the precedence
/// order: a higher-ranked interpretation wins a disagreement outright.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum NumberingCandidateKind {
    /// The catalog's own numbering, read literally off the parse.
    Absolute,
    /// Parsed (season, episode) taken literally against the catalog.
    Official,
    /// The parsed season and episode read through a TVDB alternate (or DVD)
    /// order. Ranked above the literal reading because a group that numbers by
    /// that order says so with every release, but below a title-anchored one —
    /// and a reading that disagrees with a valid literal one has to be
    /// corroborated before `select` will resolve it.
    Alternate,
    /// The parsed season read as a community season index. Like `Alternate`,
    /// a reading that disagrees with a literal reading the catalog holds has
    /// to be corroborated before it may win: a community index that is also a
    /// real TVDB season is otherwise just a second reading of the same digits.
    Community,
    /// The release names one community season's own title, which pins the
    /// season over a season token that agrees with it (`S01`, the cour's own
    /// index, or a TVDB season the cour lands in). A season token that names
    /// some other season contradicts the title, and no anchored reading is
    /// offered.
    TitleAnchored,
}

impl NumberingCandidateKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Absolute => "absolute",
            Self::Official => "official",
            Self::Alternate => "alternate",
            Self::Community => "community",
            Self::TitleAnchored => "title_anchored",
        }
    }
}

/// One numbering interpretation of a release, resolved onto catalog episodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumberingCandidate {
    pub(crate) kind: NumberingCandidateKind,
    /// The TVDB season the release lands in. Every candidate resolves inside a
    /// single season; an interpretation that would straddle two is discarded
    /// rather than guessed at.
    pub(crate) season: u32,
    /// TVDB episode numbers, ascending.
    pub(crate) episode_numbers: Vec<u32>,
    /// Catalog episode ids, in the same order.
    pub(crate) episode_ids: Vec<String>,
    /// Why this interpretation exists, in words an operator can read off a
    /// decision record.
    pub(crate) explanation: String,
}

impl NumberingCandidate {
    fn key(&self) -> Vec<String> {
        let mut ids = self.episode_ids.clone();
        ids.sort();
        ids
    }

    /// Whether this reading lands on a given catalog episode. Only the tests
    /// ask; the lanes read the rewritten parse instead.
    #[cfg(test)]
    pub(crate) fn covers_episode_id(&self, episode_id: &str) -> bool {
        self.episode_ids.iter().any(|id| id == episode_id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NumberingResolution {
    /// No interpretation other than the catalog's own reading applies. Callers
    /// keep today's behaviour untouched.
    Unchanged,
    /// One interpretation survived, and it is not the literal one.
    Resolved(NumberingCandidate),
    /// Several equally-ranked interpretations land on different episodes. A
    /// release nobody can place must not be grabbed or imported silently.
    Ambiguous(Vec<NumberingCandidate>),
    /// A whole cour-shaped pack supplied insufficient or conflicting evidence
    /// for a bounded projection. This is distinct from an episode-numbering
    /// ambiguity: callers must retain the raw evidence but deny broad pack
    /// scope rather than treating it as a normal title-level release.
    UnresolvedPack,
}

impl NumberingResolution {
    pub(crate) fn is_ambiguous(&self) -> bool {
        matches!(self, Self::Ambiguous(_))
    }

    /// The winning non-literal interpretation. Lanes read the rewritten parse
    /// rather than the candidate, so this is only how the tests inspect it.
    #[cfg(test)]
    pub(crate) fn resolved(&self) -> Option<&NumberingCandidate> {
        match self {
            Self::Resolved(candidate) => Some(candidate),
            _ => None,
        }
    }

    /// A one-line, operator-readable account of an ambiguous result.
    pub(crate) fn ambiguity_summary(&self) -> Option<String> {
        match self {
            Self::Ambiguous(candidates) => Some(
                candidates
                    .iter()
                    .map(|candidate| candidate.explanation.clone())
                    .collect::<Vec<_>>()
                    .join("; "),
            ),
            _ => None,
        }
    }
}

/// Everything the translator reads. Borrowed rather than owned so a lane can
/// build one per release without cloning the catalog.
pub(crate) struct NumberingInput<'a> {
    pub(crate) bridge: &'a AnimeNumberingBridge,
    pub(crate) title: &'a Title,
    pub(crate) episodes: &'a [Episode],
    pub(crate) parsed: &'a ParsedEpisodeMetadata,
    /// The parsed release's normalized title variants (falling back to its
    /// single normalized title). Used only for the title-anchored rule.
    pub(crate) parsed_title_variants: &'a [String],
    /// Release posted date or file mtime, when the lane has one. Breaks an
    /// otherwise equal-ranked tie toward the interpretation that aired near it.
    pub(crate) reference_date: Option<NaiveDate>,
    /// The operator pinned this title's releases to an alternate or DVD order,
    /// which licenses an alternate reading without further corroboration.
    /// Derived from the title's `release_numbering` setting.
    pub(crate) forced_alternate_numbering: bool,
    /// What an uncorroborated bridge reading that disagrees with the literal
    /// one means. `false` for releases: the literal reading stands, so an
    /// ordinary release of a series whose alternate order differs behaves as
    /// it did before a bridge existed. `true` for a reference whose numbering
    /// order is not known, such as a disc record: the two readings are a
    /// genuine ambiguity and nothing is placed.
    pub(crate) uncorroborated_is_ambiguous: bool,
}

/// How near a reference date an episode has to have aired for that date to
/// settle a tie. Two weeks covers a late posting and a slow index without
/// reaching the neighbouring cour.
const REFERENCE_DATE_WINDOW_DAYS: i64 = 14;

pub(crate) fn resolve_numbering(input: &NumberingInput<'_>) -> NumberingResolution {
    if input.bridge.is_empty() {
        return NumberingResolution::Unchanged;
    }
    if !parse_is_translatable(input.parsed) {
        return if is_whole_pack(input.parsed) {
            resolve_whole_pack_numbering(input)
        } else {
            NumberingResolution::Unchanged
        };
    }

    // A single season-relative bound cannot describe several selected cours.
    // Keep that mixed coverage unresolved instead of silently dropping a list.
    if input.parsed.season_numbers.len() > 1
        || (!input.parsed.season_numbers.is_empty()
            && input
                .parsed
                .season
                .is_some_and(|season| !input.parsed.season_numbers.contains(&season)))
    {
        return NumberingResolution::UnresolvedPack;
    }
    if (is_whole_pack(input.parsed)
        || input.parsed.episode_numbers.len() > 1
        || input.parsed.absolute_episode_numbers.len() > 1)
        && let ExactCourTitleMatch::Unique(cour) =
            exact_cour_title_match(&input.title.name, input.bridge, input.parsed_title_variants)
        && input
            .parsed
            .season
            .into_iter()
            .chain(input.parsed.season_numbers.iter().copied())
            .any(|season| !cour.admits_season_token(season))
    {
        return NumberingResolution::UnresolvedPack;
    }

    // A cour name two community seasons answer to names neither of them, and
    // that blocks the absolute reading as well. A release titled after a cour
    // is numbered within that cour, so falling back to the series-wide
    // absolute numbering would not be a safer reading of the same evidence —
    // it is a different episode, chosen by the one thing the release never
    // said. Refuse the release instead of placing it.
    if !is_whole_pack(input.parsed)
        && matches!(
            exact_cour_title_match(&input.title.name, input.bridge, input.parsed_title_variants),
            ExactCourTitleMatch::Ambiguous
        )
    {
        return ambiguous_cour_title_resolution(input);
    }

    let official = official_candidate(input);
    let mut candidates = Vec::new();
    candidates.extend(official.clone());
    candidates.extend(community_candidates(input));
    candidates.extend(absolute_candidate(input));
    candidates.extend(title_anchored_candidates(input));

    select(candidates, official.as_ref(), input)
}

fn is_whole_pack(parsed: &ParsedEpisodeMetadata) -> bool {
    parsed.is_series_pack
        || parsed.full_season
        || parsed.is_multi_season
        || matches!(parsed.release_type, ParsedEpisodeReleaseType::SeasonPack)
}

/// Explicit episode coordinates always outrank completion markers. A pack that
/// says `Complete E03-E04` still names only those two episodes.
fn parse_is_translatable(parsed: &ParsedEpisodeMetadata) -> bool {
    !parsed.episode_numbers.is_empty()
        || parsed.absolute_episode.is_some()
        || !parsed.absolute_episode_numbers.is_empty()
}

/// Resolve a whole cour pack only when its community coordinates form a
/// closed, catalog-backed set. A raw `S01 Complete` is deliberately not
/// enough evidence to widen a community cour into an official season.
fn resolve_whole_pack_numbering(input: &NumberingInput<'_>) -> NumberingResolution {
    if input.parsed.is_season_extra
        || input.parsed.special_kind.is_some()
        || !input.parsed.special_absolute_episode_numbers.is_empty()
    {
        return NumberingResolution::UnresolvedPack;
    }
    let anchor =
        exact_cour_title_match(&input.title.name, input.bridge, input.parsed_title_variants);
    if matches!(anchor, ExactCourTitleMatch::Ambiguous) {
        return NumberingResolution::UnresolvedPack;
    }
    let explicit_seasons = sorted(&input.parsed.season_numbers);
    let parsed_season = input.parsed.season;

    if explicit_seasons.len() != input.parsed.season_numbers.len() {
        return NumberingResolution::UnresolvedPack;
    }

    if matches!(anchor, ExactCourTitleMatch::None)
        && explicit_seasons.is_empty()
        && parsed_season.is_none()
    {
        return if input.parsed.is_series_pack {
            NumberingResolution::Unchanged
        } else {
            NumberingResolution::UnresolvedPack
        };
    }

    let selected = if let ExactCourTitleMatch::Unique(anchor) = anchor {
        let Some(anchor_u32) = u32::try_from(anchor.index).ok().filter(|index| *index > 0) else {
            return NumberingResolution::UnresolvedPack;
        };
        let allowed = explicit_seasons.is_empty()
            || explicit_seasons == [anchor_u32]
            || explicit_seasons == [1];
        let season_allowed = parsed_season.is_none()
            || parsed_season == Some(1)
            || parsed_season == Some(anchor_u32);
        if !allowed || !season_allowed {
            return NumberingResolution::UnresolvedPack;
        }
        vec![anchor]
    } else if !explicit_seasons.is_empty() {
        let Some(indices) = explicit_seasons
            .iter()
            .map(|season| i32::try_from(*season).ok())
            .collect::<Option<Vec<_>>>()
        else {
            return NumberingResolution::UnresolvedPack;
        };
        if indices.iter().any(|season| *season <= 0)
            || parsed_season.is_some_and(|season| !explicit_seasons.contains(&season))
        {
            return NumberingResolution::UnresolvedPack;
        }
        match uniquely_indexed_community_seasons(input.bridge, &indices) {
            Ok(Some(selected)) => selected,
            Ok(None) => Vec::new(),
            Err(()) => return NumberingResolution::UnresolvedPack,
        }
    } else if let Some(season) = parsed_season {
        let Ok(season) = i32::try_from(season) else {
            return NumberingResolution::UnresolvedPack;
        };
        match uniquely_indexed_community_seasons(input.bridge, &[season]) {
            Ok(Some(selected)) => selected,
            Ok(None) => Vec::new(),
            Err(()) => return NumberingResolution::UnresolvedPack,
        }
    } else {
        return NumberingResolution::UnresolvedPack;
    };

    if selected.is_empty() {
        return if official_pack_key(input).is_some() {
            NumberingResolution::Unchanged
        } else {
            NumberingResolution::UnresolvedPack
        };
    }
    // Once a release claims a known cour, an incomplete or conflicting bridge
    // must not fall back to broad official collection coverage.
    let Some(projection) = community_pack_projection(input, &selected) else {
        return NumberingResolution::UnresolvedPack;
    };
    let title_anchored = matches!(anchor, ExactCourTitleMatch::Unique(_));
    if !title_anchored && let Some(official) = official_pack_key(input) {
        let mut community_ids = projection
            .iter()
            .map(|(_, _, id)| id.clone())
            .collect::<Vec<_>>();
        community_ids.sort();
        // Identical official coverage needs no translated representation, even
        // when that official pack spans several seasons.
        return if official == community_ids {
            NumberingResolution::Unchanged
        } else {
            NumberingResolution::UnresolvedPack
        };
    }
    community_pack_candidate(
        projection,
        title_anchored,
        bridge_candidate_kind(input.bridge),
    )
    .map(NumberingResolution::Resolved)
    .unwrap_or(NumberingResolution::UnresolvedPack)
}

fn official_pack_key(input: &NumberingInput<'_>) -> Option<Vec<String>> {
    let seasons = if input.parsed.season_numbers.is_empty() {
        vec![input.parsed.season?]
    } else {
        let seasons = sorted(&input.parsed.season_numbers);
        input
            .parsed
            .season
            .is_none_or(|season| seasons.contains(&season))
            .then_some(seasons)?
    };
    let mut ids = Vec::new();
    let mut seen_coordinates = std::collections::HashSet::new();
    let mut seen_ids = std::collections::HashSet::new();
    for season in seasons {
        let rows = input
            .episodes
            .iter()
            .filter(|episode| episode.episode_type == scryer_domain::EpisodeType::Standard)
            .filter(|episode| parse_u32(episode.season_number.as_deref()) == Some(season))
            .map(|episode| Some((parse_u32(episode.episode_number.as_deref())?, &episode.id)))
            .collect::<Option<Vec<_>>>()?;
        if rows.is_empty() {
            return None;
        }
        for (number, id) in rows {
            if number == 0
                || !seen_coordinates.insert((season, number))
                || !seen_ids.insert(id.clone())
            {
                return None;
            }
            ids.push(id.clone());
        }
    }
    ids.sort();
    Some(ids)
}

fn community_pack_projection(
    input: &NumberingInput<'_>,
    selected: &[&AnimeCommunitySeason],
) -> Option<Vec<(u32, u32, String)>> {
    if selected.is_empty()
        || selected
            .array_windows::<2>()
            .any(|pair| std::ptr::eq(pair[0], pair[1]))
    {
        return None;
    }
    if selected.len() > 1 && !input.parsed.episode_numbers.is_empty() {
        // One range cannot safely mean "that range in every listed cour";
        // accept either one bounded cour or a list of complete cours.
        return None;
    }
    let mut destinations = Vec::<(u32, u32, String)>::new();
    let mut seen_destinations = std::collections::HashSet::new();
    let mut seen_episode_ids = std::collections::HashSet::new();
    for community_season in selected {
        let numbers = complete_community_pack_numbers(input, community_season)?;
        let full_projection = complete_community_projection(community_season)?;
        // A supported cour is closed end to end, not merely at the explicit
        // bounds named by this release. Missing catalog row 10 must invalidate
        // an `E01-E02` pack just as it invalidates a complete pack.
        let catalog_ids = exact_standard_catalog_ids(input.episodes, &full_projection)?;
        for community_number in numbers {
            let target_index = usize::try_from(community_number.checked_sub(1)?).ok()?;
            let (season, episode_number) = *full_projection.get(target_index)?;
            if !seen_destinations.insert((season, episode_number)) {
                return None;
            }
            let episode_id = catalog_ids.get(target_index)?.clone();
            if !seen_episode_ids.insert(episode_id.clone()) {
                return None;
            }
            destinations.push((season, episode_number, episode_id));
        }
    }
    Some(destinations)
}

fn community_pack_candidate(
    mut destinations: Vec<(u32, u32, String)>,
    title_anchored: bool,
    bridge_kind: NumberingCandidateKind,
) -> Option<NumberingCandidate> {
    let season = destinations.first()?.0;
    if destinations
        .iter()
        .any(|(destination_season, _, _)| *destination_season != season)
    {
        return None;
    }
    destinations.sort_by_key(|(_, episode_number, _)| *episode_number);
    Some(NumberingCandidate {
        kind: if title_anchored {
            NumberingCandidateKind::TitleAnchored
        } else {
            bridge_kind
        },
        season,
        episode_numbers: destinations
            .iter()
            .map(|(_, episode_number, _)| *episode_number)
            .collect(),
        episode_ids: destinations.into_iter().map(|(_, _, id)| id).collect(),
        explanation: "complete community cour pack".to_string(),
    })
}

fn complete_community_pack_numbers(
    input: &NumberingInput<'_>,
    community_season: &AnimeCommunitySeason,
) -> Option<Vec<u32>> {
    let count = community_season.episode_count?;
    if count <= 0 {
        return None;
    }
    let count = u32::try_from(count).ok()?;
    let count_usize = usize::try_from(count).ok()?;
    let available = input
        .episodes
        .iter()
        .filter(|episode| episode.episode_type == scryer_domain::EpisodeType::Standard)
        .count();
    if count_usize > available {
        return None;
    }
    let explicit = sorted(&input.parsed.episode_numbers);
    if !explicit.is_empty() {
        (explicit.len() == input.parsed.episode_numbers.len()
            && explicit.iter().all(|number| *number > 0))
        .then_some(explicit)
    } else {
        Some((1..=count).collect())
    }
}

/// Validate the full closed mapping before returning even a bounded subset.
/// This keeps a range such as `55..56` from silently becoming a one-episode
/// projection when the catalog or bridge omitted its endpoint.
fn complete_community_projection(
    community_season: &AnimeCommunitySeason,
) -> Option<Vec<(u32, u32)>> {
    let count = community_season.episode_count?;
    if count <= 0 {
        return None;
    }
    let count_usize = usize::try_from(count).ok()?;
    let mut result = vec![None; count_usize];
    let mut destinations = std::collections::HashSet::new();

    for range in &community_season.ranges {
        let source_end = range.community_episode_end?;
        let destination_end = range.tvdb_episode_end?;
        if range.community_episode_start <= 0
            || source_end < range.community_episode_start
            || source_end > count
            || range.tvdb_season <= 0
            || range.tvdb_episode_start <= 0
            || destination_end < range.tvdb_episode_start
        {
            return None;
        }
        let source_length = source_end.checked_sub(range.community_episode_start)?;
        let destination_length = destination_end.checked_sub(range.tvdb_episode_start)?;
        if source_length != destination_length {
            return None;
        }
        for offset in 0..=source_length {
            let source = range.community_episode_start.checked_add(offset)?;
            let destination_episode = range.tvdb_episode_start.checked_add(offset)?;
            let slot = usize::try_from(source.checked_sub(1)?).ok()?;
            let destination = (
                u32::try_from(range.tvdb_season).ok()?,
                u32::try_from(destination_episode).ok()?,
            );
            if result.get(slot)?.is_some() || !destinations.insert(destination) {
                return None;
            }
            result[slot] = Some(destination);
        }
    }
    result.into_iter().collect()
}

fn exact_standard_catalog_ids(
    episodes: &[Episode],
    projection: &[(u32, u32)],
) -> Option<Vec<String>> {
    let mut ids = Vec::with_capacity(projection.len());
    let mut seen_coordinates = std::collections::HashSet::new();
    let mut seen_ids = std::collections::HashSet::new();
    for (season, number) in projection {
        if !seen_coordinates.insert((*season, *number)) {
            return None;
        }
        let matches = episodes
            .iter()
            .filter(|episode| episode.episode_type == scryer_domain::EpisodeType::Standard)
            .filter(|episode| parse_u32(episode.season_number.as_deref()) == Some(*season))
            .filter(|episode| parse_u32(episode.episode_number.as_deref()) == Some(*number))
            .collect::<Vec<_>>();
        let [episode] = matches.as_slice() else {
            return None;
        };
        if !seen_ids.insert(episode.id.clone()) {
            return None;
        }
        ids.push(episode.id.clone());
    }
    Some(ids)
}

fn uniquely_indexed_community_seasons<'a>(
    bridge: &'a AnimeNumberingBridge,
    indexes: &[i32],
) -> Result<Option<Vec<&'a AnimeCommunitySeason>>, ()> {
    let mut selected = Vec::with_capacity(indexes.len());
    let mut found_missing = false;
    for index in indexes {
        let mut matched = bridge
            .seasons
            .iter()
            .filter(|season| season.index == *index);
        match (matched.next(), matched.next()) {
            (Some(season), None) => selected.push(season),
            (None, None) => found_missing = true,
            (_, Some(_)) => return Err(()),
        }
    }
    if found_missing {
        return selected.is_empty().then_some(None).ok_or(());
    }
    Ok(Some(selected))
}

/// The kind a reading through this bridge is recorded as. An anime community
/// bridge keeps `Community`, so anime ranking is untouched; a bridge Scryer
/// derived from a TVDB alternate order is weaker and says so.
fn bridge_candidate_kind(bridge: &AnimeNumberingBridge) -> NumberingCandidateKind {
    if bridge.source.is_tvdb_alternate_order() {
        NumberingCandidateKind::Alternate
    } else {
        NumberingCandidateKind::Community
    }
}

/// The word a candidate explanation uses for the bridge's own numbering.
fn bridge_numbering_noun(bridge: &AnimeNumberingBridge) -> &'static str {
    if bridge.source.is_tvdb_alternate_order() {
        "alternate order season"
    } else {
        "community season"
    }
}

fn official_candidate(input: &NumberingInput<'_>) -> Option<NumberingCandidate> {
    let season = input.parsed.season?;
    if input.parsed.episode_numbers.is_empty() {
        return None;
    }
    let episode_ids = catalog_episode_ids(input.episodes, season, &input.parsed.episode_numbers)?;
    Some(NumberingCandidate {
        kind: NumberingCandidateKind::Official,
        season,
        episode_numbers: sorted(&input.parsed.episode_numbers),
        episode_ids,
        explanation: format!(
            "official order: S{season:02}{} as released",
            format_episode_list(&input.parsed.episode_numbers)
        ),
    })
}

/// Every community reading of the parse.
///
/// Normally there is at most one: the parsed season token is a community season
/// index, and the contract makes that index unique. A bridge that repeats an
/// index yields several, and they are all returned rather than silently
/// resolved to whichever came first — an unplaceable release must be reported,
/// not guessed at.
fn community_candidates(input: &NumberingInput<'_>) -> Vec<NumberingCandidate> {
    // A season token is a community season index; without one there is nothing
    // to reinterpret except an absolute number, which the absolute-start arm
    // below handles.
    if let Some(season) = input.parsed.season.filter(|season| *season >= 1)
        && !input.parsed.episode_numbers.is_empty()
        && let Ok(index) = i32::try_from(season)
    {
        return input
            .bridge
            .seasons
            .iter()
            .filter(|community_season| community_season.index == index)
            .filter_map(|community_season| {
                map_community_episodes(
                    input,
                    community_season,
                    &input.parsed.episode_numbers,
                    bridge_candidate_kind(input.bridge),
                    &format!("{} {season}", bridge_numbering_noun(input.bridge)),
                )
            })
            .collect();
    }

    absolute_start_candidates(input)
}

/// An absolute-only release the catalog cannot place by its own absolute
/// numbers: the community seasons carry a start on the title's absolute scale,
/// so the absolute number picks the season and the offset inside it.
///
/// The start is read on the same scale the catalog is matched on — the
/// contiguous start for a contiguous catalog, the raw TVDB start otherwise —
/// because a raw start offset by a community count lands one episode late for
/// every special TVDB interleaved before it.
///
/// Every season that could hold the number is offered. Overlapping seasons
/// normally agree — the start plus an offset is the same TVDB episode
/// whichever season you count from — and collapse into one answer; where they
/// genuinely disagree the caller sees the disagreement.
fn absolute_start_candidates(input: &NumberingInput<'_>) -> Vec<NumberingCandidate> {
    if !input.parsed.episode_numbers.is_empty() {
        return Vec::new();
    }
    let scale = AbsoluteScale::for_catalog(input.episodes);
    let absolutes = parsed_absolute_numbers(input.parsed);
    if !absolute_start_applies(input.episodes, scale, &absolutes) {
        return Vec::new();
    }
    let Some(first) = absolutes
        .first()
        .and_then(|first| i32::try_from(*first).ok())
    else {
        return Vec::new();
    };
    input
        .bridge
        .seasons
        .iter()
        .filter_map(|community_season| {
            let absolute_start = scale
                .season_absolute_start(community_season)
                .filter(|start| *start <= first)?;
            let community_numbers = absolutes
                .iter()
                .map(|absolute| {
                    i32::try_from(*absolute)
                        .ok()
                        .and_then(|absolute| u32::try_from(absolute - absolute_start + 1).ok())
                })
                .collect::<Option<Vec<_>>>()?;
            map_community_episodes(
                input,
                community_season,
                &community_numbers,
                bridge_candidate_kind(input.bridge),
                &format!(
                    "{} {} by {} absolute start {absolute_start}",
                    bridge_numbering_noun(input.bridge),
                    community_season.index,
                    scale.as_str()
                ),
            )
        })
        .collect()
}

fn title_anchored_candidates(input: &NumberingInput<'_>) -> Vec<NumberingCandidate> {
    let Some(community_season) = anchored_community_season(input) else {
        return Vec::new();
    };
    // An explicit season token the named cour does not answer to says
    // something the name does not. `S02E01` under a name that happens to
    // match a cour TVDB keeps in season 1 is season 2's first episode, not
    // that cour's; the name loses, exactly as it does for a pack or for
    // search admission.
    if input
        .parsed
        .season
        .into_iter()
        .chain(input.parsed.season_numbers.iter().copied())
        .any(|season| !community_season.admits_season_token(season))
    {
        return Vec::new();
    }
    let reason = format!(
        "release names community season {} (\"{}\")",
        community_season.index,
        community_season
            .titles
            .first()
            .map_or_default(String::as_str)
    );

    if !input.parsed.episode_numbers.is_empty() {
        return map_community_episodes(
            input,
            community_season,
            &input.parsed.episode_numbers,
            NumberingCandidateKind::TitleAnchored,
            &reason,
        )
        .into_iter()
        .collect();
    }

    // A bare number behind a cour's own name counts within that cour. Groups
    // that title their releases per cour number them per cour too, so reading
    // the number as a series-wide absolute would place it by the one piece of
    // evidence the release did not give. Out-of-range numbers map to nothing
    // and fall through to the absolute reading, which is the right answer for
    // a group that names the cour but numbers absolutely.
    map_community_episodes(
        input,
        community_season,
        &parsed_absolute_numbers(input.parsed),
        NumberingCandidateKind::TitleAnchored,
        &reason,
    )
    .into_iter()
    .collect()
}

/// The single community season whose own title the release names, when that
/// name says more than the series' own does.
///
/// The parser projects every release onto the title it matched, so the first
/// variant is always the series' canonical name. Those variants are skipped
/// rather than treated as a veto: vetoing on them would disqualify every
/// release the parser ever produces, which left this whole rule unreachable.
///
/// Aliases are *not* a veto either. A metadata provider's alias list for a
/// long-running anime is the union of every cour's names, so a cour's own
/// title is normally a series alias too — reading that as "this is just the
/// series" would discard exactly the evidence worth having.
///
/// What is left is guarded twice: a name shared by two community seasons pins
/// nothing, and a cour that answers to the series' own canonical name pins
/// nothing either. That second guard is the one that matters in practice —
/// the first cour of a series is usually catalogued under the bare franchise
/// name, so without it any release naming the franchise would anchor there.
fn anchored_community_season<'a>(input: &NumberingInput<'a>) -> Option<&'a AnimeCommunitySeason> {
    match exact_cour_title_match(&input.title.name, input.bridge, input.parsed_title_variants) {
        ExactCourTitleMatch::Unique(season) => return Some(season),
        ExactCourTitleMatch::Ambiguous => return None,
        ExactCourTitleMatch::None => {}
    }

    let franchise = FranchiseNames::new(&input.title.name, input.bridge);
    let distinguishing =
        franchise.distinguishing_titles(&normalized_parsed_titles(input.parsed_title_variants));
    if distinguishing.is_empty() {
        return None;
    }
    let distinguishing = distinguishing.iter().collect::<Vec<_>>();
    let canonical = crate::app_usecase_rss::normalize_for_matching(&input.title.name);

    // A cour catalogued under the series' own name is the franchise, not a
    // season within it, and it is dropped before the fuzzy rule sees it.
    let cours = input
        .bridge
        .seasons
        .iter()
        .enumerate()
        .filter(|(position, _)| !franchise.cour_answers_to_series(*position))
        .map(|(_, season)| {
            let season_titles = season
                .titles
                .iter()
                .map(|season_title| crate::app_usecase_rss::normalize_for_matching(season_title))
                .filter(|season_title| !season_title.is_empty())
                .collect::<Vec<_>>();
            (season, season_titles)
        })
        .collect::<Vec<_>>();

    fuzzy_anchored_community_season(input, &distinguishing, &canonical, &cours)
}

/// What the series' own name is, read loosely enough that punctuation,
/// diacritics and a metadata language the bridge does not carry cannot
/// disguise it as a cour.
///
/// The canonical name comes from the catalog in the operator's metadata
/// language (`[Lantern Verge] - [Mein*Star]`), the cour titles from a
/// different provider in several others (`Lantern Verge: Mein Star`), and a
/// release names whichever it likes. Compared spelling for spelling, the
/// franchise's own name slips past every guard and anchors to the first cour.
///
/// Every name — canonical, cour title and parsed variant alike — is read the
/// same way: the catalog's lookup form first, exactly as the parsed variants
/// arrive (so `Lantern, The` is `the lantern` on both sides), then
/// [`scryer_domain::title_spelling::title_identity_loose_form`]. Nothing here
/// is persisted or used as a lookup key.
struct FranchiseNames {
    /// The canonical name's loose words.
    canonical: Vec<String>,
    /// Each cour's titles as loose words, in bridge order.
    cours: Vec<Vec<Vec<String>>>,
}

impl FranchiseNames {
    fn new(canonical_title: &str, bridge: &AnimeNumberingBridge) -> Self {
        Self {
            canonical: loose_words(canonical_title),
            cours: bridge
                .seasons
                .iter()
                .map(|season| {
                    season
                        .titles
                        .iter()
                        .map(|title| loose_words(title))
                        .filter(|words| !words.is_empty())
                        .collect()
                })
                .collect(),
        }
    }

    /// The parsed names that say something the franchise name does not.
    fn distinguishing_titles(&self, parsed_titles: &[String]) -> Vec<String> {
        parsed_titles
            .iter()
            .filter(|parsed| !self.names_only_the_franchise(&loose_words(parsed).concat()))
            .cloned()
            .collect()
    }

    /// A name is the franchise rather than one of its cours when it is the
    /// series' canonical name or a leading run of its words (`Lantern Verge`
    /// inside `Lantern Verge Mein Star`), or when it is the stem every cour's
    /// title grows from. The stem rule covers a canonical name in a
    /// language the bridge does not carry at all, where nothing else ties
    /// the bare franchise name back to the series.
    ///
    /// Names are compared with their word breaks removed but only ever cut at
    /// the longer name's word breaks, so `Lantern*Verge` (one word once the
    /// lookup form has dropped the `*`) is still the stem of
    /// `Lantern Verge 2nd Season`, while `Lantern Ve` is not.
    ///
    /// Direction matters: `Lantern Verge 2` is not inside `Lantern Verge`, so
    /// a genuine cour name still distinguishes.
    fn names_only_the_franchise(&self, compact: &str) -> bool {
        if compact.is_empty() {
            return true;
        }
        if leading_run_equals(&self.canonical, compact, true) {
            return true;
        }
        let extends = |title: &Vec<String>| leading_run_equals(title, compact, false);
        let equals = |title: &Vec<String>| title.concat() == compact;
        self.cours.len() > 1
            && self.cours.iter().any(|titles| titles.iter().any(extends))
            && self
                .cours
                .iter()
                .all(|titles| titles.iter().any(|title| extends(title) || equals(title)))
    }

    /// Whether the cour at this bridge position is catalogued under the
    /// series' own name.
    fn cour_answers_to_series(&self, position: usize) -> bool {
        let canonical = self.canonical.concat();
        !canonical.is_empty()
            && self
                .cours
                .get(position)
                .is_some_and(|titles| titles.iter().any(|title| title.concat() == canonical))
    }

    /// Whether the cour at this bridge position answers to any of these
    /// parsed names.
    fn cour_is_named_by(&self, position: usize, parsed: &[String]) -> bool {
        self.cours.get(position).is_some_and(|titles| {
            titles.iter().any(|title| {
                let title = title.concat();
                parsed.contains(&title)
            })
        })
    }
}

/// Whether some leading run of `words` — the whole of it only when `inclusive`
/// — joined without breaks is `compact`.
fn leading_run_equals(words: &[String], compact: &str, inclusive: bool) -> bool {
    let limit = if inclusive {
        words.len()
    } else {
        words.len().saturating_sub(1)
    };
    let mut joined = String::new();
    for word in &words[..limit] {
        joined.push_str(word);
        if joined.len() >= compact.len() {
            return joined == compact;
        }
    }
    false
}

fn loose_words(value: &str) -> Vec<String> {
    scryer_domain::title_spelling::title_identity_loose_form(
        &scryer_domain::title_spelling::title_lookup_form(value),
    )
    .split_whitespace()
    .map(str::to_string)
    .collect()
}

/// Return the only community cour whose own title the parsed release names
/// exactly. Parser-projected canonical titles are ignored, but a different
/// cour title remains competing evidence: shared aliases never pin a cour.
///
/// This deliberately has no fuzzy fallback. Search admission can only make a
/// preliminary exception for the exact rule; canonical translation continues
/// to own its more conservative fuzzy interpretation.
pub enum ExactCourTitleMatch<'a> {
    None,
    Unique(&'a AnimeCommunitySeason),
    Ambiguous,
}

/// Distinguish an absent exact cour title from one that names multiple bridge
/// entries. The latter is blocking evidence: it must not be weakened into a
/// fuzzy match, a whole-series fallback, or an absolute reading.
pub fn exact_cour_title_match<'a>(
    canonical_title: &str,
    bridge: &'a AnimeNumberingBridge,
    parsed_title_variants: &[String],
) -> ExactCourTitleMatch<'a> {
    let mut matched =
        exact_cour_title_matches(canonical_title, bridge, parsed_title_variants).into_iter();
    let Some(first) = matched.next() else {
        return ExactCourTitleMatch::None;
    };
    if matched.next().is_some() {
        return ExactCourTitleMatch::Ambiguous;
    }
    ExactCourTitleMatch::Unique(first)
}

/// Every community cour whose own title the release names exactly. More than
/// one means the name pins nothing, and the collided cours are the readings
/// the release left standing against each other.
fn exact_cour_title_matches<'a>(
    canonical_title: &str,
    bridge: &'a AnimeNumberingBridge,
    parsed_title_variants: &[String],
) -> Vec<&'a AnimeCommunitySeason> {
    let franchise = FranchiseNames::new(canonical_title, bridge);
    let distinguishing =
        franchise.distinguishing_titles(&normalized_parsed_titles(parsed_title_variants));
    if distinguishing.is_empty() {
        return Vec::new();
    }

    // Names are compared loosely, so two cours whose titles differ only by
    // punctuation both match and the name stays ambiguous.
    let distinguishing = distinguishing
        .iter()
        .map(|parsed| loose_words(parsed).concat())
        .filter(|parsed| !parsed.is_empty())
        .collect::<Vec<_>>();
    bridge
        .seasons
        .iter()
        .enumerate()
        .filter(|(position, _)| {
            !franchise.cour_answers_to_series(*position)
                && franchise.cour_is_named_by(*position, &distinguishing)
        })
        .map(|(_, season)| season)
        .collect()
}

/// The refusal an ambiguous cour name produces. The colliding cours are
/// reported as the competing readings so the operator sees what the release
/// could have meant; when none of them can carry the release's number the
/// refusal stands on its own.
fn ambiguous_cour_title_resolution(input: &NumberingInput<'_>) -> NumberingResolution {
    let numbers = if input.parsed.episode_numbers.is_empty() {
        parsed_absolute_numbers(input.parsed)
    } else {
        input.parsed.episode_numbers.clone()
    };
    let candidates =
        exact_cour_title_matches(&input.title.name, input.bridge, input.parsed_title_variants)
            .into_iter()
            .filter_map(|season| {
                map_community_episodes(
                    input,
                    season,
                    &numbers,
                    NumberingCandidateKind::TitleAnchored,
                    &format!(
                        "release names community season {} (\"{}\"), a title another cour answers to as well",
                        season.index,
                        season.titles.first().map_or_default(String::as_str)
                    ),
                )
            })
            .collect::<Vec<_>>();
    NumberingResolution::Ambiguous(candidates)
}

/// A cour title has to be long enough that a few edits cannot carry it to a
/// different cour. The romanised long forms this rule exists for run past 80
/// characters; the short `… s4` forms that must never fuzz are 20-33.
const FUZZY_ANCHOR_MIN_LENGTH: usize = 40;
/// Roughly one edit of tolerance per this many characters. A group's
/// romanisation of a long title differs from the metadata provider's by a
/// handful of letters, not by a proportion of the title.
const FUZZY_ANCHOR_LENGTH_PER_EDIT: usize = 20;
/// Hard ceiling on that tolerance, whatever the length.
const FUZZY_ANCHOR_MAX_DISTANCE: usize = 4;
/// Every other cour has to be at least this much further away than the winner.
/// Sibling cours of one series share their whole stem and differ only in the
/// subtitle, so a near-tie means the release named neither of them.
const FUZZY_ANCHOR_RUNNER_UP_MARGIN: usize = 8;

/// The community season whose title the release *nearly* names, when no title
/// matches exactly.
///
/// Groups romanise a long Japanese title their own way, so the name on the
/// release and the name in the bridge can sit a few letters apart while
/// denoting the same cour. `TitleAnchored` is the highest-precedence reading,
/// though, so a wrong guess here overrides every other one — which is why this
/// is fenced in rather than being a plain distance threshold:
///
/// - it runs only when exact anchoring found nothing;
/// - only for a release that carries no season and no episode number of its
///   own, since anything numbered needs no anchoring;
/// - only between titles carrying the same numbers, however written — this is
///   the rule the safety rests on, because sibling cours are routinely one
///   edit apart (`… s3` vs `… s4`) and a bare series alias sits closer to a
///   numbered cour than to the cour that actually aired;
/// - only above a length floor, with a tolerance proportional to the length of
///   the two names being compared;
/// - only when every other cour is a clear margin further away;
/// - and only when the series' own name is not that close as well.
fn fuzzy_anchored_community_season<'a>(
    input: &NumberingInput<'a>,
    distinguishing: &[&String],
    canonical: &str,
    cours: &[(&'a AnimeCommunitySeason, Vec<String>)],
) -> Option<&'a AnimeCommunitySeason> {
    if input.parsed.season.is_some() || !input.parsed.episode_numbers.is_empty() {
        return None;
    }

    // Every name's numbers are read against every cour, twice over. Settle
    // them once instead of re-splitting the same strings inside the sweep.
    let parsed_forms = numbered_forms(distinguishing.iter().map(|parsed| parsed.as_str()));
    let series_forms = numbered_forms(std::iter::once(canonical));
    let cour_forms = cours
        .iter()
        .map(|(season, season_titles)| {
            (
                *season,
                numbered_forms(season_titles.iter().map(String::as_str)),
            )
        })
        .collect::<Vec<_>>();

    // The distance to the closest comparable name, where comparable means the
    // two carry the same numbers and the longer of them clears the floor.
    //
    // `bound` overrides the tolerance a pair earns for its own length: the
    // sweeps for a rival cour and for the series measure against the winner's
    // distance plus the margin, not against a tolerance of their own.
    let nearest = |forms: &[(&str, Vec<u32>)], bound: Option<usize>| -> Option<usize> {
        let mut nearest: Option<usize> = None;
        for (candidate, candidate_numbers) in forms {
            for (parsed, parsed_numbers) in &parsed_forms {
                if candidate_numbers != parsed_numbers {
                    continue;
                }
                let length = parsed.chars().count().max(candidate.chars().count());
                if length < FUZZY_ANCHOR_MIN_LENGTH {
                    continue;
                }
                let tolerance = bound.unwrap_or_else(|| {
                    (length / FUZZY_ANCHOR_LENGTH_PER_EDIT).min(FUZZY_ANCHOR_MAX_DISTANCE)
                });
                if let Some(distance) = crate::library::title_matching::bounded_levenshtein_distance(
                    parsed, candidate, tolerance,
                ) {
                    nearest = Some(nearest.map_or(distance, |best| best.min(distance)));
                }
            }
        }
        nearest
    };

    let mut winner: Option<(&AnimeCommunitySeason, usize)> = None;
    for (season, forms) in &cour_forms {
        let Some(distance) = nearest(forms, None) else {
            continue;
        };
        if winner.is_none_or(|(_, best)| distance < best) {
            winner = Some((*season, distance));
        }
    }

    let (season, distance) = winner?;
    let margin = distance.saturating_add(FUZZY_ANCHOR_RUNNER_UP_MARGIN);
    for (other, forms) in &cour_forms {
        if std::ptr::eq(*other, season) {
            continue;
        }
        if nearest(forms, Some(margin)).is_some() {
            return None;
        }
    }
    // The series' own name competes here too. Dropping a cour catalogued under
    // exactly the series name happens before either rule runs, but that test is
    // exact: one character of romanisation drift — a macron written out as the
    // vowel it stands for — walks a franchise-named cour straight past it, and
    // then every release of the show anchors there. A release whose name is as
    // close to the bare franchise as it is to this cour names neither.
    if nearest(&series_forms, Some(margin)).is_some() {
        return None;
    }
    Some(season)
}

/// Each name paired with the numbers it carries, ready to compare.
fn numbered_forms<'t>(titles: impl Iterator<Item = &'t str>) -> Vec<(&'t str, Vec<u32>)> {
    titles
        .map(|title| (title, season_number_tokens(title)))
        .collect()
}

/// The numbers a title carries, however they are written: digit runs anywhere
/// in a token (`s4`, `4th`, `season 2`), ordinal words, and roman numerals.
///
/// Two cour titles that disagree here name different cours no matter how few
/// characters separate them, which is exactly the case fuzzy matching would
/// otherwise get wrong.
fn season_number_tokens(title: &str) -> Vec<u32> {
    let mut numbers = Vec::new();
    for token in title.split_whitespace() {
        let mut digits = String::new();
        let mut saw_digit = false;
        for character in token.chars() {
            if character.is_ascii_digit() {
                digits.push(character);
                saw_digit = true;
            } else if !digits.is_empty() {
                if let Ok(number) = digits.parse::<u32>() {
                    numbers.push(number);
                }
                digits.clear();
            }
        }
        if !digits.is_empty()
            && let Ok(number) = digits.parse::<u32>()
        {
            numbers.push(number);
        }
        if !saw_digit && let Some(number) = written_number(token) {
            numbers.push(number);
        }
    }
    numbers.sort_unstable();
    numbers
}

fn written_number(token: &str) -> Option<u32> {
    match token {
        "first" | "i" => Some(1),
        "second" | "ii" => Some(2),
        "third" | "iii" => Some(3),
        "fourth" | "iv" => Some(4),
        "fifth" | "v" => Some(5),
        "sixth" | "vi" => Some(6),
        "seventh" | "vii" => Some(7),
        "eighth" | "viii" => Some(8),
        "ninth" | "ix" => Some(9),
        "tenth" | "x" => Some(10),
        _ => None,
    }
}

fn absolute_candidate(input: &NumberingInput<'_>) -> Option<NumberingCandidate> {
    let absolutes = parsed_absolute_numbers(input.parsed);
    if absolutes.is_empty() {
        return None;
    }
    if !input.parsed.absolute_episode_numbers.is_empty()
        && absolutes.len() != input.parsed.absolute_episode_numbers.len()
    {
        return None;
    }
    // A range is an all-or-nothing claim. Retaining only the endpoints found
    // in the catalog used to turn `55..56` into a valid one-episode mapping
    // when 56 was absent, which then made a partial cour look complete.
    let scale = AbsoluteScale::for_catalog(input.episodes);
    let matches = absolutes
        .iter()
        .map(|absolute| {
            let matches = input
                .episodes
                .iter()
                .filter(|episode| scale.episode_absolute(episode) == Some(*absolute))
                .collect::<Vec<_>>();
            match matches.as_slice() {
                [episode] => Some(*episode),
                _ => None,
            }
        })
        .collect::<Option<Vec<_>>>()?;
    let (season, episode_numbers, episode_ids) = single_season_projection(&matches)?;
    Some(NumberingCandidate {
        kind: NumberingCandidateKind::Absolute,
        season,
        episode_numbers,
        episode_ids,
        explanation: format!(
            "absolute numbering{}",
            format_episode_list(&absolutes).replace('E', " ")
        ),
    })
}

fn map_community_episodes(
    input: &NumberingInput<'_>,
    community_season: &AnimeCommunitySeason,
    community_numbers: &[u32],
    kind: NumberingCandidateKind,
    reason: &str,
) -> Option<NumberingCandidate> {
    let mut mapped = Vec::new();
    for number in community_numbers {
        let community_episode = i32::try_from(*number).ok()?;
        let (tvdb_season, tvdb_episode) =
            community_season.tvdb_for_community_episode(community_episode)?;
        mapped.push((
            u32::try_from(tvdb_season).ok()?,
            u32::try_from(tvdb_episode).ok()?,
        ));
    }
    let season = mapped.first()?.0;
    if mapped
        .iter()
        .any(|(mapped_season, _)| *mapped_season != season)
    {
        // A release that would straddle two TVDB seasons is not translated.
        return None;
    }
    let episode_numbers = mapped
        .iter()
        .map(|(_, episode)| *episode)
        .collect::<Vec<_>>();
    let episode_ids = catalog_episode_ids(input.episodes, season, &episode_numbers)?;
    Some(NumberingCandidate {
        kind,
        season,
        episode_numbers: sorted(&episode_numbers),
        episode_ids,
        explanation: format!(
            "{reason}{} maps to S{season:02}{}",
            format_episode_list(community_numbers),
            format_episode_list(&episode_numbers)
        ),
    })
}

/// Pick between the interpretations that survived.
///
/// Rank decides first, so a title-anchored reading beats a community one, which
/// beats the literal one, which beats a bare absolute. Interpretations that
/// land on exactly the same catalog episodes are the same answer arrived at
/// twice and collapse into the strongest of them. What is left at the top rank,
/// if it is more than one distinct set of episodes, is a genuine ambiguity —
/// unless a reference date settles it.
fn select(
    mut candidates: Vec<NumberingCandidate>,
    official: Option<&NumberingCandidate>,
    input: &NumberingInput<'_>,
) -> NumberingResolution {
    candidates.retain(|candidate| !candidate.episode_ids.is_empty());
    if candidates.is_empty() {
        return NumberingResolution::Unchanged;
    }

    // Collapse duplicates: keep the strongest reading of each episode set.
    candidates.sort_by(|left, right| {
        right
            .kind
            .cmp(&left.kind)
            .then_with(|| left.key().cmp(&right.key()))
    });
    let mut seen_keys: Vec<Vec<String>> = Vec::new();
    candidates.retain(|candidate| {
        let key = candidate.key();
        if seen_keys.contains(&key) {
            return false;
        }
        seen_keys.push(key);
        true
    });

    let best_kind = candidates
        .iter()
        .map(|candidate| candidate.kind)
        .max()
        .expect("non-empty candidates");
    let mut top = candidates
        .into_iter()
        .filter(|candidate| candidate.kind == best_kind)
        .collect::<Vec<_>>();

    if top.len() > 1
        && let Some(reference_date) = input.reference_date
    {
        let near = top
            .iter()
            .filter(|candidate| candidate_airs_near(candidate, input.episodes, reference_date))
            .cloned()
            .collect::<Vec<_>>();
        if near.len() == 1 {
            top = near;
        }
    }

    // Several community readings left standing against a valid literal one
    // are only a genuine ambiguity among the ones that are corroborated. A
    // reading that agrees with the literal one stays; an uncorroborated one is
    // dropped, and if nothing is left the literal reading stands.
    // Where doubt is an ambiguity, several readings at the top stay one.
    if top.len() > 1
        && best_kind == NumberingCandidateKind::Community
        && !input.uncorroborated_is_ambiguous
        && let Some(official) = official
    {
        top.retain(|candidate| {
            official.key() == candidate.key()
                || bridge_reading_is_corroborated(input, candidate, Some(official))
        });
    }

    match top.len() {
        0 => NumberingResolution::Unchanged,
        1 => {
            let candidate = top.into_iter().next().expect("one candidate");
            // Either the literal reading won outright, or a community reading
            // agrees with it episode for episode. Both mean nothing downstream
            // needs to change, which is what keeps a bridge whose seasons
            // coincide with TVDB's completely inert.
            if candidate.kind == NumberingCandidateKind::Official
                || official.is_some_and(|official| official.key() == candidate.key())
            {
                NumberingResolution::Unchanged
            } else if matches!(
                candidate.kind,
                NumberingCandidateKind::Alternate | NumberingCandidateKind::Community
            ) && !bridge_reading_is_corroborated(input, &candidate, official)
            {
                // A TVDB alternate order is a plausible reading of the release,
                // not a demonstrated one: the same `S01E27` is a perfectly good
                // literal reading too, and most releases of an ordinary series
                // carry nothing that tells the two apart.
                //
                // The same holds for a community season index that is also a
                // real TVDB season: `S03E05` is community season 3 episode 5,
                // but it is just as much the literal S03E05 the catalog holds,
                // and on a series whose cours split TVDB seasons the two land
                // in different seasons.
                //
                // `Unchanged` — the literal reading — is the only safe answer
                // here. `Ambiguous` is a veto downstream (RSS and pending
                // reject the release, the import lane holds it, manual import
                // blanks its suggestions, the scanner flags the file), so
                // answering it on an uncorroborated guess would hold or reject
                // ordinary official-numbered releases for every series whose
                // TVDB dvd/alternate order happens to differ — which is most of
                // them. Unchanged leaves those releases behaving exactly as
                // they did before a bridge existed.
                //
                // A reference that asks for doubt to be an ambiguity gets
                // both readings back instead, unless its text names the
                // literal reading's episode and not this one's.
                match official {
                    Some(official)
                        if input.uncorroborated_is_ambiguous
                            && !(reading_is_named(input, official)
                                && !reading_is_named(input, &candidate)) =>
                    {
                        NumberingResolution::Ambiguous(vec![official.clone(), candidate])
                    }
                    _ => NumberingResolution::Unchanged,
                }
            } else {
                NumberingResolution::Resolved(candidate)
            }
        }
        _ => NumberingResolution::Ambiguous(top),
    }
}

/// Whether a bridge reading (an alternate-order or a community one) may
/// override the literal reading on its own.
///
/// These things license it, in the order they are cheapest to establish:
///
/// - the operator pinned this title to an alternate order
///   (`release_numbering`), which is a standing statement that its releases
///   are numbered that way;
/// - the literal reading lands on no catalog episode at all, so the bridge
///   reading is not competing with a valid answer — it is the only answer;
/// - the release names one of the episodes the bridge reading lands on, and
///   names none of the ones the literal reading lands on;
/// - for a community reading only: the lane has a reference date (the posted
///   date, a download's completion, a file's mtime), the community reading's
///   episode aired near it and the literal one did not. A current cour is
///   posted while it airs; a literal reading that aired years earlier is not
///   what a group posting this week means.
///
/// Anything else is a coin toss between two readings of the same digits, and
/// the caller keeps the literal reading rather than picking.
fn bridge_reading_is_corroborated(
    input: &NumberingInput<'_>,
    candidate: &NumberingCandidate,
    official: Option<&NumberingCandidate>,
) -> bool {
    if input.forced_alternate_numbering {
        return true;
    }
    let Some(official) = official else {
        return true;
    };
    if reading_is_named(input, candidate) && !reading_is_named(input, official) {
        return true;
    }
    candidate.kind == NumberingCandidateKind::Community
        && input.reference_date.is_some_and(|reference_date| {
            candidate_airs_near(candidate, input.episodes, reference_date)
                && !candidate_airs_near(official, input.episodes, reference_date)
        })
}

/// Whether the release's text names the title of an episode `candidate`
/// lands on.
fn reading_is_named(input: &NumberingInput<'_>, candidate: &NumberingCandidate) -> bool {
    candidate.episode_ids.iter().any(|episode_id| {
        input
            .episodes
            .iter()
            .find(|episode| &episode.id == episode_id)
            .and_then(|episode| episode.title.as_deref())
            .is_some_and(|name| release_text_names(input.parsed, name))
    })
}

/// Whether the release's own text carries an episode title, as a whole run of
/// words rather than an incidental substring.
fn release_text_names(parsed: &ParsedEpisodeMetadata, episode_title: &str) -> bool {
    parsed
        .raw
        .as_deref()
        .is_some_and(|raw| text_names(raw, episode_title))
}

/// Whether `text` carries `episode_title` as a whole run of words, compared
/// in the matching form release titles are compared in.
fn text_names(text: &str, episode_title: &str) -> bool {
    let needle = crate::app_usecase_rss::normalize_for_matching(episode_title);
    // Very short episode titles ("Two", "Home") collide with ordinary release
    // vocabulary, so they prove nothing.
    if needle.chars().count() < 5 {
        return false;
    }
    let haystack = crate::app_usecase_rss::normalize_for_matching(text);
    haystack == needle
        || haystack.starts_with(&format!("{needle} "))
        || haystack.ends_with(&format!(" {needle}"))
        || haystack.contains(&format!(" {needle} "))
}

/// What a reference's own name for an episode says about a catalog episode.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EpisodeNameEvidence {
    /// The two names are the same name, or one carries the other whole.
    Agrees,
    /// Both names say something, and they are different names.
    Disagrees,
    /// One name is missing or says only the episode's number.
    Silent,
}

/// Compare a reference's name for an episode with the catalog's title for
/// it. A name that is missing, or only a number ("Episode 5", "Part 2",
/// "Chapter 3", "5"), is [`EpisodeNameEvidence::Silent`]. Otherwise the two
/// agree when their matching forms are equal, or when one carries the other
/// as a whole run of words of at least five letters; any other pair
/// disagrees.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(crate) fn episode_name_evidence(
    reference: Option<&str>,
    catalog: Option<&str>,
) -> EpisodeNameEvidence {
    let specific = |name: Option<&str>| {
        name.map(crate::app_usecase_rss::normalize_for_matching)
            .filter(|form| !names_only_a_number(form))
    };
    let (Some(reference_form), Some(catalog_form)) = (specific(reference), specific(catalog))
    else {
        return EpisodeNameEvidence::Silent;
    };
    if reference_form == catalog_form
        || text_names(&reference_form, &catalog_form)
        || text_names(&catalog_form, &reference_form)
    {
        EpisodeNameEvidence::Agrees
    } else {
        EpisodeNameEvidence::Disagrees
    }
}

/// Whether a name in matching form is empty or says only a number: every
/// word is a number or one of the words that introduce one.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
fn names_only_a_number(form: &str) -> bool {
    const NUMBER_WORDS: [&str; 4] = ["episode", "ep", "chapter", "part"];
    form.split_whitespace()
        .all(|word| word.bytes().all(|byte| byte.is_ascii_digit()) || NUMBER_WORDS.contains(&word))
}

fn candidate_airs_near(
    candidate: &NumberingCandidate,
    episodes: &[Episode],
    reference_date: NaiveDate,
) -> bool {
    candidate.episode_ids.iter().any(|episode_id| {
        episodes
            .iter()
            .find(|episode| &episode.id == episode_id)
            .and_then(|episode| episode.air_date.as_deref())
            .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
            .is_some_and(|aired| {
                (aired - reference_date).num_days().abs() <= REFERENCE_DATE_WINDOW_DAYS
            })
    })
}

// ── catalog helpers ───────────────────────────────────────────────────────

/// Every requested episode number resolved inside one season, or `None` when
/// any of them is missing. A partial hit is not an interpretation: it would
/// silently drop half a multi-episode release.
fn catalog_episode_ids(
    episodes: &[Episode],
    season: u32,
    episode_numbers: &[u32],
) -> Option<Vec<String>> {
    if episode_numbers.is_empty() {
        return None;
    }
    let mut ids = Vec::with_capacity(episode_numbers.len());
    for number in sorted(episode_numbers) {
        let found = episodes.iter().find(|episode| {
            parse_u32(episode.season_number.as_deref()) == Some(season)
                && parse_u32(episode.episode_number.as_deref()) == Some(number)
        })?;
        ids.push(found.id.clone());
    }
    Some(ids)
}

fn single_season_projection(matches: &[&Episode]) -> Option<(u32, Vec<u32>, Vec<String>)> {
    if matches.is_empty() {
        return None;
    }
    let season = parse_u32(matches.first()?.season_number.as_deref())?;
    let mut numbered = Vec::with_capacity(matches.len());
    for episode in matches {
        if parse_u32(episode.season_number.as_deref()) != Some(season) {
            return None;
        }
        numbered.push((
            parse_u32(episode.episode_number.as_deref())?,
            episode.id.clone(),
        ));
    }
    numbered.sort_by_key(|(number, _)| *number);
    Some((
        season,
        numbered.iter().map(|(number, _)| *number).collect(),
        numbered.into_iter().map(|(_, id)| id).collect(),
    ))
}

/// Whether the bridge's season starts may place an absolute-only release.
///
/// On the raw scale only a catalog with no absolute numbers at all defers to
/// the bridge, exactly as before the contiguous scale existed. SMG numbers the
/// contiguous scale episode by episode and leaves a trailing episode it cannot
/// number yet empty, so a contiguous catalog defers for the numbers it does not
/// carry; the ones it carries are answered by the catalog itself.
///
/// Deferring helps only inside a community season whose anchor episode SMG
/// *has* numbered and whose range is still open: SMG reads a season's
/// contiguous start off its anchor's own contiguous number, so a season whose
/// anchor is itself unplaced carries no contiguous start and the release stays
/// unplaced rather than being filed by a raw number.
fn absolute_start_applies(episodes: &[Episode], scale: AbsoluteScale, absolutes: &[u32]) -> bool {
    match scale {
        AbsoluteScale::Raw => !episodes.iter().any(|episode| {
            scale
                .episode_absolute(episode)
                .is_some_and(|value| value > 0)
        }),
        AbsoluteScale::Contiguous => !absolutes.iter().all(|absolute| {
            episodes
                .iter()
                .any(|episode| scale.episode_absolute(episode) == Some(*absolute))
        }),
    }
}

fn parsed_absolute_numbers(parsed: &ParsedEpisodeMetadata) -> Vec<u32> {
    if !parsed.absolute_episode_numbers.is_empty() {
        return sorted(&parsed.absolute_episode_numbers);
    }
    parsed.absolute_episode.into_iter().collect()
}

fn normalized_parsed_titles(variants: &[String]) -> Vec<String> {
    let mut titles = Vec::new();
    for variant in variants {
        let normalized = crate::app_usecase_rss::normalize_for_matching(variant);
        if !normalized.is_empty() && !titles.contains(&normalized) {
            titles.push(normalized);
        }
    }
    titles
}

fn parse_u32(value: Option<&str>) -> Option<u32> {
    value.and_then(|value| value.trim().parse::<u32>().ok())
}

fn sorted(values: &[u32]) -> Vec<u32> {
    let mut values = values.to_vec();
    values.sort_unstable();
    values.dedup();
    values
}

fn format_episode_list(numbers: &[u32]) -> String {
    sorted(numbers)
        .iter()
        .map(|number| format!("E{number:02}"))
        .collect::<String>()
}

// ── lane entry point ──────────────────────────────────────────────────────

/// Whether the operator pinned this title's releases to an alternate order.
pub(crate) fn title_forces_alternate_numbering(title: &Title) -> bool {
    scryer_domain::ReleaseNumbering::from_title_tags(&title.tags)
        .forced_season_type()
        .is_some()
}

/// Whether the title's current `release_numbering` setting may read a stored
/// bridge. The row is rebuilt when the setting changes, but a reader must never
/// trust a bridge from another order in the meantime: a title switched to `dvd`
/// would otherwise read its old alternate bridge as though it were the DVD one,
/// and a title switched to `official` would still translate releases.
pub(crate) fn title_admits_bridge(title: &Title, bridge: &AnimeNumberingBridge) -> bool {
    scryer_domain::ReleaseNumbering::from_title_tags(&title.tags)
        .admits_bridge_source(bridge.source)
}

/// Rewrite a parsed release into the catalog's own numbering, in place.
///
/// This is the single door every lane goes through. It answers `Unchanged` for
/// a title with no stored bridge, a release the bridge has nothing to say
/// about, and a release whose literal numbering was right all along — in each
/// of those cases `parsed` comes back untouched and the caller behaves exactly
/// as it does today. Presence of a bridge, not the title's facet, is the gate:
/// the store holds a row only for a title whose upstream numbering actually
/// disagrees with the catalog's.
///
/// When a community reading wins, the parse is rewritten to the TVDB season and
/// episode numbers it resolves to, so coverage resolution, the numbering veto
/// and episode routing all read the translated numbering without any of them
/// needing to know the bridge exists.
pub(crate) fn translate_release_numbering(
    bridge: Option<&AnimeNumberingBridge>,
    title: &Title,
    episodes: &[Episode],
    parsed: &mut crate::ParsedReleaseMetadata,
    reference_date: Option<NaiveDate>,
) -> NumberingResolution {
    let Some(bridge) = bridge.filter(|bridge| title_admits_bridge(title, bridge)) else {
        return NumberingResolution::Unchanged;
    };
    if parsed
        .parse_hints
        .iter()
        .any(|hint| hint == "identity:unresolved_pack_scope")
    {
        return NumberingResolution::UnresolvedPack;
    }
    if parsed.episode.is_none() {
        return NumberingResolution::Unchanged;
    }

    let variants = if parsed.normalized_title_variants.is_empty() {
        vec![parsed.normalized_title.clone()]
    } else {
        parsed.normalized_title_variants.clone()
    };
    let resolution = {
        let Some(parsed_episode) = parsed.episode.as_mut() else {
            return NumberingResolution::Unchanged;
        };
        translate_parsed_episode_numbering(
            bridge,
            title,
            episodes,
            parsed_episode,
            &variants,
            reference_date,
        )
    };
    if matches!(&resolution, NumberingResolution::UnresolvedPack)
        && !parsed
            .parse_hints
            .iter()
            .any(|hint| hint == "identity:unresolved_pack_scope")
    {
        parsed
            .parse_hints
            .push("identity:unresolved_pack_scope".to_string());
        let decision =
            crate::acquisition_release_search::ReleaseAutoDecisionCode::NumberingPackUnresolved;
        tracing::info!(
            title_id = %title.id,
            release_title = %parsed.raw_title,
            bridge_source = ?bridge.source,
            decision_code = decision.as_str(),
            "{}", decision.summary()
        );
    }
    resolution
}

/// The same translation against a bare episode parse, for the import lane —
/// which resolves identity from an episode metadata block (a file stem's or a
/// release name's) rather than from a whole parsed release.
///
/// The facet gate lives in the caller here: import resolves the bridge from
/// the title first and only reaches this function for an anime title that has
/// one.
pub(crate) fn translate_parsed_episode_numbering(
    bridge: &AnimeNumberingBridge,
    title: &Title,
    episodes: &[Episode],
    parsed: &mut ParsedEpisodeMetadata,
    parsed_title_variants: &[String],
    reference_date: Option<NaiveDate>,
) -> NumberingResolution {
    if !title_admits_bridge(title, bridge) {
        return NumberingResolution::Unchanged;
    }
    let resolution = resolve_numbering(&NumberingInput {
        bridge,
        title,
        episodes,
        parsed,
        parsed_title_variants,
        reference_date,
        forced_alternate_numbering: title_forces_alternate_numbering(title),
        uncorroborated_is_ambiguous: false,
    });

    match &resolution {
        NumberingResolution::Resolved(candidate) => {
            apply_resolved_catalog_coordinates(parsed, candidate, episodes);
        }
        NumberingResolution::Unchanged
        | NumberingResolution::Ambiguous(_)
        | NumberingResolution::UnresolvedPack => {}
    }
    resolution
}

/// Project a resolved catalog interpretation onto the parser fields every
/// downstream admission check reads. Absolute coordinates are trustworthy only
/// when every resolved catalog episode supplies one positive, distinct value;
/// the parser's raw evidence remains untouched.
///
/// The stamped absolute is the catalog episode's *raw* `absolute_number`, never
/// its contiguous one: matching reads the title's `AbsoluteScale`, but every
/// renderer (import, rename, manual-import labels) writes the raw number, so
/// the parse path of an import must hand them the same value the catalog path
/// and a later rename would. Coverage and the numbering veto read the catalog
/// season and episode numbers a resolved parse always carries before any
/// absolute. The pack planner's season/episode-versus-absolute companion check
/// reads a companion on the raw scale only when this stamp produced it, so a
/// contiguous-scaled title does not see its own stamp as a different episode;
/// a literal parsed companion is still read on the title's scale.
fn apply_resolved_catalog_coordinates(
    parsed: &mut ParsedEpisodeMetadata,
    candidate: &NumberingCandidate,
    episodes: &[Episode],
) {
    let converted_whole_pack = is_whole_pack(parsed) && !parse_is_translatable(parsed);
    parsed.season = Some(candidate.season);
    parsed.season_numbers = vec![candidate.season];
    parsed.episode_numbers = sorted(&candidate.episode_numbers);
    // Resolved identities vouch only for these exact catalog coordinates.
    parsed.full_season = false;
    parsed.is_partial_season = false;
    parsed.is_multi_season = false;
    parsed.is_series_pack = false;
    parsed.season_part = None;
    if converted_whole_pack {
        // Explicit episode bounds keep their parser release-type conventions.
        parsed.release_type = if parsed.episode_numbers.len() > 1 {
            ParsedEpisodeReleaseType::RangePack
        } else {
            ParsedEpisodeReleaseType::SingleEpisode
        };
    }

    let absolute_numbers = candidate
        .episode_ids
        .iter()
        .zip(&parsed.episode_numbers)
        .map(|(episode_id, expected_number)| {
            let episode = episodes.iter().find(|episode| episode.id == *episode_id)?;
            (parse_u32(episode.season_number.as_deref()) == Some(candidate.season)
                && parse_u32(episode.episode_number.as_deref()) == Some(*expected_number))
            .then(|| parse_u32(episode.absolute_number.as_deref()))?
            .filter(|absolute| *absolute > 0)
        })
        .collect::<Option<Vec<_>>>()
        .filter(|numbers| {
            candidate.episode_ids.len() == parsed.episode_numbers.len()
                && sorted(numbers).len() == numbers.len()
        })
        .map(|numbers| sorted(&numbers));

    match absolute_numbers {
        Some(numbers) => {
            parsed.absolute_episode = numbers.first().copied();
            parsed.absolute_episode_numbers = numbers;
        }
        None => {
            parsed.absolute_episode = None;
            parsed.absolute_episode_numbers.clear();
        }
    }
    parsed.special_absolute_episode_numbers.clear();
}

// ── search-side translation (phase 3) ─────────────────────────────────────

/// The community (season, episode) a wanted TVDB episode is known as, plus the
/// community season's own preferred title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CommunityCoordinates {
    /// The bridge entry covering the episode ([`AnimeCommunitySeason::index`]).
    /// A position in the bridge, not a season number.
    pub(crate) entry_index: i32,
    /// The season number release groups post the entry under, or `None` when
    /// nothing settles it or the pair it makes is a different real episode of
    /// the title. See [`AnimeNumberingBridge::community_season_number`].
    pub(crate) season: Option<i32>,
    pub(crate) episode: i32,
    pub(crate) season_title: Option<String>,
    /// The community season's own AniDB entry, when the bridge knows it.
    pub(crate) anidb_id: Option<i64>,
}

/// Translate a wanted TVDB episode into the community numbering release groups
/// use. `None` when no community season covers it.
///
/// `catalog_episodes` is the title's catalog, when the caller has it. A
/// community (season, episode) that names a different real episode of the
/// title is dropped from the coordinates: asking for it, or admitting results
/// labelled with it, would fetch that other episode. The real episodes are the
/// catalog's together with every TVDB episode the bridge's own ranges span, so
/// a caller without the catalog still has the bridge as the oracle. Only an
/// anime community bridge is checked: a TVDB alternate or DVD order the
/// operator pinned is how the releases are numbered, and that order overlaps
/// the official one by construction.
pub(crate) fn community_coordinates_for_tvdb_episode(
    bridge: &AnimeNumberingBridge,
    tvdb_season: i32,
    tvdb_episode: i32,
    catalog_episodes: Option<&[Episode]>,
) -> Option<CommunityCoordinates> {
    let (season, community_episode) =
        bridge.community_season_for_tvdb_episode(tvdb_season, tvdb_episode)?;
    let community_season = bridge.community_season_number(season).filter(|&number| {
        bridge.source.is_tvdb_alternate_order()
            || (number, community_episode) == (tvdb_season, tvdb_episode)
            || !names_a_real_episode(bridge, catalog_episodes, number, community_episode)
    });
    Some(CommunityCoordinates {
        entry_index: season.index,
        season: community_season,
        episode: community_episode,
        season_title: season
            .titles
            .first()
            .map(|title| title.trim().to_string())
            .filter(|title| !title.is_empty()),
        anidb_id: season.anidb_id.filter(|id| *id > 0),
    })
}

/// Whether `(season, episode)` is a real episode of the title: one the catalog
/// carries, or one inside a TVDB span of the bridge's ranges.
fn names_a_real_episode(
    bridge: &AnimeNumberingBridge,
    catalog_episodes: Option<&[Episode]>,
    season: i32,
    episode: i32,
) -> bool {
    let in_catalog = catalog_episodes.is_some_and(|episodes| {
        episodes.iter().any(|candidate| {
            parse_catalog_number(candidate.season_number.as_deref()) == Some(season)
                && parse_catalog_number(candidate.episode_number.as_deref()) == Some(episode)
        })
    });
    in_catalog
        || bridge
            .seasons
            .iter()
            .flat_map(|entry| &entry.ranges)
            .any(|range| {
                range.tvdb_season == season
                    && episode >= range.tvdb_episode_start
                    && range.tvdb_episode_end.is_none_or(|end| episode <= end)
            })
}

fn parse_catalog_number(value: Option<&str>) -> Option<i32> {
    value.and_then(|value| value.trim().parse::<i32>().ok())
}

/// Reads a single-episode anime name that carries only an absolute number
/// by the series' per-season scene name it writes: `<season-2 name> - 05`
/// is catalog (2, 5) when the catalog holds that episode. `scene_names` are
/// the series' [`crate::acquisition::match_facts::scene_season_names`]; the
/// longest one whose letters and digits occur in the release name's letters
/// and digits wins. Returns whether the name was read that way, in which case
/// no bridge translation applies.
pub(crate) fn apply_scene_season_name(
    title: &Title,
    episodes: &[Episode],
    scene_names: &[(String, u32)],
    parsed: &mut crate::ParsedReleaseMetadata,
) -> bool {
    if title.facet != scryer_domain::MediaFacet::Anime || scene_names.is_empty() {
        return false;
    }
    let Some(episode) = parsed.episode.as_ref() else {
        return false;
    };
    let absolute = match (
        episode.absolute_episode,
        episode.absolute_episode_numbers.as_slice(),
    ) {
        (Some(number), []) => number,
        (Some(number), [only]) if *only == number => number,
        (None, [only]) => *only,
        _ => return false,
    };
    if !episode.episode_numbers.is_empty()
        || episode.full_season
        || episode.is_multi_season
        || episode.is_series_pack
        || episode.release_type != crate::release_parser::ParsedEpisodeReleaseType::SingleEpisode
        || episode.season.is_some_and(|season| season > 1)
    {
        return false;
    }
    let release: String = crate::title_matching::canonical_lookup_key(&parsed.raw_title)
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect();
    let Some((_, season)) = scene_names
        .iter()
        .filter(|(name, _)| release.contains(name.as_str()))
        .max_by_key(|(name, _)| name.chars().count())
    else {
        return false;
    };
    let (season_text, episode_text) = (season.to_string(), absolute.to_string());
    let held = episodes.iter().any(|candidate| {
        candidate.season_number.as_deref() == Some(season_text.as_str())
            && candidate.episode_number.as_deref() == Some(episode_text.as_str())
    });
    if !held {
        return false;
    }
    let Some(episode) = parsed.episode.as_mut() else {
        return false;
    };
    episode.season = Some(*season);
    episode.season_numbers = vec![*season];
    episode.episode_numbers = vec![absolute];
    episode.absolute_episode = None;
    episode.absolute_episode_numbers.clear();
    parsed
        .parse_hints
        .push("numbering:scene_season_name".to_string());
    true
}

#[cfg(test)]
#[path = "anime_numbering_tests.rs"]
mod anime_numbering_tests;
