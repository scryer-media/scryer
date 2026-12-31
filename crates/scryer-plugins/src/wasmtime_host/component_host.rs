//! Async host for indexer components.
//!
//! The component ABI intentionally has a single HTTP operation.  Indexer
//! plugins own fanout, pacing, quotas, and retries; this module owns only the
//! per-attempt security boundary and resource limits.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bytes::Bytes;
use scryer_application::{
    CALL_SOLVER, CapturedIndexerHttpHeader, CapturedIndexerHttpResponse, IndexerRequestResult,
    IndexerRequestTally, PluginFailureReason, challenge_solver as solver,
    classify_indexer_http_response, transport_proxy,
};
use tokio::sync::mpsc;
use wasmtime::component::{HasSelf, Linker, ResourceTable};
use wasmtime::{Engine, Store};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

use crate::http_body::HttpBody;
use crate::plugin_http_host::{
    HostHttpErrorKind, IndexerErrorCaptureContext, IndexerRequestAccountingContext, PluginHttpHost,
    ProxyPolicy, enforce_allowed_hosts, shared_plugin_http_runtime,
};
use crate::wasmtime_host::component_facts::{ComponentFacts, ContractImport};
use crate::wasmtime_host::deadline::DeadlinePolicy;
pub(crate) use crate::wasmtime_host::error::ComponentInvocationError;
use crate::wasmtime_host::error::{
    ComponentLoadError, HostInterface, HostLoadError, contract_invocation_errors,
};
use crate::wasmtime_host::family_host::{self, ComponentFamily, FamilyRuntime, LinkedComponent};
use crate::wasmtime_host::held_payload::{ComposedHead, HeldPayloadScope, HeldPayloads};
use crate::wasmtime_host::held_payload_host::{
    self, HeldAccess, HeldAnswer, HoldsPayloads, PayloadEgress,
};
use crate::wasmtime_host::module_cache::ModuleFlavor;
use crate::wasmtime_host::row_stream::{self, ComponentReply, RowInbox, RowScope, RowsRefusal};
use crate::wasmtime_host::sandbox::HostLimits;
pub(crate) use crate::wasmtime_host::sandbox::{INDEXER_MEMORY_CAP_ENV, IndexerMemoryPolicy};
use crate::wasmtime_host::wasi::WasiGenerations;

mod contract_v1_0 {
    wasmtime::component::bindgen!({
        world: "scryer:indexer/indexer-plugin@1.0.0",
        path: "wit",
    });
}

mod contract_v1_1 {
    wasmtime::component::bindgen!({
        world: "scryer:indexer/indexer-plugin@1.1.0",
        path: "wit/indexer-v1.1.0",
        // Rows that do not fit an event end the invocation.
        imports: {
            "scryer:indexer/host.emit-strategy-event": async | store | trappable,
        },
    });
}

contract_invocation_errors!(contract_v1_0, contract_v1_1);

use self::contract_v1_0::scryer::indexer::host::{
    Header, Host, HostWithStore, HttpRequest, HttpResponse, LogLevel, TransportError,
};

const MAX_COMPONENT_HTTP_PER_ACTOR: usize = 256;
const MAX_COMPONENT_HTTP_PROCESS: usize = 1024;
const MAX_COMPONENT_STATE_BYTES: usize = 1024 * 1024;
const DEFAULT_MAX_HTTP_RESPONSE_BYTES: usize = 50 * 1024 * 1024;
pub(crate) const COMPONENT_STRATEGY_EVENT_CAPACITY: usize = 16;

static ACTIVE_COMPONENT_HTTP: AtomicUsize = AtomicUsize::new(0);

/// Whether `host` is the declared host or one of its subdomains.
///
/// The match is on a label boundary (`dl.tracker.example` is inside
/// `tracker.example`; `badtracker.example` is not), so a declaration never
/// reaches a different registrable domain. It only widens a declared domain
/// name with at least two labels: an IP literal or a single-label name such as
/// `localhost` matches exactly and nothing else.
fn within_declared_domain(host: &str, declared: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let declared = declared.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || declared.is_empty() {
        return false;
    }
    if host == declared {
        return true;
    }
    if !matches!(url::Host::parse(&declared), Ok(url::Host::Domain(_))) || !declared.contains('.') {
        return false;
    }
    host.strip_suffix(declared.as_str())
        .and_then(|prefix| prefix.strip_suffix('.'))
        .is_some_and(|label| !label.is_empty())
}

/// The address a declared host names when it is an IP literal: IPv4 in any
/// form a URL accepts, or IPv6 with or without brackets.
fn declared_ip(declared: &str) -> Option<std::net::IpAddr> {
    let declared = declared.trim();
    let unbracketed = declared.strip_circumfix('[', ']').unwrap_or(declared);
    if let Ok(address) = unbracketed.parse::<std::net::Ipv6Addr>() {
        return Some(std::net::IpAddr::V6(address));
    }
    match url::Host::parse(declared.trim_end_matches('.')) {
        Ok(url::Host::Ipv4(address)) => Some(std::net::IpAddr::V4(address)),
        _ => None,
    }
}

/// Returns true only for a top-level component binary, whatever world it
/// implements. Every component-backed plugin kind classifies on this first and
/// lets its generated binding validate the concrete package/world during
/// instantiation.
pub(crate) fn is_component_binary(wasm: &[u8]) -> bool {
    let mut parser = wasmparser::Parser::new(0);
    matches!(
        parser.parse(wasm, true),
        Ok(wasmparser::Chunk::Parsed {
            payload: wasmparser::Payload::Version {
                encoding: wasmparser::Encoding::Component,
                ..
            },
            ..
        })
    )
}

pub(crate) fn validate_indexer_component(wasm: &[u8]) -> Result<(), ComponentLoadError> {
    family_host::validate::<IndexerFamily>(wasm)
}

pub(crate) fn component_strategy_event_channel()
-> (mpsc::Sender<ComponentReply>, mpsc::Receiver<ComponentReply>) {
    mpsc::channel(COMPONENT_STRATEGY_EVENT_CAPACITY)
}

#[derive(Clone)]
pub(crate) struct ComponentHost {
    inner: Arc<ComponentHostInner>,
}

struct ComponentHostInner {
    config: BTreeMap<String, String>,
    provider_profile: Option<Vec<u8>>,
    allowed_hosts: Vec<String>,
    declared_hosts: Mutex<Vec<String>>,
    endpoint_resolution: bool,
    egress_policy: scryer_outbound_http::PluginEgressPolicy,
    proxy_policy: Option<ProxyPolicy>,
    /// Set for a Prowlarr child indexer, see [`ComponentHost::keep_prowlarr_refusal`].
    destination_cooldown_key: Option<scryer_outbound_http::DestinationKey>,
    timeout: Duration,
    max_response_bytes: usize,
    /// Takes payloads only while an operation that can use them runs.
    held_payloads: HeldPayloads,
    /// Per-Store linear-memory cap (see `DEFAULT_INDEXER_MEMORY_CAP_BYTES`).
    memory_max_bytes: usize,
    clock_origin: std::time::Instant,
    operation_deadline: Mutex<std::time::Instant>,
    state: Mutex<ComponentState>,
    active: AtomicUsize,
    cancellation: Mutex<tokio_util::sync::CancellationToken>,
    indexer_request_accounting: Mutex<Option<IndexerRequestAccountingContext>>,
    indexer_error_capture: Mutex<Option<ComponentIndexerErrorCapture>>,
    strategy_events: Mutex<StrategyEventState>,
    transport_proxy_client: Mutex<Option<CachedTransportProxyClient>>,
    /// Pinned direct clients, reused while a request resolves to the same
    /// validated addresses under the same trust bundle.
    request_clients: scryer_outbound_http::PinnedPluginHttpClientCache,
}

/// A transport-proxied egress client plus what it was built from.
///
/// Invalidation rule: rebuilt when the proxy revision — `(config id,
/// updated_at)` — or the operator trust bundle changes. Health writes do not
/// bump `updated_at`, so a flapping proxy does not churn clients; an endpoint,
/// credential, `remote_dns` or reassignment edit does. (The provider's own
/// client cache already keys on the same revision, so in practice this host is
/// replaced too — the check makes the guarantee local rather than inherited.)
struct CachedTransportProxyClient {
    revision: String,
    extra_ca_bundle_pem: String,
    client: reqwest::Client,
}

#[derive(Default)]
struct ComponentState {
    values: BTreeMap<String, Vec<u8>>,
    bytes: usize,
}

struct ComponentIndexerErrorCapture {
    context: IndexerErrorCaptureContext,
    final_response: Option<CapturedIndexerHttpResponse>,
    denied_host: Option<String>,
    local_dispatch_refusal: Option<scryer_application::AppError>,
}

#[derive(Default)]
struct StrategyEventState {
    next_scope_id: u64,
    active: Option<ActiveStrategyEventSink>,
}

struct ActiveStrategyEventSink {
    scope_id: u64,
    sender: mpsc::Sender<ComponentReply>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StrategyEventSinkError {
    NoActivePlan,
    Closed,
}

struct StrategyPlanScope {
    host: ComponentHost,
    scope_id: u64,
}

impl Drop for StrategyPlanScope {
    fn drop(&mut self) {
        let Ok(mut state) = self.host.inner.strategy_events.lock() else {
            return;
        };
        if state
            .active
            .as_ref()
            .is_some_and(|active| active.scope_id == self.scope_id)
        {
            state.active = None;
        }
    }
}

/// The reason in a Prowlarr refusal body. Read lossily, so a body with an
/// invalid byte elsewhere still yields its reason; valid UTF-8 is borrowed.
fn prowlarr_refusal_in(body: &[u8]) -> Option<scryer_outbound_http::DestinationCooldownReason> {
    scryer_outbound_http::prowlarr_refusal_reason(&scryer_codec::text::utf8_lossy(body))
}

impl ComponentHost {
    #[cfg(test)]
    pub(crate) fn for_indexer(
        config: BTreeMap<String, String>,
        allowed_hosts: Vec<String>,
        proxy_policy: Option<ProxyPolicy>,
        timeout: Duration,
        max_http_response_bytes: Option<u64>,
    ) -> Result<Self, String> {
        Self::for_indexer_with_provider_profile(
            config,
            allowed_hosts,
            scryer_outbound_http::PluginEgressPolicy::default(),
            proxy_policy,
            timeout,
            max_http_response_bytes,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn for_indexer_with_provider_profile(
        config: BTreeMap<String, String>,
        allowed_hosts: Vec<String>,
        egress_policy: scryer_outbound_http::PluginEgressPolicy,
        proxy_policy: Option<ProxyPolicy>,
        timeout: Duration,
        max_http_response_bytes: Option<u64>,
        memory_max_bytes: Option<usize>,
        provider_profile: Option<Vec<u8>>,
    ) -> Result<Self, String> {
        Ok(Self {
            inner: Arc::new(ComponentHostInner {
                config,
                provider_profile,
                allowed_hosts,
                declared_hosts: Mutex::new(Vec::new()),
                endpoint_resolution: false,
                egress_policy,
                proxy_policy,
                destination_cooldown_key: None,
                timeout,
                max_response_bytes: max_http_response_bytes
                    .and_then(|value| usize::try_from(value).ok())
                    .unwrap_or(DEFAULT_MAX_HTTP_RESPONSE_BYTES),
                held_payloads: HeldPayloads::default(),
                memory_max_bytes: memory_max_bytes
                    .unwrap_or_else(|| IndexerMemoryPolicy::from_env().cap_bytes),
                clock_origin: std::time::Instant::now(),
                operation_deadline: Mutex::new(std::time::Instant::now() + timeout),
                state: Mutex::new(ComponentState::default()),
                active: AtomicUsize::new(0),
                cancellation: Mutex::new(tokio_util::sync::CancellationToken::new()),
                indexer_request_accounting: Mutex::new(None),
                indexer_error_capture: Mutex::new(None),
                strategy_events: Mutex::new(StrategyEventState::default()),
                transport_proxy_client: Mutex::new(None),
                request_clients: scryer_outbound_http::PinnedPluginHttpClientCache::default(),
            }),
        })
    }

    /// Sets the cooldown key of a host that is not shared yet; a shared host
    /// is refused rather than changed under its other users.
    pub(crate) fn with_destination_cooldown_key(
        mut self,
        key: Option<String>,
    ) -> Result<Self, String> {
        let inner = Arc::get_mut(&mut self.inner)
            .ok_or_else(|| "indexer host is already shared".to_string())?;
        inner.destination_cooldown_key = key.map(scryer_outbound_http::DestinationKey::from);
        Ok(self)
    }

    /// Prowlarr's refusal of an indexer it has disabled is kept as a cooldown
    /// with its reason, so both waits can be lifted once Prowlarr has the
    /// indexer working again. Every other answer is left to the search client.
    async fn keep_prowlarr_refusal(&self, response: &HostHttpResponse) {
        let Some(destination) = self.inner.destination_cooldown_key.as_ref() else {
            return;
        };
        if response.status != 429 {
            return;
        }
        let registry = scryer_outbound_http::RateLimitRegistry::indexers();
        let Some(reason) = prowlarr_refusal_in(&response.body) else {
            // Not Prowlarr's refusal of a disabled indexer: a limit's wait
            // carries no reason, so a lift never ends it.
            registry.annotate_destination_cooldown(destination, response.status, None);
            return;
        };
        let retry_after = response
            .headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case("retry-after"))
            .and_then(|header| scryer_outbound_http::parse_retry_after(&header.value));
        // Without a usable `Retry-After` the registry picks the wait.
        let (delay, source) = retry_after.unwrap_or((
            std::time::Duration::ZERO,
            scryer_outbound_http::RetryAfterSource::FallbackBackoff,
        ));
        registry
            .record_destination_refusal(destination, delay, source, Some(reason))
            .await;
    }

    /// A disposable resolver gets configuration but no network or writable state.
    pub(crate) fn endpoint_resolver(&self) -> Result<Self, String> {
        let mut host = Self::for_indexer_with_provider_profile(
            self.inner.config.clone(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            None,
            self.inner.timeout,
            None,
            Some(self.inner.memory_max_bytes),
            self.inner.provider_profile.clone(),
        )?;
        Arc::get_mut(&mut host.inner)
            .expect("new resolver host")
            .endpoint_resolution = true;
        Ok(host)
    }

    pub(crate) fn set_declared_hosts(&self, hosts: Vec<String>) {
        *self
            .inner
            .declared_hosts
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = hosts;
    }

    /// Whether the guest may send a request to `request_url`.
    ///
    /// Static allowlist entries match as written (exact host or glob). A host
    /// the plugin declared from its configuration also covers its subdomains,
    /// so a tracker's download or CDN host on the same domain is reachable,
    /// but never a different domain: see [`within_declared_domain`]. A
    /// declared IP literal admits exactly that address, however either side
    /// spells it.
    fn request_host_allowed(&self, request_url: &str) -> bool {
        if enforce_allowed_hosts(Some(&self.inner.allowed_hosts), request_url).is_ok() {
            return true;
        }
        let Ok(url) = url::Url::parse(request_url) else {
            return false;
        };
        let declared_hosts = self
            .inner
            .declared_hosts
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        match url.host() {
            Some(url::Host::Domain(host)) => declared_hosts
                .iter()
                .any(|declared| within_declared_domain(host, declared)),
            Some(url::Host::Ipv4(address)) => declared_hosts
                .iter()
                .any(|declared| declared_ip(declared) == Some(std::net::IpAddr::V4(address))),
            Some(url::Host::Ipv6(address)) => declared_hosts
                .iter()
                .any(|declared| declared_ip(declared) == Some(std::net::IpAddr::V6(address))),
            None => false,
        }
    }

    #[cfg(test)]
    fn allowed_hosts(&self) -> Vec<String> {
        let mut hosts = self.inner.allowed_hosts.clone();
        hosts.extend(
            self.inner
                .declared_hosts
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .iter()
                .cloned(),
        );
        hosts
    }

    /// Calls against one component actor are serialized by its adapter, so
    /// replacing this token before each operation cannot race another guest.
    /// The token lives outside the actor Store so an actor recreation preserves
    /// configuration and state but not the cancelled invocation.
    pub(crate) fn bind_cancellation(&self, token: tokio_util::sync::CancellationToken) {
        if let Ok(mut cancellation) = self.inner.cancellation.lock() {
            *cancellation = token;
        }
    }

    fn cancellation(&self) -> tokio_util::sync::CancellationToken {
        self.inner
            .cancellation
            .lock()
            .map(|token| token.clone())
            .unwrap_or_else(|poisoned| poisoned.into_inner().clone())
    }

    fn remaining_operation_timeout(&self) -> Result<Duration, HostHttpErrorKind> {
        let deadline = self
            .inner
            .operation_deadline
            .lock()
            .map(|deadline| *deadline)
            .unwrap_or_else(|poisoned| *poisoned.into_inner());
        deadline
            .checked_duration_since(Instant::now())
            .filter(|remaining| !remaining.is_zero())
            .ok_or(HostHttpErrorKind::Timeout)
    }

    fn provider_profile(&self) -> Option<Vec<u8>> {
        self.inner.provider_profile.clone()
    }

    fn begin_strategy_plan(
        &self,
        sender: mpsc::Sender<ComponentReply>,
    ) -> Result<StrategyPlanScope, StrategyPlanRefusal> {
        if sender.is_closed() {
            return Err(StrategyPlanRefusal::EventSinkClosed);
        }
        let mut state = self
            .inner
            .strategy_events
            .lock()
            .map_err(|_| StrategyPlanRefusal::EventStateUnavailable)?;
        if state.active.is_some() {
            return Err(StrategyPlanRefusal::AlreadyActive);
        }
        state.next_scope_id = state.next_scope_id.wrapping_add(1);
        let scope_id = state.next_scope_id;
        state.active = Some(ActiveStrategyEventSink { scope_id, sender });
        Ok(StrategyPlanScope {
            host: self.clone(),
            scope_id,
        })
    }

    async fn emit_strategy_event(
        &self,
        event: ComponentReply,
    ) -> Result<(), StrategyEventSinkError> {
        let sender = {
            let state = self
                .inner
                .strategy_events
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            state
                .active
                .as_ref()
                .map(|active| active.sender.clone())
                .ok_or(StrategyEventSinkError::NoActivePlan)?
        };
        if sender.is_closed() {
            return Err(StrategyEventSinkError::Closed);
        }
        let cancellation = self.cancellation();
        tokio::select! {
            _ = cancellation.cancelled() => Err(StrategyEventSinkError::Closed),
            result = sender.send(event) => result.map_err(|_| StrategyEventSinkError::Closed),
        }
    }

    fn new_store(&self, engine: &Engine, rows: RowInbox) -> Store<ComponentCtx> {
        let mut store = Store::new(
            engine,
            ComponentCtx {
                table: ResourceTable::new(),
                wasi: WasiCtxBuilder::new().build(),
                host: self.clone(),
                limits: HostLimits::with_cap(self.inner.memory_max_bytes),
                rows,
            },
        );
        store.limiter(|ctx: &mut ComponentCtx| &mut ctx.limits);
        self.begin_operation(&mut store);
        store
    }

    /// Starts a fresh operation budget immediately before entering the guest.
    /// `Store::set_epoch_deadline` is relative to the engine's current epoch,
    /// so it must be renewed for every retained actor invocation.
    pub(crate) fn begin_operation(&self, store: &mut Store<ComponentCtx>) {
        let now = Instant::now();
        let deadline = now + self.inner.timeout;
        if let Ok(mut operation_deadline) = self.inner.operation_deadline.lock() {
            *operation_deadline = deadline;
        }
        IndexerFamily::DEADLINE.begin(store, now, self.inner.timeout);
    }

    /// Let the plugin leave payloads on the host until the returned scope
    /// ends. Together they may hold what one response may.
    pub(crate) fn hold_payloads(&self) -> HeldPayloadScope {
        self.inner
            .held_payloads
            .scope(self.inner.max_response_bytes)
    }

    pub(crate) fn held_payloads(&self) -> &HeldPayloads {
        &self.inner.held_payloads
    }

    pub(crate) fn max_response_bytes(&self) -> usize {
        self.inner.max_response_bytes
    }

    /// One request whose response stays on the host, through the same path as
    /// [`Self::http`].
    pub(crate) async fn http_held(
        &self,
        head: ComposedHead,
        body: Option<HttpBody>,
        max_response_bytes: usize,
    ) -> Result<HeldAnswer, HostHttpErrorKind> {
        // The typed `http` door reports such a URL as a forbidden origin, which
        // released guests rely on. This contract has a case of its own for it.
        if url::Url::parse(&head.url).is_err() {
            return Err(HostHttpErrorKind::InvalidRequest);
        }
        let response = self
            .send(OutgoingRequest {
                method: head.method,
                url: head.url,
                headers: head
                    .headers
                    .into_iter()
                    .map(|(name, value)| Header { name, value })
                    .collect(),
                body,
                max_response_bytes: max_response_bytes.min(self.inner.max_response_bytes),
            })
            .await?;
        Ok(HeldAnswer {
            status: response.status,
            headers: response
                .headers
                .into_iter()
                .map(|header| (header.name, header.value))
                .collect(),
            body: response.body,
        })
    }

    /// The door of the typed `http` import, whose errors are fixed.
    async fn http(&self, request: HttpRequest) -> Result<HostHttpResponse, TransportError> {
        self.send(OutgoingRequest {
            method: request.method,
            url: request.url,
            headers: request.headers,
            body: (!request.body.is_empty()).then(|| Bytes::from(request.body).into()),
            max_response_bytes: self.inner.max_response_bytes,
        })
        .await
        .map_err(guest_transport_error)
    }

    async fn send(&self, request: OutgoingRequest) -> Result<HostHttpResponse, HostHttpErrorKind> {
        if self.inner.endpoint_resolution {
            return Err(HostHttpErrorKind::ForbiddenOrigin);
        }
        if self.cancellation().is_cancelled() {
            return Err(HostHttpErrorKind::Cancelled);
        }
        let per_actor = self.inner.active.fetch_add(1, Ordering::AcqRel) + 1;
        if per_actor > MAX_COMPONENT_HTTP_PER_ACTOR {
            self.inner.active.fetch_sub(1, Ordering::AcqRel);
            return Err(HostHttpErrorKind::Capacity);
        }
        let process = ACTIVE_COMPONENT_HTTP.fetch_add(1, Ordering::AcqRel) + 1;
        if process > MAX_COMPONENT_HTTP_PROCESS {
            ACTIVE_COMPONENT_HTTP.fetch_sub(1, Ordering::AcqRel);
            self.inner.active.fetch_sub(1, Ordering::AcqRel);
            return Err(HostHttpErrorKind::Capacity);
        }
        let _guard = ActiveRequestGuard {
            actor: &self.inner.active,
        };
        if !self.request_host_allowed(&request.url) {
            let mut capture = self
                .inner
                .indexer_error_capture
                .lock()
                .unwrap_or_else(|error| {
                    tracing::warn!(%error, "recovering poisoned component indexer error capture");
                    error.into_inner()
                });
            if let Some(capture) = capture.as_mut() {
                capture.denied_host = url::Url::parse(&request.url).ok().and_then(|url| {
                    url.host_str()
                        .filter(|host| host.len() <= 253)
                        .map(str::to_owned)
                });
            }
            return Err(HostHttpErrorKind::ForbiddenOrigin);
        }
        let extra_ca_bundle_pem = shared_plugin_http_runtime()
            .extra_ca_bundle_pem()
            .map_err(|_| HostHttpErrorKind::Transport)?;

        // A transport proxy carries bytes and solves nothing, so it only
        // changes which client dials. It is decided before the destination is
        // prepared: the DNS-pinning guard resolves the destination locally, and
        // under `remote_dns` that name is the proxy's to resolve and may not
        // resolve here at all. The allowed-hosts check above stays the primary
        // boundary. Response handling below is the direct path's, unchanged.
        // "Not a solver" rather than "is a transport": every non-solver kind
        // must be forced through this branch so it either egresses through its
        // proxy or fails. Falling through to the direct path below would send
        // traffic the operator proxied out of the default route.
        if let Some(policy) = self
            .inner
            .proxy_policy
            .as_ref()
            .filter(|policy| !policy.config.is_challenge_solver())
        {
            let transported = self
                .send_transport_proxied_request(policy, &request, &extra_ca_bundle_pem)
                .await?;
            self.capture_indexer_response(transported.captured_response);
            return Ok(transported.response);
        }

        // A solver reached through a proxy or tunnel sends the requests Scryer
        // makes on its behalf (reusing its clearance, replaying after a solve)
        // through that route, like the solve itself. The destination is then
        // checked the way a transport proxy's is, for the same reason.
        let solver_route = match self
            .inner
            .proxy_policy
            .as_ref()
            .filter(|policy| policy.config.is_challenge_solver())
        {
            Some(policy) => {
                transport_proxy::solver_reach_through(&policy.config).map_err(|message| {
                    solver::SolverHealthLedger::shared()
                        .record_failure(&policy.config.id, &message);
                    HostHttpErrorKind::Transport
                })?
            }
            None => None,
        };
        let (target_client, target_url) = if let Some(route) = solver_route {
            let url = scryer_outbound_http::validate_operator_http_url(
                &request.url,
                "component plugin HTTP",
            )
            .map_err(component_outbound_destination_error)?;
            (
                self.transport_proxy_client(route, &extra_ca_bundle_pem)?,
                url,
            )
        } else {
            let cancellation = self.cancellation();
            let target = tokio::select! {
                _ = cancellation.cancelled() => return Err(HostHttpErrorKind::Cancelled),
                result = scryer_outbound_http::prepare_plugin_http_target_with_extra_ca_cached(
                    &request.url,
                    &extra_ca_bundle_pem,
                    "component plugin HTTP",
                    &self.inner.egress_policy,
                    &self.inner.request_clients,
                ) => result
                    .inspect_err(|error| {
                        tracing::warn!(
                            url = %solver::sanitized_url_for_log(&request.url),
                            error = %error,
                            "component plugin HTTP destination rejected"
                        );
                    })
                    .map_err(component_outbound_destination_error)?,
            };
            (target.client().clone(), target.url().clone())
        };
        let Some(policy) = self.inner.proxy_policy.as_ref() else {
            let direct = self
                .send_direct_request(&target_client, &target_url, &request, &[])
                .await?;
            self.capture_indexer_response(direct.captured_response);
            return Ok(direct.response);
        };

        // A configured solver owns the initial target attempt. A guest GET may
        // first validate a cached clearance session; if that response is still
        // challenged, the stale session is invalidated and the same request
        // falls through to a fresh solve. A successful solve can require one
        // replay against the already-prepared origin so the guest receives raw
        // origin bytes rather than browser-rendered solver content. These
        // attempts remain one logical guest operation under the same deadline.
        let session_headers = request.method.eq_ignore_ascii_case("GET").then(|| {
            solver::SolvedSessionCache::shared()
                .session_headers(&solver::solved_session_scope(&policy.config), &request.url)
        });
        if let Some(session_headers) = session_headers.filter(|headers| !headers.is_empty()) {
            let direct = self
                .send_direct_request_via(
                    &target_client,
                    &target_url,
                    &request,
                    &session_headers,
                    solver_route,
                )
                .await?;
            if solver::looks_like_challenge_response(
                direct.response.status,
                &component_header_map(&direct.response.headers),
                &direct.response.body,
            ) {
                solver::SolvedSessionCache::shared()
                    .invalidate(&solver::solved_session_scope(&policy.config), &request.url);
            } else {
                self.capture_indexer_response(direct.captured_response);
                return Ok(direct.response);
            }
        }
        if !request.method.eq_ignore_ascii_case("GET") {
            return Err(HostHttpErrorKind::RouteUnavailable);
        }
        let solved = self
            .solve_proxy_request(
                &target_client,
                &target_url,
                &request,
                policy,
                solver_route,
                &extra_ca_bundle_pem,
            )
            .await?;
        self.capture_indexer_response(solved.captured_response);
        Ok(solved.response)
    }

    /// Egress for an indexer assigned a transport proxy.
    ///
    /// No solve step and no clearance merging: the guest's request is sent as
    /// written, through a client that dials the operator's proxy. The response
    /// is read by the same `send_direct_request` the unproxied path uses, so
    /// header lists, captured responses and the response size cap are identical.
    async fn send_transport_proxied_request(
        &self,
        policy: &ProxyPolicy,
        request: &OutgoingRequest,
        extra_ca_bundle_pem: &str,
    ) -> Result<ComponentHttpResult, HostHttpErrorKind> {
        if !policy.config.is_enabled {
            return Err(HostHttpErrorKind::RouteUnavailable);
        }
        let url =
            scryer_outbound_http::validate_operator_http_url(&request.url, "component plugin HTTP")
                .map_err(component_outbound_destination_error)?;
        let client = self.transport_proxy_client(&policy.config, extra_ca_bundle_pem)?;
        let result = self
            .send_direct_request_via(&client, &url, request, &[], Some(&policy.config))
            .await?;
        transport_proxy::record_transport_proxy_success(&policy.config);
        Ok(result)
    }

    fn transport_proxy_client(
        &self,
        config: &scryer_domain::ProxyConfig,
        extra_ca_bundle_pem: &str,
    ) -> Result<reqwest::Client, HostHttpErrorKind> {
        let revision = transport_proxy::transport_proxy_revision(config);
        let mut cached = self
            .inner
            .transport_proxy_client
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(entry) = cached.as_ref()
            && entry.revision == revision
            && entry.extra_ca_bundle_pem == extra_ca_bundle_pem
        {
            return Ok(entry.client.clone());
        }
        // Never follow redirects here: the guest sees every 3xx, exactly as on
        // the direct path, because it owns redirect handling (cookies set on a
        // hop, a definition that keeps a redirect unfollowed, method rules).
        // A redirect the guest follows is a new request through `http`, so
        // the allowed-hosts check still applies to every hop.
        let client = transport_proxy::transport_proxied_reqwest_client_with_redirect_policy(
            config,
            extra_ca_bundle_pem,
            reqwest::redirect::Policy::none(),
        )
        .map_err(|message| {
            transport_proxy::record_transport_proxy_failure(config, &message);
            HostHttpErrorKind::Transport
        })?;
        *cached = Some(CachedTransportProxyClient {
            revision,
            extra_ca_bundle_pem: extra_ca_bundle_pem.to_string(),
            client: client.clone(),
        });
        Ok(client)
    }

    async fn send_direct_request(
        &self,
        client: &reqwest::Client,
        url: &reqwest::Url,
        request: &OutgoingRequest,
        extra_headers: &[(String, String)],
    ) -> Result<ComponentHttpResult, HostHttpErrorKind> {
        self.send_direct_request_via(client, url, request, extra_headers, None)
            .await
    }

    /// `transport_proxy_config` is `Some` only when `client` dials through a
    /// transport proxy; it changes nothing about the request and only lets a
    /// connector failure be attributed to the proxy rather than the indexer.
    async fn send_direct_request_via(
        &self,
        client: &reqwest::Client,
        url: &reqwest::Url,
        request: &OutgoingRequest,
        extra_headers: &[(String, String)],
        transport_proxy_config: Option<&scryer_domain::ProxyConfig>,
    ) -> Result<ComponentHttpResult, HostHttpErrorKind> {
        let method = reqwest::Method::from_bytes(request.method.as_bytes())
            .map_err(|_| HostHttpErrorKind::InvalidRequest)?;
        let timeout = self.remaining_operation_timeout()?;
        let mut builder = client.request(method, url.clone()).timeout(timeout);
        let merged_cookie = component_merged_cookie(request, extra_headers);
        // The host marks every plugin request, on every hop, and a plugin
        // cannot set or remove the mark. A request that cannot be marked is
        // not sent.
        let marker = scryer_outbound_http::plugin_request_marker()
            .map_err(|_| HostHttpErrorKind::Transport)?;
        for header in &request.headers {
            if scryer_outbound_http::is_plugin_request_marker_header(&header.name) {
                continue;
            }
            if extra_headers
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case(&header.name))
            {
                continue;
            }
            builder = builder.header(&header.name, &header.value);
        }
        for (name, value) in extra_headers {
            if scryer_outbound_http::is_plugin_request_marker_header(name) {
                continue;
            }
            if name.eq_ignore_ascii_case("cookie") {
                if let Some(cookie) = merged_cookie.as_deref() {
                    builder = builder.header(name, cookie);
                }
            } else {
                builder = builder.header(name, value);
            }
        }
        builder = builder.header(scryer_outbound_http::PLUGIN_REQUEST_MARKER_HEADER, marker);
        match request.body.clone() {
            None => {}
            Some(HttpBody::Whole(bytes)) => builder = builder.body(bytes),
            Some(HttpBody::Pieces(pieces)) => {
                builder = builder
                    .header(reqwest::header::CONTENT_LENGTH, pieces.length())
                    .body(pieces.into_client_body());
            }
        }
        let tally = self.request_tally();
        let cancellation = self.cancellation();
        let response = tokio::select! {
            biased;
            _ = cancellation.cancelled() => {
                if let Some(tally) = tally.as_ref() {
                    tally.note_result(IndexerRequestResult::Cancelled);
                }
                return Err(HostHttpErrorKind::Cancelled);
            }
            result = async {
                let request = builder.build().map_err(component_transport_error)?;
                if let Some(tally) = tally.as_ref()
                    && !tally.try_note_sent_async(request.url().as_str()).await
                {
                    return Err(self.local_dispatch_refused(tally));
                }
                client.execute(request).await.map_err(|error| {
                    if let Some(config) = transport_proxy_config
                        && let Some(message) =
                            transport_proxy::transport_proxy_connect_failure(config, &error)
                    {
                        transport_proxy::record_transport_proxy_failure(config, &message);
                    }
                    component_transport_error(error)
                })
            } => match result {
                Ok(response) => response,
                Err(error) => {
                    if let Some(tally) = tally.as_ref() {
                        tally.note_result(IndexerRequestResult::NoResponse);
                    }
                    return Err(error);
                }
            },
        };
        let result = self
            .read_response(response, request.max_response_bytes)
            .await;
        if let Ok(result) = &result {
            self.keep_prowlarr_refusal(&result.response).await;
        }
        if let Some(tally) = tally.as_ref() {
            match &result {
                Ok(result) => tally.note_response(&result.captured_response),
                Err(_) => tally.note_result(IndexerRequestResult::NoResponse),
            }
        }
        result
    }

    async fn solve_proxy_request(
        &self,
        target_client: &reqwest::Client,
        target_url: &reqwest::Url,
        request: &OutgoingRequest,
        policy: &ProxyPolicy,
        solver_route: Option<&scryer_domain::ProxyConfig>,
        extra_ca_bundle_pem: &str,
    ) -> Result<ComponentHttpResult, HostHttpErrorKind> {
        if !policy.config.is_enabled {
            return Err(HostHttpErrorKind::RouteUnavailable);
        }
        let provider = policy.config.provider_type;
        let solver_timeout = scryer_outbound_http::effective_proxy_request_timeout(
            policy.config.request_timeout_seconds,
        )
        .min(self.remaining_operation_timeout()?);
        // The solver endpoint is operator-configured: dialled directly with
        // the trusted client, or through the route it is reached through.
        let proxy_client = match solver_route {
            Some(route) => transport_proxy::transport_proxied_reqwest_client_with_redirect_policy(
                route,
                extra_ca_bundle_pem,
                reqwest::redirect::Policy::none(),
            )
            .inspect_err(|message| {
                transport_proxy::record_transport_proxy_failure(route, message);
            }),
            None => scryer_outbound_http::proxy_reqwest_client_with_extra_ca(extra_ca_bundle_pem),
        }
        .map_err(|_| {
            solver::SolverHealthLedger::shared().record_failure(
                &policy.config.id,
                solver::solver_error_message(provider, solver::SolverErrorKind::Unreachable),
            );
            HostHttpErrorKind::Transport
        })?;
        let endpoint = solver::solver_solve_endpoint(&policy.config.base_url);
        // The solve payload is `request.get` against `request.url`, so the
        // solver fetches the indexer with the user's API key in the query
        // string. It respects the same shutdown gate and counts as one indexer
        // request, because the indexer's quota pays for the solver's replay.
        let solve_tally = self.request_tally();
        let cancellation = self.cancellation();
        let response = tokio::select! {
            biased;
            _ = cancellation.cancelled() => {
                if let Some(tally) = solve_tally.as_ref() {
                    tally.note_result(IndexerRequestResult::Cancelled);
                }
                return Err(HostHttpErrorKind::Cancelled);
            }
            result = async {
                if let Some(tally) = solve_tally.as_ref()
                    && !tally.try_note_sent_call_async(CALL_SOLVER).await
                {
                    return Err(self.local_dispatch_refused(tally));
                }
                proxy_client
                    .post(&endpoint)
                    .timeout(solver_timeout)
                    .json(&solver::solver_solve_request(
                        provider,
                        &request.url,
                        policy.config.request_timeout_seconds,
                    ))
                    .send()
                    .await
                    .map_err(component_transport_error)
            } => match result {
                    Ok(response) => response,
                    Err(error) => {
                    if let Some(tally) = solve_tally.as_ref() {
                        tally.note_result(IndexerRequestResult::NoResponse);
                    }
                    if matches!(
                        error,
                        HostHttpErrorKind::Cancelled | HostHttpErrorKind::QuotaRefused
                    ) {
                        return Err(error);
                    }
                    let kind = if matches!(error, HostHttpErrorKind::Timeout) {
                        solver::SolverErrorKind::Timeout
                    } else {
                        solver::SolverErrorKind::Unreachable
                    };
                        solver::SolverHealthLedger::shared().record_failure(
                            &policy.config.id,
                            solver::solver_error_message(provider, kind),
                        );
                        return Err(error);
                    }
                },
        };
        if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
            || response.status().is_server_error()
        {
            if let Some(tally) = solve_tally.as_ref() {
                tally.note_result(IndexerRequestResult::HttpStatus(response.status().as_u16()));
            }
            solver::SolverHealthLedger::shared().record_failure(
                &policy.config.id,
                solver::solver_error_message(provider, solver::SolverErrorKind::Unavailable),
            );
            return Err(HostHttpErrorKind::Transport);
        }
        let (_, _, _, solver_body) = self
            .read_raw_response(response, self.inner.max_response_bytes)
            .await?;
        let mut solution = match solver::parse_solver_solution(&solver_body) {
            Ok(solution) => solution,
            Err(error) => {
                let message = error.message(provider);
                if solver::is_solver_service_error_message(message) {
                    solver::SolverHealthLedger::shared().record_failure(&policy.config.id, message);
                }
                return Err(HostHttpErrorKind::Transport);
            }
        };
        solver::SolverHealthLedger::shared().record_success(&policy.config.id);

        let status = solution.status.unwrap_or(200);
        // The solver reports the indexer's own status, which is a truer
        // `result` than the status of the solve call that carried it.
        if let Some(tally) = solve_tally.as_ref() {
            tally.note_result(if (200..300).contains(&status) {
                IndexerRequestResult::Success
            } else {
                IndexerRequestResult::HttpStatus(status)
            });
        }
        let headers = solver::safe_solution_response_headers(solution.headers.as_ref());
        let body = Bytes::from(solution.response.take().unwrap_or_default());
        if body.len() > request.max_response_bytes {
            return Err(HostHttpErrorKind::ResponseTooLarge);
        }
        let retry_headers = solver::solution_retry_headers(&solution);
        if !retry_headers.is_empty() {
            let replay = self
                .send_direct_request_via(
                    target_client,
                    target_url,
                    request,
                    &retry_headers,
                    solver_route,
                )
                .await?;
            if !solver::looks_like_challenge_response(
                replay.response.status,
                &component_header_map(&replay.response.headers),
                &replay.response.body,
            ) {
                solver::SolvedSessionCache::shared().store_solution(
                    &solver::solved_session_scope(&policy.config),
                    &request.url,
                    &solution,
                );
            }
            return Ok(replay);
        }
        Ok(component_solved_response(status, headers, body))
    }

    async fn read_response(
        &self,
        response: reqwest::Response,
        max_response_bytes: usize,
    ) -> Result<ComponentHttpResult, HostHttpErrorKind> {
        let (status, headers, captured_headers, body) =
            self.read_raw_response(response, max_response_bytes).await?;
        Ok(ComponentHttpResult {
            captured_response: CapturedIndexerHttpResponse {
                status,
                headers: captured_headers,
                body: body.clone(),
            },
            response: HostHttpResponse {
                status,
                headers,
                body,
            },
        })
    }

    async fn read_raw_response(
        &self,
        response: reqwest::Response,
        max_response_bytes: usize,
    ) -> Result<(u16, Vec<Header>, Vec<CapturedIndexerHttpHeader>, Bytes), HostHttpErrorKind> {
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .filter_map(|(name, value)| {
                value.to_str().ok().map(|value| Header {
                    name: name.as_str().to_string(),
                    value: value.to_string(),
                })
            })
            .collect();
        let captured_headers = response
            .headers()
            .iter()
            .map(|(name, value)| CapturedIndexerHttpHeader {
                name: name.as_str().to_string(),
                value: value.as_bytes().to_vec(),
            })
            .collect();
        // A read stopped by the cancellation drops the connection and what
        // was read of the body.
        let cancellation = self.cancellation();
        let body = tokio::select! {
            _ = cancellation.cancelled() => return Err(HostHttpErrorKind::Cancelled),
            result = scryer_outbound_http::read_body_bounded(
                response,
                max_response_bytes,
            ) => result.map_err(component_body_error)?,
        };
        let body = Bytes::from(body);
        Ok((status, headers, captured_headers, body))
    }

    pub(crate) fn begin_indexer_error_capture(&self, context: IndexerErrorCaptureContext) {
        match self.inner.indexer_error_capture.lock() {
            Ok(mut capture) => {
                *capture = Some(ComponentIndexerErrorCapture {
                    context,
                    final_response: None,
                    denied_host: None,
                    local_dispatch_refusal: None,
                });
            }
            Err(error) => {
                tracing::warn!(error = %error, "failed to start component indexer HTTP error capture")
            }
        }
    }

    pub(crate) fn set_indexer_request_accounting(
        &self,
        context: Option<IndexerRequestAccountingContext>,
    ) {
        if let Ok(mut accounting) = self.inner.indexer_request_accounting.lock() {
            *accounting = context;
        }
    }

    pub(crate) fn finish_indexer_error_capture(&self, operation_failed: bool) {
        let capture = match self.inner.indexer_error_capture.lock() {
            Ok(mut capture) => capture.take(),
            Err(error) => {
                tracing::warn!(error = %error, "failed to finish component indexer HTTP error capture");
                None
            }
        };
        let Some(capture) = capture else {
            return;
        };
        if capture.local_dispatch_refusal.is_some() {
            return;
        }
        if let Some(host) = capture.denied_host {
            PluginHttpHost::record_host_policy_denial(&capture.context, &host);
            return;
        }
        let Some(response) = capture.final_response else {
            if operation_failed {
                PluginHttpHost::record_transport_failure(&capture.context);
            }
            return;
        };
        if operation_failed && (200..300).contains(&response.status) {
            PluginHttpHost::record_captured_response(&capture.context, response);
        }
    }

    pub(crate) fn captured_host_policy_error(&self) -> Option<scryer_application::AppError> {
        let capture = self.inner.indexer_error_capture.lock().ok()?;
        let host = capture.as_ref()?.denied_host.as_deref()?;
        Some(scryer_application::AppError::validation_refused(
            crate::error_reasons::PluginHostReason::IndexerHostForbidden,
            format!(
                "indexer_host_not_allowed: Host {host} is missing permission for this indexer instance"
            ),
        ))
    }

    /// A request that was not sent: refused by a limit, whose reason is kept
    /// for the operation, or stopped with the operation.
    fn local_dispatch_refused(&self, tally: &IndexerRequestTally) -> HostHttpErrorKind {
        let Some(error) = tally.take_dispatch_error() else {
            return HostHttpErrorKind::Cancelled;
        };
        if let Ok(mut capture) = self.inner.indexer_error_capture.lock()
            && let Some(capture) = capture.as_mut()
        {
            capture.local_dispatch_refusal.get_or_insert(error);
        }
        HostHttpErrorKind::QuotaRefused
    }

    pub(crate) fn captured_local_dispatch_refusal(&self) -> Option<scryer_application::AppError> {
        self.inner
            .indexer_error_capture
            .lock()
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "recovering poisoned component indexer error capture");
                error.into_inner()
            })
            .as_ref()?
            .local_dispatch_refusal
            .clone()
    }

    /// Prefer the immutable accounting identity over error-response capture.
    fn request_tally(&self) -> Option<IndexerRequestTally> {
        if let Some(context) = self.inner.indexer_request_accounting.lock().ok()?.as_ref() {
            return Some(context.tally());
        }
        self.inner
            .indexer_error_capture
            .lock()
            .ok()?
            .as_ref()
            .map(|capture| capture.context.tally())
    }

    /// Preserve a typed Newznab quota error across a component's generic public
    /// plugin error. The component ABI may intentionally redact its message,
    /// but the host captured the bounded response it received.
    pub(crate) fn captured_newznab_quota_error(&self) -> Option<scryer_application::AppError> {
        let capture = self.inner.indexer_error_capture.lock().ok()?;
        let response = capture.as_ref()?.final_response.as_ref()?;
        let classified = classify_indexer_http_response(response)?;
        matches!(
            classified.classification,
            scryer_application::IndexerErrorClassification::NewznabRequestLimitReached
                | scryer_application::IndexerErrorClassification::NewznabDownloadLimitReached
        )
        .then(|| scryer_application::AppError::NewznabQuotaExceeded {
            code: classified.provider_error_code.unwrap_or_default(),
            message: classified.message.to_string(),
        })
    }

    /// Keep `response` as the operation's last, sharing its body with the
    /// caller. A success is recorded only if the operation fails; a failure is
    /// recorded now.
    fn capture_indexer_response(&self, response: CapturedIndexerHttpResponse) {
        let immediate_capture = match self.inner.indexer_error_capture.lock() {
            Ok(mut capture) => {
                let Some(capture) = capture.as_mut() else {
                    return;
                };
                capture.final_response = Some(response.clone());
                (!(200..300).contains(&response.status)).then(|| capture.context.clone())
            }
            Err(error) => {
                tracing::warn!(error = %error, "failed to capture component indexer HTTP response");
                None
            }
        };
        if let Some(capture) = immediate_capture {
            PluginHttpHost::record_captured_response(&capture, response);
        }
    }

    fn state_get(&self, key: &str) -> Option<Vec<u8>> {
        self.inner
            .state
            .lock()
            .ok()
            .and_then(|state| state.values.get(key).cloned())
    }

    /// A copy of everything the component has stored, for carrying its
    /// sign-in session to another client of the same settings.
    pub(crate) fn state_snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        self.inner
            .state
            .lock()
            .map_or_default(|state| state.values.clone())
    }

    /// Start this host's state from `values`, replacing what it holds. A
    /// snapshot over the state limit is ignored.
    pub(crate) fn seed_state(&self, values: BTreeMap<String, Vec<u8>>) {
        let bytes = values
            .iter()
            .map(|(key, value)| key.len() + value.len())
            .sum::<usize>();
        if bytes > MAX_COMPONENT_STATE_BYTES {
            return;
        }
        if let Ok(mut state) = self.inner.state.lock() {
            *state = ComponentState { values, bytes };
        }
    }

    fn state_cas(
        &self,
        key: String,
        expected: Option<Vec<u8>>,
        replacement: Option<Vec<u8>>,
    ) -> bool {
        if self.inner.endpoint_resolution {
            return false;
        }
        let Ok(mut state) = self.inner.state.lock() else {
            return false;
        };
        if state.values.get(&key) != expected.as_ref() {
            return false;
        }
        let old = state
            .values
            .get(&key)
            .map_or_default(|value| key.len() + value.len());
        let new = replacement
            .as_ref()
            .map_or_default(|value| key.len() + value.len());
        let Some(total) = state
            .bytes
            .checked_sub(old)
            .and_then(|bytes| bytes.checked_add(new))
        else {
            return false;
        };
        if total > MAX_COMPONENT_STATE_BYTES {
            return false;
        }
        match replacement {
            Some(value) => {
                state.values.insert(key, value);
            }
            None => {
                state.values.remove(&key);
            }
        }
        state.bytes = total;
        true
    }

    /// Milliseconds since this host was built, the guest's monotonic clock.
    fn monotonic_now_ms(&self) -> u64 {
        self.inner
            .clock_origin
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    /// The current operation's deadline on the guest's monotonic clock.
    fn operation_deadline_monotonic_ms(&self) -> u64 {
        let deadline = self
            .inner
            .operation_deadline
            .lock()
            .map(|deadline| *deadline)
            .unwrap_or_else(|poisoned| *poisoned.into_inner());
        deadline
            .saturating_duration_since(self.inner.clock_origin)
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    /// A message the indexer's own code logs, at the guest log target. Kept
    /// quiet while resolving endpoints and once a host policy refused the
    /// operation.
    fn log_guest_message(&self, level: scryer_nab::LogLevel, message: &str) {
        if self.inner.endpoint_resolution || self.captured_host_policy_error().is_some() {
            return;
        }
        match level {
            scryer_nab::LogLevel::Trace => {
                tracing::trace!(target: "scryer_plugins::component", "{message}")
            }
            scryer_nab::LogLevel::Debug => {
                tracing::debug!(target: "scryer_plugins::component", "{message}")
            }
            scryer_nab::LogLevel::Info => {
                tracing::info!(target: "scryer_plugins::component", "{message}")
            }
            scryer_nab::LogLevel::Warn => {
                tracing::warn!(target: "scryer_plugins::component", "{message}")
            }
            scryer_nab::LogLevel::Error => {
                tracing::error!(target: "scryer_plugins::component", "{message}")
            }
        }
    }

    /// Sleep for `duration_ms`, ending early when the operation is cancelled.
    async fn guest_sleep(&self, duration_ms: u64) {
        let cancellation = self.cancellation();
        tokio::select! {
            _ = cancellation.cancelled() => (),
            _ = tokio::time::sleep(Duration::from_millis(duration_ms)) => (),
        }
    }
}

/// The capabilities a built-in indexer running natively reaches: the very
/// functions the component imports use, so policy, egress, accounting and
/// limits are the same on both backends.
impl ComponentHost {
    /// Start a native operation's time budget, as entering the guest does.
    pub(crate) fn begin_native_operation(&self) {
        if let Ok(mut operation_deadline) = self.inner.operation_deadline.lock() {
            *operation_deadline = std::time::Instant::now() + self.inner.timeout;
        }
    }

    /// One HTTP attempt through [`ComponentHost::http`]. Repeated response
    /// fields keep their last value, as the plugin runtime merges them. The
    /// body is the buffer error capture keeps.
    pub(crate) async fn native_http(
        &self,
        request: scryer_plugin_sdk::host::PluginHttpRequest,
    ) -> Result<scryer_nab::SharedHttpResponse, scryer_nab::TransportError> {
        let response = self
            .http(HttpRequest {
                method: request.method.unwrap_or_else(|| "GET".to_string()),
                url: request.url,
                headers: request
                    .headers
                    .into_iter()
                    .map(|(name, value)| Header { name, value })
                    .collect(),
                body: request.body,
            })
            .await
            .map_err(native_transport_error)?;
        Ok(scryer_nab::SharedHttpResponse {
            status: response.status,
            headers: response
                .headers
                .into_iter()
                .map(|header| (header.name, header.value))
                .collect(),
            body: response.body,
        })
    }

    pub(crate) async fn native_sleep(&self, duration_ms: u64) {
        self.guest_sleep(duration_ms).await;
    }

    pub(crate) fn native_monotonic_now_ms(&self) -> u64 {
        self.monotonic_now_ms()
    }

    pub(crate) fn native_operation_deadline_monotonic_ms(&self) -> u64 {
        self.operation_deadline_monotonic_ms()
    }

    pub(crate) fn native_config_get(&self, key: &str) -> Option<String> {
        self.inner.config.get(key).cloned()
    }

    pub(crate) fn native_state_get(&self, key: &str) -> Option<Vec<u8>> {
        self.state_get(key)
    }

    pub(crate) fn native_state_cas(
        &self,
        key: &str,
        expected: Option<&[u8]>,
        replacement: Option<&[u8]>,
    ) -> bool {
        self.state_cas(
            key.to_string(),
            expected.map(<[u8]>::to_vec),
            replacement.map(<[u8]>::to_vec),
        )
    }

    pub(crate) fn native_log(&self, level: scryer_nab::LogLevel, message: &str) {
        self.log_guest_message(level, message);
    }

    pub(crate) fn native_is_cancelled(&self) -> bool {
        self.cancellation().is_cancelled()
    }

    /// What ends the current operation, owned, so a read running away from
    /// the operation's task can stop itself: the operation's cancellation
    /// and its deadline.
    pub(crate) fn native_read_stop(&self) -> NativeReadStop {
        NativeReadStop {
            cancellation: self.cancellation(),
            deadline: self
                .inner
                .operation_deadline
                .lock()
                .map(|deadline| *deadline)
                .unwrap_or_else(|poisoned| *poisoned.into_inner()),
        }
    }
}

/// The cancellation and deadline of one operation, for a read that outlives
/// its hold on the host.
#[derive(Clone)]
pub(crate) struct NativeReadStop {
    cancellation: tokio_util::sync::CancellationToken,
    deadline: Instant,
}

impl NativeReadStop {
    /// Why the read should stop, if it should. A cancel is reported as one
    /// even when the deadline has passed too.
    pub(crate) fn reason(&self) -> Option<scryer_nab::ReadStop> {
        if self.cancellation.is_cancelled() {
            Some(scryer_nab::ReadStop::Cancelled)
        } else if Instant::now() >= self.deadline {
            Some(scryer_nab::ReadStop::DeadlinePassed)
        } else {
            None
        }
    }
}

fn native_transport_error(error: TransportError) -> scryer_nab::TransportError {
    match error {
        TransportError::InvalidRequest => scryer_nab::TransportError::InvalidRequest,
        TransportError::ForbiddenOrigin => scryer_nab::TransportError::ForbiddenOrigin,
        TransportError::Timeout => scryer_nab::TransportError::Timeout,
        TransportError::Cancelled => scryer_nab::TransportError::Cancelled,
        TransportError::ResponseTooLarge => scryer_nab::TransportError::ResponseTooLarge,
        TransportError::Capacity => scryer_nab::TransportError::Capacity,
        TransportError::Transport => scryer_nab::TransportError::Transport,
    }
}

/// One guest request on its way out. Every attempt it takes, redirect or
/// replay, sends the one body the guest handed over.
struct OutgoingRequest {
    method: String,
    url: String,
    headers: Vec<Header>,
    body: Option<HttpBody>,
    max_response_bytes: usize,
}

/// The released `transport-error` has fewer cases than the host tells apart.
fn guest_transport_error(kind: HostHttpErrorKind) -> TransportError {
    match kind {
        HostHttpErrorKind::InvalidRequest | HostHttpErrorKind::RequestTooLarge => {
            TransportError::InvalidRequest
        }
        HostHttpErrorKind::ForbiddenOrigin => TransportError::ForbiddenOrigin,
        HostHttpErrorKind::Timeout => TransportError::Timeout,
        HostHttpErrorKind::ResponseTooLarge => TransportError::ResponseTooLarge,
        HostHttpErrorKind::Cancelled | HostHttpErrorKind::QuotaRefused => TransportError::Cancelled,
        HostHttpErrorKind::Capacity => TransportError::Capacity,
        HostHttpErrorKind::RouteUnavailable
        | HostHttpErrorKind::RedirectFailed
        | HostHttpErrorKind::Transport => TransportError::Transport,
    }
}

/// One answered attempt. The body is the buffer it was read into, shared with
/// the captured response, so a caller that keeps it shared holds no copy.
#[derive(Debug)]
struct HostHttpResponse {
    status: u16,
    headers: Vec<Header>,
    body: Bytes,
}

impl From<HostHttpResponse> for HttpResponse {
    /// The component interface hands a guest an owned list: the one copy of
    /// the body, made only while error capture still holds it.
    fn from(response: HostHttpResponse) -> Self {
        Self {
            status: response.status,
            headers: response.headers,
            body: response.body.into(),
        }
    }
}

struct ComponentHttpResult {
    response: HostHttpResponse,
    captured_response: CapturedIndexerHttpResponse,
}

fn component_body_error(error: scryer_outbound_http::BoundedBodyError) -> HostHttpErrorKind {
    match error {
        scryer_outbound_http::BoundedBodyError::TooLarge { .. } => {
            HostHttpErrorKind::ResponseTooLarge
        }
        scryer_outbound_http::BoundedBodyError::Read(error) => component_transport_error(error),
    }
}

fn component_transport_error(error: reqwest::Error) -> HostHttpErrorKind {
    if error.is_timeout() {
        HostHttpErrorKind::Timeout
    } else if error.is_builder() {
        HostHttpErrorKind::InvalidRequest
    } else {
        HostHttpErrorKind::Transport
    }
}

fn component_outbound_destination_error(
    error: scryer_outbound_http::OutboundDestinationError,
) -> HostHttpErrorKind {
    use scryer_outbound_http::OutboundDestinationError;

    match error {
        OutboundDestinationError::InvalidUrl { .. }
        | OutboundDestinationError::UnsupportedScheme { .. }
        | OutboundDestinationError::MissingHost { .. } => HostHttpErrorKind::InvalidRequest,
        OutboundDestinationError::EmbeddedCredentials { .. }
        | OutboundDestinationError::ForbiddenAddress { .. }
        | OutboundDestinationError::BlockedLinkLocalOrMetadata { .. } => {
            HostHttpErrorKind::ForbiddenOrigin
        }
        OutboundDestinationError::ResolveFailed { .. }
        | OutboundDestinationError::NoResolvedAddresses { .. }
        | OutboundDestinationError::ClientBuild { .. }
        | OutboundDestinationError::TrustBundle { .. } => HostHttpErrorKind::Transport,
    }
}

fn component_header_map(headers: &[Header]) -> BTreeMap<String, String> {
    headers
        .iter()
        .map(|header| (header.name.clone(), header.value.clone()))
        .collect()
}

fn component_merged_cookie(
    request: &OutgoingRequest,
    extra_headers: &[(String, String)],
) -> Option<String> {
    let solved_cookie = extra_headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("cookie"))
        .map(|(_, value)| value.as_str());
    let original_cookie = request
        .headers
        .iter()
        .find(|header| header.name.eq_ignore_ascii_case("cookie"))
        .map(|header| header.value.as_str());
    let solved_cookie = solved_cookie?;

    let mut cookies: Vec<(String, String)> = Vec::new();
    for header in original_cookie
        .into_iter()
        .chain(std::iter::once(solved_cookie))
    {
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
            if let Some((_, existing)) = cookies.iter_mut().find(|(existing, _)| existing == &name)
            {
                *existing = value;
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

fn component_solved_response(
    status: u16,
    headers: BTreeMap<String, String>,
    body: Bytes,
) -> ComponentHttpResult {
    let headers: Vec<_> = headers
        .into_iter()
        .map(|(name, value)| Header { name, value })
        .collect();
    let captured_headers = headers
        .iter()
        .map(|header| CapturedIndexerHttpHeader {
            name: header.name.clone(),
            value: header.value.as_bytes().to_vec(),
        })
        .collect();
    ComponentHttpResult {
        captured_response: CapturedIndexerHttpResponse {
            status,
            headers: captured_headers,
            body: body.clone(),
        },
        response: HostHttpResponse {
            status,
            headers,
            body,
        },
    }
}

struct ActiveRequestGuard<'a> {
    actor: &'a AtomicUsize,
}

impl Drop for ActiveRequestGuard<'_> {
    fn drop(&mut self) {
        self.actor.fetch_sub(1, Ordering::AcqRel);
        ACTIVE_COMPONENT_HTTP.fetch_sub(1, Ordering::AcqRel);
    }
}

pub(crate) struct ComponentCtx {
    table: ResourceTable,
    wasi: WasiCtx,
    host: ComponentHost,
    limits: HostLimits,
    rows: RowInbox,
}

impl ComponentCtx {
    pub(super) const fn rows(&mut self) -> &mut RowInbox {
        &mut self.rows
    }

    /// Whether the caller of the running operation has stopped waiting for it.
    pub(super) fn search_cancelled(&self) -> bool {
        self.host.cancellation().is_cancelled()
    }
}

impl WasiView for ComponentCtx {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl HoldsPayloads for ComponentCtx {
    fn held_access(&self) -> HeldAccess {
        HeldAccess {
            payloads: self.host.inner.held_payloads.clone(),
            egress: PayloadEgress::Indexer(self.host.clone()),
        }
    }
}

impl Host for ComponentCtx {
    fn monotonic_now_ms(&mut self) -> u64 {
        self.host.monotonic_now_ms()
    }

    fn wall_now_ms(&mut self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    fn operation_deadline_monotonic_ms(&mut self) -> u64 {
        self.host.operation_deadline_monotonic_ms()
    }

    fn config_get(&mut self, key: String) -> Option<String> {
        self.host.inner.config.get(&key).cloned()
    }

    fn state_get(&mut self, key: String) -> Option<Vec<u8>> {
        self.host.state_get(&key)
    }

    fn state_cas(
        &mut self,
        key: String,
        expected: Option<Vec<u8>>,
        replacement: Option<Vec<u8>>,
    ) -> bool {
        self.host.state_cas(key, expected, replacement)
    }

    fn log(&mut self, level: LogLevel, message: String) {
        let level = match level {
            LogLevel::Trace => scryer_nab::LogLevel::Trace,
            LogLevel::Debug => scryer_nab::LogLevel::Debug,
            LogLevel::Info => scryer_nab::LogLevel::Info,
            LogLevel::Warn => scryer_nab::LogLevel::Warn,
            LogLevel::Error => scryer_nab::LogLevel::Error,
        };
        self.host.log_guest_message(level, &message);
    }
}

impl contract_v1_1::scryer::indexer::host::Host for ComponentCtx {
    fn monotonic_now_ms(&mut self) -> u64 {
        self.host.monotonic_now_ms()
    }

    fn wall_now_ms(&mut self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    fn operation_deadline_monotonic_ms(&mut self) -> u64 {
        self.host.operation_deadline_monotonic_ms()
    }

    fn config_get(&mut self, key: String) -> Option<String> {
        self.host.inner.config.get(&key).cloned()
    }

    fn provider_profile(&mut self) -> Option<Vec<u8>> {
        self.host.provider_profile()
    }

    fn state_get(&mut self, key: String) -> Option<Vec<u8>> {
        self.host.state_get(&key)
    }

    fn state_cas(
        &mut self,
        key: String,
        expected: Option<Vec<u8>>,
        replacement: Option<Vec<u8>>,
    ) -> bool {
        self.host.state_cas(key, expected, replacement)
    }

    fn log(&mut self, level: contract_v1_1::scryer::indexer::host::LogLevel, message: String) {
        use contract_v1_1::scryer::indexer::host::LogLevel as V1LogLevel;

        let level = match level {
            V1LogLevel::Trace => scryer_nab::LogLevel::Trace,
            V1LogLevel::Debug => scryer_nab::LogLevel::Debug,
            V1LogLevel::Info => scryer_nab::LogLevel::Info,
            V1LogLevel::Warn => scryer_nab::LogLevel::Warn,
            V1LogLevel::Error => scryer_nab::LogLevel::Error,
        };
        self.host.log_guest_message(level, &message);
    }
}

impl HostWithStore<ComponentCtx> for HasSelf<ComponentCtx> {
    fn http(
        accessor: &wasmtime::component::Accessor<ComponentCtx, Self>,
        request: HttpRequest,
    ) -> impl std::future::Future<Output = Result<HttpResponse, TransportError>> + Send {
        let host = accessor.with(|mut access| access.get().host.clone());
        async move { host.http(request).await.map(HttpResponse::from) }
    }

    fn sleep(
        accessor: &wasmtime::component::Accessor<ComponentCtx, Self>,
        duration_ms: u64,
    ) -> impl std::future::Future<Output = ()> + Send {
        let host = accessor.with(|mut access| access.get().host.clone());
        async move { host.guest_sleep(duration_ms).await }
    }
}

impl contract_v1_1::scryer::indexer::host::HostWithStore<ComponentCtx> for HasSelf<ComponentCtx> {
    fn http(
        accessor: &wasmtime::component::Accessor<ComponentCtx, Self>,
        request: contract_v1_1::scryer::indexer::host::HttpRequest,
    ) -> impl std::future::Future<
        Output = Result<
            contract_v1_1::scryer::indexer::host::HttpResponse,
            contract_v1_1::scryer::indexer::host::TransportError,
        >,
    > + Send {
        let host = accessor.with(|mut access| access.get().host.clone());
        async move {
            let request = HttpRequest {
                method: request.method,
                url: request.url,
                headers: request
                    .headers
                    .into_iter()
                    .map(|header| Header {
                        name: header.name,
                        value: header.value,
                    })
                    .collect(),
                body: request.body,
            };
            host.http(request)
                .await
                .map(
                    |response| contract_v1_1::scryer::indexer::host::HttpResponse {
                        status: response.status,
                        headers: response
                            .headers
                            .into_iter()
                            .map(|header| contract_v1_1::scryer::indexer::host::Header {
                                name: header.name,
                                value: header.value,
                            })
                            .collect(),
                        body: response.body.into(),
                    },
                )
                .map_err(v1_1_transport_error)
        }
    }

    fn sleep(
        accessor: &wasmtime::component::Accessor<ComponentCtx, Self>,
        duration_ms: u64,
    ) -> impl std::future::Future<Output = ()> + Send {
        let host = accessor.with(|mut access| access.get().host.clone());
        async move { host.guest_sleep(duration_ms).await }
    }

    fn emit_strategy_event(
        accessor: &wasmtime::component::Accessor<ComponentCtx, Self>,
        event: Vec<u8>,
    ) -> impl std::future::Future<
        Output = wasmtime::Result<
            Result<(), contract_v1_1::scryer::indexer::host::StrategyEventError>,
        >,
    > + Send {
        let (host, rows) = accessor.with(|mut access| {
            let ctx = access.get();
            (ctx.host.clone(), ctx.rows.claim())
        });
        async move {
            let event = ComponentReply {
                json: event,
                rows: rows?,
            };
            Ok(host
                .emit_strategy_event(event)
                .await
                .map_err(|error| match error {
                    StrategyEventSinkError::NoActivePlan => {
                        contract_v1_1::scryer::indexer::host::StrategyEventError::NoActivePlan
                    }
                    StrategyEventSinkError::Closed => {
                        contract_v1_1::scryer::indexer::host::StrategyEventError::Closed
                    }
                }))
        }
    }
}

fn v1_1_transport_error(
    error: TransportError,
) -> contract_v1_1::scryer::indexer::host::TransportError {
    use contract_v1_1::scryer::indexer::host::TransportError as V1TransportError;

    match error {
        TransportError::InvalidRequest => V1TransportError::InvalidRequest,
        TransportError::ForbiddenOrigin => V1TransportError::ForbiddenOrigin,
        TransportError::Timeout => V1TransportError::Timeout,
        TransportError::Cancelled => V1TransportError::Cancelled,
        TransportError::ResponseTooLarge => V1TransportError::ResponseTooLarge,
        TransportError::Capacity => V1TransportError::Capacity,
        TransportError::Transport => V1TransportError::Transport,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ComponentContractVersion {
    V1_0,
    /// 1.1, and 1.2, which adds an import.
    V1_1,
    /// 1.3: the exports of 1.1, and the rows of a search on a stream.
    V1_3,
}

/// Why a call into a component ended without an answer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ComponentCallError {
    /// The host refused the rows the component sent.
    Rows(RowsRefusal),
    /// The component trapped, or could not be called.
    Failed(ComponentCallFailure),
}

/// Why a component was not called, or trapped when it was.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ComponentCallFailure {
    Trapped {
        export: IndexerExport,
        /// The runtime's own words.
        cause: String,
    },
    StrategyPlan(StrategyPlanRefusal),
}

/// Why the host did not start a strategy plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StrategyPlanRefusal {
    EventSinkClosed,
    EventStateUnavailable,
    AlreadyActive,
    /// The component speaks contract 1.0, which has none.
    NotInContract,
}

/// The work exports of an indexer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum IndexerExport {
    Search,
    SearchPlan,
    Action,
}

impl std::fmt::Display for IndexerExport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Search => "search",
            Self::SearchPlan => "strategy plan",
            Self::Action => "action",
        })
    }
}

impl std::fmt::Display for StrategyPlanRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::EventSinkClosed => "indexer component strategy event sink is closed",
            Self::EventStateUnavailable => "indexer component strategy event state is unavailable",
            Self::AlreadyActive => "indexer component strategy plan is already active",
            Self::NotInContract => "indexer component contract 1.0 does not support strategy plans",
        })
    }
}

impl std::fmt::Display for ComponentCallFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Trapped { export, cause } => {
                write!(f, "indexer component {export} failed: {cause}")
            }
            Self::StrategyPlan(refusal) => refusal.fmt(f),
        }
    }
}

impl From<StrategyPlanRefusal> for ComponentCallError {
    fn from(refusal: StrategyPlanRefusal) -> Self {
        Self::Failed(ComponentCallFailure::StrategyPlan(refusal))
    }
}

impl ComponentCallError {
    fn new(export: IndexerExport, error: &wasmtime::Error) -> Self {
        RowsRefusal::of(error).map_or_else(
            || {
                Self::Failed(ComponentCallFailure::Trapped {
                    export,
                    cause: format!("{error:#}"),
                })
            },
            Self::Rows,
        )
    }

    pub(crate) const fn reason(&self) -> PluginFailureReason {
        match self {
            Self::Rows(refusal) => refusal.reason(),
            Self::Failed(_) => PluginFailureReason::HostFailure,
        }
    }
}

impl std::fmt::Display for ComponentCallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rows(refusal) => refusal.fmt(f),
            Self::Failed(failure) => failure.fmt(f),
        }
    }
}

pub(crate) struct IndexerFamily;

/// Which exports an indexer has, and whether it sends rows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct IndexerRevision {
    /// It exports the strategy plan contract 1.1 adds.
    plans_searches: bool,
    /// It imports the row stream of contract 1.3.
    streams_rows: bool,
}

pub(crate) struct IndexerBound {
    exports: IndexerExports,
    streams_rows: bool,
}

/// The export bindings. Contract 1.2 is 1.1 plus the held payload import, and
/// 1.3 is 1.2 plus the row stream, so 1.1 serves all three.
enum IndexerExports {
    V1_0(contract_v1_0::IndexerPluginPre<ComponentCtx>),
    V1_1(contract_v1_1::IndexerPluginPre<ComponentCtx>),
}

impl ComponentFamily for IndexerFamily {
    const FLAVOR: ModuleFlavor = ModuleFlavor::Indexer;
    const DEADLINE: DeadlinePolicy = DeadlinePolicy::RenewedPerOperation;

    type Ctx = ComponentCtx;
    type Revision = IndexerRevision;
    type Bound = IndexerBound;

    fn revision(facts: &ComponentFacts) -> IndexerRevision {
        IndexerRevision {
            plans_searches: facts.exports_search_plan(),
            streams_rows: facts.imports(ContractImport::IndexerResults),
        }
    }

    fn link(
        linker: &mut Linker<ComponentCtx>,
        _generations: WasiGenerations,
    ) -> Result<(), ComponentLoadError> {
        let register = |interface| {
            move |error| HostLoadError::Register {
                family: Self::FLAVOR,
                interface,
                error,
            }
        };
        contract_v1_0::IndexerPlugin::add_to_linker::<ComponentCtx, HasSelf<ComponentCtx>>(
            linker,
            |ctx| ctx,
        )
        .map_err(register(HostInterface::ContractV1_0))?;
        contract_v1_1::IndexerPlugin::add_to_linker::<ComponentCtx, HasSelf<ComponentCtx>>(
            linker,
            |ctx| ctx,
        )
        .map_err(register(HostInterface::ContractV1_1))?;
        held_payload_host::add_to_linker(linker).map_err(register(HostInterface::Payload))?;
        row_stream::add_to_linker(linker).map_err(register(HostInterface::SearchRows))?;
        Ok(())
    }

    fn bind(
        revision: IndexerRevision,
        component: &LinkedComponent<'_, ComponentCtx>,
    ) -> Result<IndexerBound, HostLoadError> {
        let exports = component.bind_either(
            revision.plans_searches,
            ("1.1", |pre| {
                contract_v1_1::IndexerPluginPre::new(pre).map(IndexerExports::V1_1)
            }),
            ("1.0", |pre| {
                contract_v1_0::IndexerPluginPre::new(pre).map(IndexerExports::V1_0)
            }),
        )?;
        Ok(IndexerBound {
            exports,
            streams_rows: revision.streams_rows,
        })
    }
}

/// An indexer's compiled component and binding. Every configured indexer of the
/// same artifact shares it; each keeps an instance of its own.
pub(crate) type ComponentRuntime = FamilyRuntime<IndexerFamily>;

impl FamilyRuntime<IndexerFamily> {
    pub(crate) const fn contract_version(&self) -> ComponentContractVersion {
        match &self.bound.exports {
            IndexerExports::V1_0(_) => ComponentContractVersion::V1_0,
            IndexerExports::V1_1(_) if self.bound.streams_rows => ComponentContractVersion::V1_3,
            IndexerExports::V1_1(_) => ComponentContractVersion::V1_1,
        }
    }

    pub(crate) async fn instantiate(
        &self,
        host: &ComponentHost,
    ) -> Result<ComponentActor, ComponentLoadError> {
        let rows = RowInbox::new(self.bound.streams_rows);
        // The same budget the store's epoch deadline starts with just below. A
        // start function that waits, on a timer for one, reaches no epoch
        // check, so the wait is ended here.
        let deadline = std::time::Instant::now() + host.inner.timeout;
        let mut store = host.new_store(self.module.component.engine(), rows);
        let plugin = match &self.bound.exports {
            IndexerExports::V1_0(instance_pre) => {
                crate::wasmtime_host::deadline::end_waiting_guest(
                    deadline,
                    instance_pre.instantiate_async(&mut store),
                )
                .await
                .map(ComponentPlugin::V1_0)
            }
            IndexerExports::V1_1(instance_pre) => {
                crate::wasmtime_host::deadline::end_waiting_guest(
                    deadline,
                    instance_pre.instantiate_async(&mut store),
                )
                .await
                .map(ComponentPlugin::V1_1)
            }
        }
        .map_err(|error| HostLoadError::Instantiate {
            family: IndexerFamily::FLAVOR,
            error,
        })?;
        Ok(ComponentActor { store, plugin })
    }
}

enum ComponentPlugin {
    V1_0(contract_v1_0::IndexerPlugin),
    V1_1(contract_v1_1::IndexerPlugin),
}

/// A component instance is retained per configured indexer. The adapter owns
/// its serialization and deliberately drops this whole value on cancellation,
/// timeout, trap, or a call its caller abandoned; that drops outstanding
/// component HTTP futures too. Dropping the future of a call does not end the
/// guest task behind it: only dropping this value does.
pub(crate) struct ComponentActor {
    store: Store<ComponentCtx>,
    plugin: ComponentPlugin,
}

/// How much linear memory a component Store holds, as reported by its limiter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GuestMemoryUsage {
    /// Linear memory resident in the Store. Memory never shrinks, so this is
    /// also the Store's peak, and the cap bounds it.
    pub(crate) resident_bytes: usize,
    /// Largest single linear memory.
    pub(crate) largest_memory_bytes: usize,
    pub(crate) cap_bytes: usize,
    /// The limiter refused a growth past `cap_bytes`.
    pub(crate) denied: bool,
}

impl ComponentActor {
    pub(crate) fn memory_usage(&self) -> GuestMemoryUsage {
        let limits = &self.store.data().limits;
        GuestMemoryUsage {
            resident_bytes: limits.resident_memory_bytes(),
            largest_memory_bytes: limits.largest_memory_bytes(),
            cap_bytes: limits.max_memory_bytes(),
            denied: limits.memory_denied,
        }
    }

    /// Runs `search`. `scope` takes the rows of a component that streams them.
    pub(crate) async fn search(
        &mut self,
        request: Vec<u8>,
        scope: RowScope,
    ) -> Result<Result<ComponentReply, ComponentInvocationError>, ComponentCallError> {
        const EXPORT: IndexerExport = IndexerExport::Search;
        self.begin(Some(scope));
        let answer = match &self.plugin {
            ComponentPlugin::V1_0(plugin) => self
                .store
                .run_concurrent(async move |accessor| plugin.call_search(accessor, request).await)
                .await
                .flatten()
                .map(|result| result.map_err(Into::into)),
            ComponentPlugin::V1_1(plugin) => self
                .store
                .run_concurrent(async move |accessor| plugin.call_search(accessor, request).await)
                .await
                .flatten()
                .map(|result| result.map_err(Into::into)),
        }
        .map_err(|error| ComponentCallError::new(EXPORT, &error))?;
        let json = match answer {
            Ok(json) => json,
            Err(error) => {
                self.store.data_mut().rows.end();
                return Ok(Err(error));
            }
        };
        let inbox = &mut self.store.data_mut().rows;
        let rows = inbox.claim().map_err(ComponentCallError::Rows)?;
        inbox.end();
        Ok(Ok(ComponentReply { json, rows }))
    }

    /// Runs `search-plan` and returns its summary. Each event goes to
    /// `event_sink` as it arrives, with the rows sent ahead of it.
    pub(crate) async fn search_plan(
        &mut self,
        request: Vec<u8>,
        scope: RowScope,
        event_sink: mpsc::Sender<ComponentReply>,
    ) -> Result<Result<Vec<u8>, ComponentInvocationError>, ComponentCallError> {
        const EXPORT: IndexerExport = IndexerExport::SearchPlan;
        let _scope = self.store.data().host.begin_strategy_plan(event_sink)?;
        self.begin(Some(scope));
        let ComponentPlugin::V1_1(plugin) = &self.plugin else {
            return Err(StrategyPlanRefusal::NotInContract.into());
        };
        let answer = self
            .store
            .run_concurrent(async move |accessor| plugin.call_search_plan(accessor, request).await)
            .await
            .flatten()
            .map_err(|error| ComponentCallError::new(EXPORT, &error))?;
        let summary = match answer {
            Ok(summary) => summary,
            Err(error) => {
                self.store.data_mut().rows.end();
                return Ok(Err(error.into()));
            }
        };
        let inbox = &mut self.store.data_mut().rows;
        inbox.settled().map_err(ComponentCallError::Rows)?;
        inbox.end();
        Ok(Ok(summary))
    }

    pub(crate) async fn action(
        &mut self,
        request: Vec<u8>,
    ) -> Result<Result<Vec<u8>, ComponentInvocationError>, ComponentCallError> {
        const EXPORT: IndexerExport = IndexerExport::Action;
        self.begin(None);
        match &self.plugin {
            ComponentPlugin::V1_0(plugin) => self
                .store
                .run_concurrent(async move |accessor| plugin.call_action(accessor, request).await)
                .await
                .flatten()
                .map(|result| result.map_err(Into::into)),
            ComponentPlugin::V1_1(plugin) => self
                .store
                .run_concurrent(async move |accessor| plugin.call_action(accessor, request).await)
                .await
                .flatten()
                .map(|result| result.map_err(Into::into)),
        }
        .map_err(|error| ComponentCallError::new(EXPORT, &error))
    }

    /// Starts an operation, whose rows go to `scope`.
    fn begin(&mut self, scope: Option<RowScope>) {
        let host = self.store.data().host.clone();
        host.begin_operation(&mut self.store);
        self.store.data_mut().rows.begin(scope);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    struct QuotaRefusingStats;

    impl scryer_application::IndexerStatsTracker for QuotaRefusingStats {
        fn record_query(&self, _: &str, _: &str, _: bool) {}
        fn record_grab(&self, _: &str, _: &str) {}
        fn record_api_limits(
            &self,
            _: &str,
            _: Option<u32>,
            _: Option<u32>,
            _: Option<u32>,
            _: Option<u32>,
        ) {
        }
        fn all_stats(&self) -> Vec<scryer_application::IndexerQueryStats> {
            Vec::new()
        }
        fn admit_monthly_request<'a>(
            &'a self,
            _: &'a str,
            _: chrono::DateTime<chrono::Utc>,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = scryer_application::AppResult<()>> + Send + 'a>,
        > {
            Box::pin(std::future::ready(Err(
                scryer_application::AppError::validation_refused(
                    scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached,
                    "monthly request limit reached",
                ),
            )))
        }
    }

    #[tokio::test]
    async fn direct_request_preserves_local_quota_refusal_without_recording_provider_failure() {
        #[derive(Default)]
        struct Recorder(AtomicUsize);
        impl scryer_application::IndexerErrorRecorder for Recorder {
            fn record(
                &self,
                _: scryer_application::NewIndexerError,
            ) -> scryer_application::AppResult<()> {
                self.0.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }
        }
        let host = ComponentHost::for_indexer_with_provider_profile(
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            None,
            Duration::from_mins(1),
            None,
            None,
            None,
        )
        .expect("component host should build");
        let recorder = Arc::new(Recorder::default());
        host.begin_indexer_error_capture(IndexerErrorCaptureContext {
            indexer_id: "quota-fixture".into(),
            indexer_name: "Fixture".into(),
            operation: scryer_application::IndexerErrorOperation::InteractiveSearch,
            recorder: recorder.clone(),
            stats: Arc::new(QuotaRefusingStats),
        });
        let url = reqwest::Url::parse("http://127.0.0.1:9/api").unwrap();
        let request = OutgoingRequest {
            method: "GET".into(),
            url: url.to_string(),
            headers: Vec::new(),
            body: None,
            max_response_bytes: 1024 * 1024,
        };
        let result = tokio::time::timeout(
            Duration::from_mins(1),
            host.send_direct_request(
                &scryer_outbound_http::no_redirect_reqwest_client(),
                &url,
                &request,
                &[],
            ),
        )
        .await
        .expect("local quota admission should finish");

        assert!(matches!(result, Err(HostHttpErrorKind::QuotaRefused)));
        assert_eq!(
            host.captured_local_dispatch_refusal()
                .expect("the adapter must receive the local refusal")
                .reason()
                .and_then(scryer_application::IndexerMonthlyQuotaReason::parse),
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached)
        );
        host.finish_indexer_error_capture(true);
        assert_eq!(recorder.0.load(Ordering::SeqCst), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_response_is_held_once_natively_and_copied_once_for_a_component() {
        use wiremock::matchers::path;
        use wiremock::{Mock, MockServer, ResponseTemplate};

        #[derive(Default)]
        struct Recorder(Mutex<Vec<scryer_application::NewIndexerError>>);
        impl scryer_application::IndexerErrorRecorder for Recorder {
            fn record(
                &self,
                error: scryer_application::NewIndexerError,
            ) -> scryer_application::AppResult<()> {
                self.0.lock().unwrap().push(error);
                Ok(())
            }
        }

        // The mock server answers from its own thread; this thread holds only
        // what the host reads and keeps.
        const BODY_BYTES: usize = 8 * 1024 * 1024 + 4_321;
        let server = MockServer::start().await;
        Mock::given(path("/api"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![b'x'; BODY_BYTES]))
            .mount(&server)
            .await;
        let host = ComponentHost::for_indexer(
            BTreeMap::new(),
            vec!["127.0.0.1".to_string()],
            None,
            Duration::from_mins(1),
            None,
        )
        .expect("component host should build");
        let recorder = Arc::new(Recorder::default());
        host.begin_indexer_error_capture(IndexerErrorCaptureContext {
            indexer_id: "memory-fixture".into(),
            indexer_name: "Fixture".into(),
            operation: scryer_application::IndexerErrorOperation::InteractiveSearch,
            recorder: recorder.clone(),
            stats: Arc::new(scryer_application::NullIndexerStatsTracker),
        });

        let baseline = crate::test_alloc::live_bytes();
        crate::test_alloc::reset_peak();
        let response = host
            .http(HttpRequest {
                method: "GET".into(),
                url: format!("{}/api", server.uri()),
                headers: Vec::new(),
                body: Vec::new(),
            })
            .await
            .expect("the body is answered");
        assert_eq!(response.body.len(), BODY_BYTES);

        // Natively the caller and error capture read one buffer, grown to the
        // declared length: one body, the eighth of it copied by the last
        // growth, and the transport's own buffers.
        let body = isize::try_from(BODY_BYTES).unwrap();
        let native = crate::test_alloc::peak_bytes() - baseline;
        assert!(
            (body..body * 5 / 4).contains(&native),
            "held {native} bytes for a {BODY_BYTES}-byte body"
        );

        // A component is handed an owned list, which is the one copy.
        let response = HttpResponse::from(response);
        assert_eq!(response.body.len(), BODY_BYTES);
        let component = crate::test_alloc::peak_bytes() - baseline;
        assert!(
            (body * 2..body * 9 / 4).contains(&component),
            "held {component} bytes for a {BODY_BYTES}-byte body handed to a component"
        );

        // Capture still keeps the whole body: a failed operation records it.
        drop(response);
        host.finish_indexer_error_capture(true);
        let errors = recorder.0.lock().unwrap();
        assert_eq!(errors.len(), 1);
        let recorded = errors[0].response.as_ref().expect("the response is kept");
        assert_eq!(recorded.status, 200);
        assert_eq!(recorded.body.len(), BODY_BYTES);
    }

    #[test]
    fn prowlarr_refusal_is_found_in_valid_and_damaged_bodies() {
        let phrase = b"Indexer is disabled till 1/1/2099 due to recent failures.";
        assert!(super::prowlarr_refusal_in(phrase).is_some());
        let mut damaged = vec![0xff, 0xfe];
        damaged.extend_from_slice(phrase);
        assert_eq!(
            super::prowlarr_refusal_in(&damaged),
            super::prowlarr_refusal_in(phrase)
        );
        assert_eq!(super::prowlarr_refusal_in(b"\xffQuery Limit reached"), None);
    }

    #[tokio::test]
    async fn only_a_disabled_prowlarr_refusal_leaves_a_cooldown_with_its_reason() {
        use wiremock::matchers::path;
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        for (route, words) in [
            (
                "/disabled",
                "Indexer is disabled till 1/1/2099 due to recent failures.",
            ),
            (
                "/limit",
                "User configurable Indexer Query Limit of 10 reached.",
            ),
        ] {
            Mock::given(path(route))
                .respond_with(
                    ResponseTemplate::new(429)
                        .insert_header("retry-after", "3600")
                        .set_body_string(format!(r#"<error code="429" description="{words}" />"#)),
                )
                .mount(&server)
                .await;
        }
        let registry = scryer_outbound_http::RateLimitRegistry::indexers();
        for (route, kept) in [("/disabled", true), ("/limit", false)] {
            let key = format!("component-refusal{route}:{}", server.address().port());
            let host = strategy_test_host(None)
                .with_destination_cooldown_key(Some(key.clone()))
                .expect("a new host is not shared");
            let url = reqwest::Url::parse(&format!("{}{route}", server.uri())).unwrap();
            let request = OutgoingRequest {
                method: "GET".into(),
                url: url.to_string(),
                headers: Vec::new(),
                body: None,
                max_response_bytes: 1024 * 1024,
            };
            host.send_direct_request(
                &scryer_outbound_http::no_redirect_reqwest_client(),
                &url,
                &request,
                &[],
            )
            .await
            .expect("the refusal is still answered");

            let destination = scryer_outbound_http::DestinationKey::from(key);
            assert_eq!(
                registry.destination_cooldown_reason(&destination).is_some(),
                kept,
                "{route}"
            );
            assert_eq!(
                registry.active_destination_cooldown(&destination).is_some(),
                kept,
                "{route}"
            );
        }

        // A limit after the disabled refusal, on the same indexer.
        let key = format!("component-refusal/disabled:{}", server.address().port());
        let host = strategy_test_host(None)
            .with_destination_cooldown_key(Some(key.clone()))
            .expect("a new host is not shared");
        let url = reqwest::Url::parse(&format!("{}/limit", server.uri())).unwrap();
        let request = OutgoingRequest {
            method: "GET".into(),
            url: url.to_string(),
            headers: Vec::new(),
            body: None,
            max_response_bytes: 1024 * 1024,
        };
        host.send_direct_request(
            &scryer_outbound_http::no_redirect_reqwest_client(),
            &url,
            &request,
            &[],
        )
        .await
        .expect("the refusal is still answered");
        let destination = scryer_outbound_http::DestinationKey::from(key);
        assert!(registry.destination_cooldown_reason(&destination).is_none());
        assert!(registry.active_destination_cooldown(&destination).is_some());
    }

    fn strategy_test_host(provider_profile: Option<Vec<u8>>) -> ComponentHost {
        ComponentHost::for_indexer_with_provider_profile(
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            None,
            Duration::from_secs(1),
            None,
            None,
            provider_profile,
        )
        .expect("component host should build")
    }

    #[tokio::test]
    async fn network_endpoints_resolver_cannot_use_http_or_write_state() {
        let host = strategy_test_host(None);
        host.set_declared_hosts(vec!["api.example".into()]);
        let resolver = host.endpoint_resolver().unwrap();
        assert!(!resolver.state_cas("key".into(), None, Some(vec![1])));
        assert!(resolver.state_get("key").is_none());
        assert_matches!(
            resolver
                .http(HttpRequest {
                    method: "GET".into(),
                    url: "http://127.0.0.1:9/private?secret=value".into(),
                    headers: Vec::new(),
                    body: Vec::new(),
                })
                .await,
            Err(TransportError::ForbiddenOrigin)
        );
        assert!(resolver.allowed_hosts().is_empty());
        let other = strategy_test_host(None);
        assert!(other.allowed_hosts().is_empty());
        host.set_declared_hosts(vec!["new.example".into()]);
        assert_eq!(host.allowed_hosts(), vec!["new.example"]);
    }

    #[test]
    fn declared_hosts_cover_their_own_subdomains_only() {
        for (host, declared) in [
            ("tracker.example", "tracker.example"),
            ("dl.tracker.example", "tracker.example"),
            ("a.b.tracker.example", "tracker.example"),
            ("DL.Tracker.Example", "tracker.example"),
            ("dl.tracker.example.", "tracker.example"),
            ("localhost", "localhost"),
            ("192.0.2.7", "192.0.2.7"),
        ] {
            assert!(
                within_declared_domain(host, declared),
                "{host} in {declared}"
            );
        }
        for (host, declared) in [
            // A different registrable domain that merely ends the same way.
            ("badtracker.example", "tracker.example"),
            ("tracker.example.evil", "tracker.example"),
            // A parent or sibling of the declared host is not inside it.
            ("tracker.example", "www.tracker.example"),
            ("dl.tracker.example", "www.tracker.example"),
            ("other.example", "tracker.example"),
            // Single-label names and IP literals never widen.
            ("api.localhost", "localhost"),
            ("tracker.example", "example"),
            ("1.192.0.2.7", "192.0.2.7"),
            ("", "tracker.example"),
        ] {
            assert!(
                !within_declared_domain(host, declared),
                "{host} must not be in {declared}"
            );
        }
    }

    #[tokio::test]
    async fn a_declared_ip_literal_admits_exactly_that_address() {
        let host = strategy_test_host(None);
        host.set_declared_hosts(vec![
            "192.0.2.7".into(),
            "[2001:db8::7]".into(),
            "2001:DB8:0:0:0:0:0:8".into(),
        ]);
        for allowed in [
            "https://192.0.2.7/api",
            "http://192.0.2.7:9117/download?id=1",
            "https://[2001:db8::7]/api",
            "https://[2001:db8:0:0::7]:8443/api",
            "https://[2001:db8::8]/api",
        ] {
            assert!(host.request_host_allowed(allowed), "{allowed}");
        }
        for refused in [
            "https://192.0.2.8/api",
            "https://198.51.100.7/api",
            "https://[2001:db8::9]/api",
            "https://[::ffff:192.0.2.7]/api",
            "https://7.192.0.2.7.example/",
        ] {
            assert!(!host.request_host_allowed(refused), "{refused}");
        }
    }

    #[tokio::test]
    async fn declared_hosts_admit_same_domain_requests_and_refuse_others() {
        let host = strategy_test_host(None);
        host.set_declared_hosts(vec!["tracker.example".into(), "mirror.example".into()]);
        for allowed in [
            "https://tracker.example/login.php",
            "https://dl.tracker.example/download.php?id=1",
            "http://cdn.mirror.example:8080/file.torrent",
        ] {
            assert!(host.request_host_allowed(allowed), "{allowed}");
        }
        for refused in [
            "https://badtracker.example/",
            "https://tracker.example.evil/",
            "https://unrelated.example/",
            "https://127.0.0.1/",
            "not a url",
        ] {
            assert!(!host.request_host_allowed(refused), "{refused}");
        }
        assert_matches!(
            host.http(HttpRequest {
                method: "GET".into(),
                url: "https://badtracker.example/private".into(),
                headers: Vec::new(),
                body: Vec::new(),
            })
            .await,
            Err(TransportError::ForbiddenOrigin)
        );
    }

    fn event(json: Vec<u8>) -> ComponentReply {
        ComponentReply {
            json,
            rows: row_stream::ReplyRows::InJson,
        }
    }

    #[tokio::test]
    async fn strategy_events_require_an_active_plan() {
        let host = strategy_test_host(None);

        assert_eq!(
            host.emit_strategy_event(event(vec![1])).await,
            Err(StrategyEventSinkError::NoActivePlan)
        );
    }

    #[tokio::test]
    async fn network_endpoints_denial_records_one_sanitized_error() {
        #[derive(Default)]
        struct Recorder(Mutex<Vec<scryer_application::NewIndexerError>>);
        impl scryer_application::IndexerErrorRecorder for Recorder {
            fn record(
                &self,
                error: scryer_application::NewIndexerError,
            ) -> scryer_application::AppResult<()> {
                self.0.lock().unwrap().push(error);
                Ok(())
            }
        }
        let recorder = Arc::new(Recorder::default());
        let host = strategy_test_host(None);
        // Declaring one host must not authorize any other destination.
        host.set_declared_hosts(vec!["allowed.example".into()]);
        host.begin_indexer_error_capture(IndexerErrorCaptureContext {
            indexer_id: "endpoint-fixture".into(),
            indexer_name: "Fixture".into(),
            operation: scryer_application::IndexerErrorOperation::ConnectionTest,
            recorder: recorder.clone(),
            stats: Arc::new(scryer_application::NullIndexerStatsTracker),
        });
        assert_matches!(
            host.http(HttpRequest {
                method: "GET".into(),
                url: "https://user:secret@blocked.example/private?token=secret".into(),
                headers: Vec::new(),
                body: Vec::new(),
            })
            .await,
            Err(TransportError::ForbiddenOrigin)
        );
        let error = host.captured_host_policy_error().unwrap().to_string();
        assert!(error.contains("indexer_host_not_allowed") && error.contains("blocked.example"));
        assert!(!error.contains("secret") && !error.contains("/private"));
        host.finish_indexer_error_capture(true);
        host.finish_indexer_error_capture(true);
        let errors = recorder.0.lock().unwrap();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("indexer_host_not_allowed"));
        assert!(errors[0].response.is_none());
    }

    #[tokio::test]
    async fn strategy_plan_scope_streams_and_then_closes() {
        let host = strategy_test_host(Some(vec![9, 8, 7]));
        let (sender, mut receiver) = component_strategy_event_channel();
        let scope = host
            .begin_strategy_plan(sender)
            .expect("strategy plan should begin");

        host.emit_strategy_event(event(vec![1, 2, 3]))
            .await
            .expect("strategy event should be accepted");
        assert_eq!(
            receiver.recv().await.map(|event| event.json),
            Some(vec![1, 2, 3])
        );
        assert_eq!(host.provider_profile(), Some(vec![9, 8, 7]));

        drop(scope);
        assert_eq!(
            host.emit_strategy_event(event(vec![4])).await,
            Err(StrategyEventSinkError::NoActivePlan)
        );
    }

    #[tokio::test]
    async fn strategy_event_sink_reports_a_closed_receiver() {
        let host = strategy_test_host(None);
        let (sender, receiver) = component_strategy_event_channel();
        let _scope = host
            .begin_strategy_plan(sender)
            .expect("strategy plan should begin");
        drop(receiver);

        assert_eq!(
            host.emit_strategy_event(event(vec![1])).await,
            Err(StrategyEventSinkError::Closed)
        );
    }

    #[tokio::test]
    async fn strategy_event_sink_is_bounded() {
        let host = strategy_test_host(None);
        let (sender, _receiver) = component_strategy_event_channel();
        let _scope = host
            .begin_strategy_plan(sender)
            .expect("strategy plan should begin");
        for value in 0..COMPONENT_STRATEGY_EVENT_CAPACITY {
            host.emit_strategy_event(event(vec![u8::try_from(value).expect("test value fits")]))
                .await
                .expect("buffered event should be accepted");
        }

        assert!(
            tokio::time::timeout(
                Duration::from_millis(20),
                host.emit_strategy_event(event(vec![u8::MAX]))
            )
            .await
            .is_err(),
            "an event beyond the fixed channel capacity must apply backpressure"
        );
    }

    #[test]
    fn component_outbound_destination_errors_keep_their_category() {
        use scryer_outbound_http::OutboundDestinationError;

        assert_eq!(
            component_outbound_destination_error(OutboundDestinationError::InvalidUrl {
                label: "test",
                message: "invalid".to_string(),
            }),
            HostHttpErrorKind::InvalidRequest
        );
        assert_eq!(
            component_outbound_destination_error(OutboundDestinationError::UnsupportedScheme {
                label: "test",
            }),
            HostHttpErrorKind::InvalidRequest
        );
        assert_eq!(
            component_outbound_destination_error(OutboundDestinationError::MissingHost {
                label: "test",
            }),
            HostHttpErrorKind::InvalidRequest
        );
        assert_eq!(
            component_outbound_destination_error(OutboundDestinationError::EmbeddedCredentials {
                label: "test",
            }),
            HostHttpErrorKind::ForbiddenOrigin
        );
        assert_eq!(
            component_outbound_destination_error(OutboundDestinationError::ForbiddenAddress {
                label: "test",
                host: "127.0.0.1".to_string(),
            }),
            HostHttpErrorKind::ForbiddenOrigin
        );
        assert_eq!(
            component_outbound_destination_error(
                OutboundDestinationError::BlockedLinkLocalOrMetadata {
                    label: "test",
                    host: "169.254.169.254".to_string(),
                },
            ),
            HostHttpErrorKind::ForbiddenOrigin
        );
        assert_eq!(
            component_outbound_destination_error(OutboundDestinationError::ResolveFailed {
                label: "test",
                host: "unresolvable.invalid".to_string(),
                source: std::io::Error::other("unavailable"),
            }),
            HostHttpErrorKind::Transport
        );
        assert_eq!(
            component_outbound_destination_error(OutboundDestinationError::NoResolvedAddresses {
                label: "test",
                host: "empty.example".to_string(),
            }),
            HostHttpErrorKind::Transport
        );
        assert_eq!(
            component_outbound_destination_error(OutboundDestinationError::TrustBundle {
                label: "test",
                message: "unavailable".to_string(),
            }),
            HostHttpErrorKind::Transport
        );
    }

    #[test]
    fn component_validation_rejects_missing_world_exports() {
        let wasm = wat::parse_str("(component)").expect("component WAT must parse");

        assert!(
            validate_indexer_component(&wasm).is_err(),
            "an arbitrary component must not pass indexer-world validation"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_store_enforces_the_default_memory_limit() {
        let host = ComponentHost::for_indexer(
            BTreeMap::new(),
            Vec::new(),
            None,
            Duration::from_secs(1),
            None,
        )
        .expect("component host should build");
        let engine = crate::wasmtime_host::engine::shared_async_engine();
        let module = wasmtime::Module::new(
            engine,
            wat::parse_str("(module (memory (export \"memory\") 0))")
                .expect("core module WAT must parse"),
        )
        .expect("core module must compile");
        let mut store = host.new_store(engine, RowInbox::new(false));
        let instance = wasmtime::Instance::new_async(&mut store, &module, &[])
            .await
            .expect("core module must instantiate");
        let memory = instance
            .get_memory(&mut store, "memory")
            .expect("memory export must exist");
        let past_default_limit_pages =
            u64::try_from(crate::wasmtime_host::sandbox::DEFAULT_ARCHIVE_MEMORY_CAP_BYTES / 65536)
                .expect("default memory cap fits in u64")
                + 1;

        assert!(
            memory
                .grow_async(&mut store, past_default_limit_pages)
                .await
                .is_err(),
            "component Store must reject core-memory growth past the default cap"
        );
        assert!(
            store.data().limits.memory_denied,
            "the shared limiter must record the rejected growth"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn indexer_store_uses_the_indexer_cap_and_tracks_peak_memory() {
        use crate::wasmtime_host::sandbox::{
            DEFAULT_ARCHIVE_MEMORY_CAP_BYTES, DEFAULT_INDEXER_MEMORY_CAP_BYTES,
        };
        const PAGE: usize = 65536;
        let host = ComponentHost::for_indexer(
            BTreeMap::new(),
            Vec::new(),
            None,
            Duration::from_secs(1),
            None,
        )
        .expect("component host should build");
        let engine = crate::wasmtime_host::engine::shared_async_engine();
        let module = wasmtime::Module::new(
            engine,
            wat::parse_str("(module (memory (export \"memory\") 1))")
                .expect("core module WAT must parse"),
        )
        .expect("core module must compile");
        let mut store = host.new_store(engine, RowInbox::new(false));
        assert_eq!(
            store.data().limits.max_memory_bytes(),
            DEFAULT_INDEXER_MEMORY_CAP_BYTES
        );
        const { assert!(DEFAULT_INDEXER_MEMORY_CAP_BYTES < DEFAULT_ARCHIVE_MEMORY_CAP_BYTES) };
        let instance = wasmtime::Instance::new_async(&mut store, &module, &[])
            .await
            .expect("core module must instantiate");
        let memory = instance
            .get_memory(&mut store, "memory")
            .expect("memory export must exist");
        assert_eq!(store.data().limits.resident_memory_bytes(), PAGE);

        memory
            .grow_async(&mut store, 15)
            .await
            .expect("growth below the indexer cap must succeed");
        assert_eq!(store.data().limits.resident_memory_bytes(), 16 * PAGE);
        assert_eq!(store.data().limits.largest_memory_bytes(), 16 * PAGE);
        assert!(!store.data().limits.memory_denied);

        // One page past the indexer cap (far below the archive cap) is refused.
        let past_indexer_cap_pages = u64::try_from(DEFAULT_INDEXER_MEMORY_CAP_BYTES / PAGE)
            .expect("indexer cap fits in u64")
            - 16
            + 1;
        assert!(
            memory
                .grow_async(&mut store, past_indexer_cap_pages)
                .await
                .is_err(),
            "indexer Store must reject growth past the indexer cap"
        );
        assert!(store.data().limits.memory_denied);
        assert_eq!(
            store.data().limits.resident_memory_bytes(),
            16 * PAGE,
            "a refused growth must not count as resident memory"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn indexer_store_caps_the_sum_of_several_core_memories() {
        use crate::wasmtime_host::sandbox::DEFAULT_INDEXER_MEMORY_CAP_BYTES;
        const PAGE: usize = 65536;
        let host = ComponentHost::for_indexer(
            BTreeMap::new(),
            Vec::new(),
            None,
            Duration::from_secs(1),
            None,
        )
        .expect("component host should build");
        let engine = crate::wasmtime_host::engine::shared_async_engine();
        let module = wasmtime::Module::new(
            engine,
            wat::parse_str("(module (memory (export \"a\") 1) (memory (export \"b\") 1))")
                .expect("multi-memory WAT must parse"),
        )
        .expect("a two-memory core module must compile");
        let mut store = host.new_store(engine, RowInbox::new(false));
        let instance = wasmtime::Instance::new_async(&mut store, &module, &[])
            .await
            .expect("core module must instantiate");
        let a = instance
            .get_memory(&mut store, "a")
            .expect("memory a must exist");
        let b = instance
            .get_memory(&mut store, "b")
            .expect("memory b must exist");
        let cap_pages = u64::try_from(DEFAULT_INDEXER_MEMORY_CAP_BYTES / PAGE)
            .expect("indexer cap fits in u64");

        // Memory a takes three quarters of the cap: within it on its own.
        a.grow_async(&mut store, cap_pages * 3 / 4 - 1)
            .await
            .expect("growth within the cap must succeed");
        assert!(!store.data().limits.memory_denied);
        let resident = store.data().limits.resident_memory_bytes();
        assert_eq!(resident, (cap_pages as usize * 3 / 4 + 1) * PAGE);

        // Memory b growing to half the cap is under the per-memory cap but
        // would put the Store past it in total.
        assert!(
            b.grow_async(&mut store, cap_pages / 2 - 1).await.is_err(),
            "the Store's memories together must not exceed the cap"
        );
        assert!(store.data().limits.memory_denied);
        assert_eq!(
            store.data().limits.resident_memory_bytes(),
            resident,
            "a refused growth must not count as resident memory"
        );

        // Up to exactly the remaining headroom is still granted.
        let headroom_pages =
            u64::try_from((DEFAULT_INDEXER_MEMORY_CAP_BYTES - resident) / PAGE).expect("fits");
        b.grow_async(&mut store, headroom_pages)
            .await
            .expect("growth to exactly the cap must succeed");
        assert_eq!(
            store.data().limits.resident_memory_bytes(),
            DEFAULT_INDEXER_MEMORY_CAP_BYTES
        );
    }

    #[test]
    fn indexer_host_cap_override_reaches_the_store_and_the_endpoint_resolver() {
        let host = ComponentHost::for_indexer_with_provider_profile(
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            None,
            Duration::from_secs(1),
            None,
            Some(8 * 1024 * 1024),
            None,
        )
        .expect("component host should build");
        let engine = crate::wasmtime_host::engine::shared_async_engine();
        assert_eq!(
            host.new_store(engine, RowInbox::new(false))
                .data()
                .limits
                .max_memory_bytes(),
            8 * 1024 * 1024
        );
        let resolver = host.endpoint_resolver().expect("resolver host");
        assert_eq!(
            resolver
                .new_store(engine, RowInbox::new(false))
                .data()
                .limits
                .max_memory_bytes(),
            8 * 1024 * 1024
        );
    }

    fn component_solver_test_host(server_uri: String, proxy_id: &str) -> ComponentHost {
        component_solver_test_host_with_timeout(server_uri, proxy_id, Duration::from_mins(2))
    }

    fn component_solver_test_host_with_timeout(
        server_uri: String,
        proxy_id: &str,
        timeout: Duration,
    ) -> ComponentHost {
        let now = chrono::Utc::now();
        ComponentHost::for_indexer(
            BTreeMap::new(),
            vec!["127.0.0.1".to_string()],
            Some(ProxyPolicy {
                consumer_id: "component-indexer".to_string(),
                consumer_name: "Component indexer".to_string(),
                config: scryer_domain::ProxyConfig {
                    reach_through_proxy_config_id: None,
                    reach_through: None,
                    id: proxy_id.to_string(),
                    name: "Component solver".to_string(),
                    provider_type: scryer_domain::ProxyProviderType::Trawl,
                    protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
                    username_encrypted: None,
                    password_encrypted: None,
                    remote_dns: false,
                    base_url: server_uri,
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
            }),
            timeout,
            Some(1024 * 1024),
        )
        .expect("component host should accept a configured solver")
    }

    fn component_solver_request(target_url: String, headers: Vec<Header>) -> HttpRequest {
        HttpRequest {
            method: "GET".to_string(),
            url: target_url,
            headers,
            body: Vec::new(),
        }
    }

    fn component_transport_test_host(
        provider_type: scryer_domain::ProxyProviderType,
        base_url: String,
    ) -> ComponentHost {
        let now = chrono::Utc::now();
        ComponentHost::for_indexer(
            BTreeMap::new(),
            vec!["indexer.example".to_string()],
            Some(ProxyPolicy {
                consumer_id: "component-indexer".to_string(),
                consumer_name: "Component indexer".to_string(),
                config: scryer_domain::ProxyConfig {
                    reach_through_proxy_config_id: None,
                    reach_through: None,
                    id: "component-transport".to_string(),
                    name: "House VPN".to_string(),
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
            }),
            Duration::from_secs(30),
            Some(1024 * 1024),
        )
        .expect("component host should accept a configured transport proxy")
    }

    /// Minimal in-process HTTP proxy: records the absolute-form request line
    /// and answers itself, so reaching a host that does not resolve is proof
    /// the hop went through the proxy.
    async fn spawn_recording_component_proxy(
        body: &'static str,
    ) -> (String, Arc<Mutex<Vec<String>>>) {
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
                    if let Some(line) = String::from_utf8_lossy(&received).lines().next() {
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
        (format!("http://{address}"), seen)
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_egresses_through_an_assigned_transport_proxy() {
        let (proxy_url, seen) = spawn_recording_component_proxy("<rss>through</rss>").await;
        let host = component_transport_test_host(scryer_domain::ProxyProviderType::Http, proxy_url);

        let response = host
            .http(HttpRequest {
                method: "GET".to_string(),
                // Deliberately unresolvable: only the proxy can reach it.
                url: "http://indexer.example/api?t=search".to_string(),
                headers: Vec::new(),
                body: Vec::new(),
            })
            .await
            .expect("the proxied component request should succeed");

        assert_eq!(response.status, 200);
        assert_eq!(response.body.as_ref(), b"<rss>through</rss>");
        let seen = seen.lock().expect("proxy recorder lock").clone();
        assert_eq!(seen.len(), 1, "expected one proxied request: {seen:?}");
        assert!(
            seen[0].contains("http://indexer.example/api?t=search"),
            "expected an absolute-form proxied request line, got {}",
            seen[0]
        );
    }

    /// The guest owns redirects: a transport-proxied 3xx reaches it unfollowed,
    /// with its `Location` and every `Set-Cookie`, exactly as the direct path
    /// returns it, and nothing past the first hop is requested.
    #[tokio::test(flavor = "multi_thread")]
    async fn component_transport_proxy_returns_redirects_unfollowed() {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};
        let proxy = MockServer::start().await;
        Mock::given(path("/start"))
            .respond_with(
                ResponseTemplate::new(302)
                    .insert_header("Location", "/final")
                    .append_header("Set-Cookie", "session=one; Path=/")
                    .append_header("Set-Cookie", "theme=dark; Path=/"),
            )
            .mount(&proxy)
            .await;
        Mock::given(path("/final"))
            .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
            .mount(&proxy)
            .await;
        let host =
            component_transport_test_host(scryer_domain::ProxyProviderType::Http, proxy.uri());

        let response = host
            .http(HttpRequest {
                method: "POST".into(),
                url: "http://indexer.example/start".into(),
                headers: Vec::new(),
                body: b"user=fixture".to_vec(),
            })
            .await
            .expect("an unfollowed redirect is a response, not an error");

        assert_eq!(response.status, 302);
        let header_values = |name: &str| {
            response
                .headers
                .iter()
                .filter(|header| header.name.eq_ignore_ascii_case(name))
                .map(|header| header.value.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(header_values("location"), vec!["/final".to_string()]);
        assert_eq!(header_values("set-cookie").len(), 2);
        let requests = proxy.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1, "only the first hop may be sent");
        assert_eq!(requests[0].url.path(), "/start");
    }

    /// A transport proxy has no solve endpoint: an unreachable one must fail
    /// the hop, never fall through to a solver POST.
    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_does_not_solve_for_a_transport_proxy() {
        let (proxy_url, seen) = spawn_recording_component_proxy("<html>challenge</html>").await;
        let host = component_transport_test_host(
            scryer_domain::ProxyProviderType::Socks5,
            "socks5://127.0.0.1:1".to_string(),
        );

        let error = host
            .http(HttpRequest {
                method: "GET".to_string(),
                url: "http://indexer.example/api?t=search".to_string(),
                headers: Vec::new(),
                body: Vec::new(),
            })
            .await
            .expect_err("an unreachable SOCKS proxy must fail the request");

        assert_matches!(error, TransportError::Transport, "{error:?}");
        assert!(
            seen.lock().expect("proxy recorder lock").is_empty(),
            "nothing may be sent to {proxy_url}: transport proxies do not solve"
        );
    }

    fn tunnel_policy(id: &str, base_url: String) -> ProxyPolicy {
        let now = chrono::Utc::now();
        ProxyPolicy {
            consumer_id: "component-indexer".to_string(),
            consumer_name: "Component indexer".to_string(),
            config: scryer_domain::ProxyConfig {
                reach_through_proxy_config_id: None,
                reach_through: None,
                id: id.to_string(),
                name: "Seedbox".to_string(),
                provider_type: scryer_domain::ProxyProviderType::SshTunnel,
                protocol: None,
                username_encrypted: Some("operator".to_string()),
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
                private_key_encrypted: Some(
                    scryer_tunnel::test_support::CLIENT_ED25519_PEM.to_string(),
                ),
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
    async fn component_http_replaces_a_mark_the_plugin_set_with_its_own() {
        use wiremock::matchers::method;
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let origin = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&origin)
            .await;
        let host = ComponentHost::for_indexer(
            BTreeMap::new(),
            vec!["127.0.0.1".to_string()],
            None,
            Duration::from_secs(30),
            Some(1024 * 1024),
        )
        .expect("component host");

        for headers in [
            Vec::new(),
            vec![Header {
                name: "X-Plugin-Request".to_string(),
                value: "set-by-plugin".to_string(),
            }],
        ] {
            host.http(HttpRequest {
                method: "GET".to_string(),
                url: format!("{}/feed", origin.uri()),
                headers,
                body: Vec::new(),
            })
            .await
            .expect("the request is sent");
        }

        let requests = origin.received_requests().await.expect("recorded requests");
        assert_eq!(requests.len(), 2);
        for request in &requests {
            let marks = request
                .headers
                .get_all(scryer_outbound_http::PLUGIN_REQUEST_MARKER_HEADER)
                .iter()
                .map(|value| value.to_str().expect("text"))
                .collect::<Vec<_>>();
            assert_eq!(
                marks,
                [scryer_outbound_http::plugin_request_marker().expect("marker")]
            );
        }
    }

    /// Was `component_http_fails_closed_for_a_tunnel_proxy` while there was no
    /// engine. The live WASI p2 egress path now *takes* the tunnel: the SSH
    /// double records the destination it forwarded, so this proves the request
    /// travelled through it rather than merely that it did not go direct.
    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_egresses_through_an_assigned_tunnel_proxy() {
        let server = scryer_tunnel::test_support::SshServerDouble::start(
            scryer_tunnel::test_support::SshServerOptions::default(),
        )
        .await;
        let origin =
            scryer_tunnel::test_support::TunnelledOrigin::start("<rss>tunnelled</rss>").await;

        let host = ComponentHost::for_indexer(
            BTreeMap::new(),
            vec!["127.0.0.1".to_string()],
            Some(tunnel_policy(
                "component-tunnel",
                format!("ssh://{}", server.addr()),
            )),
            Duration::from_secs(30),
            Some(1024 * 1024),
        )
        .expect("component host should accept a configured tunnel proxy");

        let response = host
            .http(HttpRequest {
                method: "GET".to_string(),
                url: format!("http://{}/api?t=search", origin.addr()),
                headers: Vec::new(),
                body: Vec::new(),
            })
            .await
            .expect("the tunnel must carry the request");
        assert_eq!(response.status, 200);
        assert_eq!(
            String::from_utf8_lossy(&response.body),
            "<rss>tunnelled</rss>"
        );
        assert_eq!(
            server.forwarded_targets(),
            vec![("127.0.0.1".to_string(), origin.addr().port())],
            "the request must have travelled through the SSH server"
        );
        assert_eq!(origin.request_lines().len(), 1);

        scryer_application::tunnel_proxy::stop_tunnel("component-tunnel");
    }

    /// The fail-closed half, kept: a tunnel that will not come up must not
    /// degrade into a direct connection. The destination is a real listener, so
    /// a dropped policy would show up as a success rather than as an error.
    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_fails_closed_when_a_tunnel_cannot_be_established() {
        use wiremock::matchers::method;
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let origin = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<rss>direct</rss>"))
            .mount(&origin)
            .await;
        let origin_host = origin
            .uri()
            .trim_start_matches("http://")
            .split(':')
            .next()
            .expect("origin host")
            .to_string();
        let dead_ssh_port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
            let port = listener.local_addr().expect("addr").port();
            drop(listener);
            port
        };

        let host = ComponentHost::for_indexer(
            BTreeMap::new(),
            vec![origin_host],
            Some(tunnel_policy(
                "component-tunnel-dead",
                format!("ssh://127.0.0.1:{dead_ssh_port}"),
            )),
            Duration::from_secs(30),
            Some(1024 * 1024),
        )
        .expect("component host should accept a configured tunnel proxy");

        let error = host
            .http(HttpRequest {
                method: "GET".to_string(),
                url: format!("{}/api?t=search", origin.uri()),
                headers: Vec::new(),
                body: Vec::new(),
            })
            .await
            .expect_err("an unreachable tunnel must fail the request");
        assert_matches!(error, TransportError::Transport, "{error:?}");
        assert!(
            origin
                .received_requests()
                .await
                .unwrap_or_default()
                .is_empty(),
            "a tunnel-assigned request must never reach the origin directly"
        );

        scryer_application::tunnel_proxy::stop_tunnel("component-tunnel-dead");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_replays_solver_clearance_and_caches_session() {
        use wiremock::matchers::{body_json, header, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = format!("{}/search", server.uri());
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60_000,
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": "https://solver.example/diagnostic-only",
                    "status": 200,
                    "headers": {"content-type": "application/json"},
                    "cookies": [{"name": "clearance", "value": "solved"}],
                    "userAgent": "solver-test",
                    "response": "<html><body><pre>{\"wrapped\":true}</pre></body></html>",
                },
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .and(header("user-agent", "solver-test"))
            .and(header("cookie", "original=one; clearance=solved"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-type", "application/json")
                    .set_body_string(r#"{"origin":true}"#),
            )
            .expect(2)
            .mount(&server)
            .await;

        let host = component_solver_test_host(server.uri(), "component-solver-replay-cache");
        let headers = vec![Header {
            name: "cookie".to_string(),
            value: "original=one".to_string(),
        }];
        let first = host
            .http(component_solver_request(
                target_url.clone(),
                headers.clone(),
            ))
            .await
            .expect("solver clearance should replay the origin");
        let second = host
            .http(component_solver_request(target_url, headers))
            .await
            .expect("cached solver clearance should replay the origin");

        assert_eq!(first.status, 200);
        assert_eq!(first.body.as_ref(), br#"{"origin":true}"#);
        assert_eq!(second.status, 200);
        assert_eq!(second.body.as_ref(), br#"{"origin":true}"#);
        assert_eq!(
            server
                .received_requests()
                .await
                .expect("recorded requests")
                .len(),
            3,
            "the second request must use the cached clearance without another solver call"
        );
    }

    fn component_routed_solver_host(
        solver_id: &str,
        solver_base_url: String,
        route: Option<scryer_domain::ProxyConfig>,
    ) -> ComponentHost {
        let now = chrono::Utc::now();
        let route_id = route
            .as_ref()
            .map(|route| route.id.clone())
            .unwrap_or_else(|| "route-gone".to_string());
        ComponentHost::for_indexer(
            BTreeMap::new(),
            vec!["indexer.example".to_string(), "127.0.0.1".to_string()],
            Some(ProxyPolicy {
                consumer_id: "component-indexer".to_string(),
                consumer_name: "Component indexer".to_string(),
                config: scryer_domain::ProxyConfig {
                    reach_through_proxy_config_id: Some(route_id),
                    reach_through: route.map(Box::new),
                    id: solver_id.to_string(),
                    name: "Routed component solver".to_string(),
                    provider_type: scryer_domain::ProxyProviderType::Trawl,
                    protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
                    username_encrypted: None,
                    password_encrypted: None,
                    remote_dns: false,
                    base_url: solver_base_url,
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
            }),
            Duration::from_mins(2),
            Some(1024 * 1024),
        )
        .expect("component host should accept a routed solver")
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_sends_solve_replay_and_cached_reuse_through_the_solver_route() {
        use wiremock::matchers::{header, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        // wiremock answers absolute-form requests, so it plays the route. The
        // solver and the indexer names do not resolve: only the route can
        // carry either hop.
        let route = MockServer::start().await;
        let target_url = "http://indexer.example/search".to_string();
        Mock::given(method("POST"))
            .and(path("/v1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": target_url,
                    "status": 200,
                    "headers": {"content-type": "application/json"},
                    "cookies": [{"name": "clearance", "value": "solved"}],
                    "userAgent": "solver-test",
                    "response": "<html><body><pre>{\"wrapped\":true}</pre></body></html>",
                },
            })))
            .expect(1)
            .mount(&route)
            .await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .and(header("cookie", "clearance=solved"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-type", "application/json")
                    .set_body_string(r#"{"origin":true}"#),
            )
            .expect(2)
            .mount(&route)
            .await;
        let now = chrono::Utc::now();
        let route_config = scryer_domain::ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: "component-route".to_string(),
            name: "Route".to_string(),
            provider_type: scryer_domain::ProxyProviderType::Http,
            protocol: None,
            username_encrypted: None,
            password_encrypted: None,
            remote_dns: false,
            base_url: route.uri(),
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
        };
        let host = component_routed_solver_host(
            "component-routed-solver",
            "http://solver.invalid:8191".to_string(),
            Some(route_config),
        );

        for _ in 0..2 {
            let response = host
                .http(component_solver_request(target_url.clone(), Vec::new()))
                .await
                .expect("the routed solver should replay the origin through the route");
            assert_eq!(response.status, 200);
            assert_eq!(response.body.as_ref(), br#"{"origin":true}"#);
        }

        let requests = route.received_requests().await.expect("recorded requests");
        let hosts: Vec<Option<String>> = requests
            .iter()
            .map(|request| request.url.host_str().map(str::to_string))
            .collect();
        assert_eq!(
            hosts,
            vec![
                Some("solver.invalid".to_string()),
                Some("indexer.example".to_string()),
                Some("indexer.example".to_string()),
            ],
            "the solve, the replay and the cached reuse must each cross the route"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_fails_closed_when_the_solver_route_is_unresolved() {
        use wiremock::matchers::method;
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let solver = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&solver)
            .await;
        let host = component_routed_solver_host("component-unresolved-route", solver.uri(), None);

        let error = host
            .http(component_solver_request(
                format!("{}/search", solver.uri()),
                Vec::new(),
            ))
            .await
            .expect_err("an unresolved route must refuse the request");
        assert_matches!(error, TransportError::Transport, "{error:?}");
        assert!(
            solver
                .received_requests()
                .await
                .unwrap_or_default()
                .is_empty(),
            "an unresolved route must not fall back to the direct solver"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_does_not_cache_an_unchallenged_user_agent_only_replay() {
        use wiremock::matchers::{body_json, header, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let connection_url = format!("{}/connection", server.uri());
        let search_url = format!("{}/search", server.uri());
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": connection_url,
                "maxTimeout": 60_000,
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": connection_url,
                    "status": 200,
                    "headers": {},
                    "cookies": [],
                    "userAgent": "connection-agent",
                    "response": "connection validation",
                },
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/connection"))
            .and(header("user-agent", "connection-agent"))
            .respond_with(ResponseTemplate::new(200).set_body_string("connection origin"))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .and(header("user-agent", "connection-agent"))
            .respond_with(
                ResponseTemplate::new(403)
                    .insert_header("content-type", "text/html")
                    .set_body_string("<html><title>Just a moment</title><div>cf-chl</div></html>"),
            )
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": search_url,
                "maxTimeout": 60_000,
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": search_url,
                    "status": 200,
                    "headers": {},
                    "cookies": [{"name": "clearance", "value": "fresh"}],
                    "userAgent": "search-agent",
                    "response": "search validation",
                },
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .and(header("user-agent", "search-agent"))
            .and(header("cookie", "clearance=fresh"))
            .respond_with(ResponseTemplate::new(200).set_body_string("search origin"))
            .expect(1)
            .mount(&server)
            .await;

        let host = component_solver_test_host(server.uri(), "component-solver-cache-admission");
        let connection = host
            .http(component_solver_request(connection_url, Vec::new()))
            .await
            .expect("connection validation should replay its origin response");
        let search = host
            .http(component_solver_request(search_url, Vec::new()))
            .await
            .expect("the challenged search should invoke the solver");

        assert_eq!(connection.body.as_ref(), b"connection origin");
        assert_eq!(search.body.as_ref(), b"search origin");
        assert_eq!(
            server
                .received_requests()
                .await
                .expect("recorded requests")
                .len(),
            4,
            "a user-agent-only connection response must not seed the origin cache"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_recovers_a_challenged_cached_session_in_the_same_request() {
        use wiremock::matchers::{body_json, header, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = format!("{}/search", server.uri());
        let proxy_id = "component-solver-stale-cache-recovery";
        let stale_solution = solver::ChallengeSolverSolution {
            url: Some(target_url.clone()),
            status: Some(200),
            cookies: Some(vec![serde_json::json!({
                "name": "clearance",
                "value": "stale",
            })]),
            user_agent: Some("stale-agent".to_string()),
            headers: None,
            response: None,
        };
        solver::SolvedSessionCache::shared().store_solution(proxy_id, &target_url, &stale_solution);

        Mock::given(method("GET"))
            .and(path("/search"))
            .and(header("user-agent", "stale-agent"))
            .and(header("cookie", "clearance=stale"))
            .respond_with(
                ResponseTemplate::new(403)
                    .insert_header("content-type", "text/html")
                    .set_body_string("<html><title>Just a moment</title><div>cf-chl</div></html>"),
            )
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60_000,
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": target_url,
                    "status": 200,
                    "headers": {},
                    "cookies": [{"name": "clearance", "value": "fresh"}],
                    "userAgent": "fresh-agent",
                    "response": "fresh solver response",
                },
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .and(header("user-agent", "fresh-agent"))
            .and(header("cookie", "clearance=fresh"))
            .respond_with(ResponseTemplate::new(200).set_body_string("fresh origin response"))
            .expect(2)
            .mount(&server)
            .await;

        let host = component_solver_test_host(server.uri(), proxy_id);
        let recovered = host
            .http(component_solver_request(target_url.clone(), Vec::new()))
            .await
            .expect("a stale cache entry should recover within the same request");
        let cached = host
            .http(component_solver_request(target_url, Vec::new()))
            .await
            .expect("the refreshed clearance should be cached");

        assert_eq!(recovered.status, 200);
        assert_eq!(recovered.body.as_ref(), b"fresh origin response");
        assert_eq!(cached.status, 200);
        assert_eq!(cached.body.as_ref(), b"fresh origin response");
        assert_eq!(
            server
                .received_requests()
                .await
                .expect("recorded requests")
                .len(),
            4,
            "recovery should perform one stale attempt, one solve, one replay, and one cached request"
        );
    }

    /// Answers the solve call only after spending the whole operation budget,
    /// by moving the host's shared deadline to the moment the solver replies.
    struct SolverSpendsOperationBudget {
        host: ComponentHost,
        body: serde_json::Value,
    }

    impl wiremock::Respond for SolverSpendsOperationBudget {
        fn respond(&self, _request: &wiremock::Request) -> wiremock::ResponseTemplate {
            *self
                .host
                .inner
                .operation_deadline
                .lock()
                .expect("operation deadline lock") = Instant::now();
            wiremock::ResponseTemplate::new(200).set_body_json(self.body.clone())
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_shares_one_deadline_across_solver_and_clearance_replay() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = format!("{}/search", server.uri());
        let host = component_solver_test_host(server.uri(), "component-solver-shared-deadline");
        Mock::given(method("POST"))
            .and(path("/v1"))
            .respond_with(SolverSpendsOperationBudget {
                host: host.clone(),
                body: serde_json::json!({
                    "status": "ok",
                    "solution": {
                        "url": target_url,
                        "status": 200,
                        "headers": {},
                        "cookies": [{"name": "clearance", "value": "solved"}],
                        "userAgent": "solver-test",
                        "response": "<html><body>solver response</body></html>",
                    },
                }),
            })
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .respond_with(ResponseTemplate::new(200).set_body_string("origin response"))
            .mount(&server)
            .await;

        let error = host
            .http(component_solver_request(target_url.clone(), Vec::new()))
            .await
            .expect_err("the replay must use only the solver operation's remaining budget");

        assert_eq!(error, TransportError::Timeout);
        let requests = server.received_requests().await.expect("recorded requests");
        assert!(
            requests
                .iter()
                .all(|request| request.url.path() != "/search"),
            "a spent operation budget must stop the clearance replay before it is sent"
        );

        let solver_request = server
            .received_requests()
            .await
            .expect("recorded requests")
            .into_iter()
            .find(|request| request.url.path() == "/v1")
            .expect("the solver command should be sent to /v1");
        assert_eq!(solver_request.method.as_str(), "POST");
        let solver_command: serde_json::Value = serde_json::from_slice(&solver_request.body)
            .expect("the solver command should contain JSON");
        assert_eq!(
            solver_command,
            serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60_000,
            })
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_keeps_terminal_solver_response_without_retry_headers() {
        use wiremock::matchers::{body_json, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = format!("{}/search", server.uri());
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60_000,
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": target_url,
                    "status": 200,
                    "headers": {"content-type": "application/rss+xml"},
                    "cookies": [],
                    "response": "<rss>terminal-solver-response</rss>",
                },
            })))
            .expect(1)
            .mount(&server)
            .await;

        let host = component_solver_test_host(server.uri(), "component-solver-terminal-response");
        let response = host
            .http(component_solver_request(target_url, Vec::new()))
            .await
            .expect("terminal solver response should remain supported");

        assert_eq!(response.status, 200);
        assert_eq!(
            response.body.as_ref(),
            b"<rss>terminal-solver-response</rss>"
        );
        assert_eq!(
            server
                .received_requests()
                .await
                .expect("recorded requests")
                .len(),
            1,
            "a terminal solver response without replay headers must not hit the origin"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_does_not_cache_a_replayed_challenge() {
        use wiremock::matchers::{body_json, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = format!("{}/search", server.uri());
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60_000,
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": target_url,
                    "status": 200,
                    "headers": {},
                    "cookies": [{"name": "clearance", "value": "stale"}],
                    "userAgent": "solver-test",
                    "response": "<html><body>solver response</body></html>",
                },
            })))
            .expect(2)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .respond_with(
                ResponseTemplate::new(403)
                    .insert_header("content-type", "text/html")
                    .set_body_string("<html><title>Just a moment</title><div>cf-chl</div></html>"),
            )
            .expect(2)
            .mount(&server)
            .await;

        let host = component_solver_test_host(server.uri(), "component-solver-stale-clearance");
        let first = host
            .http(component_solver_request(target_url.clone(), Vec::new()))
            .await
            .expect("stale clearance response should be returned to the guest");
        let second = host
            .http(component_solver_request(target_url, Vec::new()))
            .await
            .expect("stale clearance must invoke the solver again");

        assert_eq!(first.status, 403);
        assert_eq!(second.status, 403);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_preserves_replayed_origin_rate_limits() {
        use wiremock::matchers::{body_json, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = format!("{}/search", server.uri());
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60_000,
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": target_url,
                    "status": 200,
                    "headers": {},
                    "cookies": [{"name": "clearance", "value": "solved"}],
                    "userAgent": "solver-test",
                    "response": "<html><body><pre>rate limited</pre></body></html>",
                },
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("retry-after", "120")
                    .set_body_string("Request limit reached"),
            )
            .expect(1)
            .mount(&server)
            .await;

        let host = component_solver_test_host(server.uri(), "component-solver-rate-limit");
        let response = host
            .http(component_solver_request(target_url, Vec::new()))
            .await
            .expect("origin rate limit should be returned to the guest");

        assert_eq!(response.status, 429);
        assert_eq!(response.body.as_ref(), b"Request limit reached");
        assert!(response.headers.iter().any(|header| {
            header.name.eq_ignore_ascii_case("retry-after") && header.value == "120"
        }));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn component_http_preserves_replayed_origin_failures() {
        use wiremock::matchers::{body_json, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        let target_url = format!("{}/search", server.uri());
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": target_url,
                "maxTimeout": 60_000,
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": target_url,
                    "status": 200,
                    "headers": {},
                    "cookies": [{"name": "clearance", "value": "solved"}],
                    "userAgent": "solver-test",
                    "response": "<html><body><pre>upstream failure</pre></body></html>",
                },
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .respond_with(ResponseTemplate::new(502).set_body_string("origin unavailable"))
            .expect(1)
            .mount(&server)
            .await;

        let host = component_solver_test_host(server.uri(), "component-solver-origin-failure");
        let response = host
            .http(component_solver_request(target_url, Vec::new()))
            .await
            .expect("origin failure should be returned to the guest");

        assert_eq!(response.status, 502);
        assert_eq!(response.body.as_ref(), b"origin unavailable");
    }
}
