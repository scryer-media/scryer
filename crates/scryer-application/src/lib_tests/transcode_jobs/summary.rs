//! The queue at a glance: how many jobs are in each state, what they wait
//! for, which run, how many runs failed and how many workers are connected.

use super::*;
use crate::transcoding::jobs::{
    TranscodeJobCounts, TranscodeJobStage, TranscodeWaitingCount, TranscodeWaitingFor,
};
use crate::transcoding::workers::TranscodeWorkerCounts;

/// `count` jobs of their own files, in queue order.
async fn queued(f: &Fixture, count: usize) -> Vec<TranscodeJob> {
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut jobs = Vec::new();
    for index in 0..count {
        let file = f.media_file(&format!("file-{index}")).await;
        jobs.push(f.queue(&file, &profile).await);
    }
    jobs
}

async fn counts(f: &Fixture) -> TranscodeJobCounts {
    f.app.transcode_job_counts(&f.admin).await.expect("counts")
}

fn waits(waiting_for: TranscodeWaitingFor, jobs: u64) -> TranscodeWaitingCount {
    TranscodeWaitingCount { waiting_for, jobs }
}

fn user_with(permission: AppPermission) -> User {
    let mut user = test_admin_user();
    user.authorization.app = AppPermissionMask::from_permissions([permission]);
    user
}

#[tokio::test]
async fn the_counts_follow_each_job_and_group_what_the_queued_ones_wait_for() {
    let f = fixture();
    assert_eq!(counts(&f).await, TranscodeJobCounts::default());

    let jobs = queued(&f, 5).await;
    f.app
        .pause_transcode_job(&f.admin, &jobs[4].id)
        .await
        .expect("paused");
    let before = counts(&f).await;
    assert_eq!((before.running, before.queued, before.paused), (0, 4, 1));

    f.worker("Only", software_worker()).await;
    f.pass().await;
    let after = counts(&f).await;
    assert_eq!((after.running, after.queued, after.paused), (1, 3, 1));
    assert_eq!(
        after.waiting,
        vec![
            waits(TranscodeWaitingFor::EarlierJobs, 2),
            waits(TranscodeWaitingFor::FreeWorker, 1),
        ],
        "most jobs first"
    );
}

#[test]
fn every_waiting_code_has_its_own_variant() {
    use crate::transcoding::availability;

    let codes: Vec<&str> = refusal::JobReason::CODES
        .iter()
        .chain(availability::refusal::AvailabilityReason::CODES)
        .copied()
        .filter(|code| {
            code.contains("WAITING")
                || *code == availability::refusal::AvailabilityReason::DisabledByEnvironment.code()
        })
        .collect();
    assert!(codes.len() >= 18, "{codes:?}");
    let read = |code: &str| {
        refusal::TranscodeReason::parse(code)
            .map_or(TranscodeWaitingFor::Unknown, TranscodeWaitingFor::of)
    };
    let mut seen = HashSet::new();
    for code in codes {
        let waiting_for = read(code);
        assert_ne!(waiting_for, TranscodeWaitingFor::Unknown, "{code}");
        assert!(seen.insert(waiting_for), "{code} shares {waiting_for:?}");
    }
    for other in [
        "",
        "TRANSCODE_JOB_SOMETHING_NEW",
        refusal::JobReason::PausedByOperator.code(),
    ] {
        assert_eq!(read(other), TranscodeWaitingFor::Unknown);
    }
}

#[tokio::test]
async fn the_running_jobs_are_bounded_and_say_what_they_do() {
    let f = fixture();
    let jobs = queued(&f, 3).await;
    f.worker("First", software_worker()).await;
    f.worker("Second", software_worker()).await;
    f.pass().await;

    let running = f
        .app
        .running_transcode_jobs(&f.admin, None)
        .await
        .expect("running");
    let ids: HashSet<String> = running.iter().map(|job| job.id.clone()).collect();
    assert_eq!(
        ids,
        HashSet::from([jobs[0].id.clone(), jobs[1].id.clone()]),
        "the job that waits is not listed"
    );
    for job in &running {
        assert_eq!(job.stage, TranscodeJobStage::Encoding);
        assert_eq!(job.job_run_id, f.job(&job.id).await.job_run_id);
        assert!(job.progress.is_some());
    }
    for limit in [0, 1] {
        let bounded = f
            .app
            .running_transcode_jobs(&f.admin, Some(limit))
            .await
            .expect("running");
        assert_eq!(bounded, running[..1], "the same first job every time");
    }
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_disc_read_is_in_neither_the_counts_nor_the_running_jobs() {
    let f = fixture();
    queue_disc_read(&f).await;
    assert_eq!(counts(&f).await, TranscodeJobCounts::default());
    f.pass().await;
    assert_eq!(
        f.job("read-job").await.state,
        TranscodeJobState::Running,
        "the read runs"
    );
    assert_eq!(counts(&f).await, TranscodeJobCounts::default());
    assert!(
        f.app
            .running_transcode_jobs(&f.admin, None)
            .await
            .expect("running")
            .is_empty()
    );
}

#[tokio::test]
async fn failed_runs_count_until_they_are_dismissed() {
    let f = fixture();
    let jobs = queued(&f, 1).await;
    f.worker("Only", software_worker()).await;
    f.pass().await;
    let run_id = f.job(&jobs[0].id).await.job_run_id.expect("started");
    let failed = async || {
        f.app
            .count_failed_transcode_runs(&f.admin)
            .await
            .expect("count")
    };
    assert_eq!(failed().await, 0, "a running job has not failed");

    f.job_runs
        .runs
        .lock()
        .await
        .iter_mut()
        .filter(|run| run.id == run_id)
        .for_each(|run| run.status = JobRunStatus::Failed);
    assert_eq!(failed().await, 1);
    f.app
        .dismiss_failed_job_runs(&f.admin, &[run_id])
        .await
        .expect("dismissed");
    assert_eq!(failed().await, 0);
}

#[tokio::test]
async fn only_enrolled_workers_count_as_online_or_offline() {
    let f = fixture();
    let workers = async || {
        f.app
            .count_transcode_workers(&f.admin)
            .await
            .expect("workers")
    };
    f.app
        .register_transcode_worker(&f.admin, "Not enrolled", None)
        .await
        .expect("registered");
    assert_eq!(workers().await, TranscodeWorkerCounts::default());

    let first = f.worker("First", software_worker()).await;
    f.worker("Second", software_worker()).await;
    let expected = |online, offline| TranscodeWorkerCounts { online, offline };
    assert_eq!(workers().await, expected(2, 0));
    f.link.disconnect(&first);
    assert_eq!(workers().await, expected(1, 1));
}

#[tokio::test]
async fn each_number_needs_the_permission_of_the_page_it_sums_up() {
    let f = fixture();
    let system = user_with(AppPermission::ManageSystemSettings);
    let catalog = user_with(AppPermission::ManageCatalogSettings);

    assert!(f.app.transcode_job_counts(&system).await.is_ok());
    assert!(f.app.running_transcode_jobs(&system, None).await.is_ok());
    assert!(f.app.count_failed_transcode_runs(&system).await.is_ok());
    assert!(f.app.count_transcode_workers(&catalog).await.is_ok());

    let denied = [
        f.app.transcode_job_counts(&catalog).await.err(),
        f.app.running_transcode_jobs(&catalog, None).await.err(),
        f.app.count_failed_transcode_runs(&catalog).await.err(),
        f.app.count_transcode_workers(&system).await.err(),
    ];
    for error in denied {
        assert!(
            matches!(
                error,
                Some(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
            ),
            "{error:?}"
        );
    }
}
