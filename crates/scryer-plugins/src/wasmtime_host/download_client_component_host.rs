//! Host for download-client components.
//!
//! The subtitle host is this file's template, and the difference between them
//! is only which family package the world comes from: both import the shared
//! `scryer:host/services@1.0.0` interface and both carry the SDK's
//! [`PluginCommandRequest`]/[`PluginCommandResponse`] JSON envelope on
//! `process`. A download client needs *config, plugin state, HTTP and
//! host-owned archive extraction*, which [`HostServices`] already implements
//! once, so this host binds `host-call` straight to that service layer.
//!
//! Plugin state is what makes the shared service layer load-bearing for this
//! family rather than merely available: the guest instance is dropped after
//! every `process` call, so a client that authenticates once keeps its session
//! cookie in the host's state map. The [`HostServices`] handed to
//! [`process_download_client_component`] belongs to the configured client, not
//! to the invocation, so the cookie outlives the instance that stored it.
//!
//! Instance-per-request: one `process` call
//! per plugin invocation, then the whole `Store` is dropped. The only folders
//! this family is given are the ones a client's own settings name, for a
//! plugin whose descriptor asks for them (see
//! `download_client_adapter::client_folder_grants`); every other client gets
//! none.
//!
//! # Two contracts on one linker
//!
//! This host serves both `scryer:download-client/download-client@1.0.0` and
//! `@1.1.0`, the way the subtitle host serves its two. What an artifact imports
//! decides which one it speaks, and a 1.0 client runs as it did before. 1.1
//! adds the typed runtime import and the `payload` interface: the torrent or
//! NZB of an add stays on the host, and the guest names the place in a request
//! body where it goes. Both HTTP doors of 1.1 end in
//! [`HostServices`], so allowed hosts, the assigned proxy, redirects and the
//! invocation's deadline are applied by the same code as for 1.0.

use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use scryer_application::{AppError, AppResult};
use scryer_plugin_sdk::PluginDescriptor;
use scryer_plugin_sdk::command::{PluginCommandRequest, PluginCommandResponse};
use tracing::Instrument;
use wasmtime::component::{Component, HasSelf, Linker, ResourceTable};
use wasmtime::{Engine, Store};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

use crate::runtime_backing::PluginInstanceSpec;
use crate::wasmtime_host::error::ComponentLoadError;
use crate::wasmtime_host::family_component_host::{
    DESCRIBE_TIMEOUT, HostCallError, HostCallFailure, stderr_suffix, tail_of,
};
use crate::wasmtime_host::held_payload::{
    ComposedHead, ComposedHttpError, GuestBodyPart, HeldPayloads,
};
use crate::wasmtime_host::host_call_wire::{GuestHttpRequest, GuestHttpResponse};
use crate::wasmtime_host::host_services::HostServices;
use crate::wasmtime_host::module_cache::CompiledModule;
use crate::wasmtime_host::sandbox::{self, HostLimits, PreparedComponentSandbox};
use crate::wasmtime_host::wasi::{self, WasiGenerations};
use crate::wasmtime_host::{engine, error, family_component_host, module_cache};

mod contract_v1_0 {
    wasmtime::component::bindgen!({
        world: "scryer:download-client/download-client@1.0.0",
        // Two packages, two paths, host package first — the layout the subtitle
        // world established so `import scryer:host/services@1.0.0` resolves
        // against one canonical copy of `scryer:host` with no `deps/`
        // duplicates and no symlinks to keep in sync.
        path: ["wit/host-v1.0.0", "wit/download-client-v1.0.0"],
        // The WIT signature stays synchronous so a guest needs no async runtime
        // to call it, while the host implementation may await: the service
        // layer reaches HTTP and archive extraction.
        imports: { default: async },
        exports: { default: async },
    });
}

mod contract_v1_1 {
    wasmtime::component::bindgen!({
        world: "scryer:download-client/download-client@1.1.0",
        path: [
            "wit/host-v1.0.0",
            "wit/runtime-v1.0.0",
            "wit/download-client-v1.1.0",
        ],
        imports: { default: async },
        exports: { default: async },
    });
}

use self::contract_v1_0::InvocationError;
use self::contract_v1_0::scryer::host::services::{Host as ServicesHost, HostError};

/// Identifying context for one download-client component invocation.
pub(crate) struct DownloadClientComponentInvocation<'a> {
    pub(crate) plugin_id: &'a str,
    pub(crate) plugin_version: &'a str,
    pub(crate) operation: &'a str,
}

/// Compile-and-link validation for a download-client component artifact,
/// mirroring `validate_subtitle_component`.
pub(crate) fn validate_download_client_component(wasm: &[u8]) -> Result<(), ComponentLoadError> {
    DownloadClientComponentRuntime::new(engine::shared_async_engine(), wasm).map(|_| ())
}

/// Store data for one download-client component invocation.
pub(crate) struct DownloadClientComponentCtx {
    table: ResourceTable,
    wasi: WasiCtx,
    limits: HostLimits,
    host_services: HostServices,
    /// The zero of the monotonic clock this instance reports to the guest.
    clock_origin: Instant,
    /// When this invocation must be finished, on the same timebase.
    deadline: Instant,
    /// Holds the torrent or NZB of the add this instance serves, and nothing
    /// else.
    payloads: HeldPayloads,
    payload: Option<u32>,
}

impl WasiView for DownloadClientComponentCtx {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl ServicesHost for DownloadClientComponentCtx {
    /// The shared host import, backed by the client's own [`HostServices`].
    ///
    /// The service layer is synchronous and can block — `ArchiveExtract` drives
    /// a nested extractor invocation through a runtime handle — so it runs on
    /// the blocking pool rather than on this async worker. A `HostServices` is
    /// a cheap `Arc` clone, so the move costs nothing and the state map stays shared.
    async fn host_call(&mut self, request: Vec<u8>) -> Result<Vec<u8>, HostError> {
        match family_component_host::dispatch_host_call(&self.host_services, request).await {
            Ok(response) => Ok(response),
            Err(HostCallError::Service { failure, error }) => {
                tracing::debug!(
                    target: "scryer_plugins::download_client",
                    error = error.as_str(),
                    "download client component host-call failed",
                );
                Err(match failure {
                    HostCallFailure::InvalidRequest => HostError::InvalidRequest,
                    HostCallFailure::Failed => HostError::Failed,
                })
            }
            Err(HostCallError::Task(error)) => {
                tracing::debug!(
                    target: "scryer_plugins::download_client",
                    error = %error,
                    "download client component host-call task failed",
                );
                Err(HostError::Failed)
            }
        }
    }
}

/// The typed runtime import of contract 1.1, answered from the same
/// [`HostServices`] as the encoded door.
impl contract_v1_1::scryer::runtime::host::Host for DownloadClientComponentCtx {
    async fn monotonic_now_ms(&mut self) -> u64 {
        self.clock_origin
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    async fn operation_deadline_monotonic_ms(&mut self) -> u64 {
        self.deadline
            .saturating_duration_since(self.clock_origin)
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    async fn wall_now_ms(&mut self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    async fn config_get(&mut self, key: String) -> Option<String> {
        self.host_services.config_get(&key)
    }

    /// Profiles are an indexer concept: a download client has none.
    async fn provider_profile(&mut self) -> Option<Vec<u8>> {
        None
    }

    async fn state_get(&mut self, key: String) -> Option<Vec<u8>> {
        self.host_services.state_get(&key)
    }

    async fn state_cas(
        &mut self,
        key: String,
        expected: Option<Vec<u8>>,
        replacement: Option<Vec<u8>>,
    ) -> bool {
        self.host_services.state_cas(key, expected, replacement)
    }

    async fn log(
        &mut self,
        level: contract_v1_1::scryer::runtime::host::LogLevel,
        message: String,
    ) {
        use contract_v1_1::scryer::runtime::host::LogLevel;

        match level {
            LogLevel::Trace => {
                tracing::trace!(target: "scryer_plugins::download_client", "{message}")
            }
            LogLevel::Debug => {
                tracing::debug!(target: "scryer_plugins::download_client", "{message}")
            }
            LogLevel::Info => {
                tracing::info!(target: "scryer_plugins::download_client", "{message}")
            }
            LogLevel::Warn => {
                tracing::warn!(target: "scryer_plugins::download_client", "{message}")
            }
            LogLevel::Error => {
                tracing::error!(target: "scryer_plugins::download_client", "{message}")
            }
        }
    }
}

impl contract_v1_1::scryer::runtime::host::HostWithStore<DownloadClientComponentCtx>
    for HasSelf<DownloadClientComponentCtx>
{
    /// One HTTP request through the service layer the encoded door uses.
    async fn http(
        accessor: &wasmtime::component::Accessor<DownloadClientComponentCtx, Self>,
        request: contract_v1_1::scryer::runtime::host::HttpRequest,
    ) -> Result<
        contract_v1_1::scryer::runtime::host::HttpResponse,
        contract_v1_1::scryer::runtime::host::TransportError,
    > {
        let host_services = accessor.with(|mut access| access.get().host_services.clone());
        let response = family_component_host::dispatch_http_request(
            &host_services,
            GuestHttpRequest {
                url: request.url,
                method: Some(request.method),
                headers: request
                    .headers
                    .into_iter()
                    .map(|header| (header.name, header.value))
                    .collect(),
                body: request.body.into(),
            },
        )
        .await
        .map_err(http_transport_error)?;
        Ok(http_response(response))
    }

    /// A sleep that cannot outlive the invocation.
    async fn sleep(
        accessor: &wasmtime::component::Accessor<DownloadClientComponentCtx, Self>,
        duration_ms: u64,
    ) {
        let deadline = accessor.with(|mut access| access.get().deadline);
        let remaining = deadline.saturating_duration_since(Instant::now());
        tokio::time::sleep(Duration::from_millis(duration_ms).min(remaining)).await;
    }
}

/// The payload held for this command, and requests that carry it.
impl contract_v1_1::scryer::download_client::payload::Host for DownloadClientComponentCtx {
    async fn info(
        &mut self,
    ) -> Option<contract_v1_1::scryer::download_client::payload::PayloadInfo> {
        let length = self.payloads.length(self.payload?).ok()?;
        Some(
            contract_v1_1::scryer::download_client::payload::PayloadInfo {
                length: length as u64,
            },
        )
    }

    async fn read(&mut self, offset: u64, length: u32) -> Vec<u8> {
        self.payload
            .and_then(|payload| self.payloads.read(payload, offset, length).ok())
            .unwrap_or_default()
    }
}

impl contract_v1_1::scryer::download_client::payload::HostWithStore<DownloadClientComponentCtx>
    for HasSelf<DownloadClientComponentCtx>
{
    async fn http(
        accessor: &wasmtime::component::Accessor<DownloadClientComponentCtx, Self>,
        head: contract_v1_1::scryer::download_client::payload::HttpHead,
        body: Vec<contract_v1_1::scryer::download_client::payload::Part>,
    ) -> Result<
        contract_v1_1::scryer::runtime::host::HttpResponse,
        contract_v1_1::scryer::download_client::payload::HttpError,
    > {
        use contract_v1_1::scryer::download_client::payload::{HttpError, Part};

        let (host_services, payloads, payload) = accessor.with(|mut access| {
            let ctx = access.get();
            (ctx.host_services.clone(), ctx.payloads.clone(), ctx.payload)
        });
        let parts = body
            .into_iter()
            .map(|part| match part {
                Part::Bytes(bytes) => Ok(GuestBodyPart::Bytes(bytes)),
                Part::Payload => payload
                    .map(GuestBodyPart::Payload)
                    .ok_or(HttpError::NoPayload),
                Part::PayloadBase64 => payload
                    .map(GuestBodyPart::PayloadBase64)
                    .ok_or(HttpError::NoPayload),
            })
            .collect::<Result<_, _>>()?;
        family_component_host::dispatch_composed_http_request(
            &host_services,
            &payloads,
            ComposedHead {
                method: head.method,
                url: head.url,
                headers: head
                    .headers
                    .into_iter()
                    .map(|header| (header.name, header.value))
                    .collect(),
            },
            parts,
            HostServices::send_http,
        )
        .await
        .map(http_response)
        .map_err(|error| match error {
            ComposedHttpError::Payload(_) => HttpError::NoPayload,
            ComposedHttpError::RepeatedPayload => HttpError::RepeatedPayload,
            ComposedHttpError::PartsTooLarge { .. } => HttpError::PartsTooLarge,
            ComposedHttpError::Transport(kind) => HttpError::Transport(http_transport_error(kind)),
        })
    }
}

/// The response as both HTTP doors of this world return it. The body is moved.
fn http_response(
    response: GuestHttpResponse,
) -> contract_v1_1::scryer::runtime::host::HttpResponse {
    contract_v1_1::scryer::runtime::host::HttpResponse {
        status: response.status,
        headers: response
            .headers
            .into_iter()
            .map(|(name, value)| contract_v1_1::scryer::runtime::host::Header { name, value })
            .collect(),
        body: response.body.into(),
    }
}

/// Map the host-owned HTTP failure fact into this world's generated enum.
fn http_transport_error(
    kind: crate::plugin_http_host::HostHttpErrorKind,
) -> contract_v1_1::scryer::runtime::host::TransportError {
    use crate::plugin_http_host::HostHttpErrorKind;
    use contract_v1_1::scryer::runtime::host::TransportError;
    match kind {
        HostHttpErrorKind::ForbiddenOrigin => TransportError::ForbiddenOrigin,
        // Sending the same request again cannot help.
        HostHttpErrorKind::InvalidRequest | HostHttpErrorKind::RequestTooLarge => {
            TransportError::InvalidRequest
        }
        HostHttpErrorKind::Timeout => TransportError::Timeout,
        HostHttpErrorKind::ResponseTooLarge => TransportError::ResponseTooLarge,
        HostHttpErrorKind::Cancelled | HostHttpErrorKind::QuotaRefused => TransportError::Cancelled,
        HostHttpErrorKind::Capacity => TransportError::Capacity,
        // Nothing is wrong with the request; the route or the server may change.
        HostHttpErrorKind::Transport
        | HostHttpErrorKind::RouteUnavailable
        | HostHttpErrorKind::RedirectFailed => TransportError::Transport,
    }
}

/// Which revision of the download-client world an artifact implements.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DownloadClientContractVersion {
    V1_0,
    V1_1,
}

impl DownloadClientContractVersion {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::V1_0 => "scryer:download-client/download-client@1.0.0",
            Self::V1_1 => "scryer:download-client/download-client@1.1.0",
        }
    }
}

enum DownloadClientInstancePre {
    V1_0(contract_v1_0::DownloadClientPre<DownloadClientComponentCtx>),
    V1_1(contract_v1_1::DownloadClientPre<DownloadClientComponentCtx>),
}

enum DownloadClientPlugin {
    V1_0(contract_v1_0::DownloadClient),
    V1_1(contract_v1_1::DownloadClient),
}

/// The imports only a 1.1 client names. Either one is enough: a guest that
/// never touches one of them does not import it. The exports cannot tell the
/// revisions apart, because the type check accepts a sync or an async lift of
/// `process` for both.
const V1_1_IMPORTS: [&str; 2] = [
    "scryer:runtime/host@1.0.0",
    "scryer:download-client/payload@1.1.0",
];

fn declared_contract(engine: &Engine, component: &Component) -> DownloadClientContractVersion {
    if component
        .component_type()
        .imports(engine)
        .any(|(name, _)| V1_1_IMPORTS.contains(&name))
    {
        DownloadClientContractVersion::V1_1
    } else {
        DownloadClientContractVersion::V1_0
    }
}

/// A compiled download-client component plus its pre-instantiated world
/// binding.
pub(crate) struct DownloadClientComponentRuntime {
    module: Arc<CompiledModule>,
    instance_pre: DownloadClientInstancePre,
}

impl DownloadClientComponentRuntime {
    /// The runtime for `wasm`, linked once per cached module and shared by
    /// every invocation of the same bytes. Each invocation still builds its own
    /// `Store` in [`Self::instantiate`], so nothing a guest does outlives it.
    pub(crate) fn new(engine: &Engine, wasm: &[u8]) -> Result<Arc<Self>, ComponentLoadError> {
        let (module, runtime) = module_cache::binding_for(
            module_cache::ModuleFlavor::DownloadClient,
            wasm,
            |module| Self::link(engine, Arc::clone(module)),
        )?;
        if !Engine::same(module.component.engine(), engine) {
            return Err(
                "download client component cache returned an artifact for a different engine"
                    .into(),
            );
        }
        Ok(runtime)
    }

    fn link(engine: &Engine, module: Arc<CompiledModule>) -> Result<Self, ComponentLoadError> {
        if !Engine::same(module.component.engine(), engine) {
            return Err(
                "download client component cache returned an artifact for a different engine"
                    .into(),
            );
        }
        let mut linker = Linker::new(engine);
        wasi::add_to_linker(module.wasi, &mut linker)?;
        // Both contracts import `scryer:host/services@1.0.0`, which can be
        // registered once: through the 1.0 world, whose only import it is. The
        // two interfaces 1.1 adds go on top, and a 1.0 client never names them.
        contract_v1_0::DownloadClient::add_to_linker::<
            DownloadClientComponentCtx,
            HasSelf<DownloadClientComponentCtx>,
        >(&mut linker, |ctx| ctx)
        .map_err(|error| format!("failed to register download client component host: {error:#}"))?;
        contract_v1_1::scryer::runtime::host::add_to_linker::<
            DownloadClientComponentCtx,
            HasSelf<DownloadClientComponentCtx>,
        >(&mut linker, |ctx| ctx)
        .map_err(|error| format!("failed to register download client runtime host: {error:#}"))?;
        contract_v1_1::scryer::download_client::payload::add_to_linker::<
            DownloadClientComponentCtx,
            HasSelf<DownloadClientComponentCtx>,
        >(&mut linker, |ctx| ctx)
        .map_err(|error| format!("failed to register download client payload host: {error:#}"))?;
        let raw_instance_pre = linker.instantiate_pre(&module.component).map_err(|error| {
            format!("failed to preinstantiate download client component: {error:#}")
        })?;
        let declared = declared_contract(engine, &module.component);
        let instance_pre = match declared {
            DownloadClientContractVersion::V1_0 => {
                contract_v1_0::DownloadClientPre::new(raw_instance_pre)
                    .map(DownloadClientInstancePre::V1_0)
            }
            DownloadClientContractVersion::V1_1 => {
                contract_v1_1::DownloadClientPre::new(raw_instance_pre)
                    .map(DownloadClientInstancePre::V1_1)
            }
        }
        .map_err(|error| {
            format!(
                "download client component exports do not match {}: {error:#}",
                declared.as_str()
            )
        })?;
        Ok(Self {
            module,
            instance_pre,
        })
    }

    /// The WASI generations the component imports.
    fn wasi_generations(&self) -> WasiGenerations {
        self.module.wasi
    }

    /// Which revision of the world this artifact speaks.
    pub(crate) const fn contract_version(&self) -> DownloadClientContractVersion {
        match &self.instance_pre {
            DownloadClientInstancePre::V1_0(_) => DownloadClientContractVersion::V1_0,
            DownloadClientInstancePre::V1_1(_) => DownloadClientContractVersion::V1_1,
        }
    }

    async fn instantiate(
        &self,
        wasi: WasiCtx,
        host_services: HostServices,
        payload: Option<Bytes>,
        memory_max_bytes: Option<usize>,
        timeout: Duration,
    ) -> Result<(Store<DownloadClientComponentCtx>, DownloadClientPlugin), wasmtime::Error> {
        let clock_origin = Instant::now();
        let payloads = HeldPayloads::open(payload.as_ref().map_or(0, Bytes::len));
        let payload = payload.and_then(|payload| payloads.supply(payload).ok());
        let mut store = Store::new(
            self.module.component.engine(),
            DownloadClientComponentCtx {
                table: ResourceTable::new(),
                wasi,
                limits: HostLimits::new(memory_max_bytes),
                host_services,
                clock_origin,
                deadline: clock_origin + timeout,
                payloads,
                payload,
            },
        );
        store.limiter(|ctx: &mut DownloadClientComponentCtx| &mut ctx.limits);
        store.set_epoch_deadline(engine::deadline_ticks(timeout));
        let generations = self.wasi_generations();
        let plugin = match &self.instance_pre {
            DownloadClientInstancePre::V1_0(instance_pre) => {
                wasi::run_guest(generations, instance_pre.instantiate_async(&mut store))
                    .await
                    .map(DownloadClientPlugin::V1_0)?
            }
            DownloadClientInstancePre::V1_1(instance_pre) => {
                wasi::run_guest(generations, instance_pre.instantiate_async(&mut store))
                    .await
                    .map(DownloadClientPlugin::V1_1)?
            }
        };
        Ok((store, plugin))
    }
}

/// Extract a descriptor from a download-client component through the world's
/// `describe` export.
///
/// The loader's descriptor path is synchronous while component guests run on
/// the async engine, so the call is driven on a private current-thread runtime
/// on its own thread — safe from inside a Tokio worker (no nested `block_on`)
/// and from a plain thread alike. Describe happens on install and reload, never
/// per invocation.
pub(crate) fn download_client_component_describe(
    wasm: &[u8],
) -> Result<PluginDescriptor, ComponentLoadError> {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|error| {
                        format!(
                            "failed to start download client component describe runtime: {error}"
                        )
                    })?;
                runtime.block_on(describe_async(wasm))
            })
            .join()
            .map_err(|_| "download client component describe thread panicked".to_string())?
    })
}

async fn describe_async(wasm: &[u8]) -> Result<PluginDescriptor, ComponentLoadError> {
    let runtime = DownloadClientComponentRuntime::new(engine::shared_async_engine(), wasm)?;
    let (wasi, stderr) = sandbox::build_component_describe_sandbox(runtime.wasi_generations());
    // Describe is a pure function of the artifact: no services, so a guest that
    // reaches for the host during describe is told `Unsupported` in-band rather
    // than being handed a configured client.
    let (mut store, plugin) = runtime
        .instantiate(wasi, HostServices::disabled(), None, None, DESCRIBE_TIMEOUT)
        .await
        .map_err(|error| {
            format!("failed to instantiate download client component for describe: {error:#}")
        })?;
    let descriptor_json = wasi::run_guest(
        runtime.wasi_generations(),
        call_describe(&mut store, &plugin),
    )
    .await
    .map_err(|error| {
        let denied = store.data().limits.memory_denied;
        let failure = error::classify_error(&error, denied);
        let stderr_tail = tail_of(&stderr);
        format!(
            "download client component describe failed ({:?}): {}{}",
            failure.kind,
            failure.detail,
            stderr_suffix(&stderr_tail)
        )
    })?;
    // Plugin-produced JSON: decoded with the tolerance plugins were built against.
    scryer_codec::json::legacy::from_slice::<PluginDescriptor>(&descriptor_json).map_err(|error| {
        format!(
            "download client component describe returned invalid PluginDescriptor JSON: {error}"
        )
        .into()
    })
}

/// Call `describe` on whichever contract the artifact speaks.
async fn call_describe(
    store: &mut Store<DownloadClientComponentCtx>,
    plugin: &DownloadClientPlugin,
) -> Result<Vec<u8>, wasmtime::Error> {
    match plugin {
        DownloadClientPlugin::V1_0(plugin) => plugin.call_describe(&mut *store).await,
        DownloadClientPlugin::V1_1(plugin) => plugin.call_describe(&mut *store).await,
    }
}

/// Call `process` on whichever contract the artifact speaks. 1.1 exports an
/// `async func`, driven by the store's concurrent scheduler; it takes the
/// request, where the synchronous export of 1.0 borrows it for the whole call.
async fn call_process(
    store: &mut Store<DownloadClientComponentCtx>,
    plugin: &DownloadClientPlugin,
    request: Vec<u8>,
) -> Result<Result<Vec<u8>, InvocationError>, wasmtime::Error> {
    match plugin {
        DownloadClientPlugin::V1_0(plugin) => plugin.call_process(&mut *store, &request).await,
        DownloadClientPlugin::V1_1(plugin) => store
            .run_concurrent(async move |accessor| plugin.call_process(accessor, request).await)
            .await?
            .map(|result| {
                result.map_err(|error| match error {
                    contract_v1_1::InvocationError::Failed => InvocationError::Failed,
                    contract_v1_1::InvocationError::Cancelled => InvocationError::Cancelled,
                    contract_v1_1::InvocationError::InvalidResponse => {
                        InvocationError::InvalidResponse
                    }
                })
            }),
    }
}

/// Compile (or reuse) the component off the async worker, with the same
/// preparation timeout the other component paths use.
async fn prepare_download_client_component(
    wasm: Arc<Vec<u8>>,
    timeout: Duration,
) -> Result<Arc<DownloadClientComponentRuntime>, ComponentLoadError> {
    let prepare = tokio::task::spawn_blocking(move || {
        DownloadClientComponentRuntime::new(engine::shared_async_engine(), &wasm)
    });
    match tokio::time::timeout(timeout, prepare).await {
        Ok(Ok(result)) => result,
        Ok(Err(error)) => {
            Err(format!("download client component preparation task failed: {error}").into())
        }
        Err(_) => Err(format!(
            "timed out waiting for download client component rehydration after {} ms",
            timeout.as_millis()
        )
        .into()),
    }
}

/// Instantiate the download-client component and run one command
/// request→response exchange.
///
/// `payload` is the torrent or NZB of an add whose request leaves the bytes
/// out, for a client that declares `host_held_payload`.
pub(crate) async fn process_download_client_component(
    spec: &PluginInstanceSpec,
    request: PluginCommandRequest,
    payload: Option<Bytes>,
    invocation: DownloadClientComponentInvocation<'_>,
) -> AppResult<PluginCommandResponse> {
    let span = tracing::info_span!(
        "download_client_plugin_invoke",
        plugin_id = invocation.plugin_id,
        plugin_version = invocation.plugin_version,
        operation = invocation.operation,
    );
    // The span instruments the future rather than an `enter()` guard held
    // across the awaits below: a guard that straddles an await is left behind
    // on whichever worker entered it once tokio moves the task, and that
    // worker then panics on the next span it opens.
    instrumented_download_client_component(spec, request, payload, invocation)
        .instrument(span)
        .await
}

async fn instrumented_download_client_component(
    spec: &PluginInstanceSpec,
    request: PluginCommandRequest,
    payload: Option<Bytes>,
    invocation: DownloadClientComponentInvocation<'_>,
) -> AppResult<PluginCommandResponse> {
    let started = Instant::now();
    let request_bytes = scryer_codec::json::to_vec(&request).map_err(|error| {
        AppError::Repository(format!(
            "failed to serialize download client plugin command: {error}"
        ))
    })?;
    let request_len = request_bytes.len();
    // The encoded copy is the one the guest reads; holding the typed one
    // beside it for the whole call would double a payload-bearing request.
    drop(request);

    let runtime = prepare_download_client_component(Arc::clone(&spec.wasm), spec.timeout)
        .await
        .map_err(|error| {
            error.into_app_error(&format!(
                "download client plugin {}@{}",
                invocation.plugin_id, invocation.plugin_version
            ))
        })?;

    // The guest would take an add without its bytes for a link.
    if payload.is_some() && runtime.contract_version() == DownloadClientContractVersion::V1_0 {
        let failure = error::protocol_failure(format!(
            "download client declares host_held_payload but implements {}",
            DownloadClientContractVersion::V1_0.as_str()
        ));
        return Err(finish_error(
            &invocation,
            spec.timeout,
            "",
            &failure,
            started,
            request_len,
        ));
    }

    let PreparedComponentSandbox {
        wasi,
        stdout: _stdout,
        stderr,
        _scratch,
    } = sandbox::prepare_component_sandbox(runtime.wasi_generations(), &spec.preopens).await?;

    let (mut store, plugin) = match runtime
        .instantiate(
            wasi,
            spec.host_services.for_invocation(spec.timeout),
            payload,
            spec.memory_max_bytes,
            spec.timeout,
        )
        .await
    {
        Ok(instantiated) => instantiated,
        Err(error) => {
            let failure = error::classify_error(&error, false);
            return Err(finish_error(
                &invocation,
                spec.timeout,
                &tail_of(&stderr),
                &failure,
                started,
                request_len,
            ));
        }
    };

    let call_result = wasi::run_guest(
        runtime.wasi_generations(),
        call_process(&mut store, &plugin, request_bytes),
    )
    .await;
    let denied = store.data().limits.memory_denied;
    let stderr_tail = tail_of(&stderr);

    if !stderr_tail.is_empty() {
        tracing::debug!(
            target: "scryer_plugins::download_client",
            plugin_id = invocation.plugin_id,
            stderr = stderr_tail.as_str(),
            "download client plugin stderr",
        );
    }

    let response_bytes = match call_result {
        Ok(Ok(response_bytes)) => response_bytes,
        Ok(Err(invocation_error)) => {
            let failure = error::protocol_failure(format!(
                "download client component reported {}",
                invocation_error_label(invocation_error)
            ));
            return Err(finish_error(
                &invocation,
                spec.timeout,
                &stderr_tail,
                &failure,
                started,
                request_len,
            ));
        }
        Err(error) => {
            let failure = error::classify_error(&error, denied);
            return Err(finish_error(
                &invocation,
                spec.timeout,
                &stderr_tail,
                &failure,
                started,
                request_len,
            ));
        }
    };

    if denied {
        let failure = error::classify_error(
            &wasmtime::Error::msg("guest exceeded the configured memory cap"),
            true,
        );
        return Err(finish_error(
            &invocation,
            spec.timeout,
            &stderr_tail,
            &failure,
            started,
            request_len,
        ));
    }

    // Plugin-produced JSON: decoded with the tolerance plugins were built against.
    let response: PluginCommandResponse =
        match scryer_codec::json::legacy::from_slice(&response_bytes) {
            Ok(response) => response,
            Err(error) => {
                let failure = error::protocol_failure(format!(
                    "download client component returned invalid PluginCommandResponse JSON: {error}"
                ));
                return Err(finish_error(
                    &invocation,
                    spec.timeout,
                    &stderr_tail,
                    &failure,
                    started,
                    request_len,
                ));
            }
        };

    if response.abi_version != scryer_plugin_sdk::command::COMMAND_ABI_VERSION {
        let failure = error::protocol_failure(format!(
            "download client component response used unsupported ABI version {}",
            response.abi_version
        ));
        return Err(finish_error(
            &invocation,
            spec.timeout,
            &stderr_tail,
            &failure,
            started,
            request_len,
        ));
    }

    tracing::debug!(
        target: "scryer_plugins::download_client",
        plugin_id = invocation.plugin_id,
        plugin_version = invocation.plugin_version,
        operation = invocation.operation,
        duration_ms = started.elapsed().as_millis() as u64,
        request_bytes = request_len,
        response_bytes = response_bytes.len(),
        disposition = "ok",
        "download client plugin invocation complete",
    );

    Ok(response)
}

const fn invocation_error_label(error: InvocationError) -> &'static str {
    match error {
        InvocationError::Failed => "failed",
        InvocationError::Cancelled => "cancelled",
        InvocationError::InvalidResponse => "invalid-response",
    }
}

fn finish_error(
    invocation: &DownloadClientComponentInvocation<'_>,
    budget: Duration,
    stderr_tail: &str,
    failure: &error::RunFailure,
    started: Instant,
    request_len: usize,
) -> AppError {
    tracing::debug!(
        target: "scryer_plugins::download_client",
        plugin_id = invocation.plugin_id,
        plugin_version = invocation.plugin_version,
        operation = invocation.operation,
        duration_ms = started.elapsed().as_millis() as u64,
        request_bytes = request_len,
        disposition = ?failure.kind,
        "download client plugin invocation failed",
    );
    error::to_app_error(
        failure,
        &error::InvocationContext {
            plugin_kind: error::PluginHostKind::DownloadClient,
            plugin_id: invocation.plugin_id,
            plugin_version: invocation.plugin_version,
            operation: invocation.operation,
            budget,
            stderr_tail,
        },
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::assert_matches;
    use std::collections::BTreeMap;

    use scryer_plugin_sdk::PluginResult;
    use scryer_plugin_sdk::command::{
        PluginCommand, PluginCommandResult, PluginDownloadClientCommand,
        PluginDownloadClientCommandResult,
    };
    use scryer_plugin_sdk::host::{
        PluginHostRequest, PluginHostResponse, PluginStateGetRequest, PluginStateGetResponse,
        PluginStateSetRequest,
    };

    /// Guest memory layout for the hand-built fixture component below.
    const DESCRIPTOR_PTR: usize = 0;
    const OK_RESPONSE_PTR: usize = 8192;
    const FAIL_RESPONSE_PTR: usize = 12288;
    const STATE_SET_REQUEST_PTR: usize = 16384;
    const STATE_GET_REQUEST_PTR: usize = 20480;
    const EXPECTED_RESPONSE_PTR: usize = 24576;
    const DESCRIBE_RETURN_PTR: usize = 25600;
    const PROCESS_RETURN_PTR: usize = 25616;
    const HOST_RETURN_PTR: usize = 25632;

    /// The state key/value the fixture round-trips through `host-call`. This is
    /// the cookie-persistence path in miniature: the value exists only in the
    /// host's `HostServices` state map, so a guest can only produce the expected
    /// response bytes by actually reaching the service layer.
    const FIXTURE_STATE_KEY: &str = "session_cookie";
    pub(crate) const FIXTURE_STATE_VALUE: &str = "fixture-session-cookie";

    /// WAT data-string escaping: every byte as `\xx`.
    fn wat_bytes(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("\\{byte:02x}")).collect()
    }

    fn state_set_request_bytes() -> Vec<u8> {
        postcard::to_allocvec(&PluginHostRequest::StateSet(PluginStateSetRequest {
            key: FIXTURE_STATE_KEY.to_string(),
            value: FIXTURE_STATE_VALUE.as_bytes().to_vec(),
        }))
        .expect("fixture state-set request must encode")
    }

    fn state_get_request_bytes() -> Vec<u8> {
        postcard::to_allocvec(&PluginHostRequest::StateGet(PluginStateGetRequest {
            key: FIXTURE_STATE_KEY.to_string(),
        }))
        .expect("fixture state-get request must encode")
    }

    fn expected_state_get_response_bytes() -> Vec<u8> {
        postcard::to_allocvec(&PluginHostResponse::StateGet(PluginResult::Ok(
            PluginStateGetResponse {
                value: Some(FIXTURE_STATE_VALUE.as_bytes().to_vec()),
            },
        )))
        .expect("fixture state-get response must encode")
    }

    fn download_client_descriptor_json() -> String {
        let descriptor = PluginDescriptor {
            settings: Vec::new(),
            id: "fixture-download-client".to_string(),
            name: "Fixture Download Client".to_string(),
            version: "1.0.0".to_string(),
            sdk_version: scryer_plugin_sdk::SDK_VERSION.to_string(),
            sdk_constraint: scryer_plugin_sdk::current_sdk_constraint(),
            socket_permissions: Vec::new(),
            provider: scryer_plugin_sdk::ProviderDescriptor::DownloadClient(
                scryer_plugin_sdk::DownloadClientDescriptor {
                    provider_type: "fixture-download-client".to_string(),
                    provider_aliases: Vec::new(),
                    config_fields: Vec::new(),
                    default_base_url: None,
                    allowed_hosts: Vec::new(),
                    accepted_inputs: Vec::new(),
                    isolation_modes: Vec::new(),
                    capabilities: scryer_plugin_sdk::DownloadClientCapabilities::default(),
                },
            ),
        };
        serde_json::to_string(&descriptor).expect("fixture descriptor must serialize")
    }

    /// The document the guest returns once the state round trip verified.
    fn ok_response_json() -> String {
        serde_json::to_string(&PluginCommandResponse::new(
            PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::TestConnection(
                // The evidence: the guest names the value it could only have
                // read back out of the host's own state map.
                PluginResult::Ok(format!("host-call:{FIXTURE_STATE_VALUE}")),
            )),
        ))
        .expect("fixture ok response must serialize")
    }

    /// The document the guest returns when the round trip did NOT verify.
    fn fail_response_json() -> String {
        serde_json::to_string(&PluginCommandResponse::new(
            PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::TestConnection(
                PluginResult::Err(scryer_plugin_sdk::PluginError {
                    code: scryer_plugin_sdk::PluginErrorCode::Permanent,
                    public_message: "shared host-call binding mismatch".to_string(),
                    debug_message: None,
                    retry_after_seconds: None,
                    details: None,
                }),
            )),
        ))
        .expect("fixture fail response must serialize")
    }

    /// A minimal but real `scryer:download-client/download-client@1.0.0`
    /// component.
    ///
    /// `describe` returns a static descriptor document. `process` gates its
    /// response on facts that only a correctly wired host can make true: the
    /// request bytes arrived as JSON (first byte is `{`), and a
    /// `scryer:host/services@1.0.0` `StateGet` came back byte-for-byte equal to
    /// the postcard `PluginHostResponse` the service layer must produce for the
    /// value this family persists between invocations. When `state_set` is on
    /// the guest writes that value itself first, which is the within-invocation
    /// round trip; when it is off the guest only reads, which is how the
    /// cross-invocation persistence of a session cookie becomes observable. It
    /// answers with the ok document when the comparison holds and the failure
    /// document otherwise, so the assertion is about the shared binding, not
    /// about a trap.
    fn fixture_component_wat(
        descriptor_json: &str,
        ok_json: &str,
        fail_json: &str,
        state_set_request: &[u8],
        state_get_request: &[u8],
        expected_response: &[u8],
        state_set: bool,
    ) -> String {
        let set_call = if state_set {
            format!(
                r#"      (call $host_call
        (i32.const {set_ptr}) (i32.const {set_len}) (i32.const {host_ret}))
      (if (i32.ne (i32.load8_u (i32.const {host_ret})) (i32.const 0))
        (then (return (call $fail))))"#,
                set_ptr = STATE_SET_REQUEST_PTR,
                set_len = state_set_request.len(),
                host_ret = HOST_RETURN_PTR,
            )
        } else {
            "      ;; read-only guest: no state is written before the read-back".to_string()
        };

        format!(
            r#"(component
  (import "scryer:host/services@1.0.0" (instance $host
    (type (enum "invalid-request" "failed"))
    (export "host-error" (type (eq 0)))
    (export "host-call" (func
      (param "request" (list u8))
      (result (result (list u8) (error 1)))))
  ))

  (type $ie (enum "failed" "cancelled" "invalid-response"))
  (export $ieX "invocation-error" (type $ie))
  (type $describe-ty (func (result (list u8))))
  (type $process-ty (func (param "request" (list u8))
    (result (result (list u8) (error $ieX)))))

  (core module $libc
    (memory (export "memory") 2)
    (global $bump (mut i32) (i32.const 32768))
    (func (export "cabi_realloc") (param i32 i32 i32 i32) (result i32)
      (local $ptr i32)
      (global.set $bump
        (i32.and (i32.add (global.get $bump) (i32.const 7)) (i32.const -8)))
      (local.set $ptr (global.get $bump))
      (global.set $bump (i32.add (global.get $bump) (local.get 3)))
      (local.get $ptr))
  )
  (core instance $libci (instantiate $libc))
  (alias core export $libci "memory" (core memory $mem))
  (alias core export $libci "cabi_realloc" (core func $realloc))

  (core func $host_call_low
    (canon lower (func $host "host-call") (memory $mem) (realloc $realloc)))

  (core module $main
    (import "libc" "memory" (memory 2))
    (import "host" "call" (func $host_call (param i32 i32 i32)))
    (data (i32.const {descriptor_ptr}) "{descriptor}")
    (data (i32.const {ok_ptr}) "{ok}")
    (data (i32.const {fail_ptr}) "{fail}")
    (data (i32.const {set_ptr}) "{set_req}")
    (data (i32.const {get_ptr}) "{get_req}")
    (data (i32.const {expected_ptr}) "{expected}")

    (func $respond (param $ptr i32) (param $len i32) (result i32)
      (i32.store8 (i32.const {process_ret}) (i32.const 0))
      (i32.store (i32.const {process_ret_ptr}) (local.get $ptr))
      (i32.store (i32.const {process_ret_len}) (local.get $len))
      (i32.const {process_ret}))

    (func $fail (result i32)
      (call $respond (i32.const {fail_ptr}) (i32.const {fail_len})))

    (func (export "describe") (result i32)
      (i32.store (i32.const {describe_ret}) (i32.const {descriptor_ptr}))
      (i32.store (i32.const {describe_ret_len}) (i32.const {descriptor_len}))
      (i32.const {describe_ret}))

    (func (export "process") (param $ptr i32) (param $len i32) (result i32)
      (local $index i32)
      (local $response i32)
      ;; The request must have crossed the boundary as JSON.
      (if (i32.eqz (local.get $len)) (then (return (call $fail))))
      (if (i32.ne (i32.load8_u (local.get $ptr)) (i32.const 123))
        (then (return (call $fail))))
      ;; Persist the client's session value, when this fixture writes at all.
{set_call}
      ;; Read it back through the same shared host-call.
      (call $host_call
        (i32.const {get_ptr}) (i32.const {get_len}) (i32.const {host_ret}))
      (if (i32.ne (i32.load8_u (i32.const {host_ret})) (i32.const 0))
        (then (return (call $fail))))
      (if (i32.ne (i32.load (i32.const {host_ret_len})) (i32.const {expected_len}))
        (then (return (call $fail))))
      (local.set $response (i32.load (i32.const {host_ret_ptr})))
      (local.set $index (i32.const 0))
      (block $compared
        (loop $compare
          (br_if $compared (i32.ge_u (local.get $index) (i32.const {expected_len})))
          (if (i32.ne
                (i32.load8_u (i32.add (local.get $response) (local.get $index)))
                (i32.load8_u (i32.add (i32.const {expected_ptr}) (local.get $index))))
            (then (return (call $fail))))
          (local.set $index (i32.add (local.get $index) (i32.const 1)))
          (br $compare)))
      (call $respond (i32.const {ok_ptr}) (i32.const {ok_len})))
  )
  (core instance $maini (instantiate $main
    (with "libc" (instance $libci))
    (with "host" (instance (export "call" (func $host_call_low))))))

  (func (export "describe") (type $describe-ty)
    (canon lift (core func $maini "describe") (memory $mem) (realloc $realloc)))
  (func (export "process") (type $process-ty)
    (canon lift (core func $maini "process") (memory $mem) (realloc $realloc)))
)"#,
            descriptor_ptr = DESCRIPTOR_PTR,
            descriptor = descriptor_json.replace('"', "\\\""),
            descriptor_len = descriptor_json.len(),
            ok_ptr = OK_RESPONSE_PTR,
            ok = ok_json.replace('"', "\\\""),
            ok_len = ok_json.len(),
            fail_ptr = FAIL_RESPONSE_PTR,
            fail = fail_json.replace('"', "\\\""),
            fail_len = fail_json.len(),
            set_ptr = STATE_SET_REQUEST_PTR,
            set_req = wat_bytes(state_set_request),
            get_ptr = STATE_GET_REQUEST_PTR,
            get_req = wat_bytes(state_get_request),
            get_len = state_get_request.len(),
            expected_ptr = EXPECTED_RESPONSE_PTR,
            expected = wat_bytes(expected_response),
            expected_len = expected_response.len(),
            set_call = set_call,
            describe_ret = DESCRIBE_RETURN_PTR,
            describe_ret_len = DESCRIBE_RETURN_PTR + 4,
            process_ret = PROCESS_RETURN_PTR,
            process_ret_ptr = PROCESS_RETURN_PTR + 4,
            process_ret_len = PROCESS_RETURN_PTR + 8,
            host_ret = HOST_RETURN_PTR,
            host_ret_ptr = HOST_RETURN_PTR + 4,
            host_ret_len = HOST_RETURN_PTR + 8,
        )
    }

    /// The fixture that writes its session value and reads it straight back.
    pub(crate) fn fixture_component() -> Vec<u8> {
        wat::parse_str(fixture_component_wat(
            &download_client_descriptor_json(),
            &ok_response_json(),
            &fail_response_json(),
            &state_set_request_bytes(),
            &state_get_request_bytes(),
            &expected_state_get_response_bytes(),
            true,
        ))
        .expect("fixture download client component WAT must assemble")
    }

    /// The fixture that only reads: it succeeds exactly when a *previous*
    /// invocation left the value in the client's host state.
    fn read_only_fixture_component() -> Vec<u8> {
        wat::parse_str(fixture_component_wat(
            &download_client_descriptor_json(),
            &ok_response_json(),
            &fail_response_json(),
            &state_set_request_bytes(),
            &state_get_request_bytes(),
            &expected_state_get_response_bytes(),
            false,
        ))
        .expect("fixture download client component WAT must assemble")
    }

    /// A fixture built against a host response the service layer will never
    /// produce, so the guest takes its failure branch. This is what makes the
    /// round-trip assertion meaningful rather than incidental.
    fn mismatched_fixture_component() -> Vec<u8> {
        let mut expected = expected_state_get_response_bytes();
        expected.push(0xff);
        wat::parse_str(fixture_component_wat(
            &download_client_descriptor_json(),
            &ok_response_json(),
            &fail_response_json(),
            &state_set_request_bytes(),
            &state_get_request_bytes(),
            &expected,
            true,
        ))
        .expect("fixture download client component WAT must assemble")
    }

    fn configured_host_services() -> HostServices {
        HostServices::with_archive_provider(
            "fixture-download-client".to_string(),
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            Duration::from_secs(30),
            None,
            None,
        )
    }

    fn test_spec(wasm: Vec<u8>, host_services: HostServices) -> PluginInstanceSpec {
        PluginInstanceSpec {
            wasm: Arc::new(wasm),
            preopens: Vec::new(),
            timeout: Duration::from_secs(30),
            memory_max_bytes: None,
            host_services,
        }
    }

    fn test_connection_request() -> PluginCommandRequest {
        PluginCommandRequest::new(PluginCommand::DownloadClient(
            PluginDownloadClientCommand::TestConnection,
        ))
    }

    fn invocation() -> DownloadClientComponentInvocation<'static> {
        DownloadClientComponentInvocation {
            plugin_id: "fixture-download-client",
            plugin_version: "1.0.0",
            operation: "test_connection",
        }
    }

    fn test_connection_result(response: PluginCommandResponse) -> PluginResult<String> {
        let PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::TestConnection(
            result,
        )) = response.response
        else {
            panic!("fixture must answer a test-connection command with a test-connection result");
        };
        result
    }

    #[test]
    fn a_core_module_download_client_artifact_fails_world_validation() {
        let core_module = wat::parse_str(r#"(module (memory (export "memory") 1))"#)
            .expect("core module WAT must parse");

        let error = validate_download_client_component(&core_module)
            .expect_err("a core module must not validate as a download client component");
        assert!(
            error.to_string().contains("component") || error.to_string().contains("compile"),
            "{error}"
        );
    }

    #[test]
    fn an_arbitrary_component_fails_world_validation() {
        let wasm = wat::parse_str("(component)").expect("component WAT must parse");

        let error = validate_download_client_component(&wasm)
            .expect_err("an arbitrary component must not pass download-client-world validation");
        assert!(
            error.to_string().contains("exports do not match"),
            "{error}"
        );
    }

    #[test]
    fn the_fixture_component_passes_world_validation() {
        validate_download_client_component(&fixture_component())
            .expect("the fixture must satisfy scryer:download-client/download-client@1.0.0");
    }

    /// Invocations of the same bytes share one linked binding, each still
    /// running in a fresh `Store`, while different bytes never receive it.
    #[tokio::test(flavor = "multi_thread")]
    async fn invocations_share_a_binding_only_for_the_same_module() {
        let wasm = Arc::new(fixture_component());
        let first = prepare_download_client_component(Arc::clone(&wasm), Duration::from_secs(30))
            .await
            .expect("the fixture must prepare");
        let second = prepare_download_client_component(
            Arc::new(fixture_component()),
            Duration::from_secs(30),
        )
        .await
        .expect("the same bytes must prepare again");
        let changed = prepare_download_client_component(
            Arc::new(read_only_fixture_component()),
            Duration::from_secs(30),
        )
        .await
        .expect("a changed module must prepare");

        assert!(Arc::ptr_eq(&first, &second));
        assert!(!Arc::ptr_eq(&first, &changed));
        assert!(!Arc::ptr_eq(&first.module, &changed.module));

        let spec = test_spec(fixture_component(), configured_host_services());
        for _ in 0..2 {
            let response = process_download_client_component(
                &spec,
                test_connection_request(),
                None,
                invocation(),
            )
            .await
            .expect("each invocation must complete on the shared binding");
            assert_matches!(test_connection_result(response), PluginResult::Ok(_));
        }
    }

    /// The archive world exports the same two functions and is told apart only
    /// by what it imports, so a download-client component must not silently
    /// link as an archive extractor.
    #[test]
    fn a_download_client_component_does_not_validate_as_an_archive_component() {
        let error = crate::wasmtime_host::validate_archive_component(&fixture_component())
            .expect_err("a download client component must not satisfy the archive world");
        assert_matches!(error, ComponentLoadError::Host(_));
    }

    /// The subtitle and download-client worlds import the same shared services
    /// interface and export the same two functions, so at the component-type
    /// level they are the *same* world and each validates as the other. That is
    /// not a gap: family separation is the descriptor's job — the loader picks
    /// a backing from `PluginDescriptor::provider` — and this test pins the
    /// property so a future world change does not silently start relying on
    /// structural separation that was never there.
    #[test]
    fn the_subtitle_world_is_structurally_the_same_world() {
        let subtitle = crate::wasmtime_host::subtitle_component_host::tests::fixture_component();

        validate_download_client_component(&subtitle)
            .expect("the two families share a world shape; only the descriptor tells them apart");
        crate::wasmtime_host::validate_subtitle_component(&fixture_component())
            .expect("and symmetrically");
    }

    #[test]
    fn describe_returns_the_guest_descriptor() {
        let descriptor = download_client_component_describe(&fixture_component())
            .expect("the fixture must self-describe through the world's describe export");

        assert_eq!(descriptor.id, "fixture-download-client");
        assert_matches!(
            descriptor.provider,
            scryer_plugin_sdk::ProviderDescriptor::DownloadClient(_)
        );
    }

    /// The end-to-end host path: the command envelope crosses as JSON, the
    /// shared `scryer:host/services@1.0.0` import is callable and reaches the
    /// client's own `HostServices` state, and the response deserializes into the
    /// SDK command types.
    #[tokio::test(flavor = "multi_thread")]
    async fn process_round_trips_the_command_envelope_through_the_shared_host_call() {
        let spec = test_spec(fixture_component(), configured_host_services());

        let response =
            process_download_client_component(&spec, test_connection_request(), None, invocation())
                .await
                .expect("the fixture component must complete one process exchange");

        let PluginResult::Ok(message) = test_connection_result(response) else {
            panic!("a plugin error means the shared host-call did not round-trip intact");
        };
        assert_eq!(
            message,
            format!("host-call:{FIXTURE_STATE_VALUE}"),
            "the guest must have read the persisted value back through host-call",
        );
    }

    /// The cookie-persistence contract: the state a client writes during one
    /// `process` call is still there for the next one, even though the guest
    /// instance in between was dropped. A read-only guest sees nothing before
    /// the writing guest has run and sees the value afterwards.
    #[tokio::test(flavor = "multi_thread")]
    async fn client_state_outlives_the_instance_that_stored_it() {
        let host_services = configured_host_services();
        let reader = test_spec(read_only_fixture_component(), host_services.clone());
        let writer = test_spec(fixture_component(), host_services.clone());

        let before = process_download_client_component(
            &reader,
            test_connection_request(),
            None,
            invocation(),
        )
        .await
        .expect("a read before any write must still complete the exchange");
        assert_matches!(
            test_connection_result(before),
            PluginResult::Err(_),
            "an empty state map must not look like a stored session value",
        );

        process_download_client_component(&writer, test_connection_request(), None, invocation())
            .await
            .expect("the writing fixture must complete its exchange");

        let after = process_download_client_component(
            &reader,
            test_connection_request(),
            None,
            invocation(),
        )
        .await
        .expect("the read-back invocation must complete");
        assert_matches!(
            test_connection_result(after),
            PluginResult::Ok(_),
            "state written by an earlier invocation must survive into the next one",
        );
    }

    /// A guest whose expectation of the host response is wrong takes its
    /// failure branch — proof that the success above is the round trip and not
    /// a guest that ignores the host.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_mismatched_host_response_drives_the_guest_failure_branch() {
        let spec = test_spec(mismatched_fixture_component(), configured_host_services());

        let response =
            process_download_client_component(&spec, test_connection_request(), None, invocation())
                .await
                .expect("the fixture component must still complete the exchange");

        let PluginResult::Err(error) = test_connection_result(response) else {
            panic!("a mismatched host response must not produce a successful exchange");
        };
        assert!(
            error.public_message.contains("host-call binding mismatch"),
            "{}",
            error.public_message
        );
    }

    /// A host with no services configured answers in-band with `Unsupported`
    /// rather than failing the transport, so the guest sees different bytes and
    /// takes its failure branch — the capability-availability contract the WIT
    /// documents.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_disabled_host_reports_unsupported_in_band() {
        let spec = test_spec(fixture_component(), HostServices::disabled());

        let response =
            process_download_client_component(&spec, test_connection_request(), None, invocation())
                .await
                .expect("a disabled host must not fail the invocation itself");

        assert_matches!(
            test_connection_result(response),
            PluginResult::Err(_),
            "an unconfigured service must not look like a stored session value",
        );
    }

    /// A `process` response that is not a `PluginCommandResponse` is a protocol
    /// failure, not a silent empty result.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_non_json_process_response_is_a_protocol_failure() {
        let wasm = wat::parse_str(fixture_component_wat(
            &download_client_descriptor_json(),
            "not json at all",
            "not json either",
            &state_set_request_bytes(),
            &state_get_request_bytes(),
            &expected_state_get_response_bytes(),
            true,
        ))
        .expect("fixture download client component WAT must assemble");
        let spec = test_spec(wasm, configured_host_services());

        let error =
            process_download_client_component(&spec, test_connection_request(), None, invocation())
                .await
                .expect_err("a malformed response document must fail the invocation");

        assert!(
            error.to_string().contains("PluginCommandResponse"),
            "{error}"
        );
    }
}
