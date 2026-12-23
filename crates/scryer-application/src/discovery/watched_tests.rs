use super::super::tests::{affinity_profile, affinity_test_item, library_mix, medium_items};
use super::*;
use chrono::TimeZone;

fn seed(title_id: &str) -> DiscoveryWatchedSeed {
    DiscoveryWatchedSeed {
        title_id: title_id.to_string(),
        title: format!("Example {title_id}"),
        facet: MediaFacet::Movie,
        subject_keys: HashSet::from([subject_key(title_id)]),
    }
}

fn subject_key(title_id: &str) -> String {
    format!("tmdb:movie:{title_id}")
}

/// `items`, each recommended for `title_id`, most relevant first.
fn recommended_for(title_id: &str, items: Vec<DiscoveryItemRecord>) -> Vec<DiscoveryItemRecord> {
    let count = items.len();
    items
        .into_iter()
        .enumerate()
        .map(|(index, mut item)| {
            item.matched_subjects =
                vec![DiscoveryMatchedSubject::unmeasured(subject_key(title_id))];
            item.recommendation_score = Some((count - index) as f64);
            item
        })
        .collect()
}

fn movies_for(title_id: &str, count: usize) -> Vec<DiscoveryItemRecord> {
    recommended_for(
        title_id,
        Vec::from_fn(count, |index| {
            affinity_test_item(
                &format!("{title_id}-{index}"),
                "movie",
                &["canonical:genre:crime"],
            )
        }),
    )
}

fn compose(
    items: &[DiscoveryItemRecord],
    seeds: &[DiscoveryWatchedSeed],
    mix: DiscoveryLibraryMediumMix,
    claimed: &HashSet<String>,
) -> Vec<DiscoverySectionResult> {
    let profile = affinity_profile(&["crime"], &[], mix);
    let candidates_by_id = HashMap::new();
    let visible_items = discovery_home_visible_items(items, true);
    let viewer = DiscoveryViewerTaste::default();
    let context = DiscoveryRailContext::new(
        &candidates_by_id,
        DiscoveryRailCompositionSettings::default(),
        &profile,
        &visible_items,
        18,
        &viewer,
    );
    personalized_section_results_in_context(visible_items, seeds, &profile, &context, claimed)
}

fn watched(sections: &[DiscoverySectionResult]) -> Vec<&DiscoverySectionResult> {
    sections
        .iter()
        .filter(|section| section.seed.is_some())
        .collect()
}

fn section_ids(sections: &[DiscoverySectionResult]) -> Vec<&str> {
    sections
        .iter()
        .map(|section| section.section_id.as_str())
        .collect()
}

fn keys(section: &DiscoverySectionResult) -> Vec<&str> {
    section
        .items
        .iter()
        .map(|item| item.target_key.as_str())
        .collect()
}

#[test]
fn a_watched_rail_holds_only_what_its_title_led_to_and_leads_the_shelf() {
    let mut items = movies_for("other", 12);
    items.extend(movies_for("seed", 10));
    let sections = compose(
        &items,
        &[seed("seed")],
        library_mix(60, 0, 0),
        &HashSet::new(),
    );

    let rail = &sections[0];
    assert_eq!(rail.section_id, "because_you_watched_seed");
    assert_eq!(rail.section_type, "BECAUSE_YOU_WATCHED");
    assert_eq!(rail.title, "Because you watched Example seed");
    assert_eq!(rail.surface, "personalized");
    assert_eq!(rail.total_count, 10);
    assert_eq!(rail.label_key, None);
    assert_eq!(
        rail.seed,
        Some(DiscoverySectionSeed {
            title_id: "seed".to_string(),
            title: "Example seed".to_string(),
            facet: MediaFacet::Movie,
        })
    );
    let expected = Vec::from_fn(10, |index| format!("tmdb:movie:seed-{index}"));
    assert_eq!(keys(rail), expected);

    let shown = keys(rail).into_iter().collect::<HashSet<_>>();
    assert!(
        sections.len() > 1,
        "the rest of the pool still fills a rail"
    );
    assert!(
        sections[1..].iter().all(|section| section.seed.is_none()
            && keys(section).iter().all(|key| !shown.contains(key))),
        "no later rail repeats a watched rail's titles"
    );
}

#[test]
fn a_seed_short_of_a_rail_claims_nothing_and_the_next_is_tried() {
    let mut items = movies_for("short", 7);
    items.extend(movies_for("full", 8));
    let sections = compose(
        &items,
        &[seed("short"), seed("full")],
        library_mix(60, 0, 0),
        &HashSet::new(),
    );

    assert_eq!(
        watched(&sections)
            .iter()
            .map(|section| section.section_id.as_str())
            .collect::<Vec<_>>(),
        ["because_you_watched_full"]
    );
    // The other rails need eight titles, and the seven are too few on their
    // own, so nothing else can show them here.
    assert_eq!(section_ids(&sections), ["because_you_watched_full"]);

    items.extend(movies_for("unwatched", 1));
    let sections = compose(
        &items,
        &[seed("short"), seed("full")],
        library_mix(60, 0, 0),
        &HashSet::new(),
    );
    let later = sections[1..]
        .iter()
        .flat_map(keys)
        .filter(|key| key.starts_with("tmdb:movie:short-"))
        .count();
    assert_eq!(
        later, 7,
        "the short seed's titles stay free for later rails"
    );
}

#[test]
fn two_rails_at_most_latest_play_first_and_never_a_claimed_title() {
    let mut items = movies_for("first", 9);
    items.extend(movies_for("second", 9));
    items.extend(movies_for("third", 9));
    // Recommended for both: the later play keeps it.
    items[0]
        .matched_subjects
        .push(DiscoveryMatchedSubject::unmeasured(subject_key("second")));
    let claimed = HashSet::from(["tmdb:movie:first-1".to_string()]);
    let sections = compose(
        &items,
        &[seed("first"), seed("second"), seed("third")],
        library_mix(60, 0, 0),
        &claimed,
    );

    let rails = watched(&sections);
    assert_eq!(rails.len(), 2);
    assert_eq!(rails[0].section_id, "because_you_watched_first");
    assert_eq!(rails[0].items.len(), 8);
    assert_eq!(rails[1].section_id, "because_you_watched_second");
    assert_eq!(rails[1].items.len(), 9);
    let all = sections.iter().flat_map(keys).collect::<Vec<_>>();
    assert!(!all.contains(&"tmdb:movie:first-1"));
    assert_eq!(
        all.iter().collect::<HashSet<_>>().len(),
        all.len(),
        "no title is shown twice"
    );
}

#[test]
fn a_medium_the_library_holds_little_of_can_fill_a_watched_rail_only() {
    let items = recommended_for("seed", medium_items("anime", DiscoveryMedium::Anime, 12));
    let little = library_mix(97, 0, 3);

    assert_eq!(
        section_ids(&compose(&items, &[], little, &HashSet::new())),
        Vec::<&str>::new(),
        "every other rail still holds the medium to its share"
    );
    let sections = compose(&items, &[seed("seed")], little, &HashSet::new());
    assert_eq!(section_ids(&sections), ["because_you_watched_seed"]);
    assert_eq!(sections[0].items.len(), 12);
}

#[test]
fn a_medium_the_library_does_not_hold_and_unvouched_titles_stay_out() {
    let anime = recommended_for("seed", medium_items("anime", DiscoveryMedium::Anime, 12));
    assert!(
        compose(
            &anime,
            &[seed("seed")],
            library_mix(60, 0, 0),
            &HashSet::new()
        )
        .is_empty()
    );

    let mut unvouched = movies_for("seed", 12);
    for item in &mut unvouched[..5] {
        item.rank_score = Some(0.0);
    }
    assert!(
        watched(&compose(
            &unvouched,
            &[seed("seed")],
            library_mix(60, 0, 0),
            &HashSet::new()
        ))
        .is_empty(),
        "seven vouched titles are too few for a rail"
    );
}

#[test]
fn a_small_library_gets_a_watched_rail_beside_for_you() {
    let mut items = movies_for("seed", 9);
    items.extend(movies_for("other", 9));
    let sections = compose(
        &items,
        &[seed("seed")],
        library_mix(4, 0, 0),
        &HashSet::new(),
    );
    assert_eq!(
        section_ids(&sections),
        ["because_you_watched_seed", "for_you"]
    );
}

#[test]
fn a_page_still_opens_once_newer_plays_push_its_title_off_the_home() {
    let mut items = movies_for("first", 9);
    items.extend(movies_for("second", 9));
    items.extend(movies_for("third", 9));
    items.extend(movies_for("short", 3));
    let seeds = [seed("first"), seed("second"), seed("third"), seed("short")];
    let profile = affinity_profile(&[], &[], library_mix(60, 0, 0));
    let candidates_by_id = HashMap::new();
    let viewer = DiscoveryViewerTaste::default();
    let context = DiscoveryRailContext::new(
        &candidates_by_id,
        DiscoveryRailCompositionSettings::default(),
        &profile,
        &items,
        18,
        &viewer,
    );
    let shelf = |seed: &DiscoveryWatchedSeed| {
        watched_section_page_shelf(seed, &items, &seeds, &context, &HashSet::new())
    };

    assert_eq!(
        section_ids(&shelf(&seeds[1])),
        ["because_you_watched_first", "because_you_watched_second"]
    );
    assert_eq!(
        section_ids(&shelf(&seeds[2])),
        ["because_you_watched_third"]
    );
    assert!(shelf(&seeds[3]).is_empty());
}

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap()
}

fn play(title_id: &str) -> ViewerTitleHistory {
    ViewerTitleHistory {
        title_id: title_id.to_string(),
        last_played_at: Some(now() - chrono::Duration::days(1)),
        finished_episodes: 0,
        movie_play_count: 1,
        is_favorite: false,
    }
}

fn subject(
    title_id: &str,
    subject_key: &str,
    facet: Option<&str>,
    name: Option<&str>,
) -> DiscoverySubmittedSubjectRecord {
    DiscoverySubmittedSubjectRecord {
        run_id: "run-1".to_string(),
        subject_key: subject_key.to_string(),
        title_id: Some(title_id.to_string()),
        library_id: Some("library".to_string()),
        library_facet: facet.map(str::to_string),
        title_kind: None,
        display_title: name.map(str::to_string),
        external_ids_json: "[]".to_string(),
        raw_subject_json: "{}".to_string(),
    }
}

#[test]
fn seeds_are_played_titles_the_context_submitted_with_a_name_and_an_enabled_facet() {
    let subjects = [
        subject("movie", "key-movie", Some("movie"), Some(" Example Movie ")),
        subject("series", "key-series-a", Some("series"), None),
        subject(
            "series",
            "key-series-b",
            Some("series"),
            Some("Example Series"),
        ),
        subject("anime", "key-anime", Some("anime"), Some("Example Anime")),
        subject("unnamed", "key-unnamed", Some("movie"), Some("  ")),
        subject(
            "unknown-facet",
            "key-unknown",
            Some("other"),
            Some("Example"),
        ),
        subject("no-facet", "key-none", None, Some("Example")),
        subject("unplayed", "key-unplayed", Some("movie"), Some("Example")),
    ];
    let played = [
        "series",
        "not-submitted",
        "anime",
        "unnamed",
        "unknown-facet",
        "no-facet",
        "movie",
    ]
    .into_iter()
    .map(play)
    .collect::<Vec<_>>();

    assert_eq!(
        watched_seeds_from_history(
            &played,
            &subjects,
            &DiscoveryPresentation::new(&[MediaFacet::Anime], &[]),
            now()
        ),
        vec![
            DiscoveryWatchedSeed {
                title_id: "series".to_string(),
                title: "Example Series".to_string(),
                facet: MediaFacet::Series,
                subject_keys: HashSet::from([
                    "key-series-a".to_string(),
                    "key-series-b".to_string(),
                ]),
            },
            DiscoveryWatchedSeed {
                title_id: "movie".to_string(),
                title: "Example Movie".to_string(),
                facet: MediaFacet::Movie,
                subject_keys: HashSet::from(["key-movie".to_string()]),
            },
        ]
    );
}

#[test]
fn seeds_come_from_the_thirty_latest_titles_played_in_the_last_ninety_days() {
    let subjects = Vec::from_fn(40, |index| {
        subject(
            &format!("title-{index}"),
            &format!("key-{index}"),
            Some("movie"),
            Some("Example"),
        )
    });
    let seed_ids = |history: &[ViewerTitleHistory]| {
        watched_seeds_from_history(
            history,
            &subjects,
            &DiscoveryPresentation::new(&[], &[]),
            now(),
        )
        .into_iter()
        .map(|seed| seed.title_id)
        .collect::<Vec<_>>()
    };
    let played = Vec::from_fn(40, |index| play(&format!("title-{index}")));
    assert_eq!(
        seed_ids(&played),
        Vec::from_fn(30, |index| format!("title-{index}"))
    );

    let aged = |title_id: &str, days: i64| ViewerTitleHistory {
        last_played_at: Some(now() - chrono::Duration::days(days)),
        ..play(title_id)
    };
    let favorite = ViewerTitleHistory {
        last_played_at: None,
        is_favorite: true,
        ..play("title-3")
    };
    assert_eq!(
        seed_ids(&[aged("title-1", 90), aged("title-2", 91), favorite]),
        ["title-1"]
    );
}

#[test]
fn a_watched_section_id_names_its_title_and_never_reaches_a_log() {
    let rail = DiscoveryPersonalizedRail::watched_from_section_id("because_you_watched_title-1");
    assert_eq!(
        rail,
        Some(DiscoveryPersonalizedRail::Watched {
            title_id: "title-1".to_string()
        })
    );
    let seeds = [seed("title-1")];
    assert_eq!(
        rail.expect("a watched rail")
            .resolve(&seeds)
            .expect("a rail for a seed")
            .log_name("because_you_watched_title-1"),
        "BECAUSE_YOU_WATCHED"
    );
    for section_id in ["because_you_watched_", "because_you_like_tag_heist", ""] {
        assert_eq!(
            DiscoveryPersonalizedRail::watched_from_section_id(section_id),
            None
        );
    }
}

#[test]
fn a_title_submitted_under_two_keys_counts_by_the_closest_one() {
    let seed = DiscoveryWatchedSeed {
        subject_keys: HashSet::from(["key-a".to_string(), "key-b".to_string()]),
        ..seed("title")
    };
    let item = |id: &str, subjects: &[(&str, Option<f64>)]| {
        let mut item = affinity_test_item(id, "movie", &[]);
        item.matched_subjects = subjects
            .iter()
            .map(|(key, closeness)| DiscoveryMatchedSubject {
                key: (*key).to_string(),
                closeness: *closeness,
            })
            .collect();
        (id.to_string(), item)
    };

    let ranked = seed.closest_first(vec![
        item("neither", &[("key-a", None), ("key-b", None)]),
        item(
            "both-middling",
            &[("key-a", Some(0.5)), ("key-b", Some(0.6))],
        ),
        item("one-unmeasured", &[("key-a", None), ("key-b", Some(0.7))]),
        item(
            "closest-by-second",
            &[("key-a", Some(0.1)), ("key-b", Some(0.9))],
        ),
        item(
            "closest-by-first",
            &[("key-a", Some(0.8)), ("key-b", Some(0.2))],
        ),
        item("other-title", &[("key-a", Some(0.3)), ("key-c", Some(1.0))]),
    ]);

    assert_eq!(
        ranked.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(),
        [
            "closest-by-second",
            "closest-by-first",
            "one-unmeasured",
            "both-middling",
            "other-title",
            "neither",
        ]
    );
}
