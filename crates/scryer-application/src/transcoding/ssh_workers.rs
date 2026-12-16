//! SSH hosts that run Scryer's transcode worker. The operator installs
//! `scryer-transcode-worker` on the host; Scryer opens the host's SSH session
//! (the proxy configuration the host names, with its credentials and pinned
//! host key), starts the worker there with its link on the command's
//! standard input and output, and serves that stream as one worker
//! connection. From then on the host is an ordinary worker to the
//! dispatcher.
//!
//! SSH already proved who the host is, so there is no enrolment step: the
//! first start makes the host's worker record and keeps the key the worker
//! presents; every later start must present that same key.

use std::time::Duration;

use chrono::Utc;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, BufReader};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::transcoding::ssh_hosts::executor::{
    AbortOnDrop, ProxySshTranscodeExecutor, classify_tunnel_error,
};
use crate::transcoding::ssh_hosts::{DEFAULT_FFMPEG_PATH, TranscodeSshHost};
use crate::transcoding::workers::{
    ENROLMENT_TOKEN_LIFETIME, TranscodeWorker, WorkerEnrolment, enrolment_token_hash,
    new_enrolment_token,
};
use crate::{AppError, AppResult, AppUseCase};

/// Reason codes for starting a worker over SSH.
pub mod refusal {
    /// Scryer's worker link is not up, so there is nothing to serve a
    /// started worker on.
    pub const LINK_DOWN: &str = "TRANSCODE_SSH_WORKER_LINK_DOWN";
    /// The host's worker record was revoked; the host is not started.
    pub const REVOKED: &str = "TRANSCODE_SSH_WORKER_REVOKED";
    /// The started command gave no standard input or output to link over.
    pub const STREAMS_MISSING: &str = "TRANSCODE_SSH_WORKER_STREAMS_MISSING";
    /// The started worker's link handshake failed.
    pub const HANDSHAKE_FAILED: &str = "TRANSCODE_SSH_WORKER_HANDSHAKE_FAILED";

    pub const ALL: &[&str] = &[LINK_DOWN, REVOKED, STREAMS_MISSING, HANDSHAKE_FAILED];
}

/// The first wait before a host's worker is started again.
const FIRST_BACKOFF: Duration = Duration::from_secs(1);
/// The longest wait before a host's worker is started again.
const MAX_BACKOFF: Duration = Duration::from_secs(60);
/// A worker that ran at least this long starts again after the first wait.
const STEADY_RUN: Duration = Duration::from_secs(60);
/// The longest line of the worker's standard error kept for the log.
const MAX_STDERR_LINE: u64 = 8 * 1024;

/// A stream a started worker's link runs on.
pub trait WorkerStream: AsyncRead + AsyncWrite + Unpin + Send + 'static {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send + 'static> WorkerStream for T {}

/// Which worker record a started worker is, and the token that ties its
/// key to that record on its first start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartedWorker {
    pub worker_id: String,
    /// `Some` until the record holds a key: the worker's key is given to
    /// the record with it. `None` afterwards, when only the record's own
    /// key is taken.
    pub token: Option<String>,
}

pub fn link_down() -> AppError {
    AppError::validation_refused(
        refusal::LINK_DOWN,
        "The transcode worker link is not running, so a worker cannot be started over SSH.",
    )
}

/// The command that starts the worker on the host.
pub fn worker_argv(host: &TranscodeSshHost, worker_path: &str, core: &str) -> Vec<String> {
    let mut argv = vec![
        worker_path.to_string(),
        "--link-stdio".to_string(),
        "--core-fingerprint".to_string(),
        core.to_string(),
        "--scratch".to_string(),
        host.scratch_dir.clone(),
    ];
    if host.ffmpeg_path != DEFAULT_FFMPEG_PATH {
        argv.push("--ffmpeg".to_string());
        argv.push(host.ffmpeg_path.clone());
    }
    argv
}

impl AppUseCase {
    /// The worker record the host's started worker is, made on its first
    /// start with the host's id and name.
    pub async fn ssh_worker_seat(&self, host: &TranscodeSshHost) -> AppResult<StartedWorker> {
        let workers = &self.services.config.transcode_workers;
        match workers.get(&host.id).await? {
            Some(worker) if worker.revoked_at.is_some() => Err(AppError::validation_refused(
                refusal::REVOKED,
                "This SSH host's worker was revoked.",
            )),
            Some(worker) if worker.enrolment == WorkerEnrolment::Enrolled => Ok(StartedWorker {
                worker_id: worker.id,
                token: None,
            }),
            awaiting => {
                // A first start that never finished left a record with no
                // key: it is made again with a fresh token.
                if awaiting.is_some() {
                    workers.remove(&host.id).await?;
                }
                let token = new_enrolment_token()?;
                let now = Utc::now();
                let worker = TranscodeWorker {
                    id: host.id.clone(),
                    name: host.name.clone(),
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
                    ffmpeg_source: crate::transcoding::workers::FfmpegSource::Unknown,
                    check_in: None,
                    cpu_threads: host.cpu_threads,
                };
                workers.create(worker, enrolment_token_hash(&token)).await?;
                Ok(StartedWorker {
                    worker_id: host.id.clone(),
                    token: Some(token),
                })
            }
        }
    }

    /// Start the host's worker once and serve it until its stream ends.
    pub async fn run_ssh_worker_once(&self, host_id: &str, worker_path: &str) -> AppResult<()> {
        let host = self
            .services
            .config
            .transcode_executors
            .get_ssh_host(host_id)
            .await?
            .ok_or_else(|| crate::transcoding::ssh_hosts::not_found(host_id))?;
        let connections = self.services.config.transcode_worker_connections.clone();
        let core = connections.core_fingerprint().ok_or_else(link_down)?;
        let seat = self.ssh_worker_seat(&host).await?;
        let session =
            ProxySshTranscodeExecutor::new(self.services.integrations.proxy_configs.clone())
                .session(&host)
                .await?;
        let mut command = session
            .provider()
            .exec(&worker_argv(&host, worker_path, &core))
            .await
            .map_err(|error| classify_tunnel_error(&error).into_app_error())?;
        let (Some(stdin), Some(stdout)) = (command.stdin.take(), command.stdout.take()) else {
            return Err(AppError::validation_refused(
                refusal::STREAMS_MISSING,
                "The worker started over SSH gave no streams to link over.",
            ));
        };
        // Standard error is the worker's local log; it is read on its own
        // task, as a slow reader of one stream holds back the connection.
        let _stderr = command.stderr.take().map(|stderr| {
            let host_id = host.id.clone();
            AbortOnDrop::spawn(log_stderr(stderr, host_id))
        });
        info!(ssh_host_id = %host.id, "started the transcode worker over SSH");
        let served = connections
            .serve_started(
                seat,
                format!("SSH host {}", host.name),
                Box::new(tokio::io::join(stdout, stdin)),
            )
            .await;
        // Dropping the command closes the channel, which ends the worker.
        drop(command);
        served
    }

    /// Keep the host's worker running until `stop`: start it, serve it, and
    /// start it again after a wait that grows while starts keep failing.
    pub async fn run_ssh_worker(&self, host_id: &str, worker_path: &str, stop: CancellationToken) {
        let mut backoff = FIRST_BACKOFF;
        loop {
            let started = tokio::time::Instant::now();
            let ran = tokio::select! {
                () = stop.cancelled() => return,
                ran = self.run_ssh_worker_once(host_id, worker_path) => ran,
            };
            match ran {
                Ok(()) => info!(ssh_host_id = %host_id, "the SSH host's transcode worker ended"),
                Err(error) => {
                    warn!(ssh_host_id = %host_id, error = %error, "the SSH host's transcode worker stopped")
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

/// Log the worker's standard error, a line at a time, each cut to
/// [`MAX_STDERR_LINE`] bytes.
async fn log_stderr(stderr: impl AsyncRead + Unpin, host_id: String) {
    let mut reader = BufReader::new(stderr);
    let mut line = Vec::new();
    loop {
        line.clear();
        match (&mut reader)
            .take(MAX_STDERR_LINE)
            .read_until(b'\n', &mut line)
            .await
        {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        if line.last() != Some(&b'\n') {
            // A cut line: drop the rest of it.
            let mut rest = Vec::new();
            let _ = reader.read_until(b'\n', &mut rest).await;
        }
        let text = String::from_utf8_lossy(&line);
        info!(target: "scryer::transcode_worker", ssh_host_id = %host_id, "{}", text.trim_end());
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
