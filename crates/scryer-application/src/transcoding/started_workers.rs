//! Workers Scryer starts itself, whose link runs on a stream Scryer already
//! holds (the standard streams of a command it ran over SSH, or an
//! in-memory pipe to a worker in its own process), rather than a connection
//! the worker dialled.
//!
//! Each such worker has a seat: the worker record it is, under an executor
//! id the caller owns, with the display name and thread setting the record
//! copies. There is no enrolment step. The first start makes the record and
//! keeps the key the worker presents; every later start must present that
//! same key, until an operator resets it.

use std::sync::Mutex;

use chrono::{DateTime, Utc};
use tokio::io::{AsyncRead, AsyncWrite};
use tracing::info;

use crate::transcoding::threads::ExecutorThreads;
use crate::transcoding::workers::{
    ENROLMENT_TOKEN_LIFETIME, FfmpegSource, TranscodeWorker, WorkerEnrolment, enrolment_token_hash,
    new_enrolment_token,
};
use crate::{AppError, AppResult, AppUseCase};

/// Reason codes for serving a worker Scryer started.
pub mod refusal {
    /// Scryer's worker link is not up, so there is nothing to serve a
    /// started worker on.
    pub const LINK_DOWN: &str = "TRANSCODE_STARTED_WORKER_LINK_DOWN";
    /// The worker's record was revoked; it is not started.
    pub const REVOKED: &str = "TRANSCODE_STARTED_WORKER_REVOKED";
    /// The worker presented a key other than the one its record keeps.
    pub const KEY_MISMATCH: &str = "TRANSCODE_STARTED_WORKER_KEY_MISMATCH";
    /// The worker speaks a link protocol Scryer does not.
    pub const PROTOCOL_MISMATCH: &str = "TRANSCODE_STARTED_WORKER_PROTOCOL_MISMATCH";
    /// The worker's link handshake failed for another reason.
    pub const HANDSHAKE_FAILED: &str = "TRANSCODE_STARTED_WORKER_HANDSHAKE_FAILED";
    /// There is no started worker with this executor id.
    pub const NOT_FOUND: &str = "TRANSCODE_STARTED_WORKER_NOT_FOUND";

    pub const ALL: &[&str] = &[
        LINK_DOWN,
        REVOKED,
        KEY_MISMATCH,
        PROTOCOL_MISMATCH,
        HANDSHAKE_FAILED,
        NOT_FOUND,
    ];
}

/// The executor id of a worker Scryer starts: `<kind>:<id>`. An enrolled
/// worker's id is a UUID, which never holds a colon, so the two never meet.
pub fn started_worker_id(kind: &str, id: &str) -> String {
    format!("{kind}:{id}")
}

/// Whether an executor id names a worker Scryer starts.
pub fn is_started_worker_id(id: &str) -> bool {
    id.contains(':')
}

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

/// The seat of a worker Scryer starts: its executor id, and what its record
/// copies. Keep one for as long as the worker is kept running: it holds the
/// first-start token in memory, so starting again does not write the
/// record again.
#[derive(Debug)]
pub struct StartedWorkerSeat {
    pub executor_id: String,
    pub name: String,
    pub cpu_threads: ExecutorThreads,
    minted: Mutex<Option<(String, DateTime<Utc>)>>,
}

impl StartedWorkerSeat {
    pub fn new(executor_id: String, name: String, cpu_threads: ExecutorThreads) -> Self {
        Self {
            executor_id,
            name,
            cpu_threads,
            minted: Mutex::new(None),
        }
    }

    fn minted(&self) -> Option<String> {
        let minted = self.minted.lock().unwrap_or_else(|p| p.into_inner());
        minted
            .as_ref()
            .filter(|(_, expires)| *expires > Utc::now())
            .map(|(token, _)| token.clone())
    }

    fn keep(&self, token: String, expires: DateTime<Utc>) {
        *self.minted.lock().unwrap_or_else(|p| p.into_inner()) = Some((token, expires));
    }
}

pub fn link_down() -> AppError {
    AppError::validation_refused(
        refusal::LINK_DOWN,
        "The transcode worker link is not running, so a started worker cannot be served.",
    )
}

pub fn revoked() -> AppError {
    AppError::validation_refused(refusal::REVOKED, "This worker was revoked.")
}

impl AppUseCase {
    /// The worker record the seat's worker is. The first start makes it,
    /// awaiting the worker's key; a record that holds a key takes the
    /// seat's name and threads when they changed. Writes only when the
    /// record is missing, its first-start token is not in hand or has
    /// expired, or what it copies changed.
    pub async fn started_worker_seat(&self, seat: &StartedWorkerSeat) -> AppResult<StartedWorker> {
        let workers = &self.services.config.transcode_workers;
        let record = workers.get(&seat.executor_id).await?;
        match record {
            Some(worker) if worker.revoked_at.is_some() => Err(revoked()),
            Some(worker) if worker.enrolment == WorkerEnrolment::Enrolled => {
                if worker.name != seat.name {
                    workers.rename(&worker.id, &seat.name).await?;
                }
                if worker.cpu_threads != seat.cpu_threads {
                    workers
                        .set_cpu_threads(&worker.id, seat.cpu_threads)
                        .await?;
                }
                Ok(StartedWorker {
                    worker_id: worker.id,
                    token: None,
                })
            }
            Some(worker)
                if worker.name == seat.name
                    && worker.cpu_threads == seat.cpu_threads
                    && let Some(token) = seat.minted() =>
            {
                Ok(StartedWorker {
                    worker_id: worker.id,
                    token: Some(token),
                })
            }
            awaiting => {
                // A first start that never finished, or one whose token is
                // no longer in hand, is made again with a fresh token.
                if awaiting.is_some() {
                    workers.remove(&seat.executor_id).await?;
                }
                let token = new_enrolment_token()?;
                let now = Utc::now();
                let expires = now + ENROLMENT_TOKEN_LIFETIME;
                let worker = TranscodeWorker {
                    id: seat.executor_id.clone(),
                    name: seat.name.clone(),
                    enrolment: WorkerEnrolment::Awaiting,
                    enrolment_expires_at: Some(expires),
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
                    cpu_threads: seat.cpu_threads,
                };
                workers.create(worker, enrolment_token_hash(&token)).await?;
                seat.keep(token.clone(), expires);
                Ok(StartedWorker {
                    worker_id: seat.executor_id.clone(),
                    token: Some(token),
                })
            }
        }
    }

    /// Serve a worker Scryer started on `io`, under the seat's executor id,
    /// until its stream ends. `peer` describes the stream for the log.
    pub async fn serve_started_worker(
        &self,
        seat: &StartedWorkerSeat,
        peer: &str,
        io: Box<dyn WorkerStream>,
    ) -> AppResult<()> {
        let connections = self.services.config.transcode_worker_connections.clone();
        if connections.core_fingerprint().is_none() {
            return Err(link_down());
        }
        let started = self.started_worker_seat(seat).await?;
        connections
            .serve_started(started, peer.to_string(), io)
            .await
    }

    /// The fingerprint a started worker pins Scryer's link key to, when the
    /// link is up.
    pub fn started_worker_core_fingerprint(&self) -> AppResult<String> {
        self.services
            .config
            .transcode_worker_connections
            .core_fingerprint()
            .ok_or_else(link_down)
    }

    /// Forget the key a started worker's record keeps, so the next start
    /// takes the key that worker presents then. Its live connection ends.
    /// The caller checks the actor's permission.
    pub(crate) async fn reset_started_worker_key(&self, executor_id: &str) -> AppResult<()> {
        let workers = &self.services.config.transcode_workers;
        match workers.get(executor_id).await? {
            None => Err(AppError::validation_refused(
                refusal::NOT_FOUND,
                "There is no started worker to reset.",
            )),
            Some(worker) if worker.revoked_at.is_some() => Err(revoked()),
            Some(_) => {
                self.services
                    .config
                    .transcode_worker_connections
                    .end_connections(executor_id)
                    .await;
                workers.remove(executor_id).await?;
                info!(worker_id = %executor_id, "reset a started transcode worker's key");
                self.ring_transcode_queue();
                Ok(())
            }
        }
    }

    /// Remove a started worker's record, ending its live connection. Nothing
    /// to remove is not an error.
    pub(crate) async fn remove_started_worker(&self, executor_id: &str) -> AppResult<()> {
        let workers = &self.services.config.transcode_workers;
        if workers.get(executor_id).await?.is_none() {
            return Ok(());
        }
        self.services
            .config
            .transcode_worker_connections
            .end_connections(executor_id)
            .await;
        workers.remove(executor_id).await?;
        self.services
            .config
            .transcode_worker_metrics
            .forget(executor_id);
        self.ring_transcode_queue();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::refusal;

    #[test]
    fn reason_codes_are_distinct_and_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for code in refusal::ALL {
            assert!(code.starts_with("TRANSCODE_STARTED_WORKER_"), "{code}");
            assert!(seen.insert(code), "{code} twice");
        }
    }
}
