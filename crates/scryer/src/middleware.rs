use aws_lc_rs::hmac;
use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use axum::Json;
use axum::body::Body;
use axum::extract::{ConnectInfo, Path as AxumPath, State, WebSocketUpgrade};
use axum::http::{HeaderMap, HeaderValue, Method, Request, StatusCode, Uri, header};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Response};
use futures_util::{
    Stream, StreamExt,
    stream::{self, BoxStream},
};
use graphql_turbo::http::{
    ALL_WEBSOCKET_PROTOCOLS, OriginPolicy, RequestHead, WebSocketConnection, WebSocketOptions,
    WebSocketProtocols,
};
use graphql_turbo::runtime::Runtime;
use graphql_turbo::{
    Data, ErrorExtensionValues, Executor, Request as GraphQLRequest, Response as GraphQLResponse,
    ServerError,
};
use scryer_application::public_url::{RequestAddress, WebScheme};
use scryer_application::{
    AppError, AppResult, AppUseCase, AuthenticatedTokenClaims, CallerCredential,
    CallerRequestFacts, IdentifiedCaller, JwtSessionScope, is_api_key_credential,
};
#[cfg(test)]
use scryer_domain::{ActorCapabilityMask, AppPermissionMask};
use scryer_domain::{CallerKind, Id};
use scryer_interface::context::{
    ApiKeyManagementSession, AuthRuntimeStateHandle, AuthlessDefaultSession, ConnectionAuthEpoch,
    ConnectionUserRevocation, InteractiveSession, LoginAttemptLimiter, MfaVerification,
    OAuthActorSession, RequestClientIp, RequestHost, RequestReachedAt, RequestSessionPersistence,
    UserRevocationWatch, to_gql_error,
};
use scryer_interface::{GraphqlErrorCode, RequestLoaders};
use scryer_logging::{ActorContext, LogContext, RequestContext, context_span, update_context};
use std::collections::HashMap;
use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, RwLock as StdRwLock};
use std::task::{Context as TaskContext, Poll};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;
use tracing::{Instrument, warn};
use uuid::Uuid;

use crate::base_path::BasePath;
mod api_explorer;
mod graphql_ws_transport;
use crate::http_error::ErrorResponse;
use crate::rate_limit::{
    AuthenticationRequestAnalysis, GraphqlRateLimitClass, HttpRateLimitClass, RateLimitDecision,
    RateLimitKey, ScryerRateLimiter, analyze_authentication_request, classify_graphql,
    classify_graphql_request, graphql_batch_search_cost, graphql_search_cost,
    rate_limited_graphql_error, rate_limited_graphql_response,
    rate_limited_graphql_single_response,
};

const X_FORWARDED_PROTO: &str = "x-forwarded-proto";
const X_FORWARDED_HOST: &str = "x-forwarded-host";
// Sized for `installUploadedPlugin`: real plugin components are multi-MB and
// travel inline as base64, so this must stay well above the artifact ceiling.
pub(crate) const GRAPHQL_MAX_MESSAGE_BYTES: usize = 64 * 1024 * 1024;

/// How many values one JSON body or WebSocket message has at most: the
/// variables of a bulk edit of 100,000 items, at up to 100 values each.
const GRAPHQL_MAX_JSON_VALUES: usize = 10_000_000;

/// What the `/graphql` route accepts. A JSON body, and the JSON parts of a
/// multipart one, are bounded like a WebSocket message. An uploaded file goes
/// to a temporary file and has no bound here: a restore bundle is as large as
/// the instance it was made from, and each upload operation states its own.
pub(crate) fn graphql_request_options() -> graphql_turbo::http::RequestOptions {
    graphql_turbo::http::RequestOptions::default()
        .max_json_size(GRAPHQL_MAX_MESSAGE_BYTES)
        .max_json_values(GRAPHQL_MAX_JSON_VALUES)
        .multipart(
            graphql_turbo::http::MultipartOptions::default()
                .max_file_size(None)
                .max_upload_size(None),
        )
}
const GRAPHQL_MAX_BATCH_OPERATIONS: usize = 200;
/// How many operations one WebSocket connection has at once at most.
const GRAPHQL_MAX_WS_OPERATIONS: usize = 10_000;
const GRAPHQL_MAX_AUTH_BATCH_OPERATIONS: usize = 10;
const MFA_STEP_UP_REQUIRED_STATUS_CODE: u16 = 460;
const INTERNAL_SERVER_ERROR_MESSAGE: &str = "Internal server error";
const CORS_ALLOWED_ORIGINS_ENV: &str = "SCRYER_CORS_ALLOWED_ORIGINS";
const WS_ALLOWED_ORIGINS_ENV: &str = "SCRYER_WS_ALLOWED_ORIGINS";
#[cfg(test)]
const PRODUCTION_CORS_OPT_IN_ENV: &str = "SCRYER_ENABLE_PRODUCTION_CORS";
const WEB_UI_URL_ENV: &str = "SCRYER_WEB_UI_URL";
pub(crate) const UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV: &str =
    "SCRYER_UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST";
const AUTHLESS_WEB_CLIENT_HEADER: &str = "x-scryer-web-client";
const AUTHLESS_WEB_CLIENT_COOKIE: &str = "scryer_authless_client";
const AUTHLESS_WEB_CLIENT_TTL_SECONDS: u64 = 5 * 60;
const AUTHLESS_ACCESS_ALLOWLIST_DNS_CACHE_TTL: Duration = Duration::from_mins(5);
const AUTHLESS_ACCESS_ALLOWLIST_DNS_NEGATIVE_CACHE_TTL: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct AuthlessAccessPolicy {
    pub(crate) allow_unauthenticated_public_access: bool,
}

#[derive(Clone)]
pub(crate) struct AuthlessAccessGuardState {
    pub(crate) auth_runtime: AuthRuntimeStateHandle,
    pub(crate) policy: AuthlessAccessPolicy,
    pub(crate) allowlist: AuthlessAccessAllowlist,
    pub(crate) local_trust: LocalTrustContext,
    pub(crate) transcode_link: Arc<scryer_interface_transcode_link::TranscodeLink>,
}

/// The opt-in limits on local trust, with the policies they are judged
/// against. The default holds both settings off, which decides every request
/// as before they existed.
#[derive(Clone, Default)]
pub(crate) struct LocalTrustContext {
    local_trust: scryer_application::local_trust::LocalTrustRuntime,
    trusted_proxies: scryer_application::rate_limit_proxy_policy::TrustedProxyRuntime,
    public_url: scryer_application::public_url::PublicUrlRuntime,
}

impl LocalTrustContext {
    pub(crate) fn from_app(app: &AppUseCase) -> Self {
        Self {
            local_trust: app.local_trust_runtime(),
            trusted_proxies: app.trusted_proxy_runtime(),
            public_url: app.public_url_runtime(),
        }
    }

    #[cfg(test)]
    fn for_test(
        allowed_hosts: &[&str],
        restrict_to_trusted_proxies: bool,
        trusted_proxies: &[&str],
        public_url: Option<&str>,
    ) -> Self {
        use scryer_application::public_url::{PublicUrlPolicy, PublicUrlRuntime};
        use scryer_application::rate_limit_proxy_policy::{
            TrustedProxyPolicy, TrustedProxyRuntime,
        };
        Self {
            local_trust: scryer_application::local_trust::LocalTrustRuntime::new(
                scryer_application::local_trust::LocalTrustPolicy {
                    allowed_hosts: allowed_hosts.iter().map(|host| host.to_string()).collect(),
                    restrict_to_trusted_proxies,
                },
            ),
            trusted_proxies: TrustedProxyRuntime::new(
                TrustedProxyPolicy::new(
                    trusted_proxies
                        .iter()
                        .map(|value| value.to_string())
                        .collect(),
                    None,
                )
                .expect("trusted proxies"),
            ),
            public_url: PublicUrlRuntime::new(
                PublicUrlPolicy::new(None, public_url),
                Default::default(),
            ),
        }
    }

    /// Where a request that named `host` reached Scryer, as far as Scryer can vouch for it: what
    /// it sees itself, or behind a proxy on the operator's list, what that
    /// proxy says. `None` when neither gives a host.
    ///
    /// A proxy that is not listed is not believed. When its headers contradict
    /// what Scryer sees, the client used an address Scryer cannot tell, and
    /// `None` is the answer rather than a wrong one.
    pub(crate) fn request_address(
        &self,
        host: Option<&str>,
        headers: &HeaderMap,
        remote_addr: SocketAddr,
    ) -> Option<RequestAddress> {
        let seen = RequestAddress {
            scheme: if self.public_url.addressing().serves_tls {
                WebScheme::Https
            } else {
                WebScheme::Http
            },
            authority: host?.to_string(),
        };
        let told = RequestAddress {
            scheme: match forwarded_value(headers, X_FORWARDED_PROTO, "proto") {
                Some(scheme) => WebScheme::parse(&scheme)?,
                None => seen.scheme,
            },
            authority: forwarded_value(headers, X_FORWARDED_HOST, "host")
                .unwrap_or_else(|| seen.authority.clone()),
        };
        if self
            .trusted_proxies
            .snapshot()
            .matches(remote_addr.ip().to_canonical())
        {
            return Some(told);
        }
        (told.scheme == seen.scheme
            && normalize_authority(&told.authority) == normalize_authority(&seen.authority))
        .then_some(seen)
    }

    fn snapshot(&self) -> LocalTrustSnapshot {
        LocalTrustSnapshot {
            policy: self.local_trust.snapshot(),
            trusted_proxies: self.trusted_proxies.snapshot(),
            public_url: self.public_url.clone(),
        }
    }
}

/// One request's view of the local-trust limits.
struct LocalTrustSnapshot {
    policy: Arc<scryer_application::local_trust::LocalTrustPolicy>,
    trusted_proxies: Arc<scryer_application::rate_limit_proxy_policy::TrustedProxyPolicy>,
    public_url: scryer_application::public_url::PublicUrlRuntime,
}

impl LocalTrustSnapshot {
    fn host_check_enabled(&self) -> bool {
        !self.policy.allowed_hosts.is_empty()
    }

    /// Whether the request's `Host` may receive local trust. Always true
    /// while the allowed-host list is empty.
    fn allows_host(&self, headers: &HeaderMap) -> bool {
        if !self.host_check_enabled() {
            return true;
        }
        let public_url_host = self
            .public_url
            .snapshot()
            .url()
            .and_then(|url| url.host_str().map(str::to_string));
        self.policy
            .allows_host(request_host_header(headers), public_url_host.as_deref())
    }

    /// Whether the request reaches Scryer the way local trust expects when
    /// the restriction to listed proxies is on: a listed proxy forwarding an
    /// all-local client chain, or a local client sending no forwarding headers.
    /// Off, this is the long-standing provenance rule.
    fn has_trusted_local_provenance(
        &self,
        headers: &HeaderMap,
        remote_addr: Option<SocketAddr>,
    ) -> bool {
        if !self.policy.restrict_to_trusted_proxies {
            return request_has_trusted_local_provenance(headers, remote_addr);
        }
        let Some(peer_ip) = remote_addr.map(|addr| addr.ip().to_canonical()) else {
            return false;
        };
        let forwarded = has_proxy_forwarding_headers(headers);
        if self.trusted_proxies.matches(peer_ip) {
            return forwarded
                && forwarded_client_ip_chain(headers)
                    .is_ok_and(|client_ips| client_ips.into_iter().all(is_local_network_ip));
        }
        !forwarded && is_local_network_ip(peer_ip)
    }
}

/// Whether a request naming this `Host` may be served as the default actor
/// without a credential. True while the allowed-host list is empty.
pub(crate) fn local_trust_allows_request_host(app: &AppUseCase, headers: &HeaderMap) -> bool {
    LocalTrustContext::from_app(app)
        .snapshot()
        .allows_host(headers)
}

/// The `Host` a request named. A guard copies the URI authority into a
/// missing `Host` (HTTP/2 carries it there) while the host check is on.
pub(crate) fn request_host_header(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
}

/// The host a request named: its `Host`, or the authority, where HTTP/2
/// carries it.
pub(crate) fn request_host<'a>(headers: &'a HeaderMap, uri: &'a Uri) -> Option<&'a str> {
    request_host_header(headers).or_else(|| uri.authority().map(|authority| authority.as_str()))
}

/// Copies an HTTP/2 request's authority into `Host` when it has none, so
/// handlers that read only headers judge the host the client named.
fn fill_missing_host_from_authority(request: &mut Request<Body>) {
    if request.headers().contains_key(header::HOST) {
        return;
    }
    let Some(value) = request
        .uri()
        .authority()
        .and_then(|authority| http::HeaderValue::from_str(authority.as_str()).ok())
    else {
        return;
    };
    request.headers_mut().insert(header::HOST, value);
}

/// Requests the guard lets through to a check of their own: credentials,
/// which never receive local trust, routes whose callers present a secret in
/// the body, health checks, and the WebSocket, whose actor resolution applies
/// the host check itself. Handlers that hand out the default actor without a
/// credential check the host again.
fn local_trust_host_check_exempt(request: &Request<Body>) -> bool {
    let headers = request.headers();
    if headers.contains_key(header::AUTHORIZATION) || headers.contains_key("x-api-key") {
        return true;
    }
    matches!(
        request.uri().path(),
        "/health"
            | "/health/ready"
            | "/oauth/token"
            | "/oauth/revoke"
            | "/graphql/ws"
            | crate::oidc_routes::OIDC_BACKCHANNEL_LOGOUT_PATH
    )
}

fn local_trust_host_refused_response() -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(serde_json::json!({
            "error": "Scryer does not serve this host name without a login; open it at an allowed host or sign in",
            "reason": crate::error_reasons::HttpReason::LocalTrustHostNotAllowed.code(),
        })),
    )
        .into_response()
}

#[derive(Clone)]
pub(crate) struct AuthlessWebClientProofState {
    secret: Arc<Vec<u8>>,
}

#[derive(Clone)]
pub(crate) struct AuthlessWebClientProofRouteState {
    pub(crate) auth_runtime: AuthRuntimeStateHandle,
    pub(crate) policy: AuthlessAccessPolicy,
    pub(crate) proof: AuthlessWebClientProofState,
    pub(crate) allowlist: AuthlessAccessAllowlist,
    pub(crate) local_trust: LocalTrustContext,
}

#[derive(Clone)]
pub(crate) struct AuthlessAccessAllowlist {
    inner: Arc<AuthlessAccessAllowlistInner>,
}

struct AuthlessAccessAllowlistInner {
    ip_matchers: Vec<AuthlessIpMatcher>,
    dns_hosts: Vec<String>,
    dns_cache: RwLock<HashMap<String, CachedDnsAllowlistEntry>>,
}

#[derive(Clone)]
struct CachedDnsAllowlistEntry {
    ips: Vec<IpAddr>,
    expires_at: Instant,
}

#[derive(Clone, Copy)]
enum AuthlessIpMatcher {
    Exact(IpAddr),
    Cidr(IpAddr, u8),
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct AuthlessWebClientProofResponse {
    proof: String,
    expires_at: u64,
}

impl AuthlessAccessAllowlist {
    pub(crate) fn parse(raw: &str) -> Self {
        let mut ip_matchers = Vec::new();
        let mut dns_hosts = Vec::new();

        for entry in raw
            .split(',')
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
        {
            if let Some(matcher) = parse_authless_ip_matcher(entry) {
                ip_matchers.push(matcher);
            } else if let Some(host) = parse_authless_allowlist_host(entry) {
                dns_hosts.push(host);
            } else {
                warn!(
                    env = UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV,
                    value = entry,
                    "ignoring invalid unauthenticated public access allowlist entry"
                );
            }
        }

        dns_hosts.sort();
        dns_hosts.dedup();

        Self {
            inner: Arc::new(AuthlessAccessAllowlistInner {
                ip_matchers,
                dns_hosts,
                dns_cache: RwLock::new(HashMap::new()),
            }),
        }
    }

    pub(crate) fn is_configured(&self) -> bool {
        !self.inner.ip_matchers.is_empty() || !self.inner.dns_hosts.is_empty()
    }

    #[cfg(test)]
    async fn cache_host_for_test(&self, host: &str, ips: Vec<IpAddr>) {
        self.inner.dns_cache.write().await.insert(
            host.to_string(),
            CachedDnsAllowlistEntry {
                ips,
                expires_at: Instant::now() + AUTHLESS_ACCESS_ALLOWLIST_DNS_CACHE_TTL,
            },
        );
    }

    async fn allows_public_ip(&self, ip: IpAddr) -> bool {
        if self
            .inner
            .ip_matchers
            .iter()
            .any(|matcher| matcher.matches(ip))
        {
            return true;
        }

        let dns_hosts = self.inner.dns_hosts.clone();
        for host in dns_hosts {
            if self.dns_host_matches_ip(&host, ip).await {
                return true;
            }
        }

        false
    }

    async fn dns_host_matches_ip(&self, host: &str, ip: IpAddr) -> bool {
        if let Some(ips) = self.cached_dns_ips(host).await {
            return ips.contains(&ip);
        }

        let ips = self.resolve_dns_host(host).await;
        let ttl = if ips.is_empty() {
            AUTHLESS_ACCESS_ALLOWLIST_DNS_NEGATIVE_CACHE_TTL
        } else {
            AUTHLESS_ACCESS_ALLOWLIST_DNS_CACHE_TTL
        };
        self.inner.dns_cache.write().await.insert(
            host.to_string(),
            CachedDnsAllowlistEntry {
                ips: ips.clone(),
                expires_at: Instant::now() + ttl,
            },
        );
        ips.contains(&ip)
    }

    async fn cached_dns_ips(&self, host: &str) -> Option<Vec<IpAddr>> {
        let cache = self.inner.dns_cache.read().await;
        let entry = cache.get(host)?;
        if entry.expires_at > Instant::now() {
            Some(entry.ips.clone())
        } else {
            None
        }
    }

    async fn resolve_dns_host(&self, host: &str) -> Vec<IpAddr> {
        match tokio::net::lookup_host((host, 0)).await {
            Ok(addrs) => {
                let mut ips: Vec<IpAddr> = addrs.map(|addr| addr.ip()).collect();
                ips.sort();
                ips.dedup();
                ips
            }
            Err(error) => {
                warn!(
                    env = UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV,
                    host,
                    error = %error,
                    "failed to resolve unauthenticated public access allowlist host"
                );
                Vec::new()
            }
        }
    }
}

impl Default for AuthlessAccessAllowlist {
    fn default() -> Self {
        Self::parse("")
    }
}

impl AuthlessIpMatcher {
    fn matches(self, ip: IpAddr) -> bool {
        match self {
            Self::Exact(exact) => exact == ip,
            Self::Cidr(base, prefix) => cidr_contains(base, prefix, ip),
        }
    }
}

fn parse_authless_ip_matcher(raw: &str) -> Option<AuthlessIpMatcher> {
    let Some((ip, prefix)) = raw.split_once('/') else {
        return raw.parse::<IpAddr>().ok().map(AuthlessIpMatcher::Exact);
    };
    let ip = ip.trim().parse::<IpAddr>().ok()?;
    let prefix = prefix.trim().parse::<u8>().ok()?;
    match ip {
        IpAddr::V4(_) if prefix <= 32 => Some(AuthlessIpMatcher::Cidr(ip, prefix)),
        IpAddr::V6(_) if prefix <= 128 => Some(AuthlessIpMatcher::Cidr(ip, prefix)),
        _ => None,
    }
}

fn parse_authless_allowlist_host(raw: &str) -> Option<String> {
    let host = raw.trim().trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty()
        || host.len() > 253
        || host.contains("://")
        || host.contains('/')
        || host.contains('\\')
        || host.contains(':')
    {
        return None;
    }

    if host.split('.').all(valid_dns_label) {
        Some(host)
    } else {
        None
    }
}

fn valid_dns_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn cidr_contains(base: IpAddr, prefix: u8, ip: IpAddr) -> bool {
    match (base, ip) {
        (IpAddr::V4(base), IpAddr::V4(ip)) => {
            let mask = ipv4_mask(prefix);
            u32::from(base) & mask == u32::from(ip) & mask
        }
        (IpAddr::V6(base), IpAddr::V6(ip)) => {
            let mask = ipv6_mask(prefix);
            u128::from(base) & mask == u128::from(ip) & mask
        }
        _ => false,
    }
}

fn ipv4_mask(prefix: u8) -> u32 {
    if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    }
}

fn ipv6_mask(prefix: u8) -> u128 {
    if prefix == 0 {
        0
    } else {
        u128::MAX << (128 - prefix)
    }
}

impl AuthlessWebClientProofState {
    pub(crate) fn new() -> Self {
        let rng = SystemRandom::new();
        let mut secret = vec![0_u8; 32];
        if rng.fill(&mut secret).is_err() {
            secret = Id::new().0.into_bytes();
        }
        Self {
            secret: Arc::new(secret),
        }
    }

    fn issue(&self) -> AppResult<(String, String, u64)> {
        let mut nonce_bytes = [0_u8; 16];
        SystemRandom::new()
            .fill(&mut nonce_bytes)
            .map_err(|_| AppError::Repository("failed to create web client proof".into()))?;
        let nonce = hex_encode(&nonce_bytes);
        Ok(self.issue_for_nonce(nonce))
    }

    fn issue_for_nonce(&self, nonce: String) -> (String, String, u64) {
        let expires_at = unix_now() + AUTHLESS_WEB_CLIENT_TTL_SECONDS;
        let signature = self.sign(&nonce, expires_at);
        (
            nonce.clone(),
            format!("{nonce}.{expires_at}.{signature}"),
            expires_at,
        )
    }

    fn validate_headers(&self, headers: &HeaderMap, proof_override: Option<&str>) -> bool {
        let proof = proof_override.or_else(|| {
            headers
                .get(AUTHLESS_WEB_CLIENT_HEADER)
                .and_then(|value| value.to_str().ok())
        });
        let Some(proof) = proof else {
            return false;
        };
        let Some(cookie_nonce) = authless_cookie_nonce(headers) else {
            return false;
        };
        self.validate(proof, &cookie_nonce)
    }

    fn validate(&self, proof: &str, cookie_nonce: &str) -> bool {
        let mut parts = proof.split('.');
        let Some(nonce) = parts.next() else {
            return false;
        };
        let Some(expires_at) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
            return false;
        };
        let Some(signature) = parts.next() else {
            return false;
        };
        if parts.next().is_some() || nonce != cookie_nonce || expires_at < unix_now() {
            return false;
        }
        constant_time_eq(
            signature.as_bytes(),
            self.sign(nonce, expires_at).as_bytes(),
        )
    }

    // HMAC-SHA256 authless web-client signing is a documented signing contract; see helpers.rs.
    #[allow(clippy::disallowed_methods)]
    fn sign(&self, nonce: &str, expires_at: u64) -> String {
        let key = hmac::Key::new(hmac::HMAC_SHA256, &self.secret);
        let message = format!("scryer-authless-web-client:v1:{nonce}:{expires_at}");
        hex_encode(hmac::sign(&key, message.as_bytes()).as_ref())
    }
}

pub(crate) async fn authless_web_client_proof_handler(
    State(state): State<AuthlessWebClientProofRouteState>,
    request: Request<Body>,
) -> Response {
    let mut request = request;
    let local_trust = state.local_trust.snapshot();
    if local_trust.host_check_enabled() {
        fill_missing_host_from_authority(&mut request);
    }
    let (parts, _) = request.into_parts();
    let remote_addr = parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|connect_info| connect_info.0);
    let headers = parts.headers;
    let snapshot = state.auth_runtime.snapshot();

    if let AuthlessAccessDecision::Reject(reason) = authless_web_client_proof_decision(
        &snapshot,
        state.policy,
        &state.allowlist,
        &local_trust,
        &headers,
        remote_addr,
    )
    .await
    {
        if reason == AuthlessAccessRejectReason::HostNotAllowed {
            // With form login on, this is a remote browser that signs in as usual.
            if snapshot.effective_form_login_enabled {
                tracing::debug!("Authless web client proof unavailable: {reason}");
            } else {
                warn!("Rejecting authless web client proof request: {reason}");
            }
            let mut response = local_trust_host_refused_response();
            apply_authless_web_client_response_headers(&mut response);
            return response;
        }
        // A rejected proof is a routine access-control outcome, not an error:
        // the logged-out web client probes for authless (public) access on its
        // GraphQL requests and the server declines per policy; the client
        // handles the 403 gracefully. `AuthRequired` fires on every
        // unauthenticated request to a form-login instance, so keep it at debug
        // to avoid flooding logs. Rarer reasons (cross-site, missing/malformed
        // forwarding, non-local peer) stay at warn — they can signal a proxy
        // misconfiguration or cross-site probing worth noticing.
        if matches!(reason, AuthlessAccessRejectReason::AuthRequired) {
            tracing::debug!("Authless web client proof unavailable: {reason}");
        } else {
            warn!("Rejecting authless web client proof request: {reason}");
        }
        let mut response = (
            StatusCode::FORBIDDEN,
            Json(ErrorResponse::new(
                "Scryer web client proof is not available for this request".to_string(),
            )),
        )
            .into_response();
        apply_authless_web_client_response_headers(&mut response);
        return response;
    }

    let proof_result = authless_cookie_nonce(&headers)
        .map(|nonce| Ok(state.proof.issue_for_nonce(nonce)))
        .unwrap_or_else(|| state.proof.issue());

    match proof_result {
        Ok((nonce, proof, expires_at)) => {
            let mut response =
                Json(AuthlessWebClientProofResponse { proof, expires_at }).into_response();
            apply_authless_web_client_response_headers(&mut response);
            let cookie = authless_web_client_cookie(&nonce, &headers);
            if let Ok(value) = http::HeaderValue::from_str(&cookie) {
                response.headers_mut().append(header::SET_COOKIE, value);
            }
            response
        }
        Err(err) => {
            let mut response = map_app_error(err);
            apply_authless_web_client_response_headers(&mut response);
            response
        }
    }
}

async fn authless_web_client_proof_decision(
    snapshot: &scryer_interface::context::AuthRuntimeStateSnapshot,
    policy: AuthlessAccessPolicy,
    allowlist: &AuthlessAccessAllowlist,
    local_trust: &LocalTrustSnapshot,
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> AuthlessAccessDecision {
    if headers.contains_key(header::AUTHORIZATION) {
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::AuthorizationCredential);
    }

    if request_comes_from_plugin(headers) {
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PluginRequest);
    }

    if request_is_cross_site(headers) {
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::CrossSiteRequest);
    }

    let login_skippable =
        !snapshot.effective_form_login_enabled || snapshot.skip_login_for_local_ips;
    if login_skippable && !local_trust.allows_host(headers) {
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::HostNotAllowed);
    }

    if local_ip_bypass_active_with(snapshot, local_trust, headers, remote_addr)
        || device_session_active(local_trust, headers, remote_addr)
    {
        return AuthlessAccessDecision::Allow;
    }

    if snapshot.effective_form_login_enabled {
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::AuthRequired);
    }

    authless_access_decision_with_local_trust(
        snapshot,
        policy,
        allowlist,
        local_trust,
        headers,
        remote_addr,
    )
    .await
}

/// Whether a plugin of this instance sent the request. Such a request needs a
/// credential of its own: access without login is never given to a plugin.
pub(crate) fn request_comes_from_plugin(headers: &HeaderMap) -> bool {
    scryer_outbound_http::carries_plugin_request_marker(headers)
}

fn request_is_cross_site(headers: &HeaderMap) -> bool {
    headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("cross-site"))
}

fn authless_web_client_cookie(nonce: &str, headers: &HeaderMap) -> String {
    let mut cookie = format!(
        "{AUTHLESS_WEB_CLIENT_COOKIE}={nonce}; Path=/; Max-Age={AUTHLESS_WEB_CLIENT_TTL_SECONDS}; HttpOnly; SameSite=Strict"
    );
    if request_is_secure(headers) {
        cookie.push_str("; Secure");
    }
    cookie
}

fn apply_authless_web_client_response_headers(response: &mut Response) {
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        http::HeaderValue::from_static("no-store, max-age=0"),
    );
    response
        .headers_mut()
        .insert(header::PRAGMA, http::HeaderValue::from_static("no-cache"));
    response
        .headers_mut()
        .insert(header::EXPIRES, http::HeaderValue::from_static("0"));
}

fn request_is_secure(headers: &HeaderMap) -> bool {
    headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .map_or_default(|value| {
            value
                .split(',')
                .any(|proto| proto.trim().eq_ignore_ascii_case("https"))
        })
        || headers
            .get("forwarded")
            .and_then(|value| value.to_str().ok())
            .map_or_default(forwarded_header_has_https_proto)
}

fn forwarded_header_has_https_proto(value: &str) -> bool {
    value.split(',').any(|entry| {
        entry.split(';').any(|part| {
            let Some((name, value)) = part.split_once('=') else {
                return false;
            };
            name.trim().eq_ignore_ascii_case("proto")
                && value.trim_matches('"').trim().eq_ignore_ascii_case("https")
        })
    })
}

fn authless_cookie_nonce(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|part| part.trim().split_once('='))
        .find_map(|(name, value)| {
            let value = value.trim();
            (name == AUTHLESS_WEB_CLIENT_COOKIE && is_authless_cookie_nonce(value))
                .then(|| value.to_string())
        })
}

fn is_authless_cookie_nonce(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or_default(|duration| duration.as_secs())
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b)
        .fold(0_u8, |acc, (left, right)| acc | (left ^ right))
        == 0
}

#[derive(Clone, Debug)]
pub(crate) struct CorsConfig {
    pub(crate) allow_all: bool,
    pub(crate) allowed_origins: Vec<String>,
}

impl CorsConfig {
    pub(crate) fn from_env() -> Self {
        Self::from_env_for_mode(cfg!(debug_assertions))
    }

    fn from_env_for_mode(debug_assertions: bool) -> Self {
        let configured_origins = std::env::var(CORS_ALLOWED_ORIGINS_ENV).ok();
        let origins = match configured_origins {
            Some(raw) if debug_assertions => parse_cors_allowed_origins(&raw),
            Some(_) => {
                tracing::warn!(
                    env = CORS_ALLOWED_ORIGINS_ENV,
                    "ignoring CORS origins because CORS is dev-mode only"
                );
                Vec::new()
            }
            None => default_cors_allowed_origins_for_mode(debug_assertions),
        };

        Self {
            allow_all: false,
            allowed_origins: origins,
        }
    }

    fn is_allowed(&self, origin: &str) -> bool {
        if self.allow_all {
            return true;
        }
        self.allowed_origins.iter().any(|allowed| allowed == origin)
    }
}

fn parse_cors_allowed_origins(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .filter_map(cors_allowed_origin)
        .collect()
}

fn cors_allowed_origin(origin: &str) -> Option<String> {
    if matches!(origin.trim(), "*" | "http://*" | "https://*") {
        tracing::warn!(
            origin,
            "ignoring wildcard CORS Origin; configure exact origins instead"
        );
        return None;
    }

    canonical_origin(origin)
}

/// How long repeat rejections of one browser Origin log at debug after the
/// first warning. A page left open on a disallowed origin reconnects every
/// few seconds; one warning per origin per interval keeps the cause visible.
const WS_ORIGIN_REJECTION_WARN_INTERVAL: Duration = Duration::from_mins(10);
/// Origins are client-supplied, so the remembered set is bounded.
const WS_ORIGIN_REJECTION_LOG_CAPACITY: usize = 64;

#[derive(Debug, Default)]
struct OriginRejectionLog {
    last_warned: std::sync::Mutex<HashMap<String, Instant>>,
}

impl OriginRejectionLog {
    fn warning_due(&self, origin: &str, now: Instant) -> bool {
        let mut last_warned = self
            .last_warned
            .lock()
            .expect("origin rejection log lock must not be poisoned");
        if let Some(last) = last_warned.get(origin)
            && now.saturating_duration_since(*last) < WS_ORIGIN_REJECTION_WARN_INTERVAL
        {
            return false;
        }
        if last_warned.len() >= WS_ORIGIN_REJECTION_LOG_CAPACITY
            && !last_warned.contains_key(origin)
        {
            last_warned.retain(|_, last| {
                now.saturating_duration_since(*last) < WS_ORIGIN_REJECTION_WARN_INTERVAL
            });
            if last_warned.len() >= WS_ORIGIN_REJECTION_LOG_CAPACITY {
                last_warned.clear();
            }
        }
        last_warned.insert(origin.to_owned(), now);
        true
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct WebSocketOriginPolicy {
    allowed_origins: Vec<String>,
    rejection_log: Arc<OriginRejectionLog>,
}

impl WebSocketOriginPolicy {
    /// Whether a rejection of this request's Origin should log at warn rather
    /// than debug.
    pub(crate) fn rejection_warning_due(&self, headers: &HeaderMap, now: Instant) -> bool {
        let origin = headers
            .get(header::ORIGIN)
            .and_then(|value| value.to_str().ok())
            .map_or_default(str::trim);
        self.rejection_log.warning_due(origin, now)
    }

    pub(crate) fn from_env(cors: &CorsConfig) -> Self {
        Self::from_env_for_mode(cors, cfg!(debug_assertions))
    }

    fn from_env_for_mode(cors: &CorsConfig, debug_assertions: bool) -> Self {
        let origins = match std::env::var(WS_ALLOWED_ORIGINS_ENV) {
            Ok(raw) if debug_assertions => parse_websocket_allowed_origins(&raw),
            Ok(_) => {
                tracing::warn!(
                    env = WS_ALLOWED_ORIGINS_ENV,
                    "ignoring WebSocket origins because CORS is dev-mode only"
                );
                Vec::new()
            }
            Err(_) => cors
                .allowed_origins
                .iter()
                .filter_map(|origin| websocket_allowed_origin(origin))
                .collect(),
        };

        Self {
            allowed_origins: origins,
            rejection_log: Arc::default(),
        }
    }

    pub(crate) fn check(&self, headers: &HeaderMap) -> Result<(), String> {
        let Some(origin) = headers
            .get(header::ORIGIN)
            .and_then(|value| value.to_str().ok())
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            return Ok(());
        };

        let Some(origin) = websocket_allowed_origin(origin) else {
            return Err("invalid WebSocket Origin".to_string());
        };

        if request_is_same_origin(headers, &origin)
            || self
                .allowed_origins
                .iter()
                .any(|allowed| allowed == &origin)
        {
            return Ok(());
        }

        Err(format!("WebSocket Origin is not allowed: {origin}"))
    }
}

fn parse_websocket_allowed_origins(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .filter_map(websocket_allowed_origin)
        .collect()
}

fn websocket_allowed_origin(origin: &str) -> Option<String> {
    if matches!(origin.trim(), "*" | "http://*" | "https://*") {
        tracing::warn!(
            origin,
            "ignoring wildcard WebSocket Origin; configure exact origins instead"
        );
        return None;
    }
    canonical_origin(origin)
}

fn request_is_same_origin(headers: &HeaderMap, origin: &str) -> bool {
    let Some((origin_scheme, origin_authority)) = split_origin(origin) else {
        return false;
    };
    let Some(request_authority) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .map(normalize_authority)
        .filter(|value| !value.is_empty())
    else {
        return false;
    };
    if origin_authority != request_authority {
        return false;
    }

    forwarded_proto(headers)
        .is_none_or(|proto| origin_scheme_matches_forwarded_proto(&origin_scheme, &proto))
}

fn split_origin(origin: &str) -> Option<(String, String)> {
    let (scheme, authority) = origin.split_once("://")?;
    Some((scheme.to_ascii_lowercase(), normalize_authority(authority)))
}

fn normalize_authority(authority: &str) -> String {
    authority.trim().trim_end_matches('.').to_ascii_lowercase()
}

/// The value the outermost proxy gave for `header`, or without that header
/// for `parameter` of `Forwarded`. Text that is no address stays none.
fn forwarded_value(headers: &HeaderMap, header: &str, parameter: &str) -> Option<String> {
    let first = |name: &str| {
        let value = String::from_utf8_lossy(headers.get(name)?.as_bytes());
        Some(value.split(',').next()?.trim().to_string())
    };
    first(header).or_else(|| {
        first("forwarded")?.split(';').find_map(|part| {
            let (name, value) = part.split_once('=')?;
            name.trim()
                .eq_ignore_ascii_case(parameter)
                .then(|| value.trim().trim_matches('"').to_string())
        })
    })
}

fn forwarded_proto(headers: &HeaderMap) -> Option<String> {
    headers
        .get(X_FORWARDED_PROTO)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
}

fn origin_scheme_matches_forwarded_proto(origin_scheme: &str, forwarded_proto: &str) -> bool {
    matches!(
        (origin_scheme, forwarded_proto),
        ("http", "http") | ("http", "ws") | ("https", "https") | ("https", "wss")
    )
}

fn default_cors_allowed_origins_for_mode(debug_assertions: bool) -> Vec<String> {
    let mut origins = if debug_assertions {
        vec![
            "http://localhost:3000".to_string(),
            "http://127.0.0.1:3000".to_string(),
            "http://0.0.0.0:3000".to_string(),
            "http://host.docker.internal:3000".to_string(),
            "http://nodejs:3000".to_string(),
        ]
    } else {
        Vec::new()
    };

    if debug_assertions
        && let Ok(web_ui_url) = std::env::var(WEB_UI_URL_ENV)
        && let Some(web_ui_origin) = canonical_origin(&web_ui_url)
    {
        push_origin_if_missing(&mut origins, web_ui_origin.clone());
        add_docker_loopback_aliases(&web_ui_origin, &mut origins);
    }

    origins
}

fn push_origin_if_missing(origins: &mut Vec<String>, candidate: String) {
    if !origins.iter().any(|origin| origin == &candidate) {
        origins.push(candidate);
    }
}

fn canonical_origin(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    if matches!(trimmed, "*" | "http://*" | "https://*") {
        return None;
    }

    let uri = trimmed.parse::<Uri>().ok()?;
    let scheme = uri.scheme_str()?;
    let authority = uri.authority()?;
    Some(format!("{scheme}://{authority}"))
}

fn add_docker_loopback_aliases(origin: &str, origins: &mut Vec<String>) {
    let Ok(uri) = origin.parse::<Uri>() else {
        return;
    };
    let Some(scheme) = uri.scheme_str() else {
        return;
    };
    let Some(authority) = uri.authority() else {
        return;
    };

    let host = authority.host();
    let port = authority.port_u16();
    if !matches!(
        host,
        "localhost" | "127.0.0.1" | "0.0.0.0" | "host.docker.internal" | "nodejs"
    ) {
        return;
    }

    for alias in [
        "localhost",
        "127.0.0.1",
        "0.0.0.0",
        "host.docker.internal",
        "nodejs",
    ] {
        let authority = match port {
            Some(port) => format!("{alias}:{port}"),
            None => alias.to_string(),
        };
        push_origin_if_missing(origins, format!("{scheme}://{authority}"));
    }
}

pub(crate) async fn cors_handler(
    request: Request<Body>,
    next: Next,
    policy: CorsConfig,
) -> Response {
    let origin = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let requested_headers = request
        .headers()
        .get(header::ACCESS_CONTROL_REQUEST_HEADERS)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);

    if request.method() == Method::OPTIONS && origin.as_deref().is_some() {
        let origin = origin.expect("checked above");
        if !policy.is_allowed(&origin) {
            return StatusCode::FORBIDDEN.into_response();
        }

        let mut response = StatusCode::NO_CONTENT.into_response();
        apply_cors_headers(
            response.headers_mut(),
            &origin,
            requested_headers.as_deref(),
        );
        return response;
    }

    let mut response = next.run(request).await;
    if let Some(origin) = origin
        && policy.is_allowed(&origin)
    {
        apply_cors_headers(
            response.headers_mut(),
            &origin,
            requested_headers.as_deref(),
        );
    }

    response
}

pub(crate) fn apply_cors_headers(
    headers: &mut http::HeaderMap,
    origin: &str,
    requested_headers: Option<&str>,
) {
    use http::HeaderValue;

    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_str(origin).unwrap_or_else(|_| HeaderValue::from_static("")),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, PUT, PATCH, DELETE, OPTIONS"),
    );

    let mut allow_headers = "Content-Type, Authorization, X-Scryer-Language".to_string();
    if let Some(requested_headers) = requested_headers {
        let requested_headers = requested_headers.trim();
        if !requested_headers.is_empty() {
            allow_headers = format!("{}, {}", allow_headers, requested_headers);
        }
    }
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_str(&allow_headers).unwrap_or_else(|_| {
            HeaderValue::from_static("Content-Type, Authorization, X-Scryer-Language")
        }),
    );
    headers.insert(header::VARY, HeaderValue::from_static("Origin"));
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
        HeaderValue::from_static("true"),
    );
    headers.insert(
        header::ACCESS_CONTROL_MAX_AGE,
        HeaderValue::from_static("86400"),
    );
}

pub(crate) async fn index_page() -> impl IntoResponse {
    let web_url =
        std::env::var("SCRYER_WEB_UI_URL").unwrap_or_else(|_| "http://127.0.0.1:3000".to_string());
    let base_path = BasePath::from_env();
    let graphql_url = base_path.join("/graphql");
    Html(format!(
        r#"
<!doctype html>
<html>
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>scryer</title>
    <style>
      :root {{
        color-scheme: dark;
      }}
      body {{
        margin: 0;
        min-height: 100vh;
        font-family: Inter, system-ui, -apple-system, Segoe UI, Roboto, Helvetica, Arial, sans-serif;
        background: #0f1224;
        color: #e6edff;
        display: grid;
        place-items: center;
      }}
      main {{
        width: min(780px, 100% - 2rem);
      }}
      a {{
        color: #9fb2ff;
      }}
    </style>
  </head>
  <body>
    <main>
      <h1>scryer web UI</h1>
      <p>The SPA has moved to Next.js.</p>
      <p>
        Start the web app in <code>apps/scryer-web</code> and open
        <a href="{web_url}">{web_url}</a>.
      </p>
      <p>
        Backend endpoint: <code>{graphql_url}</code> is still served by this service.
      </p>
    </main>
  </body>
</html>
    "#,
    ))
}

pub(crate) async fn graphql_ws_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    ws: WebSocketUpgrade,
) -> Response {
    if WebSocketProtocols::negotiate(&&headers).is_none() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let schema = state.schema.clone();
    let app = state.app.clone();
    let rate_limiter = state.rate_limiter.clone();
    let rate_limit_provenance = rate_limit_provenance(&headers, remote_addr, &rate_limiter);
    let auth_runtime = state.auth_runtime.clone();
    let auth_snapshot = auth_runtime.snapshot();
    let auth_enabled = auth_snapshot.effective_form_login_enabled;
    let local_trust = LocalTrustContext::from_app(&state.app).snapshot();
    let local_bypass_active =
        local_ip_bypass_active_with(&auth_snapshot, &local_trust, &headers, Some(remote_addr))
            || device_session_active(&local_trust, &headers, Some(remote_addr));
    let connection_epoch = auth_snapshot.epoch;
    // Subscribed before the upgrade, so an invalidation that lands while the
    // connection is being set up still closes it.
    let auth_epoch = auth_runtime.subscribe_epoch();
    // Noted before any user or permission is read, so a revocation that lands
    // while this connection resolves its user still closes it.
    let user_revocation_mark = auth_runtime.user_revocation_mark();
    if let Err(error) = state.ws_origin_policy.check(&headers) {
        if state
            .ws_origin_policy
            .rejection_warning_due(&headers, Instant::now())
        {
            tracing::warn!(
                remote_addr = %remote_addr,
                error = %error,
                "rejecting GraphQL WebSocket connection because browser Origin is not allowed; repeats from this Origin log at debug for 10 minutes"
            );
        } else {
            tracing::debug!(
                remote_addr = %remote_addr,
                error = %error,
                "rejecting GraphQL WebSocket connection because browser Origin is not allowed"
            );
        }
        return (StatusCode::FORBIDDEN, error).into_response();
    }
    if authorization_token_from_headers(&headers)
        .ok()
        .flatten()
        .is_some_and(is_api_key_credential)
    {
        return (
            StatusCode::UNAUTHORIZED,
            "API keys are not supported for WebSocket connections",
        )
            .into_response();
    }

    let initial_actor = match resolve_actor(&state, &headers, Some(remote_addr)).await {
        Ok(actor) => actor,
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
            return oauth_access_revoked_http_response();
        }
        Err(error) => {
            tracing::error!(error = %error, "failed to resolve GraphQL WebSocket actor");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let authless_proof_required = initial_actor
        .as_ref()
        .is_some_and(ResolvedActor::requires_authless_web_client_proof);
    let connection_context = graphql_websocket_log_context(
        if authless_proof_required {
            None
        } else {
            initial_actor.as_ref()
        },
        request_client_ip(&headers, Some(remote_addr)).unwrap_or(remote_addr.ip()),
    );
    let connection_context = Arc::new(StdRwLock::new(connection_context));
    let connection_span = context_span(
        connection_context
            .read()
            .expect("connection log context lock must not be poisoned")
            .clone(),
    );
    // Authentication markers come only from connection_init. Initial data is merged,
    // so inserting browser privileges here would survive explorer restrictions.
    let initial_data = graphql_ws_connection_data(connection_epoch, None, None);
    let oauth_session = Arc::new(StdRwLock::new(if authless_proof_required {
        None
    } else {
        initial_actor
            .as_ref()
            .and_then(ResolvedActor::oauth_session)
    }));
    let rate_limit_user_id = Arc::new(StdRwLock::new(
        initial_actor.as_ref().map(|actor| actor.user.id.clone()),
    ));
    let authless_web_client_proof = state.authless_web_client_proof.clone();
    let ws_headers = headers.clone();
    let connection_span_for_init = connection_span.clone();
    let connection_context_for_init = connection_context.clone();
    let oauth_session_for_init = oauth_session.clone();
    let rate_limit_user_id_for_init = rate_limit_user_id.clone();
    let (explorer_sender, explorer_session) = tokio::sync::watch::channel(None);
    let (user_revocation_sender, user_revocation) = tokio::sync::watch::channel(None);
    let (session_end_sender, session_end) = tokio::sync::watch::channel(None);
    let auth_runtime_for_init = auth_runtime.clone();

    ws.max_message_size(GRAPHQL_MAX_MESSAGE_BYTES)
        .max_frame_size(GRAPHQL_MAX_MESSAGE_BYTES)
        .protocols(ALL_WEBSOCKET_PROTOCOLS)
        .on_upgrade(move |stream| async move {
            let restore = app.restore_coordinator().clone();
            let Ok(_admission) = restore.admit_request().await else {
                return;
            };
            // Held for the whole connection: every exit path drops this future, so the live
            // gauge is balanced even when the connection dies without a clean close.
            let _ws_connection = crate::http_metrics::WsConnectionGuard::accept();
            let app_for_init = app.clone();
            let initial_actor = initial_actor.clone();
            let proof_state = authless_web_client_proof.clone();
            let headers_for_init = ws_headers.clone();
            let connection_span_for_init = connection_span_for_init.clone();
            let connection_context_for_init = connection_context_for_init.clone();
            let oauth_session_for_init = oauth_session_for_init.clone();
            let rate_limit_user_id_for_init = rate_limit_user_id_for_init.clone();
            let rate_limiter = rate_limiter.clone();
            let executor = ContextualGraphqlExecutor::new(ContextualGraphqlExecutorConfig {
                explorer_session: explorer_session.clone(),
                schema,
                app: app.clone(),
                connection_context: connection_context.clone(),
                oauth_session,
                rate_limit_user_id,
                rate_limiter,
                rate_limit_provenance,
            });
            let sign_in_failed = tokio_util::sync::CancellationToken::new();
            let sign_in_failed_for_init = sign_in_failed.clone();
            // The browser Origin was checked before the upgrade, by the one policy
            // the operator configures.
            let options = WebSocketOptions::default()
                .origin_policy(OriginPolicy::any())
                .keepalive_interval(None)
                .write_timeout(None)
                .max_frame_size(GRAPHQL_MAX_MESSAGE_BYTES)
                .max_operations(GRAPHQL_MAX_WS_OPERATIONS)
                .on_connection_init(move |value: graphql_turbo::Value| {
                    let connection_span = connection_span_for_init.clone();
                    let connection_context = connection_context_for_init.clone();
                    let oauth_session = oauth_session_for_init.clone();
                    let rate_limit_user_id = rate_limit_user_id_for_init.clone();
                    let app_for_init = app_for_init.clone();
                    let initial_actor = initial_actor.clone();
                    let proof_state = proof_state.clone();
                    let headers_for_init = headers_for_init.clone();
                    let explorer_sender = explorer_sender.clone();
                    let user_revocation_sender = user_revocation_sender.clone();
                    let session_end_sender = session_end_sender.clone();
                    let auth_runtime = auth_runtime_for_init.clone();
                    let sign_in_failed = sign_in_failed_for_init.clone();
                    async move {
                        let value = value.into_json()?;
                        let auth_value = value.get("Authorization").and_then(|v| v.as_str());
                        let proof_value = value
                            .get("authlessWebClientProof")
                            .or_else(|| value.get("X-Scryer-Web-Client"))
                            .and_then(|v| v.as_str());
                        let actor = resolve_ws_connection_init_actor(
                            &app_for_init,
                            WsConnectionInitActorRequest {
                                auth_enabled,
                                local_bypass_active,
                                initial_actor,
                                auth_value,
                                authless_proof_required,
                                proof_state: &proof_state,
                                headers: &headers_for_init,
                                proof_value,
                            },
                        )
                        .await;
                        let mut actor = match actor {
                            Ok(actor) => actor,
                            Err(error) => {
                                return Err(refuse_ws_sign_in(error, &sign_in_failed).await);
                            }
                        };
                        // Read here: the API explorer below replaces the claims.
                        let session_ends_at = actor
                            .as_ref()
                            .and_then(|actor| actor.token_claims.connection_ends_at());
                        if let Some(value) = value.get(api_explorer::HEADER) {
                            let mode =
                                api_explorer::AccessMode::parse(value.as_str().unwrap_or(""))
                                    .map_err(to_gql_error)?;
                            if mode == api_explorer::AccessMode::ApiKey {
                                return Err(to_gql_error(AppError::unauthorized_reason(
                                    crate::error_reasons::HttpReason::WebsocketApiKeyUnsupported,
                                    "API keys are not supported for WebSocket connections",
                                )));
                            }
                            let actor = actor.as_mut().ok_or_else(|| {
                                to_gql_error(AppError::unauthorized_reason(
                                    crate::error_reasons::HttpReason::ApiExplorerWebSessionRequired,
                                    "API explorer requires a web session",
                                ))
                            })?;
                            let original = actor.clone();
                            api_explorer::masquerade(&app_for_init, actor, mode)
                                .await
                                .map_err(to_gql_error)?;
                            let _ = explorer_sender.send(Some(original));
                        }
                        *oauth_session
                            .write()
                            .expect("OAuth session lock must not be poisoned") =
                            actor.as_ref().and_then(ResolvedActor::oauth_session);
                        *rate_limit_user_id
                            .write()
                            .expect("rate limit user lock must not be poisoned") =
                            actor.as_ref().map(|actor| actor.user.id.clone());
                        if let Some(actor) = actor.as_ref() {
                            let mut updated_context = connection_context
                                .read()
                                .expect("connection log context lock must not be poisoned")
                                .clone();
                            updated_context.actor = Some(actor_log_context(actor));
                            *connection_context
                                .write()
                                .expect("connection log context lock must not be poisoned") =
                                updated_context.clone();
                            update_context(&connection_span, updated_context);
                        }
                        let revocation = actor.as_ref().map(|actor| {
                            auth_runtime.watch_user_revocation(&actor.user.id, user_revocation_mark)
                        });
                        user_revocation_sender.send_replace(revocation.clone());
                        session_end_sender.send_replace(session_ends_at);
                        Ok(graphql_ws_connection_data(
                            connection_epoch,
                            actor,
                            revocation,
                        ))
                    }
                });
            let Ok(accepted) = options.accept(&RequestHead::new("GET", "", &ws_headers)) else {
                return;
            };
            let connection = WebSocketConnection::new(executor, accepted)
                .request_options(&graphql_request_options())
                .connection_data(initial_data)
                .serve(graphql_ws_transport::transport(stream), &Runtime::tokio())
                .instrument(connection_span);
            tokio::select! {
                biased;
                _ = restore.shutdown_workers.cancelled() => {}
                _ = connection => {}
                _ = api_explorer::until_revoked(app, explorer_session) => {}
                // Every operation on a connection from an older auth epoch is
                // refused, so the connection is closed and the client
                // reconnects with fresh credentials instead of resubscribing
                // on it forever.
                _ = until_auth_epoch_moves_past(auth_epoch, connection_epoch) => {}
                // A permission change or deletion of this connection's user
                // closes only that user's connections the same way.
                _ = until_connection_user_revoked(user_revocation) => {}
                // The session this connection was opened with has expired. A
                // client that renewed its session connects again with it.
                _ = until_session_ends(session_end, chrono::Utc::now) => {}
                // Not a refusal: the socket ends without a close code and the
                // client connects again.
                _ = sign_in_failed.cancelled() => {}
            }
        })
}

/// Resolves once the user this connection authenticated as is revoked. Never
/// resolves before connection_init names a user, or for a connection without
/// one.
async fn until_connection_user_revoked(
    mut revocation: tokio::sync::watch::Receiver<Option<UserRevocationWatch>>,
) {
    let watch = match revocation.wait_for(Option::is_some).await {
        Ok(watch) => watch.clone(),
        Err(_) => None,
    };
    match watch {
        Some(watch) => watch.until_revoked().await,
        None => std::future::pending::<()>().await,
    }
}

/// How long a connection waits before it reads the clock again. Timers may
/// stand still while the machine sleeps; the clock does not.
const SESSION_END_RECHECK: Duration = Duration::from_mins(15);

/// Resolves once `now` reaches the time, in Unix seconds, at which this
/// connection's session ends. Never resolves before connection_init names a
/// time, or for a connection without one.
async fn until_session_ends(
    mut ends_at: tokio::sync::watch::Receiver<Option<i64>>,
    now: impl Fn() -> chrono::DateTime<chrono::Utc>,
) {
    let ends_at = match ends_at.wait_for(Option::is_some).await {
        Ok(ends_at) => *ends_at,
        Err(_) => None,
    };
    let Some(ends_at) = ends_at else {
        return std::future::pending().await;
    };
    // The clock is read in whole seconds, rounded down, so this never ends early.
    while let Ok(left) = u64::try_from(ends_at.saturating_sub(now().timestamp()))
        && left > 0
    {
        tokio::time::sleep(Duration::from_secs(left).min(SESSION_END_RECHECK)).await;
    }
}

/// Resolves once the auth epoch differs from `connection_epoch`. Never
/// resolves if the epoch sender is gone.
async fn until_auth_epoch_moves_past(
    mut auth_epoch: tokio::sync::watch::Receiver<u64>,
    connection_epoch: u64,
) {
    if auth_epoch
        .wait_for(|epoch| *epoch != connection_epoch)
        .await
        .is_err()
    {
        std::future::pending::<()>().await;
    }
}

#[derive(Clone)]
struct ContextualGraphqlExecutor {
    explorer_session: tokio::sync::watch::Receiver<Option<ResolvedActor>>,
    schema: scryer_interface::ApiSchema,
    app: AppUseCase,
    connection_context: Arc<StdRwLock<LogContext>>,
    oauth_session: Arc<StdRwLock<Option<OAuthActorSession>>>,
    rate_limit_user_id: Arc<StdRwLock<Option<String>>>,
    rate_limiter: ScryerRateLimiter,
    rate_limit_provenance: RateLimitProvenance,
}

struct ContextualGraphqlExecutorConfig {
    explorer_session: tokio::sync::watch::Receiver<Option<ResolvedActor>>,
    schema: scryer_interface::ApiSchema,
    app: AppUseCase,
    connection_context: Arc<StdRwLock<LogContext>>,
    oauth_session: Arc<StdRwLock<Option<OAuthActorSession>>>,
    rate_limit_user_id: Arc<StdRwLock<Option<String>>>,
    rate_limiter: ScryerRateLimiter,
    rate_limit_provenance: RateLimitProvenance,
}

impl ContextualGraphqlExecutor {
    fn new(config: ContextualGraphqlExecutorConfig) -> Self {
        Self {
            explorer_session: config.explorer_session,
            schema: config.schema,
            app: config.app,
            connection_context: config.connection_context,
            oauth_session: config.oauth_session,
            rate_limit_user_id: config.rate_limit_user_id,
            rate_limiter: config.rate_limiter,
            rate_limit_provenance: config.rate_limit_provenance,
        }
    }

    fn operation_context(&self, request: &GraphQLRequest) -> LogContext {
        let mut context = self
            .connection_context
            .read()
            .expect("connection log context lock must not be poisoned")
            .clone();
        let (operation_name, operation_type) = graphql_request_operation_metadata(request);
        if let Some(request_context) = context.request.as_mut() {
            request_context.operation_name = operation_name;
            request_context.operation_type = operation_type;
        }
        context
    }
}

fn login_attempt_limiter(
    rate_limiter: ScryerRateLimiter,
    rate_limit_key: RateLimitKey,
) -> LoginAttemptLimiter {
    let check_limiter = rate_limiter.clone();
    let check_key = rate_limit_key.clone();
    let record_limiter = rate_limiter.clone();
    let record_key = rate_limit_key;
    LoginAttemptLimiter::new(
        move |principal| {
            check_limiter
                .check_login_principal(&check_key, principal)
                .map_err(|decision| rate_limited_graphql_error(&decision))
        },
        move |principal| record_limiter.record_login_principal_failure(&record_key, principal),
        move |principal| rate_limiter.clear_login_principal_failures(principal),
    )
}

fn check_graphql_request_rate_limits(
    rate_limiter: &ScryerRateLimiter,
    rate_limit_key: &RateLimitKey,
    request: &GraphQLRequest,
    authentication: &AuthenticationRequestAnalysis,
) -> Result<(), RateLimitDecision> {
    let class = graphql_request_rate_limit_class(request, authentication);
    let cells = if class == GraphqlRateLimitClass::Search {
        graphql_search_cost(request)
    } else {
        1
    };
    rate_limiter.check_graphql_cells(class, cells, rate_limit_key)?;
    if let Some(principal) = authentication.principal() {
        rate_limiter.check_login_principal(rate_limit_key, principal)?;
    }
    Ok(())
}

fn graphql_request_rate_limit_class(
    request: &GraphQLRequest,
    authentication: &AuthenticationRequestAnalysis,
) -> GraphqlRateLimitClass {
    // A request in which no authentication field was found is metered under
    // its ordinary class.
    authentication
        .class()
        .unwrap_or_else(|| classify_graphql_request(request))
}

impl Executor for ContextualGraphqlExecutor {
    fn execute(&self, request: GraphQLRequest) -> impl Future<Output = GraphQLResponse> + Send {
        let span = context_span(self.operation_context(&request));
        let schema = self.schema.clone();
        let app = self.app.clone();
        let oauth_session = self.oauth_session.clone();
        let explorer_session = self.explorer_session.clone();
        let rate_limiter = self.rate_limiter.clone();
        let rate_limit_user_id = self
            .rate_limit_user_id
            .read()
            .expect("rate limit user lock must not be poisoned")
            .clone();
        let rate_limit_key = self
            .rate_limit_provenance
            .key(rate_limit_user_id.as_deref());
        async move {
            let authentication = analyze_authentication_request(&request);
            if let Err(decision) = check_graphql_request_rate_limits(
                &rate_limiter,
                &rate_limit_key,
                &request,
                &authentication,
            ) {
                return rate_limited_graphql_single_response(&decision);
            }
            if let Some(refusal) = authentication_refusal(&authentication) {
                return refusal;
            }
            if validate_ws_oauth_session(&app, &oauth_session)
                .await
                .is_err()
                || api_explorer::validate_session(&app, &explorer_session)
                    .await
                    .is_err()
            {
                return oauth_access_revoked_response();
            }
            schema
                .execute(request.data(login_attempt_limiter(rate_limiter, rate_limit_key)))
                .await
        }
        .instrument(span)
    }

    fn execute_stream(
        &self,
        request: GraphQLRequest,
        session_data: Option<Arc<Data>>,
    ) -> BoxStream<'static, GraphQLResponse> {
        let span = context_span(self.operation_context(&request));
        let rate_limit_user_id = self
            .rate_limit_user_id
            .read()
            .expect("rate limit user lock must not be poisoned")
            .clone();
        let authentication = analyze_authentication_request(&request);
        let rate_limit_key = self
            .rate_limit_provenance
            .key(rate_limit_user_id.as_deref());
        if let Err(decision) = check_graphql_request_rate_limits(
            &self.rate_limiter,
            &rate_limit_key,
            &request,
            &authentication,
        ) {
            return Box::pin(stream::once(async move {
                rate_limited_graphql_single_response(&decision)
            }));
        }
        if let Some(refusal) = authentication_refusal(&authentication) {
            return Box::pin(stream::once(async move { refusal }));
        }
        let request = request.data(login_attempt_limiter(
            self.rate_limiter.clone(),
            rate_limit_key,
        ));
        let app = self.app.clone();
        let oauth_session = self.oauth_session.clone();
        let explorer_session = self.explorer_session.clone();
        Box::pin(ContextualGraphqlResponseStream {
            inner: Box::pin(stream::unfold(
                (
                    true,
                    Executor::execute_stream(&self.schema, request, session_data),
                    app,
                    oauth_session,
                    explorer_session,
                ),
                |(active, mut inner, app, oauth_session, explorer_session)| async move {
                    if !active
                        || validate_ws_oauth_session(&app, &oauth_session)
                            .await
                            .is_err()
                        || api_explorer::validate_session(&app, &explorer_session)
                            .await
                            .is_err()
                    {
                        return active.then_some((
                            oauth_access_revoked_response(),
                            (false, inner, app, oauth_session, explorer_session),
                        ));
                    }

                    let response = inner.next().await?;
                    let response = if validate_ws_oauth_session(&app, &oauth_session)
                        .await
                        .is_ok()
                        && api_explorer::validate_session(&app, &explorer_session)
                            .await
                            .is_ok()
                    {
                        response
                    } else {
                        oauth_access_revoked_response()
                    };
                    let keep_active = !response_has_error_code(
                        &response,
                        GraphqlErrorCode::AuthenticationRequired,
                    );
                    Some((
                        response,
                        (keep_active, inner, app, oauth_session, explorer_session),
                    ))
                },
            )),
            span,
        })
    }
}

async fn validate_ws_oauth_session(
    app: &AppUseCase,
    oauth_session: &Arc<StdRwLock<Option<OAuthActorSession>>>,
) -> AppResult<()> {
    let oauth_session = oauth_session
        .read()
        .expect("OAuth session lock must not be poisoned")
        .clone();
    if let Some(oauth_session) = oauth_session {
        app.recheck_oauth_caller(&oauth_session.client_id, &oauth_session.grant_id)
            .await?;
    }
    Ok(())
}

fn oauth_access_revoked_response() -> GraphQLResponse {
    let mut extensions = ErrorExtensionValues::default();
    extensions.set("code", GraphqlErrorCode::AuthenticationRequired.code());
    let mut error = ServerError::new("OAuth access is no longer authorized", None);
    *error.extensions_mut() = extensions;
    GraphQLResponse::from_errors(vec![error])
}

fn oauth_access_revoked_graphql_response() -> Response {
    let batch = graphql_turbo::BatchResponse::Single(oauth_access_revoked_response());
    let body = scryer_codec::json::to_vec(&batch).unwrap_or_else(|_| b"{}".to_vec());
    Response::builder()
        .status(StatusCode::UNAUTHORIZED)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

fn api_key_unauthorized_graphql_response() -> Response {
    let mut extensions = ErrorExtensionValues::default();
    extensions.set("code", GraphqlErrorCode::AuthenticationRequired.code());
    let mut error = ServerError::new("API key is invalid or no longer authorized", None);
    *error.extensions_mut() = extensions;
    let batch = graphql_turbo::BatchResponse::Single(GraphQLResponse::from_errors(vec![error]));
    let body = scryer_codec::json::to_vec(&batch).unwrap_or_else(|_| b"{}".to_vec());
    Response::builder()
        .status(StatusCode::UNAUTHORIZED)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

fn rate_limited_graphql_http_response(decision: &crate::rate_limit::RateLimitDecision) -> Response {
    let batch_response = rate_limited_graphql_response(decision);
    let body = scryer_codec::json::to_vec(&batch_response).unwrap_or_else(|_| b"{}".to_vec());
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

/// The answer to a request whose operation must not run: authentication beside
/// other fields, or an operation too large to tell.
fn authentication_refusal(analysis: &AuthenticationRequestAnalysis) -> Option<GraphQLResponse> {
    match analysis.verdict() {
        crate::rate_limit::AuthenticationVerdict::Proceed => None,
        crate::rate_limit::AuthenticationVerdict::Refuse => {
            Some(authentication_mutation_single_field_response())
        }
    }
}

fn authentication_mutation_single_field_response() -> GraphQLResponse {
    let mut extensions = ErrorExtensionValues::default();
    extensions.set(
        "code",
        GraphqlErrorCode::AuthenticationMutationSingleFieldRequired.code(),
    );
    let mut error = ServerError::new(
        "authentication-sensitive mutations must contain exactly one top-level field",
        None,
    );
    *error.extensions_mut() = extensions;
    GraphQLResponse::from_errors(vec![error])
}

fn authentication_refusal_http_response(refusal: GraphQLResponse) -> Response {
    let batch = graphql_turbo::BatchResponse::Single(refusal);
    let body = scryer_codec::json::to_vec(&batch).unwrap_or_else(|_| b"{}".to_vec());
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

fn oauth_access_revoked_http_response() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(ErrorResponse::new(
            "OAuth access is no longer authorized".to_string(),
        )),
    )
        .into_response()
}

struct ContextualGraphqlResponseStream {
    inner: BoxStream<'static, GraphQLResponse>,
    span: tracing::Span,
}

impl Stream for ContextualGraphqlResponseStream {
    type Item = GraphQLResponse;

    fn poll_next(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        this.span.in_scope(|| this.inner.as_mut().poll_next(cx))
    }
}

#[derive(Clone)]
pub(crate) struct AuthState {
    pub(crate) app: AppUseCase,
    pub(crate) schema: scryer_interface::ApiSchema,
    pub(crate) auth_runtime: AuthRuntimeStateHandle,
    pub(crate) rate_limiter: ScryerRateLimiter,
    pub(crate) ws_origin_policy: WebSocketOriginPolicy,
    pub(crate) list_account_origin_policy: crate::list_account_origin::ListAccountOriginPolicy,
    pub(crate) authless_web_client_proof: AuthlessWebClientProofState,
}

/// Which kinds of top-level fields one GraphQL request selects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RestoreRequestShape {
    /// Selects restore control or sign-in fields, which bypass ordinary admission.
    control: bool,
    /// Selects ordinary application fields, which hold an admission lease.
    ordinary: bool,
    /// Selects the compatibility apply operation, which waits in-request for
    /// a drain that itself waits for every ordinary admission lease.
    waits_for_drain: bool,
}

impl RestoreRequestShape {
    fn merge(self, other: Self) -> Self {
        Self {
            control: self.control || other.control,
            ordinary: self.ordinary || other.ordinary,
            waits_for_drain: self.waits_for_drain || other.waits_for_drain,
        }
    }
}

/// Classifies the selected operation's top-level fields through aliases and
/// fragments. `None` means the request cannot be classified (it does not
/// parse, names no single operation, or exceeds the analysis bounds); the
/// schema refuses such requests itself when they reach normal execution.
fn restore_control_request(request: &GraphQLRequest) -> Option<RestoreRequestShape> {
    use graphql_turbo::parser::types::{OperationType, Selection, SelectionSet};
    let document = graphql_turbo::parser::parse_query(&request.query).ok()?;
    let selected = match request.operation_name.as_deref() {
        Some(name) => document
            .operations
            .iter()
            .find(|(n, _)| n.is_some_and(|n| n.as_str() == name)),
        None => {
            let mut operations = document.operations.iter();
            let first = operations.next();
            if operations.next().is_some() {
                return None;
            }
            first
        }
    };
    let (_, operation) = selected?;
    if operation.node.ty == OperationType::Subscription {
        return Some(RestoreRequestShape {
            ordinary: true,
            ..RestoreRequestShape::default()
        });
    }
    fn allowed(
        set: &SelectionSet,
        document: &graphql_turbo::parser::types::ExecutableDocument,
        depth: usize,
        remaining: &mut usize,
    ) -> Option<RestoreRequestShape> {
        if depth > 32 || set.items.is_empty() {
            return None;
        }
        let mut shape = RestoreRequestShape::default();
        for item in &set.items {
            *remaining = remaining.checked_sub(1)?;
            let current = match &item.node {
                Selection::Field(field) => {
                    let name = field.node.name.node.as_str();
                    let control = matches!(
                        name,
                        "restoreStatus"
                            | "startInspectRestoreBundle"
                            | "startApplyRestoreBundle"
                            | "inspectRestoreBundle"
                            | "applyRestoreBundle"
                            | "login"
                            | "webauthnAuthenticateStart"
                            | "webauthnAuthenticateComplete"
                            | "loginVerificationPasskeyStart"
                            | "loginVerificationPasskeyComplete"
                            | "loginVerificationTotpComplete"
                    );
                    Some(RestoreRequestShape {
                        control,
                        ordinary: !control,
                        waits_for_drain: name == "applyRestoreBundle",
                    })
                }
                Selection::InlineFragment(fragment) => allowed(
                    &fragment.node.selection_set.node,
                    document,
                    depth + 1,
                    remaining,
                ),
                Selection::FragmentSpread(spread) => document
                    .fragments
                    .get(&spread.node.fragment_name.node)
                    .and_then(|fragment| {
                        allowed(
                            &fragment.node.selection_set.node,
                            document,
                            depth + 1,
                            remaining,
                        )
                    }),
            }?;
            shape = shape.merge(current);
        }
        Some(shape)
    }
    allowed(&operation.node.selection_set.node, &document, 0, &mut 1024)
}

#[cfg(test)]
mod restore_admission_tests {
    use super::*;

    const CONTROL: RestoreRequestShape = RestoreRequestShape {
        control: true,
        ordinary: false,
        waits_for_drain: false,
    };
    const ORDINARY: RestoreRequestShape = RestoreRequestShape {
        control: false,
        ordinary: true,
        waits_for_drain: false,
    };

    #[test]
    fn background_restore_admission_checks_fields_through_aliases_and_fragments() {
        for query in [
            "query { renamed: restoreStatus { id } }",
            "query { ...Fields } fragment Fields on Query { restoreStatus { id } }",
            "query { ... on Query { restoreStatus { id } } }",
        ] {
            assert_eq!(
                restore_control_request(&GraphQLRequest::new(query)),
                Some(CONTROL)
            );
        }
        assert_eq!(
            restore_control_request(&GraphQLRequest::new(
                "query restoreStatus { titles { id } }"
            )),
            Some(ORDINARY)
        );
        assert_eq!(
            restore_control_request(&GraphQLRequest::new(
                "query { restoreStatus { id } titles { id } }"
            )),
            Some(RestoreRequestShape {
                control: true,
                ordinary: true,
                waits_for_drain: false,
            })
        );
        assert_eq!(
            restore_control_request(&GraphQLRequest::new(
                "mutation { ... on Mutation { renamed: applyRestoreBundle(uploadId: \"x\") { summary { totalRows } } } }"
            )),
            Some(RestoreRequestShape {
                control: true,
                ordinary: false,
                waits_for_drain: true,
            })
        );
        assert_eq!(
            restore_control_request(&GraphQLRequest::new(
                "query { ...Loop } fragment Loop on Query { ...Loop }"
            )),
            None
        );
        assert_eq!(
            restore_control_request(&GraphQLRequest::new(
                "subscription { restoreStatus { id } }"
            )),
            Some(ORDINARY)
        );
    }

    #[test]
    fn background_restore_admission_uses_selected_operation() {
        let query = "query Status { restoreStatus { id } } query Normal { titles { id } }";
        assert_eq!(restore_control_request(&GraphQLRequest::new(query)), None);
        assert_eq!(
            restore_control_request(&GraphQLRequest::new(query).operation_name("Status")),
            Some(CONTROL)
        );
        assert_eq!(
            restore_control_request(&GraphQLRequest::new(query).operation_name("Normal")),
            Some(ORDINARY)
        );
    }

    #[tokio::test]
    async fn background_restore_invalid_operation_does_not_claim_maintenance() {
        for (active, status, reason) in [
            (
                false,
                StatusCode::BAD_REQUEST,
                scryer_application::restore_refusal::RestoreRefusal::OperationInvalid.code(),
            ),
            (
                true,
                StatusCode::SERVICE_UNAVAILABLE,
                scryer_application::restore_refusal::RestoreRefusal::MaintenanceActive.code(),
            ),
        ] {
            let response = restore_control_refusal(active);
            assert_eq!(response.status(), status);
            let bytes = axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap();
            let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(body["errors"][0]["extensions"]["reason"], reason);
        }
    }
}

pub(crate) fn restore_maintenance_response() -> Response {
    (StatusCode::SERVICE_UNAVAILABLE, axum::Json(serde_json::json!({
        "errors": [{"message": "Restore or recovery is in progress", "extensions": {
            "code": GraphqlErrorCode::ValidationError.code(), "reason": scryer_application::restore_refusal::RestoreRefusal::MaintenanceActive.code()
        }}]
    }))).into_response()
}

fn restore_control_refusal(maintenance_active: bool) -> Response {
    if maintenance_active {
        return restore_maintenance_response();
    }
    (StatusCode::BAD_REQUEST, axum::Json(serde_json::json!({
        "errors": [{"message": "Send one unambiguous restore operation separately from normal application operations", "extensions": {
            "code": GraphqlErrorCode::ValidationError.code(), "reason": scryer_application::restore_refusal::RestoreRefusal::OperationInvalid.code()
        }}]
    }))).into_response()
}

/// GraphQL handler that returns a streaming response body.
///
/// When the client disconnects (e.g. via `AbortController.abort()` in the browser),
/// hyper stops polling this body stream, which drops the `execute_batch` future.
/// This cancels the entire resolver chain — including any outbound reqwest call to
/// SMG — so the cancellation propagates all the way through to the database query.
pub(crate) async fn graphql_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    uri: Uri,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    setup_admission: Option<axum::Extension<crate::initial_auth::SetupAdmission>>,
    request: Request<Body>,
) -> Response {
    use axum::extract::FromRequest;

    // Reading a multipart body writes its files to disk, so its caller is
    // admitted first. A JSON body stays in memory, up to its limit.
    if graphql_request_uploads(request.method(), &headers)
        && let Err(refusal) = admit_graphql_upload(
            &state,
            &headers,
            remote_addr,
            setup_admission.as_ref().map(|admission| &admission.0),
        )
        .await
    {
        return *refusal;
    }
    let batch = match <graphql_turbo_axum::GraphQLBatchRequest>::from_request(request, &()).await {
        Ok(body) => body.into_inner(),
        Err(rejection) => return rejection.into_response(),
    };
    // The general cap runs before per-operation analysis so an oversized
    // batch never costs up to its own length in query parses.
    if batch.iter().count() > GRAPHQL_MAX_BATCH_OPERATIONS {
        return graphql_batch_limit_response(GRAPHQL_MAX_BATCH_OPERATIONS);
    }
    let setup = match setup_admission {
        Some(axum::Extension(admission)) => Ok(admission.0),
        None => crate::initial_auth::setup_state(&state).await,
    };
    let setup = match setup {
        Ok(state) => state.filter(|state| state.is_pending()),
        Err(_) => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };
    if let Some(stage) = setup.as_ref()
        && batch
            .iter()
            .any(|request| !crate::initial_auth::allows_graphql(request, stage))
    {
        return crate::initial_auth::refused(
            scryer_application::initial_auth::refusal::InitialAuthRefusal::Required,
        );
    }
    let rate_limit_provenance = rate_limit_provenance(&headers, remote_addr, &state.rate_limiter);
    let initial_authentication_request = scryer_interface::InitialAuthenticationRequest {
        client_ip: rate_limit_provenance.client_ip,
    };
    let batch = match batch {
        graphql_turbo::BatchRequest::Single(request) => {
            graphql_turbo::BatchRequest::Single(request.data(initial_authentication_request))
        }
        graphql_turbo::BatchRequest::Batch(requests) => graphql_turbo::BatchRequest::Batch(
            requests
                .into_iter()
                .map(|request| request.data(initial_authentication_request))
                .collect(),
        ),
    };
    // Only a pure restore control request bypasses ordinary admission; while
    // restore owns the application, admission refuses everything else.
    // Outside restore, unclassifiable and mixed requests take the normal path
    // (a malformed one gets the schema's own error), except a mixed request
    // that waits for an apply: it would hold the admission lease its own
    // drain waits for.
    let shape = batch
        .iter()
        .map(restore_control_request)
        .try_fold(RestoreRequestShape::default(), |shape, current| {
            current.map(|current| shape.merge(current))
        });
    let control_only = shape.is_some_and(|shape| shape.control && !shape.ordinary);
    if !control_only && shape.is_some_and(|shape| shape.waits_for_drain) {
        return restore_control_refusal(state.app.restore_coordinator().blocks_application());
    }
    let _restore_admission = if !control_only {
        match state.app.restore_coordinator().admit_request().await {
            Ok(guard) => Some(guard),
            Err(_) => return restore_maintenance_response(),
        }
    } else {
        None
    };
    let client_ip = request_client_ip(&headers, Some(remote_addr)).unwrap_or(remote_addr.ip());
    let rate_limit_class = classify_graphql(&batch);
    let rate_limit_cells = if rate_limit_class == GraphqlRateLimitClass::Search {
        graphql_batch_search_cost(&batch)
    } else {
        1
    };
    let authentication_requests = batch
        .iter()
        .map(analyze_authentication_request)
        .collect::<Vec<_>>();
    let has_authentication_request = authentication_requests
        .iter()
        .any(|analysis| analysis.class().is_some());
    // Batches carrying authentication operations get a much tighter cap,
    // still before any quota is spent.
    if has_authentication_request && batch.iter().count() > GRAPHQL_MAX_AUTH_BATCH_OPERATIONS {
        return graphql_batch_limit_response(GRAPHQL_MAX_AUTH_BATCH_OPERATIONS);
    }
    let rate_limit_key = rate_limit_provenance.key(None);
    for (request, authentication) in batch.iter().zip(&authentication_requests) {
        if let Err(decision) = check_graphql_request_rate_limits(
            &state.rate_limiter,
            &rate_limit_key,
            request,
            authentication,
        ) {
            return rate_limited_graphql_http_response(&decision);
        }
    }
    if let Some(refusal) = authentication_requests
        .iter()
        .find_map(authentication_refusal)
    {
        return authentication_refusal_http_response(refusal);
    }

    // Public first-run metadata and the code-authorized choice must also work
    // when this browser retains a token from an earlier database.
    let mut actor = if setup.is_some()
        && (authorization_token_from_headers(&headers)
            .ok()
            .flatten()
            .is_none()
            || batch.iter().all(|request| {
                crate::initial_auth::allows_graphql(
                    request,
                    &scryer_application::initial_auth::SetupState::Choice,
                )
            })) {
        None
    } else {
        match resolve_graphql_actor(&state, &headers, remote_addr).await {
            Ok(actor) => actor,
            Err(refusal) => return *refusal,
        }
    };
    match api_explorer::http_mode(&headers) {
        Ok(Some(mode)) => {
            let Some(actor) = actor.as_mut() else {
                return api_explorer::http_error();
            };
            if api_explorer::masquerade(&state.app, actor, mode)
                .await
                .is_err()
            {
                return api_explorer::http_error();
            }
        }
        Ok(None) => {}
        Err(_) => return api_explorer::http_error(),
    }
    let rate_limit_key =
        rate_limit_provenance.key(actor.as_ref().map(|actor| actor.user.id.as_str()));
    let request_span = context_span(graphql_request_log_context(
        &batch,
        actor.as_ref(),
        client_ip,
    ));
    let session_persistence = RequestSessionPersistence {
        default_persist_session: default_persist_session_for_request(&headers, Some(remote_addr)),
    };
    let login_attempt_limiter = login_attempt_limiter(state.rate_limiter.clone(), rate_limit_key);
    if let Some(actor) = actor.as_ref()
        && !has_authentication_request
        && let Err(decision) = state.rate_limiter.check_graphql_cells(
            rate_limit_class,
            rate_limit_cells,
            &rate_limit_provenance.key(Some(&actor.user.id)),
        )
    {
        return rate_limited_graphql_http_response(&decision);
    }
    touch_oauth_grant_last_used(&state.app, actor.as_ref()).await;
    // Request-scoped dataloaders: the batch cache lives for exactly this
    // HTTP request (shared across a batched request's entries — same actor,
    // same snapshot). The WebSocket path intentionally gets none; resolvers
    // fall back to direct application calls when loaders are absent.
    let loaders = actor
        .as_ref()
        .map(|actor| RequestLoaders::new(state.app.clone(), actor.user.clone()));
    let host = request_host(&headers, &uri);
    let facts = GraphqlRequestFacts {
        session_persistence,
        login_attempt_limiter,
        client_ip,
        host: host.map(str::to_string),
        address: LocalTrustContext::from_app(&state.app).request_address(
            host,
            &headers,
            remote_addr,
        ),
        oidc_code_binding: crate::oidc_routes::code_binding_cookie(&headers),
        user_agent: bounded_user_agent(&headers),
        public_origin: crate::weaver_link_routes::public_origin_of(&state.app, &headers),
    };
    let caller = actor.as_ref().zip(loaders.as_ref());
    let batch = match batch {
        graphql_turbo::BatchRequest::Single(req) => graphql_turbo::BatchRequest::Single(
            attach_graphql_request_data(req, caller, &facts, &state.list_account_origin_policy),
        ),
        graphql_turbo::BatchRequest::Batch(reqs) => graphql_turbo::BatchRequest::Batch(
            reqs.into_iter()
                .map(|req| {
                    attach_graphql_request_data(
                        req,
                        caller,
                        &facts,
                        &state.list_account_origin_policy,
                    )
                })
                .collect(),
        ),
    };

    let schema = state.schema.clone();
    let execution_timeout = graphql_post_execution_timeout();
    let batch_response = match tokio::time::timeout(
        execution_timeout,
        schema.execute_batch(batch).instrument(request_span.clone()),
    )
    .instrument(request_span.clone())
    .await
    {
        Ok(response) => response,
        Err(_) => {
            request_span.in_scope(|| {
                tracing::warn!(
                    timeout_seconds = execution_timeout.as_secs(),
                    "graphql POST execution timed out"
                );
            });
            graphql_execution_timeout_response()
        }
    };
    if !control_only
        && let Err(error) = state
            .app
            .image_proxy_repository()
            .flush_image_proxy_sources()
            .instrument(request_span)
            .await
    {
        tracing::error!(error = %error, "failed to durably register GraphQL image proxy sources");
        // The source flush is an internal durability invariant. Keep its detail
        // in the log, and use the same masked GraphQL mapping as repository failures.
        let error =
            unpositioned_graphql_error(to_gql_error(AppError::Repository(error.to_string())));
        let body = scryer_codec::json::to_vec(&serde_json::json!({
            "errors": [error]
        }))
        .unwrap_or_else(|_| b"{}".to_vec());
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap();
    }
    let response_status = graphql_response_status(&batch_response);
    let body = scryer_codec::json::to_vec(&batch_response).unwrap_or_else(|_| b"{}".to_vec());

    let mut response = Response::builder()
        .status(response_status)
        .header(header::CONTENT_TYPE, "application/json");
    // Cookies are the one thing a resolver adds to the HTTP answer.
    for cookie in batch_response.http_headers().get_all(header::SET_COOKIE) {
        response = response.header(header::SET_COOKIE, cookie);
    }
    response.body(Body::from(body)).unwrap()
}

/// The caller of a `/graphql` request, from what comes before its body, or
/// the answer that refuses it.
async fn resolve_graphql_actor(
    state: &AuthState,
    headers: &HeaderMap,
    remote_addr: SocketAddr,
) -> Result<Option<ResolvedActor>, Box<Response>> {
    let actor = match resolve_actor(state, headers, Some(remote_addr)).await {
        Ok(actor) => actor,
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
            let api_key_bearer = authorization_token_from_headers(headers)
                .ok()
                .flatten()
                .is_some_and(is_api_key_credential);
            return Err(Box::new(if api_key_bearer {
                api_key_unauthorized_graphql_response()
            } else {
                oauth_access_revoked_graphql_response()
            }));
        }
        Err(error) => {
            tracing::error!(error = %error, "failed to resolve GraphQL actor");
            return Err(Box::new(StatusCode::INTERNAL_SERVER_ERROR.into_response()));
        }
    };
    if actor
        .as_ref()
        .is_some_and(ResolvedActor::requires_authless_web_client_proof)
        && !state
            .authless_web_client_proof
            .validate_headers(headers, None)
    {
        return Err(Box::new(authless_web_client_forbidden_response(
            "Scryer web client proof is required for unauthenticated access",
        )));
    }
    Ok(actor)
}

/// Whether this request, by its method and content type alone, can be one
/// whose files are written to disk as its body is read. Any multipart type
/// counts, so nothing the extractor would read as an upload is missed; it
/// refuses the other ones itself.
fn graphql_request_uploads(method: &Method, headers: &HeaderMap) -> bool {
    const MULTIPART: &[u8] = b"multipart/";
    method == Method::POST
        && headers
            .get_all(header::CONTENT_TYPE)
            .iter()
            .any(|content_type| {
                content_type
                    .as_bytes()
                    .trim_ascii_start()
                    .get(..MULTIPART.len())
                    .is_some_and(|start| start.eq_ignore_ascii_case(MULTIPART))
            })
}

/// Admits the caller of an upload before its body is read: someone signed in
/// or let in without a login, or, while the first-run choice is open, whoever
/// is setting up. Restoring a backup then has no account to sign in with; its
/// setup code is in the body, and the operation checks it.
async fn admit_graphql_upload(
    state: &AuthState,
    headers: &HeaderMap,
    remote_addr: SocketAddr,
    setup_admission: Option<&crate::initial_auth::SetupAdmission>,
) -> Result<(), Box<Response>> {
    use scryer_application::initial_auth::{SetupState, refusal::InitialAuthRefusal};
    let setup = match setup_admission {
        Some(admission) => admission.0.clone(),
        None => match crate::initial_auth::setup_state(state).await {
            Ok(setup) => setup,
            Err(_) => return Err(Box::new(StatusCode::SERVICE_UNAVAILABLE.into_response())),
        },
    };
    match setup {
        Some(SetupState::Choice) => return Ok(()),
        // No operation of this stage takes a file.
        Some(SetupState::PasswordReplacement { .. }) => {
            return Err(Box::new(crate::initial_auth::refused(
                InitialAuthRefusal::Required,
            )));
        }
        Some(SetupState::Complete) | None => {}
    }
    match resolve_graphql_actor(state, headers, remote_addr).await? {
        // Any other session can only finish signing in.
        Some(actor) if actor.token_claims.session_scope == JwtSessionScope::Full => Ok(()),
        Some(_) | None => Err(Box::new(authentication_required_graphql_response())),
    }
}

/// The answer an operation gives when no one is signed in.
fn authentication_required_graphql_response() -> Response {
    let error =
        unpositioned_graphql_error(scryer_interface::context::authentication_required_error());
    let batch = graphql_turbo::BatchResponse::Single(GraphQLResponse::from_errors(vec![error]));
    let body = scryer_codec::json::to_vec(&batch).unwrap_or_else(|_| b"{}".to_vec());
    (
        StatusCode::UNAUTHORIZED,
        [(header::CONTENT_TYPE, "application/json")],
        body,
    )
        .into_response()
}

/// Per-request facts every HTTP GraphQL operation carries, whatever its actor.
struct GraphqlRequestFacts {
    session_persistence: RequestSessionPersistence,
    login_attempt_limiter: LoginAttemptLimiter,
    client_ip: IpAddr,
    /// The `Host` header, or the HTTP/2 authority when there is none.
    host: Option<String>,
    /// Where the request reached Scryer, when Scryer can tell.
    address: Option<RequestAddress>,
    /// The single sign-on code binding cookie, when the request brought one.
    oidc_code_binding: Option<String>,
    /// The start of the `User-Agent` header, when the request brought one.
    user_agent: Option<String>,
    /// Scryer's public origin, when the request was made there.
    public_origin: Option<String>,
}

/// Attach the actor and request data an HTTP GraphQL operation runs with.
///
/// `/graphql` and the MCP endpoint both go through here, so an API key gets
/// the same permission, step-up and library-grant outcomes on either.
fn attach_graphql_request_data(
    request: GraphQLRequest,
    caller: Option<(&ResolvedActor, &Arc<RequestLoaders>)>,
    facts: &GraphqlRequestFacts,
    list_account_origin_policy: &crate::list_account_origin::ListAccountOriginPolicy,
) -> GraphQLRequest {
    let mut request = request;
    if let Some((actor, loaders)) = caller {
        request = request
            .data(actor.mfa_verification())
            .data(actor.user.clone())
            .data(loaders.clone());
        if actor.is_interactive_session() {
            request = request.data(InteractiveSession);
        }
        if actor.is_authless_default_session() {
            request = request.data(AuthlessDefaultSession);
        }
        if actor.can_manage_api_keys() {
            request = request.data(ApiKeyManagementSession);
        }
        if let Some(oauth_session) = actor.oauth_session() {
            request = request.data(oauth_session);
        }
    }
    request
        .data(facts.session_persistence)
        .data(facts.login_attempt_limiter.clone())
        .data(RequestClientIp(facts.client_ip))
        .data(RequestHost(facts.host.clone()))
        .data(RequestReachedAt(facts.address.clone()))
        .data(scryer_interface::context::RequestOidcCodeBinding(
            facts.oidc_code_binding.clone(),
        ))
        .data(scryer_interface::context::RequestUserAgent(
            facts.user_agent.clone(),
        ))
        .data(scryer_interface::context::RequestPublicOrigin(
            facts.public_origin.clone(),
        ))
        .data(list_account_origin_policy.request_context())
}

/// The start of the request's `User-Agent`: client text, kept short.
fn bounded_user_agent(headers: &HeaderMap) -> Option<String> {
    const KEPT_CHARACTERS: usize = 512;
    let value = headers.get(axum::http::header::USER_AGENT)?.to_str().ok()?;
    Some(value.chars().take(KEPT_CHARACTERS).collect())
}

/// A caller admitted by API key alone, with the request facts its GraphQL
/// operations need. Nothing else can build one, so a session token, an OAuth
/// token or the authless default actor never reaches an MCP tool.
#[derive(Clone)]
pub(crate) struct ApiKeyCaller {
    actor: ResolvedActor,
    provenance: RateLimitProvenance,
    client_ip: IpAddr,
    default_persist_session: bool,
    host: Option<String>,
    address: Option<RequestAddress>,
}

impl ApiKeyCaller {
    pub(crate) fn user(&self) -> &scryer_domain::User {
        &self.actor.user
    }

    /// Whether the key resolved to a full session. Admission refuses any
    /// other scope; tools that mirror a route's own check ask again.
    pub(crate) fn full_session(&self) -> bool {
        self.actor.token_claims.session_scope == JwtSessionScope::Full
    }

    /// The id of the API key the caller presented.
    pub(crate) fn api_key_id(&self) -> Option<&str> {
        self.actor.api_key_id.as_deref()
    }

    /// Whether the key's owner allowed it to use the MCP endpoint.
    pub(crate) fn mcp_access(&self) -> bool {
        self.actor.mcp_access
    }
}

/// Why a request could not be admitted as an API-key caller.
#[derive(Debug)]
pub(crate) enum ApiKeyCallerRefusal {
    /// The Authorization header is not a single bearer token.
    HeaderInvalid,
    /// No credentials were offered.
    Required,
    /// A bearer token was offered that is not an API key: a session JWT or
    /// an OAuth access token.
    NotApiKey,
    /// The API key is unknown, expired or revoked, or its owner is disabled.
    Invalid,
    /// Resolving the key failed for a reason that is not the caller's.
    Internal,
}

/// Admit a request that authenticates with an API key and nothing else.
///
/// Only a bearer token that carries the API-key prefix ([`scryer_application::API_KEY_PREFIX`]
/// followed by `_`) is resolved, so a request with no credentials never falls
/// through to the authless default actor, and a refusal costs no database
/// read.
pub(crate) async fn admit_api_key_caller(
    state: &AuthState,
    headers: &HeaderMap,
    remote_addr: SocketAddr,
) -> Result<ApiKeyCaller, ApiKeyCallerRefusal> {
    match authorization_token_from_headers(headers) {
        Ok(Some(token)) if is_api_key_credential(token) => {}
        Ok(Some(_)) => return Err(ApiKeyCallerRefusal::NotApiKey),
        Ok(None) => return Err(ApiKeyCallerRefusal::Required),
        Err(_) => return Err(ApiKeyCallerRefusal::HeaderInvalid),
    }
    let actor = match resolve_actor(state, headers, Some(remote_addr)).await {
        Ok(Some(actor)) => actor,
        Ok(None) | Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
            return Err(ApiKeyCallerRefusal::Invalid);
        }
        Err(error) => {
            tracing::error!(error = %error, "failed to resolve MCP API key");
            return Err(ApiKeyCallerRefusal::Internal);
        }
    };
    // Key resolution never yields a reduced session, but the guard keeps a
    // step-up or enrollment scope away from tools if that ever changes.
    if !actor.is_api_key() || actor.token_claims.session_scope != JwtSessionScope::Full {
        return Err(ApiKeyCallerRefusal::Invalid);
    }
    Ok(ApiKeyCaller {
        actor,
        provenance: rate_limit_provenance(headers, remote_addr, &state.rate_limiter),
        client_ip: request_client_ip(headers, Some(remote_addr)).unwrap_or(remote_addr.ip()),
        default_persist_session: default_persist_session_for_request(headers, Some(remote_addr)),
        host: request_host_header(headers).map(str::to_string),
        address: LocalTrustContext::from_app(&state.app).request_address(
            request_host_header(headers),
            headers,
            remote_addr,
        ),
    })
}

/// Charges one MCP tool call to the GraphQL rate limits in `class`, on the
/// peer and on the user, the same keys one `/graphql` request of that class
/// draws on. A call is charged once however many operations or application
/// reads it runs.
pub(crate) fn charge_api_key_call(
    state: &AuthState,
    caller: &ApiKeyCaller,
    class: crate::rate_limit::GraphqlRateLimitClass,
) -> Result<(), Box<GraphQLResponse>> {
    state
        .rate_limiter
        .check_graphql(class, &caller.provenance.key(None))
        .and_then(|()| {
            state
                .rate_limiter
                .check_graphql(class, &caller.provenance.key(Some(&caller.actor.user.id)))
        })
        .map_err(|decision| Box::new(rate_limited_graphql_single_response(&decision)))
}

/// Run one GraphQL operation as an admitted API-key caller whose tool call
/// [`charge_api_key_call`] has already charged, with the same request data,
/// execution timeout and image-proxy flush as a single `/graphql` request.
/// No tool document touches authentication, so none needs the
/// authentication limits; the contract tests keep it that way.
pub(crate) async fn execute_graphql_as_api_key_caller(
    state: &AuthState,
    caller: &ApiKeyCaller,
    request: GraphQLRequest,
) -> GraphQLResponse {
    let request = request.data(scryer_interface::InitialAuthenticationRequest {
        client_ip: caller.provenance.client_ip,
    });
    let authentication = analyze_authentication_request(&request);
    if let Some(refusal) = authentication_refusal(&authentication) {
        return refusal;
    }
    let user_key = caller.provenance.key(Some(&caller.actor.user.id));

    let (operation_name, operation_type) = graphql_request_operation_metadata(&request);
    let request_span = context_span(
        LogContext::request(RequestContext {
            id: Uuid::new_v4().to_string(),
            transport: "mcp".to_owned(),
            operation_name,
            operation_type,
            client_ip: Some(caller.client_ip.to_string()),
        })
        .with_actor(actor_log_context(&caller.actor)),
    );

    let loaders = RequestLoaders::new(state.app.clone(), caller.actor.user.clone());
    let facts = GraphqlRequestFacts {
        session_persistence: RequestSessionPersistence {
            default_persist_session: caller.default_persist_session,
        },
        login_attempt_limiter: login_attempt_limiter(state.rate_limiter.clone(), user_key),
        client_ip: caller.client_ip,
        host: caller.host.clone(),
        address: caller.address.clone(),
        oidc_code_binding: None,
        user_agent: None,
        // An agent holds no cookie jar for the browser Weaver returns to.
        public_origin: None,
    };
    let request = attach_graphql_request_data(
        request,
        Some((&caller.actor, &loaders)),
        &facts,
        &state.list_account_origin_policy,
    );

    let execution_timeout = graphql_post_execution_timeout();
    let response = match tokio::time::timeout(
        execution_timeout,
        state
            .schema
            .execute(request)
            .instrument(request_span.clone()),
    )
    .await
    {
        Ok(response) => response,
        Err(_) => {
            request_span.in_scope(|| {
                tracing::warn!(
                    timeout_seconds = execution_timeout.as_secs(),
                    "MCP GraphQL execution timed out"
                );
            });
            graphql_execution_timeout_single_response()
        }
    };
    if let Err(error) = state
        .app
        .image_proxy_repository()
        .flush_image_proxy_sources()
        .instrument(request_span)
        .await
    {
        tracing::error!(error = %error, "failed to durably register MCP image proxy sources");
        return GraphQLResponse::from_errors(vec![unpositioned_graphql_error(to_gql_error(
            AppError::Repository(error.to_string()),
        ))]);
    }
    response
}

pub(crate) async fn emby_avatar_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    AxumPath((connection_id, user_id, image_tag)): AxumPath<(String, String, String)>,
) -> Response {
    let Ok(Some(actor)) = resolve_actor(&state, &headers, Some(remote_addr)).await else {
        return Response::builder()
            .status(StatusCode::UNAUTHORIZED)
            .body(Body::empty())
            .unwrap();
    };
    if actor.token_claims.session_scope != JwtSessionScope::Full {
        return Response::builder()
            .status(StatusCode::UNAUTHORIZED)
            .body(Body::empty())
            .unwrap();
    }
    if connection_id.len() > 256
        || user_id.len() > 256
        || image_tag.len() > 256
        || connection_id.is_empty()
        || user_id.is_empty()
        || image_tag.is_empty()
    {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::empty())
            .unwrap();
    }
    let avatar = match state
        .app
        .fetch_emby_server_user_avatar(&actor.user, &connection_id, &user_id, &image_tag)
        .await
    {
        Ok(Some(avatar)) => avatar,
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
            return Response::builder()
                .status(StatusCode::FORBIDDEN)
                .body(Body::empty())
                .unwrap();
        }
        Ok(None) | Err(AppError::NotFound(_) | AppError::NotFoundReason { .. }) => {
            return Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Body::empty())
                .unwrap();
        }
        Err(error) => {
            tracing::warn!(connection_id, operation = "emby_avatar", error = %error, "Emby avatar proxy failed");
            return Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .body(Body::empty())
                .unwrap();
        }
    };
    let mut response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, avatar.content_type)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "private, max-age=300");
    if let Some(etag) = avatar.etag {
        response = response.header(header::ETAG, etag);
    }
    if let Some(last_modified) = avatar.last_modified {
        response = response.header(header::LAST_MODIFIED, last_modified);
    }
    response.body(Body::from(avatar.bytes)).unwrap()
}

pub(crate) async fn enforce_authless_access_guard(
    State(state): State<AuthlessAccessGuardState>,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    request: Request<Body>,
    next: Next,
) -> Response {
    if request
        .extensions()
        .get::<crate::initial_auth::PendingSetup>()
        .is_some()
    {
        return next.run(request).await;
    }
    // These exact routes authenticate their own client key or narrow encrypted
    // artifact reference even when browser login is disabled. No user bypass
    // applies, and the normal API abuse limiter still covers both endpoints.
    if crate::nab_api::is_endpoint(request.uri().path()) {
        return next.run(request).await;
    }
    // This exact route authenticates a transcode worker in the link's own
    // handshake, and serves nothing else. A local address or a sign-in turned
    // off lets nobody through it. While the link is closed it is an unknown
    // path, guarded like any other.
    if crate::transcode_link_routes::is_endpoint(request.uri().path())
        && state.transcode_link.is_open()
    {
        return next.run(request).await;
    }
    let mut request = request;
    let local_trust = state.local_trust.snapshot();
    if local_trust.host_check_enabled() {
        fill_missing_host_from_authority(&mut request);
    }
    let auth_snapshot = state.auth_runtime.snapshot();
    if !auth_snapshot.effective_form_login_enabled
        && !local_trust_host_check_exempt(&request)
        && !local_trust.allows_host(request.headers())
    {
        tracing::warn!(
            remote_addr = %remote_addr,
            method = %request.method(),
            path = %request.uri().path(),
            reason = %AuthlessAccessRejectReason::HostNotAllowed,
            "rejecting auth-disabled request for a host outside the allowed list"
        );
        return local_trust_host_refused_response();
    }
    let decision = authless_access_decision_with_local_trust(
        &auth_snapshot,
        state.policy,
        &state.allowlist,
        &local_trust,
        request.headers(),
        Some(remote_addr),
    )
    .await;

    match decision {
        AuthlessAccessDecision::Allow => next.run(request).await,
        AuthlessAccessDecision::Reject(reason) => {
            let method = request.method().clone();
            let path = request.uri().path().to_string();
            tracing::warn!(
                remote_addr = %remote_addr,
                method = %method,
                path = %path,
                reason = %reason,
                "rejecting auth-disabled request from non-local client"
            );
            (
                StatusCode::FORBIDDEN,
                Json(ErrorResponse::new(
                    "Scryer authentication is disabled; public unauthenticated access is blocked"
                        .to_string(),
                )),
            )
                .into_response()
        }
    }
}

fn graphql_response_status(response: &graphql_turbo::BatchResponse) -> StatusCode {
    if graphql_response_has_error_code(response, GraphqlErrorCode::AuthenticationRequired) {
        return StatusCode::UNAUTHORIZED;
    }

    if graphql_response_has_error_code(response, GraphqlErrorCode::MfaStepUpRequired) {
        return StatusCode::from_u16(MFA_STEP_UP_REQUIRED_STATUS_CODE)
            .expect("MFA step-up status code is a valid HTTP status code");
    }

    StatusCode::OK
}

fn authless_web_client_forbidden_response(message: &str) -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(ErrorResponse::new(message.to_string())),
    )
        .into_response()
}

/// Transport-level failures have no document position, but keep the same
/// extension and source information as errors raised during execution.
fn unpositioned_graphql_error(error: graphql_turbo::Error) -> ServerError {
    error.into_server_error_without_position()
}

fn graphql_response_has_error_code(
    response: &graphql_turbo::BatchResponse,
    code: GraphqlErrorCode,
) -> bool {
    match response {
        graphql_turbo::BatchResponse::Single(response) => response_has_error_code(response, code),
        graphql_turbo::BatchResponse::Batch(responses) => responses
            .iter()
            .any(|response| response_has_error_code(response, code)),
    }
}

fn response_has_error_code(response: &GraphQLResponse, code: GraphqlErrorCode) -> bool {
    response
        .errors
        .iter()
        .any(|error| error.sent_code() == Some(code.code()))
}

fn graphql_execution_timeout_response() -> graphql_turbo::BatchResponse {
    graphql_turbo::BatchResponse::Single(graphql_execution_timeout_single_response())
}

fn graphql_execution_timeout_single_response() -> GraphQLResponse {
    let execution_timeout = graphql_post_execution_timeout();
    let mut extensions = ErrorExtensionValues::default();
    extensions.set("code", GraphqlErrorCode::GraphqlExecutionTimeout.code());
    extensions.set("timeoutSeconds", execution_timeout.as_secs());

    let mut error = ServerError::new(
        format!(
            "GraphQL request timed out after {} seconds",
            execution_timeout.as_secs()
        ),
        None,
    );
    *error.extensions_mut() = extensions;
    GraphQLResponse::from_errors(vec![error])
}

fn graphql_batch_limit_response(max_operations: usize) -> Response {
    let mut extensions = ErrorExtensionValues::default();
    extensions.set("code", GraphqlErrorCode::GraphqlBatchLimitExceeded.code());
    extensions.set("maxOperations", max_operations);
    let mut error = ServerError::new(
        format!("GraphQL batches may contain at most {max_operations} operations"),
        None,
    );
    *error.extensions_mut() = extensions;
    let batch_response =
        graphql_turbo::BatchResponse::Single(GraphQLResponse::from_errors(vec![error]));
    let body = scryer_codec::json::to_vec(&batch_response).unwrap_or_else(|_| b"{}".to_vec());

    Response::builder()
        .status(StatusCode::BAD_REQUEST)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

fn graphql_post_execution_timeout() -> Duration {
    // Resolver-specific deadlines still fail faster. This transport guard must
    // remain above both the longest valid indexer operation and an operator's
    // configured download-client feedback window, otherwise it silently wins.
    graphql_post_execution_timeout_for(
        scryer_infrastructure_acquisition::downloads::clients::download_client_feedback_timeout(),
    )
}

fn graphql_post_execution_timeout_for(download_feedback_timeout: Duration) -> Duration {
    scryer_outbound_http::LONG_RUNNING_HTTP_OPERATION_TIMEOUT
        .max(download_feedback_timeout.saturating_add(Duration::from_secs(5)))
}

#[derive(Clone)]
pub(crate) struct ResolvedActor {
    pub(crate) user: scryer_domain::User,
    pub(crate) token_claims: AuthenticatedTokenClaims,
    source: ResolvedActorSource,
    api_key_id: Option<String>,
    mcp_access: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResolvedActorSource {
    AuthenticatedToken,
    ApiKey,
    AuthlessDefault,
    Explorer(api_explorer::AccessMode),
}

impl ResolvedActorSource {
    fn as_str(self) -> &'static str {
        match self {
            Self::AuthenticatedToken => "authenticated_token",
            Self::ApiKey => "api_key",
            Self::AuthlessDefault => "authless_default",
            Self::Explorer(mode) => mode.audit_source(),
        }
    }
}

fn graphql_request_log_context(
    batch: &graphql_turbo::BatchRequest,
    actor: Option<&ResolvedActor>,
    client_ip: IpAddr,
) -> LogContext {
    let (operation_name, operation_type) = graphql_operation_metadata(batch);
    let request = RequestContext {
        id: Uuid::new_v4().to_string(),
        transport: "graphql_http".to_owned(),
        operation_name,
        operation_type,
        client_ip: Some(client_ip.to_string()),
    };
    let mut context = LogContext::request(request);
    if let Some(actor) = actor {
        context = context.with_actor(actor_log_context(actor));
    }
    context
}

fn graphql_websocket_log_context(actor: Option<&ResolvedActor>, client_ip: IpAddr) -> LogContext {
    let request = RequestContext {
        id: Uuid::new_v4().to_string(),
        transport: "graphql_ws".to_owned(),
        operation_name: None,
        operation_type: None,
        client_ip: Some(client_ip.to_string()),
    };
    let mut context = LogContext::request(request);
    if let Some(actor) = actor {
        context = context.with_actor(actor_log_context(actor));
    }
    context
}

fn actor_log_context(actor: &ResolvedActor) -> ActorContext {
    ActorContext {
        kind: if actor.user.is_system_execution_actor() {
            "system".to_owned()
        } else {
            "user".to_owned()
        },
        id: Some(actor.user.id.clone()),
        display_name: Some(actor.audit_display_name()),
        source: Some(
            actor
                .api_key_id
                .as_ref()
                .map(|key_id| format!("api_key:{key_id}"))
                .unwrap_or_else(|| actor.source.as_str().to_owned()),
        ),
    }
}

fn graphql_operation_metadata(
    batch: &graphql_turbo::BatchRequest,
) -> (Option<String>, Option<String>) {
    let mut requests = batch.iter();
    let Some(request) = requests.next() else {
        return (None, None);
    };
    if requests.next().is_some() {
        return (None, Some("batch".to_owned()));
    }

    graphql_request_operation_metadata(request)
}

fn graphql_request_operation_metadata(
    request: &GraphQLRequest,
) -> (Option<String>, Option<String>) {
    let requested_name = request.operation_name.clone();
    let Ok(document) = graphql_turbo::parser::parse_query(&request.query) else {
        return (requested_name, None);
    };

    let selected_operation = match request.operation_name.as_deref() {
        Some(name) => document
            .operations
            .iter()
            .find(|(operation_name, _)| operation_name.is_some_and(|value| value.as_str() == name)),
        None => {
            let mut operations = document.operations.iter();
            let first = operations.next();
            if operations.next().is_none() {
                first
            } else {
                None
            }
        }
    };
    let Some((document_name, operation)) = selected_operation else {
        return (requested_name, None);
    };

    (
        requested_name.or_else(|| document_name.map(ToString::to_string)),
        Some(operation.node.ty.to_string()),
    )
}

impl ResolvedActor {
    /// True when the caller authenticated with an API key rather than a session token or the
    /// authless default actor.
    pub(crate) fn is_api_key(&self) -> bool {
        self.source == ResolvedActorSource::ApiKey
    }

    fn requires_authless_web_client_proof(&self) -> bool {
        self.source == ResolvedActorSource::AuthlessDefault
    }

    fn is_interactive_session(&self) -> bool {
        self.source == ResolvedActorSource::AuthenticatedToken
            && !self.token_claims.is_oauth_access_token()
    }

    fn is_authless_default_session(&self) -> bool {
        self.source == ResolvedActorSource::AuthlessDefault
    }

    fn can_manage_api_keys(&self) -> bool {
        self.is_interactive_session() || self.source == ResolvedActorSource::AuthlessDefault
    }

    fn audit_display_name(&self) -> String {
        self.user.username.clone()
    }

    fn mfa_verification(&self) -> MfaVerification {
        MfaVerification {
            verified_until: self.token_claims.mfa_verified_until,
            step_up_verified_until: self.token_claims.mfa_step_up_verified_until,
            security_action_verified_until: self.token_claims.security_action_verified_until,
            session_scope: self.token_claims.session_scope,
            persist_session: self.token_claims.persist_session,
            auth_session_version: self.token_claims.auth_session_version.clone(),
            password_change_required_after_enrollment: self
                .token_claims
                .password_change_required_after_enrollment,
            oauth_authorization_source: self.token_claims.oauth_authorization_source,
        }
    }

    fn oauth_session(&self) -> Option<OAuthActorSession> {
        if !self.token_claims.is_oauth_access_token() {
            return None;
        }
        Some(OAuthActorSession {
            client_id: self.token_claims.oauth_client_id.clone()?,
            grant_id: self.token_claims.oauth_grant_id.clone()?,
        })
    }
}

fn graphql_ws_connection_data(
    connection_epoch: u64,
    actor: Option<ResolvedActor>,
    revocation: Option<UserRevocationWatch>,
) -> Data {
    let mut data = Data::default();
    data.insert(ConnectionAuthEpoch(connection_epoch));
    if let Some(revocation) = revocation {
        data.insert(ConnectionUserRevocation(revocation));
    }
    if let Some(actor) = actor {
        data.insert(actor.mfa_verification());
        if actor.is_interactive_session() {
            data.insert(InteractiveSession);
        }
        if actor.is_authless_default_session() {
            data.insert(AuthlessDefaultSession);
        }
        if actor.can_manage_api_keys() {
            data.insert(ApiKeyManagementSession);
        }
        if let Some(oauth_session) = actor.oauth_session() {
            data.insert(oauth_session);
        }
        data.insert(actor.user);
    }
    data
}

async fn touch_oauth_grant_last_used(app: &AppUseCase, actor: Option<&ResolvedActor>) {
    let Some(actor) = actor else {
        return;
    };
    let Some(session) = actor.oauth_session() else {
        return;
    };
    if let Err(error) = app
        .touch_oauth_refresh_grant_last_used(&session.client_id, &session.grant_id)
        .await
    {
        tracing::debug!(
            error = %error,
            client_id = %session.client_id,
            grant_id = %session.grant_id,
            "failed to update OAuth grant last-used timestamp"
        );
    }
}

fn touch_oauth_grant_last_used_background(app: &AppUseCase, actor: &ResolvedActor) {
    let Some(session) = actor.oauth_session() else {
        return;
    };
    let app = app.clone();
    tokio::spawn(async move {
        if let Err(error) = app
            .touch_oauth_refresh_grant_last_used(&session.client_id, &session.grant_id)
            .await
        {
            tracing::debug!(
                error = %error,
                client_id = %session.client_id,
                grant_id = %session.grant_id,
                "failed to update OAuth grant last-used timestamp"
            );
        }
    });
}

struct WsConnectionInitActorRequest<'a> {
    auth_enabled: bool,
    local_bypass_active: bool,
    initial_actor: Option<ResolvedActor>,
    auth_value: Option<&'a str>,
    authless_proof_required: bool,
    proof_state: &'a AuthlessWebClientProofState,
    headers: &'a HeaderMap,
    proof_value: Option<&'a str>,
}

/// The error that refuses a WebSocket's sign-in. Refusing closes the socket
/// with 4403, which tells the client to sign in again, so only a refused
/// credential may do it. On any other failure, such as a database that does
/// not answer, this cancels `failed` and never returns: whoever waits for
/// `failed` ends the connection.
async fn refuse_ws_sign_in(
    error: AppError,
    failed: &tokio_util::sync::CancellationToken,
) -> graphql_turbo::Error {
    match error {
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. } => to_gql_error(error),
        error => {
            tracing::error!(%error, "failed to sign in a GraphQL WebSocket");
            failed.cancel();
            std::future::pending().await
        }
    }
}

async fn resolve_ws_connection_init_actor(
    app: &AppUseCase,
    request: WsConnectionInitActorRequest<'_>,
) -> AppResult<Option<ResolvedActor>> {
    let WsConnectionInitActorRequest {
        auth_enabled,
        local_bypass_active,
        initial_actor,
        auth_value,
        authless_proof_required,
        proof_state,
        headers,
        proof_value,
    } = request;

    if let Some(raw) = auth_value {
        return match parse_bearer_token(raw) {
            Some(token) if is_api_key_credential(token) => Err(AppError::unauthorized_reason(
                crate::error_reasons::HttpReason::WebsocketApiKeyUnsupported,
                "API keys are not supported for WebSocket connections",
            )),
            Some(token) => app
                .identify_websocket_token_caller(token, auth_enabled)
                .await
                .map(|caller| {
                    let actor = ResolvedActor::from(caller);
                    touch_oauth_grant_last_used_background(app, &actor);
                    Some(actor)
                }),
            None => Err(AppError::unauthorized_reason(
                crate::error_reasons::HttpReason::AuthorizationHeaderInvalid,
                "invalid authorization header",
            )),
        };
    }

    if !authless_proof_required
        && let Some(actor) = initial_actor.as_ref()
        && actor.source == ResolvedActorSource::AuthenticatedToken
    {
        touch_oauth_grant_last_used(app, initial_actor.as_ref()).await;
        return Ok(initial_actor);
    }

    if authless_proof_required && !proof_state.validate_headers(headers, proof_value) {
        return Err(AppError::unauthorized_reason(
            crate::error_reasons::HttpReason::WebsocketClientProofRequired,
            "Scryer web client proof is required for unauthenticated websocket access",
        ));
    }

    if !auth_enabled || local_bypass_active {
        return Ok(initial_actor);
    }

    Ok(None)
}

pub(crate) async fn resolve_actor(
    state: &AuthState,
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> AppResult<Option<ResolvedActor>> {
    let snapshot = state.auth_runtime.snapshot();
    let local_trust = LocalTrustContext::from_app(&state.app).snapshot();
    let facts = CallerRequestFacts {
        login_required: snapshot.effective_form_login_enabled,
        host_allows_access_without_login: local_trust.allows_host(headers),
        trusted_local_address: local_ip_bypass_active_with(
            &snapshot,
            &local_trust,
            headers,
            remote_addr,
        ),
        device_session: device_session_active(&local_trust, headers, remote_addr),
        from_plugin: request_comes_from_plugin(headers),
    };
    let credential = match authorization_token_from_headers(headers)? {
        Some(token) => CallerCredential::Bearer(token),
        None => CallerCredential::None,
    };
    Ok(state
        .app
        .identify_caller(credential, facts)
        .await?
        .map(ResolvedActor::from))
}

impl From<IdentifiedCaller> for ResolvedActor {
    fn from(caller: IdentifiedCaller) -> Self {
        let source = match caller.kind() {
            CallerKind::ApiKey => ResolvedActorSource::ApiKey,
            CallerKind::AccessWithoutLogin => ResolvedActorSource::AuthlessDefault,
            CallerKind::Person
            | CallerKind::OAuthClient
            | CallerKind::IndexerClient
            | CallerKind::Scryer => ResolvedActorSource::AuthenticatedToken,
        };
        Self {
            user: caller.user,
            token_claims: caller.token_claims,
            source,
            api_key_id: caller.api_key_id,
            mcp_access: caller.mcp_access,
        }
    }
}

#[cfg(test)]
mod test_callers {
    use super::*;

    /// Builds a caller the way the identity module admits one, for tests that
    /// need an actor of a given source without a credential.
    pub(super) async fn attach_resolved_actor(
        app: &AppUseCase,
        user: scryer_domain::User,
        token_claims: AuthenticatedTokenClaims,
        source: ResolvedActorSource,
        api_key_id: Option<String>,
    ) -> AppResult<ResolvedActor> {
        use scryer_domain::{CallerAuthentication, CallerIdentity};
        let caller = match source {
            ResolvedActorSource::ApiKey => {
                CallerIdentity::new(CallerKind::ApiKey, CallerAuthentication::ApiKey)
            }
            ResolvedActorSource::AuthlessDefault => CallerIdentity::new(
                CallerKind::AccessWithoutLogin,
                CallerAuthentication::LoginDisabled,
            ),
            ResolvedActorSource::AuthenticatedToken | ResolvedActorSource::Explorer(_) => {
                CallerIdentity::new(CallerKind::Person, CallerAuthentication::SessionToken)
            }
        };
        let mut actor = ResolvedActor::from(
            app.admit_caller(
                user,
                token_claims,
                caller,
                api_key_id.map(scryer_application::AdmittedKey::full),
            )
            .await?,
        );
        actor.source = source;
        Ok(actor)
    }
}
#[cfg(test)]
use test_callers::attach_resolved_actor;

fn authorization_token_from_headers(headers: &HeaderMap) -> Result<Option<&str>, AppError> {
    let Some(auth_header) = headers.get(header::AUTHORIZATION) else {
        return Ok(None);
    };

    let raw = auth_header.to_str().map_err(|_| {
        AppError::unauthorized_reason(
            crate::error_reasons::HttpReason::AuthorizationHeaderInvalid,
            "invalid authorization header",
        )
    })?;
    let token = parse_bearer_token(raw).ok_or_else(|| {
        AppError::unauthorized_reason(
            crate::error_reasons::HttpReason::AuthorizationHeaderInvalid,
            "invalid authorization header",
        )
    })?;

    Ok(Some(token))
}

pub(crate) fn parse_bearer_token(raw: &str) -> Option<&str> {
    let mut parts = raw.split_whitespace();
    let scheme = parts.next()?;
    let token = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    if scheme.eq_ignore_ascii_case("bearer") {
        Some(token)
    } else {
        None
    }
}

#[cfg(test)]
mod ws_origin_tests {
    use super::*;
    use axum::http::HeaderValue;

    fn ws_headers(host: &str, origin: Option<&str>, forwarded_proto: Option<&str>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_str(host).unwrap());
        if let Some(origin) = origin {
            headers.insert(header::ORIGIN, HeaderValue::from_str(origin).unwrap());
        }
        if let Some(forwarded_proto) = forwarded_proto {
            headers.insert(
                X_FORWARDED_PROTO,
                HeaderValue::from_str(forwarded_proto).unwrap(),
            );
        }
        headers
    }

    #[test]
    fn websocket_origin_policy_allows_no_origin_clients() {
        let policy = WebSocketOriginPolicy::default();
        let headers = ws_headers("192.168.1.25:8080", None, None);

        assert!(policy.check(&headers).is_ok());
    }

    #[test]
    fn websocket_origin_policy_allows_same_origin_lan_host() {
        let policy = WebSocketOriginPolicy::default();
        let headers = ws_headers("192.168.1.25:8080", Some("http://192.168.1.25:8080"), None);

        assert!(policy.check(&headers).is_ok());
    }

    #[test]
    fn websocket_origin_policy_allows_configured_origin() {
        let policy = WebSocketOriginPolicy {
            allowed_origins: vec!["https://scryer.example.test".to_string()],
            rejection_log: Arc::default(),
        };
        let headers = ws_headers(
            "127.0.0.1:8080",
            Some("https://scryer.example.test"),
            Some("https"),
        );

        assert!(policy.check(&headers).is_ok());
    }

    #[test]
    fn origin_rejection_warns_once_per_origin_per_interval() {
        let policy = WebSocketOriginPolicy::default();
        let start = Instant::now();
        let first = ws_headers("192.168.1.25:8080", Some("http://localhost:3003"), None);
        let other = ws_headers("192.168.1.25:8080", Some("http://localhost:3004"), None);

        assert!(policy.rejection_warning_due(&first, start));
        assert!(!policy.rejection_warning_due(&first, start + Duration::from_secs(8)));
        assert!(policy.rejection_warning_due(&other, start + Duration::from_secs(8)));
        assert!(policy.rejection_warning_due(&first, start + WS_ORIGIN_REJECTION_WARN_INTERVAL));
    }

    #[test]
    fn origin_rejection_log_stays_bounded() {
        let log = OriginRejectionLog::default();
        let now = Instant::now();
        for index in 0..(WS_ORIGIN_REJECTION_LOG_CAPACITY * 3) {
            assert!(log.warning_due(&format!("http://host-{index}.example.test"), now));
        }
        let remembered = log.last_warned.lock().expect("lock").len();
        assert!(remembered <= WS_ORIGIN_REJECTION_LOG_CAPACITY);
    }

    #[tokio::test]
    async fn stale_auth_epoch_closes_the_connection() {
        use futures_util::FutureExt;
        let (sender, receiver) = tokio::sync::watch::channel(7_u64);
        let mut until_stale = Box::pin(until_auth_epoch_moves_past(receiver, 7));
        assert!((&mut until_stale).now_or_never().is_none());

        sender.send(8).expect("receiver alive");
        tokio::time::timeout(Duration::from_secs(30), until_stale)
            .await
            .expect("connection closes once the auth epoch moves on");
    }

    /// A connection opened after an invalidation that no connection heard
    /// stays open: the epoch it reads and the epoch it watches agree.
    #[tokio::test]
    async fn a_connection_after_an_unheard_invalidation_stays_open() {
        use futures_util::FutureExt;
        let auth_runtime = AuthRuntimeStateHandle::new(super::tests::auth_enabled_snapshot());
        auth_runtime.invalidate_connections();
        auth_runtime.apply_saved_security_settings(false, false);

        // As `graphql_ws_handler` does at the upgrade.
        let connection_epoch = auth_runtime.snapshot().epoch;
        let auth_epoch = auth_runtime.subscribe_epoch();
        let mut until_stale = Box::pin(until_auth_epoch_moves_past(auth_epoch, connection_epoch));
        assert!((&mut until_stale).now_or_never().is_none());

        auth_runtime.invalidate_connections();
        tokio::time::timeout(Duration::from_secs(30), until_stale)
            .await
            .expect("a later invalidation still closes it");
    }

    /// A permission change for one user closes that user's connection and
    /// leaves another user's connection, and the auth epoch, alone.
    #[tokio::test]
    async fn user_revocation_closes_only_that_users_connection() {
        use futures_util::FutureExt;
        let auth_runtime = AuthRuntimeStateHandle::new(super::tests::auth_enabled_snapshot());
        let epoch = auth_runtime.snapshot().epoch;

        // As `graphql_ws_handler` does: mark at the upgrade, watch at init.
        let mark = auth_runtime.user_revocation_mark();
        let (target_sender, target_receiver) = tokio::sync::watch::channel(None);
        let (bystander_sender, bystander_receiver) = tokio::sync::watch::channel(None);
        let mut target = Box::pin(until_connection_user_revoked(target_receiver));
        let mut bystander = Box::pin(until_connection_user_revoked(bystander_receiver));
        assert!((&mut target).now_or_never().is_none());
        target_sender.send_replace(Some(
            auth_runtime.watch_user_revocation("user-target", mark),
        ));
        bystander_sender.send_replace(Some(
            auth_runtime.watch_user_revocation("user-bystander", mark),
        ));
        assert!((&mut target).now_or_never().is_none());

        auth_runtime.revoke_user_connections("user-target");
        tokio::time::timeout(Duration::from_secs(30), target)
            .await
            .expect("the revoked user's connection closes");
        assert!((&mut bystander).now_or_never().is_none());
        assert_eq!(auth_runtime.snapshot().epoch, epoch);

        let data = graphql_ws_connection_data(
            epoch,
            None,
            Some(auth_runtime.watch_user_revocation("user-target", mark)),
        );
        assert!(
            data.get(&std::any::TypeId::of::<ConnectionUserRevocation>())
                .is_some(),
            "operations on the connection can see the revocation"
        );
    }

    /// The wall clock of a test whose timers are paused: both move together.
    fn paused_wall_clock() -> impl Fn() -> chrono::DateTime<chrono::Utc> {
        let started = tokio::time::Instant::now();
        move || {
            chrono::DateTime::UNIX_EPOCH
                + chrono::Duration::from_std(started.elapsed()).expect("a short test")
        }
    }

    const SESSION_SECONDS: i64 = 8 * 60 * 60;

    #[tokio::test(start_paused = true)]
    async fn a_connection_closes_when_its_session_expires() {
        use futures_util::FutureExt;
        let (sender, receiver) = tokio::sync::watch::channel(None);
        let clock = paused_wall_clock();
        let mut until_ended = Box::pin(until_session_ends(receiver, paused_wall_clock()));
        assert!((&mut until_ended).now_or_never().is_none());

        sender.send_replace(Some(SESSION_SECONDS));
        until_ended.await;
        assert_eq!(clock().timestamp(), SESSION_SECONDS);
    }

    #[tokio::test(start_paused = true)]
    async fn an_expired_sessions_connection_closes_and_the_renewed_one_stays() {
        use futures_util::FutureExt;
        let session = |refused_from| {
            scryer_application::AuthenticatedTokenClaims {
                refused_from: Some(refused_from),
                ..Default::default()
            }
            .connection_ends_at()
        };
        let (_old_sender, old) = tokio::sync::watch::channel(session(SESSION_SECONDS));
        let (_new_sender, new) = tokio::sync::watch::channel(session(2 * SESSION_SECONDS));
        let mut renewed = Box::pin(until_session_ends(new, paused_wall_clock()));

        until_session_ends(old, paused_wall_clock()).await;
        assert!((&mut renewed).now_or_never().is_none());
    }

    /// An OAuth client renews its short token without connecting again.
    #[tokio::test(start_paused = true)]
    async fn an_oauth_clients_connection_outlives_its_access_token() {
        let claims = scryer_application::AuthenticatedTokenClaims {
            oauth_client_id: Some("client".into()),
            oauth_grant_id: Some("grant".into()),
            refused_from: Some(SESSION_SECONDS),
            ..Default::default()
        };
        let (_sender, receiver) = tokio::sync::watch::channel(claims.connection_ends_at());

        tokio::time::timeout(
            Duration::from_hours(24),
            until_session_ends(receiver, paused_wall_clock()),
        )
        .await
        .expect_err("the connection stays open");
    }

    #[tokio::test]
    async fn epoch_changed_before_upgrade_closes_immediately() {
        let (_sender, receiver) = tokio::sync::watch::channel(8_u64);
        tokio::time::timeout(
            Duration::from_secs(30),
            until_auth_epoch_moves_past(receiver, 7),
        )
        .await
        .expect("an epoch already past the connection's closes it");
    }

    #[test]
    fn websocket_origin_policy_rejects_cross_site_browser_origin() {
        let policy = WebSocketOriginPolicy::default();
        let headers = ws_headers("192.168.1.25:8080", Some("https://evil.example.test"), None);

        assert!(policy.check(&headers).is_err());
    }

    #[test]
    fn websocket_origin_policy_rejects_malformed_browser_origin() {
        let policy = WebSocketOriginPolicy::default();
        let headers = ws_headers("192.168.1.25:8080", Some("not an origin"), None);

        assert!(policy.check(&headers).is_err());
    }

    #[test]
    fn websocket_origin_policy_requires_forwarded_proto_match_when_present() {
        let policy = WebSocketOriginPolicy::default();
        let headers = ws_headers(
            "scryer.example.test",
            Some("http://scryer.example.test"),
            Some("https"),
        );

        assert!(policy.check(&headers).is_err());
    }
}

/// The local-IP login skip with both local-trust settings off.
#[cfg(test)]
fn local_ip_bypass_active(
    snapshot: &scryer_interface::context::AuthRuntimeStateSnapshot,
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> bool {
    local_ip_bypass_active_with(
        snapshot,
        &LocalTrustContext::default().snapshot(),
        headers,
        remote_addr,
    )
}

fn local_ip_bypass_active_with(
    snapshot: &scryer_interface::context::AuthRuntimeStateSnapshot,
    local_trust: &LocalTrustSnapshot,
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> bool {
    if !snapshot.effective_form_login_enabled || !snapshot.skip_login_for_local_ips {
        return false;
    }

    local_trust.allows_host(headers)
        && local_trust.has_trusted_local_provenance(headers, remote_addr)
}

/// The device session of this launch, when an app on a phone or TV started
/// this server. Set once, before the server listens.
static DEVICE_SESSION: std::sync::OnceLock<crate::device_session::DeviceSession> =
    std::sync::OnceLock::new();

/// Records the secret the app that started this server shares with it.
pub(crate) fn install_device_session(session: crate::device_session::DeviceSession) {
    // Start-up installs at most one; a second would be a different launch.
    let _ = DEVICE_SESSION.set(session);
}

/// Whether an app on a phone or TV started this server.
pub(crate) fn device_session_installed() -> bool {
    DEVICE_SESSION.get().is_some()
}

/// Whether the request comes from the screen of the app that runs this
/// server. Sign-in is skipped for that screen and for nothing else.
fn device_session_active(
    local_trust: &LocalTrustSnapshot,
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> bool {
    device_session_proves(DEVICE_SESSION.get(), local_trust, headers, remote_addr)
}

/// The secret alone is not enough: the request must also arrive directly
/// from this device, for a host this instance answers to, and not on behalf
/// of another site.
fn device_session_proves(
    session: Option<&crate::device_session::DeviceSession>,
    local_trust: &LocalTrustSnapshot,
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> bool {
    let Some(session) = session else {
        return false;
    };
    let Some(peer_ip) = remote_addr.map(|addr| addr.ip().to_canonical()) else {
        return false;
    };
    peer_ip.is_loopback()
        && !has_proxy_forwarding_headers(headers)
        && !request_is_cross_site(headers)
        && local_trust.allows_host(headers)
        && session.carried_by(headers)
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum AuthlessAccessDecision {
    Allow,
    Reject(AuthlessAccessRejectReason),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum AuthlessAccessRejectReason {
    AuthRequired,
    AuthorizationCredential,
    CrossSiteRequest,
    /// A plugin of this instance sent the request.
    PluginRequest,
    MissingRemoteAddress,
    PublicPeer(IpAddr),
    PublicForwardedClient(IpAddr),
    MalformedForwardedClient,
    /// The request named a host outside the local-trust allowed-host list.
    HostNotAllowed,
    /// A listed trusted proxy sent no forwarding headers, so the client is unknown.
    TrustedProxyWithoutForwardedClient(IpAddr),
    /// A peer outside the trusted proxy list sent forwarding headers while
    /// local trust is restricted to listed proxies.
    UntrustedForwardingPeer(IpAddr),
}

impl std::fmt::Display for AuthlessAccessRejectReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AuthRequired => f.write_str("authentication is required"),
            Self::AuthorizationCredential => {
                f.write_str("authenticated credentials cannot request an authless web client proof")
            }
            Self::CrossSiteRequest => {
                f.write_str("request fetch metadata identifies a cross-site request")
            }
            Self::PluginRequest => f.write_str("a plugin of this instance sent the request"),
            Self::MissingRemoteAddress => f.write_str("missing remote address"),
            Self::PublicPeer(ip) => write!(f, "peer address {ip} is not private/local"),
            Self::PublicForwardedClient(ip) => {
                write!(f, "forwarded client address {ip} is not private/local")
            }
            Self::MalformedForwardedClient => {
                f.write_str("forwarding headers are present but no valid client IP was found")
            }
            Self::HostNotAllowed => {
                f.write_str("the request host is not in the local-trust allowed-host list")
            }
            Self::TrustedProxyWithoutForwardedClient(ip) => {
                write!(f, "trusted proxy {ip} did not forward a client address")
            }
            Self::UntrustedForwardingPeer(ip) => write!(
                f,
                "peer {ip} sent forwarding headers but is not a listed trusted proxy"
            ),
        }
    }
}

#[cfg(test)]
fn authless_access_decision(
    snapshot: &scryer_interface::context::AuthRuntimeStateSnapshot,
    policy: AuthlessAccessPolicy,
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> AuthlessAccessDecision {
    if snapshot.effective_form_login_enabled {
        return AuthlessAccessDecision::Allow;
    }

    if policy.allow_unauthenticated_public_access {
        return AuthlessAccessDecision::Allow;
    }

    let Some(peer_ip) = remote_addr.map(|addr| addr.ip()) else {
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::MissingRemoteAddress);
    };

    if !is_local_network_ip(peer_ip) {
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicPeer(peer_ip));
    }

    if has_proxy_forwarding_headers(headers) {
        return match forwarded_client_ip_chain(headers) {
            Ok(client_ips) => client_ips
                .into_iter()
                .find(|client_ip| !is_local_network_ip(*client_ip))
                .map_or(AuthlessAccessDecision::Allow, |public_ip| {
                    AuthlessAccessDecision::Reject(
                        AuthlessAccessRejectReason::PublicForwardedClient(public_ip),
                    )
                }),
            Err(_) => {
                AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::MalformedForwardedClient)
            }
        };
    }

    AuthlessAccessDecision::Allow
}

async fn authless_access_decision_with_allowlist(
    snapshot: &scryer_interface::context::AuthRuntimeStateSnapshot,
    policy: AuthlessAccessPolicy,
    allowlist: &AuthlessAccessAllowlist,
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> AuthlessAccessDecision {
    if snapshot.effective_form_login_enabled {
        return AuthlessAccessDecision::Allow;
    }

    let allowlist_configured = allowlist.is_configured();
    if policy.allow_unauthenticated_public_access && !allowlist_configured {
        return AuthlessAccessDecision::Allow;
    }

    let Some(peer_ip) = remote_addr.map(|addr| addr.ip()) else {
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::MissingRemoteAddress);
    };

    if !is_local_network_ip(peer_ip) {
        if allowlist_configured && allowlist.allows_public_ip(peer_ip).await {
            return AuthlessAccessDecision::Allow;
        }
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicPeer(peer_ip));
    }

    if has_proxy_forwarding_headers(headers) {
        return forwarded_chain_authless_decision(allowlist, allowlist_configured, headers).await;
    }

    AuthlessAccessDecision::Allow
}

/// Judges a forwarded client chain: every public hop must be allowlisted.
async fn forwarded_chain_authless_decision(
    allowlist: &AuthlessAccessAllowlist,
    allowlist_configured: bool,
    headers: &HeaderMap,
) -> AuthlessAccessDecision {
    match forwarded_client_ip_chain(headers) {
        Ok(client_ips) => {
            for public_ip in client_ips
                .into_iter()
                .filter(|client_ip| !is_local_network_ip(*client_ip))
            {
                if !allowlist_configured || !allowlist.allows_public_ip(public_ip).await {
                    return AuthlessAccessDecision::Reject(
                        AuthlessAccessRejectReason::PublicForwardedClient(public_ip),
                    );
                }
            }

            AuthlessAccessDecision::Allow
        }
        Err(()) => {
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::MalformedForwardedClient)
        }
    }
}

/// The authless guard's decision with the local-trust restriction applied.
/// With the restriction off this is exactly
/// [`authless_access_decision_with_allowlist`]. On, forwarding headers count
/// only from a listed trusted proxy, and a listed proxy must forward one.
async fn authless_access_decision_with_local_trust(
    snapshot: &scryer_interface::context::AuthRuntimeStateSnapshot,
    policy: AuthlessAccessPolicy,
    allowlist: &AuthlessAccessAllowlist,
    local_trust: &LocalTrustSnapshot,
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> AuthlessAccessDecision {
    if snapshot.effective_form_login_enabled || !local_trust.policy.restrict_to_trusted_proxies {
        return authless_access_decision_with_allowlist(
            snapshot,
            policy,
            allowlist,
            headers,
            remote_addr,
        )
        .await;
    }

    let allowlist_configured = allowlist.is_configured();
    if policy.allow_unauthenticated_public_access && !allowlist_configured {
        return AuthlessAccessDecision::Allow;
    }

    let Some(peer_ip) = remote_addr.map(|addr| addr.ip()) else {
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::MissingRemoteAddress);
    };
    let forwarded = has_proxy_forwarding_headers(headers);

    if local_trust.trusted_proxies.matches(peer_ip.to_canonical()) {
        if !forwarded {
            return AuthlessAccessDecision::Reject(
                AuthlessAccessRejectReason::TrustedProxyWithoutForwardedClient(peer_ip),
            );
        }
        return forwarded_chain_authless_decision(allowlist, allowlist_configured, headers).await;
    }

    if !is_local_network_ip(peer_ip) {
        if allowlist_configured && allowlist.allows_public_ip(peer_ip).await {
            return AuthlessAccessDecision::Allow;
        }
        return AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicPeer(peer_ip));
    }

    if forwarded {
        return AuthlessAccessDecision::Reject(
            AuthlessAccessRejectReason::UntrustedForwardingPeer(peer_ip),
        );
    }

    AuthlessAccessDecision::Allow
}

pub(crate) fn request_client_ip(
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> Option<IpAddr> {
    let peer_ip = remote_addr?.ip();
    if is_trusted_proxy_ip(peer_ip)
        && let Some(forwarded_ip) = forwarded_client_ip(headers)
    {
        return Some(forwarded_ip);
    }
    Some(peer_ip)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct RateLimitProvenance {
    client_ip: IpAddr,
    bypass_ip: Option<IpAddr>,
}

impl RateLimitProvenance {
    fn direct(peer_ip: IpAddr) -> Self {
        let peer_ip = peer_ip.to_canonical();
        Self {
            client_ip: peer_ip,
            bypass_ip: Some(peer_ip),
        }
    }

    fn fail_closed(peer_ip: IpAddr) -> Self {
        let peer_ip = peer_ip.to_canonical();
        Self {
            client_ip: peer_ip,
            bypass_ip: None,
        }
    }

    fn key(self, user_id: Option<&str>) -> RateLimitKey {
        RateLimitKey::for_client_and_peer(self.client_ip, self.client_ip, user_id)
            .with_bypass_ip(self.bypass_ip)
    }
}

/// Resolve a rate-limit identity from one explicitly trusted forwarding chain.
///
/// Forwarding headers from every unconfigured socket peer are ignored. For a
/// configured proxy, only X-Forwarded-For participates: trusted hops are peeled
/// from the right, leaving the nearest untrusted hop as the effective client.
/// Missing, malformed, or entirely trusted chains stay metered on the socket
/// peer and are never eligible for an operator-configured bypass.
fn rate_limit_provenance(
    headers: &HeaderMap,
    remote_addr: SocketAddr,
    rate_limiter: &ScryerRateLimiter,
) -> RateLimitProvenance {
    let peer_ip = remote_addr.ip().to_canonical();
    let trusted_proxies = rate_limiter.trusted_proxy_snapshot();
    if !trusted_proxies.matches(peer_ip) {
        return RateLimitProvenance::direct(peer_ip);
    }

    let mut chain = Vec::new();
    if collect_rate_limit_x_forwarded_for_ips(headers, &mut chain).is_err() || chain.is_empty() {
        return RateLimitProvenance::fail_closed(peer_ip);
    }
    chain.push(peer_ip);
    while chain
        .last()
        .is_some_and(|hop| trusted_proxies.matches(*hop))
    {
        chain.pop();
    }
    let Some(client_ip) = chain.last().copied() else {
        return RateLimitProvenance::fail_closed(peer_ip);
    };

    RateLimitProvenance {
        client_ip,
        bypass_ip: Some(client_ip),
    }
}

fn default_persist_session_for_request(
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> bool {
    request_has_trusted_local_provenance(headers, remote_addr)
}

fn request_has_trusted_local_provenance(
    headers: &HeaderMap,
    remote_addr: Option<SocketAddr>,
) -> bool {
    let Some(peer_ip) = remote_addr.map(|addr| addr.ip()) else {
        return false;
    };
    if has_proxy_forwarding_headers(headers) {
        return is_trusted_proxy_ip(peer_ip)
            && forwarded_client_ip_chain(headers)
                .is_ok_and(|client_ips| client_ips.into_iter().all(is_local_network_ip));
    }
    is_local_network_ip(peer_ip)
}

fn forwarded_client_ip(headers: &HeaderMap) -> Option<IpAddr> {
    x_forwarded_for_client_ip(headers)
        .or_else(|| x_real_ip_client_ip(headers))
        .or_else(|| forwarded_header_client_ip(headers))
}

fn forwarded_client_ip_chain(headers: &HeaderMap) -> Result<Vec<IpAddr>, ()> {
    let mut ips = Vec::new();
    collect_x_forwarded_for_ips(headers, &mut ips)?;
    collect_x_real_ip_ips(headers, &mut ips)?;
    collect_forwarded_header_ips(headers, &mut ips)?;

    if ips.is_empty() { Err(()) } else { Ok(ips) }
}

fn has_proxy_forwarding_headers(headers: &HeaderMap) -> bool {
    headers.contains_key("x-forwarded-for")
        || headers.contains_key("x-real-ip")
        || headers.contains_key(header::FORWARDED)
        || headers.contains_key("x-forwarded-host")
        || headers.contains_key(X_FORWARDED_PROTO)
}

fn x_forwarded_for_client_ip(headers: &HeaderMap) -> Option<IpAddr> {
    headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').find_map(parse_forwarded_ip_token))
}

fn x_real_ip_client_ip(headers: &HeaderMap) -> Option<IpAddr> {
    headers
        .get("x-real-ip")
        .and_then(|value| value.to_str().ok())
        .and_then(parse_forwarded_ip_token)
}

fn forwarded_header_client_ip(headers: &HeaderMap) -> Option<IpAddr> {
    headers
        .get(header::FORWARDED)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| {
            value.split(',').find_map(|entry| {
                entry.split(';').find_map(|part| {
                    let (name, raw_value) = part.split_once('=')?;
                    if !name.trim().eq_ignore_ascii_case("for") {
                        return None;
                    }
                    parse_forwarded_ip_token(raw_value)
                })
            })
        })
}

fn collect_x_forwarded_for_ips(headers: &HeaderMap, ips: &mut Vec<IpAddr>) -> Result<(), ()> {
    for value in headers.get_all("x-forwarded-for") {
        let value = value.to_str().map_err(|_| ())?;
        for token in value.split(',') {
            ips.push(parse_forwarded_ip_token(token).ok_or(())?);
        }
    }
    Ok(())
}

fn collect_rate_limit_x_forwarded_for_ips(
    headers: &HeaderMap,
    ips: &mut Vec<IpAddr>,
) -> Result<(), ()> {
    for value in headers.get_all("x-forwarded-for") {
        let value = value.to_str().map_err(|_| ())?;
        for token in value.split(',') {
            let token = token.trim();
            let ip = token
                .parse::<IpAddr>()
                .ok()
                .or_else(|| token.parse::<SocketAddr>().ok().map(|addr| addr.ip()))
                .ok_or(())?;
            ips.push(ip.to_canonical());
        }
    }
    Ok(())
}

fn collect_x_real_ip_ips(headers: &HeaderMap, ips: &mut Vec<IpAddr>) -> Result<(), ()> {
    for value in headers.get_all("x-real-ip") {
        let value = value.to_str().map_err(|_| ())?;
        ips.push(parse_forwarded_ip_token(value).ok_or(())?);
    }
    Ok(())
}

fn collect_forwarded_header_ips(headers: &HeaderMap, ips: &mut Vec<IpAddr>) -> Result<(), ()> {
    for value in headers.get_all(header::FORWARDED) {
        let value = value.to_str().map_err(|_| ())?;
        for entry in value.split(',') {
            for part in entry.split(';') {
                let Some((name, raw_value)) = part.split_once('=') else {
                    continue;
                };
                if name.trim().eq_ignore_ascii_case("for") {
                    ips.push(parse_forwarded_ip_token(raw_value).ok_or(())?);
                }
            }
        }
    }
    Ok(())
}

fn parse_forwarded_ip_token(raw: &str) -> Option<IpAddr> {
    let token = raw.trim().trim_matches('"');
    if token.is_empty() || token.eq_ignore_ascii_case("unknown") {
        return None;
    }

    token
        .parse::<IpAddr>()
        .ok()
        .or_else(|| token.parse::<SocketAddr>().ok().map(|addr| addr.ip()))
        .or_else(|| {
            let bracketed = token.strip_prefix('[')?;
            let end = bracketed.find(']')?;
            bracketed[..end].parse::<IpAddr>().ok()
        })
}

fn is_trusted_proxy_ip(ip: IpAddr) -> bool {
    ip.is_loopback() || is_local_network_ip(ip)
}

fn is_local_network_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ipv4) => ipv4.is_private() || ipv4.is_loopback() || ipv4.is_link_local(),
        IpAddr::V6(ipv6) => {
            ipv6.is_loopback()
                || ipv6.is_unique_local()
                || ipv6.is_unicast_link_local()
                || ipv6
                    .to_ipv4_mapped()
                    .is_some_and(|mapped| is_local_network_ip(IpAddr::V4(mapped)))
        }
    }
}

pub(crate) async fn health_handler() -> impl IntoResponse {
    Json(serde_json::json!({"status": "ok", "ready": true}))
}

pub(crate) async fn rate_limit_http_api(
    State(auth_state): State<AuthState>,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let Some(rate_limit_class) = classify_http_rate_limit(request.method(), request.uri().path())
    else {
        return next.run(request).await;
    };

    let key =
        rate_limit_provenance(request.headers(), remote_addr, &auth_state.rate_limiter).key(None);
    match auth_state.rate_limiter.check_http(rate_limit_class, &key) {
        Ok(()) => next.run(request).await,
        Err(decision) => {
            let mut response = if crate::transcode_pairing_routes::is_endpoint(request.uri().path())
            {
                crate::transcode_pairing_routes::rate_limited(decision.retry_after)
            } else {
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(ErrorResponse::new(decision.message)),
                )
                    .into_response()
            };
            if let Some(retry_after) = decision.retry_after
                && let Ok(value) = http::HeaderValue::from_str(&retry_after.as_secs().to_string())
            {
                response.headers_mut().insert(header::RETRY_AFTER, value);
            }
            response
        }
    }
}

#[cfg(test)]
fn skip_http_rate_limit(_method: &Method, path: &str) -> bool {
    classify_http_rate_limit(_method, path).is_none()
}

fn classify_http_rate_limit(_method: &Method, path: &str) -> Option<HttpRateLimitClass> {
    if path == "/authless-client" {
        return Some(HttpRateLimitClass::AuthlessClient);
    }
    if path == crate::oidc_routes::OIDC_BACKCHANNEL_LOGOUT_PATH {
        return Some(HttpRateLimitClass::OidcLogout);
    }
    if path == crate::transcode_pairing_routes::TRANSCODE_PAIRING_PATH {
        return Some(HttpRateLimitClass::PairingStart);
    }
    if path == "/oauth/token"
        || path == "/oauth/authorize/decision"
        || crate::oidc_routes::is_endpoint(path)
        || path == scryer_application::weaver_link::LINK_CALLBACK_PATH
    {
        return Some(HttpRateLimitClass::OAuth);
    }
    if path.starts_with("/backups/")
        || crate::nab_api::is_endpoint(path)
        || path == "/api"
        || path.starts_with("/api/")
        || path == crate::mcp::MCP_PATH
        || crate::transcode_link_routes::is_endpoint(path)
        || path.starts_with("/compat/sonarr/api/")
        || path.starts_with("/compat/radarr/api/")
        || ["/compat/sonarr/library/", "/compat/radarr/library/"]
            .iter()
            .any(|prefix| {
                path.strip_prefix(prefix)
                    .and_then(|rest| rest.split_once('/'))
                    .is_some_and(|(id, rest)| !id.is_empty() && rest.starts_with("api/"))
            })
    {
        return Some(HttpRateLimitClass::Api);
    }
    None
}

pub(crate) fn map_app_error(error: AppError) -> Response {
    match error {
        AppError::Unauthorized(message) | AppError::UnauthorizedReason { message, .. } => {
            (StatusCode::UNAUTHORIZED, Json(ErrorResponse::new(message))).into_response()
        }
        AppError::Validation(message) => {
            (StatusCode::BAD_REQUEST, Json(ErrorResponse::new(message))).into_response()
        }
        // The refusal code is a GraphQL-side contract; over REST this stays the
        // validation failure it is.
        AppError::ValidationRefused { message, .. }
        | AppError::ValidationRefusedWithCount { message, .. }
        | AppError::LocationPlanRefused { message, .. }
        | AppError::LocationRootRefused { message, .. }
        | AppError::PublicUrlRejected { message, .. } => {
            (StatusCode::BAD_REQUEST, Json(ErrorResponse::new(message))).into_response()
        }
        // The retired direct root write is a GraphQL-side contract too; over
        // REST it stays the validation failure it is.
        AppError::DirectRootWriteRetired { message, .. } => {
            (StatusCode::BAD_REQUEST, Json(ErrorResponse::new(message))).into_response()
        }
        AppError::NoAutoEligibleRelease { .. } => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new(
                "no auto-eligible release found".to_string(),
            )),
        )
            .into_response(),
        AppError::PluginInstallInProgress(message) | AppError::LocationOperationBusy(message) => {
            (StatusCode::CONFLICT, Json(ErrorResponse::new(message))).into_response()
        }
        error @ AppError::DiscoveryPresentationSuperseded { .. } => (
            StatusCode::CONFLICT,
            Json(ErrorResponse::new(error.to_string())),
        )
            .into_response(),
        AppError::NotFound(message) | AppError::NotFoundReason { message, .. } => {
            (StatusCode::NOT_FOUND, Json(ErrorResponse::new(message))).into_response()
        }
        AppError::DownloadFeedbackTimeout(message) => (
            StatusCode::GATEWAY_TIMEOUT,
            Json(ErrorResponse::new(message)),
        )
            .into_response(),
        AppError::DownloadSubmitAmbiguous(message) => {
            (StatusCode::BAD_GATEWAY, Json(ErrorResponse::new(message))).into_response()
        }
        AppError::DownloadSubmitAmbiguousWithClient { message, .. } => {
            (StatusCode::BAD_GATEWAY, Json(ErrorResponse::new(message))).into_response()
        }
        AppError::DownloadSubmitRejected(message) => {
            (StatusCode::BAD_REQUEST, Json(ErrorResponse::new(message))).into_response()
        }
        // A plugin failure is an upstream failure; its sentence is the host's
        // own and is not masked. The reason is a GraphQL-side contract.
        AppError::DownloadSourceGone(message)
        | AppError::DownloadSubmitUnavailable(message)
        | AppError::DownloadSubmitFailoverExhausted(message)
        | AppError::PluginFailed { message, .. } => {
            (StatusCode::BAD_GATEWAY, Json(ErrorResponse::new(message))).into_response()
        }
        AppError::ArchiveExtractionPluginRequired { message, .. } => {
            (StatusCode::CONFLICT, Json(ErrorResponse::new(message))).into_response()
        }
        AppError::ArchiveExtractionFailed { message }
        | AppError::ArchivePasswordRequired { message } => {
            (StatusCode::BAD_REQUEST, Json(ErrorResponse::new(message))).into_response()
        }
        AppError::ArchiveExtractionTimedOut { message } => (
            StatusCode::GATEWAY_TIMEOUT,
            Json(ErrorResponse::new(message)),
        )
            .into_response(),
        AppError::TemporaryUnavailable {
            message,
            retry_after,
            ..
        } => {
            let mut response = (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ErrorResponse::new(message)),
            )
                .into_response();
            if let Some(delay) = retry_after
                && let Ok(value) = HeaderValue::from_str(&delay.as_secs().to_string())
            {
                response.headers_mut().insert(header::RETRY_AFTER, value);
            }
            response
        }
        AppError::NewznabQuotaExceeded { message, .. } => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ErrorResponse::new(message)),
        )
            .into_response(),
        AppError::MfaStepUpRequired(message)
        | AppError::ReauthenticationRequired(message)
        | AppError::TotpEnrollmentRequired(message)
        | AppError::MfaEnrollmentRequired(message)
        | AppError::PasswordChangeRequired(message)
        | AppError::TotpInvalidCode(message)
        | AppError::TotpRecoveryCodeUsed(message) => {
            (StatusCode::UNAUTHORIZED, Json(ErrorResponse::new(message))).into_response()
        }
        AppError::Canceled(message) => (
            StatusCode::REQUEST_TIMEOUT,
            Json(ErrorResponse::new(message)),
        )
            .into_response(),
        AppError::ManualReconciliationRequired(message)
        | AppError::ManualReconciliationRefused { message, .. } => {
            (StatusCode::CONFLICT, Json(ErrorResponse::new(message))).into_response()
        }
        error @ (AppError::ImportSourceInspection { .. }
        | AppError::UnsupportedImportSource { .. }
        | AppError::ImportSourceChanged { .. }) => {
            let error_id = Id::new().0;
            tracing::error!(
                error_id = %error_id,
                error_kind = "ImportSource",
                error = %error,
                "masked internal import source error"
            );
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::with_error_id(
                    INTERNAL_SERVER_ERROR_MESSAGE.to_string(),
                    error_id,
                )),
            )
                .into_response()
        }
        AppError::ImportEvidenceUnavailable(message)
        | AppError::Repository(message)
        | AppError::RepositoryFailed { message, .. }
        | AppError::RepositoryFailedWithFacts { message, .. }
        | AppError::RepositoryFailure { message, .. } => {
            let error_id = Id::new().0;
            tracing::error!(
                error_id = %error_id,
                error_kind = "Repository",
                error = %message,
                "masked internal repository error"
            );
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::with_error_id(
                    INTERNAL_SERVER_ERROR_MESSAGE.to_string(),
                    error_id,
                )),
            )
                .into_response()
        }
    }
}

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
pub(crate) mod integration_test_common;

#[cfg(test)]
mod tests {
    use super::integration_test_common as common;
    use super::*;
    use std::assert_matches;

    use axum::Router;
    use axum::body::to_bytes;
    use axum::http::HeaderValue;
    use axum::routing::{get, post};
    use serde_json::Value;
    use std::net::{Ipv4Addr, Ipv6Addr};
    use std::sync::{
        LazyLock, Mutex,
        atomic::{AtomicUsize, Ordering},
    };
    use tower::ServiceExt;

    static ENV_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

    struct AvatarCountingVerifier {
        fetch_calls: Arc<AtomicUsize>,
    }

    #[async_trait::async_trait]
    impl scryer_application::ExternalIdentityVerifier for AvatarCountingVerifier {
        async fn verify_plex(
            &self,
            _: &str,
            _: Option<&str>,
            _: &str,
        ) -> AppResult<scryer_application::VerifiedExternalIdentity> {
            Err(AppError::Repository("not configured".into()))
        }

        async fn discover_plex_servers(
            &self,
            _: &str,
        ) -> AppResult<Vec<scryer_application::PlexServerDiscovery>> {
            Ok(Vec::new())
        }

        async fn verify_jellyfin(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &str,
        ) -> AppResult<scryer_application::VerifiedExternalIdentity> {
            Err(AppError::Repository("not configured".into()))
        }

        async fn test_jellyfin_connection(&self, _: &str) -> AppResult<()> {
            Ok(())
        }

        async fn test_jellyfin_api_key(&self, _: &str, _: &str) -> AppResult<()> {
            Ok(())
        }

        async fn exchange_jellyfin_admin_api_key(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &str,
        ) -> AppResult<String> {
            Err(AppError::Repository("not configured".into()))
        }

        async fn list_jellyfin_users(
            &self,
            _: &str,
            _: &str,
            _: Option<&str>,
        ) -> AppResult<Vec<scryer_application::JellyfinServerUser>> {
            Ok(Vec::new())
        }

        async fn fetch_emby_user_avatar(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &str,
            _: &str,
        ) -> AppResult<Option<scryer_application::EmbyAvatar>> {
            self.fetch_calls.fetch_add(1, Ordering::SeqCst);
            Ok(Some(scryer_application::EmbyAvatar {
                content_type: "image/png".into(),
                bytes: vec![1, 2, 3],
                etag: None,
                last_modified: None,
            }))
        }

        async fn list_plex_users(
            &self,
            _: &str,
            _: Option<&str>,
        ) -> AppResult<Vec<scryer_application::PlexServerUser>> {
            Ok(Vec::new())
        }
    }

    #[tokio::test]
    async fn emby_avatar_handler_requires_full_scope_and_manage_users_before_upstream() {
        use scryer_application::MediaServerConnectionRepository as _;
        use scryer_application::testing::AppUseCaseTestExt as _;

        let context = common::TestContext::new().await;
        let fetch_calls = Arc::new(AtomicUsize::new(0));
        let connection_store = Arc::new(
            scryer_infrastructure_library::media::servers::MediaServerConnectionStore::new(
                context.db.datastore(),
                context.db.encryption_key_state(),
            ),
        );
        let app = context.app.with_test_overrides(|builder| {
            builder
                .with_media_server_connection_store(connection_store.clone())
                .with_external_identity_verifier(Arc::new(AvatarCountingVerifier {
                    fetch_calls: Arc::clone(&fetch_calls),
                }))
        });
        let now = chrono::Utc::now();
        connection_store
            .create(scryer_domain::MediaServerConnection {
                id: "emby-main".into(),
                provider: scryer_domain::MediaServerProvider::Emby,
                display_name: "Emby".into(),
                base_url: "https://emby.example.test".into(),
                external_url: None,
                enabled: true,
                login_enabled: true,
                linking_enabled: false,
                auto_add_enabled: false,
                default_app_permissions: AppPermissionMask::NONE,
                default_library_grants: Vec::new(),
                machine_id: None,
                api_key: Some("emby-admin-key".into()),
                emby_server_id: Some("emby-server".into()),
                emby_connect_enabled: false,
                silo_api_url: None,
                silo_server_id: None,
                path_mappings: Vec::new(),
                created_at: now,
                updated_at: now,
            })
            .await
            .expect("create Emby connection");

        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("default administrator");
        let ordinary = context
            .app
            .create_user(
                &admin,
                "avatar-ordinary".into(),
                "ordinary-password".into(),
                AppPermissionMask::NONE,
                Vec::new(),
            )
            .await
            .expect("create ordinary actor");
        let manager = context
            .app
            .create_user(
                &admin,
                "avatar-manager".into(),
                "manager-password".into(),
                AppPermissionMask::MANAGE_USERS,
                Vec::new(),
            )
            .await
            .expect("create ManageUsers actor");
        let ordinary_token = app
            .issue_access_token(&ordinary)
            .await
            .expect("issue ordinary token");
        let mfa_enrollment_token = app
            .issue_mfa_enrollment_token(&ordinary, false, false, None)
            .await
            .expect("issue MFA enrollment token");
        let manager_token = app
            .issue_access_token(&manager)
            .await
            .expect("issue ManageUsers token");

        let state = AuthState {
            app,
            schema: context.schema.clone(),
            auth_runtime: AuthRuntimeStateHandle::new(auth_enabled_snapshot()),
            rate_limiter: ScryerRateLimiter::from_env(Default::default()),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        };
        let router = Router::new()
            .route(
                "/api/media-server-avatars/{connection_id}/{user_id}/{image_tag}",
                get(emby_avatar_handler),
            )
            .with_state(state);
        let request = |token: Option<&str>| {
            let mut request = Request::builder()
                .uri("/api/media-server-avatars/emby-main/external-user/avatar-tag")
                .body(Body::empty())
                .expect("avatar request");
            if let Some(token) = token {
                request.headers_mut().insert(
                    header::AUTHORIZATION,
                    HeaderValue::from_str(&format!("Bearer {token}")).expect("authorization"),
                );
            }
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
            request
        };

        for token in [
            None,
            Some("invalid-token"),
            Some(mfa_enrollment_token.as_str()),
        ] {
            let response = router
                .clone()
                .oneshot(request(token))
                .await
                .expect("avatar response");
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
            assert_eq!(fetch_calls.load(Ordering::SeqCst), 0);
        }

        let response = router
            .clone()
            .oneshot(request(Some(&ordinary_token)))
            .await
            .expect("avatar response");
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert_eq!(fetch_calls.load(Ordering::SeqCst), 0);

        let response = router
            .oneshot(request(Some(&manager_token)))
            .await
            .expect("avatar response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(fetch_calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            response.headers()[header::X_CONTENT_TYPE_OPTIONS],
            "nosniff"
        );
        let avatar_bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("avatar bytes");
        assert_eq!(avatar_bytes.as_ref(), &[1, 2, 3]);
    }

    #[tokio::test]
    async fn api_keys_cannot_manage_accounts_and_revoked_keys_are_rejected() {
        let context = common::TestContext::new().await;
        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("default administrator");
        let created = context
            .app
            .create_api_key(
                &admin,
                scryer_application::CreateApiKey::with_everything_offered(
                    "local integration",
                    scryer_application::ApiKeyExpiryPreset::Never,
                ),
            )
            .await
            .expect("create API key");
        // A full access key, as a key made before key permissions is: even
        // it must not pass configuration MFA step-up below.
        sqlx::query("UPDATE api_keys SET access_kind = 'full' WHERE id = ?")
            .bind(&created.api_key.id)
            .execute(context.db.pool())
            .await
            .expect("make the key full access");
        sqlx::query("DELETE FROM permission_sets WHERE api_key_id = ?")
            .bind(&created.api_key.id)
            .execute(context.db.pool())
            .await
            .expect("drop the key's set");
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", created.raw_key))
                .expect("API key authorization header"),
        );
        let state = AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
            auth_runtime: context.auth_runtime.clone(),
            rate_limiter: ScryerRateLimiter::from_env(Default::default()),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        };

        let actor = resolve_actor(
            &state,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))),
        )
        .await
        .expect("authenticate API key")
        .expect("API-key actor");
        assert_eq!(actor.user.username, "api (local integration) obo admin");
        assert_eq!(
            actor.user.authorization.actor_capabilities,
            ActorCapabilityMask::NONE
        );
        assert_matches!(
            context.app.totp_enrollment_start(&actor.user).await,
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
        );

        context
            .settings_store
            .batch_ensure_setting_definitions(vec![
                scryer_infrastructure_sql::types::SettingDefinitionSeed {
                    category: "security".into(),
                    scope: "system".into(),
                    key_name: "auth.mfa.require_config_step_up".into(),
                    data_type: "boolean".into(),
                    default_value_json: "false".into(),
                    is_sensitive: false,
                    validation_json: None,
                },
            ])
            .await
            .expect("seed configuration MFA step-up setting");
        context
            .settings_store
            .upsert_setting_value(
                "system",
                "auth.mfa.require_config_step_up",
                None,
                "true",
                "test",
                None,
            )
            .await
            .expect("enable configuration MFA step-up");
        context
            .auth_runtime
            .apply_saved_security_settings(true, false);
        let router = Router::new()
            .route("/graphql", post(graphql_handler))
            .with_state(state.clone());
        let mut request = Request::builder()
            .method("POST")
            .uri("/graphql")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {}", created.raw_key))
                    .expect("API key authorization header"),
            )
            .body(Body::from(
                r#"{"query":"mutation { createUser(input: { username: \"blocked\", password: \"testpass123\", appPermissions: [], libraryPermissions: [] }) { id } }"}"#,
            ))
            .expect("GraphQL request");
        request
            .extensions_mut()
            .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
        let response = router.oneshot(request).await.expect("GraphQL response");
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("GraphQL response body");
        let body: Value = serde_json::from_slice(&body).expect("GraphQL JSON response");
        assert_eq!(
            body["errors"][0]["extensions"]["code"], "TOTP_ENROLLMENT_REQUIRED",
            "API key must not satisfy configuration MFA step-up: {body}"
        );

        assert!(
            context
                .app
                .revoke_api_key(&admin, &created.api_key.id)
                .await
                .expect("revoke API key")
        );
        assert!(matches!(
            resolve_actor(
                &state,
                &headers,
                Some(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))),
            )
            .await,
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
        ));

        let router = Router::new()
            .route("/graphql", post(graphql_handler))
            .with_state(state);
        let mut request = Request::builder()
            .method("POST")
            .uri("/graphql")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {}", created.raw_key))
                    .expect("API key authorization header"),
            )
            .body(Body::from(r#"{"query":"{ __typename }"}"#))
            .expect("GraphQL request");
        request
            .extensions_mut()
            .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
        let response = router.oneshot(request).await.expect("GraphQL response");
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("GraphQL response body");
        assert!(
            String::from_utf8_lossy(&body).contains("API key is invalid or no longer authorized")
        );
    }

    /// An enrolment string names the address the administrator reached Scryer
    /// at; someone who may not add workers gets neither string nor worker.
    #[tokio::test]
    async fn adding_a_worker_needs_permission_and_names_the_address_reached() {
        use scryer_interface_transcode_link::link::enrol::{CoreAddress, Enrolment};
        let context = common::TestContext::new().await;
        context
            .transcode_link
            .open(context.app.clone())
            .await
            .expect("the link opens");
        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("default administrator");
        let manager = context
            .app
            .create_user(
                &admin,
                "user-manager".into(),
                "manager-password".into(),
                AppPermissionMask::MANAGE_USERS,
                Vec::new(),
            )
            .await
            .expect("create ManageUsers actor");
        let router = Router::new()
            .route("/graphql", post(graphql_handler))
            .with_state(AuthState {
                app: context.app.clone(),
                schema: context.schema.clone(),
                auth_runtime: AuthRuntimeStateHandle::new(auth_enabled_snapshot()),
                rate_limiter: ScryerRateLimiter::from_env(Default::default()),
                ws_origin_policy: WebSocketOriginPolicy::default(),
                list_account_origin_policy: Default::default(),
                authless_web_client_proof: AuthlessWebClientProofState::new(),
            });
        let register = async |user: &scryer_domain::User, name: &str| {
            let token = context
                .app
                .issue_access_token(user)
                .await
                .expect("access token");
            let query = format!(
                "mutation {{ registerTranscodeWorker(name: \"{name}\") {{ enrolmentString }} }}"
            );
            let mut request = Request::builder()
                .method("POST")
                .uri("/graphql")
                .header(header::HOST, "scryer.example:8080")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::from(
                    serde_json::json!({ "query": query }).to_string(),
                ))
                .expect("GraphQL request");
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
            let response = router.clone().oneshot(request).await.expect("answered");
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body");
            serde_json::from_slice::<Value>(&body).expect("JSON")
        };

        let refused = register(&manager, "Refused").await;
        assert!(refused["errors"][0].is_object(), "{refused}");
        assert!(refused["data"]["registerTranscodeWorker"].is_null());
        let workers = context
            .app
            .list_transcode_workers(&admin)
            .await
            .expect("listed")
            .workers;
        assert!(!workers.iter().any(|view| view.worker.name == "Refused"));

        let added = register(&admin, "Desk").await;
        let string = added["data"]["registerTranscodeWorker"]["enrolmentString"]
            .as_str()
            .unwrap_or_else(|| panic!("an enrolment string: {added}"));
        let enrolment = Enrolment::parse(string).expect("the link crate reads it");
        let CoreAddress::Web(address) = enrolment.address else {
            panic!("not a web address");
        };
        assert_eq!(address.to_string(), "http://scryer.example:8080");
    }

    #[tokio::test]
    async fn invalid_bearer_never_falls_back_to_the_authless_default_actor() {
        let context = common::TestContext::new().await;
        let state = AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
            auth_runtime: AuthRuntimeStateHandle::new(auth_disabled_snapshot()),
            rate_limiter: ScryerRateLimiter::from_env(Default::default()),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        };
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer invalid-session-token"),
        );

        let result = resolve_actor(
            &state,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))),
        )
        .await;

        assert!(matches!(
            result,
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
        ));
    }

    #[tokio::test]
    async fn background_restore_http_gate_blocks_aliases_fragments_batches_and_api_keys() {
        tokio::time::timeout(Duration::from_mins(2), async {
        let context = common::TestContext::new().await;
        let administrator = context.app.find_or_create_default_user().await.unwrap();
        context
            .store_app_permissions(
                &administrator.id,
                scryer_domain::AppPermissionMask::MANAGE_SYSTEM_SETTINGS,
            )
            .await;
        let proof = AuthlessWebClientProofState::new();
        let state = AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
            auth_runtime: AuthRuntimeStateHandle::new(auth_disabled_snapshot()),
            rate_limiter: ScryerRateLimiter::from_env(Default::default()),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: proof.clone(),
        };
        let router = Router::new()
            .route("/graphql", post(graphql_handler))
            .with_state(state);
        let request = |payload: Value| {
            let mut request = request_with_peer_and_authless_proof(
                "/graphql",
                SocketAddr::from((Ipv4Addr::LOCALHOST, 3000)),
                &proof,
            );
            *request.method_mut() = Method::POST;
            request.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            *request.body_mut() = Body::from(payload.to_string());
            request
        };
        let response = router.clone().oneshot(request(serde_json::json!({
            "query": "mutation { createMyApiKey(input: { label: \"restore-fixture\", expiry: DAYS_90 }) { apiKey } }"
        }))).await.unwrap();
        let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        let key = body["data"]["createMyApiKey"]["apiKey"]
            .as_str()
            .expect("fixture key");
        // Outside restore, unclassifiable and mixed requests reach the schema
        // and get its ordinary answer, never a restore refusal.
        for payload in [
            serde_json::json!({"query": "query {"}),
            serde_json::json!({"query": "query A { titles { id } } query B { titles { id } }"}),
            serde_json::json!({"query": "query { restoreStatus { id } titles { id } }"}),
            serde_json::json!([{ "query": "{ restoreStatus { id } }" }, { "query": "{ titles { id } }" }]),
        ] {
            let response = router.clone().oneshot(request(payload.clone())).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK, "{payload}");
            let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            for item in body.as_array().cloned().unwrap_or_else(|| vec![body.clone()]) {
                for error in item["errors"].as_array().cloned().unwrap_or_default() {
                    assert!(error["extensions"]["reason"].is_null(), "{payload}: {body}");
                }
            }
        }
        // A mixed request that waits for an apply would hold the admission
        // lease its own drain waits for, so it is refused even outside restore.
        let response = router
            .clone()
            .oneshot(request(serde_json::json!({
                "query": "mutation { applyRestoreBundle(uploadId: \"fixture\") { summary { totalRows } } __typename }"
            })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            body["errors"][0]["extensions"]["reason"],
            "RESTORE_OPERATION_INVALID"
        );
        let (attempt, _) = context
            .app
            .restore_coordinator()
            .start(
                context.app_data_dir.path(),
                "fixture",
                scryer_application::RestoreJobKind::Apply,
            )
            .unwrap();
        for payload in [
            serde_json::json!({"query": "query {"}),
            serde_json::json!({"query": "query A { titles { id } } query B { titles { id } }"}),
            serde_json::json!({"query": "query restoreStatus { renamed: titles { id } }"}),
            serde_json::json!({"query": "query { ...Fields } fragment Fields on Query { titles { id } }"}),
            serde_json::json!({"query": "query { restoreStatus { id } titles { id } }"}),
            serde_json::json!([{ "query": "{ restoreStatus { id } }" }, { "query": "{ titles { id } }" }]),
        ] {
            for api_key in [false, true] {
                let mut request = request(payload.clone());
                if api_key {
                    request.headers_mut().insert(
                        header::AUTHORIZATION,
                        HeaderValue::from_str(&format!("Bearer {key}")).unwrap(),
                    );
                }
                let response = router.clone().oneshot(request).await.unwrap();
                assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
                let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
                let body: Value = serde_json::from_slice(&bytes).unwrap();
                assert_eq!(
                    body["errors"][0]["extensions"]["reason"],
                    "RESTORE_MAINTENANCE_ACTIVE"
                );
            }
        }
        for _ in 0..2 {
            let response = router
                .clone()
                .oneshot(request(serde_json::json!({
                    "query": "{ restoreStatus { id phase } }"
                })))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(body["data"]["restoreStatus"]["id"], attempt.id, "{body}");
        }
        }).await.expect("HTTP restore fixture must finish");
    }

    #[tokio::test]
    async fn authless_browser_session_can_create_an_admin_api_key() {
        let context = common::TestContext::new().await;
        let proof_state = AuthlessWebClientProofState::new();
        let state = AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
            auth_runtime: AuthRuntimeStateHandle::new(auth_disabled_snapshot()),
            rate_limiter: ScryerRateLimiter::from_env(Default::default()),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: proof_state.clone(),
        };
        let router = Router::new()
            .route("/graphql", post(graphql_handler))
            .with_state(state);
        let mut request = request_with_peer_and_authless_proof(
            "/graphql",
            SocketAddr::from((Ipv4Addr::LOCALHOST, 3000)),
            &proof_state,
        );
        *request.method_mut() = Method::POST;
        request.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        *request.body_mut() = Body::from(
            r#"{"query":"mutation { createMyApiKey(input: { label: \"browser\", expiry: DAYS_90 }) { apiKey } }"}"#,
        );

        let response = router.oneshot(request).await.expect("GraphQL response");
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("GraphQL response body");
        let body: Value = serde_json::from_slice(&body).expect("GraphQL JSON response");
        let raw_key = body["data"]["createMyApiKey"]["apiKey"]
            .as_str()
            .unwrap_or_else(|| panic!("unexpected authless API-key response: {body}"));
        let authenticated = context
            .app
            .authenticate_api_key(raw_key)
            .await
            .expect("created API key authenticates");
        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("default administrator");
        assert_eq!(authenticated.user.id, admin.id);
        assert_eq!(authenticated.user.username, admin.username);
    }

    #[tokio::test]
    async fn websocket_invalid_bearer_never_falls_back_to_authless_access() {
        let context = common::TestContext::new().await;
        let proof_state = AuthlessWebClientProofState::new();
        let (headers, proof) = authless_ws_proof_headers(&proof_state);

        let result = resolve_ws_connection_init_actor(
            &context.app,
            WsConnectionInitActorRequest {
                auth_enabled: false,
                local_bypass_active: false,
                initial_actor: Some(authless_ws_test_actor()),
                auth_value: Some("Bearer invalid-session-token"),
                authless_proof_required: true,
                proof_state: &proof_state,
                headers: &headers,
                proof_value: Some(&proof),
            },
        )
        .await;

        let error = match result {
            Ok(_) => panic!("invalid WebSocket credentials must not fall back to authless access"),
            Err(error) => error,
        };
        let wire = serde_json::to_value(unpositioned_graphql_error(to_gql_error(error))).unwrap();
        assert_eq!(wire["extensions"]["code"], "UNAUTHORIZED");
    }

    #[tokio::test]
    async fn websocket_connection_init_rejections_name_the_condition() {
        let context = common::TestContext::new().await;
        let proof_state = AuthlessWebClientProofState::new();
        let (headers, proof) = authless_ws_proof_headers(&proof_state);
        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("isolated administrator");
        let issued_key = context
            .app
            .create_api_key(
                &admin,
                scryer_application::CreateApiKey::with_everything_offered(
                    "WebSocket refusal fixture",
                    scryer_application::ApiKeyExpiryPreset::Never,
                ),
            )
            .await
            .expect("isolated API key");
        assert!(
            context
                .app
                .authenticate_api_key(&issued_key.raw_key)
                .await
                .is_ok()
        );
        assert!(is_api_key_credential(&issued_key.raw_key));
        assert!(proof_state.validate_headers(&headers, Some(&proof)));
        assert!(!proof_state.validate_headers(&headers, None));
        let api_key = format!("Bearer {}", issued_key.raw_key);
        for (auth, proof_value, reason) in [
            (
                Some(api_key.as_str()),
                Some(proof.as_str()),
                crate::error_reasons::HttpReason::WebsocketApiKeyUnsupported.code(),
            ),
            (
                Some("Basic invalid"),
                Some(proof.as_str()),
                crate::error_reasons::HttpReason::AuthorizationHeaderInvalid.code(),
            ),
            (
                None,
                None,
                crate::error_reasons::HttpReason::WebsocketClientProofRequired.code(),
            ),
        ] {
            let result = resolve_ws_connection_init_actor(
                &context.app,
                WsConnectionInitActorRequest {
                    auth_enabled: false,
                    local_bypass_active: false,
                    initial_actor: Some(authless_ws_test_actor()),
                    auth_value: auth,
                    authless_proof_required: true,
                    proof_state: &proof_state,
                    headers: &headers,
                    proof_value,
                },
            )
            .await;
            let error = match result {
                Ok(_) => {
                    panic!("refused WebSocket initialization must not acquire authless access")
                }
                Err(error) => error,
            };
            let wire =
                serde_json::to_value(unpositioned_graphql_error(to_gql_error(error))).unwrap();
            assert_eq!(wire["extensions"]["code"], "UNAUTHORIZED");
            assert_eq!(wire["extensions"]["reason"], reason);
            assert!(wire.get("locations").is_none());
        }
    }

    #[tokio::test]
    async fn only_a_refused_credential_refuses_a_websocket_sign_in() {
        let failed = tokio_util::sync::CancellationToken::new();
        let refused = tokio::time::timeout(
            Duration::from_mins(1),
            refuse_ws_sign_in(AppError::Unauthorized("invalid token".into()), &failed),
        )
        .await
        .expect("a refused credential is answered");
        assert_eq!(refused.sent_code(), Some("UNAUTHORIZED"));
        assert!(!failed.is_cancelled());

        tokio::time::timeout(Duration::from_mins(1), async {
            tokio::select! {
                biased;
                _ = refuse_ws_sign_in(
                    AppError::Repository("database is locked".into()),
                    &failed,
                ) => panic!("a failed lookup must not refuse the sign-in"),
                () = failed.cancelled() => {}
            }
        })
        .await
        .expect("a failed lookup ends the connection");
    }

    /// The options are those of the `/graphql` route.
    async fn post_to_graphql_transport(
        content_type: &str,
        preflight: bool,
        body: String,
    ) -> StatusCode {
        async fn accept(_request: graphql_turbo_axum::GraphQLBatchRequest) -> StatusCode {
            StatusCode::NO_CONTENT
        }
        let router = axum::Router::new().route(
            "/graphql",
            axum::routing::post(accept)
                .layer(graphql_turbo_axum::GraphQLOptions(graphql_request_options())),
        );
        let mut request =
            http::Request::post("/graphql").header(header::CONTENT_TYPE, content_type);
        if preflight {
            request = request.header("x-graphql-turbo-preflight", "1");
        }
        tower::ServiceExt::oneshot(router, request.body(Body::from(body)).unwrap())
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn graphql_json_bodies_are_read_up_to_the_message_limit() {
        let body = |size: usize| {
            let mut body = String::from(r#"{"query":"{ __typename }"}"#);
            body.extend(std::iter::repeat_n(' ', size - body.len()));
            body
        };
        let json = "application/json";
        assert_eq!(
            post_to_graphql_transport(json, false, body(GRAPHQL_MAX_MESSAGE_BYTES)).await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            post_to_graphql_transport(json, false, body(GRAPHQL_MAX_MESSAGE_BYTES + 1)).await,
            StatusCode::PAYLOAD_TOO_LARGE
        );
    }

    #[tokio::test]
    async fn graphql_uploads_need_the_preflight_header() {
        let body = concat!(
            "--b\r\nContent-Disposition: form-data; name=\"operations\"\r\n\r\n",
            r#"{"query":"query($file: Upload) { __typename }","variables":{"file":null}}"#,
            "\r\n--b\r\nContent-Disposition: form-data; name=\"map\"\r\n\r\n",
            r#"{"0":["variables.file"]}"#,
            "\r\n--b\r\nContent-Disposition: form-data; name=\"0\"; filename=\"a.enc\"\r\n\r\n",
            "fixture\r\n--b--\r\n",
        );
        let multipart = "multipart/form-data; boundary=b";
        assert_eq!(
            post_to_graphql_transport(multipart, true, body.into()).await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            post_to_graphql_transport(multipart, false, body.into()).await,
            StatusCode::BAD_REQUEST
        );
    }

    #[test]
    fn an_upload_is_recognised_from_the_request_head() {
        let uploads = |method: Method, content_types: &[&'static str]| {
            let mut headers = HeaderMap::new();
            for content_type in content_types {
                headers.append(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
            }
            graphql_request_uploads(&method, &headers)
        };
        assert!(uploads(Method::POST, &["multipart/form-data; boundary=b"]));
        assert!(uploads(Method::POST, &["Multipart/Form-Data;boundary=b"]));
        assert!(uploads(Method::POST, &["multipart/form-data"]));
        assert!(uploads(
            Method::POST,
            &["application/json", "multipart/form-data; boundary=b"]
        ));
        assert!(!uploads(Method::POST, &["application/json"]));
        assert!(!uploads(
            Method::POST,
            &["application/graphql-response+json"]
        ));
        assert!(!uploads(Method::POST, &[]));
        assert!(!uploads(Method::GET, &["multipart/form-data; boundary=b"]));
    }

    /// A body that records whether anything read it.
    fn watched_body(body: &'static str) -> (Body, Arc<std::sync::atomic::AtomicBool>) {
        let read = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = read.clone();
        let stream = futures_util::stream::once(async move {
            flag.store(true, Ordering::SeqCst);
            Ok::<_, std::convert::Infallible>(axum::body::Bytes::from_static(body.as_bytes()))
        });
        (Body::from_stream(stream), read)
    }

    #[tokio::test]
    async fn an_upload_is_read_only_for_an_admitted_caller() {
        use crate::initial_auth::SetupAdmission;
        use scryer_application::initial_auth::SetupState;
        const UPLOAD: &str = concat!(
            "--b\r\nContent-Disposition: form-data; name=\"operations\"\r\n\r\n",
            r#"{"query":"query($file: Upload) { __typename }","variables":{"file":null}}"#,
            "\r\n--b\r\nContent-Disposition: form-data; name=\"map\"\r\n\r\n",
            r#"{"0":["variables.file"]}"#,
            "\r\n--b\r\nContent-Disposition: form-data; name=\"0\"; filename=\"a.enc\"\r\n\r\n",
            "fixture\r\n--b--\r\n",
        );
        const JSON: &str = r#"{"query":"{ __typename }"}"#;
        const MULTIPART: &str = "multipart/form-data; boundary=b";

        let context = common::TestContext::new().await;
        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("administrator");
        let api_key = context
            .app
            .create_api_key(
                &admin,
                scryer_application::CreateApiKey::with_everything_offered(
                    "upload fixture",
                    scryer_application::ApiKeyExpiryPreset::Never,
                ),
            )
            .await
            .expect("API key")
            .raw_key;
        let session = context
            .app
            .issue_access_token(&admin)
            .await
            .expect("session token");
        let proof = AuthlessWebClientProofState::new();
        let router = |snapshot| {
            Router::new()
                .route(
                    "/graphql",
                    post(graphql_handler)
                        .layer(graphql_turbo_axum::GraphQLOptions(graphql_request_options())),
                )
                .with_state(AuthState {
                    app: context.app.clone(),
                    schema: context.schema.clone(),
                    auth_runtime: AuthRuntimeStateHandle::new(snapshot),
                    rate_limiter: ScryerRateLimiter::from_env(Default::default()),
                    ws_origin_policy: WebSocketOriginPolicy::default(),
                    list_account_origin_policy: Default::default(),
                    authless_web_client_proof: proof.clone(),
                })
        };
        let open = auth_disabled_snapshot();
        let mut login = auth_disabled_snapshot();
        login.effective_form_login_enabled = true;

        // Who asks, and whether their upload is read.
        let bearer = |token: &str| Some(format!("Bearer {token}"));
        type Case<'a, S> = (&'a str, S, Option<String>, Option<SetupState>, bool, bool);
        let cases: [Case<'_, _>; 9] = [
            ("nobody", &login, None, None, false, false),
            (
                "a bad token",
                &login,
                bearer("not-a-token"),
                None,
                false,
                false,
            ),
            ("a session", &login, bearer(&session), None, false, true),
            ("an API key", &login, bearer(&api_key), None, false, true),
            (
                "nobody, login off, no proof",
                &open,
                None,
                None,
                false,
                false,
            ),
            ("the web client, login off", &open, None, None, true, true),
            (
                "first-run choice",
                &login,
                None,
                Some(SetupState::Choice),
                false,
                true,
            ),
            (
                "first-run password",
                &login,
                None,
                Some(SetupState::PasswordReplacement {
                    user_id: admin.id.clone(),
                }),
                false,
                false,
            ),
            (
                "nobody, set up",
                &login,
                None,
                Some(SetupState::Complete),
                false,
                false,
            ),
        ];
        for (who, snapshot, authorization, setup, web_client, admitted) in cases {
            let (body, read) = watched_body(UPLOAD);
            let mut request = request_with_peer_and_authless_proof(
                "/graphql",
                SocketAddr::from((Ipv4Addr::LOCALHOST, 3000)),
                &proof,
            );
            *request.method_mut() = Method::POST;
            if !web_client {
                request.headers_mut().remove(AUTHLESS_WEB_CLIENT_HEADER);
            }
            request
                .headers_mut()
                .insert(header::CONTENT_TYPE, HeaderValue::from_static(MULTIPART));
            request
                .headers_mut()
                .insert("x-graphql-turbo-preflight", HeaderValue::from_static("1"));
            if let Some(authorization) = authorization {
                request.headers_mut().insert(
                    header::AUTHORIZATION,
                    HeaderValue::from_str(&authorization).unwrap(),
                );
            }
            let first_run = matches!(setup, Some(SetupState::Choice));
            if let Some(setup) = setup {
                request.extensions_mut().insert(SetupAdmission(Some(setup)));
            }
            *request.body_mut() = body;
            let response = tokio::time::timeout(
                Duration::from_mins(1),
                router(snapshot.clone()).oneshot(request),
            )
            .await
            .expect("answered")
            .unwrap();
            let status = response.status();
            let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
            let text = String::from_utf8_lossy(&bytes);
            assert_eq!(
                read.load(Ordering::SeqCst),
                admitted,
                "{who}: {status} {text}"
            );
            if who == "nobody" {
                assert_eq!(status, StatusCode::UNAUTHORIZED, "{text}");
                let answer: Value = serde_json::from_slice(&bytes).unwrap();
                assert_eq!(
                    answer["errors"][0]["extensions"]["code"],
                    "AUTHENTICATION_REQUIRED"
                );
            } else if admitted && !first_run {
                assert_eq!(status, StatusCode::OK, "{who}: {text}");
            } else {
                // First-run setup reads the body, then allows its own
                // operations only, and this is not one of them.
                assert!(status.is_client_error(), "{who}: {status} {text}");
            }
        }

        // A JSON body is read and answered without anyone signed in.
        let (body, read) = watched_body(JSON);
        let mut request = Request::post("/graphql")
            .header(header::CONTENT_TYPE, "application/json")
            .body(body)
            .unwrap();
        request
            .extensions_mut()
            .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
        let response = tokio::time::timeout(Duration::from_mins(1), router(login).oneshot(request))
            .await
            .expect("answered")
            .unwrap();
        assert!(read.load(Ordering::SeqCst));
        let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
        let answer: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(answer["data"]["__typename"], "QueryRoot", "{answer}");
    }

    /// Mutations whose sign-in field follows more selections than are read.
    fn sign_in_past_the_selection_budget() -> [String; 2] {
        let login = r#"login(input: { username: "a", password: "b" }) { token }"#;
        let repeated = "...F ".repeat(2_000);
        let listed = (0..2_000).fold(String::new(), |fields, index| {
            fields + &format!("a{index}: __typename ")
        });
        [
            format!("mutation {{ {repeated} {login} }} fragment F on Mutation {{ __typename }}"),
            format!("mutation {{ {listed} {login} }}"),
        ]
    }

    fn is_authentication_refusal(response: &Value) -> bool {
        response["errors"][0]["extensions"]["code"]
            == GraphqlErrorCode::AuthenticationMutationSingleFieldRequired.code()
            && response["data"].is_null()
    }

    #[tokio::test]
    async fn http_refuses_sign_in_past_the_selection_budget() {
        let context = common::TestContext::new().await;
        let mut login = auth_disabled_snapshot();
        login.effective_form_login_enabled = true;
        let router = Router::new()
            .route(
                "/graphql",
                post(graphql_handler)
                    .layer(graphql_turbo_axum::GraphQLOptions(graphql_request_options())),
            )
            .with_state(AuthState {
                app: context.app.clone(),
                schema: context.schema.clone(),
                auth_runtime: AuthRuntimeStateHandle::new(login),
                rate_limiter: ScryerRateLimiter::for_authentication_test(100, 100, 100, 100),
                ws_origin_policy: WebSocketOriginPolicy::default(),
                list_account_origin_policy: Default::default(),
                authless_web_client_proof: AuthlessWebClientProofState::new(),
            });
        let send = async |body: Value| {
            let mut request = Request::post("/graphql")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap();
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
            let response =
                tokio::time::timeout(Duration::from_mins(1), router.clone().oneshot(request))
                    .await
                    .expect("answered")
                    .unwrap();
            let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
            serde_json::from_slice::<Value>(&bytes).unwrap()
        };
        let plain = "{ __typename }";
        for query in sign_in_past_the_selection_budget() {
            let single = send(serde_json::json!({ "query": query })).await;
            assert!(is_authentication_refusal(&single), "{single}");
            let batch = send(serde_json::json!([{ "query": plain }, { "query": query }])).await;
            assert!(is_authentication_refusal(&batch), "{batch}");
        }
    }

    #[tokio::test]
    async fn websocket_refuses_sign_in_past_the_selection_budget() {
        let context = common::TestContext::new().await;
        let (_explorer_sender, explorer_session) = tokio::sync::watch::channel(None);
        let executor = ContextualGraphqlExecutor::new(ContextualGraphqlExecutorConfig {
            explorer_session,
            schema: context.schema.clone(),
            app: context.app.clone(),
            connection_context: Default::default(),
            oauth_session: Default::default(),
            rate_limit_user_id: Default::default(),
            rate_limiter: ScryerRateLimiter::for_authentication_test(100, 100, 100, 100),
            rate_limit_provenance: RateLimitProvenance::direct(IpAddr::V4(Ipv4Addr::LOCALHOST)),
        });
        for query in sign_in_past_the_selection_budget() {
            let answers = tokio::time::timeout(Duration::from_mins(1), async {
                let answered = executor.execute(GraphQLRequest::new(query.as_str())).await;
                let mut streamed =
                    Executor::execute_stream(&executor, GraphQLRequest::new(query.as_str()), None);
                let first = streamed.next().await.expect("an answer");
                assert!(streamed.next().await.is_none(), "one answer only");
                [answered, first]
            })
            .await
            .expect("answered");
            for answer in answers {
                let answer = serde_json::to_value(&answer).unwrap();
                assert!(is_authentication_refusal(&answer), "{answer}");
            }
        }
    }

    #[tokio::test]
    async fn account_link_origin_rejects_spoofed_http_headers_in_single_and_batch_requests() {
        tokio::time::timeout(Duration::from_mins(1), async {
            let context = common::TestContext::new().await;
            let admin = context.app.find_or_create_default_user().await.expect("administrator");
            let api_key = context.app.create_api_key(&admin, scryer_application::CreateApiKey::with_everything_offered("origin boundary", scryer_application::ApiKeyExpiryPreset::Never)).await.expect("API key");
            crate::settings_bootstrap::seed_service_setting_definitions(context.settings_store.clone())
                .await
                .expect("seed setting definitions");
            context.app.install_public_url(
                scryer_application::public_url::PublicUrlPolicy::new(None, None),
                scryer_application::public_url::InstanceAddressing {
                    base_path: "/scryer".into(),
                    ..Default::default()
                },
            );
            let origin_policy = crate::list_account_origin::ListAccountOriginPolicy::new(
                context.app.public_url_runtime(),
                "127.0.0.1:8080".parse().expect("bind"),
                false,
                crate::list_account_origin::InterfaceAddresses::fixed(Vec::new()),
            );
            assert!(!origin_policy.request_context().approved_origins().await.contains(&"https://media.home".to_string()));

            // A saved public URL applies to the next request without a restart.
            let settings = context.app.update_service_settings(&admin, scryer_application::UpdateServiceSettings {
                tls_cert_path: None,
                tls_key_path: None,
                trusted_proxy_ips: None,
                reset_trusted_proxy_ips: false,
                public_url: Some("https://media.home/scryer/".into()),
                reset_public_url: false,
                acknowledge_passkey_impact: false,
                bind_host: None,
                reset_bind_host: false,
            }).await.expect("save public URL");
            assert_eq!(settings.public_url.effective.as_deref(), Some("https://media.home/scryer"));
            let approved = origin_policy.request_context().approved_origins().await.to_vec();
            assert!(approved.contains(&"https://media.home".to_string()));
            assert!(approved.contains(&"http://127.0.0.1:8080".to_string()));
            assert!(!approved.contains(&"https://attacker.invalid".to_string()));

            let state = AuthState {
                app: context.app.clone(),
                schema: context.schema.clone(),
                auth_runtime: context.auth_runtime.clone(),
                rate_limiter: ScryerRateLimiter::from_env(Default::default()),
                ws_origin_policy: WebSocketOriginPolicy::default(),
                list_account_origin_policy: origin_policy.clone(),
                authless_web_client_proof: AuthlessWebClientProofState::new(),
            };
            let router = Router::new().route("/graphql", post(graphql_handler)).with_state(state);
            let operation = serde_json::json!({
                "query": "mutation { startListAccountLink(provider: \"trakt\", origin: \"https://attacker.invalid\") { sessionId } }"
            });
            for body in [operation.clone(), serde_json::json!([operation])] {
                let request = Request::builder()
                    .method(Method::POST)
                    .uri("/graphql")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {}", api_key.raw_key))
                    .header(header::HOST, "attacker.invalid")
                    .header(header::ORIGIN, "https://attacker.invalid")
                    .header("x-forwarded-host", "attacker.invalid")
                    .header("x-forwarded-proto", "https")
                    .extension(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 45000))))
                    .body(Body::from(body.to_string())).expect("GraphQL request");
                let response = router.clone().oneshot(request).await.expect("GraphQL response");
                assert_eq!(response.status(), StatusCode::OK);
                let bytes = to_bytes(response.into_body(), 64 * 1024).await.expect("response body");
                let response: Value = serde_json::from_slice(&bytes).expect("GraphQL JSON");
                let result = response.as_array().map_or(&response, |batch| &batch[0]);
                assert_eq!(result["errors"][0]["extensions"]["code"], "LIST_ACCOUNT_ORIGIN_NOT_ALLOWED");
                assert!(result["data"].is_null());
            }
        }).await.expect("HTTP origin boundary check completes");
    }

    fn clear_cors_env() {
        // SAFETY: tests serialize access to process env via ENV_LOCK.
        unsafe {
            std::env::remove_var(CORS_ALLOWED_ORIGINS_ENV);
            std::env::remove_var(WS_ALLOWED_ORIGINS_ENV);
            std::env::remove_var(PRODUCTION_CORS_OPT_IN_ENV);
            std::env::remove_var(WEB_UI_URL_ENV);
        }
    }

    #[test]
    fn default_cors_origins_match_runtime_mode() {
        let _guard = ENV_LOCK.lock().expect("env lock poisoned");
        clear_cors_env();

        let origins = default_cors_allowed_origins_for_mode(cfg!(debug_assertions));
        let dev_origins = default_cors_allowed_origins_for_mode(true);
        let release_origins = default_cors_allowed_origins_for_mode(false);

        if cfg!(debug_assertions) {
            assert!(
                origins
                    .iter()
                    .any(|origin| origin == "http://localhost:3000")
            );
        } else {
            assert!(origins.is_empty());
        }
        assert!(
            dev_origins
                .iter()
                .any(|origin| origin == "http://localhost:3000")
        );
        assert!(release_origins.is_empty());
    }

    #[test]
    fn web_ui_origin_only_extends_dev_mode_defaults() {
        let _guard = ENV_LOCK.lock().expect("env lock poisoned");
        clear_cors_env();
        // SAFETY: tests serialize access to process env via ENV_LOCK.
        unsafe {
            std::env::set_var(WEB_UI_URL_ENV, "http://127.0.0.1:4545/app");
        }

        let origins = default_cors_allowed_origins_for_mode(cfg!(debug_assertions));
        let dev_origins = default_cors_allowed_origins_for_mode(true);
        let release_origins = default_cors_allowed_origins_for_mode(false);

        if cfg!(debug_assertions) {
            assert!(
                origins
                    .iter()
                    .any(|origin| origin == "http://127.0.0.1:4545")
            );
            assert!(
                origins
                    .iter()
                    .any(|origin| origin == "http://localhost:4545")
            );
            assert!(
                origins
                    .iter()
                    .any(|origin| origin == "http://host.docker.internal:4545")
            );
        } else {
            assert!(origins.is_empty());
        }

        assert!(
            dev_origins
                .iter()
                .any(|origin| origin == "http://127.0.0.1:4545")
        );
        assert!(
            dev_origins
                .iter()
                .any(|origin| origin == "http://localhost:4545")
        );
        assert!(
            dev_origins
                .iter()
                .any(|origin| origin == "http://host.docker.internal:4545")
        );
        assert!(release_origins.is_empty());
        clear_cors_env();
    }

    #[test]
    fn cors_env_rejects_wildcard_origins() {
        let _guard = ENV_LOCK.lock().expect("env lock poisoned");
        clear_cors_env();
        // SAFETY: tests serialize access to process env via ENV_LOCK.
        unsafe {
            std::env::set_var(
                CORS_ALLOWED_ORIGINS_ENV,
                "*, http://*, https://*, http://localhost:3000",
            );
        }

        let config = CorsConfig::from_env_for_mode(true);

        assert!(!config.allow_all);
        assert!(config.is_allowed("http://localhost:3000"));
        assert!(!config.is_allowed("http://evil.example"));
        assert!(
            !config
                .allowed_origins
                .iter()
                .any(|origin| matches!(origin.as_str(), "*" | "http://*" | "https://*"))
        );
        clear_cors_env();
    }

    #[test]
    fn release_mode_ignores_cors_env_without_opt_in() {
        let _guard = ENV_LOCK.lock().expect("env lock poisoned");
        clear_cors_env();
        // SAFETY: tests serialize access to process env via ENV_LOCK.
        unsafe {
            std::env::set_var(CORS_ALLOWED_ORIGINS_ENV, "http://localhost:3000");
        }

        let config = CorsConfig::from_env_for_mode(false);

        assert!(!config.allow_all);
        assert!(config.allowed_origins.is_empty());
        assert!(!config.is_allowed("http://localhost:3000"));
        clear_cors_env();
    }

    #[test]
    fn release_mode_ignores_cors_env_even_with_legacy_opt_in() {
        let _guard = ENV_LOCK.lock().expect("env lock poisoned");
        clear_cors_env();
        // SAFETY: tests serialize access to process env via ENV_LOCK.
        unsafe {
            std::env::set_var(CORS_ALLOWED_ORIGINS_ENV, "http://localhost:3000/app");
            std::env::set_var(PRODUCTION_CORS_OPT_IN_ENV, "1");
        }

        let config = CorsConfig::from_env_for_mode(false);

        assert!(!config.allow_all);
        assert!(config.allowed_origins.is_empty());
        assert!(!config.is_allowed("http://localhost:3000"));
        assert!(!config.is_allowed("http://127.0.0.1:3000"));
        clear_cors_env();
    }

    #[test]
    fn websocket_origin_parser_rejects_wildcards() {
        let origins =
            parse_websocket_allowed_origins("*, http://*, https://*, http://localhost:3000/app");

        assert_eq!(origins, vec!["http://localhost:3000"]);
    }

    #[test]
    fn release_mode_ignores_websocket_env_without_opt_in() {
        let _guard = ENV_LOCK.lock().expect("env lock poisoned");
        clear_cors_env();
        // SAFETY: tests serialize access to process env via ENV_LOCK.
        unsafe {
            std::env::set_var(WS_ALLOWED_ORIGINS_ENV, "http://localhost:3000");
        }

        let cors = CorsConfig {
            allow_all: false,
            allowed_origins: Vec::new(),
        };
        let policy = WebSocketOriginPolicy::from_env_for_mode(&cors, false);

        assert!(policy.allowed_origins.is_empty());
        clear_cors_env();
    }

    #[test]
    fn release_mode_ignores_websocket_env_even_with_legacy_opt_in() {
        let _guard = ENV_LOCK.lock().expect("env lock poisoned");
        clear_cors_env();
        // SAFETY: tests serialize access to process env via ENV_LOCK.
        unsafe {
            std::env::set_var(WS_ALLOWED_ORIGINS_ENV, "http://localhost:3000/app");
            std::env::set_var(PRODUCTION_CORS_OPT_IN_ENV, "1");
        }

        let cors = CorsConfig {
            allow_all: false,
            allowed_origins: Vec::new(),
        };
        let policy = WebSocketOriginPolicy::from_env_for_mode(&cors, false);

        assert!(policy.allowed_origins.is_empty());
        clear_cors_env();
    }

    fn graphql_error_response_with_code(code: GraphqlErrorCode) -> graphql_turbo::BatchResponse {
        let mut extensions = ErrorExtensionValues::default();
        extensions.set("code", code.code());
        let mut error = ServerError::new("graphQL error", None);
        *error.extensions_mut() = extensions;
        graphql_turbo::BatchResponse::Single(GraphQLResponse::from_errors(vec![error]))
    }

    #[test]
    fn graphql_authentication_required_response_uses_unauthorized_status() {
        let response = graphql_error_response_with_code(GraphqlErrorCode::AuthenticationRequired);

        assert_eq!(graphql_response_status(&response), StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn graphql_mfa_step_up_response_uses_step_up_status() {
        let response = graphql_error_response_with_code(GraphqlErrorCode::MfaStepUpRequired);

        assert_eq!(
            graphql_response_status(&response),
            StatusCode::from_u16(MFA_STEP_UP_REQUIRED_STATUS_CODE).unwrap()
        );
    }

    #[test]
    fn graphql_non_mfa_error_response_keeps_ok_status() {
        let response = graphql_error_response_with_code(GraphqlErrorCode::ValidationError);

        assert_eq!(graphql_response_status(&response), StatusCode::OK);
    }

    #[test]
    fn graphql_batched_mfa_step_up_response_uses_step_up_status() {
        let mut extensions = ErrorExtensionValues::default();
        extensions.set("code", GraphqlErrorCode::MfaStepUpRequired.code());
        let mut error = ServerError::new("MFA step-up required", None);
        *error.extensions_mut() = extensions;
        let response = graphql_turbo::BatchResponse::Batch(vec![
            GraphQLResponse::new(graphql_turbo::Value::Null),
            GraphQLResponse::from_errors(vec![error]),
        ]);

        assert_eq!(
            graphql_response_status(&response),
            StatusCode::from_u16(MFA_STEP_UP_REQUIRED_STATUS_CODE).unwrap()
        );
    }

    #[test]
    fn graphql_batched_authentication_required_takes_precedence_over_step_up() {
        let mut auth_extensions = ErrorExtensionValues::default();
        auth_extensions.set("code", GraphqlErrorCode::AuthenticationRequired.code());
        let mut auth_error = ServerError::new("authentication required", None);
        *auth_error.extensions_mut() = auth_extensions;

        let mut mfa_extensions = ErrorExtensionValues::default();
        mfa_extensions.set("code", GraphqlErrorCode::MfaStepUpRequired.code());
        let mut mfa_error = ServerError::new("MFA step-up required", None);
        *mfa_error.extensions_mut() = mfa_extensions;

        let response = graphql_turbo::BatchResponse::Batch(vec![
            GraphQLResponse::from_errors(vec![mfa_error]),
            GraphQLResponse::from_errors(vec![auth_error]),
        ]);

        assert_eq!(graphql_response_status(&response), StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn graphql_timeout_response_reports_execution_timeout() {
        let response = graphql_execution_timeout_response();
        let body = serde_json::to_value(&response).expect("timeout response serializes");
        let timeout_seconds = graphql_post_execution_timeout().as_secs();

        assert_eq!(
            body["errors"][0]["message"],
            format!("GraphQL request timed out after {timeout_seconds} seconds")
        );
        assert_eq!(
            body["errors"][0]["extensions"]["code"],
            GraphqlErrorCode::GraphqlExecutionTimeout.code()
        );
        assert_eq!(
            body["errors"][0]["extensions"]["timeoutSeconds"],
            timeout_seconds
        );
    }

    #[test]
    fn graphql_timeout_covers_default_and_configured_feedback_windows() {
        assert_eq!(
            graphql_post_execution_timeout_for(
                scryer_outbound_http::DEFAULT_DOWNLOAD_CLIENT_FEEDBACK_TIMEOUT,
            ),
            Duration::from_secs(310)
        );
        assert_eq!(
            graphql_post_execution_timeout_for(Duration::from_mins(10)),
            Duration::from_secs(605)
        );
    }

    #[tokio::test]
    async fn repository_error_response_masks_details_and_includes_error_id() {
        let response = map_app_error(AppError::Repository(
            "database password leaked in upstream detail".into(),
        ));

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read response body");
        let body_text = String::from_utf8(body.to_vec()).expect("response body is utf8");
        let body: Value = serde_json::from_str(&body_text).expect("response body is json");

        assert_eq!(body["error"], INTERNAL_SERVER_ERROR_MESSAGE);
        assert!(
            body["error_id"]
                .as_str()
                .is_some_and(|value| !value.is_empty())
        );
        assert!(!body_text.contains("database password"));
        assert!(!body_text.contains("upstream detail"));
    }

    #[test]
    fn unpositioned_graphql_error_keeps_masking_and_extensions_without_a_location() {
        let error = AppError::Repository("private durability detail".into());
        let wire = serde_json::to_value(unpositioned_graphql_error(to_gql_error(error))).unwrap();
        assert_eq!(wire["message"], INTERNAL_SERVER_ERROR_MESSAGE);
        assert_eq!(wire["extensions"]["code"], "INTERNAL_ERROR");
        assert!(
            wire["extensions"]["errorId"]
                .as_str()
                .is_some_and(|id| !id.is_empty())
        );
        assert!(wire.get("locations").is_none());
        assert!(wire.get("path").is_none());
        assert!(!wire.to_string().contains("private durability detail"));
    }

    scryer_application::reason_codes! {
        /// One reason for each coded refusal.
        enum HttpTestReason {
            /// The caller may not do this.
            Unauthorized => "HTTP_TEST_AUTH",
            /// The item does not exist.
            Absent => "HTTP_TEST_ABSENT",
            /// The request is not valid.
            Invalid => "HTTP_TEST_INVALID",
        }
    }

    #[tokio::test]
    async fn coded_errors_preserve_rest_status_and_repository_masking() {
        for (error, status) in [
            (
                AppError::unauthorized_reason(HttpTestReason::Unauthorized, "diagnostic"),
                StatusCode::UNAUTHORIZED,
            ),
            (
                AppError::not_found_reason(HttpTestReason::Absent, "diagnostic"),
                StatusCode::NOT_FOUND,
            ),
            (
                AppError::validation_refused(HttpTestReason::Invalid, "diagnostic"),
                StatusCode::BAD_REQUEST,
            ),
            (
                AppError::repository_failure(
                    scryer_application::RepositoryErrorKind::UniqueViolation,
                    "private database detail",
                ),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
            (
                AppError::RepositoryFailed {
                    message: "private filesystem detail".into(),
                    reason: "IMPORT_PERMISSION_DENIED",
                },
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
        ] {
            let response = map_app_error(error);
            assert_eq!(response.status(), status);
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let body = String::from_utf8(body.to_vec()).unwrap();
            assert!(!body.contains("private"));
        }
    }

    #[tokio::test]
    async fn location_operation_busy_response_is_an_actionable_conflict() {
        let message = "title is locked by a library operation";
        let response = map_app_error(AppError::LocationOperationBusy(message.into()));

        assert_eq!(response.status(), StatusCode::CONFLICT);

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read response body");
        let body: Value = serde_json::from_slice(&body).expect("response body is json");
        assert_eq!(body["error"], message);
        assert!(body.get("error_id").is_none());
    }

    #[tokio::test]
    async fn validation_error_response_omits_error_id() {
        let response = map_app_error(AppError::Validation("bad request".into()));

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read response body");
        let body: Value = serde_json::from_slice(&body).expect("response body is json");

        assert_eq!(body["error"], "bad request");
        assert!(body.get("error_id").is_none());
    }

    #[tokio::test]
    async fn temporary_unavailable_response_preserves_retry_after() {
        let response = map_app_error(AppError::temporary_unavailable(
            "subtitle provider is temporarily deferred",
            Some(Duration::from_mins(2)),
        ));

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(
            response.headers().get(header::RETRY_AFTER),
            Some(&HeaderValue::from_static("120"))
        );

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read response body");
        let body: Value = serde_json::from_slice(&body).expect("response body is json");
        assert_eq!(body["error"], "subtitle provider is temporarily deferred");
        assert!(body.get("error_id").is_none());
    }

    #[test]
    fn local_network_ip_ranges_match_expected_blocks() {
        assert!(is_local_network_ip(IpAddr::V4(Ipv4Addr::new(10, 1, 2, 3))));
        assert!(is_local_network_ip(IpAddr::V4(Ipv4Addr::new(
            172, 16, 0, 1
        ))));
        assert!(is_local_network_ip(IpAddr::V4(Ipv4Addr::new(
            172, 31, 255, 254
        ))));
        assert!(is_local_network_ip(IpAddr::V4(Ipv4Addr::new(
            192, 168, 5, 10
        ))));
        assert!(!is_local_network_ip(IpAddr::V4(Ipv4Addr::new(
            172, 15, 0, 1
        ))));
        assert!(!is_local_network_ip(IpAddr::V4(Ipv4Addr::new(
            172, 32, 0, 1
        ))));
        assert!(is_local_network_ip(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))));
        assert!(is_local_network_ip(IpAddr::V4(Ipv4Addr::new(
            169, 254, 10, 20
        ))));
        assert!(is_local_network_ip(IpAddr::V6(Ipv6Addr::LOCALHOST)));
        assert!(is_local_network_ip(IpAddr::V6(Ipv6Addr::new(
            0xfc00, 0, 0, 0, 0, 0, 0, 1
        ))));
        assert!(is_local_network_ip(IpAddr::V6(Ipv6Addr::new(
            0xfe80, 0, 0, 0, 0, 0, 0, 1
        ))));
        assert!(!is_local_network_ip(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))));
        assert!(!is_local_network_ip(IpAddr::V6(Ipv6Addr::new(
            0x2001, 0x4860, 0, 0, 0, 0, 0, 0x8888
        ))));
    }

    fn auth_disabled_snapshot() -> scryer_interface::context::AuthRuntimeStateSnapshot {
        scryer_interface::context::AuthRuntimeStateSnapshot {
            form_login_enabled: false,
            skip_login_for_local_ips: false,
            effective_form_login_enabled: false,
            webauthn_configured: false,
            passkey_enabled: false,
            env_override_active: false,
            env_override_description: None,
            epoch: 1,
        }
    }

    pub(super) fn auth_enabled_snapshot() -> scryer_interface::context::AuthRuntimeStateSnapshot {
        scryer_interface::context::AuthRuntimeStateSnapshot {
            form_login_enabled: true,
            skip_login_for_local_ips: false,
            effective_form_login_enabled: true,
            webauthn_configured: false,
            passkey_enabled: false,
            env_override_active: false,
            env_override_description: None,
            epoch: 1,
        }
    }

    fn protected_authless_policy() -> AuthlessAccessPolicy {
        AuthlessAccessPolicy {
            allow_unauthenticated_public_access: false,
        }
    }

    fn public_authless_policy() -> AuthlessAccessPolicy {
        AuthlessAccessPolicy {
            allow_unauthenticated_public_access: true,
        }
    }

    #[test]
    fn authless_guard_allows_auth_enabled_requests() {
        let headers = HeaderMap::new();
        let decision = authless_access_decision(
            &auth_enabled_snapshot(),
            protected_authless_policy(),
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
        );

        assert_eq!(decision, AuthlessAccessDecision::Allow);
    }

    #[test]
    fn authless_guard_allows_private_and_loopback_clients() {
        let headers = HeaderMap::new();
        for addr in [
            SocketAddr::from((Ipv4Addr::LOCALHOST, 3000)),
            SocketAddr::from((Ipv4Addr::new(10, 1, 2, 3), 3000)),
            SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000)),
            SocketAddr::from((Ipv4Addr::new(192, 168, 1, 25), 3000)),
            SocketAddr::from((Ipv4Addr::new(169, 254, 10, 20), 3000)),
            SocketAddr::from((Ipv6Addr::LOCALHOST, 3000)),
            SocketAddr::from((Ipv6Addr::new(0xfc00, 0, 0, 0, 0, 0, 0, 1), 3000)),
            SocketAddr::from((Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 1), 3000)),
        ] {
            assert_eq!(
                authless_access_decision(
                    &auth_disabled_snapshot(),
                    protected_authless_policy(),
                    &headers,
                    Some(addr),
                ),
                AuthlessAccessDecision::Allow,
                "{addr} should be allowed"
            );
        }
    }

    #[test]
    fn authless_guard_rejects_public_clients() {
        let headers = HeaderMap::new();

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
            ),
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicPeer(IpAddr::V4(
                Ipv4Addr::new(8, 8, 8, 8)
            )))
        );
        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((
                    Ipv6Addr::new(0x2001, 0x4860, 0, 0, 0, 0, 0, 0x8888),
                    3000,
                ))),
            ),
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicPeer(IpAddr::V6(
                Ipv6Addr::new(0x2001, 0x4860, 0, 0, 0, 0, 0, 0x8888)
            )))
        );
    }

    #[test]
    fn authless_guard_public_override_allows_public_clients() {
        let headers = HeaderMap::new();
        let decision = authless_access_decision(
            &auth_disabled_snapshot(),
            public_authless_policy(),
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
        );

        assert_eq!(decision, AuthlessAccessDecision::Allow);
    }

    #[tokio::test]
    async fn authless_guard_public_override_allowlist_allows_matching_ip() {
        let headers = HeaderMap::new();
        let allowlist = AuthlessAccessAllowlist::parse("8.8.8.8");

        assert_eq!(
            authless_access_decision_with_allowlist(
                &auth_disabled_snapshot(),
                public_authless_policy(),
                &allowlist,
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
            )
            .await,
            AuthlessAccessDecision::Allow
        );
    }

    #[tokio::test]
    async fn authless_guard_allowlist_implies_public_access_for_matching_ip() {
        let headers = HeaderMap::new();
        let allowlist = AuthlessAccessAllowlist::parse("8.8.8.8");

        assert_eq!(
            authless_access_decision_with_allowlist(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &allowlist,
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
            )
            .await,
            AuthlessAccessDecision::Allow
        );
    }

    #[tokio::test]
    async fn authless_guard_public_override_allowlist_ignores_invalid_entries_when_valid_remains() {
        let headers = HeaderMap::new();
        let allowlist = AuthlessAccessAllowlist::parse("https://bad.example, 8.8.8.8");

        assert!(allowlist.is_configured());
        assert_eq!(
            authless_access_decision_with_allowlist(
                &auth_disabled_snapshot(),
                public_authless_policy(),
                &allowlist,
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
            )
            .await,
            AuthlessAccessDecision::Allow
        );
        assert_eq!(
            authless_access_decision_with_allowlist(
                &auth_disabled_snapshot(),
                public_authless_policy(),
                &allowlist,
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 4, 4), 3000))),
            )
            .await,
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicPeer(IpAddr::V4(
                Ipv4Addr::new(8, 8, 4, 4)
            )))
        );
    }

    #[tokio::test]
    async fn authless_guard_public_override_allowlist_rejects_unlisted_ip() {
        let headers = HeaderMap::new();
        let allowlist = AuthlessAccessAllowlist::parse("203.0.113.10");

        assert_eq!(
            authless_access_decision_with_allowlist(
                &auth_disabled_snapshot(),
                public_authless_policy(),
                &allowlist,
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
            )
            .await,
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicPeer(IpAddr::V4(
                Ipv4Addr::new(8, 8, 8, 8)
            )))
        );
    }

    #[tokio::test]
    async fn authless_guard_public_override_allowlist_matches_ipv4_and_ipv6_cidr() {
        let headers = HeaderMap::new();
        let allowlist = AuthlessAccessAllowlist::parse("8.8.8.0/24,2001:4860::/32");

        assert_eq!(
            authless_access_decision_with_allowlist(
                &auth_disabled_snapshot(),
                public_authless_policy(),
                &allowlist,
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
            )
            .await,
            AuthlessAccessDecision::Allow
        );
        assert_eq!(
            authless_access_decision_with_allowlist(
                &auth_disabled_snapshot(),
                public_authless_policy(),
                &allowlist,
                &headers,
                Some(SocketAddr::from((
                    Ipv6Addr::new(0x2001, 0x4860, 0, 0, 0, 0, 0, 0x8888),
                    3000,
                ))),
            )
            .await,
            AuthlessAccessDecision::Allow
        );
    }

    #[tokio::test]
    async fn authless_guard_public_override_allowlist_matches_cached_dns_host() {
        let headers = HeaderMap::new();
        let allowlist = AuthlessAccessAllowlist::parse("home.example.test");
        allowlist
            .cache_host_for_test(
                "home.example.test",
                vec![IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))],
            )
            .await;

        assert_eq!(
            authless_access_decision_with_allowlist(
                &auth_disabled_snapshot(),
                public_authless_policy(),
                &allowlist,
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
            )
            .await,
            AuthlessAccessDecision::Allow
        );
    }

    #[test]
    fn authless_guard_public_override_allows_public_peer() {
        let headers = HeaderMap::new();

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                public_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
            ),
            AuthlessAccessDecision::Allow
        );
    }

    #[test]
    fn authless_guard_does_not_trust_forwarded_headers_from_public_peer() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("192.168.1.25"));

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
            ),
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicPeer(IpAddr::V4(
                Ipv4Addr::new(8, 8, 8, 8)
            )))
        );
    }

    #[test]
    fn authless_guard_rejects_forwarded_proto_without_client_ip() {
        let mut headers = HeaderMap::new();
        headers.insert(X_FORWARDED_PROTO, HeaderValue::from_static("https"));

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            ),
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::MalformedForwardedClient)
        );
    }

    #[test]
    fn authless_guard_rejects_public_forwarded_client_through_private_peer() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("8.8.8.8"));

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            ),
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicForwardedClient(
                IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))
            ))
        );
    }

    #[tokio::test]
    async fn authless_guard_public_override_allowlist_allows_matching_forwarded_client() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("8.8.8.8"));
        let allowlist = AuthlessAccessAllowlist::parse("8.8.8.8");

        assert_eq!(
            authless_access_decision_with_allowlist(
                &auth_disabled_snapshot(),
                public_authless_policy(),
                &allowlist,
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            )
            .await,
            AuthlessAccessDecision::Allow
        );
    }

    #[test]
    fn authless_guard_rejects_public_ip_anywhere_in_forwarded_for_chain() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 8.8.8.8"),
        );

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            ),
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicForwardedClient(
                IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))
            ))
        );
    }

    #[test]
    fn authless_guard_rejects_public_ip_anywhere_in_forwarded_header_chain() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::FORWARDED,
            HeaderValue::from_static("for=192.168.1.25;proto=https, for=8.8.8.8"),
        );

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            ),
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicForwardedClient(
                IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))
            ))
        );
    }

    #[test]
    fn authless_guard_allows_private_forwarded_client_through_private_peer() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("192.168.1.25"));

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            ),
            AuthlessAccessDecision::Allow
        );
    }

    #[test]
    fn authless_guard_allows_private_forwarded_chain_through_private_peer() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 172.18.0.5"),
        );

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            ),
            AuthlessAccessDecision::Allow
        );
    }

    #[test]
    fn authless_guard_allows_forwarded_proto_with_private_client_chain() {
        let mut headers = HeaderMap::new();
        headers.insert(X_FORWARDED_PROTO, HeaderValue::from_static("https"));
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 172.18.0.5"),
        );

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            ),
            AuthlessAccessDecision::Allow
        );
    }

    #[test]
    fn authless_guard_rejects_malformed_forwarded_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("not-an-ip"));

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            ),
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::MalformedForwardedClient)
        );
    }

    #[test]
    fn authless_guard_rejects_malformed_ip_anywhere_in_forwarded_chain() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, not-an-ip"),
        );

        assert_eq!(
            authless_access_decision(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &headers,
                Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
            ),
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::MalformedForwardedClient)
        );
    }

    fn authless_guard_test_app(
        snapshot: scryer_interface::context::AuthRuntimeStateSnapshot,
        policy: AuthlessAccessPolicy,
    ) -> Router {
        authless_guard_test_app_with_proof_state(
            snapshot,
            policy,
            AuthlessWebClientProofState::new(),
        )
    }

    fn authless_guard_test_app_with_proof_state(
        snapshot: scryer_interface::context::AuthRuntimeStateSnapshot,
        policy: AuthlessAccessPolicy,
        _web_client_proof: AuthlessWebClientProofState,
    ) -> Router {
        authless_guard_test_app_with_allowlist(snapshot, policy, AuthlessAccessAllowlist::default())
    }

    fn authless_guard_test_app_with_allowlist(
        snapshot: scryer_interface::context::AuthRuntimeStateSnapshot,
        policy: AuthlessAccessPolicy,
        allowlist: AuthlessAccessAllowlist,
    ) -> Router {
        let state = AuthlessAccessGuardState {
            auth_runtime: AuthRuntimeStateHandle::new(snapshot),
            policy,
            allowlist,
            local_trust: LocalTrustContext::default(),
            transcode_link: Default::default(),
        };
        Router::new()
            .route("/graphql", get(|| async { "graphql ok" }))
            .route("/graphql/ws", get(|| async { "ws ok" }))
            .layer(axum::middleware::from_fn_with_state(
                state,
                enforce_authless_access_guard,
            ))
    }

    fn authless_web_client_test_app(
        snapshot: scryer_interface::context::AuthRuntimeStateSnapshot,
        policy: AuthlessAccessPolicy,
    ) -> Router {
        authless_web_client_test_app_with_allowlist(
            snapshot,
            policy,
            AuthlessAccessAllowlist::default(),
        )
    }

    fn authless_web_client_test_app_with_allowlist(
        snapshot: scryer_interface::context::AuthRuntimeStateSnapshot,
        policy: AuthlessAccessPolicy,
        allowlist: AuthlessAccessAllowlist,
    ) -> Router {
        let state = AuthlessWebClientProofRouteState {
            auth_runtime: AuthRuntimeStateHandle::new(snapshot),
            policy,
            proof: AuthlessWebClientProofState::new(),
            allowlist,
            local_trust: LocalTrustContext::default(),
        };
        Router::new().route(
            "/authless-client",
            get(authless_web_client_proof_handler).with_state(state),
        )
    }

    fn request_with_peer(uri: &str, peer: SocketAddr) -> Request<Body> {
        let mut request = Request::builder()
            .uri(uri)
            .body(Body::empty())
            .expect("request");
        request.extensions_mut().insert(ConnectInfo(peer));
        request
    }

    fn request_with_peer_and_authless_proof(
        uri: &str,
        peer: SocketAddr,
        proof_state: &AuthlessWebClientProofState,
    ) -> Request<Body> {
        let (nonce, proof, _) = proof_state.issue().expect("issue proof");
        let mut request = Request::builder()
            .uri(uri)
            .header(AUTHLESS_WEB_CLIENT_HEADER, proof)
            .header(
                header::COOKIE,
                format!("{AUTHLESS_WEB_CLIENT_COOKIE}={nonce}"),
            )
            .body(Body::empty())
            .expect("request");
        request.extensions_mut().insert(ConnectInfo(peer));
        request
    }

    fn authless_ws_test_actor() -> ResolvedActor {
        ResolvedActor {
            user: scryer_domain::User {
                id: "authless-ws-user".to_string(),
                username: "Anonymous".to_string(),
                password_hash: None,
                password_change_required: false,
                account_kind: Default::default(),
                authorization: Default::default(),
            },
            token_claims: AuthenticatedTokenClaims::default(),
            source: ResolvedActorSource::AuthlessDefault,
            api_key_id: None,
            mcp_access: false,
        }
    }

    fn authless_ws_proof_headers(proof_state: &AuthlessWebClientProofState) -> (HeaderMap, String) {
        let (nonce, proof, _) = proof_state.issue().expect("issue proof");
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_str(&format!("{AUTHLESS_WEB_CLIENT_COOKIE}={nonce}"))
                .expect("cookie header"),
        );
        (headers, proof)
    }

    async fn read_json_response(response: Response) -> Value {
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read response body");
        serde_json::from_slice(&body).expect("json response")
    }

    #[tokio::test]
    async fn authless_guard_middleware_allows_private_graphql_request() {
        let proof_state = AuthlessWebClientProofState::new();
        let app = authless_guard_test_app_with_proof_state(
            auth_disabled_snapshot(),
            protected_authless_policy(),
            proof_state.clone(),
        );

        let response = app
            .oneshot(request_with_peer_and_authless_proof(
                "/graphql",
                SocketAddr::from((Ipv4Addr::new(192, 168, 1, 25), 3000)),
                &proof_state,
            ))
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn authless_guard_middleware_rejects_public_graphql_request() {
        let app = authless_guard_test_app(auth_disabled_snapshot(), protected_authless_policy());

        let response = app
            .oneshot(request_with_peer(
                "/graphql",
                SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
            ))
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn authless_guard_middleware_public_override_allowlist_allows_matching_graphql_request() {
        let proof_state = AuthlessWebClientProofState::new();
        let app = authless_guard_test_app_with_allowlist(
            auth_disabled_snapshot(),
            public_authless_policy(),
            AuthlessAccessAllowlist::parse("8.8.8.8"),
        );

        let response = app
            .oneshot(request_with_peer_and_authless_proof(
                "/graphql",
                SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
                &proof_state,
            ))
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn authless_guard_middleware_allowlist_implies_public_access_for_matching_graphql_request()
     {
        let proof_state = AuthlessWebClientProofState::new();
        let app = authless_guard_test_app_with_allowlist(
            auth_disabled_snapshot(),
            protected_authless_policy(),
            AuthlessAccessAllowlist::parse("8.8.8.8"),
        );

        let response = app
            .oneshot(request_with_peer_and_authless_proof(
                "/graphql",
                SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
                &proof_state,
            ))
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn nab_authless_exemption_still_requires_client_auth_and_is_exact() {
        use scryer_application::{
            SettingsRepository, indexer_clients::*, testing::AppUseCaseTestExt,
        };
        use scryer_infrastructure_acquisition::indexers::client_store::IndexerClientStore;
        use scryer_infrastructure_crypto::{
            EncryptionKey, artifact_reference::ArtifactReferenceCipher,
        };

        let context = common::TestContext::new().await;
        context
            .settings_store
            .batch_ensure_setting_definitions(vec![
                scryer_infrastructure_sql::types::SettingDefinitionSeed {
                    category: "ui".into(),
                    scope: scryer_application::SETTINGS_SCOPE_SYSTEM.into(),
                    key_name: scryer_application::EXPERIMENTAL_FEATURES_ENABLED_KEY.into(),
                    data_type: "boolean".into(),
                    default_value_json: "true".into(),
                    is_sensitive: false,
                    validation_json: None,
                },
            ])
            .await
            .unwrap();
        context
            .settings_store
            .upsert_setting_json(
                scryer_application::SETTINGS_SCOPE_SYSTEM,
                scryer_application::EXPERIMENTAL_FEATURES_ENABLED_KEY,
                None,
                "true".into(),
                "test",
                None,
            )
            .await
            .unwrap();
        let store = Arc::new(IndexerClientStore::new(context.db.datastore()));
        let key = issue_indexer_client_key("test-salt").unwrap();
        let now = chrono::Utc::now();
        store
            .save(
                &IndexerClientRecord {
                    id: "public-client".into(),
                    configuration: IndexerClientConfiguration {
                        name: "Public client fixture".into(),
                        enabled: true,
                        protocols: vec![
                            IndexerClientProtocol::Newznab,
                            IndexerClientProtocol::Torznab,
                        ],
                        grants: vec![],
                    },
                    lookup_id: Some(key.lookup_id),
                    secret_hash: Some(key.secret_hash),
                    key_generation: 1,
                    revision: 1,
                    last_used_at: None,
                    last_outcome_code: None,
                    created_at: now,
                    updated_at: now,
                },
                None,
            )
            .await
            .unwrap();
        let app = context
            .app
            .with_test_overrides(|builder| builder.with_indexer_client_repository(store));
        assert!(app.authenticate_api_key(&key.raw_key).await.is_err());
        let graphql = Router::new()
            .route("/graphql", post(graphql_handler))
            .with_state(AuthState {
                app: app.clone(),
                schema: context.schema.clone(),
                auth_runtime: AuthRuntimeStateHandle::new(auth_enabled_snapshot()),
                rate_limiter: ScryerRateLimiter::from_env(Default::default()),
                ws_origin_policy: WebSocketOriginPolicy::default(),
                list_account_origin_policy: Default::default(),
                authless_web_client_proof: AuthlessWebClientProofState::new(),
            });
        let mut request =
            request_with_peer("/graphql", SocketAddr::from((Ipv4Addr::LOCALHOST, 3000)));
        *request.method_mut() = Method::POST;
        request.headers_mut().insert(
            header::AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", key.raw_key)).unwrap(),
        );
        request.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        *request.body_mut() = Body::from(r#"{"query":"{ titles { id } }"}"#);
        let response =
            tokio::time::timeout(std::time::Duration::from_mins(1), graphql.oneshot(request))
                .await
                .unwrap()
                .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let router = crate::nab_api::router(crate::nab_api::NabState {
            app,
            cipher: Arc::new(ArtifactReferenceCipher::new(&EncryptionKey::from_bytes(
                [42; 32],
            ))),
            base_path: String::new(),
            tls: false,
        })
        .route(
            "/newznab/api/extra",
            get(|| async { "must remain guarded" }),
        )
        .layer(axum::middleware::from_fn_with_state(
            AuthlessAccessGuardState {
                auth_runtime: AuthRuntimeStateHandle::new(auth_disabled_snapshot()),
                policy: protected_authless_policy(),
                allowlist: AuthlessAccessAllowlist::default(),
                local_trust: LocalTrustContext::default(),
                transcode_link: Default::default(),
            },
            enforce_authless_access_guard,
        ));
        for prefix in ["", "/scryer"] {
            let mounted = crate::base_path::mount_router(
                router.clone(),
                &crate::base_path::BasePath::from_raw(Some(prefix)),
            );
            for path in ["/newznab/api", "/torznab/api"] {
                for ip in [Ipv4Addr::new(8, 8, 8, 8), Ipv4Addr::LOCALHOST] {
                    for authorized in [false, true] {
                        let mut request = request_with_peer(
                            &format!("{prefix}{path}?t=caps"),
                            SocketAddr::from((ip, 3000)),
                        );
                        if authorized {
                            request
                                .headers_mut()
                                .insert("x-api-key", HeaderValue::from_str(&key.raw_key).unwrap());
                        }
                        let response = tokio::time::timeout(
                            std::time::Duration::from_mins(1),
                            mounted.clone().oneshot(request),
                        )
                        .await
                        .unwrap()
                        .unwrap();
                        assert_eq!(
                            response.status(),
                            if authorized {
                                StatusCode::OK
                            } else {
                                StatusCode::UNAUTHORIZED
                            }
                        );
                    }
                }
            }
        }
        let response = tokio::time::timeout(
            std::time::Duration::from_mins(1),
            router.oneshot(request_with_peer(
                "/newznab/api/extra",
                SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
            )),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn authless_guard_middleware_rejects_public_websocket_route_before_handler() {
        let app = authless_guard_test_app(auth_disabled_snapshot(), protected_authless_policy());

        let response = app
            .oneshot(request_with_peer(
                "/graphql/ws",
                SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
            ))
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    fn local_bypass_snapshot() -> scryer_interface::context::AuthRuntimeStateSnapshot {
        scryer_interface::context::AuthRuntimeStateSnapshot {
            form_login_enabled: true,
            skip_login_for_local_ips: true,
            effective_form_login_enabled: true,
            webauthn_configured: false,
            passkey_enabled: false,
            env_override_active: false,
            env_override_description: None,
            epoch: 1,
        }
    }

    fn host_headers(host: Option<&str>, forwarded_for: Option<&str>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        if let Some(host) = host {
            headers.insert(header::HOST, HeaderValue::from_str(host).unwrap());
        }
        if let Some(forwarded_for) = forwarded_for {
            headers.insert(
                "x-forwarded-for",
                HeaderValue::from_str(forwarded_for).unwrap(),
            );
        }
        headers
    }

    fn peer(ip: [u8; 4]) -> Option<SocketAddr> {
        Some(SocketAddr::from((Ipv4Addr::from(ip), 41_000)))
    }

    #[test]
    fn default_local_trust_context_keeps_the_long_standing_bypass_rule() {
        let snapshot = local_bypass_snapshot();
        let local_trust = LocalTrustContext::default().snapshot();
        let cases = [
            (
                host_headers(Some("attacker.example"), None),
                peer([192, 168, 1, 20]),
            ),
            (host_headers(None, None), peer([127, 0, 0, 1])),
            (
                host_headers(Some("scryer.lan"), Some("192.168.1.30")),
                peer([10, 0, 0, 2]),
            ),
            (
                host_headers(Some("scryer.lan"), Some("8.8.8.8")),
                peer([10, 0, 0, 2]),
            ),
            (host_headers(Some("scryer.lan"), None), peer([8, 8, 8, 8])),
            (host_headers(Some("scryer.lan"), None), None),
        ];
        for (headers, remote_addr) in cases {
            assert_eq!(
                local_ip_bypass_active_with(&snapshot, &local_trust, &headers, remote_addr),
                request_has_trusted_local_provenance(&headers, remote_addr),
                "{headers:?} {remote_addr:?}"
            );
        }
    }

    /// `headers` as they arrive when a plugin of this instance sent them.
    fn sent_by_a_plugin(mut headers: HeaderMap) -> HeaderMap {
        headers.insert(
            scryer_outbound_http::PLUGIN_REQUEST_MARKER_HEADER,
            HeaderValue::from_static(
                scryer_outbound_http::plugin_request_marker().expect("marker"),
            ),
        );
        headers
    }

    #[tokio::test]
    async fn a_plugin_request_gets_no_proof_for_access_without_login() {
        let local_trust = LocalTrustContext::default().snapshot();
        for snapshot in [auth_disabled_snapshot(), local_bypass_snapshot()] {
            let decide = async |headers: HeaderMap| {
                authless_web_client_proof_decision(
                    &snapshot,
                    protected_authless_policy(),
                    &AuthlessAccessAllowlist::default(),
                    &local_trust,
                    &headers,
                    peer([127, 0, 0, 1]),
                )
                .await
            };
            let local = host_headers(Some("127.0.0.1:8080"), None);
            assert_eq!(decide(local.clone()).await, AuthlessAccessDecision::Allow);
            assert_eq!(
                decide(sent_by_a_plugin(local.clone())).await,
                AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PluginRequest)
            );
            // Another process's value is no mark of this one's plugins.
            let mut other = local;
            other.insert(
                scryer_outbound_http::PLUGIN_REQUEST_MARKER_HEADER,
                HeaderValue::from_static("1"),
            );
            assert_eq!(decide(other).await, AuthlessAccessDecision::Allow);
        }
    }

    #[tokio::test]
    async fn a_plugin_request_is_admitted_only_with_a_credential() {
        let context = common::TestContext::new().await;
        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("default administrator");
        let created = context
            .app
            .create_api_key(
                &admin,
                scryer_application::CreateApiKey::with_everything_offered(
                    "local integration",
                    scryer_application::ApiKeyExpiryPreset::Never,
                ),
            )
            .await
            .expect("create API key");
        let local = host_headers(Some("127.0.0.1:8080"), None);
        let mut with_key = local.clone();
        with_key.insert(
            header::AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", created.raw_key))
                .expect("API key authorization header"),
        );
        for snapshot in [auth_disabled_snapshot(), local_bypass_snapshot()] {
            let state = AuthState {
                app: context.app.clone(),
                schema: context.schema.clone(),
                auth_runtime: AuthRuntimeStateHandle::new(snapshot),
                rate_limiter: ScryerRateLimiter::from_env(Default::default()),
                ws_origin_policy: WebSocketOriginPolicy::default(),
                list_account_origin_policy: Default::default(),
                authless_web_client_proof: AuthlessWebClientProofState::new(),
            };
            let actor = resolve_actor(&state, &local, peer([127, 0, 0, 1]))
                .await
                .expect("a local request")
                .expect("a local request needs no login");
            assert_matches!(actor.source, ResolvedActorSource::AuthlessDefault);
            assert!(
                resolve_actor(
                    &state,
                    &sent_by_a_plugin(local.clone()),
                    peer([127, 0, 0, 1])
                )
                .await
                .expect("a plugin request")
                .is_none()
            );
            let actor = resolve_actor(
                &state,
                &sent_by_a_plugin(with_key.clone()),
                peer([127, 0, 0, 1]),
            )
            .await
            .expect("a plugin request with a key")
            .expect("the key's owner");
            assert_matches!(actor.source, ResolvedActorSource::ApiKey);
        }
    }

    #[tokio::test]
    async fn a_plugin_request_cannot_authorize_an_oauth_client_without_a_login() {
        let context = common::TestContext::new().await;
        let router = crate::oauth_routes::oauth_router(crate::oauth_routes::OAuthRouteState {
            app: context.app.clone(),
            base_path: BasePath::from_raw(None),
            auth_runtime: AuthRuntimeStateHandle::new(auth_disabled_snapshot()),
        });
        let decide = |headers: HeaderMap| {
            let mut request = Request::builder()
                .method("POST")
                .uri("/oauth/authorize/decision")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "approved": true,
                        "responseType": "code",
                        "clientId": scryer_application::OAUTH_GENERIC_NATIVE_CLIENT_ID,
                        "redirectUri": "http://127.0.0.1:49152/callback",
                        "codeChallenge": "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
                        "codeChallengeMethod": "S256",
                        "scope": scryer_application::OAUTH_LIBRARY_SCOPE,
                    })
                    .to_string(),
                ))
                .expect("request");
            request.headers_mut().extend(headers);
            router.clone().oneshot(request)
        };
        let local = host_headers(Some("127.0.0.1:8080"), None);
        let person = decide(local.clone()).await.expect("response");
        assert_eq!(person.status(), StatusCode::OK);
        let answer = axum::body::to_bytes(person.into_body(), 64 * 1024)
            .await
            .expect("body");
        assert!(String::from_utf8_lossy(&answer).contains("code="));
        let plugin = decide(sent_by_a_plugin(local)).await.expect("response");
        assert_eq!(plugin.status(), StatusCode::FORBIDDEN);
    }

    const DEVICE_SECRET: &str = "0123456789abcdef0123456789abcdef0123456789abcdef";

    fn device_headers(host: &str, secret: &str) -> HeaderMap {
        let mut headers = host_headers(Some(host), None);
        headers.insert(
            header::COOKIE,
            HeaderValue::from_str(&format!("{}={secret}", crate::device_session::COOKIE))
                .expect("cookie"),
        );
        headers
    }

    #[test]
    fn the_device_session_admits_only_the_apps_own_screen() {
        let session = crate::device_session::DeviceSession::from_secret(DEVICE_SECRET.as_bytes())
            .expect("secret");
        let open = LocalTrustContext::for_test(&[], false, &[], None).snapshot();
        let loopback = peer([127, 0, 0, 1]);
        let own = device_headers("127.0.0.1:8080", DEVICE_SECRET);

        assert!(device_session_proves(Some(&session), &open, &own, loopback));

        // No device session on this server: the cookie means nothing.
        assert!(!device_session_proves(None, &open, &own, loopback));
        // Another app on the device: it reaches loopback but has no secret.
        assert!(!device_session_proves(
            Some(&session),
            &open,
            &host_headers(Some("127.0.0.1:8080"), None),
            loopback
        ));
        assert!(!device_session_proves(
            Some(&session),
            &open,
            &device_headers("127.0.0.1:8080", &DEVICE_SECRET.replace('0', "1")),
            loopback
        ));
        // The secret from anywhere but this device.
        assert!(!device_session_proves(
            Some(&session),
            &open,
            &own,
            peer([192, 168, 1, 20])
        ));
        assert!(!device_session_proves(Some(&session), &open, &own, None));
        // Relayed by a proxy on this device.
        let mut forwarded = own.clone();
        forwarded.insert("x-forwarded-for", HeaderValue::from_static("192.168.1.20"));
        assert!(!device_session_proves(
            Some(&session),
            &open,
            &forwarded,
            loopback
        ));
        // Sent on behalf of another site.
        let mut cross_site = own.clone();
        cross_site.insert("sec-fetch-site", HeaderValue::from_static("cross-site"));
        assert!(!device_session_proves(
            Some(&session),
            &open,
            &cross_site,
            loopback
        ));
    }

    #[test]
    fn the_device_session_honours_the_allowed_host_list() {
        let session = crate::device_session::DeviceSession::from_secret(DEVICE_SECRET.as_bytes())
            .expect("secret");
        let listed = LocalTrustContext::for_test(&["scryer.lan"], false, &[], None).snapshot();
        let loopback = peer([127, 0, 0, 1]);

        assert!(device_session_proves(
            Some(&session),
            &listed,
            &device_headers("127.0.0.1:8080", DEVICE_SECRET),
            loopback
        ));
        assert!(!device_session_proves(
            Some(&session),
            &listed,
            &device_headers("attacker.example", DEVICE_SECRET),
            loopback
        ));
    }

    #[test]
    fn allowed_host_list_refuses_rebinding_hosts_for_the_local_bypass() {
        let snapshot = local_bypass_snapshot();
        let local_trust = LocalTrustContext::for_test(
            &["scryer.lan"],
            false,
            &[],
            Some("https://media.example.com"),
        )
        .snapshot();
        let lan = peer([192, 168, 1, 20]);
        for host in [
            "scryer.lan",
            "scryer.lan:7878",
            "192.168.1.5:7878",
            "localhost:7878",
            "media.example.com",
        ] {
            assert!(
                local_ip_bypass_active_with(
                    &snapshot,
                    &local_trust,
                    &host_headers(Some(host), None),
                    lan
                ),
                "{host} should keep the bypass"
            );
        }
        for host in [
            Some("attacker.example"),
            Some("scryer.lan.attacker.example"),
            None,
        ] {
            assert!(
                !local_ip_bypass_active_with(
                    &snapshot,
                    &local_trust,
                    &host_headers(host, None),
                    lan
                ),
                "{host:?} should lose the bypass"
            );
        }
    }

    #[test]
    fn restricted_local_trust_judges_each_proxy_branch_for_the_bypass() {
        let snapshot = local_bypass_snapshot();
        let restricted = LocalTrustContext::for_test(&[], true, &["10.0.0.2"], None).snapshot();
        let unrestricted = LocalTrustContext::for_test(&[], false, &["10.0.0.2"], None).snapshot();
        let listed = peer([10, 0, 0, 2]);
        let unlisted_lan = peer([192, 168, 1, 40]);
        let bypass = |local_trust: &LocalTrustSnapshot, forwarded: Option<&str>, remote_addr| {
            local_ip_bypass_active_with(
                &snapshot,
                local_trust,
                &host_headers(Some("192.168.1.5"), forwarded),
                remote_addr,
            )
        };

        // A listed proxy must forward an all-local chain.
        assert!(bypass(&restricted, Some("192.168.1.30"), listed));
        assert!(!bypass(&restricted, Some("192.168.1.30, 8.8.8.8"), listed));
        assert!(!bypass(&restricted, None, listed));
        // A peer outside the list is not honored as a proxy.
        assert!(!bypass(&restricted, Some("192.168.1.30"), unlisted_lan));
        // A local peer sending nothing is a direct LAN client.
        assert!(bypass(&restricted, None, unlisted_lan));
        assert!(!bypass(&restricted, None, peer([8, 8, 8, 8])));
        assert!(!bypass(&restricted, None, None));

        // Off, a local proxy without forwarding headers and any local
        // forwarding peer keep today's treatment.
        assert!(bypass(&unrestricted, None, listed));
        assert!(bypass(&unrestricted, Some("192.168.1.30"), unlisted_lan));
    }

    #[tokio::test]
    async fn restricted_local_trust_judges_each_proxy_branch_for_the_authless_guard() {
        let snapshot = auth_disabled_snapshot();
        let allowlist = AuthlessAccessAllowlist::default();
        let restricted = LocalTrustContext::for_test(&[], true, &["10.0.0.2"], None).snapshot();
        let unrestricted = LocalTrustContext::for_test(&[], false, &["10.0.0.2"], None).snapshot();
        async fn decide(
            local_trust: &LocalTrustSnapshot,
            forwarded: Option<&str>,
            remote_addr: Option<SocketAddr>,
        ) -> AuthlessAccessDecision {
            authless_access_decision_with_local_trust(
                &auth_disabled_snapshot(),
                protected_authless_policy(),
                &AuthlessAccessAllowlist::default(),
                local_trust,
                &host_headers(Some("192.168.1.5"), forwarded),
                remote_addr,
            )
            .await
        }
        let listed = peer([10, 0, 0, 2]);
        let unlisted_lan = peer([192, 168, 1, 40]);

        assert_eq!(
            decide(&restricted, Some("192.168.1.30"), listed).await,
            AuthlessAccessDecision::Allow
        );
        assert_eq!(
            decide(&restricted, Some("8.8.8.8"), listed).await,
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicForwardedClient(
                "8.8.8.8".parse().unwrap()
            ))
        );
        assert_eq!(
            decide(&restricted, None, listed).await,
            AuthlessAccessDecision::Reject(
                AuthlessAccessRejectReason::TrustedProxyWithoutForwardedClient(
                    "10.0.0.2".parse().unwrap()
                )
            )
        );
        assert_eq!(
            decide(&restricted, Some("192.168.1.30"), unlisted_lan).await,
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::UntrustedForwardingPeer(
                "192.168.1.40".parse().unwrap()
            ))
        );
        assert_eq!(
            decide(&restricted, None, unlisted_lan).await,
            AuthlessAccessDecision::Allow
        );
        assert_eq!(
            decide(&restricted, None, peer([8, 8, 8, 8])).await,
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::PublicPeer(
                "8.8.8.8".parse().unwrap()
            ))
        );
        assert_eq!(
            decide(&restricted, None, None).await,
            AuthlessAccessDecision::Reject(AuthlessAccessRejectReason::MissingRemoteAddress)
        );

        // Off, the decision is the allowlist decision, whatever the peer.
        for (forwarded, remote_addr) in [
            (None, listed),
            (Some("192.168.1.30"), unlisted_lan),
            (Some("8.8.8.8"), listed),
            (None, peer([8, 8, 8, 8])),
        ] {
            assert_eq!(
                decide(&unrestricted, forwarded, remote_addr).await,
                authless_access_decision_with_allowlist(
                    &snapshot,
                    protected_authless_policy(),
                    &allowlist,
                    &host_headers(Some("192.168.1.5"), forwarded),
                    remote_addr,
                )
                .await
            );
        }
    }

    fn local_trust_guard_app(
        snapshot: scryer_interface::context::AuthRuntimeStateSnapshot,
        local_trust: LocalTrustContext,
    ) -> Router {
        Router::new()
            .route("/graphql", get(|| async { "graphql ok" }))
            .route("/health", get(|| async { "health ok" }))
            .layer(axum::middleware::from_fn_with_state(
                AuthlessAccessGuardState {
                    auth_runtime: AuthRuntimeStateHandle::new(snapshot),
                    policy: protected_authless_policy(),
                    allowlist: AuthlessAccessAllowlist::default(),
                    local_trust,
                    transcode_link: Default::default(),
                },
                enforce_authless_access_guard,
            ))
    }

    async fn response_reason(response: Response) -> Option<String> {
        let body = to_bytes(response.into_body(), 64 * 1024).await.ok()?;
        serde_json::from_slice::<serde_json::Value>(&body).ok()?["reason"]
            .as_str()
            .map(str::to_string)
    }

    #[tokio::test]
    async fn authless_guard_refuses_hosts_outside_the_allowed_list() {
        let app = local_trust_guard_app(
            auth_disabled_snapshot(),
            LocalTrustContext::for_test(&["scryer.lan"], false, &[], None),
        );
        let lan = SocketAddr::from((Ipv4Addr::new(192, 168, 1, 20), 41_000));
        let send = |uri: &str, host: Option<&str>, authorization: bool| {
            let mut request = request_with_peer(uri, lan);
            if let Some(host) = host {
                request
                    .headers_mut()
                    .insert(header::HOST, HeaderValue::from_str(host).unwrap());
            }
            if authorization {
                request.headers_mut().insert(
                    header::AUTHORIZATION,
                    HeaderValue::from_static("Bearer some-token"),
                );
            }
            app.clone().oneshot(request)
        };

        let refused = send("/graphql", Some("attacker.example:7878"), false)
            .await
            .unwrap();
        assert_eq!(refused.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            response_reason(refused).await.as_deref(),
            Some(crate::error_reasons::HttpReason::LocalTrustHostNotAllowed.code())
        );
        let missing = send("/graphql", None, false).await.unwrap();
        assert_eq!(missing.status(), StatusCode::FORBIDDEN);

        for host in ["scryer.lan:7878", "192.168.1.5", "localhost"] {
            let allowed = send("/graphql", Some(host), false).await.unwrap();
            assert_eq!(allowed.status(), StatusCode::OK, "{host}");
        }
        // An HTTP/2 request carries its host in the URI authority.
        let authority = send("http://scryer.lan:7878/graphql", None, false)
            .await
            .unwrap();
        assert_eq!(authority.status(), StatusCode::OK);
        // Credentials and health checks have checks of their own.
        let credential = send("/graphql", Some("attacker.example"), true)
            .await
            .unwrap();
        assert_eq!(credential.status(), StatusCode::OK);
        let health = send("/health", Some("attacker.example"), false)
            .await
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn authless_guard_ignores_the_host_with_the_default_policy_or_form_login() {
        let lan = SocketAddr::from((Ipv4Addr::new(192, 168, 1, 20), 41_000));
        for app in [
            local_trust_guard_app(auth_disabled_snapshot(), LocalTrustContext::default()),
            local_trust_guard_app(
                auth_enabled_snapshot(),
                LocalTrustContext::for_test(&["scryer.lan"], false, &[], None),
            ),
        ] {
            let mut request = request_with_peer("/graphql", lan);
            request
                .headers_mut()
                .insert(header::HOST, HeaderValue::from_static("attacker.example"));
            assert_eq!(app.oneshot(request).await.unwrap().status(), StatusCode::OK);
        }
    }

    #[tokio::test]
    async fn authless_proof_is_refused_for_hosts_outside_the_allowed_list() {
        for snapshot in [auth_disabled_snapshot(), local_bypass_snapshot()] {
            let app = Router::new().route(
                "/authless-client",
                get(authless_web_client_proof_handler).with_state(
                    AuthlessWebClientProofRouteState {
                        auth_runtime: AuthRuntimeStateHandle::new(snapshot),
                        policy: protected_authless_policy(),
                        proof: AuthlessWebClientProofState::new(),
                        allowlist: AuthlessAccessAllowlist::default(),
                        local_trust: LocalTrustContext::for_test(&["scryer.lan"], false, &[], None),
                    },
                ),
            );
            let lan = SocketAddr::from((Ipv4Addr::new(192, 168, 1, 20), 41_000));
            let send = |host: &'static str| {
                let mut request = request_with_peer("/authless-client", lan);
                request
                    .headers_mut()
                    .insert(header::HOST, HeaderValue::from_static(host));
                app.clone().oneshot(request)
            };
            let refused = send("attacker.example").await.unwrap();
            assert_eq!(refused.status(), StatusCode::FORBIDDEN);
            assert_eq!(
                response_reason(refused).await.as_deref(),
                Some(crate::error_reasons::HttpReason::LocalTrustHostNotAllowed.code())
            );
            assert_eq!(send("scryer.lan").await.unwrap().status(), StatusCode::OK);
        }
    }

    #[test]
    fn local_ip_bypass_accepts_direct_private_and_loopback_clients() {
        let snapshot = local_bypass_snapshot();
        let headers = HeaderMap::new();

        assert!(local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 16, 5, 173), 3000))),
        ));
        assert!(local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))),
        ));
        assert!(local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv6Addr::LOCALHOST, 3000))),
        ));
    }

    #[test]
    fn default_session_persistence_requires_private_provenance() {
        let headers = HeaderMap::new();
        assert!(default_persist_session_for_request(
            &headers,
            Some(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))),
        ));
        assert!(default_persist_session_for_request(
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(192, 168, 1, 25), 3000))),
        ));
        assert!(!default_persist_session_for_request(
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
        ));
        assert!(!default_persist_session_for_request(&headers, None));
    }

    #[test]
    fn default_session_persistence_requires_an_entirely_private_forwarded_chain() {
        let peer = Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000)));
        let mut private_headers = HeaderMap::new();
        private_headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 172.18.0.5"),
        );
        assert!(default_persist_session_for_request(&private_headers, peer));
        assert!(!default_persist_session_for_request(
            &private_headers,
            Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
        ));

        let mut public_headers = HeaderMap::new();
        public_headers.insert("x-forwarded-for", HeaderValue::from_static("8.8.8.8"));
        assert!(!default_persist_session_for_request(&public_headers, peer));

        let mut malformed_headers = HeaderMap::new();
        malformed_headers.insert("x-forwarded-for", HeaderValue::from_static("not-an-ip"));
        assert!(!default_persist_session_for_request(
            &malformed_headers,
            peer
        ));

        let mut missing_chain_headers = HeaderMap::new();
        missing_chain_headers.insert(X_FORWARDED_PROTO, HeaderValue::from_static("https"));
        assert!(!default_persist_session_for_request(
            &missing_chain_headers,
            peer
        ));
    }

    #[test]
    fn the_address_a_request_reached_is_what_scryer_sees_or_a_listed_proxy_says() {
        use scryer_application::public_url::{
            InstanceAddressing, PublicUrlPolicy, PublicUrlRuntime,
        };
        let context = |serves_tls| LocalTrustContext {
            public_url: PublicUrlRuntime::new(
                PublicUrlPolicy::new(None, None),
                InstanceAddressing {
                    serves_tls,
                    ..Default::default()
                },
            ),
            ..LocalTrustContext::for_test(&[], false, &["172.18.0.2"], None)
        };
        let address = |serves_tls, peer: Ipv4Addr, headers: &[(&'static str, &'static str)]| {
            let mut map = HeaderMap::new();
            for (name, value) in headers {
                map.insert(*name, HeaderValue::from_static(value));
            }
            context(serves_tls)
                .request_address(
                    request_host_header(&map),
                    &map,
                    SocketAddr::from((peer, 3000)),
                )
                .map(|reached| format!("{}://{}", reached.scheme.as_str(), reached.authority))
        };
        let listed = Ipv4Addr::new(172, 18, 0, 2);
        let other = Ipv4Addr::new(172, 18, 0, 3);
        let host = ("host", "scryer.example:8080");
        let https = ("x-forwarded-proto", "https");
        let outside = ("x-forwarded-host", "media.example, inner.example");

        for peer in [listed, other] {
            let plain = address(false, peer, &[host]);
            assert_eq!(plain.as_deref(), Some("http://scryer.example:8080"));
            let tls = address(true, peer, &[host]);
            assert_eq!(tls.as_deref(), Some("https://scryer.example:8080"));
            assert_eq!(address(false, peer, &[]), None);
        }

        for (headers, told) in [
            (&[host, https][..], "https://scryer.example:8080"),
            (&[host, https, outside], "https://media.example"),
            (
                &[
                    host,
                    (
                        "forwarded",
                        "for=192.0.2.4;host=\"media.example\";proto=https",
                    ),
                ],
                "https://media.example",
            ),
            (
                &[host, ("x-forwarded-proto", "http, https")],
                "http://scryer.example:8080",
            ),
        ] {
            assert_eq!(address(false, listed, headers).as_deref(), Some(told));
            // One that is not listed says something else than Scryer sees:
            // neither is taken for the address.
            let seen = "http://scryer.example:8080";
            assert_eq!(
                address(false, other, headers).as_deref(),
                (told == seen).then_some(seen)
            );
        }
        // One that says the same changes nothing, listed or not.
        let same = [
            host,
            ("x-forwarded-proto", "http"),
            ("x-forwarded-host", "Scryer.example:8080"),
        ];
        assert_eq!(
            address(false, other, &same).as_deref(),
            Some("http://scryer.example:8080")
        );
        let unreadable = [host, ("x-forwarded-proto", "gopher")];
        assert_eq!(address(false, listed, &unreadable), None);
        assert_eq!(address(false, other, &unreadable), None);
    }

    #[test]
    fn forwarded_headers_from_trusted_proxy_are_used() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 172.18.0.2"),
        );

        let client_ip = request_client_ip(
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        );

        assert_eq!(client_ip, Some(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 25))));
    }

    #[test]
    fn forwarded_headers_from_untrusted_peer_are_ignored() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 8.8.8.8"),
        );

        let client_ip = request_client_ip(
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
        );

        assert_eq!(client_ip, Some(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))));
    }

    #[test]
    fn forwarded_ipv6_headers_from_trusted_proxy_are_used() {
        let mut headers = HeaderMap::new();
        headers.insert("x-real-ip", HeaderValue::from_static("[fc00::25]:8443"));

        let client_ip = request_client_ip(
            &headers,
            Some(SocketAddr::from((Ipv6Addr::LOCALHOST, 3000))),
        );

        assert_eq!(
            client_ip,
            Some(IpAddr::V6(Ipv6Addr::new(0xfc00, 0, 0, 0, 0, 0, 0, 0x25))),
        );
    }

    #[test]
    fn local_ip_bypass_accepts_local_forwarded_client_through_trusted_proxy() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 172.18.0.2"),
        );

        assert!(local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_accepts_private_forwarded_chain_through_trusted_proxy() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 172.18.0.5"),
        );

        assert!(local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_accepts_forwarded_proto_with_private_client_chain() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert(X_FORWARDED_PROTO, HeaderValue::from_static("https"));
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 172.18.0.5"),
        );

        assert!(local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_accepts_local_forwarded_ipv6_client_through_trusted_proxy() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert("x-real-ip", HeaderValue::from_static("[fc00::25]:8443"));

        assert!(local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv6Addr::LOCALHOST, 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_rejects_forwarded_proto_without_client_ip() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert(X_FORWARDED_PROTO, HeaderValue::from_static("https"));

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn direct_clients_cannot_forge_rate_limit_provenance() {
        let limiter = ScryerRateLimiter::for_network_test(&[], &["192.168.1.50"]);
        let peer = SocketAddr::from((Ipv4Addr::new(192, 168, 1, 60), 3000));
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("192.168.1.50"));
        headers.insert("x-real-ip", HeaderValue::from_static("192.168.1.50"));
        headers.insert(
            header::FORWARDED,
            HeaderValue::from_static("for=192.168.1.50"),
        );

        assert_eq!(
            rate_limit_provenance(&headers, peer, &limiter),
            RateLimitProvenance::direct(peer.ip())
        );
        let key = rate_limit_provenance(&headers, peer, &limiter).key(None);
        limiter
            .check_graphql(GraphqlRateLimitClass::Login, &key)
            .expect("first direct attempt should remain metered");
        assert!(
            limiter
                .check_graphql(GraphqlRateLimitClass::Login, &key)
                .is_err(),
            "a forged bypass address must not disable rate limiting"
        );
    }

    #[test]
    fn trusted_proxy_chain_selects_the_nearest_untrusted_client() {
        let limiter = ScryerRateLimiter::for_network_test(&["127.0.0.1", "10.0.0.0/24"], &[]);
        let proxy = SocketAddr::from((Ipv4Addr::LOCALHOST, 3000));
        let mut headers = HeaderMap::new();
        headers.append(
            "x-forwarded-for",
            HeaderValue::from_static("198.51.100.99, 203.0.113.7"),
        );
        headers.append("x-forwarded-for", HeaderValue::from_static("10.0.0.5"));

        let first_client = rate_limit_provenance(&headers, proxy, &limiter);
        assert_eq!(
            first_client,
            RateLimitProvenance {
                client_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7)),
                bypass_ip: Some(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7))),
            }
        );

        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("198.51.100.8, 10.0.0.5"),
        );
        let second_client = rate_limit_provenance(&headers, proxy, &limiter);
        assert_eq!(
            second_client.client_ip,
            IpAddr::V4(Ipv4Addr::new(198, 51, 100, 8)),
            "distinct proxied clients must not share the proxy bucket"
        );
        limiter
            .check_graphql(GraphqlRateLimitClass::Login, &first_client.key(None))
            .expect("first proxied client should receive its own quota");
        limiter
            .check_graphql(GraphqlRateLimitClass::Login, &second_client.key(None))
            .expect("second proxied client should not share the proxy bucket");
    }

    #[test]
    fn proxied_bypass_uses_the_resolved_client_without_approving_the_proxy() {
        let limiter = ScryerRateLimiter::for_network_test(&["127.0.0.1"], &["203.0.113.7"]);
        let proxy = SocketAddr::from((Ipv4Addr::LOCALHOST, 3000));
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("203.0.113.7"));
        let key = rate_limit_provenance(&headers, proxy, &limiter).key(None);
        for _ in 0..3 {
            limiter
                .check_graphql(GraphqlRateLimitClass::Login, &key)
                .expect("approved proxied client should bypass without approving the proxy");
        }

        let metered_limiter = ScryerRateLimiter::for_network_test(&["127.0.0.1"], &["203.0.113.7"]);
        headers.insert("x-forwarded-for", HeaderValue::from_static("203.0.113.8"));
        let metered_key = rate_limit_provenance(&headers, proxy, &metered_limiter).key(None);
        metered_limiter
            .check_graphql(GraphqlRateLimitClass::Login, &metered_key)
            .expect("first unapproved proxied attempt should remain metered");
        assert!(
            metered_limiter
                .check_graphql(GraphqlRateLimitClass::Login, &metered_key)
                .is_err(),
            "unapproved proxied clients must stay rate limited"
        );
    }

    #[test]
    fn rate_limit_provenance_ignores_secondary_forwarding_headers() {
        let limiter = ScryerRateLimiter::for_network_test(&["127.0.0.1"], &[]);
        let proxy = SocketAddr::from((Ipv4Addr::LOCALHOST, 3000));
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("203.0.113.7"));
        headers.insert("x-real-ip", HeaderValue::from_static("198.51.100.9"));
        headers.insert(
            header::FORWARDED,
            HeaderValue::from_static("for=198.51.100.10"),
        );

        assert_eq!(
            rate_limit_provenance(&headers, proxy, &limiter).client_ip,
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7))
        );

        headers.remove("x-forwarded-for");
        assert_eq!(
            rate_limit_provenance(&headers, proxy, &limiter),
            RateLimitProvenance::fail_closed(proxy.ip()),
            "alternate header families must not become rate-limit identity"
        );
    }

    #[test]
    fn malformed_missing_and_entirely_trusted_proxy_chains_fail_closed() {
        let limiter =
            ScryerRateLimiter::for_network_test(&["127.0.0.1", "10.0.0.0/24"], &["127.0.0.1"]);
        let proxy = SocketAddr::from((Ipv4Addr::LOCALHOST, 3000));

        assert_eq!(
            rate_limit_provenance(&HeaderMap::new(), proxy, &limiter),
            RateLimitProvenance::fail_closed(proxy.ip())
        );

        for raw in [
            "203.0.113.7, unknown",
            "203.0.113.7, [10.0.0.5]garbage",
            "10.0.0.5",
        ] {
            let mut headers = HeaderMap::new();
            headers.insert(
                "x-forwarded-for",
                HeaderValue::from_str(raw).expect("valid header value"),
            );
            let provenance = rate_limit_provenance(&headers, proxy, &limiter);
            assert_eq!(provenance, RateLimitProvenance::fail_closed(proxy.ip()));
            let key = provenance.key(None);
            let metering_limiter =
                ScryerRateLimiter::for_network_test(&["127.0.0.1", "10.0.0.0/24"], &["127.0.0.1"]);
            metering_limiter
                .check_graphql(GraphqlRateLimitClass::Login, &key)
                .expect("first fail-closed attempt should remain metered");
            assert!(
                metering_limiter
                    .check_graphql(GraphqlRateLimitClass::Login, &key)
                    .is_err(),
                "failed provenance must never inherit the proxy's bypass"
            );
        }
    }

    #[test]
    fn trusted_ipv6_proxy_chain_resolves_ipv6_client() {
        let limiter = ScryerRateLimiter::for_network_test(&["::1", "fd00::/8"], &[]);
        let proxy = SocketAddr::from((Ipv6Addr::LOCALHOST, 3000));
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("2001:db8::7, [fd00::5]:443"),
        );

        assert_eq!(
            rate_limit_provenance(&headers, proxy, &limiter).client_ip,
            "2001:db8::7".parse::<IpAddr>().expect("valid IPv6")
        );
    }

    #[test]
    fn ipv4_mapped_proxy_peer_matches_ipv4_trust_configuration() {
        let limiter = ScryerRateLimiter::for_network_test(&["192.168.1.10"], &[]);
        let mapped_proxy = "::ffff:192.168.1.10"
            .parse::<Ipv6Addr>()
            .expect("valid mapped proxy address");
        let proxy = SocketAddr::from((mapped_proxy, 3000));
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("203.0.113.7"));

        assert_eq!(
            rate_limit_provenance(&headers, proxy, &limiter),
            RateLimitProvenance {
                client_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7)),
                bypass_ip: Some(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7))),
            }
        );
    }

    #[test]
    fn ipv4_mapped_xff_proxy_hop_peels_against_ipv4_cidr() {
        let limiter = ScryerRateLimiter::for_network_test(&["127.0.0.1", "10.0.0.0/24"], &[]);
        let proxy = SocketAddr::from((Ipv4Addr::LOCALHOST, 3000));
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("203.0.113.7, ::ffff:10.0.0.5"),
        );

        assert_eq!(
            rate_limit_provenance(&headers, proxy, &limiter).client_ip,
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7))
        );
    }

    #[test]
    fn http_and_websocket_share_positive_authentication_classification() {
        for (query, expected_class, expected_refused) in [
            (
                "mutation { login(input: { username: \"alice\", password: \"password\" }) { token } }",
                GraphqlRateLimitClass::Login,
                false,
            ),
            (
                "mutation { webauthnAuthenticateStart(username: \"alice\") { challengeId } }",
                GraphqlRateLimitClass::AuthStart,
                false,
            ),
            (
                "mutation { login(input: { username: \"alice\", password: \"password\" }) { token } updateSecuritySettings(input: {}) { formLoginEnabled } }",
                GraphqlRateLimitClass::Login,
                true,
            ),
            // Invalid documents without an authentication field meter under
            // their ordinary bucket and fall through to the executor.
            (
                "mutation { updateSecuritySettings(input: {",
                GraphqlRateLimitClass::Mutation,
                false,
            ),
            (
                "mutation { ...A } fragment A on Mutation { ...A }",
                GraphqlRateLimitClass::Mutation,
                false,
            ),
        ] {
            let request = GraphQLRequest::new(query);
            let authentication = analyze_authentication_request(&request);
            assert_eq!(
                authentication_refusal(&authentication).is_some(),
                expected_refused
            );
            assert_eq!(
                graphql_request_rate_limit_class(&request, &authentication),
                expected_class
            );
        }
    }

    #[test]
    fn generic_rejections_do_not_consume_authentication_quota_but_mixed_auth_does() {
        let client_ip = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10));
        let peer_ip = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 11));
        let key = RateLimitKey::for_client_and_peer(client_ip, peer_ip, None);
        let limiter = ScryerRateLimiter::for_authentication_test(1, 1, 1, 10);

        for query in [
            "mutation { updateSecuritySettings(input: {",
            "mutation { ...A } fragment A on Mutation { ...A }",
        ] {
            let request = GraphQLRequest::new(query);
            let authentication = analyze_authentication_request(&request);
            check_graphql_request_rate_limits(&limiter, &key, &request, &authentication)
                .expect("generic rejection must not consume authentication quota");
        }

        let login = GraphQLRequest::new(
            "mutation { login(input: { username: \"alice\", password: \"password\" }) { token } }",
        );
        let login_authentication = analyze_authentication_request(&login);
        check_graphql_request_rate_limits(&limiter, &key, &login, &login_authentication)
            .expect("first real login should consume the available authentication quota");
        assert!(
            check_graphql_request_rate_limits(&limiter, &key, &login, &login_authentication)
                .is_err()
        );

        let mixed_limiter = ScryerRateLimiter::for_authentication_test(1, 1, 1, 10);
        let mixed = GraphQLRequest::new(
            "mutation { login(input: { username: \"alice\", password: \"password\" }) { token } updateSecuritySettings(input: {}) { formLoginEnabled } }",
        );
        let mixed_authentication = analyze_authentication_request(&mixed);
        check_graphql_request_rate_limits(&mixed_limiter, &key, &mixed, &mixed_authentication)
            .expect("positively classified mixed authentication should consume quota");
        assert!(
            check_graphql_request_rate_limits(&mixed_limiter, &key, &login, &login_authentication,)
                .is_err()
        );
    }

    #[test]
    fn blocked_authentication_principals_consume_transport_quotas_first() {
        let client_ip = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 20));
        let peer_ip = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 21));
        let request = GraphQLRequest::new(
            "mutation { login(input: { username: \"alice\", password: \"password\" }) { token } }",
        );
        let authentication = analyze_authentication_request(&request);
        let principal = authentication.principal().expect("login principal");

        let peer_limiter = ScryerRateLimiter::for_authentication_test(10, 10, 1, 1);
        let first_key = RateLimitKey::for_client_and_peer(client_ip, peer_ip, None);
        peer_limiter.record_login_principal_failure(&first_key, principal);
        assert!(
            check_graphql_request_rate_limits(
                &peer_limiter,
                &first_key,
                &request,
                &authentication,
            )
            .is_err()
        );
        let same_peer_key = RateLimitKey::for_client_and_peer(
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 22)),
            peer_ip,
            None,
        );
        assert!(
            peer_limiter
                .check_graphql(GraphqlRateLimitClass::Login, &same_peer_key)
                .is_err(),
            "the shared peer quota must be consumed before the principal rejection"
        );

        let client_limiter = ScryerRateLimiter::for_authentication_test(1, 10, 10, 1);
        let first_key = RateLimitKey::for_client_and_peer(client_ip, peer_ip, None);
        client_limiter.record_login_principal_failure(&first_key, principal);
        assert!(
            check_graphql_request_rate_limits(
                &client_limiter,
                &first_key,
                &request,
                &authentication,
            )
            .is_err()
        );
        let same_client_key = RateLimitKey::for_client_and_peer(
            client_ip,
            IpAddr::V4(Ipv4Addr::new(203, 0, 113, 23)),
            None,
        );
        assert!(
            client_limiter
                .check_graphql(GraphqlRateLimitClass::Login, &same_client_key)
                .is_err(),
            "the client login quota must be consumed before the principal rejection"
        );
    }

    #[tokio::test]
    async fn oversized_graphql_batch_returns_before_authentication_metering() {
        let context = common::TestContext::new().await;
        let limiter = ScryerRateLimiter::for_authentication_test(1, 1, 1, 10);
        let state = AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
            auth_runtime: context.auth_runtime.clone(),
            rate_limiter: limiter.clone(),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        };
        let router = Router::new()
            .route("/graphql", post(graphql_handler))
            .with_state(state);
        let operation = serde_json::json!({
            "query": "mutation { login(input: { username: \"alice\", password: \"password\" }) { token } }"
        });
        let body = serde_json::to_vec(&vec![operation; GRAPHQL_MAX_AUTH_BATCH_OPERATIONS + 1])
            .expect("serialize oversized batch");
        let remote_addr = SocketAddr::from((Ipv4Addr::new(203, 0, 113, 30), 3000));
        let mut request = Request::builder()
            .method(Method::POST)
            .uri("/graphql")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .expect("GraphQL request");
        request.extensions_mut().insert(ConnectInfo(remote_addr));

        let response = router.oneshot(request).await.expect("GraphQL response");
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("GraphQL response body");
        let body_text = String::from_utf8_lossy(&body);
        assert_eq!(
            status,
            StatusCode::BAD_REQUEST,
            "unexpected response: {body_text}"
        );
        assert!(
            body_text.contains("GRAPHQL_BATCH_LIMIT_EXCEEDED"),
            "oversized batch should return the dedicated batch error"
        );

        let key = RateLimitKey::for_client_and_peer(remote_addr.ip(), remote_addr.ip(), None);
        assert!(
            limiter
                .check_graphql(GraphqlRateLimitClass::Login, &key)
                .is_ok(),
            "oversized batch must not consume authentication quota"
        );
    }

    #[tokio::test]
    async fn general_batches_use_the_looser_cap_than_authentication_batches() {
        let context = common::TestContext::new().await;
        let state = AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
            auth_runtime: context.auth_runtime.clone(),
            rate_limiter: ScryerRateLimiter::for_authentication_test(1, 1, 1, 10),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        };
        let router = Router::new()
            .route("/graphql", post(graphql_handler))
            .with_state(state);
        let remote_addr = SocketAddr::from((Ipv4Addr::new(203, 0, 113, 31), 3000));
        let operation = serde_json::json!({ "query": "query { __typename }" });
        let send = |body: Vec<u8>| {
            let mut request = Request::builder()
                .method(Method::POST)
                .uri("/graphql")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .expect("GraphQL request");
            request.extensions_mut().insert(ConnectInfo(remote_addr));
            request
        };

        // Above the auth cap but within the general cap: not rejected.
        let body = serde_json::to_vec(&vec![
            operation.clone();
            GRAPHQL_MAX_AUTH_BATCH_OPERATIONS + 1
        ])
        .expect("serialize mid-size batch");
        let response = router
            .clone()
            .oneshot(send(body))
            .await
            .expect("GraphQL response");
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("GraphQL response body");
        let body_text = String::from_utf8_lossy(&body);
        assert!(
            !body_text.contains("GRAPHQL_BATCH_LIMIT_EXCEEDED"),
            "non-authentication batches must pass the auth cap: {status} {body_text}"
        );

        // Above the general cap: rejected for any batch.
        let body = serde_json::to_vec(&vec![operation; GRAPHQL_MAX_BATCH_OPERATIONS + 1])
            .expect("serialize oversized batch");
        let response = router.oneshot(send(body)).await.expect("GraphQL response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("GraphQL response body");
        let body_text = String::from_utf8_lossy(&body);
        assert!(
            body_text.contains("GRAPHQL_BATCH_LIMIT_EXCEEDED"),
            "batches beyond the general cap must be rejected: {body_text}"
        );
        assert!(
            body_text.contains(&format!("\"maxOperations\":{GRAPHQL_MAX_BATCH_OPERATIONS}")),
            "the general cap should be reported: {body_text}"
        );
    }

    #[test]
    fn spa_fallback_routes_do_not_consume_http_api_quota() {
        assert!(skip_http_rate_limit(&Method::GET, "/activity"));
        assert!(skip_http_rate_limit(&Method::GET, "/settings/profile"));
    }

    #[test]
    fn ticket_download_and_api_routes_consume_http_api_quota() {
        for path in ["/newznab/api", "/torznab/api"] {
            assert_eq!(
                classify_http_rate_limit(&Method::GET, path),
                Some(HttpRateLimitClass::Api)
            );
        }
        assert!(!skip_http_rate_limit(
            &Method::GET,
            "/backups/scryer.scryer-backup.enc/download"
        ));
        assert!(!skip_http_rate_limit(&Method::GET, "/api/system/jobs"));
        assert_eq!(
            classify_http_rate_limit(
                &Method::GET,
                crate::diagnostics_routes::DIAGNOSTICS_BUNDLE_PATH
            ),
            Some(HttpRateLimitClass::Api)
        );
        for flavor in ["sonarr", "radarr"] {
            for endpoint in ["system/status", "release/push", "series", "movie", "tag"] {
                assert_eq!(
                    classify_http_rate_limit(
                        &Method::POST,
                        &format!("/compat/{flavor}/api/v3/{endpoint}"),
                    ),
                    Some(HttpRateLimitClass::Api),
                );
                assert_eq!(
                    classify_http_rate_limit(
                        &Method::POST,
                        &format!("/compat/{flavor}/library/fixture-library/api/v3/{endpoint}"),
                    ),
                    Some(HttpRateLimitClass::Api),
                );
            }
        }
    }

    #[test]
    fn mcp_endpoint_consumes_http_api_quota() {
        assert_eq!(
            classify_http_rate_limit(&Method::POST, "/mcp"),
            Some(HttpRateLimitClass::Api)
        );
        assert!(!skip_http_rate_limit(&Method::POST, "/mcp"));
        assert!(skip_http_rate_limit(&Method::POST, "/mcp-elsewhere"));
    }

    #[test]
    fn the_worker_link_consumes_http_api_quota() {
        assert_eq!(
            classify_http_rate_limit(&Method::GET, "/transcode-link"),
            Some(HttpRateLimitClass::Api)
        );
        assert!(skip_http_rate_limit(&Method::GET, "/transcode-link/extra"));
    }

    #[test]
    fn oauth_token_and_decision_routes_use_oauth_quota() {
        assert!(!skip_http_rate_limit(&Method::POST, "/oauth/token"));
        assert!(!skip_http_rate_limit(
            &Method::POST,
            "/oauth/authorize/decision"
        ));
        assert_eq!(
            classify_http_rate_limit(&Method::POST, "/oauth/token"),
            Some(HttpRateLimitClass::OAuth)
        );
        assert_eq!(
            classify_http_rate_limit(&Method::POST, "/oauth/authorize/decision"),
            Some(HttpRateLimitClass::OAuth)
        );
        assert!(skip_http_rate_limit(&Method::GET, "/oauth/authorize"));
    }

    #[test]
    fn single_sign_on_routes_use_oauth_quota_and_logout_its_own() {
        for (method, path) in [
            (Method::GET, "/auth/oidc/start"),
            (Method::GET, "/auth/oidc/callback"),
        ] {
            assert_eq!(
                classify_http_rate_limit(&method, path),
                Some(HttpRateLimitClass::OAuth),
                "{path}"
            );
        }
        assert_eq!(
            classify_http_rate_limit(&Method::POST, "/auth/oidc/backchannel-logout"),
            Some(HttpRateLimitClass::OidcLogout)
        );
        assert!(skip_http_rate_limit(&Method::GET, "/auth/oidc/elsewhere"));
    }

    #[test]
    fn authless_web_client_route_uses_authless_client_quota() {
        assert!(!skip_http_rate_limit(&Method::GET, "/authless-client"));
        assert_eq!(
            classify_http_rate_limit(&Method::GET, "/authless-client"),
            Some(HttpRateLimitClass::AuthlessClient)
        );
    }

    #[tokio::test]
    async fn authless_web_client_proof_sets_hardened_cookie_and_cache_headers() {
        let response =
            authless_web_client_test_app(auth_disabled_snapshot(), protected_authless_policy())
                .oneshot(request_with_peer(
                    "/authless-client",
                    SocketAddr::from((Ipv4Addr::new(192, 168, 1, 25), 3000)),
                ))
                .await
                .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL),
            Some(&HeaderValue::from_static("no-store, max-age=0"))
        );
        assert_eq!(
            response.headers().get(header::PRAGMA),
            Some(&HeaderValue::from_static("no-cache"))
        );
        assert_eq!(
            response.headers().get(header::EXPIRES),
            Some(&HeaderValue::from_static("0"))
        );
        let cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|value| value.to_str().ok())
            .expect("set-cookie");
        assert!(cookie.starts_with(&format!("{AUTHLESS_WEB_CLIENT_COOKIE}=")));
        assert!(cookie.contains("Path=/"));
        assert!(cookie.contains("Max-Age=300"));
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("SameSite=Strict"));
        assert!(!cookie.contains("Secure"));

        let body = read_json_response(response).await;
        assert!(
            body["proof"]
                .as_str()
                .is_some_and(|proof| proof.matches('.').count() == 2)
        );
        assert!(body["expiresAt"].as_u64().is_some());
    }

    #[tokio::test]
    async fn authless_web_client_proof_public_override_allows_public_peer() {
        let response =
            authless_web_client_test_app(auth_disabled_snapshot(), public_authless_policy())
                .oneshot(request_with_peer(
                    "/authless-client",
                    SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
                ))
                .await
                .expect("response");

        assert_eq!(response.status(), StatusCode::OK);

        let body = read_json_response(response).await;
        assert!(
            body["proof"]
                .as_str()
                .is_some_and(|proof| proof.matches('.').count() == 2)
        );
        assert!(body["expiresAt"].as_u64().is_some());
    }

    #[tokio::test]
    async fn authless_web_client_proof_public_override_allowlist_allows_matching_peer() {
        let response = authless_web_client_test_app_with_allowlist(
            auth_disabled_snapshot(),
            public_authless_policy(),
            AuthlessAccessAllowlist::parse("8.8.8.8"),
        )
        .oneshot(request_with_peer(
            "/authless-client",
            SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
        ))
        .await
        .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn authless_web_client_proof_allowlist_implies_public_access_for_matching_peer() {
        let response = authless_web_client_test_app_with_allowlist(
            auth_disabled_snapshot(),
            protected_authless_policy(),
            AuthlessAccessAllowlist::parse("8.8.8.8"),
        )
        .oneshot(request_with_peer(
            "/authless-client",
            SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
        ))
        .await
        .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn authless_web_client_proof_public_override_allowlist_rejects_unlisted_peer() {
        let response = authless_web_client_test_app_with_allowlist(
            auth_disabled_snapshot(),
            public_authless_policy(),
            AuthlessAccessAllowlist::parse("203.0.113.10"),
        )
        .oneshot(request_with_peer(
            "/authless-client",
            SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
        ))
        .await
        .expect("response");

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn authless_web_client_proof_reuses_existing_cookie_nonce() {
        let app =
            authless_web_client_test_app(auth_disabled_snapshot(), protected_authless_policy());
        let peer = SocketAddr::from((Ipv4Addr::new(192, 168, 1, 25), 3000));
        let first_response = app
            .clone()
            .oneshot(request_with_peer("/authless-client", peer))
            .await
            .expect("first response");

        assert_eq!(first_response.status(), StatusCode::OK);
        let first_cookie = first_response
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|value| value.to_str().ok())
            .expect("first set-cookie")
            .to_string();
        let first_nonce = first_cookie
            .split_once('=')
            .and_then(|(_, rest)| rest.split_once(';').map(|(nonce, _)| nonce))
            .expect("first nonce")
            .to_string();
        let first_body = read_json_response(first_response).await;
        assert!(
            first_body["proof"]
                .as_str()
                .is_some_and(|proof| proof.starts_with(&format!("{first_nonce}.")))
        );

        let mut second_request = request_with_peer("/authless-client", peer);
        second_request.headers_mut().insert(
            header::COOKIE,
            HeaderValue::from_str(&format!("{AUTHLESS_WEB_CLIENT_COOKIE}={first_nonce}"))
                .expect("cookie header"),
        );
        let second_response = app.oneshot(second_request).await.expect("second response");

        assert_eq!(second_response.status(), StatusCode::OK);
        let second_cookie = second_response
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|value| value.to_str().ok())
            .expect("second set-cookie");
        assert!(second_cookie.starts_with(&format!("{AUTHLESS_WEB_CLIENT_COOKIE}={first_nonce};")));
        let second_body = read_json_response(second_response).await;
        assert!(
            second_body["proof"]
                .as_str()
                .is_some_and(|proof| proof.starts_with(&format!("{first_nonce}.")))
        );
    }

    #[tokio::test]
    async fn authless_web_client_proof_sets_secure_cookie_for_https_forwarded_request() {
        let mut request = request_with_peer(
            "/authless-client",
            SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000)),
        );
        request
            .headers_mut()
            .insert(X_FORWARDED_PROTO, HeaderValue::from_static("https"));
        request.headers_mut().insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 172.18.0.2"),
        );

        let response =
            authless_web_client_test_app(auth_disabled_snapshot(), protected_authless_policy())
                .oneshot(request)
                .await
                .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        let cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|value| value.to_str().ok())
            .expect("set-cookie");
        assert!(cookie.contains("Secure"));
    }

    #[tokio::test]
    async fn authless_web_client_proof_rejects_public_clients_when_protected() {
        let response =
            authless_web_client_test_app(auth_disabled_snapshot(), protected_authless_policy())
                .oneshot(request_with_peer(
                    "/authless-client",
                    SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
                ))
                .await
                .expect("response");

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(response.headers().get(header::SET_COOKIE).is_none());
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL),
            Some(&HeaderValue::from_static("no-store, max-age=0"))
        );
        let body = read_json_response(response).await;
        assert_eq!(
            body["error"],
            "Scryer web client proof is not available for this request"
        );
    }

    #[tokio::test]
    async fn authless_web_client_proof_rejects_cross_site_browser_requests() {
        let mut request = request_with_peer(
            "/authless-client",
            SocketAddr::from((Ipv4Addr::new(192, 168, 1, 25), 3000)),
        );
        request
            .headers_mut()
            .insert("sec-fetch-site", HeaderValue::from_static("cross-site"));

        let response =
            authless_web_client_test_app(auth_disabled_snapshot(), protected_authless_policy())
                .oneshot(request)
                .await
                .expect("response");

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(response.headers().get(header::SET_COOKIE).is_none());
    }

    #[tokio::test]
    async fn authless_web_client_proof_rejects_authenticated_credentials() {
        let mut request = request_with_peer(
            "/authless-client",
            SocketAddr::from((Ipv4Addr::new(192, 168, 1, 25), 3000)),
        );
        request.headers_mut().insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer sk_test_credential"),
        );

        let response =
            authless_web_client_test_app(auth_disabled_snapshot(), protected_authless_policy())
                .oneshot(request)
                .await
                .expect("response");

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(response.headers().get(header::SET_COOKIE).is_none());
    }

    #[tokio::test]
    async fn authless_web_client_proof_allows_explicit_public_authless_access() {
        let response =
            authless_web_client_test_app(auth_disabled_snapshot(), public_authless_policy())
                .oneshot(request_with_peer(
                    "/authless-client",
                    SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000)),
                ))
                .await
                .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.headers().get(header::SET_COOKIE).is_some());
    }

    #[tokio::test]
    async fn authless_web_client_proof_allows_local_ip_bypass_clients() {
        let response =
            authless_web_client_test_app(local_bypass_snapshot(), protected_authless_policy())
                .oneshot(request_with_peer(
                    "/authless-client",
                    SocketAddr::from((Ipv4Addr::new(192, 168, 1, 25), 3000)),
                ))
                .await
                .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.headers().get(header::SET_COOKIE).is_some());
    }

    #[tokio::test]
    async fn authless_web_client_proof_rejects_regular_login_mode() {
        let response =
            authless_web_client_test_app(auth_enabled_snapshot(), protected_authless_policy())
                .oneshot(request_with_peer(
                    "/authless-client",
                    SocketAddr::from((Ipv4Addr::new(192, 168, 1, 25), 3000)),
                ))
                .await
                .expect("response");

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(response.headers().get(header::SET_COOKIE).is_none());
    }

    #[test]
    fn authless_web_client_proof_requires_matching_cookie_nonce() {
        let proof_state = AuthlessWebClientProofState::new();
        let (nonce, proof, _) = proof_state.issue().expect("issue proof");
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHLESS_WEB_CLIENT_HEADER,
            HeaderValue::from_str(&proof).expect("proof header"),
        );
        headers.insert(
            header::COOKIE,
            HeaderValue::from_str(&format!("{AUTHLESS_WEB_CLIENT_COOKIE}={nonce}"))
                .expect("cookie header"),
        );

        assert!(proof_state.validate_headers(&headers, None));

        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("scryer_authless_client=other"),
        );
        assert!(!proof_state.validate_headers(&headers, None));
    }

    #[test]
    fn title_images_and_static_assets_do_not_consume_http_api_quota() {
        assert!(skip_http_rate_limit(
            &Method::GET,
            "/images/titles/title-1/poster/original"
        ));
        assert!(skip_http_rate_limit(
            &Method::GET,
            "/images/titles/title-1/fanart/w1280"
        ));
        assert!(skip_http_rate_limit(
            &Method::GET,
            "/assets/index-B3b5rA.js"
        ));
        assert!(skip_http_rate_limit(&Method::GET, "/manifest.json"));
    }

    #[test]
    fn local_ip_bypass_rejects_public_ip_anywhere_in_forwarded_for_chain() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, 8.8.8.8"),
        );

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_rejects_public_ip_anywhere_in_forwarded_header_chain() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert(
            header::FORWARDED,
            HeaderValue::from_static("for=192.168.1.25;proto=https, for=8.8.8.8"),
        );

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_rejects_localhost_host_with_public_forwarded_ip() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("8.8.8.8"));
        headers.insert(header::HOST, HeaderValue::from_static("localhost:3000"));

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_rejects_private_host_with_public_forwarded_ip() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("8.8.8.8"));
        headers.insert(
            "x-forwarded-host",
            HeaderValue::from_static("172.16.5.173:3000"),
        );

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_rejects_public_host_with_public_forwarded_ip() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("8.8.8.8"));
        headers.insert(
            "x-forwarded-host",
            HeaderValue::from_static("example.com:3000"),
        );

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_rejects_private_forwarded_host_without_forwarded_client_ip() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-host",
            HeaderValue::from_static("172.16.5.173:3000"),
        );

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_rejects_malformed_forwarded_ip_with_local_host() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("not-an-ip"));
        headers.insert(header::HOST, HeaderValue::from_static("localhost:3000"));

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_rejects_malformed_ip_anywhere_in_forwarded_chain() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("192.168.1.25, not-an-ip"),
        );

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(172, 18, 0, 2), 3000))),
        ));
    }

    #[test]
    fn local_ip_bypass_rejects_public_peer_with_spoofed_local_forwarded_ip() {
        let snapshot = local_bypass_snapshot();
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("192.168.1.25"));

        assert!(!local_ip_bypass_active(
            &snapshot,
            &headers,
            Some(SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 3000))),
        ));
    }

    #[test]
    fn graphql_log_context_records_safe_operation_metadata_without_query_text() {
        let batch = graphql_turbo::BatchRequest::Single(
            graphql_turbo::Request::new("mutation Submit($password: String!) { submit }")
                .operation_name("Submit"),
        );

        let context = graphql_request_log_context(&batch, None, Ipv4Addr::new(127, 0, 0, 1).into());
        let encoded = serde_json::to_string(&context).expect("serialize context");

        assert_eq!(
            context
                .request
                .as_ref()
                .and_then(|request| request.operation_name.as_deref()),
            Some("Submit")
        );
        assert_eq!(
            context
                .request
                .as_ref()
                .and_then(|request| request.operation_type.as_deref()),
            Some("mutation")
        );
        assert!(encoded.contains("127.0.0.1"));
        assert!(!encoded.contains("password"));
        assert!(!encoded.contains("mutation Submit"));
    }

    #[test]
    fn graphql_operation_metadata_derives_a_named_operation_without_request_operation_name() {
        let request =
            GraphQLRequest::new("# accepted leading comment\nquery RefreshLibrary { health }");

        let (operation_name, operation_type) = graphql_request_operation_metadata(&request);

        assert_eq!(operation_name.as_deref(), Some("RefreshLibrary"));
        assert_eq!(operation_type.as_deref(), Some("query"));
    }
}
