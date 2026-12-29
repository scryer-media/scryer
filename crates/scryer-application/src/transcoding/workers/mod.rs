//! Remote transcode workers, as Scryer records them.
//!
//! An administrator registers a worker by name and receives a single-use
//! enrolment token, shown once and stored only as its BLAKE3 hash with an
//! expiry, together with the enrolment string the worker is given when the
//! link is listening. The link itself is a transport adapter: it calls the
//! use cases here to find a worker by its key, enrol one with a token, record
//! its check-ins and heartbeats and pass on its logs, and it implements
//! [`TranscodeWorkerConnections`] so that revoking or removing a worker ends
//! its live connections and the list shows which workers are connected.
//!
//! Workers are kept until an administrator removes them. When the link uses
//! an enrolment token it burns it rather than deleting it: the token is tied
//! to the identity key that used it, so a worker whose welcome was lost can
//! present the same key and token again. A token issued to a paired worker
//! ([`pairing`]) is tied to its key from the start. Tokens are deleted when their worker
//! is revoked or removed, and by housekeeping once they expire.

pub mod capabilities;
pub mod capabilities_from_link;
pub mod check_in;
pub mod ffmpeg;
pub mod listener;
pub mod metrics;
pub mod pairing;
pub mod parked;
pub mod refusal;
pub mod release;

use crate::transcoding::started_workers::is_started_worker_id;
use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use base64_simd::URL_SAFE_NO_PAD;
use chrono::{DateTime, Duration, Utc};
use tokio::sync::Mutex;
use tracing::{info, warn};

pub use capabilities::{StoredWorkerCapabilities, WorkerCapabilities};
pub use check_in::{FfmpegSource, PassFields, WorkerCheckIn};
pub use ffmpeg::{
    FfmpegRelease, MIN_FFMPEG_RELEASE, WorkerProblem, ffmpeg_floor_problem, ffmpeg_meets_floor,
};
pub use metrics::{
    LatestWorkerMetrics, MAX_DIAGNOSTICS_WORKER_SAMPLES, WorkerMetricBucket, WorkerMetricKind,
    WorkerMetricSample, WorkerMetricsHub, WorkerMetricsSnapshot,
};
pub use parked::{
    DISPATCH_PARKED_JOB_LIMIT, MAX_DIAGNOSTICS_PARKED_JOBS, ParkStored, ParkedJob, ParkedJobReport,
    ParkedJobState, dispatch_refusal_reason, worker_accepts_dispatch,
};
pub use release::{
    Answered, LINK_PROTOCOL_VERSION, LatestRelease, LatestReleaseLookup, LatestWorkerRelease,
    MAX_WORKER_VERSION_LEN, MIN_LINK_PROTOCOL_VERSION, WorkerProtocolRange, WorkerReleaseLookup,
    WorkerVersionStanding, version_standing,
};

use crate::transcoding::local_ffmpeg;
use crate::transcoding::local_worker::LocalWorkerExit;
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

/// The longest a worker's name may be, in characters.
pub const MAX_NAME_CHARS: usize = 64;
/// The most workers an instance may hold.
pub const MAX_WORKERS: usize = 256;
/// How long an enrolment token can be used.
pub const ENROLMENT_TOKEN_LIFETIME: Duration = Duration::hours(24);
/// Marks an enrolment token so it is recognisable when pasted.
pub const ENROLMENT_TOKEN_PREFIX: &str = "sctw_";
const ENROLMENT_TOKEN_BYTES: usize = 32;
/// The size of Scryer's link identity seed.
pub const LINK_SEED_BYTES: usize = 32;

/// Where a worker is in enrolment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerEnrolment {
    /// Registered; its token has not been used.
    Awaiting,
    /// The worker presented its token and its identity key.
    Enrolled,
}

impl WorkerEnrolment {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Awaiting => "awaiting",
            Self::Enrolled => "enrolled",
        }
    }

    pub fn from_stored(value: &str) -> Option<Self> {
        match value {
            "awaiting" => Some(Self::Awaiting),
            "enrolled" => Some(Self::Enrolled),
            _ => None,
        }
    }
}

/// A registered worker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeWorker {
    pub id: String,
    pub name: String,
    pub enrolment: WorkerEnrolment,
    /// When the enrolment token stops working; `None` once enrolled.
    pub enrolment_expires_at: Option<DateTime<Utc>>,
    /// The worker's public identity key, base64, once enrolled.
    pub public_key: Option<String>,
    pub created_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
    pub worker_version: Option<String>,
    /// The newest link protocol the worker speaks.
    pub protocol_version: Option<i64>,
    /// The oldest link protocol the worker speaks.
    pub protocol_min_version: Option<i64>,
    pub current_run_id: Option<String>,
    /// The release of the ffmpeg the worker chose at its last check-in;
    /// `None` when it reported none.
    pub ffmpeg_release: Option<FfmpegRelease>,
    /// Where the worker's ffmpeg came from at its last check-in.
    pub ffmpeg_source: FfmpegSource,
    pub check_in: Option<WorkerCheckIn>,
    /// The CPU threads the worker gives a pass's software work.
    pub cpu_threads: crate::transcoding::threads::ExecutorThreads,
}

/// What a check-in changes on a worker's record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerCheckInRecord {
    pub at: DateTime<Utc>,
    pub worker_version: Option<String>,
    pub protocol_version: Option<i64>,
    pub protocol_min_version: Option<i64>,
    pub current_run_id: Option<String>,
    pub ffmpeg_release: Option<FfmpegRelease>,
    pub ffmpeg_source: FfmpegSource,
    /// The bounded check-in as stored JSON.
    pub check_in_json: String,
}

/// A worker's state as the list shows it, from stored facts only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerStatus {
    Revoked,
    AwaitingEnrolment,
    EnrolmentExpired,
    NeverConnected,
    Seen,
}

/// A worker with its status, version standing and the problems Scryer finds
/// in its check-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeWorkerView {
    pub worker: TranscodeWorker,
    pub status: WorkerStatus,
    pub standing: WorkerVersionStanding,
    /// Problems Scryer judged from the check-in. The worker's own reports are
    /// in its check-in's health problems.
    pub problems: Vec<WorkerProblem>,
    /// Whether the worker may be given jobs: it has checked in, its link
    /// protocol is one Scryer speaks, its first probes have ended, its
    /// ffmpeg meets [`MIN_FFMPEG_RELEASE`], and it is not paused on its
    /// machine. A worker that may not stays listed.
    pub takes_jobs: bool,
    /// Whether the link holds a connection from it now.
    pub connected: bool,
    /// Bytes of disc reads a connected worker keeps on its scratch to go on
    /// with; they make way for a job that needs the room.
    pub scratch_kept_bytes: u64,
    /// How many parked jobs Scryer holds for it, released ones not counted;
    /// `None` when they were not counted for this view.
    pub parked_jobs: Option<usize>,
    /// Whether the dispatcher set the worker aside after it failed
    /// [`crate::transcoding::jobs::WORKER_FAILED_PASS_LIMIT`] passes in
    /// a row across different jobs. It clears when the worker checks in.
    pub parked_for_failures: bool,
}

impl TranscodeWorkerView {
    /// The reason the dispatcher gives this worker no jobs, if it does:
    /// set aside after failed passes, or [`worker_accepts_dispatch`]'s
    /// refusal; `None` also when its parked jobs were not counted.
    pub fn dispatch_refusal_reason(&self) -> Option<refusal::WorkerReason> {
        if self.parked_for_failures {
            return Some(refusal::WorkerReason::ParkedAfterFailedPasses);
        }
        self.parked_jobs.and_then(dispatch_refusal_reason)
    }

    /// Whether the worker takes jobs, or would once it is resumed on its
    /// machine.
    pub(crate) fn takes_jobs_unpaused(&self) -> bool {
        takes_jobs_unpaused(self.status, &self.standing, &self.worker)
    }

    /// Whether the dispatcher gives the worker jobs, or would once it is
    /// resumed on its machine: it takes them, was not revoked and is not set
    /// aside.
    pub(crate) fn given_jobs_unpaused(&self) -> bool {
        self.takes_jobs_unpaused()
            && self.worker.revoked_at.is_none()
            && self.dispatch_refusal_reason().is_none()
    }
}

/// The workers and the newest release they are judged against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeWorkers {
    pub workers: Vec<TranscodeWorkerView>,
    pub latest_release: LatestWorkerRelease,
    /// The listener the workers connect to.
    pub link: listener::LinkListener,
}

/// How many enrolled workers have a connection now, and how many do not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TranscodeWorkerCounts {
    pub online: u64,
    pub offline: u64,
}

/// A newly registered worker and its enrolment token. The token is returned
/// here once and never again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisteredTranscodeWorker {
    pub worker: TranscodeWorkerView,
    pub enrolment_token: String,
    /// What the worker is given to enrol: Scryer's link address, the
    /// fingerprint of its link key and the token. `None` while the link is
    /// not listening or no address is known to give.
    pub enrolment_string: Option<String>,
}

/// What enrolling with a token came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkerEnrolOutcome {
    /// The worker with this id now holds the key. Also the answer when the
    /// same key presents the same token again.
    Enrolled(String),
    /// No such token, or its worker was revoked.
    TokenUnknown,
    /// The token was used by another key, or that key belongs to another
    /// worker.
    TokenUsed,
    TokenExpired,
}

/// What a connected worker last said in its heartbeat that changes between
/// check-ins.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkerLiveStatus {
    pub scratch_total_bytes: Option<u64>,
    pub scratch_free_bytes: Option<u64>,
    pub scratch_below_floor: bool,
    /// Bytes of disc reads kept on its scratch to be sent again. They are
    /// already missing from `scratch_free_bytes`.
    pub scratch_kept_bytes: u64,
    pub scratch_write_test: check_in::ScratchWriteTest,
    pub health_problems: Vec<check_in::WorkerHealth>,
    /// Jobs the worker parked since its state folder was made.
    pub parked_total: u64,
}

impl WorkerLiveStatus {
    /// [`WorkerCheckIn::is_paused`] as last reported.
    pub fn is_paused(&self) -> bool {
        self.health_problems
            .contains(&check_in::WorkerHealth::Paused)
    }
}

/// A worker the link holds a connection for, as kept in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveTranscodeWorker {
    /// When it last checked in or sent a heartbeat.
    pub last_seen_at: DateTime<Utc>,
    /// Its last heartbeat's status; `None` before the first one.
    pub status: Option<WorkerLiveStatus>,
    /// Whether a connection's check-in said it runs trials of Expert
    /// arguments.
    pub trials: bool,
}

/// Storage for workers and their enrolment tokens.
#[async_trait]
pub trait TranscodeWorkerRepository: Send + Sync {
    /// Every worker, by name, at most [`MAX_WORKERS`].
    async fn list(&self) -> AppResult<Vec<TranscodeWorker>>;
    async fn count(&self) -> AppResult<usize>;
    async fn get(&self, id: &str) -> AppResult<Option<TranscodeWorker>>;
    /// Store a worker with its enrolment token's hash. Refuses a taken name
    /// and a full instance.
    async fn create(&self, worker: TranscodeWorker, token_hash: String) -> AppResult<()> {
        self.create_for_key(worker, token_hash, None).await
    }
    /// [`Self::create`], with a token only the identity key of fingerprint
    /// `bound_key` can use, when one is given.
    async fn create_for_key(
        &self,
        worker: TranscodeWorker,
        token_hash: String,
        bound_key: Option<String>,
    ) -> AppResult<()>;
    async fn rename(&self, id: &str, name: &str) -> AppResult<()>;
    /// Set the worker's thread setting. Refuses an unknown id.
    async fn set_cpu_threads(
        &self,
        id: &str,
        threads: crate::transcoding::threads::ExecutorThreads,
    ) -> AppResult<()>;
    /// Mark the worker revoked and delete its enrolment tokens.
    async fn revoke(&self, id: &str, at: DateTime<Utc>) -> AppResult<()>;
    /// Delete the worker and its enrolment tokens.
    async fn remove(&self, id: &str) -> AppResult<()>;
    async fn record_check_in(&self, id: &str, record: WorkerCheckInRecord) -> AppResult<()>;
    /// Delete enrolment tokens that expired before `now`; returns how many.
    async fn delete_expired_enrolment_tokens(&self, now: DateTime<Utc>) -> AppResult<u64>;
    /// The worker whose identity key has this fingerprint, revoked or not.
    async fn get_by_key_fingerprint(&self, fingerprint: &str)
    -> AppResult<Option<TranscodeWorker>>;
    /// Use an enrolment token: check it is issued, unexpired and unused, or
    /// burned by this same key; burn it; and give its worker the key, all in
    /// one transaction. `public_key` is base64.
    async fn enrol(
        &self,
        token_hash: &str,
        key_fingerprint: &str,
        public_key: &str,
        now: DateTime<Utc>,
    ) -> AppResult<WorkerEnrolOutcome>;
    /// Write a connected worker's last heartbeat.
    async fn record_heartbeat(&self, id: &str, at: DateTime<Utc>) -> AppResult<()>;
    /// Scryer's link identity seed: the stored one, or `candidate` stored
    /// now when there is none. Two callers racing get the same seed.
    async fn link_identity_seed(&self, candidate: String) -> AppResult<String>;

    /// Store a parked job, or take the same report again. A report for a job
    /// whose row was released parks it again. Returns whether anything
    /// changed.
    async fn record_parked_job(&self, job: ParkedJob) -> AppResult<ParkStored>;
    /// How many parked jobs the worker holds, released ones not counted.
    async fn parked_job_count(&self, worker_id: &str) -> AppResult<usize>;
    /// [`Self::parked_job_count`] for every worker holding one, in one read.
    async fn parked_job_counts(&self) -> AppResult<HashMap<String, usize>>;
    /// A page of the worker's parked jobs, released ones left out, newest
    /// first and then by job id.
    async fn list_parked_jobs(
        &self,
        worker_id: &str,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<ParkedJob>>;
    /// Parked jobs across all workers, released ones left out, by worker and
    /// then newest first; at most `limit`. For the diagnostics bundle.
    async fn recent_parked_jobs(&self, limit: usize) -> AppResult<Vec<ParkedJob>>;
    /// Mark a parked job released. Returns false when the worker holds no
    /// unreleased parked job with this id.
    async fn release_parked_job(
        &self,
        worker_id: &str,
        job_id: &str,
        at: DateTime<Utc>,
    ) -> AppResult<bool>;
    /// The worker's parked-job rows, released or not, at most `limit`.
    async fn parked_job_states(
        &self,
        worker_id: &str,
        limit: usize,
    ) -> AppResult<Vec<ParkedJobState>>;
    /// Delete these released rows of the worker, in one statement per chunk.
    async fn delete_released_parked_jobs(
        &self,
        worker_id: &str,
        job_ids: &[String],
    ) -> AppResult<()>;

    /// Keep the worker's capabilities document, replacing the one held,
    /// unless the held one has the same digest. Returns whether it wrote.
    async fn record_capabilities(
        &self,
        worker_id: &str,
        capabilities: StoredWorkerCapabilities,
        at: DateTime<Utc>,
    ) -> AppResult<bool>;
    /// The stored capabilities documents of these workers, by worker id.
    /// Workers with none are left out.
    async fn capabilities_for(&self, worker_ids: &[String]) -> AppResult<HashMap<String, String>>;
}

/// The accepting side of the link, as the use cases see it.
#[async_trait]
pub trait TranscodeWorkerConnections: Send + Sync {
    /// End the worker's live connections, and any that open from a
    /// handshake already under way.
    async fn end_connections(&self, worker_id: &str);

    /// Where the listener workers connect to stands, and each change of it.
    fn listener(&self) -> tokio::sync::watch::Receiver<listener::LinkListener> {
        tokio::sync::watch::channel(listener::LinkListener::Off).1
    }

    /// The `host:port` a worker is told to dial: the one the environment
    /// names, else `reached_by` with the port the link listens on. `None`
    /// while the link is not listening, or when neither says a host.
    fn link_address(&self, reached_by: Option<&listener::LinkHost>) -> Option<String> {
        let _ = reached_by;
        None
    }

    /// The enrolment string for `token`, or `None` when
    /// [`Self::link_address`] is.
    fn enrolment_string(
        &self,
        token: &str,
        reached_by: Option<&listener::LinkHost>,
    ) -> Option<String> {
        let _ = (token, reached_by);
        None
    }

    /// Workers with a live connection, by worker id.
    fn live(&self) -> HashMap<String, LiveTranscodeWorker> {
        HashMap::new()
    }

    /// Latest optical report from each worker with an open control stream.
    fn optical_workers(&self) -> Vec<crate::optical::inventory::OpticalWorker> {
        Vec::new()
    }

    /// Tell every worker with disc reading on the key files it is handed:
    /// `files` to each worker not in `disabled`, none to those that are.
    fn announce_optical_key_files(
        &self,
        _files: &[scryer_transcode_link::keys::KeyFile],
        _disabled: &std::collections::BTreeSet<String>,
    ) {
    }

    /// Hand every connected worker that takes one the MakeMKV registration
    /// key `offer` says it is to hold, and withdraw it from the others.
    fn announce_makemkv_key(&self, _offer: &crate::optical::makemkv_key::MakeMkvKeyOffer) {}

    /// The key file ids each connected worker last said it holds.
    fn optical_key_files_held(&self) -> Vec<(String, Vec<String>)> {
        Vec::new()
    }

    /// Request a bounded navigation frame on this connection only.
    /// A lost connection ends the request, even if the worker reconnects.
    async fn optical_navigation(
        &self,
        worker_id: &str,
        job_id: &str,
        drive_id: &str,
        generation: u64,
    ) -> Result<Vec<u8>, crate::optical::refusal::FailedNavigation> {
        let _ = (worker_id, job_id, drive_id, generation);
        Err(crate::optical::refusal::PassReason::WorkerDisconnected.into())
    }

    /// Ask for the titles MakeMKV finds on the disc of `fingerprint`, on
    /// this connection only. Dropping the future cancels the scan on the
    /// worker.
    async fn optical_title_scan(
        &self,
        worker_id: &str,
        job_id: &str,
        drive_id: &str,
        generation: u64,
        fingerprint: [u8; 32],
    ) -> Result<scryer_transcode_link::titles::TitleScan, crate::optical::refusal::DriveRequestError>
    {
        let _ = (worker_id, job_id, drive_id, generation, fingerprint);
        Err(crate::optical::refusal::PassReason::WorkerDisconnected.into())
    }

    /// Ask for the menu of the disc of `fingerprint` ahead of a read, on this
    /// connection only: its finished pages in the menu language `language`, a
    /// two-letter code, or how its worker's work on it ended without any, and
    /// where `previews` is set stills of its titles, each kept as it comes.
    /// Dropping the future has the worker stop and free the drive.
    #[allow(clippy::too_many_arguments)]
    async fn optical_menu_clips(
        &self,
        worker_id: &str,
        job_id: &str,
        drive_id: &str,
        generation: u64,
        fingerprint: [u8; 32],
        language: Option<&str>,
        previews: bool,
    ) -> crate::optical::early_menu::MenuAnswer {
        let _ = (
            worker_id,
            job_id,
            drive_id,
            generation,
            fingerprint,
            language,
            previews,
        );
        scryer_domain::OpticalMenuFetch::Failed.into()
    }

    /// Ask the worker to eject the disc of `generation` from its drive
    /// `drive_id`, on its latest connection only, and wait for its outcome:
    /// `Ok` when the tray opened, else why it did not, as the worker said or
    /// because the drive or worker is not there or the disc changed. A lost
    /// connection ends the wait.
    async fn eject_optical_disc(
        &self,
        worker_id: &str,
        drive_id: &str,
        generation: u64,
        request: &str,
    ) -> Result<(), scryer_domain::OpticalEjectCode> {
        let _ = (worker_id, drive_id, generation, request);
        Err(scryer_domain::OpticalEjectCode::WorkerDisconnected)
    }

    /// Tell the worker, if it is connected, that a parked job was released.
    /// Returns whether a connection took the message; a worker that is not
    /// connected is told when it next connects.
    fn release_parked(&self, worker_id: &str, job_id: &str) -> bool {
        let _ = (worker_id, job_id);
        false
    }

    /// Give the worker a transcode job, if it is connected. Returns whether
    /// a connection took it; a worker that is not connected is given the
    /// job when it next connects.
    fn start_transcode_job(
        &self,
        worker_id: &str,
        start: &crate::transcoding::jobs::TranscodeStart,
    ) -> bool {
        let _ = (worker_id, start);
        false
    }

    /// Give the worker the run of an optical read, if it is connected and
    /// still reports the drive. Returns whether a connection took it; a
    /// worker that is not connected is given the read when it next
    /// connects.
    fn start_optical_read(
        &self,
        worker_id: &str,
        start: &crate::transcoding::jobs::OpticalReadStart,
    ) -> bool {
        let _ = (worker_id, start);
        false
    }

    /// What of the read is already held in its import's scratch folder, which
    /// its next run does not send again.
    async fn held_optical_read(
        &self,
        start: &crate::transcoding::jobs::OpticalReadStart,
    ) -> crate::transcoding::jobs::OpticalReadHeld {
        let _ = start;
        crate::transcoding::jobs::OpticalReadHeld::default()
    }

    /// How run `start` of a read ends without its worker, when every file of
    /// it is held and has its last word; `None` when the worker is needed.
    async fn settled_optical_read(
        &self,
        start: &crate::transcoding::jobs::OpticalReadStart,
    ) -> Option<crate::transcoding::jobs::SettledOpticalRead> {
        let _ = start;
        None
    }

    /// The import is finished, cancelled or expired: nothing more is
    /// received for its reads, and the workers are told to drop what they
    /// kept of them. Called before the import's scratch folder is removed;
    /// calling it again does no harm.
    async fn release_optical_reads(&self, import_id: &str) {
        let _ = import_id;
    }

    /// Give the worker a comparison, if it is connected. Returns whether a
    /// connection took it; a comparison is never given again later.
    fn start_transcode_compare(
        &self,
        worker_id: &str,
        start: &crate::transcoding::compare::CompareStart,
    ) -> bool {
        let _ = (worker_id, start);
        false
    }

    /// Workers with an open connection whose latest check-in says their
    /// ffmpeg does disc and menu work, by worker id: the one list every
    /// disc read, menu and preview is given by.
    fn disc_and_menu_workers(&self) -> Vec<String> {
        Vec::new()
    }

    /// Give the worker an optical preview on its latest connection, holding
    /// its `preview` resource. Returns whether the connection took it; a
    /// preview is never given again later.
    fn start_optical_preview(
        &self,
        worker_id: &str,
        start: &crate::optical::OpticalPreviewStart,
    ) -> bool {
        let _ = (worker_id, start);
        false
    }

    /// Tell the worker, if it is connected, to stop and drop a job, and end
    /// the job's lease.
    fn stop_transcode_job(&self, worker_id: &str, job_id: &str) {
        let _ = (worker_id, job_id);
    }

    /// The fingerprint an enrolment string carries, while the link listens for
    /// workers that connect to it.
    fn enrolment_fingerprint(&self) -> Option<String> {
        None
    }

    /// The fingerprint of Scryer's link key, while the link is up. A worker
    /// Scryer starts itself is given it to pin.
    fn core_fingerprint(&self) -> Option<String> {
        None
    }

    /// Serve a worker Scryer started itself, with its link on `io`, until
    /// the connection ends. `peer` says where it runs, for the log.
    async fn serve_started(
        &self,
        seat: crate::transcoding::started_workers::StartedWorker,
        peer: String,
        io: Box<dyn crate::transcoding::started_workers::WorkerStream>,
    ) -> AppResult<()> {
        let _ = (seat, peer, io);
        Err(crate::transcoding::started_workers::link_down())
    }

    /// Push a trial of Expert arguments to a connection of the worker whose
    /// check-in said it runs them, and wait up to `deadline` for its end.
    /// The connection closing first ends the wait; a caller that goes away
    /// leaves nothing waiting. `stop` is read in the same step that makes the
    /// trial one [`Self::cancel_trial`] finds: asked for by then, nothing is
    /// pushed and the trial ends as cancelled.
    async fn run_trial(
        &self,
        worker_id: &str,
        trial_id: &str,
        spec: &scryer_transcode_command::TrialSpec,
        deadline: std::time::Duration,
        stop: &crate::transcoding::trials::TrialStop,
    ) -> Result<scryer_transcode_command::TrialEnd, crate::transcoding::trials::TrialUnavailable>
    {
        let _ = (worker_id, trial_id, spec, deadline, stop);
        Err(crate::transcoding::trials::TrialUnavailable::NotConnected)
    }

    /// Ask the worker a waiting trial went to, on the connection it went
    /// down, to stop it. Returns whether the request went out, or `None` when
    /// no such trial waits; the trial's end still arrives through
    /// [`Self::run_trial`].
    fn cancel_trial(&self, trial_id: &str) -> Option<bool> {
        let _ = trial_id;
        None
    }
}

/// No link: nothing to end and nothing connected.
pub struct NoTranscodeWorkerConnections;

#[async_trait]
impl TranscodeWorkerConnections for NoTranscodeWorkerConnections {
    async fn end_connections(&self, _worker_id: &str) {}
}

/// Scryer's own worker, for its settings page.
#[derive(Clone, Debug)]
pub struct LocalWorkerStatus {
    /// Its record; `None` before it first started.
    pub worker: Option<TranscodeWorkerView>,
    /// How its last process ended ([`LocalWorkerExit::code`] names it to clients).
    pub last_exit: Option<LocalWorkerExit>,
    /// When it starts again, while it waits to.
    pub restarting_at: Option<DateTime<Utc>>,
}

pub fn not_found(id: &str) -> AppError {
    AppError::not_found_reason(
        refusal::WorkerReason::NotFound,
        format!("transcode worker {id}"),
    )
}

pub fn name_taken(name: &str) -> AppError {
    AppError::validation_refused(
        refusal::WorkerReason::NameTaken,
        format!("Another transcode worker is named {name:?}."),
    )
}

pub fn limit_reached() -> AppError {
    AppError::validation_refused_with_facts(
        refusal::WorkerReason::LimitReached,
        format!("At most {MAX_WORKERS} transcode workers can be registered."),
        vec![RefusalFact::new(
            refusal::MAX_WORKERS_FACT,
            MAX_WORKERS.to_string(),
        )],
    )
}

/// The name an operator gave, trimmed and without control characters.
fn checked_name(name: &str) -> AppResult<String> {
    let name: String = name.chars().filter(|c| !c.is_control()).collect();
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation_refused(
            refusal::WorkerReason::NameRequired,
            "A transcode worker needs a name.",
        ));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::validation_refused(
            refusal::WorkerReason::NameTooLong,
            format!("A transcode worker's name is at most {MAX_NAME_CHARS} characters."),
        ));
    }
    // A worker Scryer starts is named after its executor id; names are
    // unique ignoring case, so none of those may be taken.
    if is_started_worker_id(&name.to_lowercase()) {
        return Err(AppError::validation_refused(
            refusal::WorkerReason::NameReserved,
            "A transcode worker's name may not hold a colon or be \"local\".",
        ));
    }
    Ok(name)
}

/// Refuse to manage a worker Scryer starts as if it were enrolled.
fn refuse_started_worker(id: &str) -> AppResult<()> {
    if is_started_worker_id(id) {
        return Err(AppError::validation_refused(
            refusal::WorkerReason::StartedByScryer,
            "Scryer starts this worker itself; change it through its SSH host or the local worker setting.",
        ));
    }
    Ok(())
}

/// The BLAKE3 hash under which an enrolment token is stored.
pub fn enrolment_token_hash(token: &str) -> String {
    blake3::hash(token.as_bytes()).to_hex().to_string()
}

pub(crate) fn new_enrolment_token() -> AppResult<String> {
    let mut bytes = [0u8; ENROLMENT_TOKEN_BYTES];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| AppError::Repository("could not generate an enrolment token".to_string()))?;
    Ok(format!(
        "{ENROLMENT_TOKEN_PREFIX}{}",
        URL_SAFE_NO_PAD.encode_to_string(bytes)
    ))
}

fn status_of(worker: &TranscodeWorker, now: DateTime<Utc>) -> WorkerStatus {
    if worker.revoked_at.is_some() {
        return WorkerStatus::Revoked;
    }
    match worker.enrolment {
        WorkerEnrolment::Awaiting
            if worker
                .enrolment_expires_at
                .is_some_and(|expires| expires > now) =>
        {
            WorkerStatus::AwaitingEnrolment
        }
        WorkerEnrolment::Awaiting => WorkerStatus::EnrolmentExpired,
        WorkerEnrolment::Enrolled if worker.last_heartbeat_at.is_none() => {
            WorkerStatus::NeverConnected
        }
        WorkerEnrolment::Enrolled => WorkerStatus::Seen,
    }
}

/// The stored worker with what the link holds in memory laid over it: the
/// newer last-seen time, and the heartbeat's scratch and health facts in
/// place of the check-in's.
fn with_live(mut worker: TranscodeWorker, live: &LiveTranscodeWorker) -> TranscodeWorker {
    if worker
        .last_heartbeat_at
        .is_none_or(|stored| stored < live.last_seen_at)
    {
        worker.last_heartbeat_at = Some(live.last_seen_at);
    }
    // Before its first heartbeat the worker's stored check-in stands as is.
    if let Some(status) = &live.status
        && let Some(check_in) = worker.check_in.take()
    {
        let laid = WorkerCheckIn {
            scratch_total_bytes: status.scratch_total_bytes,
            scratch_free_bytes: status.scratch_free_bytes,
            scratch_below_floor: status.scratch_below_floor,
            scratch_write_test: status.scratch_write_test,
            health_problems: status.health_problems.clone(),
            parked_total: status.parked_total,
            ..check_in
        };
        worker.check_in = Some(laid.bounded());
    }
    worker
}

/// Whether a worker may be given jobs, apart from a pause on its machine.
fn takes_jobs_unpaused(
    status: WorkerStatus,
    standing: &WorkerVersionStanding,
    worker: &TranscodeWorker,
) -> bool {
    status == WorkerStatus::Seen
        && !matches!(
            standing,
            WorkerVersionStanding::Refused | WorkerVersionStanding::TooNew
        )
        && worker
            .check_in
            .as_ref()
            .is_some_and(|check_in| !check_in.is_probing() && check_in.ffmpeg.found)
        && ffmpeg_meets_floor(worker.ffmpeg_release)
}

fn view(
    worker: TranscodeWorker,
    live: Option<&LiveTranscodeWorker>,
    latest: &LatestWorkerRelease,
    now: DateTime<Utc>,
) -> TranscodeWorkerView {
    // A revoked worker's connection is ending; it is not shown as live.
    let live = live.filter(|_| worker.revoked_at.is_none());
    let connected = live.is_some();
    let scratch_kept_bytes = live
        .and_then(|live| live.status.as_ref())
        .map_or(0, |status| status.scratch_kept_bytes);
    let worker = match live {
        Some(live) => with_live(worker, live),
        None => worker,
    };
    let status = status_of(&worker, now);
    let standing = version_standing(
        worker.worker_version.as_deref(),
        worker
            .protocol_version
            .zip(worker.protocol_min_version)
            .map(|(current, min)| WorkerProtocolRange { current, min }),
        latest,
    );
    let ffmpeg_found = worker
        .check_in
        .as_ref()
        .is_some_and(|check_in| check_in.ffmpeg.found);
    let paused = worker
        .check_in
        .as_ref()
        .is_some_and(WorkerCheckIn::is_paused);
    let problems: Vec<WorkerProblem> = worker
        .check_in
        .is_some()
        .then(|| ffmpeg_floor_problem(ffmpeg_found, worker.ffmpeg_release))
        .flatten()
        .into_iter()
        .collect();
    let takes_jobs = !paused && takes_jobs_unpaused(status, &standing, &worker);
    TranscodeWorkerView {
        status,
        standing,
        problems,
        takes_jobs,
        connected,
        scratch_kept_bytes,
        worker,
        parked_jobs: None,
        parked_for_failures: false,
    }
}

impl AppUseCase {
    pub(crate) async fn require_transcode_worker_admin(&self, actor: &User) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await
    }

    async fn transcode_worker(&self, id: &str) -> AppResult<TranscodeWorker> {
        self.services
            .config
            .transcode_workers
            .get(id)
            .await?
            .ok_or_else(|| not_found(id))
    }

    pub(crate) async fn transcode_worker_view(&self, id: &str) -> AppResult<TranscodeWorkerView> {
        let worker = self.transcode_worker(id).await?;
        let latest = self.services.config.transcode_worker_releases.latest();
        let live = self.services.config.transcode_worker_connections.live();
        let parked = self
            .services
            .config
            .transcode_workers
            .parked_job_count(id)
            .await?;
        let mut view = view(worker, live.get(id), &latest, Utc::now());
        view.parked_jobs = Some(parked);
        view.parked_for_failures = self.transcode_queue().worker_parked_for_failures(id);
        Ok(view)
    }

    /// Scryer's own worker: its record as the dispatcher sees it, once it
    /// has one (whether it is connected, its check-in and its problems), how
    /// its last process ended, and when it starts again after a wait.
    pub async fn transcode_local_worker(&self, actor: &User) -> AppResult<LocalWorkerStatus> {
        self.require_transcode_worker_admin(actor).await?;
        let state = self.transcode_queue().local.worker.state();
        let id = local_ffmpeg::LOCAL_EXECUTOR_ID;
        let worker = if self
            .services
            .config
            .transcode_workers
            .get(id)
            .await?
            .is_some()
        {
            Some(self.transcode_worker_view(id).await?)
        } else {
            None
        };
        Ok(LocalWorkerStatus {
            worker,
            last_exit: state.last_exit,
            restarting_at: state.restarting_at,
        })
    }

    /// Rung whenever what [`Self::transcode_local_worker`] answers may have
    /// changed.
    pub fn subscribe_local_transcode_worker(&self) -> tokio::sync::watch::Receiver<u64> {
        self.transcode_queue().local.worker.subscribe()
    }

    /// Rung whenever what [`Self::list_transcode_workers`] or the list of
    /// SSH hosts answers may have changed: a worker connected, disconnected,
    /// checked in or reported a new status, a host's worker ended or waits
    /// to start again, or an administrator changed one.
    pub fn subscribe_transcode_workers(&self) -> tokio::sync::watch::Receiver<u64> {
        self.transcode_queue().subscribe_workers()
    }

    /// Say that what a worker shows may have changed. Called by the link for
    /// what it alone holds: connections and heartbeats. No write.
    pub fn transcode_workers_changed(&self) {
        self.transcode_queue().note_workers_changed();
    }

    /// Every registered worker, with the newest release as last looked up.
    /// A worker Scryer starts itself is shown with what starts it, not here.
    pub async fn list_transcode_workers(&self, actor: &User) -> AppResult<TranscodeWorkers> {
        self.list_transcode_workers_with(actor, false).await
    }

    /// [`Self::list_transcode_workers`], with each worker's parked jobs
    /// counted when `count_parked`, in one read for all of them.
    pub async fn list_transcode_workers_with(
        &self,
        actor: &User,
        count_parked: bool,
    ) -> AppResult<TranscodeWorkers> {
        self.require_transcode_worker_admin(actor).await?;
        let workers = self
            .transcode_worker_views_where(count_parked, |id| !is_started_worker_id(id))
            .await?;
        Ok(TranscodeWorkers {
            workers,
            latest_release: self.services.config.transcode_worker_releases.latest(),
            link: *self
                .services
                .config
                .transcode_worker_connections
                .listener()
                .borrow(),
        })
    }

    /// The workers whose id `keep` accepts, with the link's live state laid
    /// over them and, when `count_parked`, their parked jobs counted: one
    /// read of the workers and one of the counts, however many there are.
    /// The caller checks the actor's permission.
    pub(crate) async fn transcode_worker_views_where(
        &self,
        count_parked: bool,
        keep: impl Fn(&str) -> bool,
    ) -> AppResult<Vec<TranscodeWorkerView>> {
        let parked = if count_parked {
            Some(
                self.services
                    .config
                    .transcode_workers
                    .parked_job_counts()
                    .await?,
            )
        } else {
            None
        };
        let latest = self.services.config.transcode_worker_releases.latest();
        let live = self.services.config.transcode_worker_connections.live();
        let queue = self.transcode_queue();
        let now = Utc::now();
        let workers = self
            .services
            .config
            .transcode_workers
            .list()
            .await?
            .into_iter()
            .filter(|worker| keep(&worker.id))
            .map(|worker| {
                let live = live.get(&worker.id);
                let parked_jobs = parked
                    .as_ref()
                    .map(|counts| counts.get(&worker.id).copied().unwrap_or(0));
                let parked_for_failures = queue.worker_parked_for_failures(&worker.id);
                let mut view = view(worker, live, &latest, now);
                view.parked_jobs = parked_jobs;
                view.parked_for_failures = parked_for_failures;
                view
            })
            .collect();
        Ok(workers)
    }

    /// Every worker with its parked jobs counted, for the transcode
    /// dispatcher. No permission check: the dispatcher acts for Scryer.
    pub(crate) async fn transcode_worker_views_for_dispatch(
        &self,
    ) -> AppResult<Vec<TranscodeWorkerView>> {
        let parked = self
            .services
            .config
            .transcode_workers
            .parked_job_counts()
            .await?;
        let latest = self.services.config.transcode_worker_releases.latest();
        let live = self.services.config.transcode_worker_connections.live();
        let queue = self.transcode_queue();
        let offered = self.offered_transcode_workers();
        let now = Utc::now();
        let views: Vec<TranscodeWorkerView> = self
            .services
            .config
            .transcode_workers
            .list()
            .await?
            .into_iter()
            .filter(|worker| offered(&worker.id))
            .map(|worker| {
                let parked_jobs = parked.get(&worker.id).copied().unwrap_or(0);
                let parked_for_failures = queue.worker_parked_for_failures(&worker.id);
                let live = live.get(&worker.id);
                let mut view = view(worker, live, &latest, now);
                view.parked_jobs = Some(parked_jobs);
                view.parked_for_failures = parked_for_failures;
                view
            })
            .collect();
        Ok(views)
    }

    /// Which worker ids name an executor now. A worker Scryer starts is one
    /// only while Scryer keeps it running: once stopped (its host turned
    /// off, removed or changed), its running job goes back at the next pass
    /// without a loss. The local worker's record is one only while the
    /// worker is wanted; while it is not, a job it ran goes back to the
    /// queue.
    fn offered_transcode_workers(&self) -> impl Fn(&str) -> bool + use<> {
        let queue = self.transcode_queue();
        let kept: std::collections::HashSet<String> = queue.started.ids().into_iter().collect();
        let local = queue.local.worker.is_wanted();
        move |id| {
            (!is_started_worker_id(id) || kept.contains(id))
                && (local || !local_ffmpeg::is_local(id))
        }
    }

    /// How many enrolled workers have a connection now and how many do not,
    /// those Scryer starts itself included while it keeps them.
    pub async fn count_transcode_workers(&self, actor: &User) -> AppResult<TranscodeWorkerCounts> {
        self.require_transcode_worker_admin(actor).await?;
        let workers = self
            .transcode_worker_views_where(false, self.offered_transcode_workers())
            .await?;
        let mut counts = TranscodeWorkerCounts::default();
        for worker in workers {
            match worker.status {
                WorkerStatus::Revoked
                | WorkerStatus::AwaitingEnrolment
                | WorkerStatus::EnrolmentExpired => {}
                WorkerStatus::NeverConnected | WorkerStatus::Seen if worker.connected => {
                    counts.online += 1;
                }
                WorkerStatus::NeverConnected | WorkerStatus::Seen => counts.offline += 1,
            }
        }
        Ok(counts)
    }

    /// Register a worker and issue its single-use enrolment token.
    /// `request_host` is the host the administrator's request named; the
    /// worker is told to connect there when the environment says no address.
    pub async fn register_transcode_worker(
        &self,
        actor: &User,
        name: &str,
        request_host: Option<&str>,
    ) -> AppResult<RegisteredTranscodeWorker> {
        self.require_transcode_worker_admin(actor).await?;
        let reached_by = self.reached_link_host(request_host);
        self.register_worker_awaiting_key(name, None, reached_by.as_ref())
            .await
    }

    /// Register a worker and issue its token, for a caller already allowed
    /// to. With `bound_key`, the fingerprint of the one identity key the
    /// worker will present, any other key that presents the token is refused.
    async fn register_worker_awaiting_key(
        &self,
        name: &str,
        bound_key: Option<String>,
        reached_by: Option<&listener::LinkHost>,
    ) -> AppResult<RegisteredTranscodeWorker> {
        self.ensure_transcoding_allowed()?;
        let name = checked_name(name)?;
        let token = new_enrolment_token()?;
        let now = Utc::now();
        let worker = TranscodeWorker {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            enrolment: WorkerEnrolment::Awaiting,
            enrolment_expires_at: Some(now + ENROLMENT_TOKEN_LIFETIME),
            public_key: None,
            created_at: now,
            revoked_at: None,
            last_heartbeat_at: None,
            worker_version: None,
            protocol_version: None,
            protocol_min_version: None,
            current_run_id: None,
            ffmpeg_release: None,
            ffmpeg_source: FfmpegSource::Unknown,
            check_in: None,
            cpu_threads: crate::transcoding::threads::ExecutorThreads::Automatic,
        };
        self.services
            .config
            .transcode_workers
            .create_for_key(worker.clone(), enrolment_token_hash(&token), bound_key)
            .await?;
        info!(worker_id = %worker.id, "registered a transcode worker");
        let latest = self.services.config.transcode_worker_releases.latest();
        let enrolment_string = self
            .services
            .config
            .transcode_worker_connections
            .enrolment_string(&token, reached_by);
        let mut worker = view(worker, None, &latest, now);
        worker.parked_jobs = Some(0);
        self.transcode_queue().note_workers_changed();
        Ok(RegisteredTranscodeWorker {
            worker,
            enrolment_token: token,
            enrolment_string,
        })
    }

    pub async fn rename_transcode_worker(
        &self,
        actor: &User,
        id: &str,
        name: &str,
    ) -> AppResult<TranscodeWorkerView> {
        self.require_transcode_worker_admin(actor).await?;
        refuse_started_worker(id)?;
        self.ensure_transcoding_allowed()?;
        let name = checked_name(name)?;
        self.services
            .config
            .transcode_workers
            .rename(id, &name)
            .await?;
        self.transcode_queue().note_workers_changed();
        self.transcode_worker_view(id).await
    }

    /// Revoke a worker: its token stops working and its live connections end.
    pub async fn revoke_transcode_worker(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<TranscodeWorkerView> {
        self.require_transcode_worker_admin(actor).await?;
        refuse_started_worker(id)?;
        let worker = self.transcode_worker(id).await?;
        if worker.revoked_at.is_some() {
            return Err(AppError::validation_refused(
                refusal::WorkerReason::AlreadyRevoked,
                format!("Transcode worker {id} is already revoked."),
            ));
        }
        self.services
            .config
            .transcode_workers
            .revoke(id, Utc::now())
            .await?;
        self.services
            .config
            .transcode_worker_connections
            .end_connections(id)
            .await;
        info!(worker_id = %id, "revoked a transcode worker");
        self.transcode_queue().note_workers_changed();
        self.ring_transcode_queue();
        self.transcode_worker_view(id).await
    }

    /// Remove a worker's record. Its live connections end first.
    pub async fn remove_transcode_worker(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_transcode_worker_admin(actor).await?;
        refuse_started_worker(id)?;
        self.transcode_worker(id).await?;
        self.services
            .config
            .transcode_worker_connections
            .end_connections(id)
            .await;
        self.services.config.transcode_workers.remove(id).await?;
        self.services.config.transcode_worker_metrics.forget(id);
        metrics::set_parked_jobs(id, 0);
        info!(worker_id = %id, "removed a transcode worker");
        self.transcode_queue().note_workers_changed();
        self.ring_transcode_queue();
        Ok(())
    }

    /// Scryer's link identity seed, created and stored on first use. It is
    /// kept encrypted with the master key when one is set.
    pub async fn transcode_link_identity_seed(&self) -> AppResult<[u8; LINK_SEED_BYTES]> {
        let mut candidate = [0u8; LINK_SEED_BYTES];
        SystemRandom::new().fill(&mut candidate).map_err(|_| {
            AppError::Repository("could not generate the link identity".to_string())
        })?;
        let stored = self
            .services
            .config
            .transcode_workers
            .link_identity_seed(URL_SAFE_NO_PAD.encode_to_string(candidate))
            .await?;
        URL_SAFE_NO_PAD
            .decode_to_vec(stored.as_bytes())
            .ok()
            .and_then(|seed| <[u8; LINK_SEED_BYTES]>::try_from(seed).ok())
            .ok_or_else(|| {
                AppError::Repository("the stored link identity is malformed".to_string())
            })
    }

    /// The worker whose identity key has this fingerprint, revoked or not.
    /// Called by the link with the id the worker presents.
    pub async fn transcode_worker_by_key(
        &self,
        fingerprint: &str,
    ) -> AppResult<Option<TranscodeWorker>> {
        self.services
            .config
            .transcode_workers
            .get_by_key_fingerprint(fingerprint)
            .await
    }

    /// Enrol a worker: the link checked that the worker holds the key whose
    /// fingerprint is given, and this ties that key to the token's worker.
    pub async fn enrol_transcode_worker(
        &self,
        token: &str,
        key_fingerprint: &str,
        public_key: &[u8],
    ) -> AppResult<WorkerEnrolOutcome> {
        let outcome = self
            .services
            .config
            .transcode_workers
            .enrol(
                &enrolment_token_hash(token),
                key_fingerprint,
                &URL_SAFE_NO_PAD.encode_to_string(public_key),
                Utc::now(),
            )
            .await?;
        match &outcome {
            WorkerEnrolOutcome::Enrolled(worker_id) => {
                info!(worker_id = %worker_id, "a transcode worker enrolled");
                self.transcode_queue().note_workers_changed();
            }
            refused => info!(outcome = ?refused, "refused a transcode worker enrolment"),
        }
        Ok(outcome)
    }

    /// Write when a worker was last seen. The link calls this when its last
    /// connection closes; while it is connected, the time is kept in memory
    /// and every view reads it from there.
    pub async fn record_transcode_worker_heartbeat(
        &self,
        worker_id: &str,
        at: DateTime<Utc>,
    ) -> AppResult<()> {
        self.services
            .config
            .transcode_workers
            .record_heartbeat(worker_id, at)
            .await?;
        self.transcode_queue().note_workers_changed();
        Ok(())
    }

    /// Record a worker's check-in. Called by the link; the worker is
    /// identified by the link, never by anything in the check-in.
    pub async fn record_transcode_worker_check_in(
        &self,
        worker_id: &str,
        worker_version: Option<&str>,
        protocol: Option<WorkerProtocolRange>,
        current_run_id: Option<&str>,
        check_in: WorkerCheckIn,
    ) -> AppResult<()> {
        let mut check_in = check_in.bounded();
        // The release and source are kept in their own columns.
        let ffmpeg_release = check_in.ffmpeg.release.take();
        let ffmpeg_source = std::mem::take(&mut check_in.ffmpeg.source);
        let check_in_json = check_in.to_stored_json().unwrap_or_else(|| {
            // Bounded fields cannot reach the cap; keep the facts that matter
            // for health if they somehow do.
            scryer_codec::json::to_string(&WorkerCheckIn {
                health_problems: check_in.health_problems.clone(),
                ..WorkerCheckIn::default()
            })
            .unwrap_or_else(|_| "{}".to_string())
        });
        let version = worker_version
            .map(|version| {
                version
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
                    .take(MAX_WORKER_VERSION_LEN)
                    .collect::<String>()
            })
            .filter(|version| !version.is_empty());
        self.services
            .config
            .transcode_workers
            .record_check_in(
                worker_id,
                WorkerCheckInRecord {
                    at: Utc::now(),
                    worker_version: version,
                    protocol_version: protocol.map(|protocol| protocol.current),
                    protocol_min_version: protocol.map(|protocol| protocol.min),
                    current_run_id: current_run_id.map(str::to_string),
                    ffmpeg_release,
                    ffmpeg_source,
                    check_in_json,
                },
            )
            .await?;
        if local_ffmpeg::is_local(worker_id) {
            self.transcode_queue().local.worker.ring();
        }
        self.transcode_queue().note_workers_changed();
        Ok(())
    }

    /// A worker checked in: it probed its ffmpeg and hardware again, so the
    /// dispatcher forgets the passes it failed and may give it jobs again.
    /// Called by the link for every check-in, recorded or not; no write.
    pub fn transcode_worker_probed(&self, worker_id: &str) {
        self.transcode_queue().clear_failed_passes(worker_id);
    }

    /// Whether the worker takes nothing new: its connection last reported it
    /// paused on its machine or ending, or it refused work as such a worker
    /// does and has reported nothing since. What it holds goes on. Memory
    /// only.
    pub fn transcode_worker_paused(&self, worker_id: &str) -> bool {
        self.transcode_worker_says_paused(worker_id)
            || self.transcode_queue().refuses_work(worker_id)
    }

    /// Whether the worker's connection last reported it paused; `false` for a
    /// worker that is not connected.
    pub(crate) fn transcode_worker_says_paused(&self, worker_id: &str) -> bool {
        self.services
            .config
            .transcode_worker_connections
            .live()
            .get(worker_id)
            .and_then(|live| live.status.as_ref())
            .is_some_and(WorkerLiveStatus::is_paused)
    }

    /// A status of the worker was taken and shown by its connection.
    /// `was_paused` is what [`Self::transcode_worker_paused`] said before it:
    /// what waited for a worker that takes work again is given out. Called by
    /// the link for every check-in and heartbeat; no write of its own.
    pub async fn transcode_worker_status_taken(&self, worker_id: &str, was_paused: bool) {
        let paused = self.transcode_worker_says_paused(worker_id);
        self.transcode_queue()
            .worker_status_taken(worker_id, paused);
        if was_paused && !paused {
            self.transcode_worker_resumed(worker_id).await;
        }
    }

    /// A paused worker was resumed on its machine: jobs, disc reads and
    /// previews that waited for it are given out again.
    pub(crate) async fn transcode_worker_resumed(&self, worker_id: &str) {
        let queue = self.transcode_queue();
        queue.note_drives_reported(worker_id);
        queue.ring();
        self.dispatch_optical_previews().await;
    }

    /// A worker's check-in reported its drives: a disc read waiting there
    /// for its disc is decided again, and a start waiting there for its
    /// disc's scan goes on.
    pub fn transcode_optical_drives_reported(&self, worker_id: &str) {
        self.transcode_queue().note_drives_reported(worker_id);
        self.resume_optical_starts_of(worker_id);
    }

    /// A worker opened its control stream: a disc read waiting there for its
    /// disc has the disc in its drive checked anew.
    pub fn transcode_optical_worker_connected(&self, worker_id: &str) {
        self.transcode_queue()
            .note_optical_worker_connected(worker_id);
    }

    /// Keep what a worker's ffmpeg and hardware can do, from its check-in.
    /// Called by the link after the check-in is recorded; writes only when
    /// the document differs from the one held. Returns whether it wrote.
    pub async fn record_transcode_worker_capabilities(
        &self,
        worker_id: &str,
        capabilities: WorkerCapabilities,
    ) -> AppResult<bool> {
        self.transcode_queue().note_encoder_depths(
            worker_id,
            crate::transcoding::jobs::plan::EncoderDepths::from_capabilities(&capabilities.ffmpeg),
        );
        let stored = tokio::task::spawn_blocking(move || capabilities.to_stored())
            .await
            .map_err(|error| AppError::Repository(format!("capabilities encode task: {error}")))?
            .ok_or_else(|| AppError::Repository("capabilities did not encode".to_string()))?;
        self.services
            .config
            .transcode_workers
            .record_capabilities(worker_id, stored, Utc::now())
            .await
    }

    /// What these workers' ffmpeg and hardware can do, by worker id, for an
    /// administrator. Read in one statement; workers that never reported
    /// capabilities, or whose document no longer decodes, are left out.
    pub async fn transcode_worker_capabilities(
        &self,
        actor: &User,
        worker_ids: &[String],
    ) -> AppResult<HashMap<String, WorkerCapabilities>> {
        self.require_transcode_worker_admin(actor).await?;
        if worker_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let stored = self
            .services
            .config
            .transcode_workers
            .capabilities_for(worker_ids)
            .await?;
        tokio::task::spawn_blocking(move || {
            stored
                .into_iter()
                .filter_map(|(id, json)| {
                    WorkerCapabilities::from_stored(&json).map(|caps| (id, caps))
                })
                .collect()
        })
        .await
        .map_err(|error| AppError::Repository(format!("capabilities decode task: {error}")))
    }

    /// Take a worker's metrics snapshot. Called by the link; kept in memory
    /// only.
    pub fn ingest_transcode_worker_metrics(
        &self,
        worker_id: &str,
        snapshot: WorkerMetricsSnapshot,
    ) {
        self.services
            .config
            .transcode_worker_metrics
            .ingest(worker_id, snapshot);
    }

    /// The workers' metrics held in memory, to render them.
    pub fn transcode_worker_metrics(&self) -> Arc<WorkerMetricsHub> {
        self.services.config.transcode_worker_metrics.clone()
    }

    /// Look up the newest worker release when at least one worker is
    /// registered and the kept answer is stale. Run by a background loop only.
    pub async fn refresh_transcode_worker_release(&self) {
        match self.services.config.transcode_workers.count().await {
            Ok(0) => return,
            Ok(_) => {}
            Err(error) => {
                warn!(error = %error, "could not count transcode workers");
                return;
            }
        }
        if let Err(error) = self
            .services
            .config
            .transcode_worker_releases
            .refresh_if_stale()
            .await
        {
            warn!(error = %error, "could not look up the newest transcode worker release");
        }
    }

    /// Delete enrolment tokens that have expired. Part of housekeeping.
    pub(crate) async fn purge_expired_transcode_worker_enrolments(&self) -> u64 {
        match self
            .services
            .config
            .transcode_workers
            .delete_expired_enrolment_tokens(Utc::now())
            .await
        {
            Ok(purged) => {
                if purged > 0 {
                    info!(purged, "deleted expired transcode worker enrolment tokens");
                }
                purged
            }
            Err(error) => {
                warn!(error = %error, "could not delete expired transcode worker enrolment tokens");
                0
            }
        }
    }
}

/// Workers held in memory, for tests and for builds without a database.
#[derive(Default)]
pub struct InMemoryTranscodeWorkerRepository {
    state: Mutex<InMemoryWorkers>,
}

#[derive(Default)]
struct InMemoryWorkers {
    workers: Vec<TranscodeWorker>,
    /// Token hash to worker id, expiry and the fingerprint of the key that
    /// burned it.
    tokens: HashMap<String, (String, DateTime<Utc>, Option<String>)>,
    /// Worker id to the fingerprint of its identity key.
    fingerprints: HashMap<String, String>,
    link_seed: Option<String>,
    /// Parked jobs with when they were released.
    parked: Vec<(ParkedJob, Option<DateTime<Utc>>)>,
    /// Capabilities documents by worker id, with when they were written.
    capabilities: HashMap<String, (StoredWorkerCapabilities, DateTime<Utc>)>,
}

impl InMemoryTranscodeWorkerRepository {
    /// How many enrolment tokens are held, for tests.
    pub async fn token_count(&self) -> usize {
        self.state.lock().await.tokens.len()
    }

    /// Whether a token with this hash is held, for tests.
    pub async fn holds_token_hash(&self, hash: &str) -> bool {
        self.state.lock().await.tokens.contains_key(hash)
    }

    /// Mark a worker enrolled, as the link will once it exists, for tests.
    pub async fn mark_enrolled(&self, id: &str) {
        let mut state = self.state.lock().await;
        if let Some(worker) = state.workers.iter_mut().find(|worker| worker.id == id) {
            worker.enrolment = WorkerEnrolment::Enrolled;
            worker.enrolment_expires_at = None;
        }
    }
}

#[async_trait]
impl TranscodeWorkerRepository for InMemoryTranscodeWorkerRepository {
    async fn list(&self) -> AppResult<Vec<TranscodeWorker>> {
        let mut workers = self.state.lock().await.workers.clone();
        workers.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.id.cmp(&b.id))
        });
        workers.truncate(MAX_WORKERS);
        Ok(workers)
    }

    async fn count(&self) -> AppResult<usize> {
        Ok(self.state.lock().await.workers.len())
    }

    async fn get(&self, id: &str) -> AppResult<Option<TranscodeWorker>> {
        Ok(self
            .state
            .lock()
            .await
            .workers
            .iter()
            .find(|worker| worker.id == id)
            .cloned())
    }

    async fn create_for_key(
        &self,
        worker: TranscodeWorker,
        token_hash: String,
        bound_key: Option<String>,
    ) -> AppResult<()> {
        let mut state = self.state.lock().await;
        if state.workers.len() >= MAX_WORKERS {
            return Err(limit_reached());
        }
        if state
            .workers
            .iter()
            .any(|other| other.name.to_lowercase() == worker.name.to_lowercase())
        {
            return Err(name_taken(&worker.name));
        }
        let expires = worker
            .enrolment_expires_at
            .unwrap_or_else(|| worker.created_at + ENROLMENT_TOKEN_LIFETIME);
        state
            .tokens
            .insert(token_hash, (worker.id.clone(), expires, bound_key));
        state.workers.push(worker);
        Ok(())
    }

    async fn rename(&self, id: &str, name: &str) -> AppResult<()> {
        let mut state = self.state.lock().await;
        if state
            .workers
            .iter()
            .any(|other| other.id != id && other.name.to_lowercase() == name.to_lowercase())
        {
            return Err(name_taken(name));
        }
        let worker = state
            .workers
            .iter_mut()
            .find(|worker| worker.id == id)
            .ok_or_else(|| not_found(id))?;
        worker.name = name.to_string();
        Ok(())
    }

    async fn set_cpu_threads(
        &self,
        id: &str,
        threads: crate::transcoding::threads::ExecutorThreads,
    ) -> AppResult<()> {
        let mut state = self.state.lock().await;
        let worker = state
            .workers
            .iter_mut()
            .find(|worker| worker.id == id)
            .ok_or_else(|| not_found(id))?;
        worker.cpu_threads = threads;
        Ok(())
    }

    async fn revoke(&self, id: &str, at: DateTime<Utc>) -> AppResult<()> {
        let mut state = self.state.lock().await;
        let worker = state
            .workers
            .iter_mut()
            .find(|worker| worker.id == id)
            .ok_or_else(|| not_found(id))?;
        worker.revoked_at = Some(at);
        state.tokens.retain(|_, (worker_id, _, _)| worker_id != id);
        Ok(())
    }

    async fn remove(&self, id: &str) -> AppResult<()> {
        let mut state = self.state.lock().await;
        let before = state.workers.len();
        state.workers.retain(|worker| worker.id != id);
        if state.workers.len() == before {
            return Err(not_found(id));
        }
        state.tokens.retain(|_, (worker_id, _, _)| worker_id != id);
        state.fingerprints.remove(id);
        state.parked.retain(|(job, _)| job.worker_id != id);
        state.capabilities.remove(id);
        Ok(())
    }

    async fn record_check_in(&self, id: &str, record: WorkerCheckInRecord) -> AppResult<()> {
        let mut state = self.state.lock().await;
        let worker = state
            .workers
            .iter_mut()
            .find(|worker| worker.id == id)
            .ok_or_else(|| not_found(id))?;
        worker.last_heartbeat_at = Some(record.at);
        worker.worker_version = record.worker_version;
        worker.protocol_version = record.protocol_version;
        worker.protocol_min_version = record.protocol_min_version;
        worker.ffmpeg_release = record.ffmpeg_release;
        worker.ffmpeg_source = record.ffmpeg_source;
        worker.current_run_id = record.current_run_id;
        worker.check_in = scryer_codec::json::from_str(&record.check_in_json).ok();
        Ok(())
    }

    async fn delete_expired_enrolment_tokens(&self, now: DateTime<Utc>) -> AppResult<u64> {
        let mut state = self.state.lock().await;
        let before = state.tokens.len();
        state.tokens.retain(|_, (_, expires, _)| *expires > now);
        Ok((before - state.tokens.len()) as u64)
    }

    async fn get_by_key_fingerprint(
        &self,
        fingerprint: &str,
    ) -> AppResult<Option<TranscodeWorker>> {
        let state = self.state.lock().await;
        let Some(id) = state
            .fingerprints
            .iter()
            .find_map(|(id, fp)| (fp == fingerprint).then_some(id))
        else {
            return Ok(None);
        };
        Ok(state
            .workers
            .iter()
            .find(|worker| &worker.id == id)
            .cloned())
    }

    async fn enrol(
        &self,
        token_hash: &str,
        key_fingerprint: &str,
        public_key: &str,
        now: DateTime<Utc>,
    ) -> AppResult<WorkerEnrolOutcome> {
        let mut state = self.state.lock().await;
        let Some((worker_id, expires, burned)) = state.tokens.get(token_hash).cloned() else {
            return Ok(WorkerEnrolOutcome::TokenUnknown);
        };
        if state
            .workers
            .iter()
            .any(|worker| worker.id == worker_id && worker.revoked_at.is_some())
        {
            return Ok(WorkerEnrolOutcome::TokenUnknown);
        }
        if expires <= now {
            return Ok(WorkerEnrolOutcome::TokenExpired);
        }
        if burned.as_deref().is_some_and(|key| key != key_fingerprint)
            || state
                .fingerprints
                .iter()
                .any(|(id, fp)| fp == key_fingerprint && *id != worker_id)
        {
            return Ok(WorkerEnrolOutcome::TokenUsed);
        }
        if let Some(token) = state.tokens.get_mut(token_hash) {
            token.2 = Some(key_fingerprint.to_string());
        }
        state
            .fingerprints
            .insert(worker_id.clone(), key_fingerprint.to_string());
        if let Some(worker) = state.workers.iter_mut().find(|w| w.id == worker_id) {
            worker.enrolment = WorkerEnrolment::Enrolled;
            worker.enrolment_expires_at = None;
            worker.public_key = Some(public_key.to_string());
        }
        Ok(WorkerEnrolOutcome::Enrolled(worker_id))
    }

    async fn record_heartbeat(&self, id: &str, at: DateTime<Utc>) -> AppResult<()> {
        let mut state = self.state.lock().await;
        let worker = state
            .workers
            .iter_mut()
            .find(|worker| worker.id == id)
            .ok_or_else(|| not_found(id))?;
        worker.last_heartbeat_at = Some(at);
        Ok(())
    }

    async fn link_identity_seed(&self, candidate: String) -> AppResult<String> {
        Ok(self
            .state
            .lock()
            .await
            .link_seed
            .get_or_insert(candidate)
            .clone())
    }

    async fn record_parked_job(&self, job: ParkedJob) -> AppResult<ParkStored> {
        let mut state = self.state.lock().await;
        if !state
            .workers
            .iter()
            .any(|worker| worker.id == job.worker_id)
        {
            return Err(not_found(&job.worker_id));
        }
        let held = state
            .parked
            .iter_mut()
            .find(|(held, _)| held.worker_id == job.worker_id && held.job_id == job.job_id);
        match held {
            Some((held, released)) => {
                let same = released.is_none()
                    && held.run == job.run
                    && held.reason == job.reason
                    && held.strikes == job.strikes
                    && held.error == job.error
                    && held.parked_at == job.parked_at;
                if same {
                    return Ok(ParkStored::Unchanged);
                }
                let received_at = if released.is_some() {
                    job.received_at
                } else {
                    held.received_at
                };
                *held = ParkedJob { received_at, ..job };
                *released = None;
            }
            None => state.parked.push((job, None)),
        }
        Ok(ParkStored::Recorded)
    }

    async fn parked_job_count(&self, worker_id: &str) -> AppResult<usize> {
        Ok(self
            .state
            .lock()
            .await
            .parked
            .iter()
            .filter(|(job, released)| job.worker_id == worker_id && released.is_none())
            .count())
    }

    async fn parked_job_counts(&self) -> AppResult<HashMap<String, usize>> {
        let mut counts = HashMap::new();
        for (job, released) in &self.state.lock().await.parked {
            if released.is_none() {
                *counts.entry(job.worker_id.clone()).or_insert(0) += 1;
            }
        }
        Ok(counts)
    }

    async fn list_parked_jobs(
        &self,
        worker_id: &str,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<ParkedJob>> {
        let mut jobs: Vec<ParkedJob> = self
            .state
            .lock()
            .await
            .parked
            .iter()
            .filter(|(job, released)| job.worker_id == worker_id && released.is_none())
            .map(|(job, _)| job.clone())
            .collect();
        jobs.sort_by(|a, b| {
            b.parked_at
                .cmp(&a.parked_at)
                .then_with(|| a.job_id.cmp(&b.job_id))
        });
        Ok(jobs.into_iter().skip(offset).take(limit).collect())
    }

    async fn recent_parked_jobs(&self, limit: usize) -> AppResult<Vec<ParkedJob>> {
        let mut jobs: Vec<ParkedJob> = self
            .state
            .lock()
            .await
            .parked
            .iter()
            .filter(|(_, released)| released.is_none())
            .map(|(job, _)| job.clone())
            .collect();
        jobs.sort_by(|a, b| {
            a.worker_id
                .cmp(&b.worker_id)
                .then_with(|| b.parked_at.cmp(&a.parked_at))
                .then_with(|| a.job_id.cmp(&b.job_id))
        });
        jobs.truncate(limit);
        Ok(jobs)
    }

    async fn release_parked_job(
        &self,
        worker_id: &str,
        job_id: &str,
        at: DateTime<Utc>,
    ) -> AppResult<bool> {
        let mut state = self.state.lock().await;
        match state.parked.iter_mut().find(|(job, released)| {
            job.worker_id == worker_id && job.job_id == job_id && released.is_none()
        }) {
            Some((_, released)) => {
                *released = Some(at);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn parked_job_states(
        &self,
        worker_id: &str,
        limit: usize,
    ) -> AppResult<Vec<ParkedJobState>> {
        let mut states: Vec<ParkedJobState> = self
            .state
            .lock()
            .await
            .parked
            .iter()
            .filter(|(job, _)| job.worker_id == worker_id)
            .map(|(job, released)| ParkedJobState {
                job_id: job.job_id.clone(),
                released: released.is_some(),
            })
            .collect();
        states.sort_by(|a, b| a.job_id.cmp(&b.job_id));
        states.truncate(limit);
        Ok(states)
    }

    async fn delete_released_parked_jobs(
        &self,
        worker_id: &str,
        job_ids: &[String],
    ) -> AppResult<()> {
        let gone: std::collections::HashSet<&str> = job_ids.iter().map(String::as_str).collect();
        self.state.lock().await.parked.retain(|(job, released)| {
            !(job.worker_id == worker_id
                && released.is_some()
                && gone.contains(job.job_id.as_str()))
        });
        Ok(())
    }

    async fn record_capabilities(
        &self,
        worker_id: &str,
        capabilities: StoredWorkerCapabilities,
        at: DateTime<Utc>,
    ) -> AppResult<bool> {
        let mut state = self.state.lock().await;
        if !state.workers.iter().any(|worker| worker.id == worker_id) {
            return Err(not_found(worker_id));
        }
        if state
            .capabilities
            .get(worker_id)
            .is_some_and(|(held, _)| held.digest == capabilities.digest)
        {
            return Ok(false);
        }
        state
            .capabilities
            .insert(worker_id.to_string(), (capabilities, at));
        Ok(true)
    }

    async fn capabilities_for(&self, worker_ids: &[String]) -> AppResult<HashMap<String, String>> {
        let state = self.state.lock().await;
        Ok(worker_ids
            .iter()
            .filter_map(|id| {
                state
                    .capabilities
                    .get(id)
                    .map(|(held, _)| (id.clone(), held.json.clone()))
            })
            .collect())
    }
}

/// The default release lookup, against the worker repository on GitHub,
/// unless `SCRYER_MANAGED_TRANSCODE_WORKER_RELEASE_URL` names a mock. The
/// managed worker's installs read the same lookup.
pub fn github_worker_release_lookup() -> Arc<WorkerReleaseLookup> {
    let source = crate::transcoding::local_ffmpeg::release::ReleaseSource::from_env(
        crate::transcoding::local_ffmpeg::release::Product::Worker,
    );
    Arc::new(WorkerReleaseLookup::new(source.latest_url()))
}
