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

    let working = changes.try_recv().expect("the walk started work");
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
