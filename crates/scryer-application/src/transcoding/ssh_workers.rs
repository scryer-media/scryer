//! SSH hosts that run Scryer's transcode worker. The operator installs
//! `scryer-transcode-worker` on the host; Scryer opens the host's SSH session
//! (the proxy configuration the host names, with its credentials and pinned
//! host key), starts the worker there with its link on the command's
//! standard input and output, and serves that stream as one worker
//! connection. From then on the host is an ordinary worker to the
//! dispatcher.
//!
//! SSH already proved who the host is, so there is no enrolment step: the
//! host's worker is a started worker ([`crate::transcoding::started_workers`])
//! under the executor id `ssh:<host id>`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use scryer_transcode_link::exit;
use scryer_tunnel::RemoteExit;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info};

use crate::reason_codes::StoredReason;
use crate::transcoding::driven::AbortOnDrop;
use crate::transcoding::ssh_hosts::session::{ssh_session, tunnel_error};
use crate::transcoding::ssh_hosts::{DEFAULT_FFMPEG_PATH, TranscodeSshHost};
use crate::transcoding::started_workers::{
    ExitReason, RunOnce, StartedWorkerExit, StartedWorkerRunner, StartedWorkerSeat,
    started_worker_id,
};
use crate::transcoding::workers::TranscodeWorkerView;
use crate::{AppError, AppResult, AppUseCase, User};
use scryer_domain::AppPermission;

/// Reason codes for starting a worker over SSH.
pub mod refusal {
    crate::reason_codes! {
        /// Why a worker on an SSH host is not connected.
        pub enum SshWorkerReason {
            /// The started command gave no standard input or output to link over.
            StreamsMissing => "TRANSCODE_SSH_WORKER_STREAMS_MISSING",
            /// The host's shell found no worker at the path (exit 127, or 9009
            /// from Windows `cmd.exe`).
            NotFound => "TRANSCODE_SSH_WORKER_NOT_FOUND",
            /// The worker at the path was not found or is not executable on the
            /// host, or is built for another architecture (exit 126; macOS's
            /// `/bin/sh` also gives 126 for a path that does not exist).
            NotExecutable => "TRANSCODE_SSH_WORKER_NOT_EXECUTABLE",
            /// The worker did not accept its command line: it is a build that does
            /// not run over standard streams.
            Usage => "TRANSCODE_SSH_WORKER_USAGE",
            /// The worker could not use its state folder.
            StateUnusable => "TRANSCODE_SSH_WORKER_STATE_UNUSABLE",
            /// The worker could not use the scratch folder.
            ScratchUnusable => "TRANSCODE_SSH_WORKER_SCRATCH_UNUSABLE",
            /// Another worker holds the scratch folder.
            ScratchLocked => "TRANSCODE_SSH_WORKER_SCRATCH_LOCKED",
            /// The worker has no enrolment with Scryer and was given none.
            NotEnrolled => "TRANSCODE_SSH_WORKER_NOT_ENROLLED",
            /// Scryer refused the worker with a decision that starting it again
            /// does not change.
            Refused => "TRANSCODE_SSH_WORKER_REFUSED",
            /// The Scryer that answered is not the one the worker is enrolled
            /// with.
            CoreNotTrusted => "TRANSCODE_SSH_WORKER_CORE_NOT_TRUSTED",
            /// The worker ended with another failure.
            Failed => "TRANSCODE_SSH_WORKER_FAILED",
            /// Something on the host wrote to the command's output before the
            /// worker started, usually a shell start-up file, so the link could
            /// not be read.
            StreamNotClean => "TRANSCODE_SSH_WORKER_STREAM_NOT_CLEAN",
        }
    }
}

/// How long the host is given to report the worker's exit once its stream
/// ended.
const EXIT_WAIT: Duration = Duration::from_secs(10);
/// The longest line of the worker's standard error kept for the log.
const MAX_STDERR_LINE: usize = 8 * 1024;

/// What starts an SSH host's worker's executor id.
pub const SSH_EXECUTOR_KIND: &str = "ssh";

/// The executor id of an SSH host's worker: `ssh:<host id>`.
pub fn executor_id(host_id: &str) -> String {
    started_worker_id(SSH_EXECUTOR_KIND, host_id)
}

/// The SSH host an executor id names, if it names one.
pub fn host_of(executor_id: &str) -> Option<&str> {
    executor_id
        .strip_prefix(SSH_EXECUTOR_KIND)
        .and_then(|rest| rest.strip_prefix(':'))
}

/// The one optical argument of a host's worker.
const OPTICAL_ARG: &str = "--optical";

/// The command that starts the worker on the host. Its standard error
/// carries warnings only: its log reaches Scryer over the link. `optical`
/// starts it with disc reading.
pub fn worker_argv(
    host: &TranscodeSshHost,
    worker_path: &str,
    core: &str,
    optical: bool,
) -> Vec<String> {
    let mut argv = vec![
        worker_path.to_string(),
        "--link-stdio".to_string(),
        "--core-fingerprint".to_string(),
        core.to_string(),
        "--scratch".to_string(),
        host.scratch_dir.clone(),
        "--log-level".to_string(),
        "warn".to_string(),
    ];
    if host.ffmpeg_path != DEFAULT_FFMPEG_PATH {
        argv.push("--ffmpeg".to_string());
        argv.push(host.ffmpeg_path.clone());
    }
    if optical {
        argv.push(OPTICAL_ARG.to_string());
    }
    argv
}

/// The seat of an SSH host's worker: its executor id, `ssh:<host id>`, is
/// never an enrolled worker's.
pub fn ssh_worker_seat(host: &TranscodeSshHost) -> StartedWorkerSeat {
    StartedWorkerSeat::new(executor_id(&host.id), host.cpu_threads)
}

/// Why the worker ended, from the exit the host reported. `None` for a
/// clean exit or one that says nothing more than the link did.
fn exit_refusal(exit: &RemoteExit) -> Option<AppError> {
    let RemoteExit::Status(status) = exit else {
        return None;
    };
    // The shell's own codes, which are none of the worker's.
    let (reason, message) = match *status {
        // 9009: Windows `cmd.exe` found no such program.
        127 | 9009 => (
            refusal::SshWorkerReason::NotFound,
            "The host found no worker at that path.",
        ),
        126 => (
            refusal::SshWorkerReason::NotExecutable,
            "The worker at that path cannot run on the host: it was not found or is not executable, or is built for another architecture.",
        ),
        status => match i32::try_from(status)
            .ok()
            .and_then(exit::ExitReason::from_code)
        {
            Some(exit::ExitReason::Ended) => return None,
            Some(exit::ExitReason::Usage) => (
                refusal::SshWorkerReason::Usage,
                "The worker did not accept Scryer's command line; it may be too old to run over SSH.",
            ),
            Some(exit::ExitReason::StateUnusable) => (
                refusal::SshWorkerReason::StateUnusable,
                "The worker could not use its state folder in the scratch folder.",
            ),
            Some(exit::ExitReason::ScratchUnusable) => (
                refusal::SshWorkerReason::ScratchUnusable,
                "The worker could not use the scratch folder.",
            ),
            Some(exit::ExitReason::ScratchLocked) => (
                refusal::SshWorkerReason::ScratchLocked,
                "Another worker is using the scratch folder.",
            ),
            Some(exit::ExitReason::NotEnrolled) => (
                refusal::SshWorkerReason::NotEnrolled,
                "The worker is not enrolled with Scryer.",
            ),
            Some(exit::ExitReason::Refused) => (
                refusal::SshWorkerReason::Refused,
                "Scryer refused the worker.",
            ),
            Some(exit::ExitReason::CoreNotTrusted) => (
                refusal::SshWorkerReason::CoreNotTrusted,
                "The Scryer that answered is not the one the worker is enrolled with.",
            ),
            // A code this build does not know is a failure.
            Some(exit::ExitReason::Failure) | None => (
                refusal::SshWorkerReason::Failed,
                "The worker ended with a failure.",
            ),
        },
    };
    Some(AppError::validation_refused(reason.code(), message))
}

impl AppUseCase {
    /// The workers the SSH hosts run, once started there, by host id: one
    /// read of the workers and one of their parked-job counts for every
    /// host.
    pub async fn transcode_ssh_host_workers(
        &self,
        actor: &User,
    ) -> AppResult<HashMap<String, TranscodeWorkerView>> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        Ok(self
            .transcode_worker_views_where(true, |id| host_of(id).is_some())
            .await?
            .into_iter()
            .filter_map(|view| {
                let host = host_of(&view.worker.id)?.to_string();
                Some((host, view))
            })
            .collect())
    }

    /// What Scryer knows of an SSH host's worker beyond its record: why its
    /// last run ended, and when it starts again. For a caller that already
    /// checked the actor's permission.
    pub fn transcode_ssh_host_worker_state(
        &self,
        host_id: &str,
    ) -> crate::transcoding::started_workers::StartedWorkerState {
        self.transcode_queue().started.state(&executor_id(host_id))
    }

    /// Forget the key an SSH host's worker presented, so its next start
    /// keeps the key that worker presents then: after the worker's state
    /// folder was lost or the host was rebuilt. Its running job, if any, is
    /// given back.
    pub async fn reset_transcode_ssh_host_worker_key(
        &self,
        actor: &User,
        host_id: &str,
    ) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        self.services
            .config
            .transcode_executors
            .get_ssh_host(host_id)
            .await?
            .ok_or_else(|| crate::transcoding::ssh_hosts::not_found(host_id))?;
        self.reset_started_worker_key(&executor_id(host_id)).await?;
        info!(ssh_host_id = %host_id, user_id = %actor.id, "reset the key of an SSH host's transcode worker");
        self.transcode_queue().note_workers_changed();
        // A worker that ended on the old key is not started again by its
        // loop: stop it and start it afresh.
        let app = self.clone();
        let worker = executor_id(host_id);
        tokio::spawn(async move {
            let queue = app.transcode_queue();
            let _order = queue.started.ssh_reconcile.lock().await;
            app.stop_started_worker(&worker).await;
            if let Err(error) = app.reconcile_ssh_workers_locked().await {
                tracing::warn!(error = %error, "could not bring the SSH hosts' transcode workers in line");
            }
        });
        Ok(())
    }

    /// Bring the SSH hosts' workers in line with the hosts: each enabled
    /// host has its worker kept running, and every other is stopped. A host whose launch settings changed has its worker
    /// started again; a thread change reaches its record without a
    /// restart. Nothing runs while transcoding is off. Called
    /// when Scryer starts and after every change to a host or the proxy it
    /// is reached through; it does nothing between.
    pub async fn reconcile_ssh_workers(&self) -> AppResult<()> {
        let queue = self.transcode_queue();
        let _order = queue.started.ssh_reconcile.lock().await;
        self.reconcile_ssh_workers_locked().await
    }

    /// [`Self::reconcile_ssh_workers`], for a caller holding the order lock.
    async fn reconcile_ssh_workers_locked(&self) -> AppResult<()> {
        let hosts: Vec<TranscodeSshHost> = if self.transcoding_disabled_by_environment() {
            Vec::new()
        } else {
            self.services
                .config
                .transcode_executors
                .list_ssh_hosts()
                .await?
                .into_iter()
                .filter(|host| host.is_enabled)
                .collect()
        };
        // Disc reading is read once for every host: on for the instance,
        // and not turned off for the host's worker.
        let (optical_on, optical_off) = if hosts.is_empty() {
            (false, Default::default())
        } else {
            (
                self.optical_enabled().await?,
                self.optical_disabled_workers().await?,
            )
        };
        let started = &self.transcode_queue().started;
        let wanted: HashSet<String> = hosts.iter().map(|host| executor_id(&host.id)).collect();
        let unwanted: Vec<String> = started
            .ids()
            .into_iter()
            .filter(|kept| host_of(kept).is_some() && !wanted.contains(kept))
            .collect();
        for kept in unwanted {
            self.stop_started_worker(&kept).await;
        }
        for host in hosts {
            let id = executor_id(&host.id);
            // The record's threads are read only when the kept seat's
            // differ from the host's.
            if started
                .seat(&id)
                .is_none_or(|seat| seat.cpu_threads() != host.cpu_threads)
            {
                self.sync_started_worker(&id, host.cpu_threads).await?;
            }
            let optical = optical_on && !optical_off.contains(&id);
            let key = launch_key(&host, optical);
            let runner = Arc::new(SshWorkerRunner {
                app: self.clone(),
                host: host.clone(),
                optical,
            });
            self.keep_started_worker(ssh_worker_seat(&host), key, runner)
                .await;
        }
        Ok(())
    }

    /// [`Self::reconcile_ssh_workers`] after an operator's change, on its
    /// own task: stopping a worker can take a while, and the change stands
    /// whether or not the workers could be brought in line. Reconciles run
    /// one at a time, each reading the hosts as they are when it runs, so
    /// the last one leaves the workers matching the last change.
    pub(crate) async fn reconcile_ssh_workers_after_change(&self) {
        let app = self.clone();
        tokio::spawn(async move {
            if let Err(error) = app.reconcile_ssh_workers().await {
                tracing::warn!(error = %error, "could not bring the SSH hosts' transcode workers in line");
            }
        });
    }

    /// [`Self::restart_ssh_workers_using_proxy`] after a proxy change, on its
    /// own task, for the same reasons.
    pub(crate) async fn restart_ssh_workers_after_proxy_change(&self, proxy_config_id: &str) {
        let app = self.clone();
        let proxy_config_id = proxy_config_id.to_string();
        tokio::spawn(async move {
            if let Err(error) = app.restart_ssh_workers_using_proxy(&proxy_config_id).await {
                tracing::warn!(error = %error, "could not start again the SSH hosts' transcode workers after a proxy change");
            }
        });
    }

    /// Stop an SSH host's worker and remove its record, on its own task,
    /// after the host was removed.
    pub(crate) fn remove_ssh_worker_after_host_removed(&self, host_id: &str) {
        let app = self.clone();
        let worker = executor_id(host_id);
        tokio::spawn(async move {
            let queue = app.transcode_queue();
            let _order = queue.started.ssh_reconcile.lock().await;
            app.stop_started_worker(&worker).await;
            if let Err(error) = app.remove_started_worker(&worker).await {
                tracing::warn!(error = %error, worker_id = %worker, "could not remove a removed SSH host's transcode worker");
            }
        });
    }

    /// Start again the workers of the SSH hosts reached through this proxy
    /// configuration, after it changed.
    pub async fn restart_ssh_workers_using_proxy(&self, proxy_config_id: &str) -> AppResult<()> {
        let queue = self.transcode_queue();
        let _order = queue.started.ssh_reconcile.lock().await;
        let hosts = self
            .services
            .config
            .transcode_executors
            .list_ssh_hosts()
            .await?;
        for host in hosts
            .iter()
            .filter(|host| host.proxy_config_id == proxy_config_id)
        {
            self.stop_started_worker(&executor_id(&host.id)).await;
        }
        self.reconcile_ssh_workers_locked().await
    }
}

/// What reaching an SSH host through a proxy configuration depends on: its
/// address, login, key, pinned host key, timeout and whether it is on. Its
/// name and revision are left out, so renaming it starts no worker again.
/// `None` when the configuration is no usable SSH tunnel.
pub(crate) fn ssh_reach(config: &scryer_domain::ProxyConfig) -> Option<SshReach> {
    let spec = crate::tunnel_proxy::tunnel_spec(config).ok()?;
    Some(SshReach {
        is_enabled: config.is_enabled,
        host: spec.host,
        port: spec.port,
        username: spec.username,
        private_key_pem: spec.private_key_pem,
        private_key_passphrase: spec.private_key_passphrase,
        pinned_host_key: spec.pinned_host_key,
        request_timeout: spec.request_timeout,
    })
}

/// See [`ssh_reach`]. Holds key material: never logged or shown.
#[derive(PartialEq, Eq)]
pub(crate) struct SshReach {
    is_enabled: bool,
    host: String,
    port: u16,
    username: String,
    private_key_pem: String,
    private_key_passphrase: Option<String>,
    pinned_host_key: Option<String>,
    request_timeout: Duration,
}

/// What starting a host's worker depends on; a change starts it again.
fn launch_key(host: &TranscodeSshHost, optical: bool) -> String {
    let mut key = [
        host.proxy_config_id.as_str(),
        host.worker_path.as_str(),
        host.scratch_dir.as_str(),
        host.ffmpeg_path.as_str(),
    ]
    .join("\n");
    if optical {
        key.push('\n');
        key.push_str(OPTICAL_ARG);
    }
    key
}

/// How one run of an SSH host's worker ended.
#[derive(Debug)]
pub enum SshWorkerExit {
    /// Its link ended without a failure.
    Ended,
    /// It could not be started, or ended with a failure.
    Failed(AppError),
}

impl std::fmt::Display for SshWorkerExit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ended => f.write_str("ended"),
            Self::Failed(error) => match error.validation_reason() {
                Some(reason) => write!(f, "{reason}: {error}"),
                None => write!(f, "{error}"),
            },
        }
    }
}

impl StartedWorkerExit for SshWorkerExit {
    fn reason(&self) -> Option<StoredReason<ExitReason>> {
        match self {
            Self::Ended => None,
            Self::Failed(error) => error.validation_reason().map(StoredReason::parse),
        }
    }
}

/// Runs an SSH host's worker over the session Scryer opens to it.
struct SshWorkerRunner {
    app: AppUseCase,
    host: TranscodeSshHost,
    /// Started with disc reading.
    optical: bool,
}

#[async_trait]
impl StartedWorkerRunner for SshWorkerRunner {
    type Exit = SshWorkerExit;

    async fn run_once(
        &self,
        seat: &StartedWorkerSeat,
        stop: &CancellationToken,
    ) -> RunOnce<SshWorkerExit> {
        match self.start_and_serve(seat, stop).await {
            Ok(false) => RunOnce::Stopped,
            Ok(true) => RunOnce::Exited(SshWorkerExit::Ended),
            // A revoked record's exit is final: the loop reads its reason.
            Err(error) => RunOnce::Exited(SshWorkerExit::Failed(error)),
        }
    }

    fn exited(&self, exit: &SshWorkerExit) {
        let reason = exit.reason();
        let message = match exit {
            SshWorkerExit::Ended => None,
            SshWorkerExit::Failed(error) => Some(error.to_string()),
        };
        self.app
            .transcode_queue()
            .started
            .update_state(&executor_id(&self.host.id), |state| {
                state.last_exit_reason = reason;
                state.last_exit_message = message;
            });
        self.app.transcode_queue().note_workers_changed();
    }

    fn waiting(&self, until: Option<chrono::DateTime<chrono::Utc>>) {
        self.app
            .transcode_queue()
            .started
            .update_state(&executor_id(&self.host.id), |state| {
                state.starting_again_at = until;
            });
        self.app.transcode_queue().note_workers_changed();
    }
}

impl SshWorkerRunner {
    /// Start the worker and serve it. `Ok(true)` when its link ended,
    /// `Ok(false)` when `stop` ended it.
    async fn start_and_serve(
        &self,
        seat: &StartedWorkerSeat,
        stop: &CancellationToken,
    ) -> AppResult<bool> {
        let app = &self.app;
        let host = &self.host;
        let core = app.started_worker_core_fingerprint()?;
        let started = app.started_worker_seat(seat).await?;
        let session = ssh_session(app.services.integrations.proxy_configs.as_ref(), host).await?;
        let argv = worker_argv(host, &host.worker_path, &core, self.optical);
        let mut command = tokio::select! {
            () = stop.cancelled() => return Ok(false),
            command = session.exec(&argv) => command.map_err(|error| tunnel_error(&error))?,
        };
        let (Some(stdin), Some(stdout)) = (command.stdin.take(), command.stdout.take()) else {
            return Err(AppError::validation_refused(
                refusal::SshWorkerReason::StreamsMissing.code(),
                "The worker started over SSH gave no streams to link over.",
            ));
        };
        // Standard error is read on its own task, as a slow reader of one
        // stream holds back the connection.
        let _stderr = command
            .stderr
            .take()
            .map(|stderr| AbortOnDrop::spawn(log_stderr(stderr, host.id.clone())));
        info!(ssh_host_id = %host.id, "started the transcode worker over SSH");
        let peer = format!("SSH host {}", host.name);
        let stdout = LinkStart::new(stdout);
        let clean = stdout.verdict();
        let io = Box::new(tokio::io::join(stdout, stdin));
        let served = tokio::select! {
            () = stop.cancelled() => None,
            served = app.serve_started_worker(started, &peer, io) => Some(served),
        };
        // The worker's standard input is closed by now, which ends it, and
        // its exit is waited for: a worker told to stop for its whole stop
        // grace, as its passes end and are kept; one whose link ended for a
        // short while. Closing the channel alone sends no signal to a
        // command without a terminal, so one that has not ended by then is
        // sent TERM before the channel is closed.
        let wait = if served.is_none() {
            crate::transcoding::started_workers::STOP_GRACE
        } else {
            EXIT_WAIT
        };
        let exit = match tokio::time::timeout(wait, command.wait()).await {
            Ok(exit) => exit.ok(),
            Err(_) => {
                debug!(ssh_host_id = %host.id, "the transcode worker did not end with its link; ending it");
                let _ = command.terminate().await;
                None
            }
        };
        match served {
            None => Ok(false),
            Some(Ok(())) => Ok(true),
            Some(Err(error)) => Err(why_not_linked(exit.as_ref(), clean.get().copied(), error)),
        }
    }
}

/// Why a worker whose link failed with `link` is not connected: `exit` is how
/// the host said it ended, `clean` whether its output began as a link does.
///
/// A start-up exit code says more than the link did, and output that never
/// was a link says more than the handshake's failure. A plain failure exit
/// says less than a link refusal with a code, and an exit that says Scryer
/// refused the worker says less than the link's own word for why, such as a
/// key that does not match.
fn why_not_linked(exit: Option<&RemoteExit>, clean: Option<bool>, link: AppError) -> AppError {
    use crate::transcoding::started_workers::refusal::StartedWorkerReason;
    use refusal::SshWorkerReason;
    let exited = exit.and_then(exit_refusal);
    let exit_says_more = match exited.as_ref().and_then(SshWorkerReason::of) {
        None | Some(SshWorkerReason::Failed) => false,
        Some(SshWorkerReason::Refused) => match StartedWorkerReason::of(&link) {
            Some(
                StartedWorkerReason::KeyMismatch
                | StartedWorkerReason::Revoked
                | StartedWorkerReason::ProtocolMismatch,
            ) => false,
            Some(
                StartedWorkerReason::HandshakeFailed
                | StartedWorkerReason::LinkTimeout
                | StartedWorkerReason::LinkDown
                | StartedWorkerReason::NotFound,
            )
            | None => true,
        },
        Some(
            SshWorkerReason::StreamsMissing
            | SshWorkerReason::NotFound
            | SshWorkerReason::NotExecutable
            | SshWorkerReason::Usage
            | SshWorkerReason::StateUnusable
            | SshWorkerReason::ScratchUnusable
            | SshWorkerReason::ScratchLocked
            | SshWorkerReason::NotEnrolled
            | SshWorkerReason::CoreNotTrusted
            | SshWorkerReason::StreamNotClean,
        ) => true,
    };
    match exited {
        Some(exited) if exit_says_more => exited,
        _ if clean == Some(false) => stream_not_clean(),
        _ if link.validation_reason().is_some() => link,
        Some(exited) => exited,
        None => link,
    }
}

fn stream_not_clean() -> AppError {
    AppError::validation_refused(
        refusal::SshWorkerReason::StreamNotClean.code(),
        "Something on the host printed before the worker started, usually a shell start-up file; the link could not be read.",
    )
}

/// The bytes a link's first frame holds after its 4-byte length: the length
/// of the protocol tag, then the tag.
fn link_start() -> Vec<u8> {
    let tag = scryer_transcode_link::handshake::PROTO.as_bytes();
    let mut start = u32::try_from(tag.len())
        .unwrap_or(u32::MAX)
        .to_be_bytes()
        .to_vec();
    start.extend_from_slice(tag);
    start
}

/// The worker's standard output, passed through as it is, with its first
/// bytes compared with how a link starts: `Some(false)` once they differ,
/// `Some(true)` once they all match, `None` before enough have arrived.
struct LinkStart<R> {
    inner: R,
    expected: Vec<u8>,
    /// How many bytes have been compared, counting the frame length.
    seen: usize,
    verdict: Arc<std::sync::OnceLock<bool>>,
}

/// The 4-byte frame length that comes before [`link_start`].
const FRAME_LENGTH_BYTES: usize = 4;

impl<R> LinkStart<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            expected: link_start(),
            seen: 0,
            verdict: Arc::new(std::sync::OnceLock::new()),
        }
    }

    fn verdict(&self) -> Arc<std::sync::OnceLock<bool>> {
        self.verdict.clone()
    }

    fn compare(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            if self.verdict.get().is_some() {
                return;
            }
            if let Some(at) = self.seen.checked_sub(FRAME_LENGTH_BYTES) {
                if self.expected[at] != byte {
                    let _ = self.verdict.set(false);
                    return;
                }
                if at + 1 == self.expected.len() {
                    let _ = self.verdict.set(true);
                }
            }
            self.seen += 1;
        }
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for LinkStart<R> {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let before = buf.filled().len();
        let poll = std::pin::Pin::new(&mut self.inner).poll_read(cx, buf);
        if poll.is_ready() && self.verdict.get().is_none() {
            let read = buf.filled()[before..].to_vec();
            self.compare(&read);
        }
        poll
    }
}

/// Log the worker's standard error at debug, a line at a time, each cut to
/// [`MAX_STDERR_LINE`] bytes; the rest of a longer line is read in bounded
/// chunks and dropped.
async fn log_stderr(mut stderr: impl AsyncRead + Unpin, host_id: String) {
    let mut chunk = vec![0u8; MAX_STDERR_LINE];
    let mut line: Vec<u8> = Vec::with_capacity(MAX_STDERR_LINE);
    let mut dropping = false;
    loop {
        let read = match stderr.read(&mut chunk).await {
            Ok(0) | Err(_) => break,
            Ok(read) => read,
        };
        for &byte in &chunk[..read] {
            if byte == b'\n' {
                if !line.is_empty() {
                    debug!(target: "scryer::transcode_worker", ssh_host_id = %host_id, "{}", String::from_utf8_lossy(&line).trim_end());
                }
                line.clear();
                dropping = false;
            } else if !dropping {
                line.push(byte);
                if line.len() == MAX_STDERR_LINE {
                    debug!(target: "scryer::transcode_worker", ssh_host_id = %host_id, "{}", String::from_utf8_lossy(&line));
                    line.clear();
                    dropping = true;
                }
            }
        }
    }
    if !line.is_empty() {
        debug!(target: "scryer::transcode_worker", ssh_host_id = %host_id, "{}", String::from_utf8_lossy(&line).trim_end());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_host() -> TranscodeSshHost {
        let at = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;
        TranscodeSshHost {
            id: "synthetic-host".to_string(),
            name: "Synthetic host".to_string(),
            proxy_config_id: "synthetic-proxy".to_string(),
            ffmpeg_path: DEFAULT_FFMPEG_PATH.to_string(),
            worker_path: "/opt/synthetic/scryer-transcode-worker".to_string(),
            scratch_dir: "/var/tmp/synthetic-scratch".to_string(),
            is_enabled: true,
            created_at: at,
            updated_at: at,
            cpu_threads: Default::default(),
        }
    }

    #[test]
    fn a_host_worker_reads_discs_only_when_started_for_it() {
        let host = synthetic_host();
        let off = worker_argv(&host, &host.worker_path, "core", false);
        assert!(!off.iter().any(|arg| arg == OPTICAL_ARG));
        let on = worker_argv(&host, &host.worker_path, "core", true);
        assert_eq!(on.last().map(String::as_str), Some(OPTICAL_ARG));
        assert_eq!(&on[..on.len() - 1], off.as_slice(), "only the flag differs");
    }

    #[test]
    fn turning_disc_reading_on_or_off_starts_a_host_worker_again() {
        let host = synthetic_host();
        assert_ne!(launch_key(&host, false), launch_key(&host, true));
        assert_eq!(launch_key(&host, true), launch_key(&host, true));
    }

    #[test]
    fn the_worker_s_exit_status_becomes_a_code() {
        let code = |status: u32| {
            exit_refusal(&RemoteExit::Status(status))
                .and_then(|error| error.validation_reason().map(str::to_string))
        };
        assert_eq!(code(0), None, "a clean end is no refusal");
        assert_eq!(
            code(127).as_deref(),
            Some(refusal::SshWorkerReason::NotFound.code())
        );
        assert_eq!(
            code(126).as_deref(),
            Some(refusal::SshWorkerReason::NotExecutable.code())
        );
        assert_eq!(
            code(u32::from(exit::USAGE)).as_deref(),
            Some(refusal::SshWorkerReason::Usage.code())
        );
        assert_eq!(
            code(u32::from(exit::STATE_UNUSABLE)).as_deref(),
            Some(refusal::SshWorkerReason::StateUnusable.code())
        );
        assert_eq!(
            code(u32::from(exit::SCRATCH_UNUSABLE)).as_deref(),
            Some(refusal::SshWorkerReason::ScratchUnusable.code())
        );
        assert_eq!(
            code(u32::from(exit::SCRATCH_LOCKED)).as_deref(),
            Some(refusal::SshWorkerReason::ScratchLocked.code())
        );
        for (said, expected) in [
            (exit::NOT_ENROLLED, refusal::SshWorkerReason::NotEnrolled),
            (exit::REFUSED, refusal::SshWorkerReason::Refused),
            (
                exit::CORE_NOT_TRUSTED,
                refusal::SshWorkerReason::CoreNotTrusted,
            ),
        ] {
            assert_eq!(code(u32::from(said)).as_deref(), Some(expected.code()));
        }
        assert_eq!(
            code(u32::from(exit::FAILURE)).as_deref(),
            Some(refusal::SshWorkerReason::Failed.code())
        );
        assert_eq!(
            code(255).as_deref(),
            Some(refusal::SshWorkerReason::Failed.code())
        );
    }

    #[test]
    fn windows_program_not_found_is_not_found() {
        let error = exit_refusal(&RemoteExit::Status(9009)).expect("a refusal");
        assert_eq!(
            error.validation_reason(),
            Some(refusal::SshWorkerReason::NotFound.code())
        );
    }

    async fn verdict_of(output: &[u8]) -> Option<bool> {
        let mut stream = LinkStart::new(output);
        let verdict = stream.verdict();
        let mut sink = Vec::new();
        tokio::io::AsyncReadExt::read_to_end(&mut stream, &mut sink)
            .await
            .unwrap();
        assert_eq!(sink, output, "the output passes through as it is");
        verdict.get().copied()
    }

    #[tokio::test]
    async fn output_before_the_link_is_told_apart_from_a_link() {
        let mut link = vec![0, 0, 1, 0];
        link.extend(link_start());
        link.extend(b"rest of the hello");
        assert_eq!(verdict_of(&link).await, Some(true));
        assert_eq!(
            verdict_of(b"Welcome to the host!\n\0\0\0\0").await,
            Some(false)
        );
        assert_eq!(verdict_of(&link[..6]).await, None, "too short to tell");
    }

    #[test]
    fn reason_codes_are_distinct_and_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for code in refusal::SshWorkerReason::CODES {
            assert!(code.starts_with("TRANSCODE_SSH_WORKER_"), "{code}");
            assert!(seen.insert(code), "{code} twice");
        }
    }
}
