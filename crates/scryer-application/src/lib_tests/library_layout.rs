//! Library numbering lays a title's episodes out in community seasons. These
//! tests hold the catalog side: what gets written, what stays on official
//! numbers, and that a title on the default never sees a layout write.

use super::*;
use std::sync::atomic::Ordering;

const COMMUNITY_TAG: &str = "scryer:library-numbering:community";

fn long_season() -> Vec<SeasonMetadata> {
    vec![SeasonMetadata {
        tvdb_id: 770_001,
        tmdb_id: None,
        number: 1,
        label: "Season 1".into(),
        episode_type: "official".into(),
        poster_url: None,
    }]
}

fn official_episode(number: i32) -> EpisodeMetadata {
    EpisodeMetadata {
        tvdb_id: 770_100 + i64::from(number),
        tmdb_id: None,
        episode_number: number,
        name: format!("Fixture Episode {number}"),
        aired: "2026-02-01".into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: number.to_string(),
        contiguous_absolute_number: None,
        season_number: 1,
        image_url: String::new(),
    }
}

fn cour(
    anidb_id: i64,
    season_number: Option<i32>,
    display_title: Option<&str>,
    tvdb_start: i32,
    tvdb_end: i32,
) -> scryer_domain::AnimeCommunitySeason {
    scryer_domain::AnimeCommunitySeason {
        index: 1,
        anidb_id: Some(anidb_id),
        ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
            community_episode_start: 1,
            community_episode_end: Some(tvdb_end - tvdb_start + 1),
            tvdb_season: 1,
            tvdb_episode_start: tvdb_start,
            tvdb_episode_end: Some(tvdb_end),
        }],
        season_number,
        display_title: display_title.map(str::to_string),
        ..Default::default()
    }
}

/// One TVDB season of 24 that the community splits into two cours, the
/// second numbered season 2 by SMG.
fn split_bridge(second_season: Option<i32>) -> scryer_domain::AnimeNumberingBridge {
    scryer_domain::AnimeNumberingBridge {
        generated_on: "2026-01-01".into(),
        seasons: vec![
            cour(61_001, None, None, 1, 12),
            cour(61_002, second_season, Some("Fixture Saga Part 2"), 13, 24),
        ],
        ..Default::default()
    }
}

async fn layout_fixture(tags: Vec<String>) -> (AppUseCase, Arc<MockShowRepo>, Title) {
    let (app, shows, title, _) = layout_fixture_with_user(tags).await;
    (app, shows, title)
}

async fn layout_fixture_with_user(
    tags: Vec<String>,
) -> (AppUseCase, Arc<MockShowRepo>, Title, User) {
    let (app, user) = bootstrap();
    let shows = Arc::new(MockShowRepo::default());
    // A title without files: a numbering save checks for them first.
    let app = app.with_test_overrides(|services| {
        services
            .with_shows(shows.clone())
            .with_media_files(Arc::new(MockMediaFileRepo::default()))
    });
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Fixture Saga".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: scryer_domain::TitleSettings::from_tag_bag(&tags).labels,
                options: scryer_domain::TitleSettings::from_tag_bag(&tags).options,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let episodes = [1, 12, 13, 24].map(official_episode);
    app.create_series_seasons_and_episodes(&title, &long_season(), &episodes, &[], &[])
        .await;
    (app, shows, title, user)
}

async fn layouts(shows: &MockShowRepo) -> Vec<(String, Option<(i32, i32, Option<String>)>)> {
    let mut rows = shows
        .episodes
        .lock()
        .await
        .iter()
        .map(|episode| {
            (
                episode.episode_number.clone().unwrap_or_default(),
                episode.layout.as_ref().map(|layout| {
                    (
                        layout.season_number,
                        layout.episode_number,
                        layout.season_name.clone(),
                    )
                }),
            )
        })
        .collect::<Vec<_>>();
    rows.sort_by_key(|(number, _)| number.parse::<i32>().unwrap_or_default());
    rows
}

fn part_two(episode: i32) -> Option<(i32, i32, Option<String>)> {
    Some((2, episode, Some("Fixture Saga Part 2".into())))
}

#[tokio::test]
async fn a_title_on_official_numbering_never_writes_a_layout() {
    let (app, shows, title) = layout_fixture(vec![]).await;

    app.write_library_layout_after_hydration(&title, Some(&split_bridge(Some(2))))
        .await;

    assert_eq!(shows.layout_writes.load(Ordering::SeqCst), 0);
    assert!(
        layouts(&shows)
            .await
            .iter()
            .all(|(_, layout)| layout.is_none())
    );
    assert!(shows.layout_assignments.lock().await.is_empty());
}

#[tokio::test]
async fn community_numbering_lays_out_numbered_cours_once() {
    let (app, shows, title) = layout_fixture(vec![COMMUNITY_TAG.into()]).await;
    let bridge = split_bridge(Some(2));

    app.write_library_layout_after_hydration(&title, Some(&bridge))
        .await;

    assert_eq!(
        layouts(&shows).await,
        vec![
            ("1".into(), None),
            ("12".into(), None),
            ("13".into(), part_two(1)),
            ("24".into(), part_two(12)),
        ]
    );
    assert_eq!(
        shows.layout_assignments.lock().await[&(title.id.clone(), "community".into())],
        vec![scryer_domain::LayoutSeasonAssignment {
            entry_key: "anidb:61002".into(),
            season_number: 2,
            anidb_id: Some(61_002),
            ..Default::default()
        }]
    );
    assert_eq!(shows.layout_writes.load(Ordering::SeqCst), 1);

    // The same bridge again changes nothing, so nothing is written.
    app.write_library_layout_after_hydration(&title, Some(&bridge))
        .await;
    assert_eq!(shows.layout_writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_frozen_season_survives_smg_renumbering_the_entry() {
    let (app, shows, title) = layout_fixture(vec![COMMUNITY_TAG.into()]).await;
    app.write_library_layout_after_hydration(&title, Some(&split_bridge(Some(2))))
        .await;

    app.write_library_layout_after_hydration(&title, Some(&split_bridge(Some(3))))
        .await;

    let rows = layouts(&shows).await;
    assert_eq!(rows[2], ("13".into(), part_two(1)));
    assert_eq!(rows[3], ("24".into(), part_two(12)));
    assert_eq!(shows.layout_writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_hydration_planned_before_a_switch_to_official_writes_nothing() {
    let (app, shows, title, user) = layout_fixture_with_user(vec![COMMUNITY_TAG.into()]).await;
    app.write_library_layout_after_hydration(&title, Some(&split_bridge(Some(2))))
        .await;
    let writes_before = shows.layout_writes.load(Ordering::SeqCst);

    let official = scryer_domain::TitleSettingsPatch {
        library_numbering: Some(None),
        ..Default::default()
    };
    app.update_title_metadata(&user, &title.id, None, None, Some(official))
        .await
        .expect("switch to official");
    // A hydration that read the title while it was still on Community.
    app.write_library_layout_after_hydration(&title, Some(&split_bridge(Some(2))))
        .await;

    assert_eq!(shows.layout_writes.load(Ordering::SeqCst), writes_before);
    assert_eq!(
        shows.layout_assignments.lock().await[&(title.id.clone(), "community".into())].len(),
        1,
        "a later switch back must reuse the frozen season"
    );
}

#[tokio::test]
async fn without_a_community_bridge_the_frozen_layout_stays() {
    let (app, shows, title) = layout_fixture(vec![COMMUNITY_TAG.into()]).await;
    app.write_library_layout_after_hydration(&title, Some(&split_bridge(Some(2))))
        .await;

    app.write_library_layout_after_hydration(&title, None).await;
    // SMG stops numbering the entry: the frozen season still lays it out.
    app.write_library_layout_after_hydration(&title, Some(&split_bridge(None)))
        .await;

    let rows = layouts(&shows).await;
    assert_eq!(rows[2], ("13".into(), part_two(1)));
    assert_eq!(rows[3], ("24".into(), part_two(12)));
    assert_eq!(shows.layout_writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_season_number_lost_to_another_entry_leaves_its_episodes_official() {
    let (app, shows, title) = layout_fixture(vec![COMMUNITY_TAG.into()]).await;
    // Another writer froze season 2 for a different entry first.
    shows.layout_assignments.lock().await.insert(
        (title.id.clone(), "community".into()),
        vec![scryer_domain::LayoutSeasonAssignment {
            entry_key: "anidb:69999".into(),
            season_number: 2,
            ..Default::default()
        }],
    );

    app.write_library_layout_after_hydration(&title, Some(&split_bridge(Some(2))))
        .await;

    assert!(
        layouts(&shows)
            .await
            .iter()
            .all(|(_, layout)| layout.is_none())
    );
}

#[tokio::test]
async fn switching_to_community_lays_out_from_the_stored_community_bridge() {
    let (app, shows, title) = layout_fixture(vec![COMMUNITY_TAG.into()]).await;
    shows
        .replace_anime_numbering_bridge(&title.id, Some(&split_bridge(Some(2))))
        .await
        .expect("store the bridge");

    app.reconcile_library_layout_after_setting_change(&title, true)
        .await
        .expect("layout written");

    let rows = layouts(&shows).await;
    assert_eq!(rows[2], ("13".into(), part_two(1)));
    assert_eq!(shows.layout_writes.load(Ordering::SeqCst), 1);
}
