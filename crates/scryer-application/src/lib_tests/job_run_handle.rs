//! A run registered through the handle: it is stored, tracked with its
//! controls and announced; its progress is held in memory and stored at a
//! bounded rate; and it ends with a typed outcome, or as abandoned when its
//! handle is dropped first.

use super::*;
use crate::domain_events::DomainEventActor;

struct Fixture {
    harness: MediaRequestTestHarness,
    app: AppUseCase,
    job_runs: Arc<RecordingJobRunRepo>,
}

fn fixture() -> Fixture {
    let harness = bootstrap_media_request_app();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = harness
        .app
        .with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    Fixture {
        harness,
        app,
        job_runs,
    }
}

fn registration(run_id: &str) -> JobRunRegistration {
    JobRunRegistration::new(
        JobKey::Housekeeping,
        JobTriggerSource::Manual,
        DomainEventActor::system(),
    )
    .run_id(run_id)
    .owner(Some("owner-one".to_string()))
    .cancellable()
}

/// Waits for this run to be broadcast in a state `matches` accepts.
async fn next_run_state(
    runs: &mut tokio::sync::broadcast::Receiver<JobRun>,
    run_id: &str,
    what: &str,
    matches: impl Fn(&JobRun) -> bool,
) -> JobRun {
    within_deadline(what, async {
        loop {
            let run = runs.recv().await.expect("job run events stay open");
            if run.id == run_id && matches(&run) {
                return run;
            }
        }
    })
    .await
}

async fn stored(job_runs: &RecordingJobRunRepo, run_id: &str) -> JobRunRecord {
    job_runs
        .get_job_run(run_id)
        .await
        .unwrap()
        .expect("the run is stored")
}

fn some_progress(done: i64) -> JobRunProgress {
    JobRunProgress {
        done: Some(done),
        total: Some(10),
        unit: Some(JobProgressUnit::Items),
        phase: Some("SWEEPING".to_string()),
        ..JobRunProgress::default()
    }
}

#[tokio::test]
async fn registering_stores_tracks_and_announces_the_run_with_its_controls() {
    let Fixture {
        harness,
        app,
        job_runs,
    } = fixture();

    let handle = app
        .register_job_run(registration("handle-registers"))
        .await
        .unwrap();

    assert_eq!(
        stored(&job_runs, "handle-registers").await.status,
        JobRunStatus::Running
    );
    let tracked = app
        .runtime
        .jobs
        .job_run_tracker
        .active_run("handle-registers")
        .await
        .expect("the run is tracked");
    assert_eq!(
        tracked.controls,
        JobRunControls {
            cancellable: true,
            pausable: false,
        }
    );
    assert!(
        harness
            .domain_events
            .events
            .lock()
            .await
            .iter()
            .any(|event| matches!(
                &event.payload,
                DomainEventPayload::JobRunStarted(data) if data.run_id == "handle-registers"
            ))
    );
    handle
        .finish(JobRunOutcome::Finished {
            summary_text: None,
            summary_json: None,
            library_scan_progress: None,
            status: None,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn progress_reaches_the_tracker_every_time_and_the_store_at_a_bounded_rate() {
    let Fixture { app, job_runs, .. } = fixture();
    let mut handle = app
        .register_job_run(registration("handle-progress"))
        .await
        .unwrap();

    handle.set_progress(some_progress(1)).await;
    handle.set_progress(some_progress(2)).await;

    let tracked = app
        .runtime
        .jobs
        .job_run_tracker
        .active_run("handle-progress")
        .await
        .unwrap();
    assert_eq!(tracked.activity.progress, some_progress(2));
    // The first report is stored; the next one inside the interval is not.
    assert_eq!(
        stored(&job_runs, "handle-progress").await.activity.progress,
        some_progress(1)
    );

    handle
        .finish(JobRunOutcome::Finished {
            summary_text: None,
            summary_json: None,
            library_scan_progress: None,
            status: None,
        })
        .await
        .unwrap();
    assert_eq!(
        stored(&job_runs, "handle-progress").await.activity.progress,
        some_progress(2),
        "the end stores the latest progress"
    );
}

#[tokio::test]
async fn a_cancelled_outcome_ends_the_run_cancelled_with_its_reason() {
    let Fixture { app, job_runs, .. } = fixture();
    let handle = app
        .register_job_run(registration("handle-cancelled"))
        .await
        .unwrap();

    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();

    let run = stored(&job_runs, "handle-cancelled").await;
    assert_eq!(run.status, JobRunStatus::Cancelled);
    assert_eq!(
        run.activity.outcome_reason.as_deref(),
        Some(crate::error_reasons::jobs::RUN_CANCELLED)
    );
    assert!(
        app.runtime
            .jobs
            .job_run_tracker
            .active_run("handle-cancelled")
            .await
            .is_none()
    );
}

#[tokio::test]
async fn a_dropped_handle_ends_its_run_as_abandoned() {
    let Fixture { app, job_runs, .. } = fixture();
    let mut runs = app.runtime.jobs.job_run_tracker.subscribe();
    let handle = app
        .register_job_run(registration("handle-dropped"))
        .await
        .unwrap();

    drop(handle);

    let ended = next_run_state(&mut runs, "handle-dropped", "abandoned run ends", |run| {
        run.status.is_terminal()
    })
    .await;
    assert_eq!(ended.status, JobRunStatus::Failed);
    assert_eq!(
        stored(&job_runs, "handle-dropped")
            .await
            .activity
            .outcome_reason
            .as_deref(),
        Some(crate::error_reasons::jobs::RUN_ABANDONED)
    );
}

#[tokio::test]
async fn a_released_handle_leaves_the_end_to_its_owner() {
    let Fixture { app, job_runs, .. } = fixture();
    let handle = app
        .register_job_run(registration("handle-released"))
        .await
        .unwrap();

    handle.release();

    // Still active: the code it was released to ends it.
    assert!(
        app.runtime
            .jobs
            .job_run_tracker
            .active_run("handle-released")
            .await
            .is_some()
    );
    assert_eq!(
        stored(&job_runs, "handle-released").await.status,
        JobRunStatus::Running
    );
}

#[tokio::test]
async fn the_tracker_keeps_a_control_status_over_a_progress_update() {
    let Fixture { app, .. } = fixture();
    let handle = app
        .register_job_run(registration("handle-control-held"))
        .await
        .unwrap();
    let tracker = &app.runtime.jobs.job_run_tracker;

    tracker
        .set_control_status("handle-control-held", JobRunStatus::Cancelling)
        .await;
    let mut running = JobRun::from_record(handle.record(), None);
    running.status = JobRunStatus::Running;
    tracker.upsert_active_run(running).await;

    assert_eq!(
        tracker
            .active_run("handle-control-held")
            .await
            .unwrap()
            .status,
        JobRunStatus::Cancelling
    );
    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}
