//! Runtime-strategy seam.
//!
//! A `PluginInstanceSpec` describes an instantiation in runtime-agnostic terms;
//! a `PluginRuntimeBacking` says which runtime executes it. Adapters express
//! their sandbox/timeout requirements through the spec so every family's
//! component host is handed the same shape.
//!
//! Every plugin is a WebAssembly component, and each family has its own world
//! and its own component host. [`require_component`] is the one place that
//! refuses a file that is not a component.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use scryer_plugin_sdk::{PluginDescriptor, ProviderDescriptor};

use crate::loader::PluginLoadError;
use crate::wasmtime_host::component_host::is_component_binary;
use crate::wasmtime_host::host_services::HostServices;

/// One preopened directory mapping for a plugin instance.
#[derive(Debug, Clone)]
pub(crate) struct PreopenSpec {
    pub(crate) host_path: PathBuf,
    pub(crate) guest_path: String,
    /// `false` = read-only (wasmtime `DirPerms::READ`).
    pub(crate) writable: bool,
    /// The download-client setting this folder comes from, when it is one.
    /// A folder the operator chose can be missing or closed to Scryer, so
    /// failing to open it is a refusal naming that setting, not a host fault.
    pub(crate) client_folder: Option<ClientFolderOrigin>,
}

/// Where a client folder preopen comes from, for the refusal when it cannot
/// be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ClientFolderOrigin {
    /// The setting's key.
    pub(crate) setting: String,
    /// The folder as saved, without surrounding blanks.
    pub(crate) folder: String,
}

impl PreopenSpec {
    pub(crate) fn read_only(host_path: impl Into<PathBuf>, guest_path: impl Into<String>) -> Self {
        Self {
            host_path: host_path.into(),
            guest_path: guest_path.into(),
            writable: false,
            client_folder: None,
        }
    }

    pub(crate) fn writable(host_path: impl Into<PathBuf>, guest_path: impl Into<String>) -> Self {
        Self {
            host_path: host_path.into(),
            guest_path: guest_path.into(),
            writable: true,
            client_folder: None,
        }
    }

    /// A folder from a download client's own settings. `path` is the folder
    /// in normal form; the plugin reaches it under that same path. `origin`
    /// keeps the setting and the folder as saved for a refusal.
    pub(crate) fn client_folder(path: &str, writable: bool, origin: ClientFolderOrigin) -> Self {
        Self {
            host_path: PathBuf::from(path),
            guest_path: path.to_string(),
            writable,
            client_folder: Some(origin),
        }
    }
}

/// Runtime-agnostic description of a single plugin invocation.
#[derive(Clone)]
pub(crate) struct PluginInstanceSpec {
    /// The verified artifact bytes (from `LoadedPlugin::materialize_wasm()`).
    pub(crate) wasm: Arc<Vec<u8>>,
    pub(crate) preopens: Vec<PreopenSpec>,
    pub(crate) timeout: Duration,
    /// Hard memory cap; `None` = the runtime's default cap.
    pub(crate) memory_max_bytes: Option<usize>,
    /// Descriptor-scoped native host services for component guests.
    pub(crate) host_services: HostServices,
}

/// Which component host executes a `PluginInstanceSpec`.
///
/// One variant per family world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PluginRuntimeBacking {
    /// `scryer:archive/archive-extractor@1.2.0` (and its 1.0 and 1.1 predecessors).
    Archive,
    /// `scryer:indexer/indexer-plugin@1.2.0` (and its 1.0 and 1.1 predecessors).
    Indexer,
    /// `scryer:subtitle/subtitle-provider@1.2.0` (and its 1.0 and 1.1 predecessors).
    Subtitle,
    /// `scryer:download-client/download-client@1.1.0` (and its 1.0 predecessor).
    DownloadClient,
    /// `scryer:notification/notification@1.1.0` (and its 1.0 predecessor).
    Notification,
    /// `scryer:lists/list-provider@1.1.0` (and its 1.0 predecessor).
    List,
}

/// Refuse a file that is not a WebAssembly component.
///
/// Raised before anything else is read from the file, so the refusal is the
/// same whether or not the file carries a descriptor, and whatever family it
/// was meant for.
pub(crate) fn require_component(wasm: &[u8]) -> Result<(), PluginLoadError> {
    if is_component_binary(wasm) {
        Ok(())
    } else {
        Err(PluginLoadError::NotAComponent)
    }
}

impl PluginRuntimeBacking {
    /// Select the component host for one artifact, or refuse a file that is not
    /// a component.
    ///
    /// The component funnel is per-family by descriptor, not one catch-all:
    /// each family has its own world, so accepting an artifact here is the same
    /// statement as "a host exists for that world". Every `ProviderDescriptor`
    /// variant names one — so this `match` has no fallback arm on purpose,
    /// and a family added to the SDK fails to compile here until its world
    /// exists rather than silently reporting "components are not supported for
    /// you".
    pub(crate) fn for_artifact(
        descriptor: &PluginDescriptor,
        wasm: &[u8],
    ) -> Result<Self, PluginLoadError> {
        require_component(wasm)?;
        Ok(match descriptor.provider {
            ProviderDescriptor::Indexer(_) => Self::Indexer,
            ProviderDescriptor::ArchiveExtractor(_) => Self::Archive,
            ProviderDescriptor::Subtitle(_) => Self::Subtitle,
            ProviderDescriptor::DownloadClient(_) => Self::DownloadClient,
            ProviderDescriptor::Notification(_) => Self::Notification,
            ProviderDescriptor::ListProvider(_) => Self::List,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use scryer_plugin_sdk::SubtitleProviderMode;

    /// Valid WebAssembly that is not a component.
    fn core_module() -> Vec<u8> {
        wat::parse_str(r#"(module (memory (export "memory") 1))"#)
            .expect("core module WAT must parse")
    }

    fn component() -> Vec<u8> {
        wat::parse_str("(component)").expect("component WAT must parse")
    }

    fn descriptor_with(provider: ProviderDescriptor) -> PluginDescriptor {
        PluginDescriptor {
            settings: Vec::new(),
            id: "fixture".to_string(),
            name: "Fixture".to_string(),
            version: "1.0.0".to_string(),
            sdk_version: scryer_plugin_sdk::SDK_VERSION.to_string(),
            sdk_constraint: scryer_plugin_sdk::current_sdk_constraint(),
            socket_permissions: Vec::new(),
            provider,
        }
    }

    fn indexer_descriptor() -> PluginDescriptor {
        descriptor_with(ProviderDescriptor::Indexer(
            scryer_plugin_sdk::IndexerDescriptor {
                provider_type: "fixture-indexer".to_string(),
                provider_aliases: Vec::new(),
                provider_profiles: Vec::new(),
                search_semantics_version: None,
                strategy_plan: None,
                source_kind: scryer_plugin_sdk::IndexerSourceKind::default(),
                capabilities: scryer_plugin_sdk::IndexerCapabilities::default(),
                scoring_policies: Vec::new(),
                config_fields: Vec::new(),
                allowed_hosts: Vec::new(),
                rate_limit_seconds: None,
            },
        ))
    }

    fn archive_descriptor() -> PluginDescriptor {
        descriptor_with(ProviderDescriptor::ArchiveExtractor(
            scryer_plugin_sdk::ArchiveExtractorDescriptor {
                provider_type: "archive-extraction".to_string(),
                provider_aliases: Vec::new(),
                config_fields: Vec::new(),
                default_base_url: None,
                allowed_hosts: Vec::new(),
                capabilities: scryer_plugin_sdk::ArchiveExtractorCapabilities::default(),
            },
        ))
    }

    fn download_client_descriptor() -> PluginDescriptor {
        descriptor_with(ProviderDescriptor::DownloadClient(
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
        ))
    }

    fn notification_descriptor() -> PluginDescriptor {
        descriptor_with(ProviderDescriptor::Notification(
            scryer_plugin_sdk::NotificationDescriptor {
                provider_type: "fixture-notification".to_string(),
                provider_aliases: Vec::new(),
                config_fields: Vec::new(),
                default_base_url: None,
                allowed_hosts: Vec::new(),
                capabilities: scryer_plugin_sdk::NotificationCapabilities::default(),
            },
        ))
    }

    fn list_descriptor() -> PluginDescriptor {
        descriptor_with(ProviderDescriptor::ListProvider(
            serde_json::from_value(serde_json::json!({ "provider_type": "fixture-lists" }))
                .expect("minimal list descriptor"),
        ))
    }

    fn subtitle_descriptor(mode: SubtitleProviderMode) -> PluginDescriptor {
        descriptor_with(ProviderDescriptor::Subtitle(
            scryer_plugin_sdk::SubtitleDescriptor {
                provider_type: "fixture-subtitles".to_string(),
                provider_aliases: Vec::new(),
                config_fields: Vec::new(),
                default_base_url: None,
                allowed_hosts: Vec::new(),
                capabilities: scryer_plugin_sdk::SubtitleCapabilities {
                    mode,
                    ..Default::default()
                },
            },
        ))
    }

    /// The component funnel is per-family: each family's component artifact
    /// selects that family's host, and nothing else.
    #[test]
    fn each_family_component_selects_its_own_component_backing() {
        let component = component();
        for (descriptor, expected) in [
            (indexer_descriptor(), PluginRuntimeBacking::Indexer),
            (archive_descriptor(), PluginRuntimeBacking::Archive),
            (
                subtitle_descriptor(SubtitleProviderMode::Catalog),
                PluginRuntimeBacking::Subtitle,
            ),
            (
                download_client_descriptor(),
                PluginRuntimeBacking::DownloadClient,
            ),
            (
                notification_descriptor(),
                PluginRuntimeBacking::Notification,
            ),
            (list_descriptor(), PluginRuntimeBacking::List),
        ] {
            assert_eq!(
                PluginRuntimeBacking::for_artifact(&descriptor, &component)
                    .expect("a component artifact must select a runtime"),
                expected,
                "{} selected the wrong component host",
                descriptor.provider_type()
            );
        }
    }

    /// Every family refuses a file that is not a component when its runtime is
    /// selected, with the same typed error.
    #[test]
    fn every_family_refuses_a_file_that_is_not_a_component() {
        for wasm in [core_module(), b"not WebAssembly".to_vec(), Vec::new()] {
            for descriptor in [
                indexer_descriptor(),
                archive_descriptor(),
                subtitle_descriptor(SubtitleProviderMode::Catalog),
                subtitle_descriptor(SubtitleProviderMode::Sync),
                download_client_descriptor(),
                notification_descriptor(),
                list_descriptor(),
            ] {
                assert_matches!(
                    PluginRuntimeBacking::for_artifact(&descriptor, &wasm),
                    Err(PluginLoadError::NotAComponent),
                    "{} accepted a file that is not a component",
                    descriptor.provider_type()
                );
            }
        }
    }

    /// The subtitle mode does not select a runtime: a sync provider runs on the
    /// same host as every other subtitle provider.
    #[test]
    fn a_sync_subtitle_descriptor_selects_the_subtitle_runtime() {
        let descriptor = subtitle_descriptor(SubtitleProviderMode::Sync);

        assert_matches!(
            PluginRuntimeBacking::for_artifact(&descriptor, &component()),
            Ok(PluginRuntimeBacking::Subtitle)
        );
    }
}
