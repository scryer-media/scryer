use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use scryer_application::{AppError, AppResult, ArchiveExtractorClient};
use scryer_plugin_sdk::{
    ArchiveExtractionLimits, ArchivePluginOperation, ArchivePluginProcessRequest,
    ArchivePluginProcessResponse, PluginDescriptor,
};

use crate::guest_path::guest_child_path;
use crate::runtime_backing::{PluginInstanceSpec, PluginRuntimeBacking, PreopenSpec};
use crate::wasmtime_host::ArchiveInvocation;
use crate::wasmtime_host::archive_component_host::process_archive_component_with_limits;

const GUEST_SOURCE_ROOT: &str = "/scryer/source";
const GUEST_OUTPUT_ROOT: &str = "/scryer/output";
const ARCHIVE_PROCESS_TIMEOUT_SECONDS: u64 = 60 * 60;
// All archive entry points share this process-local resource gate, including
// subtitles and guest command delegation. Import coordination alone cannot
// bound the combined guest memory footprint.
static ARCHIVE_INVOCATIONS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);

pub struct WasmArchiveExtractorClient {
    wasm_bytes: Arc<Vec<u8>>,
    plugin_id: String,
    plugin_version: String,
    enforced_limits: bool,
}

impl WasmArchiveExtractorClient {
    pub fn new(
        wasm_bytes: impl Into<Arc<Vec<u8>>>,
        descriptor: PluginDescriptor,
    ) -> AppResult<Self> {
        let wasm_bytes = wasm_bytes.into();
        // Classify from the artifact, not the descriptor: a descriptor alone
        // cannot tell a component from the removed core-module build, and the
        // upgrade diagnostic belongs here rather than at first extraction. An
        // archive descriptor can only select the archive component host, so the
        // selection itself is not retained — only the refusal matters.
        PluginRuntimeBacking::for_artifact(&descriptor, &wasm_bytes)
            .map_err(AppError::Repository)?;
        Ok(Self {
            wasm_bytes,
            enforced_limits: descriptor
                .archive_extractor()
                .is_some_and(|provider| provider.capabilities.enforced_limits),
            plugin_id: descriptor.id,
            plugin_version: descriptor.version,
        })
    }
}

#[async_trait]
impl ArchiveExtractorClient for WasmArchiveExtractorClient {
    async fn process(
        &self,
        request: ArchivePluginProcessRequest,
    ) -> AppResult<ArchivePluginProcessResponse> {
        self.invoke(
            request,
            ArchiveExtractionLimits::default(),
            Duration::from_secs(ARCHIVE_PROCESS_TIMEOUT_SECONDS),
        )
        .await
        .map(|(response, _)| response)
    }

    async fn process_with_limits(
        &self,
        request: ArchivePluginProcessRequest,
        limits: ArchiveExtractionLimits,
    ) -> AppResult<ArchivePluginProcessResponse> {
        self.invoke(
            request,
            limits,
            Duration::from_secs(ARCHIVE_PROCESS_TIMEOUT_SECONDS),
        )
        .await
        .map(|(response, _)| response)
    }

    async fn process_with_budget(
        &self,
        request: ArchivePluginProcessRequest,
        limits: ArchiveExtractionLimits,
        budget: Duration,
    ) -> AppResult<(ArchivePluginProcessResponse, Duration)> {
        self.invoke(request, limits, budget).await
    }
}

/// The process request as the plugin reads it: the request's own fields, plus
/// the top-level `limits` when the plugin enforces them.
#[derive(serde::Serialize)]
struct ArchiveProcessEnvelope<'a> {
    #[serde(flatten)]
    request: &'a ArchivePluginProcessRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    limits: Option<ArchiveExtractionLimits>,
}

impl WasmArchiveExtractorClient {
    async fn invoke(
        &self,
        request: ArchivePluginProcessRequest,
        limits: ArchiveExtractionLimits,
        budget: Duration,
    ) -> AppResult<(ArchivePluginProcessResponse, Duration)> {
        let prepared = PreparedArchiveRequest::new(request)?;
        let envelope = ArchiveProcessEnvelope {
            request: &prepared.request,
            limits: self.enforced_limits.then_some(limits),
        };
        let input = scryer_codec::json::to_vec(&envelope).map_err(|error| {
            AppError::Repository(format!(
                "failed to serialize archive process request: {error}"
            ))
        })?;
        let operation = operation_label(&prepared.request.operation);
        let mut spec = prepared.instance_spec(Arc::clone(&self.wasm_bytes));
        spec.timeout = budget;
        let plugin_id = self.plugin_id.clone();
        let plugin_version = self.plugin_version.clone();

        run_archive_execution(&ARCHIVE_INVOCATIONS, budget, async move {
            // Keep `prepared` alive for the invocation so the preopened paths
            // remain owned for the full plugin call.
            let _prepared = prepared;
            let invocation = ArchiveInvocation {
                plugin_id: &plugin_id,
                plugin_version: &plugin_version,
                operation,
            };
            process_archive_component_with_limits(&spec, &input, invocation, limits).await
        })
        .await
    }
}

async fn run_archive_execution<T>(
    gate: &tokio::sync::Semaphore,
    budget: Duration,
    work: impl std::future::Future<Output = AppResult<T>>,
) -> AppResult<(T, Duration)> {
    let _permit = gate
        .acquire()
        .await
        .map_err(|_| AppError::Repository("archive execution coordinator is closed".into()))?;
    let started = tokio::time::Instant::now();
    let response = tokio::time::timeout(budget, work).await.map_err(|_| {
        AppError::archive_extraction_timed_out(format!(
            "archive plugin execution budget of {} seconds exhausted",
            budget.as_secs()
        ))
    })??;
    Ok((response, started.elapsed()))
}

fn operation_label(operation: &ArchivePluginOperation) -> &'static str {
    match operation {
        ArchivePluginOperation::Inspect { .. } => "Inspect",
        ArchivePluginOperation::ExtractArchive { .. } => "ExtractArchive",
    }
}

struct PreparedArchiveRequest {
    request: ArchivePluginProcessRequest,
    source_root: Option<PathBuf>,
    output_root: Option<PathBuf>,
}

impl PreparedArchiveRequest {
    fn new(request: ArchivePluginProcessRequest) -> AppResult<Self> {
        match request.operation {
            ArchivePluginOperation::Inspect {
                source_dir,
                archive_path,
            } => {
                let source_root = PathBuf::from(source_dir);
                let archive_path = archive_path
                    .map(|path| map_child_path(Path::new(&source_root), Path::new(&path)))
                    .transpose()?;
                Ok(Self {
                    request: ArchivePluginProcessRequest {
                        operation: ArchivePluginOperation::Inspect {
                            source_dir: GUEST_SOURCE_ROOT.to_string(),
                            archive_path,
                        },
                    },
                    source_root: Some(source_root),
                    output_root: None,
                })
            }
            ArchivePluginOperation::ExtractArchive {
                archive_path,
                output_dir,
                format,
                password,
            } => {
                let archive_path = PathBuf::from(archive_path);
                let source_root = archive_path.parent().unwrap_or_else(|| Path::new("."));
                let source_root = source_root.to_path_buf();
                let guest_archive_path = map_child_path(&source_root, &archive_path)?;
                Ok(Self {
                    request: ArchivePluginProcessRequest {
                        operation: ArchivePluginOperation::ExtractArchive {
                            archive_path: guest_archive_path,
                            output_dir: GUEST_OUTPUT_ROOT.to_string(),
                            format,
                            password,
                        },
                    },
                    source_root: Some(source_root),
                    output_root: Some(PathBuf::from(output_dir)),
                })
            }
        }
    }

    /// Express this request's sandbox + timeout requirements as a runtime
    /// spec. Archive plugins only extract from a read-only source into a
    /// writable output; PAR2 repair/normalization is native Scryer work.
    fn instance_spec(&self, wasm: Arc<Vec<u8>>) -> PluginInstanceSpec {
        let mut preopens = Vec::new();
        if let Some(source_root) = &self.source_root {
            preopens.push(PreopenSpec::read_only(
                source_root.clone(),
                GUEST_SOURCE_ROOT,
            ));
        }
        if let Some(output_root) = &self.output_root {
            preopens.push(PreopenSpec::writable(
                output_root.clone(),
                GUEST_OUTPUT_ROOT,
            ));
        }
        PluginInstanceSpec {
            wasm,
            preopens,
            timeout: Duration::from_secs(ARCHIVE_PROCESS_TIMEOUT_SECONDS),
            // None = the host's provisional default cap;
            // operator-overridable.
            memory_max_bytes: None,
            // Archive extractors are the terminal delegation boundary. Keeping
            // host services disabled prevents extractor -> host -> extractor
            // recursion even when the invoking plugin used host extraction.
            command_host: crate::wasmtime_host::command_host::CommandHost::disabled(),
        }
    }
}

fn map_child_path(root: &Path, path: &Path) -> AppResult<String> {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    let relative = path.strip_prefix(root).map_err(|_| {
        AppError::validation_refused(
            crate::error_reasons::PluginHostReason::ArchivePathOutsideRoot,
            format!(
                "archive plugin path '{}' is outside allowed root '{}'",
                scryer_application::redact_archive_diagnostic(&path.to_string_lossy()),
                scryer_application::redact_archive_diagnostic(&root.to_string_lossy())
            ),
        )
    })?;
    if !is_safe_relative_plugin_path(relative) {
        return Err(AppError::validation_refused(
            crate::error_reasons::PluginHostReason::ArchivePathUnsafe,
            format!(
                "archive plugin path '{}' is not a safe relative path",
                scryer_application::redact_archive_diagnostic(&path.to_string_lossy())
            ),
        ));
    }
    Ok(guest_child_path(GUEST_SOURCE_ROOT, relative))
}

fn is_safe_relative_plugin_path(path: &Path) -> bool {
    path.components().all(|component| {
        matches!(
            component,
            std::path::Component::Normal(_) | std::path::Component::CurDir
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn queued_archive_work_does_not_consume_execution_budget() {
        use std::future::Future;
        let gate = tokio::sync::Semaphore::new(0);
        // An already exhausted budget must not expire while awaiting admission.
        // The immediately ready work completes once admitted, without timing
        // assumptions or a test-only runtime feature.
        let work = run_archive_execution(&gate, Duration::ZERO, async { Ok(42) });
        tokio::pin!(work);
        std::future::poll_fn(|cx| {
            assert!(work.as_mut().poll(cx).is_pending());
            std::task::Poll::Ready(())
        })
        .await;
        gate.add_permits(1);
        assert_eq!(work.await.unwrap().0, 42);
    }

    #[test]
    fn archive_adapter_path_failures_redact_names_but_guest_paths_remain_literal() {
        let root = Path::new("/synthetic/allowed{{synthetic-root-secret}}");
        for path in [
            Path::new("/other/release{{synthetic-secret}}.rar"),
            Path::new("../release{{synthetic-secret}}.rar"),
        ] {
            let error = map_child_path(root, path).unwrap_err().to_string();
            assert!(!error.contains("synthetic-secret"));
            assert!(!error.contains("synthetic-root-secret"));
            assert!(error.contains("[redacted]"));
        }
        assert_eq!(
            map_child_path(root, Path::new("release{{synthetic-secret}}.rar")).unwrap(),
            "/scryer/source/release{{synthetic-secret}}.rar"
        );
    }

    #[test]
    fn guest_archive_paths_use_forward_slashes_on_every_host() {
        let root = std::env::temp_dir().join("synthetic-subtitle-scratch");
        let nested = root.join("Season Pack").join("synthetic-pack.zip");
        let guest = map_child_path(&root, &nested).unwrap();
        assert_eq!(guest, "/scryer/source/Season Pack/synthetic-pack.zip");
        assert!(!guest.contains('\\'), "{guest}");
        assert_eq!(
            guest_child_path(GUEST_SOURCE_ROOT, Path::new("./synthetic-pack.zip")),
            "/scryer/source/synthetic-pack.zip"
        );
    }

    #[test]
    fn archive_envelope_adds_limits_only_when_enforced() {
        let request = ArchivePluginProcessRequest {
            operation: ArchivePluginOperation::Inspect {
                source_dir: "/scryer/source".to_string(),
                archive_path: None,
            },
        };
        let plain = scryer_codec::json::to_string(&ArchiveProcessEnvelope {
            request: &request,
            limits: None,
        })
        .unwrap();
        assert_eq!(
            plain,
            scryer_codec::json::to_string(&request).unwrap(),
            "without limits the envelope is the request itself"
        );
        let limited = scryer_codec::json::to_string(&ArchiveProcessEnvelope {
            request: &request,
            limits: Some(ArchiveExtractionLimits {
                max_input_bytes: 1,
                max_output_bytes: 2,
                max_entries: 3,
                max_directories: 4,
                max_scratch_bytes: 5,
            }),
        })
        .unwrap();
        let expected_prefix = plain.strip_suffix('}').unwrap();
        assert_eq!(
            limited,
            format!(
                "{expected_prefix},\"limits\":{{\"max_input_bytes\":1,\"max_output_bytes\":2,\"max_entries\":3,\"max_directories\":4,\"max_scratch_bytes\":5}}}}"
            )
        );
    }
}
