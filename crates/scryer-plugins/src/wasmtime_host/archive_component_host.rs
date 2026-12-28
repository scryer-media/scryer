//! Host for archive-extractor components.
//!
//! The sandbox is a read-only source preopen, a writable output preopen, a
//! private `TMPDIR` scratch dir, a memory cap, and an epoch deadline. The
//! crypto/CRC cores back the world's `crypto` import.
//!
//! Four package versions are served. `@1.1.0` adds the catalog `crc` import;
//! its world exports are identical to `@1.0.0`, so both `crypto`
//! interfaces are registered in one linker and a single `@1.1.0` export
//! binding drives either kind of guest.
//!
//! `@1.2.0` adds the `scryer:payload/held` import to 1.1. An extractor's
//! content is in its preopened directories, so the interface has nothing to
//! hold and every call answers `not-available`.
//!
//! `@1.3.0` imports what 1.2 does and makes `process` an `async func`. The type
//! of that export tells it apart, and only its extractors may use Preview 3
//! files: from the plain function of the earlier versions a guest cannot wait
//! for such a read or write to end, so one built that way is refused.
//!
//! Instance-per-request: one `process` call per plugin invocation, then the whole `Store` is dropped.

use std::sync::Arc;
use std::time::{Duration, Instant};

use scryer_application::{AppError, AppResult};
use scryer_plugin_sdk::{ArchiveExtractionLimits, ArchivePluginProcessResponse, PluginDescriptor};
use tracing::Instrument;
use wasmtime::component::{HasSelf, Linker, ResourceTable};
use wasmtime::{Engine, Store, UpdateDeadline};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

use crate::runtime_backing::PluginInstanceSpec;
use crate::wasmtime_host::archive_filesystem_limits::{FilesystemLimits, LimitsFilesystem};
use crate::wasmtime_host::error::ComponentLoadError;
use crate::wasmtime_host::held_payload::HeldPayloads;
use crate::wasmtime_host::held_payload_host::{self, HeldAccess, HoldsPayloads, PayloadEgress};
use crate::wasmtime_host::host_services::HostServices;
use crate::wasmtime_host::module_cache::CompiledModule;
use crate::wasmtime_host::sandbox::{self, HostLimits, PreparedComponentSandbox};
use crate::wasmtime_host::wasi::{self, CapturedOutput, WasiGenerations};
use crate::wasmtime_host::{crypto_host, engine, error, module_cache};

mod contract_v1_0 {
    wasmtime::component::bindgen!({
        world: "scryer:archive/archive-extractor@1.0.0",
        path: "wit/archive-v1.0.0",
        exports: { default: async },
    });
}

mod contract_v1_1 {
    wasmtime::component::bindgen!({
        world: "scryer:archive/archive-extractor@1.1.0",
        path: "wit/archive-v1.1.0",
        imports: { "scryer:archive/crypto.crc": trappable },
        exports: { default: async },
    });
}

mod contract_v1_3 {
    wasmtime::component::bindgen!({
        world: "scryer:archive/archive-extractor@1.3.0",
        // The imports are those of 1.1 and the held payload interface, whose
        // hosts are registered for the earlier versions.
        path: ["wit/payload-v1.0.0", "wit/archive-v1.1.0", "wit/archive-v1.3.0"],
        exports: { default: async },
    });
}

use self::contract_v1_0::scryer::archive::crypto as crypto_v1_0;
use self::contract_v1_1::InvocationError;
use self::contract_v1_1::scryer::archive::crypto as crypto_v1_1;

/// Describe runs reuse the 10s describe budget of every other backing.
const DESCRIBE_TIMEOUT: Duration = Duration::from_secs(10);

/// Amount of guest stderr forwarded to tracing / attached to error messages.
const STDERR_TAIL_BYTES: usize = 8 * 1024;

/// Identifying context for one archive component invocation.
pub(crate) struct ArchiveInvocation<'a> {
    pub(crate) plugin_id: &'a str,
    pub(crate) plugin_version: &'a str,
    pub(crate) operation: &'a str,
}

/// Compile-and-link validation for an archive component artifact, mirroring
/// `validate_indexer_component`.
pub(crate) fn validate_archive_component(wasm: &[u8]) -> Result<(), ComponentLoadError> {
    ArchiveComponentRuntime::new(engine::shared_async_engine(), wasm).map(|_| ())
}

/// Store data for one archive component invocation.
pub(crate) struct ArchiveComponentCtx {
    table: ResourceTable,
    wasi: WasiCtx,
    limits: HostLimits,
    filesystem_limits: FilesystemLimits,
}

impl WasiView for ArchiveComponentCtx {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl LimitsFilesystem for ArchiveComponentCtx {
    fn filesystem_limits(&mut self) -> &mut FilesystemLimits {
        &mut self.filesystem_limits
    }
}

impl HoldsPayloads for ArchiveComponentCtx {
    /// A closed store, and no way out: the family has no content to hold and no
    /// HTTP of its own.
    fn held_access(&self) -> HeldAccess {
        HeldAccess {
            payloads: HeldPayloads::default(),
            egress: PayloadEgress::Services(HostServices::disabled()),
        }
    }
}

impl crypto_v1_0::Host for ArchiveComponentCtx {
    fn aes_cbc_decrypt(
        &mut self,
        key: Vec<u8>,
        iv: Vec<u8>,
        data: Vec<u8>,
    ) -> Result<Vec<u8>, crypto_v1_0::AesError> {
        use crypto_v1_0::AesError;
        crypto_host::aes_cbc_decrypt(&key, &iv, &data).map_err(|error| match error {
            crypto_host::AesDecryptError::KeyLength => AesError::BadKeyLength,
            crypto_host::AesDecryptError::BlockAlignment => AesError::BadBlockLength,
            crypto_host::AesDecryptError::IvLength => AesError::BadIvLength,
        })
    }

    fn crc32(&mut self, seed: u32, data: Vec<u8>) -> u32 {
        crypto_host::crc32(seed, &data)
    }
}

impl crypto_v1_1::Host for ArchiveComponentCtx {
    fn aes_cbc_decrypt(
        &mut self,
        key: Vec<u8>,
        iv: Vec<u8>,
        data: Vec<u8>,
    ) -> Result<Vec<u8>, crypto_v1_1::AesError> {
        use crypto_v1_1::AesError;
        crypto_host::aes_cbc_decrypt(&key, &iv, &data).map_err(|error| match error {
            crypto_host::AesDecryptError::KeyLength => AesError::BadKeyLength,
            crypto_host::AesDecryptError::BlockAlignment => AesError::BadBlockLength,
            crypto_host::AesDecryptError::IvLength => AesError::BadIvLength,
        })
    }

    fn crc32(&mut self, seed: u32, data: Vec<u8>) -> u32 {
        crypto_host::crc32(seed, &data)
    }

    fn crc(
        &mut self,
        algorithm: crypto_v1_1::CrcAlgorithm,
        seed: Option<u64>,
        data: Vec<u8>,
    ) -> wasmtime::Result<Result<u64, crypto_v1_1::CrcError>> {
        match crypto_host::crc(catalog_algorithm(algorithm), seed, &data) {
            Ok(checksum) => Ok(Ok(checksum)),
            Err(crypto_host::CrcError::SeedOutOfRange) => {
                Ok(Err(crypto_v1_1::CrcError::SeedOutOfRange))
            }
            // Unreachable through `catalog_algorithm`, which names only
            // catalog variants; trap rather than panic the host if it drifts.
            Err(crypto_host::CrcError::UnsupportedAlgorithm) => Err(wasmtime::Error::msg(
                "archive crc algorithm has no crc-turbo catalog entry",
            )),
        }
    }
}

/// The WIT `crc-algorithm` case for each `crc-turbo` catalog variant of the
/// same name.
const fn catalog_algorithm(algorithm: crypto_v1_1::CrcAlgorithm) -> crc_turbo::CrcAlgorithm {
    use crc_turbo::CrcAlgorithm as Fast;
    use crypto_v1_1::CrcAlgorithm as Wit;
    match algorithm {
        Wit::Crc16Arc => Fast::Crc16Arc,
        Wit::Crc16Cdma2000 => Fast::Crc16Cdma2000,
        Wit::Crc16Cms => Fast::Crc16Cms,
        Wit::Crc16Dds110 => Fast::Crc16Dds110,
        Wit::Crc16DectR => Fast::Crc16DectR,
        Wit::Crc16DectX => Fast::Crc16DectX,
        Wit::Crc16Dnp => Fast::Crc16Dnp,
        Wit::Crc16En13757 => Fast::Crc16En13757,
        Wit::Crc16Genibus => Fast::Crc16Genibus,
        Wit::Crc16Gsm => Fast::Crc16Gsm,
        Wit::Crc16Ibm3740 => Fast::Crc16Ibm3740,
        Wit::Crc16IbmSdlc => Fast::Crc16IbmSdlc,
        Wit::Crc16IsoIec144433A => Fast::Crc16IsoIec144433A,
        Wit::Crc16Kermit => Fast::Crc16Kermit,
        Wit::Crc16Lj1200 => Fast::Crc16Lj1200,
        Wit::Crc16M17 => Fast::Crc16M17,
        Wit::Crc16MaximDow => Fast::Crc16MaximDow,
        Wit::Crc16Mcrf4xx => Fast::Crc16Mcrf4xx,
        Wit::Crc16Modbus => Fast::Crc16Modbus,
        Wit::Crc16Nrsc5 => Fast::Crc16Nrsc5,
        Wit::Crc16OpensafetyA => Fast::Crc16OpensafetyA,
        Wit::Crc16OpensafetyB => Fast::Crc16OpensafetyB,
        Wit::Crc16Profibus => Fast::Crc16Profibus,
        Wit::Crc16Riello => Fast::Crc16Riello,
        Wit::Crc16SpiFujitsu => Fast::Crc16SpiFujitsu,
        Wit::Crc16T10Dif => Fast::Crc16T10Dif,
        Wit::Crc16Teledisk => Fast::Crc16Teledisk,
        Wit::Crc16Tms37157 => Fast::Crc16Tms37157,
        Wit::Crc16Umts => Fast::Crc16Umts,
        Wit::Crc16Usb => Fast::Crc16Usb,
        Wit::Crc16Xmodem => Fast::Crc16Xmodem,
        Wit::Crc32Aixm => Fast::Crc32Aixm,
        Wit::Crc32Autosar => Fast::Crc32Autosar,
        Wit::Crc32Base91D => Fast::Crc32Base91D,
        Wit::Crc32Bzip2 => Fast::Crc32Bzip2,
        Wit::Crc32CdRomEdc => Fast::Crc32CdRomEdc,
        Wit::Crc32Cksum => Fast::Crc32Cksum,
        Wit::Crc32Iscsi => Fast::Crc32Iscsi,
        Wit::Crc32IsoHdlc => Fast::Crc32IsoHdlc,
        Wit::Crc32Jamcrc => Fast::Crc32Jamcrc,
        Wit::Crc32Mef => Fast::Crc32Mef,
        Wit::Crc32Mpeg2 => Fast::Crc32Mpeg2,
        Wit::Crc32Xfer => Fast::Crc32Xfer,
        Wit::Crc64Ecma182 => Fast::Crc64Ecma182,
        Wit::Crc64GoIso => Fast::Crc64GoIso,
        Wit::Crc64Ms => Fast::Crc64Ms,
        Wit::Crc64Nvme => Fast::Crc64Nvme,
        Wit::Crc64Redis => Fast::Crc64Redis,
        Wit::Crc64We => Fast::Crc64We,
        Wit::Crc64Xz => Fast::Crc64Xz,
    }
}

/// The export bindings: one serves 1.0, 1.1 and 1.2, which export the same
/// functions and differ in their imports only.
enum ArchiveInstancePre {
    V1_1(contract_v1_1::ArchiveExtractorPre<ArchiveComponentCtx>),
    V1_3(contract_v1_3::ArchiveExtractorPre<ArchiveComponentCtx>),
}

enum ArchivePlugin {
    V1_1(contract_v1_1::ArchiveExtractor),
    V1_3(contract_v1_3::ArchiveExtractor),
}

/// A compiled archive component plus its pre-instantiated world binding.
pub(crate) struct ArchiveComponentRuntime {
    module: Arc<CompiledModule>,
    instance_pre: ArchiveInstancePre,
}

impl ArchiveComponentRuntime {
    /// The runtime for `wasm`, linked once per cached module and shared by
    /// every invocation of the same bytes. Each invocation still builds its own
    /// `Store`, so nothing a guest does outlives it.
    pub(crate) fn new(engine: &Engine, wasm: &[u8]) -> Result<Arc<Self>, ComponentLoadError> {
        let (module, runtime) =
            module_cache::binding_for(module_cache::ModuleFlavor::Archive, wasm, |module| {
                Self::link(engine, Arc::clone(module))
            })?;
        if !Engine::same(module.component.engine(), engine) {
            return Err(
                "archive component cache returned an artifact for a different engine".into(),
            );
        }
        Ok(runtime)
    }

    fn link(engine: &Engine, module: Arc<CompiledModule>) -> Result<Self, ComponentLoadError> {
        if !Engine::same(module.component.engine(), engine) {
            return Err(
                "archive component cache returned an artifact for a different engine".into(),
            );
        }
        let mut linker = Linker::new(engine);
        wasi::add_to_linker(module.wasi, &mut linker)?;
        wasi::add_filesystem_limits_to_linker(module.wasi, &mut linker)?;
        contract_v1_0::ArchiveExtractor::add_to_linker::<
            ArchiveComponentCtx,
            HasSelf<ArchiveComponentCtx>,
        >(&mut linker, |ctx| ctx)
        .map_err(|error| format!("failed to register archive 1.0 component host: {error:#}"))?;
        contract_v1_1::ArchiveExtractor::add_to_linker::<
            ArchiveComponentCtx,
            HasSelf<ArchiveComponentCtx>,
        >(&mut linker, |ctx| ctx)
        .map_err(|error| format!("failed to register archive 1.1 component host: {error:#}"))?;
        held_payload_host::add_to_linker(&mut linker)
            .map_err(|error| format!("failed to register archive payload host: {error:#}"))?;
        let raw_instance_pre = linker
            .instantiate_pre(&module.component)
            .map_err(|error| format!("failed to preinstantiate archive component: {error:#}"))?;
        let instance_pre = if wasi::process_is_async(&module.component) == Some(true) {
            contract_v1_3::ArchiveExtractorPre::new(raw_instance_pre)
                .map(ArchiveInstancePre::V1_3)
                .map_err(|error| {
                    format!(
                        "archive component exports do not match scryer:archive/archive-extractor@1.3.0: {error:#}"
                    )
                })?
        } else {
            contract_v1_1::ArchiveExtractorPre::new(raw_instance_pre)
                .map(ArchiveInstancePre::V1_1)
                .map_err(|error| {
                    format!(
                        "archive component exports do not match scryer:archive/archive-extractor@1.1.0 (or @1.0.0): {error:#}"
                    )
                })?
        };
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
        memory_max_bytes: Option<usize>,
        deadline: tokio::time::Instant,
        filesystem_limits: ArchiveExtractionLimits,
    ) -> Result<(Store<ArchiveComponentCtx>, ArchivePlugin), wasmtime::Error> {
        let mut store = Store::new(
            self.module.component.engine(),
            ArchiveComponentCtx {
                table: ResourceTable::new(),
                wasi,
                limits: HostLimits::new(memory_max_bytes),
                filesystem_limits: FilesystemLimits::new(filesystem_limits),
            },
        );
        store.limiter(|ctx: &mut ArchiveComponentCtx| &mut ctx.limits);
        configure_epoch_deadline(&mut store, deadline);
        let generations = self.wasi_generations();
        let plugin = match &self.instance_pre {
            ArchiveInstancePre::V1_1(instance_pre) => {
                wasi::run_guest(generations, instance_pre.instantiate_async(&mut store))
                    .await
                    .map(ArchivePlugin::V1_1)?
            }
            ArchiveInstancePre::V1_3(instance_pre) => {
                wasi::run_guest(generations, instance_pre.instantiate_async(&mut store))
                    .await
                    .map(ArchivePlugin::V1_3)?
            }
        };
        Ok((store, plugin))
    }
}

/// CPU-bound guests must return control often enough for the enclosing job's
/// timeout or cancellation to drop the invocation future. Keep the trap
/// deadline fixed across these yields rather than renewing the runtime budget.
fn configure_epoch_deadline<T: Send + 'static>(
    store: &mut Store<T>,
    deadline: tokio::time::Instant,
) {
    store.set_epoch_deadline(1);
    store.epoch_deadline_callback(move |_| {
        if tokio::time::Instant::now() >= deadline {
            Ok(UpdateDeadline::Interrupt)
        } else {
            Ok(UpdateDeadline::YieldCustom(
                1,
                Box::pin(tokio::task::yield_now()),
            ))
        }
    });
}

/// Call `describe`, a plain function in every version.
async fn call_describe(
    store: &mut Store<ArchiveComponentCtx>,
    plugin: &ArchivePlugin,
) -> Result<Vec<u8>, wasmtime::Error> {
    match plugin {
        ArchivePlugin::V1_1(plugin) => plugin.call_describe(&mut *store).await,
        ArchivePlugin::V1_3(plugin) => plugin.call_describe(&mut *store).await,
    }
}

/// Call `process` on whichever version the artifact was bound to.
///
/// The epoch deadline ends a guest that is running. An `async` export also
/// waits, for a read, a write or a timer, and no guest code runs then to reach
/// an epoch check, so that call is bounded by the same deadline here as well.
/// Both ends are the same trap to the caller.
async fn call_process(
    store: &mut Store<ArchiveComponentCtx>,
    plugin: &ArchivePlugin,
    request: &[u8],
    deadline: tokio::time::Instant,
) -> Result<Result<Vec<u8>, &'static str>, wasmtime::Error> {
    match plugin {
        ArchivePlugin::V1_1(plugin) => plugin
            .call_process(&mut *store, request)
            .await
            .map(|result| result.map_err(invocation_error_label)),
        ArchivePlugin::V1_3(plugin) => {
            let request = request.to_vec();
            let call = store
                .run_concurrent(async move |accessor| plugin.call_process(accessor, request).await);
            tokio::time::timeout_at(deadline, call)
                .await
                .map_err(|_| wasmtime::Error::from(wasmtime::Trap::Interrupt))??
                .map(|result| result.map_err(invocation_error_label_v1_3))
        }
    }
}

/// Extract a descriptor from an archive component through the world's
/// `describe` export.
///
/// The loader's descriptor path is synchronous while component guests run on
/// the async engine, so the call is driven on a private current-thread runtime
/// on its own thread. That is safe from inside a Tokio worker (no nested
/// `block_on`) and from a plain thread alike; describe happens on install and
/// reload, never per invocation.
pub(crate) fn archive_component_describe(
    wasm: &[u8],
) -> Result<PluginDescriptor, ComponentLoadError> {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|error| {
                        format!("failed to start archive component describe runtime: {error}")
                    })?;
                runtime.block_on(describe_async(wasm))
            })
            .join()
            .map_err(|_| "archive component describe thread panicked".to_string())?
    })
}

async fn describe_async(wasm: &[u8]) -> Result<PluginDescriptor, ComponentLoadError> {
    let runtime = ArchiveComponentRuntime::new(engine::shared_async_engine(), wasm)?;
    let (wasi, stderr) = sandbox::build_component_describe_sandbox(runtime.wasi_generations());
    let (mut store, plugin) = runtime
        .instantiate(
            wasi,
            None,
            tokio::time::Instant::now() + DESCRIBE_TIMEOUT,
            ArchiveExtractionLimits::default(),
        )
        .await
        .map_err(|error| {
            format!("failed to instantiate archive component for describe: {error:#}")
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
            "archive component describe failed ({:?}): {}{}",
            failure.kind,
            failure.detail,
            stderr_suffix(&stderr_tail)
        )
    })?;
    // Plugin-produced JSON: decoded with the tolerance plugins were built against.
    let descriptor = scryer_codec::json::legacy::from_slice::<PluginDescriptor>(&descriptor_json)
        .map_err(|error| {
        format!("archive component describe returned invalid PluginDescriptor JSON: {error}")
    })?;
    Ok(descriptor)
}

/// Compile (or reuse) the component off the async worker, bounded by `timeout`.
async fn prepare_archive_component(
    wasm: Arc<Vec<u8>>,
    timeout: Duration,
) -> Result<Arc<ArchiveComponentRuntime>, ComponentLoadError> {
    let prepare = tokio::task::spawn_blocking(move || {
        ArchiveComponentRuntime::new(engine::shared_async_engine(), &wasm)
    });
    match tokio::time::timeout(timeout, prepare).await {
        Ok(Ok(result)) => result,
        Ok(Err(error)) => Err(format!("archive component preparation task failed: {error}").into()),
        Err(_) => Err(format!(
            "timed out waiting for archive component rehydration after {} ms",
            timeout.as_millis()
        )
        .into()),
    }
}

/// Instantiate the archive component and run one request→response exchange.
#[cfg(test)]
pub(crate) async fn process_archive_component(
    spec: &PluginInstanceSpec,
    request_json: &[u8],
    invocation: ArchiveInvocation<'_>,
) -> AppResult<ArchivePluginProcessResponse> {
    process_archive_component_with_limits(
        spec,
        request_json,
        invocation,
        ArchiveExtractionLimits::default(),
    )
    .await
}

pub(crate) async fn process_archive_component_with_limits(
    spec: &PluginInstanceSpec,
    request_json: &[u8],
    invocation: ArchiveInvocation<'_>,
    filesystem_limits: ArchiveExtractionLimits,
) -> AppResult<ArchivePluginProcessResponse> {
    let span = tracing::info_span!(
        "archive_plugin_invoke",
        plugin_id = invocation.plugin_id,
        plugin_version = invocation.plugin_version,
        operation = invocation.operation,
    );
    // The span instruments the future rather than an `enter()` guard held
    // across the awaits below: a guard that straddles an await is left behind
    // on whichever worker entered it once tokio moves the task, and that
    // worker then panics on the next span it opens.
    instrumented_archive_component(spec, request_json, invocation, filesystem_limits)
        .instrument(span)
        .await
}

async fn instrumented_archive_component(
    spec: &PluginInstanceSpec,
    request_json: &[u8],
    invocation: ArchiveInvocation<'_>,
    filesystem_limits: ArchiveExtractionLimits,
) -> AppResult<ArchivePluginProcessResponse> {
    let started = Instant::now();
    let request_len = request_json.len();

    let runtime = prepare_archive_component(Arc::clone(&spec.wasm), spec.timeout)
        .await
        .map_err(|error| {
            error.into_app_error(&format!(
                "archive extractor plugin {}@{}",
                invocation.plugin_id, invocation.plugin_version
            ))
        })?;

    let PreparedComponentSandbox {
        wasi,
        stdout: _stdout,
        stderr,
        _scratch,
    } = sandbox::prepare_component_sandbox(runtime.wasi_generations(), &spec.preopens).await?;

    let deadline = tokio::time::Instant::now() + spec.timeout;
    let (mut store, plugin) = match runtime
        .instantiate(wasi, spec.memory_max_bytes, deadline, filesystem_limits)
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
        call_process(&mut store, &plugin, request_json, deadline),
    )
    .await;
    // A guest may return while retaining a nonblocking file stream. Finish
    // admitted writes before output validation or publication observes it.
    let remaining = spec.timeout.saturating_sub(started.elapsed());
    tokio::time::timeout(
        remaining,
        wasi::settle_filesystem_writes(runtime.wasi_generations(), store.data_mut()),
    )
    .await
    .map_err(|_| {
        AppError::archive_extraction_timed_out(
            "archive output writes exceeded the extraction execution budget",
        )
    })?
    .map_err(|_| AppError::Repository("archive output write failed".into()))?;
    filesystem_limit_outcome(store.data().filesystem_limits.denied)?;
    let denied = store.data().limits.memory_denied;
    let stderr_tail = tail_of(&stderr);

    if !stderr_tail.is_empty() {
        tracing::debug!(
            target: "scryer_plugins::archive",
            plugin_id = invocation.plugin_id,
            stderr = %scryer_application::redact_archive_diagnostic(&stderr_tail),
            "archive plugin stderr",
        );
    }

    let response_bytes = match call_result {
        Ok(Ok(response_bytes)) => response_bytes,
        Ok(Err(invocation_error)) => {
            let failure =
                error::protocol_failure(format!("archive component reported {invocation_error}"));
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
    let response: ArchivePluginProcessResponse =
        match scryer_codec::json::legacy::from_slice(&response_bytes) {
            Ok(response) => response,
            Err(error) => {
                let failure = error::protocol_failure(format!(
                    "archive component returned invalid ArchivePluginProcessResponse JSON: {error}"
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

    tracing::debug!(
        target: "scryer_plugins::archive",
        plugin_id = invocation.plugin_id,
        plugin_version = invocation.plugin_version,
        operation = invocation.operation,
        duration_ms = started.elapsed().as_millis() as u64,
        request_bytes = request_len,
        response_bytes = response_bytes.len(),
        disposition = "ok",
        "archive plugin invocation complete",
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

const fn invocation_error_label_v1_3(error: contract_v1_3::InvocationError) -> &'static str {
    match error {
        contract_v1_3::InvocationError::Failed => "failed",
        contract_v1_3::InvocationError::Cancelled => "cancelled",
        contract_v1_3::InvocationError::InvalidResponse => "invalid-response",
    }
}

fn finish_error(
    invocation: &ArchiveInvocation<'_>,
    budget: Duration,
    stderr_tail: &str,
    failure: &error::RunFailure,
    started: Instant,
    request_len: usize,
) -> AppError {
    tracing::debug!(
        target: "scryer_plugins::archive",
        plugin_id = invocation.plugin_id,
        plugin_version = invocation.plugin_version,
        operation = invocation.operation,
        duration_ms = started.elapsed().as_millis() as u64,
        request_bytes = request_len,
        disposition = ?failure.kind,
        "archive plugin invocation failed",
    );
    let diagnostic = error::to_app_error(
        failure,
        &error::InvocationContext {
            plugin_kind: error::PluginHostKind::ArchiveExtractor,
            plugin_id: invocation.plugin_id,
            plugin_version: invocation.plugin_version,
            operation: invocation.operation,
            budget,
            stderr_tail,
        },
    );
    match diagnostic {
        AppError::Repository(message) => {
            AppError::Repository(scryer_application::redact_archive_diagnostic(&message))
        }
        AppError::RepositoryFailure { message, kind } => AppError::repository_failure(
            kind,
            scryer_application::redact_archive_diagnostic(&message),
        ),
        AppError::RepositoryFailed { message, reason } => AppError::RepositoryFailed {
            message: scryer_application::redact_archive_diagnostic(&message),
            reason,
        },
        other => other,
    }
}

fn stderr_suffix(stderr_tail: &str) -> String {
    if stderr_tail.is_empty() {
        String::new()
    } else {
        format!("; guest stderr: {stderr_tail}")
    }
}

/// An archive whose output outgrows the extraction quota fails the same way
/// on every attempt, so a denial is an extraction failure, never a retryable
/// repository error.
fn filesystem_limit_outcome(denied: bool) -> AppResult<()> {
    if denied {
        return Err(AppError::ArchiveExtractionFailed {
            message: "archive output exceeded the extraction filesystem limit".into(),
        });
    }
    Ok(())
}

/// Size-capped, lossy tail of a captured output pipe.
fn tail_of(pipe: &CapturedOutput) -> String {
    let bytes = pipe.contents();
    diagnostic_tail(&bytes)
}

fn diagnostic_tail(bytes: &[u8]) -> String {
    let safe =
        scryer_application::redact_archive_diagnostic(&scryer_codec::text::utf8_lossy(bytes));
    let mut start = safe.len().saturating_sub(STDERR_TAIL_BYTES);
    while !safe.is_char_boundary(start) {
        start += 1;
    }
    safe[start..].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_plugin_sdk::{
        ArchivePluginOperation, ArchivePluginProcessRequest, ArchivePluginStatus,
    };
    use std::assert_matches;

    /// The contract is published with the plugin development kit, which carries
    /// its own copy. An edit here alone would make the two differ.
    #[test]
    fn the_1_3_contract_is_the_published_one() {
        let contract = include_bytes!("../../wit/archive-v1.3.0/archive.wit");
        assert_eq!(
            blake3::hash(contract).to_hex().as_str(),
            "c2af75faca9a72332ea89b8ea803a2f53b6ea8cae103da94ac7de8461fd40fec"
        );
    }

    #[test]
    fn a_filesystem_quota_denial_is_an_extraction_failure() {
        assert!(filesystem_limit_outcome(false).is_ok());
        assert_matches!(
            filesystem_limit_outcome(true),
            Err(AppError::ArchiveExtractionFailed { .. })
        );
    }

    #[test]
    fn diagnostic_tail_redacts_before_truncating_password_annotations() {
        for annotation in [
            "{{synthetic-secret}}",
            " password=synthetic-secret",
            " / synthetic-secret",
        ] {
            let diagnostic = format!("prefix{annotation}{}", "界".repeat(STDERR_TAIL_BYTES / 3));
            let tail = diagnostic_tail(diagnostic.as_bytes());
            assert!(!tail.contains("synthetic-secret"));
            assert!(tail.len() <= STDERR_TAIL_BYTES);
        }
        let tail = diagnostic_tail("界".repeat(STDERR_TAIL_BYTES).as_bytes());
        assert!(!tail.contains(char::REPLACEMENT_CHARACTER));
        assert!(tail.len() <= STDERR_TAIL_BYTES);
    }

    async fn epoch_loop() -> (Store<()>, wasmtime::TypedFunc<(), ()>) {
        let mut config = wasmtime::Config::new();
        config.epoch_interruption(true);
        let engine = Engine::new(&config).expect("test engine");
        let wasm = wat::parse_str(
            r#"(module
                (import "" "tick" (func $tick))
                (func (export "run")
                    (loop $again (call $tick) (br $again))))"#,
        )
        .expect("epoch-loop fixture");
        let module = wasmtime::Module::new(&engine, &wasm).expect("test module");
        let mut store = Store::new(&engine, ());
        let tick_engine = engine.clone();
        // Guest execution advances epochs itself, avoiding a real clock or
        // ticker thread and making the interruption boundary deterministic.
        let tick = wasmtime::Func::wrap(&mut store, move || tick_engine.increment_epoch());
        let instance = wasmtime::Instance::new_async(&mut store, &module, &[tick.into()])
            .await
            .expect("test instance");
        let run = instance
            .get_typed_func::<(), ()>(&mut store, "run")
            .expect("test export");
        (store, run)
    }

    #[tokio::test]
    async fn epoch_yield_allows_outer_timeout_to_cancel_cpu_bound_guest() {
        let (mut store, run) = epoch_loop().await;
        configure_epoch_deadline(
            &mut store,
            tokio::time::Instant::now() + Duration::from_hours(1),
        );
        // The guest is polled first, then the already-expired outer timer.
        // A cooperative epoch yield lets that timer cancel the whole call
        // despite the guest's much later independent trap deadline.
        let result = tokio::time::timeout(Duration::ZERO, run.call_async(&mut store, ())).await;
        assert!(result.is_err(), "outer timeout must regain control");
    }

    #[tokio::test]
    async fn epoch_yield_preserves_absolute_trap_deadline() {
        let (mut store, run) = epoch_loop().await;
        configure_epoch_deadline(&mut store, tokio::time::Instant::now());
        let failure = run
            .call_async(&mut store, ())
            .await
            .expect_err("expired deadline must trap rather than yield indefinitely");
        assert_eq!(
            failure.downcast_ref::<wasmtime::Trap>(),
            Some(&wasmtime::Trap::Interrupt)
        );
    }

    /// Guest memory layout for the hand-built fixture component below.
    const DESCRIPTOR_PTR: usize = 0;
    const OK_RESPONSE_PTR: usize = 8192;
    const FAIL_RESPONSE_PTR: usize = 12288;
    const CRC_INPUT_PTR: usize = 16384;
    const AES_KEY_PTR: usize = 16400;
    const AES_IV_PTR: usize = 16416;
    const AES_CIPHERTEXT_PTR: usize = 16432;
    const DESCRIBE_RETURN_PTR: usize = 20480;
    const PROCESS_RETURN_PTR: usize = 20496;
    const AES_RETURN_PTR: usize = 20512;
    const CRC_RETURN_PTR: usize = 20528;
    const CRC_REJECT_RETURN_PTR: usize = 20544;

    /// NIST SP 800-38A AES-128-CBC vector — the same one `crypto_host`'s unit
    /// tests use, so a mismatch means the WIT binding mangled the buffers
    /// rather than that the core is wrong.
    const AES_KEY_HEX: &str = "2b7e151628aed2a6abf7158809cf4f3c";
    const AES_IV_HEX: &str = "000102030405060708090a0b0c0d0e0f";
    const AES_CIPHERTEXT_HEX: &str =
        "7649abac8119b246cee98e9b12e9197d5086cb9b507219ee95db113a917678b2";
    /// First eight plaintext bytes (`6bc1bee22e409f96`) as a little-endian i64.
    const AES_PLAINTEXT_HEAD_LE: u64 = 0x969f_402e_e2be_c16b;
    const CRC_CHECK_INPUT: &str = "123456789";
    const CRC_CHECK_VALUE: u32 = 0xcbf4_3926;
    /// CRC-64/XZ catalog check value of `123456789`.
    const CRC64_XZ_CHECK_VALUE: u64 = 0x995d_c9bb_df19_39fa;

    /// Which `scryer:archive/crypto` package the fixture imports.
    #[derive(Clone, Copy)]
    enum Contract {
        V1_0,
        V1_1,
    }

    /// The `crc-algorithm` cases in declaration order, read from the WIT so
    /// the fixture's enum type is always the one the host links.
    fn crc_algorithm_cases() -> Vec<&'static str> {
        let wit = include_str!("../../wit/archive-v1.1.0/archive.wit");
        let body = wit
            .split_once("enum crc-algorithm {")
            .and_then(|(_, rest)| rest.split_once('}'))
            .map(|(body, _)| body)
            .expect("archive 1.1.0 WIT declares crc-algorithm");
        body.lines()
            .map(|line| line.trim().trim_end_matches(','))
            .filter(|line| !line.is_empty() && !line.starts_with("//"))
            .collect()
    }

    fn crc_case_index(name: &str) -> usize {
        crc_algorithm_cases()
            .iter()
            .position(|case| *case == name)
            .expect("crc-algorithm case exists")
    }

    fn hex_bytes(input: &str) -> Vec<u8> {
        (0..input.len())
            .step_by(2)
            .map(|idx| u8::from_str_radix(&input[idx..idx + 2], 16).expect("hex digit"))
            .collect()
    }

    /// WAT data-string escaping: every byte as `\xx`.
    fn wat_bytes(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("\\{byte:02x}")).collect()
    }

    fn archive_descriptor_json() -> String {
        let descriptor = PluginDescriptor {
            settings: Vec::new(),
            id: "fixture-archive".to_string(),
            name: "Fixture Archive".to_string(),
            version: "1.0.0".to_string(),
            sdk_version: scryer_plugin_sdk::SDK_VERSION.to_string(),
            sdk_constraint: scryer_plugin_sdk::current_sdk_constraint(),
            socket_permissions: Vec::new(),
            provider: scryer_plugin_sdk::ProviderDescriptor::ArchiveExtractor(
                scryer_plugin_sdk::ArchiveExtractorDescriptor {
                    provider_type: "archive-extraction".to_string(),
                    provider_aliases: Vec::new(),
                    config_fields: Vec::new(),
                    default_base_url: None,
                    allowed_hosts: Vec::new(),
                    capabilities: scryer_plugin_sdk::ArchiveExtractorCapabilities::default(),
                },
            ),
        };
        serde_json::to_string(&descriptor).expect("fixture descriptor must serialize")
    }

    /// A minimal but real `scryer:archive/archive-extractor@1.0.0` component.
    ///
    /// `describe` returns a static descriptor document. `process` gates its
    /// response on three facts that only a correctly wired host can make true:
    /// the request bytes arrived (first byte is `{`), `crc32` returned the IEEE
    /// check value, and `aes-cbc-decrypt` returned the NIST plaintext. It
    /// answers `status: ok` when all three hold and `status: failed` otherwise,
    /// so the assertion is about the binding, not about a trap.
    ///
    /// The `V1_1` contract additionally gates on the catalog `crc` import:
    /// `crc(crc64-xz, none, "123456789")` must return the CRC-64/XZ check
    /// value, and `crc(crc16-arc, some(0x10000), ..)` must be rejected with
    /// `seed-out-of-range`.
    fn fixture_component_wat(
        contract: Contract,
        descriptor_json: &str,
        ok_json: &str,
        fail_json: &str,
    ) -> String {
        let key = hex_bytes(AES_KEY_HEX);
        let iv = hex_bytes(AES_IV_HEX);
        let ciphertext = hex_bytes(AES_CIPHERTEXT_HEX);
        let (version, crc_types, crc_export, crc_lower, crc_core_import, crc_checks, crc_with) =
            match contract {
                Contract::V1_0 => ("1.0.0", String::new(), "", "", "", String::new(), ""),
                Contract::V1_1 => (
                    "1.1.0",
                    format!(
                        r#"(type (enum {cases}))
    (export "crc-algorithm" (type (eq 2)))
    (type (enum "seed-out-of-range"))
    (export "crc-error" (type (eq 4)))"#,
                        cases = crc_algorithm_cases()
                            .iter()
                            .map(|case| format!("\"{case}\""))
                            .collect::<Vec<_>>()
                            .join(" "),
                    ),
                    r#"(export "crc" (func
      (param "algorithm" 3)
      (param "seed" (option u64))
      (param "data" (list u8))
      (result (result u64 (error 5)))))"#,
                    r#"(core func $crc_any_low (canon lower (func $crypto "crc") (memory $mem)))"#,
                    r#"(import "crypto" "crc" (func $crc_any (param i32 i32 i64 i32 i32 i32)))"#,
                    format!(
                        r#";; Host catalog CRC-64/XZ must produce the check value.
      (call $crc_any
        (i32.const {crc64_xz}) (i32.const 0) (i64.const 0)
        (i32.const {crc_ptr}) (i32.const {crc_len}) (i32.const {crc_ret}))
      (if (i32.ne (i32.load8_u (i32.const {crc_ret})) (i32.const 0))
        (then (return (call $fail))))
      (if (i64.ne (i64.load (i32.const {crc_ret_val})) (i64.const {crc64_check}))
        (then (return (call $fail))))
      ;; A seed wider than CRC-16 must come back as seed-out-of-range.
      (call $crc_any
        (i32.const {crc16_arc}) (i32.const 1) (i64.const 0x10000)
        (i32.const {crc_ptr}) (i32.const {crc_len}) (i32.const {reject_ret}))
      (if (i32.ne (i32.load8_u (i32.const {reject_ret})) (i32.const 1))
        (then (return (call $fail))))
      (if (i32.ne (i32.load8_u (i32.const {reject_ret_val})) (i32.const 0))
        (then (return (call $fail))))"#,
                        crc64_xz = crc_case_index("crc64-xz"),
                        crc16_arc = crc_case_index("crc16-arc"),
                        crc_ptr = CRC_INPUT_PTR,
                        crc_len = CRC_CHECK_INPUT.len(),
                        crc_ret = CRC_RETURN_PTR,
                        crc_ret_val = CRC_RETURN_PTR + 8,
                        crc64_check = CRC64_XZ_CHECK_VALUE as i64,
                        reject_ret = CRC_REJECT_RETURN_PTR,
                        reject_ret_val = CRC_REJECT_RETURN_PTR + 8,
                    ),
                    r#"(export "crc" (func $crc_any_low))"#,
                ),
            };
        format!(
            r#"(component
  (import "scryer:archive/crypto@{version}" (instance $crypto
    (type (enum "bad-key-length" "bad-block-length" "bad-iv-length"))
    (export "aes-error" (type (eq 0)))
    {crc_types}
    (export "aes-cbc-decrypt" (func
      (param "key" (list u8))
      (param "iv" (list u8))
      (param "data" (list u8))
      (result (result (list u8) (error 1)))))
    (export "crc32" (func (param "seed" u32) (param "data" (list u8)) (result u32)))
    {crc_export}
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

  (core func $crc_low (canon lower (func $crypto "crc32") (memory $mem)))
  (core func $aes_low
    (canon lower (func $crypto "aes-cbc-decrypt") (memory $mem) (realloc $realloc)))
  {crc_lower}

  (core module $main
    (import "libc" "memory" (memory 2))
    (import "crypto" "crc32" (func $crc (param i32 i32 i32) (result i32)))
    (import "crypto" "aes" (func $aes (param i32 i32 i32 i32 i32 i32 i32)))
    {crc_core_import}
    (data (i32.const {descriptor_ptr}) "{descriptor}")
    (data (i32.const {ok_ptr}) "{ok}")
    (data (i32.const {fail_ptr}) "{fail}")
    (data (i32.const {crc_ptr}) "{crc_input}")
    (data (i32.const {key_ptr}) "{key}")
    (data (i32.const {iv_ptr}) "{iv}")
    (data (i32.const {ct_ptr}) "{ciphertext}")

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
      ;; The request must have crossed the boundary as JSON.
      (if (i32.eqz (local.get $len)) (then (return (call $fail))))
      (if (i32.ne (i32.load8_u (local.get $ptr)) (i32.const 123))
        (then (return (call $fail))))
      ;; Host CRC-32 must produce the IEEE check value.
      (if (i32.ne
            (call $crc (i32.const 0) (i32.const {crc_ptr}) (i32.const {crc_len}))
            (i32.const {crc_check}))
        (then (return (call $fail))))
      ;; Host AES-CBC must produce the NIST plaintext.
      (call $aes
        (i32.const {key_ptr}) (i32.const {key_len})
        (i32.const {iv_ptr}) (i32.const {iv_len})
        (i32.const {ct_ptr}) (i32.const {ct_len})
        (i32.const {aes_ret}))
      (if (i32.ne (i32.load8_u (i32.const {aes_ret})) (i32.const 0))
        (then (return (call $fail))))
      (if (i32.ne (i32.load (i32.const {aes_ret_len})) (i32.const {ct_len}))
        (then (return (call $fail))))
      (if (i64.ne
            (i64.load (i32.load (i32.const {aes_ret_ptr})))
            (i64.const {plaintext_head}))
        (then (return (call $fail))))
      {crc_checks}
      (call $respond (i32.const {ok_ptr}) (i32.const {ok_len})))
  )
  (core instance $maini (instantiate $main
    (with "libc" (instance $libci))
    (with "crypto" (instance
      (export "crc32" (func $crc_low))
      (export "aes" (func $aes_low))
      {crc_with}))))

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
            crc_ptr = CRC_INPUT_PTR,
            crc_input = CRC_CHECK_INPUT,
            crc_len = CRC_CHECK_INPUT.len(),
            crc_check = CRC_CHECK_VALUE,
            key_ptr = AES_KEY_PTR,
            key = wat_bytes(&key),
            key_len = key.len(),
            iv_ptr = AES_IV_PTR,
            iv = wat_bytes(&iv),
            iv_len = iv.len(),
            ct_ptr = AES_CIPHERTEXT_PTR,
            ciphertext = wat_bytes(&ciphertext),
            ct_len = ciphertext.len(),
            plaintext_head = AES_PLAINTEXT_HEAD_LE as i64,
            describe_ret = DESCRIBE_RETURN_PTR,
            describe_ret_len = DESCRIBE_RETURN_PTR + 4,
            process_ret = PROCESS_RETURN_PTR,
            process_ret_ptr = PROCESS_RETURN_PTR + 4,
            process_ret_len = PROCESS_RETURN_PTR + 8,
            aes_ret = AES_RETURN_PTR,
            aes_ret_ptr = AES_RETURN_PTR + 4,
            aes_ret_len = AES_RETURN_PTR + 8,
        )
    }

    fn fixture_component() -> Vec<u8> {
        fixture_component_for(Contract::V1_0)
    }

    fn fixture_component_for(contract: Contract) -> Vec<u8> {
        let ok = r#"{"status":"ok","files":[{"relative_path":"movie.mkv","size":7}]}"#;
        let fail = r#"{"status":"failed","message":"host crypto binding mismatch"}"#;
        wat::parse_str(fixture_component_wat(
            contract,
            &archive_descriptor_json(),
            ok,
            fail,
        ))
        .expect("fixture archive component WAT must assemble")
    }

    fn test_spec(wasm: Vec<u8>) -> PluginInstanceSpec {
        PluginInstanceSpec {
            wasm: Arc::new(wasm),
            preopens: Vec::new(),
            timeout: Duration::from_secs(30),
            memory_max_bytes: None,
            host_services: crate::wasmtime_host::host_services::HostServices::disabled(),
        }
    }

    fn inspect_request_json() -> String {
        serde_json::to_string(&ArchivePluginProcessRequest {
            operation: ArchivePluginOperation::Inspect {
                source_dir: "/scryer/source".to_string(),
                archive_path: None,
            },
        })
        .expect("request must serialize")
    }

    #[test]
    fn a_core_module_archive_artifact_fails_world_validation() {
        let core_module = wat::parse_str(r#"(module (memory (export "memory") 1))"#)
            .expect("core module WAT must parse");

        let error = validate_archive_component(&core_module)
            .expect_err("a core module must not validate as an archive component");
        assert!(
            error.to_string().contains("component") || error.to_string().contains("compile"),
            "{error}"
        );
    }

    #[test]
    fn an_arbitrary_component_fails_world_validation() {
        let wasm = wat::parse_str("(component)").expect("component WAT must parse");

        let error = validate_archive_component(&wasm)
            .expect_err("an arbitrary component must not pass archive-world validation");
        assert!(
            error.to_string().contains("exports do not match"),
            "{error}"
        );
    }

    #[test]
    fn the_fixture_component_passes_world_validation() {
        validate_archive_component(&fixture_component())
            .expect("the fixture must satisfy scryer:archive/archive-extractor@1.0.0");
    }

    #[test]
    fn the_1_1_fixture_component_passes_world_validation() {
        validate_archive_component(&fixture_component_for(Contract::V1_1))
            .expect("the fixture must satisfy scryer:archive/archive-extractor@1.1.0");
    }

    #[test]
    fn describe_returns_the_guest_descriptor() {
        let descriptor = archive_component_describe(&fixture_component())
            .expect("the fixture must self-describe through the world's describe export");

        assert_eq!(descriptor.id, "fixture-archive");
        assert_matches!(
            descriptor.provider,
            scryer_plugin_sdk::ProviderDescriptor::ArchiveExtractor(_)
        );
    }

    /// The end-to-end host path: the request crosses as JSON, both crypto
    #[tokio::test(flavor = "multi_thread")]
    async fn published_archive_contract_without_enforced_limits_remains_usable() {
        use scryer_application::ArchiveExtractorClient;
        let descriptor: PluginDescriptor =
            serde_json::from_str(&archive_descriptor_json()).unwrap();
        assert!(
            !descriptor
                .archive_extractor()
                .unwrap()
                .capabilities
                .enforced_limits
        );
        let request = inspect_request_json();
        // This guest rejects any extension of its original JSON request.
        let wat = fixture_component_wat(
            Contract::V1_0,
            &archive_descriptor_json(),
            r#"{"status":"ok","files":[]}"#,
            r#"{"status":"failed","message":"unexpected request extension"}"#,
        )
        .replace(
            ";; The request must have crossed the boundary as JSON.",
            &format!(
                "(if (i32.ne (local.get $len) (i32.const {})) (then (return (call $fail))))",
                request.len()
            ),
        );
        let client = crate::archive_adapter::WasmArchiveExtractorClient::new(
            wat::parse_str(wat).unwrap(),
            descriptor,
        )
        .unwrap();
        let source = tempfile::tempdir().unwrap();
        let response = client
            .process_with_limits(
                ArchivePluginProcessRequest {
                    operation: ArchivePluginOperation::Inspect {
                        source_dir: source.path().to_string_lossy().into_owned(),
                        archive_path: None,
                    },
                },
                scryer_plugin_sdk::ArchiveExtractionLimits::default(),
            )
            .await
            .unwrap();
        assert_eq!(response.status, ArchivePluginStatus::Ok);
    }

    /// The end-to-end host path: the request crosses as JSON, both crypto
    /// imports are callable and numerically correct, and the response
    /// deserializes into the SDK type.
    #[tokio::test(flavor = "multi_thread")]
    async fn process_round_trips_json_and_serves_the_crypto_imports() {
        let spec = test_spec(fixture_component());
        let response = process_archive_component(
            &spec,
            inspect_request_json().as_bytes(),
            ArchiveInvocation {
                plugin_id: "fixture-archive",
                plugin_version: "1.0.0",
                operation: "Inspect",
            },
        )
        .await
        .expect("the fixture component must complete one process exchange");

        assert_eq!(
            response.status,
            ArchivePluginStatus::Ok,
            "a non-ok status means the request or a crypto import did not arrive intact: {:?}",
            response.message
        );
        assert_eq!(response.files.len(), 1);
        assert_eq!(response.files[0].relative_path, "movie.mkv");
    }

    /// A 1.1.0 guest gets the catalog `crc` import alongside the 1.0.0 pair,
    /// with results and the seed-range error crossing the binding intact.
    #[tokio::test(flavor = "multi_thread")]
    async fn process_serves_the_1_1_catalog_crc_import() {
        let spec = test_spec(fixture_component_for(Contract::V1_1));
        let response = process_archive_component(
            &spec,
            inspect_request_json().as_bytes(),
            ArchiveInvocation {
                plugin_id: "fixture-archive",
                plugin_version: "1.0.0",
                operation: "Inspect",
            },
        )
        .await
        .expect("the 1.1 fixture component must complete one process exchange");

        assert_eq!(
            response.status,
            ArchivePluginStatus::Ok,
            "a non-ok status means a crypto or crc import did not arrive intact: {:?}",
            response.message
        );
    }

    /// A `process` response that is not a `ArchivePluginProcessResponse` is a
    /// protocol failure, not a silent empty result.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_non_json_process_response_is_a_protocol_failure() {
        let wasm = wat::parse_str(fixture_component_wat(
            Contract::V1_0,
            &archive_descriptor_json(),
            "not json at all",
            "not json either",
        ))
        .expect("fixture archive component WAT must assemble");
        let spec = test_spec(wasm);

        let error = process_archive_component(
            &spec,
            inspect_request_json().as_bytes(),
            ArchiveInvocation {
                plugin_id: "fixture-archive",
                plugin_version: "1.0.0",
                operation: "Inspect",
            },
        )
        .await
        .expect_err("a malformed response document must fail the invocation");

        assert!(
            error.to_string().contains("ArchivePluginProcessResponse"),
            "{error}"
        );
    }

    /// 1.2 imports the held payload interface, which has nothing to hold here:
    /// an extractor is told so, and works as before otherwise.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_1_2_component_runs_and_finds_no_payloads() {
        use crate::held_guest_tests::{FAULT, GuestReply, GuestWorld, HeldStep, guest};

        let mut descriptor: PluginDescriptor =
            serde_json::from_str(&archive_descriptor_json()).expect("a descriptor");
        let scryer_plugin_sdk::ProviderDescriptor::ArchiveExtractor(extractor) =
            &mut descriptor.provider
        else {
            panic!("the fixture is an archive extractor");
        };
        extractor.capabilities.host_held_payload = true;
        for (steps, status, message) in [
            // Ignored for a number the store does not know, and so harmless.
            (
                HeldStep::Release { payload: 0 },
                ArchivePluginStatus::Ok,
                None,
            ),
            (
                HeldStep::Create,
                ArchivePluginStatus::Failed,
                Some("refused aa"),
            ),
        ] {
            let wasm = guest(
                GuestWorld::Archive,
                &descriptor,
                &[steps],
                GuestReply::whole(r#"{"status":"ok"}"#),
                &format!(r#"{{"status":"failed","message":"refused {FAULT}"}}"#),
            );
            assert!(
                archive_component_describe(&wasm)
                    .expect("the component describes itself")
                    .host_held_payload()
            );
            let response = process_archive_component(
                &test_spec(wasm),
                inspect_request_json().as_bytes(),
                ArchiveInvocation {
                    plugin_id: "fixture-archive",
                    plugin_version: "1.0.0",
                    operation: "Inspect",
                },
            )
            .await
            .expect("a reply");
            assert_eq!(response.status, status);
            assert_eq!(response.message.as_deref(), message);
        }
    }
}
