use super::*;
use std::assert_matches;

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn issue_392_root_folders_only_expose_visible_libraries() {
    let (app, admin) = bootstrap();
    let visible = app
        .create_library(
            &admin,
            MediaFacet::Movie,
            "Visible movies".into(),
            vec![LibraryRootDraft {
                id: None,
                path: "/synthetic/visible-movies".into(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create visible library");
    let mut actor = User::new_admin("restricted");
    actor.authorization = scryer_domain::UserAuthorization::default();
    actor.authorization.loaded = true;
    actor.authorization.libraries.insert(
        visible.id.clone(),
        scryer_domain::LibraryPermissionMask::from_permissions([
            scryer_domain::LibraryPermission::View,
            scryer_domain::LibraryPermission::Request,
        ]),
    );
    let roots = app
        .visible_root_folders_for_facet(&actor, &MediaFacet::Movie)
        .await
        .expect("read roots");
    assert_eq!(
        roots
            .iter()
            .map(|root| root.path.as_str())
            .collect::<Vec<_>>(),
        vec!["/synthetic/visible-movies"]
    );
    assert!(
        app.visible_root_folders_for_facet(&actor, &MediaFacet::Series)
            .await
            .unwrap()
            .is_empty()
    );
    actor.authorization.libraries.clear();
    assert!(
        app.visible_root_folders_for_facet(&actor, &MediaFacet::Movie)
            .await
            .unwrap()
            .is_empty()
    );
    let admin_roots = app
        .visible_root_folders_for_facet(&admin, &MediaFacet::Movie)
        .await
        .unwrap();
    assert_eq!(admin_roots.len(), 2);
    assert!(admin_roots.iter().any(|root| root.path == "/data/movies"));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn title_slug_lookup_short_route_uses_default_library() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let movie_library = app
        .services
        .catalog
        .libraries
        .get_by_id(&movie_library_id)
        .await
        .expect("movie library should load")
        .expect("movie library should exist");

    app.services
        .catalog
        .libraries
        .update(
            &movie_library_id,
            movie_library.name.clone(),
            "custom-default-movies".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/Movies".to_string(),
                is_default: true,
            }],
        )
        .await
        .expect("default movie library should update");

    let created = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Short Route Movie".into(),
                facet: MediaFacet::Movie,
                monitored: false,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                slug: Some("short-route-movie".to_string()),
                ..Default::default()
            },
            movie_library_id,
        )
        .await
        .expect("title should be created");
    let slug = created
        .title
        .slug
        .as_deref()
        .expect("created title should have a slug");

    let found = app
        .get_title_by_slug(
            &user,
            MediaFacet::Movie,
            None,
            Some(scryer_domain::default_library_slug_for_facet(&MediaFacet::Movie).to_string()),
            slug,
        )
        .await
        .expect("slug lookup should succeed");

    assert_eq!(found.map(|title| title.id), Some(created.title.id));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn create_library_rejects_root_used_by_other_facet_library() {
    let (app, user) = bootstrap();
    let series_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let series_library = app
        .services
        .catalog
        .libraries
        .get_by_id(&series_library_id)
        .await
        .expect("series library should load")
        .expect("series library should exist");

    app.services
        .catalog
        .libraries
        .update(
            &series_library_id,
            series_library.name.clone(),
            series_library.slug.clone(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/TV".to_string(),
                is_default: true,
            }],
        )
        .await
        .expect("series library roots should update");

    let error = app
        .create_library(
            &user,
            MediaFacet::Anime,
            "Anime2".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/TV".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect_err("duplicate cross-facet root should be rejected");

    match error {
        AppError::Validation(message)
        | AppError::ValidationRefused { message, .. }
        | AppError::ValidationRefusedWithCount { message, .. } => {
            assert!(message.contains("/Volumes/Media/TV"));
            assert!(message.contains(&series_library.name));
        }
        other => panic!("expected validation error, got {other:?}"),
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_rejects_root_used_by_other_facet_library() {
    let (app, user) = bootstrap();
    let series_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let anime_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    let series_library = app
        .services
        .catalog
        .libraries
        .get_by_id(&series_library_id)
        .await
        .expect("series library should load")
        .expect("series library should exist");
    let anime_library = app
        .services
        .catalog
        .libraries
        .get_by_id(&anime_library_id)
        .await
        .expect("anime library should load")
        .expect("anime library should exist");

    app.services
        .catalog
        .libraries
        .update(
            &series_library_id,
            series_library.name.clone(),
            series_library.slug.clone(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/TV".to_string(),
                is_default: true,
            }],
        )
        .await
        .expect("series library roots should update");

    let error = app
        .update_library(
            &user,
            &anime_library_id,
            Some(anime_library.name.clone()),
            Some(vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/TV".to_string(),
                is_default: true,
            }]),
            None,
        )
        .await
        .expect_err("duplicate cross-facet root should be rejected");

    match error {
        AppError::Validation(message)
        | AppError::ValidationRefused { message, .. }
        | AppError::ValidationRefusedWithCount { message, .. } => {
            assert!(message.contains("/Volumes/Media/TV"));
            assert!(message.contains(&series_library.name));
        }
        other => panic!("expected validation error, got {other:?}"),
    }
}

/// Run a library deletion job to its end. A refused delete returns the
/// refusal and starts no job.
async fn delete_library_through_job(
    app: &AppUseCase,
    user: &User,
    library_id: &str,
) -> AppResult<()> {
    let (_, job) = app.start_delete_library_job_task(user, library_id).await?;
    tokio::time::timeout(std::time::Duration::from_secs(30), job)
        .await
        .expect("the library deletion job should finish")
        .expect("the library deletion job should not panic");
    Ok(())
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn delete_library_purges_library_state_for_non_default_library() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, mut user) = bootstrap_with_scan_unmatched_tracking(
        settings.clone(),
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );

    let library = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Kids".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/Kids".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("library should be created");

    set_test_library_grants(
        &app,
        &user.id,
        vec![scryer_domain::LibraryGrant {
            user_id: user.id.clone(),
            library_id: library.id.clone(),
            permissions: scryer_domain::LibraryPermissionMask::from_permissions([
                scryer_domain::LibraryPermission::View,
                scryer_domain::LibraryPermission::ManageTitles,
                scryer_domain::LibraryPermission::ManageLibrary,
            ]),
        }],
    )
    .await
    .expect("library grants should be stored");
    user.authorization.loaded = false;

    settings
        .set_scoped_value("system", "quality.profile", &library.id, "\"kids\"")
        .await;

    let created = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Delete Me".into(),
                facet: MediaFacet::Movie,
                monitored: false,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
            library.id.clone(),
        )
        .await
        .expect("title should be created");

    let mut pending_item = build_test_unmatched_item(
        "library-delete-unmatched",
        MediaFacet::Movie,
        "/Volumes/Media/Kids",
        "/Volumes/Media/Kids/Delete.Me.2026.mkv",
        "Delete Me",
        "Delete Me",
        Some(2026),
    );
    pending_item.library_id = library.id.clone();
    unmatched_items
        .upsert_library_scan_unmatched_item(&pending_item)
        .await
        .expect("pending import should be stored");

    delete_library_through_job(&app, &user, &library.id)
        .await
        .expect("library delete should start");

    assert!(
        app.services
            .catalog
            .libraries
            .get_by_id(&library.id)
            .await
            .expect("library lookup should succeed")
            .is_none()
    );
    assert!(
        app.services
            .catalog
            .titles
            .get_by_id(&created.title.id)
            .await
            .expect("title lookup should succeed")
            .is_none()
    );
    assert!(
        settings
            .get_scoped_value("system", "quality.profile", &library.id)
            .await
            .is_none()
    );
    assert!(
        unmatched_items
            .items()
            .await
            .iter()
            .all(|item| item.library_id != library.id)
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn delete_library_purges_history_before_deleting_title_rows() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let titles = Arc::new(MockTitleRepo::default());
    let operation_log = Arc::new(Mutex::new(Vec::new()));
    titles.set_delete_operation_log(operation_log.clone()).await;

    let domain_events = Arc::new(MockDomainEventRepo::default());
    domain_events
        .set_delete_operation_log(operation_log.clone())
        .await;

    let (app, mut user) = bootstrap_with_library_delete_repositories(
        titles,
        settings,
        unmatched_items,
        domain_events,
        Arc::new(TrackingHousekeepingRepo::with_operation_log(
            operation_log.clone(),
        )),
        Arc::new(TrackingPendingReleaseRepo::default()),
    );

    let library = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Kids".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/Kids".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("library should be created");

    set_test_library_grants(
        &app,
        &user.id,
        vec![scryer_domain::LibraryGrant {
            user_id: user.id.clone(),
            library_id: library.id.clone(),
            permissions: scryer_domain::LibraryPermissionMask::from_permissions([
                scryer_domain::LibraryPermission::View,
                scryer_domain::LibraryPermission::ManageTitles,
                scryer_domain::LibraryPermission::ManageLibrary,
            ]),
        }],
    )
    .await
    .expect("library grants should be stored");
    user.authorization.loaded = false;

    app.create_title_without_hydration_in_library(
        &user,
        NewTitle {
            name: "Delete Me".into(),
            facet: MediaFacet::Movie,
            monitored: false,
            tags: vec![],
            external_ids: vec![],
            min_availability: None,
            ..Default::default()
        },
        library.id.clone(),
    )
    .await
    .expect("title should be created");

    delete_library_through_job(&app, &user, &library.id)
        .await
        .expect("library delete should start");

    let operations = operation_log.lock().await.clone();
    let delete_title_index = operations
        .iter()
        .position(|entry| entry.starts_with("delete_title:"))
        .expect("title delete should be recorded");

    assert!(operations[..delete_title_index].contains(&"delete_domain_events".to_string()));
    assert!(operations[..delete_title_index].contains(&"delete_history_events".to_string()));
    assert!(
        operations[..delete_title_index].contains(&"delete_download_import_artifacts".to_string())
    );
    assert!(operations[..delete_title_index].contains(&"delete_release_attempts".to_string()));
}

/// A library-delete harness: a non-default movie library holding `titles`
/// titles, with job runs recorded.
async fn library_delete_job_harness(
    titles: usize,
    pending_releases: Arc<TrackingPendingReleaseRepo>,
    settings: Arc<StoredSettingsRepo>,
) -> (
    AppUseCase,
    User,
    Library,
    Vec<String>,
    Arc<MockTitleRepo>,
    Arc<RecordingJobRunRepo>,
) {
    let title_repo = Arc::new(MockTitleRepo::default());
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let (base_app, mut user) = bootstrap_with_library_delete_repositories(
        title_repo.clone(),
        settings,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(MockDomainEventRepo::default()),
        Arc::new(TrackingHousekeepingRepo::default()),
        pending_releases,
    );
    let app = base_app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    let library = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Emberfall Movies".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/synthetic/emberfall".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("library should be created");
    set_test_library_grants(
        &app,
        &user.id,
        vec![scryer_domain::LibraryGrant {
            user_id: user.id.clone(),
            library_id: library.id.clone(),
            permissions: scryer_domain::LibraryPermissionMask::from_permissions([
                scryer_domain::LibraryPermission::View,
                scryer_domain::LibraryPermission::ManageTitles,
                scryer_domain::LibraryPermission::ManageLibrary,
            ]),
        }],
    )
    .await
    .expect("library grants should be stored");
    user.authorization.loaded = false;
    let mut title_ids = Vec::new();
    for index in 0..titles {
        let created = app
            .create_title_without_hydration_in_library(
                &user,
                NewTitle {
                    name: format!("Emberfall {index:02}"),
                    facet: MediaFacet::Movie,
                    monitored: false,
                    tags: vec![],
                    external_ids: vec![],
                    min_availability: None,
                    ..Default::default()
                },
                library.id.clone(),
            )
            .await
            .expect("title should be created");
        title_ids.push(created.title.id);
    }
    (app, user, library, title_ids, title_repo, job_runs)
}

async fn surviving_titles(app: &AppUseCase, title_ids: &[String]) -> Vec<String> {
    let mut surviving = Vec::new();
    for id in title_ids {
        if app
            .services
            .catalog
            .titles
            .get_by_id(id)
            .await
            .expect("title lookup should succeed")
            .is_some()
        {
            surviving.push(id.clone());
        }
    }
    surviving
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_delete_job_stopped_partway_leaves_the_library_listed_and_can_be_rerun() {
    let (app, user, library, title_ids, title_repo, job_runs) = library_delete_job_harness(
        5,
        Arc::new(TrackingPendingReleaseRepo::default()),
        Arc::new(StoredSettingsRepo::default()),
    )
    .await;
    let reached = Arc::new(tokio::sync::Notify::new());
    *title_repo.halt_deletes_after.lock().await = Some((2, reached.clone()));

    let (first, job) = app
        .start_delete_library_job_task(&user, &library.id)
        .await
        .expect("library deletion job should start");
    tokio::time::timeout(std::time::Duration::from_secs(30), reached.notified())
        .await
        .expect("the job should reach the third title row");

    // A second delete of the same library while the first is running.
    let error = app
        .start_delete_library_job(&user, &library.id)
        .await
        .expect_err("a second delete should be refused while one runs");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
        Some(crate::LibraryReason::DeletionAlreadyRunning)
    );

    // Stop the job where it is, as a restart would.
    job.abort();
    let stopped = job.await.expect_err("the job should be stopped");
    assert!(stopped.is_cancelled());

    assert!(
        app.services
            .catalog
            .libraries
            .get_by_id(&library.id)
            .await
            .expect("library lookup should succeed")
            .is_some(),
        "the library row is deleted last, so it stays listed"
    );
    assert_eq!(
        surviving_titles(&app, &title_ids).await.len(),
        3,
        "two title rows were deleted before the stop"
    );
    let recorded = job_runs
        .runs
        .lock()
        .await
        .iter()
        .find(|run| run.id == first.job_run.id)
        .cloned()
        .expect("the run should be recorded");
    assert_eq!(recorded.status, JobRunStatus::Running);
    assert_eq!(recorded.job_key, JobKey::LibraryDeletion);

    // Delete again: the guard was released with the stopped job.
    *title_repo.halt_deletes_after.lock().await = None;
    let (second, job) = app
        .start_delete_library_job_task(&user, &library.id)
        .await
        .expect("a delete after the stop should start");
    tokio::time::timeout(std::time::Duration::from_secs(30), job)
        .await
        .expect("the rerun should finish")
        .expect("the rerun should not panic");

    assert!(
        app.services
            .catalog
            .libraries
            .get_by_id(&library.id)
            .await
            .expect("library lookup should succeed")
            .is_none()
    );
    assert!(surviving_titles(&app, &title_ids).await.is_empty());
    let finished = job_runs
        .runs
        .lock()
        .await
        .iter()
        .find(|run| run.id == second.job_run.id)
        .cloned()
        .expect("the rerun should be recorded");
    assert_eq!(finished.status, JobRunStatus::Completed);
    let summary: serde_json::Value =
        serde_json::from_str(finished.summary_json.as_deref().expect("summary")).expect("json");
    assert_eq!(summary["deleted"], true);
    assert_eq!(summary["titleCount"], 3);
    let progress: serde_json::Value =
        serde_json::from_str(finished.progress_json.as_deref().expect("progress")).expect("json");
    assert_eq!(progress["processed"], 3);
    assert_eq!(progress["total"], 3);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_delete_job_failure_keeps_the_library_and_records_the_reason() {
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    pending_releases
        .fail_delete_for_title("pending release cleanup failed")
        .await;
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user, library, title_ids, _titles, job_runs) =
        library_delete_job_harness(2, pending_releases, settings.clone()).await;
    settings
        .set_scoped_value("system", "quality.profile", &library.id, "\"kids\"")
        .await;

    let (accepted, job) = app
        .start_delete_library_job_task(&user, &library.id)
        .await
        .expect("library deletion job should start");
    tokio::time::timeout(std::time::Duration::from_secs(30), job)
        .await
        .expect("the job should finish")
        .expect("the job should not panic");

    assert!(
        app.services
            .catalog
            .libraries
            .get_by_id(&library.id)
            .await
            .expect("library lookup should succeed")
            .is_some()
    );
    assert_eq!(surviving_titles(&app, &title_ids).await, title_ids);
    assert!(
        settings
            .get_scoped_value("system", "quality.profile", &library.id)
            .await
            .is_some(),
        "the library's settings stay with it"
    );
    let finished = job_runs
        .runs
        .lock()
        .await
        .iter()
        .find(|run| run.id == accepted.job_run.id)
        .cloned()
        .expect("the run should be recorded");
    assert_eq!(finished.status, JobRunStatus::Failed);
    assert!(
        finished
            .error_text
            .as_deref()
            .is_some_and(|error| error.contains("pending release cleanup failed")),
        "{:?}",
        finished.error_text
    );
    let summary: serde_json::Value =
        serde_json::from_str(finished.summary_json.as_deref().expect("summary")).expect("json");
    assert_eq!(summary["deleted"], false);
    assert!(
        summary["reason"].is_null(),
        "a repository failure has no reason code"
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_delete_job_refuses_before_starting_a_job() {
    let (app, user, library, _title_ids, _titles, job_runs) = library_delete_job_harness(
        1,
        Arc::new(TrackingPendingReleaseRepo::default()),
        Arc::new(StoredSettingsRepo::default()),
    )
    .await;
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let mut viewer = User::new_admin("emberfall-viewer");
    viewer.authorization = scryer_domain::UserAuthorization::default();
    viewer.authorization.loaded = true;
    viewer.authorization.libraries.insert(
        library.id.clone(),
        scryer_domain::LibraryPermissionMask::from_permissions([
            scryer_domain::LibraryPermission::View,
        ]),
    );

    for (actor, library_id, reason) in [
        // Permission is checked before the default-library rule.
        (
            &user,
            movie_library_id.as_str(),
            crate::AuthorizationReason::ActionPermissionDenied.code(),
        ),
        (
            &user,
            "cinderwake-missing-library",
            crate::LibraryReason::ResourceNotFound.code(),
        ),
        (
            &viewer,
            library.id.as_str(),
            crate::AuthorizationReason::ActionPermissionDenied.code(),
        ),
    ] {
        let error = app
            .start_delete_library_job(actor, library_id)
            .await
            .expect_err("the delete should be refused");
        assert_eq!(error.reason(), Some(reason), "{library_id}: {error:?}");
    }
    let (admin_app, admin) = bootstrap();
    let error = admin_app
        .start_delete_library_job(&admin, &movie_library_id)
        .await
        .expect_err("a default library delete should be refused");
    assert_eq!(
        crate::LibraryReason::of(&error),
        Some(crate::LibraryReason::DefaultLibrariesCannotDeleted)
    );
    assert!(
        job_runs.runs.lock().await.is_empty(),
        "a refusal starts no job"
    );
    assert!(
        app.services
            .catalog
            .libraries
            .get_by_id(&library.id)
            .await
            .expect("library lookup should succeed")
            .is_some()
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_default_library_preserves_default_slug() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let updated = app
        .update_library(
            &user,
            &movie_library_id,
            Some("Main Movies".to_string()),
            None,
            None,
        )
        .await
        .expect("default library rename should succeed");

    assert_eq!(updated.name, "Main Movies");
    assert_eq!(
        updated.slug,
        scryer_domain::default_library_slug_for_facet(&MediaFacet::Movie)
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_non_default_library_rederives_slug_from_name() {
    let (app, user) = bootstrap();
    let created = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Kids Movies".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/Kids".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("custom library should be created");

    let updated = app
        .update_library(
            &user,
            &created.id,
            Some("Adult Movies".to_string()),
            None,
            None,
        )
        .await
        .expect("custom library rename should succeed");

    assert_eq!(updated.name, "Adult Movies");
    assert_eq!(updated.slug, "adult-movies");
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn import_paths_use_facet_scoped_rename_templates() {
    let (app, user) = bootstrap();
    let movie_template = "MOVIE-{title}-{quality}.{ext}";
    let series_template = "SERIES-{title}-S{season:2}E{episode:2}-{quality}.{ext}";

    for (facet, template) in [
        (MediaFacet::Movie, movie_template),
        (MediaFacet::Series, series_template),
    ] {
        app.update_media_settings(
            &user,
            facet,
            UpdateMediaSettings {
                rename_template: Some(template.to_string()),
                ..empty_update_media_settings()
            },
        )
        .await
        .expect("facet rename template should update");
    }

    let movie = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle::with_defaults("Scoped Rename Movie", MediaFacet::Movie),
            scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        )
        .await
        .expect("movie title should be created")
        .title;
    let series = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle::with_defaults("Scoped Rename Series", MediaFacet::Series),
            scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
        )
        .await
        .expect("series title should be created")
        .title;

    let movie_paths = crate::import_workflow::resolve_import_paths(&app, &movie)
        .await
        .expect("movie import paths should resolve");
    let series_paths = crate::import_workflow::resolve_import_paths(&app, &series)
        .await
        .expect("series import paths should resolve");

    assert_eq!(movie_paths.rename_template, movie_template);
    assert_eq!(series_paths.rename_template, series_template);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn rename_template_resolution_preserves_legacy_facet_fallback() {
    let (app, _) = bootstrap();
    let legacy_movie_template = "LEGACY-{title}-{quality}.{ext}";
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            RENAME_TEMPLATE_MOVIE_GLOBAL_KEY,
            None,
            serde_json::to_string(legacy_movie_template).expect("serialize legacy template"),
            "test",
            None,
        )
        .await
        .expect("legacy movie template should save");

    let movie_template = app
        .resolve_rename_template(&MediaFacet::Movie)
        .await
        .expect("movie template should resolve");
    let series_template = app
        .resolve_rename_template(&MediaFacet::Series)
        .await
        .expect("series template should resolve");

    assert_eq!(movie_template, legacy_movie_template);
    assert_ne!(series_template, legacy_movie_template);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_search_languages_preserve_order_and_omitted_updates() {
    let (app, user) = bootstrap();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    for (languages, expected) in [
        (
            Some(vec!["swe".into(), "de".into(), "sv".into()]),
            vec!["swe", "deu"],
        ),
        (None, vec!["swe", "deu"]),
        (Some(vec![]), vec![]),
    ] {
        app.update_library_settings(
            &user,
            &library_id,
            LibrarySettingsOverrideDraft {
                search_languages: languages,
                ..empty_library_settings_override()
            },
        )
        .await
        .unwrap();
        assert_eq!(
            app.get_library_settings(&user, &library_id)
                .await
                .unwrap()
                .search_languages,
            expected
        );
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_search_languages_reject_unknown_codes_and_oversized_lists_without_writing() {
    let (app, user) = bootstrap();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    app.update_library_settings(
        &user,
        &library_id,
        LibrarySettingsOverrideDraft {
            search_languages: Some(vec!["swe".into()]),
            ..empty_library_settings_override()
        },
    )
    .await
    .unwrap();

    let too_many = [
        "eng", "deu", "fra", "spa", "ita", "jpn", "kor", "zho", "rus", "por", "nld", "swe", "dan",
        "nor", "fin", "pol", "ces",
    ];
    for languages in [
        vec!["@@".to_string()],
        too_many.iter().map(|code| code.to_string()).collect(),
    ] {
        let error = app
            .update_library_settings(
                &user,
                &library_id,
                LibrarySettingsOverrideDraft {
                    search_languages: Some(languages.clone()),
                    ..empty_library_settings_override()
                },
            )
            .await
            .err()
            .unwrap_or_else(|| panic!("{languages:?} must be refused"));
        assert_matches!(
            error,
            AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. },
            "{languages:?}: {error:?}"
        );
        assert_eq!(
            app.get_library_settings(&user, &library_id)
                .await
                .unwrap()
                .search_languages,
            vec!["swe"],
            "a refused update must leave the stored languages unchanged"
        );
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_sidecar_settings_resolve_facet_defaults_and_library_overrides() {
    let (app, user) = bootstrap();
    let series_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);

    app.update_media_settings(
        &user,
        MediaFacet::Series,
        UpdateMediaSettings {
            nfo_write_on_import: Some(true),
            plexmatch_write_on_import: Some(true),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("series media settings should update");

    let baseline = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("series library settings should load");
    assert_eq!(baseline.nfo_write_on_import_override, None);
    assert!(baseline.nfo_write_on_import);
    assert_eq!(baseline.plexmatch_write_on_import_override, None);
    assert_eq!(baseline.plexmatch_write_on_import, Some(true));

    app.update_library_settings(
        &user,
        &series_library_id,
        LibrarySettingsOverrideDraft {
            nfo_write_on_import: Some(false),
            plexmatch_write_on_import: Some(false),
            ..empty_library_settings_override()
        },
    )
    .await
    .expect("series library overrides should save");

    let overridden = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("series library settings should reload");
    assert_eq!(overridden.nfo_write_on_import_override, Some(false));
    assert!(!overridden.nfo_write_on_import);
    assert_eq!(overridden.plexmatch_write_on_import_override, Some(false));
    assert_eq!(overridden.plexmatch_write_on_import, Some(false));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_import_permission_settings_resolve_facet_defaults_and_library_overrides() {
    let (app, user) = bootstrap();
    let series_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);

    app.update_media_settings(
        &user,
        MediaFacet::Series,
        UpdateMediaSettings {
            set_permissions_linux: Some(true),
            folder_chmod: Some("775".to_string()),
            chown_group: Some("media".to_string()),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("series media settings should update");

    let baseline = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("series library settings should load");
    assert_eq!(baseline.set_permissions_linux_override, None);
    assert!(baseline.set_permissions_linux);
    assert_eq!(baseline.file_chmod_override, None);
    assert_eq!(baseline.file_chmod, None);
    assert_eq!(baseline.folder_chmod_override, None);
    assert_eq!(baseline.folder_chmod.as_deref(), Some("775"));
    assert_eq!(baseline.chown_group_override, None);
    assert_eq!(baseline.chown_group.as_deref(), Some("media"));

    app.update_library_settings(
        &user,
        &series_library_id,
        LibrarySettingsOverrideDraft {
            set_permissions_linux: Some(false),
            file_chmod: Some("640".to_string()),
            folder_chmod: Some("750".to_string()),
            chown_group: Some("staff".to_string()),
            ..empty_library_settings_override()
        },
    )
    .await
    .expect("series library overrides should save");

    let overridden = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("series library settings should reload");
    assert_eq!(overridden.set_permissions_linux_override, Some(false));
    assert!(!overridden.set_permissions_linux);
    assert_eq!(overridden.file_chmod_override.as_deref(), Some("640"));
    assert_eq!(overridden.file_chmod.as_deref(), Some("640"));
    assert_eq!(overridden.folder_chmod_override.as_deref(), Some("750"));
    assert_eq!(overridden.folder_chmod.as_deref(), Some("750"));
    assert_eq!(overridden.chown_group_override.as_deref(), Some("staff"));
    assert_eq!(overridden.chown_group.as_deref(), Some("staff"));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn import_permission_settings_validate_chmod_and_normalize_empty_group() {
    let (app, user) = bootstrap();

    let error = app
        .update_media_settings(
            &user,
            MediaFacet::Movie,
            UpdateMediaSettings {
                file_chmod: Some("888".to_string()),
                ..empty_update_media_settings()
            },
        )
        .await
        .expect_err("invalid chmod should be rejected");
    assert_matches!(
        error,
        AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. }
    );

    app.update_media_settings(
        &user,
        MediaFacet::Movie,
        UpdateMediaSettings {
            set_permissions_linux: Some(true),
            chown_group: Some("  ".to_string()),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("empty group should clear setting");

    let settings = app
        .get_media_settings(&user, MediaFacet::Movie)
        .await
        .expect("movie media settings should load");
    assert!(settings.set_permissions_linux);
    assert_eq!(settings.chown_group, None);
    assert_eq!(settings.folder_chmod.as_deref(), Some("755"));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn external_import_auto_apply_respects_facet_permission_overrides() {
    let (app, user) = bootstrap();
    let series_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);

    app.update_media_settings(
        &user,
        MediaFacet::Series,
        UpdateMediaSettings {
            set_permissions_linux: Some(true),
            folder_chmod: Some("775".to_string()),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("series media settings should update");

    let result = app
        .apply_external_import_library_settings_auto_apply(
            &user,
            &series_library_id,
            ExternalImportLibrarySettingsAutoApplyDraft {
                set_permissions_linux: Some(false),
                folder_chmod: Some("750".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("external import auto-apply should skip explicit overrides");

    assert!(result.changed_keys.is_empty());
    assert!(
        result
            .skipped_keys
            .iter()
            .any(|skipped| skipped.key_name == SET_PERMISSIONS_LINUX_KEY)
    );
    assert!(
        result
            .skipped_keys
            .iter()
            .any(|skipped| skipped.key_name == FOLDER_CHMOD_KEY)
    );

    let settings = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("series library settings should reload");
    assert!(settings.set_permissions_linux);
    assert_eq!(settings.folder_chmod.as_deref(), Some("775"));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn external_import_auto_apply_skips_request_profiles_when_quality_profile_is_explicit() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("hd-1080p"),
        ])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );
    let series_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);

    app.update_library_settings(
        &user,
        &series_library_id,
        LibrarySettingsOverrideDraft {
            quality_profile_id: Some("4k".to_string()),
            ..empty_library_settings_override()
        },
    )
    .await
    .expect("series library quality profile override should save");

    let result = app
        .apply_external_import_library_settings_auto_apply(
            &user,
            &series_library_id,
            ExternalImportLibrarySettingsAutoApplyDraft {
                quality_profile_id: Some("hd-1080p".to_string()),
                request_quality_profile_ids: Some(vec!["hd-1080p".to_string()]),
                ..Default::default()
            },
        )
        .await
        .expect("external import auto-apply should skip explicit profile override");

    assert!(result.changed_keys.is_empty());
    assert!(
        result
            .skipped_keys
            .iter()
            .any(|skipped| skipped.key_name == QUALITY_PROFILE_ID_KEY)
    );
    assert!(result.skipped_keys.iter().any(|skipped| {
        skipped.key_name == REQUEST_QUALITY_PROFILE_IDS_KEY
            && skipped.reason.contains("quality profile")
    }));

    let settings = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("series library settings should reload");
    assert_eq!(settings.quality_profile_id.as_str(), "4k");
    assert_eq!(settings.request_quality_profile_ids, vec!["4k".to_string()]);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn external_import_auto_apply_skips_invalid_permission_values() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let result = app
        .apply_external_import_library_settings_auto_apply(
            &user,
            &movie_library_id,
            ExternalImportLibrarySettingsAutoApplyDraft {
                set_permissions_linux: Some(true),
                folder_chmod: Some("888".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("invalid imported chmod should not fail auto-apply");

    assert!(
        result
            .changed_keys
            .iter()
            .any(|key| key == SET_PERMISSIONS_LINUX_KEY)
    );
    let skipped = result
        .skipped_keys
        .iter()
        .find(|skipped| skipped.key_name == FOLDER_CHMOD_KEY)
        .expect("folder chmod should be skipped");
    assert!(
        skipped.reason.contains("invalid"),
        "unexpected skip reason: {}",
        skipped.reason
    );

    let settings = app
        .get_library_settings(&user, &movie_library_id)
        .await
        .expect("movie library settings should reload");
    assert!(settings.set_permissions_linux);
    assert_eq!(settings.folder_chmod.as_deref(), Some("755"));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn import_mode_settings_resolve_default_facet_override_and_library_override() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let default_media_settings = app
        .get_media_settings(&user, MediaFacet::Movie)
        .await
        .expect("movie media settings should load");
    assert_eq!(
        default_media_settings.import_mode,
        ImportMode::HardlinkOrCopy
    );

    app.update_media_settings(
        &user,
        MediaFacet::Movie,
        UpdateMediaSettings {
            import_mode: Some(ImportMode::Move),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("movie import mode should update");

    let facet_override = app
        .get_library_settings(&user, &movie_library_id)
        .await
        .expect("movie library settings should load");
    assert_eq!(facet_override.import_mode_override, None);
    assert_eq!(facet_override.import_mode, ImportMode::Move);

    app.update_library_settings(
        &user,
        &movie_library_id,
        LibrarySettingsOverrideDraft {
            import_mode: Some(ImportMode::HardlinkOrCopy),
            ..empty_library_settings_override()
        },
    )
    .await
    .expect("movie library import mode override should save");

    let library_override = app
        .get_library_settings(&user, &movie_library_id)
        .await
        .expect("movie library settings should reload");
    assert_eq!(
        library_override.import_mode_override,
        Some(ImportMode::HardlinkOrCopy)
    );
    assert_eq!(library_override.import_mode, ImportMode::HardlinkOrCopy);

    app.update_library_settings(&user, &movie_library_id, empty_library_settings_override())
        .await
        .expect("movie library import mode override should clear");

    let inherited_again = app
        .get_library_settings(&user, &movie_library_id)
        .await
        .expect("movie library settings should reload after reset");
    assert_eq!(inherited_again.import_mode_override, None);
    assert_eq!(inherited_again.import_mode, ImportMode::Move);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn import_mode_settings_reject_invalid_stored_value() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_scoped_value(SETTINGS_SCOPE_SYSTEM, IMPORT_MODE_KEY, "movie", "\"auto\"")
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        Arc::new(StoredQualityProfileRepo::default()),
        Arc::new(MockIndexerClient),
    );

    let error = app
        .get_media_settings(&user, MediaFacet::Movie)
        .await
        .expect_err("invalid import mode should be rejected");

    match error {
        AppError::Validation(message)
        | AppError::ValidationRefused { message, .. }
        | AppError::ValidationRefusedWithCount { message, .. } => {
            assert!(message.contains("invalid import.mode setting value"));
        }
        other => panic!("expected validation error, got {other:?}"),
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn resolve_quality_profile_uses_facet_settings_when_library_scope_only_coalesces_defaults() {
    let settings = Arc::new(CoalescingSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "\"wizard-movie\"",
        )
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "movie",
            "\"wizard-movie\"",
        )
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "series",
            "\"wizard-series\"",
        )
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "anime",
            "\"wizard-anime\"",
        )
        .await;

    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("wizard-movie"),
            test_quality_profile("wizard-series"),
            test_quality_profile("wizard-anime"),
        ])
        .await;

    let (app, _) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );

    for (facet, category_hint, expected_profile_id) in [
        (MediaFacet::Movie, "movie", "wizard-movie"),
        (MediaFacet::Series, "series", "wizard-series"),
        (MediaFacet::Anime, "anime", "wizard-anime"),
    ] {
        let library_id = scryer_domain::default_library_id_for_facet(&facet);
        let resolved = app
            .resolve_quality_profile_resolution(
                crate::app_usecase_discovery::QualityProfileLookup {
                    title_quality_profile_id: None,
                    library_id: Some(library_id.as_str()),
                    imdb_id: None,
                    tvdb_id: None,
                    category_hint: Some(category_hint),
                },
            )
            .await
            .expect("quality profile should resolve");

        assert_eq!(resolved.profile.id, expected_profile_id);
        assert_eq!(
            resolved.source,
            crate::app_usecase_discovery::QualityProfileResolutionSource::Category
        );
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn title_catalog_profile_names_resolve_override_then_library_then_facet_then_global() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "\"profile-global\"",
        )
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "movie",
            "\"profile-movie\"",
        )
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "library-custom",
            "\"Profile-Library\"",
        )
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("profile-global"),
            test_quality_profile("profile-movie"),
            test_quality_profile("profile-library"),
            test_quality_profile("profile-override"),
        ])
        .await;
    let (app, _) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );

    let names = app
        .title_catalog_profile_names(&["library-custom".to_string()])
        .await
        .expect("profile names should resolve");

    let title = |facet: MediaFacet, library_id: &str, tags: &[&str]| {
        let mut title = make_due_hydration_title("title-profile-names", facet, 1);
        title.library_id = library_id.to_string();
        title.assign_from_tag_bag(&tags.iter().map(|tag| tag.to_string()).collect::<Vec<_>>());
        title
    };
    for (title, expected) in [
        (
            title(
                MediaFacet::Movie,
                "library-custom",
                &["scryer:quality-profile: Profile-Override "],
            ),
            "profile-override",
        ),
        (
            title(
                MediaFacet::Movie,
                "library-custom",
                &["scryer:quality-profile:deleted-profile"],
            ),
            "profile-library",
        ),
        (
            title(MediaFacet::Movie, "library-without-default", &[]),
            "profile-movie",
        ),
        (
            title(MediaFacet::Series, "library-without-default", &[]),
            "profile-global",
        ),
    ] {
        assert_eq!(names.name_for(&title), Some(expected));
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn resolve_quality_profile_rejects_a_missing_configured_reference() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "\"missing-profile\"",
        )
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![test_quality_profile("4k")])
        .await;
    let (app, _) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );

    let error = app
        .resolve_quality_profile(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: None,
            library_id: None,
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some("movie"),
        })
        .await
        .expect_err("configured missing profile must fail closed");

    assert_matches!(
        error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("missing-profile")
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn title_add_and_update_reject_unknown_quality_profile_tags() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![test_quality_profile("4k")])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );

    let add_error = app
        .add_title(
            &user,
            NewTitle {
                name: "Invalid Profile Add".to_string(),
                facet: MediaFacet::Movie,
                options: scryer_domain::TitleOptions::from_tag_bag(&[
                    "scryer:quality-profile:missing-profile".to_string(),
                ]),
                ..Default::default()
            },
        )
        .await
        .expect_err("add must reject an unknown quality profile");
    assert_matches!(
        add_error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("missing-profile")
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Valid Profile Update".to_string(),
                facet: MediaFacet::Movie,
                ..Default::default()
            },
        )
        .await
        .expect("create untagged title");
    let update_error = app
        .update_title_metadata(
            &user,
            &title.id,
            None,
            None,
            Some(scryer_domain::TitleSettingsPatch {
                quality_profile_id: Some(Some("missing-profile".to_string())),
                ..Default::default()
            }),
        )
        .await
        .expect_err("update must reject an unknown quality profile");
    assert_matches!(
        update_error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("missing-profile")
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn title_add_and_update_canonicalize_legacy_case_quality_profile_tags() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![test_quality_profile("wizard-SERIES")])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Legacy Profile Case".to_string(),
                facet: MediaFacet::Series,
                options: scryer_domain::TitleOptions {
                    quality_profile_id: Some("wizard-series".to_string()),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .await
        .expect("legacy profile case should resolve");
    assert_eq!(
        title.options.quality_profile_id.as_deref(),
        Some("wizard-SERIES")
    );
    let legacy_resolution = app
        .resolve_quality_profile_resolution(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: Some("wizard-series"),
            library_id: Some(&title.library_id),
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some("series"),
        })
        .await
        .expect("an existing lowercase tag should resolve");
    assert_eq!(legacy_resolution.profile_id, "wizard-SERIES");
    assert_eq!(
        app.canonical_quality_profile_id("WIZARD-series")
            .await
            .expect("profile identity should resolve"),
        "wizard-SERIES"
    );

    let updated = app
        .update_title_metadata(
            &user,
            &title.id,
            None,
            None,
            Some(scryer_domain::TitleSettingsPatch {
                quality_profile_id: Some(Some("WIZARD-series".to_string())),
                ..Default::default()
            }),
        )
        .await
        .expect("metadata update should canonicalize profile case");
    assert_eq!(
        updated.options.quality_profile_id.as_deref(),
        Some("wizard-SERIES")
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_settings_rejects_an_unknown_quality_profile_before_writing() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![test_quality_profile("4k")])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::clone(&settings) as Arc<dyn SettingsRepository>,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let error = app
        .update_library_settings(
            &user,
            &library_id,
            LibrarySettingsOverrideDraft {
                quality_profile_id: Some("missing-profile".to_string()),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect_err("unknown profile must be rejected");

    assert_matches!(
        error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("missing-profile")
    );
    assert!(
        settings
            .get_scoped_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, &library_id)
            .await
            .is_none(),
        "the invalid update must not persist a library override"
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn saving_quality_profiles_rejects_ids_that_differ_only_by_ascii_case() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![test_quality_profile("4k")])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );

    let error = app
        .save_quality_profile_settings(
            &user,
            SaveQualityProfileSettings {
                profiles: vec![
                    test_quality_profile("wizard-SERIES"),
                    test_quality_profile("wizard-series"),
                ],
                replace_existing: true,
                global_profile_id: None,
                category_selections: Vec::new(),
                global_scoring_persona: None,
                category_persona_selections: Vec::new(),
            },
        )
        .await
        .expect_err("case-colliding profile ids must be rejected");

    assert_matches!(
        error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("differ only by ASCII case")
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn replacing_profiles_allows_a_simultaneous_global_reference_update() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, "\"4k\"")
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("1080p"),
        ])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        Arc::clone(&quality_profiles) as Arc<dyn QualityProfileRepository>,
        Arc::new(MockIndexerClient),
    );

    let saved = app
        .save_quality_profile_settings(
            &user,
            SaveQualityProfileSettings {
                profiles: vec![test_quality_profile("1080p")],
                replace_existing: true,
                global_profile_id: Some("1080p".to_string()),
                category_selections: Vec::new(),
                global_scoring_persona: None,
                category_persona_selections: Vec::new(),
            },
        )
        .await
        .expect("the final global setting no longer references the removed profile");

    assert_eq!(saved.global_profile_id, "1080p");
    assert_eq!(saved.profiles.len(), 1);
    assert_eq!(saved.profiles[0].id, "1080p");
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn replacing_profiles_reconciles_a_removed_global_reference() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, "\"4k\"")
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("1080p"),
        ])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::clone(&settings) as Arc<dyn SettingsRepository>,
        Arc::clone(&quality_profiles) as Arc<dyn QualityProfileRepository>,
        Arc::new(MockIndexerClient),
    );

    let saved = app
        .save_quality_profile_settings(
            &user,
            SaveQualityProfileSettings {
                profiles: vec![test_quality_profile("1080p")],
                replace_existing: true,
                global_profile_id: None,
                category_selections: Vec::new(),
                global_scoring_persona: None,
                category_persona_selections: Vec::new(),
            },
        )
        .await
        .expect("catalog replacement should reconcile the removed global profile");

    assert_eq!(saved.global_profile_id, "1080p");
    assert_eq!(saved.profiles.len(), 1);
    assert_eq!(saved.profiles[0].id, "1080p");
    assert_eq!(
        settings
            .get_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY)
            .await,
        None,
        "catalog replacement must delete the stale stored global override"
    );
    assert_eq!(
        quality_profiles
            .list_quality_profiles(SETTINGS_SCOPE_SYSTEM, None)
            .await
            .expect("persisted profiles"),
        vec![test_quality_profile("1080p")]
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn replacing_the_catalog_with_wizard_profiles_reconciles_the_global() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("1080p"),
        ])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::clone(&settings) as Arc<dyn SettingsRepository>,
        Arc::clone(&quality_profiles) as Arc<dyn QualityProfileRepository>,
        Arc::new(MockIndexerClient),
    );

    // The setup wizard replaces the whole catalog, stripping every built-in
    // profile, and sends no global. The save must reconcile the global onto a
    // surviving profile instead of pinning the (removed) built-in default.
    let saved = app
        .save_quality_profile_settings(
            &user,
            SaveQualityProfileSettings {
                profiles: vec![
                    test_quality_profile("wizard-MOVIE"),
                    test_quality_profile("wizard-SERIES"),
                    test_quality_profile("wizard-ANIME"),
                ],
                replace_existing: true,
                global_profile_id: None,
                category_selections: Vec::new(),
                global_scoring_persona: None,
                category_persona_selections: Vec::new(),
            },
        )
        .await
        .expect("the wizard-shaped save must survive removing every built-in profile");

    assert!(
        saved
            .profiles
            .iter()
            .all(|profile| profile.id.starts_with("wizard-"))
    );
    assert!(
        saved.global_profile_id.starts_with("wizard-"),
        "the reconciled global must name a surviving profile, got '{}'",
        saved.global_profile_id
    );
    let stored_global = settings
        .get_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY)
        .await
        .expect(
            "a catalog without the built-in default must persist an explicit global: \
             the definition default would dangle until the next restart",
        );
    assert!(
        stored_global.contains("wizard-"),
        "the persisted global must name a surviving profile, got '{stored_global}'"
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn a_partial_quality_profile_save_preserves_the_global_reference() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, "\"4k\"")
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    let original_profiles = vec![test_quality_profile("4k"), test_quality_profile("1080p")];
    quality_profiles
        .set_profiles(original_profiles.clone())
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::clone(&settings) as Arc<dyn SettingsRepository>,
        Arc::clone(&quality_profiles) as Arc<dyn QualityProfileRepository>,
        Arc::new(MockIndexerClient),
    );

    let saved = app
        .save_quality_profile_settings(
            &user,
            SaveQualityProfileSettings {
                profiles: Vec::new(),
                replace_existing: false,
                global_profile_id: None,
                category_selections: Vec::new(),
                global_scoring_persona: None,
                category_persona_selections: Vec::new(),
            },
        )
        .await
        .expect("a partial save must preserve the global profile");

    assert_eq!(saved.global_profile_id, "4k");
    assert_eq!(
        settings
            .get_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY)
            .await,
        Some("\"4k\"".to_string())
    );
    assert_eq!(
        quality_profiles
            .list_quality_profiles(SETTINGS_SCOPE_SYSTEM, None)
            .await
            .expect("persisted profiles"),
        original_profiles
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn a_blank_global_profile_id_preserves_the_global_reference() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, "\"4k\"")
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![test_quality_profile("4k")])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::clone(&settings) as Arc<dyn SettingsRepository>,
        Arc::clone(&quality_profiles) as Arc<dyn QualityProfileRepository>,
        Arc::new(MockIndexerClient),
    );

    let saved = app
        .save_quality_profile_settings(
            &user,
            SaveQualityProfileSettings {
                profiles: Vec::new(),
                replace_existing: false,
                global_profile_id: Some(" \t ".to_string()),
                category_selections: Vec::new(),
                global_scoring_persona: None,
                category_persona_selections: Vec::new(),
            },
        )
        .await
        .expect("a blank legacy value must remain a partial-update no-op");

    assert_eq!(saved.global_profile_id, "4k");
    assert_eq!(
        settings
            .get_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY)
            .await,
        Some("\"4k\"".to_string())
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn deleting_profile_rejects_a_title_reference() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, "\"1080p\"")
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("1080p"),
        ])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );
    app.add_title(
        &user,
        NewTitle {
            name: "Profile Reference".to_string(),
            facet: MediaFacet::Movie,
            options: scryer_domain::TitleOptions::from_tag_bag(&[
                "scryer:quality-profile: 4k  ".to_string()
            ]),
            ..Default::default()
        },
    )
    .await
    .expect("create title with valid explicit profile");

    let error = app
        .delete_quality_profile(&user, "4k")
        .await
        .expect_err("referenced profile must not be deleted");

    assert_matches!(
        error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("1 title")
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn profile_deletion_waits_for_the_shared_reference_write_lock() {
    let settings = Arc::new(StoredSettingsRepo::default());
    // Pin the global elsewhere so '1080p' is genuinely unreferenced; with no
    // explicit global the built-in default would protect it from deletion.
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, "\"4k\"")
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("1080p"),
        ])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );
    let guard = app
        .runtime
        .catalog
        .quality_profile_reference_lock
        .lock()
        .await;
    let mut deletion = Box::pin(app.delete_quality_profile(&user, "1080p"));
    let waited = std::future::poll_fn(|context| match deletion.as_mut().poll(context) {
        std::task::Poll::Pending => std::task::Poll::Ready(true),
        std::task::Poll::Ready(_) => std::task::Poll::Ready(false),
    })
    .await;
    assert!(
        waited,
        "profile deletion must wait behind reference writers"
    );
    drop(guard);
    deletion
        .await
        .expect("unreferenced profile deletes after the lock is released");
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn title_add_winning_the_profile_lock_prevents_profile_deletion() {
    let settings = Arc::new(StoredSettingsRepo::default());
    // Pin the global elsewhere so the title tag is the only '1080p' reference.
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, "\"4k\"")
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("1080p"),
        ])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );
    let guard = app
        .runtime
        .catalog
        .quality_profile_reference_lock
        .lock()
        .await;
    let mut writer = Box::pin(app.add_title(
        &user,
        NewTitle {
            name: "Locked Writer Wins".to_string(),
            facet: MediaFacet::Movie,
            options: scryer_domain::TitleOptions::from_tag_bag(&[
                "scryer:quality-profile:1080p".to_string(),
            ]),
            ..Default::default()
        },
    ));
    let writer_waiting = std::future::poll_fn(|context| match writer.as_mut().poll(context) {
        std::task::Poll::Pending => std::task::Poll::Ready(true),
        std::task::Poll::Ready(_) => std::task::Poll::Ready(false),
    })
    .await;
    assert!(
        writer_waiting,
        "title writer must queue behind the held lock"
    );
    let mut deletion = Box::pin(app.delete_quality_profile(&user, "1080p"));
    let deletion_waiting = std::future::poll_fn(|context| match deletion.as_mut().poll(context) {
        std::task::Poll::Pending => std::task::Poll::Ready(true),
        std::task::Poll::Ready(_) => std::task::Poll::Ready(false),
    })
    .await;
    assert!(
        deletion_waiting,
        "deletion must queue after the title writer"
    );
    drop(guard);

    let title = writer
        .await
        .expect("writer wins and persists its profile reference");
    let error = deletion
        .await
        .expect_err("deletion observes the newly persisted title reference");
    assert_matches!(
        error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("title")
    );
    assert_eq!(title.options.quality_profile_id.as_deref(), Some("1080p"));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn profile_deletion_winning_the_lock_rejects_the_later_title_writer() {
    let settings = Arc::new(StoredSettingsRepo::default());
    // Pin the global elsewhere so '1080p' is deletable once the lock frees.
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, "\"4k\"")
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("1080p"),
        ])
        .await;
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        quality_profiles,
        Arc::new(MockIndexerClient),
    );
    let guard = app
        .runtime
        .catalog
        .quality_profile_reference_lock
        .lock()
        .await;
    let mut deletion = Box::pin(app.delete_quality_profile(&user, "1080p"));
    let deletion_waiting = std::future::poll_fn(|context| match deletion.as_mut().poll(context) {
        std::task::Poll::Pending => std::task::Poll::Ready(true),
        std::task::Poll::Ready(_) => std::task::Poll::Ready(false),
    })
    .await;
    assert!(deletion_waiting, "deletion must queue behind the held lock");
    let mut writer = Box::pin(app.add_title(
        &user,
        NewTitle {
            name: "Locked Delete Wins".to_string(),
            facet: MediaFacet::Movie,
            options: scryer_domain::TitleOptions::from_tag_bag(&[
                "scryer:quality-profile:1080p".to_string(),
            ]),
            ..Default::default()
        },
    ));
    let writer_waiting = std::future::poll_fn(|context| match writer.as_mut().poll(context) {
        std::task::Poll::Pending => std::task::Poll::Ready(true),
        std::task::Poll::Ready(_) => std::task::Poll::Ready(false),
    })
    .await;
    assert!(writer_waiting, "title writer must queue after deletion");
    drop(guard);

    deletion
        .await
        .expect("unreferenced profile deletion wins the lock");
    let error = writer
        .await
        .expect_err("later writer validates against the removed profile catalog");
    assert_matches!(
        error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("1080p")
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn resolve_quality_profile_uses_builtin_only_for_an_empty_unconfigured_catalog() {
    let (app, _) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(MockSettingsRepo),
        Arc::new(StoredQualityProfileRepo::default()),
        Arc::new(MockIndexerClient),
    );

    let resolved = app
        .resolve_quality_profile_resolution(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: None,
            library_id: None,
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some("movie"),
        })
        .await
        .expect("empty, unconfigured bootstrap should retain its builtin profile");

    assert_eq!(
        resolved.profile_id,
        crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
        "the empty-catalog backstop must be the canonical built-in default"
    );
    assert_eq!(
        resolved.source,
        crate::app_usecase_discovery::QualityProfileResolutionSource::Builtin
    );
}

struct FailingQualityProfileRepository;

#[async_trait]
impl QualityProfileRepository for FailingQualityProfileRepository {
    async fn list_quality_profiles(
        &self,
        _scope: &str,
        _scope_id: Option<String>,
    ) -> AppResult<Vec<QualityProfile>> {
        Err(AppError::Repository(
            "quality profile storage unavailable".to_string(),
        ))
    }

    async fn replace_quality_profiles(
        &self,
        _scope: &str,
        _scope_id: Option<String>,
        _profiles: Vec<QualityProfile>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "quality profile storage unavailable".to_string(),
        ))
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn resolve_quality_profile_propagates_catalog_repository_failures() {
    let (app, _) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(MockSettingsRepo),
        Arc::new(FailingQualityProfileRepository),
        Arc::new(MockIndexerClient),
    );

    let error = app
        .resolve_quality_profile(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: None,
            library_id: None,
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some("movie"),
        })
        .await
        .expect_err("catalog repository failures must not fall back to 4k");

    assert_matches!(
        error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } | AppError::RepositoryFailed { message, .. } if message.contains("unavailable")
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_settings_inherit_facet_quality_and_persona_when_library_scope_only_coalesces_defaults()
 {
    let settings = Arc::new(CoalescingSettingsRepo::default());
    let series_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);

    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "\"wizard-movie\"",
        )
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            "series",
            "\"wizard-series\"",
        )
        .await;
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, SCORING_PERSONA_KEY, "\"Compatible\"")
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            SCORING_PERSONA_KEY,
            "series",
            "\"Audiophile\"",
        )
        .await;

    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            test_quality_profile("4k"),
            test_quality_profile("wizard-movie"),
            test_quality_profile("wizard-series"),
        ])
        .await;

    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings.clone(),
        quality_profiles,
        Arc::new(MockIndexerClient),
    );

    let library_settings = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("library settings should load");

    assert_eq!(library_settings.quality_profile_id_override, None);
    assert_eq!(library_settings.quality_profile_id, "wizard-series");
    assert_eq!(library_settings.scoring_persona_override, None);
    assert_eq!(library_settings.scoring_persona, ScoringPersona::Audiophile);

    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let movie = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Global Persona Movie".into(),
                facet: MediaFacet::Movie,
                monitored: false,
                ..Default::default()
            },
            movie_library_id,
        )
        .await
        .expect("movie title should be created");
    let series = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Facet Persona Series".into(),
                facet: MediaFacet::Series,
                monitored: false,
                ..Default::default()
            },
            series_library_id.clone(),
        )
        .await
        .expect("series title should be created");

    assert_eq!(
        app.resolve_canonical_scoring_context(&movie.title, &test_quality_profile("4k"))
            .await
            .profile()
            .criteria
            .scoring_persona,
        ScoringPersona::Compatible,
        "canonical Rego input keeps the resolved global persona"
    );
    assert_eq!(
        app.resolve_canonical_scoring_context(&series.title, &test_quality_profile("4k"))
            .await
            .profile()
            .criteria
            .scoring_persona,
        ScoringPersona::Audiophile,
        "canonical Rego input keeps the resolved facet persona"
    );

    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            SCORING_PERSONA_KEY,
            &series_library_id,
            "\"Efficient\"",
        )
        .await;
    assert_eq!(
        app.resolve_canonical_scoring_context(&series.title, &test_quality_profile("4k"))
            .await
            .profile()
            .criteria
            .scoring_persona,
        ScoringPersona::Efficient,
        "canonical Rego input keeps the resolved library persona"
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_settings_inherit_facet_routing_when_library_scope_only_coalesces_defaults() {
    let settings = Arc::new(CoalescingSettingsRepo::default());
    let series_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);

    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
            "series",
            r#"{"weaver":{"enabled":true,"category":"tv"}}"#,
        )
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            INDEXER_ROUTING_SETTINGS_KEY,
            "series",
            r#"{"nzbgeek":{"enabled":true,"categories":["5000"],"priority":7}}"#,
        )
        .await;

    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );

    let download_client_routing = app
        .get_download_client_routing(&user, "series")
        .await
        .expect("download client routing should load");
    assert_eq!(download_client_routing.len(), 1);
    assert_eq!(download_client_routing[0].client_id, "weaver");

    let indexer_routing = app
        .get_indexer_routing(&user, "series")
        .await
        .expect("indexer routing should load");
    assert_eq!(indexer_routing.len(), 1);
    assert_eq!(indexer_routing[0].indexer_id, "nzbgeek");

    let library_settings = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("library settings should load");

    assert_eq!(library_settings.download_client_routing_override, None);
    assert_eq!(library_settings.indexer_routing_override, None);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn movie_library_rejects_plexmatch_override() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let error = app
        .update_library_settings(
            &user,
            &movie_library_id,
            LibrarySettingsOverrideDraft {
                plexmatch_write_on_import: Some(true),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect_err("movie library should reject plexmatch override");

    match error {
        AppError::Validation(message)
        | AppError::ValidationRefused { message, .. }
        | AppError::ValidationRefusedWithCount { message, .. } => {
            assert!(message.contains("plexmatch_write_on_import"));
        }
        other => panic!("expected validation error, got {other:?}"),
    }
}

/// Grant rows are seeded only for the libraries that exist when an admin
/// account is provisioned. A library created afterwards has no row, and a
/// real session loads authorization from the datastore with an empty
/// per-library fallback. The catalog listing already lets catalog admins
/// through on the app-level mask; the single-title reads must agree, or a
/// title that appears in the catalog cannot be opened.
#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn catalog_admin_can_open_titles_in_library_created_after_grant_seeding() {
    let (app, mut user) = bootstrap();
    let admin = scryer_domain::UserAuthorization::full_admin();

    let library = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Kids".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/Kids".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("library should be created");
    let created = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Kids Movie".into(),
                facet: MediaFacet::Movie,
                monitored: false,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                slug: Some("kids-movie".to_string()),
                ..Default::default()
            },
            library.id.clone(),
        )
        .await
        .expect("title should be created");

    // Persist what provisioning leaves behind: the app mask plus grant rows on
    // the default libraries only, then force the next check to reload it.
    set_test_app_permissions(&app, &user.id, admin.app)
        .await
        .expect("app permission mask should be stored");
    let default_library_grants = [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
        .into_iter()
        .map(|facet| scryer_domain::LibraryGrant {
            user_id: user.id.clone(),
            library_id: scryer_domain::default_library_id_for_facet(&facet),
            permissions: admin.default_library,
        })
        .collect();
    set_test_library_grants(&app, &user.id, default_library_grants)
        .await
        .expect("library grants should be stored");
    user.authorization.loaded = false;

    let by_id = app
        .get_title(&user, &created.title.id)
        .await
        .expect("catalog admin should read a title in an ungranted library");
    assert_eq!(by_id.map(|title| title.id), Some(created.title.id.clone()));

    let by_slug = app
        .get_title_by_slug(
            &user,
            MediaFacet::Movie,
            None,
            Some(library.slug.clone()),
            "kids-movie",
        )
        .await
        .expect("catalog admin slug lookup should succeed in an ungranted library");
    assert_eq!(
        by_slug.map(|title| title.id),
        Some(created.title.id.clone())
    );

    // A full administrator also manages titles there, through both the
    // override-aware and the grant-only checks.
    app.require_library_permission(
        &user,
        &library.id,
        scryer_domain::LibraryPermission::ManageTitles,
    )
    .await
    .expect("administrator should manage titles in an ungranted library");
    assert!(
        app.has_library_permission(
            &user,
            &library.id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await
        .expect("permission check should load")
    );

    // Catalog-settings-only users keep read access but not manage-titles.
    set_test_app_permissions(&app, &user.id, AppPermissionMask::MANAGE_CATALOG_SETTINGS)
        .await
        .expect("app permission mask should be stored");
    user.authorization.loaded = false;
    let by_id = app
        .get_title(&user, &created.title.id)
        .await
        .expect("catalog-settings user should read a title in an ungranted library");
    assert_eq!(by_id.map(|title| title.id), Some(created.title.id.clone()));
    match app
        .require_library_permission(
            &user,
            &library.id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await
    {
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {}
        other => panic!("expected manage-titles to need a grant, got {other:?}"),
    }

    // Without any app-level mask the explicit grant rows still decide.
    set_test_app_permissions(&app, &user.id, AppPermissionMask::NONE)
        .await
        .expect("app permission mask should be stored");
    user.authorization.loaded = false;
    match app.get_title(&user, &created.title.id).await {
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {}
        other => panic!("expected unauthorized without a grant, got {other:?}"),
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_access_surfaces_agree_for_catalog_settings_only_users() {
    let (app, mut user) = bootstrap();

    let library = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Kids".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/Kids".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("library should be created");
    let created = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Kids Movie".into(),
                facet: MediaFacet::Movie,
                monitored: false,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                slug: Some("kids-movie".to_string()),
                ..Default::default()
            },
            library.id.clone(),
        )
        .await
        .expect("title should be created");

    // Catalog settings only: no grant rows anywhere, not a permission admin.
    set_test_app_permissions(&app, &user.id, AppPermissionMask::MANAGE_CATALOG_SETTINGS)
        .await
        .expect("app permission mask should be stored");
    set_test_library_grants(&app, &user.id, Vec::new())
        .await
        .expect("library grants should be cleared");
    user.authorization.loaded = false;

    // Every surface reaches the same verdict for a readable permission ...
    let view = scryer_domain::LibraryPermission::View;
    let listed = app
        .list_libraries_for_permission(&user, Some(MediaFacet::Movie), view)
        .await
        .expect("library listing should load");
    assert!(listed.iter().any(|candidate| candidate.id == library.id));
    let ids = app
        .authorized_library_ids(&user, Some(MediaFacet::Movie), view)
        .await
        .expect("library ids should load");
    assert!(ids.contains(&library.id));
    assert!(
        app.has_library_permission(&user, &library.id, view)
            .await
            .expect("permission check should load")
    );
    app.require_library_permission(&user, &library.id, view)
        .await
        .expect("catalog admin should read the ungranted library");
    let by_id = app
        .get_title(&user, &created.title.id)
        .await
        .expect("catalog admin should open a title in the ungranted library");
    assert_eq!(by_id.map(|title| title.id), Some(created.title.id.clone()));

    // ... and for a permission the app override never covers.
    let manage = scryer_domain::LibraryPermission::ManageTitles;
    let listed = app
        .list_libraries_for_permission(&user, Some(MediaFacet::Movie), manage)
        .await
        .expect("library listing should load");
    assert!(listed.iter().all(|candidate| candidate.id != library.id));
    let ids = app
        .authorized_library_ids(&user, Some(MediaFacet::Movie), manage)
        .await
        .expect("library ids should load");
    assert!(!ids.contains(&library.id));
    assert!(
        !app.has_library_permission(&user, &library.id, manage)
            .await
            .expect("permission check should load")
    );
    assert_matches!(
        app.require_library_permission(&user, &library.id, manage)
            .await,
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
    );
    assert!(
        !app.has_any_library_permission(&user, manage)
            .await
            .expect("permission check should load")
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn delete_preview_checks_the_title_folder_against_its_own_library_roots() {
    let (app, user) = bootstrap();
    let app = app.with_test_overrides(|services| {
        services.with_media_files(Arc::new(MockMediaFileRepo::default()))
    });
    let tempdir = tempfile::tempdir().expect("tempdir");
    let library = app
        .create_library(
            &user,
            MediaFacet::Anime,
            "Anime Archive".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: tempdir.path().to_string_lossy().to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create a non-default anime library");
    let title_dir = tempdir.path().join("Archived Serial");
    std::fs::create_dir(&title_dir).expect("create title folder");
    std::fs::write(
        title_dir.join("Archived Serial - S01E01.mkv"),
        vec![0_u8; 64],
    )
    .expect("write episode file");
    let created = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Archived Serial".into(),
                facet: MediaFacet::Anime,
                monitored: false,
                ..Default::default()
            },
            library.id.clone(),
        )
        .await
        .expect("create title in the non-default library");
    app.services
        .catalog
        .titles
        .set_folder_path(&created.title.id, title_dir.to_string_lossy().as_ref())
        .await
        .expect("set title folder");

    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: created.title.id.clone(),
            file_path: title_dir
                .join("Archived Serial - S01E01.mkv")
                .to_string_lossy()
                .into_owned(),
            size_bytes: 64,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("record owned episode file");

    // The folder sits under the title's own library root, not under the
    // facet default library's root; the guard has to look at the former.
    let preview = app
        .preview_delete_title_files(&user, &created.title.id)
        .await
        .expect("preview a delete under the title's own library root");
    assert_eq!(preview.media_count, 1);

    let bulk = app
        .preview_delete_titles_files(&user, std::slice::from_ref(&created.title.id))
        .await
        .expect("bulk preview");
    assert_eq!(bulk.items.len(), 1);
    assert_eq!(bulk.items[0].error, None);
    assert_eq!(
        bulk.items[0]
            .preview
            .as_ref()
            .map(|preview| preview.media_count),
        Some(1)
    );
}

/// The default movie library on `roots` plus a second movie library on
/// `/Volumes/Media/Other Movies`, and an unhydrated title in the default one.
async fn folder_ownership_two_movie_libraries(roots: &[&str]) -> (AppUseCase, Title) {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let movie_library = app
        .services
        .catalog
        .libraries
        .get_by_id(&movie_library_id)
        .await
        .expect("movie library should load")
        .expect("movie library should exist");
    app.services
        .catalog
        .libraries
        .update(
            &movie_library_id,
            movie_library.name.clone(),
            movie_library.slug.clone(),
            roots
                .iter()
                .enumerate()
                .map(|(index, path)| LibraryRootDraft {
                    id: None,
                    path: path.to_string(),
                    is_default: index == 0,
                })
                .collect(),
        )
        .await
        .expect("movie library roots should update");
    app.create_library(
        &user,
        MediaFacet::Movie,
        "Other Movies".to_string(),
        vec![LibraryRootDraft {
            id: None,
            path: "/Volumes/Media/Other Movies".to_string(),
            is_default: true,
        }],
        None,
    )
    .await
    .expect("second movie library should be created");
    let created = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Synthetic Ownership Film".into(),
                facet: MediaFacet::Movie,
                monitored: false,
                ..Default::default()
            },
            movie_library_id,
        )
        .await
        .expect("title should be created");
    (app, created.title)
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn folder_ownership_accepts_a_folder_in_any_root_of_the_titles_own_library() {
    let (app, title) = folder_ownership_two_movie_libraries(&[
        "/Volumes/Media/Movies",
        "/Volumes/Media/Movies 4K",
    ])
    .await;

    for folder in [
        "/Volumes/Media/Movies/Synthetic Ownership Film (2024)",
        "/Volumes/Media/Movies 4K/Synthetic Ownership Film (2024)",
    ] {
        assert!(
            !crate::folder_ownership::title_folder_is_outside_its_library(&app, &title, folder)
                .await
                .unwrap(),
            "{folder} is inside the title's own library"
        );
    }

    let mut claimant = title.clone();
    crate::folder_ownership::claim_title_folder_if_missing(
        &app,
        &mut claimant,
        Path::new("/Volumes/Media/Movies 4K/Synthetic Ownership Film (2024)"),
    )
    .await
    .expect("claim");
    assert_eq!(
        claimant.folder_path.as_deref(),
        Some("/Volumes/Media/Movies 4K/Synthetic Ownership Film (2024)"),
        "a second root of the same library is claimed as before"
    );
}

/// Two imports of one new title finishing together each claim its folder
/// from a copy that records none; the second finds the claim already made.
#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn a_second_claim_of_the_same_folder_from_a_stale_copy_succeeds() {
    let (app, title) = folder_ownership_two_movie_libraries(&["/Volumes/Media/Movies"]).await;
    let folder = "/Volumes/Media/Movies/Synthetic Ownership Film (2024)";
    let mut first = title.clone();
    crate::folder_ownership::claim_title_folder_if_missing(&app, &mut first, Path::new(folder))
        .await
        .expect("first claim");

    let mut stale = title.clone();
    assert_eq!(stale.folder_path, None);
    crate::folder_ownership::claim_title_folder_if_missing(
        &app,
        &mut stale,
        Path::new(&format!("{folder}/")),
    )
    .await
    .expect("the title already holds this folder");
    assert_eq!(stale.folder_path.as_deref(), Some(folder));
    assert_eq!(
        app.services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await
            .unwrap()
            .unwrap()
            .folder_path
            .as_deref(),
        Some(folder),
        "the stored spelling stays"
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn folder_ownership_scan_snapshot_preserves_root_and_library_boundaries() {
    let (app, title) = folder_ownership_two_movie_libraries(&["/Volumes/Media/Movies"]).await;
    let snapshot = crate::folder_ownership::ScanFolderRoots::load(&app)
        .await
        .unwrap();
    crate::folder_ownership::SCAN_FOLDER_ROOTS
        .scope(snapshot, async {
            for folder in [
                "/Volumes/Media/Movies",
                "/Volumes/Media/Other Movies",
                "/Volumes/Media",
            ] {
                let mut claimant = title.clone();
                assert!(
                    crate::folder_ownership::claim_title_folder_if_missing(
                        &app,
                        &mut claimant,
                        Path::new(folder)
                    )
                    .await
                    .is_err()
                );
                assert_eq!(claimant.folder_path, None);
            }
            assert!(
                crate::folder_ownership::title_folder_is_outside_its_library(
                    &app,
                    &title,
                    "/Volumes/Media/Other Movies/Film"
                )
                .await
                .unwrap()
            );
            let mut claimant = title.clone();
            crate::folder_ownership::claim_title_folder_if_missing(
                &app,
                &mut claimant,
                Path::new("/Volumes/Media/Movies/Film"),
            )
            .await
            .unwrap();
            assert_eq!(
                claimant.folder_path.as_deref(),
                Some("/Volumes/Media/Movies/Film")
            );
        })
        .await;
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn folder_ownership_refuses_a_folder_inside_another_librarys_root() {
    let (app, title) = folder_ownership_two_movie_libraries(&["/Volumes/Media/Movies"]).await;
    let foreign = "/Volumes/Media/Other Movies/Synthetic Ownership Film (2024)";

    assert!(
        crate::folder_ownership::title_folder_is_outside_its_library(&app, &title, foreign)
            .await
            .unwrap()
    );
    assert!(
        !crate::folder_ownership::folder_spans_a_library_root(&app, foreign)
            .await
            .unwrap(),
        "the all-roots check alone lets it through"
    );

    let mut claimant = title.clone();
    let error = crate::folder_ownership::claim_title_folder_if_missing(
        &app,
        &mut claimant,
        Path::new(foreign),
    )
    .await
    .expect_err("invalid ownership must stop the caller");
    assert_matches!(
        error,
        AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. }
    );
    let mut invalid_owner = title.clone();
    invalid_owner.folder_path = Some(foreign.to_string());
    assert!(
        crate::folder_ownership::ensure_title_folder_is_not_a_library_root(&app, &invalid_owner)
            .await
            .is_err()
    );
    assert!(
        crate::folder_ownership::title_folder_is_invalid(&app, &invalid_owner)
            .await
            .unwrap()
    );
    assert_eq!(claimant.folder_path, None);
    let stored = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .unwrap()
        .expect("title");
    assert_eq!(stored.folder_path, None);

    let mut reclaimant = title.clone();
    reclaimant.folder_path =
        Some("/Volumes/Media/Movies/Synthetic Ownership Film (2024)".to_string());
    assert!(
        !crate::folder_ownership::reclaim_stale_title_folder(
            &app,
            &mut reclaimant,
            Path::new(foreign),
        )
        .await
        .unwrap(),
        "a reclaim into another library's root is refused"
    );
    assert_eq!(
        reclaimant.folder_path.as_deref(),
        Some("/Volumes/Media/Movies/Synthetic Ownership Film (2024)")
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn folder_ownership_holds_a_multi_root_library_to_all_of_its_roots() {
    let (app, title) =
        folder_ownership_two_movie_libraries(&["/Volumes/Media/Movies", "/Volumes/Archive/Movies"])
            .await;

    assert!(
        !crate::folder_ownership::title_folder_is_outside_its_library(
            &app,
            &title,
            "/Volumes/Archive/Movies/Synthetic Ownership Film (2024)",
        )
        .await
        .unwrap()
    );
    for outside in [
        "/Volumes/Archive/Synthetic Ownership Film (2024)",
        "/Volumes/Media/Movies",
        "/Volumes/Media/Movies/../Other Movies/Synthetic Ownership Film (2024)",
    ] {
        assert!(
            crate::folder_ownership::title_folder_is_outside_its_library(&app, &title, outside)
                .await
                .unwrap(),
            "{outside} is not strictly inside a root of the title's library"
        );
    }
}

/// `/movies/<slug>` is the default library's deep link: the path builder omits
/// the library segment only for the default library. A vault copy of the same
/// film in another library shares the slug, and an unscoped lookup used to
/// answer "maps to multiple titles" for that valid link. The default library
/// wins; the unscoped lookup still widens when the default library lacks the
/// slug.
#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn unscoped_slug_lookup_prefers_the_default_library_over_a_vault_copy() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let vault = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Vault".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/Volumes/Media/Vault".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("vault library should be created");
    let new_title = |library_name: &str| NewTitle {
        name: format!("Spirited Away ({library_name})"),
        facet: MediaFacet::Movie,
        monitored: false,
        tags: vec![],
        external_ids: vec![],
        min_availability: None,
        slug: Some("spirited-away".to_string()),
        ..Default::default()
    };
    let in_vault = app
        .create_title_without_hydration_in_library(&user, new_title("vault"), vault.id.clone())
        .await
        .expect("vault title should be created");
    let in_default = app
        .create_title_without_hydration_in_library(
            &user,
            new_title("default"),
            movie_library_id.clone(),
        )
        .await
        .expect("default-library title should be created");
    assert_eq!(in_vault.title.slug.as_deref(), Some("spirited-away"));
    assert_eq!(in_default.title.slug.as_deref(), Some("spirited-away"));

    let unscoped = app
        .get_title_by_slug(&user, MediaFacet::Movie, None, None, "spirited-away")
        .await
        .expect("an unscoped lookup of a slug the default library holds succeeds");
    assert_eq!(
        unscoped.map(|title| title.id),
        Some(in_default.title.id.clone()),
        "the default library's title answers the unscoped deep link"
    );

    let scoped_to_vault = app
        .get_title_by_slug(
            &user,
            MediaFacet::Movie,
            None,
            Some(vault.slug.clone()),
            "spirited-away",
        )
        .await
        .expect("a library-scoped lookup succeeds");
    assert_eq!(
        scoped_to_vault.map(|title| title.id),
        Some(in_vault.title.id.clone())
    );

    // Only the vault holds this slug: the unscoped lookup still widens to it.
    let only_in_vault = app
        .create_title_without_hydration_in_library(
            &user,
            NewTitle {
                name: "Vault Only".into(),
                slug: Some("vault-only".to_string()),
                ..new_title("vault")
            },
            vault.id.clone(),
        )
        .await
        .expect("vault-only title should be created");
    let widened = app
        .get_title_by_slug(&user, MediaFacet::Movie, None, None, "vault-only")
        .await
        .expect("an unscoped lookup widens past an empty default library");
    assert_eq!(
        widened.map(|title| title.id),
        Some(only_in_vault.title.id.clone())
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_default_monitor_type_round_trip_and_reset_are_isolated() {
    let repo = Arc::new(StoredSettingsRepo::default());
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        repo.clone(),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let series = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let anime = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    assert_eq!(
        app.default_monitor_type_for_library(&user, &series)
            .await
            .unwrap(),
        "FUTURE_EPISODES"
    );
    app.update_library_settings(
        &user,
        &series,
        LibrarySettingsOverrideDraft {
            default_monitor_type: Some("MISSING_AND_FUTURE_EPISODES".into()),
            ..empty_library_settings_override()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        app.default_monitor_type_for_library(&user, &series)
            .await
            .unwrap(),
        "MISSING_AND_FUTURE_EPISODES"
    );
    assert_eq!(
        app.default_monitor_type_for_library(&user, &anime)
            .await
            .unwrap(),
        "FUTURE_EPISODES"
    );
    app.update_library_settings(&user, &series, empty_library_settings_override())
        .await
        .unwrap();
    assert_eq!(
        app.default_monitor_type_for_library(&user, &series)
            .await
            .unwrap(),
        "FUTURE_EPISODES"
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_default_monitor_type_invalid_choice_writes_nothing() {
    let repo = Arc::new(StoredSettingsRepo::default());
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        repo.clone(),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let library = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    repo.reset_write_log();
    for value in ["ADVANCED", "MONITORED", "unknown"] {
        let error = app
            .update_library_settings(
                &user,
                &library,
                LibrarySettingsOverrideDraft {
                    default_monitor_type: Some(value.into()),
                    ..empty_library_settings_override()
                },
            )
            .await
            .unwrap_err();
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::DefaultMonitorTypeInvalid)
        );
    }
    assert!(repo.write_log().is_empty());
}

/// A finished series: both episodes aired long ago.
fn finished_series_metadata() -> (Vec<SeasonMetadata>, Vec<EpisodeMetadata>) {
    let seasons = vec![SeasonMetadata {
        tvdb_id: 770_001,
        tmdb_id: None,
        number: 1,
        label: "Season 1".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];
    let episodes = (1..=2i32)
        .map(|number| EpisodeMetadata {
            tvdb_id: 770_100 + i64::from(number),
            tmdb_id: None,
            episode_number: number,
            name: format!("Lantern Hollow {number}"),
            aired: format!("2020-01-0{number}"),
            runtime_minutes: 24,
            is_filler: false,
            is_recap: false,
            overview: String::new(),
            absolute_number: number.to_string(),
            contiguous_absolute_number: None,
            season_number: 1,
            image_url: String::new(),
        })
        .collect();
    (seasons, episodes)
}

async fn add_finished_series(
    app: &AppUseCase,
    user: &User,
    library_id: &str,
    monitor_type: Option<scryer_domain::MonitorType>,
    monitored: bool,
) -> (Title, Vec<Episode>) {
    let outcome = app
        .add_title_with_outcome_in_library(
            user,
            NewTitle {
                name: "Lantern Hollow".into(),
                facet: MediaFacet::Series,
                monitored,
                options: scryer_domain::TitleOptions {
                    monitor_type,
                    ..Default::default()
                },
                external_ids: vec![ExternalId::new("tvdb_id", "770000")],
                ..Default::default()
            },
            library_id.to_string(),
        )
        .await
        .expect("add series");
    assert!(!outcome.reused_existing_title);
    let (seasons, episodes) = finished_series_metadata();
    app.create_series_seasons_and_episodes(&outcome.title, &seasons, &episodes, &[], &[])
        .await;
    let episodes = stored_title_episodes(app, user, &outcome.title.id).await;
    (outcome.title, episodes)
}

async fn stored_title_episodes(app: &AppUseCase, user: &User, title_id: &str) -> Vec<Episode> {
    let mut stored = Vec::new();
    for collection in app
        .list_collections(user, title_id)
        .await
        .expect("list collections")
    {
        stored.extend(
            app.list_episodes(user, &collection.id)
                .await
                .expect("list episodes"),
        );
    }
    assert_eq!(stored.len(), 2, "both episodes stored");
    stored
}

async fn series_libraries_with_defaults(app: &AppUseCase, user: &User) -> (String, String) {
    let future = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let all = app
        .create_library(
            user,
            MediaFacet::Series,
            "All episode series".into(),
            vec![LibraryRootDraft {
                id: None,
                path: "/synthetic/all-episode-series".into(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create library")
        .id;
    for (library, value) in [(&future, "FUTURE_EPISODES"), (&all, "ALL_EPISODES")] {
        app.update_library_settings(
            user,
            library,
            LibrarySettingsOverrideDraft {
                default_monitor_type: Some(value.into()),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect("save library default monitoring");
    }
    (future, all)
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn add_title_without_monitor_type_applies_the_library_default() {
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let (future, all) = series_libraries_with_defaults(&app, &user).await;

    let (title, episodes) = add_finished_series(&app, &user, &future, None, true).await;
    assert_eq!(
        title.options.monitor_type,
        Some(scryer_domain::MonitorType::FutureEpisodes)
    );
    assert!(episodes.iter().all(|episode| !episode.monitored));

    let (title, episodes) = add_finished_series(&app, &user, &all, None, true).await;
    assert_eq!(
        title.options.monitor_type,
        Some(scryer_domain::MonitorType::AllEpisodes)
    );
    assert!(episodes.iter().all(|episode| episode.monitored));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn add_title_keeps_an_explicit_monitor_type_and_unmonitored_flag() {
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let (future, all) = series_libraries_with_defaults(&app, &user).await;

    let (title, episodes) = add_finished_series(
        &app,
        &user,
        &future,
        Some(scryer_domain::MonitorType::AllEpisodes),
        true,
    )
    .await;
    assert_eq!(
        title.options.monitor_type,
        Some(scryer_domain::MonitorType::AllEpisodes)
    );
    assert!(episodes.iter().all(|episode| episode.monitored));

    let (title, episodes) = add_finished_series(
        &app,
        &user,
        &all,
        Some(scryer_domain::MonitorType::FutureEpisodes),
        true,
    )
    .await;
    assert_eq!(
        title.options.monitor_type,
        Some(scryer_domain::MonitorType::FutureEpisodes)
    );
    assert!(episodes.iter().all(|episode| !episode.monitored));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn add_title_unmonitored_in_an_all_episodes_library_monitors_nothing() {
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let (_, all) = series_libraries_with_defaults(&app, &user).await;

    let (title, episodes) = add_finished_series(&app, &user, &all, None, false).await;
    assert!(!title.monitored);
    assert!(episodes.iter().all(|episode| !episode.monitored));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn re_adding_a_title_keeps_its_monitoring_and_episode_selections() {
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let (_, all) = series_libraries_with_defaults(&app, &user).await;
    let (title, episodes) = add_finished_series(&app, &user, &all, None, true).await;
    app.set_episode_monitored(&user, &episodes[0].id, false)
        .await
        .expect("unmonitor one episode");

    // The library's default changes before the same title is added again.
    app.update_library_settings(
        &user,
        &all,
        LibrarySettingsOverrideDraft {
            default_monitor_type: Some("FUTURE_EPISODES".into()),
            ..empty_library_settings_override()
        },
    )
    .await
    .expect("change library default monitoring");
    let again = app
        .add_title_with_outcome_in_library(
            &user,
            NewTitle {
                name: "Lantern Hollow".into(),
                facet: MediaFacet::Series,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb_id", "770000")],
                ..Default::default()
            },
            all.clone(),
        )
        .await
        .expect("re-add series");
    assert!(again.reused_existing_title);
    assert_eq!(again.title.id, title.id);
    assert_eq!(
        again.title.options.monitor_type,
        Some(scryer_domain::MonitorType::AllEpisodes)
    );

    let stored = stored_title_episodes(&app, &user, &title.id).await;
    let monitored_by_id: HashMap<_, _> = stored
        .iter()
        .map(|episode| (episode.id.clone(), episode.monitored))
        .collect();
    assert_eq!(monitored_by_id.get(&episodes[0].id), Some(&false));
    assert_eq!(monitored_by_id.get(&episodes[1].id), Some(&true));
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_default_tags_are_given_to_new_titles_and_follow_the_registry() {
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let (_, all) = series_libraries_with_defaults(&app, &user).await;
    let save = |tags: Vec<&str>| LibrarySettingsOverrideDraft {
        default_title_tags: Some(tags.into_iter().map(String::from).collect()),
        ..empty_library_settings_override()
    };

    for undefined in [vec!["ember-remux"], vec!["scryer:monitor-type:none"]] {
        let error = app
            .update_library_settings(&user, &all, save(undefined))
            .await
            .expect_err("an undefined tag is refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::CatalogReason::parse),
            Some(crate::CatalogReason::NotDefinedTag)
        );
    }

    let remux = app
        .create_title_tag_definition(&user, "ember-remux", None)
        .await
        .expect("define tag");
    app.create_title_tag_definition(&user, "night-shelf", None)
        .await
        .expect("define tag");
    let saved = app
        .update_library_settings(&user, &all, save(vec![" Ember-Remux ", "ember-remux"]))
        .await
        .expect("save default tags");
    assert_eq!(saved.default_title_tags, ["ember-remux"]);

    let added = app
        .add_title_with_outcome_in_library(
            &user,
            NewTitle {
                name: "Cinder Vale".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec!["night-shelf".into()],
                external_ids: vec![ExternalId::new("tvdb_id", "770001")],
                ..Default::default()
            },
            all.clone(),
        )
        .await
        .expect("add series");
    let labels: Vec<_> = added
        .title
        .tags
        .iter()
        .filter(|tag| !tag.starts_with("scryer:"))
        .cloned()
        .collect();
    assert_eq!(labels, ["night-shelf", "ember-remux"]);

    app.update_title_tag_definition(&user, &remux.id, Some("uhd-remux".into()), None)
        .await
        .expect("rename tag");
    assert_eq!(
        app.get_library_settings(&user, &all)
            .await
            .expect("read settings")
            .default_title_tags,
        ["uhd-remux"]
    );

    app.delete_title_tag_definition(&user, &remux.id)
        .await
        .expect("delete tag");
    assert!(
        app.get_library_settings(&user, &all)
            .await
            .expect("read settings")
            .default_title_tags
            .is_empty()
    );
}

/// Every directory and file under `root`, sorted, with file bytes, so a test
/// can prove a catalog edit left the disk exactly as it was.
pub(super) fn root_removal_disk_snapshot(root: &std::path::Path) -> Vec<(String, Option<Vec<u8>>)> {
    fn walk(
        base: &std::path::Path,
        dir: &std::path::Path,
        out: &mut Vec<(String, Option<Vec<u8>>)>,
    ) {
        for entry in std::fs::read_dir(dir).expect("read fixture dir") {
            let path = entry.expect("fixture dir entry").path();
            let relative = path
                .strip_prefix(base)
                .expect("fixture path under base")
                .to_string_lossy()
                .to_string();
            if path.is_dir() {
                out.push((format!("{relative}/"), None));
                walk(base, &path, out);
            } else {
                out.push((
                    relative,
                    Some(std::fs::read(&path).expect("read fixture file")),
                ));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

struct RootRemovalFixture {
    app: AppUseCase,
    user: User,
    temp: tempfile::TempDir,
    library_id: String,
    root_a_id: String,
    root_b_id: String,
    root_b_path: String,
    titles_on_a: Vec<Title>,
    title_on_b: Title,
}

impl RootRemovalFixture {
    async fn new() -> Self {
        let (app, user) = bootstrap();
        let temp = tempfile::tempdir().expect("root removal tempdir");
        let root_a = temp.path().join("synthetic-disk-a");
        let root_b = temp.path().join("synthetic-disk-b");
        std::fs::create_dir_all(&root_a).expect("create root a");
        std::fs::create_dir_all(&root_b).expect("create root b");
        let library = app
            .create_library(
                &user,
                MediaFacet::Movie,
                "Synthetic Movies".to_string(),
                vec![
                    LibraryRootDraft {
                        id: None,
                        path: root_a.to_string_lossy().to_string(),
                        is_default: true,
                    },
                    LibraryRootDraft {
                        id: None,
                        path: root_b.to_string_lossy().to_string(),
                        is_default: false,
                    },
                ],
                None,
            )
            .await
            .expect("create two-root library");
        let root_a_id = library.roots[0].id.clone();
        let root_b_id = library.roots[1].id.clone();

        let mut titles_on_a = Vec::new();
        for (name, year, folder) in [
            ("Synthetic Movie One", 2001, "Synthetic Movie One (2001)"),
            ("Synthetic Movie Two", 2002, "Synthetic Movie Two (2002)"),
        ] {
            titles_on_a.push(
                Self::seed_title(
                    &app,
                    &user,
                    &library.id,
                    &root_a_id,
                    &root_a,
                    name,
                    year,
                    folder,
                )
                .await,
            );
        }
        let title_on_b = Self::seed_title(
            &app,
            &user,
            &library.id,
            &root_b_id,
            &root_b,
            "Synthetic Movie Three",
            2003,
            "Synthetic Movie Three (2003)",
        )
        .await;
        std::fs::write(root_a.join("stray.synthetic"), b"stray bytes").expect("write stray file");

        Self {
            app,
            user,
            library_id: library.id,
            root_a_id,
            root_b_id,
            root_b_path: root_b.to_string_lossy().to_string(),
            titles_on_a,
            title_on_b,
            temp,
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn seed_title(
        app: &AppUseCase,
        user: &User,
        library_id: &str,
        root_id: &str,
        root_path: &std::path::Path,
        name: &str,
        year: i32,
        folder_name: &str,
    ) -> Title {
        let title = app
            .create_title_without_hydration_in_library(
                user,
                NewTitle {
                    name: name.to_string(),
                    facet: MediaFacet::Movie,
                    monitored: false,
                    year: Some(year),
                    root_folder_id: Some(root_id.to_string()),
                    ..Default::default()
                },
                library_id.to_string(),
            )
            .await
            .expect("create synthetic title")
            .title;
        app.services
            .catalog
            .titles
            .update_metadata(&title.id, None, None, None, Some(root_id.to_string()))
            .await
            .expect("set title root");
        let folder = root_path.join(folder_name);
        std::fs::create_dir_all(&folder).expect("create title folder");
        app.services
            .catalog
            .titles
            .set_folder_path(&title.id, folder.to_string_lossy().as_ref())
            .await
            .expect("set title folder");
        for (file_name, content) in [
            ("synthetic.mkv", format!("{name} video").into_bytes()),
            ("synthetic.srt", format!("{name} subtitle").into_bytes()),
        ] {
            std::fs::write(folder.join(file_name), content).expect("write fixture file");
        }
        app.services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await
            .expect("reload title")
            .expect("seeded title exists")
    }

    fn only_root_b(&self) -> Vec<LibraryRootDraft> {
        vec![LibraryRootDraft {
            id: Some(self.root_b_id.clone()),
            path: self.root_b_path.clone(),
            is_default: true,
        }]
    }

    async fn title_exists(&self, title_id: &str) -> bool {
        self.app
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await
            .expect("title lookup")
            .is_some()
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_dropping_a_root_removes_its_titles_and_leaves_files_alone() {
    let fixture = RootRemovalFixture::new().await;
    assert!(
        fixture
            .titles_on_a
            .iter()
            .all(|title| title.root_folder_id == fixture.root_a_id)
    );
    let before = root_removal_disk_snapshot(fixture.temp.path());
    assert!(before.len() >= 10, "fixture tree is populated: {before:?}");

    let updated = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(fixture.only_root_b()),
            Some(vec![fixture.root_a_id.clone()]),
            None,
        )
        .await
        .expect("dropping a root with titles under it succeeds");

    assert_eq!(updated.removed_title_count, 2);
    assert_eq!(
        updated
            .library
            .roots
            .iter()
            .map(|root| root.id.as_str())
            .collect::<Vec<_>>(),
        vec![fixture.root_b_id.as_str()]
    );
    for title in &fixture.titles_on_a {
        assert!(
            !fixture.title_exists(&title.id).await,
            "{} removed",
            title.name
        );
    }
    assert!(fixture.title_exists(&fixture.title_on_b.id).await);
    assert_eq!(root_removal_disk_snapshot(fixture.temp.path()), before);

    // A second save with the same roots removes nothing more.
    let again = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(fixture.only_root_b()),
            None,
            None,
        )
        .await
        .expect("resaving the kept roots succeeds");
    assert_eq!(again.removed_title_count, 0);
    assert!(fixture.title_exists(&fixture.title_on_b.id).await);
    assert_eq!(root_removal_disk_snapshot(fixture.temp.path()), before);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_refuses_a_stored_root_resubmitted_without_its_id() {
    let fixture = RootRemovalFixture::new().await;
    let before = root_removal_disk_snapshot(fixture.temp.path());
    // Root B keeps its id; root A comes back at its own path with none.
    let library = fixture
        .app
        .services
        .catalog
        .libraries
        .get_by_id(&fixture.library_id)
        .await
        .expect("library lookup")
        .expect("library exists");
    let drafts = library
        .roots
        .iter()
        .map(|root| LibraryRootDraft {
            id: (root.id == fixture.root_b_id).then(|| root.id.clone()),
            path: format!("{}/", root.path),
            is_default: root.is_default,
        })
        .collect::<Vec<_>>();

    let error = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(drafts),
            None,
            None,
        )
        .await
        .expect_err("a stored root sent by path alone is refused");

    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
        Some(crate::LibraryReason::RootIdRequired)
    );
    for title in fixture.titles_on_a.iter().chain([&fixture.title_on_b]) {
        assert!(fixture.title_exists(&title.id).await, "{} kept", title.name);
    }
    let after = fixture
        .app
        .services
        .catalog
        .libraries
        .get_by_id(&fixture.library_id)
        .await
        .expect("library lookup")
        .expect("library exists");
    assert_eq!(
        after
            .roots
            .iter()
            .map(|root| (root.id.as_str(), root.path.as_str()))
            .collect::<Vec<_>>(),
        library
            .roots
            .iter()
            .map(|root| (root.id.as_str(), root.path.as_str()))
            .collect::<Vec<_>>()
    );
    assert_eq!(root_removal_disk_snapshot(fixture.temp.path()), before);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_dropping_a_root_refuses_while_a_title_under_it_is_claimed() {
    let fixture = RootRemovalFixture::new().await;
    let before = root_removal_disk_snapshot(fixture.temp.path());
    fixture.app.runtime.library.location_ownership.claim_all(
        "synthetic-move",
        &[crate::location::ownership_guard::OwnedEntity::Title(
            fixture.titles_on_a[1].id.clone(),
        )],
    );

    let error = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(fixture.only_root_b()),
            Some(vec![fixture.root_a_id.clone()]),
            None,
        )
        .await
        .expect_err("a claimed title blocks dropping its root");

    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
        Some(crate::LibraryReason::RootTitlesBusy)
    );
    for title in fixture.titles_on_a.iter().chain([&fixture.title_on_b]) {
        assert!(fixture.title_exists(&title.id).await, "{} kept", title.name);
    }
    let library = fixture
        .app
        .services
        .catalog
        .libraries
        .get_by_id(&fixture.library_id)
        .await
        .expect("library lookup")
        .expect("library exists");
    assert_eq!(
        library
            .roots
            .iter()
            .map(|root| root.id.as_str())
            .collect::<Vec<_>>(),
        vec![fixture.root_a_id.as_str(), fixture.root_b_id.as_str()]
    );
    assert_eq!(root_removal_disk_snapshot(fixture.temp.path()), before);
}

impl RootRemovalFixture {
    async fn stored_root_ids(&self) -> Vec<String> {
        self.app
            .services
            .catalog
            .libraries
            .get_by_id(&self.library_id)
            .await
            .expect("library lookup")
            .expect("library exists")
            .roots
            .into_iter()
            .map(|root| root.id)
            .collect()
    }

    async fn assert_nothing_removed(&self, before: &[(String, Option<Vec<u8>>)]) {
        for title in self.titles_on_a.iter().chain([&self.title_on_b]) {
            assert!(self.title_exists(&title.id).await, "{} kept", title.name);
        }
        assert_eq!(
            self.stored_root_ids().await,
            vec![self.root_a_id.clone(), self.root_b_id.clone()]
        );
        assert_eq!(root_removal_disk_snapshot(self.temp.path()), before);
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_refuses_a_root_removal_it_does_not_acknowledge() {
    let fixture = RootRemovalFixture::new().await;
    let before = root_removal_disk_snapshot(fixture.temp.path());
    let root_a_path = fixture
        .app
        .services
        .catalog
        .libraries
        .get_by_id(&fixture.library_id)
        .await
        .expect("library lookup")
        .expect("library exists")
        .roots
        .into_iter()
        .find(|root| root.id == fixture.root_a_id)
        .expect("root a stored")
        .path;

    for acknowledged in [None, Some(Vec::new())] {
        let error = fixture
            .app
            .update_library_with_outcome(
                &fixture.user,
                &fixture.library_id,
                None,
                Some(fixture.only_root_b()),
                acknowledged,
                None,
            )
            .await
            .expect_err("an unacknowledged root removal is refused");

        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::RootRemovalNotAcknowledged)
        );
        let facts = error.refusal_facts();
        let fact = |key: &str| {
            facts
                .iter()
                .find(|fact| fact.key == key)
                .map(|fact| fact.value.clone())
        };
        assert_eq!(
            fact(crate::error_reasons::library::ROOT_REMOVAL_UNACKNOWLEDGED_IDS_FACT),
            Some(crate::RefusalFactValue::List(vec![
                fixture.root_a_id.clone()
            ]))
        );
        assert_eq!(
            fact(crate::error_reasons::library::ROOT_REMOVAL_UNACKNOWLEDGED_PATHS_FACT),
            Some(crate::RefusalFactValue::List(vec![root_a_path.clone()]))
        );
        fixture.assert_nothing_removed(&before).await;
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_refuses_an_acknowledgement_for_a_root_it_does_not_drop() {
    let fixture = RootRemovalFixture::new().await;
    let before = root_removal_disk_snapshot(fixture.temp.path());

    for (stray, label) in [
        (fixture.root_b_id.clone(), "a kept root"),
        ("synthetic-unknown-root".to_string(), "an unknown root"),
    ] {
        let error = fixture
            .app
            .update_library_with_outcome(
                &fixture.user,
                &fixture.library_id,
                None,
                Some(fixture.only_root_b()),
                Some(vec![fixture.root_a_id.clone(), stray.clone()]),
                None,
            )
            .await
            .expect_err("acknowledging a root the edit keeps is refused");

        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::RootRemovalMismatch),
            "{label}"
        );
        let mismatched = error
            .refusal_facts()
            .iter()
            .find(|fact| {
                fact.key == crate::error_reasons::library::ROOT_REMOVAL_MISMATCHED_IDS_FACT
            })
            .map(|fact| fact.value.clone());
        assert_eq!(
            mismatched,
            Some(crate::RefusalFactValue::List(vec![stray])),
            "{label}"
        );
        fixture.assert_nothing_removed(&before).await;
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_ignores_removal_acknowledgements_without_a_root_list() {
    let fixture = RootRemovalFixture::new().await;
    let before = root_removal_disk_snapshot(fixture.temp.path());

    let updated = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            Some("Synthetic Movies Renamed".to_string()),
            None,
            Some(vec![fixture.root_a_id.clone()]),
            None,
        )
        .await
        .expect("a name-only edit ignores the acknowledgement");

    assert_eq!(updated.removed_title_count, 0);
    assert_eq!(updated.library.name, "Synthetic Movies Renamed");
    fixture.assert_nothing_removed(&before).await;
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_refuses_a_duplicated_root_id_before_removing_anything() {
    let fixture = RootRemovalFixture::new().await;
    let before = root_removal_disk_snapshot(fixture.temp.path());
    let mut drafts = fixture.only_root_b();
    let mut duplicate = drafts[0].clone();
    duplicate.path = fixture
        .temp
        .path()
        .join("synthetic-disk-c")
        .to_string_lossy()
        .to_string();
    duplicate.is_default = false;
    drafts.push(duplicate);

    let error = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(drafts),
            Some(vec![fixture.root_a_id.clone()]),
            None,
        )
        .await
        .expect_err("one root id twice in a draft is refused");

    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
        Some(crate::LibraryReason::RootIdDuplicated)
    );
    fixture.assert_nothing_removed(&before).await;
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_refuses_a_taken_name_before_removing_titles() {
    let fixture = RootRemovalFixture::new().await;
    let other_root = fixture.temp.path().join("synthetic-disk-other");
    std::fs::create_dir_all(&other_root).expect("create other root");
    fixture
        .app
        .create_library(
            &fixture.user,
            MediaFacet::Movie,
            "Synthetic Taken".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: other_root.to_string_lossy().to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create the library holding the name");
    let before = root_removal_disk_snapshot(fixture.temp.path());

    let error = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            Some("Synthetic Taken".to_string()),
            Some(fixture.only_root_b()),
            Some(vec![fixture.root_a_id.clone()]),
            None,
        )
        .await
        .expect_err("a rename onto a taken name is refused");

    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
        Some(crate::LibraryReason::NameTaken)
    );
    fixture.assert_nothing_removed(&before).await;
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_dropping_a_root_refuses_while_a_title_under_it_is_being_deleted() {
    let fixture = RootRemovalFixture::new().await;
    let before = root_removal_disk_snapshot(fixture.temp.path());
    // What an activated title-deletion guard records while that deletion runs.
    fixture
        .app
        .runtime
        .acquisition
        .titles_in_deletion
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(fixture.titles_on_a[0].id.clone());

    let error = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(fixture.only_root_b()),
            Some(vec![fixture.root_a_id.clone()]),
            None,
        )
        .await
        .expect_err("a title already being deleted blocks dropping its root");

    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
        Some(crate::LibraryReason::RootTitlesBusy)
    );
    fixture.assert_nothing_removed(&before).await;
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn update_library_cancels_the_library_scan_only_when_a_root_is_removed() {
    let fixture = RootRemovalFixture::new().await;
    let tracker = &fixture.app.runtime.library.library_scan_tracker;
    let session_id = "synthetic-root-removal-scan";
    tracker
        .start_session_with_id_for_library(
            session_id.to_string(),
            MediaFacet::Movie,
            Some(fixture.library_id.clone()),
            LibraryScanMode::Full,
        )
        .await
        .expect("start a library scan");
    let token = fixture
        .app
        .ensure_library_scan_cancellation_token(session_id, LibraryScanMode::Full)
        .await
        .expect("full scans carry a cancellation token");

    // Adding a root leaves the running scan alone.
    let root_c = fixture.temp.path().join("synthetic-disk-c");
    std::fs::create_dir_all(&root_c).expect("create root c");
    let mut drafts = fixture
        .app
        .services
        .catalog
        .libraries
        .get_by_id(&fixture.library_id)
        .await
        .expect("library lookup")
        .expect("library exists")
        .roots
        .into_iter()
        .map(|root| LibraryRootDraft {
            id: Some(root.id),
            path: root.path,
            is_default: root.is_default,
        })
        .collect::<Vec<_>>();
    drafts.push(LibraryRootDraft {
        id: None,
        path: root_c.to_string_lossy().to_string(),
        is_default: false,
    });
    fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(drafts),
            None,
            None,
        )
        .await
        .expect("adding a root succeeds");
    assert!(tracker.get_session(session_id).await.is_some());
    assert!(!token.is_cancelled());

    // Removing one cancels it before any title is taken out.
    let mut kept = fixture.only_root_b();
    kept.push(LibraryRootDraft {
        id: None,
        path: root_c.to_string_lossy().to_string(),
        is_default: false,
    });
    let kept = crate::lib_tests::with_stored_root_ids(
        &fixture
            .app
            .services
            .catalog
            .libraries
            .get_by_id(&fixture.library_id)
            .await
            .expect("library lookup")
            .expect("library exists"),
        kept,
    );
    let updated = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(kept),
            Some(vec![fixture.root_a_id.clone()]),
            None,
        )
        .await
        .expect("dropping a root succeeds");
    assert_eq!(updated.removed_title_count, 2);
    assert!(tracker.get_session(session_id).await.is_none());
    assert!(token.is_cancelled());
}

/// The disk owner caches and bounds only configured roots, so creating a
/// library and adding a root install them, and a path outside every root
/// stays application data.
#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn library_root_writes_install_the_roots_on_the_disk_owner() {
    use crate::disk::{Disk, VolumeClass};
    let (app, admin) = bootstrap();
    let first = std::path::Path::new("/synthetic/invented-films");
    let second = std::path::Path::new("/synthetic/invented-features");
    let disk = Disk::process();
    assert_eq!(disk.class_of(&first.join("a.mkv")), VolumeClass::AppData);

    let library = app
        .create_library(
            &admin,
            MediaFacet::Movie,
            "Invented films".into(),
            vec![LibraryRootDraft {
                id: None,
                path: first.to_string_lossy().into(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create library");
    assert_eq!(
        disk.class_of(&first.join("a.mkv")),
        VolumeClass::LibraryRoot
    );
    assert_eq!(disk.class_of(&second.join("a.mkv")), VolumeClass::AppData);

    let roots = library
        .roots
        .iter()
        .map(|root| LibraryRootDraft {
            id: Some(root.id.clone()),
            path: root.path.clone(),
            is_default: root.is_default,
        })
        .chain([LibraryRootDraft {
            id: None,
            path: second.to_string_lossy().into(),
            is_default: false,
        }])
        .collect();
    app.update_library(&admin, &library.id, None, Some(roots), None)
        .await
        .expect("add a root");
    assert_eq!(
        disk.class_of(&first.join("a.mkv")),
        VolumeClass::LibraryRoot
    );
    assert_eq!(
        disk.class_of(&second.join("a.mkv")),
        VolumeClass::LibraryRoot
    );
    assert_eq!(
        disk.class_of(std::path::Path::new("/synthetic/elsewhere/a.mkv")),
        VolumeClass::AppData
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn viewable_facets_follow_the_member_s_library_grants() {
    let (app, admin) = bootstrap();
    let mut library_ids = Vec::new();
    for (facet, name) in [
        (MediaFacet::Movie, "Hollowmere movies"),
        (MediaFacet::Series, "Hollowmere series"),
    ] {
        let library = app
            .create_library(
                &admin,
                facet,
                name.into(),
                vec![LibraryRootDraft {
                    id: None,
                    path: format!("/synthetic/{}", name.replace(' ', "-")),
                    is_default: true,
                }],
                None,
            )
            .await
            .expect("create library");
        library_ids.push(library.id);
    }
    let member = |grants: &[(usize, scryer_domain::LibraryPermission)]| {
        let mut user = test_user_with_app_permissions("hollowmere-member", AppPermissionMask::NONE);
        for (index, permission) in grants {
            user.authorization.libraries.insert(
                library_ids[*index].clone(),
                scryer_domain::LibraryPermissionMask::from_permissions([*permission]),
            );
        }
        user
    };

    use scryer_domain::LibraryPermission::*;
    for (actor, expected) in [
        (member(&[(0, View)]), vec![MediaFacet::Movie]),
        (member(&[(1, Request)]), vec![MediaFacet::Series]),
        (
            member(&[(0, ManageTitles), (1, ManageLibrary)]),
            vec![MediaFacet::Movie, MediaFacet::Series],
        ),
        // Resolving imports alone is not a reason to open the catalog.
        (member(&[(0, ResolveImports)]), vec![]),
        (member(&[]), vec![]),
    ] {
        assert_eq!(
            app.viewable_facets(&actor).await.expect("viewable facets"),
            expected
        );
    }
    let viewable = app.viewable_facets(&admin).await.expect("admin facets");
    assert!(
        viewable.contains(&MediaFacet::Movie) && viewable.contains(&MediaFacet::Series),
        "an administrator keeps every catalog: {viewable:?}"
    );
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn series_monitor_specials_resolve_from_the_facet_then_the_library() {
    let (app, user) = bootstrap();
    let series_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut title = make_due_hydration_title("series-specials", MediaFacet::Series, 1);

    let baseline = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("series library settings should load");
    assert_eq!(baseline.monitor_specials_override, None);
    assert_eq!(baseline.monitor_specials, Some(false));
    assert!(!app.resolve_title_monitor_specials(&title).await);

    app.update_media_settings(
        &user,
        MediaFacet::Series,
        UpdateMediaSettings {
            monitor_specials: Some(true),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("series facet specials should save");
    let facet = app
        .get_media_settings(&user, MediaFacet::Series)
        .await
        .expect("series media settings should load");
    assert_eq!(facet.monitor_specials, Some(true));
    assert!(app.resolve_title_monitor_specials(&title).await);

    app.update_library_settings(
        &user,
        &series_library_id,
        LibrarySettingsOverrideDraft {
            monitor_specials: Some(false),
            ..empty_library_settings_override()
        },
    )
    .await
    .expect("series library specials override should save");
    let overridden = app
        .get_library_settings(&user, &series_library_id)
        .await
        .expect("series library settings should reload");
    assert_eq!(overridden.monitor_specials_override, Some(false));
    assert_eq!(overridden.monitor_specials, Some(false));
    assert!(!app.resolve_title_monitor_specials(&title).await);

    // The title's own choice wins over both settings.
    title.assign_from_tag_bag(&["scryer:monitor-specials:true".to_string()]);
    assert!(app.resolve_title_monitor_specials(&title).await);

    // The anime setting stays separate from the series one.
    let anime_title = make_due_hydration_title("anime-specials", MediaFacet::Anime, 2);
    assert!(!app.resolve_title_monitor_specials(&anime_title).await);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn movie_monitor_specials_are_refused_with_the_movie_reason() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let facet_error = app
        .update_media_settings(
            &user,
            MediaFacet::Movie,
            UpdateMediaSettings {
                monitor_specials: Some(true),
                ..empty_update_media_settings()
            },
        )
        .await
        .expect_err("movies have no specials setting");
    assert_eq!(
        facet_error
            .validation_reason()
            .and_then(crate::SettingsReason::parse),
        Some(crate::SettingsReason::MonitorSpecialsNotValidForMovies)
    );

    let library_error = app
        .update_library_settings(
            &user,
            &movie_library_id,
            LibrarySettingsOverrideDraft {
                monitor_specials: Some(true),
                ..empty_library_settings_override()
            },
        )
        .await
        .expect_err("movie libraries have no specials setting");
    assert_eq!(
        library_error
            .validation_reason()
            .and_then(crate::SettingsReason::parse),
        Some(crate::SettingsReason::MonitorSpecialsNotValidForMovies)
    );
}

/// Which facets a setting may be saved for, and the refusal the others get,
/// for the facet's own settings and for a library's overrides.
#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn settings_that_belong_to_some_facets_are_refused_for_the_others() {
    let (app, user) = bootstrap();
    let facets = [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime];
    let episodic = [false, true, true];
    let anime_only = [false, false, true];
    let movies_only = [true, false, false];
    let availability = || crate::settings::runtime::MovieAvailabilityOverrides {
        delay_days: Some(3),
        ..Default::default()
    };

    let media = |update: UpdateMediaSettings| update;
    let media_cases = [
        (
            media(UpdateMediaSettings {
                use_season_folders: Some(false),
                ..empty_update_media_settings()
            }),
            episodic,
            crate::SettingsReason::SeasonFolderTemplatesOnlySupportedSeriesAnime,
        ),
        (
            media(UpdateMediaSettings {
                monitor_specials: Some(true),
                ..empty_update_media_settings()
            }),
            episodic,
            crate::SettingsReason::MonitorSpecialsNotValidForMovies,
        ),
        (
            media(UpdateMediaSettings {
                plexmatch_write_on_import: Some(true),
                ..empty_update_media_settings()
            }),
            episodic,
            crate::SettingsReason::PlexmatchWriteImportOnlyValidSeriesAnime,
        ),
        (
            media(UpdateMediaSettings {
                inter_season_movies: Some(true),
                ..empty_update_media_settings()
            }),
            anime_only,
            crate::SettingsReason::AnimeSpecificSettingsRequireScopeAnime,
        ),
        (
            media(UpdateMediaSettings {
                movie_availability: availability(),
                ..empty_update_media_settings()
            }),
            movies_only,
            crate::SettingsReason::MovieAvailabilitySettingsRequireScopeMovie,
        ),
    ];
    for (update, allowed, reason) in media_cases {
        for (facet, allowed) in facets.iter().zip(allowed) {
            let saved = app
                .update_media_settings(&user, facet.clone(), update.clone())
                .await;
            assert_eq!(
                saved
                    .err()
                    .and_then(|error| error.validation_reason())
                    .and_then(crate::SettingsReason::parse),
                (!allowed).then_some(reason),
                "{facet:?}: {reason}"
            );
        }
    }

    let library_cases = [
        (
            LibrarySettingsOverrideDraft {
                use_season_folders: Some(false),
                ..empty_library_settings_override()
            },
            episodic,
            crate::SettingsReason::SeasonFoldersOnlyValidSeriesAnimeLibraries,
        ),
        (
            LibrarySettingsOverrideDraft {
                plexmatch_write_on_import: Some(true),
                ..empty_library_settings_override()
            },
            episodic,
            crate::SettingsReason::PlexmatchWriteImportOnlyValidSeriesAnimeLibraries,
        ),
        (
            LibrarySettingsOverrideDraft {
                inter_season_movies: Some(true),
                ..empty_library_settings_override()
            },
            anime_only,
            crate::SettingsReason::AnimeSpecificSettingsRequireAnimeLibrary,
        ),
        (
            LibrarySettingsOverrideDraft {
                movie_availability: availability(),
                ..empty_library_settings_override()
            },
            movies_only,
            crate::SettingsReason::MovieAvailabilitySettingsRequireMovieLibrary,
        ),
    ];
    for (draft, allowed, reason) in library_cases {
        for (facet, allowed) in facets.iter().zip(allowed) {
            let library_id = scryer_domain::default_library_id_for_facet(facet);
            let saved = app
                .update_library_settings(&user, &library_id, draft.clone())
                .await;
            assert_eq!(
                saved
                    .err()
                    .and_then(|error| error.validation_reason())
                    .and_then(crate::SettingsReason::parse),
                (!allowed).then_some(reason),
                "{facet:?}: {reason}"
            );
        }
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn each_facet_reads_only_the_settings_it_has() {
    let (app, user) = bootstrap();
    for (facet, episodic, anime, movie) in [
        (MediaFacet::Movie, false, false, true),
        (MediaFacet::Series, true, false, false),
        (MediaFacet::Anime, true, true, false),
    ] {
        let settings = app
            .get_media_settings(&user, facet.clone())
            .await
            .expect("media settings load");
        assert_eq!(settings.season_folder_template.is_some(), episodic);
        assert_eq!(settings.specials_folder_template.is_some(), episodic);
        assert_eq!(settings.monitor_specials.is_some(), episodic);
        assert_eq!(settings.plexmatch_write_on_import.is_some(), episodic);
        assert_eq!(settings.filler_policy.is_some(), anime);
        assert_eq!(settings.recap_policy.is_some(), anime);
        assert_eq!(settings.inter_season_movies.is_some(), anime);
        assert_eq!(settings.monitor_filler_movies.is_some(), anime);
        assert_eq!(settings.movie_availability.is_some(), movie);

        let library = app
            .get_library_settings(&user, &scryer_domain::default_library_id_for_facet(&facet))
            .await
            .expect("library settings load");
        assert_eq!(library.monitor_specials.is_some(), episodic);
        assert_eq!(library.filler_policy.is_some(), anime);
        assert_eq!(library.recap_policy.is_some(), anime);
        assert_eq!(library.inter_season_movies.is_some(), anime);
        assert_eq!(library.monitor_filler_movies.is_some(), anime);
        assert_eq!(library.movie_availability.is_some(), movie);
    }
}

/// A title whose facet cannot be read is in no title read, so a root that
/// holds one cannot be dropped, and the refusal comes before the readable
/// titles beside it are taken out of the catalog.
#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn a_root_holding_an_unreadable_title_is_not_dropped_and_loses_no_title() {
    let mut fixture = RootRemovalFixture::new().await;
    let readable = fixture.app.clone();
    let before = root_removal_disk_snapshot(fixture.temp.path());
    fixture.app = with_unreadable_title(&readable, &fixture.library_id, &fixture.root_a_id).await;

    let error = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(fixture.only_root_b()),
            Some(vec![fixture.root_a_id.clone()]),
            None,
        )
        .await
        .expect_err("the root still holds a title");
    assert_eq!(
        error.validation_reason(),
        Some("LIBRARY_HOLDS_UNREADABLE_TITLES")
    );
    fixture.assert_nothing_removed(&before).await;

    // One on the root that stays does not hold the other.
    fixture.app = with_unreadable_title(&readable, &fixture.library_id, &fixture.root_b_id).await;
    let updated = fixture
        .app
        .update_library_with_outcome(
            &fixture.user,
            &fixture.library_id,
            None,
            Some(fixture.only_root_b()),
            Some(vec![fixture.root_a_id.clone()]),
            None,
        )
        .await
        .expect("root A holds no unreadable title");
    assert_eq!(updated.removed_title_count, 2);
    assert_eq!(root_removal_disk_snapshot(fixture.temp.path()), before);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn a_library_holding_an_unreadable_title_is_not_deleted() {
    // The empty id is a title that names no root of the library.
    for on_a_root in [true, false] {
        let mut fixture = RootRemovalFixture::new().await;
        let before = root_removal_disk_snapshot(fixture.temp.path());
        let root_id = if on_a_root {
            fixture.root_a_id.clone()
        } else {
            String::new()
        };
        fixture.app = with_unreadable_title(&fixture.app, &fixture.library_id, &root_id).await;

        let error = fixture
            .app
            .start_delete_library_job(&fixture.user, &fixture.library_id)
            .await
            .expect_err("the library still holds a title");
        assert_eq!(
            error.validation_reason(),
            Some("LIBRARY_HOLDS_UNREADABLE_TITLES")
        );
        fixture.assert_nothing_removed(&before).await;
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn an_unreadable_librarys_default_tags_follow_the_registry() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let libraries = MockLibraryRepo::default();
    libraries
        .unreadable
        .lock()
        .await
        .push(crate::UnreadableLibrary {
            id: "ashen-library".to_string(),
            name: "Ashen Library".to_string(),
            root_paths: vec!["/srv/ashen/media".to_string()],
        });
    let (app, user) = bootstrap();
    let app = app.with_test_overrides(|services| {
        services
            .with_settings(settings.clone())
            .with_libraries(Arc::new(libraries))
    });
    let key = (
        crate::SETTINGS_SCOPE_SYSTEM.to_string(),
        crate::DEFAULT_TITLE_TAGS_KEY.to_string(),
        Some("ashen-library".to_string()),
    );
    settings
        .values
        .lock()
        .await
        .insert(key.clone(), r#"["night-shelf","ember-remux"]"#.to_string());
    let tag = app
        .create_title_tag_definition(&user, "ember-remux", None)
        .await
        .expect("define tag");

    app.update_title_tag_definition(&user, &tag.id, Some("uhd-remux".into()), None)
        .await
        .expect("rename tag");

    assert_eq!(
        settings.values.lock().await.get(&key).map(String::as_str),
        Some(r#"["night-shelf","uhd-remux"]"#)
    );
}
