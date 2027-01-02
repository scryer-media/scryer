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
    stored_title(ctx, title_id)
        .await
        .options
        .effective_library_numbering()
}

async fn layout_applied(ctx: &TestContext, title_id: &str) -> bool {
    stored_title(ctx, title_id)
        .await
        .options
        .library_layout_applied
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

fn numbering_patch(numbering: LibraryNumbering) -> scryer_domain::TitleSettingsPatch {
    scryer_domain::TitleSettingsPatch {
        library_numbering: Some(Some(numbering)),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_plain_update_cannot_change_the_numbering_of_a_title_with_files() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;

    let error = ctx
        .app
        .update_title_metadata(
            &actor,
            &chain.title_id,
            None,
            None,
            Some(numbering_patch(LibraryNumbering::Community)),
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
            Some(numbering_patch(LibraryNumbering::Community)),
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
        .update_title_metadata(
            &actor,
            &chain.title_id,
            None,
            None,
            Some(numbering_patch(LibraryNumbering::Official)),
        )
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
        title.options.effective_library_numbering(),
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
        result.title.options.effective_library_numbering(),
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

/// When the community layout cannot be written, the switch stops before the
/// rename: no file moves and the title is not recorded as following a layout
/// it does not have.
#[tokio::test]
async fn a_switch_whose_layout_cannot_be_written_moves_nothing() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;
    let numbering_before = numbering_of(&ctx, &chain.title_id).await;
    let applied_before = layout_applied(&ctx, &chain.title_id).await;
    assert_ne!(numbering_before, LibraryNumbering::Community);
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
    sqlx::raw_sql(
        "CREATE TRIGGER reject_layout_write BEFORE INSERT ON title_library_layout_assignments \
         BEGIN SELECT RAISE(ABORT, 'synthetic layout failure'); END",
    )
    .execute(ctx.db.pool())
    .await
    .expect("install the failing trigger");

    let updates_before = title_updated_events(&ctx, &chain.title_id).await;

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
        .expect_err("the layout could not be written");

    assert_eq!(
        error
            .validation_reason()
            .and_then(scryer_application::LibraryReason::parse),
        Some(scryer_application::LibraryReason::LayoutNotWritten)
    );
    assert_eq!(
        numbering_of(&ctx, &chain.title_id).await,
        numbering_before,
        "a refused switch leaves the numbering as it was"
    );
    assert_eq!(layout_applied(&ctx, &chain.title_id).await, applied_before);
    assert_eq!(
        title_updated_events(&ctx, &chain.title_id).await,
        updates_before + 2,
        "the save and the restore that undoes it are each recorded"
    );
    assert_eq!(file_paths(&ctx, &chain).await, before);
    for path in &before {
        assert!(std::path::Path::new(path).exists(), "{path}");
    }
}

/// When the previous numbering is put back but its record that the files
/// follow the layout is not, the restore still counts: the call is refused as
/// a layout not written, and the restore is recorded.
#[tokio::test]
async fn a_restore_that_cannot_put_back_the_applied_record_still_restores_the_numbering() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;
    let numbering_before = numbering_of(&ctx, &chain.title_id).await;
    assert_ne!(numbering_before, LibraryNumbering::Community);
    ctx.titles
        .set_library_layout_applied(&chain.title_id)
        .await
        .expect("record that the files follow the layout");
    assert!(layout_applied(&ctx, &chain.title_id).await);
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
    sqlx::raw_sql(
        "CREATE TRIGGER reject_layout_write BEFORE INSERT ON title_library_layout_assignments \
         BEGIN SELECT RAISE(ABORT, 'synthetic layout failure'); END; \
         CREATE TRIGGER reject_applied_record \
         BEFORE UPDATE OF library_layout_applied ON titles \
         WHEN NEW.library_layout_applied = 1 AND OLD.library_layout_applied = 0 \
         BEGIN SELECT RAISE(ABORT, 'synthetic applied record failure'); END",
    )
    .execute(ctx.db.pool())
    .await
    .expect("install the failing triggers");
    let updates_before = title_updated_events(&ctx, &chain.title_id).await;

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
        .expect_err("the layout could not be written");

    assert_eq!(
        error
            .validation_reason()
            .and_then(scryer_application::LibraryReason::parse),
        Some(scryer_application::LibraryReason::LayoutNotWritten)
    );
    assert_eq!(
        numbering_of(&ctx, &chain.title_id).await,
        numbering_before,
        "the previous numbering is back"
    );
    assert!(!layout_applied(&ctx, &chain.title_id).await);
    assert_eq!(
        title_updated_events(&ctx, &chain.title_id).await,
        updates_before + 2,
        "the save and the restore are each recorded"
    );
    assert_eq!(file_paths(&ctx, &chain).await, before);
}

/// When the previous numbering cannot be put back either, the refusal says
/// so: the new numbering stays saved without its layout, and no file moves.
#[tokio::test]
async fn a_switch_whose_numbering_cannot_be_put_back_says_so() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;
    assert_ne!(
        numbering_of(&ctx, &chain.title_id).await,
        LibraryNumbering::Community
    );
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
    sqlx::raw_sql(
        "CREATE TRIGGER reject_layout_write BEFORE INSERT ON title_library_layout_assignments \
         BEGIN SELECT RAISE(ABORT, 'synthetic layout failure'); END; \
         CREATE TRIGGER reject_numbering_restore \
         BEFORE UPDATE OF library_numbering ON titles \
         WHEN OLD.library_numbering = 'community' \
          AND NEW.library_numbering IS NOT 'community' \
         BEGIN SELECT RAISE(ABORT, 'synthetic restore failure'); END",
    )
    .execute(ctx.db.pool())
    .await
    .expect("install the failing triggers");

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
        .expect_err("neither the layout nor the restore could be written");

    assert_eq!(
        error
            .validation_reason()
            .and_then(scryer_application::LibraryReason::parse),
        Some(scryer_application::LibraryReason::NumberingRestoreFailed)
    );
    assert_eq!(
        numbering_of(&ctx, &chain.title_id).await,
        LibraryNumbering::Community,
        "the new numbering stays saved"
    );
    assert!(!layout_applied(&ctx, &chain.title_id).await);
    assert_eq!(file_paths(&ctx, &chain).await, before);
    for path in &before {
        assert!(std::path::Path::new(path).exists(), "{path}");
    }
}

/// The community layout writes a hydration would make for `bridge`, planned
/// the way the hydration's layout write plans them. With `only_changed`,
/// episodes whose stored layout already matches are left out, as that write
/// leaves them out.
async fn community_layout_write(
    ctx: &TestContext,
    title_id: &str,
    bridge: &scryer_domain::AnimeNumberingBridge,
    only_changed: bool,
) -> (
    Vec<scryer_domain::LayoutSeasonRekey>,
    Vec<scryer_domain::LayoutSeasonAssignment>,
    Vec<scryer_application::EpisodeLayoutWrite>,
) {
    let episodes = ctx
        .shows
        .list_episodes_for_title(title_id)
        .await
        .expect("list episodes");
    let frozen = ctx
        .shows
        .list_layout_season_assignments(title_id, "community")
        .await
        .expect("list frozen seasons");
    let planned = episodes
        .iter()
        .map(|episode| scryer_domain::CommunityLayoutEpisode {
            id: &episode.id,
            season_number: episode.season_number.as_deref(),
            episode_number: episode.episode_number.as_deref(),
        })
        .collect::<Vec<_>>();
    let mut plan = scryer_domain::plan_community_layout(Some(bridge), &planned, &frozen);
    let writes = episodes
        .iter()
        .filter_map(|episode| {
            let layout = plan.layouts.remove(&episode.id).flatten();
            (!only_changed || episode.layout != layout).then(|| {
                scryer_application::EpisodeLayoutWrite {
                    episode_id: episode.id.clone(),
                    entry_key: layout
                        .as_ref()
                        .and_then(|_| plan.episode_entry_keys.get(&episode.id).cloned()),
                    layout,
                }
            })
        })
        .collect();
    (plan.rekeyed, plan.new_assignments, writes)
}

async fn write_community_layout(
    ctx: &TestContext,
    title_id: &str,
    bridge: &scryer_domain::AnimeNumberingBridge,
    only_changed: bool,
) {
    let (rekeyed, new_assignments, writes) =
        community_layout_write(ctx, title_id, bridge, only_changed).await;
    ShowRepository::apply_episode_layouts(
        &ctx.shows,
        title_id,
        "community",
        &rekeyed,
        &new_assignments,
        &writes,
    )
    .await
    .expect("write the community layout");
}

async fn switch_to_community(ctx: &TestContext, title_id: &str) {
    let actor = default_actor(ctx).await;
    let plan = ctx
        .app
        .preview_library_numbering_switch(
            &actor,
            title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
        )
        .await
        .expect("preview the switch");
    ctx.app
        .apply_library_numbering_switch(
            &actor,
            title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
            &plan.fingerprint,
        )
        .await
        .expect("switch to community");
}

/// A switch made while no community bridge is stored keeps the files on the
/// stored layout and records that they follow it. The hydration that lays the
/// title out afterwards moves filed episodes to other numbers, so the record
/// is dropped and no file moves. Release numbering does not change this: the
/// hydration lays out from its own result whatever bridge row is stored.
#[tokio::test]
async fn a_layout_written_after_a_switch_without_a_stored_bridge_drops_the_applied_record() {
    for release_numbering in [
        None,
        Some(scryer_domain::ReleaseNumbering::Official),
        Some(scryer_domain::ReleaseNumbering::Alternate),
        Some(scryer_domain::ReleaseNumbering::Dvd),
    ] {
        let (ctx, media_root) = renaming_context().await;
        let chain = seed_chain_title(&ctx, media_root.path()).await;
        if let Some(value) = release_numbering {
            let settings = scryer_domain::TitleSettingsPatch {
                release_numbering: Some(Some(value)),
                ..Default::default()
            };
            ctx.titles
                .update_metadata(&chain.title_id, None, None, Some(settings), None)
                .await
                .expect("set release numbering");
        }
        ShowRepository::replace_anime_numbering_bridge(&ctx.shows, &chain.title_id, None)
            .await
            .expect("clear the stored bridge");
        let official = file_paths(&ctx, &chain).await;

        switch_to_community(&ctx, &chain.title_id).await;
        assert_eq!(
            numbering_of(&ctx, &chain.title_id).await,
            LibraryNumbering::Community
        );
        assert_eq!(
            file_paths(&ctx, &chain).await,
            official,
            "{release_numbering:?}"
        );
        assert!(
            layout_applied(&ctx, &chain.title_id).await,
            "the files follow the stored layout ({release_numbering:?})"
        );

        write_community_layout(&ctx, &chain.title_id, &chain_bridge(), true).await;

        assert!(
            !layout_applied(&ctx, &chain.title_id).await,
            "filed episodes moved to other layout numbers ({release_numbering:?})"
        );
        assert_eq!(file_paths(&ctx, &chain).await, official);
        for path in &official {
            assert!(std::path::Path::new(path).exists(), "{path}");
        }
    }
}

/// Writing the layout a title already has, or changing only episodes with
/// no file, keeps the record that the files follow the layout.
#[tokio::test]
async fn a_layout_write_that_moves_no_filed_episode_keeps_the_applied_record() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    switch_to_community(&ctx, &chain.title_id).await;
    assert!(layout_applied(&ctx, &chain.title_id).await);

    // The same layout again, every episode included.
    write_community_layout(&ctx, &chain.title_id, &chain_bridge(), false).await;
    assert!(layout_applied(&ctx, &chain.title_id).await);
    let (_, _, unchanged) =
        community_layout_write(&ctx, &chain.title_id, &chain_bridge(), true).await;
    assert!(unchanged.is_empty(), "nothing is left to write");

    // A new episode without a file joins the layout.
    let fileless = ctx
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: chain.title_id.clone(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("2".to_string()),
            season_number: Some("3".to_string()),
            episode_label: None,
            title: Some("Beacon 3-2".to_string()),
            air_date: None,
            duration_seconds: Some(1440),
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: Some("930432".to_string()),
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create an episode without a file");
    let mut bridge = chain_bridge();
    let last = bridge.seasons.last_mut().expect("last entry");
    last.ranges[0].community_episode_end = Some(2);
    last.ranges[0].tvdb_episode_end = Some(2);
    last.episode_count = Some(2);
    let (_, _, writes) = community_layout_write(&ctx, &chain.title_id, &bridge, true).await;
    assert_eq!(
        writes
            .iter()
            .map(|write| write.episode_id.as_str())
            .collect::<Vec<_>>(),
        vec![fileless.id.as_str()],
        "only the episode without a file changes"
    );
    write_community_layout(&ctx, &chain.title_id, &bridge, true).await;
    assert!(layout_applied(&ctx, &chain.title_id).await);
}

async fn title_updated_events(ctx: &TestContext, title_id: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM domain_events WHERE title_id = ? AND event_type = 'title_updated'",
    )
    .bind(title_id)
    .fetch_one(ctx.db.pool())
    .await
    .expect("count title updated events")
}

/// Switching back from Community runs the same chain the other way: each
/// file takes the path the file before it holds.
#[tokio::test]
async fn a_switch_back_to_official_applies_the_reverse_chain() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    let actor = default_actor(&ctx).await;
    let official = file_paths(&ctx, &chain).await;
    let to_community = ctx
        .app
        .preview_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
        )
        .await
        .expect("preview the switch to community");
    ctx.app
        .apply_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Community,
            &to_community.fingerprint,
        )
        .await
        .expect("switch to community");
    let community = file_paths(&ctx, &chain).await;
    assert_eq!(&community[..2], &official[1..]);

    let back = ctx
        .app
        .preview_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Official,
        )
        .await
        .expect("preview the switch back");
    assert!(
        back.items.iter().all(|item| !item.collision),
        "{:?}",
        back.items
    );
    let result = ctx
        .app
        .apply_library_numbering_switch(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            LibraryNumbering::Official,
            &back.fingerprint,
        )
        .await
        .expect("apply the switch back");
    let rename = result.rename.expect("the files were renamed");
    assert_eq!((rename.applied, rename.failed), (3, 0));
    assert_eq!(
        result.title.options.effective_library_numbering(),
        LibraryNumbering::Official
    );
    assert_files_unmoved(&ctx, &chain, &official).await;
    assert!(
        !std::path::Path::new(&community[2]).exists(),
        "the chain's head path is left empty"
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
    let settings = numbering_patch(LibraryNumbering::Official);
    ctx.app
        .update_title_metadata(&actor, &title.id, None, None, Some(settings))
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
        result.title.options.effective_library_numbering(),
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

/// Put an Official chain title on Community numbering through the store,
/// with the layout written directly, so the ordinary rename path plans the
/// chain with every occupant still on disk.
async fn lay_out_chain_directly(ctx: &TestContext, chain: &ChainTitle) {
    ctx.titles
        .update_metadata_for_numbering_switch(
            &chain.title_id,
            None,
            None,
            Some(numbering_patch(LibraryNumbering::Community)),
            None,
        )
        .await
        .expect("store community numbering");
    let mut frozen = Vec::new();
    let mut writes = Vec::new();
    for (index, ((episode_id, _), (_, _, layout_season))) in
        chain.files.iter().zip(CHAIN.iter()).enumerate()
    {
        let assignment = scryer_domain::LayoutSeasonAssignment {
            entry_key: format!("anidb:{}", 84_000 + index),
            season_number: *layout_season,
            anidb_id: Some(84_000 + index as i64),
            ..Default::default()
        };
        writes.push(scryer_application::EpisodeLayoutWrite {
            episode_id: episode_id.clone(),
            layout: Some(scryer_domain::EpisodeLayout {
                season_number: *layout_season,
                episode_number: 1,
                season_name: None,
            }),
            entry_key: Some(assignment.entry_key.clone()),
        });
        frozen.push(assignment);
    }
    ShowRepository::apply_episode_layouts(
        &ctx.shows,
        &chain.title_id,
        "community",
        &[],
        &frozen,
        &writes,
    )
    .await
    .expect("write the layout");
}

#[tokio::test]
async fn a_rename_applies_a_three_link_chain_planned_with_every_occupant_on_disk() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    lay_out_chain_directly(&ctx, &chain).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;

    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &chain.title_id, MediaFacet::Anime)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 3);
    for path in &before {
        assert!(std::path::Path::new(path).is_file(), "{path} is on disk");
    }
    let result = ctx
        .app
        .apply_rename_for_title(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            &preview.fingerprint,
        )
        .await
        .expect("apply rename");
    assert_eq!((result.applied, result.failed), (3, 0));
    let after = file_paths(&ctx, &chain).await;
    assert_eq!(
        &after[..2],
        &before[1..],
        "each file took the next one's path"
    );
    for (index, (season, episode, _)) in CHAIN.iter().enumerate() {
        assert_eq!(
            std::fs::read(&after[index]).expect("read moved file"),
            episode_bytes(*season, *episode)
        );
    }
    assert!(layout_applied(&ctx, &chain.title_id).await);
}

/// A chain whose middle file's new path cannot be recorded. Each move waits
/// until the file at its destination has moved and its new path is recorded,
/// so the file behind the middle one has not moved yet: the middle file goes
/// back to its old path and the file behind it stays. Every file ends up
/// tracked at the path it sits at, and nothing is lost or overwritten.
#[tokio::test]
async fn a_chain_whose_occupant_path_cannot_be_recorded_keeps_every_file_tracked() {
    let (mut ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    lay_out_chain_directly(&ctx, &chain).await;
    let actor = default_actor(&ctx).await;
    let before = file_paths(&ctx, &chain).await;
    let occupant_id = chain.files[1].1.clone();
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
            .with_media_files(std::sync::Arc::new(FailingMediaFileRepo {
                inner: ctx.media_files.clone(),
                fail_file_id: occupant_id.clone(),
            }))
    });

    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &chain.title_id, MediaFacet::Anime)
        .await
        .expect("preview rename plan");
    let head = preview
        .items
        .iter()
        .find(|item| item.current_path == before[2])
        .and_then(|item| item.proposed_path.clone())
        .expect("the head of the chain moves");
    let result = ctx
        .app
        .apply_rename_for_title(
            &actor,
            &chain.title_id,
            MediaFacet::Anime,
            &preview.fingerprint,
        )
        .await
        .expect("apply rename");
    assert_eq!((result.applied, result.failed, result.skipped), (1, 1, 1));
    let reason_of = |path: &str| {
        result
            .items
            .iter()
            .find(|item| item.current_path == path)
            .map(|item| (item.status.as_str(), item.reason_code.code().to_string()))
            .expect("item reported")
    };
    assert_eq!(
        reason_of(&before[2]),
        ("applied", "rename_move".to_string())
    );
    // The occupant's row could not follow it, and its old path was still
    // free, so it went back.
    assert_eq!(
        reason_of(&before[1]),
        ("failed", "db_update_failed".to_string())
    );
    // The tail waits on the occupant, which did not settle, so it never moved.
    assert_eq!(
        reason_of(&before[0]),
        (
            "skipped",
            scryer_application::RenameReason::CollisionWithOtherEpisode.to_string()
        )
    );

    let rows = file_paths(&ctx, &chain).await;
    assert_eq!(
        rows,
        vec![before[0].clone(), before[1].clone(), head.clone()]
    );
    let read = |path: &str| std::fs::read(path).ok();
    assert_eq!(read(&before[0]), Some(episode_bytes(1, 13)));
    assert_eq!(read(&before[1]), Some(episode_bytes(2, 1)));
    assert_eq!(read(&before[2]), None, "the head's old path is empty");
    assert_eq!(read(&head), Some(episode_bytes(3, 1)));
    assert!(!layout_applied(&ctx, &chain.title_id).await);
}

#[tokio::test]
async fn a_tags_write_cannot_set_the_layout_mark_and_keeps_it_when_left_out() {
    let (ctx, media_root) = renaming_context().await;
    let chain = seed_chain_title(&ctx, media_root.path()).await;
    assert!(
        ctx.titles
            .set_library_layout_applied(&chain.title_id)
            .await
            .expect("record the mark")
    );
    // The deprecated `tags` field reads the settings back as entries,
    // the layout mark among them.
    let tags = stored_title(&ctx, &chain.title_id).await.legacy_tag_bag();
    let mutation = r#"mutation($input: UpdateTitleInput!) { updateTitle(input: $input) { id } }"#;

    let refused = gql(
        &ctx,
        mutation,
        json!({ "input": { "titleId": chain.title_id, "tags": tags } }),
    )
    .await;
    assert_eq!(
        refused["errors"][0]["extensions"]["reason"], "INTERFACE_RESERVED_TAG",
        "{refused}"
    );
    assert_eq!(
        stored_title(&ctx, &chain.title_id).await.legacy_tag_bag(),
        tags
    );

    let without_mark: Vec<String> = tags
        .iter()
        .filter(|tag| tag.as_str() != scryer_domain::LIBRARY_LAYOUT_APPLIED_TAG)
        .cloned()
        .collect();
    let saved = gql(
        &ctx,
        mutation,
        json!({ "input": { "titleId": chain.title_id, "tags": without_mark } }),
    )
    .await;
    assert_no_errors(&saved);
    assert!(layout_applied(&ctx, &chain.title_id).await);
}
