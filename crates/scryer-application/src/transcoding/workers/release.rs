//! The latest worker release, and where a worker's version stands against it.
//!
//! Scryer asks GitHub for the newest release of the worker repository, and,
//! through the same [`LatestReleaseLookup`], of the managed ffmpeg's. The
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

/// What is known about a repository's newest release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LatestRelease<V> {
    /// No lookup has succeeded yet.
    Unknown,
    /// The repository has no published release.
    NoReleases,
    /// The newest published release.
    Known(V),
}

/// What is known about the newest worker release.
pub type LatestWorkerRelease = LatestRelease<Version>;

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

struct Kept<V> {
    at: Instant,
    release: LatestRelease<V>,
}

/// Where an answer about the newest release came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answered {
    /// The kept answer was young enough, or another call had just fetched
    /// it; this call asked nothing.
    Kept,
    /// This call asked GitHub.
    Asked,
}

/// An answer about the newest release, and where it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refreshed<V> {
    pub release: LatestRelease<V>,
    pub answered: Answered,
}

/// The kept answer about one repository's newest release, and the lookup
/// that refreshes it.
pub struct LatestReleaseLookup<V> {
    url: String,
    /// What the lookup is called in its rate-limit scope and errors.
    label: &'static str,
    /// Reads a release tag; a tag it refuses fails the lookup.
    parse_tag: fn(&str) -> Option<V>,
    client: OutboundHttpClient,
    kept: RwLock<Option<Kept<V>>>,
    in_flight: tokio::sync::Mutex<()>,
}

/// The newest worker release.
pub type WorkerReleaseLookup = LatestReleaseLookup<Version>;

impl WorkerReleaseLookup {
    /// A lookup against `url`; production uses [`WORKER_LATEST_RELEASE_URL`].
    pub fn new(url: impl Into<String>) -> Self {
        Self::with_tags(url, "worker release", parse_release_tag)
    }
}

impl<V: Clone> LatestReleaseLookup<V> {
    /// A lookup against the GitHub "latest release" answer at `url`, whose
    /// tag `parse_tag` reads.
    pub fn with_tags(
        url: impl Into<String>,
        label: &'static str,
        parse_tag: fn(&str) -> Option<V>,
    ) -> Self {
        Self {
            url: url.into(),
            label,
            parse_tag,
            client: OutboundHttpClient::new(
                scryer_outbound_http::generic_reqwest_client(),
                RateLimitRegistry::new(),
            ),
            kept: RwLock::new(None),
            in_flight: tokio::sync::Mutex::new(()),
        }
    }

    /// The kept answer. Never makes a request.
    pub fn latest(&self) -> LatestRelease<V> {
        self.kept
            .read()
            .ok()
            .and_then(|kept| kept.as_ref().map(|kept| kept.release.clone()))
            .unwrap_or(LatestRelease::Unknown)
    }

    fn fresh_within(&self, max_age: Duration) -> Option<LatestRelease<V>> {
        let kept = self.kept.read().ok()?;
        let kept = kept.as_ref()?;
        (kept.at.elapsed() < max_age).then(|| kept.release.clone())
    }

    /// Ask again when the kept answer is missing or stale. Callers that arrive
    /// while a lookup runs wait for it and share its answer. A failure leaves
    /// the kept answer as it was.
    pub async fn refresh_if_stale(&self) -> AppResult<LatestRelease<V>> {
        Ok(self.refresh_if_older_than(FRESH_FOR).await?.release)
    }

    /// [`Self::refresh_if_stale`], with a kept answer younger than `max_age`
    /// counting as fresh, saying whether this call asked or reused.
    pub async fn refresh_if_older_than(&self, max_age: Duration) -> AppResult<Refreshed<V>> {
        let kept = |release| Refreshed {
            release,
            answered: Answered::Kept,
        };
        if let Some(fresh) = self.fresh_within(max_age) {
            return Ok(kept(fresh));
        }
        let _flight = self.in_flight.lock().await;
        if let Some(fresh) = self.fresh_within(max_age) {
            return Ok(kept(fresh));
        }
        let release = self.fetch().await?;
        if let Ok(mut kept) = self.kept.write() {
            *kept = Some(Kept {
                at: Instant::now(),
                release: release.clone(),
            });
        }
        Ok(Refreshed {
            release,
            answered: Answered::Asked,
        })
    }

    async fn fetch(&self) -> AppResult<LatestRelease<V>> {
        let label = self.label;
        let url = reqwest::Url::parse(&self.url)
            .map_err(|error| AppError::Repository(format!("invalid {label} url: {error}")))?;
        let response = self
            .client
            .send(
                RequestPolicy::safe_read(
                    format!("latest-release:{label}"),
                    format!("{label} lookup"),
                )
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
            .map_err(|error| AppError::Repository(format!("{label} lookup failed: {error}")))?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(LatestRelease::NoReleases);
        }
        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "{label} lookup answered {}",
                response.status()
            )));
        }
        #[derive(Deserialize)]
        struct Release {
            tag_name: String,
        }
        let release: Release =
            scryer_outbound_http::read_json(response, MAX_RELEASE_RESPONSE_BYTES)
                .await
                .map_err(|error| match error {
                    scryer_outbound_http::BodyDecodeError::Read(error) => {
                        AppError::Repository(format!("{label} lookup failed: {error}"))
                    }
                    scryer_outbound_http::BodyDecodeError::TooLarge { .. } => {
                        AppError::Repository(format!("{label} response is too large"))
                    }
                    error @ (scryer_outbound_http::BodyDecodeError::InvalidUtf8
                    | scryer_outbound_http::BodyDecodeError::Json(_)
                    | scryer_outbound_http::BodyDecodeError::DecodeAborted) => {
                        AppError::Repository(format!("{label} response is not a release: {error}"))
                    }
                })?;
        (self.parse_tag)(&release.tag_name)
            .map(LatestRelease::Known)
            .ok_or_else(|| {
                AppError::Repository(format!(
                    "{label} tag {:?} is not a version",
                    release.tag_name
                ))
            })
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests;
