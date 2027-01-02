//! The transcode queue: the open jobs in order, the runs that show the
//! started ones, what the waiting ones wait for, and the dispatcher that
//! gives them to workers.
//!
//! Every open job is held here and written through to the job store on each
//! change. One lock covers the queue, so a change and its store write are
//! never interleaved with another. Nothing here polls: the dispatcher waits
//! for its wake, or for the instant the schedule next changes while jobs are
//! open.
//!
//! A mapped source's content proof reads the source, which may sit on a
//! network share, so it is never taken under the queue lock. A pass that
//! would start a job on an executor with no proof yet leaves the job queued
//! and names the pair; the proof is taken with the lock released, kept in
//! [`TranscodeQueue::proofs`], and the next round starts the job with it. A
//! worker's status takes the proof for its job the same way before it locks.

use crate::transcoding::local_ffmpeg;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration as StdDuration, Instant};

use chrono::{DateTime, Utc};
use futures_util::FutureExt;
use scryer_domain::{AppPermission, MediaFacet, User};
use tokio::sync::{Mutex, Notify};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};

mod bulk_end;
mod destination_start;
mod disc_checks;
mod ends_at_once;
mod fix_level;
mod imported;
mod optical_read;
mod output_check;
mod placement_wait;
mod resume;
mod retry;
mod run_losses;
mod source_analysis;
mod source_reads;
mod source_wait;
#[cfg(test)]
pub(crate) use run_losses::{LOST_RUN_LIMIT, SCRYER_DEATHS_ALLOWED};
mod scratch_start;
mod scratch_tidy;
use scratch_tidy::Tidy;
mod source_watch;
mod summary;
pub use summary::{
    RunningTranscodeJob, TranscodeJobCounts, TranscodeWaitingCount, TranscodeWaitingFor,
};
mod worker_title;
pub(crate) use worker_title::HeldTitleWork;

use super::disc::DiscStage;
use super::plan::{self, PlannedEncoder, TranscodePass};
use super::refusal::TranscodeReason;
use super::{
    AssemblyMetadata, AssemblyRequest, DiscAppendFailure, DiscAppendFault, DiscAppendRequest,
    DiscAppended, JoinProgress, KeptMappedSource, MAX_OPEN_JOBS, MAX_RUNS, SCRATCH_RECHECK,
    TranscodeExecutorKind, TranscodeJob, TranscodeJobFailure, TranscodeJobFilter,
    TranscodeJobStage, TranscodeJobState, TranscodeLedger, TranscodeMappedChoice, TranscodePhase,
    TranscodePiece, TranscodeSource, TranscodeSourceMode, TranscodeSourceUse, TranscodeSubject,
    inside_transcode_scratch, not_found, refusal,
};
use crate::disk::{Disk, Remove};
use crate::domain_events::DomainEventActor;
use crate::import::workflow::disc_import::{EndedDiscCopy, settle_ended_disc_copies};
use crate::reason_codes::StoredReason;
use crate::transcoding::availability;
use crate::transcoding::content::TitleContentSignals;
use crate::transcoding::executors::ExecutorRef;
use crate::transcoding::record::{
    EncoderInput, RecordExecutor, RecordWorker, ToolIdentity, TranscodeRecord,
};
use crate::transcoding::schedule::TranscodeAllowance;
use crate::transcoding::storage_mappings::{self, MappedSource};
use crate::transcoding::threads::ExecutorThreads;
use crate::transcoding::workers::{TranscodeWorkerView, WorkerCheckIn, WorkerStatus};
use crate::{
    AppError, AppResult, AppUseCase, AttachedControls, JobKey, JobProgressUnit, JobRunActivity,
    JobRunControlHooks, JobRunHandle, JobRunOutcome, JobRunProgress, JobRunQueueSlot,
    JobRunRegistration, JobRunSourceMode, JobRunSourceRead, JobRunStatus, JobRunSubject, JobRunsOn,
    JobTriggerSource, RefusalFact,
};

/// Longest worker or join detail kept on a job, in bytes.
const MAX_DETAIL_BYTES: usize = 4096;
/// Least time between two rate readings of a running job.
const RATE_INTERVAL: StdDuration = StdDuration::from_secs(2);
/// Least time between two announcements that the copies of a read disc's
/// titles came further.
const COPY_PROGRESS_EVERY: StdDuration = StdDuration::from_secs(10);
/// How often a join that moved is shown on its run.
const JOIN_PROGRESS_EVERY: StdDuration = StdDuration::from_secs(1);
/// How long the dispatcher waits before trying again after a pass failed.
const RETRY_AFTER_ERROR: StdDuration = StdDuration::from_secs(30);
/// How long a job's next run waits for the report of the run that was
/// stopped before it: longer than a worker gives a pass to stop.
const LATE_REPORT_WAIT: StdDuration = StdDuration::from_secs(60);
/// How often in a row a worker that does not say it is paused may refuse a
/// job as one that takes nothing now; after that the job fails.
const MOST_UNEXPLAINED_REFUSALS: u32 = 5;
/// Bound on one read of the scratch volume's free space.
const SCRATCH_SPACE_READ_TIMEOUT: StdDuration = StdDuration::from_secs(10);

/// What queueing a rule's transcodes did, by media file id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RuleTranscodeQueueing {
    pub(crate) queued: Vec<String>,
    /// Files that already had a job that has not ended.
    pub(crate) already_open: Vec<String>,
    /// Files the profile cannot plan for, with the refusal code.
    pub(crate) refused: Vec<(String, TranscodeReason)>,
    /// Files the profile leaves as they are ([`plan::changes_nothing`]):
    /// no job, as for a file the profile already produced.
    pub(crate) unchanged: Vec<String>,
}

/// An operator's control of a job that has no run yet.
#[derive(Clone, Copy, Debug)]
enum WaitingControl {
    Pause,
    Resume,
}

/// A job ended but not yet stored, with what its end does after the write.
struct TranscodeJobEnd {
    job: TranscodeJob,
    worker: Option<String>,
    outcome_reason: Option<&'static str>,
    end: TranscodeJobState,
    reason: Option<TranscodeReason>,
    /// For a disc read, the bytes its last run had received.
    received: u64,
}

fn new_transcode_job(
    file: &crate::TitleMediaFile,
    facet: Option<MediaFacet>,
    profile: &crate::transcode_profiles::TranscodeProfile,
    plan: plan::TranscodePlan,
    origin: &TranscodeJobOrigin,
    now: DateTime<Utc>,
) -> TranscodeJob {
    TranscodeJob {
        id: scryer_domain::Id::new().0,
        subject: TranscodeSubject::media_file(file.id.clone()),
        title_id: file.title_id.clone(),
        facet,
        episode_id: file.episode_id.clone(),
        profile_id: profile.id.clone(),
        profile_revision: profile.revision,
        executor: TranscodeExecutorKind::RemoteWorker,
        state: TranscodeJobState::Queued,
        worker_id: None,
        run: 0,
        failed_runs: 0,
        confirmed_segments: 0,
        plan,
        ledger: TranscodeLedger::default(),
        disc: None,
        optical: None,
        source_path: file.file_path.clone(),
        source_size: u64::try_from(file.size_bytes).unwrap_or(0),
        output_path: None,
        output_size: None,
        output_blake3: None,
        reason: None,
        reason_facts: Vec::new(),
        detail: None,
        failure: None,
        job_run_id: None,
        queued_by: origin.queued_by.clone(),
        queued_at: now,
        started_at: None,
        updated_at: now,
        finished_at: None,
        original: origin.original,
        started_by: origin.trigger,
        started_by_ref_id: origin.trigger_ref_id.clone(),
        placement_settle: false,
    }
}

/// What a held disc import queues: its title copied into one file for the
/// film the import is for.
#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(crate) struct DiscImportJob {
    pub(crate) import_id: String,
    /// The film's title in the library.
    pub(crate) title_id: String,
    pub(crate) facet: Option<MediaFacet>,
    pub(crate) disc: super::disc::DiscRemux,
    /// The import copies one title only, as a disc folder download does: a
    /// copy of any title is refused while another has not ended. A disc
    /// read from a drive copies each chosen title by its own job.
    pub(crate) sole_copy: bool,
    /// The title's file, when the disc's read made it already: nothing is
    /// copied then, and the job goes on from it as from a copy it made.
    /// [`AppUseCase::go_on_with_delivered_titles`] starts it.
    pub(crate) delivered: Option<DeliveredTitle>,
}

/// A disc title's whole file in an optical import's folder.
#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(crate) struct DeliveredTitle {
    pub(crate) path: String,
    pub(crate) size: u64,
    pub(crate) blake3: String,
}

/// Who or what queues a job, and the original-file choice it carries.
#[derive(Clone, Debug)]
pub(crate) struct TranscodeJobOrigin {
    pub(crate) queued_by: Option<String>,
    pub(crate) original: Option<crate::transcode_profiles::TranscodeOriginal>,
    pub(crate) trigger: JobTriggerSource,
    /// The rule or quality profile that queued it.
    pub(crate) trigger_ref_id: Option<String>,
}

/// The queue's shared state. Held by the services; see the module docs.
#[derive(Default)]
pub struct TranscodeQueue {
    state: Mutex<QueueState>,
    wake: Notify,
    /// Mapped-source choices taken with the queue lock released, by job and
    /// executor, until the job's next start keeps one on its ledger. Callers
    /// for the same pair share one read.
    proofs: std::sync::Mutex<HashMap<ProofKey, Arc<tokio::sync::OnceCell<TranscodeMappedChoice>>>>,
    /// Run starts decided from what was read with the queue lock released,
    /// by job, until the job's start under the lock takes its own.
    resume_plans: std::sync::Mutex<HashMap<String, resume::ResumePlan>>,
    /// Starts a dispatcher round left for their reads.
    resume_wanted: std::sync::Mutex<Vec<resume::ResumeWanted>>,
    /// The bit depths each worker's encoders list, by worker id, from the
    /// capabilities its connection's check-in sent. Kept in memory: every
    /// connection checks in before it is given work.
    encoder_depths: std::sync::Mutex<HashMap<String, Arc<plan::EncoderDepths>>>,
    /// Each worker's failed passes since its last good one, by worker id.
    /// Kept in memory: a restart, a new check-in or a good pass clears it.
    failing: std::sync::Mutex<HashMap<String, FailStreak>>,
    /// Joins that wait for room in Scryer's scratch, and the room the joins
    /// under way have taken. One task rechecks the waiting joins; it runs
    /// only while a join waits.
    scratch_waits: std::sync::Mutex<ScratchWaits>,
    /// Rung when scratch may have room again: the waiting joins are checked
    /// at once instead of at the next [`SCRATCH_RECHECK`].
    scratch_recheck: Notify,
    /// Held by a join from its space check until it has taken its room, so
    /// two joins never count the same free bytes.
    scratch_check: tokio::sync::Mutex<()>,
    /// The removals from scratch that changes under the lock queued, run
    /// with it released.
    tidy: scratch_tidy::ScratchTidy,
    /// The reads of the sources whose jobs' plans must be renewed.
    source_reads: std::sync::Mutex<source_reads::SourceReads>,
    /// Running jobs whose workers are away, and the waits after lost runs.
    losses: run_losses::RunLosses,
    /// What each queued job no run shows waits for, by job id, as the last
    /// dispatch pass found it: what Activity's page of waiting jobs shows.
    waiting_for: std::sync::Mutex<HashMap<String, TranscodeReason>>,
    /// Destination checks for jobs that never ran, taken with the queue
    /// lock released before their first start.
    destination_checks: std::sync::Mutex<destination_start::DestinationChecks>,
    /// Bumped whenever the jobs no run shows change: one is queued, starts,
    /// ends, is paused or resumed, or waits for something else.
    waiting_changed: tokio::sync::watch::Sender<u64>,
    /// Bumped whenever what the lists of workers and SSH hosts show may have
    /// changed.
    workers_changed: tokio::sync::watch::Sender<u64>,
    /// The workers that wait for an administrator to compare their code.
    pub(crate) pairings: crate::transcoding::workers::pairing::Pairings,
    /// The workers Scryer starts itself and keeps running.
    pub(crate) started: crate::transcoding::started_workers::StartedWorkers,
    /// Scryer's own worker: its supervisor, and the managed ffmpeg's install.
    pub(crate) local: crate::transcoding::local_ffmpeg::LocalRuns,
    /// The executors a trial of Expert arguments holds, by executor id: the
    /// dispatcher gives them no job until the trial lets go. Taken with the
    /// queue lock held, so a trial and a start never both take one executor.
    trials: std::sync::Mutex<HashSet<String>>,
    /// The workers that would take nothing new, by a refusal the status that
    /// says so had not come before.
    refusals: std::sync::Mutex<WorkerRefusals>,
    /// Workers with a disc read that waits for its disc, as the last
    /// dispatch pass that decided found them. A drive report from one of
    /// them is decided at once; reports from others ring nothing.
    disc_waits: std::sync::Mutex<HashSet<String>>,
    /// Counts the drive reports from those workers, so a pass decides again
    /// after one even when nothing else changed.
    disc_reports: std::sync::atomic::AtomicU64,
    /// Bumped with every report of a worker's drives, for what waits for a
    /// drive beside the queue.
    drives_changed: tokio::sync::watch::Sender<u64>,
    /// The checks of the discs put in for reads that wait for theirs.
    disc_checks: std::sync::Mutex<disc_checks::DiscChecks>,
    /// The work beside the queue's lock that a disc read's end or its
    /// returned disc starts. The dispatcher ends it before it returns.
    optical_tasks: tokio_util::task::TaskTracker,
    /// Cancelled when the dispatcher stops: what [`Self::optical_tasks`]
    /// waits for ends then.
    optical_stop: CancellationToken,
    /// Counts of what is held of disc reads, going on beside the queue.
    optical_counts: optical_read::OpticalCounts,
    /// Each user's comparison of a profile's encode with its source.
    pub(crate) compares: crate::transcoding::compare::Comparisons,
    /// Each user's test of Expert arguments that has not ended.
    pub(crate) user_trials: Arc<crate::transcoding::trials::UserTrials>,
    /// Set by a clean shutdown: from then on no job starts and no join
    /// begins, so nothing Scryer runs itself starts after the shutdown
    /// marked what was under way.
    pub(crate) stopping: std::sync::atomic::AtomicBool,
    /// The clean shutdown's marking of the jobs Scryer runs part of itself:
    /// done once, and awaited by every caller.
    clean_stop: tokio::sync::OnceCell<()>,
    /// Holds each proof read open until a test lets it go.
    #[cfg(test)]
    proof_gate: std::sync::Mutex<Option<Arc<ProofGate>>>,
    /// Holds each placement, once it has begun, until a test lets it go.
    #[cfg(test)]
    placement_gate: std::sync::Mutex<Option<Arc<ProofGate>>>,
    /// Holds each operator control of a job, once its permission is read
    /// and before it takes the queue lock, until a test lets it go.
    #[cfg(test)]
    control_gate: std::sync::Mutex<Option<Arc<ProofGate>>>,
    /// The scratch volume's free bytes as a test sets them, in place of a
    /// read of the volume.
    #[cfg(test)]
    scratch_free: std::sync::Mutex<Option<u64>>,
    /// The instant schedules are read at in tests, in place of the clock.
    #[cfg(test)]
    schedule_now: std::sync::Mutex<Option<DateTime<Utc>>>,
    /// The time between rechecks of waiting joins as a test sets it.
    #[cfg(test)]
    scratch_recheck_every: std::sync::Mutex<Option<StdDuration>>,
    /// How often joins are shown as a test sets it.
    #[cfg(test)]
    join_progress_every: std::sync::Mutex<Option<StdDuration>>,
    /// Every library volume's free bytes as a test sets them, in place of a
    /// read of the volume.
    #[cfg(test)]
    library_free: std::sync::Mutex<Option<u64>>,
    /// A waiting placement's first wait as a test sets it.
    #[cfg(test)]
    placement_retry_first: std::sync::Mutex<Option<StdDuration>>,
}

/// A test's hold on proof reads: each read adds a permit to `entered`, then
/// waits for one on `release`.
#[cfg(test)]
pub(crate) struct ProofGate {
    pub(crate) entered: tokio::sync::Semaphore,
    pub(crate) release: tokio::sync::Semaphore,
}

#[cfg(test)]
impl Default for ProofGate {
    fn default() -> Self {
        Self {
            entered: tokio::sync::Semaphore::new(0),
            release: tokio::sync::Semaphore::new(0),
        }
    }
}

/// A job and the worker its proof is for.
type ProofKey = (String, String);

/// The joins waiting for scratch space, the task that rechecks them, and
/// the room the joins under way have taken.
#[derive(Default)]
struct ScratchWaits {
    /// Jobs whose join is tried again at the next recheck.
    jobs: std::collections::BTreeSet<String>,
    /// Whether the recheck task is running. Set and cleared under this
    /// lock, together with `jobs`, so a waiting join always has one.
    waiter: bool,
    /// Counts the times scratch may have gained room. A join that found too
    /// little room reads it before its check; if it changed by the time the
    /// join waits, the join is rechecked at once.
    freed: u64,
    /// The bytes each join under way may still write, by job: taken when
    /// its space check passes and given back when its join ends. A space
    /// check counts them as used.
    reserved: HashMap<String, u64>,
    /// The room each disc job holds for its title, by job: the bytes it has
    /// still to add and the largest item's piece. Taken at its first
    /// append's space check, it shrinks as items are added and goes when
    /// the title is copied or the job ends. A space check counts it as used.
    disc: HashMap<String, u64>,
    /// The room each running job holds for its run, by job: what the run may
    /// still write. A space check counts it as used, but for the job's own
    /// uploads.
    runs: HashMap<String, u64>,
    /// Queued jobs whose start waits for room in scratch: each recheck rings
    /// the dispatcher for them.
    starts: std::collections::BTreeSet<String>,
    /// Placements that wait to be tried again, by job.
    placements: HashMap<String, placement_wait::PlacementWait>,
    /// Queued jobs whose sources wait to be read again, by job.
    sources: HashMap<String, source_wait::SourceWait>,
    /// The library roots found away when a source was read, until they list
    /// their entries again: at most one entry a root.
    source_roots: HashMap<PathBuf, source_wait::RootWait>,
    #[cfg(test)]
    root_looks: u64,
    #[cfg(test)]
    waiters_started: u64,
    #[cfg(test)]
    rounds: u64,
    /// Placements not begun because a shutdown had begun.
    #[cfg(test)]
    placements_stopped: u64,
}

/// A join's room in scratch: held from its space check until the join ends.
/// Giving it back rechecks the joins that wait.
struct ScratchReservation {
    queue: Arc<TranscodeQueue>,
    job_id: String,
}

impl ScratchReservation {
    fn take(queue: &Arc<TranscodeQueue>, job_id: &str, bytes: u64) -> Self {
        queue
            .scratch_waits()
            .reserved
            .insert(job_id.to_string(), bytes);
        Self {
            queue: queue.clone(),
            job_id: job_id.to_string(),
        }
    }
}

impl Drop for ScratchReservation {
    fn drop(&mut self) {
        self.queue.scratch_waits().reserved.remove(&self.job_id);
        self.queue.recheck_scratch();
    }
}

/// A proof a start needs and does not have: taken after the lock is
/// released.
struct ProofWanted {
    job_id: String,
    worker_id: String,
    source_path: String,
}

impl TranscodeQueue {
    /// Ask the dispatcher for a pass. A ring while it is busy is kept, so
    /// none is lost.
    pub fn ring(&self) {
        self.wake.notify_one();
    }

    fn disc_waits(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.disc_waits
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// A worker reported its drives. When a disc read waits there for its
    /// disc, a pass decides again whether it may start.
    pub(crate) fn note_drives_reported(&self, worker_id: &str) {
        self.drives_changed
            .send_modify(|reports| *reports = reports.wrapping_add(1));
        if self.disc_waits().contains(worker_id) {
            self.disc_reports
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.ring();
        }
    }

    /// The reports of the workers' drives from now on.
    pub(crate) fn drive_reports(&self) -> tokio::sync::watch::Receiver<u64> {
        self.drives_changed.subscribe()
    }

    /// Note that a disc read on `worker_id` waits for its disc.
    pub(super) fn note_disc_wait(&self, worker_id: &str) {
        self.disc_waits().insert(worker_id.to_string());
    }

    fn refusals(&self) -> std::sync::MutexGuard<'_, WorkerRefusals> {
        self.refusals
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// Whether `worker_id` refused work as one that takes none, and no status
    /// of it was taken since.
    pub(crate) fn refuses_work(&self, worker_id: &str) -> bool {
        self.refusals().waiting.contains(worker_id)
    }

    /// `worker_id` refused `job_id` as one that takes nothing now. Until its
    /// next status it is given nothing. Whether it did so more than
    /// [`MOST_UNEXPLAINED_REFUSALS`] times in a row with no status that says
    /// it is `paused`: then waiting for it changes nothing.
    fn note_work_refused(&self, worker_id: &str, job_id: &str, paused: bool) -> bool {
        let mut refusals = self.refusals();
        refusals.waiting.insert(worker_id.to_string());
        if paused {
            refusals.unexplained.remove(job_id);
            return false;
        }
        let count = refusals
            .unexplained
            .entry(job_id.to_string())
            .or_insert_with(|| (worker_id.to_string(), 0));
        if count.0 != worker_id {
            *count = (worker_id.to_string(), 0);
        }
        count.1 = count.1.saturating_add(1);
        count.1 > MOST_UNEXPLAINED_REFUSALS
    }

    /// A status of `worker_id` was taken: from here on it says itself whether
    /// it takes work. One that is `paused` explains what it refused.
    pub(crate) fn worker_status_taken(&self, worker_id: &str, paused: bool) {
        let mut refusals = self.refusals();
        refusals.waiting.remove(worker_id);
        if paused {
            refusals
                .unexplained
                .retain(|_, (worker, _)| worker != worker_id);
        }
    }

    /// Forget refusals of jobs no longer open and of workers no longer known.
    fn prune_refusals(&self, open: &HashMap<String, TranscodeJob>, views: &[TranscodeWorkerView]) {
        let mut refusals = self.refusals();
        refusals
            .unexplained
            .retain(|job_id, _| open.contains_key(job_id));
        refusals
            .waiting
            .retain(|worker| views.iter().any(|view| view.worker.id == *worker));
    }

    fn trials(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.trials
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// The executors a trial holds, sorted.
    pub(crate) fn trialing(&self) -> Vec<String> {
        let mut trialing: Vec<String> = self.trials().iter().cloned().collect();
        trialing.sort_unstable();
        trialing
    }

    /// Let go of the executor a trial held, and ask for a pass: it may take
    /// a job again.
    pub(crate) fn release_trial(&self, executor_id: &str) {
        if self.trials().remove(executor_id) {
            self.ring();
        }
    }

    /// Wait for the queue to be rung, taking a ring that came first.
    #[cfg(test)]
    pub(crate) async fn rung(&self) {
        self.wake.notified().await;
    }

    /// The jobs no run shows changed.
    fn note_waiting_changed(&self) {
        self.waiting_changed
            .send_modify(|version| *version = version.wrapping_add(1));
    }

    /// Changes to the jobs no run shows, as a count that grows.
    pub fn subscribe_waiting(&self) -> tokio::sync::watch::Receiver<u64> {
        self.waiting_changed.subscribe()
    }

    /// What the lists of workers and SSH hosts show may have changed.
    pub(crate) fn note_workers_changed(&self) {
        self.workers_changed
            .send_modify(|version| *version = version.wrapping_add(1));
    }

    /// Changes to what the lists of workers and SSH hosts show, as a count
    /// that grows.
    pub(crate) fn subscribe_workers(&self) -> tokio::sync::watch::Receiver<u64> {
        self.workers_changed.subscribe()
    }

    fn waiting_for(&self) -> std::sync::MutexGuard<'_, HashMap<String, TranscodeReason>> {
        self.waiting_for
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// Whether a ring is waiting for the dispatcher; takes it.
    #[cfg(test)]
    pub(crate) async fn take_ring(&self) -> bool {
        tokio::time::timeout(StdDuration::ZERO, self.wake.notified())
            .await
            .is_ok()
    }

    fn scratch_waits(&self) -> std::sync::MutexGuard<'_, ScratchWaits> {
        self.scratch_waits
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// Scratch may have room again: check the joins that wait for it now. A
    /// join whose check found too little room before this call and that
    /// starts waiting after it is checked again at once too.
    pub(crate) fn recheck_scratch(&self) {
        let mut waits = self.scratch_waits();
        waits.freed = waits.freed.wrapping_add(1);
        if waits.waiter {
            self.scratch_recheck.notify_one();
        }
    }

    /// The bytes the joins under way, the disc jobs' titles and the running
    /// jobs' runs may still write, but for the run of `own`.
    fn scratch_reserved_except(&self, own: Option<&str>) -> u64 {
        let waits = self.scratch_waits();
        let runs = waits
            .runs
            .iter()
            .filter(|(job_id, _)| Some(job_id.as_str()) != own)
            .map(|(_, bytes)| bytes);
        waits
            .reserved
            .values()
            .chain(waits.disc.values())
            .chain(runs)
            .fold(0u64, |sum, bytes| sum.saturating_add(*bytes))
    }

    /// Whether a disc job holds room in scratch for its title.
    fn holds_disc_scratch(&self, job_id: &str) -> bool {
        self.scratch_waits().disc.contains_key(job_id)
    }

    /// Give back a disc job's room in scratch, rechecking the joins that
    /// wait when it held any.
    fn release_disc_scratch(&self, job_id: &str) {
        let held = self.scratch_waits().disc.remove(job_id);
        if held.is_some() {
            self.recheck_scratch();
        }
    }

    /// Keep a disc job's room in scratch in step with the job after a
    /// change to it. A job with items added holds the bytes it has still to
    /// add and the largest item's piece, so the room is also rebuilt from
    /// the stored count after a restart; a job with none added keeps what
    /// its first space check took. A job whose title is copied, or that
    /// ended, holds none. Room that shrinks or goes rechecks the joins that
    /// wait.
    fn note_disc_scratch(&self, job: &TranscodeJob) {
        let Some(disc) = job.disc.as_ref() else {
            return;
        };
        if !(job.state.is_open() && in_remux_stage(job) && job.output_blake3.is_none()) {
            self.release_disc_scratch(&job.id);
            return;
        }
        // A DVD title's first piece is kept before its first space check.
        if disc.appended == 0 && disc.copied_items() <= 1 {
            return;
        }
        let room = disc.scratch_need();
        let held = self.scratch_waits().disc.insert(job.id.clone(), room);
        if held.is_some_and(|held| room < held) {
            self.recheck_scratch();
        }
    }

    /// The time between rechecks of joins that wait for scratch space.
    fn scratch_recheck_every(&self) -> StdDuration {
        #[cfg(test)]
        if let Some(every) = *self
            .scratch_recheck_every
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
        {
            return every;
        }
        SCRATCH_RECHECK
    }

    fn join_progress_every(&self) -> StdDuration {
        #[cfg(test)]
        if let Some(every) = *self
            .join_progress_every
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
        {
            return every;
        }
        JOIN_PROGRESS_EVERY
    }

    /// Show joins every `every` from now on.
    #[cfg(test)]
    pub(crate) fn set_join_progress_every(&self, every: StdDuration) {
        *self
            .join_progress_every
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(every);
    }

    /// Recheck waiting joins only every `every` from now on.
    #[cfg(test)]
    pub(crate) fn set_scratch_recheck_every(&self, every: StdDuration) {
        *self
            .scratch_recheck_every
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(every);
    }

    /// The instant schedules are read at.
    pub(crate) fn now(&self) -> DateTime<Utc> {
        #[cfg(test)]
        if let Some(now) = *self
            .schedule_now
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
        {
            return now;
        }
        Utc::now()
    }

    /// Read schedules at `now` from now on.
    #[cfg(test)]
    pub(crate) fn set_schedule_now(&self, now: DateTime<Utc>) {
        *self
            .schedule_now
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(now);
    }

    /// Report `free` bytes free in scratch from now on, without reading the
    /// volume.
    #[cfg(test)]
    pub(crate) fn set_scratch_free(&self, free: u64) {
        *self
            .scratch_free
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(free);
    }

    /// The jobs whose joins hold room in scratch.
    #[cfg(test)]
    pub(crate) fn scratch_reserved_by(&self) -> Vec<String> {
        let mut jobs: Vec<String> = self.scratch_waits().reserved.keys().cloned().collect();
        jobs.sort();
        jobs
    }

    /// The room a disc job holds in scratch for its title.
    #[cfg(test)]
    pub(crate) fn disc_scratch_held(&self, job_id: &str) -> Option<u64> {
        self.scratch_waits().disc.get(job_id).copied()
    }

    /// The joins waiting for scratch space, whether the recheck task runs,
    /// how many recheck tasks were started, and how many rechecks ran.
    #[cfg(test)]
    pub(crate) fn scratch_waiting(&self) -> (Vec<String>, bool, u64, u64) {
        let waits = self.scratch_waits();
        (
            waits.jobs.iter().cloned().collect(),
            waits.waiter,
            waits.waiters_started,
            waits.rounds,
        )
    }

    fn proof_cell(&self, key: &ProofKey) -> Arc<tokio::sync::OnceCell<TranscodeMappedChoice>> {
        let mut proofs = self
            .proofs
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        proofs.entry(key.clone()).or_default().clone()
    }

    /// A taken choice for this pair, removed: it is kept on the job's ledger
    /// from here on.
    fn take_proof(&self, key: &ProofKey) -> Option<TranscodeMappedChoice> {
        let mut proofs = self
            .proofs
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let ready = proofs.get(key)?.get().cloned()?;
        proofs.remove(key);
        Some(ready)
    }

    fn has_proof(&self, key: &ProofKey) -> bool {
        let proofs = self
            .proofs
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        proofs.get(key).is_some_and(|cell| cell.initialized())
    }

    /// Forget choices for jobs no longer open.
    fn prune_proofs(&self, open: &HashMap<String, TranscodeJob>) {
        let mut proofs = self
            .proofs
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        proofs.retain(|(job_id, _), _| open.contains_key(job_id));
    }

    /// Keep a worker's encoder depths; rings the dispatcher when they
    /// changed.
    pub fn note_encoder_depths(&self, worker_id: &str, depths: plan::EncoderDepths) {
        let changed = {
            let mut held = self
                .encoder_depths
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            if held.get(worker_id).is_some_and(|kept| **kept == depths) {
                false
            } else {
                held.insert(worker_id.to_string(), Arc::new(depths));
                true
            }
        };
        if changed {
            self.ring();
        }
    }

    pub(crate) fn encoder_depths(&self, worker_id: &str) -> Option<Arc<plan::EncoderDepths>> {
        self.encoder_depths
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .get(worker_id)
            .cloned()
    }

    /// Count a failed pass of `job_id` against its worker.
    pub(crate) fn note_failed_pass(&self, worker_id: &str, job_id: &str) {
        let mut failing = self
            .failing
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let streak = failing.entry(worker_id.to_string()).or_default();
        let was_parked = streak.parks();
        streak.passes = streak.passes.saturating_add(1);
        if streak.jobs.len() < WORKER_FAILED_PASS_LIMIT as usize {
            streak.jobs.insert(job_id.to_string());
        }
        let parks = streak.parks() && !was_parked;
        drop(failing);
        if parks {
            self.note_workers_changed();
        }
    }

    /// Forget a worker's failed passes: it finished a pass, or checked in
    /// again. Rings the dispatcher when that lets the worker work again.
    pub fn clear_failed_passes(&self, worker_id: &str) {
        let was_parked = self
            .failing
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .remove(worker_id)
            .is_some_and(|streak| streak.parks());
        if was_parked {
            self.ring();
            self.note_workers_changed();
        }
    }

    /// Whether the worker failed too many passes in a row, across more than
    /// one job, to be given another until it checks in again.
    pub fn worker_parked_for_failures(&self, worker_id: &str) -> bool {
        self.failing
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .get(worker_id)
            .is_some_and(FailStreak::parks)
    }
}

/// How many passes in a row a worker may fail, across more than one job,
/// before it is given no more jobs until it checks in again.
pub const WORKER_FAILED_PASS_LIMIT: u32 = 5;

/// Refuses one more job when the queue is full.
fn ensure_room_for_job(state: &QueueState) -> AppResult<()> {
    if state.jobs.len() < MAX_OPEN_JOBS {
        return Ok(());
    }
    Err(AppError::validation_refused_with_facts(
        refusal::JobReason::QueueFull,
        format!("At most {MAX_OPEN_JOBS} transcode jobs can wait or run at once."),
        vec![RefusalFact::new(
            refusal::MAX_OPEN_JOBS_FACT,
            MAX_OPEN_JOBS.to_string(),
        )],
    ))
}

fn already_queued() -> AppError {
    AppError::validation_refused(
        refusal::JobReason::AlreadyQueued,
        "The media file already has a transcode that has not ended.",
    )
}

/// A worker's failed passes since its last good one.
#[derive(Default)]
struct FailStreak {
    passes: u32,
    /// The jobs those passes were of, up to the limit.
    jobs: HashSet<String>,
}

impl FailStreak {
    fn parks(&self) -> bool {
        self.passes >= WORKER_FAILED_PASS_LIMIT && self.jobs.len() > 1
    }
}

const ENCODER: &str = "encoder";

/// Existing file and folder jobs both use the encoder. Exhaustive so new
/// sources have to choose a resource when they join the queue.
fn job_resource(job: &TranscodeJob) -> &str {
    match &job.subject {
        TranscodeSubject::MediaFile { .. } | TranscodeSubject::DiscImport { .. } => ENCODER,
        TranscodeSubject::OpticalDisc { .. } => {
            job.optical.as_ref().map_or(ENCODER, |read| read.resource())
        }
    }
}

/// Worker, then resource, then the optional id supplied by the worker.
type ResourceHolds = HashMap<String, HashMap<String, Option<String>>>;

/// What is known of workers from work they refused as ones that take none:
/// a worker says it is paused or ending in a status, which may come after
/// the refusal.
#[derive(Default)]
struct WorkerRefusals {
    /// Workers with such a refusal and no status since; at most one entry
    /// per known worker.
    waiting: HashSet<String>,
    /// The worker that last refused each open job so and how often in a row
    /// without a status that explains it, by job id.
    unexplained: HashMap<String, (String, u32)>,
}

/// The report still to come of a stopped run: whether the run gave its film
/// the film's rate is in it, and the pieces it left are joined only when that
/// is known.
struct LateReport {
    worker_id: String,
    run: u32,
    /// The job starts without it from here on.
    until: DateTime<Utc>,
}

#[derive(Default)]
struct QueueState {
    /// Whether the open jobs were read from the store.
    loaded: bool,
    /// Open jobs by id.
    jobs: HashMap<String, TranscodeJob>,
    /// Open job ids, oldest queued first.
    order: Vec<String>,
    /// The run that shows each open job.
    runs: HashMap<String, JobRunHandle>,
    /// When each worker last gave a job back.
    idle_since: HashMap<String, DateTime<Utc>>,
    /// A refusal blocks only the resource that refused the job.
    holding_elsewhere: ResourceHolds,
    /// The last rate reading of each running job.
    marks: HashMap<String, ProgressMark>,
    /// The workers a job's passes failed on, by job id: its next run goes
    /// to another worker when one is free to take it.
    failed_on: HashMap<String, HashSet<String>>,
    /// The workers that refused a job's pass as one they cannot run (a
    /// subtitle their ffmpeg cannot convert), by job id: the job never goes
    /// back to them.
    cannot_on: HashMap<String, HashSet<String>>,
    /// When a job whose worker had no room for its title's file tries again,
    /// by job id. The room comes back with nothing told to Scryer.
    title_room_at: HashMap<String, DateTime<Utc>>,
    /// Jobs whose joined file is being verified and placed. Placement is
    /// the point of no return: a cancel or pause does not end such a job,
    /// which ends placed or failed.
    placing: HashSet<String>,
    /// The tasks that place the files of disc reads, by job id. Each takes
    /// its entry out when it ends; its jobs are in `placing` until then.
    optical_placements: HashMap<String, tokio::task::JoinHandle<AppResult<()>>>,
    /// Jobs Scryer died under while it placed them, until the check of
    /// whether that placement landed ends them placed or failed. A clean
    /// shutdown does not mark them, so a later start never places them in
    /// full.
    settling: HashSet<String>,
    /// Clean-shutdown marks a load took from the store and did not finish
    /// with: the store no longer holds them, so they are kept here, with
    /// later takes added, until a load succeeds.
    held_clean_stops: HashSet<String>,
    /// Jobs whose death under a part Scryer runs itself a load wrote before
    /// it failed later on: the next load does not count that death again.
    counted_deaths: HashSet<String>,
    /// Open jobs that are not queued: running, paused or waiting for a join.
    /// The dispatcher's first walk and the worker lookups read only these.
    active: HashSet<String>,
    /// Bumped on every change to the open jobs.
    version: u64,
    /// What the last dispatch pass read. A pass that would read the same
    /// does nothing: it would decide and write nothing new.
    last_pass: Option<PassInputs>,
    /// The latest ends of disc copies, by import, newest last: what a wait
    /// the import writes after its copy ended is turned into. At most
    /// [`ENDED_DISC_COPIES_KEPT`]; an end that fell out is written unknown.
    ended_disc_copies: std::collections::VecDeque<(String, scryer_domain::DiscCopyEnd)>,
    /// Each running optical read's progress not yet written and when it
    /// last wrote it; one entry per read on a worker.
    optical_noted: HashMap<String, optical_read::OpticalReadNoted>,
    /// When the progress of each import's copies was last announced, by its
    /// import record: only imports announced within [`COPY_PROGRESS_EVERY`].
    copy_progress_told: HashMap<String, Instant>,
    /// The worker of each open read whose refused run was counted from its
    /// pass's report: the notice that refuses the same run may still come,
    /// and names no run.
    refusal_notices_due: HashMap<String, String>,
    /// The late reports open jobs wait for before their next run, by job id.
    late_reports: HashMap<String, LateReport>,
}

impl QueueState {
    /// What the open job `id` does now.
    fn stage(&self, id: &str) -> Option<TranscodeJobStage> {
        TranscodeJobStage::of(self.jobs.get(id)?)
    }

    /// The import of `job` when storing it moves an open copy to another
    /// stage. The end of a copy is told by the import itself.
    fn moves_import<'a>(&self, job: &'a TranscodeJob) -> Option<&'a str> {
        let import_id = job.subject.import_id()?;
        let stage = TranscodeJobStage::of(job)?;
        (self.stage(&job.id) != Some(stage)).then_some(import_id)
    }

    /// Whether the progress of a copy of `import_id` is to be announced at
    /// `now`: at most once every [`COPY_PROGRESS_EVERY`] for an import,
    /// however many of its titles copy.
    fn tells_copy_progress(&mut self, import_id: &str, now: Instant) -> bool {
        self.copy_progress_told
            .retain(|_, told| now.saturating_duration_since(*told) < COPY_PROGRESS_EVERY);
        if self.copy_progress_told.contains_key(import_id) {
            return false;
        }
        self.copy_progress_told.insert(import_id.to_string(), now);
        true
    }
}

/// How many disc copies' ends the queue keeps for imports that write their
/// wait late.
const ENDED_DISC_COPIES_KEPT: usize = 256;

/// Everything a dispatch pass decides from.
#[derive(PartialEq)]
struct PassInputs {
    version: u64,
    /// The instance's pause switch.
    paused: bool,
    /// Whether any worker may run jobs now.
    any_open: bool,
    workers: Vec<WorkerInputs>,
    holding_elsewhere: ResourceHolds,
    /// The executors a trial holds, sorted.
    trialing: Vec<String>,
    /// Drive reports from workers where a disc read waits for its disc.
    disc_reports: u64,
}

/// The part of a worker's view a dispatch pass decides from.
#[derive(PartialEq)]
struct WorkerInputs {
    id: String,
    eligible: bool,
    connected: bool,
    gone: bool,
    /// Whether its schedule and the pause switch let it run jobs now.
    open: bool,
    check_in: Option<WorkerCheckIn>,
    depths: Option<Arc<plan::EncoderDepths>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ProgressMark {
    at: Instant,
    /// Encoded media time, in microseconds.
    done: u64,
    /// Media seconds encoded per second.
    rate: Option<f64>,
}

/// The rate reading after a report of `encoded_us` at `now`: kept as it is
/// within [`RATE_INTERVAL`] of the last reading, measured from it after
/// that, and started again when the encoded time went back (a new run).
fn next_mark(last: Option<ProgressMark>, now: Instant, encoded_us: u64) -> ProgressMark {
    match last {
        Some(mark) if now.duration_since(mark.at) < RATE_INTERVAL => mark,
        Some(mark) if encoded_us >= mark.done => {
            let seconds = now.duration_since(mark.at).as_secs_f64();
            ProgressMark {
                at: now,
                done: encoded_us,
                rate: Some((encoded_us - mark.done) as f64 / 1_000_000.0 / seconds),
            }
        }
        _ => ProgressMark {
            at: now,
            done: encoded_us,
            rate: None,
        },
    }
}

/// A running job's progress in whole seconds of media time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EncodedProgress {
    done: i64,
    total: Option<i64>,
}

/// The progress of a pass that has encoded `encoded_us` of a source
/// `duration_us` long. Every run encodes the source from its start, so the
/// pass's output time is the job's encoded time. The total is the duration
/// rounded up to a whole second, and the done count stays below it: a pass
/// that is still running is never shown complete. With no known duration
/// there is no total, so no fraction.
fn encoded_progress(encoded_us: u64, duration_us: Option<u64>) -> EncodedProgress {
    let encoded_s = i64::try_from(encoded_us / 1_000_000).unwrap_or(i64::MAX);
    match duration_us {
        Some(duration_us) if duration_us > 0 => {
            let total = i64::try_from(duration_us.div_ceil(1_000_000)).unwrap_or(i64::MAX);
            EncodedProgress {
                done: encoded_s.min(total - 1),
                total: Some(total),
            }
        }
        _ => EncodedProgress {
            done: encoded_s,
            total: None,
        },
    }
}

/// What the runs before `job`'s current one have done of its source: the
/// items of a disc title copied already, and nothing of any other source.
fn done_before_run_us(job: &TranscodeJob) -> u64 {
    job.disc
        .as_ref()
        .filter(|_| in_remux_stage(job))
        .map_or(0, super::disc::DiscRemux::copied_us)
}

impl QueueState {
    /// Whether the files a disc read's run delivered are being placed:
    /// nothing else takes, stops or ends that job until they are.
    fn places_read(&self, job_id: &str) -> bool {
        self.placing.contains(job_id)
            && self
                .jobs
                .get(job_id)
                .is_some_and(|job| job.optical.is_some())
    }

    /// Keep the end of a disc copy for its import, replacing an older one.
    fn note_ended_disc_copy(&mut self, import_id: &str, end: scryer_domain::DiscCopyEnd) {
        self.ended_disc_copies.retain(|(id, _)| id != import_id);
        if self.ended_disc_copies.len() == ENDED_DISC_COPIES_KEPT {
            self.ended_disc_copies.pop_front();
        }
        self.ended_disc_copies
            .push_back((import_id.to_string(), end));
    }

    /// The kept end of the import's last disc copy, taken out.
    fn take_ended_disc_copy(&mut self, import_id: &str) -> Option<scryer_domain::DiscCopyEnd> {
        let at = self
            .ended_disc_copies
            .iter()
            .position(|(id, _)| id == import_id)?;
        self.ended_disc_copies.remove(at).map(|(_, end)| end)
    }

    fn insert(&mut self, job: TranscodeJob) {
        let at = self.order.partition_point(|id| {
            self.jobs
                .get(id)
                .is_some_and(|held| held.queued_at <= job.queued_at)
        });
        self.order.insert(at, job.id.clone());
        self.put(job);
    }

    /// Replace an open job already in the order.
    fn put(&mut self, job: TranscodeJob) {
        if job.state == TranscodeJobState::Queued {
            self.active.remove(&job.id);
        } else {
            self.active.insert(job.id.clone());
        }
        self.jobs.insert(job.id.clone(), job);
        self.version += 1;
    }

    fn remove(&mut self, id: &str) -> Option<TranscodeJob> {
        self.order.retain(|held| held != id);
        self.forget(id)
    }

    /// [`Self::remove`] for a job already taken out of the order.
    fn forget(&mut self, id: &str) -> Option<TranscodeJob> {
        self.marks.remove(id);
        self.failed_on.remove(id);
        self.cannot_on.remove(id);
        self.title_room_at.remove(id);
        self.refusal_notices_due.remove(id);
        self.late_reports.remove(id);
        self.active.remove(id);
        self.version += 1;
        self.jobs.remove(id)
    }

    fn release_absent_holds(
        &mut self,
        worker: &str,
        reported: &HashMap<&str, Option<u32>>,
        encoder_idle: bool,
    ) -> bool {
        // A hold the worker did not name a job for ends, beyond the encoder,
        // once every job it reports is one of this queue's on it: nothing
        // else is left to hold that resource.
        let foreign = reported
            .keys()
            .any(|id| self.running_job(worker, id).is_none());
        let Some(holds) = self.holding_elsewhere.get_mut(worker) else {
            return false;
        };
        let before = holds.len();
        holds.retain(|resource, id| match id {
            Some(id) => reported.contains_key(id.as_str()),
            None if resource == ENCODER => !encoder_idle,
            None => foreign,
        });
        let changed = before != holds.len();
        if holds.is_empty() {
            self.holding_elsewhere.remove(worker);
        }
        changed
    }

    fn held_elsewhere(&self, worker: &str, resource: &str) -> bool {
        self.holding_elsewhere
            .get(worker)
            .is_some_and(|held| held.contains_key(resource))
    }

    /// Each resource can hold its own job on a worker.
    fn jobs_of_worker(&self, worker_id: &str) -> impl Iterator<Item = &TranscodeJob> {
        self.active
            .iter()
            .filter_map(move |id| self.running_job(worker_id, id))
    }

    fn running_job(&self, worker_id: &str, id: &str) -> Option<&TranscodeJob> {
        self.jobs.get(id).filter(|job| {
            job.state == TranscodeJobState::Running && job.worker_id.as_deref() == Some(worker_id)
        })
    }
}

/// What a job's current pass reads: its source file, or for a disc job
/// in its copy stage, the byte range of the play item it copies next, from
/// Scryer's disc folder or from the copy its worker holds. A title its
/// worker makes and encodes is every byte range of that copy it plays.
pub(crate) fn transcode_source(job: &TranscodeJob) -> TranscodeSource {
    if let Some(title) = job
        .disc
        .as_ref()
        .filter(|disc| disc.is_worker_title())
        .and_then(super::disc::DiscRemux::kept_title)
    {
        return TranscodeSource::Kept(title);
    }
    if let Some(disc) = job
        .disc
        .as_ref()
        .filter(|disc| disc.stage == DiscStage::Remux)
        && let Some(item) = disc.items.get(disc.next_item())
    {
        return match disc.kept_extents(item) {
            Some(kept) => TranscodeSource::Kept(kept),
            None => TranscodeSource::Extents(disc.extents(item)),
        };
    }
    TranscodeSource::File {
        path: crate::stored_paths::stored_path_to_path_buf(&job.source_path),
        size: job.source_size,
    }
}

/// What a worker is given to start a job: the source and the job's first
/// pass of this run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeStart {
    pub job_id: String,
    pub run: u32,
    pub source: TranscodeSource,
    pub pass: TranscodePass,
    /// The source as a file on the worker's host, when its mapping holds it.
    pub mapped: Option<MappedSource>,
}

/// The job a worker holds, for the link to grant again when it connects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeAssignment {
    pub job_id: String,
    pub run: u32,
    pub source: TranscodeSource,
    /// Whether the job is a disc read, which has no source file.
    pub drive_read: bool,
    /// A disc read's drive and files, while its worker reports the drive's
    /// disc generation.
    pub drive: Option<super::OpticalReadStart>,
}

/// What the link does next for a worker's job.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum TranscodeRunAnswer {
    /// Nothing.
    Nothing,
    /// The worker runs the job's current run: let it go on.
    Continue {
        job_id: String,
        run: u32,
        /// Whether the run makes a title's file on its worker.
        title_build: bool,
    },
    /// Start this run of the job on the worker.
    Start {
        job_id: String,
        run: u32,
        pass: TranscodePass,
        mapped: Option<MappedSource>,
        /// What the run reads: a disc job's runs each read their own play
        /// item.
        source: TranscodeSource,
    },
    /// Start this run of an optical read on the drive's worker.
    StartRead(super::OpticalReadStart),
    /// The worker is done with the job: tell it to drop the job, and end
    /// its lease.
    Drop { job_id: String },
}

/// Whether a worker lets Scryer make titles from the disc copy it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DiscCopyOffer {
    Offered,
    /// It is not connected, or does not report that it does.
    NotNow,
    /// It was revoked or removed and never comes back.
    Never,
}

/// How a pass ended, as Scryer acts on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranscodePassOutcome {
    Done,
    /// The worker refused the pass before running it.
    Refused,
    /// The worker did not hold the job.
    NotHeld,
    /// Stopped on the worker: a cancel, or the worker shutting down.
    Cancelled,
    /// The pass's read of its mapped source failed. The next run reads over
    /// the link; it is not counted against the job.
    MappedReadFailed,
    /// The worker cannot make the title from its copy of the disc, as the
    /// copy is gone or damaged; no other run or worker can.
    CopyLost(crate::optical::refusal::CopyLost),
    /// The title's file, made again by its worker, is not the one the
    /// pieces already here were encoded from.
    TitleChanged,
    /// The worker has no room for the title's file yet.
    TitleNoRoom,
    /// The worker could not make the title's file of its play items; no
    /// other run would.
    TitleJoinFailed(DiscAppendFault),
    /// A decoder of a run that goes on from held pieces does not start where
    /// it was taken to; [`TranscodePassEnd::phases`] say where each does.
    AudioPhase,
    /// Anything else; a new run may get past it.
    Failed,
}

/// The guard of the command builder that refused a pass, read once where the
/// worker's report comes in. The guards the queue acts on or names have a
/// variant; any other is kept as the worker sent it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TranscodePassGuard {
    /// The source's bit depth cannot be carried.
    BitDepth,
    /// The worker's ffmpeg lacks a filter the pass needs.
    Filter,
    /// The worker's ffmpeg cannot convert a subtitle.
    Subtitle,
    /// Any other guard code, as the worker sent it.
    Other(String),
}

impl TranscodePassGuard {
    /// Read a guard code the worker sent.
    pub fn of(code: String) -> Self {
        use scryer_transcode_command::codes;
        match code.as_str() {
            codes::BIT_DEPTH => Self::BitDepth,
            codes::FILTER => Self::Filter,
            codes::SUBTITLE => Self::Subtitle,
            _ => Self::Other(code),
        }
    }

    /// The guard code, as the worker sent it.
    pub fn code(&self) -> &str {
        use scryer_transcode_command::codes;
        match self {
            Self::BitDepth => codes::BIT_DEPTH,
            Self::Filter => codes::FILTER,
            Self::Subtitle => codes::SUBTITLE,
            Self::Other(code) => code,
        }
    }
}

/// A pass's end as the worker reported it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodePassEnd {
    pub outcome: TranscodePassOutcome,
    /// The worker's end code.
    pub code: refusal::PassEndCode,
    /// The facts behind `code`, when the executor gave any.
    pub facts: Vec<RefusalFact>,
    /// The worker's guard code for a refused pass.
    pub guard: Option<TranscodePassGuard>,
    /// For people.
    pub detail: String,
    /// How the pass read its source, when the worker reported it.
    pub source: Option<TranscodeSourceUse>,
    /// With [`TranscodePassOutcome::Done`] of a pass that carried
    /// attachments: how many its side stream holds, when it was read.
    pub attachments: Option<u32>,
    /// With [`TranscodePassOutcome::Done`] of a DVD title's copy pass: the
    /// planned streams its video objects carry, by stream id, which are the
    /// ones it copied.
    pub carried: Option<Vec<u32>>,
    /// With the guard code for a missing filter: the filter.
    pub guard_filter: Option<String>,
    /// The stream the guard is about: its container id when the pass named
    /// it by id, else its index.
    pub guard_stream: Option<u32>,
    /// ffmpeg's exit status, when it exited with one.
    pub exit_code: Option<i32>,
    /// The ffmpeg command the worker reported it ran, when it reported one.
    pub ran: Option<crate::transcoding::record::ReportedRun>,
    /// What the pass's samples of the source's pictures found and the
    /// treatment it gave them, when it sampled them.
    pub fields_found: Option<super::plan::FoundFields>,
    /// With [`TranscodePassOutcome::Done`] of the pass that made a title's
    /// file on its worker: what the worker measured of it.
    pub title: Option<Box<scryer_transcode_link::kept_title::TitleFacts>>,
    /// With [`TranscodePassOutcome::AudioPhase`]: what the worker found of
    /// each start the run asked it to check, in their order.
    pub phases: Vec<scryer_transcode_link::kept_title::PhaseFound>,
}

/// Why a worker did not take a pushed job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TranscodeWorkerRefusal {
    /// The optional job holding the refused resource.
    HoldsAnother(Option<String>),
    SourceSizeOutOfRange,
    /// The work needs Scryer's own ffmpeg at the level disc and menu work
    /// needs, and the worker runs another, or none.
    FfmpegUnsupported,
    /// The worker takes nothing now: it is paused on its machine or ending,
    /// which its next status says, or it lacks what the work names.
    Unavailable,
    Other,
}

/// Which jobs a list read returns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscodeJobQuery {
    pub states: Vec<TranscodeJobState>,
    pub media_file_id: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

/// A page of jobs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeJobList {
    pub jobs: Vec<TranscodeJob>,
    pub has_more: bool,
}

/// A page of the jobs no run shows yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingTranscodeJobList {
    pub jobs: Vec<super::WaitingTranscodeJob>,
    pub has_more: bool,
}

/// A transcode run's pause, resume and cancel.
struct TranscodeJobControl {
    app: AppUseCase,
    job_id: String,
}

#[async_trait::async_trait]
impl JobRunControlHooks for TranscodeJobControl {
    async fn cancel(&self) -> AppResult<()> {
        self.app.cancel_transcode_job_now(&self.job_id).await
    }

    async fn pause(&self) -> AppResult<()> {
        self.app.pause_transcode_job_now(&self.job_id).await
    }

    async fn resume(&self) -> AppResult<()> {
        self.app.resume_transcode_job_now(&self.job_id).await
    }

    async fn resumed(&self) {
        self.app.transcode_job_resumed(&self.job_id).await;
    }
}

/// What a panic said, for people: its message when it carried one.
pub(crate) fn panic_text(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<&str>()
        .map(|text| (*text).to_string())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic with no message".to_string())
}

/// A worker's or tool's own words, cut to what a row may hold; `None` for
/// none.
pub(crate) fn bounded_detail(detail: &str) -> Option<String> {
    let detail = detail.trim();
    if detail.is_empty() {
        return None;
    }
    if detail.len() <= MAX_DETAIL_BYTES {
        return Some(detail.to_string());
    }
    // Keep the end: a log's last lines say why it stopped.
    let mut from = detail.len() - MAX_DETAIL_BYTES;
    while !detail.is_char_boundary(from) {
        from += 1;
    }
    Some(detail[from..].to_string())
}

/// How a joined job's placement goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlacementMode {
    /// Verify the joined file and place it.
    Place,
    /// Scryer died while it placed the file. Only the checks for a file an
    /// earlier run already placed are made: the job ends placed when one
    /// finds it in the library, and fails with [`refusal::JobReason::DiedWithScryer`]
    /// otherwise. The joined file is never read as media, so a file that
    /// took Scryer down cannot do it again.
    SettleDead,
}

fn state_conflict(job: &TranscodeJob) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::JobReason::StateConflict,
        format!("Transcode job {} is {}.", job.id, job.state.as_str()),
        vec![RefusalFact::new(refusal::STATE_FACT, job.state.as_str())],
    )
}

/// The part of the job Scryer runs in its own process that the job's
/// stored state shows under way, as [`refusal::PHASE_FACT`] names it. The
/// write that starts each part records it: a join has its output path
/// stored and no digest yet, and a placement follows the digest's write.
/// Passes run on workers, Scryer's own included, and are not counted.
pub(crate) fn in_process_phase(job: &TranscodeJob) -> Option<refusal::InProcessPhase> {
    match job.state {
        // Adding a disc's piece goes on from its progress record; a copied
        // title is placed through its import.
        TranscodeJobState::Assembling if in_remux_stage(job) && job.output_blake3.is_none() => None,
        // A placement that waits to be tried again runs nothing.
        TranscodeJobState::Assembling
            if job.output_blake3.is_some()
                && placement_wait::is_placement_wait(job.reason.as_ref()) =>
        {
            None
        }
        TranscodeJobState::Assembling if job.output_blake3.is_some() => {
            Some(refusal::InProcessPhase::Placement)
        }
        TranscodeJobState::Assembling if job.output_path.is_some() => {
            Some(refusal::InProcessPhase::Join)
        }
        _ => None,
    }
}

fn run_status_of(state: TranscodeJobState) -> JobRunStatus {
    match state {
        TranscodeJobState::Queued => JobRunStatus::Queued,
        TranscodeJobState::Paused => JobRunStatus::Paused,
        _ => JobRunStatus::Running,
    }
}

/// Whether the dispatcher may give a worker a job, apart from what the job
/// needs of it.
/// The executor a dispatcher id names: an SSH host, the local ffmpeg or a
/// worker.
pub(crate) fn executor_ref(executor: &str) -> ExecutorRef {
    match crate::transcoding::ssh_workers::host_of(executor) {
        Some(host_id) => ExecutorRef::SshHost(host_id.to_string()),
        None if local_ffmpeg::is_local(executor) => ExecutorRef::LocalFfmpeg,
        None => ExecutorRef::Worker(executor.to_string()),
    }
}

/// Keep in the job's plan what a pass's samples of its pictures found. Whether
/// the plan changed.
fn keep_fields_found(job: &mut TranscodeJob, found: plan::FoundFields) -> bool {
    job.plan
        .video
        .as_mut()
        .and_then(|video| video.fields.as_mut())
        .is_some_and(|fields| fields.keep_found(found))
}

fn worker_eligible(view: &TranscodeWorkerView) -> bool {
    view.connected
        && view.takes_jobs
        && view.status == WorkerStatus::Seen
        && view.worker.revoked_at.is_none()
        && view.parked_jobs.is_some()
        && view.dispatch_refusal_reason().is_none()
        && view
            .worker
            .check_in
            .as_ref()
            .is_some_and(|check_in| !check_in.scratch_below_floor)
}

/// Whether a paused job was paused by the schedule or the pause switch, and
/// so goes back to the queue when transcoding is allowed again.
/// Why a job's run did not hold, kept on the job while it waits again.
struct RequeueReason {
    reason: TranscodeReason,
    facts: Vec<RefusalFact>,
    detail: Option<String>,
}

/// Put a job taken off its worker back in the queue, with `why` its run did
/// not hold when there is one. Returns the worker it was on.
fn prepare_transcode_requeue(job: &mut TranscodeJob, why: Option<RequeueReason>) -> Option<String> {
    let worker = job.worker_id.take();
    job.state = TranscodeJobState::Queued;
    match why {
        Some(why) => {
            job.reason = Some(why.reason.into());
            job.reason_facts = why.facts;
            job.detail = why.detail;
        }
        None => {
            job.reason = None;
            job.reason_facts.clear();
        }
    }
    worker
}

fn held_by_allowance(job: &TranscodeJob) -> bool {
    matches!(
        job.known_reason(),
        Some(TranscodeReason::Job(
            refusal::JobReason::PausedBySchedule | refusal::JobReason::PausedByPauseSwitch
        ))
    )
}

/// The worker a job goes to among those free and able to run it: the one
/// idle longest, a worker never used counting as idle longest, then by id.
/// This is the one place the choice is made.
fn choose_worker<'a>(
    candidates: impl Iterator<Item = (&'a str, Option<PlannedEncoder>)>,
    idle_since: &HashMap<String, DateTime<Utc>>,
) -> Option<(&'a str, Option<PlannedEncoder>)> {
    candidates.min_by(|(a, _), (b, _)| {
        let since = |id: &str| idle_since.get(id).copied();
        // `None` (never used) sorts before every time.
        since(a).cmp(&since(b)).then_with(|| a.cmp(b))
    })
}

/// The guard code Activity names on its own, for a guard that has one.
fn named_guard(guard: &TranscodePassGuard) -> Option<&'static str> {
    use scryer_transcode_command::codes;
    match guard {
        TranscodePassGuard::BitDepth => Some(codes::BIT_DEPTH),
        TranscodePassGuard::Filter => Some(codes::FILTER),
        TranscodePassGuard::Subtitle => Some(codes::SUBTITLE),
        TranscodePassGuard::Other(_) => None,
    }
}

/// Pass end codes that Activity names on their own for a job that kept
/// failing: the worker's.
const NAMED_PASS_ENDS: &[scryer_transcode_link::messages::PassEnd] = {
    use scryer_transcode_link::messages::PassEnd;
    &[
        PassEnd::PassFfmpegFailed,
        PassEnd::PassStalled,
        PassEnd::PassUploadFailed,
        PassEnd::PassWorkerError,
        PassEnd::PassSourceFailed,
        PassEnd::PassScratchLow,
        PassEnd::PassWorkerPanicked,
        PassEnd::PassStopTimedOut,
        PassEnd::PassFieldScanTimedOut,
    ]
};

/// The outcome code a run shows: a refused pass shows the builder's guard
/// code, and a job that kept failing the end code of its last pass, when
/// Activity names it; the job's reason otherwise.
fn run_outcome_reason(
    reason: Option<TranscodeReason>,
    facts: &[RefusalFact],
) -> Option<&'static str> {
    let text = |key: &str| {
        facts
            .iter()
            .find(|fact| fact.key == key)
            .and_then(|fact| match &fact.value {
                crate::RefusalFactValue::Text(value) => Some(value.as_str()),
                crate::RefusalFactValue::List(_) => None,
            })
    };
    let specific = match reason {
        Some(TranscodeReason::Job(refusal::JobReason::PassRefused)) => text(refusal::GUARD_FACT)
            .and_then(|code| named_guard(&TranscodePassGuard::of(code.to_string()))),
        Some(TranscodeReason::Job(refusal::JobReason::PassFailed)) => text(refusal::PASS_END_FACT)
            .and_then(|code| {
                NAMED_PASS_ENDS
                    .iter()
                    .map(|end| end.code())
                    .find(|named| code == *named)
            }),
        _ => None,
    };
    specific.or(reason.map(TranscodeReason::code))
}

/// Why a job ends whose title's play items could not be joined.
fn append_fault_reason(fault: DiscAppendFault) -> refusal::JobReason {
    match fault {
        DiscAppendFault::SeamCheck => refusal::JobReason::DiscSeamCheckFailed,
        DiscAppendFault::Tracks => refusal::JobReason::DiscTrackMismatch,
        DiscAppendFault::DolbyVision => refusal::JobReason::DiscDolbyVisionNotCarried,
        DiscAppendFault::Other => refusal::JobReason::DiscAppendFailed,
    }
}

/// The reason a refused validation names, when a job can end with it.
fn known_validation_reason(error: &AppError) -> Option<TranscodeReason> {
    error.validation_reason().and_then(TranscodeReason::parse)
}

/// How a pass that fails its job ended, as the job keeps it.
fn failure_of(end: &TranscodePassEnd) -> TranscodeJobFailure {
    TranscodeJobFailure {
        pass_end: end.code.into(),
        exit_code: end.exit_code,
    }
}

/// The pass for a worker.
fn worker_pass(job: &TranscodeJob, encoder: Option<PlannedEncoder>) -> TranscodePass {
    match remux_item(job) {
        Some(item) => plan::remux_pass(&job.plan, item),
        None => worker_title::title_pass(job, || plan::resolve(&job.plan, encoder)),
    }
}

/// The pass for the job on `encoder` for a run on an executor with
/// `check_in`.
fn worker_pass_on(
    job: &TranscodeJob,
    encoder: Option<PlannedEncoder>,
    check_in: &WorkerCheckIn,
) -> TranscodePass {
    match remux_item(job) {
        Some(item) => plan::remux_pass(&job.plan, item),
        None => worker_title::title_pass(job, || plan::resolve_on(&job.plan, encoder, check_in)),
    }
}

/// The play item a disc job in its copy stage copies next.
fn remux_item(job: &TranscodeJob) -> Option<&super::disc::DiscItem> {
    let disc = job
        .disc
        .as_ref()
        .filter(|disc| disc.stage == DiscStage::Remux)?;
    disc.items.get(disc.next_item())
}

/// Keep the piece a DVD title's copy pass just made: record on its play item
/// the planned streams the pass found its video objects carry. A pass that
/// reported none copied every planned stream, as it would have failed on
/// one its source lacks. `Err` is the item when it carries no video. A
/// Blu-ray title, or a job past its copy, is left as it is.
fn keep_dvd_item(job: &mut TranscodeJob, carried: Option<&[u32]>) -> Result<(), usize> {
    if !in_remux_stage(job) {
        return Ok(());
    }
    let Some(disc) = job.disc.as_mut().filter(|disc| disc.dvd.is_some()) else {
        return Ok(());
    };
    let index = disc.next_item();
    let video = disc
        .tracks
        .iter()
        .position(|track| track.kind == super::disc::DiscTrackKind::Video);
    let Some(item) = disc.items.get_mut(index) else {
        return Ok(());
    };
    let planned: Vec<u32> = item.tracks.iter().map(|track| track.stream_id()).collect();
    let kept: Vec<u32> = match carried {
        Some(carried) => planned
            .iter()
            .copied()
            .filter(|id| carried.contains(id))
            .collect(),
        None => planned.clone(),
    };
    let video_id = video.and_then(|video| planned.get(video).copied());
    if video_id.is_none_or(|id| !kept.contains(&id)) {
        return Err(index);
    }
    item.carried = Some(kept);
    Ok(())
}

/// Whether a DVD title whose items are all copied still has sound: it plans
/// no audio, or some item carries a planned audio track.
fn dvd_audio_carried(disc: &super::disc::DiscRemux) -> bool {
    let audio: Vec<usize> = disc
        .tracks
        .iter()
        .enumerate()
        .filter(|(_, track)| track.kind == super::disc::DiscTrackKind::Audio)
        .map(|(index, _)| index)
        .collect();
    audio.is_empty()
        || disc.items.iter().any(|item| {
            let carried = item.carried.as_deref().unwrap_or_default();
            audio.iter().any(|&index| {
                item.tracks
                    .get(index)
                    .is_some_and(|track| carried.contains(&track.stream_id()))
            })
        })
}

/// The bytes of the pieces a job's join reads: its held segments and its side
/// streams.
fn join_bytes(job: &TranscodeJob) -> u64 {
    let sides = job
        .ledger
        .pieces
        .iter()
        .filter(|piece| piece.segment.is_none());
    job.ledger
        .held_segments()
        .into_iter()
        .chain(sides)
        .fold(0u64, |sum, piece| sum.saturating_add(piece.size))
}

/// The work of adding play item `item` to its title's file, or every kept
/// piece of a DVD title. The append that brings the last item in reads the
/// whole title back.
fn append_progress(job: &TranscodeJob, disc: &super::disc::DiscRemux, item: usize) -> JoinProgress {
    if disc.every_item_copied() {
        let pieces = job
            .ledger
            .pieces
            .iter()
            .filter(|piece| piece.item.is_some())
            .fold(0u64, |sum, piece| sum.saturating_add(piece.size));
        return JoinProgress::new(pieces, pieces);
    }
    let piece = job.ledger.side(job.run).map_or(0, |piece| piece.size);
    let last = item.saturating_add(1) >= disc.items.len();
    JoinProgress::new(piece, if last { disc.total_bytes() } else { 0 })
}

/// A run's progress in bytes; without a total while there is nothing to
/// measure against.
fn byte_progress(phase: TranscodePhase, done: u64, total: u64) -> JobRunProgress {
    let long = |bytes: u64| i64::try_from(bytes).unwrap_or(i64::MAX);
    JobRunProgress {
        done: Some(long(done)),
        total: (total > 0).then(|| long(total)),
        unit: Some(JobProgressUnit::Bytes),
        phase: Some(phase.code().to_string()),
        ..JobRunProgress::default()
    }
}

/// A DVD title's kept pieces, one per play item in order; `None` when an
/// item has none.
fn dvd_title_pieces(job: &TranscodeJob, items: usize) -> Option<Vec<PathBuf>> {
    let mut pieces: Vec<Option<PathBuf>> = vec![None; items];
    for piece in &job.ledger.pieces {
        if let Some(slot) = piece.item.and_then(|item| pieces.get_mut(item as usize)) {
            *slot = Some(PathBuf::from(&piece.path));
        }
    }
    pieces.into_iter().collect()
}

/// Whether the job is a disc job copying its title.
/// Whether the job's output is a title its disc's read made: a file of the
/// optical import's folder, which goes with that folder and never with the
/// job.
fn output_is_the_imports(job: &TranscodeJob) -> bool {
    in_remux_stage(job) && job.disc.as_ref().is_some_and(|disc| disc.delivered)
}

fn in_remux_stage(job: &TranscodeJob) -> bool {
    job.disc
        .as_ref()
        .is_some_and(|disc| disc.stage == DiscStage::Remux)
}

/// Give a run's pass the executor's thread count. An executor that does not
/// read the field runs the pass without it, and the job keeps a note of the
/// run.
fn give_threads(
    pass: &mut TranscodePass,
    job: &mut TranscodeJob,
    threads: ExecutorThreads,
    check_in: Option<&WorkerCheckIn>,
) {
    let not_sent = match check_in {
        Some(check_in) => pass.with_threads(threads, check_in),
        None => {
            pass.threads = None;
            threads.count()
        }
    };
    if let Some(count) = not_sent {
        debug!(job_id = %job.id, run = job.run, threads = count, "a transcode executor does not read a thread count; the pass runs without it");
        job.ledger.record_threads_not_sent(job.run, count);
    }
}

/// The worker a job runs on and no other: the one that holds the copy of
/// the disc its passes read. A title Scryer has the whole file of is encoded
/// from that file, by any worker.
fn pinned_worker(job: &TranscodeJob) -> Option<&str> {
    job.disc
        .as_ref()
        .filter(|disc| disc.stage == DiscStage::Remux || disc.is_worker_title())
        .and_then(|disc| disc.worker_copy.as_ref())
        .map(|copy| copy.worker_id.as_str())
}

/// Whether `profile` would drop the enhancement layer of `job`'s title. The
/// import holds a Dolby Vision title whose profile copies its video but
/// converts its audio, and a profile changed since then must not get past
/// that. An encode carries Dolby Vision itself, or its plan refuses the
/// title.
fn drops_dolby_vision(
    job: &TranscodeJob,
    profile: &crate::transcode_profiles::TranscodeProfile,
) -> bool {
    job.disc
        .as_ref()
        .is_some_and(|disc| disc.has_dolby_vision())
        && super::disc::dolby_vision_needs_copy(profile)
}

/// Where a walk of the queue's order goes on after the job `ended`, which was
/// at `next - 1`: at the job that took its place when it left the order.
fn index_after(order: &[String], next: usize, ended: &str) -> usize {
    let left = next
        .checked_sub(1)
        .filter(|at| order.get(*at).is_none_or(|id| id != ended));
    left.unwrap_or(next)
}

/// Whether `worker_id` may run a job with `pinned` as its only worker.
fn pin_allows(pinned: Option<&str>, worker_id: &str) -> bool {
    pinned.is_none_or(|pinned| pinned == worker_id)
}

/// The workers able to run plans of one capability key.
struct Capable {
    workers: Vec<(String, Option<PlannedEncoder>)>,
    /// None is able, but one would be with a deeper-than-8-bit encoder.
    lacks_only_depth: bool,
    /// None is able, but one would be if its ffmpeg listed Dolby Vision
    /// coding for the encoder.
    lacks_only_dolby_vision: bool,
    /// None is able, but one would be if it read the newer pass fields.
    lacks_only_fields: bool,
    /// None is able, but one would be if its ffmpeg were at the fix level
    /// the job needs.
    lacks_only_fix_level: bool,
}

impl Capable {
    /// Whether workers can run the job and every one of them is outside its
    /// window. `cannot_on` are the workers found unable to run this job, and
    /// `pinned` the only one that may.
    fn all_closed(
        &self,
        cannot_on: Option<&HashSet<String>>,
        pinned: Option<&str>,
        is_open: impl Fn(&str) -> bool,
    ) -> bool {
        let mut able = self
            .workers
            .iter()
            .map(|(worker, _)| worker.as_str())
            .filter(|worker| cannot_on.is_none_or(|on| !on.contains(*worker)))
            .filter(|worker| pin_allows(pinned, worker))
            .peekable();
        able.peek().is_some() && !able.any(is_open)
    }
}

/// The workers among `eligible` able to run `job`'s plan, and what the
/// others lack when none is.
fn capable_workers(
    job: &TranscodeJob,
    eligible: &[&TranscodeWorkerView],
    depths_by_id: &HashMap<String, Arc<plan::EncoderDepths>>,
) -> Capable {
    let no_depths = plan::EncoderDepths::default();
    let mut lacks_only_fields = false;
    let mut lacks_only_fix_level = false;
    let workers: Vec<(String, Option<PlannedEncoder>)> = eligible
        .iter()
        .filter_map(|view| {
            let check_in = view.worker.check_in.as_ref()?;
            let depths = depths_by_id
                .get(view.worker.id.as_str())
                .map_or(&no_depths, |depths| depths.as_ref());
            // A tone map or a field treatment needs an
            // ffmpeg that lists its filters; a worker that
            // could run the job but for them waits for a
            // newer build.
            let video = job.plan.video.as_ref();
            let lacks_tone_map =
                !depths.tone_maps() && video.is_some_and(|video| video.tonemap.is_some());
            let lacks_field_filters = !depths.treats_fields()
                && video
                    .and_then(|video| video.fields)
                    .is_some_and(|fields| fields.needs_treating());
            let encoder = if lacks_tone_map || lacks_field_filters {
                let mut listing = depths.clone();
                if lacks_tone_map {
                    listing = listing.with_tone_maps();
                }
                if lacks_field_filters {
                    listing = listing.with_field_filters();
                }
                plan::choose_encoder(&job.plan, check_in, Some(&listing))?;
                lacks_only_fix_level = true;
                return None;
            } else {
                worker_title::job_encoder(job, check_in, Some(depths))?
            };
            if !fix_level::reached_by(plan::FixNeeds::of(&job.plan), encoder, check_in) {
                lacks_only_fix_level = true;
                return None;
            }
            if !worker_pass_on(job, encoder, check_in).read_by(check_in) {
                lacks_only_fields = true;
                return None;
            }
            Some((view.worker.id.clone(), encoder))
        })
        .collect();
    // Whether a worker could run it but for the bit depth.
    let lacks_only_depth = workers.is_empty()
        && !lacks_only_fields
        && job
            .plan
            .video
            .as_ref()
            // Leaving the depths out also leaves out the
            // Dolby Vision listing, so a Dolby Vision job
            // is never said to lack only the depth.
            .is_some_and(|video| !video.dolby_vision && plan::deep_depth_needed(video).is_some())
        && eligible.iter().any(|view| {
            view.worker
                .check_in
                .as_ref()
                .is_some_and(|check_in| plan::choose_encoder(&job.plan, check_in, None).is_some())
        });
    // Whether a worker could run it but for its ffmpeg's
    // Dolby Vision listing.
    let lacks_only_dolby_vision = workers.is_empty()
        && !lacks_only_fields
        && job
            .plan
            .video
            .as_ref()
            .is_some_and(|video| video.dolby_vision)
        && eligible.iter().any(|view| {
            view.worker.check_in.as_ref().is_some_and(|check_in| {
                let listing = depths_by_id
                    .get(view.worker.id.as_str())
                    .map_or(&no_depths, |depths| depths.as_ref())
                    .with_every_dolby_vision();
                plan::choose_encoder(&job.plan, check_in, Some(&listing)).is_some()
            })
        });
    Capable {
        lacks_only_fix_level: workers.is_empty() && lacks_only_fix_level,
        lacks_only_fields: workers.is_empty() && lacks_only_fields,
        workers,
        lacks_only_depth,
        lacks_only_dolby_vision,
    }
}

/// [`capable_workers`] for a job only `worker_id` may run: what the others
/// can or lack says nothing of it.
fn pinned_capable(
    job: &TranscodeJob,
    worker_id: &str,
    eligible: &[&TranscodeWorkerView],
    depths_by_id: &HashMap<String, Arc<plan::EncoderDepths>>,
) -> Capable {
    let only: Vec<&TranscodeWorkerView> = eligible
        .iter()
        .copied()
        .filter(|view| view.worker.id == worker_id)
        .collect();
    capable_workers(job, &only, depths_by_id)
}

/// Delete one file a job recorded, when it lies inside the scratch folder.
/// A path outside it, or any path while no scratch folder is set, is left
/// alone and logged. A file kept for a disc's import is left alone: it is
/// the import's, not the job's.
async fn remove_scratch_file(scratch: Option<&Path>, job_id: &str, path: &str) {
    if scratch.is_some_and(|root| crate::optical::folder::is_kept_read(root, Path::new(path))) {
        debug!(job_id, "kept a file of a disc read that its import keeps");
        return;
    }
    if !scratch.is_some_and(|root| inside_transcode_scratch(root, Path::new(path))) {
        warn!(
            job_id,
            path,
            reason = refusal::JobReason::ScratchPathOutside.code(),
            "kept a recorded transcode file that is not inside the transcode scratch folder"
        );
        return;
    }
    if let Err(error) = Disk::process().remove(path, Remove::File).await {
        warn!(job_id, path, reason = error.reason(), error = %error, "could not delete a transcode scratch file");
    }
}

/// Delete a disc job's title file and its progress record, by the names
/// Scryer builds in the job's own scratch folder; the files that are not
/// there are left alone.
async fn remove_disc_title_files(scratch: Option<&Path>, job_id: &str) {
    let Some(root) = scratch else {
        return;
    };
    for path in super::disc::title_files(root, job_id) {
        if !inside_transcode_scratch(root, &path) {
            continue;
        }
        if let Err(error) = Disk::process().remove(&path, Remove::File).await {
            warn!(job_id, path = %path.display(), reason = error.reason(), error = %error, "could not delete a disc job's title file");
        }
    }
}

/// Remove an ended job's own folder in the scratch, `<scratch>/<job id>`,
/// when nothing is left in it. A folder that still holds anything, or that a
/// run still clears, is kept; so is any name that is not a direct child of
/// the scratch folder.
async fn remove_empty_job_folder(scratch: Option<&Path>, job_id: &str) {
    let Some(root) = scratch else {
        return;
    };
    let dir = root.join(job_id);
    if dir.parent() != Some(root) || !inside_transcode_scratch(root, &dir) {
        return;
    }
    if let Err(error) = Disk::process().remove(&dir, Remove::EmptyDir).await {
        debug!(job_id, reason = error.reason(), error = %error, "kept a transcode job's scratch folder");
    }
}

/// The scratch volume's free bytes. A scratch folder not made yet, as
/// before the first job, is made first: Scryer owns it, and the job's own
/// folder would be made in it next.
pub(crate) async fn scratch_free_bytes(
    scratch: &Path,
    timeout: StdDuration,
) -> std::io::Result<u64> {
    let capacity = crate::disk::capacity::StorageCapacity::process();
    match capacity.refresh(scratch.to_path_buf(), timeout).await {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Disk::process()
                .create_dir(scratch.to_path_buf(), crate::disk::Parents::Create)
                .await?;
            // The failed read is cached for a while; the folder now exists.
            Ok(capacity
                .refresh_uncached(scratch.to_path_buf(), timeout)
                .await?
                .available_bytes)
        }
        read => Ok(read?.available_bytes),
    }
}

/// Whether `name` is one a run of a job builds in the job's own scratch
/// folder: a piece, `r<run>-side` or `r<run>-v<segment>`, as its part file
/// (`.part`) or as committed (`.mkv`), a stopped run's kept side stream,
/// `r<run>-cut.mkv`, and a run's joined output, `r<run>-joined.mkv`.
fn is_run_piece_name(name: &str) -> bool {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let Some((run, tail)) = name.strip_prefix('r').and_then(|rest| rest.split_once('-')) else {
        return false;
    };
    let disc_file = |stem: &str| stem.strip_prefix('d').is_some_and(digits);
    let Some(stem) = tail
        .strip_suffix(".part")
        .or_else(|| tail.strip_suffix(".mkv"))
        .or_else(|| tail.strip_suffix(".disc").filter(|stem| disc_file(stem)))
    else {
        return false;
    };
    digits(run)
        && (stem == "side"
            || stem.strip_prefix('v').is_some_and(digits)
            || disc_file(stem)
            || tail == "joined.mkv"
            || tail == "cut.mkv")
}

/// Remove what the runs of an ended job left in its own scratch folder,
/// `<scratch>/<job id>`, when no run of it can still write there: pieces and
/// their part files by the names runs build. A run's ledger does not know
/// these when its executor died with Scryer. Nothing else in the folder is touched, no
/// unknown name is entered, and a link is never followed.
async fn clear_ended_job_runs(scratch: Option<&Path>, job_id: &str) {
    let Some(root) = scratch else {
        return;
    };
    if !crate::transcoding::driven::plain_job_id(job_id) {
        return;
    }
    let dir = root.join(job_id);
    if dir.parent() != Some(root) || !inside_transcode_scratch(root, &dir) {
        return;
    }
    let _ = tokio::task::spawn_blocking(move || clear_ended_job_runs_blocking(&dir)).await;
}

fn clear_ended_job_runs_blocking(dir: &Path) {
    use crate::disk::{FileInFolderRemoval, FolderFilesRemoval};
    let disk = Disk::process();
    let mut pieces: Vec<std::ffi::OsString> = Vec::new();
    let listed = disk.visit_blocking(dir, |entry| {
        if let Ok(entry) = entry
            && let Some(name) = entry.path().file_name().and_then(|name| name.to_str())
            && is_run_piece_name(name)
        {
            pieces.push(name.into());
        }
        std::ops::ControlFlow::Continue(())
    });
    if let Err(error) = listed {
        debug!(dir = %dir.display(), reason = error.reason(), error = %error, "could not list an ended transcode job's scratch folder");
        return;
    }
    if pieces.is_empty() {
        return;
    }
    match disk.remove_files_in_folder_unfollowed_blocking(dir, &pieces) {
        FolderFilesRemoval::Held(outcomes) => {
            for (name, outcome) in pieces.iter().zip(outcomes) {
                if let FileInFolderRemoval::Failed(error) = outcome {
                    warn!(dir = %dir.display(), file = %name.to_string_lossy(), reason = error.reason(), error = %error, "could not delete an ended transcode run's piece file");
                }
            }
        }
        FolderFilesRemoval::NotFound => {}
        FolderFilesRemoval::Link | FolderFilesRemoval::NotAFolder => {
            debug!(dir = %dir.display(), "kept an ended transcode job's scratch folder that is not a plain folder");
        }
        FolderFilesRemoval::Failed { error, .. } => {
            debug!(dir = %dir.display(), reason = error.reason(), error = %error, "could not open an ended transcode job's scratch folder");
        }
    }
}

/// The failure of a placement Scryer stopped in the middle of, when the file
/// was not found placed. `detail` says why the check could not be made.
fn died_while_placing(detail: Option<String>) -> super::place::PlacementFailure {
    super::place::PlacementFailure {
        code: refusal::JobReason::DiedWithScryer,
        facts: vec![RefusalFact::new(
            refusal::PHASE_FACT,
            refusal::InProcessPhase::Placement.code(),
        )],
        detail,
        message: "Scryer stopped while it placed this transcode, and its file was not found in the library",
        retry: None,
    }
}

impl AppUseCase {
    pub(crate) fn transcode_scratch(&self) -> Option<&Path> {
        self.services.config.transcode_scratch.as_deref()
    }

    pub(crate) fn transcode_queue(&self) -> Arc<TranscodeQueue> {
        self.services.config.transcode_queue.clone()
    }

    /// `(available, required)` when the scratch volume has fewer than `need`
    /// bytes free beyond the floor and the room other work holds (joins under
    /// way, disc titles, and the runs of jobs other than `own`); one read of
    /// the volume. A read that fails lets the work go on, and the write
    /// itself reports.
    async fn transcode_scratch_short(
        &self,
        scratch: &Path,
        need: u64,
        own: Option<&str>,
    ) -> Option<(u64, u64)> {
        let required = need.saturating_add(self.services.config.transcode_scratch_floor);
        let free = self.transcode_scratch_free(scratch).await?;
        let available = free.saturating_sub(self.transcode_queue().scratch_reserved_except(own));
        (available < required).then_some((available, required))
    }

    /// The scratch volume's free bytes; `None` when the read failed.
    async fn transcode_scratch_free(&self, scratch: &Path) -> Option<u64> {
        #[cfg(test)]
        if let Some(free) = *self
            .transcode_queue()
            .scratch_free
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
        {
            return Some(free);
        }
        match scratch_free_bytes(scratch, SCRATCH_SPACE_READ_TIMEOUT).await {
            Ok(free) => Some(free),
            Err(error) => {
                warn!(error = %error, "could not read the transcode scratch's free space");
                None
            }
        }
    }

    /// Whether Scryer's scratch has room for a new upload of a running job.
    /// Without room the job records that it waits for scratch space, and the
    /// worker sends again; with room that reason is cleared.
    pub async fn transcode_scratch_room(&self, job_id: &str) -> bool {
        let Some(scratch) = self.transcode_scratch() else {
            return true;
        };
        let queue = self.transcode_queue();
        // A disc read's room was reserved when it was started.
        if queue
            .state
            .lock()
            .await
            .jobs
            .get(job_id)
            .is_some_and(|job| job.optical.is_some())
        {
            return true;
        }
        // A disc job's room for its pieces is part of what it holds, so it
        // never waits for room it holds itself.
        let short = if queue.holds_disc_scratch(job_id) {
            None
        } else {
            self.transcode_scratch_short(scratch, 0, Some(job_id)).await
        };
        let mut state = queue.state.lock().await;
        let job = state
            .jobs
            .get(job_id)
            .filter(|job| job.state == TranscodeJobState::Running)
            .cloned();
        if let Some(job) = job
            && let Err(error) = self
                .note_transcode_scratch_wait(&mut state, job, short)
                .await
        {
            warn!(job_id, error = %error, "could not record a transcode job's wait for scratch space");
        }
        short.is_none()
    }

    /// Record or clear a job's wait for scratch space. Writes only when the
    /// wait starts or ends.
    async fn note_transcode_scratch_wait(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        short: Option<(u64, u64)>,
    ) -> AppResult<()> {
        let waiting = job.known_reason() == Some(refusal::JobReason::WaitingForScratchSpace.into());
        match short {
            Some(_) if waiting => return Ok(()),
            None if !waiting => return Ok(()),
            Some((available, required)) => {
                info!(job_id = %job.id, available, required, "a transcode job waits for space in Scryer's scratch");
                job.reason = Some(refusal::JobReason::WaitingForScratchSpace.into());
                job.reason_facts = vec![
                    RefusalFact::new(refusal::AVAILABLE_BYTES_FACT, available.to_string()),
                    RefusalFact::new(refusal::REQUIRED_BYTES_FACT, required.to_string()),
                ];
            }
            None => {
                job.reason = None;
                job.reason_facts.clear();
            }
        }
        self.store_transcode_job(state, job).await
    }

    /// Ask the dispatcher for a pass. Called by every path that makes work
    /// for it.
    pub fn ring_transcode_queue(&self) {
        self.services.config.transcode_queue.ring();
    }

    /// Hold `executor_id` for a trial of Expert arguments, as the dispatcher
    /// sees it: refused while a job runs there or the worker holds one
    /// Scryer did not give it, and while another trial holds it. Decided
    /// with the queue lock held, so no job starts there in between; the
    /// slot lets go when it is dropped.
    pub(crate) async fn hold_transcode_trial_slot(
        &self,
        executor_id: &str,
    ) -> Result<crate::transcoding::trials::TrialSlot, crate::transcoding::trials::TrialUnavailable>
    {
        use crate::transcoding::trials::{TrialSlot, TrialUnavailable};
        let queue = self.transcode_queue();
        let state = queue.state.lock().await;
        let running = state
            .jobs_of_worker(executor_id)
            .any(|job| job_resource(job) == ENCODER);
        if running || state.held_elsewhere(executor_id, ENCODER) {
            return Err(TrialUnavailable::BusyWithJob);
        }
        if !queue.trials().insert(executor_id.to_string()) {
            return Err(TrialUnavailable::BusyWithTrial);
        }
        drop(state);
        Ok(TrialSlot::new(queue, executor_id))
    }

    /// Whether a job runs on `executor_id` now, from the queue's memory.
    pub(crate) async fn transcode_job_runs_on(&self, executor_id: &str) -> bool {
        let queue = self.transcode_queue();
        let state = queue.state.lock().await;
        state.jobs_of_worker(executor_id).next().is_some()
    }

    async fn require_transcode_job_admin(&self, actor: &User) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await
    }

    /// The audio languages a profile that keeps the original and preferred
    /// languages writes for a title: its original language and its
    /// preferred, optional and required languages, normalized.
    pub(crate) async fn transcode_keep_languages(
        &self,
        title: &scryer_domain::Title,
    ) -> AppResult<Vec<String>> {
        let languages = crate::settings::runtime::TitleAudioLanguages {
            preferences: self
                .resolve_audio_language_preferences_for_title(title)
                .await?,
            required: self
                .resolve_required_audio_languages_for_title(title)
                .await?,
        };
        Ok(keep_languages_of(title, languages))
    }

    /// [`Self::transcode_keep_languages`] for many titles, keyed by title id,
    /// with each title's languages resolved in one batch.
    pub(crate) async fn transcode_keep_languages_for(
        &self,
        titles: &[scryer_domain::Title],
    ) -> AppResult<HashMap<String, Vec<String>>> {
        let mut resolved = self.resolve_audio_languages_for_titles(titles).await?;
        Ok(titles
            .iter()
            .map(|title| {
                let languages = resolved.remove(&title.id).unwrap_or_default();
                (title.id.clone(), keep_languages_of(title, languages))
            })
            .collect())
    }

    /// Queue a transcode of a media file with a profile. The placement
    /// follows the title's quality profile for the original.
    pub async fn queue_transcode_job(
        &self,
        actor: &User,
        media_file_id: &str,
        profile_id: &str,
    ) -> AppResult<TranscodeJob> {
        self.queue_transcode_job_choosing(actor, media_file_id, profile_id, None)
            .await
    }

    /// Queue a transcode of a media file with a profile, and the person's
    /// own choice for the original: keep it, or replace it once the
    /// transcode is verified and placed. `None` follows the title's quality
    /// profile, and keeps the original when it names no choice.
    pub async fn queue_transcode_job_choosing(
        &self,
        actor: &User,
        media_file_id: &str,
        profile_id: &str,
        original: Option<crate::transcode_profiles::TranscodeOriginal>,
    ) -> AppResult<TranscodeJob> {
        self.require_transcode_job_admin(actor).await?;
        self.queue_transcode_job_from(
            media_file_id,
            profile_id,
            TranscodeJobOrigin {
                queued_by: Some(actor.id.clone()),
                original,
                trigger: JobTriggerSource::Manual,
                trigger_ref_id: None,
            },
        )
        .await
    }

    /// Queue a transcode for whatever `origin` names: a person, or a rule
    /// with the original-file choice it decided. Callers check permission.
    pub(crate) async fn queue_transcode_job_from(
        &self,
        media_file_id: &str,
        profile_id: &str,
        origin: TranscodeJobOrigin,
    ) -> AppResult<TranscodeJob> {
        self.ensure_transcoding_allowed()?;
        let file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(media_file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    refusal::JobReason::MediaFileNotFound,
                    format!("media file {media_file_id}"),
                )
            })?;
        let profile = self
            .services
            .config
            .transcode_profiles
            .get(profile_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    refusal::JobReason::ProfileNotFound,
                    format!("transcode profile {profile_id}"),
                )
            })?;
        // The title is read whole only for the languages a profile that
        // keeps the user's writes; its facet and content type then come from
        // that read, and otherwise from a narrow one.
        let (keep_languages, signals) = if keeps_user_languages(&profile) {
            match self
                .services
                .catalog
                .titles
                .get_by_id(&file.title_id)
                .await?
            {
                Some(title) => (
                    self.transcode_keep_languages(&title).await?,
                    Some(TitleContentSignals::of(&title)),
                ),
                None => (Vec::new(), None),
            }
        } else {
            let signals = self
                .services
                .catalog
                .titles
                .list_title_content_signals(std::slice::from_ref(&file.title_id))
                .await?
                .into_iter()
                .next();
            (Vec::new(), signals)
        };
        let facet = signals.as_ref().map(|signals| signals.facet.clone());
        if let Some(facet) = &facet {
            self.ensure_facet_enabled(facet, "Transcoding a file")
                .await?;
        }
        let content = signals.as_ref().map(classify_title);
        if plan::changes_nothing(&profile) {
            return Err(AppError::validation_refused(
                refusal::JobReason::NothingToChange,
                "A Remux profile copies Blu-ray and DVD discs only; it leaves a media file as it is.",
            ));
        }
        // Before the source is read, as that can take a while: these need no
        // file. Both are decided again under the lock below.
        {
            let queue = self.transcode_queue();
            let mut state = queue.state.lock().await;
            self.load_transcode_queue(&mut state).await?;
            ensure_room_for_job(&state)?;
            if state
                .jobs
                .values()
                .any(|job| job.subject.media_file_id() == Some(file.id.as_str()))
            {
                return Err(already_queued());
            }
        }
        let (file, mut plan) = self
            .plan_from_current_analysis(file, &profile, |file| {
                plan::compose_file(&profile, file, &keep_languages)
            })
            .await?;
        plan.content = content;
        let job = new_transcode_job(&file, facet, &profile, plan, &origin, Utc::now());
        if let Some(taken) = super::place::destination_taken_before_encode(
            self,
            &super::place::PlacementRequest::of(&job),
        )
        .await
        {
            return Err(AppError::validation_refused_with_facts(
                taken.code,
                "Another file is where the transcode would be placed, so it was not queued.",
                taken.facts,
            ));
        }
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        ensure_room_for_job(&state)?;
        if !self
            .services
            .config
            .transcode_jobs
            .insert_if_none_open(&job)
            .await?
        {
            return Err(already_queued());
        }
        // No run shows the job until it starts.
        info!(job_id = %job.id, subject = ?job.subject, "queued a transcode job");
        state.insert(job.clone());
        drop(state);
        queue.note_waiting_changed();
        queue.ring();
        Ok(job)
    }

    /// Queue the copy of a held disc import's title with `profile`, which
    /// the job keeps as it is now: it need not be a stored one. The job
    /// reads the disc folder only. Callers check permission.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) async fn queue_disc_import_job(
        &self,
        import: DiscImportJob,
        profile: &crate::transcode_profiles::TranscodeProfile,
        origin: TranscodeJobOrigin,
    ) -> AppResult<TranscodeJob> {
        self.ensure_transcoding_allowed()?;
        if let Some(facet) = &import.facet {
            self.ensure_facet_enabled(facet, "Transcoding a file")
                .await?;
        }
        let mut plan = plan::compose_disc(profile, &import.disc)?;
        // The copied title is planned later; the languages it keeps are
        // the title's settings now, as a media file's job takes them.
        if keeps_user_languages(profile) {
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(&import.title_id)
                .await?;
            if let Some(title) = title {
                plan.keep_languages = self.transcode_keep_languages(&title).await?;
            }
        }
        let sole_copy = import.sole_copy;
        let delivered = import.delivered;
        let copies = delivered.is_none();
        let mut disc = import.disc;
        if copies && !profile.is_remux() && disc.worker_copy.is_some() && disc.dvd.is_none() {
            // The worker that read the disc makes the title and encodes it, or
            // copies it for another when it is found unable to as it starts.
            disc.stage = DiscStage::Title;
        }
        let recorded = tokio::task::spawn_blocking(move || {
            // A title made by the read plays from its own file, and one read
            // from its worker's copy has its clips there: no clip in the
            // disc's folder is read for it.
            let result = if copies && disc.worker_copy.is_none() {
                disc.record_clips_blocking(&crate::disk::Disk::process())
            } else {
                Ok(())
            };
            (disc, result)
        })
        .await
        .map_err(|error| AppError::Repository(format!("recording a disc's clips: {error}")))?;
        let disc = match recorded {
            (disc, Ok(())) => disc,
            (_, Err((clip, fit))) => {
                return Err(AppError::validation_refused_with_facts(
                    refusal::JobReason::SourceUnreadable,
                    format!("Clip {clip} of the disc could not be recorded: {fit:?}."),
                    vec![RefusalFact::new(refusal::DISC_CLIP_FACT, clip)],
                ));
            }
        };
        let now = Utc::now();
        let job = TranscodeJob {
            id: scryer_domain::Id::new().0,
            subject: TranscodeSubject::DiscImport {
                import_id: import.import_id,
                disc_title_id: disc.title_id.clone(),
            },
            title_id: import.title_id,
            facet: import.facet,
            episode_id: None,
            profile_id: profile.id.clone(),
            profile_revision: profile.revision,
            executor: TranscodeExecutorKind::RemoteWorker,
            state: if delivered.is_some() {
                TranscodeJobState::Assembling
            } else {
                TranscodeJobState::Queued
            },
            worker_id: None,
            run: 0,
            failed_runs: 0,
            confirmed_segments: 0,
            plan,
            ledger: TranscodeLedger::default(),
            source_path: disc.root.clone(),
            source_size: delivered
                .as_ref()
                .map_or_else(|| disc.total_bytes(), |title| title.size),
            disc: Some(disc),
            optical: None,
            output_path: delivered.as_ref().map(|title| title.path.clone()),
            output_size: delivered.as_ref().map(|title| title.size),
            output_blake3: delivered.map(|title| title.blake3),
            reason: None,
            reason_facts: Vec::new(),
            detail: None,
            failure: None,
            job_run_id: None,
            queued_by: origin.queued_by,
            queued_at: now,
            started_at: None,
            updated_at: now,
            finished_at: None,
            original: origin.original,
            started_by: origin.trigger,
            started_by_ref_id: origin.trigger_ref_id,
            placement_settle: false,
        };
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        ensure_room_for_job(&state)?;
        let copying = |open: &TranscodeJob| open.subject.import_id() == job.subject.import_id();
        if (sole_copy && state.jobs.values().any(copying))
            || !self
                .services
                .config
                .transcode_jobs
                .insert_disc_if_none_open(&job)
                .await?
        {
            return Err(AppError::validation_refused(
                refusal::JobReason::AlreadyQueued,
                "The import already has a disc copy that has not ended.",
            ));
        }
        info!(job_id = %job.id, subject = ?job.subject, "queued a disc copy");
        state.insert(job.clone());
        drop(state);
        queue.note_waiting_changed();
        queue.ring();
        Ok(job)
    }

    /// Take up the jobs `ids`, queued for titles their disc's read made: a
    /// profile that only copies has each placed as it is, any other has it
    /// transcoded.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) fn go_on_with_delivered_titles<'a>(&self, ids: impl IntoIterator<Item = &'a str>) {
        for id in ids {
            self.spawn_transcode_assembly(id.to_string());
        }
    }

    /// The disc folder and title the open disc job of `import_id` copies,
    /// when it has one.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) async fn open_disc_import_copy(
        &self,
        import_id: &str,
    ) -> AppResult<Option<(String, String)>> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        Ok(state
            .jobs
            .values()
            .filter(|job| job.subject.import_id() == Some(import_id))
            .find_map(|job| job.disc.as_ref())
            .map(|disc| (disc.root.clone(), disc.title_id.clone())))
    }

    /// The id of the open job that copies the title `disc_title_id` of the
    /// disc import `import_id`, when there is one.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) async fn open_disc_import_title_job(
        &self,
        import_id: &str,
        disc_title_id: &str,
    ) -> AppResult<Option<String>> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        Ok(state
            .jobs
            .values()
            .find(|job| {
                job.subject.import_id() == Some(import_id)
                    && job.subject.disc_title_id() == Some(disc_title_id)
            })
            .map(|job| job.id.clone()))
    }

    /// Cancel every open copy job of the disc import `import_id` under one
    /// hold of the queue. A job being placed is left to its placement.
    pub(crate) async fn cancel_disc_import_jobs_now(&self, import_id: &str) -> AppResult<()> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let ids: Vec<String> = state
            .jobs
            .values()
            .filter(|job| job.subject.import_id() == Some(import_id))
            .filter(|job| !state.placing.contains(&job.id))
            .map(|job| job.id.clone())
            .collect();
        // One statement for every job of the import, as a single cancel ends
        // one: a job placing its file is left to finish, as there.
        self.end_transcode_jobs(
            &mut state,
            &ids,
            TranscodeJobState::Cancelled,
            None,
            "the transcode job was cancelled",
        )
        .await
    }

    /// The disc folders the open disc jobs read, as stored. Read from the
    /// open jobs Scryer holds, which it reads from the store once, so it
    /// holds after a restart and lets a folder go when its job ends.
    pub(crate) async fn open_disc_job_roots(&self) -> AppResult<Vec<String>> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        Ok(state
            .jobs
            .values()
            .filter_map(|job| job.disc.as_ref())
            .map(|disc| disc.root.clone())
            .collect())
    }

    /// Cancel a job. A job with a run is cancelled through the run's common
    /// cancel; one without, not started yet, directly under the same hold of
    /// the queue lock that found it has none.
    pub async fn cancel_transcode_job(&self, actor: &User, id: &str) -> AppResult<TranscodeJob> {
        self.require_transcode_job_admin(actor).await?;
        #[cfg(test)]
        self.pass_transcode_control_gate().await;
        let run_id = {
            let queue = self.transcode_queue();
            let mut state = queue.state.lock().await;
            self.load_transcode_queue(&mut state).await?;
            match state.jobs.get(id) {
                Some(job) if state.placing.contains(id) => return Err(state_conflict(job)),
                Some(_) => match state.runs.get(id) {
                    Some(run) => Some(run.id().to_string()),
                    None => {
                        self.cancel_transcode_job_in(&mut state, id).await?;
                        None
                    }
                },
                None => {
                    drop(state);
                    let job = self.stored_transcode_job(id).await?;
                    return Err(state_conflict(&job));
                }
            }
        };
        if let Some(run_id) = run_id
            && !self.request_job_run_cancel(&run_id).await?
        {
            self.cancel_transcode_job_now(id).await?;
        }
        self.services
            .config
            .transcode_jobs
            .get(id)
            .await?
            .ok_or_else(|| not_found(id))
    }

    /// A page of the jobs no run shows yet, queued or paused before their
    /// first start, in queue order, with what each queued one waits for. A
    /// system settings manager sees every user's, anyone else their own.
    pub async fn waiting_transcode_jobs(
        &self,
        actor: &User,
        limit: Option<usize>,
        offset: usize,
    ) -> AppResult<WaitingTranscodeJobList> {
        let queued_by = if self
            .has_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?
        {
            None
        } else {
            Some(actor.id.as_str())
        };
        let limit = limit
            .unwrap_or(super::DEFAULT_LIST_LIMIT)
            .clamp(1, super::MAX_LIST_LIMIT);
        let mut jobs = self
            .services
            .config
            .transcode_jobs
            .list_waiting(queued_by, limit + 1, offset)
            .await?;
        let has_more = jobs.len() > limit;
        jobs.truncate(limit);
        let queue = self.transcode_queue();
        let waiting_for = queue.waiting_for();
        for job in &mut jobs {
            if job.state == TranscodeJobState::Queued {
                job.waiting_for = waiting_for.get(&job.id).copied();
            }
        }
        drop(waiting_for);
        Ok(WaitingTranscodeJobList { jobs, has_more })
    }

    /// How many jobs [`Self::waiting_transcode_jobs`] lists over every page.
    pub async fn count_waiting_transcode_jobs(&self, actor: &User) -> AppResult<u64> {
        let queued_by = (!self
            .has_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?)
            .then_some(actor.id.as_str());
        self.services
            .config
            .transcode_jobs
            .count_waiting(queued_by)
            .await
    }

    /// Changes to the jobs no run shows yet, for Activity to read its page
    /// again.
    pub fn subscribe_waiting_transcode_jobs(&self) -> tokio::sync::watch::Receiver<u64> {
        self.transcode_queue().subscribe_waiting()
    }

    /// Pause a job for its owner or a system settings manager. A started job
    /// is paused through its run, one that has not started directly.
    pub async fn pause_transcode_job(&self, actor: &User, id: &str) -> AppResult<TranscodeJob> {
        if let Some(run_id) = self
            .control_transcode_job(actor, id, WaitingControl::Pause)
            .await?
        {
            self.pause_job_run(actor, &run_id).await?;
        }
        self.stored_transcode_job(id).await
    }

    /// Resume a paused job for its owner or a system settings manager, the
    /// way [`Self::pause_transcode_job`] paused it.
    pub async fn resume_transcode_job(&self, actor: &User, id: &str) -> AppResult<TranscodeJob> {
        if let Some(run_id) = self
            .control_transcode_job(actor, id, WaitingControl::Resume)
            .await?
        {
            self.resume_job_run(actor, &run_id).await?;
        }
        self.stored_transcode_job(id).await
    }

    /// Control an open job for its owner or a system settings manager. A
    /// job with no run is controlled here, under the same hold of the queue
    /// lock that found it has none, so a start cannot slip in between.
    /// Returns the run of a started job, to control through it once the
    /// lock is released.
    async fn control_transcode_job(
        &self,
        actor: &User,
        id: &str,
        control: WaitingControl,
    ) -> AppResult<Option<String>> {
        let manager = self
            .has_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        #[cfg(test)]
        self.pass_transcode_control_gate().await;
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let Some(job) = state.jobs.get(id) else {
            drop(state);
            let job = self.stored_transcode_job(id).await?;
            return Err(state_conflict(&job));
        };
        let owner = job
            .queued_by
            .as_deref()
            .is_some_and(|owner| owner == actor.id);
        if !owner && !manager {
            return Err(AppError::unauthorized_reason(
                crate::JobsReason::RunControlDenied,
                "only the job's owner or a system settings manager may control it",
            ));
        }
        if let Some(run) = state.runs.get(id) {
            return Ok(Some(run.id().to_string()));
        }
        match control {
            WaitingControl::Pause => self.pause_transcode_job_in(&mut state, id).await?,
            WaitingControl::Resume => {
                if self.resume_transcode_job_in(&mut state, id).await? {
                    drop(state);
                    queue.ring();
                }
            }
        }
        Ok(None)
    }

    async fn stored_transcode_job(&self, id: &str) -> AppResult<TranscodeJob> {
        self.services
            .config
            .transcode_jobs
            .get(id)
            .await?
            .ok_or_else(|| not_found(id))
    }

    /// What each open job of `job_ids` does now, and what its run last
    /// reported, by job, from the queue's memory under its one lock. A job
    /// that has ended has none.
    pub(crate) async fn transcode_job_standings(
        &self,
        job_ids: &[&str],
    ) -> HashMap<String, super::TranscodeJobStanding> {
        if job_ids.is_empty() {
            return HashMap::new();
        }
        let queue = self.transcode_queue();
        let state = queue.state.lock().await;
        job_ids
            .iter()
            .filter_map(|id| {
                let standing = super::TranscodeJobStanding {
                    stage: state.stage(id)?,
                    progress: state
                        .runs
                        .get(*id)
                        .map(|run| run.record().activity.progress.clone()),
                };
                Some(((*id).to_string(), standing))
            })
            .collect()
    }

    /// What each open job of `job_ids` does now, as
    /// [`Self::transcode_job_standings`].
    pub(crate) async fn transcode_job_stages(
        &self,
        job_ids: &[&str],
    ) -> HashMap<String, TranscodeJobStage> {
        if job_ids.is_empty() {
            return HashMap::new();
        }
        let queue = self.transcode_queue();
        let state = queue.state.lock().await;
        job_ids
            .iter()
            .filter_map(|id| Some(((*id).to_string(), state.stage(id)?)))
            .collect()
    }

    /// One job.
    pub async fn transcode_job(&self, actor: &User, id: &str) -> AppResult<TranscodeJob> {
        self.require_transcode_job_admin(actor).await?;
        self.services
            .config
            .transcode_jobs
            .get(id)
            .await?
            .ok_or_else(|| not_found(id))
    }

    /// A job's transcode record: the one its current run wrote, or what its
    /// plan holds before a run starts.
    pub async fn transcode_job_record(&self, actor: &User, id: &str) -> AppResult<TranscodeRecord> {
        self.require_transcode_job_admin(actor).await?;
        let jobs = &self.services.config.transcode_jobs;
        if let Some(record) = jobs.record(id).await? {
            return Ok(record);
        }
        jobs.get(id)
            .await?
            .map(|job| TranscodeRecord::planned(&job.plan))
            .ok_or_else(|| not_found(id))
    }

    /// The transcode record a placed file keeps; `None` for a file that
    /// keeps none.
    pub async fn media_file_transcode_record(
        &self,
        actor: &User,
        media_file_id: &str,
    ) -> AppResult<Option<TranscodeRecord>> {
        self.require_transcode_job_admin(actor).await?;
        self.services
            .library
            .media_files
            .media_file_transcode_record(media_file_id)
            .await
    }

    /// A page of jobs, newest queued first.
    pub async fn list_transcode_jobs(
        &self,
        actor: &User,
        query: TranscodeJobQuery,
    ) -> AppResult<TranscodeJobList> {
        self.require_transcode_job_admin(actor).await?;
        let limit = query
            .limit
            .unwrap_or(super::DEFAULT_LIST_LIMIT)
            .clamp(1, super::MAX_LIST_LIMIT);
        let filter = TranscodeJobFilter {
            states: query.states,
            media_file_id: query.media_file_id,
        };
        let mut jobs = self
            .services
            .config
            .transcode_jobs
            .list(&filter, limit + 1, query.offset.unwrap_or(0))
            .await?;
        let has_more = jobs.len() > limit;
        jobs.truncate(limit);
        Ok(TranscodeJobList { jobs, has_more })
    }

    /// Queue one transcode per file with `profile` for a rule, under one
    /// hold of the queue and one write transaction. A file that already has a
    /// job that has not ended is left out, and so is one the profile cannot
    /// plan for, with its refusal code; neither stops the others. Refused as
    /// a whole with [`refusal::JobReason::QueueFull`] when the new jobs do not fit.
    pub(crate) async fn queue_rule_transcode_jobs(
        &self,
        files: &[crate::TitleMediaFile],
        profile: &crate::transcode_profiles::TranscodeProfile,
        origin: TranscodeJobOrigin,
    ) -> AppResult<RuleTranscodeQueueing> {
        self.ensure_transcoding_allowed()?;
        let mut outcome = RuleTranscodeQueueing::default();
        if files.is_empty() {
            return Ok(outcome);
        }
        // The files' titles in one read: whole only for the languages a
        // profile that keeps the user's writes, and otherwise just what
        // their content types are read from.
        let mut title_ids: Vec<String> = files.iter().map(|file| file.title_id.clone()).collect();
        title_ids.sort_unstable();
        title_ids.dedup();
        let titles = &self.services.catalog.titles;
        let mut keep_languages: HashMap<String, Vec<String>> = HashMap::new();
        let mut content: HashMap<
            String,
            (
                MediaFacet,
                crate::transcoding::content::ContentClassification,
            ),
        > = HashMap::new();
        if keeps_user_languages(profile) {
            let whole = titles.get_by_ids(&title_ids).await?;
            keep_languages = self.transcode_keep_languages_for(&whole).await?;
            for title in &whole {
                content.insert(
                    title.id.clone(),
                    (
                        title.facet.clone(),
                        classify_title(&TitleContentSignals::of(title)),
                    ),
                );
            }
        } else {
            for signals in titles.list_title_content_signals(&title_ids).await? {
                content.insert(
                    signals.title_id.clone(),
                    (signals.facet.clone(), classify_title(&signals)),
                );
            }
        }
        // A facet turned off for the instance queues nothing new: its files
        // are refused, and the rest are queued.
        let disabled = self.disabled_facets().await?;
        let now = Utc::now();
        let mut jobs = Vec::with_capacity(files.len());
        for file in files {
            let known = content.get(&file.title_id);
            if known.is_some_and(|(facet, _)| disabled.contains(facet)) {
                outcome
                    .refused
                    .push((file.id.clone(), refusal::FacetReason::Disabled.into()));
                continue;
            }
            if plan::changes_nothing(profile) {
                outcome.unchanged.push(file.id.clone());
                continue;
            }
            let languages = keep_languages
                .get(&file.title_id)
                .map_or(&[][..], Vec::as_slice);
            // A file whose analysis must be renewed is read when its job is
            // about to start, not here.
            match plan::compose_scan_later(profile, file, languages) {
                Ok(mut plan) => {
                    plan.content = known.map(|(_, classification)| classification.clone());
                    let facet = known.map(|(facet, _)| facet.clone());
                    let job = new_transcode_job(file, facet, profile, plan, &origin, now);
                    if let Some(taken) = super::place::destination_taken_for(
                        self,
                        &super::place::PlacementRequest::of(&job),
                        file,
                        super::place::removes_original(origin.original),
                    )
                    .await
                    {
                        outcome.refused.push((file.id.clone(), taken.code.into()));
                        continue;
                    }
                    jobs.push(job);
                }
                Err(error) => match known_validation_reason(&error) {
                    Some(reason) => outcome.refused.push((file.id.clone(), reason)),
                    None => return Err(error),
                },
            }
        }
        if jobs.is_empty() {
            return Ok(outcome);
        }
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        if state.jobs.len() + jobs.len() > MAX_OPEN_JOBS {
            return Err(AppError::validation_refused_with_facts(
                refusal::JobReason::QueueFull,
                format!("At most {MAX_OPEN_JOBS} transcode jobs can wait or run at once."),
                vec![RefusalFact::new(
                    refusal::MAX_OPEN_JOBS_FACT,
                    MAX_OPEN_JOBS.to_string(),
                )],
            ));
        }
        let stored = self
            .services
            .config
            .transcode_jobs
            .insert_many_if_none_open(&jobs)
            .await?;
        let queued: Vec<TranscodeJob> = jobs
            .into_iter()
            .zip(stored)
            .filter_map(|(job, stored)| {
                if stored {
                    Some(job)
                } else {
                    outcome
                        .already_open
                        .extend(job.subject.media_file_id().map(str::to_string));
                    None
                }
            })
            .collect();
        if queued.is_empty() {
            return Ok(outcome);
        }
        // No run shows the jobs until each starts.
        for job in queued {
            info!(job_id = %job.id, subject = ?job.subject, "queued a transcode job for a rule");
            outcome
                .queued
                .extend(job.subject.media_file_id().map(str::to_string));
            state.insert(job);
        }
        drop(state);
        queue.note_waiting_changed();
        queue.ring();
        Ok(outcome)
    }

    /// The run that shows a job from its first start, with a new id: as it
    /// is now, by whoever or whatever queued it.
    fn transcode_run_registration(&self, job: &TranscodeJob) -> JobRunRegistration {
        JobRunRegistration::new(
            JobKey::Transcode,
            job.started_by,
            DomainEventActor::from(job.queued_by.clone()),
        )
        .owner(job.queued_by.clone())
        .initial_status(run_status_of(job.state))
        .activity(JobRunActivity {
            subject: JobRunSubject {
                title_id: Some(job.title_id.clone()),
                episode_id: job.episode_id.clone(),
                media_file_id: job.subject.media_file_id().map(str::to_string),
                ..JobRunSubject::default()
            },
            transcode_job_id: Some(job.id.clone()),
            ..JobRunActivity::default()
        })
        .pause_hooks(Arc::new(TranscodeJobControl {
            app: self.clone(),
            job_id: job.id.clone(),
        }))
    }

    /// The run ids of the jobs that have not ended and have started, for
    /// the restart's sweep of interrupted runs to spare: the queue takes them
    /// back when it loads.
    pub async fn open_transcode_job_run_ids(&self) -> AppResult<Vec<String>> {
        self.services.config.transcode_jobs.open_job_run_ids().await
    }

    /// Read the open jobs once. A job that has started takes back the run
    /// that showed it before the restart; a job that has not has none, and
    /// nothing is written for it. Every read and write comes first and the
    /// queue is filled only once they all landed, so a load that fails
    /// leaves nothing behind and the next one starts clean. What such a load
    /// already changed in the store is carried to the next: the clean-stop
    /// marks it took, and the deaths it counted and wrote, which are not
    /// counted again.
    ///
    /// A job Scryer was running part of itself when it stopped (see
    /// [`in_process_phase`]) is taken up as it was when a clean shutdown
    /// marked it. Without the mark Scryer died under that part, and the part
    /// may be what killed it: the death is counted on the job, by part, and
    /// the job is taken up again while that part's count stays within
    /// [`run_losses::SCRYER_DEATHS_ALLOWED`]. One more fails it with
    /// [`refusal::JobReason::DiedWithScryer`] and nothing of it starts, so one job
    /// cannot take Scryer down at every start. A placement Scryer died under
    /// is checked for having landed instead of being placed again: the job
    /// stays open and ends placed when its file is found in the library and
    /// failed otherwise (see [`PlacementMode::SettleDead`]). The same write
    /// that ends the others records on it that its check has begun, and a
    /// death under that check counts as one under the placement. Every
    /// count is written in that one write.
    async fn load_transcode_queue(&self, state: &mut QueueState) -> AppResult<()> {
        if state.loaded {
            return Ok(());
        }
        let store = &self.services.config.transcode_jobs;
        // While the host turned transcoding off, the open jobs are only read:
        // nothing an earlier start left is ended, settled, assembled or taken
        // back, and no clean-stop mark is used up, so a start without the
        // switch finds every job as it was left.
        if self.transcoding_disabled_by_environment() {
            let jobs = store.list_open(MAX_OPEN_JOBS).await?;
            self.show_held_transcode_runs(state, &jobs).await?;
            for job in jobs {
                // A placement an earlier start left unchecked is settled by
                // the next start that transcodes; until then it is not
                // cancelled under that check.
                if in_process_phase(&job) == Some(refusal::InProcessPhase::Placement) {
                    state.placing.insert(job.id.clone());
                }
                if job.state == TranscodeJobState::Queued && !state.runs.contains_key(&job.id) {
                    self.transcode_queue().waiting_for().insert(
                        job.id.clone(),
                        availability::refusal::AvailabilityReason::DisabledByEnvironment.into(),
                    );
                }
                self.transcode_queue().note_disc_scratch(&job);
                self.transcode_queue().note_run_scratch(&job);
                state.insert(job);
            }
            state.loaded = true;
            return Ok(());
        }
        let mut jobs = store.list_open(MAX_OPEN_JOBS).await?;
        // Taking the marks clears them in the store, so they are held until
        // a load succeeds: one that fails after this still finds them.
        let taken = store.take_clean_stops().await?;
        state.held_clean_stops.extend(taken);
        let clean_stops = &state.held_clean_stops;
        let mut endings = Vec::new();
        let mut dying = Vec::new();
        let mut settle = HashSet::new();
        let mut settle_at = Vec::new();
        // Jobs taken up again after a death that is let pass.
        let mut retaken = Vec::new();
        for (index, job) in jobs.iter_mut().enumerate() {
            let phase = in_process_phase(job);
            // An earlier load of this process counted and wrote this death
            // before it failed: the job is taken up as that load left it.
            if state.counted_deaths.contains(&job.id) {
                if phase == Some(refusal::InProcessPhase::Placement) && job.placement_settle {
                    settle.insert(job.id.clone());
                }
                continue;
            }
            // A check of whether a placement landed began at an earlier start
            // and never finished: the check may be what took Scryer down, so
            // it counts as a death under the placement, clean-stop mark or
            // not.
            let settle_died =
                job.placement_settle && phase == Some(refusal::InProcessPhase::Placement);
            if !settle_died && clean_stops.contains(&job.id) {
                continue;
            }
            let Some(phase) = phase else {
                continue;
            };
            let job_id = job.id.clone();
            // Each death under a part counts; the first few are let pass.
            let (deaths, past) = run_losses::count_scryer_death(job, phase);
            if !past {
                if phase == refusal::InProcessPhase::Placement {
                    warn!(
                        job_id,
                        deaths,
                        "Scryer stopped while it placed this transcode or checked its placement; the job ends placed if its file is in the library, and failed otherwise"
                    );
                    settle.insert(job_id);
                    settle_at.push(index);
                } else {
                    warn!(
                        job_id,
                        phase = phase.code(),
                        deaths,
                        "Scryer stopped while it ran part of this transcode job itself; the job is taken up again"
                    );
                    retaken.push(index);
                }
                continue;
            }
            warn!(
                job_id,
                phase = phase.code(),
                deaths,
                "Scryer stopped too many times while it ran part of this transcode job itself; the job fails instead of starting again"
            );
            dying.push((index, phase, deaths));
        }
        self.settle_disc_imports_of(
            state,
            &dying
                .iter()
                .map(|(index, _, _)| {
                    (
                        &jobs[*index],
                        TranscodeJobState::Failed,
                        Some(refusal::JobReason::DiedWithScryer.into()),
                    )
                })
                .collect::<Vec<_>>(),
        )
        .await?;
        for (index, phase, deaths) in dying {
            // Its runs died with Scryer: nothing of them still writes.
            let ending = self
                .prepare_transcode_job_end_of(
                    jobs[index].clone(),
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::DiedWithScryer.into()),
                    vec![
                        RefusalFact::new(refusal::PHASE_FACT, phase.code()),
                        RefusalFact::new(refusal::DEATHS_FACT, deaths.to_string()),
                    ],
                    None,
                    true,
                )
                .await;
            endings.push((index, ending));
        }
        if !endings.is_empty() || !settle_at.is_empty() || !retaken.is_empty() {
            let now = Utc::now();
            for (index, ending) in &mut endings {
                ending.job.updated_at = now;
                jobs[*index] = ending.job.clone();
            }
            // Each placement about to be checked records that its check has
            // begun, in the same write as the endings.
            for index in &settle_at {
                jobs[*index].placement_settle = true;
                jobs[*index].updated_at = now;
            }
            // A job taken up again keeps the count of its deaths.
            for index in &retaken {
                jobs[*index].updated_at = now;
            }
            let written: Vec<TranscodeJob> = endings
                .iter()
                .map(|(_, ending)| ending.job.clone())
                .chain(settle_at.iter().map(|index| jobs[*index].clone()))
                .chain(retaken.iter().map(|index| jobs[*index].clone()))
                .collect();
            store.update_many(&written).await?;
            state
                .counted_deaths
                .extend(written.into_iter().map(|job| job.id));
        }
        let runs = self.take_back_transcode_runs(&mut jobs).await?;
        let assembler = self.services.config.transcode_assembler.clone();
        let mut assemble = Vec::new();
        // The endings are in the jobs' order.
        let mut next_end = 0;
        for (index, job) in jobs.into_iter().enumerate() {
            // An ended job stays out of the queue; its run, taken back with
            // the others, ends with it below.
            if endings.get(next_end).is_some_and(|(at, _)| *at == index) {
                next_end += 1;
                continue;
            }
            if job.state == TranscodeJobState::Assembling
                && assembler.available()
                && !settle.contains(&job.id)
            {
                assemble.push(job.id.clone());
            }
            self.transcode_queue().note_disc_scratch(&job);
            self.transcode_queue().note_run_scratch(&job);
            state.insert(job);
        }
        state.runs.extend(runs);
        state.loaded = true;
        state.held_clean_stops.clear();
        state.counted_deaths.clear();
        state.placing.extend(settle.iter().cloned());
        state.settling.extend(settle.iter().cloned());
        for job_id in settle {
            self.spawn_transcode_settle(job_id);
        }
        for (_, ending) in endings {
            self.finish_transcode_job_end(
                state,
                ending,
                "Scryer stopped while it ran part of this transcode itself",
            )
            .await;
        }
        for job_id in assemble {
            self.spawn_transcode_assembly(job_id);
        }
        self.resume_optical_placements(state);
        self.count_waiting_optical_reads(state);
        Ok(())
    }

    /// Take back the runs of started jobs, in one read of the active runs.
    /// A started job whose run is no longer active (a restart that could not
    /// spare it ended it) gets a new one, as its first start gave it one:
    /// every new run id in one write, and every run in one more once that
    /// write has landed. A run is taken charge of only after every write, so
    /// a failure drops no handle of a run that is still going.
    async fn take_back_transcode_runs(
        &self,
        jobs: &mut [TranscodeJob],
    ) -> AppResult<HashMap<String, JobRunHandle>> {
        // The job each stored run id shows.
        let mut started: HashMap<String, String> = jobs
            .iter()
            .filter_map(|job| Some((job.job_run_id.clone()?, job.id.clone())))
            .collect();
        let mut runs = HashMap::new();
        if started.is_empty() {
            return Ok(runs);
        }
        let active = self.services.events.job_runs.list_active_job_runs().await?;
        let mut kept = Vec::new();
        for mut record in active {
            if record.job_key != JobKey::Transcode {
                continue;
            }
            let Some(job_id) = started.remove(&record.id) else {
                continue;
            };
            record.activity.transcode_job_id = Some(job_id.clone());
            kept.push((job_id, record));
        }
        let lost: HashSet<String> = started.into_values().collect();
        let mut renewed = Vec::new();
        let mut renewed_jobs = Vec::new();
        if !lost.is_empty() {
            let mut run_ids = Vec::with_capacity(lost.len());
            for job in jobs.iter_mut().filter(|job| lost.contains(&job.id)) {
                let run_id = scryer_domain::Id::new().0;
                job.job_run_id = Some(run_id.clone());
                run_ids.push((job.id.clone(), run_id.clone()));
                renewed_jobs.push(job.id.clone());
                renewed.push(self.transcode_run_registration(job).run_id(run_id));
            }
            self.services
                .config
                .transcode_jobs
                .set_job_run_ids(&run_ids)
                .await?;
        }
        for (job_id, record) in kept {
            let controls = self.transcode_run_controls(&record, &job_id);
            runs.insert(job_id, self.attach_job_run(record, controls, false).await);
        }
        if !renewed.is_empty() {
            let count = renewed.len();
            match self.register_job_runs(renewed).await {
                Ok(handles) => runs.extend(renewed_jobs.into_iter().zip(handles)),
                Err(error) => {
                    // The jobs are kept and run; only their activity is missing.
                    warn!(error = %error, jobs = count, "could not give started transcode jobs a new run");
                }
            }
        }
        Ok(runs)
    }

    /// The controls of a started job's run, taken back with the run.
    fn transcode_run_controls(
        &self,
        record: &crate::JobRunRecord,
        job_id: &str,
    ) -> AttachedControls {
        AttachedControls::new(DomainEventActor::from(record.actor_user_id.clone())).pause_hooks(
            Arc::new(TranscodeJobControl {
                app: self.clone(),
                job_id: job_id.to_string(),
            }),
        )
    }

    /// Show the runs of the started jobs while the host turned transcoding
    /// off, in one read of the active runs: each waits, says why, and can
    /// still be cancelled. Nothing is stored, so a start without the switch
    /// finds every run as it was left. A run whose placement is not settled
    /// keeps no controls, as a cancel could not reach its job.
    async fn show_held_transcode_runs(
        &self,
        state: &mut QueueState,
        jobs: &[TranscodeJob],
    ) -> AppResult<()> {
        let started: HashMap<&str, &TranscodeJob> = jobs
            .iter()
            .filter_map(|job| Some((job.job_run_id.as_deref()?, job)))
            .collect();
        if started.is_empty() {
            return Ok(());
        }
        for mut record in self.services.events.job_runs.list_active_job_runs().await? {
            if record.job_key != JobKey::Transcode {
                continue;
            }
            let Some(job) = started.get(record.id.as_str()) else {
                continue;
            };
            record.activity.transcode_job_id = Some(job.id.clone());
            if job.state != TranscodeJobState::Paused {
                record.status = JobRunStatus::Queued;
                record.activity.queue = Some(JobRunQueueSlot {
                    position: None,
                    waiting_for: availability::refusal::AvailabilityReason::DisabledByEnvironment
                        .into(),
                    reason_facts: Vec::new(),
                });
            }
            let controls = if in_process_phase(job) == Some(refusal::InProcessPhase::Placement) {
                AttachedControls::new(DomainEventActor::from(record.actor_user_id.clone()))
            } else {
                self.transcode_run_controls(&record, &job.id)
            };
            let run = self.attach_job_run(record, controls, false).await;
            state.runs.insert(job.id.clone(), run);
        }
        Ok(())
    }

    /// Write a job's change to the store and to the queue.
    async fn store_transcode_job(
        &self,
        state: &mut QueueState,
        job: TranscodeJob,
    ) -> AppResult<()> {
        self.store_transcode_job_with_record(state, job, None).await
    }

    /// [`Self::store_transcode_job`] for a run that starts: the run's record
    /// is written in the same statement as the job.
    async fn store_transcode_job_with_record(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        run_record: Option<&TranscodeRecord>,
    ) -> AppResult<()> {
        job.updated_at = Utc::now();
        self.services
            .config
            .transcode_jobs
            .update(&job, run_record)
            .await?;
        let moved = state.moves_import(&job).map(str::to_string);
        self.put_stored_transcode_job(state, job);
        if let Some(import_id) = moved {
            self.announce_optical_import_of(&import_id).await;
        }
        Ok(())
    }

    /// Several jobs' changes in one write to the store, then to the queue.
    async fn store_transcode_jobs(
        &self,
        state: &mut QueueState,
        mut jobs: Vec<TranscodeJob>,
    ) -> AppResult<Vec<TranscodeJob>> {
        let now = Utc::now();
        for job in &mut jobs {
            job.updated_at = now;
        }
        self.services
            .config
            .transcode_jobs
            .update_many(&jobs)
            .await?;
        // The ended jobs leave the order in one pass.
        let ended: HashSet<&str> = jobs
            .iter()
            .filter(|job| !job.state.is_open())
            .map(|job| job.id.as_str())
            .collect();
        if !ended.is_empty() {
            state.order.retain(|id| !ended.contains(id.as_str()));
        }
        let moved: HashSet<&str> = jobs
            .iter()
            .filter_map(|job| state.moves_import(job))
            .collect();
        for job in &jobs {
            self.put_stored_transcode_job_of(state, job.clone(), false);
        }
        for import_id in moved {
            self.announce_optical_import_of(import_id).await;
        }
        Ok(jobs)
    }

    /// The queue's half of storing a job, once the store holds it.
    fn put_stored_transcode_job(&self, state: &mut QueueState, job: TranscodeJob) {
        self.put_stored_transcode_job_of(state, job, true);
    }

    /// [`Self::put_stored_transcode_job`]; an ended job is taken out of the
    /// order only when `in_order` says it is still there.
    fn put_stored_transcode_job_of(
        &self,
        state: &mut QueueState,
        job: TranscodeJob,
        in_order: bool,
    ) {
        let queue = self.transcode_queue();
        queue.note_disc_scratch(&job);
        queue.note_run_scratch(&job);
        if job.state != TranscodeJobState::Running {
            queue.clear_worker_away(&job.id);
        }
        let waiting = !state.runs.contains_key(&job.id);
        if job.state.is_open() {
            state.put(job);
        } else {
            queue.waiting_for().remove(&job.id);
            if in_order {
                state.remove(&job.id);
            } else {
                state.forget(&job.id);
            }
            // An ended job's pieces are gone from scratch: a join waiting
            // for room may have it now.
            queue.recheck_scratch();
        }
        if waiting {
            queue.note_waiting_changed();
        }
    }

    async fn set_transcode_run_status(
        &self,
        state: &QueueState,
        job_id: &str,
        status: JobRunStatus,
    ) {
        if let Some(run) = state.runs.get(job_id) {
            let run_id = run.id().to_string();
            self.set_job_run_control_status(&run_id, status).await;
        }
    }

    /// What a queued job waits for: the slot of its run when it went back
    /// to the queue after a start, and otherwise what Activity's page of
    /// waiting jobs shows. No place in line is kept, so a start changes
    /// nothing for the jobs behind it.
    async fn note_transcode_waiting(
        &self,
        state: &mut QueueState,
        job_id: &str,
        waiting_for: impl Into<TranscodeReason>,
    ) {
        let waiting_for = waiting_for.into();
        if state.runs.contains_key(job_id) {
            let reason_facts = state
                .jobs
                .get(job_id)
                .map(|job| job.reason_facts.clone())
                .unwrap_or_default();
            self.set_transcode_run_slot(
                state,
                job_id,
                Some(JobRunQueueSlot {
                    position: None,
                    waiting_for,
                    reason_facts,
                }),
            )
            .await;
            return;
        }
        let queue = self.transcode_queue();
        let changed =
            queue.waiting_for().insert(job_id.to_string(), waiting_for) != Some(waiting_for);
        if changed {
            queue.note_waiting_changed();
        }
    }

    async fn set_transcode_run_slot(
        &self,
        state: &mut QueueState,
        job_id: &str,
        slot: Option<JobRunQueueSlot>,
    ) {
        if let Some(run) = state.runs.get_mut(job_id)
            && run.record().activity.queue != slot
        {
            run.update_activity(|activity| activity.queue = slot.clone())
                .await;
        }
    }

    /// The worker gave its job back: it counts as idle from now.
    fn transcode_worker_freed(state: &mut QueueState, worker_id: Option<&str>) {
        if let Some(worker_id) = worker_id {
            state.idle_since.insert(worker_id.to_string(), Utc::now());
        }
    }

    /// Tell the worker running a job to stop it, over its link.
    fn stop_transcode_job_on(&self, executor: &str, job_id: &str) {
        self.services
            .config
            .transcode_worker_connections
            .stop_transcode_job(executor, job_id);
    }

    /// Take a job off its worker and put it back in the queue, keeping its
    /// place. Its pieces go: the next run starts over.
    async fn requeue_transcode_job(
        &self,
        state: &mut QueueState,
        job_id: &str,
        tell_worker: bool,
    ) -> AppResult<()> {
        self.requeue_transcode_job_for(state, job_id, tell_worker, None)
            .await
    }

    /// [`Self::requeue_transcode_job`], recording why the run did not hold
    /// when the executor said: the job shows that while it waits, until its
    /// next run starts.
    async fn requeue_transcode_job_for(
        &self,
        state: &mut QueueState,
        job_id: &str,
        tell_worker: bool,
        why: Option<RequeueReason>,
    ) -> AppResult<()> {
        let Some(mut job) = state.jobs.get(job_id).cloned() else {
            return Ok(());
        };
        let worker = prepare_transcode_requeue(&mut job, why);
        self.store_transcode_job(state, job).await?;
        self.finish_transcode_requeue(state, job_id, worker.as_deref(), tell_worker)
            .await;
        self.transcode_queue().ring();
        Ok(())
    }

    /// What follows a requeued job's write: its served taps go, its worker is
    /// told to stop it when `tell_worker` says, the worker is freed, and its
    /// run shows it queued on Scryer again. The caller rings the dispatcher.
    async fn finish_transcode_requeue(
        &self,
        state: &mut QueueState,
        job_id: &str,
        worker: Option<&str>,
        tell_worker: bool,
    ) {
        super::served_taps::ServedTaps::process().drop_job(job_id);
        if tell_worker && let Some(worker) = worker {
            self.stop_transcode_job_on(worker, job_id);
        }
        Self::transcode_worker_freed(state, worker);
        self.set_transcode_run_status(state, job_id, JobRunStatus::Queued)
            .await;
        if let Some(run) = state.runs.get_mut(job_id) {
            run.update_activity(|activity| {
                activity.runs_on = JobRunsOn::Scryer;
                activity.progress = JobRunProgress::default();
            })
            .await;
        }
    }

    /// End an open job as failed, refused or cancelled: its pieces go, the
    /// worker is told to drop it, and its run ends.
    #[allow(clippy::too_many_arguments)]
    async fn end_transcode_job(
        &self,
        state: &mut QueueState,
        job_id: &str,
        end: TranscodeJobState,
        reason: Option<TranscodeReason>,
        facts: Vec<RefusalFact>,
        detail: Option<String>,
        message: &str,
    ) -> AppResult<()> {
        self.end_transcode_job_quietly(state, job_id, end, reason, facts, detail, message)
            .await?;
        self.transcode_queue().ring();
        Ok(())
    }

    /// [`Self::end_transcode_job`] for a caller that rings the dispatcher
    /// itself, once, after the jobs it ends.
    #[allow(clippy::too_many_arguments)]
    async fn end_transcode_job_quietly(
        &self,
        state: &mut QueueState,
        job_id: &str,
        end: TranscodeJobState,
        reason: Option<TranscodeReason>,
        facts: Vec<RefusalFact>,
        detail: Option<String>,
        message: &str,
    ) -> AppResult<()> {
        let Some(job) = state.jobs.get(job_id).cloned() else {
            return Ok(());
        };
        self.settle_disc_imports_of(state, &[(&job, end, reason)])
            .await?;
        let ending = self
            .prepare_transcode_job_end(job, end, reason, facts, detail)
            .await;
        self.store_transcode_job(state, ending.job.clone()).await?;
        self.finish_transcode_job_end(state, ending, message).await;
        Ok(())
    }

    /// Tell the imports of the disc jobs among `ending` that their copies
    /// ended without placing a file, before anything of the end is done: a
    /// restart before the job's end is stored finds the job open, and it
    /// ends again, or places its file, so the import always converges.
    async fn settle_disc_imports_of(
        &self,
        state: &mut QueueState,
        ending: &[(&TranscodeJob, TranscodeJobState, Option<TranscodeReason>)],
    ) -> AppResult<()> {
        let copies: Vec<EndedDiscCopy> = ending
            .iter()
            .filter_map(|(job, end, reason)| {
                Some(EndedDiscCopy {
                    import_id: job.subject.import_id()?.to_string(),
                    disc_title_id: job.subject.disc_title_id()?.to_string(),
                    end: scryer_domain::DiscCopyEnd {
                        job_id: job.id.clone(),
                        state: disc_copy_end_state(*end),
                        reason_code: reason.map(|reason| reason.code().to_string()),
                    },
                })
            })
            .collect();
        for copy in &copies {
            state.note_ended_disc_copy(&copy.import_id, copy.end.clone());
        }
        settle_ended_disc_copies(self, &copies).await
    }

    /// Write an import's result that waits for its disc copy, under the
    /// queue's lock, where the copy's end is decided. While the import has
    /// an open disc job the wait is written as it is. Without one, the copy
    /// ended before the wait was written: the import says how it ended,
    /// with the job's end when it is known, and never that it is copying. A
    /// completed import is never rewritten, decided in the write itself, so
    /// a placement that lands meanwhile wins.
    pub(crate) async fn write_disc_import_wait(
        &self,
        import_id: &str,
        status: scryer_domain::ImportStatus,
        result_json: String,
    ) -> AppResult<()> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let open = state
            .jobs
            .values()
            .any(|job| job.subject.import_id() == Some(import_id));
        let result_json = if open {
            result_json
        } else {
            let imports = &self.services.workflow.imports;
            let Some(record) = imports.get_import_by_id(import_id).await? else {
                return Ok(());
            };
            if record.status == scryer_domain::ImportStatus::Completed {
                return Ok(());
            }
            let end = state.take_ended_disc_copy(import_id).or_else(|| {
                record
                    .result_json
                    .as_deref()
                    .and_then(crate::import::workflow::disc_import::recorded_disc_copy_end)
            });
            info!(
                import_id,
                known = end.is_some(),
                "a disc copy ended before its import wrote that it waits for it"
            );
            crate::import::workflow::disc_import::ended_disc_copy_result(
                record.import_type,
                &result_json,
                end.as_ref(),
            )
            .unwrap_or(result_json)
        };
        self.update_import_statuses_and_notify(vec![crate::ImportStatusUpdate {
            import_id: import_id.to_string(),
            status,
            result_json: Some(result_json),
            keep_completed: true,
        }])
        .await
    }

    /// The first half of a job's end, before it is stored: the worker is
    /// told to drop it, its pieces and output go, and the job is ended.
    async fn prepare_transcode_job_end(
        &self,
        job: TranscodeJob,
        end: TranscodeJobState,
        reason: Option<TranscodeReason>,
        facts: Vec<RefusalFact>,
        detail: Option<String>,
    ) -> TranscodeJobEnd {
        self.prepare_transcode_job_end_of(job, end, reason, facts, detail, false)
            .await
    }

    /// [`Self::prepare_transcode_job_end`]; `runs_died` says that no run of
    /// the job can still write, as at a start after Scryer died under it.
    async fn prepare_transcode_job_end_of(
        &self,
        mut job: TranscodeJob,
        end: TranscodeJobState,
        reason: Option<TranscodeReason>,
        facts: Vec<RefusalFact>,
        detail: Option<String>,
        runs_died: bool,
    ) -> TranscodeJobEnd {
        let ran = !bulk_end::never_ran(&job);
        super::served_taps::ServedTaps::process().drop_job(&job.id);
        let worker = job.worker_id.take();
        if let Some(worker) = &worker {
            self.stop_transcode_job_on(worker, &job.id);
        }
        let received = if job.optical.is_some() {
            optical_read::run_received(&job)
        } else {
            0
        };
        self.discard_pieces(&mut job, None);
        let job_id = job.id.clone();
        let id = || job_id.clone();
        let imports_own = output_is_the_imports(&job);
        if let Some(output) = job.output_path.take().filter(|_| !imports_own) {
            self.tidy_scratch(Tidy::File {
                job_id: id(),
                path: output,
            });
        }
        if job.disc.is_some() {
            self.tidy_scratch(Tidy::DiscTitle { job_id: id() });
        }
        // With a worker, its run may still be writing: what that run leaves
        // goes when it reports its end (see `transcode_pass_ended`). A job
        // that never ran made nothing there.
        if ran {
            if worker.is_none() || runs_died {
                self.tidy_scratch(Tidy::EndedRuns { job_id: id() });
            }
            self.tidy_scratch(Tidy::EmptyFolder { job_id: id() });
        }
        let outcome_reason = run_outcome_reason(reason, &facts);
        job.placement_settle = false;
        job.state = end;
        job.reason = reason.map(Into::into);
        job.reason_facts = facts;
        if detail.is_some() {
            job.detail = detail;
        }
        job.finished_at = Some(Utc::now());
        TranscodeJobEnd {
            job,
            worker,
            outcome_reason,
            end,
            reason,
            received,
        }
    }

    /// The second half of a job's end, once it is stored: its worker is
    /// free and its run ends.
    async fn finish_transcode_job_end(
        &self,
        state: &mut QueueState,
        ending: TranscodeJobEnd,
        message: &str,
    ) {
        let TranscodeJobEnd {
            job,
            worker,
            outcome_reason,
            end,
            reason,
            received,
        } = ending;
        let job_id = job.id.as_str();
        Self::transcode_worker_freed(state, worker.as_deref());
        // A job refused before its first run has none that shows it: one is
        // made, as it ends, so Activity says why.
        let run = match state.runs.remove(job_id) {
            None if end == TranscodeJobState::Refused => {
                match self
                    .register_job_run(self.transcode_run_registration(&job))
                    .await
                {
                    Ok(run) => Some(run),
                    Err(error) => {
                        warn!(job_id, error = %error, "could not show why a transcode job was refused");
                        None
                    }
                }
            }
            run => run,
        };
        if let Some(mut run) = run {
            run.update_activity(|activity| {
                activity.queue = None;
                activity.outcome_reason = outcome_reason.map(str::to_string);
                activity.outcome_facts = job.reason_facts.clone();
            })
            .await;
            let outcome = match end {
                TranscodeJobState::Cancelled => JobRunOutcome::Cancelled {
                    summary_text: None,
                    summary_json: None,
                },
                TranscodeJobState::Placed => JobRunOutcome::Finished {
                    summary_text: Some(message.to_string()),
                    summary_json: None,
                    library_scan_progress: None,
                    status: None,
                },
                _ => JobRunOutcome::Failed {
                    error_text: message.to_string(),
                },
            };
            if let Err(error) = run.finish(outcome).await {
                warn!(job_id, error = %error, "could not end a transcode job's run");
            }
        }
        info!(
            job_id,
            state = end.as_str(),
            reason = reason.map_or("", TranscodeReason::code),
            "a transcode job ended"
        );
        if job.optical.is_some() {
            let reader = state
                .optical_noted
                .remove(job_id)
                .and_then(|noted| noted.reader);
            self.optical_read_job_ended(&job, received, reader).await;
        }
    }

    /// Keep how the pass that fails a job ended with the job; the job's end,
    /// which follows at once, stores it.
    fn note_transcode_failure(&self, state: &mut QueueState, job_id: &str, end: &TranscodePassEnd) {
        if let Some(job) = state.jobs.get_mut(job_id) {
            job.failure = Some(failure_of(end));
        }
    }

    /// The cancel hook's work, and the cancel of a job with no run.
    pub(crate) async fn cancel_transcode_job_now(&self, job_id: &str) -> AppResult<()> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        self.cancel_transcode_job_in(&mut state, job_id).await
    }

    async fn cancel_transcode_job_in(&self, state: &mut QueueState, job_id: &str) -> AppResult<()> {
        if !state.jobs.contains_key(job_id) || state.placing.contains(job_id) {
            return Ok(());
        }
        self.end_transcode_job(
            state,
            job_id,
            TranscodeJobState::Cancelled,
            None,
            Vec::new(),
            None,
            "the transcode job was cancelled",
        )
        .await
    }

    /// The pause hook's work: a queued job is held, a running one stopped on
    /// its worker. It goes back to the queue when resumed.
    pub(crate) async fn pause_transcode_job_now(&self, job_id: &str) -> AppResult<()> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        self.pause_transcode_job_in(&mut state, job_id).await
    }

    async fn pause_transcode_job_in(&self, state: &mut QueueState, job_id: &str) -> AppResult<()> {
        let Some(job) = state.jobs.get(job_id).cloned() else {
            return Err(not_found(job_id));
        };
        if state.places_read(job_id) {
            return Err(state_conflict(&job));
        }
        match job.state {
            TranscodeJobState::Paused => {
                if held_by_allowance(&job) {
                    // The operator's pause outlasts the schedule's and the
                    // pause switch's.
                    let mut job = job;
                    job.reason = Some(refusal::JobReason::PausedByOperator.into());
                    self.store_transcode_job(state, job).await?;
                }
                Ok(())
            }
            TranscodeJobState::Queued | TranscodeJobState::Running => {
                self.pause_transcode_job_with(state, job, refusal::JobReason::PausedByOperator)
                    .await
            }
            _ => Err(state_conflict(&job)),
        }
    }

    async fn pause_transcode_job_with(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        reason: refusal::JobReason,
    ) -> AppResult<()> {
        super::served_taps::ServedTaps::process().drop_job(&job.id);
        let worker = job.worker_id.take();
        if let Some(worker) = &worker {
            self.stop_transcode_job_on(worker, &job.id);
            let fields = job.plan.video.as_ref().and_then(|video| video.fields);
            if fields.is_some_and(|fields| fields.film_rate_open())
                && !in_remux_stage(&job)
                && !job.ledger.pieces.is_empty()
            {
                state.late_reports.insert(
                    job.id.clone(),
                    LateReport {
                        worker_id: worker.clone(),
                        run: job.run,
                        until: self.transcode_queue().now() + LATE_REPORT_WAIT,
                    },
                );
            }
        }
        job.state = TranscodeJobState::Paused;
        job.reason = Some(reason.into());
        job.reason_facts.clear();
        let job_id = job.id.clone();
        self.store_transcode_job(state, job).await?;
        Self::transcode_worker_freed(state, worker.as_deref());
        state.marks.remove(&job_id);
        if let Some(run) = state.runs.get_mut(&job_id) {
            run.update_activity(|activity| {
                activity.runs_on = JobRunsOn::Scryer;
                activity.progress = JobRunProgress::default();
                activity.queue = Some(JobRunQueueSlot {
                    position: None,
                    waiting_for: reason.into(),
                    reason_facts: Vec::new(),
                });
            })
            .await;
        }
        if worker.is_some() {
            self.transcode_queue().ring();
        }
        Ok(())
    }

    /// The resume hook's work: a paused job goes back to the queue. A job
    /// whose cancel was asked for stays where it is for the cancel.
    pub(crate) async fn resume_transcode_job_now(&self, job_id: &str) -> AppResult<()> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        if self.resume_transcode_job_in(&mut state, job_id).await? {
            drop(state);
            queue.ring();
        }
        Ok(())
    }

    /// Put a paused job back in the queue; whether it went back. Refused while
    /// the host turned transcoding off, except for a cancel, which resumes a
    /// paused run to reach it and only stops.
    async fn resume_transcode_job_in(
        &self,
        state: &mut QueueState,
        job_id: &str,
    ) -> AppResult<bool> {
        if state
            .runs
            .get(job_id)
            .is_some_and(JobRunHandle::is_cancel_requested)
        {
            return Ok(false);
        }
        self.ensure_transcoding_allowed()?;
        let Some(mut job) = state.jobs.get(job_id).cloned() else {
            return Err(not_found(job_id));
        };
        if job.state != TranscodeJobState::Paused {
            return Ok(false);
        }
        job.state = TranscodeJobState::Queued;
        job.reason = None;
        // Resumed by hand: its source is tried now, whatever wait it had,
        // and its failed tries are counted from here.
        self.transcode_queue().try_source_now(&job);
        job.ledger.plan_delay = None;
        self.store_transcode_job(state, job).await?;
        Ok(true)
    }

    /// After a resume set the run running: show it queued until it starts.
    pub(crate) async fn transcode_job_resumed(&self, job_id: &str) {
        let queue = self.transcode_queue();
        let state = queue.state.lock().await;
        if state
            .jobs
            .get(job_id)
            .is_some_and(|job| job.state == TranscodeJobState::Queued)
        {
            self.set_transcode_run_status(&state, job_id, JobRunStatus::Queued)
                .await;
        }
    }

    /// Run the dispatcher until `stop`, with the watch that ends a job whose
    /// source file was replaced, moved or deleted.
    pub async fn run_transcode_dispatcher(&self, stop: CancellationToken) {
        // Comparisons live only in memory: the files an earlier run left go.
        self.sweep_transcode_comparisons().await;
        // Inspections live in this process's tasks: none survives a restart.
        self.end_stale_optical_navigation(None).await;
        // A start that waited for a scan goes on once its worker is back.
        self.restore_waiting_optical_starts().await;
        // A read an earlier write left queued or reading with no job.
        self.fail_optical_reads_without_job().await;
        // A disc read's files must still be where a ready import says, one
        // that just went back to its earlier read included.
        self.reconcile_ready_optical_imports().await;
        // A folder an ended import left when Scryer stopped before removing it.
        self.remove_ended_optical_folders().await;
        // No preview's pass outlives the process that started it.
        self.restore_optical_previews().await;
        // While the host turned transcoding off, nothing is dispatched. The
        // open jobs are read once and not changed, so Activity shows that they
        // wait and can cancel them.
        if self.transcoding_disabled_by_environment() {
            let queue = self.transcode_queue();
            let mut state = queue.state.lock().await;
            if let Err(error) = self.load_transcode_queue(&mut state).await {
                warn!(error = %error, "could not read the open transcode jobs");
            }
            return;
        }
        let watch = {
            let app = self.clone();
            let stop = stop.child_token();
            tokio::spawn(async move { app.run_transcode_source_watch(stop).await })
        };
        if let Err(error) = self.reconcile_ssh_workers().await {
            warn!(error = %error, "could not start the SSH hosts' transcode workers");
        }
        self.run_transcode_dispatch_loop(stop).await;
        self.transcode_queue().stop_optical_tasks().await;
        watch.abort();
        self.transcode_queue().stop_source_reads().await;
        self.stop_started_workers().await;
    }

    async fn run_transcode_dispatch_loop(&self, stop: CancellationToken) {
        let queue = self.transcode_queue();
        loop {
            let wait = match self.transcode_dispatch_pass().await {
                Ok(next) => next.map(|at| (at - Utc::now()).to_std().unwrap_or_default()),
                Err(error) => {
                    warn!(error = %error, "a transcode dispatch pass failed");
                    Some(RETRY_AFTER_ERROR)
                }
            };
            // Optical previews end at their deadline; the pass wakes for it.
            let preview_wait = self
                .end_lapsed_optical_previews(Utc::now())
                .await
                .map(|at| (at - Utc::now()).to_std().unwrap_or_default());
            let disc_wait = queue.next_disc_check(tokio::time::Instant::now());
            let wait = [wait, preview_wait, disc_wait].into_iter().flatten().min();
            let sleep = async {
                match wait {
                    Some(wait) => tokio::time::sleep(wait).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                () = queue.wake.notified() => {}
                () = sleep => {}
                () = stop.cancelled() => return,
            }
        }
    }

    /// One pass over the open jobs. Returns when the schedule next changes,
    /// when that matters to an open job.
    pub(crate) async fn transcode_dispatch_pass(&self) -> AppResult<Option<DateTime<Utc>>> {
        if self.transcoding_disabled_by_environment() {
            return Ok(None);
        }
        // The local worker runs while it is wanted, jobs queued or not.
        let local = self.local_worker_wanted().await?;
        let _ = self.sync_local_worker(local);
        // Read once, with the lock released, by the first round that would
        // start a job.
        let queue = self.transcode_queue();
        queue.note_due_disc_checks(tokio::time::Instant::now());
        let mut scratch = scratch_start::ScratchRead::Unread;
        let mut read_rounds = 0;
        loop {
            let (next, wanted, read_scratch) = self.transcode_dispatch_round(scratch).await?;
            let destinations = queue.take_destination_checks_wanted();
            let starts = queue.take_resume_wanted();
            if wanted.is_empty() && !read_scratch && destinations.is_empty() && starts.is_empty() {
                return Ok(next);
            }
            if read_scratch {
                scratch = self.read_scratch_for_starts().await;
            }
            // Each pair is read once, so the rounds end.
            for wanted in wanted {
                self.prepare_transcode_proof(wanted).await;
            }
            // Each job's destination is checked once before its first start.
            self.check_destinations_for_first_start(destinations).await;
            if !starts.is_empty() {
                read_rounds += 1;
                if read_rounds > 4 {
                    warn!("transcode starts kept changing while what they hold was read");
                    return Ok(next);
                }
            }
            for start in starts {
                self.prepare_transcode_resume(start).await;
            }
        }
    }

    /// Cancel the queued jobs of facets turned off for the instance, as a
    /// cancel by hand ends them, with the facet's reason. A job that already
    /// runs or waits for its join is left to finish.
    async fn cancel_transcode_jobs_of_disabled_facets(
        &self,
        state: &mut QueueState,
    ) -> AppResult<()> {
        let disabled = self.disabled_facets().await?;
        if disabled.is_empty() {
            return Ok(());
        }
        let frozen: Vec<TranscodeJob> = state
            .order
            .iter()
            .filter_map(|id| state.jobs.get(id))
            .filter(|job| {
                job.state == TranscodeJobState::Queued
                    && job
                        .facet
                        .as_ref()
                        .is_some_and(|facet| disabled.contains(facet))
            })
            .cloned()
            .collect();
        if frozen.is_empty() {
            return Ok(());
        }
        let ids: Vec<String> = frozen
            .iter()
            .map(|job| {
                info!(job_id = %job.id, "a queued transcode job's facet is turned off; it is cancelled");
                job.id.clone()
            })
            .collect();
        // Every frozen job ends in one write, then leaves the queue.
        self.end_transcode_jobs(
            state,
            &ids,
            TranscodeJobState::Cancelled,
            Some(refusal::FacetReason::Disabled.into()),
            "the transcode job was cancelled because its facet is turned off",
        )
        .await
    }

    /// One locked round of a pass, and the proofs its starts still need.
    async fn transcode_dispatch_round(
        &self,
        scratch: scratch_start::ScratchRead,
    ) -> AppResult<(Option<DateTime<Utc>>, Vec<ProofWanted>, bool)> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        // Read under the lock: a shutdown sets it before it takes the lock
        // to mark what runs here, so no start follows that marking.
        if queue.stopping.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok((None, Vec::new(), false));
        }
        self.load_transcode_queue(&mut state).await?;
        queue.prune_proofs(&state.jobs);
        queue.prune_destination_checks(&state.jobs);
        queue.prune_resume_plans(&state.jobs);
        // Only a queued job can belong to a facet turned off, as running
        // ones finish: the setting is read only while one waits.
        if state.order.len() > state.active.len() {
            self.cancel_transcode_jobs_of_disabled_facets(&mut state)
                .await?;
        }
        if state.order.is_empty() {
            return Ok((None, Vec::new(), false));
        }
        let schedules = self.transcode_worker_schedules().await?;
        let views = self.transcode_worker_views_for_dispatch().await?;
        queue.prune_refusals(&state.jobs, &views);
        let gone = |view: &TranscodeWorkerView| {
            view.worker.revoked_at.is_some() || view.status == WorkerStatus::Revoked
        };
        // What each worker's schedule allows now, read once for the pass.
        let allowances: HashMap<&str, TranscodeAllowance> = views
            .iter()
            .filter(|view| !gone(view))
            .map(|view| {
                let id = view.worker.id.as_str();
                (id, schedules.of(id).allowance)
            })
            .collect();
        let is_open = |worker: &str| {
            allowances
                .get(worker)
                .is_some_and(|allowance| allowance.allowed)
        };
        let paused = schedules.paused();
        // With no worker, jobs wait on the instance schedule.
        let instance = allowances.is_empty().then(|| schedules.instance());
        let any_open = allowances
            .values()
            .chain(&instance)
            .any(|allowance| allowance.allowed);
        let mut changes_at = allowances
            .values()
            .chain(&instance)
            .filter_map(|allowance| allowance.changes_at)
            .min();
        let holding_elsewhere = state.holding_elsewhere.clone();
        let trialing = queue.trialing();
        let mut inputs = PassInputs {
            version: state.version,
            paused,
            any_open,
            workers: views
                .iter()
                .map(|view| WorkerInputs {
                    id: view.worker.id.clone(),
                    eligible: worker_eligible(view) && !queue.refuses_work(&view.worker.id),
                    connected: view.connected,
                    gone: gone(view),
                    open: is_open(&view.worker.id),
                    check_in: view.worker.check_in.clone(),
                    depths: queue.encoder_depths(&view.worker.id),
                })
                .collect(),
            holding_elsewhere,
            trialing,
            disc_reports: queue.disc_reports.load(std::sync::atomic::Ordering::SeqCst),
        };
        if state.last_pass.as_ref() == Some(&inputs) {
            return Ok((changes_at, Vec::new(), false));
        }
        // This pass finds the reads that wait for their disc again.
        queue.disc_waits().clear();
        let mut wanted = Vec::new();
        // Whether a start needs the scratch's free space read, and whether
        // one waits for room there.
        let (mut read_scratch, mut short_of_scratch) = (false, false);
        // A job that waits for a time or for its worker: the next round
        // decides again even when nothing else changed.
        let mut waits_for_time = false;
        let views_by_id: HashMap<&str, &TranscodeWorkerView> = views
            .iter()
            .map(|view| (view.worker.id.as_str(), view))
            .collect();

        let eligible: Vec<&TranscodeWorkerView> = views
            .iter()
            .zip(&inputs.workers)
            .filter(|(view, worker)| worker.eligible && !inputs.trialing.contains(&view.worker.id))
            .map(|(view, _)| view)
            .collect();
        let depths_by_id: HashMap<String, Arc<plan::EncoderDepths>> = inputs
            .workers
            .iter()
            .filter_map(|worker| Some((worker.id.clone(), worker.depths.clone()?)))
            .collect();
        let mut capable_by_key: HashMap<plan::CapabilityKey, Capable> = HashMap::new();

        // Running and paused jobs first: they decide which workers are busy.
        let mut active: Vec<String> = state.active.iter().cloned().collect();
        active.sort_unstable();
        // Workers Scryer started again with new settings: their runs ended
        // by Scryer's hand.
        let restarted = queue.started.take_restarted();
        for job_id in active {
            let Some(job) = state.jobs.get(&job_id).cloned() else {
                continue;
            };
            match job.state {
                // Its worker is done with it: its files are being placed.
                TranscodeJobState::Running if state.places_read(&job.id) => {}
                TranscodeJobState::Running => {
                    let worker = job.worker_id.as_deref().and_then(|id| views_by_id.get(id));
                    // A worker Scryer stopped or started again is not in
                    // the views or was restarted: its run goes back with no
                    // loss counted.
                    let gone = worker.is_none_or(|view| {
                        view.worker.revoked_at.is_some()
                            || view.status == WorkerStatus::Revoked
                            || restarted.contains(&view.worker.id)
                    });
                    if gone && job.optical.is_some() {
                        info!(job_id = %job.id, "an optical read's worker was removed, revoked, stopped or started again; it goes back to the queue");
                        self.requeue_optical_read(&mut state, &job.id, true).await?;
                    } else if gone {
                        info!(job_id = %job.id, "a transcode job's worker was removed, revoked, stopped or started again; it goes back to the queue");
                        self.requeue_transcode_job(&mut state, &job.id, true)
                            .await?;
                    } else if job.optical.is_none()
                        && worker.is_some_and(|view| !is_open(&view.worker.id))
                    {
                        // A disc read holds its drive and is not paused by
                        // the transcode schedule.
                        let reason = if paused {
                            refusal::JobReason::PausedByPauseSwitch
                        } else {
                            refusal::JobReason::PausedBySchedule
                        };
                        // Another worker may be in its window: the round the
                        // stop rings for decides whether it takes the job.
                        waits_for_time |= any_open;
                        self.pause_transcode_job_with(&mut state, job, reason)
                            .await?;
                        self.set_transcode_run_status(&state, &job_id, JobRunStatus::Paused)
                            .await;
                    } else if let Some(view) = worker.filter(|view| !view.connected) {
                        // Away: the job waits for its worker for a bounded
                        // time, then goes to another.
                        let away = queue.note_worker_away(&job, &view.worker.id);
                        if away >= queue.worker_away_limit() && job.optical.is_some() {
                            info!(job_id = %job.id, worker_id = %view.worker.id, "an optical read's worker stayed away too long; it goes back to the queue");
                            queue.clear_worker_away(&job.id);
                            self.requeue_optical_read(&mut state, &job.id, true).await?;
                        } else if away >= queue.worker_away_limit() && pinned_worker(&job).is_some()
                        {
                            // No other worker can take it, so waiting costs
                            // it no run.
                            info!(job_id = %job.id, worker_id = %view.worker.id, "the worker that holds a title's disc stayed away; the title waits for it in the queue");
                            queue.clear_worker_away(&job.id);
                            self.requeue_transcode_job(&mut state, &job.id, true)
                                .await?;
                        } else if away >= queue.worker_away_limit() {
                            info!(job_id = %job.id, worker_id = %view.worker.id, "a transcode job's worker stayed away too long; it goes back to the queue");
                            queue.clear_worker_away(&job.id);
                            self.requeue_lost_run(
                                &mut state,
                                &job.id,
                                true,
                                run_losses::worker_away_reason(away),
                            )
                            .await?;
                        } else {
                            let slot = Some(JobRunQueueSlot {
                                position: None,
                                waiting_for: refusal::JobReason::WaitingForWorkerReturn.into(),
                                reason_facts: job.reason_facts.clone(),
                            });
                            self.set_transcode_run_slot(&mut state, &job_id, slot).await;
                            self.recheck_dispatch_later(&job_id);
                            waits_for_time = true;
                        }
                    } else {
                        queue.clear_worker_away(&job_id);
                        self.set_transcode_run_slot(&mut state, &job_id, None).await;
                    }
                }
                TranscodeJobState::Paused if any_open && held_by_allowance(&job) => {
                    // Held until a worker that can run it is in its window.
                    let pinned = pinned_worker(&job);
                    let pinned_capable = pinned
                        .map(|worker_id| pinned_capable(&job, worker_id, &eligible, &depths_by_id));
                    let capable = match &pinned_capable {
                        Some(capable) => capable,
                        None => capable_by_key
                            .entry(plan::CapabilityKey::of(&job.plan))
                            .or_insert_with(|| capable_workers(&job, &eligible, &depths_by_id)),
                    };
                    if capable.all_closed(state.cannot_on.get(&job_id), pinned, is_open) {
                        continue;
                    }
                    let mut job = job;
                    job.state = TranscodeJobState::Queued;
                    job.reason = None;
                    self.store_transcode_job(&mut state, job).await?;
                    self.set_transcode_run_status(&state, &job_id, JobRunStatus::Queued)
                        .await;
                }
                _ => {}
            }
        }

        let mut busy: HashMap<String, HashSet<String>> = HashMap::new();
        for job in state.active.iter().filter_map(|id| state.jobs.get(id)) {
            if job.state == TranscodeJobState::Running
                && let Some(worker) = &job.worker_id
            {
                busy.entry(worker.clone())
                    .or_default()
                    .insert(job_resource(job).to_owned());
            }
        }
        // The provisional plans to renew: the sources are read beside the
        // dispatcher, once the round is over.
        let holds = queue.source_holds();
        let being_read = queue.sources_being_read();
        let worker_idle = eligible.iter().any(|view| {
            let worker = &view.worker.id;
            !busy.get(worker).is_some_and(|held| held.contains(ENCODER))
                && !state.held_elsewhere(worker, ENCODER)
        });
        let free_readers = queue.free_source_readers();
        let mut reads = source_reads::WantedReads::default();
        let mut waiting_before = false;
        let mut index = 0;
        while index < state.order.len() {
            let job_id = state.order[index].clone();
            index += 1;
            let Some(job) = state.jobs.get(&job_id) else {
                continue;
            };
            if job.state != TranscodeJobState::Queued {
                continue;
            }
            // A disc read runs only on its drive's worker, outside the
            // transcode schedule.
            if let Some(read) = &job.optical {
                // After a failed attempt the next one waits its time.
                if let Some(at) = read.retry_at.filter(|at| *at > queue.now()) {
                    waits_for_time = true;
                    changes_at = Some(changes_at.map_or(at, |next| next.min(at)));
                    let waiting_for = refusal::JobReason::WaitingToReadAgain;
                    self.note_transcode_waiting(&mut state, &job_id, waiting_for)
                        .await;
                    continue;
                }
                self.dispatch_optical_read(&mut state, &job_id, &views_by_id, &mut busy)
                    .await?;
                continue;
            }
            if !any_open {
                let waiting_for = if paused {
                    refusal::JobReason::WaitingForPauseSwitch
                } else {
                    refusal::JobReason::WaitingForSchedule
                };
                self.note_transcode_waiting(&mut state, &job_id, waiting_for)
                    .await;
                continue;
            }
            // After a lost run the next one waits its time; the jobs behind
            // it go on.
            if queue
                .lost_run_retry_at(job)
                .is_some_and(|retry_at| retry_at > Utc::now())
            {
                waits_for_time = true;
                self.note_transcode_waiting(
                    &mut state,
                    &job_id,
                    refusal::JobReason::WaitingAfterLostRun,
                )
                .await;
                self.recheck_dispatch_later(&job_id);
                continue;
            }
            // The worker of a run that was stopped has still to say what the
            // run made of its film: started before that, the next run could
            // not go on from its pieces. The jobs behind it go on.
            if let Some(at) = state
                .late_reports
                .get(&job_id)
                .filter(|late| {
                    views_by_id
                        .get(late.worker_id.as_str())
                        .is_some_and(|view| view.connected)
                })
                .map(|late| late.until)
                .filter(|at| *at > queue.now())
            {
                waits_for_time = true;
                changes_at = Some(changes_at.map_or(at, |next| next.min(at)));
                let waiting_for = refusal::JobReason::WaitingForFreeWorker;
                self.note_transcode_waiting(&mut state, &job_id, waiting_for)
                    .await;
                continue;
            }
            // A job whose source could not be read waits its time, and any
            // job whose library root is away waits for the root; the jobs
            // behind it go on.
            let provisional = source_analysis::plan_is_provisional(job);
            if let Some(waiting_for) = holds.reason_for(job) {
                waits_for_time = true;
                self.note_transcode_waiting(&mut state, &job_id, waiting_for.reason())
                    .await;
                continue;
            }
            let pinned = pinned_worker(job);
            if let Some(worker_id) = pinned {
                // What its worker reports from here on decides again.
                queue.disc_waits().insert(worker_id.to_owned());
                match self.disc_copy_offer(&views_by_id, worker_id) {
                    DiscCopyOffer::Offered => {}
                    DiscCopyOffer::NotNow => {
                        // The jobs behind it go on.
                        self.note_transcode_waiting(
                            &mut state,
                            &job_id,
                            refusal::JobReason::WaitingForDiscCopyWorker,
                        )
                        .await;
                        continue;
                    }
                    DiscCopyOffer::Never => {
                        self.end_transcode_job(
                            &mut state,
                            &job_id,
                            TranscodeJobState::Failed,
                            Some(refusal::JobReason::DiscCopyGone.into()),
                            Vec::new(),
                            None,
                            "the worker that holds the title's disc was revoked or removed",
                        )
                        .await?;
                        // It left the order, and the job behind it moved up.
                        index = index_after(&state.order, index, &job_id);
                        continue;
                    }
                }
            }
            if let Some(view) = pinned
                .and_then(|worker_id| views_by_id.get(worker_id))
                .filter(|_| {
                    job.disc
                        .as_ref()
                        .is_some_and(super::disc::DiscRemux::is_worker_title)
                })
            {
                match self.worker_title_start(&state, job, view) {
                    worker_title::TitleStart::Ready => {}
                    worker_title::TitleStart::CopyToScryer => {
                        info!(job_id = %job_id, worker_id = %view.worker.id, "the worker that holds a title's disc cannot make and encode the title itself; it copies the title to Scryer for any worker to encode");
                        let mut job = job.clone();
                        if let Some(disc) = job.disc.as_mut() {
                            disc.stage = DiscStage::Remux;
                        }
                        self.store_transcode_job(&mut state, job).await?;
                        // The job is looked at again as the copy it now is.
                        index -= 1;
                        continue;
                    }
                    worker_title::TitleStart::Waits { reason, until } => {
                        waits_for_time = true;
                        match until {
                            Some(at) => {
                                changes_at = Some(changes_at.map_or(at, |next| next.min(at)));
                            }
                            None => self.recheck_dispatch_later(&job_id),
                        }
                        self.note_transcode_waiting(&mut state, &job_id, reason)
                            .await;
                        continue;
                    }
                }
            }
            let pinned_capable =
                pinned.map(|worker_id| pinned_capable(job, worker_id, &eligible, &depths_by_id));
            let capable = match &pinned_capable {
                Some(capable) => capable,
                None => capable_by_key
                    .entry(plan::CapabilityKey::of(&job.plan))
                    .or_insert_with(|| capable_workers(job, &eligible, &depths_by_id)),
            };
            let failed_on = state.failed_on.get(&job_id);
            let cannot_on = state.cannot_on.get(&job_id);
            let resource = job_resource(job).to_owned();
            let free = || {
                capable
                    .workers
                    .iter()
                    .filter(|(worker, _)| {
                        !busy
                            .get(worker)
                            .is_some_and(|held| held.contains(&resource))
                            && !state.held_elsewhere(worker, &resource)
                    })
                    .filter(|(worker, _)| cannot_on.is_none_or(|on| !on.contains(worker)))
                    .filter(|(worker, _)| is_open(worker))
                    .filter(|(worker, _)| pin_allows(pinned, worker))
                    .map(|(worker, encoder)| (worker.as_str(), *encoder))
            };
            // A job whose pass failed on a worker goes to another one when
            // one is free, and back to the same one otherwise.
            let chosen = choose_worker(
                free().filter(|(worker, _)| failed_on.is_none_or(|on| !on.contains(*worker))),
                &state.idle_since,
            )
            .or_else(|| choose_worker(free(), &state.idle_since));
            if provisional {
                // Its worker is chosen by what an outdated analysis says, so
                // the plan is renewed first. A free worker is kept for each
                // of the few jobs read at once.
                waits_for_time = true;
                let reading = being_read.contains(&job_id);
                if !reading && free_readers == 0 {
                    // Every reader hangs in a read; the first to end rings.
                    self.note_transcode_waiting(
                        &mut state,
                        &job_id,
                        refusal::PlanWait::ForSource.reason(),
                    )
                    .await;
                    waiting_before = true;
                    continue;
                }
                if let Some((worker_id, _)) = chosen
                    && (reading || reads.kept_workers < free_readers)
                {
                    busy.entry(worker_id.to_string())
                        .or_default()
                        .insert(resource);
                    reads.kept_workers += 1;
                    if !reading {
                        reads.first.push(job_id.clone());
                    }
                    waiting_before = true;
                    continue;
                }
                if reading {
                    // Decided once its source is read.
                } else if !capable.workers.is_empty() {
                    if reads.next.len() < source_reads::MAX_NAMED_READS {
                        reads.next.push(job_id.clone());
                    }
                } else if worker_idle && reads.unplaceable.is_none() {
                    // No worker meets the outdated plan's needs; the renewed
                    // one may have others.
                    reads.unplaceable = Some(job_id.clone());
                }
            } else if let Some((worker_id, encoder)) = chosen {
                let worker_id = worker_id.to_string();
                let view = views_by_id[worker_id.as_str()];
                let job = job.clone();
                // Every read a start waits for is asked for in the same round
                // and taken together with the lock released, so a start does
                // not wait one pass per read.
                let mut pending = false;
                if needs_proof(&queue, &job, &worker_id) {
                    wanted.push(ProofWanted {
                        job_id: job.id.clone(),
                        worker_id: worker_id.clone(),
                        source_path: job.source_path.clone(),
                    });
                    pending = true;
                }
                // A job that never ran has its destination checked once
                // more, with the lock released, before anything is encoded.
                match queue.destination_at_first_start(&job) {
                    destination_start::AtFirstStart::Checked => {}
                    destination_start::AtFirstStart::Unchecked => pending = true,
                    destination_start::AtFirstStart::Taken(taken) => {
                        self.end_transcode_job(
                            &mut state,
                            &job.id,
                            TranscodeJobState::Failed,
                            Some(taken.code.into()),
                            taken.facts,
                            None,
                            taken.message,
                        )
                        .await?;
                        index = index_after(&state.order, index, &job_id);
                        continue;
                    }
                }
                match self.start_scratch_room(&job, scratch) {
                    scratch_start::StartRoom::Fits => {}
                    scratch_start::StartRoom::Read => {
                        // The space is read with the lock released.
                        read_scratch = true;
                        pending = true;
                    }
                    // Decided once the other reads are in.
                    scratch_start::StartRoom::Short { .. } if pending => {}
                    scratch_start::StartRoom::Short {
                        available,
                        required,
                    } => {
                        // The worker stays free for a job behind it that fits.
                        short_of_scratch = true;
                        self.note_transcode_waiting(
                            &mut state,
                            &job_id,
                            refusal::JobReason::WaitingForScratchSpace,
                        )
                        .await;
                        self.hold_start_for_scratch(&mut state, job, available, required)
                            .await?;
                        waiting_before = true;
                        continue;
                    }
                }
                if pending {
                    // The job stays queued for this round and the worker is
                    // kept for it.
                    busy.entry(worker_id).or_default().insert(resource);
                    continue;
                }
                // A start whose held pieces must be read first keeps the
                // worker for it, like a proof.
                self.start_transcode_job_on(&mut state, job, view, encoder)
                    .await?;
                busy.entry(worker_id).or_default().insert(resource);
                continue;
            }
            // Its workers' windows open later; the jobs behind it that other
            // workers can run go on.
            if capable.all_closed(cannot_on, pinned, is_open) {
                self.note_transcode_waiting(
                    &mut state,
                    &job_id,
                    refusal::JobReason::WaitingForSchedule,
                )
                .await;
                continue;
            }
            let waiting_for = if eligible.is_empty() {
                refusal::JobReason::WaitingForWorker
            } else if pinned
                .is_some_and(|worker_id| !eligible.iter().any(|view| view.worker.id == worker_id))
            {
                refusal::JobReason::WaitingForDiscCopyWorker
            } else if capable.lacks_only_fix_level {
                refusal::JobReason::WaitingForFfmpegFix
            } else if capable.lacks_only_fields {
                refusal::JobReason::WaitingForNewerWorker
            } else if capable.lacks_only_depth {
                refusal::JobReason::WaitingForTenBitEncoder
            } else if capable.lacks_only_dolby_vision {
                refusal::JobReason::WaitingForDolbyVisionEncoder
            } else if capable.workers.is_empty() {
                refusal::JobReason::WaitingForCapableWorker
            } else if waiting_before {
                refusal::JobReason::WaitingInQueue
            } else {
                refusal::JobReason::WaitingForFreeWorker
            };
            waiting_before = true;
            self.note_transcode_waiting(&mut state, &job_id, waiting_for)
                .await;
        }
        // The jobs no worker can run are read one after the other while no
        // other job wants a reader, and one a recheck otherwise.
        reads.contended = reads.kept_workers > 0 || !reads.next.is_empty();
        if reads.contended
            && !queue.may_read_unplaceable()
            && let Some(job_id) = reads.unplaceable.take()
        {
            self.recheck_dispatch_later(&job_id);
        }
        self.read_transcode_sources(reads);
        inputs.version = state.version;
        // A round that left a start for its proof, the space read, its
        // destination check or what its resume holds decides again once they
        // are taken, and one with a start short of scratch at the next ring,
        // as the space it waits for is not among the inputs.
        state.last_pass = (wanted.is_empty()
            && !read_scratch
            && !short_of_scratch
            && !waits_for_time
            && !queue.destination_checks_wanted()
            && queue
                .resume_wanted
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .is_empty())
        .then_some(inputs);
        Ok((changes_at, wanted, read_scratch))
    }

    /// Hold every proof read at `gate` from now on.
    #[cfg(test)]
    pub(crate) fn hold_transcode_proofs(&self, gate: Arc<ProofGate>) {
        *self
            .transcode_queue()
            .proof_gate
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(gate);
    }

    /// The open job ids in queue order, as the queue holds them.
    #[cfg(test)]
    pub(crate) async fn transcode_queue_order(&self) -> Vec<String> {
        self.transcode_queue().state.lock().await.order.clone()
    }

    /// Hold every operator control of a job at `gate` from now on, before it
    /// takes the queue lock.
    #[cfg(test)]
    pub(crate) fn hold_transcode_job_controls(&self, gate: Arc<ProofGate>) {
        *self
            .transcode_queue()
            .control_gate
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(gate);
    }

    #[cfg(test)]
    async fn pass_transcode_control_gate(&self) {
        let gate = self
            .transcode_queue()
            .control_gate
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone();
        if let Some(gate) = gate {
            gate.entered.add_permits(1);
            if let Ok(permit) = gate.release.acquire().await {
                permit.forget();
            }
        }
    }

    /// Wait at the gate a test holds placements with, if there is one.
    #[cfg(test)]
    async fn pass_placement_gate(&self) {
        let gate = self
            .transcode_queue()
            .placement_gate
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone();
        if let Some(gate) = gate {
            gate.entered.add_permits(1);
            if let Ok(permit) = gate.release.acquire().await {
                permit.forget();
            }
        }
    }

    /// Hold every placement at `gate` from now on, once it has begun.
    #[cfg(test)]
    pub(crate) fn hold_transcode_placements(&self, gate: Arc<ProofGate>) {
        *self
            .transcode_queue()
            .placement_gate
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(gate);
    }

    /// Take the mapped-source choice for a job on a worker, with the queue
    /// lock released. Concurrent callers for the same pair share one read;
    /// the result waits in [`TranscodeQueue::proofs`] for the job's start.
    async fn prepare_transcode_proof(&self, wanted: ProofWanted) {
        let queue = self.transcode_queue();
        let key = (wanted.job_id.clone(), wanted.worker_id.clone());
        let cell = queue.proof_cell(&key);
        #[cfg(test)]
        let gate = queue
            .proof_gate
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone();
        cell.get_or_init(|| async {
            let ProofWanted {
                job_id,
                worker_id,
                source_path,
                ..
            } = wanted;
            let mappings = match self
                .transcode_storage_mappings_for(&executor_ref(&worker_id))
                .await
            {
                Ok(mappings) => mappings,
                Err(error) => {
                    warn!(job_id = %job_id, worker_id = %worker_id, error = %error, "could not read a transcode worker's storage mappings");
                    Vec::new()
                }
            };
            let source_path = crate::stored_paths::stored_path_to_path_buf(&source_path);
            let source = source_path.to_string_lossy();
            let proof = async {
                #[cfg(test)]
                if let Some(gate) = gate {
                    gate.entered.add_permits(1);
                    if let Ok(permit) = gate.release.acquire().await {
                        permit.forget();
                    }
                }
                storage_mappings::mapped_source(&mappings, &source, None).await
            };
            match storage_mappings::within_proof_limit(proof).await {
                Ok(mapped) => TranscodeMappedChoice {
                    worker_id,
                    source: Some(KeptMappedSource::from_mapped(&mapped)),
                    unavailable: None,
                },
                Err(why) => {
                    debug!(job_id = %job_id, worker_id = %worker_id, reason = why.code(), "a transcode pass reads its source over the link");
                    TranscodeMappedChoice {
                        worker_id,
                        source: None,
                        unavailable: Some(why.reason().into()),
                    }
                }
            }
        })
        .await;
    }

    /// Give a queued job to a worker and start its first run there.
    async fn start_transcode_job_on(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        view: &TranscodeWorkerView,
        encoder: Option<PlannedEncoder>,
    ) -> AppResult<()> {
        job.state = TranscodeJobState::Running;
        job.worker_id = Some(view.worker.id.clone());
        job.executor = TranscodeExecutorKind::of(&view.worker.id);
        job.run += 1;
        self.tidy_scratch(Tidy::EarlierParts {
            job_id: job.id.clone(),
            run: job.run,
        });
        job.reason = None;
        job.reason_facts.clear();
        job.started_at.get_or_insert_with(Utc::now);
        plan::note_encoder(&mut job.plan, encoder, view.worker.check_in.as_ref());
        let mut pass = worker_pass(&job, encoder);
        give_threads(
            &mut pass,
            &mut job,
            view.worker.cpu_threads,
            view.worker.check_in.as_ref(),
        );
        if let Err(wanted) = resume::start_run(
            &self.transcode_queue(),
            self.transcode_scratch(),
            &mut job,
            &mut pass,
            view.worker
                .check_in
                .as_ref()
                .map(|check_in| &check_in.ffmpeg),
        )
        .await
        {
            self.transcode_queue().want_resume(*wanted);
            return Ok(());
        }
        let mapped = self.transcode_mapped_source(&mut job, &view.worker.id);
        let source_read = offered_source_read(&job);
        let start = TranscodeStart {
            job_id: job.id.clone(),
            run: job.run,
            source: transcode_source(&job),
            pass,
            mapped,
        };
        let job_id = job.id.clone();
        let started = worker_title::started_progress(&job);
        let record = transcode_run_record(
            &job,
            RecordWorker {
                id: view.worker.id.clone(),
                name: view.worker.name.clone(),
            },
            &start.pass,
            view.worker.check_in.as_ref(),
        );
        // The first start makes the job a run, which it stays until it ends:
        // a job that went back to the queue keeps the run it has. The run's
        // id is chosen here and stored with the job, and the run is
        // registered only once that write has landed, so a start that did
        // not happen leaves no run behind.
        let was_waiting = !state.runs.contains_key(&job_id);
        let first_run = was_waiting.then(|| scryer_domain::Id::new().0);
        if let Some(run_id) = &first_run {
            job.job_run_id = Some(run_id.clone());
        }
        let registration = first_run
            .as_ref()
            .map(|run_id| self.transcode_run_registration(&job).run_id(run_id.clone()));
        self.store_transcode_job_with_record(state, job, Some(&record))
            .await?;
        self.transcode_queue().waiting_for().remove(&job_id);
        if let Some(registration) = registration {
            match self.register_job_runs(vec![registration]).await {
                Ok(mut handles) => {
                    if let Some(run) = handles.pop() {
                        state.runs.insert(job_id.clone(), run);
                    }
                }
                Err(error) => {
                    // The job runs; only its activity is missing.
                    warn!(job_id = %job_id, error = %error, "could not register a transcode job's run");
                }
            }
        }
        state.late_reports.remove(&job_id);
        // The store said the waiting jobs changed as the job left them.
        state.idle_since.remove(&view.worker.id);
        state.marks.remove(&job_id);
        if !was_waiting {
            self.set_transcode_run_status(state, &job_id, JobRunStatus::Running)
                .await;
        }
        if let Some(run) = state.runs.get_mut(&job_id) {
            let name = view.worker.name.clone();
            let local = local_ffmpeg::is_local(&view.worker.id);
            run.update_activity(|activity| {
                activity.runs_on = if local {
                    JobRunsOn::Scryer
                } else {
                    JobRunsOn::Worker(name.clone())
                };
                activity.source_read = source_read.clone();
                activity.queue = None;
                activity.progress = started.clone();
            })
            .await;
        }
        info!(job_id = %job_id, worker_id = %view.worker.id, run = start.run, "gave a transcode job to a worker");
        if !self
            .services
            .config
            .transcode_worker_connections
            .start_transcode_job(&view.worker.id, &start)
        {
            // The worker is given the job when it next opens its control
            // stream; until then the job waits for it.
            debug!(job_id = %job_id, worker_id = %view.worker.id, "no control stream took a transcode job");
        }
        Ok(())
    }

    /// Keep what a worker reported running for `run` beside the record of
    /// that run: its arguments and its ffmpeg. One write, kept only while
    /// the job is still on that run.
    async fn record_transcode_reported(
        &self,
        job_id: &str,
        run: u32,
        reported: crate::transcoding::record::ReportedRun,
    ) {
        let report = crate::transcoding::record::RunReport { run, reported };
        match self
            .services
            .config
            .transcode_jobs
            .set_record_report(job_id, &report)
            .await
        {
            Ok(true) => {}
            Ok(false) => {
                debug!(
                    job_id,
                    run, "a later transcode run superseded what this run reported"
                );
            }
            Err(error) => {
                warn!(job_id, run, error = %error, "could not write what a transcode worker ran");
            }
        }
    }

    /// The pass a worker runs for a job, from its stored check-in, with the
    /// executor's thread setting and the check-in it is given by.
    async fn transcode_pass_for(
        &self,
        worker_id: &str,
        job: &TranscodeJob,
    ) -> AppResult<Option<(TranscodePass, ExecutorThreads, WorkerCheckIn, RecordWorker)>> {
        let Some(worker) = self
            .services
            .config
            .transcode_workers
            .get(worker_id)
            .await?
        else {
            return Ok(None);
        };
        let threads = worker.cpu_threads;
        let named = RecordWorker {
            id: worker.id,
            name: worker.name,
        };
        Ok(worker.check_in.and_then(|check_in| {
            let depths = self
                .transcode_queue()
                .encoder_depths(worker_id)
                .unwrap_or_default();
            worker_title::job_encoder(job, &check_in, Some(depths.as_ref()))
                .map(|encoder| worker_pass_on(job, encoder, &check_in))
                .filter(|pass| pass.read_by(&check_in))
                .map(|pass| (pass, threads, check_in, named))
        }))
    }

    /// Start the job's next run on the worker it is given to. A worker that
    /// can no longer run it gives it back to the queue.
    async fn next_transcode_run(
        &self,
        state: &mut QueueState,
        worker_id: &str,
        job_id: &str,
    ) -> AppResult<TranscodeRunAnswer> {
        let Some(mut job) = state.jobs.get(job_id).cloned() else {
            return Ok(TranscodeRunAnswer::Drop {
                job_id: job_id.to_string(),
            });
        };
        if job.optical.is_some() {
            return self.next_optical_read_run(state, worker_id, job_id).await;
        }
        let Some((mut pass, threads, check_in, named)) =
            self.transcode_pass_for(worker_id, &job).await?
        else {
            info!(
                job_id,
                worker_id,
                "a transcode worker can no longer run its job; it goes back to the queue"
            );
            self.requeue_transcode_job(state, job_id, false).await?;
            return Ok(TranscodeRunAnswer::Drop {
                job_id: job_id.to_string(),
            });
        };
        job.run += 1;
        let run = job.run;
        self.tidy_scratch(Tidy::EarlierParts {
            job_id: job.id.clone(),
            run,
        });
        // The run's choices follow the executor's check-in as it is now.
        plan::note_encoder(
            &mut job.plan,
            pass.video.as_ref().map(|video| video.encoder),
            Some(&check_in),
        );
        give_threads(&mut pass, &mut job, threads, Some(&check_in));
        if resume::start_run(
            &self.transcode_queue(),
            self.transcode_scratch(),
            &mut job,
            &mut pass,
            Some(&check_in.ffmpeg),
        )
        .await
        .is_err()
        {
            info!(
                job_id,
                worker_id,
                "a transcode job changed while its next start was read; it goes back to the queue"
            );
            self.requeue_transcode_job(state, job_id, false).await?;
            return Ok(TranscodeRunAnswer::Drop {
                job_id: job_id.to_string(),
            });
        }
        let mapped = self.transcode_mapped_source(&mut job, worker_id);
        let source = transcode_source(&job);
        let record = transcode_run_record(&job, named, &pass, Some(&check_in));
        self.store_transcode_job_with_record(state, job, Some(&record))
            .await?;
        state.marks.remove(job_id);
        Ok(TranscodeRunAnswer::Start {
            job_id: job_id.to_string(),
            run,
            pass,
            mapped,
            source,
        })
    }

    /// The mapped source for the job on `worker_id`. It is taken once per
    /// job and worker, with the queue lock released
    /// ([`Self::prepare_transcode_proof`]), and kept on the job, so a later run
    /// reuses it without reading the source again; a job with no mapping
    /// keeps the code of why. Nothing here reads the source: a start with no
    /// choice taken reads over the link and keeps nothing, so a later start
    /// takes the proof.
    fn transcode_mapped_source(
        &self,
        job: &mut TranscodeJob,
        worker_id: &str,
    ) -> Option<MappedSource> {
        // Scryer's own worker reads the source over its link, as it has no
        // storage mappings, and a disc's clips are read only through Scryer.
        if local_ffmpeg::is_local(worker_id) || job.disc.is_some() {
            return None;
        }
        if let Some(choice) = job
            .ledger
            .mapped
            .as_ref()
            .filter(|choice| choice.worker_id == worker_id)
        {
            return choice.source.as_ref().and_then(KeptMappedSource::to_mapped);
        }
        let queue = self.transcode_queue();
        let Some(choice) = queue.take_proof(&(job.id.clone(), worker_id.to_string())) else {
            debug!(job_id = %job.id, worker_id, "a transcode start had no proof taken; it reads over the link");
            return None;
        };
        let mapped = choice.source.as_ref().and_then(KeptMappedSource::to_mapped);
        job.ledger.mapped = Some(choice);
        mapped
    }

    /// All jobs held when the control stream opens. Each run is
    /// settled at its next status.
    pub async fn transcode_assignment_for_worker(
        &self,
        worker_id: &str,
    ) -> AppResult<Vec<TranscodeAssignment>> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        state.holding_elsewhere.remove(worker_id);
        // What the last stream still had to say does not come.
        state
            .refusal_notices_due
            .retain(|_, worker| worker != worker_id);
        let mut assignment: Vec<TranscodeAssignment> = state
            .jobs_of_worker(worker_id)
            .map(|job| TranscodeAssignment {
                job_id: job.id.clone(),
                run: job.run,
                source: transcode_source(job),
                drive_read: job.optical.is_some(),
                // One whose files had all come is finished, not given.
                drive: job
                    .optical
                    .as_ref()
                    .filter(|read| read.placement.is_none())
                    .and_then(|read| {
                        job.optical_start(self.optical_drive_generation(worker_id, &read.drive_id)?)
                    }),
            })
            .collect();
        drop(state);
        queue.ring();
        if assignment.iter().any(|given| given.drive.is_some()) {
            let language = self.optical_menu_language().await;
            for start in assignment
                .iter_mut()
                .filter_map(|given| given.drive.as_mut())
            {
                start.menu_language = language;
            }
        }
        Ok(assignment)
    }

    /// Follow a refusal until its resource becomes free, independently of
    /// reconnect settlement. Other live jobs keep their leases.
    pub async fn transcode_worker_still_held(
        &self,
        worker_id: &str,
        running: &[(&str, Option<u32>)],
        encoder_idle: bool,
    ) -> bool {
        let preview_held = self.optical_preview_still_held(worker_id, running).await;
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let reported = running.iter().copied().collect();
        if state.release_absent_holds(worker_id, &reported, encoder_idle) {
            queue.ring();
        }
        preview_held || state.holding_elsewhere.contains_key(worker_id)
    }

    /// Reconcile only the runs held when the control stream opened. A pass
    /// sent meanwhile may be newer than the worker's first status.
    pub async fn transcode_worker_status(
        &self,
        worker_id: &str,
        expected: &HashMap<String, u32>,
        running: &[(&str, Option<u32>)],
        encoder_idle: bool,
    ) -> AppResult<Vec<TranscodeRunAnswer>> {
        let reported: HashMap<_, _> = running.iter().copied().collect();
        let queue = self.transcode_queue();
        let mut answers = Vec::new();
        let mut restart = Vec::new();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        if state.release_absent_holds(worker_id, &reported, encoder_idle) {
            queue.ring();
        }
        for &(id, _) in running {
            if state.running_job(worker_id, id).is_none() {
                answers.push(TranscodeRunAnswer::Drop {
                    job_id: id.to_owned(),
                });
            }
        }
        for (id, &run) in expected {
            let Some(job) = state
                .running_job(worker_id, id)
                .filter(|job| job.run == run)
            else {
                continue;
            };
            if reported.get(id.as_str()) == Some(&Some(run)) {
                answers.push(TranscodeRunAnswer::Continue {
                    job_id: id.clone(),
                    run,
                    title_build: worker_title::builds_title(job),
                });
            } else {
                let proof = needs_proof(&queue, job, worker_id).then(|| ProofWanted {
                    job_id: id.clone(),
                    worker_id: worker_id.to_string(),
                    source_path: job.source_path.clone(),
                });
                restart.push((id, run, proof));
            }
        }
        drop(state);
        for answer in &answers {
            if let TranscodeRunAnswer::Drop { job_id } = answer
                && crate::optical::is_preview_job(job_id)
            {
                self.optical_preview_ended_early(
                    worker_id,
                    job_id,
                    crate::optical::refusal::OpticalReason::WorkerDisconnected,
                )
                .await;
            }
            if let TranscodeRunAnswer::Drop { job_id } = answer
                && crate::transcoding::compare::is_compare_job(job_id)
            {
                self.comparison_ended_early(
                    worker_id,
                    job_id,
                    crate::transcode_profiles::arguments_test::refusal::ArgumentsTestReason::ConnectionLost,
                );
            }
        }
        for (id, run, proof) in restart {
            if let Some(proof) = proof {
                self.prepare_transcode_proof(proof).await;
            }
            // Rechecks worker, job and run after the queue lock was released.
            answers.push(self.next_transcode_run_read(worker_id, id, run).await?);
        }
        Ok(answers)
    }

    /// Keep an output piece the link wrote and checked. Returns false when
    /// the job's current run on this worker is not the piece's; the same
    /// piece again changes nothing.
    pub async fn record_transcode_piece(
        &self,
        worker_id: &str,
        job_id: &str,
        piece: TranscodePiece,
    ) -> AppResult<bool> {
        self.record_transcode_pieces(worker_id, job_id, vec![piece])
            .await
    }

    /// [`Self::record_transcode_piece`] for several pieces of one run, in one
    /// write: all of them are kept or none.
    pub async fn record_transcode_pieces(
        &self,
        worker_id: &str,
        job_id: &str,
        pieces: Vec<TranscodePiece>,
    ) -> AppResult<bool> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let Some(mut job) = state.jobs.get(job_id).cloned() else {
            return Ok(false);
        };
        if job.state != TranscodeJobState::Running
            || job.worker_id.as_deref() != Some(worker_id)
            || pieces.iter().any(|piece| piece.run != job.run)
            || state.places_read(job_id)
        {
            return Ok(false);
        }
        let item = job
            .disc
            .as_ref()
            .filter(|_| in_remux_stage(&job))
            .map(|disc| u32::try_from(disc.next_item()).ok());
        let mut held: HashMap<Option<u32>, usize> = job
            .ledger
            .pieces
            .iter()
            .enumerate()
            .filter(|(_, held)| held.run == job.run)
            .map(|(at, held)| (held.segment, at))
            .collect();
        let mut changed = false;
        let mut changed_bytes = 0_u64;
        for mut piece in pieces {
            let size = piece.size;
            if let Some(item) = item {
                piece.item = item;
            }
            match held.get(&piece.segment) {
                Some(&at) if job.ledger.pieces[at] == piece => {}
                Some(&at) => {
                    job.ledger.pieces[at] = piece;
                    changed = true;
                    changed_bytes = changed_bytes.saturating_add(size);
                }
                None => {
                    held.insert(piece.segment, job.ledger.pieces.len());
                    job.ledger.pieces.push(piece);
                    changed = true;
                    changed_bytes = changed_bytes.saturating_add(size);
                }
            }
        }
        if !changed {
            return Ok(true);
        }
        self.store_transcode_pieces(&mut state, job, changed_bytes)
            .await?;
        Ok(true)
    }

    /// The accepted file recorded as segment `segment` of run `run` is being
    /// sent again with other bytes, so it is no piece of the job until it is
    /// recorded again.
    pub async fn withdraw_transcode_piece(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        segment: u32,
    ) -> AppResult<()> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let Some(mut job) = state.jobs.get(job_id).cloned() else {
            return Ok(());
        };
        if job.state != TranscodeJobState::Running
            || job.worker_id.as_deref() != Some(worker_id)
            || job.run != run
            || state.places_read(job_id)
        {
            return Ok(());
        }
        let Some(at) = job
            .ledger
            .pieces
            .iter()
            .position(|piece| piece.run == run && piece.segment == Some(segment))
        else {
            return Ok(());
        };
        let piece = job.ledger.pieces.remove(at);
        if let Some(read) = job.optical.as_mut() {
            read.held_bytes = read.held_bytes.saturating_sub(piece.size);
            read.held_files = read.held_files.saturating_sub(1);
        }
        self.store_transcode_pieces(&mut state, job, piece.size)
            .await?;
        // Chunks of the file may still be held: the disk says how much.
        if let Some(job) = state.jobs.get(job_id) {
            self.count_optical_held(job);
        }
        Ok(())
    }

    /// Store `job`, whose accepted pieces changed by `changed` bytes.
    async fn store_transcode_pieces(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        changed: u64,
    ) -> AppResult<()> {
        job.confirmed_segments = job.ledger.held_segments().len() as u32;
        job.updated_at = Utc::now();
        self.services
            .config
            .transcode_jobs
            .update_ledger(&job)
            .await?;
        // The uploaded pieces fill part of the room the run holds.
        self.transcode_queue().note_run_scratch(&job);
        if job.optical.is_some() {
            self.optical_piece_recorded(state, &job, changed).await;
        }
        state.put(job);
        Ok(())
    }

    /// How much media time a worker's running pass has encoded: the output
    /// timestamp ffmpeg reports for it, in microseconds. A job's progress
    /// is that time over the source's duration, and its speed is media
    /// seconds encoded per second. A report for another worker or an older
    /// run of the job is ignored.
    pub async fn transcode_job_encoded_progress(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        encoded_us: u64,
    ) {
        if crate::optical::is_navigation_job(job_id) {
            return;
        }
        if crate::transcoding::compare::is_compare_job(job_id) {
            self.transcode_comparison_encoded_progress(worker_id, job_id, run, encoded_us);
            return;
        }
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let Some(job) = state.jobs.get(job_id) else {
            return;
        };
        // A disc read's progress is in bytes, from its reader.
        if job.optical.is_some()
            || job.state != TranscodeJobState::Running
            || job.run != run
            || job.worker_id.as_deref() != Some(worker_id)
        {
            return;
        }
        let duration_us = job.plan.duration_us;
        let encoded_us = encoded_us.saturating_add(done_before_run_us(job));
        let import_id = job.subject.import_id().map(str::to_string);
        let now = Instant::now();
        let mark = next_mark(state.marks.get(job_id).copied(), now, encoded_us);
        state.marks.insert(job_id.to_string(), mark);
        let progress = encoded_progress(encoded_us, duration_us);
        let estimated_finish_at = mark
            .rate
            .filter(|rate| *rate > 0.0)
            .zip(duration_us)
            .and_then(|(rate, total_us)| {
                let left = total_us.saturating_sub(encoded_us) as f64 / 1_000_000.0 / rate;
                chrono::Duration::from_std(StdDuration::from_secs_f64(left.min(1e9))).ok()
            })
            .map(|left| Utc::now() + left);
        if let Some(handle) = state.runs.get_mut(job_id) {
            handle
                .set_progress(JobRunProgress {
                    done: Some(progress.done),
                    total: progress.total,
                    unit: Some(JobProgressUnit::Seconds),
                    rate: mark.rate,
                    estimated_finish_at,
                    phase: Some(TranscodePhase::Encoding.code().to_string()),
                })
                .await;
        }
        if let Some(import_id) = import_id
            && state.tells_copy_progress(&import_id, now)
        {
            self.announce_optical_import_of(&import_id).await;
        }
    }

    /// A pass ended on a worker.
    pub async fn transcode_pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        end: TranscodePassEnd,
    ) -> AppResult<TranscodeRunAnswer> {
        self.transcode_pass_ended_as(worker_id, job_id, run, end, None)
            .await
    }

    /// [`Self::transcode_pass_ended`] for a disc read's pass, with the
    /// import's reason for how it ended: `None` for a read that ended well.
    /// What `report` says of the readers and of the files they could not
    /// read is kept on the import first, for the read's current run alone: a
    /// report sent again, or of an earlier run, changes nothing. `kept` is
    /// what a worker that went on from an earlier run says of it; a kept
    /// read's run without it had every file held and reached no worker.
    #[expect(
        clippy::too_many_arguments,
        reason = "a worker's report of an ended disc read names its run, how it ended and what it kept"
    )]
    pub async fn optical_read_pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        end: TranscodePassEnd,
        reason: Option<crate::optical::refusal::PassReason>,
        report: &scryer_domain::OpticalReadReport,
        kept: Option<super::OpticalReadKept>,
    ) -> AppResult<TranscodeRunAnswer> {
        let import = match &report.evidence {
            Some(_) => self.optical_import_of_job(job_id).await?,
            None => None,
        };
        let named = match import {
            Some(import) => self.optical_report_of_every_title(&import, report).await,
            None => None,
        };
        let report = named.as_ref().unwrap_or(report);
        self.transcode_pass_ended_as(
            worker_id,
            job_id,
            run,
            end,
            Some(optical_read::OpticalPassEnd {
                reason,
                report,
                kept,
            }),
        )
        .await
    }

    /// The pass of run `run` of a job that was stopped, as a pause does,
    /// ended on its worker after the job left it; `found` is what its samples
    /// of the pictures showed, when they showed anything. It is kept as for a
    /// pass that failed, so the pieces the run left can be joined by the next
    /// one, which waits for this report for a bounded time. Changes nothing
    /// once a later run started or the job ended.
    pub async fn transcode_stopped_pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        found: Option<plan::FoundFields>,
    ) -> AppResult<()> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let Some(job) = state.jobs.get(job_id).cloned() else {
            return Ok(());
        };
        self.late_pass_reported(&mut state, worker_id, job, run, found)
            .await
    }

    /// Take the report of a run whose job left its worker: its finding is
    /// kept, and a next run that waits for this very report may start.
    async fn late_pass_reported(
        &self,
        state: &mut QueueState,
        worker_id: &str,
        job: TranscodeJob,
        run: u32,
        found: Option<plan::FoundFields>,
    ) -> AppResult<()> {
        let job_id = job.id.clone();
        if let Some(found) = found {
            self.keep_late_fields_found(state, job, run, found).await?;
        }
        let awaited = state
            .late_reports
            .get(&job_id)
            .is_some_and(|late| late.worker_id == worker_id && late.run == run);
        if awaited {
            state.late_reports.remove(&job_id);
            state.version += 1;
            self.transcode_queue().ring();
        }
        Ok(())
    }

    async fn keep_late_fields_found(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        run: u32,
        found: plan::FoundFields,
    ) -> AppResult<()> {
        let waits = matches!(
            job.state,
            TranscodeJobState::Paused | TranscodeJobState::Queued
        ) && job.run == run
            && job.optical.is_none();
        if waits && keep_fields_found(&mut job, found) {
            self.store_transcode_job(state, job).await?;
        }
        Ok(())
    }

    async fn transcode_pass_ended_as(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        end: TranscodePassEnd,
        optical: Option<optical_read::OpticalPassEnd<'_>>,
    ) -> AppResult<TranscodeRunAnswer> {
        if crate::transcoding::compare::is_compare_job(job_id) {
            return Ok(self.comparison_pass_ended(worker_id, job_id, &end));
        }
        if crate::optical::is_preview_job(job_id) {
            return Ok(self
                .optical_preview_pass_ended(worker_id, job_id, &end)
                .await);
        }
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let ended = state.jobs.get(job_id).is_none_or(|job| {
            matches!(
                job.state,
                TranscodeJobState::Placed
                    | TranscodeJobState::Failed
                    | TranscodeJobState::Refused
                    | TranscodeJobState::Cancelled
            )
        });
        if ended {
            // The job ended while this run still cleared its folder, as a
            // cancel does; the run is over, so what it left is gone now.
            self.tidy_scratch(Tidy::EndedRuns {
                job_id: job_id.to_string(),
            });
            self.tidy_scratch(Tidy::EmptyFolder {
                job_id: job_id.to_string(),
            });
        }
        let Some(job) = state.jobs.get(job_id).cloned() else {
            return Ok(TranscodeRunAnswer::Drop {
                job_id: job_id.to_string(),
            });
        };
        if job.state != TranscodeJobState::Running || job.worker_id.as_deref() != Some(worker_id) {
            self.late_pass_reported(&mut state, worker_id, job, run, end.fields_found)
                .await?;
            return Ok(TranscodeRunAnswer::Drop {
                job_id: job_id.to_string(),
            });
        }
        if job.run != run {
            // A report of an earlier run, sent again.
            return Ok(TranscodeRunAnswer::Nothing);
        }
        if job.optical.is_some() {
            let answer = self
                .optical_read_ended(&mut state, worker_id, job, &end, optical)
                .await?;
            // The files it delivered are placed by a task that needs the
            // queue's lock; the worker is answered once the job has ended.
            let placement = state.optical_placements.remove(job_id);
            drop(state);
            if let Some(placement) = placement {
                placement.await.map_err(|error| {
                    AppError::Repository(format!("placing an optical read's files: {error}"))
                })??;
            }
            return Ok(answer);
        }
        debug!(
            job_id,
            worker_id,
            run,
            end = end.code.code(),
            "a transcode pass ended"
        );
        if let Some(ran) = end.ran.clone() {
            // Before the output is placed, so the placed file's copy of the
            // record carries what the worker ran.
            self.record_transcode_reported(job_id, run, ran).await;
        }
        let detail = bounded_detail(&end.detail);
        // What the pass's samples found is kept with the job, however the
        // pass ended: every later pass takes that treatment instead of
        // sampling again, so the job's segments are all treated alike.
        let mut job = job;
        let fields_kept = end
            .fields_found
            .is_some_and(|found| keep_fields_found(&mut job, found));
        let job = match &end.source {
            None if fields_kept => {
                self.store_transcode_job(&mut state, job.clone()).await?;
                job
            }
            Some(used) => {
                let mut job = job;
                job.ledger.record_source(run, used.clone());
                if end.outcome == TranscodePassOutcome::MappedReadFailed {
                    // Later runs read over the link, whatever the mapping.
                    job.ledger.mapped = Some(TranscodeMappedChoice {
                        worker_id: worker_id.to_string(),
                        source: None,
                        unavailable: used.fallback.as_deref().map(StoredReason::parse),
                    });
                }
                self.store_transcode_job(&mut state, job.clone()).await?;
                let read = source_read_of(used);
                if let Some(active) = state.runs.get_mut(job_id) {
                    active
                        .update_activity(|activity| activity.source_read = read.clone())
                        .await;
                }
                job
            }
            None => job,
        };
        let expected = job.plan.side_attachments();
        if end.outcome == TranscodePassOutcome::Done
            && expected > 0
            && end.attachments != Some(expected)
        {
            // Copying attachments is not left to chance: a side stream that
            // lost one ends the job instead of joining without it.
            let mut facts = vec![RefusalFact::new(
                refusal::EXPECTED_ATTACHMENTS_FACT,
                expected.to_string(),
            )];
            if let Some(found) = end.attachments {
                facts.push(RefusalFact::new(
                    refusal::FOUND_ATTACHMENTS_FACT,
                    found.to_string(),
                ));
            }
            self.note_transcode_failure(&mut state, job_id, &end);
            self.end_transcode_job(
                &mut state,
                job_id,
                TranscodeJobState::Failed,
                Some(refusal::JobReason::AttachmentsLost.into()),
                facts,
                detail,
                "the transcode pass did not carry every attachment",
            )
            .await?;
            return Ok(TranscodeRunAnswer::Drop {
                job_id: job_id.to_string(),
            });
        }
        if end.outcome == TranscodePassOutcome::Failed
            && let Some((reason, message)) = ends_at_once::ending(end.code)
        {
            // ffmpeg crashed on this job, or named a fault of its source:
            // another run of the same source with the same build would end
            // the same way, so none is started.
            let mut facts = end.facts.clone();
            if let Some(exit_code) = end.exit_code {
                facts.push(RefusalFact::new(
                    refusal::EXIT_CODE_FACT,
                    exit_code.to_string(),
                ));
            }
            self.note_transcode_failure(&mut state, job_id, &end);
            self.end_transcode_job(
                &mut state,
                job_id,
                TranscodeJobState::Failed,
                Some(reason.into()),
                facts,
                detail,
                message,
            )
            .await?;
            return Ok(TranscodeRunAnswer::Drop {
                job_id: job_id.to_string(),
            });
        }
        if end.outcome == TranscodePassOutcome::AudioPhase {
            let mut told = job.clone();
            let news = told
                .disc
                .as_mut()
                .and_then(|disc| disc.worker_title.as_mut())
                .is_some_and(|title| title.answer(&end.phases));
            if news {
                // Nothing was encoded, and the next run starts by what the
                // worker found.
                info!(
                    job_id,
                    worker_id,
                    run,
                    "a decoder starts elsewhere than taken; the run is planned again"
                );
                self.store_transcode_job(&mut state, told).await?;
                drop(state);
                return self.next_transcode_run_read(worker_id, job_id, run).await;
            }
        }
        match end.outcome {
            TranscodePassOutcome::Done
                if worker_title::builds_title(&job) && end.title.is_some() =>
            {
                queue.clear_failed_passes(worker_id);
                drop(state);
                self.worker_title_made(worker_id, job, end.title).await
            }
            TranscodePassOutcome::TitleChanged => {
                self.note_transcode_failure(&mut state, job_id, &end);
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::DiscTitleChanged.into()),
                    end.facts.clone(),
                    detail,
                    "the title's file made again is not the one its pieces were encoded from",
                )
                .await?;
                Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                })
            }
            TranscodePassOutcome::TitleJoinFailed(fault) => {
                self.note_transcode_failure(&mut state, job_id, &end);
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(append_fault_reason(fault).into()),
                    end.facts.clone(),
                    detail,
                    "the worker could not make the title's file of its play items",
                )
                .await?;
                Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                })
            }
            // Nothing ran: the job waits, with what it has, for the room.
            TranscodePassOutcome::TitleNoRoom => {
                info!(
                    job_id,
                    worker_id, "a worker has no room for a title's file; the title waits for it"
                );
                self.requeue_transcode_job_for(
                    &mut state,
                    job_id,
                    false,
                    Some(RequeueReason {
                        reason: refusal::JobReason::WaitingForWorkerScratch.into(),
                        facts: end.facts.clone(),
                        detail,
                    }),
                )
                .await?;
                let retry_at = queue.now() + worker_title::ROOM_RETRY;
                state.title_room_at.insert(job_id.to_string(), retry_at);
                Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                })
            }
            TranscodePassOutcome::CopyLost(lost) => {
                self.note_transcode_failure(&mut state, job_id, &end);
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::of_lost_copy(lost).into()),
                    end.facts.clone(),
                    detail,
                    "the worker can no longer make the title from its copy of the disc",
                )
                .await?;
                Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                })
            }
            TranscodePassOutcome::Done if self.transcode_pieces_complete(&job) => {
                queue.clear_failed_passes(worker_id);
                let mut job = job;
                if let Err(item) = keep_dvd_item(&mut job, end.carried.as_deref()) {
                    self.end_transcode_job(
                        &mut state,
                        job_id,
                        TranscodeJobState::Failed,
                        Some(refusal::JobReason::DiscVideoNotCarried.into()),
                        vec![RefusalFact::new(refusal::DISC_ITEM_FACT, item.to_string())],
                        detail,
                        "a play item of the DVD title carries no video",
                    )
                    .await?;
                    return Ok(TranscodeRunAnswer::Drop {
                        job_id: job_id.to_string(),
                    });
                }
                self.assemble_transcode_job_later(&mut state, job).await?;
                Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                })
            }
            // A worker whose ffmpeg cannot convert a subtitle cannot run
            // the job, but another worker may: the job goes to one that
            // might, and fails only when none is left.
            TranscodePassOutcome::Refused
                if end.guard == Some(TranscodePassGuard::Subtitle) && {
                    state
                        .cannot_on
                        .entry(job_id.to_string())
                        .or_default()
                        .insert(worker_id.to_string());
                    self.transcode_other_worker_could(&state, job_id, false)
                        .await?
                } =>
            {
                info!(
                    job_id,
                    worker_id, "a worker cannot convert a subtitle; the job goes to another worker"
                );
                self.requeue_transcode_job(&mut state, job_id, false)
                    .await?;
                Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                })
            }
            TranscodePassOutcome::Refused => {
                let mut facts = vec![RefusalFact::new(refusal::PASS_END_FACT, end.code.code())];
                if let Some(guard) = &end.guard {
                    facts.push(RefusalFact::new(refusal::GUARD_FACT, guard.code()));
                }
                if let Some(filter) = &end.guard_filter {
                    facts.push(RefusalFact::new(refusal::FILTER_FACT, filter.clone()));
                }
                if let Some(stream) = end.guard_stream {
                    facts.push(RefusalFact::new(
                        refusal::GUARD_STREAM_FACT,
                        stream.to_string(),
                    ));
                }
                self.note_transcode_failure(&mut state, job_id, &end);
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::PassRefused.into()),
                    facts,
                    detail,
                    "the worker refused the transcode pass",
                )
                .await?;
                Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                })
            }
            TranscodePassOutcome::NotHeld => {
                self.requeue_transcode_job_for(&mut state, job_id, false, None)
                    .await?;
                Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                })
            }
            // Stopped by a cancel or by the worker shutting down: a cancel
            // ends the job elsewhere, and a worker coming back gets a new run.
            TranscodePassOutcome::Cancelled => Ok(TranscodeRunAnswer::Nothing),
            // The source went bad under a mapped read: the job goes on over
            // the link, and the failure is not held against it.
            TranscodePassOutcome::MappedReadFailed => {
                info!(
                    job_id,
                    worker_id,
                    run,
                    "a mapped source read failed; the transcode goes on over the link"
                );
                drop(state);
                self.next_transcode_run_read(worker_id, job_id, run).await
            }
            // Nothing the worker reports for these says that another run
            // would fail the same way, so another run is tried, on another
            // worker when one is free. Passes that would (a refusal, lost
            // attachments) end the job above at once.
            TranscodePassOutcome::Done
            | TranscodePassOutcome::AudioPhase
            | TranscodePassOutcome::Failed => {
                let mut job = job;
                job.failed_runs += 1;
                job.detail = detail.clone();
                let failed_runs = job.failed_runs;
                self.store_transcode_job(&mut state, job).await?;
                queue.note_failed_pass(worker_id, job_id);
                if failed_runs >= MAX_RUNS {
                    let mut facts = vec![
                        RefusalFact::new(refusal::PASS_END_FACT, end.code.code()),
                        RefusalFact::new(refusal::MAX_RUNS_FACT, MAX_RUNS.to_string()),
                    ];
                    if let Some(exit_code) = end.exit_code {
                        facts.push(RefusalFact::new(
                            refusal::EXIT_CODE_FACT,
                            exit_code.to_string(),
                        ));
                    }
                    self.note_transcode_failure(&mut state, job_id, &end);
                    self.end_transcode_job(
                        &mut state,
                        job_id,
                        TranscodeJobState::Failed,
                        Some(refusal::JobReason::PassFailed.into()),
                        facts,
                        detail,
                        "the transcode kept failing on its worker",
                    )
                    .await?;
                    return Ok(TranscodeRunAnswer::Drop {
                        job_id: job_id.to_string(),
                    });
                }
                state
                    .failed_on
                    .entry(job_id.to_string())
                    .or_default()
                    .insert(worker_id.to_string());
                if !self.transcode_other_worker_free(&state, job_id).await? {
                    drop(state);
                    return self.next_transcode_run_read(worker_id, job_id, run).await;
                }
                info!(
                    job_id,
                    worker_id, "a transcode pass failed; the next run goes to another worker"
                );
                self.requeue_transcode_job(&mut state, job_id, false)
                    .await?;
                Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                })
            }
        }
    }

    /// Whether the worker `worker_id` offers the disc copy it holds.
    fn disc_copy_offer(
        &self,
        views: &HashMap<&str, &TranscodeWorkerView>,
        worker_id: &str,
    ) -> DiscCopyOffer {
        let Some(view) = views.get(worker_id) else {
            // A worker Scryer starts is not listed while it is stopped; any
            // other is listed for as long as it has a record.
            return if crate::transcoding::started_workers::is_started_worker_id(worker_id) {
                DiscCopyOffer::NotNow
            } else {
                DiscCopyOffer::Never
            };
        };
        if view.worker.revoked_at.is_some() {
            return DiscCopyOffer::Never;
        }
        let offers = view.connected
            && !self.transcode_worker_paused(worker_id)
            && self
                .services
                .config
                .transcode_worker_connections
                .optical_workers()
                .into_iter()
                .filter(|worker| worker.worker_id == worker_id)
                .filter_map(|worker| worker.optical)
                .any(|optical| optical.hold_reads);
        if offers {
            DiscCopyOffer::Offered
        } else {
            DiscCopyOffer::NotNow
        }
    }

    /// Whether a worker the job's passes have not failed on is free now and
    /// could run it, judged as the dispatcher judges it.
    async fn transcode_other_worker_free(
        &self,
        state: &QueueState,
        job_id: &str,
    ) -> AppResult<bool> {
        self.transcode_other_worker_could(state, job_id, true).await
    }

    /// Whether a worker could run the job, judged as the dispatcher judges
    /// it, leaving out the workers that cannot run it and, with `free_now`,
    /// the busy ones, those outside their windows and those its passes
    /// failed on.
    async fn transcode_other_worker_could(
        &self,
        state: &QueueState,
        job_id: &str,
        free_now: bool,
    ) -> AppResult<bool> {
        let Some(job) = state.jobs.get(job_id) else {
            return Ok(false);
        };
        let failed_on = state.failed_on.get(job_id).filter(|_| free_now);
        let cannot_on = state.cannot_on.get(job_id);
        let pinned = pinned_worker(job);
        let resource = job_resource(job);
        let busy: HashSet<&str> = state
            .active
            .iter()
            .filter_map(|id| state.jobs.get(id))
            .filter(|job| job.state == TranscodeJobState::Running && job_resource(job) == resource)
            .filter_map(|job| job.worker_id.as_deref())
            .collect();
        let queue = self.transcode_queue();
        let trialing = queue.trialing();
        let schedules = match free_now {
            true => Some(self.transcode_worker_schedules().await?),
            false => None,
        };
        Ok(self
            .transcode_worker_views_for_dispatch()
            .await?
            .iter()
            .filter(|view| {
                let id = view.worker.id.as_str();
                worker_eligible(view)
                    && !queue.refuses_work(id)
                    && pin_allows(pinned, id)
                    && (!free_now || !state.held_elsewhere(id, resource))
                    && (!free_now || !busy.contains(id))
                    && (!free_now || !trialing.iter().any(|trial| trial == id))
                    && schedules
                        .as_ref()
                        .is_none_or(|schedules| schedules.of(id).allowance.allowed)
                    && failed_on.is_none_or(|on| !on.contains(id))
                    && cannot_on.is_none_or(|on| !on.contains(id))
            })
            .any(|view| {
                let Some(check_in) = view.worker.check_in.as_ref() else {
                    return false;
                };
                let depths = queue.encoder_depths(&view.worker.id).unwrap_or_default();
                worker_title::job_encoder(job, check_in, Some(depths.as_ref()))
                    .is_some_and(|encoder| worker_pass_on(job, encoder, check_in).read_by(check_in))
            }))
    }

    /// Whether a connected worker that takes jobs has an encoder for
    /// `needs`, whatever else keeps it from a job now, a pause on its machine
    /// included; `None` while no worker is connected.
    pub(crate) async fn connected_worker_encodes(
        &self,
        needs: &plan::EncoderNeeds,
    ) -> AppResult<Option<bool>> {
        let queue = self.transcode_queue();
        let views = self.transcode_worker_views_for_dispatch().await?;
        if !views.iter().any(|view| view.connected) {
            return Ok(None);
        }
        Ok(Some(
            views
                .iter()
                .filter(|view| view.connected && view.given_jobs_unpaused())
                .any(|view| {
                    let depths = queue.encoder_depths(&view.worker.id);
                    view.worker.check_in.as_ref().is_some_and(|check_in| {
                        plan::choose_encoder_for(Some(needs), check_in, depths.as_deref()).is_some()
                    })
                }),
        ))
    }

    /// Whether the job's current run delivered every piece its plan makes.
    fn transcode_pieces_complete(&self, job: &TranscodeJob) -> bool {
        if in_remux_stage(job) {
            return job.ledger.side(job.run).is_some();
        }
        if worker_title::builds_title(job) {
            return false;
        }
        let video = job.plan.video.is_none() || !job.ledger.video_segments(job.run).is_empty();
        let side = job.plan.tracks.is_empty() || job.ledger.side(job.run).is_some();
        video && side
    }

    /// A worker did not take a pushed job.
    pub async fn transcode_job_refused_by_worker(
        &self,
        worker_id: &str,
        job_id: &str,
        refused: TranscodeWorkerRefusal,
    ) -> AppResult<()> {
        // Whether the worker says it is paused is read before its refusal is
        // noted, which stands for that until its next status.
        let unavailable = refused == TranscodeWorkerRefusal::Unavailable;
        let gives_up = unavailable
            && self.transcode_queue().note_work_refused(
                worker_id,
                job_id,
                self.transcode_worker_says_paused(worker_id),
            );
        if crate::transcoding::compare::is_compare_job(job_id) {
            use crate::transcode_profiles::arguments_test::refusal as test_refusal;
            let reason = match refused {
                TranscodeWorkerRefusal::HoldsAnother(_) | TranscodeWorkerRefusal::Unavailable => {
                    test_refusal::ArgumentsTestReason::MachineBusy
                }
                TranscodeWorkerRefusal::SourceSizeOutOfRange
                | TranscodeWorkerRefusal::FfmpegUnsupported
                | TranscodeWorkerRefusal::Other => test_refusal::ArgumentsTestReason::MachineUnable,
            };
            self.comparison_ended_early(worker_id, job_id, reason);
            return Ok(());
        }
        if crate::optical::is_preview_job(job_id) {
            match refused {
                TranscodeWorkerRefusal::HoldsAnother(held) => {
                    self.optical_preview_refused(worker_id, job_id, held).await;
                }
                // Paused as it was given: the preview waits again.
                TranscodeWorkerRefusal::Unavailable => {
                    self.optical_preview_refused(worker_id, job_id, None).await;
                }
                TranscodeWorkerRefusal::FfmpegUnsupported => {
                    self.optical_preview_ended_early(
                        worker_id,
                        job_id,
                        crate::optical::refusal::OpticalReason::WorkerFfmpegUnsupported,
                    )
                    .await;
                }
                TranscodeWorkerRefusal::SourceSizeOutOfRange | TranscodeWorkerRefusal::Other => {
                    self.optical_preview_ended_early(
                        worker_id,
                        job_id,
                        crate::optical::refusal::OpticalReason::ReadIncomplete,
                    )
                    .await;
                }
            }
            return Ok(());
        }
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let given = state.jobs.get(job_id).is_some_and(|job| {
            job.state == TranscodeJobState::Running && job.worker_id.as_deref() == Some(worker_id)
        });
        let counted = state
            .refusal_notices_due
            .get(job_id)
            .is_some_and(|worker| worker == worker_id);
        if counted {
            // The run it refuses is over: only what holds its drive is news.
            state.refusal_notices_due.remove(job_id);
        }
        if counted && let TranscodeWorkerRefusal::HoldsAnother(held) = &refused {
            if let Some(resource) = state
                .jobs
                .get(job_id)
                .map(|job| job_resource(job).to_owned())
            {
                state
                    .holding_elsewhere
                    .entry(worker_id.to_owned())
                    .or_default()
                    .insert(resource, held.clone());
            }
            return Ok(());
        }
        if counted && unavailable {
            return Ok(());
        }
        // A file's job whose refused run its worker reported first is queued
        // again already.
        let queued_again = gives_up
            && state
                .jobs
                .get(job_id)
                .is_some_and(|job| job.state == TranscodeJobState::Queued && job.optical.is_none());
        if !given && !queued_again {
            return Ok(());
        }
        match refused {
            TranscodeWorkerRefusal::HoldsAnother(held) => {
                let resource = job_resource(&state.jobs[job_id]).to_owned();
                state
                    .holding_elsewhere
                    .entry(worker_id.to_owned())
                    .or_default()
                    .insert(resource, held);
                if state.jobs[job_id].optical.is_some() {
                    return self.optical_read_refused(&mut state, job_id).await;
                }
                self.requeue_transcode_job(&mut state, job_id, false).await
            }
            TranscodeWorkerRefusal::SourceSizeOutOfRange => {
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Refused,
                    Some(refusal::JobReason::SourceSizeOutOfRange.into()),
                    Vec::new(),
                    None,
                    "the source is larger or smaller than a worker takes",
                )
                .await
            }
            TranscodeWorkerRefusal::FfmpegUnsupported if state.jobs[job_id].optical.is_some() => {
                self.end_optical_read(
                    &mut state,
                    job_id,
                    crate::optical::refusal::OpticalReason::WorkerFfmpegUnsupported,
                )
                .await
            }
            // The worker was paused on its machine or began to end as the job
            // was given: the job goes to another worker, or waits for this
            // one to take work again.
            TranscodeWorkerRefusal::Unavailable if state.jobs[job_id].optical.is_some() => {
                self.optical_read_refused(&mut state, job_id).await
            }
            TranscodeWorkerRefusal::Unavailable if !gives_up => {
                self.requeue_transcode_job(&mut state, job_id, false).await
            }
            // Only disc and menu work is refused for the build, so a title
            // its worker was to make is the one other job this can be.
            TranscodeWorkerRefusal::FfmpegUnsupported
            | TranscodeWorkerRefusal::Unavailable
            | TranscodeWorkerRefusal::Other => {
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::WorkerRefused.into()),
                    Vec::new(),
                    None,
                    "the worker would not take the transcode job",
                )
                .await
            }
        }
    }

    /// The link found the job's source a different size than when it was
    /// queued. Another run would read the same file, so the job fails.
    /// `found` is the size read, when the file was opened.
    pub async fn transcode_source_changed(
        &self,
        worker_id: &str,
        job_id: &str,
        found: Option<u64>,
    ) -> AppResult<()> {
        if crate::transcoding::compare::is_compare_job(job_id) {
            self.comparison_ended_early(
                worker_id,
                job_id,
                crate::transcode_profiles::arguments_test::refusal::ArgumentsTestReason::SourceChanged,
            );
            return Ok(());
        }
        if crate::optical::is_preview_job(job_id) {
            self.optical_preview_ended_early(
                worker_id,
                job_id,
                crate::optical::refusal::OpticalReason::ReadIncomplete,
            )
            .await;
            return Ok(());
        }
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let Some(expected) = state
            .jobs
            .get(job_id)
            .filter(|job| {
                job.state == TranscodeJobState::Running
                    && job.worker_id.as_deref() == Some(worker_id)
            })
            .map(|job| job.source_size)
        else {
            return Ok(());
        };
        let mut facts = vec![RefusalFact::new(
            refusal::EXPECTED_SIZE_FACT,
            expected.to_string(),
        )];
        if let Some(found) = found {
            facts.push(RefusalFact::new(
                refusal::FOUND_SIZE_FACT,
                found.to_string(),
            ));
        }
        self.end_transcode_job(
            &mut state,
            job_id,
            TranscodeJobState::Failed,
            Some(refusal::JobReason::SourceChanged.into()),
            facts,
            None,
            "the source changed since the job was queued",
        )
        .await
    }

    /// A worker parked a job: if it is the job given to that worker, the job
    /// fails.
    pub async fn transcode_job_parked(&self, worker_id: &str, job_id: &str) -> AppResult<()> {
        self.transcode_job_refused_by_worker(worker_id, job_id, TranscodeWorkerRefusal::Other)
            .await
    }

    /// Move a job whose pieces are all in to `Assembling`, and join them on
    /// a task of their own.
    async fn assemble_transcode_job_later(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
    ) -> AppResult<()> {
        let worker = job.worker_id.take();
        let run = job.run;
        let appends = in_remux_stage(&job);
        // A disc job's copy pieces of earlier runs are not part of the
        // append, except the pieces a DVD title keeps of the items before
        // this run's; a transcode's held pieces are part of its join.
        if appends {
            let kept = job.disc.as_ref().map_or(0, |disc| disc.copied_items());
            let before = kept.saturating_sub(1);
            self.discard_pieces_where(&mut job, |piece| {
                piece.run == run || piece.item.is_some_and(|item| (item as usize) < before)
            });
        }
        job.state = TranscodeJobState::Assembling;
        job.reason = None;
        job.reason_facts.clear();
        let job_id = job.id.clone();
        self.store_transcode_job(state, job).await?;
        Self::transcode_worker_freed(state, worker.as_deref());
        state.marks.remove(&job_id);
        let phase = if appends {
            TranscodePhase::Appending
        } else {
            TranscodePhase::Assembling
        };
        if let Some(run) = state.runs.get_mut(&job_id) {
            run.update_activity(|activity| {
                activity.runs_on = JobRunsOn::Scryer;
                activity.progress = JobRunProgress {
                    phase: Some(phase.code().to_string()),
                    ..JobRunProgress::default()
                };
            })
            .await;
        }
        self.spawn_transcode_assembly(job_id);
        self.transcode_queue().ring();
        Ok(())
    }

    /// Try a join again once scratch may have room: at the next recheck, or
    /// at once when scratch was freed after `freed` was read. One task
    /// rechecks every waiting join.
    fn wait_for_transcode_scratch(&self, job_id: String, freed: u64) {
        let queue = self.transcode_queue();
        let (start, now) = {
            let mut waits = queue.scratch_waits();
            waits.jobs.insert(job_id);
            let start = !waits.waiter;
            waits.waiter = true;
            #[cfg(test)]
            if start {
                waits.waiters_started += 1;
            }
            (start, waits.freed != freed)
        };
        if now {
            // Kept until the recheck task waits, so it is not lost.
            queue.scratch_recheck.notify_one();
        }
        if start {
            let app = self.clone();
            tokio::spawn(async move { app.recheck_transcode_scratch_waits().await });
        }
    }

    /// The recheck task: each [`SCRATCH_RECHECK`], or on a ring, tries every
    /// waiting join again, and each waiting placement that is due, and rings
    /// the dispatcher for the starts that wait for room. The joins
    /// check their space one at a time, and each that finds room holds it
    /// until its join ends, so the same free bytes let one join through, not
    /// several. A join or start still short waits again and writes nothing.
    /// Ends when a recheck finds no join, start, placement or source
    /// waiting.
    async fn recheck_transcode_scratch_waits(&self) {
        let queue = self.transcode_queue();
        loop {
            tokio::select! {
                () = tokio::time::sleep(queue.scratch_recheck_every()) => {}
                () = queue.scratch_recheck.notified() => {}
            }
            let placements = self.due_transcode_placements().await;
            let sources = self.recheck_source_waits().await;
            let (due, starts, done) = {
                let mut waits = queue.scratch_waits();
                #[cfg(test)]
                {
                    waits.rounds += 1;
                }
                let due = std::mem::take(&mut waits.jobs);
                let starts = !std::mem::take(&mut waits.starts).is_empty() || sources;
                let done = due.is_empty()
                    && !waits.sources_wait()
                    && !starts
                    && placements.is_empty()
                    && waits.placements.is_empty();
                if done {
                    waits.waiter = false;
                }
                (due, starts, done)
            };
            if done {
                return;
            }
            if starts {
                // A start still short waits again in the pass this rings.
                queue.ring();
            }
            for job_id in due.into_iter().chain(placements) {
                self.spawn_transcode_assembly(job_id);
            }
        }
    }

    /// Join and place a job in a task of its own. A panic in either ends the
    /// job as failed here, at the task's edge, instead of leaving it
    /// assembling with nothing working on it. (A build that aborts on panic
    /// never gets here: its next start fails the job through
    /// [`in_process_phase`].)
    fn spawn_transcode_assembly(&self, job_id: String) {
        self.spawn_transcode_placement_task(job_id, false);
    }

    /// Settle a placement Scryer died under, in a task of its own: see
    /// [`PlacementMode::SettleDead`].
    fn spawn_transcode_settle(&self, job_id: String) {
        self.spawn_transcode_placement_task(job_id, true);
    }

    fn spawn_transcode_placement_task(&self, job_id: String, settle: bool) {
        let app = self.clone();
        tokio::spawn(async move {
            let work = async {
                if settle {
                    app.place_transcode_job(&job_id, PlacementMode::SettleDead)
                        .await
                } else {
                    app.assemble_transcode_job(&job_id).await
                }
            };
            let assembled = std::panic::AssertUnwindSafe(work).catch_unwind().await;
            match assembled {
                Ok(Ok(())) => {}
                Ok(Err(error)) => {
                    warn!(job_id = %job_id, error = %error, "could not finish a transcode job's join");
                }
                Err(panic) => {
                    let detail = panic_text(&*panic);
                    app.transcode_assembly_panicked(&job_id, detail).await;
                }
            }
        });
    }

    /// A job's join or placement panicked: the job fails, once, if it is
    /// still assembling.
    async fn transcode_assembly_panicked(&self, job_id: &str, detail: String) {
        warn!(job_id, panic = %detail, "a transcode job's join or placement panicked; the job fails");
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        state.placing.remove(job_id);
        state.settling.remove(job_id);
        let Some(phase) = state
            .jobs
            .get(job_id)
            .filter(|job| job.state == TranscodeJobState::Assembling)
            .map(|job| {
                if job.output_blake3.is_some() {
                    refusal::InProcessPhase::Placement
                } else {
                    refusal::InProcessPhase::Join
                }
            })
        else {
            return;
        };
        if let Err(error) = self
            .end_transcode_job(
                &mut state,
                job_id,
                TranscodeJobState::Failed,
                Some(refusal::JobReason::RunPanicked.into()),
                vec![RefusalFact::new(refusal::PHASE_FACT, phase.code())],
                bounded_detail(&detail),
                "the transcode's join or placement stopped unexpectedly",
            )
            .await
        {
            warn!(job_id, error = %error, "could not fail a transcode job whose join or placement panicked");
        }
    }

    /// A clean shutdown. From here on no job starts and no join begins, and
    /// each job Scryer is running part of itself is marked, so the next start
    /// takes it up again instead of failing it as one Scryer died under.
    /// Done once: every caller waits for that one. While the host turned
    /// transcoding off nothing ran here, so no job is marked: one an earlier
    /// start died under must not look cleanly stopped.
    pub async fn stop_transcoding_for_shutdown(&self) {
        let queue = self.transcode_queue();
        queue.compares.stop_timers();
        // Installs and removals of the local transcode software; a removal
        // runs while the host turned transcoding off too.
        queue.local.stop_tasks().await;
        if self.transcoding_disabled_by_environment() {
            return;
        }
        queue
            .clean_stop
            .get_or_init(|| async {
                queue
                    .stopping
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                // Held through the write, so nothing changes state between
                // what is read and what is marked.
                let state = queue.state.lock().await;
                // Before a load succeeded nothing ran here: only the marks a
                // failed load took from the store are put back.
                let mut ids: Vec<String> = if state.loaded {
                    state
                        .jobs
                        .values()
                        .filter(|job| {
                            in_process_phase(job).is_some() && !state.settling.contains(&job.id)
                        })
                        .map(|job| job.id.clone())
                        .collect()
                } else {
                    state.held_clean_stops.iter().cloned().collect()
                };
                if ids.is_empty() {
                    return;
                }
                ids.sort_unstable();
                match self
                    .services
                    .config
                    .transcode_jobs
                    .mark_clean_stops(&ids)
                    .await
                {
                    Ok(()) => info!(
                        jobs = ids.len(),
                        "marked the transcode jobs Scryer runs itself as stopped by a clean shutdown"
                    ),
                    Err(error) => warn!(
                        error = %error,
                        "could not mark the transcode jobs Scryer runs itself; they fail at the next start"
                    ),
                }
            })
            .await;
        // Scryer's own worker is asked to stop and given the time it needs
        // to end its passes, so none is counted against its job as a crash.
        self.stop_local_worker().await;
        // What the last changes queued to remove from scratch is done before
        // Scryer exits, unless the volume stalls.
        if tokio::time::timeout(scratch_tidy::SHUTDOWN_TIDY_WAIT, queue.scratch_tidied())
            .await
            .is_err()
        {
            warn!(
                "left some transcode scratch files in place: removing them took too long at shutdown"
            );
        }
    }

    /// Join a job's pieces in Scryer's scratch. Without a join in this
    /// build the job keeps its pieces and waits; its run ends with a
    /// warning so it does not show as running.
    async fn assemble_transcode_job(&self, job_id: &str) -> AppResult<()> {
        let assembler = self.services.config.transcode_assembler.clone();
        let queue = self.transcode_queue();
        let appends = queue
            .state
            .lock()
            .await
            .jobs
            .get(job_id)
            .is_some_and(|job| job.state == TranscodeJobState::Assembling && in_remux_stage(job));
        if appends {
            return self.append_disc_piece(job_id).await;
        }
        // A join that finished before a restart goes straight on to placement.
        let joined = queue
            .state
            .lock()
            .await
            .jobs
            .get(job_id)
            .is_some_and(|job| {
                job.state == TranscodeJobState::Assembling && job.output_blake3.is_some()
            });
        if joined {
            return self.place_transcode_job(job_id, PlacementMode::Place).await;
        }
        // The room this join holds in scratch until it ends.
        let mut reservation = None;
        if assembler.available()
            && let Some(scratch) = self.transcode_scratch()
        {
            // The join writes about as much as its pieces hold.
            let need = {
                let state = queue.state.lock().await;
                let Some(job) = state
                    .jobs
                    .get(job_id)
                    .filter(|job| job.state == TranscodeJobState::Assembling)
                else {
                    return Ok(());
                };
                join_bytes(job)
            };
            let (short, freed) = {
                let _check = queue.scratch_check.lock().await;
                let freed = queue.scratch_waits().freed;
                let short = self.transcode_scratch_short(scratch, need, None).await;
                if short.is_none() {
                    reservation = Some(ScratchReservation::take(&queue, job_id, need));
                }
                (short, freed)
            };
            let mut state = queue.state.lock().await;
            let Some(job) = state
                .jobs
                .get(job_id)
                .filter(|job| job.state == TranscodeJobState::Assembling)
                .cloned()
            else {
                return Ok(());
            };
            self.note_transcode_scratch_wait(&mut state, job, short)
                .await?;
            if short.is_some() {
                drop(state);
                self.wait_for_transcode_scratch(job_id.to_string(), freed);
                return Ok(());
            }
        }
        let (request, leftover, bytes) = {
            let mut state = queue.state.lock().await;
            let Some(job) = state.jobs.get(job_id).cloned() else {
                return Ok(());
            };
            if job.state != TranscodeJobState::Assembling {
                return Ok(());
            }
            // Scryer is shutting down: the join waits for the next start,
            // which takes it up with nothing recorded of it here.
            if queue.stopping.load(std::sync::atomic::Ordering::SeqCst) {
                return Ok(());
            }
            if !assembler.available() {
                return self.note_assembly_unavailable(&mut state, job).await;
            }
            let segments: Vec<PathBuf> = job
                .ledger
                .held_segments()
                .iter()
                .map(|piece| PathBuf::from(&piece.path))
                .collect();
            let side = resume::assembly_sides(&job);
            let output = segments
                .first()
                .or(side.first().map(|side| &side.path))
                .and_then(|path| path.parent())
                .map(|dir| dir.join(format!("r{}-joined.mkv", job.run)));
            let Some(output) = output else {
                return self
                    .end_transcode_job(
                        &mut state,
                        job_id,
                        TranscodeJobState::Failed,
                        Some(refusal::JobReason::AssemblyFailed.into()),
                        Vec::new(),
                        None,
                        "the transcode has no pieces to join",
                    )
                    .await;
            };
            // A join this run began before a restart, and that never stored
            // its file's digest, left at most a partial file at this path:
            // the join's own output, removed before it is written again.
            let output_text = output.to_string_lossy().into_owned();
            let leftover = (job.output_blake3.is_none()
                && job.output_path.as_deref() == Some(output_text.as_str()))
            .then(|| output_text.clone());
            // Recorded before the join writes it, so a cancel meanwhile
            // deletes it by this exact path.
            let mut job = job;
            job.output_path = Some(output_text);
            let request = AssemblyRequest {
                check: output_check::assembly_check(&job),
                job_id: job.id.clone(),
                video_segments: segments,
                video_turn: job.plan.video.as_ref().and_then(|video| video.turn),
                metadata: (side.is_empty() && job.plan.join_reads_source_metadata()).then(|| {
                    match worker_title::encoded_title(&job) {
                        Some(disc) => AssemblyMetadata::Chapters(disc.chapters.clone()),
                        None => AssemblyMetadata::File {
                            source: PathBuf::from(&job.source_path),
                            attachments: job.plan.attachments > 0,
                        },
                    }
                }),
                side,
                side_tracks: u32::try_from(job.plan.tracks.len()).unwrap_or(u32::MAX),
                output,
            };
            let bytes = join_bytes(&job);
            self.store_transcode_job(&mut state, job).await?;
            (request, leftover, bytes)
        };
        // Removed with the lock released, and before the join writes there.
        if let Some(leftover) = leftover {
            remove_scratch_file(self.transcode_scratch(), job_id, &leftover).await;
        }
        let output = request.output.clone();
        // The joined file is about as large as its pieces.
        let progress = JoinProgress::new(bytes, bytes);
        let result = self
            .show_join_progress(
                job_id,
                TranscodePhase::Assembling,
                &progress,
                assembler.assemble(request, progress.clone()),
            )
            .await;
        // The join has written what it will: scratch's free space shows it.
        drop(reservation);
        let mut state = queue.state.lock().await;
        let Some(mut job) = state
            .jobs
            .get(job_id)
            .cloned()
            .filter(|job| job.state == TranscodeJobState::Assembling)
        else {
            // Cancelled meanwhile: the join's output is this job's own file.
            self.tidy_scratch(Tidy::File {
                job_id: job_id.to_string(),
                path: output.to_string_lossy().into_owned(),
            });
            return Ok(());
        };
        match result {
            Ok(file) => {
                if let Some(facts) = output_check::output_mismatch(&job, &file) {
                    return self
                        .end_transcode_job(
                            &mut state,
                            job_id,
                            TranscodeJobState::Failed,
                            Some(refusal::JobReason::OutputTrackMismatch.into()),
                            facts,
                            None,
                            "the joined file's tracks do not match the source",
                        )
                        .await;
                }
                // Still open: the joined file is verified and placed next.
                // Its digest is stored before any piece is deleted, so a stop
                // between the two leaves a job with its output recorded.
                job.output_size = Some(file.size);
                job.output_blake3 = Some(file.blake3);
                job.reason = None;
                self.store_transcode_job(&mut state, job.clone()).await?;
                if !job.ledger.pieces.is_empty() {
                    self.discard_pieces(&mut job, Some(u32::MAX));
                    self.store_transcode_job(&mut state, job).await?;
                }
                drop(state);
                info!(job_id, "assembled a transcode job");
                self.place_transcode_job(job_id, PlacementMode::Place).await
            }
            Err(failure) => {
                let facts = failure
                    .code
                    .map(|code| vec![RefusalFact::new(refusal::JOIN_REASON_FACT, code.code())])
                    .unwrap_or_default();
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::AssemblyFailed.into()),
                    facts,
                    bounded_detail(&failure.detail),
                    "joining the transcode's pieces failed",
                )
                .await
            }
        }
    }

    /// Wait for `join`, showing `progress` on the job's run as it goes: at
    /// its start, then at most every [`JOIN_PROGRESS_EVERY`] and only when it
    /// moved, and once more at the end. The join counts on its own and is
    /// never held up by this. Nothing is stored: a join a restart interrupts
    /// starts again.
    async fn show_join_progress<T>(
        &self,
        job_id: &str,
        phase: TranscodePhase,
        progress: &JoinProgress,
        join: impl Future<Output = T>,
    ) -> T {
        tokio::pin!(join);
        let mut looks = tokio::time::interval(self.transcode_queue().join_progress_every());
        looks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut shown = None;
        loop {
            // Neither loses anything when the other is ready first: the join
            // stays pinned here, and a look not taken is taken later.
            let ended = tokio::select! {
                ended = &mut join => Some(ended),
                _ = looks.tick() => None,
            };
            let done = progress.done();
            if shown != Some(done) {
                shown = Some(done);
                self.note_join_progress(job_id, phase, done, progress.total())
                    .await;
            }
            if let Some(ended) = ended {
                return ended;
            }
        }
    }

    /// Show how far a job's join or append is while the job is still at it,
    /// and tell the import it is of, at the rate its copies are told.
    async fn note_join_progress(&self, job_id: &str, phase: TranscodePhase, done: u64, total: u64) {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let Some(job) = state
            .jobs
            .get(job_id)
            .filter(|job| job.state == TranscodeJobState::Assembling)
        else {
            return;
        };
        let import_id = job.subject.import_id().map(str::to_string);
        if let Some(run) = state.runs.get_mut(job_id) {
            run.show_progress(byte_progress(phase, done, total)).await;
        }
        if let Some(import_id) = import_id
            && state.tells_copy_progress(&import_id, Instant::now())
        {
            self.announce_optical_import_of(&import_id).await;
        }
    }

    /// The job's pieces are in and this build cannot join them: it waits in
    /// [`TranscodeJobState::Assembling`] for a build that can.
    async fn note_assembly_unavailable(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
    ) -> AppResult<()> {
        let job_id = job.id.clone();
        job.reason = Some(refusal::JobReason::AssemblyUnavailable.into());
        self.store_transcode_job(state, job).await?;
        if let Some(mut run) = state.runs.remove(&job_id) {
            run.update_activity(|activity| {
                activity.outcome_reason =
                    Some(refusal::JobReason::AssemblyUnavailable.code().to_string());
            })
            .await;
            run.finish(JobRunOutcome::Finished {
                summary_text: Some(
                    "Every piece is in; this build cannot join them yet.".to_string(),
                ),
                summary_json: None,
                library_scan_progress: None,
                status: Some(JobRunStatus::Warning),
            })
            .await?;
        }
        Ok(())
    }

    /// Add a disc job's copied play item to its title's file. The first
    /// item waits for scratch room for the whole title, which the job holds
    /// until its title is copied or it ends. After an item the
    /// job queues for the next one; after the last the title is copied.
    /// A DVD title keeps each item's piece instead, and once every item is
    /// copied appends them all, the tracks each carries by stream id.
    /// Each item's clip is held to its record once: a clip that is gone or
    /// another file ends the job. Nothing here writes the disc.
    async fn append_disc_piece(&self, job_id: &str) -> AppResult<()> {
        let assembler = self.services.config.transcode_assembler.clone();
        let queue = self.transcode_queue();
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            let mut state = queue.state.lock().await;
            return self
                .end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::DiscAppendFailed.into()),
                    Vec::new(),
                    None,
                    "a disc's title is copied into Scryer's scratch, and none is set",
                )
                .await;
        };
        let Some(job) = queue
            .state
            .lock()
            .await
            .jobs
            .get(job_id)
            .cloned()
            .filter(|job| job.state == TranscodeJobState::Assembling && in_remux_stage(job))
        else {
            return Ok(());
        };
        if job.output_blake3.is_some() {
            return self.disc_title_copied(job_id).await;
        }
        let Some(disc) = job.disc.clone() else {
            return Ok(());
        };
        // The first append takes room for the rest of the title and the
        // largest item's piece, or for a DVD title the pieces still to copy
        // and the whole title's file; the job holds it from then on, as
        // `note_disc_scratch` keeps it.
        if !queue.holds_disc_scratch(job_id) && assembler.available() {
            let need = disc.scratch_need();
            let (short, freed) = {
                let _check = queue.scratch_check.lock().await;
                let freed = queue.scratch_waits().freed;
                let short = self.transcode_scratch_short(&scratch, need, None).await;
                if short.is_none() {
                    queue.scratch_waits().disc.insert(job_id.to_string(), need);
                }
                (short, freed)
            };
            let mut state = queue.state.lock().await;
            let Some(job) = state
                .jobs
                .get(job_id)
                .filter(|job| job.state == TranscodeJobState::Assembling)
                .cloned()
            else {
                // A job that ended before its room was taken leaves none.
                if !state.jobs.contains_key(job_id) {
                    queue.release_disc_scratch(job_id);
                }
                return Ok(());
            };
            self.note_transcode_scratch_wait(&mut state, job, short)
                .await?;
            if short.is_some() {
                drop(state);
                self.wait_for_transcode_scratch(job_id.to_string(), freed);
                return Ok(());
            }
        }
        let dvd = disc.dvd.is_some();
        let item = match dvd {
            true => disc.copied_items().saturating_sub(1),
            false => disc.next_item(),
        };
        if disc.every_item_copied() && !dvd_audio_carried(&disc) {
            let mut state = queue.state.lock().await;
            return self
                .end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::DiscAudioNotCarried.into()),
                    Vec::new(),
                    None,
                    "no play item of the DVD title carries any of its audio",
                )
                .await;
        }
        let (request, progress) =
            {
                let mut state = queue.state.lock().await;
                let Some(mut job) = state.jobs.get(job_id).cloned().filter(|job| {
                    job.state == TranscodeJobState::Assembling && in_remux_stage(job)
                }) else {
                    return Ok(());
                };
                if queue.stopping.load(std::sync::atomic::Ordering::SeqCst) {
                    return Ok(());
                }
                if !assembler.available() {
                    return self.note_assembly_unavailable(&mut state, job).await;
                }
                let [output, record] = super::disc::title_files(&scratch, job_id);
                let output_text = output.to_string_lossy().into_owned();
                // Recorded before the append writes it, so a cancel meanwhile
                // deletes it by this exact path.
                if job.output_path.as_deref() != Some(output_text.as_str()) {
                    job.output_path = Some(output_text);
                    self.store_transcode_job(&mut state, job.clone()).await?;
                }
                let title_pieces = match disc.every_item_copied() {
                    true => match dvd_title_pieces(&job, disc.items.len()) {
                        Some(pieces) => pieces,
                        None => {
                            return self
                                .end_transcode_job(
                                    &mut state,
                                    job_id,
                                    TranscodeJobState::Failed,
                                    Some(refusal::JobReason::DiscAppendFailed.into()),
                                    Vec::new(),
                                    None,
                                    "a play item of the DVD title has no piece kept",
                                )
                                .await;
                        }
                    },
                    false => Vec::new(),
                };
                let progress = append_progress(&job, &disc, item);
                let request = DiscAppendRequest {
                    job_id: job_id.to_string(),
                    piece: job
                        .ledger
                        .side(job.run)
                        .map(|piece| PathBuf::from(&piece.path)),
                    title_pieces,
                    disc,
                    item,
                    output,
                    record,
                };
                (request, progress)
            };
        // The item's copy has ended: its clip is held to the record taken
        // when the job was queued before its piece is added.
        let (held, at) = (request.disc.clone(), request.item);
        let fit = tokio::task::spawn_blocking(move || {
            held.item_clip_fit_blocking(&crate::disk::Disk::process(), at)
        })
        .await
        .unwrap_or_else(|error| crate::disk::Fit::Unread(error.to_string()));
        if dvd && !request.disc.every_item_copied() && matches!(fit, crate::disk::Fit::Fits) {
            // The piece is kept for the title; the next item is copied.
            let mut state = queue.state.lock().await;
            if !state.jobs.get(job_id).is_some_and(|job| {
                job.state == TranscodeJobState::Assembling && in_remux_stage(job)
            }) {
                return Ok(());
            }
            info!(job_id, item, "kept the piece of a DVD title's play item");
            return self
                .requeue_transcode_job_for(&mut state, job_id, false, None)
                .await;
        }
        let result = match fit {
            crate::disk::Fit::Fits => Some(
                self.show_join_progress(
                    job_id,
                    TranscodePhase::Appending,
                    &progress,
                    assembler.append_disc(request, progress.clone()),
                )
                .await,
            ),
            crate::disk::Fit::Moved | crate::disk::Fit::Gone => None,
            crate::disk::Fit::Unread(detail) => Some(Err(DiscAppendFailure {
                fault: DiscAppendFault::Other,
                code: None,
                track: None,
                detail: format!("reading a disc's clip: {detail}"),
            })),
        };
        let mut state = queue.state.lock().await;
        let Some(mut job) = state
            .jobs
            .get(job_id)
            .cloned()
            .filter(|job| job.state == TranscodeJobState::Assembling && in_remux_stage(job))
        else {
            // Ended meanwhile: its end removed the title's file.
            return Ok(());
        };
        let item_fact = RefusalFact::new(refusal::DISC_ITEM_FACT, item.to_string());
        match result {
            None => {
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::DiscSourceChanged.into()),
                    vec![item_fact],
                    None,
                    "a clip of the disc is gone or no longer the file it was",
                )
                .await
            }
            Some(Ok(DiscAppended::Appended { next })) => {
                // The item is in the title's file: its piece is not needed.
                self.discard_pieces(&mut job, Some(u32::MAX));
                if let Some(disc) = job.disc.as_mut() {
                    disc.appended = u32::try_from(next).unwrap_or(u32::MAX);
                }
                self.store_transcode_job(&mut state, job).await?;
                info!(job_id, item, "added a disc's play item to its title");
                self.requeue_transcode_job_for(&mut state, job_id, false, None)
                    .await
            }
            Some(Ok(DiscAppended::Finished(file))) => {
                // The digest is stored before the piece is deleted, so a
                // stop between the two leaves the copy recorded.
                job.output_size = Some(file.size);
                job.output_blake3 = Some(file.blake3);
                if let Some(disc) = job.disc.as_mut() {
                    disc.appended = u32::try_from(disc.items.len()).unwrap_or(u32::MAX);
                }
                job.reason = None;
                job.reason_facts.clear();
                self.store_transcode_job(&mut state, job.clone()).await?;
                if !job.ledger.pieces.is_empty() {
                    self.discard_pieces(&mut job, Some(u32::MAX));
                    self.store_transcode_job(&mut state, job).await?;
                }
                drop(state);
                info!(job_id, "copied a disc's title");
                self.disc_title_copied(job_id).await
            }
            Some(Err(failure)) => {
                let reason = append_fault_reason(failure.fault);
                let mut facts = vec![item_fact];
                if let Some(track) = failure.track {
                    facts.push(RefusalFact::new(
                        refusal::DISC_TRACK_FACT,
                        track.to_string(),
                    ));
                }
                if let Some(join) = failure.code {
                    facts.push(RefusalFact::new(refusal::JOIN_REASON_FACT, join.code()));
                }
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(reason.into()),
                    facts,
                    bounded_detail(&failure.detail),
                    "adding a disc's play item to its title failed",
                )
                .await
            }
        }
    }

    /// A disc job's title is copied whole into Scryer's scratch. A profile
    /// that encodes video or converts audio goes on to transcode that file as
    /// the job's source; one that only copies has the import place it.
    async fn disc_title_copied(&self, job_id: &str) -> AppResult<()> {
        let queue = self.transcode_queue();
        let Some(job) = queue
            .state
            .lock()
            .await
            .jobs
            .get(job_id)
            .cloned()
            .filter(|job| {
                job.state == TranscodeJobState::Assembling
                    && in_remux_stage(job)
                    && job.output_blake3.is_some()
            })
        else {
            return Ok(());
        };
        // The title is planned from the profile as it stood when the job
        // was queued: an edit or a deletion since then changes nothing here.
        let profile = job.plan.profile.profile(job.queued_at);
        // A Remux profile's job is the copy alone.
        if profile.kind == crate::transcode_profiles::TranscodeProfileKind::Remux {
            return self.place_transcode_job(job_id, PlacementMode::Place).await;
        }
        if drops_dolby_vision(&job, &profile) {
            let mut state = queue.state.lock().await;
            return self
                .end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::JobReason::DiscDolbyVisionNotCarried.into()),
                    Vec::new(),
                    None,
                    "the profile converts a Dolby Vision disc title's audio and copies its video",
                )
                .await;
        }
        let planned = self.plan_disc_title_encode(&job, &profile).await;
        let mut state = queue.state.lock().await;
        let Some(mut job) = state.jobs.get(job_id).cloned().filter(|job| {
            job.state == TranscodeJobState::Assembling
                && in_remux_stage(job)
                && job.output_blake3.is_some()
        }) else {
            return Ok(());
        };
        let plan = match planned {
            Ok(plan) => plan,
            Err(error) => {
                let reason = known_validation_reason(&error)
                    .unwrap_or(refusal::JobReason::SourceNotAnalyzed.into());
                return self
                    .end_transcode_job(
                        &mut state,
                        job_id,
                        TranscodeJobState::Failed,
                        Some(reason),
                        Vec::new(),
                        bounded_detail(&error.to_string()),
                        "the disc's copied title cannot be transcoded with the profile",
                    )
                    .await;
            }
        };
        let (Some(title), Some(size)) = (job.output_path.take(), job.output_size.take()) else {
            return Ok(());
        };
        job.output_blake3 = None;
        job.source_path = title;
        job.source_size = size;
        job.plan = plan;
        job.confirmed_segments = 0;
        if let Some(disc) = job.disc.as_mut() {
            disc.stage = DiscStage::Encode;
        }
        self.store_transcode_job(&mut state, job).await?;
        info!(
            job_id,
            "a disc job's copied title is queued to be transcoded"
        );
        self.requeue_transcode_job_for(&mut state, job_id, false, None)
            .await
    }

    /// The plan that transcodes a disc job's copied title with `profile`:
    /// the title's file is read once, and planned as any source is.
    async fn plan_disc_title_encode(
        &self,
        job: &TranscodeJob,
        profile: &crate::transcode_profiles::TranscodeProfile,
    ) -> AppResult<plan::TranscodePlan> {
        let title_file = job
            .output_path
            .as_deref()
            .map(PathBuf::from)
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::JobReason::SourceNotAnalyzed,
                    "The disc's copied title has no file.",
                )
            })?;
        let analysis = match self
            .analyze_transcode_file(title_file, source_analysis::QUEUED_ANALYSIS_LIMIT)
            .await?
        {
            crate::MediaAnalysisOutcome::Valid(analysis) => analysis,
            crate::MediaAnalysisOutcome::Unreadable(unreadable) => {
                return Err(AppError::validation_refused_with_facts(
                    refusal::JobReason::SourceUnreadable,
                    "The disc's copied title could not be read.",
                    vec![unreadable.fact()],
                ));
            }
            crate::MediaAnalysisOutcome::NoVideo
            | crate::MediaAnalysisOutcome::Invalid(_)
            | crate::MediaAnalysisOutcome::Inconclusive(_) => {
                return Err(AppError::validation_refused(
                    refusal::JobReason::SourceNotAnalyzed,
                    "The disc's copied title could not be read.",
                ));
            }
        };
        self.plan_disc_title(job, profile, &analysis.details).await
    }

    /// The plan that transcodes a disc job's title with `profile`, its file
    /// read as `details`.
    async fn plan_disc_title(
        &self,
        job: &TranscodeJob,
        profile: &crate::transcode_profiles::TranscodeProfile,
        details: &scryer_media_types::AnalysisDetails,
    ) -> AppResult<plan::TranscodePlan> {
        // The languages to keep were read when the job was queued.
        let keep_languages = &job.plan.keep_languages;
        let signals = self
            .services
            .catalog
            .titles
            .list_title_content_signals(std::slice::from_ref(&job.title_id))
            .await?
            .into_iter()
            .next();
        let mut plan = plan::compose_from(profile, details, None, keep_languages)?;
        plan.content = signals.as_ref().map(classify_title);
        plan.keep_languages = keep_languages.clone();
        Ok(plan)
    }

    /// Place a disc job's finished file through the import it came from.
    /// After a stop in the middle of that, the import is only asked whether
    /// it placed the file. The disc download is kept unless the job was
    /// queued to delete its original, which hands it to the cleanup.
    async fn place_disc_title(
        &self,
        job: &TranscodeJob,
        import_id: &str,
        mode: PlacementMode,
    ) -> Result<Vec<RefusalFact>, super::place::PlacementFailure> {
        use crate::import::workflow::disc_import::{
            DiscImportPlacement, DiscOriginalChoice, SettleRow, complete_disc_import,
            release_placed_disc_download, settle_placed_disc_download,
        };
        let facts = |released: bool| {
            vec![RefusalFact::new(
                refusal::ORIGINAL_FACT,
                if released {
                    refusal::OriginalOutcome::LeftToCleanup.code()
                } else {
                    refusal::OriginalOutcome::Kept.code()
                },
            )]
        };
        let original = DiscOriginalChoice {
            original: job.original,
            quality_profile_id: (job.started_by == JobTriggerSource::QualityProfile)
                .then(|| job.started_by_ref_id.clone())
                .flatten(),
        };
        let disc_title_id = job.subject.disc_title_id().unwrap_or_default();
        if mode == PlacementMode::SettleDead {
            return match self
                .services
                .workflow
                .imports
                .get_import_by_id(import_id)
                .await
            {
                // A read disc has no download: its title placed is all.
                Ok(Some(record))
                    if record.import_type == scryer_domain::ImportType::OpticalDisc =>
                {
                    match crate::import::workflow::disc_import::disc_title_placed(
                        self,
                        import_id,
                        disc_title_id,
                    )
                    .await
                    {
                        Ok(true) => Ok(facts(false)),
                        Ok(false) => Err(died_while_placing(None)),
                        Err(error) => Err(died_while_placing(Some(error.to_string()))),
                    }
                }
                Ok(Some(record)) if record.status == scryer_domain::ImportStatus::Completed => {
                    // Scryer may have stopped before the download's row was
                    // told; telling it again changes nothing once it was.
                    let released = release_placed_disc_download(self, import_id, &original).await;
                    settle_placed_disc_download(self, import_id, SettleRow::Later).await;
                    Ok(facts(released))
                }
                Ok(_) => Err(died_while_placing(None)),
                Err(error) => Err(died_while_placing(Some(error.to_string()))),
            };
        }
        let Some(output) = job.output_path.as_deref().map(PathBuf::from) else {
            return Err(super::place::PlacementFailure {
                code: refusal::JobReason::PlacementFailed,
                facts: Vec::new(),
                detail: None,
                message: "the disc's title has no file to place",
                retry: None,
            });
        };
        let expected = super::place::expected_dolby_vision(job);
        let was_encoded = job
            .disc
            .as_ref()
            .is_some_and(|disc| disc.stage == DiscStage::Encode);
        let mut encoded = None;
        if expected.is_some() || was_encoded {
            // A file that cannot be read is left to the import, which reads
            // it again and rejects it with its own reason.
            if let Ok(
                crate::MediaAnalysisOutcome::Valid(analysis)
                | crate::MediaAnalysisOutcome::Inconclusive(analysis),
            ) = self
                .analyze_transcode_file(output.clone(), source_analysis::QUEUED_ANALYSIS_LIMIT)
                .await
            {
                if expected.is_some() {
                    super::place::dolby_vision_kept(expected, analysis.dovi_profile)?;
                }
                encoded = was_encoded.then(|| analysis.derived_labels());
            }
        }
        match complete_disc_import(
            self,
            import_id,
            disc_title_id,
            &job.title_id,
            &output,
            job.disc.as_ref(),
            encoded.as_ref(),
            &original,
        )
        .await
        {
            Ok(DiscImportPlacement::Placed { released }) => Ok(facts(released)),
            Ok(DiscImportPlacement::NotPlaced(result)) => Err(super::place::PlacementFailure {
                // A copy that failed for want of space or on the volume may
                // pass; any other answer of the import is its verdict.
                retry: result
                    .reason_code
                    .as_deref()
                    .and_then(crate::ImportReason::parse)
                    .filter(|reason| {
                        matches!(
                            reason,
                            crate::ImportReason::DiskFull | crate::ImportReason::IoFailed
                        )
                    })
                    .map(|reason| super::place::PlacementRetry {
                        cause: Some(reason.code().to_string()),
                        out_of_space: reason == crate::ImportReason::DiskFull,
                    }),
                code: refusal::JobReason::OutputRejected,
                facts: result
                    .reason_code
                    .clone()
                    .or_else(|| {
                        result
                            .skip_reason
                            .as_ref()
                            .map(|reason| reason.as_str().to_string())
                    })
                    .map(|reason| vec![RefusalFact::new(refusal::IMPORT_REASON_FACT, reason)])
                    .unwrap_or_default(),
                detail: result.error_message.clone(),
                message: "the import did not place the disc's title",
            }),
            Err(error) => Err(super::place::PlacementFailure {
                code: refusal::JobReason::PlacementFailed,
                facts: Vec::new(),
                detail: Some(error.to_string()),
                message: "placing the disc's title through its import failed",
                retry: super::place::placement_error_may_pass(&error).then(|| {
                    super::place::PlacementRetry {
                        cause: error.reason().map(str::to_string),
                        out_of_space: crate::ImportReason::of(&error)
                            == Some(crate::ImportReason::DiskFull),
                    }
                }),
            }),
        }
    }

    /// Verify a joined job's file and place it in the library. The job stays
    /// open while it is placed; it ends placed, or failed with the original
    /// left as it was. A job that ended meanwhile is left as it ended.
    async fn place_transcode_job(&self, job_id: &str, mode: PlacementMode) -> AppResult<()> {
        let queue = self.transcode_queue();
        let job = {
            let mut state = queue.state.lock().await;
            let Some(job) = state.jobs.get(job_id).cloned().filter(|job| {
                job.state == TranscodeJobState::Assembling && job.output_blake3.is_some()
            }) else {
                if mode == PlacementMode::SettleDead {
                    state.placing.remove(job_id);
                    state.settling.remove(job_id);
                }
                return Ok(());
            };
            // Scryer is shutting down: nothing is placed from now on. The
            // shutdown marks the job under this lock, before or after this
            // check, so the next start places it; a waiting one keeps its
            // wait.
            if mode == PlacementMode::Place
                && queue.stopping.load(std::sync::atomic::Ordering::SeqCst)
            {
                #[cfg(test)]
                {
                    queue.scratch_waits().placements_stopped += 1;
                }
                return Ok(());
            }
            let job = self.begin_placement_retry(&mut state, job).await?;
            state.placing.insert(job_id.to_string());
            if let Some(run) = state.runs.get_mut(job_id) {
                run.update_activity(|activity| {
                    activity.runs_on = JobRunsOn::Scryer;
                    activity.progress = JobRunProgress {
                        phase: Some(TranscodePhase::Placing.code().to_string()),
                        ..JobRunProgress::default()
                    };
                })
                .await;
            }
            job
        };
        #[cfg(test)]
        self.pass_placement_gate().await;
        let request = super::place::PlacementRequest::of(&job);
        let result = match (mode, job.subject.import_id()) {
            (_, Some(import_id)) => self.place_disc_title(&job, import_id, mode).await,
            (PlacementMode::Place, None) => super::place::place_transcode_output(self, &request)
                .await
                .map(|placed| placed.facts()),
            (PlacementMode::SettleDead, None) => {
                // A check that could not be made counts as not found; why
                // it could not stays in the job's detail.
                let found = match super::place::earlier_run_placed(self, &request).await {
                    Ok(Some(placed)) => Ok(placed),
                    Ok(None) => Err(None),
                    Err(failure) => Err(Some(
                        failure
                            .detail
                            .unwrap_or_else(|| failure.message.to_string()),
                    )),
                };
                found
                    .map(|placed| placed.facts())
                    .map_err(died_while_placing)
            }
        };
        // Read before the lock: the room a failure that may pass waits for.
        let room = match &result {
            Err(failure) if failure.retry.is_some() => Some(self.placement_room(&job).await),
            _ => None,
        };
        let mut state = queue.state.lock().await;
        state.placing.remove(job_id);
        state.settling.remove(job_id);
        let Some(mut job) = state
            .jobs
            .get(job_id)
            .cloned()
            .filter(|job| job.state == TranscodeJobState::Assembling)
        else {
            if let Ok(facts) = &result {
                warn!(
                    job_id,
                    ?facts,
                    "a transcode job ended while its file was placed; the placed file stays"
                );
            }
            return Ok(());
        };
        match result {
            Ok(facts) => {
                let id = || job_id.to_string();
                let imports_own = output_is_the_imports(&job);
                if let Some(output) = job.output_path.take().filter(|_| !imports_own) {
                    self.tidy_scratch(Tidy::File {
                        job_id: id(),
                        path: output,
                    });
                }
                if job.disc.is_some() {
                    self.tidy_scratch(Tidy::DiscTitle { job_id: id() });
                }
                // A placed job's runs are over; what an earlier one that died
                // left goes with them.
                self.tidy_scratch(Tidy::EndedRuns { job_id: id() });
                self.tidy_scratch(Tidy::EmptyFolder { job_id: id() });
                job.state = TranscodeJobState::Placed;
                job.placement_settle = false;
                job.reason = None;
                job.reason_facts = facts;
                job.finished_at = Some(Utc::now());
                self.store_transcode_job(&mut state, job).await?;
                if let Some(run) = state.runs.remove(job_id) {
                    run.finish(JobRunOutcome::Finished {
                        summary_text: None,
                        summary_json: None,
                        library_scan_progress: None,
                        status: None,
                    })
                    .await?;
                }
                self.transcode_queue().ring();
                Ok(())
            }
            Err(failure) => match room {
                Some(room) => self.wait_to_place(&mut state, job, failure, room).await,
                None => {
                    self.end_transcode_job(
                        &mut state,
                        job_id,
                        TranscodeJobState::Failed,
                        Some(failure.code.into()),
                        failure.facts,
                        failure.detail.as_deref().and_then(bounded_detail),
                        failure.message,
                    )
                    .await
                }
            },
        }
    }

    /// Delete failed, refused and cancelled jobs past history retention.
    /// Part of housekeeping.
    pub(crate) async fn purge_ended_transcode_jobs(
        &self,
        keep_forever: bool,
        retention_days: i64,
    ) -> u64 {
        if keep_forever {
            return 0;
        }
        let before = Utc::now() - chrono::Duration::days(retention_days.max(0));
        match self
            .services
            .config
            .transcode_jobs
            .delete_ended_before(before)
            .await
        {
            Ok(purged) => {
                if purged > 0 {
                    info!(
                        purged,
                        "deleted ended transcode jobs past history retention"
                    );
                }
                purged
            }
            Err(error) => {
                warn!(error = %error, "could not delete ended transcode jobs");
                0
            }
        }
    }
}

/// What a run shows of how its source is read when Scryer gives it out:
/// the mapped source it offered, or why it offered none. Nothing is shown
/// for an executor with no mapping that holds the source.
fn offered_source_read(job: &TranscodeJob) -> Option<JobRunSourceRead> {
    let choice = job.ledger.mapped.as_ref()?;
    if choice.source.is_some() {
        return Some(JobRunSourceRead {
            mode: JobRunSourceMode::Mapped,
            fallback: None,
        });
    }
    choice
        .unavailable
        .as_ref()
        .filter(|reason| {
            reason.known()
                != Some(storage_mappings::refusal::unavailable::MappedSourceReason::NoMapping)
        })
        .map(|reason| JobRunSourceRead {
            mode: JobRunSourceMode::Link,
            fallback: Some(reason.code().to_string()),
        })
}

/// What a run shows of how a pass read its source.
fn source_read_of(used: &TranscodeSourceUse) -> Option<JobRunSourceRead> {
    let mode = match used.mode {
        TranscodeSourceMode::Link if used.fallback.is_none() => return None,
        TranscodeSourceMode::Link => JobRunSourceMode::Link,
        TranscodeSourceMode::Mapped => JobRunSourceMode::Mapped,
        // The worker's own copy of a disc comes over no link and no
        // mapping; the disc's import says where the disc is.
        TranscodeSourceMode::Kept | TranscodeSourceMode::Unknown => return None,
    };
    Some(JobRunSourceRead {
        mode,
        fallback: used.fallback.clone(),
    })
}

/// How a disc copy ended, for a job that ended in `state`. Only a failed,
/// refused or cancelled job ends a copy; any other state is kept by name.
fn disc_copy_end_state(state: TranscodeJobState) -> scryer_domain::DiscCopyEndState {
    use scryer_domain::DiscCopyEndState as End;
    match state {
        TranscodeJobState::Failed => End::Failed,
        TranscodeJobState::Refused => End::Refused,
        TranscodeJobState::Cancelled => End::Cancelled,
        TranscodeJobState::Queued
        | TranscodeJobState::Running
        | TranscodeJobState::Paused
        | TranscodeJobState::Assembling
        | TranscodeJobState::Placed => End::Other(state.as_str().to_string()),
    }
}

/// Whether a start of `job` on `worker_id` still needs its mapped-source
/// choice taken.
fn needs_proof(queue: &TranscodeQueue, job: &TranscodeJob, worker_id: &str) -> bool {
    // A disc read has no source file to reach, and a title made of its
    // worker's own copy of the disc has it there already.
    if local_ffmpeg::is_local(worker_id) || job.optical.is_some() || pinned_worker(job).is_some() {
        return false;
    }
    let kept = job
        .ledger
        .mapped
        .as_ref()
        .is_some_and(|choice| choice.worker_id == worker_id);
    !kept && !queue.has_proof(&(job.id.clone(), worker_id.to_string()))
}

/// The record of the run `job` starts with `pass` on `executor_id`. A run
/// Scryer drives on an SSH host adds its arguments once it has built them; a
/// worker's run, Scryer's own included, takes its arguments and its ffmpeg
/// from the worker's report, and until then says it is awaiting it.
fn transcode_run_record(
    job: &TranscodeJob,
    worker: RecordWorker,
    pass: &TranscodePass,
    check_in: Option<&WorkerCheckIn>,
) -> TranscodeRecord {
    let executor = RecordExecutor::of(&worker.id);
    let encoder = pass.video.as_ref().map(|video| video.encoder);
    let (input, tool) = if executor == RecordExecutor::SshHost {
        (
            EncoderInput::run_by_scryer(pass),
            ToolIdentity::of(executor, encoder, check_in),
        )
    } else {
        (
            EncoderInput::awaiting_report(pass),
            ToolIdentity::of(executor, encoder, None),
        )
    };
    TranscodeRecord::of_run(&job.plan, job.run, pass, input, tool.on_worker(worker))
}

/// The audio languages a profile that keeps the original and preferred
/// languages writes for a title: its original language, then its preferred,
/// optional and required languages, each once, in that order.
fn keep_languages_of(
    title: &scryer_domain::Title,
    languages: crate::settings::runtime::TitleAudioLanguages,
) -> Vec<String> {
    let mut keep: Vec<String> = Vec::new();
    let original = crate::audio_requirements::known_original_language(
        title.language.as_deref(),
        title.country.as_deref(),
    );
    for language in original
        .into_iter()
        .chain(languages.preferences.preferred)
        .chain(languages.preferences.optional)
        .chain(languages.required)
    {
        if !keep.contains(&language) {
            keep.push(language);
        }
    }
    keep
}

/// Whether `profile` keeps the original and the user's audio languages, so
/// a plan needs them for the file's title.
fn keeps_user_languages(profile: &crate::transcode_profiles::TranscodeProfile) -> bool {
    matches!(
        profile.audio.as_ref().map(|audio| audio.languages),
        Some(crate::transcode_profiles::TranscodeAudioLanguages::OriginalAndUser)
    )
}

/// A title's content type, for the tuning table.
fn classify_title(
    signals: &TitleContentSignals,
) -> crate::transcoding::content::ContentClassification {
    crate::transcoding::content::classify(signals.signals())
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    /// A scratch folder that is not there yet is made, then measured,
    /// instead of failing the read.
    #[tokio::test]
    async fn the_free_space_of_a_missing_scratch_folder_is_read_once_it_is_made() {
        let root = tempfile::tempdir().expect("root");
        let scratch = root.path().join("transcode-scratch");
        let free = super::scratch_free_bytes(&scratch, StdDuration::from_secs(30))
            .await
            .expect("measured");
        assert!(free > 0);
        assert!(scratch.is_dir());
    }

    /// The progress of an import's copies is told at most once an interval,
    /// apart from every other import's, and an import long told is forgotten.
    #[test]
    fn the_progress_of_an_imports_copies_is_told_once_an_interval() {
        let mut state = super::QueueState::default();
        let start = std::time::Instant::now();
        let at = |seconds| start + StdDuration::from_secs(seconds);
        assert!(state.tells_copy_progress("one", at(0)));
        assert!(!state.tells_copy_progress("one", at(9)));
        assert!(state.tells_copy_progress("two", at(9)));
        assert!(state.tells_copy_progress("one", at(10)));
        assert!(state.tells_copy_progress("three", at(60)));
        assert_eq!(state.copy_progress_told.len(), 1);
    }

    #[test]
    fn only_names_runs_build_are_run_pieces() {
        for name in [
            "r1-side.part",
            "r1-side.mkv",
            "r12-v0.part",
            "r3-v104.mkv",
            "r2-joined.mkv",
            "r1-d0.part",
            "r4-d17.disc",
        ] {
            assert!(super::is_run_piece_name(name), "{name}");
        }
        for name in [
            "r-side.part",
            "rx-side.part",
            "r1-side",
            "r1-side.part.bak",
            "r1-v.part",
            "r1-vx.part",
            "r1-joined.part",
            "title.mkv",
            "run-1",
            "operator-notes.txt",
            "R1-side.part",
            "r1-d.disc",
            "r1-dx.part",
            "r1-side.disc",
            "r1-v0.disc",
            "r1-d0.m2ts",
        ] {
            assert!(!super::is_run_piece_name(name), "{name}");
        }
    }

    use super::*;

    #[test]
    fn progress_is_encoded_time_over_the_source_duration() {
        // A source of 1 h 30 min 0.4 s counts to 5401 whole seconds.
        let duration = Some(5_400_400_000);
        assert_eq!(
            encoded_progress(0, duration),
            EncodedProgress {
                done: 0,
                total: Some(5401)
            }
        );
        assert_eq!(
            encoded_progress(754_999_999, duration),
            EncodedProgress {
                done: 754,
                total: Some(5401)
            }
        );
        // The pass has written the whole duration but not ended: never
        // complete until it does.
        assert_eq!(
            encoded_progress(5_400_400_000, duration),
            EncodedProgress {
                done: 5400,
                total: Some(5401)
            }
        );
        // A late timestamp past the analysed duration stays below the total.
        assert_eq!(
            encoded_progress(9_000_000_000, duration),
            EncodedProgress {
                done: 5400,
                total: Some(5401)
            }
        );
        // A source shorter than a second.
        assert_eq!(
            encoded_progress(400_000, Some(400_000)),
            EncodedProgress {
                done: 0,
                total: Some(1)
            }
        );
    }

    #[test]
    fn progress_with_no_known_duration_has_no_total() {
        assert_eq!(
            encoded_progress(61_500_000, None),
            EncodedProgress {
                done: 61,
                total: None
            }
        );
        assert_eq!(
            encoded_progress(61_500_000, Some(0)),
            EncodedProgress {
                done: 61,
                total: None
            }
        );
    }

    #[test]
    fn reading_the_end_of_the_source_early_leaves_progress_early() {
        // ffmpeg seeks to the end of the source to read its index while it
        // has encoded 12 s of a 2 h source. Progress is made of the encoded
        // time the worker reports, so the read position does not move it.
        let progress = encoded_progress(12_250_000, Some(7_200_000_000));
        assert_eq!(
            progress,
            EncodedProgress {
                done: 12,
                total: Some(7200)
            }
        );
    }

    #[test]
    fn the_rate_is_media_seconds_per_second_and_restarts_with_a_run() {
        let start = Instant::now();
        let first = next_mark(None, start, 0);
        assert_eq!(
            first,
            ProgressMark {
                at: start,
                done: 0,
                rate: None
            }
        );
        // Within the interval the reading stands.
        let soon = start + RATE_INTERVAL / 2;
        assert_eq!(next_mark(Some(first), soon, 3_000_000), first);
        // 60 s of media in 40 s of wall time is 1.5 seconds per second.
        let later = start + StdDuration::from_secs(40);
        let second = next_mark(Some(first), later, 60_000_000);
        assert_eq!(
            second,
            ProgressMark {
                at: later,
                done: 60_000_000,
                rate: Some(1.5)
            }
        );
        // A new run starts from the source's start again: no rate yet.
        let after = later + StdDuration::from_secs(40);
        assert_eq!(
            next_mark(Some(second), after, 1_000_000),
            ProgressMark {
                at: after,
                done: 1_000_000,
                rate: None
            }
        );
    }

    #[test]
    fn every_named_pass_end_is_a_code_a_pass_can_fail_with() {
        use scryer_transcode_link::messages::PassEnd;
        for end in NAMED_PASS_ENDS {
            assert!(PassEnd::ALL.contains(end), "{end:?}");
            assert!(
                ![
                    PassEnd::PassDone,
                    PassEnd::PassRefused,
                    PassEnd::PassCancelled,
                    PassEnd::PassNotHeld,
                    PassEnd::Unknown
                ]
                .contains(end),
                "{end:?} does not fail a job"
            );
        }
    }

    #[test]
    fn the_named_guards_keep_their_codes() {
        for code in ["GUARD_BIT_DEPTH", "GUARD_FILTER", "GUARD_SUBTITLE"] {
            let guard = TranscodePassGuard::of(code.to_string());
            assert!(!matches!(guard, TranscodePassGuard::Other(_)), "{code}");
            assert_eq!(guard.code(), code);
            assert_eq!(named_guard(&guard), Some(code));
        }
        let other = TranscodePassGuard::of("GUARD_SYNTHETIC".to_string());
        assert_eq!(
            other,
            TranscodePassGuard::Other("GUARD_SYNTHETIC".to_string())
        );
        assert_eq!(other.code(), "GUARD_SYNTHETIC");
        assert_eq!(named_guard(&other), None);
    }

    #[test]
    fn a_job_that_leaves_the_order_hides_none_behind_it() {
        let order = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
        // "a" was at 0 and left: "b" is there now.
        assert_eq!(index_after(&order(&["b", "c"]), 1, "a"), 0);
        // The last one left, and there is no other.
        assert_eq!(index_after(&order(&[]), 1, "a"), 0);
        // It is still there, so the one after it is next.
        assert_eq!(index_after(&order(&["a", "b"]), 1, "a"), 1);
    }

    #[test]
    fn a_job_that_kept_failing_shows_how_its_last_pass_ended() {
        let facts = |end: &str| {
            vec![
                RefusalFact::new(refusal::PASS_END_FACT, end),
                RefusalFact::new(refusal::MAX_RUNS_FACT, "3"),
            ]
        };
        assert_eq!(
            run_outcome_reason(
                Some(refusal::JobReason::PassFailed.into()),
                &facts("PASS_STALLED")
            ),
            Some("PASS_STALLED")
        );
        assert_eq!(
            run_outcome_reason(
                Some(refusal::JobReason::PassFailed.into()),
                &facts("PASS_FIELD_SCAN_TIMED_OUT")
            ),
            Some("PASS_FIELD_SCAN_TIMED_OUT")
        );
        // An end Activity does not name, a newer worker's, shows the reason.
        assert_eq!(
            run_outcome_reason(
                Some(refusal::JobReason::PassFailed.into()),
                &facts("PASS_SOMETHING_NEW")
            ),
            Some(refusal::JobReason::PassFailed.code())
        );
        // Another reason's pass end is not taken for it.
        assert_eq!(
            run_outcome_reason(
                Some(refusal::JobReason::AttachmentsLost.into()),
                &facts("PASS_STALLED")
            ),
            Some(refusal::JobReason::AttachmentsLost.code())
        );
    }

    #[test]
    fn the_worker_idle_longest_is_chosen_and_a_never_used_one_first() {
        let at =
            |seconds: i64| DateTime::<Utc>::from_timestamp(1_800_000_000 + seconds, 0).unwrap();
        let idle_since = HashMap::from([
            ("worker-a".to_string(), at(30)),
            ("worker-b".to_string(), at(10)),
            ("worker-c".to_string(), at(20)),
        ]);
        let chosen = |ids: &[&'static str]| {
            choose_worker(ids.iter().map(|id| (*id, None)), &idle_since).map(|(id, _)| id)
        };
        assert_eq!(
            chosen(&["worker-a", "worker-b", "worker-c"]),
            Some("worker-b")
        );
        assert_eq!(chosen(&["worker-a", "worker-c"]), Some("worker-c"));
        assert_eq!(
            chosen(&["worker-a", "worker-z", "worker-b"]),
            Some("worker-z"),
            "a worker never given a job counts as idle longest"
        );
        assert_eq!(
            chosen(&["worker-y", "worker-x"]),
            Some("worker-x"),
            "then by id"
        );
        assert_eq!(chosen(&[]), None);
    }

    /// A folder of the test's own under the system's temporary folder.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "scryer-transcode-guard-{name}-{}",
                std::process::id()
            ));
            std::fs::create_dir_all(path.join("scratch").join("job-a")).unwrap();
            std::fs::create_dir_all(path.join("library")).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    async fn only_recorded_files_inside_the_scratch_folder_are_deleted() {
        let folder = Folder::new("delete");
        let scratch = folder.0.join("scratch");
        let piece = scratch.join("job-a").join("r1-v0.mkv");
        let library = folder.0.join("library").join("Synthetic Film (2001).mkv");
        let climbing = scratch.join("job-a").join("..").join("..").join("library");
        let climbing = climbing.join("Synthetic Film (2001).mkv");
        for path in [&piece, &library] {
            std::fs::write(path, b"synthetic").unwrap();
        }

        remove_scratch_file(Some(&scratch), "job-a", &library.to_string_lossy()).await;
        remove_scratch_file(Some(&scratch), "job-a", &climbing.to_string_lossy()).await;
        remove_scratch_file(None, "job-a", &piece.to_string_lossy()).await;
        assert!(library.exists(), "a path outside scratch is kept");
        assert!(
            piece.exists(),
            "nothing is deleted without a scratch folder"
        );

        remove_scratch_file(Some(&scratch), "job-a", &piece.to_string_lossy()).await;
        assert!(!piece.exists());
        assert!(library.exists());
    }

    #[tokio::test]
    async fn an_ended_jobs_folder_goes_only_when_empty_and_its_neighbours_stay() {
        let folder = Folder::new("job-folder");
        let scratch = folder.0.join("scratch");
        let empty_library = folder.0.join("library");
        let busy = scratch.join("job-b");
        let busy_file = busy.join("r1-v0.mkv");
        let sibling = scratch.join("job-c");
        let scratch_file = scratch.join("unrelated.bin");
        let nested = scratch.join("job-a").join("inner");
        std::fs::create_dir_all(&busy).unwrap();
        std::fs::create_dir_all(&sibling).unwrap();
        std::fs::write(&busy_file, b"synthetic").unwrap();
        std::fs::write(&scratch_file, b"synthetic").unwrap();

        remove_empty_job_folder(None, "job-c").await;
        assert!(sibling.exists(), "nothing goes without a scratch folder");
        remove_empty_job_folder(Some(&scratch), "job-b").await;
        assert!(busy_file.exists(), "a folder that holds a file is kept");
        for name in ["../library", "", ".", "job-a/inner", "/"] {
            std::fs::create_dir_all(&nested).unwrap();
            remove_empty_job_folder(Some(&scratch), name).await;
            assert!(empty_library.exists(), "{name:?} climbed out of scratch");
            assert!(nested.exists(), "{name:?} is not a direct child");
            assert!(scratch.exists(), "{name:?} removed the scratch folder");
        }
        std::fs::remove_dir(&nested).unwrap();

        remove_empty_job_folder(Some(&scratch), "job-a").await;
        remove_empty_job_folder(Some(&scratch), "job-missing").await;
        assert!(!scratch.join("job-a").exists(), "the empty folder goes");
        assert!(sibling.exists(), "another job's folder stays");
        assert!(busy_file.exists());
        assert!(scratch_file.exists());
    }

    #[test]
    fn scratch_paths_are_judged_by_whole_components() {
        let root = Path::new("/data/transcode-scratch");
        let inside = |path: &str| inside_transcode_scratch(root, Path::new(path));
        assert!(inside("/data/transcode-scratch/job-a/r1-v0.mkv"));
        assert!(!inside("/data/transcode-scratch"), "the folder itself");
        assert!(!inside("/data/transcode-scratch-other/job-a/r1-v0.mkv"));
        assert!(!inside("/data/transcode-scratch/../library/film.mkv"));
        assert!(!inside("/data/transcode-scratch/job-a/../../film.mkv"));
        assert!(!inside("transcode-scratch/job-a/r1-v0.mkv"), "relative");
        assert!(!inside("/library/film.mkv"));
        assert!(!inside_transcode_scratch(
            Path::new("/data/../transcode-scratch"),
            Path::new("/data/../transcode-scratch/job-a/r1-v0.mkv"),
        ));
    }

    #[test]
    fn a_long_detail_keeps_its_end() {
        let detail = format!("{}tail", "é".repeat(MAX_DETAIL_BYTES));
        let kept = bounded_detail(&detail).unwrap();
        assert!(kept.len() <= MAX_DETAIL_BYTES);
        assert!(kept.ends_with("tail"));
        assert_eq!(bounded_detail("  "), None);
    }
}
