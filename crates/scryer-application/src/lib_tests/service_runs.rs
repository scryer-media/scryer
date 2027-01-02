//! Background services record a job run only for a pass that has work, and
//! report their loop's state in memory.

use super::*;
use crate::{ServiceKey, ServiceState};

fn walk_app() -> (
    AppUseCase,
    Arc<TrackingAcquisitionScopeStateRepo>,
    Arc<TrackingIndexerClient>,
    Arc<RecordingJobRunRepo>,
    User,
) {
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        Arc::new(StubDownloadClient::default()),
        Arc::new(TrackingDownloadSubmissionRepo::default()),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        indexer_client.clone(),
    );
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    (app, wanted_items, indexer_client, job_runs, user)
}

async fn walk_once(app: &AppUseCase) {
    crate::acquisition_workflow::run_background_acquisition_cycle_with_blocked_facets(
        app,
        &[],
        crate::acquisition_workflow::BackgroundAcquisitionPass::Full,
        tokio::time::Instant::now(),
        crate::acquisition_workflow::WalkBudget::Unbounded,
    )
    .await;
}

#[tokio::test]
async fn a_walk_with_nothing_due_records_nothing() {
    let (app, _, indexer_client, job_runs, _) = walk_app();
    let tracker = &app.runtime.jobs.service_tracker;
    tracker.register(ServiceKey::WantedWalk);
    let mut changes = tracker.subscribe();

    walk_once(&app).await;

    assert!(indexer_client.searches.lock().await.is_empty());
    assert!(job_runs.runs.lock().await.is_empty());
    assert!(
        changes.try_recv().is_err(),
        "an idle walk announces nothing"
    );
    let status = tracker.get(ServiceKey::WantedWalk).expect("registered");
    assert_eq!(status.state, ServiceState::Idle);
    assert_eq!(status.last_activity_at, None);
}

#[tokio::test]
async fn a_walk_that_walks_a_title_without_searching_records_nothing() {
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let indexer_client = Arc::new(TrackingIndexerClient::default());
    let (app, user) = bootstrap_with_acquisition_tracking_and_indexer(
        download_client.clone(),
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted_items.clone(),
        indexer_client.clone(),
    );
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let domain_events = Arc::new(MockDomainEventRepo::default());
    let app = app.with_test_overrides(|services| {
        services
            .with_job_runs(job_runs.clone())
            .with_domain_events(domain_events.clone())
    });
    let (title, _) =
        seed_movie_wanted_for_acquisition(&app, &user, &wanted_items, "Synthetic Held Film", 2001)
            .await;
    // A download already in flight for the title owns its scope, so the walk
    // reaches the title and searches nothing for it.
    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "held-active".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Synthetic.Held.Film.2001.1080p.WEB-DL".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record the in-flight submission");
    *download_client.queue_items.lock().await = vec![DownloadQueueItem {
        post_processing_stage: None,
        title_id: Some(title.id.clone()),
        title_name: title.name.clone(),
        progress_percent: 0,
        ..queue_history_fixture_item("held-active", DownloadQueueState::Queued, 0)
    }];
    let tracker = &app.runtime.jobs.service_tracker;
    tracker.register(ServiceKey::WantedWalk);

    let outcome =
        crate::acquisition_workflow::run_background_acquisition_cycle_with_blocked_facets(
            &app,
            &[],
            crate::acquisition_workflow::BackgroundAcquisitionPass::Full,
            tokio::time::Instant::now(),
            crate::acquisition_workflow::WalkBudget::Unbounded,
        )
        .await;

    assert_eq!(outcome.titles_walked, 1, "the walk reached the title");
    assert_eq!(outcome.indexer_queries, 0);
    assert!(indexer_client.searches.lock().await.is_empty());
    assert!(
        job_runs.runs.lock().await.is_empty(),
        "a walk that searched nothing records no run"
    );
    assert!(
        !domain_events
            .events
            .lock()
            .await
            .iter()
            .any(|event| matches!(
                event.payload,
                DomainEventPayload::JobRunStarted(_) | DomainEventPayload::JobRunCompleted(_)
            )),
        "and announces no run"
    );
    let status = tracker.get(ServiceKey::WantedWalk).expect("registered");
    assert_eq!(status.state, ServiceState::Idle);
    assert_eq!(status.active_run_id, None);
}

#[tokio::test]
async fn a_walk_with_work_records_one_run() {
    let (app, wanted_items, indexer_client, job_runs, user) = walk_app();
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Synthetic Walk Film".into(),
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
    let tracker = &app.runtime.jobs.service_tracker;
    tracker.register(ServiceKey::WantedWalk);
    let mut changes = tracker.subscribe();

    walk_once(&app).await;

    assert_eq!(indexer_client.searches.lock().await.len(), 1);
    let runs = job_runs.runs.lock().await.clone();
    assert_eq!(runs.len(), 1, "one run for the walk");
    let run = &runs[0];
    assert_eq!(run.job_key, JobKey::WantedWalk);
    assert_eq!(run.trigger_source, JobTriggerSource::SystemInternal);
    assert_eq!(run.status, JobRunStatus::Completed);
    assert_eq!(
        run.summary_text.as_deref(),
        Some("walked 1 titles with 1 searches")
    );

    let walking = changes.try_recv().expect("the walk started work");
    assert_eq!(walking.state, ServiceState::Working);
    assert_eq!(
        walking.active_run_id, None,
        "no run before the walk searches"
    );
    let working = changes.try_recv().expect("the walk searched");
    assert_eq!(working.state, ServiceState::Working);
    assert_eq!(working.active_run_id.as_deref(), Some(run.id.as_str()));
    let done = changes.try_recv().expect("the walk finished");
    assert_eq!(done.state, ServiceState::Idle);
    assert_eq!(done.active_run_id, None);
    assert!(done.last_activity_at.is_some());
}

#[tokio::test]
async fn history_can_leave_service_passes_out() {
    let (app, user) = bootstrap();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    let now = Utc::now();
    for (index, (id, job_key)) in [
        ("pass-walk", JobKey::WantedWalk),
        ("pass-rss", JobKey::RssSync),
        ("pass-overlays", JobKey::PosterOverlayReconcile),
        ("pass-playback", JobKey::MediaServerPlaybackReconcile),
    ]
    .into_iter()
    .enumerate()
    {
        let started_at = now - chrono::Duration::seconds(index as i64 * 10);
        job_runs
            .seed(JobRunRecord {
                activity: Default::default(),
                id: id.to_string(),
                job_key,
                operation_type: job_key.as_str().to_string(),
                status: JobRunStatus::Completed,
                trigger_source: JobTriggerSource::ScheduledInterval,
                actor_user_id: None,
                progress_json: None,
                summary_json: None,
                summary_text: None,
                error_text: None,
                started_at,
                completed_at: Some(started_at),
                created_at: started_at,
                updated_at: started_at,
            })
            .await;
    }
    let ids = |runs: Vec<crate::JobRun>| runs.into_iter().map(|run| run.id).collect::<Vec<_>>();
    let history = |filter: crate::JobRunHistoryFilter| {
        let app = app.clone();
        let user = user.clone();
        async move {
            app.list_job_run_history(&user, &filter, None, 10)
                .await
                .expect("history")
        }
    };

    let without = history(crate::JobRunHistoryFilter {
        exclude_service_passes: true,
        ..Default::default()
    })
    .await;
    assert_eq!(ids(without), ["pass-rss"]);
    let walks = history(crate::JobRunHistoryFilter {
        job_key: Some(JobKey::WantedWalk),
        exclude_service_passes: true,
        ..Default::default()
    })
    .await;
    assert_eq!(ids(walks), ["pass-walk"]);
    assert!(
        history(crate::JobRunHistoryFilter {
            statuses: vec![JobRunStatus::Completed],
            ..Default::default()
        })
        .await
        .iter()
        .any(|run| run.job_key.is_service_pass()),
        "passes stay in history unless left out"
    );
}

#[tokio::test]
async fn an_overlay_pass_with_nothing_to_do_records_no_run() {
    let (app, _, _, job_runs, _) = walk_app();
    let store = Arc::new(super::overlay_settings_store::SettingsOnlyOverlayStore::default());
    let overlays = super::overlay_settings_store::settings_only_overlays(store);
    overlays
        .refresh_enabled_flag()
        .await
        .expect("no library has overlays");
    let app = app.with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));

    let run = crate::overlays::start_pass_run(&app, JobTriggerSource::ScheduledDaily).await;

    assert!(run.is_none(), "a pass with nothing to do records no run");
    assert!(job_runs.runs.lock().await.is_empty());
}

fn overlay_pass_registration() -> crate::JobRunRegistration {
    crate::JobRunRegistration::new(
        JobKey::PosterOverlayReconcile,
        JobTriggerSource::SystemInternal,
        crate::domain_events::DomainEventActor::system(),
    )
}

#[tokio::test]
async fn an_overlay_pass_run_follows_the_pass_counts_and_records_a_sync_failure() {
    let (app, _, _, job_runs, _) = walk_app();
    let mut handle = app
        .register_job_run(overlay_pass_registration())
        .await
        .expect("the run is recorded");
    let run_id = handle.id().to_string();
    let (pass, follow) =
        tokio::sync::watch::channel(crate::overlays::PosterOverlayPassProgress::default());
    let (finish, finished) = tokio::sync::oneshot::channel::<()>();
    let following = tokio::spawn(async move {
        let result = crate::overlays::follow_pass(&mut handle, follow, finished).await;
        (handle, result)
    });

    pass.send_replace(crate::overlays::PosterOverlayPassProgress {
        running: true,
        total: 5,
        processed: 2,
        ..Default::default()
    });
    let shown = wait_for("the run to show the pass counts", || async {
        app.runtime
            .jobs
            .job_run_tracker
            .active_run(&run_id)
            .await
            .map(|active| active.activity.progress)
            .filter(|progress| progress.done == Some(2))
    })
    .await;
    assert_eq!(shown.total, Some(5));
    assert_eq!(shown.unit, Some(crate::JobProgressUnit::Titles));
    assert_eq!(
        shown.phase.as_deref(),
        Some(crate::jobs::image_runs::ImageJobPhase::Rendering.code())
    );

    pass.send_replace(crate::overlays::PosterOverlayPassProgress {
        running: false,
        total: 5,
        processed: 5,
        ..Default::default()
    });
    finish.send(()).expect("the pass is followed");
    let (handle, result) = within_deadline("the pass to end", following)
        .await
        .expect("the follower does not panic");
    assert!(result.is_ok());
    crate::overlays::end_pass_run(
        &app.runtime.jobs.service_tracker,
        Some(handle),
        Ok("rendered 5, unchanged 0, failed 0".to_string()),
        Some("synthetic collection sync failure".to_string()),
        None,
    )
    .await;

    let record = job_runs
        .get_job_run(&run_id)
        .await
        .unwrap()
        .expect("the run is stored");
    assert_eq!(record.status, JobRunStatus::Warning);
    assert_eq!(
        record.activity.outcome_reason.as_deref(),
        Some(crate::ImageJobReason::CollectionSyncFailed.code())
    );
    assert_eq!(record.activity.progress.done, Some(5));
    assert_eq!(record.activity.progress.total, Some(5));
}

#[tokio::test]
async fn a_failed_overlay_pass_run_records_the_failure_reason() {
    let (app, _, _, job_runs, _) = walk_app();
    let handle = app
        .register_job_run(overlay_pass_registration())
        .await
        .expect("the run is recorded");
    let run_id = handle.id().to_string();
    let error = AppError::Repository("synthetic overlay store failure".to_string());
    crate::overlays::end_pass_run(
        &app.runtime.jobs.service_tracker,
        Some(handle),
        Err(crate::overlays::PassFailure {
            error_text: error.to_string(),
            reason: crate::jobs::image_runs::failure_reason(&error),
        }),
        None,
        None,
    )
    .await;

    let record = job_runs
        .get_job_run(&run_id)
        .await
        .unwrap()
        .expect("the run is stored");
    assert_eq!(record.status, JobRunStatus::Failed);
    assert_eq!(
        record.activity.outcome_reason.as_deref(),
        Some(crate::JobsReason::TaskFailed.code())
    );
}

/// An app whose overlays have nothing to bring up to date, with its runs and
/// an administrator.
async fn idle_overlay_app() -> (AppUseCase, Arc<RecordingJobRunRepo>, User) {
    let (app, _, _, job_runs, user) = walk_app();
    let store = Arc::new(super::overlay_settings_store::SettingsOnlyOverlayStore::default());
    let overlays = super::overlay_settings_store::settings_only_overlays(store);
    overlays
        .refresh_enabled_flag()
        .await
        .expect("no library has overlays");
    let app = app.with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));
    (app, job_runs, user)
}

#[tokio::test]
async fn the_overlay_safety_net_check_is_listed_as_a_job() {
    let (app, _, user) = idle_overlay_app().await;

    let jobs = app.list_jobs(&user).await.expect("jobs");

    let job = jobs
        .iter()
        .find(|job| job.key == JobKey::PosterOverlayReconcile)
        .expect("the safety-net check is listed");
    assert!(job.manual_trigger_allowed);
    assert_eq!(job.schedule.kind, crate::JobScheduleKind::Interval);
    assert!(
        job.schedule.host_clock.is_none(),
        "worded without the clock"
    );

    // The artwork job's typed fields say what its two sentences say.
    let artwork = jobs
        .iter()
        .find(|job| job.key == JobKey::ArtworkEncoding)
        .expect("artwork encoding is listed");
    assert_eq!(
        artwork.wait_reason,
        Some(crate::JobWaitReason::NightlyWindow)
    );
    assert!(
        artwork
            .description
            .ends_with("Waiting for the nightly window.")
    );
    let clock = artwork.schedule.host_clock.expect("the host clock");
    assert_eq!(
        artwork.schedule.description,
        format!(
            "Daily 03:00–09:00 host local time; host now {} (UTC{})",
            clock.format("%Y-%m-%d %H:%M"),
            clock.format("%:z")
        )
    );
}

#[tokio::test]
async fn the_overlay_worker_shows_its_next_check_and_takes_a_run_started_by_hand() {
    let (app, job_runs, user) = idle_overlay_app().await;

    // Started before the worker runs: the run waits for it.
    let run = app
        .trigger_job(&user, JobKey::PosterOverlayReconcile)
        .await
        .expect("the check starts by hand");
    assert_eq!(run.trigger_source, JobTriggerSource::Manual);
    assert_eq!(run.actor_user_id.as_deref(), Some(user.id.as_str()));
    let again = app
        .trigger_job(&user, JobKey::PosterOverlayReconcile)
        .await
        .expect_err("a second start is refused while the first is open");
    assert_eq!(
        again.reason(),
        Some(crate::JobsReason::AlreadyRunning.code())
    );

    let token = tokio_util::sync::CancellationToken::new();
    let worker = tokio::spawn(crate::overlays::start_poster_overlay_worker(
        app.clone(),
        token.clone(),
    ));
    let ended = wait_for("the worker to end the run", || async {
        job_runs
            .get_job_run(&run.id)
            .await
            .unwrap()
            .filter(|record| record.completed_at.is_some())
    })
    .await;
    assert_eq!(ended.status, JobRunStatus::Completed);
    assert_eq!(job_runs.runs.lock().await.len(), 1, "one run for one pass");

    let jobs = app.list_jobs(&user).await.expect("jobs");
    assert!(
        jobs.iter()
            .find(|job| job.key == JobKey::PosterOverlayReconcile)
            .and_then(|job| job.schedule.next_run_at)
            .is_some(),
        "the next check is shown"
    );
    token.cancel();
    within_deadline("the worker to stop", worker)
        .await
        .expect("the worker does not panic");
}

#[tokio::test]
async fn an_overlay_pass_holding_the_writer_gate_is_polled_while_its_progress_is_stored() {
    let (app, _, _, _, _) = walk_app();
    let writer_gate = Arc::new(Mutex::new(()));
    let job_runs = Arc::new(RecordingJobRunRepo::gated_on(writer_gate.clone()));
    let app = app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    let mut handle = app
        .register_job_run(overlay_pass_registration())
        .await
        .expect("the run is recorded");
    let (pass, follow) =
        tokio::sync::watch::channel(crate::overlays::PosterOverlayPassProgress::default());
    // The pass holds the gate across an await, as it does between two
    // statements of a transaction, and its counts change meanwhile: storing
    // them waits for the gate the pass still holds.
    let work = async move {
        let transaction = writer_gate.lock().await;
        pass.send_replace(crate::overlays::PosterOverlayPassProgress {
            running: true,
            total: 3,
            processed: 1,
            ..Default::default()
        });
        tokio::task::yield_now().await;
        drop(transaction);
        Ok::<_, AppError>(())
    };
    let following =
        tokio::spawn(async move { crate::overlays::follow_pass(&mut handle, follow, work).await });

    within_deadline("the pass to end", following)
        .await
        .expect("the follower does not panic")
        .expect("the pass ends cleanly");
}
