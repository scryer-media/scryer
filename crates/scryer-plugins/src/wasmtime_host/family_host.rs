//! The host every plugin family is built on.
//!
//! A family describes itself through three traits and gets the rest from here:
//!
//! * [`ComponentFamily`], for every family: which contract revisions there are
//!   and how to tell them apart, what its guests may import, how a revision is
//!   bound, and which [`DeadlinePolicy`] applies. [`FamilyRuntime`] compiles,
//!   links and binds an artifact once and keeps the result with the compiled
//!   module.
//! * [`InstanceFamily`], for the families whose instance serves one call: the
//!   state its store holds and the log events under the family's own target.
//!   [`InstanceCtx`] is that store.
//! * [`CommandFamily`], for the same families: how to instantiate and call each
//!   revision, and what the family does before and after a call. [`describe`],
//!   [`process_command`] and [`process_encoded`] drive it.
//!
//! The indexer implements only the first. Its instance serves many calls, so
//! it has a store and an actor of its own in [`super::component_host`].
//!
//! A new contract revision is a variant of a family's `Revision` and `Bound`,
//! and an import in [`super::component_facts`] when that is what tells it
//! apart. A new family is a new file with these implementations. A new WASI
//! generation is a change to [`super::wasi`] alone.

use std::borrow::Cow;
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use scryer_application::{AppError, AppResult};
use scryer_plugin_sdk::command::{
    COMMAND_ABI_VERSION, PluginCommandRequest, PluginCommandResponse,
};
use scryer_plugin_sdk::{ArchivePluginProcessResponse, PluginDescriptor};
use serde::de::DeserializeOwned;
use tokio::task::JoinError;
use tracing::Instrument;
use wasmtime::component::{Component, InstancePre, Linker, ResourceTable};
use wasmtime::{Engine, Store};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

use super::component_facts::ComponentFacts;
use super::deadline::{self, DeadlinePolicy};
use super::engine;
use super::error::{
    self, ComponentInvocationError, ComponentLoadError, FailureDetail, FailureKind, HostLoadError,
    InvocationContext, PluginHostKind, ReplyDocument, RunFailure,
};
use super::held_payload::HeldPayloads;
use super::held_payload_host::{
    ArchiveAccess, ExtractsArchives, HeldAccess, HoldsPayloads, PayloadEgress,
};
use super::host_services::{HostServices, HostServicesError};
use super::module_cache::{self, CompiledModule, ModuleFlavor};
use super::sandbox::{self, HostLimits, PreparedComponentSandbox};
use super::services_host::{self, runtime};
use super::wasi::{self, CapturedOutput, WasiGenerations};
use crate::plugin_http_host::HostHttpErrorKind;
use crate::runtime_backing::PluginInstanceSpec;

/// The budget of a `describe` run, for every family.
const DESCRIBE_TIMEOUT: Duration = Duration::from_secs(10);

/// Amount of guest stderr forwarded to tracing / attached to error messages.
pub(super) const STDERR_TAIL_BYTES: usize = 8 * 1024;

/// What sets one family's components apart from another's.
pub(crate) trait ComponentFamily: Sized + Send + Sync + 'static {
    /// The family, which also keys its compiled modules.
    const FLAVOR: ModuleFlavor;
    const DEADLINE: DeadlinePolicy;

    /// What an instance's store holds.
    type Ctx: WasiView + Send + 'static;
    /// The contract revisions that are bound differently.
    type Revision;
    /// The pre-instantiated binding of whichever revision an artifact speaks.
    type Bound: Send + Sync + 'static;

    /// Which revision a component speaks.
    ///
    /// The generated bindings cannot tell: their check of the exports is
    /// lenient in both directions, so a `process` lifted as a plain function
    /// satisfies a world that declares an `async` one, and the reverse.
    fn revision(facts: &ComponentFacts) -> Self::Revision;

    /// Offer the guest everything any revision imports besides WASI. An
    /// interface two revisions share is the same interface, and can be
    /// registered once only. A guest of an earlier revision never names what a
    /// later one adds.
    fn link(
        linker: &mut Linker<Self::Ctx>,
        generations: WasiGenerations,
    ) -> Result<(), ComponentLoadError>;

    /// Bind the exports of `revision`.
    fn bind(
        revision: Self::Revision,
        component: &LinkedComponent<'_, Self::Ctx>,
    ) -> Result<Self::Bound, HostLoadError>;
}

/// A contract revision as messages name it, and its generated binding.
pub(super) type NamedBinding<T, B> = (&'static str, fn(InstancePre<T>) -> wasmtime::Result<B>);

/// A component and the linker that offers it its imports.
pub(crate) struct LinkedComponent<'a, T: 'static> {
    family: ModuleFlavor,
    linker: &'a Linker<T>,
    component: &'a Component,
}

impl<T: 'static> LinkedComponent<'_, T> {
    /// The untyped form a generated binding is made from. A binding consumes
    /// it, so trying a second one takes a second call.
    pub(super) fn instantiate_pre(&self) -> Result<InstancePre<T>, HostLoadError> {
        self.linker
            .instantiate_pre(self.component)
            .map_err(|error| HostLoadError::Preinstantiate {
                family: self.family,
                error,
            })
    }

    /// Bind one of two revisions that a component may both claim to speak:
    /// the one its facts name (`later` or `earlier`), and the other when the
    /// exports do not fit it.
    pub(super) fn bind_either<B>(
        &self,
        names_later: bool,
        (later, bind_later): NamedBinding<T, B>,
        (earlier, bind_earlier): NamedBinding<T, B>,
    ) -> Result<B, HostLoadError> {
        let (first, second) = if names_later {
            (bind_later, bind_earlier)
        } else {
            (bind_earlier, bind_later)
        };
        let first_error = match first(self.instantiate_pre()?) {
            Ok(bound) => return Ok(bound),
            Err(error) => error,
        };
        let second_error = match second(self.instantiate_pre()?) {
            Ok(bound) => return Ok(bound),
            Err(error) => error,
        };
        let (later_error, earlier_error) = if names_later {
            (first_error, second_error)
        } else {
            (second_error, first_error)
        };
        Err(HostLoadError::ExportsOfEither {
            family: self.family,
            later: (later, later_error),
            earlier: (earlier, earlier_error),
        })
    }

    /// Bind the one revision the component can speak.
    pub(super) fn bind<B>(
        &self,
        contract: &'static str,
        bind: impl FnOnce(InstancePre<T>) -> wasmtime::Result<B>,
    ) -> Result<B, HostLoadError> {
        bind(self.instantiate_pre()?).map_err(|error| HostLoadError::Exports {
            family: self.family,
            contract,
            error,
        })
    }
}

/// A compiled component of family `F` plus its pre-instantiated binding.
pub(crate) struct FamilyRuntime<F: ComponentFamily> {
    pub(super) module: Arc<CompiledModule>,
    pub(super) bound: F::Bound,
}

impl<F: ComponentFamily> FamilyRuntime<F> {
    /// The runtime for `wasm`, linked once per cached module and shared by
    /// every user of the same bytes. Each instance still has its own `Store`,
    /// so nothing a guest does outlives it.
    pub(crate) fn new(engine: &Engine, wasm: &[u8]) -> Result<Arc<Self>, ComponentLoadError> {
        let (module, runtime) = module_cache::binding_for(F::FLAVOR, wasm, |module| {
            Self::link(engine, Arc::clone(module))
        })?;
        Self::check_engine(engine, &module)?;
        Ok(runtime)
    }

    fn check_engine(engine: &Engine, module: &CompiledModule) -> Result<(), HostLoadError> {
        if Engine::same(module.component.engine(), engine) {
            Ok(())
        } else {
            Err(HostLoadError::DifferentEngine(F::FLAVOR))
        }
    }

    fn link(engine: &Engine, module: Arc<CompiledModule>) -> Result<Self, ComponentLoadError> {
        Self::check_engine(engine, &module)?;
        let mut linker = Linker::new(engine);
        wasi::add_to_linker(module.facts.wasi, &mut linker)?;
        F::link(&mut linker, module.facts.wasi)?;
        let bound = F::bind(
            F::revision(&module.facts),
            &LinkedComponent {
                family: F::FLAVOR,
                linker: &linker,
                component: &module.component,
            },
        )?;
        Ok(Self { module, bound })
    }

    fn wasi_generations(&self) -> WasiGenerations {
        self.module.facts.wasi
    }
}

/// Compile-and-link validation of an artifact of family `F`.
pub(crate) fn validate<F: ComponentFamily>(wasm: &[u8]) -> Result<(), ComponentLoadError> {
    FamilyRuntime::<F>::new(engine::shared_async_engine(), wasm).map(|_| ())
}

/// Identifying context for one invocation.
pub(crate) struct ComponentInvocation<'a> {
    pub(crate) plugin_id: &'a str,
    pub(crate) plugin_version: &'a str,
    pub(crate) operation: &'a str,
}

/// What a completed invocation is logged with.
pub(crate) struct CompletedInvocation {
    /// The bound contract, for a family that logs it.
    pub(super) contract: Option<&'static str>,
    pub(super) duration_ms: u64,
    pub(super) request_bytes: usize,
    pub(super) response_bytes: usize,
}

/// The store data and the log events of a family whose instance serves one
/// call.
///
/// The events are functions because a `tracing` target and span name have to
/// be literals where they are used; [`family_events`] writes them.
pub(crate) trait InstanceFamily: Sized + Send + Sync + 'static {
    /// What the family's store holds beside the shared parts.
    type State: Send + 'static;

    fn invoke_span(invocation: &ComponentInvocation<'_>) -> tracing::Span;
    fn host_call_failed(error: &HostServicesError);
    fn host_call_task_failed(error: &JoinError);
    fn guest_log(level: runtime::LogLevel, message: &str);
    fn guest_stderr(plugin_id: &str, stderr_tail: &str);
    fn completed(invocation: &ComponentInvocation<'_>, completed: &CompletedInvocation);
    fn failed(
        invocation: &ComponentInvocation<'_>,
        duration_ms: u64,
        request_bytes: usize,
        disposition: FailureKind,
    );

    /// The case of the typed runtime's error a failed request becomes.
    fn transport_error(kind: HostHttpErrorKind) -> runtime::TransportError {
        services_host::transport_error(kind)
    }
}

/// Write the event functions of an [`InstanceFamily`]. `$noun` is the family as
/// its messages name it. `stderr` gives the level and the value a guest's
/// stderr is logged with.
macro_rules! family_events {
    (
        noun: $noun:literal,
        target: $target:literal,
        span: $span:literal,
        stderr: $stderr_level:ident($tail:ident => $($stderr:tt)+),
    ) => {
        fn invoke_span(
            invocation: &$crate::wasmtime_host::family_host::ComponentInvocation<'_>,
        ) -> tracing::Span {
            tracing::info_span!(
                $span,
                plugin_id = invocation.plugin_id,
                plugin_version = invocation.plugin_version,
                operation = invocation.operation,
            )
        }

        fn host_call_failed(error: &$crate::wasmtime_host::host_services::HostServicesError) {
            tracing::debug!(
                target: $target,
                error = error.to_string().as_str(),
                concat!($noun, " component host-call failed"),
            );
        }

        fn host_call_task_failed(error: &tokio::task::JoinError) {
            tracing::debug!(
                target: $target,
                error = %error,
                concat!($noun, " component host-call task failed"),
            );
        }

        fn guest_log(
            level: $crate::wasmtime_host::services_host::runtime::LogLevel,
            message: &str,
        ) {
            use $crate::wasmtime_host::services_host::runtime::LogLevel;
            match level {
                LogLevel::Trace => tracing::trace!(target: $target, "{message}"),
                LogLevel::Debug => tracing::debug!(target: $target, "{message}"),
                LogLevel::Info => tracing::info!(target: $target, "{message}"),
                LogLevel::Warn => tracing::warn!(target: $target, "{message}"),
                LogLevel::Error => tracing::error!(target: $target, "{message}"),
            }
        }

        fn guest_stderr(plugin_id: &str, $tail: &str) {
            tracing::$stderr_level!(
                target: $target,
                plugin_id,
                stderr = $($stderr)+,
                concat!($noun, " plugin stderr"),
            );
        }

        fn completed(
            invocation: &$crate::wasmtime_host::family_host::ComponentInvocation<'_>,
            completed: &$crate::wasmtime_host::family_host::CompletedInvocation,
        ) {
            tracing::debug!(
                target: $target,
                plugin_id = invocation.plugin_id,
                plugin_version = invocation.plugin_version,
                operation = invocation.operation,
                // Absent from the event when the family has none to log.
                contract = completed.contract,
                duration_ms = completed.duration_ms,
                request_bytes = completed.request_bytes,
                response_bytes = completed.response_bytes,
                disposition = "ok",
                concat!($noun, " plugin invocation complete"),
            );
        }

        fn failed(
            invocation: &$crate::wasmtime_host::family_host::ComponentInvocation<'_>,
            duration_ms: u64,
            request_bytes: usize,
            disposition: $crate::wasmtime_host::error::FailureKind,
        ) {
            tracing::debug!(
                target: $target,
                plugin_id = invocation.plugin_id,
                plugin_version = invocation.plugin_version,
                operation = invocation.operation,
                duration_ms,
                request_bytes,
                disposition = ?disposition,
                concat!($noun, " plugin invocation failed"),
            );
        }
    };
}
pub(super) use family_events;

/// Store data of an instance that serves one call.
pub(crate) struct InstanceCtx<F: InstanceFamily> {
    table: ResourceTable,
    wasi: WasiCtx,
    limits: HostLimits,
    /// Everything the guest may ask of the host. Its authority is what the
    /// adapter built it with.
    pub(super) host_services: HostServices,
    /// Content the host keeps for this invocation. Closed unless the plugin
    /// declares it and the operation has some.
    pub(super) payloads: HeldPayloads,
    /// Zero of the monotonic clock reported to the guest; the invocation
    /// deadline is reported on the same timebase.
    pub(super) clock_origin: Instant,
    pub(super) deadline: Instant,
    pub(super) state: F::State,
}

impl<F: InstanceFamily> WasiView for InstanceCtx<F> {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl<F: InstanceFamily> HoldsPayloads for InstanceCtx<F> {
    fn held_access(&self) -> HeldAccess {
        HeldAccess {
            payloads: self.payloads.clone(),
            egress: PayloadEgress::Services(self.host_services.clone()),
        }
    }
}

impl<F: InstanceFamily> ExtractsArchives for InstanceCtx<F> {
    fn archive_access(&self) -> ArchiveAccess {
        ArchiveAccess {
            payloads: self.payloads.clone(),
            host_services: self.host_services.clone(),
        }
    }
}

/// The reply document of a family's `process`.
pub(crate) trait CommandReply: DeserializeOwned + Send {
    const DOCUMENT: ReplyDocument;

    /// The ABI version the document carries, and must match the host's.
    fn abi_version(&self) -> Option<u16>;
}

impl CommandReply for PluginCommandResponse {
    const DOCUMENT: ReplyDocument = ReplyDocument::PluginCommandResponse;

    fn abi_version(&self) -> Option<u16> {
        Some(self.abi_version)
    }
}

impl CommandReply for ArchivePluginProcessResponse {
    const DOCUMENT: ReplyDocument = ReplyDocument::ArchivePluginProcessResponse;

    fn abi_version(&self) -> Option<u16> {
        None
    }
}

/// What a call to `process` gives: the reply's bytes, or the guest's own word
/// that there is none.
pub(super) type ProcessResult = wasmtime::Result<Result<Vec<u8>, ComponentInvocationError>>;

/// A family whose instance serves one call, and is dropped with everything it
/// held when that call ends.
pub(crate) trait CommandFamily:
    InstanceFamily + ComponentFamily<Ctx = InstanceCtx<Self>>
{
    const KIND: PluginHostKind;

    /// The instance of whichever revision was bound.
    type Plugin: Send + Sync;
    /// What an invocation brings beside its request. The default is what a
    /// `describe` run gets.
    type Content: Default + Send;
    type Reply: CommandReply;

    /// Split an invocation's content into the payloads its guest reaches and
    /// the family's own store state.
    fn store_content(content: Self::Content) -> (HeldPayloads, Self::State);

    fn instantiate(
        bound: &Self::Bound,
        store: &mut Store<InstanceCtx<Self>>,
    ) -> impl Future<Output = wasmtime::Result<Self::Plugin>> + Send;

    /// Call `describe`, a plain function in every revision of every family.
    fn call_describe(
        plugin: &Self::Plugin,
        store: &mut Store<InstanceCtx<Self>>,
    ) -> impl Future<Output = wasmtime::Result<Vec<u8>>> + Send;

    /// Call `process`. An `async func` is driven by the store's concurrent
    /// scheduler and takes the request; a plain one borrows it for the whole
    /// call.
    fn call_process(
        plugin: &Self::Plugin,
        store: &mut Store<InstanceCtx<Self>>,
        request: Cow<'_, [u8]>,
    ) -> impl Future<Output = ProcessResult> + Send;

    /// The services an invocation gets, cut to its time budget.
    fn host_services(spec: &PluginInstanceSpec) -> HostServices {
        spec.host_services.for_invocation(spec.timeout)
    }

    /// Why `bound` cannot serve this invocation, decided before anything is
    /// set up for it.
    fn refusal(_bound: &Self::Bound, _content: &Self::Content) -> Option<RunFailure> {
        None
    }

    /// The bound contract, for a family that logs it.
    fn contract(_bound: &Self::Bound) -> Option<&'static str> {
        None
    }

    /// What must hold after a call, whatever it returned, with the rest of the
    /// invocation's budget to find out.
    fn after_call(
        _generations: WasiGenerations,
        _store: &mut Store<InstanceCtx<Self>>,
        _remaining: Duration,
    ) -> impl Future<Output = AppResult<()>> + Send {
        std::future::ready(Ok(()))
    }

    /// The end of what a guest wrote to stderr, as it may appear in messages.
    fn stderr_tail(stderr: &[u8]) -> String {
        stderr_tail(stderr)
    }

    /// The last look at a failure before it leaves the host.
    fn finish_error(error: AppError) -> AppError {
        error
    }
}

/// Size-capped, lossy tail of a captured output pipe.
fn stderr_tail(stderr: &[u8]) -> String {
    let start = stderr.len().saturating_sub(STDERR_TAIL_BYTES);
    // The cut can split a character; lossy is the intent for a diagnostic.
    scryer_codec::text::utf8_lossy(&stderr[start..]).into_owned()
}

fn tail_of<F: CommandFamily>(pipe: &CapturedOutput) -> String {
    F::stderr_tail(&pipe.contents())
}

impl<F: CommandFamily> FamilyRuntime<F> {
    /// Drive `guest`, an instantiation or the one call that follows it, until
    /// `deadline` at the latest, whether it computes or waits.
    async fn run_until<R>(
        &self,
        deadline: Instant,
        guest: impl Future<Output = wasmtime::Result<R>>,
    ) -> wasmtime::Result<R> {
        wasi::run_guest(
            self.wasi_generations(),
            deadline::end_waiting_guest(deadline, guest),
        )
        .await
    }

    /// A fresh store and an instance in it, with `budget` for both the
    /// instantiation and the one call that follows.
    async fn new_instance(
        &self,
        wasi: WasiCtx,
        host_services: HostServices,
        content: F::Content,
        memory_max_bytes: Option<usize>,
        budget: Duration,
    ) -> wasmtime::Result<(Store<InstanceCtx<F>>, F::Plugin)> {
        let clock_origin = Instant::now();
        let deadline = clock_origin + budget;
        let (payloads, state) = F::store_content(content);
        let mut store = Store::new(
            self.module.component.engine(),
            InstanceCtx {
                table: ResourceTable::new(),
                wasi,
                limits: HostLimits::new(memory_max_bytes),
                host_services,
                payloads,
                clock_origin,
                deadline,
                state,
            },
        );
        store.limiter(|ctx: &mut InstanceCtx<F>| &mut ctx.limits);
        F::DEADLINE.begin(&mut store, clock_origin, budget);
        let plugin = self
            .run_until(deadline, F::instantiate(&self.bound, &mut store))
            .await?;
        Ok((store, plugin))
    }
}

/// Extract a descriptor through the world's `describe` export.
///
/// The loader's descriptor path is synchronous while component guests run on
/// the async engine, so the call is driven on a private current-thread runtime
/// on its own thread — safe from inside a Tokio worker (no nested `block_on`)
/// and from a plain thread alike. Describe happens on install and reload, never
/// per invocation.
pub(crate) fn describe<F: CommandFamily>(
    wasm: &[u8],
) -> Result<PluginDescriptor, ComponentLoadError> {
    describe_within::<F>(wasm, DESCRIBE_TIMEOUT)
}

/// [`describe`] with `budget` for the guest to start and answer.
pub(super) fn describe_within<F: CommandFamily>(
    wasm: &[u8],
    budget: Duration,
) -> Result<PluginDescriptor, ComponentLoadError> {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|error| HostLoadError::DescribeRuntime {
                        family: F::FLAVOR,
                        error,
                    })?;
                runtime.block_on(describe_async::<F>(wasm, budget))
            })
            .join()
            .map_err(|_| HostLoadError::DescribePanicked(F::FLAVOR))?
    })
}

async fn describe_async<F: CommandFamily>(
    wasm: &[u8],
    budget: Duration,
) -> Result<PluginDescriptor, ComponentLoadError> {
    let family = F::FLAVOR;
    let runtime = FamilyRuntime::<F>::new(engine::shared_async_engine(), wasm)?;
    let (wasi, stderr) = sandbox::build_component_describe_sandbox(runtime.wasi_generations());
    let (mut store, plugin) = runtime
        .new_instance(
            wasi,
            HostServices::disabled(),
            F::Content::default(),
            None,
            budget,
        )
        .await
        .map_err(|error| HostLoadError::DescribeInstantiate {
            family,
            failure: error::classify_error(&error, false),
        })?;
    let deadline = store.data().deadline;
    let described = runtime
        .run_until(deadline, F::call_describe(&plugin, &mut store))
        .await;
    let descriptor_json = described.map_err(|error| HostLoadError::DescribeFailed {
        family,
        failure: error::classify_error(&error, store.data().limits.memory_denied),
        stderr_tail: tail_of::<F>(&stderr),
    })?;
    // Plugin-produced JSON: decoded with the tolerance plugins were built against.
    scryer_codec::json::legacy::from_slice::<PluginDescriptor>(&descriptor_json)
        .map_err(|error| HostLoadError::InvalidDescriptor { family, error }.into())
}

/// Compile (or reuse) the component off the async worker, for at most
/// `timeout`.
pub(super) async fn prepare<F: ComponentFamily>(
    wasm: Arc<Vec<u8>>,
    timeout: Duration,
) -> Result<Arc<FamilyRuntime<F>>, ComponentLoadError> {
    let family = F::FLAVOR;
    let prepare = tokio::task::spawn_blocking(move || {
        FamilyRuntime::<F>::new(engine::shared_async_engine(), &wasm)
    });
    match tokio::time::timeout(timeout, prepare).await {
        Ok(Ok(result)) => result,
        Ok(Err(error)) => Err(HostLoadError::PreparationTask { family, error }.into()),
        Err(_) => Err(HostLoadError::PreparationTimedOut {
            family,
            waited: timeout,
        }
        .into()),
    }
}

/// Instantiate the component and run one command request→response exchange.
pub(crate) async fn process_command<F: CommandFamily>(
    spec: &PluginInstanceSpec,
    request: PluginCommandRequest,
    content: F::Content,
    invocation: ComponentInvocation<'_>,
) -> AppResult<F::Reply> {
    // The span instruments the future rather than an `enter()` guard held
    // across the awaits: a guard that straddles an await is left behind on
    // whichever worker entered it once tokio moves the task, and that worker
    // then panics on the next span it opens.
    let span = F::invoke_span(&invocation);
    async {
        let started = Instant::now();
        let request_bytes = scryer_codec::json::to_vec(&request).map_err(|error| {
            AppError::Repository(format!(
                "failed to serialize {} plugin command: {error}",
                F::FLAVOR.noun()
            ))
        })?;
        // The encoded copy is the one the guest reads; holding the typed one
        // beside it for the whole call would double a payload-bearing request.
        drop(request);
        exchange::<F>(
            spec,
            Cow::Owned(request_bytes),
            content,
            &invocation,
            started,
        )
        .await
    }
    .instrument(span)
    .await
}

/// [`process_command`] for a request its caller already encoded.
pub(crate) async fn process_encoded<F: CommandFamily>(
    spec: &PluginInstanceSpec,
    request: &[u8],
    content: F::Content,
    invocation: ComponentInvocation<'_>,
) -> AppResult<F::Reply> {
    let span = F::invoke_span(&invocation);
    exchange::<F>(
        spec,
        Cow::Borrowed(request),
        content,
        &invocation,
        Instant::now(),
    )
    .instrument(span)
    .await
}

async fn exchange<F: CommandFamily>(
    spec: &PluginInstanceSpec,
    request: Cow<'_, [u8]>,
    content: F::Content,
    invocation: &ComponentInvocation<'_>,
    started: Instant,
) -> AppResult<F::Reply> {
    let request_bytes = request.len();
    let finish_error = |stderr_tail: &str, failure: &RunFailure| {
        F::failed(
            invocation,
            started.elapsed().as_millis() as u64,
            request_bytes,
            failure.kind,
        );
        F::finish_error(error::to_app_error(
            failure,
            &InvocationContext {
                plugin_kind: F::KIND,
                plugin_id: invocation.plugin_id,
                plugin_version: invocation.plugin_version,
                operation: invocation.operation,
                budget: spec.timeout,
                stderr_tail,
            },
        ))
    };

    let runtime = prepare::<F>(Arc::clone(&spec.wasm), spec.timeout)
        .await
        .map_err(|error| {
            error.into_app_error(&format!(
                "{} {}@{}",
                F::KIND.load_label(),
                invocation.plugin_id,
                invocation.plugin_version
            ))
        })?;
    if let Some(refusal) = F::refusal(&runtime.bound, &content) {
        return Err(finish_error("", &refusal));
    }

    let generations = runtime.wasi_generations();
    let PreparedComponentSandbox {
        wasi,
        stdout: _stdout,
        stderr,
        _scratch,
    } = sandbox::prepare_component_sandbox(generations, &spec.preopens).await?;

    let (mut store, plugin) = runtime
        .new_instance(
            wasi,
            F::host_services(spec),
            content,
            spec.memory_max_bytes,
            spec.timeout,
        )
        .await
        .map_err(|error| {
            finish_error(
                &tail_of::<F>(&stderr),
                &error::classify_error(&error, false),
            )
        })?;

    let deadline = store.data().deadline;
    let call_result = runtime
        .run_until(deadline, F::call_process(&plugin, &mut store, request))
        .await;
    F::after_call(
        generations,
        &mut store,
        spec.timeout.saturating_sub(started.elapsed()),
    )
    .await?;
    let denied = store.data().limits.memory_denied;
    let stderr_tail = tail_of::<F>(&stderr);
    if !stderr_tail.is_empty() {
        F::guest_stderr(invocation.plugin_id, &stderr_tail);
    }

    let response = match call_result {
        Ok(Ok(response)) => response,
        Ok(Err(error)) => {
            return Err(finish_error(
                &stderr_tail,
                &error::protocol_failure(FailureDetail::Reported {
                    family: F::FLAVOR,
                    error,
                }),
            ));
        }
        Err(error) => {
            return Err(finish_error(
                &stderr_tail,
                &error::classify_error(&error, denied),
            ));
        }
    };
    if denied {
        return Err(finish_error(
            &stderr_tail,
            &RunFailure::memory_cap_exceeded(),
        ));
    }

    // Plugin-produced JSON: decoded with the tolerance plugins were built against.
    let reply: F::Reply = scryer_codec::json::legacy::from_slice(&response).map_err(|error| {
        finish_error(
            &stderr_tail,
            &error::protocol_failure(FailureDetail::InvalidReply {
                family: F::FLAVOR,
                document: F::Reply::DOCUMENT,
                error,
            }),
        )
    })?;
    if let Some(version) = reply.abi_version()
        && version != COMMAND_ABI_VERSION
    {
        return Err(finish_error(
            &stderr_tail,
            &error::protocol_failure(FailureDetail::UnsupportedAbi {
                family: F::FLAVOR,
                version,
            }),
        ));
    }

    F::completed(
        invocation,
        &CompletedInvocation {
            contract: F::contract(&runtime.bound),
            duration_ms: started.elapsed().as_millis() as u64,
            request_bytes,
            response_bytes: response.len(),
        },
    );
    Ok(reply)
}
