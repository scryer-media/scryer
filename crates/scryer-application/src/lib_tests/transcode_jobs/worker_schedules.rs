//! Workers with schedules of their own: which one a job goes to, what waits,
//! and what a window's end does to the job that runs in it.

use chrono::{DateTime, Local, TimeZone, Utc};
use scryer_domain::ScheduleWeekday;

use super::*;
use crate::transcoding::schedule::{TranscodeSchedule, TranscodeWindow};
use crate::transcoding::worker_schedule::{
    WorkerSchedule, WorkerScheduleInput, WorkerScheduleMode, WorkerScheduleRefusal,
};

/// `hour` on a winter Wednesday, local time: no clock change is near.
fn at(hour: u32) -> DateTime<Utc> {
    Local
        .with_ymd_and_hms(2026, 1, 14, hour, 0, 0)
        .single()
        .expect("the time exists once")
        .with_timezone(&Utc)
}

/// Every day from `start` to `end`.
fn daily(start: u32, end: u32) -> TranscodeSchedule {
    TranscodeSchedule {
        windows: vec![TranscodeWindow {
            days: vec![
                ScheduleWeekday::Monday,
                ScheduleWeekday::Tuesday,
                ScheduleWeekday::Wednesday,
                ScheduleWeekday::Thursday,
                ScheduleWeekday::Friday,
                ScheduleWeekday::Saturday,
                ScheduleWeekday::Sunday,
            ],
            start_local: format!("{start:02}:00"),
            end_local: format!("{end:02}:00"),
        }],
    }
}

fn own(start: u32, end: u32) -> WorkerScheduleInput {
    WorkerScheduleInput {
        mode: WorkerScheduleMode::OwnWindows,
        schedule: daily(start, end),
    }
}

fn mode(mode: WorkerScheduleMode) -> WorkerScheduleInput {
    WorkerScheduleInput {
        mode,
        ..WorkerScheduleInput::default()
    }
}

impl Fixture {
    fn clock(&self, hour: u32) {
        self.app.transcode_queue().set_schedule_now(at(hour));
    }

    async fn schedule(&self, worker: &str, input: WorkerScheduleInput) {
        self.app
            .set_transcode_worker_schedule(&self.admin, worker, input)
            .await
            .expect("schedule saved");
    }

    async fn instance(&self, paused: bool, schedule: TranscodeSchedule) {
        self.app
            .update_transcode_settings(&self.admin, TranscodeSettings { paused, schedule })
            .await
            .expect("settings saved");
    }

    /// One pass, and when it wants to run again.
    async fn pass_until(&self) -> Option<DateTime<Utc>> {
        self.app
            .transcode_dispatch_pass()
            .await
            .expect("dispatch pass")
    }
}

#[tokio::test]
async fn a_job_goes_only_to_a_worker_in_its_window() {
    let f = fixture();
    f.clock(12);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let nas = f.worker("Spare nas", software_worker()).await;
    let media = f.worker("Media server", software_worker()).await;
    f.schedule(&nas, own(11, 14)).await;
    f.schedule(&media, own(14, 20)).await;
    let first = f.queue(&f.media_file("file-a").await, &profile).await;
    let second = f.queue(&f.media_file("file-b").await, &profile).await;

    assert_eq!(f.pass_until().await, Some(at(14)), "the next edge of any");
    assert_eq!(f.job(&first.id).await.worker_id.as_ref(), Some(&nas));
    assert_eq!(f.job(&second.id).await.state, TranscodeJobState::Queued);
    assert_eq!(
        f.waiting_for(&second).await,
        Some(refusal::JobReason::WaitingForFreeWorker.code().to_string()),
        "a worker in its window is busy"
    );

    // One window ends as the other begins: the job that ran is stopped and
    // keeps its place, so it goes to the worker whose window opened.
    f.clock(14);
    f.pass().await;
    assert!(f.link.was_stopped(&nas, &first.id));
    assert!(
        f.app.transcode_queue().take_ring().await,
        "a round follows the stop"
    );
    f.pass().await;
    let moved = f.job(&first.id).await;
    assert_eq!(moved.state, TranscodeJobState::Running);
    assert_eq!(moved.worker_id.as_ref(), Some(&media));
}

#[tokio::test]
async fn jobs_wait_for_the_first_window_when_every_worker_is_outside() {
    let f = fixture();
    f.clock(9);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let nas = f.worker("Spare nas", software_worker()).await;
    let media = f.worker("Media server", software_worker()).await;
    f.schedule(&nas, own(16, 18)).await;
    f.schedule(&media, own(11, 14)).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;

    assert_eq!(f.pass_until().await, Some(at(11)));
    assert_eq!(
        f.waiting_for(&job).await,
        Some(refusal::JobReason::WaitingForSchedule.code().to_string())
    );
    assert_eq!(f.pass_until().await, Some(at(11)), "an idle pass keeps it");

    f.clock(11);
    f.pass().await;
    assert_eq!(f.job(&job.id).await.worker_id.as_ref(), Some(&media));
}

#[tokio::test]
async fn a_worker_with_no_schedule_follows_the_instance() {
    let f = fixture();
    f.clock(12);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    f.instance(false, daily(11, 14)).await;
    let running = f.queue(&f.media_file("file-a").await, &profile).await;
    let queued = f.queue(&f.media_file("file-b").await, &profile).await;
    assert_eq!(f.pass_until().await, Some(at(14)));
    assert_eq!(f.job(&running.id).await.state, TranscodeJobState::Running);

    f.clock(15);
    for _ in 0..2 {
        f.pass().await;
        let held = f.job(&running.id).await;
        assert_eq!(held.state, TranscodeJobState::Paused);
        assert_eq!(
            held.reason.as_ref().map(|reason| reason.code()),
            Some(refusal::JobReason::PausedBySchedule.code())
        );
    }
    assert!(f.link.was_stopped(&worker, &running.id));
    assert_eq!(
        f.waiting_for(&queued).await,
        Some(refusal::JobReason::WaitingForSchedule.code().to_string())
    );

    // Always allowed is a choice of its own, not the lack of a schedule.
    f.schedule(&worker, mode(WorkerScheduleMode::Always)).await;
    assert_eq!(f.pass_until().await, None, "nothing changes on its own");
    let resumed = f.job(&running.id).await;
    assert_eq!(resumed.state, TranscodeJobState::Running);
    assert_eq!(resumed.run, 2);

    f.schedule(&worker, mode(WorkerScheduleMode::FollowInstance))
        .await;
    f.pass().await;
    assert_eq!(f.job(&running.id).await.state, TranscodeJobState::Paused);
}

#[tokio::test]
async fn a_job_no_open_worker_can_run_stays_paused_until_its_window() {
    let f = fixture();
    f.clock(12);
    let profile = f.profile("Software", TranscodeHardware::CpuOnly).await;
    let software = f.worker("Software", software_worker()).await;
    let hardware = f.worker("Hardware", hardware_only_worker()).await;
    f.schedule(&software, own(11, 14)).await;
    f.schedule(&hardware, mode(WorkerScheduleMode::Always))
        .await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.worker_id.as_ref(), Some(&software));

    f.clock(15);
    let gpu = f.profile("Hardware", TranscodeHardware::PreferGpu).await;
    let waiting = f.queue(&f.media_file("file-b").await, &profile).await;
    let other = f.queue(&f.media_file("file-c").await, &gpu).await;
    for _ in 0..3 {
        f.pass().await;
        let held = f.job(&job.id).await;
        assert_eq!(held.state, TranscodeJobState::Paused);
        assert_eq!(
            held.reason.as_ref().map(|reason| reason.code()),
            Some(refusal::JobReason::PausedBySchedule.code())
        );
    }
    assert_eq!(
        f.waiting_for(&waiting).await,
        Some(refusal::JobReason::WaitingForSchedule.code().to_string())
    );
    assert_eq!(
        f.job(&other.id).await.worker_id.as_ref(),
        Some(&hardware),
        "a job behind it goes to the worker in its window"
    );

    f.clock(11);
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);
}

#[tokio::test]
async fn the_pause_switch_holds_a_worker_that_is_always_allowed() {
    let f = fixture();
    f.clock(12);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    f.schedule(&worker, mode(WorkerScheduleMode::Always)).await;
    f.instance(true, TranscodeSchedule::default()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    assert_eq!(f.pass_until().await, None);
    assert_eq!(
        f.waiting_for(&job).await,
        Some(refusal::JobReason::WaitingForPauseSwitch.code().to_string())
    );
}

#[tokio::test]
async fn a_failed_pass_is_not_kept_for_a_worker_outside_its_window() {
    let f = fixture();
    f.clock(12);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let first = f.worker("First", software_worker()).await;
    let second = f.worker("Second", software_worker()).await;
    f.schedule(&second, own(20, 22)).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let running = f.job(&job.id).await;
    assert_eq!(running.worker_id.as_ref(), Some(&first));

    let answer = f
        .app
        .transcode_pass_ended(
            &first,
            &job.id,
            running.run,
            pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED"),
        )
        .await
        .expect("answered");
    assert!(
        matches!(answer, TranscodeRunAnswer::Start { run: 2, .. }),
        "the only worker in its window runs it again: {answer:?}"
    );
}

#[tokio::test]
async fn setting_a_schedule_takes_the_workers_own_permission() {
    let f = fixture();
    let worker = f.worker("Only", software_worker()).await;
    let with = |permission| {
        let mut user = test_admin_user();
        user.authorization.app = AppPermissionMask::from_permissions([permission]);
        user
    };
    let set = async |user: &User, id: &str, input: WorkerScheduleInput| {
        f.app.set_transcode_worker_schedule(user, id, input).await
    };
    let always = || mode(WorkerScheduleMode::Always);
    let catalog = with(AppPermission::ManageCatalogSettings);
    let system = with(AppPermission::ManageSystemSettings);
    let other = with(AppPermission::ManageUsers);

    let saved = set(&catalog, &worker, always()).await.expect("allowed");
    assert_eq!(saved.schedule, WorkerSchedule::Always);
    assert!(matches!(
        set(&other, &worker, always()).await,
        Err(AppError::UnauthorizedReason { .. })
    ));

    // The local worker and SSH hosts are the system's.
    set(&system, "local", own(1, 5)).await.expect("allowed");
    for id in ["local", "ssh:synthetic-missing"] {
        assert!(
            matches!(
                set(&catalog, id, always()).await,
                Err(AppError::UnauthorizedReason { .. })
            ),
            "{id}"
        );
    }

    let gone = set(&catalog, "synthetic-missing", always())
        .await
        .expect_err("no such worker");
    assert_eq!(
        gone.reason(),
        Some(crate::transcoding::workers::refusal::WorkerReason::NotFound.code())
    );
    let gone = set(&system, "ssh:synthetic-missing", always())
        .await
        .expect_err("no such host");
    assert_eq!(
        gone.reason(),
        Some(crate::transcoding::ssh_hosts::refusal::SshHostReason::NotFound.code())
    );

    let refused = set(&catalog, &worker, mode(WorkerScheduleMode::OwnWindows))
        .await
        .expect_err("own windows need one");
    assert_eq!(
        refused.validation_reason(),
        Some(WorkerScheduleRefusal::NoWindows.code())
    );
    assert_eq!(
        f.app
            .transcode_worker_schedules()
            .await
            .expect("read")
            .of(&worker)
            .schedule,
        WorkerSchedule::Always,
        "a refused save changes nothing"
    );
}
