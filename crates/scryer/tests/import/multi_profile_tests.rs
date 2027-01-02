//! Imports into a title that keeps files under two quality profiles: the
//! main one and an added one. An import or upgrade under one quality profile
//! must leave the other profile's rows, files and wanted state as they were.

use super::*;
use scryer_application::{
    AcquisitionScopeKey, AcquisitionScopeStatus, LibraryProfileSlotInput,
    QualityProfileSlotRepository,
};
use scryer_domain::{ProfileSlot, ProfileSlotPlacement};
use scryer_infrastructure_library::media::libraries::profile_slot_store::QualityProfileSlotStore;

/// [`app_with_real_imports`] with the stored quality profile keys, and the
/// builtin "4K" profile added to `library_id` beside its main "1080p" one.
///
/// The key is stored directly rather than through `set_library_profile_slot`,
/// which refuses it under the default file name template: these tests run
/// under that template, which does not name the quality profile, and imports
/// must stay safe under it, as after a restore brings back an older template.
async fn app_with_added_profile(
    ctx: &TestContext,
    library_id: &str,
) -> (scryer_application::AppUseCase, ProfileSlot) {
    let store = Arc::new(QualityProfileSlotStore::new(ctx.db.datastore()));
    app_with_added_profile_in(ctx, library_id, store).await
}

/// [`app_with_added_profile`] over `store`.
async fn app_with_added_profile_in(
    ctx: &TestContext,
    library_id: &str,
    store: Arc<dyn QualityProfileSlotRepository>,
) -> (scryer_application::AppUseCase, ProfileSlot) {
    let app = app_with_real_imports(ctx).await.with_test_overrides({
        let store = store.clone();
        |builder| builder.with_quality_profile_slot_store(store)
    });
    let profile_slot = ProfileSlot::new_added();
    store
        .upsert_library_profile_slot(&scryer_domain::LibraryProfileSlot {
            library_id: library_id.to_string(),
            profile_slot: profile_slot.clone(),
            quality_profile_id: "4k".into(),
            position: 0,
            placement: ProfileSlotPlacement::SameFolder,
        })
        .await
        .expect("add the 4K quality profile to the library");
    (app, profile_slot)
}

fn movie_library_id() -> String {
    scryer_domain::default_library_id_for_facet(&MediaFacet::Movie)
}

fn series_library_id() -> String {
    scryer_domain::default_library_id_for_facet(&MediaFacet::Series)
}

/// Record the grab of `completed` under `profile_slot`.
#[allow(clippy::too_many_arguments)]
async fn record_profile_grab(
    ctx: &TestContext,
    completed: &CompletedDownload,
    title: &Title,
    source_title: &str,
    facet: &str,
    scope: SubmissionScope,
    purpose: DownloadSubmissionPurpose,
    profile_slot: &ProfileSlot,
) -> scryer_domain::download_identity::DownloadId {
    let download_id = scryer_domain::download_identity::DownloadId::new();
    DownloadSubmissionStore::new(ctx.db.datastore())
        .record_submission(DownloadSubmission {
            download_id,
            title_id: title.id.clone(),
            facet: facet.to_string(),
            download_client_id: Some(completed.client_id.clone()),
            download_client_type: completed.client_type.clone(),
            download_client_item_id: completed.download_client_item_id.clone(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some(source_title.to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            purpose,
            scope,
            release_listing_json: None,
            profile_slot: profile_slot.clone(),
        })
        .await
        .expect("record grab submission");
    download_id
}

/// A library file already filed under `profile_slot`, at a path no import
/// template renders, so only a comparison under that profile can touch it.
async fn seed_profile_file(
    ctx: &TestContext,
    title: &Title,
    path: &Path,
    resolution: u32,
    role: scryer_application::MediaFileRole,
    profile_slot: &ProfileSlot,
    episode: Option<&Episode>,
) -> String {
    let parent = path.parent().expect("library file parent");
    std::fs::create_dir_all(parent).expect("create library folder");
    copy_import_fixture(
        parent,
        resolution,
        path.file_name().unwrap().to_str().unwrap(),
    );
    let file_id = ctx
        .media_files
        .insert_media_file(&scryer_application::InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: path.to_string_lossy().to_string(),
            size_bytes: std::fs::metadata(path)
                .expect("library file metadata")
                .len() as i64,
            role,
            profile_slot: profile_slot.clone(),
            quality_label: Some(format!("{resolution}P")),
            acquisition_score: Some(0),
            ..Default::default()
        })
        .await
        .expect("insert library file");
    if let Some(episode) = episode {
        ctx.media_files
            .link_file_to_episode(&file_id, &episode.id)
            .await
            .expect("link library file to its episode");
        // An episode's role lives on its link, which starts additional.
        if role == scryer_application::MediaFileRole::Primary {
            ctx.media_files
                .set_primary_media_file_for_episodes(
                    &title.id,
                    std::slice::from_ref(&episode.id),
                    &file_id,
                )
                .await
                .expect("make the library file its episode's primary");
        }
    }
    file_id
}

/// An acquisition state row for one scope under `profile_slot`.
async fn seed_profile_scope(
    ctx: &TestContext,
    title: &Title,
    episode: Option<&Episode>,
    series_movie_link_id: Option<&str>,
    status: AcquisitionScopeStatus,
    profile_slot: &ProfileSlot,
) -> scryer_application::AcquisitionScopeState {
    let item = scryer_application::AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: title.slug.clone(),
        title_facet: Some(title.facet.as_str().to_string()),
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: episode.map(|episode| episode.id.clone()),
        collection_id: None,
        series_movie_link_id: series_movie_link_id.map(str::to_string),
        season_number: episode.map(|_| "1".to_string()),
        episode_number: episode.and_then(|episode| episode.episode_number.clone()),
        media_type: if title.facet == MediaFacet::Movie {
            "movie".to_string()
        } else {
            "series".to_string()
        },
        last_search_at: None,
        status,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: profile_slot.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    };
    ctx.library_state
        .upsert_acquisition_scope_state(&item)
        .await
        .expect("seed acquisition scope");
    item
}

async fn scope_status(
    ctx: &TestContext,
    title: &Title,
    scope: AcquisitionScopeKey<'_>,
    profile_slot: &ProfileSlot,
) -> AcquisitionScopeStatus {
    ctx.library_state
        .get_acquisition_scope_state_for_scope_in_slot(&title.id, scope, profile_slot)
        .await
        .expect("read acquisition scope")
        .expect("the acquisition scope exists")
        .status
}

/// A library file as its row and its bytes, to prove it was left alone.
struct KeptFile {
    path: PathBuf,
    row: String,
    bytes: Vec<u8>,
}

async fn keep_file(ctx: &TestContext, title: &Title, file_id: &str) -> KeptFile {
    let row = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files")
        .into_iter()
        .find(|file| file.id == file_id)
        .expect("kept file row");
    let path = PathBuf::from(&row.file_path);
    KeptFile {
        bytes: std::fs::read(&path).expect("read kept file"),
        row: format!("{row:?}"),
        path,
    }
}

async fn assert_kept(
    ctx: &TestContext,
    app: &scryer_application::AppUseCase,
    title: &Title,
    file_id: &str,
    kept: &KeptFile,
) {
    let after = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files")
        .into_iter()
        .find(|file| file.id == file_id)
        .unwrap_or_else(|| panic!("the other profile's row {file_id} was removed"));
    assert_eq!(
        format!("{after:?}"),
        kept.row,
        "the other profile's row changed"
    );
    assert_eq!(
        std::fs::read(&kept.path).expect("the other profile's file is still on disk"),
        kept.bytes,
        "the other profile's file changed on disk"
    );
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let recycled = app
        .list_recycled_items(&user, None)
        .await
        .expect("list recycled items");
    let kept_path = kept.path.to_string_lossy();
    assert!(
        recycled.iter().all(|item| item.original_path != kept_path),
        "the other profile's file was recycled: {recycled:#?}"
    );
}

async fn title_files(ctx: &TestContext, title: &Title) -> Vec<scryer_application::TitleMediaFile> {
    ctx.media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files")
}

async fn disable_rename(ctx: &TestContext, facet: MediaFacet) {
    update_rename_settings(ctx, &ctx.app, facet, Some(false), None)
        .await
        .expect("turn renaming off");
}

/// Save a facet's renaming switch and file name template through `app`.
async fn update_rename_settings(
    ctx: &TestContext,
    app: &scryer_application::AppUseCase,
    facet: MediaFacet,
    rename_enabled: Option<bool>,
    rename_template: Option<&str>,
) -> scryer_application::AppResult<scryer_application::MediaSettings> {
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![
            SettingDefinitionSeed {
                category: "media".into(),
                scope: "system".into(),
                key_name: "rename.enabled".into(),
                data_type: "boolean".into(),
                default_value_json: "true".into(),
                is_sensitive: false,
                validation_json: None,
            },
            SettingDefinitionSeed {
                category: "media".into(),
                scope: "system".into(),
                key_name: "rename.template".into(),
                data_type: "string".into(),
                default_value_json: "null".into(),
                is_sensitive: false,
                validation_json: None,
            },
        ])
        .await
        .expect("seed rename setting definitions");
    let actor = ctx.app.find_or_create_default_user().await.unwrap();
    app.update_media_settings(
        &actor,
        facet,
        scryer_application::UpdateMediaSettings {
            required_audio_languages: None,
            preferred_audio_languages: None,
            optional_audio_languages: None,
            optional_audio_languages_keep_searching: None,
            folder_template: None,
            season_folder_template: None,
            specials_folder_template: None,
            use_season_folders: None,
            rename_enabled,
            rename_template: rename_template.map(str::to_string),
            rename_collision_policy: None,
            rename_missing_metadata_policy: None,
            filler_policy: None,
            recap_policy: None,
            monitor_specials: None,
            inter_season_movies: None,
            monitor_filler_movies: None,
            nfo_write_on_import: None,
            plexmatch_write_on_import: None,
            import_mode: None,
            after_file_delete: None,
            set_permissions_linux: None,
            file_chmod: None,
            folder_chmod: None,
            chown_group: None,
            movie_availability: Default::default(),
        },
    )
    .await
}

// ---------------------------------------------------------------------------
// Movies
// ---------------------------------------------------------------------------

/// An added profile's download upgrades the added profile's file only: the
/// main profile's better file is not its incumbent, and stays on disk and in
/// the catalog, with its wanted row untouched.
#[tokio::test]
async fn an_added_profile_upgrade_replaces_only_its_own_movie_file() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-movie",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let folder = dest_root.path().join("Two Key Movie (2024)");
    let main_file = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Main Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let added_old = folder.join("Added Copy.mkv");
    seed_profile_file(
        &ctx,
        &title,
        &added_old,
        720,
        scryer_application::MediaFileRole::Primary,
        &added,
        None,
    )
    .await;
    seed_profile_scope(
        &ctx,
        &title,
        None,
        None,
        AcquisitionScopeStatus::Completed,
        &ProfileSlot::main(),
    )
    .await;
    seed_profile_scope(
        &ctx,
        &title,
        None,
        None,
        AcquisitionScopeStatus::Grabbed,
        &added,
    )
    .await;
    let kept = keep_file(&ctx, &title, &main_file).await;

    let source_dir = tempfile::tempdir().expect("source tempdir");
    copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264.mkv",
    );
    let completed = scryer_completed(
        "dl-two-profile-added-upgrade",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    record_profile_grab(
        &ctx,
        &completed,
        &title,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264-GRP",
        "movie",
        SubmissionScope::Title,
        DownloadSubmissionPurpose::Standard,
        &added,
    )
    .await;

    let result = import_completed_download(&app, &user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    assert!(result.upgrade, "the added profile's 720p file is replaced");
    assert_eq!(
        result.upgrade_previous_path.as_deref(),
        Some(added_old.to_string_lossy().as_ref()),
        "only the added profile's file is the incumbent: {result:?}"
    );
    assert!(!added_old.exists(), "the replaced file left its place");
    assert_kept(&ctx, &app, &title, &main_file, &kept).await;

    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 2, "{files:#?}");
    let dest = result.dest_path.as_deref().expect("dest path");
    let replacement = files
        .iter()
        .find(|file| file.file_path == dest)
        .expect("the replacement row");
    assert_eq!(replacement.profile_slot, added);
    assert_eq!(replacement.role, scryer_application::MediaFileRole::Primary);

    assert_eq!(
        scope_status(
            &ctx,
            &title,
            AcquisitionScopeKey::Title,
            &ProfileSlot::main()
        )
        .await,
        AcquisitionScopeStatus::Completed,
        "the main profile's wanted row is untouched"
    );
    assert_eq!(
        scope_status(&ctx, &title, AcquisitionScopeKey::Title, &added).await,
        AcquisitionScopeStatus::Completed,
    );
}

/// The mirror: a main download upgrades main's file and leaves the added
/// profile's file, row and wanted state alone.
#[tokio::test]
async fn a_main_upgrade_leaves_the_added_profiles_movie_file_alone() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-main-upgrade",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let folder = dest_root.path().join("Two Key Movie (2024)");
    let main_old = folder.join("Main Copy.mkv");
    seed_profile_file(
        &ctx,
        &title,
        &main_old,
        720,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let added_file = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Added Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &added,
        None,
    )
    .await;
    seed_profile_scope(
        &ctx,
        &title,
        None,
        None,
        AcquisitionScopeStatus::Grabbed,
        &ProfileSlot::main(),
    )
    .await;
    seed_profile_scope(
        &ctx,
        &title,
        None,
        None,
        AcquisitionScopeStatus::Wanted,
        &added,
    )
    .await;
    let kept = keep_file(&ctx, &title, &added_file).await;

    let source_dir = tempfile::tempdir().expect("source tempdir");
    copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264.mkv",
    );
    let completed = scryer_completed(
        "dl-two-profile-main-upgrade",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    record_movie_grab_submission(
        &ctx,
        &completed,
        &title,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264-GRP",
    )
    .await;

    let result = import_completed_download(&app, &user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    assert!(result.upgrade, "main's 720p file is replaced");
    assert_eq!(
        result.upgrade_previous_path.as_deref(),
        Some(main_old.to_string_lossy().as_ref()),
    );
    assert_kept(&ctx, &app, &title, &added_file, &kept).await;
    let dest = result.dest_path.as_deref().expect("dest path");
    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 2, "{files:#?}");
    assert!(
        files
            .iter()
            .any(|file| file.file_path == dest && file.profile_slot.is_main())
    );
    assert_eq!(
        scope_status(&ctx, &title, AcquisitionScopeKey::Title, &added).await,
        AcquisitionScopeStatus::Wanted,
        "the added profile's wanted row is untouched"
    );
}

/// An added profile's upgrade that lands on its own file's path replaces it
/// in place; the main profile's file in the same folder stays.
#[tokio::test]
async fn an_added_profile_same_path_upgrade_leaves_main_alone() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-same-path",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    disable_rename(&ctx, MediaFacet::Movie).await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let folder = dest_root.path().join("Two Key Movie (2024)");
    let main_file = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Main Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let shared_name = "Two.Key.Movie.2024.mkv";
    let added_path = folder.join(shared_name);
    let added_old = seed_profile_file(
        &ctx,
        &title,
        &added_path,
        720,
        scryer_application::MediaFileRole::Primary,
        &added,
        None,
    )
    .await;
    seed_profile_scope(
        &ctx,
        &title,
        None,
        None,
        AcquisitionScopeStatus::Grabbed,
        &added,
    )
    .await;
    let kept = keep_file(&ctx, &title, &main_file).await;
    let old_bytes = std::fs::read(&added_path).expect("read the added profile's file");

    let source_dir = tempfile::tempdir().expect("source tempdir");
    copy_import_fixture(source_dir.path(), 1080, shared_name);
    let completed = scryer_completed(
        "dl-two-profile-same-path",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    record_profile_grab(
        &ctx,
        &completed,
        &title,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264-GRP",
        "movie",
        SubmissionScope::Title,
        DownloadSubmissionPurpose::Standard,
        &added,
    )
    .await;

    let result = import_completed_download(&app, &user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    assert!(result.upgrade, "{result:?}");
    assert_eq!(
        result.dest_path.as_deref(),
        Some(added_path.to_string_lossy().as_ref()),
        "the upgrade lands on the added profile's own path"
    );
    assert_ne!(
        std::fs::read(&added_path).expect("read the replacement"),
        old_bytes,
        "the added profile's file was replaced in place"
    );
    assert_kept(&ctx, &app, &title, &main_file, &kept).await;
    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 2, "{files:#?}");
    let replacement = files
        .iter()
        .find(|file| file.file_path == added_path.to_string_lossy())
        .expect("the replacement row");
    assert_eq!(replacement.profile_slot, added);
    assert_ne!(replacement.id, added_old, "{files:#?}");
}

/// An added profile's download whose destination is the main profile's
/// file is held for manual import: it neither replaces that file nor counts
/// as already imported, so the added profile stays grabbed.
#[tokio::test]
async fn an_added_profile_import_onto_mains_file_is_held_not_completed() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-collision",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    // A template that does not name the quality profile, saved before the
    // profile was added, gives both profiles the same destination.
    update_rename_settings(
        &ctx,
        &ctx.app,
        MediaFacet::Movie,
        None,
        Some(UNNAMED_PROFILE_MOVIE_TEMPLATE),
    )
    .await
    .expect("save the movie template while no profile is added");
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;

    let main_source = tempfile::tempdir().expect("main source tempdir");
    copy_import_fixture(
        main_source.path(),
        1080,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264.mkv",
    );
    let main_import = import_completed_download(
        &app,
        &user,
        &scryer_completed(
            "dl-two-profile-collision-main",
            main_source.path().to_str().unwrap(),
            &title.id,
            "movie",
        ),
    )
    .await
    .expect("import main's file");
    assert_eq!(
        main_import.decision,
        ImportDecision::Imported,
        "{main_import:?}"
    );
    let main_file = title_files(&ctx, &title)
        .await
        .into_iter()
        .next()
        .expect("main's file")
        .id;
    let kept = keep_file(&ctx, &title, &main_file).await;
    seed_profile_scope(
        &ctx,
        &title,
        None,
        None,
        AcquisitionScopeStatus::Grabbed,
        &added,
    )
    .await;

    let source_dir = tempfile::tempdir().expect("source tempdir");
    let source = copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264.mkv",
    );
    let completed = scryer_completed(
        "dl-two-profile-collision-added",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    record_profile_grab(
        &ctx,
        &completed,
        &title,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264-GRP",
        "movie",
        SubmissionScope::Title,
        DownloadSubmissionPurpose::Standard,
        &added,
    )
    .await;

    let result = import_completed_download(&app, &user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Skipped, "{result:?}");
    assert_eq!(result.skip_reason, Some(ImportSkipReason::PolicyMismatch));
    assert!(source.exists(), "the held download stays where it is");
    assert_kept(&ctx, &app, &title, &main_file, &kept).await;
    assert_eq!(title_files(&ctx, &title).await.len(), 1);
    let codes: Vec<Option<String>> = ImportStore::new(ctx.db.datastore())
        .list_by_source_identity(&ClientJobLocator::for_import_artifact(
            Some(&completed.client_id),
            &completed.client_type,
            &completed.download_client_item_id,
        ))
        .await
        .expect("list import artifacts")
        .into_iter()
        .map(|artifact| artifact.reason_code)
        .collect();
    assert_eq!(
        codes,
        vec![Some(
            scryer_application::ImportReason::DestinationOtherQualityProfile
                .code()
                .to_string()
        )]
    );
    assert_eq!(
        scope_status(&ctx, &title, AcquisitionScopeKey::Title, &added).await,
        AcquisitionScopeStatus::Grabbed,
        "a file kept for another profile does not complete this one"
    );
}

/// A download grabbed for a quality profile the title no longer has is held
/// for manual import; it never falls back to the main profile.
#[tokio::test]
async fn an_import_for_a_profile_the_title_lacks_is_held() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-unknown-key",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, _added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let source_dir = tempfile::tempdir().expect("source tempdir");
    let source = copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264.mkv",
    );
    let completed = scryer_completed(
        "dl-two-profile-unknown-key",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    record_profile_grab(
        &ctx,
        &completed,
        &title,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264-GRP",
        "movie",
        SubmissionScope::Title,
        DownloadSubmissionPurpose::Standard,
        &ProfileSlot::new_added(),
    )
    .await;

    let result = import_completed_download(&app, &user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Skipped, "{result:?}");
    assert_eq!(
        result.reason_code.as_deref(),
        Some(scryer_application::ImportReason::QualityProfileNotOnTitle.code())
    );
    assert!(source.exists());
    assert!(title_files(&ctx, &title).await.is_empty());
}

/// An additional file for the added profile joins that profile's files and
/// leaves both Primaries alone.
#[tokio::test]
async fn an_added_profile_additional_file_leaves_both_primaries_alone() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-additional",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let folder = dest_root.path().join("Two Key Movie (2024)");
    let main_file = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Main Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let added_primary = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Added Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &added,
        None,
    )
    .await;
    let kept_main = keep_file(&ctx, &title, &main_file).await;
    let kept_added = keep_file(&ctx, &title, &added_primary).await;

    let source_dir = tempfile::tempdir().expect("source tempdir");
    copy_import_fixture(
        source_dir.path(),
        720,
        "Two.Key.Movie.2024.720p.WEB-DL.H264.mkv",
    );
    let completed = scryer_completed(
        "dl-two-profile-additional",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    record_profile_grab(
        &ctx,
        &completed,
        &title,
        "Two.Key.Movie.2024.720p.WEB-DL.H264-GRP",
        "movie",
        SubmissionScope::Title,
        DownloadSubmissionPurpose::AdditionalFile,
        &added,
    )
    .await;

    let result = import_completed_download(&app, &user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    assert!(!result.upgrade);
    assert_kept(&ctx, &app, &title, &main_file, &kept_main).await;
    assert_kept(&ctx, &app, &title, &added_primary, &kept_added).await;
    let dest = result.dest_path.as_deref().expect("dest path");
    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 3, "{files:#?}");
    let additional = files
        .iter()
        .find(|file| file.file_path == dest)
        .expect("the additional file row");
    assert_eq!(additional.profile_slot, added);
    assert_eq!(
        additional.role,
        scryer_application::MediaFileRole::Additional
    );
}

/// A manual import mapping a file to the added profile files it there, beside
/// the main profile's Primary.
#[tokio::test]
async fn a_manual_import_files_a_mapping_under_its_quality_profile() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-manual",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let folder = dest_root.path().join("Two Key Movie (2024)");
    let main_file = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Main Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let kept = keep_file(&ctx, &title, &main_file).await;
    seed_profile_scope(
        &ctx,
        &title,
        None,
        None,
        AcquisitionScopeStatus::Completed,
        &ProfileSlot::main(),
    )
    .await;

    let source_dir = tempfile::tempdir().expect("source tempdir");
    let movie = copy_import_fixture(
        source_dir.path(),
        720,
        "Two.Key.Movie.2024.720p.WEB-DL.H264.mkv",
    );
    pad_file_past_series_sample_threshold(&movie);
    let completed = scryer_completed(
        "dl-two-profile-manual",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    let download_id = record_movie_grab_submission(&ctx, &completed, &title, &completed.name).await;
    let import_id = ImportStore::new(ctx.db.datastore())
        .queue_import_request_with_identity_for_download(
            ClientJobLocator::for_import_artifact(
                Some(&completed.client_id),
                &completed.client_type,
                &completed.download_client_item_id,
            ),
            "manual_import".to_string(),
            "{}".to_string(),
            None,
            Some(&download_id),
        )
        .await
        .expect("queue manual import record");
    let mut mapping = movie_manual_mapping(&movie);
    mapping.profile_slot = Some(added.clone());

    let results = scryer_application::execute_manual_import(
        &app,
        &user,
        &import_id,
        &title.id,
        Some(&completed),
        vec![mapping],
        Some(source_dir.path().to_path_buf()),
    )
    .await
    .expect("execute manual import");

    assert_eq!(results.len(), 1, "{results:#?}");
    assert!(results[0].success, "{results:#?}");
    let dest = results[0].dest_path.as_deref().expect("dest path");
    assert_kept(&ctx, &app, &title, &main_file, &kept).await;
    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 2, "{files:#?}");
    let imported = files
        .iter()
        .find(|file| file.file_path == dest)
        .expect("the imported row");
    assert_eq!(imported.profile_slot, added);
    assert_eq!(imported.role, scryer_application::MediaFileRole::Primary);
    assert_eq!(
        scope_status(
            &ctx,
            &title,
            AcquisitionScopeKey::Title,
            &ProfileSlot::main()
        )
        .await,
        AcquisitionScopeStatus::Completed,
    );
}

/// A manual import naming a quality profile the title does not have is
/// refused before any file moves.
#[tokio::test]
async fn a_manual_import_naming_a_profile_the_title_lacks_is_refused() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-manual-unknown",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, _added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let source_dir = tempfile::tempdir().expect("source tempdir");
    let movie = copy_import_fixture(
        source_dir.path(),
        720,
        "Two.Key.Movie.2024.720p.WEB-DL.H264.mkv",
    );
    let completed = scryer_completed(
        "dl-two-profile-manual-unknown",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    let download_id = record_movie_grab_submission(&ctx, &completed, &title, &completed.name).await;
    let import_id = ImportStore::new(ctx.db.datastore())
        .queue_import_request_with_identity_for_download(
            ClientJobLocator::for_import_artifact(
                Some(&completed.client_id),
                &completed.client_type,
                &completed.download_client_item_id,
            ),
            "manual_import".to_string(),
            "{}".to_string(),
            None,
            Some(&download_id),
        )
        .await
        .expect("queue manual import record");
    let mut mapping = movie_manual_mapping(&movie);
    mapping.profile_slot = Some(ProfileSlot::new_added());

    let error = scryer_application::execute_manual_import(
        &app,
        &user,
        &import_id,
        &title.id,
        Some(&completed),
        vec![mapping],
        Some(source_dir.path().to_path_buf()),
    )
    .await
    .expect_err("an unknown quality profile is refused");

    assert_eq!(
        error
            .validation_reason()
            .and_then(scryer_application::ImportReason::parse),
        Some(scryer_application::ImportReason::QualityProfileNotOnTitle)
    );
    assert!(movie.exists());
    assert!(title_files(&ctx, &title).await.is_empty());
}

// ---------------------------------------------------------------------------
// Series
// ---------------------------------------------------------------------------

struct TwoProfileShow {
    ctx: TestContext,
    app: scryer_application::AppUseCase,
    user: scryer_domain::User,
    dest_root: tempfile::TempDir,
    title: Title,
    added: ProfileSlot,
    episode_1: Episode,
    episode_2: Episode,
}

async fn two_profile_show(id: &str) -> TwoProfileShow {
    two_profile_show_with_template(id, None).await
}

/// [`two_profile_show`], with the series file name template saved first
/// when `rename_template` is given, before the added profile exists.
async fn two_profile_show_with_template(id: &str, rename_template: Option<&str>) -> TwoProfileShow {
    let ctx = TestContext::new().await;
    if let Some(template) = rename_template {
        update_rename_settings(&ctx, &ctx.app, MediaFacet::Series, None, Some(template))
            .await
            .expect("save the series template while no profile is added");
    }
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title =
        add_short_form_series_title(&ctx, id, "Two Key Show", dest_root.path().to_str().unwrap())
            .await;
    let episode_1 = seed_short_form_series_episode(&ctx, &title).await;
    let episode_2 = seed_second_short_form_series_episode(
        &ctx,
        &title,
        episode_1.collection_id.as_deref().expect("collection id"),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &series_library_id()).await;
    TwoProfileShow {
        ctx,
        app,
        user,
        dest_root,
        title,
        added,
        episode_1,
        episode_2,
    }
}

fn show_folder(show: &TwoProfileShow) -> PathBuf {
    show.dest_root
        .path()
        .join("Two Key Show (2024)")
        .join("Season 01")
}

/// An added profile's episode upgrade replaces its own episode file; the
/// main profile's file for the same episode stays.
#[tokio::test]
async fn an_added_profile_episode_upgrade_replaces_only_its_own_file() {
    let show = two_profile_show("title-two-profile-episode").await;
    let ctx = &show.ctx;
    let main_file = seed_profile_file(
        ctx,
        &show.title,
        &show_folder(&show).join("Main E01.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        Some(&show.episode_1),
    )
    .await;
    let added_old = show_folder(&show).join("Added E01.mkv");
    seed_profile_file(
        ctx,
        &show.title,
        &added_old,
        720,
        scryer_application::MediaFileRole::Primary,
        &show.added,
        Some(&show.episode_1),
    )
    .await;
    seed_profile_scope(
        ctx,
        &show.title,
        Some(&show.episode_1),
        None,
        AcquisitionScopeStatus::Completed,
        &ProfileSlot::main(),
    )
    .await;
    seed_profile_scope(
        ctx,
        &show.title,
        Some(&show.episode_1),
        None,
        AcquisitionScopeStatus::Grabbed,
        &show.added,
    )
    .await;
    let kept = keep_file(ctx, &show.title, &main_file).await;

    let source_dir = tempfile::tempdir().expect("source tempdir");
    let source = copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Show.S01E01.1080p.WEB-DL.H264.mkv",
    );
    pad_file_past_series_sample_threshold(&source);
    let completed = scryer_completed(
        "dl-two-profile-episode",
        source_dir.path().to_str().unwrap(),
        &show.title.id,
        "series",
    );
    record_profile_grab(
        ctx,
        &completed,
        &show.title,
        "Two.Key.Show.S01E01.1080p.WEB-DL.H264-GRP",
        "series",
        SubmissionScope::Episode {
            episode_id: show.episode_1.id.clone(),
        },
        DownloadSubmissionPurpose::Standard,
        &show.added,
    )
    .await;

    let result = import_completed_download(&show.app, &show.user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    assert!(
        !added_old.exists(),
        "the added profile's 720p file left: {result:?} {:#?}",
        title_files(ctx, &show.title).await
    );
    assert_kept(ctx, &show.app, &show.title, &main_file, &kept).await;
    let files = title_files(ctx, &show.title).await;
    assert_eq!(files.len(), 2, "{files:#?}");
    assert!(
        files
            .iter()
            .any(|file| file.id != main_file && file.profile_slot == show.added),
        "{files:#?}"
    );
    assert_eq!(
        scope_status(
            ctx,
            &show.title,
            AcquisitionScopeKey::Episode(&show.episode_1.id),
            &ProfileSlot::main()
        )
        .await,
        AcquisitionScopeStatus::Completed,
    );
    assert_eq!(
        scope_status(
            ctx,
            &show.title,
            AcquisitionScopeKey::Episode(&show.episode_1.id),
            &show.added
        )
        .await,
        AcquisitionScopeStatus::Completed,
    );
}

/// The mirror: a main episode upgrade leaves the added profile's file for
/// the same episode alone.
#[tokio::test]
async fn a_main_episode_upgrade_leaves_the_added_profiles_file_alone() {
    let show = two_profile_show("title-two-profile-main-episode").await;
    let ctx = &show.ctx;
    let main_old = show_folder(&show).join("Main E01.mkv");
    seed_profile_file(
        ctx,
        &show.title,
        &main_old,
        720,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        Some(&show.episode_1),
    )
    .await;
    let added_file = seed_profile_file(
        ctx,
        &show.title,
        &show_folder(&show).join("Added E01.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &show.added,
        Some(&show.episode_1),
    )
    .await;
    seed_profile_scope(
        ctx,
        &show.title,
        Some(&show.episode_1),
        None,
        AcquisitionScopeStatus::Grabbed,
        &ProfileSlot::main(),
    )
    .await;
    seed_profile_scope(
        ctx,
        &show.title,
        Some(&show.episode_1),
        None,
        AcquisitionScopeStatus::Wanted,
        &show.added,
    )
    .await;
    let kept = keep_file(ctx, &show.title, &added_file).await;

    let source_dir = tempfile::tempdir().expect("source tempdir");
    let source = copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Show.S01E01.1080p.WEB-DL.H264.mkv",
    );
    pad_file_past_series_sample_threshold(&source);
    let completed = scryer_completed(
        "dl-two-profile-main-episode",
        source_dir.path().to_str().unwrap(),
        &show.title.id,
        "series",
    );
    record_grab_submission(
        ctx,
        &completed,
        &show.title,
        "Two.Key.Show.S01E01.1080p.WEB-DL.H264-GRP",
        "series",
        SubmissionScope::Episode {
            episode_id: show.episode_1.id.clone(),
        },
    )
    .await;

    let result = import_completed_download(&show.app, &show.user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    assert!(
        !main_old.exists(),
        "main's 720p file left: {result:?} {:#?}",
        title_files(ctx, &show.title).await
    );
    assert_kept(ctx, &show.app, &show.title, &added_file, &kept).await;
    assert_eq!(title_files(ctx, &show.title).await.len(), 2);
    assert_eq!(
        scope_status(
            ctx,
            &show.title,
            AcquisitionScopeKey::Episode(&show.episode_1.id),
            &show.added
        )
        .await,
        AcquisitionScopeStatus::Wanted,
    );
}

/// An added profile's two-episode file lands for both episodes under that
/// profile; the main profile's two single-episode files stay.
#[tokio::test]
async fn an_added_profile_multi_episode_file_leaves_mains_episode_files_alone() {
    let show = two_profile_show("title-two-profile-multi-episode").await;
    let ctx = &show.ctx;
    let main_e01 = seed_profile_file(
        ctx,
        &show.title,
        &show_folder(&show).join("Main E01.mkv"),
        720,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        Some(&show.episode_1),
    )
    .await;
    let main_e02 = seed_profile_file(
        ctx,
        &show.title,
        &show_folder(&show).join("Main E02.mkv"),
        720,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        Some(&show.episode_2),
    )
    .await;
    for episode in [&show.episode_1, &show.episode_2] {
        seed_profile_scope(
            ctx,
            &show.title,
            Some(episode),
            None,
            AcquisitionScopeStatus::Wanted,
            &ProfileSlot::main(),
        )
        .await;
        seed_profile_scope(
            ctx,
            &show.title,
            Some(episode),
            None,
            AcquisitionScopeStatus::Grabbed,
            &show.added,
        )
        .await;
    }
    let kept_e01 = keep_file(ctx, &show.title, &main_e01).await;
    let kept_e02 = keep_file(ctx, &show.title, &main_e02).await;

    let source_dir = tempfile::tempdir().expect("source tempdir");
    let source = copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Show.S01E01E02.1080p.WEB-DL.H264.mkv",
    );
    pad_file_past_series_sample_threshold(&source);
    let completed = scryer_completed(
        "dl-two-profile-multi-episode",
        source_dir.path().to_str().unwrap(),
        &show.title.id,
        "series",
    );
    record_profile_grab(
        ctx,
        &completed,
        &show.title,
        "Two.Key.Show.S01E01E02.1080p.WEB-DL.H264-GRP",
        "series",
        SubmissionScope::EpisodeSet {
            episode_ids: vec![show.episode_1.id.clone(), show.episode_2.id.clone()],
        },
        DownloadSubmissionPurpose::Standard,
        &show.added,
    )
    .await;

    let result = import_completed_download(&show.app, &show.user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    assert_kept(ctx, &show.app, &show.title, &main_e01, &kept_e01).await;
    assert_kept(ctx, &show.app, &show.title, &main_e02, &kept_e02).await;
    // The listing has one row per episode link.
    let files = title_files(ctx, &show.title).await;
    let added_links = files
        .iter()
        .filter(|file| file.profile_slot == show.added)
        .collect::<Vec<_>>();
    assert_eq!(files.len(), 4, "{files:#?}");
    assert_eq!(added_links.len(), 2, "{files:#?}");
    assert_eq!(
        added_links[0].id, added_links[1].id,
        "one file, two episodes"
    );
    assert!(
        added_links
            .iter()
            .all(|file| file.role == scryer_application::MediaFileRole::Primary),
        "{files:#?}"
    );
    for episode in [&show.episode_1, &show.episode_2] {
        assert_eq!(
            scope_status(
                ctx,
                &show.title,
                AcquisitionScopeKey::Episode(&episode.id),
                &ProfileSlot::main()
            )
            .await,
            AcquisitionScopeStatus::Wanted,
            "main's wanted rows are untouched"
        );
        assert_eq!(
            scope_status(
                ctx,
                &show.title,
                AcquisitionScopeKey::Episode(&episode.id),
                &show.added
            )
            .await,
            AcquisitionScopeStatus::Completed,
        );
    }
}

/// A two-episode file that upgrades two single-episode files, each the
/// primary of its episode, takes the primary role for both episodes. The
/// added profile has no file here and is not involved.
#[tokio::test]
async fn a_multi_episode_upgrade_over_two_primaries_is_primary_for_both_episodes() {
    let show = two_profile_show("title-multi-episode-upgrade-roles").await;
    let ctx = &show.ctx;
    let old_e01 = show_folder(&show).join("Main E01.mkv");
    let old_e02 = show_folder(&show).join("Main E02.mkv");
    for (path, episode) in [(&old_e01, &show.episode_1), (&old_e02, &show.episode_2)] {
        seed_profile_file(
            ctx,
            &show.title,
            path,
            720,
            scryer_application::MediaFileRole::Primary,
            &ProfileSlot::main(),
            Some(episode),
        )
        .await;
        seed_profile_scope(
            ctx,
            &show.title,
            Some(episode),
            None,
            AcquisitionScopeStatus::Grabbed,
            &ProfileSlot::main(),
        )
        .await;
    }

    let source_dir = tempfile::tempdir().expect("source tempdir");
    let source = copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Show.S01E01E02.1080p.WEB-DL.H264.mkv",
    );
    pad_file_past_series_sample_threshold(&source);
    let completed = scryer_completed(
        "dl-multi-episode-upgrade-roles",
        source_dir.path().to_str().unwrap(),
        &show.title.id,
        "series",
    );
    record_grab_submission(
        ctx,
        &completed,
        &show.title,
        "Two.Key.Show.S01E01E02.1080p.WEB-DL.H264-GRP",
        "series",
        SubmissionScope::EpisodeSet {
            episode_ids: vec![show.episode_1.id.clone(), show.episode_2.id.clone()],
        },
    )
    .await;

    let result = import_completed_download(&show.app, &show.user, &completed)
        .await
        .expect("import completed download");

    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    let files = title_files(ctx, &show.title).await;
    assert!(
        !old_e01.exists() && !old_e02.exists(),
        "both 720p files left: {files:#?}"
    );
    // The listing has one row per episode link.
    assert_eq!(files.len(), 2, "{files:#?}");
    assert_eq!(
        files[0].id, files[1].id,
        "one file, two episodes: {files:#?}"
    );
    let mut episodes = files
        .iter()
        .map(|file| file.episode_id.clone())
        .collect::<Vec<_>>();
    episodes.sort();
    let mut expected = vec![
        Some(show.episode_1.id.clone()),
        Some(show.episode_2.id.clone()),
    ];
    expected.sort();
    assert_eq!(episodes, expected, "{files:#?}");
    assert!(
        files
            .iter()
            .all(|file| file.role == scryer_application::MediaFileRole::Primary),
        "the replacement is the primary of both episodes: {files:#?}"
    );
}

/// An added profile's episode whose destination is main's file for that
/// episode is held, and the added profile's episode stays grabbed.
#[tokio::test]
async fn an_added_profile_episode_onto_mains_file_is_held_not_completed() {
    // A template that does not name the quality profile, saved before the
    // profile was added, gives both profiles the same destination.
    let show = two_profile_show_with_template(
        "title-two-profile-episode-collision",
        Some(UNNAMED_PROFILE_SERIES_TEMPLATE),
    )
    .await;
    let ctx = &show.ctx;
    let main_source = tempfile::tempdir().expect("main source tempdir");
    let main_video = copy_import_fixture(
        main_source.path(),
        1080,
        "Two.Key.Show.S01E01.1080p.WEB-DL.H264.mkv",
    );
    pad_file_past_series_sample_threshold(&main_video);
    let main_import = import_completed_download(
        &show.app,
        &show.user,
        &scryer_completed(
            "dl-two-profile-episode-collision-main",
            main_source.path().to_str().unwrap(),
            &show.title.id,
            "series",
        ),
    )
    .await
    .expect("import main's episode");
    assert_eq!(
        main_import.decision,
        ImportDecision::Imported,
        "{main_import:?}"
    );
    let main_file = title_files(ctx, &show.title)
        .await
        .into_iter()
        .next()
        .expect("main's episode file")
        .id;
    let kept = keep_file(ctx, &show.title, &main_file).await;
    seed_profile_scope(
        ctx,
        &show.title,
        Some(&show.episode_1),
        None,
        AcquisitionScopeStatus::Grabbed,
        &show.added,
    )
    .await;

    let source_dir = tempfile::tempdir().expect("source tempdir");
    let source = copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Show.S01E01.1080p.WEB-DL.H264.mkv",
    );
    pad_file_past_series_sample_threshold(&source);
    let completed = scryer_completed(
        "dl-two-profile-episode-collision-added",
        source_dir.path().to_str().unwrap(),
        &show.title.id,
        "series",
    );
    record_profile_grab(
        ctx,
        &completed,
        &show.title,
        "Two.Key.Show.S01E01.1080p.WEB-DL.H264-GRP",
        "series",
        SubmissionScope::Episode {
            episode_id: show.episode_1.id.clone(),
        },
        DownloadSubmissionPurpose::Standard,
        &show.added,
    )
    .await;

    let result = import_completed_download(&show.app, &show.user, &completed)
        .await
        .expect("import completed download");

    assert_ne!(result.decision, ImportDecision::Imported, "{result:?}");
    assert_ne!(
        result.skip_reason,
        Some(ImportSkipReason::AlreadyImported),
        "{result:?}"
    );
    assert!(source.exists(), "the held download stays where it is");
    assert_kept(ctx, &show.app, &show.title, &main_file, &kept).await;
    assert_eq!(title_files(ctx, &show.title).await.len(), 1);
    assert_eq!(
        scope_status(
            ctx,
            &show.title,
            AcquisitionScopeKey::Episode(&show.episode_1.id),
            &show.added
        )
        .await,
        AcquisitionScopeStatus::Grabbed,
        "a file kept for another profile does not complete this one"
    );
}

/// A series movie grabbed for the added profile lands under its own name,
/// marked with the profile's name, beside main's file; the added profile's
/// later upgrade replaces only its own file, in place.
#[tokio::test]
async fn an_added_profile_series_movie_lands_and_upgrades_beside_mains() {
    let show = two_profile_show("title-two-profile-series-movie").await;
    let ctx = &show.ctx;
    let link = seed_series_movie_link(ctx, &show.title).await;
    let release = format!("Two.Key.Show.{}.2024", link.movie.title.replace(' ', "."));

    // Manual imports: the synthetic clip is a second long, which an automatic
    // import of a 90-minute film refuses as a sample.
    let import_series_movie = |item: &'static str, resolution: u32, slot: ProfileSlot| {
        let show = &show;
        let link = &link;
        let release = &release;
        async move {
            let source_dir = tempfile::tempdir().expect("source tempdir");
            let source = copy_import_fixture(
                source_dir.path(),
                resolution,
                &format!("{release}.{resolution}p.WEB-DL.H264.mkv"),
            );
            pad_file_past_series_sample_threshold(&source);
            let completed = scryer_completed(
                item,
                source_dir.path().to_str().unwrap(),
                &show.title.id,
                "series",
            );
            let download_id = record_profile_grab(
                &show.ctx,
                &completed,
                &show.title,
                &format!("{release}.{resolution}p.WEB-DL.H264-GRP"),
                "series",
                SubmissionScope::SeriesMovie {
                    series_movie_link_id: link.id.clone(),
                },
                DownloadSubmissionPurpose::Standard,
                &slot,
            )
            .await;
            let import_id = ImportStore::new(show.ctx.db.datastore())
                .queue_import_request_with_identity_for_download(
                    ClientJobLocator::for_import_artifact(
                        Some(&completed.client_id),
                        &completed.client_type,
                        &completed.download_client_item_id,
                    ),
                    "manual_import".to_string(),
                    "{}".to_string(),
                    None,
                    Some(&download_id),
                )
                .await
                .expect("queue manual import record");
            let mut mapping = movie_manual_mapping(&source);
            mapping.series_movie_link_id = Some(link.id.clone());
            mapping.profile_slot = Some(slot);
            let mut results = scryer_application::execute_manual_import(
                &show.app,
                &show.user,
                &import_id,
                &show.title.id,
                Some(&completed),
                vec![mapping],
                Some(source_dir.path().to_path_buf()),
            )
            .await
            .expect("execute manual import");
            assert_eq!(results.len(), 1, "{results:#?}");
            results.remove(0)
        }
    };

    let main_import = import_series_movie(
        "dl-two-profile-series-movie-main",
        1080,
        ProfileSlot::main(),
    )
    .await;
    assert!(main_import.success, "{main_import:?}");
    let main_file = title_files(ctx, &show.title)
        .await
        .into_iter()
        .next()
        .expect("main's series movie file")
        .id;
    let kept = keep_file(ctx, &show.title, &main_file).await;
    seed_profile_scope(
        ctx,
        &show.title,
        None,
        Some(&link.id),
        AcquisitionScopeStatus::Grabbed,
        &show.added,
    )
    .await;

    let added_import =
        import_series_movie("dl-two-profile-series-movie-added", 720, show.added.clone()).await;
    assert!(added_import.success, "{added_import:?}");
    let added_dest = PathBuf::from(added_import.dest_path.clone().expect("dest path"));
    assert_ne!(added_dest, kept.path);
    assert!(
        added_dest
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| stem.ends_with(" - 4K")),
        "the added profile's file name carries its profile's name: {}",
        added_dest.display()
    );
    assert_kept(ctx, &show.app, &show.title, &main_file, &kept).await;
    assert_eq!(
        scope_status(
            ctx,
            &show.title,
            AcquisitionScopeKey::SeriesMovieLink(&link.id),
            &show.added
        )
        .await,
        AcquisitionScopeStatus::Completed,
    );

    let files = title_files(ctx, &show.title).await;
    assert_eq!(files.len(), 2, "{files:#?}");
    let added_file = files
        .iter()
        .find(|file| Path::new(&file.file_path) == added_dest)
        .expect("the added profile's row");
    assert_eq!(added_file.profile_slot, show.added);
    assert_eq!(added_file.role, scryer_application::MediaFileRole::Primary);
}

// ---------------------------------------------------------------------------
// Rescans
// ---------------------------------------------------------------------------

fn file_at<'a>(
    files: &'a [scryer_application::TitleMediaFile],
    path: &Path,
) -> &'a scryer_application::TitleMediaFile {
    files
        .iter()
        .find(|file| Path::new(&file.file_path) == path)
        .unwrap_or_else(|| panic!("no row for {}: {files:#?}", path.display()))
}

/// A rescan elects a primary inside each quality profile: two main primaries
/// resolve to one, and the added profile's primary keeps its role.
#[tokio::test]
async fn a_rescan_elects_each_quality_profiles_movie_primary_apart() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-movie-rescan",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let folder = dest_root.path().join("Two Key Movie (2024)");
    let main_best = folder.join("Two Key Movie (2024) - Main 1080p.mkv");
    let main_other = folder.join("Two Key Movie (2024) - Main 720p.mkv");
    let added_file = folder.join("Two Key Movie (2024) - Added 720p.mkv");
    for (path, resolution, slot) in [
        (&main_best, 1080, ProfileSlot::main()),
        (&main_other, 720, ProfileSlot::main()),
        (&added_file, 720, added.clone()),
    ] {
        seed_profile_file(
            &ctx,
            &title,
            path,
            resolution,
            scryer_application::MediaFileRole::Primary,
            &slot,
            None,
        )
        .await;
    }

    app.scan_title_library(&user, &title.id)
        .await
        .expect("rescan the movie");

    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 3, "{files:#?}");
    let main_primaries = files
        .iter()
        .filter(|file| file.profile_slot.is_main() && file.role.is_primary())
        .count();
    assert_eq!(main_primaries, 1, "main keeps one primary: {files:#?}");
    let added_row = file_at(&files, &added_file);
    assert_eq!(added_row.profile_slot, added);
    assert_eq!(
        added_row.role,
        scryer_application::MediaFileRole::Primary,
        "the added profile's primary is not judged against main's files"
    );
    let user_recycled = app
        .list_recycled_items(&user, None)
        .await
        .expect("list recycled items");
    assert!(user_recycled.is_empty(), "{user_recycled:#?}");
    for path in [&main_best, &main_other, &added_file] {
        assert!(path.exists(), "{} stays on disk", path.display());
    }
}

/// A rescan that finds only the added profile's file completes that
/// profile's wanted row and leaves main's movie wanted.
#[tokio::test]
async fn a_rescan_that_refinds_an_added_profile_movie_file_leaves_main_wanted() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-movie-refind",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let added_file = dest_root
        .path()
        .join("Two Key Movie (2024)")
        .join("Two Key Movie (2024) - Added 1080p.mkv");
    seed_profile_file(
        &ctx,
        &title,
        &added_file,
        1080,
        scryer_application::MediaFileRole::Primary,
        &added,
        None,
    )
    .await;
    for slot in [ProfileSlot::main(), added.clone()] {
        seed_profile_scope(
            &ctx,
            &title,
            None,
            None,
            AcquisitionScopeStatus::Wanted,
            &slot,
        )
        .await;
    }

    app.scan_title_library(&user, &title.id)
        .await
        .expect("rescan the movie");

    assert_eq!(
        scope_status(
            &ctx,
            &title,
            AcquisitionScopeKey::Title,
            &ProfileSlot::main()
        )
        .await,
        AcquisitionScopeStatus::Wanted,
        "another profile's file does not cover main's movie"
    );
    assert_eq!(
        scope_status(&ctx, &title, AcquisitionScopeKey::Title, &added).await,
        AcquisitionScopeStatus::Completed,
    );
    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 1, "a rescan adds no row: {files:#?}");
    let row = file_at(&files, &added_file);
    assert_eq!(row.profile_slot, added, "a rescan never re-keys a file");
    assert_eq!(row.role, scryer_application::MediaFileRole::Primary);
}

/// A rescan of an episode with a primary under each quality profile keeps
/// both. An episode only the added profile holds completes that profile's
/// row and stays wanted for main.
#[tokio::test]
async fn a_rescan_keeps_each_quality_profiles_episode_primary_and_wanted_state() {
    let show = two_profile_show("title-two-profile-episode-rescan").await;
    let ctx = &show.ctx;
    let main_e01 = show_folder(&show).join("Two Key Show - S01E01 - Main.mkv");
    let added_e01 = show_folder(&show).join("Two Key Show - S01E01 - Added.mkv");
    let added_e02 = show_folder(&show).join("Two Key Show - S01E02 - Added.mkv");
    for (path, slot, episode) in [
        (&main_e01, ProfileSlot::main(), &show.episode_1),
        (&added_e01, show.added.clone(), &show.episode_1),
        (&added_e02, show.added.clone(), &show.episode_2),
    ] {
        seed_profile_file(
            ctx,
            &show.title,
            path,
            1080,
            scryer_application::MediaFileRole::Primary,
            &slot,
            Some(episode),
        )
        .await;
    }
    for slot in [ProfileSlot::main(), show.added.clone()] {
        seed_profile_scope(
            ctx,
            &show.title,
            Some(&show.episode_2),
            None,
            AcquisitionScopeStatus::Wanted,
            &slot,
        )
        .await;
    }

    show.app
        .scan_title_library(&show.user, &show.title.id)
        .await
        .expect("rescan the show");

    let files = title_files(ctx, &show.title).await;
    assert_eq!(files.len(), 3, "a rescan adds no row: {files:#?}");
    for (path, slot) in [
        (&main_e01, ProfileSlot::main()),
        (&added_e01, show.added.clone()),
        (&added_e02, show.added.clone()),
    ] {
        let row = file_at(&files, path);
        assert_eq!(row.profile_slot, slot, "a rescan never re-keys a file");
        assert_eq!(
            row.role,
            scryer_application::MediaFileRole::Primary,
            "{} keeps its primary: {files:#?}",
            path.display()
        );
    }
    assert_eq!(
        scope_status(
            ctx,
            &show.title,
            AcquisitionScopeKey::Episode(&show.episode_2.id),
            &ProfileSlot::main()
        )
        .await,
        AcquisitionScopeStatus::Wanted,
        "another profile's file does not cover main's episode"
    );
    assert_eq!(
        scope_status(
            ctx,
            &show.title,
            AcquisitionScopeKey::Episode(&show.episode_2.id),
            &show.added
        )
        .await,
        AcquisitionScopeStatus::Completed,
    );
}

// ---------------------------------------------------------------------------
// Recycle restore
// ---------------------------------------------------------------------------

/// A file an added profile's upgrade recycled comes back under that profile
/// when restored, and main's primary stays as it was.
#[tokio::test]
async fn a_restored_added_profile_file_returns_under_its_quality_profile() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-two-profile-restore",
        "Two Key Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let folder = dest_root.path().join("Two Key Movie (2024)");
    let main_file = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Main Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let added_old = folder.join("Added Copy.mkv");
    seed_profile_file(
        &ctx,
        &title,
        &added_old,
        720,
        scryer_application::MediaFileRole::Primary,
        &added,
        None,
    )
    .await;
    let source_dir = tempfile::tempdir().expect("source tempdir");
    copy_import_fixture(
        source_dir.path(),
        1080,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264.mkv",
    );
    let completed = scryer_completed(
        "dl-two-profile-restore",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    record_profile_grab(
        &ctx,
        &completed,
        &title,
        "Two.Key.Movie.2024.1080p.WEB-DL.H264-GRP",
        "movie",
        SubmissionScope::Title,
        DownloadSubmissionPurpose::Standard,
        &added,
    )
    .await;
    let result = import_completed_download(&app, &user, &completed)
        .await
        .expect("import completed download");
    assert!(result.upgrade, "{result:?}");
    assert!(!added_old.exists(), "the replaced file was recycled");
    let kept = keep_file(&ctx, &title, &main_file).await;

    let entry = app
        .list_recycled_items(&user, None)
        .await
        .expect("list recycled items")
        .into_iter()
        .find(|item| Path::new(&item.original_path) == added_old)
        .expect("the replaced file's recycle entry");
    app.restore_recycled_item(&user, &entry.id)
        .await
        .expect("restore the recycled file");

    assert!(added_old.exists(), "the file is back on disk");
    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 3, "{files:#?}");
    let restored = file_at(&files, &added_old);
    assert_eq!(
        restored.profile_slot, added,
        "the restored file is filed under its own quality profile"
    );
    let added_primaries = files
        .iter()
        .filter(|file| file.profile_slot == added && file.role.is_primary())
        .count();
    assert_eq!(added_primaries, 1, "{files:#?}");
    let after = files
        .iter()
        .find(|file| file.id == main_file)
        .expect("main's row");
    assert_eq!(format!("{after:?}"), kept.row, "main's row is untouched");
    assert_eq!(
        std::fs::read(&kept.path).expect("main's file is on disk"),
        kept.bytes
    );
}

// ---------------------------------------------------------------------------
// Naming
// ---------------------------------------------------------------------------

/// A movie file name template that names each quality profile's file apart.
const PROFILE_MOVIE_TEMPLATE: &str =
    "{title} ({year}) - {quality}{?quality_profile: - {quality_profile}}.{ext}";

/// Movie and series templates that do not name the quality profile, so a
/// title's profiles share one destination.
const UNNAMED_PROFILE_MOVIE_TEMPLATE: &str = "{title} ({year}) - {quality}.{ext}";
const UNNAMED_PROFILE_SERIES_TEMPLATE: &str = "{title} - S{season:2}E{episode:2} - {quality}.{ext}";

/// Import `release` as a completed download grabbed for `profile_slot`.
#[allow(clippy::too_many_arguments)]
async fn import_profile_movie(
    ctx: &TestContext,
    app: &scryer_application::AppUseCase,
    user: &scryer_domain::User,
    title: &Title,
    item_id: &str,
    release: &str,
    profile_slot: &ProfileSlot,
) -> scryer_domain::ImportResult {
    let source_dir = tempfile::tempdir().expect("source tempdir");
    copy_import_fixture(source_dir.path(), 1080, &format!("{release}.mkv"));
    let completed = scryer_completed(
        item_id,
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    record_profile_grab(
        ctx,
        &completed,
        title,
        release,
        "movie",
        SubmissionScope::Title,
        DownloadSubmissionPurpose::Standard,
        profile_slot,
    )
    .await;
    let result = import_completed_download(app, user, &completed)
        .await
        .expect("import completed download");
    assert_eq!(result.decision, ImportDecision::Imported, "{result:?}");
    result
}

fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .expect("a file name")
        .to_string()
}

/// With the quality profile token in the template, the added profile's file
/// lands beside main's under its own name, and main's name carries nothing
/// extra.
#[tokio::test]
async fn imports_name_each_quality_profiles_movie_file_apart() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-profile-token-import",
        "Token Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        Some(true),
        Some(PROFILE_MOVIE_TEMPLATE),
    )
    .await
    .expect("save a template naming the quality profile");

    let main = import_profile_movie(
        &ctx,
        &app,
        &user,
        &title,
        "dl-token-main",
        "Token.Movie.2024.1080p.WEB-DL.H264-GRP",
        &ProfileSlot::main(),
    )
    .await;
    let added_import = import_profile_movie(
        &ctx,
        &app,
        &user,
        &title,
        "dl-token-added",
        "Token.Movie.2024.1080p.BluRay.x264-GRP",
        &added,
    )
    .await;

    let main_path = main.dest_path.expect("main's destination");
    let added_path = added_import.dest_path.expect("the added destination");
    assert!(!file_name(&main_path).contains(" - 4K"), "{main_path}");
    assert!(
        file_name(&added_path).ends_with(" - 4K.mkv"),
        "{added_path}"
    );
    assert_eq!(
        Path::new(&main_path).parent(),
        Path::new(&added_path).parent()
    );
    assert!(Path::new(&main_path).exists());
    assert!(Path::new(&added_path).exists());

    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 2, "{files:#?}");
    let main_row = file_at(&files, Path::new(&main_path));
    let added_row = file_at(&files, Path::new(&added_path));
    assert_eq!(main_row.profile_slot, ProfileSlot::main());
    assert_eq!(added_row.profile_slot, added);
    assert_eq!(main_row.role, scryer_application::MediaFileRole::Primary);
    assert_eq!(added_row.role, scryer_application::MediaFileRole::Primary);
}

/// A rename plans each quality profile's file under its own name, so
/// neither takes the other's.
#[tokio::test]
async fn a_rename_names_each_quality_profiles_movie_file_apart() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-profile-token-rename",
        "Rename Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    update_rename_settings(&ctx, &app, MediaFacet::Movie, Some(false), None)
        .await
        .expect("turn renaming off");
    let main = import_profile_movie(
        &ctx,
        &app,
        &user,
        &title,
        "dl-rename-main",
        "Rename.Movie.2024.1080p.WEB-DL.H264-GRP",
        &ProfileSlot::main(),
    )
    .await;
    let added_import = import_profile_movie(
        &ctx,
        &app,
        &user,
        &title,
        "dl-rename-added",
        "Rename.Movie.2024.1080p.BluRay.x264-GRP",
        &added,
    )
    .await;
    update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        Some(true),
        Some(PROFILE_MOVIE_TEMPLATE),
    )
    .await
    .expect("save a template naming the quality profile");

    let plan = app
        .preview_rename_for_title(&user, &title.id, MediaFacet::Movie)
        .await
        .expect("preview the rename");
    let files = title_files(&ctx, &title).await;
    let proposed = |path: &str| {
        let file = file_at(&files, Path::new(path));
        let item = plan
            .items
            .iter()
            .find(|item| item.media_file_id.as_deref() == Some(file.id.as_str()))
            .unwrap_or_else(|| panic!("an item for {path}: {:#?}", plan.items));
        assert!(!item.collision, "{item:#?}");
        file_name(item.proposed_path.as_deref().expect("a proposed path"))
    };
    let main_name = proposed(main.dest_path.as_deref().unwrap());
    let added_name = proposed(added_import.dest_path.as_deref().unwrap());
    assert!(
        main_name.starts_with("Rename Movie (2024) - "),
        "{main_name}"
    );
    assert!(!main_name.contains(" - 4K"), "{main_name}");
    assert!(added_name.ends_with(" - 4K.mkv"), "{added_name}");
    assert_ne!(main_name, added_name);
}

/// A file kept under a quality profile the title no longer has keeps its
/// name: a rename leaves it out rather than give it the main profile's name.
#[tokio::test]
async fn a_rename_leaves_a_file_under_a_removed_quality_profile_alone() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-profile-removed-rename",
        "Rename Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    update_rename_settings(&ctx, &app, MediaFacet::Movie, Some(false), None)
        .await
        .expect("turn renaming off");
    let main = import_profile_movie(
        &ctx,
        &app,
        &user,
        &title,
        "dl-removed-main",
        "Rename.Movie.2024.1080p.WEB-DL.H264-GRP",
        &ProfileSlot::main(),
    )
    .await;
    let added_import = import_profile_movie(
        &ctx,
        &app,
        &user,
        &title,
        "dl-removed-added",
        "Rename.Movie.2024.1080p.BluRay.x264-GRP",
        &added,
    )
    .await;
    assert!(
        app.remove_library_profile_slot(&user, &movie_library_id(), added.as_str())
            .await
            .expect("remove the added profile")
    );
    update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        Some(true),
        Some(PROFILE_MOVIE_TEMPLATE),
    )
    .await
    .expect("save a template naming the quality profile");

    let plan = app
        .preview_rename_for_title(&user, &title.id, MediaFacet::Movie)
        .await
        .expect("preview the rename");
    let files = title_files(&ctx, &title).await;
    let main_row = file_at(&files, Path::new(main.dest_path.as_deref().unwrap()));
    let added_row = file_at(
        &files,
        Path::new(added_import.dest_path.as_deref().unwrap()),
    );
    assert_eq!(added_row.profile_slot, added, "the file keeps its key");
    assert!(
        plan.items
            .iter()
            .all(|item| item.media_file_id.as_deref() != Some(added_row.id.as_str())),
        "{:#?}",
        plan.items
    );
    assert!(
        plan.items
            .iter()
            .any(|item| item.media_file_id.as_deref() == Some(main_row.id.as_str())),
        "{:#?}",
        plan.items
    );
}

/// A slot store whose read of titles' quality profiles fails once `fail` is
/// set; everything else goes to `inner`.
struct UnreadableTitleProfiles {
    inner: QualityProfileSlotStore,
    fail: std::sync::atomic::AtomicBool,
}

#[async_trait::async_trait]
impl QualityProfileSlotRepository for UnreadableTitleProfiles {
    async fn list_library_profile_slots(
        &self,
        library_id: &str,
    ) -> scryer_application::AppResult<Vec<scryer_domain::LibraryProfileSlot>> {
        self.inner.list_library_profile_slots(library_id).await
    }

    async fn upsert_library_profile_slot(
        &self,
        slot: &scryer_domain::LibraryProfileSlot,
    ) -> scryer_application::AppResult<()> {
        self.inner.upsert_library_profile_slot(slot).await
    }

    async fn delete_library_profile_slot(
        &self,
        library_id: &str,
        profile_slot: &ProfileSlot,
    ) -> scryer_application::AppResult<bool> {
        self.inner
            .delete_library_profile_slot(library_id, profile_slot)
            .await
    }

    async fn list_title_profile_slot_overrides(
        &self,
        title_id: &str,
    ) -> scryer_application::AppResult<Vec<scryer_domain::TitleProfileSlotOverride>> {
        self.inner.list_title_profile_slot_overrides(title_id).await
    }

    async fn upsert_title_profile_slot_override(
        &self,
        choice: &scryer_domain::TitleProfileSlotOverride,
    ) -> scryer_application::AppResult<()> {
        self.inner.upsert_title_profile_slot_override(choice).await
    }

    async fn delete_title_profile_slot_override(
        &self,
        title_id: &str,
        profile_slot: &ProfileSlot,
    ) -> scryer_application::AppResult<bool> {
        self.inner
            .delete_title_profile_slot_override(title_id, profile_slot)
            .await
    }

    async fn effective_profile_slots_for_titles(
        &self,
        title_ids: &[String],
    ) -> scryer_application::AppResult<
        std::collections::HashMap<String, Vec<scryer_domain::EffectiveProfileSlot>>,
    > {
        if self.fail.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(scryer_application::AppError::Repository(
                "title quality profiles unavailable".into(),
            ));
        }
        self.inner
            .effective_profile_slots_for_titles(title_ids)
            .await
    }

    async fn list_all_library_profile_slots(
        &self,
    ) -> scryer_application::AppResult<Vec<scryer_domain::LibraryProfileSlot>> {
        self.inner.list_all_library_profile_slots().await
    }

    async fn retire_profile_slot_state(
        &self,
        scope: &scryer_application::ProfileSlotRetireScope,
        profile_slot: &ProfileSlot,
    ) -> scryer_application::AppResult<scryer_application::ProfileSlotRetirement> {
        self.inner
            .retire_profile_slot_state(scope, profile_slot)
            .await
    }

    async fn quality_profile_slot_references(
        &self,
    ) -> scryer_application::AppResult<Vec<scryer_application::QualityProfileSlotReference>> {
        self.inner.quality_profile_slot_references().await
    }
}

/// When the titles' quality profiles cannot be read, a rename holds only the
/// titles that keep an added quality profile's file; a title with only main
/// files is planned as before, and no added file is given main's name.
#[tokio::test]
async fn an_unreadable_quality_profile_read_holds_only_titles_with_added_files() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let two_profiles = add_movie_title(
        &ctx,
        "title-profile-unreadable-two",
        "Rename Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let main_only = add_movie_title(
        &ctx,
        "title-profile-unreadable-main",
        "Other Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let store = Arc::new(UnreadableTitleProfiles {
        inner: QualityProfileSlotStore::new(ctx.db.datastore()),
        fail: std::sync::atomic::AtomicBool::new(false),
    });
    let (app, added) = app_with_added_profile_in(&ctx, &movie_library_id(), store.clone()).await;
    update_rename_settings(&ctx, &app, MediaFacet::Movie, Some(false), None)
        .await
        .expect("turn renaming off");
    let main = import_profile_movie(
        &ctx,
        &app,
        &user,
        &two_profiles,
        "dl-unreadable-main",
        "Rename.Movie.2024.1080p.WEB-DL.H264-GRP",
        &ProfileSlot::main(),
    )
    .await;
    let added_import = import_profile_movie(
        &ctx,
        &app,
        &user,
        &two_profiles,
        "dl-unreadable-added",
        "Rename.Movie.2024.1080p.BluRay.x264-GRP",
        &added,
    )
    .await;
    let other = import_profile_movie(
        &ctx,
        &app,
        &user,
        &main_only,
        "dl-unreadable-other",
        "Other.Movie.2024.1080p.WEB-DL.H264-GRP",
        &ProfileSlot::main(),
    )
    .await;
    update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        Some(true),
        Some(PROFILE_MOVIE_TEMPLATE),
    )
    .await
    .expect("save a template naming the quality profile");
    store.fail.store(true, std::sync::atomic::Ordering::SeqCst);

    let plans = app
        .preview_rename_for_titles(
            &user,
            &[two_profiles.id.clone(), main_only.id.clone()],
            MediaFacet::Movie,
        )
        .await
        .expect("the batch still plans");
    let items = plans
        .iter()
        .flat_map(|plan| plan.items.iter())
        .collect::<Vec<_>>();
    let item_for = |path: &str, files: &[scryer_application::TitleMediaFile]| {
        let file = file_at(files, Path::new(path));
        items
            .iter()
            .copied()
            .find(|item| item.media_file_id.as_deref() == Some(file.id.as_str()))
            .unwrap_or_else(|| panic!("an item for {path}: {items:#?}"))
            .clone()
    };
    let held_files = title_files(&ctx, &two_profiles).await;
    for path in [&main.dest_path, &added_import.dest_path] {
        let item = item_for(path.as_deref().unwrap(), &held_files);
        assert_eq!(
            item.reason_code,
            scryer_application::RenameReason::QualityProfileNamesUnavailable.into(),
            "{item:#?}"
        );
        assert!(item.proposed_path.is_none(), "{item:#?}");
    }
    let other_files = title_files(&ctx, &main_only).await;
    let item = item_for(other.dest_path.as_deref().unwrap(), &other_files);
    assert_ne!(
        item.reason_code,
        scryer_application::RenameReason::QualityProfileNamesUnavailable.into(),
        "{item:#?}"
    );
    assert!(item.proposed_path.is_some(), "{item:#?}");
}

/// While a library keeps an added quality profile's files in the main
/// profile's folder, its facet's template has to tell them apart.
#[tokio::test]
async fn a_template_without_the_quality_profile_token_is_refused_while_a_library_shares_a_folder() {
    let ctx = TestContext::new().await;
    let (app, _added) = app_with_added_profile(&ctx, &movie_library_id()).await;

    let error = update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        None,
        Some("{title} ({year}) [{quality}].{ext}"),
    )
    .await
    .expect_err("a template that cannot tell the profiles apart");
    assert_eq!(
        error
            .validation_reason()
            .and_then(scryer_application::LibraryReason::parse),
        Some(scryer_application::LibraryReason::TemplateQualityProfileTokenRequired)
    );

    let saved = update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        None,
        Some(PROFILE_MOVIE_TEMPLATE),
    )
    .await
    .expect("a template naming the quality profile");
    assert_eq!(saved.rename_template, PROFILE_MOVIE_TEMPLATE);

    // No series library adds a quality profile, so series keep any template.
    update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Series,
        None,
        Some("{title} - S{season:2}E{episode:2}.{ext}"),
    )
    .await
    .expect("a series template");
}

/// A library adds a same-folder quality profile only once the facet's
/// template names it, and never directly after a dot.
#[tokio::test]
async fn adding_a_same_folder_quality_profile_waits_for_a_template_that_names_it() {
    let ctx = TestContext::new().await;
    let app = app_with_real_imports(&ctx)
        .await
        .with_test_overrides(|builder| {
            builder.with_quality_profile_slot_store(Arc::new(QualityProfileSlotStore::new(
                ctx.db.datastore(),
            )))
        });
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let library_id = movie_library_id();
    let add = || {
        app.set_library_profile_slot(
            &user,
            &library_id,
            LibraryProfileSlotInput {
                profile_slot: None,
                quality_profile_id: "4k".into(),
                position: None,
                placement: ProfileSlotPlacement::SameFolder,
            },
        )
    };

    update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        None,
        Some("{title} ({year}) - {quality}.{ext}"),
    )
    .await
    .expect("a template without the token, while no profile is added");
    let error = add().await.expect_err("the template does not name it");
    assert_eq!(
        error.validation_reason(),
        Some(
            scryer_application::error_reasons::profile_slots::ProfileSlotsReason::SameFolderTemplateLacksQualityProfile.code()
        )
    );
    let error = update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        None,
        Some("{title} ({year}) - {quality}{?quality_profile:.{quality_profile}}.{ext}"),
    )
    .await
    .expect_err("the quality profile directly after a dot");
    assert_eq!(
        error
            .validation_reason()
            .and_then(scryer_application::LibraryReason::parse),
        Some(scryer_application::LibraryReason::TemplateQualityProfileTokenAfterDot)
    );
    update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        None,
        Some(PROFILE_MOVIE_TEMPLATE),
    )
    .await
    .expect("a template naming the quality profile");
    add().await.expect("add the 4K quality profile");
}

// ---------------------------------------------------------------------------
// Moving a file to another quality profile
// ---------------------------------------------------------------------------

fn file_by_id<'a>(
    files: &'a [scryer_application::TitleMediaFile],
    file_id: &str,
) -> &'a scryer_application::TitleMediaFile {
    files
        .iter()
        .find(|file| file.id == file_id)
        .unwrap_or_else(|| panic!("no row for {file_id}: {files:#?}"))
}

async fn assert_nothing_recycled(ctx: &TestContext, app: &scryer_application::AppUseCase) {
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let recycled = app
        .list_recycled_items(&user, None)
        .await
        .expect("list recycled items");
    assert!(recycled.is_empty(), "{recycled:#?}");
}

/// A movie file moved to a quality profile with no primary file arrives as
/// its primary; one moved to a profile that has one arrives additional, and
/// the profile's primary keeps its role. The main profile's primary is left
/// alone throughout, and nothing is recycled.
#[tokio::test]
async fn a_movie_file_moved_to_another_quality_profile_takes_its_role_there_alone() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-profile-move-movie",
        "Move Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    disable_rename(&ctx, MediaFacet::Movie).await;
    let folder = dest_root.path().join("Move Movie (2024)");
    let main_primary = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Main Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let first_extra = folder.join("First Extra.mkv");
    let first_extra_id = seed_profile_file(
        &ctx,
        &title,
        &first_extra,
        720,
        scryer_application::MediaFileRole::Additional,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let second_extra_id = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Second Extra.mkv"),
        720,
        scryer_application::MediaFileRole::Additional,
        &ProfileSlot::main(),
        None,
    )
    .await;
    seed_profile_scope(
        &ctx,
        &title,
        None,
        None,
        AcquisitionScopeStatus::Wanted,
        &added,
    )
    .await;
    let kept_main = keep_file(&ctx, &title, &main_primary).await;

    let first = app
        .move_media_file_to_quality_profile(&user, &first_extra_id, added.clone())
        .await
        .expect("move the first extra file");
    assert!(first.arrived_as_primary, "{first:#?}");
    assert!(!first.left_primary, "{first:#?}");
    assert_eq!(first.previous_profile_slot, ProfileSlot::main());
    assert_eq!(first.file.file_path, first_extra.to_string_lossy());
    assert_eq!(first.previous_path, first.file.file_path);
    assert!(
        first_extra.exists(),
        "the renamer is off; the file keeps its name"
    );
    assert_eq!(
        scope_status(&ctx, &title, AcquisitionScopeKey::Title, &added).await,
        AcquisitionScopeStatus::Completed,
        "the added profile has its primary file now"
    );

    let second = app
        .move_media_file_to_quality_profile(&user, &second_extra_id, added.clone())
        .await
        .expect("move the second extra file");
    assert!(!second.arrived_as_primary, "{second:#?}");

    let files = title_files(&ctx, &title).await;
    assert_eq!(files.len(), 3, "{files:#?}");
    let first_row = file_by_id(&files, &first_extra_id);
    assert_eq!(first_row.profile_slot, added);
    assert_eq!(
        first_row.role,
        scryer_application::MediaFileRole::Primary,
        "the added profile's primary is not demoted"
    );
    let second_row = file_by_id(&files, &second_extra_id);
    assert_eq!(second_row.profile_slot, added);
    assert_eq!(
        second_row.role,
        scryer_application::MediaFileRole::Additional
    );
    assert_kept(&ctx, &app, &title, &main_primary, &kept_main).await;
    assert_nothing_recycled(&ctx, &app).await;
}

/// Moving the main profile's primary file leaves main with no primary: its
/// additional file is not promoted in its place.
#[tokio::test]
async fn moving_a_primary_movie_file_promotes_nothing_in_the_profile_it_left() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-profile-move-primary",
        "Primary Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    disable_rename(&ctx, MediaFacet::Movie).await;
    let folder = dest_root.path().join("Primary Movie (2024)");
    let main_primary = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Main Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let main_extra = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Main Extra.mkv"),
        720,
        scryer_application::MediaFileRole::Additional,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let kept_extra = keep_file(&ctx, &title, &main_extra).await;

    let moved = app
        .move_media_file_to_quality_profile(&user, &main_primary, added.clone())
        .await
        .expect("move main's primary file");
    assert!(moved.arrived_as_primary, "{moved:#?}");
    assert!(moved.left_primary, "{moved:#?}");

    let files = title_files(&ctx, &title).await;
    let moved_row = file_by_id(&files, &main_primary);
    assert_eq!(moved_row.profile_slot, added);
    assert_eq!(moved_row.role, scryer_application::MediaFileRole::Primary);
    assert_kept(&ctx, &app, &title, &main_extra, &kept_extra).await;
    assert!(
        files
            .iter()
            .filter(|file| file.profile_slot.is_main())
            .all(|file| file.role == scryer_application::MediaFileRole::Additional),
        "main is left without a primary: {files:#?}"
    );
    assert_nothing_recycled(&ctx, &app).await;
}

/// Settings double whose reads of the renaming switch fail while
/// `fail_rename_switch` is set; everything else goes to `inner`.
struct RenameSwitchFailingSettings {
    inner: Arc<dyn scryer_application::SettingsRepository>,
    fail_rename_switch: std::sync::atomic::AtomicBool,
}

impl RenameSwitchFailingSettings {
    fn check(&self, key_name: &str) -> scryer_application::AppResult<()> {
        if key_name == "rename.enabled"
            && self
                .fail_rename_switch
                .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(scryer_application::AppError::Repository(
                "synthetic settings read failure".into(),
            ));
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl scryer_application::SettingsRepository for RenameSwitchFailingSettings {
    fn invalidate_cache(&self) {
        self.inner.invalidate_cache();
    }

    async fn get_setting_json(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> scryer_application::AppResult<Option<String>> {
        self.check(key_name)?;
        self.inner.get_setting_json(scope, key_name, scope_id).await
    }

    async fn get_setting_json_explicit(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> scryer_application::AppResult<Option<String>> {
        self.check(key_name)?;
        self.inner
            .get_setting_json_explicit(scope, key_name, scope_id)
            .await
    }

    async fn upsert_setting_json(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
        value_json: String,
        source: &str,
        updated_by_user_id: Option<String>,
    ) -> scryer_application::AppResult<()> {
        self.inner
            .upsert_setting_json(
                scope,
                key_name,
                scope_id,
                value_json,
                source,
                updated_by_user_id,
            )
            .await
    }

    async fn delete_setting_value(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> scryer_application::AppResult<()> {
        self.inner
            .delete_setting_value(scope, key_name, scope_id)
            .await
    }

    async fn delete_values_for_scope_id(
        &self,
        scope_id: &str,
    ) -> scryer_application::AppResult<u32> {
        self.inner.delete_values_for_scope_id(scope_id).await
    }
}

/// A failed read of the renaming switch refuses the move before anything
/// changes: the file keeps its quality profile and role, and the same move
/// goes through once the switch can be read.
#[tokio::test]
async fn a_failed_renaming_switch_read_moves_nothing() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-profile-move-settings-failure",
        "Unread Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    disable_rename(&ctx, MediaFacet::Movie).await;
    let settings = Arc::new(RenameSwitchFailingSettings {
        inner: ctx.settings_store.clone(),
        fail_rename_switch: std::sync::atomic::AtomicBool::new(true),
    });
    let app = app.with_test_overrides({
        let settings = settings.clone();
        |builder| builder.with_settings(settings)
    });
    let folder = dest_root.path().join("Unread Movie (2024)");
    let main_primary = seed_profile_file(
        &ctx,
        &title,
        &folder.join("Main Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let kept = keep_file(&ctx, &title, &main_primary).await;

    app.move_media_file_to_quality_profile(&user, &main_primary, added.clone())
        .await
        .expect_err("the renaming switch cannot be read");
    let files = title_files(&ctx, &title).await;
    let row = file_by_id(&files, &main_primary);
    assert!(row.profile_slot.is_main(), "{row:#?}");
    assert_eq!(row.role, scryer_application::MediaFileRole::Primary);
    assert_kept(&ctx, &app, &title, &main_primary, &kept).await;

    settings
        .fail_rename_switch
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let moved = app
        .move_media_file_to_quality_profile(&user, &main_primary, added.clone())
        .await
        .expect("the move goes through once the switch reads");
    assert_eq!(moved.file.profile_slot, added);
    assert_nothing_recycled(&ctx, &app).await;
}

/// With the renamer on, the moved file takes the name its new quality
/// profile renders. When another file already holds that name, the move is
/// refused and the file, its row and the other file stay as they were.
#[tokio::test]
async fn a_moved_movie_file_takes_its_profiles_name_or_stays_as_it_was() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-profile-move-rename",
        "Moved Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let app = app.with_test_overrides(|builder| {
        builder.with_library_renamer(Arc::new(
            scryer_infrastructure_library::media::libraries::renamer::FileSystemLibraryRenamer::new(
            ),
        ))
    });
    update_rename_settings(
        &ctx,
        &app,
        MediaFacet::Movie,
        Some(true),
        Some(PROFILE_MOVIE_TEMPLATE),
    )
    .await
    .expect("save a template naming the quality profile");
    let main = import_profile_movie(
        &ctx,
        &app,
        &user,
        &title,
        "dl-move-main",
        "Moved.Movie.2024.1080p.WEB-DL.H264-GRP",
        &ProfileSlot::main(),
    )
    .await;
    let main_path = PathBuf::from(main.dest_path.expect("main's destination"));
    let files = title_files(&ctx, &title).await;
    let file_id = file_at(&files, &main_path).id.clone();
    let profile_name = main_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap()
        .replace(".mkv", " - 4K.mkv");
    let profile_path = main_path.with_file_name(&profile_name);

    // Another file already holds the name the 4K profile renders.
    std::fs::write(&profile_path, b"an unrelated file").expect("occupy the profile's name");
    let kept = keep_file(&ctx, &title, &file_id).await;
    let error = app
        .move_media_file_to_quality_profile(&user, &file_id, added.clone())
        .await
        .expect_err("the profile's name is taken");
    let reason = error.validation_reason().expect("a coded refusal");
    assert!(
        [
            scryer_application::media_file_profile_move_refusal::MediaFileProfileMoveRefusal::DestinationOccupied.code(),
            scryer_application::media_file_profile_move_refusal::MediaFileProfileMoveRefusal::RenameRefused.code(),
            scryer_application::media_file_profile_move_refusal::MediaFileProfileMoveRefusal::RenameFailed.code(),
        ]
        .contains(&reason),
        "{error:?}"
    );
    assert_kept(&ctx, &app, &title, &file_id, &kept).await;
    assert_eq!(
        std::fs::read(&profile_path).expect("the other file is still there"),
        b"an unrelated file"
    );
    assert_nothing_recycled(&ctx, &app).await;

    std::fs::remove_file(&profile_path).expect("free the profile's name");
    let moved = app
        .move_media_file_to_quality_profile(&user, &file_id, added.clone())
        .await
        .expect("move the file to the 4K profile");
    assert_eq!(moved.previous_path, main_path.to_string_lossy());
    assert_eq!(moved.file.file_path, profile_path.to_string_lossy());
    assert_eq!(moved.file.profile_slot, added);
    assert!(profile_path.exists());
    assert!(!main_path.exists(), "the file moved to its new name");
    assert_nothing_recycled(&ctx, &app).await;
}

/// An episode file's links follow it to its new quality profile: primary
/// for an episode that profile has no file for, additional where it has
/// one, whose link keeps its primary role.
#[tokio::test]
async fn an_episode_file_moved_to_another_quality_profile_takes_each_episodes_role_alone() {
    let show = two_profile_show("title-profile-move-episode").await;
    let ctx = &show.ctx;
    disable_rename(ctx, MediaFacet::Series).await;
    let main_e01 = seed_profile_file(
        ctx,
        &show.title,
        &show_folder(&show).join("Main E01.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        Some(&show.episode_1),
    )
    .await;
    let added_e01 = seed_profile_file(
        ctx,
        &show.title,
        &show_folder(&show).join("Added E01.mkv"),
        720,
        scryer_application::MediaFileRole::Primary,
        &show.added,
        Some(&show.episode_1),
    )
    .await;
    let main_e02 = seed_profile_file(
        ctx,
        &show.title,
        &show_folder(&show).join("Main E02.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        Some(&show.episode_2),
    )
    .await;
    seed_profile_scope(
        ctx,
        &show.title,
        Some(&show.episode_2),
        None,
        AcquisitionScopeStatus::Wanted,
        &show.added,
    )
    .await;
    let kept_added = keep_file(ctx, &show.title, &added_e01).await;

    let onto_occupied = show
        .app
        .move_media_file_to_quality_profile(&show.user, &main_e01, show.added.clone())
        .await
        .expect("move main's episode 1 file");
    assert!(!onto_occupied.arrived_as_primary, "{onto_occupied:#?}");
    assert!(onto_occupied.left_primary, "{onto_occupied:#?}");
    let onto_free = show
        .app
        .move_media_file_to_quality_profile(&show.user, &main_e02, show.added.clone())
        .await
        .expect("move main's episode 2 file");
    assert!(onto_free.arrived_as_primary, "{onto_free:#?}");

    let files = title_files(ctx, &show.title).await;
    let e01 = file_by_id(&files, &main_e01);
    assert_eq!(e01.profile_slot, show.added);
    assert_eq!(e01.role, scryer_application::MediaFileRole::Additional);
    let e02 = file_by_id(&files, &main_e02);
    assert_eq!(e02.profile_slot, show.added);
    assert_eq!(e02.role, scryer_application::MediaFileRole::Primary);
    assert_kept(ctx, &show.app, &show.title, &added_e01, &kept_added).await;
    assert_eq!(
        scope_status(
            ctx,
            &show.title,
            AcquisitionScopeKey::Episode(&show.episode_2.id),
            &show.added
        )
        .await,
        AcquisitionScopeStatus::Completed
    );
    assert_nothing_recycled(ctx, &show.app).await;
}

/// Coverage store that records each prune call and passes it on to `inner`.
struct PruneCountingCoverage {
    inner: Arc<dyn scryer_application::ScopeIndexerCoverageRepository>,
    single_prunes: std::sync::Mutex<Vec<String>>,
    batch_prunes: std::sync::Mutex<Vec<Vec<String>>>,
}

#[async_trait::async_trait]
impl scryer_application::ScopeIndexerCoverageRepository for PruneCountingCoverage {
    async fn record_coverage(
        &self,
        scope_key: &str,
        facet: &str,
        indexer_id: &str,
        fingerprint: &str,
    ) -> scryer_application::AppResult<()> {
        self.inner
            .record_coverage(scope_key, facet, indexer_id, fingerprint)
            .await
    }

    async fn covered_indexers(
        &self,
        scope_key: &str,
        facet: &str,
        fingerprint: &str,
        stale_before: Option<chrono::DateTime<chrono::Utc>>,
    ) -> scryer_application::AppResult<Vec<String>> {
        self.inner
            .covered_indexers(scope_key, facet, fingerprint, stale_before)
            .await
    }

    async fn prune_scope(&self, scope_key: &str) -> scryer_application::AppResult<()> {
        self.single_prunes
            .lock()
            .unwrap()
            .push(scope_key.to_string());
        self.inner.prune_scope(scope_key).await
    }

    async fn prune_scopes(&self, scope_keys: &[String]) -> scryer_application::AppResult<()> {
        self.batch_prunes.lock().unwrap().push(scope_keys.to_vec());
        self.inner.prune_scopes(scope_keys).await
    }

    async fn prune_scope_indexer(
        &self,
        scope_key: &str,
        indexer_id: &str,
    ) -> scryer_application::AppResult<()> {
        self.inner.prune_scope_indexer(scope_key, indexer_id).await
    }

    async fn prune_indexer(&self, indexer_id: &str) -> scryer_application::AppResult<()> {
        self.inner.prune_indexer(indexer_id).await
    }

    async fn list_coverage_for_scope_keys(
        &self,
        scope_keys: &[String],
    ) -> scryer_application::AppResult<Vec<scryer_application::ScopeCoverageRow>> {
        self.inner.list_coverage_for_scope_keys(scope_keys).await
    }
}

/// A file covering two episodes forgets the search coverage of every scope
/// it leaves and arrives at in one write.
#[tokio::test]
async fn a_multi_episode_move_forgets_its_scopes_coverage_in_one_write() {
    let show = two_profile_show("title-profile-move-multi-episode").await;
    let ctx = &show.ctx;
    disable_rename(ctx, MediaFacet::Series).await;
    let coverage = Arc::new(PruneCountingCoverage {
        inner: Arc::new(
            scryer_infrastructure_acquisition::indexers::scope_indexer_coverage_store::ScopeIndexerCoverageStore::new(
                ctx.db.datastore(),
            ),
        ),
        single_prunes: std::sync::Mutex::new(Vec::new()),
        batch_prunes: std::sync::Mutex::new(Vec::new()),
    });
    let app = show.app.with_test_overrides({
        let coverage = coverage.clone();
        |builder| builder.with_scope_indexer_coverage_store(coverage)
    });
    let both = seed_profile_file(
        ctx,
        &show.title,
        &show_folder(&show).join("Main E01-E02.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        Some(&show.episode_1),
    )
    .await;
    ctx.media_files
        .link_file_to_episode(&both, &show.episode_2.id)
        .await
        .expect("link the file to episode 2");
    ctx.media_files
        .set_primary_media_file_for_episodes(
            &show.title.id,
            std::slice::from_ref(&show.episode_2.id),
            &both,
        )
        .await
        .expect("make the file episode 2's primary");

    let moved = app
        .move_media_file_to_quality_profile(&show.user, &both, show.added.clone())
        .await
        .expect("move the two-episode file");
    assert!(moved.arrived_as_primary, "{moved:#?}");

    assert!(
        coverage.single_prunes.lock().unwrap().is_empty(),
        "no per-scope prune"
    );
    let batches = coverage.batch_prunes.lock().unwrap().clone();
    assert_eq!(batches.len(), 1, "{batches:#?}");
    assert_eq!(
        batches[0].len(),
        4,
        "both episodes under the profile left and the one arrived at: {batches:#?}"
    );
}

/// A move to the profile the file is already kept for, or to one the title
/// does not have, is refused with its code and changes nothing.
#[tokio::test]
async fn a_move_to_the_same_or_a_missing_quality_profile_is_refused() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let dest_root = tempfile::tempdir().expect("dest tempdir");
    let title = add_movie_title(
        &ctx,
        "title-profile-move-refused",
        "Refused Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let (app, _added) = app_with_added_profile(&ctx, &movie_library_id()).await;
    let file_id = seed_profile_file(
        &ctx,
        &title,
        &dest_root
            .path()
            .join("Refused Movie (2024)")
            .join("Main Copy.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        None,
    )
    .await;
    let kept = keep_file(&ctx, &title, &file_id).await;

    for (profile_slot, reason) in [
        (
            ProfileSlot::main(),
            scryer_application::media_file_profile_move_refusal::MediaFileProfileMoveRefusal::SameProfile.code(),
        ),
        (
            ProfileSlot::new_added(),
            scryer_application::media_file_profile_move_refusal::MediaFileProfileMoveRefusal::ProfileNotOnTitle.code(),
        ),
    ] {
        let error = app
            .move_media_file_to_quality_profile(&user, &file_id, profile_slot)
            .await
            .expect_err("the move is refused");
        assert_eq!(error.validation_reason(), Some(reason), "{error:?}");
    }
    assert_kept(&ctx, &app, &title, &file_id, &kept).await;
}

/// Whether `profile_slot` derives the show's first episode as missing.
async fn episode_missing(show: &TwoProfileShow, profile_slot: &ProfileSlot) -> bool {
    show.ctx
        .media_files
        .list_missing_scope_candidates_for_slot(Some(&show.title.id), true, false, profile_slot)
        .await
        .expect("missing scopes")
        .episodes
        .iter()
        .any(|candidate| candidate.episode_id == show.episode_1.id)
}

/// Moving main's primary episode file away leaves main missing that episode,
/// and completes the destination's row for it without recording an import
/// there: its in-flight grab stays and no landed bar is written.
#[tokio::test]
async fn a_moved_primary_leaves_its_profile_missing_and_completes_the_destination_unlanded() {
    let show = two_profile_show("title-profile-move-missing").await;
    let ctx = &show.ctx;
    disable_rename(ctx, MediaFacet::Series).await;
    let main_e01 = seed_profile_file(
        ctx,
        &show.title,
        &show_folder(&show).join("Main E01.mkv"),
        1080,
        scryer_application::MediaFileRole::Primary,
        &ProfileSlot::main(),
        Some(&show.episode_1),
    )
    .await;
    seed_profile_scope(
        ctx,
        &show.title,
        Some(&show.episode_1),
        None,
        AcquisitionScopeStatus::Completed,
        &ProfileSlot::main(),
    )
    .await;
    let grab =
        serde_json::json!({"title": "Two.Key.Show.S01E01.2160p.WEB-DL", "score": 120}).to_string();
    let added_row = seed_profile_scope(
        ctx,
        &show.title,
        Some(&show.episode_1),
        None,
        AcquisitionScopeStatus::Wanted,
        &show.added,
    )
    .await;
    ctx.library_state
        .update_acquisition_scope_status(
            &added_row.id,
            AcquisitionScopeStatus::Grabbed.as_str(),
            None,
            Some(&grab),
        )
        .await
        .expect("record the added profile's grab");
    assert!(!episode_missing(&show, &ProfileSlot::main()).await);
    assert!(episode_missing(&show, &show.added).await);

    let moved = show
        .app
        .move_media_file_to_quality_profile(&show.user, &main_e01, show.added.clone())
        .await
        .expect("move main's primary episode file");
    assert!(moved.left_primary && moved.arrived_as_primary, "{moved:#?}");

    assert!(
        episode_missing(&show, &ProfileSlot::main()).await,
        "main has no file for the episode now"
    );
    assert!(!episode_missing(&show, &show.added).await);
    let row = ctx
        .library_state
        .get_acquisition_scope_state_for_scope_in_slot(
            &show.title.id,
            AcquisitionScopeKey::Episode(&show.episode_1.id),
            &show.added,
        )
        .await
        .expect("read the added profile's row")
        .expect("the added profile's row exists");
    assert_eq!(row.status, AcquisitionScopeStatus::Completed);
    assert_eq!(row.grabbed_release.as_deref(), Some(grab.as_str()));
    assert!(row.landed_bar.is_none(), "{row:#?}");
    assert_nothing_recycled(ctx, &show.app).await;
}
