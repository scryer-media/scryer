//! The managed ffmpeg on Scryer's own machine, as a transcode executor.
//!
//! There is one per instance. The dispatcher sees it as one more executor,
//! under the id [`LOCAL_EXECUTOR_ID`], beside the enrolled workers and the SSH
//! hosts, while it is turned on, a managed ffmpeg is installed
//! ([`ManagedFfmpeg`]) and Scryer has a transcode scratch folder; otherwise it
//! does not exist for the queue. It runs one job at a time, under the same
//! schedule and pause switch as every executor. A job given to it runs here,
//! as a task that drives [`run::run_local_pass`] for each of the job's runs
//! and reports each end to the job layer the way an SSH host's runs do.
//!
//! Before its first job, and again whenever the installed ffmpeg changes or a
//! run's end asks for it, the ffmpeg is probed: its version line and its
//! listings, read the way an SSH host's are, stand in for a worker's
//! check-in. Only software encoders are offered.

pub mod install;
pub mod probe;
pub mod refusal;
pub mod release;
pub mod run;

mod binaries;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use futures_util::FutureExt;
use tokio::sync::watch;
use tracing::{info, warn};

pub use binaries::{InMemoryManagedFfmpeg, ManagedFfmpeg, NoManagedFfmpeg};
use probe::{LocalProbe, PROBE_COMMAND_TIMEOUT, probe_local_ffmpeg};
use run::{LocalPass, LocalPassLimits, ScratchSpace, run_local_pass};

use crate::host_tier::HostTier;
use crate::transcoding::jobs::plan::EncoderDepths;
use crate::transcoding::jobs::{
    TranscodePassEnd, TranscodePassOutcome, TranscodeRunAnswer, TranscodeStart, pass_spec,
};
use crate::transcoding::ssh_hosts::dispatch::{JobSink, PROBE_RETRY, SCRATCH_LOW_HOLD};
use crate::transcoding::ssh_hosts::run::HostHold;
use crate::transcoding::threads::ExecutorThreads;
use crate::transcoding::workers::release::WorkerVersionStanding;
use crate::transcoding::workers::{
    FfmpegSource, TranscodeWorker, TranscodeWorkerView, WorkerCheckIn, WorkerEnrolment,
    WorkerStatus,
};
use crate::{AppError, AppResult, AppUseCase, User};

/// The dispatcher's id for the local ffmpeg. Worker ids are UUIDs and SSH
/// hosts' begin with `ssh:`, so it names nothing else.
pub const LOCAL_EXECUTOR_ID: &str = "local";
/// The name the local ffmpeg goes by where executors are listed.
pub const LOCAL_EXECUTOR_NAME: &str = "Scryer";
/// Whether the local ffmpeg takes jobs. Default off.
pub const LOCAL_FFMPEG_ENABLED_KEY: &str = "transcode.local_ffmpeg.enabled";
/// The CPU threads the local ffmpeg gives a pass: `null` for automatic, or a
/// count. Default automatic.
pub const LOCAL_FFMPEG_CPU_THREADS_KEY: &str = "transcode.local_ffmpeg.cpu_threads";

/// Whether a dispatcher id names the local ffmpeg.
pub fn is_local(executor_id: &str) -> bool {
    executor_id == LOCAL_EXECUTOR_ID
}

/// The refusal for storage mappings on the local ffmpeg.
pub fn no_storage_mappings() -> AppError {
    AppError::validation_refused(
        refusal::NO_STORAGE_MAPPINGS,
        "Scryer's own ffmpeg reads each source where Scryer stores it; it takes no storage mappings.",
    )
}

/// Refuse the local ffmpeg on a host of this tier: a small host transcodes
/// on remote workers and SSH hosts only.
pub fn available_on(tier: HostTier) -> AppResult<()> {
    if tier.transcodes_locally() {
        return Ok(());
    }
    Err(AppError::validation_refused(
        refusal::HOST_TOO_SMALL,
        "Scryer's machine is too small to transcode itself; transcodes run on workers and SSH hosts only.",
    ))
}

/// The local ffmpeg's settings, whether this host may run it, and whether a
/// managed ffmpeg is installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalFfmpegSettings {
    pub enabled: bool,
    pub cpu_threads: ExecutorThreads,
    /// `false` on a small host: the local ffmpeg is never offered there.
    pub available: bool,
    pub installed: bool,
}

/// What Scryer knows of its own ffmpeg while it runs. Kept in memory: a
/// restart probes it again before it is given a job.
#[derive(Default)]
pub struct LocalRuns {
    state: std::sync::Mutex<LocalState>,
    /// Installs and updates of the managed ffmpeg.
    pub(crate) install: install::InstallState,
}

#[derive(Default)]
struct LocalState {
    /// The job running, and the switch that cancels it.
    running: Option<(String, watch::Sender<bool>)>,
    /// The last probe, and the ffmpeg it probed.
    probe: Option<LocalProbe>,
    probing: bool,
    /// After a probe that could not run ffmpeg, the next is not taken before
    /// this.
    next_probe_at: Option<Instant>,
    hold: Option<(HostHold, Option<Instant>)>,
    /// An ffmpeg a run stopped that had not ended when the run did; no
    /// other run starts until it has.
    lingering: Option<LingeringFfmpeg>,
    /// When the dispatcher first saw the executor in this process.
    seen_since: Option<DateTime<Utc>>,
    /// The tier a test runs as, in place of the machine's.
    #[cfg(test)]
    tier: Option<HostTier>,
    /// Set by a test: the next run panics once it is ready to start ffmpeg.
    #[cfg(test)]
    panic_runs: bool,
}

/// An ffmpeg a run stopped that had not ended when the run did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LingeringFfmpeg {
    /// When the run ended without it.
    pub since: DateTime<Utc>,
    /// Its process id, while the system has one for it.
    pub pid: Option<u32>,
}

impl LocalState {
    /// Whether the executor is held from new jobs now.
    fn held(&mut self) -> bool {
        if self.lingering.is_some() {
            return true;
        }
        match &self.hold {
            Some((_, Some(until))) if Instant::now() >= *until => {
                self.hold = None;
                false
            }
            Some(_) => true,
            None => false,
        }
    }

    /// The last probe when it passed and probed `path`.
    fn usable_probe(&self, path: &Path) -> Option<&LocalProbe> {
        self.probe
            .as_ref()
            .filter(|probe| probe.ok() && probe.path == path)
    }
}

impl LocalRuns {
    fn with<T>(&self, f: impl FnOnce(&mut LocalState) -> T) -> T {
        f(&mut self
            .state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()))
    }

    /// Cancel the job's run, if it runs here.
    pub fn stop(&self, job_id: &str) {
        self.with(|state| {
            if let Some((running, cancel)) = &state.running
                && running == job_id
            {
                cancel.send_replace(true);
            }
        });
    }

    /// Whether this Scryer runs the job now. A job recorded as running here
    /// with no run in this process (Scryer restarted) is not.
    pub(crate) fn runs(&self, job_id: &str) -> bool {
        self.with(|state| {
            state
                .running
                .as_ref()
                .is_some_and(|(running, _)| running == job_id)
        })
    }

    /// The check-in the last passing probe stands for.
    pub(crate) fn check_in(&self) -> Option<WorkerCheckIn> {
        self.with(|state| {
            let scratch_low = scratch_low_hold(state);
            state
                .probe
                .as_ref()
                .filter(|probe| probe.ok())
                .map(|probe| check_in_of(probe, scratch_low))
        })
    }

    /// The ffmpeg a run stopped that has not ended yet, if any.
    pub(crate) fn lingering(&self) -> Option<LingeringFfmpeg> {
        self.with(|state| state.lingering)
    }

    /// Keep `probe`, one that passed, as the last probe: what a passing
    /// background probe of its ffmpeg does.
    pub(crate) fn passed_probe(&self, probe: LocalProbe) {
        debug_assert!(probe.ok());
        self.with(|state| {
            if state
                .hold
                .as_ref()
                .is_some_and(|(hold, _)| hold.until_probe)
            {
                state.hold = None;
            }
            state.next_probe_at = None;
            state.probe = Some(probe);
        });
    }

    /// The tier of the host Scryer runs on, which decides whether the local
    /// ffmpeg exists at all.
    pub(crate) fn host_tier(&self) -> HostTier {
        #[cfg(test)]
        if let Some(tier) = self.with(|state| state.tier) {
            return tier;
        }
        crate::host_tier::host_tier()
    }

    /// Run as a host of `tier`, for tests.
    #[cfg(test)]
    pub(crate) fn set_host_tier(&self, tier: HostTier) {
        self.with(|state| state.tier = Some(tier));
    }

    /// Keep `probe` as the last probe, as a passing probe would, for tests.
    #[cfg(test)]
    pub(crate) fn set_probe(&self, probe: LocalProbe) {
        self.with(|state| {
            state.hold = None;
            state.next_probe_at = None;
            state.probe = Some(probe);
        });
    }

    /// Make the next run panic before it starts ffmpeg, for tests.
    #[cfg(test)]
    pub(crate) fn panic_next_run(&self) {
        self.with(|state| state.panic_runs = true);
    }

    /// The reason the executor is held, for tests.
    #[cfg(test)]
    pub(crate) fn hold_reason(&self) -> Option<&'static str> {
        self.with(|state| state.hold.as_ref().map(|(hold, _)| hold.reason))
    }
}

fn scratch_low_hold(state: &LocalState) -> bool {
    state.hold.as_ref().is_some_and(|(hold, _)| {
        hold.reason == scryer_transcode_link::messages::PassEnd::PassScratchLow.code()
    })
}

fn check_in_of(probe: &LocalProbe, scratch_low: bool) -> WorkerCheckIn {
    crate::transcoding::ssh_hosts::dispatch::probed_check_in(
        probe.version.as_deref(),
        probe.capabilities.as_deref(),
        FfmpegSource::Bundled,
        scratch_low,
    )
}

/// Scryer's scratch free space, read as the queue reads it.
struct AppScratchSpace;

impl ScratchSpace for AppScratchSpace {
    async fn free_bytes(&self, scratch: &Path) -> Option<u64> {
        match crate::transcoding::jobs::scratch_free_bytes(scratch, SCRATCH_SPACE_READ_TIMEOUT)
            .await
        {
            Ok(free) => Some(free),
            Err(error) => {
                warn!(error = %error, "could not read the transcode scratch's free space");
                None
            }
        }
    }
}

/// How long one read of Scryer's scratch free space may take.
const SCRATCH_SPACE_READ_TIMEOUT: Duration = Duration::from_secs(10);

impl AppUseCase {
    async fn local_ffmpeg_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(LOCAL_FFMPEG_ENABLED_KEY, None)
            .await?
            .unwrap_or(false))
    }

    pub(crate) async fn local_ffmpeg_threads(&self) -> AppResult<ExecutorThreads> {
        Ok(ExecutorThreads::from_stored(
            self.read_setting_i64_value(LOCAL_FFMPEG_CPU_THREADS_KEY, None)
                .await?,
        ))
    }

    fn managed_ffmpeg(&self) -> Option<PathBuf> {
        self.services.config.managed_ffmpeg.active_ffmpeg()
    }

    /// The local ffmpeg's settings.
    pub async fn transcode_local_ffmpeg_settings(
        &self,
        actor: &User,
    ) -> AppResult<LocalFfmpegSettings> {
        self.require_transcode_executor_admin(
            actor,
            &crate::transcoding::executors::ExecutorRef::LocalFfmpeg,
        )
        .await?;
        self.load_local_ffmpeg_settings().await
    }

    async fn load_local_ffmpeg_settings(&self) -> AppResult<LocalFfmpegSettings> {
        Ok(LocalFfmpegSettings {
            enabled: self.local_ffmpeg_enabled().await?,
            cpu_threads: self.local_ffmpeg_threads().await?,
            available: self
                .transcode_queue()
                .local
                .host_tier()
                .transcodes_locally(),
            installed: self.managed_ffmpeg().is_some(),
        })
    }

    /// Turn the local ffmpeg on or off. It may be turned on before a managed
    /// ffmpeg is installed: it takes jobs once one is. It cannot be turned on
    /// on a small host. Turning it off leaves a running job to the
    /// dispatcher, which puts it back in the queue.
    pub async fn set_transcode_local_ffmpeg_enabled(
        &self,
        actor: &User,
        enabled: bool,
    ) -> AppResult<LocalFfmpegSettings> {
        self.require_transcode_executor_admin(
            actor,
            &crate::transcoding::executors::ExecutorRef::LocalFfmpeg,
        )
        .await?;
        if enabled {
            self.ensure_transcoding_allowed()?;
            available_on(self.transcode_queue().local.host_tier())?;
        }
        let value = serde_json::to_string(&enabled)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        self.store_local_ffmpeg_setting(actor, LOCAL_FFMPEG_ENABLED_KEY, value)
            .await?;
        info!(
            enabled,
            "saved whether Scryer's own ffmpeg takes transcode jobs"
        );
        self.load_local_ffmpeg_settings().await
    }

    /// Store the local ffmpeg's thread setting. The caller checks the actor.
    pub(crate) async fn store_local_ffmpeg_threads(
        &self,
        actor: &User,
        threads: ExecutorThreads,
    ) -> AppResult<()> {
        let value = serde_json::to_string(&threads.stored())
            .map_err(|error| AppError::Repository(error.to_string()))?;
        self.store_local_ffmpeg_setting(actor, LOCAL_FFMPEG_CPU_THREADS_KEY, value)
            .await
    }

    async fn store_local_ffmpeg_setting(
        &self,
        actor: &User,
        key: &str,
        value: String,
    ) -> AppResult<()> {
        self.services
            .config
            .settings
            .upsert_global_settings_json(
                crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
                &[(key.to_string(), value)],
                crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
                Some(actor.id.clone()),
            )
            .await?;
        self.ring_transcode_queue();
        self.emit_configuration_changed_event(
            actor,
            "transcode_local_ffmpeg",
            None,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        let _ = self
            .runtime
            .events
            .settings_changed_broadcast
            .send(vec![key.to_string()]);
        Ok(())
    }

    /// The local ffmpeg as the dispatcher sees it, when it exists for the
    /// queue: on a host that is not small, turned on, installed, and with a
    /// scratch folder to write in.
    /// Probes it in the background when it has not been probed, its ffmpeg
    /// changed, or a run's end asks for a probe.
    pub(crate) async fn transcode_local_view_for_dispatch(
        &self,
    ) -> AppResult<Option<TranscodeWorkerView>> {
        let queue = self.transcode_queue();
        if available_on(queue.local.host_tier()).is_err() {
            return Ok(None);
        }
        let Some(path) = self.managed_ffmpeg() else {
            return Ok(None);
        };
        if self.transcode_scratch().is_none() || !self.local_ffmpeg_enabled().await? {
            return Ok(None);
        }
        let threads = self.local_ffmpeg_threads().await?;
        let now = Utc::now();
        let (known, wants_probe, held, seen_since) = queue.local.with(|state| {
            let held = state.held();
            let until_probe = state
                .hold
                .as_ref()
                .is_some_and(|(hold, _)| hold.until_probe);
            let stale = state.probe.as_ref().is_none_or(|probe| {
                probe.path != path || (!probe.ok() && probe.capabilities.is_none())
            });
            let wants_probe = (stale || until_probe)
                && !state.probing
                && state.running.is_none()
                && state.next_probe_at.is_none_or(|at| Instant::now() >= at);
            if wants_probe {
                state.probing = true;
            }
            let scratch_low = scratch_low_hold(state);
            let known = state
                .usable_probe(&path)
                .map(|probe| (check_in_of(probe, scratch_low), probe.capabilities.clone()));
            let seen_since = *state.seen_since.get_or_insert(now);
            (known, wants_probe, held, seen_since)
        });
        if wants_probe {
            self.spawn_local_ffmpeg_probe(path);
        }
        if let Some((_, Some(caps))) = &known {
            queue.note_encoder_depths(
                LOCAL_EXECUTOR_ID,
                EncoderDepths::from_capabilities(&caps.ffmpeg),
            );
        }
        let release = known
            .as_ref()
            .and_then(|(check_in, _)| check_in.ffmpeg.release);
        let takes_jobs = known.is_some() && !held;
        Ok(Some(TranscodeWorkerView {
            worker: TranscodeWorker {
                id: LOCAL_EXECUTOR_ID.to_string(),
                name: LOCAL_EXECUTOR_NAME.to_string(),
                enrolment: WorkerEnrolment::Enrolled,
                enrolment_expires_at: None,
                public_key: None,
                created_at: seen_since,
                revoked_at: None,
                last_heartbeat_at: Some(now),
                worker_version: None,
                protocol_version: None,
                protocol_min_version: None,
                current_run_id: None,
                ffmpeg_release: release,
                ffmpeg_source: FfmpegSource::Bundled,
                check_in: known.map(|(check_in, _)| check_in),
                cpu_threads: threads,
            },
            status: WorkerStatus::Seen,
            standing: WorkerVersionStanding::Current,
            problems: Vec::new(),
            takes_jobs,
            connected: true,
            parked_jobs: Some(0),
            parked_for_failures: queue.worker_parked_for_failures(LOCAL_EXECUTOR_ID),
        }))
    }

    /// Probe the managed ffmpeg in the background. One that passes clears a
    /// hold that waited for a probe; one that could not run ffmpeg is tried
    /// again after [`PROBE_RETRY`].
    fn spawn_local_ffmpeg_probe(&self, path: PathBuf) {
        let app = self.clone();
        tokio::spawn(async move {
            let probe = probe_local_ffmpeg(&path, PROBE_COMMAND_TIMEOUT).await;
            let ok = probe.ok();
            let reason = probe.refused;
            let retry = probe.capabilities.is_none();
            app.transcode_queue().local.with(|state| {
                state.probing = false;
                state.probe = Some(probe);
                if ok {
                    state.hold = None;
                    state.next_probe_at = None;
                } else {
                    // A probe that could not run ffmpeg is taken again later;
                    // one that ran it waits for another ffmpeg.
                    state.next_probe_at = retry.then(|| Instant::now() + PROBE_RETRY);
                    if state
                        .hold
                        .as_ref()
                        .is_some_and(|(hold, _)| hold.until_probe)
                    {
                        state.hold = None;
                    }
                }
            });
            if ok {
                info!(ffmpeg = %path.display(), "Scryer's own ffmpeg is ready for transcode jobs");
                app.ring_transcode_queue();
            } else {
                info!(ffmpeg = %path.display(), reason, "Scryer's own ffmpeg cannot run transcode jobs");
                if retry {
                    // Wake the dispatcher when the probe may be taken again,
                    // not now: a wake now would probe again at once.
                    tokio::time::sleep(PROBE_RETRY).await;
                    app.ring_transcode_queue();
                }
            }
        });
    }

    /// Run a job given to the local ffmpeg, run after run, until the job
    /// layer takes it off.
    pub(crate) fn start_local_transcode_job(&self, start: TranscodeStart) {
        let (cancel, cancelled) = watch::channel(false);
        self.transcode_queue().local.with(|state| {
            if let Some((_, earlier)) = state.running.replace((start.job_id.clone(), cancel)) {
                earlier.send_replace(true);
            }
        });
        let app = self.clone();
        tokio::spawn(async move {
            let job_id = start.job_id.clone();
            // A panic anywhere in the run is caught here, at the task's
            // edge: the job fails while it is still held as running here,
            // so the dispatcher cannot take it for a lost run and start it
            // again, and then the executor is free for the next job. (A
            // build that aborts on panic never gets here: its next start
            // fails the job through the run's stored start.)
            let driven =
                std::panic::AssertUnwindSafe(app.drive_local_transcode_job(start, cancelled))
                    .catch_unwind()
                    .await;
            if let Err(panic) = driven {
                let detail = crate::transcoding::jobs::panic_text(&*panic);
                drop(panic);
                app.driven_transcode_run_panicked(LOCAL_EXECUTOR_ID, &job_id, detail)
                    .await;
                app.transcode_queue().local.with(|state| {
                    if state
                        .running
                        .as_ref()
                        .is_some_and(|(running, _)| *running == job_id)
                    {
                        state.running = None;
                    }
                });
                app.ring_transcode_queue();
            }
        });
    }

    async fn drive_local_transcode_job(
        &self,
        mut start: TranscodeStart,
        mut cancelled: watch::Receiver<bool>,
    ) {
        let job_id = start.job_id.clone();
        loop {
            let (end, hold, lingering) = self.one_local_run(&start, cancelled.clone()).await;
            let outcome = end.outcome;
            if let Some(child) = lingering {
                self.wait_out_lingering_ffmpeg(&job_id, child);
            }
            if let Some(hold) = hold {
                let until = (!hold.until_probe).then(|| Instant::now() + SCRATCH_LOW_HOLD);
                self.transcode_queue()
                    .local
                    .with(|state| state.hold = Some((hold, until)));
            }
            info!(job_id = %job_id, run = start.run, outcome = ?outcome, code = %end.code, "a local transcode run ended");
            let answer = self
                .transcode_pass_ended(LOCAL_EXECUTOR_ID, &job_id, start.run, end)
                .await;
            match answer {
                Ok(TranscodeRunAnswer::Start {
                    job_id: next,
                    run,
                    pass,
                    mapped,
                    source,
                }) if next == job_id && !*cancelled.borrow_and_update() => {
                    start.run = run;
                    start.pass = pass;
                    start.mapped = mapped;
                    start.source = source;
                }
                Ok(_) => break,
                Err(error) => {
                    warn!(job_id = %job_id, error = %error, "could not report a local transcode run's end");
                    break;
                }
            }
        }
        self.transcode_queue().local.with(|state| {
            if state
                .running
                .as_ref()
                .is_some_and(|(running, _)| *running == job_id)
            {
                state.running = None;
            }
        });
        self.ring_transcode_queue();
    }

    /// Hold the executor while `child`, an ffmpeg a run stopped, has not
    /// ended, and free it once it has. Its wait has no bound: the system
    /// ends it when the share it waits on answers or goes for good.
    fn wait_out_lingering_ffmpeg(&self, job_id: &str, mut child: tokio::process::Child) {
        let pid = child.id();
        warn!(job_id = %job_id, pid, "a stopped local ffmpeg has not ended; no other local transcode starts until it does");
        self.transcode_queue().local.with(|state| {
            state.lingering = Some(LingeringFfmpeg {
                since: Utc::now(),
                pid,
            });
        });
        let app = self.clone();
        tokio::spawn(async move {
            let _ = child.wait().await;
            app.transcode_queue()
                .local
                .with(|state| state.lingering = None);
            info!(pid, "a stopped local ffmpeg has ended");
            app.ring_transcode_queue();
        });
    }

    async fn one_local_run(
        &self,
        start: &TranscodeStart,
        cancelled: watch::Receiver<bool>,
    ) -> (
        TranscodePassEnd,
        Option<HostHold>,
        Option<tokio::process::Child>,
    ) {
        let not_held = |reason: &'static str, detail: &str, until_probe: bool| {
            (
                TranscodePassEnd {
                    ran: None,
                    outcome: TranscodePassOutcome::NotHeld,
                    code: reason.to_string(),
                    facts: Vec::new(),
                    guard: None,
                    detail: detail.to_string(),
                    source: None,
                    attachments: None,
                    guard_filter: None,
                    guard_stream: None,
                    exit_code: None,
                },
                Some(HostHold {
                    reason,
                    facts: Vec::new(),
                    until_probe,
                }),
                None,
            )
        };
        if self.transcode_queue().local.lingering().is_some() {
            // The job goes back to the queue; the executor is already held
            // until that ffmpeg ends.
            let (end, _, _) = not_held(
                refusal::STOP_TIMED_OUT,
                "an ffmpeg an earlier run stopped has not ended",
                false,
            );
            return (end, None, None);
        }
        let Some(path) = self.managed_ffmpeg() else {
            return not_held(
                refusal::NOT_INSTALLED,
                "no managed ffmpeg is installed",
                true,
            );
        };
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return not_held(
                refusal::NO_SCRATCH,
                "Scryer has no transcode scratch folder",
                false,
            );
        };
        let probed = self.transcode_queue().local.with(|state| {
            state
                .usable_probe(&path)
                .map(|probe| (probe.version.clone(), probe.capabilities.clone()))
        });
        let Some((version, capabilities)) = probed else {
            return not_held(
                refusal::FFMPEG_CHANGED,
                "the managed ffmpeg changed after it was probed",
                true,
            );
        };
        #[cfg(test)]
        if self
            .transcode_queue()
            .local
            .with(|state| std::mem::take(&mut state.panic_runs))
        {
            panic!("a synthetic panic in a local transcode run");
        }
        let spec = pass_spec::pass_spec(&start.pass);
        let sink = JobSink {
            app: self.clone(),
            executor_id: LOCAL_EXECUTOR_ID.to_string(),
            job_id: start.job_id.clone(),
            run: start.run,
        };
        let result = run_local_pass(
            LocalPass {
                ffmpeg: &path,
                job_id: &start.job_id,
                run: start.run,
                spec: &spec,
                source: &start.source,
                scratch: &scratch,
                ffmpeg_version: version.as_deref(),
                capabilities: capabilities.as_deref(),
            },
            LocalPassLimits {
                scratch_floor: self.services.config.transcode_scratch_floor,
                ..LocalPassLimits::default()
            },
            &sink,
            &AppScratchSpace,
            cancelled,
        )
        .await;
        (result.end, result.hold, result.lingering)
    }
}
