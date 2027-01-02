//! Cancel, pause and resume through a run's controls: who may use them, what
//! each one refuses, and what reaches the run's hooks.

use super::*;
use crate::domain_events::DomainEventActor;
use std::sync::Mutex as StdMutex;

/// Hooks that record which controls reached them.
#[derive(Default)]
struct RecordingHooks {
    calls: StdMutex<Vec<&'static str>>,
}

impl RecordingHooks {
    fn calls(&self) -> Vec<&'static str> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait::async_trait]
impl JobRunControlHooks for RecordingHooks {
    async fn cancel(&self) -> AppResult<()> {
        self.calls.lock().unwrap().push("cancel");
        Ok(())
    }

    async fn pause(&self) -> AppResult<()> {
        self.calls.lock().unwrap().push("pause");
        Ok(())
    }

    async fn resume(&self) -> AppResult<()> {
        self.calls.lock().unwrap().push("resume");
        Ok(())
    }
}

fn app_with_recorded_runs() -> (AppUseCase, Arc<RecordingJobRunRepo>) {
    let harness = bootstrap_media_request_app();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = harness
        .app
        .with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    (app, job_runs)
}

fn owner() -> User {
    library_permission_user_with_grants("run-owner", &[])
}

fn stranger() -> User {
    library_permission_user_with_grants("run-stranger", &[])
}

fn registration(run_id: &str, owner: &User) -> JobRunRegistration {
    JobRunRegistration::new(
        JobKey::Housekeeping,
        JobTriggerSource::Manual,
        DomainEventActor::from(owner),
    )
    .run_id(run_id)
    .owner(Some(owner.id.clone()))
}

fn reason_of<T: std::fmt::Debug>(result: AppResult<T>) -> Option<&'static str> {
    result.expect_err("the control is refused").reason()
}

#[tokio::test]
async fn the_owner_cancels_a_run_and_it_moves_to_cancelling() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let hooks = Arc::new(RecordingHooks::default());
    let handle = app
        .register_job_run(registration("control-owner-cancel", &owner).cancel_hooks(hooks.clone()))
        .await
        .unwrap();

    let run = app
        .cancel_job_run(&owner, "control-owner-cancel")
        .await
        .unwrap();

    assert_eq!(run.status, JobRunStatus::Cancelling);
    assert!(handle.cancellation().is_cancelled());
    assert!(handle.is_cancel_requested());
    assert_eq!(hooks.calls(), vec!["cancel"]);
    assert_eq!(
        job_runs
            .get_job_run("control-owner-cancel")
            .await
            .unwrap()
            .unwrap()
            .status,
        JobRunStatus::Cancelling
    );

    // A second cancel changes nothing.
    app.cancel_job_run(&owner, "control-owner-cancel")
        .await
        .unwrap();
    assert_eq!(hooks.calls(), vec!["cancel"]);

    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn only_the_owner_or_a_system_settings_manager_may_control_a_run() {
    let (app, _) = app_with_recorded_runs();
    let owner = owner();
    let handle = app
        .register_job_run(registration("control-permission", &owner).cancellable())
        .await
        .unwrap();

    assert_eq!(
        reason_of(app.cancel_job_run(&stranger(), "control-permission").await),
        Some(crate::JobsReason::RunControlDenied.code())
    );
    assert!(!handle.cancellation().is_cancelled());

    let run = app
        .cancel_job_run(&test_admin_user(), "control-permission")
        .await
        .unwrap();
    assert_eq!(run.status, JobRunStatus::Cancelling);

    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn only_a_system_settings_manager_may_cancel_the_shared_list_sync_run() {
    let (app, _) = app_with_recorded_runs();
    let owner = owner();
    let handle = app
        .register_job_run(
            JobRunRegistration::new(
                JobKey::ListSync,
                JobTriggerSource::Manual,
                DomainEventActor::from(&owner),
            )
            .run_id("control-list-sync")
            .owner(Some(owner.id.clone()))
            .cancellable(),
        )
        .await
        .unwrap();

    // The user who started it may not stop it for everyone else.
    assert_eq!(
        reason_of(app.cancel_job_run(&owner, "control-list-sync").await),
        Some(crate::JobsReason::RunSharedCancelDenied.code())
    );
    assert!(!handle.cancellation().is_cancelled());

    let run = app
        .cancel_job_run(&test_admin_user(), "control-list-sync")
        .await
        .unwrap();
    assert_eq!(run.status, JobRunStatus::Cancelling);
    assert!(handle.cancellation().is_cancelled());

    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn an_owner_sees_the_runs_they_may_cancel_and_no_one_elses() {
    let (app, _) = app_with_recorded_runs();
    let owner = owner();
    let mut handles = Vec::new();
    for (run_id, job_key) in [
        ("visible-search", JobKey::InteractiveReleaseSearch),
        ("visible-warmup", JobKey::ExternalImportWarmup),
        ("visible-download-import", JobKey::DownloadImport),
        ("visible-manual-import", JobKey::ManualImport),
        ("visible-location", JobKey::LocationOperation),
        ("visible-scan", JobKey::LibraryScanSeries),
    ] {
        let registration = JobRunRegistration::new(
            job_key,
            JobTriggerSource::Manual,
            DomainEventActor::from(&owner),
        )
        .run_id(run_id)
        .owner(Some(owner.id.clone()))
        .cancellable();
        handles.push(app.register_job_run(registration).await.unwrap());
    }

    let mut seen = app
        .active_job_runs(&owner)
        .await
        .unwrap()
        .into_iter()
        .map(|run| run.id)
        .collect::<Vec<_>>();
    seen.sort();
    assert_eq!(
        seen,
        vec![
            "visible-download-import",
            "visible-location",
            "visible-manual-import",
            "visible-scan",
            "visible-search",
            "visible-warmup",
        ]
    );
    assert!(app.active_job_runs(&stranger()).await.unwrap().is_empty());

    for handle in handles {
        handle
            .finish(JobRunOutcome::Cancelled {
                summary_text: None,
                summary_json: None,
            })
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn controls_a_run_did_not_declare_are_refused() {
    let (app, _) = app_with_recorded_runs();
    let owner = owner();
    let handle = app
        .register_job_run(registration("control-undeclared", &owner))
        .await
        .unwrap();

    assert_eq!(
        reason_of(app.cancel_job_run(&owner, "control-undeclared").await),
        Some(crate::JobsReason::RunNotCancellable.code())
    );
    assert_eq!(
        reason_of(app.pause_job_run(&owner, "control-undeclared").await),
        Some(crate::JobsReason::RunNotPausable.code())
    );
    assert_eq!(
        reason_of(app.cancel_job_run(&owner, "control-no-such-run").await),
        Some(crate::JobsReason::RunNotActive.code())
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
async fn a_pausable_run_pauses_resumes_and_cancels_from_paused() {
    let (app, _) = app_with_recorded_runs();
    let owner = owner();
    let hooks = Arc::new(RecordingHooks::default());
    let handle = app
        .register_job_run(registration("control-pause", &owner).pause_hooks(hooks.clone()))
        .await
        .unwrap();

    assert_eq!(
        reason_of(app.resume_job_run(&owner, "control-pause").await),
        Some(crate::JobsReason::RunNotPaused.code())
    );
    let paused = app.pause_job_run(&owner, "control-pause").await.unwrap();
    assert_eq!(paused.status, JobRunStatus::Paused);
    assert!(paused.controls.pausable);
    let resumed = app.resume_job_run(&owner, "control-pause").await.unwrap();
    assert_eq!(resumed.status, JobRunStatus::Running);

    app.pause_job_run(&owner, "control-pause").await.unwrap();
    let cancelling = app.cancel_job_run(&owner, "control-pause").await.unwrap();
    assert_eq!(cancelling.status, JobRunStatus::Cancelling);
    // Paused work runs again so it can reach the cancel.
    assert_eq!(
        hooks.calls(),
        vec!["pause", "resume", "pause", "resume", "cancel"]
    );
    assert_eq!(
        reason_of(app.pause_job_run(&owner, "control-pause").await),
        Some(crate::JobsReason::RunCancelRequested.code())
    );

    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}

/// Hooks whose pause or resume lets a cancel of the same run in while it
/// runs, the way a cancel from another request can.
struct CancelDuringHook {
    app: std::sync::OnceLock<AppUseCase>,
    run_id: &'static str,
    cancel_during: &'static str,
    calls: StdMutex<Vec<&'static str>>,
}

impl CancelDuringHook {
    fn new(run_id: &'static str, cancel_during: &'static str) -> Self {
        Self {
            app: std::sync::OnceLock::new(),
            run_id,
            cancel_during,
            calls: StdMutex::default(),
        }
    }

    async fn record(&self, call: &'static str) {
        self.calls.lock().unwrap().push(call);
        if call == self.cancel_during {
            let app = self.app.get().expect("the app is set before controls run");
            assert!(app.request_job_run_cancel(self.run_id).await.unwrap());
        }
    }

    fn calls(&self) -> Vec<&'static str> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait::async_trait]
impl JobRunControlHooks for CancelDuringHook {
    async fn cancel(&self) -> AppResult<()> {
        self.calls.lock().unwrap().push("cancel");
        Ok(())
    }

    async fn pause(&self) -> AppResult<()> {
        self.record("pause").await;
        Ok(())
    }

    async fn resume(&self) -> AppResult<()> {
        self.record("resume").await;
        Ok(())
    }
}

async fn assert_cancelling(app: &AppUseCase, job_runs: &RecordingJobRunRepo, run_id: &str) {
    assert_eq!(
        app.runtime
            .jobs
            .job_run_tracker
            .active_run(run_id)
            .await
            .unwrap()
            .status,
        JobRunStatus::Cancelling
    );
    assert_eq!(
        job_runs.get_job_run(run_id).await.unwrap().unwrap().status,
        JobRunStatus::Cancelling
    );
}

#[tokio::test]
async fn a_cancel_during_a_pause_holds_and_the_work_runs_on_to_reach_it() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let hooks = Arc::new(CancelDuringHook::new("control-race-pause", "pause"));
    hooks.app.set(app.clone()).ok();
    let handle = app
        .register_job_run(registration("control-race-pause", &owner).pause_hooks(hooks.clone()))
        .await
        .unwrap();

    assert_eq!(
        reason_of(app.pause_job_run(&owner, "control-race-pause").await),
        Some(crate::JobsReason::RunCancelRequested.code())
    );

    assert_cancelling(&app, &job_runs, "control-race-pause").await;
    assert!(handle.cancellation().is_cancelled());
    assert_eq!(hooks.calls(), vec!["pause", "cancel", "resume"]);
    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn a_cancel_during_a_resume_holds() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let hooks = Arc::new(CancelDuringHook::new("control-race-resume", "resume"));
    hooks.app.set(app.clone()).ok();
    let handle = app
        .register_job_run(registration("control-race-resume", &owner).pause_hooks(hooks.clone()))
        .await
        .unwrap();
    app.pause_job_run(&owner, "control-race-resume")
        .await
        .unwrap();

    assert_eq!(
        reason_of(app.resume_job_run(&owner, "control-race-resume").await),
        Some(crate::JobsReason::RunCancelRequested.code())
    );

    assert_cancelling(&app, &job_runs, "control-race-resume").await;
    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn no_control_status_replaces_cancelling() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let handle = app
        .register_job_run(registration("control-held-cancel", &owner).cancellable())
        .await
        .unwrap();
    app.cancel_job_run(&owner, "control-held-cancel")
        .await
        .unwrap();

    let tracker = &app.runtime.jobs.job_run_tracker;
    for status in [JobRunStatus::Paused, JobRunStatus::Running] {
        assert_eq!(
            tracker
                .set_control_status("control-held-cancel", status)
                .await,
            Some(JobRunStatus::Cancelling)
        );
        assert!(
            !job_runs
                .update_job_run_control_status("control-held-cancel", status)
                .await
                .unwrap()
        );
    }
    assert_cancelling(&app, &job_runs, "control-held-cancel").await;
    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn a_cancelled_housekeeping_run_keeps_the_report_of_what_it_finished() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let handle = app
        .register_job_run(registration("control-housekeeping-partial", &owner).cancellable())
        .await
        .unwrap();
    app.cancel_job_run(&owner, "control-housekeeping-partial")
        .await
        .unwrap();

    crate::test_wait::within_deadline(
        "the cancelled housekeeping run to end",
        app.run_job_run_with_auto_backup_outcome(handle, None),
    )
    .await
    .unwrap();

    let stored = job_runs
        .get_job_run("control-housekeeping-partial")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.status, JobRunStatus::Cancelled);
    let summary: serde_json::Value = serde_json::from_str(
        stored
            .summary_json
            .as_deref()
            .expect("the stopped pass keeps its report"),
    )
    .unwrap();
    assert_eq!(summary["orphaned_media_files"], 0);
    assert_eq!(summary["stale_history_records"], 0);
}

#[tokio::test]
async fn a_rename_progress_write_during_a_cancel_keeps_the_run_cancelling() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let handle = app
        .register_job_run(registration("control-rename-progress", &owner).cancellable())
        .await
        .unwrap();
    // The work's copy of its row still says "running" when the cancel lands.
    let mut run = handle.record().clone();
    assert_eq!(run.status, JobRunStatus::Running);
    app.cancel_job_run(&owner, "control-rename-progress")
        .await
        .unwrap();

    app.update_title_rename_progress(
        &mut run,
        crate::library_rename::TitleRenameProgress {
            status: JobRunStatus::Running,
            phase: crate::library_rename::TitleRenamePhase::Renaming,
            total: 2,
            processed: 1,
            succeeded: 1,
            failed: 0,
            files_renamed: 1,
            current_title: Some("Synthetic Title".to_string()),
        },
    )
    .await
    .unwrap();

    assert_eq!(run.status, JobRunStatus::Cancelling);
    let progress: serde_json::Value = serde_json::from_str(
        run.progress_json
            .as_deref()
            .expect("the progress is recorded"),
    )
    .unwrap();
    assert_eq!(progress["status"], "running");
    assert_eq!(progress["phase"], "renaming");
    assert_cancelling(&app, &job_runs, "control-rename-progress").await;
    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn a_requested_cancel_holds_over_the_works_own_tracker_update() {
    let (app, _job_runs) = app_with_recorded_runs();
    let owner = owner();
    let handle = app
        .register_job_run(registration("control-upsert-cancel", &owner).cancellable())
        .await
        .unwrap();
    app.cancel_job_run(&owner, "control-upsert-cancel")
        .await
        .unwrap();

    let tracker = &app.runtime.jobs.job_run_tracker;
    let mut update = JobRun::from_record(handle.record(), None);
    update.status = JobRunStatus::Running;
    tracker.upsert_active_run(update).await;
    assert_eq!(
        tracker
            .active_run("control-upsert-cancel")
            .await
            .unwrap()
            .status,
        JobRunStatus::Cancelling
    );
    assert_eq!(
        tracker
            .status_for_job_write("control-upsert-cancel", JobRunStatus::Running)
            .await,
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
