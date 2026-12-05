//! Remote transcode workers, as Scryer records them.
//!
//! An administrator registers a worker by name and receives a single-use
//! enrolment token, shown once and stored only as its BLAKE3 hash with an
//! expiry. The link that accepts workers is built elsewhere and does not exist
//! here yet: nothing dials, listens or consumes a token. What is here is the
//! record a worker's enrolment and check-ins will update, the list an
//! administrator sees, renaming, revocation and removal.
//!
//! Workers are kept until an administrator removes them. When the link uses
//! an enrolment token it burns it rather than deleting it: the token is tied
//! to the identity key that used it, so a worker whose welcome was lost can
//! present the same key and token again. Tokens are deleted when their worker
//! is revoked or removed, and by housekeeping once they expire.

pub mod check_in;
pub mod ffmpeg;
pub mod refusal;
pub mod release;

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, Duration, Utc};
use tokio::sync::Mutex;
use tracing::{info, warn};

pub use check_in::{FfmpegSource, WorkerCheckIn};
pub use ffmpeg::{
    FfmpegRelease, MIN_FFMPEG_RELEASE, WorkerProblem, ffmpeg_floor_problem, ffmpeg_meets_floor,
};
pub use release::{
    LINK_PROTOCOL_VERSION, LatestWorkerRelease, MAX_WORKER_VERSION_LEN, MIN_LINK_PROTOCOL_VERSION,
    WorkerProtocolRange, WorkerReleaseLookup, WorkerVersionStanding, version_standing,
};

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
    /// protocol is one Scryer speaks, and its ffmpeg meets
    /// [`MIN_FFMPEG_RELEASE`]. A worker that may not stays listed.
    pub takes_jobs: bool,
}

/// The workers and the newest release they are judged against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeWorkers {
    pub workers: Vec<TranscodeWorkerView>,
    pub latest_release: LatestWorkerRelease,
}

/// A newly registered worker and its enrolment token. The token is returned
/// here once and never again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisteredTranscodeWorker {
    pub worker: TranscodeWorkerView,
    pub enrolment_token: String,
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
    async fn create(&self, worker: TranscodeWorker, token_hash: String) -> AppResult<()>;
    async fn rename(&self, id: &str, name: &str) -> AppResult<()>;
    /// Mark the worker revoked and delete its enrolment tokens.
    async fn revoke(&self, id: &str, at: DateTime<Utc>) -> AppResult<()>;
    /// Delete the worker and its enrolment tokens.
    async fn remove(&self, id: &str) -> AppResult<()>;
    async fn record_check_in(&self, id: &str, record: WorkerCheckInRecord) -> AppResult<()>;
    /// Delete enrolment tokens that expired before `now`; returns how many.
    async fn delete_expired_enrolment_tokens(&self, now: DateTime<Utc>) -> AppResult<u64>;
}

/// Ends a worker's live connections. The accepting side of the link does not
/// exist yet, so the default does nothing.
#[async_trait]
pub trait TranscodeWorkerConnections: Send + Sync {
    async fn end_connections(&self, worker_id: &str);
}

/// No live connections to end.
pub struct NoTranscodeWorkerConnections;

#[async_trait]
impl TranscodeWorkerConnections for NoTranscodeWorkerConnections {
    async fn end_connections(&self, _worker_id: &str) {}
}

pub fn not_found(id: &str) -> AppError {
    AppError::not_found_reason(refusal::NOT_FOUND, format!("transcode worker {id}"))
}

pub fn name_taken(name: &str) -> AppError {
    AppError::validation_refused(
        refusal::NAME_TAKEN,
        format!("Another transcode worker is named {name:?}."),
    )
}

pub fn limit_reached() -> AppError {
    AppError::validation_refused_with_facts(
        refusal::LIMIT_REACHED,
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
            refusal::NAME_REQUIRED,
            "A transcode worker needs a name.",
        ));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::validation_refused(
            refusal::NAME_TOO_LONG,
            format!("A transcode worker's name is at most {MAX_NAME_CHARS} characters."),
        ));
    }
    Ok(name)
}

/// The BLAKE3 hash under which an enrolment token is stored.
pub fn enrolment_token_hash(token: &str) -> String {
    blake3::hash(token.as_bytes()).to_hex().to_string()
}

fn new_enrolment_token() -> AppResult<String> {
    let mut bytes = [0u8; ENROLMENT_TOKEN_BYTES];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| AppError::Repository("could not generate an enrolment token".to_string()))?;
    Ok(format!(
        "{ENROLMENT_TOKEN_PREFIX}{}",
        URL_SAFE_NO_PAD.encode(bytes)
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

fn view(
    worker: TranscodeWorker,
    latest: &LatestWorkerRelease,
    now: DateTime<Utc>,
) -> TranscodeWorkerView {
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
    let problems: Vec<WorkerProblem> = worker
        .check_in
        .is_some()
        .then(|| ffmpeg_floor_problem(ffmpeg_found, worker.ffmpeg_release))
        .flatten()
        .into_iter()
        .collect();
    let takes_jobs = status == WorkerStatus::Seen
        && !matches!(
            standing,
            WorkerVersionStanding::Refused | WorkerVersionStanding::TooNew
        )
        && ffmpeg_found
        && ffmpeg_meets_floor(worker.ffmpeg_release);
    TranscodeWorkerView {
        status,
        standing,
        problems,
        takes_jobs,
        worker,
    }
}

impl AppUseCase {
    async fn require_transcode_worker_admin(&self, actor: &User) -> AppResult<()> {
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

    /// Every registered worker, with the newest release as last looked up.
    pub async fn list_transcode_workers(&self, actor: &User) -> AppResult<TranscodeWorkers> {
        self.require_transcode_worker_admin(actor).await?;
        let latest = self.services.config.transcode_worker_releases.latest();
        let now = Utc::now();
        let workers = self
            .services
            .config
            .transcode_workers
            .list()
            .await?
            .into_iter()
            .map(|worker| view(worker, &latest, now))
            .collect();
        Ok(TranscodeWorkers {
            workers,
            latest_release: latest,
        })
    }

    /// Register a worker and issue its single-use enrolment token.
    pub async fn register_transcode_worker(
        &self,
        actor: &User,
        name: &str,
    ) -> AppResult<RegisteredTranscodeWorker> {
        self.require_transcode_worker_admin(actor).await?;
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
        };
        self.services
            .config
            .transcode_workers
            .create(worker.clone(), enrolment_token_hash(&token))
            .await?;
        info!(worker_id = %worker.id, "registered a transcode worker");
        let latest = self.services.config.transcode_worker_releases.latest();
        Ok(RegisteredTranscodeWorker {
            worker: view(worker, &latest, now),
            enrolment_token: token,
        })
    }

    pub async fn rename_transcode_worker(
        &self,
        actor: &User,
        id: &str,
        name: &str,
    ) -> AppResult<TranscodeWorkerView> {
        self.require_transcode_worker_admin(actor).await?;
        let name = checked_name(name)?;
        self.services
            .config
            .transcode_workers
            .rename(id, &name)
            .await?;
        let latest = self.services.config.transcode_worker_releases.latest();
        Ok(view(self.transcode_worker(id).await?, &latest, Utc::now()))
    }

    /// Revoke a worker: its token stops working and its live connections end.
    pub async fn revoke_transcode_worker(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<TranscodeWorkerView> {
        self.require_transcode_worker_admin(actor).await?;
        let worker = self.transcode_worker(id).await?;
        if worker.revoked_at.is_some() {
            return Err(AppError::validation_refused(
                refusal::ALREADY_REVOKED,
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
        let latest = self.services.config.transcode_worker_releases.latest();
        Ok(view(self.transcode_worker(id).await?, &latest, Utc::now()))
    }

    /// Remove a worker's record. Its live connections end first.
    pub async fn remove_transcode_worker(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_transcode_worker_admin(actor).await?;
        self.transcode_worker(id).await?;
        self.services
            .config
            .transcode_worker_connections
            .end_connections(id)
            .await;
        self.services.config.transcode_workers.remove(id).await?;
        info!(worker_id = %id, "removed a transcode worker");
        Ok(())
    }

    /// Record a worker's check-in. Called by the link once it exists; the
    /// worker is identified by the link, never by anything in the check-in.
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
            serde_json::to_string(&WorkerCheckIn {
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
            .await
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
    /// Token hash to worker id and expiry.
    tokens: HashMap<String, (String, DateTime<Utc>)>,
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

    async fn create(&self, worker: TranscodeWorker, token_hash: String) -> AppResult<()> {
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
            .insert(token_hash, (worker.id.clone(), expires));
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

    async fn revoke(&self, id: &str, at: DateTime<Utc>) -> AppResult<()> {
        let mut state = self.state.lock().await;
        let worker = state
            .workers
            .iter_mut()
            .find(|worker| worker.id == id)
            .ok_or_else(|| not_found(id))?;
        worker.revoked_at = Some(at);
        state.tokens.retain(|_, (worker_id, _)| worker_id != id);
        Ok(())
    }

    async fn remove(&self, id: &str) -> AppResult<()> {
        let mut state = self.state.lock().await;
        let before = state.workers.len();
        state.workers.retain(|worker| worker.id != id);
        if state.workers.len() == before {
            return Err(not_found(id));
        }
        state.tokens.retain(|_, (worker_id, _)| worker_id != id);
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
        worker.check_in = serde_json::from_str(&record.check_in_json).ok();
        Ok(())
    }

    async fn delete_expired_enrolment_tokens(&self, now: DateTime<Utc>) -> AppResult<u64> {
        let mut state = self.state.lock().await;
        let before = state.tokens.len();
        state.tokens.retain(|_, (_, expires)| *expires > now);
        Ok((before - state.tokens.len()) as u64)
    }
}

/// The default release lookup, against the worker repository on GitHub.
pub fn github_worker_release_lookup() -> Arc<WorkerReleaseLookup> {
    Arc::new(WorkerReleaseLookup::new(release::WORKER_LATEST_RELEASE_URL))
}
