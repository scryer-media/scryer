use super::*;

use scryer_domain::LibraryNumbering;

/// Official (season, episode) of each laid-out fixture episode and the
/// community season its bridge entry lays it out under, as episode 1.
const LAID_OUT: [(i32, i32, i32); 3] = [(1, 13, 2), (2, 1, 3), (3, 1, 4)];

/// An episode no bridge entry covers, so both numberings name it S05E01.
const NEUTRAL: (i32, i32) = (5, 1);

struct Fixture {
    title_id: String,
    title_dir: std::path::PathBuf,
    /// Episode id by official (season, episode).
    episodes: HashMap<(i32, i32), String>,
}

async fn detection_context() -> (TestContext, tempfile::TempDir) {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;
    (ctx, media_root)
}

fn bridge() -> scryer_domain::AnimeNumberingBridge {
    scryer_domain::AnimeNumberingBridge {
        generated_on: "2026-01-01".to_string(),
        seasons: LAID_OUT
            .iter()
            .enumerate()
            .map(
                |(index, (season, episode, layout_season))| scryer_domain::AnimeCommunitySeason {
                    index: index as i32 + 1,
                    anidb_id: Some(85_000 + index as i64),
                    titles: vec![format!("Tidewater Lanterns {layout_season}")],
                    ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
                        community_episode_start: 1,
                        community_episode_end: Some(1),
                        tvdb_season: *season,
                        tvdb_episode_start: *episode,
                        tvdb_episode_end: Some(*episode),
                    }],
                    episode_count: Some(1),
                    season_number: Some(*layout_season),
                    ..Default::default()
                },
            )
            .collect(),
        ..Default::default()
    }
}

/// An anime title on Official numbering with no files, its episodes, and,
/// when `with_bridge`, the stored community bridge that lays them out.
async fn seed_title(
    ctx: &TestContext,
    media_root: &std::path::Path,
    name: &str,
    with_bridge: bool,
) -> Fixture {
    // Two fixture titles can share one test database, so each gets its own ids.
    let series_tvdb = if with_bridge { "93107" } else { "93108" };
    let title = create_catalog_title(
        ctx,
        name,
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), series_tvdb.to_string())],
        vec![],
        true,
    )
    .await;
    let title_dir = media_root.join(name);
    std::fs::create_dir_all(&title_dir).expect("create title dir");
    set_title_folder_path(ctx, &title.id, &title_dir).await;
    let mut episodes = HashMap::new();
    let numbers = LAID_OUT
        .iter()
        .map(|(season, episode, _)| (*season, *episode))
        .chain(std::iter::once(NEUTRAL));
    for (season, episode) in numbers {
        let created = ctx
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: None,
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(episode.to_string()),
                season_number: Some(season.to_string()),
                episode_label: None,
                title: Some(format!("Lantern {season}-{episode}")),
                air_date: None,
                duration_seconds: Some(1440),
                has_multi_audio: false,
                has_subtitle: false,
                is_filler: false,
                is_recap: false,
                absolute_number: None,
                contiguous_absolute_number: None,
                overview: None,
                tvdb_id: Some(format!("{series_tvdb}{season}{episode}")),
                tmdb_id: None,
                image_url: None,
                monitored: true,
                created_at: chrono::Utc::now(),
            })
            .await
            .expect("create episode");
        episodes.insert((season, episode), created.id);
    }
    if with_bridge {
        ShowRepository::replace_anime_numbering_bridge(&ctx.shows, &title.id, Some(&bridge()))
            .await
            .expect("store bridge");
    }
    Fixture {
        title_id: title.id,
        title_dir,
        episodes,
    }
}

/// Write one file per (season, episode) name into the title folder and
/// return their paths with their bytes.
fn write_files(fixture: &Fixture, names: &[(i32, i32)]) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    names
        .iter()
        .map(|(season, episode)| {
            let path = fixture.title_dir.join(format!(
                "Tidewater Lanterns - S{season:02}E{episode:02}.mkv"
            ));
            let bytes = format!("lantern {season}-{episode}").into_bytes();
            std::fs::write(&path, &bytes).expect("write episode file");
            (path, bytes)
        })
        .collect()
}

/// Every file is still where it was written, with the same bytes, and the
/// title folder holds nothing else.
fn assert_nothing_moved(fixture: &Fixture, files: &[(std::path::PathBuf, Vec<u8>)]) {
    for (path, bytes) in files {
        assert_eq!(&std::fs::read(path).expect("file stays in place"), bytes);
    }
    let mut on_disk = std::fs::read_dir(&fixture.title_dir)
        .expect("read title dir")
        .map(|entry| entry.expect("dir entry").path())
        .collect::<Vec<_>>();
    on_disk.sort();
    let mut written = files
        .iter()
        .map(|(path, _)| path.clone())
        .collect::<Vec<_>>();
    written.sort();
    assert_eq!(on_disk, written);
}

async fn actor(ctx: &TestContext) -> User {
    ctx.app
        .find_or_create_default_user()
        .await
        .expect("default user")
}

async fn stored_title(ctx: &TestContext, title_id: &str) -> Title {
    ctx.titles
        .get_by_id(title_id)
        .await
        .expect("load title")
        .expect("title exists")
}

async fn numbering_and_mark(ctx: &TestContext, title_id: &str) -> (LibraryNumbering, bool) {
    let tags = stored_title(ctx, title_id).await.tags;
    (
        LibraryNumbering::from_title_tags(&tags),
        scryer_domain::library_layout_applied(&tags),
    )
}

/// The episode each tracked file is linked to, by file path.
async fn links(ctx: &TestContext, title_id: &str) -> HashMap<String, Option<String>> {
    ctx.media_files
        .list_media_files_for_title(title_id)
        .await
        .expect("list media files")
        .into_iter()
        .map(|file| (file.file_path, file.episode_id))
        .collect()
}

fn path_string(path: &std::path::Path) -> String {
    path.to_string_lossy().to_string()
}

/// The pending imports of the anime facet as (id, title id, path, reason).
async fn pending(ctx: &TestContext) -> Vec<(String, String, String, String)> {
    let body = gql(
        ctx,
        r#"
        query PendingAnime {
          pendingImports(facet: ANIME, status: PENDING) {
            items { id titleId path reason }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    body["data"]["pendingImports"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| {
            (
                item["id"].as_str().unwrap_or_default().to_string(),
                item["titleId"].as_str().unwrap_or_default().to_string(),
                item["path"].as_str().unwrap_or_default().to_string(),
                item["reason"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

async fn first_scan(
    ctx: &TestContext,
    fixture: &Fixture,
) -> scryer_application::LibraryScanSummary {
    ctx.app
        .scan_title_library(&actor(ctx).await, &fixture.title_id)
        .await
        .expect("scan the title")
}

#[tokio::test]
async fn a_first_scan_of_officially_named_files_keeps_official_and_marks_it() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    let files = write_files(&fixture, &[(1, 13), (2, 1), (3, 1), NEUTRAL]);

    let summary = first_scan(&ctx, &fixture).await;
    assert_eq!((summary.matched, summary.unmatched), (4, 0));
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Official, true)
    );
    let links = links(&ctx, &fixture.title_id).await;
    for ((path, _), official) in files.iter().zip([(1, 13), (2, 1), (3, 1), NEUTRAL]) {
        assert_eq!(
            links.get(&path_string(path)),
            Some(&Some(fixture.episodes[&official].clone())),
            "{}",
            path.display()
        );
    }
    assert!(pending(&ctx).await.is_empty());
    assert_nothing_moved(&fixture, &files);
}

#[tokio::test]
async fn a_first_scan_of_community_named_files_adopts_community_and_links_by_layout() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    // Named by the layout: S02E01 is official S01E13, and so on.
    let files = write_files(&fixture, &[(2, 1), (3, 1), (4, 1), NEUTRAL]);

    let summary = first_scan(&ctx, &fixture).await;
    assert_eq!((summary.matched, summary.unmatched), (4, 0));
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Community, true)
    );
    let links = links(&ctx, &fixture.title_id).await;
    let expected = [(1, 13), (2, 1), (3, 1), NEUTRAL];
    for ((path, _), official) in files.iter().zip(expected) {
        assert_eq!(
            links.get(&path_string(path)),
            Some(&Some(fixture.episodes[&official].clone())),
            "{}",
            path.display()
        );
    }
    // The layout was written for the adopted numbering.
    let laid_out = ctx
        .shows
        .get_episode_by_id(&fixture.episodes[&(1, 13)])
        .await
        .expect("load episode")
        .expect("episode exists")
        .layout
        .expect("the episode is laid out");
    assert_eq!((laid_out.season_number, laid_out.episode_number), (2, 1));
    assert!(pending(&ctx).await.is_empty());
    assert_nothing_moved(&fixture, &files);
}

#[tokio::test]
async fn telling_files_that_disagree_wait_for_a_choice_and_link_nothing() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    // S01E13 only exists officially, S04E01 only in the layout.
    let files = write_files(&fixture, &[(1, 13), (4, 1), NEUTRAL]);

    let summary = first_scan(&ctx, &fixture).await;
    // The held files are one pending item.
    assert_eq!(
        (summary.scanned, summary.matched, summary.unmatched),
        (3, 0, 1)
    );
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Official, false)
    );
    assert!(links(&ctx, &fixture.title_id).await.is_empty());
    let pending = pending(&ctx).await;
    assert_eq!(pending.len(), 1, "{pending:?}");
    assert_eq!(pending[0].1, fixture.title_id);
    assert_eq!(pending[0].3, "library_layout_choice_required");
    assert_nothing_moved(&fixture, &files);

    // A rescan holds them again under the same single row.
    first_scan(&ctx, &fixture).await;
    assert!(links(&ctx, &fixture.title_id).await.is_empty());
    assert_eq!(self::pending(&ctx).await, pending);
}

#[tokio::test]
async fn colliding_names_with_no_telling_file_wait_for_a_choice() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    // S02E01 and S03E01 name one episode officially and another by layout.
    let files = write_files(&fixture, &[(2, 1), (3, 1)]);

    let summary = first_scan(&ctx, &fixture).await;
    assert_eq!((summary.matched, summary.unmatched), (0, 1));
    assert!(links(&ctx, &fixture.title_id).await.is_empty());
    let pending = pending(&ctx).await;
    assert_eq!(pending.len(), 1, "{pending:?}");
    assert_eq!(pending[0].3, "library_layout_choice_required");
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Official, false)
    );
    assert_nothing_moved(&fixture, &files);
}

#[tokio::test]
async fn one_stray_file_cannot_decide_against_many() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    // One official-only name against one layout-only name is a tie.
    let files = write_files(&fixture, &[(1, 13), (4, 1)]);
    let summary = first_scan(&ctx, &fixture).await;
    assert_eq!(summary.matched, 0, "a tie decides nothing");
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Official, false)
    );
    assert_nothing_moved(&fixture, &files);
}

/// Put a fixture title on Community numbering while it has no files, the way
/// the Edit page does. That records the mark, with nothing on disk yet.
async fn pin_community_without_files(ctx: &TestContext, fixture: &Fixture) {
    let tags = stored_title(ctx, &fixture.title_id).await.tags;
    let tags = tags
        .into_iter()
        .filter(|tag| !tag.starts_with(scryer_domain::LIBRARY_NUMBERING_TAG_PREFIX))
        .chain(std::iter::once(format!(
            "{}community",
            scryer_domain::LIBRARY_NUMBERING_TAG_PREFIX
        )))
        .collect();
    ctx.app
        .update_title_metadata(&actor(ctx).await, &fixture.title_id, None, None, Some(tags))
        .await
        .expect("pin community");
    assert_eq!(
        numbering_and_mark(ctx, &fixture.title_id).await,
        (LibraryNumbering::Community, true)
    );
}

#[tokio::test]
async fn the_mark_on_a_title_without_files_does_not_decide_its_first_scan() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    pin_community_without_files(&ctx, &fixture).await;
    // S01E13 exists only in the official numbering.
    let files = write_files(&fixture, &[(1, 13), NEUTRAL]);

    let summary = first_scan(&ctx, &fixture).await;
    assert_eq!((summary.matched, summary.unmatched), (2, 0));
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Official, true)
    );
    let links = links(&ctx, &fixture.title_id).await;
    for ((path, _), official) in files.iter().zip([(1, 13), NEUTRAL]) {
        assert_eq!(
            links.get(&path_string(path)),
            Some(&Some(fixture.episodes[&official].clone())),
            "{}",
            path.display()
        );
    }
    assert!(pending(&ctx).await.is_empty());
    assert_nothing_moved(&fixture, &files);
}

#[tokio::test]
async fn colliding_names_on_a_marked_title_without_files_wait_for_a_choice() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    pin_community_without_files(&ctx, &fixture).await;
    let files = write_files(&fixture, &[(2, 1), (3, 1)]);

    let summary = first_scan(&ctx, &fixture).await;
    assert_eq!((summary.matched, summary.unmatched), (0, 1));
    assert!(links(&ctx, &fixture.title_id).await.is_empty());
    let pending = pending(&ctx).await;
    assert_eq!(pending.len(), 1, "{pending:?}");
    assert_eq!(pending[0].3, "library_layout_choice_required");
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Community, true)
    );
    assert_nothing_moved(&fixture, &files);
}

#[tokio::test]
async fn a_first_scan_that_adopts_a_numbering_clears_the_titles_choice() {
    use scryer_application::LibraryScanUnmatchedItemRepository as _;
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    // A choice row left from earlier, anchored outside the title folder so
    // the scan's own reconciliation of the folder cannot be what removes it.
    let title = stored_title(&ctx, &fixture.title_id).await;
    let now = chrono::Utc::now().to_rfc3339();
    ctx.library_scan_unmatched
        .upsert_library_scan_unmatched_item(&scryer_application::LibraryScanUnmatchedItem {
            id: Id::new().0,
            library_id: title.library_id.clone(),
            facet: MediaFacet::Anime,
            status: scryer_application::PendingImportStatus::Pending,
            title_id: Some(fixture.title_id.clone()),
            scan_session_id: "earlier-scan".to_string(),
            scan_root: path_string(media_root.path()),
            item_path: path_string(&media_root.path().join("Tidewater Lanterns - held.mkv")),
            display_name: "Tidewater Lanterns - held.mkv".to_string(),
            query: "Tidewater Lanterns".to_string(),
            year_hint: None,
            reason_code: "library_layout_choice_required".to_string(),
            error_message: None,
            search_attempts: Vec::new(),
            size_bytes: None,
            linked_target: None,
            created_at: now.clone(),
            updated_at: now,
        })
        .await
        .expect("insert the earlier choice");
    assert_eq!(pending(&ctx).await.len(), 1);

    let files = write_files(&fixture, &[(1, 13), NEUTRAL]);
    first_scan(&ctx, &fixture).await;
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Official, true)
    );
    assert!(pending(&ctx).await.is_empty());
    assert_nothing_moved(&fixture, &files);
}

#[tokio::test]
async fn the_switch_clears_the_titles_choice() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    let files = write_files(&fixture, &[(2, 1), (3, 1)]);
    first_scan(&ctx, &fixture).await;
    assert_eq!(pending(&ctx).await.len(), 1);

    // The held files are not linked, so the switch saves with no rename.
    let result = ctx
        .app
        .apply_library_numbering_switch(
            &actor(&ctx).await,
            &fixture.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
            "",
        )
        .await
        .expect("switch a title without files");
    assert!(result.rename.is_none());
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Community, true)
    );
    assert!(pending(&ctx).await.is_empty());
    assert_nothing_moved(&fixture, &files);
}

/// Without a layout, or with only names both numberings read the same, the
/// first scan links exactly as it did before it judged numberings.
#[tokio::test]
async fn a_first_scan_with_nothing_to_tell_links_as_it_always_has() {
    let (ctx, media_root) = detection_context().await;
    let with_bridge = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    let without_bridge = seed_title(&ctx, media_root.path(), "Saltmarsh Beacons", false).await;
    let neutral_files = write_files(&with_bridge, &[NEUTRAL]);
    // With no bridge the colliding names are plain official names.
    let plain_files = write_files(&without_bridge, &[(2, 1), (3, 1), NEUTRAL]);
    let neutral = first_scan(&ctx, &with_bridge).await;
    let plain = first_scan(&ctx, &without_bridge).await;
    assert_eq!((neutral.matched, neutral.unmatched), (1, 0));
    assert_eq!((plain.matched, plain.unmatched), (3, 0));
    // The scan still records what it always has (a flat folder, say), but
    // nothing about the numbering.
    for title_id in [&with_bridge.title_id, &without_bridge.title_id] {
        assert_eq!(
            numbering_and_mark(&ctx, title_id).await,
            (LibraryNumbering::Official, false)
        );
        let tags = stored_title(&ctx, title_id).await.tags;
        assert!(
            !tags
                .iter()
                .any(|tag| tag.starts_with(scryer_domain::LIBRARY_NUMBERING_TAG_PREFIX)),
            "{tags:?}"
        );
    }
    let neutral_links = links(&ctx, &with_bridge.title_id).await;
    assert_eq!(
        neutral_links.get(&path_string(&neutral_files[0].0)),
        Some(&Some(with_bridge.episodes[&NEUTRAL].clone()))
    );
    let plain_links = links(&ctx, &without_bridge.title_id).await;
    for ((path, _), official) in plain_files.iter().zip([(2, 1), (3, 1), NEUTRAL]) {
        assert_eq!(
            plain_links.get(&path_string(path)),
            Some(&Some(without_bridge.episodes[&official].clone()))
        );
    }
    assert!(pending(&ctx).await.is_empty());
    assert_nothing_moved(&with_bridge, &neutral_files);
    assert_nothing_moved(&without_bridge, &plain_files);
}

async fn choose(ctx: &TestContext, pending_import_id: &str, numbering: &str) -> serde_json::Value {
    gql(
        ctx,
        r#"
        mutation Choose($input: ChoosePendingImportLibraryNumberingInput!) {
          choosePendingImportLibraryNumbering(input: $input) {
            title { id }
          }
        }
        "#,
        json!({ "input": { "pendingImportId": pending_import_id, "libraryNumbering": numbering } }),
    )
    .await
}

#[tokio::test]
async fn choosing_community_saves_it_marks_it_and_links_the_held_files_by_layout() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    let files = write_files(&fixture, &[(2, 1), (3, 1)]);
    first_scan(&ctx, &fixture).await;
    let held = pending(&ctx).await;
    assert_eq!(held.len(), 1);

    let body = choose(&ctx, &held[0].0, "COMMUNITY").await;
    assert_no_errors(&body);
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Community, true)
    );
    let links = links(&ctx, &fixture.title_id).await;
    assert_eq!(
        links.get(&path_string(&files[0].0)),
        Some(&Some(fixture.episodes[&(1, 13)].clone()))
    );
    assert_eq!(
        links.get(&path_string(&files[1].0)),
        Some(&Some(fixture.episodes[&(2, 1)].clone()))
    );
    assert!(pending(&ctx).await.is_empty());
    assert_nothing_moved(&fixture, &files);

    // The row is gone, so choosing again has nothing to act on.
    let again = choose(&ctx, &held[0].0, "OFFICIAL").await;
    assert!(again["errors"].is_array(), "{again}");
}

#[tokio::test]
async fn choosing_official_marks_it_and_links_the_held_files_officially() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    let files = write_files(&fixture, &[(2, 1), (3, 1)]);
    first_scan(&ctx, &fixture).await;
    let held = pending(&ctx).await;
    assert_eq!(held.len(), 1);

    let body = choose(&ctx, &held[0].0, "OFFICIAL").await;
    assert_no_errors(&body);
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Official, true)
    );
    let links = links(&ctx, &fixture.title_id).await;
    assert_eq!(
        links.get(&path_string(&files[0].0)),
        Some(&Some(fixture.episodes[&(2, 1)].clone()))
    );
    assert_eq!(
        links.get(&path_string(&files[1].0)),
        Some(&Some(fixture.episodes[&(3, 1)].clone()))
    );
    assert!(pending(&ctx).await.is_empty());
    assert_nothing_moved(&fixture, &files);

    // A later rescan leaves the choice as it is.
    first_scan(&ctx, &fixture).await;
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Official, true)
    );
    assert!(self::pending(&ctx).await.is_empty());
}

#[tokio::test]
async fn choosing_a_numbering_for_another_kind_of_pending_import_is_refused() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", false).await;
    let stray = fixture
        .title_dir
        .join("Tidewater Lanterns - bonus feature.mkv");
    std::fs::write(&stray, b"lantern bonus").expect("write stray file");
    first_scan(&ctx, &fixture).await;
    let rows = pending(&ctx).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_ne!(rows[0].3, "library_layout_choice_required");

    let body = choose(&ctx, &rows[0].0, "COMMUNITY").await;
    assert_eq!(
        body["errors"][0]["extensions"]["reason"], "LIBRARY_NUMBERING_CHOICE_NOT_PENDING",
        "{body}"
    );
    assert_eq!(
        numbering_and_mark(&ctx, &fixture.title_id).await,
        (LibraryNumbering::Official, false)
    );
}

#[tokio::test]
async fn choosing_a_numbering_for_a_turned_off_facet_is_refused() {
    let (ctx, media_root) = detection_context().await;
    let fixture = seed_title(&ctx, media_root.path(), "Tidewater Lanterns", true).await;
    let files = write_files(&fixture, &[(2, 1), (3, 1)]);
    first_scan(&ctx, &fixture).await;
    let held = pending(&ctx).await;
    assert_eq!(held.len(), 1);
    let before = numbering_and_mark(&ctx, &fixture.title_id).await;

    ctx.settings_store
        .upsert_setting_value(
            "system",
            "ui.disabled_facets",
            None,
            r#"["anime"]"#.to_string(),
            "integration_test",
            None,
        )
        .await
        .expect("turn the anime facet off");

    let body = choose(&ctx, &held[0].0, "COMMUNITY").await;
    assert_eq!(
        body["errors"][0]["extensions"]["reason"], "SETTINGS_FACET_DISABLED",
        "{body}"
    );
    assert_eq!(numbering_and_mark(&ctx, &fixture.title_id).await, before);
    assert_nothing_moved(&fixture, &files);
}
