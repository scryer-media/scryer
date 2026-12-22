// disk-guard: test, example and build-script code may call the filesystem directly.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

mod archive_adapter;
pub mod builtins;
mod download_client_adapter;
mod embedded_descriptor;
mod guest_path;
#[cfg(test)]
mod held_guest_tests;
mod held_payload_contract;
mod http_body;
mod indexer_actions;
mod indexer_adapter;
mod list_adapter;
mod loader;
mod login_session_carry;
mod native_indexer;
pub mod newznab_profiles;
mod notification_adapter;
mod plugin_http_host;
mod process_host;
pub mod resource_cache;
mod runtime_backing;
mod runtime_features;
mod seeding_trust;
mod socket_host;
mod subtitle_adapter;
mod subtitle_sync_adapter;
#[cfg(test)]
mod test_alloc;
mod types;
mod wasmtime_host;
#[cfg(test)]
mod wire_pin_tests;

pub use list_adapter::{
    DynamicListPluginProvider, WasmListPluginProvider, build_list_plugin_provider,
    build_list_plugin_provider_from_runtime_plugins,
};
pub use loader::DynamicArchiveExtractorPluginProvider;
pub use loader::DynamicDownloadClientPluginProvider;
pub use loader::DynamicNotificationPluginProvider;
pub use loader::DynamicPluginProvider;
pub use loader::DynamicSubtitlePluginProvider;
pub use loader::WasmArchiveExtractorPluginProvider;
pub use loader::WasmDownloadClientPluginProvider;
pub use loader::WasmIndexerPluginProvider;
pub use loader::WasmNotificationPluginProvider;
pub use loader::WasmPluginDescriptorLoader;
pub use loader::WasmSubtitlePluginProvider;
pub use loader::build_archive_extractor_plugin_provider;
pub use loader::build_archive_extractor_plugin_provider_from_runtime_plugins;
pub use loader::build_download_client_plugin_provider;
pub use loader::build_download_client_plugin_provider_from_runtime_plugins;
pub use loader::build_indexer_plugin_provider;
pub use loader::build_indexer_plugin_provider_from_runtime_plugins;
pub use loader::build_notification_plugin_provider;
pub use loader::build_notification_plugin_provider_from_runtime_plugins;
pub use loader::build_subtitle_plugin_provider;
pub use loader::build_subtitle_plugin_provider_from_runtime_plugins;
pub use loader::load_indexer_plugins;
pub use loader::schedule_plugin_rehydration;
pub use plugin_http_host::PluginHttpRuntime;
pub use plugin_http_host::shared_plugin_http_runtime;
pub use runtime_features::PLUGIN_REQUIRED_FEATURE_RELAXED_SIMD;
pub use runtime_features::PLUGIN_REQUIRED_FEATURE_SIMD128;
pub use runtime_features::PLUGIN_RUNTIME_TARGET_WASIP1;
pub use runtime_features::PLUGIN_RUNTIME_TARGET_WASIP2;
pub use runtime_features::detect_plugin_runtime_capabilities;
pub use runtime_features::detect_supported_plugin_required_features;
pub use runtime_features::supported_plugin_runtime_targets;
pub use scryer_plugin_sdk::SDK_VERSION;
pub use scryer_plugin_sdk::host_version_matches_constraint;
pub use scryer_plugin_sdk::sdk_constraint_or_legacy;
pub use scryer_plugin_sdk::validate_sdk_contract;
pub use types::{ConfigFieldDef, ConfigFieldOption};
pub use wasmtime_host::engine::{initialize_wasm_runtime, initialize_wasm_runtime_at};

mod error_reasons;
