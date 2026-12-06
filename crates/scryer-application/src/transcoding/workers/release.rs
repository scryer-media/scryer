//! The latest worker release, and where a worker's version stands against it.
//!
//! Scryer asks GitHub for the newest release of the worker repository. The
//! answer is kept in memory: a lookup is made only by the background refresh,
//! one at a time, and only when the kept answer is older than
//! [`FRESH_FOR`]. A failed lookup is never kept as an answer; the previous one
//! stays. The request carries no instance or user detail.

use std::sync::RwLock;
use std::time::{Duration, Instant};

use scryer_outbound_http::{OutboundHttpClient, RateLimitRegistry, RequestPolicy};
use semver::Version;
use serde::Deserialize;

use crate::{AppError, AppResult};

/// The newest published release of the worker.
pub const WORKER_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/scryer-media/scryer-transcode/releases/latest";

/// The link protocol Scryer speaks (the link's `PROTOCOL_VERSION`). A worker
/// whose newest protocol is older is behind.
pub const LINK_PROTOCOL_VERSION: i64 = 1;
/// The oldest link protocol Scryer accepts (the link's
/// `MIN_PROTOCOL_VERSION`). Workers below it are refused.
pub const MIN_LINK_PROTOCOL_VERSION: i64 = 1;
/// The longest worker version accepted (the link's `MAX_VERSION_LEN`).
pub const MAX_WORKER_VERSION_LEN: usize = 64;

/// The link protocols a worker speaks, newest and oldest (the link's
/// `ProtocolRange`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkerProtocolRange {
    pub current: i64,
    pub min: i64,
}

/// How long a kept answer is used before the background refresh asks again.
pub const FRESH_FOR: Duration = Duration::from_secs(6 * 60 * 60);

/// The largest release response read.
const MAX_RELEASE_RESPONSE_BYTES: usize = 256 * 1024;

/// What is known about the newest worker release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LatestWorkerRelease {
    /// No lookup has succeeded yet.
    Unknown,
    /// The repository has no published release.
    NoReleases,
    /// The newest published release.
    Known(Version),
}

/// Where a worker's reported version stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerVersionStanding {
    /// The worker has not reported a version yet, or reported one that is
    /// not a version.
    NotReported,
    /// The worker's newest link protocol is older than Scryer accepts; the
    /// worker needs an upgrade before it is used.
    Refused,
    /// The worker's oldest link protocol is newer than Scryer speaks; Scryer
    /// needs an upgrade before the worker is used.
    TooNew,
    /// The newest release is not known, so the version cannot be judged.
    LatestUnknown,
    /// The worker is at, or ahead of, the newest release.
    Current,
    /// A newer release exists, or the worker speaks an older protocol than
    /// Scryer; the worker is used and needs an upgrade.
    Behind,
}

/// Judge a worker's reported version and protocols the way the link's
/// `judge` does: a protocol range Scryer cannot negotiate refuses it;
/// otherwise it is behind when a newer release exists or its newest
/// protocol is older than Scryer's. With no release published it is judged
/// on protocol alone.
pub fn version_standing(
    worker_version: Option<&str>,
    protocol: Option<WorkerProtocolRange>,
    latest: &LatestWorkerRelease,
) -> WorkerVersionStanding {
    if let Some(protocol) = protocol {
        if protocol.current < MIN_LINK_PROTOCOL_VERSION {
            return WorkerVersionStanding::Refused;
        }
        if protocol.min > LINK_PROTOCOL_VERSION {
            return WorkerVersionStanding::TooNew;
        }
    }
    let Some(reported) = worker_version.and_then(parse_worker_version) else {
        return WorkerVersionStanding::NotReported;
    };
    let protocol_behind = protocol.is_some_and(|protocol| protocol.current < LINK_PROTOCOL_VERSION);
    match latest {
        LatestWorkerRelease::Known(latest) if reported < *latest => WorkerVersionStanding::Behind,
        _ if protocol_behind => WorkerVersionStanding::Behind,
        LatestWorkerRelease::Known(_) | LatestWorkerRelease::NoReleases => {
            WorkerVersionStanding::Current
        }
        LatestWorkerRelease::Unknown => WorkerVersionStanding::LatestUnknown,
    }
}

/// A worker's version as the link accepts one: a semantic version of at most
/// [`MAX_WORKER_VERSION_LEN`] bytes, with no `v` prefix and no build metadata.
pub fn parse_worker_version(value: &str) -> Option<Version> {
    if value.len() > MAX_WORKER_VERSION_LEN {
        return None;
    }
    Version::parse(value)
        .ok()
        .filter(|version| version.build.is_empty())
}

/// A release tag, which may carry a `v` prefix.
fn parse_release_tag(value: &str) -> Option<Version> {
    let value = value.trim();
    parse_worker_version(value.strip_prefix('v').unwrap_or(value))
}

struct Kept {
    at: Instant,
    release: LatestWorkerRelease,
}

/// The kept answer and the lookup that refreshes it.
pub struct WorkerReleaseLookup {
    url: String,
    client: OutboundHttpClient,
    kept: RwLock<Option<Kept>>,
    in_flight: tokio::sync::Mutex<()>,
}

impl WorkerReleaseLookup {
    /// A lookup against `url`; production uses [`WORKER_LATEST_RELEASE_URL`].
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            client: OutboundHttpClient::new(
                scryer_outbound_http::generic_reqwest_client(),
                RateLimitRegistry::new(),
            ),
            kept: RwLock::new(None),
            in_flight: tokio::sync::Mutex::new(()),
        }
    }

    /// The kept answer. Never makes a request.
    pub fn latest(&self) -> LatestWorkerRelease {
        self.kept
            .read()
            .ok()
            .and_then(|kept| kept.as_ref().map(|kept| kept.release.clone()))
            .unwrap_or(LatestWorkerRelease::Unknown)
    }

    fn fresh(&self) -> Option<LatestWorkerRelease> {
        let kept = self.kept.read().ok()?;
        let kept = kept.as_ref()?;
        (kept.at.elapsed() < FRESH_FOR).then(|| kept.release.clone())
    }

    /// Ask again when the kept answer is missing or stale. Callers that arrive
    /// while a lookup runs wait for it and share its answer. A failure leaves
    /// the kept answer as it was.
    pub async fn refresh_if_stale(&self) -> AppResult<LatestWorkerRelease> {
        if let Some(fresh) = self.fresh() {
            return Ok(fresh);
        }
        let _flight = self.in_flight.lock().await;
        if let Some(fresh) = self.fresh() {
            return Ok(fresh);
        }
        let release = self.fetch().await?;
        if let Ok(mut kept) = self.kept.write() {
            *kept = Some(Kept {
                at: Instant::now(),
                release: release.clone(),
            });
        }
        Ok(release)
    }

    async fn fetch(&self) -> AppResult<LatestWorkerRelease> {
        let url = reqwest::Url::parse(&self.url).map_err(|error| {
            AppError::Repository(format!("invalid worker release url: {error}"))
        })?;
        let response = self
            .client
            .send(
                RequestPolicy::safe_read("transcode-worker-release", "worker release lookup")
                    .with_max_retries(1),
                || {
                    self.client
                        .client()
                        .get(url.clone())
                        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
                        .header(reqwest::header::USER_AGENT, "scryer")
                },
            )
            .await
            .map_err(|error| {
                AppError::Repository(format!("worker release lookup failed: {error}"))
            })?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(LatestWorkerRelease::NoReleases);
        }
        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "worker release lookup answered {}",
                response.status()
            )));
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_RELEASE_RESPONSE_BYTES as u64)
        {
            return Err(AppError::Repository(
                "worker release response is too large".to_string(),
            ));
        }
        let body = response.bytes().await.map_err(|error| {
            AppError::Repository(format!("worker release lookup failed: {error}"))
        })?;
        if body.len() > MAX_RELEASE_RESPONSE_BYTES {
            return Err(AppError::Repository(
                "worker release response is too large".to_string(),
            ));
        }
        #[derive(Deserialize)]
        struct Release {
            tag_name: String,
        }
        let release: Release = serde_json::from_slice(&body).map_err(|error| {
            AppError::Repository(format!("worker release response is not a release: {error}"))
        })?;
        parse_release_tag(&release.tag_name)
            .map(LatestWorkerRelease::Known)
            .ok_or_else(|| {
                AppError::Repository(format!(
                    "worker release tag {:?} is not a version",
                    release.tag_name
                ))
            })
    }
}

#[cfg(test)]
mod tests;
