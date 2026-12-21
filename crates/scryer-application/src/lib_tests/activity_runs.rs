//! Runs recorded beside work that has its own lifecycle: a backup restore
//! attempt and an import-source read. Each run carries the id of the work it
//! records and ends with that work's outcome.

use super::*;
use crate::{
    ExternalImportMonitorWarmupProgressSnapshot, ExternalImportMonitorWarmupStatus, RestoreJobKind,
    RestoreJobPhase, RestoreRun,
};

fn app_with_recorded_runs() -> (AppUseCase, Arc<RecordingJobRunRepo>) {
    let harness = bootstrap_media_request_app();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = harness
        .app
        .with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    (app, job_runs)
}

async fn stored(job_runs: &RecordingJobRunRepo, run_id: &str) -> JobRunRecord {
    job_runs
        .get_job_run(run_id)
        .await
        .unwrap()
        .expect("the run is stored")
}

async fn ended(job_runs: &RecordingJobRunRepo, run_id: &str) -> JobRunRecord {
    wait_for("the run to end", || async {
        job_runs
            .get_job_run(run_id)
            .await
            .unwrap()
            .filter(|record| record.status.is_terminal())
    })
    .await
}

#[tokio::test]
async fn a_restore_attempt_run_carries_the_attempt_id_and_ends_finished() {
    let (app, job_runs) = app_with_recorded_runs();
    let mut run = RestoreRun::start(&app, "restore-attempt-synthetic")
        .await
        .expect("the run is recorded");
    let record = stored(&job_runs, "restore-attempt-synthetic").await;
    assert_eq!(record.job_key, JobKey::BackupRestore);
    assert_eq!(record.status, JobRunStatus::Running);

    run.phase(RestoreJobPhase::Inspecting).await;
    let shown = app
        .runtime
        .jobs
        .job_run_tracker
        .active_run("restore-attempt-synthetic")
        .await
        .expect("the run is active")
        .activity
        .progress;
    assert_eq!(shown.phase.as_deref(), Some("INSPECTING"));

    run.succeeded(RestoreJobKind::Inspect).await;
    let record = stored(&job_runs, "restore-attempt-synthetic").await;
    assert_eq!(record.status, JobRunStatus::Completed);
    assert_eq!(
        record.summary_text.as_deref(),
        Some("The backup was checked and can be restored")
    );
}

#[tokio::test]
async fn a_failed_restore_attempt_ends_its_run_failed_with_the_error() {
    let (app, job_runs) = app_with_recorded_runs();
    let run = RestoreRun::start(&app, "restore-attempt-failing")
        .await
        .expect("the run is recorded");
    run.failed(&AppError::Validation(
        "synthetic restore failure".to_string(),
    ))
    .await;
    let record = stored(&job_runs, "restore-attempt-failing").await;
    assert_eq!(record.status, JobRunStatus::Failed);
    assert!(
        record
            .error_text
            .as_deref()
            .is_some_and(|text| text.contains("synthetic restore failure")),
        "{record:?}"
    );
}

async fn begin_read(app: &AppUseCase, owner: &User, session_id: &str) {
    let begin = app
        .runtime
        .imports
        .external_import_warmup_orchestrator
        .begin(
            &owner.id,
            "fingerprint-synthetic",
            ExternalImportMonitorWarmupProgressSnapshot::new(session_id.to_string()),
        )
        .await;
    assert!(begin.created);
    app.record_external_import_warmup_run(owner.id.clone(), session_id.to_string());
}

async fn registered(job_runs: &RecordingJobRunRepo, run_id: &str) -> JobRunRecord {
    wait_for("the run to be recorded", || async {
        job_runs.get_job_run(run_id).await.unwrap()
    })
    .await
}

#[tokio::test]
async fn an_import_source_read_run_ends_with_the_reads_counts() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = library_permission_user_with_grants("warmup-owner", &[]);
    begin_read(&app, &owner, "warmup-session-done").await;
    let record = registered(&job_runs, "warmup-session-done").await;
    assert_eq!(record.job_key, JobKey::ExternalImportWarmup);
    assert_eq!(record.actor_user_id.as_deref(), Some(owner.id.as_str()));

    let mut done =
        ExternalImportMonitorWarmupProgressSnapshot::new("warmup-session-done".to_string());
    done.status = ExternalImportMonitorWarmupStatus::Completed;
    done.matched_movie_count = 3;
    done.matched_series_count = 2;
    assert!(
        app.runtime
            .imports
            .external_import_warmup_orchestrator
            .update("warmup-session-done", done)
            .await
    );

    let record = ended(&job_runs, "warmup-session-done").await;
    assert_eq!(record.status, JobRunStatus::Completed);
    assert_eq!(
        record.summary_text.as_deref(),
        Some("matched 3 movies and 2 series")
    );
}

#[tokio::test]
async fn cancelling_an_import_source_read_run_cancels_the_read() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = library_permission_user_with_grants("warmup-cancel-owner", &[]);
    begin_read(&app, &owner, "warmup-session-cancel").await;
    registered(&job_runs, "warmup-session-cancel").await;

    app.cancel_job_run(&owner, "warmup-session-cancel")
        .await
        .expect("the owner can cancel the run");

    let record = ended(&job_runs, "warmup-session-cancel").await;
    assert_eq!(record.status, JobRunStatus::Cancelled);
    let read = app
        .runtime
        .imports
        .external_import_warmup_orchestrator
        .snapshot(&owner.id, "warmup-session-cancel")
        .await
        .expect("the session is kept");
    assert_eq!(read.status, ExternalImportMonitorWarmupStatus::Canceled);
}

#[tokio::test]
async fn a_restore_drain_ends_an_import_source_read_run_cancelled() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = library_permission_user_with_grants("warmup-drain-owner", &[]);
    begin_read(&app, &owner, "warmup-session-drain").await;
    registered(&job_runs, "warmup-session-drain").await;

    // A restore drains the workers; whether it then fails or restarts, the
    // run is not left open.
    app.restore_coordinator().shutdown_workers.cancel();

    let record = ended(&job_runs, "warmup-session-drain").await;
    assert_eq!(record.status, JobRunStatus::Cancelled);
    assert_eq!(
        record.summary_text.as_deref(),
        Some("stopped following the read for a backup restore")
    );
    assert!(
        app.runtime
            .jobs
            .job_run_tracker
            .control_entry("warmup-session-drain")
            .await
            .is_none(),
        "the run holds no controls after the drain"
    );
}
