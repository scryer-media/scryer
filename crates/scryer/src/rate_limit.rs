use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::BuildHasher;
use std::net::IpAddr;
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use governor::clock::Clock;
use governor::{DefaultKeyedRateLimiter, Quota};
use graphql_turbo::{
    BatchRequest, BatchResponse, Error, ErrorExtensionValues, ErrorExtensions, Response,
    ServerError, Value,
    parser::{
        parse_query,
        types::{ExecutableDocument, Field, OperationType, Selection, SelectionSet},
    },
};
use scryer_application::rate_limit_proxy_policy::{
    IpMatcher, TrustedProxyPolicy, TrustedProxyRuntime,
};
use scryer_interface::{GRAPHQL_RECURSIVE_DEPTH_LIMIT, GraphqlErrorCode, LoginAttemptPrincipal};

/// Top-level selections one operation may reach by spreading a fragment again.
/// The first visit of each selection is bounded by the document's own length,
/// so an operation listing many fields, as a bulk edit does, is read whole.
const GRAPHQL_REPEATED_SELECTION_BUDGET: usize = 1_024;
const AUTHENTICATION_BUCKET_CLEANUP_INTERVAL: usize = 256;

#[derive(Clone)]
pub(crate) struct ScryerRateLimiter {
    inner: Arc<RateLimitBuckets>,
}

/// Back-channel logout calls one address may make a minute. A provider
/// sends one per ended session, all from its own address, so a mass
/// sign-out is a burst; the bucket is its own so it never starves sign-in.
const OIDC_LOGOUT_REQUESTS_PER_MINUTE: u32 = 600;

/// Transcode worker pairings one address may start in
/// [`PAIRING_START_WINDOW`]: fewer than the places there are, so that one
/// address cannot take them all.
const PAIRING_STARTS: u32 = 6;
const PAIRING_START_WINDOW: Duration = Duration::from_mins(5);

struct RateLimitBuckets {
    bypass: Vec<IpMatcher>,
    trusted_proxies: TrustedProxyRuntime,
    login: Bucket,
    auth_start: Bucket,
    auth_peer: Bucket,
    authentication_checks: AtomicUsize,
    principal_failures: PrincipalFailureBucket,
    search: Bucket,
    mutation: Bucket,
    api: Bucket,
    authless_client: Bucket,
    oauth: Bucket,
    oidc_logout: Bucket,
    pairing_start: Bucket,
}

struct Bucket {
    limiter: DefaultKeyedRateLimiter<String>,
}

struct PrincipalFailureBucket {
    requests: usize,
    window: Duration,
    max_tracked: usize,
    primary_hasher: std::collections::hash_map::RandomState,
    secondary_hasher: std::collections::hash_map::RandomState,
    failures: Mutex<PrincipalFailureState>,
}

struct PrincipalFailureState {
    entries: HashMap<[u8; 16], PrincipalFailureEntry>,
    last_used: u64,
}

struct PrincipalFailureEntry {
    failures: VecDeque<Instant>,
    last_used: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GraphqlRateLimitClass {
    Login,
    AuthStart,
    Search,
    Mutation,
    Api,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HttpRateLimitClass {
    Api,
    AuthlessClient,
    OAuth,
    /// The provider's back-channel logout calls, which arrive in bursts
    /// from its one address.
    OidcLogout,
    /// A transcode worker that asks to pair. The later calls of a pairing
    /// are metered as [`Self::Api`].
    PairingStart,
}

#[derive(Clone, Debug)]
pub(crate) struct RateLimitKey {
    value: String,
    peer_value: String,
    /// Securely resolved client address eligible for an operator-configured
    /// bypass. `None` means provenance was malformed or incomplete and the
    /// request must remain metered.
    bypass_ip: Option<IpAddr>,
}

impl RateLimitKey {
    #[cfg(test)]
    pub(crate) fn new(client_ip: IpAddr, user_id: Option<&str>) -> Self {
        Self::for_client_and_peer(client_ip, client_ip, user_id)
    }

    pub(crate) fn for_client_and_peer(
        client_ip: IpAddr,
        peer_ip: IpAddr,
        user_id: Option<&str>,
    ) -> Self {
        let client_ip = client_ip.to_canonical();
        let peer_ip = peer_ip.to_canonical();
        let value = match user_id {
            Some(user_id) => format!("user:{user_id}:ip:{client_ip}"),
            None => format!("ip:{client_ip}"),
        };
        let peer_value = match user_id {
            Some(user_id) => format!("user:{user_id}:peer:{peer_ip}"),
            None => format!("peer:{peer_ip}"),
        };
        Self {
            value,
            peer_value,
            bypass_ip: Some(client_ip),
        }
    }

    pub(crate) fn with_bypass_ip(mut self, bypass_ip: Option<IpAddr>) -> Self {
        self.bypass_ip = bypass_ip.map(|ip| ip.to_canonical());
        self
    }
}

#[derive(Clone, Debug)]
pub(crate) struct RateLimitDecision {
    pub(crate) message: String,
    pub(crate) retry_after: Option<Duration>,
}

impl ScryerRateLimiter {
    pub(crate) fn from_env(trusted_proxies: TrustedProxyRuntime) -> Self {
        Self {
            inner: Arc::new(RateLimitBuckets {
                bypass: parse_ip_matchers(
                    std::env::var("SCRYER_RATE_LIMIT_BYPASS_IPS")
                        .unwrap_or_default()
                        .as_str(),
                ),
                trusted_proxies,
                login: Bucket::from_env(
                    "SCRYER_LOGIN_RATE_LIMIT_ATTEMPTS",
                    "SCRYER_LOGIN_RATE_LIMIT_WINDOW_SECS",
                    5,
                    60,
                ),
                auth_start: Bucket::from_env(
                    "SCRYER_AUTH_START_RATE_LIMIT_REQUESTS",
                    "SCRYER_AUTH_START_RATE_LIMIT_WINDOW_SECS",
                    30,
                    60,
                ),
                auth_peer: Bucket::from_env(
                    "SCRYER_AUTH_PEER_RATE_LIMIT_REQUESTS",
                    "SCRYER_AUTH_PEER_RATE_LIMIT_WINDOW_SECS",
                    60,
                    60,
                ),
                authentication_checks: AtomicUsize::new(0),
                principal_failures: PrincipalFailureBucket::from_env(
                    "SCRYER_LOGIN_PRINCIPAL_FAILURES",
                    "SCRYER_LOGIN_PRINCIPAL_FAILURE_WINDOW_SECS",
                    20,
                    300,
                ),
                // Expensive searches reach SMG and other upstream services, so
                // this bucket stays tight to protect them.
                search: Bucket::from_env(
                    "SCRYER_SEARCH_RATE_LIMIT_REQUESTS",
                    "SCRYER_SEARCH_RATE_LIMIT_WINDOW_SECS",
                    30,
                    60,
                ),
                // These meter ordinary signed-in use, where a single page can
                // issue dozens of requests, so only abuse should reach them.
                mutation: Bucket::from_env(
                    "SCRYER_MUTATION_RATE_LIMIT_REQUESTS",
                    "SCRYER_MUTATION_RATE_LIMIT_WINDOW_SECS",
                    3_000,
                    60,
                ),
                api: Bucket::from_env(
                    "SCRYER_API_RATE_LIMIT_REQUESTS",
                    "SCRYER_API_RATE_LIMIT_WINDOW_SECS",
                    3_000,
                    60,
                ),
                authless_client: Bucket::from_env(
                    "SCRYER_AUTHLESS_CLIENT_RATE_LIMIT_REQUESTS",
                    "SCRYER_AUTHLESS_CLIENT_RATE_LIMIT_WINDOW_SECS",
                    120,
                    60,
                ),
                oauth: Bucket::from_env(
                    "SCRYER_OAUTH_RATE_LIMIT_REQUESTS",
                    "SCRYER_OAUTH_RATE_LIMIT_WINDOW_SECS",
                    30,
                    60,
                ),
                oidc_logout: Bucket::fixed(
                    OIDC_LOGOUT_REQUESTS_PER_MINUTE,
                    Duration::from_secs(60),
                ),
                pairing_start: Bucket::fixed(PAIRING_STARTS, PAIRING_START_WINDOW),
            }),
        }
    }

    #[cfg(test)]
    pub(crate) fn for_authentication_test(
        login_requests: u32,
        auth_start_requests: u32,
        auth_peer_requests: u32,
        principal_failures: usize,
    ) -> Self {
        Self {
            inner: Arc::new(RateLimitBuckets {
                bypass: Vec::new(),
                trusted_proxies: TrustedProxyRuntime::default(),
                login: Bucket::for_test(login_requests),
                auth_start: Bucket::for_test(auth_start_requests),
                auth_peer: Bucket::for_test(auth_peer_requests),
                authentication_checks: AtomicUsize::new(0),
                principal_failures: PrincipalFailureBucket::for_test(principal_failures),
                search: Bucket::for_test(1_000),
                mutation: Bucket::for_test(1_000),
                api: Bucket::for_test(1_000),
                authless_client: Bucket::for_test(1_000),
                oauth: Bucket::for_test(1_000),
                oidc_logout: Bucket::for_test(1_000),
                pairing_start: Bucket::fixed(PAIRING_STARTS, PAIRING_START_WINDOW),
            }),
        }
    }

    /// A limiter whose per-user API bucket admits `api` requests an hour,
    /// with every other bucket generous.
    #[cfg(test)]
    pub(crate) fn for_api_test(api: u32) -> Self {
        let mut limiter = Self::for_authentication_test(1_000, 1_000, 1_000, 1_000);
        let buckets = Arc::get_mut(&mut limiter.inner).expect("fresh limiter is unshared");
        buckets.api = Bucket::for_test(api);
        limiter
    }

    /// A limiter whose search, mutation and API buckets admit the given
    /// requests an hour, with the authentication buckets generous.
    #[cfg(test)]
    pub(crate) fn for_class_test(search: u32, mutation: u32, api: u32) -> Self {
        let mut limiter = Self::for_api_test(api);
        let buckets = Arc::get_mut(&mut limiter.inner).expect("fresh limiter is unshared");
        buckets.search = Bucket::for_test(search);
        buckets.mutation = Bucket::for_test(mutation);
        limiter
    }

    #[cfg(test)]
    pub(crate) fn for_network_test(trusted_proxy_specs: &[&str], bypass_specs: &[&str]) -> Self {
        let mut limiter = Self::for_authentication_test(1, 1, 1, 10);
        let buckets = Arc::get_mut(&mut limiter.inner).expect("fresh limiter is unshared");
        buckets.bypass = bypass_specs
            .iter()
            .map(|spec| parse_ip_matcher(spec).expect("valid bypass spec"))
            .collect();
        buckets.trusted_proxies = TrustedProxyRuntime::new(
            TrustedProxyPolicy::new(
                trusted_proxy_specs
                    .iter()
                    .map(|spec| spec.to_string())
                    .collect(),
                None,
            )
            .expect("valid trusted proxy specs"),
        );
        limiter
    }

    pub(crate) fn trusted_proxy_snapshot(&self) -> Arc<TrustedProxyPolicy> {
        self.inner.trusted_proxies.snapshot()
    }

    #[cfg(test)]
    pub(crate) fn is_trusted_proxy(&self, ip: IpAddr) -> bool {
        self.trusted_proxy_snapshot().matches(ip)
    }

    pub(crate) fn check_graphql(
        &self,
        class: GraphqlRateLimitClass,
        key: &RateLimitKey,
    ) -> Result<(), RateLimitDecision> {
        self.check_graphql_cells(class, 1, key)
    }

    /// Charges `cells` from the bucket of `class`. Only the search class is
    /// ever charged more than one cell; see [`graphql_search_cost`].
    pub(crate) fn check_graphql_cells(
        &self,
        class: GraphqlRateLimitClass,
        cells: u32,
        key: &RateLimitKey,
    ) -> Result<(), RateLimitDecision> {
        if self.is_bypassed(key) {
            return Ok(());
        }

        let authentication_check = matches!(
            class,
            GraphqlRateLimitClass::Login | GraphqlRateLimitClass::AuthStart
        );
        if authentication_check {
            self.maybe_cleanup_authentication_buckets();
            self.inner.auth_peer.check(&key.peer_value, class)?;
        }
        let bucket = match class {
            GraphqlRateLimitClass::Login => &self.inner.login,
            GraphqlRateLimitClass::AuthStart => &self.inner.auth_start,
            GraphqlRateLimitClass::Search => &self.inner.search,
            GraphqlRateLimitClass::Mutation => &self.inner.mutation,
            GraphqlRateLimitClass::Api => &self.inner.api,
        };
        bucket.check_cells(&key.value, class, cells)?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn record_failed_login(&self, key: &RateLimitKey) -> Result<(), RateLimitDecision> {
        self.check_graphql(GraphqlRateLimitClass::Login, key)
    }

    pub(crate) fn check_login_principal(
        &self,
        key: &RateLimitKey,
        principal: &LoginAttemptPrincipal,
    ) -> Result<(), RateLimitDecision> {
        if self.is_bypassed(key) {
            return Ok(());
        }
        self.inner.principal_failures.check(principal)
    }

    pub(crate) fn record_login_principal_failure(
        &self,
        key: &RateLimitKey,
        principal: &LoginAttemptPrincipal,
    ) {
        if !self.is_bypassed(key) {
            self.inner.principal_failures.record(principal);
        }
    }

    pub(crate) fn clear_login_principal_failures(&self, principal: &LoginAttemptPrincipal) {
        self.inner.principal_failures.clear(principal);
    }

    fn maybe_cleanup_authentication_buckets(&self) {
        let checks = self
            .inner
            .authentication_checks
            .fetch_add(1, Ordering::Relaxed)
            + 1;
        if checks.is_multiple_of(AUTHENTICATION_BUCKET_CLEANUP_INTERVAL) {
            self.inner.login.retain_recent();
            self.inner.auth_start.retain_recent();
            self.inner.auth_peer.retain_recent();
        }
    }

    pub(crate) fn check_http(
        &self,
        class: HttpRateLimitClass,
        key: &RateLimitKey,
    ) -> Result<(), RateLimitDecision> {
        if self.is_bypassed(key) {
            return Ok(());
        }
        let bucket = match class {
            HttpRateLimitClass::Api => &self.inner.api,
            HttpRateLimitClass::AuthlessClient => &self.inner.authless_client,
            HttpRateLimitClass::OAuth => &self.inner.oauth,
            HttpRateLimitClass::OidcLogout => &self.inner.oidc_logout,
            HttpRateLimitClass::PairingStart => &self.inner.pairing_start,
        };
        bucket.check(&key.value, class)
    }

    fn is_bypassed(&self, key: &RateLimitKey) -> bool {
        // Only operator-approved addresses bypass rate limiting; local
        // clients are metered like any other unless explicitly listed in
        // SCRYER_RATE_LIMIT_BYPASS_IPS.
        key.bypass_ip.is_some_and(|candidate| {
            self.inner
                .bypass
                .iter()
                .any(|matcher| matcher.matches(candidate))
        })
    }
}

impl Bucket {
    fn fixed(requests: u32, window: Duration) -> Self {
        Self {
            limiter: DefaultKeyedRateLimiter::keyed(quota_for_window(requests.max(1), window)),
        }
    }

    #[cfg(test)]
    fn for_test(requests: u32) -> Self {
        Self {
            limiter: DefaultKeyedRateLimiter::keyed(quota_for_window(
                requests.max(1),
                Duration::from_hours(1),
            )),
        }
    }

    fn from_env(
        requests_env: &str,
        window_env: &str,
        default_requests: u32,
        default_window: u64,
    ) -> Self {
        let requests = read_env_u32(requests_env)
            .unwrap_or(default_requests)
            .max(1);
        let window_secs = read_env_u64(window_env).unwrap_or(default_window).max(1);
        let quota = quota_for_window(requests, Duration::from_secs(window_secs));
        Self {
            limiter: DefaultKeyedRateLimiter::keyed(quota),
        }
    }

    fn check(
        &self,
        key: &str,
        class: impl Into<RateLimitMessageClass>,
    ) -> Result<(), RateLimitDecision> {
        let key = key.to_string();
        let class = class.into();
        self.limiter.check_key(&key).map_err(|blocked| {
            let retry_after = blocked.wait_time_from(self.limiter.clock().now());
            RateLimitDecision {
                message: rate_limited_message(class),
                retry_after: Some(retry_after),
            }
        })
    }

    /// Charges `cells` at once, or nothing when the bucket cannot cover them
    /// yet. A cost above the bucket's whole burst charges the full burst, so
    /// such an operation waits for a full bucket instead of never fitting.
    fn check_cells(
        &self,
        key: &str,
        class: impl Into<RateLimitMessageClass>,
        cells: u32,
    ) -> Result<(), RateLimitDecision> {
        let Some(cells) = NonZeroU32::new(cells).filter(|cells| cells.get() > 1) else {
            return self.check(key, class);
        };
        let key = key.to_string();
        let class = class.into();
        let outcome = match self.limiter.check_key_n(&key, cells) {
            Ok(outcome) => outcome,
            Err(governor::InsufficientCapacity(capacity)) => {
                let capacity = NonZeroU32::new(capacity).unwrap_or(NonZeroU32::MIN);
                self.limiter
                    .check_key_n(&key, capacity)
                    .unwrap_or_else(|_| self.limiter.check_key(&key))
            }
        };
        outcome.map_err(|blocked| {
            let retry_after = blocked.wait_time_from(self.limiter.clock().now());
            RateLimitDecision {
                message: rate_limited_message(class),
                retry_after: Some(retry_after),
            }
        })
    }

    fn retain_recent(&self) {
        self.limiter.retain_recent();
    }
}

impl PrincipalFailureBucket {
    #[cfg(test)]
    fn for_test(requests: usize) -> Self {
        Self {
            requests: requests.max(1),
            window: Duration::from_hours(1),
            max_tracked: 128,
            primary_hasher: std::collections::hash_map::RandomState::new(),
            secondary_hasher: std::collections::hash_map::RandomState::new(),
            failures: Mutex::new(PrincipalFailureState {
                entries: HashMap::new(),
                last_used: 0,
            }),
        }
    }

    fn from_env(
        requests_env: &str,
        window_env: &str,
        default_requests: u32,
        default_window: u64,
    ) -> Self {
        Self {
            requests: read_env_u32(requests_env)
                .unwrap_or(default_requests)
                .max(1) as usize,
            window: Duration::from_secs(read_env_u64(window_env).unwrap_or(default_window).max(1)),
            max_tracked: read_env_u32("SCRYER_LOGIN_PRINCIPAL_MAX_TRACKED")
                .unwrap_or(4_096)
                .max(1) as usize,
            primary_hasher: std::collections::hash_map::RandomState::new(),
            secondary_hasher: std::collections::hash_map::RandomState::new(),
            failures: Mutex::new(PrincipalFailureState {
                entries: HashMap::new(),
                last_used: 0,
            }),
        }
    }

    fn check(&self, principal: &LoginAttemptPrincipal) -> Result<(), RateLimitDecision> {
        let now = Instant::now();
        let digest = self.digest(principal);
        let mut state = self
            .failures
            .lock()
            .expect("principal login failure lock must not be poisoned");
        let last_used = Self::next_last_used(&mut state);
        let Some(entry) = state.entries.get_mut(&digest) else {
            return Ok(());
        };
        entry.last_used = last_used;
        Self::prune(&mut entry.failures, now, self.window);
        if entry.failures.is_empty() {
            state.entries.remove(&digest);
            return Ok(());
        }
        if entry.failures.len() < self.requests {
            return Ok(());
        }
        let retry_after = entry.failures.front().map(|attempt| {
            self.window
                .saturating_sub(now.saturating_duration_since(*attempt))
        });
        Err(RateLimitDecision {
            message: rate_limited_message(GraphqlRateLimitClass::Login),
            retry_after,
        })
    }

    fn record(&self, principal: &LoginAttemptPrincipal) {
        let now = Instant::now();
        let digest = self.digest(principal);
        let mut state = self
            .failures
            .lock()
            .expect("principal login failure lock must not be poisoned");
        state.entries.retain(|_, entry| {
            Self::prune(&mut entry.failures, now, self.window);
            !entry.failures.is_empty()
        });
        if !state.entries.contains_key(&digest)
            && state.entries.len() >= self.max_tracked
            && let Some(lru) = state
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(digest, _)| *digest)
        {
            state.entries.remove(&lru);
        }
        let last_used = Self::next_last_used(&mut state);
        let entry = state
            .entries
            .entry(digest)
            .or_insert_with(|| PrincipalFailureEntry {
                failures: VecDeque::new(),
                last_used,
            });
        entry.last_used = last_used;
        entry.failures.push_back(now);
    }

    fn clear(&self, principal: &LoginAttemptPrincipal) {
        let digest = self.digest(principal);
        self.failures
            .lock()
            .expect("principal login failure lock must not be poisoned")
            .entries
            .remove(&digest);
    }

    fn prune(entries: &mut VecDeque<Instant>, now: Instant, window: Duration) {
        while entries
            .front()
            .is_some_and(|attempt| now.saturating_duration_since(*attempt) >= window)
        {
            entries.pop_front();
        }
    }

    fn digest(&self, principal: &LoginAttemptPrincipal) -> [u8; 16] {
        let primary = self.primary_hasher.hash_one(principal);
        let secondary = self.secondary_hasher.hash_one(principal);
        let mut digest = [0_u8; 16];
        digest[..8].copy_from_slice(&primary.to_be_bytes());
        digest[8..].copy_from_slice(&secondary.to_be_bytes());
        digest
    }

    fn next_last_used(state: &mut PrincipalFailureState) -> u64 {
        state.last_used = state.last_used.wrapping_add(1);
        state.last_used
    }

    #[cfg(test)]
    fn tracked_len(&self) -> usize {
        self.failures
            .lock()
            .expect("principal login failure lock must not be poisoned")
            .entries
            .len()
    }
}

pub(crate) fn classify_graphql(batch: &BatchRequest) -> GraphqlRateLimitClass {
    let mut class = GraphqlRateLimitClass::Api;
    for request in batch.iter() {
        let next = classify_graphql_request(request);
        class = stricter_class(class, next);
        if class == GraphqlRateLimitClass::Login {
            break;
        }
    }
    class
}

pub(crate) fn classify_graphql_request(request: &graphql_turbo::Request) -> GraphqlRateLimitClass {
    let analysis = analyze_authentication_request(request);
    analysis
        .class()
        .unwrap_or_else(|| classify_query(&request.query))
}

#[cfg(test)]
pub(crate) fn should_precheck_graphql_login(batch: &BatchRequest) -> bool {
    batch
        .iter()
        .any(|request| analyze_authentication_request(request).class().is_some())
}

/// What a request's selected operation does about authentication.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AuthenticationRequestAnalysis {
    /// Read whole, and it selects no authentication field.
    NotAuthentication,
    /// The document does not parse, or it spreads a fragment that is missing
    /// or contains itself. The schema refuses it with its own error.
    Invalid,
    /// One authentication field and nothing else.
    Authentication {
        class: GraphqlRateLimitClass,
        principal: Option<LoginAttemptPrincipal>,
    },
    /// An authentication field beside others, or in an invalid document.
    /// Never executed.
    NotAlone { class: GraphqlRateLimitClass },
    /// Reading stopped at a limit, so what else the operation selects is
    /// unknown. Never executed. `class` is the strictest one found by then.
    GaveUp {
        class: Option<GraphqlRateLimitClass>,
    },
}

/// Whether a request may go on to execution, as far as authentication goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub(crate) enum AuthenticationVerdict {
    Proceed,
    /// Refuse: authentication must be the operation's only field, and this
    /// operation breaks that or could not be shown to keep it.
    Refuse,
}

impl AuthenticationRequestAnalysis {
    /// The authentication bucket the request draws on, if any.
    pub(crate) fn class(&self) -> Option<GraphqlRateLimitClass> {
        match self {
            Self::NotAuthentication | Self::Invalid => None,
            Self::Authentication { class, .. } | Self::NotAlone { class } => Some(*class),
            Self::GaveUp { class } => *class,
        }
    }

    pub(crate) fn principal(&self) -> Option<&LoginAttemptPrincipal> {
        match self {
            Self::Authentication { principal, .. } => principal.as_ref(),
            Self::NotAuthentication
            | Self::Invalid
            | Self::NotAlone { .. }
            | Self::GaveUp { .. } => None,
        }
    }

    pub(crate) fn verdict(&self) -> AuthenticationVerdict {
        match self {
            Self::NotAuthentication | Self::Invalid | Self::Authentication { .. } => {
                AuthenticationVerdict::Proceed
            }
            Self::NotAlone { .. } | Self::GaveUp { .. } => AuthenticationVerdict::Refuse,
        }
    }
}

pub(crate) fn analyze_authentication_request(
    request: &graphql_turbo::Request,
) -> AuthenticationRequestAnalysis {
    let Ok(document) = parse_query(&request.query) else {
        return AuthenticationRequestAnalysis::Invalid;
    };
    let Some(operation) = selected_operation(&document, request.operation_name.as_deref()) else {
        return AuthenticationRequestAnalysis::NotAuthentication;
    };
    if operation.node.ty != OperationType::Mutation {
        return AuthenticationRequestAnalysis::NotAuthentication;
    }
    let mut top_level = TopLevelFields::new(&document);
    let read = top_level.collect(&operation.node.selection_set.node);
    let fields = top_level.fields;
    let class = fields
        .iter()
        .filter_map(|field| authentication_rate_limit_class(field.name.node.as_str()))
        .reduce(stricter_class);
    match (read, class) {
        (Err(TraversalStop::GaveUp), class) => AuthenticationRequestAnalysis::GaveUp { class },
        (Err(TraversalStop::Invalid), None) => AuthenticationRequestAnalysis::Invalid,
        (Ok(()), None) => AuthenticationRequestAnalysis::NotAuthentication,
        (Err(TraversalStop::Invalid), Some(class)) => {
            AuthenticationRequestAnalysis::NotAlone { class }
        }
        (Ok(()), Some(class)) => match fields.as_slice() {
            [field] => AuthenticationRequestAnalysis::Authentication {
                class,
                principal: login_principal_for_field(
                    &operation_variables(request, operation),
                    field,
                ),
            },
            _ => AuthenticationRequestAnalysis::NotAlone { class },
        },
    }
}

pub(crate) fn rate_limited_graphql_response(decision: &RateLimitDecision) -> BatchResponse {
    BatchResponse::Single(rate_limited_graphql_single_response(decision))
}

pub(crate) fn rate_limited_graphql_single_response(decision: &RateLimitDecision) -> Response {
    let mut extensions = ErrorExtensionValues::default();
    extensions.set("code", GraphqlErrorCode::RateLimited.code());
    if let Some(retry_after) = decision.retry_after {
        extensions.set(
            "retryAfterSeconds",
            retry_after
                .as_secs()
                .saturating_add(u64::from(retry_after.subsec_nanos() > 0)),
        );
    }

    let mut error = ServerError::new(decision.message.clone(), None);
    *error.extensions_mut() = extensions;
    Response::from_errors(vec![error])
}

pub(crate) fn rate_limited_graphql_error(decision: &RateLimitDecision) -> Error {
    Error::new(decision.message.clone()).extend_with(|_, extensions| {
        extensions.set("code", GraphqlErrorCode::RateLimited.code());
        if let Some(retry_after) = decision.retry_after {
            extensions.set(
                "retryAfterSeconds",
                retry_after
                    .as_secs()
                    .saturating_add(u64::from(retry_after.subsec_nanos() > 0)),
            );
        }
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RateLimitMessageClass {
    Login,
    AuthStart,
    Search,
    Mutation,
    Api,
    AuthlessClient,
    OAuth,
    OidcLogout,
    PairingStart,
}

impl From<GraphqlRateLimitClass> for RateLimitMessageClass {
    fn from(class: GraphqlRateLimitClass) -> Self {
        match class {
            GraphqlRateLimitClass::Login => Self::Login,
            GraphqlRateLimitClass::AuthStart => Self::AuthStart,
            GraphqlRateLimitClass::Search => Self::Search,
            GraphqlRateLimitClass::Mutation => Self::Mutation,
            GraphqlRateLimitClass::Api => Self::Api,
        }
    }
}

impl From<HttpRateLimitClass> for RateLimitMessageClass {
    fn from(class: HttpRateLimitClass) -> Self {
        match class {
            HttpRateLimitClass::Api => Self::Api,
            HttpRateLimitClass::AuthlessClient => Self::AuthlessClient,
            HttpRateLimitClass::OAuth => Self::OAuth,
            HttpRateLimitClass::OidcLogout => Self::OidcLogout,
            HttpRateLimitClass::PairingStart => Self::PairingStart,
        }
    }
}

pub(crate) fn rate_limited_message(class: impl Into<RateLimitMessageClass>) -> String {
    let class = class.into();
    match class {
        RateLimitMessageClass::Login => "too many login attempts".to_string(),
        RateLimitMessageClass::AuthStart => "too many authentication starts".to_string(),
        RateLimitMessageClass::Search => "search rate limit exceeded".to_string(),
        RateLimitMessageClass::Mutation => "mutation rate limit exceeded".to_string(),
        RateLimitMessageClass::Api => "API rate limit exceeded".to_string(),
        RateLimitMessageClass::AuthlessClient => "authless client rate limit exceeded".to_string(),
        RateLimitMessageClass::OAuth => "OAuth rate limit exceeded".to_string(),
        RateLimitMessageClass::OidcLogout => {
            "single sign-on logout rate limit exceeded".to_string()
        }
        RateLimitMessageClass::PairingStart => {
            "too many transcode worker pairings started".to_string()
        }
    }
}

fn classify_query(query: &str) -> GraphqlRateLimitClass {
    let compact = query.split_whitespace().collect::<String>();
    let document = parse_query(query).ok();
    if contains_expensive_field(&compact) {
        return GraphqlRateLimitClass::Search;
    }
    if document.as_ref().map_or_else(
        || compact.to_ascii_lowercase().contains("mutation"),
        document_contains_mutation,
    ) {
        return GraphqlRateLimitClass::Mutation;
    }
    GraphqlRateLimitClass::Api
}

fn document_contains_mutation(document: &ExecutableDocument) -> bool {
    document
        .operations
        .iter()
        .any(|(_, operation)| operation.node.ty == OperationType::Mutation)
}

fn authentication_rate_limit_class(name: &str) -> Option<GraphqlRateLimitClass> {
    if is_authentication_start_mutation_field(name) {
        Some(GraphqlRateLimitClass::AuthStart)
    } else if is_login_mutation_field(name) {
        Some(GraphqlRateLimitClass::Login)
    } else {
        None
    }
}

fn is_authentication_start_mutation_field(name: &str) -> bool {
    matches!(
        name,
        "webauthnAuthenticateStart"
            | "loginVerificationPasskeyStart"
            | "accountSecurityPasskeyStart"
            | "webauthnLoginEnrollmentStart"
    )
}

fn is_login_mutation_field(name: &str) -> bool {
    matches!(
        name,
        "login"
            | "pairDevice"
            | "loginWithJellyfin"
            | "loginWithEmby"
            | "loginWithPlex"
            | "completeOidcSignIn"
            | "completeOidcLink"
            | "startOidcClaim"
            | "completeLoginMfaEnrollment"
            | "webauthnAuthenticateComplete"
            | "loginVerificationPasskeyComplete"
            | "loginVerificationTotpComplete"
            | "webauthnLoginEnrollmentComplete"
            | "completeRequiredPasswordChange"
            | "completeInitialAuthentication"
            | "accountSecurityPasswordVerify"
            | "accountSecurityPasskeyStart"
            | "accountSecurityPasskeyComplete"
            | "mfaVerifyStepUp"
            | "totpDisable"
            | "totpRegenerateRecoveryCodes"
    )
}

fn selected_operation<'a>(
    document: &'a ExecutableDocument,
    operation_name: Option<&str>,
) -> Option<&'a graphql_turbo::Positioned<graphql_turbo::parser::types::OperationDefinition>> {
    match operation_name {
        Some(operation_name) => document.operations.iter().find_map(|(name, operation)| {
            (name
                .as_ref()
                .is_some_and(|name| name.as_str() == operation_name))
            .then_some(operation)
        }),
        None => {
            let mut operations = document.operations.iter();
            let (_, operation) = operations.next()?;
            operations.next().is_none().then_some(operation)
        }
    }
}

/// Why reading an operation's top-level fields stopped early.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TraversalStop {
    /// A spread of a missing fragment, or of one that contains itself.
    Invalid,
    /// The depth limit or the repeated-selection budget ran out.
    GaveUp,
}

/// An operation's top-level fields, through fragments, in document order.
struct TopLevelFields<'a> {
    document: &'a ExecutableDocument,
    fields: Vec<&'a Field>,
    fragment_stack: Vec<&'a str>,
    visited_fragments: HashSet<&'a str>,
    repeated_selections: usize,
}

impl<'a> TopLevelFields<'a> {
    fn new(document: &'a ExecutableDocument) -> Self {
        Self {
            document,
            fields: Vec::new(),
            fragment_stack: Vec::new(),
            visited_fragments: HashSet::new(),
            repeated_selections: 0,
        }
    }

    /// Reads every field, or keeps those reached before it stopped.
    fn collect(&mut self, selection_set: &'a SelectionSet) -> Result<(), TraversalStop> {
        self.visit(selection_set, 0, false)
    }

    /// `repeated` says these selections were visited before.
    fn visit(
        &mut self,
        selection_set: &'a SelectionSet,
        depth: usize,
        repeated: bool,
    ) -> Result<(), TraversalStop> {
        if depth > GRAPHQL_RECURSIVE_DEPTH_LIMIT {
            return Err(TraversalStop::GaveUp);
        }
        for selection in &selection_set.items {
            if repeated {
                if self.repeated_selections >= GRAPHQL_REPEATED_SELECTION_BUDGET {
                    return Err(TraversalStop::GaveUp);
                }
                self.repeated_selections += 1;
            }
            match &selection.node {
                Selection::Field(field) => self.fields.push(&field.node),
                Selection::FragmentSpread(spread) => {
                    let name = spread.node.fragment_name.node.as_str();
                    if self.fragment_stack.contains(&name) {
                        return Err(TraversalStop::Invalid);
                    }
                    let Some(fragment) =
                        self.document.fragments.get(&spread.node.fragment_name.node)
                    else {
                        return Err(TraversalStop::Invalid);
                    };
                    let repeated = !self.visited_fragments.insert(name);
                    self.fragment_stack.push(name);
                    self.visit(&fragment.node.selection_set.node, depth + 1, repeated)?;
                    self.fragment_stack.pop();
                }
                Selection::InlineFragment(fragment) => {
                    self.visit(&fragment.node.selection_set.node, depth + 1, repeated)?;
                }
            }
        }
        Ok(())
    }
}

fn operation_variables(
    request: &graphql_turbo::Request,
    operation: &graphql_turbo::Positioned<graphql_turbo::parser::types::OperationDefinition>,
) -> graphql_turbo::Variables {
    let mut variables = request.variables.clone();
    for variable in &operation.node.variable_definitions {
        variables
            .entry(variable.node.name.node.clone())
            .or_insert_with(|| {
                variable
                    .node
                    .default_value()
                    .cloned()
                    .unwrap_or(Value::Null)
            });
    }
    variables
}

fn login_principal_for_field(
    variables: &graphql_turbo::Variables,
    field: &Field,
) -> Option<LoginAttemptPrincipal> {
    let provider = match field.name.node.as_str() {
        "login" => "local",
        "loginWithJellyfin" => "jellyfin",
        "loginWithEmby" => "emby",
        _ => return None,
    };
    let input = field
        .get_argument("input")?
        .node
        .clone()
        .into_const_with(|name| variables.get(&name).cloned().ok_or(()))
        .ok()?;
    let Value::Object(input) = input else {
        return None;
    };
    let Value::String(username) = input.get("username")? else {
        return None;
    };
    if provider == "local" {
        return LoginAttemptPrincipal::local(username);
    }
    let Value::String(connection_id) = input.get("connectionId")? else {
        return None;
    };
    match provider {
        "jellyfin" => LoginAttemptPrincipal::jellyfin(connection_id, username),
        "emby" => LoginAttemptPrincipal::emby(connection_id, username),
        _ => None,
    }
}

const EXPENSIVE_FIELDS: [&str; 10] = [
    "searchReleases",
    "searchMetadata",
    "searchMetadataMulti",
    "externalSubtitles",
    "subtitleSearch",
    "subtitleDownload",
    "releaseDecisions",
    "beginManualImportSelection",
    "pendingImportBindingPreview",
    "titleAcquisitionDiagnostics",
];

fn contains_expensive_field(query: &str) -> bool {
    EXPENSIVE_FIELDS.iter().any(|field| query.contains(field))
}

/// Search-bucket cells one request costs: one for each expensive root field
/// the executed operation selects, counting aliases and fragment spreads, and
/// never fewer than one. Each such field runs its own remote search, so an
/// operation that repeats one under several aliases is throttled sooner.
pub(crate) fn graphql_search_cost(request: &graphql_turbo::Request) -> u32 {
    let Ok(document) = parse_query(&request.query) else {
        return 1;
    };
    let Some(operation) = selected_operation(&document, request.operation_name.as_deref()) else {
        return 1;
    };
    let mut top_level = TopLevelFields::new(&document);
    // A traversal cut short keeps the fields it reached. The executor refuses
    // an invalid or too deeply nested document; one stopped by the
    // repeated-selection budget is charged for what was reached.
    let _reached = top_level.collect(&operation.node.selection_set.node);
    let expensive = top_level
        .fields
        .iter()
        .filter(|field| EXPENSIVE_FIELDS.contains(&field.name.node.as_str()))
        .count();
    u32::try_from(expensive).unwrap_or(u32::MAX).max(1)
}

/// Search-bucket cells a whole batch costs on the signed-in user's key.
pub(crate) fn graphql_batch_search_cost(batch: &BatchRequest) -> u32 {
    batch
        .iter()
        .filter(|request| classify_graphql_request(request) == GraphqlRateLimitClass::Search)
        .map(graphql_search_cost)
        .fold(0_u32, u32::saturating_add)
        .max(1)
}

fn stricter_class(
    current: GraphqlRateLimitClass,
    next: GraphqlRateLimitClass,
) -> GraphqlRateLimitClass {
    if class_rank(next) < class_rank(current) {
        next
    } else {
        current
    }
}

fn class_rank(class: GraphqlRateLimitClass) -> u8 {
    match class {
        GraphqlRateLimitClass::Login => 0,
        GraphqlRateLimitClass::AuthStart => 1,
        GraphqlRateLimitClass::Search => 2,
        GraphqlRateLimitClass::Mutation => 3,
        GraphqlRateLimitClass::Api => 4,
    }
}

fn quota_for_window(requests: u32, window: Duration) -> Quota {
    let requests = NonZeroU32::new(requests.max(1)).expect("requests are clamped above one");
    let nanos_per_cell = (window.as_nanos() / u128::from(requests.get())).max(1);
    let nanos = u64::try_from(nanos_per_cell).unwrap_or(u64::MAX);
    Quota::with_period(Duration::from_nanos(nanos))
        .expect("non-zero period is guaranteed")
        .allow_burst(requests)
}

fn read_env_u32(name: &str) -> Option<u32> {
    std::env::var(name).ok()?.trim().parse().ok()
}

fn read_env_u64(name: &str) -> Option<u64> {
    std::env::var(name).ok()?.trim().parse().ok()
}

fn parse_ip_matchers(raw: &str) -> Vec<IpMatcher> {
    raw.split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .filter_map(parse_ip_matcher)
        .collect()
}

fn parse_ip_matcher(raw: &str) -> Option<IpMatcher> {
    IpMatcher::parse(raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, Ipv6Addr};

    #[test]
    fn cidr_bypass_matches_ipv4_prefix() {
        let matcher = parse_ip_matcher("192.168.1.0/24").expect("valid cidr");
        assert!(matcher.matches(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 42))));
        assert!(!matcher.matches(IpAddr::V4(Ipv4Addr::new(192, 168, 2, 42))));
    }

    #[test]
    fn cidr_bypass_matches_ipv6_prefix() {
        let matcher = parse_ip_matcher("fd00::/8").expect("valid cidr");
        assert!(matcher.matches(IpAddr::V6("fd00::1".parse::<Ipv6Addr>().unwrap())));
        assert!(!matcher.matches(IpAddr::V6("fe80::1".parse::<Ipv6Addr>().unwrap())));
    }

    #[test]
    fn ipv4_matchers_accept_ipv4_mapped_ipv6_addresses() {
        let mapped = "::ffff:192.168.1.42"
            .parse::<IpAddr>()
            .expect("valid mapped IPv6 address");
        let exact = parse_ip_matcher("192.168.1.42").expect("valid exact address");
        let cidr = parse_ip_matcher("192.168.1.0/24").expect("valid CIDR");

        assert!(exact.matches(mapped));
        assert!(cidr.matches(mapped));

        let limiter = ScryerRateLimiter::for_network_test(&[], &["192.168.1.42"]);
        let key = RateLimitKey::new(mapped, None);
        for _ in 0..3 {
            limiter
                .check_graphql(GraphqlRateLimitClass::Login, &key)
                .expect("mapped form of an approved IPv4 address should bypass");
        }
    }

    #[test]
    fn bypass_uses_only_the_securely_resolved_client() {
        let limiter = ScryerRateLimiter::for_network_test(&[], &["192.168.1.0/24"]);
        let approved = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50));
        let direct = RateLimitKey::for_client_and_peer(approved, approved, None);
        for _ in 0..3 {
            limiter
                .check_graphql(GraphqlRateLimitClass::Login, &direct)
                .expect("the approved resolved client should bypass rate limiting");
        }

        let unlisted = IpAddr::V4(Ipv4Addr::new(192, 168, 2, 50));
        let unlisted_local = RateLimitKey::for_client_and_peer(unlisted, unlisted, None);
        limiter
            .check_graphql(GraphqlRateLimitClass::Login, &unlisted_local)
            .expect("first metered attempt should pass");
        assert!(
            limiter
                .check_graphql(GraphqlRateLimitClass::Login, &unlisted_local)
                .is_err(),
            "unlisted local clients must stay rate limited"
        );

        let malformed =
            RateLimitKey::for_client_and_peer(approved, approved, None).with_bypass_ip(None);
        limiter
            .check_graphql(GraphqlRateLimitClass::Login, &malformed)
            .expect("first metered attempt should pass");
        assert!(
            limiter
                .check_graphql(GraphqlRateLimitClass::Login, &malformed)
                .is_err(),
            "missing secure provenance must never bypass"
        );
    }

    #[test]
    fn trusted_proxy_matchers_support_exact_and_cidr_addresses() {
        let limiter =
            ScryerRateLimiter::for_network_test(&["192.168.1.10", "10.0.0.0/24", "fd00::/8"], &[]);
        assert!(limiter.is_trusted_proxy(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 10))));
        assert!(limiter.is_trusted_proxy(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 42))));
        assert!(limiter.is_trusted_proxy(IpAddr::V6("fd00::42".parse().unwrap())));
        assert!(!limiter.is_trusted_proxy(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 11))));
        assert!(!limiter.is_trusted_proxy(IpAddr::V6("fe80::42".parse().unwrap())));
    }

    #[test]
    fn login_mutation_is_strictest_graphql_bucket() {
        let batch = BatchRequest::Single(graphql_turbo::Request::new(
            "mutation Login { login(input: { username: \"a\", password: \"b\" }) { token } }",
        ));
        assert_eq!(classify_graphql(&batch), GraphqlRateLimitClass::Login);
    }

    #[test]
    fn passkey_authentication_starts_use_the_start_bucket() {
        let start_batch = BatchRequest::Single(graphql_turbo::Request::new(
            "mutation PasskeyStart { webauthnAuthenticateStart(username: \"a\") { challengeId } }",
        ));
        assert_eq!(
            classify_graphql(&start_batch),
            GraphqlRateLimitClass::AuthStart
        );
        assert!(should_precheck_graphql_login(&start_batch));

        let complete_batch = BatchRequest::Single(graphql_turbo::Request::new(
            "mutation PasskeyComplete { webauthnAuthenticateComplete(input: { challengeId: \"c\", responseJson: \"{}\" }) { token } }",
        ));
        assert_eq!(
            classify_graphql(&complete_batch),
            GraphqlRateLimitClass::Login
        );
        assert!(should_precheck_graphql_login(&complete_batch));
    }

    #[test]
    fn account_security_verification_mutations_use_login_bucket() {
        for mutation in [
            "accountSecurityPasswordVerify(currentPassword: \"password\") { token }",
            "accountSecurityPasskeyComplete(input: { challengeId: \"c\", responseJson: \"{}\" }) { token }",
            "mfaVerifyStepUp(input: { code: \"123456\" }) { token }",
            "totpDisable(input: { code: \"123456\" }) { enabled }",
            "totpRegenerateRecoveryCodes(input: { code: \"123456\" }) { recoveryCodes }",
        ] {
            let batch = BatchRequest::Single(graphql_turbo::Request::new(format!(
                "mutation SecurityVerification {{ {mutation} }}"
            )));
            assert_eq!(classify_graphql(&batch), GraphqlRateLimitClass::Login);
            assert!(should_precheck_graphql_login(&batch));
        }
    }

    #[test]
    fn authentication_mutations_are_rejected_when_batched_in_one_operation() {
        let aliased = graphql_turbo::Request::new(
            "mutation { password: accountSecurityPasswordVerify(currentPassword: \"password\") { token } totp: mfaVerifyStepUp(input: { code: \"123456\" }) { token } }",
        );
        let aliased_analysis = analyze_authentication_request(&aliased);
        assert_eq!(
            aliased_analysis,
            AuthenticationRequestAnalysis::NotAlone {
                class: GraphqlRateLimitClass::Login
            }
        );

        let fragment = graphql_turbo::Request::new(
            "mutation { ...Authentication } fragment Authentication on Mutation { login(input: { username: \"a\", password: \"b\" }) { token } updateSecuritySettings(input: {}) { formLoginEnabled } }",
        );
        let fragment_analysis = analyze_authentication_request(&fragment);
        assert_eq!(
            fragment_analysis,
            AuthenticationRequestAnalysis::NotAlone {
                class: GraphqlRateLimitClass::Login
            }
        );

        let auth_start = graphql_turbo::Request::new(
            "mutation { webauthnAuthenticateStart(username: \"a\") { challengeId } updateSecuritySettings(input: {}) { formLoginEnabled } }",
        );
        let auth_start_analysis = analyze_authentication_request(&auth_start);
        assert_eq!(
            auth_start_analysis,
            AuthenticationRequestAnalysis::NotAlone {
                class: GraphqlRateLimitClass::AuthStart
            }
        );
    }

    #[test]
    fn malformed_generic_mutation_has_no_authentication_class() {
        let request = graphql_turbo::Request::new("mutation { updateSecuritySettings(input: {");
        let analysis = analyze_authentication_request(&request);
        assert_eq!(analysis, AuthenticationRequestAnalysis::Invalid);
    }

    #[test]
    fn authentication_mutation_analysis_uses_the_selected_operation() {
        let request = graphql_turbo::Request::new(
            "mutation Authenticate { login(input: { username: \"a\", password: \"b\" }) { token } } mutation Update { updateSecuritySettings(input: {}) { formLoginEnabled } }",
        )
        .operation_name("Update");
        assert_eq!(
            analyze_authentication_request(&request),
            AuthenticationRequestAnalysis::NotAuthentication
        );
    }

    #[test]
    fn authentication_mutation_analysis_uses_a_single_named_operation_without_an_explicit_name() {
        let request = graphql_turbo::Request::new(
            "mutation Authenticate { login(input: { username: \"a\", password: \"b\" }) { token } mfaVerifyStepUp(input: { code: \"123456\" }) { token } }",
        );
        assert_eq!(
            analyze_authentication_request(&request),
            AuthenticationRequestAnalysis::NotAlone {
                class: GraphqlRateLimitClass::Login
            }
        );
    }

    #[test]
    fn authentication_analysis_resolves_operation_variable_defaults() {
        let request = graphql_turbo::Request::new(
            "mutation Login($input: LoginInput! = { username: \" alice \", password: \"b\" }) { alias: login(input: $input) { token } }",
        );
        let analysis = analyze_authentication_request(&request);
        assert_eq!(
            analysis,
            AuthenticationRequestAnalysis::Authentication {
                class: GraphqlRateLimitClass::Login,
                principal: LoginAttemptPrincipal::local("alice"),
            }
        );
    }

    #[test]
    fn authentication_analysis_fails_closed_for_fragment_depth_and_cycles() {
        let at_limit = authentication_fragment_chain(GRAPHQL_RECURSIVE_DEPTH_LIMIT);
        assert_eq!(
            analyze_authentication_request(&graphql_turbo::Request::new(at_limit)).class(),
            Some(GraphqlRateLimitClass::Login),
        );

        let beyond_limit = authentication_fragment_chain(GRAPHQL_RECURSIVE_DEPTH_LIMIT + 1);
        let beyond_limit =
            analyze_authentication_request(&graphql_turbo::Request::new(beyond_limit));
        assert_eq!(
            beyond_limit,
            AuthenticationRequestAnalysis::GaveUp { class: None }
        );

        let cycle = graphql_turbo::Request::new(
            "mutation { ...A } fragment A on Mutation { ...B } fragment B on Mutation { ...A }",
        );
        let cycle = analyze_authentication_request(&cycle);
        assert_eq!(cycle, AuthenticationRequestAnalysis::Invalid);

        let classified_cycle = graphql_turbo::Request::new(
            "mutation { webauthnAuthenticateStart(username: \"a\") { challengeId } ...A } fragment A on Mutation { ...A }",
        );
        let classified_cycle = analyze_authentication_request(&classified_cycle);
        assert_eq!(
            classified_cycle,
            AuthenticationRequestAnalysis::NotAlone {
                class: GraphqlRateLimitClass::AuthStart
            }
        );
    }

    const LOGIN_FIELD: &str = "login(input: { username: \"a\", password: \"b\" }) { token }";

    /// `last`, after a fragment of one field spread `spreads` times.
    fn repeated_selections(spreads: usize, last: &str) -> graphql_turbo::Request {
        graphql_turbo::Request::new(format!(
            "mutation {{ {} {last} }} fragment F on Mutation {{ __typename }}",
            "...F ".repeat(spreads)
        ))
    }

    #[test]
    fn an_operation_of_many_fields_is_read_whole() {
        let fields = (0..5_000).fold(String::new(), |fields, index| {
            fields + &format!("item{index}: setTitleMonitored(input: $input) {{ id }} ")
        });
        let bulk = graphql_turbo::Request::new(format!("mutation {{ {fields} }}"));
        let analysis = analyze_authentication_request(&bulk);
        assert_eq!(analysis, AuthenticationRequestAnalysis::NotAuthentication);
        assert_eq!(analysis.verdict(), AuthenticationVerdict::Proceed);

        let with_login =
            graphql_turbo::Request::new(format!("mutation {{ {fields} {LOGIN_FIELD} }}"));
        let analysis = analyze_authentication_request(&with_login);
        assert_eq!(
            analysis,
            AuthenticationRequestAnalysis::NotAlone {
                class: GraphqlRateLimitClass::Login
            }
        );
        assert_eq!(analysis.verdict(), AuthenticationVerdict::Refuse);
    }

    #[test]
    fn repeated_selections_are_read_up_to_the_budget_and_refused_past_it() {
        // The first spread is not a repeat.
        let at_budget = GRAPHQL_REPEATED_SELECTION_BUDGET + 1;
        for (last, expected) in [
            ("", AuthenticationRequestAnalysis::NotAuthentication),
            (
                LOGIN_FIELD,
                AuthenticationRequestAnalysis::NotAlone {
                    class: GraphqlRateLimitClass::Login,
                },
            ),
        ] {
            assert_eq!(
                analyze_authentication_request(&repeated_selections(at_budget, last)),
                expected
            );
            let past = analyze_authentication_request(&repeated_selections(at_budget + 1, last));
            assert_eq!(past, AuthenticationRequestAnalysis::GaveUp { class: None });
            assert_eq!(past.verdict(), AuthenticationVerdict::Refuse);
        }
    }

    fn authentication_fragment_chain(depth: usize) -> String {
        let mut query = String::from("mutation { ...F0 }");
        for index in 0..depth {
            if index + 1 == depth {
                query.push_str(&format!(
                    " fragment F{index} on Mutation {{ login(input: {{ username: \"a\", password: \"b\" }}) {{ token }} }}"
                ));
            } else {
                query.push_str(&format!(
                    " fragment F{index} on Mutation {{ ...F{} }}",
                    index + 1
                ));
            }
        }
        query
    }

    #[test]
    fn principal_failures_are_cleared_after_a_non_failure_result() {
        let bucket = principal_failure_bucket(1, 16);
        let principal = LoginAttemptPrincipal::local("alice").expect("valid principal");
        bucket.record(&principal);
        assert!(bucket.check(&principal).is_err());
        bucket.clear(&principal);
        assert!(bucket.check(&principal).is_ok());
    }

    #[test]
    fn principal_tracking_is_bounded_and_evicts_the_least_recently_used_entry() {
        let bucket = principal_failure_bucket(1, 2);
        let alice = LoginAttemptPrincipal::local("alice").expect("valid principal");
        let bob = LoginAttemptPrincipal::local("bob").expect("valid principal");
        let carol = LoginAttemptPrincipal::local("carol").expect("valid principal");

        bucket.record(&alice);
        bucket.record(&bob);
        assert!(bucket.check(&alice).is_err());
        bucket.record(&carol);

        assert_eq!(bucket.tracked_len(), 2);
        assert!(bucket.check(&alice).is_err());
        assert!(bucket.check(&bob).is_ok());
        assert!(bucket.check(&carol).is_err());
    }

    #[test]
    fn provider_principals_use_their_expected_canonicalization() {
        assert_eq!(
            LoginAttemptPrincipal::jellyfin(" connection ", " Alice "),
            LoginAttemptPrincipal::jellyfin("connection", "alice"),
        );
        assert_eq!(
            LoginAttemptPrincipal::emby(" connection ", " Alice "),
            LoginAttemptPrincipal::emby("connection", "alice"),
        );
        assert_ne!(
            LoginAttemptPrincipal::local("Alice"),
            LoginAttemptPrincipal::local("alice"),
        );
    }

    fn principal_failure_bucket(requests: usize, max_tracked: usize) -> PrincipalFailureBucket {
        PrincipalFailureBucket {
            requests,
            window: Duration::from_mins(1),
            max_tracked,
            primary_hasher: std::collections::hash_map::RandomState::new(),
            secondary_hasher: std::collections::hash_map::RandomState::new(),
            failures: Mutex::new(PrincipalFailureState {
                entries: HashMap::new(),
                last_used: 0,
            }),
        }
    }

    #[test]
    fn security_settings_login_named_fields_use_mutation_bucket() {
        let batch = BatchRequest::Single(graphql_turbo::Request::new(
            r#"mutation UpdateSecuritySettings($input: SecuritySettingsInput!) {
              updateSecuritySettings(input: $input) {
                formLoginEnabled
                mfaRequirePasswordLogin
                totpRequireJellyfinLogin
                effectiveFormLoginEnabled
              }
            }"#,
        ));
        assert_eq!(classify_graphql(&batch), GraphqlRateLimitClass::Mutation);
        assert!(!should_precheck_graphql_login(&batch));
    }

    #[test]
    fn media_server_connection_login_named_fields_use_mutation_bucket() {
        let batch = BatchRequest::Single(graphql_turbo::Request::new(
            r#"mutation CreateMediaServerConnection($input: CreateMediaServerConnectionInput!) {
              createMediaServerConnection(input: $input) {
                id
                loginEnabled
                lastLoginAt
              }
            }"#,
        ));
        assert_eq!(classify_graphql(&batch), GraphqlRateLimitClass::Mutation);
        assert!(!should_precheck_graphql_login(&batch));
    }

    #[test]
    fn operation_name_login_does_not_make_mutation_a_login_attempt() {
        let batch = BatchRequest::Single(graphql_turbo::Request::new(
            r#"mutation Login($input: SecuritySettingsInput!) {
              updateSecuritySettings(input: $input) {
                formLoginEnabled
              }
            }"#,
        ));
        assert_eq!(classify_graphql(&batch), GraphqlRateLimitClass::Mutation);
        assert!(!should_precheck_graphql_login(&batch));
    }

    #[test]
    fn catalog_queries_use_api_bucket() {
        for query in [
            "query Titles($q: String, $offset: Int) { titles(query: $q, limit: 72, offset: $offset) { items { id } hasMore } }",
            "{ titles(query: \"\", limit: 72) { items { id } hasMore } }",
            "{ titles(query: \"example\", limit: 0) { totalCount filterCounts { all } } }",
        ] {
            let batch = BatchRequest::Single(graphql_turbo::Request::new(query));
            assert_eq!(classify_graphql(&batch), GraphqlRateLimitClass::Api);
        }
    }

    #[test]
    fn external_searches_keep_search_bucket_with_catalog_queries() {
        for field in ["searchReleases", "searchMetadata", "searchMetadataMulti"] {
            let batch = BatchRequest::Single(graphql_turbo::Request::new(format!(
                "{{ titles(query: \"\") {{ totalCount }} {field} {{ id }} }}"
            )));
            assert_eq!(classify_graphql(&batch), GraphqlRateLimitClass::Search);
        }
    }

    #[test]
    fn search_cost_counts_expensive_root_fields_through_aliases_and_fragments() {
        let single = graphql_turbo::Request::new(
            r#"query SearchMetadata { searchMetadata(query: "example", type: MOVIE) { id } }"#,
        );
        assert_eq!(graphql_search_cost(&single), 1);

        let aliased = graphql_turbo::Request::new(
            r#"{
              a: searchMetadata(query: "one", type: MOVIE) { id }
              b: searchMetadata(query: "two", type: MOVIE) { id }
              c: searchReleases(input: { titleId: "1" }) { title }
              titles(query: "") { totalCount }
            }"#,
        );
        assert_eq!(graphql_search_cost(&aliased), 3);

        let fragments = graphql_turbo::Request::new(
            r#"query Many { ...Searches ... on Query { d: searchMetadataMulti(query: "x") { id } } }
            fragment Searches on Query {
              a: searchMetadata(query: "one", type: MOVIE) { id }
              b: searchMetadata(query: "two", type: MOVIE) { id }
            }"#,
        );
        assert_eq!(graphql_search_cost(&fragments), 3);

        let selected = graphql_turbo::Request::new(
            r#"query One { searchMetadata(query: "one", type: MOVIE) { id } }
            query Two {
              a: searchMetadata(query: "one", type: MOVIE) { id }
              b: searchMetadata(query: "two", type: MOVIE) { id }
            }"#,
        )
        .operation_name("Two");
        assert_eq!(graphql_search_cost(&selected), 2);

        let nested_only = graphql_turbo::Request::new(
            r#"{ wantedItem(id: "1") { releaseDecisions(limit: 5) { items { id } } } }"#,
        );
        assert_eq!(graphql_search_cost(&nested_only), 1);
        assert_eq!(
            graphql_search_cost(&graphql_turbo::Request::new("{ not valid")),
            1
        );
    }

    #[test]
    fn aliased_searches_drain_the_search_bucket_per_field_without_refusal() {
        let limiter = ScryerRateLimiter::for_class_test(4, 1, 1);
        let key = RateLimitKey::new(IpAddr::from([198, 51, 100, 7]), Some("user-a"));
        limiter
            .check_graphql_cells(GraphqlRateLimitClass::Search, 3, &key)
            .expect("three cells fit a four-cell bucket");
        let decision = limiter
            .check_graphql_cells(GraphqlRateLimitClass::Search, 2, &key)
            .expect_err("two more cells do not fit");
        assert_eq!(decision.message, "search rate limit exceeded");
        limiter
            .check_graphql(GraphqlRateLimitClass::Search, &key)
            .expect("a refused charge spends nothing, so one cell still fits");

        let other = RateLimitKey::new(IpAddr::from([198, 51, 100, 8]), Some("user-b"));
        limiter
            .check_graphql_cells(GraphqlRateLimitClass::Search, 50, &other)
            .expect("a cost above the burst charges the whole bucket instead of never fitting");
        limiter
            .check_graphql(GraphqlRateLimitClass::Search, &other)
            .expect_err("the bucket is now empty");
    }

    #[test]
    fn batch_search_cost_sums_search_requests_only() {
        let batch = BatchRequest::Batch(vec![
            graphql_turbo::Request::new(
                r#"{ a: searchMetadata(query: "one", type: MOVIE) { id } b: searchMetadata(query: "two", type: MOVIE) { id } }"#,
            ),
            graphql_turbo::Request::new(r#"{ titles(query: "") { totalCount } }"#),
            graphql_turbo::Request::new(r#"{ searchReleases(input: { titleId: "1" }) { title } }"#),
        ]);
        assert_eq!(graphql_batch_search_cost(&batch), 3);
        let single = BatchRequest::Single(graphql_turbo::Request::new(
            r#"{ searchMetadata(query: "one", type: MOVIE) { id } }"#,
        ));
        assert_eq!(graphql_batch_search_cost(&single), 1);
    }

    #[test]
    fn graphql_retry_delay_rounds_up() {
        for (duration, seconds) in [
            (Duration::ZERO, 0),
            (Duration::from_millis(1), 1),
            (Duration::from_secs(1), 1),
            (Duration::from_millis(1001), 2),
        ] {
            let decision = RateLimitDecision {
                message: "rate limited".into(),
                retry_after: Some(duration),
            };
            let response = rate_limited_graphql_single_response(&decision);
            let extensions = response.errors[0].extensions();
            assert_eq!(
                extensions.get("retryAfterSeconds"),
                Some(&Value::from(seconds))
            );
            let error = rate_limited_graphql_error(&decision);
            assert_eq!(
                error.extensions().get("retryAfterSeconds"),
                Some(&Value::from(seconds))
            );
        }
    }

    #[test]
    fn failed_login_bucket_blocks_after_five_failures() {
        // The test bucket's hour-long window means no cell can replenish
        // between calls, however slowly they run.
        let limiter = ScryerRateLimiter::for_authentication_test(5, 1_000, 1_000, 1_000);
        let key = RateLimitKey::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)), None);

        for _ in 0..5 {
            assert!(limiter.record_failed_login(&key).is_ok());
        }
        assert!(limiter.record_failed_login(&key).is_err());
    }
}
