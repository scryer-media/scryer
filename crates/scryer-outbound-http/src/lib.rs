#![cfg_attr(test, allow(clippy::disallowed_methods))]
#[cfg(any(target_os = "android", test))]
mod android_roots;

/// The root certificates Android trusts, for a TLS client that is not built
/// here: the file the app names in `SSL_CERT_FILE`, the user's own roots
/// included, or the system's certificate folders when it names none.
#[cfg(target_os = "android")]
pub fn android_system_roots() -> Result<Vec<rustls::pki_types::CertificateDer<'static>>, String> {
    android_roots::system_roots()
}

use std::borrow::Cow;
use std::collections::HashMap;
use std::convert::Infallible;
use std::fmt;
use std::future::Future;
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::num::NonZeroU32;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::Duration;

use chrono::{DateTime, Utc};
use governor::clock::Clock;
use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use metrics::{counter, gauge, histogram};
use reqwest::header::{HeaderMap, LOCATION, RETRY_AFTER};
use reqwest::{
    Certificate, Client, RequestBuilder, Response, StatusCode, blocking::Client as BlockingClient,
};
use thiserror::Error;
use tokio::time::{Instant, sleep};
use tracing::debug;

mod oauth_transport;
pub use oauth_transport::OAuthTransport;
mod plugin_request_marker;
pub use plugin_request_marker::{
    PLUGIN_REQUEST_MARKER_HEADER, PluginRequestMarkerUnavailable, carries_plugin_request_marker,
    is_plugin_request_marker_header, plugin_request_marker,
};

/// Publishes when a destination's cooldown window expires.
///
/// There is deliberately no clearing hook: a cooldown ends by the wall clock
/// running past it, so operators evaluate `metric > time()` rather than relying
/// on something to zero the series. One 429 can arm a cooldown that silently
/// blanks searches for hours, and this is the only place that becomes visible.
fn record_destination_cooldown_until(destination: &DestinationKey, cooldown_until: DateTime<Utc>) {
    gauge!(
        "scryer_outbound_http_destination_cooldown_until_timestamp_seconds",
        "destination" => destination.to_string()
    )
    .set(cooldown_until.timestamp() as f64);
}

/// Registers HELP text for every `scryer_outbound_http_*` family.
///
/// Must be called with the target recorder already installed — `describe_*!`
/// against the no-op recorder silently loses the text.
pub fn describe_outbound_http_metrics() {
    metrics::describe_gauge!(
        "scryer_outbound_http_destination_cooldown_until_timestamp_seconds",
        metrics::Unit::Seconds,
        "Unix timestamp the current cooldown for an outbound destination expires at. A cooldown is active while this exceeds the current time; nothing clears the series when it lapses."
    );
    metrics::describe_counter!(
        "scryer_outbound_http_destination_cooldown_wait_total",
        "Outbound requests that had to wait out a destination cooldown before dispatch, labelled by destination and request label."
    );
    metrics::describe_histogram!(
        "scryer_outbound_http_destination_cooldown_wait_seconds",
        metrics::Unit::Seconds,
        "How long an outbound request waited for a destination cooldown to lapse before dispatch."
    );
    metrics::describe_counter!(
        "scryer_outbound_http_host_rps_wait_total",
        "Outbound requests that had to wait for a per-host requests-per-second permit, labelled by host and request label."
    );
    metrics::describe_histogram!(
        "scryer_outbound_http_host_rps_wait_seconds",
        metrics::Unit::Seconds,
        "How long an outbound request waited for a per-host requests-per-second permit, labelled by host and request label."
    );
    metrics::describe_counter!(
        "scryer_outbound_http_rate_limited_total",
        "Outbound responses that reported an upstream rate limit, labelled by rate-limit scope, request label and the source the retry-after came from."
    );
    metrics::describe_counter!(
        "scryer_outbound_http_transport_retry_total",
        "Outbound request attempts retried after a transport-level failure, labelled by rate-limit scope and request label."
    );
    metrics::describe_histogram!(
        "scryer_outbound_http_transport_backoff_seconds",
        metrics::Unit::Seconds,
        "Backoff slept between outbound transport retry attempts, labelled by rate-limit scope and request label."
    );
    metrics::describe_counter!(
        "scryer_outbound_http_429_total",
        "Outbound HTTP 429 responses received, labelled by rate-limit scope, request label and the source of the retry-after hint."
    );
    metrics::describe_counter!(
        "scryer_outbound_http_body_rejected_total",
        "Response bodies refused while being read or decoded, labelled by reason: read_failed, too_large, invalid_utf8, decode_failed or decode_aborted."
    );
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RateLimitScopeKey(Arc<str>);

impl RateLimitScopeKey {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RateLimitScopeKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for RateLimitScopeKey {
    fn from(value: &str) -> Self {
        Self(Arc::<str>::from(value))
    }
}

impl From<String> for RateLimitScopeKey {
    fn from(value: String) -> Self {
        Self(Arc::<str>::from(value))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryMode {
    SafeRead,
    ExplicitMutationRetry,
    NoRetry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedirectMode {
    NoFollow,
    TrustedFollow { max_hops: usize },
}

/// Matches the hop budget reqwest's default redirect policy allowed before
/// outbound requests moved to manual redirect handling.
pub const DEFAULT_TRUSTED_REDIRECT_HOPS: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryAfterSource {
    HttpDate,
    Seconds,
    FallbackBackoff,
    ExistingCooldown,
}

impl RetryAfterSource {
    pub fn as_persistent_str(self) -> &'static str {
        match self {
            Self::HttpDate => "http_date",
            Self::Seconds => "seconds",
            Self::FallbackBackoff => "fallback_backoff",
            Self::ExistingCooldown => "existing_cooldown",
        }
    }

    pub fn from_persistent_str(value: &str) -> Option<Self> {
        match value {
            "http_date" => Some(Self::HttpDate),
            "seconds" => Some(Self::Seconds),
            "fallback_backoff" => Some(Self::FallbackBackoff),
            "existing_cooldown" => Some(Self::ExistingCooldown),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RateLimitRegistrySnapshot {
    pub host_rps: Vec<HostRpsSnapshotEntry>,
    pub destination_cooldowns: Vec<DestinationCooldownSnapshotEntry>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HostRpsSnapshotEntry {
    pub host_key: HostKey,
    pub lane: Arc<str>,
    pub available_in: Duration,
    pub profile: HostRpsProfile,
    pub profile_source: HostRpsProfileSource,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DestinationCooldownSnapshotEntry {
    pub destination_key: DestinationKey,
    pub available_in: Duration,
}

/// Why a destination refused, for the refusals whose words are known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DestinationCooldownReason {
    /// Prowlarr refused because it has disabled the indexer itself.
    ProwlarrDisabled,
}

impl DestinationCooldownReason {
    /// The stable code kept beside the cooldown.
    pub const fn code(self) -> &'static str {
        match self {
            Self::ProwlarrDisabled => "INDEXER_PROWLARR_DISABLED",
        }
    }

    /// The reason a stored code names; `None` for one this build does not know.
    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "INDEXER_PROWLARR_DISABLED" => Some(Self::ProwlarrDisabled),
            _ => None,
        }
    }
}

/// The one place Prowlarr's wording is read. Its query and grab limits answer
/// 429 too, with other words, and get no reason.
pub fn prowlarr_refusal_reason(refusal: &str) -> Option<DestinationCooldownReason> {
    refusal
        .contains("Indexer is disabled till")
        .then_some(DestinationCooldownReason::ProwlarrDisabled)
}

#[derive(Clone, Debug, PartialEq)]
pub struct PersistedDestinationCooldown {
    pub destination_key: DestinationKey,
    pub cooldown_until: DateTime<Utc>,
    pub retry_after: Option<Duration>,
    pub source: RetryAfterSource,
    pub status_code: Option<u16>,
    pub message: Option<String>,
    /// Why the destination refused, as a stable code such as
    /// [`DestinationCooldownReason::ProwlarrDisabled`]'s, kept as it was
    /// stored; `None` for a wait with no known reason.
    pub reason_code: Option<String>,
    pub observed_at: DateTime<Utc>,
}

fn destination_cooldown_is_newer_or_equal(
    candidate: &PersistedDestinationCooldown,
    existing: &PersistedDestinationCooldown,
) -> bool {
    candidate.observed_at > existing.observed_at
        || (candidate.observed_at == existing.observed_at
            && candidate.cooldown_until >= existing.cooldown_until)
}

#[derive(Clone, Debug)]
pub struct RequestPolicy {
    pub scope: RateLimitScopeKey,
    pub request_label: Cow<'static, str>,
    pub retry_mode: RetryMode,
    pub max_retries: u32,
    pub base_backoff: Duration,
    pub max_backoff: Duration,
    /// Longest this caller will wait in-line for an active destination
    /// cooldown before failing fast with [`OutboundHttpError::RateLimited`].
    /// It does not shorten the recorded cooldown.
    pub max_inline_cooldown_wait: Duration,
    pub redirect_mode: RedirectMode,
    pub host_rps_override: Option<HostRpsRequestOverride>,
    pub destination_cooldown_override: Option<DestinationKey>,
    /// Set for a Prowlarr child: the reason of a 429, read by the response
    /// observer, is recorded together with the cooldown it starts.
    pub prowlarr_refusal: Option<Arc<ProwlarrRefusal>>,
}

impl RequestPolicy {
    pub fn new(
        scope: impl Into<RateLimitScopeKey>,
        request_label: impl Into<Cow<'static, str>>,
        retry_mode: RetryMode,
    ) -> Self {
        let max_retries = match retry_mode {
            RetryMode::SafeRead => 2,
            RetryMode::ExplicitMutationRetry => 1,
            RetryMode::NoRetry => 0,
        };

        Self {
            scope: scope.into(),
            request_label: request_label.into(),
            retry_mode,
            max_retries,
            base_backoff: Duration::from_secs(1),
            max_backoff: Duration::from_secs(30),
            max_inline_cooldown_wait: default_max_inline_cooldown_wait(),
            redirect_mode: RedirectMode::TrustedFollow {
                max_hops: DEFAULT_TRUSTED_REDIRECT_HOPS,
            },
            host_rps_override: None,
            destination_cooldown_override: None,
            prowlarr_refusal: None,
        }
    }

    pub fn safe_read(
        scope: impl Into<RateLimitScopeKey>,
        request_label: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::new(scope, request_label, RetryMode::SafeRead)
    }

    pub fn explicit_mutation_retry(
        scope: impl Into<RateLimitScopeKey>,
        request_label: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::new(scope, request_label, RetryMode::ExplicitMutationRetry)
    }

    pub fn no_retry(
        scope: impl Into<RateLimitScopeKey>,
        request_label: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::new(scope, request_label, RetryMode::NoRetry)
    }

    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    pub fn with_backoff(mut self, base_backoff: Duration, max_backoff: Duration) -> Self {
        self.base_backoff = base_backoff;
        self.max_backoff = max_backoff;
        self
    }

    pub fn with_max_inline_cooldown_wait(mut self, max_inline_cooldown_wait: Duration) -> Self {
        self.max_inline_cooldown_wait = max_inline_cooldown_wait;
        self
    }

    pub fn without_redirects(mut self) -> Self {
        self.redirect_mode = RedirectMode::NoFollow;
        self
    }

    pub fn with_trusted_redirects(mut self, max_hops: usize) -> Self {
        self.redirect_mode = RedirectMode::TrustedFollow { max_hops };
        self
    }

    pub fn with_host_rps_limit(
        mut self,
        lane: impl Into<Arc<str>>,
        profile: HostRpsProfile,
    ) -> Self {
        self.host_rps_override = Some(HostRpsRequestOverride {
            lane: lane.into(),
            profile,
        });
        self
    }

    pub fn with_destination_cooldown_key(mut self, destination: DestinationKey) -> Self {
        self.destination_cooldown_override = Some(destination);
        self
    }

    pub fn with_prowlarr_refusal(mut self, refusal: Arc<ProwlarrRefusal>) -> Self {
        self.prowlarr_refusal = Some(refusal);
        self
    }

    fn retry_allowed(&self, attempt: u32) -> bool {
        !matches!(self.retry_mode, RetryMode::NoRetry) && attempt <= self.max_retries
    }

    fn backoff_for_retry(&self, retry_index: u32) -> Duration {
        bounded_exponential_backoff(self.base_backoff, self.max_backoff, retry_index)
    }
}

/// Longest cooldown a destination can be held under, however long the server
/// asked for. A `Retry-After` is an instruction, not a suggestion — a daily
/// quota legitimately resets a day out — so the ceiling only guards against a
/// nonsense header parking a destination forever.
pub const MAX_DESTINATION_COOLDOWN: Duration = Duration::from_hours(24);
/// How far past a refusal's deadline a plain report of that same wait may
/// land and still count as the same wait: whole-second `Retry-After` values
/// and the report's own delay keep it from landing exactly on it.
const SAME_WAIT_REPORT_GRACE: Duration = Duration::from_secs(2);

/// What a destination waits out after a 429 that named no `Retry-After`, per
/// consecutive rate limit.
///
/// The server said "slow down" and nothing else, so the only honest answer is
/// to keep asking later and later until it stops saying it. One success is not
/// that: a sliding-window quota lets a request or two through as soon as the
/// wait ends and then refuses again, so the rung only clears once the
/// destination has answered normally for as long as the wait it just served.
const RATE_LIMIT_FALLBACK_COOLDOWN_LADDER: [Duration; 5] = [
    Duration::from_mins(1),
    Duration::from_mins(2),
    Duration::from_mins(5),
    Duration::from_mins(10),
    Duration::from_mins(20),
];

/// The one-based ladder rung a persisted fallback cooldown was cut from, so an
/// escalation survives a restart without a column of its own.
/// A destination's place on the fallback ladder.
#[derive(Clone, Copy)]
struct FallbackRung {
    /// One-based index into [`RATE_LIMIT_FALLBACK_COOLDOWN_LADDER`].
    level: usize,
    /// When a normal answer counts as recovery: the end of the cooldown plus a
    /// clean stretch as long as the cooldown itself.
    proven_at: Instant,
}

fn fallback_cooldown_level_for(delay: Duration) -> Option<usize> {
    RATE_LIMIT_FALLBACK_COOLDOWN_LADDER
        .iter()
        .rposition(|rung| *rung <= delay)
        .map(|index| index + 1)
}

pub const DEFAULT_HOST_RPS: f64 = 20.0;
pub const DEFAULT_HOST_RPS_BURST: u32 = 20;
pub const LOCAL_MANAGED_HOST_RPS: f64 = 10.0;
pub const LOCAL_MANAGED_HOST_RPS_BURST: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostRpsProfile {
    pub requests_per_second: f64,
    pub burst: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HostRpsRequestOverride {
    pub lane: Arc<str>,
    pub profile: HostRpsProfile,
}

impl HostRpsProfile {
    pub const fn limited(requests_per_second: f64, burst: u32) -> Self {
        Self {
            requests_per_second,
            burst,
        }
    }

    pub const fn unthrottled() -> Self {
        Self {
            requests_per_second: f64::INFINITY,
            burst: u32::MAX,
        }
    }

    fn interval(self) -> Option<Duration> {
        (self.requests_per_second.is_finite() && self.requests_per_second > 0.0)
            .then(|| Duration::from_secs_f64(1.0 / self.requests_per_second))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostRpsProfileSource {
    UnknownPublicDefault,
    LocalOrManagedDefault,
    Loopback,
    ExplicitRegistration,
    RequestPolicyOverride,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostRpsProfileAssignment {
    pub profile: HostRpsProfile,
    pub source: HostRpsProfileSource,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HostKey(Arc<str>);

impl HostKey {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HostKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for HostKey {
    fn from(value: &str) -> Self {
        Self(Arc::<str>::from(normalize_host_key(value)))
    }
}

impl From<String> for HostKey {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DestinationKey(Arc<str>);

impl DestinationKey {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DestinationKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for DestinationKey {
    fn from(value: &str) -> Self {
        Self(Arc::<str>::from(normalize_host_key(value)))
    }
}

impl From<String> for DestinationKey {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

#[derive(Default)]
struct HostRateLimitState {
    profiles: HashMap<HostKey, HostRpsProfileAssignment>,
    limiters: HashMap<HostRateLimiterKey, Arc<HostRateLimiterEntry>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct HostRateLimiterKey {
    host: HostKey,
    lane: Arc<str>,
}

struct HostRateLimiterEntry {
    assignment: HostRpsProfileAssignment,
    limiter: DefaultDirectRateLimiter,
    blocked_until: Mutex<Option<Instant>>,
}

impl HostRateLimiterEntry {
    fn new(assignment: HostRpsProfileAssignment, interval: Duration) -> Self {
        let interval = interval.max(Duration::from_nanos(1));
        let burst = NonZeroU32::new(assignment.profile.burst).unwrap_or(NonZeroU32::MIN);
        let quota = Quota::with_period(interval)
            .expect("host RPS interval must be non-zero")
            .allow_burst(burst);

        Self {
            assignment,
            limiter: RateLimiter::direct(quota),
            blocked_until: Mutex::new(None),
        }
    }

    fn observe_wait(&self, wait: Duration) {
        let deadline = Instant::now() + wait;
        let mut blocked_until = self
            .blocked_until
            .lock()
            .expect("host RPS observation lock poisoned");
        if blocked_until.is_none_or(|current| deadline > current) {
            *blocked_until = Some(deadline);
        }
    }
}

/// How a registry answers a 429 that named no `Retry-After`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum FallbackCooldown {
    /// Wait out the request policy's own retry backoff. A refusal from a
    /// download client, image host or SMG should slow the caller down, not
    /// stop it for twenty minutes.
    #[default]
    PolicyBackoff,
    /// Climb [`RATE_LIMIT_FALLBACK_COOLDOWN_LADDER`]. Only indexers, whose
    /// daily quotas Scryer cannot see and must not burn, get this.
    Escalating,
}

#[derive(Default)]
struct RateLimitRegistryState {
    fallback_cooldown: FallbackCooldown,
    host_rps: Mutex<HostRateLimitState>,
    destination_deadlines: Mutex<HashMap<DestinationKey, Instant>>,
    destination_cooldowns: Mutex<HashMap<DestinationKey, PersistedDestinationCooldown>>,
    dirty_destination_cooldowns: Mutex<HashMap<DestinationKey, PersistedDestinationCooldown>>,
    /// Which rung of [`RATE_LIMIT_FALLBACK_COOLDOWN_LADDER`] each destination
    /// currently sits on. An absent entry is "not backing off".
    destination_fallback_levels: Mutex<HashMap<DestinationKey, FallbackRung>>,
}

#[derive(Clone)]
pub struct RateLimitRegistry {
    state: Arc<RateLimitRegistryState>,
}

impl RateLimitRegistry {
    /// The process-wide registry for general outbound traffic: download
    /// clients, image hosts, plugin fetches and the like. A 429 without a
    /// `Retry-After` waits out the request policy's backoff.
    pub fn new() -> Self {
        static SHARED: LazyLock<RateLimitRegistry> = LazyLock::new(RateLimitRegistry::isolated);
        SHARED.clone()
    }

    /// The process-wide registry for indexer traffic. It is the one whose
    /// destination cooldowns the upstream scheduler persists and admits
    /// against, and the only one that climbs
    /// [`RATE_LIMIT_FALLBACK_COOLDOWN_LADDER`].
    pub fn indexers() -> Self {
        static INDEXERS: LazyLock<RateLimitRegistry> =
            LazyLock::new(RateLimitRegistry::isolated_indexers);
        INDEXERS.clone()
    }

    pub fn isolated() -> Self {
        Self {
            state: Arc::new(RateLimitRegistryState::default()),
        }
    }

    /// A fresh registry with indexer semantics, for tests and callers that
    /// must not share [`RateLimitRegistry::indexers`].
    pub fn isolated_indexers() -> Self {
        Self {
            state: Arc::new(RateLimitRegistryState {
                fallback_cooldown: FallbackCooldown::Escalating,
                ..RateLimitRegistryState::default()
            }),
        }
    }

    pub fn snapshot(&self) -> RateLimitRegistrySnapshot {
        let now = Instant::now();
        let mut host_rps = self
            .state
            .host_rps
            .lock()
            .expect("host RPS lock poisoned")
            .limiters
            .iter()
            .map(|(key, entry)| {
                let available_in = entry
                    .blocked_until
                    .lock()
                    .expect("host RPS observation lock poisoned")
                    .map_or_default(|deadline| deadline.saturating_duration_since(now));
                HostRpsSnapshotEntry {
                    host_key: key.host.clone(),
                    lane: key.lane.clone(),
                    available_in,
                    profile: entry.assignment.profile,
                    profile_source: entry.assignment.source,
                }
            })
            .collect::<Vec<_>>();
        host_rps.sort_by(|left, right| {
            left.host_key
                .as_str()
                .cmp(right.host_key.as_str())
                .then_with(|| left.lane.cmp(&right.lane))
        });

        let mut destination_cooldowns = self
            .state
            .destination_deadlines
            .lock()
            .expect("destination deadline lock poisoned")
            .iter()
            .filter_map(|(destination_key, deadline)| {
                let available_in = deadline.saturating_duration_since(now);
                (!available_in.is_zero()).then(|| DestinationCooldownSnapshotEntry {
                    destination_key: destination_key.clone(),
                    available_in,
                })
            })
            .collect::<Vec<_>>();
        destination_cooldowns.sort_by(|left, right| {
            left.destination_key
                .as_str()
                .cmp(right.destination_key.as_str())
        });

        RateLimitRegistrySnapshot {
            host_rps,
            destination_cooldowns,
        }
    }

    pub async fn wait_for_destination_if_needed(
        &self,
        destination: &DestinationKey,
    ) -> Option<Duration> {
        let mut total_wait = Duration::ZERO;

        loop {
            let wait_duration = {
                let mut deadlines = self
                    .state
                    .destination_deadlines
                    .lock()
                    .expect("destination deadline lock poisoned");
                let Some(deadline) = deadlines.get(destination).copied() else {
                    break;
                };
                let now = Instant::now();
                let remaining = deadline.saturating_duration_since(now);
                if remaining.is_zero() {
                    deadlines.remove(destination);
                    break;
                } else {
                    remaining
                }
            };

            total_wait += wait_duration;
            sleep(wait_duration).await;
        }

        (!total_wait.is_zero()).then_some(total_wait)
    }

    pub fn active_destination_cooldown(&self, destination: &DestinationKey) -> Option<Duration> {
        let mut deadlines = self
            .state
            .destination_deadlines
            .lock()
            .expect("destination deadline lock poisoned");
        let deadline = deadlines.get(destination).copied()?;
        let now = Instant::now();
        let remaining = deadline.saturating_duration_since(now);
        if remaining.is_zero() {
            deadlines.remove(destination);
            None
        } else {
            Some(remaining)
        }
    }

    pub fn hydrate_destination_cooldowns<I>(&self, cooldowns: I)
    where
        I: IntoIterator<Item = PersistedDestinationCooldown>,
    {
        let now_wall = Utc::now();
        let now_instant = Instant::now();
        let mut deadlines = self
            .state
            .destination_deadlines
            .lock()
            .expect("destination deadline lock poisoned");
        let mut metadata = self
            .state
            .destination_cooldowns
            .lock()
            .expect("destination cooldown metadata lock poisoned");
        let mut levels = self
            .state
            .destination_fallback_levels
            .lock()
            .expect("destination fallback level lock poisoned");

        for cooldown in cooldowns {
            let Ok(delay) = (cooldown.cooldown_until - now_wall).to_std() else {
                continue;
            };
            if delay.is_zero() {
                continue;
            }
            // The rung is read back out of the wait it produced, so a restart
            // resumes the ladder where it left off without persisting a level.
            if cooldown.source == RetryAfterSource::FallbackBackoff
                && let Some(level) = cooldown.retry_after.and_then(fallback_cooldown_level_for)
            {
                levels.insert(
                    cooldown.destination_key.clone(),
                    FallbackRung {
                        level,
                        proven_at: now_instant
                            + delay
                            + RATE_LIMIT_FALLBACK_COOLDOWN_LADDER[level - 1],
                    },
                );
            }
            deadlines.insert(cooldown.destination_key.clone(), now_instant + delay);
            record_destination_cooldown_until(&cooldown.destination_key, cooldown.cooldown_until);
            metadata.insert(cooldown.destination_key.clone(), cooldown);
        }
    }

    pub fn drain_dirty_destination_cooldowns(&self) -> Vec<PersistedDestinationCooldown> {
        self.state
            .dirty_destination_cooldowns
            .lock()
            .expect("dirty destination cooldown lock poisoned")
            .drain()
            .map(|(_, cooldown)| cooldown)
            .collect()
    }

    pub fn requeue_dirty_destination_cooldowns<I>(&self, cooldowns: I)
    where
        I: IntoIterator<Item = PersistedDestinationCooldown>,
    {
        let mut dirty = self
            .state
            .dirty_destination_cooldowns
            .lock()
            .expect("dirty destination cooldown lock poisoned");
        for cooldown in cooldowns {
            match dirty.get(&cooldown.destination_key) {
                Some(existing) if !destination_cooldown_is_newer_or_equal(&cooldown, existing) => {}
                _ => {
                    dirty.insert(cooldown.destination_key.clone(), cooldown);
                }
            }
        }
    }

    pub fn wait_for_destination_if_needed_blocking(
        &self,
        destination: &DestinationKey,
    ) -> Option<Duration> {
        let mut total_wait = Duration::ZERO;

        loop {
            let wait_duration = {
                let mut deadlines = self
                    .state
                    .destination_deadlines
                    .lock()
                    .expect("destination deadline lock poisoned");
                let Some(deadline) = deadlines.get(destination).copied() else {
                    break;
                };
                let now = Instant::now();
                let remaining = deadline.saturating_duration_since(now);
                if remaining.is_zero() {
                    deadlines.remove(destination);
                    break;
                } else {
                    remaining
                }
            };

            total_wait += wait_duration;
            std::thread::sleep(wait_duration);
        }

        (!total_wait.is_zero()).then_some(total_wait)
    }

    pub async fn acquire_host_rps(&self, host: &HostKey) -> Option<Duration> {
        self.acquire_host_rps_for_request(host, None).await
    }

    async fn acquire_host_rps_for_request(
        &self,
        host: &HostKey,
        request_override: Option<&HostRpsRequestOverride>,
    ) -> Option<Duration> {
        let entry = self.host_limiter_for(host, request_override)?;
        let mut total_wait = Duration::ZERO;

        loop {
            match entry.limiter.check() {
                Ok(()) => return (!total_wait.is_zero()).then_some(total_wait),
                Err(not_until) => {
                    let wait = not_until.wait_time_from(entry.limiter.clock().now());
                    if wait.is_zero() {
                        continue;
                    }
                    entry.observe_wait(wait);
                    debug!(
                        host = host.as_str(),
                        requests_per_second = entry.assignment.profile.requests_per_second,
                        burst = entry.assignment.profile.burst,
                        profile_source = ?entry.assignment.source,
                        wait_ms = wait.as_millis(),
                        "outbound host quota waiting"
                    );
                    total_wait += wait;
                    sleep(wait).await;
                }
            }
        }
    }

    pub fn acquire_host_rps_blocking(&self, host: &HostKey) -> Option<Duration> {
        let entry = self.host_limiter_for(host, None)?;
        let mut total_wait = Duration::ZERO;

        loop {
            match entry.limiter.check() {
                Ok(()) => return (!total_wait.is_zero()).then_some(total_wait),
                Err(not_until) => {
                    let wait = not_until.wait_time_from(entry.limiter.clock().now());
                    if wait.is_zero() {
                        continue;
                    }
                    entry.observe_wait(wait);
                    debug!(
                        host = host.as_str(),
                        requests_per_second = entry.assignment.profile.requests_per_second,
                        burst = entry.assignment.profile.burst,
                        profile_source = ?entry.assignment.source,
                        wait_ms = wait.as_millis(),
                        "outbound host quota waiting"
                    );
                    total_wait += wait;
                    std::thread::sleep(wait);
                }
            }
        }
    }

    fn acquire_host_rps_blocking_until(
        &self,
        host: &HostKey,
        deadline: std::time::Instant,
    ) -> Result<Option<Duration>, ()> {
        let Some(entry) = self.host_limiter_for(host, None) else {
            return Ok(None);
        };
        let mut total_wait = Duration::ZERO;

        loop {
            match entry.limiter.check() {
                Ok(()) => return Ok((!total_wait.is_zero()).then_some(total_wait)),
                Err(not_until) => {
                    let wait = not_until.wait_time_from(entry.limiter.clock().now());
                    if wait.is_zero() {
                        continue;
                    }
                    let remaining = deadline.saturating_duration_since(std::time::Instant::now());
                    if remaining.is_zero() || wait >= remaining {
                        return Err(());
                    }
                    entry.observe_wait(wait);
                    debug!(
                        host = host.as_str(),
                        requests_per_second = entry.assignment.profile.requests_per_second,
                        burst = entry.assignment.profile.burst,
                        profile_source = ?entry.assignment.source,
                        wait_ms = wait.as_millis(),
                        "outbound host quota waiting"
                    );
                    total_wait += wait;
                    std::thread::sleep(wait);
                }
            }
        }
    }

    pub fn register_host_profile(
        &self,
        host: HostKey,
        profile: HostRpsProfile,
        source: HostRpsProfileSource,
    ) {
        let mut host_rps = self.state.host_rps.lock().expect("host RPS lock poisoned");
        host_rps
            .profiles
            .insert(host.clone(), HostRpsProfileAssignment { profile, source });
        host_rps
            .limiters
            .retain(|key, _| key.host != host || key.lane.as_ref() != "default");
    }

    pub fn profile_for_host(&self, host: &HostKey) -> HostRpsProfileAssignment {
        self.state
            .host_rps
            .lock()
            .expect("host RPS lock poisoned")
            .profiles
            .get(host)
            .copied()
            .unwrap_or_else(|| classify_host_rps_profile(host.as_str()))
    }

    /// Replaces the reason kept beside a cooldown already recorded. A refusal
    /// that also starts the wait uses [`Self::record_destination_refusal`].
    /// Does nothing when no cooldown was ever recorded.
    pub fn annotate_destination_cooldown(
        &self,
        destination: &DestinationKey,
        status_code: u16,
        reason: Option<DestinationCooldownReason>,
    ) {
        let mut metadata = self
            .state
            .destination_cooldowns
            .lock()
            .expect("destination cooldown metadata lock poisoned");
        let Some(cooldown) = metadata.get_mut(destination) else {
            return;
        };
        cooldown.status_code = Some(status_code);
        cooldown.reason_code = reason.map(|reason| reason.code().to_string());
        // A later refusal can keep a longer deadline; it is still newer.
        cooldown.observed_at = Utc::now();
        self.state
            .dirty_destination_cooldowns
            .lock()
            .expect("dirty destination cooldown lock poisoned")
            .insert(destination.clone(), cooldown.clone());
    }

    /// The reason kept for a destination's latest cooldown, expired or not,
    /// and when that cooldown was observed.
    pub fn destination_cooldown_reason(
        &self,
        destination: &DestinationKey,
    ) -> Option<(String, DateTime<Utc>)> {
        let metadata = self
            .state
            .destination_cooldowns
            .lock()
            .expect("destination cooldown metadata lock poisoned");
        let cooldown = metadata.get(destination)?;
        Some((cooldown.reason_code.clone()?, cooldown.observed_at))
    }

    /// Every destination whose latest cooldown, running or not, was recorded
    /// with `reason`, and when it was observed. Reads memory only, so a caller
    /// can skip all other work while nothing waits for that reason.
    pub fn destinations_with_cooldown_reason(
        &self,
        reason: DestinationCooldownReason,
    ) -> Vec<(DestinationKey, DateTime<Utc>)> {
        self.state
            .destination_cooldowns
            .lock()
            .expect("destination cooldown metadata lock poisoned")
            .iter()
            .filter(|(_, cooldown)| cooldown.reason_code.as_deref() == Some(reason.code()))
            .map(|(destination, cooldown)| (destination.clone(), cooldown.observed_at))
            .collect()
    }

    /// Drops the reason once every wait it explains has run out, so it cannot
    /// be read against a later, unrelated one. A cooldown recorded again since
    /// `observed_at` keeps its own.
    pub fn forget_destination_cooldown_reason(
        &self,
        destination: &DestinationKey,
        observed_at: DateTime<Utc>,
    ) {
        if let Some(cooldown) = self
            .state
            .destination_cooldowns
            .lock()
            .expect("destination cooldown metadata lock poisoned")
            .get_mut(destination)
            .filter(|cooldown| cooldown.observed_at == observed_at)
        {
            cooldown.reason_code = None;
        }
    }

    /// Lifts a destination's cooldown before its time, for a caller that has
    /// learned from the destination itself that the reason is gone.
    pub fn clear_destination_cooldown(&self, destination: &DestinationKey) {
        self.state
            .destination_deadlines
            .lock()
            .expect("destination deadline lock poisoned")
            .remove(destination);
        self.state
            .destination_cooldowns
            .lock()
            .expect("destination cooldown metadata lock poisoned")
            .remove(destination);
        self.state
            .destination_fallback_levels
            .lock()
            .expect("destination fallback level lock poisoned")
            .remove(destination);
        self.state
            .dirty_destination_cooldowns
            .lock()
            .expect("dirty destination cooldown lock poisoned")
            .remove(destination);
        record_destination_cooldown_until(destination, Utc::now());
    }

    /// [`Self::clear_destination_cooldown`], unless something was recorded
    /// since `observed_at`. Says whether it cleared.
    pub fn clear_destination_cooldown_if_observed(
        &self,
        destination: &DestinationKey,
        observed_at: DateTime<Utc>,
    ) -> bool {
        // The deadline lock first, as recording takes it.
        let mut deadlines = self
            .state
            .destination_deadlines
            .lock()
            .expect("destination deadline lock poisoned");
        let mut cooldowns = self
            .state
            .destination_cooldowns
            .lock()
            .expect("destination cooldown metadata lock poisoned");
        if cooldowns
            .get(destination)
            .is_none_or(|cooldown| cooldown.observed_at != observed_at)
        {
            return false;
        }
        cooldowns.remove(destination);
        deadlines.remove(destination);
        self.state
            .destination_fallback_levels
            .lock()
            .expect("destination fallback level lock poisoned")
            .remove(destination);
        self.state
            .dirty_destination_cooldowns
            .lock()
            .expect("dirty destination cooldown lock poisoned")
            .remove(destination);
        record_destination_cooldown_until(destination, Utc::now());
        true
    }

    pub async fn record_destination_cooldown(
        &self,
        destination: &DestinationKey,
        delay: Duration,
        source: RetryAfterSource,
    ) -> (Duration, RetryAfterSource) {
        self.record_destination_cooldown_inner(destination, delay, source, None)
    }

    /// Records a refusal that said why, or that did not (`None`), in one step
    /// with its wait. A reason is kept only if every wait still running has it,
    /// so lifting it cannot end a wait of another kind.
    pub async fn record_destination_refusal(
        &self,
        destination: &DestinationKey,
        delay: Duration,
        source: RetryAfterSource,
        reason: Option<DestinationCooldownReason>,
    ) -> (Duration, RetryAfterSource) {
        self.record_destination_cooldown_inner(destination, delay, source, Some(reason))
    }

    pub fn record_destination_cooldown_blocking(
        &self,
        destination: &DestinationKey,
        delay: Duration,
        source: RetryAfterSource,
    ) -> (Duration, RetryAfterSource) {
        self.record_destination_cooldown_inner(destination, delay, source, None)
    }

    /// Records the escalating cooldown for a rate limit that named no delay of
    /// its own. The ladder rung is the registry's to pick, so callers that only
    /// know "this destination said no" do not each invent a wait.
    pub async fn record_destination_fallback_cooldown(
        &self,
        destination: &DestinationKey,
    ) -> (Duration, RetryAfterSource) {
        self.record_destination_cooldown_inner(
            destination,
            Duration::ZERO,
            RetryAfterSource::FallbackBackoff,
            None,
        )
    }

    /// Clears a destination's fallback escalation once it has answered
    /// normally for long enough to call it recovered. An earlier success keeps
    /// the rung, so the next refusal climbs instead of starting over.
    pub fn note_destination_success(&self, destination: &DestinationKey) {
        let mut levels = self
            .state
            .destination_fallback_levels
            .lock()
            .expect("destination fallback level lock poisoned");
        if levels
            .get(destination)
            .is_some_and(|rung| Instant::now() >= rung.proven_at)
        {
            levels.remove(destination);
        }
    }

    /// Whether a destination has served its fallback cooldown but has not yet
    /// answered normally for long enough to clear its ladder rung.
    ///
    /// A sliding-window quota lets a request or two through as soon as the
    /// wait ends and then refuses again, so callers that pace their own
    /// requests slow down for this stretch instead of resuming at full speed.
    /// False while the cooldown itself is still running: nothing goes out then.
    pub fn destination_recovering(&self, destination: &DestinationKey) -> bool {
        let proven_at = self
            .state
            .destination_fallback_levels
            .lock()
            .expect("destination fallback level lock poisoned")
            .get(destination)
            .map(|rung| rung.proven_at);
        let Some(proven_at) = proven_at else {
            return false;
        };
        Instant::now() < proven_at && self.active_destination_cooldown(destination).is_none()
    }

    /// The next fallback cooldown for this destination.
    ///
    /// Escalation is per *run* of rate limits, not per recorded 429: while a
    /// cooldown is already running the rung stands, so one request that is both
    /// recorded by the transport and reported again by its caller cannot skip a
    /// step. A 429 that arrives after the previous cooldown expired is the
    /// consecutive one the ladder is for.
    fn escalated_fallback_cooldown(
        &self,
        destination: &DestinationKey,
        already_cooling: bool,
    ) -> Duration {
        let mut levels = self
            .state
            .destination_fallback_levels
            .lock()
            .expect("destination fallback level lock poisoned");
        let current = levels.get(destination).map_or_default(|rung| rung.level);
        if already_cooling && current > 0 {
            return RATE_LIMIT_FALLBACK_COOLDOWN_LADDER[current - 1];
        }
        let level = (current + 1).min(RATE_LIMIT_FALLBACK_COOLDOWN_LADDER.len());
        let wait = RATE_LIMIT_FALLBACK_COOLDOWN_LADDER[level - 1];
        levels.insert(
            destination.clone(),
            FallbackRung {
                level,
                proven_at: Instant::now() + wait + wait,
            },
        );
        wait
    }

    fn record_destination_cooldown_inner(
        &self,
        destination: &DestinationKey,
        delay: Duration,
        source: RetryAfterSource,
        // `Some` for a refusal that was read, with its reason if it had one.
        refusal: Option<Option<DestinationCooldownReason>>,
    ) -> (Duration, RetryAfterSource) {
        let now_instant = Instant::now();
        let observed_at = Utc::now();
        let mut deadlines = self
            .state
            .destination_deadlines
            .lock()
            .expect("destination deadline lock poisoned");

        let existing_deadline = deadlines
            .get(destination)
            .copied()
            .filter(|deadline| *deadline > now_instant);

        let delay = if source == RetryAfterSource::FallbackBackoff
            && self.state.fallback_cooldown == FallbackCooldown::Escalating
        {
            self.escalated_fallback_cooldown(destination, existing_deadline.is_some())
        } else {
            delay
        }
        .min(MAX_DESTINATION_COOLDOWN);
        if delay.is_zero() {
            return (Duration::ZERO, source);
        }
        let new_deadline = now_instant + delay;

        let effective_deadline = match existing_deadline {
            Some(existing) if existing > new_deadline => existing,
            _ => new_deadline,
        };

        deadlines.insert(destination.clone(), effective_deadline);

        let effective_delay = effective_deadline.saturating_duration_since(now_instant);
        let effective_source = match existing_deadline {
            Some(existing) if existing > new_deadline => RetryAfterSource::ExistingCooldown,
            _ => source,
        };

        if (effective_source != RetryAfterSource::ExistingCooldown || refusal.is_some())
            && let Ok(effective_chrono_delay) = chrono::Duration::from_std(effective_delay)
        {
            let mut metadata = self
                .state
                .destination_cooldowns
                .lock()
                .expect("destination cooldown metadata lock poisoned");
            // A caller reporting the same refusal again, without its words,
            // must not erase them while that cooldown is still running.
            let (mut status_code, message, mut reason_code) = existing_deadline
                .and(metadata.get(destination))
                .map(|kept| {
                    (
                        kept.status_code,
                        kept.message.clone(),
                        kept.reason_code.clone(),
                    )
                })
                .unwrap_or_default();
            if let Some(reason) = refusal {
                status_code = Some(StatusCode::TOO_MANY_REQUESTS.as_u16());
                reason_code = reason
                    .map(DestinationCooldownReason::code)
                    .filter(|code| {
                        existing_deadline.is_none() || reason_code.as_deref() == Some(*code)
                    })
                    .map(str::to_string);
            } else if let Some(existing) = existing_deadline {
                // A caller reporting the refusal's own wait again lands just
                // past its deadline, by the time since it was recorded. A
                // plain wait that runs longer than that is no longer the
                // refusal's: lifting it on the refusal's reason would end an
                // ordinary backoff early.
                let since_kept = metadata
                    .get(destination)
                    .and_then(|kept| (observed_at - kept.observed_at).to_std().ok())
                    .unwrap_or_default();
                if new_deadline > existing + since_kept + SAME_WAIT_REPORT_GRACE {
                    reason_code = None;
                }
            }
            let cooldown = PersistedDestinationCooldown {
                destination_key: destination.clone(),
                cooldown_until: observed_at + effective_chrono_delay,
                retry_after: Some(delay),
                source,
                status_code,
                message,
                reason_code,
                observed_at,
            };
            record_destination_cooldown_until(destination, cooldown.cooldown_until);
            metadata.insert(destination.clone(), cooldown.clone());
            self.state
                .dirty_destination_cooldowns
                .lock()
                .expect("dirty destination cooldown lock poisoned")
                .insert(destination.clone(), cooldown);
        }

        (effective_delay, effective_source)
    }

    fn host_limiter_for(
        &self,
        host: &HostKey,
        request_override: Option<&HostRpsRequestOverride>,
    ) -> Option<Arc<HostRateLimiterEntry>> {
        let mut host_rps = self.state.host_rps.lock().expect("host RPS lock poisoned");
        let (lane, assignment) = match request_override {
            Some(request_override) => (
                request_override.lane.clone(),
                HostRpsProfileAssignment {
                    profile: request_override.profile,
                    source: HostRpsProfileSource::RequestPolicyOverride,
                },
            ),
            None => (
                Arc::<str>::from("default"),
                host_rps
                    .profiles
                    .get(host)
                    .copied()
                    .unwrap_or_else(|| classify_host_rps_profile(host.as_str())),
            ),
        };
        let interval = assignment.profile.interval()?;
        let key = HostRateLimiterKey {
            host: host.clone(),
            lane,
        };

        if let Some(entry) = host_rps.limiters.get(&key)
            && entry.assignment == assignment
        {
            return Some(entry.clone());
        }

        let entry = Arc::new(HostRateLimiterEntry::new(assignment, interval));
        host_rps.limiters.insert(key, entry.clone());
        Some(entry)
    }
}

impl Default for RateLimitRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub const DEFAULT_USER_AGENT: &str = concat!("Scryer/", env!("CARGO_PKG_VERSION"));
pub const PROXY_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
/// Transport timeouts are per attempt; workflow-level guards own aggregate deadlines.
pub const STANDARD_HTTP_TIMEOUT: Duration = Duration::from_mins(1);
/// Per-attempt budget for native SABnzbd and NZBGet requests.
pub const DOWNLOAD_CLIENT_HTTP_TIMEOUT: Duration = Duration::from_secs(90);
/// Base wall-clock budget for indexer HTTP and plugin search operations.
pub const INDEXER_HTTP_TIMEOUT: Duration = Duration::from_mins(2);
/// Total invocation budget for download-client plugin operations.
pub const DOWNLOAD_CLIENT_PLUGIN_TIMEOUT: Duration = Duration::from_mins(4);
/// Default workflow deadline for reading download-client feedback.
pub const DEFAULT_DOWNLOAD_CLIENT_FEEDBACK_TIMEOUT: Duration = Duration::from_mins(5);
/// Maximum operator-configurable request budget for a proxy.
pub const MAX_PROXY_TIMEOUT_SECONDS: u32 = 120;
/// Scheduling/response grace added when an indexer may invoke a configured proxy.
pub const PROXY_TIMEOUT_GRACE: Duration = Duration::from_secs(5);
/// Budget for bounded operations that legitimately outlive an ordinary request.
pub const LONG_RUNNING_HTTP_OPERATION_TIMEOUT: Duration = Duration::from_secs(310);

/// Return the canonical wall-clock budget for one indexer operation.
///
/// Proxies do not extend this budget; all indexer paths share the same ceiling.
pub fn effective_indexer_timeout(_proxy_request_timeout_seconds: Option<u32>) -> Duration {
    INDEXER_HTTP_TIMEOUT
}

/// Return the bounded request budget for a solver or proxy-health request.
pub fn effective_proxy_request_timeout(request_timeout_seconds: u32) -> Duration {
    Duration::from_secs(u64::from(
        request_timeout_seconds.clamp(1, MAX_PROXY_TIMEOUT_SECONDS),
    ))
    .saturating_add(PROXY_TIMEOUT_GRACE)
    .min(INDEXER_HTTP_TIMEOUT)
}

/// Why [`read_body_bounded`] gave up on a response body.
#[derive(Debug, Error)]
pub enum BoundedBodyError {
    /// The body is larger than the caller's limit.
    #[error("response body is larger than {limit} bytes")]
    TooLarge { limit: usize },
    /// The connection failed while the body was read.
    #[error("failed to read response body: {0}")]
    Read(#[source] reqwest::Error),
}

/// The most a response body's buffer reserves before any of the body arrives.
const BODY_FIRST_RESERVATION_BYTES: usize = 64 * 1024;

/// How much to reserve for a body the server says is `declared` bytes long.
/// The figure is the server's claim, so it never reserves more than
/// [`BODY_FIRST_RESERVATION_BYTES`]; the rest is reserved as bytes arrive.
fn first_body_reservation(declared: Option<u64>) -> usize {
    declared.map_or_default(|length| {
        usize::try_from(length).map_or(BODY_FIRST_RESERVATION_BYTES, |length| {
            length.min(BODY_FIRST_RESERVATION_BYTES)
        })
    })
}

/// How far past the bytes in hand a body's buffer may grow toward its declared
/// length, as a factor.
const BODY_GROWTH_FACTOR: usize = 8;

/// The capacity to grow a body's buffer to when it must hold `needed` bytes:
/// the declared length divided by [`BODY_GROWTH_FACTOR`] as often as still
/// fits `needed`. The grown capacity stays within that factor of the bytes
/// that arrived, and the last move, straight to the declared length, copies at most
/// that fraction of the body. `None` when no declared length covers `needed`.
fn grown_body_capacity(declared: Option<u64>, needed: usize) -> Option<usize> {
    let mut capacity = usize::try_from(declared?)
        .ok()
        .filter(|declared| *declared >= needed)?;
    while capacity / BODY_GROWTH_FACTOR >= needed.max(1) {
        capacity /= BODY_GROWTH_FACTOR;
    }
    Some(capacity)
}

/// Appends the next piece of a response body, growing the buffer the way
/// [`read_body_bounded`] documents. `declared` is the length the server stated.
pub fn append_body_piece(body: &mut Vec<u8>, piece: &[u8], declared: Option<u64>) {
    let needed = body.len().saturating_add(piece.len());
    if needed > body.capacity() {
        let capacity = if body.capacity() == 0 {
            Some(first_body_reservation(declared).max(needed))
        } else {
            grown_body_capacity(declared, needed)
        };
        if let Some(capacity) = capacity {
            body.reserve_exact(capacity - body.len());
        }
    }
    body.extend_from_slice(piece);
}

/// Reads a response body whole, refusing it as soon as it passes `limit`
/// bytes.
///
/// The limit applies to the bytes the caller receives. A client that
/// decompresses responses hands over decoded chunks and drops the length
/// header, so a small compressed body that expands past the limit is refused
/// while it is read, never after it is held in memory. A declared length past
/// the limit is refused before any of the body is read.
///
/// The buffer reserves up to 64 KiB of the declared length before any byte
/// arrives. Only growth past that first reservation is held to
/// [`BODY_GROWTH_FACTOR`] times the bytes in hand.
pub async fn read_body_bounded(
    mut response: Response,
    limit: usize,
) -> Result<Vec<u8>, BoundedBodyError> {
    let declared = response.content_length();
    if declared.is_some_and(|length| length > limit as u64) {
        return Err(BoundedBodyError::TooLarge { limit });
    }
    let mut body = Vec::with_capacity(first_body_reservation(declared));
    while let Some(chunk) = response.chunk().await.map_err(BoundedBodyError::Read)? {
        if body.len().saturating_add(chunk.len()) > limit {
            return Err(BoundedBodyError::TooLarge { limit });
        }
        append_body_piece(&mut body, &chunk, declared);
    }
    Ok(body)
}

/// Why a response body could not be read and decoded.
///
/// Every decode of a response body goes through [`read_json`], [`read_text`],
/// [`read_body_with`] or [`read_body_bounded`], so this is the one place a
/// body failure is told apart. Callers match the variant, never the text.
#[derive(Debug, Error)]
pub enum BodyDecodeError {
    /// The connection failed while the body was read.
    #[error("failed to read response body: {0}")]
    Read(#[source] reqwest::Error),
    /// The body is larger than the caller's limit.
    #[error("response body is larger than {limit} bytes")]
    TooLarge { limit: usize },
    /// The body was read whole but is not valid UTF-8.
    #[error("response body is not valid UTF-8")]
    InvalidUtf8,
    /// The body was read whole but does not decode to the expected JSON.
    #[error("response body is not the expected JSON: {0}")]
    Json(#[source] scryer_codec::json::JsonError),
    /// The off-runtime decode of a large body stopped before it finished.
    #[error("response body decode did not finish")]
    DecodeAborted,
}

impl BodyDecodeError {
    /// The codec's classification when the body failed to decode as JSON.
    pub fn json_kind(&self) -> Option<scryer_codec::json::JsonErrorKind> {
        match self {
            Self::Json(error) => Some(error.kind()),
            Self::Read(_) | Self::TooLarge { .. } | Self::InvalidUtf8 | Self::DecodeAborted => None,
        }
    }

    fn metric_reason(&self) -> &'static str {
        match self {
            Self::Read(_) => "read_failed",
            Self::TooLarge { .. } => "too_large",
            Self::InvalidUtf8 => "invalid_utf8",
            Self::Json(_) => "decode_failed",
            Self::DecodeAborted => "decode_aborted",
        }
    }
}

impl From<BoundedBodyError> for BodyDecodeError {
    fn from(error: BoundedBodyError) -> Self {
        match error {
            BoundedBodyError::TooLarge { limit } => Self::TooLarge { limit },
            BoundedBodyError::Read(error) => Self::Read(error),
        }
    }
}

/// Bodies at or under this size decode on the calling task; larger ones
/// decode on the blocking pool so a big answer does not stall the runtime.
const INLINE_BODY_DECODE_MAX_BYTES: usize = 512 * 1024;

fn record_body_rejected(error: &BodyDecodeError) {
    counter!(
        "scryer_outbound_http_body_rejected_total",
        "reason" => error.metric_reason()
    )
    .increment(1);
}

/// Reads a response body within `limit` bytes and decodes it as JSON into
/// `T` in one pass over the bytes.
///
/// `limit` is required: pick it from what the endpoint can legitimately
/// return, well above any real answer.
pub async fn read_json<T>(response: Response, limit: usize) -> Result<T, BodyDecodeError>
where
    T: serde::de::DeserializeOwned + Send + 'static,
{
    let body = read_body_bounded(response, limit).await.map_err(|error| {
        let error = BodyDecodeError::from(error);
        record_body_rejected(&error);
        error
    })?;
    decode_json_body(body).await
}

/// Decodes a body already read with [`read_body_bounded`] as JSON into `T`,
/// for a caller that also keeps the bytes (a cache, say). A large body
/// decodes on the blocking pool. `body` is the bytes or a shared handle to
/// them (`Vec<u8>`, `Arc<Vec<u8>>`, `Arc<[u8]>`).
pub async fn decode_json_body<T, B>(body: B) -> Result<T, BodyDecodeError>
where
    T: serde::de::DeserializeOwned + Send + 'static,
    B: std::ops::Deref + Send + 'static,
    B::Target: AsRef<[u8]>,
{
    let result = if (*body).as_ref().len() <= INLINE_BODY_DECODE_MAX_BYTES {
        decode_json::<T>((*body).as_ref())
    } else {
        tokio::task::spawn_blocking(move || decode_json::<T>((*body).as_ref()))
            .await
            .unwrap_or(Err(BodyDecodeError::DecodeAborted))
    };
    if let Err(error) = &result {
        record_body_rejected(error);
    }
    result
}

/// Reads a response body within `limit` bytes as UTF-8 text, for a caller
/// that hands it to an XML reader or another text parser. The bytes become
/// the string without a copy; invalid UTF-8 is refused, never replaced.
pub async fn read_text(response: Response, limit: usize) -> Result<String, BodyDecodeError> {
    let result = async {
        let body = read_body_bounded(response, limit).await?;
        scryer_codec::text::utf8_owned(body).map_err(|_| BodyDecodeError::InvalidUtf8)
    }
    .await;
    if let Err(error) = &result {
        record_body_rejected(error);
    }
    result
}

/// Reads a response body within `limit` bytes and hands the bytes to
/// `decode`, so the decoded value may borrow from the body instead of copying
/// out of it. Use [`decode_json`] inside `decode` for a borrowed JSON decode.
pub async fn read_body_with<R>(
    response: Response,
    limit: usize,
    decode: impl FnOnce(&[u8]) -> R,
) -> Result<R, BodyDecodeError> {
    match read_body_bounded(response, limit).await {
        Ok(body) => Ok(decode(&body)),
        Err(error) => {
            let error = BodyDecodeError::from(error);
            record_body_rejected(&error);
            Err(error)
        }
    }
}

/// Decodes a body already read by [`read_body_with`] or
/// [`read_body_bounded`]. `T` may borrow from `body`.
pub fn decode_json<'a, T: serde::Deserialize<'a>>(body: &'a [u8]) -> Result<T, BodyDecodeError> {
    scryer_codec::json::from_slice(body).map_err(BodyDecodeError::Json)
}

/// The first bytes of a response body, read for a diagnostic preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyPrefix {
    /// At most the requested number of bytes from the start of the body.
    pub bytes: Vec<u8>,
    /// Whether the body continued past `bytes`, or its declared length did.
    pub truncated: bool,
}

/// Reads at most `limit` bytes from the start of a response body and drops
/// the rest, for a log preview of an answer that is not decoded.
pub async fn read_body_prefix(
    mut response: Response,
    limit: usize,
) -> Result<BodyPrefix, reqwest::Error> {
    let declared = response.content_length();
    let mut bytes = Vec::new();
    let mut truncated = false;
    while bytes.len() < limit {
        let Some(chunk) = response.chunk().await? else {
            break;
        };
        let remaining = limit - bytes.len();
        if chunk.len() > remaining {
            bytes.extend_from_slice(&chunk[..remaining]);
            truncated = true;
            break;
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.len() == limit && declared.is_none_or(|length| length > limit as u64) {
        truncated = true;
    }
    Ok(BodyPrefix { bytes, truncated })
}

#[derive(Debug, Error)]
pub enum OutboundDestinationError {
    #[error("{label} URL is invalid: {message}")]
    InvalidUrl {
        label: &'static str,
        message: String,
    },
    #[error("{label} URL must use http or https")]
    UnsupportedScheme { label: &'static str },
    #[error("{label} URL must include a host")]
    MissingHost { label: &'static str },
    #[error("{label} URL must not include embedded credentials")]
    EmbeddedCredentials { label: &'static str },
    #[error("{label} host failed to resolve: {host}: {source}")]
    ResolveFailed {
        label: &'static str,
        host: String,
        source: std::io::Error,
    },
    #[error("{label} host did not resolve: {host}")]
    NoResolvedAddresses { label: &'static str, host: String },
    #[error("{label} host resolves to a private or local address: {host}")]
    ForbiddenAddress { label: &'static str, host: String },
    #[error("failed to build pinned {label} client for {host}: {source}")]
    ClientBuild {
        label: &'static str,
        host: String,
        source: reqwest::Error,
    },
    #[error("{label} host resolves to a blocked link-local or cloud-metadata address: {host}")]
    BlockedLinkLocalOrMetadata { label: &'static str, host: String },
    #[error("failed to load {label} plugin trust bundle: {message}")]
    TrustBundle {
        label: &'static str,
        message: String,
    },
}

pub fn validate_operator_http_url(
    raw: &str,
    label: &'static str,
) -> Result<reqwest::Url, OutboundDestinationError> {
    let url = reqwest::Url::parse(raw).map_err(|source| OutboundDestinationError::InvalidUrl {
        label,
        message: source.to_string(),
    })?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(OutboundDestinationError::UnsupportedScheme { label });
    }
    if url.host_str().is_none() {
        return Err(OutboundDestinationError::MissingHost { label });
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(OutboundDestinationError::EmbeddedCredentials { label });
    }
    Ok(url)
}

pub fn validate_public_http_url(
    raw: &str,
    label: &'static str,
) -> Result<reqwest::Url, OutboundDestinationError> {
    validate_operator_http_url(raw, label)
}

pub fn validate_untrusted_public_http_url(
    raw: &str,
    label: &'static str,
) -> Result<reqwest::Url, OutboundDestinationError> {
    validate_operator_http_url(raw, label)
}

#[derive(Clone)]
pub struct PinnedPublicHttpTarget {
    url: reqwest::Url,
    host: String,
    resolved_addrs: Vec<SocketAddr>,
    client: Client,
}

impl PinnedPublicHttpTarget {
    pub fn url(&self) -> &reqwest::Url {
        &self.url
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn resolved_addrs(&self) -> &[SocketAddr] {
        &self.resolved_addrs
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}

pub async fn prepare_untrusted_public_http_target(
    raw: &str,
    label: &'static str,
) -> Result<PinnedPublicHttpTarget, OutboundDestinationError> {
    let url = validate_untrusted_public_http_url(raw, label)?;
    prepare_untrusted_public_http_target_from_url(url, label).await
}

pub async fn prepare_untrusted_public_http_target_from_url(
    url: reqwest::Url,
    label: &'static str,
) -> Result<PinnedPublicHttpTarget, OutboundDestinationError> {
    let resolved_addrs = resolve_public_http_destination(&url, label).await?;
    let host = url
        .host_str()
        .ok_or(OutboundDestinationError::MissingHost { label })?
        .to_string();
    let client = reqwest_client_builder()
        .redirect(reqwest::redirect::Policy::none())
        .resolve_to_addrs(&host, &resolved_addrs)
        .build()
        .map_err(|source| OutboundDestinationError::ClientBuild {
            label,
            host: host.clone(),
            source,
        })?;

    Ok(PinnedPublicHttpTarget {
        url,
        host,
        resolved_addrs,
        client,
    })
}

pub async fn validate_public_http_destination(
    url: &reqwest::Url,
    label: &'static str,
) -> Result<(), OutboundDestinationError> {
    resolve_public_http_destination(url, label)
        .await
        .map(|_| ())
}

async fn resolve_public_http_destination(
    url: &reqwest::Url,
    label: &'static str,
) -> Result<Vec<SocketAddr>, OutboundDestinationError> {
    let host = url
        .host_str()
        .ok_or(OutboundDestinationError::MissingHost { label })?;
    let port = url
        .port_or_known_default()
        .ok_or(OutboundDestinationError::MissingHost { label })?;
    if let Some(ip) = parse_host_ip_literal(host) {
        validate_public_ip(ip, host, label)?;
        return Ok(vec![SocketAddr::new(ip, port)]);
    }

    let mut resolved = tokio::net::lookup_host((host, port))
        .await
        .map_err(|source| OutboundDestinationError::ResolveFailed {
            label,
            host: host.to_string(),
            source,
        })?;
    let mut resolved_addrs = Vec::new();
    for addr in &mut resolved {
        resolved_addrs.push(addr);
        validate_public_ip(addr.ip(), host, label)?;
    }
    if resolved_addrs.is_empty() {
        return Err(OutboundDestinationError::NoResolvedAddresses {
            label,
            host: host.to_string(),
        });
    }
    Ok(resolved_addrs)
}

fn validate_public_ip(
    ip: IpAddr,
    host: &str,
    label: &'static str,
) -> Result<(), OutboundDestinationError> {
    if public_http_ip_is_forbidden(ip) {
        return Err(OutboundDestinationError::ForbiddenAddress {
            label,
            host: host.to_string(),
        });
    }
    Ok(())
}

fn parse_host_ip_literal(host: &str) -> Option<IpAddr> {
    host.parse::<IpAddr>().ok().or_else(|| {
        host.strip_prefix('[')?
            .strip_suffix(']')?
            .parse::<IpAddr>()
            .ok()
    })
}

fn public_http_ip_is_forbidden(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_broadcast()
                || ip.is_multicast()
                || ip.is_unspecified()
        }
        IpAddr::V6(ip) => {
            ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_unique_local()
                || ip.is_unicast_link_local()
                || ip.is_multicast()
        }
    }
}

// ---------------------------------------------------------------------------
// Plugin egress policy
// ---------------------------------------------------------------------------
//
// Plugins execute untrusted `.wasm` and can point the host at attacker-chosen
// destinations, so their egress needs a destination guard in addition to the
// per-plugin `allowed_hosts` allowlist (which stays the primary boundary).
//
// Scryer is self-hosted, so — unlike `public_http_ip_is_forbidden` — this
// policy deliberately ALLOWS RFC1918, loopback and IPv6 ULA: reaching a LAN or
// on-box companion service is a legitimate plugin use. Link-local space is
// blocked only for destinations the PLUGIN chose. An origin the operator typed
// into an integration's configuration (a download client, an indexer, a
// notification URL) carries operator authority and may resolve there: that is
// how rootless container runtimes expose the host to a container — podman's
// pasta and Docker Desktop hand out 169.254.0.0/16 addresses, reached through
// the runtime's own alias (`host.containers.internal`, `host.docker.internal`)
// or through operator-supplied `--add-host` names. Known cloud instance-metadata
// endpoints remain blocked unconditionally.
//
// Validated addresses are DNS-pinned into the returned client so a declared
// public host cannot DNS-rebind into the blocked range between validation and
// connection, and callers MUST re-validate every redirect hop by preparing a
// fresh target for the redirect location.

/// Hostnames that are always blocked for plugin egress regardless of the
/// per-plugin allowlist, because they front cloud instance-metadata services.
const BLOCKED_PLUGIN_EGRESS_HOSTS: &[&str] = &["metadata.google.internal"];

/// Operator authority over plugin egress destinations.
///
/// Holds the exact origins (scheme, host, port) the operator configured for a
/// plugin instance. A request to one of those origins may resolve into
/// link-local space; every other destination stays under the default guard.
#[derive(Clone, Debug, Default)]
pub struct PluginEgressPolicy {
    operator_origins: Vec<PluginHttpOrigin>,
    /// Hand response bodies over exactly as the server sent them, never
    /// decompressed. Plugin requests keep decompression; a file transfer
    /// that counts and stores bytes against the announced length opts out.
    raw_bodies: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PluginHttpOrigin {
    scheme: String,
    host: String,
    port: u16,
}

impl PluginEgressPolicy {
    /// Grants link-local authority to every absolute `http`/`https` origin
    /// among `urls`. Values that are not absolute HTTP URLs are ignored, so raw
    /// configuration values can be passed through unfiltered.
    pub fn for_operator_configured_urls<I, S>(urls: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut operator_origins = Vec::new();
        for raw in urls {
            let Ok(url) = reqwest::Url::parse(raw.as_ref().trim()) else {
                continue;
            };
            if !matches!(url.scheme(), "http" | "https") {
                continue;
            }
            let Some(origin) = PluginHttpOrigin::from_url(&url) else {
                continue;
            };
            if !operator_origins.contains(&origin) {
                operator_origins.push(origin);
            }
        }
        Self {
            operator_origins,
            raw_bodies: false,
        }
    }

    /// The same policy, with clients that never decompress a response body.
    pub fn with_raw_bodies(mut self) -> Self {
        self.raw_bodies = true;
        self
    }

    /// Grants link-local authority to a single operator-configured origin.
    pub fn for_operator_configured_url(raw: &str) -> Self {
        Self::for_operator_configured_urls([raw])
    }

    /// True when `url` sits on an origin the operator configured.
    fn allows_operator_link_local_origin(&self, url: &reqwest::Url) -> bool {
        PluginHttpOrigin::from_url(url)
            .is_some_and(|origin| self.operator_origins.contains(&origin))
    }
}

impl PluginHttpOrigin {
    fn from_url(url: &reqwest::Url) -> Option<Self> {
        Some(Self {
            scheme: url.scheme().to_ascii_lowercase(),
            host: normalize_plugin_host(url.host_str()?),
            port: url.port_or_known_default()?,
        })
    }
}

fn normalize_plugin_host(host: &str) -> String {
    host.trim_end_matches('.').to_ascii_lowercase()
}

/// Returns true when `ip` is forbidden by the plugin-egress policy. Known cloud
/// instance-metadata endpoints are always forbidden; link-local addresses are
/// forbidden unless the destination carries operator authority.
fn plugin_egress_ip_is_forbidden(ip: IpAddr, allow_link_local: bool) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => {
            let octets = ip.octets();
            // 169.254.169.254 fronts AWS/Azure/GCP/DO IMDS; 100.100.100.200 is
            // Alibaba Cloud IMDS.
            octets == [169, 254, 169, 254]
                || octets == [100, 100, 100, 200]
                || ip.is_link_local() && !allow_link_local
        }
        // fe80::/10 link-local.
        IpAddr::V6(ip) => ip.is_unicast_link_local() && !allow_link_local,
    }
}

/// Returns true when `host` is an always-blocked plugin-egress hostname.
fn plugin_egress_host_is_forbidden(host: &str) -> bool {
    let host = host.trim_end_matches('.');
    BLOCKED_PLUGIN_EGRESS_HOSTS
        .iter()
        .any(|blocked| host.eq_ignore_ascii_case(blocked))
}

fn validate_plugin_egress_ip(
    ip: IpAddr,
    host: &str,
    label: &'static str,
    allow_link_local: bool,
) -> Result<(), OutboundDestinationError> {
    if plugin_egress_ip_is_forbidden(ip, allow_link_local) {
        return Err(OutboundDestinationError::BlockedLinkLocalOrMetadata {
            label,
            host: host.to_string(),
        });
    }
    Ok(())
}

/// Validates the URL host against the always-blocked hostname list and returns
/// the host string for resolution.
fn plugin_egress_host_of<'a>(
    url: &'a reqwest::Url,
    label: &'static str,
) -> Result<&'a str, OutboundDestinationError> {
    let host = url
        .host_str()
        .ok_or(OutboundDestinationError::MissingHost { label })?;
    if plugin_egress_host_is_forbidden(host) {
        return Err(OutboundDestinationError::BlockedLinkLocalOrMetadata {
            label,
            host: host.to_string(),
        });
    }
    Ok(host)
}

async fn resolve_plugin_http_destination(
    url: &reqwest::Url,
    label: &'static str,
    policy: &PluginEgressPolicy,
) -> Result<Vec<SocketAddr>, OutboundDestinationError> {
    let host = plugin_egress_host_of(url, label)?;
    let port = url
        .port_or_known_default()
        .ok_or(OutboundDestinationError::MissingHost { label })?;
    let allow_link_local = policy.allows_operator_link_local_origin(url);
    if let Some(ip) = parse_host_ip_literal(host) {
        validate_plugin_egress_ip(ip, host, label, allow_link_local)?;
        return Ok(vec![SocketAddr::new(ip, port)]);
    }

    let mut resolved = tokio::net::lookup_host((host, port))
        .await
        .map_err(|source| OutboundDestinationError::ResolveFailed {
            label,
            host: host.to_string(),
            source,
        })?;
    let mut resolved_addrs = Vec::new();
    for addr in &mut resolved {
        resolved_addrs.push(addr);
        validate_plugin_egress_ip(addr.ip(), host, label, allow_link_local)?;
    }
    if resolved_addrs.is_empty() {
        return Err(OutboundDestinationError::NoResolvedAddresses {
            label,
            host: host.to_string(),
        });
    }
    Ok(resolved_addrs)
}

fn resolve_plugin_http_destination_blocking(
    url: &reqwest::Url,
    label: &'static str,
    policy: &PluginEgressPolicy,
) -> Result<Vec<SocketAddr>, OutboundDestinationError> {
    let host = plugin_egress_host_of(url, label)?;
    let port = url
        .port_or_known_default()
        .ok_or(OutboundDestinationError::MissingHost { label })?;
    let allow_link_local = policy.allows_operator_link_local_origin(url);
    if let Some(ip) = parse_host_ip_literal(host) {
        validate_plugin_egress_ip(ip, host, label, allow_link_local)?;
        return Ok(vec![SocketAddr::new(ip, port)]);
    }

    let resolved = (host, port).to_socket_addrs().map_err(|source| {
        OutboundDestinationError::ResolveFailed {
            label,
            host: host.to_string(),
            source,
        }
    })?;
    let mut resolved_addrs = Vec::new();
    for addr in resolved {
        resolved_addrs.push(addr);
        validate_plugin_egress_ip(addr.ip(), host, label, allow_link_local)?;
    }
    if resolved_addrs.is_empty() {
        return Err(OutboundDestinationError::NoResolvedAddresses {
            label,
            host: host.to_string(),
        });
    }
    Ok(resolved_addrs)
}

/// An async plugin-egress destination whose validated addresses are pinned into
/// the returned reqwest client. Redirects are disabled; the caller re-validates
/// each hop by preparing a fresh target for the redirect location.
#[derive(Clone)]
pub struct PinnedPluginHttpTarget {
    url: reqwest::Url,
    host: String,
    resolved_addrs: Vec<SocketAddr>,
    client: Client,
}

impl PinnedPluginHttpTarget {
    pub fn url(&self) -> &reqwest::Url {
        &self.url
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn resolved_addrs(&self) -> &[SocketAddr] {
        &self.resolved_addrs
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}

/// Prepares a DNS-pinned, redirect-disabled async client for an untrusted
/// plugin-controlled URL under the plugin egress policy. `policy` carries the
/// operator-configured origins that may resolve into link-local space; pass
/// [`PluginEgressPolicy::default`] when no operator authority applies.
pub async fn prepare_plugin_http_target(
    raw: &str,
    label: &'static str,
    policy: &PluginEgressPolicy,
) -> Result<PinnedPluginHttpTarget, OutboundDestinationError> {
    let url = validate_operator_http_url(raw, label)?;
    prepare_plugin_http_target_from_url(url, label, policy).await
}

/// The trust-bundle-aware, policy-aware counterpart to
/// [`prepare_plugin_http_target`]. Component plugins use this path so their
/// async requests retain the same operator-installed private roots and the
/// same operator egress authority as the command host while keeping DNS
/// pinning and redirects disabled.
pub async fn prepare_plugin_http_target_with_extra_ca(
    raw: &str,
    extra_ca_bundle_pem: &str,
    label: &'static str,
    policy: &PluginEgressPolicy,
) -> Result<PinnedPluginHttpTarget, OutboundDestinationError> {
    prepare_plugin_http_target_with_extra_ca_inner(raw, extra_ca_bundle_pem, label, policy, None)
        .await
}

/// [`prepare_plugin_http_target_with_extra_ca`] reusing the clients `cache`
/// holds. The URL is validated and the destination resolved and checked
/// against `policy` on every call, exactly as the uncached path does; only the
/// client build is skipped, and only when the cache holds one built from the
/// same host, the same validated addresses in the same order, the same trust
/// bundle and the same body-decoding choice. Those are every input the build
/// takes, so the reused client is configured identically: the same pinned
/// addresses, redirects disabled, the standard timeout and the same TLS roots.
pub async fn prepare_plugin_http_target_with_extra_ca_cached(
    raw: &str,
    extra_ca_bundle_pem: &str,
    label: &'static str,
    policy: &PluginEgressPolicy,
    cache: &PinnedPluginHttpClientCache,
) -> Result<PinnedPluginHttpTarget, OutboundDestinationError> {
    prepare_plugin_http_target_with_extra_ca_inner(
        raw,
        extra_ca_bundle_pem,
        label,
        policy,
        Some(cache),
    )
    .await
}

async fn prepare_plugin_http_target_with_extra_ca_inner(
    raw: &str,
    extra_ca_bundle_pem: &str,
    label: &'static str,
    policy: &PluginEgressPolicy,
    cache: Option<&PinnedPluginHttpClientCache>,
) -> Result<PinnedPluginHttpTarget, OutboundDestinationError> {
    let url = validate_operator_http_url(raw, label)?;
    let resolved_addrs = resolve_plugin_http_destination(&url, label, policy).await?;
    let host = url
        .host_str()
        .ok_or(OutboundDestinationError::MissingHost { label })?
        .to_string();
    let key = PinnedPluginHttpClientKey {
        host: host.clone(),
        resolved_addrs: resolved_addrs.clone(),
        extra_ca_bundle_pem: extra_ca_bundle_pem.to_string(),
        decode_bodies: !policy.raw_bodies,
    };
    if let Some(client) = cache.and_then(|cache| cache.get(&key)) {
        return Ok(PinnedPluginHttpTarget {
            url,
            host,
            resolved_addrs,
            client,
        });
    }
    let builder = reqwest_client_builder_with_extra_ca(extra_ca_bundle_pem)
        .map_err(|message| OutboundDestinationError::TrustBundle { label, message })?
        .redirect(reqwest::redirect::Policy::none())
        .resolve_to_addrs(&host, &resolved_addrs);
    let client = with_body_decoding(builder, key.decode_bodies)
        .build()
        .map_err(|source| OutboundDestinationError::ClientBuild {
            label,
            host: host.clone(),
            source,
        })?;
    if let Some(cache) = cache {
        cache.insert(key, client.clone());
    }
    Ok(PinnedPluginHttpTarget {
        url,
        host,
        resolved_addrs,
        client,
    })
}

/// Everything a pinned plugin client is built from.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct PinnedPluginHttpClientKey {
    host: String,
    resolved_addrs: Vec<SocketAddr>,
    extra_ca_bundle_pem: String,
    decode_bodies: bool,
}

/// Most pinned clients one cache keeps; reaching it starts the cache afresh.
const MAX_CACHED_PINNED_PLUGIN_CLIENTS: usize = 32;

/// Pinned plugin clients built by
/// [`prepare_plugin_http_target_with_extra_ca_cached`], keyed by every input
/// of the build. Owned by one plugin host, so clients and their connection
/// pools are never shared between hosts.
#[derive(Default)]
pub struct PinnedPluginHttpClientCache {
    clients: Mutex<HashMap<PinnedPluginHttpClientKey, Client>>,
}

impl PinnedPluginHttpClientCache {
    fn get(&self, key: &PinnedPluginHttpClientKey) -> Option<Client> {
        self.clients.lock().ok()?.get(key).cloned()
    }

    fn insert(&self, key: PinnedPluginHttpClientKey, client: Client) {
        let Ok(mut clients) = self.clients.lock() else {
            return;
        };
        if clients.len() >= MAX_CACHED_PINNED_PLUGIN_CLIENTS && !clients.contains_key(&key) {
            clients.clear();
        }
        clients.insert(key, client);
    }

    /// How many clients the cache holds.
    pub fn len(&self) -> usize {
        self.clients.lock().map_or_default(|clients| clients.len())
    }

    /// Whether the cache holds no client.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Same as [`prepare_plugin_http_target`] but for an already-parsed URL; use
/// this to re-validate a redirect location before following it.
pub async fn prepare_plugin_http_target_from_url(
    url: reqwest::Url,
    label: &'static str,
    policy: &PluginEgressPolicy,
) -> Result<PinnedPluginHttpTarget, OutboundDestinationError> {
    let resolved_addrs = resolve_plugin_http_destination(&url, label, policy).await?;
    let host = url
        .host_str()
        .ok_or(OutboundDestinationError::MissingHost { label })?
        .to_string();
    let builder = reqwest_client_builder()
        .redirect(reqwest::redirect::Policy::none())
        .resolve_to_addrs(&host, &resolved_addrs);
    let client = with_body_decoding(builder, !policy.raw_bodies)
        .build()
        .map_err(|source| OutboundDestinationError::ClientBuild {
            label,
            host: host.clone(),
            source,
        })?;

    Ok(PinnedPluginHttpTarget {
        url,
        host,
        resolved_addrs,
        client,
    })
}

/// The blocking counterpart to [`PinnedPluginHttpTarget`], built with the
/// plugin trust bundle. Used by the in-sandbox plugin HTTP host.
pub struct PinnedPluginBlockingHttpTarget {
    url: reqwest::Url,
    host: String,
    resolved_addrs: Vec<SocketAddr>,
    client: BlockingClient,
}

impl PinnedPluginBlockingHttpTarget {
    pub fn url(&self) -> &reqwest::Url {
        &self.url
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn resolved_addrs(&self) -> &[SocketAddr] {
        &self.resolved_addrs
    }

    pub fn client(&self) -> &BlockingClient {
        &self.client
    }

    pub fn into_client(self) -> BlockingClient {
        self.client
    }
}

/// Prepares a DNS-pinned, redirect-disabled blocking client for an untrusted
/// plugin-controlled URL under the plugin egress policy, merging the plugin
/// trust bundle when provided.
pub fn prepare_plugin_blocking_http_target(
    raw: &str,
    extra_ca_bundle_pem: &str,
    label: &'static str,
) -> Result<PinnedPluginBlockingHttpTarget, OutboundDestinationError> {
    prepare_plugin_blocking_http_target_with_policy(
        raw,
        extra_ca_bundle_pem,
        label,
        &PluginEgressPolicy::default(),
    )
}

/// Policy-aware counterpart used when an operator-configured origin carries
/// authority to resolve into link-local space.
pub fn prepare_plugin_blocking_http_target_with_policy(
    raw: &str,
    extra_ca_bundle_pem: &str,
    label: &'static str,
    policy: &PluginEgressPolicy,
) -> Result<PinnedPluginBlockingHttpTarget, OutboundDestinationError> {
    let url = validate_operator_http_url(raw, label)?;
    let resolved_addrs = resolve_plugin_http_destination_blocking(&url, label, policy)?;
    let host = url
        .host_str()
        .ok_or(OutboundDestinationError::MissingHost { label })?
        .to_string();
    let builder = blocking_reqwest_client_builder_with_extra_ca(extra_ca_bundle_pem)
        .map_err(|message| OutboundDestinationError::TrustBundle { label, message })?
        .redirect(reqwest::redirect::Policy::none())
        .resolve_to_addrs(&host, &resolved_addrs);
    let client = builder
        .build()
        .map_err(|source| OutboundDestinationError::ClientBuild {
            label,
            host: host.clone(),
            source,
        })?;

    Ok(PinnedPluginBlockingHttpTarget {
        url,
        host,
        resolved_addrs,
        client,
    })
}

/// Leave the builder's automatic body decoding as it is, or turn every
/// content coding off so bodies arrive as the server sent them.
fn with_body_decoding(builder: reqwest::ClientBuilder, decode: bool) -> reqwest::ClientBuilder {
    if decode {
        builder
    } else {
        builder.no_gzip().no_brotli().no_deflate().no_zstd()
    }
}

fn reqwest_client_builder() -> reqwest::ClientBuilder {
    install_default_rustls_provider();
    let builder = Client::builder()
        .timeout(STANDARD_HTTP_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(DEFAULT_USER_AGENT)
        .gzip(true)
        .brotli(true)
        .deflate(true)
        .zstd(true);
    match cached_tls_client_config("") {
        Ok(config) => builder.use_preconfigured_tls(config.as_ref().clone()),
        // The cached platform verifier could not be built (no readable system
        // trust store). Fall back to reqwest building its own, which fails the
        // same way it did before this cache existed.
        Err(_) => builder.min_tls_version(reqwest::tls::Version::TLS_1_2),
    }
}

/// [`reqwest_client_builder`] with an operator-installed private CA bundle
/// merged into the platform roots. Prefer this over `tls_certs_merge`: the
/// base builder already carries a preconfigured rustls config, and reqwest
/// ignores `root_certs` once a preconfigured backend is set.
fn reqwest_client_builder_with_extra_ca(
    extra_ca_bundle_pem: &str,
) -> Result<reqwest::ClientBuilder, String> {
    let builder = reqwest_client_builder();
    if extra_ca_bundle_pem.trim().is_empty() {
        return Ok(builder);
    }
    let config = cached_tls_client_config(extra_ca_bundle_pem)?;
    Ok(builder.use_preconfigured_tls(config.as_ref().clone()))
}

fn blocking_reqwest_client_builder() -> reqwest::blocking::ClientBuilder {
    install_default_rustls_provider();
    let builder = BlockingClient::builder()
        .timeout(STANDARD_HTTP_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(DEFAULT_USER_AGENT)
        .gzip(true)
        .brotli(true)
        .deflate(true)
        .zstd(true);
    match cached_tls_client_config("") {
        Ok(config) => builder.use_preconfigured_tls(config.as_ref().clone()),
        Err(_) => builder.min_tls_version(reqwest::tls::Version::TLS_1_2),
    }
}

/// Blocking twin of [`reqwest_client_builder_with_extra_ca`].
fn blocking_reqwest_client_builder_with_extra_ca(
    extra_ca_bundle_pem: &str,
) -> Result<reqwest::blocking::ClientBuilder, String> {
    let builder = blocking_reqwest_client_builder();
    if extra_ca_bundle_pem.trim().is_empty() {
        return Ok(builder);
    }
    let config = cached_tls_client_config(extra_ca_bundle_pem)?;
    Ok(builder.use_preconfigured_tls(config.as_ref().clone()))
}

pub fn install_default_rustls_provider() {
    static INSTALL_RUSTLS_PROVIDER: OnceLock<()> = OnceLock::new();

    INSTALL_RUSTLS_PROVIDER.get_or_init(|| {
        // The provider is process-global; parallel workspace tests may install it first.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    });
}

/// The protocol versions reqwest selects for `min_tls_version(TLS_1_2)`:
/// rustls' full version set filtered to TLS 1.2 and newer.
const TLS_PROTOCOL_VERSIONS: &[&rustls::SupportedProtocolVersion] =
    &[&rustls::version::TLS13, &rustls::version::TLS12];

/// How many distinct extra-CA bundles keep a cached TLS configuration. The
/// no-bundle entry is never evicted; plugin bundles beyond this rotate.
const TLS_CLIENT_CONFIG_CACHE_CAPACITY: usize = 8;

/// Cached rustls configurations keyed by the trimmed extra-CA bundle PEM.
///
/// Every per-request plugin client used to be built with reqwest's own rustls
/// backend, and each `build()` constructed a fresh
/// `rustls_platform_verifier::Verifier`, which on Linux re-reads and re-parses
/// the whole of `/etc/ssl/certs` (measured at ~600 `openat` per second under
/// load). The verifier is immutable once built, so one per distinct trust
/// bundle is enough for the life of the process.
///
/// Keyed by the PEM text itself rather than a hash: a hash collision between
/// two different operator bundles would silently hand a plugin the wrong roots.
static TLS_CLIENT_CONFIGS: LazyLock<Mutex<TlsClientConfigCache>> =
    LazyLock::new(|| Mutex::new(Vec::new()));

/// Cached TLS configurations paired with the bundle PEM that produced them.
type TlsClientConfigCache = Vec<(String, Arc<rustls::ClientConfig>)>;

/// Returns the process-cached rustls configuration for `extra_ca_bundle_pem`,
/// building it on first use. An empty bundle yields the platform-roots-only
/// configuration.
fn cached_tls_client_config(
    extra_ca_bundle_pem: &str,
) -> Result<Arc<rustls::ClientConfig>, String> {
    let key = extra_ca_bundle_pem.trim();
    if let Ok(cache) = TLS_CLIENT_CONFIGS.lock()
        && let Some((_, config)) = cache.iter().find(|(cached, _)| cached == key)
    {
        return Ok(Arc::clone(config));
    }

    let config = Arc::new(build_tls_client_config(key)?);
    let Ok(mut cache) = TLS_CLIENT_CONFIGS.lock() else {
        return Ok(config);
    };
    // Another thread may have raced us here; hand back the entry that wins so
    // the cached configuration stays pointer-stable.
    if let Some((_, existing)) = cache.iter().find(|(cached, _)| cached == key) {
        return Ok(Arc::clone(existing));
    }
    if cache.len() >= TLS_CLIENT_CONFIG_CACHE_CAPACITY {
        let evict = usize::from(cache.first().is_some_and(|(cached, _)| cached.is_empty()));
        cache.remove(evict);
    }
    cache.push((key.to_string(), Arc::clone(&config)));
    Ok(config)
}

/// Builds the rustls configuration reqwest would have built itself for
/// `min_tls_version(TLS_1_2)` plus `tls_certs_merge(bundle)`: the platform
/// verifier over the system roots, augmented by the bundle's roots when one is
/// supplied, TLS 1.2/1.3 only, and the HTTP/2 + HTTP/1.1 ALPN list reqwest
/// advertises for its default version preference.
fn build_tls_client_config(extra_ca_bundle_pem: &str) -> Result<rustls::ClientConfig, String> {
    install_default_rustls_provider();
    let provider = rustls::crypto::CryptoProvider::get_default()
        .cloned()
        .ok_or_else(|| "no default rustls crypto provider is installed".to_string())?;

    let verifier = server_certificate_verifier(extra_ca_bundle_pem, &provider)?;

    let mut config = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(TLS_PROTOCOL_VERSIONS)
        .map_err(|error| format!("invalid TLS protocol versions: {error}"))?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(config)
}

type DynCertVerifier = dyn rustls::client::danger::ServerCertVerifier;

/// The platform verifier over the system roots, with the bundle's roots added
/// when one is supplied.
#[cfg(not(target_os = "android"))]
fn server_certificate_verifier(
    extra_ca_bundle_pem: &str,
    provider: &Arc<rustls::crypto::CryptoProvider>,
) -> Result<Arc<DynCertVerifier>, String> {
    let verifier: Arc<DynCertVerifier> = if extra_ca_bundle_pem.is_empty() {
        Arc::new(
            rustls_platform_verifier::Verifier::new(Arc::clone(provider))
                .map_err(|error| format!("failed to load platform root certificates: {error}"))?,
        )
    } else {
        // Keep the pre-cache parse error for a malformed or empty bundle.
        uploaded_root_certificates(extra_ca_bundle_pem)?;
        Arc::new(
            rustls_platform_verifier::Verifier::new_with_extra_roots(
                uploaded_root_certificate_ders(extra_ca_bundle_pem)?,
                Arc::clone(provider),
            )
            .map_err(|error| format!("failed to load platform root certificates: {error}"))?,
        )
    };
    Ok(verifier)
}

/// Android's own verifier is reached through the Java runtime, which this
/// process does not have. So the roots are read as certificates instead: the
/// file `SSL_CERT_FILE` names, which the Android app writes from the system's
/// trusted roots (the user's own included) before it starts the server, or the
/// system's certificate folders when it names none. The bundle's roots are
/// added to them.
#[cfg(target_os = "android")]
fn server_certificate_verifier(
    extra_ca_bundle_pem: &str,
    provider: &Arc<rustls::crypto::CryptoProvider>,
) -> Result<Arc<DynCertVerifier>, String> {
    let mut roots = rustls::RootCertStore::empty();
    roots.add_parsable_certificates(android_roots::system_roots()?);
    if !extra_ca_bundle_pem.is_empty() {
        // Keep the pre-cache parse error for a malformed or empty bundle.
        uploaded_root_certificates(extra_ca_bundle_pem)?;
        roots.add_parsable_certificates(uploaded_root_certificate_ders(extra_ca_bundle_pem)?);
    }
    if roots.is_empty() {
        return Err("failed to load platform root certificates: none could be read".to_string());
    }
    let verifier: Arc<DynCertVerifier> =
        rustls::client::WebPkiServerVerifier::builder_with_provider(
            Arc::new(roots),
            Arc::clone(provider),
        )
        .build()
        .map_err(|error| format!("failed to load platform root certificates: {error}"))?;
    Ok(verifier)
}

/// The DER form of an uploaded bundle, for the verifier's extra roots.
fn uploaded_root_certificate_ders(
    bundle_pem: &str,
) -> Result<Vec<rustls::pki_types::CertificateDer<'static>>, String> {
    use rustls::pki_types::pem::PemObject;

    rustls::pki_types::CertificateDer::pem_slice_iter(bundle_pem.as_bytes())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("failed to parse uploaded trusted certificate bundle: {error}"))
}

pub fn generic_reqwest_client() -> Client {
    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        reqwest_client_builder()
            .build()
            .expect("generic reqwest client should build")
    });
    CLIENT.clone()
}

/// Returns the no-redirect client for native indexer requests.
///
/// Request-level deadlines may shorten this budget, but native indexer paths
/// must not inherit the shorter generic HTTP ceiling while their coordinator
/// and plugin equivalents use `INDEXER_HTTP_TIMEOUT`.
pub fn indexer_reqwest_client() -> Client {
    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        reqwest_client_builder()
            .timeout(INDEXER_HTTP_TIMEOUT)
            .build()
            .expect("indexer reqwest client should build")
    });
    CLIENT.clone()
}

/// Returns the operator-managed client used for normal challenge-solver proxy
/// requests. These requests deliberately present a stable browser-like user
/// agent while retaining the shared client's no-redirect policy.
pub fn proxy_reqwest_client() -> Client {
    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        reqwest_client_builder()
            .user_agent(PROXY_USER_AGENT)
            .build()
            .expect("proxy client should build")
    });
    CLIENT.clone()
}

/// Builds the proxy health client. The redirect limit preserves
/// reqwest's historical default for this path.
pub fn proxy_health_reqwest_client(timeout: Duration) -> Result<Client, reqwest::Error> {
    reqwest_client_builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::limited(
            DEFAULT_TRUSTED_REDIRECT_HOPS,
        ))
        .user_agent(PROXY_USER_AGENT)
        .build()
}

/// Egress credentials for an operator-configured transport proxy.
#[derive(Clone, Copy)]
pub struct TransportProxyCredentials<'a> {
    pub username: &'a str,
    pub password: &'a str,
}

impl std::fmt::Debug for TransportProxyCredentials<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransportProxyCredentials")
            .field("username", &"<redacted>")
            .field("password", &"<redacted>")
            .finish()
    }
}

/// Builds a client whose every request is carried through an operator-managed
/// transport proxy (`http`/`https` CONNECT, or `socks5`/`socks5h`).
///
/// `proxy_url` is the proxy endpoint itself, not the destination. reqwest
/// supplies the SOCKS default port (1080) when the URL omits one, and the
/// `socks5h` scheme is what makes the proxy resolve the destination hostname.
///
/// Every caller of this family goes through `transport_proxy_egress_url` for
/// the `remote_dns` → `socks5h`/`socks4a` mapping, so the mapping is not forked
/// across the health probe and the egress paths.
pub fn transport_proxy_reqwest_client(
    proxy_url: &str,
    credentials: Option<TransportProxyCredentials<'_>>,
    timeout: Duration,
) -> Result<Client, reqwest::Error> {
    reqwest_client_builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::limited(
            DEFAULT_TRUSTED_REDIRECT_HOPS,
        ))
        .user_agent(PROXY_USER_AGENT)
        .proxy(transport_proxy(proxy_url, credentials)?)
        .build()
}

/// Async transport-proxied client that also trusts the operator-uploaded
/// private roots. A CONNECT tunnel or a SOCKS hop still terminates TLS at the
/// destination, so an indexer behind a private CA needs the same bundle the
/// direct plugin client gets.
pub fn transport_proxy_reqwest_client_with_extra_ca(
    proxy_url: &str,
    credentials: Option<TransportProxyCredentials<'_>>,
    timeout: Duration,
    extra_ca_bundle_pem: &str,
) -> Result<Client, String> {
    transport_proxy_reqwest_client_with_extra_ca_with_redirect_policy(
        proxy_url,
        credentials,
        timeout,
        extra_ca_bundle_pem,
        reqwest::redirect::Policy::limited(DEFAULT_TRUSTED_REDIRECT_HOPS),
    )
}

/// Transport client with a caller-owned redirect boundary.
pub fn transport_proxy_reqwest_client_with_extra_ca_with_redirect_policy(
    proxy_url: &str,
    credentials: Option<TransportProxyCredentials<'_>>,
    timeout: Duration,
    extra_ca_bundle_pem: &str,
    redirect_policy: reqwest::redirect::Policy,
) -> Result<Client, String> {
    transport_proxy_reqwest_client_with_options(
        proxy_url,
        credentials,
        timeout,
        extra_ca_bundle_pem,
        redirect_policy,
        true,
    )
}

/// Transport client with a caller-owned redirect boundary and body decoding.
/// `decompress: false` hands bodies over exactly as the server sent them,
/// for transfers that store bytes against the announced length.
pub fn transport_proxy_reqwest_client_with_options(
    proxy_url: &str,
    credentials: Option<TransportProxyCredentials<'_>>,
    timeout: Duration,
    extra_ca_bundle_pem: &str,
    redirect_policy: reqwest::redirect::Policy,
    decompress: bool,
) -> Result<Client, String> {
    let proxy = transport_proxy(proxy_url, credentials)
        .map_err(|error| format!("failed to build indexer transport proxy: {error}"))?;
    let builder = reqwest_client_builder_with_extra_ca(extra_ca_bundle_pem)?
        .timeout(timeout)
        .redirect(redirect_policy)
        .user_agent(PROXY_USER_AGENT)
        .pool_max_idle_per_host(4)
        .pool_idle_timeout(Duration::from_mins(1))
        .no_proxy()
        .proxy(proxy);
    with_body_decoding(builder, decompress)
        .build()
        .map_err(|error| format!("failed to build indexer transport proxy client: {error}"))
}

/// Blocking twin of `transport_proxy_reqwest_client_with_extra_ca`.
/// The plugin HTTP host is a blocking worker, so its transport-proxied egress
/// needs a `reqwest::blocking::Client` rather than an async one.
pub fn blocking_transport_proxy_reqwest_client(
    proxy_url: &str,
    credentials: Option<TransportProxyCredentials<'_>>,
    timeout: Duration,
    extra_ca_bundle_pem: &str,
) -> Result<BlockingClient, String> {
    blocking_transport_proxy_reqwest_client_with_redirect_policy(
        proxy_url,
        credentials,
        timeout,
        extra_ca_bundle_pem,
        reqwest::redirect::Policy::limited(DEFAULT_TRUSTED_REDIRECT_HOPS),
    )
}

/// Transport client with a caller-owned redirect boundary.
pub fn blocking_transport_proxy_reqwest_client_with_redirect_policy(
    proxy_url: &str,
    credentials: Option<TransportProxyCredentials<'_>>,
    timeout: Duration,
    extra_ca_bundle_pem: &str,
    redirect_policy: reqwest::redirect::Policy,
) -> Result<BlockingClient, String> {
    let proxy = transport_proxy(proxy_url, credentials)
        .map_err(|error| format!("failed to build indexer transport proxy: {error}"))?;
    let builder = blocking_reqwest_client_builder_with_extra_ca(extra_ca_bundle_pem)?
        .timeout(timeout)
        .redirect(redirect_policy)
        .user_agent(PROXY_USER_AGENT)
        .pool_max_idle_per_host(4)
        .pool_idle_timeout(Duration::from_mins(1))
        .no_proxy()
        .proxy(proxy);
    builder
        .build()
        .map_err(|error| format!("failed to build indexer transport proxy client: {error}"))
}

fn transport_proxy(
    proxy_url: &str,
    credentials: Option<TransportProxyCredentials<'_>>,
) -> Result<reqwest::Proxy, reqwest::Error> {
    let mut proxy = reqwest::Proxy::all(proxy_url)?;
    if let Some(credentials) = credentials {
        proxy = proxy.basic_auth(credentials.username, credentials.password);
    }
    Ok(proxy)
}

/// The stored proxy endpoint as reqwest must see it.
///
/// `remote_dns` is persisted as one boolean, but reqwest expresses proxy-side
/// name resolution through the scheme: `socks5` → `socks5h` and `socks4` →
/// `socks4a`. HTTP CONNECT proxies always forward the destination host as a
/// name, so the flag has no scheme to map onto there and the URL is returned
/// unchanged. This is the single place that mapping happens.
pub fn transport_proxy_egress_url(base_url: &str, remote_dns: bool) -> String {
    let base_url = base_url.trim();
    if !remote_dns {
        return base_url.to_string();
    }
    for (local, remote) in [("socks5://", "socks5h://"), ("socks4://", "socks4a://")] {
        if base_url
            .get(..local.len())
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case(local))
        {
            return format!("{remote}{}", &base_url[local.len()..]);
        }
    }
    base_url.to_string()
}

pub fn external_arr_reqwest_client() -> Client {
    let mut builder = reqwest_client_builder().redirect(reqwest::redirect::Policy::none());
    if let Ok(proxy_url) = std::env::var("SCRYER_EXTERNAL_ARR_PROXY_URL")
        && !proxy_url.trim().is_empty()
        && let Ok(proxy) = reqwest::Proxy::all(proxy_url.trim())
    {
        builder = builder.proxy(proxy);
    }
    builder
        .build()
        .unwrap_or_else(|_| no_redirect_reqwest_client())
}

pub fn plugin_reqwest_client() -> Client {
    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        reqwest_client_builder()
            .build()
            .expect("plugin reqwest client should build")
    });
    CLIENT.clone()
}

pub fn no_redirect_reqwest_client() -> Client {
    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        reqwest_client_builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("no-redirect reqwest client should build")
    });
    CLIENT.clone()
}

/// Client for single-shot calls such as OAuth token exchanges: it never
/// follows a redirect and never retries, with the caller's deadlines and
/// user agent. Certificates are checked against the platform roots the same
/// way as for every other client here.
pub fn single_shot_reqwest_client(
    timeout: Duration,
    connect_timeout: Duration,
    user_agent: &str,
) -> Result<Client, reqwest::Error> {
    reqwest_client_builder()
        .timeout(timeout)
        .connect_timeout(connect_timeout)
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .user_agent(user_agent)
        .build()
}

/// Client that never follows a redirect and trusts the operator's private CA
/// bundle on top of the platform roots. An empty bundle gives the platform
/// roots alone. For services the operator names, such as an identity
/// provider, where a redirect is a protocol error rather than a hop to take.
pub fn no_redirect_reqwest_client_with_extra_ca(
    extra_ca_bundle_pem: &str,
) -> Result<Client, String> {
    reqwest_client_builder_with_extra_ca(extra_ca_bundle_pem)?
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| format!("failed to build no-redirect client: {error}"))
}

/// The longest a release download may take in all.
pub const RELEASE_DOWNLOAD_TIMEOUT: Duration = Duration::from_hours(2);
/// The longest a release download may go without receiving a byte.
pub const RELEASE_DOWNLOAD_STALL_TIMEOUT: Duration = Duration::from_mins(1);

/// Client for release assets the caller verifies itself. Follows trusted
/// redirects, as release hosts serve assets from one; hands bodies over
/// exactly as sent, for hashing; and bounds a stall rather than giving a
/// large download only the standard minute.
pub fn release_download_reqwest_client() -> Client {
    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        with_body_decoding(reqwest_client_builder(), false)
            .timeout(RELEASE_DOWNLOAD_TIMEOUT)
            .read_timeout(RELEASE_DOWNLOAD_STALL_TIMEOUT)
            .connect_timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::limited(
                DEFAULT_TRUSTED_REDIRECT_HOPS,
            ))
            .build()
            .expect("release download client should build")
    });
    CLIENT.clone()
}

pub fn smg_reqwest_client() -> Client {
    static CLIENT: LazyLock<Client> = LazyLock::new(|| {
        reqwest_client_builder()
            .build()
            .expect("SMG reqwest client should build")
    });
    CLIENT.clone()
}

/// SMG's own outbound client. It shares one registry across every SMG caller
/// in the process and nothing else, so SMG pacing and cooldowns never mix
/// with the indexer or general registries.
pub fn smg_outbound_http_client() -> OutboundHttpClient {
    static RATE_LIMITS: LazyLock<RateLimitRegistry> = LazyLock::new(RateLimitRegistry::isolated);
    OutboundHttpClient::new(smg_reqwest_client(), RATE_LIMITS.clone())
}

pub fn blocking_plugin_host_client(extra_ca_bundle_pem: &str) -> Result<BlockingClient, String> {
    blocking_reqwest_client_builder_with_extra_ca(extra_ca_bundle_pem)?
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| format!("failed to build plugin HTTP client: {error}"))
}

/// Builds the blocking operator-managed client used for challenge-solver proxy
/// requests from the plugin host. Redirects remain disabled to preserve the
/// existing solve-call behavior.
pub fn blocking_proxy_reqwest_client(extra_ca_bundle_pem: &str) -> Result<BlockingClient, String> {
    blocking_reqwest_client_builder_with_extra_ca(extra_ca_bundle_pem)?
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(PROXY_USER_AGENT)
        .build()
        .map_err(|error| format!("failed to build proxy HTTP client: {error}"))
}

/// Builds the async operator-managed client used by indexer
/// components for challenge-solver requests. Redirects stay disabled and the
/// operator-installed private roots match the guarded target client.
pub fn proxy_reqwest_client_with_extra_ca(extra_ca_bundle_pem: &str) -> Result<Client, String> {
    reqwest_client_builder_with_extra_ca(extra_ca_bundle_pem)?
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(PROXY_USER_AGENT)
        .build()
        .map_err(|error| format!("failed to build proxy HTTP client: {error}"))
}

pub fn blocking_reqwest_client() -> Result<BlockingClient, reqwest::Error> {
    blocking_reqwest_client_builder().build()
}

pub async fn send_reqwest_request(request: RequestBuilder) -> Result<Response, reqwest::Error> {
    let registry = RateLimitRegistry::new();
    let destination = request
        .try_clone()
        .and_then(|clone| clone.build().ok())
        .and_then(|request| destination_key_from_url(request.url()));
    let host = request
        .try_clone()
        .and_then(|clone| clone.build().ok())
        .and_then(|request| host_key_from_url(request.url()));

    if let Some(destination) = destination.as_ref() {
        let _ = registry.wait_for_destination_if_needed(destination).await;
    }
    if let Some(host) = host.as_ref() {
        let _ = registry.acquire_host_rps(host).await;
    }

    let response = request.send().await?;
    if let Some(destination) = destination_key_from_url(response.url()).or(destination) {
        if response.status() == StatusCode::TOO_MANY_REQUESTS {
            let (delay, source) = retry_after_delay(response.headers(), Duration::from_secs(1));
            let _ = registry
                .record_destination_cooldown(&destination, delay, source)
                .await;
        } else {
            registry.note_destination_success(&destination);
        }
    }
    Ok(response)
}

/// Sends an async request while bounding time spent waiting for a persisted
/// destination cooldown. Artifact acquisition uses a zero-duration budget so
/// a cooling host is surfaced as a retryable application error instead of
/// consuming the entire fetch deadline.
pub async fn send_reqwest_request_with_cooldown_budget(
    request: RequestBuilder,
    max_cooldown_wait: Option<Duration>,
) -> Result<Response, AsyncOutboundHttpError> {
    let registry = RateLimitRegistry::new();
    let destination = request
        .try_clone()
        .and_then(|clone| clone.build().ok())
        .and_then(|request| destination_key_from_url(request.url()));
    let host = request
        .try_clone()
        .and_then(|clone| clone.build().ok())
        .and_then(|request| host_key_from_url(request.url()));

    if let Some(destination) = destination.as_ref()
        && let Some(remaining) = registry.active_destination_cooldown(destination)
    {
        if let Some(budget) = max_cooldown_wait
            && remaining > budget
        {
            return Err(AsyncOutboundHttpError::CooldownBudgetExceeded {
                destination: destination.clone(),
                remaining,
                budget,
            });
        }
        registry.wait_for_destination_if_needed(destination).await;
    }
    if let Some(host) = host.as_ref() {
        let _ = registry.acquire_host_rps(host).await;
    }
    let response = request.send().await?;
    if let Some(destination) = destination_key_from_url(response.url()).or(destination) {
        if response.status() == StatusCode::TOO_MANY_REQUESTS {
            let (delay, source) = retry_after_delay(response.headers(), Duration::from_secs(1));
            let _ = registry
                .record_destination_cooldown(&destination, delay, source)
                .await;
        } else {
            registry.note_destination_success(&destination);
        }
    }
    Ok(response)
}

#[derive(Debug, Error)]
pub enum AsyncOutboundHttpError {
    #[error(transparent)]
    Request(#[from] reqwest::Error),
    #[error(
        "destination '{destination}' is rate limited for {remaining:?}, exceeding async wait budget {budget:?}"
    )]
    CooldownBudgetExceeded {
        destination: DestinationKey,
        remaining: Duration,
        budget: Duration,
    },
}

/// Sends a blocking request under the default in-line cooldown budget. A
/// destination cooling for longer than that is reported rather than slept
/// through, because the caller owns a thread for the whole wait.
pub fn send_blocking_reqwest_request(
    request: reqwest::blocking::RequestBuilder,
) -> Result<reqwest::blocking::Response, BlockingOutboundHttpError> {
    send_blocking_reqwest_request_with_cooldown_budget(request, None)
}

pub fn send_blocking_reqwest_request_with_cooldown_budget(
    request: reqwest::blocking::RequestBuilder,
    max_cooldown_wait: Option<Duration>,
) -> Result<reqwest::blocking::Response, BlockingOutboundHttpError> {
    send_blocking_reqwest_request_with_cooldown_policy(request, max_cooldown_wait, None)
}

/// Sends a blocking request with the existing cooldown policy while ensuring
/// destination waiting and shared host pacing cannot outlive `deadline`.
pub fn send_blocking_reqwest_request_with_cooldown_budget_until(
    request: reqwest::blocking::RequestBuilder,
    max_cooldown_wait: Option<Duration>,
    deadline: std::time::Instant,
) -> Result<reqwest::blocking::Response, BlockingOutboundHttpError> {
    send_blocking_reqwest_request_with_cooldown_budget_until_and_dispatch_observer(
        request,
        max_cooldown_wait,
        deadline,
        || Ok(()),
    )
}

/// As [`send_blocking_reqwest_request_with_cooldown_budget_until`], with a
/// fallible observer at the final local dispatch boundary.
pub fn send_blocking_reqwest_request_with_cooldown_budget_until_and_dispatch_observer<F>(
    request: reqwest::blocking::RequestBuilder,
    max_cooldown_wait: Option<Duration>,
    deadline: std::time::Instant,
    observe_dispatch: F,
) -> Result<reqwest::blocking::Response, BlockingOutboundHttpError>
where
    F: FnOnce() -> Result<(), BlockingOutboundHttpError>,
{
    send_blocking_reqwest_request_with_cooldown_policy_inner(
        &RateLimitRegistry::new(),
        request,
        max_cooldown_wait,
        None,
        Some(deadline),
        observe_dispatch,
    )
}

pub fn send_blocking_reqwest_request_with_cooldown_policy(
    request: reqwest::blocking::RequestBuilder,
    max_cooldown_wait: Option<Duration>,
    destination_cooldown_override: Option<DestinationKey>,
) -> Result<reqwest::blocking::Response, BlockingOutboundHttpError> {
    send_blocking_reqwest_request_with_cooldown_policy_inner(
        &RateLimitRegistry::new(),
        request,
        max_cooldown_wait,
        destination_cooldown_override,
        None,
        || Ok(()),
    )
}

/// Calls `observe_dispatch` after local admission, cooldown, and pacing gates
/// and immediately before the request leaves the process. An observer error
/// prevents the request from reaching the network. `registry` owns those gates
/// and records any 429, so indexer traffic passes
/// [`RateLimitRegistry::indexers`] to honour the cooldowns the scheduler
/// persists and admits against. The wrappers without a registry argument stay
/// on the general registry on purpose: none of their callers send indexer
/// traffic.
pub fn send_blocking_reqwest_request_with_cooldown_policy_and_dispatch_observer<F>(
    registry: &RateLimitRegistry,
    request: reqwest::blocking::RequestBuilder,
    max_cooldown_wait: Option<Duration>,
    destination_cooldown_override: Option<DestinationKey>,
    observe_dispatch: F,
) -> Result<reqwest::blocking::Response, BlockingOutboundHttpError>
where
    F: FnOnce() -> Result<(), BlockingOutboundHttpError>,
{
    send_blocking_reqwest_request_with_cooldown_policy_inner(
        registry,
        request,
        max_cooldown_wait,
        destination_cooldown_override,
        None,
        observe_dispatch,
    )
}

/// Deadline-bound counterpart that preserves the caller's registry and
/// destination override across manually followed redirect hops.
pub fn send_blocking_reqwest_request_with_cooldown_policy_until_and_dispatch_observer<F>(
    registry: &RateLimitRegistry,
    request: reqwest::blocking::RequestBuilder,
    max_cooldown_wait: Option<Duration>,
    destination_cooldown_override: Option<DestinationKey>,
    deadline: std::time::Instant,
    observe_dispatch: F,
) -> Result<reqwest::blocking::Response, BlockingOutboundHttpError>
where
    F: FnOnce() -> Result<(), BlockingOutboundHttpError>,
{
    send_blocking_reqwest_request_with_cooldown_policy_inner(
        registry,
        request,
        max_cooldown_wait,
        destination_cooldown_override,
        Some(deadline),
        observe_dispatch,
    )
}

fn send_blocking_reqwest_request_with_cooldown_policy_inner(
    registry: &RateLimitRegistry,
    request: reqwest::blocking::RequestBuilder,
    max_cooldown_wait: Option<Duration>,
    destination_cooldown_override: Option<DestinationKey>,
    deadline: Option<std::time::Instant>,
    observe_dispatch: impl FnOnce() -> Result<(), BlockingOutboundHttpError>,
) -> Result<reqwest::blocking::Response, BlockingOutboundHttpError> {
    let (request_client, request) = request.build_split();
    let mut request = request?;
    let admission = BlockingAdmission::wait(
        registry,
        request.url(),
        max_cooldown_wait,
        destination_cooldown_override,
        deadline,
    )?;
    if let Some(remaining) = admission.remaining {
        *request.timeout_mut() = Some(remaining);
    }

    observe_dispatch()?;
    let response = request_client.execute(request)?;
    admission.record(
        registry,
        response.url(),
        response.status(),
        response.headers(),
    );
    Ok(response)
}

/// Sends an async client's request from a thread that may block, under the
/// gates, the accounting and the errors of
/// [`send_blocking_reqwest_request_with_cooldown_policy_until_and_dispatch_observer`].
///
/// It exists for request bodies written in pieces. The blocking client reports
/// such a body as failed when the server answers before it has read all of it,
/// and loses the answer; the async client returns the answer. `runtime` drives
/// the request and must outlive the response. The caller must not be inside an
/// async runtime.
pub fn send_reqwest_request_on_runtime_with_cooldown_policy_and_dispatch_observer<F>(
    runtime: &tokio::runtime::Runtime,
    registry: &RateLimitRegistry,
    request: RequestBuilder,
    max_cooldown_wait: Option<Duration>,
    destination_cooldown_override: Option<DestinationKey>,
    deadline: Option<std::time::Instant>,
    observe_dispatch: F,
) -> Result<Response, BlockingOutboundHttpError>
where
    F: FnOnce() -> Result<(), BlockingOutboundHttpError>,
{
    let (request_client, request) = request.build_split();
    let mut request = request?;
    let admission = BlockingAdmission::wait(
        registry,
        request.url(),
        max_cooldown_wait,
        destination_cooldown_override,
        deadline,
    )?;
    if let Some(remaining) = admission.remaining {
        *request.timeout_mut() = Some(remaining);
    }

    observe_dispatch()?;
    // `execute` arms the request's timer when it is called, so the call itself has
    // to happen inside the runtime.
    let response = runtime.block_on(async { request_client.execute(request).await })?;
    admission.record(
        registry,
        response.url(),
        response.status(),
        response.headers(),
    );
    Ok(response)
}

/// The local gates one request from a blocking thread has passed.
struct BlockingAdmission {
    destination: Option<DestinationKey>,
    has_destination_override: bool,
    /// What the deadline leaves for the request itself.
    remaining: Option<Duration>,
}

impl BlockingAdmission {
    fn wait(
        registry: &RateLimitRegistry,
        url: &reqwest::Url,
        max_cooldown_wait: Option<Duration>,
        destination_cooldown_override: Option<DestinationKey>,
        deadline: Option<std::time::Instant>,
    ) -> Result<Self, BlockingOutboundHttpError> {
        let has_destination_override = destination_cooldown_override.is_some();
        let destination = destination_cooldown_override.or_else(|| destination_key_from_url(url));
        let host = host_key_from_url(url);

        if let Some(destination) = destination.as_ref() {
            if let Some(remaining) = registry.active_destination_cooldown(destination) {
                // No budget still means a bounded wait: this thread is blocked for
                // every second of it, and a recorded cooldown can run for hours.
                let max_wait = max_cooldown_wait.unwrap_or_else(default_max_inline_cooldown_wait);
                if remaining > max_wait {
                    return Err(BlockingOutboundHttpError::CooldownBudgetExceeded {
                        destination: destination.clone(),
                        remaining,
                        budget: max_wait,
                    });
                }
                if deadline.is_some_and(|deadline| {
                    remaining >= deadline.saturating_duration_since(std::time::Instant::now())
                }) {
                    return Err(BlockingOutboundHttpError::DeadlineExceeded);
                }
            }
            let _ = registry.wait_for_destination_if_needed_blocking(destination);
        }
        if let Some(host) = host.as_ref() {
            match deadline {
                Some(deadline) => registry
                    .acquire_host_rps_blocking_until(host, deadline)
                    .map_err(|()| BlockingOutboundHttpError::DeadlineExceeded)?,
                None => registry.acquire_host_rps_blocking(host),
            };
        }
        let remaining =
            deadline.map(|deadline| deadline.saturating_duration_since(std::time::Instant::now()));
        if remaining.is_some_and(|remaining| remaining.is_zero()) {
            return Err(BlockingOutboundHttpError::DeadlineExceeded);
        }
        Ok(Self {
            destination,
            has_destination_override,
            remaining,
        })
    }

    /// Records what the answer says about the destination.
    fn record(
        self,
        registry: &RateLimitRegistry,
        response_url: &reqwest::Url,
        status: StatusCode,
        headers: &HeaderMap,
    ) {
        let destination = if self.has_destination_override {
            self.destination
        } else {
            destination_key_from_url(response_url).or(self.destination)
        };
        let Some(destination) = destination else {
            return;
        };
        if status == StatusCode::TOO_MANY_REQUESTS {
            let (delay, source) = retry_after_delay(headers, Duration::from_secs(1));
            let _ = registry.record_destination_cooldown_blocking(&destination, delay, source);
        } else {
            registry.note_destination_success(&destination);
        }
    }
}

#[derive(Debug, Error)]
pub enum BlockingOutboundHttpError {
    #[error("outbound dispatch was rejected before send")]
    DispatchRejected,
    #[error(transparent)]
    Request(#[from] reqwest::Error),
    #[error(
        "destination '{destination}' is rate limited for {remaining:?}, exceeding blocking wait budget {budget:?}"
    )]
    CooldownBudgetExceeded {
        destination: DestinationKey,
        remaining: Duration,
        budget: Duration,
    },
    #[error("outbound request deadline elapsed before dispatch")]
    DeadlineExceeded,
}

fn uploaded_root_certificates(bundle_pem: &str) -> Result<Vec<Certificate>, String> {
    if bundle_pem.trim().is_empty() {
        return Ok(Vec::new());
    }

    let certificates = Certificate::from_pem_bundle(bundle_pem.as_bytes())
        .map_err(|error| format!("failed to parse uploaded trusted certificate bundle: {error}"))?;
    if certificates.is_empty() {
        return Err(
            "uploaded trusted certificate bundle did not contain any X.509 certificates"
                .to_string(),
        );
    }
    Ok(certificates)
}

#[derive(Clone)]
pub struct OutboundHttpClient {
    client: Client,
    registry: RateLimitRegistry,
}

impl OutboundHttpClient {
    pub fn new(client: Client, registry: RateLimitRegistry) -> Self {
        Self { client, registry }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn registry(&self) -> &RateLimitRegistry {
        &self.registry
    }

    async fn send_builder_with_trusted_redirects<D, DFut>(
        &self,
        builder: RequestBuilder,
        request_label: &str,
        host_rps_override: Option<&HostRpsRequestOverride>,
        max_hops: usize,
        observe_dispatch: &D,
    ) -> Result<Response, TrustedRedirectSendError>
    where
        D: Fn(reqwest::Url) -> DFut + Send + Sync,
        DFut: Future<Output = Result<(), OutboundHttpError>>,
    {
        let mut response = builder
            .send()
            .await
            .map_err(TrustedRedirectSendError::Request)?;
        for _ in 0..max_hops {
            let Some(next_url) = redirect_target_url(&response) else {
                return Ok(response);
            };
            if let Some(destination) = destination_key_from_url(&next_url) {
                let _ = self
                    .registry
                    .wait_for_destination_if_needed(&destination)
                    .await;
            }
            if let Some(host) = host_key_from_url(&next_url)
                && let Some(wait_duration) = self
                    .registry
                    .acquire_host_rps_for_request(&host, host_rps_override)
                    .await
            {
                debug!(
                    host = %host,
                    request_label,
                    wait_ms = wait_duration.as_millis(),
                    "outbound HTTP redirect host RPS wait"
                );
            }
            observe_dispatch(next_url.clone())
                .await
                .map_err(TrustedRedirectSendError::Rejected)?;
            response = self
                .client
                .get(next_url)
                .send()
                .await
                .map_err(TrustedRedirectSendError::Request)?;
        }
        Ok(response)
    }

    pub async fn send<F>(
        &self,
        policy: RequestPolicy,
        build_request: F,
    ) -> Result<Response, OutboundHttpError>
    where
        F: Fn() -> RequestBuilder,
    {
        match self
            .send_async(policy, || async {
                Ok::<RequestBuilder, Infallible>(build_request())
            })
            .await
        {
            Ok(response) => Ok(response),
            Err(OutboundRequestError::Build(_)) => unreachable!("infallible builder"),
            Err(OutboundRequestError::Http(error)) => Err(error),
        }
    }

    pub async fn send_async<F, Fut, E>(
        &self,
        policy: RequestPolicy,
        build_request: F,
    ) -> Result<Response, OutboundRequestError<E>>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = Result<RequestBuilder, E>>,
    {
        self.send_async_with_rate_limit_observer(policy, build_request, |_| async {})
            .await
    }

    /// Sends a request while giving callers ownership of every 429 response
    /// before cooldown and retry handling discards it.
    pub async fn send_with_rate_limit_observer<F, O, OFut>(
        &self,
        policy: RequestPolicy,
        build_request: F,
        observe_rate_limited_response: O,
    ) -> Result<Response, OutboundHttpError>
    where
        F: Fn() -> RequestBuilder,
        O: Fn(Response) -> OFut,
        OFut: Future<Output = ()>,
    {
        match self
            .send_async_with_rate_limit_observer(
                policy,
                || async { Ok::<RequestBuilder, Infallible>(build_request()) },
                observe_rate_limited_response,
            )
            .await
        {
            Ok(response) => Ok(response),
            Err(OutboundRequestError::Build(_)) => unreachable!("infallible builder"),
            Err(OutboundRequestError::Http(error)) => Err(error),
        }
    }

    pub async fn send_async_with_rate_limit_observer<F, Fut, E, O, OFut>(
        &self,
        policy: RequestPolicy,
        build_request: F,
        observe_rate_limited_response: O,
    ) -> Result<Response, OutboundRequestError<E>>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = Result<RequestBuilder, E>>,
        O: Fn(Response) -> OFut,
        OFut: Future<Output = ()>,
    {
        self.send_async_with_observers(policy, build_request, observe_rate_limited_response, |_| {
            Ok(())
        })
        .await
    }

    /// Sends with a synchronous hook that runs for each actual initial
    /// dispatch after cooldown and host-pacing gates. It is suitable for
    /// observed indexer accounting; rejected local gates never reach it.
    pub async fn send_with_dispatch_observer<F, D>(
        &self,
        policy: RequestPolicy,
        build_request: F,
        observe_dispatch: D,
    ) -> Result<Response, OutboundHttpError>
    where
        F: Fn() -> RequestBuilder,
        D: Fn(&reqwest::Url) -> Result<(), OutboundHttpError> + Send + Sync,
    {
        match self
            .send_async_with_observers(
                policy,
                || async { Ok::<RequestBuilder, Infallible>(build_request()) },
                |_| async {},
                observe_dispatch,
            )
            .await
        {
            Ok(response) => Ok(response),
            Err(OutboundRequestError::Build(_)) => unreachable!("infallible builder"),
            Err(OutboundRequestError::Http(error)) => Err(error),
        }
    }

    /// Like [`Self::send_with_dispatch_observer`], but awaits a fallible
    /// admission hook immediately before each actual request attempt. The hook
    /// receives an owned URL so its future cannot borrow transport state.
    pub async fn send_with_async_dispatch_observer<F, D, DFut>(
        &self,
        policy: RequestPolicy,
        build_request: F,
        observe_dispatch: D,
    ) -> Result<Response, OutboundHttpError>
    where
        F: Fn() -> RequestBuilder,
        D: Fn(reqwest::Url) -> DFut + Send + Sync,
        DFut: Future<Output = Result<(), OutboundHttpError>>,
    {
        match self
            .send_async_with_async_observers(
                policy,
                || async { Ok::<RequestBuilder, Infallible>(build_request()) },
                |_| async {},
                observe_dispatch,
            )
            .await
        {
            Ok(response) => Ok(response),
            Err(OutboundRequestError::Build(_)) => unreachable!("infallible builder"),
            Err(OutboundRequestError::Http(error)) => Err(error),
        }
    }

    /// Combines the 429 response hook with an actual-dispatch hook. The latter
    /// is invoked after local gates and once per initial retry attempt.
    pub async fn send_with_rate_limit_and_dispatch_observer<F, O, OFut, D>(
        &self,
        policy: RequestPolicy,
        build_request: F,
        observe_rate_limited_response: O,
        observe_dispatch: D,
    ) -> Result<Response, OutboundHttpError>
    where
        F: Fn() -> RequestBuilder,
        O: Fn(Response) -> OFut,
        OFut: Future<Output = ()>,
        D: Fn(&reqwest::Url) -> Result<(), OutboundHttpError> + Send + Sync,
    {
        match self
            .send_async_with_observers(
                policy,
                || async { Ok::<RequestBuilder, Infallible>(build_request()) },
                observe_rate_limited_response,
                observe_dispatch,
            )
            .await
        {
            Ok(response) => Ok(response),
            Err(OutboundRequestError::Build(_)) => unreachable!("infallible builder"),
            Err(OutboundRequestError::Http(error)) => Err(error),
        }
    }

    /// Combines the 429 response hook with an awaited fallible dispatch hook.
    /// Admission runs after local pacing/cooldown gates and once for every
    /// retry and trusted redirect hop.
    pub async fn send_with_rate_limit_and_async_dispatch_observer<F, O, OFut, D, DFut>(
        &self,
        policy: RequestPolicy,
        build_request: F,
        observe_rate_limited_response: O,
        observe_dispatch: D,
    ) -> Result<Response, OutboundHttpError>
    where
        F: Fn() -> RequestBuilder,
        O: Fn(Response) -> OFut,
        OFut: Future<Output = ()>,
        D: Fn(reqwest::Url) -> DFut + Send + Sync,
        DFut: Future<Output = Result<(), OutboundHttpError>>,
    {
        match self
            .send_async_with_async_observers(
                policy,
                || async { Ok::<RequestBuilder, Infallible>(build_request()) },
                observe_rate_limited_response,
                observe_dispatch,
            )
            .await
        {
            Ok(response) => Ok(response),
            Err(OutboundRequestError::Build(_)) => unreachable!("infallible builder"),
            Err(OutboundRequestError::Http(error)) => Err(error),
        }
    }

    async fn send_async_with_observers<F, Fut, E, O, OFut, D>(
        &self,
        policy: RequestPolicy,
        build_request: F,
        observe_rate_limited_response: O,
        observe_dispatch: D,
    ) -> Result<Response, OutboundRequestError<E>>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = Result<RequestBuilder, E>>,
        O: Fn(Response) -> OFut,
        OFut: Future<Output = ()>,
        D: Fn(&reqwest::Url) -> Result<(), OutboundHttpError> + Send + Sync,
    {
        self.send_async_with_async_observers(
            policy,
            build_request,
            observe_rate_limited_response,
            move |url| std::future::ready(observe_dispatch(&url)),
        )
        .await
    }

    async fn send_async_with_async_observers<F, Fut, E, O, OFut, D, DFut>(
        &self,
        policy: RequestPolicy,
        build_request: F,
        observe_rate_limited_response: O,
        observe_dispatch: D,
    ) -> Result<Response, OutboundRequestError<E>>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = Result<RequestBuilder, E>>,
        O: Fn(Response) -> OFut,
        OFut: Future<Output = ()>,
        D: Fn(reqwest::Url) -> DFut + Send + Sync,
        DFut: Future<Output = Result<(), OutboundHttpError>>,
    {
        let mut attempt = 0u32;

        loop {
            attempt += 1;
            let builder = build_request().await.map_err(OutboundRequestError::Build)?;
            let (request_client, request) = builder.build_split();
            let request = request.map_err(|source| {
                OutboundRequestError::Http(OutboundHttpError::Transport {
                    scope: policy.scope.clone(),
                    request_label: policy.request_label.clone(),
                    attempts: attempt,
                    source,
                })
            })?;
            let dispatch_url = request.url().clone();
            let request_destination = policy
                .destination_cooldown_override
                .clone()
                .or_else(|| destination_key_from_url(&dispatch_url));

            if let Some(destination) = request_destination.as_ref()
                && let Some(remaining) = self.registry.active_destination_cooldown(destination)
                && remaining > policy.max_inline_cooldown_wait
            {
                // A recorded cooldown may run for hours; nothing waits that out
                // in-line. The caller is told how long is left and decides.
                counter!(
                    "scryer_outbound_http_rate_limited_total",
                    "scope" => policy.scope.to_string(),
                    "request_label" => policy.request_label.to_string(),
                    "source" => retry_after_source_label(RetryAfterSource::ExistingCooldown)
                        .to_string()
                )
                .increment(1);
                debug!(
                    destination = %destination,
                    request_label = policy.request_label.as_ref(),
                    remaining_ms = remaining.as_millis(),
                    "outbound HTTP destination cooldown exceeds in-line wait budget"
                );
                return Err(OutboundRequestError::Http(OutboundHttpError::RateLimited(
                    RateLimitedError {
                        scope: policy.scope.clone(),
                        retry_after: Some(remaining),
                        attempts: attempt,
                        retry_after_source: RetryAfterSource::ExistingCooldown,
                        request_label: policy.request_label.clone(),
                    },
                )));
            }

            if let Some(destination) = request_destination.as_ref()
                && let Some(wait_duration) = self
                    .registry
                    .wait_for_destination_if_needed(destination)
                    .await
            {
                counter!(
                    "scryer_outbound_http_destination_cooldown_wait_total",
                    "destination" => destination.to_string(),
                    "request_label" => policy.request_label.to_string()
                )
                .increment(1);
                histogram!(
                    "scryer_outbound_http_destination_cooldown_wait_seconds",
                    "destination" => destination.to_string(),
                    "request_label" => policy.request_label.to_string()
                )
                .record(wait_duration.as_secs_f64());
                debug!(
                    destination = %destination,
                    request_label = policy.request_label.as_ref(),
                    wait_ms = wait_duration.as_millis(),
                    "outbound HTTP destination cooldown wait"
                );
            }

            if let Some(host) = host_key_from_url(&dispatch_url)
                && let Some(wait_duration) = self
                    .registry
                    .acquire_host_rps_for_request(&host, policy.host_rps_override.as_ref())
                    .await
            {
                counter!(
                    "scryer_outbound_http_host_rps_wait_total",
                    "host" => host.to_string(),
                    "request_label" => policy.request_label.to_string()
                )
                .increment(1);
                histogram!(
                    "scryer_outbound_http_host_rps_wait_seconds",
                    "host" => host.to_string(),
                    "request_label" => policy.request_label.to_string()
                )
                .record(wait_duration.as_secs_f64());
                debug!(
                    host = %host,
                    request_label = policy.request_label.as_ref(),
                    wait_ms = wait_duration.as_millis(),
                    "outbound HTTP host RPS wait"
                );
            }

            observe_dispatch(dispatch_url.clone())
                .await
                .map_err(OutboundRequestError::Http)?;
            let builder = RequestBuilder::from_parts(request_client, request);
            let send_result = match policy.redirect_mode {
                RedirectMode::NoFollow => builder
                    .send()
                    .await
                    .map_err(TrustedRedirectSendError::Request),
                RedirectMode::TrustedFollow { max_hops } => {
                    self.send_builder_with_trusted_redirects(
                        builder,
                        policy.request_label.as_ref(),
                        policy.host_rps_override.as_ref(),
                        max_hops,
                        &observe_dispatch,
                    )
                    .await
                }
            };

            match send_result {
                Ok(response) if response.status() != StatusCode::TOO_MANY_REQUESTS => {
                    if let Some(destination) = policy
                        .destination_cooldown_override
                        .clone()
                        .or_else(|| destination_key_from_url(response.url()))
                        .or(request_destination)
                    {
                        self.registry.note_destination_success(&destination);
                    }
                    return Ok(response);
                }
                Ok(response) => {
                    let retry_index = attempt.saturating_sub(1);
                    let fallback_backoff = policy.backoff_for_retry(retry_index);
                    let (candidate_delay, candidate_source) =
                        retry_after_delay(response.headers(), fallback_backoff);
                    let response_destination =
                        policy.destination_cooldown_override.clone().or_else(|| {
                            destination_key_from_url(response.url()).or(request_destination)
                        });
                    observe_rate_limited_response(response).await;
                    let (effective_delay, effective_source) =
                        if let Some(destination) = response_destination.as_ref() {
                            match policy.prowlarr_refusal.as_ref() {
                                Some(refusal) => {
                                    self.registry
                                        .record_destination_refusal(
                                            destination,
                                            candidate_delay,
                                            candidate_source,
                                            refusal.reason(),
                                        )
                                        .await
                                }
                                None => {
                                    self.registry
                                        .record_destination_cooldown(
                                            destination,
                                            candidate_delay,
                                            candidate_source,
                                        )
                                        .await
                                }
                            }
                        } else {
                            (candidate_delay, candidate_source)
                        };

                    counter!(
                        "scryer_outbound_http_429_total",
                        "scope" => policy.scope.to_string(),
                        "request_label" => policy.request_label.to_string(),
                        "source" => retry_after_source_label(effective_source).to_string()
                    )
                    .increment(1);

                    debug!(
                        scope = %policy.scope,
                        request_label = policy.request_label.as_ref(),
                        attempt,
                        retry_after_source = retry_after_source_label(effective_source),
                        retry_after_ms = effective_delay.as_millis(),
                        "outbound HTTP received 429"
                    );

                    if policy.retry_allowed(attempt) {
                        continue;
                    }

                    counter!(
                        "scryer_outbound_http_rate_limited_total",
                        "scope" => policy.scope.to_string(),
                        "request_label" => policy.request_label.to_string(),
                        "source" => retry_after_source_label(effective_source).to_string()
                    )
                    .increment(1);

                    return Err(OutboundRequestError::Http(OutboundHttpError::RateLimited(
                        RateLimitedError {
                            scope: policy.scope.clone(),
                            retry_after: Some(effective_delay),
                            attempts: attempt,
                            retry_after_source: effective_source,
                            request_label: policy.request_label.clone(),
                        },
                    )));
                }
                Err(TrustedRedirectSendError::Rejected(error)) => {
                    return Err(OutboundRequestError::Http(error));
                }
                Err(TrustedRedirectSendError::Request(source)) => {
                    if is_retryable_transport_error(&source) && policy.retry_allowed(attempt) {
                        let backoff = policy.backoff_for_retry(attempt.saturating_sub(1));
                        counter!(
                            "scryer_outbound_http_transport_retry_total",
                            "scope" => policy.scope.to_string(),
                            "request_label" => policy.request_label.to_string()
                        )
                        .increment(1);
                        histogram!(
                            "scryer_outbound_http_transport_backoff_seconds",
                            "scope" => policy.scope.to_string(),
                            "request_label" => policy.request_label.to_string()
                        )
                        .record(backoff.as_secs_f64());
                        debug!(
                            scope = %policy.scope,
                            request_label = policy.request_label.as_ref(),
                            attempt,
                            backoff_ms = backoff.as_millis(),
                            error = %source,
                            "outbound HTTP transport retry"
                        );
                        sleep(backoff).await;
                        continue;
                    }

                    return Err(OutboundRequestError::Http(OutboundHttpError::Transport {
                        scope: policy.scope.clone(),
                        request_label: policy.request_label.clone(),
                        attempts: attempt,
                        source,
                    }));
                }
            }
        }
    }
}

#[derive(Debug)]
enum TrustedRedirectSendError {
    Request(reqwest::Error),
    Rejected(OutboundHttpError),
}

#[derive(Debug, Error)]
#[error("request '{request_label}' was rate limited for scope '{scope}' after {attempts} attempts")]
pub struct RateLimitedError {
    pub scope: RateLimitScopeKey,
    pub retry_after: Option<Duration>,
    pub attempts: u32,
    pub retry_after_source: RetryAfterSource,
    pub request_label: Cow<'static, str>,
}

#[derive(Debug, Error)]
pub enum OutboundHttpError {
    #[error("outbound dispatch was rejected before send")]
    DispatchRejected,
    #[error(transparent)]
    RateLimited(#[from] RateLimitedError),
    #[error(
        "request '{request_label}' transport failed for scope '{scope}' after {attempts} attempts: {source}"
    )]
    Transport {
        scope: RateLimitScopeKey,
        request_label: Cow<'static, str>,
        attempts: u32,
        #[source]
        source: reqwest::Error,
    },
}

#[derive(Debug)]
pub enum OutboundRequestError<E> {
    Build(E),
    Http(OutboundHttpError),
}

fn retry_after_delay(
    headers: &HeaderMap,
    fallback_delay: Duration,
) -> (Duration, RetryAfterSource) {
    let Some(raw_header) = headers.get(RETRY_AFTER) else {
        return (fallback_delay, RetryAfterSource::FallbackBackoff);
    };
    let Ok(raw_value) = raw_header.to_str() else {
        return (fallback_delay, RetryAfterSource::FallbackBackoff);
    };
    parse_retry_after(raw_value).unwrap_or((fallback_delay, RetryAfterSource::FallbackBackoff))
}

/// How long a request will sit waiting for an active destination cooldown
/// before it gives up and reports [`OutboundHttpError::RateLimited`].
///
/// This bounds *waiting*, not the cooldown itself: a server that asks for two
/// hours gets two hours of quiet (see [`MAX_DESTINATION_COOLDOWN`]), but no
/// caller holds a task, a thread, or a user's request open for it.
/// `SCRYER_OUTBOUND_RETRY_AFTER_MAX_SECS` overrides the default.
fn default_max_inline_cooldown_wait() -> Duration {
    const DEFAULT_MAX_INLINE_COOLDOWN_WAIT_SECS: u64 = 5 * 60;
    std::env::var("SCRYER_OUTBOUND_RETRY_AFTER_MAX_SECS")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .map(Duration::from_secs)
        .unwrap_or_else(|| Duration::from_secs(DEFAULT_MAX_INLINE_COOLDOWN_WAIT_SECS))
}

pub fn parse_retry_after(raw_value: &str) -> Option<(Duration, RetryAfterSource)> {
    parse_retry_after_at(raw_value, Utc::now())
}

/// [`parse_retry_after`] against a caller-supplied `now`, so an HTTP-date
/// value resolves to an exact delay.
pub fn parse_retry_after_at(
    raw_value: &str,
    now: DateTime<Utc>,
) -> Option<(Duration, RetryAfterSource)> {
    let trimmed = raw_value.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Ok(retry_at) = DateTime::parse_from_rfc2822(trimmed) {
        let retry_at = retry_at.with_timezone(&Utc);
        if retry_at > now
            && let Ok(delay) = (retry_at - now).to_std()
            && !delay.is_zero()
        {
            return Some((delay, RetryAfterSource::HttpDate));
        }
    }

    if let Ok(seconds) = trimmed.parse::<u64>()
        && seconds > 0
    {
        return Some((Duration::from_secs(seconds), RetryAfterSource::Seconds));
    }

    None
}

pub fn host_key_from_url(url: &reqwest::Url) -> Option<HostKey> {
    url.host_str().map(HostKey::from)
}

pub fn destination_key_from_url(url: &reqwest::Url) -> Option<DestinationKey> {
    let host = url.host_str()?;
    let host_key = HostKey::from(host);
    if host_is_loopback(host_key.as_str()) {
        return url
            .port_or_known_default()
            .map(|port| DestinationKey::from(format!("{}:{port}", host_key.as_str())))
            .or_else(|| Some(DestinationKey::from(host_key.as_str())));
    }

    Some(DestinationKey::from(host_key.as_str()))
}

fn redirect_target_url(response: &Response) -> Option<reqwest::Url> {
    if !response.status().is_redirection() {
        return None;
    }
    let location = response.headers().get(LOCATION)?.to_str().ok()?;
    response.url().join(location).ok()
}

fn normalize_host_key(value: &str) -> String {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

fn host_is_loopback(host: &str) -> bool {
    matches!(host, "localhost" | "::1")
        || host.parse::<IpAddr>().map_or_default(|ip| ip.is_loopback())
}

fn classify_host_rps_profile(host: &str) -> HostRpsProfileAssignment {
    if host_is_loopback(host) {
        return HostRpsProfileAssignment {
            profile: HostRpsProfile::unthrottled(),
            source: HostRpsProfileSource::Loopback,
        };
    }

    if host_is_local_or_managed(host) {
        return HostRpsProfileAssignment {
            profile: HostRpsProfile::limited(LOCAL_MANAGED_HOST_RPS, LOCAL_MANAGED_HOST_RPS_BURST),
            source: HostRpsProfileSource::LocalOrManagedDefault,
        };
    }

    HostRpsProfileAssignment {
        profile: default_public_host_rps_profile(),
        source: HostRpsProfileSource::UnknownPublicDefault,
    }
}

/// The default pace a public host gets, or `None` for a loopback, local or
/// managed host. A client that paces its own public service lower asks here
/// first, so a local stand-in for that service keeps its own classification.
pub fn public_host_rps_default(host: &HostKey) -> Option<HostRpsProfile> {
    let assignment = classify_host_rps_profile(host.as_str());
    match assignment.source {
        HostRpsProfileSource::UnknownPublicDefault => Some(assignment.profile),
        HostRpsProfileSource::LocalOrManagedDefault
        | HostRpsProfileSource::Loopback
        | HostRpsProfileSource::ExplicitRegistration
        | HostRpsProfileSource::RequestPolicyOverride => None,
    }
}

fn host_is_local_or_managed(host: &str) -> bool {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(ip) => ip.is_private() || ip.is_link_local(),
            IpAddr::V6(ip) => ip.is_unique_local() || ip.is_unicast_link_local(),
        };
    }

    !host.contains('.')
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".home.arpa")
}

fn default_public_host_rps_profile() -> HostRpsProfile {
    let rps = std::env::var("SCRYER_OUTBOUND_HOST_RPS")
        .ok()
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(DEFAULT_HOST_RPS);
    HostRpsProfile::limited(rps, DEFAULT_HOST_RPS_BURST)
}

fn bounded_exponential_backoff(base: Duration, max: Duration, retry_index: u32) -> Duration {
    if base.is_zero() || max.is_zero() {
        return Duration::ZERO;
    }

    let shift = retry_index.min(31);
    let factor = 1u128 << shift;
    let base_millis = base.as_millis();
    let max_millis = max.as_millis();
    let scaled = base_millis.saturating_mul(factor).min(max_millis);
    Duration::from_millis(scaled.min(u64::MAX as u128) as u64)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TransportFailureKind {
    Retryable,
    Permanent,
}

/// Reqwest and IO facts take precedence; only opaque TLS/HTTP source
/// diagnostics reach the single text classifier below.
fn classify_transport_failure(error: &reqwest::Error) -> TransportFailureKind {
    if error.is_builder() || error.is_redirect() || error.is_status() || error.is_decode() {
        return TransportFailureKind::Permanent;
    }
    if error.is_timeout() {
        return TransportFailureKind::Retryable;
    }
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        if let Some(io) = cause.downcast_ref::<std::io::Error>() {
            match io.kind() {
                std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::InvalidInput => {
                    return TransportFailureKind::Permanent;
                }
                std::io::ErrorKind::ConnectionReset
                | std::io::ErrorKind::ConnectionAborted
                | std::io::ErrorKind::BrokenPipe
                | std::io::ErrorKind::UnexpectedEof
                | std::io::ErrorKind::TimedOut => return TransportFailureKind::Retryable,
                _ => {}
            }
        }
        source = cause.source();
    }
    let text = transport_error_chain_text(error);
    let opaque = classify_transport_error_text(&text);
    if opaque == TransportFailureKind::Retryable || error.is_connect() {
        TransportFailureKind::Retryable
    } else {
        TransportFailureKind::Permanent
    }
}

fn is_retryable_transport_error(error: &reqwest::Error) -> bool {
    classify_transport_failure(error) == TransportFailureKind::Retryable
}

fn transport_error_chain_text(error: &reqwest::Error) -> String {
    let mut messages = vec![error.to_string()];
    let mut source = std::error::Error::source(error);
    while let Some(error) = source {
        messages.push(error.to_string());
        source = std::error::Error::source(error);
    }
    messages.join(": ")
}

fn classify_transport_error_text(message: &str) -> TransportFailureKind {
    let normalized = message.to_ascii_lowercase();
    if normalized.contains("certificate") || normalized.contains("invalid url") {
        return TransportFailureKind::Permanent;
    }

    let retryable = [
        "peer closed connection without sending tls close_notify",
        "connection closed before message completed",
        "connection reset",
        "unexpected eof",
        "end of file",
        "broken pipe",
    ]
    .iter()
    .any(|needle| normalized.contains(needle));
    if retryable {
        TransportFailureKind::Retryable
    } else {
        TransportFailureKind::Permanent
    }
}

#[cfg(test)]
fn retryable_transport_error_text(message: &str) -> bool {
    classify_transport_error_text(message) == TransportFailureKind::Retryable
}

fn retry_after_source_label(source: RetryAfterSource) -> &'static str {
    match source {
        RetryAfterSource::HttpDate => "http_date",
        RetryAfterSource::Seconds => "seconds",
        RetryAfterSource::FallbackBackoff => "fallback_backoff",
        RetryAfterSource::ExistingCooldown => "existing_cooldown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    use std::io;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::SystemTime;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    /// A self-signed CA, reused from the plugin HTTP host tests, standing in
    /// for an operator-uploaded private root.
    pub(crate) const TEST_EXTRA_CA_PEM: &str = concat!(
        "-----BEGIN CERTIFICATE-----\n",
        "MIIDITCCAgmgAwIBAgIUY40m7DS0vG3xUR0EXxPLYFVq/WkwDQYJKoZIhvcNAQEL\n",
        "BQAwGDEWMBQGA1UEAwwNZTJlLWppbWFrdS1jYTAeFw0yNjA1MjExNzE4NTNaFw0z\n",
        "NjA1MTgxNzE4NTNaMBgxFjAUBgNVBAMMDWUyZS1qaW1ha3UtY2EwggEiMA0GCSqG\n",
        "SIb3DQEBAQUAA4IBDwAwggEKAoIBAQCygxcuiabmKSdpOdnE2Vg9x8AxDtsv3apm\n",
        "qaAeDTaG2uPeSjQsxKJfYDkRmOS9eqEV+yYQeiRwAdq3vadUd/eVlfvvrCtCswkx\n",
        "vHhDvKpgc8KW239IdygK8JFHJz1FTfZRfgWgiKGnlqef6R1w8BjewD6/byv+VJxR\n",
        "cQaVmrBfc7ZzXL41C/WCpdZLMyzRn1EeoEvTYqn1+Yqhhx8WlIQlT2Ha3gOIvAAX\n",
        "Xh1CyfosZbFGfuVk4njM01K00N8GaMk0CWwMvgKADPKNh29S1Pv4PnL5k03Qb4gS\n",
        "bAMRWJi+xMYmtAdINPnJscPKj++vOMdJxGQunpgkXKoHELZWLOANAgMBAAGjYzBh\n",
        "MB8GA1UdIwQYMBaAFMJFcy1sAajZvY0Amv6QuPe4iqPUMA8GA1UdEwEB/wQFMAMB\n",
        "Af8wDgYDVR0PAQH/BAQDAgEGMB0GA1UdDgQWBBTCRXMtbAGo2b2NAJr+kLj3uIqj\n",
        "1DANBgkqhkiG9w0BAQsFAAOCAQEAIZkWiXfdJSLtHUlqUfT5R9ko8acIt1uQt2kI\n",
        "3SiDqyFrHWTT+cyfFyqBIEASPLX9fgPHkz42K4P1Kc9W4JR8o/QWRK7A0hvbCzuB\n",
        "Z/5+agQ15hA1priLKk/oqoILFhT3LHR3/6mzk6vJ3EmIyDITUZ6tQiQS0zyXCxpR\n",
        "8aCN5dsNaBwN42hxBrm/7TjiNCdX54zjLg6cPbtrsHnAI7NBi3O/WNEYISiUcC5O\n",
        "FnEYx13QF8BQo/cY55EZDrEnF4+R6Q3DPQJHhd6tIoEYvxp8wVnUjQb3nWib1wvW\n",
        "dlYNMnHca3kyT/MHY4oX5MmPsHY8ANxBBz0XSKw5ysN4cNpK/Q==\n",
        "-----END CERTIFICATE-----\n",
    );

    /// The whole point of the cache: preparing two plugin targets must not
    /// rebuild (and so must not re-read from disk) the platform root store.
    #[test]
    fn plugin_target_preparation_reuses_the_cached_platform_roots() {
        let system = cached_tls_client_config("").expect("system TLS config");
        assert!(Arc::ptr_eq(
            &system,
            &cached_tls_client_config("").expect("system TLS config")
        ));
        // Whitespace-only bundles are the "no bundle" case, not a new entry.
        assert!(Arc::ptr_eq(
            &system,
            &cached_tls_client_config("   \n").expect("system TLS config")
        ));

        // Two DNS-free preparations against a public literal address.
        for _ in 0..2 {
            prepare_plugin_blocking_http_target("https://93.184.216.34/", "", "test")
                .expect("prepared plugin target");
        }

        assert!(Arc::ptr_eq(
            &system,
            &cached_tls_client_config("").expect("system TLS config")
        ));
    }

    /// An uploaded bundle gets its own cached configuration, and its root is
    /// the one that ends up in the verifier's extra roots.
    #[test]
    fn extra_ca_bundle_is_cached_separately_and_carries_its_root() {
        let ders =
            uploaded_root_certificate_ders(TEST_EXTRA_CA_PEM).expect("bundle DER should parse");
        assert_eq!(ders.len(), 1);

        let mut store = rustls::RootCertStore::empty();
        store
            .add(ders[0].clone())
            .expect("bundle root should be accepted as a trust anchor");
        assert_eq!(store.len(), 1);

        let bundled = cached_tls_client_config(TEST_EXTRA_CA_PEM).expect("bundled TLS config");
        let system = cached_tls_client_config("").expect("system TLS config");
        assert!(!Arc::ptr_eq(&bundled, &system));
        assert!(Arc::ptr_eq(
            &bundled,
            &cached_tls_client_config(TEST_EXTRA_CA_PEM).expect("bundled TLS config")
        ));
    }

    #[test]
    fn a_malformed_extra_ca_bundle_is_still_rejected() {
        let error = cached_tls_client_config("-----BEGIN CERTIFICATE-----\nnot base64\n")
            .expect_err("a malformed bundle must not be trusted");
        assert!(
            error.contains("uploaded trusted certificate bundle"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn transport_proxy_credentials_are_redacted_in_debug_output() {
        let credentials = TransportProxyCredentials {
            username: "private-username",
            password: "private-password",
        };
        let debug = format!("{credentials:?}");
        assert!(!debug.contains(credentials.username));
        assert!(!debug.contains(credentials.password));
        assert!(debug.contains("<redacted>"));
    }

    #[test]
    fn transport_proxy_egress_url_maps_remote_dns_onto_the_scheme() {
        // Local resolution: the stored URL is what reqwest gets.
        assert_eq!(
            transport_proxy_egress_url("socks5://gateway:1080", false),
            "socks5://gateway:1080"
        );
        assert_eq!(
            transport_proxy_egress_url("socks4://gateway:1080", false),
            "socks4://gateway:1080"
        );
        // Proxy-side resolution is a scheme in reqwest, a flag in the store.
        assert_eq!(
            transport_proxy_egress_url("socks5://gateway:1080", true),
            "socks5h://gateway:1080"
        );
        assert_eq!(
            transport_proxy_egress_url("socks4://gateway:1080", true),
            "socks4a://gateway:1080"
        );
        // HTTP CONNECT always forwards a hostname; the flag has no scheme to
        // map onto, and the URL is returned untouched rather than mangled.
        assert_eq!(
            transport_proxy_egress_url("http://gateway:3128", true),
            "http://gateway:3128"
        );
        assert_eq!(
            transport_proxy_egress_url("  https://gateway:3128  ", false),
            "https://gateway:3128"
        );
    }

    #[test]
    fn transport_proxy_egress_url_preserves_endpoint_spelling_with_mixed_case_schemes() {
        for (input, expected) in [
            ("SOCKS5://GateWay:1080", "socks5h://GateWay:1080"),
            ("SoCkS4://GateWay:1080", "socks4a://GateWay:1080"),
            ("SOCKS5H://GateWay:1080", "SOCKS5H://GateWay:1080"),
            ("HTTPS://GateWay:3128", "HTTPS://GateWay:3128"),
            ("☃://gateway", "☃://gateway"),
        ] {
            assert_eq!(transport_proxy_egress_url(input, true), expected);
            assert_eq!(transport_proxy_egress_url(input, false), input);
        }
    }

    #[test]
    fn transport_proxy_client_accepts_every_supported_scheme() {
        for proxy_url in [
            "http://gateway:3128",
            "https://gateway:3128",
            "socks4://gateway:1080",
            "socks4a://gateway:1080",
            "socks5://gateway:1080",
            "socks5h://gateway:1080",
        ] {
            transport_proxy_reqwest_client(proxy_url, None, Duration::from_secs(5))
                .unwrap_or_else(|error| panic!("{proxy_url} should build a client: {error}"));
            blocking_transport_proxy_reqwest_client(proxy_url, None, Duration::from_secs(5), "")
                .unwrap_or_else(|error| {
                    panic!("{proxy_url} should build a blocking client: {error}")
                });
        }
    }

    /// `Proxy::all` is lazy: it accepts any parseable URL and only rejects an
    /// unsupported scheme when it tries to dial. Scheme validation therefore
    /// belongs to the configuration workflow (`normalize_proxy_endpoint`),
    /// not to this factory — pinned here so nobody assumes otherwise.
    #[test]
    fn transport_proxy_client_does_not_validate_the_proxy_scheme() {
        assert!(
            transport_proxy_reqwest_client("ftp://gateway:2121", None, Duration::from_secs(5),)
                .is_ok()
        );
        assert!(
            transport_proxy_reqwest_client("not a url", None, Duration::from_secs(5),).is_err(),
            "an unparseable proxy URL is still rejected"
        );
    }

    /// Minimal in-process HTTP proxy: accepts absolute-form requests, records
    /// what it was asked to fetch, and answers without contacting the origin.
    async fn spawn_recording_http_proxy() -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("proxy double should bind");
        let address = listener.local_addr().expect("proxy double should be bound");
        let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let recorder = Arc::clone(&seen);
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let recorder = Arc::clone(&recorder);
                tokio::spawn(async move {
                    let mut buffer = vec![0u8; 4096];
                    let mut received = Vec::new();
                    loop {
                        let Ok(read) = stream.read(&mut buffer).await else {
                            return;
                        };
                        if read == 0 {
                            break;
                        }
                        received.extend_from_slice(&buffer[..read]);
                        if received
                            .array_windows::<4>()
                            .any(|window| window == b"\r\n\r\n")
                        {
                            break;
                        }
                    }
                    let request = String::from_utf8_lossy(&received).to_string();
                    if let Some(line) = request.lines().next() {
                        recorder
                            .lock()
                            .expect("proxy recorder lock")
                            .push(line.to_string());
                    }
                    let _ = stream
                        .write_all(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 7\r\nContent-Type: text/plain\r\n\r\nproxied",
                        )
                        .await;
                    let _ = stream.flush().await;
                });
            }
        });
        (format!("http://{address}"), seen)
    }

    #[tokio::test]
    async fn transport_proxy_client_egresses_through_the_proxy_with_basic_auth() {
        let (proxy_url, seen) = spawn_recording_http_proxy().await;
        let client = transport_proxy_reqwest_client(
            &proxy_url,
            Some(TransportProxyCredentials {
                username: "operator",
                password: "s3cret",
            }),
            Duration::from_secs(5),
        )
        .expect("proxied client should build");

        let response = client
            .get("http://indexer.invalid/api?t=caps")
            .send()
            .await
            .expect("the proxy double answers");
        assert_eq!(response.status().as_u16(), 200);
        assert_eq!(response.text().await.expect("body"), "proxied");

        let seen = seen.lock().expect("proxy recorder lock").clone();
        assert_eq!(seen.len(), 1, "expected exactly one proxied request");
        // Absolute-form request line proves the hop went through the proxy
        // rather than straight at the (nonexistent) origin.
        assert!(
            seen[0].contains("http://indexer.invalid/api?t=caps"),
            "unexpected proxied request line: {}",
            seen[0]
        );
    }

    #[tokio::test]
    async fn transport_proxy_client_honors_its_request_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("silent proxy should bind");
        let address = listener.local_addr().expect("silent proxy should be bound");
        tokio::spawn(async move {
            // Accept and never answer: the client's own timeout must fire.
            let mut held = Vec::new();
            while let Ok((stream, _)) = listener.accept().await {
                held.push(stream);
            }
        });
        let client = transport_proxy_reqwest_client(
            &format!("http://{address}"),
            None,
            Duration::from_millis(250),
        )
        .expect("proxied client should build");

        let error = client
            .get("http://indexer.invalid/api")
            .send()
            .await
            .expect_err("a silent proxy must time the request out");
        assert!(error.is_timeout(), "unexpected error: {error}");
    }

    #[test]
    fn indexer_timeout_policy_is_fixed_for_direct_and_proxied_requests() {
        assert_eq!(effective_indexer_timeout(None), Duration::from_mins(2));
        assert_eq!(effective_indexer_timeout(Some(60)), INDEXER_HTTP_TIMEOUT);
        assert_eq!(
            effective_indexer_timeout(Some(u32::MAX)),
            INDEXER_HTTP_TIMEOUT
        );
        assert_eq!(effective_proxy_request_timeout(60), Duration::from_secs(65));
        assert_eq!(
            effective_proxy_request_timeout(u32::MAX),
            INDEXER_HTTP_TIMEOUT
        );
        assert!(LONG_RUNNING_HTTP_OPERATION_TIMEOUT > INDEXER_HTTP_TIMEOUT);
    }

    #[test]
    fn parses_http_date_retry_after_first() {
        // A fixed `now` on a whole second: the HTTP date carries whole seconds
        // only, so the parsed delay is exact.
        let now = DateTime::parse_from_rfc3339("2026-01-02T03:04:05Z")
            .unwrap()
            .with_timezone(&Utc);
        let header = (now + chrono::Duration::seconds(60)).to_rfc2822();
        let (delay, source) =
            parse_retry_after_at(&header, now).expect("expected parsed Retry-After");

        assert_eq!(source, RetryAfterSource::HttpDate);
        assert_eq!(delay, Duration::from_mins(1));
    }

    #[test]
    fn falls_back_to_seconds_when_date_parse_fails() {
        let (delay, source) = parse_retry_after("120").expect("expected parsed Retry-After");

        assert_eq!(source, RetryAfterSource::Seconds);
        assert_eq!(delay, Duration::from_mins(2));
    }

    #[test]
    fn falls_back_to_bounded_backoff_when_header_is_invalid() {
        let mut headers = HeaderMap::new();
        headers.insert(
            RETRY_AFTER,
            reqwest::header::HeaderValue::from_static("not-a-date"),
        );
        let (delay, source) = retry_after_delay(&headers, Duration::from_secs(7));

        assert_eq!(source, RetryAfterSource::FallbackBackoff);
        assert_eq!(delay, Duration::from_secs(7));
    }

    #[test]
    fn past_or_zero_retry_after_uses_fallback_backoff() {
        let past = DateTime::<Utc>::from(SystemTime::now() - Duration::from_secs(5)).to_rfc2822();
        let mut past_headers = HeaderMap::new();
        past_headers.insert(
            RETRY_AFTER,
            reqwest::header::HeaderValue::from_str(&past).expect("valid Retry-After header"),
        );
        let mut zero_headers = HeaderMap::new();
        zero_headers.insert(RETRY_AFTER, reqwest::header::HeaderValue::from_static("0"));
        let (past_delay, past_source) = retry_after_delay(&past_headers, Duration::from_secs(9));
        let (zero_delay, zero_source) = retry_after_delay(&zero_headers, Duration::from_secs(9));

        assert_eq!(past_source, RetryAfterSource::FallbackBackoff);
        assert_eq!(past_delay, Duration::from_secs(9));
        assert_eq!(zero_source, RetryAfterSource::FallbackBackoff);
        assert_eq!(zero_delay, Duration::from_secs(9));
    }

    #[test]
    fn operator_http_urls_allow_homelab_destinations() {
        for raw in [
            "http://localhost:9696",
            "http://127.0.0.1:8080",
            "http://192.168.1.50:9696",
            "http://10.42.0.12:8080",
            "http://prowlarr:9696",
        ] {
            validate_operator_http_url(raw, "operator integration")
                .unwrap_or_else(|error| panic!("{raw} should be operator-valid: {error}"));
        }
    }

    #[test]
    fn operator_http_urls_reject_bad_syntax_and_credentials() {
        assert_matches!(
            validate_operator_http_url("ftp://example.test", "operator integration"),
            Err(OutboundDestinationError::UnsupportedScheme { .. })
        );
        assert_matches!(
            validate_operator_http_url("https://user:secret@example.test", "operator integration"),
            Err(OutboundDestinationError::EmbeddedCredentials { .. })
        );
    }

    #[tokio::test]
    async fn untrusted_public_http_targets_reject_private_and_local_addresses() {
        for raw in [
            "http://127.0.0.1/",
            "http://10.0.0.1/",
            "http://172.16.0.1/",
            "http://192.168.1.1/",
            "http://169.254.1.1/",
            "http://0.0.0.0/",
            "http://255.255.255.255/",
            "http://224.0.0.1/",
            "http://[::1]/",
            "http://[fc00::1]/",
            "http://[fe80::1]/",
            "http://[ff02::1]/",
        ] {
            assert!(
                matches!(
                    prepare_untrusted_public_http_target(raw, "untrusted fetch").await,
                    Err(OutboundDestinationError::ForbiddenAddress { .. })
                ),
                "{raw} should be blocked for untrusted fetches"
            );
        }
    }

    #[tokio::test]
    async fn untrusted_public_http_target_records_validated_socket_addresses() {
        let target = prepare_untrusted_public_http_target(
            "http://93.184.216.34:8080/artifact.wasm",
            "untrusted fetch",
        )
        .await
        .expect("literal public IP target should prepare");

        assert_eq!(target.host(), "93.184.216.34");
        assert_eq!(
            target.resolved_addrs(),
            &[SocketAddr::from(([93, 184, 216, 34], 8080))]
        );
    }

    const PLUGIN_EGRESS_BLOCKED_TARGETS: &[&str] = &[
        "http://169.254.169.254/latest/meta-data/",
        "http://169.254.1.1/",
        "http://100.100.100.200/latest/meta-data/",
        "http://[::ffff:169.254.169.254]/latest/meta-data/",
        "http://[fe80::1]/",
        "http://metadata.google.internal/computeMetadata/v1/",
    ];

    const PLUGIN_EGRESS_ALLOWED_TARGETS: &[&str] = &[
        "http://127.0.0.1/",
        "http://10.0.0.1/",
        "http://172.16.0.1/",
        "http://192.168.1.1/",
        "http://[::1]/",
        "http://[fc00::1]/",
    ];

    #[tokio::test]
    async fn plugin_http_targets_block_link_local_and_metadata() {
        for raw in PLUGIN_EGRESS_BLOCKED_TARGETS {
            assert!(
                matches!(
                    prepare_plugin_http_target(
                        raw,
                        "plugin egress",
                        &PluginEgressPolicy::default()
                    )
                    .await,
                    Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. })
                ),
                "{raw} must be blocked for plugin egress"
            );
        }
    }

    #[test]
    fn plugin_blocking_http_targets_block_link_local_and_metadata() {
        for raw in PLUGIN_EGRESS_BLOCKED_TARGETS {
            assert!(
                matches!(
                    prepare_plugin_blocking_http_target(raw, "", "plugin egress"),
                    Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. })
                ),
                "{raw} must be blocked for blocking plugin egress"
            );
        }
    }

    #[test]
    fn policy_aware_blocking_target_blocks_link_local_literals_outside_operator_origins() {
        let policy = PluginEgressPolicy::for_operator_configured_url(
            "http://host.containers.internal:9091/transmission",
        );

        assert!(matches!(
            prepare_plugin_blocking_http_target_with_policy(
                "http://169.254.1.2:9091/transmission",
                "",
                "plugin egress",
                &policy,
            ),
            Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. })
        ));
    }

    #[test]
    fn policy_aware_blocking_target_allows_operator_configured_link_local_literal() {
        let policy = PluginEgressPolicy::for_operator_configured_url("http://169.254.1.2:8080");

        let target = prepare_plugin_blocking_http_target_with_policy(
            "http://169.254.1.2:8080/api/v2/app/version",
            "",
            "plugin egress",
            &policy,
        )
        .expect("an operator-configured link-local literal should prepare");

        assert_eq!(
            target.resolved_addrs(),
            &[SocketAddr::from(([169, 254, 1, 2], 8080))]
        );
    }

    #[tokio::test]
    async fn policy_aware_async_target_allows_operator_configured_link_local_literal() {
        let policy = PluginEgressPolicy::for_operator_configured_url("http://169.254.1.2:9696");

        let target = prepare_plugin_http_target(
            "http://169.254.1.2:9696/1/download?apikey=secret&link=abc",
            "indexer download artifact",
            &policy,
        )
        .await
        .expect("an operator-configured link-local literal should prepare");

        assert_eq!(
            target.resolved_addrs(),
            &[SocketAddr::from(([169, 254, 1, 2], 9696))]
        );
        assert!(matches!(
            prepare_plugin_http_target(
                "http://169.254.1.3:9696/1/download",
                "indexer download artifact",
                &policy,
            )
            .await,
            Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. })
        ));
    }

    #[tokio::test]
    async fn cached_plugin_targets_reuse_a_client_only_for_the_same_build_inputs() {
        let cache = PinnedPluginHttpClientCache::default();
        let policy = PluginEgressPolicy::default();
        let prepare = |raw: &'static str, policy: PluginEgressPolicy| {
            let cache = &cache;
            async move {
                prepare_plugin_http_target_with_extra_ca_cached(
                    raw,
                    "",
                    "plugin egress",
                    &policy,
                    cache,
                )
                .await
            }
        };

        let first = prepare("http://127.0.0.1:8080/a", policy.clone())
            .await
            .expect("loopback prepares");
        let second = prepare("http://127.0.0.1:8080/b?page=2", policy.clone())
            .await
            .expect("loopback prepares");
        assert_eq!(
            cache.len(),
            1,
            "the same host and addresses reuse one client"
        );
        assert_eq!(second.url().as_str(), "http://127.0.0.1:8080/b?page=2");
        assert_eq!(first.resolved_addrs(), second.resolved_addrs());

        // Another port pins another address; raw bodies change the build.
        prepare("http://127.0.0.1:8081/", policy.clone())
            .await
            .expect("loopback prepares");
        assert_eq!(cache.len(), 2);
        prepare("http://127.0.0.1:8080/", policy.clone().with_raw_bodies())
            .await
            .expect("loopback prepares");
        assert_eq!(cache.len(), 3);

        // The policy still decides every request with clients cached.
        for raw in PLUGIN_EGRESS_BLOCKED_TARGETS {
            assert!(
                matches!(
                    prepare(raw, policy.clone()).await,
                    Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. })
                ),
                "{raw} must stay blocked with a warm cache"
            );
        }
        assert_eq!(cache.len(), 3);

        // The cache stays bounded.
        for port in 0..(MAX_CACHED_PINNED_PLUGIN_CLIENTS as u16 + 5) {
            let raw: &'static str =
                Box::leak(format!("http://127.0.0.1:{}/", 9000 + port).into_boxed_str());
            prepare(raw, policy.clone())
                .await
                .expect("loopback prepares");
            assert!(cache.len() <= MAX_CACHED_PINNED_PLUGIN_CLIENTS);
        }
    }

    #[tokio::test]
    async fn a_cached_plugin_client_serves_requests_like_a_fresh_one() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            for _ in 0..2 {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut buffer = vec![0u8; 4096];
                let _ = socket.read(&mut buffer).await.unwrap();
                socket
                    .write_all(
                        b"HTTP/1.1 302 Found\r\nLocation: /elsewhere\r\nConnection: close\r\nContent-Length: 5\r\n\r\nmoved",
                    )
                    .await
                    .unwrap();
            }
        });
        let cache = PinnedPluginHttpClientCache::default();
        let url = format!("http://{addr}/start");
        for _ in 0..2 {
            let target = prepare_plugin_http_target_with_extra_ca_cached(
                &url,
                "",
                "plugin egress",
                &PluginEgressPolicy::default(),
                &cache,
            )
            .await
            .expect("loopback prepares");
            let response = target
                .client()
                .get(target.url().clone())
                .send()
                .await
                .expect("request");
            // Redirects stay unfollowed through a reused client.
            assert_eq!(response.status(), reqwest::StatusCode::FOUND);
            assert_eq!(response.text().await.unwrap(), "moved");
        }
        assert_eq!(cache.len(), 1);
        server.await.unwrap();
    }

    fn validate_plugin_policy_ip(
        policy: &PluginEgressPolicy,
        raw: &str,
        ip: IpAddr,
    ) -> Result<(), OutboundDestinationError> {
        let url = reqwest::Url::parse(raw).expect("test URL should parse");
        let host = url.host_str().expect("test URL should have a host");
        validate_plugin_egress_ip(
            ip,
            host,
            "plugin egress",
            policy.allows_operator_link_local_origin(&url),
        )
    }

    #[test]
    fn operator_configured_origin_allows_link_local_for_any_hostname() {
        for host in [
            "host.containers.internal",
            "host.docker.internal",
            "qbittorrent.lan.example",
            "seedbox-host",
        ] {
            let raw = format!("http://{host}:9091/api");
            let policy = PluginEgressPolicy::for_operator_configured_url(&raw);

            for ip in ["169.254.1.2", "169.254.42.9", "fe80::1"] {
                validate_plugin_policy_ip(&policy, &raw, ip.parse().expect("test IP should parse"))
                    .unwrap_or_else(|error| {
                        panic!(
                            "operator origin {host} resolving to {ip} should be allowed: {error}"
                        )
                    });
            }
        }
    }

    #[test]
    fn operator_configured_origin_requires_exact_origin() {
        let policy = PluginEgressPolicy::for_operator_configured_url(
            "http://HOST.CONTAINERS.INTERNAL.:9091/transmission",
        );
        let link_local: IpAddr = "169.254.1.2".parse().expect("test IP should parse");

        validate_plugin_policy_ip(
            &policy,
            "http://host.containers.internal:9091/other-path",
            link_local,
        )
        .expect("paths on the configured origin should share its authority");

        for raw in [
            "https://host.containers.internal:9091/transmission",
            "http://host.containers.internal:9092/transmission",
            "http://host.docker.internal:9091/transmission",
            "http://169.254.1.2:9091/transmission",
        ] {
            assert_matches!(
                validate_plugin_policy_ip(&policy, raw, link_local),
                Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. }),
                "mismatched origin {raw} must not inherit link-local authority"
            );
        }
    }

    #[test]
    fn operator_configured_origin_never_allows_metadata_endpoints() {
        let raw = "http://host.containers.internal:9091/transmission";
        let policy = PluginEgressPolicy::for_operator_configured_url(raw);

        for ip in [
            "169.254.169.254",
            "100.100.100.200",
            "::ffff:169.254.169.254",
        ] {
            assert_matches!(
                validate_plugin_policy_ip(&policy, raw, ip.parse().expect("test IP should parse")),
                Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. }),
                "metadata endpoint {ip} must remain blocked under operator authority"
            );
        }

        let metadata_host = "http://metadata.google.internal/computeMetadata/v1/";
        assert!(matches!(
            prepare_plugin_blocking_http_target_with_policy(
                metadata_host,
                "",
                "plugin egress",
                &PluginEgressPolicy::for_operator_configured_url(metadata_host),
            ),
            Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. })
        ));
    }

    #[test]
    fn default_plugin_egress_policy_blocks_link_local() {
        let policy = PluginEgressPolicy::default();

        for ip in ["169.254.1.2", "fe80::1"] {
            assert_matches!(
                validate_plugin_policy_ip(
                    &policy,
                    "http://host.containers.internal:9091/transmission",
                    ip.parse().expect("test IP should parse")
                ),
                Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. })
            );
        }
    }

    #[test]
    fn unrelated_operator_origin_does_not_grant_link_local_authority() {
        let policy = PluginEgressPolicy::for_operator_configured_url(
            "http://download-client.example:9091/transmission",
        );

        assert_matches!(
            validate_plugin_policy_ip(
                &policy,
                "http://host.containers.internal:9091/transmission",
                "169.254.1.2".parse().expect("test IP should parse")
            ),
            Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. })
        );
    }

    #[test]
    fn operator_configured_urls_collect_http_origins_and_skip_other_values() {
        let policy = PluginEgressPolicy::for_operator_configured_urls([
            "http://qbittorrent.lan.example:8080",
            " https://prowlarr.lan.example:9696/prowlarr ",
            "admin",
            "not a url",
            "localhost:8080",
            "ftp://files.lan.example",
            "http://qbittorrent.lan.example:8080/duplicate-origin",
        ]);
        let link_local: IpAddr = "169.254.1.2".parse().expect("test IP should parse");

        assert_eq!(policy.operator_origins.len(), 2);
        for raw in [
            "http://qbittorrent.lan.example:8080/api/v2/app/version",
            "https://prowlarr.lan.example:9696/prowlarr/api/v1/search",
        ] {
            validate_plugin_policy_ip(&policy, raw, link_local)
                .unwrap_or_else(|error| panic!("{raw} should carry operator authority: {error}"));
        }
        for raw in [
            "http://files.lan.example/",
            "http://localhost:8080/",
            "http://admin/",
        ] {
            assert_matches!(
                validate_plugin_policy_ip(&policy, raw, link_local),
                Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. }),
                "{raw} must not gain authority from a non-URL configuration value"
            );
        }
    }

    #[tokio::test]
    async fn plugin_http_targets_allow_private_and_local_destinations() {
        for raw in PLUGIN_EGRESS_ALLOWED_TARGETS {
            prepare_plugin_http_target(raw, "plugin egress", &PluginEgressPolicy::default())
                .await
                .unwrap_or_else(|error| {
                    panic!("{raw} should be allowed for self-hosted plugins: {error}")
                });
        }
    }

    #[test]
    fn plugin_blocking_http_targets_allow_private_and_local_destinations() {
        for raw in PLUGIN_EGRESS_ALLOWED_TARGETS {
            prepare_plugin_blocking_http_target(raw, "", "plugin egress").unwrap_or_else(|error| {
                panic!("{raw} should be allowed for self-hosted plugins: {error}")
            });
        }
    }

    #[tokio::test]
    async fn plugin_http_redirect_to_metadata_is_rejected() {
        let (origin_url, _hits) = spawn_http_server(vec![http_response(
            302,
            &[("Location", "http://169.254.169.254/latest/meta-data/")],
            "",
        )])
        .await;

        // The loopback origin is allowed for self-hosted plugins...
        let target = prepare_plugin_http_target(
            &origin_url,
            "plugin egress",
            &PluginEgressPolicy::default(),
        )
        .await
        .expect("loopback origin should be allowed");
        let response = send_reqwest_request(target.client().get(target.url().clone()))
            .await
            .expect("origin request should return a response");
        assert_eq!(response.status(), StatusCode::FOUND);

        // ...but re-validating the redirect hop must reject the metadata target.
        let location = response
            .headers()
            .get(LOCATION)
            .and_then(|value| value.to_str().ok())
            .expect("redirect should carry a Location header");
        let redirect_url = target
            .url()
            .join(location)
            .expect("redirect location should be a valid URL");
        assert!(
            matches!(
                prepare_plugin_http_target_from_url(
                    redirect_url,
                    "plugin egress redirect",
                    &PluginEgressPolicy::default(),
                )
                .await,
                Err(OutboundDestinationError::BlockedLinkLocalOrMetadata { .. })
            ),
            "redirect to cloud metadata must be rejected"
        );
    }

    #[tokio::test]
    async fn destination_override_isolates_children_while_sharing_the_host_limiter() {
        let (url, hits) = spawn_http_server(vec![
            http_response(429, &[("Retry-After", "60")], "rate limited"),
            http_response(200, &[], "ok"),
        ])
        .await;
        let registry = RateLimitRegistry::isolated();
        let client = OutboundHttpClient::new(generic_reqwest_client(), registry.clone());
        let child_a: DestinationKey = "parent:1".into();
        let child_b: DestinationKey = "parent:2".into();

        let first = client
            .send(
                RequestPolicy::no_retry("child-a", "child-a")
                    .with_host_rps_limit("prowlarr", HostRpsProfile::limited(1000.0, 20))
                    .with_destination_cooldown_key(child_a.clone()),
                || client.client().get(&url),
            )
            .await;
        assert_matches!(first, Err(OutboundHttpError::RateLimited(_)));

        let second = client
            .send(
                RequestPolicy::no_retry("child-b", "child-b")
                    .with_host_rps_limit("prowlarr", HostRpsProfile::limited(1000.0, 20))
                    .with_destination_cooldown_key(child_b.clone()),
                || client.client().get(&url),
            )
            .await
            .expect("child B should not inherit child A's cooldown");

        assert_eq!(second.status(), StatusCode::OK);
        assert_eq!(hits.load(Ordering::Relaxed), 2);
        assert!(registry.active_destination_cooldown(&child_a).is_some());
        assert!(registry.active_destination_cooldown(&child_b).is_none());
        assert_eq!(registry.snapshot().host_rps.len(), 1);
    }

    #[tokio::test]
    async fn async_zero_cooldown_budget_returns_without_dispatching() {
        let (url, hits) = spawn_http_server(vec![
            http_response(429, &[("Retry-After", "60")], "rate limited"),
            http_response(200, &[], "must not be dispatched"),
        ])
        .await;
        let client = reqwest_client_builder().build().unwrap();

        let first = send_reqwest_request_with_cooldown_budget(client.get(&url), None)
            .await
            .expect("first request should return the 429 response");
        assert_eq!(first.status(), StatusCode::TOO_MANY_REQUESTS);
        drop(first);

        let error =
            send_reqwest_request_with_cooldown_budget(client.get(&url), Some(Duration::ZERO))
                .await
                .expect_err("active cooldown must exceed a zero wait budget");
        assert_matches!(error, AsyncOutboundHttpError::CooldownBudgetExceeded { .. });
        assert_eq!(hits.load(Ordering::Relaxed), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn blocking_destination_override_keeps_sibling_child_dispatchable() {
        let (url, hits) = spawn_http_server(vec![
            http_response(429, &[("Retry-After", "60")], "rate limited"),
            http_response(200, &[], "ok"),
        ])
        .await;

        let (first_status, blocked_a, second_status) = tokio::task::spawn_blocking(move || {
            let client = blocking_reqwest_client_builder().build().unwrap();
            let child_a: DestinationKey = "managed-indexer:blocking-parent:1".into();
            let child_b: DestinationKey = "managed-indexer:blocking-parent:2".into();

            let first = send_blocking_reqwest_request_with_cooldown_policy(
                client.get(&url),
                None,
                Some(child_a.clone()),
            )
            .unwrap();
            let first_status = first.status();
            drop(first);

            let blocked_a = send_blocking_reqwest_request_with_cooldown_policy(
                client.get(&url),
                Some(Duration::from_millis(1)),
                Some(child_a),
            )
            .unwrap_err();
            let second = send_blocking_reqwest_request_with_cooldown_policy(
                client.get(&url),
                Some(Duration::from_millis(1)),
                Some(child_b),
            )
            .unwrap();
            (first_status, blocked_a, second.status())
        })
        .await
        .unwrap();

        assert_eq!(first_status, StatusCode::TOO_MANY_REQUESTS);
        assert_matches!(
            blocked_a,
            BlockingOutboundHttpError::CooldownBudgetExceeded { .. }
        );
        assert_eq!(second_status, StatusCode::OK);
        assert_eq!(hits.load(Ordering::Relaxed), 2);
    }

    #[tokio::test]
    async fn a_long_retry_after_is_honoured_up_to_a_day() {
        let registry = RateLimitRegistry::isolated();
        let two_hours: DestinationKey = "two-hours.example".into();
        let forever: DestinationKey = "forever.example".into();

        let (recorded, _) = registry
            .record_destination_cooldown(
                &two_hours,
                Duration::from_hours(2),
                RetryAfterSource::Seconds,
            )
            .await;
        assert_eq!(recorded, Duration::from_hours(2));

        let (capped, _) = registry
            .record_destination_cooldown(
                &forever,
                Duration::from_hours(24 * 7),
                RetryAfterSource::HttpDate,
            )
            .await;
        assert_eq!(capped, MAX_DESTINATION_COOLDOWN);
    }

    #[tokio::test]
    async fn a_cooldown_past_the_in_line_budget_fails_fast_instead_of_waiting() {
        let (url, hits) = spawn_http_server(vec![http_response(200, &[], "ok")]).await;
        let registry = RateLimitRegistry::isolated();
        let destination = destination_key_from_url(&reqwest::Url::parse(&url).unwrap())
            .expect("server URL has a destination key");
        let _ = registry
            .record_destination_cooldown(
                &destination,
                Duration::from_hours(2),
                RetryAfterSource::Seconds,
            )
            .await;

        let client = OutboundHttpClient::new(generic_reqwest_client(), registry);
        let policy = RequestPolicy::safe_read("test-server", "budget-bound")
            .with_max_inline_cooldown_wait(Duration::from_millis(50));

        let started_at = std::time::Instant::now();
        let error = client
            .send(policy, || client.client().get(&url))
            .await
            .expect_err("a two-hour cooldown must not be slept through");

        match error {
            OutboundHttpError::RateLimited(rate_limited) => {
                assert_eq!(
                    rate_limited.retry_after_source,
                    RetryAfterSource::ExistingCooldown
                );
                assert!(
                    rate_limited
                        .retry_after
                        .is_some_and(|remaining| remaining > Duration::from_hours(1)),
                    "the caller is told how long is actually left: {rate_limited:?}"
                );
            }
            other => panic!("expected rate limited error, got {other:?}"),
        }
        assert!(started_at.elapsed() < Duration::from_secs(5));
        assert_eq!(hits.load(Ordering::SeqCst), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn the_fallback_cooldown_ladder_escalates_and_resets_on_success() {
        let registry = RateLimitRegistry::isolated_indexers();
        let destination: DestinationKey = "indexer-a.example".into();

        let mut rungs = Vec::new();
        for _ in 0..6 {
            let (delay, _) = registry
                .record_destination_fallback_cooldown(&destination)
                .await;
            rungs.push(delay);
            // Expire the cooldown so the next 429 is a consecutive one rather
            // than a second report of the same event.
            registry
                .state
                .destination_deadlines
                .lock()
                .unwrap()
                .remove(&destination);
        }

        assert_eq!(
            rungs,
            vec![
                Duration::from_mins(1),
                Duration::from_mins(2),
                Duration::from_mins(5),
                Duration::from_mins(10),
                Duration::from_mins(20),
                Duration::from_mins(20),
            ]
        );

        // A request let through right after the wait is not recovery: a
        // sliding-window quota does exactly that before refusing again.
        registry.note_destination_success(&destination);
        let (after_early_success, _) = registry
            .record_destination_fallback_cooldown(&destination)
            .await;
        assert_eq!(after_early_success, Duration::from_mins(20));
        registry
            .state
            .destination_deadlines
            .lock()
            .unwrap()
            .remove(&destination);

        // Answering normally for as long as the wait it served is.
        tokio::time::advance(Duration::from_mins(40)).await;
        registry.note_destination_success(&destination);
        let (after_recovery, _) = registry
            .record_destination_fallback_cooldown(&destination)
            .await;
        assert_eq!(after_recovery, Duration::from_mins(1));
    }

    #[tokio::test(start_paused = true)]
    async fn a_destination_recovers_between_its_cooldown_and_its_proven_rung() {
        let registry = RateLimitRegistry::isolated_indexers();
        let destination: DestinationKey = "indexer-a.example".into();
        assert!(!registry.destination_recovering(&destination));

        let (cooldown, _) = registry
            .record_destination_fallback_cooldown(&destination)
            .await;
        assert_eq!(cooldown, Duration::from_mins(1));
        assert!(
            !registry.destination_recovering(&destination),
            "nothing goes out while the cooldown itself is running"
        );

        tokio::time::advance(cooldown).await;
        assert!(registry.destination_recovering(&destination));
        registry.note_destination_success(&destination);
        assert!(
            registry.destination_recovering(&destination),
            "an early success does not prove the rung"
        );

        tokio::time::advance(cooldown).await;
        assert!(!registry.destination_recovering(&destination));
        registry.note_destination_success(&destination);
        assert!(!registry.destination_recovering(&destination));

        let delay_named_by_server: DestinationKey = "indexer-b.example".into();
        registry
            .record_destination_cooldown(
                &delay_named_by_server,
                Duration::from_secs(30),
                RetryAfterSource::Seconds,
            )
            .await;
        tokio::time::advance(Duration::from_secs(30)).await;
        assert!(
            !registry.destination_recovering(&delay_named_by_server),
            "a server-named delay puts the destination on no ladder rung"
        );
    }

    #[tokio::test]
    async fn only_the_indexer_registry_climbs_the_ladder() {
        let (indexer_delay, _) = RateLimitRegistry::isolated_indexers()
            .record_destination_cooldown(
                &"indexer.example".into(),
                Duration::from_secs(2),
                RetryAfterSource::FallbackBackoff,
            )
            .await;
        assert_eq!(indexer_delay, Duration::from_mins(1));

        let registry = RateLimitRegistry::isolated();
        let destination: DestinationKey = "download-client.example".into();

        for _ in 0..6 {
            let (delay, source) = registry
                .record_destination_cooldown(
                    &destination,
                    Duration::from_secs(2),
                    RetryAfterSource::FallbackBackoff,
                )
                .await;
            assert_eq!(
                delay,
                Duration::from_secs(2),
                "a delay-less 429 waits out the policy backoff, not a ladder rung"
            );
            assert_eq!(source, RetryAfterSource::FallbackBackoff);
            registry
                .state
                .destination_deadlines
                .lock()
                .unwrap()
                .remove(&destination);
        }
    }

    #[tokio::test]
    async fn indexers_smg_and_general_traffic_have_separate_registries() {
        let general = RateLimitRegistry::new();
        let indexers = RateLimitRegistry::indexers();
        assert!(Arc::ptr_eq(&general.state, &RateLimitRegistry::new().state));
        assert!(Arc::ptr_eq(
            &indexers.state,
            &RateLimitRegistry::indexers().state
        ));
        assert!(
            !Arc::ptr_eq(&general.state, &indexers.state),
            "indexers must not share the general registry"
        );
        assert_eq!(
            general.state.fallback_cooldown,
            FallbackCooldown::PolicyBackoff
        );
        assert_eq!(
            indexers.state.fallback_cooldown,
            FallbackCooldown::Escalating
        );

        let smg = smg_outbound_http_client();
        assert!(
            !Arc::ptr_eq(&smg.registry().state, &general.state)
                && !Arc::ptr_eq(&smg.registry().state, &indexers.state),
            "SMG must not share the indexer or general registry"
        );
        assert!(
            Arc::ptr_eq(
                &smg.registry().state,
                &smg_outbound_http_client().registry().state
            ),
            "every SMG caller paces against the same registry"
        );
        assert_eq!(
            smg.registry().state.fallback_cooldown,
            FallbackCooldown::PolicyBackoff
        );
    }

    #[tokio::test]
    async fn a_general_request_rides_out_delay_less_429s_on_its_backoff() {
        let rate_limited = || http_response(429, &[], "rate limited");
        let (url, hits) = spawn_http_server(vec![
            rate_limited(),
            rate_limited(),
            rate_limited(),
            http_response(200, &[], "ok"),
        ])
        .await;
        let client =
            OutboundHttpClient::new(generic_reqwest_client(), RateLimitRegistry::isolated());
        let policy = RequestPolicy::safe_read("general", "delay-less-429")
            .with_max_retries(3)
            .with_backoff(Duration::from_millis(10), Duration::from_millis(40));

        let response = client
            .send(policy, || client.client().get(&url))
            .await
            .expect("a general request retries through delay-less 429s");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(hits.load(Ordering::SeqCst), 4);
        let destination = destination_key_from_url(&reqwest::Url::parse(&url).unwrap())
            .expect("server URL has a destination key");
        assert!(
            client
                .registry()
                .active_destination_cooldown(&destination)
                .is_none_or(|remaining| remaining <= Duration::from_millis(40)),
            "no cooldown outlasts the policy's own backoff"
        );
    }

    #[tokio::test]
    async fn a_rate_limit_that_names_its_delay_does_not_move_the_ladder() {
        let registry = RateLimitRegistry::isolated_indexers();
        let destination: DestinationKey = "indexer-b.example".into();

        for _ in 0..3 {
            let _ = registry
                .record_destination_cooldown(
                    &destination,
                    Duration::from_secs(45),
                    RetryAfterSource::Seconds,
                )
                .await;
            registry
                .state
                .destination_deadlines
                .lock()
                .unwrap()
                .remove(&destination);
        }

        let (fallback, _) = registry
            .record_destination_fallback_cooldown(&destination)
            .await;
        assert_eq!(
            fallback,
            Duration::from_mins(1),
            "the ladder counts rate limits that said nothing, not every 429"
        );
    }

    #[tokio::test]
    async fn a_persisted_fallback_cooldown_resumes_its_ladder_rung() {
        let registry = RateLimitRegistry::isolated_indexers();
        let destination: DestinationKey = "indexer-c.example".into();

        registry.hydrate_destination_cooldowns(vec![PersistedDestinationCooldown {
            destination_key: destination.clone(),
            cooldown_until: Utc::now() + chrono::Duration::seconds(30),
            retry_after: Some(Duration::from_mins(5)),
            source: RetryAfterSource::FallbackBackoff,
            status_code: Some(429),
            message: None,
            reason_code: None,
            observed_at: Utc::now(),
        }]);
        registry
            .state
            .destination_deadlines
            .lock()
            .unwrap()
            .remove(&destination);

        let (next, _) = registry
            .record_destination_fallback_cooldown(&destination)
            .await;
        assert_eq!(
            next,
            Duration::from_mins(10),
            "a restart resumes the ladder above the rung it had already reached"
        );
    }

    #[tokio::test]
    async fn destination_cooldown_records_dirty_persisted_state() {
        let registry = RateLimitRegistry::isolated();
        let destination: DestinationKey = "example.test".into();

        let _ = registry
            .record_destination_cooldown(
                &destination,
                Duration::from_secs(30),
                RetryAfterSource::Seconds,
            )
            .await;

        let dirty = registry.drain_dirty_destination_cooldowns();
        assert_eq!(dirty.len(), 1);
        assert_eq!(dirty[0].destination_key, destination);
        assert_eq!(dirty[0].retry_after, Some(Duration::from_secs(30)));
        assert_eq!(dirty[0].source, RetryAfterSource::Seconds);
        assert!(dirty[0].cooldown_until > Utc::now());
        assert!(registry.drain_dirty_destination_cooldowns().is_empty());

        registry.requeue_dirty_destination_cooldowns(dirty.clone());
        assert_eq!(registry.drain_dirty_destination_cooldowns(), dirty);
    }

    #[tokio::test]
    async fn requeue_dirty_destination_cooldowns_keeps_newer_dirty_state() {
        let registry = RateLimitRegistry::isolated_indexers();
        let destination: DestinationKey = "example.test".into();

        let _ = registry
            .record_destination_cooldown(
                &destination,
                Duration::from_secs(30),
                RetryAfterSource::Seconds,
            )
            .await;
        let older = registry.drain_dirty_destination_cooldowns();

        let _ = registry
            .record_destination_fallback_cooldown(&destination)
            .await;
        registry.requeue_dirty_destination_cooldowns(older);

        let dirty = registry.drain_dirty_destination_cooldowns();
        assert_eq!(dirty.len(), 1);
        assert_eq!(dirty[0].destination_key, destination);
        assert_eq!(
            dirty[0].retry_after,
            Some(RATE_LIMIT_FALLBACK_COOLDOWN_LADDER[0])
        );
        assert_eq!(dirty[0].source, RetryAfterSource::FallbackBackoff);
    }

    #[test]
    fn hydrate_destination_cooldowns_restores_active_deadline_without_dirty_state() {
        let registry = RateLimitRegistry::isolated();
        let destination: DestinationKey = "example.test".into();

        registry.hydrate_destination_cooldowns([PersistedDestinationCooldown {
            destination_key: destination.clone(),
            cooldown_until: Utc::now() + chrono::Duration::seconds(30),
            retry_after: Some(Duration::from_secs(30)),
            source: RetryAfterSource::ExistingCooldown,
            status_code: Some(429),
            message: Some("rate limited".to_string()),
            reason_code: None,
            observed_at: Utc::now(),
        }]);

        assert!(registry.active_destination_cooldown(&destination).is_some());
        assert!(registry.drain_dirty_destination_cooldowns().is_empty());
    }

    /// Reads back one gauge series recorded by `emit`, as (destination, value).
    fn recorded_cooldown_gauges(emit: impl FnOnce()) -> Vec<(String, f64)> {
        let recorder = metrics_util::debugging::DebuggingRecorder::new();
        let snapshotter = recorder.snapshotter();
        metrics::with_local_recorder(&recorder, emit);
        snapshotter
            .snapshot()
            .into_vec()
            .into_iter()
            .filter(|(key, _, _, _)| {
                key.key().name()
                    == "scryer_outbound_http_destination_cooldown_until_timestamp_seconds"
            })
            .map(|(key, _, _, value)| {
                let destination = key
                    .key()
                    .labels()
                    .find(|label| label.key() == "destination")
                    .map_or_default(|label| label.value().to_string());
                let value = match value {
                    metrics_util::debugging::DebugValue::Gauge(value) => value.into_inner(),
                    other => panic!("the cooldown deadline must be a gauge, got {other:?}"),
                };
                (destination, value)
            })
            .collect()
    }

    #[test]
    fn recording_a_destination_cooldown_publishes_its_deadline() {
        let registry = RateLimitRegistry::isolated();
        let destination: DestinationKey = "example.test".into();

        let before = Utc::now();
        let recorded = recorded_cooldown_gauges(|| {
            registry.record_destination_cooldown_blocking(
                &destination,
                Duration::from_mins(2),
                RetryAfterSource::Seconds,
            );
        });

        assert_eq!(recorded.len(), 1, "unexpected series: {recorded:?}");
        assert_eq!(recorded[0].0, "example.test");
        let expected = (before + chrono::Duration::seconds(120)).timestamp() as f64;
        assert!(
            (recorded[0].1 - expected).abs() <= 2.0,
            "expected roughly {expected}, got {}",
            recorded[0].1
        );
    }

    #[test]
    fn hydrating_a_destination_cooldown_publishes_its_deadline() {
        let registry = RateLimitRegistry::isolated();
        let destination: DestinationKey = "example.test".into();
        let cooldown_until = Utc::now() + chrono::Duration::seconds(45);

        let recorded = recorded_cooldown_gauges(|| {
            registry.hydrate_destination_cooldowns([PersistedDestinationCooldown {
                destination_key: destination.clone(),
                cooldown_until,
                retry_after: Some(Duration::from_secs(45)),
                source: RetryAfterSource::ExistingCooldown,
                status_code: Some(429),
                message: Some("rate limited".to_string()),
                reason_code: None,
                observed_at: Utc::now(),
            }]);
        });

        assert_eq!(
            recorded,
            vec![(
                "example.test".to_string(),
                cooldown_until.timestamp() as f64
            )]
        );
    }

    #[tokio::test]
    async fn safe_read_retries_429_and_eventually_succeeds() {
        let (url, hits) = spawn_http_server(vec![
            http_response(429, &[("Retry-After", "bogus")], ""),
            http_response(
                200,
                &[("Content-Type", "application/json")],
                "{\"ok\":true}",
            ),
        ])
        .await;

        let client =
            OutboundHttpClient::new(generic_reqwest_client(), RateLimitRegistry::isolated());
        let policy = RequestPolicy::safe_read("test-server", "retry-test")
            .with_max_retries(1)
            .with_backoff(Duration::from_millis(5), Duration::from_millis(5));

        let response = client
            .send(policy, || client.client().get(&url))
            .await
            .expect("request should succeed");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(hits.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn dispatch_observer_counts_each_retry_attempt() {
        let (url, hits) = spawn_http_server(vec![
            http_response(429, &[("Retry-After", "bogus")], ""),
            http_response(
                200,
                &[("Content-Type", "application/json")],
                "{\"ok\":true}",
            ),
        ])
        .await;
        let client =
            OutboundHttpClient::new(generic_reqwest_client(), RateLimitRegistry::isolated());
        let dispatches = Arc::new(AtomicUsize::new(0));
        let observer_dispatches = Arc::clone(&dispatches);

        let response = client
            .send_with_rate_limit_and_dispatch_observer(
                RequestPolicy::safe_read("test-server", "retry-observer")
                    .with_max_retries(1)
                    .with_backoff(Duration::from_millis(5), Duration::from_millis(5)),
                || client.client().get(&url),
                |_| async {},
                move |_| {
                    observer_dispatches.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                },
            )
            .await
            .expect("request should succeed after one retry");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(hits.load(Ordering::SeqCst), 2);
        assert_eq!(dispatches.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn async_dispatch_observer_is_awaited_and_can_reject_a_retry() {
        let (url, hits) = spawn_http_server(vec![
            http_response(429, &[("Retry-After", "bogus")], ""),
            http_response(200, &[], "must not be requested"),
        ])
        .await;
        let client =
            OutboundHttpClient::new(generic_reqwest_client(), RateLimitRegistry::isolated());
        let dispatches = Arc::new(AtomicUsize::new(0));
        let observer_dispatches = Arc::clone(&dispatches);

        let error = client
            .send_with_rate_limit_and_async_dispatch_observer(
                RequestPolicy::safe_read("test-server", "async-retry-observer")
                    .with_max_retries(1)
                    .with_backoff(Duration::from_millis(5), Duration::from_millis(5)),
                || client.client().get(&url),
                |_| async {},
                move |_| {
                    let dispatch = observer_dispatches.fetch_add(1, Ordering::SeqCst);
                    async move {
                        if dispatch == 0 {
                            Ok(())
                        } else {
                            Err(OutboundHttpError::DispatchRejected)
                        }
                    }
                },
            )
            .await
            .expect_err("the second asynchronous admission should reject the retry");

        assert_matches!(error, OutboundHttpError::DispatchRejected);
        assert_eq!(dispatches.load(Ordering::SeqCst), 2);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn retryable_transport_error_text_matches_transient_disconnects() {
        assert!(retryable_transport_error_text(
            "error sending request for url: client error (SendRequest): connection error: peer closed connection without sending TLS close_notify"
        ));
        assert!(retryable_transport_error_text(
            "connection closed before message completed"
        ));
        assert!(retryable_transport_error_text(
            "io error: unexpected EOF while reading response"
        ));
        assert!(retryable_transport_error_text("os error: broken pipe"));
    }

    #[test]
    fn retryable_transport_error_text_rejects_non_transient_failures() {
        assert!(!retryable_transport_error_text(
            "certificate verify failed: self signed certificate"
        ));
        assert!(!retryable_transport_error_text(
            "invalid url: relative URL without a base"
        ));
        assert!(!retryable_transport_error_text(
            "metadata gateway returned GraphQL validation error"
        ));
    }

    #[tokio::test]
    async fn safe_read_retries_dropped_transport_response() {
        let (url, hits) = spawn_http_server_with_dropped_first_response(http_response(
            200,
            &[("Content-Type", "application/json")],
            "{\"ok\":true}",
        ))
        .await;

        let client =
            OutboundHttpClient::new(generic_reqwest_client(), RateLimitRegistry::isolated());
        let policy = RequestPolicy::safe_read("test-server", "transport-retry-test")
            .with_max_retries(1)
            .with_backoff(Duration::from_millis(5), Duration::from_millis(5));

        let response = client
            .send(policy, || client.client().get(&url))
            .await
            .expect("dropped first response should be retried");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(hits.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn no_retry_returns_rate_limited_error_immediately() {
        let (url, hits) =
            spawn_http_server(vec![http_response(429, &[("Retry-After", "bogus")], "")]).await;

        let client = OutboundHttpClient::new(
            generic_reqwest_client(),
            RateLimitRegistry::isolated_indexers(),
        );
        let policy = RequestPolicy::no_retry("test-server", "no-retry")
            .with_backoff(Duration::from_millis(5), Duration::from_millis(5));

        let error = client
            .send(policy, || client.client().get(&url))
            .await
            .expect_err("request should fail");

        match error {
            OutboundHttpError::RateLimited(rate_limited) => {
                assert_eq!(rate_limited.attempts, 1);
                assert_eq!(
                    rate_limited.retry_after_source,
                    RetryAfterSource::FallbackBackoff
                );
                assert_eq!(
                    rate_limited.retry_after,
                    Some(RATE_LIMIT_FALLBACK_COOLDOWN_LADDER[0]),
                    "a 429 that names no usable delay takes the first ladder rung, not the \
                     transport's own retry backoff"
                );
            }
            other => panic!("expected rate limited error, got {other:?}"),
        }

        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn existing_cooldown_source_wins_when_longer() {
        let registry = RateLimitRegistry::isolated();
        let destination: DestinationKey = "indexer-1".into();

        let _ = registry
            .record_destination_cooldown(
                &destination,
                Duration::from_mins(2),
                RetryAfterSource::Seconds,
            )
            .await;
        let (_, source) = registry
            .record_destination_cooldown(
                &destination,
                Duration::from_secs(5),
                RetryAfterSource::FallbackBackoff,
            )
            .await;

        assert_eq!(source, RetryAfterSource::ExistingCooldown);
    }

    #[test]
    fn host_keys_are_normalized() {
        assert_eq!(HostKey::from("Example.COM.").as_str(), "example.com");
        assert_eq!(HostKey::from("[2001:db8::1]").as_str(), "2001:db8::1");
    }

    #[test]
    fn loopback_destination_keys_include_port() {
        let first = reqwest::Url::parse("http://127.0.0.1:3001/api").unwrap();
        let second = reqwest::Url::parse("http://127.0.0.1:3002/api").unwrap();
        let localhost = reqwest::Url::parse("http://localhost:3001/api").unwrap();

        assert_eq!(
            destination_key_from_url(&first).unwrap().as_str(),
            "127.0.0.1:3001"
        );
        assert_eq!(
            destination_key_from_url(&localhost).unwrap().as_str(),
            "localhost:3001"
        );
        assert_ne!(
            destination_key_from_url(&first),
            destination_key_from_url(&second)
        );
    }

    #[test]
    fn public_destination_keys_remain_host_scoped() {
        let first = reqwest::Url::parse("https://example.com:443/api").unwrap();
        let second = reqwest::Url::parse("https://example.com:8443/api").unwrap();

        assert_eq!(
            destination_key_from_url(&first).unwrap().as_str(),
            "example.com"
        );
        assert_eq!(
            destination_key_from_url(&first),
            destination_key_from_url(&second)
        );
    }

    #[test]
    fn registry_new_returns_shared_state() {
        let first = RateLimitRegistry::new();
        let second = RateLimitRegistry::new();

        assert!(Arc::ptr_eq(&first.state, &second.state));
    }

    #[test]
    fn blocking_send_refuses_destination_cooldown_beyond_budget() {
        let url = reqwest::Url::parse("http://bounded-cooldown-budget.invalid/test").unwrap();
        let destination = destination_key_from_url(&url).unwrap();
        let registry = RateLimitRegistry::new();
        let _ = registry.record_destination_cooldown_blocking(
            &destination,
            Duration::from_mins(2),
            RetryAfterSource::Seconds,
        );

        let client = blocking_reqwest_client_builder().build().unwrap();
        let error = send_blocking_reqwest_request_with_cooldown_budget(
            client.get(url),
            Some(Duration::from_millis(1)),
        )
        .unwrap_err();

        assert_matches!(
            error,
            BlockingOutboundHttpError::CooldownBudgetExceeded { .. }
        );
    }

    #[tokio::test]
    async fn blocked_cooldown_does_not_run_dispatch_observer_or_hit_server() {
        let (url, hits) =
            spawn_http_server(vec![http_response(200, &[], "must not be sent")]).await;
        let destination = DestinationKey::from(format!(
            "cooldown-test-{}",
            bound_url_socket_addr(&url).port()
        ));
        let registry = RateLimitRegistry::new();
        let _ = registry.record_destination_cooldown_blocking(
            &destination,
            Duration::from_mins(2),
            RetryAfterSource::Seconds,
        );
        let dispatches = Arc::new(AtomicUsize::new(0));
        let observer_dispatches = Arc::clone(&dispatches);

        let error = tokio::task::spawn_blocking(move || {
            let client = blocking_reqwest_client_builder().build().unwrap();
            send_blocking_reqwest_request_with_cooldown_policy_and_dispatch_observer(
                &RateLimitRegistry::new(),
                client.get(url),
                Some(Duration::ZERO),
                Some(destination),
                move || {
                    observer_dispatches.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                },
            )
        })
        .await
        .expect("blocking task should complete")
        .expect_err("cooldown should reject before dispatch");

        assert_matches!(
            error,
            BlockingOutboundHttpError::CooldownBudgetExceeded { .. }
        );
        assert_eq!(dispatches.load(Ordering::SeqCst), 0);
        assert_eq!(hits.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn blocking_policy_deadline_preserves_registry_and_destination_override() {
        let (url, hits) =
            spawn_http_server(vec![http_response(200, &[], "must not be sent")]).await;
        let dispatches = Arc::new(AtomicUsize::new(0));
        let observer_dispatches = Arc::clone(&dispatches);
        let error = tokio::time::timeout(
            Duration::from_mins(1),
            tokio::task::spawn_blocking(move || {
                let registry = RateLimitRegistry::isolated_indexers();
                let destination = DestinationKey::from("redirect-deadline-fixture");
                registry.record_destination_cooldown_blocking(
                    &destination,
                    Duration::from_mins(2),
                    RetryAfterSource::Seconds,
                );
                let client = blocking_reqwest_client_builder().build().unwrap();
                send_blocking_reqwest_request_with_cooldown_policy_until_and_dispatch_observer(
                    &registry,
                    client.get(url),
                    Some(Duration::from_mins(2)),
                    Some(destination),
                    std::time::Instant::now() + Duration::from_secs(30),
                    move || {
                        observer_dispatches.fetch_add(1, Ordering::SeqCst);
                        Ok(())
                    },
                )
            }),
        )
        .await
        .expect("cooldown beyond the deadline must refuse without waiting")
        .expect("blocking task should complete")
        .expect_err("deadline must reject before dispatch");
        assert_matches!(error, BlockingOutboundHttpError::DeadlineExceeded);
        assert_eq!(dispatches.load(Ordering::SeqCst), 0);
        assert_eq!(hits.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn invalid_blocking_request_does_not_run_dispatch_observer_or_hit_server() {
        let (url, hits) =
            spawn_http_server(vec![http_response(200, &[], "must not be sent")]).await;
        let dispatches = Arc::new(AtomicUsize::new(0));
        let observer_dispatches = Arc::clone(&dispatches);

        let error = tokio::task::spawn_blocking(move || {
            let client = blocking_reqwest_client_builder().build().unwrap();
            send_blocking_reqwest_request_with_cooldown_policy_and_dispatch_observer(
                &RateLimitRegistry::new(),
                client.get(url).header("invalid\nheader", "value"),
                Some(Duration::ZERO),
                None,
                move || {
                    observer_dispatches.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                },
            )
        })
        .await
        .expect("blocking task should complete")
        .expect_err("invalid request must fail before dispatch");

        assert_matches!(error, BlockingOutboundHttpError::Request(_));
        assert_eq!(dispatches.load(Ordering::SeqCst), 0);
        assert_eq!(hits.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn host_rps_profiles_classify_public_local_and_loopback_hosts() {
        assert_eq!(DEFAULT_HOST_RPS, 20.0);
        let registry = RateLimitRegistry::isolated();

        let public = registry.profile_for_host(&HostKey::from("feed.animetosho.xyz"));
        assert_eq!(public.source, HostRpsProfileSource::UnknownPublicDefault);
        assert_eq!(
            public.profile,
            HostRpsProfile::limited(DEFAULT_HOST_RPS, DEFAULT_HOST_RPS_BURST)
        );

        let private_ip = registry.profile_for_host(&HostKey::from("192.168.1.20"));
        assert_eq!(
            private_ip.source,
            HostRpsProfileSource::LocalOrManagedDefault
        );
        assert_eq!(
            private_ip.profile,
            HostRpsProfile::limited(LOCAL_MANAGED_HOST_RPS, LOCAL_MANAGED_HOST_RPS_BURST)
        );

        let docker_service = registry.profile_for_host(&HostKey::from("prowlarr"));
        assert_eq!(
            docker_service.source,
            HostRpsProfileSource::LocalOrManagedDefault
        );

        let local_domain = registry.profile_for_host(&HostKey::from("indexer.home.arpa"));
        assert_eq!(
            local_domain.source,
            HostRpsProfileSource::LocalOrManagedDefault
        );

        let loopback = registry.profile_for_host(&HostKey::from("127.0.0.1"));
        assert_eq!(loopback.source, HostRpsProfileSource::Loopback);
        assert_eq!(loopback.profile, HostRpsProfile::unthrottled());

        assert_eq!(
            public_host_rps_default(&HostKey::from("gateway.example.com")),
            Some(public.profile)
        );
        for host in ["192.168.1.20", "prowlarr", "indexer.home.arpa", "127.0.0.1"] {
            assert_eq!(
                public_host_rps_default(&HostKey::from(host)),
                None,
                "{host}"
            );
        }
    }

    #[test]
    fn explicit_host_rps_profile_registration_overrides_classification() {
        let registry = RateLimitRegistry::isolated();
        let host = HostKey::from("proxy.example.com");
        let profile = HostRpsProfile::limited(LOCAL_MANAGED_HOST_RPS, LOCAL_MANAGED_HOST_RPS_BURST);

        registry.register_host_profile(
            host.clone(),
            profile,
            HostRpsProfileSource::ExplicitRegistration,
        );

        let assignment = registry.profile_for_host(&host);
        assert_eq!(assignment.profile, profile);
        assert_eq!(
            assignment.source,
            HostRpsProfileSource::ExplicitRegistration
        );
    }

    /// One token per ~17 minutes. The governor bucket runs on the real clock,
    /// so a test that drains a burst and then expects the next acquire to wait
    /// must use a refill interval no scheduler stall can reach.
    fn near_zero_rps_profile(burst: u32) -> HostRpsProfile {
        HostRpsProfile::limited(0.001, burst)
    }

    /// True when the host's default-lane bucket has no token left, without
    /// waiting for one.
    fn host_rps_exhausted(registry: &RateLimitRegistry, host: &HostKey) -> bool {
        registry
            .acquire_host_rps_blocking_until(host, std::time::Instant::now())
            .is_err()
    }

    #[tokio::test]
    async fn host_rps_is_shared_per_host() {
        let registry = RateLimitRegistry::isolated();
        let host: HostKey = "rps.example.test".into();
        registry.register_host_profile(
            host.clone(),
            near_zero_rps_profile(DEFAULT_HOST_RPS_BURST),
            HostRpsProfileSource::ExplicitRegistration,
        );

        for _ in 0..DEFAULT_HOST_RPS_BURST {
            assert_eq!(registry.acquire_host_rps(&host).await, None);
        }
        assert!(host_rps_exhausted(&registry, &host));
    }

    #[tokio::test]
    async fn request_policy_lane_is_independent_from_default_host_capacity() {
        let registry = RateLimitRegistry::isolated();
        let host: HostKey = "import.example.test".into();
        let request_override = HostRpsRequestOverride {
            lane: Arc::from("external_import"),
            profile: HostRpsProfile::limited(200.0, 200),
        };

        assert_eq!(
            registry
                .acquire_host_rps_for_request(&host, Some(&request_override))
                .await,
            None
        );

        for _ in 0..DEFAULT_HOST_RPS_BURST {
            assert_eq!(registry.acquire_host_rps(&host).await, None);
        }

        let snapshot = registry.snapshot();
        assert!(snapshot.host_rps.iter().any(|entry| {
            entry.host_key == host
                && entry.lane.as_ref() == "external_import"
                && entry.profile == HostRpsProfile::limited(200.0, 200)
                && entry.profile_source == HostRpsProfileSource::RequestPolicyOverride
        }));
    }

    #[tokio::test]
    async fn different_hosts_have_independent_governor_buckets() {
        let registry = RateLimitRegistry::isolated();
        let first_host: HostKey = "first.example.test".into();
        let second_host: HostKey = "second.example.test".into();

        for _ in 0..DEFAULT_HOST_RPS_BURST {
            assert_eq!(registry.acquire_host_rps(&first_host).await, None);
        }

        assert_eq!(registry.acquire_host_rps(&second_host).await, None);
    }

    #[tokio::test]
    async fn blocking_and_async_callers_share_governor_capacity() {
        let registry = RateLimitRegistry::isolated();
        let host: HostKey = "shared-blocking.example.test".into();
        registry.register_host_profile(
            host.clone(),
            near_zero_rps_profile(DEFAULT_HOST_RPS_BURST),
            HostRpsProfileSource::ExplicitRegistration,
        );

        for _ in 0..DEFAULT_HOST_RPS_BURST {
            assert_eq!(registry.acquire_host_rps(&host).await, None);
        }

        // The blocking path sees the capacity the async path drained.
        let blocking_registry = registry.clone();
        let blocking_host = host.clone();
        let blocking = tokio::task::spawn_blocking(move || {
            host_rps_exhausted(&blocking_registry, &blocking_host)
        });
        assert!(blocking.await.unwrap());
    }

    #[test]
    fn blocking_host_pacing_refuses_to_outlive_deadline() {
        let registry = RateLimitRegistry::isolated();
        let host: HostKey = "deadline-blocking.example.test".into();
        registry.register_host_profile(
            host.clone(),
            near_zero_rps_profile(1),
            HostRpsProfileSource::ExplicitRegistration,
        );

        assert_eq!(registry.acquire_host_rps_blocking(&host), None);
        // The next token is ~17 minutes out, past the caller's deadline, so the
        // call must refuse instead of sleeping. A pacer that slept would blow
        // straight through the deadline.
        let deadline = std::time::Instant::now() + Duration::from_mins(1);
        assert!(
            registry
                .acquire_host_rps_blocking_until(&host, deadline)
                .is_err()
        );
        assert!(std::time::Instant::now() < deadline);
    }

    #[tokio::test]
    async fn async_host_pacing_is_cancellable_by_caller_deadline() {
        let registry = RateLimitRegistry::isolated();
        let host: HostKey = "deadline-async.example.test".into();
        registry.register_host_profile(
            host.clone(),
            near_zero_rps_profile(1),
            HostRpsProfileSource::ExplicitRegistration,
        );

        assert_eq!(registry.acquire_host_rps(&host).await, None);
        // The paced acquire has to sleep ~17 minutes for its token, so the
        // caller's 25 ms deadline always fires first and drops it.
        assert!(
            tokio::time::timeout(Duration::from_millis(25), registry.acquire_host_rps(&host))
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn loopback_hosts_bypass_default_rps() {
        let registry = RateLimitRegistry::isolated();
        let host: HostKey = "127.0.0.1".into();

        for _ in 0..8 {
            assert_eq!(registry.acquire_host_rps(&host).await, None);
        }
    }

    #[tokio::test]
    async fn snapshot_reports_host_rps_and_destination_cooldowns() {
        let registry = RateLimitRegistry::isolated();
        let host: HostKey = "snapshot.example.test".into();
        let destination: DestinationKey = "snapshot.example.test".into();
        registry.register_host_profile(
            host.clone(),
            near_zero_rps_profile(DEFAULT_HOST_RPS_BURST),
            HostRpsProfileSource::ExplicitRegistration,
        );

        for _ in 0..DEFAULT_HOST_RPS_BURST {
            assert_eq!(registry.acquire_host_rps(&host).await, None);
        }
        let waiting_registry = registry.clone();
        let waiting_host = host.clone();
        let waiting =
            tokio::spawn(async move { waiting_registry.acquire_host_rps(&waiting_host).await });
        let host_is_waiting = |registry: &RateLimitRegistry| {
            registry.snapshot().host_rps.iter().any(|entry| {
                entry.host_key == host
                    && entry.lane.as_ref() == "default"
                    && !entry.available_in.is_zero()
                    && entry.profile_source == HostRpsProfileSource::ExplicitRegistration
            })
        };
        tokio::time::timeout(Duration::from_secs(30), async {
            while !host_is_waiting(&registry) {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the queued acquire should record its host RPS wait");
        let _ = registry
            .record_destination_cooldown(
                &destination,
                Duration::from_mins(2),
                RetryAfterSource::Seconds,
            )
            .await;

        let snapshot = registry.snapshot();

        assert!(
            snapshot
                .destination_cooldowns
                .iter()
                .any(|entry| entry.destination_key == destination && !entry.available_in.is_zero())
        );
        assert!(!waiting.is_finished());
        waiting.abort();
    }

    #[tokio::test]
    async fn outbound_client_paces_redirect_target_host() {
        let (target_bound_url, target_hits) = spawn_http_server(vec![http_response(
            200,
            &[("Content-Type", "text/plain")],
            "ok",
        )])
        .await;
        let target_addr = bound_url_socket_addr(&target_bound_url);
        let (origin_bound_url, origin_hits) = spawn_http_server(vec![http_response(
            302,
            &[("Location", "http://target.test/test")],
            "",
        )])
        .await;
        let origin_addr = bound_url_socket_addr(&origin_bound_url);
        let registry = RateLimitRegistry::isolated();
        let client = reqwest_client_builder()
            .resolve_to_addrs("origin.test", &[origin_addr])
            .resolve_to_addrs("target.test", &[target_addr])
            .build()
            .expect("client should build");
        let outbound = OutboundHttpClient::new(client.clone(), registry.clone());

        let response = outbound
            .send(
                RequestPolicy::safe_read("redirect-test", "redirect-test")
                    .with_trusted_redirects(DEFAULT_TRUSTED_REDIRECT_HOPS),
                || client.get("http://origin.test/test"),
            )
            .await
            .expect("redirected request should succeed");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(origin_hits.load(Ordering::SeqCst), 1);
        assert_eq!(target_hits.load(Ordering::SeqCst), 1);
        let snapshot = registry.snapshot();
        assert!(
            snapshot
                .host_rps
                .iter()
                .any(|entry| entry.host_key == HostKey::from("origin.test"))
        );
        assert!(
            snapshot
                .host_rps
                .iter()
                .any(|entry| entry.host_key == HostKey::from("target.test"))
        );
    }

    #[tokio::test]
    async fn outbound_client_follows_redirects_by_default() {
        let (target_bound_url, target_hits) = spawn_http_server(vec![http_response(
            200,
            &[("Content-Type", "text/plain")],
            "ok",
        )])
        .await;
        let (origin_bound_url, origin_hits) = spawn_http_server(vec![http_response(
            302,
            &[("Location", target_bound_url.as_str())],
            "",
        )])
        .await;
        let registry = RateLimitRegistry::isolated();
        let client = reqwest_client_builder()
            .build()
            .expect("client should build");
        let outbound = OutboundHttpClient::new(client.clone(), registry);

        let response = outbound
            .send(
                RequestPolicy::safe_read("redirect-test", "redirect-test"),
                || client.get(origin_bound_url.clone()),
            )
            .await
            .expect("redirected request should succeed");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(origin_hits.load(Ordering::SeqCst), 1);
        assert_eq!(target_hits.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn rejected_redirect_dispatch_never_reaches_target() {
        let (target_bound_url, target_hits) = spawn_http_server(vec![http_response(
            200,
            &[("Content-Type", "text/plain")],
            "must not be requested",
        )])
        .await;
        let (origin_bound_url, origin_hits) = spawn_http_server(vec![http_response(
            302,
            &[("Location", target_bound_url.as_str())],
            "",
        )])
        .await;
        let client = reqwest_client_builder()
            .build()
            .expect("client should build");
        let outbound = OutboundHttpClient::new(client.clone(), RateLimitRegistry::isolated());
        let dispatches = Arc::new(AtomicUsize::new(0));
        let observer_dispatches = Arc::clone(&dispatches);

        let error = outbound
            .send_with_dispatch_observer(
                RequestPolicy::safe_read("redirect-test", "redirect-observer"),
                || client.get(origin_bound_url.clone()),
                move |_| {
                    let attempt = observer_dispatches.fetch_add(1, Ordering::SeqCst);
                    if attempt == 0 {
                        Ok(())
                    } else {
                        Err(OutboundHttpError::DispatchRejected)
                    }
                },
            )
            .await
            .expect_err("redirect dispatch should be rejected");

        assert_matches!(error, OutboundHttpError::DispatchRejected);
        assert_eq!(dispatches.load(Ordering::SeqCst), 2);
        assert_eq!(origin_hits.load(Ordering::SeqCst), 1);
        assert_eq!(target_hits.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn outbound_client_without_redirects_does_not_follow() {
        let (target_bound_url, target_hits) = spawn_http_server(vec![http_response(
            200,
            &[("Content-Type", "text/plain")],
            "ok",
        )])
        .await;
        let (origin_bound_url, origin_hits) = spawn_http_server(vec![http_response(
            302,
            &[("Location", target_bound_url.as_str())],
            "",
        )])
        .await;
        let registry = RateLimitRegistry::isolated();
        let client = reqwest_client_builder()
            .build()
            .expect("client should build");
        let outbound = OutboundHttpClient::new(client.clone(), registry);

        let response = outbound
            .send(
                RequestPolicy::safe_read("redirect-test", "redirect-test").without_redirects(),
                || client.get(origin_bound_url.clone()),
            )
            .await
            .expect("redirect response should be returned");

        assert_eq!(response.status(), StatusCode::FOUND);
        assert_eq!(origin_hits.load(Ordering::SeqCst), 1);
        assert_eq!(target_hits.load(Ordering::SeqCst), 0);
    }

    /// The fixture servers answer one request per connection and then close it,
    /// so the response says so; otherwise the client pools a connection the
    /// server has already shut down and a later request can land on it.
    fn http_response(status: u16, headers: &[(&str, &str)], body: &str) -> String {
        let mut response = format!(
            "HTTP/1.1 {status} Test\r\nConnection: close\r\nContent-Length: {}\r\n",
            body.len()
        );
        for (name, value) in headers {
            response.push_str(name);
            response.push_str(": ");
            response.push_str(value);
            response.push_str("\r\n");
        }
        response.push_str("\r\n");
        response.push_str(body);
        response
    }

    async fn spawn_http_server(responses: Vec<String>) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener should bind");
        let address = listener.local_addr().expect("listener should have addr");
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_for_task = hits.clone();

        tokio::spawn(async move {
            for response in responses {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                hits_for_task.fetch_add(1, Ordering::SeqCst);
                if read_request(&mut stream).await.is_err() {
                    break;
                }
                if stream.write_all(response.as_bytes()).await.is_err() {
                    break;
                }
                let _ = stream.shutdown().await;
            }
        });

        (format!("http://{address}/test"), hits)
    }

    async fn spawn_http_server_with_dropped_first_response(
        success_response: String,
    ) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener should bind");
        let address = listener.local_addr().expect("listener should have addr");
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_for_task = hits.clone();

        tokio::spawn(async move {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            hits_for_task.fetch_add(1, Ordering::SeqCst);
            let _ = read_request(&mut stream).await;
            let _ = stream.shutdown().await;

            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            hits_for_task.fetch_add(1, Ordering::SeqCst);
            if read_request(&mut stream).await.is_err() {
                return;
            }
            let _ = stream.write_all(success_response.as_bytes()).await;
            let _ = stream.shutdown().await;
        });

        (format!("http://{address}/test"), hits)
    }

    /// A chunked answer carries no length, so only the read itself can stop
    /// it: the same shape a decompressed answer reaches the reader in.
    fn chunked_response(chunks: &[&str]) -> String {
        let mut response = String::from(
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
        );
        for chunk in chunks {
            response.push_str(&format!("{:x}\r\n{chunk}\r\n", chunk.len()));
        }
        response.push_str("0\r\n\r\n");
        response
    }

    #[tokio::test]
    async fn bounded_body_reads_a_body_within_the_limit_whole() {
        let (url, _) = spawn_http_server(vec![
            chunked_response(&["abcd", "efgh"]),
            http_response(200, &[], "abcdefgh"),
        ])
        .await;
        for _ in 0..2 {
            let response = generic_reqwest_client().get(&url).send().await.unwrap();
            let body = read_body_bounded(response, 8).await.expect("fits exactly");
            assert_eq!(body, b"abcdefgh");
        }
    }

    #[test]
    fn a_declared_body_length_reserves_no_more_than_the_first_figure() {
        for (declared, reserved) in [
            (None, 0),
            (Some(0), 0),
            (Some(512), 512),
            (Some(65_536), 65_536),
            (Some(65_537), 65_536),
            (Some(256 * 1024 * 1024), 65_536),
            (Some(u64::MAX), 65_536),
        ] {
            assert_eq!(first_body_reservation(declared), reserved, "{declared:?}");
        }
    }

    #[test]
    fn a_body_grows_toward_its_declared_length_in_bounded_steps() {
        const MIB: usize = 1024 * 1024;
        for (declared, needed, grown) in [
            (Some(64 * MIB as u64), 65_537, Some(131_072)),
            (Some(64 * MIB as u64), MIB, Some(MIB)),
            (Some(64 * MIB as u64), MIB + 1, Some(8 * MIB)),
            (Some(64 * MIB as u64), 8 * MIB + 1, Some(64 * MIB)),
            (Some(100_000), 65_537, Some(100_000)),
            (Some(10), 11, None),
            (None, 65_537, None),
        ] {
            assert_eq!(
                grown_body_capacity(declared, needed),
                grown,
                "{declared:?} {needed}"
            );
        }
    }

    #[tokio::test]
    async fn bounded_body_grows_past_its_first_reservation() {
        let sent: Vec<u8> = (0..=u8::MAX).cycle().take(300_000).collect();
        let url = spawn_raw_http_server(sent.clone()).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        assert_eq!(response.content_length(), Some(300_000));
        let body = read_body_bounded(response, 300_000)
            .await
            .expect("fits exactly");
        assert!(body == sent, "the body arrives whole");
        assert_eq!(body.capacity(), 300_000);
    }

    #[tokio::test]
    async fn bounded_body_refuses_an_unlengthed_body_once_it_passes_the_limit() {
        let (url, _) = spawn_http_server(vec![chunked_response(&["abcd", "efgh", "i"])]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        assert!(response.content_length().is_none());
        let error = read_body_bounded(response, 8)
            .await
            .expect_err("past the limit");
        assert_matches!(error, BoundedBodyError::TooLarge { limit: 8 });
    }

    #[tokio::test]
    async fn bounded_body_refuses_a_declared_length_past_the_limit() {
        let (url, _) = spawn_http_server(vec![http_response(200, &[], "abcdefghi")]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let error = read_body_bounded(response, 8)
            .await
            .expect_err("declared past the limit");
        assert_matches!(error, BoundedBodyError::TooLarge { limit: 8 });
    }

    #[derive(Debug, PartialEq, serde::Deserialize)]
    struct DecodedAnswer {
        value: u32,
    }

    #[derive(Debug, PartialEq, serde::Deserialize)]
    struct BorrowedAnswer<'a> {
        name: &'a str,
    }

    /// Serves one answer whose body is raw bytes, which need not be UTF-8.
    async fn spawn_raw_http_server(body: Vec<u8>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener should bind");
        let address = listener.local_addr().expect("listener should have addr");
        tokio::spawn(async move {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            if read_request(&mut stream).await.is_err() {
                return;
            }
            let head = format!(
                "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes()).await;
            let _ = stream.write_all(&body).await;
            let _ = stream.shutdown().await;
        });
        format!("http://{address}/test")
    }

    #[tokio::test]
    async fn read_json_decodes_a_typed_answer() {
        let (url, _) = spawn_http_server(vec![http_response(200, &[], r#"{"value":7}"#)]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let answer: DecodedAnswer = read_json(response, 64).await.expect("valid answer");
        assert_eq!(answer, DecodedAnswer { value: 7 });
    }

    #[tokio::test]
    async fn read_json_refuses_an_answer_past_the_limit() {
        let (url, _) = spawn_http_server(vec![chunked_response(&[r#"{"value":"#, "7}"])]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let error = read_json::<DecodedAnswer>(response, 8)
            .await
            .expect_err("past the limit");
        assert_matches!(error, BodyDecodeError::TooLarge { limit: 8 });
        assert_eq!(error.json_kind(), None);
    }

    #[tokio::test]
    async fn read_json_reports_the_codec_kind_for_a_wrong_shape() {
        let (url, _) =
            spawn_http_server(vec![http_response(200, &[], r#"{"value":"seven"}"#)]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let error = read_json::<DecodedAnswer>(response, 64)
            .await
            .expect_err("a string is not a number");
        assert_eq!(
            error.json_kind(),
            Some(scryer_codec::json::JsonErrorKind::Data)
        );
    }

    #[tokio::test]
    async fn read_json_reports_the_codec_kind_for_broken_syntax() {
        let (url, _) = spawn_http_server(vec![http_response(200, &[], r#"{"value":nope}"#)]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let error = read_json::<DecodedAnswer>(response, 64)
            .await
            .expect_err("not JSON");
        assert_eq!(
            error.json_kind(),
            Some(scryer_codec::json::JsonErrorKind::Syntax)
        );
    }

    #[tokio::test]
    async fn read_json_decodes_a_large_answer_off_the_runtime() {
        let padding = " ".repeat(INLINE_BODY_DECODE_MAX_BYTES + 1);
        let body = format!(r#"{{"value":9}}{padding}"#);
        let (url, _) = spawn_http_server(vec![http_response(200, &[], &body)]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let answer: DecodedAnswer = read_json(response, body.len())
            .await
            .expect("large valid answer");
        assert_eq!(answer, DecodedAnswer { value: 9 });
    }

    #[tokio::test]
    async fn read_text_refuses_invalid_utf8() {
        let url = spawn_raw_http_server(vec![b'o', b'k', 0xff, 0xfe]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let error = read_text(response, 64).await.expect_err("not UTF-8");
        assert_matches!(error, BodyDecodeError::InvalidUtf8);
    }

    #[tokio::test]
    async fn read_text_returns_valid_utf8_whole() {
        let (url, _) = spawn_http_server(vec![http_response(200, &[], "<a>é</a>")]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        assert_eq!(read_text(response, 64).await.expect("UTF-8"), "<a>é</a>");
    }

    #[tokio::test]
    async fn read_body_with_lets_the_decoded_value_borrow_the_body() {
        let (url, _) =
            spawn_http_server(vec![http_response(200, &[], r#"{"name":"borrowed"}"#)]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let name = read_body_with(response, 64, |body| {
            decode_json::<BorrowedAnswer<'_>>(body).map(|answer| answer.name.len())
        })
        .await
        .expect("read within the limit")
        .expect("decodes borrowing the body");
        assert_eq!(name, "borrowed".len());
    }

    #[tokio::test]
    async fn read_body_with_refuses_a_body_past_the_limit() {
        let (url, _) = spawn_http_server(vec![http_response(200, &[], "abcdefghi")]).await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let error = read_body_with(response, 8, |body| body.len())
            .await
            .expect_err("declared past the limit");
        assert_matches!(error, BodyDecodeError::TooLarge { limit: 8 });
    }

    #[tokio::test]
    async fn body_prefix_keeps_the_start_and_marks_the_rest_truncated() {
        let (url, _) = spawn_http_server(vec![
            chunked_response(&["abcd", "efgh"]),
            http_response(200, &[], "abc"),
        ])
        .await;
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let prefix = read_body_prefix(response, 6).await.expect("prefix");
        assert_eq!(
            prefix,
            BodyPrefix {
                bytes: b"abcdef".to_vec(),
                truncated: true
            }
        );
        let response = generic_reqwest_client().get(&url).send().await.unwrap();
        let prefix = read_body_prefix(response, 6).await.expect("prefix");
        assert_eq!(
            prefix,
            BodyPrefix {
                bytes: b"abc".to_vec(),
                truncated: false
            }
        );
    }

    fn bound_url_socket_addr(url: &str) -> SocketAddr {
        let url = reqwest::Url::parse(url).expect("bound URL should parse");
        SocketAddr::new(
            url.host_str()
                .expect("bound URL should include host")
                .parse()
                .expect("bound URL host should parse"),
            url.port().expect("bound URL should include port"),
        )
    }

    async fn read_request(stream: &mut tokio::net::TcpStream) -> io::Result<()> {
        let mut buffer = vec![0u8; 4096];
        let mut received = Vec::new();
        loop {
            let read = stream.read(&mut buffer).await?;
            if read == 0 {
                break;
            }
            received.extend_from_slice(&buffer[..read]);
            if received
                .array_windows::<4>()
                .any(|window| window == b"\r\n\r\n")
            {
                break;
            }
        }
        Ok(())
    }
}

/// What the last 429 of a request said, for a Prowlarr child indexer. Any 429
/// counts: one that is not the "disabled" refusal drops an earlier reason, so
/// a query or grab limit is never lifted with it.
#[derive(Debug, Default)]
pub struct ProwlarrRefusal(Mutex<Option<DestinationCooldownReason>>);

impl ProwlarrRefusal {
    /// Far above the size of Prowlarr's error answers.
    const BODY_LIMIT: usize = 64 * 1024;
    /// A body that stalls must not keep the wait from being recorded.
    const BODY_WAIT: Duration = Duration::from_secs(2);

    /// Reads a 429's body, within a limit, and notes what it said.
    pub async fn read(&self, response: Response) {
        let body = tokio::time::timeout(
            Self::BODY_WAIT,
            read_body_bounded(response, Self::BODY_LIMIT),
        )
        .await;
        // Prowlarr answers in UTF-8 JSON; a body that is not UTF-8 says no
        // known reason.
        self.note(
            body.ok()
                .and_then(Result::ok)
                .and_then(|body| prowlarr_refusal_reason(scryer_codec::text::utf8(&body).ok()?)),
        );
    }

    /// Notes the reason of a 429 whose body the caller already read.
    pub fn note(&self, reason: Option<DestinationCooldownReason>) {
        *self.0.lock().expect("Prowlarr refusal lock poisoned") = reason;
    }

    /// What the last noted 429 said.
    pub fn reason(&self) -> Option<DestinationCooldownReason> {
        *self.0.lock().expect("Prowlarr refusal lock poisoned")
    }
}

#[cfg(test)]
mod destination_cooldown_reason_tests {
    use super::*;

    const HOUR: Duration = Duration::from_secs(3600);
    const DISABLED: Option<DestinationCooldownReason> =
        Some(DestinationCooldownReason::ProwlarrDisabled);

    async fn refuse(
        registry: &RateLimitRegistry,
        destination: &DestinationKey,
        wait: Duration,
        reason: Option<DestinationCooldownReason>,
    ) {
        registry
            .record_destination_refusal(destination, wait, RetryAfterSource::Seconds, reason)
            .await;
    }

    #[tokio::test]
    async fn a_disabled_refusal_does_not_label_a_limit_still_running() {
        let registry = RateLimitRegistry::isolated();
        let destination = DestinationKey::from("reason:longer-limit");

        refuse(&registry, &destination, HOUR, None).await;
        refuse(&registry, &destination, Duration::from_secs(60), DISABLED).await;

        assert_eq!(registry.destination_cooldown_reason(&destination), None);
    }

    #[tokio::test]
    async fn a_longer_plain_wait_drops_the_refusal_reason() {
        let registry = RateLimitRegistry::isolated();
        let destination = DestinationKey::from("reason:plain-backoff");
        refuse(&registry, &destination, Duration::from_secs(60), DISABLED).await;

        // A shorter plain wait runs inside the refusal's and changes nothing.
        registry
            .record_destination_cooldown(
                &destination,
                Duration::from_secs(30),
                RetryAfterSource::Seconds,
            )
            .await;
        assert!(registry.destination_cooldown_reason(&destination).is_some());

        // A plain wait that outlasts the refusal's is an ordinary backoff,
        // which the recovery check must not lift.
        registry
            .record_destination_cooldown(&destination, HOUR, RetryAfterSource::Seconds)
            .await;
        assert_eq!(registry.destination_cooldown_reason(&destination), None);
        assert!(
            registry
                .destinations_with_cooldown_reason(DestinationCooldownReason::ProwlarrDisabled)
                .is_empty()
        );
        assert!(registry.active_destination_cooldown(&destination).is_some());
    }

    #[tokio::test]
    async fn a_limit_drops_the_reason_and_a_lift_skips_newer_refusals() {
        let registry = RateLimitRegistry::isolated();
        let destination = DestinationKey::from("reason:limit");
        refuse(&registry, &destination, HOUR, DISABLED).await;
        let (_, judged) = registry
            .destination_cooldown_reason(&destination)
            .expect("the refusal is kept");

        // Refused again, for less time, while the first answer was being judged.
        refuse(&registry, &destination, Duration::from_secs(60), DISABLED).await;
        assert!(!registry.clear_destination_cooldown_if_observed(&destination, judged));
        assert!(registry.destination_cooldown_reason(&destination).is_some());

        refuse(&registry, &destination, Duration::from_secs(60), None).await;
        assert_eq!(registry.destination_cooldown_reason(&destination), None);
        assert!(registry.active_destination_cooldown(&destination).is_some());
    }

    #[tokio::test]
    async fn a_reason_survives_a_repeat_report_and_goes_when_the_cooldown_is_lifted() {
        let registry = RateLimitRegistry::isolated();
        let destination = DestinationKey::from("reason:1");
        let hour = Duration::from_secs(3600);

        let reason = Some(DestinationCooldownReason::ProwlarrDisabled);
        let kept = |registry: &RateLimitRegistry| {
            registry
                .destination_cooldown_reason(&destination)
                .map(|(reason, _)| reason)
        };

        registry.annotate_destination_cooldown(&destination, 429, reason);
        assert_eq!(kept(&registry), None);

        registry
            .record_destination_cooldown(&destination, hour, RetryAfterSource::Seconds)
            .await;
        registry.annotate_destination_cooldown(&destination, 429, reason);
        // The same refusal reported again without words, ending a little later.
        registry
            .record_destination_cooldown(
                &destination,
                hour + Duration::from_secs(1),
                RetryAfterSource::Seconds,
            )
            .await;

        let persisted = registry.drain_dirty_destination_cooldowns();
        assert_eq!(persisted.len(), 1);
        assert_eq!(persisted[0].status_code, Some(429));
        assert_eq!(
            persisted[0].reason_code.as_deref(),
            Some("INDEXER_PROWLARR_DISABLED")
        );

        registry.clear_destination_cooldown(&destination);
        assert_eq!(registry.active_destination_cooldown(&destination), None);
        assert_eq!(kept(&registry), None);
        assert!(registry.drain_dirty_destination_cooldowns().is_empty());
    }

    #[test]
    fn the_stored_code_is_unchanged_and_an_unknown_one_is_no_reason() {
        let reason = DestinationCooldownReason::ProwlarrDisabled;
        assert_eq!(reason.code(), "INDEXER_PROWLARR_DISABLED");
        assert_eq!(
            DestinationCooldownReason::parse(reason.code()),
            Some(reason)
        );
        assert_eq!(DestinationCooldownReason::parse("INDEXER_OTHER"), None);
    }

    #[test]
    fn only_a_disabled_indexer_refusal_gets_a_reason() {
        assert_eq!(
            prowlarr_refusal_reason("Indexer is disabled till 1/1/2099 due to recent failures."),
            Some(DestinationCooldownReason::ProwlarrDisabled)
        );
        for other in [
            "User configurable Indexer Query Limit of 10 in last 24 hour(s) reached.",
            "User configurable Indexer Grab Limit of 10 in last 24 hour(s) reached.",
            "Indexer is disabled",
        ] {
            assert_eq!(prowlarr_refusal_reason(other), None, "{other}");
        }
    }
}
