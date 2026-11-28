use super::*;

use scryer_domain::LibraryNumbering;

const CHAIN_TEMPLATE: &str = "{title} - S{season:2}E{episode:2}.{ext}";

/// Official (season, episode) of each fixture episode and the community
/// season its bridge entry lays it out under, as episode 1.
const CHAIN: [(i32, i32, i32); 3] = [(1, 13, 2), (2, 1, 3), (3, 1, 4)];

struct ChainTitle {
    title_id: String,
    /// One `(episode_id, file_id)` per entry of [`CHAIN`], in order.
    files: Vec<(String, String)>,
}

async fn renaming_context() -> (TestContext, tempfile::TempDir) {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;
    let body = gql(
        &ctx,
        r#"
        mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
          updateMediaSettings(input: $input) { renameTemplate }
        }
        "#,
        json!({ "input": { "scope": "ANIME", "renameTemplate": CHAIN_TEMPLATE } }),
    )
    .await;
    assert_no_errors(&body);
    (ctx, media_root)
}

fn chain_bridge() -> scryer_domain::AnimeNumberingBridge {
    scryer_domain::AnimeNumberingBridge {
        generated_on: "2026-01-01".to_string(),
        seasons: CHAIN
            .iter()
            .enumerate()
            .map(
                |(index, (season, episode, layout_season))| scryer_domain::AnimeCommunitySeason {
                    index: index as i32 + 1,
                    anidb_id: Some(84_000 + index as i64),
                    titles: vec![format!("Harbor Lights {layout_season}")],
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

/// An anime title on Official numbering with one file per [`CHAIN`] episode,
/// renamed to the template's official paths, and a stored bridge under which
/// Community numbering moves each file onto the next one's path.
async fn seed_chain_title(ctx: &TestContext, media_root: &std::path::Path) -> ChainTitle {
    let title = create_catalog_title(
        ctx,
        "Harbor Lights",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "93041".to_string())],
        vec![],
        true,
    )
    .await;
    let title_dir = media_root.join("Harbor Lights");
    std::fs::create_dir_all(&title_dir).expect("create title dir");
    set_title_folder_path(ctx, &title.id, &title_dir).await;
    let mut files = Vec::new();
    for (season, episode, _) in CHAIN {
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
                title: Some(format!("Beacon {season}-{episode}")),
                air_date: None,
                duration_seconds: Some(1440),
                has_multi_audio: false,
                has_subtitle: false,
                is_filler: false,
                is_recap: false,
                absolute_number: None,
                contiguous_absolute_number: None,
                overview: None,
                tvdb_id: Some(format!("9304{season}{episode}")),
                tmdb_id: None,
                image_url: None,
                monitored: true,
                created_at: chrono::Utc::now(),
            })
            .await
            .expect("create episode");
        let file_path = title_dir.join(format!("harbor.lights.{season}x{episode}.mkv"));
        std::fs::write(&file_path, episode_bytes(season, episode)).expect("write episode file");
        let file_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: file_path.to_string_lossy().to_string(),
                size_bytes: 9,
                quality_label: Some("1080p".to_string()),
                ..Default::default()
            })
            .await
            .expect("insert episode file");
        ctx.link_primary_file_to_episode(&title.id, &file_id, &created.id)
            .await
            .expect("link episode file");
        files.push((created.id, file_id));
    }
    ShowRepository::replace_anime_numbering_bridge(&ctx.shows, &title.id, Some(&chain_bridge()))
        .await
        .expect("store bridge");

    let actor = default_actor(ctx).await;
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Anime)
        .await
        .expect("preview official rename");
    let placed = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Anime, &preview.fingerprint)
        .await
        .expect("apply official rename");
    assert_eq!((placed.applied, placed.failed), (3, 0));
    ChainTitle {
        title_id: title.id,
        files,
    }
}

fn episode_bytes(season: i32, episode: i32) -> Vec<u8> {
    format!("beacon {season}-{episode}").into_bytes()
}

async fn default_actor(ctx: &TestContext) -> User {
    ctx.app
        .find_or_create_default_user()
        .await
        .expect("default user")
}

async fn file_path_of(ctx: &TestContext, file_id: &str) -> String {
    ctx.media_files
        .get_media_file_by_id(file_id)
        .await
        .expect("load media file")
        .expect("media file present")
        .file_path
}

async fn file_paths(ctx: &TestContext, chain: &ChainTitle) -> Vec<String> {
    let mut paths = Vec::new();
    for (_, file_id) in &chain.files {
        paths.push(file_path_of(ctx, file_id).await);
    }
    paths
}

async fn stored_title(ctx: &TestContext, title_id: &str) -> Title {
    ctx.titles
        .get_by_id(title_id)
        .await
        .expect("load title")
        .expect("title exists")
}

async fn numbering_of(ctx: &TestContext, title_id: &str) -> LibraryNumbering {
    LibraryNumbering::from_title_tags(&stored_title(ctx, title_id).await.tags)
}

async fn layout_applied(ctx: &TestContext, title_id: &str) -> bool {
    scryer_domain::library_layout_applied(&stored_title(ctx, title_id).await.tags)
}

/// The files on disk and their rows are where the official rename left them.
async fn assert_files_unmoved(ctx: &TestContext, chain: &ChainTitle, paths: &[String]) {
    assert_eq!(&file_paths(ctx, chain).await, paths);
    for ((season, episode, _), path) in CHAIN.iter().zip(paths) {
        assert_eq!(
            std::fs::read(path).expect("read episode file"),
            episode_bytes(*season, *episode)
        );
    }
}

/// Where the switch to Community would move the chain's last file, which
/// is the one path nothing else is leaving.
async fn chain_head_destination(
    ctx: &TestContext,
    actor: &User,
    chain: &ChainTitle,
    before: &[String],
) -> std::path::PathBuf {
    let plan = ctx
        .app
        .preview_library_numbering_switch(
            actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
        )
        .await
        .expect("preview the switch");
    let head = plan
        .items
        .iter()
        .find(|item| item.current_path == before[2])
        .and_then(|item| item.proposed_path.clone())
        .expect("the head of the chain moves");
    std::path::PathBuf::from(head)
}

fn community_tags(tags: &[String]) -> Vec<String> {
    let mut tags = tags
        .iter()
        .filter(|tag| !tag.starts_with("scryer:library-numbering:"))
        .cloned()
        .collect::<Vec<_>>();
    tags.push("scryer:library-numbering:community".to_string());
    tags
}

#[tokio::test]
async fn a_plain_update_cannot_change_the_numbering_of_a_title_with_files() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let tags = stored_title(&ctx, &chain.title_id).await.tags;

    let error = ctx
        .app
        .update_title_metadata(
            &actor,
            &chain.title_id,
            None,
            None,
            Some(community_tags(&tags)),
        )
        .await
        .expect_err("a title with files keeps its numbering");
    assert_eq!(
        error.validation_reason(),
        Some("LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME")
    );
    assert_eq!(
        numbering_of(&ctx, &chain.title_id).await,
        LibraryNumbering::Official
    );

    // The store refuses it on its own too, in the write's transaction.
    let error = ctx
        .titles
        .update_metadata(
            &chain.title_id,
            None,
            None,
            Some(community_tags(&tags)),
            None,
        )
        .await
        .expect_err("the store keeps the numbering of a title with files");
    assert_eq!(
        error.validation_reason(),
        Some("LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME")
    );
    assert_eq!(
        numbering_of(&ctx, &chain.title_id).await,
        LibraryNumbering::Official
    );

    // A save that leaves the numbering as it is still goes through.
    ctx.app
        .update_title_metadata(&actor, &chain.title_id, None, None, Some(tags))
        .await
        .expect("an unchanged numbering saves");
}

#[tokio::test]
async fn the_switch_preview_plans_the_proposed_numbering_and_changes_nothing() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;

    let plan = ctx
        .app
        .preview_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
        )
        .await
        .expect("preview the switch");
    assert_eq!(plan.renamable, 3);
    for (index, current) in before.iter().enumerate() {
        let item = plan
            .items
            .iter()
            .find(|item| &item.current_path == current)
            .expect("every file is planned");
        let layout_season = CHAIN[index].2;
        let proposed = item.proposed_path.as_deref().expect("a destination");
        assert!(
            proposed.ends_with(&format!("Harbor Lights - S{layout_season:02}E01.mkv")),
            "{proposed}"
        );
        // Each file but the last moves onto the next one's path.
        if let Some(next) = before.get(index + 1) {
            assert_eq!(proposed, next);
        }
    }

    // The preview is a read: the setting, the layout and the files stay.
    let title = stored_title(&ctx, &chain.title_id).await;
    assert_eq!(
        LibraryNumbering::from_title_tags(&title.tags),
        LibraryNumbering::Official
    );
    for (episode_id, _) in &chain.files {
        let episode = ctx
            .shows
            .get_episode_by_id(episode_id)
            .await
            .expect("load episode")
            .expect("episode exists");
        assert_eq!(episode.layout, None);
    }
    assert_files_unmoved(&ctx, &chain, &before).await;

    // The ordinary preview still plans the stored numbering: nothing to do.
    let current = ctx
        .app
        .preview_rename_for_title(&actor, &chain.title_id, MediaFacet::Anime)
        .await
        .expect("preview stored numbering");
    assert_eq!(current.renamable, 0);
}

#[tokio::test]
async fn a_switch_applies_a_three_link_chain_and_marks_the_layout() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;
    let plan = ctx
        .app
        .preview_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
        )
        .await
        .expect("preview the switch");

    let result = ctx
        .app
        .apply_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
            &plan.fingerprint,
        )
        .await
        .expect("apply the switch");
    let rename = result.rename.expect("the files were renamed");
    assert_eq!((rename.applied, rename.failed), (3, 0));
    assert_eq!(
        LibraryNumbering::from_title_tags(&result.title.tags),
        LibraryNumbering::Community
    );
    assert!(layout_applied(&ctx, &chain.title_id).await);

    let after = file_paths(&ctx, &chain).await;
    for (index, (season, episode, layout_season)) in CHAIN.iter().enumerate() {
        assert!(
            after[index].ends_with(&format!("Harbor Lights - S{layout_season:02}E01.mkv")),
            "{}",
            after[index]
        );
        assert_eq!(
            std::fs::read(&after[index]).expect("read moved file"),
            episode_bytes(*season, *episode)
        );
    }
    assert!(
        !std::path::Path::new(&before[0]).exists(),
        "the chain's tail path is left empty"
    );
}

#[tokio::test]
async fn a_switch_against_a_stale_plan_changes_nothing() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;

    let error = ctx
        .app
        .apply_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
            "not-the-plan",
        )
        .await
        .expect_err("a stale plan is refused");
    assert_eq!(error.validation_reason(), Some("LIBRARY_RENAME_STALE_PLAN"));
    assert_eq!(
        numbering_of(&ctx, &chain.title_id).await,
        LibraryNumbering::Official
    );
    assert_files_unmoved(&ctx, &chain, &before).await;
}

#[tokio::test]
async fn a_switch_whose_plan_has_a_collision_is_refused_and_changes_nothing() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;

    // Another title's tracked file already sits where the head of the chain
    // would go, so that file cannot move and neither can the files behind it.
    let head = chain_head_destination(&ctx, &actor, &chain, &before).await;
    std::fs::create_dir_all(head.parent().expect("season folder")).expect("create season");
    std::fs::write(&head, b"another title").expect("write occupant");
    let other = create_catalog_title(
        &ctx,
        "Quiet Lantern",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "93042".to_string())],
        vec![],
        true,
    )
    .await;
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: other.id.clone(),
            file_path: head.to_string_lossy().to_string(),
            size_bytes: 13,
            ..Default::default()
        })
        .await
        .expect("insert occupant row");

    let plan = ctx
        .app
        .preview_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
        )
        .await
        .expect("preview the switch");
    assert!(
        plan.items
            .iter()
            .any(|item| item.collision || item.episode_collision.is_some()),
        "the preview shows the collision"
    );
    let error = ctx
        .app
        .apply_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
            &plan.fingerprint,
        )
        .await
        .expect_err("a blocked plan is refused");
    assert_eq!(
        error.validation_reason(),
        Some("LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED")
    );
    assert_eq!(
        numbering_of(&ctx, &chain.title_id).await,
        LibraryNumbering::Official
    );
    assert_files_unmoved(&ctx, &chain, &before).await;
    assert_eq!(
        std::fs::read(&head).expect("read occupant"),
        b"another title"
    );
}

#[tokio::test]
async fn a_title_without_files_switches_with_no_rename() {
    let (ctx, _media_root) = renaming_context().await;
    let title = create_catalog_title(
        &ctx,
        "Lantern Quay",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "93043".to_string())],
        vec![],
        true,
    )
    .await;
    let actor = default_actor(&ctx).await;

    let result = ctx
        .app
        .apply_library_numbering_switch(
            &actor,
            &title.id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
            "",
        )
        .await
        .expect("a title without files switches directly");
    assert!(result.rename.is_none());
    assert_eq!(
        numbering_of(&ctx, &title.id).await,
        LibraryNumbering::Community
    );
    assert!(layout_applied(&ctx, &title.id).await);

    // The plain update is open to it too.
    let tags = stored_title(&ctx, &title.id)
        .await
        .tags
        .into_iter()
        .filter(|tag| !tag.starts_with("scryer:library-numbering:"))
        .collect::<Vec<_>>();
    ctx.app
        .update_title_metadata(&actor, &title.id, None, None, Some(tags))
        .await
        .expect("a title without files saves its numbering directly");
    assert_eq!(
        numbering_of(&ctx, &title.id).await,
        LibraryNumbering::Official
    );
}

#[tokio::test]
async fn a_switch_whose_rename_fails_part_way_keeps_the_setting_and_leaves_the_mark_unset() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;
    let plan = ctx
        .app
        .preview_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
        )
        .await
        .expect("preview the switch");
    // Planning reads only the catalog, so a file that appears at the head of
    // the chain afterwards is found at apply: that file cannot move, and the
    // files waiting on its path stay too.
    let head = plan
        .items
        .iter()
        .find(|item| item.current_path == before[2])
        .and_then(|item| item.proposed_path.clone())
        .expect("the head of the chain moves");
    let head = std::path::PathBuf::from(head);
    std::fs::create_dir_all(head.parent().expect("season folder")).expect("create season");
    std::fs::write(&head, b"untracked").expect("write untracked file");

    let result = ctx
        .app
        .apply_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
            &plan.fingerprint,
        )
        .await
        .expect("the switch saves and attempts the rename");
    let rename = result.rename.expect("a rename ran");
    assert_eq!(rename.applied, 0);
    assert_eq!(
        LibraryNumbering::from_title_tags(&result.title.tags),
        LibraryNumbering::Community
    );
    assert!(!layout_applied(&ctx, &chain.title_id).await);
    assert_files_unmoved(&ctx, &chain, &before).await;
    assert_eq!(std::fs::read(&head).expect("read untracked"), b"untracked");

    // A later rename of the stored numbering finishes the switch once the
    // destination is free.
    std::fs::remove_file(&head).expect("clear the fixture's untracked file");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &chain.title_id, MediaFacet::Anime)
        .await
        .expect("preview the stored numbering");
    let finished = ctx
        .app
        .apply_rename_for_title(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            &preview.fingerprint,
        )
        .await
        .expect("apply the rename");
    assert_eq!((finished.applied, finished.failed), (3, 0));
    assert!(layout_applied(&ctx, &chain.title_id).await);
}
