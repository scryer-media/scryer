//! Image work in a supervised child process.
//!
//! Image decoders parse untrusted bytes. A decoder fault that aborts or
//! exhausts memory in the server would take the whole server down, so image
//! jobs run in a worker: the same binary started as `scryer __image-worker`.
//! A lane owns one long-lived worker, started on the first job and retired
//! after an idle period. The lane's supervisor bounds each job with a
//! deadline, caps the worker's memory, works out which input killed a worker
//! when several were running, remembers inputs that did, and stops starting
//! workers for a while when they keep failing before doing any work.
//!
//! Nothing starts until a job is submitted: an idle server has no worker and
//! no supervisor task.

mod child;
mod frame;
mod limits;
mod memo;
mod pool;
mod protocol;

#[cfg(debug_assertions)]
pub use child::faults::{CONTENT_PREFIX as FAULT_CONTENT_PREFIX, ENV as FAULT_ENV};
pub use child::run_image_worker;
pub use frame::{MAX_INPUT_BYTES, MAX_OUTPUT_BYTES};
pub use pool::{ImageWorkerPool, LaneStatus, SpawnFailure, WorkerLane};
pub use protocol::{JobSpec, PROTOCOL_VERSION};

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// The argument that starts the binary as an image worker.
pub const WORKER_ARG: &str = "__image-worker";

/// Which worker a job runs on. Background work (scans, bulk artwork) and
/// request work (an image a user is waiting for) have separate workers, so a
/// backlog of one never delays the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lane {
    Background,
    Request,
}

impl Lane {
    pub(crate) fn as_arg(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Request => "request",
        }
    }

    pub(crate) fn from_arg(value: &str) -> Option<Self> {
        match value {
            "background" => Some(Self::Background),
            "request" => Some(Self::Request),
            _ => None,
        }
    }
}

/// When the lane stops starting workers after repeated failures that no job
/// explains (the worker dies before its handshake, or with nothing running).
#[derive(Clone, Debug)]
pub struct BreakerConfig {
    /// Failures within `window`, with no completed job between them, that
    /// open the breaker.
    pub threshold: usize,
    pub window: Duration,
    /// How long the breaker stays open the first time; each reopening
    /// without a completed job in between doubles it, up to `max_backoff`.
    pub initial_backoff: Duration,
    pub max_backoff: Duration,
}

impl Default for BreakerConfig {
    fn default() -> Self {
        Self {
            threshold: 3,
            window: Duration::from_secs(60),
            initial_backoff: Duration::from_secs(30),
            max_backoff: Duration::from_secs(600),
        }
    }
}

/// One lane's settings. Tests shorten the periods; production uses
/// [`LaneConfig::new`].
#[derive(Clone, Debug)]
pub struct LaneConfig {
    pub executable: PathBuf,
    pub lane: Lane,
    /// Jobs the worker runs at once.
    pub threads: usize,
    /// How long a started job may run before its worker is stopped.
    pub job_deadline: Duration,
    /// How long a new worker may take to complete its handshake.
    pub hello_timeout: Duration,
    /// How long a worker with nothing to do stays alive.
    pub idle_period: Duration,
    /// Least time between a failed worker and the next start.
    pub respawn_gap: Duration,
    pub breaker: BreakerConfig,
    /// Cap on one worker's memory. `None` leaves it uncapped.
    pub memory_limit_bytes: Option<u64>,
    /// Where the kernel cannot enforce the cap (macOS), how often the
    /// supervisor reads the worker's footprint while jobs are running.
    pub memory_sample_interval: Duration,
    /// Inputs remembered as having crashed or hung a worker.
    pub poison_memo_capacity: usize,
    /// Extra environment for the worker process.
    pub env: Vec<(String, String)>,
}

impl LaneConfig {
    /// Production settings for `lane` running `threads` jobs at once.
    pub fn new(executable: PathBuf, lane: Lane, threads: usize) -> Self {
        Self {
            executable,
            lane,
            threads,
            job_deadline: match lane {
                Lane::Background => Duration::from_secs(60),
                Lane::Request => Duration::from_secs(30),
            },
            hello_timeout: Duration::from_secs(30),
            idle_period: Duration::from_secs(120),
            respawn_gap: Duration::from_millis(250),
            breaker: BreakerConfig::default(),
            memory_limit_bytes: default_memory_limit_bytes(threads),
            memory_sample_interval: Duration::from_millis(250),
            poison_memo_capacity: 4096,
            env: Vec::new(),
        }
    }
}

/// The binary to start as a worker: the running server's own executable.
/// On Linux `/proc/self/exe` keeps working after a package upgrade replaces
/// the file on disk.
pub fn default_executable() -> std::io::Result<PathBuf> {
    if cfg!(target_os = "linux") {
        Ok(PathBuf::from("/proc/self/exe"))
    } else {
        std::env::current_exe()
    }
}

/// Memory one worker may use: a fixed baseline plus, per job thread, a
/// sixteenth of the memory available to the server with half again as slack.
/// `None` when the host's memory cannot be read.
pub fn default_memory_limit_bytes(threads: usize) -> Option<u64> {
    const BASELINE: u64 = 256 * 1024 * 1024;
    let available = scryer_application::host_memory::memory_available_to_process_bytes()?;
    let per_thread = available / 16;
    let per_thread = per_thread.saturating_add(per_thread / 2);
    Some(BASELINE.saturating_add(per_thread.saturating_mul(threads as u64)))
}

/// A job to run on a worker.
#[derive(Clone, Debug)]
pub struct ImageJob {
    pub spec: JobSpec,
    pub inputs: Vec<Arc<[u8]>>,
    /// Overrides the lane's deadline for this job.
    pub deadline: Option<Duration>,
}

impl ImageJob {
    pub fn new(spec: JobSpec, inputs: Vec<Arc<[u8]>>) -> Self {
        Self {
            spec,
            inputs,
            deadline: None,
        }
    }

    pub fn with_deadline(mut self, deadline: Duration) -> Self {
        self.deadline = Some(deadline);
        self
    }
}

/// What a worker returned for a job.
#[derive(Clone, Debug)]
pub struct ImageJobOutput {
    pub meta: serde_json::Value,
    pub blobs: Vec<Vec<u8>>,
    /// The worker process that ran the job.
    pub worker_pid: u32,
}

/// Length and BLAKE3 digest of an input, as a worker computed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputDigest {
    pub len: u64,
    pub blake3_hex: String,
}

impl InputDigest {
    /// The digest computed in this process, for comparison.
    pub fn of(bytes: &[u8]) -> Self {
        Self {
            len: bytes.len() as u64,
            blake3_hex: blake3::hash(bytes).to_hex().to_string(),
        }
    }

    pub(crate) fn from_meta(meta: &serde_json::Value) -> Option<Self> {
        Some(Self {
            len: meta.get("len")?.as_u64()?,
            blake3_hex: meta.get("blake3")?.as_str()?.to_string(),
        })
    }
}
