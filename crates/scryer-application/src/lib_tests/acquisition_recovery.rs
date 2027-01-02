use super::*;
use std::assert_matches;

#[path = "standby_queue_tests.rs"]
mod standby_queue_tests;

#[tokio::test]
async fn notification_broadcast_ignores_operational_domain_events() {
    let (app, _) = bootstrap();
    let mut receiver = app.runtime.events.notification_event_broadcast.subscribe();

    app.append_domain_event(crate::domain_events::new_global_domain_event(
        None,
        DomainEventPayload::JobRunStarted(JobRunStartedEventData {
            run_id: "run-1".to_string(),
            job_key: "rss_sync".to_string(),
            operation_type: "job".to_string(),
            trigger_source: "system_internal".to_string(),
        }),
    ))
    .await
    .expect("operational event should append");

    assert_matches!(
        receiver.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Empty),
        "operational events should not wake notification dispatcher"
    );

    let notification = app
        .append_domain_event(crate::domain_events::new_global_domain_event(
            None,
            DomainEventPayload::TitleAdded(scryer_domain::TitleAddedEventData {
                title: scryer_domain::TitleContextSnapshot {
                    title_name: "Wake Fixture".to_string(),
                    facet: MediaFacet::Movie,
                    year: Some(2024),
                    poster_url: None,
                    external_ids: scryer_domain::DomainExternalIds::default(),
                },
            }),
        ))
        .await
        .expect("notification event should append");

    let wake = receiver
        .recv()
        .await
        .expect("notification wake should arrive after notification event");
    assert_eq!(wake, notification.sequence);
}

#[tokio::test]
async fn notification_broadcast_wakes_once_for_notification_batches() {
    let (app, _) = bootstrap();
    let mut receiver = app.runtime.events.notification_event_broadcast.subscribe();

    let stored = app
        .append_domain_events(vec![
            crate::domain_events::new_global_domain_event(
                None,
                DomainEventPayload::JobRunStarted(JobRunStartedEventData {
                    run_id: "run-1".to_string(),
                    job_key: "rss_sync".to_string(),
                    operation_type: "job".to_string(),
                    trigger_source: "system_internal".to_string(),
                }),
            ),
            crate::domain_events::new_global_domain_event(
                None,
                DomainEventPayload::TitleAdded(scryer_domain::TitleAddedEventData {
                    title: scryer_domain::TitleContextSnapshot {
                        title_name: "First Notification".to_string(),
                        facet: MediaFacet::Movie,
                        year: Some(2024),
                        poster_url: None,
                        external_ids: scryer_domain::DomainExternalIds::default(),
                    },
                }),
            ),
            crate::domain_events::new_global_domain_event(
                None,
                DomainEventPayload::ImportRejected(scryer_domain::ImportRejectedEventData {
                    title: Some(scryer_domain::TitleContextSnapshot {
                        title_name: "Second Notification".to_string(),
                        facet: MediaFacet::Movie,
                        year: Some(2024),
                        poster_url: None,
                        external_ids: scryer_domain::DomainExternalIds::default(),
                    }),
                    status: ImportStatus::Failed,
                    import_id: None,
                    source_system: Some("download_client".to_string()),
                    source_ref: Some("queue-2".to_string()),
                    source_title: Some("Second.Notification.1080p".to_string()),
                    source_path: Some("/downloads/example.mkv".to_string()),
                    dest_path: None,
                    quality: Some("1080p".to_string()),
                    reason: Some("not parsable".to_string()),
                    skip_reason: None,
                    episode_ids: Vec::new(),
                    reason_code: None,
                    source_fault: None,
                }),
            ),
            crate::domain_events::new_global_domain_event(
                None,
                DomainEventPayload::JobRunCompleted(JobRunCompletedEventData {
                    run_id: "run-1".to_string(),
                    job_key: "rss_sync".to_string(),
                    summary_text: Some("done".to_string()),
                }),
            ),
        ])
        .await
        .expect("batch should append");

    let wake = within_deadline("the notification wake", receiver.recv())
        .await
        .expect("notification broadcast should stay open");
    assert_eq!(
        wake,
        stored.last().expect("batch should have events").sequence,
        "mixed batches should publish a high-water wake hint"
    );

    assert_matches!(
        receiver.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Empty),
        "a mixed batch should emit one notification wake, not one per notification event"
    );
}

const STANDBY_LISTING_SNAPSHOT: &str = r#"{"v":1,"thumbs_up":4,"extra":{"synthetic_listing_attribute":"standby"},"captured_at":"2026-01-01T00:00:00Z"}"#;

fn assert_scored_1080p_listing(actual: Option<&str>, expected: Option<String>, decision: &str) {
    let mut actual: serde_json::Value =
        serde_json::from_str(actual.expect("recorded listing")).unwrap();
    let scoring = actual.as_object_mut().unwrap().remove("grab_scoring");
    assert_eq!(
        scoring,
        Some(serde_json::json!({
            "candidate_score": 100,
            "previous_score": null,
            "delta": null,
            "decision_code": decision,
            "comparisons": [],
            "entries": [{"code": "quality_resolution_1080p", "delta": 100,
                "kind": "score_contribution", "source": null}]
        }))
    );
    let expected: serde_json::Value =
        serde_json::from_str(&expected.expect("expected listing")).unwrap();
    assert_eq!(
        actual, expected,
        "all original listing facts remain unchanged"
    );
}

/// The standby row's frozen facts, stamped at the instant the row was grabbed.
fn standby_listing_stamped_at(grabbed_at: &str) -> String {
    use crate::quality::release_listing::ReleaseListingSnapshot;
    let frozen = ReleaseListingSnapshot::from_json_str(STANDBY_LISTING_SNAPSHOT)
        .expect("standby snapshot parses");
    ReleaseListingSnapshot {
        captured_at: chrono::DateTime::parse_from_rfc3339(grabbed_at)
            .expect("grabbed_at is RFC 3339")
            .with_timezone(&Utc),
        ..frozen
    }
    .to_json_string()
}

#[tokio::test]
async fn acquisition_cycle_retries_standby_candidate_after_failed_grab() {
    failed_grab_retries_standby_candidate(
        crate::acquisition_workflow::BackgroundAcquisitionPass::Full,
    )
    .await;
}

/// The tick between walks still reads the download clients and handles a
/// failed grab exactly as a full cycle does: failure handling never waits for
/// the walk.
#[tokio::test]
async fn failure_check_pass_between_walks_retries_standby_candidate_after_failed_grab() {
    failed_grab_retries_standby_candidate(
        crate::acquisition_workflow::BackgroundAcquisitionPass::FailureCheckOnly,
    )
    .await;
}

async fn failed_grab_retries_standby_candidate(
    pass: crate::acquisition_workflow::BackgroundAcquisitionPass,
) {
    let download_client = Arc::new(StubDownloadClient::default());
    let info_hash = "abcdef0123456789abcdef0123456789abcdef01";
    download_client.set_grab_info_hash(Some(info_hash)).await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::default());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Failure Recovery".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Failed.Release.1080p.WEB-DL",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");
    let scope_key = format!("title:{}", title.id);
    for indexer_id in ["indexer-a", "indexer-b"] {
        coverage
            .record_coverage(&scope_key, "movie", indexer_id, "fp")
            .await
            .expect("seed coverage");
    }

    pending_releases
        .insert_pending_release(&PendingRelease {
            http_release: None,
            id: Id::new().0,
            wanted_item_id: wanted.id.clone(),
            title_id: title.id.clone(),
            release_title: "Standby.Release.1080p.WEB-DL".to_string(),
            release_url: Some("https://example.com/standby.torrent".to_string()),
            source_kind: Some(DownloadSourceKind::TorrentFile),
            release_size_bytes: Some(1_000),
            release_score: 150,
            scoring_log_json: None,
            indexer_source: Some("torrent_rss".to_string()),
            indexer_id: None,
            release_guid: Some("guid-standby".to_string()),
            added_at: Utc::now().to_rfc3339(),
            last_observed_at: Utc::now().to_rfc3339(),
            delay_until: Utc::now().to_rfc3339(),
            status: PendingReleaseStatus::Standby,
            grabbed_at: None,
            source_password: None,
            published_at: Some(Utc::now().to_rfc3339()),
            info_hash: Some(info_hash.to_string()),
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: "guid-standby".to_string(),
            coverage_identity: format!("scope:{}", wanted.id),
            role: crate::types::PendingReleaseRole::Fallback,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: Some(STANDBY_LISTING_SNAPSHOT.to_string()),
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("seed standby");

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "failed-job".to_string(),
            source_hint: None,
            source_provider_id: Some("indexer-a".to_string()),
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Failed.Release.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed submission");

    *download_client.history_items.lock().await = vec![failed_history_item(
        "failed-job",
        "Failed.Release.1080p.WEB-DL",
    )];

    app.run_background_acquisition_pass_once(pass).await;

    let updated = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .expect("get wanted")
        .expect("wanted exists");
    assert_eq!(updated.status, AcquisitionScopeStatus::Grabbed);
    assert!(
        updated
            .grabbed_release
            .as_deref()
            .unwrap_or_default()
            .contains("Standby.Release.1080p.WEB-DL")
    );

    assert!(
        pending_releases
            .list_all_standby_pending_releases()
            .await
            .expect("list standby")
            .is_empty()
    );
    assert!(pending_releases.store.lock().await.iter().any(|release| {
        release.release_title == "Standby.Release.1080p.WEB-DL"
            && release.status == PendingReleaseStatus::Grabbed
    }));

    let submissions = download_submissions.store.lock().await.clone();
    assert!(submissions.iter().any(|submission| {
        submission.download_client_item_id == "failed-job"
            && submission.source_title.as_deref() == Some("Failed.Release.1080p.WEB-DL")
    }));
    assert_eq!(
        download_submissions
            .get_tracked_state(&ClientJobLocator::new(
                Some("primary"),
                "nzbget",
                "failed-job",
            ))
            .await
            .expect("load tracked state")
            .as_deref(),
        Some("failed")
    );
    let expected_signature = crate::helpers::normalize_release_selection_signature(
        Some("https://example.com/standby.torrent"),
        Some("Standby.Release.1080p.WEB-DL"),
        Some(DownloadSourceKind::TorrentFile),
    )
    .expect("standby signature");
    assert!(submissions.iter().any(|submission| {
        submission.download_client_item_id == format!("job-for-{}", title.id)
            && submission.source_title.as_deref() == Some("Standby.Release.1080p.WEB-DL")
            && submission.request_signature.as_deref() == Some(expected_signature.as_str())
    }));
    let standby_row = pending_releases
        .store
        .lock()
        .await
        .iter()
        .find(|release| release.release_title == "Standby.Release.1080p.WEB-DL")
        .cloned()
        .expect("standby row");
    let standby_grabbed_at = standby_row
        .grabbed_at
        .as_deref()
        .expect("the standby row records its grab");
    let standby_submission = submissions
        .iter()
        .find(|submission| {
            submission.source_title.as_deref() == Some("Standby.Release.1080p.WEB-DL")
        })
        .expect("standby submission");
    assert_scored_1080p_listing(
        standby_submission.release_listing_json.as_deref(),
        Some(standby_listing_stamped_at(standby_grabbed_at)),
        "initial",
    );
    // The stub reports as a client that echoes the grab's download id, so
    // that id, not the hash, is what the import will find the standby grab by.
    let identities = download_submissions.identities.lock().await;
    assert!(
        identities.values().any(|identity| {
            identity
                .download_id
                .as_deref()
                .is_some_and(|id| id.starts_with("scryer-download:"))
        }),
        "{:?}",
        identities.values().collect::<Vec<_>>()
    );
    assert!(
        !identities
            .values()
            .any(|identity| identity.download_id.as_deref() == Some(info_hash)),
        "the torrent's hash no longer identifies the grab"
    );
    drop(identities);
    // The submission keeps the hash the client accepted: terminal cleanup
    // proves the client entry against it.
    assert_eq!(standby_submission.info_hash.as_deref(), Some(info_hash));

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec!["Standby.Release.1080p.WEB-DL".to_string()]
    );
    assert_eq!(
        release_grabbed_actors(&app, &title.id).await.len(),
        1,
        "the standby grab is recorded once"
    );
    let mut covered = coverage.indexers_for_scope(&scope_key).await;
    covered.sort();
    assert_eq!(
        covered,
        vec!["indexer-a".to_string(), "indexer-b".to_string()],
        "a failure never touches coverage: the saved results were walked instead of re-searching"
    );
}

#[tokio::test]
async fn a_gone_standby_link_expires_and_grabs_the_next_row_in_the_same_walk() {
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_errors([StubSubmitError::SourceGone("HTTP 404: gone".to_string())])
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions,
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Gone Standby Link".into(),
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
    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: title.slug.clone(),
        title_facet: Some("movie".to_string()),
        library_id: Some(title.library_id.clone()),
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted scope");
    let standby = |title_suffix: &str, score| PendingRelease {
        profile_slot: scryer_domain::ProfileSlot::main(),
        http_release: None,
        id: Id::new().0,
        wanted_item_id: wanted.id.clone(),
        title_id: title.id.clone(),
        release_title: format!("Gone.Standby.Link.2024.1080p.WEB-DL-{title_suffix}"),
        release_url: Some(format!("https://example.invalid/{title_suffix}.nzb")),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        release_size_bytes: None,
        release_score: score,
        scoring_log_json: None,
        indexer_source: Some("fixture-indexer".to_string()),
        indexer_id: Some("fixture-indexer".to_string()),
        release_guid: Some(format!("guid-{title_suffix}")),
        added_at: Utc::now().to_rfc3339(),
        last_observed_at: Utc::now().to_rfc3339(),
        delay_until: Utc::now().to_rfc3339(),
        status: PendingReleaseStatus::Standby,
        grabbed_at: None,
        source_password: None,
        published_at: None,
        info_hash: None,
        seed_minimums: Default::default(),
        seeders: None,
        release_identity: format!("guid-{title_suffix}"),
        coverage_identity: format!("scope:{}", wanted.id),
        role: crate::types::PendingReleaseRole::Fallback,
        last_decision_code: None,
        release_age_unknown: false,
        release_listing_json: None,
    };
    let gone = standby("GONE", 200);
    let usable = standby("USABLE", 100);
    pending_releases
        .insert_pending_release(&gone)
        .await
        .expect("seed gone row");
    pending_releases
        .insert_pending_release(&usable)
        .await
        .expect("seed usable row");

    app.run_background_acquisition_cycle_once().await;

    let rows = pending_releases.store.lock().await.clone();
    assert_eq!(
        rows.iter()
            .find(|row| row.id == gone.id)
            .expect("gone row exists")
            .status,
        PendingReleaseStatus::Expired
    );
    assert_eq!(
        rows.iter()
            .find(|row| row.id == usable.id)
            .expect("usable row exists")
            .status,
        PendingReleaseStatus::Grabbed
    );
    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec![gone.release_title.clone(), usable.release_title.clone()],
        "the row after a gone artifact must be attempted in the same walk"
    );
    assert!(
        app.services
            .workflow
            .blocklist_repo
            .list_for_title(&title.id, 10)
            .await
            .expect("list blocklist")
            .is_empty(),
        "a source-gone row is expired, never blocklisted"
    );
    assert!(
        app.services
            .workflow
            .release_attempts
            .list_failed_release_signatures_for_title(&title.id, 10)
            .await
            .expect("list failed attempts")
            .is_empty(),
        "a source-gone row records no failed attempt"
    );
}

#[tokio::test]
async fn standby_delay_parks_the_best_row_stops_the_walk_and_promotion_grabs_when_due() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions,
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Standby Delay", 2024).await;
    replace_delay_profiles(
        &app,
        serde_json::json!([{
            "id": "standby-delay",
            "name": "Standby delay",
            "usenet_delay_minutes": 10,
        }]),
    )
    .await
    .expect("seed delay profile");
    let now = Utc::now();
    let mut best = pending_movie_release(
        &wanted_id,
        &title,
        "Standby.Delay.Best.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Standby,
    );
    best.added_at = now.to_rfc3339();
    best.published_at = Some(now.to_rfc3339());
    let mut worse = pending_movie_release(
        &wanted_id,
        &title,
        "Standby.Delay.Worse.2024.720p.WEB-DL-GRP",
        PendingReleaseStatus::Standby,
    );
    worse.release_score = best.release_score - 1;
    worse.added_at = now.to_rfc3339();
    worse.published_at = Some(now.to_rfc3339());
    pending_releases
        .insert_pending_release(&best)
        .await
        .expect("seed best standby row");
    pending_releases
        .insert_pending_release(&worse)
        .await
        .expect("seed worse standby row");
    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("load wanted scope")
        .expect("wanted scope exists");
    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;

    assert_eq!(
        crate::acquisition_workflow::try_saved_candidates(
            &app,
            &wanted,
            None,
            None,
            &snapshot,
            &now,
            &crate::domain_events::DomainEventActor::system(),
        )
        .await,
        crate::acquisition_workflow::StandbyRecoveryOutcome::Parked {
            scope: Some(SubmissionScope::Title)
        }
    );
    let parked = pending_releases
        .get_pending_release(&best.id)
        .await
        .expect("load best row")
        .expect("best row exists");
    assert_eq!(parked.status, PendingReleaseStatus::Waiting);
    let delay_until = crate::quality_profile::parse_published_at(&parked.delay_until)
        .expect("parked delay timestamp");
    assert_eq!(delay_until, now + chrono::Duration::minutes(10));
    assert_eq!(
        pending_releases
            .get_pending_release(&worse.id)
            .await
            .expect("load worse row")
            .expect("worse row exists")
            .status,
        PendingReleaseStatus::Standby,
        "a held better row must stop the standby walk"
    );
    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty(),
        "a delayed head must not submit itself or anything worse"
    );

    assert_eq!(
        crate::acquisition_workflow::try_saved_candidates(
            &app,
            &wanted,
            None,
            None,
            &snapshot,
            &(now + chrono::Duration::minutes(1)),
            &crate::domain_events::DomainEventActor::system(),
        )
        .await,
        crate::acquisition_workflow::StandbyRecoveryOutcome::Parked { scope: None },
        "the waiting head owns subsequent standby cycles"
    );
    assert_matches!(
        app.try_grab_pending_release(
            &wanted,
            &parked,
            &(now + chrono::Duration::minutes(11)),
            crate::acquisition::pending::PendingGrabTrigger::Automatic,
            &crate::domain_events::DomainEventActor::system(),
        )
        .await
        .expect("promotion should resolve"),
        crate::acquisition::pending::PendingGrabOutcome::Grabbed {
            scope: SubmissionScope::Title,
            ..
        },
        "the unchanged profile must allow promotion after delay_until"
    );
}

/// A delayed release records the step that admitted it, as a search or RSS
/// grab does, rather than no step at all.
#[tokio::test]
async fn a_delayed_grab_records_the_step_that_admitted_it() {
    let download_client = Arc::new(StubDownloadClient::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases,
        wanted_items.clone(),
    );
    let files = Arc::new(MockMediaFileRepo::default());
    let app = app.with_test_overrides(|builder| builder.with_media_files(files.clone()));
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Delayed Step Fixture", 2024)
            .await;
    files
        .insert_media_file(&crate::InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/fixture/Delayed.Step.Fixture.2024.720p.WEB-DL-GRP.mkv".into(),
            size_bytes: 1_000,
            quality_label: Some("720p".into()),
            grabbed_release_title: Some("Delayed.Step.Fixture.2024.720p.WEB-DL-GRP".into()),
            role: crate::MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed the held file");
    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("load wanted scope")
        .expect("wanted scope exists");
    let parked = pending_movie_release(
        &wanted_id,
        &title,
        "Delayed.Step.Fixture.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );

    let judgement = app
        .judge_pending_release(
            &wanted,
            &parked,
            &Utc::now(),
            crate::acquisition::pending::PendingGrabTrigger::Automatic,
        )
        .await
        .expect("judgement resolves");
    let crate::acquisition::pending::PendingJudgement::Admitted(admitted) = judgement else {
        panic!("a better tier over the held 720p file is admitted");
    };
    assert_eq!(
        admitted.scoring().decided_by.as_deref(),
        Some(crate::DecisionGate::QualityTier.as_str())
    );
    assert_eq!(admitted.scoring().decision_code, "upgrade");
}

/// One movie scope with one saved result, over repositories the test keeps.
async fn saved_movie_result_fixture(
    name: &str,
    release_title: &str,
) -> (
    AppUseCase,
    Title,
    AcquisitionScopeState,
    PendingRelease,
    Arc<StubDownloadClient>,
    Arc<TrackingPendingReleaseRepo>,
) {
    let download_client = Arc::new(StubDownloadClient::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, name, 2024).await;
    let standby = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Standby,
    );
    pending_releases
        .insert_pending_release(&standby)
        .await
        .expect("seed standby row");
    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("load wanted scope")
        .expect("wanted scope exists");
    pending_releases.reset_status_writes();
    (
        app,
        title,
        wanted,
        standby,
        download_client,
        pending_releases,
    )
}

/// The acting pass claims the row before anything else and leaves it grabbed.
fn assert_claimed_then_grabbed(pending_releases: &TrackingPendingReleaseRepo, id: &str) {
    let writes = pending_releases.status_writes();
    assert_eq!(
        writes.first(),
        Some(&(id.to_string(), PendingReleaseStatus::Processing)),
        "{writes:?}"
    );
    assert_eq!(
        writes.last(),
        Some(&(id.to_string(), PendingReleaseStatus::Grabbed)),
        "{writes:?}"
    );
}

async fn walk_saved_movie_result(
    app: &AppUseCase,
    wanted: &AcquisitionScopeState,
) -> crate::acquisition_workflow::StandbyRecoveryOutcome {
    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(app).await;
    crate::acquisition_workflow::try_saved_candidates(
        app,
        wanted,
        None,
        None,
        &snapshot,
        &Utc::now(),
        &crate::domain_events::DomainEventActor::system(),
    )
    .await
}

/// Admission and submission agree about a release still in the client's
/// working queue. A strictly better saved release waits with a coded reason
/// instead of being admitted and then turned away as a conflict on every
/// pass; once the queued job leaves the working queue, both let it through.
#[tokio::test]
async fn an_upgrade_waits_while_the_queued_movie_download_is_live() {
    use crate::acquisition::pending::{PendingGrabOutcome, PendingGrabTrigger};
    use crate::acquisition_workflow::StandbyRecoveryOutcome;
    let upgrade = "Lantern.Quay.2024.1080p.WEB-DL-GRP";
    let queued_release = "Lantern.Quay.2024.720p.WEB-DL-GRP";
    let (app, title, wanted, standby, client, pending) =
        saved_movie_result_fixture("Lantern Quay", upgrade).await;
    let submission = DownloadSubmission {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        title_id: title.id.clone(),
        purpose: crate::DownloadSubmissionPurpose::Standard,
        facet: "movie".to_string(),
        download_client_id: Some("primary".to_string()),
        download_client_type: "nzbget".to_string(),
        download_client_item_id: "lantern-quay-live".to_string(),
        source_hint: None,
        source_provider_id: None,
        source_provider_name: None,
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some(queued_release.to_string()),
        info_hash: None,
        release_size_bytes: None,
        request_signature: None,
        scope: SubmissionScope::Title,
        release_listing_json: None,
        profile_slot: scryer_domain::ProfileSlot::main(),
    };
    let identity = ClientJobLocator::from_submission(&submission);
    app.services
        .workflow
        .download_submissions
        .record_submission(submission)
        .await
        .expect("record the live submission");
    *client.queue_items.lock().await = vec![DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        id: "lantern-quay-live".to_string(),
        title_id: Some(title.id.clone()),
        episode_id: None,
        title_name: queued_release.to_string(),
        facet: Some("movie".to_string()),
        category: None,
        client_id: "primary".to_string(),
        client_name: "Primary".to_string(),
        client_type: "nzbget".to_string(),
        state: DownloadQueueState::Downloading,
        progress_percent: 10,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: None,
        downloaded_bytes: None,
        remaining_seconds: None,
        queued_at: None,
        last_updated_at: None,
        attention_required: false,
        attention_reason_code: None,
        attention_reason: None,
        download_client_item_id: "lantern-quay-live".to_string(),
        download_id: None,
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        source_provider: None,
        is_scryer_origin: true,
        tracked_state: None,
        tracked_status: None,
        tracked_status_messages: Vec::new(),
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    }];

    for _ in 0..2 {
        let outcome = walk_saved_movie_result(&app, &wanted).await;
        assert!(
            !matches!(outcome, StandbyRecoveryOutcome::Deferred { .. }),
            "admission must refuse what submission would refuse: {outcome:?}"
        );
    }
    let outcome = app
        .try_grab_pending_release(
            &wanted,
            &standby,
            &Utc::now(),
            PendingGrabTrigger::Automatic,
            &crate::domain_events::DomainEventActor::system(),
        )
        .await
        .unwrap();
    assert_matches!(
        &outcome,
        PendingGrabOutcome::QueueCovered { queued_release, reason, .. }
            if queued_release == "Lantern.Quay.2024.720p.WEB-DL-GRP"
                && reason.reason_code()
                    == Some(crate::GrabAdmissionReason::QueuedItemBlocksUpgrade),
        "admission refuses the upgrade with the coded queue reason: {outcome:?}"
    );
    assert!(client.submitted_release_titles.lock().await.is_empty());
    assert!(
        pending.status_writes().is_empty(),
        "a refused upgrade writes nothing: {:?}",
        pending.status_writes()
    );
    assert_eq!(
        pending
            .get_pending_release(&standby.id)
            .await
            .unwrap()
            .unwrap()
            .status,
        PendingReleaseStatus::Standby
    );

    // The same upgrade parked behind a delay that has now elapsed waits for
    // the live download instead of being expired, and the pass writes nothing.
    let mut delayed =
        pending_movie_release(&wanted.id, &title, upgrade, PendingReleaseStatus::Waiting);
    delayed.id = "delayed-upgrade".into();
    delayed.release_url = Some("https://example.invalid/delayed-upgrade.nzb".into());
    delayed.release_guid = Some("delayed-upgrade-guid".into());
    delayed.release_identity = "delayed-upgrade-guid".into();
    pending
        .insert_pending_release(&delayed)
        .await
        .expect("seed delayed row");
    pending.reset_status_writes();
    assert_eq!(app.process_expired_pending_releases().await.unwrap(), 0);
    assert!(client.submitted_release_titles.lock().await.is_empty());
    assert!(
        pending.status_writes().is_empty(),
        "a delayed upgrade blocked by a live download writes nothing: {:?}",
        pending.status_writes()
    );
    assert_eq!(
        pending
            .get_pending_release(&delayed.id)
            .await
            .unwrap()
            .unwrap()
            .status,
        PendingReleaseStatus::Waiting,
        "the delayed upgrade keeps waiting for the live download"
    );
    // Retire the delayed row so the rest of the test sees only the standby one.
    pending
        .expire_pending_release(&delayed.id, "test_cleanup")
        .await
        .expect("retire the delayed row");

    // The job finishes and waits for import: it no longer blocks submission,
    // so admission lets the strict upgrade through and it is grabbed.
    app.services
        .workflow
        .download_submissions
        .update_tracked_state(&identity, TrackedDownloadState::ImportPending.as_str())
        .await
        .expect("track the finished job");
    for item in client.queue_items.lock().await.iter_mut() {
        item.state = DownloadQueueState::Completed;
    }
    app.runtime
        .acquisition
        .download_submission_guards
        .forget_settled_download(&title.id);
    let outcome = walk_saved_movie_result(&app, &wanted).await;
    assert_eq!(
        client.submitted_release_titles.lock().await.clone(),
        vec![upgrade.to_string()],
        "{outcome:?}"
    );
}

#[tokio::test]
async fn missing_grab_keeps_saved_candidates_until_expiry_or_explicit_search() {
    use crate::acquisition::pending::{PendingGrabOutcome, PendingGrabTrigger};
    use crate::acquisition_workflow::StandbyRecoveryOutcome;
    for explicit_search in [false, true] {
        let release = "Saved.Missing.Fixture.2024.1080p.WEB-DL-GRP";
        let (app, _title, wanted, standby, client, pending) =
            saved_movie_result_fixture("Saved Missing Fixture", release).await;
        let now = Utc::now();
        let history = |grabbed_at: chrono::DateTime<Utc>| {
            serde_json::json!({
                "title": release, "score": 100, "grabbed_at": grabbed_at,
                "missing_download_id": scryer_domain::download_identity::DownloadId::new(),
            })
            .to_string()
        };
        app.services
            .workflow
            .acquisition_scope_states
            .update_acquisition_scope_status(
                &wanted.id,
                "wanted",
                wanted.last_search_at.as_deref(),
                Some(&history(now - chrono::Duration::hours(1))),
            )
            .await
            .unwrap();
        for _ in 0..2 {
            assert_matches!(
                walk_saved_movie_result(&app, &wanted).await,
                StandbyRecoveryOutcome::Deferred { .. }
            );
        }
        assert!(client.submitted_release_titles.lock().await.is_empty());
        assert_eq!(
            pending
                .get_pending_release(&standby.id)
                .await
                .unwrap()
                .unwrap()
                .status,
            PendingReleaseStatus::Standby
        );
        // Delay-expiry promotion goes through the same history admission.
        assert_eq!(
            app.try_grab_pending_release(
                &wanted,
                &standby,
                &now,
                PendingGrabTrigger::Automatic,
                &crate::domain_events::DomainEventActor::system()
            )
            .await
            .unwrap(),
            PendingGrabOutcome::Deferred
        );
        let outcome = if explicit_search {
            let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;
            crate::acquisition_workflow::try_saved_candidates_with_trigger(
                &app,
                &wanted,
                crate::acquisition_workflow::SavedCandidateExclusions {
                    failed_release_title: None,
                    excluded_episode_ids: None,
                },
                &snapshot,
                &now,
                &crate::domain_events::DomainEventActor::system(),
                PendingGrabTrigger::InteractiveSearch,
            )
            .await
        } else {
            // Inject expired durable history, then run one ordinary scheduler
            // step. No failure event or coverage invalidation wakes this grab.
            app.services
                .workflow
                .acquisition_scope_states
                .update_acquisition_scope_status(
                    &wanted.id,
                    "wanted",
                    wanted.last_search_at.as_deref(),
                    Some(&history(now - chrono::Duration::hours(13))),
                )
                .await
                .unwrap();
            walk_saved_movie_result(&app, &wanted).await
        };
        assert_matches!(
            outcome,
            StandbyRecoveryOutcome::Recovered { .. },
            "{outcome:?}"
        );
        assert_eq!(client.submitted_release_titles.lock().await.len(), 1);
    }
}

/// A blocklisted saved result is skipped from reads alone, so repeating the
/// walk while the block stands writes nothing. Lifting the block is a changed
/// answer, and the row is claimed and grabbed.
#[tokio::test]
async fn a_blocklisted_saved_result_costs_no_writes_until_the_block_is_lifted() {
    let release = "Saved.Blocked.Fixture.2024.1080p.WEB-DL-GRP";
    let (app, title, wanted, standby, download_client, pending_releases) =
        saved_movie_result_fixture("Saved Blocked Fixture", release).await;
    app.services
        .workflow
        .blocklist_repo
        .block(&NewBlocklistEntry {
            title_id: title.id.clone(),
            release_name: release.to_ascii_uppercase(),
            indexer_id: String::new(),
            info_hash: None,
            reason: Some("operator block".to_string()),
        })
        .await
        .expect("block the saved result");

    for _ in 0..2 {
        let outcome = walk_saved_movie_result(&app, &wanted).await;
        assert!(
            !matches!(
                outcome,
                crate::acquisition_workflow::StandbyRecoveryOutcome::Recovered { .. }
            ),
            "a blocked row is never grabbed: {outcome:?}"
        );
        assert!(
            pending_releases.status_writes().is_empty(),
            "an unchanged block writes nothing: {:?}",
            pending_releases.status_writes()
        );
    }
    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty()
    );

    for entry in app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist")
    {
        app.services
            .workflow
            .blocklist_repo
            .remove(&entry.id)
            .await
            .expect("lift the block");
    }
    let outcome = walk_saved_movie_result(&app, &wanted).await;

    assert_matches!(
        outcome,
        crate::acquisition_workflow::StandbyRecoveryOutcome::Recovered { .. },
        "a lifted block lets the row be grabbed: {outcome:?}"
    );
    assert_claimed_then_grabbed(&pending_releases, &standby.id);
    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec![release.to_string()]
    );
}

/// A saved result the client already holds reports the scope covered from the
/// snapshot alone, so repeating the walk writes nothing. Once the client no
/// longer lists it, the row is claimed and grabbed.
#[tokio::test]
async fn a_saved_result_the_client_holds_costs_no_writes_until_it_leaves_the_client() {
    let release = "Saved.Held.Fixture.2024.1080p.WEB-DL-GRP";
    let (app, title, wanted, standby, download_client, pending_releases) =
        saved_movie_result_fixture("Saved Held Fixture", release).await;
    let mut held = queue_history_fixture_item("held-job", DownloadQueueState::Downloading, 0);
    held.title_name = release.to_string();
    *download_client.queue_items.lock().await = vec![held];

    for _ in 0..2 {
        let outcome = walk_saved_movie_result(&app, &wanted).await;
        assert_matches!(
            outcome,
            crate::acquisition_workflow::StandbyRecoveryOutcome::Active { .. },
            "the held release covers the scope: {outcome:?}"
        );
        assert!(
            pending_releases.status_writes().is_empty(),
            "an unchanged client listing writes nothing: {:?}",
            pending_releases.status_writes()
        );
    }

    download_client.queue_items.lock().await.clear();
    // The client snapshot is cached for seconds; drop it rather than wait.
    app.runtime
        .acquisition
        .download_submission_guards
        .forget_settled_download(&title.id);
    let outcome = walk_saved_movie_result(&app, &wanted).await;

    assert_matches!(
        outcome,
        crate::acquisition_workflow::StandbyRecoveryOutcome::Recovered { .. },
        "a release the client dropped is grabbed again: {outcome:?}"
    );
    assert_claimed_then_grabbed(&pending_releases, &standby.id);
}

#[tokio::test]
async fn waiting_promotion_reparks_when_the_delay_profile_grows() {
    let download_client = Arc::new(StubDownloadClient::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Growing Delay", 2024).await;
    let now = Utc::now();
    let mut waiting = pending_movie_release(
        &wanted_id,
        &title,
        "Growing.Delay.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );
    waiting.added_at = now.to_rfc3339();
    waiting.published_at = Some(now.to_rfc3339());
    waiting.delay_until = (now + chrono::Duration::minutes(10)).to_rfc3339();
    pending_releases
        .insert_pending_release(&waiting)
        .await
        .expect("seed waiting release");
    replace_delay_profiles(
        &app,
        serde_json::json!([{
            "id": "grown-delay",
            "name": "Grown delay",
            "usenet_delay_minutes": 30,
        }]),
    )
    .await
    .expect("lengthen delay profile");
    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("load wanted")
        .expect("wanted exists");
    let promotion_time = now + chrono::Duration::minutes(11);

    assert_eq!(
        app.try_grab_pending_release(
            &wanted,
            &waiting,
            &promotion_time,
            crate::acquisition::pending::PendingGrabTrigger::Automatic,
            &crate::domain_events::DomainEventActor::system(),
        )
        .await
        .expect("promotion should resolve"),
        crate::acquisition::pending::PendingGrabOutcome::Parked
    );
    let reparking = pending_releases
        .get_pending_release(&waiting.id)
        .await
        .expect("load waiting row")
        .expect("waiting row exists");
    assert_eq!(reparking.status, PendingReleaseStatus::Waiting);
    assert_eq!(
        crate::quality_profile::parse_published_at(&reparking.delay_until)
            .expect("reparked delay timestamp"),
        now + chrono::Duration::minutes(30),
        "the longer profile extends only by the remaining delay"
    );
    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn operator_pending_grab_ignores_the_delay_profile() {
    let download_client = Arc::new(StubDownloadClient::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Operator Delay", 2024).await;
    replace_delay_profiles(
        &app,
        serde_json::json!([{
            "id": "operator-delay",
            "name": "Operator delay",
            "usenet_delay_minutes": 120,
        }]),
    )
    .await
    .expect("seed delay profile");
    let pending = pending_movie_release(
        &wanted_id,
        &title,
        "Operator.Delay.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");
    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("load wanted")
        .expect("wanted exists");

    assert_matches!(
        app.try_grab_pending_release(
            &wanted,
            &pending,
            &Utc::now(),
            crate::acquisition::pending::PendingGrabTrigger::Operator,
            &crate::domain_events::DomainEventActor::system(),
        )
        .await
        .expect("operator grab should resolve"),
        crate::acquisition::pending::PendingGrabOutcome::Grabbed {
            scope: SubmissionScope::Title,
            ..
        }
    );
    assert_eq!(
        pending_releases
            .get_pending_release(&pending.id)
            .await
            .expect("load pending row")
            .expect("pending row exists")
            .status,
        PendingReleaseStatus::Grabbed
    );
}

/// An operator's forced grab of a pending release is a release they chose,
/// so its submission is recorded as theirs and its import wins against the
/// library copy. The automatic promotion of the same row stays Scryer's own
/// grab and is compared with the library copy as before.
#[tokio::test]
async fn a_forced_pending_grab_is_recorded_as_the_operators_choice() {
    use crate::acquisition::pending::PendingGrabTrigger;
    use crate::import::decide::ImportOrigin;
    for (trigger, purpose, origin) in [
        (
            PendingGrabTrigger::Operator,
            crate::DownloadSubmissionPurpose::OperatorQueued,
            ImportOrigin::OperatorChosen,
        ),
        (
            PendingGrabTrigger::Automatic,
            crate::DownloadSubmissionPurpose::Standard,
            ImportOrigin::Automatic,
        ),
        (
            PendingGrabTrigger::InteractiveSearch,
            crate::DownloadSubmissionPurpose::Standard,
            ImportOrigin::Automatic,
        ),
    ] {
        let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
        let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
        let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
        let (app, user) = bootstrap_with_acquisition_tracking(
            Arc::new(StubDownloadClient::default()),
            download_submissions.clone(),
            pending_releases.clone(),
            wanted_items.clone(),
        );
        let (title, wanted_id) =
            seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Forced Pending", 2024)
                .await;
        let pending = pending_movie_release(
            &wanted_id,
            &title,
            "Forced.Pending.2024.1080p.WEB-DL-GRP",
            PendingReleaseStatus::Waiting,
        );
        pending_releases
            .insert_pending_release(&pending)
            .await
            .expect("seed pending release");
        let wanted = wanted_items
            .get_acquisition_scope_state_by_id(&wanted_id)
            .await
            .expect("load wanted")
            .expect("wanted exists");

        let outcome = app
            .try_grab_pending_release(
                &wanted,
                &pending,
                &Utc::now(),
                trigger,
                &crate::domain_events::DomainEventActor::system(),
            )
            .await
            .expect("pending grab should resolve");
        assert!(
            matches!(
                outcome,
                crate::acquisition::pending::PendingGrabOutcome::Grabbed { .. }
            ),
            "{trigger:?}: {outcome:?}"
        );

        let submissions = download_submissions.store.lock().await.clone();
        let [submission] = submissions.as_slice() else {
            panic!("{trigger:?}: one submission expected, got {submissions:?}");
        };
        assert_eq!(submission.purpose, purpose, "{trigger:?}");
        assert_eq!(
            ImportOrigin::from_submission(submission.purpose, &submission.scope),
            origin,
            "{trigger:?}"
        );
    }
}

#[tokio::test]
async fn acquisition_failure_fallback_skips_failed_submission_for_another_episode() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Scoped Failure Recovery".into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    let current_episode_id = "episode-12";
    let current_release = "Scoped.Failure.Recovery.S02E12.1080p.WEB-DL";
    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: Some("series".to_string()),
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: Some(current_episode_id.to_string()),
        collection_id: None,
        series_movie_link_id: None,
        season_number: Some("2".to_string()),
        episode_number: Some("12".to_string()),
        media_type: "episode".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": current_release,
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed grabbed episode");

    for (client_item_id, source_title, episode_id) in [
        (
            "old-failed-job",
            "Scoped.Failure.Recovery.S02E01.1080p.WEB-DL",
            "episode-1",
        ),
        ("current-failed-job", current_release, current_episode_id),
    ] {
        download_submissions
            .record_submission(DownloadSubmission {
                download_id: scryer_domain::download_identity::DownloadId::new(),
                title_id: title.id.clone(),
                purpose: crate::DownloadSubmissionPurpose::Standard,
                facet: "series".to_string(),
                download_client_id: Some("primary".to_string()),
                download_client_type: "nzbget".to_string(),
                download_client_item_id: client_item_id.to_string(),
                source_hint: None,
                source_provider_id: None,
                source_provider_name: None,
                source_kind: None,
                source_title: Some(source_title.to_string()),
                info_hash: None,
                release_size_bytes: None,
                request_signature: None,
                scope: SubmissionScope::Episode {
                    episode_id: episode_id.to_string(),
                },
                release_listing_json: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            })
            .await
            .expect("record episode submission");
    }
    let mut old_failure = failed_history_item(
        "old-failed-job",
        "Scoped.Failure.Recovery.S02E01.1080p.WEB-DL",
    );
    old_failure.facet = Some("series".to_string());
    let mut current_failure = failed_history_item("current-failed-job", current_release);
    current_failure.facet = Some("series".to_string());
    *download_client.history_items.lock().await = vec![old_failure, current_failure];

    let old_outcome = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: None,
            title_id: Some(title.id.clone()),
            client_id: "primary".to_string(),
            client_type: "nzbget".to_string(),
            client_name: Some("Primary".to_string()),
            client_item_id: "old-failed-job".to_string(),
            release_title: "Scoped.Failure.Recovery.S02E01.1080p.WEB-DL".to_string(),
            reason: "old download failed".to_string(),
            blocklist_reason: None,
            skip_reacquire: true,
        },
    )
    .await;
    assert_eq!(
        old_outcome,
        crate::acquisition_workflow::FailureHandlingOutcome::RecordedNoReacquire
    );
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("restore current episode as grabbed after seeding old failure history");

    app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        download_submissions
            .get_tracked_state(&ClientJobLocator::new(
                Some("primary"),
                "nzbget",
                "current-failed-job",
            ))
            .await
            .expect("load current failure state")
            .as_deref(),
        Some("failed")
    );
    assert_eq!(
        download_submissions
            .get_tracked_state(&ClientJobLocator::new(
                Some("primary"),
                "nzbget",
                "old-failed-job",
            ))
            .await
            .expect("load old failure state")
            .as_deref(),
        Some("failed")
    );
}

/// A grab that came back holding nothing but an executable is routed to
/// failure handling by the import gate. Processing it blocklists the release
/// under the gate's own reason, reopens the scope, and leaves the download
/// marked as the gate's so terminal cleanup removes its files as well.
#[tokio::test]
async fn import_gate_rejection_blocklists_under_its_own_reason_and_reopens_the_scope() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Executable Only Grab".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Fixture.Release.2020.1080p-GROUP",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "exe-only-job".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Fixture.Release.2020.1080p-GROUP".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record submission");

    let verdict = "unwanted executable 'Fixture.Release.2020.1080p-GROUP.exe' — no video files";
    let mut client_item = failed_history_item("exe-only-job", "Fixture.Release.2020.1080p-GROUP");
    client_item.attention_reason = Some(verdict.to_string());
    let mut tracked_download = crate::tracked_downloads::TrackedDownload {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        id: "nzbget:exe-only-job".to_string(),
        client_id: "primary".to_string(),
        client_type: "nzbget".to_string(),
        client_item,
        completed_source: None,
        state: scryer_domain::TrackedDownloadState::FailedPending,
        status: scryer_domain::TrackedDownloadStatus::Error,
        status_messages: vec![verdict.to_string().into()],
        title_id: Some(title.id.clone()),
        facet: crate::RecordedFacet::Known(MediaFacet::Movie),
        source_title: Some("Fixture.Release.2020.1080p-GROUP".to_string()),
        indexer: None,
        job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
        added_at: None,
        notified_manual_interaction: false,
        match_type: scryer_domain::TitleMatchType::Submission,
        is_trackable: true,
        import_attempted: true,
        waiting_for_completed_history: false,
        path_missing_since: None,
        no_video_import_retry: None,
        import_execution_retry: None,
        stalled_import_passes: 0,
        import_hold: None,
        skip_reacquire_on_failure: false,
        manual_failure_cleanup: false,
        blocklist_confirmation_failed: false,
        burned_by_import_gate: true,
        snapshot_missing_since: None,
        retained_in_client_after_cleanup: false,
        failed_without_grab_recheck: None,
    };

    crate::failed_download_handler::process_failed(&app, &mut tracked_download).await;

    assert_eq!(
        tracked_download.state,
        scryer_domain::TrackedDownloadState::Failed
    );
    assert!(
        tracked_download.burned_by_import_gate,
        "the gate's mark survives failure handling so cleanup removes the files"
    );

    let blocklist = title_blocklist_entries(&app, &title.id).await;
    assert_eq!(blocklist.len(), 1, "{blocklist:?}");
    assert_eq!(
        blocklist[0].reason.as_deref(),
        Some(format!("import rejected: {verdict}").as_str()),
        "the blocklist names the import's verdict, not a client failure"
    );

    let reopened = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .expect("load wanted")
        .expect("wanted exists");
    assert_eq!(reopened.status, AcquisitionScopeStatus::Wanted);
}

/// How a grabbed download reached failure handling, for the indexer-scope
/// tests below.
#[derive(Clone, Copy)]
enum FailedGrabKind {
    /// Import found nothing but executables.
    UnwantedExecutables,
    /// Import's gate burned the download for another reason (the warning
    /// timeout shares the flag).
    OtherImportVerdict,
    /// The download client reported the failure.
    ClientReported,
    /// Import took nothing from the download and the refusal settles it.
    ImportRefused,
}

/// Runs failure handling for a grab served by `indexer-a` and returns the
/// app and title so the caller can probe the blocklist on other indexers.
async fn fail_grab_from_indexer_a(kind: FailedGrabKind) -> (AppUseCase, String) {
    const RELEASE: &str = "Harbor.Lights.2021.1080p.WEB-DL-GROUP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items,
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Harbor Lights".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "harbor-job".to_string(),
            source_hint: None,
            source_provider_id: Some("indexer-a".to_string()),
            source_provider_name: None,
            source_kind: None,
            source_title: Some(RELEASE.to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record submission");

    let verdict = "unwanted executable 'Harbor.Lights.exe' — no video files";
    let mut client_item = failed_history_item("harbor-job", RELEASE);
    // The cached client item is the client's own report; import's verdict
    // reaches failure handling only through the status messages.
    client_item.attention_reason = None;
    let (status_messages, burned_by_import_gate) = match kind {
        FailedGrabKind::UnwantedExecutables => (
            vec![crate::tracked_downloads::TrackedStatusMessage::new(
                crate::tracked_downloads::TrackedStatusMessageKind::UnwantedExecutables,
                verdict,
            )],
            true,
        ),
        FailedGrabKind::OtherImportVerdict => (vec!["warning timed out".into()], true),
        FailedGrabKind::ImportRefused => (
            vec![crate::tracked_downloads::TrackedStatusMessage::new(
                crate::tracked_downloads::TrackedStatusMessageKind::ImportRefused,
                "not an upgrade for the library file",
            )],
            true,
        ),
        FailedGrabKind::ClientReported => {
            client_item.attention_reason = Some("connection reset by server".to_string());
            (Vec::new(), false)
        }
    };
    let mut tracked = crate::tracked_downloads::TrackedDownload {
        stalled_import_passes: 0,
        download_id: scryer_domain::download_identity::DownloadId::new(),
        id: "nzbget:harbor-job".to_string(),
        client_id: "primary".to_string(),
        client_type: "nzbget".to_string(),
        client_item,
        job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
        completed_source: None,
        state: scryer_domain::TrackedDownloadState::FailedPending,
        status: scryer_domain::TrackedDownloadStatus::Error,
        status_messages,
        title_id: Some(title.id.clone()),
        facet: crate::RecordedFacet::Known(MediaFacet::Movie),
        source_title: Some(RELEASE.to_string()),
        indexer: None,
        added_at: None,
        notified_manual_interaction: false,
        match_type: scryer_domain::TitleMatchType::Submission,
        is_trackable: true,
        import_attempted: true,
        waiting_for_completed_history: false,
        path_missing_since: None,
        no_video_import_retry: None,
        import_execution_retry: None,
        import_hold: None,
        skip_reacquire_on_failure: false,
        manual_failure_cleanup: false,
        blocklist_confirmation_failed: false,
        burned_by_import_gate,
        snapshot_missing_since: None,
        retained_in_client_after_cleanup: false,
        failed_without_grab_recheck: None,
    };
    crate::failed_download_handler::process_failed(&app, &mut tracked).await;
    assert_eq!(tracked.state, scryer_domain::TrackedDownloadState::Failed);
    if matches!(kind, FailedGrabKind::UnwantedExecutables) {
        let entries = title_blocklist_entries(&app, &title.id).await;
        assert_eq!(
            entries[0].reason.as_deref(),
            Some(format!("import rejected: {verdict}").as_str()),
            "the entry names import's verdict even though the client item has none"
        );
    }
    (app, title.id)
}

async fn blocked_on(app: &AppUseCase, title_id: &str, indexer_id: &str) -> bool {
    app.services
        .workflow
        .blocklist_repo
        .is_blocked(
            title_id,
            indexer_id,
            "Harbor.Lights.2021.1080p.WEB-DL-GROUP",
            None,
        )
        .await
        .expect("read blocklist")
}

#[tokio::test]
async fn an_executables_failure_on_one_indexer_blocks_the_release_on_every_indexer() {
    let (app, title_id) = fail_grab_from_indexer_a(FailedGrabKind::UnwantedExecutables).await;
    let entries = title_blocklist_entries(&app, &title_id).await;
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].indexer_id, "", "the block names no indexer");
    assert!(blocked_on(&app, &title_id, "indexer-a").await);
    assert!(blocked_on(&app, &title_id, "indexer-b").await);
}

#[tokio::test]
async fn a_refused_import_fails_the_grab_and_blocks_it_on_its_own_indexer() {
    let (app, title_id) = fail_grab_from_indexer_a(FailedGrabKind::ImportRefused).await;
    let entries = title_blocklist_entries(&app, &title_id).await;
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].indexer_id, "indexer-a");
    assert_eq!(
        entries[0].reason.as_deref(),
        Some("import rejected: not an upgrade for the library file"),
        "the entry names import's verdict, not the client's report"
    );
    assert!(!blocked_on(&app, &title_id, "indexer-b").await);
}

#[tokio::test]
async fn other_failures_stay_blocked_only_on_the_indexer_that_served_them() {
    for kind in [
        FailedGrabKind::OtherImportVerdict,
        FailedGrabKind::ClientReported,
    ] {
        let (app, title_id) = fail_grab_from_indexer_a(kind).await;
        let entries = title_blocklist_entries(&app, &title_id).await;
        assert_eq!(entries.len(), 1, "{entries:?}");
        assert_eq!(entries[0].indexer_id, "indexer-a");
        assert!(blocked_on(&app, &title_id, "indexer-a").await);
        assert!(
            !blocked_on(&app, &title_id, "indexer-b").await,
            "another indexer's copy stays eligible"
        );
    }
}

#[tokio::test]
async fn tracked_download_failure_reuses_standby_recovery_policy() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Tracked Failure Recovery".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Failed.Release.1080p.WEB-DL",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");

    pending_releases
        .insert_pending_release(&PendingRelease {
            http_release: None,
            id: Id::new().0,
            wanted_item_id: wanted.id.clone(),
            title_id: title.id.clone(),
            release_title: "Standby.Release.1080p.WEB-DL".to_string(),
            release_url: Some("https://example.com/standby.nzb".to_string()),
            source_kind: Some(DownloadSourceKind::NzbUrl),
            release_size_bytes: Some(1_000),
            release_score: 150,
            scoring_log_json: None,
            indexer_source: Some("nzbgeek".to_string()),
            indexer_id: None,
            release_guid: Some("guid-standby".to_string()),
            added_at: Utc::now().to_rfc3339(),
            last_observed_at: Utc::now().to_rfc3339(),
            delay_until: Utc::now().to_rfc3339(),
            status: PendingReleaseStatus::Standby,
            grabbed_at: None,
            source_password: None,
            published_at: Some(Utc::now().to_rfc3339()),
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: "guid-standby".to_string(),
            coverage_identity: format!("scope:{}", wanted.id),
            role: crate::types::PendingReleaseRole::Fallback,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("seed standby");

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "failed-job".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Failed.Release.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed submission");

    let mut tracked_download = crate::tracked_downloads::TrackedDownload {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        id: "nzbget:failed-job".to_string(),
        client_id: "primary".to_string(),
        client_type: "nzbget".to_string(),
        client_item: failed_history_item("failed-job", "Failed.Release.1080p.WEB-DL"),
        completed_source: None,
        state: scryer_domain::TrackedDownloadState::FailedPending,
        status: scryer_domain::TrackedDownloadStatus::Error,
        status_messages: Vec::new(),
        title_id: Some(title.id.clone()),
        facet: crate::RecordedFacet::Known(MediaFacet::Movie),
        source_title: Some("Failed.Release.1080p.WEB-DL".to_string()),
        indexer: None,
        job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
        added_at: None,
        notified_manual_interaction: false,
        match_type: scryer_domain::TitleMatchType::Submission,
        is_trackable: true,
        import_attempted: false,
        waiting_for_completed_history: false,
        path_missing_since: None,
        no_video_import_retry: None,
        import_execution_retry: None,
        stalled_import_passes: 0,
        import_hold: None,
        skip_reacquire_on_failure: false,
        manual_failure_cleanup: false,
        blocklist_confirmation_failed: false,
        burned_by_import_gate: false,
        snapshot_missing_since: None,
        retained_in_client_after_cleanup: false,
        failed_without_grab_recheck: None,
    };

    crate::failed_download_handler::process_failed(&app, &mut tracked_download).await;

    assert_eq!(
        tracked_download.state,
        scryer_domain::TrackedDownloadState::Failed
    );

    // The failure itself only blocklists and re-opens: the saved result is
    // still there, untouched, and the scope is `wanted` under its coverage.
    let reopened = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .expect("load wanted")
        .expect("wanted exists");
    assert_eq!(reopened.status, AcquisitionScopeStatus::Wanted);
    assert_eq!(
        pending_releases
            .list_all_standby_pending_releases()
            .await
            .expect("list standby")
            .len(),
        1
    );

    // The next cursor pass walks the saved results before any indexer query.
    download_client
        .set_snapshot_authoritative_client_ids(["primary".to_string()])
        .await;
    app.run_background_acquisition_cycle_once().await;

    let updated = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .expect("get wanted")
        .expect("wanted exists");
    assert_eq!(updated.status, AcquisitionScopeStatus::Grabbed);
    assert!(
        updated
            .grabbed_release
            .as_deref()
            .unwrap_or_default()
            .contains("Standby.Release.1080p.WEB-DL")
    );

    assert!(
        pending_releases
            .list_all_standby_pending_releases()
            .await
            .expect("list standby")
            .is_empty()
    );
    assert!(pending_releases.store.lock().await.iter().any(|release| {
        release.release_title == "Standby.Release.1080p.WEB-DL"
            && release.status == PendingReleaseStatus::Grabbed
    }));

    let submissions = download_submissions.store.lock().await.clone();
    assert!(submissions.iter().any(|submission| {
        submission.download_client_item_id == "failed-job"
            && submission.source_title.as_deref() == Some("Failed.Release.1080p.WEB-DL")
    }));
    assert_eq!(
        download_submissions
            .get_tracked_state(&ClientJobLocator::new(
                Some("primary"),
                "nzbget",
                "failed-job",
            ))
            .await
            .expect("load tracked state")
            .as_deref(),
        Some("failed")
    );
    let expected_signature = crate::helpers::normalize_release_selection_signature(
        Some("https://example.com/standby.nzb"),
        Some("Standby.Release.1080p.WEB-DL"),
        Some(DownloadSourceKind::NzbUrl),
    )
    .expect("standby signature");
    assert!(submissions.iter().any(|submission| {
        submission.download_client_item_id == format!("job-for-{}", title.id)
            && submission.source_title.as_deref() == Some("Standby.Release.1080p.WEB-DL")
            && submission.request_signature.as_deref() == Some(expected_signature.as_str())
    }));

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec!["Standby.Release.1080p.WEB-DL".to_string()]
    );
}

#[tokio::test]
async fn tracked_download_failure_keeps_standby_when_submit_unavailable() {
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "download client unavailable".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (mut app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
    );

    let blocklist = Arc::new(MockBlocklistRepo::default());
    app.services.workflow.blocklist_repo = blocklist.clone();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Tracked Failure Deferred Recovery".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Failed.Release.1080p.WEB-DL",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");

    let standby = pending_movie_release(
        &wanted.id,
        &title,
        "Standby.Deferred.Release.1080p.WEB-DL",
        PendingReleaseStatus::Standby,
    );
    let standby_id = standby.id.clone();
    pending_releases
        .insert_pending_release(&standby)
        .await
        .expect("seed standby");

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "failed-job".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Failed.Release.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed submission");

    let failure = || crate::acquisition_workflow::DownloadFailureContext {
        failure_code: None,
        wanted_item: Some(wanted.clone()),
        title_id: Some(title.id.clone()),
        client_id: "primary".to_string(),
        client_type: "nzbget".to_string(),
        client_name: Some("Primary".to_string()),
        client_item_id: "failed-job".to_string(),
        release_title: "Failed.Release.1080p.WEB-DL".to_string(),
        reason: "download failed".to_string(),
        blocklist_reason: None,
        skip_reacquire: false,
    };
    blocklist
        .fail_writes
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let failed = crate::acquisition_workflow::process_download_failure_with_cleanup_intent(
        &app,
        None,
        failure(),
        true,
    )
    .await;
    assert_eq!(
        failed,
        crate::acquisition_workflow::FailureHandlingOutcome::RecordingFailed
    );
    let unchanged = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unchanged.status, AcquisitionScopeStatus::Grabbed);
    assert_eq!(unchanged.grabbed_release, wanted.grabbed_release);
    assert!(blocklist.entries.lock().await.is_empty());
    blocklist
        .fail_writes
        .store(false, std::sync::atomic::Ordering::SeqCst);
    blocklist
        .fail_reads
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let unconfirmed = crate::acquisition_workflow::process_download_failure_with_cleanup_intent(
        &app,
        None,
        failure(),
        true,
    )
    .await;
    assert_eq!(
        unconfirmed,
        crate::acquisition_workflow::FailureHandlingOutcome::RecordingFailed
    );
    let unchanged = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unchanged.status, AcquisitionScopeStatus::Grabbed);
    assert_eq!(unchanged.grabbed_release, wanted.grabbed_release);
    assert_eq!(blocklist.entries.lock().await.len(), 1);
    blocklist
        .fail_reads
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let outcome = crate::acquisition_workflow::process_download_failure_with_cleanup_intent(
        &app,
        None,
        failure(),
        true,
    )
    .await;

    assert_eq!(
        outcome,
        crate::acquisition_workflow::FailureHandlingOutcome::Reopened
    );
    assert_eq!(
        pending_releases
            .get_pending_release(&standby_id)
            .await
            .expect("load standby")
            .expect("standby exists")
            .status,
        PendingReleaseStatus::Standby
    );
    let updated_wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .expect("load wanted")
        .expect("wanted exists");
    // The failure re-opens the scope under its coverage and leaves the saved
    // result for the cursor; with the download client unavailable the cursor
    // keeps it pending rather than expiring it.
    assert_eq!(updated_wanted.status, AcquisitionScopeStatus::Wanted);
    app.run_background_acquisition_cycle_once().await;
    assert_eq!(
        pending_releases
            .get_pending_release(&standby_id)
            .await
            .expect("load standby")
            .expect("standby exists")
            .status,
        PendingReleaseStatus::Standby
    );
    let updated_wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .expect("load wanted")
        .expect("wanted exists");
    assert_eq!(updated_wanted.status, AcquisitionScopeStatus::Wanted);
    assert!(
        !download_submissions
            .store
            .lock()
            .await
            .iter()
            .any(|submission| submission.source_title.as_deref()
                == Some("Standby.Deferred.Release.1080p.WEB-DL"))
    );
}

#[tokio::test]
async fn process_download_failure_returns_already_handled_for_duplicate_failed_download() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
    );
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::default());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Duplicate Failed Download".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(10)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Duplicate.Failed.Release.1080p.WEB-DL",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");
    let scope_key = format!("title:{}", title.id);
    for indexer_id in ["indexer-a", "indexer-b"] {
        coverage
            .record_coverage(&scope_key, "movie", indexer_id, "fp")
            .await
            .expect("seed coverage");
    }
    let wanted_id = wanted.id.clone();

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "failed-duplicate".to_string(),
            source_hint: None,
            source_provider_id: Some("indexer-a".to_string()),
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Duplicate.Failed.Release.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed submission");

    let first = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: Some(wanted.clone()),
            title_id: Some(title.id.clone()),
            client_id: "primary".to_string(),
            client_type: "nzbget".to_string(),
            client_name: Some("Primary".to_string()),
            client_item_id: "failed-duplicate".to_string(),
            release_title: "Duplicate.Failed.Release.1080p.WEB-DL".to_string(),
            reason: "download failed".to_string(),
            blocklist_reason: None,
            skip_reacquire: false,
        },
    )
    .await;
    assert_eq!(
        first,
        crate::acquisition_workflow::FailureHandlingOutcome::Reopened
    );
    let reopened = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("get reopened wanted item")
        .expect("reopened wanted item exists");
    assert_eq!(reopened.status, AcquisitionScopeStatus::Wanted);
    let mut covered = coverage.indexers_for_scope(&scope_key).await;
    covered.sort();
    assert_eq!(
        covered,
        vec!["indexer-a".to_string(), "indexer-b".to_string()],
        "a failure never touches coverage"
    );
    let blocklist_before_duplicate = app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist before duplicate handling");
    assert_eq!(blocklist_before_duplicate.len(), 1);

    let second = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: Some(wanted),
            title_id: Some(title.id.clone()),
            client_id: "primary".to_string(),
            client_type: "nzbget".to_string(),
            client_name: Some("Primary".to_string()),
            client_item_id: "failed-duplicate".to_string(),
            release_title: "Duplicate.Failed.Release.1080p.WEB-DL".to_string(),
            reason: "download failed".to_string(),
            blocklist_reason: None,
            skip_reacquire: false,
        },
    )
    .await;
    assert_eq!(
        second,
        crate::acquisition_workflow::FailureHandlingOutcome::AlreadyHandled
    );

    assert_eq!(
        wanted_items.status_update_call_count_for(&wanted_id).await,
        1,
        "duplicate failure should not reschedule the wanted item twice"
    );

    let blocklist = app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist");
    assert_eq!(
        blocklist.len(),
        1,
        "the duplicate failure recorded no second row"
    );

    let failed_attempts = app
        .services
        .workflow
        .release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed release attempts");
    assert_eq!(failed_attempts.len(), 1);

    let history = app
        .list_title_history(
            &user,
            &TitleHistoryFilter {
                event_types: Some(vec![
                    TitleHistoryEventType::DownloadFailed,
                    TitleHistoryEventType::Blocklisted,
                ]),
                title_ids: Some(vec![title.id.clone()]),
                library_ids: None,
                title_search: None,
                download_id: Some("failed-duplicate".to_string()),
                episode_id: None,
                collection_id: None,
                group_by_event: false,
                limit: 10,
                offset: 0,
                ..Default::default()
            },
        )
        .await
        .expect("list title history");
    assert_eq!(history.records.len(), 2);
}

#[tokio::test]
async fn operator_client_failure_is_recorded_without_reopening_scope() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
    );
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::default());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Manual Failed Only".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(10)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Manual.Failed.Only.1080p.WEB-DL",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");
    let scope_key = format!("title:{}", title.id);
    for indexer_id in ["indexer-a", "indexer-b"] {
        coverage
            .record_coverage(&scope_key, "movie", indexer_id, "fp")
            .await
            .expect("seed coverage");
    }

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::OperatorQueued,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "failed-only".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Manual.Failed.Only.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed submission");

    let outcome = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: Some(wanted.clone()),
            title_id: Some(title.id.clone()),
            client_id: "primary".to_string(),
            client_type: "nzbget".to_string(),
            client_name: Some("Primary".to_string()),
            client_item_id: "failed-only".to_string(),
            release_title: "Manual.Failed.Only.1080p.WEB-DL".to_string(),
            reason: "download failed".to_string(),
            blocklist_reason: None,
            skip_reacquire: false,
        },
    )
    .await;

    assert_eq!(
        outcome,
        crate::acquisition_workflow::FailureHandlingOutcome::RecordedOnly
    );

    let updated_wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .expect("get wanted")
        .expect("wanted item");
    assert_eq!(updated_wanted.status, AcquisitionScopeStatus::Grabbed);
    assert!(updated_wanted.grabbed_release.is_some());

    let blocklist = app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist");
    assert_eq!(blocklist.len(), 1);
    assert_eq!(
        coverage.indexers_for_scope(&scope_key).await,
        vec!["indexer-a".to_string(), "indexer-b".to_string()],
        "an operator failure preserves coverage and never schedules automatic recovery"
    );
}

#[tokio::test]
async fn process_download_failure_dedupes_same_release_title_across_client_item_ids() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items,
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Pals".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    for (item_id, source_hint, source_title) in [
        (
            "weaver-1",
            "weaver://job/weaver-1",
            "Pals.S05.720p.BluRay.DD5.1.x264-NTb",
        ),
        (
            "weaver-2",
            "weaver://job/weaver-2",
            " pals.s05.720p.bluray.dd5.1.x264-ntb ",
        ),
    ] {
        download_submissions
            .record_submission(DownloadSubmission {
                download_id: scryer_domain::download_identity::DownloadId::new(),
                title_id: title.id.clone(),
                purpose: crate::DownloadSubmissionPurpose::Standard,
                facet: "series".to_string(),
                download_client_id: Some("primary".to_string()),
                download_client_type: "weaver".to_string(),
                download_client_item_id: item_id.to_string(),
                source_hint: Some(source_hint.to_string()),
                source_provider_id: None,
                source_provider_name: None,
                source_kind: None,
                source_title: Some(source_title.to_string()),
                info_hash: None,
                release_size_bytes: None,
                request_signature: None,
                scope: SubmissionScope::Title,
                release_listing_json: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            })
            .await
            .expect("record failed submission");
    }

    let first = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: None,
            title_id: Some(title.id.clone()),
            client_id: "primary".to_string(),
            client_type: "weaver".to_string(),
            client_name: Some("Primary".to_string()),
            client_item_id: "weaver-1".to_string(),
            release_title: "Pals".to_string(),
            reason: "download failed".to_string(),
            blocklist_reason: None,
            skip_reacquire: false,
        },
    )
    .await;
    assert_ne!(
        first,
        crate::acquisition_workflow::FailureHandlingOutcome::AlreadyHandled
    );

    let second = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: None,
            title_id: Some(title.id.clone()),
            client_id: "primary".to_string(),
            client_type: "weaver".to_string(),
            client_name: Some("Primary".to_string()),
            client_item_id: "weaver-2".to_string(),
            release_title: "Pals".to_string(),
            reason: "download failed".to_string(),
            blocklist_reason: None,
            skip_reacquire: false,
        },
    )
    .await;
    assert_eq!(
        second,
        crate::acquisition_workflow::FailureHandlingOutcome::AlreadyHandled
    );

    let blocklist = app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist");
    assert_eq!(blocklist.len(), 1);
    assert_eq!(
        blocklist[0].normalized_release_name,
        "pals.s05.720p.bluray.dd5.1.x264-ntb"
    );

    let failed_attempts = app
        .services
        .workflow
        .release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed release attempts");
    assert_eq!(failed_attempts.len(), 1);
}

#[tokio::test]
async fn tracked_download_failure_prefers_tracked_source_title_for_blocklist_identity() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items,
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Pals".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "series".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "weaver".to_string(),
            download_client_item_id: "job-1".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Pals.S05.720p.BluRay.DD5.1.x264-NTb".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed submission");

    let mut tracked_download = crate::tracked_downloads::TrackedDownload {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        id: "weaver:job-1".to_string(),
        client_id: "primary".to_string(),
        client_type: "weaver".to_string(),
        client_item: failed_history_item("job-1", "Pals"),
        completed_source: None,
        state: scryer_domain::TrackedDownloadState::FailedPending,
        status: scryer_domain::TrackedDownloadStatus::Error,
        status_messages: Vec::new(),
        title_id: Some(title.id.clone()),
        facet: crate::RecordedFacet::Known(MediaFacet::Series),
        source_title: Some("Pals.S05.720p.BluRay.DD5.1.x264-NTb".to_string()),
        indexer: None,
        job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
        added_at: None,
        notified_manual_interaction: false,
        match_type: scryer_domain::TitleMatchType::Submission,
        is_trackable: true,
        import_attempted: false,
        waiting_for_completed_history: false,
        path_missing_since: None,
        no_video_import_retry: None,
        import_execution_retry: None,
        stalled_import_passes: 0,
        import_hold: None,
        skip_reacquire_on_failure: false,
        manual_failure_cleanup: false,
        blocklist_confirmation_failed: false,
        burned_by_import_gate: false,
        snapshot_missing_since: None,
        retained_in_client_after_cleanup: false,
        failed_without_grab_recheck: None,
    };

    crate::failed_download_handler::process_failed(&app, &mut tracked_download).await;

    assert_eq!(
        tracked_download.state,
        scryer_domain::TrackedDownloadState::Failed
    );

    let blocklist = app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist");
    assert_eq!(blocklist.len(), 1);
    assert_eq!(
        blocklist[0].normalized_release_name,
        "pals.s05.720p.bluray.dd5.1.x264-ntb"
    );

    let failed_attempts = app
        .services
        .workflow
        .release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed release attempts");
    assert_eq!(failed_attempts.len(), 1);
    assert_eq!(
        failed_attempts[0].source_title.as_deref(),
        Some("pals.s05.720p.bluray.dd5.1.x264-ntb")
    );
}

#[tokio::test]
async fn password_failed_download_emits_retryable_history_without_blocklisting() {
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        Arc::new(StubDownloadClient::default()),
        submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        Arc::new(TrackingAcquisitionScopeStateRepo::default()),
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Synthetic Password Release".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let download_id = scryer_domain::download_identity::DownloadId::new();
    submissions
        .record_submission(DownloadSubmission {
            download_id,
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".into(),
            download_client_id: Some("primary".into()),
            download_client_type: "weaver".into(),
            download_client_item_id: "synthetic-job".into(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Synthetic.Release{{synthetic-secret}}".into()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .unwrap();
    let mut item = failed_history_item("synthetic-job", "Synthetic.Release{{synthetic-secret}}");
    item.client_type = "weaver".into();
    item.attention_reason_code = Some(
        scryer_domain::DownloadPasswordFailure::Required
            .reason_code()
            .into(),
    );
    item.attention_reason = Some(
        scryer_domain::DownloadPasswordFailure::Required
            .message()
            .into(),
    );
    let mut tracked = crate::tracked_downloads::TrackedDownloadService::build_new_tracked_download(
        &app,
        download_id,
        "weaver:synthetic-job".into(),
        item,
    )
    .await;
    tracked.state = scryer_domain::TrackedDownloadState::FailedPending;
    crate::failed_download_handler::process_failed(&app, &mut tracked).await;
    assert_eq!(tracked.state, scryer_domain::TrackedDownloadState::Failed);
    assert!(tracked.skip_reacquire_on_failure);
    assert!(
        app.services
            .workflow
            .blocklist_repo
            .list_for_title(&title.id, 10)
            .await
            .unwrap()
            .is_empty()
    );
    let events = app
        .services
        .events
        .domain_events
        .list(&DomainEventFilter {
            title_id: Some(title.id.clone()),
            ..Default::default()
        })
        .await
        .unwrap();
    let failures = events
        .iter()
        .filter_map(|event| match &event.payload {
            DomainEventPayload::DownloadFailed(data) => Some(data),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(failures.len(), 1);
    assert_eq!(
        failures[0].reason_code.as_deref(),
        Some("ARCHIVE_PASSWORD_REQUIRED")
    );
    assert_eq!(
        failures[0].canonical_download_id.as_deref(),
        Some(download_id.to_string().as_str())
    );
    assert_eq!(failures[0].download_id.as_deref(), Some("synthetic-job"));
    assert_eq!(
        failures[0].source_title.as_deref(),
        Some("Synthetic.Release")
    );
    assert!(
        !serde_json::to_string(failures[0])
            .unwrap()
            .contains("synthetic-secret")
    );
}

#[tokio::test]
async fn parse_matched_observed_failed_download_does_not_blocklist_or_requeue() {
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

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Observed Failure Safety".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(10)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Scryer.Grabbed.Release.1080p.WEB-DL",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");

    let mut client_item = failed_history_item(
        "observed-failed-job",
        "Observed.Failure.Safety.2024.1080p.WEB-DL",
    );
    client_item.is_scryer_origin = false;
    let mut tracked_download = crate::tracked_downloads::TrackedDownload {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        id: "nzbget:observed-failed-job".to_string(),
        client_id: "primary".to_string(),
        client_type: "nzbget".to_string(),
        client_item,
        completed_source: None,
        state: scryer_domain::TrackedDownloadState::FailedPending,
        status: scryer_domain::TrackedDownloadStatus::Error,
        status_messages: Vec::new(),
        title_id: Some(title.id.clone()),
        facet: crate::RecordedFacet::Known(MediaFacet::Movie),
        source_title: Some("Observed.Failure.Safety.2024.1080p.WEB-DL".to_string()),
        indexer: None,
        job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
        added_at: None,
        notified_manual_interaction: false,
        match_type: scryer_domain::TitleMatchType::TitleParse,
        is_trackable: true,
        import_attempted: false,
        waiting_for_completed_history: false,
        path_missing_since: None,
        no_video_import_retry: None,
        import_execution_retry: None,
        stalled_import_passes: 0,
        import_hold: None,
        skip_reacquire_on_failure: true,
        manual_failure_cleanup: false,
        blocklist_confirmation_failed: false,
        burned_by_import_gate: false,
        snapshot_missing_since: None,
        retained_in_client_after_cleanup: false,
        failed_without_grab_recheck: None,
    };

    crate::failed_download_handler::process_failed(&app, &mut tracked_download).await;

    assert_eq!(
        tracked_download.state,
        scryer_domain::TrackedDownloadState::Downloading
    );
    assert!(!tracked_download.skip_reacquire_on_failure);
    assert_eq!(
        tracked_download.status,
        scryer_domain::TrackedDownloadStatus::Warning
    );
    assert!(
        tracked_download
            .status_messages
            .iter()
            .any(|message| message.text.contains("wasn't grabbed by Scryer"))
    );

    let updated = wanted_items
        .get_acquisition_scope_state_by_id(&wanted.id)
        .await
        .expect("get wanted")
        .expect("wanted exists");
    assert_eq!(updated.status, AcquisitionScopeStatus::Grabbed);
    assert_eq!(
        updated.grabbed_release.as_deref(),
        wanted.grabbed_release.as_deref()
    );
    assert_eq!(
        wanted_items.status_update_call_count_for(&wanted.id).await,
        0
    );

    let blocklist = app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist");
    assert!(blocklist.is_empty());
}

#[tokio::test]
async fn season_pack_failure_processed_twice_only_requeues_once_and_blocklists_once() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
    );
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::default());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Season Pack Failure Recovery".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "7".to_string(),
            label: Some("Season 7".to_string()),
            ordered_path: None,
            narrative_order: Some("7".to_string()),
            first_episode_number: Some("23".to_string()),
            last_episode_number: Some("24".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");

    let mut expected_wanted_ids = Vec::new();
    let mut expected_episode_ids = Vec::new();
    for (episode_number, label) in [("23", "S07E23"), ("24", "S07E24")] {
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(episode_number.to_string()),
                season_number: Some("7".to_string()),
                episode_label: Some(label.to_string()),
                title: Some(label.to_string()),
                air_date: Some("2024-01-01".to_string()),
                duration_seconds: Some(1_440),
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
            })
            .await
            .expect("create episode");

        let wanted = AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: Some(episode.id.clone()),
            collection_id: Some(season.id.clone()),
            series_movie_link_id: None,
            season_number: Some("7".to_string()),
            episode_number: None,
            media_type: "episode".to_string(),
            last_search_at: Some((Utc::now() - chrono::Duration::minutes(30)).to_rfc3339()),
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        };
        expected_wanted_ids.push(wanted.id.clone());
        expected_episode_ids.push(episode.id.clone());
        wanted_items
            .upsert_acquisition_scope_state(&wanted)
            .await
            .expect("seed episode wanted item");
    }
    let coverage_scope_keys: Vec<String> = expected_episode_ids
        .iter()
        .map(|episode_id| format!("episode:{episode_id}"))
        .chain(std::iter::once(format!("collection:{}", season.id)))
        .collect();
    for scope_key in &coverage_scope_keys {
        for indexer_id in ["indexer-a", "indexer-b"] {
            coverage
                .record_coverage(scope_key, "anime", indexer_id, "fp")
                .await
                .expect("seed coverage");
        }
    }

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "anime".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "failed-season-pack".to_string(),
            source_hint: None,
            source_provider_id: Some("indexer-a".to_string()),
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Season.Pack.Failure.Recovery.S07.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Collection {
                collection_id: season.id.clone(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed season pack submission");

    let grabbed_wanted = wanted_items
        .get_acquisition_scope_state_by_id(
            expected_wanted_ids
                .first()
                .expect("expected wanted ids should contain seeded episodes"),
        )
        .await
        .expect("get grabbed wanted")
        .expect("grabbed wanted should exist");

    let first = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: Some(grabbed_wanted),
            title_id: Some(title.id.clone()),
            client_id: "primary".to_string(),
            client_type: "nzbget".to_string(),
            client_name: Some("Primary".to_string()),
            client_item_id: "failed-season-pack".to_string(),
            release_title: "Season.Pack.Failure.Recovery.S07.1080p.WEB-DL".to_string(),
            reason: "download failed".to_string(),
            blocklist_reason: None,
            skip_reacquire: false,
        },
    )
    .await;
    assert_eq!(
        first,
        crate::acquisition_workflow::FailureHandlingOutcome::Reopened
    );
    for scope_key in &coverage_scope_keys {
        let mut covered = coverage.indexers_for_scope(scope_key).await;
        covered.sort();
        assert_eq!(
            covered,
            vec!["indexer-a".to_string(), "indexer-b".to_string()],
            "a failed pack never touches coverage for {scope_key}"
        );
    }

    let mut tracked_download = crate::tracked_downloads::TrackedDownload {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        id: "nzbget:failed-season-pack".to_string(),
        client_id: "primary".to_string(),
        client_type: "nzbget".to_string(),
        client_item: failed_history_item(
            "failed-season-pack",
            "Season.Pack.Failure.Recovery.S07.1080p.WEB-DL",
        ),
        completed_source: None,
        state: scryer_domain::TrackedDownloadState::FailedPending,
        status: scryer_domain::TrackedDownloadStatus::Error,
        status_messages: Vec::new(),
        title_id: Some(title.id.clone()),
        facet: crate::RecordedFacet::Known(MediaFacet::Anime),
        source_title: Some("Season.Pack.Failure.Recovery.S07.1080p.WEB-DL".to_string()),
        indexer: None,
        job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
        added_at: None,
        notified_manual_interaction: false,
        match_type: scryer_domain::TitleMatchType::Submission,
        is_trackable: true,
        import_attempted: false,
        waiting_for_completed_history: false,
        path_missing_since: None,
        no_video_import_retry: None,
        import_execution_retry: None,
        stalled_import_passes: 0,
        import_hold: None,
        skip_reacquire_on_failure: false,
        manual_failure_cleanup: false,
        blocklist_confirmation_failed: false,
        burned_by_import_gate: false,
        snapshot_missing_since: None,
        retained_in_client_after_cleanup: false,
        failed_without_grab_recheck: None,
    };

    crate::failed_download_handler::process_failed(&app, &mut tracked_download).await;

    assert_eq!(
        tracked_download.state,
        scryer_domain::TrackedDownloadState::Failed
    );

    for wanted_id in &expected_wanted_ids {
        let wanted = wanted_items
            .get_acquisition_scope_state_by_id(wanted_id)
            .await
            .expect("get wanted item")
            .expect("wanted item exists");
        // The failed pack reopens each covered episode scope for
        // convergence (status back to `wanted`, grab cleared) instead of
        // rescheduling a cadence.
        assert_eq!(wanted.status, AcquisitionScopeStatus::Wanted);
        assert!(wanted.grabbed_release.is_none());
        assert_eq!(
            wanted_items.status_update_call_count_for(wanted_id).await,
            1,
            "duplicate season-pack failure should only requeue each episode once"
        );
    }

    let blocklist = app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist");
    assert_eq!(blocklist.len(), 1);

    let failed_attempts = app
        .services
        .workflow
        .release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed release attempts");
    assert_eq!(failed_attempts.len(), 1);

    let history = app
        .list_title_history(
            &user,
            &TitleHistoryFilter {
                event_types: Some(vec![
                    TitleHistoryEventType::DownloadFailed,
                    TitleHistoryEventType::Blocklisted,
                ]),
                title_ids: Some(vec![title.id.clone()]),
                library_ids: None,
                title_search: None,
                download_id: Some("failed-season-pack".to_string()),
                episode_id: None,
                collection_id: None,
                group_by_event: false,
                limit: 10,
                offset: 0,
                ..Default::default()
            },
        )
        .await
        .expect("list title history");

    assert_eq!(history.records.len(), 4);
    assert!(history.records.iter().any(|record| {
        record.event_type == TitleHistoryEventType::DownloadFailed
            && record.collection_id.as_deref() == Some(season.id.as_str())
            && record.download_id.as_deref() == Some("failed-season-pack")
            && record.client_id.as_deref() == Some("primary")
            && record.client_name.as_deref() == Some("Primary")
            && record
                .failure_reason
                .as_deref()
                .is_some_and(|reason| reason.contains("re-opened covered episodes"))
    }));
    assert!(history.records.iter().any(|record| {
        record.event_type == TitleHistoryEventType::Blocklisted
            && record.collection_id.as_deref() == Some(season.id.as_str())
            && record.download_id.as_deref() == Some("failed-season-pack")
            && record
                .blocklist_reason
                .as_deref()
                .is_some_and(|reason| reason.contains("download client failure"))
    }));

    assert!(
        download_submissions
            .store
            .lock()
            .await
            .iter()
            .any(|submission| {
                submission.download_client_item_id == "failed-season-pack"
                    && submission.source_title.as_deref()
                        == Some("Season.Pack.Failure.Recovery.S07.1080p.WEB-DL")
            })
    );
    assert_eq!(
        download_submissions
            .get_tracked_state(&ClientJobLocator::new(
                Some("primary"),
                "nzbget",
                "failed-season-pack",
            ))
            .await
            .expect("load tracked state")
            .as_deref(),
        Some("failed")
    );
}

#[tokio::test]
async fn episode_set_pack_failure_reopens_only_its_covered_wanted_items() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Episode Set Failure Recovery".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let covered = (1..=501)
        .map(|number| {
            (
                format!("covered-wanted-{number}"),
                format!("covered-episode-{number}"),
            )
        })
        .collect::<Vec<_>>();
    let unrelated = (
        "unrelated-wanted".to_string(),
        "unrelated-episode".to_string(),
    );
    for (wanted_id, episode_id) in covered.iter().chain(std::iter::once(&unrelated)) {
        wanted_items
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: wanted_id.clone(),
                title_id: title.id.clone(),
                title_name: Some(title.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: Some(episode_id.clone()),
                collection_id: None,
                series_movie_link_id: None,
                season_number: Some("1".to_string()),
                episode_number: None,
                media_type: "episode".to_string(),
                last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
                status: AcquisitionScopeStatus::Grabbed,
                grabbed_release: Some(
                    serde_json::json!({
                        "title": "Episode.Set.Pack.Failure.S01.1080p.WEB-DL",
                        "score": 100,
                        "grabbed_at": Utc::now().to_rfc3339(),
                    })
                    .to_string(),
                ),
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed grabbed wanted item");
    }

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "anime".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "failed-episode-set-pack".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Episode.Set.Pack.Failure.S01.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::EpisodeSet {
                episode_ids: covered
                    .iter()
                    .map(|(_, episode_id)| episode_id.clone())
                    .collect(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed episode-set submission");

    let outcome = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: None,
            title_id: Some(title.id.clone()),
            client_id: "primary".to_string(),
            client_type: "nzbget".to_string(),
            client_name: Some("Primary".to_string()),
            client_item_id: "failed-episode-set-pack".to_string(),
            release_title: "Episode.Set.Pack.Failure.S01.1080p.WEB-DL".to_string(),
            reason: "download failed".to_string(),
            blocklist_reason: None,
            skip_reacquire: false,
        },
    )
    .await;

    assert_eq!(
        outcome,
        crate::acquisition_workflow::FailureHandlingOutcome::Reopened
    );
    for (wanted_id, _) in &covered {
        let wanted = wanted_items
            .get_acquisition_scope_state_by_id(wanted_id)
            .await
            .expect("get covered wanted item")
            .expect("covered wanted item exists");
        assert_eq!(wanted.status, AcquisitionScopeStatus::Wanted);
        assert!(wanted.grabbed_release.is_none());
    }

    let unaffected = wanted_items
        .get_acquisition_scope_state_by_id(&unrelated.0)
        .await
        .expect("get unrelated wanted item")
        .expect("unrelated wanted item exists");
    assert_eq!(unaffected.status, AcquisitionScopeStatus::Grabbed);
    assert!(unaffected.grabbed_release.is_some());
}

#[tokio::test]
async fn acquisition_cycle_reads_no_grabbed_scope_for_a_failed_item_without_a_submission() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Shared Grabbed Title".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    for (item_id, episode_id, release_title) in [
        ("wanted-1", "episode-1", "Shared.Release.S01E01"),
        ("wanted-2", "episode-2", "Shared.Release.S01E02"),
    ] {
        wanted_items
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: item_id.to_string(),
                title_id: title.id.clone(),
                title_name: Some(title.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: Some(episode_id.to_string()),
                collection_id: None,
                series_movie_link_id: None,
                season_number: Some("1".to_string()),
                episode_number: None,
                media_type: "episode".to_string(),
                last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
                status: AcquisitionScopeStatus::Grabbed,
                grabbed_release: Some(
                    serde_json::json!({
                        "title": release_title,
                        "score": 100,
                        "grabbed_at": Utc::now().to_rfc3339(),
                    })
                    .to_string(),
                ),
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed grabbed wanted item");
    }

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "anime".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "shared-job".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Shared.Release".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record shared submission");

    // The failure sweep only runs when the client reports a failed item. One
    // for a job nothing submitted is looked up by its item id in one read,
    // and with no submission to match no title or grabbed row is read.
    *download_client.history_items.lock().await =
        vec![failed_history_item("unrelated-job", "Unrelated.Release")];
    app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        download_submissions
            .list_for_client_item_ids_calls
            .lock()
            .await
            .len(),
        1
    );
    assert!(
        download_submissions
            .list_for_title_calls
            .lock()
            .await
            .is_empty()
    );
    assert!(
        wanted_items
            .grabbed_scopes_for_titles_calls
            .lock()
            .await
            .is_empty(),
        "a failed item without a submission reads no grabbed scope"
    );
    let stored = wanted_items.store.lock().await.clone();
    assert!(
        stored
            .iter()
            .all(|item| item.status == AcquisitionScopeStatus::Grabbed)
    );
}

#[tokio::test]
async fn acquisition_cycle_handles_a_failed_grab_older_than_the_newest_two_hundred_grabbed_scopes()
{
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Larchmere Grabbed Run".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    // 250 grabbed episode scopes; the failed one is the oldest, so it sorts
    // after the newest 200.
    const SCOPES: i64 = 250;
    let base = Utc::now() - chrono::Duration::days(1);
    for n in 0..SCOPES {
        wanted_items
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: format!("grabbed-run-{n:03}"),
                title_id: title.id.clone(),
                title_name: Some(title.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: Some(format!("grabbed-run-episode-{n:03}")),
                collection_id: None,
                series_movie_link_id: None,
                season_number: Some("1".to_string()),
                episode_number: None,
                media_type: "episode".to_string(),
                last_search_at: Some(base.to_rfc3339()),
                status: AcquisitionScopeStatus::Grabbed,
                grabbed_release: Some(
                    serde_json::json!({
                        "title": format!("Larchmere.Grabbed.Run.S01E{n:03}"),
                        "score": 100,
                    })
                    .to_string(),
                ),
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: base.to_rfc3339(),
                updated_at: (base + chrono::Duration::seconds(n)).to_rfc3339(),
            })
            .await
            .expect("seed grabbed scope");
    }
    let failed_release = "Larchmere.Grabbed.Run.S01E000";
    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "anime".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "grabbed-run-oldest-job".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some(failed_release.to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Episode {
                episode_id: "grabbed-run-episode-000".to_string(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record the oldest scope's submission");
    *download_client.history_items.lock().await = vec![DownloadQueueItem {
        post_processing_stage: None,
        title_id: Some(title.id.clone()),
        facet: Some("anime".to_string()),
        ..failed_history_item("grabbed-run-oldest-job", failed_release)
    }];

    app.run_background_acquisition_cycle_once().await;

    let blocklist = app
        .list_title_release_blocklist(&user, &title.id, 10)
        .await
        .expect("list title release blocklist");
    assert_eq!(
        blocklist
            .iter()
            .map(|entry| entry.release_name.to_ascii_lowercase())
            .collect::<Vec<_>>(),
        vec![failed_release.to_ascii_lowercase()],
        "the failure of the oldest grabbed scope is handled"
    );
    assert_eq!(
        download_submissions
            .get_tracked_state(&ClientJobLocator::new(
                Some("primary"),
                "nzbget",
                "grabbed-run-oldest-job",
            ))
            .await
            .expect("load tracked state")
            .as_deref(),
        Some("failed")
    );
    // One read of the failed item's submissions, then one of its title's
    // grabbed scopes.
    assert_eq!(
        download_submissions
            .list_for_client_item_ids_calls
            .lock()
            .await
            .clone(),
        vec![vec![
            "grabbed-run-oldest-job".to_string(),
            "primary:grabbed-run-oldest-job".to_string(),
        ]]
    );
    assert_eq!(
        wanted_items
            .grabbed_scopes_for_titles_calls
            .lock()
            .await
            .clone(),
        vec![vec![title.id.clone()]]
    );
}

#[tokio::test]
async fn acquisition_cycle_reads_no_submissions_when_no_client_item_failed() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Ashgrove".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: "wanted-ashgrove".to_string(),
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".to_string(),
            last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
            status: AcquisitionScopeStatus::Grabbed,
            grabbed_release: Some(
                serde_json::json!({ "title": "Ashgrove.2021.1080p", "score": 100 }).to_string(),
            ),
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed grabbed wanted item");

    app.run_background_acquisition_cycle_once().await;

    // No failed client item can match a grabbed row, so the failure sweep
    // has nothing to look up and the row stays grabbed.
    assert!(
        download_submissions
            .list_for_title_calls
            .lock()
            .await
            .is_empty()
    );
    assert!(
        download_submissions
            .list_for_client_item_ids_calls
            .lock()
            .await
            .is_empty()
    );
    assert!(
        wanted_items
            .grabbed_scopes_for_titles_calls
            .lock()
            .await
            .is_empty()
    );
    let stored = wanted_items.store.lock().await.clone();
    assert_eq!(stored[0].status, AcquisitionScopeStatus::Grabbed);
}

#[tokio::test]
async fn acquisition_cycle_records_failed_collection_submission_once() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    app.create_download_client_config(
        &user,
        NewDownloadClientConfig {
            name: "NZBGet".to_string(),
            client_type: "nzbget".to_string(),
            config_json: "{}".to_string(),
            client_priority: 1,
            is_enabled: true,
            proxy_config_id: None,
        },
    )
    .await
    .expect("create download client config");

    app.create_download_client_config(
        &user,
        NewDownloadClientConfig {
            name: "NZBGet".to_string(),
            client_type: "nzbget".to_string(),
            config_json: "{}".to_string(),
            client_priority: 1,
            is_enabled: true,
            proxy_config_id: None,
        },
    )
    .await
    .expect("create download client config");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Shared Failed Season Pack".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("2".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");

    let pack_title = "Shared Failed Season Pack.S01.1080p.WEB-DL";
    let grabbed_release = serde_json::json!({
        "title": pack_title,
        "score": 100,
        "grabbed_at": Utc::now().to_rfc3339(),
        "season_pack": true,
    })
    .to_string();

    let mut wanted_ids = Vec::new();
    for (episode_number, label) in [("1", "S01E01"), ("2", "S01E02")] {
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(episode_number.to_string()),
                season_number: Some("1".to_string()),
                episode_label: Some(label.to_string()),
                title: Some(label.to_string()),
                air_date: Some("2024-01-01".to_string()),
                duration_seconds: Some(1_440),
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
            })
            .await
            .expect("create episode");

        let wanted_id = Id::new().0;
        wanted_ids.push(wanted_id.clone());
        wanted_items
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: wanted_id,
                title_id: title.id.clone(),
                title_name: Some(title.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: Some(episode.id.clone()),
                collection_id: Some(season.id.clone()),
                series_movie_link_id: None,
                season_number: Some("1".to_string()),
                episode_number: Some(episode_number.to_string()),
                media_type: "episode".to_string(),
                last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
                status: AcquisitionScopeStatus::Grabbed,
                grabbed_release: Some(grabbed_release.clone()),
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed grabbed wanted item");
    }

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "anime".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "shared-failed-season-pack".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some(pack_title.to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Collection {
                collection_id: season.id.clone(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed collection submission");

    *download_client.history_items.lock().await = vec![DownloadQueueItem {
        post_processing_stage: None,
        title_id: Some(title.id.clone()),
        facet: Some("anime".to_string()),
        ..failed_history_item("shared-failed-season-pack", pack_title)
    }];

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert!(!searches.is_empty());
    assert!(searches.iter().all(|search| {
        (search.season == Some(1) && search.episode.is_some())
            || (search.season.is_none() && search.episode.is_none())
    }));
    assert_eq!(
        searches
            .iter()
            .filter(|search| search.season.is_none() && search.episode.is_none())
            .count(),
        1,
        "the show receives one title-level series-pack lookup"
    );

    let wanted_store = wanted_items.store.lock().await.clone();
    for wanted_id in wanted_ids {
        let wanted = wanted_store
            .iter()
            .find(|wanted| wanted.id == wanted_id)
            .expect("wanted item exists");
        assert_eq!(wanted.status, AcquisitionScopeStatus::Grabbed);
        assert!(wanted.grabbed_release.is_some());
    }

    let blocklist = app
        .list_title_release_blocklist(&user, &title.id, 10)
        .await
        .expect("list title release blocklist");
    assert_eq!(blocklist.len(), 1);
    assert!(blocklist[0].release_name.eq_ignore_ascii_case(pack_title));
    assert!(
        blocklist[0]
            .error_message
            .as_deref()
            .is_some_and(|message| !message.trim().is_empty())
    );

    assert!(
        download_submissions
            .store
            .lock()
            .await
            .iter()
            .any(|submission| {
                submission.download_client_item_id == "shared-failed-season-pack"
                    && submission.source_title.as_deref() == Some(pack_title)
            })
    );
    assert_eq!(
        download_submissions
            .get_tracked_state(&ClientJobLocator::new(
                Some("primary"),
                "nzbget",
                "shared-failed-season-pack",
            ))
            .await
            .expect("load tracked state")
            .as_deref(),
        Some("failed")
    );
}

#[tokio::test]
async fn acquisition_cycle_episode_submission_blocks_only_matching_episode() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    app.create_download_client_config(
        &user,
        NewDownloadClientConfig {
            name: "NZBGet".to_string(),
            client_type: "nzbget".to_string(),
            config_json: "{}".to_string(),
            client_priority: 1,
            is_enabled: true,
            proxy_config_id: None,
        },
    )
    .await
    .expect("create download client config");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Episode Blocking Scope".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let season_one = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season one");

    let season_two = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "2".to_string(),
            label: Some("Season 2".to_string()),
            ordered_path: None,
            narrative_order: Some("2".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season two");

    let episode_one = app
        .services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season_one.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Season 1 Premiere".to_string()),
            air_date: Some("2024-01-01".to_string()),
            duration_seconds: Some(1_440),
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
        })
        .await
        .expect("create episode one");

    let episode_two = app
        .services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season_two.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("2".to_string()),
            episode_label: Some("S02E01".to_string()),
            title: Some("Season 2 Premiere".to_string()),
            air_date: Some("2025-01-01".to_string()),
            duration_seconds: Some(1_440),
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
        })
        .await
        .expect("create episode two");

    for episode in [&episode_one, &episode_two] {
        wanted_items
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: Id::new().0,
                title_id: title.id.clone(),
                title_name: Some(title.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: Some(episode.id.clone()),
                collection_id: None,
                series_movie_link_id: None,
                season_number: episode.season_number.clone(),
                episode_number: None,
                media_type: "episode".to_string(),
                last_search_at: None,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: None,
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed due episode wanted item");
    }

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "anime".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "episode-one-active".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Episode.Blocking.Scope.S01E01.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Episode {
                episode_id: episode_one.id.clone(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record active episode submission");

    *download_client.queue_items.lock().await = vec![DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        id: "episode-one-active".to_string(),
        title_id: Some(title.id.clone()),
        episode_id: Some(episode_one.id.clone()),
        title_name: title.name.clone(),
        facet: Some("anime".to_string()),
        category: None,
        client_id: "primary".to_string(),
        client_name: "Primary".to_string(),
        client_type: "nzbget".to_string(),
        state: DownloadQueueState::Queued,
        progress_percent: 0,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: None,
        downloaded_bytes: None,
        remaining_seconds: None,
        queued_at: None,
        last_updated_at: None,
        attention_required: false,
        attention_reason_code: None,
        attention_reason: None,
        download_client_item_id: "episode-one-active".to_string(),
        download_id: None,
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        source_provider: None,
        is_scryer_origin: true,
        tracked_state: None,
        tracked_status: None,
        tracked_status_messages: Vec::new(),
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    }];

    app.run_background_acquisition_cycle_once().await;

    // An active initial acquisition owns its empty episode scope. The sibling
    // episode remains independent and may still be searched.
    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        !searches
            .iter()
            .any(|search| search.season == Some(1) && search.episode == Some(1)),
        "the scope with a download in flight was searched again: {searches:?}"
    );
    assert!(
        searches
            .iter()
            .any(|search| search.season == Some(2) && search.episode == Some(1)),
        "and its sibling is unaffected: {searches:?}"
    );

    assert!(
        !download_submissions
            .store
            .lock()
            .await
            .iter()
            .any(
                |submission| submission.download_client_item_id != "episode-one-active"
                    && matches!(
                        &submission.scope,
                        SubmissionScope::Episode { episode_id } if *episode_id == episode_one.id
                    )
            ),
        "an equal release must not be grabbed beside the one already downloading"
    );
}

#[tokio::test]
async fn acquisition_cycle_collection_submission_blocks_same_season_only() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Season Pack Blocking Scope".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let season_one = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("2".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season one");

    let season_two = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "2".to_string(),
            label: Some("Season 2".to_string()),
            ordered_path: None,
            narrative_order: Some("2".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season two");

    for (collection, season_number, episode_number, label) in [
        (&season_one, "1", "1", "S01E01"),
        (&season_one, "1", "2", "S01E02"),
        (&season_two, "2", "1", "S02E01"),
    ] {
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(collection.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(episode_number.to_string()),
                season_number: Some(season_number.to_string()),
                episode_label: Some(label.to_string()),
                title: Some(label.to_string()),
                air_date: Some("2024-01-01".to_string()),
                duration_seconds: Some(1_440),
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
            })
            .await
            .expect("create episode");

        wanted_items
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: Id::new().0,
                title_id: title.id.clone(),
                title_name: Some(title.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: Some(episode.id.clone()),
                collection_id: None,
                series_movie_link_id: None,
                season_number: Some(season_number.to_string()),
                episode_number: None,
                media_type: "episode".to_string(),
                last_search_at: None,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: None,
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed due episode wanted item");
    }

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "anime".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "season-one-pack".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Season.Pack.Blocking.Scope.S01.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Collection {
                collection_id: season_one.id.clone(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record active season pack submission");

    *download_client.queue_items.lock().await = vec![DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        id: "season-one-pack".to_string(),
        title_id: Some(title.id.clone()),
        episode_id: None,
        title_name: title.name.clone(),
        facet: Some("anime".to_string()),
        category: None,
        client_id: "primary".to_string(),
        client_name: "Primary".to_string(),
        client_type: "nzbget".to_string(),
        state: DownloadQueueState::Queued,
        progress_percent: 0,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: None,
        downloaded_bytes: None,
        remaining_seconds: None,
        queued_at: None,
        last_updated_at: None,
        attention_required: false,
        attention_reason_code: None,
        attention_reason: None,
        download_client_item_id: "season-one-pack".to_string(),
        download_id: None,
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        source_provider: None,
        is_scryer_origin: true,
        tracked_state: None,
        tracked_status: None,
        tracked_status_messages: Vec::new(),
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    }];

    app.run_background_acquisition_cycle_once().await;

    // An active initial season pack owns every empty scope in its season. The
    // neighbouring season remains independent and may still be searched.
    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        !searches.iter().any(|search| search.season == Some(1)),
        "the season with a pack in flight was searched again: {searches:?}"
    );
    assert!(
        searches
            .iter()
            .any(|search| search.season == Some(2) && search.episode == Some(1)),
        "and the neighbouring season is unaffected: {searches:?}"
    );
}

#[tokio::test]
async fn acquisition_cycle_submits_one_hundred_episode_fallbacks_after_empty_pack_pass() {
    struct AutoGrabSeasonPackIndexerClient {
        searches: Arc<Mutex<Vec<RecordedIndexerSearch>>>,
    }

    #[async_trait]
    impl IndexerClient for AutoGrabSeasonPackIndexerClient {
        async fn search(
            &self,
            query: String,
            _ids: std::collections::HashMap<String, String>,
            _category: Option<String>,
            _facet: Option<String>,
            _id_search_facet: Option<String>,
            _newznab_categories: Option<Vec<String>>,
            _indexer_routing: Option<IndexerRoutingPlan>,
            _mode: SearchMode,
            _operation: IndexerErrorOperation,
            season: Option<u32>,
            episode: Option<u32>,
            _absolute_episode: Option<u32>,
            _year: Option<i32>,
            _tagged_aliases: Vec<TaggedAlias>,
            _learning_context: Option<crate::IndexerSearchLearningContext>,
            _cancel_token: tokio_util::sync::CancellationToken,
        ) -> AppResult<IndexerSearchResponse> {
            self.searches.lock().await.push(RecordedIndexerSearch {
                query: query.clone(),
                season,
                episode,
            });
            if episode.is_none() {
                return Ok(IndexerSearchResponse {
                    next_cursor: None,
                    completion: crate::IndexerSearchCompletion::Complete,

                    indexer_outcomes: Vec::new(),
                    results: Vec::new(),
                    api_current: None,
                    api_max: None,
                    grab_current: None,
                    grab_max: None,
                });
            }

            let release_title = match (season, episode) {
                (Some(_season), Some(_episode)) => format!("{query}.1080p.WEB-DL"),
                (Some(season), None) => {
                    let season_token = format!(" S{season:02}");
                    let base_query = query.trim_suffix(&season_token);
                    format!("{base_query} Season {season} - (1 - 2) [Typis]")
                }
                (None, _) => format!("{query}.2024.1080p.WEB-DL"),
            };
            let parsed_release_metadata = match (season, episode) {
                (Some(season), None) => {
                    let mut parsed = crate::parse_release_metadata(&release_title);
                    let mut episode_metadata = parsed.episode.unwrap_or_default();
                    episode_metadata.season = Some(season);
                    episode_metadata.full_season = true;
                    episode_metadata.release_type = crate::ParsedEpisodeReleaseType::SeasonPack;
                    parsed.episode = Some(crate::ParsedEpisodeMetadata { ..episode_metadata });
                    parsed
                }
                _ => crate::parse_release_metadata(&release_title),
            };
            let release_slug = release_title.replace([' ', '/'], ".");

            Ok(IndexerSearchResponse {
                next_cursor: None,
                completion: crate::IndexerSearchCompletion::Complete,

                indexer_outcomes: Vec::new(),
                results: vec![IndexerSearchResult {
                    http: None,
                    indexer_id: None,
                    source: "nzbgeek".into(),
                    title: release_title.clone(),
                    link: Some(format!("https://example.invalid/info/{release_slug}")),
                    download_url: Some(format!(
                        "https://example.invalid/download/{release_slug}.nzb"
                    )),
                    source_kind: Some(DownloadSourceKind::NzbFile),
                    size_bytes: None,
                    published_at: Some("1970-01-01T00:00:00Z".into()),
                    thumbs_up: None,
                    thumbs_down: None,
                    indexer_languages: None,
                    indexer_subtitles: None,
                    indexer_grabs: None,
                    password_hint: None,
                    parsed_release_metadata: Some(Box::new(parsed_release_metadata)),
                    quality_profile_decision: Some(
                        crate::quality::profile::QualityProfileDecision {
                            release_score: 100,
                            scoring_log: Vec::new(),
                            allowed: true,
                            block_codes: Vec::new(),
                            preference_score: 100,
                            tier_index: Some(0),
                            size_fit_penalty: 0,
                            revision_preference: 0,
                            language: Default::default(),
                            decision_pipeline: Default::default(),
                            decided_by: None,
                        },
                    ),
                    extra: Default::default(),
                    response_attributes: Default::default(),
                    guid: Some(format!("guid-{release_slug}")),
                    info_url: Some(format!("https://example.invalid/info/{release_slug}")),
                    provenance: None,
                    auto_eligible: Some(true),
                    auto_decision_code: None,
                    auto_decision_summary: None,
                    candidate_token: None,
                    queue_scope: None,
                    coverage_scope: None,
                    release_listing_json: None,
                }],
                api_current: None,
                api_max: None,
                grab_current: None,
                grab_max: None,
            })
        }
    }

    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let recorded_searches = Arc::new(Mutex::new(Vec::new()));
    let indexer_client: Arc<dyn IndexerClient> = Arc::new(AutoGrabSeasonPackIndexerClient {
        searches: recorded_searches.clone(),
    });
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    app.create_download_client_config(
        &user,
        NewDownloadClientConfig {
            name: "NZBGet".to_string(),
            client_type: "nzbget".to_string(),
            config_json: "{}".to_string(),
            client_priority: 1,
            is_enabled: true,
            proxy_config_id: None,
        },
    )
    .await
    .expect("create download client config");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Emberfall".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("100".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");

    let mut wanted_ids = Vec::new();
    for episode_number in 1..=100 {
        let episode_number = episode_number.to_string();
        let label = format!("S01E{episode_number:0>2}");
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(episode_number.clone()),
                season_number: Some("1".to_string()),
                episode_label: Some(label.clone()),
                title: Some(label),
                air_date: Some("2024-01-01".to_string()),
                duration_seconds: Some(1_440),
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
            })
            .await
            .expect("create episode");

        let wanted_id = Id::new().0;
        wanted_ids.push(wanted_id.clone());
        wanted_items
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: wanted_id,
                title_id: title.id.clone(),
                title_name: Some(title.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: Some(episode.id.clone()),
                collection_id: Some(season.id.clone()),
                series_movie_link_id: None,
                season_number: Some("1".to_string()),
                episode_number: Some(episode_number),
                media_type: "episode".to_string(),
                last_search_at: None,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: None,
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed due wanted item");
    }

    // One cycle is one default 60-second poll tick, so completing all 100 here
    // is stronger than the five-simulated-minute throughput requirement.
    app.run_background_acquisition_cycle_once().await;

    let searches = recorded_searches.lock().await.clone();
    assert!(
        searches
            .iter()
            .any(|search| search.season == Some(1) && search.episode.is_none())
    );
    let submitted_titles = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert_eq!(
        submitted_titles.len(),
        100,
        "searches: {searches:?}; submitted: {submitted_titles:?}"
    );
    for episode_number in 1..=100 {
        let expected_title = format!("Emberfall S01E{episode_number:02}.1080p.WEB-DL");
        assert!(
            submitted_titles.contains(&expected_title),
            "missing episode submission {expected_title}"
        );
    }

    let submissions = download_submissions.store.lock().await.clone();
    assert!(!submissions.is_empty());

    let wanted_store = wanted_items.store.lock().await.clone();
    for wanted_id in wanted_ids {
        let wanted = wanted_store
            .iter()
            .find(|wanted| wanted.id == wanted_id)
            .expect("wanted item exists");
        assert_eq!(wanted.status, AcquisitionScopeStatus::Grabbed);
        let grabbed_release: serde_json::Value = serde_json::from_str(
            wanted
                .grabbed_release
                .as_deref()
                .expect("grabbed release recorded"),
        )
        .expect("grabbed release should parse");
        let episode_number = wanted
            .episode_number
            .as_deref()
            .and_then(|value| value.parse::<u32>().ok())
            .expect("wanted episode number should be numeric");
        let expected_title = format!("Emberfall S01E{episode_number:02}.1080p.WEB-DL");
        assert_eq!(
            grabbed_release["title"].as_str(),
            Some(expected_title.as_str())
        );
        assert_ne!(grabbed_release["season_pack"].as_bool(), Some(true));
    }
}

async fn seed_series_pack_scope_fixture(
    indexer_client: Arc<TrackingIndexerClient>,
) -> (
    AppUseCase,
    Title,
    Arc<TrackingIndexerClient>,
    Vec<(u32, String)>,
) {
    seed_series_pack_scope_fixture_with_persisted_seasons(indexer_client, &[1, 2, 3, 4, 5]).await
}

async fn seed_series_pack_scope_fixture_with_persisted_seasons(
    indexer_client: Arc<TrackingIndexerClient>,
    persisted_seasons: &[u32],
) -> (
    AppUseCase,
    Title,
    Arc<TrackingIndexerClient>,
    Vec<(u32, String)>,
) {
    seed_series_pack_scope_fixture_with_download_client(
        indexer_client,
        persisted_seasons,
        Arc::new(StubDownloadClient::default().with_unique_job_ids()),
    )
    .await
}

async fn seed_series_pack_scope_fixture_with_download_client(
    indexer_client: Arc<TrackingIndexerClient>,
    persisted_seasons: &[u32],
    download_client: Arc<StubDownloadClient>,
) -> (
    AppUseCase,
    Title,
    Arc<TrackingIndexerClient>,
    Vec<(u32, String)>,
) {
    seed_series_scope_fixture(indexer_client, persisted_seasons, download_client, 5, 1).await
}

/// A monitored series of `season_count` seasons of `episodes_per_season`
/// aired episodes each, with a wanted row for every episode of each season in
/// `persisted_seasons`. Returns each episode as `(season, episode id)`.
async fn seed_series_scope_fixture(
    indexer_client: Arc<TrackingIndexerClient>,
    persisted_seasons: &[u32],
    download_client: Arc<StubDownloadClient>,
    season_count: u32,
    episodes_per_season: u32,
) -> (
    AppUseCase,
    Title,
    Arc<TrackingIndexerClient>,
    Vec<(u32, String)>,
) {
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client,
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        indexer_client.clone(),
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Series Pack Scope".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create series-pack title");

    let mut episode_ids = Vec::new();
    for season_number in 1..=season_count {
        let season = app
            .services
            .catalog
            .shows
            .create_collection(Collection {
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_type: CollectionType::Season,
                collection_index: season_number.to_string(),
                label: Some(format!("Season {season_number}")),
                ordered_path: None,
                narrative_order: Some(season_number.to_string()),
                first_episode_number: Some("1".to_string()),
                last_episode_number: Some(episodes_per_season.to_string()),
                monitored: true,
                created_at: Utc::now(),
            })
            .await
            .expect("create series-pack season");
        for episode_number in 1..=episodes_per_season {
            let episode = app
                .services
                .catalog
                .shows
                .create_episode(Episode {
                    layout: None,
                    id: Id::new().0,
                    title_id: title.id.clone(),
                    collection_id: Some(season.id.clone()),
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: Some(episode_number.to_string()),
                    season_number: Some(season_number.to_string()),
                    episode_label: Some(format!("S{season_number:02}E{episode_number:02}")),
                    title: Some(format!("S{season_number:02}E{episode_number:02}")),
                    air_date: Some("2024-01-01".to_string()),
                    duration_seconds: Some(1_440),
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
                })
                .await
                .expect("create series-pack episode");
            if persisted_seasons.contains(&season_number) {
                wanted_items
                    .upsert_acquisition_scope_state(&AcquisitionScopeState {
                        id: Id::new().0,
                        title_id: title.id.clone(),
                        title_name: Some(title.name.clone()),
                        title_slug: None,
                        title_facet: None,
                        library_id: None,
                        library_name: None,
                        library_slug: None,
                        episode_id: Some(episode.id.clone()),
                        collection_id: Some(season.id.clone()),
                        series_movie_link_id: None,
                        season_number: Some(season_number.to_string()),
                        episode_number: Some(episode_number.to_string()),
                        media_type: "episode".to_string(),
                        last_search_at: None,
                        status: AcquisitionScopeStatus::Wanted,
                        grabbed_release: None,
                        landed_bar: None,
                        latest_release_decision: None,
                        mismatch_recovery_eligible: false,
                        profile_slot: scryer_domain::ProfileSlot::main(),
                        created_at: Utc::now().to_rfc3339(),
                        updated_at: Utc::now().to_rfc3339(),
                    })
                    .await
                    .expect("seed series-pack wanted episode");
            }
            episode_ids.push((season_number, episode.id));
        }
    }

    (app, title, indexer_client, episode_ids)
}

/// The episode searches issued so far, in order, as `(season, episode)`: one
/// entry per search, however many query forms it sent.
///
/// An episode search hands every query form (`SxxEyy`, `Sxx`, ...) to the
/// indexer client in one call, and the real client folds them into one request
/// per strategy tier. This stand-in records each form as its own call, so the
/// forms are grouped back by the search session that sent them.
async fn episode_searches(indexer_client: &TrackingIndexerClient) -> Vec<(u32, u32)> {
    let searches = indexer_client.searches.lock().await;
    let contexts = indexer_client.learning_contexts.lock().await;
    assert_eq!(
        searches.len(),
        contexts.len(),
        "every recorded query carries its learning context"
    );
    let mut sessions = HashSet::new();
    searches
        .iter()
        .zip(contexts.iter())
        .filter_map(|(search, context)| {
            let scope = (search.season?, search.episode?);
            let session = context
                .as_ref()
                .expect("a background episode search carries its learning context")
                .search_session_id
                .clone();
            sessions.insert(session).then_some(scope)
        })
        .collect()
}

/// A walk whose time is up stops inside the title it is walking, not only
/// between titles, and the next walk picks the title up at its first unwalked
/// scope instead of starting it over. A spent budget still gets one scope of
/// the title in per walk, so the backlog keeps moving.
#[tokio::test]
async fn a_walk_out_of_time_stops_inside_a_title_and_the_next_walk_resumes_at_its_next_scope() {
    use crate::acquisition_workflow::WalkStopReason;
    let indexer_client = Arc::new(TrackingIndexerClient::default().returning_no_results());
    let (app, _, indexer_client, _) = seed_series_pack_scope_fixture(indexer_client).await;

    for season in 1..=4u32 {
        let before = episode_searches(&indexer_client).await.len();
        let outcome = app
            .run_background_acquisition_cycle_with_budget_once(std::time::Duration::ZERO)
            .await;
        assert_eq!(outcome.titles_walked, 1, "walk {season}");
        assert_eq!(
            outcome.titles_stopped_midway, 1,
            "walk {season} stops the title before its last scope"
        );
        assert_eq!(
            outcome.stop,
            Some(WalkStopReason::Deadline),
            "walk {season}"
        );
        assert_eq!(
            episode_searches(&indexer_client).await[before..].to_vec(),
            vec![(season, 1)],
            "walk {season} searches only the first scope the earlier walks did not reach"
        );
    }

    // The fifth walk reaches the title's last scope, so nothing is left over.
    let before = episode_searches(&indexer_client).await.len();
    let last = app
        .run_background_acquisition_cycle_with_budget_once(std::time::Duration::ZERO)
        .await;
    assert_eq!(last.titles_stopped_midway, 0);
    assert_eq!(last.stop, None);
    assert_eq!(
        episode_searches(&indexer_client).await[before..].to_vec(),
        vec![(5, 1)]
    );
    assert_eq!(
        episode_searches(&indexer_client).await,
        (1..=5).map(|season| (season, 1)).collect::<Vec<_>>(),
        "every scope is searched exactly once across the walks"
    );
}

/// A title with more scopes than one walk's search budget stops once it has
/// spent the budget, even with time to spare, and the next walk searches the
/// rest of it and nothing it already searched.
#[tokio::test]
async fn a_title_stops_at_its_search_budget_and_the_next_walk_searches_the_rest() {
    use crate::acquisition_workflow::{BACKGROUND_TITLE_WALK_QUERY_BUDGET, WalkStopReason};
    let episode_count = BACKGROUND_TITLE_WALK_QUERY_BUDGET as u32 + 5;
    let indexer_client = Arc::new(TrackingIndexerClient::default().returning_no_results());
    let (app, _, indexer_client, _) = seed_series_scope_fixture(
        indexer_client,
        &[1],
        Arc::new(StubDownloadClient::default().with_unique_job_ids()),
        1,
        episode_count,
    )
    .await;

    let first = app.run_background_acquisition_cycle_once().await;
    assert_eq!(first.titles_walked, 1);
    assert_eq!(first.titles_stopped_midway, 1);
    assert_eq!(first.stop, Some(WalkStopReason::QueryBudget));
    assert_eq!(first.indexer_queries, BACKGROUND_TITLE_WALK_QUERY_BUDGET);
    let first_episodes = episode_searches(&indexer_client).await;
    let reached = first_episodes.len() as u32;
    assert!(
        (1..episode_count).contains(&reached),
        "the budget stops the title part-way: {first_episodes:?}"
    );
    assert_eq!(
        first_episodes,
        (1..=reached)
            .map(|episode| (1, episode))
            .collect::<Vec<_>>(),
        "the title is walked in episode order up to where it stopped"
    );

    let second = app.run_background_acquisition_cycle_once().await;
    assert_eq!(second.titles_stopped_midway, 0);
    assert_eq!(second.stop, None);
    assert_eq!(
        episode_searches(&indexer_client).await[first_episodes.len()..].to_vec(),
        (reached + 1..=episode_count)
            .map(|episode| (1, episode))
            .collect::<Vec<_>>(),
        "the next walk searches exactly the scopes the first did not reach"
    );
}

fn series_pack_anchor_standby(
    title: &Title,
    wanted_item_id: &str,
    release_title: &str,
) -> PendingRelease {
    let release_guid = format!("anchor-standby-{wanted_item_id}");
    PendingRelease {
        http_release: None,
        id: Id::new().0,
        wanted_item_id: wanted_item_id.to_string(),
        title_id: title.id.clone(),
        release_title: release_title.to_string(),
        release_url: Some("https://example.invalid/anchor-standby.nzb".to_string()),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        release_size_bytes: None,
        release_score: 100,
        scoring_log_json: None,
        indexer_source: Some("nzbgeek".to_string()),
        indexer_id: None,
        release_guid: Some(release_guid.clone()),
        added_at: "2026-01-01T00:00:00Z".to_string(),
        last_observed_at: "2026-01-01T00:00:00Z".to_string(),
        delay_until: "2026-01-01T00:00:00Z".to_string(),
        status: PendingReleaseStatus::Standby,
        grabbed_at: None,
        source_password: None,
        published_at: None,
        info_hash: None,
        seed_minimums: Default::default(),
        seeders: None,
        release_identity: format!("guid:nzbgeek:{}", release_guid.to_ascii_lowercase()),
        coverage_identity: format!("scope:{wanted_item_id}"),
        role: crate::types::PendingReleaseRole::Fallback,
        last_decision_code: None,
        release_age_unknown: false,
        release_listing_json: None,
        profile_slot: scryer_domain::ProfileSlot::main(),
    }
}

#[tokio::test]
async fn exhausted_series_pack_search_restores_anchor_episode_standby_rows() {
    let download_client = Arc::new(StubDownloadClient::default().with_unique_job_ids());
    download_client
        .set_submit_error(Some(StubSubmitError::Rejected(
            "series pack unavailable".to_string(),
        )))
        .await;
    let pack_title = "Series.Pack.Scope.S01-S04.1080p.WEB-DL-PACK".to_string();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_title_pack_titles([pack_title])
            .failing_scoped_queries(),
    );
    let (app, title, _, _) = seed_series_pack_scope_fixture_with_download_client(
        indexer_client,
        &[1, 2, 3, 4, 5],
        download_client,
    )
    .await;
    let anchor_episode_id = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list series-pack episodes")
        .into_iter()
        .find(|episode| {
            episode.episode_type == scryer_domain::EpisodeType::Standard
                && episode.monitored
                && episode.air_date.as_deref() == Some("2024-01-01")
        })
        .map(|episode| episode.id)
        .expect("series-pack anchor exists");
    let mut anchor = app
        .services
        .workflow
        .acquisition_scope_states
        .get_acquisition_scope_state_for_title(&title.id, Some(&anchor_episode_id))
        .await
        .expect("load anchor state")
        .expect("anchor state exists");
    // The episode lane normally walks this row before the title lane. Keep it
    // out of that first walk so this test exercises the pack lane's own
    // delete-and-exhaust path.
    anchor.status = AcquisitionScopeStatus::Grabbed;
    app.services
        .workflow
        .acquisition_scope_states
        .upsert_acquisition_scope_state(&anchor)
        .await
        .expect("hold anchor outside the episode standby walk");
    let original = series_pack_anchor_standby(
        &title,
        &anchor.id,
        "Series.Pack.Scope.S01E01.1080p.WEB-DL-ORIGINAL",
    );
    app.services
        .workflow
        .pending_releases
        .insert_pending_release(&original)
        .await
        .expect("seed anchor standby");

    app.run_background_acquisition_cycle_once().await;

    let standby = app
        .services
        .workflow
        .pending_releases
        .list_standby_pending_releases_for_wanted_item(&anchor.id)
        .await
        .expect("load restored anchor standby");
    assert_eq!(standby.len(), 1);
    let restored = standby.first().expect("restored standby exists");
    assert_eq!(restored.id, original.id);
    assert_eq!(restored.release_title, original.release_title);
    assert_eq!(restored.wanted_item_id, original.wanted_item_id);
}

#[tokio::test]
async fn in_flight_series_episodes_count_as_owned_for_the_pack_ratio_gate() {
    let pack_title = "Series.Pack.Scope.S01-S02.1080p.WEB-DL-PACK".to_string();
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_title_pack_titles([pack_title.clone()]));
    let (app, title, _, episode_ids) = seed_series_pack_scope_fixture(indexer_client).await;
    let season_one_collection_id = app
        .services
        .catalog
        .shows
        .get_episode_by_id(
            episode_ids
                .iter()
                .find(|(season, _)| *season == 1)
                .map(|(_, episode_id)| episode_id)
                .expect("season one episode exists"),
        )
        .await
        .expect("load season one episode")
        .and_then(|episode| episode.collection_id)
        .expect("season one collection exists");
    let mut season_one_episode_ids = episode_ids
        .iter()
        .filter(|(season, _)| *season == 1)
        .map(|(_, episode_id)| episode_id.clone())
        .collect::<Vec<_>>();
    for episode_number in 2..=4 {
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season_one_collection_id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(episode_number.to_string()),
                season_number: Some("1".to_string()),
                episode_label: Some(format!("S01E{episode_number:02}")),
                title: Some(format!("S01E{episode_number:02}")),
                air_date: Some("2024-01-01".to_string()),
                duration_seconds: Some(1_440),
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
            })
            .await
            .expect("create additional season one episode");
        season_one_episode_ids.push(episode.id);
    }
    for (season, episode_id) in episode_ids.iter().filter(|(season, _)| *season >= 3) {
        let file_id = app
            .services
            .library
            .media_files
            .insert_media_file(&crate::InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: format!("/library/Series Pack Scope/S{season:02}E01.mkv"),
                size_bytes: 1_000_000,
                role: crate::MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("seed owned episode file");
        app.services
            .library
            .media_files
            .link_file_to_episode(&file_id, episode_id)
            .await
            .expect("link owned episode file");
    }
    let active_submission = DownloadSubmission {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        title_id: title.id.clone(),
        purpose: crate::DownloadSubmissionPurpose::Standard,
        facet: "anime".to_string(),
        download_client_id: Some("primary".to_string()),
        download_client_type: "nzbget".to_string(),
        download_client_item_id: "season-one-active".to_string(),
        source_hint: None,
        source_provider_id: None,
        source_provider_name: None,
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some("Series.Pack.Scope.S01.1080p.WEB-DL".to_string()),
        info_hash: None,
        release_size_bytes: None,
        request_signature: None,
        scope: SubmissionScope::EpisodeSet {
            episode_ids: season_one_episode_ids,
        },
        release_listing_json: None,
        profile_slot: scryer_domain::ProfileSlot::main(),
    };
    let active_identity = ClientJobLocator::from_submission(&active_submission);
    app.services
        .workflow
        .download_submissions
        .record_submission(active_submission)
        .await
        .expect("record active season one submission");
    app.services
        .workflow
        .download_submissions
        .update_tracked_state(
            &active_identity,
            TrackedDownloadState::ImportPending.as_str(),
        )
        .await
        .expect("mark season one submission active");

    app.run_background_acquisition_cycle_once().await;

    let submissions = app
        .services
        .workflow
        .download_submissions
        .list_for_title(&title.id)
        .await
        .expect("list title submissions");
    assert!(
        !submissions
            .iter()
            .any(|submission| submission.source_title.as_deref() == Some(pack_title.as_str())),
        "the in-flight S01 scope leaves only one of eight episodes missing: {submissions:?}"
    );
}

#[tokio::test]
async fn series_pack_candidate_overlapping_an_earlier_cycle_claim_is_not_submitted() {
    let pack_title = "Series.Pack.Scope.S01-S02.1080p.WEB-DL-PACK".to_string();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_title_pack_titles([pack_title.clone()])
            .failing_scoped_queries(),
    );
    let (app, title, _, episode_ids) =
        seed_series_pack_scope_fixture_with_persisted_seasons(indexer_client, &[1, 2]).await;
    let mut recovered_releases = Vec::new();
    for season in 1..=2 {
        let episode_id = episode_ids
            .iter()
            .find(|(candidate_season, _)| *candidate_season == season)
            .map(|(_, episode_id)| episode_id)
            .expect("claimed season episode exists");
        let wanted = app
            .services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_for_title(&title.id, Some(episode_id))
            .await
            .expect("load claimed season wanted state")
            .expect("claimed season wanted state exists");
        let recovered = series_pack_anchor_standby(
            &title,
            &wanted.id,
            &format!("Series.Pack.Scope.S{season:02}E01.1080p.WEB-DL-RECOVERY"),
        );
        app.services
            .workflow
            .pending_releases
            .insert_pending_release(&recovered)
            .await
            .expect("seed recovered episode standby");
        recovered_releases.push(recovered);
    }

    app.run_background_acquisition_cycle_once().await;

    let submissions = app
        .services
        .workflow
        .download_submissions
        .list_for_title(&title.id)
        .await
        .expect("list title submissions");
    assert!(submissions.iter().any(|submission| {
        submission
            .source_title
            .as_deref()
            .is_some_and(|source_title| {
                recovered_releases
                    .iter()
                    .any(|recovered| recovered.release_title == source_title)
            })
    }));
    assert!(
        !submissions
            .iter()
            .any(|submission| submission.source_title.as_deref() == Some(pack_title.as_str())),
        "the S01-S02 pack overlaps S01 recovered earlier in this cycle"
    );
}

/// Between walks the tick reads the download clients and stops: it derives no
/// targets, walks no title and queries no indexer. The walk that follows does.
#[tokio::test]
async fn failure_check_pass_does_not_walk_until_the_full_pass() {
    let pack_title = "Series.Pack.Scope.S01-S04.1080p.WEB-DL-PACK".to_string();
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_title_pack_titles([pack_title]));
    let (app, _title, indexer_client, _episode_ids) =
        seed_series_pack_scope_fixture(indexer_client).await;

    let between_walks = app
        .run_background_acquisition_pass_once(
            crate::acquisition_workflow::BackgroundAcquisitionPass::FailureCheckOnly,
        )
        .await;
    assert_eq!(between_walks.targets_derived, 0);
    assert_eq!(between_walks.titles_walked, 0);
    assert!(
        indexer_client.searches.lock().await.is_empty(),
        "the tick between walks must not search"
    );

    let walk = app
        .run_background_acquisition_pass_once(
            crate::acquisition_workflow::BackgroundAcquisitionPass::Full,
        )
        .await;
    assert!(walk.targets_derived > 0);
    assert_eq!(walk.titles_walked, 1);
    assert!(!indexer_client.searches.lock().await.is_empty());
}

/// A scope re-opened by failure handling outside the pass (the download
/// lifecycle's own failure processing) is walked on the next tick, not left
/// for the next scheduled walk; the walk consumes the request.
#[tokio::test]
async fn failure_check_pass_walks_when_failure_handling_reopened_a_scope() {
    let pack_title = "Series.Pack.Scope.S01-S04.1080p.WEB-DL-PACK".to_string();
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_title_pack_titles([pack_title]));
    let (app, _title, indexer_client, _episode_ids) =
        seed_series_pack_scope_fixture(indexer_client).await;
    let reopened = &app.runtime.acquisition.scope_reopened_since_walk;
    reopened.store(true, std::sync::atomic::Ordering::SeqCst);

    let walk = app
        .run_background_acquisition_pass_once(
            crate::acquisition_workflow::BackgroundAcquisitionPass::FailureCheckOnly,
        )
        .await;
    assert_eq!(walk.titles_walked, 1);
    assert!(!indexer_client.searches.lock().await.is_empty());
    assert!(!reopened.load(std::sync::atomic::Ordering::SeqCst));

    let searches_after_walk = indexer_client.searches.lock().await.len();
    let between_walks = app
        .run_background_acquisition_pass_once(
            crate::acquisition_workflow::BackgroundAcquisitionPass::FailureCheckOnly,
        )
        .await;
    assert_eq!(between_walks.titles_walked, 0);
    assert_eq!(
        indexer_client.searches.lock().await.len(),
        searches_after_walk
    );
}

#[tokio::test]
async fn acquisition_intervals_default_to_one_minute_checks_and_five_minute_walks() {
    let (app, _) = bootstrap();
    let settings = app
        .acquisition_settings()
        .await
        .expect("acquisition settings load");
    assert_eq!(settings.poll_interval_seconds, 60);
    assert_eq!(settings.walk_interval_seconds, 300);
}

#[tokio::test]
async fn multi_season_series_pack_claims_only_its_episode_set_and_leaves_later_seasons_active() {
    let pack_title = "Series.Pack.Scope.S01-S04.1080p.WEB-DL-PACK".to_string();
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_title_pack_titles([pack_title.clone()]));
    let (app, title, indexer_client, episode_ids) =
        seed_series_pack_scope_fixture(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        searches
            .iter()
            .filter(|search| search.season.is_none() && search.episode.is_none())
            .count(),
        1,
        "the title pack lane must query a show only once per cycle"
    );
    assert!(
        searches
            .iter()
            .any(|search| search.season == Some(5) && search.episode == Some(1)),
        "S01-S04 may not suppress the uncovered S05 episode lane: {searches:?}"
    );

    let submissions = app
        .services
        .workflow
        .download_submissions
        .list_for_title(&title.id)
        .await
        .expect("list exact-scope submissions");
    let states = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids(std::slice::from_ref(&title.id))
        .await
        .expect("list exact-scope states");
    let series_submission = submissions
        .iter()
        .find(|submission| submission.source_title.as_deref() == Some(pack_title.as_str()))
        .unwrap_or_else(|| {
            panic!("series pack submission exists: {submissions:#?}; states: {states:#?}")
        });
    let expected_pack_ids = episode_ids
        .iter()
        .filter(|(season, _)| *season <= 4)
        .map(|(_, episode_id)| episode_id.clone())
        .collect::<HashSet<_>>();
    let SubmissionScope::EpisodeSet {
        episode_ids: submitted_episode_ids,
    } = &series_submission.scope
    else {
        panic!("series pack must submit an exact EpisodeSet scope");
    };
    assert_eq!(
        submitted_episode_ids
            .iter()
            .cloned()
            .collect::<HashSet<_>>(),
        expected_pack_ids
    );
    let season_five_episode_id = episode_ids
        .iter()
        .find(|(season, _)| *season == 5)
        .map(|(_, episode_id)| episode_id)
        .expect("season five episode exists");
    assert!(submissions.iter().any(|submission| {
        matches!(
            &submission.scope,
            SubmissionScope::Episode { episode_id } if episode_id == season_five_episode_id
        )
    }));
}

#[tokio::test]
async fn a_disjoint_series_pack_is_anchored_inside_its_own_episode_set() {
    let pack_title = "Series.Pack.Scope.S03-S04.1080p.WEB-DL-PACK".to_string();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_title_pack_titles([pack_title])
            .failing_scoped_queries(),
    );
    let (app, title, _, episode_ids) =
        seed_series_pack_scope_fixture_with_persisted_seasons(indexer_client, &[1]).await;

    app.run_background_acquisition_cycle_once().await;

    let states = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids(std::slice::from_ref(&title.id))
        .await
        .expect("list exact-scope states");
    let state_for_season = |season| {
        let episode_id = episode_ids
            .iter()
            .find(|(candidate_season, _)| *candidate_season == season)
            .map(|(_, episode_id)| episode_id)
            .expect("fixture season exists");
        states
            .iter()
            .find(|state| state.episode_id.as_ref() == Some(episode_id))
    };

    assert_eq!(
        state_for_season(1).map(|state| state.status),
        Some(AcquisitionScopeStatus::Wanted)
    );
    assert!(state_for_season(2).is_none());
    assert_eq!(
        state_for_season(3).map(|state| state.status),
        Some(AcquisitionScopeStatus::Grabbed)
    );
    assert!(state_for_season(4).is_none());
}

#[tokio::test]
async fn series_pack_grab_persists_the_ranked_runner_up_in_shared_standby() {
    let pack_titles = [
        "Series.Pack.Scope.S01-S04.1080p.WEB-DL-PACKA".to_string(),
        "Series.Pack.Scope.S01-S04.1080p.WEB-DL-PACKB".to_string(),
        "Series.Pack.Scope.S01-S04.1080p.WEB-DL-PACKC".to_string(),
    ];
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_title_pack_titles(pack_titles.clone()));
    let (app, title, _, _) = seed_series_pack_scope_fixture(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;

    let submissions = app
        .services
        .workflow
        .download_submissions
        .list_for_title(&title.id)
        .await
        .expect("list series-pack submissions");
    let submitted_pack = submissions
        .iter()
        .filter_map(|submission| submission.source_title.as_deref())
        .find(|release_title| pack_titles.iter().any(|title| title == release_title))
        .expect("one series pack should be submitted");
    let mut standby = app
        .services
        .workflow
        .pending_releases
        .list_standby_pending_releases_for_title(&title.id)
        .await
        .expect("list saved series-pack candidates");
    standby.sort_by(|left, right| left.added_at.cmp(&right.added_at));

    assert_eq!(submitted_pack, pack_titles[0]);
    assert_eq!(standby.len(), 2, "the untried runner-ups must be durable");
    assert_eq!(standby[0].release_title, pack_titles[1]);
    assert_eq!(standby[1].release_title, pack_titles[2]);
}

#[tokio::test]
async fn overlapping_series_pack_standby_waits_while_a_disjoint_pack_can_run() {
    let pack_titles = [
        "Series.Pack.Scope.S01-S02.1080p.WEB-DL-PACKA".to_string(),
        "Series.Pack.Scope.S02-S03.1080p.WEB-DL-PACKB".to_string(),
        "Series.Pack.Scope.S03-S04.1080p.WEB-DL-PACKC".to_string(),
    ];
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_title_pack_titles(pack_titles.clone()));
    let (app, title, _, _) = seed_series_pack_scope_fixture(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;

    let submissions = app
        .services
        .workflow
        .download_submissions
        .list_for_title(&title.id)
        .await
        .expect("list series-pack submissions");
    let submitted_titles = submissions
        .iter()
        .filter_map(|submission| submission.source_title.as_deref())
        .collect::<HashSet<_>>();
    assert!(submitted_titles.contains(pack_titles[0].as_str()));
    assert!(!submitted_titles.contains(pack_titles[1].as_str()));
    assert!(submitted_titles.contains(pack_titles[2].as_str()));

    let standby = app
        .services
        .workflow
        .pending_releases
        .list_standby_pending_releases_for_title(&title.id)
        .await
        .expect("list overlapping standby");
    assert!(
        standby
            .iter()
            .any(|pending| pending.release_title == pack_titles[1]),
        "the overlapping candidate stays saved for failure recovery"
    );
}

#[tokio::test]
async fn one_missing_episode_does_not_trigger_the_series_pack_title_lane() {
    let indexer_client = Arc::new(TrackingIndexerClient::default().with_title_pack_titles([
        "Series.Pack.Scope.Complete.Series.1080p.WEB-DL-PACK".to_string(),
    ]));
    let (app, title, indexer_client, episode_ids) =
        seed_series_pack_scope_fixture(indexer_client).await;

    for (season, episode_id) in episode_ids.iter().take(4) {
        let file_id = app
            .services
            .library
            .media_files
            .insert_media_file(&crate::InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: format!("/library/Series Pack Scope/S{season:02}E01.mkv"),
                size_bytes: 1_000_000,
                role: crate::MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("seed owned episode file");
        app.services
            .library
            .media_files
            .link_file_to_episode(&file_id, episode_id)
            .await
            .expect("link owned episode file");
        // A new link starts Additional, as in the store.
        app.services
            .library
            .media_files
            .set_media_file_roles_for_episode(&title.id, episode_id, &file_id, &[])
            .await
            .expect("make the file the episode's primary");
    }

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        searches
            .iter()
            .all(|search| search.season.is_some() || search.episode.is_some()),
        "one missing episode must not spend a bare-title pack query: {searches:?}"
    );
}

/// Makes the built-in default profile, with the given pack thresholds, the
/// global profile. `None` leaves a threshold unset, so its default applies.
async fn use_pack_threshold_profile(
    app: &mut AppUseCase,
    min_missing_episodes_for_pack: Option<u32>,
    min_missing_percent_for_series_pack: Option<u32>,
) {
    let mut profile = crate::builtin_default_quality_profile();
    profile.criteria.min_missing_episodes_for_pack = min_missing_episodes_for_pack;
    profile.criteria.min_missing_percent_for_series_pack = min_missing_percent_for_series_pack;
    let profiles = Arc::new(StoredQualityProfileRepo::default());
    profiles.set_profiles(vec![profile.clone()]).await;
    app.services.config.quality_profiles = profiles;
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            None,
            serde_json::to_string(&profile.id).unwrap(),
            "test",
            None,
        )
        .await
        .expect("select the pack threshold profile");
}

/// Gives each listed episode a primary file, so it is owned.
async fn own_episodes<'a>(
    app: &AppUseCase,
    title: &Title,
    episodes: impl IntoIterator<Item = &'a (u32, String)>,
) {
    for (index, (season, episode_id)) in episodes.into_iter().enumerate() {
        let file_id = app
            .services
            .library
            .media_files
            .insert_media_file(&crate::InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: format!("/library/Series Pack Scope/S{season:02}E{index:02}.mkv"),
                size_bytes: 1_000_000,
                role: crate::MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("seed owned episode file");
        app.services
            .library
            .media_files
            .link_file_to_episode(&file_id, episode_id)
            .await
            .expect("link owned episode file");
        app.services
            .library
            .media_files
            .set_media_file_roles_for_episode(&title.id, episode_id, &file_id, &[])
            .await
            .expect("make the file the episode's primary");
    }
}

/// One season of five episodes with three owned: two missing, 40% of the
/// season. A complete-series pack is offered for the title lane.
async fn two_of_five_missing_fixture() -> (
    AppUseCase,
    Title,
    Arc<TrackingIndexerClient>,
    Vec<(u32, String)>,
) {
    let indexer_client = Arc::new(TrackingIndexerClient::default().with_title_pack_titles([
        "Series.Pack.Scope.Complete.Series.1080p.WEB-DL-PACK".to_string(),
    ]));
    let (app, title, indexer_client, episode_ids) = seed_series_scope_fixture(
        indexer_client,
        &[1],
        Arc::new(StubDownloadClient::default().with_unique_job_ids()),
        1,
        5,
    )
    .await;
    own_episodes(&app, &title, episode_ids.iter().take(3)).await;
    (app, title, indexer_client, episode_ids)
}

fn bare_title_query_count(searches: &[RecordedIndexerSearch]) -> usize {
    searches
        .iter()
        .filter(|search| search.season.is_none() && search.episode.is_none())
        .count()
}

#[tokio::test]
async fn the_series_pack_title_lane_runs_at_the_default_thresholds() {
    let (app, _, indexer_client, _) = two_of_five_missing_fixture().await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        bare_title_query_count(&searches),
        1,
        "two missing at 40% clear the defaults of two and 30%: {searches:?}"
    );
}

#[tokio::test]
async fn the_series_pack_title_lane_follows_the_profile_episode_minimum() {
    let (mut app, _, indexer_client, _) = two_of_five_missing_fixture().await;
    use_pack_threshold_profile(&mut app, Some(3), None).await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        bare_title_query_count(&searches),
        0,
        "two missing is below a minimum of three: {searches:?}"
    );
}

#[tokio::test]
async fn the_series_pack_title_lane_follows_the_profile_percent() {
    let (mut app, _, indexer_client, _) = two_of_five_missing_fixture().await;
    use_pack_threshold_profile(&mut app, None, Some(50)).await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        bare_title_query_count(&searches),
        0,
        "40% missing does not exceed a 50% threshold: {searches:?}"
    );

    let (mut app, _, indexer_client, _) = two_of_five_missing_fixture().await;
    use_pack_threshold_profile(&mut app, None, Some(39)).await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        bare_title_query_count(&searches),
        1,
        "40% missing exceeds a 39% threshold: {searches:?}"
    );
}

/// Judges a parked complete-series pack against the two-of-five fixture under
/// the given missing-share threshold.
async fn judge_parked_series_pack(
    min_missing_percent_for_series_pack: Option<u32>,
) -> crate::acquisition::pending::PendingJudgement {
    let (mut app, title, _, episode_ids) = two_of_five_missing_fixture().await;
    use_pack_threshold_profile(&mut app, None, min_missing_percent_for_series_pack).await;
    let (_, missing_episode_id) = episode_ids.last().expect("a missing episode exists");
    let wanted = app
        .services
        .workflow
        .acquisition_scope_states
        .get_acquisition_scope_state_for_title(&title.id, Some(missing_episode_id))
        .await
        .expect("load the missing episode's scope")
        .expect("the missing episode's scope exists");
    let parked = series_pack_anchor_standby(
        &title,
        &wanted.id,
        "Series.Pack.Scope.Complete.Series.1080p.WEB-DL-PACK",
    );
    app.judge_pending_release(
        &wanted,
        &parked,
        &Utc::now(),
        crate::acquisition::pending::PendingGrabTrigger::Automatic,
    )
    .await
    .expect("judgement resolves")
}

fn is_rejected(judgement: &crate::acquisition::pending::PendingJudgement) -> bool {
    matches!(
        judgement,
        crate::acquisition::pending::PendingJudgement::Decided(
            crate::acquisition::pending::PendingGrabOutcome::Rejected,
        )
    )
}

#[tokio::test]
async fn a_parked_series_pack_follows_the_profile_percent() {
    assert!(
        !is_rejected(&judge_parked_series_pack(None).await),
        "40% missing exceeds the default 30%"
    );
    assert!(
        is_rejected(&judge_parked_series_pack(Some(50)).await),
        "40% missing does not exceed a 50% threshold"
    );
    assert!(
        !is_rejected(&judge_parked_series_pack(Some(39)).await),
        "40% missing exceeds a 39% threshold"
    );
}

fn season_pack_query_count(searches: &[RecordedIndexerSearch], season: u32) -> usize {
    searches
        .iter()
        .filter(|search| search.season == Some(season) && search.episode.is_none())
        .count()
}

fn episode_query_count(searches: &[RecordedIndexerSearch], season: u32) -> usize {
    searches
        .iter()
        .filter(|search| search.season == Some(season) && search.episode.is_some())
        .count()
}

#[tokio::test]
async fn two_due_episodes_take_the_season_pack_lane_at_the_default_minimum() {
    let (app, _, indexer_client) = seed_recent_failed_season_pack_fixture().await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        season_pack_query_count(&searches, 7),
        1,
        "two due episodes meet the default minimum of two: {searches:?}"
    );
}

#[tokio::test]
async fn a_minimum_of_three_keeps_two_due_episodes_on_episode_search() {
    let (mut app, _, indexer_client) = seed_recent_failed_season_pack_fixture().await;
    use_pack_threshold_profile(&mut app, Some(3), None).await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        season_pack_query_count(&searches, 7),
        0,
        "two due episodes are below a minimum of three: {searches:?}"
    );
    assert!(
        episode_query_count(&searches, 7) > 0,
        "the due episodes are searched one by one: {searches:?}"
    );
}

#[tokio::test]
async fn a_minimum_of_three_takes_the_season_pack_lane_at_three_due_episodes() {
    let (mut app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;
    let season_id = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list season episodes")
        .into_iter()
        .find_map(|episode| episode.collection_id)
        .expect("the season exists");
    let third = app
        .services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season_id),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("25".to_string()),
            season_number: Some("7".to_string()),
            episode_label: Some("S07E25".to_string()),
            title: Some("S07E25".to_string()),
            air_date: Some("2024-01-01".to_string()),
            duration_seconds: Some(1_440),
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
        })
        .await
        .expect("create the third episode");
    app.services
        .workflow
        .acquisition_scope_states
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: Some(third.id.clone()),
            collection_id: None,
            series_movie_link_id: None,
            season_number: Some("7".to_string()),
            episode_number: None,
            media_type: "episode".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed the third due episode");
    use_pack_threshold_profile(&mut app, Some(3), None).await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        season_pack_query_count(&searches, 7),
        1,
        "three due episodes meet a minimum of three: {searches:?}"
    );
}

/// One season holding one aired, wanted episode.
async fn one_due_episode_fixture() -> (AppUseCase, Arc<TrackingIndexerClient>) {
    let (app, _, indexer_client, _) = seed_series_scope_fixture(
        Arc::new(TrackingIndexerClient::default()),
        &[1],
        Arc::new(StubDownloadClient::default().with_unique_job_ids()),
        1,
        1,
    )
    .await;
    (app, indexer_client)
}

#[tokio::test]
async fn one_due_episode_stays_on_episode_search_at_the_default_minimum() {
    let (app, indexer_client) = one_due_episode_fixture().await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        season_pack_query_count(&searches, 1),
        0,
        "one due episode is below the default minimum of two: {searches:?}"
    );
    assert!(episode_query_count(&searches, 1) > 0, "{searches:?}");
}

#[tokio::test]
async fn a_minimum_of_one_lets_one_due_episode_reach_the_season_pack_lane() {
    let (mut app, indexer_client) = one_due_episode_fixture().await;
    use_pack_threshold_profile(&mut app, Some(1), None).await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        season_pack_query_count(&searches, 1),
        1,
        "one due episode meets a minimum of one: {searches:?}"
    );
}

#[tokio::test]
async fn title_search_success_does_not_converge_an_episode_when_scoped_queries_fail() {
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .failing_scoped_queries()
            .reporting_routed_indexers_fired(),
    );
    let (app, title, indexer_client, _) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;
    let first_searches = indexer_client.searches.lock().await.clone();
    assert_eq!(
        first_searches
            .iter()
            .filter(|search| search.season.is_none() && search.episode.is_none())
            .count(),
        1,
        "the successful bare-title lookup is independently converged"
    );
    let first_scoped_count = first_searches
        .iter()
        .filter(|search| search.season.is_some() || search.episode.is_some())
        .count();
    assert!(first_scoped_count > 0, "fixture must fail scoped queries");
    let states = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids(std::slice::from_ref(&title.id))
        .await
        .expect("load failed-query episode states");
    assert!(
        states
            .iter()
            .filter(|state| state.media_type == "episode")
            .all(|state| state.last_search_at.is_none()),
        "a title lookup may not mutate an episode's search state"
    );

    app.run_background_acquisition_cycle_once().await;
    let second_searches = indexer_client.searches.lock().await.clone();
    assert!(
        second_searches
            .iter()
            .filter(|search| search.season.is_some() || search.episode.is_some())
            .count()
            > first_scoped_count,
        "failed episode and season queries must remain retryable"
    );
}

#[tokio::test]
async fn background_search_scopes_do_not_emit_search_completed_events() {
    let (app, _, _) = seed_recent_failed_season_pack_fixture().await;
    let domain_events = Arc::new(MockDomainEventRepo::default());
    let app = app.with_test_overrides(|builder| builder.with_domain_events(domain_events.clone()));

    app.run_background_acquisition_cycle_once().await;

    assert!(domain_events.events.lock().await.iter().all(|event| {
        !matches!(
            event.payload,
            DomainEventPayload::AcquisitionSearchCompleted(_)
        )
    }));
}

/// Anime title with two due Season 7 episodes (so the cycle attempts a season
/// pack first) and a tracking indexer that answers every query.
async fn seed_recent_failed_season_pack_fixture() -> (AppUseCase, Title, Arc<TrackingIndexerClient>)
{
    let (app, title, indexer_client, _) = seed_recent_failed_season_pack_fixture_with_indexer(
        Arc::new(TrackingIndexerClient::default()),
    )
    .await;
    (app, title, indexer_client)
}

async fn seed_recent_failed_season_pack_fixture_with_indexer(
    indexer_client: Arc<TrackingIndexerClient>,
) -> (
    AppUseCase,
    Title,
    Arc<TrackingIndexerClient>,
    Arc<StubDownloadClient>,
) {
    seed_recent_failed_season_pack_fixture_with_indexer_and_scope_states(
        indexer_client,
        Arc::new(TrackingAcquisitionScopeStateRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
    )
    .await
}

/// The same fixture with the scope-state and saved-result repositories supplied
/// by the caller, for a test that needs a hook inside the writes the walk makes.
async fn seed_recent_failed_season_pack_fixture_with_indexer_and_scope_states(
    indexer_client: Arc<TrackingIndexerClient>,
    wanted_items: Arc<TrackingAcquisitionScopeStateRepo>,
    pending_releases: Arc<TrackingPendingReleaseRepo>,
) -> (
    AppUseCase,
    Title,
    Arc<TrackingIndexerClient>,
    Arc<StubDownloadClient>,
) {
    let download_client = Arc::new(StubDownloadClient::default());
    seed_recent_failed_season_pack_fixture_with_client(
        indexer_client,
        wanted_items,
        pending_releases,
        download_client,
    )
    .await
}

async fn seed_recent_failed_season_pack_fixture_with_client(
    indexer_client: Arc<TrackingIndexerClient>,
    wanted_items: Arc<TrackingAcquisitionScopeStateRepo>,
    pending_releases: Arc<TrackingPendingReleaseRepo>,
    download_client: Arc<StubDownloadClient>,
) -> (
    AppUseCase,
    Title,
    Arc<TrackingIndexerClient>,
    Arc<StubDownloadClient>,
) {
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions,
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Recent Failed Season Pack".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "7".to_string(),
            label: Some("Season 7".to_string()),
            ordered_path: None,
            narrative_order: Some("7".to_string()),
            first_episode_number: Some("23".to_string()),
            last_episode_number: Some("24".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");

    for (episode_number, label) in [("23", "S07E23"), ("24", "S07E24")] {
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(episode_number.to_string()),
                season_number: Some("7".to_string()),
                episode_label: Some(label.to_string()),
                title: Some(label.to_string()),
                air_date: Some("2024-01-01".to_string()),
                duration_seconds: Some(1_440),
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
            })
            .await
            .expect("create episode");

        wanted_items
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: Id::new().0,
                title_id: title.id.clone(),
                title_name: Some(title.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: Some(episode.id.clone()),
                collection_id: None,
                series_movie_link_id: None,
                season_number: Some("7".to_string()),
                episode_number: None,
                media_type: "episode".to_string(),
                last_search_at: None,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: None,
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed due episode wanted item");
    }

    (app, title, indexer_client, download_client)
}

#[tokio::test]
async fn rss_priority_drains_the_current_query_then_resumes_unwalked_scopes() {
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    let indexer = Arc::new(TrackingIndexerClient {
        search_gate: Some(gate.clone()),
        ..TrackingIndexerClient::default()
            .returning_no_results()
            .reporting_routed_indexers_fired()
    });
    let (app, _, _, _) = seed_recent_failed_season_pack_fixture_with_indexer(indexer.clone()).await;
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::default());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));
    let walk = tokio::spawn({
        let app = app.clone();
        async move { app.run_background_acquisition_cycle_once().await }
    });
    within_deadline(
        "the title query to start",
        indexer.search_started.notified(),
    )
    .await;
    assert_eq!(indexer.searches.lock().await.len(), 1);

    // An actual RSS visit completes while the old HTTP query is still held.
    within_deadline(
        "RSS to start and finish beside the blocked query",
        app.run_scheduled_rss_sync(),
    )
    .await
    .expect("RSS visit");
    assert!(
        !walk.is_finished(),
        "RSS does not wait for the background walk"
    );
    assert!(!indexer.search_cancellations.lock().await[0].is_cancelled());
    gate.add_permits(1);
    let outcome = within_deadline("the yielded walk to drain its query", walk)
        .await
        .expect("walk task");
    assert_eq!(
        outcome.stop,
        Some(crate::acquisition::workflow::WalkStopReason::RssPriority)
    );
    assert_eq!(
        indexer.searches.lock().await.len(),
        1,
        "no season or episode query after yielding"
    );
    assert!(
        !coverage.recorded().await.is_empty(),
        "the completed query keeps its coverage"
    );

    gate.add_permits(100);
    let resumed = within_deadline(
        "the next cycle to resume",
        app.run_background_acquisition_cycle_once(),
    )
    .await;
    assert!(
        resumed.indexer_queries > 0,
        "RSS cancellation belongs only to the previous generation"
    );
    assert!(
        indexer
            .searches
            .lock()
            .await
            .iter()
            .any(|search| search.season.is_some())
    );
}

#[tokio::test]
async fn rss_priority_blocks_background_admission_until_the_visit_drops() {
    let (app, _, indexer) = seed_recent_failed_season_pack_fixture().await;
    let rss = app.runtime.acquisition.walk_priority.begin_rss();
    let outcome = within_deadline(
        "held background pass",
        app.run_background_acquisition_cycle_once(),
    )
    .await;
    assert_eq!(outcome.indexer_queries, 0);
    assert!(indexer.searches.lock().await.is_empty());
    drop(rss);
    let resumed = within_deadline(
        "background admission after RSS",
        app.run_background_acquisition_cycle_once(),
    )
    .await;
    assert!(resumed.indexer_queries > 0);
}

#[tokio::test]
async fn rss_priority_keeps_a_fifth_title_queued_while_four_queries_drain() {
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    let indexer = Arc::new(TrackingIndexerClient {
        search_gate: Some(gate.clone()),
        ..TrackingIndexerClient::default().returning_no_results()
    });
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted.clone(),
        indexer.clone(),
    );
    // Four titles at once is the eager walk's concurrency.
    app.upsert_system_setting_json(
        crate::settings::runtime::ACQUISITION_WALK_INTENSITY_KEY,
        &crate::acquisition::walk_intensity::AcquisitionWalkIntensity::Eager.as_str(),
        None,
    )
    .await
    .expect("set the walk intensity");
    for number in 1..=5 {
        seed_movie_wanted_for_acquisition(
            &app,
            &user,
            &wanted,
            &format!("Queued Movie {number}"),
            2024,
        )
        .await;
    }
    let walk = tokio::spawn({
        let app = app.clone();
        async move { app.run_background_acquisition_cycle_once().await }
    });
    within_deadline("four admitted title queries", async {
        while indexer.searches.lock().await.len() < 4 {
            indexer.search_started.notified().await;
        }
    })
    .await;
    let rss = app.runtime.acquisition.walk_priority.begin_rss();
    drop(rss);
    gate.add_permits(4);
    let outcome = within_deadline("four draining queries", walk)
        .await
        .unwrap();
    assert_eq!(outcome.titles_walked, 4);
    assert_eq!(
        indexer.searches.lock().await.len(),
        4,
        "the fifth title is left on the cursor even after RSS finishes"
    );
    assert!(
        indexer
            .search_cancellations
            .lock()
            .await
            .iter()
            .all(|token| !token.is_cancelled())
    );
    gate.add_permits(100);
    within_deadline(
        "queued title resumes",
        app.run_background_acquisition_cycle_once(),
    )
    .await;
    assert_eq!(
        indexer
            .searches
            .lock()
            .await
            .iter()
            .map(|search| search.query.clone())
            .collect::<HashSet<_>>()
            .len(),
        5
    );
}

#[tokio::test]
async fn rss_priority_skips_alias_queries_without_discarding_obtained_candidates() {
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    let indexer = Arc::new(TrackingIndexerClient {
        search_gate: Some(gate.clone()),
        ..TrackingIndexerClient::default().reporting_routed_indexers_fired()
    });
    let (app, mut title, _, _) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer.clone()).await;
    title
        .options
        .search_aliases
        .push("Alternate Series".to_string());
    let mut subject = app
        .resolve_release_search_subject_for_title(&title)
        .await
        .unwrap();
    subject.queries = vec![title.name.clone()];
    let token = app
        .runtime
        .acquisition
        .walk_priority
        .begin_background()
        .unwrap();
    let search = async {
        let mut context = crate::catalog::release_search::WalkSearchContext::default();
        context.rss_yield = Some(token);
        let outcome = app
            .search_and_score_subject_with_context(
                &title,
                &subject,
                "alias_yield_test",
                SearchMode::Interactive,
                tokio_util::sync::CancellationToken::new(),
                Some(HashSet::from(["acquisition-indexer".into()])),
                None,
                Utc::now(),
                &mut context,
            )
            .await
            .unwrap();
        assert!(context.interrupted);
        outcome
    };
    let interrupt = async {
        within_deadline("primary query entered", indexer.search_started.notified()).await;
        let rss = app.runtime.acquisition.walk_priority.begin_rss();
        drop(rss);
        gate.add_permits(1);
    };
    let (outcome, ()) = within_deadline("alias query yield", async {
        tokio::join!(search, interrupt)
    })
    .await;
    assert!(!outcome.results.is_empty());
    assert!(outcome.complete_indexer_ids.is_empty());
    assert!(outcome.unsupported_indexer_ids.is_empty());
    assert_eq!(indexer.searches.lock().await.len(), 1);
    gate.add_permits(100);
    let resumed = within_deadline(
        "alias scope resumes",
        app.search_and_score_subject_restricted_with_fired_indexers(
            &title,
            &subject,
            "alias_yield_test",
            SearchMode::Interactive,
            tokio_util::sync::CancellationToken::new(),
            Some(HashSet::from(["acquisition-indexer".into()])),
            None,
            Utc::now(),
        ),
    )
    .await
    .unwrap();
    assert!(!resumed.complete_indexer_ids.is_empty());
    assert!(
        indexer
            .searches
            .lock()
            .await
            .iter()
            .any(|search| search.query.starts_with("Alternate Series"))
    );
}

#[tokio::test]
async fn title_walk_shared_scoring_matches_isolated_scopes_and_linked_movie_inputs() {
    let (app, mut title, indexer) = seed_recent_failed_season_pack_fixture().await;
    title
        .options
        .search_aliases
        .push("Alternate Series".to_string());
    let reads = Arc::new(crate::acquisition::title_reads::TitleCatalogReads::new(
        &title.id,
    ));
    let mut shared = crate::catalog::release_search::WalkSearchContext::default();
    shared.reads = Some(reads.clone());
    let now = Utc::now();
    let mut subject = app
        .resolve_release_search_subject_for_title(&title)
        .await
        .unwrap();
    // Interactive mode deliberately visits the alias too; each scope keeps its
    // own parse and coverage coordinates while sharing expensive preparation.
    for (season, episode, kind) in [
        (None, None, ReleaseSearchSubjectKind::Title),
        (Some(7), None, ReleaseSearchSubjectKind::Season),
        (Some(7), Some(23), ReleaseSearchSubjectKind::Episode),
        (Some(7), Some(24), ReleaseSearchSubjectKind::Episode),
    ] {
        subject.season = season;
        subject.episode = episode;
        subject.subject_kind = kind;
        let actual = within_deadline(
            "scoring scope",
            app.search_and_score_subject_with_context(
                &title,
                &subject,
                "shared_scoring_test",
                SearchMode::Interactive,
                tokio_util::sync::CancellationToken::new(),
                None,
                None,
                now,
                &mut shared,
            ),
        )
        .await
        .unwrap();
        let expected = within_deadline(
            "scoring scope",
            app.search_and_score_subject_restricted_with_fired_indexers(
                &title,
                &subject,
                "shared_scoring_test",
                SearchMode::Interactive,
                tokio_util::sync::CancellationToken::new(),
                None,
                None,
                now,
            ),
        )
        .await
        .unwrap();
        assert!(!actual.results.is_empty());
        assert_eq!(actual.results, expected.results);
    }
    assert_eq!(
        reads.scoring_preparations.load(Ordering::SeqCst),
        1,
        "all pack, episode and alias scopes share preparation"
    );
    assert!(
        indexer
            .searches
            .lock()
            .await
            .iter()
            .any(|search| search.query.starts_with("Alternate Series"))
    );

    // Linked movies retain their parent's ID, but use movie profile/category,
    // runtime and parsing inputs. They must agree with an isolated movie call.
    let mut movie = title.clone();
    movie.name = "Linked Movie".into();
    movie.facet = MediaFacet::Movie;
    movie.runtime_minutes = Some(97);
    movie.year = Some(2024);
    movie.tags.clear();
    let movie_subject = app
        .resolve_release_search_subject_for_title(&movie)
        .await
        .unwrap();
    let actual = within_deadline(
        "scoring scope",
        app.search_and_score_subject_with_context(
            &movie,
            &movie_subject,
            "shared_scoring_test",
            SearchMode::Interactive,
            tokio_util::sync::CancellationToken::new(),
            None,
            None,
            now,
            &mut shared,
        ),
    )
    .await
    .unwrap();
    let expected = within_deadline(
        "scoring scope",
        app.search_and_score_subject_restricted_with_fired_indexers(
            &movie,
            &movie_subject,
            "shared_scoring_test",
            SearchMode::Interactive,
            tokio_util::sync::CancellationToken::new(),
            None,
            None,
            now,
        ),
    )
    .await
    .unwrap();
    assert!(
        !actual.results.is_empty(),
        "the linked movie parity check must score a release"
    );
    assert_eq!(actual.results, expected.results);
    assert_eq!(
        reads.scoring_preparations.load(Ordering::SeqCst),
        2,
        "the derived movie replaces the series preparation"
    );
}

#[tokio::test]
async fn title_walk_preparation_refreshes_changed_profile_routing_and_blocklist() {
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let blocklist = Arc::new(MockBlocklistRepo::default());
    let app = app.with_test_overrides(|builder| builder.with_blocklist_repo(blocklist.clone()));
    let mut profile = app
        .resolve_quality_profile(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: title.options.quality_profile_id.as_deref(),
            library_id: Some(&title.library_id),
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some(title.facet.as_str()),
        })
        .await
        .unwrap();
    let subject = app
        .resolve_release_search_subject_for_title(&title)
        .await
        .unwrap();
    let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
    let release = FixedReleaseIndexerClient::new("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL")
        .with_listing_facts()
        .release();
    let now = Utc::now();
    let mut prepared = None;
    let mut routing = IndexerRoutingPlan {
        entries: HashMap::from([(
            "indexer-test".into(),
            IndexerRoutingEntry {
                enabled: true,
                categories: vec![],
                priority: 1,
            },
        )]),
    };
    macro_rules! score {
        ($prepared:expr, $reads:expr) => {
            within_deadline(
                "prepared scope scoring",
                app.score_release_results_with_prepared(
                    vec![release.clone()],
                    &profile,
                    &scryer_domain::ProfileSlot::main(),
                    &title.id,
                    Some(&routing),
                    Some(24),
                    &subject.title_evidence.parse_context,
                    Some(7),
                    Some(23),
                    None,
                    $prepared,
                    $reads,
                    true,
                    None,
                    now,
                    crate::catalog::release_search::ScoringLane::Full,
                ),
            )
            .await
            .unwrap()
            .results
        };
    }
    let first = score!(&mut prepared, Some(&reads));
    assert!(!first.is_empty());
    assert_eq!(first, score!(&mut prepared, Some(&reads)));
    assert_eq!(reads.scoring_preparations.load(Ordering::SeqCst), 1);
    profile.criteria.cutoff_score = Some(profile.criteria.cutoff_score.unwrap_or_default() + 1);
    let changed_profile = score!(&mut prepared, Some(&reads));
    assert_eq!(reads.scoring_preparations.load(Ordering::SeqCst), 2);
    assert_eq!(changed_profile, score!(&mut None, None));
    routing.entries.get_mut("indexer-test").unwrap().priority = 2;
    let changed_routing = score!(&mut prepared, Some(&reads));
    assert_eq!(reads.scoring_preparations.load(Ordering::SeqCst), 3);
    assert_eq!(changed_routing, score!(&mut None, None));
    blocklist
        .block(&NewBlocklistEntry {
            title_id: title.id.clone(),
            release_name: release.title.clone(),
            indexer_id: String::new(),
            info_hash: None,
            reason: Some("blocked during walk".into()),
        })
        .await
        .unwrap();
    assert!(
        score!(&mut prepared, Some(&reads)).is_empty(),
        "a later scope must observe the new exclusion"
    );
    assert_eq!(
        reads.scoring_preparations.load(Ordering::SeqCst),
        3,
        "mutable exclusions refresh without rebuilding title policy"
    );
}

#[tokio::test]
async fn pruning_keeps_saved_results_only_for_open_scopes() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, _user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions,
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let scope = |id: &str, status: AcquisitionScopeStatus| AcquisitionScopeState {
        id: id.to_string(),
        title_id: "synthetic-prune-title".to_string(),
        title_name: None,
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: None,
        status,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    for (id, status) in [
        ("synthetic-scope-wanted", AcquisitionScopeStatus::Wanted),
        ("synthetic-scope-grabbed", AcquisitionScopeStatus::Grabbed),
        (
            "synthetic-scope-completed",
            AcquisitionScopeStatus::Completed,
        ),
    ] {
        wanted_items
            .upsert_acquisition_scope_state(&scope(id, status))
            .await
            .expect("seed scope");
    }
    for (index, wanted_item_id) in [
        "synthetic-scope-wanted",
        "synthetic-scope-grabbed",
        "synthetic-scope-completed",
        "synthetic-scope-missing",
    ]
    .into_iter()
    .enumerate()
    {
        pending_releases
            .insert_pending_release(&PendingRelease {
                http_release: None,
                id: format!("synthetic-standby-{index}"),
                wanted_item_id: wanted_item_id.to_string(),
                title_id: "synthetic-prune-title".to_string(),
                release_title: format!("Synthetic.Prune.Release.{index}.1080p.WEB-DL"),
                release_url: Some(format!("https://example.invalid/{index}.nzb")),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                release_size_bytes: Some(1_000),
                release_score: 100,
                scoring_log_json: None,
                indexer_source: None,
                indexer_id: None,
                release_guid: Some(format!("synthetic-guid-{index}")),
                added_at: Utc::now().to_rfc3339(),
                last_observed_at: Utc::now().to_rfc3339(),
                delay_until: Utc::now().to_rfc3339(),
                status: PendingReleaseStatus::Standby,
                grabbed_at: None,
                source_password: None,
                published_at: None,
                info_hash: None,
                seed_minimums: Default::default(),
                seeders: None,
                release_identity: format!("synthetic-guid-{index}"),
                coverage_identity: format!("scope:{wanted_item_id}"),
                role: crate::types::PendingReleaseRole::Fallback,
                last_decision_code: None,
                release_age_unknown: false,
                release_listing_json: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            })
            .await
            .expect("seed standby");
    }

    crate::acquisition_workflow::prune_standby_candidates(&app).await;

    let mut kept = pending_releases
        .list_standby_wanted_item_ids()
        .await
        .expect("standby ids");
    kept.sort();
    assert_eq!(
        kept,
        ["synthetic-scope-grabbed", "synthetic-scope-wanted"],
        "a completed or vanished scope loses its saved results; open scopes keep theirs"
    );
}

/// A spread of synthetic releases for the recent-failed-season-pack fixture:
/// three indexers, several qualities and sources, season packs, a release for
/// another episode, and duplicates, so a scoring pass crosses chunk
/// boundaries and exercises every filter.
fn chunked_scoring_releases(template: &IndexerSearchResult) -> Vec<IndexerSearchResult> {
    let mut releases = Vec::new();
    let release = |indexer: &str, title: String| IndexerSearchResult {
        indexer_id: Some(indexer.to_string()),
        download_url: Some(format!("https://example.invalid/{indexer}/{title}.nzb")),
        title,
        ..template.clone()
    };
    for (index, indexer) in ["indexer-a", "indexer-b", "indexer-c"]
        .into_iter()
        .enumerate()
    {
        for quality in ["2160p", "1080p", "720p", "480p"] {
            for source in ["WEB-DL", "BluRay", "HDTV"] {
                for codec in ["x264", "x265"] {
                    releases.push(release(
                        indexer,
                        format!(
                            "Recent.Failed.Season.Pack.S07E23.{quality}.{source}.{codec}-SYNTH{index}"
                        ),
                    ));
                }
            }
        }
        releases.push(release(
            indexer,
            format!("Recent.Failed.Season.Pack.S07.1080p.WEB-DL.x264-PACK{index}"),
        ));
        releases.push(release(
            indexer,
            format!("Recent.Failed.Season.Pack.S07E22.1080p.WEB-DL.x264-OTHER{index}"),
        ));
    }
    let duplicates = releases.iter().take(3).cloned().collect::<Vec<_>>();
    releases.extend(duplicates);
    releases
}

#[tokio::test]
async fn chunked_scoring_decides_every_release_as_scoring_it_alone_does() {
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let profile = app
        .resolve_quality_profile(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: title.options.quality_profile_id.as_deref(),
            library_id: Some(&title.library_id),
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some(title.facet.as_str()),
        })
        .await
        .unwrap();
    let subject = app
        .resolve_release_search_subject_for_title(&title)
        .await
        .unwrap();
    let template = FixedReleaseIndexerClient::new("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL")
        .with_listing_facts()
        .release();
    let releases = chunked_scoring_releases(&template);
    assert!(
        releases.len() > 2 * 32,
        "the batch must span several scoring chunks"
    );
    let now = Utc::now();
    let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
    let mut prepared = None;
    macro_rules! score {
        ($results:expr, $lane:expr) => {
            within_deadline(
                "chunked scoring",
                app.score_release_results_with_prepared(
                    $results,
                    &profile,
                    &scryer_domain::ProfileSlot::main(),
                    &title.id,
                    None,
                    Some(24),
                    &subject.title_evidence.parse_context,
                    Some(7),
                    Some(23),
                    None,
                    &mut prepared,
                    Some(&reads),
                    true,
                    None,
                    now,
                    $lane,
                ),
            )
            .await
            .unwrap()
            .results
        };
    }

    let batch = score!(
        releases.clone(),
        crate::catalog::release_search::ScoringLane::Full
    );
    assert_eq!(
        batch,
        score!(
            releases.clone(),
            crate::catalog::release_search::ScoringLane::Full
        ),
        "the same result set scores to the same ranked list"
    );
    assert_eq!(
        batch,
        score!(
            releases.clone(),
            crate::catalog::release_search::ScoringLane::Walk { cap: None }
        ),
        "an uncapped walk search decides exactly what an operator search does"
    );

    // Scored one at a time, each release is the whole of its own pass: no
    // chunk boundary, no neighbour, nothing shared but the prepared snapshot.
    let mut alone = HashMap::new();
    for release in &releases {
        for scored in score!(
            vec![release.clone()],
            crate::catalog::release_search::ScoringLane::Full
        ) {
            alone.insert(scored.download_url.clone(), scored);
        }
    }
    assert_eq!(
        batch.len(),
        alone.len(),
        "the batch keeps exactly the releases scoring alone keeps"
    );
    for scored in &batch {
        assert_eq!(
            Some(scored),
            alone.get(&scored.download_url),
            "{} decided differently in a batch",
            scored.title
        );
    }
    assert!(
        batch.iter().all(|scored| !scored.title.contains("S07E22")),
        "a release for another episode is filtered in every chunk"
    );
    assert!(
        batch.iter().any(|scored| scored
            .quality_profile_decision
            .as_ref()
            .is_some_and(|decision| decision.allowed)),
        "the fixture must produce at least one allowed release"
    );
}

#[tokio::test]
async fn a_capped_walk_search_scores_a_round_from_every_indexer() {
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let profile = app
        .resolve_quality_profile(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: title.options.quality_profile_id.as_deref(),
            library_id: Some(&title.library_id),
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some(title.facet.as_str()),
        })
        .await
        .unwrap();
    let subject = app
        .resolve_release_search_subject_for_title(&title)
        .await
        .unwrap();
    let template = FixedReleaseIndexerClient::new("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL")
        .with_listing_facts()
        .release();
    // Indexer A returns a long feed first; B and C each return one release
    // after it. A cap of three must still score B's and C's.
    let mut releases = Vec::from_fn(20, |index| IndexerSearchResult {
        indexer_id: Some("indexer-a".into()),
        title: format!("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL.x264-FEEDA{index:02}"),
        download_url: Some(format!("https://example.invalid/a/{index}.nzb")),
        ..template.clone()
    });
    for indexer in ["indexer-b", "indexer-c"] {
        releases.push(IndexerSearchResult {
            indexer_id: Some(indexer.into()),
            title: format!("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL.x264-{indexer}"),
            download_url: Some(format!("https://example.invalid/{indexer}.nzb")),
            ..template.clone()
        });
    }

    let scored = within_deadline(
        "capped scoring",
        app.score_release_results_with_prepared(
            releases,
            &profile,
            &scryer_domain::ProfileSlot::main(),
            &title.id,
            None,
            Some(24),
            &subject.title_evidence.parse_context,
            Some(7),
            Some(23),
            None,
            &mut None,
            None,
            true,
            None,
            Utc::now(),
            crate::catalog::release_search::ScoringLane::Walk { cap: Some(3) },
        ),
    )
    .await
    .unwrap()
    .results;

    let mut indexers = scored
        .iter()
        .map(|result| result.indexer_id.clone().unwrap_or_default())
        .collect::<Vec<_>>();
    indexers.sort();
    assert_eq!(indexers, ["indexer-a", "indexer-b", "indexer-c"]);
    assert!(
        scored
            .iter()
            .any(|result| result.title.ends_with("FEEDA00")),
        "indexer A keeps the first release of its own feed"
    );
}

#[tokio::test]
async fn scoring_without_a_torrent_client_tallies_dropped_torrents_per_indexer() {
    // The fixture's only enabled download client is an NZBGet instance, so
    // every torrent release is unroutable while NZB releases stay.
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let profile = app
        .resolve_quality_profile(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: title.options.quality_profile_id.as_deref(),
            library_id: Some(&title.library_id),
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some(title.facet.as_str()),
        })
        .await
        .unwrap();
    let subject = app
        .resolve_release_search_subject_for_title(&title)
        .await
        .unwrap();
    let nzb = FixedReleaseIndexerClient::new("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL")
        .with_listing_facts()
        .release();
    let torrent = |indexer_id: &str, suffix: &str| IndexerSearchResult {
        title: format!("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-{suffix}"),
        indexer_id: Some(indexer_id.to_string()),
        source_kind: Some(DownloadSourceKind::TorrentFile),
        ..nzb.clone()
    };
    let unclassified = IndexerSearchResult {
        title: "Recent.Failed.Season.Pack.S07E23.720p.WEB-DL".into(),
        source_kind: None,
        ..nzb.clone()
    };
    let raw_results = vec![
        nzb.clone(),
        torrent("indexer-a", "ALPHA"),
        torrent("indexer-b", "BRAVO"),
        torrent("indexer-b", "CHARLIE"),
        unclassified,
    ];

    let batch = within_deadline(
        "unroutable scoring",
        app.score_release_results_with_prepared(
            raw_results,
            &profile,
            &scryer_domain::ProfileSlot::main(),
            &title.id,
            None,
            Some(24),
            &subject.title_evidence.parse_context,
            Some(7),
            Some(23),
            None,
            &mut None,
            None,
            true,
            None,
            Utc::now(),
            crate::catalog::release_search::ScoringLane::Full,
        ),
    )
    .await
    .unwrap();

    assert_eq!(
        batch.unroutable_by_indexer,
        HashMap::from([
            (
                "indexer-a".to_string(),
                std::collections::BTreeMap::from([(
                    crate::ReleaseSearchReason::NoTorrentClient,
                    1
                )]),
            ),
            (
                "indexer-b".to_string(),
                std::collections::BTreeMap::from([(
                    crate::ReleaseSearchReason::NoTorrentClient,
                    2
                )]),
            ),
        ]),
        "only torrents are dropped, counted per indexer under the missing capability"
    );
    assert!(
        batch
            .results
            .iter()
            .all(|result| result.source_kind != Some(DownloadSourceKind::TorrentFile)),
        "no torrent release reaches the scored list"
    );
    assert!(
        batch
            .results
            .iter()
            .any(|result| result.source_kind == Some(DownloadSourceKind::NzbUrl)),
        "the NZB release is still scored"
    );
}

#[tokio::test]
async fn scoring_reports_an_unavailable_client_plugin_instead_of_a_missing_client() {
    // NZBGet is the fixture's only usable client. An enabled client whose
    // plugin is not loaded must not read as "no torrent client configured".
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    app.services
        .integrations
        .download_client_configs
        .create(DownloadClientConfig {
            id: "synthetic-unloaded-client".to_string(),
            name: "Synthetic Unloaded Client".to_string(),
            client_type: "synthetic-unloaded-plugin".to_string(),
            config_json: "{}".to_string(),
            client_priority: 5,
            is_enabled: true,
            status: scryer_domain::DownloadClientStatus::Healthy,
            last_error: None,
            last_seen_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            proxy_config_id: None,
        })
        .await
        .unwrap();
    let profile = app
        .resolve_quality_profile(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: title.options.quality_profile_id.as_deref(),
            library_id: Some(&title.library_id),
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some(title.facet.as_str()),
        })
        .await
        .unwrap();
    let subject = app
        .resolve_release_search_subject_for_title(&title)
        .await
        .unwrap();
    let nzb = FixedReleaseIndexerClient::new("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL")
        .with_listing_facts()
        .release();
    let torrent = IndexerSearchResult {
        title: "Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-ALPHA".into(),
        indexer_id: Some("indexer-a".to_string()),
        source_kind: Some(DownloadSourceKind::TorrentFile),
        ..nzb.clone()
    };

    let batch = within_deadline(
        "unavailable client plugin scoring",
        app.score_release_results_with_prepared(
            vec![nzb, torrent],
            &profile,
            &scryer_domain::ProfileSlot::main(),
            &title.id,
            None,
            Some(24),
            &subject.title_evidence.parse_context,
            Some(7),
            Some(23),
            None,
            &mut None,
            None,
            true,
            None,
            Utc::now(),
            crate::catalog::release_search::ScoringLane::Full,
        ),
    )
    .await
    .unwrap();

    assert_eq!(
        batch.unroutable_by_indexer,
        HashMap::from([(
            "indexer-a".to_string(),
            std::collections::BTreeMap::from([(
                crate::ReleaseSearchReason::TorrentClientPluginUnavailable,
                1
            )]),
        )]),
        "the torrent is counted under the plugin-unavailable code"
    );
}

#[tokio::test]
async fn auto_scoring_counts_releases_set_aside_at_the_grab_limit_per_indexer() {
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let profile = app
        .resolve_quality_profile(crate::app_usecase_discovery::QualityProfileLookup {
            title_quality_profile_id: title.options.quality_profile_id.as_deref(),
            library_id: Some(&title.library_id),
            imdb_id: None,
            tvdb_id: None,
            category_hint: Some(title.facet.as_str()),
        })
        .await
        .unwrap();
    let subject = app
        .resolve_release_search_subject_for_title(&title)
        .await
        .unwrap();
    let base = FixedReleaseIndexerClient::new("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL")
        .with_listing_facts()
        .release();
    let release = |indexer_id: &str, suffix: &str, current: u64, maximum: u64| {
        let mut result = IndexerSearchResult {
            title: format!("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-{suffix}"),
            indexer_id: Some(indexer_id.to_string()),
            link: Some(format!("https://indexer.example.test/{suffix}.nzb")),
            download_url: Some(format!("https://indexer.example.test/{suffix}.nzb")),
            guid: Some(format!("guid-{suffix}")),
            ..base.clone()
        };
        result
            .extra
            .insert("grab_current".into(), serde_json::json!(current));
        result
            .extra
            .insert("grab_max".into(), serde_json::json!(maximum));
        result
    };
    let raw_results = vec![
        release("indexer-full", "ALPHA", 5, 5),
        release("indexer-full", "BRAVO", 6, 5),
        release("indexer-open", "CHARLIE", 1, 5),
    ];

    macro_rules! score {
        ($auto:expr) => {
            within_deadline(
                "grab limit scoring",
                app.score_release_results_with_prepared(
                    raw_results.clone(),
                    &profile,
                    &scryer_domain::ProfileSlot::main(),
                    &title.id,
                    None,
                    Some(24),
                    &subject.title_evidence.parse_context,
                    Some(7),
                    Some(23),
                    None,
                    &mut None,
                    None,
                    $auto,
                    None,
                    Utc::now(),
                    crate::catalog::release_search::ScoringLane::Full,
                ),
            )
            .await
            .unwrap()
        };
    }

    let auto = score!(true);
    assert_eq!(
        auto.quota_exhausted_by_indexer,
        HashMap::from([("indexer-full".to_string(), 2)]),
        "both releases from the indexer at its limit are counted"
    );
    assert!(
        auto.results
            .iter()
            .all(|result| result.indexer_id.as_deref() == Some("indexer-open")),
        "the set-aside releases still do not reach the automatic candidates"
    );

    let interactive = score!(false);
    assert!(
        interactive.quota_exhausted_by_indexer.is_empty(),
        "an interactive search lists those releases and counts nothing"
    );
}

#[tokio::test]
async fn title_walk_compact_reads_cover_pack_ownership_and_scope_cutoffs() {
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let pending = Arc::new(TrackingPendingReleaseRepo::default());
    let (app, title, _, _) = seed_recent_failed_season_pack_fixture_with_indexer_and_scope_states(
        Arc::new(TrackingIndexerClient::default()),
        wanted.clone(),
        pending.clone(),
    )
    .await;
    let files = Arc::new(MockMediaFileRepo {
        missing_scope_source: Some(wanted),
        ..Default::default()
    });
    let app = app.with_test_overrides(|builder| builder.with_media_files(files.clone()));
    within_deadline(
        "background title walk with compact reads",
        app.run_background_acquisition_cycle_once(),
    )
    .await;
    assert_eq!(files.title_file_reads.load(Ordering::SeqCst), 0);
    assert_eq!(files.primary_cutoff_reads.load(Ordering::SeqCst), 1);
    // Review parking has its own title-level idempotency read. Check the
    // evaluator independently so that separate workflow cannot mask a history
    // read added to its active-pending query.
    pending.title_history_reads.store(0, Ordering::SeqCst);
    pending.active_title_reads.lock().await.clear();
    let episode = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .unwrap()
        .into_iter()
        .find(|episode| episode.episode_number.as_deref() == Some("23"))
        .unwrap();
    let mut subject = app
        .resolve_release_search_subject_for_title(&title)
        .await
        .unwrap();
    subject.submission_scope = SubmissionScope::Episode {
        episode_id: episode.id,
    };
    subject.season = Some(7);
    subject.episode = Some(23);
    subject.subject_kind = ReleaseSearchSubjectKind::Episode;
    let candidate = FixedReleaseIndexerClient::new("Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL")
        .with_listing_facts()
        .release();
    let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
    let evaluated = within_deadline(
        "compact evaluator pending read",
        app.evaluate_search_results_for_subject_with_reads(
            &title,
            &subject,
            vec![candidate],
            false,
            &reads,
        ),
    )
    .await
    .unwrap();
    assert!(!evaluated.is_empty());
    assert_eq!(pending.title_history_reads.load(Ordering::SeqCst), 0);
    assert!(!pending.active_title_reads.lock().await.is_empty());
}

#[tokio::test]
async fn season_pack_grab_saves_the_remaining_ranked_packs_as_standby() {
    let first_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-FIRST".to_string();
    let second_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-SECOND".to_string();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_season_pack_titles([first_pack.clone(), second_pack.clone()]),
    );
    let (app, title, indexer_client, _) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;

    let standby = app
        .services
        .workflow
        .pending_releases
        .list_all_standby_pending_releases()
        .await
        .expect("list standby rows");
    assert_eq!(standby.len(), 1, "only the runner-up pack remains");
    assert_eq!(standby[0].title_id, title.id);
    assert_eq!(standby[0].release_title, second_pack);
    assert_eq!(standby[0].status, PendingReleaseStatus::Standby);
    assert!(
        !standby[0].wanted_item_id.is_empty(),
        "the remaining pack is keyed to the anchor episode scope"
    );
    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        searches
            .iter()
            .any(|search| search.season == Some(7) && search.episode.is_none()),
        "fixture must drive the actual season-pack branch"
    );
    assert!(
        !searches.iter().any(|search| search.episode.is_some()),
        "a chosen season pack covers both due episodes without episode searches: {searches:?}"
    );
}

/// A season pack no longer wins simply by being the stage that ran first.
///
/// The season query surfaces an episode-shaped release the episode query never
/// would; that row is already in hand, so ranking it against the pack costs
/// nothing. When it is the better release the episode grab wins and the pack is
/// set aside — and no episode-scoped query is spent finding that out.
#[tokio::test]
async fn in_hand_episode_evidence_outranks_a_season_pack_without_a_new_query() {
    let pack = "Recent.Failed.Season.Pack.S07.720p.WEB-DL-PACK".to_string();
    let episode_release = "Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-EP".to_string();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_season_pack_titles([pack.clone(), episode_release.clone()]),
    );
    let (app, title, indexer_client, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;

    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        submitted.contains(&episode_release),
        "the better in-hand episode release must win arbitration: {submitted:?}"
    );
    assert!(
        !submitted.contains(&pack),
        "the pack covers a claimed episode and must be set aside: {submitted:?}"
    );

    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        !searches.iter().any(|search| search.episode.is_some()),
        "comparing the pack against evidence already in hand may not spend a query: {searches:?}"
    );

    // The sibling episode had no evidence of its own and grabbed nothing. It
    // recorded no search either, so it is still a target next cycle rather than
    // a scope converged on a query it never ran.
    let states = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids(std::slice::from_ref(&title.id))
        .await
        .expect("load episode scope states");
    assert!(
        states
            .iter()
            .filter(|state| state.media_type == "episode" && state.grabbed_release.is_none())
            .all(|state| state.last_search_at.is_none()),
        "a scope that only re-ranked evidence in hand has not searched"
    );
}

/// With nothing already in hand for the covered episodes, the pack wins
/// unopposed — the default, and what happened before arbitration existed.
/// Buying a comparison would cost a query, and it is not worth one.
#[tokio::test]
async fn a_season_pack_wins_by_default_when_no_free_episode_evidence_exists() {
    let pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-PACK".to_string();
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_season_pack_titles([pack.clone()]));
    let (app, _title, indexer_client, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;

    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        submitted.contains(&pack),
        "with no evidence to rank against it, the pack still wins: {submitted:?}"
    );
    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        !searches.iter().any(|search| search.episode.is_some()),
        "the covered episode scopes stay unsearched, exactly as before: {searches:?}"
    );
}

/// A winner that cannot be submitted does not take its episodes with it. The
/// next-best proposal for the same episodes gets its turn in the same cycle.
#[tokio::test]
async fn a_losing_pack_still_grabs_when_the_winning_episode_submit_fails() {
    let pack = "Recent.Failed.Season.Pack.S07.720p.WEB-DL-PACK".to_string();
    let episode_release = "Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-EP".to_string();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_season_pack_titles([pack.clone(), episode_release.clone()]),
    );
    let (app, _title, _indexer_client, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;
    // Only the first submit — the arbitration winner's — fails, and it fails
    // definitively: a retryable failure would suppress the whole route, which
    // the pack shares, and the point here is the episode set, not the route.
    download_client
        .set_submit_errors([StubSubmitError::Rejected(
            "client refused the release".to_string(),
        )])
        .await;

    app.run_background_acquisition_cycle_once().await;

    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        submitted.contains(&episode_release),
        "the winner is attempted first: {submitted:?}"
    );
    assert!(
        submitted.contains(&pack),
        "a winner that claimed nothing must hand the pack its turn: {submitted:?}"
    );
}

#[tokio::test]
async fn failed_season_pack_walks_the_saved_runner_up_without_an_indexer_query() {
    let first_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-FIRST".to_string();
    let second_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-SECOND".to_string();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_season_pack_titles([first_pack.clone(), second_pack.clone()]),
    );
    let (app, title, indexer_client, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;
    app.run_background_acquisition_cycle_once().await;
    let runner_up = app
        .services
        .workflow
        .pending_releases
        .list_all_standby_pending_releases()
        .await
        .expect("load saved pack")
        .into_iter()
        .next()
        .expect("runner-up season pack was persisted");
    let failed_submission = app
        .services
        .workflow
        .download_submissions
        .list_for_title(&title.id)
        .await
        .expect("load first pack submission")
        .into_iter()
        .find(|submission| submission.source_title.as_deref() == Some(first_pack.as_str()))
        .expect("first pack submission exists");

    assert_eq!(
        crate::acquisition_workflow::process_download_failure(
            &app,
            crate::acquisition_workflow::DownloadFailureContext {
                failure_code: None,
                wanted_item: None,
                title_id: Some(title.id.clone()),
                client_id: failed_submission
                    .download_client_id
                    .clone()
                    .unwrap_or_default(),
                client_type: failed_submission.download_client_type.clone(),
                client_name: Some("Primary".to_string()),
                client_item_id: failed_submission.download_client_item_id.clone(),
                release_title: first_pack.clone(),
                reason: "download failed".to_string(),
                blocklist_reason: None,
                skip_reacquire: false,
            },
        )
        .await,
        crate::acquisition_workflow::FailureHandlingOutcome::Reopened
    );
    download_client.queue_items.lock().await.clear();
    download_client
        .set_snapshot_authoritative_client_ids(["primary".to_string()])
        .await;
    indexer_client.searches.lock().await.clear();

    app.run_background_acquisition_cycle_once().await;

    assert!(
        indexer_client.searches.lock().await.is_empty(),
        "the reopened covered episode scopes must walk saved packs before any indexer query"
    );
    assert_eq!(
        app.services
            .workflow
            .pending_releases
            .get_pending_release(&runner_up.id)
            .await
            .expect("load runner-up")
            .expect("runner-up exists")
            .status,
        PendingReleaseStatus::Grabbed
    );
    let states = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids(std::slice::from_ref(&title.id))
        .await
        .expect("list covered episode scopes");
    assert!(
        states
            .iter()
            .filter(|state| state.media_type == "episode")
            .all(|state| state.status == AcquisitionScopeStatus::Grabbed),
        "the replacement pack covers every episode it matches: {states:?}"
    );
    assert_eq!(
        app.services
            .workflow
            .download_submissions
            .list_for_title(&title.id)
            .await
            .expect("list pack submissions")
            .iter()
            .filter(|submission| submission.source_title.as_deref() == Some(second_pack.as_str()))
            .count(),
        1,
        "two covered episode targets may not claim the same saved pack twice"
    );

    let failed_runner_up = app
        .services
        .workflow
        .download_submissions
        .list_for_title(&title.id)
        .await
        .expect("load runner-up submission")
        .into_iter()
        .find(|submission| submission.source_title.as_deref() == Some(second_pack.as_str()))
        .expect("runner-up submission exists");
    assert_eq!(
        crate::acquisition_workflow::process_download_failure(
            &app,
            crate::acquisition_workflow::DownloadFailureContext {
                failure_code: None,
                wanted_item: None,
                title_id: Some(title.id.clone()),
                client_id: failed_runner_up
                    .download_client_id
                    .clone()
                    .unwrap_or_default(),
                client_type: failed_runner_up.download_client_type.clone(),
                client_name: Some("Primary".to_string()),
                client_item_id: failed_runner_up.download_client_item_id.clone(),
                release_title: second_pack.clone(),
                reason: "download failed".to_string(),
                blocklist_reason: None,
                skip_reacquire: false,
            },
        )
        .await,
        crate::acquisition_workflow::FailureHandlingOutcome::Reopened
    );
    download_client.queue_items.lock().await.clear();
    indexer_client.searches.lock().await.clear();
    app.run_background_acquisition_cycle_once().await;
    let searches_after_exhaustion = indexer_client.searches.lock().await.clone();
    assert!(
        searches_after_exhaustion.iter().all(|search| {
            search.episode.is_some() || (search.season.is_none() && search.episode.is_none())
        }),
        "the converged pack scope stays converged; only previously-uncovered episodes are searched: {searches_after_exhaustion:?}"
    );
    assert_eq!(
        searches_after_exhaustion
            .iter()
            .filter(|search| search.season.is_none() && search.episode.is_none())
            .count(),
        1,
        "the show receives one title-level series-pack lookup"
    );
    assert!(
        !searches_after_exhaustion.is_empty(),
        "the exhausted list leaves an uncovered episode eligible for its first search"
    );
}

#[tokio::test]
async fn a_waiting_season_pack_parks_a_covered_sibling_episode_walk() {
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let episode_scopes = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids(std::slice::from_ref(&title.id))
        .await
        .expect("list episode scopes");
    let mut episode_scopes = episode_scopes
        .into_iter()
        .filter(|scope| scope.media_type == "episode")
        .collect::<Vec<_>>();
    episode_scopes.sort_by(|left, right| left.id.cmp(&right.id));
    let anchor = episode_scopes.first().expect("anchor episode");
    let sibling = episode_scopes.get(1).expect("sibling episode");
    let mut pack = pending_movie_release(
        &anchor.id,
        &title,
        "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-WAITING",
        PendingReleaseStatus::Waiting,
    );
    pack.added_at = Utc::now().to_rfc3339();
    app.services
        .workflow
        .pending_releases
        .insert_pending_release(&pack)
        .await
        .expect("seed waiting season pack");
    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;

    assert_matches!(
        crate::acquisition_workflow::try_saved_candidates(
            &app,
            sibling,
            None,
            None,
            &snapshot,
            &Utc::now(),
            &crate::domain_events::DomainEventActor::system(),
        )
        .await,
        crate::acquisition_workflow::StandbyRecoveryOutcome::Parked { scope: Some(_) },
        "a waiting pack covering this episode owns the sibling's standby walk"
    );
}

#[tokio::test]
async fn acquisition_cycle_skips_recently_failed_season_pack_and_searches_episodes() {
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;

    // A recent hard failure of the pack is a per-title blocklist entry (every
    // hard failure writes one); the cooldown reads that entry's age.
    app.services
        .workflow
        .blocklist_repo
        .block(&NewBlocklistEntry {
            title_id: title.id.clone(),
            release_name: "recent.failed.season.pack.s07.1080p.web-dl".to_string(),
            indexer_id: String::new(),
            info_hash: None,
            reason: Some("download client failure: corrupt archive".to_string()),
        })
        .await
        .expect("record failed season pack blocklist entry");

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert!(!searches.is_empty());
    assert!(searches.iter().all(|search| {
        (search.season == Some(7) && search.episode.is_some())
            || (search.season.is_none() && search.episode.is_none())
    }));
    assert_eq!(
        searches
            .iter()
            .filter(|search| search.season.is_none() && search.episode.is_none())
            .count(),
        1,
        "the show receives one title-level series-pack lookup"
    );
    assert!(
        !searches
            .iter()
            .any(|search| search.season == Some(7) && search.episode.is_none())
    );
}

#[tokio::test]
async fn acquisition_cycle_failed_attempt_history_alone_does_not_cool_down_season_packs() {
    // The failed-attempt log is history/audit only. A Failed attempt with no
    // blocklist entry (e.g. one whose entry the operator removed) must not put
    // the season pack on cooldown: the pack search runs as usual.
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;

    app.services
        .workflow
        .release_attempts
        .record_release_attempt(
            Some(title.id.clone()),
            None,
            Some("Recent.Failed.Season.Pack.S07.1080p.WEB-DL".to_string()),
            ReleaseDownloadAttemptOutcome::Failed,
            Some("download client failure: corrupt archive".to_string()),
            None,
        )
        .await
        .expect("record failed season pack attempt");

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        searches
            .iter()
            .any(|search| search.season == Some(7) && search.episode.is_none()),
        "without a blocklist entry the season pack must be searched: {searches:?}"
    );
}

#[tokio::test]
async fn acquisition_cycle_skips_recently_failed_season_pack_from_submission_release_title() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Pals".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "5".to_string(),
            label: Some("Season 5".to_string()),
            ordered_path: None,
            narrative_order: Some("5".to_string()),
            first_episode_number: Some("01".to_string()),
            last_episode_number: Some("02".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");

    let mut expected_wanted_ids = Vec::new();
    for (episode_number, label) in [("01", "S05E01"), ("02", "S05E02")] {
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(episode_number.to_string()),
                season_number: Some("5".to_string()),
                episode_label: Some(label.to_string()),
                title: Some(label.to_string()),
                air_date: Some("1998-01-01".to_string()),
                duration_seconds: Some(1_440),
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
            })
            .await
            .expect("create episode");

        let wanted = AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: Some(episode.id.clone()),
            collection_id: None,
            series_movie_link_id: None,
            season_number: Some("5".to_string()),
            episode_number: None,
            media_type: "episode".to_string(),
            last_search_at: Some((Utc::now() - chrono::Duration::minutes(10)).to_rfc3339()),
            status: AcquisitionScopeStatus::Grabbed,
            grabbed_release: Some(
                serde_json::json!({
                    "title": "Pals.S05.720p.BluRay.DD5.1.x264-NTb",
                    "score": 100,
                    "grabbed_at": Utc::now().to_rfc3339(),
                    "season_pack": true,
                })
                .to_string(),
            ),
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        };
        expected_wanted_ids.push(wanted.id.clone());
        wanted_items
            .upsert_acquisition_scope_state(&wanted)
            .await
            .expect("seed episode wanted item");
    }

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "series".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "weaver".to_string(),
            download_client_item_id: "weaver-season-pack-1".to_string(),
            source_hint: Some("weaver://job/weaver-season-pack-1".to_string()),
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Pals.S05.720p.BluRay.DD5.1.x264-NTb".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: Some(
                "nzb_url|https://example.com/pals-s05.nzb|Pals.S05.720p.BluRay.DD5.1.x264-NTb"
                    .to_string(),
            ),
            scope: SubmissionScope::Collection {
                collection_id: season.id.clone(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed season pack submission");

    let grabbed_wanted = wanted_items
        .get_acquisition_scope_state_by_id(
            expected_wanted_ids
                .first()
                .expect("expected wanted ids should contain seeded episodes"),
        )
        .await
        .expect("get grabbed wanted")
        .expect("grabbed wanted should exist");

    let outcome = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: Some(grabbed_wanted),
            title_id: Some(title.id.clone()),
            client_id: "primary".to_string(),
            client_type: "weaver".to_string(),
            client_name: Some("Primary".to_string()),
            client_item_id: "weaver-season-pack-1".to_string(),
            release_title: "Pals".to_string(),
            reason: "download failed".to_string(),
            blocklist_reason: None,
            skip_reacquire: false,
        },
    )
    .await;

    assert_eq!(
        outcome,
        crate::acquisition_workflow::FailureHandlingOutcome::Reopened
    );

    let blocklist = app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist");
    assert_eq!(blocklist.len(), 1);
    assert_eq!(
        blocklist[0].normalized_release_name,
        "pals.s05.720p.bluray.dd5.1.x264-ntb"
    );

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert!(!searches.is_empty());
    assert!(searches.iter().all(|search| {
        (search.season == Some(5) && search.episode.is_some())
            || (search.season.is_none() && search.episode.is_none())
    }));
    assert_eq!(
        searches
            .iter()
            .filter(|search| search.season.is_none() && search.episode.is_none())
            .count(),
        1,
        "the show receives one title-level series-pack lookup"
    );
    assert!(
        !searches
            .iter()
            .any(|search| search.season == Some(5) && search.episode.is_none())
    );
}

#[tokio::test]
async fn acquisition_cycle_submit_unavailable_records_pending_without_failed_signature() {
    let release_title = "Deferred.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "download client auth failed".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );

    let (title, _) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Deferred Movie", 2024).await;

    app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        &[release_title.to_string()]
    );
    assert!(download_submissions.store.lock().await.is_empty());

    let attempts = release_attempts.attempts.lock().await.clone();
    assert!(
        attempts
            .iter()
            .all(|attempt| attempt.outcome != ReleaseDownloadAttemptOutcome::Failed),
        "submit-unavailable attempts must not be recorded as failed: {:?}",
        attempts
            .iter()
            .map(|attempt| (&attempt.source_title, &attempt.outcome))
            .collect::<Vec<_>>()
    );
    assert!(attempts.iter().any(|attempt| {
        attempt.outcome == ReleaseDownloadAttemptOutcome::Pending
            && attempt
                .error_message
                .as_deref()
                .is_some_and(|message| message.contains("download client auth failed"))
    }));
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(failed.is_empty());
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "a transient submit failure must never blocklist the release"
    );
}

#[tokio::test]
async fn automatic_search_grab_persists_the_listing_it_was_offered() {
    let release_title = "Listing.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer = FixedReleaseIndexerClient::new(release_title)
        .with_published_at("2024-01-02T03:04:05Z")
        .with_listing_facts();
    let offered = indexer.release();
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        Arc::new(indexer),
    );
    let (_, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Listing Movie", 2024).await;

    app.run_background_acquisition_cycle_once().await;

    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("load wanted")
        .expect("wanted exists");
    let grabbed: serde_json::Value = serde_json::from_str(
        wanted
            .grabbed_release
            .as_deref()
            .expect("grabbed release recorded"),
    )
    .expect("grabbed release parses");
    let grabbed_at = chrono::DateTime::parse_from_rfc3339(
        grabbed["grabbed_at"].as_str().expect("grabbed_at recorded"),
    )
    .expect("grabbed_at is RFC 3339")
    .with_timezone(&chrono::Utc);
    // The lane scores and grabs at one instant, so the snapshot it persists is
    // the offered listing captured exactly when the grab was recorded.
    assert_scored_1080p_listing(
        submissions[0].release_listing_json.as_deref(),
        crate::quality::release_listing::ReleaseListingSnapshot::capture_json_from_search_result(
            &offered, grabbed_at,
        ),
        "initial",
    );
}

#[tokio::test]
async fn automatic_search_parks_invalid_publication_time_for_age_review() {
    let release_title = "Unknown.Age.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(
        FixedReleaseIndexerClient::new(release_title).with_published_at("not-a-timestamp"),
    );
    let offered = indexer_client.release();
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
        indexer_client,
    );
    seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Unknown Age Movie", 2024).await;
    replace_delay_profiles(
        &app,
        serde_json::json!([{
            "id": "unknown-age-search",
            "name": "Unknown age search",
            "usenet_delay_minutes": 120,
        }]),
    )
    .await
    .expect("seed delay profile");

    app.run_background_acquisition_cycle_once().await;

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty()
    );
    let parked = pending_releases.store.lock().await.clone();
    let row = parked
        .iter()
        .find(|release| release.release_title == release_title)
        .expect("invalid-age automatic-search release should be parked");
    assert_eq!(row.published_at, None);
    assert!(row.release_age_unknown);
    assert_eq!(
        row.last_decision_code.as_deref(),
        Some("release_age_unknown")
    );
    let added_at =
        crate::quality_profile::parse_published_at(&row.added_at).expect("valid first-seen time");
    assert_scored_1080p_listing(
        row.release_listing_json.as_deref(),
        crate::quality::release_listing::ReleaseListingSnapshot::capture_json_from_search_result(
            &offered, added_at,
        ),
        "release_age_unknown",
    );
    let delay_until = crate::quality_profile::parse_published_at(&row.delay_until)
        .expect("valid escalation deadline");
    assert_eq!(delay_until, added_at + chrono::Duration::minutes(120));
}

#[tokio::test]
async fn automatic_search_parks_hard_minimum_age_until_publication_deadline() {
    let release_title = "Minimum.Age.Movie.2024.1080p.WEB-DL-GRP";
    let published_at = Utc::now();
    let download_client = Arc::new(StubDownloadClient::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(
        FixedReleaseIndexerClient::new(release_title).with_published_at(published_at.to_rfc3339()),
    );
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
        indexer_client,
    );
    seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Minimum Age Movie", 2024).await;
    replace_delay_profiles(
        &app,
        serde_json::json!([{
            "id": "minimum-age-search",
            "name": "Minimum age search",
            "usenet_delay_minutes": 0,
            "min_age_minutes": 120,
        }]),
    )
    .await
    .expect("seed delay profile");

    app.run_background_acquisition_cycle_once().await;

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty()
    );
    let parked = pending_releases.store.lock().await.clone();
    let row = parked
        .iter()
        .find(|release| release.release_title == release_title)
        .expect("minimum-age automatic-search release should be parked");
    assert!(!row.release_age_unknown);
    assert_eq!(row.last_decision_code.as_deref(), Some("minimum_age"));
    assert_eq!(
        crate::quality_profile::parse_published_at(&row.delay_until)
            .expect("valid minimum-age deadline"),
        published_at + chrono::Duration::minutes(120)
    );
}

#[tokio::test]
async fn season_pack_submit_unavailable_records_pending_without_failed_signature() {
    let release_title = "Deferred.Season.Pack.S01.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "download client timeout".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );

    let (title, _) = seed_anime_season_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Deferred Season Pack",
        1,
    )
    .await;

    app.run_background_acquisition_cycle_once().await;

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .iter()
            .any(|title| title == release_title),
        "season-pack branch should submit the pack title"
    );
    assert!(download_submissions.store.lock().await.is_empty());

    let attempts = release_attempts.attempts.lock().await.clone();
    assert!(
        attempts
            .iter()
            .all(|attempt| attempt.outcome != ReleaseDownloadAttemptOutcome::Failed),
        "season-pack submit-unavailable attempts must not be recorded as failed: {:?}",
        attempts
            .iter()
            .map(|attempt| (&attempt.source_title, &attempt.outcome))
            .collect::<Vec<_>>()
    );
    let normalized_release_title = crate::normalize_release_name(Some(release_title));
    assert!(attempts.iter().any(|attempt| {
        attempt.source_title.as_deref() == normalized_release_title.as_deref()
            && attempt.outcome == ReleaseDownloadAttemptOutcome::Pending
            && attempt
                .error_message
                .as_deref()
                .is_some_and(|message| message.contains("download client timeout"))
    }));
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(failed.is_empty());
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "a transient season-pack submit failure must never blocklist the pack"
    );
}

#[tokio::test]
async fn season_pack_definitive_submit_error_records_failed_signature_and_blocklist_entry() {
    let release_title = "Rejected.Season.Pack.S01.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::Rejected(
            "sabnzbd rejected the nzb: Duplicate NZB".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );

    let (title, _) = seed_anime_season_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Rejected Season Pack",
        1,
    )
    .await;

    app.run_background_acquisition_cycle_once().await;

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .iter()
            .any(|title| title == release_title),
        "season-pack branch should submit the pack title"
    );
    assert!(download_submissions.store.lock().await.is_empty());

    let normalized_release_title = crate::normalize_release_name(Some(release_title));
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(
        failed
            .iter()
            .any(|entry| entry.source_title.as_deref() == normalized_release_title.as_deref()),
        "a definitive season-pack submit failure records a Failed attempt: {failed:?}"
    );
    let blocklist = title_blocklist_entries(&app, &title.id).await;
    let entry = blocklist
        .iter()
        .find(|entry| Some(&entry.normalized_release_name) == normalized_release_title.as_ref())
        .unwrap_or_else(|| {
            panic!("a definitive season-pack submit failure must blocklist the pack: {blocklist:?}")
        });
    assert!(
        entry.reason.as_deref().is_some_and(|reason| {
            reason.starts_with("season pack grab failed:") && reason.contains("Duplicate NZB")
        }),
        "the entry must say what happened: {:?}",
        entry.reason
    );
    assert!(
        !entry.indexer_id.is_empty(),
        "the entry must carry the pack's download source hint"
    );
}

#[tokio::test]
async fn season_pack_ambiguous_submit_error_defers_without_blocklist_entry() {
    // An ambiguous submit may have been accepted: the pack is treated as
    // possibly grabbed for this cycle, recorded Pending, and never blocklisted.
    let release_title = "Ambiguous.Season.Pack.S01.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::Ambiguous(
            "sabnzbd addfile response was lost after the upload was sent".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );

    let (title, _) = seed_anime_season_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Ambiguous Season Pack",
        1,
    )
    .await;

    app.run_background_acquisition_cycle_once().await;

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .iter()
            .any(|title| title == release_title),
        "season-pack branch should submit the pack title"
    );
    let attempts = release_attempts.attempts.lock().await.clone();
    assert!(
        attempts
            .iter()
            .all(|attempt| attempt.outcome != ReleaseDownloadAttemptOutcome::Failed),
        "an ambiguous season-pack submit must not be recorded as failed: {:?}",
        attempts
            .iter()
            .map(|attempt| (&attempt.source_title, &attempt.outcome))
            .collect::<Vec<_>>()
    );
    let normalized_release_title = crate::normalize_release_name(Some(release_title));
    assert!(attempts.iter().any(|attempt| {
        attempt.source_title.as_deref() == normalized_release_title.as_deref()
            && attempt.outcome == ReleaseDownloadAttemptOutcome::Pending
    }));
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "an ambiguous season-pack submit must never blocklist the pack"
    );
}

#[tokio::test]
async fn missing_adopted_submission_defers_without_failed_signature_or_blocklist() {
    let release_title = "Recovered.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    *download_submissions
        .adopted_existing_download_id
        .lock()
        .await = Some(scryer_domain::download_identity::DownloadId::new());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions,
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );
    let (title, _) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Recovered Movie", 2024)
            .await;

    app.run_background_acquisition_cycle_once().await;

    // Retry directly so scheduler backoff cannot hide a missing submission
    // fence. Both repeated grabs must stop before calling the client again.
    for _ in 0..2 {
        let error = app
            .queue_existing_title_download(
                &user,
                &title.id,
                QueuedReleaseSelection {
                    source_hint: Some("https://example.invalid/recovered.nzb".to_string()),
                    source_kind: Some(DownloadSourceKind::NzbUrl),
                    source_title: Some(release_title.to_string()),
                    ..Default::default()
                },
                SubmissionScope::Title,
                SubmissionConflictPolicy::Abort,
            )
            .await
            .expect_err("unresolved adoption must block another submission");
        assert!(error.is_download_submit_ambiguous());
    }

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        &[release_title.to_string()]
    );
    let attempts = release_attempts.attempts.lock().await.clone();
    assert!(
        attempts
            .iter()
            .all(|attempt| attempt.outcome != ReleaseDownloadAttemptOutcome::Failed),
        "a missing adopted submission may already be accepted"
    );
    assert!(
        release_attempts
            .list_failed_release_signatures_for_title(&title.id, 10)
            .await
            .expect("list failed signatures")
            .is_empty()
    );
    assert!(title_blocklist_entries(&app, &title.id).await.is_empty());
}

#[tokio::test]
async fn acquisition_cycle_non_unavailable_submit_error_still_records_failed_signature() {
    let release_title = "Rejected.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::Validation(
            "release rejected by client routing".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions,
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );

    let (title, _) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Rejected Movie", 2024).await;

    app.run_background_acquisition_cycle_once().await;

    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert_eq!(failed.len(), 1);
    assert_eq!(
        failed[0].source_title.as_deref(),
        Some("rejected.movie.2024.1080p.web-dl-grp")
    );
    // The definitive grab failure also burns the release for this title: the
    // blocklist entry (not the attempt) is what gates search, and it says why.
    let blocklist = title_blocklist_entries(&app, &title.id).await;
    assert_eq!(
        blocklist.len(),
        1,
        "expected one blocklist entry: {blocklist:?}"
    );
    assert_eq!(
        blocklist[0].normalized_release_name,
        "rejected.movie.2024.1080p.web-dl-grp"
    );
    assert!(
        blocklist[0].reason.as_deref().is_some_and(|reason| {
            reason.starts_with("grab failed:")
                && reason.contains("release rejected by client routing")
        }),
        "the entry must say what happened: {:?}",
        blocklist[0].reason
    );
}

#[tokio::test]
async fn acquisition_cycle_category_mismatch_veto_burns_the_release_without_submitting() {
    // An NZB whose indexer-asserted category contradicts the
    // subject is never handed to the download client, and the veto must reach
    // the grab caller so the release is recorded Failed — that Failed attempt
    // is what feeds the blocklist and burns the release. TV-vs-movie is a true
    // contradiction; anime-vs-movie deliberately is NOT (anime films are
    // legitimately filed under `TV > Anime` — see the companion allow test).
    let release_title = "Counterfeit.Feature.2024.1080p.WEB-DL-GRP";
    let tv_categorized_nzb = br#"<?xml version="1.0" encoding="iso-8859-1" ?>
<nzb xmlns="http://www.newzbin.com/DTD/2003/nzb">
<head>
 <meta type="name">Counterfeit.Feature.2024.1080p.WEB-DL-GRP</meta>
 <meta type="category">TV &gt; HD</meta>
</head>
<file poster="poster@example.invalid" date="1700000000" subject="[1/1]"></file>
</nzb>"#;
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_category_gate_nzb(Some(tv_categorized_nzb))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );

    let (title, _) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Counterfeit Feature", 2024)
            .await;

    app.run_background_acquisition_cycle_once().await;

    let attempts = release_attempts.attempts.lock().await.clone();
    let vetoed = attempts
        .iter()
        .find(|attempt| attempt.outcome == ReleaseDownloadAttemptOutcome::Failed)
        .expect("a category veto must be recorded as a failed release attempt");
    assert!(
        vetoed
            .error_message
            .as_deref()
            .is_some_and(|message| message.contains("contradicts the release's movie subject")),
        "the recorded failure must tell operators why: {:?}",
        vetoed.error_message
    );

    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert_eq!(
        failed.len(),
        1,
        "the vetoed release signature must be burned so it is never re-grabbed"
    );
    // The per-title blocklist entry is what actually burns the release for
    // search-time exclusion; the Failed attempt is the audit record.
    let blocklist = title_blocklist_entries(&app, &title.id).await;
    assert_eq!(
        blocklist.len(),
        1,
        "the vetoed release must be blocklisted for this title: {blocklist:?}"
    );
    assert_eq!(
        blocklist[0].normalized_release_name,
        "counterfeit.feature.2024.1080p.web-dl-grp"
    );
    assert!(
        blocklist[0].reason.as_deref().is_some_and(|reason| {
            reason.contains("indexer category 'TV > HD' contradicts the release's movie subject")
                && reason.contains("the NZB was not handed to the download client")
        }),
        "the entry must tell operators why: {:?}",
        blocklist[0].reason
    );

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty(),
        "the download client must never receive a vetoed release"
    );
    assert!(
        download_submissions.store.lock().await.is_empty(),
        "a vetoed release must never be recorded as a download submission"
    );
}

#[tokio::test]
async fn acquisition_cycle_allows_anime_categorized_nzb_for_a_movie_subject() {
    // Post-review fix: `TV > Anime` is how indexers legitimately file anime
    // FILMS — the gate must not burn Tide Chart Film Gold for being anime.
    let release_title = "Tide.Chart.Film.Gold.2024.1080p.WEB-DL-GRP";
    let anime_categorized_nzb = br#"<?xml version="1.0" encoding="iso-8859-1" ?>
<nzb xmlns="http://www.newzbin.com/DTD/2003/nzb">
<head>
 <meta type="name">Tide.Chart.Film.Gold.2024.1080p.WEB-DL-GRP</meta>
 <meta type="category">TV &gt; Anime</meta>
</head>
<file poster="poster@example.invalid" date="1700000000" subject="[1/1]"></file>
</nzb>"#;
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_category_gate_nzb(Some(anime_categorized_nzb))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );

    let (title, _) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Tide Chart Film Gold", 2024)
            .await;

    app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        download_client.submitted_release_titles.lock().await.len(),
        1,
        "an anime-categorized film must reach the download client"
    );
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(
        failed.is_empty(),
        "nothing about this grab may be burned: {failed:?}"
    );
}

#[tokio::test]
async fn acquisition_cycle_rejected_submit_error_records_failed_signature_not_deferred() {
    // A DownloadSubmitRejected error (definitive SAB rejection) must flow into
    // the hard-failure path — recorded Failed and blocklist-worthy — never the
    // deferred/pending path reserved for unavailable/ambiguous submits.
    let release_title = "Rejected.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::Rejected(
            "sabnzbd rejected the nzb: Duplicate NZB".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );

    let (title, _) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Rejected Movie", 2024).await;

    app.run_background_acquisition_cycle_once().await;

    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert_eq!(
        failed.len(),
        1,
        "a rejected submit must record a failed (blocklist-worthy) signature"
    );
    assert_eq!(
        failed[0].source_title.as_deref(),
        Some("rejected.movie.2024.1080p.web-dl-grp")
    );
    let blocklist = title_blocklist_entries(&app, &title.id).await;
    assert_eq!(
        blocklist.len(),
        1,
        "a rejected submit must blocklist the release for this title: {blocklist:?}"
    );
    assert!(
        blocklist[0].reason.as_deref().is_some_and(|reason| {
            reason.starts_with("grab failed:") && reason.contains("Duplicate NZB")
        }),
        "the entry must say what happened: {:?}",
        blocklist[0].reason
    );
    // A definitive rejection records no download submission.
    assert!(
        download_submissions.store.lock().await.is_empty(),
        "a rejected submit must not record a download submission"
    );
}

#[tokio::test]
async fn acquisition_cycle_duplicate_url_does_not_mark_second_wanted_grabbed_without_submission() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let shared_url = "https://example.invalid/shared-duplicate.nzb";
    let indexer_client = Arc::new(SharedUrlMovieIndexerClient::new(shared_url));
    let (app, user, _) = bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client,
    );

    let (_, first_wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Deferred Movie", 2024).await;
    let (_, second_wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Rejected Movie", 2024).await;

    app.run_background_acquisition_cycle_once().await;

    let submitted_titles = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert_eq!(submitted_titles.len(), 1);
    assert_matches!(
        submitted_titles[0].as_str(),
        "Deferred.Movie.2024.1080p.WEB-DL-GRP" | "Rejected.Movie.2024.1080p.WEB-DL-GRP"
    );

    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1);
    assert_eq!(
        submissions[0].source_title.as_deref(),
        Some(submitted_titles[0].as_str())
    );

    let store = wanted_items.store.lock().await.clone();
    let first = store
        .iter()
        .find(|item| item.id == first_wanted_id)
        .expect("first wanted item");
    let second = store
        .iter()
        .find(|item| item.id == second_wanted_id)
        .expect("second wanted item");
    assert_eq!(
        [first, second]
            .into_iter()
            .filter(|item| item.status == AcquisitionScopeStatus::Grabbed)
            .count(),
        1
    );
    assert_eq!(
        [first, second]
            .into_iter()
            .filter(|item| item.status == AcquisitionScopeStatus::Wanted)
            .count(),
        1,
        "the duplicate URL must not mark both wanted items grabbed"
    );
    assert!(
        store
            .iter()
            .filter_map(|item| item.grabbed_release.as_deref())
            .all(|grabbed_release| !grabbed_release.contains("deduplicated")),
        "duplicate URL handling must not write grabbed dedupe metadata"
    );

    let duplicate_wanted_id = if first.status == AcquisitionScopeStatus::Wanted {
        &first_wanted_id
    } else {
        &second_wanted_id
    };
    let release_decisions = wanted_items.release_decisions.lock().await.clone();
    assert!(release_decisions.iter().any(|decision| {
        decision.wanted_item_id == *duplicate_wanted_id
            && decision.release_url.as_deref() == Some(shared_url)
            && decision.decision_code == "eligible"
    }));
}

#[tokio::test]
async fn insert_pending_release_keeps_literal_passwords_and_drops_blank_ones() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _) = bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
        download_client,
        download_submissions,
        pending_releases.clone(),
        wanted_items.clone(),
        Arc::new(MockIndexerClient),
    );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Pending Password Movie",
        2024,
    )
    .await;
    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("load wanted item")
        .expect("wanted item exists");

    // Provider marker fields are classified by the indexer adapter, so a
    // flag-like value that reaches the host is a literal password.
    for (index, (label, raw, expected)) in [
        ("one", Some("1"), Some("1")),
        ("true", Some("true"), Some("true")),
        ("protected", Some("protected"), Some("protected")),
        ("zero", Some("0"), Some("0")),
        ("false", Some("false"), Some("false")),
        ("empty", Some("  "), None),
        ("absent", None, None),
        ("real", Some("actual-password"), Some("actual-password")),
    ]
    .into_iter()
    .enumerate()
    {
        app.insert_pending_release(
            &wanted,
            &title,
            &format!("Pending.Password.{label}.2024.1080p-GRP"),
            Some("https://example.invalid/pending-password.nzb"),
            Some(DownloadSourceKind::NzbUrl),
            Some(1_000),
            1000 + index as i32,
            None,
            Some("test-indexer"),
            None,
            Some(label),
            10,
            raw,
            Some("2024-01-01T00:00:00Z"),
            None,
            Default::default(),
            None,
        )
        .await;

        let stored = pending_releases
            .store
            .lock()
            .await
            .iter()
            .find(|release| release.release_guid.as_deref() == Some(label))
            .cloned()
            .expect("pending release should be stored");
        assert_eq!(stored.source_password.as_deref(), expected);
    }
}

#[tokio::test]
async fn pending_release_flag_like_password_is_submitted_literally_on_grab() {
    let release_title = "Legacy.Placeholder.Password.Movie.2024.1080p-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Legacy Placeholder Password Movie",
        2024,
    )
    .await;
    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    pending.source_password = Some("1".to_string());
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    let grabbed = app
        .force_grab_pending_release(&user, &pending_id)
        .await
        .expect("force grab pending release");

    // A stored password is literal at the host; marker classification happens
    // in the indexer adapter before a release is parked.
    assert!(grabbed);
    assert_eq!(
        download_client
            .submitted_source_passwords
            .lock()
            .await
            .as_slice(),
        &[Some("1".to_string())]
    );
    assert!(
        release_attempts
            .attempts
            .lock()
            .await
            .iter()
            .all(|attempt| attempt.source_password.as_deref() == Some("1"))
    );
}

#[tokio::test]
async fn pending_grab_fetches_with_the_indexer_key_but_records_the_attempt_without_it() {
    let release_title = "Keyed.Lantern.Movie.2031.1080p.WEB-DL-NOGRP";
    let live_url = "https://indexer.invalid/api?t=get&id=keyed-lantern&apikey=live-indexer-key";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Keyed Lantern Movie", 2031)
            .await;
    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    pending.release_url = Some(live_url.to_string());
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    let grabbed = app
        .force_grab_pending_release(&user, &pending_id)
        .await
        .expect("force grab pending release");

    assert!(grabbed);
    assert_eq!(
        download_client
            .submitted_source_hints
            .lock()
            .await
            .as_slice(),
        &[Some(live_url.to_string())],
        "the download client must receive the credentialed URL it fetches from"
    );
    let attempts = release_attempts.attempts.lock().await;
    assert!(!attempts.is_empty(), "the grab records its attempts");
    for attempt in attempts.iter() {
        assert_eq!(
            attempt.source_hint.as_deref(),
            Some("https://indexer.invalid/api?t=get&id=keyed-lantern&apikey=[redacted]"),
            "an attempt row must never hold the indexer key"
        );
    }
}

#[tokio::test]
async fn legacy_pending_release_real_password_is_preserved_on_grab() {
    let release_title = "Legacy.Real.Password.Movie.2024.1080p-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Legacy Real Password Movie",
        2024,
    )
    .await;
    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    pending.source_password = Some("actual-password".to_string());
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    let grabbed = app
        .force_grab_pending_release(&user, &pending_id)
        .await
        .expect("force grab pending release");

    assert!(grabbed);
    let submitted_passwords = download_client.submitted_source_passwords.lock().await;
    assert_eq!(submitted_passwords.len(), 1);
    assert_matches!(
        submitted_passwords.first().and_then(|password| password.as_deref()),
        Some(password) if password == "actual-password"
    );
    assert!(
        release_attempts
            .attempts
            .lock()
            .await
            .iter()
            .any(|attempt| attempt.source_password.as_deref() == Some("actual-password"))
    );
}

/// Tracker minimums live in the indexer `extra` map, which the pending row does
/// not persist. Migration 0163 gave `pending_releases` four columns for them so
/// a delayed grab reaches the client with the same clamp inputs an immediate
/// grab gets — park time reads them off `extra`, grab time reads them back off
/// the row.
#[tokio::test]
async fn tracker_minimums_survive_the_pending_release_park_and_reach_the_grab() {
    let release_title = "Tracker.Minimums.Movie.2024.1080p-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Tracker Minimums Movie",
        2024,
    )
    .await;
    let wanted = wanted_items
        .store
        .lock()
        .await
        .iter()
        .find(|item| item.id == wanted_id)
        .cloned()
        .expect("wanted item should exist");

    // Shaped like `indexer_adapter.rs` writes them, including the stringified
    // attribute some Torznab proxies emit.
    let mut extra = std::collections::HashMap::new();
    extra.insert("minimum_seed_ratio".to_string(), serde_json::json!(1.5));
    extra.insert(
        "minimum_seed_time_minutes".to_string(),
        serde_json::json!(4320),
    );
    extra.insert("season_pack_seed_ratio".to_string(), serde_json::json!("2"));
    extra.insert(
        "season_pack_seed_time_minutes".to_string(),
        serde_json::json!(10080),
    );

    app.insert_pending_release(
        &wanted,
        &title,
        release_title,
        Some("https://example.invalid/tracker-minimums.nzb"),
        Some(DownloadSourceKind::NzbUrl),
        Some(1_000),
        1000,
        None,
        Some("test-indexer"),
        None,
        Some("tracker-minimums-guid"),
        10,
        None,
        Some("2024-01-01T00:00:00Z"),
        None,
        crate::ReleaseSeedMinimums::from_release_extra(&extra),
        crate::acquisition::seed_goals::seeders_from_extra(&extra),
    )
    .await;

    let parked = pending_releases
        .store
        .lock()
        .await
        .iter()
        .find(|release| release.release_guid.as_deref() == Some("tracker-minimums-guid"))
        .cloned()
        .expect("pending release should be parked");
    assert_eq!(parked.seed_minimums.min_seed_ratio, Some(1.5));
    assert_eq!(parked.seed_minimums.min_seed_time_minutes, Some(4320));
    assert_eq!(parked.seed_minimums.season_pack_seed_ratio, Some(2.0));
    assert_eq!(
        parked.seed_minimums.season_pack_seed_time_minutes,
        Some(10080)
    );

    let grabbed = app
        .force_grab_pending_release(&user, &parked.id)
        .await
        .expect("force grab pending release");
    assert!(grabbed);

    let submitted = download_client.submitted_seed_minimums.lock().await;
    assert_eq!(submitted.as_slice(), &[parked.seed_minimums]);
}

/// Rows parked before migration 0165 read back with every minimum `NULL`. The
/// grab must still go through — it simply falls back to the profile's own goals
/// with no tracker clamp.
#[tokio::test]
async fn pending_releases_parked_before_the_minimums_migration_still_grab() {
    let release_title = "Pre.Migration.Pending.Movie.2024.1080p-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Pre Migration Pending Movie",
        2024,
    )
    .await;
    // `pending_movie_release` mirrors the pre-0165 read-back shape: every
    // minimum `None`.
    let pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    assert_eq!(pending.seed_minimums, crate::ReleaseSeedMinimums::default());
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    let grabbed = app
        .force_grab_pending_release(&user, &pending_id)
        .await
        .expect("force grab pending release");

    assert!(grabbed);
    assert_eq!(
        download_client
            .submitted_seed_minimums
            .lock()
            .await
            .as_slice(),
        &[crate::ReleaseSeedMinimums::default()]
    );
}

/// A tracker that declares no minimum, or declares a nonsense one, must not
/// park a clamp: zero and negative attributes are dropped rather than persisted
/// as a goal of zero.
#[tokio::test]
async fn non_positive_or_absent_release_minimums_are_not_parked() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Junk Minimums Movie", 2024)
            .await;
    let wanted = wanted_items
        .store
        .lock()
        .await
        .iter()
        .find(|item| item.id == wanted_id)
        .cloned()
        .expect("wanted item should exist");

    let mut extra = std::collections::HashMap::new();
    extra.insert("minimum_seed_ratio".to_string(), serde_json::json!(0));
    extra.insert(
        "minimum_seed_time_minutes".to_string(),
        serde_json::json!(-1),
    );
    // `season_pack_*` absent entirely.

    app.insert_pending_release(
        &wanted,
        &title,
        "Junk.Minimums.Movie.2024.1080p-GRP",
        Some("https://example.invalid/junk-minimums.nzb"),
        Some(DownloadSourceKind::NzbUrl),
        Some(1_000),
        1000,
        None,
        Some("test-indexer"),
        None,
        Some("junk-minimums-guid"),
        10,
        None,
        Some("2024-01-01T00:00:00Z"),
        None,
        crate::ReleaseSeedMinimums::from_release_extra(&extra),
        crate::acquisition::seed_goals::seeders_from_extra(&extra),
    )
    .await;

    let parked = pending_releases
        .store
        .lock()
        .await
        .iter()
        .find(|release| release.release_guid.as_deref() == Some("junk-minimums-guid"))
        .cloned()
        .expect("pending release should be parked");
    assert_eq!(
        parked.seed_minimums,
        crate::ReleaseSeedMinimums::default(),
        "non-positive and absent tracker attributes must not become goals"
    );
}

#[tokio::test]
async fn pending_release_submit_unavailable_records_pending_without_failed_signature() {
    let release_title = "Pending.Deferred.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "download client unavailable".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Pending Deferred Movie",
        2024,
    )
    .await;
    let pending_id = Id::new().0;
    let now = Utc::now().to_rfc3339();
    pending_releases
        .insert_pending_release(&PendingRelease {
            http_release: None,
            id: pending_id.clone(),
            wanted_item_id: wanted_id.clone(),
            title_id: title.id.clone(),
            release_title: release_title.to_string(),
            release_url: Some("https://example.invalid/pending-deferred.nzb".to_string()),
            source_kind: Some(DownloadSourceKind::NzbUrl),
            release_size_bytes: Some(1_000),
            release_score: 1000,
            scoring_log_json: None,
            indexer_source: Some("test-indexer".to_string()),
            indexer_id: None,
            release_guid: Some("pending-deferred-guid".to_string()),
            added_at: now.clone(),
            last_observed_at: now.clone(),
            delay_until: now.clone(),
            status: PendingReleaseStatus::Waiting,
            grabbed_at: None,
            source_password: None,
            published_at: Some(now),
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: "pending-deferred-guid".to_string(),
            coverage_identity: format!("scope:{wanted_id}"),
            role: crate::types::PendingReleaseRole::Primary,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("seed pending release");

    // The operator's force gets the refusal back instead of a silent false.
    let refused = app
        .force_grab_pending_release(&user, &pending_id)
        .await
        .expect_err("a forced grab reports the client's refusal");
    assert!(
        refused.is_retryable_download_submit_failure(),
        "{refused:?}"
    );
    assert_eq!(
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .status,
        PendingReleaseStatus::Waiting
    );
    let attempts = release_attempts.attempts.lock().await.clone();
    assert!(
        attempts
            .iter()
            .all(|attempt| attempt.outcome != ReleaseDownloadAttemptOutcome::Failed)
    );
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(failed.is_empty());
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "a transient pending-release submit failure must never blocklist the release"
    );
}

#[derive(Default)]
struct RssRoutingRecordingIndexerClient {
    plans: Mutex<Vec<IndexerRoutingPlan>>,
}

#[async_trait::async_trait]
impl IndexerClient for RssRoutingRecordingIndexerClient {
    async fn search(
        &self,
        query: String,
        _ids: HashMap<String, String>,
        _category: Option<String>,
        _facet: Option<String>,
        _id_search_facet: Option<String>,
        newznab_categories: Option<Vec<String>>,
        indexer_routing: Option<IndexerRoutingPlan>,
        _mode: SearchMode,
        operation: IndexerErrorOperation,
        _season: Option<u32>,
        _episode: Option<u32>,
        _absolute_episode: Option<u32>,
        _year: Option<i32>,
        _tagged_aliases: Vec<TaggedAlias>,
        _learning_context: Option<crate::IndexerSearchLearningContext>,
        _cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        assert!(query.is_empty());
        assert_eq!(operation, IndexerErrorOperation::RssSync);
        assert!(
            newznab_categories.is_none(),
            "RSS must not broadcast categories"
        );
        self.plans
            .lock()
            .await
            .push(indexer_routing.expect("RSS routing"));
        Ok(IndexerSearchResponse {
            next_cursor: None,
            results: Vec::new(),
            completion: crate::IndexerSearchCompletion::Complete,
            indexer_outcomes: Vec::new(),
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
        })
    }
}

#[tokio::test]
async fn scheduled_rss_passes_per_indexer_categories_and_exclusions_to_search() {
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(RssRoutingRecordingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        indexer_client.clone(),
    );
    seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "RSS Routing Movie", 2024).await;
    app.add_title(
        &user,
        NewTitle {
            name: "RSS Routing Series".into(),
            facet: MediaFacet::Series,
            monitored: true,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    for (scope, routing) in [
        (
            "movie",
            serde_json::json!({
                "a": {"enabled": true, "categories": ["2000"], "priority": 1},
                "b": {"enabled": false, "categories": ["2000"], "priority": 1},
                "disabled": {"enabled": false, "categories": ["2000"], "priority": 1}
            }),
        ),
        (
            "series",
            serde_json::json!({
                "a": {"enabled": false, "categories": ["5000"], "priority": 1},
                "b": {"enabled": true, "categories": ["5000", "5070"], "priority": 1},
                "disabled": {"enabled": false, "categories": ["5000"], "priority": 1}
            }),
        ),
        (
            "anime",
            serde_json::json!({
                "a": {"enabled": false, "categories": [], "priority": 1},
                "b": {"enabled": true, "categories": ["5070"], "priority": 1},
                "disabled": {"enabled": false, "categories": ["5070"], "priority": 1}
            }),
        ),
    ] {
        app.services
            .config
            .settings
            .upsert_setting_json(
                SETTINGS_SCOPE_SYSTEM,
                INDEXER_ROUTING_SETTINGS_KEY,
                Some(scope.to_string()),
                routing.to_string(),
                "test",
                None,
            )
            .await
            .expect("seed RSS routing");
    }

    app.run_scheduled_rss_sync().await.expect("RSS sync");

    let plans = indexer_client.plans.lock().await;
    assert_eq!(plans.len(), 1, "RSS should submit one merged search");
    let plan = &plans[0];
    assert_eq!(plan.entries.len(), 3);
    assert_eq!(plan.entries["a"].categories, ["2000"]);
    assert_eq!(plan.entries["b"].categories, ["5000", "5070"]);
    assert!(plan.entries["a"].enabled);
    assert!(plan.entries["b"].enabled);
    assert!(!plan.entries["disabled"].enabled);
    assert!(plan.entries["disabled"].categories.is_empty());
}

#[tokio::test]
async fn scheduled_rss_respects_library_enablement_and_category_overrides() {
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(RssRoutingRecordingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        indexer_client.clone(),
    );
    let (title, _) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "RSS Library Routing Movie",
        2024,
    )
    .await;
    for facet_enabled in [false, true] {
        for scope in ["movie", "series", "anime"] {
            app.services
                .config
                .settings
                .upsert_setting_json(
                    SETTINGS_SCOPE_SYSTEM,
                    INDEXER_ROUTING_SETTINGS_KEY,
                    Some(scope.to_string()),
                    serde_json::json!({
                        "library-only": {"enabled": facet_enabled, "categories": [], "priority": 1}
                    })
                    .to_string(),
                    "test",
                    None,
                )
                .await
                .expect("disable facet routing");
        }

        for (routing, enabled, categories) in [
            (
                serde_json::json!({
                    "library-only": {"enabled": true, "categories": ["2040"], "priority": 1}
                }),
                true,
                vec!["2040"],
            ),
            (
                serde_json::json!({
                    "library-only": {"enabled": true, "categories": [], "priority": 1}
                }),
                true,
                vec!["2000"],
            ),
            // Library plans replace facet plans; a missing entry inherits defaults.
            (
                serde_json::json!({
                    "other": {"enabled": false, "categories": [], "priority": 1}
                }),
                true,
                vec!["2000"],
            ),
            (
                serde_json::json!({
                    "library-only": {"enabled": false, "categories": ["2040"], "priority": 1}
                }),
                false,
                vec![],
            ),
        ] {
            app.services
                .config
                .settings
                .upsert_setting_json(
                    SETTINGS_SCOPE_SYSTEM,
                    INDEXER_ROUTING_SETTINGS_KEY,
                    Some(title.library_id.clone()),
                    routing.to_string(),
                    "test",
                    None,
                )
                .await
                .expect("set library override");
            app.run_scheduled_rss_sync().await.expect("RSS sync");

            let mut plans = indexer_client.plans.lock().await;
            assert_eq!(plans.len(), 1);
            let plan = plans.pop().expect("RSS routing");
            if let Some(entry) = plan.entries.get("library-only") {
                assert_eq!(entry.enabled, enabled);
                assert_eq!(entry.categories, categories);
            } else {
                // An omitted indexer inherits defaults at the search boundary.
                assert!(enabled);
                assert_eq!(categories, ["2000"]);
            }
        }
    }
}

struct PendingStatusAssertingIndexerClient {
    pending_releases: Arc<TrackingPendingReleaseRepo>,
    searches: Arc<Mutex<Vec<String>>>,
    release_title: String,
}

#[async_trait::async_trait]
impl IndexerClient for PendingStatusAssertingIndexerClient {
    async fn search(
        &self,
        query: String,
        _ids: std::collections::HashMap<String, String>,
        _category: Option<String>,
        _facet: Option<String>,
        _id_search_facet: Option<String>,
        _newznab_categories: Option<Vec<String>>,
        _indexer_routing: Option<IndexerRoutingPlan>,
        _mode: SearchMode,
        _operation: IndexerErrorOperation,
        _season: Option<u32>,
        _episode: Option<u32>,
        _absolute_episode: Option<u32>,
        _year: Option<i32>,
        _tagged_aliases: Vec<TaggedAlias>,
        _learning_context: Option<crate::IndexerSearchLearningContext>,
        _cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        let pending_is_still_waiting = self
            .pending_releases
            .store
            .lock()
            .await
            .iter()
            .any(|release| release.status == PendingReleaseStatus::Waiting);
        assert!(
            pending_is_still_waiting,
            "scheduled RSS must fetch fresh releases before deciding the merged pending set"
        );
        self.searches.lock().await.push(query.clone());

        Ok(IndexerSearchResponse {
            next_cursor: None,
            completion: crate::IndexerSearchCompletion::Complete,

            indexer_outcomes: Vec::new(),
            results: vec![IndexerSearchResult {
                http: None,
                indexer_id: None,
                source: "nzbgeek".into(),
                title: self.release_title.clone(),
                link: Some("https://example.invalid/info/rss-ordering".to_string()),
                download_url: Some("https://example.invalid/download/rss-ordering.nzb".to_string()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                size_bytes: None,
                published_at: Some("1970-01-01T00:00:00Z".into()),
                thumbs_up: None,
                thumbs_down: None,
                indexer_languages: None,
                indexer_subtitles: None,
                indexer_grabs: None,
                password_hint: None,
                parsed_release_metadata: Some(Box::new(crate::parse_release_metadata(
                    &self.release_title,
                ))),
                quality_profile_decision: None,
                extra: Default::default(),
                response_attributes: Default::default(),
                guid: Some("guid-rss-ordering".to_string()),
                info_url: Some("https://example.invalid/info/rss-ordering".to_string()),
                provenance: None,
                auto_eligible: None,
                auto_decision_code: None,
                auto_decision_summary: None,
                candidate_token: None,
                queue_scope: None,
                coverage_scope: None,
                release_listing_json: None,
            }],
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
        })
    }
}

/// Answers the worker's due-check with "every indexer is holding", and counts
/// searches so a cycle that runs anyway is visible.
struct DeferredRssIndexerClient {
    searches: Arc<Mutex<Vec<String>>>,
}

#[async_trait::async_trait]
impl IndexerClient for DeferredRssIndexerClient {
    async fn rss_due_indexers(&self) -> AppResult<crate::RssDueIndexers> {
        Ok(crate::RssDueIndexers {
            due: Vec::new(),
            deferred: vec!["indexer-holding".to_string()],
        })
    }

    async fn search(
        &self,
        query: String,
        _ids: std::collections::HashMap<String, String>,
        _category: Option<String>,
        _facet: Option<String>,
        _id_search_facet: Option<String>,
        _newznab_categories: Option<Vec<String>>,
        _indexer_routing: Option<IndexerRoutingPlan>,
        _mode: SearchMode,
        _operation: IndexerErrorOperation,
        _season: Option<u32>,
        _episode: Option<u32>,
        _absolute_episode: Option<u32>,
        _year: Option<i32>,
        _tagged_aliases: Vec<TaggedAlias>,
        _learning_context: Option<crate::IndexerSearchLearningContext>,
        _cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        self.searches.lock().await.push(query);
        Ok(IndexerSearchResponse {
            next_cursor: None,
            completion: crate::IndexerSearchCompletion::Complete,
            indexer_outcomes: Vec::new(),
            results: Vec::new(),
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
        })
    }
}

#[tokio::test]
async fn a_cycle_with_nothing_due_and_nothing_pending_does_no_work() {
    let searches = Arc::new(Mutex::new(Vec::new()));
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
        Arc::new(DeferredRssIndexerClient {
            searches: searches.clone(),
        }),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Quiet Cadence", 2024).await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");
    assert_eq!(report.releases_grabbed, 0);
    assert!(
        searches.lock().await.is_empty(),
        "a tick where every indexer is inside its cadence must not poll"
    );

    // A pending release is the second, independent reason to run: this cycle is
    // the only thing that re-evaluates one, so a quiet feed must not strand it.
    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        "Quiet.Cadence.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );
    pending.indexer_source = Some("nzbgeek".to_string());
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    app.run_scheduled_rss_sync()
        .await
        .expect("run RSS sync with a pending release");
    assert_eq!(
        searches.lock().await.len(),
        1,
        "a held release must still be re-evaluated against a fresh feed"
    );
}

/// Between the cycles the feed cadence admits, a held release is a reason to
/// run only once its delay has run out. A row still inside its delay, or one
/// on standby, would be re-parked exactly as it is, so it polls nothing.
#[tokio::test]
async fn a_held_release_inside_its_delay_does_not_open_a_cycle_early() {
    let searches = Arc::new(Mutex::new(Vec::new()));
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
        Arc::new(DeferredRssIndexerClient {
            searches: searches.clone(),
        }),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Harbor Lights", 2031).await;
    let future = (Utc::now() + chrono::Duration::hours(6)).to_rfc3339();

    let mut waiting = pending_movie_release(
        &wanted_id,
        &title,
        "Harbor.Lights.2031.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );
    waiting.indexer_source = Some("nzbgeek".to_string());
    waiting.delay_until = future.clone();
    let waiting_id = waiting.id.clone();
    pending_releases
        .insert_pending_release(&waiting)
        .await
        .expect("seed waiting release");
    let mut standby = pending_movie_release(
        &wanted_id,
        &title,
        "Harbor.Lights.2031.720p.WEB-DL-GRP",
        PendingReleaseStatus::Standby,
    );
    standby.indexer_source = Some("nzbgeek".to_string());
    pending_releases
        .insert_pending_release(&standby)
        .await
        .expect("seed standby release");

    assert!(
        !app.rss_sync_tick_has_work().await,
        "rows still inside their delay must not admit the tick"
    );
    app.run_scheduled_rss_sync().await.expect("run RSS sync");
    assert!(
        searches.lock().await.is_empty(),
        "rows still inside their delay must not poll a feed that is not due"
    );

    // Once the delay runs out the row is due, exactly as before.
    let elapsed = (Utc::now() - chrono::Duration::minutes(1)).to_rfc3339();
    pending_releases
        .update_pending_release_delay_until(&waiting_id, &elapsed)
        .await
        .expect("delay elapses");
    assert!(app.rss_sync_tick_has_work().await);
    app.run_scheduled_rss_sync().await.expect("run RSS sync");
    assert_eq!(
        searches.lock().await.len(),
        1,
        "an elapsed delay re-evaluates the held release against a fresh feed"
    );
}

#[tokio::test]
async fn scheduled_rss_fetches_before_deciding_due_pending_releases() {
    let pending_title = "Scheduled.Pending.Movie.2024.720p.WEB-DL-GRP";
    // A higher quality tier makes the fresh winner deterministic. Equal
    // releases may legitimately select the durable pending row as the winner.
    let rss_title = "Scheduled.Pending.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_searches = Arc::new(Mutex::new(Vec::new()));
    let indexer_client = Arc::new(PendingStatusAssertingIndexerClient {
        pending_releases: pending_releases.clone(),
        searches: indexer_searches.clone(),
        release_title: rss_title.to_string(),
    });
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client,
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
        indexer_client.clone(),
    );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Scheduled Pending Movie",
        2024,
    )
    .await;
    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        pending_title,
        PendingReleaseStatus::Waiting,
    );
    pending.indexer_source = Some("nzbgeek".to_string());
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(
        report.releases_grabbed,
        1,
        "report={report:?}, pending={:?}, decisions={:?}",
        pending_releases.store.lock().await.as_slice(),
        wanted_items.release_decisions.lock().await.as_slice()
    );
    assert!(
        !indexer_searches.lock().await.is_empty(),
        "fresh RSS should run before the merged pending decision"
    );
    assert_eq!(
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .status,
        PendingReleaseStatus::Superseded
    );
    assert!(
        download_submissions
            .store
            .lock()
            .await
            .iter()
            .any(|submission| submission.source_title.as_deref() == Some(rss_title))
    );
}

#[tokio::test]
async fn expired_pending_releases_break_equal_scores_by_size_fit_before_id() {
    let download_client = Arc::new(StubDownloadClient::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Delayed Size", 2024).await;
    let title = app
        .services
        .catalog
        .titles
        .update_title_hydrated_metadata(
            &title.id,
            TitleMetadataUpdate {
                year: title.year,
                content_status: title.content_status.clone(),
                runtime_minutes: Some(60),
                ..Default::default()
            },
        )
        .await
        .expect("set known movie runtime");
    let mut outlier = pending_movie_release(
        &wanted_id,
        &title,
        "Delayed.Size.2024.1080p.NF.WEB-DL.DDP5.1.x264-NTb",
        PendingReleaseStatus::Waiting,
    );
    outlier.id = "a-size-outlier".into();
    outlier.release_size_bytes = Some(12 * 1_073_741_824);
    let mut plausible = outlier.clone();
    plausible.id = "b-plausible-size".into();
    plausible.release_size_bytes = Some(3_435_973_837);
    plausible.release_url = Some("https://example.invalid/plausible.nzb".into());
    plausible.release_guid = Some("plausible-size-guid".into());
    plausible.release_identity = "plausible-size-guid".into();

    let profile = app.resolve_quality_profile_for_title(&title).await.unwrap();
    let context = app
        .resolve_canonical_scoring_context(&title, &profile)
        .await;
    let facts = |release: &PendingRelease| {
        crate::quality::canonical_context::score_parked_release_title(
            &title,
            &release.release_title,
            release.release_size_bytes,
            None,
            &[],
            &[],
            &context,
        )
    };
    let outlier_facts = facts(&outlier);
    let plausible_facts = facts(&plausible);
    assert!(outlier_facts.allowed && plausible_facts.allowed);
    assert_eq!(outlier_facts.score, plausible_facts.score);
    assert!(outlier_facts.size_fit_penalty > plausible_facts.size_fit_penalty);
    for release in [&outlier, &plausible] {
        pending_releases
            .insert_pending_release(release)
            .await
            .unwrap();
    }

    assert_eq!(app.process_expired_pending_releases().await.unwrap(), 1);
    assert_eq!(
        pending_releases
            .get_pending_release(&plausible.id)
            .await
            .unwrap()
            .unwrap()
            .status,
        PendingReleaseStatus::Grabbed,
        "size fit must win even when the outlier sorts first by ID"
    );
}

#[tokio::test]
async fn expired_pending_release_submit_unavailable_stays_waiting_and_retries() {
    let release_title = "Delayed.Deferred.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "download client unavailable".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Delayed Deferred Movie",
        2024,
    )
    .await;
    let start = Utc::now();
    app.runtime.environment.set_fixed_now_for_tests(Some(start));
    let pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    let grabbed = app
        .process_expired_pending_releases()
        .await
        .expect("process expired pending releases");

    assert_eq!(grabbed, 0);
    let waiting = pending_releases
        .get_pending_release(&pending_id)
        .await
        .expect("load pending release")
        .expect("pending release exists");
    assert_eq!(waiting.status, PendingReleaseStatus::Waiting);
    assert_eq!(
        waiting.last_decision_code.as_deref(),
        Some(
            crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadClientUnavailable
                .as_str()
        )
    );
    assert_eq!(
        waiting.delay_until,
        (start + chrono::Duration::minutes(15)).to_rfc3339(),
        "the refused row waits out the shortest backoff before it is retried"
    );
    assert!(download_submissions.store.lock().await.is_empty());
    let attempts = release_attempts.attempts.lock().await.clone();
    assert!(
        attempts
            .iter()
            .all(|attempt| attempt.outcome != ReleaseDownloadAttemptOutcome::Failed)
    );
    assert!(attempts.iter().any(|attempt| {
        attempt.source_title.as_deref() == Some(release_title)
            && attempt.outcome == ReleaseDownloadAttemptOutcome::Pending
            && attempt
                .error_message
                .as_deref()
                .is_some_and(|message| message.contains("download client unavailable"))
    }));
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(failed.is_empty());

    download_client.set_submit_error(None).await;
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(start + chrono::Duration::minutes(16)));
    let grabbed = app
        .process_expired_pending_releases()
        .await
        .expect("retry expired pending releases");

    assert_eq!(grabbed, 1);
    assert_eq!(
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .status,
        PendingReleaseStatus::Grabbed
    );
    assert!(
        download_submissions
            .store
            .lock()
            .await
            .iter()
            .any(|submission| submission.source_title.as_deref() == Some(release_title))
    );
}

#[tokio::test]
async fn expired_pending_release_client_backoff_grows_with_age_and_is_capped() {
    let release_title = "Backoff.Expired.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "download client unavailable".to_string(),
        )))
        .await;
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Backoff Expired Movie",
        2024,
    )
    .await;
    let start = Utc::now();
    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    pending.added_at = start.to_rfc3339();
    pending.delay_until = start.to_rfc3339();
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");
    let submits = || async { download_client.submitted_release_titles.lock().await.len() };
    let delay_until = || async {
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .delay_until
    };

    // First refusal: the row is 40 minutes old, so it waits 40 minutes.
    let first_try = start + chrono::Duration::minutes(40);
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(first_try));
    assert_eq!(app.process_expired_pending_releases().await.unwrap(), 0);
    assert_eq!(submits().await, 1);
    let first_retry = first_try + chrono::Duration::minutes(40);
    assert_eq!(delay_until().await, first_retry.to_rfc3339());

    // Inside the backoff nothing is listed, so nothing is submitted.
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(first_retry - chrono::Duration::minutes(1)));
    assert_eq!(app.process_expired_pending_releases().await.unwrap(), 0);
    assert_eq!(submits().await, 1, "no retry inside the backoff");

    // Refused again after 80 minutes: the wait doubles.
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(first_retry));
    assert_eq!(app.process_expired_pending_releases().await.unwrap(), 0);
    assert_eq!(submits().await, 2);
    assert_eq!(
        delay_until().await,
        (first_retry + chrono::Duration::minutes(80)).to_rfc3339()
    );

    // Much later the wait stops growing at six hours.
    let late_try = start + chrono::Duration::hours(30);
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(late_try));
    assert_eq!(app.process_expired_pending_releases().await.unwrap(), 0);
    assert_eq!(submits().await, 3);
    assert_eq!(
        delay_until().await,
        (late_try + chrono::Duration::hours(6)).to_rfc3339()
    );
}

#[tokio::test]
async fn expired_pending_release_with_a_gone_source_expires_and_tries_the_next_row() {
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_errors([StubSubmitError::SourceGone("HTTP 404: gone".to_string())])
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Expired Gone Movie", 2024)
            .await;
    let better = pending_movie_release(
        &wanted_id,
        &title,
        "Expired.Gone.Movie.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );
    let worse = pending_movie_release(
        &wanted_id,
        &title,
        "Expired.Gone.Movie.2024.720p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );
    for release in [&better, &worse] {
        pending_releases
            .insert_pending_release(release)
            .await
            .expect("seed pending release");
    }

    assert_eq!(app.process_expired_pending_releases().await.unwrap(), 1);

    let gone = pending_releases
        .get_pending_release(&better.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(gone.status, PendingReleaseStatus::Expired);
    assert_eq!(
        gone.last_decision_code.as_deref(),
        Some(
            crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadSourceGone.as_str()
        )
    );
    assert_eq!(
        pending_releases
            .get_pending_release(&worse.id)
            .await
            .unwrap()
            .unwrap()
            .status,
        PendingReleaseStatus::Grabbed,
        "the next row is tried in the same pass"
    );
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "a gone source is never blocklisted"
    );
}

/// Counts artifact fetches. Each resolves to a magnet, so the submission goes
/// on to the download client.
struct CountingArtifactResolver(std::sync::atomic::AtomicUsize);

impl CountingArtifactResolver {
    fn fetches(&self) -> usize {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[async_trait::async_trait]
impl crate::IndexerArtifactResolver for CountingArtifactResolver {
    async fn resolve_artifact(
        &self,
        _request: &crate::IndexerArtifactResolutionRequest,
    ) -> AppResult<crate::PreparedIndexerArtifact> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(crate::PreparedIndexerArtifact::Resolved(
            crate::ResolvedDownloadArtifact::Magnet {
                uri: "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567".into(),
                info_hash_hint: None,
            },
        ))
    }
}

struct RssBackoffFixture {
    app: AppUseCase,
    title: Title,
    download_client: Arc<StubDownloadClient>,
    pending_releases: Arc<TrackingPendingReleaseRepo>,
    resolver: Arc<CountingArtifactResolver>,
    start: DateTime<Utc>,
}

impl RssBackoffFixture {
    async fn new(release_title: &str, title_name: &str) -> Self {
        let download_client = Arc::new(StubDownloadClient::default());
        download_client
            .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
                "download client unavailable".to_string(),
            )))
            .await;
        let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
        let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
        let (app, user, _) = bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            Arc::new(TrackingDownloadSubmissionRepo::default()),
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(FixedReleaseIndexerClient::new(release_title)),
        );
        let resolver = Arc::new(CountingArtifactResolver(
            std::sync::atomic::AtomicUsize::new(0),
        ));
        let app = app.with_test_overrides(|services| {
            services.with_indexer_artifact_resolver(Some(resolver.clone()))
        });
        let start = Utc::now();
        app.runtime.environment.set_fixed_now_for_tests(Some(start));
        let title = add_rss_target_movie(&app, &user, &wanted_items, title_name).await;
        Self {
            app,
            title,
            download_client,
            pending_releases,
            resolver,
            start,
        }
    }

    fn at(&self, offset: chrono::Duration) -> DateTime<Utc> {
        let now = self.start + offset;
        self.app
            .runtime
            .environment
            .set_fixed_now_for_tests(Some(now));
        now
    }

    async fn submits(&self) -> usize {
        self.download_client
            .submitted_release_titles
            .lock()
            .await
            .len()
    }

    async fn only_row(&self) -> PendingRelease {
        let rows = self.pending_releases.store.lock().await.clone();
        assert_eq!(rows.len(), 1, "{rows:?}");
        rows.into_iter().next().unwrap()
    }

    async fn has_expired_rows(&self, now: DateTime<Utc>) -> bool {
        self.pending_releases
            .has_expired_pending_releases(&now.to_rfc3339())
            .await
            .unwrap()
    }
}

#[tokio::test]
async fn rss_client_refusal_backs_off_before_fetching_the_artifact_again() {
    let fixture = RssBackoffFixture::new(
        "Rss.Backoff.Movie.2024.1080p.WEB-DL-GRP",
        "Rss Backoff Movie",
    )
    .await;
    let unavailable =
        crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadClientUnavailable
            .as_str();

    fixture.app.run_scheduled_rss_sync().await.unwrap();
    assert_eq!(fixture.resolver.fetches(), 1);
    assert_eq!(fixture.submits().await, 1);
    let parked = fixture.only_row().await;
    assert_eq!(parked.status, PendingReleaseStatus::Waiting);
    assert_eq!(parked.last_decision_code.as_deref(), Some(unavailable));
    let first_retry = fixture.start + chrono::Duration::minutes(15);
    assert_eq!(parked.delay_until, first_retry.to_rfc3339());
    assert!(
        !fixture.has_expired_rows(fixture.start).await,
        "the tick pre-flight has no work while the backoff runs"
    );

    // Cycles inside the backoff replay the row without submitting it, and
    // keep its retry time.
    for minutes in [1, 7, 14] {
        let now = fixture.at(chrono::Duration::minutes(minutes));
        fixture.app.run_scheduled_rss_sync().await.unwrap();
        assert_eq!(fixture.resolver.fetches(), 1, "at {minutes} minutes");
        assert_eq!(fixture.submits().await, 1, "at {minutes} minutes");
        let row = fixture.only_row().await;
        assert_eq!(row.status, PendingReleaseStatus::Waiting);
        assert_eq!(row.last_decision_code.as_deref(), Some(unavailable));
        assert_eq!(row.delay_until, first_retry.to_rfc3339());
        assert!(!fixture.has_expired_rows(now).await);
    }

    // Once due it is tried exactly once more; refused again, it waits for as
    // long as it has been known.
    let now = fixture.at(chrono::Duration::minutes(16));
    assert!(fixture.has_expired_rows(now).await);
    fixture.app.run_scheduled_rss_sync().await.unwrap();
    assert_eq!(fixture.resolver.fetches(), 2);
    assert_eq!(fixture.submits().await, 2);
    let row = fixture.only_row().await;
    assert_eq!(row.added_at, fixture.start.to_rfc3339());
    assert_eq!(
        row.delay_until,
        (now + chrono::Duration::minutes(16)).to_rfc3339()
    );
    assert!(!fixture.has_expired_rows(now).await);

    // A day later the wait stops growing at six hours.
    let now = fixture.at(chrono::Duration::hours(24));
    fixture.app.run_scheduled_rss_sync().await.unwrap();
    assert_eq!(fixture.resolver.fetches(), 3);
    assert_eq!(fixture.submits().await, 3);
    assert_eq!(
        fixture.only_row().await.delay_until,
        (now + chrono::Duration::hours(6)).to_rfc3339()
    );
}

#[tokio::test]
async fn rss_client_refusal_grabs_normally_once_the_client_returns() {
    let release_title = "Rss.Backoff.Return.Movie.2024.1080p.WEB-DL-GRP";
    let fixture = RssBackoffFixture::new(release_title, "Rss Backoff Return Movie").await;

    fixture.app.run_scheduled_rss_sync().await.unwrap();
    assert_eq!(fixture.submits().await, 1);

    fixture.download_client.set_submit_error(None).await;
    fixture.at(chrono::Duration::minutes(5));
    fixture.app.run_scheduled_rss_sync().await.unwrap();
    assert_eq!(
        fixture.submits().await,
        1,
        "a returned client is not asked before the backoff ends"
    );

    fixture.at(chrono::Duration::minutes(16));
    let report = fixture.app.run_scheduled_rss_sync().await.unwrap();
    assert_eq!(report.releases_grabbed, 1, "{report:?}");
    assert_eq!(fixture.resolver.fetches(), 2);
    assert_eq!(
        fixture.only_row().await.status,
        PendingReleaseStatus::Grabbed
    );
    assert_eq!(
        fixture
            .download_client
            .submitted_release_titles
            .lock()
            .await
            .last()
            .map(String::as_str),
        Some(release_title)
    );
    assert!(
        title_blocklist_entries(&fixture.app, &fixture.title.id)
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn rss_gone_source_expires_its_pending_row_and_tries_the_next_release() {
    let pending_title = "Rss.Gone.Movie.2024.1080p.WEB-DL-GRP";
    let feed_title = "Rss.Gone.Movie.2024.720p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_errors([StubSubmitError::SourceGone("HTTP 404: gone".to_string())])
        .await;
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _) = bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
        Arc::new(FixedReleaseIndexerClient::new(feed_title)),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Rss Gone Movie", 2024).await;
    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        pending_title,
        PendingReleaseStatus::Waiting,
    );
    pending.indexer_source = Some("nzbgeek".to_string());
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec![pending_title.to_string(), feed_title.to_string()],
        "the gone release is tried first, then the next one in the same pass"
    );
    assert_eq!(report.releases_grabbed, 1, "{report:?}");
    let gone = pending_releases
        .get_pending_release(&pending.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(gone.status, PendingReleaseStatus::Expired);
    assert_eq!(
        gone.last_decision_code.as_deref(),
        Some(
            crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadSourceGone.as_str()
        )
    );
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "a gone source is never blocklisted"
    );
}

#[tokio::test]
async fn expired_pending_release_ambiguous_error_stays_waiting_without_retry() {
    // An ambiguous submit (the request may have been accepted but the response
    // was lost) must be deferred exactly like an unavailable client: the
    // pending release stays Waiting, records a Pending (not Failed) attempt,
    // and is never blocklisted. Later cycles must not blindly repeat the
    // mutation while its acceptance remains uncertain.
    let release_title = "Ambiguous.Deferred.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::Ambiguous(
            "sabnzbd addfile response was lost after the upload was sent".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Ambiguous Deferred Movie",
        2024,
    )
    .await;
    let pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    let grabbed = app
        .process_expired_pending_releases()
        .await
        .expect("process expired pending releases");

    assert_eq!(grabbed, 0);
    assert_eq!(
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .status,
        PendingReleaseStatus::Waiting
    );
    assert!(download_submissions.store.lock().await.is_empty());
    let attempts = release_attempts.attempts.lock().await.clone();
    assert!(
        attempts
            .iter()
            .all(|attempt| attempt.outcome != ReleaseDownloadAttemptOutcome::Failed)
    );
    assert!(attempts.iter().any(|attempt| {
        attempt.source_title.as_deref() == Some(release_title)
            && attempt.outcome == ReleaseDownloadAttemptOutcome::Pending
    }));
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(failed.is_empty());
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "an ambiguous submit must never blocklist the release"
    );

    download_client.set_submit_error(None).await;
    let grabbed = app
        .process_expired_pending_releases()
        .await
        .expect("retry expired pending releases");

    assert_eq!(grabbed, 0);
    assert_eq!(
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .status,
        PendingReleaseStatus::Waiting
    );
    assert_eq!(
        download_client.submitted_release_titles.lock().await.len(),
        1
    );
}

#[tokio::test]
async fn expired_pending_release_non_unavailable_error_expires_release() {
    let release_title = "Delayed.Rejected.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::Validation(
            "release rejected by client routing".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Delayed Rejected Movie",
        2024,
    )
    .await;
    let pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    let grabbed = app
        .process_expired_pending_releases()
        .await
        .expect("process expired pending releases");

    assert_eq!(grabbed, 0);
    assert_eq!(
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .status,
        PendingReleaseStatus::Expired
    );
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].source_title.as_deref(), Some(release_title));
    // The definitive failure also burns the release for this title: the
    // blocklist entry (not the attempt) is what gates search, and it says why.
    let blocklist = title_blocklist_entries(&app, &title.id).await;
    assert_eq!(
        blocklist.len(),
        1,
        "expected one blocklist entry: {blocklist:?}"
    );
    assert_eq!(blocklist[0].release_name.as_str(), release_title);
    assert!(
        blocklist[0].reason.as_deref().is_some_and(|reason| {
            reason.starts_with("grab failed:")
                && reason.contains("release rejected by client routing")
        }),
        "the entry must say what happened: {:?}",
        blocklist[0].reason
    );
}

/// Park one torrent release with `seeders` reported, then promote it with the
/// floor set to `floor`. Returns the app, the pending id, and what the promoter
/// did with the row.
async fn promote_pending_torrent_with_seeders(
    release_title: &str,
    seeders: Option<i64>,
    floor: &str,
) -> (
    AppUseCase,
    User,
    Arc<TrackingPendingReleaseRepo>,
    Arc<TrackingDownloadSubmissionRepo>,
    String,
    u32,
) {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions.clone(),
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Swarm Health Movie", 2024)
            .await;

    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    pending.source_kind = Some(DownloadSourceKind::MagnetUri);
    pending.indexer_id = Some("acquisition-indexer".to_string());
    pending.seeders = seeders;
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    // Raised *after* the release was parked: the whole point is that promotion
    // judges against the threshold in force now, not the one that applied then.
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            MINIMUM_SEEDERS_FLOOR_SETTING_KEY,
            None,
            floor.to_string(),
            "test",
            None,
        )
        .await
        .expect("seed minimum-seeders floor");

    let grabbed = app
        .process_expired_pending_releases()
        .await
        .expect("process expired pending releases");

    (
        app,
        user,
        pending_releases,
        download_submissions,
        pending_id,
        grabbed,
    )
}

#[tokio::test]
async fn automatic_promotion_rejects_a_pending_release_below_the_current_minimum_seeders() {
    // Sonarr re-runs every specification over the pending list on each RSS sync
    // (RssSyncService.cs:42-46) using the seeders stored with the original
    // release; a swarm that died during the delay must not be grabbed.
    let (_app, _user, pending_releases, download_submissions, pending_id, grabbed) =
        promote_pending_torrent_with_seeders("Swarm.Dead.2024.1080p.WEB-DL-GRP", Some(2), "5")
            .await;

    assert_eq!(grabbed, 0);
    assert_eq!(
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .status,
        PendingReleaseStatus::Expired,
        "the automatic path expires what it will not grab, the same as every \
         other rejection it makes"
    );
    assert!(
        download_submissions.store.lock().await.is_empty(),
        "nothing may reach the download client"
    );
}

#[tokio::test]
async fn expired_pending_release_grabs_with_its_frozen_listing_snapshot() {
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        Arc::new(StubDownloadClient::default()),
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Frozen Listing", 2024).await;
    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        "Frozen.Listing.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );
    pending.release_listing_json = Some(STANDBY_LISTING_SNAPSHOT.to_string());
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");

    assert_eq!(
        app.process_expired_pending_releases()
            .await
            .expect("process expired pending releases"),
        1
    );

    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    let promoted = pending_releases
        .get_pending_release(&pending.id)
        .await
        .expect("load pending release")
        .expect("pending release exists");
    let promoted_at = promoted
        .grabbed_at
        .as_deref()
        .expect("promotion records its grab instant");
    assert_scored_1080p_listing(
        submissions[0].release_listing_json.as_deref(),
        Some(standby_listing_stamped_at(promoted_at)),
        "initial",
    );
}

#[tokio::test]
async fn automatic_promotion_grabs_a_pending_release_at_the_current_minimum_seeders() {
    let (_app, _user, pending_releases, download_submissions, pending_id, grabbed) =
        promote_pending_torrent_with_seeders("Swarm.Exact.2024.1080p.WEB-DL-GRP", Some(5), "5")
            .await;

    assert_eq!(grabbed, 1);
    assert_eq!(
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .status,
        PendingReleaseStatus::Grabbed
    );
    let row = pending_releases
        .get_pending_release(&pending_id)
        .await
        .expect("load pending release")
        .expect("pending release exists");
    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    // A row saved before snapshots were stored grabs with a best-effort
    // capture from the row itself.
    let listing = submissions[0].release_listing_json.as_deref();
    let captured_at = crate::quality::release_listing::captured_at_of(listing);
    assert_scored_1080p_listing(
        listing,
        Some(
            crate::quality::release_listing::ReleaseListingSnapshot::capture_from_pending_release(
                &row,
                captured_at,
            )
            .to_json_string(),
        ),
        "initial",
    );
}

#[tokio::test]
async fn automatic_promotion_grabs_a_pending_release_whose_seeders_are_unknown() {
    // Rows parked before migration 0169, and indexers that report no seeder
    // count, both read as unknown — and unknown is always eligible, exactly as
    // `TorrentSeedingSpecification` accepts on every ambiguity.
    let (_app, _user, pending_releases, _submissions, pending_id, grabbed) =
        promote_pending_torrent_with_seeders("Swarm.Unknown.2024.1080p.WEB-DL-GRP", None, "5")
            .await;

    assert_eq!(grabbed, 1);
    assert_eq!(
        pending_releases
            .get_pending_release(&pending_id)
            .await
            .expect("load pending release")
            .expect("pending release exists")
            .status,
        PendingReleaseStatus::Grabbed
    );
}

#[tokio::test]
async fn an_operator_force_grab_bypasses_the_minimum_seeder_re_judge() {
    // Sonarr's manual grab runs no specifications at all: an operator who asks
    // for a release by name has overruled the automatic verdict.
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions.clone(),
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Force Grab Swarm Movie",
        2024,
    )
    .await;
    let mut pending = pending_movie_release(
        &wanted_id,
        &title,
        "Swarm.Forced.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );
    pending.source_kind = Some(DownloadSourceKind::MagnetUri);
    pending.indexer_id = Some("acquisition-indexer".to_string());
    pending.seeders = Some(0);
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            MINIMUM_SEEDERS_FLOOR_SETTING_KEY,
            None,
            "5".to_string(),
            "test",
            None,
        )
        .await
        .expect("seed minimum-seeders floor");

    assert!(
        app.force_grab_pending_release(&user, &pending_id)
            .await
            .expect("force grab should succeed"),
        "the operator path must not re-judge the swarm"
    );
    assert!(!download_submissions.store.lock().await.is_empty());
}

#[tokio::test]
async fn standby_reacquisition_re_judges_the_swarm_before_grabbing() {
    // Standby recovery is an automatic grab with no operator in the loop, so it
    // applies current policy the same way delay expiry does: a stored candidate
    // whose swarm is now below the threshold is expired and the loop falls
    // through to the next one. Reacquiring into a dead swarm just fails again.
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Standby Swarm Recovery".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Failed.Swarm.Release.1080p.WEB-DL",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");

    let standby = |release_title: &str, score: i32, seeders: Option<i64>| PendingRelease {
        profile_slot: scryer_domain::ProfileSlot::main(),
        http_release: None,
        id: Id::new().0,
        wanted_item_id: wanted.id.clone(),
        title_id: title.id.clone(),
        release_title: release_title.to_string(),
        release_url: Some(format!("https://example.com/{release_title}.torrent")),
        source_kind: Some(DownloadSourceKind::TorrentFile),
        release_size_bytes: Some(1_000),
        release_score: score,
        scoring_log_json: None,
        indexer_source: Some("torrent_rss".to_string()),
        indexer_id: Some("standby-indexer".to_string()),
        release_guid: Some(format!("guid-{release_title}")),
        added_at: Utc::now().to_rfc3339(),
        last_observed_at: Utc::now().to_rfc3339(),
        delay_until: Utc::now().to_rfc3339(),
        status: PendingReleaseStatus::Standby,
        grabbed_at: None,
        source_password: None,
        published_at: Some(Utc::now().to_rfc3339()),
        info_hash: None,
        seed_minimums: Default::default(),
        seeders,
        release_identity: format!("guid-{release_title}"),
        coverage_identity: format!("scope:{}", wanted.id),
        role: crate::types::PendingReleaseRole::Fallback,
        last_decision_code: None,
        release_age_unknown: false,
        release_listing_json: None,
    };
    // Tried first (the test repo lists standby rows in insertion order).
    let dead = standby("Standby.Dead.Swarm.1080p.WEB-DL", 200, Some(1));
    let unknown = standby("Standby.Unknown.Swarm.1080p.WEB-DL", 150, None);
    let dead_id = dead.id.clone();
    let unknown_id = unknown.id.clone();
    pending_releases
        .insert_pending_release(&dead)
        .await
        .expect("seed dead-swarm standby");
    pending_releases
        .insert_pending_release(&unknown)
        .await
        .expect("seed unknown-swarm standby");

    // Raised after both were stored: the swarm is judged against the threshold
    // in force at recovery time.
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            MINIMUM_SEEDERS_FLOOR_SETTING_KEY,
            None,
            "5".to_string(),
            "test",
            None,
        )
        .await
        .expect("seed minimum-seeders floor");

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "failed-swarm-job".to_string(),
            release_size_bytes: None,
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Failed.Swarm.Release.1080p.WEB-DL".to_string()),
            info_hash: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed submission");

    *download_client.history_items.lock().await = vec![failed_history_item(
        "failed-swarm-job",
        "Failed.Swarm.Release.1080p.WEB-DL",
    )];

    app.run_background_acquisition_cycle_once().await;

    let stored = pending_releases.store.lock().await.clone();
    let status_of = |id: &str| {
        stored
            .iter()
            .find(|release| release.id == id)
            .map(|release| release.status)
            .expect("standby row exists")
    };
    assert_eq!(
        status_of(&dead_id),
        PendingReleaseStatus::Expired,
        "a standby below the current threshold must be expired, not reacquired"
    );
    assert_eq!(
        status_of(&unknown_id),
        PendingReleaseStatus::Grabbed,
        "an unknown seeder count stays eligible, so recovery falls through to it"
    );
    assert!(
        download_submissions
            .store
            .lock()
            .await
            .iter()
            .any(|submission| submission.source_title.as_deref()
                == Some("Standby.Unknown.Swarm.1080p.WEB-DL"))
    );
}

#[tokio::test]
async fn the_rss_park_path_stores_the_reported_seeder_count_on_the_pending_row() {
    // Binds the park site to the capture: promotion can only re-judge a swarm it
    // was told about, and every promotion test builds its row by hand, so
    // without this the four capture sites are unguarded.
    let release_title = "Rss.Delayed.Swarm.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(
        FixedReleaseIndexerClient::new(release_title)
            .with_seeders(7)
            .with_published_at(Utc::now().to_rfc3339()),
    );
    let (app, user, _release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions.clone(),
            pending_releases.clone(),
            wanted_items.clone(),
            indexer_client,
        );
    let _title = add_rss_target_movie(&app, &user, &wanted_items, "Rss Delayed Swarm Movie").await;

    // A delay profile that holds this release, so the RSS cycle parks it instead
    // of grabbing it. The fixture's release is usenet-shaped because that is the
    // only client the acquisition harness enables; the capture under test reads
    // `extra["seeders"]` and is indifferent to the protocol, and the production
    // park site is the same single call either way.
    replace_delay_profiles(
        &app,
        serde_json::json!([{
            "id": "delay-torrents",
            "name": "Delay torrents",
            "usenet_delay_minutes": 120,
        }]),
    )
    .await
    .expect("seed delay profile catalog");

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_grabbed, 0);
    assert_eq!(report.releases_held, 1);
    let parked = pending_releases.store.lock().await.clone();
    let row = parked
        .iter()
        .find(|release| release.release_title == release_title)
        .expect("the delayed release should have been parked");
    assert_eq!(
        row.seeders,
        Some(7),
        "the park site must persist the count the indexer reported"
    );
}

#[tokio::test]
async fn rss_treats_an_invalid_publication_timestamp_as_unknown_age() {
    let release_title = "Rss.Unknown.Age.Movie.2024.1080p.WEB-DL-GRP";
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(
        FixedReleaseIndexerClient::new(release_title).with_published_at("not-a-timestamp"),
    );
    let offered = indexer_client.release();
    let (app, user, _release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            Arc::new(StubDownloadClient::default()),
            download_submissions.clone(),
            pending_releases.clone(),
            wanted_items.clone(),
            indexer_client,
        );
    let _title = add_rss_target_movie(&app, &user, &wanted_items, "Rss Unknown Age Movie").await;
    replace_delay_profiles(
        &app,
        serde_json::json!([{
            "id": "unknown-age",
            "name": "Unknown age",
            "usenet_delay_minutes": 120,
        }]),
    )
    .await
    .expect("seed delay profile catalog");

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_grabbed, 0);
    assert_eq!(report.releases_held, 1);
    assert!(download_submissions.store.lock().await.is_empty());
    let parked = pending_releases.store.lock().await.clone();
    let row = parked
        .iter()
        .find(|release| release.release_title == release_title)
        .expect("the unknown-age release should have been parked");
    assert_eq!(row.published_at, None);
    assert!(row.release_age_unknown);
    assert_eq!(
        row.last_decision_code.as_deref(),
        Some("release_age_unknown")
    );
    let added_at =
        crate::quality_profile::parse_published_at(&row.added_at).expect("valid first-seen time");
    assert_eq!(
        row.release_listing_json,
        crate::quality::release_listing::ReleaseListingSnapshot::capture_json_from_search_result(
            &offered, added_at,
        ),
        "the RSS hold freezes the listing it scored and parked, captured at park time"
    );
}

#[tokio::test]
async fn pending_release_grab_is_gated_by_the_blocklist_until_the_entry_is_cleared() {
    // A parked release whose title has a blocklist entry for it is rejected by
    // the pending grab gate; clearing the entry re-allows the grab immediately.
    let release_title = "Gated.Pending.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Gated Pending Movie", 2024)
            .await;
    let pending = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Waiting,
    );
    let pending_id = pending.id.clone();
    pending_releases
        .insert_pending_release(&pending)
        .await
        .expect("seed pending release");
    // Grab-path writers keep the indexer casing; the gate normalizes.
    app.services
        .workflow
        .blocklist_repo
        .block(&NewBlocklistEntry {
            title_id: title.id.clone(),
            release_name: release_title.to_ascii_uppercase(),
            indexer_id: String::new(),
            info_hash: None,
            reason: Some("download client failure: corrupt archive".to_string()),
        })
        .await
        .expect("seed blocklist entry");
    let entry_id = app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&title.id, 10)
        .await
        .expect("list blocklist")
        .first()
        .map(|entry| entry.id.clone())
        .expect("the seeded block is listed");

    let grabbed = app
        .force_grab_pending_release(&user, &pending_id)
        .await
        .expect("force grab pending release");
    assert!(!grabbed, "a blocklisted release must not be grabbed");
    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty(),
        "the download client must never receive a blocklisted release"
    );

    app.clear_title_release_blocklist_entry(&user, &entry_id)
        .await
        .expect("clear blocklist entry");

    let grabbed = app
        .force_grab_pending_release(&user, &pending_id)
        .await
        .expect("force grab pending release after clearing the entry");
    assert!(
        grabbed,
        "clearing the entry must re-allow the grab immediately"
    );
    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        &[release_title.to_string()]
    );
}

/// A monitored, missing movie that RSS sync treats as an active target: no
/// pre-seeded wanted row (RSS derives target-ness from library state) and
/// `announced` availability so the undated title is not skipped as unreleased.
async fn add_rss_target_movie(
    app: &AppUseCase,
    user: &User,
    wanted_items: &Arc<TrackingAcquisitionScopeStateRepo>,
    name: &str,
) -> Title {
    let title = app
        .add_title(
            user,
            NewTitle {
                name: name.into(),
                sort_title: Some(name.into()),
                slug: Some(name.to_ascii_lowercase().replace(' ', "-")),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2024),
                content_status: Some("Released".into()),
                min_availability: Some("announced".into()),
                ..Default::default()
            },
        )
        .await
        .expect("create monitored movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    title
}

#[tokio::test]
async fn rss_sync_never_grabs_a_movie_the_availability_gate_blocks() {
    let release_title = "Rss.Gated.Movie.2024.1080p.WEB-DL-GRP";
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            Arc::new(StubDownloadClient::default()),
            download_submissions.clone(),
            Arc::new(TrackingPendingReleaseRepo::default()),
            wanted_items.clone(),
            Arc::new(FixedReleaseIndexerClient::new(release_title)),
        );
    let title = add_rss_target_movie(&app, &user, &wanted_items, "Rss Gated Movie").await;
    // The unhydrated title has no release dates, so `released` is unknown.
    app.update_title_min_availability(&user, &title.id, Some("released".to_string()))
        .await
        .expect("set movie availability");

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_grabbed, 0);
    assert!(download_submissions.store.lock().await.is_empty());
    assert!(release_attempts.attempts.lock().await.is_empty());
}

#[tokio::test]
async fn external_release_is_rejected_for_a_movie_the_availability_gate_blocks() {
    let pending = Arc::new(TrackingPendingReleaseRepo::default());
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        submissions.clone(),
        pending.clone(),
        wanted.clone(),
        Arc::new(MockIndexerClient),
    );
    let title = add_rss_target_movie(&app, &user, &wanted, "Convergent Skyline").await;
    app.update_title_min_availability(&user, &title.id, Some("released".to_string()))
        .await
        .expect("set movie availability");
    let mut input = external_test_input();
    input.name = "Convergent.Skyline.2024.720p.WEB-DL-GRP".into();
    input.published_at = Some(Utc::now());

    let outcome = app
        .submit_external_release(&user, input, &[])
        .await
        .expect("evaluate external release");

    assert_eq!(
        outcome.status,
        crate::ExternalReleaseStatus::Rejected,
        "{outcome:?}"
    );
    assert!(submissions.store.lock().await.is_empty());
    assert!(pending.store.lock().await.is_empty());
}

#[tokio::test]
async fn rss_submit_unavailable_records_pending_without_failed_signature() {
    let release_title = "Rss.Deferred.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "download client api unavailable".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );
    let title = add_rss_target_movie(&app, &user, &wanted_items, "Rss Deferred Movie").await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_fetched, 1);
    assert_eq!(report.releases_matched, 1);
    assert_eq!(report.releases_grabbed, 0);
    assert!(download_submissions.store.lock().await.is_empty());
    let attempts = release_attempts.attempts.lock().await.clone();
    assert!(
        attempts
            .iter()
            .all(|attempt| attempt.outcome != ReleaseDownloadAttemptOutcome::Failed),
        "a transient RSS submit failure must not be recorded as failed: {:?}",
        attempts
            .iter()
            .map(|attempt| (&attempt.source_title, &attempt.outcome))
            .collect::<Vec<_>>()
    );
    let normalized_release_title = crate::normalize_release_name(Some(release_title));
    assert!(
        attempts.iter().any(|attempt| {
            attempt.source_title.as_deref() == normalized_release_title.as_deref()
                && attempt.outcome == ReleaseDownloadAttemptOutcome::Pending
                && attempt
                    .error_message
                    .as_deref()
                    .is_some_and(|message| message.contains("download client api unavailable"))
        }),
        "the RSS grab must have been attempted and recorded Pending: {:?}",
        attempts
            .iter()
            .map(|attempt| (&attempt.source_title, &attempt.outcome))
            .collect::<Vec<_>>()
    );
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(failed.is_empty());
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "a transient RSS submit failure must never blocklist the release"
    );
}

#[tokio::test]
async fn rss_ambiguous_submit_error_defers_without_failed_signature_or_blocklist_entry() {
    // An ambiguous submit may have been accepted: Pending attempt, never
    // blocklisted — the same policy as the pending-release and auto-search paths.
    let release_title = "Rss.Ambiguous.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::Ambiguous(
            "sabnzbd addfile response was lost after the upload was sent".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );
    let title = add_rss_target_movie(&app, &user, &wanted_items, "Rss Ambiguous Movie").await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_matched, 1);
    assert_eq!(report.releases_grabbed, 0);
    assert!(download_submissions.store.lock().await.is_empty());
    let attempts = release_attempts.attempts.lock().await.clone();
    assert!(
        attempts
            .iter()
            .all(|attempt| attempt.outcome != ReleaseDownloadAttemptOutcome::Failed),
        "an ambiguous RSS submit must not be recorded as failed: {:?}",
        attempts
            .iter()
            .map(|attempt| (&attempt.source_title, &attempt.outcome))
            .collect::<Vec<_>>()
    );
    let normalized_release_title = crate::normalize_release_name(Some(release_title));
    assert!(attempts.iter().any(|attempt| {
        attempt.source_title.as_deref() == normalized_release_title.as_deref()
            && attempt.outcome == ReleaseDownloadAttemptOutcome::Pending
    }));
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "an ambiguous RSS submit must never blocklist the release"
    );
}

#[tokio::test]
async fn rss_definitive_submit_error_records_failed_signature_and_blocklist_entry() {
    let release_title = "Rss.Rejected.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::Rejected(
            "sabnzbd rejected the nzb: Duplicate NZB".to_string(),
        )))
        .await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );
    let title = add_rss_target_movie(&app, &user, &wanted_items, "Rss Rejected Movie").await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_matched, 1);
    assert_eq!(report.releases_grabbed, 0);
    assert!(download_submissions.store.lock().await.is_empty());
    let normalized_release_title = crate::normalize_release_name(Some(release_title));
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert_eq!(
        failed.len(),
        1,
        "a definitive RSS submit failure records a Failed attempt"
    );
    assert_eq!(
        failed[0].source_title.as_deref(),
        normalized_release_title.as_deref()
    );
    let blocklist = title_blocklist_entries(&app, &title.id).await;
    assert_eq!(
        blocklist.len(),
        1,
        "a definitive RSS submit failure must blocklist the release: {blocklist:?}"
    );
    assert_eq!(
        Some(blocklist[0].normalized_release_name.as_str()),
        normalized_release_title.as_deref(),
    );
    assert!(
        blocklist[0].reason.as_deref().is_some_and(|reason| {
            reason.starts_with("grab failed:") && reason.contains("Duplicate NZB")
        }),
        "the entry must say what happened: {:?}",
        blocklist[0].reason
    );
    assert!(
        !blocklist[0].indexer_id.is_empty(),
        "the entry must carry the release's download source hint"
    );
}

#[tokio::test]
async fn rss_grab_whose_submission_tracking_fails_remains_uncertain() {
    // The client accepted the job but the download submission could not be
    // persisted. The canonical coordinator retains the uncertain acceptance,
    // so RSS neither burns the release nor issues another client mutation.
    let release_title = "Rss.Untracked.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    *download_submissions.record_submission_error.lock().await =
        Some("download_submissions write failed".to_string());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );
    let title = add_rss_target_movie(&app, &user, &wanted_items, "Rss Untracked Movie").await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_matched, 1);
    assert_eq!(
        report.releases_grabbed, 0,
        "an untracked grab is not reported as grabbed"
    );
    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        &[release_title.to_string()],
        "the client did accept the job"
    );
    assert!(download_submissions.store.lock().await.is_empty());
    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(failed.is_empty());
    assert!(title_blocklist_entries(&app, &title.id).await.is_empty());

    let retry_report = app.run_scheduled_rss_sync().await.expect("retry RSS sync");
    assert_eq!(retry_report.releases_grabbed, 0);
    assert_eq!(
        download_client.submitted_release_titles.lock().await.len(),
        1,
        "an unresolved accepted submission must never be sent twice"
    );
}

#[tokio::test]
async fn acquisition_cycle_submits_paperman_media_request_candidate() {
    let release_title = "Paperman.2012.720p.WEB-DL.AV1.AAC2.0-NTb";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client,
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Paperman".into(),
                sort_title: Some("Paperman".into()),
                slug: Some("paperman".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2012),
                external_ids: vec![
                    ExternalId::new("tvdb".to_string(), "5890".to_string()),
                    ExternalId::new("imdb".to_string(), "tt2388725".to_string()),
                ],
                content_status: Some("Released".to_string()),
                min_availability: Some("announced".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("create Paperman movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    let wanted_id = Id::new().0;
    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: wanted_id.clone(),
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: title.slug.clone(),
            title_facet: Some(MediaFacet::Movie.as_str().to_string()),
            library_id: Some(title.library_id.clone()),
            library_name: Some("Movies".to_string()),
            library_slug: Some("movies".to_string()),
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed Paperman wanted item");

    app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        &[release_title.to_string()]
    );
    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1);
    assert_eq!(submissions[0].title_id, title.id);
    assert_eq!(submissions[0].source_title.as_deref(), Some(release_title));
    assert_eq!(submissions[0].scope, SubmissionScope::Title);

    let decisions = wanted_items.release_decisions.lock().await.clone();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].wanted_item_id, wanted_id);
    assert_eq!(decisions[0].release_title, release_title);
    assert_eq!(decisions[0].decision_code, "eligible");
}

#[tokio::test]
async fn acquisition_cycle_submits_bluey_episode_media_request_candidate() {
    let release_title = "Bluey.S01E01.720p.WEB-DL.AV1.AAC2.0-NTb";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client,
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Bluey".into(),
                sort_title: Some("Bluey".into()),
                slug: Some("bluey-2018".into()),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2018),
                external_ids: vec![ExternalId::new("tvdb".to_string(), "353546".to_string())],
                content_status: Some("Continuing".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("create Bluey series");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Series)
        .await;

    let season = Collection {
        id: Id::new().0,
        title_id: title.id.clone(),
        collection_type: CollectionType::Season,
        collection_index: "1".to_string(),
        label: Some("Season 1".to_string()),
        ordered_path: Some("S01".to_string()),
        narrative_order: None,
        first_episode_number: Some("1".to_string()),
        last_episode_number: Some("1".to_string()),
        monitored: true,
        created_at: Utc::now(),
    };
    app.services
        .catalog
        .shows
        .create_collection(season.clone())
        .await
        .expect("create Bluey season");

    let episode = Episode {
        layout: None,
        id: Id::new().0,
        title_id: title.id.clone(),
        collection_id: Some(season.id.clone()),
        episode_type: EpisodeType::Standard,
        episode_number: Some("1".to_string()),
        season_number: Some("1".to_string()),
        episode_label: Some("S01E01".to_string()),
        title: Some("The Magic Xylophone".to_string()),
        air_date: Some("2018-10-01".to_string()),
        duration_seconds: Some(420),
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: Some("1".to_string()),
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: Some("7214505".to_string()),
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    };
    app.services
        .catalog
        .shows
        .create_episode(episode.clone())
        .await
        .expect("create Bluey episode");

    let wanted_id = Id::new().0;
    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: wanted_id.clone(),
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: title.slug.clone(),
            title_facet: Some(MediaFacet::Series.as_str().to_string()),
            library_id: Some(title.library_id.clone()),
            library_name: Some("Series".to_string()),
            library_slug: Some("series".to_string()),
            episode_id: Some(episode.id.clone()),
            collection_id: Some(season.id.clone()),
            series_movie_link_id: None,
            season_number: Some("1".to_string()),
            episode_number: None,
            media_type: "episode".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed Bluey wanted item");

    app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        &[release_title.to_string()]
    );
    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1);
    assert_eq!(submissions[0].title_id, title.id);
    assert_eq!(submissions[0].source_title.as_deref(), Some(release_title));
    assert_eq!(
        submissions[0].scope,
        SubmissionScope::Episode {
            episode_id: episode.id.clone()
        }
    );

    let decisions = wanted_items.release_decisions.lock().await.clone();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].wanted_item_id, wanted_id);
    assert_eq!(decisions[0].release_title, release_title);
    assert_eq!(decisions[0].decision_code, "eligible");
}

#[tokio::test]
async fn acquisition_cycle_title_submission_still_blocks_movie_search() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Movie Blocking Scope".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create movie");

    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed due movie wanted item");

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "movie-active".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Movie.Blocking.Scope.2024.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record active movie submission");

    *download_client.queue_items.lock().await = vec![DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        id: "movie-active".to_string(),
        title_id: Some(title.id.clone()),
        episode_id: None,
        title_name: title.name.clone(),
        facet: Some("movie".to_string()),
        category: None,
        client_id: "primary".to_string(),
        client_name: "Primary".to_string(),
        client_type: "nzbget".to_string(),
        state: DownloadQueueState::Queued,
        progress_percent: 0,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: None,
        downloaded_bytes: None,
        remaining_seconds: None,
        queued_at: None,
        last_updated_at: None,
        attention_required: false,
        attention_reason_code: None,
        attention_reason: None,
        download_client_item_id: "movie-active".to_string(),
        download_id: None,
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        source_provider: None,
        is_scryer_origin: true,
        tracked_state: None,
        tracked_status: None,
        tracked_status_messages: Vec::new(),
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    }];

    app.run_background_acquisition_cycle_once().await;

    // An active initial title-scoped acquisition owns the empty movie scope.
    assert!(
        indexer_client.searches.lock().await.is_empty(),
        "the scope was searched while a download was in flight"
    );
    let decisions = wanted_items.release_decisions.lock().await.clone();
    assert!(decisions.is_empty());
}

#[tokio::test]
async fn acquisition_cycle_skips_due_search_when_no_download_clients_are_enabled() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client,
        download_submissions,
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    let default_client = app
        .list_download_client_configs(&user, None)
        .await
        .expect("list download client configs")
        .into_iter()
        .next()
        .expect("default download client");
    app.update_download_client_config(
        &user,
        crate::DownloadClientConfigUpdate {
            id: default_client.id.clone(),
            is_enabled: Some(false),
            ..Default::default()
        },
    )
    .await
    .expect("disable default download client");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "No Downloader Search Gate".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;

    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed due movie wanted item");

    app.run_background_acquisition_cycle_once().await;

    assert!(indexer_client.searches.lock().await.is_empty());
}

#[tokio::test]
async fn acquisition_cycle_active_anime_scan_does_not_block_due_movie_search() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client,
        download_submissions,
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Movie Survives Anime Scan".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;

    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed due movie wanted item");

    crate::acquisition_workflow::run_background_acquisition_cycle_with_blocked_facets(
        &app,
        &[MediaFacet::Anime],
        crate::acquisition_workflow::BackgroundAcquisitionPass::Full,
        tokio::time::Instant::now(),
        crate::acquisition_workflow::WalkBudget::Unbounded,
    )
    .await;

    let searches = indexer_client.searches.lock().await.clone();
    assert_eq!(searches.len(), 1);
    assert_eq!(searches[0].query, title.name);
    assert_eq!(searches[0].season, None);
    assert_eq!(searches[0].episode, None);
}

#[tokio::test]
async fn rss_sync_skips_indexer_search_when_no_download_clients_are_enabled() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client,
        download_submissions,
        pending_releases,
        wanted_items,
        indexer_client.clone(),
    );

    let default_client = app
        .list_download_client_configs(&user, None)
        .await
        .expect("list download client configs")
        .into_iter()
        .next()
        .expect("default download client");
    app.update_download_client_config(
        &user,
        crate::DownloadClientConfigUpdate {
            id: default_client.id.clone(),
            is_enabled: Some(false),
            ..Default::default()
        },
    )
    .await
    .expect("disable default download client");

    app.add_title(
        &user,
        NewTitle {
            name: "RSS Skip Without Downloader".into(),
            facet: MediaFacet::Movie,
            monitored: true,
            tags: vec![],
            external_ids: vec![],
            min_availability: None,
            ..Default::default()
        },
    )
    .await
    .expect("create monitored movie");

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert!(indexer_client.searches.lock().await.is_empty());
    assert_eq!(report.releases_fetched, 0);
    assert_eq!(report.releases_matched, 0);
    assert_eq!(report.releases_grabbed, 0);
    assert_eq!(report.releases_held, 0);
}

#[tokio::test]
async fn acquisition_cycle_active_movie_scan_does_not_block_due_series_search() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client,
        download_submissions,
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Series Survives Movie Scan".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create series");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Series)
        .await;

    let season_one = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");

    let episode = app
        .services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season_one.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Pilot".to_string()),
            air_date: Some("2024-01-01".to_string()),
            duration_seconds: Some(1_440),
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
        })
        .await
        .expect("create episode");

    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: Some(episode.id.clone()),
            collection_id: None,
            series_movie_link_id: None,
            season_number: Some("1".to_string()),
            episode_number: None,
            media_type: "episode".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed due series wanted item");

    crate::acquisition_workflow::run_background_acquisition_cycle_with_blocked_facets(
        &app,
        &[MediaFacet::Movie],
        crate::acquisition_workflow::BackgroundAcquisitionPass::Full,
        tokio::time::Instant::now(),
        crate::acquisition_workflow::WalkBudget::Unbounded,
    )
    .await;

    let searches = indexer_client.searches.lock().await.clone();
    assert!(!searches.is_empty());
    assert!(
        searches
            .iter()
            .all(|search| search.query.contains(&title.name)
                && search.season == Some(1)
                && search.episode == Some(1))
    );
    assert_eq!(
        searches
            .iter()
            .filter(|search| search.season.is_none() && search.episode.is_none())
            .count(),
        0,
        "one missing episode must not trigger a title-level series-pack lookup"
    );
}

#[tokio::test]
async fn acquisition_cycle_active_series_scan_defers_due_series_search() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client,
        download_submissions,
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Series Deferred By Series Scan".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create series");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Series)
        .await;

    let season_one = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");

    let episode = app
        .services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season_one.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Pilot".to_string()),
            air_date: Some("2024-01-01".to_string()),
            duration_seconds: Some(1_440),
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
        })
        .await
        .expect("create episode");

    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: Some(episode.id.clone()),
            collection_id: None,
            series_movie_link_id: None,
            season_number: Some("1".to_string()),
            episode_number: None,
            media_type: "episode".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed due series wanted item");

    crate::acquisition_workflow::run_background_acquisition_cycle_with_blocked_facets(
        &app,
        &[MediaFacet::Series],
        crate::acquisition_workflow::BackgroundAcquisitionPass::Full,
        tokio::time::Instant::now(),
        crate::acquisition_workflow::WalkBudget::Unbounded,
    )
    .await;

    assert!(indexer_client.searches.lock().await.is_empty());
}

#[tokio::test]
async fn acquisition_cycle_retries_standby_candidate_during_unrelated_active_scan() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Failure Recovery During Scan".into(),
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
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::minutes(5)).to_rfc3339()),
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Failed.Release.1080p.WEB-DL",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");

    pending_releases
        .insert_pending_release(&PendingRelease {
            http_release: None,
            id: Id::new().0,
            wanted_item_id: wanted.id.clone(),
            title_id: title.id.clone(),
            release_title: "Standby.Release.1080p.WEB-DL".to_string(),
            release_url: Some("https://example.com/standby.nzb".to_string()),
            source_kind: Some(DownloadSourceKind::NzbUrl),
            release_size_bytes: Some(1_000),
            release_score: 150,
            scoring_log_json: None,
            indexer_source: Some("nzbgeek".to_string()),
            indexer_id: None,
            release_guid: Some("guid-standby".to_string()),
            added_at: Utc::now().to_rfc3339(),
            last_observed_at: Utc::now().to_rfc3339(),
            delay_until: Utc::now().to_rfc3339(),
            status: PendingReleaseStatus::Standby,
            grabbed_at: None,
            source_password: None,
            published_at: Some(Utc::now().to_rfc3339()),
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: "guid-standby".to_string(),
            coverage_identity: format!("scope:{}", wanted.id),
            role: crate::types::PendingReleaseRole::Fallback,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("seed standby");

    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "failed-job".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Failed.Release.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record failed submission");

    *download_client.history_items.lock().await = vec![failed_history_item(
        "failed-job",
        "Failed.Release.1080p.WEB-DL",
    )];

    crate::acquisition_workflow::run_background_acquisition_cycle_with_blocked_facets(
        &app,
        &[MediaFacet::Anime],
        crate::acquisition_workflow::BackgroundAcquisitionPass::Full,
        tokio::time::Instant::now(),
        crate::acquisition_workflow::WalkBudget::Unbounded,
    )
    .await;

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec!["Standby.Release.1080p.WEB-DL".to_string()]
    );
}

#[tokio::test]
async fn acquisition_cycle_keeps_an_old_saved_result_for_an_in_flight_grab() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions,
        pending_releases.clone(),
        wanted_items.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Prune During Scan".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: None,
        status: AcquisitionScopeStatus::Grabbed,
        grabbed_release: Some(
            serde_json::json!({
                "title": "Prune.During.Scan.2024.1080p.WEB-DL",
                "score": 100,
                "grabbed_at": Utc::now().to_rfc3339(),
            })
            .to_string(),
        ),
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");

    pending_releases
        .insert_pending_release(&PendingRelease {
            http_release: None,
            id: Id::new().0,
            wanted_item_id: wanted.id.clone(),
            title_id: title.id.clone(),
            release_title: "Stale.Standby.Release".to_string(),
            release_url: Some("https://example.com/stale.nzb".to_string()),
            source_kind: Some(DownloadSourceKind::NzbUrl),
            release_size_bytes: None,
            release_score: 100,
            scoring_log_json: None,
            indexer_source: Some("nzbgeek".to_string()),
            indexer_id: None,
            release_guid: Some("guid-stale".to_string()),
            added_at: (Utc::now() - chrono::Duration::hours(30)).to_rfc3339(),
            last_observed_at: Utc::now().to_rfc3339(),
            delay_until: Utc::now().to_rfc3339(),
            status: PendingReleaseStatus::Standby,
            grabbed_at: None,
            source_password: None,
            published_at: None,
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: "guid-stale".to_string(),
            coverage_identity: format!("scope:{}", wanted.id),
            role: crate::types::PendingReleaseRole::Fallback,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("seed stale standby");

    app.runtime
        .library
        .library_scan_tracker
        .start_session_with_id(
            "anime-scan-during-prune".to_string(),
            MediaFacet::Anime,
            LibraryScanMode::Full,
        )
        .await
        .expect("start anime scan");

    crate::acquisition_workflow::run_background_acquisition_cycle_with_blocked_facets(
        &app,
        &[MediaFacet::Anime],
        crate::acquisition_workflow::BackgroundAcquisitionPass::Full,
        tokio::time::Instant::now(),
        crate::acquisition_workflow::WalkBudget::Unbounded,
    )
    .await;

    // Saved results have no age limit: the 30-hour-old row is still the
    // in-flight grab's next candidate, untouched by the cycle's pruning pass.
    let row = pending_releases
        .store
        .lock()
        .await
        .iter()
        .find(|release| release.release_title == "Stale.Standby.Release")
        .cloned()
        .expect("the old saved result is still there");
    assert_eq!(
        row.status,
        PendingReleaseStatus::Standby,
        "an old saved result is never aged out"
    );
}

#[tokio::test]
async fn trigger_title_mismatch_recovery_search_requeues_only_mismatch_only_items() {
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

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Mismatch Recovery".into(),
                facet: MediaFacet::Anime,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    let recovery_item = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some("2026-04-21T00:00:00Z".to_string()),
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    let untouched_item = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: Some("episode-2".to_string()),
        collection_id: None,
        series_movie_link_id: None,
        season_number: Some("1".to_string()),
        episode_number: None,
        media_type: "episode".to_string(),
        last_search_at: Some("2026-04-21T00:00:00Z".to_string()),
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&recovery_item)
        .await
        .expect("seed recovery item");
    wanted_items
        .upsert_acquisition_scope_state(&untouched_item)
        .await
        .expect("seed untouched item");

    for suffix in 0..3 {
        wanted_items
            .insert_release_decision(&ReleaseDecision {
                id: format!("decision-recovery-{suffix}"),
                wanted_item_id: recovery_item.id.clone(),
                title_id: title.id.clone(),
                release_title: format!("Mismatch.Release.{suffix}"),
                release_url: None,
                release_size_bytes: None,
                decision_code: "title_mismatch".to_string(),
                candidate_score: 100,
                current_score: None,
                score_delta: None,
                explanation_json: None,
                created_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed mismatch decision");
    }
    wanted_items
        .insert_release_decision(&ReleaseDecision {
            id: "decision-untouched-1".to_string(),
            wanted_item_id: untouched_item.id.clone(),
            title_id: title.id.clone(),
            release_title: "Mixed.Release".to_string(),
            release_url: None,
            release_size_bytes: None,
            decision_code: "title_mismatch".to_string(),
            candidate_score: 100,
            current_score: None,
            score_delta: None,
            explanation_json: None,
            created_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed mixed decision");
    wanted_items
        .insert_release_decision(&ReleaseDecision {
            id: "decision-untouched-2".to_string(),
            wanted_item_id: untouched_item.id.clone(),
            title_id: title.id.clone(),
            release_title: "Eligible.Release".to_string(),
            release_url: None,
            release_size_bytes: None,
            decision_code: "eligible".to_string(),
            candidate_score: 120,
            current_score: None,
            score_delta: None,
            explanation_json: None,
            created_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed non-mismatch decision");

    let queued = app
        .trigger_title_mismatch_recovery_search(&user, &title.id)
        .await
        .expect("trigger mismatch recovery");

    assert_eq!(queued, 1);

    // Mismatch recovery re-opens only the mismatch-only scope for
    // convergence (state row reset + coverage pruned); the eligible scope is
    // left untouched. The re-open is the sole state write on the recovery item.
    let updated_recovery = wanted_items
        .get_acquisition_scope_state_by_id(&recovery_item.id)
        .await
        .expect("load recovery item")
        .expect("recovery item exists");
    assert_eq!(updated_recovery.status, AcquisitionScopeStatus::Wanted);
    assert_eq!(
        wanted_items
            .status_update_call_count_for(&recovery_item.id)
            .await,
        1,
        "the mismatch-only scope is re-opened exactly once"
    );
    assert_eq!(
        wanted_items
            .status_update_call_count_for(&untouched_item.id)
            .await,
        0,
        "the eligible scope is never touched by mismatch recovery"
    );
}

#[tokio::test]
async fn trigger_title_mismatch_recovery_search_requeues_every_eligible_scope_past_one_page() {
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
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Mismatch Recovery Many".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    // More eligible scopes than the old single 500-row read held, oldest
    // last, plus one grabbed scope with only mismatches.
    const ELIGIBLE: usize = 520;
    let scope = |n: usize, status: AcquisitionScopeStatus| AcquisitionScopeState {
        id: format!("mismatch-scope-{n:04}"),
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: Some(format!("mismatch-episode-{n:04}")),
        collection_id: None,
        series_movie_link_id: None,
        season_number: Some("1".to_string()),
        episode_number: Some(n.to_string()),
        media_type: "episode".to_string(),
        last_search_at: Some("2026-04-21T00:00:00Z".to_string()),
        status,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: "2026-04-01T00:00:00Z".to_string(),
        updated_at: format!("2026-04-{:02}T00:00:00Z", 28 - (n * 27 / ELIGIBLE)),
    };
    let mut scopes = Vec::from_fn(ELIGIBLE, |n| scope(n, AcquisitionScopeStatus::Wanted));
    scopes.push(scope(ELIGIBLE, AcquisitionScopeStatus::Grabbed));
    for item in &scopes {
        wanted_items
            .upsert_acquisition_scope_state(item)
            .await
            .expect("seed scope");
        wanted_items
            .insert_release_decision(&ReleaseDecision {
                id: format!("{}-decision", item.id),
                wanted_item_id: item.id.clone(),
                title_id: title.id.clone(),
                release_title: "Mismatch.Release".to_string(),
                release_url: None,
                release_size_bytes: None,
                decision_code: "title_mismatch".to_string(),
                candidate_score: 100,
                current_score: None,
                score_delta: None,
                explanation_json: None,
                created_at: "2026-04-21T00:00:00Z".to_string(),
            })
            .await
            .expect("seed mismatch decision");
    }
    // Another writer updates the oldest eligible scopes while the pages are
    // read, one after each read, moving each to the front of the
    // `updated_at` order. Pages taken by offset over that order would repeat
    // one scope and miss another.
    wanted_items.update_after_each_list.lock().await.extend(
        scopes[ELIGIBLE - 3..ELIGIBLE]
            .iter()
            .rev()
            .map(|item| item.id.clone()),
    );

    let queued = app
        .trigger_title_mismatch_recovery_search(&user, &title.id)
        .await
        .expect("trigger mismatch recovery");

    assert_eq!(queued, ELIGIBLE);
    for item in &scopes[..ELIGIBLE] {
        assert_eq!(
            wanted_items.status_update_call_count_for(&item.id).await,
            1,
            "{} is re-opened exactly once",
            item.id
        );
    }
    let oldest = &scopes[ELIGIBLE - 1];
    assert_eq!(
        wanted_items.status_update_call_count_for(&oldest.id).await,
        1,
        "the oldest eligible scope is re-opened too"
    );
    assert_eq!(
        wanted_items
            .status_update_call_count_for(&scopes[ELIGIBLE].id)
            .await,
        0,
        "a grabbed scope is never re-opened by mismatch recovery"
    );
}

#[tokio::test]
async fn acquisition_cycle_drops_saved_results_of_a_completed_scope() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions,
        pending_releases.clone(),
        wanted_items.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Prune Me".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: None,
        status: AcquisitionScopeStatus::Completed,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");

    pending_releases
        .insert_pending_release(&PendingRelease {
            http_release: None,
            id: Id::new().0,
            wanted_item_id: wanted.id.clone(),
            title_id: title.id.clone(),
            release_title: "Stale.Standby.Release".to_string(),
            release_url: Some("https://example.com/stale.nzb".to_string()),
            source_kind: Some(DownloadSourceKind::NzbUrl),
            release_size_bytes: None,
            release_score: 100,
            scoring_log_json: None,
            indexer_source: Some("nzbgeek".to_string()),
            indexer_id: None,
            release_guid: Some("guid-stale".to_string()),
            added_at: (Utc::now() - chrono::Duration::hours(30)).to_rfc3339(),
            last_observed_at: Utc::now().to_rfc3339(),
            delay_until: Utc::now().to_rfc3339(),
            status: PendingReleaseStatus::Standby,
            grabbed_at: None,
            source_password: None,
            published_at: None,
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: "guid-stale".to_string(),
            coverage_identity: format!("scope:{}", wanted.id),
            role: crate::types::PendingReleaseRole::Fallback,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("seed stale standby");

    app.run_background_acquisition_cycle_once().await;

    assert!(
        pending_releases
            .list_all_standby_pending_releases()
            .await
            .expect("list standby")
            .is_empty()
    );
}

// ── RSS match-time targets + pack-granularity grabs ────────────
//
// Target-ness is derived from library state at match time (monitored scope,
// missing or below cutoff); a pre-existing wanted row no longer gates the grab.
// The activity ledger row is materialized on the first anchored write, packs
// converge once at pack granularity, and paused scopes are never grabbed.

/// RSS acquisition bootstrap that exposes the media-file store and quality
/// profiles, so cutoff/upgrade target-ness can be driven from library state.
/// Mirrors `bootstrap_with_acquisition_tracking_and_indexer` otherwise.
async fn bootstrap_rss_with_media_files_and_profiles(
    download_client: Arc<StubDownloadClient>,
    download_submissions: Arc<TrackingDownloadSubmissionRepo>,
    pending_releases: Arc<TrackingPendingReleaseRepo>,
    acquisition_scope_states: Arc<TrackingAcquisitionScopeStateRepo>,
    media_files: Arc<MockMediaFileRepo>,
    quality_profiles: Arc<StoredQualityProfileRepo>,
    indexer_client: Arc<dyn IndexerClient>,
) -> (AppUseCase, User, Arc<StoredSettingsRepo>) {
    let titles = Arc::new(MockTitleRepo::default());
    let shows = Arc::new(MockShowRepo::default());
    let users = Arc::new(MockUserRepo::default());
    // RSS grabs and coverage need a routed indexer for the
    // scope; seed a synthetic direct-Newznab indexer the fake client answers for.
    let indexer_configs = Arc::new(MockIndexerConfigRepo {
        store: Arc::new(Mutex::new(vec![synthetic_direct_nab_indexer_config(
            "acquisition-indexer",
            "newznab",
        )])),
    });
    let download_client_configs = Arc::new(MockDownloadClientConfigRepo::default());
    download_client_configs
        .store
        .try_lock()
        .expect("download client config store should not be contended during bootstrap")
        .push(DownloadClientConfig {
            id: "background-search-default-client".to_string(),
            name: "Background Search Default Client".to_string(),
            client_type: "nzbget".to_string(),
            config_json: "{}".to_string(),
            client_priority: 10_000,
            is_enabled: true,
            status: scryer_domain::DownloadClientStatus::Healthy,
            last_error: None,
            last_seen_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            proxy_config_id: None,
        });
    let release_attempts = Arc::new(MockReleaseAttemptRepo::default());
    let settings = Arc::new(StoredSettingsRepo::default());
    // Point profile resolution at the stored test profile (which shares the
    // default profile id) so its cutoff/upgrade criteria drive RSS target-ness.
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            &format!("\"{}\"", crate::builtin_4k_profile().id),
        )
        .await;

    let linked_libraries = titles.share_library_roots(MockLibraryRepo::default());
    let services = AppServices::builder(
        titles,
        shows,
        users,
        indexer_configs,
        indexer_client,
        download_client,
        download_client_configs,
        release_attempts,
        settings.clone(),
        quality_profiles,
        String::new(),
    )
    .with_domain_events(Arc::new(MockDomainEventRepo::default()))
    .with_download_submissions(download_submissions.clone())
    .with_pending_releases(pending_releases.clone())
    .with_blocklist_repo(Arc::new(MockBlocklistRepo::default()))
    .with_libraries(linked_libraries)
    .with_media_files(media_files)
    .build_partial_for_tests();

    let mut registry = FacetRegistry::new();
    registry.register(Arc::new(MovieFacetHandler));
    registry.register(Arc::new(SeriesFacetHandler::new(
        scryer_domain::MediaFacet::Series,
    )));
    registry.register(Arc::new(SeriesFacetHandler::new(
        scryer_domain::MediaFacet::Anime,
    )));
    let app = AppUseCase::new(
        services,
        JwtAuthConfig {
            issuer: "scryer-test".to_string(),
            jwt_signing_salt: "test-salt".to_string(),
            session_signing_salt: "test-session-salt".to_string(),
        },
        Arc::new(registry),
    );
    let app = app.with_test_overrides(|services| {
        services
            .with_acquisition_state(Arc::new(TrackingAcquisitionStateRepo {
                pending_releases,
                acquisition_scope_states: acquisition_scope_states.clone(),
            }))
            .with_acquisition_scope_states(acquisition_scope_states)
    });
    (app, test_admin_user(), settings)
}

/// A thinned acquisition-state row (no search-scheduler columns) for seeding tests.
fn rfc119_wanted_state(
    title: &Title,
    media_type: &str,
    episode_id: Option<String>,
    status: AcquisitionScopeStatus,
) -> AcquisitionScopeState {
    let now = Utc::now().to_rfc3339();
    AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: title.slug.clone(),
        title_facet: Some(title.facet.as_str().to_string()),
        library_id: Some(title.library_id.clone()),
        library_name: None,
        library_slug: None,
        episode_id,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: media_type.to_string(),
        last_search_at: None,
        status,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: now.clone(),
        updated_at: now,
    }
}

#[tokio::test]
async fn completing_absent_acquisition_state_row_does_not_materialize_completed_row() {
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

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Passive Import Fixture".into(),
                facet: MediaFacet::Movie,
                monitored: false,
                ..Default::default()
            },
        )
        .await
        .expect("create passive import title");

    crate::import_workflow::mark_wanted_completed(&app, &title.id, None, true).await;

    assert!(
        wanted_items.store.lock().await.is_empty(),
        "passive completion must not synthesize acquisition-state rows; convergence derives targets from library state"
    );
}

#[tokio::test]
async fn external_intake_delay_survives_reconstruction_without_indexer_polling() {
    let pending = Arc::new(TrackingPendingReleaseRepo::default());
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        submissions.clone(),
        pending.clone(),
        wanted.clone(),
        Arc::new(MockIndexerClient),
    );
    let title = add_rss_target_movie(&app, &user, &wanted, "Convergent Skyline").await;
    replace_delay_profiles(&app, serde_json::json!([{"id":"external-delay", "name":"Hold announcements", "usenet_delay_minutes":120}])).await.unwrap();
    let mut input = external_test_input();
    // With no incumbent, use a tier upgrade rather than a revision-only tie.
    input.name = "Convergent.Skyline.2024.720p.WEB-DL-GRP".into();
    input.published_at = Some(Utc::now());
    input.flags = vec!["freeleech".into()];
    let first = app
        .submit_external_release(&user, input.clone(), &[])
        .await
        .unwrap();
    assert_eq!(
        first.status,
        crate::ExternalReleaseStatus::Held,
        "{first:?}"
    );
    let second = app
        .submit_external_release(&user, input, &[])
        .await
        .unwrap();
    assert_eq!(second.pending_id, first.pending_id);
    assert!(submissions.store.lock().await.is_empty());
    let rows = pending.store.lock().await.clone();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title_id, title.id);
    let explanation: serde_json::Value =
        serde_json::from_str(rows[0].scoring_log_json.as_deref().unwrap()).unwrap();
    assert_eq!(
        explanation["external_announcement"]["flags"],
        serde_json::json!(["freeleech"])
    );
    let mut better = external_test_input();
    better.name = "Convergent.Skyline.2024.1080p.WEB-DL.PROPER-GRP".into();
    better.download_url = "https://releases.invalid/convergent-proper.nzb".into();
    better.published_at = Some(Utc::now());
    better.flags = vec!["freeleech".into()];
    let better_name = better.name.clone();
    assert_eq!(
        app.submit_external_release(&user, better, &[])
            .await
            .unwrap()
            .status,
        crate::ExternalReleaseStatus::Held
    );
    assert_eq!(pending.store.lock().await.len(), 2);
    // A policy edit makes the ordinary delay admission check eligible;
    // no wall-clock sleep and no RSS/indexer request is needed.
    replace_delay_profiles(&app, serde_json::json!([]))
        .await
        .unwrap();
    assert_eq!(
        app.process_external_pending_releases()
            .await
            .unwrap()
            .submitted,
        1
    );
    assert_eq!(submissions.store.lock().await.len(), 1);
    assert_eq!(
        submissions.store.lock().await[0].source_title.as_deref(),
        Some(better_name.as_str())
    );
    assert!(
        !app.process_external_pending_releases()
            .await
            .unwrap()
            .did_work()
    );
}

#[tokio::test]
async fn external_intake_series_and_anime_packs_preserve_scope_and_permissions() {
    tokio::time::timeout(std::time::Duration::from_mins(2), async {
        for facet in [MediaFacet::Series, MediaFacet::Anime] {
            let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
            let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
            let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
                Arc::new(StubDownloadClient::default()),
                submissions.clone(),
                Arc::new(TrackingPendingReleaseRepo::default()),
                wanted.clone(),
                Arc::new(MockIndexerClient),
            );
            let title = app
                .add_title(
                    &user,
                    NewTitle {
                        name: "Cascade Falls".into(),
                        facet: facet.clone(),
                        monitored: true,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            wanted.remember_title_facet(&title.id, facet).await;
            let season = app
                .create_collection(
                    &user,
                    title.id.clone(),
                    "season".into(),
                    "1".into(),
                    Some("Season 1".into()),
                    None,
                    Some("1".into()),
                    Some("2".into()),
                )
                .await
                .unwrap();
            for episode in 1..=2 {
                app.create_episode(
                    &user,
                    title.id.clone(),
                    Some(season.id.clone()),
                    "standard".into(),
                    Some("1".into()),
                    Some(episode.to_string()),
                    Some(format!("S01E{episode:02}")),
                    Some(format!("S01E{episode:02}")),
                    Some("2024-01-01".into()),
                    Some(1440),
                    false,
                    false,
                )
                .await
                .unwrap();
            }
            let mut input = external_test_input();
            input.name = "Cascade.Falls.S01.COMPLETE.1080p.WEB-DL-GRP".into();
            let mut restricted = user.clone();
            restricted.authorization = scryer_domain::UserAuthorization {
                loaded: true,
                ..Default::default()
            };
            let denied = app
                .submit_external_release(&restricted, input.clone(), &[])
                .await
                .unwrap();
            assert_eq!(denied.status, crate::ExternalReleaseStatus::Rejected);
            assert!(denied.title_id.is_none());
            assert!(submissions.store.lock().await.is_empty());
            let outcome = app
                .submit_external_release(&user, input, &[])
                .await
                .unwrap();
            assert_eq!(
                outcome.status,
                crate::ExternalReleaseStatus::Queued,
                "{outcome:?}"
            );
            let rows = submissions.store.lock().await;
            assert_eq!(rows.len(), 1);
            assert_matches!(
                rows[0].scope,
                SubmissionScope::Collection { .. } | SubmissionScope::EpisodeSet { .. }
            );
        }
    })
    .await
    .expect("bounded external pack fixture");
}

fn external_test_input() -> crate::ExternalReleaseInput {
    crate::ExternalReleaseInput {
        name: "Convergent.Skyline.2024.1080p.WEB-DL-GRP".into(),
        download_url: "https://releases.invalid/convergent.nzb".into(),
        protocol: crate::ExternalReleaseProtocol::Usenet,
        source: "External feed".into(),
        size_bytes: Some(2_000_000_000),
        published_at: Some(Utc::now() - chrono::Duration::days(1)),
        external_ids: Default::default(),
        flags: vec![],
    }
}

#[tokio::test]
async fn external_intake_failed_or_removed_history_does_not_report_duplicate() {
    for failed in [true, false] {
        let client = Arc::new(StubDownloadClient::default().with_unique_job_ids());
        let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
        let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
        let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
            client.clone(),
            submissions.clone(),
            Arc::new(TrackingPendingReleaseRepo::default()),
            wanted.clone(),
            Arc::new(MockIndexerClient),
        );
        let title = add_rss_target_movie(&app, &user, &wanted, "Convergent Skyline").await;
        assert_eq!(
            app.submit_external_release(&user, external_test_input(), &[])
                .await
                .unwrap()
                .status,
            crate::ExternalReleaseStatus::Queued
        );
        if failed {
            client.queue_items.lock().await[0].state = DownloadQueueState::Failed;
        } else {
            client.queue_items.lock().await.clear();
        }
        let previous = submissions.store.lock().await[0].clone();
        submissions
            .update_tracked_state(
                &ClientJobLocator::from_submission(&previous),
                if failed { "failed" } else { "ignored" },
            )
            .await
            .unwrap();
        // Model a settled failure/removal whose acquisition claim was released,
        // leaving the title missing and policy-eligible while history remains.
        wanted.store.lock().await.clear();
        app.runtime
            .acquisition
            .download_submission_guards
            .forget_settled_download(&title.id);
        assert_eq!(
            submissions.store.lock().await.len(),
            1,
            "retain the historical submission"
        );
        let outcome = app
            .submit_external_release(&user, external_test_input(), &[])
            .await
            .unwrap();
        assert_eq!(
            outcome.status,
            crate::ExternalReleaseStatus::Queued,
            "settled failed/removed history must permit normal reacquisition: {outcome:?}"
        );
        assert_ne!(
            outcome.download_id.expect("replacement download identity"),
            previous.download_id.to_string()
        );
        assert_eq!(client.submitted_release_titles.lock().await.len(), 2);
    }
}

#[tokio::test]
async fn external_intake_concurrent_and_repeated_pushes_share_one_submission() {
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted.clone(),
        Arc::new(MockIndexerClient),
    );
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Convergent Skyline".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2024),
                min_availability: Some("announced".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    wanted
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    let (first, second) = tokio::join!(
        app.submit_external_release(&user, external_test_input(), &[]),
        app.submit_external_release(&user, external_test_input(), &[]),
    );
    let statuses = [first.unwrap().status, second.unwrap().status];
    assert!(
        statuses.contains(&crate::ExternalReleaseStatus::Queued),
        "{statuses:?}"
    );
    assert!(
        statuses.contains(&crate::ExternalReleaseStatus::Duplicate),
        "{statuses:?}"
    );
    let again = app
        .submit_external_release(&user, external_test_input(), &[])
        .await
        .unwrap();
    assert_eq!(again.status, crate::ExternalReleaseStatus::Duplicate);
    assert!(again.download_id.is_some());
    let rows = submissions.store.lock().await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].source_provider_id, None);
    assert_eq!(
        rows[0].source_provider_name.as_deref(),
        Some("External feed")
    );
}

#[tokio::test]
async fn external_intake_rejects_unmatched_unmonitored_and_wrong_facet() {
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        Arc::new(TrackingAcquisitionScopeStateRepo::default()),
        Arc::new(MockIndexerClient),
    );
    assert_eq!(
        app.submit_external_release(&user, external_test_input(), &[])
            .await
            .unwrap()
            .status,
        crate::ExternalReleaseStatus::Rejected
    );
    app.add_title(
        &user,
        NewTitle {
            name: "Convergent Skyline".into(),
            facet: MediaFacet::Movie,
            monitored: false,
            year: Some(2024),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        app.submit_external_release(&user, external_test_input(), &[])
            .await
            .unwrap()
            .status,
        crate::ExternalReleaseStatus::Rejected
    );
    assert_eq!(
        app.submit_external_release(&user, external_test_input(), &[MediaFacet::Series])
            .await
            .unwrap()
            .status,
        crate::ExternalReleaseStatus::Rejected
    );
    assert!(submissions.store.lock().await.is_empty());
}

/// A missing, monitored movie with NO acquisition-state row is upgraded from a
/// matching RSS release: the wanted-row gate is gone, and the grab
/// materializes the state row and transitions it to grabbed.
#[tokio::test]
async fn rss_grabs_missing_movie_with_no_wanted_row_and_creates_state_row() {
    let release_title = "Convergent.Skyline.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client =
        Arc::new(FixedReleaseIndexerClient::new(release_title).with_listing_facts());
    let offered = indexer_client.release();
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client,
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Convergent Skyline".into(),
                sort_title: Some("Convergent Skyline".into()),
                slug: Some("convergent-skyline".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2024),
                content_status: Some("Released".into()),
                min_availability: Some("announced".into()),
                ..Default::default()
            },
        )
        .await
        .expect("create monitored movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;

    // No wanted row exists for this scope before the sync.
    assert!(
        wanted_items
            .get_acquisition_scope_state_for_title(&title.id, None)
            .await
            .expect("query wanted")
            .is_none()
    );

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(
        report.releases_grabbed, 1,
        "missing monitored movie is grabbed"
    );
    // The grab materialized the state row and transitioned it to grabbed.
    let seeded = wanted_items
        .get_acquisition_scope_state_for_title(&title.id, None)
        .await
        .expect("query wanted")
        .expect("state row materialized on grab");
    assert_eq!(seeded.status, AcquisitionScopeStatus::Grabbed);
    assert!(
        download_submissions
            .store
            .lock()
            .await
            .iter()
            .any(|submission| submission.title_id == title.id
                && submission.scope == SubmissionScope::Title),
        "movie grab records a title-scope submission"
    );
    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    let listing = submissions[0].release_listing_json.as_deref();
    let captured_at = crate::quality::release_listing::captured_at_of(listing);
    assert_scored_1080p_listing(
        listing,
        crate::quality::release_listing::ReleaseListingSnapshot::capture_json_from_search_result(
            &offered,
            captured_at,
        ),
        "initial",
    );
}

#[tokio::test]
async fn manual_best_release_grab_persists_the_listing_it_was_offered() {
    let release_title = "Lantern.Meridian.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client =
        Arc::new(FixedReleaseIndexerClient::new(release_title).with_listing_facts());
    let offered = indexer_client.release();
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client,
    );
    let (title, _wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Lantern Meridian", 2024)
            .await;

    let outcome = app
        .queue_best_release(
            &user,
            &title.id,
            SubmissionScope::Title,
            SubmissionConflictPolicy::Abort,
        )
        .await
        .expect("queue best release");
    assert_matches!(outcome, QueueDownloadOutcome::Queued(_));

    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    let listing = submissions[0].release_listing_json.as_deref();
    let captured_at = crate::quality::release_listing::captured_at_of(listing);
    assert_scored_1080p_listing(
        listing,
        crate::quality::release_listing::ReleaseListingSnapshot::capture_json_from_search_result(
            &offered,
            captured_at,
        ),
        "initial",
    );
}

#[tokio::test]
async fn rss_library_quality_profile_overrides_global_profile() {
    let release_2160p = "Profiled.Horizon.2024.2160p.WEB-DL-GRP";
    let release_1080p = "Profiled.Horizon.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let media_files = Arc::new(MockMediaFileRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            crate::builtin_4k_profile(),
            crate::builtin_1080p_profile(),
        ])
        .await;
    let indexer_client = Arc::new(MultiReleaseIndexerClient::new(vec![
        release_2160p,
        release_1080p,
    ]));
    let (app, user, settings) = bootstrap_rss_with_media_files_and_profiles(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        media_files,
        quality_profiles,
        indexer_client,
    )
    .await;

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Profiled Horizon".into(),
                sort_title: Some("Profiled Horizon".into()),
                slug: Some("profiled-horizon".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2024),
                content_status: Some("Released".into()),
                min_availability: Some("announced".into()),
                ..Default::default()
            },
        )
        .await
        .expect("create monitored movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            &title.library_id,
            "\"1080p\"",
        )
        .await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_grabbed, 1);
    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1);
    assert_eq!(submissions[0].source_title.as_deref(), Some(release_1080p));
}

#[tokio::test]
async fn rss_refuses_a_pack_on_identity_before_quality_and_never_takes_another_years_film() {
    // 2160p, so the 1080p profile would refuse every one of them on quality;
    // the recorded reason must be what they are, not what they look like.
    let releases = [
        "Quillon 2000 2160p BluRay x265-SYNTH",
        "Quillon.2000.2160p.WEB-DL.DDP5.1.H.265-SYNTH",
        "Quillon (2000) [2160p] [BluRay]",
        "[SynthSubs] Quillon (01-12) [2160p]",
    ];
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            crate::builtin_4k_profile(),
            crate::builtin_1080p_profile(),
        ])
        .await;
    let (app, user, settings) = bootstrap_rss_with_media_files_and_profiles(
        Arc::new(StubDownloadClient::default()),
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        Arc::new(MockMediaFileRepo::default()),
        quality_profiles,
        Arc::new(MultiReleaseIndexerClient::new(releases.to_vec())),
    )
    .await;
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Quillon".into(),
                sort_title: Some("Quillon".into()),
                slug: Some("quillon".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2028),
                min_availability: Some("announced".into()),
                ..Default::default()
            },
        )
        .await
        .expect("create monitored movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            &title.library_id,
            "\"1080p\"",
        )
        .await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_grabbed, 0);
    assert!(download_submissions.store.lock().await.is_empty());
    let decisions = wanted_items.release_decisions.lock().await.clone();
    let code_for = |release: &str| {
        decisions
            .iter()
            .find(|decision| decision.release_title == release)
            .map(|decision| decision.decision_code.clone())
    };
    // The feed never pairs another year's film with this title at all; if a
    // lane ever does, it must say why.
    for release in &releases[..3] {
        assert_matches!(
            code_for(release).as_deref(),
            None | Some("title_year_mismatch"),
            "{release}: {:?}",
            code_for(release)
        );
    }
    assert_eq!(
        code_for(releases[3]).as_deref(),
        Some("episodic_release_for_movie")
    );
}

#[tokio::test]
async fn add_and_queue_reuse_reconciles_quality_profile_before_submission() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            crate::builtin_4k_profile(),
            crate::builtin_1080p_profile(),
        ])
        .await;
    let (app, user, _) = bootstrap_rss_with_media_files_and_profiles(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items,
        Arc::new(MockMediaFileRepo::default()),
        quality_profiles,
        Arc::new(MockIndexerClient),
    )
    .await;
    let request = NewTitle {
        name: "Reconciled Queued Movie".into(),
        facet: MediaFacet::Movie,
        monitored: true,
        options: scryer_domain::TitleOptions::from_tag_bag(&[
            "scryer:quality-profile:4k".to_string()
        ]),
        external_ids: vec![ExternalId::new("tvdb".to_string(), "765432".to_string())],
        ..Default::default()
    };
    let existing = app
        .add_title_with_outcome(&user, request.clone())
        .await
        .expect("seed 4k title");

    let outcome = app
        .add_title_and_queue_download_with_options_patch_outcome_in_library(
            &user,
            NewTitle {
                tags: vec![],
                ..request
            },
            existing.title.library_id.clone(),
            TitleOptionsPatch {
                quality_profile_id: Some(Some("1080p".to_string())),
                ..Default::default()
            },
            QueuedReleaseSelection {
                indexer_id: None,
                source_hint: Some("https://example.invalid/releases/reconciled.nzb".to_string()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Reconciled.Queued.Movie.2026.1080p.WEB-DL".to_string()),
                source_password: None,
                info_hash_hint: None,
                size_bytes: None,
                seeders: None,
            },
        )
        .await
        .expect("reused add and queue should succeed");

    assert!(outcome.reused_existing_title);
    assert_eq!(outcome.title.id, existing.title.id);
    assert_eq!(
        outcome.title.options.quality_profile_id.as_deref(),
        Some("1080p")
    );
    assert_eq!(download_submissions.store.lock().await.len(), 1);
    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        &["Reconciled Queued Movie".to_string()]
    );
}

#[tokio::test]
async fn rss_reused_add_clears_4k_override_and_blocks_2160p_via_library_1080p() {
    let release_2160p = "Reused.Profiled.Horizon.2024.2160p.WEB-DL-GRP";
    let release_1080p = "Reused.Profiled.Horizon.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let media_files = Arc::new(MockMediaFileRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            crate::builtin_4k_profile(),
            crate::builtin_1080p_profile(),
        ])
        .await;
    let indexer_client = Arc::new(MultiReleaseIndexerClient::new(vec![
        release_2160p,
        release_1080p,
    ]));
    let (app, user, settings) = bootstrap_rss_with_media_files_and_profiles(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        media_files,
        quality_profiles,
        indexer_client,
    )
    .await;
    let request = NewTitle {
        name: "Reused Profiled Horizon".into(),
        sort_title: Some("Reused Profiled Horizon".into()),
        slug: Some("reused-profiled-horizon".into()),
        facet: MediaFacet::Movie,
        monitored: true,
        options: scryer_domain::TitleOptions::from_tag_bag(&[
            "scryer:quality-profile:4k".to_string()
        ]),
        external_ids: vec![ExternalId::new("tvdb".to_string(), "975310".to_string())],
        year: Some(2024),
        content_status: Some("Released".into()),
        min_availability: Some("announced".into()),
        ..Default::default()
    };
    let existing = app
        .add_title_with_outcome(&user, request.clone())
        .await
        .expect("seed 4k override");
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            &existing.title.library_id,
            "\"1080p\"",
        )
        .await;

    let reused = app
        .add_title_with_options_patch_outcome_in_library(
            &user,
            NewTitle {
                tags: vec![],
                ..request
            },
            existing.title.library_id.clone(),
            TitleOptionsPatch {
                quality_profile_id: Some(None),
                ..Default::default()
            },
        )
        .await
        .expect("reuse should clear the explicit profile override");
    assert!(reused.reused_existing_title);
    assert_eq!(reused.title.id, existing.title.id);
    assert_eq!(reused.title.options.quality_profile_id, None);
    wanted_items
        .remember_title_facet(&reused.title.id, MediaFacet::Movie)
        .await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_grabbed, 1);
    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1);
    assert_eq!(submissions[0].source_title.as_deref(), Some(release_1080p));
}

/// A paused scope is never grabbed even when it is a monitored, missing target
/// with a matching release (user intent wins).
#[tokio::test]
async fn rss_does_not_grab_paused_scope() {
    let release_title = "Paused.Harbor.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client,
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Paused Harbor".into(),
                sort_title: Some("Paused Harbor".into()),
                slug: Some("paused-harbor".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2024),
                content_status: Some("Released".into()),
                min_availability: Some("announced".into()),
                ..Default::default()
            },
        )
        .await
        .expect("create monitored movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    wanted_items
        .upsert_acquisition_scope_state(&rfc119_wanted_state(
            &title,
            "movie",
            None,
            AcquisitionScopeStatus::Paused,
        ))
        .await
        .expect("seed paused state row");

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_grabbed, 0, "paused scope is never grabbed");
    assert!(download_submissions.store.lock().await.is_empty());
}

#[tokio::test]
async fn rss_title_visit_reuses_catalog_reads_across_episodes_and_packs() {
    assert_rss_title_visit_read_budget(MediaFacet::Series, false).await;
}

#[tokio::test]
async fn rss_pending_replay_hits_the_narrow_query_with_its_frozen_row_id() {
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        submissions.clone(),
        pending.clone(),
        wanted.clone(),
        Arc::new(FixedFeedRssIndexerClient { results: vec![] }),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted, "RSS Replay Guard", 2024).await;
    let mut release = pending_movie_release(
        &wanted_id,
        &title,
        "RSS.Replay.Guard.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Waiting,
    );
    release.indexer_source = Some("nzbgeek".into());
    release.release_listing_json = Some(STANDBY_LISTING_SNAPSHOT.into());
    let pending_id = pending.insert_pending_release(&release).await.unwrap();
    pending.active_title_reads.lock().await.clear();
    pending.title_history_reads.store(0, Ordering::SeqCst);

    let report =
        crate::test_wait::within_deadline("RSS pending replay", app.run_scheduled_rss_sync())
            .await
            .expect("RSS replay cycle");
    assert_eq!(report.releases_grabbed, 1, "{report:?}");
    assert_eq!(
        *pending.active_title_reads.lock().await,
        vec![(title.id, vec![pending_id])],
        "replay must pass the exact durable row ID through the narrow query"
    );
    assert_eq!(
        pending.title_history_reads.load(Ordering::SeqCst),
        0,
        "replay must not fall back to loading the title's entire pending history"
    );
    let submitted = submissions.store.lock().await;
    assert_eq!(submitted.len(), 1);
    let snapshot: serde_json::Value = serde_json::from_str(
        submitted[0]
            .release_listing_json
            .as_deref()
            .expect("frozen listing"),
    )
    .unwrap();
    assert_eq!(
        snapshot["extra"]["synthetic_listing_attribute"], "standby",
        "the narrow lookup must preserve the replay's frozen facts"
    );
}

#[tokio::test]
async fn rss_anime_title_visit_reuses_catalog_reads_through_subject_resolution() {
    assert_rss_title_visit_read_budget(MediaFacet::Anime, false).await;
}

#[tokio::test]
async fn rss_title_visit_refreshes_blocklist_after_the_first_submission() {
    assert_rss_title_visit_read_budget(MediaFacet::Anime, true).await;
}

async fn assert_rss_title_visit_read_budget(facet: MediaFacet, block_later_scopes: bool) {
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let pending = Arc::new(TrackingPendingReleaseRepo::default());
    let blocklist = Arc::new(MockBlocklistRepo::default());
    let client = Arc::new(StubDownloadClient::default().with_unique_job_ids());
    let release_names = [
        "Cascade.Falls.S01E01.1080p.WEB-DL-GRP",
        "Cascade.Falls.S01E02.1080p.WEB-DL-GRP",
        "Cascade.Falls.S01.COMPLETE.1080p.WEB-DL-GRP",
    ];
    // Ordinary series exercise two episodes plus a season pack. The anime
    // bridge fixture exercises two unambiguous episode scopes.
    let evaluated_scopes = if facet == MediaFacet::Anime { 2 } else { 3 };
    let results = release_names
        .iter()
        .copied()
        .take(evaluated_scopes)
        .map(|name| {
            let mut result = FixedReleaseIndexerClient::new(name)
                .with_listing_facts()
                .release();
            result.guid = Some(name.to_string());
            result.download_url = Some(format!("https://example.invalid/{name}.nzb"));
            result
        })
        .collect();
    let (mut app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        client.clone(),
        submissions.clone(),
        pending.clone(),
        wanted.clone(),
        Arc::new(FixedFeedRssIndexerClient { results }),
    );
    let shows = Arc::new(MockShowRepo::default());
    let files = Arc::new(MockMediaFileRepo::default());
    app.services.catalog.shows = shows.clone();
    app = app.with_test_overrides(|services| {
        services
            .with_media_files(files.clone())
            .with_blocklist_repo(blocklist.clone())
    });
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Cascade Falls".into(),
                facet: facet.clone(),
                monitored: true,
                content_status: Some("Continuing".into()),
                ..Default::default()
            },
        )
        .await
        .expect("series");
    wanted.remember_title_facet(&title.id, facet.clone()).await;
    if facet == MediaFacet::Anime {
        shows
            .replace_anime_numbering_bridge(
                &title.id,
                Some(&scryer_domain::AnimeNumberingBridge {
                    source: Default::default(),
                    generated_on: "2026-01-01".into(),
                    corroborating_order: None,
                    seasons: vec![scryer_domain::AnimeCommunitySeason {
                        index: 1,
                        absolute_start: Some(1),
                        ..Default::default()
                    }],
                }),
            )
            .await
            .expect("numbering bridge");
    }
    let season = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season 1".into()),
            None,
            Some("1".into()),
            Some("2".into()),
        )
        .await
        .expect("season");
    let mut ids = Vec::new();
    for number in 1..=2 {
        let episode = app
            .create_episode(
                &user,
                title.id.clone(),
                Some(season.id.clone()),
                "standard".into(),
                Some(number.to_string()),
                Some("1".into()),
                Some(format!("S01E{number:02}")),
                Some(format!("Episode {number}")),
                Some("2024-01-01".into()),
                Some(1_440),
                false,
                false,
            )
            .await
            .expect("episode");
        ids.push(episode.id);
    }
    let before = [
        shows.title_episode_reads.load(Ordering::SeqCst),
        shows.title_collection_reads.load(Ordering::SeqCst),
        files.title_file_reads.load(Ordering::SeqCst),
    ];
    let bridge_reads_before = shows.anime_bridge_reads.load(Ordering::SeqCst);
    let cutoff_reads_before = files.primary_cutoff_reads.load(Ordering::SeqCst);
    let blocklist_reads_before = blocklist.title_reads.load(Ordering::SeqCst);
    submissions.list_for_title_calls.lock().await.clear();
    submissions.active_unbound_title_calls.lock().await.clear();
    pending.active_title_reads.lock().await.clear();
    pending.title_history_reads.store(0, Ordering::SeqCst);
    let report = if block_later_scopes {
        let release_first = Arc::new(tokio::sync::Notify::new());
        *client.submit_gate.lock().await = Some(release_first.clone());
        let block_after_first_enters = async {
            crate::test_wait::within_deadline(
                "first RSS submission",
                client.submit_started.notified(),
            )
            .await;
            // The first scope passed its guards. Change the exclusion while it
            // is in the client, before any later scope can be evaluated.
            for name in release_names {
                blocklist
                    .block(&NewBlocklistEntry {
                        title_id: title.id.clone(),
                        release_name: name.into(),
                        indexer_id: String::new(),
                        info_hash: None,
                        reason: Some("blocked during RSS visit".into()),
                    })
                    .await
                    .unwrap();
            }
            *client.submit_gate.lock().await = None;
            release_first.notify_one();
        };
        let (report, ()) = tokio::join!(
            crate::test_wait::within_deadline(
                "RSS guard refresh cycle",
                app.run_scheduled_rss_sync()
            ),
            block_after_first_enters,
        );
        report.expect("RSS cycle")
    } else {
        crate::test_wait::within_deadline("RSS read budget cycle", app.run_scheduled_rss_sync())
            .await
            .expect("RSS cycle")
    };
    let expected_grabs = if block_later_scopes { 1 } else { 2 };
    assert_eq!(
        report.releases_grabbed,
        expected_grabs,
        "report: {report:?}; submissions: {:?}",
        submissions.store.lock().await
    );
    let submitted = submissions.store.lock().await;
    assert_eq!(submitted.len(), expected_grabs);
    for id in ids.iter().filter(|_| !block_later_scopes) {
        assert!(submitted.iter().any(|item| item.scope
            == SubmissionScope::Episode {
                episode_id: id.clone()
            }));
    }
    let after = [
        shows.title_episode_reads.load(Ordering::SeqCst),
        shows.title_collection_reads.load(Ordering::SeqCst),
        files.title_file_reads.load(Ordering::SeqCst),
    ];
    assert_eq!(
        std::array::from_fn::<usize, 3, _>(|i| after[i] - before[i]),
        [2, 1, 0],
        "one shared evaluation read, plus the canonical submission guard's independent episode read"
    );
    assert_eq!(
        shows.anime_bridge_reads.load(Ordering::SeqCst) - bridge_reads_before,
        1,
        "routing, scoring and subject resolution share the numbering bridge"
    );
    assert_eq!(
        files.primary_cutoff_reads.load(Ordering::SeqCst) - cutoff_reads_before,
        1,
        "RSS uses one compact projection and never falls back to full title-file rows"
    );
    assert_eq!(
        pending.title_history_reads.load(Ordering::SeqCst),
        0,
        "RSS must not rehydrate terminal pending history"
    );
    let active_reads = pending.active_title_reads.lock().await;
    assert_eq!(
        active_reads.len(),
        evaluated_scopes,
        "pending state is refreshed for every evaluated scope, even when scoring excludes its release"
    );
    assert!(
        active_reads
            .iter()
            .all(|(id, replay_ids)| id == &title.id && replay_ids.is_empty())
    );
    // A scope whose every release the refreshed exclusion removed reaches its
    // grab attempt with no candidate to look up, so it reads nothing.
    assert_eq!(
        blocklist.title_reads.load(Ordering::SeqCst) - blocklist_reads_before,
        evaluated_scopes * 2 - usize::from(block_later_scopes),
        "every scoring batch refreshes exclusions; every grab attempt with a candidate checks them independently"
    );
    assert_eq!(
        *submissions.active_unbound_title_calls.lock().await,
        vec![title.id.clone()],
        "the guarded canonical submission still checks uncertain acceptance"
    );
    assert_eq!(
        *submissions.list_for_title_calls.lock().await,
        vec![title.id.clone(), title.id.clone()],
        "one queue snapshot plus an independent read under the canonical submission guard"
    );
}

/// A season pack matching two monitored, missing episodes is grabbed once at
/// pack granularity: a single submission carrying the pack submission
/// scope, not one grab per member episode.
#[tokio::test]
async fn rss_grabs_season_pack_once_at_pack_granularity() {
    let release_title = "Cascade.Falls.S01.COMPLETE.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        indexer_client,
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Cascade Falls".into(),
                sort_title: Some("Cascade Falls".into()),
                slug: Some("cascade-falls".into()),
                facet: MediaFacet::Series,
                monitored: true,
                content_status: Some("Continuing".into()),
                ..Default::default()
            },
        )
        .await
        .expect("create monitored series");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Series)
        .await;

    let season = app
        .create_collection(
            &user,
            title.id.clone(),
            "season".into(),
            "1".into(),
            Some("Season 1".into()),
            None,
            Some("1".into()),
            Some("2".into()),
        )
        .await
        .expect("create season");
    let mut episode_ids = Vec::new();
    for episode_number in 1..=2 {
        let episode = app
            .create_episode(
                &user,
                title.id.clone(),
                Some(season.id.clone()),
                "standard".into(),
                Some("1".into()),
                Some(episode_number.to_string()),
                Some(format!("S01E{episode_number:02}")),
                Some(format!("S01E{episode_number:02}")),
                Some("2024-01-01".into()),
                Some(1_440),
                false,
                false,
            )
            .await
            .expect("create episode");
        episode_ids.push(episode.id);
    }

    // No per-episode wanted rows exist — the pack is a target purely from
    // library state (both members monitored + missing).
    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(
        report.releases_grabbed, 1,
        "the pack is grabbed exactly once"
    );
    let submissions = download_submissions.store.lock().await.clone();
    assert_eq!(
        submissions.len(),
        1,
        "the pack is submitted once, not once per member episode"
    );
    // The pack submission carries the pack scope (season collection or the
    // covered episode set), never a single-episode scope.
    let scope = &submissions[0].scope;
    assert_matches!(
        scope,
        SubmissionScope::Collection { .. } | SubmissionScope::EpisodeSet { .. },
        "pack submission uses a pack scope, got {scope:?}"
    );
}

/// A scope whose current file already meets the profile cutoff is not grabbed:
/// the cutoff early-return stays authoritative for "satisfied → skip".
#[tokio::test]
async fn rss_does_not_grab_cutoff_met_movie() {
    let release_title = "Settled.Bay.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let media_files = Arc::new(MockMediaFileRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    // A profile whose cutoff is 1080p: an existing 2160p file is at/above cutoff.
    let mut cutoff_profile = crate::builtin_4k_profile();
    cutoff_profile.criteria.cutoff_tier = Some("1080P".to_string());
    quality_profiles.set_profiles(vec![cutoff_profile]).await;
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, _) = bootstrap_rss_with_media_files_and_profiles(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        media_files.clone(),
        quality_profiles,
        indexer_client,
    )
    .await;

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Settled Bay".into(),
                sort_title: Some("Settled Bay".into()),
                slug: Some("settled-bay".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2024),
                content_status: Some("Released".into()),
                min_availability: Some("announced".into()),
                ..Default::default()
            },
        )
        .await
        .expect("create monitored movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    // Existing primary title-level file at 2160p — at/above the 1080p cutoff.
    media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            role: MediaFileRole::Primary,
            file_path: "/data/movies/settled-bay-2160p.mkv".to_string(),
            quality_label: Some("2160P".to_string()),
            acquisition_score: Some(10_000),
            ..Default::default()
        })
        .await
        .expect("insert cutoff-met file");

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(
        report.releases_grabbed, 0,
        "a cutoff-met scope is not grabbed"
    );
    assert!(download_submissions.store.lock().await.is_empty());
}

/// A below-cutoff scope with NO wanted row is upgraded from a matching release:
/// the derived target is missing-or-below-cutoff, and the absence of a state row
/// evaluates as `AcceptInitial` (no `current_score` baseline) so the release is
/// grabbed and the row is materialized.
#[tokio::test]
async fn rss_upgrades_below_cutoff_movie_with_no_wanted_row() {
    let release_title = "Rising.Tide.2024.2160p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let media_files = Arc::new(MockMediaFileRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    // Cutoff at 2160p: a 720p file is below cutoff, so the scope is a target.
    let mut profile = crate::builtin_4k_profile();
    profile.criteria.cutoff_tier = Some("2160P".to_string());
    quality_profiles.set_profiles(vec![profile]).await;
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, _) = bootstrap_rss_with_media_files_and_profiles(
        download_client,
        download_submissions.clone(),
        pending_releases,
        wanted_items.clone(),
        media_files.clone(),
        quality_profiles,
        indexer_client,
    )
    .await;

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Rising Tide".into(),
                sort_title: Some("Rising Tide".into()),
                slug: Some("rising-tide".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2024),
                content_status: Some("Released".into()),
                min_availability: Some("announced".into()),
                ..Default::default()
            },
        )
        .await
        .expect("create monitored movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    // Existing 720p primary file — below the 2160p cutoff.
    media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            role: MediaFileRole::Primary,
            file_path: "/data/movies/rising-tide-720p.mkv".to_string(),
            quality_label: Some("720P".to_string()),
            acquisition_score: Some(100),
            ..Default::default()
        })
        .await
        .expect("insert below-cutoff file");

    assert!(
        wanted_items
            .get_acquisition_scope_state_for_title(&title.id, None)
            .await
            .expect("query wanted")
            .is_none()
    );

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(
        report.releases_grabbed, 1,
        "a below-cutoff scope with no row is upgraded"
    );
    let seeded = wanted_items
        .get_acquisition_scope_state_for_title(&title.id, None)
        .await
        .expect("query wanted")
        .expect("state row materialized on grab");
    assert_eq!(seeded.status, AcquisitionScopeStatus::Grabbed);
}

#[tokio::test]
async fn list_pending_releases_for_wanted_item_page_windows_and_counts() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _) = bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
        download_client,
        download_submissions,
        pending_releases.clone(),
        wanted_items.clone(),
        Arc::new(MockIndexerClient),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Paged Pending Movie", 2024)
            .await;

    // Seed five waiting pending releases with descending scores so the
    // release_score-DESC page ordering is deterministic.
    for index in 0..5 {
        let mut pending = pending_movie_release(
            &wanted_id,
            &title,
            &format!("Paged.Pending.{index}.2024.1080p-GRP"),
            PendingReleaseStatus::Waiting,
        );
        pending.release_score = 1000 - index * 10;
        pending_releases
            .insert_pending_release(&pending)
            .await
            .expect("seed pending release");
    }

    // Page 2 (limit 2, offset 2) is the third and fourth highest-scored rows,
    // and the total reflects every matching row, not just the page.
    let (page, total) = app
        .list_pending_releases_for_wanted_item_page(&user, &wanted_id, 2, 2)
        .await
        .expect("page pending releases");
    assert_eq!(total, 5);
    assert_eq!(page.len(), 2);
    assert_eq!(page[0].release_score, 980);
    assert_eq!(page[1].release_score, 970);

    // The trailing page returns only the remaining row.
    let (tail, tail_total) = app
        .list_pending_releases_for_wanted_item_page(&user, &wanted_id, 2, 4)
        .await
        .expect("tail pending releases");
    assert_eq!(tail_total, 5);
    assert_eq!(tail.len(), 1);
    assert_eq!(tail[0].release_score, 960);
}

#[tokio::test]
async fn list_release_decisions_offset_paginates_within_title() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _) = bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
        download_client,
        download_submissions,
        pending_releases,
        wanted_items.clone(),
        Arc::new(MockIndexerClient),
    );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Paged Decisions Movie",
        2024,
    )
    .await;

    for index in 0..5 {
        wanted_items
            .insert_release_decision(&ReleaseDecision {
                id: format!("decision-page-{index}"),
                wanted_item_id: wanted_id.clone(),
                title_id: title.id.clone(),
                release_title: format!("Paged.Decision.{index}"),
                release_url: None,
                release_size_bytes: None,
                decision_code: "eligible".to_string(),
                candidate_score: 100,
                current_score: None,
                score_delta: None,
                explanation_json: None,
                created_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed release decision");
    }

    // limit 2, offset 2 skips the first window in storage rather than in memory.
    let (page, page_total) = app
        .list_release_decisions_page(
            &user,
            crate::ReleaseDecisionsQuery {
                wanted_item_id: None,
                title_id: Some(title.id.clone()),
                limit: 2,
                offset: 2,
                skip_total: false,
                explanation: crate::ExplanationRead::Read,
            },
        )
        .await
        .expect("page release decisions");
    assert_eq!(page_total, 5);
    assert_eq!(page.len(), 2);
    assert_eq!(page[0].id, "decision-page-2");
    assert_eq!(page[1].id, "decision-page-3");

    // A caller that reads no total gets the same page without a count.
    let (uncounted, uncounted_total) = app
        .list_release_decisions_page(
            &user,
            crate::ReleaseDecisionsQuery {
                wanted_item_id: None,
                title_id: Some(title.id.clone()),
                limit: 2,
                offset: 2,
                skip_total: true,
                explanation: crate::ExplanationRead::Skip,
            },
        )
        .await
        .expect("uncounted release decisions");
    assert_eq!(uncounted_total, 0);
    assert_eq!(
        uncounted
            .iter()
            .map(|decision| &decision.id)
            .collect::<Vec<_>>(),
        page.iter().map(|decision| &decision.id).collect::<Vec<_>>()
    );

    let (tail, tail_total) = app
        .list_release_decisions_page(
            &user,
            crate::ReleaseDecisionsQuery {
                wanted_item_id: None,
                title_id: Some(title.id.clone()),
                limit: 2,
                offset: 4,
                skip_total: false,
                explanation: crate::ExplanationRead::Read,
            },
        )
        .await
        .expect("tail release decisions");
    assert_eq!(tail_total, 5);
    assert_eq!(tail.len(), 1);
    assert_eq!(tail[0].id, "decision-page-4");
}

// ── Ambiguous-identity parking (NeedsReview) ─────────────────────────────────

/// Returns quality-allowed releases for every search. The fixture can place an
/// unambiguous release ahead of the bare ambiguous release to cover the ordering
/// regression without changing the indexer's configured score.
struct AmbiguousIdentityIndexerClient {
    release_titles: Vec<String>,
}

#[async_trait]
impl IndexerClient for AmbiguousIdentityIndexerClient {
    async fn search(
        &self,
        _query: String,
        _ids: std::collections::HashMap<String, String>,
        _category: Option<String>,
        _facet: Option<String>,
        _id_search_facet: Option<String>,
        _newznab_categories: Option<Vec<String>>,
        _indexer_routing: Option<IndexerRoutingPlan>,
        _mode: SearchMode,
        _operation: IndexerErrorOperation,
        _season: Option<u32>,
        _episode: Option<u32>,
        _absolute_episode: Option<u32>,
        _year: Option<i32>,
        _tagged_aliases: Vec<TaggedAlias>,
        _learning_context: Option<crate::IndexerSearchLearningContext>,
        _cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        Ok(IndexerSearchResponse {
            next_cursor: None,
            completion: crate::IndexerSearchCompletion::Complete,

            indexer_outcomes: Vec::new(),
            results: self
                .release_titles
                .iter()
                .map(|release_title| {
                    let release_slug = release_title.replace(' ', ".");
                    IndexerSearchResult {
                        http: None,
                        indexer_id: None,
                        source: "nzbgeek".into(),
                        title: release_title.clone(),
                        link: Some(format!("https://example.invalid/info/{release_slug}")),
                        download_url: Some(format!(
                            "https://example.invalid/download/{release_slug}.nzb"
                        )),
                        source_kind: Some(DownloadSourceKind::NzbUrl),
                        size_bytes: Some(1_000_000_000),
                        published_at: Some("1970-01-01T00:00:00Z".into()),
                        thumbs_up: None,
                        thumbs_down: None,
                        indexer_languages: None,
                        indexer_subtitles: None,
                        indexer_grabs: None,
                        password_hint: None,
                        parsed_release_metadata: Some(Box::new(crate::parse_release_metadata(
                            release_title,
                        ))),
                        quality_profile_decision: Some(
                            crate::quality::profile::QualityProfileDecision {
                                release_score: 100,
                                scoring_log: Vec::new(),
                                allowed: true,
                                block_codes: Vec::new(),
                                preference_score: 100,
                                tier_index: Some(0),
                                size_fit_penalty: 0,
                                revision_preference: 0,
                                language: Default::default(),
                                decision_pipeline: Default::default(),
                                decided_by: None,
                            },
                        ),
                        extra: Default::default(),
                        response_attributes: Default::default(),
                        guid: Some(format!("guid-{release_slug}")),
                        info_url: Some(format!("https://example.invalid/info/{release_slug}")),
                        provenance: None,
                        auto_eligible: None,
                        auto_decision_code: None,
                        auto_decision_summary: None,
                        candidate_token: None,
                        queue_scope: None,
                        coverage_scope: None,
                        release_listing_json: None,
                    }
                })
                .collect(),
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
        })
    }
}

/// Seeds the Tide Chart incident pair — two monitored library titles sharing the
/// canonical key `tide chart` — and returns the app plus the wanted scope for the
/// live-action title.
async fn ambiguous_identity_fixture() -> (
    AppUseCase,
    User,
    scryer_domain::Title,
    String,
    Arc<TrackingPendingReleaseRepo>,
    Arc<MockReleaseAttemptRepo>,
    Arc<StubDownloadClient>,
) {
    let (app, user, title, wanted_id, pending_releases, release_attempts, download_client, _) =
        ambiguous_identity_fixture_with_releases(&["Tide.Chart.1080p.WEB-DL.x264-GRP"]).await;
    (
        app,
        user,
        title,
        wanted_id,
        pending_releases,
        release_attempts,
        download_client,
    )
}

async fn ambiguous_identity_fixture_with_releases(
    release_titles: &[&str],
) -> (
    AppUseCase,
    User,
    scryer_domain::Title,
    String,
    Arc<TrackingPendingReleaseRepo>,
    Arc<MockReleaseAttemptRepo>,
    Arc<StubDownloadClient>,
    Arc<TrackingAcquisitionScopeStateRepo>,
) {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client: Arc<dyn IndexerClient> = Arc::new(AmbiguousIdentityIndexerClient {
        release_titles: release_titles
            .iter()
            .map(|title| (*title).to_string())
            .collect(),
    });
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            indexer_client,
        );

    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Tide Chart", 2023).await;
    // The collider: same canonical key, different work, no wanted row of its
    // own — it exists purely as library-local evidence that the name is shared.
    app.add_title(
        &user,
        NewTitle {
            name: "Tide Chart".into(),
            facet: MediaFacet::Movie,
            monitored: true,
            year: Some(1999),
            slug: Some("tide-chart-anime".into()),
            content_status: Some("Released".to_string()),
            min_availability: Some("released".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("create colliding title");

    (
        app,
        user,
        title,
        wanted_id,
        pending_releases,
        release_attempts,
        download_client,
        wanted_items,
    )
}

#[tokio::test]
async fn background_acquisition_parks_ambiguous_best_candidate_for_review() {
    let (app, _user, title, wanted_id, pending_releases, _release_attempts, download_client) =
        ambiguous_identity_fixture().await;

    app.run_background_acquisition_cycle_once().await;

    let parked = pending_releases
        .list_pending_releases_for_title(&title.id)
        .await
        .expect("list pending releases for title");
    assert_eq!(
        parked.len(),
        1,
        "the best ambiguous candidate is parked once"
    );
    assert_eq!(parked[0].status, PendingReleaseStatus::NeedsReview);
    assert_eq!(parked[0].wanted_item_id, wanted_id);
    assert_eq!(parked[0].release_title, "Tide.Chart.1080p.WEB-DL.x264-GRP");
    assert_eq!(
        parked[0].last_decision_code.as_deref(),
        Some("ambiguous_identity"),
        "the review row names why it is waiting on a human"
    );
    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty(),
        "an ambiguous candidate must never be submitted"
    );

    // Repeated cycles must not pile up review rows for the same scope.
    app.run_background_acquisition_cycle_once().await;
    assert_eq!(
        pending_releases
            .list_pending_releases_for_title(&title.id)
            .await
            .expect("list pending releases for title")
            .len(),
        1
    );
}

#[tokio::test]
async fn background_acquisition_parks_ambiguous_candidate_without_skipping_eligible_release() {
    let eligible = "Tide.Chart.2023.720p.WEB-DL.AV1.AAC2.0-NTb";
    let ambiguous = "Tide.Chart.1080p.WEB-DL.x264-GRP";

    for release_titles in [[eligible, ambiguous], [ambiguous, eligible]] {
        let (
            app,
            user,
            title,
            wanted_id,
            pending_releases,
            _release_attempts,
            download_client,
            wanted_items,
        ) = ambiguous_identity_fixture_with_releases(&release_titles).await;
        app.create_download_client_config(
            &user,
            NewDownloadClientConfig {
                name: "NZBGet".to_string(),
                client_type: "nzbget".to_string(),
                config_json: "{}".to_string(),
                client_priority: 1,
                is_enabled: true,
                proxy_config_id: None,
            },
        )
        .await
        .expect("create download client config");

        app.run_background_acquisition_cycle_once().await;

        let parked = pending_releases
            .list_pending_releases_for_title(&title.id)
            .await
            .expect("list pending releases for title");
        assert_eq!(parked.len(), 1, "the bare release is still reviewable");
        assert_eq!(parked[0].status, PendingReleaseStatus::NeedsReview);
        assert_eq!(parked[0].wanted_item_id, wanted_id);
        assert_eq!(parked[0].release_title, ambiguous);
        let decisions = wanted_items.release_decisions.lock().await;
        let decision_codes = decisions
            .iter()
            .map(|decision| format!("{}:{}", decision.release_title, decision.decision_code))
            .collect::<Vec<_>>();
        // Results are ordered by quality tier before score (Sonarr's comparer
        // order), so the higher-resolution ambiguous release is now considered
        // — and recorded as ambiguous — before the eligible one. What matters is
        // that it is still parked rather than queued, and that the eligible
        // candidate is still recorded eligible and still the one submitted.
        assert!(
            decision_codes.contains(&format!("{eligible}:eligible")),
            "the eligible candidate must remain eligible, got {decision_codes:?}"
        );
        assert!(
            decision_codes
                .iter()
                .all(|code| code == &format!("{eligible}:eligible")
                    || code == &format!("{ambiguous}:ambiguous_identity")),
            "no candidate may be recorded with an unexpected code, got {decision_codes:?}"
        );
        drop(decisions);
        assert_eq!(
            download_client
                .submitted_release_titles
                .lock()
                .await
                .as_slice(),
            [eligible],
            "the eligible release still queues"
        );
    }
}

#[tokio::test]
async fn queue_best_release_parks_ambiguous_candidate_while_queuing_eligible_release() {
    let eligible = "Tide.Chart.2023.720p.WEB-DL.AV1.AAC2.0-NTb";
    let ambiguous = "Tide.Chart.1080p.WEB-DL.x264-GRP";

    for release_titles in [[eligible, ambiguous], [ambiguous, eligible]] {
        let (
            app,
            user,
            title,
            wanted_id,
            pending_releases,
            _release_attempts,
            download_client,
            wanted_items,
        ) = ambiguous_identity_fixture_with_releases(&release_titles).await;

        let outcome = app
            .queue_best_release(
                &user,
                &title.id,
                SubmissionScope::Title,
                SubmissionConflictPolicy::Abort,
            )
            .await
            .expect("queue best release");
        let QueueDownloadOutcome::Queued(queued) = outcome else {
            panic!("eligible release should queue without a conflict");
        };
        assert_eq!(queued.job_id, format!("job-for-{}", title.id));

        let parked = pending_releases
            .list_pending_releases_for_title(&title.id)
            .await
            .expect("list pending releases for title");
        assert_eq!(parked.len(), 1, "the ambiguous release is parked once");
        assert_eq!(parked[0].status, PendingReleaseStatus::NeedsReview);
        assert_eq!(parked[0].wanted_item_id, wanted_id);
        assert_eq!(parked[0].release_title, ambiguous);
        assert_eq!(
            parked[0].last_decision_code.as_deref(),
            Some("ambiguous_identity"),
            "the review row names why it is waiting on a human"
        );
        {
            let decisions = wanted_items.release_decisions.lock().await;
            assert!(
                decisions
                    .iter()
                    .any(|decision| decision.title_id == title.id
                        && decision.wanted_item_id == wanted_id
                        && decision.release_title == ambiguous
                        && decision.decision_code == "ambiguous_identity"),
                "the parked rejection is recorded for diagnostics, got {:?}",
                decisions
                    .iter()
                    .map(|decision| format!(
                        "{}:{}",
                        decision.release_title, decision.decision_code
                    ))
                    .collect::<Vec<_>>()
            );
        }
        let parked_listing = parked[0].release_listing_json.as_deref();
        assert!(
            parked_listing.is_some(),
            "the review park keeps its listing"
        );
        assert_eq!(
            crate::quality::release_listing::captured_at_of(parked_listing),
            chrono::DateTime::parse_from_rfc3339(&parked[0].added_at)
                .expect("added_at")
                .with_timezone(&chrono::Utc),
            "the listing is captured when the row is parked"
        );
        assert_eq!(
            download_client
                .submitted_release_titles
                .lock()
                .await
                .as_slice(),
            ["Tide Chart"],
            "the eligible candidate remains the queued release"
        );
    }
}

#[tokio::test]
async fn queue_best_release_materializes_missing_scope_before_parking_ambiguity() {
    let (
        app,
        user,
        title,
        _wanted_id,
        pending_releases,
        _release_attempts,
        _download_client,
        wanted_items,
    ) = ambiguous_identity_fixture_with_releases(&["Tide.Chart.1080p.WEB-DL.x264-GRP"]).await;
    wanted_items.store.lock().await.clear();

    for _ in 0..2 {
        let error = app
            .queue_best_release(
                &user,
                &title.id,
                SubmissionScope::Title,
                SubmissionConflictPolicy::Abort,
            )
            .await
            .expect_err("an ambiguous-only search has no auto-eligible release");
        assert!(error.to_string().contains("no auto-eligible release found"));
    }

    let states = wanted_items.store.lock().await.clone();
    assert_eq!(states.len(), 1, "the title scope is materialized once");
    assert_eq!(states[0].title_id, title.id);

    let parked = pending_releases
        .list_pending_releases_for_title(&title.id)
        .await
        .expect("list pending releases for title");
    assert_eq!(parked.len(), 1, "the ambiguous release is deduplicated");
    assert_eq!(parked[0].status, PendingReleaseStatus::NeedsReview);
    assert_eq!(parked[0].wanted_item_id, states[0].id);
}

#[tokio::test]
async fn needs_review_pending_release_is_never_auto_promoted() {
    let (app, _user, title, _wanted_id, pending_releases, _release_attempts, download_client) =
        ambiguous_identity_fixture().await;

    app.run_background_acquisition_cycle_once().await;
    let parked_id = pending_releases
        .list_pending_releases_for_title(&title.id)
        .await
        .expect("list pending releases for title")
        .first()
        .map(|release| release.id.clone())
        .expect("parked review row exists");

    let promoted = app
        .process_expired_pending_releases()
        .await
        .expect("process expired pending releases");

    assert_eq!(promoted, 0, "the delay processor must skip review rows");
    assert_eq!(
        pending_releases
            .get_pending_release(&parked_id)
            .await
            .expect("load parked release")
            .expect("parked release exists")
            .status,
        PendingReleaseStatus::NeedsReview
    );
    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn dismissing_needs_review_pending_release_records_failed_attempt() {
    let (app, user, title, _wanted_id, pending_releases, release_attempts, _download_client) =
        ambiguous_identity_fixture().await;

    app.run_background_acquisition_cycle_once().await;
    let parked_id = pending_releases
        .list_pending_releases_for_title(&title.id)
        .await
        .expect("list pending releases for title")
        .first()
        .map(|release| release.id.clone())
        .expect("parked review row exists");

    assert!(
        app.dismiss_pending_release(&user, &parked_id)
            .await
            .expect("dismiss parked review row")
    );

    assert_eq!(
        pending_releases
            .get_pending_release(&parked_id)
            .await
            .expect("load parked release")
            .expect("parked release exists")
            .status,
        PendingReleaseStatus::Dismissed
    );

    let failed = release_attempts
        .list_failed_release_signatures_for_title(&title.id, 10)
        .await
        .expect("list failed signatures");
    assert!(
        failed.iter().any(|attempt| {
            attempt.source_title.as_deref() == Some("Tide.Chart.1080p.WEB-DL.x264-GRP")
        }),
        "dismissing a review row must burn the release signature"
    );
    // The verdict is a hard failure: it also writes the per-title blocklist
    // entry that search-time exclusion consults (and the operator can remove).
    let blocklist = title_blocklist_entries(&app, &title.id).await;
    let entry = blocklist
        .iter()
        .find(|entry| entry.release_name == "Tide.Chart.1080p.WEB-DL.x264-GRP")
        .unwrap_or_else(|| {
            panic!("dismissing a review row must blocklist the release: {blocklist:?}")
        });
    assert_eq!(
        entry.reason.as_deref(),
        Some("dismissed from review: ambiguous identity")
    );
}

// ── TYPE-001: typed download-failover exhaustion ─────────────────────────────
//
// Retry-later is decided by the error TYPE alone. Every acquisition path below
// is exercised with the typed `DownloadSubmitFailoverExhausted` (defer: Pending
// attempt, no blocklist) and with the exact repository message the router used
// to emit before the variant existed (definitive: Failed attempt + blocklist),
// proving text no longer controls the outcome.

#[test]
fn download_submit_retryability_is_decided_by_type_not_text() {
    use crate::acquisition_decision_helpers::is_download_submit_unavailable_error;

    // Typed failover exhaustion: arbitrary, renamed, and prefixed payloads.
    for payload in [
        "",
        LEGACY_FAILOVER_REPOSITORY_MESSAGE,
        "renamed: every route was tried",
        "context: all prioritized download clients failed to enqueue this release; last client error: repository: boom",
    ] {
        assert!(
            is_download_submit_unavailable_error(&AppError::download_submit_failover_exhausted(
                payload
            )),
            "{payload:?}"
        );
    }
    assert!(is_download_submit_unavailable_error(
        &AppError::download_submit_unavailable("client submit unavailable")
    ));

    // The former repository message, wrapped renderings, and near-matches are
    // definitive failures.
    let typed_rendering =
        AppError::download_submit_failover_exhausted(LEGACY_FAILOVER_REPOSITORY_MESSAGE)
            .to_string();
    for text in [
        LEGACY_FAILOVER_REPOSITORY_MESSAGE.to_string(),
        format!("wrapped: {typed_rendering}"),
        format!("prefix {LEGACY_FAILOVER_REPOSITORY_MESSAGE}"),
        format!("{LEGACY_FAILOVER_REPOSITORY_MESSAGE} suffix"),
        "all prioritised download clients failed to enqueue this release".to_string(),
        "unrelated repository failure".to_string(),
    ] {
        assert!(
            !is_download_submit_unavailable_error(&AppError::Repository(text.clone())),
            "{text:?}"
        );
    }
    for other in [
        AppError::DownloadSubmitRejected(LEGACY_FAILOVER_REPOSITORY_MESSAGE.into()),
        AppError::DownloadSubmitAmbiguous(LEGACY_FAILOVER_REPOSITORY_MESSAGE.into()),
        AppError::Validation(LEGACY_FAILOVER_REPOSITORY_MESSAGE.into()),
        AppError::NotFound(LEGACY_FAILOVER_REPOSITORY_MESSAGE.into()),
    ] {
        assert!(!is_download_submit_unavailable_error(&other), "{other:?}");
    }

    // The variant survives the generic downgrade helper.
    assert_matches!(
        AppError::download_submit_failover_exhausted("x").into_download_submit_unavailable(),
        AppError::DownloadSubmitFailoverExhausted(_)
    );

    // A monthly indexer limit is its own class: never "client unavailable",
    // never source-gone or ambiguous, and it keeps its code through the
    // downgrade helper. Only the three admission codes belong to it.
    for refusal in [
        AppError::validation_refused(
            crate::IndexerMonthlyQuotaReason::RequestLimitReached,
            "any wording",
        ),
        AppError::validation_refused(crate::IndexerMonthlyQuotaReason::GrabLimitReached, ""),
        AppError::temporary_unavailable_reason(
            crate::IndexerMonthlyQuotaReason::AccountingUnavailable,
            "any wording",
            None,
        ),
    ] {
        let reason = refusal.reason();
        assert!(refusal.is_indexer_monthly_limit_refusal(), "{reason:?}");
        assert!(
            !is_download_submit_unavailable_error(&refusal),
            "{reason:?}"
        );
        assert!(!refusal.is_download_source_gone(), "{reason:?}");
        assert!(!refusal.is_download_submit_ambiguous(), "{reason:?}");
        let downgraded = refusal.into_download_submit_unavailable();
        assert_eq!(downgraded.reason(), reason);
        assert!(downgraded.is_indexer_monthly_limit_refusal(), "{reason:?}");
    }
    for other in [
        AppError::validation_refused(
            crate::IndexerMonthlyQuotaReason::ConfigurationInvalid,
            "out of range",
        ),
        AppError::Validation(
            crate::IndexerMonthlyQuotaReason::GrabLimitReached
                .code()
                .into(),
        ),
        AppError::Repository(
            crate::IndexerMonthlyQuotaReason::RequestLimitReached
                .code()
                .into(),
        ),
        AppError::temporary_unavailable("indexer monthly limit reached", None),
        AppError::download_submit_unavailable(
            crate::IndexerMonthlyQuotaReason::GrabLimitReached.code(),
        ),
    ] {
        assert!(!other.is_indexer_monthly_limit_refusal(), "{other:?}");
    }
}

#[test]
fn download_source_gone_is_not_retryable_or_downgraded() {
    use crate::acquisition_decision_helpers::is_download_submit_unavailable_error;

    let error = AppError::DownloadSourceGone("HTTP 410".to_string());
    assert!(error.is_download_source_gone());
    assert!(!error.is_retryable_download_submit_failure());
    assert!(!is_download_submit_unavailable_error(&error));
    assert_matches!(
        error.into_download_submit_unavailable(),
        AppError::DownloadSourceGone(_)
    );
}

/// Runs the auto-search (task-runner regular submission) path with the given
/// submit error and asserts the retry/blocklist decision.
async fn assert_auto_search_submit_decision(submit_error: StubSubmitError, expect_deferred: bool) {
    let release_title = "Typed.Failover.Movie.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client.set_submit_error(Some(submit_error)).await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );
    let (title, _) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Typed Failover Movie", 2024)
            .await;

    app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        &[release_title.to_string()]
    );
    assert_typed_submit_decision(
        &app,
        &release_attempts,
        &title.id,
        release_title,
        expect_deferred,
    )
    .await;
}

/// Runs the season-pack (task-runner pack submission) path.
async fn assert_season_pack_submit_decision(submit_error: StubSubmitError, expect_deferred: bool) {
    let release_title = "Typed.Failover.Pack.S01.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client.set_submit_error(Some(submit_error)).await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client.clone(),
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );
    let (title, _) = seed_anime_season_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Typed Failover Pack",
        1,
    )
    .await;

    app.run_background_acquisition_cycle_once().await;

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .iter()
            .any(|title| title == release_title),
        "season-pack branch should submit the pack title"
    );
    assert_typed_submit_decision(
        &app,
        &release_attempts,
        &title.id,
        release_title,
        expect_deferred,
    )
    .await;
}

/// Runs the pending-release (force grab) path.
async fn assert_pending_release_submit_decision(
    submit_error: StubSubmitError,
    expect_deferred: bool,
) {
    let release_title = "Typed.Failover.Pending.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client.set_submit_error(Some(submit_error)).await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions,
            pending_releases.clone(),
            wanted_items.clone(),
            Arc::new(MockIndexerClient),
        );
    let (title, wanted_id) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Typed Failover Pending",
        2024,
    )
    .await;
    let pending_id = Id::new().0;
    let now = Utc::now().to_rfc3339();
    pending_releases
        .insert_pending_release(&PendingRelease {
            http_release: None,
            id: pending_id.clone(),
            wanted_item_id: wanted_id.clone(),
            title_id: title.id.clone(),
            release_title: release_title.to_string(),
            release_url: Some("https://example.invalid/typed-failover.nzb".to_string()),
            source_kind: Some(DownloadSourceKind::NzbUrl),
            release_size_bytes: Some(1_000),
            release_score: 1000,
            scoring_log_json: None,
            indexer_source: Some("test-indexer".to_string()),
            indexer_id: None,
            release_guid: Some("typed-failover-guid".to_string()),
            added_at: now.clone(),
            last_observed_at: now.clone(),
            delay_until: now.clone(),
            status: PendingReleaseStatus::Waiting,
            grabbed_at: None,
            source_password: None,
            published_at: Some(now),
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: "typed-failover-guid".to_string(),
            coverage_identity: format!("scope:{wanted_id}"),
            role: crate::types::PendingReleaseRole::Primary,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("seed pending release");

    // The operator's force gets the failure back, and the row it forced
    // stays waiting whatever the failure was.
    app.force_grab_pending_release(&user, &pending_id)
        .await
        .expect_err("a forced grab reports the submit failure");

    let status = pending_releases
        .get_pending_release(&pending_id)
        .await
        .expect("load pending release")
        .expect("pending release exists")
        .status;
    assert_eq!(status, PendingReleaseStatus::Waiting);
    if expect_deferred {
        assert_typed_submit_decision(
            &app,
            &release_attempts,
            &title.id,
            release_title,
            expect_deferred,
        )
        .await;
    } else {
        // The attempt is recorded as failed, but a release the operator
        // chose is not blocklisted behind them.
        let outcomes = release_attempts
            .attempts
            .lock()
            .await
            .iter()
            .map(|attempt| attempt.outcome.clone())
            .collect::<Vec<_>>();
        assert!(
            outcomes.contains(&ReleaseDownloadAttemptOutcome::Failed),
            "the legacy failover text is a definitive failure: {outcomes:?}"
        );
        let blocklist = title_blocklist_entries(&app, &title.id).await;
        assert!(blocklist.is_empty(), "{blocklist:?}");
    }
}

/// Runs the RSS sync path.
async fn assert_rss_submit_decision(submit_error: StubSubmitError, expect_deferred: bool) {
    let release_title = "Typed.Failover.Rss.2024.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    download_client.set_submit_error(Some(submit_error)).await;
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(FixedReleaseIndexerClient::new(release_title));
    let (app, user, release_attempts) =
        bootstrap_with_acquisition_tracking_and_indexer_and_release_attempts(
            download_client,
            download_submissions.clone(),
            pending_releases,
            wanted_items.clone(),
            indexer_client,
        );
    let title = add_rss_target_movie(&app, &user, &wanted_items, "Typed Failover Rss").await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(report.releases_fetched, 1);
    assert_eq!(report.releases_matched, 1);
    assert_eq!(report.releases_grabbed, 0);
    assert!(download_submissions.store.lock().await.is_empty());
    assert_typed_submit_decision(
        &app,
        &release_attempts,
        &title.id,
        release_title,
        expect_deferred,
    )
    .await;
}

/// The shared decision every path must reach: deferred → a `Pending` attempt,
/// nothing failed, nothing blocklisted; definitive → a `Failed` signature and a
/// blocklist entry for the release.
async fn assert_typed_submit_decision(
    app: &AppUseCase,
    release_attempts: &MockReleaseAttemptRepo,
    title_id: &str,
    release_title: &str,
    expect_deferred: bool,
) {
    let normalized_release_title = crate::normalize_release_name(Some(release_title));
    let attempts = release_attempts.attempts.lock().await.clone();
    // Paths record the title raw or normalized; readers normalize, so do we.
    let outcomes = attempts
        .iter()
        .filter(|attempt| {
            crate::normalize_release_name(attempt.source_title.as_deref())
                == normalized_release_title
        })
        .map(|attempt| attempt.outcome.clone())
        .collect::<Vec<_>>();
    let failed = release_attempts
        .list_failed_release_signatures_for_title(title_id, 10)
        .await
        .expect("list failed signatures");
    let blocklist = title_blocklist_entries(app, title_id).await;
    if expect_deferred {
        assert!(
            !outcomes.is_empty()
                && outcomes
                    .iter()
                    .all(|outcome| *outcome == ReleaseDownloadAttemptOutcome::Pending),
            "typed failover exhaustion must record Pending only: {outcomes:?}"
        );
        assert!(failed.is_empty(), "{failed:?}");
        assert!(
            blocklist.is_empty(),
            "typed failover exhaustion must never blocklist: {blocklist:?}"
        );
    } else {
        assert!(
            outcomes.contains(&ReleaseDownloadAttemptOutcome::Failed),
            "the legacy failover text is a definitive failure: {outcomes:?}"
        );
        assert!(
            failed.iter().any(|entry| {
                crate::normalize_release_name(entry.source_title.as_deref())
                    == normalized_release_title
            }),
            "{failed:?}"
        );
        assert!(
            blocklist.iter().any(|entry| {
                Some(&entry.normalized_release_name) == normalized_release_title.as_ref()
            }),
            "the legacy failover text must blocklist like any definitive failure: {blocklist:?}"
        );
    }
}

fn typed_failover_exhausted() -> StubSubmitError {
    StubSubmitError::FailoverExhausted(
        "all prioritized download clients failed to enqueue this release; last client error: repository: client enqueue failed"
            .to_string(),
    )
}

fn legacy_failover_repository_text() -> StubSubmitError {
    StubSubmitError::Repository(LEGACY_FAILOVER_REPOSITORY_MESSAGE.to_string())
}

#[tokio::test]
async fn auto_search_defers_typed_failover_exhaustion() {
    assert_auto_search_submit_decision(typed_failover_exhausted(), true).await;
}

#[tokio::test]
async fn auto_search_defers_a_gone_source_without_blocklisting() {
    assert_auto_search_submit_decision(StubSubmitError::SourceGone("HTTP 410".to_string()), true)
        .await;
}

#[tokio::test]
async fn auto_search_treats_legacy_failover_text_as_definitive() {
    assert_auto_search_submit_decision(legacy_failover_repository_text(), false).await;
}

#[tokio::test]
async fn season_pack_defers_typed_failover_exhaustion() {
    assert_season_pack_submit_decision(typed_failover_exhausted(), true).await;
}

#[tokio::test]
async fn season_pack_treats_legacy_failover_text_as_definitive() {
    assert_season_pack_submit_decision(legacy_failover_repository_text(), false).await;
}

#[tokio::test]
async fn pending_release_defers_typed_failover_exhaustion() {
    assert_pending_release_submit_decision(typed_failover_exhausted(), true).await;
}

#[tokio::test]
async fn pending_release_treats_legacy_failover_text_as_definitive() {
    assert_pending_release_submit_decision(legacy_failover_repository_text(), false).await;
}

#[tokio::test]
async fn rss_defers_typed_failover_exhaustion() {
    assert_rss_submit_decision(typed_failover_exhausted(), true).await;
}

#[tokio::test]
async fn rss_treats_legacy_failover_text_as_definitive() {
    assert_rss_submit_decision(legacy_failover_repository_text(), false).await;
}

/// **D13/D20.** A parked release is re-scored against the *current* profile when
/// its delay elapses, not grabbed on the number it was parked with.
///
/// A delay profile can hold a release for hours, and the operator can edit a
/// quality profile in the meantime. The stored `release_score` was computed
/// under whatever profile, persona, rule packs and scoring algorithm were live
/// when it was parked; grabbing on it means fetching a release the library would
/// refuse if it saw it now. Sonarr re-runs its whole decision engine over
/// pending releases on every sync.
#[tokio::test]
async fn a_parked_release_the_profile_now_blocks_is_not_grabbed() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client,
        download_submissions.clone(),
        pending_releases.clone(),
        wanted_items.clone(),
    );

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Pending Rescore".into(),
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

    let wanted = AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: Some((Utc::now() - chrono::Duration::days(7)).to_rfc3339()),
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };
    wanted_items
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("seed wanted item");

    let now = Utc::now();

    // A release the profile accepts: 1080p is in the built-in default's tiers.
    let allowed = pending_movie_release(
        &wanted.id,
        &title,
        "Pending.Rescore.2024.1080p.WEB-DL.H.264-GRP",
        PendingReleaseStatus::Waiting,
    );
    assert_matches!(
        app.try_grab_pending_release(
            &wanted,
            &allowed,
            &now,
            crate::acquisition::pending::PendingGrabTrigger::Automatic,
            &crate::domain_events::DomainEventActor::system(),
        )
        .await
        .expect("pending grab should resolve"),
        crate::acquisition::pending::PendingGrabOutcome::Grabbed {
            scope: SubmissionScope::Title,
            ..
        }
    );

    // The same fixture, same generous stored `release_score`, but a quality the
    // profile does not list. Under the old code the stored number went straight
    // into admission and the release was grabbed; re-scoring finds
    // `quality_not_in_profile_tiers` and expires it.
    let blocked = pending_movie_release(
        &wanted.id,
        &title,
        "Pending.Rescore.2024.480p.WEB-DL.H.264-GRP",
        PendingReleaseStatus::Waiting,
    );
    assert_eq!(
        blocked.release_score, allowed.release_score,
        "fixture precondition: only the release name differs"
    );
    assert_eq!(
        app.try_grab_pending_release(
            &wanted,
            &blocked,
            &now,
            crate::acquisition::pending::PendingGrabTrigger::Automatic,
            &crate::domain_events::DomainEventActor::system(),
        )
        .await
        .expect("pending grab should resolve"),
        crate::acquisition::pending::PendingGrabOutcome::Rejected,
        "a release the current profile vetoes must expire, not be grabbed"
    );
}

// ── Pre-release criticals ───────────────────────────────────────────────────

/// A season query that surfaces an episode-scoped release used to be cached and
/// substituted for the episode search, converging the episode scope on a query
/// it never ran. The season result stays reachable through standby; it no
/// longer replaces the query.
#[tokio::test]
async fn an_eligible_season_result_no_longer_replaces_the_episode_query() {
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_season_pack_titles(["Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL".to_string()])
            // The substitution filtered cached candidates by routed indexer, so
            // the result has to carry the attribution a real response would.
            .stamping_indexer_ids(),
    );
    let (app, _title, indexer_client, _download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;

    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        searches
            .iter()
            .any(|search| search.season == Some(7) && search.episode == Some(23)),
        "the episode the season result covers must still spend its own query: {searches:?}"
    );
}

/// A pack the delay profile chose to *wait* on is not a pack that won. It parks
/// in `pending_releases` and leaves the episode lane free; only `AlreadyActive`
/// still suppresses.
#[tokio::test]
async fn a_delayed_season_pack_no_longer_suppresses_its_episode_search() {
    let pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-DELAYED".to_string();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_season_pack_titles([pack.clone()])
            .with_published_at(Utc::now().to_rfc3339()),
    );
    let (app, _title, indexer_client, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;
    replace_delay_profiles(
        &app,
        serde_json::json!([{
            "id": "delayed-pack",
            "name": "Delayed pack",
            "usenet_delay_minutes": 120,
        }]),
    )
    .await
    .expect("seed delay profile");

    app.run_background_acquisition_cycle_once().await;

    assert!(
        !download_client
            .submitted_release_titles
            .lock()
            .await
            .contains(&pack),
        "a delayed pack must not be submitted"
    );
    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        searches
            .iter()
            .any(|search| search.season == Some(7) && search.episode.is_some()),
        "the delayed pack must not hold the episode lane for its whole window: {searches:?}"
    );
}

/// The walk stops after ten grab attempts. Its untried remainder used to be
/// discarded even though coverage was already recorded, leaving the scope
/// converged with no corpus.
#[tokio::test]
async fn a_walk_that_exhausts_its_grab_budget_retains_the_untried_remainder() {
    let releases = (1..=12)
        .map(|index| format!("Retention.Movie.2024.1080p.WEB-DL-G{index:02}"))
        .collect::<Vec<_>>();
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_title_pack_titles(releases.clone()));
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::Rejected("rejected".to_string())))
        .await;
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
        indexer_client,
    );
    let (title, _wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Retention Movie", 2024)
            .await;

    app.run_background_acquisition_cycle_once().await;

    let standby = pending_releases
        .list_all_standby_pending_releases()
        .await
        .expect("list standby");
    assert!(
        !standby.is_empty(),
        "a fired search that grabbed nothing must leave its remainder replayable"
    );
    let blocklisted = app
        .load_title_release_blocklist_signatures(
            &title.id,
            standby
                .iter()
                .map(|release| (release.release_title.as_str(), release.info_hash.as_deref())),
        )
        .await;
    assert!(
        standby.iter().all(
            |release| !crate::app_usecase_discovery::is_release_blocklisted(
                release.indexer_id.as_deref(),
                &release.release_title,
                release.info_hash.as_deref(),
                &blocklisted,
            )
        ),
        "retention must not save releases the same walk just burned: {:?}",
        standby
            .iter()
            .map(|release| release.release_title.clone())
            .collect::<Vec<_>>()
    );
}

/// A standby row whose release is already downloading is covered *for now*.
/// Expiring it is what leaves the next failure with nothing to walk.
#[tokio::test]
async fn an_active_standby_row_survives_replay_instead_of_expiring() {
    let download_client = Arc::new(StubDownloadClient::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Active Standby", 2024).await;
    let release_title = "Active.Standby.2024.1080p.WEB-DL-GRP";
    let standby = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Standby,
    );
    pending_releases
        .insert_pending_release(&standby)
        .await
        .expect("seed standby");
    let mut queue_item =
        queue_history_fixture_item("active-job", DownloadQueueState::Downloading, 0);
    queue_item.title_id = Some(title.id.clone());
    queue_item.title_name = release_title.to_string();
    download_client.queue_items.lock().await.push(queue_item);

    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("get wanted")
        .expect("wanted exists");
    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;
    let outcome = crate::acquisition_workflow::try_saved_candidates(
        &app,
        &wanted,
        None,
        None,
        &snapshot,
        &Utc::now(),
        &crate::domain_events::DomainEventActor::system(),
    )
    .await;

    assert_matches!(
        outcome,
        crate::acquisition_workflow::StandbyRecoveryOutcome::Active { .. },
        "an active release still covers the scope"
    );
    assert_eq!(
        pending_releases
            .get_pending_release(&standby.id)
            .await
            .expect("load standby")
            .expect("standby exists")
            .status,
        PendingReleaseStatus::Standby,
        "the row must survive for the failure that download may still become"
    );
}

/// The plan's headline case: every grab attempt fails because the client is
/// down. Those candidates are not bad releases, so the corpus must survive and
/// the next cycle must walk it without paying for another query.
#[tokio::test]
async fn a_client_down_cycle_retains_its_corpus_and_replays_it_next_cycle() {
    let releases = (1..=3)
        .map(|index| format!("Unavailable.Movie.2024.1080p.WEB-DL-G{index:02}"))
        .collect::<Vec<_>>();
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_title_pack_titles(releases.clone()));
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "client down".to_string(),
        )))
        .await;
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
        indexer_client.clone(),
    );
    seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Unavailable Movie", 2024).await;

    app.run_background_acquisition_cycle_once().await;

    let standby = pending_releases
        .list_all_standby_pending_releases()
        .await
        .expect("list standby");
    assert!(
        !standby.is_empty(),
        "a client-down cycle must keep the releases it could not submit"
    );

    // Client recovers. The saved corpus is walked before any indexer query.
    download_client.set_submit_error(None).await;
    indexer_client.searches.lock().await.clear();
    app.run_background_acquisition_cycle_once().await;

    assert!(
        indexer_client.searches.lock().await.is_empty(),
        "the retained corpus must be replayed without a new indexer query"
    );
    assert!(
        !download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty(),
        "the recovered client must grab from the retained corpus"
    );
}

/// Retention replaces the saved list, so a search that yields nothing keepable
/// must put back what the scope already had rather than erasing it.
#[tokio::test]
async fn a_search_with_nothing_keepable_restores_the_previous_corpus() {
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_title_pack_titles(["Totally.Unrelated.Thing.2024.1080p.WEB-DL".to_string()]),
    );
    let download_client = Arc::new(StubDownloadClient::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
        indexer_client,
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Kept Corpus", 2024).await;
    let release_title = "Kept.Corpus.2024.1080p.WEB-DL-GRP";
    let saved = pending_movie_release(
        &wanted_id,
        &title,
        release_title,
        PendingReleaseStatus::Standby,
    );
    pending_releases
        .insert_pending_release(&saved)
        .await
        .expect("seed standby");
    // Blocklisted so the walk skips it and the search below still runs; the row
    // itself stays walkable, which is exactly the corpus that must survive.
    app.services
        .workflow
        .blocklist_repo
        .block(&NewBlocklistEntry {
            title_id: title.id.clone(),
            release_name: release_title.to_ascii_lowercase(),
            indexer_id: String::new(),
            info_hash: None,
            reason: Some("operator blocked".to_string()),
        })
        .await
        .expect("blocklist the saved release");

    app.run_background_acquisition_cycle_once().await;

    let standby = pending_releases
        .list_all_standby_pending_releases()
        .await
        .expect("list standby");
    assert!(
        standby
            .iter()
            .any(|release| release.release_title == release_title),
        "an all-rejected search must not erase the corpus the scope already had"
    );
}

/// A standby write that fails partway leaves the scope holding less than its
/// coverage claims, so the coverage has to be reopened.
#[tokio::test]
async fn a_partial_standby_write_reopens_the_scope_coverage() {
    let releases = (1..=3)
        .map(|index| format!("Partial.Movie.2024.1080p.WEB-DL-G{index:02}"))
        .collect::<Vec<_>>();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_title_pack_titles(releases)
            .reporting_routed_indexers_fired(),
    );
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "client down".to_string(),
        )))
        .await;
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
        indexer_client,
    );
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));
    seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Partial Movie", 2024).await;
    // The delete succeeds, the first insert succeeds, the rest fail.
    pending_releases.fail_standby_insert_after(1).await;

    app.run_background_acquisition_cycle_once().await;

    let remaining = coverage.recorded().await;
    assert!(
        remaining.is_empty(),
        "a partial standby write must reopen the coverage it just claimed: {remaining:?}"
    );
}

/// A release only the season query returns still has to reach the episode
/// scope. Deleting the substitution must not delete the results with it.
#[tokio::test]
async fn a_release_only_the_season_query_returns_still_reaches_the_episode() {
    let season_only = "Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-SEASONONLY".to_string();
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .with_season_pack_titles([season_only.clone()])
            .stamping_indexer_ids(),
    );
    let (app, _title, _indexer_client, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;

    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    let standby = app
        .services
        .workflow
        .pending_releases
        .list_all_standby_pending_releases()
        .await
        .expect("list standby")
        .into_iter()
        .map(|release| release.release_title)
        .collect::<Vec<_>>();
    assert!(
        submitted.contains(&season_only) || standby.contains(&season_only),
        "the season-only result must be grabbable by the episode scope; \
         submitted={submitted:?} standby={standby:?}"
    );
}

/// Position of the first query of each shape a staged walk issues.
fn walk_query_stage_positions(
    searches: &[RecordedIndexerSearch],
) -> (Option<usize>, Option<usize>, Option<usize>) {
    let position =
        |predicate: fn(&RecordedIndexerSearch) -> bool| searches.iter().position(predicate);
    (
        position(|search| search.season.is_none() && search.episode.is_none()),
        position(|search| search.season.is_some() && search.episode.is_none()),
        position(|search| search.episode.is_some()),
    )
}

/// An operator's title-scoped search is the same staged walk the cycle runs.
/// The whole point is that the pack stages get their turn first: a series or
/// season pack that answers every due episode must be found before the walk
/// starts spending episode-scoped queries.
#[tokio::test]
async fn an_interactive_title_walk_runs_the_pack_stages_before_any_episode_query() {
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;

    let mut progress = Vec::new();
    let stats = crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &title.id,
        None,
        None,
        tokio_util::sync::CancellationToken::new(),
        |event: crate::acquisition::workflow::AcquisitionWalkProgress| {
            progress.push((event.total, event.processed, event.stage_label))
        },
    )
    .await
    .expect("interactive title walk");

    let searches = indexer_client.searches.lock().await.clone();
    let (title_pack, season_scoped, episode) = walk_query_stage_positions(&searches);
    assert_eq!(
        title_pack,
        Some(0),
        "the walk opens with the series-pack query: {searches:?}"
    );
    for scoped in [season_scoped, episode].into_iter().flatten() {
        assert!(
            scoped > 0,
            "no scoped query may precede the pack stage: {searches:?}"
        );
    }

    // Progress is reported at stage granularity, opening with the work-item
    // total so the job's bar is right before the first query goes out.
    let (total, first_processed, _) = progress
        .first()
        .cloned()
        .expect("an opening progress event");
    assert_eq!(first_processed, 0);
    assert!(
        total >= 3,
        "series pack, season pack and two scopes: {total}"
    );
    assert_eq!(
        progress.last().expect("a final progress event").1,
        stats.stages,
        "every work item reported progress"
    );
    assert!(
        progress
            .iter()
            .any(|(_, _, label)| label.contains("series pack")),
        "the pack stage is named in progress: {progress:?}"
    );
}

/// A season-scoped request must not reach outside the season it named. The
/// series-pack stage is dropped entirely — a whole-series release answers for
/// seasons the operator never asked about.
#[tokio::test]
async fn a_season_scoped_interactive_walk_never_spends_a_bare_title_query() {
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;

    crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &title.id,
        Some(7),
        None,
        tokio_util::sync::CancellationToken::new(),
        |_| {},
    )
    .await
    .expect("season-scoped interactive walk");

    let searches = indexer_client.searches.lock().await.clone();
    assert!(
        !searches.is_empty(),
        "the season-scoped walk still queries its season"
    );
    assert!(
        searches
            .iter()
            .all(|search| search.season == Some(7) || search.episode.is_some()),
        "no bare-title pack query for a season-scoped request: {searches:?}"
    );
}

/// Releasing the title walk lock at the end of an operator's season search
/// must not wake the convergence poller. A woken cycle runs a full,
/// gap-exempt walk with no season filter, and it would land on this title
/// right after the operator asked for one season of it.
#[tokio::test]
async fn a_season_scoped_interactive_walk_leaves_no_poller_wake_behind() {
    use futures_util::FutureExt;

    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;
    let wake = app.runtime.acquisition.acquisition_wake.clone();
    let _ = wake.notified().now_or_never();

    crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &title.id,
        Some(7),
        None,
        tokio_util::sync::CancellationToken::new(),
        |_| {},
    )
    .await
    .expect("season-scoped interactive walk");

    assert!(
        !indexer_client.searches.lock().await.is_empty(),
        "the season-scoped walk still queries its season"
    );
    assert!(
        wake.notified().now_or_never().is_none(),
        "a season-scoped walk must not wake the convergence poller"
    );
}

/// An operator's search for one episode goes through the best-release queue,
/// not the title walk, and it must leave the convergence poller asleep too.
#[tokio::test]
async fn an_episode_scoped_automatic_search_leaves_no_poller_wake_behind() {
    use futures_util::FutureExt;

    let (app, title, _indexer_client) = seed_recent_failed_season_pack_fixture().await;
    let season = app
        .services
        .catalog
        .shows
        .list_collections_for_title(&title.id)
        .await
        .expect("list seasons")
        .into_iter()
        .next()
        .expect("the fixture season");
    let episode = app
        .services
        .catalog
        .shows
        .list_episodes_for_collection(&season.id)
        .await
        .expect("list episodes")
        .into_iter()
        .next()
        .expect("a fixture episode");
    let wake = app.runtime.acquisition.acquisition_wake.clone();
    let _ = wake.notified().now_or_never();

    app.queue_best_release(
        &test_admin_user(),
        &title.id,
        SubmissionScope::Episode {
            episode_id: episode.id.clone(),
        },
        SubmissionConflictPolicy::Abort,
    )
    .await
    .expect("episode-scoped best-release search");

    assert!(
        wake.notified().now_or_never().is_none(),
        "an episode-scoped search must not wake the convergence poller"
    );
}

/// The search client picks the pacing lane from the learning context: only a
/// context that consents to corpus reuse is a background pass. An operator's
/// walk must never carry that consent, so its indexer requests are paced as
/// interactive; the background cycle's walk always carries it.
#[tokio::test]
async fn an_operator_walk_searches_in_the_interactive_lane_and_the_cycle_in_the_background_lane() {
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;
    crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &title.id,
        None,
        None,
        tokio_util::sync::CancellationToken::new(),
        |_| {},
    )
    .await
    .expect("interactive title walk");
    let operator_contexts = indexer_client.learning_contexts.lock().await.clone();
    assert!(!operator_contexts.is_empty(), "the operator walk searched");
    for context in &operator_contexts {
        let context = context.as_ref().expect("walk searches carry a context");
        assert!(
            !context.candidate_reuse_allowed && context.background_value.is_none(),
            "an operator walk search must stay in the interactive lane: {context:?}"
        );
    }

    let (app, _title, indexer_client) = seed_recent_failed_season_pack_fixture().await;
    app.run_background_acquisition_cycle_once().await;
    let background_contexts = indexer_client.learning_contexts.lock().await.clone();
    assert!(
        !background_contexts.is_empty(),
        "the background cycle searched"
    );
    for context in &background_contexts {
        let context = context.as_ref().expect("walk searches carry a context");
        assert!(
            context.candidate_reuse_allowed && context.background_value.is_some(),
            "a background walk search must stay in the background lane: {context:?}"
        );
    }
}

/// Convergence exists to stop the *background* cycle re-querying a scope whose
/// indexers have all answered. An operator asking for a search is new
/// information, so the interactive walk runs the queries anyway — and still
/// records coverage on the way through.
#[tokio::test]
async fn an_interactive_walk_re_queries_a_scope_the_cycle_considers_converged() {
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .returning_no_results()
            .reporting_routed_indexers_fired(),
    );
    let (app, title, indexer_client, _) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;
    // The bootstrap coverage store is a null repository; convergence only means
    // something with a ledger behind it.
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::new());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));

    app.run_background_acquisition_cycle_once().await;
    let converged_after = indexer_client.searches.lock().await.len();
    assert!(
        !coverage.recorded().await.is_empty(),
        "the first cycle leaves a coverage ledger behind"
    );
    assert!(converged_after > 0, "the first cycle spends its queries");

    app.run_background_acquisition_cycle_once().await;
    assert_eq!(
        indexer_client.searches.lock().await.len(),
        converged_after,
        "a converged scope rides RSS instead of re-querying in the background"
    );

    crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &title.id,
        None,
        None,
        tokio_util::sync::CancellationToken::new(),
        |_| {},
    )
    .await
    .expect("interactive title walk");

    assert!(
        indexer_client.searches.lock().await.len() > converged_after,
        "an operator's request re-queries a converged scope"
    );
}

/// An indexer that answers at the provider's own result ceiling is contained:
/// it is never covered, the next cycle does not ask it again before its
/// backoff runs out, and holding it neither defers the scope nor re-arms the
/// poller. An operator's walk still asks it, and once due the cycle asks again.
#[tokio::test]
async fn a_contained_indexer_is_held_until_due_without_coverage_or_deferral() {
    let indexer_client = Arc::new(
        TrackingIndexerClient::default()
            .returning_no_results()
            .reporting_routed_indexers_contained(),
    );
    let (app, title, indexer_client, _) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::new());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));

    app.run_background_acquisition_cycle_once().await;
    let contained_after = indexer_client.searches.lock().await.len();
    assert!(contained_after > 0, "the first cycle asks the indexer");
    assert!(
        coverage.recorded().await.is_empty(),
        "a contained indexer is never recorded as coverage"
    );
    assert!(
        !indexer_client
            .containment
            .lock()
            .await
            .linked_scopes
            .is_empty(),
        "background sessions are tied to their convergence scope"
    );

    let held = app.run_background_acquisition_cycle_once().await;
    assert_eq!(
        indexer_client.searches.lock().await.len(),
        contained_after,
        "a contained indexer is not asked again before it is due"
    );
    assert_eq!(
        held.deferred_scopes, 0,
        "a contained hold is not a deferral"
    );
    assert!(
        held.deferred_retry_delay(std::time::Duration::from_mins(5))
            .is_none(),
        "a contained hold must not re-arm the poller"
    );

    crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &title.id,
        None,
        None,
        tokio_util::sync::CancellationToken::new(),
        |_| {},
    )
    .await
    .expect("interactive title walk");
    let after_operator = indexer_client.searches.lock().await.len();
    assert!(
        after_operator > contained_after,
        "an operator's walk still asks a contained indexer"
    );

    indexer_client.expire_contained_holds().await;
    app.run_background_acquisition_cycle_once().await;
    assert!(
        indexer_client.searches.lock().await.len() > after_operator,
        "once due, the cycle asks the contained indexer again"
    );
    assert!(
        coverage.recorded().await.is_empty(),
        "a re-asked contained indexer is still not coverage"
    );
}

/// An indexer that background searches learned to carry nothing for the
/// subject's facet is held by the walk the same way a contained one is: the
/// cycle neither asks it nor defers the scope, an operator's walk still asks
/// it, and once the hold runs out the cycle asks again.
#[tokio::test]
async fn a_facet_suppressed_indexer_is_held_by_the_walk_until_it_expires() {
    let indexer_client = Arc::new(TrackingIndexerClient::default().returning_no_results());
    indexer_client.containment.lock().await.facet_hold_until =
        Some(chrono::Utc::now() + chrono::Duration::hours(24));
    let (app, title, indexer_client, _) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;

    let held = app.run_background_acquisition_cycle_once().await;
    assert!(
        indexer_client.searches.lock().await.is_empty(),
        "a facet-suppressed indexer is not asked by the background cycle"
    );
    assert_eq!(held.deferred_scopes, 0, "a facet hold is not a deferral");
    {
        let containment = indexer_client.containment.lock().await;
        assert!(
            !containment.facet_hold_reads.is_empty()
                && containment
                    .facet_hold_reads
                    .iter()
                    .all(|facet| facet == "anime"),
            "the walk asks about the subject's search facet: {:?}",
            containment.facet_hold_reads
        );
    }

    crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &title.id,
        None,
        None,
        tokio_util::sync::CancellationToken::new(),
        |_| {},
    )
    .await
    .expect("interactive title walk");
    let after_operator = indexer_client.searches.lock().await.len();
    assert!(
        after_operator > 0,
        "an operator's walk still asks the indexer"
    );

    indexer_client.containment.lock().await.facet_hold_until =
        Some(chrono::Utc::now() - chrono::Duration::seconds(1));
    app.run_background_acquisition_cycle_once().await;
    assert!(
        indexer_client.searches.lock().await.len() > after_operator,
        "once the facet hold expires, the cycle asks the indexer again"
    );
}

/// Both walkers arbitrate over the same title, so exactly one may hold it at a
/// time. The cycle *skips* a held title rather than blocking on it — and counts
/// the skip for telemetry only: the job wakes the poller when it releases the
/// lock, so a walk that runs for minutes cannot drive a cycle every retry
/// interval for its whole length.
#[tokio::test]
async fn the_background_cycle_skips_a_title_an_interactive_walk_holds() {
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;

    let held = app
        .runtime
        .acquisition
        .title_walk_locks
        .acquire(&title.id)
        .await;
    let outcome = app.run_background_acquisition_cycle_once().await;

    assert!(
        indexer_client.searches.lock().await.is_empty(),
        "the cycle must not walk a title an interactive job holds"
    );
    assert!(
        outcome.skipped_locked_titles > 0,
        "the skip is counted for telemetry"
    );
    assert_eq!(
        outcome.deferred_scopes, 0,
        "a held title is not a deferred scope"
    );
    assert!(
        outcome
            .deferred_retry_delay(std::time::Duration::from_mins(1))
            .is_none(),
        "a title-lock skip must not arm the retry timer"
    );

    // Released, the very next cycle walks it normally.
    drop(held);
    app.run_background_acquisition_cycle_once().await;
    assert!(
        !indexer_client.searches.lock().await.is_empty(),
        "the cycle picks the title back up once the walk releases it"
    );
}

/// The reverse direction: an interactive walk waits for another operator's
/// walk that already holds the title, rather than racing it. Two walkers
/// arbitrating the same episodes concurrently is never right, and an operator's
/// walk is never told to yield.
#[tokio::test]
async fn an_interactive_walk_waits_for_an_operator_walk_that_holds_the_title() {
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;

    let held = app
        .runtime
        .acquisition
        .title_walk_locks
        .acquire(&title.id)
        .await;
    let (labels_tx, mut labels) = tokio::sync::mpsc::unbounded_channel();
    let walk = tokio::spawn({
        let app = app.clone();
        let title_id = title.id.clone();
        async move {
            crate::acquisition::workflow::run_interactive_title_acquisition_walk(
                &app,
                &title_id,
                None,
                None,
                tokio_util::sync::CancellationToken::new(),
                move |progress| {
                    let _ = labels_tx.send(progress.stage_label);
                },
            )
            .await
        }
    });

    // The walk announces the wait right before it parks on the title lock, so
    // once the label arrives it has reached the contention point and the
    // empty search log below is a real observation, not an early read.
    loop {
        let label = within_deadline("the walk's stage label", labels.recv())
            .await
            .expect("the walk reports it is waiting before it finishes");
        if label.contains("waiting for") {
            break;
        }
    }
    assert!(
        indexer_client.searches.lock().await.is_empty(),
        "the interactive walk waits instead of racing the cycle"
    );

    drop(held);
    let stats = within_deadline("the walk to resume once the lock is released", walk)
        .await
        .expect("walk task")
        .expect("interactive title walk");
    assert!(stats.stages > 0, "the walk ran its stages after waiting");
    assert!(!indexer_client.searches.lock().await.is_empty());
}

/// A background pass that holds the title is told to hand it over: the
/// operator's walk cancels the holder's yield token as it starts waiting, and
/// runs as soon as the holder lets go. Adding a title wakes the cycle, so the
/// operator's "search this season" click lands right behind a background walk
/// that trickles for minutes; without the yield the job would sit behind all
/// of it.
#[tokio::test]
async fn an_interactive_walk_makes_a_background_holder_yield_the_title() {
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;

    let (held, yield_token) = app
        .runtime
        .acquisition
        .title_walk_locks
        .try_acquire_background(&title.id)
        .await
        .expect("a free title is taken by the cycle");
    let (labels_tx, mut labels) = tokio::sync::mpsc::unbounded_channel();
    let walk = tokio::spawn({
        let app = app.clone();
        let title_id = title.id.clone();
        async move {
            crate::acquisition::workflow::run_interactive_title_acquisition_walk(
                &app,
                &title_id,
                None,
                None,
                tokio_util::sync::CancellationToken::new(),
                move |progress| {
                    let _ = labels_tx.send(progress.stage_label);
                },
            )
            .await
        }
    });

    loop {
        let label = within_deadline("the walk's stage label", labels.recv())
            .await
            .expect("the walk reports it is waiting before it finishes");
        if label.contains("waiting for") {
            break;
        }
    }
    within_deadline("the background holder to be told to yield", async {
        yield_token.cancelled().await;
        Some(())
    })
    .await
    .expect("the operator's walk cancels the holder's token");
    assert!(
        indexer_client.searches.lock().await.is_empty(),
        "the interactive walk waits for the holder to let go rather than racing it"
    );
    assert!(
        app.runtime
            .acquisition
            .title_walk_locks
            .try_acquire_background(&title.id)
            .await
            .is_none(),
        "the title stays held while the cycle winds its walk down"
    );

    drop(held);
    let stats = within_deadline("the walk to run once the holder lets go", walk)
        .await
        .expect("walk task")
        .expect("interactive title walk");
    assert!(
        stats.stages > 0,
        "the walk ran its stages after the hand-over"
    );
    assert!(!indexer_client.searches.lock().await.is_empty());
}

/// The lock hands a yielded title to the waiting operator, not to the next
/// background try-lock: a cycle that comes back for the title while the
/// operator is queued on it is skipped, exactly as it would be for a title the
/// operator already holds.
#[tokio::test]
async fn a_yielded_title_goes_to_the_queued_operator_before_the_next_cycle() {
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let locks = app.runtime.acquisition.title_walk_locks.clone();

    let (held, yield_token) = locks
        .try_acquire_background(&title.id)
        .await
        .expect("a free title is taken by the cycle");
    let operator = tokio::spawn({
        let locks = locks.clone();
        let title_id = title.id.clone();
        async move { locks.acquire(&title_id).await }
    });
    within_deadline("the holder to be told to yield", async {
        yield_token.cancelled().await;
        Some(())
    })
    .await
    .expect("the queued operator cancels the holder's token");

    drop(held);
    let operator_guard = within_deadline("the operator to take the lock", operator)
        .await
        .expect("operator task");
    assert!(
        locks.try_acquire_background(&title.id).await.is_none(),
        "the cycle cannot take a title the operator holds"
    );

    drop(operator_guard);
    let (_held, next_yield_token) = locks
        .try_acquire_background(&title.id)
        .await
        .expect("the cycle takes the title back once the operator is done");
    assert!(
        !next_yield_token.is_cancelled(),
        "a new background holder starts with a fresh yield token"
    );
}

/// The season pack the gated fixture's indexer offers for its first season.
const FIRST_SEASON_PACK: &str = "Series.Pack.Scope.S01.1080p.WEB-DL-PACK";

/// Two seasons of missing episodes and an indexer whose queries wait at a gate.
async fn seed_gated_two_season_fixture() -> (
    AppUseCase,
    Title,
    Arc<TrackingIndexerClient>,
    Arc<tokio::sync::Semaphore>,
    Arc<StubDownloadClient>,
) {
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    let indexer = Arc::new(TrackingIndexerClient {
        search_gate: Some(gate.clone()),
        ..TrackingIndexerClient::default()
            .with_title_pack_titles(["Unrelated.Series.S01-S02.1080p.WEB-DL".to_string()])
            .with_season_pack_titles([FIRST_SEASON_PACK.to_string()])
    });
    let download_client = Arc::new(StubDownloadClient::default().with_unique_job_ids());
    let (app, title, indexer, _) =
        seed_series_scope_fixture(indexer, &[1, 2], download_client.clone(), 2, 2).await;
    (app, title, indexer, gate, download_client)
}

/// Answers gated queries until the second season's pack query waits at the
/// gate, so the first season's pack is already a proposal.
async fn answer_queries_until_the_second_season_is_searched(
    indexer: &TrackingIndexerClient,
    gate: &tokio::sync::Semaphore,
) {
    let mut answered = 0;
    loop {
        // The client records a query before it announces it, and an
        // announcement nobody waits for yet is kept, so none is missed here.
        indexer.search_started.notified().await;
        let searches = indexer.searches.lock().await;
        assert!(
            searches.iter().all(|search| search.episode.is_none()),
            "pack queries come before every episode query"
        );
        if searches.iter().any(|search| search.season == Some(2)) {
            return;
        }
        gate.add_permits(searches.len() - answered);
        answered = searches.len();
    }
}

/// Handing the title to an operator ends the background walk's searching, not
/// the season packs it has already found: their queries count as coverage, so
/// the next cycle would not find them again.
#[tokio::test]
async fn a_background_walk_that_yields_still_submits_what_it_found() {
    let (app, title, indexer, gate, download_client) = seed_gated_two_season_fixture().await;
    let walk = tokio::spawn({
        let app = app.clone();
        async move { app.run_background_acquisition_cycle_once().await }
    });
    within_deadline(
        "the second season's pack query",
        answer_queries_until_the_second_season_is_searched(&indexer, &gate),
    )
    .await;
    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty(),
        "season packs are only submitted at the end of the walk"
    );

    let operator_guard = within_deadline(
        "the title to be handed over",
        app.runtime.acquisition.title_walk_locks.acquire(&title.id),
    )
    .await;
    assert_eq!(
        *download_client.submitted_release_titles.lock().await,
        vec![FIRST_SEASON_PACK],
        "the pack found before the hand-over is submitted before the operator's turn"
    );
    drop(operator_guard);
    gate.add_permits(1_000);
    within_deadline("the background cycle to end", walk)
        .await
        .expect("walk task");
}

/// The other side of the same rule: an operator who cancels their own search
/// gets no season pack it had found.
#[tokio::test]
async fn a_cancelled_interactive_walk_submits_no_pack_it_found() {
    let (app, title, indexer, gate, download_client) = seed_gated_two_season_fixture().await;
    let cancellation = tokio_util::sync::CancellationToken::new();
    let walk = tokio::spawn({
        let app = app.clone();
        let title_id = title.id.clone();
        let cancellation = cancellation.clone();
        async move {
            crate::acquisition::workflow::run_interactive_title_acquisition_walk(
                &app,
                &title_id,
                None,
                None,
                cancellation,
                |_| {},
            )
            .await
        }
    });
    within_deadline(
        "the second season's pack query",
        answer_queries_until_the_second_season_is_searched(&indexer, &gate),
    )
    .await;

    cancellation.cancel();
    let stats = within_deadline("the cancelled walk to end", walk)
        .await
        .expect("walk task")
        .expect("cancelled walk finishes cleanly");
    assert_eq!(stats.proposals, 1, "the first season's pack had been found");
    assert_eq!(stats.committed, 0);
    assert_eq!(stats.set_aside, 1);
    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty()
    );
}

/// A cancelled job stops the walk between work items instead of running the
/// whole title out.
#[tokio::test]
async fn a_cancelled_interactive_walk_stops_between_stages() {
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;

    let cancellation = tokio_util::sync::CancellationToken::new();
    cancellation.cancel();
    let stats = crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &title.id,
        None,
        None,
        cancellation,
        |_| {},
    )
    .await
    .expect("cancelled walk finishes cleanly");

    assert_eq!(stats.stages, 0);
    assert!(indexer_client.searches.lock().await.is_empty());
}

/// Plan routing: only a title-scoped request for an episodic title becomes a
/// staged walk. A row-anchored request and a facet-wide sweep keep the flat
/// per-scope `queue_best_release` path they have always had.
#[tokio::test]
async fn automatic_search_of_unmonitored_title_reaches_the_walk_without_changing_monitoring() {
    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;
    app.services
        .catalog
        .titles
        .update_monitored(&title.id, false)
        .await
        .unwrap();
    let request = AcquisitionSearchRequest {
        automatic: true,
        title_id: Some(title.id.clone()),
        ..Default::default()
    };
    let scopes = app
        .resolve_acquisition_search_scopes(&test_admin_user(), &request)
        .await
        .unwrap();
    assert!(!scopes.is_empty());
    let crate::acquisition::wanted_views::AcquisitionSearchPlan::TitleWalk {
        scope_keys: keys, ..
    } = app.acquisition_search_plan(&request, scopes).await.unwrap()
    else {
        panic!("expected a title walk")
    };
    let stats =
        crate::acquisition::workflow::run_interactive_title_acquisition_walk_with_monitoring(
            &app,
            &title.id,
            None,
            Some(&keys),
            false,
            crate::domain_events::DomainEventActor::system(),
            tokio_util::sync::CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    assert!(stats.stages > 0);
    assert!(!indexer_client.searches.lock().await.is_empty());
    assert!(
        !app.services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await
            .unwrap()
            .unwrap()
            .monitored
    );
}

#[tokio::test]
async fn automatic_search_validates_catalog_seasons_and_accepts_specials() {
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let app = app.with_test_overrides(|services| {
        services.with_job_runs(Arc::new(RecordingJobRunRepo::default()))
    });
    let mut specials = app
        .services
        .catalog
        .shows
        .list_collections_for_title(&title.id)
        .await
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    specials.id = "automatic-search-specials".into();
    specials.collection_index = "0".into();
    specials.monitored = false;
    app.services
        .catalog
        .shows
        .create_collection(specials)
        .await
        .unwrap();
    for season in [0, 7] {
        app.resolve_acquisition_search_scopes(
            &test_admin_user(),
            &AcquisitionSearchRequest {
                automatic: true,
                title_id: Some(title.id.clone()),
                season_number: Some(season),
                ..Default::default()
            },
        )
        .await
        .expect("a catalog season, including zero, is valid");
    }
    for season in [-1, 9876] {
        assert!(
            app.resolve_acquisition_search_scopes(
                &test_admin_user(),
                &AcquisitionSearchRequest {
                    automatic: true,
                    title_id: Some(title.id.clone()),
                    season_number: Some(season),
                    ..Default::default()
                }
            )
            .await
            .is_err()
        );
    }
    let actor = test_admin_user();
    let started = app
        .start_acquisition_search_job(
            &actor,
            AcquisitionSearchRequest {
                automatic: true,
                title_id: Some(title.id.clone()),
                season_number: Some(0),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let accepted: serde_json::Value =
        serde_json::from_str(started.progress_json.as_deref().unwrap()).unwrap();
    assert_eq!(accepted["search"]["intent"], "AUTOMATIC");
    assert_eq!(accepted["search"]["seasonNumber"], 0);
    let final_view = await_acquisition_search_job(&app, &actor, &started.id).await;
    assert_eq!(final_view.state, "completed");
    assert_eq!(final_view.total, 0);
    let stored = app
        .services
        .events
        .job_runs
        .get_job_run(&started.id)
        .await
        .unwrap()
        .unwrap();
    let finished: serde_json::Value =
        serde_json::from_str(stored.progress_json.as_deref().unwrap()).unwrap();
    assert_eq!(finished["outcome"], "no_eligible_work");
    assert_eq!(finished["search"], accepted["search"]);
}

#[tokio::test]
async fn automatic_search_preserves_pauses_and_single_job_admission() {
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let candidates = app
        .services
        .library
        .media_files
        .list_missing_scope_candidates()
        .await
        .unwrap();
    let app = app.with_test_overrides(|services| {
        services.with_media_files(Arc::new(MockMediaFileRepo {
            missing_scope_candidates_override: Some(candidates),
            ..Default::default()
        }))
    });
    let actor = test_admin_user();
    let request = AcquisitionSearchRequest {
        automatic: true,
        title_id: Some(title.id.clone()),
        ..Default::default()
    };
    let lock = app
        .runtime
        .jobs
        .acquisition_search_lock
        .clone()
        .lock_owned()
        .await;
    let error = app
        .start_acquisition_search_job(&actor, request.clone())
        .await
        .unwrap_err();
    assert!(error.to_string().contains("Another search is running"));
    drop(lock);
    let scopes = app
        .resolve_acquisition_search_scopes(&actor, &request)
        .await
        .unwrap();
    let crate::acquisition::wanted_views::AcquisitionSearchPlan::TitleWalk { scope_keys, .. } =
        app.acquisition_search_plan(&request, scopes).await.unwrap()
    else {
        panic!("expected walk")
    };
    for key in scope_keys {
        app.pause_wanted_item(&actor, &key).await.unwrap();
    }
    let result = app
        .resolve_acquisition_search_scopes(&actor, &request)
        .await;
    assert_matches!(
        result, Err(AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. }) if message.contains("paused")
    );
    assert!(
        app.start_acquisition_search_job(
            &actor,
            AcquisitionSearchRequest {
                automatic: true,
                ..Default::default()
            }
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn automatic_search_rechecks_pauses_after_waiting_for_the_title() {
    let (app, title, indexer) = seed_recent_failed_season_pack_fixture().await;
    let keys: HashSet<_> = app
        .derive_acquisition_targets_for_title(&Utc::now(), Some(&title.id))
        .await
        .unwrap()
        .into_iter()
        .map(|target| target.scope_key)
        .collect();
    let held = app
        .runtime
        .acquisition
        .title_walk_locks
        .acquire(&title.id)
        .await;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let task_app = app.clone();
    let title_id = title.id.clone();
    let task_keys = keys.clone();
    let walk = tokio::spawn(async move {
        crate::acquisition::workflow::run_interactive_title_acquisition_walk_with_monitoring(
            &task_app,
            &title_id,
            None,
            Some(&task_keys),
            false,
            crate::domain_events::DomainEventActor::system(),
            tokio_util::sync::CancellationToken::new(),
            move |progress| {
                let _ = tx.send(progress.stage_label);
            },
        )
        .await
    });
    loop {
        let label = within_deadline("the walk's stage label", rx.recv())
            .await
            .unwrap();
        if label.contains("waiting for") {
            break;
        }
    }
    for key in keys {
        app.pause_wanted_item(&test_admin_user(), &key)
            .await
            .unwrap();
    }
    drop(held);
    let result = walk.await.unwrap();
    assert_matches!(
        result, Err(AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. }) if message.contains("paused")
    );
    assert!(
        indexer.searches.lock().await.is_empty(),
        "a paused wait must not dispatch searches"
    );
}

#[tokio::test]
async fn automatic_search_refuses_pack_coverage_of_a_paused_sibling_without_hiding_results() {
    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;
    let episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .unwrap();
    let mut subject = app
        .resolve_release_search_subject_for_episode(&title, "7", "23")
        .await
        .unwrap();
    let results = app
        .search_and_evaluate_subject(
            &title,
            &subject,
            &test_admin_user().id,
            SearchMode::Auto,
            tokio_util::sync::CancellationToken::new(),
            app.runtime.environment.now(),
        )
        .await
        .unwrap();
    assert!(
        !results.is_empty(),
        "fixture supplies a discoverable release"
    );
    app.pause_wanted_item(&test_admin_user(), &format!("episode:{}", episodes[0].id))
        .await
        .unwrap();
    let scopes = [
        SubmissionScope::EpisodeSet {
            episode_ids: episodes.iter().map(|episode| episode.id.clone()).collect(),
        },
        SubmissionScope::Collection {
            collection_id: episodes[0].collection_id.clone().unwrap(),
        },
    ];
    for scope in scopes {
        subject.submission_scope = scope.clone();
        let mut candidates = results.clone();
        for candidate in &mut candidates {
            candidate.coverage_scope = Some(scope.clone());
        }
        let evaluated = app
            .evaluate_search_results_for_subject(&title, &subject, candidates, false)
            .await
            .expect("evaluation should succeed");
        assert_eq!(evaluated.len(), results.len(), "discovery remains visible");
        assert!(
            evaluated
                .iter()
                .all(|candidate| candidate.auto_decision_code.as_deref()
                    == Some("acquisition_paused"))
        );
        assert!(
            app.ensure_acquisition_scope_unpaused(&title.id, &scope)
                .await
                .is_err(),
            "submission rechecks actual coverage"
        );
    }
    app.ensure_acquisition_scope_unpaused(
        &title.id,
        &SubmissionScope::Episode {
            episode_id: episodes[1].id.clone(),
        },
    )
    .await
    .unwrap();
    let unpaused_subject = app
        .resolve_release_search_subject_for_episode(
            &title,
            "7",
            episodes[1].episode_number.as_deref().unwrap(),
        )
        .await
        .unwrap();
    let unpaused_results = app
        .search_and_evaluate_subject(
            &title,
            &unpaused_subject,
            &test_admin_user().id,
            SearchMode::Auto,
            tokio_util::sync::CancellationToken::new(),
            app.runtime.environment.now(),
        )
        .await
        .unwrap();
    assert!(
        unpaused_results
            .iter()
            .any(|candidate| candidate.auto_eligible == Some(true)),
        "a paused sibling must not block a disjoint episode: {unpaused_results:?}"
    );
    assert!(
        app.services
            .workflow
            .download_submissions
            .list_for_title(&title.id)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn only_a_title_scoped_episodic_request_becomes_a_staged_walk() {
    use crate::acquisition::wanted_views::AcquisitionSearchPlan;

    let (app, title, _) = seed_recent_failed_season_pack_fixture().await;

    let plan = app
        .acquisition_search_plan(
            &AcquisitionSearchRequest {
                title_id: Some(title.id.clone()),
                season_number: Some(7),
                ..Default::default()
            },
            Vec::new(),
        )
        .await
        .expect("plan a title-scoped request");
    assert_matches!(
        plan,
        AcquisitionSearchPlan::TitleWalk {
            season_number: Some(7),
            ..
        }
    );

    let row_anchored = app
        .acquisition_search_plan(
            &AcquisitionSearchRequest {
                title_id: Some(title.id.clone()),
                wanted_item_id: Some("scope-row-id".to_string()),
                ..Default::default()
            },
            Vec::new(),
        )
        .await
        .expect("plan a row-anchored request");
    assert_matches!(
        row_anchored,
        AcquisitionSearchPlan::Scopes(_),
        "a row-anchored request still searches exactly the scope it names"
    );

    let sweep = app
        .acquisition_search_plan(&AcquisitionSearchRequest::default(), Vec::new())
        .await
        .expect("plan a facet-wide sweep");
    assert_matches!(
        sweep,
        AcquisitionSearchPlan::Scopes(_),
        "a sweep has no single title to walk"
    );
}

/// Give the fixture's seeded scopes the facet's default library id.
///
/// The fixture leaves `library_id` unset, which the convergence cycle does not
/// care about — it derives targets directly — but an operator's *request* is
/// narrowed by library permission, so an unset library resolves to no scopes at
/// all. Anything exercising the request-shaped path needs this first.
async fn attach_default_library_to_scope_states(app: &AppUseCase, facet: MediaFacet) {
    let states = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
            limit: i64::MAX,
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("list seeded scope states");
    for mut state in states {
        state.library_id = Some(scryer_domain::default_library_id_for_facet(&facet));
        app.services
            .workflow
            .acquisition_scope_states
            .upsert_acquisition_scope_state(&state)
            .await
            .expect("attach the default library to a seeded scope");
    }
}

/// Poll an acquisition-search job until it leaves the running state.
async fn await_acquisition_search_job(
    app: &AppUseCase,
    actor: &User,
    run_id: &str,
) -> AcquisitionSearchJobView {
    wait_for(
        "the acquisition search job to reach a terminal state",
        || async {
            let view = app
                .acquisition_search_job(actor, run_id)
                .await
                .expect("read the acquisition search job")
                .expect("the job exists");
            view.finished_at.is_some().then_some(view)
        },
    )
    .await
}

#[tokio::test]
async fn accepted_lifecycle_searches_recover_once_with_original_job_ids() {
    let harness = bootstrap_media_request_app();
    harness
        .users
        .create(harness.manager.clone(), Default::default())
        .await
        .unwrap();
    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = harness.app.with_test_overrides({
        let jobs = jobs.clone();
        move |services| services.with_job_runs(jobs)
    });
    let now = Utc::now();
    for (id, summary) in [
        (
            "recover-valid",
            serde_json::json!({"schema_version": 1, "maintenance_action_request": {
                "wanted_kind": "missing", "facet": null, "library_ids": [],
                "title_id": null, "season_number": null, "wanted_item_id": null
            }})
            .to_string(),
        ),
        ("recover-invalid", "{}".into()),
    ] {
        jobs.seed(JobRunRecord {
            activity: Default::default(),
            id: id.into(),
            job_key: JobKey::AcquisitionSearch,
            operation_type: "maintenance_acquisition_search:missing:0".into(),
            status: JobRunStatus::Running,
            trigger_source: JobTriggerSource::SystemInternal,
            actor_user_id: Some(harness.manager.id.clone()),
            progress_json: None,
            summary_json: Some(summary),
            summary_text: None,
            error_text: None,
            started_at: now,
            completed_at: None,
            created_at: now,
            updated_at: now,
        })
        .await;
    }
    let admission = app
        .runtime
        .jobs
        .acquisition_search_lock
        .clone()
        .lock_owned()
        .await;
    let reserved = app.resume_interrupted_lifecycle_searches().await.unwrap();
    assert_eq!(reserved.len(), 2);
    assert!(
        app.resume_interrupted_lifecycle_searches()
            .await
            .unwrap()
            .is_empty()
    );
    app.reconcile_interrupted_job_runs(&reserved).await.unwrap();
    drop(admission);
    let valid = await_acquisition_search_job(&app, &harness.manager, "recover-valid").await;
    assert_eq!(valid.state, "completed");
    let invalid = await_acquisition_search_job(&app, &harness.manager, "recover-invalid").await;
    assert_eq!(invalid.state, "failed");
    assert_eq!(
        jobs.list_job_runs(Some(JobKey::AcquisitionSearch), 10)
            .await
            .unwrap()
            .len(),
        2
    );
    assert!(
        app.resume_interrupted_lifecycle_searches()
            .await
            .unwrap()
            .is_empty()
    );
}

/// A lifecycle sequence dispatches its Search step as the synthetic system
/// actor, which has no persisted user row: recovery has to reconstruct it or
/// the step is lost with its receipt already marked accepted.
#[tokio::test]
async fn a_lifecycle_search_dispatched_by_the_system_actor_recovers() {
    let harness = bootstrap_media_request_app();
    harness
        .users
        .create(harness.manager.clone(), Default::default())
        .await
        .unwrap();
    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = harness.app.with_test_overrides({
        let jobs = jobs.clone();
        move |services| services.with_job_runs(jobs)
    });
    let now = Utc::now();
    jobs.seed(JobRunRecord {
        activity: Default::default(),
        id: "recover-system-actor".into(),
        job_key: JobKey::AcquisitionSearch,
        operation_type: "maintenance_acquisition_search:missing:0".into(),
        status: JobRunStatus::Running,
        trigger_source: JobTriggerSource::SystemInternal,
        actor_user_id: Some(User::SYSTEM_EXECUTION_ID.to_string()),
        progress_json: None,
        summary_json: Some(
            serde_json::json!({"schema_version": 1, "maintenance_action_request": {
                "wanted_kind": "missing", "facet": null, "library_ids": [],
                "title_id": null, "season_number": null, "wanted_item_id": null
            }})
            .to_string(),
        ),
        summary_text: None,
        error_text: None,
        started_at: now,
        completed_at: None,
        created_at: now,
        updated_at: now,
    })
    .await;

    assert_eq!(
        app.resume_interrupted_lifecycle_searches().await.unwrap(),
        vec!["recover-system-actor".to_string()]
    );
    let view = await_acquisition_search_job(&app, &harness.manager, "recover-system-actor").await;
    assert_eq!(
        view.state, "completed",
        "the synthetic actor is reconstructed rather than looked up: {view:?}"
    );
}

/// The job's actor column references `users`, and the synthetic system actor
/// has no row there, so a lifecycle Search dispatch must not store its id:
/// on a real database that insert fails its foreign key and the step fails.
/// The run records the actor as `system_actor` instead, and recovery resumes
/// it as the system actor from that marker alone.
#[tokio::test]
async fn a_system_lifecycle_search_stores_no_actor_id_and_still_recovers() {
    let harness = bootstrap_media_request_app();
    harness
        .users
        .create(harness.manager.clone(), Default::default())
        .await
        .unwrap();
    let evaluation = Arc::new(
        crate::lib_tests::lifecycle_evaluation::InMemoryLifecycleEvaluationRepo::default(),
    );
    let jobs = Arc::new(RecordingJobRunRepo::with_lifecycle_action_job_receipts(
        evaluation.action_job_receipts.clone(),
    ));
    let app = harness.app.with_test_overrides({
        let jobs = jobs.clone();
        let evaluation = evaluation.clone();
        move |services| {
            services
                .with_lifecycle_evaluation_store(evaluation)
                .with_job_runs(jobs)
        }
    });
    let now = Utc::now();
    let key = scryer_domain::LifecycleActionStepKey {
        candidate_id: "candidate-system-search".into(),
        match_generation: 1,
        revision_number: 1,
        step_id: "search".into(),
    };
    let receipt = scryer_domain::LifecycleActionJobReceipt {
        schema_version: scryer_domain::LIFECYCLE_ACTION_JOB_RECEIPT_SCHEMA_VERSION,
        logical_request_key: key.logical_request_key(),
        key,
        dispatch_attempt: 1,
        request_hash: "system-search-hash".into(),
        job_run_id: Some("system-lifecycle-search".into()),
        state: scryer_domain::LifecycleActionJobReceiptState::Accepted,
        reconciliation_evidence_json: "{}".into(),
        created_at: now,
        updated_at: now,
    };
    let request = AcquisitionSearchRequest {
        automatic: false,
        wanted_kind: WantedKind::Missing,
        facet: None,
        library_ids: Vec::new(),
        title_id: None,
        season_number: None,
        wanted_item_id: None,
        profile_slot: None,
    };
    app.start_lifecycle_acquisition_search_job(&crate::identity::scryer_caller(), request, receipt)
        .await
        .expect("the system actor dispatches a lifecycle Search");
    let view =
        await_acquisition_search_job(&app, &harness.manager, "system-lifecycle-search").await;
    assert_eq!(view.state, "completed", "{view:?}");
    let stored = jobs
        .get_job_run("system-lifecycle-search")
        .await
        .unwrap()
        .expect("the dispatch stores its job run");
    assert_eq!(stored.actor_user_id, None);
    let summary: serde_json::Value =
        serde_json::from_str(stored.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["system_actor"], serde_json::json!(true));

    // Recovery reads the marker: the same row, interrupted, resumes as the
    // system actor. Without the marker an absent actor is still refused.
    for (id, system_actor) in [("recover-marked", true), ("recover-unmarked", false)] {
        jobs.seed(JobRunRecord {
            activity: Default::default(),
            id: id.into(),
            job_key: JobKey::AcquisitionSearch,
            operation_type: "maintenance_acquisition_search:missing:0".into(),
            status: JobRunStatus::Running,
            trigger_source: JobTriggerSource::SystemInternal,
            actor_user_id: None,
            progress_json: None,
            summary_json: Some(
                serde_json::json!({"schema_version": 1, "system_actor": system_actor,
                    "maintenance_action_request": {
                    "wanted_kind": "missing", "facet": null, "library_ids": [],
                    "title_id": null, "season_number": null, "wanted_item_id": null
                }})
                .to_string(),
            ),
            summary_text: None,
            error_text: None,
            started_at: now,
            completed_at: None,
            created_at: now,
            updated_at: now,
        })
        .await;
    }
    let reserved = app.resume_interrupted_lifecycle_searches().await.unwrap();
    assert_eq!(reserved.len(), 2, "{reserved:?}");
    app.reconcile_interrupted_job_runs(&reserved).await.unwrap();
    let marked = await_acquisition_search_job(&app, &harness.manager, "recover-marked").await;
    assert_eq!(marked.state, "completed", "{marked:?}");
    let unmarked = await_acquisition_search_job(&app, &harness.manager, "recover-unmarked").await;
    assert_eq!(unmarked.state, "failed", "{unmarked:?}");
}

#[tokio::test]
async fn recovered_lifecycle_search_does_not_resubmit_pending_downloads() {
    let (app, title, _, downloads) = seed_recent_failed_season_pack_fixture_with_indexer(Arc::new(
        TrackingIndexerClient::default()
            .with_season_pack_titles([
                "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-FIRST".to_string()
            ])
            .stamping_indexer_ids(),
    ))
    .await;
    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| services.with_job_runs(jobs.clone()));
    attach_default_library_to_scope_states(&app, MediaFacet::Anime).await;
    let actor = test_admin_user();
    app.services
        .identity
        .users
        .create(actor.clone(), Default::default())
        .await
        .unwrap();
    let now = Utc::now();
    let run = JobRunRecord {
        activity: Default::default(),
        id: "recover-pending-download".into(),
        job_key: JobKey::AcquisitionSearch,
        operation_type: "maintenance_acquisition_search:missing:2".into(),
        status: JobRunStatus::Running,
        trigger_source: JobTriggerSource::SystemInternal,
        actor_user_id: Some(actor.id.clone()),
        progress_json: None,
        summary_json: Some(
            serde_json::json!({
                "schema_version": 1,
                "maintenance_action_request": {
                    "automatic": true, "wanted_kind": "missing", "facet": "anime",
                    "library_ids": [title.library_id], "title_id": title.id,
                    "season_number": null, "wanted_item_id": null
                }
            })
            .to_string(),
        ),
        summary_text: None,
        error_text: None,
        started_at: now,
        completed_at: None,
        created_at: now,
        updated_at: now,
    };
    jobs.seed(run.clone()).await;
    assert_eq!(
        app.resume_interrupted_lifecycle_searches().await.unwrap(),
        vec![run.id.clone()]
    );
    let first = await_acquisition_search_job(&app, &actor, &run.id).await;
    assert_eq!(first.state, "completed");
    let submitted = downloads.submitted_release_titles.lock().await.clone();
    assert!(
        !submitted.is_empty(),
        "the recovery must perform real acquisition work"
    );

    // Model a restart after durable submission but before the job's terminal write.
    jobs.update_job_run(&run).await.unwrap();
    assert_eq!(
        app.resume_interrupted_lifecycle_searches().await.unwrap(),
        vec![run.id.clone()]
    );
    let second = await_acquisition_search_job(&app, &actor, &run.id).await;
    assert_eq!(second.state, "completed");
    assert_eq!(*downloads.submitted_release_titles.lock().await, submitted);
    assert_eq!(
        jobs.list_job_runs(Some(JobKey::AcquisitionSearch), 10)
            .await
            .unwrap()
            .len(),
        1
    );
}

/// A job whose every submission is refused must fail, not complete with nothing
/// grabbed.
///
/// The staged walk replaced one `queue_best_release` per scope, and that flat
/// path counted a failure for every scope whose submit errored. Losing that
/// count turned the whole "the mapped download client is globally disabled"
/// shape — which the `indexer-download-client-mapping` e2e gate asserts on —
/// into a COMPLETED job with `grabbed = 0`.
#[tokio::test]
async fn a_title_walk_whose_only_download_client_is_disabled_fails_the_job() {
    let (app, title, _, download_client) = seed_recent_failed_season_pack_fixture_with_indexer(
        Arc::new(TrackingIndexerClient::default()),
    )
    .await;
    // The job's terminal state is read back off its run record, so the bootstrap
    // needs a job-run store that remembers one.
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    attach_default_library_to_scope_states(&app, MediaFacet::Anime).await;
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "mapped download client is globally disabled".to_string(),
        )))
        .await;

    let actor = test_admin_user();
    let run = app
        .start_acquisition_search_job(
            &actor,
            AcquisitionSearchRequest {
                title_id: Some(title.id.clone()),
                ..Default::default()
            },
        )
        .await
        .expect("start the title-scoped acquisition search");

    let view = await_acquisition_search_job(&app, &actor, &run.id).await;
    assert_eq!(
        view.state, "failed",
        "every submission was refused: {view:?}"
    );
    assert_eq!(view.grabbed_count, 0);
    assert!(
        view.failed_count > 0,
        "a scope that could not submit counts against the job: {view:?}"
    );
    assert_eq!(
        view.processed, view.total,
        "the walk ran every work item it announced: {view:?}"
    );
}

/// The season-pack fixture with an indexer that offers a season pack, so a walk
/// over the title grabs.
async fn seed_grabbing_season_pack_fixture() -> (AppUseCase, Title, Arc<StubDownloadClient>) {
    let (app, title, _, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer(Arc::new(
            TrackingIndexerClient::default()
                .with_season_pack_titles([
                    "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-ATTRIBUTION".to_string()
                ])
                .stamping_indexer_ids(),
        ))
        .await;
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    attach_default_library_to_scope_states(&app, MediaFacet::Anime).await;
    (app, title, download_client)
}

/// Who each of the title's grab events is recorded against.
async fn release_grabbed_actors(
    app: &AppUseCase,
    title_id: &str,
) -> Vec<(scryer_domain::DomainEventActorKind, Option<String>)> {
    app.services
        .events
        .domain_events
        .list(&DomainEventFilter {
            event_types: Some(vec![DomainEventType::ReleaseGrabbed]),
            title_id: Some(title_id.to_string()),
            facet: None,
            stream_id: None,
            media_request_ids: None,
            after_sequence: Some(0),
            before_sequence: None,
            limit: 100,
        })
        .await
        .expect("load the grab events")
        .into_iter()
        .filter(|event| matches!(event.payload, DomainEventPayload::ReleaseGrabbed(_)))
        .map(|event| (event.actor_kind, event.actor_user_id))
        .collect()
}

/// An operator who picks several items in a row gets every one searched: each
/// waits behind the search that is running instead of being refused.
#[tokio::test]
async fn single_item_searches_wait_in_line_behind_a_running_search() {
    let (app, title, _) = seed_grabbing_season_pack_fixture().await;
    let actor = test_admin_user();
    let mut episode_keys: Vec<String> = app
        .derive_acquisition_targets_for_title(&Utc::now(), Some(&title.id))
        .await
        .unwrap()
        .into_iter()
        .map(|target| target.scope_key)
        .filter(|key| key.starts_with("episode:"))
        .collect();
    episode_keys.sort();
    assert!(episode_keys.len() >= 2, "{episode_keys:?}");
    let single_item = |key: &str| AcquisitionSearchRequest {
        wanted_item_id: Some(key.to_string()),
        ..Default::default()
    };

    let admission = app
        .runtime
        .jobs
        .acquisition_search_lock
        .clone()
        .lock_owned()
        .await;
    let first = app
        .start_acquisition_search_job(&actor, single_item(&episode_keys[0]))
        .await
        .expect("a single-item search is accepted while another search runs");
    assert_eq!(first.status, JobRunStatus::Queued);
    let again = app
        .start_acquisition_search_job(&actor, single_item(&episode_keys[0]))
        .await
        .expect("asking again for a waiting item is accepted");
    assert_eq!(again.id, first.id, "the item is not searched twice");
    let second = app
        .start_acquisition_search_job(&actor, single_item(&episode_keys[1]))
        .await
        .expect("a second item joins the line");
    assert_ne!(second.id, first.id);
    assert_eq!(second.status, JobRunStatus::Queued);

    let refused = app
        .start_acquisition_search_job(
            &actor,
            AcquisitionSearchRequest {
                automatic: true,
                title_id: Some(title.id.clone()),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(
        refused
            .validation_reason()
            .and_then(crate::AcquisitionReason::parse),
        Some(crate::AcquisitionReason::AnotherSearchRunning),
        "a title-wide search keeps single admission"
    );

    assert!(
        app.cancel_acquisition_search(&actor, &second.id)
            .await
            .unwrap()
    );
    let cancelled = await_acquisition_search_job(&app, &actor, &second.id).await;
    assert_eq!(cancelled.state, "cancelled", "{cancelled:?}");
    let waiting = app
        .acquisition_search_job(&actor, &first.id)
        .await
        .unwrap()
        .unwrap();
    assert!(
        waiting.finished_at.is_none(),
        "the first item is still waiting for its turn: {waiting:?}"
    );

    drop(admission);
    let finished = await_acquisition_search_job(&app, &actor, &first.id).await;
    assert_eq!(finished.state, "completed", "{finished:?}");
    assert_eq!(finished.processed, 1, "{finished:?}");
    assert!(
        !app.runtime
            .jobs
            .job_run_tracker
            .has_active_job(JobKey::AcquisitionSearch)
            .await
    );
}

/// Two requests for the same item that arrive together start one search.
#[tokio::test]
async fn concurrent_requests_for_one_item_start_one_search() {
    let (app, title, _) = seed_grabbing_season_pack_fixture().await;
    let actor = test_admin_user();
    let mut episode_keys: Vec<String> = app
        .derive_acquisition_targets_for_title(&Utc::now(), Some(&title.id))
        .await
        .unwrap()
        .into_iter()
        .map(|target| target.scope_key)
        .filter(|key| key.starts_with("episode:"))
        .collect();
    episode_keys.sort();
    let request = || AcquisitionSearchRequest {
        wanted_item_id: Some(episode_keys[0].clone()),
        ..Default::default()
    };

    // Hold the running-search slot so both requests have to wait in line and
    // stay active while the test looks at them.
    let admission = app
        .runtime
        .jobs
        .acquisition_search_lock
        .clone()
        .lock_owned()
        .await;
    // Hold the start step closed too, so both requests pass the early
    // same-item check before either records its run. `join!` polls the
    // branches in order, so the step opens only once both wait at it.
    let start_step = app
        .runtime
        .jobs
        .acquisition_search_start_lock
        .clone()
        .lock_owned()
        .await;
    let (first, second, ()) = tokio::join!(
        app.start_acquisition_search_job(&actor, request()),
        app.start_acquisition_search_job(&actor, request()),
        async move { drop(start_step) },
    );
    let first = first.expect("the first request is accepted");
    let second = second.expect("the second request is accepted");
    assert_eq!(first.id, second.id, "the item is not searched twice");
    let active_searches = app
        .runtime
        .jobs
        .job_run_tracker
        .list_active()
        .await
        .into_iter()
        .filter(|run| run.job_key == JobKey::AcquisitionSearch)
        .count();
    assert_eq!(active_searches, 1);

    assert!(
        app.cancel_acquisition_search(&actor, &first.id)
            .await
            .unwrap()
    );
    let cancelled = await_acquisition_search_job(&app, &actor, &first.id).await;
    assert_eq!(cancelled.state, "cancelled", "{cancelled:?}");
    drop(admission);
}

#[tokio::test]
async fn an_operator_automatic_title_search_records_the_operator_on_its_grabs() {
    let (app, title, download_client) = seed_grabbing_season_pack_fixture().await;
    let operator = test_admin_user();

    let run = app
        .start_acquisition_search_job(
            &operator,
            AcquisitionSearchRequest {
                automatic: true,
                title_id: Some(title.id.clone()),
                ..Default::default()
            },
        )
        .await
        .expect("start the operator's automatic title search");
    let view = await_acquisition_search_job(&app, &operator, &run.id).await;

    assert_eq!(view.state, "completed", "{view:?}");
    assert!(view.grabbed_count > 0, "the walk grabbed: {view:?}");
    assert!(
        !download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty()
    );
    let actors = release_grabbed_actors(&app, &title.id).await;
    assert!(!actors.is_empty(), "the grab was recorded");
    assert!(
        actors.iter().all(|actor| *actor
            == (
                scryer_domain::DomainEventActorKind::User,
                Some(operator.id.clone())
            )),
        "every grab names the operator who started the search: {actors:?}"
    );
}

/// Media-request approval and lifecycle sequences dispatch their search as
/// the system execution actor, which holds no persisted grants of its own. The
/// search must still be authorized, run, and grab, and its grabs stay recorded
/// against the system.
#[tokio::test]
async fn a_search_run_as_the_system_execution_actor_still_grabs_and_records_the_system() {
    let (app, title, download_client) = seed_grabbing_season_pack_fixture().await;
    let system = crate::identity::scryer_caller();

    let run = app
        .start_acquisition_search_job(
            &system,
            AcquisitionSearchRequest {
                automatic: true,
                title_id: Some(title.id.clone()),
                ..Default::default()
            },
        )
        .await
        .expect("the system execution actor is authorized to search");
    let view = await_acquisition_search_job(&app, &test_admin_user(), &run.id).await;

    assert_eq!(view.state, "completed", "{view:?}");
    assert!(view.grabbed_count > 0, "the walk grabbed: {view:?}");
    assert!(
        !download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty()
    );
    let actors = release_grabbed_actors(&app, &title.id).await;
    assert!(!actors.is_empty(), "the grab was recorded");
    assert!(
        actors
            .iter()
            .all(|actor| *actor == (scryer_domain::DomainEventActorKind::System, None)),
        "a system-run search records the system: {actors:?}"
    );
}

/// An approved request's search is queued without checking the requester's
/// permissions, because request policy already authorized it. A requester who
/// could not search themselves still gets the grab, recorded against the
/// system that made it.
#[tokio::test]
async fn an_approved_request_from_a_user_without_search_permission_still_grabs() {
    let (app, title, download_client) = seed_grabbing_season_pack_fixture().await;
    let requester = library_permission_user(
        "attribution-requester",
        &title.library_id,
        &[
            scryer_domain::LibraryPermission::Request,
            scryer_domain::LibraryPermission::AutoApproveRequests,
        ],
    );
    assert!(
        app.start_acquisition_search_job(
            &requester,
            AcquisitionSearchRequest {
                automatic: true,
                title_id: Some(title.id.clone()),
                ..Default::default()
            },
        )
        .await
        .is_err(),
        "the requester must not be able to search for this to prove anything"
    );

    app.trigger_title_wanted_search_unchecked(
        &title.id,
        SubmissionConflictPolicy::from_replace_flag(false),
    )
    .await
    .expect("the approval's search is queued without the requester's permissions");
    app.run_background_acquisition_cycle_once().await;

    assert!(
        !download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty(),
        "the approved title was searched and grabbed"
    );
    let actors = release_grabbed_actors(&app, &title.id).await;
    assert!(!actors.is_empty(), "the grab was recorded");
    assert!(
        actors
            .iter()
            .all(|actor| *actor == (scryer_domain::DomainEventActorKind::System, None)),
        "the approved request's grab records the system: {actors:?}"
    );
}

#[tokio::test]
async fn background_cycle_grabs_stay_recorded_against_the_system() {
    let (app, title, download_client) = seed_grabbing_season_pack_fixture().await;

    app.run_background_acquisition_cycle_once().await;

    assert!(
        !download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty(),
        "the background cycle grabbed"
    );
    let actors = release_grabbed_actors(&app, &title.id).await;
    assert!(!actors.is_empty(), "the grab was recorded");
    assert!(
        actors
            .iter()
            .all(|actor| *actor == (scryer_domain::DomainEventActorKind::System, None)),
        "background grabs record the system: {actors:?}"
    );
}

/// A search job's progress write must never strand the walk it is reporting on.
///
/// On sqlite every write takes one process-wide writer gate and holds it for the
/// whole transaction, awaits included — so a walk that yields mid-write owns the
/// gate while it is not running. The job used to consume the walk's progress
/// channel from a `select!` whose progress arm awaited the job-run write inline,
/// with the walk pinned and unpolled: the final stage's progress step landed in
/// the channel in the same poll that the walk's end-of-walk arbitration entered
/// a transaction, so the progress write blocked on the gate the stranded walk
/// held. The job stuck at N-1/N and every sqlite write in the process deadlocked
/// until restart.
///
/// Here both the scope-state writes the walk makes and the job-run progress
/// write take one modeled gate, and the scope writes yield while holding it.
/// With the progress writer on its own task the runtime keeps polling the walk,
/// the gate is released, and the job terminates.
#[tokio::test]
async fn a_title_walk_holding_the_writer_gate_still_finishes_while_progress_is_written() {
    let writer_gate = Arc::new(tokio::sync::Mutex::new(()));
    let (app, title, _, _) = seed_recent_failed_season_pack_fixture_with_indexer_and_scope_states(
        Arc::new(TrackingIndexerClient::default()),
        Arc::new(TrackingAcquisitionScopeStateRepo::gated_on(
            writer_gate.clone(),
        )),
        Arc::new(TrackingPendingReleaseRepo::default()),
    )
    .await;
    let job_runs = Arc::new(RecordingJobRunRepo::gated_on(writer_gate.clone()));
    let app = app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    attach_default_library_to_scope_states(&app, MediaFacet::Anime).await;

    let actor = test_admin_user();
    let run = app
        .start_acquisition_search_job(
            &actor,
            AcquisitionSearchRequest {
                title_id: Some(title.id.clone()),
                ..Default::default()
            },
        )
        .await
        .expect("start the title-scoped acquisition search");

    // A progress write must not strand the walk that holds the writer gate;
    // the helper's hang guard fails the test if it does.
    let view = await_acquisition_search_job(&app, &actor, &run.id).await;
    assert!(
        view.total > 0,
        "the walk announced its work items: {view:?}"
    );
    assert_eq!(
        view.processed, view.total,
        "the walk ran every work item it announced: {view:?}"
    );
    let persisted = job_runs
        .get_job_run(&run.id)
        .await
        .expect("read the persisted run")
        .expect("the run exists");
    assert!(
        persisted.status.is_terminal(),
        "the job run reached a terminal status: {:?}",
        persisted.status
    );
}

/// The saved-results lane is a submission too: a job whose only candidate is a
/// saved search result the disabled download client refuses must fail.
///
/// A scope that already holds ranked results — the remainder a background walk
/// saved when the same client refused it — walks them before it would spend an
/// indexer query. That walk submits, the client refuses, and the release is
/// kept `Standby` for when the client recovers. It is the same refused
/// submission the search lane counts, so it counts against the job the same
/// way; otherwise the job reads COMPLETED with nothing grabbed, which is what
/// the `indexer-download-client-mapping` e2e gate caught once the background
/// walk of a newly added title reached the scope before the operator's search.
#[tokio::test]
async fn a_title_walk_whose_saved_result_the_disabled_client_refuses_fails_the_job() {
    // The indexers hold nothing, so the saved result is the job's only
    // candidate and its refusal the only submission the job can make.
    let (app, title, _, download_client) = seed_recent_failed_season_pack_fixture_with_indexer(
        Arc::new(TrackingIndexerClient::default().returning_no_results()),
    )
    .await;
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    attach_default_library_to_scope_states(&app, MediaFacet::Anime).await;
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "mapped download client is globally disabled".to_string(),
        )))
        .await;

    let episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list the fixture episodes");
    let first_episode = episodes
        .iter()
        .find(|episode| episode.episode_number.as_deref() == Some("23"))
        .expect("the fixture has S07E23");
    let first_scope = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
            limit: i64::MAX,
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("list seeded scope states")
        .into_iter()
        .find(|state| state.episode_id.as_deref() == Some(first_episode.id.as_str()))
        .expect("S07E23 has a wanted scope");
    let saved = pending_movie_release(
        &first_scope.id,
        &title,
        "Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-SAVED",
        PendingReleaseStatus::Standby,
    );
    app.services
        .workflow
        .pending_releases
        .insert_pending_release(&saved)
        .await
        .expect("seed the saved search result");

    let actor = test_admin_user();
    let run = app
        .start_acquisition_search_job(
            &actor,
            AcquisitionSearchRequest {
                title_id: Some(title.id.clone()),
                season_number: Some(7),
                ..Default::default()
            },
        )
        .await
        .expect("start the season-scoped acquisition search");

    let view = await_acquisition_search_job(&app, &actor, &run.id).await;
    let saved_status = app
        .services
        .workflow
        .pending_releases
        .get_pending_release(&saved.id)
        .await
        .expect("load the saved result")
        .expect("the saved result still exists")
        .status;
    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        !submitted.is_empty()
            && submitted
                .iter()
                .all(|release| release == &saved.release_title),
        "the job submitted the saved result, and nothing else: {submitted:?}"
    );
    assert_eq!(
        saved_status,
        PendingReleaseStatus::Standby,
        "the refused saved result is kept for when the client recovers, never expired"
    );
    assert_eq!(
        view.state, "failed",
        "the only submission the job made was refused: {view:?}"
    );
    assert_eq!(view.grabbed_count, 0);
    assert_eq!(
        view.failed_count, 1,
        "one episode scope could not submit, counted once however many stages tried it: {view:?}"
    );
    assert_eq!(
        view.processed, view.total,
        "the walk ran every work item it announced: {view:?}"
    );
}

/// A `waiting` row the RSS lane parked because the client refused it is not a
/// delay hold, and a season search that meets one must still submit and count.
///
/// The `indexer-download-client-mapping` gate caught the other reading: an RSS
/// tick promoted the fixture release, the disabled mapped client refused it,
/// and the lane kept the row `waiting` under `download_client_unavailable`.
/// The operator's season search then found the row, took it for the delay
/// lane's claim on the scope, and walked on without submitting — so nothing
/// was refused *by the job*, and it read COMPLETED with nothing grabbed. The
/// row is a refusal awaiting the client's return; the walk has to submit
/// again, and when the client is still gone, that refusal fails the job.
#[tokio::test]
async fn a_title_walk_resubmits_a_waiting_result_the_client_refused_and_fails_the_job() {
    // The indexers hold nothing, so the refused row is the job's only
    // candidate: a walk that takes it for a hold makes no submission at all.
    let (app, title, _, download_client) = seed_recent_failed_season_pack_fixture_with_indexer(
        Arc::new(TrackingIndexerClient::default().returning_no_results()),
    )
    .await;
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    attach_default_library_to_scope_states(&app, MediaFacet::Anime).await;
    download_client
        .set_submit_error(Some(StubSubmitError::SubmitUnavailable(
            "mapped download client is globally disabled".to_string(),
        )))
        .await;

    let episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list the fixture episodes");
    let first_episode = episodes
        .iter()
        .find(|episode| episode.episode_number.as_deref() == Some("23"))
        .expect("the fixture has S07E23");
    let first_scope = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
            limit: i64::MAX,
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("list seeded scope states")
        .into_iter()
        .find(|state| state.episode_id.as_deref() == Some(first_episode.id.as_str()))
        .expect("S07E23 has a wanted scope");
    // What the RSS lane leaves behind after the client refuses its promotion.
    let mut refused = pending_movie_release(
        &first_scope.id,
        &title,
        "Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-RSS",
        PendingReleaseStatus::Waiting,
    );
    refused.last_decision_code = Some(
        crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadClientUnavailable
            .as_str()
            .to_string(),
    );
    app.services
        .workflow
        .pending_releases
        .insert_pending_release(&refused)
        .await
        .expect("seed the refused RSS row");

    let actor = test_admin_user();
    let run = app
        .start_acquisition_search_job(
            &actor,
            AcquisitionSearchRequest {
                title_id: Some(title.id.clone()),
                season_number: Some(7),
                ..Default::default()
            },
        )
        .await
        .expect("start the season-scoped acquisition search");

    let view = await_acquisition_search_job(&app, &actor, &run.id).await;
    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        !submitted.is_empty()
            && submitted
                .iter()
                .all(|release| release == &refused.release_title),
        "the refused row is no hold: the job submitted it again, and nothing else: {submitted:?}"
    );
    let kept = app
        .services
        .workflow
        .pending_releases
        .get_pending_release(&refused.id)
        .await
        .expect("load the refused row")
        .expect("the refused row still exists");
    assert_matches!(
        kept.status,
        PendingReleaseStatus::Waiting | PendingReleaseStatus::Standby,
        "the row is kept for when the client recovers, never expired: {:?}",
        kept.status
    );
    assert_eq!(
        view.state, "failed",
        "the only submission the job made was refused: {view:?}"
    );
    assert_eq!(view.grabbed_count, 0);
    assert_eq!(
        view.failed_count, 1,
        "one episode scope could not submit: {view:?}"
    );
    assert_eq!(
        view.processed, view.total,
        "the walk ran every work item it announced: {view:?}"
    );
    assert!(
        title_blocklist_entries(&app, &title.id).await.is_empty(),
        "a refused submission never blocklists the release"
    );
}

/// A request narrows by wanted kind; the target derivation does not. The walk
/// therefore runs the scopes the *request* resolved to, not everything derived
/// for the title — otherwise "search cutoff-unmet for this title" would go on to
/// search the title's missing scopes as well.
#[tokio::test]
async fn a_cutoff_unmet_title_request_does_not_search_the_titles_missing_scopes() {
    use crate::acquisition::wanted_views::AcquisitionSearchPlan;

    let (app, title, indexer_client) = seed_recent_failed_season_pack_fixture().await;
    attach_default_library_to_scope_states(&app, MediaFacet::Anime).await;

    let missing_plan = app
        .acquisition_search_plan(
            &AcquisitionSearchRequest {
                wanted_kind: WantedKind::Missing,
                title_id: Some(title.id.clone()),
                ..Default::default()
            },
            app.resolve_acquisition_search_scopes(
                &test_admin_user(),
                &AcquisitionSearchRequest {
                    wanted_kind: WantedKind::Missing,
                    title_id: Some(title.id.clone()),
                    ..Default::default()
                },
            )
            .await
            .expect("resolve the missing scopes"),
        )
        .await
        .expect("plan the missing request");
    let AcquisitionSearchPlan::TitleWalk {
        scope_keys: missing_keys,
        ..
    } = missing_plan
    else {
        panic!("a title-scoped episodic request is a walk");
    };
    assert_eq!(
        missing_keys.len(),
        2,
        "the fixture's two due episodes are the missing set"
    );

    // The fixture has nothing on disk, so nothing is cutoff-unmet: the request
    // resolves to no scopes and the walk must query nothing at all.
    let cutoff_request = AcquisitionSearchRequest {
        wanted_kind: WantedKind::CutoffUpgrade,
        title_id: Some(title.id.clone()),
        ..Default::default()
    };
    let cutoff_scopes = app
        .resolve_acquisition_search_scopes(&test_admin_user(), &cutoff_request)
        .await
        .expect("resolve the cutoff-unmet scopes");
    let cutoff_plan = app
        .acquisition_search_plan(&cutoff_request, cutoff_scopes)
        .await
        .expect("plan the cutoff-unmet request");
    let AcquisitionSearchPlan::TitleWalk {
        scope_keys: cutoff_keys,
        season_number,
        title_id: walk_title_id,
    } = cutoff_plan
    else {
        panic!("a title-scoped episodic request is a walk");
    };
    assert!(
        cutoff_keys.is_disjoint(&missing_keys),
        "an upgrade request must not carry the title's missing scopes: {cutoff_keys:?}"
    );

    crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &walk_title_id,
        season_number,
        Some(&cutoff_keys),
        tokio_util::sync::CancellationToken::new(),
        |_| {},
    )
    .await
    .expect("cutoff-unmet title walk");

    assert!(
        indexer_client.searches.lock().await.is_empty(),
        "the walk must not widen a cutoff-unmet request onto missing scopes: {:?}",
        indexer_client.searches.lock().await
    );

    // Control: the same title under a missing request does walk and query.
    crate::acquisition::workflow::run_interactive_title_acquisition_walk(
        &app,
        &title.id,
        None,
        Some(&missing_keys),
        tokio_util::sync::CancellationToken::new(),
        |_| {},
    )
    .await
    .expect("missing title walk");
    assert!(
        !indexer_client.searches.lock().await.is_empty(),
        "the missing scopes the request did resolve are still searched"
    );
}

/// An unreadable client queue parks a standby release only when the route still
/// has somewhere else to go. A pinned route (an indexer-to-client mapping) names
/// the one client that could hold the release, so the grab must reach the router
/// and let that client answer for itself.
#[tokio::test]
async fn a_pinned_route_grabs_the_standby_release_when_the_queue_cannot_be_read() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions,
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Pinned Route", 2024).await;
    app.services
        .integrations
        .indexer_configs
        .set_download_client_mapping(
            "acquisition-indexer",
            Some("background-search-default-client".to_string()),
        )
        .await
        .expect("pin the indexer to a download client");
    download_client
        .set_queue_error(Some("client queue is unreadable"))
        .await;

    let now = Utc::now();
    let mut standby = pending_movie_release(
        &wanted_id,
        &title,
        "Pinned.Route.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Standby,
    );
    standby.indexer_id = Some("acquisition-indexer".to_string());
    pending_releases
        .insert_pending_release(&standby)
        .await
        .expect("seed standby row");
    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("load wanted scope")
        .expect("wanted scope exists");
    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;
    assert!(
        snapshot.queue_listing_failed(),
        "the fixture must reproduce an unreadable queue"
    );

    assert_eq!(
        crate::acquisition_workflow::try_saved_candidates(
            &app,
            &wanted,
            None,
            None,
            &snapshot,
            &now,
            &crate::domain_events::DomainEventActor::system(),
        )
        .await,
        crate::acquisition_workflow::StandbyRecoveryOutcome::Recovered {
            scope: SubmissionScope::Title
        },
        "a pinned route must reach the download client instead of parking"
    );
    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        ["Pinned.Route.2024.1080p.WEB-DL-GRP"],
        "the pinned client must be asked for the release"
    );
}

/// The unpinned case is unchanged: with no mapping there could be another client
/// already holding the release, so an unreadable queue still parks the row.
#[tokio::test]
async fn an_unpinned_route_keeps_the_standby_release_pending_when_the_queue_cannot_be_read() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        download_submissions,
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Unpinned Route", 2024).await;
    download_client
        .set_queue_error(Some("client queue is unreadable"))
        .await;

    let now = Utc::now();
    let mut standby = pending_movie_release(
        &wanted_id,
        &title,
        "Unpinned.Route.2024.1080p.WEB-DL-GRP",
        PendingReleaseStatus::Standby,
    );
    standby.indexer_id = Some("acquisition-indexer".to_string());
    pending_releases
        .insert_pending_release(&standby)
        .await
        .expect("seed standby row");
    let wanted = wanted_items
        .get_acquisition_scope_state_by_id(&wanted_id)
        .await
        .expect("load wanted scope")
        .expect("wanted scope exists");
    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;

    assert_eq!(
        crate::acquisition_workflow::try_saved_candidates(
            &app,
            &wanted,
            None,
            None,
            &snapshot,
            &now,
            &crate::domain_events::DomainEventActor::system(),
        )
        .await,
        crate::acquisition_workflow::StandbyRecoveryOutcome::Deferred {
            scope: Some(SubmissionScope::Title),
            refused: None,
        },
        "an unreadable queue with no pinned route must keep the release pending"
    );
    assert_eq!(
        pending_releases
            .get_pending_release(&standby.id)
            .await
            .expect("load standby row")
            .expect("standby row exists")
            .status,
        PendingReleaseStatus::Standby,
    );
    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .is_empty(),
        "nothing may be submitted while the queue is unreadable and unpinned"
    );
}

/// A season pack and the episodes it covers usually come from the same group at
/// the same quality, so their scores tie. The tie used to go to whichever
/// proposal the walk built first — always the per-episode ones — and the pack
/// was set aside for covering episodes that had just been claimed. One release
/// that covers the whole season is the better answer at equal worth, which is
/// also what Sonarr does.
#[tokio::test]
async fn a_season_pack_wins_a_tie_against_the_episodes_it_covers() {
    let pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-PACK".to_string();
    let first_episode = "Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-PACK".to_string();
    let second_episode = "Recent.Failed.Season.Pack.S07E24.1080p.WEB-DL-PACK".to_string();
    let indexer_client = Arc::new(TrackingIndexerClient::default().with_season_pack_titles([
        // Episode rows first: without the tie-break they win on insertion order.
        first_episode.clone(),
        second_episode.clone(),
        pack.clone(),
    ]));
    let (app, _title, _indexer_client, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer(indexer_client).await;

    app.run_background_acquisition_cycle_once().await;

    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        submitted.contains(&pack),
        "the pack must win the tie against the episodes it covers: {submitted:?}"
    );
    assert!(
        !submitted.contains(&first_episode) && !submitted.contains(&second_episode),
        "the covered episode proposals must be set aside, not grabbed too: {submitted:?}"
    );
}

/// A scheduled poll that cannot reach an indexer must cost nothing.
///
/// The due check below the gate deliberately answers "poll" when it knows
/// nothing — an empty due set with an empty deferred set is indistinguishable
/// from a scheduler that has not spoken yet — so with no indexer configured at
/// all the cycle used to run on every tick and load the whole catalog for
/// matching before finding it had nowhere to send a grab.
#[tokio::test]
async fn rss_sync_without_enabled_indexers_never_loads_the_catalog() {
    let acquisition_scope_states = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _, repos) = bootstrap_with_acquisition_tracking_and_indexer_and_repos(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        acquisition_scope_states.clone(),
        Arc::new(MockIndexerClient),
    );
    seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &acquisition_scope_states,
        "Indexerless Cadence",
        2024,
    )
    .await;

    repos.indexer_configs.store.lock().await.clear();
    let before = repos
        .titles
        .list_for_matching_calls
        .load(std::sync::atomic::Ordering::Relaxed);

    let report = app
        .run_scheduled_rss_sync()
        .await
        .expect("an indexerless RSS sync should succeed");

    assert_eq!(report.releases_grabbed, 0);
    assert_eq!(
        repos
            .titles
            .list_for_matching_calls
            .load(std::sync::atomic::Ordering::Relaxed),
        before,
        "a tick with no enabled indexer must not load the catalog for matching"
    );
}

/// Same shape one gate further down: an enabled indexer with nowhere to send
/// what it finds is still a cycle whose whole result would be discarded, so the
/// download-client check runs before the catalog load rather than after it.
#[tokio::test]
async fn rss_sync_without_download_clients_never_loads_the_catalog() {
    let acquisition_scope_states = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _, repos) = bootstrap_with_acquisition_tracking_and_indexer_and_repos(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        acquisition_scope_states.clone(),
        Arc::new(MockIndexerClient),
    );
    seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &acquisition_scope_states,
        "Clientless Cadence",
        2024,
    )
    .await;

    repos.download_client_configs.store.lock().await.clear();
    let before = repos
        .titles
        .list_for_matching_calls
        .load(std::sync::atomic::Ordering::Relaxed);

    let report = app
        .run_scheduled_rss_sync()
        .await
        .expect("a clientless RSS sync should succeed");

    assert_eq!(report.releases_grabbed, 0);
    assert_eq!(
        repos
            .titles
            .list_for_matching_calls
            .load(std::sync::atomic::Ordering::Relaxed),
        before,
        "a tick with no enabled download client must not load the catalog for matching"
    );
}

/// The background convergence cycle derives its targets with a catalog-wide
/// anti-join over every monitored episode. With no download client there is
/// nothing it can do with the result, so the gate that discards the whole set
/// runs before the set is built.
#[tokio::test]
async fn background_acquisition_without_download_clients_skips_the_missing_scope_sweep() {
    let acquisition_scope_states = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _, repos) = bootstrap_with_acquisition_tracking_and_indexer_and_repos(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        acquisition_scope_states.clone(),
        Arc::new(MockIndexerClient),
    );
    seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &acquisition_scope_states,
        "Clientless Convergence",
        2024,
    )
    .await;

    // Positive control: with a client configured the cycle does sweep.
    let before = repos
        .media_files
        .missing_scope_sweeps
        .load(std::sync::atomic::Ordering::Relaxed);
    app.run_background_acquisition_cycle_once().await;
    let with_client = repos
        .media_files
        .missing_scope_sweeps
        .load(std::sync::atomic::Ordering::Relaxed);
    assert!(
        with_client > before,
        "a cycle with a download client still derives its targets"
    );

    repos.download_client_configs.store.lock().await.clear();
    let outcome = app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        repos
            .media_files
            .missing_scope_sweeps
            .load(std::sync::atomic::Ordering::Relaxed),
        with_client,
        "a cycle with no download client must not run the catalog-wide sweep"
    );
    assert_eq!(outcome.targets_derived, 0);
    assert_eq!(outcome.titles_walked, 0);
}

/// The walk keeps its target set between cycles. A cycle after which nothing
/// changed reads nothing to obtain it; a change that names a title re-derives
/// that title, not the catalog.
#[tokio::test]
async fn background_acquisition_reuses_its_targets_while_nothing_changes() {
    let acquisition_scope_states = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user, _, repos) = bootstrap_with_acquisition_tracking_and_indexer_and_repos(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        acquisition_scope_states.clone(),
        Arc::new(MockIndexerClient),
    );
    let (title, _) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &acquisition_scope_states,
        "Synthetic Idle Walk",
        2024,
    )
    .await;
    let sweeps = || {
        repos
            .media_files
            .missing_scope_sweeps
            .load(std::sync::atomic::Ordering::Relaxed)
    };

    let first = app.run_background_acquisition_cycle_once().await;
    assert!(first.targets_derived > 0, "the first walk builds the set");
    let built = sweeps();
    assert!(built > 0, "building the set derives it");

    for _ in 0..3 {
        let idle = app.run_background_acquisition_cycle_once().await;
        assert_eq!(idle.targets_derived, first.targets_derived);
    }
    assert_eq!(
        sweeps(),
        built,
        "walks with nothing changed must not derive the target set again"
    );
    let (_, source) = app
        .refresh_acquisition_target_cache()
        .await
        .expect("cached targets");
    assert_eq!(source, "reused");
    assert_eq!(sweeps(), built);

    // Positive control: a change naming the title re-derives that title only.
    app.mark_acquisition_title_changed(&title.id);
    let (_, source) = app
        .refresh_acquisition_target_cache()
        .await
        .expect("patched targets");
    assert_eq!(source, "patched");
    assert_eq!(
        sweeps(),
        built + 1,
        "one title-scoped read for the one title"
    );
}

/// A scheduler tick that decides not to run must leave no durable trace: the
/// acquisition worker wakes far faster than the cadences it serves, and a run
/// row plus three domain events per refused tick recorded the heartbeat rather
/// than the work.
#[tokio::test]
async fn refused_scheduled_ticks_record_no_run_and_no_events() {
    let (app, _) = bootstrap();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let domain_events = Arc::new(MockDomainEventRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let app = app.with_test_overrides(|builder| {
        builder
            .with_job_runs(job_runs.clone())
            .with_domain_events(domain_events.clone())
            .with_pending_releases(pending_releases.clone())
    });

    // Nothing is parked, so the pending-release job has nothing to report on.
    app.run_scheduled_job_now(
        JobKey::PendingReleaseProcessing,
        JobTriggerSource::ScheduledInterval,
    )
    .await
    .expect("an idle pending-release tick is not a failure");

    // No indexer is configured, so the RSS cycle would return before its
    // first read.
    app.run_scheduled_job_now(JobKey::RssSync, JobTriggerSource::ScheduledInterval)
        .await
        .expect("an idle RSS tick is not a failure");

    assert!(
        job_runs.runs.lock().await.is_empty(),
        "a refused tick must not create a job run row"
    );
    assert!(
        domain_events.events.lock().await.is_empty(),
        "a refused tick must not append a domain event"
    );
    let idle_checks = app.runtime.jobs.job_run_tracker.all_idle_checks().await;
    for job_key in [JobKey::PendingReleaseProcessing, JobKey::RssSync] {
        assert!(
            idle_checks.contains_key(&job_key),
            "{} remembers its idle visit",
            job_key.as_str()
        );
    }
}

/// A staged-NZB cache whose age answer the test chooses, counting the prune
/// passes that reach it.
#[derive(Default)]
struct AgedStagedNzbStore {
    has_old_artifacts: bool,
    age_checks: std::sync::atomic::AtomicUsize,
    prunes: std::sync::atomic::AtomicUsize,
}

#[async_trait]
impl StagedNzbStore for AgedStagedNzbStore {
    async fn create_pending_staged_nzb(
        &self,
        _source_url: &str,
        _title_id: Option<&str>,
    ) -> AppResult<crate::PendingStagedNzb> {
        Err(AppError::Repository("not used".to_string()))
    }

    async fn finalize_pending_staged_nzb(
        &self,
        _pending: crate::PendingStagedNzb,
        _raw_size_bytes: u64,
    ) -> AppResult<crate::StagedNzbRef> {
        Err(AppError::Repository("not used".to_string()))
    }

    async fn delete_staged_nzb(&self, _: &crate::StagedNzbRef) -> AppResult<bool> {
        Ok(false)
    }

    async fn prune_staged_nzbs_older_than(
        &self,
        _older_than: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u32> {
        self.prunes
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(u32::from(self.has_old_artifacts))
    }

    async fn has_staged_nzbs_older_than(
        &self,
        _older_than: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        self.age_checks
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self.has_old_artifacts)
    }

    fn mark_artifact_active(&self, _path: &std::path::Path) -> AppResult<()> {
        Ok(())
    }

    fn mark_artifact_inactive(&self, _path: &std::path::Path) -> AppResult<()> {
        Ok(())
    }
}

/// The Prowlarr sync, list sync and staged-NZB prune ticks follow the RSS
/// gate: with no Prowlarr parent, no due list and no old cache artifact the
/// scheduler writes no run row and no event, and only remembers the visit in
/// memory so the jobs view can say it found nothing to do.
#[tokio::test]
async fn idle_prowlarr_list_and_staged_nzb_ticks_write_nothing() {
    let (app, _) = bootstrap();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let domain_events = Arc::new(MockDomainEventRepo::default());
    let staged = Arc::new(AgedStagedNzbStore::default());
    let app = app.with_test_overrides(|builder| {
        builder
            .with_job_runs(job_runs.clone())
            .with_domain_events(domain_events.clone())
            .with_staged_nzb_store(staged.clone())
    });

    for job_key in [
        JobKey::ProwlarrSync,
        JobKey::ListSync,
        JobKey::StagedNzbPrune,
    ] {
        app.run_scheduled_job_now(job_key, JobTriggerSource::ScheduledInterval)
            .await
            .expect("an idle tick is not a failure");
    }

    assert!(
        job_runs.runs.lock().await.is_empty(),
        "an idle tick must not create a job run row"
    );
    assert!(
        domain_events.events.lock().await.is_empty(),
        "an idle tick must not append a domain event"
    );
    assert_eq!(
        staged.age_checks.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the gate asks the cache once"
    );
    assert_eq!(
        staged.prunes.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "an idle tick never reaches the prune pass"
    );
    let idle_checks = app.runtime.jobs.job_run_tracker.all_idle_checks().await;
    for job_key in [
        JobKey::ProwlarrSync,
        JobKey::ListSync,
        JobKey::StagedNzbPrune,
    ] {
        assert!(
            idle_checks.contains_key(&job_key),
            "{} remembers its idle visit",
            job_key.as_str()
        );
    }
}

/// The gate is about work: an old cache artifact, or a user asking, runs the
/// prune and records it exactly as before.
#[tokio::test]
async fn staged_nzb_prune_with_old_artifacts_or_manual_trigger_is_recorded() {
    let (app, _) = bootstrap();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let staged = Arc::new(AgedStagedNzbStore {
        has_old_artifacts: true,
        ..Default::default()
    });
    let app = app.with_test_overrides(|builder| {
        builder
            .with_job_runs(job_runs.clone())
            .with_staged_nzb_store(staged.clone())
    });
    app.run_scheduled_job_now(JobKey::StagedNzbPrune, JobTriggerSource::ScheduledInterval)
        .await
        .expect("a tick with old artifacts should run");

    let (idle_app, _) = bootstrap();
    let idle_runs = Arc::new(RecordingJobRunRepo::default());
    let idle_staged = Arc::new(AgedStagedNzbStore::default());
    let idle_app = idle_app.with_test_overrides(|builder| {
        builder
            .with_job_runs(idle_runs.clone())
            .with_staged_nzb_store(idle_staged.clone())
    });
    idle_app
        .run_scheduled_job_now(JobKey::StagedNzbPrune, JobTriggerSource::Manual)
        .await
        .expect("a manual prune should run");

    for (runs, store) in [(&job_runs, &staged), (&idle_runs, &idle_staged)] {
        let runs = runs.runs.lock().await;
        assert_eq!(runs.len(), 1, "the run is recorded");
        assert_eq!(runs[0].job_key, JobKey::StagedNzbPrune);
        drop(runs);
        assert_eq!(
            store.prunes.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "the prune pass runs once"
        );
    }
    assert!(
        idle_app
            .runtime
            .jobs
            .job_run_tracker
            .all_idle_checks()
            .await
            .is_empty(),
        "a manual run is not an idle visit"
    );
}

/// A release an indexer observed is re-evaluated by the RSS cycle, so one
/// waiting out its delay is not work for the pending-release job.
#[tokio::test]
async fn a_parked_indexer_release_leaves_the_pending_release_tick_idle() {
    let (app, _) = bootstrap();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let domain_events = Arc::new(MockDomainEventRepo::default());
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let mut parked = series_pack_anchor_standby(
        &make_due_hydration_title("title-parked", MediaFacet::Series, 1),
        "wanted-parked",
        "Parked Release 1080p",
    );
    parked.status = PendingReleaseStatus::Waiting;
    pending_releases.store.lock().await.push(parked);
    let app = app.with_test_overrides(|builder| {
        builder
            .with_job_runs(job_runs.clone())
            .with_domain_events(domain_events.clone())
            .with_pending_releases(pending_releases.clone())
    });

    app.run_scheduled_job_now(
        JobKey::PendingReleaseProcessing,
        JobTriggerSource::ScheduledInterval,
    )
    .await
    .expect("an idle pending-release tick is not a failure");

    assert!(job_runs.runs.lock().await.is_empty());
    assert!(domain_events.events.lock().await.is_empty());
    assert_eq!(
        app.next_parked_announcement_check(Utc::now())
            .await
            .expect("next check"),
        None,
        "and the job is not scheduled for it"
    );
}

/// A parked announcement arms the job for when its delay ends. Looking at it
/// before then writes no run; the pass that submits it is recorded, start
/// event first.
#[tokio::test]
async fn a_parked_announcement_schedules_the_job_and_records_only_its_submission() {
    let pending = Arc::new(TrackingPendingReleaseRepo::default());
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        submissions.clone(),
        pending.clone(),
        wanted.clone(),
        Arc::new(MockIndexerClient),
    );
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let domain_events = Arc::new(MockDomainEventRepo::default());
    let app = app.with_test_overrides(|builder| {
        builder
            .with_job_runs(job_runs.clone())
            .with_domain_events(domain_events.clone())
    });
    add_rss_target_movie(&app, &user, &wanted, "Convergent Skyline").await;
    let hold = |minutes: u32| {
        serde_json::json!([{
            "id": "external-delay",
            "name": "Hold announcements",
            "usenet_delay_minutes": minutes,
        }])
    };
    replace_delay_profiles(&app, hold(120)).await.unwrap();
    let mut input = external_test_input();
    input.name = "Convergent.Skyline.2024.720p.WEB-DL-GRP".into();
    input.published_at = Some(Utc::now());
    let held = app
        .submit_external_release(&user, input, &[])
        .await
        .unwrap();
    assert_eq!(held.status, crate::ExternalReleaseStatus::Held, "{held:?}");

    // Parking it left a signal for the scheduler.
    tokio::time::timeout(
        std::time::Duration::from_secs(30),
        app.runtime.acquisition.parked_announcement_wake.notified(),
    )
    .await
    .expect("parking an announcement rings the scheduler");

    let delay_until =
        chrono::DateTime::parse_from_rfc3339(&pending.store.lock().await[0].delay_until)
            .unwrap()
            .with_timezone(&Utc);
    let recheck =
        chrono::Duration::from_std(crate::acquisition::rss::external::PARKED_ANNOUNCEMENT_RECHECK)
            .unwrap();
    let far_from_due = delay_until - chrono::Duration::hours(1);
    assert_eq!(
        app.next_parked_announcement_check(far_from_due)
            .await
            .unwrap(),
        Some(far_from_due + recheck),
        "a long delay is still looked at within the recheck bound"
    );
    let nearly_due = delay_until - chrono::Duration::minutes(1);
    assert_eq!(
        app.next_parked_announcement_check(nearly_due)
            .await
            .unwrap(),
        Some(delay_until),
        "a delay about to end is looked at when it does"
    );
    let overdue = delay_until + chrono::Duration::minutes(1);
    assert_eq!(
        app.next_parked_announcement_check(overdue).await.unwrap(),
        Some(overdue + recheck),
        "one something else holds back does not spin"
    );

    let job_events = |events: &[DomainEvent]| {
        events
            .iter()
            .filter(|event| {
                matches!(
                    event.payload,
                    DomainEventPayload::JobRunStarted(_) | DomainEventPayload::JobRunCompleted(_)
                )
            })
            .map(|event| matches!(event.payload, DomainEventPayload::JobRunStarted(_)))
            .collect::<Vec<_>>()
    };
    let tick = || {
        app.run_scheduled_job_now(
            JobKey::PendingReleaseProcessing,
            JobTriggerSource::ScheduledInterval,
        )
    };
    tick().await.expect("a tick over a held release");
    assert!(
        job_runs.runs.lock().await.is_empty(),
        "nothing was submitted, so nothing is recorded"
    );
    assert!(job_events(&domain_events.events.lock().await).is_empty());

    replace_delay_profiles(&app, serde_json::json!([]))
        .await
        .unwrap();
    tick().await.expect("a tick that submits");
    assert_eq!(submissions.store.lock().await.len(), 1);
    let runs = job_runs.runs.lock().await;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].job_key, JobKey::PendingReleaseProcessing);
    assert_eq!(
        job_events(&domain_events.events.lock().await),
        vec![true, false],
        "started, then completed"
    );
}

/// Every search subject used to buy its own client snapshot: on the 12k-title
/// load test that was a queue listing plus a 100-slot history page about a
/// hundred times a minute, all describing a queue that had not moved between
/// two seasons of the same show. One build now answers the whole cycle.
#[tokio::test]
async fn a_cycle_builds_one_download_client_snapshot_and_reuses_it() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, _user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        Arc::new(TrackingAcquisitionScopeStateRepo::default()),
    );
    download_client.queue_items.lock().await.push({
        let mut item = queue_history_fixture_item("held-job", DownloadQueueState::Downloading, 0);
        item.title_name = "Snapshot Reuse Fixture".to_string();
        item
    });

    let first = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;
    let second = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;

    assert_eq!(
        *download_client.queue_calls.lock().await,
        1,
        "the second subject must reuse the first subject's snapshot"
    );
    assert!(
        first.is_active("Snapshot Reuse Fixture") && second.is_active("Snapshot Reuse Fixture"),
        "the reused snapshot must answer the double-submit guard exactly as the built one did"
    );
}

/// The reuse is only safe because a grab retires it. A cached snapshot that
/// outlived the submission this process just made would report a claimed scope
/// as free, which is the double-submit the guard exists to prevent.
#[tokio::test]
async fn a_grab_retires_the_cached_download_client_snapshot() {
    let release_title = "Paperman.2012.720p.WEB-DL.AV1.AAC2.0-NTb";
    let download_client = Arc::new(StubDownloadClient::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        Arc::new(FixedReleaseIndexerClient::new(release_title)),
    );
    let title = seed_monitored_movie_for_cycle(&app, &user, &wanted_items, "Paperman", 2012).await;

    // Taken before the grab, and still inside the 30 s reuse window when the
    // assertions below run.
    let before = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;
    assert!(
        !before.is_active(&title.name),
        "nothing is holding the scope yet"
    );
    let reads_before = *download_client.queue_calls.lock().await;

    app.run_background_acquisition_cycle_once().await;
    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .as_slice(),
        &[release_title.to_string()],
        "the fixture must reproduce a grab"
    );

    let after = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;
    assert!(
        *download_client.queue_calls.lock().await > reads_before,
        "the grab must force the next subject to re-read the clients"
    );
    assert!(
        after.is_active(&title.name),
        "the snapshot after a grab must see the claim the grab created"
    );
}

/// A feed that offers the same unusable release every cycle used to write an
/// `acquisition_candidate_rejected` row every cycle — 80 a minute on the load
/// test, all of them the same catalogue refused for the same reason. The
/// refusal is a fact the first time; a repeat of it is not.
#[tokio::test]
async fn a_repeated_rejection_is_recorded_once() {
    let release_title = "Some.Other.Show.S01E01.1080p.WEB-DL-GRP";
    let download_client = Arc::new(StubDownloadClient::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        Arc::new(FixedReleaseIndexerClient::new(release_title)),
    );
    let title =
        seed_monitored_movie_for_cycle(&app, &user, &wanted_items, "Rejection Repeat", 2024).await;

    app.run_background_acquisition_cycle_once().await;
    let after_first = rejected_candidate_events(&app, &title.id).await;
    assert_eq!(
        after_first.len(),
        1,
        "the first refusal of a candidate is the fact worth recording"
    );
    let decisions_after_first = wanted_items.release_decisions.lock().await.clone();
    assert_eq!(decisions_after_first.len(), 1);

    reopen_scope_for_another_search(&wanted_items).await;
    app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        rejected_candidate_events(&app, &title.id).await.len(),
        1,
        "the same verdict about the same release must not be recorded again"
    );
    let decisions_after_second = wanted_items.release_decisions.lock().await.clone();
    assert_eq!(
        decisions_after_second.len(),
        1,
        "the event and the decision ledger must agree on what counts as one outcome"
    );
    assert_eq!(
        decisions_after_second[0].id, decisions_after_first[0].id,
        "the repeat aged the existing decision row forward"
    );
}

/// The identity the ledger dedupes on includes the verdict, so a scope that
/// changes its mind about a release says so — the suppression is of repetition,
/// not of news.
#[tokio::test]
async fn a_changed_verdict_about_the_same_release_is_recorded_again() {
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let decision = |id: &str, code: &str| ReleaseDecision {
        id: id.to_string(),
        wanted_item_id: "wanted-1".to_string(),
        title_id: "title-1".to_string(),
        release_title: "Verdict.Change.2024.1080p.WEB-DL-GRP".to_string(),
        release_url: Some("https://example.invalid/verdict.nzb".to_string()),
        release_size_bytes: Some(1_024),
        decision_code: code.to_string(),
        candidate_score: 10,
        current_score: None,
        score_delta: None,
        explanation_json: None,
        created_at: Utc::now().to_rfc3339(),
    };

    let first = wanted_items
        .insert_release_decision(&decision("decision-1", "title_mismatch"))
        .await
        .expect("record the first verdict");
    let repeat = wanted_items
        .insert_release_decision(&decision("decision-2", "title_mismatch"))
        .await
        .expect("record the same verdict again");
    let changed = wanted_items
        .insert_release_decision(&decision("decision-3", "upgrade_rejected"))
        .await
        .expect("record a changed verdict");

    assert_eq!(first, "decision-1");
    assert_eq!(
        repeat, "decision-1",
        "a repeat must age the row it already has"
    );
    assert_eq!(
        changed, "decision-3",
        "a changed verdict is a new row, and therefore new signal"
    );
    assert!(
        crate::acquisition_workflow::ReleaseDecisionOutcome::of("decision-1", Some(&first))
            .is_new_signal()
    );
    assert!(
        !crate::acquisition_workflow::ReleaseDecisionOutcome::of("decision-2", Some(&repeat))
            .is_new_signal()
    );
    assert!(
        crate::acquisition_workflow::ReleaseDecisionOutcome::of("decision-3", Some(&changed))
            .is_new_signal()
    );
    assert!(
        crate::acquisition_workflow::ReleaseDecisionOutcome::of("decision-4", None).is_new_signal(),
        "a ledger that could not answer keeps the pre-dedupe behaviour"
    );
}

async fn rejected_candidate_events(app: &AppUseCase, title_id: &str) -> Vec<DomainEvent> {
    app.services
        .events
        .domain_events
        .list(&DomainEventFilter {
            event_types: Some(vec![DomainEventType::AcquisitionCandidateRejected]),
            title_id: Some(title_id.to_string()),
            facet: None,
            stream_id: None,
            media_request_ids: None,
            after_sequence: Some(0),
            before_sequence: None,
            limit: 100,
        })
        .await
        .expect("rejected candidate events should load")
}

/// Put every seeded scope back where a second cycle will search it again,
/// which is what an idle instance does every cadence.
async fn reopen_scope_for_another_search(wanted_items: &Arc<TrackingAcquisitionScopeStateRepo>) {
    let scopes = wanted_items
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery::default())
        .await
        .expect("list seeded scopes");
    for mut scope in scopes {
        scope.last_search_at = Some((Utc::now() - chrono::Duration::days(1)).to_rfc3339());
        wanted_items
            .upsert_acquisition_scope_state(&scope)
            .await
            .expect("reopen scope");
    }
}

async fn seed_monitored_movie_for_cycle(
    app: &AppUseCase,
    user: &User,
    wanted_items: &Arc<TrackingAcquisitionScopeStateRepo>,
    name: &str,
    year: i32,
) -> Title {
    let title = app
        .add_title(
            user,
            NewTitle {
                name: name.to_string(),
                sort_title: Some(name.to_string()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(year),
                content_status: Some("Released".to_string()),
                min_availability: Some("announced".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("create the monitored movie");
    wanted_items
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: title.slug.clone(),
            title_facet: Some(MediaFacet::Movie.as_str().to_string()),
            library_id: Some(title.library_id.clone()),
            library_name: Some("Movies".to_string()),
            library_slug: Some("movies".to_string()),
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .await
        .expect("seed the wanted scope");
    title
}

// ── Saved results against a pack already downloading ────────────────────────

/// Grab the first of `season_pack_titles` through the real season-pack lane,
/// then leave it downloading: tracked `Downloading` and listed by the client
/// under its release name. Any further season-pack titles the indexer answered with are saved as
/// standby by that same grab.
async fn season_pack_downloading_fixture(
    season_pack_titles: Vec<String>,
) -> (AppUseCase, Title, Arc<StubDownloadClient>) {
    season_pack_downloading_fixture_with_pending_releases(
        season_pack_titles,
        Arc::new(TrackingPendingReleaseRepo::default()),
    )
    .await
}

/// The same fixture over a saved-result repository the caller keeps, to read
/// back the status writes a walk makes.
async fn season_pack_downloading_fixture_with_pending_releases(
    season_pack_titles: Vec<String>,
    pending_releases: Arc<TrackingPendingReleaseRepo>,
) -> (AppUseCase, Title, Arc<StubDownloadClient>) {
    let queued_pack = season_pack_titles[0].clone();
    let indexer_client =
        Arc::new(TrackingIndexerClient::default().with_season_pack_titles(season_pack_titles));
    let (app, title, _indexer_client, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer_and_scope_states(
            indexer_client,
            Arc::new(TrackingAcquisitionScopeStateRepo::default()),
            pending_releases,
        )
        .await;

    app.run_background_acquisition_cycle_once().await;
    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec![queued_pack.clone()],
        "fixture precondition: the season-pack lane grabbed the first pack"
    );

    set_queued_pack_state(
        &app,
        &title,
        &download_client,
        &queued_pack,
        DownloadQueueState::Downloading,
        TrackedDownloadState::Downloading,
    )
    .await;

    (app, title, download_client)
}

/// Put the one pack submission in `client_state` as the client lists it and
/// `tracked_state` as the download tracker records it.
async fn set_queued_pack_state(
    app: &AppUseCase,
    title: &Title,
    download_client: &StubDownloadClient,
    queued_pack: &str,
    client_state: DownloadQueueState,
    tracked_state: TrackedDownloadState,
) {
    let submissions = app
        .services
        .workflow
        .download_submissions
        .list_for_title(&title.id)
        .await
        .expect("list pack submissions");
    assert_eq!(submissions.len(), 1, "one pack submission recorded");
    app.services
        .workflow
        .download_submissions
        .update_tracked_state(
            &ClientJobLocator::from_submission(&submissions[0]),
            tracked_state.as_str(),
        )
        .await
        .expect("track the pack");
    for queue_item in download_client.queue_items.lock().await.iter_mut() {
        queue_item.state = client_state;
        queue_item.title_name = queued_pack.to_string();
    }
    // The submission guard's in-process caches of the client and of the grab it
    // just accepted age out after seconds; drop them rather than wait, so the
    // next submission reads the client state set above.
    app.runtime
        .acquisition
        .download_submission_guards
        .forget_settled_download(&title.id);
}

/// Save `release_title` as a standby row against the season's first episode
/// scope, the way a season-pack grab keys its runner-ups.
async fn save_season_standby(
    app: &AppUseCase,
    title: &Title,
    release_title: &str,
    stored_score: i32,
) -> String {
    let anchor = season_scope_states(app, title, "7")
        .await
        .into_iter()
        .next()
        .expect("season scope exists");
    let mut standby = pending_movie_release(
        &anchor.id,
        title,
        release_title,
        PendingReleaseStatus::Standby,
    );
    standby.release_size_bytes = None;
    standby.release_score = stored_score;
    app.services
        .workflow
        .pending_releases
        .insert_pending_release(&standby)
        .await
        .expect("seed standby pack");
    standby.id
}

async fn season_scope_states(
    app: &AppUseCase,
    title: &Title,
    season: &str,
) -> Vec<AcquisitionScopeState> {
    let mut states = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids(std::slice::from_ref(&title.id))
        .await
        .expect("list scope states")
        .into_iter()
        .filter(|state| state.season_number.as_deref() == Some(season))
        .collect::<Vec<_>>();
    states.sort_by(|left, right| left.id.cmp(&right.id));
    states
}

/// Walk every scope of `season` exactly as the acquisition cycle does, against
/// one fresh client snapshot.
async fn walk_season_saved_results(
    app: &AppUseCase,
    title: &Title,
    season: &str,
) -> Vec<crate::acquisition_workflow::StandbyRecoveryOutcome> {
    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(app).await;
    let mut outcomes = Vec::new();
    for state in season_scope_states(app, title, season).await {
        outcomes.push(
            crate::acquisition_workflow::try_saved_candidates(
                app,
                &state,
                None,
                None,
                &snapshot,
                &Utc::now(),
                &crate::domain_events::DomainEventActor::system(),
            )
            .await,
        );
    }
    outcomes
}

async fn pending_status(app: &AppUseCase, pending_id: &str) -> PendingReleaseStatus {
    app.services
        .workflow
        .pending_releases
        .get_pending_release(pending_id)
        .await
        .expect("load standby")
        .expect("standby exists")
        .status
}

/// A season pack is downloading and the same grab saved an equal-rank pack
/// from another group as its runner-up. Walking the saved results must neither
/// submit that second pack nor burn it: it is the corpus the next failure of
/// the downloading pack walks.
#[tokio::test]
async fn saved_equal_pack_is_kept_standby_while_an_equal_pack_downloads() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let standby_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupB".to_string();
    let (app, title, download_client) =
        season_pack_downloading_fixture(vec![queued_pack.clone(), standby_pack.clone()]).await;
    let standby = app
        .services
        .workflow
        .pending_releases
        .list_all_standby_pending_releases()
        .await
        .expect("list standby");
    assert_eq!(standby.len(), 1, "the grab saved its runner-up pack");
    assert_eq!(standby[0].release_title, standby_pack);
    let standby_id = standby[0].id.clone();

    let outcomes = walk_season_saved_results(&app, &title, "7").await;

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec![queued_pack],
        "an equal pack must not be fetched beside the one downloading: {outcomes:?}"
    );
    assert_eq!(
        pending_status(&app, &standby_id).await,
        PendingReleaseStatus::Standby,
        "the runner-up must survive for the downloading pack's failure: {outcomes:?}"
    );
    assert!(
        outcomes.iter().all(|outcome| matches!(
            outcome,
            crate::acquisition_workflow::StandbyRecoveryOutcome::Active { .. }
        )),
        "the downloading pack covers every scope of the season: {outcomes:?}"
    );
}

/// Once the client has finished the pack and it waits for import, the client
/// queue no longer holds the scope; the queued comparison is the only guard
/// left, and an equal pack must still not be fetched beside it.
#[tokio::test]
async fn saved_equal_pack_is_kept_standby_while_an_equal_pack_awaits_import() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let standby_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupB".to_string();
    let (app, title, download_client) =
        season_pack_downloading_fixture(vec![queued_pack.clone(), standby_pack.clone()]).await;
    set_queued_pack_state(
        &app,
        &title,
        &download_client,
        &queued_pack,
        DownloadQueueState::Completed,
        TrackedDownloadState::ImportPending,
    )
    .await;
    let standby = app
        .services
        .workflow
        .pending_releases
        .list_all_standby_pending_releases()
        .await
        .expect("list standby");
    assert_eq!(standby.len(), 1, "the grab saved its runner-up pack");
    let standby_id = standby[0].id.clone();

    let outcomes = walk_season_saved_results(&app, &title, "7").await;

    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec![queued_pack],
        "an equal pack must not be fetched beside one awaiting import: {outcomes:?}"
    );
    assert_eq!(
        pending_status(&app, &standby_id).await,
        PendingReleaseStatus::Standby,
        "the runner-up must survive for the queued pack's failure: {outcomes:?}"
    );
}

#[tokio::test]
async fn saved_pack_one_tier_above_the_downloading_pack_is_grabbed() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.720p.WEB-DL-GroupA".to_string();
    let better_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupB".to_string();
    let (app, title, download_client) =
        season_pack_downloading_fixture(vec![queued_pack.clone()]).await;
    let standby_id = save_season_standby(&app, &title, &better_pack, 1_000).await;
    assert_upgrade_waits_for_the_client_queue_then_grabs(
        &app,
        &title,
        &download_client,
        &queued_pack,
        &better_pack,
        &standby_id,
    )
    .await;
}

/// A strict upgrade wins the queued comparison, but while the queued pack still
/// sits in the client queue submission would refuse it, so admission refuses it
/// first: the walk reports the scope covered, never deferred, and submits
/// nothing. Once that pack has left the queue and only awaits import, the
/// upgrade is grabbed.
async fn assert_upgrade_waits_for_the_client_queue_then_grabs(
    app: &AppUseCase,
    title: &Title,
    download_client: &StubDownloadClient,
    queued_pack: &str,
    upgrade_pack: &str,
    standby_id: &str,
) {
    for _ in 0..2 {
        let outcomes = walk_season_saved_results(app, title, "7").await;
        assert!(
            outcomes.iter().all(|outcome| matches!(
                outcome,
                crate::acquisition_workflow::StandbyRecoveryOutcome::Active { .. }
            )),
            "the live pack covers the season; the upgrade waits without a deferral: {outcomes:?}"
        );
        assert_eq!(
            download_client
                .submitted_release_titles
                .lock()
                .await
                .clone(),
            vec![queued_pack.to_string()],
            "nothing is submitted beside the live pack: {outcomes:?}"
        );
        assert_eq!(
            pending_status(app, standby_id).await,
            PendingReleaseStatus::Standby
        );
    }

    set_queued_pack_state(
        app,
        title,
        download_client,
        queued_pack,
        DownloadQueueState::Completed,
        TrackedDownloadState::ImportPending,
    )
    .await;
    let outcomes = walk_season_saved_results(app, title, "7").await;

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .iter()
            .any(|submitted| submitted == upgrade_pack),
        "a strict upgrade over the queued pack is grabbed: {outcomes:?}"
    );
    assert_eq!(
        pending_status(app, standby_id).await,
        PendingReleaseStatus::Grabbed
    );
}

#[tokio::test]
async fn expired_pending_ranking_prefers_revision_of_queued_group() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let (app, title, _) = season_pack_downloading_fixture(vec![queued_pack]).await;
    let wanted = season_scope_states(&app, &title, "7").await.remove(0);
    let mut unrelated = pending_movie_release(
        &wanted.id,
        &title,
        "Recent.Failed.Season.Pack.S07.PROPER.1080p.WEB-DL-GroupB",
        PendingReleaseStatus::Waiting,
    );
    unrelated.id = "a-unrelated-group".into();
    unrelated.release_size_bytes = None;
    let mut revision = unrelated.clone();
    revision.id = "b-queued-group-revision".into();
    revision.release_title = "Recent.Failed.Season.Pack.S07.PROPER.1080p.WEB-DL-GroupA".into();
    let mut releases = vec![unrelated, revision];
    app.order_expired_releases_by_rank(&wanted, &mut releases, Utc::now())
        .await;
    assert_eq!(releases[0].id, "b-queued-group-revision");
}

/// Parked releases are tried in the same order a search would rank them, so a
/// release in the preferred audio language goes ahead of one that is not,
/// whatever their ids or scores say.
#[tokio::test]
async fn expired_pending_ranking_prefers_the_preferred_audio_language() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let (mut app, title, _) = season_pack_downloading_fixture(vec![queued_pack]).await;
    // The language steps are opt-in: the profile chooses an order that
    // compares the preferred language after the tier and revision.
    let mut profile = crate::builtin_default_quality_profile();
    profile.criteria.set_decision_pipeline(
        crate::DecisionPipeline::try_from_gates([
            crate::DecisionGate::QualityTier,
            crate::DecisionGate::Revision,
            crate::DecisionGate::PreferredLanguage,
            crate::DecisionGate::OptionalLanguages,
        ])
        .unwrap(),
    );
    let profiles = Arc::new(StoredQualityProfileRepo::default());
    profiles.set_profiles(vec![profile.clone()]).await;
    app.services.config.quality_profiles = profiles;
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            None,
            serde_json::to_string(&profile.id).unwrap(),
            "test",
            None,
        )
        .await
        .expect("select the language-order profile");
    for scope in ["series", title.library_id.as_str()] {
        app.services
            .config
            .settings
            .upsert_setting_json(
                SETTINGS_SCOPE_SYSTEM,
                crate::PREFERRED_AUDIO_LANGUAGES_KEY,
                Some(scope.to_string()),
                "[\"de\"]".to_string(),
                "test",
                None,
            )
            .await
            .expect("seed preferred audio languages");
    }
    let wanted = season_scope_states(&app, &title, "7").await.remove(0);
    let mut unmarked = pending_movie_release(
        &wanted.id,
        &title,
        "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupB",
        PendingReleaseStatus::Waiting,
    );
    unmarked.id = "a-unmarked-audio".into();
    unmarked.release_size_bytes = None;
    let mut german = unmarked.clone();
    german.id = "b-german-audio".into();
    german.release_title = "Recent.Failed.Season.Pack.S07.GERMAN.1080p.WEB-DL-GroupC".into();
    let mut releases = vec![unmarked, german];
    app.order_expired_releases_by_rank(&wanted, &mut releases, Utc::now())
        .await;
    assert_eq!(releases[0].id, "b-german-audio");
}

#[tokio::test]
async fn saved_proper_of_the_downloading_pack_is_grabbed() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let proper_pack = "Recent.Failed.Season.Pack.S07.PROPER.1080p.WEB-DL-GroupA".to_string();
    let (app, title, download_client) =
        season_pack_downloading_fixture(vec![queued_pack.clone()]).await;
    let standby_id = save_season_standby(&app, &title, &proper_pack, 1_000).await;
    assert_upgrade_waits_for_the_client_queue_then_grabs(
        &app,
        &title,
        &download_client,
        &queued_pack,
        &proper_pack,
        &standby_id,
    )
    .await;
}

/// A single episode of the season is still downloading and a better season
/// pack is saved. Submission refuses the pack while that job overlaps it, even
/// though the pack would also fill the other, missing episode; admission
/// refuses it first, so the walk neither submits nor defers it and writes no
/// status. Once the episode job leaves the client's working queue, the pack is
/// grabbed.
#[tokio::test]
async fn a_saved_pack_waits_while_an_episode_it_covers_is_downloading() {
    let live_episode = "Recent.Failed.Season.Pack.S07E23.720p.WEB-DL-GroupA";
    let better_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupB";
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let (app, title, _indexer, download_client) =
        seed_recent_failed_season_pack_fixture_with_indexer_and_scope_states(
            Arc::new(TrackingIndexerClient::default()),
            Arc::new(TrackingAcquisitionScopeStateRepo::default()),
            pending_releases.clone(),
        )
        .await;
    let episode_id = season_scope_states(&app, &title, "7")
        .await
        .into_iter()
        .next()
        .and_then(|state| state.episode_id)
        .expect("season seven has an episode scope");
    let submission = DownloadSubmission {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        title_id: title.id.clone(),
        purpose: crate::DownloadSubmissionPurpose::Standard,
        facet: "anime".to_string(),
        download_client_id: Some("primary".to_string()),
        download_client_type: "nzbget".to_string(),
        download_client_item_id: "season-seven-episode-live".to_string(),
        source_hint: None,
        source_provider_id: None,
        source_provider_name: None,
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some(live_episode.to_string()),
        info_hash: None,
        release_size_bytes: None,
        request_signature: None,
        scope: SubmissionScope::Episode {
            episode_id: episode_id.clone(),
        },
        release_listing_json: None,
        profile_slot: scryer_domain::ProfileSlot::main(),
    };
    let identity = ClientJobLocator::from_submission(&submission);
    app.services
        .workflow
        .download_submissions
        .record_submission(submission)
        .await
        .expect("record the live episode submission");
    *download_client.queue_items.lock().await = vec![DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        id: "season-seven-episode-live".to_string(),
        title_id: Some(title.id.clone()),
        episode_id: Some(episode_id),
        title_name: live_episode.to_string(),
        facet: Some("anime".to_string()),
        category: None,
        client_id: "primary".to_string(),
        client_name: "Primary".to_string(),
        client_type: "nzbget".to_string(),
        state: DownloadQueueState::Downloading,
        progress_percent: 10,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: None,
        downloaded_bytes: None,
        remaining_seconds: None,
        queued_at: None,
        last_updated_at: None,
        attention_required: false,
        attention_reason_code: None,
        attention_reason: None,
        download_client_item_id: "season-seven-episode-live".to_string(),
        download_id: None,
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        source_provider: None,
        is_scryer_origin: true,
        tracked_state: None,
        tracked_status: None,
        tracked_status_messages: Vec::new(),
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    }];
    let standby_id = save_season_standby(&app, &title, better_pack, 1_000).await;
    pending_releases.reset_status_writes();

    for _ in 0..2 {
        let outcomes = walk_season_saved_results(&app, &title, "7").await;
        assert!(
            !outcomes.iter().any(|outcome| matches!(
                outcome,
                crate::acquisition_workflow::StandbyRecoveryOutcome::Deferred { .. }
            )),
            "admission must refuse what submission would refuse: {outcomes:?}"
        );
        assert!(
            download_client
                .submitted_release_titles
                .lock()
                .await
                .is_empty(),
            "nothing is submitted beside the live episode: {outcomes:?}"
        );
        assert!(
            pending_releases.status_writes().is_empty(),
            "a pass that changes nothing writes nothing: {:?}",
            pending_releases.status_writes()
        );
        assert_eq!(
            pending_status(&app, &standby_id).await,
            PendingReleaseStatus::Standby
        );
    }

    // The episode finishes and waits for import: it no longer blocks
    // submission, so the pack is admitted and grabbed.
    app.services
        .workflow
        .download_submissions
        .update_tracked_state(&identity, TrackedDownloadState::ImportPending.as_str())
        .await
        .expect("track the finished episode");
    for item in download_client.queue_items.lock().await.iter_mut() {
        item.state = DownloadQueueState::Completed;
    }
    app.runtime
        .acquisition
        .download_submission_guards
        .forget_settled_download(&title.id);
    let outcomes = walk_season_saved_results(&app, &title, "7").await;
    assert_eq!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .clone(),
        vec![better_pack.to_string()],
        "{outcomes:?}"
    );
    assert_eq!(
        pending_status(&app, &standby_id).await,
        PendingReleaseStatus::Grabbed
    );
}

/// Add a monitored season eight (two wanted episodes) to the season-pack
/// fixture's title and return its scope state ids.
async fn seed_season_eight_scopes(app: &AppUseCase, title: &Title) -> Vec<String> {
    let season_eight = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "8".to_string(),
            label: Some("Season 8".to_string()),
            ordered_path: None,
            narrative_order: Some("8".to_string()),
            first_episode_number: Some("25".to_string()),
            last_episode_number: Some("26".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season eight");
    let mut season_eight_state_ids = Vec::new();
    for (episode_number, label) in [("25", "S08E25"), ("26", "S08E26")] {
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season_eight.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(episode_number.to_string()),
                season_number: Some("8".to_string()),
                episode_label: Some(label.to_string()),
                title: Some(label.to_string()),
                air_date: Some("2024-02-01".to_string()),
                duration_seconds: Some(1_440),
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
            })
            .await
            .expect("create season eight episode");
        let state_id = Id::new().0;
        app.services
            .workflow
            .acquisition_scope_states
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: state_id.clone(),
                title_id: title.id.clone(),
                title_name: Some(title.name.clone()),
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: Some(episode.id.clone()),
                collection_id: None,
                series_movie_link_id: None,
                season_number: Some("8".to_string()),
                episode_number: None,
                media_type: "episode".to_string(),
                last_search_at: None,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: None,
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed season eight scope");
        season_eight_state_ids.push(state_id);
    }
    season_eight_state_ids
}

#[tokio::test]
async fn a_pack_downloading_for_another_season_does_not_block_a_saved_pack() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let other_season_pack = "Recent.Failed.Season.Pack.S08.1080p.WEB-DL-GroupB".to_string();
    let (app, title, download_client) =
        season_pack_downloading_fixture(vec![queued_pack.clone()]).await;

    let season_eight_state_ids = seed_season_eight_scopes(&app, &title).await;
    let mut standby = pending_movie_release(
        &season_eight_state_ids[0],
        &title,
        &other_season_pack,
        PendingReleaseStatus::Standby,
    );
    standby.release_size_bytes = None;
    app.services
        .workflow
        .pending_releases
        .insert_pending_release(&standby)
        .await
        .expect("seed season eight standby pack");

    let outcomes = walk_season_saved_results(&app, &title, "8").await;

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .contains(&other_season_pack),
        "a pack downloading for season seven covers nothing in season eight: {outcomes:?}"
    );
    assert_eq!(
        pending_status(&app, &standby.id).await,
        PendingReleaseStatus::Grabbed
    );
}

/// A row the queued pack covers reports the scope covered, and every later
/// row within that scope is skipped unclaimed and unjudged that cycle. An
/// upgrade saved within the covered scope waits until the queued pack leaves
/// the queue; every row stays walkable for that.
#[tokio::test]
async fn a_queue_covered_saved_pack_skips_later_rows_within_its_scope() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let equal_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupB".to_string();
    let proper_pack = "Recent.Failed.Season.Pack.S07.PROPER.1080p.WEB-DL-GroupA".to_string();
    let (app, title, download_client) =
        season_pack_downloading_fixture(vec![queued_pack.clone()]).await;
    let equal_id = save_season_standby(&app, &title, &equal_pack, 5_000).await;
    let proper_id = save_season_standby(&app, &title, &proper_pack, 1_000).await;

    let outcomes = walk_season_saved_results(&app, &title, "7").await;
    assert!(
        outcomes.iter().all(|outcome| matches!(
            outcome,
            crate::acquisition_workflow::StandbyRecoveryOutcome::Active { .. }
        )),
        "the covered row reports the scope covered and skips the rows within it: {outcomes:?}"
    );
    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        !submitted.contains(&equal_pack) && !submitted.contains(&proper_pack),
        "nothing is fetched beside the queued pack: {submitted:?}"
    );
    assert_eq!(
        pending_status(&app, &equal_id).await,
        PendingReleaseStatus::Standby,
        "the covered row stays walkable for a later failure"
    );
    assert_eq!(
        pending_status(&app, &proper_id).await,
        PendingReleaseStatus::Standby,
        "the row below the covered one is left untouched"
    );

    set_queued_pack_state(
        &app,
        &title,
        &download_client,
        &queued_pack,
        DownloadQueueState::Completed,
        TrackedDownloadState::ImportPending,
    )
    .await;
    let outcomes = walk_season_saved_results(&app, &title, "7").await;

    assert!(
        outcomes.iter().all(|outcome| matches!(
            outcome,
            crate::acquisition_workflow::StandbyRecoveryOutcome::Active { .. }
        )),
        "the queued pack still covers the scope while it awaits import: {outcomes:?}"
    );
    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        !submitted.contains(&equal_pack) && !submitted.contains(&proper_pack),
        "the upgrade below the covered row waits for the queued pack to leave the queue: {submitted:?}"
    );
    assert_eq!(
        pending_status(&app, &proper_id).await,
        PendingReleaseStatus::Standby
    );
    assert_eq!(
        pending_status(&app, &equal_id).await,
        PendingReleaseStatus::Standby
    );
}

/// A saved pack the queued pack covers is settled from reads, so repeating the
/// walk while the queued pack downloads writes nothing. Once the queued pack
/// has failed and left the client, the saved pack is claimed and grabbed.
#[tokio::test]
async fn a_queue_covered_saved_pack_costs_no_writes_until_the_queued_pack_leaves() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let equal_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupB".to_string();
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let (app, title, download_client) = season_pack_downloading_fixture_with_pending_releases(
        vec![queued_pack.clone()],
        pending_releases.clone(),
    )
    .await;
    let equal_id = save_season_standby(&app, &title, &equal_pack, 5_000).await;
    pending_releases.reset_status_writes();

    for _ in 0..2 {
        let outcomes = walk_season_saved_results(&app, &title, "7").await;
        assert!(
            outcomes.iter().all(|outcome| matches!(
                outcome,
                crate::acquisition_workflow::StandbyRecoveryOutcome::Active { .. }
            )),
            "the queued pack covers the season: {outcomes:?}"
        );
        assert!(
            pending_releases.status_writes().is_empty(),
            "an unchanged queue writes nothing: {:?}",
            pending_releases.status_writes()
        );
    }

    set_queued_pack_state(
        &app,
        &title,
        &download_client,
        &queued_pack,
        DownloadQueueState::Failed,
        TrackedDownloadState::Failed,
    )
    .await;
    download_client.queue_items.lock().await.clear();
    for mut state in season_scope_states(&app, &title, "7").await {
        state.grabbed_release = None;
        state.status = AcquisitionScopeStatus::Wanted;
        app.services
            .workflow
            .acquisition_scope_states
            .upsert_acquisition_scope_state(&state)
            .await
            .expect("release the failed grab");
    }
    let outcomes = walk_season_saved_results(&app, &title, "7").await;

    assert!(
        download_client
            .submitted_release_titles
            .lock()
            .await
            .contains(&equal_pack),
        "with the queued pack gone the saved pack is grabbed: {outcomes:?}"
    );
    assert_eq!(
        pending_status(&app, &equal_id).await,
        PendingReleaseStatus::Grabbed
    );
    let writes = pending_releases.status_writes();
    assert_eq!(
        writes.first(),
        Some(&(equal_id.clone(), PendingReleaseStatus::Processing)),
        "the acting pass claims the row first: {writes:?}"
    );
}

/// A covered row hides only what it covers. A single-episode row the queued
/// season pack covers is refused and every later row within that episode is
/// skipped unjudged, but a series pack saved below it reaches beyond that
/// episode, so it is still judged. Here it is a PROPER the queued pack does
/// not block, awaiting import, so it is grabbed.
#[tokio::test]
async fn a_covered_row_does_not_hide_a_series_pack_reaching_beyond_it() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let covered_single = "Recent.Failed.Season.Pack.S07E23.1080p.WEB-DL-GroupB".to_string();
    let series_pack = "Recent.Failed.Season.Pack.S07-S08.PROPER.1080p.WEB-DL-GroupA".to_string();
    let (app, title, download_client) =
        season_pack_downloading_fixture(vec![queued_pack.clone()]).await;
    seed_season_eight_scopes(&app, &title).await;
    let single_id = save_season_standby(&app, &title, &covered_single, 5_000).await;
    let series_id = save_season_standby(&app, &title, &series_pack, 1_000).await;
    // A strict upgrade is held back while the queued pack is still
    // downloading; once that pack awaits import it is still a live claim
    // (so the equal single row stays covered) but no longer holds the queue.
    set_queued_pack_state(
        &app,
        &title,
        &download_client,
        &queued_pack,
        DownloadQueueState::Completed,
        TrackedDownloadState::ImportPending,
    )
    .await;

    let outcomes = walk_season_saved_results(&app, &title, "7").await;

    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        submitted.contains(&series_pack),
        "the series pack reaching beyond the covered episode is judged and grabbed: {outcomes:?}"
    );
    assert!(
        !submitted.contains(&covered_single),
        "the covered single-episode row is never fetched: {submitted:?}"
    );
    assert_eq!(
        pending_status(&app, &single_id).await,
        PendingReleaseStatus::Standby,
        "the covered row stays walkable for a later failure"
    );
    assert_eq!(
        pending_status(&app, &series_id).await,
        PendingReleaseStatus::Grabbed
    );
}

/// A `waiting` row the client refused is walked with the standby rows, but it
/// is read from the episode's own list, not the title-wide one, so it must be
/// parsed on its own: a refused season pack spans the season, not the walked
/// episode. A covered single-episode row above it therefore hides nothing,
/// and the refused PROPER pack is submitted again and grabbed.
#[tokio::test]
async fn a_covered_episode_row_does_not_hide_a_refused_pack_below_it() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let refused_pack = "Recent.Failed.Season.Pack.S07.PROPER.1080p.WEB-DL-GroupA".to_string();
    let (app, title, download_client) =
        season_pack_downloading_fixture(vec![queued_pack.clone()]).await;
    let anchor = season_scope_states(&app, &title, "7")
        .await
        .into_iter()
        .next()
        .expect("season scope exists");
    let anchor_episode = app
        .services
        .catalog
        .shows
        .get_episode_by_id(anchor.episode_id.as_deref().expect("episode scope"))
        .await
        .expect("read the anchor episode")
        .expect("the anchor episode exists");
    let covered_single = format!(
        "Recent.Failed.Season.Pack.S07E{:0>2}.1080p.WEB-DL-GroupC",
        anchor_episode
            .episode_number
            .as_deref()
            .expect("numbered episode")
    );
    let single_id = save_season_standby(&app, &title, &covered_single, 5_000).await;
    // What the RSS lane leaves behind after the client refuses its promotion.
    let mut refused = pending_movie_release(
        &anchor.id,
        &title,
        &refused_pack,
        PendingReleaseStatus::Waiting,
    );
    refused.release_size_bytes = None;
    refused.release_score = 1_000;
    refused.last_decision_code = Some(
        crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadClientUnavailable
            .as_str()
            .to_string(),
    );
    app.services
        .workflow
        .pending_releases
        .insert_pending_release(&refused)
        .await
        .expect("seed the refused pack row");
    set_queued_pack_state(
        &app,
        &title,
        &download_client,
        &queued_pack,
        DownloadQueueState::Completed,
        TrackedDownloadState::ImportPending,
    )
    .await;

    let outcomes = walk_season_saved_results(&app, &title, "7").await;

    let submitted = download_client
        .submitted_release_titles
        .lock()
        .await
        .clone();
    assert!(
        submitted.contains(&refused_pack),
        "the refused pack spanning the season is judged and grabbed: {outcomes:?}"
    );
    assert!(
        !submitted.contains(&covered_single),
        "the covered single-episode row is never fetched: {submitted:?}"
    );
    assert_eq!(
        pending_status(&app, &single_id).await,
        PendingReleaseStatus::Standby
    );
    assert_eq!(
        pending_status(&app, &refused.id).await,
        PendingReleaseStatus::Grabbed
    );
}

/// A saved row whose source vanished is expired as the walk passes it, so no
/// later walk reports it again. The walk that then finds the scope covered by
/// a queued release must still hand that source back for a coverage refresh.
#[tokio::test]
async fn a_queue_covered_walk_still_reports_a_source_gone_row() {
    let queued_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupA".to_string();
    let gone_pack = "Recent.Failed.Season.Pack.S07.PROPER.1080p.WEB-DL-GroupA".to_string();
    let equal_pack = "Recent.Failed.Season.Pack.S07.1080p.WEB-DL-GroupB".to_string();
    let (app, title, download_client) =
        season_pack_downloading_fixture(vec![queued_pack.clone()]).await;
    set_queued_pack_state(
        &app,
        &title,
        &download_client,
        &queued_pack,
        DownloadQueueState::Completed,
        TrackedDownloadState::ImportPending,
    )
    .await;
    let anchor = season_scope_states(&app, &title, "7")
        .await
        .into_iter()
        .next()
        .expect("season scope exists");
    let mut gone = pending_movie_release(
        &anchor.id,
        &title,
        &gone_pack,
        PendingReleaseStatus::Standby,
    );
    gone.release_size_bytes = None;
    gone.release_score = 5_000;
    gone.indexer_id = Some("gone-indexer".to_string());
    app.services
        .workflow
        .pending_releases
        .insert_pending_release(&gone)
        .await
        .expect("seed gone row");
    let equal_id = save_season_standby(&app, &title, &equal_pack, 1_000).await;
    download_client
        .set_submit_errors([StubSubmitError::SourceGone("HTTP 404: gone".to_string())])
        .await;

    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&app).await;
    let outcome = crate::acquisition_workflow::try_saved_candidates(
        &app,
        &anchor,
        None,
        None,
        &snapshot,
        &Utc::now(),
        &crate::domain_events::DomainEventActor::system(),
    )
    .await;

    assert_eq!(
        outcome,
        crate::acquisition_workflow::StandbyRecoveryOutcome::Active {
            scope: match &outcome {
                crate::acquisition_workflow::StandbyRecoveryOutcome::Active { scope, .. } => {
                    scope.clone()
                }
                other => panic!("the queued pack covers the scope: {other:?}"),
            },
            stale_indexer_ids: vec!["gone-indexer".to_string()],
        }
    );
    assert_eq!(
        pending_status(&app, &gone.id).await,
        PendingReleaseStatus::Expired
    );
    assert_eq!(
        pending_status(&app, &equal_id).await,
        PendingReleaseStatus::Standby
    );
}

/// The cycle refreshes the coverage of a source whose saved row vanished even
/// when the walk ends on a scope already covered, not only when it runs dry.
#[tokio::test]
async fn a_covered_walk_prunes_the_coverage_of_a_source_gone_row() {
    let download_client = Arc::new(StubDownloadClient::default());
    download_client
        .set_submit_errors([StubSubmitError::SourceGone("HTTP 404: gone".to_string())])
        .await;
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let (app, user) = bootstrap_with_acquisition_tracking(
        download_client.clone(),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases.clone(),
        wanted_items.clone(),
    );
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::default());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));
    let (title, wanted_id) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Covered Walk", 2024).await;
    let scope_key = format!("title:{}", title.id);
    for indexer_id in ["gone-indexer", "kept-indexer"] {
        coverage
            .record_coverage(&scope_key, "movie", indexer_id, "fp")
            .await
            .expect("seed coverage");
    }

    let mut gone = pending_movie_release(
        &wanted_id,
        &title,
        "Covered.Walk.2024.1080p.WEB-DL-GONE",
        PendingReleaseStatus::Standby,
    );
    gone.release_score = 2_000;
    gone.indexer_id = Some("gone-indexer".to_string());
    let active_title = "Covered.Walk.2024.1080p.WEB-DL-ACTIVE";
    let mut active = pending_movie_release(
        &wanted_id,
        &title,
        active_title,
        PendingReleaseStatus::Standby,
    );
    active.release_score = 1_000;
    for row in [&gone, &active] {
        pending_releases
            .insert_pending_release(row)
            .await
            .expect("seed standby row");
    }
    let mut queue_item =
        queue_history_fixture_item("covered-walk-job", DownloadQueueState::Downloading, 0);
    queue_item.title_id = Some(title.id.clone());
    queue_item.title_name = active_title.to_string();
    download_client.queue_items.lock().await.push(queue_item);

    app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        pending_status(&app, &gone.id).await,
        PendingReleaseStatus::Expired,
        "fixture precondition: the walk reached the gone row"
    );
    assert_eq!(
        pending_status(&app, &active.id).await,
        PendingReleaseStatus::Standby,
        "the walk ended on the active row"
    );
    assert_eq!(
        coverage.indexers_for_scope(&scope_key).await,
        vec!["kept-indexer".to_string()],
        "the gone source's coverage is pruned so the next cycle re-queries it"
    );
}

/// Replace every stored delay profile with `catalog`, written in the JSON shape
/// the profiles used to be stored in.
async fn replace_delay_profiles(app: &AppUseCase, catalog: serde_json::Value) -> AppResult<()> {
    let repository = &app.services.config.delay_profiles;
    for profile in repository.list().await? {
        repository.delete(&profile.id).await?;
    }
    let profiles = crate::parse_delay_profile_catalog(&catalog.to_string())
        .map_err(|error| AppError::Validation(error.to_string()))?
        .into_iter()
        .map(crate::normalize_delay_profile)
        .collect();
    repository.save_many(profiles).await
}

fn streamed_rss_result(indexer_id: &str, guid: &str, title: &str) -> IndexerSearchResult {
    IndexerSearchResult {
        indexer_id: Some(indexer_id.to_string()),
        source: indexer_id.to_string(),
        title: title.to_string(),
        link: Some(format!("https://example.invalid/info/{guid}")),
        download_url: Some(format!("https://example.invalid/download/{guid}.nzb")),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        http: None,
        size_bytes: None,
        published_at: Some("1970-01-01T00:00:00Z".into()),
        thumbs_up: None,
        thumbs_down: None,
        indexer_languages: None,
        indexer_subtitles: None,
        indexer_grabs: None,
        password_hint: None,
        parsed_release_metadata: Some(Box::new(crate::parse_release_metadata(title))),
        quality_profile_decision: None,
        extra: Default::default(),
        response_attributes: Default::default(),
        guid: Some(guid.to_string()),
        info_url: Some(format!("https://example.invalid/info/{guid}")),
        provenance: None,
        auto_eligible: None,
        auto_decision_code: None,
        auto_decision_summary: None,
        candidate_token: None,
        queue_scope: None,
        coverage_scope: None,
        release_listing_json: None,
    }
}

/// Streams two indexers' polls as separate pages, and before it hands on the
/// second it waits for the first to be taken and records what the RSS worker
/// had seen by then.
struct StreamingRssIndexerClient {
    seen_guids:
        std::sync::OnceLock<Arc<tokio::sync::RwLock<crate::acquisition::rss::RssSeenGuids>>>,
    seen_before_second_poll: Mutex<Option<usize>>,
    first_title: String,
}

#[async_trait::async_trait]
impl IndexerClient for StreamingRssIndexerClient {
    async fn search(
        &self,
        _query: String,
        _ids: std::collections::HashMap<String, String>,
        _category: Option<String>,
        _facet: Option<String>,
        _id_search_facet: Option<String>,
        _newznab_categories: Option<Vec<String>>,
        _indexer_routing: Option<IndexerRoutingPlan>,
        _mode: SearchMode,
        _operation: IndexerErrorOperation,
        _season: Option<u32>,
        _episode: Option<u32>,
        _absolute_episode: Option<u32>,
        _year: Option<i32>,
        _tagged_aliases: Vec<TaggedAlias>,
        _learning_context: Option<crate::IndexerSearchLearningContext>,
        _cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        Ok(IndexerSearchResponse {
            next_cursor: None,
            completion: crate::IndexerSearchCompletion::Complete,
            indexer_outcomes: Vec::new(),
            results: Vec::new(),
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
        })
    }

    async fn search_stream(
        &self,
        _query: String,
        _ids: std::collections::HashMap<String, String>,
        _category: Option<String>,
        _facet: Option<String>,
        _id_search_facet: Option<String>,
        _newznab_categories: Option<Vec<String>>,
        _indexer_routing: Option<IndexerRoutingPlan>,
        _mode: SearchMode,
        _operation: IndexerErrorOperation,
        _season: Option<u32>,
        _episode: Option<u32>,
        _absolute_episode: Option<u32>,
        _year: Option<i32>,
        _tagged_aliases: Vec<TaggedAlias>,
        _learning_context: Option<crate::IndexerSearchLearningContext>,
        _cancel_token: tokio_util::sync::CancellationToken,
        page_sink: crate::IndexerSearchPageSink,
    ) -> AppResult<IndexerSearchResponse> {
        page_sink
            .send(vec![streamed_rss_result(
                "indexer-a",
                "stream-guid-a",
                &self.first_title,
            )])
            .await
            .expect("the RSS worker should take the first poll");
        // The worker holds one page at a time, so this reservation is granted
        // only once the first poll's page has been taken and released.
        let reservation =
            tokio::time::timeout(std::time::Duration::from_secs(30), page_sink.reserve())
                .await
                .expect("the first poll should be released while the cycle is still fetching")
                .expect("the page sink should stay open");
        let seen = self
            .seen_guids
            .get()
            .expect("seen-guid handle installed")
            .read()
            .await
            .len();
        *self.seen_before_second_poll.lock().await = Some(seen);
        reservation
            .send(vec![streamed_rss_result(
                "indexer-b",
                "stream-guid-b",
                "Unrelated.Feed.Item.2019.720p.HDTV-GRP",
            )])
            .await
            .expect("the RSS worker should take the second poll");
        Ok(IndexerSearchResponse {
            next_cursor: None,
            completion: crate::IndexerSearchCompletion::Complete,
            indexer_outcomes: Vec::new(),
            results: Vec::new(),
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
        })
    }
}

#[tokio::test]
async fn scheduled_rss_ingests_each_poll_before_the_next_is_fetched() {
    let release_title = "Streamed Feed Movie.2024.1080p.WEB-DL-GRP".replace(' ', ".");
    let pending_releases = Arc::new(TrackingPendingReleaseRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(StreamingRssIndexerClient {
        seen_guids: std::sync::OnceLock::new(),
        seen_before_second_poll: Mutex::new(None),
        first_title: release_title,
    });
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        pending_releases,
        wanted_items.clone(),
        indexer_client.clone(),
    );
    let seen_guids = app.runtime.acquisition.rss_seen_guids.clone();
    indexer_client
        .seen_guids
        .set(seen_guids.clone())
        .expect("seen-guid handle installed once");
    seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Streamed Feed Movie", 2024)
        .await;

    let report = app.run_scheduled_rss_sync().await.expect("run RSS sync");

    assert_eq!(
        *indexer_client.seen_before_second_poll.lock().await,
        Some(1),
        "the first poll must be deduped before the second is handed on"
    );
    assert_eq!(seen_guids.read().await.len(), 2);
    assert_eq!(
        report.releases_grabbed, 1,
        "a match from the first poll must survive to title processing: {report:?}"
    );
}

/// Answers every RSS poll with the same fixed feed.
struct FixedFeedRssIndexerClient {
    results: Vec<IndexerSearchResult>,
}

#[async_trait::async_trait]
impl IndexerClient for FixedFeedRssIndexerClient {
    async fn search(
        &self,
        _query: String,
        _ids: std::collections::HashMap<String, String>,
        _category: Option<String>,
        _facet: Option<String>,
        _id_search_facet: Option<String>,
        _newznab_categories: Option<Vec<String>>,
        _indexer_routing: Option<IndexerRoutingPlan>,
        _mode: SearchMode,
        _operation: IndexerErrorOperation,
        _season: Option<u32>,
        _episode: Option<u32>,
        _absolute_episode: Option<u32>,
        _year: Option<i32>,
        _tagged_aliases: Vec<TaggedAlias>,
        _learning_context: Option<crate::IndexerSearchLearningContext>,
        _cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        Ok(IndexerSearchResponse {
            next_cursor: None,
            completion: crate::IndexerSearchCompletion::Complete,
            indexer_outcomes: Vec::new(),
            results: self.results.clone(),
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
        })
    }
}

/// A cycle past its budget stops taking up titles, and the next cycle
/// processes the ones it left even though no poll offers their releases
/// again.
#[tokio::test]
async fn an_rss_cycle_past_its_budget_leaves_the_remaining_titles_to_the_next_cycle() {
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let indexer_client = Arc::new(FixedFeedRssIndexerClient {
        results: vec![
            streamed_rss_result(
                "indexer-a",
                "budget-guid-alpha",
                "Synthetic.Alpha.Harbor.2024.1080p.WEB-DL-GRP",
            ),
            streamed_rss_result(
                "indexer-a",
                "budget-guid-beta",
                "Synthetic.Beta.Harbor.2024.1080p.WEB-DL-GRP",
            ),
        ],
    });
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        indexer_client,
    );
    let (alpha, _) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Synthetic Alpha Harbor",
        2024,
    )
    .await;
    let (beta, _) = seed_movie_wanted_for_acquisition(
        &app,
        &user,
        &wanted_items,
        "Synthetic Beta Harbor",
        2024,
    )
    .await;
    let unprocessed = app.runtime.acquisition.rss_unprocessed_titles.clone();

    // A spent budget still processes one title, then yields.
    let first = app
        .run_scheduled_rss_sync_within(std::time::Duration::ZERO)
        .await
        .expect("first RSS cycle");
    assert_eq!(first.releases_matched, 2, "{first:?}");
    assert_eq!(first.releases_grabbed, 1, "{first:?}");
    assert_eq!(unprocessed.lock().unwrap().len(), 1);

    // The feed offers nothing new, but the carried title is taken up.
    let second = app
        .run_scheduled_rss_sync_within(std::time::Duration::ZERO)
        .await
        .expect("second RSS cycle");
    assert_eq!(second.releases_fetched, 0, "{second:?}");
    assert_eq!(second.releases_grabbed, 1, "{second:?}");
    assert!(unprocessed.lock().unwrap().is_empty());

    let grabbed_titles = download_submissions
        .store
        .lock()
        .await
        .iter()
        .map(|submission| submission.title_id.clone())
        .collect::<HashSet<_>>();
    assert_eq!(grabbed_titles, HashSet::from([alpha.id, beta.id]));
}

/// Answers each RSS poll with the next feed in line, and with an empty feed
/// once the line runs out.
struct SequencedFeedRssIndexerClient {
    feeds: std::sync::Mutex<std::collections::VecDeque<Vec<IndexerSearchResult>>>,
}

impl SequencedFeedRssIndexerClient {
    fn new(feeds: Vec<Vec<IndexerSearchResult>>) -> Self {
        Self {
            feeds: std::sync::Mutex::new(feeds.into()),
        }
    }
}

#[async_trait::async_trait]
impl IndexerClient for SequencedFeedRssIndexerClient {
    async fn search(
        &self,
        _query: String,
        _ids: std::collections::HashMap<String, String>,
        _category: Option<String>,
        _facet: Option<String>,
        _id_search_facet: Option<String>,
        _newznab_categories: Option<Vec<String>>,
        _indexer_routing: Option<IndexerRoutingPlan>,
        _mode: SearchMode,
        _operation: IndexerErrorOperation,
        _season: Option<u32>,
        _episode: Option<u32>,
        _absolute_episode: Option<u32>,
        _year: Option<i32>,
        _tagged_aliases: Vec<TaggedAlias>,
        _learning_context: Option<crate::IndexerSearchLearningContext>,
        _cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        let results = self
            .feeds
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .pop_front()
            .unwrap_or_default();
        Ok(IndexerSearchResponse {
            next_cursor: None,
            completion: crate::IndexerSearchCompletion::Complete,
            indexer_outcomes: Vec::new(),
            results,
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
        })
    }
}

/// A synthetic movie for the carry-over tests, with the feed item that
/// matches it.
struct CarryOverFixtureTitle {
    id: String,
    release: IndexerSearchResult,
}

/// Seed one wanted movie per name and return them in title-id order, which
/// is the order a cycle takes fresh titles up in.
async fn seed_carry_over_titles(
    app: &AppUseCase,
    user: &User,
    wanted_items: &Arc<TrackingAcquisitionScopeStateRepo>,
    names: &[&str],
) -> Vec<CarryOverFixtureTitle> {
    let mut titles = Vec::with_capacity(names.len());
    for name in names {
        let (title, _) =
            seed_movie_wanted_for_acquisition(app, user, wanted_items, name, 2024).await;
        let release_name = format!("{}.2024.1080p.WEB-DL-GRP", name.replace(' ', "."));
        let guid = format!("carry-guid-{}", name.replace(' ', "-").to_lowercase());
        titles.push(CarryOverFixtureTitle {
            id: title.id,
            release: streamed_rss_result("indexer-a", &guid, &release_name),
        });
    }
    titles.sort_by(|left, right| left.id.cmp(&right.id));
    titles
}

/// The title ids the durable carry-over record holds.
async fn persisted_rss_carry_over(app: &AppUseCase) -> Vec<String> {
    app.services
        .config
        .settings
        .get_setting_json_explicit(
            SETTINGS_SCOPE_SYSTEM,
            crate::acquisition::rss::RSS_CARRY_OVER_TITLE_IDS_KEY,
            None,
        )
        .await
        .expect("read the carry-over record")
        .and_then(|value| serde_json::from_str::<Option<Vec<String>>>(&value).ok())
        .flatten()
        .unwrap_or_default()
}

/// The title of the one download a cycle submitted.
async fn the_title_one_cycle_grabbed(
    submissions: &TrackingDownloadSubmissionRepo,
    before: usize,
) -> String {
    let store = submissions.store.lock().await;
    assert_eq!(store.len(), before + 1, "the cycle grabs exactly one title");
    store[before].title_id.clone()
}

/// A cycle that runs out of budget keeps its carry-over durably, and a new
/// process takes the carried title up before a fresh one that sorts ahead of
/// it, even though the restart emptied the seen set and the releases with it.
#[tokio::test(start_paused = true)]
async fn an_rss_carry_over_survives_a_restart_and_keeps_its_turn() {
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let feeds = Arc::new(SequencedFeedRssIndexerClient::new(Vec::new()));
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        feeds.clone(),
    );
    let titles = seed_carry_over_titles(
        &app,
        &user,
        &wanted_items,
        &[
            "Synthetic Amber Quay",
            "Synthetic Birch Quay",
            "Synthetic Cedar Quay",
        ],
    )
    .await;
    let (first, middle, last) = (&titles[0], &titles[1], &titles[2]);
    feeds.feeds.lock().unwrap().extend([
        vec![first.release.clone(), last.release.clone()],
        // The first poll after a restart sees the carried title's item again,
        // next to a fresh title that would otherwise sort ahead of it.
        vec![middle.release.clone(), last.release.clone()],
    ]);

    app.run_scheduled_rss_sync_within(std::time::Duration::ZERO)
        .await
        .expect("first RSS cycle");
    assert_eq!(
        the_title_one_cycle_grabbed(&download_submissions, 0).await,
        first.id
    );
    assert_eq!(persisted_rss_carry_over(&app).await, vec![last.id.clone()]);

    // A new process: fresh coordination over the same durable stores.
    let restarted = AppUseCase {
        runtime: crate::services::AppRuntimeState::default(),
        ..app.clone()
    };
    restarted
        .run_scheduled_rss_sync_within(std::time::Duration::ZERO)
        .await
        .expect("first RSS cycle after the restart");
    assert_eq!(
        the_title_one_cycle_grabbed(&download_submissions, 1).await,
        last.id,
        "the restored title takes its turn ahead of the fresh one"
    );
    assert_eq!(
        persisted_rss_carry_over(&restarted).await,
        vec![middle.id.clone()]
    );

    // The feed is quiet now; the title the restarted cycle left is still
    // taken up, and a cycle that reaches every title clears the record.
    restarted
        .run_scheduled_rss_sync_within(std::time::Duration::ZERO)
        .await
        .expect("second RSS cycle after the restart");
    assert_eq!(
        the_title_one_cycle_grabbed(&download_submissions, 2).await,
        middle.id
    );
    assert!(persisted_rss_carry_over(&restarted).await.is_empty());
    assert!(
        restarted
            .runtime
            .acquisition
            .rss_unprocessed_titles
            .lock()
            .unwrap()
            .is_empty()
    );
}

/// Carried titles that alone would fill every cycle do not hold a fresh title
/// back: the cycle after a budget overrun gives the fresh lane the first
/// turn, and the carried titles follow in the order they were left.
#[tokio::test(start_paused = true)]
async fn a_fresh_rss_title_gets_a_turn_while_carried_titles_fill_the_budget() {
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let feeds = Arc::new(SequencedFeedRssIndexerClient::new(Vec::new()));
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        feeds.clone(),
    );
    let carried = seed_carry_over_titles(
        &app,
        &user,
        &wanted_items,
        &[
            "Synthetic Alder Reach",
            "Synthetic Basalt Reach",
            "Synthetic Cobalt Reach",
        ],
    )
    .await;
    let fresh = seed_carry_over_titles(&app, &user, &wanted_items, &["Synthetic Dune Reach"])
        .await
        .remove(0);
    feeds.feeds.lock().unwrap().extend([
        carried
            .iter()
            .map(|title| title.release.clone())
            .collect::<Vec<_>>(),
        vec![fresh.release.clone()],
    ]);

    // A spent budget processes one title per cycle, so the two carried
    // titles alone would fill the next two cycles.
    app.run_scheduled_rss_sync_within(std::time::Duration::ZERO)
        .await
        .expect("first RSS cycle");
    assert_eq!(
        the_title_one_cycle_grabbed(&download_submissions, 0).await,
        carried[0].id
    );
    assert_eq!(
        persisted_rss_carry_over(&app).await,
        vec![carried[1].id.clone(), carried[2].id.clone()]
    );

    app.run_scheduled_rss_sync_within(std::time::Duration::ZERO)
        .await
        .expect("second RSS cycle");
    assert_eq!(
        the_title_one_cycle_grabbed(&download_submissions, 1).await,
        fresh.id,
        "the fresh title is not queued behind every carried one"
    );
    assert_eq!(
        persisted_rss_carry_over(&app).await,
        vec![carried[1].id.clone(), carried[2].id.clone()],
        "the carried titles keep their order"
    );

    for (cycle, expected) in [(2, &carried[1].id), (3, &carried[2].id)] {
        app.run_scheduled_rss_sync_within(std::time::Duration::ZERO)
            .await
            .expect("carried RSS cycle");
        assert_eq!(
            &the_title_one_cycle_grabbed(&download_submissions, cycle).await,
            expected
        );
    }
    assert!(persisted_rss_carry_over(&app).await.is_empty());
}
