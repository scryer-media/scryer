#![recursion_limit = "256"]
// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

mod common;

use std::assert_matches;
use std::collections::HashMap;
use std::path::Path;

use chrono::Utc;
use common::TestContext;
use scryer_application::recycle_bin::{
    RecycleBinConfig, RecycleManifest, RecycledMediaRowSnapshot, recycle_file,
};
use scryer_application::{
    AppError, InsertMediaFileInput, JobKey, JobRunStatus, LibraryRepository, LibraryRootDraft,
    MediaFileRepository, MediaFileRole, RECYCLE_BIN_ENABLED_KEY, RECYCLE_BIN_PATH_KEY,
    RECYCLE_BIN_RETENTION_DAYS_KEY, SETTINGS_SCOPE_MEDIA, SETTINGS_SOURCE_TYPED_GRAPHQL,
    ShowRepository, TitleRepository, UpdateRecycleBinSettings,
};
use scryer_domain::{
    AppPermission, AppPermissionMask, Collection, CollectionType, DomainEventFilter,
    DomainEventPayload, DomainEventType, Id, Library, LibraryGrant, LibraryPermission,
    LibraryPermissionMask, MediaFacet, Title, User, UserAuthorization,
};
use scryer_infrastructure_sql::types::SettingDefinitionSeed;
use serde_json::{Value, json};
use tokio::time::{Duration, timeout};

async fn gql(ctx: &TestContext, query: &str, variables: Value) -> Value {
    let client = ctx.http_client();
    let resp = client
        .post(ctx.graphql_url())
        .json(&json!({ "query": query, "variables": variables }))
        .send()
        .await
        .expect("request should succeed");
    assert_eq!(resp.status(), 200);
    resp.json().await.expect("should be valid JSON")
}

fn assert_no_errors(body: &Value) {
    assert!(
        body.get("errors").is_none(),
        "unexpected GraphQL errors: {body}"
    );
}

fn actor(
    username: &str,
    app_permissions: impl IntoIterator<Item = AppPermission>,
    library_permissions: impl IntoIterator<Item = (String, LibraryPermissionMask)>,
) -> User {
    let mut user = User::new_admin(username);
    user.authorization = UserAuthorization {
        app: AppPermissionMask::from_permissions(app_permissions),
        libraries: library_permissions.into_iter().collect::<HashMap<_, _>>(),
        actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
        loaded: true,
        ..Default::default()
    };
    user
}

fn config_actor() -> User {
    actor(
        "config",
        [AppPermission::ManageSystemSettings],
        std::iter::empty(),
    )
}

fn catalog_actor() -> User {
    actor(
        "catalog",
        [AppPermission::ManageCatalogSettings],
        std::iter::empty(),
    )
}

fn manage_titles_actor(username: &str, library_ids: &[String]) -> User {
    actor(
        username,
        std::iter::empty(),
        library_ids.iter().map(|library_id| {
            (
                library_id.clone(),
                LibraryPermissionMask::from_permissions([LibraryPermission::ManageTitles]),
            )
        }),
    )
}

async fn persisted_manage_titles_actor(
    ctx: &TestContext,
    username: &str,
    library_ids: &[String],
) -> User {
    let admin = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default admin");
    let created = ctx
        .app
        .create_user(
            &admin,
            username.to_string(),
            "password123".to_string(),
            AppPermissionMask::NONE,
            library_ids
                .iter()
                .map(|library_id| LibraryGrant {
                    user_id: String::new(),
                    library_id: library_id.clone(),
                    permissions: LibraryPermissionMask::from_permissions([
                        LibraryPermission::ManageTitles,
                    ]),
                })
                .collect(),
        )
        .await
        .expect("create persisted title manager");
    let mut actor = manage_titles_actor(username, library_ids);
    actor.id = created.id;
    actor
}

fn no_permission_actor() -> User {
    actor("none", std::iter::empty(), std::iter::empty())
}

async fn seed_recycle_bin_setting_definition(ctx: &TestContext) {
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![
            SettingDefinitionSeed {
                category: "media".into(),
                scope: SETTINGS_SCOPE_MEDIA.into(),
                key_name: RECYCLE_BIN_ENABLED_KEY.into(),
                data_type: "boolean".into(),
                default_value_json: "true".into(),
                is_sensitive: false,
                validation_json: None,
            },
            SettingDefinitionSeed {
                category: "media".into(),
                scope: SETTINGS_SCOPE_MEDIA.into(),
                key_name: RECYCLE_BIN_PATH_KEY.into(),
                data_type: "string".into(),
                default_value_json: "\"\"".into(),
                is_sensitive: false,
                validation_json: None,
            },
            SettingDefinitionSeed {
                category: "media".into(),
                scope: SETTINGS_SCOPE_MEDIA.into(),
                key_name: RECYCLE_BIN_RETENTION_DAYS_KEY.into(),
                data_type: "number".into(),
                default_value_json: "7".into(),
                is_sensitive: false,
                validation_json: None,
            },
        ])
        .await
        .expect("seed recycle bin setting definition");
}

fn disabled_settings() -> UpdateRecycleBinSettings {
    UpdateRecycleBinSettings {
        enabled: Some(false),
        ..Default::default()
    }
}

async fn set_custom_recycle_bin_path(ctx: &TestContext, path: &Path) {
    ctx.settings_store
        .upsert_setting_value(
            SETTINGS_SCOPE_MEDIA,
            RECYCLE_BIN_PATH_KEY,
            None,
            json!(path.to_string_lossy().to_string()).to_string(),
            SETTINGS_SOURCE_TYPED_GRAPHQL,
            None,
        )
        .await
        .expect("set custom recycle bin path");
}

async fn seed_library(ctx: &TestContext, name: &str, root: &Path) -> Library {
    seed_library_with_facet(ctx, name, root, MediaFacet::Movie).await
}

async fn seed_library_with_facet(
    ctx: &TestContext,
    name: &str,
    root: &Path,
    facet: MediaFacet,
) -> Library {
    ctx.app
        .create_library(
            &catalog_actor(),
            facet,
            name.to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: root.to_string_lossy().to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create library")
}

/// A library written straight to the store, skipping the checks
/// `create_library` makes. Stands in for a root that conflicts with the custom
/// recycle bin and was configured before those checks refused it.
async fn seed_library_in_store(ctx: &TestContext, name: &str, root: &Path) -> Library {
    let now = Utc::now();
    LibraryRepository::create(
        &ctx.libraries,
        Library {
            id: Id::new().0,
            facet: MediaFacet::Movie,
            name: name.to_string(),
            slug: name.to_lowercase().replace(' ', "-"),
            is_default: false,
            roots: Vec::new(),
            created_at: now,
            updated_at: now,
        },
        vec![LibraryRootDraft {
            id: None,
            path: root.to_string_lossy().to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("store library")
}

async fn seed_title(ctx: &TestContext, id: &str, library: &Library) {
    seed_title_with_folder_path(ctx, id, library, None).await;
}

async fn seed_title_with_folder_path(
    ctx: &TestContext,
    id: &str,
    library: &Library,
    folder_path: Option<String>,
) {
    seed_title_with_facet(ctx, id, library, folder_path, MediaFacet::Movie).await;
}

async fn seed_title_with_facet(
    ctx: &TestContext,
    id: &str,
    library: &Library,
    folder_path: Option<String>,
    facet: MediaFacet,
) {
    let title = Title {
        options: Default::default(),
        anime_facts: Default::default(),
        id: id.to_string(),
        name: format!("{} Title", library.name),
        facet,
        library_id: library.id.clone(),
        monitored: true,
        tags: vec![],
        canonical_tags: vec![],
        external_ids: vec![],
        created_by: None,
        created_at: Utc::now(),
        year: Some(2024),
        overview: None,
        poster_url: None,
        poster_source_url: None,
        background_url: None,
        background_source_url: None,
        sort_title: None,
        catalog_sort_key: String::new(),
        slug: None,
        imdb_id: None,
        runtime_minutes: None,
        popularity: None,
        content_status: None,
        language: None,
        first_aired: None,
        network: None,
        studio: None,
        country: None,
        aliases: vec![],
        tagged_aliases: vec![],
        metadata_language: None,
        metadata_fetched_at: None,
        min_availability: None,
        digital_release_date: None,
        movie_release_dates: None,
        // Root ids are allocated, not derived from a path, so take the library's own.
        root_folder_id: library
            .roots
            .first()
            .map(|root| root.id.clone())
            .unwrap_or_else(|| format!("missing-root-for-{}", library.id)),
        folder_path,
    };
    TitleRepository::create(&ctx.titles, title)
        .await
        .expect("seed title");
}

async fn seed_recycled_file(root: &Path, title_id: &str, name: &str) -> String {
    seed_recycled_file_in_bin(root, &root.join(".scryer-recycle"), title_id, name).await
}

async fn seed_recycled_file_in_bin(
    root: &Path,
    recycle_base_path: &Path,
    title_id: &str,
    name: &str,
) -> String {
    let source_path = root.join(format!("{name}.mkv"));
    std::fs::write(&source_path, format!("{name} content")).expect("write source file");
    let config = RecycleBinConfig {
        enabled: true,
        base_path: recycle_base_path.to_path_buf(),
        retention_days: 7,
        cleanup_enabled: true,
        validation_error: None,
        source_roots: vec![root.to_path_buf()],
    };
    let result = recycle_file(
        &config,
        &source_path,
        RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: Utc::now().to_rfc3339(),
            original_path: source_path.to_string_lossy().to_string(),
            original_file_id: None,
            size_bytes: 128,
            title_id: Some(title_id.to_string()),
            media_root: None,
            reason: "file_deleted".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: None,
            media_row: None,
            link_target: None,
            swap: None,
        },
        scryer_domain::VerificationDepth::Quick,
    )
    .await
    .expect("recycle file")
    .expect("file recycled");

    result
        .recycled_path
        .parent()
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy().to_string())
        .expect("entry id")
}

#[tokio::test]
async fn recycled_item_history_correlates_upgrade_chain_and_enforces_library_access() {
    use scryer_domain::{
        DomainEventActorKind, DomainEventStream, DomainExternalIds, ImportCompletedEventData,
        MediaFileDeletedEventData, MediaFileDeletedReason, MediaFileUpgradedEventData,
        NewDomainEvent, ReleaseGrabbedEventData, TitleContextSnapshot,
    };
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().unwrap();
    let library =
        seed_library_with_facet(&ctx, "History library", root.path(), MediaFacet::Anime).await;
    let title_id = "recycle-history-title";
    seed_title_with_facet(&ctx, title_id, &library, None, MediaFacet::Anime).await;
    let entry_id = seed_recycled_file(root.path(), title_id, "original").await;
    let manifest_path = root
        .path()
        .join(".scryer-recycle")
        .join(&entry_id)
        .join("manifest.json");
    let mut manifest: RecycleManifest =
        serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    manifest.original_file_id = Some("old-file".into());
    manifest.replacement_file_id = Some("new-file".into());
    manifest.reason = "upgrade_replaced".into();
    std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let snapshot = TitleContextSnapshot {
        title_name: "History title".into(),
        facet: MediaFacet::Anime,
        external_ids: DomainExternalIds::default(),
        poster_url: None,
        year: None,
    };
    let grabbed = |download: &str| {
        DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
            title: snapshot.clone(),
            source_title: Some("Identical release label".into()),
            source_hint: None,
            source_provider: Some("Fixture indexer".into()),
            download_id: Some(download.into()),
            episode_ids: Vec::new(),
            release_facts: Some(scryer_domain::GrabbedReleaseFacts {
                scoring: Some(scryer_domain::GrabScoringSnapshot {
                    candidate_score: 20,
                    previous_score: Some(10),
                    delta: Some(10),
                    decision_code: "upgrade".into(),
                    decided_by: None,
                    entries: Vec::new(),
                    comparisons: vec![scryer_domain::GrabScoreComparison {
                        file_id: "old-file".into(),
                        episode_ids: Vec::new(),
                        previous_score: 10,
                        delta: 10,
                    }],
                }),
                ..Default::default()
            }),
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
    };
    let imported = |import: &str, download: &str| {
        DomainEventPayload::ImportCompleted(ImportCompletedEventData {
            title: snapshot.clone(),
            media_updates: Vec::new(),
            imported_count: 1,
            import_id: Some(import.into()),
            source_system: Some("fixture-client".into()),
            source_ref: Some(download.into()),
            source_title: Some("Identical release label".into()),
            source_path: None,
            dest_path: Some(manifest.original_path.clone()),
            quality: Some("1080p".into()),
            episode_ids: Vec::new(),
            size_bytes: Some(128),
            upgrade: true,
            file_placements: Vec::new(),
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
    };
    let upgraded = |old: &str, new: &str, import: &str| {
        DomainEventPayload::MediaFileUpgraded(MediaFileUpgradedEventData {
            title: snapshot.clone(),
            media_updates: Vec::new(),
            episode_ids: vec![
                if new == "new-file" {
                    "episode-1"
                } else {
                    "unrelated-episode"
                }
                .into(),
            ],
            previous_file_id: Some(old.into()),
            current_file_id: Some(new.into()),
            old_score: Some(10),
            new_score: Some(20),
            size_bytes: Some(128),
            import_id: Some(import.into()),
            source_ref: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
    };
    let events = [
        ("related-grab", grabbed("download-1")),
        ("unrelated-grab", grabbed("different-download")),
        (
            "unrelated-import",
            imported("different-import", "different-download"),
        ),
        ("related-import", imported("import-1", "download-1")),
        (
            "wrong-replacement",
            upgraded("old-file", "different-file", "different-import"),
        ),
        (
            "related-upgrade",
            upgraded("old-file", "new-file", "import-1"),
        ),
        (
            "related-recycle",
            DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
                title: snapshot.clone(),
                media_updates: Vec::new(),
                file_id: Some("old-file".into()),
                reason: MediaFileDeletedReason::UpgradeCleanup,
                episode_ids: vec!["episode-1".into()],
                profile_slot: scryer_domain::ProfileSlot::main(),
            }),
        ),
    ];
    for (index, (id, payload)) in events.into_iter().enumerate() {
        ctx.app
            .append_domain_event(NewDomainEvent {
                event_id: id.into(),
                occurred_at: chrono::DateTime::from_timestamp(1_700_000_000 + index as i64, 0)
                    .unwrap(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "Fixture system".into(),
                title_id: Some(title_id.into()),
                facet: Some(MediaFacet::Anime),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: DomainEventStream::Title {
                    title_id: title_id.into(),
                },
                payload,
            })
            .await
            .unwrap();
    }
    let query = "query($id: ID!) { recycledItemHistory(id: $id) { items { id eventType sourceTitle } truncated } }";
    let body = gql(&ctx, query, json!({"id": entry_id})).await;
    assert_no_errors(&body);
    let summary = &body["data"]["recycledItemHistory"];
    assert_eq!(
        summary["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|event| event["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "related-grab",
            "related-import",
            "related-upgrade",
            "related-recycle"
        ]
    );
    assert_eq!(summary["truncated"], false);

    let movie_root = tempfile::tempdir().unwrap();
    let movie_library = seed_library(&ctx, "Movie library", movie_root.path()).await;
    seed_title(&ctx, "navigation-movie", &movie_library).await;
    let movie_entry = seed_recycled_file(movie_root.path(), "navigation-movie", "movie").await;
    let navigation_query = "{ recycledItems { items { id titleFacet episodeId } } }";
    let body = gql(&ctx, navigation_query, json!({})).await;
    assert_no_errors(&body);
    let items = body["data"]["recycledItems"]["items"].as_array().unwrap();
    let episode = items.iter().find(|item| item["id"] == entry_id).unwrap();
    assert_eq!(episode["titleFacet"], "anime");
    assert_eq!(episode["episodeId"], "episode-1");
    let movie = items.iter().find(|item| item["id"] == movie_entry).unwrap();
    assert_eq!(movie["titleFacet"], "movie");
    assert!(movie["episodeId"].is_null());

    assert!(
        ctx.app
            .recycled_item_history(&no_permission_actor(), &entry_id)
            .await
            .is_err()
    );
    let other_root = tempfile::tempdir().unwrap();
    let other_library = seed_library(&ctx, "Other history library", other_root.path()).await;
    let other_manager = manage_titles_actor("other-manager", &[other_library.id]);
    assert!(
        ctx.app
            .recycled_item_history(&other_manager, &entry_id)
            .await
            .is_err()
    );
    let manager = manage_titles_actor("history-manager", &[library.id]);
    assert_eq!(
        ctx.app
            .recycled_item_history(&manager, &entry_id)
            .await
            .unwrap()
            .records
            .len(),
        4
    );

    // A file covering several episodes must not pick an arbitrary destination.
    ctx.app
        .append_domain_event(NewDomainEvent {
            event_id: "multi-episode-recycle".into(),
            occurred_at: Utc::now(),
            actor_kind: DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "Fixture system".into(),
            title_id: Some(title_id.into()),
            facet: Some(MediaFacet::Anime),
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: DomainEventStream::Title {
                title_id: title_id.into(),
            },
            payload: DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
                title: snapshot,
                media_updates: Vec::new(),
                file_id: Some("old-file".into()),
                reason: MediaFileDeletedReason::UpgradeCleanup,
                episode_ids: vec!["episode-1".into(), "episode-2".into()],
                profile_slot: scryer_domain::ProfileSlot::main(),
            }),
        })
        .await
        .unwrap();
    let body = gql(&ctx, navigation_query, json!({})).await;
    assert_no_errors(&body);
    let items = body["data"]["recycledItems"]["items"].as_array().unwrap();
    assert!(items.iter().find(|item| item["id"] == entry_id).unwrap()["episodeId"].is_null());

    // Identical labels and paths must not substitute for missing file identities.
    manifest.original_file_id = None;
    manifest.replacement_file_id = None;
    std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert!(
        ctx.app
            .recycled_item_history(&manager, &entry_id)
            .await
            .unwrap()
            .records
            .is_empty()
    );
    // A bin mounted from another catalog cannot borrow history from a local title.
    manifest.title_id = Some("absent-title".into());
    std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let body = gql(&ctx, query, json!({"id": entry_id})).await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["recycledItemHistory"]["items"], json!([]));
    let body = gql(&ctx, navigation_query, json!({})).await;
    assert_no_errors(&body);
    let items = body["data"]["recycledItems"]["items"].as_array().unwrap();
    let missing = items.iter().find(|item| item["id"] == entry_id).unwrap();
    assert!(missing["titleFacet"].is_null());
    assert!(missing["episodeId"].is_null());
    assert!(manifest_path.exists());
}

#[tokio::test]
async fn recycled_items_deletion_horizon_filters_before_counting_and_pagination() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Upcoming deletions", root.path()).await;
    seed_title(&ctx, "upcoming-title", &library).await;
    let now = Utc::now();
    let mut ids = Vec::new();
    for (name, hours) in [
        ("overdue", -2),
        ("soon", 24),
        ("later", 48),
        ("outside", 96),
    ] {
        let id = seed_recycled_file(root.path(), "upcoming-title", name).await;
        let path = root
            .path()
            .join(".scryer-recycle")
            .join(&id)
            .join("manifest.json");
        let mut manifest: RecycleManifest =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        manifest.recycled_at =
            (now + chrono::Duration::hours(hours) - chrono::Duration::days(7)).to_rfc3339();
        std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        ids.push(id);
    }

    let body = gql(
        &ctx,
        r#"{
        recycledItems(limit: 1, offset: 1, deletionWithinHours: 72) {
            totalCount items { id }
        }
    }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["recycledItems"]["totalCount"], 3);
    assert_eq!(
        body["data"]["recycledItems"]["items"],
        json!([{ "id": ids[1] }])
    );
    let body = gql(&ctx, "{ recycledItems { totalCount } }", json!({})).await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["recycledItems"]["totalCount"], 4);

    assert!(
        ctx.app
            .list_recycled_items_deleting_within(&no_permission_actor(), None, 72)
            .await
            .is_err()
    );
    let other_root = tempfile::tempdir().unwrap();
    let other_library = seed_library(&ctx, "Other library", other_root.path()).await;
    let other_manager = manage_titles_actor("other-manager", &[other_library.id]);
    assert!(
        ctx.app
            .list_recycled_items_deleting_within(&other_manager, None, 72)
            .await
            .unwrap()
            .is_empty()
    );

    ctx.app
        .update_recycle_bin_settings(&config_actor(), disabled_settings())
        .await
        .unwrap();
    let body = gql(
        &ctx,
        "{ recycledItems(deletionWithinHours: 72) { totalCount } }",
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["recycledItems"]["totalCount"], 0);
    for id in ids {
        assert!(
            root.path()
                .join(".scryer-recycle")
                .join(id)
                .join("manifest.json")
                .exists()
        );
    }
}

#[tokio::test]
async fn recycle_bin_settings_permissions_are_split_between_read_and_update() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Movies A", root.path()).await;
    let manage_actor = manage_titles_actor("manager", std::slice::from_ref(&library.id));
    let config_actor = config_actor();

    assert!(
        ctx.app
            .get_recycle_bin_settings(&manage_actor)
            .await
            .expect("manage-title users can read")
            .enabled
    );
    assert!(
        ctx.app
            .get_recycle_bin_settings(&config_actor)
            .await
            .expect("config users can read")
            .enabled
    );
    assert!(
        ctx.app
            .get_recycle_bin_settings(&no_permission_actor())
            .await
            .is_err(),
        "users without config or manage-title access cannot read"
    );
    assert!(
        ctx.app
            .update_recycle_bin_settings(&manage_actor, disabled_settings(),)
            .await
            .is_err(),
        "manage-title users cannot update the setting"
    );

    let updated = ctx
        .app
        .update_recycle_bin_settings(&config_actor, disabled_settings())
        .await
        .expect("config user updates setting");
    assert!(!updated.enabled);
}

fn default_bin_for(library: &Library) -> String {
    Path::new(&library.roots[0].path)
        .join(".scryer-recycle")
        .to_string_lossy()
        .into_owned()
}

fn bin_settings(path: Option<&str>, retention_days: i64) -> UpdateRecycleBinSettings {
    UpdateRecycleBinSettings {
        enabled: None,
        path: path.map(|path| Some(path.to_string())),
        retention_days: Some(retention_days),
        free_space: None,
    }
}

#[tokio::test]
async fn recycle_bin_settings_round_trip_custom_path_and_retention() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let bin = tempfile::tempdir().expect("custom bin");
    let bin_path = bin.path().to_string_lossy().into_owned();
    let library = seed_library(&ctx, "Movies A", root.path()).await;
    let config_actor = config_actor();

    let defaults = ctx
        .app
        .get_recycle_bin_settings(&config_actor)
        .await
        .expect("read defaults");
    assert_eq!(defaults.path, None);
    assert_eq!(defaults.retention_days, 7);
    // The test context seeds libraries of its own; only this library's bin is asserted.
    assert!(
        defaults
            .effective_paths
            .contains(&default_bin_for(&library))
    );
    assert_eq!(defaults.validation_error, None);

    let updated = ctx
        .app
        .update_recycle_bin_settings(
            &config_actor,
            bin_settings(Some(&format!("  {bin_path}  ")), 14),
        )
        .await
        .expect("save custom path");
    assert_eq!(updated.path.as_deref(), Some(bin_path.as_str()));
    assert_eq!(updated.retention_days, 14);
    assert_eq!(updated.effective_paths, vec![bin_path.clone()]);
    assert_eq!(updated.validation_error, None);
    assert_eq!(
        ctx.app
            .get_recycle_bin_settings(&config_actor)
            .await
            .expect("read back"),
        updated
    );

    // The bin itself resolves to the saved values.
    let configs = ctx
        .app
        .recycle_bin_configs_for_media_roots(vec![library.roots[0].path.clone()])
        .await;
    assert_eq!(configs.len(), 1);
    assert_eq!(configs[0].1.base_path, bin.path());
    assert_eq!(configs[0].1.retention_days, 14);
    assert!(configs[0].1.cleanup_enabled);

    let cleared = ctx
        .app
        .update_recycle_bin_settings(&config_actor, bin_settings(Some("   "), 14))
        .await
        .expect("blank path clears the custom bin");
    assert_eq!(cleared.path, None);
    assert!(cleared.effective_paths.contains(&default_bin_for(&library)));
    assert!(!cleared.effective_paths.contains(&bin_path));
    let configs = ctx
        .app
        .recycle_bin_configs_for_media_roots(vec![library.roots[0].path.clone()])
        .await;
    assert_eq!(
        configs[0].1.base_path.to_string_lossy(),
        default_bin_for(&library)
    );
}

#[tokio::test]
async fn recycle_bin_settings_partial_updates_keep_omitted_values() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let bin = tempfile::tempdir().expect("custom bin");
    let bin_path = bin.path().to_string_lossy().into_owned();
    let library = seed_library(&ctx, "Movies A", root.path()).await;
    let manager = manage_titles_actor("manager", std::slice::from_ref(&library.id));
    let config_actor = config_actor();

    ctx.app
        .update_recycle_bin_settings(&config_actor, bin_settings(Some(&bin_path), 30))
        .await
        .expect("save custom bin");

    let toggled = ctx
        .app
        .update_recycle_bin_settings(&config_actor, disabled_settings())
        .await
        .expect("toggle alone");
    assert!(!toggled.enabled);
    assert_eq!(toggled.path.as_deref(), Some(bin_path.as_str()));
    assert_eq!(toggled.retention_days, 30);

    let retention_only = ctx
        .app
        .update_recycle_bin_settings(
            &config_actor,
            UpdateRecycleBinSettings {
                retention_days: Some(20),
                ..Default::default()
            },
        )
        .await
        .expect("retention alone");
    assert!(!retention_only.enabled);
    assert_eq!(retention_only.path.as_deref(), Some(bin_path.as_str()));
    assert_eq!(retention_only.retention_days, 20);

    // A root added later inside the stored bin invalidates it, but an update
    // that does not touch the path still succeeds.
    let nested_root = bin.path().join("nested-library");
    std::fs::create_dir(&nested_root).expect("nested root");
    seed_library_in_store(&ctx, "Movies Nested", &nested_root).await;
    let admin_view = ctx
        .app
        .get_recycle_bin_settings(&config_actor)
        .await
        .expect("admin read");
    let admin_error = admin_view
        .validation_error
        .expect("stored bin now conflicts");
    assert!(admin_error.contains("nested-library"), "{admin_error}");

    let reenabled = ctx
        .app
        .update_recycle_bin_settings(
            &config_actor,
            UpdateRecycleBinSettings {
                enabled: Some(true),
                ..Default::default()
            },
        )
        .await
        .expect("toggle is not blocked by the stored path");
    assert!(reenabled.enabled);
    assert_eq!(reenabled.path.as_deref(), Some(bin_path.as_str()));

    let manager_view = ctx
        .app
        .get_recycle_bin_settings(&manager)
        .await
        .expect("manager read");
    assert_eq!(
        manager_view.validation_error.as_deref(),
        Some("recycle bin path conflicts with a library root")
    );
}

#[tokio::test]
async fn recycle_bin_settings_reject_invalid_path_and_retention_without_writing() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Movies A", root.path()).await;
    let root_path = library.roots[0].path.clone();
    let config_actor = config_actor();
    let before = ctx
        .app
        .get_recycle_bin_settings(&config_actor)
        .await
        .expect("read defaults");

    let inside_root = Path::new(&root_path)
        .join("bin")
        .to_string_lossy()
        .into_owned();
    let containing_root = Path::new(&root_path)
        .parent()
        .expect("root has a parent")
        .to_string_lossy()
        .into_owned();
    let inside_root_via_parent = Path::new(&root_path)
        .join("sub")
        .join("..")
        .join("bin")
        .to_string_lossy()
        .into_owned();
    let root_with_trailing_separator = format!("{root_path}{}", std::path::MAIN_SEPARATOR);
    for (path, expected) in [
        ("relative/bin".to_string(), "must be absolute"),
        (inside_root, root_path.as_str()),
        (inside_root_via_parent, root_path.as_str()),
        (root_with_trailing_separator, root_path.as_str()),
        (root_path.clone(), root_path.as_str()),
        (containing_root, root_path.as_str()),
    ] {
        match ctx
            .app
            .update_recycle_bin_settings(&config_actor, bin_settings(Some(&path), 7))
            .await
        {
            Err(AppError::ValidationRefused {
                reason, message, ..
            }) => {
                assert_eq!(
                    reason,
                    scryer_application::SettingsReason::RecycleBinPathUnsafe.code()
                );
                assert!(
                    message.contains(expected),
                    "error for {path} should mention {expected}: {message}"
                );
            }
            other => panic!("path {path} should be rejected, got {other:?}"),
        }
    }

    for retention_days in [-1, 0, 3651] {
        let error = ctx
            .app
            .update_recycle_bin_settings(&config_actor, bin_settings(None, retention_days))
            .await
            .expect_err("invalid retention should be rejected");
        assert_eq!(
            error
                .validation_reason()
                .and_then(scryer_application::SettingsReason::parse),
            Some(scryer_application::SettingsReason::RecycleBinRetentionOutOfRange),
            "retention {retention_days} should be rejected"
        );
    }

    assert_eq!(
        ctx.app
            .get_recycle_bin_settings(&config_actor)
            .await
            .expect("read after rejections"),
        before,
        "rejected updates must not write anything"
    );
}

#[tokio::test]
async fn recycle_bin_location_change_moves_existing_entries() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let old_bin = tempfile::tempdir().expect("previous bin");
    let new_parent = tempfile::tempdir().expect("new bin parent");
    let new_bin = new_parent.path().join("bin");
    let library = seed_library(&ctx, "Movies A", root.path()).await;
    let config_actor = config_actor();
    ctx.app
        .update_recycle_bin_settings(
            &config_actor,
            bin_settings(Some(&old_bin.path().to_string_lossy()), 7),
        )
        .await
        .expect("save previous bin");
    let entry_id =
        seed_recycled_file_in_bin(root.path(), old_bin.path(), "title-moves", "Invented Film")
            .await;
    let recycled_at = scryer_application::recycle_bin::find_entry(
        &ctx.app
            .recycle_bin_config_for_media_root(Some(&library.roots[0].path))
            .await,
        &entry_id,
    )
    .await
    .expect("find entry")
    .expect("entry is listed in the previous bin")
    .1
    .recycled_at;
    std::fs::write(old_bin.path().join("operator-notes.txt"), b"keep")
        .expect("write unrelated file");

    let saved = ctx
        .app
        .update_recycle_bin_settings(
            &config_actor,
            UpdateRecycleBinSettings {
                path: Some(Some(new_bin.to_string_lossy().into_owned())),
                ..Default::default()
            },
        )
        .await
        .expect("save new bin");

    let relocation = saved.relocation.expect("the move is reported");
    assert_eq!(relocation.moved_count, 1);
    assert!(relocation.failures.is_empty(), "{:?}", relocation.failures);
    assert!(!old_bin.path().join(&entry_id).exists());
    assert_eq!(
        std::fs::read(old_bin.path().join("operator-notes.txt")).expect("unrelated file"),
        b"keep"
    );
    let (_, manifest) = scryer_application::recycle_bin::find_entry(
        &ctx.app
            .recycle_bin_config_for_media_root(Some(&library.roots[0].path))
            .await,
        &entry_id,
    )
    .await
    .expect("find moved entry")
    .expect("entry is listed in the new bin");
    assert_eq!(manifest.recycled_at, recycled_at);
}

#[tokio::test]
async fn recycle_bin_saves_that_keep_the_location_move_nothing() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let bin = tempfile::tempdir().expect("bin");
    let bin_path = bin.path().to_string_lossy().into_owned();
    seed_library(&ctx, "Movies A", root.path()).await;
    let config_actor = config_actor();
    ctx.app
        .update_recycle_bin_settings(&config_actor, bin_settings(Some(&bin_path), 7))
        .await
        .expect("save bin");
    let entry_id =
        seed_recycled_file_in_bin(root.path(), bin.path(), "title-stays", "Invented Film").await;

    for update in [
        UpdateRecycleBinSettings {
            retention_days: Some(30),
            ..Default::default()
        },
        disabled_settings(),
        UpdateRecycleBinSettings {
            enabled: Some(true),
            ..Default::default()
        },
        bin_settings(Some(&format!(" {bin_path} ")), 14),
    ] {
        let saved = ctx
            .app
            .update_recycle_bin_settings(&config_actor, update)
            .await
            .expect("save without a location change");
        assert_eq!(saved.relocation, None);
        assert!(bin.path().join(&entry_id).join("manifest.json").is_file());
    }
}

#[tokio::test]
async fn recycle_bin_retention_saves_with_an_invalid_stored_path_sent_back() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let bin = tempfile::tempdir().expect("bin");
    let bin_path = bin.path().to_string_lossy().into_owned();
    seed_library(&ctx, "Movies A", root.path()).await;
    let config_actor = config_actor();
    ctx.app
        .update_recycle_bin_settings(&config_actor, bin_settings(Some(&bin_path), 7))
        .await
        .expect("save bin");
    let nested_root = bin.path().join("nested-library");
    std::fs::create_dir(&nested_root).expect("nested root");
    seed_library_in_store(&ctx, "Movies Nested", &nested_root).await;

    let saved = ctx
        .app
        .update_recycle_bin_settings(&config_actor, bin_settings(Some(&bin_path), 21))
        .await
        .expect("an unchanged stored path does not block a retention change");
    assert_eq!(saved.retention_days, 21);
    assert_eq!(saved.path.as_deref(), Some(bin_path.as_str()));
    assert!(saved.validation_error.is_some());

    let inside_nested = nested_root.join("bin").to_string_lossy().into_owned();
    assert_matches!(
        ctx.app
            .update_recycle_bin_settings(&config_actor, bin_settings(Some(&inside_nested), 21))
            .await,
        Err(AppError::Validation(_) | AppError::ValidationRefused { .. }),
        "a changed path is still validated"
    );
}

#[tokio::test]
async fn recycle_bin_settings_list_only_bins_of_manageable_libraries() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("library root a");
    let root_b = tempfile::tempdir().expect("library root b");
    let library_a = seed_library(&ctx, "Movies A", root_a.path()).await;
    let library_b = seed_library(&ctx, "Movies B", root_b.path()).await;
    let manager = manage_titles_actor("manager", std::slice::from_ref(&library_a.id));

    let all = ctx
        .app
        .get_recycle_bin_settings(&config_actor())
        .await
        .expect("config read")
        .effective_paths;
    assert!(all.contains(&default_bin_for(&library_a)));
    assert!(all.contains(&default_bin_for(&library_b)));

    let scoped = ctx
        .app
        .get_recycle_bin_settings(&manager)
        .await
        .expect("manager read");
    assert_eq!(scoped.effective_paths, vec![default_bin_for(&library_a)]);
}

#[tokio::test]
async fn graphql_recycle_bin_settings_and_scoped_item_args_work() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;

    let root = tempfile::tempdir().expect("library root");
    let bin = tempfile::tempdir().expect("custom bin");
    let bin_path = bin.path().to_string_lossy().into_owned();
    let library = seed_library(&ctx, "Movies A", root.path()).await;

    let body = gql(
        &ctx,
        "query { recycleBinSettings { enabled path retentionDays effectivePaths validationError } }",
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    let settings = &body["data"]["recycleBinSettings"];
    assert_eq!(settings["enabled"], true);
    assert_eq!(settings["path"], Value::Null);
    assert_eq!(settings["retentionDays"], 7);
    assert!(
        settings["effectivePaths"]
            .as_array()
            .expect("effective paths")
            .contains(&json!(default_bin_for(&library)))
    );
    assert_eq!(settings["validationError"], Value::Null);

    let update = r#"mutation($input: UpdateRecycleBinSettingsInput!) {
            updateRecycleBinSettings(input: $input) {
                enabled path retentionDays effectivePaths validationError
            }
        }"#;
    let body = gql(
        &ctx,
        update,
        json!({ "input": { "enabled": false, "path": bin_path, "retentionDays": 30 } }),
    )
    .await;
    assert_no_errors(&body);
    let settings = &body["data"]["updateRecycleBinSettings"];
    assert_eq!(settings["enabled"], false);
    assert_eq!(settings["path"], json!(bin_path));
    assert_eq!(settings["retentionDays"], 30);
    assert_eq!(settings["effectivePaths"], json!([bin_path]));

    // Omitted fields keep their stored values.
    let body = gql(&ctx, update, json!({ "input": { "enabled": true } })).await;
    assert_no_errors(&body);
    let settings = &body["data"]["updateRecycleBinSettings"];
    assert_eq!(settings["enabled"], true);
    assert_eq!(settings["path"], json!(bin_path));
    assert_eq!(settings["retentionDays"], 30);

    let inside_root = Path::new(&library.roots[0].path)
        .join("bin")
        .to_string_lossy()
        .into_owned();
    for input in [
        json!({ "enabled": false, "path": inside_root, "retentionDays": 30 }),
        json!({ "enabled": false, "path": null, "retentionDays": -1 }),
    ] {
        let body = gql(&ctx, update, json!({ "input": input })).await;
        assert!(
            body.get("errors").is_some(),
            "invalid input {input} should be rejected: {body}"
        );
    }

    let body = gql(
        &ctx,
        update,
        json!({ "input": { "enabled": false, "path": null, "retentionDays": 30 } }),
    )
    .await;
    assert_no_errors(&body);
    let settings = &body["data"]["updateRecycleBinSettings"];
    assert_eq!(settings["path"], Value::Null);
    assert!(
        settings["effectivePaths"]
            .as_array()
            .expect("effective paths")
            .contains(&json!(default_bin_for(&library)))
    );

    let body = gql(
        &ctx,
        r#"query($libraryIds: [ID!]) {
            recycledItems(libraryIds: $libraryIds) {
                totalCount
                items { id libraryId libraryName }
            }
        }"#,
        json!({ "libraryIds": null }),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["recycledItems"]["totalCount"], 0);

    let body = gql(
        &ctx,
        r#"mutation($libraryIds: [ID!]) {
            emptyRecycleBin(libraryIds: $libraryIds) {
                jobRun { id jobKey status }
            }
        }"#,
        json!({ "libraryIds": null }),
    )
    .await;
    assert_no_errors(&body);
    let run = &body["data"]["emptyRecycleBin"]["jobRun"];
    assert_eq!(run["jobKey"], "RECYCLE_BIN_PURGE");
    assert_eq!(run["status"], "RUNNING");
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");
    let terminal = wait_for_terminal_job(
        &ctx,
        &admin,
        JobKey::RecycleBinPurge,
        run["id"].as_str().expect("accepted job id"),
    )
    .await;
    assert_eq!(terminal.status, JobRunStatus::Completed);
}

#[tokio::test]
async fn graphql_restore_recycled_item_returns_accepted_job_run() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "GraphQL Restore", root.path()).await;
    seed_title(&ctx, "title-graphql-restore", &library).await;
    let entry_id =
        seed_recycled_file(root.path(), "title-graphql-restore", "graphql-restore").await;

    let body = gql(
        &ctx,
        r#"mutation RestoreRecycledItem($id: ID!) {
            restoreRecycledItem(id: $id) {
                id
                jobRun { id jobKey status }
            }
        }"#,
        json!({ "id": entry_id }),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["restoreRecycledItem"]["id"], entry_id);
    assert_eq!(
        body["data"]["restoreRecycledItem"]["jobRun"]["jobKey"],
        "RECYCLE_BIN_RESTORE"
    );
    assert_eq!(
        body["data"]["restoreRecycledItem"]["jobRun"]["status"],
        "RUNNING"
    );

    let run_id = body["data"]["restoreRecycledItem"]["jobRun"]["id"]
        .as_str()
        .expect("accepted job id");
    let admin = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default admin");
    let terminal = wait_for_terminal_job(&ctx, &admin, JobKey::RecycleBinRestore, run_id).await;
    assert_eq!(terminal.status, JobRunStatus::Completed);
    assert!(root.path().join("graphql-restore.mkv").exists());
}

/// Seed a committed entry the way the recycle-bin e2e spec's
/// `seedCommittedRecycleEntries` does: a directory named like `recycle_file`
/// names one, holding the payload plus a hand-written `manifest.json` with
/// exactly the key set the spec emits. Nothing here calls product code, which
/// is the point - it is the spec's bytes, checked against the product's
/// acceptance rules.
async fn seed_recycled_file_like_the_e2e_spec(
    root: &Path,
    title_id: &str,
    entry_id: &str,
    name: &str,
) -> String {
    let recycle_root = root.join(".scryer-recycle");
    std::fs::create_dir_all(&recycle_root).expect("create recycle root");
    let sentinel = recycle_root.join(".scryer-recycle-root");
    if !sentinel.exists() {
        std::fs::write(&sentinel, "scryer.recycle-entry.v1").expect("write sentinel");
    }

    let original_path = root.join(format!("{name}.mkv"));
    let entry_dir = recycle_root.join(entry_id);
    std::fs::create_dir_all(&entry_dir).expect("create entry dir");
    let payload = format!("scryer-e2e-empty-all-{entry_id}\n").repeat(64);
    std::fs::write(entry_dir.join(format!("{name}.mkv")), payload.as_bytes())
        .expect("write payload");

    let manifest = serde_json::json!({
        "schema": "scryer.recycle-entry.v1",
        "entry_id": entry_id,
        "source_operation_id": format!("e2e-empty-all-{entry_id}"),
        "recycled_at": Utc::now().to_rfc3339(),
        "original_path": original_path.to_string_lossy(),
        "size_bytes": payload.len(),
        "title_id": title_id,
        "media_root": root.to_string_lossy(),
        "reason": "title_deleted",
        "status": "committed",
    });
    std::fs::write(
        entry_dir.join("manifest.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&manifest).expect("manifest json")
        ),
    )
    .expect("write manifest");

    entry_id.to_string()
}

/// The empty-all e2e writes its own committed entries, because by the time it
/// runs no product path is left that would recycle anything. Those entries must
/// be listed by the product exactly like ones `recycle_file` wrote - if they are
/// not, the spec is asserting against a shape the product does not accept and
/// the e2e failure is real, not a harness timeout.
#[tokio::test]
async fn hand_seeded_committed_entries_are_listed_like_product_written_ones() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Anime", root.path()).await;
    seed_title(&ctx, "title-a", &library).await;

    let product_entry = seed_recycled_file(root.path(), "title-a", "product-written").await;
    let seeded_entry = seed_recycled_file_like_the_e2e_spec(
        root.path(),
        "title-a",
        "20260913_204833089_e2e000",
        "E2E Empty All",
    )
    .await;

    let manager = manage_titles_actor("manager", std::slice::from_ref(&library.id));
    let items = ctx
        .app
        .list_recycled_items(&manager, None)
        .await
        .expect("list recycled items");
    let ids = items
        .iter()
        .map(|item| item.id.as_str())
        .collect::<Vec<_>>();
    assert!(
        ids.contains(&product_entry.as_str()),
        "the product-written entry is listed: {ids:?}"
    );
    assert!(
        ids.contains(&seeded_entry.as_str()),
        "the hand-seeded entry must be listed the same way: {ids:?}"
    );
}

#[tokio::test]
async fn recycled_items_are_filtered_to_manage_title_libraries() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("library root a");
    let root_b = tempfile::tempdir().expect("library root b");
    let library_a = seed_library(&ctx, "Movies A", root_a.path()).await;
    let library_b = seed_library(&ctx, "Movies B", root_b.path()).await;
    seed_title(&ctx, "title-a", &library_a).await;
    seed_title(&ctx, "title-b", &library_b).await;
    seed_recycled_file(root_a.path(), "title-a", "movie-a").await;
    seed_recycled_file(root_b.path(), "title-b", "movie-b").await;

    let manager_a = manage_titles_actor("manager-a", std::slice::from_ref(&library_a.id));
    let manager_both = manage_titles_actor(
        "manager-both",
        &[library_a.id.clone(), library_b.id.clone()],
    );

    let items = ctx
        .app
        .list_recycled_items(&manager_a, None)
        .await
        .expect("list authorized items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].library_id, library_a.id);
    assert_eq!(items[0].library_name, library_a.name);
    let recycled_at =
        chrono::DateTime::parse_from_rfc3339(&items[0].recycled_at).expect("recycled timestamp");
    let scheduled_deletion_at =
        chrono::DateTime::parse_from_rfc3339(&items[0].scheduled_deletion_at)
            .expect("scheduled deletion timestamp");
    assert_eq!(
        scheduled_deletion_at - recycled_at,
        chrono::Duration::days(7)
    );

    let filtered_out = ctx
        .app
        .list_recycled_items(&manager_a, Some(vec![library_b.id.clone()]))
        .await
        .expect("selected unauthorized library is intersected away");
    assert!(filtered_out.is_empty());

    let selected = ctx
        .app
        .list_recycled_items(&manager_both, Some(vec![library_b.id.clone()]))
        .await
        .expect("selected authorized library is listed");
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].library_id, library_b.id);

    let config_only = ctx
        .app
        .list_recycled_items(&config_actor(), None)
        .await
        .expect("config-only user can access page but not items");
    assert!(config_only.is_empty());
}

#[tokio::test]
async fn empty_recycle_bin_only_purges_selected_authorized_libraries() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("library root a");
    let root_b = tempfile::tempdir().expect("library root b");
    let library_a = seed_library(&ctx, "Movies A", root_a.path()).await;
    let library_b = seed_library(&ctx, "Movies B", root_b.path()).await;
    seed_title(&ctx, "title-a", &library_a).await;
    seed_title(&ctx, "title-b", &library_b).await;
    seed_recycled_file(root_a.path(), "title-a", "movie-a").await;
    seed_recycled_file(root_b.path(), "title-b", "movie-b").await;

    let manager_both = manage_titles_actor(
        "manager-both",
        &[library_a.id.clone(), library_b.id.clone()],
    );
    let removed = ctx
        .app
        .empty_recycle_bin(&manager_both, Some(vec![library_a.id.clone()]))
        .await
        .expect("empty selected library");
    assert_eq!(removed, 1);

    let remaining = ctx
        .app
        .list_recycled_items(&manager_both, None)
        .await
        .expect("list remaining items");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].library_id, library_b.id);
}

#[tokio::test]
async fn empty_recycle_bin_job_returns_before_purge_and_preserves_unselected_files() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("root a");
    let root_b = tempfile::tempdir().expect("root b");
    let library_a = seed_library(&ctx, "Async A", root_a.path()).await;
    let library_b = seed_library(&ctx, "Async B", root_b.path()).await;
    seed_title(&ctx, "async-a", &library_a).await;
    seed_title(&ctx, "async-b", &library_b).await;
    let entry_a = seed_recycled_file(root_a.path(), "async-a", "selected").await;
    let entry_b = seed_recycled_file(root_b.path(), "async-b", "unselected").await;
    let unrelated = root_a.path().join("keep.mkv");
    std::fs::write(&unrelated, b"unrelated file").expect("unrelated fixture");
    let malformed = root_a.path().join(".scryer-recycle").join("unrecognized");
    std::fs::create_dir(&malformed).expect("unrecognized entry");
    std::fs::write(malformed.join("keep.mkv"), b"unrecognized file").unwrap();
    let manager = persisted_manage_titles_actor(
        &ctx,
        "async-manager",
        &[library_a.id.clone(), library_b.id.clone()],
    )
    .await;

    assert!(
        ctx.app
            .start_empty_recycle_bin_job(&no_permission_actor(), None)
            .await
            .is_err()
    );
    let accepted = ctx
        .app
        .start_empty_recycle_bin_job(&manager, Some(vec![library_a.id.clone()]))
        .await
        .expect("accept empty job");
    assert_eq!(accepted.status, JobRunStatus::Running);
    // This single-threaded runtime has not yielded to the spawned purge yet.
    assert!(
        root_a
            .path()
            .join(".scryer-recycle")
            .join(&entry_a)
            .exists()
    );
    let admin = ctx.app.find_or_create_default_user().await.expect("admin");
    let terminal = wait_for_terminal_job(&ctx, &admin, JobKey::RecycleBinPurge, &accepted.id).await;
    assert_eq!(terminal.status, JobRunStatus::Completed);
    assert!(!root_a.path().join(".scryer-recycle").join(entry_a).exists());
    assert!(root_b.path().join(".scryer-recycle").join(entry_b).exists());
    assert_eq!(std::fs::read(&unrelated).unwrap(), b"unrelated file");
    assert_eq!(
        std::fs::read(malformed.join("keep.mkv")).unwrap(),
        b"unrecognized file"
    );
    let summary: Value = serde_json::from_str(terminal.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["succeeded"], 1);
    assert_eq!(summary["action"], "empty");

    // Resolving an inaccessible selection to an empty set must not expand to all libraries.
    let accepted = ctx
        .app
        .start_empty_recycle_bin_job(&manager, Some(vec!["unknown-library".into()]))
        .await
        .expect("accept empty scope");
    let terminal = wait_for_terminal_job(&ctx, &admin, JobKey::RecycleBinPurge, &accepted.id).await;
    assert_eq!(terminal.status, JobRunStatus::Completed);
    assert_eq!(
        ctx.app
            .list_recycled_items(&manager, None)
            .await
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn custom_recycle_bin_path_lists_entries_once_across_libraries() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("library root a");
    let root_b = tempfile::tempdir().expect("library root b");
    let recycle_root = tempfile::tempdir().expect("custom recycle root");
    set_custom_recycle_bin_path(&ctx, recycle_root.path()).await;

    let library_a = seed_library(&ctx, "Movies A", root_a.path()).await;
    let library_b = seed_library(&ctx, "Movies B", root_b.path()).await;
    seed_title(&ctx, "title-a", &library_a).await;
    seed_title(&ctx, "title-b", &library_b).await;
    seed_recycled_file_in_bin(root_a.path(), recycle_root.path(), "title-a", "movie-a").await;
    seed_recycled_file_in_bin(root_b.path(), recycle_root.path(), "title-b", "movie-b").await;

    let manager_both = manage_titles_actor(
        "manager-both",
        &[library_a.id.clone(), library_b.id.clone()],
    );
    let items = ctx
        .app
        .list_recycled_items(&manager_both, None)
        .await
        .expect("list custom recycle bin");
    assert_eq!(items.len(), 2);

    let removed = ctx
        .app
        .empty_recycle_bin(&manager_both, Some(vec![library_a.id.clone()]))
        .await
        .expect("empty selected library");
    assert_eq!(removed, 1);

    let remaining = ctx
        .app
        .list_recycled_items(&manager_both, None)
        .await
        .expect("list remaining custom recycle bin");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].library_id, library_b.id);
}

#[tokio::test]
async fn housekeeping_purges_a_deleted_titles_recycle_entries_from_all_library_roots() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("library root a");
    let root_b = tempfile::tempdir().expect("library root b");
    let library = ctx
        .app
        .create_library(
            &catalog_actor(),
            MediaFacet::Movie,
            "Movies Multi Root".to_string(),
            vec![
                LibraryRootDraft {
                    id: None,
                    path: root_a.path().to_string_lossy().to_string(),
                    is_default: true,
                },
                LibraryRootDraft {
                    id: None,
                    path: root_b.path().to_string_lossy().to_string(),
                    is_default: false,
                },
            ],
            None,
        )
        .await
        .expect("create multi-root library");
    seed_title(&ctx, "title-multi-root-delete", &library).await;
    let entry_a = seed_recycled_file(root_a.path(), "title-multi-root-delete", "movie-a").await;
    let entry_b = seed_recycled_file(root_b.path(), "title-multi-root-delete", "movie-b").await;

    // Deletion reloads current grants, so the manager must be a real account.
    let manager =
        persisted_manage_titles_actor(&ctx, "manager", std::slice::from_ref(&library.id)).await;
    ctx.app
        .delete_title(&manager, "title-multi-root-delete", false, None)
        .await
        .expect("delete title");
    let entry_a_dir = root_a.path().join(".scryer-recycle").join(&entry_a);
    let entry_b_dir = root_b.path().join(".scryer-recycle").join(&entry_b);
    assert!(
        entry_a_dir.exists() && entry_b_dir.exists(),
        "deletion leaves the entries to housekeeping"
    );
    let recorded = ctx
        .titles
        .list_recycle_purges(10)
        .await
        .expect("read records");
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].title_id, "title-multi-root-delete");
    assert_eq!(recorded[0].library_id, library.id);

    let report = ctx
        .app
        .run_housekeeping(&config_actor())
        .await
        .expect("run housekeeping");
    assert_eq!(report.recycled_purged, 2);
    assert!(
        ctx.titles
            .list_recycle_purges(10)
            .await
            .expect("read records")
            .is_empty(),
        "the finished title's record is cleared"
    );

    assert!(
        !root_a.path().join(".scryer-recycle").join(entry_a).exists(),
        "old-root recycle entry should be purged"
    );
    assert!(
        !root_b.path().join(".scryer-recycle").join(entry_b).exists(),
        "new-root recycle entry should be purged"
    );
}

#[tokio::test]
async fn recycle_cleanup_records_are_read_oldest_first_and_dropped_by_age() {
    let ctx = TestContext::new().await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library_in_store(&ctx, "Movies Record Age", root.path()).await;
    let base = chrono::DateTime::parse_from_rfc3339("2026-03-01T12:00:00Z")
        .expect("base time")
        .with_timezone(&Utc);
    // Ids sort opposite to their age, so title-id order would read them backwards.
    for (id, days) in [("ashgrove", 2), ("cinderwake", 1), ("emberfall", 0)] {
        seed_title(&ctx, id, &library).await;
        ctx.titles
            .delete_recording_recycle_purge(id, base + chrono::Duration::days(days))
            .await
            .expect("delete and record");
    }

    let oldest_two: Vec<String> = ctx
        .titles
        .list_recycle_purges(2)
        .await
        .expect("read records")
        .into_iter()
        .map(|record| record.title_id)
        .collect();
    assert_eq!(oldest_two, ["emberfall", "cinderwake"]);

    let none_expired = ctx
        .titles
        .drop_recycle_purges_recorded_before(base, 10)
        .await
        .expect("probe");
    assert_eq!(
        none_expired, 0,
        "a record at the cutoff is not older than it"
    );

    let dropped = ctx
        .titles
        .drop_recycle_purges_recorded_before(base + chrono::Duration::days(2), 1)
        .await
        .expect("drop");
    assert_eq!(dropped, 1, "the drop stays within its batch bound");
    let remaining = ctx
        .titles
        .list_recycle_purges(10)
        .await
        .expect("read records");
    assert_eq!(
        remaining
            .iter()
            .map(|record| record.title_id.as_str())
            .collect::<Vec<_>>(),
        ["cinderwake", "ashgrove"],
        "the oldest goes first"
    );
    assert_eq!(remaining[0].recorded_at, base + chrono::Duration::days(1));
}

#[tokio::test]
async fn recycle_bin_config_resolution_deduplicates_roots_by_base_path() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let root_path = root.path().to_string_lossy().to_string();

    let configs = ctx
        .app
        .recycle_bin_configs_for_media_roots(vec![root_path.clone(), format!("{root_path}/")])
        .await;
    assert_eq!(configs.len(), 1);
    assert_eq!(configs[0].0, root_path);
    assert_eq!(configs[0].1.base_path, root.path().join(".scryer-recycle"));
}

#[tokio::test]
async fn recycle_bin_config_resolution_keeps_distinct_default_roots() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("library root a");
    let root_b = tempfile::tempdir().expect("library root b");

    let configs = ctx
        .app
        .recycle_bin_configs_for_media_roots(vec![
            root_a.path().to_string_lossy().to_string(),
            root_b.path().to_string_lossy().to_string(),
        ])
        .await;
    assert_eq!(configs.len(), 2);
    assert!(
        configs
            .iter()
            .any(|(_, config)| { config.base_path == root_a.path().join(".scryer-recycle") })
    );
    assert!(
        configs
            .iter()
            .any(|(_, config)| { config.base_path == root_b.path().join(".scryer-recycle") })
    );
}

#[tokio::test]
async fn recycle_bin_config_resolution_deduplicates_custom_path_across_roots() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("library root a");
    let root_b = tempfile::tempdir().expect("library root b");
    let recycle_root = tempfile::tempdir().expect("custom recycle root");
    set_custom_recycle_bin_path(&ctx, recycle_root.path()).await;

    let configs = ctx
        .app
        .recycle_bin_configs_for_media_roots(vec![
            root_a.path().to_string_lossy().to_string(),
            root_b.path().to_string_lossy().to_string(),
        ])
        .await;
    assert_eq!(configs.len(), 1);
    assert_eq!(configs[0].0, "");
    assert_eq!(configs[0].1.base_path, recycle_root.path());
    assert_eq!(configs[0].1.source_roots.len(), 2);
}

#[tokio::test]
async fn restoring_conflict_scans_title_and_tracks_restored_file_as_additional() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let title_dir = root.path().join("Restore Movie Title (2024)");
    std::fs::create_dir(&title_dir).expect("create title folder");
    let library = seed_library(&ctx, "Restore Movie", root.path()).await;
    seed_title_with_folder_path(
        &ctx,
        "title-restore",
        &library,
        Some(title_dir.to_string_lossy().to_string()),
    )
    .await;

    let original_path = title_dir.join("Restore.Movie.Title.2024.720p.WEB-DL.mkv");
    std::fs::write(&original_path, b"recycled original").expect("write original source file");
    let recycle_result = recycle_file(
        &RecycleBinConfig {
            enabled: true,
            base_path: root.path().join(".scryer-recycle"),
            retention_days: 7,
            cleanup_enabled: true,
            validation_error: None,
            source_roots: vec![root.path().to_path_buf()],
        },
        &original_path,
        RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: Utc::now().to_rfc3339(),
            original_path: original_path.to_string_lossy().to_string(),
            original_file_id: None,
            size_bytes: 17,
            title_id: Some("title-restore".to_string()),
            media_root: None,
            reason: "file_deleted".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: None,
            media_row: None,
            link_target: None,
            swap: None,
        },
        scryer_domain::VerificationDepth::Quick,
    )
    .await
    .expect("recycle original file")
    .expect("file should be recycled");
    let entry_id = recycle_result.entry_id;
    std::fs::write(&original_path, b"current live file").expect("write replacement live file");
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: "title-restore".to_string(),
            file_path: original_path.to_string_lossy().to_string(),
            size_bytes: 17,
            role: MediaFileRole::Primary,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert current primary media file");
    ctx.shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: "title-restore".to_string(),
            collection_type: CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(original_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create restore movie collection");

    let manager = persisted_manage_titles_actor(
        &ctx,
        "restore-conflict-manager",
        std::slice::from_ref(&library.id),
    )
    .await;
    let accepted = ctx
        .app
        .start_restore_recycled_item_job(&manager, &entry_id, false)
        .await
        .expect("start recycle restore job");
    assert_eq!(accepted.job_run.job_key, JobKey::RecycleBinRestore);
    assert_eq!(accepted.job_run.status, JobRunStatus::Running);
    let terminal = wait_for_terminal_job(
        &ctx,
        &manager,
        JobKey::RecycleBinRestore,
        &accepted.job_run.id,
    )
    .await;
    assert_eq!(terminal.status, JobRunStatus::Completed);

    let restored_path = title_dir.join("Restore.Movie.Title.2024.720p.WEB-DL-restored.mkv");
    let restored_path_string = restored_path.to_string_lossy().to_string();
    assert!(restored_path.exists(), "restore should divert to sibling");
    let files = ctx
        .media_files
        .list_media_files_for_title("title-restore")
        .await
        .expect("list title media files after restore scan");
    assert!(
        files.iter().any(|file| {
            file.file_path == restored_path_string.as_str()
                && file.role == MediaFileRole::Additional
        }),
        "title scan should track the restored sibling as an additional file: {files:?}"
    );
}

#[tokio::test]
async fn restoring_recreates_row_with_snapshotted_score_and_emits_one_restore_event() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let title_dir = root.path().join("Glassmoor Harbor (2031)");
    let other_dir = root.path().join("Quillfen Parade (2029)");
    std::fs::create_dir(&title_dir).expect("create title folder");
    std::fs::create_dir(&other_dir).expect("create unrelated title folder");
    let library = seed_library(&ctx, "Restore Score", root.path()).await;
    seed_title_with_folder_path(
        &ctx,
        "title-restore-score",
        &library,
        Some(title_dir.to_string_lossy().to_string()),
    )
    .await;
    seed_title_with_folder_path(
        &ctx,
        "title-restore-unrelated",
        &library,
        Some(other_dir.to_string_lossy().to_string()),
    )
    .await;

    let unrelated_path = other_dir.join("Quillfen.Parade.2029.1080p.WEB-DL.mkv");
    let unrelated_path_string = unrelated_path.to_string_lossy().to_string();
    std::fs::write(&unrelated_path, b"unrelated live file").expect("write unrelated file");
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: "title-restore-unrelated".to_string(),
            file_path: unrelated_path_string.clone(),
            size_bytes: 19,
            role: MediaFileRole::Primary,
            quality_label: Some("1080p".to_string()),
            acquisition_score: Some(11),
            scoring_log: Some("unrelated scoring log".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert unrelated media file");
    let unrelated_before = ctx
        .media_files
        .get_media_file_by_path(&unrelated_path_string)
        .await
        .expect("load unrelated row")
        .expect("unrelated row exists");

    let original_path = title_dir.join("Glassmoor.Harbor.2031.720p.WEB-DL-NOPE.mkv");
    let original_path_string = original_path.to_string_lossy().to_string();
    std::fs::write(&original_path, b"recycled original").expect("write original source file");
    let recycle_result = recycle_file(
        &RecycleBinConfig {
            enabled: true,
            base_path: root.path().join(".scryer-recycle"),
            retention_days: 7,
            cleanup_enabled: true,
            validation_error: None,
            source_roots: vec![root.path().to_path_buf()],
        },
        &original_path,
        RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: Utc::now().to_rfc3339(),
            original_path: original_path_string.clone(),
            original_file_id: Some("gone-media-file-row".to_string()),
            size_bytes: 17,
            title_id: Some("title-restore-score".to_string()),
            media_root: None,
            reason: "upgrade_replaced".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: None,
            media_row: Some(RecycledMediaRowSnapshot {
                acquisition_score: Some(4321),
                scoring_log: Some("invented scoring log".to_string()),
                release_group: Some("NOPE".to_string()),
                release_listing_json: Some(r#"{"votes":{"up":3}}"#.to_string()),
                ..Default::default()
            }),
            link_target: None,
            swap: None,
        },
        scryer_domain::VerificationDepth::Quick,
    )
    .await
    .expect("recycle original file")
    .expect("file should be recycled");

    let manager = persisted_manage_titles_actor(
        &ctx,
        "restore-score-manager",
        std::slice::from_ref(&library.id),
    )
    .await;
    let accepted = ctx
        .app
        .start_restore_recycled_item_job(&manager, &recycle_result.entry_id, false)
        .await
        .expect("start recycle restore job");
    let terminal = wait_for_terminal_job(
        &ctx,
        &manager,
        JobKey::RecycleBinRestore,
        &accepted.job_run.id,
    )
    .await;
    assert_eq!(terminal.status, JobRunStatus::Completed);

    assert_eq!(
        std::fs::read(&original_path).expect("restored file exists"),
        b"recycled original"
    );
    let restored = ctx
        .media_files
        .get_media_file_by_path(&original_path_string)
        .await
        .expect("load restored row")
        .expect("restore should recreate the media row");
    assert_eq!(restored.acquisition_score, Some(4321));
    assert_eq!(
        restored.scoring_log.as_deref(),
        Some("invented scoring log")
    );
    assert_eq!(restored.release_group.as_deref(), Some("NOPE"));
    assert_eq!(
        restored.release_listing_json.as_deref(),
        Some(r#"{"votes":{"up":3}}"#),
        "restore should bring back the saved release listing"
    );

    let events = ctx
        .app
        .list_domain_events(
            &User::new_admin("restore-score-auditor"),
            &DomainEventFilter {
                event_types: Some(vec![DomainEventType::MediaFileRestored]),
                after_sequence: Some(0),
                limit: 10,
                ..DomainEventFilter::default()
            },
        )
        .await
        .expect("list restore events");
    assert_eq!(events.len(), 1, "exactly one restore event: {events:?}");
    let DomainEventPayload::MediaFileRestored(data) = &events[0].payload else {
        panic!("unexpected payload: {:?}", events[0].payload);
    };
    assert_eq!(events[0].title_id.as_deref(), Some("title-restore-score"));
    assert_eq!(data.file_id.as_deref(), Some(restored.id.as_str()));
    assert_eq!(
        data.original_path.as_deref(),
        Some(original_path_string.as_str())
    );
    assert_eq!(
        data.recycle_entry_id.as_deref(),
        Some(recycle_result.entry_id.as_str())
    );
    assert_eq!(
        data.media_updates
            .iter()
            .map(|update| update.path.as_str())
            .collect::<Vec<_>>(),
        vec![original_path_string.as_str()]
    );

    assert_eq!(
        std::fs::read(&unrelated_path).expect("unrelated file still exists"),
        b"unrelated live file"
    );
    let unrelated_after = ctx
        .media_files
        .get_media_file_by_path(&unrelated_path_string)
        .await
        .expect("load unrelated row after restore")
        .expect("unrelated row still exists");
    assert_eq!(unrelated_after.id, unrelated_before.id);
    assert_eq!(unrelated_after.acquisition_score, Some(11));
    assert_eq!(
        unrelated_after.scoring_log.as_deref(),
        Some("unrelated scoring log")
    );
}

#[tokio::test]
async fn failed_restore_job_keeps_recycle_entry_available() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Restore Failure", root.path()).await;
    seed_title(&ctx, "title-restore-failure", &library).await;

    let parent = root.path().join("blocked-parent");
    std::fs::create_dir_all(&parent).expect("create source parent");
    let source_path = parent.join("Restore.Failure.mkv");
    std::fs::write(&source_path, b"recycled original").expect("write source file");
    let recycle_result = recycle_file(
        &RecycleBinConfig {
            enabled: true,
            base_path: root.path().join(".scryer-recycle"),
            retention_days: 7,
            cleanup_enabled: true,
            validation_error: None,
            source_roots: vec![root.path().to_path_buf()],
        },
        &source_path,
        RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: Utc::now().to_rfc3339(),
            original_path: source_path.to_string_lossy().to_string(),
            original_file_id: None,
            size_bytes: 17,
            title_id: Some("title-restore-failure".to_string()),
            media_root: None,
            reason: "file_deleted".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: None,
            media_row: None,
            link_target: None,
            swap: None,
        },
        scryer_domain::VerificationDepth::Quick,
    )
    .await
    .expect("recycle source file")
    .expect("file should be recycled");

    if parent.exists() {
        std::fs::remove_dir(&parent).expect("remove empty source parent");
    }
    std::fs::write(&parent, b"not a directory").expect("block restore parent");
    let manager = persisted_manage_titles_actor(
        &ctx,
        "restore-failure-manager",
        std::slice::from_ref(&library.id),
    )
    .await;
    let accepted = ctx
        .app
        .start_restore_recycled_item_job(&manager, &recycle_result.entry_id, false)
        .await
        .expect("accept restore job before runtime failure");

    let terminal = wait_for_terminal_job(
        &ctx,
        &manager,
        JobKey::RecycleBinRestore,
        &accepted.job_run.id,
    )
    .await;
    assert_eq!(terminal.status, JobRunStatus::Failed);
    assert!(
        recycle_result.entry_dir.exists(),
        "failed restore should retain the recycle entry"
    );
    assert!(
        recycle_result.recycled_path.exists(),
        "failed restore should retain the recycled file"
    );
}

#[tokio::test]
async fn restoring_out_of_root_manifest_is_refused_and_entry_remains() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let outside = tempfile::tempdir().expect("outside root");
    let library = seed_library(&ctx, "Restore Guard", root.path()).await;
    seed_title(&ctx, "title-restore-guard", &library).await;

    let source_path = root.path().join("Out.Of.Root.Movie.mkv");
    let outside_path = outside.path().join("Out.Of.Root.Movie.mkv");
    std::fs::write(&source_path, b"recycled original").expect("write source file");
    let recycle_result = recycle_file(
        &RecycleBinConfig {
            enabled: true,
            base_path: root.path().join(".scryer-recycle"),
            retention_days: 7,
            cleanup_enabled: true,
            validation_error: None,
            source_roots: vec![root.path().to_path_buf()],
        },
        &source_path,
        RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: Utc::now().to_rfc3339(),
            original_path: outside_path.to_string_lossy().to_string(),
            original_file_id: None,
            size_bytes: 17,
            title_id: Some("title-restore-guard".to_string()),
            media_root: None,
            reason: "file_deleted".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: None,
            media_row: None,
            link_target: None,
            swap: None,
        },
        scryer_domain::VerificationDepth::Quick,
    )
    .await
    .expect("recycle source file")
    .expect("file should be recycled");
    let manager = manage_titles_actor("manager", std::slice::from_ref(&library.id));

    let error = ctx
        .app
        .restore_recycled_item(&manager, &recycle_result.entry_id)
        .await
        .expect_err("out-of-root manifest should be refused");
    assert!(
        error
            .to_string()
            .contains("outside the resolved library roots"),
        "unexpected error: {error}"
    );
    assert!(
        !outside_path.exists(),
        "restore must not create the out-of-root destination"
    );
    assert!(
        recycle_result.entry_dir.exists(),
        "refused restore should keep the recycle entry"
    );
    assert!(
        recycle_result.recycled_path.exists(),
        "refused restore should keep the recycled file"
    );
}

#[tokio::test]
async fn restoring_root_equal_manifest_is_refused_and_entry_remains() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Restore Root Guard", root.path()).await;
    seed_title(&ctx, "title-restore-root-guard", &library).await;

    let source_path = root.path().join("Root.Equal.Movie.mkv");
    std::fs::write(&source_path, b"recycled original").expect("write source file");
    let recycle_result = recycle_file(
        &RecycleBinConfig {
            enabled: true,
            base_path: root.path().join(".scryer-recycle"),
            retention_days: 7,
            cleanup_enabled: true,
            validation_error: None,
            source_roots: vec![root.path().to_path_buf()],
        },
        &source_path,
        RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: Utc::now().to_rfc3339(),
            original_path: root.path().to_string_lossy().to_string(),
            original_file_id: None,
            size_bytes: 17,
            title_id: Some("title-restore-root-guard".to_string()),
            media_root: None,
            reason: "file_deleted".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: None,
            media_row: None,
            link_target: None,
            swap: None,
        },
        scryer_domain::VerificationDepth::Quick,
    )
    .await
    .expect("recycle source file")
    .expect("file should be recycled");
    let manager = manage_titles_actor("manager", std::slice::from_ref(&library.id));
    let root_name = root
        .path()
        .file_name()
        .expect("temp root has file name")
        .to_string_lossy();
    let escaped_sibling = root.path().with_file_name(format!("{root_name}-restored"));

    let error = ctx
        .app
        .restore_recycled_item(&manager, &recycle_result.entry_id)
        .await
        .expect_err("root-equal manifest should be refused");
    assert!(
        error
            .to_string()
            .contains("outside the resolved library roots"),
        "unexpected error: {error}"
    );
    assert!(
        !escaped_sibling.exists(),
        "restore must not create a -restored sibling outside the root"
    );
    assert!(
        recycle_result.entry_dir.exists(),
        "refused restore should keep the recycle entry"
    );
    assert!(
        recycle_result.recycled_path.exists(),
        "refused restore should keep the recycled file"
    );
}

#[tokio::test]
async fn disabled_recycle_bin_manages_existing_entries_and_direct_deletes_new_files() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Movies A", root.path()).await;
    seed_title(&ctx, "title-a", &library).await;
    let entry_id = seed_recycled_file(root.path(), "title-a", "movie-a").await;
    let manager = manage_titles_actor("manager", std::slice::from_ref(&library.id));
    let config_actor = config_actor();

    ctx.app
        .update_recycle_bin_settings(&config_actor, disabled_settings())
        .await
        .expect("disable recycle bin");

    // A bin that is switched off still holds what was recycled before: the
    // operator can see it and clear it.
    let items = ctx
        .app
        .list_recycled_items(&manager, None)
        .await
        .expect("list a switched-off bin");
    assert_eq!(items.len(), 1);
    assert_eq!(
        ctx.app
            .empty_recycle_bin(&manager, None)
            .await
            .expect("empty a switched-off bin"),
        1
    );
    assert!(
        ctx.app
            .list_recycled_items(&manager, None)
            .await
            .expect("list after empty")
            .is_empty()
    );
    assert!(
        ctx.app
            .restore_recycled_item(&manager, &entry_id)
            .await
            .is_err(),
        "an entry that was emptied is gone"
    );

    // Nothing new goes into a bin that is switched off.
    let new_source = root.path().join("new-delete.mkv");
    std::fs::write(&new_source, b"delete directly").expect("write new source");
    let config = ctx
        .app
        .recycle_bin_config_for_media_root(Some(root.path().to_string_lossy().as_ref()))
        .await;
    let result = recycle_file(
        &config,
        &new_source,
        RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: Utc::now().to_rfc3339(),
            original_path: new_source.to_string_lossy().to_string(),
            original_file_id: None,
            size_bytes: 64,
            title_id: Some("title-a".to_string()),
            media_root: None,
            reason: "file_deleted".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: None,
            media_row: None,
            link_target: None,
            swap: None,
        },
        scryer_domain::VerificationDepth::Quick,
    )
    .await
    .expect("direct delete succeeds");
    assert!(result.is_none());
    assert!(!new_source.exists());
}

async fn wait_for_terminal_job(
    ctx: &TestContext,
    actor: &User,
    job_key: JobKey,
    run_id: &str,
) -> scryer_application::JobRun {
    let run_id = run_id.to_string();
    timeout(common::WAIT_UNTIL_TIMEOUT, async {
        loop {
            let run = ctx
                .app
                .list_job_runs(actor, job_key, 20)
                .await
                .expect("list recycle-bin job runs")
                .into_iter()
                .find(|run| run.id == run_id);
            if let Some(run) = run
                && run.status.is_terminal()
            {
                return run;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("recycle-bin job should reach a terminal status")
}

#[tokio::test]
async fn graphql_restore_recycled_items_returns_accepted_batch_job_run() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "GraphQL Batch Restore", root.path()).await;
    seed_title(&ctx, "title-graphql-batch-restore", &library).await;
    let first_entry = seed_recycled_file(
        root.path(),
        "title-graphql-batch-restore",
        "graphql-batch-first",
    )
    .await;
    let second_entry = seed_recycled_file(
        root.path(),
        "title-graphql-batch-restore",
        "graphql-batch-second",
    )
    .await;

    let preview = gql(
        &ctx,
        r#"query PreviewRestoreRecycledItems($ids: [ID!]!) {
            previewRestoreRecycledItems(ids: $ids) {
                fingerprint
                items { id destinationOccupied }
            }
            recycledItems { items { id titleName } }
        }"#,
        json!({ "ids": [first_entry, second_entry] }),
    )
    .await;
    assert_no_errors(&preview);
    assert_eq!(
        preview["data"]["previewRestoreRecycledItems"]["items"]
            .as_array()
            .expect("preview items")
            .len(),
        2
    );
    assert!(
        preview["data"]["recycledItems"]["items"]
            .as_array()
            .expect("recycled items")
            .iter()
            .all(|item| item["titleName"] == "GraphQL Batch Restore Title"),
        "recycle items should expose their title name for UI grouping"
    );
    let fingerprint = preview["data"]["previewRestoreRecycledItems"]["fingerprint"]
        .as_str()
        .expect("preview fingerprint")
        .to_string();

    let body = gql(
        &ctx,
        r#"mutation RestoreRecycledItems($input: RestoreRecycledItemsInput!) {
            restoreRecycledItems(input: $input) {
                ids
                jobRun { id jobKey status }
            }
        }"#,
        json!({
            "input": {
                "ids": [first_entry, second_entry],
                "conflictPolicy": "KEEP_BOTH",
                "previewFingerprint": fingerprint,
            }
        }),
    )
    .await;
    assert_no_errors(&body);
    let accepted_ids = body["data"]["restoreRecycledItems"]["ids"]
        .as_array()
        .expect("accepted ids");
    assert_eq!(accepted_ids.len(), 2);
    assert!(accepted_ids.iter().any(|id| id == &first_entry));
    assert!(accepted_ids.iter().any(|id| id == &second_entry));
    assert_eq!(
        body["data"]["restoreRecycledItems"]["jobRun"]["jobKey"],
        "RECYCLE_BIN_RESTORE"
    );
    assert_eq!(
        body["data"]["restoreRecycledItems"]["jobRun"]["status"],
        "RUNNING"
    );

    let run_id = body["data"]["restoreRecycledItems"]["jobRun"]["id"]
        .as_str()
        .expect("accepted job id");
    let admin = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default admin");
    let terminal = wait_for_terminal_job(&ctx, &admin, JobKey::RecycleBinRestore, run_id).await;
    assert_eq!(terminal.status, JobRunStatus::Completed);
    assert!(root.path().join("graphql-batch-first.mkv").exists());
    assert!(root.path().join("graphql-batch-second.mkv").exists());
}

#[tokio::test]
async fn graphql_delete_recycled_items_returns_accepted_purge_job_run() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "GraphQL Batch Purge", root.path()).await;
    seed_title(&ctx, "title-graphql-batch-purge", &library).await;
    let first_entry = seed_recycled_file(
        root.path(),
        "title-graphql-batch-purge",
        "graphql-purge-first",
    )
    .await;
    let second_entry = seed_recycled_file(
        root.path(),
        "title-graphql-batch-purge",
        "graphql-purge-second",
    )
    .await;

    let body = gql(
        &ctx,
        r#"mutation DeleteRecycledItems($input: DeleteRecycledItemsInput!) {
            deleteRecycledItems(input: $input) {
                ids
                jobRun { id jobKey status }
            }
        }"#,
        json!({ "input": { "ids": [first_entry, second_entry] } }),
    )
    .await;
    assert_no_errors(&body);
    let accepted_ids = body["data"]["deleteRecycledItems"]["ids"]
        .as_array()
        .expect("accepted ids");
    assert_eq!(accepted_ids.len(), 2);
    assert!(accepted_ids.iter().any(|id| id == &first_entry));
    assert!(accepted_ids.iter().any(|id| id == &second_entry));
    assert_eq!(
        body["data"]["deleteRecycledItems"]["jobRun"]["jobKey"],
        "RECYCLE_BIN_PURGE"
    );
    assert_eq!(
        body["data"]["deleteRecycledItems"]["jobRun"]["status"],
        "RUNNING"
    );

    let run_id = body["data"]["deleteRecycledItems"]["jobRun"]["id"]
        .as_str()
        .expect("accepted job id");
    let admin = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default admin");
    let terminal = wait_for_terminal_job(&ctx, &admin, JobKey::RecycleBinPurge, run_id).await;
    assert_eq!(terminal.status, JobRunStatus::Completed);
    assert!(
        ctx.app
            .list_recycled_items(&admin, None)
            .await
            .expect("list recycled items")
            .is_empty(),
        "terminal purge should remove all selected entries"
    );
}

#[tokio::test]
async fn batch_replace_existing_restores_in_place_and_recycles_the_incumbent() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Replace In Place", root.path()).await;
    seed_title(&ctx, "title-replace-in-place", &library).await;
    let entry_id =
        seed_recycled_file(root.path(), "title-replace-in-place", "replace-in-place").await;
    let original_path = root.path().join("replace-in-place.mkv");
    std::fs::write(&original_path, b"current live file").expect("write incumbent file");
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: "title-replace-in-place".to_string(),
            file_path: original_path.to_string_lossy().to_string(),
            size_bytes: 17,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert incumbent media file");
    let manager = persisted_manage_titles_actor(
        &ctx,
        "replace-in-place-manager",
        std::slice::from_ref(&library.id),
    )
    .await;
    let preview = ctx
        .app
        .preview_restore_recycled_items(&manager, vec![entry_id.clone()])
        .await
        .expect("preview replacement restore");
    assert!(preview.items[0].destination_occupied);

    let accepted = ctx
        .app
        .start_restore_recycled_items_job(
            &manager,
            vec![entry_id.clone()],
            scryer_application::RecycleRestoreConflictPolicy::ReplaceExisting,
            &preview.fingerprint,
            false,
        )
        .await
        .expect("accept replacement restore job");
    assert_eq!(accepted.job_run.status, JobRunStatus::Running);
    let terminal = wait_for_terminal_job(
        &ctx,
        &manager,
        JobKey::RecycleBinRestore,
        &accepted.job_run.id,
    )
    .await;
    assert_eq!(terminal.status, JobRunStatus::Completed);
    assert_eq!(
        std::fs::read(&original_path).expect("read restored file"),
        b"replace-in-place content"
    );
    assert!(
        !root.path().join("replace-in-place-restored.mkv").exists(),
        "replace-in-place must not create a keep-both sibling"
    );

    let items = ctx
        .app
        .list_recycled_items(&manager, None)
        .await
        .expect("list displaced incumbent");
    let displaced = items
        .iter()
        .find(|item| item.id != entry_id)
        .expect("incumbent should be recycled as a new entry");
    assert_eq!(displaced.reason, "restore_replaced");
    assert_eq!(displaced.original_path, original_path.to_string_lossy());
    let displaced_file = root
        .path()
        .join(".scryer-recycle")
        .join(&displaced.id)
        .join("replace-in-place.mkv");
    assert_eq!(
        std::fs::read(displaced_file).expect("read displaced incumbent"),
        b"current live file"
    );
}

#[tokio::test]
async fn batch_restore_rejects_stale_preview_before_queueing() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Stale Restore Preview", root.path()).await;
    seed_title(&ctx, "title-stale-restore-preview", &library).await;
    let entry_id = seed_recycled_file(
        root.path(),
        "title-stale-restore-preview",
        "stale-restore-preview",
    )
    .await;
    let manager = persisted_manage_titles_actor(
        &ctx,
        "stale-restore-preview-manager",
        std::slice::from_ref(&library.id),
    )
    .await;
    let preview = ctx
        .app
        .preview_restore_recycled_items(&manager, vec![entry_id.clone()])
        .await
        .expect("preview restore");

    std::fs::write(
        root.path().join("stale-restore-preview.mkv"),
        b"new live file",
    )
    .expect("change the restore destination after preview");
    let error = ctx
        .app
        .start_restore_recycled_items_job(
            &manager,
            vec![entry_id.clone()],
            scryer_application::RecycleRestoreConflictPolicy::KeepBoth,
            &preview.fingerprint,
            false,
        )
        .await
        .expect_err("stale preview should not queue a restore");
    assert!(error.to_string().contains("preview is stale"));
    assert!(
        root.path()
            .join(".scryer-recycle")
            .join(&entry_id)
            .join("stale-restore-preview.mkv")
            .exists(),
        "a rejected restore must retain its recycle entry"
    );
    assert!(
        ctx.app
            .list_job_runs(&manager, JobKey::RecycleBinRestore, 10)
            .await
            .expect("list restore jobs")
            .is_empty(),
        "stale validation must fail before persisting a job"
    );
}

#[tokio::test]
async fn batch_recycle_jobs_guard_duplicates_without_blocking_independent_entries() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let library = seed_library(&ctx, "Batch Guards", root.path()).await;
    seed_title(&ctx, "title-batch-guards", &library).await;
    let duplicate_entry =
        seed_recycled_file(root.path(), "title-batch-guards", "duplicate-entry").await;
    let first_entry = seed_recycled_file(root.path(), "title-batch-guards", "first-entry").await;
    let second_entry = seed_recycled_file(root.path(), "title-batch-guards", "second-entry").await;
    let manager = persisted_manage_titles_actor(
        &ctx,
        "batch-guard-manager",
        std::slice::from_ref(&library.id),
    )
    .await;
    let duplicate_input_error = ctx
        .app
        .preview_restore_recycled_items(
            &manager,
            vec![duplicate_entry.clone(), duplicate_entry.clone()],
        )
        .await
        .expect_err("a batch must not accept duplicate entry IDs");
    assert!(duplicate_input_error.to_string().contains("more than once"));
    let duplicate_preview = ctx
        .app
        .preview_restore_recycled_items(&manager, vec![duplicate_entry.clone()])
        .await
        .expect("preview duplicate entry");

    let (first_duplicate, second_duplicate) = tokio::join!(
        ctx.app.start_restore_recycled_items_job(
            &manager,
            vec![duplicate_entry.clone()],
            scryer_application::RecycleRestoreConflictPolicy::KeepBoth,
            &duplicate_preview.fingerprint,
            false,
        ),
        ctx.app.start_restore_recycled_items_job(
            &manager,
            vec![duplicate_entry.clone()],
            scryer_application::RecycleRestoreConflictPolicy::KeepBoth,
            &duplicate_preview.fingerprint,
            false,
        ),
    );
    assert!(
        first_duplicate.is_ok() ^ second_duplicate.is_ok(),
        "exactly one duplicate request should be accepted"
    );
    let duplicate_run = first_duplicate
        .or(second_duplicate)
        .expect("one duplicate request should be accepted");

    let first_preview = ctx
        .app
        .preview_restore_recycled_items(&manager, vec![first_entry.clone()])
        .await
        .expect("preview first independent entry");
    let second_preview = ctx
        .app
        .preview_restore_recycled_items(&manager, vec![second_entry.clone()])
        .await
        .expect("preview second independent entry");
    let (first, second) = tokio::join!(
        ctx.app.start_restore_recycled_items_job(
            &manager,
            vec![first_entry],
            scryer_application::RecycleRestoreConflictPolicy::KeepBoth,
            &first_preview.fingerprint,
            false,
        ),
        ctx.app.start_restore_recycled_items_job(
            &manager,
            vec![second_entry],
            scryer_application::RecycleRestoreConflictPolicy::KeepBoth,
            &second_preview.fingerprint,
            false,
        ),
    );
    let first = first.expect("first independent entry should be accepted");
    let second = second.expect("second independent entry should be accepted");

    assert_eq!(
        wait_for_terminal_job(
            &ctx,
            &manager,
            JobKey::RecycleBinRestore,
            &duplicate_run.job_run.id,
        )
        .await
        .status,
        JobRunStatus::Completed
    );
    assert_eq!(
        wait_for_terminal_job(&ctx, &manager, JobKey::RecycleBinRestore, &first.job_run.id)
            .await
            .status,
        JobRunStatus::Completed
    );
    assert_eq!(
        wait_for_terminal_job(
            &ctx,
            &manager,
            JobKey::RecycleBinRestore,
            &second.job_run.id
        )
        .await
        .status,
        JobRunStatus::Completed
    );
}

/// A media file plus an unrelated neighbour in the same folder, both under
/// `root`, with distinct content so a mix-up is visible.
fn seed_media_with_neighbour(root: &Path, name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let folder = root.join(format!("{name} (2001)"));
    std::fs::create_dir_all(&folder).expect("create title folder");
    let media = folder.join(format!("{name}.mkv"));
    let neighbour = folder.join(format!("{name}.nfo"));
    std::fs::write(&media, format!("{name} media")).expect("write media file");
    std::fs::write(&neighbour, format!("{name} neighbour")).expect("write neighbour file");
    (media, neighbour)
}

fn removal_manifest(source: &Path) -> RecycleManifest {
    RecycleManifest {
        schema: None,
        entry_id: None,
        source_operation_id: None,
        recycled_at: Utc::now().to_rfc3339(),
        original_path: source.to_string_lossy().to_string(),
        original_file_id: None,
        size_bytes: 0,
        title_id: None,
        media_root: None,
        reason: "file_deleted".to_string(),
        status: None,
        replacement_file_id: None,
        replacement_path: None,
        episode_ids: None,
        media_row: None,
        link_target: None,
        swap: None,
    }
}

/// Recycle `name`'s media file out of `root` through the bin the settings
/// resolve for that root, and check what landed in the bin.
async fn recycle_from_root_and_expect_success(ctx: &TestContext, root: &Path, name: &str) {
    let (media, neighbour) = seed_media_with_neighbour(root, name);
    let config = ctx
        .app
        .recycle_bin_config_for_media_root(Some(root.to_string_lossy().as_ref()))
        .await;
    assert_eq!(config.validation_error, None);
    assert_eq!(config.source_roots, vec![root.to_path_buf()]);

    let result = recycle_file(
        &config,
        &media,
        removal_manifest(&media),
        scryer_domain::VerificationDepth::Quick,
    )
    .await
    .expect("recycle should succeed")
    .expect("file should be recycled");

    assert!(!media.exists(), "the recycled file leaves its folder");
    assert!(result.recycled_path.starts_with(&config.base_path));
    assert_eq!(
        std::fs::read_to_string(&result.recycled_path).expect("read recycled file"),
        format!("{name} media")
    );
    assert_eq!(
        std::fs::read_to_string(&neighbour).expect("read neighbour"),
        format!("{name} neighbour")
    );
}

#[tokio::test]
async fn custom_recycle_bin_inside_another_library_root_refuses_and_keeps_the_file() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let temp = tempfile::tempdir().expect("fixture tempdir");
    let root_a = temp.path().join("library-a");
    let root_b = temp.path().join("library-b");
    std::fs::create_dir_all(&root_a).expect("create root a");
    std::fs::create_dir_all(&root_b).expect("create root b");
    seed_library(&ctx, "Movies A", &root_a).await;
    seed_library(&ctx, "Movies B", &root_b).await;
    // Stored directly: the bin sits inside a root of a library other than the
    // one the file is removed from, the shape a later library root creates.
    let bin = root_b.join("shared-bin");
    set_custom_recycle_bin_path(&ctx, &bin).await;

    for (root, name) in [
        (&root_a, "Synthetic Feature A"),
        (&root_b, "Synthetic Feature B"),
    ] {
        let (media, neighbour) = seed_media_with_neighbour(root, name);
        let config = ctx
            .app
            .recycle_bin_config_for_media_root(Some(root.to_string_lossy().as_ref()))
            .await;
        let validation_error = config
            .validation_error
            .clone()
            .expect("a bin inside a library root is refused");
        assert!(
            validation_error.contains(&*root_b.to_string_lossy()),
            "the refusal names the root the bin sits in: {validation_error}"
        );
        assert!(!config.cleanup_enabled);
        assert_eq!(
            config.source_roots,
            vec![root.clone()],
            "the source root stays the one the file is removed from"
        );

        let error = recycle_file(
            &config,
            &media,
            removal_manifest(&media),
            scryer_domain::VerificationDepth::Quick,
        )
        .await
        .expect_err("recycling into a bin inside a library root is refused");
        assert!(
            error.to_string().contains("recycle bin path is unsafe"),
            "unexpected error: {error}"
        );
        assert_eq!(
            std::fs::read_to_string(&media).expect("the refused file stays in place"),
            format!("{name} media")
        );
        assert_eq!(
            std::fs::read_to_string(&neighbour).expect("read neighbour"),
            format!("{name} neighbour")
        );
    }
    assert!(!bin.exists(), "a refused recycle creates no bin");
}

#[tokio::test]
async fn custom_recycle_bin_outside_every_library_root_recycles_from_each_library() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let temp = tempfile::tempdir().expect("fixture tempdir");
    let root_a = temp.path().join("library-a");
    let root_b = temp.path().join("library-b");
    std::fs::create_dir_all(&root_a).expect("create root a");
    std::fs::create_dir_all(&root_b).expect("create root b");
    seed_library(&ctx, "Movies A", &root_a).await;
    seed_library(&ctx, "Movies B", &root_b).await;
    set_custom_recycle_bin_path(&ctx, &temp.path().join("outside-bin")).await;

    recycle_from_root_and_expect_success(&ctx, &root_a, "Synthetic Feature A").await;
    recycle_from_root_and_expect_success(&ctx, &root_b, "Synthetic Feature B").await;
}

#[tokio::test]
async fn default_recycle_bins_recycle_from_each_library_into_their_own_root() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let temp = tempfile::tempdir().expect("fixture tempdir");
    let root_a = temp.path().join("library-a");
    let root_b = temp.path().join("library-b");
    std::fs::create_dir_all(&root_a).expect("create root a");
    std::fs::create_dir_all(&root_b).expect("create root b");
    seed_library(&ctx, "Movies A", &root_a).await;
    seed_library(&ctx, "Movies B", &root_b).await;

    for (root, name) in [
        (&root_a, "Synthetic Feature A"),
        (&root_b, "Synthetic Feature B"),
    ] {
        let config = ctx
            .app
            .recycle_bin_config_for_media_root(Some(root.to_string_lossy().as_ref()))
            .await;
        assert_eq!(config.base_path, root.join(".scryer-recycle"));
        recycle_from_root_and_expect_success(&ctx, root, name).await;
    }
}

fn layout_fixture_episode(
    id: &str,
    title_id: &str,
    season: &str,
    number: &str,
) -> scryer_domain::Episode {
    scryer_domain::Episode {
        layout: None,
        id: id.to_string(),
        title_id: title_id.to_string(),
        collection_id: None,
        episode_type: scryer_domain::EpisodeType::Standard,
        episode_number: Some(number.to_string()),
        season_number: Some(season.to_string()),
        episode_label: None,
        title: Some(format!("Fixture Episode {number}")),
        air_date: None,
        duration_seconds: None,
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: None,
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: None,
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    }
}

/// A recycled episode file of a Community title whose episode is laid out in
/// season 2, so its restore destination differs from its original path.
struct LaidOutRecycleEntry {
    ctx: TestContext,
    _root: tempfile::TempDir,
    title_id: String,
    entry_id: String,
    entry_dir: std::path::PathBuf,
    original_path: std::path::PathBuf,
    destination: std::path::PathBuf,
    /// The episodes the recycle entry recorded.
    episode_ids: Vec<String>,
    manager: User,
}

/// A recycled `S01E13` file whose episode the layout places at `S02E01`.
async fn laid_out_recycle_entry(name: &str) -> LaidOutRecycleEntry {
    laid_out_recycle_entry_with(
        name,
        &[("13", 2, 1)],
        "Lantern.Harbor.S01E13.1080p.WEB-DL.mkv",
        &format!("{name} Title - S02E01 (1) - Fixture Episode 13 - 1080p.mkv"),
    )
    .await
}

/// A recycled season 1 file of the episodes `layouts` names, each as
/// (official episode, layout season, layout episode), all in one layout
/// season. `destination_name` is the name the restore is expected to give it.
async fn laid_out_recycle_entry_with(
    name: &str,
    layouts: &[(&str, i32, i32)],
    file_name: &str,
    destination_name: &str,
) -> LaidOutRecycleEntry {
    laid_out_recycle_entry_recording(name, layouts, layouts.len(), file_name, destination_name)
        .await
}

/// As [`laid_out_recycle_entry_with`], with only the first `recorded`
/// episodes recorded by the entry; the rest exist in the catalog only. Layout
/// seasons follow the first episode's.
async fn laid_out_recycle_entry_recording(
    name: &str,
    layouts: &[(&str, i32, i32)],
    recorded: usize,
    file_name: &str,
    destination_name: &str,
) -> LaidOutRecycleEntry {
    laid_out_recycle_entry_of_row(name, layouts, recorded, file_name, destination_name, None).await
}

/// As [`laid_out_recycle_entry_recording`], with `media_row` as the entry's
/// recorded media row.
async fn laid_out_recycle_entry_of_row(
    name: &str,
    layouts: &[(&str, i32, i32)],
    recorded: usize,
    file_name: &str,
    destination_name: &str,
    media_row: Option<RecycledMediaRowSnapshot>,
) -> LaidOutRecycleEntry {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root = tempfile::tempdir().expect("library root");
    let title_dir = root.path().join("Lantern Harbor (2031)");
    let official_season = title_dir.join("Season 01");
    std::fs::create_dir_all(&official_season).expect("create official season folder");
    let library = seed_library_with_facet(&ctx, name, root.path(), MediaFacet::Anime).await;
    let title_id = format!("title-{name}");
    seed_title_with_facet(
        &ctx,
        &title_id,
        &library,
        Some(title_dir.to_string_lossy().to_string()),
        MediaFacet::Anime,
    )
    .await;
    TitleRepository::update_metadata(
        &ctx.titles,
        &title_id,
        None,
        None,
        Some(
            scryer_domain::TitleSettings::from_tag_bag(&[
                "scryer:library-numbering:community".to_string()
            ])
            .into(),
        ),
        None,
    )
    .await
    .expect("set community numbering");

    let layout_season = layouts[0].1;
    let mut frozen = Vec::<scryer_domain::LayoutSeasonAssignment>::new();
    for (_, season, _) in layouts {
        if frozen
            .iter()
            .all(|assignment| assignment.season_number != *season)
        {
            frozen.push(scryer_domain::LayoutSeasonAssignment {
                entry_key: format!("anidb:7300{season}"),
                season_number: *season,
                anidb_id: Some(73_000 + i64::from(*season)),
                ..Default::default()
            });
        }
    }
    let mut episode_ids = Vec::new();
    let mut writes = Vec::new();
    for (official, season, number) in layouts {
        let episode =
            layout_fixture_episode(&format!("{name}-s01e{official}"), &title_id, "1", official);
        ShowRepository::create_episode(&ctx.shows, episode.clone())
            .await
            .expect("create episode");
        writes.push(scryer_application::EpisodeLayoutWrite {
            episode_id: episode.id.clone(),
            layout: Some(scryer_domain::EpisodeLayout {
                season_number: *season,
                episode_number: *number,
                season_name: None,
            }),
            entry_key: Some(format!("anidb:7300{season}")),
        });
        episode_ids.push(episode.id);
    }
    ShowRepository::apply_episode_layouts(
        &ctx.shows,
        &title_id,
        "community",
        &[],
        &frozen,
        &writes,
    )
    .await
    .expect("lay the episodes out");
    episode_ids.truncate(recorded);

    let original_path = official_season.join(file_name);
    std::fs::write(&original_path, b"laid out episode").expect("write episode file");
    let recycle_result = recycle_file(
        &RecycleBinConfig {
            enabled: true,
            base_path: root.path().join(".scryer-recycle"),
            retention_days: 7,
            cleanup_enabled: true,
            validation_error: None,
            source_roots: vec![root.path().to_path_buf()],
        },
        &original_path,
        RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: Utc::now().to_rfc3339(),
            original_path: original_path.to_string_lossy().to_string(),
            original_file_id: None,
            size_bytes: 16,
            title_id: Some(title_id.clone()),
            media_root: None,
            reason: "user_deleted".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: Some(episode_ids.clone()),
            media_row,
            link_target: None,
            swap: None,
        },
        scryer_domain::VerificationDepth::Quick,
    )
    .await
    .expect("recycle episode file")
    .expect("file should be recycled");

    let manager = persisted_manage_titles_actor(
        &ctx,
        &format!("{name}-manager"),
        std::slice::from_ref(&library.id),
    )
    .await;
    let entry_dir = root
        .path()
        .join(".scryer-recycle")
        .join(&recycle_result.entry_id);
    LaidOutRecycleEntry {
        ctx,
        title_id,
        entry_id: recycle_result.entry_id,
        entry_dir,
        original_path,
        destination: title_dir
            .join(format!("Season {layout_season}"))
            .join(destination_name),
        episode_ids,
        manager,
        _root: root,
    }
}

impl LaidOutRecycleEntry {
    /// Put a tracked file of the same title at the layout destination.
    async fn seed_incumbent(&self) -> String {
        std::fs::create_dir_all(self.destination.parent().expect("season folder"))
            .expect("create layout season folder");
        std::fs::write(&self.destination, b"incumbent at layout path").expect("write incumbent");
        self.ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: self.title_id.clone(),
                file_path: self.destination.to_string_lossy().to_string(),
                size_bytes: 24,
                role: MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("insert incumbent media file")
    }

    async fn preview(&self) -> scryer_application::RecycleRestorePreview {
        self.ctx
            .app
            .preview_restore_recycled_items(&self.manager, vec![self.entry_id.clone()])
            .await
            .expect("preview restore")
    }

    async fn replace(&self, fingerprint: &str) -> Result<JobRunStatus, AppError> {
        let accepted = self
            .ctx
            .app
            .start_restore_recycled_items_job(
                &self.manager,
                vec![self.entry_id.clone()],
                scryer_application::RecycleRestoreConflictPolicy::ReplaceExisting,
                fingerprint,
                false,
            )
            .await?;
        Ok(wait_for_terminal_job(
            &self.ctx,
            &self.manager,
            JobKey::RecycleBinRestore,
            &accepted.job_run.id,
        )
        .await
        .status)
    }

    async fn keep_both(&self, fingerprint: &str) -> JobRunStatus {
        let accepted = self
            .ctx
            .app
            .start_restore_recycled_items_job(
                &self.manager,
                vec![self.entry_id.clone()],
                scryer_application::RecycleRestoreConflictPolicy::KeepBoth,
                fingerprint,
                false,
            )
            .await
            .expect("keep-both restore is accepted");
        wait_for_terminal_job(
            &self.ctx,
            &self.manager,
            JobKey::RecycleBinRestore,
            &accepted.job_run.id,
        )
        .await
        .status
    }

    /// The episodes the file tracked at `path` is linked to, sorted.
    async fn linked_episodes(&self, path: &Path) -> Vec<String> {
        let row = self
            .ctx
            .media_files
            .get_media_file_by_path(&path.to_string_lossy())
            .await
            .expect("load restored row")
            .expect("the restored file is tracked");
        assert_eq!(row.title_id, self.title_id);
        let mut linked = self
            .ctx
            .media_files
            .score_evaluation_episode_ids(&row)
            .await
            .expect("load episode links");
        linked.sort();
        linked
    }

    fn recorded_episodes(&self) -> Vec<String> {
        let mut recorded = self.episode_ids.clone();
        recorded.sort();
        recorded
    }

    async fn displaced_entries(&self) -> Vec<scryer_application::RecycledItem> {
        self.ctx
            .app
            .list_recycled_items(&self.manager, None)
            .await
            .expect("list recycled items")
            .into_iter()
            .filter(|item| item.id != self.entry_id)
            .collect()
    }
}

#[tokio::test]
async fn a_laid_out_episode_restores_into_its_layout_season_folder() {
    let fixture = laid_out_recycle_entry("layout-restore").await;
    let preview = fixture.preview().await;
    assert_eq!(
        preview.items[0].destination_path,
        fixture.destination.to_string_lossy()
    );
    assert_eq!(
        preview.items[0].original_path,
        fixture.original_path.to_string_lossy()
    );
    assert!(!preview.items[0].destination_occupied);

    let status = fixture
        .replace(&preview.fingerprint)
        .await
        .expect("replace-existing restores to the layout destination");
    assert_eq!(status, JobRunStatus::Completed);
    assert_eq!(
        std::fs::read(&fixture.destination).expect("restored into the layout season"),
        b"laid out episode"
    );
    assert!(
        !fixture.original_path.exists(),
        "the official season folder gets nothing back"
    );
    assert!(
        fixture.displaced_entries().await.is_empty(),
        "nothing was at the destination, so nothing is recycled"
    );
    assert_eq!(
        fixture.linked_episodes(&fixture.destination).await,
        fixture.recorded_episodes(),
        "the renamed file is linked to the episode its entry recorded"
    );
}

#[tokio::test]
async fn a_restore_whose_layout_keeps_the_official_numbers_keeps_its_name() {
    let file_name = "Lantern.Harbor.S01E13.1080p.WEB-DL.mkv";
    let fixture = laid_out_recycle_entry_with(
        "layout-same-numbers",
        &[("13", 1, 13)],
        file_name,
        file_name,
    )
    .await;
    let preview = fixture.preview().await;
    assert_eq!(
        preview.items[0].destination_path,
        fixture.destination.to_string_lossy()
    );
    assert_eq!(
        fixture.keep_both(&preview.fingerprint).await,
        JobRunStatus::Completed
    );
    assert_eq!(
        std::fs::read(&fixture.destination).expect("restored under its own name"),
        b"laid out episode"
    );
    assert_eq!(
        fixture.linked_episodes(&fixture.destination).await,
        fixture.recorded_episodes()
    );
    assert!(!fixture.entry_dir.exists());
}

#[tokio::test]
async fn a_multi_episode_file_is_renamed_for_and_linked_to_every_recorded_episode() {
    let fixture = laid_out_recycle_entry_with(
        "layout-multi",
        &[("13", 2, 1), ("14", 2, 2)],
        "Lantern.Harbor.S01E13E14.1080p.WEB-DL.mkv",
        "layout-multi Title - S02E01-02 (01-02) - Fixture Episode 13 + Fixture Episode 14 - 1080p.mkv",
    )
    .await;
    let preview = fixture.preview().await;
    assert_eq!(
        preview.items[0].destination_path,
        fixture.destination.to_string_lossy()
    );
    assert_eq!(
        fixture.keep_both(&preview.fingerprint).await,
        JobRunStatus::Completed
    );
    assert_eq!(
        std::fs::read(&fixture.destination).expect("restored under the layout name"),
        b"laid out episode"
    );
    assert_eq!(fixture.episode_ids.len(), 2);
    assert_eq!(
        fixture.linked_episodes(&fixture.destination).await,
        fixture.recorded_episodes(),
        "both recorded episodes stay linked"
    );
}

#[tokio::test]
async fn keep_both_at_an_occupied_layout_name_keeps_the_incumbent_and_restores_beside_it() {
    let fixture = laid_out_recycle_entry("layout-keep-both").await;
    fixture.seed_incumbent().await;
    let preview = fixture.preview().await;
    assert!(preview.items[0].destination_occupied);

    assert_eq!(
        fixture.keep_both(&preview.fingerprint).await,
        JobRunStatus::Completed
    );
    assert_eq!(
        std::fs::read(&fixture.destination).expect("read incumbent"),
        b"incumbent at layout path",
        "the file at the layout name is never overwritten"
    );
    let season = fixture.destination.parent().expect("season folder");
    let restored = std::fs::read_dir(season)
        .expect("list season folder")
        .map(|entry| entry.expect("season entry").path())
        .filter(|path| path != &fixture.destination)
        .collect::<Vec<_>>();
    assert_eq!(restored.len(), 1, "{restored:?}");
    assert_eq!(
        std::fs::read(&restored[0]).expect("read restored file"),
        b"laid out episode"
    );
    assert!(fixture.displaced_entries().await.is_empty());
}

#[tokio::test]
async fn replace_at_a_layout_destination_recycles_the_incumbent_and_restores_there() {
    let fixture = laid_out_recycle_entry("layout-replace").await;
    let incumbent_id = fixture.seed_incumbent().await;
    let season_two = fixture.destination.parent().expect("season folder");
    let unrelated = season_two.join("Lantern.Harbor.S02E02.1080p.WEB-DL.mkv");
    std::fs::write(&unrelated, b"unrelated season file").expect("write unrelated file");
    std::fs::write(&fixture.original_path, b"file at the original path")
        .expect("write file at the original path");

    let preview = fixture.preview().await;
    assert!(preview.items[0].destination_occupied);
    let status = fixture
        .replace(&preview.fingerprint)
        .await
        .expect("replace-existing at the layout destination is accepted");
    assert_eq!(status, JobRunStatus::Completed);

    assert_eq!(
        std::fs::read(&fixture.destination).expect("read restored file"),
        b"laid out episode"
    );
    assert_eq!(
        std::fs::read(&unrelated).expect("read unrelated file"),
        b"unrelated season file"
    );
    assert_eq!(
        std::fs::read(&fixture.original_path).expect("read file at the original path"),
        b"file at the original path"
    );

    let displaced = fixture.displaced_entries().await;
    assert_eq!(displaced.len(), 1, "only the incumbent is recycled");
    assert_eq!(displaced[0].reason, "restore_replaced");
    assert_eq!(
        displaced[0].original_path,
        fixture.destination.to_string_lossy()
    );
    let displaced_file = fixture
        .entry_dir
        .parent()
        .expect("recycle root")
        .join(&displaced[0].id)
        .join(
            fixture
                .destination
                .file_name()
                .expect("destination file name"),
        );
    assert_eq!(
        std::fs::read(displaced_file).expect("read recycled incumbent"),
        b"incumbent at layout path"
    );
    let tracked = fixture
        .ctx
        .media_files
        .get_media_file_by_path(&fixture.destination.to_string_lossy())
        .await
        .expect("load destination row");
    assert!(
        tracked.is_none_or(|file| file.id != incumbent_id),
        "the incumbent's record leaves with its file"
    );
}

#[tokio::test]
async fn replace_at_a_layout_destination_refuses_a_destination_changed_after_preview() {
    let fixture = laid_out_recycle_entry("layout-replace-stale").await;
    let preview = fixture.preview().await;
    assert!(!preview.items[0].destination_occupied);
    fixture.seed_incumbent().await;

    let refused = fixture
        .replace(&preview.fingerprint)
        .await
        .expect_err("a destination filled after preview is refused");
    assert_eq!(
        refused.validation_reason(),
        Some(scryer_application::JobsReason::RecycleRestorePreviewStale.code())
    );
    assert_eq!(
        std::fs::read(&fixture.destination).expect("read untouched incumbent"),
        b"incumbent at layout path"
    );
    assert!(
        fixture.entry_dir.exists(),
        "a refused restore keeps its recycle entry"
    );
    assert!(fixture.displaced_entries().await.is_empty());
}

#[tokio::test]
async fn replace_at_a_layout_destination_that_fails_after_recycling_puts_the_incumbent_back() {
    let fixture = laid_out_recycle_entry("layout-replace-fails").await;
    let incumbent_id = fixture.seed_incumbent().await;
    assert!(
        incumbent_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-'),
        "unexpected media file id {incumbent_id}"
    );
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "CREATE TRIGGER reject_incumbent_record_delete BEFORE DELETE ON media_files WHEN OLD.id = '{incumbent_id}' BEGIN SELECT RAISE(ABORT, 'fixture record delete failure'); END"
    )))
    .execute(fixture.ctx.db.pool())
    .await
    .expect("install record delete failure");

    let preview = fixture.preview().await;
    let status = fixture
        .replace(&preview.fingerprint)
        .await
        .expect("replace-existing is accepted");
    assert_eq!(status, JobRunStatus::Failed);

    assert_eq!(
        std::fs::read(&fixture.destination).expect("read incumbent"),
        b"incumbent at layout path",
        "the incumbent is back at its path"
    );
    let tracked = fixture
        .ctx
        .media_files
        .get_media_file_by_path(&fixture.destination.to_string_lossy())
        .await
        .expect("load destination row")
        .expect("the incumbent keeps its record");
    assert_eq!(tracked.id, incumbent_id);
    assert!(
        fixture.displaced_entries().await.is_empty(),
        "the incumbent's temporary recycle entry is gone once it is back"
    );
    assert!(
        fixture.entry_dir.exists(),
        "the failed restore keeps its own recycle entry"
    );
    assert!(!fixture.original_path.exists());
}

/// A movie title with one tracked file and its `.nfo`, plus an untracked
/// sibling in the same folder and a second title's file, none of which a
/// single-file delete may touch.
struct SingleFileDeleteFixture {
    _root: tempfile::TempDir,
    #[cfg(unix)]
    root: std::path::PathBuf,
    library: Library,
    manager: User,
    title_id: String,
    title_dir: std::path::PathBuf,
    file_id: String,
    file_path: std::path::PathBuf,
    nfo_path: std::path::PathBuf,
    sibling_path: std::path::PathBuf,
    other_title_path: std::path::PathBuf,
}

async fn single_file_delete_fixture(ctx: &TestContext, name: &str) -> SingleFileDeleteFixture {
    seed_recycle_bin_setting_definition(ctx).await;
    let root_dir = tempfile::tempdir().expect("library root");
    let root = root_dir.path().to_path_buf();
    let title_dir = root.join("Quiet Harbour (2031)");
    let other_dir = root.join("Paper Lantern (2029)");
    std::fs::create_dir(&title_dir).expect("create title folder");
    std::fs::create_dir(&other_dir).expect("create other title folder");
    let library = seed_library(ctx, name, &root).await;
    let title_id = format!("title-{name}");
    let other_title_id = format!("title-{name}-other");
    seed_title_with_folder_path(
        ctx,
        &title_id,
        &library,
        Some(title_dir.to_string_lossy().to_string()),
    )
    .await;
    seed_title_with_folder_path(
        ctx,
        &other_title_id,
        &library,
        Some(other_dir.to_string_lossy().to_string()),
    )
    .await;

    let file_path = title_dir.join("Quiet.Harbour.2031.1080p.WEB-DL.mkv");
    let nfo_path = title_dir.join("Quiet.Harbour.2031.1080p.WEB-DL.nfo");
    let sibling_path = title_dir.join("Quiet.Harbour.2031.Extras.mkv");
    let other_title_path = other_dir.join("Paper.Lantern.2029.720p.WEB-DL.mkv");
    std::fs::write(&file_path, b"quiet harbour media").expect("write media file");
    std::fs::write(&nfo_path, b"<movie/>").expect("write nfo");
    std::fs::write(&sibling_path, b"sibling").expect("write sibling");
    std::fs::write(&other_title_path, b"paper lantern media").expect("write other title file");
    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title_id.clone(),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes: 19,
            role: MediaFileRole::Primary,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file");
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: other_title_id,
            file_path: other_title_path.to_string_lossy().to_string(),
            size_bytes: 19,
            role: MediaFileRole::Primary,
            quality_label: Some("720p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert other title media file");
    let manager = persisted_manage_titles_actor(
        ctx,
        &format!("{name}-manager"),
        std::slice::from_ref(&library.id),
    )
    .await;
    SingleFileDeleteFixture {
        _root: root_dir,
        #[cfg(unix)]
        root,
        library,
        manager,
        title_id,
        title_dir,
        file_id,
        file_path,
        nfo_path,
        sibling_path,
        other_title_path,
    }
}

impl SingleFileDeleteFixture {
    async fn confirmation(
        &self,
        ctx: &TestContext,
    ) -> scryer_application::DeleteExecutionConfirmation {
        let preview = ctx
            .app
            .preview_delete_single_media_file(&self.manager, &self.file_id, None)
            .await
            .expect("preview single file delete");
        scryer_application::DeleteExecutionConfirmation {
            preview_fingerprint: preview.fingerprint,
            typed_confirmation: None,
        }
    }

    async fn dispose(
        &self,
        ctx: &TestContext,
        confirmation: scryer_application::DeleteExecutionConfirmation,
        disposal: scryer_application::MediaFileDisposal,
    ) -> Result<scryer_application::JobRun, AppError> {
        let accepted = ctx
            .app
            .start_dispose_media_file_job(
                &self.manager,
                &self.file_id,
                confirmation,
                None,
                disposal,
                None,
            )
            .await?;
        Ok(wait_for_terminal_job(
            ctx,
            &self.manager,
            JobKey::MediaFileDeletion,
            &accepted.job_run.id,
        )
        .await)
    }

    async fn remove_only(&self, ctx: &TestContext) -> Result<scryer_application::JobRun, AppError> {
        let accepted = ctx
            .app
            .start_remove_media_file_only_job(&self.manager, &self.file_id)
            .await?;
        Ok(wait_for_terminal_job(
            ctx,
            &self.manager,
            JobKey::MediaFileDeletion,
            &accepted.job_run.id,
        )
        .await)
    }

    /// Replace the media file with a library link naming `target`.
    #[cfg(unix)]
    fn link_media_to(&self, target: &Path) {
        std::fs::remove_file(&self.file_path).expect("replace the file with a link");
        std::os::unix::fs::symlink(target, &self.file_path).expect("create library link");
    }

    /// A recorded subtitle beside the media file.
    async fn seed_recorded_subtitle(&self, ctx: &TestContext) -> std::path::PathBuf {
        use scryer_application::SubtitleDownloadRepository;
        let path = self
            .title_dir
            .join("Quiet.Harbour.2031.1080p.WEB-DL.en.srt");
        std::fs::write(&path, b"1\n00:00:01,000 --> 00:00:02,000\nhello\n").expect("write srt");
        ctx.library_state
            .subtitle_downloads
            .insert(&scryer_domain::SubtitleDownload {
                id: format!("subtitle-{}", self.file_id),
                media_file_id: self.file_id.clone(),
                title_id: self.title_id.clone(),
                episode_id: None,
                source_kind: scryer_domain::ExternalSubtitleSourceKind::Downloaded,
                language: "eng".to_string(),
                provider: Some("synthetic-provider".to_string()),
                provider_file_id: Some("synthetic-file-1".to_string()),
                file_path: path.to_string_lossy().to_string(),
                score: Some(90),
                hearing_impaired: false,
                forced: false,
                ai_translated: false,
                machine_translated: false,
                uploader: None,
                release_info: None,
                synced: true,
                downloaded_at: "2031-01-01T00:00:00Z".to_string(),
            })
            .await
            .expect("record subtitle");
        path
    }

    /// Record a second media file for this title at `path`.
    async fn track_extra_file(&self, ctx: &TestContext, path: &Path) -> String {
        ctx.media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: self.title_id.clone(),
                file_path: path.to_string_lossy().to_string(),
                size_bytes: 5,
                role: MediaFileRole::Additional,
                quality_label: Some("1080p".to_string()),
                ..Default::default()
            })
            .await
            .expect("insert extra media file")
    }

    #[cfg(unix)]
    fn bin_links(&self) -> Vec<std::path::PathBuf> {
        symlinks_under(&self.root.join(".scryer-recycle"))
    }

    async fn row_exists(&self, ctx: &TestContext) -> bool {
        ctx.media_files
            .get_media_file_by_id(&self.file_id)
            .await
            .expect("load media row")
            .is_some()
    }

    fn assert_neighbours_untouched(&self) {
        assert_untouched_file(&self.sibling_path, b"sibling");
        assert_untouched_file(&self.other_title_path, b"paper lantern media");
    }
}

fn assert_untouched_file(path: &Path, content: &[u8]) {
    assert_eq!(
        std::fs::read(path).unwrap_or_else(|error| panic!("{} kept: {error}", path.display())),
        content,
        "{} is unchanged",
        path.display()
    );
}

/// A directory tree apart from the library standing in for a streaming
/// mount, holding one file a library link can name.
struct MountStandIn {
    _dir: tempfile::TempDir,
    target: std::path::PathBuf,
}

const MOUNT_BYTES: &[u8] = b"bytes on the mount";

fn mount_stand_in() -> MountStandIn {
    let dir = tempfile::tempdir().expect("mount stand-in");
    let folder = dir.path().join("Quiet Harbour (2031)");
    std::fs::create_dir(&folder).expect("create mount folder");
    let target = folder.join("Quiet.Harbour.2031.source.mkv");
    std::fs::write(&target, MOUNT_BYTES).expect("write mount file");
    MountStandIn { _dir: dir, target }
}

/// Run `delete` with `target` unreadable, so any read of it fails, then make
/// it readable again for the checks that follow.
#[cfg(unix)]
async fn with_unreadable<T>(target: &Path, delete: impl std::future::Future<Output = T>) -> T {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o000))
        .expect("make target unreadable");
    let result = delete.await;
    std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o644))
        .expect("make target readable again");
    result
}

/// Every symbolic link under `dir`, found without following any.
#[cfg(unix)]
fn symlinks_under(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&next) else {
            continue;
        };
        for entry in entries.flatten() {
            let kind = entry.file_type().expect("entry type");
            if kind.is_symlink() {
                found.push(entry.path());
            } else if kind.is_dir() {
                pending.push(entry.path());
            }
        }
    }
    found
}

#[tokio::test]
async fn single_file_recycle_moves_only_the_media_file_and_restore_brings_it_back() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "recycle-one").await;
    let preview = ctx
        .app
        .preview_delete_single_media_file(&fixture.manager, &fixture.file_id, None)
        .await
        .expect("preview");
    assert_eq!(preview.recycle_bin_enabled, Some(true));

    let run = fixture
        .dispose(
            &ctx,
            scryer_application::DeleteExecutionConfirmation {
                preview_fingerprint: preview.fingerprint,
                typed_confirmation: None,
            },
            scryer_application::MediaFileDisposal::Recycle,
        )
        .await
        .expect("recycle accepted");
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(
        !fixture.file_path.exists(),
        "the media file left the library"
    );
    assert!(!fixture.row_exists(&ctx).await, "the media row is removed");
    assert_untouched_file(&fixture.nfo_path, b"<movie/>");
    fixture.assert_neighbours_untouched();

    let items = ctx
        .app
        .list_recycled_items(&fixture.manager, None)
        .await
        .expect("list recycled items");
    assert_eq!(items.len(), 1, "one bin entry: {items:?}");
    assert_eq!(
        items[0].original_path,
        fixture.file_path.to_string_lossy().to_string()
    );
    assert_eq!(items[0].reason, "file_deleted");
    assert_eq!(items[0].library_id, fixture.library.id);

    let accepted = ctx
        .app
        .start_restore_recycled_item_job(&fixture.manager, &items[0].id, false)
        .await
        .expect("start restore");
    let restored = wait_for_terminal_job(
        &ctx,
        &fixture.manager,
        JobKey::RecycleBinRestore,
        &accepted.job_run.id,
    )
    .await;
    assert_eq!(restored.status, JobRunStatus::Completed, "{restored:?}");
    assert_untouched_file(&fixture.file_path, b"quiet harbour media");
    assert!(
        ctx.media_files
            .get_media_file_by_path(&fixture.file_path.to_string_lossy())
            .await
            .expect("load restored row")
            .is_some(),
        "restore tracks the file again"
    );
}

#[tokio::test]
async fn bulk_recycle_moves_only_the_chosen_files_and_restore_brings_each_back() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "recycle-chosen").await;
    let extra_path = fixture.title_dir.join("Quiet.Harbour.2031.extra.mkv");
    std::fs::write(&extra_path, b"extra").expect("write extra file");
    let extra_id = fixture.track_extra_file(&ctx, &extra_path).await;
    let kept_path = fixture.title_dir.join("Quiet.Harbour.2031.kept.mkv");
    std::fs::write(&kept_path, b"kept!").expect("write kept file");
    let kept_id = fixture.track_extra_file(&ctx, &kept_path).await;
    let chosen = vec![fixture.file_id.clone(), extra_id.clone()];

    let preview = ctx
        .app
        .preview_delete_media_files(&fixture.manager, &chosen)
        .await
        .expect("preview the chosen files");
    assert_eq!(preview.preview.recycle_bin_enabled, Some(true));
    assert!(
        preview.items.iter().all(|item| item.exclusion.is_none()),
        "{preview:?}"
    );
    let accepted = ctx
        .app
        .start_delete_media_files_job(
            &fixture.manager,
            &chosen,
            true,
            Some(scryer_application::DeleteExecutionConfirmation {
                preview_fingerprint: preview.preview.fingerprint,
                typed_confirmation: None,
            }),
            scryer_application::MediaFileDisposal::Recycle,
            None,
        )
        .await
        .expect("bulk recycle accepted");
    let run = wait_for_terminal_job(
        &ctx,
        &fixture.manager,
        JobKey::MediaFileDeletion,
        &accepted.job_run.id,
    )
    .await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(!fixture.file_path.exists());
    assert!(!extra_path.exists());
    assert!(!fixture.row_exists(&ctx).await);
    assert_untouched_file(&kept_path, b"kept!");
    assert!(
        ctx.media_files
            .get_media_file_by_id(&kept_id)
            .await
            .expect("load the kept row")
            .is_some()
    );
    assert_untouched_file(&fixture.nfo_path, b"<movie/>");
    fixture.assert_neighbours_untouched();

    let items = ctx
        .app
        .list_recycled_items(&fixture.manager, None)
        .await
        .expect("list recycled items");
    assert_eq!(items.len(), 2, "one bin entry a file: {items:?}");
    for item in items {
        let accepted = ctx
            .app
            .start_restore_recycled_item_job(&fixture.manager, &item.id, false)
            .await
            .expect("start restore");
        let restored = wait_for_terminal_job(
            &ctx,
            &fixture.manager,
            JobKey::RecycleBinRestore,
            &accepted.job_run.id,
        )
        .await;
        assert_eq!(restored.status, JobRunStatus::Completed, "{restored:?}");
    }
    assert_untouched_file(&fixture.file_path, b"quiet harbour media");
    assert_untouched_file(&extra_path, b"extra");
}

#[cfg(unix)]
#[tokio::test]
async fn single_file_recycle_moves_a_mount_link_as_a_link_and_restore_brings_it_back() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "recycle-link").await;
    let mount = mount_stand_in();
    fixture.link_media_to(&mount.target);

    // The preview and the recycle both run with the target unreadable: any
    // read of it would fail.
    let run = with_unreadable(&mount.target, async {
        let confirmation = fixture.confirmation(&ctx).await;
        fixture
            .dispose(
                &ctx,
                confirmation,
                scryer_application::MediaFileDisposal::Recycle,
            )
            .await
            .expect("recycle accepted")
    })
    .await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(
        std::fs::symlink_metadata(&fixture.file_path).is_err(),
        "the link left the library"
    );
    assert_untouched_file(&mount.target, MOUNT_BYTES);
    let links = fixture.bin_links();
    assert_eq!(links.len(), 1, "the bin holds the link: {links:?}");
    assert_eq!(
        std::fs::read_link(&links[0]).expect("read link"),
        mount.target
    );
    assert!(!fixture.row_exists(&ctx).await);
    assert_untouched_file(&fixture.nfo_path, b"<movie/>");
    fixture.assert_neighbours_untouched();

    let items = ctx
        .app
        .list_recycled_items(&fixture.manager, None)
        .await
        .expect("list recycled items");
    assert_eq!(items.len(), 1, "one bin entry: {items:?}");
    let accepted = ctx
        .app
        .start_restore_recycled_item_job(&fixture.manager, &items[0].id, false)
        .await
        .expect("start restore");
    let restored = wait_for_terminal_job(
        &ctx,
        &fixture.manager,
        JobKey::RecycleBinRestore,
        &accepted.job_run.id,
    )
    .await;
    assert_eq!(restored.status, JobRunStatus::Completed, "{restored:?}");
    assert_eq!(
        std::fs::read_link(&fixture.file_path).expect("the link is back"),
        mount.target
    );
    assert_untouched_file(&mount.target, MOUNT_BYTES);
}

#[cfg(unix)]
#[tokio::test]
async fn single_file_permanent_delete_removes_a_mount_link_and_leaves_its_target() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "permanent-link").await;
    let mount = mount_stand_in();
    fixture.link_media_to(&mount.target);

    let run = with_unreadable(&mount.target, async {
        let confirmation = fixture.confirmation(&ctx).await;
        fixture
            .dispose(
                &ctx,
                confirmation,
                scryer_application::MediaFileDisposal::Permanent,
            )
            .await
            .expect("permanent delete accepted")
    })
    .await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(
        std::fs::symlink_metadata(&fixture.file_path).is_err(),
        "the link is gone"
    );
    assert_untouched_file(&mount.target, MOUNT_BYTES);
    assert!(!fixture.row_exists(&ctx).await);
    assert!(fixture.bin_links().is_empty());
    fixture.assert_neighbours_untouched();
}

#[cfg(unix)]
#[tokio::test]
async fn single_file_delete_removes_a_dead_link_permanently_and_into_the_bin() {
    let ctx = TestContext::new().await;
    let gone = tempfile::tempdir().expect("vanished mount");
    let missing = gone.path().join("Quiet.Harbour.2031.source.mkv");

    let permanent = single_file_delete_fixture(&ctx, "dead-link-permanent").await;
    permanent.link_media_to(&missing);
    let confirmation = permanent.confirmation(&ctx).await;
    let run = permanent
        .dispose(
            &ctx,
            confirmation,
            scryer_application::MediaFileDisposal::Permanent,
        )
        .await
        .expect("permanent delete accepted");
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(std::fs::symlink_metadata(&permanent.file_path).is_err());
    assert!(!permanent.row_exists(&ctx).await);
    permanent.assert_neighbours_untouched();

    let recycled = single_file_delete_fixture(&ctx, "dead-link-recycle").await;
    recycled.link_media_to(&missing);
    let confirmation = recycled.confirmation(&ctx).await;
    let run = recycled
        .dispose(
            &ctx,
            confirmation,
            scryer_application::MediaFileDisposal::Recycle,
        )
        .await
        .expect("recycle accepted");
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(std::fs::symlink_metadata(&recycled.file_path).is_err());
    let links = recycled.bin_links();
    assert_eq!(links.len(), 1, "the bin holds the dead link: {links:?}");
    assert_eq!(std::fs::read_link(&links[0]).expect("read link"), missing);
    assert!(!recycled.row_exists(&ctx).await);
    assert_untouched_file(&recycled.nfo_path, b"<movie/>");
    recycled.assert_neighbours_untouched();
    assert!(!missing.exists(), "nothing was created at the target");
}

/// The single-file preview, a confirmed delete and a file-only delete of
/// `file_id` are all refused as outside the title's folder, and `path` keeps
/// its bytes.
async fn assert_outside_title_folder_refused(
    ctx: &TestContext,
    fixture: &SingleFileDeleteFixture,
    file_id: &str,
    path: &Path,
    content: &[u8],
) {
    const OUTSIDE: &str = "LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER";
    let error = ctx
        .app
        .preview_delete_single_media_file(&fixture.manager, file_id, None)
        .await
        .expect_err("the preview is refused");
    assert_eq!(error.validation_reason(), Some(OUTSIDE));
    for disposal in [
        scryer_application::MediaFileDisposal::Permanent,
        scryer_application::MediaFileDisposal::Recycle,
    ] {
        let error = ctx
            .app
            .start_dispose_media_file_job(
                &fixture.manager,
                file_id,
                scryer_application::DeleteExecutionConfirmation {
                    preview_fingerprint: "0000|recycle-bin:on".to_string(),
                    typed_confirmation: None,
                },
                None,
                disposal,
                None,
            )
            .await
            .expect_err("the delete is refused");
        assert_eq!(error.validation_reason(), Some(OUTSIDE), "{disposal:?}");
    }
    let error = ctx
        .app
        .start_remove_media_file_only_job(&fixture.manager, file_id)
        .await
        .expect_err("the file-only delete is refused");
    assert_eq!(error.validation_reason(), Some(OUTSIDE));
    assert_untouched_file(path, content);
    assert!(
        ctx.media_files
            .get_media_file_by_id(file_id)
            .await
            .expect("load media row")
            .is_some()
    );
    fixture.assert_neighbours_untouched();
}

#[tokio::test]
async fn single_file_delete_still_refuses_a_recorded_path_outside_the_title_folder() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "outside-path").await;
    let mount = mount_stand_in();
    let file_id = fixture.track_extra_file(&ctx, &mount.target).await;
    assert_outside_title_folder_refused(&ctx, &fixture, &file_id, &mount.target, MOUNT_BYTES).await;
}

#[cfg(unix)]
#[tokio::test]
async fn single_file_delete_still_refuses_a_path_through_a_linked_folder_leading_outside() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "linked-folder").await;
    let mount = mount_stand_in();
    let linked_folder = fixture.title_dir.join("linked");
    std::os::unix::fs::symlink(mount.target.parent().expect("mount folder"), &linked_folder)
        .expect("link a folder to the mount");
    let through_link = linked_folder.join("Quiet.Harbour.2031.source.mkv");
    let file_id = fixture.track_extra_file(&ctx, &through_link).await;
    assert_outside_title_folder_refused(&ctx, &fixture, &file_id, &mount.target, MOUNT_BYTES).await;
    assert!(
        std::fs::symlink_metadata(&linked_folder)
            .expect("the folder link stays")
            .file_type()
            .is_symlink()
    );
}

#[tokio::test]
async fn file_only_delete_with_the_bin_on_recycles_only_the_media_file() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "file-only-on").await;
    let subtitle = fixture.seed_recorded_subtitle(&ctx).await;
    let subtitle_bytes = std::fs::read(&subtitle).expect("read srt");

    let run = fixture
        .remove_only(&ctx)
        .await
        .expect("file-only delete accepted");
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(
        !fixture.file_path.exists(),
        "the media file left the library"
    );
    assert!(!fixture.row_exists(&ctx).await, "the media row is removed");
    assert!(
        !ctx.titles
            .get_by_id(&fixture.title_id)
            .await
            .expect("read title")
            .expect("title stays")
            .monitored,
        "a file-only delete follows the setting, which stops monitoring by default"
    );
    assert_untouched_file(&fixture.nfo_path, b"<movie/>");
    assert_untouched_file(&subtitle, &subtitle_bytes);
    fixture.assert_neighbours_untouched();

    let items = ctx
        .app
        .list_recycled_items(&fixture.manager, None)
        .await
        .expect("list recycled items");
    assert_eq!(items.len(), 1, "one bin entry: {items:?}");
    assert_eq!(
        items[0].original_path,
        fixture.file_path.to_string_lossy().to_string()
    );
    let accepted = ctx
        .app
        .start_restore_recycled_item_job(&fixture.manager, &items[0].id, false)
        .await
        .expect("start restore");
    let restored = wait_for_terminal_job(
        &ctx,
        &fixture.manager,
        JobKey::RecycleBinRestore,
        &accepted.job_run.id,
    )
    .await;
    assert_eq!(restored.status, JobRunStatus::Completed, "{restored:?}");
    assert_untouched_file(&fixture.file_path, b"quiet harbour media");
}

#[tokio::test]
async fn file_only_delete_with_the_bin_off_removes_only_the_media_file() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "file-only-off").await;
    let subtitle = fixture.seed_recorded_subtitle(&ctx).await;
    let subtitle_bytes = std::fs::read(&subtitle).expect("read srt");
    ctx.app
        .update_recycle_bin_settings(&config_actor(), disabled_settings())
        .await
        .expect("turn the bin off");

    let run = fixture
        .remove_only(&ctx)
        .await
        .expect("file-only delete accepted");
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(!fixture.file_path.exists(), "the media file is gone");
    assert!(!fixture.row_exists(&ctx).await, "the media row is removed");
    assert_untouched_file(&fixture.nfo_path, b"<movie/>");
    assert_untouched_file(&subtitle, &subtitle_bytes);
    fixture.assert_neighbours_untouched();
    assert!(
        ctx.app
            .list_recycled_items(&fixture.manager, None)
            .await
            .expect("list recycled items")
            .is_empty(),
        "nothing goes to the bin while it is off"
    );
}

#[tokio::test]
async fn file_only_delete_of_a_file_already_gone_still_removes_the_row() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "file-only-gone").await;
    std::fs::remove_file(&fixture.file_path).expect("the file goes missing");

    let run = fixture
        .remove_only(&ctx)
        .await
        .expect("file-only delete accepted");
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(!fixture.row_exists(&ctx).await, "the media row is removed");
    assert_untouched_file(&fixture.nfo_path, b"<movie/>");
    fixture.assert_neighbours_untouched();
}

#[cfg(unix)]
#[tokio::test]
async fn file_only_delete_removes_a_mount_link_in_both_bin_states() {
    let ctx = TestContext::new().await;

    let recycled = single_file_delete_fixture(&ctx, "file-only-link-on").await;
    let mount = mount_stand_in();
    recycled.link_media_to(&mount.target);
    let run = with_unreadable(&mount.target, recycled.remove_only(&ctx))
        .await
        .expect("file-only delete accepted");
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(std::fs::symlink_metadata(&recycled.file_path).is_err());
    let links = recycled.bin_links();
    assert_eq!(links.len(), 1, "the bin holds the link: {links:?}");
    assert_eq!(
        std::fs::read_link(&links[0]).expect("read link"),
        mount.target
    );
    assert_untouched_file(&mount.target, MOUNT_BYTES);
    assert!(!recycled.row_exists(&ctx).await);
    assert_untouched_file(&recycled.nfo_path, b"<movie/>");
    recycled.assert_neighbours_untouched();

    ctx.app
        .update_recycle_bin_settings(&config_actor(), disabled_settings())
        .await
        .expect("turn the bin off");
    let removed = single_file_delete_fixture(&ctx, "file-only-link-off").await;
    let other_mount = mount_stand_in();
    removed.link_media_to(&other_mount.target);
    let run = with_unreadable(&other_mount.target, removed.remove_only(&ctx))
        .await
        .expect("file-only delete accepted");
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(std::fs::symlink_metadata(&removed.file_path).is_err());
    assert_untouched_file(&other_mount.target, MOUNT_BYTES);
    assert!(!removed.row_exists(&ctx).await);
    assert!(removed.bin_links().is_empty());
    assert_untouched_file(&removed.nfo_path, b"<movie/>");
    removed.assert_neighbours_untouched();
}

#[tokio::test]
async fn file_only_delete_is_refused_without_manage_titles_on_the_library() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "file-only-denied").await;
    let other_root = tempfile::tempdir().expect("other library root");
    let other_library = seed_library(&ctx, "file-only-denied-other", other_root.path()).await;
    let outsider = persisted_manage_titles_actor(
        &ctx,
        "file-only-denied-outsider",
        std::slice::from_ref(&other_library.id),
    )
    .await;

    let error = ctx
        .app
        .start_remove_media_file_only_job(&outsider, &fixture.file_id)
        .await
        .expect_err("a user without ManageTitles here is refused");
    assert_eq!(
        error.reason(),
        Some("AUTHORIZATION_LIBRARY_ACCESS_DENIED"),
        "{error:?}"
    );
    assert_untouched_file(&fixture.file_path, b"quiet harbour media");
    assert_untouched_file(&fixture.nfo_path, b"<movie/>");
    assert!(fixture.row_exists(&ctx).await);
    fixture.assert_neighbours_untouched();
}

#[tokio::test]
async fn file_only_delete_of_an_unknown_file_is_not_found() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "file-only-unknown").await;
    let error = ctx
        .app
        .start_remove_media_file_only_job(&fixture.manager, "no-such-media-file")
        .await
        .expect_err("an unknown file is refused");
    assert_eq!(error.reason(), Some("CATALOG_MEDIA_FILE_NOT_FOUND"));
    fixture.assert_neighbours_untouched();
    assert!(fixture.row_exists(&ctx).await);
}

#[tokio::test]
async fn single_file_permanent_delete_removes_the_file_and_its_nfo_with_the_bin_on() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "permanent-one").await;
    let confirmation = fixture.confirmation(&ctx).await;
    let run = fixture
        .dispose(
            &ctx,
            confirmation,
            scryer_application::MediaFileDisposal::Permanent,
        )
        .await
        .expect("permanent delete accepted");
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(!fixture.file_path.exists());
    assert!(!fixture.nfo_path.exists(), "the .nfo goes as it always has");
    assert!(!fixture.row_exists(&ctx).await);
    fixture.assert_neighbours_untouched();
    assert!(
        ctx.app
            .list_recycled_items(&fixture.manager, None)
            .await
            .expect("list recycled items")
            .is_empty(),
        "a permanent delete puts nothing in the bin"
    );
}

#[tokio::test]
async fn single_file_recycle_with_the_bin_off_is_refused_and_changes_nothing() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "recycle-off").await;
    ctx.app
        .update_recycle_bin_settings(&config_actor(), disabled_settings())
        .await
        .expect("turn the bin off");
    let preview = ctx
        .app
        .preview_delete_single_media_file(&fixture.manager, &fixture.file_id, None)
        .await
        .expect("preview");
    assert_eq!(preview.recycle_bin_enabled, Some(false));

    let error = fixture
        .dispose(
            &ctx,
            scryer_application::DeleteExecutionConfirmation {
                preview_fingerprint: preview.fingerprint,
                typed_confirmation: None,
            },
            scryer_application::MediaFileDisposal::Recycle,
        )
        .await
        .expect_err("a recycle with the bin off is refused");
    assert_eq!(
        error.validation_reason(),
        Some("DELETE_RECYCLE_BIN_DISABLED")
    );
    assert_untouched_file(&fixture.file_path, b"quiet harbour media");
    assert_untouched_file(&fixture.nfo_path, b"<movie/>");
    assert!(fixture.row_exists(&ctx).await);
    fixture.assert_neighbours_untouched();
}

#[tokio::test]
async fn single_file_delete_is_refused_when_the_bin_changed_after_the_preview() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "bin-toggled").await;
    let confirmation = fixture.confirmation(&ctx).await;
    ctx.app
        .update_recycle_bin_settings(&config_actor(), disabled_settings())
        .await
        .expect("turn the bin off");

    for disposal in [
        scryer_application::MediaFileDisposal::Recycle,
        scryer_application::MediaFileDisposal::Permanent,
    ] {
        let error = fixture
            .dispose(&ctx, confirmation.clone(), disposal)
            .await
            .expect_err("a confirmation made with the bin on is refused");
        assert_eq!(
            error.validation_reason(),
            Some("DELETE_RECYCLE_BIN_CHANGED"),
            "{disposal:?}"
        );
    }
    assert_untouched_file(&fixture.file_path, b"quiet harbour media");
    assert_untouched_file(&fixture.nfo_path, b"<movie/>");
    assert!(fixture.row_exists(&ctx).await);
    fixture.assert_neighbours_untouched();
}

#[tokio::test]
async fn graphql_delete_without_a_disposal_is_permanent() {
    let ctx = TestContext::new().await;
    let fixture = single_file_delete_fixture(&ctx, "graphql-omitted").await;
    let preview = gql(
        &ctx,
        r#"query($id: ID!) {
            deleteMediaFilePreview(fileId: $id) { fingerprint recycleBinEnabled }
        }"#,
        json!({ "id": fixture.file_id }),
    )
    .await;
    assert_no_errors(&preview);
    assert_eq!(
        preview["data"]["deleteMediaFilePreview"]["recycleBinEnabled"],
        json!(true)
    );
    let fingerprint = preview["data"]["deleteMediaFilePreview"]["fingerprint"]
        .as_str()
        .expect("fingerprint")
        .to_string();

    let body = gql(
        &ctx,
        r#"mutation($input: DeleteMediaFileInput!) {
            deleteMediaFile(input: $input) { jobRun { id } }
        }"#,
        json!({ "input": {
            "fileId": fixture.file_id,
            "deleteFromDisk": true,
            "previewFingerprint": fingerprint,
        } }),
    )
    .await;
    assert_no_errors(&body);
    let run_id = body["data"]["deleteMediaFile"]["jobRun"]["id"]
        .as_str()
        .expect("job id")
        .to_string();
    let admin = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default admin");
    let run = wait_for_terminal_job(&ctx, &admin, JobKey::MediaFileDeletion, &run_id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(!fixture.file_path.exists());
    assert!(!fixture.nfo_path.exists());
    fixture.assert_neighbours_untouched();
    assert!(
        ctx.app
            .list_recycled_items(&fixture.manager, None)
            .await
            .expect("list recycled items")
            .is_empty(),
        "an omitted disposal puts nothing in the bin"
    );
}

#[tokio::test]
async fn a_restore_that_cannot_be_renamed_keeps_its_name_and_its_recorded_episode() {
    // The old name's numbers are another episode's layout numbers, and the
    // template renders no name, so the file keeps its name in the layout
    // season and its link comes from the entry.
    let file_name = "Lantern.Harbor.S01E13.1080p.WEB-DL.mkv";
    let fixture = laid_out_recycle_entry_recording(
        "layout-no-name",
        &[("13", 2, 1), ("01", 1, 13)],
        1,
        file_name,
        file_name,
    )
    .await;
    fixture
        .ctx
        .settings_store
        .batch_ensure_setting_definitions(vec![SettingDefinitionSeed {
            category: "media".into(),
            scope: "system".into(),
            key_name: "rename.template.anime.global".into(),
            data_type: "string".into(),
            default_value_json: "\"{edition}\"".into(),
            is_sensitive: false,
            validation_json: None,
        }])
        .await
        .expect("seed a template that renders no name");

    let preview = fixture.preview().await;
    assert_eq!(
        preview.items[0].destination_path,
        fixture.destination.to_string_lossy()
    );
    assert_eq!(
        fixture.keep_both(&preview.fingerprint).await,
        JobRunStatus::Completed
    );
    assert_eq!(
        std::fs::read(&fixture.destination).expect("restored under its own name"),
        b"laid out episode"
    );
    assert_eq!(
        fixture.linked_episodes(&fixture.destination).await,
        fixture.recorded_episodes(),
        "the entry's episode, not the one its old numbers name under the layout"
    );
}

#[tokio::test]
async fn a_restore_of_a_quality_profile_the_title_no_longer_has_keeps_its_name() {
    // Renaming it would give it the main profile's name, so the file keeps
    // its own name in the layout season.
    let file_name = "Lantern.Harbor.S01E13.1080p.WEB-DL.mkv";
    let fixture = laid_out_recycle_entry_of_row(
        "layout-removed-profile",
        &[("13", 2, 1)],
        1,
        file_name,
        file_name,
        Some(RecycledMediaRowSnapshot {
            profile_slot: scryer_domain::ProfileSlot::parse_added("q00000000000000a7")
                .expect("generated form"),
            ..Default::default()
        }),
    )
    .await;

    let preview = fixture.preview().await;
    assert_eq!(
        preview.items[0].destination_path,
        fixture.destination.to_string_lossy()
    );
    assert_eq!(
        fixture.keep_both(&preview.fingerprint).await,
        JobRunStatus::Completed
    );
    assert_eq!(
        std::fs::read(&fixture.destination).expect("restored under its own name"),
        b"laid out episode"
    );
}

async fn make_facet_unreadable(ctx: &TestContext, table: &str, id: &str) {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE {table} SET facet = 'synthetic-facet' WHERE id = ?"
    )))
    .bind(id)
    .execute(ctx.db.pool())
    .await
    .expect("facet should update");
}

/// The roots of a library whose facet cannot be read are protected like any
/// other: its bin follows a change of location, and a bin that would sit in
/// one of them is reported.
#[tokio::test]
async fn recycle_bin_settings_cover_the_roots_of_an_unreadable_library() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("library root");
    let root_b = tempfile::tempdir().expect("library root");
    let new_parent = tempfile::tempdir().expect("new bin parent");
    let new_bin = new_parent.path().join("bin");
    seed_library(&ctx, "Movies A", root_a.path()).await;
    let library_b = seed_library(&ctx, "Movies B", root_b.path()).await;
    let old_bin = root_b.path().join(".scryer-recycle");
    let entry_id =
        seed_recycled_file_in_bin(root_b.path(), &old_bin, "title-moves", "Emberfall").await;
    std::fs::write(old_bin.join("operator-notes.txt"), b"keep").expect("write unrelated file");
    make_facet_unreadable(&ctx, "libraries", &library_b.id).await;

    let shown = ctx
        .app
        .get_recycle_bin_settings(&config_actor())
        .await
        .expect("read settings");
    assert!(
        shown
            .effective_paths
            .contains(&old_bin.to_string_lossy().into_owned()),
        "{:?}",
        shown.effective_paths
    );

    let saved = ctx
        .app
        .update_recycle_bin_settings(
            &config_actor(),
            UpdateRecycleBinSettings {
                path: Some(Some(new_bin.to_string_lossy().into_owned())),
                ..Default::default()
            },
        )
        .await
        .expect("save new bin");
    let relocation = saved.relocation.expect("the move is reported");
    assert_eq!(relocation.moved_count, 1);
    assert!(relocation.failures.is_empty(), "{:?}", relocation.failures);
    assert!(new_bin.join(&entry_id).join("manifest.json").is_file());
    assert!(!old_bin.join(&entry_id).exists());
    assert_eq!(
        std::fs::read(old_bin.join("operator-notes.txt")).expect("unrelated file"),
        b"keep"
    );

    set_custom_recycle_bin_path(&ctx, &root_b.path().join("inside")).await;
    let shown = ctx
        .app
        .get_recycle_bin_settings(&config_actor())
        .await
        .expect("read settings");
    assert!(
        shown.validation_error.is_some(),
        "a bin inside a root is reported"
    );
}

/// An entry belongs to its title's library, whether or not the title's facet
/// can be read, so the listing and a purge answer to the same permission.
#[tokio::test]
async fn an_unreadable_titles_entry_stays_with_the_titles_library() {
    let ctx = TestContext::new().await;
    seed_recycle_bin_setting_definition(&ctx).await;
    let root_a = tempfile::tempdir().expect("library root");
    let root_b = tempfile::tempdir().expect("library root");
    let library_a = seed_library(&ctx, "Movies A", root_a.path()).await;
    let library_b = seed_library(&ctx, "Movies B", root_b.path()).await;
    let title_id = "title-emberfall";
    seed_title(&ctx, title_id, &library_b).await;
    // Recycled from library A's root before the title moved to library B.
    let entry_id = seed_recycled_file_in_bin(
        root_a.path(),
        &root_a.path().join(".scryer-recycle"),
        title_id,
        "Emberfall",
    )
    .await;
    let actor_a =
        persisted_manage_titles_actor(&ctx, "manager-a", std::slice::from_ref(&library_a.id)).await;
    let actor_b =
        persisted_manage_titles_actor(&ctx, "manager-b", std::slice::from_ref(&library_b.id)).await;

    for unreadable in [false, true] {
        if unreadable {
            make_facet_unreadable(&ctx, "titles", title_id).await;
        }
        assert!(
            ctx.app
                .list_recycled_items(&actor_a, None)
                .await
                .expect("list")
                .is_empty(),
            "unreadable: {unreadable}"
        );
        let listed = ctx
            .app
            .list_recycled_items(&actor_b, None)
            .await
            .expect("list");
        assert_eq!(
            listed
                .iter()
                .map(|item| (item.id.clone(), item.library_id.clone()))
                .collect::<Vec<_>>(),
            [(entry_id.clone(), library_b.id.clone())],
            "unreadable: {unreadable}"
        );
        assert!(
            ctx.app
                .recycled_item_history(&actor_a, &entry_id)
                .await
                .is_err(),
            "the entry is not library A's"
        );
        ctx.app
            .recycled_item_history(&actor_b, &entry_id)
            .await
            .expect("the entry is library B's");
    }
}
