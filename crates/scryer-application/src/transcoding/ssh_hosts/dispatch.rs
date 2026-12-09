//! SSH hosts in the transcode queue.
//!
//! The dispatcher sees each enabled SSH host as one more executor, under the
//! id `ssh:<host id>`, beside the enrolled workers: its last probe stands in
//! for a check-in, and it runs one job at a time. A job given to a host runs
//! here, in Scryer, as a task that drives [`run_ssh_pass`] for each of the
//! job's runs and reports each end to the job layer the way a worker's link
//! does.
//!
//! A host takes no job until it has answered a probe since Scryer started
//! (which also ends an ffmpeg an earlier Scryer left running there, through
//! the host's pid file), nor while a run's end holds it: until its next probe
//! after a lost connection or an ffmpeg that failed before doing any work,
//! and for a while after its scratch fell below the floor.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::Utc;
use tokio::sync::watch;
use tracing::{debug, info, warn};

use super::executor::{ProxySshTranscodeExecutor, SshFfmpegProbe};
use super::host_ops;
use super::run::{FORWARD_RETRY, HostHold, SshPass, SshPassLimits, SshPassSink, run_ssh_pass};
use super::{TranscodeSshHost, readiness, refusal};
use crate::AppUseCase;
use crate::transcoding::jobs::plan::EncoderDepths;
use crate::transcoding::jobs::{
    TranscodePassEnd, TranscodePassOutcome, TranscodePiece, TranscodeRunAnswer, TranscodeStart,
    pass_spec,
};
use crate::transcoding::workers::capabilities::WorkerCapabilities;
use crate::transcoding::workers::check_in::{
    ScratchWriteTest, WorkerDistribution, WorkerFfmpeg, WorkerRuntime,
};
use crate::transcoding::workers::release::WorkerVersionStanding;
use crate::transcoding::workers::{
    FfmpegRelease, FfmpegSource, TranscodeWorker, TranscodeWorkerView, WorkerCheckIn,
    WorkerEnrolment, WorkerStatus,
};

/// The executor ids of SSH hosts begin with this.
pub const SSH_EXECUTOR_PREFIX: &str = "ssh:";

/// How long a host whose scratch fell below the floor is left before it is
/// tried again; its next run reads the space again before it starts.
pub const SCRATCH_LOW_HOLD: Duration = Duration::from_secs(10 * 60);

/// How long after a failed probe a host is probed again.
pub const PROBE_RETRY: Duration = Duration::from_secs(60);

/// The executor id of an SSH host.
pub fn executor_id(host_id: &str) -> String {
    format!("{SSH_EXECUTOR_PREFIX}{host_id}")
}

/// The SSH host an executor id names, if it names one.
pub fn host_of(executor_id: &str) -> Option<&str> {
    executor_id.strip_prefix(SSH_EXECUTOR_PREFIX)
}

/// What Scryer knows of its SSH hosts while it runs. Kept in memory: a
/// restart probes each host again before it is given a job.
#[derive(Default)]
pub struct SshRuns {
    hosts: std::sync::Mutex<HashMap<String, HostState>>,
    /// A floor set in place of [`host_ops::HOST_SCRATCH_FLOOR`].
    scratch_floor: std::sync::Mutex<Option<u64>>,
    /// Set by a test: the next run panics before it connects.
    #[cfg(test)]
    panic_next_run: std::sync::atomic::AtomicBool,
}

#[derive(Default)]
struct HostState {
    /// The job running there, and the switch that cancels it.
    running: Option<(String, watch::Sender<bool>)>,
    hold: Option<(HostHold, Option<Instant>)>,
    /// A probe since Scryer started passed, with the prior-run check.
    ready: bool,
    probing: bool,
    /// After a failed probe, the next is not taken before this.
    next_probe_at: Option<Instant>,
    /// The last probe read, by when it was taken, and what it found.
    probe: Option<KnownProbe>,
    /// The last forward the host could not open, and until when it is given
    /// no job that reads its source over the SSH connection. Cleared when a
    /// forward opens.
    forward: Option<(HostHold, Instant)>,
}

#[derive(Clone)]
struct KnownProbe {
    probed_at: chrono::DateTime<Utc>,
    ok: bool,
    version: Option<String>,
    capabilities: Option<Arc<WorkerCapabilities>>,
}

impl SshRuns {
    fn with<T>(&self, host_id: &str, f: impl FnOnce(&mut HostState) -> T) -> T {
        let mut hosts = self
            .hosts
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        f(hosts.entry(host_id.to_string()).or_default())
    }

    /// Make the next run panic before it connects, for tests.
    #[cfg(test)]
    pub(crate) fn panic_next_run(&self) {
        self.panic_next_run
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// The free space below which a host's scratch takes no run, and a
    /// running one is stopped.
    pub fn scratch_floor(&self) -> u64 {
        self.scratch_floor
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .unwrap_or(host_ops::HOST_SCRATCH_FLOOR)
    }

    /// Cancel the job's run on the host, if it runs there.
    pub fn stop(&self, host_id: &str, job_id: &str) {
        self.with(host_id, |state| {
            if let Some((running, cancel)) = &state.running
                && running == job_id
            {
                cancel.send_replace(true);
            }
        });
    }

    /// Whether the host is held from new jobs now.
    fn held(state: &mut HostState) -> bool {
        match &state.hold {
            Some((_, Some(until))) if Instant::now() >= *until => {
                state.hold = None;
                false
            }
            Some(_) => true,
            None => false,
        }
    }

    /// The check-in the host's last probe stands for.
    pub(crate) fn check_in(&self, host_id: &str) -> Option<WorkerCheckIn> {
        self.with(host_id, |state| {
            state
                .probe
                .as_ref()
                .filter(|probe| probe.ok)
                .map(|probe| check_in_of(probe, false))
        })
    }

    /// Count the host as having passed its probe since start.
    #[cfg(test)]
    pub(crate) fn mark_ready(&self, host_id: &str) {
        self.with(host_id, |state| state.ready = true);
    }

    /// Whether a probe of the host is under way, and the reason it is held.
    #[cfg(test)]
    pub(crate) fn probe_state(&self, host_id: &str) -> (bool, Option<&'static str>) {
        self.with(host_id, |state| {
            (
                state.probing,
                state.hold.as_ref().map(|(hold, _)| hold.reason),
            )
        })
    }

    /// Why the host could not open a forward for reading a source over the
    /// SSH connection, while that stands: from its last probe or run that
    /// tried one, until one opens.
    pub(crate) fn forward_unavailable(&self, host_id: &str) -> Option<HostHold> {
        self.with(host_id, |state| {
            state.forward.as_ref().map(|(hold, _)| hold.clone())
        })
    }

    /// Whether the host is given no job that reads its source over the SSH
    /// connection now. Jobs whose source is mapped there still run.
    pub(crate) fn link_blocked(&self, host_id: &str) -> bool {
        self.with(host_id, |state| {
            state
                .forward
                .as_ref()
                .is_some_and(|(_, retry_at)| Instant::now() < *retry_at)
        })
    }

    /// Record what an operator's probe found about the host's forward, so
    /// the host's source forward and the dispatcher agree after it.
    pub(crate) fn record_forward(&self, host_id: &str, forward: Option<Result<(), HostHold>>) {
        self.with(host_id, |state| Self::note_forward(state, forward));
    }

    /// Record whether a forward opened on the host.
    fn note_forward(state: &mut HostState, forward: Option<Result<(), HostHold>>) {
        match forward {
            Some(Ok(())) => state.forward = None,
            Some(Err(hold)) => state.forward = Some((hold, Instant::now() + FORWARD_RETRY)),
            None => {}
        }
    }

    /// Whether this Scryer runs the job on the host now. A job recorded as
    /// running on a host with no run here (Scryer restarted) is not.
    pub(crate) fn runs(&self, host_id: &str, job_id: &str) -> bool {
        self.with(host_id, |state| {
            state
                .running
                .as_ref()
                .is_some_and(|(running, _)| running == job_id)
        })
    }
}

/// A check-in for the dispatcher, from a host's probe.
fn check_in_of(probe: &KnownProbe, scratch_low: bool) -> WorkerCheckIn {
    probed_check_in(
        probe.version.as_deref(),
        probe.capabilities.as_deref(),
        FfmpegSource::Operator,
        scratch_low,
    )
}

/// A check-in for the dispatcher from an ffmpeg Scryer probed itself: its
/// version line and what its listings said. Hardware is not probed: only
/// software encoders are offered. The pass is built in this build, so every
/// field it reads is known.
pub(crate) fn probed_check_in(
    version: Option<&str>,
    capabilities: Option<&WorkerCapabilities>,
    source: FfmpegSource,
    scratch_low: bool,
) -> WorkerCheckIn {
    let release = version
        .and_then(scryer_transcode_command::FfmpegRelease::from_version_line)
        .map(|release| FfmpegRelease::new(release.major, release.minor));
    let encoders = capabilities
        .map(|caps| {
            caps.ffmpeg
                .encoders
                .iter()
                .map(|codec| codec.name.clone())
                .collect()
        })
        .unwrap_or_default();
    WorkerCheckIn {
        runtime: WorkerRuntime::Native,
        distribution: WorkerDistribution::Unknown,
        scratch_write_test: ScratchWriteTest::Passed,
        scratch_below_floor: scratch_low,
        ffmpeg: WorkerFfmpeg {
            found: true,
            version: version.map(str::to_string),
            release,
            source,
            encoders,
            fork_level: version
                .and_then(scryer_transcode_command::ForkLevel::from_version_line)
                .map(|level| level.0),
        },
        hardware_encoders_passed: Vec::new(),
        hardware_only: false,
        pass_fields: scryer_transcode_command::fields::ALL
            .iter()
            .map(|field| (*field).to_string())
            .collect(),
        ..WorkerCheckIn::default()
    }
}

/// The job layer, as a run Scryer drives (on an SSH host or on its own
/// machine) reports to it.
pub(crate) struct JobSink {
    pub(crate) app: AppUseCase,
    pub(crate) executor_id: String,
    pub(crate) job_id: String,
    /// The job's run this pass belongs to.
    pub(crate) run: u32,
}

#[async_trait]
impl SshPassSink for JobSink {
    async fn encoded_progress(&self, encoded_us: u64) {
        self.app
            .transcode_job_encoded_progress(&self.executor_id, &self.job_id, self.run, encoded_us)
            .await;
    }

    async fn record_piece(&self, piece: TranscodePiece) -> bool {
        match self
            .app
            .record_transcode_piece(&self.executor_id, &self.job_id, piece)
            .await
        {
            Ok(kept) => kept,
            Err(error) => {
                warn!(job_id = %self.job_id, executor_id = %self.executor_id, error = %error, "could not record a piece of a run Scryer drives");
                false
            }
        }
    }

    async fn scratch_room(&self) -> bool {
        self.app.transcode_scratch_room(&self.job_id).await
    }

    fn scratch_floor(&self) -> Option<u64> {
        Some(self.app.transcode_queue().ssh.scratch_floor())
    }

    async fn command_built(&self, arguments: &[String]) {
        self.app
            .record_transcode_arguments(&self.job_id, self.run, arguments.to_vec())
            .await;
    }
}

impl AppUseCase {
    fn ssh_runs(&self) -> Arc<crate::transcoding::jobs::TranscodeQueue> {
        self.transcode_queue()
    }

    /// Set the free space below which an SSH host's scratch takes no run
    /// and a running one is stopped, in place of
    /// [`host_ops::HOST_SCRATCH_FLOOR`], until Scryer restarts. Read before
    /// each probe and each run, and by a running pass at its next space
    /// check. No operator setting reaches it; lab and test harnesses do.
    pub fn set_transcode_ssh_scratch_floor(&self, bytes: u64) {
        *self
            .transcode_queue()
            .ssh
            .scratch_floor
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(bytes);
    }

    pub(crate) fn ssh_executor(&self) -> ProxySshTranscodeExecutor {
        ProxySshTranscodeExecutor::new(self.services.integrations.proxy_configs.clone())
    }

    /// Each enabled SSH host as the dispatcher sees it. Probes a host that
    /// has not answered one since Scryer started, or that a run's end holds
    /// until its next probe, in the background.
    pub(crate) async fn transcode_ssh_views_for_dispatch(
        &self,
    ) -> crate::AppResult<Vec<TranscodeWorkerView>> {
        let hosts: Vec<TranscodeSshHost> = self
            .services
            .config
            .transcode_executors
            .list_ssh_hosts()
            .await?
            .into_iter()
            .filter(|host| host.is_enabled)
            .collect();
        if hosts.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<String> = hosts.iter().map(|host| host.id.clone()).collect();
        let probes = self
            .services
            .config
            .transcode_executors
            .ssh_host_probes(&ids)
            .await?;
        let queue = self.ssh_runs();
        let runs = &queue.ssh;
        // What each host's ffmpeg can do is read again only when its probe
        // changed.
        let stale: Vec<String> = ids
            .iter()
            .filter(|id| {
                probes.get(*id).is_some_and(|probe| {
                    runs.with(id, |state| {
                        state
                            .probe
                            .as_ref()
                            .is_none_or(|known| known.probed_at != probe.probed_at)
                    })
                })
            })
            .cloned()
            .collect();
        let mut capabilities = if stale.is_empty() {
            HashMap::new()
        } else {
            self.services
                .config
                .transcode_executors
                .ssh_host_probe_capabilities(&stale)
                .await?
        };
        let now = Utc::now();
        let mut views = Vec::with_capacity(hosts.len());
        for host in hosts {
            let executor = executor_id(&host.id);
            let probe = probes.get(&host.id);
            let fresh = stale.contains(&host.id);
            let fresh_capabilities = capabilities.remove(&host.id).map(Arc::new);
            let (known, wants_probe, held) = runs.with(&host.id, |state| {
                if fresh && let Some(probe) = probe {
                    state.probe = Some(KnownProbe {
                        probed_at: probe.probed_at,
                        ok: probe.ok(),
                        version: probe.facts.ffmpeg_version.clone(),
                        capabilities: fresh_capabilities,
                    });
                }
                let held = SshRuns::held(state);
                let until_probe = state
                    .hold
                    .as_ref()
                    .is_some_and(|(hold, _)| hold.until_probe);
                let wants_probe = (!state.ready || until_probe)
                    && !state.probing
                    && state.running.is_none()
                    && state.next_probe_at.is_none_or(|at| Instant::now() >= at);
                if wants_probe {
                    state.probing = true;
                }
                let scratch_low = state
                    .hold
                    .as_ref()
                    .is_some_and(|(hold, _)| hold.reason == refusal::SCRATCH_LOW);
                (
                    state
                        .probe
                        .clone()
                        .filter(|probe| probe.ok)
                        .map(|probe| (check_in_of(&probe, scratch_low), probe)),
                    wants_probe,
                    held || !state.ready,
                )
            });
            if wants_probe {
                self.spawn_ssh_host_probe(host.clone());
            }
            if let Some((_, probe)) = &known
                && let Some(caps) = &probe.capabilities
            {
                queue
                    .note_encoder_depths(&executor, EncoderDepths::from_capabilities(&caps.ffmpeg));
            }
            let release = known
                .as_ref()
                .and_then(|(check_in, _)| check_in.ffmpeg.release);
            let takes_jobs = known.is_some() && !held && probe.is_some_and(SshFfmpegProbe::ok);
            views.push(TranscodeWorkerView {
                worker: TranscodeWorker {
                    id: executor.clone(),
                    name: host.name.clone(),
                    enrolment: WorkerEnrolment::Enrolled,
                    enrolment_expires_at: None,
                    public_key: None,
                    created_at: host.created_at,
                    revoked_at: None,
                    last_heartbeat_at: Some(now),
                    worker_version: None,
                    protocol_version: None,
                    protocol_min_version: None,
                    current_run_id: None,
                    ffmpeg_release: release,
                    ffmpeg_source: FfmpegSource::Operator,
                    check_in: known.map(|(check_in, _)| check_in),
                    cpu_threads: host.cpu_threads,
                },
                status: WorkerStatus::Seen,
                standing: WorkerVersionStanding::Current,
                problems: Vec::new(),
                takes_jobs,
                connected: true,
                parked_jobs: Some(0),
                parked_for_failures: queue.worker_parked_for_failures(&executor),
            });
        }
        Ok(views)
    }

    /// Probe a host in the background: its ffmpeg and scratch folder, then
    /// its free space, a forward, and an ffmpeg an earlier Scryer left
    /// running. The host is ready for jobs when all of that passes.
    fn spawn_ssh_host_probe(&self, host: TranscodeSshHost) {
        let app = self.clone();
        tokio::spawn(async move {
            let checked = app.probe_ssh_host_for_jobs(&host).await;
            if let Ok(Err(hold)) = &checked {
                info!(ssh_host_id = %host.id, cause = ?hold.facts, "an SSH transcode host could not open a forward; only jobs whose source is mapped there run on it");
            }
            // Keep a host key the probe's connect learned on first use. The
            // drain writes nothing when no key is waiting.
            crate::challenge_solver::flush_solver_health(
                app.services.integrations.proxy_configs.as_ref(),
            )
            .await;
            let queue = app.transcode_queue();
            queue.ssh.with(&host.id, |state| {
                state.probing = false;
                match &checked {
                    Ok(forward) => {
                        state.ready = true;
                        state.hold = None;
                        state.next_probe_at = None;
                        SshRuns::note_forward(state, Some(forward.clone()));
                    }
                    Err(hold) => {
                        state.ready = false;
                        state.hold = Some((hold.clone(), None));
                        state.next_probe_at = Some(Instant::now() + PROBE_RETRY);
                    }
                }
            });
            match checked {
                Ok(_) => {
                    info!(ssh_host_id = %host.id, "an SSH transcode host is ready for jobs");
                    app.ring_transcode_queue();
                }
                Err(hold) => {
                    info!(ssh_host_id = %host.id, reason = hold.reason, "an SSH transcode host is not ready for jobs");
                    // Wake the dispatcher when the host may be probed again,
                    // not now: a wake now would probe it again at once.
                    tokio::time::sleep(PROBE_RETRY).await;
                    app.ring_transcode_queue();
                }
            }
        });
    }

    /// Probe a host for jobs. `Ok` carries whether it could open a forward:
    /// a host that cannot still takes jobs whose source is mapped there.
    async fn probe_ssh_host_for_jobs(
        &self,
        host: &TranscodeSshHost,
    ) -> Result<Result<(), HostHold>, HostHold> {
        let executor = self.ssh_executor();
        let mut probed = readiness::probe(&executor, host).await.map_err(|error| {
            debug!(ssh_host_id = %host.id, error = %error, "an SSH transcode host could not be probed");
            HostHold {
                reason: refusal::CONNECT_FAILED,
                facts: Vec::new(),
                until_probe: true,
            }
        })?;
        let checked = self.ready_ssh_host(host, &executor, &mut probed).await;
        // Keep the probe whatever it found, with the readiness checks that
        // ran, so the settings page shows what the dispatcher acted on.
        if let Err(error) = self
            .services
            .config
            .transcode_executors
            .record_ssh_host_probe(&host.id, &probed.probe)
            .await
        {
            warn!(ssh_host_id = %host.id, error = %error, "could not keep an SSH transcode host's probe");
        }
        checked
    }

    /// The dispatcher's checks after the probe, in order: the probe's own
    /// result, an ffmpeg an earlier run left running, run folders left for
    /// ended jobs, the scratch free space against the floor, then a forward.
    async fn ready_ssh_host(
        &self,
        host: &TranscodeSshHost,
        executor: &ProxySshTranscodeExecutor,
        probed: &mut readiness::ProbedHost,
    ) -> Result<Result<(), HostHold>, HostHold> {
        let hold = |reason: &'static str| HostHold {
            reason,
            facts: Vec::new(),
            until_probe: true,
        };
        if let Some(reason) = probed.probe_reason() {
            return Err(hold(reason));
        }
        // An ffmpeg an earlier run left running is ended first; while one
        // runs that cannot be tied to its run, nothing else is touched.
        let prior = host_ops::end_prior_run(
            &probed.session,
            &host_ops::pid_file(&host.scratch_dir),
            &host.ffmpeg_path,
            super::remote_ffmpeg::DEFAULT_GRACE,
        )
        .await
        .map_err(|error| hold(error.reason()))?;
        if let Some(reason) = prior.reason() {
            return Err(hold(reason));
        }
        // No run of this Scryer is on the host while it is probed, so run
        // folders left for ended jobs go before its free space is read.
        self.sweep_ssh_run_dirs(host, &probed.session).await;
        let floor = self.transcode_queue().ssh.scratch_floor();
        if let Some(held) = readiness::check_scratch(probed, host, floor).await {
            return Err(held);
        }
        // Whether the host lets Scryer open a forward on its loopback: a pass
        // whose source is not mapped reads it there. A host that does not
        // still runs jobs whose source is mapped on it.
        Ok(readiness::check_forward(&probed.session, executor.limits().timeout).await)
    }

    /// Remove the run folders this Scryer made in the host's scratch folder
    /// for jobs that have ended. A folder goes only when all of these hold:
    /// its name is a run folder's for a plain job id; it holds the marker
    /// Scryer writes when it makes a run folder, naming that same job; it
    /// holds nothing but that marker and the files a pass writes; the job is
    /// one this Scryer stores and it has ended, so no run of it can start or
    /// resume; and this Scryer has no run of it on the host. Each file goes
    /// by its exact name, then the folder with `rmdir`. Anything else is
    /// kept, and a step that fails stops the sweep. Called only from a
    /// probe, which runs while this Scryer has no run on the host. Returns
    /// how many folders were removed and how many kept.
    pub(crate) async fn sweep_ssh_run_dirs(
        &self,
        host: &TranscodeSshHost,
        session: &super::executor::SshHostSession,
    ) -> (usize, usize) {
        let found = match host_ops::list_run_dirs(session, &host.scratch_dir).await {
            Ok(found) => found,
            Err(error) => {
                debug!(ssh_host_id = %host.id, reason = error.reason(), "could not list an SSH host's run folders; none is removed");
                return (0, 0);
            }
        };
        if found.is_empty() {
            return (0, 0);
        }
        let marked: Vec<String> = found
            .iter()
            .filter(|dir| dir.removable().is_some())
            .map(|dir| dir.job_id.clone())
            .collect();
        let ended = match self.ended_transcode_jobs(&marked).await {
            Ok(ended) => ended,
            Err(error) => {
                debug!(ssh_host_id = %host.id, error = %error, "could not read which jobs ended; no SSH run folder is removed");
                return (0, found.len());
            }
        };
        let queue = self.transcode_queue();
        let mut removed = 0;
        let mut kept = 0;
        for dir in &found {
            let pass_files = dir.removable();
            let eligible = pass_files.is_some()
                && ended.contains(&dir.job_id)
                && !queue.ssh.runs(&host.id, &dir.job_id);
            let (Some(pass_files), true) = (pass_files, eligible) else {
                kept += 1;
                continue;
            };
            let Some(run_dir) = host_ops::run_dir(&host.scratch_dir, &dir.job_id) else {
                kept += 1;
                continue;
            };
            let gone = async {
                host_ops::remove_pass_files(session, &run_dir, &pass_files).await?;
                host_ops::remove_run_marker(session, &run_dir).await?;
                host_ops::remove_run_dir(session, &run_dir).await
            }
            .await;
            match gone {
                Ok(true) => removed += 1,
                Ok(false) => {
                    debug!(ssh_host_id = %host.id, job_id = %dir.job_id, "an SSH run folder was not empty after its files went; it is kept");
                    kept += 1;
                }
                Err(error) => {
                    debug!(ssh_host_id = %host.id, job_id = %dir.job_id, reason = error.reason(), "could not remove an SSH run folder; the sweep stops");
                    kept += found.len() - removed - kept;
                    break;
                }
            }
        }
        if removed > 0 || kept > 0 {
            info!(ssh_host_id = %host.id, removed, kept, "looked at run folders left in an SSH host's scratch folder");
        }
        (removed, kept)
    }

    /// Run a job given to an SSH host, run after run, until the job layer
    /// takes it off the host.
    pub(crate) fn start_ssh_transcode_job(&self, host_id: &str, start: TranscodeStart) {
        let (cancel, cancelled) = watch::channel(false);
        let queue = self.transcode_queue();
        queue.ssh.with(host_id, |state| {
            if let Some((_, earlier)) = state.running.replace((start.job_id.clone(), cancel)) {
                earlier.send_replace(true);
            }
        });
        let app = self.clone();
        let host_id = host_id.to_string();
        tokio::spawn(async move {
            use futures_util::FutureExt;
            let job_id = start.job_id.clone();
            // A panic anywhere in the run is caught here, as for Scryer's own
            // ffmpeg: the job fails while it is still held as running on the
            // host, then the host is free for the next job. Dropping the run
            // closes its channel, which makes the host's supervisor end
            // ffmpeg. (A build that aborts on panic fails the job at its next
            // start instead.)
            let driven = std::panic::AssertUnwindSafe(
                app.drive_ssh_transcode_job(&host_id, start, cancelled),
            )
            .catch_unwind()
            .await;
            if let Err(panic) = driven {
                let detail = crate::transcoding::jobs::panic_text(&*panic);
                drop(panic);
                app.driven_transcode_run_panicked(&executor_id(&host_id), &job_id, detail)
                    .await;
                app.transcode_queue().ssh.with(&host_id, |state| {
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

    async fn drive_ssh_transcode_job(
        &self,
        host_id: &str,
        mut start: TranscodeStart,
        mut cancelled: watch::Receiver<bool>,
    ) {
        let executor = executor_id(host_id);
        let job_id = start.job_id.clone();
        loop {
            let (end, hold, forward) = self.one_ssh_run(host_id, &start, cancelled.clone()).await;
            let outcome = end.outcome;
            let queue = self.transcode_queue();
            queue.ssh.with(host_id, |state| {
                SshRuns::note_forward(state, forward);
                if let Some(hold) = hold {
                    let until = (!hold.until_probe).then(|| Instant::now() + SCRATCH_LOW_HOLD);
                    state.hold = Some((hold, until));
                }
            });
            info!(job_id = %job_id, ssh_host_id = %host_id, run = start.run, outcome = ?outcome, code = %end.code, "an SSH transcode run ended");
            let answer = self
                .transcode_pass_ended(&executor, &job_id, start.run, end)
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
                    warn!(job_id = %job_id, error = %error, "could not report an SSH transcode run's end");
                    break;
                }
            }
        }
        let queue = self.transcode_queue();
        queue.ssh.with(host_id, |state| {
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

    async fn one_ssh_run(
        &self,
        host_id: &str,
        start: &TranscodeStart,
        cancelled: watch::Receiver<bool>,
    ) -> (
        TranscodePassEnd,
        Option<HostHold>,
        Option<Result<(), HostHold>>,
    ) {
        let not_held = |reason: &'static str, detail: String| {
            (
                TranscodePassEnd {
                    ran: None,
                    outcome: TranscodePassOutcome::NotHeld,
                    code: reason.to_string(),
                    facts: Vec::new(),
                    guard: None,
                    detail,
                    source: None,
                    attachments: None,
                    guard_filter: None,
                    guard_stream: None,
                    exit_code: None,
                },
                Some(HostHold {
                    reason,
                    facts: Vec::new(),
                    until_probe: true,
                }),
                None,
            )
        };
        #[cfg(test)]
        if self
            .transcode_queue()
            .ssh
            .panic_next_run
            .swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            panic!("a synthetic panic in an SSH transcode run");
        }
        let host = match self.transcode_ssh_host(host_id).await {
            Ok(host) => host,
            Err(error) => return not_held(refusal::NOT_FOUND, error.to_string()),
        };
        let Some(scratch) = self.transcode_scratch().map(std::path::Path::to_path_buf) else {
            return not_held(
                refusal::RUN_DIR_UNUSABLE,
                "Scryer has no transcode scratch folder".to_string(),
            );
        };
        let session = match self.ssh_executor().session(&host).await {
            Ok(session) => session,
            Err(error) => return not_held(refusal::CONNECT_FAILED, error.to_string()),
        };
        let (version, capabilities) = self.transcode_queue().ssh.with(host_id, |state| {
            state
                .probe
                .as_ref()
                .map(|probe| (probe.version.clone(), probe.capabilities.clone()))
                .unwrap_or_default()
        });
        let spec = pass_spec::pass_spec(&start.pass);
        let pieces_dir = scratch.join(&start.job_id);
        let sink = JobSink {
            app: self.clone(),
            executor_id: executor_id(host_id),
            job_id: start.job_id.clone(),
            run: start.run,
        };
        let result = run_ssh_pass(
            &session,
            SshPass {
                host: &host,
                job_id: &start.job_id,
                run: start.run,
                spec: &spec,
                source: &start.source,
                mapped: start.mapped.as_ref(),
                pieces_dir: &pieces_dir,
                ffmpeg_version: version.as_deref(),
                capabilities: capabilities.as_deref(),
            },
            SshPassLimits {
                scratch_floor: self.transcode_queue().ssh.scratch_floor(),
                ..SshPassLimits::default()
            },
            &sink,
            cancelled,
        )
        .await;
        (result.end, result.hold, result.forward)
    }
}
