//! Host for list-provider components.
//!
//! The subtitle host's 1.1 contract is this file's template: a list provider
//! imports the shared encoded door (`scryer:host/services@1.0.0`) and the
//! typed, family-neutral runtime (`scryer:runtime/host@1.0.0`), and exports a
//! synchronous `describe` plus an `async` `process`. Revision 1.1
//! adds the `scryer:payload/held` import and keeps the exports, so one binding
//! serves both.
//!
//! Nothing in this file implements a service. `host-call` and the typed `http`
//! both go through [`family_component_host::dispatch_host_call`] into the
//! plugin's own [`HostServices`], so allowed-host enforcement, the response
//! cap, the proxy policy and the per-invocation deadline apply once.
//!
//! Instance-per-request: one `process` call per invocation, then the whole
//! `Store` is dropped, which is also what keeps a member credential carried in
//! a request from outliving the call that needed it.

use std::sync::Arc;
use std::time::{Duration, Instant};

use scryer_application::{AppError, AppResult};
use scryer_plugin_sdk::PluginDescriptor;
use scryer_plugin_sdk::command::{PluginCommandRequest, PluginCommandResponse};
use tracing::Instrument;
use wasmtime::component::{HasSelf, Linker, ResourceTable};
use wasmtime::{Engine, Store};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

use crate::runtime_backing::PluginInstanceSpec;
use crate::wasmtime_host::error::ComponentLoadError;
use crate::wasmtime_host::family_component_host::{
    DESCRIBE_TIMEOUT, HostCallError, HostCallFailure, stderr_suffix, tail_of,
};
use crate::wasmtime_host::held_payload::HeldPayloads;
use crate::wasmtime_host::held_payload_host::{self, HeldAccess, HoldsPayloads, PayloadEgress};
use crate::wasmtime_host::host_call_wire::GuestHttpRequest;
use crate::wasmtime_host::host_services::HostServices;
use crate::wasmtime_host::module_cache::CompiledModule;
use crate::wasmtime_host::sandbox::{self, HostLimits, PreparedComponentSandbox};
use crate::wasmtime_host::wasi::{self, WasiGenerations};
use crate::wasmtime_host::{engine, error, family_component_host, module_cache};

mod contract {
    wasmtime::component::bindgen!({
        world: "scryer:lists/list-provider@1.0.0",
        // Same layout rule as every family world: one canonical copy of each
        // shared package, pushed before the family package that imports it.
        path: ["wit/host-v1.0.0", "wit/runtime-v1.0.0", "wit/list-v1.0.0"],
        imports: { default: async },
        exports: { default: async },
    });
}

use self::contract::InvocationError;
use self::contract::scryer::host::services::{Host as ServicesHost, HostError};
use self::contract::scryer::runtime::host as runtime_host;

/// Identifying context for one list component invocation.
pub(crate) struct ListComponentInvocation<'a> {
    pub(crate) plugin_id: &'a str,
    pub(crate) plugin_version: &'a str,
    pub(crate) operation: &'a str,
}

/// Compile-and-link validation for a list component artifact.
pub(crate) fn validate_list_component(wasm: &[u8]) -> Result<(), ComponentLoadError> {
    ListComponentRuntime::new(engine::shared_async_engine(), wasm).map(|_| ())
}

/// Store data for one list component invocation.
pub(crate) struct ListComponentCtx {
    table: ResourceTable,
    wasi: WasiCtx,
    limits: HostLimits,
    host_services: HostServices,
    payloads: HeldPayloads,
    /// Zero of the monotonic clock reported to the guest; the invocation
    /// deadline is reported on the same timebase.
    clock_origin: Instant,
    deadline: Instant,
}

impl WasiView for ListComponentCtx {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl HoldsPayloads for ListComponentCtx {
    fn held_access(&self) -> HeldAccess {
        HeldAccess {
            payloads: self.payloads.clone(),
            egress: PayloadEgress::Services(self.host_services.clone()),
        }
    }
}

impl ServicesHost for ListComponentCtx {
    async fn host_call(&mut self, request: Vec<u8>) -> Result<Vec<u8>, HostError> {
        match family_component_host::dispatch_host_call(&self.host_services, request).await {
            Ok(response) => Ok(response),
            Err(HostCallError::Service { failure, error }) => {
                tracing::debug!(
                    target: "scryer_plugins::list",
                    error = error.as_str(),
                    "list component host-call failed",
                );
                Err(match failure {
                    HostCallFailure::InvalidRequest => HostError::InvalidRequest,
                    HostCallFailure::Failed => HostError::Failed,
                })
            }
            Err(HostCallError::Task(error)) => {
                tracing::debug!(
                    target: "scryer_plugins::list",
                    error = %error,
                    "list component host-call task failed",
                );
                Err(HostError::Failed)
            }
        }
    }
}

impl runtime_host::Host for ListComponentCtx {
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

    /// List providers carry no provider profile; `none` means "use your
    /// defaults" to shared engine code.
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

    async fn log(&mut self, level: runtime_host::LogLevel, message: String) {
        use runtime_host::LogLevel;

        match level {
            LogLevel::Trace => tracing::trace!(target: "scryer_plugins::list", "{message}"),
            LogLevel::Debug => tracing::debug!(target: "scryer_plugins::list", "{message}"),
            LogLevel::Info => tracing::info!(target: "scryer_plugins::list", "{message}"),
            LogLevel::Warn => tracing::warn!(target: "scryer_plugins::list", "{message}"),
            LogLevel::Error => tracing::error!(target: "scryer_plugins::list", "{message}"),
        }
    }
}

impl runtime_host::HostWithStore<ListComponentCtx> for HasSelf<ListComponentCtx> {
    /// One HTTP request through the same service layer the encoded door uses.
    async fn http(
        accessor: &wasmtime::component::Accessor<ListComponentCtx, Self>,
        request: runtime_host::HttpRequest,
    ) -> Result<runtime_host::HttpResponse, runtime_host::TransportError> {
        use runtime_host::{Header, HttpResponse};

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
        Ok(HttpResponse {
            status: response.status,
            headers: response
                .headers
                .into_iter()
                .map(|(name, value)| Header { name, value })
                .collect(),
            // Moves the response buffer: nothing else holds it by now.
            body: response.body.into(),
        })
    }

    /// A sleep that cannot outlive the invocation.
    async fn sleep(
        accessor: &wasmtime::component::Accessor<ListComponentCtx, Self>,
        duration_ms: u64,
    ) {
        let deadline = accessor.with(|mut access| access.get().deadline);
        let remaining = deadline.saturating_duration_since(Instant::now());
        tokio::time::sleep(Duration::from_millis(duration_ms).min(remaining)).await;
    }
}

/// Map the host-owned HTTP failure fact into this world's generated enum.
fn http_transport_error(
    kind: crate::plugin_http_host::HostHttpErrorKind,
) -> runtime_host::TransportError {
    use crate::plugin_http_host::HostHttpErrorKind;
    use runtime_host::TransportError;
    match kind {
        HostHttpErrorKind::ForbiddenOrigin => TransportError::ForbiddenOrigin,
        // The contract has one case for these, and released guests import it.
        HostHttpErrorKind::InvalidRequest
        | HostHttpErrorKind::RequestTooLarge
        | HostHttpErrorKind::RouteUnavailable
        | HostHttpErrorKind::RedirectFailed => TransportError::InvalidRequest,
        HostHttpErrorKind::Timeout => TransportError::Timeout,
        HostHttpErrorKind::ResponseTooLarge => TransportError::ResponseTooLarge,
        HostHttpErrorKind::Cancelled | HostHttpErrorKind::QuotaRefused => TransportError::Cancelled,
        HostHttpErrorKind::Capacity => TransportError::Capacity,
        HostHttpErrorKind::Transport => TransportError::Transport,
    }
}

/// A compiled list component plus its pre-instantiated world binding.
pub(crate) struct ListComponentRuntime {
    module: Arc<CompiledModule>,
    instance_pre: contract::ListProviderPre<ListComponentCtx>,
}

impl ListComponentRuntime {
    /// The runtime for `wasm`, linked once per cached module and shared by
    /// every invocation of the same bytes. Each invocation still builds its own
    /// `Store`, so nothing a guest does outlives it.
    pub(crate) fn new(engine: &Engine, wasm: &[u8]) -> Result<Arc<Self>, ComponentLoadError> {
        let (module, runtime) =
            module_cache::binding_for(module_cache::ModuleFlavor::ListProvider, wasm, |module| {
                Self::link(engine, Arc::clone(module))
            })?;
        if !Engine::same(module.component.engine(), engine) {
            return Err("list component cache returned an artifact for a different engine".into());
        }
        Ok(runtime)
    }

    fn link(engine: &Engine, module: Arc<CompiledModule>) -> Result<Self, ComponentLoadError> {
        if !Engine::same(module.component.engine(), engine) {
            return Err("list component cache returned an artifact for a different engine".into());
        }
        let mut linker = Linker::new(engine);
        wasi::add_to_linker(module.wasi, &mut linker)?;
        contract::ListProvider::add_to_linker::<ListComponentCtx, HasSelf<ListComponentCtx>>(
            &mut linker,
            |ctx| ctx,
        )
        .map_err(|error| format!("failed to register list component host: {error:#}"))?;
        held_payload_host::add_to_linker(&mut linker)
            .map_err(|error| format!("failed to register list payload host: {error:#}"))?;
        let pre = linker
            .instantiate_pre(&module.component)
            .map_err(|error| format!("failed to preinstantiate list component: {error:#}"))?;
        let instance_pre = contract::ListProviderPre::new(pre).map_err(|error| {
            format!(
                "list component exports are incompatible with scryer:lists/list-provider@1.0.0 and @1.1.0 ({error:#})"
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

    async fn instantiate(
        &self,
        wasi: WasiCtx,
        host_services: HostServices,
        payloads: HeldPayloads,
        memory_max_bytes: Option<usize>,
        timeout: Duration,
    ) -> Result<(Store<ListComponentCtx>, contract::ListProvider), wasmtime::Error> {
        let clock_origin = Instant::now();
        let mut store = Store::new(
            self.module.component.engine(),
            ListComponentCtx {
                table: ResourceTable::new(),
                wasi,
                limits: HostLimits::new(memory_max_bytes),
                host_services,
                payloads,
                clock_origin,
                deadline: clock_origin + timeout,
            },
        );
        store.limiter(|ctx: &mut ListComponentCtx| &mut ctx.limits);
        store.set_epoch_deadline(engine::deadline_ticks(timeout));
        let plugin = wasi::run_guest(
            self.wasi_generations(),
            self.instance_pre.instantiate_async(&mut store),
        )
        .await?;
        Ok((store, plugin))
    }
}

/// Extract a descriptor through the world's `describe` export, on a private
/// current-thread runtime so the synchronous loader path can call it from
/// anywhere.
pub(crate) fn list_component_describe(wasm: &[u8]) -> Result<PluginDescriptor, ComponentLoadError> {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|error| {
                        format!("failed to start list component describe runtime: {error}")
                    })?;
                runtime.block_on(describe_async(wasm))
            })
            .join()
            .map_err(|_| "list component describe thread panicked".to_string())?
    })
}

async fn describe_async(wasm: &[u8]) -> Result<PluginDescriptor, ComponentLoadError> {
    let runtime = ListComponentRuntime::new(engine::shared_async_engine(), wasm)?;
    let (wasi, stderr) = sandbox::build_component_describe_sandbox(runtime.wasi_generations());
    let (mut store, plugin) = runtime
        .instantiate(
            wasi,
            HostServices::disabled(),
            HeldPayloads::default(),
            None,
            DESCRIBE_TIMEOUT,
        )
        .await
        .map_err(|error| format!("failed to instantiate list component for describe: {error:#}"))?;
    let descriptor_json =
        wasi::run_guest(runtime.wasi_generations(), plugin.call_describe(&mut store))
            .await
            .map_err(|error| {
                let denied = store.data().limits.memory_denied;
                let failure = error::classify_error(&error, denied);
                let stderr_tail = tail_of(&stderr);
                format!(
                    "list component describe failed ({:?}): {}{}",
                    failure.kind,
                    failure.detail,
                    stderr_suffix(&stderr_tail)
                )
            })?;
    // Plugin-produced JSON: decoded with the tolerance plugins were built against.
    scryer_codec::json::legacy::from_slice::<PluginDescriptor>(&descriptor_json).map_err(|error| {
        format!("list component describe returned invalid PluginDescriptor JSON: {error}").into()
    })
}

async fn prepare_list_component(
    wasm: Arc<Vec<u8>>,
    timeout: Duration,
) -> Result<Arc<ListComponentRuntime>, ComponentLoadError> {
    let prepare = tokio::task::spawn_blocking(move || {
        ListComponentRuntime::new(engine::shared_async_engine(), &wasm)
    });
    match tokio::time::timeout(timeout, prepare).await {
        Ok(Ok(result)) => result,
        Ok(Err(error)) => Err(format!("list component preparation task failed: {error}").into()),
        Err(_) => Err(format!(
            "timed out waiting for list component rehydration after {} ms",
            timeout.as_millis()
        )
        .into()),
    }
}

/// Instantiate the list component and run one command request→response
/// exchange. `payloads` is what the guest reaches through
/// `scryer:payload/held`.
pub(crate) async fn process_list_component(
    spec: &PluginInstanceSpec,
    request: PluginCommandRequest,
    payloads: HeldPayloads,
    invocation: ListComponentInvocation<'_>,
) -> AppResult<PluginCommandResponse> {
    let span = tracing::info_span!(
        "list_plugin_invoke",
        plugin_id = invocation.plugin_id,
        plugin_version = invocation.plugin_version,
        operation = invocation.operation,
    );
    instrumented_list_component(spec, request, payloads, invocation)
        .instrument(span)
        .await
}

async fn instrumented_list_component(
    spec: &PluginInstanceSpec,
    request: PluginCommandRequest,
    payloads: HeldPayloads,
    invocation: ListComponentInvocation<'_>,
) -> AppResult<PluginCommandResponse> {
    let started = Instant::now();
    let request_bytes = scryer_codec::json::to_vec(&request).map_err(|error| {
        AppError::Repository(format!("failed to serialize list plugin command: {error}"))
    })?;
    let request_len = request_bytes.len();
    // The encoded copy is the one the guest reads; holding the typed one
    // beside it for the whole call would double a payload-bearing request.
    drop(request);

    let runtime = prepare_list_component(Arc::clone(&spec.wasm), spec.timeout)
        .await
        .map_err(|error| {
            error.into_app_error(&format!(
                "list provider plugin {}@{}",
                invocation.plugin_id, invocation.plugin_version
            ))
        })?;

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
            payloads,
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
        store.run_concurrent(async move |accessor| {
            plugin.call_process(accessor, request_bytes).await
        }),
    )
    .await
    .flatten()
    .map(|result| result.map_err(invocation_error_label));
    let denied = store.data().limits.memory_denied;
    let stderr_tail = tail_of(&stderr);

    // Guest stderr can echo request material, so it only ever reaches trace.
    if !stderr_tail.is_empty() {
        tracing::trace!(
            target: "scryer_plugins::list",
            plugin_id = invocation.plugin_id,
            stderr = stderr_tail.as_str(),
            "list plugin stderr",
        );
    }

    let response_bytes = match call_result {
        Ok(Ok(response_bytes)) => response_bytes,
        Ok(Err(label)) => {
            let failure = error::protocol_failure(format!("list component reported {label}"));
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
                    "list component returned invalid PluginCommandResponse JSON: {error}"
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
            "list component response used unsupported ABI version {}",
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
        target: "scryer_plugins::list",
        plugin_id = invocation.plugin_id,
        plugin_version = invocation.plugin_version,
        operation = invocation.operation,
        duration_ms = started.elapsed().as_millis() as u64,
        request_bytes = request_len,
        response_bytes = response_bytes.len(),
        disposition = "ok",
        "list plugin invocation complete",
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
    invocation: &ListComponentInvocation<'_>,
    budget: Duration,
    stderr_tail: &str,
    failure: &error::RunFailure,
    started: Instant,
    request_len: usize,
) -> AppError {
    tracing::debug!(
        target: "scryer_plugins::list",
        plugin_id = invocation.plugin_id,
        plugin_version = invocation.plugin_version,
        operation = invocation.operation,
        duration_ms = started.elapsed().as_millis() as u64,
        request_bytes = request_len,
        disposition = ?failure.kind,
        "list plugin invocation failed",
    );
    error::to_app_error(
        failure,
        &error::InvocationContext {
            plugin_kind: error::PluginHostKind::List,
            plugin_id: invocation.plugin_id,
            plugin_version: invocation.plugin_version,
            operation: invocation.operation,
            budget,
            stderr_tail,
        },
    )
}

#[cfg(test)]
pub(crate) mod tests;
