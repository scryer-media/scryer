//! Which cards belong together: the films of one collection, or the titles
//! that continue the same library title.
//!
//! Only stored relations decide, never a title's text.

use super::*;
use std::borrow::Cow;

/// The most cards of one franchise a personalized rail shows. The rest stay in
/// the pool for the other rails and for the rail's own page.
pub(super) const DISCOVERY_RAIL_FRANCHISE_MAX_ITEMS: usize = 2;

/// What a card shares with the rest of its franchise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum DiscoveryFranchiseKey<'a> {
    TmdbCollection(&'a str),
    /// A library title the card is a sequel or prequel of. The gateway merges
    /// a card's relations over everything it matched, so this may also name a
    /// title the card is merely similar to.
    Continues(&'a str),
}

/// Every franchise `item` may belong to; empty for a title that stands alone.
pub(super) fn discovery_item_franchises<'a>(
    item: &'a DiscoveryItemRecord,
    candidates_by_id: &'a HashMap<String, DiscoveryHomeCandidate>,
) -> Vec<DiscoveryFranchiseKey<'a>> {
    let candidate = candidates_by_id.get(&item.id);
    let mut franchises = Vec::new();
    match candidate {
        Some(candidate) => franchises.extend(
            candidate
                .relation_subtypes
                .iter()
                .filter_map(DiscoveryRelationSubtype::shared_tmdb_collection)
                .map(DiscoveryFranchiseKey::TmdbCollection),
        ),
        None => franchises.extend(
            item.relation_subtypes
                .iter()
                .filter_map(|value| DiscoveryRelationSubtype::tmdb_collection_id(value))
                .map(DiscoveryFranchiseKey::TmdbCollection),
        ),
    }
    if franchises.is_empty()
        && let Some(id) = item
            .tmdb_collection_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
    {
        franchises.push(DiscoveryFranchiseKey::TmdbCollection(id));
    }
    let continues = |kind: DiscoveryRelationKind| match kind {
        DiscoveryRelationKind::Sequel | DiscoveryRelationKind::Prequel => true,
        DiscoveryRelationKind::Collection
        | DiscoveryRelationKind::Franchise
        | DiscoveryRelationKind::SideStory
        | DiscoveryRelationKind::SpinOff
        | DiscoveryRelationKind::Adaptation
        | DiscoveryRelationKind::SharedUniverse
        | DiscoveryRelationKind::Alternative
        | DiscoveryRelationKind::Unknown => false,
    };
    let continues_a_match = match candidate {
        Some(candidate) => candidate.relation_kinds.iter().copied().any(continues),
        None => item
            .relation_types
            .iter()
            .map(|value| DiscoveryRelationKind::from_wire(value))
            .any(continues),
    };
    if continues_a_match {
        let subject_keys = match candidate {
            Some(candidate) if item.matched_subject_keys.is_empty() => {
                &candidate.matched_subject_keys
            }
            _ => &item.matched_subject_keys,
        };
        franchises.extend(
            subject_keys
                .iter()
                .map(|key| DiscoveryFranchiseKey::Continues(key)),
        );
    }
    franchises
}

/// How the gateway related `item` to what it matched, in detail.
pub(super) fn discovery_item_relation_subtypes<'a>(
    item: &DiscoveryItemRecord,
    candidates_by_id: &'a HashMap<String, DiscoveryHomeCandidate>,
) -> Cow<'a, [DiscoveryRelationSubtype]> {
    match candidates_by_id.get(&item.id) {
        Some(candidate) => Cow::Borrowed(&candidate.relation_subtypes),
        None => item
            .relation_subtypes
            .iter()
            .map(|value| DiscoveryRelationSubtype::from_wire(value))
            .collect(),
    }
}

/// Whether `item` shares a movie collection with a library title it matched.
/// The item's own collection id is no proof: it says which collection the film
/// is in, not that the library holds another one of it.
pub(super) fn discovery_item_shares_collection(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> bool {
    discovery_item_relation_subtypes(item, candidates_by_id)
        .iter()
        .any(|subtype| subtype.shared_tmdb_collection().is_some())
}

#[cfg(test)]
#[path = "franchise_tests.rs"]
mod tests;
