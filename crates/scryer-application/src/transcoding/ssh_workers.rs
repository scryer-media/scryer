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

use std::time::Duration;

use scryer_transcode_link::exit;
use scryer_tunnel::RemoteExit;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};

use crate::transcoding::driven::AbortOnDrop;
use crate::transcoding::ssh_hosts::dispatch::executor_id;
use crate::transcoding::ssh_hosts::executor::{ProxySshTranscodeExecutor, classify_tunnel_error};
use crate::transcoding::ssh_hosts::{DEFAULT_FFMPEG_PATH, TranscodeSshHost};
use crate::transcoding::started_workers::{self, StartedWorkerSeat};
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

/// The first wait before a host's worker is started again.
const FIRST_BACKOFF: Duration = Duration::from_secs(1);
/// The longest wait before a host's worker is started again.
const MAX_BACKOFF: Duration = Duration::from_secs(60);
/// A worker that ran at least this long starts again after the first wait.
const STEADY_RUN: Duration = Duration::from_secs(60);
/// How long the host is given to report the worker's exit once its stream
/// ended.
const EXIT_WAIT: Duration = Duration::from_secs(10);
/// The longest line of the worker's standard error kept for the log.
const MAX_STDERR_LINE: usize = 8 * 1024;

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
    StartedWorkerSeat::new(executor_id(&host.id), host.name.clone(), host.cpu_threads)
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

    /// Start the host's worker once and serve it until its stream ends.
    pub async fn run_ssh_worker_once(
        &self,
        host: &TranscodeSshHost,
        worker_path: &str,
        seat: &StartedWorkerSeat,
    ) -> AppResult<()> {
        let core = self.started_worker_core_fingerprint()?;
        let session =
            ProxySshTranscodeExecutor::new(self.services.integrations.proxy_configs.clone())
                .session(host)
                .await?;
        let mut command = session
            .provider()
            .exec(&worker_argv(host, worker_path, &core))
            .await
            .map_err(|error| classify_tunnel_error(&error).into_app_error())?;
        let (Some(stdin), Some(stdout)) = (command.stdin.take(), command.stdout.take()) else {
            return Err(AppError::validation_refused(
                refusal::STREAMS_MISSING,
                "The worker started over SSH gave no streams to link over.",
            ));
        };
        // Standard error is read on its own task, as a slow reader of one
        // stream holds back the connection.
        let _stderr = command.stderr.take().map(|stderr| {
            let host_id = host.id.clone();
            AbortOnDrop::spawn(log_stderr(stderr, host_id))
        });
        info!(ssh_host_id = %host.id, "started the transcode worker over SSH");
        let served = self
            .serve_started_worker(
                seat,
                &format!("SSH host {}", host.name),
                Box::new(tokio::io::join(stdout, stdin)),
            )
            .await;
        // The exit names a worker that never linked better than the link
        // can; a worker that ran is ended by closing its channel.
        let exit = match &served {
            Ok(()) => None,
            Err(_) => tokio::time::timeout(EXIT_WAIT, command.wait())
                .await
                .ok()
                .and_then(Result::ok),
        };
        drop(command);
        match exit.as_ref().and_then(exit_refusal) {
            Some(error) => Err(error),
            None => served,
        }
    }

    /// Keep the host's worker running until `stop`: start it, serve it, and
    /// start it again after a wait that grows while starts keep failing.
    /// Ends by itself when the host's worker is revoked.
    pub async fn run_ssh_worker(
        &self,
        host: &TranscodeSshHost,
        worker_path: &str,
        stop: CancellationToken,
    ) {
        let seat = ssh_worker_seat(host);
        let mut backoff = FIRST_BACKOFF;
        loop {
            let started = tokio::time::Instant::now();
            let ran = tokio::select! {
                () = stop.cancelled() => return,
                ran = self.run_ssh_worker_once(host, worker_path, &seat) => ran,
            };
            match ran {
                Ok(()) => info!(ssh_host_id = %host.id, "the SSH host's transcode worker ended"),
                Err(error) => {
                    warn!(ssh_host_id = %host.id, reason = ?error.validation_reason(), error = %error, "the SSH host's transcode worker stopped");
                    if error.validation_reason() == Some(started_workers::refusal::REVOKED) {
                        return;
                    }
                }
            }
            if started.elapsed() >= STEADY_RUN {
                backoff = FIRST_BACKOFF;
            }
            tokio::select! {
                () = stop.cancelled() => return,
                () = tokio::time::sleep(backoff) => {}
            }
            backoff = (backoff * 2).min(MAX_BACKOFF);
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
    use super::refusal;

    #[test]
    fn reason_codes_are_distinct_and_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for code in refusal::ALL {
            assert!(code.starts_with("TRANSCODE_SSH_WORKER_"), "{code}");
            assert!(seen.insert(code), "{code} twice");
        }
    }
}
