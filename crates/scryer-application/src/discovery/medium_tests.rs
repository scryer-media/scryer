use super::super::tests::{affinity_profile, library_mix, medium_items};
use super::*;
use crate::ports::ViewerTitleHistory;
use chrono::TimeZone;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2030, 6, 1, 12, 0, 0).unwrap()
}

fn finished(title_id: &str, days_ago: i64) -> ViewerTitleHistory {
    ViewerTitleHistory {
        title_id: title_id.to_string(),
        last_played_at: Some(now() - chrono::Duration::days(days_ago)),
        finished_episodes: 1,
        movie_play_count: 0,
        is_favorite: false,
    }
}

fn anime_titles(count: usize) -> HashMap<String, DiscoveryMedium> {
    (0..count)
        .map(|index| (format!("anime-{index}"), DiscoveryMedium::Anime))
        .collect()
}

fn anime_history(count: usize) -> Vec<ViewerTitleHistory> {
    Vec::from_fn(count, |index| finished(&format!("anime-{index}"), 1))
}

#[test]
fn a_viewer_without_a_history_gets_the_library_caps() {
    let library = library_mix(90, 0, 10);
    assert_eq!(
        DiscoveryViewerMediumMix::default().slot_caps(&library, 25),
        None
    );
    assert_eq!(library.slot_caps(25), library_mix(25, 0, 5));
}

#[test]
fn caps_lean_towards_the_history_as_far_as_it_is_evidence() {
    let library = library_mix(90, 0, 10);
    let caps = |count| {
        DiscoveryViewerMediumMix::from_history(&anime_history(count), &anime_titles(count), now())
            .slot_caps(&library, 25)
    };
    assert_eq!(caps(1), Some(library_mix(25, 0, 8)));
    assert_eq!(caps(10), Some(library_mix(6, 0, 20)));
    assert_eq!(caps(40), Some(library_mix(6, 0, 20)));
}

#[test]
fn a_medium_the_library_has_never_leaves_and_one_it_lacks_never_enters() {
    let mostly_anime = library_mix(1, 0, 99);
    let watched = DiscoveryViewerMediumMix {
        anime: 40.0,
        animation: 40.0,
        ..DiscoveryViewerMediumMix::default()
    };
    let caps = watched
        .slot_caps(&mostly_anime, 25)
        .expect("a history sets caps");
    assert_eq!(caps.live_action, 2);
    assert_eq!(caps.animation, 0);
}

#[test]
fn only_finished_titles_the_viewer_may_read_are_counted_by_how_recent_they_are() {
    let mut unfinished = finished("anime-1", 1);
    unfinished.finished_episodes = 0;
    let mut favourite_only = finished("anime-2", 1);
    favourite_only.last_played_at = None;
    let history = [
        finished("anime-0", 1),
        finished("anime-3", 365),
        unfinished,
        favourite_only,
        finished("unreadable", 1),
    ];
    assert_eq!(
        DiscoveryViewerMediumMix::from_history(&history, &anime_titles(4), now()),
        DiscoveryViewerMediumMix {
            anime: 1.25,
            ..DiscoveryViewerMediumMix::default()
        }
    );
}

/// The mediums of a For You rail over `live` live-action cards and then
/// `anime` anime cards, best first, for a viewer who finished `history`.
fn for_you_mediums(
    live: usize,
    anime: usize,
    history: &[ViewerTitleHistory],
    settings: DiscoveryRailCompositionSettings,
) -> (usize, usize) {
    let mut profile = affinity_profile(&[], &[], library_mix(90, 0, 10));
    profile.title_mediums = Arc::new(anime_titles(10));
    let mut items = medium_items("live", DiscoveryMedium::LiveAction, live);
    items.extend(medium_items("anime", DiscoveryMedium::Anime, anime));
    let count = items.len();
    for (index, item) in items.iter_mut().enumerate() {
        item.recommendation_score = Some((count - index) as f64);
    }
    let candidates_by_id = HashMap::new();
    let visible_items = discovery_home_visible_items(&items, true);
    let viewer = DiscoveryViewerTaste::default();
    let context = DiscoveryRailContext::new(
        &candidates_by_id,
        settings,
        &profile,
        &visible_items,
        25,
        &viewer,
    )
    .following_history(history, &profile, now());
    let sections = personalized_section_results_in_context(
        visible_items,
        &[],
        &profile,
        &context,
        &HashSet::new(),
    );
    assert_eq!(
        sections
            .iter()
            .map(|section| section.section_type.as_str())
            .collect::<Vec<_>>(),
        ["FOR_YOU"]
    );
    let count = |medium| {
        sections[0]
            .items
            .iter()
            .filter(|item| discovery_item_medium(item) == medium)
            .count()
    };
    (
        count(DiscoveryMedium::LiveAction),
        count(DiscoveryMedium::Anime),
    )
}

#[test]
fn for_you_follows_what_the_viewer_finished() {
    let settings = DiscoveryRailCompositionSettings::default();
    assert_eq!(for_you_mediums(40, 40, &[], settings), (25, 0));
    assert_eq!(
        for_you_mediums(40, 40, &anime_history(10), settings),
        (6, 19)
    );
    assert_eq!(
        for_you_mediums(
            40,
            40,
            &anime_history(10),
            DiscoveryRailCompositionSettings {
                viewer_weighting: false,
                ..settings
            }
        ),
        (25, 0)
    );
}

#[test]
fn a_rail_the_viewer_caps_leave_short_fills_up_to_the_library_caps() {
    assert_eq!(
        for_you_mediums(
            40,
            4,
            &anime_history(10),
            DiscoveryRailCompositionSettings::default()
        ),
        (21, 4)
    );
}
