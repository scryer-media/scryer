//! An import's job run: its streams report their progress to the run, and
//! the run's cancel reaches the import's streams at the stop points they
//! already have.

use super::*;
use crate::import_workflow::job_run::{ImportJobRun, ImportRunEnd, ImportRunStart};

fn app_with_recorded_runs() -> (AppUseCase, Arc<RecordingJobRunRepo>) {
    let harness = bootstrap_media_request_app();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = harness
        .app
        .with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    (app, job_runs)
}

fn owner() -> User {
    library_permission_user_with_grants("import-run-owner", &[])
}

fn start(owner: &User) -> ImportRunStart {
    ImportRunStart {
        job_key: JobKey::DownloadImport,
        trigger_source: JobTriggerSource::Manual,
        owner_user_id: Some(owner.id.clone()),
        title_id: Some("title-synthetic".to_string()),
    }
}

async fn stream_of(app: &AppUseCase, import_id: &str) -> crate::services::ActiveImportStreamHandle {
    app.runtime
        .imports
        .active_streams
        .register(
            import_id,
            "library-synthetic",
            MediaFacet::Movie,
            Path::new("/srv/fixture-media/downloads/sample.mkv"),
            Path::new("/srv/fixture-media/library/sample.mkv"),
        )
        .await
}

#[tokio::test]
async fn an_import_run_carries_its_streams_progress() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let run = ImportJobRun::start(&app, "import-progress", start(&owner))
        .await
        .expect("the run is recorded");
    let run_id = run.run_id().to_string();
    let stored = job_runs.get_job_run(&run_id).await.unwrap().unwrap();
    assert_eq!(stored.job_key, JobKey::DownloadImport);
    assert_eq!(stored.status, JobRunStatus::Running);
    assert_eq!(stored.actor_user_id.as_deref(), Some(owner.id.as_str()));
    assert_eq!(
        stored.activity.subject.title_id.as_deref(),
        Some("title-synthetic")
    );

    let first = stream_of(&app, "import-progress").await;
    let second = stream_of(&app, "import-progress").await;
    let other = stream_of(&app, "another-import").await;
    let tracker = &app.runtime.jobs.job_run_tracker;
    let progress_now = || async {
        tracker
            .active_run(&run_id)
            .await
            .expect("the run is active")
            .activity
            .progress
    };
    let copying = scryer_domain::ImportTransferPhase::Copying;

    first.update_transfer(copying, 0, 4_096).await;
    let progress = progress_now().await;
    assert_eq!(progress.done, Some(0));
    assert_eq!(progress.total, Some(4_096));
    assert_eq!(progress.unit, Some(JobProgressUnit::Bytes));
    assert_eq!(progress.phase.as_deref(), Some("COPYING"));

    // The run counts every stream of the import, and only of the import.
    second.update_transfer(copying, 512, 1_024).await;
    other.update_transfer(copying, 2_048, 8_192).await;
    let progress = progress_now().await;
    assert_eq!(progress.done, Some(512));
    assert_eq!(progress.total, Some(5_120));

    // The phase is the phase of the stream that is working.
    first.update_transfer(copying, 4_096, 4_096).await;
    first.mark_finalizing().await;
    let progress = progress_now().await;
    assert_eq!(progress.done, Some(4_608));
    assert_eq!(progress.phase.as_deref(), Some("FINALIZING"));

    // A stream that ended still counts.
    first.finish().await;
    second.update_transfer(copying, 1_024, 1_024).await;
    let progress = progress_now().await;
    assert_eq!(progress.done, Some(5_120));
    assert_eq!(progress.total, Some(5_120));
    assert_eq!(progress.phase.as_deref(), Some("COPYING"));
    // Progress is held in memory until the run ends.
    assert!(
        job_runs
            .get_job_run(&run_id)
            .await
            .unwrap()
            .unwrap()
            .activity
            .progress
            .is_empty()
    );
    second.finish().await;
    other.finish().await;

    run.finish(ImportRunEnd {
        status: JobRunStatus::Completed,
        summary_text: Some("imported".to_string()),
        stopped_by_cancel: false,
    })
    .await;
    // The end stores the run's last progress with its outcome.
    let ended = job_runs.get_job_run(&run_id).await.unwrap().unwrap();
    assert_eq!(ended.status, JobRunStatus::Completed);
    assert_eq!(ended.activity.progress.done, Some(5_120));
    assert_eq!(ended.activity.progress.total, Some(5_120));
    assert_eq!(ended.activity.progress.unit, Some(JobProgressUnit::Bytes));
    assert_eq!(ended.activity.progress.phase.as_deref(), Some("COPYING"));
    assert!(tracker.active_run(&run_id).await.is_none());
}

#[tokio::test]
async fn cancelling_an_import_run_stops_its_streams_where_they_can_stop() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let run = ImportJobRun::start(&app, "import-cancel", start(&owner))
        .await
        .expect("the run is recorded");
    let run_id = run.run_id().to_string();
    let queued = stream_of(&app, "import-cancel").await;
    let finalizing = stream_of(&app, "import-cancel").await;
    finalizing.mark_finalizing().await;
    let other = stream_of(&app, "another-import").await;

    let cancelling = app.cancel_job_run(&owner, &run_id).await.unwrap();

    assert_eq!(cancelling.status, JobRunStatus::Cancelling);
    assert!(queued.cancellation_token().is_cancelled());
    assert!(
        !finalizing.cancellation_token().is_cancelled(),
        "a stream past its last stop point finishes"
    );
    assert!(!other.cancellation_token().is_cancelled());
    // A stream the import starts after the cancel stops at its queued point.
    let later = stream_of(&app, "import-cancel").await;
    assert!(later.cancellation_token().is_cancelled());

    // The import records a cancelled import as skipped.
    run.finish(ImportRunEnd {
        status: JobRunStatus::Completed,
        summary_text: Some("skipped".to_string()),
        stopped_by_cancel: true,
    })
    .await;
    let ended = job_runs.get_job_run(&run_id).await.unwrap().unwrap();
    assert_eq!(ended.status, JobRunStatus::Cancelled);
    // Once the run ended, the import's streams start as they always did.
    let after = stream_of(&app, "import-cancel").await;
    assert!(!after.cancellation_token().is_cancelled());
    for stream in [queued, finalizing, other, later, after] {
        stream.finish().await;
    }
}

#[test]
fn a_manual_import_pass_ends_its_run_by_the_status_it_leaves() {
    for (status, run_status) in [
        (ImportStatus::Completed, JobRunStatus::Completed),
        (ImportStatus::Skipped, JobRunStatus::Completed),
        (ImportStatus::Failed, JobRunStatus::Failed),
        (ImportStatus::Pending, JobRunStatus::Warning),
        (ImportStatus::Processing, JobRunStatus::Warning),
    ] {
        let end = ImportRunEnd::from_manual(&status);
        assert_eq!(end.status, run_status, "{status:?}");
        assert_eq!(end.summary_text.as_deref(), Some(status.as_str()));
    }
}

#[test]
fn an_import_error_ends_its_run_failed_unless_it_waits_for_the_operator() {
    let cancelled = ImportRunEnd::from_error(&AppError::Canceled("stopped".to_string()));
    assert_eq!(cancelled.status, JobRunStatus::Failed);
    assert!(cancelled.stopped_by_cancel);
    let failed = ImportRunEnd::from_error(&AppError::Repository("store down".to_string()));
    assert_eq!(failed.status, JobRunStatus::Failed);
    assert!(!failed.stopped_by_cancel);
}
