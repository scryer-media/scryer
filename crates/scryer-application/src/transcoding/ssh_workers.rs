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

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use scryer_transcode_link::exit;
use scryer_tunnel::RemoteExit;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info};

use crate::transcoding::driven::AbortOnDrop;
use crate::transcoding::ssh_hosts::session::{ssh_session, tunnel_error};
use crate::transcoding::ssh_hosts::{DEFAULT_FFMPEG_PATH, TranscodeSshHost};
use crate::transcoding::started_workers::{
    RunOnce, StartedWorkerExit, StartedWorkerRunner, StartedWorkerSeat, started_worker_id,
};
use crate::transcoding::workers::TranscodeWorkerView;
use crate::{AppError, AppResult, AppUseCase, User};
use scryer_domain::AppPermission;

/// Reason codes for starting a worker over SSH.
pub mod refusal {
    /// The started command gave no standard input or output to link over.
    pub const STREAMS_MISSING: &str = "TRANSCODE_SSH_WORKER_STREAMS_MISSING";
    /// The host's shell found no worker at the path (exit 127).
    pub const NOT_FOUND: &str = "TRANSCODE_SSH_WORKER_NOT_FOUND";
    /// The path is not executable on the host, or is built for another
    /// architecture (exit 126).
    pub const NOT_EXECUTABLE: &str = "TRANSCODE_SSH_WORKER_NOT_EXECUTABLE";
    /// The worker did not accept its command line: it is a build that does
    /// not run over standard streams.
    pub const USAGE: &str = "TRANSCODE_SSH_WORKER_USAGE";
    /// The worker could not use its state folder.
    pub const STATE_UNUSABLE: &str = "TRANSCODE_SSH_WORKER_STATE_UNUSABLE";
    /// The worker could not use the scratch folder.
    pub const SCRATCH_UNUSABLE: &str = "TRANSCODE_SSH_WORKER_SCRATCH_UNUSABLE";
    /// Another worker holds the scratch folder.
    pub const SCRATCH_LOCKED: &str = "TRANSCODE_SSH_WORKER_SCRATCH_LOCKED";
    /// The worker ended with another failure.
    pub const FAILED: &str = "TRANSCODE_SSH_WORKER_FAILED";

    pub const ALL: &[&str] = &[
        STREAMS_MISSING,
        NOT_FOUND,
        NOT_EXECUTABLE,
        USAGE,
        STATE_UNUSABLE,
        SCRATCH_UNUSABLE,
        SCRATCH_LOCKED,
        FAILED,
    ];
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

/// The command that starts the worker on the host. Its standard error
/// carries warnings only: its log reaches Scryer over the link.
pub fn worker_argv(host: &TranscodeSshHost, worker_path: &str, core: &str) -> Vec<String> {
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
    let (reason, message) = match *status {
        0 => return None,
        127 => (refusal::NOT_FOUND, "The host found no worker at that path."),
        126 => (
            refusal::NOT_EXECUTABLE,
            "The worker at that path cannot run on the host: it is not executable or is built for another architecture.",
        ),
        s if s == u32::from(exit::USAGE) => (
            refusal::USAGE,
            "The worker did not accept Scryer's command line; it may be too old to run over SSH.",
        ),
        s if s == u32::from(exit::STATE_UNUSABLE) => (
            refusal::STATE_UNUSABLE,
            "The worker could not use its state folder in the scratch folder.",
        ),
        s if s == u32::from(exit::SCRATCH_UNUSABLE) => (
            refusal::SCRATCH_UNUSABLE,
            "The worker could not use the scratch folder.",
        ),
        s if s == u32::from(exit::SCRATCH_LOCKED) => (
            refusal::SCRATCH_LOCKED,
            "Another worker is using the scratch folder.",
        ),
        _ => (refusal::FAILED, "The worker ended with a failure."),
    };
    Some(AppError::validation_refused(reason, message))
}

impl AppUseCase {
    /// The worker an SSH host runs, once it has started there.
    pub async fn transcode_ssh_host_worker(
        &self,
        actor: &User,
        host_id: &str,
    ) -> AppResult<Option<TranscodeWorkerView>> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let executor = executor_id(host_id);
        if self
            .services
            .config
            .transcode_workers
            .get(&executor)
            .await?
            .is_none()
        {
            return Ok(None);
        }
        self.transcode_worker_view(&executor).await.map(Some)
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
        Ok(())
    }

    /// Bring the SSH hosts' workers in line with the hosts: each enabled
    /// host with a worker path has its worker kept running, and every other
    /// is stopped. A host whose launch settings changed has its worker
    /// started again; a thread change reaches its record without a
    /// restart. Nothing runs while transcoding is off. Called
    /// when Scryer starts and after every change to a host or the proxy it
    /// is reached through; it does nothing between.
    pub async fn reconcile_ssh_workers(&self) -> AppResult<()> {
        let hosts: Vec<TranscodeSshHost> = if self.transcoding_disabled_by_environment() {
            Vec::new()
        } else {
            self.services
                .config
                .transcode_executors
                .list_ssh_hosts()
                .await?
                .into_iter()
                .filter(|host| host.is_enabled && !host.worker_path.is_empty())
                .collect()
        };
        let wanted: HashSet<String> = hosts.iter().map(|host| executor_id(&host.id)).collect();
        for kept in self.transcode_queue().started.ids() {
            if host_of(&kept).is_some() && !wanted.contains(&kept) {
                self.stop_started_worker(&kept).await;
            }
        }
        for host in hosts {
            self.sync_started_worker(&executor_id(&host.id), host.cpu_threads)
                .await?;
            let key = launch_key(&host);
            let runner = Arc::new(SshWorkerRunner {
                app: self.clone(),
                host: host.clone(),
            });
            self.keep_started_worker(ssh_worker_seat(&host), key, runner)
                .await;
        }
        Ok(())
    }

    /// [`Self::reconcile_ssh_workers`] after an operator's change, on its
    /// own task: stopping a worker can take a while, and the change stands
    /// whether or not the workers could be brought in line.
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
            app.stop_started_worker(&worker).await;
            if let Err(error) = app.remove_started_worker(&worker).await {
                tracing::warn!(error = %error, worker_id = %worker, "could not remove a removed SSH host's transcode worker");
            }
        });
    }

    /// Start again the workers of the SSH hosts reached through this proxy
    /// configuration, after it changed.
    pub async fn restart_ssh_workers_using_proxy(&self, proxy_config_id: &str) -> AppResult<()> {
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
        self.reconcile_ssh_workers().await
    }
}

/// What starting a host's worker depends on; a change starts it again.
fn launch_key(host: &TranscodeSshHost) -> String {
    [
        host.proxy_config_id.as_str(),
        host.worker_path.as_str(),
        host.scratch_dir.as_str(),
        host.ffmpeg_path.as_str(),
    ]
    .join("\n")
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
    fn reason(&self) -> Option<&str> {
        match self {
            Self::Ended => None,
            Self::Failed(error) => error.validation_reason(),
        }
    }
}

/// Runs an SSH host's worker over the session Scryer opens to it.
struct SshWorkerRunner {
    app: AppUseCase,
    host: TranscodeSshHost,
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
        let (reason, message) = match exit {
            SshWorkerExit::Ended => (None, None),
            SshWorkerExit::Failed(error) => (
                error.validation_reason().map(str::to_string),
                Some(error.to_string()),
            ),
        };
        self.app
            .transcode_queue()
            .started
            .update_state(&executor_id(&self.host.id), |state| {
                state.last_exit_reason = reason;
                state.last_exit_message = message;
            });
    }

    fn waiting(&self, until: Option<chrono::DateTime<chrono::Utc>>) {
        self.app
            .transcode_queue()
            .started
            .update_state(&executor_id(&self.host.id), |state| {
                state.starting_again_at = until;
            });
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
        let argv = worker_argv(host, &host.worker_path, &core);
        let mut command = tokio::select! {
            () = stop.cancelled() => return Ok(false),
            command = session.exec(&argv) => command.map_err(|error| tunnel_error(&error))?,
        };
        let (Some(stdin), Some(stdout)) = (command.stdin.take(), command.stdout.take()) else {
            return Err(AppError::validation_refused(
                refusal::STREAMS_MISSING,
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
        let io = Box::new(tokio::io::join(stdout, stdin));
        let served = tokio::select! {
            () = stop.cancelled() => None,
            served = app.serve_started_worker(started, &peer, io) => Some(served),
        };
        // The worker's standard input is closed by now, which ends it; its
        // exit is waited for a while, and the channel and session are closed
        // after, which ends it by force.
        let exit = tokio::time::timeout(EXIT_WAIT, command.wait())
            .await
            .ok()
            .and_then(Result::ok);
        match served {
            None => Ok(false),
            Some(Ok(())) => Ok(true),
            // How the worker exited says more than its link did.
            Some(Err(error)) => Err(exit.as_ref().and_then(exit_refusal).unwrap_or(error)),
        }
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

    #[test]
    fn the_worker_s_exit_status_becomes_a_code() {
        let code = |status: u32| {
            exit_refusal(&RemoteExit::Status(status))
                .and_then(|error| error.validation_reason().map(str::to_string))
        };
        assert_eq!(code(0), None, "a clean end is no refusal");
        assert_eq!(code(127).as_deref(), Some(refusal::NOT_FOUND));
        assert_eq!(code(126).as_deref(), Some(refusal::NOT_EXECUTABLE));
        assert_eq!(
            code(u32::from(exit::USAGE)).as_deref(),
            Some(refusal::USAGE)
        );
        assert_eq!(
            code(u32::from(exit::STATE_UNUSABLE)).as_deref(),
            Some(refusal::STATE_UNUSABLE)
        );
        assert_eq!(
            code(u32::from(exit::SCRATCH_UNUSABLE)).as_deref(),
            Some(refusal::SCRATCH_UNUSABLE)
        );
        assert_eq!(
            code(u32::from(exit::SCRATCH_LOCKED)).as_deref(),
            Some(refusal::SCRATCH_LOCKED)
        );
        assert_eq!(
            code(u32::from(exit::FAILURE)).as_deref(),
            Some(refusal::FAILED)
        );
        assert_eq!(code(255).as_deref(), Some(refusal::FAILED));
    }

    #[test]
    fn reason_codes_are_distinct_and_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for code in refusal::ALL {
            assert!(code.starts_with("TRANSCODE_SSH_WORKER_"), "{code}");
            assert!(seen.insert(code), "{code} twice");
        }
    }
}
