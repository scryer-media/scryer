use super::*;
use scryer_domain::{MonitorType, StoredFacets};

#[path = "title_tag_recovery_tests.rs"]
mod title_tag_recovery_tests;

#[tokio::test]
async fn location_locked_title_refuses_metadata_monitoring_and_episode_edits() {
    fn blocked<T>(result: AppResult<T>) {
        let error = result.err().expect("moving title must be locked");
        assert!(
            matches!(error, AppError::LocationOperationBusy(_)),
            "{error}"
        );
    }
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Moving Series".into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            None,
            None,
            None,
            None,
        )
        .await
        .unwrap();
    let episode = app
        .create_episode(
            &user,
            title.id.clone(),
            Some(collection.id.clone()),
            "standard".into(),
            Some("1".into()),
            Some("1".into()),
            None,
            Some("Original".into()),
            None,
            None,
            false,
            false,
        )
        .await
        .unwrap();
    app.runtime.library.location_ownership.claim_all(
        "move",
        &[crate::location::ownership_guard::OwnedEntity::Title(
            title.id.clone(),
        )],
    );

    blocked(
        app.update_title_metadata(&user, &title.id, Some("Changed".into()), None, None)
            .await,
    );
    blocked(
        app.set_title_metadata_language_override(&user, &title.id, Some("fra".into()))
            .await,
    );
    blocked(app.set_title_monitored(&user, &title.id, false).await);
    blocked(
        app.set_title_monitor_selection(&user, &title.id, Some(None))
            .await,
    );
    blocked(
        app.set_collection_monitored(
            &user,
            &collection.id,
            false,
            scryer_domain::EpisodeSkipPolicy::NONE,
        )
        .await,
    );
    blocked(app.set_episode_monitored(&user, &episode.id, false).await);
    blocked(
        app.update_collection(
            &user,
            collection.id.clone(),
            None,
            None,
            Some("Changed".into()),
            None,
            None,
            None,
            None,
        )
        .await,
    );
    blocked(
        app.update_episode(
            &user,
            episode.id.clone(),
            None,
            None,
            None,
            None,
            Some("Changed".into()),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        )
        .await,
    );
    blocked(
        app.create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "2".into(),
            None,
            None,
            None,
            None,
        )
        .await,
    );
    blocked(
        app.create_episode(
            &user,
            title.id.clone(),
            Some(collection.id.clone()),
            "standard".into(),
            Some("2".into()),
            Some("1".into()),
            None,
            None,
            None,
            None,
            false,
            false,
        )
        .await,
    );

    let unchanged = app.get_title(&user, &title.id).await.unwrap().unwrap();
    assert_eq!(unchanged.name, "Moving Series");
    assert!(unchanged.monitored);
    let unchanged_episode = app
        .services
        .catalog
        .shows
        .get_episode_by_id(&episode.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unchanged_episode.title.as_deref(), Some("Original"));
    assert!(unchanged_episode.monitored);
    app.runtime
        .library
        .location_ownership
        .release_operation("move");
    app.update_title_metadata(&user, &title.id, Some("Unlocked".into()), None, None)
        .await
        .unwrap();
    app.set_episode_monitored(&user, &episode.id, false)
        .await
        .unwrap();
}

/// A movie library with two roots plus a title parked on the first one, which
/// is what every FR-077 direct-root-write case needs before it can ask for a
/// second root.
async fn bootstrap_two_root_movie_library(
    name: &str,
) -> (AppUseCase, User, Arc<MockMediaFileRepo>, Library, Title) {
    let media_files = Arc::new(MockMediaFileRepo::default());
    let (app, user, _) = bootstrap_with_cutoff_projection_state(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(StoredQualityProfileRepo::default()),
        media_files.clone(),
    );
    let library = app
        .create_library(
            &user,
            MediaFacet::Movie,
            name.to_string(),
            vec![
                LibraryRootDraft {
                    id: None,
                    path: format!("/Volumes/Media/{name}/RootA"),
                    is_default: true,
                },
                LibraryRootDraft {
                    id: None,
                    path: format!("/Volumes/Media/{name}/RootB"),
                    is_default: false,
                },
            ],
            None,
        )
        .await
        .expect("two-root movie library should be created");
    let title = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: format!("{name} Title"),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
            library.id.clone(),
        )
        .await
        .expect("title should be created")
        .title;
    (app, user, media_files, library, title)
}

fn other_root_id(library: &Library, current_root_folder_id: &str) -> String {
    library
        .roots
        .iter()
        .find(|root| root.id != current_root_folder_id)
        .expect("library should have a second root")
        .id
        .clone()
}

/// FR-077/SC-009: a title with content on disk cannot have its root rewritten
/// through the options path; the refusal is typed and names the move workflow.
#[tokio::test]
async fn direct_root_write_is_refused_for_a_title_with_tracked_files() {
    let (app, user, media_files, library, title) =
        bootstrap_two_root_movie_library("RootWriteRefused").await;
    media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/Volumes/Media/RootWriteRefused/RootA/Tracked.mkv".into(),
            size_bytes: 1_000,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert tracked file");
    let destination_root_id = other_root_id(&library, &title.root_folder_id);

    let error = app
        .update_title_metadata_with_root_folder_id(
            &user,
            &title.id,
            None,
            None,
            None,
            Some(Some(destination_root_id)),
        )
        .await
        .expect_err("a tracked-file title must refuse a direct root write");

    assert!(
        matches!(
            &error,
            AppError::DirectRootWriteRetired { message, title_id }
                if title_id == &title.id
                    && message.contains("locationOperationPreview")
                    && message.contains("startLocationOperation")
        ),
        "unexpected error: {error:?}"
    );
    let stored = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists");
    assert_eq!(stored.root_folder_id, title.root_folder_id);
}

/// Re-submitting the root the title already sits on is not a move, so clients
/// that echo the whole options object back on every save keep working.
#[tokio::test]
async fn resubmitting_the_current_root_on_a_tracked_title_is_not_a_move() {
    let (app, user, media_files, _library, title) =
        bootstrap_two_root_movie_library("RootWriteNoop").await;
    media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/Volumes/Media/RootWriteNoop/RootA/Tracked.mkv".into(),
            size_bytes: 1_000,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert tracked file");

    let updated = app
        .update_title_metadata_with_root_folder_id(
            &user,
            &title.id,
            Some("Renamed While Root Unchanged".into()),
            None,
            None,
            Some(Some(title.root_folder_id.clone())),
        )
        .await
        .expect("a no-op root write must still apply the rest of the patch");

    assert_eq!(updated.name, "Renamed While Root Unchanged");
    assert_eq!(updated.root_folder_id, title.root_folder_id);
}

/// FR-076/FR-077: a fileless title's root is a catalog pointer, so the direct
/// path stays open for it.
#[tokio::test]
async fn fileless_title_keeps_the_direct_root_write_path() {
    let (app, user, _media_files, library, title) =
        bootstrap_two_root_movie_library("RootWriteFileless").await;
    let destination_root_id = other_root_id(&library, &title.root_folder_id);

    let updated = app
        .update_title_metadata_with_root_folder_id(
            &user,
            &title.id,
            None,
            None,
            None,
            Some(Some(destination_root_id.clone())),
        )
        .await
        .expect("a fileless title may still be reassigned directly");

    assert_eq!(updated.root_folder_id, destination_root_id);
}

/// FR-077 keeps root selection at creation a direct assignment; the refusal is
/// the update path's alone.
#[tokio::test]
async fn creating_a_title_still_assigns_the_requested_root_directly() {
    let (app, user, _media_files, library, title) =
        bootstrap_two_root_movie_library("RootWriteCreate").await;
    let destination_root_id = other_root_id(&library, &title.root_folder_id);

    let created = app
        .add_title_with_options_patch_outcome_in_library(
            &user,
            // What the GraphQL layer builds from `TitleOptionsInput.rootFolderId`
            // on the creation path: the resolved root rides on the request and
            // the patch carries it too.
            NewTitle {
                name: "Created On The Second Root".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                root_folder_id: Some(destination_root_id.clone()),
                ..Default::default()
            },
            library.id.clone(),
            TitleOptionsPatch {
                root_folder_id: Some(Some(destination_root_id.clone())),
                ..Default::default()
            },
        )
        .await
        .expect("creation may assign a root directly");

    assert_eq!(created.title.root_folder_id, destination_root_id);
    assert_ne!(created.title.id, title.id);
}

#[tokio::test]
async fn update_title_metadata_changes_name_and_tags() {
    let (app, user) = bootstrap();
    // Both doors into the bag — creation and the whole-bag write — are
    // registry-gated, so the vocabulary has to exist before either can use it.
    for label in ["scifi", "action", "drama"] {
        app.create_title_tag_definition(&user, label, None)
            .await
            .expect("tag should be defined");
    }
    let created = app
        .add_title(
            &user,
            NewTitle {
                name: "Original".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec!["SciFi".into()],
                external_ids: vec![],
                min_availability: None,

                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let updated = app
        .update_title_metadata(
            &user,
            &created.id,
            Some("Updated Name".into()),
            None,
            Some(labels_settings(&["Action", "Drama", "Action"])),
        )
        .await
        .expect("update title metadata");

    assert_eq!(updated.name, "Updated Name");
    assert_eq!(
        updated.tags,
        vec!["action".to_string(), "drama".to_string()]
    );
    let events = title_updated_events(&app, &created.id).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_user_id.as_deref(), Some(user.id.as_str()));
    assert!(matches!(
        &events[0].payload,
        DomainEventPayload::TitleUpdated(_)
    ));
}

#[tokio::test]
async fn fix_title_match_conflicts_are_scoped_to_the_title_library_and_facet() {
    let (app, user) = bootstrap();
    let default_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let second_library = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Rematch Movies B".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/RematchMoviesB".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("second movie library should be created");
    let target = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Rematch Target".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "111001".to_string())],
                year: Some(2020),
                overview: Some("metadata that should reset".to_string()),
                ..Default::default()
            },
            default_library_id.clone(),
        )
        .await
        .expect("rematch target should be created")
        .title;
    let other_library_copy = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Other Library Identity".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "222002".to_string())],
                ..Default::default()
            },
            second_library.id.clone(),
        )
        .await
        .expect("other library copy should be created")
        .title;
    let same_library_conflict = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Same Library Conflict".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "333003".to_string())],
                ..Default::default()
            },
            default_library_id,
        )
        .await
        .expect("same-library conflict fixture should be created")
        .title;

    let cross_library_result = app
        .fix_title_match(&user, &target.id, Some("222002"), None)
        .await
        .expect("an identity in another library must not block rematch");
    assert!(!cross_library_result.hydrated);
    assert!(!cross_library_result.warnings.is_empty());
    let reset_target = app
        .services
        .catalog
        .titles
        .get_by_id(&target.id)
        .await
        .expect("rematch target should load")
        .expect("rematch target should exist");
    let untouched_copy = app
        .services
        .catalog
        .titles
        .get_by_id(&other_library_copy.id)
        .await
        .expect("other library copy should load")
        .expect("other library copy should exist");
    assert!(
        reset_target
            .external_ids
            .iter()
            .any(|external_id| { external_id.source == "tvdb" && external_id.value == "222002" })
    );
    assert!(
        untouched_copy
            .external_ids
            .iter()
            .any(|external_id| { external_id.source == "tvdb" && external_id.value == "222002" })
    );

    let same_library_error = app
        .fix_title_match(&user, &target.id, Some("333003"), None)
        .await
        .expect_err("same-library duplicate must be rejected");
    assert!(matches!(
        same_library_error,
        AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. }
            if message.contains("already assigned")
                && message.contains(&same_library_conflict.name)
    ));
}

#[tokio::test]
async fn fix_title_match_keeps_an_anime_title_anime() {
    let (app, user) = bootstrap();
    let title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Fixture Lantern".to_string(),
                facet: MediaFacet::Anime,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "810001".to_string())],
                ..Default::default()
            },
        )
        .await
        .expect("anime title should be created")
        .title;

    app.fix_title_match(&user, &title.id, Some("810003"), None)
        .await
        .expect("an anime title takes any series identity");

    let rematched = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("rematched title should load")
        .expect("rematched title should exist");
    assert_eq!(rematched.facet, MediaFacet::Anime);
    assert_eq!(rematched.library_id, title.library_id);
    assert!(
        rematched
            .external_ids
            .iter()
            .any(|external_id| external_id.source == "tvdb" && external_id.value == "810003")
    );
}

#[tokio::test]
async fn set_primary_movie_file_promotes_selected_and_demotes_same_folder_files() {
    let media_files = Arc::new(MockMediaFileRepo::default());
    let (app, user, _) = bootstrap_with_cutoff_projection_state(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(StoredQualityProfileRepo::default()),
        media_files,
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Primary Switch".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create movie title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, "/movies/Primary Switch (2026)")
        .await
        .expect("set folder path");

    let old_primary_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/movies/Primary Switch (2026)/Primary Switch 1080p.mkv".into(),
            size_bytes: 1_000,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert old primary");
    let new_primary_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/movies/Primary Switch (2026)/Primary Switch 2160p.mkv".into(),
            size_bytes: 2_000,
            role: MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .expect("insert additional file");
    let out_of_folder_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/movies/Primary Switch Copy/Primary Switch 720p.mkv".into(),
            size_bytes: 500,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert polluted out-of-folder file");

    app.set_primary_movie_file(&user, &title.id, &new_primary_id, None)
        .await
        .expect("promote primary movie file");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list files");
    let role_for = |file_id: &str| {
        files
            .iter()
            .find(|file| file.id == file_id)
            .map(|file| file.role)
            .expect("file role")
    };
    assert_eq!(role_for(&new_primary_id), MediaFileRole::Primary);
    assert_eq!(role_for(&old_primary_id), MediaFileRole::Additional);
    assert_eq!(role_for(&out_of_folder_id), MediaFileRole::Primary);

    let events = title_updated_events(&app, &title.id).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_user_id.as_deref(), Some(user.id.as_str()));
}

#[tokio::test]
async fn set_primary_movie_file_inside_an_added_profile_leaves_mains_roles_alone() {
    let media_files = Arc::new(MockMediaFileRepo::default());
    let (app, user, _) = bootstrap_with_cutoff_projection_state(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(StoredQualityProfileRepo::default()),
        media_files,
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Primary Switch".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create movie title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, "/movies/Primary Switch (2026)")
        .await
        .expect("set folder path");
    let added = scryer_domain::ProfileSlot::new_added();
    let insert = |path: &'static str, role: MediaFileRole, profile_slot: ProfileSlot| {
        let app = &app;
        let title_id = title.id.clone();
        async move {
            app.services
                .library
                .media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id,
                    file_path: path.into(),
                    size_bytes: 1_000,
                    role,
                    profile_slot,
                    ..Default::default()
                })
                .await
                .expect("insert media file")
        }
    };
    let main_primary = insert(
        "/movies/Primary Switch (2026)/Primary Switch 1080p.mkv",
        MediaFileRole::Primary,
        ProfileSlot::main(),
    )
    .await;
    let added_primary = insert(
        "/movies/Primary Switch (2026)/Primary Switch 2160p.mkv",
        MediaFileRole::Primary,
        added.clone(),
    )
    .await;
    let added_additional = insert(
        "/movies/Primary Switch (2026)/Primary Switch 2160p HDR.mkv",
        MediaFileRole::Additional,
        added.clone(),
    )
    .await;

    app.set_primary_movie_file(&user, &title.id, &added_additional, None)
        .await
        .expect("promote within the added profile");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list files");
    let role_for = |file_id: &str| {
        files
            .iter()
            .find(|file| file.id == file_id)
            .map(|file| file.role)
            .expect("file role")
    };
    assert_eq!(role_for(&added_additional), MediaFileRole::Primary);
    assert_eq!(role_for(&added_primary), MediaFileRole::Additional);
    assert_eq!(
        role_for(&main_primary),
        MediaFileRole::Primary,
        "the main profile's primary is not part of the change"
    );
}

#[tokio::test]
async fn set_primary_movie_file_scopes_series_movie_promotion_to_linked_files() {
    let media_files = Arc::new(MockMediaFileRepo::default());
    let (app, user, _) = bootstrap_with_cutoff_projection_state(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(StoredQualityProfileRepo::default()),
        media_files,
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Series Movie Primary Switch".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create anime title");
    let link = app
        .services
        .catalog
        .shows
        .upsert_series_movie_link(test_series_movie_link(
            &title.id,
            "Series Movie Primary Switch: The Movie",
            Some(2026),
            None,
            None,
        ))
        .await
        .expect("create series movie link");

    let old_primary_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/anime/Series Movie Primary Switch/Specials/primary.mkv".into(),
            size_bytes: 1_000,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert old primary");
    app.services
        .library
        .media_files
        .link_file_to_series_movie(&old_primary_id, &link.id)
        .await
        .expect("link old primary");
    let new_primary_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/anime/Series Movie Primary Switch/Specials/additional.mkv".into(),
            size_bytes: 2_000,
            role: MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .expect("insert additional file");
    app.services
        .library
        .media_files
        .link_file_to_series_movie(&new_primary_id, &link.id)
        .await
        .expect("link additional file");
    let unrelated_primary_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/anime/Series Movie Primary Switch/Season 01/episode.mkv".into(),
            size_bytes: 500,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert unrelated primary");

    app.set_primary_movie_file(&user, &title.id, &new_primary_id, None)
        .await
        .expect("promote series movie primary file");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list files");
    let role_for = |file_id: &str| {
        files
            .iter()
            .find(|file| file.id == file_id)
            .map(|file| file.role)
            .expect("file role")
    };
    assert_eq!(role_for(&new_primary_id), MediaFileRole::Primary);
    assert_eq!(role_for(&old_primary_id), MediaFileRole::Additional);
    assert_eq!(role_for(&unrelated_primary_id), MediaFileRole::Primary);
}

#[tokio::test]
async fn set_primary_movie_file_scopes_episode_promotion_to_linked_files() {
    let media_files = Arc::new(MockMediaFileRepo::default());
    let (app, user, _) = bootstrap_with_cutoff_projection_state(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(StoredQualityProfileRepo::default()),
        media_files,
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Episode Primary Switch".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create series title");

    let old_primary_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/series/Episode Primary Switch/Season 01/primary.mkv".into(),
            size_bytes: 1_000,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert old primary");
    app.services
        .library
        .media_files
        .link_file_to_episode(&old_primary_id, "episode-1")
        .await
        .expect("link old primary to episode");
    // A new link starts Additional, as in the store.
    app.services
        .library
        .media_files
        .set_media_file_roles_for_episode(&title.id, "episode-1", &old_primary_id, &[])
        .await
        .expect("make the old primary the episode's primary");
    let new_primary_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/series/Episode Primary Switch/Season 01/additional.mkv".into(),
            size_bytes: 2_000,
            role: MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .expect("insert additional file");
    app.services
        .library
        .media_files
        .link_file_to_episode(&new_primary_id, "episode-1")
        .await
        .expect("link additional file to episode");
    let unrelated_primary_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/series/Episode Primary Switch/Season 01/unrelated.mkv".into(),
            size_bytes: 500,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert unrelated primary");
    app.services
        .library
        .media_files
        .link_file_to_episode(&unrelated_primary_id, "episode-2")
        .await
        .expect("link unrelated primary to episode");
    app.services
        .library
        .media_files
        .set_media_file_roles_for_episode(&title.id, "episode-2", &unrelated_primary_id, &[])
        .await
        .expect("make the unrelated file its episode's primary");

    app.set_primary_movie_file(&user, &title.id, &new_primary_id, None)
        .await
        .expect("promote episode primary file");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list files");
    let role_for = |file_id: &str| {
        files
            .iter()
            .find(|file| file.id == file_id)
            .map(|file| file.role)
            .expect("file role")
    };
    assert_eq!(role_for(&new_primary_id), MediaFileRole::Primary);
    assert_eq!(role_for(&old_primary_id), MediaFileRole::Additional);
    assert_eq!(role_for(&unrelated_primary_id), MediaFileRole::Primary);
}

/// "Make primary" from an episode's panel applies to that episode, also for
/// a file that holds several episodes and is listed first under another.
#[tokio::test]
async fn set_primary_movie_file_applies_to_the_named_episode_of_a_multi_episode_file() {
    let media_files = Arc::new(MockMediaFileRepo::default());
    let (app, user, _) = bootstrap_with_cutoff_projection_state(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(StoredQualityProfileRepo::default()),
        media_files,
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Double Episode Switch".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    let store = &app.services.library.media_files;
    let double_id = store
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/series/Double Episode Switch/Season 01/E01-E02.mkv".into(),
            size_bytes: 2_000,
            role: MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .expect("insert double-episode file");
    for episode_id in ["episode-1", "episode-2"] {
        store
            .link_file_to_episode(&double_id, episode_id)
            .await
            .expect("link the double-episode file");
    }
    store
        .set_media_file_roles_for_episode(&title.id, "episode-1", &double_id, &[])
        .await
        .expect("primary for the first episode");

    app.set_primary_movie_file(&user, &title.id, &double_id, Some("episode-2"))
        .await
        .expect("make it primary for the second episode");
    let role_for = |files: &[TitleMediaFile], episode_id: &str| {
        files
            .iter()
            .find(|file| file.id == double_id && file.episode_id.as_deref() == Some(episode_id))
            .map(|file| file.role)
            .expect("episode role")
    };
    let files = store
        .list_media_files_for_title(&title.id)
        .await
        .expect("list files");
    assert_eq!(role_for(&files, "episode-1"), MediaFileRole::Primary);
    assert_eq!(role_for(&files, "episode-2"), MediaFileRole::Primary);

    // An episode the file does not hold is refused.
    let error = app
        .set_primary_movie_file(&user, &title.id, &double_id, Some("episode-3"))
        .await
        .expect_err("the file does not hold that episode");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::CatalogReason::parse),
        Some(crate::CatalogReason::MediaFileNotLinkedToEpisode),
        "{error:?}"
    );
}

#[tokio::test]
async fn set_title_monitored_emits_title_updated_with_actor() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Monitor Fixture".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let updated = app
        .set_title_monitored(&user, &title.id, false)
        .await
        .expect("update monitored");

    assert!(!updated.monitored);
    let events = title_updated_events(&app, &title.id).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_user_id.as_deref(), Some(user.id.as_str()));
}

#[tokio::test]
async fn set_collection_monitored_emits_one_title_updated_with_actor() {
    let (app, user) = bootstrap();
    let (title, collection, _) =
        create_series_with_collection_and_episode(&app, &user, "Collection Monitor Fixture").await;

    let updated = app
        .set_collection_monitored(
            &user,
            &collection.id,
            false,
            scryer_domain::EpisodeSkipPolicy::NONE,
        )
        .await
        .expect("update collection monitoring");

    assert!(!updated.monitored);
    let events = title_updated_events(&app, &title.id).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_user_id.as_deref(), Some(user.id.as_str()));
}

#[tokio::test]
async fn set_episode_monitored_emits_one_title_updated_with_actor() {
    let (app, user) = bootstrap();
    let (title, _, episode) =
        create_series_with_collection_and_episode(&app, &user, "Episode Monitor Fixture").await;

    let updated = app
        .set_episode_monitored(&user, &episode.id, false)
        .await
        .expect("update episode monitoring");

    assert!(!updated.monitored);
    let events = title_updated_events(&app, &title.id).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_user_id.as_deref(), Some(user.id.as_str()));
}

/// Maintenance drops an expired source session's chunks for every facet and
/// leaves the other sessions' alone.
#[tokio::test]
async fn source_session_maintenance_clears_the_chunks_of_every_facet() {
    let (app, user) = bootstrap();
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
    let app = app.with_test_overrides(|services| {
        services.with_external_import_monitor_snapshots(snapshots.clone())
    });
    // The first pass also drops whatever an earlier process left behind.
    app.maintain_external_import_arr_source_sessions(&user)
        .await
        .expect("first maintenance pass");

    let mut expired = crate::ExternalImportMonitorWarmupProgressSnapshot::new("expired".into());
    expired.status = crate::ExternalImportMonitorWarmupStatus::Completed;
    expired.updated_at = (Utc::now() - chrono::Duration::hours(3)).to_rfc3339();
    app.runtime
        .imports
        .external_import_warmup_orchestrator
        .begin(&user.id, "arr-source=synthetic", expired)
        .await;
    let facets = [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime];
    for session_id in ["expired", "current"] {
        for facet in &facets {
            snapshots
                .chunks
                .lock()
                .await
                .push(ExternalImportMonitorSnapshotChunk {
                    session_id: session_id.to_string(),
                    facet: facet.clone(),
                    entry_kind: ExternalImportMonitorSnapshotEntryKind::Movie,
                    chunk_index: 0,
                    payload_ndjson: String::new(),
                    created_at: Utc::now().to_rfc3339(),
                });
        }
    }

    app.maintain_external_import_arr_source_sessions(&user)
        .await
        .expect("maintenance pass");

    let left = snapshots
        .chunks
        .lock()
        .await
        .iter()
        .map(|chunk| (chunk.session_id.clone(), chunk.facet.clone()))
        .collect::<Vec<_>>();
    assert_eq!(
        left,
        facets.map(|facet| ("current".to_string(), facet)).to_vec()
    );
}

#[tokio::test]
async fn external_import_monitor_snapshots_are_scoped_and_consumed_per_library() {
    let (app, user) = bootstrap();
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
    let app = app.with_test_overrides(|services| {
        services.with_external_import_monitor_snapshots(snapshots.clone())
    });
    let default_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let second_library = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Snapshot Movies B".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/SnapshotMoviesB".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("second movie library should be created");

    let first = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Snapshot Identity A".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tmdb".to_string(), "998731".to_string())],
                ..Default::default()
            },
            default_library_id.clone(),
        )
        .await
        .expect("default-library title should be created")
        .title;
    let second = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Snapshot Identity B".to_string(),
                facet: MediaFacet::Movie,
                monitored: false,
                external_ids: vec![ExternalId::new("tmdb".to_string(), "998731".to_string())],
                ..Default::default()
            },
            second_library.id.clone(),
        )
        .await
        .expect("second-library identity copy should be created")
        .title;

    append_movie_monitor_snapshot_chunk_for_library(
        &app,
        &user,
        &default_library_id,
        vec![ExternalImportMonitorMovieEntry {
            title: None,
            tmdb_id: Some("998731".to_string()),
            imdb_id: None,
            path: None,
            monitored: false,
        }],
    )
    .await;
    append_movie_monitor_snapshot_chunk_for_library(
        &app,
        &user,
        &second_library.id,
        vec![ExternalImportMonitorMovieEntry {
            title: None,
            tmdb_id: Some("998731".to_string()),
            imdb_id: None,
            path: None,
            monitored: true,
        }],
    )
    .await;

    assert!(
        app.apply_pending_external_import_monitor_snapshot_for_library(
            &MediaFacet::Movie,
            &default_library_id,
        )
        .await
        .expect("default-library snapshot should apply")
        .claimed
    );
    let first_after = app
        .services
        .catalog
        .titles
        .get_by_id(&first.id)
        .await
        .expect("first title should load")
        .expect("first title should exist");
    let second_before = app
        .services
        .catalog
        .titles
        .get_by_id(&second.id)
        .await
        .expect("second title should load")
        .expect("second title should exist");
    assert!(!first_after.monitored);
    assert!(!second_before.monitored);
    assert!(
        !app.apply_pending_external_import_monitor_snapshot_for_library(
            &MediaFacet::Movie,
            &default_library_id,
        )
        .await
        .expect("consumed default-library snapshot should be absent")
        .claimed
    );

    assert!(
        app.apply_pending_external_import_monitor_snapshot_for_library(
            &MediaFacet::Movie,
            &second_library.id,
        )
        .await
        .expect("second-library snapshot should apply")
        .claimed
    );
    let second_after = app
        .services
        .catalog
        .titles
        .get_by_id(&second.id)
        .await
        .expect("second title should load")
        .expect("second title should exist");
    assert!(second_after.monitored);

    append_movie_monitor_snapshot_chunk_for_library(
        &app,
        &user,
        &second_library.id,
        vec![ExternalImportMonitorMovieEntry {
            title: None,
            tmdb_id: Some("777001".to_string()),
            imdb_id: None,
            path: None,
            monitored: false,
        }],
    )
    .await;
    assert_eq!(
        app.apply_pending_external_import_monitor_snapshot_for_library(
            &MediaFacet::Movie,
            &second_library.id
        )
        .await
        .unwrap()
        .failed_entries,
        0
    );
    let retry = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Snapshot Retry Identity".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tmdb".to_string(), "777001".to_string())],
                ..Default::default()
            },
            second_library.id.clone(),
        )
        .await
        .expect("retry title should be answered");
    assert!(
        retry.reused_existing,
        "the snapshot already added the title to the mapped library"
    );
    let retry_title = retry.title;
    assert!(!retry_title.monitored);
    app.set_title_monitored(&user, &retry_title.id, true)
        .await
        .expect("operator monitors the title");
    assert!(
        !app.apply_pending_external_import_monitor_snapshot_for_library(
            &MediaFacet::Movie,
            &second_library.id,
        )
        .await
        .expect("consumed snapshot must not apply again")
        .claimed
    );
    let retry_after = app
        .services
        .catalog
        .titles
        .get_by_id(&retry_title.id)
        .await
        .expect("retry title should load")
        .expect("retry title should exist");
    assert!(retry_after.monitored);
    assert!(snapshots.chunks.lock().await.is_empty());
}

#[derive(Clone, Default)]
struct SnapshotLogCapture(Arc<std::sync::Mutex<Vec<HashMap<String, String>>>>);

impl tracing::Subscriber for SnapshotLogCapture {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
    fn event(&self, event: &tracing::Event<'_>) {
        struct Fields(HashMap<String, String>);
        impl tracing::field::Visit for Fields {
            fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
                self.0.insert(field.name().into(), format!("{value:?}"));
            }
        }
        let mut fields = Fields(HashMap::new());
        event.record(&mut fields);
        if fields.0.get("message").is_some_and(|message| {
            message.contains("migration monitoring") || message.contains("monitor apply")
        }) {
            self.0.lock().unwrap().push(fields.0);
        }
    }
}

#[tokio::test]
async fn external_import_monitor_snapshot_logs_only_failures_once() {
    use tracing::instrument::WithSubscriber;
    let (app, user, _, snapshots) = snapshot_test_app();
    let facet = MediaFacet::Movie;
    let library = scryer_domain::default_library_id_for_facet(&facet);
    snapshot_test_title(&app, &user, facet.clone(), "601").await;
    snapshot_test_chunk(&snapshots, &facet, 0, snapshot_test_line(&facet, "601")).await;
    let logs = SnapshotLogCapture::default();
    let report = app
        .apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
        .with_subscriber(logs.clone())
        .await
        .unwrap();
    assert!(!report.has_failures());
    assert!(logs.0.lock().unwrap().is_empty());
    snapshot_test_chunk(
        &snapshots,
        &facet,
        0,
        [
            r#"{"monitored":"private-payload"}"#.into(),
            snapshot_test_line(&facet, "missing"),
        ]
        .join("\n"),
    )
    .await;
    let report = app
        .apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
        .with_subscriber(logs.clone())
        .await
        .unwrap();
    assert_eq!(report.failed_entries, 2);
    let events = logs.0.lock().unwrap();
    assert_eq!(events.len(), 2);
    for (index, event) in events.iter().enumerate() {
        assert_eq!(event["line"], (index + 1).to_string());
        for field in [
            "library_id",
            "facet",
            "attempt",
            "chunk",
            "operation",
            "error",
        ] {
            assert!(event.contains_key(field), "missing {field}");
        }
        assert!(!format!("{event:?}").contains("private-payload"));
    }
}

fn snapshot_test_app() -> (
    AppUseCase,
    User,
    Arc<MockTitleRepo>,
    Arc<MockExternalImportMonitorSnapshotRepo>,
) {
    let (mut app, user) = bootstrap();
    let titles = Arc::new(MockTitleRepo::default());
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
    app.services.catalog.titles = titles.clone();
    app.services.catalog.shows = Arc::new(MockShowRepo {
        titles: Some(titles.clone()),
        ..Default::default()
    });
    app.services.workflow.external_import_monitor_snapshots = snapshots.clone();
    (app, user, titles, snapshots)
}

async fn snapshot_test_title(app: &AppUseCase, user: &User, facet: MediaFacet, id: &str) -> Title {
    app.create_title_without_hydration_in_library(
        user,
        NewTitle {
            name: format!("Snapshot fixture {id}"),
            facet: facet.clone(),
            monitored: false,
            external_ids: vec![ExternalId::new(
                if facet == MediaFacet::Movie {
                    "tmdb"
                } else {
                    "tvdb"
                },
                id,
            )],
            ..Default::default()
        },
        scryer_domain::default_library_id_for_facet(&facet),
    )
    .await
    .unwrap()
    .title
}

fn snapshot_test_line(facet: &MediaFacet, id: &str) -> String {
    if *facet == MediaFacet::Movie {
        serde_json::to_string(&ExternalImportMonitorMovieEntry {
            title: None,
            tmdb_id: Some(id.into()),
            imdb_id: None,
            path: None,
            monitored: true,
        })
        .unwrap()
    } else {
        serde_json::to_string(&ExternalImportMonitorSeriesEntry {
            title: None,
            tvdb_id: Some(id.into()),
            path: None,
            monitored: true,
            seasons: vec![],
            episodes: vec![],
        })
        .unwrap()
    }
}

/// The titles whose season and episode choices still wait for their first
/// hydration; fails if anything else is left of an import.
async fn titles_waiting_for_episodes(repo: &MockExternalImportMonitorSnapshotRepo) -> Vec<String> {
    repo.chunks
        .lock()
        .await
        .iter()
        .map(|chunk| {
            chunk
                .session_id
                .strip_prefix(crate::types::EXTERNAL_IMPORT_MONITOR_TITLE_SESSION_PREFIX)
                .expect("only waiting series are left")
                .to_string()
        })
        .collect()
}

async fn snapshot_test_chunk(
    repo: &MockExternalImportMonitorSnapshotRepo,
    facet: &MediaFacet,
    index: i32,
    payload: String,
) {
    snapshot_test_chunk_staged(repo, facet, index, payload, SNAPSHOT_STAGED_AT).await;
}

async fn snapshot_test_chunk_staged(
    repo: &MockExternalImportMonitorSnapshotRepo,
    facet: &MediaFacet,
    index: i32,
    payload: String,
    staged_at: &str,
) {
    repo.append_external_import_monitor_snapshot_chunk(&ExternalImportMonitorSnapshotChunk {
        session_id: crate::external_import_monitor_apply_session_id_for_library(
            &scryer_domain::default_library_id_for_facet(facet),
        ),
        facet: facet.clone(),
        entry_kind: if *facet == MediaFacet::Movie {
            ExternalImportMonitorSnapshotEntryKind::Movie
        } else {
            ExternalImportMonitorSnapshotEntryKind::Series
        },
        chunk_index: index,
        payload_ndjson: payload,
        created_at: staged_at.into(),
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn external_import_monitor_snapshot_failures_continue_and_never_replay() {
    for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
        let (app, user, titles, snapshots) = snapshot_test_app();
        let first = snapshot_test_title(&app, &user, facet.clone(), "101").await;
        let failed = snapshot_test_title(&app, &user, facet.clone(), "102").await;
        let last = snapshot_test_title(&app, &user, facet.clone(), "103").await;
        let ambiguous = snapshot_test_title(&app, &user, facet.clone(), "104").await;
        if facet != MediaFacet::Movie {
            for title in [&failed, &last] {
                let collection = app
                    .create_collection(
                        &user,
                        title.id.clone(),
                        "season".into(),
                        "1".into(),
                        None,
                        None,
                        None,
                        None,
                    )
                    .await
                    .unwrap();
                app.services
                    .catalog
                    .shows
                    .set_collections_monitored(std::slice::from_ref(&collection.id), false)
                    .await
                    .unwrap();
                let episode = app
                    .create_episode(
                        &user,
                        title.id.clone(),
                        Some(collection.id),
                        "standard".into(),
                        Some("1".into()),
                        Some("1".into()),
                        None,
                        None,
                        None,
                        None,
                        false,
                        false,
                    )
                    .await
                    .unwrap();
                app.services
                    .catalog
                    .shows
                    .set_episodes_monitored(&[episode.id], false)
                    .await
                    .unwrap();
            }
        }
        let mut duplicate = ambiguous.clone();
        duplicate.id = uuid::Uuid::new_v4().to_string();
        titles.store.lock().await.push(duplicate);
        titles
            .fail_monitoring_for
            .lock()
            .await
            .insert(failed.id.clone());
        snapshot_test_chunk(
            &snapshots,
            &facet,
            0,
            [
                "malformed private payload".into(),
                snapshot_test_line(&facet, "101"),
                snapshot_test_line(&facet, "missing"),
                snapshot_test_line(&facet, "102"),
                snapshot_test_line(&facet, "104"),
            ]
            .join("\n"),
        )
        .await;
        // More than one fetch batch, with failures preceding a later valid chunk.
        for index in 1..5 {
            snapshot_test_chunk(&snapshots, &facet, index, String::new()).await;
        }
        snapshot_test_chunk(&snapshots, &facet, 5, snapshot_test_line(&facet, "103")).await;
        let failed_events_before = title_updated_events(&app, &failed.id).await.len();
        let library = scryer_domain::default_library_id_for_facet(&facet);
        let report = app
            .apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
            .await
            .unwrap();
        assert_eq!(report.failed_entries, 4);
        assert_eq!(report.unprocessed_chunks, 0);
        assert!(!report.cleanup_failed);
        if facet != MediaFacet::Movie {
            assert_eq!(
                title_updated_events(&app, &failed.id).await.len(),
                failed_events_before + 1
            );
            for title in [&failed, &last] {
                // Successful child writes survive a subsequent title-write failure.
                let episodes = app
                    .services
                    .catalog
                    .shows
                    .list_episodes_for_title(&title.id)
                    .await
                    .unwrap();
                assert_eq!(episodes.len(), 1);
                assert!(episodes[0].monitored);
            }
        }
        assert!(
            titles
                .get_by_id(&first.id)
                .await
                .unwrap()
                .unwrap()
                .monitored
        );
        assert!(titles.get_by_id(&last.id).await.unwrap().unwrap().monitored);
        assert!(
            !titles
                .get_by_id(&failed.id)
                .await
                .unwrap()
                .unwrap()
                .monitored
        );
        assert!(
            !titles
                .get_by_id(&ambiguous.id)
                .await
                .unwrap()
                .unwrap()
                .monitored
        );
        // The series have no metadata, so what applied also waits for theirs.
        let mut waiting = titles_waiting_for_episodes(&snapshots).await;
        waiting.sort();
        let mut expected = if facet == MediaFacet::Movie {
            vec![]
        } else {
            vec![first.id.clone(), failed.id.clone(), last.id.clone()]
        };
        expected.sort();
        assert_eq!(waiting, expected);
        app.set_title_monitored(&user, &first.id, false)
            .await
            .unwrap();
        assert!(
            !app.apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
                .await
                .unwrap()
                .claimed
        );
        assert!(
            !titles
                .get_by_id(&first.id)
                .await
                .unwrap()
                .unwrap()
                .monitored
        );
        // A new import leaves the titles that were already there as they are.
        titles.fail_monitoring_for.lock().await.clear();
        snapshot_test_chunk_staged(
            &snapshots,
            &facet,
            0,
            [
                snapshot_test_line(&facet, "101"),
                snapshot_test_line(&facet, "102"),
            ]
            .join("\n"),
            &(Utc::now() + chrono::Duration::days(1)).to_rfc3339(),
        )
        .await;
        let report = app
            .apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
            .await
            .unwrap();
        assert!(report.claimed && !report.has_failures());
        for title in [&first, &failed] {
            assert!(
                !titles
                    .get_by_id(&title.id)
                    .await
                    .unwrap()
                    .unwrap()
                    .monitored
            );
        }
    }
}

#[tokio::test]
async fn external_import_monitor_snapshot_partial_child_failure_emits_activity_and_continues() {
    use futures_util::FutureExt;
    for facet in [MediaFacet::Series, MediaFacet::Anime] {
        let (mut app, user, titles, snapshots) = snapshot_test_app();
        let shows = Arc::new(MockShowRepo {
            titles: Some(titles),
            ..Default::default()
        });
        app.services.catalog.shows = shows.clone();
        let failed = snapshot_test_title(&app, &user, facet.clone(), "701").await;
        let last = snapshot_test_title(&app, &user, facet.clone(), "702").await;
        let collection = app
            .create_collection(
                &user,
                failed.id.clone(),
                "season".into(),
                "1".into(),
                None,
                None,
                None,
                None,
            )
            .await
            .unwrap();
        shows
            .set_collections_monitored(std::slice::from_ref(&collection.id), false)
            .await
            .unwrap();
        let episode = app
            .create_episode(
                &user,
                failed.id.clone(),
                Some(collection.id.clone()),
                "standard".into(),
                Some("1".into()),
                Some("1".into()),
                None,
                None,
                None,
                None,
                false,
                false,
            )
            .await
            .unwrap();
        shows
            .set_episodes_monitored(std::slice::from_ref(&episode.id), false)
            .await
            .unwrap();
        shows
            .fail_episode_monitoring_for
            .lock()
            .await
            .insert(episode.id.clone());
        let before = title_updated_events(&app, &failed.id).await.len();
        let _ = app
            .runtime
            .acquisition
            .acquisition_wake
            .notified()
            .now_or_never();
        snapshot_test_chunk(&snapshots, &facet, 0, snapshot_test_line(&facet, "701")).await;
        let report = app
            .apply_pending_external_import_monitor_snapshot_for_library(
                &facet,
                &scryer_domain::default_library_id_for_facet(&facet),
            )
            .await
            .unwrap();
        assert_eq!(report.failed_entries, 1);
        assert!(
            shows
                .get_collection_by_id(&collection.id)
                .await
                .unwrap()
                .unwrap()
                .monitored
        );
        assert!(
            !shows
                .get_episode_by_id(&episode.id)
                .await
                .unwrap()
                .unwrap()
                .monitored
        );
        let events = title_updated_events(&app, &failed.id).await;
        assert_eq!(events.len(), before + 1);
        assert!(events.last().unwrap().actor_user_id.is_none());
        assert!(
            app.runtime
                .acquisition
                .acquisition_wake
                .notified()
                .now_or_never()
                .is_some()
        );
        // The only entry in that attempt failed after committing its collection.
        // A fresh snapshot also proves the child failure does not stop a later entry.
        assert_eq!(
            titles_waiting_for_episodes(&snapshots).await,
            vec![failed.id.clone()]
        );
        snapshot_test_chunk(
            &snapshots,
            &facet,
            0,
            [
                snapshot_test_line(&facet, "701"),
                snapshot_test_line(&facet, "702"),
            ]
            .join("\n"),
        )
        .await;
        let report = app
            .apply_pending_external_import_monitor_snapshot_for_library(
                &facet,
                &scryer_domain::default_library_id_for_facet(&facet),
            )
            .await
            .unwrap();
        assert_eq!(report.failed_entries, 1);
        assert!(
            app.services
                .catalog
                .titles
                .get_by_id(&last.id)
                .await
                .unwrap()
                .unwrap()
                .monitored
        );
        let waiting = titles_waiting_for_episodes(&snapshots).await;
        assert_eq!(waiting.len(), 2);
        assert!(waiting.contains(&failed.id) && waiting.contains(&last.id));
    }
}

#[tokio::test]
async fn external_import_monitor_snapshot_notifies_after_anime_reconciliation() {
    use futures_util::FutureExt;
    let (mut app, user, titles, snapshots) = snapshot_test_app();
    let shows = Arc::new(MockShowRepo {
        titles: Some(titles),
        ..Default::default()
    });
    app.services.catalog.shows = shows.clone();
    let facet = MediaFacet::Anime;
    let title = snapshot_test_title(&app, &user, facet.clone(), "801").await;
    let before = title_updated_events(&app, &title.id).await.len();
    let _ = app
        .runtime
        .acquisition
        .acquisition_wake
        .notified()
        .now_or_never();
    snapshot_test_chunk(&snapshots, &facet, 0, snapshot_test_line(&facet, "801")).await;
    let entered = Arc::new(tokio::sync::Barrier::new(2));
    let release = Arc::new(tokio::sync::Barrier::new(2));
    *shows.series_movie_read_gate.lock().await = Some((entered.clone(), release.clone()));
    let applying = app.clone();
    let task = tokio::spawn(async move {
        applying
            .apply_pending_external_import_monitor_snapshot_for_library(
                &facet,
                &scryer_domain::default_library_id_for_facet(&facet),
            )
            .await
            .unwrap()
    });
    tokio::time::timeout(std::time::Duration::from_secs(30), entered.wait())
        .await
        .unwrap();
    // The title row is committed, but derived link reconciliation is still blocked.
    assert_eq!(title_updated_events(&app, &title.id).await.len(), before);
    assert!(
        app.runtime
            .acquisition
            .acquisition_wake
            .notified()
            .now_or_never()
            .is_none()
    );
    tokio::time::timeout(std::time::Duration::from_secs(30), release.wait())
        .await
        .unwrap();
    let report = tokio::time::timeout(std::time::Duration::from_secs(30), task)
        .await
        .unwrap()
        .unwrap();
    assert!(!report.has_failures());
    assert_eq!(
        title_updated_events(&app, &title.id).await.len(),
        before + 1
    );
    assert!(
        app.runtime
            .acquisition
            .acquisition_wake
            .notified()
            .now_or_never()
            .is_some()
    );
}

#[tokio::test]
async fn external_import_monitor_snapshot_cleanup_failure_leaves_inert_rows() {
    let (app, user, titles, snapshots) = snapshot_test_app();
    let facet = MediaFacet::Movie;
    let library = scryer_domain::default_library_id_for_facet(&facet);
    let title = snapshot_test_title(&app, &user, facet.clone(), "201").await;
    snapshot_test_chunk(&snapshots, &facet, 0, snapshot_test_line(&facet, "201")).await;
    snapshots.fail_cleanup.store(true, Ordering::SeqCst);
    let report = app
        .apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
        .await
        .unwrap();
    assert!(report.claimed && report.cleanup_failed);
    assert_eq!(snapshots.chunks.lock().await.len(), 1);
    app.set_title_monitored(&user, &title.id, false)
        .await
        .unwrap();
    assert!(
        !app.apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
            .await
            .unwrap()
            .claimed
    );
    assert!(
        !titles
            .get_by_id(&title.id)
            .await
            .unwrap()
            .unwrap()
            .monitored
    );
    let mut other_library = snapshots.chunks.lock().await[0].clone();
    other_library.session_id = "external-import-monitor-apply-consumed:6f74686572:attempt".into();
    let mut other_facet = snapshots.chunks.lock().await[0].clone();
    other_facet.facet = MediaFacet::Anime;
    snapshots
        .chunks
        .lock()
        .await
        .extend([other_library.clone(), other_facet.clone()]);
    snapshots.fail_cleanup.store(false, Ordering::SeqCst);
    assert!(
        !app.apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
            .await
            .unwrap()
            .has_failures()
    );
    assert_eq!(
        *snapshots.chunks.lock().await,
        vec![other_library, other_facet]
    );
}

#[tokio::test]
async fn external_import_monitor_snapshot_claim_failure_writes_nothing() {
    let (app, user, titles, snapshots) = snapshot_test_app();
    let facet = MediaFacet::Movie;
    let library = scryer_domain::default_library_id_for_facet(&facet);
    let title = snapshot_test_title(&app, &user, facet.clone(), "301").await;
    snapshot_test_chunk(&snapshots, &facet, 0, snapshot_test_line(&facet, "301")).await;
    snapshots.fail_claim.store(true, Ordering::SeqCst);
    assert!(
        app.apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
            .await
            .is_err()
    );
    assert!(
        !titles
            .get_by_id(&title.id)
            .await
            .unwrap()
            .unwrap()
            .monitored
    );
    assert_eq!(
        snapshots.chunks.lock().await[0].session_id,
        crate::external_import_monitor_apply_session_id_for_library(&library)
    );
}

#[tokio::test]
async fn external_import_monitor_snapshot_read_failure_discards_unread_remainder() {
    let (app, user, titles, snapshots) = snapshot_test_app();
    let facet = MediaFacet::Movie;
    let library = scryer_domain::default_library_id_for_facet(&facet);
    let first = snapshot_test_title(&app, &user, facet.clone(), "401").await;
    let last = snapshot_test_title(&app, &user, facet.clone(), "402").await;
    for index in 0..5 {
        snapshot_test_chunk(
            &snapshots,
            &facet,
            index,
            snapshot_test_line(&facet, if index == 4 { "402" } else { "401" }),
        )
        .await;
    }
    *snapshots.fail_reads_after.lock().await = Some(3);
    let report = app
        .apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
        .await
        .unwrap();
    assert_eq!(report.unprocessed_chunks, 1);
    assert_eq!(report.failed_entries, 0);
    assert!(
        titles
            .get_by_id(&first.id)
            .await
            .unwrap()
            .unwrap()
            .monitored
    );
    assert!(!titles.get_by_id(&last.id).await.unwrap().unwrap().monitored);
    assert!(snapshots.chunks.lock().await.is_empty());
}

#[tokio::test]
async fn external_import_monitor_snapshot_crash_after_claim_never_resumes() {
    for partial_write in [false, true] {
        let (app, user, titles, snapshots) = snapshot_test_app();
        let facet = MediaFacet::Movie;
        let library = scryer_domain::default_library_id_for_facet(&facet);
        let first = snapshot_test_title(&app, &user, facet.clone(), "501").await;
        let last = snapshot_test_title(&app, &user, facet.clone(), "502").await;
        snapshot_test_chunk(
            &snapshots,
            &facet,
            0,
            [
                snapshot_test_line(&facet, "501"),
                snapshot_test_line(&facet, "502"),
            ]
            .join("\n"),
        )
        .await;
        let source = crate::external_import_monitor_apply_session_id_for_library(&library);
        let key: String = library
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let consumed = format!("external-import-monitor-apply-consumed:{key}:interrupted");
        assert_eq!(
            snapshots
                .claim_external_import_monitor_snapshot(&source, &consumed, facet.clone())
                .await
                .unwrap(),
            1
        );
        if partial_write {
            titles.update_monitored(&first.id, true).await.unwrap();
            app.set_title_monitored(&user, &first.id, false)
                .await
                .unwrap();
        }
        // A fresh runtime over the same repositories models restart after the durable claim.
        let (mut restarted, _) = bootstrap();
        restarted.services.catalog.titles = titles.clone();
        restarted
            .services
            .workflow
            .external_import_monitor_snapshots = snapshots.clone();
        assert!(
            !restarted
                .apply_pending_external_import_monitor_snapshot_for_library(&facet, &library)
                .await
                .unwrap()
                .claimed
        );
        assert!(
            !titles
                .get_by_id(&first.id)
                .await
                .unwrap()
                .unwrap()
                .monitored
        );
        assert!(!titles.get_by_id(&last.id).await.unwrap().unwrap().monitored);
        assert!(snapshots.chunks.lock().await.is_empty());
    }
}

#[tokio::test]
async fn external_import_monitor_snapshot_emits_title_updated_without_actor() {
    let (app, user) = bootstrap();
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
    let app = app.with_test_overrides(|services| {
        services.with_external_import_monitor_snapshots(snapshots.clone())
    });

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Snapshot Monitor Fixture".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb".to_string(), "4242".to_string())],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");
    app.create_episode(
        &user,
        title.id.clone(),
        Some(collection.id),
        "standard".into(),
        Some("1".into()),
        Some("1".into()),
        Some("Pilot".into()),
        Some("Pilot".into()),
        None,
        Some(1_200),
        false,
        false,
    )
    .await
    .expect("create episode");

    append_series_monitor_snapshot_chunk(
        &app,
        &user,
        MediaFacet::Series,
        vec![ExternalImportMonitorSeriesEntry {
            title: None,
            tvdb_id: Some("4242".to_string()),
            path: None,
            monitored: false,
            seasons: vec![],
            episodes: vec![],
        }],
    )
    .await;

    let applied = app
        .apply_pending_external_import_monitor_snapshot_for_facet(&MediaFacet::Series)
        .await
        .expect("apply monitor snapshot");

    assert!(applied);
    let events = title_updated_events(&app, &title.id).await;
    assert_eq!(events.len(), 1);
    assert!(events.iter().all(|event| event.actor_user_id.is_none()));

    append_series_monitor_snapshot_chunk(
        &app,
        &user,
        MediaFacet::Series,
        vec![ExternalImportMonitorSeriesEntry {
            title: None,
            tvdb_id: Some("4242".to_string()),
            path: None,
            monitored: false,
            seasons: vec![],
            episodes: vec![],
        }],
    )
    .await;

    let reapplied = app
        .apply_pending_external_import_monitor_snapshot_for_facet(&MediaFacet::Series)
        .await
        .expect("reapply monitor snapshot");

    assert!(reapplied);
    let replay_events = title_updated_events(&app, &title.id).await;
    assert_eq!(replay_events.len(), 1);
    assert!(
        replay_events
            .iter()
            .all(|event| event.actor_user_id.is_none())
    );
}

#[tokio::test]
async fn external_import_monitor_snapshot_applies_series_child_monitoring() {
    let (app, user) = bootstrap();
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
    let app = app.with_test_overrides(|services| {
        services.with_external_import_monitor_snapshots(snapshots.clone())
    });

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Snapshot Child Monitor Fixture".into(),
                facet: MediaFacet::Series,
                monitored: false,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb".to_string(), "5252".to_string())],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");
    app.create_episode(
        &user,
        title.id.clone(),
        Some(collection.id),
        "standard".into(),
        Some("1".into()),
        Some("1".into()),
        Some("Pilot".into()),
        Some("Pilot".into()),
        None,
        Some(1_200),
        false,
        false,
    )
    .await
    .expect("create episode");

    append_series_monitor_snapshot_chunk(
        &app,
        &user,
        MediaFacet::Series,
        vec![ExternalImportMonitorSeriesEntry {
            title: None,
            tvdb_id: Some("5252".to_string()),
            path: None,
            monitored: true,
            seasons: vec![],
            episodes: vec![],
        }],
    )
    .await;

    let applied = app
        .apply_pending_external_import_monitor_snapshot_for_facet(&MediaFacet::Series)
        .await
        .expect("apply monitor snapshot");

    assert!(applied);
    let stored_title = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists");
    let collections = app
        .services
        .catalog
        .shows
        .list_collections_for_title(&title.id)
        .await
        .expect("list collections");
    let episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes");

    assert!(stored_title.monitored);
    assert!(collections.iter().any(|collection| collection.monitored));
    assert!(episodes.iter().any(|episode| episode.monitored));
}

#[tokio::test]
async fn external_import_monitor_snapshot_emits_title_updated_for_child_only_changes() {
    let (app, user) = bootstrap();
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
    let app = app.with_test_overrides(|services| {
        services.with_external_import_monitor_snapshots(snapshots.clone())
    });

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Snapshot Child Activity Fixture".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb".to_string(), "6262".to_string())],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");
    let episode = app
        .create_episode(
            &user,
            title.id.clone(),
            Some(collection.id),
            "standard".into(),
            Some("1".into()),
            Some("1".into()),
            Some("Pilot".into()),
            Some("Pilot".into()),
            None,
            Some(1_200),
            false,
            false,
        )
        .await
        .expect("create episode");
    app.set_episode_monitored(&user, &episode.id, false)
        .await
        .expect("disable episode");

    let events_before_apply = title_updated_events(&app, &title.id).await.len();

    append_series_monitor_snapshot_chunk(
        &app,
        &user,
        MediaFacet::Series,
        vec![ExternalImportMonitorSeriesEntry {
            title: None,
            tvdb_id: Some("6262".to_string()),
            path: None,
            monitored: true,
            seasons: vec![ExternalImportMonitorSeasonEntry {
                season_number: 1,
                monitored: true,
            }],
            episodes: vec![ExternalImportMonitorEpisodeEntry {
                tvdb_id: None,
                season_number: 1,
                episode_number: 1,
                monitored: true,
            }],
        }],
    )
    .await;

    let applied = app
        .apply_pending_external_import_monitor_snapshot_for_facet(&MediaFacet::Series)
        .await
        .expect("apply monitor snapshot");

    assert!(applied);
    let updated_episode = app
        .get_episode(&user, &episode.id)
        .await
        .expect("get episode")
        .expect("episode exists");
    assert!(updated_episode.monitored);

    let events_after_apply = title_updated_events(&app, &title.id).await;
    assert_eq!(events_after_apply.len(), events_before_apply + 1);
    assert!(
        events_after_apply
            .last()
            .expect("latest event")
            .actor_user_id
            .is_none()
    );
}

#[tokio::test]
async fn external_import_monitor_snapshot_enables_collection_for_monitored_episode_override() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions,
        pending_releases,
        wanted_items.clone(),
    );
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
    let app = app.with_test_overrides(|services| {
        services.with_external_import_monitor_snapshots(snapshots.clone())
    });

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Snapshot Episode Override Fixture".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb".to_string(), "7373".to_string())],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Series)
        .await;

    let collection = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season One".into()),
            None,
            Some("1".into()),
            Some("12".into()),
        )
        .await
        .expect("create collection");
    let episode = app
        .create_episode(
            &user,
            title.id.clone(),
            Some(collection.id.clone()),
            "standard".into(),
            Some("1".into()),
            Some("1".into()),
            Some("Pilot".into()),
            Some("Pilot".into()),
            None,
            Some(1_200),
            false,
            false,
        )
        .await
        .expect("create episode");
    app.set_collection_monitored(
        &user,
        &collection.id,
        false,
        scryer_domain::EpisodeSkipPolicy::NONE,
    )
    .await
    .expect("disable collection");

    append_series_monitor_snapshot_chunk(
        &app,
        &user,
        MediaFacet::Series,
        vec![ExternalImportMonitorSeriesEntry {
            title: None,
            tvdb_id: Some("7373".to_string()),
            path: None,
            monitored: false,
            seasons: vec![],
            episodes: vec![ExternalImportMonitorEpisodeEntry {
                tvdb_id: None,
                season_number: 1,
                episode_number: 1,
                monitored: true,
            }],
        }],
    )
    .await;

    let applied = app
        .apply_pending_external_import_monitor_snapshot_for_facet(&MediaFacet::Series)
        .await
        .expect("apply monitor snapshot");

    assert!(applied);
    // The snapshot reconciles monitoring state; acquisition targets are
    // derived from that state, no wanted rows are materialized on apply.
    let updated_collection = app
        .get_collection(&user, &collection.id)
        .await
        .expect("get collection")
        .expect("collection exists");
    let updated_episode = app
        .get_episode(&user, &episode.id)
        .await
        .expect("get episode")
        .expect("episode exists");
    assert!(updated_collection.monitored);
    assert!(updated_episode.monitored);
}

// ---------------------------------------------------------------------------
// Title tags (registry-gated user tags)
// ---------------------------------------------------------------------------

/// A movie title in the default movie library, plus the tags it should carry.
async fn create_tagged_movie(app: &AppUseCase, actor: &User, name: &str) -> Title {
    app.add_title(
        actor,
        NewTitle {
            name: name.to_string(),
            facet: MediaFacet::Movie,
            monitored: true,
            ..Default::default()
        },
    )
    .await
    .expect("title should be created")
}

/// A minimal enabled delay profile whose only interesting field is its tag list.
fn tagged_delay_profile(tags: Vec<String>) -> crate::DelayProfile {
    crate::DelayProfile {
        id: "profile-one".to_string(),
        name: "Tagged".to_string(),
        usenet_delay_minutes: 0,
        torrent_delay_minutes: 0,
        preferred_protocol: crate::PreferredProtocol::Usenet,
        min_age_minutes: 0,
        bypass_score_threshold: None,
        enable_usenet: true,
        enable_torrent: true,
        bypass_if_highest_quality: false,
        applies_to_facets: StoredFacets::default(),
        tags,
        library_ids: Vec::new(),
        priority: 0,
        enabled: true,
    }
}

#[tokio::test]
async fn a_delay_profile_naming_an_unknown_facet_is_refused() {
    let (app, user) = bootstrap();
    for facets in [vec!["unknown"], vec!["movie", "unknown"], vec![""]] {
        let mut profile = tagged_delay_profile(Vec::new());
        profile.applies_to_facets = StoredFacets::read(facets);
        assert_refused(
            app.upsert_delay_profile(&user, profile).await,
            crate::DelayProfileRefusal::FacetInvalid,
        );
    }
    assert!(app.get_delay_profiles(&user).await.unwrap().is_empty());
}

#[tokio::test]
async fn editing_a_delay_profile_with_unreadable_facets_never_applies_it_to_every_facet() {
    let (app, user) = bootstrap();
    let mut unreadable = tagged_delay_profile(Vec::new());
    unreadable.applies_to_facets = StoredFacets::read(["unknown"]);
    app.services
        .config
        .delay_profiles
        .save_many(vec![unreadable])
        .await
        .expect("fixture profile is stored");
    let stored = async |id: &str| {
        let profiles = app.get_delay_profiles(&user).await.unwrap();
        profiles.into_iter().find(|it| it.id == id).unwrap()
    };

    // Another profile can still be edited.
    let mut other = tagged_delay_profile(Vec::new());
    other.id = "profile-two".to_string();
    app.upsert_delay_profile(&user, other)
        .await
        .expect("another profile saves");
    assert!(stored("profile-two").await.applies_to_facets.is_empty());

    // Clients see no facets and send none back.
    let mut edit = tagged_delay_profile(Vec::new());
    assert_refused(
        app.upsert_delay_profile(&user, edit.clone()).await,
        crate::DelayProfileRefusal::FacetsUnreadable,
    );
    edit.enabled = false;
    edit.name = "Renamed".to_string();
    app.upsert_delay_profile(&user, edit.clone())
        .await
        .expect("the profile can be edited while off");
    let kept = stored("profile-one").await;
    assert_eq!(kept.name, "Renamed");
    assert_eq!(
        kept.applies_to_facets.to_strings(),
        vec!["unknown".to_string()]
    );

    // Choosing facets makes it a normal profile again.
    edit.enabled = true;
    edit.applies_to_facets = StoredFacets::read(["movie"]);
    app.upsert_delay_profile(&user, edit)
        .await
        .expect("a profile with chosen facets saves");
    let chosen = stored("profile-one").await;
    assert!(chosen.enabled);
    assert_eq!(
        chosen.applies_to_facets.to_strings(),
        vec!["movie".to_string()]
    );
}

#[tokio::test]
async fn an_edit_that_does_not_choose_facets_keeps_the_ones_this_build_cannot_read() {
    let (app, user) = bootstrap();
    let edited = async |stored: &[&str], enabled: bool, submitted: &[&str], on: bool| {
        let mut profile = tagged_delay_profile(Vec::new());
        profile.applies_to_facets = StoredFacets::read(stored.iter().copied());
        profile.enabled = enabled;
        app.services
            .config
            .delay_profiles
            .save_many(vec![profile.clone()])
            .await
            .expect("fixture profile is stored");
        profile.name = "Renamed".to_string();
        profile.applies_to_facets = StoredFacets::read(submitted.iter().copied());
        profile.enabled = on;
        app.upsert_delay_profile(&user, profile)
            .await
            .expect("the edit saves");
        let saved = app.get_delay_profiles(&user).await.unwrap().remove(0);
        assert_eq!(saved.name, "Renamed");
        (saved.applies_to_facets.to_strings(), saved.enabled)
    };
    let names = |facets: &[&str]| {
        facets
            .iter()
            .map(|it| (*it).to_string())
            .collect::<Vec<_>>()
    };
    // The known facets come back as shown: nothing was chosen.
    assert_eq!(
        edited(&["unknown", "movie"], true, &["movie"], true).await,
        (names(&["unknown", "movie"]), true)
    );
    // Another choice replaces the list.
    assert_eq!(
        edited(&["unknown", "movie"], true, &["movie", "anime"], true).await,
        (names(&["movie", "anime"]), true)
    );
    // An unreadable profile is shown as off. Sending that back is not the
    // operator turning it off.
    assert_eq!(
        edited(&["unknown"], true, &[], false).await,
        (names(&["unknown"]), true)
    );
    assert_eq!(
        edited(&["unknown"], false, &[], false).await,
        (names(&["unknown"]), false)
    );
    assert_eq!(
        edited(&["unknown"], true, &["movie"], false).await,
        (names(&["movie"]), false)
    );
}

fn assert_refused(
    result: crate::AppResult<crate::DelayProfile>,
    refusal: crate::DelayProfileRefusal,
) {
    let error = result.expect_err("the profile is refused");
    assert_eq!(error.reason(), Some(refusal.code()));
}

async fn stored_title_tags(app: &AppUseCase, title_id: &str) -> Vec<String> {
    stored_title(app, title_id).await.tags
}

async fn stored_title(app: &AppUseCase, title_id: &str) -> Title {
    app.services
        .catalog
        .titles
        .get_by_id(title_id)
        .await
        .expect("title should load")
        .expect("title should exist")
}

/// Settings carrying only these labels, as a whole-bag tag write did.
fn labels_settings(labels: &[&str]) -> scryer_domain::TitleSettingsPatch {
    scryer_domain::TitleSettings {
        labels: labels.iter().map(|label| (*label).to_string()).collect(),
        options: scryer_domain::TitleOptions::default(),
    }
    .into()
}

/// A change to the monitor type alone.
fn monitor_settings(monitor_type: MonitorType) -> scryer_domain::TitleSettingsPatch {
    scryer_domain::TitleSettingsPatch {
        monitor_type: Some(Some(monitor_type)),
        ..Default::default()
    }
}

/// Creation is the third door into the bag. A title that could be *born*
/// carrying an undefined label would leave membership the registry never
/// authorized, exactly what the update gate exists to prevent.
#[tokio::test]
async fn creating_a_title_refuses_a_label_the_registry_does_not_define() {
    let (app, user) = bootstrap();

    let error = app
        .add_title(
            &user,
            NewTitle {
                name: "Born Untagged".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec!["not defined".to_string()],
                ..Default::default()
            },
        )
        .await
        .expect_err("an unregistered label must be refused at creation");
    assert!(
        error.to_string().contains("not defined"),
        "the refusal must name the label: {error}"
    );

    // Reserved structured entries are how the add flow stores per-title
    // options, so they pass the gate untouched.
    let with_options = app
        .add_title(
            &user,
            NewTitle {
                name: "Born With Options".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                options: scryer_domain::TitleOptions::from_tag_bag(&[
                    "scryer:monitor-type:all".to_string()
                ]),
                ..Default::default()
            },
        )
        .await
        .expect("a reserved entry is not a user tag and is not gated");
    assert!(with_options.tags.is_empty(), "{:?}", with_options.tags);
    assert_eq!(
        with_options.options.monitor_type,
        Some(MonitorType::AllEpisodesWithoutMovies)
    );

    // The same creation succeeds once an administrator defines the tag.
    app.create_title_tag_definition(&user, "not defined", None)
        .await
        .expect("tag should be defined");
    let created = app
        .add_title(
            &user,
            NewTitle {
                name: "Born Tagged".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec!["Not Defined".to_string()],
                ..Default::default()
            },
        )
        .await
        .expect("a defined label is accepted at creation");
    assert_eq!(created.tags, vec!["not defined".to_string()]);
}

#[tokio::test]
async fn the_raw_tag_write_refuses_a_label_the_registry_does_not_define() {
    let (app, user) = bootstrap();
    let title = create_tagged_movie(&app, &user, "Registry Gate").await;

    let error = app
        .update_title_metadata(
            &user,
            &title.id,
            None,
            None,
            Some(labels_settings(&["not defined"])),
        )
        .await
        .expect_err("an unregistered label must be refused");
    assert!(
        error.to_string().contains("not defined"),
        "the refusal must name the label: {error}"
    );
    assert!(stored_title_tags(&app, &title.id).await.is_empty());

    // The same write succeeds once an administrator defines the tag.
    app.create_title_tag_definition(&user, "not defined", None)
        .await
        .expect("tag should be defined");
    let updated = app
        .update_title_metadata(
            &user,
            &title.id,
            None,
            None,
            Some(labels_settings(&["not defined"])),
        )
        .await
        .expect("a defined label is accepted");
    assert_eq!(updated.tags, vec!["not defined".to_string()]);
}

#[tokio::test]
async fn the_tag_patch_refuses_the_reserved_namespace_and_undefined_labels() {
    let (app, user) = bootstrap();
    let title = create_tagged_movie(&app, &user, "Reserved Namespace").await;
    app.update_title_metadata(
        &user,
        &title.id,
        None,
        None,
        Some(monitor_settings(MonitorType::AllEpisodes)),
    )
    .await
    .expect("structured settings entries stay writable");

    // A reserved entry cannot be applied as if it were a user tag, and it
    // cannot be stripped through the tag door either.
    let reserved = app
        .update_title_tags(
            &user,
            std::slice::from_ref(&title.id),
            &["scryer:monitor-type:none".to_string()],
            &[],
        )
        .await
        .expect_err("the reserved prefix must be refused");
    assert!(reserved.to_string().contains("scryer:"), "{reserved}");

    let undefined = app
        .update_title_tags(
            &user,
            std::slice::from_ref(&title.id),
            &["keep".to_string()],
            &[],
        )
        .await
        .expect_err("an undefined label must be refused");
    assert!(undefined.to_string().contains("keep"), "{undefined}");

    let stored = stored_title(&app, &title.id).await;
    assert!(stored.tags.is_empty(), "{:?}", stored.tags);
    assert_eq!(stored.options.monitor_type, Some(MonitorType::AllEpisodes));
}

#[tokio::test]
async fn the_tag_patch_preserves_structured_entries_and_emits_one_event_per_title() {
    let (app, user) = bootstrap();
    let title = create_tagged_movie(&app, &user, "Patch Preserves").await;
    app.update_title_metadata(
        &user,
        &title.id,
        None,
        None,
        Some(monitor_settings(MonitorType::AllEpisodes)),
    )
    .await
    .expect("set a structured entry");
    for label in ["keep", "needs review"] {
        app.create_title_tag_definition(&user, label, None)
            .await
            .expect("tag should be defined");
    }

    let updated = app
        .update_title_tags(
            &user,
            std::slice::from_ref(&title.id),
            &["Keep".to_string(), " Needs  Review ".to_string()],
            &[],
        )
        .await
        .expect("tags should apply");
    assert_eq!(updated.len(), 1);
    assert_eq!(
        updated[0].tags,
        vec!["keep".to_string(), "needs review".to_string()],
        "the labels arrive normalized"
    );
    assert_eq!(
        updated[0].options.monitor_type,
        Some(MonitorType::AllEpisodes),
        "the setting survives a label patch"
    );

    // Removing one leaves the other and the structured entry alone.
    app.update_title_tags(
        &user,
        std::slice::from_ref(&title.id),
        &[],
        &["needs review".to_string()],
    )
    .await
    .expect("tags should be removed");
    let stored = stored_title(&app, &title.id).await;
    assert_eq!(stored.tags, vec!["keep".to_string()]);
    assert_eq!(stored.options.monitor_type, Some(MonitorType::AllEpisodes));

    // One title-updated event per patch call, so the catalog refreshes once.
    let events = title_updated_events(&app, &title.id).await;
    assert_eq!(events.len(), 3, "one per metadata write plus one per patch");
}

#[tokio::test]
async fn a_bulk_tag_patch_writes_nothing_when_one_library_is_denied() {
    let (app, admin) = bootstrap();
    app.create_title_tag_definition(&admin, "keep", None)
        .await
        .expect("tag should be defined");

    let allowed_title = create_tagged_movie(&app, &admin, "Allowed Movie").await;
    let restricted_library = app
        .create_library(
            &admin,
            MediaFacet::Movie,
            "Restricted Movies".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/RestrictedMovies".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("restricted library should be created");
    let restricted_title = app
        .create_title_without_hydration_in_library(
            &admin,
            NewTitle {
                name: "Restricted Movie".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
            restricted_library.id.clone(),
        )
        .await
        .expect("restricted title should be created")
        .title;

    // The editor manages the default libraries only; the restricted library is
    // deliberately absent from the grant list.
    let (created_editor, editor) = create_authenticated_user(
        &app,
        &admin,
        "tag-editor",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
        ],
    )
    .await;
    app.set_user_library_permissions(
        &admin,
        &created_editor.id,
        test_library_grants_from_presets(&[
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
        ]),
    )
    .await
    .expect("grants should apply");

    let error = app
        .update_title_tags(
            &editor,
            &[allowed_title.id.clone(), restricted_title.id.clone()],
            &["keep".to_string()],
            &[],
        )
        .await
        .expect_err("a denied library must refuse the whole batch");
    assert!(
        matches!(
            error,
            AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
        ),
        "{error}"
    );

    // All-or-nothing: the title the editor *could* manage is untouched too.
    assert!(
        stored_title_tags(&app, &allowed_title.id).await.is_empty(),
        "a partially authorized batch must write nothing"
    );
    assert!(
        stored_title_tags(&app, &restricted_title.id)
            .await
            .is_empty()
    );
}

/// A series title plus one series movie linked to it, which is the smallest
/// shape the link-tag patch needs: the link carries the bag, the series carries
/// the library the permission is checked against.
async fn create_series_with_movie(
    app: &AppUseCase,
    actor: &User,
    name: &str,
) -> (Title, scryer_domain::SeriesMovieLink) {
    let series = app
        .add_title(
            actor,
            NewTitle {
                name: name.to_string(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("series should be created");
    let link = app
        .services
        .catalog
        .shows
        .upsert_series_movie_link(test_series_movie_link(
            &series.id,
            &format!("{name} Movie"),
            Some(2024),
            None,
            None,
        ))
        .await
        .expect("series movie link should be created");
    (series, link)
}

async fn stored_series_movie_tags(app: &AppUseCase, link_id: &str) -> Vec<String> {
    app.services
        .catalog
        .shows
        .get_series_movie_link_by_id(link_id)
        .await
        .expect("link should load")
        .expect("link should exist")
        .tags
}

#[tokio::test]
async fn the_series_movie_tag_patch_gates_on_the_registry_and_patches_the_link() {
    let (app, user) = bootstrap();
    app.create_title_tag_definition(&user, "keep", None)
        .await
        .expect("tag should be defined");
    let (series, link) = create_series_with_movie(&app, &user, "Tagged Series").await;

    let refused = app
        .update_series_movie_tags(
            &user,
            std::slice::from_ref(&link.id),
            &["never defined".to_string()],
            &[],
        )
        .await
        .expect_err("an undefined label must be refused");
    assert!(
        matches!(
            refused,
            AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. }
        ),
        "{refused}"
    );
    assert!(stored_series_movie_tags(&app, &link.id).await.is_empty());

    let updated = app
        .update_series_movie_tags(
            &user,
            std::slice::from_ref(&link.id),
            &["  KEEP  ".to_string()],
            &[],
        )
        .await
        .expect("a defined label should apply");
    assert_eq!(updated.len(), 1);
    // The label is normalized on the way in, exactly as it is for a title.
    assert_eq!(updated[0].tags, vec!["keep".to_string()]);
    assert_eq!(
        stored_series_movie_tags(&app, &link.id).await,
        vec!["keep".to_string()]
    );

    // The series title itself is untouched: a series movie's tags are its own.
    // The series keeps only the monitoring default it was added with.
    assert!(series.tags.is_empty(), "{:?}", series.tags);
    assert_eq!(
        series.options.monitor_type,
        Some(MonitorType::FutureEpisodes)
    );
    let stored_series = stored_title(&app, &series.id).await;
    assert_eq!(stored_series.tags, series.tags);
    assert_eq!(stored_series.options, series.options);

    app.update_series_movie_tags(
        &user,
        std::slice::from_ref(&link.id),
        &[],
        &["keep".to_string()],
    )
    .await
    .expect("removal should apply");
    assert!(stored_series_movie_tags(&app, &link.id).await.is_empty());
}

#[tokio::test]
async fn a_series_movie_tag_patch_needs_title_rights_on_the_parent_series_library() {
    let (app, admin) = bootstrap();
    app.create_title_tag_definition(&admin, "keep", None)
        .await
        .expect("tag should be defined");
    let (_, link) = create_series_with_movie(&app, &admin, "Guarded Series").await;

    let (_, viewer) = create_authenticated_user(
        &app,
        &admin,
        "series-movie-viewer",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;

    let error = app
        .update_series_movie_tags(
            &viewer,
            std::slice::from_ref(&link.id),
            &["keep".to_string()],
            &[],
        )
        .await
        .expect_err("a viewer must not tag a series movie");
    assert!(
        matches!(
            error,
            AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
        ),
        "{error}"
    );
    assert!(stored_series_movie_tags(&app, &link.id).await.is_empty());
}

#[tokio::test]
async fn renaming_a_tag_rewrites_titles_and_delay_profiles() {
    let (app, user) = bootstrap();
    let definition = app
        .create_title_tag_definition(&user, "Keep", Some("  hold on to this  ".to_string()))
        .await
        .expect("tag should be defined");
    assert_eq!(definition.label, "keep");
    assert_eq!(definition.description.as_deref(), Some("hold on to this"));

    let first = create_tagged_movie(&app, &user, "Rename One").await;
    let second = create_tagged_movie(&app, &user, "Rename Two").await;
    app.update_title_tags(
        &user,
        &[first.id.clone(), second.id.clone()],
        &["keep".to_string()],
        &[],
    )
    .await
    .expect("tags should apply");

    app.upsert_delay_profile(&user, tagged_delay_profile(vec!["keep".to_string()]))
        .await
        .expect("delay profile should save");

    let renamed = app
        .update_title_tag_definition(&user, &definition.id, Some("Archive".to_string()), None)
        .await
        .expect("rename should apply");
    assert_eq!(renamed.definition.label, "archive");
    assert_eq!(renamed.counts.titles, 2);
    assert_eq!(renamed.counts.delay_profiles, 1);
    // No rules are configured in this fixture, so nothing references the old
    // label; the counts exist so the UI can warn that Rego is never rewritten.
    assert_eq!(renamed.counts.lifecycle_rule_sets, 0);
    assert_eq!(renamed.counts.release_rule_sets, 0);
    assert_eq!(renamed.counts.managed_tag_filters, 0);

    assert_eq!(
        stored_title_tags(&app, &first.id).await,
        vec!["archive".to_string()]
    );
    assert_eq!(
        stored_title_tags(&app, &second.id).await,
        vec!["archive".to_string()]
    );
    let profiles = app
        .get_delay_profiles(&user)
        .await
        .expect("delay profiles should load");
    assert_eq!(profiles[0].tags, vec!["archive".to_string()]);

    // The registry read reports the label and its live membership count.
    let registry = app
        .title_tag_definitions(&user)
        .await
        .expect("registry should load");
    assert_eq!(registry.len(), 1);
    assert_eq!(registry[0].definition.label, "archive");
    assert_eq!(registry[0].title_count, 2);
}

/// A read-only rule-set repository over a fixed list. The rename warning only
/// ever lists rule sets, so nothing else has to work.
struct FixedRuleSetRepo(Vec<scryer_domain::RuleSet>);

#[async_trait]
impl crate::ports::RuleSetRepository for FixedRuleSetRepo {
    async fn list_rule_sets(&self) -> AppResult<Vec<scryer_domain::RuleSet>> {
        Ok(self.0.clone())
    }
    async fn list_enabled_rule_sets(&self) -> AppResult<Vec<scryer_domain::RuleSet>> {
        Ok(self.0.iter().filter(|rule| rule.enabled).cloned().collect())
    }
    async fn get_rule_set(&self, id: &str) -> AppResult<Option<scryer_domain::RuleSet>> {
        Ok(self.0.iter().find(|rule| rule.id == id).cloned())
    }
    async fn create_rule_set(&self, _rule_set: &scryer_domain::RuleSet) -> AppResult<()> {
        Ok(())
    }
    async fn update_rule_set(&self, _rule_set: &scryer_domain::RuleSet) -> AppResult<()> {
        Ok(())
    }
    async fn delete_rule_set(&self, _id: &str) -> AppResult<()> {
        Ok(())
    }
    async fn get_rule_set_builder_model(&self, _id: &str) -> AppResult<Option<String>> {
        Ok(None)
    }
    async fn create_rule_set_with_builder_model(
        &self,
        _rule_set: &scryer_domain::RuleSet,
        _builder_model: Option<&str>,
    ) -> AppResult<()> {
        Ok(())
    }
    async fn update_rule_set_with_builder_model(
        &self,
        _rule_set: &scryer_domain::RuleSet,
        _builder_model: Option<&str>,
    ) -> AppResult<()> {
        Ok(())
    }
    async fn record_rule_set_history(
        &self,
        _rule_set_id: &str,
        _action: crate::RuleSetHistoryAction,
        _rego_source: Option<&str>,
        _actor_id: Option<&str>,
    ) -> AppResult<()> {
        Ok(())
    }
    async fn get_rule_set_by_managed_key(
        &self,
        key: &str,
    ) -> AppResult<Option<scryer_domain::RuleSet>> {
        Ok(self
            .0
            .iter()
            .find(|rule| rule.managed_key.as_deref() == Some(key))
            .cloned())
    }
    async fn delete_rule_set_by_managed_key(&self, _key: &str) -> AppResult<()> {
        Ok(())
    }
    async fn list_rule_sets_by_managed_key_prefix(
        &self,
        prefix: &str,
    ) -> AppResult<Vec<scryer_domain::RuleSet>> {
        Ok(self
            .0
            .iter()
            .filter(|rule| {
                rule.managed_key
                    .as_deref()
                    .is_some_and(|key| key.starts_with(prefix))
            })
            .cloned()
            .collect())
    }
}

fn fixture_rule_set(id: &str, rego_source: &str) -> scryer_domain::RuleSet {
    let now = Utc::now();
    scryer_domain::RuleSet {
        id: id.to_string(),
        name: id.to_string(),
        description: String::new(),
        rego_source: rego_source.to_string(),
        enabled: true,
        priority: 0,
        evaluation_phase: scryer_domain::RuleEvaluationPhase::Additional,
        exclusive_group: None,
        disabled_reason_code: None,
        disabled_reason: None,
        applied_facets: Default::default(),
        created_at: now,
        updated_at: now,
        is_managed: false,
        managed_key: None,
        managed_tag_filter: None,
        facet_scope: Default::default(),
        unreadable: Default::default(),
    }
}

/// A rename cannot rewrite a rule, so it has to say where the operator must go
/// and look. Rego sources and managed tag filters are two different places, and
/// one managed pack can be counted in both.
#[tokio::test]
async fn renaming_a_tag_counts_rego_references_and_managed_tag_filters_apart() {
    let (app, user) = bootstrap();
    let authored = fixture_rule_set(
        "ruleauthored",
        "package scryer.rules.ruleauthored\n\nblock { \"keep\" in input.context.tags }\n",
    );
    // A managed pack narrows itself by tag list, not by source text, so it is
    // counted for a reason the substring scan would never see. This one names
    // the label both ways, which is exactly the case the split counts exist for.
    let managed = scryer_domain::RuleSet {
        id: "rulemanaged".to_string(),
        is_managed: true,
        managed_key: Some("locale-pack-one".to_string()),
        managed_tag_filter: Some(vec!["keep".to_string()]),
        ..fixture_rule_set(
            "rulemanaged",
            "package scryer.rules.rulemanaged\n\nblock { \"keep\" in input.context.tags }\n",
        )
    };
    let filter_only = scryer_domain::RuleSet {
        id: "rulefilteronly".to_string(),
        is_managed: true,
        managed_key: Some("locale-pack-two".to_string()),
        managed_tag_filter: Some(vec!["keep".to_string()]),
        ..fixture_rule_set("rulefilteronly", "package scryer.rules.rulefilteronly\n")
    };
    let app = app.with_test_overrides(|services| {
        services.with_rule_sets(Arc::new(FixedRuleSetRepo(vec![
            authored,
            managed,
            filter_only,
        ])))
    });

    let definition = app
        .create_title_tag_definition(&user, "keep", None)
        .await
        .expect("tag should be defined");
    let renamed = app
        .update_title_tag_definition(&user, &definition.id, Some("archive".to_string()), None)
        .await
        .expect("rename should apply");
    assert_eq!(renamed.definition.label, "archive");
    assert_eq!(renamed.counts.release_rule_sets, 2);
    assert_eq!(renamed.counts.managed_tag_filters, 2);
    assert_eq!(renamed.counts.lifecycle_rule_sets, 0);

    // The label is only reported, never rewritten: every rule still names it.
    let stored = app
        .list_rule_sets(&user)
        .await
        .expect("rule sets should load");
    assert_eq!(
        stored
            .iter()
            .filter(|rule_set| rule_set.rego_source.contains("keep"))
            .count(),
        2
    );
    assert_eq!(
        stored
            .iter()
            .filter(|rule_set| rule_set.managed_tag_filter == Some(vec!["keep".to_string()]))
            .count(),
        2
    );
}

#[tokio::test]
async fn deleting_a_tag_strips_it_from_titles_and_delay_profiles() {
    let (app, user) = bootstrap();
    let definition = app
        .create_title_tag_definition(&user, "keep", None)
        .await
        .expect("tag should be defined");
    let title = create_tagged_movie(&app, &user, "Delete Cleanup").await;
    app.update_title_metadata(
        &user,
        &title.id,
        None,
        None,
        Some(monitor_settings(MonitorType::AllEpisodes)),
    )
    .await
    .expect("set a structured entry");
    app.update_title_tags(
        &user,
        std::slice::from_ref(&title.id),
        &["keep".to_string()],
        &[],
    )
    .await
    .expect("tags should apply");
    app.upsert_delay_profile(
        &user,
        tagged_delay_profile(vec!["keep".to_string(), "other".to_string()]),
    )
    .await
    .expect("delay profile should save");

    let counts = app
        .delete_title_tag_definition(&user, &definition.id)
        .await
        .expect("delete should apply");
    assert_eq!(counts.titles, 1);
    assert_eq!(counts.delay_profiles, 1);

    let stored = stored_title(&app, &title.id).await;
    assert!(stored.tags.is_empty(), "{:?}", stored.tags);
    assert_eq!(
        stored.options.monitor_type,
        Some(MonitorType::AllEpisodes),
        "deleting a tag must not disturb the title's settings"
    );
    let profiles = app
        .get_delay_profiles(&user)
        .await
        .expect("delay profiles should load");
    assert_eq!(profiles[0].tags, vec!["other".to_string()]);
    assert!(
        app.title_tag_definitions(&user)
            .await
            .expect("registry should load")
            .is_empty()
    );
}

#[tokio::test]
async fn the_tag_patch_enforces_the_per_title_ceiling() {
    let (app, user) = bootstrap();
    let title = create_tagged_movie(&app, &user, "Ceiling").await;

    let labels = (0..=crate::MAX_USER_TAGS_PER_TITLE)
        .map(|index| format!("tag {index}"))
        .collect::<Vec<_>>();
    for label in &labels {
        app.create_title_tag_definition(&user, label, None)
            .await
            .expect("tag should be defined");
    }

    app.update_title_tags(
        &user,
        std::slice::from_ref(&title.id),
        &labels[..crate::MAX_USER_TAGS_PER_TITLE],
        &[],
    )
    .await
    .expect("the ceiling itself is allowed");
    assert_eq!(
        stored_title_tags(&app, &title.id).await.len(),
        crate::MAX_USER_TAGS_PER_TITLE
    );

    let error = app
        .update_title_tags(
            &user,
            std::slice::from_ref(&title.id),
            &[labels[crate::MAX_USER_TAGS_PER_TITLE].clone()],
            &[],
        )
        .await
        .expect_err("one past the ceiling must be refused");
    assert!(
        error
            .to_string()
            .contains(&crate::MAX_USER_TAGS_PER_TITLE.to_string()),
        "{error}"
    );
    assert_eq!(
        stored_title_tags(&app, &title.id).await.len(),
        crate::MAX_USER_TAGS_PER_TITLE,
        "a refused patch leaves the bag as it was"
    );
}

/// A title that already carries more labels than the ceiling can still be
/// saved with as many or fewer, whole list or patch, and with no more.
#[tokio::test]
async fn a_title_over_the_label_ceiling_can_be_saved_without_growing() {
    let (app, user) = bootstrap();
    let title = create_tagged_movie(&app, &user, "Over Ceiling").await;
    let labels = (0..61)
        .map(|index| format!("tag {index:02}"))
        .collect::<Vec<_>>();
    for label in &labels {
        app.create_title_tag_definition(&user, label, None)
            .await
            .expect("tag should be defined");
    }
    let names = labels.iter().map(String::as_str).collect::<Vec<_>>();
    // Stored through the repository, as an import or an older release left it.
    app.services
        .catalog
        .titles
        .update_metadata(
            &title.id,
            None,
            None,
            Some(labels_settings(&names[..60])),
            None,
        )
        .await
        .expect("sixty labels are stored");

    let refused = app
        .update_title_metadata(&user, &title.id, None, None, Some(labels_settings(&names)))
        .await
        .expect_err("sixty-one labels are refused");
    assert_eq!(
        refused.validation_reason(),
        Some("CATALOG_TITLE_CARRY_MOST_TAGS")
    );
    let refused = app
        .update_title_tags(&user, std::slice::from_ref(&title.id), &labels[60..], &[])
        .await
        .expect_err("a patch that adds one is refused");
    assert_eq!(
        refused.validation_reason(),
        Some("CATALOG_TITLE_CARRY_MOST_TAGS")
    );
    assert_eq!(stored_title_tags(&app, &title.id).await.len(), 60);

    let same = app
        .update_title_metadata(
            &user,
            &title.id,
            Some("Renamed Over Ceiling".into()),
            None,
            Some(labels_settings(&names[..60])),
        )
        .await
        .expect("the same sixty labels are accepted");
    assert_eq!(same.name, "Renamed Over Ceiling");
    assert_eq!(same.tags, labels[..60]);

    let fewer = app
        .update_title_metadata(
            &user,
            &title.id,
            None,
            None,
            Some(labels_settings(&names[..59])),
        )
        .await
        .expect("fifty-nine labels are accepted");
    assert_eq!(fewer.tags, labels[..59]);
}

#[tokio::test]
async fn a_tag_patch_naming_a_label_on_both_sides_is_refused_before_any_write() {
    let (app, user) = bootstrap();
    let title = create_tagged_movie(&app, &user, "Both Sides").await;
    app.create_title_tag_definition(&user, "keep", None)
        .await
        .expect("definition");

    let error = app
        .update_title_tags(
            &user,
            std::slice::from_ref(&title.id),
            &["keep".to_string()],
            &["keep".to_string()],
        )
        .await
        .expect_err("a label on both sides is a contradiction");
    assert!(error.to_string().contains("keep"), "{error}");
    assert!(
        !stored_title_tags(&app, &title.id)
            .await
            .iter()
            .any(|tag| tag == "keep"),
        "nothing may be written when the patch contradicts itself"
    );
}

#[tokio::test]
async fn custom_release_names_survive_provider_hydration() {
    let (app, user) = bootstrap();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Primary Title".into(),
                facet: MediaFacet::Series,
                options: scryer_domain::TitleOptions::from_tag_bag(&[format!(
                    "{}Över Atlanten II",
                    scryer_domain::SEARCH_ALIASES_TAG_PREFIX
                )]),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let refreshed = app
        .services
        .catalog
        .titles
        .update_title_hydrated_metadata(
            &title.id,
            TitleMetadataUpdate {
                aliases: vec!["Provider Name".into()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(refreshed.custom_search_aliases(), vec!["Över Atlanten II"]);
    assert!(
        refreshed
            .with_custom_search_aliases()
            .aliases
            .contains(&"Över Atlanten II".into())
    );
}

/// A movie in the default movie library, created with `patch`, against a
/// settings store the test can read and seed directly.
async fn audio_override_fixture(
    name: &str,
    patch: TitleOptionsPatch,
) -> AppResult<(AppUseCase, User, Arc<StoredSettingsRepo>, Title)> {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user, _) = bootstrap_with_cutoff_projection_state(
        settings.clone(),
        Arc::new(StoredQualityProfileRepo::default()),
        Arc::new(MockMediaFileRepo::default()),
    );
    let created = app
        .create_title_without_hydration_with_options_patch_in_library(
            &user,
            NewTitle {
                name: name.to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
            scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            patch,
        )
        .await?;
    Ok((app, user, settings, created.title))
}

fn audio_codes(codes: &[&str]) -> Vec<String> {
    crate::normalize_required_audio_requirements(codes.iter().map(|code| code.to_string()))
}

#[tokio::test]
async fn preferred_audio_resolves_title_then_library_then_facet() {
    let (app, _, settings, title) =
        audio_override_fixture("Preferred Ladder", TitleOptionsPatch::default())
            .await
            .expect("title");
    let resolve = || {
        app.resolve_preferred_audio_languages(
            Some(&title.id),
            Some(&title.library_id),
            Some("movie"),
        )
    };
    assert_eq!(resolve().await.unwrap(), Vec::<String>::new());

    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            crate::PREFERRED_AUDIO_LANGUAGES_KEY,
            "movie",
            "[\"fr\"]",
        )
        .await;
    assert_eq!(resolve().await.unwrap(), audio_codes(&["fr"]), "facet");

    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            crate::PREFERRED_AUDIO_LANGUAGES_KEY,
            &title.library_id,
            "[\"de\"]",
        )
        .await;
    assert_eq!(resolve().await.unwrap(), audio_codes(&["de"]), "library");

    for (stored, expected) in [
        ("[\"original\", \"ja\"]", audio_codes(&["original", "ja"])),
        // An explicit null or an empty list on the title still inherits.
        ("null", audio_codes(&["de"])),
        ("[]", audio_codes(&["de"])),
    ] {
        settings
            .set_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                &title.id,
                stored,
            )
            .await;
        assert_eq!(resolve().await.unwrap(), expected, "title value {stored}");
    }
}

#[tokio::test]
async fn adding_a_title_stores_both_audio_overrides() {
    let (app, _, _, title) = audio_override_fixture(
        "Dubbed Harbor",
        TitleOptionsPatch {
            required_audio_languages: Some(Some(vec!["en".to_string()])),
            preferred_audio_languages: Some(Some(vec!["original".to_string(), "de".to_string()])),
            ..Default::default()
        },
    )
    .await
    .expect("title");

    assert_eq!(
        app.load_title_required_audio_override(&title.id)
            .await
            .unwrap(),
        Some(audio_codes(&["en"]))
    );
    assert_eq!(
        app.load_title_preferred_audio_override(&title.id)
            .await
            .unwrap(),
        Some(audio_codes(&["original", "de"]))
    );
}

#[tokio::test]
async fn an_add_that_reuses_a_title_leaves_its_audio_overrides_alone() {
    let new_title = || NewTitle {
        name: "Reused Harbor".to_string(),
        facet: MediaFacet::Movie,
        monitored: true,
        external_ids: vec![ExternalId::new("tmdb".to_string(), "940117".to_string())],
        ..Default::default()
    };
    let (app, user, _, anchor) =
        audio_override_fixture("Unrelated Anchor", TitleOptionsPatch::default())
            .await
            .expect("title");
    let first = app
        .create_title_without_hydration_with_options_patch_in_library(
            &user,
            new_title(),
            anchor.library_id.clone(),
            TitleOptionsPatch {
                preferred_audio_languages: Some(Some(vec!["fr".to_string()])),
                ..Default::default()
            },
        )
        .await
        .expect("first add");
    assert!(!first.reused_existing);

    let second = app
        .create_title_without_hydration_with_options_patch_in_library(
            &user,
            new_title(),
            first.title.library_id.clone(),
            TitleOptionsPatch {
                required_audio_languages: Some(Some(vec!["en".to_string()])),
                preferred_audio_languages: Some(Some(vec!["de".to_string()])),
                ..Default::default()
            },
        )
        .await
        .expect("second add");
    assert!(second.reused_existing);
    assert_eq!(second.title.id, first.title.id);
    assert_eq!(
        app.load_title_required_audio_override(&first.title.id)
            .await
            .unwrap(),
        None
    );
    assert_eq!(
        app.load_title_preferred_audio_override(&first.title.id)
            .await
            .unwrap(),
        Some(audio_codes(&["fr"]))
    );
}

#[tokio::test]
async fn adding_a_title_that_inherits_writes_no_audio_override() {
    for patch in [
        TitleOptionsPatch::default(),
        TitleOptionsPatch {
            required_audio_languages: Some(None),
            preferred_audio_languages: Some(Some(Vec::new())),
            ..Default::default()
        },
    ] {
        let (app, _, settings, title) = audio_override_fixture("Inherit Harbor", patch)
            .await
            .expect("title");
        assert_eq!(
            settings
                .get_scoped_value(
                    SETTINGS_SCOPE_SYSTEM,
                    crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                    &title.id,
                )
                .await,
            None,
            "an inheriting preferred list leaves no row"
        );
        assert_eq!(
            app.load_title_required_audio_override(&title.id)
                .await
                .unwrap(),
            None
        );
    }
}

#[tokio::test]
async fn an_empty_required_override_requires_nothing_rather_than_inheriting() {
    let (app, _, _, title) = audio_override_fixture(
        "Silent Harbor",
        TitleOptionsPatch {
            required_audio_languages: Some(Some(Vec::new())),
            ..Default::default()
        },
    )
    .await
    .expect("title");
    assert_eq!(
        app.load_title_required_audio_override(&title.id)
            .await
            .unwrap(),
        Some(Vec::new())
    );
}

#[tokio::test]
async fn an_unknown_audio_language_is_refused_with_its_code() {
    let error = audio_override_fixture(
        "Unknown Harbor",
        TitleOptionsPatch {
            preferred_audio_languages: Some(Some(vec!["zzzzzz".to_string()])),
            ..Default::default()
        },
    )
    .await
    .err()
    .expect("an unknown code must be refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SettingsReason::parse),
        Some(crate::SettingsReason::AudioLanguageUnknown),
        "{error:?}"
    );
}

#[tokio::test]
async fn updating_audio_overrides_sets_and_clears_them() {
    let (app, user, settings, title) =
        audio_override_fixture("Update Harbor", TitleOptionsPatch::default())
            .await
            .expect("title");
    app.set_title_audio_language_overrides(
        &user,
        &title.id,
        &TitleOptionsPatch {
            required_audio_languages: Some(Some(vec!["ja".to_string()])),
            preferred_audio_languages: Some(Some(vec!["ja".to_string(), "en".to_string()])),
            ..Default::default()
        },
    )
    .await
    .expect("set");
    assert_eq!(
        app.load_title_preferred_audio_override(&title.id)
            .await
            .unwrap(),
        Some(audio_codes(&["ja", "en"]))
    );

    app.set_title_audio_language_overrides(
        &user,
        &title.id,
        &TitleOptionsPatch {
            preferred_audio_languages: Some(None),
            ..Default::default()
        },
    )
    .await
    .expect("clear");
    assert_eq!(
        settings
            .get_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                &title.id,
            )
            .await,
        None,
        "inherit removes the row"
    );
    assert_eq!(
        app.load_title_required_audio_override(&title.id)
            .await
            .unwrap(),
        Some(audio_codes(&["ja"])),
        "a field the patch omits is untouched"
    );
}

#[tokio::test]
async fn audio_overrides_need_manage_titles() {
    let (app, _, settings, title) =
        audio_override_fixture("Guarded Harbor", TitleOptionsPatch::default())
            .await
            .expect("title");
    let viewer = test_user_with_app_permissions("audio-viewer", AppPermissionMask::default());
    let error = app
        .set_title_audio_language_overrides(
            &viewer,
            &title.id,
            &TitleOptionsPatch {
                preferred_audio_languages: Some(Some(vec!["en".to_string()])),
                ..Default::default()
            },
        )
        .await
        .expect_err("a user without Manage Titles is refused");
    assert!(
        matches!(
            error,
            AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
        ),
        "{error:?}"
    );
    assert_eq!(
        settings
            .get_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                &title.id,
            )
            .await,
        None
    );
}

#[tokio::test]
async fn deleting_a_title_prunes_only_its_own_per_title_settings() {
    let (app, user, settings, doomed) = audio_override_fixture(
        "Pruned Harbor",
        TitleOptionsPatch {
            required_audio_languages: Some(Some(vec!["en".to_string()])),
            preferred_audio_languages: Some(Some(vec!["fr".to_string()])),
            ..Default::default()
        },
    )
    .await
    .expect("title");
    let kept = app
        .create_title_without_hydration_with_options_patch_in_library(
            &user,
            NewTitle {
                name: "Kept Harbor".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
            doomed.library_id.clone(),
            TitleOptionsPatch {
                required_audio_languages: Some(Some(vec!["de".to_string()])),
                ..Default::default()
            },
        )
        .await
        .expect("kept title")
        .title;
    let put = |key: &'static str, scope_id: String, json: &'static str| {
        let settings = settings.clone();
        async move {
            settings
                .upsert_setting_json(
                    SETTINGS_SCOPE_SYSTEM,
                    key,
                    Some(scope_id),
                    json.to_string(),
                    "test",
                    None,
                )
                .await
                .expect("seed setting");
        }
    };
    put(
        crate::TITLE_METADATA_LANGUAGE_OVERRIDE_KEY,
        doomed.id.clone(),
        "\"spa\"",
    )
    .await;
    // A library-scoped row, and a non-title key on the doomed id.
    put(
        crate::REQUIRED_AUDIO_LANGUAGES_KEY,
        doomed.library_id.clone(),
        "[\"ja\"]",
    )
    .await;
    put(
        crate::REQUIRED_AUDIO_LANGUAGES_KEY,
        doomed.id.clone(),
        "[\"it\"]",
    )
    .await;
    assert!(app.any_title_preferred_audio_override().await.unwrap());

    app.delete_title(&user, &doomed.id, false, None)
        .await
        .expect("delete title");

    let scoped = |key: &'static str, scope_id: String| {
        let settings = settings.clone();
        async move {
            settings
                .get_scoped_value(SETTINGS_SCOPE_SYSTEM, key, &scope_id)
                .await
        }
    };
    for key in crate::settings::keys::TITLE_SCOPED_SETTING_KEYS {
        assert_eq!(scoped(key, doomed.id.clone()).await, None, "{key}");
    }
    assert!(
        scoped(crate::TITLE_REQUIRED_AUDIO_OVERRIDE_KEY, kept.id.clone())
            .await
            .is_some(),
        "another title's override stays"
    );
    assert!(
        scoped(
            crate::REQUIRED_AUDIO_LANGUAGES_KEY,
            doomed.library_id.clone()
        )
        .await
        .is_some(),
        "the library's row stays"
    );
    assert!(
        scoped(crate::REQUIRED_AUDIO_LANGUAGES_KEY, doomed.id.clone())
            .await
            .is_some(),
        "only the per-title keys are pruned"
    );
    // The deleted title held the only preferred override.
    assert!(!app.any_title_preferred_audio_override().await.unwrap());
}

#[tokio::test]
async fn pruning_many_deleted_titles_takes_each_of_their_rows() {
    let (app, _, settings, kept) =
        audio_override_fixture("Kept Reel", TitleOptionsPatch::default())
            .await
            .expect("title");
    let doomed = (0..40)
        .map(|index| format!("deleted-title-{index}"))
        .collect::<Vec<_>>();
    for id in doomed.iter().chain(std::iter::once(&kept.id)) {
        settings
            .upsert_setting_json(
                SETTINGS_SCOPE_SYSTEM,
                crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                Some(id.clone()),
                "[\"fr\"]".to_string(),
                "test",
                None,
            )
            .await
            .unwrap();
    }

    app.prune_title_scoped_settings(&doomed).await;

    for id in &doomed {
        assert_eq!(
            settings
                .get_scoped_value(
                    SETTINGS_SCOPE_SYSTEM,
                    crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                    id
                )
                .await,
            None
        );
    }
    assert!(
        settings
            .get_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                &kept.id
            )
            .await
            .is_some()
    );
}

#[tokio::test]
async fn deleting_many_titles_prunes_their_settings_once_and_skips_a_failed_row() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user, titles) = bootstrap_with_cutoff_projection_state(
        settings.clone(),
        Arc::new(StoredQualityProfileRepo::default()),
        Arc::new(MockMediaFileRepo::default()),
    );
    let mut created = Vec::new();
    for name in ["Prune Once Alpha", "Prune Once Beta", "Prune Once Gamma"] {
        created.push(
            app.create_title_without_hydration_with_options_patch_in_library(
                &user,
                NewTitle {
                    name: name.to_string(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    ..Default::default()
                },
                scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
                TitleOptionsPatch {
                    preferred_audio_languages: Some(Some(vec!["fr".to_string()])),
                    ..Default::default()
                },
            )
            .await
            .expect("title")
            .title,
        );
    }
    // The last title's row is already gone, so its row delete fails.
    let failed = created[2].clone();
    titles
        .store
        .lock()
        .await
        .retain(|title| title.id != failed.id);

    let outcome = app
        .delete_titles_logically(&created, DomainEventActor::from(&user), false)
        .await;

    assert!(outcome.is_err(), "the missing row fails the delete");
    assert_eq!(
        settings.prune_log(),
        vec![vec![created[0].id.clone(), created[1].id.clone()]],
        "one prune, for the rows that went"
    );
    assert!(
        settings
            .get_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                &failed.id
            )
            .await
            .is_some(),
        "a title whose row delete failed keeps its settings"
    );
}

#[tokio::test]
async fn library_audio_defaults_take_the_library_value_then_the_facet() {
    let (app, user, settings, title) =
        audio_override_fixture("Defaults Harbor", TitleOptionsPatch::default())
            .await
            .expect("title");
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            crate::REQUIRED_AUDIO_LANGUAGES_KEY,
            "movie",
            "[\"en\"]",
        )
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            crate::PREFERRED_AUDIO_LANGUAGES_KEY,
            &title.library_id,
            "[\"original\", \"de\"]",
        )
        .await;

    let defaults = app
        .library_audio_language_defaults(
            &user,
            &[title.library_id.clone(), "library-that-is-gone".to_string()],
        )
        .await
        .expect("defaults");
    let library = defaults
        .get(&title.library_id)
        .expect("the library is answered")
        .as_ref()
        .expect("readable");
    assert_eq!(library.required, audio_codes(&["en"]), "facet fallback");
    assert_eq!(
        library.preferred,
        audio_codes(&["original", "de"]),
        "library value, with original left unresolved"
    );
    assert!(
        defaults
            .get("library-that-is-gone")
            .is_none_or(|answer| answer.is_err()),
        "an unknown library is never answered with defaults"
    );
}

#[tokio::test]
async fn same_film_pairings_link_a_movie_title_and_the_series_movie_of_the_same_film() {
    let (app, user) = bootstrap();
    let add = |name: &str, facet: MediaFacet, external_ids: Vec<scryer_domain::ExternalId>| {
        let app = &app;
        let user = &user;
        let name = name.to_string();
        async move {
            app.add_title(
                user,
                NewTitle {
                    name,
                    facet,
                    monitored: true,
                    external_ids,
                    ..Default::default()
                },
            )
            .await
            .expect("add title")
        }
    };
    let movie = add(
        "Fixture Film",
        MediaFacet::Movie,
        vec![scryer_domain::ExternalId::with_kind(
            "tmdb", "movie", "880101",
        )],
    )
    .await;
    let show = add("Fixture Show", MediaFacet::Anime, Vec::new()).await;
    // A show whose own TMDB series id has the film's number: TMDB numbers
    // shows and movies apart, so it is not the film.
    let same_number_show = add(
        "Fixture Same Number Show",
        MediaFacet::Series,
        vec![scryer_domain::ExternalId::with_kind(
            "tmdb", "series", "880101",
        )],
    )
    .await;

    let mut linked = test_series_movie_link(&show.id, "Fixture Film", Some(2026), None, None);
    linked.movie.tmdb_id = Some("880101".into());
    let mut other = test_series_movie_link(&show.id, "Fixture Other Film", Some(2026), None, None);
    other.movie.tmdb_id = Some("880202".into());
    let shows = &app.services.catalog.shows;
    let linked = shows.upsert_series_movie_link(linked).await.expect("link");
    shows
        .upsert_series_movie_link(other)
        .await
        .expect("other link");

    let from_movie = app
        .same_film_pairings_for_title(&user, &movie.id)
        .await
        .expect("movie pairings");
    let expected = SameFilmPairing {
        tmdb_id: "880101".into(),
        series_movie_link_id: linked.id.clone(),
        series_title_id: show.id.clone(),
        movie_title_id: Some(movie.id.clone()),
    };
    assert_eq!(from_movie, vec![expected.clone()]);

    let from_show = app
        .same_film_pairings_for_title(&user, &show.id)
        .await
        .expect("show pairings");
    assert_eq!(from_show, vec![expected]);

    assert!(
        app.same_film_pairings_for_title(&user, &same_number_show.id)
            .await
            .expect("series pairings")
            .is_empty()
    );

    let before_add = app
        .series_movies_tracking_tmdb_movie(&user, " 880101 ")
        .await
        .expect("tracking film");
    assert_eq!(
        before_add,
        vec![SameFilmPairing {
            tmdb_id: "880101".into(),
            series_movie_link_id: linked.id,
            series_title_id: show.id,
            movie_title_id: None,
        }]
    );
    assert!(
        app.series_movies_tracking_tmdb_movie(&user, "880303")
            .await
            .expect("untracked film")
            .is_empty()
    );
}

/// A series with one season holding `episode_count` episodes, every one
/// monitored or not as `monitored` says, with the title and season left in the
/// same state.
async fn series_with_season_episodes(
    app: &AppUseCase,
    user: &User,
    name: &str,
    episode_count: u32,
    monitored: bool,
) -> (Title, Collection, Vec<Episode>) {
    let title = app
        .add_title(
            user,
            NewTitle {
                name: name.into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("series should be added");
    let collection = app
        .create_collection(
            user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            None,
            None,
            None,
            None,
        )
        .await
        .expect("season should be created");
    let mut episodes = Vec::new();
    for number in 1..=episode_count {
        episodes.push(
            app.create_episode(
                user,
                title.id.clone(),
                Some(collection.id.clone()),
                "standard".into(),
                Some(number.to_string()),
                Some("1".into()),
                None,
                Some(format!("Synthetic Episode {number}")),
                None,
                None,
                false,
                false,
            )
            .await
            .expect("episode should be created"),
        );
    }
    if !monitored {
        app.set_collection_monitored(
            user,
            &collection.id,
            false,
            scryer_domain::EpisodeSkipPolicy::NONE,
        )
        .await
        .expect("season should be unmonitored");
        app.set_title_monitored(user, &title.id, false)
            .await
            .expect("title should be unmonitored");
    }
    let title = app.get_title(user, &title.id).await.unwrap().unwrap();
    let collection = app
        .services
        .catalog
        .shows
        .get_collection_by_id(&collection.id)
        .await
        .unwrap()
        .unwrap();
    let mut stored = Vec::new();
    for episode in &episodes {
        stored.push(
            app.services
                .catalog
                .shows
                .get_episode_by_id(&episode.id)
                .await
                .unwrap()
                .unwrap(),
        );
    }
    (title, collection, stored)
}

async fn stored_episode_monitored(app: &AppUseCase, episode_id: &str) -> bool {
    app.services
        .catalog
        .shows
        .get_episode_by_id(episode_id)
        .await
        .unwrap()
        .unwrap()
        .monitored
}

#[tokio::test]
async fn set_episodes_monitored_changes_every_listed_episode_across_titles() {
    let (app, user) = bootstrap();
    let (_, _, first) = series_with_season_episodes(&app, &user, "Batch Series A", 3, true).await;
    let (_, _, second) = series_with_season_episodes(&app, &user, "Batch Series B", 2, true).await;

    let requested = vec![
        second[1].id.clone(),
        first[0].id.clone(),
        second[1].id.clone(),
        first[2].id.clone(),
    ];
    let updated = app
        .set_episodes_monitored(&user, &requested, false)
        .await
        .expect("batch unmonitor should succeed");

    assert_eq!(
        updated
            .iter()
            .map(|episode| episode.id.as_str())
            .collect::<Vec<_>>(),
        vec![
            second[1].id.as_str(),
            first[0].id.as_str(),
            first[2].id.as_str()
        ],
        "episodes come back in request order, a repeated id once"
    );
    assert!(updated.iter().all(|episode| !episode.monitored));
    for episode in [&first[0], &first[2], &second[1]] {
        assert!(!stored_episode_monitored(&app, &episode.id).await);
    }
    for episode in [&first[1], &second[0]] {
        assert!(
            stored_episode_monitored(&app, &episode.id).await,
            "an episode the request did not name keeps its state"
        );
    }
}

#[tokio::test]
async fn set_episodes_monitored_monitors_the_season_and_title_like_the_single_mutation() {
    let (app, user) = bootstrap();
    let (title, collection, episodes) =
        series_with_season_episodes(&app, &user, "Batch Parents", 3, false).await;
    assert!(!title.monitored && !collection.monitored);
    assert!(episodes.iter().all(|episode| !episode.monitored));

    let updated = app
        .set_episodes_monitored(
            &user,
            &[episodes[0].id.clone(), episodes[1].id.clone()],
            true,
        )
        .await
        .expect("batch monitor should succeed");

    assert!(updated.iter().all(|episode| episode.monitored));
    assert!(!stored_episode_monitored(&app, &episodes[2].id).await);
    let collection = app
        .services
        .catalog
        .shows
        .get_collection_by_id(&collection.id)
        .await
        .unwrap()
        .unwrap();
    assert!(
        collection.monitored,
        "the season is monitored with its episode"
    );
    let title = app.get_title(&user, &title.id).await.unwrap().unwrap();
    assert!(title.monitored, "the title is monitored with its episode");
}

#[tokio::test]
async fn set_episodes_monitored_refuses_unknown_ids_and_changes_nothing() {
    let (app, user) = bootstrap();
    let (_, _, episodes) = series_with_season_episodes(&app, &user, "Batch Unknown", 2, true).await;

    let error = app
        .set_episodes_monitored(
            &user,
            &[
                episodes[0].id.clone(),
                "missing-episode-b".into(),
                "missing-episode-a".into(),
            ],
            false,
        )
        .await
        .expect_err("an unknown id refuses the batch");

    let AppError::ValidationRefused { reason, facts, .. } = &error else {
        panic!("expected a coded refusal, got {error}");
    };
    assert_eq!(
        crate::CatalogReason::parse(reason),
        Some(crate::CatalogReason::EpisodeMonitorBatchUnknownEpisodes)
    );
    assert_eq!(
        facts,
        &vec![crate::RefusalFact::list(
            crate::error_reasons::catalog::EPISODE_MONITOR_BATCH_UNKNOWN_IDS_FACT,
            vec!["missing-episode-b".into(), "missing-episode-a".into()],
        )]
    );
    assert!(stored_episode_monitored(&app, &episodes[0].id).await);
}

#[tokio::test]
async fn set_episodes_monitored_refuses_a_list_over_the_maximum_before_reading() {
    let (app, user) = bootstrap();
    let (_, _, episodes) =
        series_with_season_episodes(&app, &user, "Batch Too Large", 1, true).await;
    let mut requested = vec![episodes[0].id.clone()];
    requested.extend(
        (0..crate::catalog::workflow::EPISODE_MONITOR_BATCH_MAX).map(|n| format!("synthetic-{n}")),
    );

    let error = app
        .set_episodes_monitored(&user, &requested, false)
        .await
        .expect_err("a list over the maximum is refused");

    let AppError::ValidationRefused { reason, facts, .. } = &error else {
        panic!("expected a coded refusal, got {error}");
    };
    assert_eq!(
        crate::CatalogReason::parse(reason),
        Some(crate::CatalogReason::EpisodeMonitorBatchTooLarge)
    );
    assert_eq!(
        facts,
        &vec![
            crate::RefusalFact::new(
                crate::error_reasons::catalog::EPISODE_MONITOR_BATCH_MAX_IDS_FACT,
                crate::catalog::workflow::EPISODE_MONITOR_BATCH_MAX.to_string(),
            ),
            crate::RefusalFact::new(
                crate::error_reasons::catalog::EPISODE_MONITOR_BATCH_REQUESTED_IDS_FACT,
                (crate::catalog::workflow::EPISODE_MONITOR_BATCH_MAX + 1).to_string(),
            ),
        ]
    );
    assert!(stored_episode_monitored(&app, &episodes[0].id).await);
}

#[tokio::test]
async fn set_episodes_monitored_requires_title_management_on_every_title() {
    let (app, user) = bootstrap();
    let (_, _, episodes) = series_with_season_episodes(&app, &user, "Batch Denied", 2, true).await;
    let viewer = test_user_with_app_permissions("viewer", AppPermissionMask::default());

    let error = app
        .set_episodes_monitored(
            &viewer,
            &episodes
                .iter()
                .map(|episode| episode.id.clone())
                .collect::<Vec<_>>(),
            false,
        )
        .await
        .expect_err("an actor without title management is refused");

    assert_eq!(
        crate::AuthorizationReason::of(&error),
        Some(crate::AuthorizationReason::LibraryAccessDenied),
        "{error}"
    );
    for episode in &episodes {
        assert!(stored_episode_monitored(&app, &episode.id).await);
    }
}

#[tokio::test]
async fn set_episodes_monitored_refuses_an_unknown_id_like_a_forbidden_one_without_access() {
    let (app, user) = bootstrap();
    let (_, _, episodes) = series_with_season_episodes(&app, &user, "Batch Hidden", 1, true).await;
    let viewer = test_user_with_app_permissions("viewer", AppPermissionMask::default());

    let forbidden = app
        .set_episodes_monitored(&viewer, std::slice::from_ref(&episodes[0].id), false)
        .await
        .expect_err("an episode the actor cannot manage is refused");
    let unknown = app
        .set_episodes_monitored(&viewer, &["missing-episode-hidden".to_string()], false)
        .await
        .expect_err("an unknown episode is refused");
    let mixed = app
        .set_episodes_monitored(
            &viewer,
            &[episodes[0].id.clone(), "missing-episode-hidden".into()],
            false,
        )
        .await
        .expect_err("a mixed list is refused");

    for error in [&forbidden, &unknown, &mixed] {
        assert_eq!(
            crate::AuthorizationReason::of(error),
            Some(crate::AuthorizationReason::LibraryAccessDenied),
            "{error}"
        );
        assert_eq!(error.to_string(), forbidden.to_string());
    }
    assert!(stored_episode_monitored(&app, &episodes[0].id).await);
}

#[tokio::test]
async fn set_episodes_monitored_refuses_a_title_under_a_location_operation() {
    let (app, user) = bootstrap();
    let (_, _, free) = series_with_season_episodes(&app, &user, "Batch Free", 1, true).await;
    let (moving, _, held) = series_with_season_episodes(&app, &user, "Batch Moving", 1, true).await;
    app.runtime.library.location_ownership.claim_all(
        "move",
        &[crate::location::ownership_guard::OwnedEntity::Title(
            moving.id.clone(),
        )],
    );

    let error = app
        .set_episodes_monitored(&user, &[free[0].id.clone(), held[0].id.clone()], false)
        .await
        .expect_err("a moving title refuses the batch");

    assert!(
        matches!(error, AppError::LocationOperationBusy(_)),
        "{error}"
    );
    assert!(stored_episode_monitored(&app, &free[0].id).await);
    assert!(stored_episode_monitored(&app, &held[0].id).await);
}

/// A series with seasons 1 and 2. Season 1 has an episode aired long ago, a
/// second aired one and one airing far in the future; season 2 has one future
/// episode. Every season and episode starts monitored.
async fn series_with_dated_episodes(
    app: &AppUseCase,
    user: &User,
    name: &str,
) -> (Title, Vec<Collection>, Vec<Episode>) {
    let title = app
        .add_title(
            user,
            NewTitle {
                name: name.into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("series should be added");
    let mut collections = Vec::new();
    let mut episodes = Vec::new();
    for (season, dates) in [
        ("1", vec!["2001-01-01", "2001-01-08", "2999-01-01"]),
        ("2", vec!["2999-06-01"]),
    ] {
        let collection = app
            .create_collection(
                user,
                title.id.clone(),
                "season".into(),
                season.into(),
                None,
                None,
                None,
                None,
            )
            .await
            .expect("season should be created");
        for (index, date) in dates.into_iter().enumerate() {
            let number = index + 1;
            episodes.push(
                app.create_episode(
                    user,
                    title.id.clone(),
                    Some(collection.id.clone()),
                    "standard".into(),
                    Some(number.to_string()),
                    Some(season.into()),
                    None,
                    Some(format!("Synthetic Episode {season}x{number}")),
                    Some(date.into()),
                    None,
                    false,
                    false,
                )
                .await
                .expect("episode should be created"),
            );
        }
        collections.push(collection);
    }
    save_monitor_type(app, user, &title.id, "allepisodes").await;
    (title, collections, episodes)
}

/// Saves `monitor_type` on the title without applying it, as stored state
/// that a later change starts from.
async fn save_monitor_type(app: &AppUseCase, user: &User, title_id: &str, monitor_type: &str) {
    app.update_title_metadata(
        user,
        title_id,
        None,
        None,
        Some(monitor_settings(
            MonitorType::from_code(monitor_type).expect("a released monitor type code"),
        )),
    )
    .await
    .expect("monitor type should be saved");
}

/// Saves `monitor_type` on the title the way an edit does, then applies it.
async fn change_monitor_type(
    app: &AppUseCase,
    user: &User,
    title_id: &str,
    monitor_type: &str,
) -> Title {
    let previous = app.get_title(user, title_id).await.unwrap().unwrap();
    let settings = scryer_domain::TitleSettingsPatch {
        monitor_type: Some(scryer_domain::MonitorType::from_code(monitor_type)),
        ..Default::default()
    };
    app.update_title_metadata(user, title_id, None, None, Some(settings))
        .await
        .expect("monitor type should be saved");
    app.apply_title_monitor_type_change(user, title_id, previous.options.monitor_type, false)
        .await
        .expect("monitor type should be applied")
}

async fn stored_collection_monitored(app: &AppUseCase, collection_id: &str) -> bool {
    app.services
        .catalog
        .shows
        .get_collection_by_id(collection_id)
        .await
        .unwrap()
        .unwrap()
        .monitored
}

async fn monitored_episode_ids(app: &AppUseCase, episodes: &[Episode]) -> Vec<String> {
    let mut monitored = Vec::new();
    for episode in episodes {
        if stored_episode_monitored(app, &episode.id).await {
            monitored.push(episode.id.clone());
        }
    }
    monitored
}

#[tokio::test]
async fn monitor_type_change_to_none_and_back_to_all_applies_to_existing_episodes() {
    let (app, user) = bootstrap();
    let (title, collection, episodes) =
        series_with_season_episodes(&app, &user, "Policy Switch", 3, true).await;

    let updated = change_monitor_type(&app, &user, &title.id, "none").await;
    assert!(monitored_episode_ids(&app, &episodes).await.is_empty());
    assert!(!stored_collection_monitored(&app, &collection.id).await);
    assert!(
        updated.monitored,
        "a policy change never unmonitors the title itself"
    );

    change_monitor_type(&app, &user, &title.id, "allepisodes").await;
    assert_eq!(
        monitored_episode_ids(&app, &episodes).await.len(),
        episodes.len()
    );
    assert!(stored_collection_monitored(&app, &collection.id).await);
}

#[tokio::test]
async fn a_monitor_type_change_leaves_rows_of_an_unknown_type_as_they_are() {
    let (app, user) = bootstrap();
    let (title, season, episodes) =
        series_with_season_episodes(&app, &user, "Policy Untyped", 2, true).await;
    let shows = &app.services.catalog.shows;
    let untyped_season = Collection {
        id: "untyped-season".to_string(),
        collection_type: scryer_domain::CollectionType::Unknown,
        collection_index: "2".to_string(),
        ..season.clone()
    };
    shows
        .create_collection(untyped_season.clone())
        .await
        .expect("untyped collection should be stored");
    let untyped_episode = Episode {
        id: "untyped-episode".to_string(),
        episode_type: scryer_domain::EpisodeType::Unknown,
        episode_number: Some("9".to_string()),
        ..episodes[0].clone()
    };
    shows
        .create_episode(untyped_episode.clone())
        .await
        .expect("untyped episode should be stored");

    change_monitor_type(&app, &user, &title.id, "none").await;

    assert!(monitored_episode_ids(&app, &episodes).await.is_empty());
    assert!(!stored_collection_monitored(&app, &season.id).await);
    assert!(stored_episode_monitored(&app, &untyped_episode.id).await);
    assert!(stored_collection_monitored(&app, &untyped_season.id).await);
}

/// A specials season holding only an episode of an unknown type still has an
/// episode, so picking it monitors the season and leaves the episode as it is.
#[tokio::test]
async fn an_added_specials_pick_counts_an_episode_of_an_unknown_type() {
    let (app, user) = bootstrap();
    let (title, season, episodes) =
        series_with_season_episodes(&app, &user, "Policy Specials", 1, false).await;
    let shows = &app.services.catalog.shows;
    let specials = shows
        .create_collection(Collection {
            id: "specials".to_string(),
            collection_type: scryer_domain::CollectionType::Specials,
            collection_index: "0".to_string(),
            monitored: false,
            ..season
        })
        .await
        .expect("specials should be stored");
    let untyped = shows
        .create_episode(Episode {
            id: "untyped-special".to_string(),
            collection_id: Some(specials.id.clone()),
            episode_type: scryer_domain::EpisodeType::Unknown,
            season_number: Some("0".to_string()),
            monitored: false,
            ..episodes[0].clone()
        })
        .await
        .expect("untyped special should be stored");
    save_monitor_type(&app, &user, &title.id, "advanced").await;
    let title = app.get_title(&user, &title.id).await.unwrap().unwrap();

    app.monitor_selection_added_to_existing_title(
        &title,
        &scryer_domain::MonitorSelection {
            seasons: vec![0],
            series_movies: vec![],
        },
    )
    .await
    .expect("the pick applies");

    assert!(stored_collection_monitored(&app, &specials.id).await);
    assert!(!stored_episode_monitored(&app, &untyped.id).await);
}

/// A title search queues the monitored episodes whose type is known, and
/// leaves a monitored one of an unknown type out.
#[tokio::test]
async fn a_title_search_queues_no_episode_of_an_unknown_type() {
    let (app, user) = bootstrap();
    let (title, _, episodes) =
        series_with_season_episodes(&app, &user, "Search Untyped", 2, true).await;
    app.services
        .catalog
        .shows
        .create_episode(Episode {
            id: "untyped-search".to_string(),
            episode_type: scryer_domain::EpisodeType::Unknown,
            episode_number: Some("9".to_string()),
            ..episodes[0].clone()
        })
        .await
        .expect("untyped episode should be stored");

    let outcome = app
        .trigger_title_wanted_search_unchecked(&title.id, SubmissionConflictPolicy::Skip)
        .await
        .expect("the search is queued");

    assert_eq!(episodes.len(), 2);
    assert_eq!(outcome.queued_count, 2);
}

#[tokio::test]
async fn monitor_type_change_to_all_monitors_an_unmonitored_title() {
    let (app, user) = bootstrap();
    let (title, _, episodes) =
        series_with_season_episodes(&app, &user, "Policy Wake", 2, false).await;
    save_monitor_type(&app, &user, &title.id, "none").await;

    let updated = change_monitor_type(&app, &user, &title.id, "allepisodes").await;

    assert!(updated.monitored);
    assert_eq!(
        monitored_episode_ids(&app, &episodes).await.len(),
        episodes.len()
    );
}

#[tokio::test]
async fn naming_a_monitor_type_on_a_title_without_one_applies_it() {
    let (app, user) = bootstrap();
    let (title, _, episodes) =
        series_with_season_episodes(&app, &user, "Policy Untagged", 3, true).await;
    app.update_title_metadata(
        &user,
        &title.id,
        None,
        None,
        Some(scryer_domain::TitleSettings::default().into()),
    )
    .await
    .expect("monitor type should be cleared");
    app.set_episodes_monitored(
        &user,
        &[episodes[0].id.clone(), episodes[2].id.clone()],
        false,
    )
    .await
    .expect("episodes should be unmonitored");
    let untagged = app.get_title(&user, &title.id).await.unwrap().unwrap();
    assert_eq!(
        untagged.options.monitor_type, None,
        "the title stores no monitor type, as titles added before one was stored do"
    );

    change_monitor_type(&app, &user, &title.id, "allepisodes").await;

    assert_eq!(
        monitored_episode_ids(&app, &episodes).await.len(),
        episodes.len()
    );
}

#[tokio::test]
async fn monitor_type_change_applies_to_every_title_of_a_bulk_edit() {
    let (app, user) = bootstrap();
    let (first, _, first_episodes) =
        series_with_season_episodes(&app, &user, "Bulk Policy A", 2, true).await;
    let (second, _, second_episodes) =
        series_with_season_episodes(&app, &user, "Bulk Policy B", 3, true).await;

    for title in [&first, &second] {
        change_monitor_type(&app, &user, &title.id, "none").await;
    }
    assert!(
        monitored_episode_ids(&app, &first_episodes)
            .await
            .is_empty()
    );
    assert!(
        monitored_episode_ids(&app, &second_episodes)
            .await
            .is_empty()
    );

    for title in [&first, &second] {
        change_monitor_type(&app, &user, &title.id, "allepisodes").await;
    }
    assert_eq!(monitored_episode_ids(&app, &first_episodes).await.len(), 2);
    assert_eq!(monitored_episode_ids(&app, &second_episodes).await.len(), 3);
}

#[tokio::test]
async fn edit_that_keeps_the_monitor_type_keeps_per_episode_choices() {
    let (app, user) = bootstrap();
    let (title, _, episodes) =
        series_with_season_episodes(&app, &user, "Policy Keep", 3, true).await;
    save_monitor_type(&app, &user, &title.id, "allepisodes").await;
    app.set_episode_monitored(&user, &episodes[1].id, false)
        .await
        .expect("episode should be unmonitored");

    let previous = app.get_title(&user, &title.id).await.unwrap().unwrap();
    app.update_title_metadata(&user, &title.id, Some("Policy Kept".into()), None, None)
        .await
        .unwrap();
    app.apply_title_monitor_type_change(&user, &title.id, previous.options.monitor_type, false)
        .await
        .unwrap();
    assert!(!stored_episode_monitored(&app, &episodes[1].id).await);

    // Saving the type the title already has is not a change either.
    change_monitor_type(&app, &user, &title.id, "allepisodes").await;
    assert!(!stored_episode_monitored(&app, &episodes[1].id).await);
    assert!(stored_episode_monitored(&app, &episodes[0].id).await);
}

#[tokio::test]
async fn selective_monitor_types_monitor_only_the_episodes_they_qualify() {
    let (app, user) = bootstrap();
    let (title, seasons, episodes) =
        series_with_dated_episodes(&app, &user, "Policy Choices").await;
    let ids = |indexes: &[usize]| {
        indexes
            .iter()
            .map(|index| episodes[*index].id.clone())
            .collect::<Vec<_>>()
    };

    change_monitor_type(&app, &user, &title.id, "futureepisodes").await;
    assert_eq!(monitored_episode_ids(&app, &episodes).await, ids(&[2, 3]));

    change_monitor_type(&app, &user, &title.id, "pilot").await;
    assert_eq!(monitored_episode_ids(&app, &episodes).await, ids(&[0]));
    assert!(stored_collection_monitored(&app, &seasons[0].id).await);
    assert!(!stored_collection_monitored(&app, &seasons[1].id).await);

    change_monitor_type(&app, &user, &title.id, "allseasonpilots").await;
    assert_eq!(monitored_episode_ids(&app, &episodes).await, ids(&[0, 3]));
    assert!(stored_collection_monitored(&app, &seasons[1].id).await);
}

#[tokio::test]
async fn missing_and_future_leaves_an_aired_episode_with_a_file_unmonitored() {
    let (mut app, user) = bootstrap();
    let media_files = Arc::new(MockMediaFileRepo::default());
    app.services.library.media_files = media_files.clone();
    let (title, _, episodes) = series_with_dated_episodes(&app, &user, "Policy Missing").await;
    change_monitor_type(&app, &user, &title.id, "none").await;
    let file_id = media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/media/Policy Missing/Season 01/episode-1.mkv".into(),
            size_bytes: 128,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .unwrap();
    media_files
        .link_file_to_episode(&file_id, &episodes[0].id)
        .await
        .unwrap();

    change_monitor_type(&app, &user, &title.id, "missingandfutureepisodes").await;

    assert_eq!(
        monitored_episode_ids(&app, &episodes).await,
        episodes[1..]
            .iter()
            .map(|episode| episode.id.clone())
            .collect::<Vec<_>>(),
        "the aired episode without a file and both future episodes are monitored"
    );
}

/// Monitoring episodes monitors their titles. When one title's films cannot
/// follow, the others still do, every title is announced, and the call
/// succeeds, since the titles were already written monitored.
#[tokio::test]
async fn one_titles_film_reconcile_failure_does_not_stop_the_others() {
    let (mut app, user, titles, _snapshots) = snapshot_test_app();
    let shows = Arc::new(MockShowRepo {
        titles: Some(titles.clone()),
        ..Default::default()
    });
    app.services.catalog.shows = shows.clone();
    let mut episode_ids = Vec::new();
    let mut title_ids = Vec::new();
    for id in ["801", "802"] {
        let title = snapshot_test_title(&app, &user, MediaFacet::Anime, id).await;
        let collection = app
            .create_collection(
                &user,
                title.id.clone(),
                "season".into(),
                "1".into(),
                None,
                None,
                None,
                None,
            )
            .await
            .unwrap();
        let episode = app
            .create_episode(
                &user,
                title.id.clone(),
                Some(collection.id),
                "standard".into(),
                Some("1".into()),
                Some("1".into()),
                None,
                None,
                None,
                None,
                false,
                false,
            )
            .await
            .unwrap();
        shows
            .set_episodes_monitored(std::slice::from_ref(&episode.id), false)
            .await
            .unwrap();
        episode_ids.push(episode.id);
        title_ids.push(title.id);
    }
    shows
        .fail_series_movie_links_for
        .lock()
        .await
        .insert(title_ids[0].clone());
    let before = [
        title_updated_events(&app, &title_ids[0]).await.len(),
        title_updated_events(&app, &title_ids[1]).await.len(),
    ];

    let episodes = app
        .set_episodes_monitored(&user, &episode_ids, true)
        .await
        .expect("the titles were monitored");

    assert!(episodes.iter().all(|episode| episode.monitored));
    for (title_id, before) in title_ids.iter().zip(before) {
        assert!(titles.get_by_id(title_id).await.unwrap().unwrap().monitored);
        assert_eq!(title_updated_events(&app, title_id).await.len(), before + 1);
    }
}

/// Titles a monitor snapshot changes past the activity cap raise no
/// `TitleUpdated`; the missing-subtitle list still hears of each one through
/// a mark, and of no title the activity already announced.
#[tokio::test]
async fn monitor_snapshot_titles_past_the_activity_cap_are_marked_for_the_missing_list() {
    let facet = MediaFacet::Movie;
    let (app, user, _titles, snapshots) = snapshot_test_app();
    let count = 203;
    let mut ids = Vec::new();
    let mut lines = Vec::new();
    for index in 0..count {
        let external = format!("{}", 880_000 + index);
        ids.push(
            snapshot_test_title(&app, &user, facet.clone(), &external)
                .await
                .id,
        );
        lines.push(snapshot_test_line(&facet, &external));
    }
    snapshot_test_chunk(&snapshots, &facet, 0, lines.join("\n")).await;

    app.apply_pending_external_import_monitor_snapshot_for_library(
        &facet,
        &scryer_domain::default_library_id_for_facet(&facet),
    )
    .await
    .expect("snapshot applies");

    let mut announced = HashSet::new();
    for id in &ids {
        if !title_updated_events(&app, id).await.is_empty() {
            announced.insert(id.clone());
        }
    }
    let marked = app
        .services
        .workflow
        .subtitle_wanted
        .list_marked_subtitle_missing_titles(1_000)
        .await
        .unwrap()
        .into_iter()
        .map(|(id, _)| id)
        .collect::<HashSet<_>>();
    assert_eq!(announced.len(), 200, "the activity cap holds");
    assert_eq!(
        marked.len(),
        count - 200,
        "every title past the cap is marked"
    );
    assert!(marked.is_disjoint(&announced));
    assert_eq!(
        marked.union(&announced).cloned().collect::<HashSet<_>>(),
        ids.into_iter().collect::<HashSet<_>>()
    );
}

fn arr_movie_line(tmdb_id: &str, title: &str, path: Option<String>, monitored: bool) -> String {
    serde_json::to_string(&ExternalImportMonitorMovieEntry {
        title: Some(title.to_string()),
        tmdb_id: Some(tmdb_id.to_string()),
        imdb_id: None,
        path,
        monitored,
    })
    .unwrap()
}

/// Season 1 is off in Arr except for its second episode; the series is on.
fn arr_series_line(tvdb_id: i64, title: &str, path: Option<String>) -> String {
    serde_json::to_string(&ExternalImportMonitorSeriesEntry {
        title: Some(title.to_string()),
        tvdb_id: Some(tvdb_id.to_string()),
        path,
        monitored: true,
        seasons: vec![ExternalImportMonitorSeasonEntry {
            season_number: 1,
            monitored: false,
        }],
        episodes: vec![ExternalImportMonitorEpisodeEntry {
            tvdb_id: None,
            season_number: 1,
            episode_number: 2,
            monitored: true,
        }],
    })
    .unwrap()
}

fn snapshot_creation_app(
    gateway: super::series_title_hydration::SeriesTitleGateway,
) -> (
    AppUseCase,
    User,
    Arc<MockTitleRepo>,
    Arc<MockExternalImportMonitorSnapshotRepo>,
) {
    let (app, user, titles) = bootstrap_with_metadata_gateway_and_titles(Arc::new(gateway));
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo {
        titles: Some(titles.store.clone()),
        ..Default::default()
    });
    let app = app.with_test_overrides(|services| {
        services.with_external_import_monitor_snapshots(snapshots.clone())
    });
    (app, user, titles, snapshots)
}

async fn library_titles(app: &AppUseCase, facet: &MediaFacet) -> Vec<Title> {
    app.services
        .catalog
        .titles
        .list_for_libraries(
            Some(facet.clone()),
            &[scryer_domain::default_library_id_for_facet(facet)],
            None,
        )
        .await
        .unwrap()
}

async fn episode_monitoring(app: &AppUseCase, title_id: &str) -> Vec<(String, bool)> {
    let mut episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(title_id)
        .await
        .unwrap()
        .into_iter()
        .map(|episode| {
            (
                episode.episode_number.unwrap_or_default(),
                episode.monitored,
            )
        })
        .collect::<Vec<_>>();
    episodes.sort();
    episodes
}

fn arr_episode_monitoring() -> Vec<(String, bool)> {
    vec![("1".to_string(), false), ("2".to_string(), true)]
}

/// Arr lists titles that have no file and no folder yet. A scan never sees
/// them, so the import itself adds them, with Arr's monitoring and folder.
#[tokio::test]
async fn arr_titles_without_files_are_added_with_arr_monitoring() {
    let tvdb_id = 611_001;
    let (app, _user, _titles, snapshots) = snapshot_creation_app(
        super::series_title_hydration::SeriesTitleGateway::serving(vec![
            super::series_title_hydration::tvdb_series(tvdb_id, None, "Copper Meridian"),
        ]),
    );
    let mut folders = HashMap::new();
    for (facet, folder) in [
        (MediaFacet::Movie, "Glass Harbour (2031)"),
        (MediaFacet::Series, "Copper Meridian Arr Folder"),
    ] {
        let library = app
            .services
            .catalog
            .libraries
            .get_by_id(&scryer_domain::default_library_id_for_facet(&facet))
            .await
            .unwrap()
            .expect("default library");
        let root = library.roots.first().expect("library root").path.clone();
        folders.insert(facet, format!("{}/{folder}", root.trim_end_matches('/')));
    }
    snapshot_test_chunk(
        &snapshots,
        &MediaFacet::Movie,
        0,
        [
            arr_movie_line(
                "611002",
                "Glass Harbour",
                Some(folders[&MediaFacet::Movie].clone()),
                true,
            ),
            arr_movie_line("611003", "Paper Lighthouse", None, false),
        ]
        .join("\n"),
    )
    .await;
    snapshot_test_chunk(
        &snapshots,
        &MediaFacet::Series,
        0,
        arr_series_line(
            tvdb_id,
            "Copper Meridian",
            Some(folders[&MediaFacet::Series].clone()),
        ),
    )
    .await;

    for facet in [MediaFacet::Movie, MediaFacet::Series] {
        let report = app
            .apply_pending_external_import_monitor_snapshot_for_library(
                &facet,
                &scryer_domain::default_library_id_for_facet(&facet),
            )
            .await
            .unwrap();
        assert!(!report.has_failures(), "{facet:?}: {report:?}");
    }

    let mut movies = library_titles(&app, &MediaFacet::Movie).await;
    movies.sort_by(|left, right| left.name.cmp(&right.name));
    assert_eq!(
        movies
            .iter()
            .map(|title| (
                title.name.as_str(),
                title.monitored,
                title.folder_path.clone()
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                "Glass Harbour",
                true,
                Some(folders[&MediaFacet::Movie].clone())
            ),
            ("Paper Lighthouse", false, None),
        ]
    );

    let series = library_titles(&app, &MediaFacet::Series).await;
    assert_eq!(series.len(), 1);
    assert!(series[0].monitored);
    assert_eq!(
        series[0].folder_path.as_deref(),
        Some(folders[&MediaFacet::Series].as_str())
    );
    assert_eq!(
        episode_monitoring(&app, &series[0].id).await,
        arr_episode_monitoring()
    );
    assert!(snapshots.chunks.lock().await.is_empty());
}

/// A series added while the gateway is down gets its episodes later, from
/// background hydration. Arr's season and episode choices wait for it.
#[tokio::test]
async fn arr_series_added_without_metadata_gets_arr_monitoring_on_first_hydration() {
    let tvdb_id = 612_001;
    let facet = MediaFacet::Series;
    let (app, _user, _titles, snapshots) =
        snapshot_creation_app(super::series_title_hydration::SeriesTitleGateway::failing());
    snapshot_test_chunk(
        &snapshots,
        &facet,
        0,
        arr_series_line(tvdb_id, "Amber Causeway", None),
    )
    .await;
    let report = app
        .apply_pending_external_import_monitor_snapshot_for_library(
            &facet,
            &scryer_domain::default_library_id_for_facet(&facet),
        )
        .await
        .unwrap();
    assert!(!report.has_failures(), "{report:?}");
    let title = library_titles(&app, &facet).await.remove(0);
    assert!(title.monitored);
    assert!(title.metadata_fetched_at.is_none());
    assert_eq!(snapshots.chunks.lock().await.len(), 1);

    let app = app.with_test_overrides(|services| {
        services.with_metadata_gateway(Arc::new(
            super::series_title_hydration::SeriesTitleGateway::serving(vec![
                super::series_title_hydration::tvdb_series(tvdb_id, None, "Amber Causeway"),
            ]),
        ))
    });
    app.hydrate_title_single_apq_with_language(
        crate::catalog_workflow::HydrationTarget {
            title: title.clone(),
            requested_tvdb_id: None,
            requested_movie_ref: None,
            sync_wanted_after_completion: true,
            source: crate::catalog_workflow::HydrationSource::BackgroundDue,
        },
        "eng",
    )
    .await
    .expect("the gateway answers now");
    assert_eq!(
        episode_monitoring(&app, &title.id).await,
        arr_episode_monitoring()
    );
    assert!(snapshots.chunks.lock().await.is_empty());
}

/// Two titles answer the entry's id, so which one Arr means is unknown. That
/// is not a missing title, and nothing is added.
#[tokio::test]
async fn ambiguous_arr_titles_fail_and_add_nothing() {
    let facet = MediaFacet::Movie;
    let (app, user, titles, snapshots) =
        snapshot_creation_app(super::series_title_hydration::SeriesTitleGateway::default());
    let first = snapshot_test_title(&app, &user, facet.clone(), "613001").await;
    let mut twin = first.clone();
    twin.id = "snapshot-twin".to_string();
    titles.store.lock().await.push(twin);
    snapshot_test_chunk(
        &snapshots,
        &facet,
        0,
        [
            arr_movie_line("613001", "Hollow Orchard", None, true),
            arr_movie_line("0", "No Identity", None, true),
            arr_movie_line("613002", "Tidewater Clock", None, true),
        ]
        .join("\n"),
    )
    .await;
    let report = app
        .apply_pending_external_import_monitor_snapshot_for_library(
            &facet,
            &scryer_domain::default_library_id_for_facet(&facet),
        )
        .await
        .unwrap();
    assert_eq!(report.failed_entries, 2);
    let titles = library_titles(&app, &facet).await;
    assert_eq!(titles.len(), 3, "only the unambiguous entry adds a title");
    for title in &titles {
        assert_eq!(title.monitored, title.name == "Tidewater Clock");
    }
}

/// An import canceled while it applies adds no more titles and reports what it
/// left.
#[tokio::test]
async fn a_canceled_import_adds_no_titles() {
    let facet = MediaFacet::Movie;
    let library_id = scryer_domain::default_library_id_for_facet(&facet);
    let (app, user, _titles, snapshots) =
        snapshot_creation_app(super::series_title_hydration::SeriesTitleGateway::default());
    snapshot_test_chunk(
        &snapshots,
        &facet,
        0,
        arr_movie_line("614001", "Quiet Ferry", None, true),
    )
    .await;
    let canceled = tokio_util::sync::CancellationToken::new();
    *snapshots.cancel_on_read.lock().await = Some(canceled.clone());
    let report = app
        .consume_external_import_monitor_snapshot_after_scan(
            &user,
            &facet,
            &library_id,
            None,
            Utc::now(),
            Some(&canceled),
        )
        .await
        .unwrap();
    assert_eq!(report.unprocessed_chunks, 1);
    assert!(library_titles(&app, &facet).await.is_empty());
}

/// An import canceled while another one holds the apply guard stops there, and
/// its snapshot waits for the next scan.
#[tokio::test]
async fn a_canceled_import_waiting_its_turn_leaves_the_snapshot_pending() {
    let facet = MediaFacet::Movie;
    let library_id = scryer_domain::default_library_id_for_facet(&facet);
    let (app, user, _titles, snapshots) =
        snapshot_creation_app(super::series_title_hydration::SeriesTitleGateway::default());
    let line = arr_movie_line("614002", "Quiet Ferry", None, true);
    snapshot_test_chunk(&snapshots, &facet, 0, line).await;
    let other_import = app.acquire_external_import_apply_guard().await;
    let cancel = tokio_util::sync::CancellationToken::new();
    let waiting = app.consume_external_import_monitor_snapshot_after_scan(
        &user,
        &facet,
        &library_id,
        None,
        Utc::now(),
        Some(&cancel),
    );
    // The import is polled first, so it waits for the guard when this fires.
    let (report, ()) = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        tokio::join!(waiting, async { cancel.cancel() })
    })
    .await
    .expect("a canceled import does not wait for the other one");
    let report = report.unwrap();
    assert!(!report.claimed && !report.has_failures(), "{report:?}");
    drop(other_import);
    assert!(
        app.has_pending_external_import_monitor_snapshot_for_library(&facet, &library_id)
            .await
            .unwrap()
    );
    assert!(library_titles(&app, &facet).await.is_empty());
}

/// Runs one import of `lines` into the facet's default library, staged at
/// `began_at` and applied after a scan that started a minute later.
async fn import_arr_lines(
    app: &AppUseCase,
    snapshots: &MockExternalImportMonitorSnapshotRepo,
    facet: &MediaFacet,
    began_at: chrono::DateTime<Utc>,
    lines: &[String],
) {
    snapshot_test_chunk_staged(
        snapshots,
        facet,
        0,
        lines.join("\n"),
        &began_at.to_rfc3339(),
    )
    .await;
    let report = app
        .consume_external_import_monitor_snapshot_after_scan(
            &User::new_admin("snapshot-import"),
            facet,
            &scryer_domain::default_library_id_for_facet(facet),
            None,
            began_at + chrono::Duration::minutes(1),
            None,
        )
        .await
        .unwrap();
    assert!(report.claimed && !report.has_failures(), "{report:?}");
}

async fn title_named(app: &AppUseCase, facet: &MediaFacet, name: &str) -> Title {
    library_titles(app, facet)
        .await
        .into_iter()
        .find(|title| title.name == name)
        .unwrap_or_else(|| panic!("{name} is in the library"))
}

async fn episode_ids(app: &AppUseCase, title_id: &str, number: &str) -> Vec<String> {
    app.services
        .catalog
        .shows
        .list_episodes_for_title(title_id)
        .await
        .unwrap()
        .into_iter()
        .filter(|episode| episode.episode_number.as_deref() == Some(number))
        .map(|episode| episode.id)
        .collect()
}

/// Gives a series a season with two episodes, both monitored.
async fn add_two_episodes(app: &AppUseCase, user: &User, title_id: &str) {
    let season = app
        .create_collection(
            user,
            title_id.to_string(),
            "season".into(),
            "1".into(),
            None,
            None,
            None,
            None,
        )
        .await
        .unwrap();
    for number in ["1", "2"] {
        app.create_episode(
            user,
            title_id.to_string(),
            Some(season.id.clone()),
            "standard".into(),
            Some(number.into()),
            Some("1".into()),
            None,
            None,
            None,
            None,
            false,
            false,
        )
        .await
        .unwrap();
    }
    let mut episodes = episode_ids(app, title_id, "1").await;
    episodes.extend(episode_ids(app, title_id, "2").await);
    app.services
        .catalog
        .shows
        .set_episodes_monitored(&episodes, true)
        .await
        .unwrap();
}

fn both_episodes(monitored: bool) -> Vec<(String, bool)> {
    vec![("1".to_string(), monitored), ("2".to_string(), monitored)]
}

/// Dates a title's creation, and marks a series as hydrated.
async fn date_title(titles: &MockTitleRepo, title_id: &str, created_at: chrono::DateTime<Utc>) {
    let mut store = titles.store.lock().await;
    let title = store.iter_mut().find(|title| title.id == title_id).unwrap();
    title.created_at = created_at;
    title.metadata_fetched_at = Some(created_at);
}

/// An import sets monitoring on the titles its scan creates and the ones it
/// adds. Every title that was in Scryer when it began keeps its own, whether
/// it came from Scryer or from an earlier import.
#[tokio::test]
async fn an_arr_import_only_sets_monitoring_on_titles_it_brings_in() {
    use super::series_title_hydration::{SeriesTitleGateway, tvdb_series};
    let (app, user, titles, snapshots) = snapshot_creation_app(SeriesTitleGateway::serving(vec![
        tvdb_series(615_001, None, "Lantern Reach"),
        tvdb_series(615_002, None, "Saltmarsh Signal"),
    ]));
    let movie = MediaFacet::Movie;
    let series = MediaFacet::Series;
    let monitored =
        async |title_id: &str| titles.get_by_id(title_id).await.unwrap().unwrap().monitored;
    let began = |day| Utc::now() + chrono::Duration::days(day);

    // In the library before any import ran.
    let own_film = snapshot_test_title(&app, &user, movie.clone(), "615104").await;
    let own_show = snapshot_test_title(&app, &user, series.clone(), "615004").await;
    add_two_episodes(&app, &user, &own_show.id).await;
    titles.update_monitored(&own_show.id, false).await.unwrap();
    let own_show_events = title_updated_events(&app, &own_show.id).await.len();

    let first_import = began(1);
    // Created by the first import's scan.
    let scanned_film = snapshot_test_title(&app, &user, movie.clone(), "615102").await;
    let scanned_show = snapshot_test_title(&app, &user, series.clone(), "615003").await;
    add_two_episodes(&app, &user, &scanned_show.id).await;
    for title in [&scanned_film, &scanned_show] {
        date_title(&titles, &title.id, first_import).await;
    }
    let mut movies = vec![
        arr_movie_line("615101", "Glass Harbour", None, true),
        arr_movie_line("615102", "Scanned Film", None, true),
        arr_movie_line("615104", "Own Film", None, true),
    ];
    let mut shows = vec![
        arr_series_line(615_001, "Lantern Reach", None),
        arr_series_line(615_003, "Scanned Show", None),
        arr_series_line(615_004, "Own Show", None),
    ];
    import_arr_lines(&app, &snapshots, &movie, first_import, &movies).await;
    import_arr_lines(&app, &snapshots, &series, first_import, &shows).await;

    let film = title_named(&app, &movie, "Glass Harbour").await;
    let show = title_named(&app, &series, "Lantern Reach").await;
    assert!(film.monitored && monitored(&scanned_film.id).await);
    for title_id in [&show.id, &scanned_show.id] {
        assert!(monitored(title_id).await);
        assert_eq!(
            episode_monitoring(&app, title_id).await,
            arr_episode_monitoring()
        );
    }
    assert!(!monitored(&own_film.id).await && !monitored(&own_show.id).await);
    assert_eq!(
        episode_monitoring(&app, &own_show.id).await,
        both_episodes(true)
    );
    assert_eq!(
        title_updated_events(&app, &own_show.id).await.len(),
        own_show_events
    );
    // Not even an entry waiting for the untouched series' metadata is left.
    assert!(snapshots.chunks.lock().await.is_empty());

    // Changed in Scryer between the imports.
    app.set_title_monitored(&user, &film.id, false)
        .await
        .unwrap();
    let first_episode = episode_ids(&app, &show.id, "1").await;
    app.set_episodes_monitored(&user, &first_episode, true)
        .await
        .unwrap();
    let film_events = title_updated_events(&app, &film.id).await.len();
    let show_events = title_updated_events(&app, &show.id).await.len();

    movies.push(arr_movie_line("615103", "Paper Lighthouse", None, true));
    shows.push(arr_series_line(615_002, "Saltmarsh Signal", None));
    import_arr_lines(&app, &snapshots, &movie, began(2), &movies).await;
    import_arr_lines(&app, &snapshots, &series, began(2), &shows).await;

    for title_id in [&film.id, &own_film.id, &own_show.id] {
        assert!(!monitored(title_id).await);
    }
    for title_id in [&show.id, &own_show.id] {
        assert_eq!(
            episode_monitoring(&app, title_id).await,
            both_episodes(true)
        );
    }
    assert_eq!(
        title_updated_events(&app, &film.id).await.len(),
        film_events
    );
    assert_eq!(
        title_updated_events(&app, &show.id).await.len(),
        show_events
    );
    assert!(
        title_named(&app, &movie, "Paper Lighthouse")
            .await
            .monitored
    );
    let added_show = title_named(&app, &series, "Saltmarsh Signal").await;
    assert!(added_show.monitored);
    assert_eq!(
        episode_monitoring(&app, &added_show.id).await,
        arr_episode_monitoring()
    );
    assert!(snapshots.chunks.lock().await.is_empty());
}

/// The scan that brought a title in can end before the import is applied. A
/// later scan applies it, and the staged time still says what was brought in.
/// Without a readable staged time only that later scan's start is known.
#[tokio::test]
async fn an_interrupted_arr_import_still_counts_from_when_it_was_staged() {
    let facet = MediaFacet::Movie;
    let library_id = scryer_domain::default_library_id_for_facet(&facet);
    let staged: chrono::DateTime<Utc> = "2026-02-01T00:00:00Z".parse().unwrap();
    for (staged_at, brought_in) in [
        (staged.to_rfc3339(), true),
        ("not a time".to_string(), false),
    ] {
        let (app, user, titles, snapshots) = snapshot_test_app();
        let older = snapshot_test_title(&app, &user, facet.clone(), "618001").await;
        let scanned = snapshot_test_title(&app, &user, facet.clone(), "618002").await;
        date_title(&titles, &older.id, staged - chrono::Duration::hours(1)).await;
        date_title(&titles, &scanned.id, staged + chrono::Duration::minutes(5)).await;
        let lines = ["618001", "618002"].map(|id| snapshot_test_line(&facet, id));
        snapshot_test_chunk_staged(&snapshots, &facet, 0, lines.join("\n"), &staged_at).await;
        let report = app
            .consume_external_import_monitor_snapshot_after_scan(
                &user,
                &facet,
                &library_id,
                None,
                staged + chrono::Duration::days(1),
                None,
            )
            .await
            .unwrap();
        assert!(report.claimed && !report.has_failures(), "{report:?}");
        let monitored = async |id: &str| titles.get_by_id(id).await.unwrap().unwrap().monitored;
        assert!(!monitored(&older.id).await);
        assert_eq!(monitored(&scanned.id).await, brought_in, "{staged_at}");
    }
}

async fn hydrate_series(app: &AppUseCase, title: Title) {
    app.hydrate_title_single_apq_with_language(
        crate::catalog_workflow::HydrationTarget {
            title,
            requested_tvdb_id: None,
            requested_movie_ref: None,
            sync_wanted_after_completion: true,
            source: crate::catalog_workflow::HydrationSource::BackgroundDue,
        },
        "eng",
    )
    .await
    .expect("the gateway answers");
}

/// A series the scan created can still lack its metadata when the import is
/// applied. Arr's season and episode choices wait for it. When applying them
/// fails, nothing is searched for and the next hydration tries again.
#[tokio::test]
async fn a_scanned_series_gets_arr_monitoring_when_its_episodes_arrive() {
    use super::series_title_hydration::{SeriesTitleGateway, tvdb_series};
    use futures_util::FutureExt;
    let facet = MediaFacet::Series;
    let (app, user, titles, snapshots) =
        snapshot_creation_app(SeriesTitleGateway::serving(vec![tvdb_series(
            619_001,
            None,
            "Juniper Relay",
        )]));
    let title = snapshot_test_title(&app, &user, facet.clone(), "619001").await;
    let line = [arr_series_line(619_001, "Juniper Relay", None)];
    let staged = title.created_at;
    import_arr_lines(&app, &snapshots, &facet, staged, &line).await;
    let title = titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert!(title.monitored && title.metadata_fetched_at.is_none());
    assert_eq!(
        titles_waiting_for_episodes(&snapshots).await,
        vec![title.id.clone()]
    );

    let searched = || {
        app.runtime
            .acquisition
            .acquisition_wake
            .notified()
            .now_or_never()
            .is_some()
    };
    searched();
    snapshots
        .fail_arr_index_read_once
        .store(true, Ordering::SeqCst);
    hydrate_series(&app, title.clone()).await;
    assert!(!searched(), "episodes Arr has off are not searched for");
    assert_ne!(
        episode_monitoring(&app, &title.id).await,
        arr_episode_monitoring()
    );
    assert_eq!(
        titles_waiting_for_episodes(&snapshots).await,
        vec![title.id.clone()]
    );

    let title = titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert!(title.metadata_fetched_at.is_some());
    hydrate_series(&app, title.clone()).await;
    assert!(searched());
    assert_eq!(
        episode_monitoring(&app, &title.id).await,
        arr_episode_monitoring()
    );
    assert!(snapshots.chunks.lock().await.is_empty());

    // With nothing kept, hydrating reads no snapshot and looks only once.
    hydrate_series(&app, title.clone()).await;
    let batches = snapshots.batch_reads.load(Ordering::SeqCst);
    let lookups = snapshots.prefix_reads.load(Ordering::SeqCst);
    hydrate_series(&app, title).await;
    assert_eq!(snapshots.batch_reads.load(Ordering::SeqCst), batches);
    assert_eq!(snapshots.prefix_reads.load(Ordering::SeqCst), lookups);
}

/// A series whose choices could not be kept must not be monitored: its
/// episodes would all be searched for.
#[tokio::test]
async fn a_series_whose_arr_monitoring_cannot_be_kept_stays_unmonitored() {
    let facet = MediaFacet::Series;
    let (app, user, titles, snapshots) = snapshot_test_app();
    let title = snapshot_test_title(&app, &user, facet.clone(), "620001").await;
    snapshot_test_chunk(&snapshots, &facet, 0, snapshot_test_line(&facet, "620001")).await;
    snapshots.fail_keep.store(true, Ordering::SeqCst);
    let report = app
        .apply_pending_external_import_monitor_snapshot_for_library(
            &facet,
            &scryer_domain::default_library_id_for_facet(&facet),
        )
        .await
        .unwrap();
    assert_eq!(report.failed_entries, 1);
    let title = titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert!(!title.monitored);
    assert!(snapshots.chunks.lock().await.is_empty());
}

/// Deleting a series takes the choices kept for it along, and only those.
#[tokio::test]
async fn deleting_a_series_removes_the_arr_monitoring_kept_for_it() {
    let facet = MediaFacet::Series;
    let (mut app, user, titles, _) = snapshot_test_app();
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo {
        titles: Some(titles.store.clone()),
        ..Default::default()
    });
    app.services.workflow.external_import_monitor_snapshots = snapshots.clone();
    let deleted = snapshot_test_title(&app, &user, facet.clone(), "621001").await;
    let kept = snapshot_test_title(&app, &user, facet.clone(), "621002").await;
    let lines = ["621001", "621002"].map(|id| snapshot_test_line(&facet, id));
    import_arr_lines(&app, &snapshots, &facet, deleted.created_at, &lines).await;
    assert_eq!(titles_waiting_for_episodes(&snapshots).await.len(), 2);

    app.delete_title(&user, &deleted.id, false, None)
        .await
        .unwrap();
    assert_eq!(titles_waiting_for_episodes(&snapshots).await, vec![kept.id]);
}

/// A series can wait for its episodes across a second import. It keeps the flag
/// set in Scryer, still gets Arr's episode choices once, and is then left alone.
#[tokio::test]
async fn a_second_arr_import_leaves_a_series_waiting_for_its_episodes() {
    use super::series_title_hydration::{SeriesTitleGateway, tvdb_series};
    let tvdb_id = 616_001;
    let facet = MediaFacet::Series;
    let (app, user, _titles, snapshots) = snapshot_creation_app(SeriesTitleGateway::failing());
    let line = [arr_series_line(tvdb_id, "Amber Causeway", None)];
    import_arr_lines(
        &app,
        &snapshots,
        &facet,
        Utc::now() + chrono::Duration::days(0),
        &line,
    )
    .await;
    let title = title_named(&app, &facet, "Amber Causeway").await;
    app.set_title_monitored(&user, &title.id, false)
        .await
        .unwrap();

    app.clear_external_import_monitor_snapshot_chunks(&user, facet.clone())
        .await
        .unwrap();
    assert_eq!(
        titles_waiting_for_episodes(&snapshots).await,
        vec![title.id.clone()]
    );
    import_arr_lines(
        &app,
        &snapshots,
        &facet,
        Utc::now() + chrono::Duration::days(1),
        &line,
    )
    .await;
    let title = title_named(&app, &facet, "Amber Causeway").await;
    assert!(!title.monitored);
    assert_eq!(
        titles_waiting_for_episodes(&snapshots).await,
        vec![title.id.clone()]
    );

    let app =
        app.with_test_overrides(|services| {
            services.with_metadata_gateway(Arc::new(SeriesTitleGateway::serving(vec![
                tvdb_series(tvdb_id, None, "Amber Causeway"),
            ])))
        });
    app.hydrate_title_single_apq_with_language(
        crate::catalog_workflow::HydrationTarget {
            title: title.clone(),
            requested_tvdb_id: None,
            requested_movie_ref: None,
            sync_wanted_after_completion: true,
            source: crate::catalog_workflow::HydrationSource::BackgroundDue,
        },
        "eng",
    )
    .await
    .expect("the gateway answers now");
    assert_eq!(
        episode_monitoring(&app, &title.id).await,
        arr_episode_monitoring()
    );
    assert!(!title_named(&app, &facet, "Amber Causeway").await.monitored);

    let second_episode = episode_ids(&app, &title.id, "2").await;
    app.set_episodes_monitored(&user, &second_episode, false)
        .await
        .unwrap();
    import_arr_lines(
        &app,
        &snapshots,
        &facet,
        Utc::now() + chrono::Duration::days(2),
        &line,
    )
    .await;
    assert_eq!(
        episode_monitoring(&app, &title.id).await,
        vec![("1".to_string(), false), ("2".to_string(), false)]
    );
}
