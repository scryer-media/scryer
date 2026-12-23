use super::super::tests::{affinity_profile, affinity_test_item, library_mix};
use super::*;

/// `count` live-action films in score order, changed by `with`.
fn films(
    prefix: &str,
    count: usize,
    best_score: usize,
    with: impl Fn(&mut DiscoveryItemRecord),
) -> Vec<DiscoveryItemRecord> {
    Vec::from_fn(count, |index| {
        let mut item = affinity_test_item(
            &format!("{prefix}-{index}"),
            "movie",
            &["canonical:genre:crime"],
        );
        item.recommendation_score = Some((best_score - index) as f64);
        with(&mut item);
        item
    })
}

fn same_collection(item: &mut DiscoveryItemRecord) {
    item.relation_types = vec!["collection".to_string()];
    item.relation_subtypes = vec!["collection:tmdb:500".to_string()];
}

fn with_context<T>(
    items: &[DiscoveryItemRecord],
    limit: usize,
    compose: impl FnOnce(&DiscoveryRailContext<'_>, &DiscoveryLibraryAffinityProfile) -> T,
) -> T {
    let profile = affinity_profile(&[], &[], library_mix(60, 0, 0));
    let candidates_by_id = HashMap::new();
    let viewer = DiscoveryViewerTaste::default();
    let context = DiscoveryRailContext::new(
        &candidates_by_id,
        DiscoveryRailCompositionSettings::default(),
        &profile,
        items,
        limit,
        &viewer,
    );
    compose(&context, &profile)
}

fn for_you(items: Vec<DiscoveryItemRecord>, limit: usize) -> Vec<String> {
    let visible = discovery_home_visible_items(&items, true);
    let mut sections = with_context(&items, limit, |context, profile| {
        personalized_section_results_in_context(visible, &[], profile, context, &HashSet::new())
    });
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].section_type, "FOR_YOU");
    sections
        .remove(0)
        .items
        .into_iter()
        .map(|item| item.id)
        .collect()
}

fn ids(prefix: &str, indexes: impl IntoIterator<Item = usize>) -> Vec<String> {
    indexes
        .into_iter()
        .map(|index| format!("{prefix}-{index}"))
        .collect()
}

#[test]
fn a_rail_shows_two_films_of_a_collection_and_fills_with_others() {
    let mut items = films("series", 6, 100, same_collection);
    items.extend(films("other", 20, 50, |_| {}));
    assert_eq!(
        for_you(items, 10),
        [ids("series", 0..2), ids("other", 0..8)].concat()
    );
}

#[test]
fn a_rail_shows_two_titles_that_continue_the_same_library_title() {
    let continues = |relation: &'static str| {
        move |item: &mut DiscoveryItemRecord| {
            item.relation_types = vec![relation.to_string()];
            item.matched_subject_keys = vec!["tmdb:movie:1".to_string()];
        }
    };
    let mut items = films("sequel", 3, 100, continues("sequel"));
    items.extend(films("prequel", 3, 90, continues("prequel")));
    // Alike, found through the same title, and not of its franchise.
    items.extend(films("similar", 20, 50, continues("recommendation")));
    assert_eq!(
        for_you(items, 10),
        [ids("sequel", 0..2), ids("similar", 0..8)].concat()
    );
}

#[test]
fn a_page_lists_a_whole_franchise_and_puts_it_off_while_others_remain() {
    let mut items = films("series", 6, 100, same_collection);
    items.extend(films("other", 10, 50, |_| {}));
    let listed = with_context(&items.clone(), 10, |context, _| {
        compose_discovery_browse_items(
            items,
            context,
            DiscoveryRailMediumPolicy::ShareCapped,
            DiscoveryRailLead::MostRelevant,
            &HashSet::new(),
        )
    })
    .into_iter()
    .map(|item| item.id)
    .collect::<Vec<_>>();
    assert_eq!(
        listed,
        [
            ids("series", 0..2),
            ids("other", 0..8),
            ids("series", 2..6),
            ids("other", 8..10),
        ]
        .concat()
    );
}

#[test]
fn complete_the_collection_holds_only_what_shares_one_with_a_library_title() {
    let mut items = films("shared", 2, 100, same_collection);
    items.extend(films("own-id", 1, 90, |item| {
        item.tmdb_collection_id = Some("500".to_string());
        item.tmdb_collection_name = Some("Example Collection".to_string());
    }));
    items.extend(films("franchise", 1, 80, |item| {
        item.relation_types = vec!["franchise".to_string(), "collection".to_string()];
    }));
    items.extend(films("no-id", 1, 70, |item| {
        item.relation_subtypes = vec!["collection:tmdb:".to_string()];
    }));
    let section = complete_collection_section(
        &items,
        &HashMap::new(),
        true,
        25,
        &DiscoveryViewerTaste::default(),
    )
    .expect("two films share a collection");
    assert_eq!(section.total_count, 2);
    let mut listed = section
        .items
        .into_iter()
        .map(|item| item.id)
        .collect::<Vec<_>>();
    listed.sort();
    assert_eq!(listed, ids("shared", 0..2));
}

#[test]
fn a_lean_card_is_judged_by_its_candidate() {
    let item = films("lean", 1, 10, |_| {}).remove(0);
    let candidate = DiscoveryHomeCandidate {
        item: item.clone(),
        discovery_title_id: "title-1".to_string(),
        matched_subject_keys: vec!["tmdb:movie:1".to_string()],
        affinity_terms: Vec::new(),
        relation_kinds: vec![DiscoveryRelationKind::Sequel],
        relation_subtypes: vec![DiscoveryRelationSubtype::from_wire("collection:tmdb:500")],
        release_states: Vec::new(),
        programme_types: Vec::new(),
        has_hero_backdrop: false,
        rating_source_count: 0,
        best_external_rating: None,
        best_external_rating_votes: 0,
    };
    let candidates_by_id = HashMap::from([(item.id.clone(), candidate)]);
    assert!(discovery_item_shares_collection(&item, &candidates_by_id));
    assert!(!discovery_item_shares_collection(&item, &HashMap::new()));
    assert_eq!(
        discovery_item_franchises(&item, &candidates_by_id),
        [
            DiscoveryFranchiseKey::TmdbCollection("500"),
            DiscoveryFranchiseKey::Continues("tmdb:movie:1"),
        ]
    );
    assert!(discovery_item_franchises(&item, &HashMap::new()).is_empty());
}
