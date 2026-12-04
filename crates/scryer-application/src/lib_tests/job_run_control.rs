//! Cancel, pause and resume through a run's controls: who may use them, what
//! each one refuses, and what reaches the run's hooks.

use super::*;
use crate::domain_events::DomainEventActor;
use crate::error_reasons::jobs as reasons;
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
        Some(reasons::RUN_CONTROL_DENIED)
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
async fn controls_a_run_did_not_declare_are_refused() {
    let (app, _) = app_with_recorded_runs();
    let owner = owner();
    let handle = app
        .register_job_run(registration("control-undeclared", &owner))
        .await
        .unwrap();

    assert_eq!(
        reason_of(app.cancel_job_run(&owner, "control-undeclared").await),
        Some(reasons::RUN_NOT_CANCELLABLE)
    );
    assert_eq!(
        reason_of(app.pause_job_run(&owner, "control-undeclared").await),
        Some(reasons::RUN_NOT_PAUSABLE)
    );
    assert_eq!(
        reason_of(app.cancel_job_run(&owner, "control-no-such-run").await),
        Some(reasons::RUN_NOT_ACTIVE)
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
        Some(reasons::RUN_NOT_PAUSED)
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
        Some(reasons::RUN_CANCEL_REQUESTED)
    );

    handle
        .finish(JobRunOutcome::Cancelled {
            summary_text: None,
            summary_json: None,
        })
        .await
        .unwrap();
}
