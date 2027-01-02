use super::super::tests::{affinity_profile, affinity_test_item, library_mix};
use super::*;
use chrono::TimeZone;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap()
}

/// A movie watched once, `days` ago.
fn movie(title_id: &str, days: i64) -> ViewerTitleHistory {
    ViewerTitleHistory {
        title_id: title_id.to_string(),
        last_played_at: Some(now() - chrono::Duration::days(days)),
        finished_episodes: 0,
        movie_play_count: 1,
        is_favorite: false,
    }
}

fn series(title_id: &str, days: i64, finished_episodes: i64) -> ViewerTitleHistory {
    ViewerTitleHistory {
        finished_episodes,
        movie_play_count: 0,
        ..movie(title_id, days)
    }
}

fn favorite(title: ViewerTitleHistory) -> ViewerTitleHistory {
    ViewerTitleHistory {
        is_favorite: true,
        ..title
    }
}

fn subject_key(title_id: &str) -> String {
    format!("tmdb:movie:{title_id}")
}

fn subject(title_id: &str) -> DiscoverySubmittedSubjectRecord {
    DiscoverySubmittedSubjectRecord {
        run_id: "run-1".to_string(),
        subject_key: subject_key(title_id),
        title_id: Some(title_id.to_string()),
        library_id: Some("library".to_string()),
        library_facet: Some("movie".to_string()),
        title_kind: None,
        display_title: Some(format!("Example {title_id}")),
        external_ids_json: "[]".to_string(),
        raw_subject_json: "{}".to_string(),
    }
}

fn watched(
    history: &[ViewerTitleHistory],
    aired: &[(&str, i64)],
    submitted: &[&str],
) -> DiscoveryViewerTasteInputs {
    let aired = aired
        .iter()
        .map(|(title_id, count)| (title_id.to_string(), *count))
        .collect();
    let subjects = submitted
        .iter()
        .map(|title_id| subject(title_id))
        .collect::<Vec<_>>();
    DiscoveryViewerTasteInputs {
        watched: weighted_watched_titles(history, &aired, &subjects, now()),
        ..DiscoveryViewerTasteInputs::default()
    }
}

fn card(id: &str, score: f64, matched: &[&str]) -> DiscoveryItemRecord {
    let mut item = affinity_test_item(id, "movie", &["canonical:genre:crime"]);
    item.recommendation_score = Some(score);
    item.matched_subjects = matched
        .iter()
        .map(|title_id| DiscoveryMatchedSubject::unmeasured(subject_key(title_id)))
        .collect();
    item.matched_subject_count = matched.len() as i32;
    item
}

fn ranked<'a>(items: &'a [DiscoveryItemRecord], viewer: &DiscoveryViewerTaste) -> Vec<&'a str> {
    let candidates_by_id = HashMap::new();
    let mut items = items.iter().collect::<Vec<_>>();
    items.sort_by(|left, right| {
        compare_discovery_home_relevance_items(left, right, &candidates_by_id, viewer)
    });
    items.iter().map(|item| item.id.as_str()).collect()
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{actual} is not {expected}"
    );
}

#[test]
fn a_title_counts_by_how_recently_and_how_warmly_it_was_watched() {
    let weight = |title: ViewerTitleHistory, aired| watched_title_weight(&title, aired, now());

    assert_close(weight(movie("m", 0), None), 1.0);
    assert_close(weight(movie("m", 30), None), 1.0);
    // Halfway between a month and a year.
    assert_close(recency_weight(Some(197)), 1.0 - 167.0 / 335.0 * 0.75);
    assert_close(weight(movie("m", 365), None), 0.25);
    assert_close(weight(movie("m", 900), None), 0.25);
    // A clock ahead of ours is a play today.
    assert_close(weight(movie("m", -3), None), 1.0);

    assert_close(weight(favorite(movie("m", 1)), None), 1.5);
    let rewatched = ViewerTitleHistory {
        movie_play_count: 2,
        ..movie("m", 1)
    };
    assert_close(weight(rewatched.clone(), None), 1.25);
    assert_close(weight(favorite(rewatched), None), 1.875);
    // A favourite with no play in the window.
    let unplayed = ViewerTitleHistory {
        last_played_at: None,
        ..favorite(movie("m", 0))
    };
    assert_close(weight(unplayed, None), 0.375);
}

#[test]
fn a_series_counts_more_when_finished_and_less_when_left() {
    let weight = |title: ViewerTitleHistory, aired| watched_title_weight(&title, aired, now());

    assert_close(weight(series("s", 1, 9), Some(10)), 1.5);
    assert_close(weight(series("s", 1, 8), Some(10)), 1.0);
    // Both reasons to count more are one reason.
    assert_close(weight(favorite(series("s", 1, 10)), Some(10)), 1.5);

    // Under half finished, and not touched for more than ninety days.
    let recency = recency_weight(Some(91));
    assert_close(weight(series("s", 91, 4), Some(10)), recency * 0.4);
    assert_close(weight(series("s", 91, 5), Some(10)), recency);
    assert_close(
        weight(series("s", 90, 4), Some(10)),
        recency_weight(Some(90)),
    );
    // Without an aired count nothing is inferred.
    assert_close(weight(series("s", 91, 4), None), recency);
    assert_close(weight(series("s", 91, 4), Some(0)), recency);
}

#[test]
fn other_matched_titles_add_little_and_only_up_to_a_cap() {
    assert_close(watched_strength(std::iter::empty()), 0.0);
    assert_close(watched_strength([0.5].into_iter()), 0.5);
    assert_close(watched_strength([0.5, 1.0].into_iter()), 1.05);
    assert_close(watched_strength(std::iter::repeat_n(1.0, 40)), 1.25);
}

#[test]
fn a_factor_never_leaves_its_bounds() {
    assert_eq!(viewer_factor(0.0, 0.0, 0.0), 1.0);
    assert_close(viewer_factor(1.0, 0.0, 0.0), 1.0 + 0.25 / 1.5);
    assert_close(viewer_factor(1.5, 0.0, 0.0), 1.25);
    assert_close(viewer_factor(40.0, 0.0, 0.0), 1.25);
    assert_close(viewer_factor(0.0, 0.0, 0.1), 0.9);
    assert_close(viewer_factor(0.0, 0.0, 4.0), 0.75);
    // Only a continuation passes the first bound, and it has its own.
    assert_close(viewer_factor(0.0, 0.1, 0.0), 1.1);
    assert_close(viewer_factor(1.5, 0.1, 0.0), 1.35);
    assert_close(viewer_factor(40.0, 0.25, 0.0), 1.4);
}

#[test]
fn a_viewer_with_no_history_sees_the_order_they_saw_before() {
    let mut items = vec![
        card("third", 5.0, &["a"]),
        card("first", 9.0, &[]),
        card("second", 7.0, &["a", "b"]),
        card("tie-b", 3.0, &["a"]),
        card("tie-a", 3.0, &["a", "b"]),
        card("unscored", 0.0, &["a", "b", "c"]),
    ];
    items[5].recommendation_score = None;
    let expected = ["first", "second", "third", "tie-a", "tie-b", "unscored"];

    for inputs in [
        DiscoveryViewerTasteInputs::default(),
        // Watched, but nothing this context submitted.
        watched(&[movie("elsewhere", 1)], &[], &["a", "b", "c"]),
    ] {
        let viewer = DiscoveryViewerTaste::for_items(&items, &HashMap::new(), &inputs);
        assert!(viewer.cards.is_empty());
        assert!(items.iter().all(|item| {
            viewer.weighted_score(item).map(f64::to_bits)
                == item.recommendation_score.map(f64::to_bits)
        }));
        assert_eq!(ranked(&items, &viewer), expected);
    }
}

#[test]
fn recent_beats_old_favourite_beats_plain_and_a_left_series_is_lifted_least() {
    let history = [
        favorite(movie("favorite", 5)),
        movie("recent", 5),
        series("finished", 200, 10),
        series("left", 200, 2),
        movie("old", 360),
    ];
    let ids = ["favorite", "recent", "finished", "left", "old"];
    let inputs = watched(&history, &[("finished", 10), ("left", 10)], &ids);
    // The same relevance throughout; the unrelated card leads on every
    // tiebreak, so only the watched lift can move it down.
    let mut items = ids
        .iter()
        .map(|id| card(&format!("for-{id}"), 5.0, &[id]))
        .collect::<Vec<_>>();
    let mut unrelated = card("unrelated", 5.0, &["never-watched"]);
    unrelated.matched_subject_count = 50;
    items.push(unrelated);
    items.reverse();

    let viewer = DiscoveryViewerTaste::for_items(&items, &HashMap::new(), &inputs);
    assert_eq!(
        ranked(&items, &viewer),
        [
            "for-favorite",
            "for-recent",
            "for-finished",
            "for-old",
            "for-left",
            "unrelated",
        ]
    );
    assert!(
        items
            .iter()
            .filter(|item| item.id == "for-left")
            .all(|item| viewer.factor(item) > 1.0),
        "leaving a series is never held against its recommendations"
    );
}

#[test]
fn a_strong_unrelated_card_still_outranks_a_weak_related_one() {
    let inputs = watched(&[favorite(movie("a", 1))], &[], &["a"]);
    let items = [
        card("weak-related", 6.0, &["a"]),
        card("strong-unrelated", 8.0, &["b"]),
        card("near-related", 7.0, &["a"]),
    ];
    let viewer = DiscoveryViewerTaste::for_items(&items, &HashMap::new(), &inputs);
    assert_eq!(
        ranked(&items, &viewer),
        ["near-related", "strong-unrelated", "weak-related"]
    );
}

#[test]
fn a_card_without_a_positive_score_keeps_it() {
    let inputs = watched(&[favorite(movie("a", 1))], &[], &["a"]);
    for score in [
        None,
        Some(0.0),
        Some(-2.0),
        Some(f64::NAN),
        Some(f64::INFINITY),
    ] {
        let mut item = card("item", 1.0, &["a"]);
        item.recommendation_score = score;
        let viewer = DiscoveryViewerTaste::for_items([&item], &HashMap::new(), &inputs);
        assert_eq!(
            viewer.weighted_score(&item).map(f64::to_bits),
            score.map(f64::to_bits)
        );
    }
}

#[test]
fn a_partly_watched_series_outside_the_library_is_lowered_and_still_listed() {
    let items = [
        card("partly", 5.0, &["a"]),
        card("other", 4.5, &["b"]),
        card("weak", 4.0, &["b"]),
    ];
    let inputs = DiscoveryViewerTasteInputs {
        partly_watched_series: HashSet::from([discovery_item_identity_key(&items[0]).to_string()]),
        ..DiscoveryViewerTasteInputs::default()
    };
    let viewer = DiscoveryViewerTaste::for_items(&items, &HashMap::new(), &inputs);
    assert_close(viewer.factor(&items[0]), 0.85);
    assert_eq!(ranked(&items, &viewer), ["other", "partly", "weak"]);
}

fn dismissed(
    facet: MediaFacet,
    collection_id: Option<&str>,
    themes: &[&str],
    genres: &[&str],
) -> DiscoveryDismissedTitle {
    DiscoveryDismissedTitle {
        facet,
        collection_id: collection_id.map(str::to_string),
        themes: themes.iter().map(|theme| theme.to_string()).collect(),
        genres: genres.iter().map(|genre| genre.to_string()).collect(),
    }
}

#[test]
fn cards_like_dismissed_titles_are_lowered_by_what_repeats_inside_a_facet() {
    let item = |id: &str, content_type: &str, terms: &[&str]| {
        let mut item = affinity_test_item(id, content_type, terms);
        item.recommendation_score = Some(5.0);
        item
    };
    let mut same_collection = item("collection", "movie", &["canonical:genre:crime"]);
    same_collection.tmdb_collection_id = Some("77".to_string());
    let theme = item(
        "theme",
        "movie",
        &["canonical:theme:heist", "canonical:genre:drama"],
    );
    let genre = item("genre", "movie", &["canonical:genre:drama"]);
    let single = item("single", "movie", &["canonical:genre:crime"]);
    let other_facet = item("other-facet", "series", &["canonical:genre:drama"]);
    let items = [same_collection, theme, genre, single, other_facet];

    let inputs = DiscoveryViewerTasteInputs {
        dismissed: vec![
            dismissed(
                MediaFacet::Movie,
                Some("77"),
                &["Heist"],
                &["Drama", "drama"],
            ),
            dismissed(MediaFacet::Movie, None, &["heist"], &["Drama", "Crime"]),
            // The same genre in another facet does not make it a third.
            dismissed(MediaFacet::Series, None, &[], &["Drama"]),
        ],
        ..DiscoveryViewerTasteInputs::default()
    };
    let viewer = DiscoveryViewerTaste::for_items(&items, &HashMap::new(), &inputs);
    for (item, expected) in items.iter().zip([0.75, 0.9, 0.95, 1.0, 1.0]) {
        assert_close(viewer.factor(item), expected);
    }

    let one_dismissal = DiscoveryViewerTasteInputs {
        dismissed: vec![dismissed(MediaFacet::Movie, None, &["heist"], &["drama"])],
        ..DiscoveryViewerTasteInputs::default()
    };
    assert!(
        DiscoveryViewerTaste::for_items(&items, &HashMap::new(), &one_dismissal)
            .cards
            .is_empty(),
        "one dismissed drama says nothing about dramas"
    );
}

#[test]
fn a_lift_never_brings_a_card_past_the_evidence_floor() {
    let mut items = Vec::from_fn(10, |index| {
        card(&format!("backed-{index}"), 5.0 - index as f64 * 0.1, &["b"])
    });
    let mut bare = card("bare", 4.95, &["a"]);
    bare.rank_score = Some(1.0);
    bare.base_rank = None;
    items.push(bare);
    let inputs = watched(&[favorite(movie("a", 1))], &[], &["a"]);
    let viewer = DiscoveryViewerTaste::for_items(&items, &HashMap::new(), &inputs);
    assert_eq!(ranked(&items, &viewer)[0], "bare", "it is lifted");

    let profile = affinity_profile(&[], &[], library_mix(60, 0, 0));
    let candidates_by_id = HashMap::new();
    let context = DiscoveryRailContext::new(
        &candidates_by_id,
        DiscoveryRailCompositionSettings::default(),
        &profile,
        &items,
        18,
        &viewer,
    );
    let sections = personalized_section_results_in_context(
        items.clone(),
        &[],
        &profile,
        &context,
        &HashSet::new(),
    );
    assert_eq!(sections.len(), 1);
    assert_eq!(
        sections[0]
            .items
            .iter()
            .map(|item| item.id.clone())
            .collect::<Vec<_>>(),
        Vec::from_fn(10, |index| format!("backed-{index}"))
    );
}

/// A candidate for `item` that the gateway related to its matches this way.
fn related(item: &DiscoveryItemRecord, relations: &[&str]) -> (String, DiscoveryHomeCandidate) {
    (
        item.id.clone(),
        DiscoveryHomeCandidate {
            item: item.clone(),
            discovery_title_id: item.id.clone(),
            matched_subjects: item.matched_subjects.clone(),
            affinity_terms: Vec::new(),
            relation_kinds: relations
                .iter()
                .map(|value| DiscoveryRelationKind::from_wire(value))
                .collect(),
            relation_subtypes: item
                .relation_subtypes
                .iter()
                .map(|value| DiscoveryRelationSubtype::from_wire(value))
                .collect(),
            release_states: Vec::new(),
            programme_types: Vec::new(),
            has_hero_backdrop: false,
            rating_source_count: 0,
            best_external_rating: None,
            best_external_rating_votes: 0,
        },
    )
}

fn in_collection(mut item: DiscoveryItemRecord) -> DiscoveryItemRecord {
    item.tmdb_collection_id = Some("77".to_string());
    item.relation_subtypes = vec!["collection:tmdb:77".to_string()];
    item
}

#[test]
fn a_card_is_lifted_for_continuing_a_watched_title_as_far_as_that_is_certain() {
    let watched_lift = 1.0 + 0.25 / 1.5;
    let cases: [(&str, DiscoveryItemRecord, &[&str], f64); 11] = [
        ("sequel", card("1", 5.0, &["a"]), &["sequel"], 1.4),
        (
            "next in the collection",
            in_collection(card("2", 5.0, &["a"])),
            &["collection"],
            1.4,
        ),
        // The relation may belong to the other library title.
        (
            "ambiguous",
            card("3", 5.0, &["a", "unwatched"]),
            &["sequel"],
            watched_lift + 0.1,
        ),
        (
            "prequel",
            card("4", 5.0, &["a"]),
            &["prequel"],
            watched_lift,
        ),
        (
            "sequel and prequel",
            card("5", 5.0, &["a"]),
            &["sequel", "prequel"],
            watched_lift,
        ),
        (
            "unknown relation",
            card("6", 5.0, &["a"]),
            &["sequel_of_sorts", "recommendation"],
            watched_lift,
        ),
        // In some collection, but not known to be the watched title's.
        (
            "another collection",
            in_collection(card("7", 5.0, &["a"])),
            &["recommendation"],
            watched_lift,
        ),
        (
            "collection without an id",
            card("8", 5.0, &["a"]),
            &["collection"],
            watched_lift,
        ),
        (
            "nothing watched",
            in_collection(card("9", 5.0, &["unwatched"])),
            &["collection", "sequel"],
            1.0,
        ),
        // Marked a favourite, never seen playing.
        (
            "favourite only",
            card("10", 5.0, &["favorite"]),
            &["sequel"],
            1.0 + 0.25 * 0.375 / 1.5,
        ),
        (
            "old play",
            card("11", 5.0, &["old"]),
            &["sequel"],
            1.0 + 0.25 * 0.25 / 1.5 + 0.25 * 0.25,
        ),
    ];
    let history = [
        movie("a", 1),
        movie("old", 365),
        ViewerTitleHistory {
            last_played_at: None,
            ..favorite(movie("favorite", 0))
        },
    ];
    let inputs = watched(&history, &[], &["a", "old", "favorite", "unwatched"]);
    for (name, item, relations, expected) in cases {
        let candidates_by_id = HashMap::from([related(&item, relations)]);
        let viewer = DiscoveryViewerTaste::for_items([&item], &candidates_by_id, &inputs);
        let factor = viewer.factor(&item);
        assert!(
            (factor - expected).abs() < 1e-9,
            "{name}: {factor} is not {expected}"
        );
    }
}

#[test]
fn a_sequel_has_no_place_of_its_own() {
    let items = [
        card("sequel", 5.0, &["a"]),
        card("strong", 9.0, &["unwatched"]),
        card("middling", 6.0, &["unwatched"]),
    ];
    let candidates_by_id = HashMap::from([related(&items[0], &["sequel"])]);
    let viewer = DiscoveryViewerTaste::for_items(
        &items,
        &candidates_by_id,
        &watched(&[movie("a", 1)], &[], &["a"]),
    );
    assert_eq!(ranked(&items, &viewer), ["strong", "sequel", "middling"]);
}

#[test]
fn complete_the_collection_starts_with_what_the_viewer_watched() {
    let items = ["1", "2", "3", "4"].map(|id| {
        let matched = match id {
            "3" => "old",
            "4" => "recent",
            _ => "unwatched",
        };
        in_collection(card(id, 5.0, &[matched]))
    });
    let listed = |viewer: &DiscoveryViewerTaste| {
        complete_collection_section(&items, &HashMap::new(), true, usize::MAX, viewer)
            .expect("four collection titles")
            .items
            .into_iter()
            .map(|item| item.id)
            .collect::<Vec<_>>()
    };
    let before = listed(&DiscoveryViewerTaste::default());
    assert_eq!(before.len(), 4);

    let viewer = DiscoveryViewerTaste::for_items(
        &items,
        &HashMap::new(),
        &watched(
            &[movie("recent", 1), movie("old", 300)],
            &[],
            &["recent", "old"],
        ),
    );
    let rest = before
        .iter()
        .filter(|id| !["3", "4"].contains(&id.as_str()))
        .cloned();
    assert_eq!(
        listed(&viewer),
        ["4".to_string(), "3".to_string()]
            .into_iter()
            .chain(rest)
            .collect::<Vec<_>>()
    );
}

/// The hero of one personalized rail holding `items`, beside a public rail.
fn hero(
    items: &[DiscoveryItemRecord],
    preference: Option<&DiscoveryHeroPreference<'_>>,
) -> Option<String> {
    let section = |id: &str, surface: &str, items: Vec<DiscoveryItemRecord>| {
        section_result(
            id.to_string(),
            "TEST".to_string(),
            id.to_string(),
            surface.to_string(),
            items,
            usize::MAX,
        )
        .expect("a section with items")
    };
    let mut public = with_backdrop(card("public", 1.0, &[]));
    public.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
    select_discovery_home_hero_with_candidates(
        &[section("popular", "public", vec![public])],
        &[section("for_you", "personalized", items.to_vec())],
        &HashMap::new(),
        18,
        preference,
    )
    .map(|item| item.id)
}

fn with_backdrop(mut item: DiscoveryItemRecord) -> DiscoveryItemRecord {
    item.source_run_kind = StoredDiscoveryItemRunKind::parse("library_context");
    item.background_url = Some("https://example.invalid/backdrop.jpg".to_string());
    item
}

#[test]
fn the_hero_follows_a_watched_rail_then_relevance_then_falls_back_to_public() {
    let seed = DiscoveryWatchedSeed {
        title_id: "a".to_string(),
        title: "Example a".to_string(),
        facet: MediaFacet::Movie,
        subject_keys: HashSet::from([subject_key("a")]),
    };
    let mut no_backdrop = card("no-backdrop", 20.0, &["a"]);
    no_backdrop.source_run_kind = StoredDiscoveryItemRunKind::parse("library_context");
    let items = [
        no_backdrop,
        with_backdrop(card("relevant", 9.0, &["b"])),
        with_backdrop(card("popular-match", 3.0, &["b", "c", "d"])),
        with_backdrop(card("seeded-weak", 4.0, &["a"])),
        with_backdrop(card("seeded", 5.0, &["a"])),
    ];
    let viewer = DiscoveryViewerTaste::default();
    let language_profile = DiscoveryLibraryLanguageProfile::default();
    let preference = |shown_seeds| DiscoveryHeroPreference {
        shown_seeds,
        viewer: &viewer,
        evidence_gate: true,
        median_base_rank: None,
        language_profile: &language_profile,
    };
    assert_eq!(
        hero(&items, Some(&preference(vec![&seed]))).as_deref(),
        Some("seeded")
    );
    assert_eq!(
        hero(&items, Some(&preference(Vec::new()))).as_deref(),
        Some("relevant")
    );
    // Switched off, the title matching the most library titles leads.
    assert_eq!(hero(&items, None).as_deref(), Some("popular-match"));

    // Nothing vouches for the only match, so the public title is featured.
    let mut bare = with_backdrop(card("bare", 9.0, &["a"]));
    bare.rank_score = Some(1.0);
    bare.base_rank = None;
    assert_eq!(
        hero(&[bare], Some(&preference(vec![&seed]))).as_deref(),
        Some("public")
    );
}

#[test]
fn only_seeds_that_name_a_shown_rail_guide_the_hero() {
    let seeds = ["a", "b"].map(|id| DiscoveryWatchedSeed {
        title_id: id.to_string(),
        title: format!("Example {id}"),
        facet: MediaFacet::Movie,
        subject_keys: HashSet::from([subject_key(id)]),
    });
    let mut section = section_result(
        "because_you_watched_b".to_string(),
        "BECAUSE_YOU_WATCHED".to_string(),
        "Because you watched Example b".to_string(),
        "personalized".to_string(),
        vec![card("1", 5.0, &["b"])],
        18,
    )
    .expect("a section with items");
    section.seed = Some(crate::ports::DiscoverySectionSeed {
        title_id: "b".to_string(),
        title: "Example b".to_string(),
        facet: MediaFacet::Movie,
    });
    assert_eq!(shown_watched_seeds(&seeds, &[section]), [&seeds[1]]);
    assert!(shown_watched_seeds(&seeds, &[]).is_empty());
}
