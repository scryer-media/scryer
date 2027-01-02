//! What the public rails leave out before they are filled: titles that do not
//! belong under a rail's name.
//!
//! The charts behind these rails are ranked elsewhere. Only stored, typed facts
//! decide here, and a fact that is not stored never counts against a title.

use super::*;
use chrono::Datelike;

/// A popular or new rail leaves out a title whose rating is known and below
/// this, out of ten. Lower than a personalized rail's floor: a chart shows what
/// people watch, not what they should.
const DISCOVERY_PUBLIC_RATING_FLOOR: f64 = 5.0;

/// The question a public rail's name answers, as far as it can be checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DiscoveryPublicRailKind {
    /// What many people watch now.
    Popular,
    /// What has long been popular.
    Standing,
    /// What came out lately.
    New,
    /// Anime with episodes airing now.
    AiringAnime,
    /// Anime still to come.
    AnticipatedAnime,
    /// Upcoming, hand-picked and unknown sections, taken as they come.
    Unscreened,
}

impl DiscoveryPublicRailKind {
    /// `anime_this_week` says whether the run has the rail the anime fans'
    /// chart is folded into.
    fn from_section_type(section_type: &str, anime_this_week: bool) -> Self {
        match section_type.trim().to_ascii_uppercase().as_str() {
            "TRENDING_NOW" | "POPULAR_RIGHT_NOW" | "POPULAR_MOVIES" | "POPULAR_SERIES" => {
                Self::Popular
            }
            "EVERGREEN_POPULAR" | "ANIME_SEASON_STANDOUTS" => Self::Standing,
            "NEW_ON_STREAMING" | "NEW_ON_PHYSICAL" => Self::New,
            DISCOVERY_ANIME_THIS_WEEK_TYPE => Self::AiringAnime,
            "POPULAR_WITH_ANIME_FANS" if anime_this_week => Self::AiringAnime,
            "POPULAR_WITH_ANIME_FANS" => Self::Standing,
            "MOST_ANTICIPATED_ANIME" | "UPCOMING_NEXT_SEASON" => Self::AnticipatedAnime,
            _ => Self::Unscreened,
        }
    }
}

const DISCOVERY_ANIME_THIS_WEEK_TYPE: &str = "ANIME_THIS_WEEK";

/// `sections` without the titles their names rule out. A section left empty is
/// dropped. Runs before a rail is filled, so what it takes out is replaced by
/// the section's next titles.
pub(super) fn screen_discovery_public_sections(
    sections: Vec<DiscoverySectionResult>,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    rating_floor: bool,
    now: DateTime<Utc>,
) -> Vec<DiscoverySectionResult> {
    let anime_this_week = sections.iter().any(|section| {
        section
            .section_type
            .trim()
            .eq_ignore_ascii_case(DISCOVERY_ANIME_THIS_WEEK_TYPE)
    });
    sections
        .into_iter()
        .filter_map(|mut section| {
            let kind =
                DiscoveryPublicRailKind::from_section_type(&section.section_type, anime_this_week);
            let before = section.items.len();
            section.items.retain(|item| {
                discovery_public_rail_keeps(kind, item, candidates_by_id, rating_floor, now)
            });
            section.total_count -= (before - section.items.len()) as i64;
            (!section.items.is_empty()).then_some(section)
        })
        .collect()
}

fn discovery_public_rail_keeps(
    kind: DiscoveryPublicRailKind,
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    rating_floor: bool,
    now: DateTime<Utc>,
) -> bool {
    let well_rated = || {
        !rating_floor
            || discovery_item_shown_rating(item, candidates_by_id)
                .is_none_or(|rating| rating >= DISCOVERY_PUBLIC_RATING_FLOOR)
    };
    match kind {
        DiscoveryPublicRailKind::Popular => {
            well_rated()
                && (!rating_floor || has_the_votes_of_a_hit(item, candidates_by_id, now))
                && !is_broadcast_programme(item, candidates_by_id)
        }
        DiscoveryPublicRailKind::Standing => {
            well_rated() && (!rating_floor || has_the_votes_of_a_hit(item, candidates_by_id, now))
        }
        // The stored date is the title's own year, so a restored classic is
        // told apart from a new film. Last year still counts: streaming and
        // disc follow the first release by months.
        DiscoveryPublicRailKind::New => {
            well_rated() && item.year.is_none_or(|year| year >= now.year() - 1)
        }
        DiscoveryPublicRailKind::AiringAnime => {
            well_rated() && !has_ended(item, candidates_by_id) && !is_film_of_a_past_year(item, now)
        }
        DiscoveryPublicRailKind::AnticipatedAnime => {
            !has_ended(item, candidates_by_id) && !is_film_of_a_past_year(item, now)
        }
        DiscoveryPublicRailKind::Unscreened => true,
    }
}

/// False only for a title whose ratings have had time to gather votes and did
/// not. No stored vote count, or no year, is not held against it.
fn has_the_votes_of_a_hit(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    now: DateTime<Utc>,
) -> bool {
    let votes = discovery_home_item_external_rating_vote_count(item, candidates_by_id);
    votes <= 0
        || votes >= DISCOVERY_CREDIBLE_RATING_MIN_VOTES
        || item.year.is_none_or(|year| year >= now.year())
}

/// Whether `item` is a talk show, news, a soap or reality television.
fn is_broadcast_programme(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> bool {
    match candidates_by_id.get(&item.id) {
        Some(candidate) => !candidate.programme_types.is_empty(),
        None => item
            .facet_terms
            .iter()
            .any(|term| DiscoveryProgrammeType::from_facet_term(term).is_some()),
    }
}

/// Whether a source says the series is over and none that it runs on.
fn has_ended(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> bool {
    let states = discovery_item_release_states(item, candidates_by_id);
    states.contains(&DiscoveryReleaseState::Ended)
        && !states.contains(&DiscoveryReleaseState::Continuing)
}

fn is_film_of_a_past_year(item: &DiscoveryItemRecord, now: DateTime<Utc>) -> bool {
    item.target_kind.trim().eq_ignore_ascii_case("movie")
        && item.year.is_some_and(|year| year < now.year())
}

#[cfg(all(test, unit_test_group = "4"))]
#[path = "public_rails_tests.rs"]
mod tests;
