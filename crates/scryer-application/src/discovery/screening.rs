//! What a rail leaves out whatever its order: titles rated too low, titles
//! that are not out yet, and other versions of what the library holds.
//!
//! Only stored, typed facts decide. A fact that is not stored never counts
//! against a title.

use super::*;
use chrono::Datelike;

/// A rating as a score out of ten, or `None` when it says nothing.
fn known_rating(rating: Option<f64>) -> Option<f64> {
    rating
        .filter(|rating| rating.is_finite() && *rating > 0.0)
        .map(|rating| if rating <= 1.0 { rating * 10.0 } else { rating })
}

/// The rating a card shows, out of ten: its own, else its best provider's.
pub(super) fn discovery_item_shown_rating(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> Option<f64> {
    known_rating(item.rating).or_else(|| {
        known_rating(discovery_home_item_best_external_rating_score(
            item,
            candidates_by_id,
        ))
    })
}

/// The stored release states of `item`.
pub(super) fn discovery_item_release_states(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> Vec<DiscoveryReleaseState> {
    match candidates_by_id.get(&item.id) {
        Some(candidate) => candidate.release_states.clone(),
        None => item
            .status_tags
            .iter()
            .filter_map(|tag| DiscoveryReleaseState::from_wire(tag))
            .collect(),
    }
}

/// Whether `item` is known not to be out yet: dated to a later year, or said
/// to be upcoming with no source saying it is out.
pub(super) fn discovery_item_is_unreleased(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    now: DateTime<Utc>,
) -> bool {
    if item.year.is_some_and(|year| year > now.year()) {
        return true;
    }
    let states = discovery_item_release_states(item, candidates_by_id);
    !states.is_empty()
        && states.iter().all(|state| match state {
            DiscoveryReleaseState::Upcoming => true,
            DiscoveryReleaseState::Continuing
            | DiscoveryReleaseState::Ended
            | DiscoveryReleaseState::Released => false,
        })
}

/// Whether `item` is another version of a library title it matched: another
/// adaptation or a remake of it, or a recap or compilation.
///
/// An `Alternative` relation alone does not say so: it also covers a story that
/// only shares the library title's setting.
pub(super) fn discovery_item_is_other_version(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> bool {
    let names_a_version = |kind: DiscoveryRelationKind| match kind {
        DiscoveryRelationKind::Adaptation => true,
        DiscoveryRelationKind::Alternative
        | DiscoveryRelationKind::Collection
        | DiscoveryRelationKind::Franchise
        | DiscoveryRelationKind::Sequel
        | DiscoveryRelationKind::Prequel
        | DiscoveryRelationKind::SideStory
        | DiscoveryRelationKind::SpinOff
        | DiscoveryRelationKind::SharedUniverse
        | DiscoveryRelationKind::Unknown => false,
    };
    let related_as_a_version = match candidates_by_id.get(&item.id) {
        Some(candidate) => candidate
            .relation_kinds
            .iter()
            .copied()
            .any(names_a_version),
        None => item
            .relation_types
            .iter()
            .map(|value| DiscoveryRelationKind::from_wire(value))
            .any(names_a_version),
    };
    related_as_a_version
        || discovery_item_relation_subtypes(item, candidates_by_id)
            .iter()
            .any(|subtype| match subtype {
                DiscoveryRelationSubtype::AlternativeVersion
                | DiscoveryRelationSubtype::Summary => true,
                DiscoveryRelationSubtype::SharedTmdbCollection(_)
                | DiscoveryRelationSubtype::Unknown => false,
            })
}

/// What Top Rated lets in: a title that is out and has a rating. A score given
/// before release measures anticipation.
#[derive(Clone, Copy, Debug)]
pub(super) struct DiscoveryTopRatedAdmission {
    /// Also holds titles to [`DISCOVERY_RAIL_RATING_FLOOR`].
    pub(super) rating_floor: bool,
    pub(super) now: DateTime<Utc>,
}

impl DiscoveryTopRatedAdmission {
    /// The rating is the one Top Rated orders by: the best provider's, else
    /// the title's own.
    pub(super) fn admits(
        &self,
        item: &DiscoveryItemRecord,
        candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    ) -> bool {
        known_rating(discovery_home_item_best_external_rating_score(
            item,
            candidates_by_id,
        ))
        .or_else(|| known_rating(item.rating))
        .is_some_and(|rating| !self.rating_floor || rating >= DISCOVERY_RAIL_RATING_FLOOR)
            && !discovery_item_is_unreleased(item, candidates_by_id, self.now)
    }
}

#[cfg(all(test, unit_test_group = "4"))]
#[path = "screening_tests.rs"]
mod tests;
