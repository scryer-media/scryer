use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::sync::{Arc, LazyLock, Mutex, mpsc};
use std::time::{Duration, Instant};

use crate::http_body::HttpBody;
use bytes::Bytes;
use glob::Pattern;
use quick_xml::events::Event;
use reqwest::blocking::Client;
use reqwest::{Method, StatusCode};
use scryer_application::{
    CALL_SOLVER, CapturedIndexerHttpHeader, CapturedIndexerHttpResponse, IndexerErrorOperation,
    IndexerErrorRecorder, IndexerRequestResult, IndexerRequestTally, IndexerStatsTracker,
    challenge_solver as solver, classify_indexer_http_response, indexer_response_content_type,
    transport_proxy, unknown_indexer_error,
};

const DEFAULT_MAX_HTTP_RESPONSE_BYTES: u64 = 50 * 1024 * 1024;
const PLUGIN_HTTP_WORKER_RESPONSE_GRACE: Duration = Duration::from_secs(1);
const PINNED_REQUEST_CLIENT_TTL: Duration = Duration::from_mins(5);
/// Most origin dispatchers one host keeps alive at once. A plugin talks to a
/// handful of origins; past this the least recently used idle dispatcher is
/// let go so a plugin that walks many ports cannot pile up threads. A request
/// is never refused because of it: the evicted origin gets a fresh dispatcher
/// on its next request.
const MAX_PLUGIN_HTTP_WORKERS: usize = 64;
type HostResult<T> = Result<T, HostHttpError>;

/// Host-owned transport facts remain typed until the guest interface mapping.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HostHttpErrorKind {
    ForbiddenOrigin,
    /// The URL, method or headers do not make a request.
    InvalidRequest,
    /// The request is larger than the host sends for a guest.
    RequestTooLarge,
    /// The proxy or challenge solver assigned to this plugin cannot carry the
    /// request now: it is disabled, or it only takes GET requests.
    RouteUnavailable,
    /// The server redirected too often, or to something that is no URL.
    RedirectFailed,
    Timeout,
    ResponseTooLarge,
    /// A request limit the operator set refused it.
    QuotaRefused,
    /// The operation this request belongs to was stopped.
    Cancelled,
    /// Too many requests are in flight.
    Capacity,
    Transport,
}

#[derive(Debug)]
pub(crate) struct HostHttpError {
    pub(crate) kind: HostHttpErrorKind,
    pub(crate) reason: Option<&'static str>,
    message: String,
    solver_service_failure: bool,
}

impl HostHttpError {
    pub(crate) fn new(kind: HostHttpErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            reason: None,
            message: message.into(),
            solver_service_failure: false,
        }
    }
    fn solver(kind: HostHttpErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            reason: None,
            message: message.into(),
            solver_service_failure: true,
        }
    }

    pub(crate) fn monthly_quota(error: scryer_application::AppError) -> Self {
        Self {
            kind: HostHttpErrorKind::QuotaRefused,
            reason: error.reason(),
            message: error.to_string(),
            solver_service_failure: false,
        }
    }
}

impl From<String> for HostHttpError {
    fn from(message: String) -> Self {
        Self::new(HostHttpErrorKind::Transport, message)
    }
}

impl From<scryer_outbound_http::OutboundDestinationError> for HostHttpError {
    fn from(error: scryer_outbound_http::OutboundDestinationError) -> Self {
        use scryer_outbound_http::OutboundDestinationError;
        let kind = match &error {
            OutboundDestinationError::InvalidUrl { .. }
            | OutboundDestinationError::UnsupportedScheme { .. }
            | OutboundDestinationError::MissingHost { .. }
            | OutboundDestinationError::EmbeddedCredentials { .. } => {
                HostHttpErrorKind::InvalidRequest
            }
            OutboundDestinationError::ForbiddenAddress { .. }
            | OutboundDestinationError::BlockedLinkLocalOrMetadata { .. } => {
                HostHttpErrorKind::ForbiddenOrigin
            }
            OutboundDestinationError::ResolveFailed { .. }
            | OutboundDestinationError::NoResolvedAddresses { .. }
            | OutboundDestinationError::ClientBuild { .. }
            | OutboundDestinationError::TrustBundle { .. } => HostHttpErrorKind::Transport,
        };
        Self::new(kind, error.to_string())
    }
}

impl std::fmt::Display for HostHttpError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message.fmt(formatter)
    }
}

impl std::ops::Deref for HostHttpError {
    type Target = str;
    fn deref(&self) -> &str {
        &self.message
    }
}

static SHARED_PLUGIN_HTTP_RUNTIME: LazyLock<PluginHttpRuntime> =
    LazyLock::new(PluginHttpRuntime::default);

#[derive(Clone, Default)]
pub struct PluginHttpRuntime {
    state: Arc<Mutex<PluginHttpRuntimeState>>,
}

#[derive(Default)]
struct PluginHttpRuntimeState {
    extra_ca_bundle_pem: String,
}

#[derive(Clone)]
pub(crate) struct PluginHttpHost {
    state: Arc<Mutex<PluginHttpHostState>>,
    workers: Arc<Mutex<PluginHttpWorkers>>,
}

/// The origin dispatchers a host keeps, with what eviction needs to pick one.
#[derive(Default)]
struct PluginHttpWorkers {
    entries: HashMap<PluginHttpRequestClientKey, PluginHttpWorkerEntry>,
    next_use: u64,
}

struct PluginHttpWorkerEntry {
    sender: mpsc::SyncSender<PluginHttpWork>,
    last_use: u64,
    in_flight: Arc<std::sync::atomic::AtomicUsize>,
}

/// Marks one request as in flight on a dispatcher until it is dropped.
struct PluginHttpInFlight(Arc<std::sync::atomic::AtomicUsize>);

impl Drop for PluginHttpInFlight {
    fn drop(&mut self) {
        self.0.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    }
}

impl PluginHttpWorkers {
    /// Lets go of one dispatcher so a new origin fits: the least recently
    /// used idle one, or the least recently used one when every dispatcher is
    /// busy. Dropping the map's sender only ends the dispatcher once the
    /// requests already handed to it have answered, so nothing in flight is
    /// cut short.
    fn evict_one(&mut self) {
        let victim = self
            .entries
            .iter()
            .filter(|(_, entry)| entry.in_flight.load(std::sync::atomic::Ordering::Acquire) == 0)
            .min_by_key(|(_, entry)| entry.last_use)
            .or_else(|| self.entries.iter().min_by_key(|(_, entry)| entry.last_use))
            .map(|(key, _)| key.clone());
        if let Some(key) = victim {
            self.entries.remove(&key);
        }
    }
}

struct PluginHttpHostState {
    runtime: PluginHttpRuntime,
    allowed_hosts: Option<Vec<String>>,
    egress_policy: scryer_outbound_http::PluginEgressPolicy,
    proxy_policy: Option<ProxyPolicy>,
    destination_cooldown_key: Option<scryer_outbound_http::DestinationKey>,
    max_http_response_bytes: Option<u64>,
    last_responses: HashMap<String, PluginHttpLastResponse>,
    indexer_request_accounting: Option<IndexerRequestAccountingContext>,
    indexer_error_capture: Option<ActiveIndexerErrorCapture>,
}

/// Immutable identity and tracker used to account for actual indexer HTTP
/// dispatches. It intentionally remains separate from error-response capture:
/// a transport error must not decide which indexer's quota is charged.
#[derive(Clone)]
pub(crate) struct IndexerRequestAccountingContext {
    pub(crate) indexer_id: String,
    pub(crate) indexer_name: String,
    pub(crate) operation: IndexerErrorOperation,
    pub(crate) stats: Arc<dyn IndexerStatsTracker>,
    pub(crate) indexer_origin: Option<String>,
}

impl IndexerRequestAccountingContext {
    pub(crate) fn tally(&self) -> IndexerRequestTally {
        let tally = IndexerRequestTally::new(
            self.indexer_id.clone(),
            self.indexer_name.clone(),
            self.operation,
            Arc::clone(&self.stats),
        );
        match self.indexer_origin.as_deref() {
            Some(origin) => tally.with_indexer_origin(origin),
            None => tally,
        }
    }
}

#[derive(Clone)]
pub(crate) struct IndexerErrorCaptureContext {
    pub(crate) indexer_id: String,
    pub(crate) indexer_name: String,
    pub(crate) operation: IndexerErrorOperation,
    pub(crate) recorder: Arc<dyn IndexerErrorRecorder>,
    /// Counts the HTTP requests this operation sends. Every plugin request
    /// reaches the network through this host, so counting here is the whole
    /// count: pagination, retries and post-solve replays included.
    pub(crate) stats: Arc<dyn IndexerStatsTracker>,
}

impl IndexerErrorCaptureContext {
    pub(crate) fn tally(&self) -> IndexerRequestTally {
        IndexerRequestTally::new(
            self.indexer_id.clone(),
            self.indexer_name.clone(),
            self.operation,
            Arc::clone(&self.stats),
        )
    }
}

struct ActiveIndexerErrorCapture {
    context: IndexerErrorCaptureContext,
    final_response: Option<CapturedIndexerHttpResponse>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub(crate) struct PluginHttpRequest {
    pub(crate) url: String,
    #[serde(default)]
    pub(crate) method: Option<String>,
    #[serde(default)]
    pub(crate) headers: BTreeMap<String, String>,
}

/// One answered request.
#[derive(Debug)]
pub(crate) struct PluginHttpResponse {
    pub(crate) status: u16,
    pub(crate) headers: BTreeMap<String, String>,
    pub(crate) body: Bytes,
}

#[derive(Clone, Default)]
struct PluginHttpLastResponse {
    #[cfg(test)]
    status_code: u16,
    #[cfg(test)]
    headers: BTreeMap<String, String>,
    rate_limit_message: Option<String>,
}

struct PluginHttpWork {
    plugin_id: String,
    request: PluginHttpRequest,
    body: Option<HttpBody>,
    timeout: Duration,
    /// Tightens the host's own bound for this response.
    max_response_bytes: Option<u64>,
    response: mpsc::SyncSender<HostResult<PluginHttpResponse>>,
}

#[derive(Default)]
struct PluginHttpWorkerRuntime {
    extra_ca_bundle_pem: String,
    request_clients: HashMap<PluginHttpRequestClientKey, CachedPluginHttpClient>,
    proxy_client: Option<Client>,
    transport_proxy_client: Option<CachedTransportProxyClient>,
    /// The client a solver reached through a proxy or tunnel is posted to
    /// with, built for that route. Same invalidation rule as
    /// `transport_proxy_client`.
    solver_route_client: Option<CachedTransportProxyClient>,
}

struct CachedPluginHttpClient {
    client: Client,
    created_at: Instant,
}

/// A transport-proxied egress client plus the proxy revision it was built for.
///
/// Invalidation rule: the cached client is dropped when
/// `transport_proxy::transport_proxy_revision` changes — that is
/// `(proxy config id, updated_at)` — or when the operator trust bundle changes
/// (`sync_trust_bundle` clears it alongside the pinned clients). Proxy *health*
/// writes deliberately do not bump `updated_at`, so a flapping proxy does not
/// rebuild a client on every request, while an endpoint, credential,
/// `remote_dns` or reassignment edit does. Only ever one entry: a plugin HTTP
/// host serves one indexer, which has at most one assigned proxy.
struct CachedTransportProxyClient {
    revision: String,
    client: Client,
}

impl CachedPluginHttpClient {
    fn is_fresh(&self) -> bool {
        pinned_client_is_fresh(self.created_at)
    }
}

fn pinned_client_is_fresh(created_at: Instant) -> bool {
    created_at.elapsed() < PINNED_REQUEST_CLIENT_TTL
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct PluginHttpRequestClientKey {
    scheme: String,
    host: String,
    port: u16,
}

#[derive(Clone)]
/// A proxy assignment as the HTTP host sees it.
///
/// Consumer-neutral on purpose: an indexer and a download client are both just
/// "the thing whose traffic this proxy carries", and the health ledger and the
/// error text have to read correctly for either.
pub(crate) struct ProxyPolicy {
    pub consumer_id: String,
    pub consumer_name: String,
    pub config: scryer_domain::ProxyConfig,
}

struct ProxiedHttpResponse {
    status_code: u16,
    headers: BTreeMap<String, String>,
    body: Bytes,
    captured_response: CapturedIndexerHttpResponse,
    terminal_error: Option<String>,
}

pub fn shared_plugin_http_runtime() -> PluginHttpRuntime {
    SHARED_PLUGIN_HTTP_RUNTIME.clone()
}

impl scryer_application::PluginHttpTrustConfigRuntime for PluginHttpRuntime {
    fn set_plugin_http_ca_bundle_pem(
        &self,
        bundle_pem: String,
    ) -> scryer_application::AppResult<()> {
        self.set_extra_ca_bundle_pem(bundle_pem)
            .map_err(scryer_application::AppError::Repository)
    }
}

impl PluginHttpRuntime {
    pub fn set_extra_ca_bundle_pem(&self, bundle_pem: impl Into<String>) -> Result<(), String> {
        let mut state = self
            .state
            .lock()
            .map_err(|error| format!("plugin HTTP runtime lock poisoned: {error}"))?;
        state.extra_ca_bundle_pem = bundle_pem.into();
        Ok(())
    }

    pub(crate) fn extra_ca_bundle_pem(&self) -> HostResult<String> {
        self.state
            .lock()
            .map_err(|error| format!("plugin HTTP runtime lock poisoned: {error}"))
            .map(|state| state.extra_ca_bundle_pem.clone())
            .map_err(Into::into)
    }
}

impl PluginHttpWorkerRuntime {
    fn sync_trust_bundle(&mut self, runtime: &PluginHttpRuntime) -> HostResult<String> {
        let extra_ca_bundle_pem = runtime.extra_ca_bundle_pem()?;
        if self.extra_ca_bundle_pem != extra_ca_bundle_pem {
            self.extra_ca_bundle_pem = extra_ca_bundle_pem.clone();
            // These values only ever live on the HTTP worker, so replacing a
            // trust bundle also drops every old client off the async runtime.
            self.request_clients.clear();
            self.proxy_client = None;
            self.transport_proxy_client = None;
            self.solver_route_client = None;
        }
        Ok(extra_ca_bundle_pem)
    }

    fn pinned_request_client(
        &mut self,
        runtime: &PluginHttpRuntime,
        request_url: &str,
        egress_policy: &scryer_outbound_http::PluginEgressPolicy,
    ) -> HostResult<Client> {
        let key = plugin_http_request_client_key(request_url)?;
        let extra_ca_bundle_pem = self.sync_trust_bundle(runtime)?;
        if let Some(cached) = self.request_clients.get(&key)
            && cached.is_fresh()
        {
            return Ok(cached.client.clone());
        }

        let client = scryer_outbound_http::prepare_plugin_blocking_http_target_with_policy(
            request_url,
            &extra_ca_bundle_pem,
            "plugin HTTP",
            egress_policy,
        )
        .map(scryer_outbound_http::PinnedPluginBlockingHttpTarget::into_client)
        .map_err(HostHttpError::from)?;
        self.request_clients.insert(
            key,
            CachedPluginHttpClient {
                client: client.clone(),
                created_at: Instant::now(),
            },
        );
        Ok(client)
    }

    fn proxy_client(&mut self, runtime: &PluginHttpRuntime) -> HostResult<Client> {
        let extra_ca_bundle_pem = self.sync_trust_bundle(runtime)?;
        if let Some(client) = &self.proxy_client {
            return Ok(client.clone());
        }

        let client = scryer_outbound_http::blocking_proxy_reqwest_client(&extra_ca_bundle_pem)
            .map_err(|error| error.to_string())?;
        self.proxy_client = Some(client.clone());
        Ok(client)
    }

    /// The egress client for a transport proxy: every request this plugin makes
    /// for the assigned indexer is carried through it.
    fn transport_proxy_client(
        &mut self,
        runtime: &PluginHttpRuntime,
        config: &scryer_domain::ProxyConfig,
        allowed_hosts: Option<Vec<String>>,
    ) -> HostResult<Client> {
        let extra_ca_bundle_pem = self.sync_trust_bundle(runtime)?;
        let revision = transport_proxy::transport_proxy_revision(config);
        if let Some(cached) = &self.transport_proxy_client
            && cached.revision == revision
        {
            return Ok(cached.client.clone());
        }

        let client =
            transport_proxy::blocking_transport_proxied_reqwest_client_with_redirect_policy(
                config,
                &extra_ca_bundle_pem,
                plugin_transport_redirect_policy(allowed_hosts),
            )
            .inspect_err(|message| {
                transport_proxy::record_transport_proxy_failure(config, message);
            })?;
        self.transport_proxy_client = Some(CachedTransportProxyClient {
            revision,
            client: client.clone(),
        });
        Ok(client)
    }

    /// The client the solve request is posted with when the solver is reached
    /// through `route`: it dials the solver endpoint through that proxy or
    /// tunnel instead of directly.
    fn solver_route_client(
        &mut self,
        runtime: &PluginHttpRuntime,
        route: &scryer_domain::ProxyConfig,
    ) -> HostResult<Client> {
        let extra_ca_bundle_pem = self.sync_trust_bundle(runtime)?;
        let revision = transport_proxy::transport_proxy_revision(route);
        if let Some(cached) = &self.solver_route_client
            && cached.revision == revision
        {
            return Ok(cached.client.clone());
        }
        // Redirects stay off, as on the direct solver client.
        let client =
            transport_proxy::blocking_transport_proxied_reqwest_client_with_redirect_policy(
                route,
                &extra_ca_bundle_pem,
                reqwest::redirect::Policy::none(),
            )
            .inspect_err(|message| {
                transport_proxy::record_transport_proxy_failure(route, message);
            })?;
        self.solver_route_client = Some(CachedTransportProxyClient {
            revision,
            client: client.clone(),
        });
        Ok(client)
    }
}

fn plugin_http_request_client_key(request_url: &str) -> HostResult<PluginHttpRequestClientKey> {
    let url = url::Url::parse(request_url).map_err(|error| {
        HostHttpError::new(
            HostHttpErrorKind::InvalidRequest,
            format!("Invalid URL: {error:?}"),
        )
    })?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(HostHttpError::new(
            HostHttpErrorKind::InvalidRequest,
            format!("Invalid URL scheme: {}", url.scheme()),
        ));
    }
    let host = url.host_str().ok_or_else(|| {
        HostHttpError::new(
            HostHttpErrorKind::InvalidRequest,
            "Invalid URL: missing host",
        )
    })?;
    let port = url.port_or_known_default().ok_or_else(|| {
        HostHttpError::new(
            HostHttpErrorKind::InvalidRequest,
            "Invalid URL: missing port",
        )
    })?;
    Ok(PluginHttpRequestClientKey {
        scheme: url.scheme().to_string(),
        host: host.to_ascii_lowercase(),
        port,
    })
}

fn worker_response_timeout(timeout: Duration) -> Duration {
    timeout.saturating_add(PLUGIN_HTTP_WORKER_RESPONSE_GRACE)
}

impl PluginHttpHost {
    pub(crate) fn new(
        allowed_hosts: Vec<String>,
        egress_policy: scryer_outbound_http::PluginEgressPolicy,
        proxy_policy: Option<ProxyPolicy>,
        destination_cooldown_key: Option<String>,
        max_http_response_bytes: Option<u64>,
    ) -> Self {
        Self {
            state: Arc::new(Mutex::new(PluginHttpHostState {
                runtime: shared_plugin_http_runtime(),
                allowed_hosts: Some(allowed_hosts),
                egress_policy,
                proxy_policy,
                destination_cooldown_key: destination_cooldown_key
                    .map(scryer_outbound_http::DestinationKey::from),
                max_http_response_bytes,
                last_responses: HashMap::new(),
                indexer_request_accounting: None,
                indexer_error_capture: None,
            })),
            workers: Arc::new(Mutex::new(PluginHttpWorkers::default())),
        }
    }

    /// The largest response body this host reads for its plugin.
    pub(crate) fn max_response_bytes(&self) -> u64 {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .max_http_response_bytes
            .unwrap_or(DEFAULT_MAX_HTTP_RESPONSE_BYTES)
    }

    #[cfg(test)]
    pub(crate) fn request(
        &self,
        plugin_id: &str,
        request: PluginHttpRequest,
        body: Option<HttpBody>,
        timeout: Duration,
    ) -> HostResult<Bytes> {
        self.exchange(plugin_id, request, body, timeout, None)
            .map(|response| response.body)
    }

    /// Send one request and return its answer. `max_response_bytes` can only
    /// tighten the host's own bound.
    pub(crate) fn exchange(
        &self,
        plugin_id: &str,
        request: PluginHttpRequest,
        body: Option<HttpBody>,
        timeout: Duration,
        max_response_bytes: Option<u64>,
    ) -> HostResult<PluginHttpResponse> {
        let worker_key = plugin_http_request_client_key(&request.url)?;
        let allowed_hosts = self
            .state
            .lock()
            .map_err(|error| format!("plugin HTTP host state lock poisoned: {error}"))?
            .allowed_hosts
            .clone();
        enforce_allowed_hosts(allowed_hosts.as_deref(), &request.url)?;
        let (response_sender, response_receiver) = mpsc::sync_channel(1);
        let (worker, _in_flight) = self.worker_sender(worker_key.clone())?;
        worker
            .send(PluginHttpWork {
                plugin_id: plugin_id.to_string(),
                request,
                body,
                timeout,
                max_response_bytes,
                response: response_sender,
            })
            .map_err(|_| {
                self.reset_worker(&worker_key);
                "plugin HTTP worker stopped".to_string()
            })?;
        let response_timeout = worker_response_timeout(timeout);
        match response_receiver.recv_timeout(response_timeout) {
            Ok(result) => result,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // DNS resolution happens while the worker builds a pinned
                // client, before reqwest's request timeout can apply. Drop the
                // sender mapping so later requests get a fresh worker instead
                // of queueing behind that stalled resolution.
                self.reset_worker(&worker_key);
                Err(HostHttpError::new(
                    HostHttpErrorKind::Timeout,
                    format!(
                        "plugin HTTP worker timed out after {} ms",
                        response_timeout.as_millis()
                    ),
                ))
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                self.reset_worker(&worker_key);
                Err("plugin HTTP worker stopped".to_string().into())
            }
        }
    }

    /// Arm the per-operation indexer HTTP error capture on THIS host.
    ///
    /// Only this module's own tests call it. An indexer arms an equivalent
    /// capture on `ComponentHost`, which projects it through the same
    /// [`Self::record_captured_response`] / [`Self::record_transport_failure`]
    /// recorders. `request()` fills `final_response` on this host, so the
    /// setter stays with the capture it arms.
    #[allow(dead_code)]
    pub(crate) fn begin_indexer_error_capture(&self, context: IndexerErrorCaptureContext) {
        match self.state.lock() {
            Ok(mut state) => {
                state.indexer_error_capture = Some(ActiveIndexerErrorCapture {
                    context,
                    final_response: None,
                });
            }
            Err(error) => {
                tracing::warn!(error = %error, "failed to start indexer HTTP error capture")
            }
        }
    }

    /// See [`Self::begin_indexer_error_capture`].
    #[allow(dead_code)]
    pub(crate) fn set_indexer_request_accounting(
        &self,
        context: Option<IndexerRequestAccountingContext>,
    ) {
        if let Ok(mut state) = self.state.lock() {
            state.indexer_request_accounting = context;
        }
    }

    /// See [`Self::begin_indexer_error_capture`].
    #[allow(dead_code)]
    pub(crate) fn finish_indexer_error_capture(&self, operation_failed: bool) {
        let capture = match self.state.lock() {
            Ok(mut state) => state.indexer_error_capture.take(),
            Err(error) => {
                tracing::warn!(error = %error, "failed to finish indexer HTTP error capture");
                None
            }
        };
        let Some(capture) = capture else {
            return;
        };
        let Some(response) = capture.final_response else {
            if operation_failed {
                Self::record_transport_failure(&capture.context);
            }
            return;
        };
        if operation_failed && (200..300).contains(&response.status) {
            Self::record_captured_response(&capture.context, response);
        }
    }

    fn worker_sender(
        &self,
        worker_key: PluginHttpRequestClientKey,
    ) -> HostResult<(mpsc::SyncSender<PluginHttpWork>, PluginHttpInFlight)> {
        let mut workers = self
            .workers
            .lock()
            .map_err(|error| format!("plugin HTTP worker lock poisoned: {error}"))?;
        workers.next_use = workers.next_use.wrapping_add(1);
        let use_stamp = workers.next_use;
        if let Some(entry) = workers.entries.get_mut(&worker_key) {
            entry.last_use = use_stamp;
            entry
                .in_flight
                .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            return Ok((
                entry.sender.clone(),
                PluginHttpInFlight(Arc::clone(&entry.in_flight)),
            ));
        }
        while workers.entries.len() >= MAX_PLUGIN_HTTP_WORKERS {
            workers.evict_one();
        }

        let (sender, receiver) = mpsc::sync_channel::<PluginHttpWork>(32);
        let state = Arc::clone(&self.state);
        std::thread::Builder::new()
            .name("scryer-plugin-http".to_string())
            .spawn(move || {
                // This long-lived dispatcher owns the origin's pinned-client
                // cache. Request tasks receive Client clones, which share that
                // client's connection pool, so a slow request cannot block a
                // later request to the same indexer.
                let runtime = Arc::new(Mutex::new(PluginHttpWorkerRuntime::default()));
                let mut request_tasks: Vec<std::thread::JoinHandle<()>> = Vec::new();
                while let Ok(work) = receiver.recv() {
                    let mut still_running = Vec::new();
                    for task in request_tasks.drain(..) {
                        if task.is_finished() {
                            let _ = task.join();
                        } else {
                            still_running.push(task);
                        }
                    }
                    request_tasks = still_running;

                    let worker_state = Arc::clone(&state);
                    let worker_runtime = Arc::clone(&runtime);
                    let PluginHttpWork {
                        plugin_id,
                        request,
                        body,
                        timeout,
                        max_response_bytes,
                        response,
                    } = work;
                    match std::thread::Builder::new()
                        .name("scryer-plugin-http-request".to_string())
                        .spawn(move || {
                            let result = Self::request_inner(
                                &worker_state,
                                &worker_runtime,
                                &plugin_id,
                                request,
                                body,
                                timeout,
                                max_response_bytes,
                            );
                            let _ = response.send(result);
                        }) {
                        Ok(task) => request_tasks.push(task),
                        Err(error) => {
                            tracing::warn!(error = %error, "failed to start plugin HTTP request task");
                        }
                    }
                }
                // Keep the cached client owned by this dispatcher until all
                // request-client clones have been dropped off async runtimes.
                for task in request_tasks {
                    let _ = task.join();
                }
            })
            .map_err(|error| format!("failed to start plugin HTTP worker: {error}"))?;
        let in_flight = Arc::new(std::sync::atomic::AtomicUsize::new(1));
        workers.entries.insert(
            worker_key,
            PluginHttpWorkerEntry {
                sender: sender.clone(),
                last_use: use_stamp,
                in_flight: Arc::clone(&in_flight),
            },
        );
        Ok((sender, PluginHttpInFlight(in_flight)))
    }

    fn reset_worker(&self, worker_key: &PluginHttpRequestClientKey) {
        if let Ok(mut workers) = self.workers.lock() {
            workers.entries.remove(worker_key);
        }
    }

    fn request_inner(
        state: &Arc<Mutex<PluginHttpHostState>>,
        worker_runtime: &Arc<Mutex<PluginHttpWorkerRuntime>>,
        plugin_id: &str,
        request: PluginHttpRequest,
        body: Option<HttpBody>,
        timeout: Duration,
        max_response_bytes: Option<u64>,
    ) -> HostResult<PluginHttpResponse> {
        let (
            runtime,
            allowed_hosts,
            egress_policy,
            proxy_policy,
            destination_cooldown_key,
            max_http_response_bytes,
        ) = {
            let mut host_state = state
                .lock()
                .map_err(|error| format!("plugin HTTP host state lock poisoned: {error}"))?;
            host_state
                .last_responses
                .insert(plugin_id.to_string(), PluginHttpLastResponse::default());
            (
                host_state.runtime.clone(),
                host_state.allowed_hosts.clone(),
                host_state.egress_policy.clone(),
                host_state.proxy_policy.clone(),
                host_state.destination_cooldown_key.clone(),
                host_state.max_http_response_bytes,
            )
        };

        let max_http_response_bytes = max_response_bytes.map_or(max_http_response_bytes, |max| {
            Some(max.min(max_http_response_bytes.unwrap_or(DEFAULT_MAX_HTTP_RESPONSE_BYTES)))
        });

        enforce_allowed_hosts(allowed_hosts.as_deref(), &request.url)?;

        // A transport proxy carries bytes and solves nothing: the only change
        // it makes to this path is which client dials. Everything downstream —
        // header capture, set-cookie handling, captured responses, the response
        // size cap — is the direct path's, unchanged.
        //
        // The filter is "not a solver" rather than "is a transport" on purpose:
        // every non-solver kind has to land in this branch so it either dials
        // through its proxy or fails. A kind that fell through both filters
        // would egress directly, which is the one outcome a configured proxy
        // must never produce.
        let transport_policy = proxy_policy
            .as_ref()
            .filter(|policy| !policy.config.is_challenge_solver());
        // A solver reached through a proxy or tunnel sends every request it
        // owns through that route too: the first attempt, a request reusing
        // the solver's clearance, and the replay after a solve. Otherwise the
        // origin would see the clearance used from a different address than
        // the one that earned it. Without a route this stays `None` and the
        // solver path below is unchanged.
        let solver_route = match proxy_policy
            .as_ref()
            .filter(|policy| policy.config.is_challenge_solver())
        {
            Some(policy) => {
                transport_proxy::solver_reach_through(&policy.config).map_err(|message| {
                    solver::SolverHealthLedger::shared()
                        .record_failure(&policy.config.id, &message);
                    HostHttpError::new(HostHttpErrorKind::Transport, message)
                })?
            }
            None => None,
        };
        let egress_config = transport_policy
            .map(|policy| &policy.config)
            .or(solver_route);

        let driver = StreamDriver::for_body(body.as_ref())?;
        let request_client = if let Some(egress_config) = egress_config {
            if !egress_config.is_enabled {
                return Err(HostHttpError::new(
                    HostHttpErrorKind::RouteUnavailable,
                    format!("Proxy {} is disabled.", egress_config.name.trim()),
                ));
            }
            // The DNS-pinning guard cannot apply here: the socket is opened to
            // the proxy, and with `remote_dns` the destination name is resolved
            // at the proxy and may not resolve locally at all. The allowlist
            // above remains the primary boundary, and the operator has
            // explicitly routed this indexer through a proxy they configured.
            scryer_outbound_http::validate_operator_http_url(&request.url, "plugin HTTP")
                .map_err(HostHttpError::from)?;
            match &driver {
                Some(driver) => {
                    driver.transport_proxy_client(&runtime, egress_config, allowed_hosts.clone())?
                }
                None => worker_runtime
                    .lock()
                    .map_err(|error| format!("plugin HTTP worker runtime lock poisoned: {error}"))?
                    .transport_proxy_client(&runtime, egress_config, allowed_hosts.clone())
                    .map(EgressClient::Blocking)?,
            }
        } else {
            // The allowlist is the primary boundary; the guarded, DNS-pinned
            // client is the second layer that keeps a declared host from
            // reaching link-local / cloud-metadata space.
            pinned_egress_client(
                driver.as_ref(),
                &runtime,
                worker_runtime,
                &request.url,
                &egress_policy,
            )
            .inspect_err(|error| {
                tracing::warn!(
                    plugin = plugin_id,
                    url = %solver::sanitized_url_for_log(&request.url),
                    error = %error,
                    "plugin HTTP destination rejected"
                );
            })?
        };
        let started_at = Instant::now();
        let request_is_get = request
            .method
            .as_deref()
            .unwrap_or("GET")
            .eq_ignore_ascii_case("GET");
        // Reuse a previously solved clearance session for this proxy + origin so
        // repeat requests skip the solver entirely until the session goes stale.
        // Transport proxies have no clearance to merge.
        let session_headers = proxy_policy
            .as_ref()
            .filter(|policy| request_is_get && policy.config.is_challenge_solver())
            .map_or_default(|policy| {
                solver::SolvedSessionCache::shared()
                    .session_headers(&solver::solved_session_scope(&policy.config), &request.url)
            });
        let tally = Self::request_tally(state);
        let redirects = PluginRedirects {
            allowed_hosts: allowed_hosts.as_deref(),
            route: if egress_config.is_some() {
                RedirectRoute::Proxied(&request_client)
            } else {
                RedirectRoute::Direct {
                    driver: driver.as_ref(),
                    runtime: &runtime,
                    worker_runtime,
                    egress_policy: &egress_policy,
                }
            },
        };
        let redirects = Some(&redirects);
        let response = execute_request_with_extra_headers(
            &request_client,
            &request,
            body.clone(),
            Some(timeout),
            &session_headers,
            destination_cooldown_key.as_ref(),
            egress_config,
            tally.as_ref(),
            redirects,
        )?;
        if let Some(egress_config) = egress_config {
            transport_proxy::record_transport_proxy_success(egress_config);
        }
        let status = response.status();
        let status_code = status.as_u16();
        let headers = response_headers(&response);
        let captured_headers = captured_response_headers(&response);
        let direct_body = Bytes::from(read_response_body(response, max_http_response_bytes)?);
        let captured = CapturedIndexerHttpResponse {
            status: status_code,
            headers: captured_headers,
            body: direct_body.clone(),
        };
        if let Some(tally) = tally.as_ref() {
            tally.note_response(&captured);
        }
        Self::capture_indexer_response(state, captured);

        if status == StatusCode::TOO_MANY_REQUESTS {
            let response_bytes = direct_body.len();
            let rate_limit_message = direct_rate_limit_message(&headers, &direct_body);
            #[cfg(test)]
            Self::store_last_response(state, plugin_id, status_code, headers.clone())?;
            Self::store_rate_limit_message(state, plugin_id, rate_limit_message)?;
            tracing::debug!(
                plugin_id,
                status = status_code,
                elapsed_ms = started_at.elapsed().as_millis() as u64,
                response_bytes,
                "plugin HTTP request skipped proxy after direct rate limit"
            );
            return Ok(PluginHttpResponse {
                status: status_code,
                headers,
                body: direct_body,
            });
        }

        if let Some(policy) = proxy_policy
            .as_ref()
            .filter(|policy| policy.config.is_challenge_solver())
            && solver::looks_like_challenge_response(status_code, &headers, &direct_body)
        {
            let method = request.method.as_deref().unwrap_or("GET");
            if !method.eq_ignore_ascii_case("GET") {
                return Err(HostHttpError::new(
                    HostHttpErrorKind::RouteUnavailable,
                    format!(
                        "proxy only supports GET challenge solving for plugin HTTP requests; got {method}"
                    ),
                ));
            }
            if !session_headers.is_empty() {
                // The cached session no longer clears the challenge.
                solver::SolvedSessionCache::shared()
                    .invalidate(&solver::solved_session_scope(&policy.config), &request.url);
            }

            tracing::debug!(
                plugin_id,
                proxy_consumer_id = policy.consumer_id.as_str(),
                proxy_consumer_name = policy.consumer_name.as_str(),
                proxy_config_id = policy.config.id.as_str(),
                status = status_code,
                request_url = solver::sanitized_url_for_log(&request.url).as_str(),
                "plugin HTTP request detected browser challenge"
            );

            // The proxy endpoint itself is operator-configured, so it uses the
            // trusted client, or one dialling through the route the solver is
            // reached through. The plugin URL retry inside stays on the request
            // client chosen above.
            let proxy_client = {
                let mut worker_runtime = worker_runtime.lock().map_err(|error| {
                    format!("plugin HTTP worker runtime lock poisoned: {error}")
                })?;
                match solver_route {
                    Some(route) => worker_runtime.solver_route_client(&runtime, route)?,
                    None => worker_runtime.proxy_client(&runtime)?,
                }
            };
            let solved = match execute_challenge_solver_request(
                &proxy_client,
                &request_client,
                policy,
                &request,
                ChallengeSolverRequestOptions {
                    original_body: body,
                    original_timeout: Some(timeout),
                    max_http_response_bytes,
                    destination_cooldown_key: destination_cooldown_key.as_ref(),
                    tally: tally.as_ref(),
                    redirects,
                    replay_route: solver_route,
                },
            ) {
                Ok(solved) => {
                    solver::SolverHealthLedger::shared().record_success(&policy.config.id);
                    solved
                }
                Err(error) => {
                    if error.solver_service_failure {
                        solver::SolverHealthLedger::shared()
                            .record_failure(&policy.config.id, &error);
                    }
                    return Err(error);
                }
            };
            let response_bytes = solved.body.len();
            Self::capture_indexer_response(state, solved.captured_response.clone());
            #[cfg(test)]
            Self::store_last_response(
                state,
                plugin_id,
                solved.status_code,
                solved.headers.clone(),
            )?;
            tracing::debug!(
                plugin_id,
                proxy_consumer_id = policy.consumer_id.as_str(),
                proxy_config_id = policy.config.id.as_str(),
                status = solved.status_code,
                elapsed_ms = started_at.elapsed().as_millis() as u64,
                response_bytes,
                "plugin HTTP request completed through proxy"
            );
            if let Some(error) = solved.terminal_error {
                return Err(error.into());
            }
            return Ok(PluginHttpResponse {
                status: solved.status_code,
                headers: solved.headers,
                body: solved.body,
            });
        }

        let response_bytes = direct_body.len();
        #[cfg(test)]
        Self::store_last_response(state, plugin_id, status_code, headers.clone())?;
        tracing::debug!(
            plugin_id,
            status = status_code,
            elapsed_ms = started_at.elapsed().as_millis() as u64,
            response_bytes,
            "plugin HTTP request completed"
        );
        // Every status keeps its body: an error body is often the only account
        // of what went wrong.
        Ok(PluginHttpResponse {
            status: status_code,
            headers,
            body: direct_body,
        })
    }

    #[cfg(test)]
    pub(crate) fn status_code(&self, plugin_id: &str) -> HostResult<u16> {
        let host_state = self
            .state
            .lock()
            .map_err(|error| format!("plugin HTTP host state lock poisoned: {error}"))?;
        Ok(host_state
            .last_responses
            .get(plugin_id)
            .map_or_default(|response| response.status_code))
    }

    #[cfg(test)]
    pub(crate) fn headers(&self, plugin_id: &str) -> HostResult<Option<BTreeMap<String, String>>> {
        let host_state = self
            .state
            .lock()
            .map_err(|error| format!("plugin HTTP host state lock poisoned: {error}"))?;
        Ok(host_state
            .last_responses
            .get(plugin_id)
            .filter(|response| !response.headers.is_empty())
            .map(|response| response.headers.clone()))
    }

    /// The last 429 explanation this host recorded for `plugin_id`.
    ///
    /// Only tests read it: an indexer reads rate limiting from its own host.
    /// It stays with the recording path that fills it.
    #[allow(dead_code)]
    pub(crate) fn rate_limit_message(&self, plugin_id: &str) -> HostResult<Option<String>> {
        let host_state = self
            .state
            .lock()
            .map_err(|error| format!("plugin HTTP host state lock poisoned: {error}"))?;
        Ok(host_state
            .last_responses
            .get(plugin_id)
            .and_then(|response| response.rate_limit_message.clone()))
    }

    /// The immutable accounting identity takes precedence over error capture.
    /// Error capture is the fallback for a caller that set only that context.
    fn request_tally(state: &Arc<Mutex<PluginHttpHostState>>) -> Option<IndexerRequestTally> {
        let state = state.lock().ok()?;
        state
            .indexer_request_accounting
            .as_ref()
            .map(IndexerRequestAccountingContext::tally)
            .or_else(|| {
                state
                    .indexer_error_capture
                    .as_ref()
                    .map(|capture| capture.context.tally())
            })
    }

    fn capture_indexer_response(
        state: &Arc<Mutex<PluginHttpHostState>>,
        response: CapturedIndexerHttpResponse,
    ) {
        let immediate_capture = match state.lock() {
            Ok(mut host_state) => {
                let Some(capture) = host_state.indexer_error_capture.as_mut() else {
                    return;
                };
                capture.final_response = Some(response.clone());
                (!(200..300).contains(&response.status)).then(|| capture.context.clone())
            }
            Err(error) => {
                tracing::warn!(error = %error, "failed to capture indexer HTTP response");
                None
            }
        };
        if let Some(capture) = immediate_capture {
            Self::record_captured_response(&capture, response);
        }
    }

    pub(crate) fn record_captured_response(
        capture: &IndexerErrorCaptureContext,
        response: CapturedIndexerHttpResponse,
    ) {
        if !scryer_application::indexer_error_history_is_persistable(&capture.indexer_id) {
            // A connection test has no stored indexer to hang history on. The
            // probe's own error is the answer the operator is waiting for; a
            // guaranteed foreign-key failure behind it is noise at best.
            tracing::debug!(
                indexer_id = capture.indexer_id.as_str(),
                "skipping indexer error history for a synthetic indexer id"
            );
            return;
        }

        let classified =
            classify_indexer_http_response(&response).unwrap_or_else(unknown_indexer_error);
        let error = scryer_application::NewIndexerError {
            id: uuid::Uuid::new_v4().to_string(),
            indexer_id: capture.indexer_id.clone(),
            indexer_name: capture.indexer_name.clone(),
            operation: capture.operation,
            classification: classified.classification,
            provider_error_code: classified.provider_error_code,
            message: classified.message.to_string(),
            content_type: indexer_response_content_type(&response),
            response: Some(response),
            occurred_at: chrono::Utc::now(),
        };
        if let Err(error) = capture.recorder.record(error) {
            tracing::warn!(
                indexer_id = capture.indexer_id.as_str(),
                error = %error,
                "failed to persist captured indexer HTTP response"
            );
        }
    }

    pub(crate) fn record_transport_failure(capture: &IndexerErrorCaptureContext) {
        tracing::warn!(
            indexer_id = capture.indexer_id.as_str(),
            operation = capture.operation.as_str(),
            "indexer plugin operation failed without an HTTP response"
        );
        if !scryer_application::indexer_error_history_is_persistable(&capture.indexer_id) {
            return;
        }
        let error = scryer_application::NewIndexerError {
            id: uuid::Uuid::new_v4().to_string(),
            indexer_id: capture.indexer_id.clone(),
            indexer_name: capture.indexer_name.clone(),
            operation: capture.operation,
            classification: scryer_application::IndexerErrorClassification::Unknown,
            provider_error_code: None,
            message: "Indexer plugin command failed without an HTTP response".to_string(),
            content_type: None,
            response: None,
            occurred_at: chrono::Utc::now(),
        };
        if let Err(error) = capture.recorder.record(error) {
            tracing::warn!(
                indexer_id = capture.indexer_id.as_str(),
                error = %error,
                "failed to persist indexer transport error"
            );
        }
    }

    pub(crate) fn record_host_policy_denial(capture: &IndexerErrorCaptureContext, host: &str) {
        const CODE: &str = "indexer_host_not_allowed";
        let message =
            format!("{CODE}: Host {host} is missing permission for this indexer instance");
        tracing::warn!(
            indexer_id = capture.indexer_id.as_str(),
            reason = CODE,
            hostname = host,
            "Indexer request denied by instance host policy"
        );
        if !scryer_application::indexer_error_history_is_persistable(&capture.indexer_id) {
            return;
        }
        let error = scryer_application::NewIndexerError {
            id: uuid::Uuid::new_v4().to_string(),
            indexer_id: capture.indexer_id.clone(),
            indexer_name: capture.indexer_name.clone(),
            operation: capture.operation,
            classification: scryer_application::IndexerErrorClassification::Unknown,
            provider_error_code: None,
            message,
            content_type: None,
            response: None,
            occurred_at: chrono::Utc::now(),
        };
        if capture.recorder.record(error).is_err() {
            tracing::warn!(
                indexer_id = capture.indexer_id.as_str(),
                "Failed to persist indexer host-policy error"
            );
        }
    }

    fn store_rate_limit_message(
        state: &Arc<Mutex<PluginHttpHostState>>,
        plugin_id: &str,
        message: String,
    ) -> HostResult<()> {
        let mut host_state = state
            .lock()
            .map_err(|error| format!("plugin HTTP host state lock poisoned: {error}"))?;
        if let Some(response) = host_state.last_responses.get_mut(plugin_id) {
            response.rate_limit_message = Some(message);
        }
        Ok(())
    }

    /// For the tests that ask a host what it last received.
    #[cfg(test)]
    fn store_last_response(
        state: &Arc<Mutex<PluginHttpHostState>>,
        plugin_id: &str,
        status_code: u16,
        headers: BTreeMap<String, String>,
    ) -> HostResult<()> {
        let mut host_state = state
            .lock()
            .map_err(|error| format!("plugin HTTP host state lock poisoned: {error}"))?;
        host_state.last_responses.insert(
            plugin_id.to_string(),
            PluginHttpLastResponse {
                status_code,
                headers,
                rate_limit_message: None,
            },
        );
        Ok(())
    }
}

/// Reqwest applies this before issuing each hop, while retaining its request
/// deadline, redirect method semantics, and cross-origin credential stripping.
pub(crate) fn plugin_transport_redirect_policy(
    allowed_hosts: Option<Vec<String>>,
) -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(move |attempt| {
        if attempt.previous().len() >= scryer_outbound_http::DEFAULT_TRUSTED_REDIRECT_HOPS {
            return attempt.error("plugin HTTP redirect limit exceeded");
        }
        let destination = attempt.url().as_str();
        if enforce_allowed_hosts(allowed_hosts.as_deref(), destination).is_err()
            || scryer_outbound_http::validate_operator_http_url(destination, "plugin HTTP").is_err()
        {
            return attempt.error("plugin HTTP redirect destination is not allowed");
        }
        attempt.follow()
    })
}

pub(crate) fn enforce_allowed_hosts(
    allowed_hosts: Option<&[String]>,
    request_url: &str,
) -> HostResult<()> {
    let url = url::Url::parse(request_url).map_err(|error| {
        HostHttpError::new(
            HostHttpErrorKind::InvalidRequest,
            format!("Invalid URL: {error:?}"),
        )
    })?;
    let host = url.host_str().unwrap_or_default();
    let matches = allowed_hosts.is_some_and(|patterns| {
        patterns.iter().any(|pattern| {
            pattern == host
                || Pattern::new(pattern).map_or_default(|compiled| compiled.matches(host))
        })
    });

    if matches {
        return Ok(());
    }

    // Never interpolate the raw request URL here: for indexer requests it
    // carries `?apikey=`/`passkey=` credentials that would otherwise leak into
    // WARN logs and the user-facing error. Log the query-stripped URL instead.
    Err(HostHttpError::new(
        HostHttpErrorKind::ForbiddenOrigin,
        format!(
            "HTTP request to {} is not allowed",
            solver::sanitized_url_for_log(request_url)
        ),
    ))
}

fn merge_cookie_headers(original: Option<&str>, solved: &str) -> Option<String> {
    let mut cookies: Vec<(String, String)> = Vec::new();
    for header in original.into_iter().chain(std::iter::once(solved)) {
        for raw_pair in header.split(';') {
            let pair = raw_pair.trim();
            if !solver::safe_cookie_pair(pair) {
                continue;
            }
            let Some((name, value)) = pair.split_once('=') else {
                continue;
            };
            let name = name.trim().to_string();
            let value = value.trim().to_string();
            if let Some(existing) = cookies.iter_mut().find(|(existing, _)| existing == &name) {
                existing.1 = value;
            } else {
                cookies.push((name, value));
            }
        }
    }
    (!cookies.is_empty()).then(|| {
        cookies
            .into_iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join("; ")
    })
}

/// The client a request goes out on.
#[derive(Clone)]
enum EgressClient {
    Blocking(Client),
    /// For a body sent in pieces. The blocking client loses the answer of a
    /// server that replies before it has read all of such a body.
    Streaming {
        client: reqwest::Client,
        driver: StreamDriver,
    },
}

/// Drives the async client from the request's own thread, for one request and
/// the redirects it follows.
#[derive(Clone, Debug)]
struct StreamDriver(Arc<tokio::runtime::Runtime>);

impl StreamDriver {
    /// A driver when `body` is sent in pieces, and none otherwise.
    fn for_body(body: Option<&HttpBody>) -> HostResult<Option<Self>> {
        match body {
            Some(HttpBody::Pieces(_)) => tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map(|runtime| Some(Self(Arc::new(runtime))))
                .map_err(|error| format!("failed to start a plugin HTTP request: {error}").into()),
            Some(HttpBody::Whole(_)) | None => Ok(None),
        }
    }

    fn client(&self, client: reqwest::Client) -> EgressClient {
        EgressClient::Streaming {
            client,
            driver: self.clone(),
        }
    }

    /// As [`PluginHttpWorkerRuntime::pinned_request_client`].
    fn pinned_request_client(
        &self,
        runtime: &PluginHttpRuntime,
        request_url: &str,
        egress_policy: &scryer_outbound_http::PluginEgressPolicy,
    ) -> HostResult<EgressClient> {
        let extra_ca_bundle_pem = runtime.extra_ca_bundle_pem()?;
        let target = self
            .0
            .block_on(
                scryer_outbound_http::prepare_plugin_http_target_with_extra_ca(
                    request_url,
                    &extra_ca_bundle_pem,
                    "plugin HTTP",
                    egress_policy,
                ),
            )
            .map_err(HostHttpError::from)?;
        Ok(self.client(target.client().clone()))
    }

    /// As [`PluginHttpWorkerRuntime::transport_proxy_client`].
    fn transport_proxy_client(
        &self,
        runtime: &PluginHttpRuntime,
        config: &scryer_domain::ProxyConfig,
        allowed_hosts: Option<Vec<String>>,
    ) -> HostResult<EgressClient> {
        let extra_ca_bundle_pem = runtime.extra_ca_bundle_pem()?;
        let client = transport_proxy::transport_proxied_reqwest_client_with_redirect_policy(
            config,
            &extra_ca_bundle_pem,
            plugin_transport_redirect_policy(allowed_hosts),
        )
        .inspect_err(|message| {
            transport_proxy::record_transport_proxy_failure(config, message);
        })?;
        Ok(self.client(client))
    }
}

/// The client pinned to the origin of `url`, blocking unless `driver` sends the
/// request.
fn pinned_egress_client(
    driver: Option<&StreamDriver>,
    runtime: &PluginHttpRuntime,
    worker_runtime: &Mutex<PluginHttpWorkerRuntime>,
    url: &str,
    egress_policy: &scryer_outbound_http::PluginEgressPolicy,
) -> HostResult<EgressClient> {
    match driver {
        Some(driver) => driver.pinned_request_client(runtime, url, egress_policy),
        None => worker_runtime
            .lock()
            .map_err(|error| format!("plugin HTTP worker runtime lock poisoned: {error}"))?
            .pinned_request_client(runtime, url, egress_policy)
            .map(EgressClient::Blocking),
    }
}

/// An answer, from whichever client sent the request.
#[derive(Debug)]
enum EgressResponse {
    Blocking(reqwest::blocking::Response),
    Streaming {
        response: reqwest::Response,
        driver: StreamDriver,
    },
}

impl EgressResponse {
    fn status(&self) -> StatusCode {
        match self {
            Self::Blocking(response) => response.status(),
            Self::Streaming { response, .. } => response.status(),
        }
    }

    fn headers(&self) -> &reqwest::header::HeaderMap {
        match self {
            Self::Blocking(response) => response.headers(),
            Self::Streaming { response, .. } => response.headers(),
        }
    }

    fn url(&self) -> &reqwest::Url {
        match self {
            Self::Blocking(response) => response.url(),
            Self::Streaming { response, .. } => response.url(),
        }
    }
}

/// How the host follows a redirect itself.
struct PluginRedirects<'a> {
    allowed_hosts: Option<&'a [String]>,
    route: RedirectRoute<'a>,
}

enum RedirectRoute<'a> {
    /// Each hop gets a client pinned to its own origin.
    Direct {
        driver: Option<&'a StreamDriver>,
        runtime: &'a PluginHttpRuntime,
        worker_runtime: &'a Mutex<PluginHttpWorkerRuntime>,
        egress_policy: &'a scryer_outbound_http::PluginEgressPolicy,
    },
    /// Every hop goes through the operator's proxy. Its client follows
    /// redirects under [`plugin_transport_redirect_policy`], except where the
    /// body has to be sent again and the client cannot rewind it.
    Proxied(&'a EgressClient),
}

impl PluginRedirects<'_> {
    fn follows_for(&self, body: Option<&HttpBody>) -> bool {
        match self.route {
            RedirectRoute::Direct { .. } => true,
            RedirectRoute::Proxied(_) => body.is_some_and(|body| !body.client_can_resend()),
        }
    }

    fn client_for(&self, url: &str) -> HostResult<EgressClient> {
        enforce_allowed_hosts(self.allowed_hosts, url)?;
        match &self.route {
            RedirectRoute::Direct {
                driver,
                runtime,
                worker_runtime,
                egress_policy,
            } => pinned_egress_client(*driver, runtime, worker_runtime, url, egress_policy),
            RedirectRoute::Proxied(client) => {
                scryer_outbound_http::validate_operator_http_url(url, "plugin HTTP")
                    .map_err(HostHttpError::from)?;
                Ok((*client).clone())
            }
        }
    }
}

/// Credential-bearing request headers dropped when a redirect changes origin.
const CROSS_ORIGIN_REDIRECT_STRIPPED_HEADERS: &[&str] = &[
    "authorization",
    "cookie",
    "cookie2",
    "proxy-authorization",
    "www-authenticate",
    "x-plex-token",
    "x-api-key",
    "x-emby-token",
    "x-mediabrowser-token",
];

#[expect(
    clippy::too_many_arguments,
    reason = "the shared dispatch boundary carries request, proxy, redirect and accounting context explicitly"
)]
fn execute_request_with_extra_headers(
    client: &EgressClient,
    request: &PluginHttpRequest,
    body: Option<HttpBody>,
    timeout: Option<Duration>,
    extra_headers: &[(String, String)],
    destination_cooldown_key: Option<&scryer_outbound_http::DestinationKey>,
    transport_proxy_config: Option<&scryer_domain::ProxyConfig>,
    tally: Option<&IndexerRequestTally>,
    redirects: Option<&PluginRedirects<'_>>,
) -> HostResult<EgressResponse> {
    let deadline = timeout.map(|timeout| Instant::now() + timeout);
    let Some(redirects) = redirects.filter(|redirects| redirects.follows_for(body.as_ref())) else {
        return execute_single_request_with_extra_headers(
            client,
            request,
            body,
            deadline,
            extra_headers,
            destination_cooldown_key,
            transport_proxy_config,
            tally,
        );
    };
    let mut client = client.clone();
    let mut request = request.clone();
    let mut body = body;
    let mut extra_headers = extra_headers.to_vec();
    let mut hops = 0;
    loop {
        let response = execute_single_request_with_extra_headers(
            &client,
            &request,
            body.clone(),
            deadline,
            &extra_headers,
            destination_cooldown_key,
            transport_proxy_config,
            tally,
        )?;
        let status = response.status();
        if !matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308) {
            return Ok(response);
        }
        let Some(location) = response.headers().get(reqwest::header::LOCATION) else {
            return Ok(response);
        };
        if hops >= scryer_outbound_http::DEFAULT_TRUSTED_REDIRECT_HOPS {
            return Err(HostHttpError::new(
                HostHttpErrorKind::RedirectFailed,
                "plugin HTTP redirect limit exceeded",
            ));
        }
        let next = location
            .to_str()
            .ok()
            .and_then(|location| response.url().join(location).ok())
            .ok_or_else(|| {
                HostHttpError::new(
                    HostHttpErrorKind::RedirectFailed,
                    "plugin HTTP redirect location is invalid",
                )
            })?;
        // Rebuild a pinned client for every origin before dispatch, rather
        // than letting reqwest resolve a redirect outside the egress guard.
        client = redirects.client_for(next.as_str())?;
        if response.url().origin() != next.origin() {
            let keep_header = |name: &str| {
                !CROSS_ORIGIN_REDIRECT_STRIPPED_HEADERS
                    .iter()
                    .any(|sensitive| name.eq_ignore_ascii_case(sensitive))
            };
            request.headers.retain(|name, _| keep_header(name));
            extra_headers.retain(|(name, _)| keep_header(name));
        }
        let keep_header = |name: &str| {
            !name.eq_ignore_ascii_case("host")
                && !(response.url().scheme() == "https"
                    && next.scheme() == "http"
                    && name.eq_ignore_ascii_case("referer"))
        };
        request.headers.retain(|name, _| keep_header(name));
        extra_headers.retain(|(name, _)| keep_header(name));
        let method = request.method.as_deref().unwrap_or("GET");
        if status == StatusCode::SEE_OTHER
            || (matches!(status.as_u16(), 301 | 302) && method.eq_ignore_ascii_case("POST"))
        {
            if !method.eq_ignore_ascii_case("HEAD") {
                request.method = Some("GET".into());
            }
            body = None;
            let keep_header = |name: &str| {
                ![
                    "content-type",
                    "content-length",
                    "content-encoding",
                    "transfer-encoding",
                ]
                .iter()
                .any(|header| name.eq_ignore_ascii_case(header))
            };
            request.headers.retain(|name, _| keep_header(name));
            extra_headers.retain(|(name, _)| keep_header(name));
        }
        hops += 1;
        tracing::debug!(
            status = status.as_u16(),
            redirect_hop = hops,
            destination_host = next.host_str(),
            "plugin HTTP redirect followed"
        );
        request.url = next.into();
    }
}

/// The one place a plugin's HTTP request reaches the network on this host.
///
/// `tally` is counted here rather than at the call sites because both of them
/// — the direct send and the post-solve replay — pass through this function,
/// and because the count must happen *after* the cooldown gate below: that gate
/// can reject a request before it is dispatched, and a request that never left
/// is not one the indexer served.
#[expect(
    clippy::too_many_arguments,
    reason = "the shared dispatch boundary carries request, proxy, and accounting context explicitly"
)]
fn execute_single_request_with_extra_headers(
    client: &EgressClient,
    request: &PluginHttpRequest,
    body: Option<HttpBody>,
    deadline: Option<Instant>,
    extra_headers: &[(String, String)],
    destination_cooldown_key: Option<&scryer_outbound_http::DestinationKey>,
    // `Some` only when `client` dials through a transport proxy. It changes
    // nothing about the request; it only lets a connector failure be reported
    // as "the proxy is unreachable" rather than "the indexer is down".
    transport_proxy_config: Option<&scryer_domain::ProxyConfig>,
    tally: Option<&IndexerRequestTally>,
) -> HostResult<EgressResponse> {
    let method = Method::from_bytes(
        request
            .method
            .as_deref()
            .unwrap_or("GET")
            .to_uppercase()
            .as_bytes(),
    )
    .map_err(|error| {
        HostHttpError::new(
            HostHttpErrorKind::InvalidRequest,
            format!("Invalid HTTP method: {error}"),
        )
    })?;

    let solved_cookie = extra_headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("cookie"))
        .map(|(_, value)| value.as_str());
    let original_cookie = request
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("cookie"))
        .map(|(_, value)| value.as_str());
    let merged_cookie =
        solved_cookie.and_then(|solved| merge_cookie_headers(original_cookie, solved));

    // The host marks every plugin request, on every hop, and a plugin cannot
    // set or remove the mark. A request that cannot be marked is not sent.
    let marker = scryer_outbound_http::plugin_request_marker()
        .map_err(|error| HostHttpError::new(HostHttpErrorKind::Transport, error.to_string()))?;
    let mut headers = Vec::with_capacity(request.headers.len() + extra_headers.len() + 1);
    for (name, value) in &request.headers {
        if scryer_outbound_http::is_plugin_request_marker_header(name) {
            continue;
        }
        // Solver-session headers replace matching plugin headers, except Cookie:
        // preserve unrelated indexer cookies and overlay solved cookie names.
        if extra_headers
            .iter()
            .any(|(extra, _)| extra.eq_ignore_ascii_case(name))
        {
            continue;
        }
        headers.push((name.as_str(), value.as_str()));
    }
    for (name, value) in extra_headers {
        if scryer_outbound_http::is_plugin_request_marker_header(name) {
            continue;
        }
        if name.eq_ignore_ascii_case("cookie") {
            if let Some(value) = merged_cookie.as_deref() {
                headers.push((name.as_str(), value));
            }
        } else {
            headers.push((name.as_str(), value.as_str()));
        }
    }
    headers.push((scryer_outbound_http::PLUGIN_REQUEST_MARKER_HEADER, marker));

    // Only indexer adapters give their host a destination cooldown key, and it
    // is the key the upstream scheduler admits against, so their requests obey
    // and record into the indexer registry. Other plugin traffic stays general.
    let registry = if destination_cooldown_key.is_some() {
        scryer_outbound_http::RateLimitRegistry::indexers()
    } else {
        scryer_outbound_http::RateLimitRegistry::new()
    };
    let observe_dispatch = || {
        if let Some(tally) = tally
            && !tally.try_note_sent_blocking(&request.url)
        {
            return Err(scryer_outbound_http::BlockingOutboundHttpError::DispatchRejected);
        }
        Ok(())
    };
    let budget = deadline.map(|deadline| deadline.saturating_duration_since(Instant::now()));
    let result = match client {
        EgressClient::Blocking(client) => {
            let mut builder = client.request(method, &request.url);
            for (name, value) in headers {
                builder = builder.header(name, value);
            }
            match body {
                Some(HttpBody::Whole(bytes)) => builder = builder.body(bytes),
                Some(HttpBody::Pieces(_)) => {
                    return Err(HostHttpError::new(
                        HostHttpErrorKind::Transport,
                        "a body in pieces needs the streaming client",
                    ));
                }
                None => {}
            }
            match deadline {
                Some(deadline) => scryer_outbound_http::send_blocking_reqwest_request_with_cooldown_policy_until_and_dispatch_observer(
                    &registry,
                    builder,
                    budget,
                    destination_cooldown_key.cloned(),
                    deadline,
                    observe_dispatch,
                ),
                None => scryer_outbound_http::send_blocking_reqwest_request_with_cooldown_policy_and_dispatch_observer(
                    &registry,
                    builder,
                    None,
                    destination_cooldown_key.cloned(),
                    observe_dispatch,
                ),
            }
            .map(EgressResponse::Blocking)
        }
        EgressClient::Streaming { client, driver } => {
            let mut builder = client.request(method, &request.url);
            for (name, value) in headers {
                builder = builder.header(name, value);
            }
            match body {
                Some(HttpBody::Whole(bytes)) => builder = builder.body(bytes),
                Some(HttpBody::Pieces(pieces)) => {
                    builder = builder
                        .header(reqwest::header::CONTENT_LENGTH, pieces.length())
                        .body(pieces.into_client_body());
                }
                None => {}
            }
            scryer_outbound_http::send_reqwest_request_on_runtime_with_cooldown_policy_and_dispatch_observer(
                &driver.0,
                &registry,
                builder,
                budget,
                destination_cooldown_key.cloned(),
                deadline,
                observe_dispatch,
            )
            .map(|response| EgressResponse::Streaming {
                response,
                driver: driver.clone(),
            })
        }
    };

    if let Some(tally) = tally {
        match &result {
            Ok(_) => {}
            Err(scryer_outbound_http::BlockingOutboundHttpError::Request(_)) => {
                tally.note_result(IndexerRequestResult::NoResponse);
            }
            // Rejected by the local cooldown or deadline gate before dispatch.
            // Counting these would inflate the dashboard exactly when an
            // indexer is rate limited, which is when the number matters most.
            Err(
                scryer_outbound_http::BlockingOutboundHttpError::CooldownBudgetExceeded { .. }
                | scryer_outbound_http::BlockingOutboundHttpError::DeadlineExceeded
                | scryer_outbound_http::BlockingOutboundHttpError::DispatchRejected,
            ) => {}
        }
    }

    let quota_error = if matches!(
        &result,
        Err(scryer_outbound_http::BlockingOutboundHttpError::DispatchRejected)
    ) {
        tally.and_then(IndexerRequestTally::take_dispatch_error)
    } else {
        None
    };
    result.map_err(|error| match error {
        scryer_outbound_http::BlockingOutboundHttpError::Request(error) if error.is_timeout() => {
            HostHttpError::new(HostHttpErrorKind::Timeout, "timeout")
        }
        scryer_outbound_http::BlockingOutboundHttpError::Request(error) => {
            match transport_proxy_config
                .and_then(|config| transport_proxy::transport_proxy_connect_failure(config, &error))
            {
                Some(message) => {
                    // Recorded here because the blocking worker cannot reach a
                    // repository; the async pass that owns one flushes it.
                    if let Some(config) = transport_proxy_config {
                        transport_proxy::record_transport_proxy_failure(config, &message);
                    }
                    message.into()
                }
                None => scryer_outbound_http::BlockingOutboundHttpError::Request(error)
                    .to_string()
                    .into(),
            }
        }
        scryer_outbound_http::BlockingOutboundHttpError::DeadlineExceeded => {
            HostHttpError::new(HostHttpErrorKind::Timeout, "HTTP deadline exhausted")
        }
        scryer_outbound_http::BlockingOutboundHttpError::DispatchRejected => quota_error
            .map(HostHttpError::monthly_quota)
            .unwrap_or_else(|| {
                HostHttpError::new(HostHttpErrorKind::Transport, "dispatch rejected")
            }),
        other => other.to_string().into(),
    })
}

fn response_headers(response: &EgressResponse) -> BTreeMap<String, String> {
    let mut headers = BTreeMap::new();
    for (name, value) in response.headers() {
        if let Ok(value) = value.to_str() {
            headers.insert(name.as_str().to_string(), value.to_string());
        }
    }
    headers
}

fn captured_response_headers(response: &EgressResponse) -> Vec<CapturedIndexerHttpHeader> {
    response
        .headers()
        .iter()
        .map(|(name, value)| CapturedIndexerHttpHeader {
            name: name.as_str().to_string(),
            value: value.as_bytes().to_vec(),
        })
        .collect()
}

fn captured_headers_from_text(
    headers: &BTreeMap<String, String>,
) -> Vec<CapturedIndexerHttpHeader> {
    headers
        .iter()
        .map(|(name, value)| CapturedIndexerHttpHeader {
            name: name.clone(),
            value: value.as_bytes().to_vec(),
        })
        .collect()
}

fn direct_rate_limit_message(headers: &BTreeMap<String, String>, body: &[u8]) -> String {
    let mut message = prowlarr_xml_error_description(body)
        .map(|description| format!("HTTP 429: {description}"))
        .unwrap_or_else(|| "HTTP 429: rate limited".to_string());
    let retry_after = headers
        .get("retry-after")
        .and_then(|value| scryer_outbound_http::parse_retry_after(value))
        .map(|(delay, _)| delay);
    if let Some(retry_after) = retry_after {
        message.push_str(&format!("; retry after {}s", retry_after.as_secs()));
    }
    message
}

fn prowlarr_xml_error_description(body: &[u8]) -> Option<String> {
    // Prowlarr's NewznabController::CreateErrorXML emits an XML declaration followed by
    // one root element: <error code="429" description="..." />.
    // The body is the bounded reply already read; the reader stops at the
    // first element.
    let mut reader = scryer_codec::xml::reader(body);
    loop {
        match reader.read_event().ok()? {
            Event::Start(element) | Event::Empty(element) => {
                if element.name().as_ref() != "error" {
                    return None;
                }

                let mut code = None;
                let mut description = None;
                for attribute in element.attributes() {
                    let attribute = attribute.ok()?;
                    let value = scryer_codec::xml::attr_value(&attribute)
                        .ok()?
                        .trim()
                        .to_string();
                    match attribute.key.as_ref() {
                        "code" => code = Some(value),
                        "description" => description = (!value.is_empty()).then_some(value),
                        _ => {}
                    }
                }

                return (code.as_deref() == Some("429"))
                    .then_some(description)
                    .flatten();
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}

fn read_response_body(
    response: EgressResponse,
    max_http_response_bytes: Option<u64>,
) -> HostResult<Vec<u8>> {
    let max = max_http_response_bytes.unwrap_or(DEFAULT_MAX_HTTP_RESPONSE_BYTES);
    let too_large = || {
        HostHttpError::new(
            HostHttpErrorKind::ResponseTooLarge,
            format!("HTTP response exceeds the configured maximum number of bytes: {max}"),
        )
    };
    match response {
        EgressResponse::Blocking(response) => {
            let declared = response.content_length();
            if declared.is_some_and(|length| length > max) {
                return Err(too_large());
            }
            read_blocking_body(response, declared, max)
                .map_err(|error| error.to_string())?
                .ok_or_else(too_large)
        }
        EgressResponse::Streaming { response, driver } => {
            let limit = usize::try_from(max).unwrap_or(usize::MAX);
            driver
                .0
                .block_on(scryer_outbound_http::read_body_bounded(response, limit))
                .map_err(|error| match error {
                    scryer_outbound_http::BoundedBodyError::TooLarge { .. } => too_large(),
                    scryer_outbound_http::BoundedBodyError::Read(error) => error.to_string().into(),
                })
        }
    }
}

/// Reads a body whole without a runtime, in buffers that grow as
/// [`scryer_outbound_http::read_body_bounded`] grows them. `None` when it passes
/// `max` bytes.
fn read_blocking_body(
    mut reader: impl Read,
    declared: Option<u64>,
    max: u64,
) -> std::io::Result<Option<Vec<u8>>> {
    let mut body = Vec::new();
    let mut piece = [0u8; 16 * 1024];
    loop {
        let read = match reader.read(&mut piece) {
            Ok(0) => return Ok(Some(body)),
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if (body.len() as u64).saturating_add(read as u64) > max {
            return Ok(None);
        }
        let piece = piece.get(..read).unwrap_or_default();
        scryer_outbound_http::append_body_piece(&mut body, piece, declared);
    }
}

#[derive(Default)]
struct ChallengeSolverRequestOptions<'a> {
    original_body: Option<HttpBody>,
    original_timeout: Option<Duration>,
    max_http_response_bytes: Option<u64>,
    destination_cooldown_key: Option<&'a scryer_outbound_http::DestinationKey>,
    /// Carries the caller's tally through the solve. A solve costs the account
    /// two requests, and both are counted: the solver fetches the indexer URL
    /// itself, API key and all, and then we replay the request ourselves.
    tally: Option<&'a IndexerRequestTally>,
    redirects: Option<&'a PluginRedirects<'a>>,
    /// The route the solver is reached through, when it has one. The replay
    /// then goes through it as well; `request_client` already dials it.
    replay_route: Option<&'a scryer_domain::ProxyConfig>,
}

fn execute_challenge_solver_request(
    proxy_client: &Client,
    request_client: &EgressClient,
    policy: &ProxyPolicy,
    request: &PluginHttpRequest,
    options: ChallengeSolverRequestOptions<'_>,
) -> HostResult<ProxiedHttpResponse> {
    let ChallengeSolverRequestOptions {
        original_body,
        original_timeout,
        max_http_response_bytes,
        destination_cooldown_key,
        tally,
        redirects,
        replay_route,
    } = options;
    if !policy.config.is_enabled {
        return Err(HostHttpError::new(
            HostHttpErrorKind::RouteUnavailable,
            format!("Proxy {} is disabled.", policy.config.name.trim()),
        ));
    }

    let provider = policy.config.provider_type;
    let provider_name = solver::solver_provider_name(provider);
    let endpoint = solver::solver_solve_endpoint(&policy.config.base_url);
    let solver_timeout = scryer_outbound_http::effective_proxy_request_timeout(
        policy.config.request_timeout_seconds,
    );
    let solver_deadline = Instant::now() + solver_timeout;
    tracing::debug!(
        proxy_consumer_id = policy.consumer_id.as_str(),
        proxy_consumer_name = policy.consumer_name.as_str(),
        proxy_config_id = policy.config.id.as_str(),
        proxy_provider = policy.config.provider_type.as_str(),
        request_url = solver::sanitized_url_for_log(&request.url).as_str(),
        "challenge solver request started"
    );

    // The solve payload is `request.get` against `request.url`; the network
    // send goes to the solver, which replays it against the indexer. It passes
    // the operation's shutdown gate and counts as one indexer request.
    let solve_result =
        scryer_outbound_http::send_blocking_reqwest_request_with_cooldown_budget_until_and_dispatch_observer(
            proxy_client.post(&endpoint).timeout(solver_timeout).json(
                &solver::solver_solve_request(
                    provider,
                    &request.url,
                    policy.config.request_timeout_seconds,
                ),
            ),
            Some(Duration::ZERO),
            solver_deadline,
            || {
                if let Some(tally) = tally
                    && !tally.try_note_sent_call_blocking(CALL_SOLVER)
                {
                    return Err(scryer_outbound_http::BlockingOutboundHttpError::DispatchRejected);
                }
                Ok(())
            },
        );
    if let Some(tally) = tally {
        match &solve_result {
            Err(scryer_outbound_http::BlockingOutboundHttpError::Request(_)) => {
                tally.note_result(IndexerRequestResult::NoResponse);
            }
            Ok(_) => {}
            Err(
                scryer_outbound_http::BlockingOutboundHttpError::CooldownBudgetExceeded { .. }
                | scryer_outbound_http::BlockingOutboundHttpError::DeadlineExceeded
                | scryer_outbound_http::BlockingOutboundHttpError::DispatchRejected,
            ) => {}
        }
    }
    let quota_error = if matches!(
        &solve_result,
        Err(scryer_outbound_http::BlockingOutboundHttpError::DispatchRejected)
    ) {
        tally.and_then(IndexerRequestTally::take_dispatch_error)
    } else {
        None
    };
    let response = solve_result.map_err(|error| match error {
        scryer_outbound_http::BlockingOutboundHttpError::Request(error) if error.is_timeout() => {
            HostHttpError::solver(
                HostHttpErrorKind::Timeout,
                solver::solver_error_message(provider, solver::SolverErrorKind::Timeout),
            )
        }
        scryer_outbound_http::BlockingOutboundHttpError::Request(_) => HostHttpError::solver(
            HostHttpErrorKind::Transport,
            solver::solver_error_message(provider, solver::SolverErrorKind::Unreachable),
        ),
        scryer_outbound_http::BlockingOutboundHttpError::CooldownBudgetExceeded { .. } => {
            HostHttpError::solver(
                HostHttpErrorKind::Transport,
                solver::solver_error_message(provider, solver::SolverErrorKind::Unavailable),
            )
        }
        scryer_outbound_http::BlockingOutboundHttpError::DeadlineExceeded => HostHttpError::solver(
            HostHttpErrorKind::Timeout,
            solver::solver_error_message(provider, solver::SolverErrorKind::Timeout),
        ),
        scryer_outbound_http::BlockingOutboundHttpError::DispatchRejected => quota_error
            .map(HostHttpError::monthly_quota)
            .unwrap_or_else(|| {
                HostHttpError::solver(
                    HostHttpErrorKind::Transport,
                    solver::solver_error_message(provider, solver::SolverErrorKind::Unavailable),
                )
            }),
    })?;

    let solver_status = response.status();
    if solver_status == StatusCode::TOO_MANY_REQUESTS || solver_status.is_server_error() {
        if let Some(tally) = tally {
            tally.note_result(IndexerRequestResult::HttpStatus(solver_status.as_u16()));
        }
        tracing::warn!(
            proxy_consumer_id = policy.consumer_id.as_str(),
            proxy_config_id = policy.config.id.as_str(),
            status = solver_status.as_u16(),
            "challenge solver service unavailable for proxy request"
        );
        return Err(HostHttpError::solver(
            HostHttpErrorKind::Transport,
            solver::solver_error_message(provider, solver::SolverErrorKind::Unavailable),
        ));
    }

    let response_body =
        read_response_body(EgressResponse::Blocking(response), max_http_response_bytes)?;
    let mut solution = solver::parse_solver_solution(&response_body).map_err(|error| {
        HostHttpError::solver(HostHttpErrorKind::Transport, error.message(provider))
    })?;

    let solution_status = solution.status.unwrap_or_else(|| solver_status.as_u16());
    // The solver reports the indexer's own status, which is a truer `result`
    // than the status of the solve call that carried it.
    if let Some(tally) = tally {
        tally.note_result(if (200..300).contains(&solution_status) {
            IndexerRequestResult::Success
        } else {
            IndexerRequestResult::HttpStatus(solution_status)
        });
    }
    let solved_final_url = solution.url.as_deref().map(solver::sanitized_url_for_log);
    let solved_body = Bytes::from(solution.response.take().unwrap_or_default());
    let headers = solver::safe_solution_response_headers(solution.headers.as_ref());
    let solved_response = |terminal_error| ProxiedHttpResponse {
        status_code: solution_status,
        captured_response: CapturedIndexerHttpResponse {
            status: solution_status,
            headers: captured_headers_from_text(&headers),
            body: solved_body.clone(),
        },
        headers: headers.clone(),
        body: solved_body.clone(),
        terminal_error,
    };
    if solution_status == StatusCode::TOO_MANY_REQUESTS.as_u16() {
        tracing::warn!(
            proxy_consumer_id = policy.consumer_id.as_str(),
            proxy_config_id = policy.config.id.as_str(),
            status = solution_status,
            "challenge solver reported target indexer rate limit"
        );
        return Ok(solved_response(Some(solver::target_rate_limit_message(
            &solution,
        ))));
    }

    if solver::solved_body_looks_rate_limited(&solved_body) {
        return Ok(solved_response(Some(solver::target_rate_limit_message(
            &solution,
        ))));
    }
    if (200..300).contains(&solution_status) && !solved_body.is_empty() {
        // Cache the clearance session so follow-up requests to this origin skip
        // the solver until the session expires or stops clearing challenges.
        solver::SolvedSessionCache::shared().store_solution(
            &solver::solved_session_scope(&policy.config),
            &request.url,
            &solution,
        );
        tracing::debug!(
            proxy_consumer_id = policy.consumer_id.as_str(),
            proxy_config_id = policy.config.id.as_str(),
            status = solution_status,
            response_bytes = solved_body.len(),
            final_url = solved_final_url.as_deref(),
            "challenge solver response used"
        );
        return Ok(ProxiedHttpResponse {
            status_code: solution_status,
            captured_response: CapturedIndexerHttpResponse {
                status: solution_status,
                headers: captured_headers_from_text(&headers),
                body: solved_body.clone(),
            },
            headers,
            body: solved_body,
            terminal_error: None,
        });
    }

    let retry_headers = solver::solution_retry_headers(&solution);
    if !retry_headers.is_empty() {
        tracing::debug!(
            proxy_consumer_id = policy.consumer_id.as_str(),
            proxy_config_id = policy.config.id.as_str(),
            "retrying original request with challenge solver headers"
        );
        let retry = execute_request_with_extra_headers(
            request_client,
            request,
            original_body,
            original_timeout,
            &retry_headers,
            destination_cooldown_key,
            // The replay goes the way the first attempt went: directly, or
            // through the route the solver is reached through.
            replay_route,
            tally,
            redirects,
        )?;
        let status = retry.status();
        let headers = response_headers(&retry);
        let captured_headers = captured_response_headers(&retry);
        let body = Bytes::from(read_response_body(retry, max_http_response_bytes)?);
        if let Some(tally) = tally {
            tally.note_response(&CapturedIndexerHttpResponse {
                status: status.as_u16(),
                headers: captured_headers.clone(),
                body: body.clone(),
            });
        }
        let terminal_error = if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = solver::header_value(&headers, "retry-after").and_then(|value| {
                scryer_outbound_http::parse_retry_after(value).map(|(delay, _)| delay)
            });
            Some(solver::rate_limit_message_with_retry_after(retry_after))
        } else if !status.is_success() {
            Some(
                solver::solver_error_message(provider, solver::SolverErrorKind::MissingSolution)
                    .to_string(),
            )
        } else {
            None
        };
        if terminal_error.is_none() {
            solver::SolvedSessionCache::shared().store_solution(
                &solver::solved_session_scope(&policy.config),
                &request.url,
                &solution,
            );
        }
        return Ok(ProxiedHttpResponse {
            status_code: status.as_u16(),
            captured_response: CapturedIndexerHttpResponse {
                status: status.as_u16(),
                headers: captured_headers,
                body: body.clone(),
            },
            headers,
            body,
            terminal_error,
        });
    }

    if !(200..300).contains(&solution_status) {
        return Ok(solved_response(Some(format!(
            "{provider_name} target request returned HTTP {solution_status}."
        ))));
    }

    Ok(solved_response(Some(
        solver::solver_error_message(provider, solver::SolverErrorKind::MissingSolution)
            .to_string(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal in-process HTTP proxy built from raw tokio.
    ///
    /// It accepts the absolute-form request line a CONNECT-style HTTP proxy
    /// receives for cleartext destinations, records it, and answers itself. If
    /// the plugin host ever egressed directly instead, nothing would arrive
    /// here and the assertion on the recorded request lines would fail.
    struct RecordingHttpProxy {
        url: String,
        seen: Arc<Mutex<Vec<String>>>,
    }

    impl RecordingHttpProxy {
        async fn start(body: &'static str) -> Self {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};

            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("proxy double should bind");
            let address = listener.local_addr().expect("proxy double should be bound");
            let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let recorder = Arc::clone(&seen);
            tokio::spawn(async move {
                while let Ok((mut stream, _)) = listener.accept().await {
                    let recorder = Arc::clone(&recorder);
                    tokio::spawn(async move {
                        let mut buffer = vec![0u8; 8192];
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
                        let response = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/rss+xml\r\n\r\n{body}",
                            body.len()
                        );
                        let _ = stream.write_all(response.as_bytes()).await;
                        let _ = stream.flush().await;
                    });
                }
            });
            Self {
                url: format!("http://{address}"),
                seen,
            }
        }

        fn request_lines(&self) -> Vec<String> {
            self.seen.lock().expect("proxy recorder lock").clone()
        }
    }

    fn transport_proxy_policy(
        provider_type: scryer_domain::ProxyProviderType,
        base_url: String,
    ) -> ProxyPolicy {
        let now = chrono::Utc::now();
        ProxyPolicy {
            consumer_id: "indexer-1".into(),
            consumer_name: "Indexer".into(),
            config: scryer_domain::ProxyConfig {
                reach_through_proxy_config_id: None,
                reach_through: None,
                id: "transport-1".into(),
                name: "House VPN".into(),
                provider_type,
                protocol: None,
                username_encrypted: None,
                password_encrypted: None,
                remote_dns: false,
                base_url,
                request_timeout_seconds: 30,
                is_enabled: true,
                last_health_status: None,
                last_error_message: None,
                last_error_at: None,
                created_at: now,
                updated_at: now,
                host_key_fingerprint: None,
                host_key_pinned_at: None,
                private_key_encrypted: None,
                private_key_passphrase_encrypted: None,
                peer_public_key: None,
                preshared_key_encrypted: None,
                tunnel_public_key: None,
                tunnel_addresses: Vec::new(),
                tunnel_dns_servers: Vec::new(),
                tunnel_mtu: None,
                tunnel_keepalive_seconds: None,
            },
        }
    }

    #[tokio::test]
    async fn a_transport_proxy_carries_every_plugin_request_for_its_indexer() {
        let proxy = RecordingHttpProxy::start("<rss>through the proxy</rss>").await;
        let policy =
            transport_proxy_policy(scryer_domain::ProxyProviderType::Http, proxy.url.clone());

        let body = tokio::task::spawn_blocking(move || {
            let host = PluginHttpHost::new(
                vec!["indexer.example".to_string()],
                scryer_outbound_http::PluginEgressPolicy::default(),
                Some(policy),
                None,
                Some(64 * 1024),
            );
            host.request(
                "newznab",
                PluginHttpRequest {
                    // Deliberately a host that does not resolve: reaching it at
                    // all proves the hop went through the proxy.
                    url: "http://indexer.example/api?t=search".to_string(),
                    method: Some("GET".to_string()),
                    headers: BTreeMap::new(),
                },
                None,
                Duration::from_secs(30),
            )
        })
        .await
        .expect("blocking task should join")
        .expect("the proxied request should succeed");

        assert_eq!(body.as_ref(), b"<rss>through the proxy</rss>");
        let seen = proxy.request_lines();
        assert_eq!(
            seen.len(),
            1,
            "expected exactly one proxied request: {seen:?}"
        );
        assert!(
            seen[0].contains("http://indexer.example/api?t=search"),
            "expected an absolute-form proxied request line, got {}",
            seen[0]
        );
    }

    #[tokio::test]
    async fn direct_plugin_redirects_read_feed_and_strip_cross_origin_credentials() {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

        let origin = MockServer::start().await;
        let feed = MockServer::start().await;
        Mock::given(path("/start"))
            .respond_with(ResponseTemplate::new(302).insert_header("Location", "/middle"))
            .expect(1)
            .mount(&origin)
            .await;
        Mock::given(path("/middle"))
            .respond_with(
                ResponseTemplate::new(307)
                    .insert_header("Location", format!("{}/feed", feed.uri())),
            )
            .expect(1)
            .mount(&origin)
            .await;
        Mock::given(path("/feed"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_raw("<rss><channel/></rss>", "application/rss+xml"),
            )
            .expect(1)
            .mount(&feed)
            .await;
        let url = format!("{}/start", origin.uri());
        let stats = Arc::new(CountingIndexerStatsTracker::default());
        let result = tokio::time::timeout(
            Duration::from_mins(1),
            tokio::task::spawn_blocking({
                let stats = Arc::clone(&stats);
                move || {
                    let host = PluginHttpHost::new(
                        vec!["127.0.0.1".into()],
                        scryer_outbound_http::PluginEgressPolicy::default(),
                        None,
                        None,
                        Some(64 * 1024),
                    );
                    host.set_indexer_request_accounting(Some(IndexerRequestAccountingContext {
                        indexer_id: "redirect-fixture".into(),
                        indexer_name: "Redirect fixture".into(),
                        operation: IndexerErrorOperation::InteractiveSearch,
                        stats,
                        indexer_origin: None,
                    }));
                    let body = host.request(
                        "plex-list",
                        PluginHttpRequest {
                            url,
                            method: Some("GET".into()),
                            headers: BTreeMap::from([
                                ("Authorization".into(), "Bearer fixture".into()),
                                ("Cookie".into(), "session=fixture".into()),
                                ("X-Plex-Token".into(), "fixture-token".into()),
                                ("X-Emby-Token".into(), "fixture-emby-token".into()),
                                (
                                    "X-MediaBrowser-Token".into(),
                                    "fixture-mediabrowser-token".into(),
                                ),
                                ("X-Plugin-Request".into(), "set-by-plugin".into()),
                                ("Accept".into(), "application/rss+xml".into()),
                            ]),
                        },
                        None,
                        Duration::from_secs(30),
                    )?;
                    Ok::<_, HostHttpError>((
                        body,
                        host.status_code("plex-list")?,
                        host.headers("plex-list")?,
                    ))
                }
            }),
        )
        .await
        .expect("redirect request must finish")
        .expect("blocking request must join")
        .expect("redirected feed must be readable");
        assert_eq!(result.0.as_ref(), b"<rss><channel/></rss>");
        assert_eq!(result.1, 200);
        assert_eq!(
            result.2.unwrap().get("content-type").map(String::as_str),
            Some("application/rss+xml")
        );
        assert_eq!(stats.sent(), 3, "every dispatched hop must be counted");
        let origin_requests = origin.received_requests().await.unwrap();
        assert_eq!(origin_requests.len(), 2);
        assert!(origin_requests[1].headers.contains_key("authorization"));
        assert!(origin_requests[1].headers.contains_key("cookie"));
        assert!(origin_requests[1].headers.contains_key("x-emby-token"));
        assert!(
            origin_requests[1]
                .headers
                .contains_key("x-mediabrowser-token")
        );
        let feed_requests = feed.received_requests().await.unwrap();
        assert_eq!(feed_requests.len(), 1);
        for header in [
            "authorization",
            "cookie",
            "x-plex-token",
            "x-emby-token",
            "x-mediabrowser-token",
        ] {
            assert!(!feed_requests[0].headers.contains_key(header), "{header}");
        }
        assert_eq!(feed_requests[0].headers["accept"], "application/rss+xml");
        for request in origin_requests.iter().chain(&feed_requests) {
            let marks = request
                .headers
                .get_all(scryer_outbound_http::PLUGIN_REQUEST_MARKER_HEADER)
                .iter()
                .map(|value| value.to_str().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(
                marks,
                [scryer_outbound_http::plugin_request_marker().unwrap()],
                "every hop carries the host's mark and not the plugin's"
            );
        }
    }

    #[tokio::test]
    async fn direct_plugin_redirects_revalidate_destinations_and_bound_cycles() {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

        let forbidden = MockServer::start().await;
        let disallowed = format!("{}/private", forbidden.uri()).replace("127.0.0.1", "localhost");
        for (destination, allowed_hosts, expected_requests) in [
            (disallowed.as_str(), vec!["127.0.0.1".into()], 1),
            (
                "http://169.254.169.254/latest/meta-data/",
                vec!["127.0.0.1".into(), "169.254.169.254".into()],
                1,
            ),
            ("file:///etc/passwd", vec!["127.0.0.1".into()], 1),
            (
                "/start",
                vec!["127.0.0.1".into()],
                scryer_outbound_http::DEFAULT_TRUSTED_REDIRECT_HOPS + 1,
            ),
        ] {
            let origin = MockServer::start().await;
            Mock::given(path("/start"))
                .respond_with(ResponseTemplate::new(302).insert_header("Location", destination))
                .mount(&origin)
                .await;
            let url = format!("{}/start", origin.uri());
            let stats = Arc::new(CountingIndexerStatsTracker::default());
            let result = tokio::time::timeout(
                Duration::from_mins(1),
                tokio::task::spawn_blocking({
                    let stats = Arc::clone(&stats);
                    move || {
                        let host = PluginHttpHost::new(
                            allowed_hosts,
                            scryer_outbound_http::PluginEgressPolicy::default(),
                            None,
                            None,
                            Some(64 * 1024),
                        );
                        host.set_indexer_request_accounting(Some(
                            IndexerRequestAccountingContext {
                                indexer_id: "redirect-refusal-fixture".into(),
                                indexer_name: "Redirect refusal fixture".into(),
                                operation: IndexerErrorOperation::InteractiveSearch,
                                stats,
                                indexer_origin: None,
                            },
                        ));
                        host.request(
                            "plex-list",
                            PluginHttpRequest {
                                url,
                                method: None,
                                headers: BTreeMap::new(),
                            },
                            None,
                            Duration::from_secs(30),
                        )
                    }
                }),
            )
            .await
            .expect("redirect refusal must finish")
            .expect("blocking request must join");
            assert!(result.is_err(), "{destination}: {result:?}");
            assert_eq!(
                stats.sent(),
                u32::try_from(expected_requests).unwrap(),
                "{destination}"
            );
            assert_eq!(
                origin.received_requests().await.unwrap().len(),
                expected_requests,
                "{destination}"
            );
        }
        assert!(forbidden.received_requests().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn direct_plugin_redirects_preserve_http_method_and_body_semantics() {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

        for (status, method, expected_method, expected_body) in [
            (301, "POST", "GET", b"".as_slice()),
            (302, "POST", "GET", b"".as_slice()),
            (303, "POST", "GET", b"".as_slice()),
            (307, "POST", "POST", b"fixture".as_slice()),
            (308, "POST", "POST", b"fixture".as_slice()),
            (301, "PUT", "PUT", b"fixture".as_slice()),
            (302, "PUT", "PUT", b"fixture".as_slice()),
            (303, "PUT", "GET", b"".as_slice()),
        ] {
            let origin = MockServer::start().await;
            Mock::given(path("/start"))
                .respond_with(ResponseTemplate::new(status).insert_header("Location", "/final"))
                .expect(1)
                .mount(&origin)
                .await;
            Mock::given(path("/final"))
                .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
                .expect(1)
                .mount(&origin)
                .await;
            let url = format!("{}/start", origin.uri());
            let body = tokio::time::timeout(
                Duration::from_mins(1),
                tokio::task::spawn_blocking(move || {
                    let host = PluginHttpHost::new(
                        vec!["127.0.0.1".into()],
                        scryer_outbound_http::PluginEgressPolicy::default(),
                        None,
                        None,
                        Some(64 * 1024),
                    );
                    host.request(
                        "redirect-fixture",
                        PluginHttpRequest {
                            url,
                            method: Some(method.into()),
                            headers: BTreeMap::from([("Content-Type".into(), "text/plain".into())]),
                        },
                        Some(Bytes::from_static(b"fixture").into()),
                        Duration::from_secs(30),
                    )
                }),
            )
            .await
            .expect("redirect request must finish")
            .expect("blocking request must join")
            .expect("redirected request must succeed");
            assert_eq!(body.as_ref(), b"ok", "{status}");
            let requests = origin.received_requests().await.unwrap();
            assert_eq!(requests.len(), 2, "{status}");
            assert_eq!(requests[1].method.as_str(), expected_method, "{status}");
            assert_eq!(requests[1].body, expected_body, "{status}");
            assert_eq!(
                requests[1].headers.contains_key("content-type"),
                !expected_body.is_empty(),
                "{status}"
            );
        }
    }

    /// What [`pieced_body`] puts on the wire.
    const PIECED_BODY: &[u8] = b"{\"metainfo\":\"dG9ycmVudA==\"}";

    /// A body the HTTP client cannot rewind.
    fn pieced_body() -> Option<HttpBody> {
        use crate::http_body::BodyPiece;

        HttpBody::from_pieces(vec![
            BodyPiece::Raw(Bytes::from_static(b"{\"metainfo\":\"")),
            BodyPiece::Base64(Bytes::from_static(b"torrent")),
            BodyPiece::Raw(Bytes::from_static(b"\"}")),
        ])
    }

    /// A pieced body is sent again from its first byte when a redirect keeps
    /// it, whether the host or the operator's proxy carries the request, and
    /// the destination is checked before either.
    #[tokio::test]
    async fn redirects_resend_a_pieced_body_direct_and_proxied() {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

        for proxied in [false, true] {
            for (status, destination, expected) in [
                (307, "/final", Some(("POST", PIECED_BODY))),
                (308, "/final", Some(("POST", PIECED_BODY))),
                (303, "/final", Some(("GET", b"".as_slice()))),
                (307, "http://outside.example/final", None),
            ] {
                let case = format!("proxied={proxied} {status} {destination}");
                let server = MockServer::start().await;
                Mock::given(path("/start"))
                    .respond_with(
                        ResponseTemplate::new(status).insert_header("Location", destination),
                    )
                    .mount(&server)
                    .await;
                Mock::given(path("/final"))
                    .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
                    .mount(&server)
                    .await;
                let (policy, base) = if proxied {
                    let policy = transport_proxy_policy(
                        scryer_domain::ProxyProviderType::Http,
                        server.uri(),
                    );
                    (Some(policy), "http://client.example".to_string())
                } else {
                    (None, server.uri())
                };
                let result = tokio::task::spawn_blocking(move || {
                    let host = PluginHttpHost::new(
                        vec!["127.0.0.1".into(), "client.example".into()],
                        scryer_outbound_http::PluginEgressPolicy::default(),
                        policy,
                        None,
                        Some(64 * 1024),
                    );
                    host.request(
                        "download-client",
                        PluginHttpRequest {
                            url: format!("{base}/start"),
                            method: Some("POST".into()),
                            headers: BTreeMap::new(),
                        },
                        pieced_body(),
                        Duration::from_secs(30),
                    )
                })
                .await
                .expect("blocking request must join");
                let requests = server.received_requests().await.expect("recorded requests");
                assert_eq!(requests[0].body, PIECED_BODY, "{case}");
                assert_eq!(
                    requests[0]
                        .headers
                        .get("content-length")
                        .and_then(|value| value.to_str().ok()),
                    Some("27"),
                    "{case}"
                );
                let Some((method, body)) = expected else {
                    assert!(result.is_err(), "{case}: {result:?}");
                    assert_eq!(requests.len(), 1, "{case}");
                    continue;
                };
                assert_eq!(
                    result.expect("a followed redirect").as_ref(),
                    b"ok",
                    "{case}"
                );
                assert_eq!(requests.len(), 2, "{case}");
                assert_eq!(requests[1].method.as_str(), method, "{case}");
                assert_eq!(requests[1].body, body, "{case}");
            }
        }
    }

    /// Answers from the request head alone, says the connection ends there,
    /// and then drops what else arrives without replying again.
    async fn early_answer_server(status_line: &'static str, body: &'static str) -> String {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the fixture server");
        let address = listener.local_addr().expect("fixture address");
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let mut head = Vec::new();
                while !head.windows(4).any(|window| window == b"\r\n\r\n") {
                    match stream.read_buf(&mut head).await {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {}
                    }
                }
                let answer = format!(
                    "HTTP/1.1 {status_line}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(answer.as_bytes()).await;
                let _ = stream.shutdown().await;
                let _ = tokio::io::copy(&mut stream, &mut tokio::io::sink()).await;
            }
        });
        format!("http://{address}")
    }

    /// A server may refuse an upload from its headers. Its status and message
    /// reach the plugin, whether or not the rest of the body went out, direct
    /// and through the operator's proxy.
    #[tokio::test]
    async fn an_answer_that_precedes_the_whole_pieced_body_is_kept() {
        use crate::http_body::BodyPiece;

        for proxied in [false, true] {
            let server = early_answer_server("413 Payload Too Large", "torrent too big").await;
            let (policy, url) = if proxied {
                let policy = transport_proxy_policy(scryer_domain::ProxyProviderType::Http, server);
                (Some(policy), "http://client.example/add".to_string())
            } else {
                (None, format!("{server}/add"))
            };
            let (status, body) = tokio::task::spawn_blocking(move || {
                let host = PluginHttpHost::new(
                    vec!["127.0.0.1".into(), "client.example".into()],
                    scryer_outbound_http::PluginEgressPolicy::default(),
                    policy,
                    None,
                    Some(64 * 1024),
                );
                // More than the connection's buffers hold.
                let payload = Bytes::from(vec![7u8; 32 * 1024 * 1024]);
                let body = host.request(
                    "download-client",
                    PluginHttpRequest {
                        url,
                        method: Some("POST".into()),
                        headers: BTreeMap::new(),
                    },
                    HttpBody::from_pieces(vec![
                        BodyPiece::Raw(Bytes::from_static(b"torrent=")),
                        BodyPiece::Raw(payload),
                    ]),
                    Duration::from_secs(60),
                );
                (host.status_code("download-client"), body)
            })
            .await
            .expect("blocking request must join");
            assert_eq!(
                body.expect("the server answered").as_ref(),
                b"torrent too big",
                "proxied={proxied}"
            );
            assert_eq!(status.expect("a status"), 413, "proxied={proxied}");
        }
    }

    #[tokio::test]
    async fn direct_plugin_redirects_keep_terminal_status_and_response_size_limits() {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

        for (status, max_bytes, succeeds) in [(200, 3, false), (200, 64, true), (429, 64, true)] {
            let origin = MockServer::start().await;
            Mock::given(path("/start"))
                .respond_with(ResponseTemplate::new(302).insert_header("Location", "/final"))
                .expect(1)
                .mount(&origin)
                .await;
            Mock::given(path("/final"))
                .respond_with(
                    ResponseTemplate::new(status)
                        .set_body_string("fixture")
                        .insert_header("Retry-After", "90"),
                )
                .expect(1)
                .mount(&origin)
                .await;
            let url = format!("{}/start", origin.uri());
            let (result, last_status, headers, rate_limit) = tokio::time::timeout(
                Duration::from_mins(1),
                tokio::task::spawn_blocking(move || {
                    let host = PluginHttpHost::new(
                        vec!["127.0.0.1".into()],
                        scryer_outbound_http::PluginEgressPolicy::default(),
                        None,
                        None,
                        Some(max_bytes),
                    );
                    let result = host.request(
                        "redirect-fixture",
                        PluginHttpRequest {
                            url,
                            method: None,
                            headers: BTreeMap::new(),
                        },
                        None,
                        Duration::from_secs(30),
                    );
                    (
                        result,
                        host.status_code("redirect-fixture"),
                        host.headers("redirect-fixture"),
                        host.rate_limit_message("redirect-fixture"),
                    )
                }),
            )
            .await
            .expect("redirected response must finish")
            .expect("blocking request must join");
            assert_eq!(result.is_ok(), succeeds, "{status}/{max_bytes}: {result:?}");
            if succeeds {
                assert_eq!(result.unwrap().as_ref(), b"fixture");
                assert_eq!(last_status.unwrap(), status);
                assert_eq!(
                    headers
                        .unwrap()
                        .unwrap()
                        .get("retry-after")
                        .map(String::as_str),
                    Some("90")
                );
                assert_eq!(rate_limit.unwrap().is_some(), status == 429);
            }
        }
    }

    #[tokio::test]
    async fn direct_plugin_redirects_do_not_dispatch_after_deadline() {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

        let origin = MockServer::start().await;
        Mock::given(path("/start"))
            .respond_with(ResponseTemplate::new(302).insert_header("Location", "/final"))
            .expect(0)
            .mount(&origin)
            .await;
        let url = format!("{}/start", origin.uri());
        let result = tokio::time::timeout(
            Duration::from_mins(1),
            tokio::task::spawn_blocking(move || {
                let host = PluginHttpHost::new(
                    vec!["127.0.0.1".into()],
                    scryer_outbound_http::PluginEgressPolicy::default(),
                    None,
                    None,
                    Some(64 * 1024),
                );
                host.request(
                    "redirect-fixture",
                    PluginHttpRequest {
                        url,
                        method: None,
                        headers: BTreeMap::new(),
                    },
                    None,
                    Duration::ZERO,
                )
            }),
        )
        .await
        .expect("expired request must finish")
        .expect("blocking request must join");
        assert!(result.is_err());
        assert!(origin.received_requests().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn transport_proxy_redirects_revalidate_every_destination() {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};
        for (destination, expected_success, expected_requests) in [
            ("/final", true, 3),
            ("http://outside.example/final", false, 2),
            (
                "/middle",
                false,
                scryer_outbound_http::DEFAULT_TRUSTED_REDIRECT_HOPS,
            ),
        ] {
            let proxy = MockServer::start().await;
            Mock::given(path("/start"))
                .respond_with(ResponseTemplate::new(302).insert_header("Location", "/middle"))
                .mount(&proxy)
                .await;
            Mock::given(path("/middle"))
                .respond_with(ResponseTemplate::new(302).insert_header("Location", destination))
                .mount(&proxy)
                .await;
            Mock::given(path("/final"))
                .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
                .mount(&proxy)
                .await;
            let policy =
                transport_proxy_policy(scryer_domain::ProxyProviderType::Http, proxy.uri());
            let result = tokio::task::spawn_blocking(move || {
                let host = PluginHttpHost::new(
                    vec!["indexer.example".into()],
                    scryer_outbound_http::PluginEgressPolicy::default(),
                    Some(policy),
                    None,
                    Some(64 * 1024),
                );
                host.request(
                    "newznab",
                    PluginHttpRequest {
                        url: "http://indexer.example/start".into(),
                        method: Some("GET".into()),
                        headers: BTreeMap::new(),
                    },
                    None,
                    Duration::from_secs(30),
                )
            })
            .await
            .unwrap();
            assert_eq!(
                result.is_ok(),
                expected_success,
                "{destination}: {result:?}"
            );
            let requests = proxy.received_requests().await.unwrap();
            assert_eq!(requests.len(), expected_requests, "{destination}");
            assert!(
                requests
                    .iter()
                    .all(|request| request.url.host_str() != Some("outside.example"))
            );
        }
    }

    /// A transport proxy never reaches the solver: no solve POST, no clearance
    /// merge, and a challenge-looking response is handed to the guest as-is.
    #[tokio::test]
    async fn a_transport_proxy_never_takes_the_solver_path() {
        let proxy = RecordingHttpProxy::start("<html>Just a moment...</html>").await;
        let policy = transport_proxy_policy(
            scryer_domain::ProxyProviderType::Socks5,
            // Never dialled: the request below must fail at the SOCKS hop
            // rather than fall through to a solve POST.
            "socks5://127.0.0.1:1".to_string(),
        );
        let proxy_url = proxy.url.clone();

        let error = tokio::task::spawn_blocking(move || {
            let host = PluginHttpHost::new(
                vec!["indexer.example".to_string()],
                scryer_outbound_http::PluginEgressPolicy::default(),
                Some(policy),
                None,
                Some(64 * 1024),
            );
            host.request(
                "newznab",
                PluginHttpRequest {
                    url: "http://indexer.example/api?t=search".to_string(),
                    method: Some("GET".to_string()),
                    headers: BTreeMap::new(),
                },
                None,
                Duration::from_secs(30),
            )
        })
        .await
        .expect("blocking task should join")
        .expect_err("an unreachable SOCKS proxy must fail the request");

        assert!(
            error.starts_with("proxy House VPN unreachable:"),
            "the failure must name the proxy, got: {error}"
        );
        assert!(
            proxy.request_lines().is_empty(),
            "nothing may be sent to {proxy_url}: a transport proxy has no solve endpoint"
        );
    }

    /// An in-process HTTP proxy that plays both the origin and the solver, so
    /// every hop a routed solver makes must arrive here. It answers by shape:
    /// a solve POST gets a solution carrying a clearance cookie, a GET that
    /// presents that cookie gets the feed, and any other GET gets a challenge.
    struct ScriptedSolverRouteProxy {
        url: String,
        seen: Arc<Mutex<Vec<(String, bool)>>>,
    }

    impl ScriptedSolverRouteProxy {
        async fn start(target_url: &'static str) -> Self {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};

            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("route double should bind");
            let address = listener.local_addr().expect("route double should be bound");
            let seen: Arc<Mutex<Vec<(String, bool)>>> = Arc::new(Mutex::new(Vec::new()));
            let recorder = Arc::clone(&seen);
            tokio::spawn(async move {
                while let Ok((mut stream, _)) = listener.accept().await {
                    let recorder = Arc::clone(&recorder);
                    tokio::spawn(async move {
                        let mut buffer = vec![0u8; 8192];
                        let mut received = Vec::new();
                        let header_end = loop {
                            let Ok(read) = stream.read(&mut buffer).await else {
                                return;
                            };
                            if read == 0 {
                                return;
                            }
                            received.extend_from_slice(&buffer[..read]);
                            if let Some(at) = received
                                .array_windows::<4>()
                                .position(|window| window == b"\r\n\r\n")
                            {
                                break at + 4;
                            }
                        };
                        let head = String::from_utf8_lossy(&received[..header_end]).to_string();
                        let content_length = head
                            .lines()
                            .filter_map(|line| line.split_once(':'))
                            .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
                            .and_then(|(_, value)| value.trim().parse::<usize>().ok())
                            .unwrap_or(0);
                        // Drain the body so closing the socket never resets it.
                        while received.len() < header_end + content_length {
                            let Ok(read) = stream.read(&mut buffer).await else {
                                return;
                            };
                            if read == 0 {
                                break;
                            }
                            received.extend_from_slice(&buffer[..read]);
                        }
                        let line = head.lines().next().unwrap_or_default().to_string();
                        let has_clearance = head.lines().any(|header| {
                            header.to_ascii_lowercase().starts_with("cookie:")
                                && header.contains("cf_clearance=synthetic")
                        });
                        recorder
                            .lock()
                            .expect("route recorder lock")
                            .push((line.clone(), has_clearance));
                        let (status, content_type, body) = if line.starts_with("POST ") {
                            (
                                "200 OK",
                                "application/json",
                                serde_json::json!({
                                    "status": "ok",
                                    "solution": {
                                        "url": target_url,
                                        "status": 503,
                                        "headers": { "content-type": "text/html" },
                                        "cookies": [{ "name": "cf_clearance", "value": "synthetic" }],
                                        "userAgent": "Synthetic UA",
                                        "response": "<html>Just a moment</html>"
                                    }
                                })
                                .to_string(),
                            )
                        } else if has_clearance {
                            ("200 OK", "application/xml", "<rss>routed</rss>".to_string())
                        } else {
                            (
                                "403 Forbidden",
                                "text/html",
                                "<html><title>Just a moment...</title></html>".to_string(),
                            )
                        };
                        let response = format!(
                            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: {content_type}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                        let _ = stream.write_all(response.as_bytes()).await;
                        let _ = stream.flush().await;
                    });
                }
            });
            Self {
                url: format!("http://{address}"),
                seen,
            }
        }

        fn requests(&self) -> Vec<(String, bool)> {
            self.seen.lock().expect("route recorder lock").clone()
        }
    }

    fn routed_solver_policy(
        solver_id: &str,
        solver_base_url: String,
        route: Option<scryer_domain::ProxyConfig>,
    ) -> ProxyPolicy {
        let now = chrono::Utc::now();
        let route_id = route.as_ref().map(|route| route.id.clone());
        ProxyPolicy {
            consumer_id: "indexer-1".into(),
            consumer_name: "Indexer".into(),
            config: scryer_domain::ProxyConfig {
                reach_through_proxy_config_id: route_id.or_else(|| Some("route-gone".into())),
                reach_through: route.map(Box::new),
                id: solver_id.into(),
                name: "Routed solver".into(),
                provider_type: scryer_domain::ProxyProviderType::Byparr,
                protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
                username_encrypted: None,
                password_encrypted: None,
                remote_dns: false,
                base_url: solver_base_url,
                request_timeout_seconds: 30,
                is_enabled: true,
                last_health_status: None,
                last_error_message: None,
                last_error_at: None,
                created_at: now,
                updated_at: now,
                host_key_fingerprint: None,
                host_key_pinned_at: None,
                private_key_encrypted: None,
                private_key_passphrase_encrypted: None,
                peer_public_key: None,
                preshared_key_encrypted: None,
                tunnel_public_key: None,
                tunnel_addresses: Vec::new(),
                tunnel_dns_servers: Vec::new(),
                tunnel_mtu: None,
                tunnel_keepalive_seconds: None,
            },
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_routed_solver_sends_the_attempt_solve_replay_and_cookie_reuse_through_its_route() {
        const TARGET: &str = "http://indexer.example/api?t=search";
        let route_proxy = ScriptedSolverRouteProxy::start(TARGET).await;
        let route = transport_proxy_policy(
            scryer_domain::ProxyProviderType::Http,
            route_proxy.url.clone(),
        )
        .config;
        // Neither name resolves: reaching either at all proves the route
        // carried the hop.
        let policy = routed_solver_policy(
            "routed-solver-blocking",
            "http://solver.invalid:8191".into(),
            Some(route),
        );

        let bodies = tokio::task::spawn_blocking(move || {
            let host = PluginHttpHost::new(
                vec!["indexer.example".to_string()],
                scryer_outbound_http::PluginEgressPolicy::default(),
                Some(policy),
                None,
                Some(64 * 1024),
            );
            let request = || PluginHttpRequest {
                url: TARGET.to_string(),
                method: Some("GET".to_string()),
                headers: BTreeMap::new(),
            };
            let solved = host
                .request("newznab", request(), None, Duration::from_secs(30))
                .expect("the routed solve should succeed");
            let reused = host
                .request("newznab", request(), None, Duration::from_secs(30))
                .expect("the cached clearance should be reused through the route");
            (solved, reused)
        })
        .await
        .expect("blocking task should join");

        assert_eq!(bodies.0.as_ref(), b"<rss>routed</rss>");
        assert_eq!(bodies.1.as_ref(), b"<rss>routed</rss>");
        let seen = route_proxy.requests();
        let lines: Vec<&str> = seen.iter().map(|(line, _)| line.as_str()).collect();
        assert_eq!(seen.len(), 4, "every hop must cross the route: {seen:?}");
        assert!(lines[0].starts_with(&format!("GET {TARGET}")), "{lines:?}");
        assert!(!seen[0].1, "the first attempt carries no clearance");
        assert!(
            lines[1].starts_with("POST http://solver.invalid:8191/v1"),
            "the solve POST must dial the solver through the route: {lines:?}"
        );
        assert!(lines[2].starts_with(&format!("GET {TARGET}")), "{lines:?}");
        assert!(seen[2].1, "the replay presents the solved clearance");
        assert!(lines[3].starts_with(&format!("GET {TARGET}")), "{lines:?}");
        assert!(seen[3].1, "the next request reuses the clearance");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_solver_whose_route_is_unresolved_fails_closed_instead_of_going_direct() {
        // The solver's own endpoint is a live double: a direct fallback would
        // reach it, so silence proves the request never left.
        let solver = ScriptedSolverRouteProxy::start("http://127.0.0.1:9/api").await;
        let policy = routed_solver_policy("unresolved-route-solver", solver.url.clone(), None);
        let target = format!("{}/api", solver.url);

        tokio::task::spawn_blocking(move || {
            let host = PluginHttpHost::new(
                vec!["127.0.0.1".to_string()],
                scryer_outbound_http::PluginEgressPolicy::default(),
                Some(policy),
                None,
                Some(64 * 1024),
            );
            host.request(
                "newznab",
                PluginHttpRequest {
                    url: target,
                    method: Some("GET".to_string()),
                    headers: BTreeMap::new(),
                },
                None,
                Duration::from_secs(30),
            )
        })
        .await
        .expect("blocking task should join")
        .expect_err("an unresolved route must refuse the request");

        assert!(
            solver.requests().is_empty(),
            "nothing may leave when the route cannot be resolved"
        );
    }

    /// Was `a_tunnel_proxy_fails_closed_instead_of_egressing_directly` while
    /// there was no engine. The blocking host is the interesting caller: it
    /// runs on a plain `std::thread` with no tokio runtime, so this also pins
    /// that a tunnel can be brought up from there.
    ///
    /// The origin here is only reachable *through* the SSH double, which
    /// records every destination it forwards — so this proves the request took
    /// the tunnel rather than merely that it did not go direct.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_tunnel_proxy_carries_a_blocking_host_request_through_the_tunnel() {
        let server = scryer_tunnel::test_support::SshServerDouble::start(
            scryer_tunnel::test_support::SshServerOptions::default(),
        )
        .await;
        let origin =
            scryer_tunnel::test_support::TunnelledOrigin::start("<rss>tunnelled</rss>").await;
        let origin_authority = origin.addr().to_string();

        let mut policy = transport_proxy_policy(
            scryer_domain::ProxyProviderType::SshTunnel,
            format!("ssh://{}", server.addr()),
        );
        policy.config.id = "tunnel-blocking-host".to_string();
        policy.config.username_encrypted = Some("operator".to_string());
        policy.config.private_key_encrypted =
            Some(scryer_tunnel::test_support::CLIENT_ED25519_PEM.to_string());

        let host_for_request = origin_authority.clone();
        let response = tokio::task::spawn_blocking(move || {
            let host = PluginHttpHost::new(
                vec!["127.0.0.1".to_string()],
                scryer_outbound_http::PluginEgressPolicy::default(),
                Some(policy),
                None,
                Some(64 * 1024),
            );
            host.request(
                "newznab",
                PluginHttpRequest {
                    url: format!("http://{host_for_request}/api?t=search"),
                    method: Some("GET".to_string()),
                    headers: BTreeMap::new(),
                },
                None,
                Duration::from_secs(30),
            )
        })
        .await
        .expect("blocking task should join")
        .expect("the tunnel must carry the request");

        assert_eq!(String::from_utf8_lossy(&response), "<rss>tunnelled</rss>");
        assert_eq!(
            server.forwarded_targets(),
            vec![("127.0.0.1".to_string(), origin.addr().port())],
            "the request must have travelled through the SSH server"
        );
        assert_eq!(origin.request_lines().len(), 1);

        scryer_application::tunnel_proxy::stop_tunnel("tunnel-blocking-host");
    }

    /// The second tunnel family reaches the same blocking caller through the
    /// same seam, with no branch of its own anywhere below `proxy_egress_url`.
    /// The origin is addressed **by name**, and the only resolver that knows
    /// that name lives on the far side of the tunnel — so this proves both
    /// that the request took the tunnel and that `socks5h` really deferred
    /// resolution to it.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_wireguard_proxy_carries_a_blocking_host_request_through_the_tunnel() {
        let peer = scryer_tunnel::test_support::WireGuardTestPeer::start().await;
        let private_key = scryer_tunnel::test_support::test_client_private_key();

        let mut policy = transport_proxy_policy(
            scryer_domain::ProxyProviderType::WireGuard,
            format!("wireguard://{}", peer.endpoint()),
        );
        policy.config.id = "wireguard-blocking-host".to_string();
        policy.config.private_key_encrypted =
            Some(scryer_codec::base64::STANDARD.encode(private_key));
        policy.config.peer_public_key = Some(scryer_tunnel::public_key_of(
            &scryer_tunnel::test_support::test_peer_private_key(),
        ));
        policy.config.tunnel_addresses = vec![format!(
            "{}/32",
            scryer_tunnel::test_support::TEST_CLIENT_ADDRESS
        )];
        policy.config.tunnel_dns_servers =
            vec![scryer_tunnel::test_support::TEST_PEER_ADDRESS.to_string()];

        let url = format!(
            "http://origin.tunnel.test:{}/api?t=search",
            scryer_tunnel::test_support::TEST_PEER_HTTP_PORT
        );
        let response = tokio::task::spawn_blocking(move || {
            // The allowlist names the host the plugin asks for, which here is
            // a name only the tunnel can resolve.
            let host = PluginHttpHost::new(
                vec!["origin.tunnel.test".to_string()],
                scryer_outbound_http::PluginEgressPolicy::default(),
                Some(policy),
                None,
                Some(64 * 1024),
            );
            host.request(
                "newznab",
                PluginHttpRequest {
                    url,
                    method: Some("GET".to_string()),
                    headers: BTreeMap::new(),
                },
                None,
                Duration::from_secs(30),
            )
        })
        .await
        .expect("blocking task should join")
        .expect("the wireguard tunnel must carry the request");

        assert_eq!(String::from_utf8_lossy(&response), "through the tunnel");
        assert_eq!(peer.requests().len(), 1, "{:?}", peer.requests());
        assert!(
            peer.dns_queries()
                .contains(&"origin.tunnel.test".to_string()),
            "the name must have been resolved on the far side: {:?}",
            peer.dns_queries()
        );
        // The OS resolver cannot see that name at all, so nothing could have
        // gone direct.
        assert!(
            tokio::net::lookup_host("origin.tunnel.test:80")
                .await
                .is_err(),
            "the fixture name must be unresolvable outside the tunnel"
        );

        scryer_application::tunnel_proxy::stop_tunnel("wireguard-blocking-host");
    }

    /// The fail-closed half, kept: a tunnel that cannot be established fails
    /// the request instead of falling back to a direct connection. The origin
    /// is a real, reachable listener, so a dropped policy would show up as a
    /// success.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_unreachable_tunnel_still_fails_closed_instead_of_egressing_directly() {
        let origin = RecordingHttpProxy::start("<html>origin</html>").await;
        let origin_url = origin.url.clone();
        let host_port = origin_url
            .trim_start_matches("http://")
            .trim_end_matches('/')
            .to_string();
        let dead_ssh_port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
            let port = listener.local_addr().expect("addr").port();
            drop(listener);
            port
        };
        let mut policy = transport_proxy_policy(
            scryer_domain::ProxyProviderType::SshTunnel,
            format!("ssh://127.0.0.1:{dead_ssh_port}"),
        );
        policy.config.id = "tunnel-blocking-host-dead".to_string();
        policy.config.username_encrypted = Some("operator".to_string());
        policy.config.private_key_encrypted =
            Some(scryer_tunnel::test_support::CLIENT_ED25519_PEM.to_string());

        let host_for_request = host_port.clone();
        let error = tokio::task::spawn_blocking(move || {
            let host = PluginHttpHost::new(
                vec!["127.0.0.1".to_string()],
                scryer_outbound_http::PluginEgressPolicy::default(),
                Some(policy),
                None,
                Some(64 * 1024),
            );
            host.request(
                "newznab",
                PluginHttpRequest {
                    url: format!("http://{host_for_request}/api?t=search"),
                    method: Some("GET".to_string()),
                    headers: BTreeMap::new(),
                },
                None,
                Duration::from_secs(10),
            )
        })
        .await
        .expect("blocking task should join")
        .expect_err("an unreachable tunnel must fail the request");

        assert!(
            error.starts_with("proxy House VPN unreachable:"),
            "the failure must name the proxy, got: {error}"
        );
        assert!(
            origin.request_lines().is_empty(),
            "nothing may reach {origin_url}: a tunnel-assigned request must not egress directly"
        );

        scryer_application::tunnel_proxy::stop_tunnel("tunnel-blocking-host-dead");
    }

    /// Counts what the dashboard would show: one per request actually sent.
    #[derive(Default)]
    struct CountingIndexerStatsTracker {
        sent: std::sync::atomic::AtomicU32,
        deny_monthly_admission: bool,
    }

    impl CountingIndexerStatsTracker {
        fn sent(&self) -> u32 {
            self.sent.load(std::sync::atomic::Ordering::Relaxed)
        }
    }

    impl IndexerStatsTracker for CountingIndexerStatsTracker {
        fn record_query(&self, _indexer_id: &str, _indexer_name: &str, _success: bool) {}
        fn record_grab(&self, _indexer_id: &str, _indexer_name: &str) {}
        fn record_api_limits(
            &self,
            _indexer_id: &str,
            _api_current: Option<u32>,
            _api_max: Option<u32>,
            _grab_current: Option<u32>,
            _grab_max: Option<u32>,
        ) {
        }
        fn record_api_request_sent(&self, _indexer_id: &str, _indexer_name: &str) {
            self.sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        fn admit_monthly_request_blocking(
            &self,
            _indexer_id: &str,
            _at: chrono::DateTime<chrono::Utc>,
        ) -> scryer_application::AppResult<()> {
            if self.deny_monthly_admission {
                Err(scryer_application::AppError::validation_refused(
                    scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached,
                    "monthly request limit reached",
                ))
            } else {
                Ok(())
            }
        }
        fn all_stats(&self) -> Vec<scryer_application::IndexerQueryStats> {
            Vec::new()
        }
    }

    #[tokio::test]
    async fn blocking_plugin_dispatch_preserves_monthly_quota_refusal_and_never_sends() {
        let origin = RecordingHttpProxy::start("<html>should not be requested</html>").await;
        let stats = Arc::new(CountingIndexerStatsTracker {
            deny_monthly_admission: true,
            ..Default::default()
        });
        let origin_url = origin.url.clone();
        let worker_stats = stats.clone();
        let error = tokio::time::timeout(
            Duration::from_secs(10),
            tokio::task::spawn_blocking(move || {
                let tally = IndexerRequestTally::new(
                    "indexer-1".to_string(),
                    "Test indexer".to_string(),
                    IndexerErrorOperation::InteractiveSearch,
                    worker_stats,
                )
                .with_indexer_origin(&origin_url);
                let request = PluginHttpRequest {
                    url: format!("{origin_url}/api?t=search"),
                    method: Some("GET".to_string()),
                    headers: BTreeMap::new(),
                };
                let client = scryer_outbound_http::blocking_plugin_host_client("")
                    .map(EgressClient::Blocking)
                    .expect("plugin HTTP client should build");
                execute_single_request_with_extra_headers(
                    &client,
                    &request,
                    None,
                    None,
                    &[],
                    None,
                    None,
                    Some(&tally),
                )
                .expect_err("monthly quota admission must reject before dispatch")
            }),
        )
        .await
        .expect("blocking HTTP worker should finish")
        .expect("blocking HTTP worker should join");

        assert_eq!(error.kind, HostHttpErrorKind::QuotaRefused);
        assert_eq!(
            error
                .reason
                .and_then(scryer_application::IndexerMonthlyQuotaReason::parse),
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached)
        );
        assert_eq!(stats.sent(), 0);
        assert!(
            origin.request_lines().is_empty(),
            "a rejected blocking dispatch must not reach the indexer"
        );
    }

    #[derive(Default)]
    struct RecordingIndexerErrorRecorder {
        errors: Mutex<Vec<scryer_application::NewIndexerError>>,
    }

    impl IndexerErrorRecorder for RecordingIndexerErrorRecorder {
        fn record(
            &self,
            error: scryer_application::NewIndexerError,
        ) -> scryer_application::AppResult<()> {
            self.errors.lock().expect("recorded errors").push(error);
            Ok(())
        }
    }

    /// Stands in for the real store, whose `indexer_errors.indexer_id` foreign
    /// key rejects any id without an `indexers` row.
    #[derive(Default)]
    struct ForeignKeyRejectingRecorder {
        attempts: Mutex<Vec<String>>,
    }

    impl IndexerErrorRecorder for ForeignKeyRejectingRecorder {
        fn record(
            &self,
            error: scryer_application::NewIndexerError,
        ) -> scryer_application::AppResult<()> {
            self.attempts
                .lock()
                .expect("recorded attempts")
                .push(error.indexer_id.clone());
            Err(scryer_application::AppError::Repository(
                "FOREIGN KEY constraint failed".to_string(),
            ))
        }
    }

    fn captured_failure_response() -> CapturedIndexerHttpResponse {
        CapturedIndexerHttpResponse {
            status: 401,
            headers: Vec::new(),
            body: b"unauthorized".to_vec().into(),
        }
    }

    /// A connection test probes under a synthetic id that has no `indexers`
    /// row. Persisting history for it can only fail the foreign key, so the
    /// capture path must not attempt the write at all — the operator has to see
    /// the probe's own error, not a storage failure raised behind it.
    #[test]
    fn the_connection_test_id_is_never_persisted_as_error_history() {
        let recorder = Arc::new(ForeignKeyRejectingRecorder::default());
        let capture = IndexerErrorCaptureContext {
            indexer_id: scryer_application::CONNECTION_TEST_INDEXER_ID.to_string(),
            indexer_name: "Test Connection".to_string(),
            operation: IndexerErrorOperation::ConnectionTest,
            recorder: recorder.clone(),
            stats: Arc::new(CountingIndexerStatsTracker::default()),
        };

        PluginHttpHost::record_captured_response(&capture, captured_failure_response());
        PluginHttpHost::record_transport_failure(&capture);

        assert!(
            recorder
                .attempts
                .lock()
                .expect("recorded attempts")
                .is_empty(),
            "the synthetic connection-test id must never reach the store"
        );
    }

    /// The guard is scoped to the synthetic id: a real indexer still records.
    #[test]
    fn a_stored_indexer_id_still_records_error_history() {
        let recorder = Arc::new(RecordingIndexerErrorRecorder::default());
        let capture = IndexerErrorCaptureContext {
            indexer_id: "indexer-1".to_string(),
            indexer_name: "Test indexer".to_string(),
            operation: IndexerErrorOperation::ConnectionTest,
            recorder: recorder.clone(),
            stats: Arc::new(CountingIndexerStatsTracker::default()),
        };

        PluginHttpHost::record_captured_response(&capture, captured_failure_response());

        let errors = recorder.errors.lock().expect("recorded errors");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].indexer_id, "indexer-1");
    }

    const TEST_PLUGIN_HTTP_CA_CERT_PEM: &str = concat!(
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

    #[tokio::test(flavor = "multi_thread")]
    async fn capture_scope_records_failed_http_and_terminal_success_responses_once() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let recorder = Arc::new(RecordingIndexerErrorRecorder::default());
        let host = PluginHttpHost::new(
            vec!["127.0.0.1".to_string()],
            scryer_outbound_http::PluginEgressPolicy::default(),
            None,
            None,
            Some(64 * 1024),
        );
        let stats = Arc::new(CountingIndexerStatsTracker::default());
        let context = || IndexerErrorCaptureContext {
            indexer_id: "indexer-1".to_string(),
            indexer_name: "Test indexer".to_string(),
            operation: IndexerErrorOperation::InteractiveSearch,
            recorder: recorder.clone(),
            stats: stats.clone(),
        };

        Mock::given(method("GET"))
            .and(path("/unauthorized"))
            .respond_with(
                ResponseTemplate::new(401)
                    .insert_header("content-type", "application/octet-stream")
                    .set_body_bytes(vec![0, 255, 1, 254]),
            )
            .expect(1)
            .mount(&server)
            .await;

        host.begin_indexer_error_capture(context());
        host.request(
            "newznab",
            PluginHttpRequest {
                url: format!("{}/unauthorized", server.uri()),
                method: Some("GET".to_string()),
                headers: BTreeMap::new(),
            },
            None,
            Duration::from_secs(30),
        )
        .expect("accepted HTTP failure response");
        host.finish_indexer_error_capture(true);

        {
            let errors = recorder.errors.lock().expect("recorded errors");
            assert_eq!(
                errors.len(),
                1,
                "terminal completion must not duplicate 401"
            );
            assert_eq!(errors[0].response.as_ref().unwrap().status, 401);
            assert_eq!(
                errors[0].response.as_ref().unwrap().body,
                vec![0, 255, 1, 254]
            );
            assert_eq!(
                errors[0].classification,
                scryer_application::IndexerErrorClassification::HttpUnauthorized
            );
        }
        assert_eq!(
            stats.sent(),
            1,
            "a 401 is still a request the indexer served"
        );

        Mock::given(method("GET"))
            .and(path("/malformed"))
            .respond_with(ResponseTemplate::new(200).set_body_string("malformed plugin result"))
            .expect(1)
            .mount(&server)
            .await;

        host.begin_indexer_error_capture(context());
        host.request(
            "newznab",
            PluginHttpRequest {
                url: format!("{}/malformed", server.uri()),
                method: Some("GET".to_string()),
                headers: BTreeMap::new(),
            },
            None,
            Duration::from_secs(30),
        )
        .expect("accepted HTTP success response");
        host.finish_indexer_error_capture(true);

        assert_eq!(
            stats.sent(),
            2,
            "every request through the host counts once, whatever came back"
        );

        let errors = recorder.errors.lock().expect("recorded errors");
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[1].response.as_ref().unwrap().status, 200);
        assert_eq!(
            errors[1].response.as_ref().unwrap().body.as_ref(),
            b"malformed plugin result"
        );
        assert_eq!(
            errors[1].classification,
            scryer_application::IndexerErrorClassification::Unknown
        );
    }

    #[test]
    fn a_blocking_body_is_read_whole_in_a_buffer_of_its_own_size() {
        const LENGTH: usize = 9 * 1024 * 1024;
        let content = vec![7u8; LENGTH];
        let body = read_blocking_body(content.as_slice(), Some(LENGTH as u64), LENGTH as u64)
            .expect("the body")
            .expect("within the bound");
        assert_eq!(body, content);
        assert_eq!(body.capacity(), LENGTH);

        // A length that was not stated, or stated wrong, changes no content.
        for declared in [None, Some(3)] {
            let body = read_blocking_body(&content[..100_000], declared, 100_000)
                .expect("the body")
                .expect("within the bound");
            assert_eq!(body, content[..100_000]);
        }
        let over = read_blocking_body(&content[..100_001], None, 100_000).expect("the body");
        assert_eq!(over, None);
        let empty = read_blocking_body(&b""[..], Some(0), 0).expect("the body");
        assert_eq!(empty, Some(Vec::new()));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn non_success_response_body_reaches_the_plugin() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let host = PluginHttpHost::new(
            vec!["127.0.0.1".to_string()],
            scryer_outbound_http::PluginEgressPolicy::default(),
            None,
            None,
            Some(64 * 1024),
        );
        let error_body = br#"{"message":"Invalid Form Body","code":50035}"#;

        Mock::given(method("POST"))
            .and(path("/webhook"))
            .respond_with(
                ResponseTemplate::new(400)
                    .insert_header("content-type", "application/json")
                    .set_body_bytes(error_body.to_vec()),
            )
            .expect(1)
            .mount(&server)
            .await;

        let body = host
            .request(
                "notifier",
                PluginHttpRequest {
                    url: format!("{}/webhook", server.uri()),
                    method: Some("POST".to_string()),
                    headers: BTreeMap::new(),
                },
                Some(Bytes::from_static(b"{}").into()),
                Duration::from_secs(30),
            )
            .expect("a 400 is a response, not a host failure");

        assert_eq!(body, error_body.to_vec());
        assert_eq!(host.status_code("notifier").expect("status code"), 400);
        let headers = host
            .headers("notifier")
            .expect("headers")
            .expect("headers stored for the response");
        assert_eq!(
            headers.get("content-type").map(String::as_str),
            Some("application/json")
        );
    }

    #[test]
    fn capture_scope_records_failed_operations_without_an_http_response() {
        let recorder = Arc::new(RecordingIndexerErrorRecorder::default());
        let host = PluginHttpHost::new(
            vec![],
            scryer_outbound_http::PluginEgressPolicy::default(),
            None,
            None,
            Some(64 * 1024),
        );
        let stats = Arc::new(CountingIndexerStatsTracker::default());
        host.begin_indexer_error_capture(IndexerErrorCaptureContext {
            indexer_id: "indexer-1".to_string(),
            indexer_name: "Test indexer".to_string(),
            operation: IndexerErrorOperation::AutomaticSearch,
            recorder: recorder.clone(),
            stats: stats.clone(),
        });

        host.finish_indexer_error_capture(true);

        assert_eq!(
            stats.sent(),
            0,
            "an operation that never reached the network sent no requests"
        );

        let errors = recorder.errors.lock().expect("recorded errors");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].response, None);
        assert_eq!(
            errors[0].classification,
            scryer_application::IndexerErrorClassification::Unknown
        );
        assert_eq!(
            errors[0].message,
            "Indexer plugin command failed without an HTTP response"
        );
    }

    #[test]
    fn rate_limit_message_parses_prowlarr_newznab_429_contract() {
        let mut headers = BTreeMap::new();
        headers.insert("retry-after".to_string(), "321".to_string());
        let body = br#"<?xml version="1.0" encoding="UTF-8"?>
<error code="429" description="Indexer is disabled till 8/9/2026 4:30:00 PM due to recent failures." />"#;

        assert_eq!(
            direct_rate_limit_message(&headers, body),
            "HTTP 429: Indexer is disabled till 8/9/2026 4:30:00 PM due to recent failures.; retry after 321s"
        );
    }

    #[test]
    fn rate_limit_message_does_not_guess_non_prowlarr_xml_shapes() {
        let body = br#"<error><description>not Prowlarr's Newznab shape</description></error>"#;

        assert_eq!(
            direct_rate_limit_message(&BTreeMap::new(), body),
            "HTTP 429: rate limited"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn eleven_managed_children_isolate_one_prowlarr_429() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        for child in 0..11 {
            let template = if child == 0 {
                ResponseTemplate::new(429)
                    .insert_header("Content-Type", "application/rss+xml")
                    .insert_header("Retry-After", "60")
                    .set_body_raw(
                        r#"<?xml version="1.0" encoding="UTF-8"?>
<error code="429" description="User configurable Indexer Query Limit of 100 in last 1 hour(s) reached." />"#,
                        "application/rss+xml",
                    )
            } else {
                ResponseTemplate::new(200).set_body_string("ok")
            };
            Mock::given(method("GET"))
                .and(path(format!("/api/{child}")))
                .respond_with(template)
                .mount(&server)
                .await;
        }

        let server_uri = server.uri();
        let errored_children = tokio::task::spawn_blocking(move || {
            let mut errored_children = Vec::new();
            for child in 0..11 {
                let host = PluginHttpHost::new(
                    vec!["127.0.0.1".to_string()],
                    scryer_outbound_http::PluginEgressPolicy::default(),
                    None,
                    Some(format!("managed-indexer:parent:{child}")),
                    Some(64 * 1024),
                );
                let body = host
                    .request(
                        "newznab",
                        PluginHttpRequest {
                            url: format!("{server_uri}/api/{child}"),
                            method: Some("GET".to_string()),
                            headers: BTreeMap::new(),
                        },
                        None,
                        Duration::from_secs(30),
                    )
                    .expect("sibling child request should remain dispatchable");
                let rate_limit_message = host.rate_limit_message("newznab").unwrap();
                if rate_limit_message.is_some() {
                    errored_children.push(child);
                    assert!(String::from_utf8_lossy(&body).contains("Indexer Query Limit"));
                } else {
                    assert_eq!(body.as_ref(), b"ok");
                }
            }
            errored_children
        })
        .await
        .unwrap();

        assert_eq!(errored_children, vec![0]);
        assert_eq!(server.received_requests().await.unwrap().len(), 11);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn indexer_plugin_requests_obey_and_record_indexer_registry_cooldowns() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "90"))
            .mount(&server)
            .await;
        let destination = scryer_outbound_http::DestinationKey::from(format!(
            "indexer-registry-test:{}",
            server.address().port()
        ));

        let server_uri = server.uri();
        let key = destination.to_string();
        let (first, second) = tokio::task::spawn_blocking(move || {
            let host = PluginHttpHost::new(
                vec!["127.0.0.1".to_string()],
                scryer_outbound_http::PluginEgressPolicy::default(),
                None,
                Some(key),
                Some(64 * 1024),
            );
            let request = || PluginHttpRequest {
                url: format!("{server_uri}/api"),
                method: Some("GET".to_string()),
                headers: BTreeMap::new(),
            };
            let first = host.request("newznab", request(), None, Duration::from_secs(30));
            let second = host.request("newznab", request(), None, Duration::from_secs(30));
            (first, second)
        })
        .await
        .unwrap();

        assert!(first.is_ok(), "the 429 itself reaches the plugin");
        assert!(
            scryer_outbound_http::RateLimitRegistry::indexers()
                .active_destination_cooldown(&destination)
                .is_some(),
            "the 429 lands where the scheduler admits against"
        );
        assert!(
            scryer_outbound_http::RateLimitRegistry::new()
                .active_destination_cooldown(&destination)
                .is_none(),
            "indexer cooldowns stay out of the general registry"
        );
        second.expect_err("an indexer-registry cooldown refuses the next request");
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn request_reuses_its_worker_from_an_async_runtime() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
            .mount(&server)
            .await;

        let host = PluginHttpHost::new(
            vec!["127.0.0.1".to_string()],
            scryer_outbound_http::PluginEgressPolicy::default(),
            None,
            None,
            Some(64 * 1024),
        );
        for query in ["first", "second"] {
            let body = host
                .request(
                    "newznab",
                    PluginHttpRequest {
                        url: format!("{}/api?query={query}", server.uri()),
                        method: Some("GET".to_string()),
                        headers: BTreeMap::new(),
                    },
                    None,
                    Duration::from_secs(30),
                )
                .expect("plugin HTTP request should succeed from an async runtime");

            assert_eq!(body.as_ref(), b"ok");
        }
    }

    #[test]
    fn request_client_cache_key_reuses_an_origin_across_search_queries() {
        let first = plugin_http_request_client_key("https://indexer.example/api?t=search&q=first")
            .expect("first search URL should be valid");
        let second =
            plugin_http_request_client_key("https://indexer.example/api?t=search&q=second")
                .expect("second search URL should be valid");
        let different_port = plugin_http_request_client_key("https://indexer.example:8443/api")
            .expect("alternate origin URL should be valid");

        assert_eq!(first, second);
        assert_ne!(first, different_port);
    }

    #[test]
    fn pinned_client_cache_entries_expire_after_five_minutes() {
        assert!(pinned_client_is_fresh(Instant::now()));
        assert!(!pinned_client_is_fresh(
            Instant::now() - PINNED_REQUEST_CLIENT_TTL
        ));
    }

    #[test]
    fn worker_response_timeout_includes_dispatch_grace() {
        assert_eq!(
            worker_response_timeout(Duration::from_secs(5)),
            Duration::from_secs(5) + PLUGIN_HTTP_WORKER_RESPONSE_GRACE
        );
    }

    #[test]
    fn build_plugin_http_client_accepts_empty_trust_bundle() {
        scryer_outbound_http::blocking_plugin_host_client("")
            .expect("default trust bundle should build");
    }

    #[test]
    fn build_plugin_http_client_accepts_uploaded_certificates() {
        scryer_outbound_http::blocking_plugin_host_client(TEST_PLUGIN_HTTP_CA_CERT_PEM)
            .expect("uploaded trust bundle should build");
    }

    #[test]
    fn add_uploaded_certificates_rejects_non_certificate_pem_items() {
        let error = scryer_outbound_http::blocking_plugin_host_client(
            "-----BEGIN PRIVATE KEY-----\nZmFrZQ==\n-----END PRIVATE KEY-----\n",
        )
        .expect_err("non-certificate bundle should be rejected");

        assert!(error.contains("uploaded trusted certificate bundle"));
    }

    #[test]
    fn solved_cookies_overlay_matching_names_and_preserve_original_cookies() {
        let merged = merge_cookie_headers(
            Some("auth=secret; cf_clearance=stale; theme=dark"),
            "cf_clearance=fresh; bot_session=ready",
        );

        assert_eq!(
            merged.as_deref(),
            Some("auth=secret; cf_clearance=fresh; theme=dark; bot_session=ready")
        );
    }

    fn worker_fixture_host() -> PluginHttpHost {
        PluginHttpHost::new(
            vec!["origin.example".to_string(), "127.0.0.1".to_string()],
            scryer_outbound_http::PluginEgressPolicy::default(),
            None,
            None,
            Some(64 * 1024),
        )
    }

    fn worker_fixture_key(port: u16) -> PluginHttpRequestClientKey {
        plugin_http_request_client_key(&format!("http://origin.example:{port}/"))
            .expect("fixture URL is valid")
    }

    fn worker_count(host: &PluginHttpHost) -> usize {
        host.workers.lock().expect("worker lock").entries.len()
    }

    fn has_worker(host: &PluginHttpHost, key: &PluginHttpRequestClientKey) -> bool {
        host.workers
            .lock()
            .expect("worker lock")
            .entries
            .contains_key(key)
    }

    #[test]
    fn origin_dispatchers_stay_bounded_and_the_least_recently_used_idle_one_goes() {
        let host = worker_fixture_host();
        let max = MAX_PLUGIN_HTTP_WORKERS as u16;
        for port in 1..=max {
            drop(
                host.worker_sender(worker_fixture_key(port))
                    .expect("worker"),
            );
        }
        assert_eq!(worker_count(&host), MAX_PLUGIN_HTTP_WORKERS);

        // Port 1 is used again, so port 2 is now the least recently used.
        drop(host.worker_sender(worker_fixture_key(1)).expect("worker"));
        drop(
            host.worker_sender(worker_fixture_key(max + 1))
                .expect("worker"),
        );

        assert_eq!(worker_count(&host), MAX_PLUGIN_HTTP_WORKERS);
        assert!(has_worker(&host, &worker_fixture_key(1)));
        assert!(!has_worker(&host, &worker_fixture_key(2)));
        assert!(has_worker(&host, &worker_fixture_key(max + 1)));

        // Many more origins never grow the map past the bound.
        for port in (max + 2)..(max * 4) {
            drop(
                host.worker_sender(worker_fixture_key(port))
                    .expect("worker"),
            );
        }
        assert_eq!(worker_count(&host), MAX_PLUGIN_HTTP_WORKERS);
    }

    #[test]
    fn a_busy_origin_dispatcher_is_kept_over_idle_ones() {
        let host = worker_fixture_host();
        let max = MAX_PLUGIN_HTTP_WORKERS as u16;
        let busy = host.worker_sender(worker_fixture_key(1)).expect("worker");
        for port in 2..=max {
            drop(
                host.worker_sender(worker_fixture_key(port))
                    .expect("worker"),
            );
        }
        drop(
            host.worker_sender(worker_fixture_key(max + 1))
                .expect("worker"),
        );

        assert!(has_worker(&host, &worker_fixture_key(1)));
        assert!(!has_worker(&host, &worker_fixture_key(2)));
        drop(busy);
    }

    #[tokio::test]
    async fn an_evicted_origin_dispatcher_still_answers_its_request_in_flight() {
        use std::io::Write;
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fixture listener");
        let port = listener.local_addr().expect("listener address").port();
        let (received_tx, received_rx) = mpsc::channel::<()>();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept fixture request");
            let mut buffer = [0_u8; 4096];
            let mut seen = Vec::new();
            while !seen
                .array_windows::<4>()
                .any(|window| window == b"\r\n\r\n")
            {
                let read = stream.read(&mut buffer).expect("read fixture request");
                assert!(read > 0, "client closed before sending its request");
                seen.extend_from_slice(&buffer[..read]);
            }
            received_tx.send(()).expect("signal request received");
            release_rx.recv().expect("wait for release");
            stream
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\nserved",
                )
                .expect("write fixture response");
        });

        let host = worker_fixture_host();
        let url = format!("http://127.0.0.1:{port}/slow");
        let request_key = plugin_http_request_client_key(&url).expect("fixture URL is valid");
        let request = tokio::task::spawn_blocking({
            let host = host.clone();
            move || {
                host.request(
                    "fixture",
                    PluginHttpRequest {
                        url,
                        method: Some("GET".to_string()),
                        headers: BTreeMap::new(),
                    },
                    None,
                    Duration::from_mins(1),
                )
            }
        });

        let evicted = tokio::task::spawn_blocking({
            let host = host.clone();
            move || {
                received_rx
                    .recv_timeout(Duration::from_mins(1))
                    .expect("fixture request should arrive");
                // Every other dispatcher is busy too, so the oldest one, the
                // origin with the request in flight, is the one let go.
                let max = MAX_PLUGIN_HTTP_WORKERS as u16;
                let mut busy = Vec::new();
                for port in 1..=max {
                    busy.push(
                        host.worker_sender(worker_fixture_key(port))
                            .expect("worker"),
                    );
                }
                let evicted = !has_worker(&host, &request_key);
                assert_eq!(worker_count(&host), MAX_PLUGIN_HTTP_WORKERS);
                release_tx.send(()).expect("release fixture response");
                drop(busy);
                evicted
            }
        })
        .await
        .expect("eviction task should join");
        assert!(evicted, "the in-flight origin should have been evicted");

        let body = tokio::time::timeout(Duration::from_mins(1), request)
            .await
            .expect("request should answer")
            .expect("blocking task should join")
            .expect("the in-flight request should still succeed");
        assert_eq!(body.as_ref(), b"served");
        server.join().expect("fixture server should finish");
    }

    #[test]
    fn enforce_allowed_hosts_rejects_disallowed_hosts() {
        assert!(enforce_allowed_hosts(Some(&["[::1]".into()]), "http://[::1]:8080/").is_ok());
        let error = enforce_allowed_hosts(
            Some(&["example.com".to_string()]),
            "https://jimaku.example.test/search",
        )
        .expect_err("disallowed host should fail");

        assert_eq!(error.kind, HostHttpErrorKind::ForbiddenOrigin);
    }

    #[test]
    fn invalid_plugin_url_has_a_kind_without_parsing_its_diagnostic() {
        let error = plugin_http_request_client_key("file:///private/path").unwrap_err();
        assert_eq!(error.kind, HostHttpErrorKind::InvalidRequest);
    }

    #[test]
    fn enforce_allowed_hosts_error_omits_query_credentials() {
        let error = enforce_allowed_hosts(
            Some(&["allowed.example".to_string()]),
            "https://tracker.example.test/download?apikey=SECRETKEY&passkey=TOPSECRET",
        )
        .expect_err("disallowed host should fail");

        assert!(error.contains("is not allowed"));
        assert!(
            !error.contains('?'),
            "error must not carry a query string: {error}"
        );
        assert!(
            !error.contains("apikey"),
            "error must not leak apikey: {error}"
        );
        assert!(
            !error.contains("passkey"),
            "error must not leak passkey: {error}"
        );
        assert!(
            !error.contains("SECRETKEY"),
            "error must not leak secrets: {error}"
        );
        assert!(
            !error.contains("TOPSECRET"),
            "error must not leak secrets: {error}"
        );
    }

    #[test]
    fn plugin_request_egress_blocks_cloud_metadata() {
        let result = scryer_outbound_http::prepare_plugin_blocking_http_target(
            "http://169.254.169.254/latest/meta-data/",
            "",
            "plugin HTTP",
        );

        assert!(
            matches!(
                result,
                Err(
                    scryer_outbound_http::OutboundDestinationError::BlockedLinkLocalOrMetadata { .. }
                )
            ),
            "cloud metadata address must be rejected on the plugin HTTP host path"
        );
    }

    #[test]
    fn plugin_request_egress_allows_loopback_companion() {
        scryer_outbound_http::prepare_plugin_blocking_http_target(
            "http://127.0.0.1:9117/api",
            "",
            "plugin HTTP",
        )
        .expect("loopback companion must be allowed for self-hosted plugins");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn trawl_solver_response_is_used_for_plugin_indexer_request() {
        use wiremock::matchers::{body_json, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = "https://indexer.example/api?t=search";
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60_000
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": target_url,
                    "status": 200,
                    "headers": {},
                    "cookies": [{ "name": "cf_clearance", "value": "abc" }],
                    "userAgent": "Trawl UA",
                    "response": "<html>Trawl</html>"
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let now = chrono::Utc::now();
        let policy = ProxyPolicy {
            consumer_id: "indexer-1".into(),
            consumer_name: "Indexer".into(),
            config: scryer_domain::ProxyConfig {
                reach_through_proxy_config_id: None,
                reach_through: None,
                id: "trawl-1".into(),
                name: "Trawl".into(),
                provider_type: scryer_domain::ProxyProviderType::Trawl,
                protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
                username_encrypted: None,
                password_encrypted: None,
                remote_dns: false,
                base_url: server.uri(),
                request_timeout_seconds: 60,
                is_enabled: true,
                last_health_status: None,
                last_error_message: None,
                last_error_at: None,
                created_at: now,
                updated_at: now,
                host_key_fingerprint: None,
                host_key_pinned_at: None,
                private_key_encrypted: None,
                private_key_passphrase_encrypted: None,
                peer_public_key: None,
                preshared_key_encrypted: None,
                tunnel_public_key: None,
                tunnel_addresses: Vec::new(),
                tunnel_dns_servers: Vec::new(),
                tunnel_mtu: None,
                tunnel_keepalive_seconds: None,
            },
        };
        let request = PluginHttpRequest {
            url: target_url.into(),
            method: Some("GET".into()),
            headers: BTreeMap::new(),
        };

        let stats = Arc::new(CountingIndexerStatsTracker::default());
        let solved = tokio::task::spawn_blocking({
            let stats = Arc::clone(&stats);
            move || {
                let proxy_client =
                    scryer_outbound_http::blocking_proxy_reqwest_client("").expect("proxy client");
                let request_client = EgressClient::Blocking(
                    scryer_outbound_http::blocking_plugin_host_client("").expect("request client"),
                );
                let tally = IndexerRequestTally::new(
                    "indexer-1".to_string(),
                    "Test indexer".to_string(),
                    IndexerErrorOperation::InteractiveSearch,
                    stats,
                );
                execute_challenge_solver_request(
                    &proxy_client,
                    &request_client,
                    &policy,
                    &request,
                    ChallengeSolverRequestOptions {
                        max_http_response_bytes: Some(1024 * 1024),
                        tally: Some(&tally),
                        ..Default::default()
                    },
                )
            }
        })
        .await
        .expect("solver task should join")
        .expect("Trawl plugin solve should succeed");

        assert_eq!(solved.status_code, 200);
        assert_eq!(solved.body.as_ref(), b"<html>Trawl</html>");
        assert!(solved.headers.is_empty());
        assert_eq!(
            stats.sent(),
            1,
            "a solver POST replays the request against the indexer and charges its dashboard once"
        );
        let requests = server.received_requests().await.expect("recorded requests");
        assert_eq!(requests.len(), 1);
        assert_eq!(
            requests[0]
                .headers
                .get("user-agent")
                .and_then(|value| value.to_str().ok()),
            Some(scryer_outbound_http::PROXY_USER_AGENT)
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn byparr_non_success_solution_refetches_with_clearance_session() {
        use wiremock::matchers::{body_json, header, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = format!("{}/api", server.uri());
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": target_url,
                    "status": 503,
                    "headers": { "content-type": "text/html" },
                    "cookies": [{ "name": "cf_clearance", "value": "abc" }],
                    "userAgent": "Byparr UA",
                    "response": "<html>Just a moment</html>"
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .and(header("cookie", "cf_clearance=abc"))
            .and(header("user-agent", "Byparr UA"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-type", "application/xml")
                    .set_body_bytes(b"<rss></rss>"),
            )
            .expect(1)
            .mount(&server)
            .await;

        let now = chrono::Utc::now();
        let policy = ProxyPolicy {
            consumer_id: "indexer-1".into(),
            consumer_name: "Indexer".into(),
            config: scryer_domain::ProxyConfig {
                reach_through_proxy_config_id: None,
                reach_through: None,
                id: "byparr-1".into(),
                name: "Byparr".into(),
                provider_type: scryer_domain::ProxyProviderType::Byparr,
                protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
                username_encrypted: None,
                password_encrypted: None,
                remote_dns: false,
                base_url: server.uri(),
                request_timeout_seconds: 60,
                is_enabled: true,
                last_health_status: None,
                last_error_message: None,
                last_error_at: None,
                created_at: now,
                updated_at: now,
                host_key_fingerprint: None,
                host_key_pinned_at: None,
                private_key_encrypted: None,
                private_key_passphrase_encrypted: None,
                peer_public_key: None,
                preshared_key_encrypted: None,
                tunnel_public_key: None,
                tunnel_addresses: Vec::new(),
                tunnel_dns_servers: Vec::new(),
                tunnel_mtu: None,
                tunnel_keepalive_seconds: None,
            },
        };
        let request = PluginHttpRequest {
            url: target_url,
            method: Some("GET".into()),
            headers: BTreeMap::new(),
        };

        let stats = Arc::new(CountingIndexerStatsTracker::default());
        let solved = tokio::task::spawn_blocking({
            let stats = Arc::clone(&stats);
            move || {
                let proxy_client =
                    scryer_outbound_http::blocking_proxy_reqwest_client("").expect("proxy client");
                let body = pieced_body();
                let request_client = StreamDriver::for_body(body.as_ref())
                    .expect("stream driver")
                    .expect("a pieced body has a driver")
                    .client(scryer_outbound_http::no_redirect_reqwest_client());
                let tally = IndexerRequestTally::new(
                    "indexer-1".to_string(),
                    "Test indexer".to_string(),
                    IndexerErrorOperation::InteractiveSearch,
                    stats,
                );
                execute_challenge_solver_request(
                    &proxy_client,
                    &request_client,
                    &policy,
                    &request,
                    ChallengeSolverRequestOptions {
                        max_http_response_bytes: Some(1024 * 1024),
                        tally: Some(&tally),
                        original_body: body,
                        ..Default::default()
                    },
                )
            }
        })
        .await
        .expect("solver task should join")
        .expect("Byparr session refetch should succeed");

        assert_eq!(solved.status_code, 200);
        assert_eq!(solved.body.as_ref(), b"<rss></rss>");
        let requests = server.received_requests().await.expect("recorded requests");
        let refetch = requests.last().expect("the refetch");
        assert_eq!(refetch.method.as_str(), "GET");
        assert_eq!(refetch.body, PIECED_BODY);
        assert_eq!(
            stats.sent(),
            2,
            "the solver-relayed request and Scryer's clearance-session replay each charge the indexer"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn trawl_server_error_is_classified_as_solver_unavailable() {
        use wiremock::matchers::{body_json, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = "https://indexer.example/api?t=search";
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60_000
            })))
            .respond_with(ResponseTemplate::new(503).set_body_json(serde_json::json!({
                "status": "error",
                "message": "Browser pool initializing, retry in a few seconds",
                "solution": {
                    "url": target_url,
                    "status": 0,
                    "headers": {},
                    "response": "",
                    "cookies": [],
                    "userAgent": ""
                }
            })))
            .mount(&server)
            .await;

        let now = chrono::Utc::now();
        let policy = ProxyPolicy {
            consumer_id: "indexer-1".into(),
            consumer_name: "Indexer".into(),
            config: scryer_domain::ProxyConfig {
                reach_through_proxy_config_id: None,
                reach_through: None,
                id: "trawl-unavailable".into(),
                name: "Trawl".into(),
                provider_type: scryer_domain::ProxyProviderType::Trawl,
                protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
                username_encrypted: None,
                password_encrypted: None,
                remote_dns: false,
                base_url: server.uri(),
                request_timeout_seconds: 60,
                is_enabled: true,
                last_health_status: None,
                last_error_message: None,
                last_error_at: None,
                created_at: now,
                updated_at: now,
                host_key_fingerprint: None,
                host_key_pinned_at: None,
                private_key_encrypted: None,
                private_key_passphrase_encrypted: None,
                peer_public_key: None,
                preshared_key_encrypted: None,
                tunnel_public_key: None,
                tunnel_addresses: Vec::new(),
                tunnel_dns_servers: Vec::new(),
                tunnel_mtu: None,
                tunnel_keepalive_seconds: None,
            },
        };
        let request = PluginHttpRequest {
            url: target_url.into(),
            method: Some("GET".into()),
            headers: BTreeMap::new(),
        };

        let result = tokio::task::spawn_blocking(move || {
            let proxy_client =
                scryer_outbound_http::blocking_proxy_reqwest_client("").expect("proxy client");
            let request_client = EgressClient::Blocking(
                scryer_outbound_http::blocking_plugin_host_client("").expect("request client"),
            );
            execute_challenge_solver_request(
                &proxy_client,
                &request_client,
                &policy,
                &request,
                ChallengeSolverRequestOptions {
                    max_http_response_bytes: Some(1024 * 1024),
                    ..Default::default()
                },
            )
        })
        .await
        .expect("solver task should join");
        let error = match result {
            Ok(_) => panic!("Trawl server errors must fail as solver unavailable"),
            Err(error) => error,
        };

        assert_eq!(error.kind, HostHttpErrorKind::Transport);
        assert!(error.solver_service_failure);
        assert_eq!(error.to_string(), solver::TRAWL_UNAVAILABLE_MESSAGE);
    }
}
