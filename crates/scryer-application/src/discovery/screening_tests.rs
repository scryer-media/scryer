use super::super::tests::{affinity_profile, affinity_test_item, library_mix};
use super::*;
use chrono::TimeZone;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("a valid instant")
}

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

fn ids(items: &[DiscoveryItemRecord]) -> Vec<String> {
    items.iter().map(|item| item.id.clone()).collect()
}

fn numbered(prefix: &str, count: usize) -> Vec<String> {
    (0..count)
        .map(|index| format!("{prefix}-{index}"))
        .collect()
}

/// The For You rail of `limit` titles over `items`, and what its page lists
/// with nothing claimed.
fn rail_and_page(
    items: &[DiscoveryItemRecord],
    limit: usize,
    settings: DiscoveryRailCompositionSettings,
) -> (Vec<String>, Vec<String>) {
    let profile = affinity_profile(&[], &[], library_mix(60, 0, 0));
    let candidates_by_id = HashMap::new();
    let viewer = DiscoveryViewerTaste::default();
    let context =
        DiscoveryRailContext::new(&candidates_by_id, settings, &profile, items, limit, &viewer);
    let rail = personalized_section_results_in_context(
        discovery_home_visible_items(items, true),
        &[],
        &profile,
        &context,
        &HashSet::new(),
    )
    .remove(0);
    let page = compose_discovery_browse_items(
        items.to_vec(),
        &context,
        DiscoveryRail::ForYou,
        &HashSet::new(),
    );
    (ids(&rail.items), ids(&page))
}

#[test]
fn a_rail_skips_known_low_ratings_and_still_fills() {
    let mut items = films("poor", 6, 100, |item| item.rating = Some(5.9));
    items.extend(films("fair", 6, 50, |item| item.rating = Some(6.0)));
    items.extend(films("unrated", 6, 20, |item| item.rating = None));

    let (rail, page) = rail_and_page(&items, 10, DiscoveryRailCompositionSettings::default());
    let mut expected = numbered("fair", 6);
    expected.extend(numbered("unrated", 6));
    assert_eq!(rail, expected[..10]);
    assert_eq!(page, expected);
}

#[test]
fn the_rating_floor_has_a_lever() {
    let mut items = films("poor", 6, 100, |item| item.rating = Some(5.9));
    items.extend(films("fair", 6, 50, |item| item.rating = Some(6.0)));

    let (rail, _) = rail_and_page(
        &items,
        10,
        DiscoveryRailCompositionSettings {
            rating_floor: false,
            ..DiscoveryRailCompositionSettings::default()
        },
    );
    assert_eq!(rail[..6], numbered("poor", 6));
}

#[test]
fn a_rating_is_read_out_of_ten_whatever_its_scale() {
    let mut item = films("scaled", 1, 1, |_| {}).remove(0);
    for (stored, shown) in [
        (Some(0.75), Some(7.5)),
        (Some(7.2), Some(7.2)),
        (Some(0.0), None),
        (Some(f64::NAN), None),
        (None, None),
    ] {
        item.rating = stored;
        assert_eq!(discovery_item_shown_rating(&item, &HashMap::new()), shown);
    }
}

#[test]
fn a_title_is_unreleased_only_when_nothing_says_it_is_out() {
    let mut item = films("dated", 1, 1, |_| {}).remove(0);
    for (year, tags, unreleased) in [
        (None, vec![], false),
        (Some(2026), vec![], false),
        (Some(2027), vec![], true),
        (Some(2027), vec!["available"], true),
        (Some(2026), vec!["upcoming"], true),
        (Some(2026), vec!["Filming / Post-Production"], true),
        (
            Some(2026),
            vec!["Filming / Post-Production", "Released"],
            false,
        ),
        (Some(2026), vec!["upcoming", "Continuing"], false),
        (Some(2020), vec!["Ended"], false),
        (Some(2020), vec!["something new"], false),
    ] {
        item.year = year;
        item.status_tags = tags.iter().map(ToString::to_string).collect();
        assert_eq!(
            discovery_item_is_unreleased(&item, &HashMap::new(), now()),
            unreleased,
            "{year:?} {tags:?}"
        );
    }
}

#[test]
fn top_rated_lists_only_released_titles_with_a_rating_over_the_floor() {
    let mut items = films("good", 2, 10, |item| item.rating = Some(8.0));
    items.extend(films("poor", 1, 10, |item| item.rating = Some(5.0)));
    items.extend(films("unrated", 1, 10, |item| item.rating = None));
    items.extend(films("hyped", 1, 10, |item| {
        item.rating = Some(9.8);
        item.year = Some(2027);
    }));
    let ranked = |rating_floor| {
        let mut listed = ids(&ranked_top_rated_discovery_items(
            items.iter(),
            &HashMap::new(),
            true,
            false,
            DiscoveryTopRatedAdmission {
                rating_floor,
                now: now(),
            },
        ));
        listed.sort();
        listed
    };
    assert_eq!(ranked(true), ["good-0", "good-1"]);
    assert_eq!(ranked(false), ["good-0", "good-1", "poor-0"]);
}

fn related_as(item: &mut DiscoveryItemRecord, relation: &str, subtype: &str) {
    item.relation_types = vec![relation.to_string()];
    item.relation_subtypes = vec![subtype.to_string()];
}

#[test]
fn a_rail_skips_other_versions_of_what_the_library_holds() {
    let mut items = Vec::new();
    for (prefix, relation, subtype, best_score) in [
        ("remake", "relation", "alternative version", 100),
        ("recap", "relation", "summary", 90),
        ("retold", "adaptation", "", 80),
        ("setting", "relation", "alternative setting", 70),
        ("loose", "alternative", "", 60),
        ("sequel", "sequel", "", 50),
        ("alike", "relation", "", 40),
    ] {
        items.extend(films(prefix, 2, best_score, |item| {
            related_as(item, relation, subtype);
            // Each is found through its own library title.
            item.matched_subjects = vec![DiscoveryMatchedSubject::unmeasured(format!(
                "tmdb:movie:{}",
                item.id
            ))];
        }));
    }
    let (rail, page) = rail_and_page(&items, 8, DiscoveryRailCompositionSettings::default());
    let expected = ["setting", "loose", "sequel", "alike"]
        .into_iter()
        .flat_map(|prefix| numbered(prefix, 2))
        .collect::<Vec<_>>();
    assert_eq!(rail, expected);
    assert_eq!(page, expected);
}

#[test]
fn top_rated_drops_another_version_in_every_copy() {
    let mut found = films("found", 1, 10, |item| {
        item.rating = Some(8.0);
        item.target_key = "tmdb:movie:1".to_string();
        related_as(item, "relation", "alternative version");
    })
    .remove(0);
    found.source_run_kind = DiscoveryItemRunKind::ContextSnapshot.into();
    let mut charted = found.clone();
    charted.id = "charted".to_string();
    charted.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
    charted.relation_subtypes.clear();
    let other = films("other", 1, 10, |item| item.rating = Some(7.0)).remove(0);
    // A chart title nobody's library led to keeps its place.
    let mut public_only = films("public", 1, 10, |item| {
        item.rating = Some(6.5);
        related_as(item, "relation", "alternative version");
    })
    .remove(0);
    public_only.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();

    let ranked = ranked_top_rated_discovery_items(
        [found, charted, other, public_only].iter(),
        &HashMap::new(),
        true,
        false,
        DiscoveryTopRatedAdmission {
            rating_floor: true,
            now: now(),
        },
    );
    assert_eq!(ids(&ranked), ["other-0", "public-0"]);
}
