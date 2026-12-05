//! The image worker runs in a child process of the real binary. These tests
//! start that binary, provoke worker failures through its debug-only fault
//! injection, and check what the supervising lane does about each one.
//!
//! Every wait is tied to a job's result or to a lane status condition, and is
//! bounded so a missed condition fails instead of hanging.

// Fault injection exists only in debug builds of the worker.
#![cfg(debug_assertions)]

use scryer_application::{AppError, RefusalFactValue};
use scryer_infrastructure_library::images::worker::{
    BreakerConfig, FAULT_CONTENT_PREFIX, FAULT_ENV, ImageJob, InputDigest, JobSpec, Lane,
    LaneConfig, LaneStatus, SpawnFailure, WorkerLane,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// Failure bound for every wait; generous so a slow runner never reaches it.
const BOUND: Duration = Duration::from_secs(120);

const CRASHED: &str = "MEDIA_IMAGE_WORKER_CRASHED";
const TIMED_OUT: &str = "MEDIA_IMAGE_WORKER_TIMED_OUT";
const UNAVAILABLE: &str = "MEDIA_IMAGE_WORKER_UNAVAILABLE";

fn config(threads: usize, faults: Option<&str>) -> LaneConfig {
    let mut config = LaneConfig::new(
        PathBuf::from(env!("CARGO_BIN_EXE_scryer")),
        Lane::Background,
        threads,
    );
    config.job_deadline = BOUND;
    config.hello_timeout = BOUND;
    config.idle_period = Duration::from_secs(3600);
    config.respawn_gap = Duration::ZERO;
    config.memory_limit_bytes = None;
    config.breaker = BreakerConfig {
        threshold: 3,
        window: Duration::from_secs(3600),
        initial_backoff: Duration::from_secs(3600),
        max_backoff: Duration::from_secs(3600),
    };
    if let Some(faults) = faults {
        config.env = vec![(FAULT_ENV.to_string(), faults.to_string())];
    }
    config
}

/// An input that triggers the named fault; `salt` makes inputs distinct.
fn fault(name: &str, salt: &str) -> Arc<[u8]> {
    [
        FAULT_CONTENT_PREFIX,
        name.as_bytes(),
        b"\n",
        salt.as_bytes(),
    ]
    .concat()
    .into()
}

fn bytes(text: &str) -> Arc<[u8]> {
    Arc::from(text.as_bytes())
}

async fn digest(lane: &WorkerLane, input: Arc<[u8]>) -> Result<InputDigest, AppError> {
    tokio::time::timeout(BOUND, lane.digest(input))
        .await
        .expect("job finishes within the bound")
}

async fn wait_status(
    lane: &WorkerLane,
    what: &str,
    condition: impl FnMut(&LaneStatus) -> bool,
) -> LaneStatus {
    let mut status = lane.status();
    let result = tokio::time::timeout(BOUND, status.wait_for(condition))
        .await
        .unwrap_or_else(|_| panic!("lane status never reached: {what}"));
    result.expect("lane status sender alive").clone()
}

fn reason(error: &AppError) -> Option<&'static str> {
    error.reason()
}

fn fact<'a>(error: &'a AppError, key: &str) -> Option<&'a str> {
    error
        .refusal_facts()
        .iter()
        .find(|fact| fact.key == key)
        .and_then(|fact| match &fact.value {
            RefusalFactValue::Text(text) => Some(text.as_str()),
            RefusalFactValue::List(_) => None,
        })
}

#[cfg(unix)]
fn process_exists(pid: u32) -> bool {
    // Signal 0 checks existence without delivering anything.
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn digest_runs_in_a_lazily_started_worker_that_is_reused() {
    let lane = WorkerLane::new(config(2, None));
    let before = lane.status().borrow().clone();
    assert!(!before.supervisor_running);
    assert_eq!(before.spawns, 0);

    let first = digest(&lane, bytes("hello image worker")).await.unwrap();
    assert_eq!(first, InputDigest::of(b"hello image worker"));
    let second = tokio::time::timeout(
        BOUND,
        lane.submit(ImageJob::new(JobSpec::Digest, vec![bytes("again")])),
    )
    .await
    .unwrap()
    .unwrap();
    let status = lane.status().borrow().clone();
    assert_eq!(status.spawns, 1);
    assert_eq!(status.pid, Some(second.worker_pid));
    assert_ne!(second.worker_pid, std::process::id());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_aborting_job_is_refused_and_the_next_job_gets_a_new_worker() {
    let lane = WorkerLane::new(config(2, Some("content")));
    let first = tokio::time::timeout(
        BOUND,
        lane.submit(ImageJob::new(JobSpec::Digest, vec![bytes("before")])),
    )
    .await
    .unwrap()
    .unwrap();

    let error = digest(&lane, fault("abort", "1")).await.unwrap_err();
    assert_eq!(reason(&error), Some(CRASHED));
    #[cfg(unix)]
    assert_eq!(
        fact(&error, "signal"),
        Some(libc::SIGABRT.to_string().as_str())
    );
    #[cfg(unix)]
    assert!(!process_exists(first.worker_pid));

    let after = tokio::time::timeout(
        BOUND,
        lane.submit(ImageJob::new(JobSpec::Digest, vec![bytes("after")])),
    )
    .await
    .unwrap()
    .unwrap();
    assert_ne!(after.worker_pid, first.worker_pid);
    let status = lane.status().borrow().clone();
    assert_eq!((status.spawns, status.crashes), (2, 1));
    assert!(!status.breaker_open);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_input_that_crashed_a_worker_is_refused_again_without_a_new_worker() {
    let lane = WorkerLane::new(config(2, Some("content")));
    let error = digest(&lane, fault("abort", "memo")).await.unwrap_err();
    assert_eq!(reason(&error), Some(CRASHED));
    let crashed = lane.status().borrow().clone();
    assert_eq!(crashed.spawns, 1);
    assert_eq!(crashed.pid, None, "nothing is queued, so nothing restarts");

    let again = digest(&lane, fault("abort", "memo")).await.unwrap_err();
    assert_eq!(reason(&again), Some(CRASHED));
    assert_eq!(fact(&again, "previously_failed"), Some("true"));
    let status = lane.status().borrow().clone();
    assert_eq!((status.spawns, status.memo_refusals), (1, 1));

    // Different bytes of the same length are not remembered.
    let other = digest(&lane, fault("abort", "memx")).await.unwrap_err();
    assert_eq!(fact(&other, "previously_failed"), None);
    assert_eq!(lane.status().borrow().spawns, 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_jobs_are_isolated_to_find_the_one_that_crashed_the_worker() {
    let lane = WorkerLane::new(config(4, Some("content")));
    // In the first worker all three start, then the abort-at job aborts while
    // the other two are still running. Run alone, the hold jobs finish and the
    // abort-at job aborts again.
    let innocent_a = fault("hold:3", "a");
    let innocent_b = fault("hold:3", "b");
    let culprit = fault("abort-at:3", "c");
    let (a, b, c) = tokio::join!(
        digest(&lane, innocent_a.clone()),
        digest(&lane, innocent_b.clone()),
        digest(&lane, culprit),
    );
    assert_eq!(a.unwrap(), InputDigest::of(&innocent_a));
    assert_eq!(b.unwrap(), InputDigest::of(&innocent_b));
    assert_eq!(reason(&c.unwrap_err()), Some(CRASHED));
    let status = lane.status().borrow().clone();
    assert_eq!(status.crashes, 1);
    // The first worker, then one that runs the suspects alone until the
    // culprit stops it; nothing is queued after that, so nothing restarts.
    assert_eq!(status.spawns, 2);
    assert!(!status.breaker_open);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_past_its_deadline_is_refused_and_its_neighbour_is_rerun() {
    let lane = WorkerLane::new(config(2, Some("content")));
    let neighbour = fault("hold:2", "n");
    let hang = ImageJob::new(JobSpec::Digest, vec![fault("hang", "h")])
        .with_deadline(Duration::from_secs(2));
    let (held, hung) = tokio::join!(
        digest(&lane, neighbour.clone()),
        tokio::time::timeout(BOUND, lane.submit(hang)),
    );
    assert_eq!(held.unwrap(), InputDigest::of(&neighbour));
    let error = hung.expect("bounded").unwrap_err();
    assert_eq!(reason(&error), Some(TIMED_OUT));
    assert_eq!(fact(&error, "deadline_ms"), Some("2000"));
    let status = lane.status().borrow().clone();
    assert_eq!((status.timeouts, status.crashes, status.spawns), (1, 0, 2));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn workers_failing_before_their_handshake_open_the_breaker() {
    let lane = WorkerLane::new(config(2, Some("exit-before-hello")));
    let error = digest(&lane, bytes("x")).await.unwrap_err();
    assert_eq!(reason(&error), Some(UNAVAILABLE));
    assert!(matches!(
        error,
        AppError::TemporaryUnavailable {
            retry_after: Some(_),
            ..
        }
    ));
    let opened = lane.status().borrow().clone();
    assert_eq!(opened.spawns, 3);
    assert!(opened.breaker_open);
    assert_eq!(
        opened.last_spawn_failure,
        Some(SpawnFailure::ExitedBeforeHello)
    );

    let refused = digest(&lane, bytes("y")).await.unwrap_err();
    assert_eq!(reason(&refused), Some(UNAVAILABLE));
    assert_eq!(
        lane.status().borrow().spawns,
        3,
        "an open breaker starts nothing"
    );
}

async fn handshake_failure(faults: &str) -> LaneStatus {
    let mut config = config(2, Some(faults));
    config.breaker.threshold = 1;
    let lane = WorkerLane::new(config);
    let error = digest(&lane, bytes("x")).await.unwrap_err();
    assert_eq!(reason(&error), Some(UNAVAILABLE));
    lane.status().borrow().clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_worker_from_another_protocol_version_is_rejected() {
    let status = handshake_failure("wrong-version").await;
    assert_eq!(
        status.last_spawn_failure,
        Some(SpawnFailure::VersionMismatch)
    );
    assert_eq!(status.spawns, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_worker_whose_handshake_is_not_a_frame_is_rejected() {
    let status = handshake_failure("garbage-hello").await;
    assert_eq!(status.last_spawn_failure, Some(SpawnFailure::BadHandshake));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn garbage_or_oversized_output_is_charged_to_the_running_job() {
    let lane = WorkerLane::new(config(2, Some("content")));
    for name in ["garbage", "oversize"] {
        let error = digest(&lane, fault(name, "1")).await.unwrap_err();
        assert_eq!(reason(&error), Some(CRASHED), "{name}");
    }
    assert_eq!(
        digest(&lane, bytes("still fine")).await.unwrap(),
        InputDigest::of(b"still fine")
    );
    let status = lane.status().borrow().clone();
    assert_eq!((status.crashes, status.spawns), (2, 3));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_idle_worker_exits_and_the_next_job_starts_another() {
    let mut config = config(2, None);
    config.idle_period = Duration::from_millis(200);
    let lane = WorkerLane::new(config);
    let first = tokio::time::timeout(
        BOUND,
        lane.submit(ImageJob::new(JobSpec::Digest, vec![bytes("one")])),
    )
    .await
    .unwrap()
    .unwrap();
    let retired = wait_status(&lane, "idle exit", |status| {
        status.idle_exits == 1 && status.pid.is_none()
    })
    .await;
    assert_eq!(retired.crashes, 0);
    #[cfg(unix)]
    assert!(!process_exists(first.worker_pid));

    let second = tokio::time::timeout(
        BOUND,
        lane.submit(ImageJob::new(JobSpec::Digest, vec![bytes("two")])),
    )
    .await
    .unwrap()
    .unwrap();
    assert_ne!(second.worker_pid, first.worker_pid);
    assert_eq!(lane.status().borrow().spawns, 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dropping_the_lane_stops_its_worker() {
    let lane = WorkerLane::new(config(2, None));
    let output = tokio::time::timeout(
        BOUND,
        lane.submit(ImageJob::new(JobSpec::Digest, vec![bytes("one")])),
    )
    .await
    .unwrap()
    .unwrap();
    let mut status = lane.status();
    drop(lane);
    let stopped = tokio::time::timeout(BOUND, status.wait_for(|status| !status.supervisor_running))
        .await
        .expect("supervisor stops within the bound")
        .expect("final status published")
        .clone();
    assert_eq!(stopped.pid, None);
    #[cfg(unix)]
    assert!(!process_exists(output.worker_pid));
    let _ = output;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_canceled_queued_job_leaves_the_queue() {
    let lane = Arc::new(WorkerLane::new(config(1, Some("content"))));
    let occupier = tokio::spawn({
        let lane = Arc::clone(&lane);
        async move { lane.digest(fault("hang", "occupy")).await }
    });
    wait_status(&lane, "occupier started", |status| status.started == 1).await;
    let queued = tokio::spawn({
        let lane = Arc::clone(&lane);
        async move { lane.digest(bytes("never runs")).await }
    });
    wait_status(&lane, "second job queued", |status| status.queued == 1).await;
    queued.abort();
    let status = wait_status(&lane, "queue emptied", |status| status.queued == 0).await;
    assert_eq!((status.in_flight, status.started), (1, 1));
    occupier.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_that_exhausts_the_memory_limit_is_refused() {
    let mut config = config(1, Some("content"));
    config.memory_limit_bytes = Some(512 * 1024 * 1024);
    config.memory_sample_interval = Duration::from_millis(10);
    let lane = WorkerLane::new(config);
    let error = digest(&lane, fault("alloc", "1")).await.unwrap_err();
    assert_eq!(reason(&error), Some(CRASHED));
    #[cfg(target_os = "macos")]
    assert_eq!(fact(&error, "memory_limit_bytes"), Some("536870912"));
    assert_eq!(
        digest(&lane, bytes("after")).await.unwrap(),
        InputDigest::of(b"after")
    );
}
