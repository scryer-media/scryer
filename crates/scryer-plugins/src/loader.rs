use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::{Arc, LazyLock};
use std::time::Instant;

use scryer_application::{
    AppError, AppResult, ArchiveExtractorClient, ArchiveExtractorPluginProvider,
    ArchiveExtractorSelection, DownloadClient, DownloadClientPluginProvider, ExternalPluginWasm,
    IndexerClient, IndexerErrorRecorder, IndexerPluginProvider, IndexerStatsTracker,
    NotificationClient, NotificationPluginProvider, NullIndexerErrorRecorder,
    NullIndexerStatsTracker, PluginDescriptorLoader, RuntimePluginLoad, SubtitlePluginProvider,
    SubtitleProviderClient, SubtitleSyncClient,
};
use scryer_domain::{
    DownloadClientConfig, IndexerConfig, NotificationChannelConfig, PluginHostBindingId,
    ProxyConfig, SubtitleProviderConfig,
};
use tracing::{debug, info, warn};

use crate::archive_adapter::WasmArchiveExtractorClient;
use crate::download_client_adapter::WasmDownloadClient;
use crate::embedded_descriptor::embedded_descriptor_from_wasm;
use crate::held_payload_contract::{HeldPayloadRefusal, check_held_payload_contract};
use crate::indexer_adapter::WasmIndexerClient;
use crate::notification_adapter::WasmNotificationClient;
use crate::process_host::ProcessHost;
use crate::runtime_backing::{PluginInstanceSpec, PluginRuntimeBacking, require_component};
use crate::socket_host::SocketHost;
use crate::subtitle_adapter::WasmSubtitleClient;
use crate::subtitle_sync_adapter::WasmSubtitleSyncClient;
use crate::types::{
    ArchivePluginFormat, ConfigFieldRole, ConfigFieldValueSource, PluginDescriptor,
    PluginHostBindingId as SdkHostBinding, PluginKind, ProviderDescriptor, SDK_VERSION,
    SubtitleProviderMode, config_fields_to_domain, indexer_capabilities_to_domain,
    plugin_descriptor_sdk_constraint, validate_plugin_descriptor_sdk_contract,
};
use crate::wasmtime_host::error::{ComponentLoadError, unsupported_wasi_refusal};
use crate::wasmtime_host::module_cache::{self, ModuleFlavor, RehydrationArtifact};
use crate::wasmtime_host::wasi::UnsupportedWasi;

const INDEXER_PLUGIN_TYPES: &[&str] = &[
    "indexer",
    "usenet_indexer",
    "torrent_indexer",
    "http_indexer",
];

/// Schedule process-local module rehydration for the persisted plugins the
/// boot load put into service. Built-in indexers run natively and have no
/// module to compile. Registration happens synchronously before the
/// background worker starts so a request can wait for its own shared task
/// instead of compiling an artifact independently.
pub fn schedule_plugin_rehydration(runtime_plugins: &[RuntimePluginLoad]) {
    let artifacts = runtime_plugins
        .iter()
        .filter_map(|plugin| {
            let flavor = match module_flavor_for_artifact(&plugin.descriptor, &plugin.wasm_bytes) {
                Ok(flavor) => flavor,
                Err(error) => {
                    warn!(
                        plugin_id = plugin.descriptor.id.as_str(),
                        plugin_version = plugin.descriptor.version.as_str(),
                        error = %error,
                        "skipping persisted plugin artifact rehydration"
                    );
                    return None;
                }
            };
            Some(RehydrationArtifact {
                plugin_id: plugin.descriptor.id.clone(),
                plugin_version: plugin.descriptor.version.clone(),
                flavor,
                wasm: plugin.wasm_bytes.clone(),
            })
        })
        .collect::<Vec<_>>();

    module_cache::schedule_rehydration(artifacts);
}

fn module_flavor_for_artifact(
    descriptor: &PluginDescriptor,
    wasm: &[u8],
) -> Result<ModuleFlavor, PluginLoadError> {
    Ok(
        match PluginRuntimeBacking::for_artifact(descriptor, wasm)? {
            PluginRuntimeBacking::Indexer => ModuleFlavor::Indexer,
            PluginRuntimeBacking::Archive => ModuleFlavor::Archive,
            PluginRuntimeBacking::Subtitle => ModuleFlavor::Subtitle,
            PluginRuntimeBacking::DownloadClient => ModuleFlavor::DownloadClient,
            PluginRuntimeBacking::Notification => ModuleFlavor::Notification,
            PluginRuntimeBacking::List => ModuleFlavor::ListProvider,
        },
    )
}

type IndexerClientCacheKey = (String, String, String, String, String);
type IndexerClientCache = std::sync::Mutex<HashMap<IndexerClientCacheKey, Arc<dyn IndexerClient>>>;
/// `(provider type, config id, config revision, proxy id, proxy revision)` —
/// the same shape as the indexer key, so editing an assigned proxy rebuilds the
/// client and unassigning one drops the proxied build.
type DownloadClientCacheKey = (String, String, String, String, String);
type DownloadClientCache =
    std::sync::Mutex<HashMap<DownloadClientCacheKey, Arc<dyn DownloadClient>>>;
type NotificationClientCacheKey = (String, String, String);
type NotificationClientCache =
    std::sync::Mutex<HashMap<NotificationClientCacheKey, Arc<dyn NotificationClient>>>;
type SubtitleClientCacheKey = (String, String, String, String, String);
type SubtitleClientCache =
    std::sync::Mutex<HashMap<SubtitleClientCacheKey, Arc<dyn SubtitleProviderClient>>>;
type ArchiveExtractorClientCache = std::sync::Mutex<HashMap<String, ArchiveExtractorSelection>>;

fn log_stale_plugin_cache_eviction(
    plugin_family: &'static str,
    provider_type: &str,
    config_id: &str,
    evicted_count: usize,
) {
    if evicted_count > 0 {
        debug!(
            plugin_family = plugin_family,
            provider_type = provider_type,
            config_id = config_id,
            evicted_count = evicted_count,
            "evicted stale plugin client cache entries"
        );
    }
}

fn insert_plugin_client_cache<K, Client>(
    cache: &mut HashMap<K, Arc<Client>>,
    cache_key: K,
    client: Arc<Client>,
    plugin_family: &'static str,
    provider_type: &str,
    config_id: &str,
    same_identity: impl Fn(&K) -> bool,
) -> Arc<Client>
where
    K: Eq + Hash,
    Client: ?Sized,
{
    if let Some(existing) = cache.get(&cache_key).cloned() {
        let before_len = cache.len();
        cache.retain(|key, _| key == &cache_key || !same_identity(key));
        log_stale_plugin_cache_eviction(
            plugin_family,
            provider_type,
            config_id,
            before_len - cache.len(),
        );
        return existing;
    }

    let before_len = cache.len();
    cache.retain(|key, _| !same_identity(key));
    log_stale_plugin_cache_eviction(
        plugin_family,
        provider_type,
        config_id,
        before_len - cache.len(),
    );
    cache.insert(cache_key, Arc::clone(&client));
    client
}

fn insert_indexer_client_cache(
    cache: &mut HashMap<IndexerClientCacheKey, Arc<dyn IndexerClient>>,
    cache_key: IndexerClientCacheKey,
    client: Arc<dyn IndexerClient>,
) -> Arc<dyn IndexerClient> {
    let provider_type = cache_key.0.clone();
    let config_id = cache_key.1.clone();
    insert_plugin_client_cache(
        cache,
        cache_key,
        client,
        "indexer",
        &provider_type,
        &config_id,
        |key| key.0.as_str() == provider_type.as_str() && key.1.as_str() == config_id.as_str(),
    )
}

fn insert_download_client_cache(
    cache: &mut HashMap<DownloadClientCacheKey, Arc<dyn DownloadClient>>,
    cache_key: DownloadClientCacheKey,
    client: Arc<dyn DownloadClient>,
) -> Arc<dyn DownloadClient> {
    let provider_type = cache_key.0.clone();
    let config_id = cache_key.1.clone();
    insert_plugin_client_cache(
        cache,
        cache_key,
        client,
        "download",
        &provider_type,
        &config_id,
        |key| key.0.as_str() == provider_type.as_str() && key.1.as_str() == config_id.as_str(),
    )
}

fn insert_notification_client_cache(
    cache: &mut HashMap<NotificationClientCacheKey, Arc<dyn NotificationClient>>,
    cache_key: NotificationClientCacheKey,
    client: Arc<dyn NotificationClient>,
) -> Arc<dyn NotificationClient> {
    let provider_type = cache_key.0.clone();
    let config_id = cache_key.1.clone();
    insert_plugin_client_cache(
        cache,
        cache_key,
        client,
        "notification",
        &provider_type,
        &config_id,
        |key| key.0.as_str() == provider_type.as_str() && key.1.as_str() == config_id.as_str(),
    )
}

fn insert_subtitle_client_cache(
    cache: &mut HashMap<SubtitleClientCacheKey, Arc<dyn SubtitleProviderClient>>,
    cache_key: SubtitleClientCacheKey,
    client: Arc<dyn SubtitleProviderClient>,
) -> Arc<dyn SubtitleProviderClient> {
    let provider_type = cache_key.0.clone();
    let config_id = cache_key.1.clone();
    insert_plugin_client_cache(
        cache,
        cache_key,
        client,
        "subtitle",
        &provider_type,
        &config_id,
        |key| key.0.as_str() == provider_type.as_str() && key.1.as_str() == config_id.as_str(),
    )
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PluginLoadSource {
    Builtin,
    External { first_party: bool },
}

impl PluginLoadSource {
    fn can_use_first_party_host_bindings(self) -> bool {
        matches!(self, Self::Builtin | Self::External { first_party: true })
    }

    fn can_resolve_indexer_endpoints(self, descriptor: &PluginDescriptor) -> bool {
        self.can_use_first_party_host_bindings()
            && descriptor.id == "cardigann-engine"
            && descriptor.provider_type() == "cardigann"
    }
}

enum LoadedPluginBacking {
    /// A component artifact: installed, catalog or uploaded.
    Owned(Arc<Vec<u8>>),
    /// A built-in indexer the native engine runs. It has no component.
    Builtin(crate::builtins::BuiltinIndexer),
}

pub(crate) struct LoadedPlugin {
    installation_id: Option<String>,
    wasm: LoadedPluginBacking,
    pub(crate) descriptor: PluginDescriptor,
    settings: std::collections::BTreeMap<String, String>,
    /// Trust provenance of this plugin. Drives host-capability gating (e.g. the
    /// host-process capability) via `can_use_first_party_host_bindings`.
    load_source: PluginLoadSource,
}

impl LoadedPlugin {
    pub(crate) fn from_owned(descriptor: PluginDescriptor, wasm_bytes: Vec<u8>) -> Self {
        Self {
            wasm: LoadedPluginBacking::Owned(Arc::new(wasm_bytes)),
            installation_id: None,
            descriptor,
            settings: Default::default(),
            // Default to the least-privileged provenance; callers that know the
            // plugin is first-party override via `with_load_source`.
            load_source: PluginLoadSource::External { first_party: false },
        }
    }

    pub(crate) fn from_builtin(
        descriptor: PluginDescriptor,
        builtin: crate::builtins::BuiltinIndexer,
    ) -> Self {
        Self {
            wasm: LoadedPluginBacking::Builtin(builtin),
            installation_id: None,
            descriptor,
            settings: Default::default(),
            load_source: PluginLoadSource::Builtin,
        }
        .with_settings(Default::default())
    }

    fn with_load_source(mut self, load_source: PluginLoadSource) -> Self {
        self.load_source = load_source;
        self
    }

    fn with_installation_id(mut self, installation_id: Option<String>) -> Self {
        self.installation_id = installation_id;
        self
    }

    pub(crate) fn with_settings(
        mut self,
        settings: std::collections::BTreeMap<String, String>,
    ) -> Self {
        self.settings = self
            .descriptor
            .settings
            .iter()
            .filter_map(|definition| {
                let field = &definition.field;
                settings
                    .get(&field.key)
                    .or(field.default_value.as_ref())
                    .map(|value| (field.key.clone(), value.clone()))
            })
            .collect();
        self
    }

    pub(crate) fn bind_settings(&self, config: &mut std::collections::BTreeMap<String, String>) {
        bind_plugin_settings(config, &self.settings);
    }

    /// The component artifact. A built-in runs natively and has none.
    pub(crate) fn materialize_wasm(&self) -> Result<Arc<Vec<u8>>, String> {
        match &self.wasm {
            LoadedPluginBacking::Owned(wasm_bytes) => Ok(Arc::clone(wasm_bytes)),
            LoadedPluginBacking::Builtin(_) => {
                Err("a built-in indexer runs natively and has no component artifact".to_string())
            }
        }
    }

    /// The native engine that runs this plugin: always for a built-in loaded
    /// as one, never for anything else. Decided by where the plugin was loaded from, never
    /// by a name or anything the plugin declares; every other plugin runs as
    /// a component.
    pub(crate) fn native_indexer(&self) -> Option<scryer_nab::providers::NabProvider> {
        match (&self.wasm, self.load_source) {
            (LoadedPluginBacking::Builtin(builtin), PluginLoadSource::Builtin) => {
                Some(builtin.engine)
            }
            (LoadedPluginBacking::Builtin(_), PluginLoadSource::External { .. })
            | (LoadedPluginBacking::Owned(_), _) => None,
        }
    }

    #[cfg(test)]
    fn stores_builtin_asset(&self) -> bool {
        matches!(self.wasm, LoadedPluginBacking::Builtin(_))
    }
}

fn apply_builtin_settings(
    plugins: &mut HashMap<String, LoadedPlugin>,
    settings: &std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
) -> Result<(), String> {
    for (provider, values) in settings {
        // Settings for a builtin this provider does not hold apply to
        // nothing. A bundled installation row can outlive the builtin it was
        // seeded for, or be shadowed by an external plugin, and neither may
        // fail the reload that every other plugin depends on.
        let Some(loaded) = plugins.get_mut(provider) else {
            warn!(
                provider_type = provider.as_str(),
                "ignoring saved settings for a builtin this build does not ship"
            );
            continue;
        };
        if !matches!(loaded.load_source, PluginLoadSource::Builtin) {
            warn!(
                provider_type = provider.as_str(),
                "ignoring saved builtin settings for a provider an external plugin replaced"
            );
            continue;
        }
        loaded.settings = loaded
            .descriptor
            .settings
            .iter()
            .filter_map(|definition| {
                let field = &definition.field;
                values
                    .get(&field.key)
                    .or(field.default_value.as_ref())
                    .map(|value| (field.key.clone(), value.clone()))
            })
            .collect();
    }
    Ok(())
}

pub(crate) fn bind_plugin_settings(
    config: &mut std::collections::BTreeMap<String, String>,
    settings: &std::collections::BTreeMap<String, String>,
) {
    // Provider configuration cannot impersonate installation-wide settings.
    config.retain(|key, _| !key.starts_with("plugin.settings."));
    config.extend(
        settings
            .iter()
            .map(|(key, value)| (format!("plugin.settings.{key}"), value.clone())),
    );
}

pub(crate) struct LoadedPluginRecord {
    primary_key: String,
    alias_keys: Vec<String>,
    loaded: LoadedPlugin,
}

impl LoadedPluginRecord {
    pub(crate) fn loaded(&self) -> &LoadedPlugin {
        &self.loaded
    }

    pub(crate) fn new(loaded: LoadedPlugin) -> Self {
        let primary_key = loaded
            .descriptor
            .provider_type()
            .trim()
            .to_ascii_lowercase();
        let alias_keys = loaded
            .descriptor
            .provider_aliases()
            .iter()
            .map(|alias| alias.trim().to_ascii_lowercase())
            .filter(|alias| !alias.is_empty() && alias != &primary_key)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        Self {
            primary_key,
            alias_keys,
            loaded,
        }
    }
}

/// The plugin that answers to a provider name. A plugin's own name comes before
/// an alias another one declares.
pub(crate) fn resolve_loaded_plugin<'a>(
    plugins: &'a HashMap<String, LoadedPlugin>,
    aliases: &HashMap<String, String>,
    provider_type: &str,
) -> Option<&'a LoadedPlugin> {
    let key = provider_type.trim().to_ascii_lowercase();
    plugins
        .get(&key)
        .or_else(|| aliases.get(&key).and_then(|primary| plugins.get(primary)))
}

/// Remove the plugin registered under its own provider name. An alias never
/// removes the plugin behind it.
pub(crate) fn remove_loaded_plugin(
    plugins: &mut HashMap<String, LoadedPlugin>,
    aliases: &mut HashMap<String, String>,
    provider_type: &str,
) -> Vec<String> {
    let primary = provider_type.trim().to_ascii_lowercase();
    if plugins.remove(&primary).is_none() {
        return Vec::new();
    }

    let removed_aliases = aliases
        .iter()
        .filter(|(_, owner)| **owner == primary)
        .map(|(alias, _)| alias.clone())
        .collect::<Vec<_>>();
    for alias in &removed_aliases {
        aliases.remove(alias);
    }

    let mut affected = Vec::with_capacity(removed_aliases.len() + 1);
    affected.push(primary);
    affected.extend(removed_aliases);
    affected
}

/// What to do when the record's own plugin is already registered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExistingPlugin {
    Keep,
    Replace,
}

/// The provider name is registered to a plugin with another id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProviderNameHeld {
    provider_type: String,
}

impl std::fmt::Display for ProviderNameHeld {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "provider '{}' is registered to another plugin",
            self.provider_type
        )
    }
}

impl std::error::Error for ProviderNameHeld {}

/// Register a plugin under its provider name and aliases.
///
/// Installation decides who may hold a name. This only refuses to undo that
/// decision: a plugin never replaces one with another id, and never takes an
/// alias another one holds. Only the host's own built-in, put back in place of
/// what overrode it, replaces whatever is there.
pub(crate) fn insert_loaded_plugin(
    plugins: &mut HashMap<String, LoadedPlugin>,
    aliases: &mut HashMap<String, String>,
    record: LoadedPluginRecord,
    existing: ExistingPlugin,
) -> Result<Vec<String>, ProviderNameHeld> {
    let mut affected = Vec::new();
    if let Some(current) = plugins.get(&record.primary_key) {
        if existing == ExistingPlugin::Keep {
            return Ok(affected);
        }
        if current.descriptor.id != record.loaded.descriptor.id
            && !matches!(record.loaded.load_source, PluginLoadSource::Builtin)
        {
            return Err(ProviderNameHeld {
                provider_type: record.primary_key,
            });
        }
        affected.extend(remove_loaded_plugin(plugins, aliases, &record.primary_key));
    }

    let LoadedPluginRecord {
        primary_key,
        alias_keys,
        loaded,
    } = record;
    plugins.insert(primary_key.clone(), loaded);
    affected.push(primary_key.clone());

    for alias in alias_keys {
        if plugins.contains_key(&alias) || aliases.contains_key(&alias) {
            continue;
        }
        aliases.insert(alias.clone(), primary_key.clone());
        affected.push(alias);
    }

    affected.sort();
    affected.dedup();
    Ok(affected)
}

/// Register a plugin while a provider set is being built, where nobody waits
/// for an answer.
pub(crate) fn register_loaded_plugin(
    plugins: &mut HashMap<String, LoadedPlugin>,
    aliases: &mut HashMap<String, String>,
    record: LoadedPluginRecord,
) {
    if let Err(error) = insert_loaded_plugin(plugins, aliases, record, ExistingPlugin::Replace) {
        warn!(error = %error, "plugin not registered");
    }
}

pub(crate) fn parse_builtin_descriptor(
    builtin: crate::builtins::BuiltinIndexer,
) -> Result<PluginDescriptor, String> {
    scryer_codec::json::from_str(builtin.descriptor_json())
        .map_err(|error| format!("built-in descriptor JSON is invalid: {error}"))
}

fn builtin_indexer_provider_types() -> Vec<String> {
    static BUILTIN_INDEXER_PROVIDER_TYPES: LazyLock<Vec<String>> = LazyLock::new(|| {
        crate::builtins::INDEXER_BUILTINS
            .iter()
            .filter_map(|builtin| parse_builtin_descriptor(*builtin).ok())
            .filter(|descriptor| is_indexer_plugin_type(descriptor.plugin_type()))
            .map(|descriptor| descriptor.provider_type().trim().to_ascii_lowercase())
            .collect()
    });

    BUILTIN_INDEXER_PROVIDER_TYPES.clone()
}

pub struct WasmIndexerPluginProvider {
    plugins: HashMap<String, LoadedPlugin>,
    aliases: HashMap<String, String>,
    indexer_error_recorder: Arc<dyn IndexerErrorRecorder>,
    archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
    indexer_stats: Arc<dyn IndexerStatsTracker>,
}

impl WasmIndexerPluginProvider {
    /// Create an empty provider with no plugins loaded.
    pub fn empty() -> Self {
        Self {
            plugins: HashMap::new(),
            aliases: HashMap::new(),
            indexer_error_recorder: Arc::new(NullIndexerErrorRecorder),
            archive_provider: None,
            indexer_stats: Arc::new(NullIndexerStatsTracker),
        }
    }

    /// Attach the tracker that counts outbound indexer API requests. Every
    /// client this provider builds shares it, so the dashboard total covers
    /// every indexer rather than whichever one happened to be wired up.
    pub fn with_indexer_stats_tracker(
        mut self,
        indexer_stats: Arc<dyn IndexerStatsTracker>,
    ) -> Self {
        self.indexer_stats = indexer_stats;
        self
    }

    pub fn with_indexer_error_recorder(
        mut self,
        indexer_error_recorder: Arc<dyn IndexerErrorRecorder>,
    ) -> Self {
        self.indexer_error_recorder = indexer_error_recorder;
        self
    }

    /// Give this provider's plugins the host-owned archive-extraction service.
    pub fn with_archive_extractor_provider(
        mut self,
        archive_provider: Arc<dyn ArchiveExtractorPluginProvider>,
    ) -> Self {
        self.archive_provider = Some(archive_provider);
        self
    }

    /// Register an externally-installed plugin from WASM bytes.
    /// External plugins take priority over built-ins with the same provider_type.
    pub fn with_external_bytes(self, wasm_bytes: &[u8]) -> Self {
        self.with_external_plugin(ExternalPluginWasm {
            bytes: wasm_bytes,
            first_party: false,
        })
    }

    fn prepare_external_plugin_record(
        plugin: ExternalPluginWasm<'_>,
    ) -> Result<LoadedPluginRecord, String> {
        let (descriptor, wasm_bytes) = load_from_bytes(plugin.bytes)?;
        if !validate_indexer_descriptor(
            &descriptor,
            PluginLoadSource::External {
                first_party: plugin.first_party,
            },
        ) {
            return Err("indexer descriptor rejected".to_string());
        }
        Ok(LoadedPluginRecord::new(
            LoadedPlugin::from_owned(descriptor, wasm_bytes).with_load_source(
                PluginLoadSource::External {
                    first_party: plugin.first_party,
                },
            ),
        ))
    }

    fn prepare_runtime_plugin_record(
        plugin: RuntimePluginLoad,
    ) -> Result<LoadedPluginRecord, String> {
        let descriptor = plugin.descriptor;
        if !validate_indexer_descriptor(
            &descriptor,
            PluginLoadSource::External {
                first_party: plugin.first_party,
            },
        ) {
            return Err("indexer descriptor rejected".to_string());
        }
        check_held_payload_contract(&descriptor, &plugin.wasm_bytes)?;
        Ok(LoadedPluginRecord::new(
            LoadedPlugin::from_owned(descriptor, plugin.wasm_bytes)
                .with_load_source(PluginLoadSource::External {
                    first_party: plugin.first_party,
                })
                .with_installation_id(plugin.installation_id)
                .with_settings(plugin.settings),
        ))
    }

    fn prepare_builtin_asset_record(
        builtin: crate::builtins::BuiltinIndexer,
    ) -> Result<LoadedPluginRecord, String> {
        let descriptor = parse_builtin_descriptor(builtin)?;
        if !validate_indexer_descriptor(&descriptor, PluginLoadSource::Builtin) {
            return Err("built-in indexer descriptor rejected".to_string());
        }
        Ok(LoadedPluginRecord::new(LoadedPlugin::from_builtin(
            descriptor, builtin,
        )))
    }

    fn with_external_plugin(mut self, plugin: ExternalPluginWasm<'_>) -> Self {
        match Self::prepare_external_plugin_record(plugin) {
            Ok(record) => {
                info!(
                    plugin = record.loaded.descriptor.name.as_str(),
                    version = record.loaded.descriptor.version.as_str(),
                    provider_type = record.primary_key.as_str(),
                    "registered external plugin"
                );
                register_loaded_plugin(&mut self.plugins, &mut self.aliases, record);
            }
            Err(error) => {
                warn!(error = %error, "failed to load external plugin");
            }
        }
        self
    }

    fn with_runtime_plugin(mut self, plugin: RuntimePluginLoad) -> Self {
        match Self::prepare_runtime_plugin_record(plugin) {
            Ok(record) => {
                register_loaded_plugin(&mut self.plugins, &mut self.aliases, record);
            }
            Err(error) => {
                warn!(error = %error, "failed to load runtime indexer plugin");
            }
        }
        self
    }

    fn restore_builtin_provider_type(
        &mut self,
        provider_type: &str,
    ) -> Result<Vec<String>, String> {
        let asset = builtin_indexer_asset_for_provider(provider_type).ok_or_else(|| {
            format!("no built-in indexer plugin is available for provider '{provider_type}'")
        })?;
        let record = Self::prepare_builtin_asset_record(asset)?;
        insert_loaded_plugin(
            &mut self.plugins,
            &mut self.aliases,
            record,
            ExistingPlugin::Keep,
        )
        .map_err(|error| error.to_string())
    }

    fn prepare_builtin_provider_type(&self, provider_type: &str) -> Result<(), String> {
        let builtin = builtin_indexer_asset_for_provider(provider_type).ok_or_else(|| {
            format!("no built-in indexer plugin is available for provider '{provider_type}'")
        })?;
        let descriptor = parse_builtin_descriptor(builtin)?;
        if !validate_indexer_descriptor(&descriptor, PluginLoadSource::Builtin)
            || !descriptor
                .provider_type()
                .eq_ignore_ascii_case(provider_type)
        {
            return Err("built-in indexer descriptor rejected".to_string());
        }
        Ok(())
    }

    fn upsert_runtime_plugin_record(
        &mut self,
        plugin: RuntimePluginLoad,
    ) -> Result<Vec<String>, String> {
        let record = Self::prepare_runtime_plugin_record(plugin)?;
        insert_loaded_plugin(
            &mut self.plugins,
            &mut self.aliases,
            record,
            ExistingPlugin::Replace,
        )
        .map_err(|error| error.to_string())
    }

    fn remove_provider_type(&mut self, provider_type: &str) -> Vec<String> {
        remove_loaded_plugin(&mut self.plugins, &mut self.aliases, provider_type)
    }

    fn get_loaded(&self, provider_type: &str) -> Option<&LoadedPlugin> {
        resolve_loaded_plugin(&self.plugins, &self.aliases, provider_type)
    }

    /// Remove a provider_type (and its aliases) from the loaded set.
    /// Used to disable built-in plugins at runtime.
    pub fn without_provider_type(mut self, provider_type: &str) -> Self {
        let _ = self.remove_provider_type(provider_type);
        self
    }

    pub fn with_builtin_asset(mut self, builtin: crate::builtins::BuiltinIndexer) -> Self {
        match Self::prepare_builtin_asset_record(builtin) {
            Ok(record) => {
                let _ = insert_loaded_plugin(
                    &mut self.plugins,
                    &mut self.aliases,
                    record,
                    ExistingPlugin::Keep,
                );
            }
            Err(error) => {
                warn!(error = %error, "failed to load built-in plugin");
            }
        }
        self
    }
}

fn builtin_indexer_asset_for_provider(
    provider_type: &str,
) -> Option<crate::builtins::BuiltinIndexer> {
    match provider_type.trim().to_ascii_lowercase().as_str() {
        "newznab" => Some(crate::builtins::NEWZNAB),
        "torznab" => Some(crate::builtins::TORZNAB),
        _ => None,
    }
}

impl IndexerPluginProvider for WasmIndexerPluginProvider {
    fn validate_config_for_provider(
        &self,
        provider_type: &str,
        config_json: &str,
    ) -> AppResult<()> {
        let Some(loaded) = self.get_loaded(provider_type) else {
            return Ok(());
        };
        let Some(indexer) = loaded.descriptor.indexer() else {
            return Ok(());
        };
        if indexer.provider_profiles.is_empty() {
            return Ok(());
        }
        crate::newznab_profiles::resolve_newznab_profile(indexer, provider_type, Some(config_json))
            .map(|_| ())
            .map_err(|error| {
                AppError::validation_refused(
                    crate::error_reasons::PluginHostReason::NewznabProfileInvalid,
                    error.to_string(),
                )
            })
    }

    fn available_provider_types(&self) -> Vec<String> {
        self.plugins.keys().cloned().collect()
    }

    fn builtin_provider_types(&self) -> Vec<String> {
        builtin_indexer_provider_types()
    }

    fn plugin_version_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.version.clone())
    }

    fn search_semantics_version_for_provider(&self, provider_type: &str) -> Option<u32> {
        self.get_loaded(provider_type)
            .and_then(|loaded| loaded.descriptor.indexer())
            .and_then(|indexer| indexer.search_semantics_version)
    }

    fn plugin_sdk_version_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.sdk_version.clone())
    }

    fn plugin_sdk_constraint_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| plugin_descriptor_sdk_constraint(&loaded.descriptor))
    }

    fn plugin_type_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.plugin_type().to_string())
    }

    fn scoring_policies(&self) -> Vec<scryer_rules::UserPolicy> {
        // Deduplicate: multiple keys may point to the same plugin. Use the
        // primary provider_type as the canonical source for scoring policies.
        let mut seen = std::collections::HashSet::new();
        self.plugins
            .values()
            .filter(|loaded| seen.insert(loaded.descriptor.provider_type().to_string()))
            .flat_map(|loaded| {
                loaded.descriptor.indexer().into_iter().flat_map(|indexer| {
                    indexer.scoring_policies.iter().map(|sp| {
                        // ID must be a valid Rego path segment (letters, digits, underscores).
                        let safe_provider = loaded
                            .descriptor
                            .provider_type()
                            .replace(['-', ':', '.'], "_");
                        let safe_name = sp.name.replace(['-', ':', '.'], "_");
                        let id = format!("plugin_{safe_provider}_{safe_name}");
                        scryer_rules::UserPolicy {
                            id,
                            name: sp.name.clone(),
                            rego_source: sp.rego_source.clone(),
                            origin: scryer_rules::PolicyOrigin::User,
                            applied_facets: sp.applied_facets.clone(),
                        }
                    })
                })
            })
            .collect::<Vec<_>>()
    }

    fn config_fields_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        self.get_loaded(provider_type)
            .map_or_default(|loaded| config_fields_to_domain(loaded.descriptor.config_fields()))
    }

    fn dynamic_config_trigger_keys_for_provider(&self, provider_type: &str) -> Vec<String> {
        self.get_loaded(provider_type)
            .and_then(|loaded| {
                loaded
                    .descriptor
                    .indexer()
                    .and_then(|indexer| indexer.capabilities.dynamic_config_fields.clone())
            })
            .map_or_default(|capability| capability.trigger_keys)
    }

    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.name.clone())
    }

    fn plugin_description_for_provider(&self, provider_type: &str) -> Option<String> {
        crate::builtins::builtin_description_for_provider(provider_type).map(str::to_string)
    }

    fn default_base_url_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .and_then(|loaded| default_indexer_connection_url(&loaded.descriptor))
    }

    fn rate_limit_seconds_for_provider(&self, provider_type: &str) -> Option<i64> {
        self.get_loaded(provider_type).and_then(|loaded| {
            loaded
                .descriptor
                .indexer()
                .and_then(|indexer| indexer.rate_limit_seconds)
        })
    }

    fn capabilities_for_provider(
        &self,
        provider_type: &str,
    ) -> scryer_domain::IndexerProviderCapabilities {
        self.get_loaded(provider_type)
            .map(|loaded| {
                loaded
                    .descriptor
                    .indexer()
                    .map_or_default(|indexer| indexer_capabilities_to_domain(&indexer.capabilities))
            })
            .unwrap_or(scryer_domain::IndexerProviderCapabilities {
                rss: true,
                supported_ids: std::collections::HashMap::from([
                    ("movie".into(), vec!["imdb_id".into()]),
                    ("series".into(), vec!["tvdb_id".into()]),
                ]),
                deduplicates_aliases: false,
                season_param: Some("season".into()),
                episode_param: Some("ep".into()),
                query_param: Some("q".into()),
                supported_query_facets: scryer_application::facet_definitions()
                    .iter()
                    .map(|definition| definition.id.to_string())
                    .collect(),
                search: true,
                imdb_search: true,
                tvdb_search: true,
                anidb_search: false,
                ..Default::default()
            })
    }

    fn client_for_provider(&self, config: &IndexerConfig) -> Option<Arc<dyn IndexerClient>> {
        self.client_for_provider_with_proxy(config, None)
    }

    fn client_for_provider_with_proxy(
        &self,
        config: &IndexerConfig,
        proxy_config: Option<&ProxyConfig>,
    ) -> Option<Arc<dyn IndexerClient>> {
        self.client_for_provider_with_accounting(
            config,
            proxy_config,
            scryer_application::IndexerAccountingContext::for_config(config).as_ref(),
        )
    }

    fn client_for_provider_with_accounting(
        &self,
        config: &IndexerConfig,
        proxy_config: Option<&ProxyConfig>,
        accounting: Option<&scryer_application::IndexerAccountingContext>,
    ) -> Option<Arc<dyn IndexerClient>> {
        // The bare provider has no environment clock; `DynamicPluginProvider`
        // supplies its injected clock through `client_for_provider_at`.
        self.client_for_provider_at(config, proxy_config, accounting, chrono::Utc::now())
    }
}

impl WasmIndexerPluginProvider {
    /// Build an indexer client whose cached-capability freshness is judged at
    /// `now`, the caller's environment clock.
    pub(crate) fn client_for_provider_at(
        &self,
        config: &IndexerConfig,
        proxy_config: Option<&ProxyConfig>,
        accounting: Option<&scryer_application::IndexerAccountingContext>,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Option<Arc<dyn IndexerClient>> {
        let provider = config.provider_type.trim().to_ascii_lowercase();
        let loaded = self.get_loaded(&provider)?;

        // An embedded built-in runs natively: its bytes are never
        // decompressed or compiled.
        if let Some(engine) = loaded.native_indexer() {
            let built = WasmIndexerClient::new_native_with_plugin_settings(
                engine,
                loaded.descriptor.clone(),
                config.name.clone(),
                config.clone(),
                proxy_config.cloned(),
                Arc::clone(&self.indexer_error_recorder),
                &loaded.settings,
                now,
            );
            return match built {
                Ok(client) => Some(Arc::new(
                    client
                        .with_indexer_stats_tracker(Arc::clone(&self.indexer_stats))
                        .with_accounting_context(accounting),
                )),
                Err(error) => {
                    tracing::warn!(
                        indexer = config.name.as_str(),
                        provider = provider.as_str(),
                        error = %error,
                        "built-in indexer is unavailable"
                    );
                    None
                }
            };
        }

        let wasm_bytes = match loaded.materialize_wasm() {
            Ok(wasm_bytes) => wasm_bytes,
            Err(error) => {
                tracing::warn!(
                    indexer = config.name.as_str(),
                    provider = provider.as_str(),
                    error = %error,
                    "failed to materialize WASM indexer plugin bytes"
                );
                return None;
            }
        };

        let backing = match indexer_runtime_backing(&loaded.descriptor, &wasm_bytes) {
            Ok(backing) => backing,
            Err(error) => {
                tracing::warn!(
                    indexer = config.name.as_str(),
                    provider = provider.as_str(),
                    error = %error,
                    "indexer plugin runtime is unusable, indexer will be unavailable"
                );
                return None;
            }
        };

        // Endpoint resolution expands the network sandbox. Only host-verified
        // Cardigann code may derive these grants from operator configuration.
        if loaded
            .descriptor
            .indexer()
            .is_some_and(|indexer| indexer.capabilities.resolve_network_endpoints)
            && !loaded
                .load_source
                .can_resolve_indexer_endpoints(&loaded.descriptor)
        {
            warn!(
                plugin = loaded.descriptor.id.as_str(),
                "endpoint resolution requires verified first-party Cardigann"
            );
            return None;
        }

        let built = match backing {
            PluginRuntimeBacking::Indexer => WasmIndexerClient::new_component_with_plugin_settings(
                wasm_bytes,
                loaded.descriptor.clone(),
                config.name.clone(),
                config.clone(),
                proxy_config.cloned(),
                Arc::clone(&self.indexer_error_recorder),
                &loaded.settings,
                now,
            ),
            other => Err(AppError::Repository(format!(
                "runtime {other:?} is not valid for an indexer descriptor"
            ))),
        };

        match built {
            Ok(client) => Some(Arc::new(
                client
                    .with_indexer_stats_tracker(Arc::clone(&self.indexer_stats))
                    .with_accounting_context(accounting),
            )),
            Err(e) => {
                tracing::warn!(
                    indexer = config.name.as_str(),
                    provider = provider.as_str(),
                    error = %e,
                    "failed to compile WASM plugin, indexer will be unavailable"
                );
                None
            }
        }
    }
}

/// Pick the runtime for one indexer artifact, or explain why it is unusable.
///
/// Indexers accept exactly one runtime: the `scryer:indexer` component world. A
/// file that is not a component is refused here, and any other component family
/// means the descriptor and the artifact disagree about what this plugin is —
/// running it would be a guess, so the loader drops the indexer instead. Keeping
/// the decision here (rather than inline) is what makes the refusal a tested
/// property rather than an incidental `else`.
fn indexer_runtime_backing(
    descriptor: &PluginDescriptor,
    wasm: &[u8],
) -> Result<PluginRuntimeBacking, PluginLoadError> {
    let backing = PluginRuntimeBacking::for_artifact(descriptor, wasm)?;
    match backing {
        PluginRuntimeBacking::Indexer => Ok(backing),
        other => Err(PluginLoadError::Artifact(ArtifactFailure::NotAnIndexer(
            other,
        ))),
    }
}

/// A thread-safe wrapper around `WasmIndexerPluginProvider` that supports
/// runtime reload. All reads acquire a `RwLock` read lock; `reload()` acquires
/// a write lock to swap the inner provider.
///
/// Caches instantiated `IndexerClient`s by provider/config revision while
/// retaining only one compiled generation for each stable provider/config id.
/// The cache is cleared on provider reload.
pub struct DynamicPluginProvider {
    inner: std::sync::RwLock<WasmIndexerPluginProvider>,
    client_cache: IndexerClientCache,
    clock: PluginClock,
}

/// Time source for capability-cache freshness. The composition root supplies
/// the application environment's clock; it defaults to the wall clock.
pub type PluginClock = Arc<dyn Fn() -> chrono::DateTime<chrono::Utc> + Send + Sync>;

impl DynamicPluginProvider {
    pub fn new(provider: WasmIndexerPluginProvider) -> Self {
        Self {
            inner: std::sync::RwLock::new(provider),
            client_cache: std::sync::Mutex::new(HashMap::new()),
            clock: Arc::new(chrono::Utc::now),
        }
    }

    /// Judge cached capability freshness with the environment's clock.
    pub fn with_clock(mut self, clock: PluginClock) -> Self {
        self.clock = clock;
        self
    }

    fn invalidate_provider_keys(&self, provider_keys: &[String]) {
        if provider_keys.is_empty() {
            return;
        }
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.retain(|(provider_type, _, _, _, _), _| !provider_keys.contains(provider_type));
        }
    }

    /// Replace the inner provider. This is called after install/uninstall/toggle.
    pub fn reload(&self, mut new_provider: WasmIndexerPluginProvider) {
        let mut guard = self
            .inner
            .write()
            .expect("DynamicPluginProvider lock poisoned");
        // Reloads rebuild the provider from the plugin set alone; the host
        // services wired in at bootstrap have to survive them. Dropping the
        // request tracker or the error recorder would leave every plugin
        // indexer uncounted on the dashboard and absent from error history
        // after the startup compatibility pass reloads the providers.
        new_provider.archive_provider = guard.archive_provider.clone();
        new_provider.indexer_error_recorder = Arc::clone(&guard.indexer_error_recorder);
        new_provider.indexer_stats = Arc::clone(&guard.indexer_stats);
        *guard = new_provider;
        // Clear the client cache — WASM bytes may have changed.
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.clear();
        }
        info!("plugin provider reloaded");
    }
}

impl IndexerPluginProvider for DynamicPluginProvider {
    fn builtin_descriptor_for_provider(&self, provider_type: &str) -> Option<PluginDescriptor> {
        parse_builtin_descriptor(builtin_indexer_asset_for_provider(provider_type)?).ok()
    }

    fn restore_builtin_plugin_with_settings(
        &self,
        provider_type: &str,
        settings: std::collections::BTreeMap<String, String>,
    ) -> Result<(), String> {
        let asset = builtin_indexer_asset_for_provider(provider_type)
            .ok_or("builtin settings target is unavailable")?;
        let mut record = WasmIndexerPluginProvider::prepare_builtin_asset_record(asset)?;
        record.loaded = record.loaded.with_settings(settings);
        let mut guard = self
            .inner
            .write()
            .expect("DynamicPluginProvider lock poisoned");
        let guard = &mut *guard;
        let affected = insert_loaded_plugin(
            &mut guard.plugins,
            &mut guard.aliases,
            record,
            ExistingPlugin::Replace,
        )
        .map_err(|error| error.to_string())?;
        self.invalidate_provider_keys(&affected);
        Ok(())
    }

    fn reload_runtime_plugins_with_builtin_settings(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
        settings: &std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
    ) -> Result<(), String> {
        let mut provider =
            build_indexer_plugin_provider_from_runtime_plugins(runtime_plugins, disabled_builtins);
        apply_builtin_settings(&mut provider.plugins, settings)?;
        self.reload(provider);
        Ok(())
    }

    fn validate_config_for_provider(
        &self,
        provider_type: &str,
        config_json: &str,
    ) -> AppResult<()> {
        self.inner
            .read()
            .expect("DynamicPluginProvider lock poisoned")
            .validate_config_for_provider(provider_type, config_json)
    }

    fn client_for_provider(&self, config: &IndexerConfig) -> Option<Arc<dyn IndexerClient>> {
        self.client_for_provider_with_proxy(config, None)
    }

    fn client_for_provider_with_proxy(
        &self,
        config: &IndexerConfig,
        proxy_config: Option<&ProxyConfig>,
    ) -> Option<Arc<dyn IndexerClient>> {
        let provider_key = config.provider_type.trim().to_ascii_lowercase();
        let (proxy_id, proxy_revision) = proxy_config
            .map(|config| {
                (
                    config.id.clone(),
                    scryer_application::transport_proxy::transport_proxy_revision(config),
                )
            })
            .unwrap_or_else(|| (String::new(), String::new()));
        let now = (self.clock)();
        let cache_key = (
            provider_key.clone(),
            config.id.clone(),
            indexer_client_revision(config, now),
            proxy_id,
            proxy_revision,
        );

        // Fast path: check cache first
        if let Ok(cache) = self.client_cache.lock()
            && let Some(client) = cache.get(&cache_key)
        {
            return Some(Arc::clone(client));
        }

        // Slow path: compile WASM and cache the result
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        let client = guard.client_for_provider_at(
            config,
            proxy_config,
            scryer_application::IndexerAccountingContext::for_config(config).as_ref(),
            now,
        )?;

        if let Ok(mut cache) = self.client_cache.lock() {
            return Some(insert_indexer_client_cache(
                &mut cache,
                cache_key,
                Arc::clone(&client),
            ));
        }

        Some(client)
    }

    fn client_for_provider_with_accounting(
        &self,
        config: &IndexerConfig,
        proxy_config: Option<&ProxyConfig>,
        accounting: Option<&scryer_application::IndexerAccountingContext>,
    ) -> Option<Arc<dyn IndexerClient>> {
        // Probes carry submitted settings and a separately selected accounting
        // identity; never reuse a client cached for a persisted configuration.
        self.inner
            .read()
            .expect("DynamicPluginProvider lock poisoned")
            .client_for_provider_at(config, proxy_config, accounting, (self.clock)())
    }

    fn available_provider_types(&self) -> Vec<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.available_provider_types()
    }

    fn builtin_provider_types(&self) -> Vec<String> {
        builtin_indexer_provider_types()
    }

    fn plugin_version_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.plugin_version_for_provider(provider_type)
    }

    fn search_semantics_version_for_provider(&self, provider_type: &str) -> Option<u32> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.search_semantics_version_for_provider(provider_type)
    }

    fn plugin_sdk_version_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.plugin_sdk_version_for_provider(provider_type)
    }

    fn plugin_sdk_constraint_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.plugin_sdk_constraint_for_provider(provider_type)
    }

    fn plugin_type_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.plugin_type_for_provider(provider_type)
    }

    fn scoring_policies(&self) -> Vec<scryer_rules::UserPolicy> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.scoring_policies()
    }

    fn config_fields_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.config_fields_for_provider(provider_type)
    }

    fn dynamic_config_trigger_keys_for_provider(&self, provider_type: &str) -> Vec<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.dynamic_config_trigger_keys_for_provider(provider_type)
    }

    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.plugin_name_for_provider(provider_type)
    }

    fn plugin_description_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.plugin_description_for_provider(provider_type)
    }

    fn default_base_url_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.default_base_url_for_provider(provider_type)
    }

    fn rate_limit_seconds_for_provider(&self, provider_type: &str) -> Option<i64> {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.rate_limit_seconds_for_provider(provider_type)
    }

    fn capabilities_for_provider(
        &self,
        provider_type: &str,
    ) -> scryer_domain::IndexerProviderCapabilities {
        let guard = self
            .inner
            .read()
            .expect("DynamicPluginProvider lock poisoned");
        guard.capabilities_for_provider(provider_type)
    }

    fn reload_plugins(
        &self,
        external_wasm_bytes: &[ExternalPluginWasm<'_>],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reload(build_indexer_plugin_provider(
            external_wasm_bytes,
            disabled_builtins,
        ));
        Ok(())
    }

    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reload(build_indexer_plugin_provider_from_runtime_plugins(
            runtime_plugins,
            disabled_builtins,
        ));
        Ok(())
    }

    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicPluginProvider lock poisoned");
            guard.upsert_runtime_plugin_record(plugin)?
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }

    fn remove_runtime_plugin(&self, provider_type: &str) -> Result<(), String> {
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicPluginProvider lock poisoned");
            guard.remove_provider_type(provider_type)
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }

    fn restore_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicPluginProvider lock poisoned");
            guard.restore_builtin_provider_type(provider_type)?
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }

    fn prepare_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        self.inner
            .read()
            .expect("DynamicPluginProvider lock poisoned")
            .prepare_builtin_provider_type(provider_type)
    }
}

// ── Download client plugin provider ────────────────────────────────────

pub struct WasmDownloadClientPluginProvider {
    plugins: HashMap<String, LoadedPlugin>,
    aliases: HashMap<String, String>,
    archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
}

impl WasmDownloadClientPluginProvider {
    pub fn empty() -> Self {
        Self {
            plugins: HashMap::new(),
            aliases: HashMap::new(),
            archive_provider: None,
        }
    }

    /// Give this provider's plugins the host-owned archive-extraction service.
    pub fn with_archive_extractor_provider(
        mut self,
        archive_provider: Arc<dyn ArchiveExtractorPluginProvider>,
    ) -> Self {
        self.archive_provider = Some(archive_provider);
        self
    }

    pub fn with_external_bytes(self, wasm_bytes: &[u8]) -> Self {
        self.with_external_plugin(ExternalPluginWasm {
            bytes: wasm_bytes,
            first_party: false,
        })
    }

    fn prepare_external_plugin_record(
        plugin: ExternalPluginWasm<'_>,
    ) -> Result<LoadedPluginRecord, String> {
        let (descriptor, wasm_bytes) = load_from_bytes(plugin.bytes)?;
        if !validate_descriptor_for_type(
            &descriptor,
            Some("download_client"),
            PluginLoadSource::External {
                first_party: plugin.first_party,
            },
        ) {
            return Err("download client descriptor rejected".to_string());
        }
        Ok(LoadedPluginRecord::new(LoadedPlugin::from_owned(
            descriptor, wasm_bytes,
        )))
    }

    fn prepare_runtime_plugin_record(
        plugin: RuntimePluginLoad,
    ) -> Result<LoadedPluginRecord, String> {
        if !validate_descriptor_for_type(
            &plugin.descriptor,
            Some("download_client"),
            PluginLoadSource::External {
                first_party: plugin.first_party,
            },
        ) {
            return Err("download client descriptor rejected".to_string());
        }
        check_held_payload_contract(&plugin.descriptor, &plugin.wasm_bytes)?;
        Ok(LoadedPluginRecord::new(
            LoadedPlugin::from_owned(plugin.descriptor, plugin.wasm_bytes)
                .with_installation_id(plugin.installation_id)
                .with_settings(plugin.settings),
        ))
    }

    fn with_external_plugin(mut self, plugin: ExternalPluginWasm<'_>) -> Self {
        match Self::prepare_external_plugin_record(plugin) {
            Ok(record) => {
                info!(
                    plugin = record.loaded.descriptor.name.as_str(),
                    version = record.loaded.descriptor.version.as_str(),
                    provider_type = record.primary_key.as_str(),
                    "registered external download client plugin"
                );
                register_loaded_plugin(&mut self.plugins, &mut self.aliases, record);
            }
            Err(error) => {
                warn!(error = %error, "failed to load external download client plugin");
            }
        }
        self
    }

    fn with_runtime_plugin(mut self, plugin: RuntimePluginLoad) -> Self {
        match Self::prepare_runtime_plugin_record(plugin) {
            Ok(record) => {
                register_loaded_plugin(&mut self.plugins, &mut self.aliases, record);
            }
            Err(error) => {
                warn!(error = %error, "failed to load runtime download client plugin");
            }
        }
        self
    }

    pub fn without_provider_type(mut self, provider_type: &str) -> Self {
        let _ = remove_loaded_plugin(&mut self.plugins, &mut self.aliases, provider_type);
        self
    }

    fn upsert_runtime_plugin_record(
        &mut self,
        plugin: RuntimePluginLoad,
    ) -> Result<Vec<String>, String> {
        let record = Self::prepare_runtime_plugin_record(plugin)?;
        insert_loaded_plugin(
            &mut self.plugins,
            &mut self.aliases,
            record,
            ExistingPlugin::Replace,
        )
        .map_err(|error| error.to_string())
    }

    fn remove_provider_type(&mut self, provider_type: &str) -> Vec<String> {
        remove_loaded_plugin(&mut self.plugins, &mut self.aliases, provider_type)
    }

    fn get_loaded(&self, provider_type: &str) -> Option<&LoadedPlugin> {
        resolve_loaded_plugin(&self.plugins, &self.aliases, provider_type)
    }

    pub(crate) fn create_download_client(
        loaded: &LoadedPlugin,
        config: &DownloadClientConfig,
        archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
        proxy_config: Option<&ProxyConfig>,
    ) -> Option<Arc<dyn DownloadClient>> {
        let wasm_bytes = match loaded.materialize_wasm() {
            Ok(wasm_bytes) => wasm_bytes,
            Err(error) => {
                warn!(
                    client = config.name.as_str(),
                    provider_type = config.client_type.as_str(),
                    error = %error,
                    "failed to materialize WASM download client bytes"
                );
                return None;
            }
        };

        let backing = match PluginRuntimeBacking::for_artifact(&loaded.descriptor, &wasm_bytes) {
            Ok(backing) => backing,
            Err(error) => {
                warn!(
                    client = config.name.as_str(),
                    provider_type = config.client_type.as_str(),
                    error = %error,
                    "download client has an invalid runtime marker"
                );
                return None;
            }
        };
        if backing != PluginRuntimeBacking::DownloadClient {
            warn!(
                client = config.name.as_str(),
                provider_type = config.client_type.as_str(),
                "download client selected a runtime that is not valid for this descriptor family"
            );
            return None;
        }

        let saved = match parse_config_json(&config.config_json) {
            Ok(saved) => saved,
            Err(error) => {
                warn!(
                    client = config.name.as_str(),
                    error = %error,
                    "failed to parse download client config_json"
                );
                return None;
            }
        };
        let computed_base_url = compute_base_url(&saved);
        let saved = config_entries(saved);
        let egress_policy =
            operator_egress_policy_for_descriptor(computed_base_url.as_deref(), saved.values());
        let allowed_hosts = allowed_hosts_for_descriptor(
            &loaded.descriptor,
            computed_base_url.as_deref(),
            saved.values(),
        );
        let folders =
            crate::download_client_adapter::client_folder_grants(&loaded.descriptor, &saved);
        let mut command_config = std::collections::BTreeMap::new();
        if let Some(base_url) = computed_base_url {
            command_config.insert("base_url".to_string(), base_url);
        }
        command_config.extend(saved);
        loaded.bind_settings(&mut command_config);
        let host_services = crate::wasmtime_host::host_services::HostServices::for_download_client(
            loaded.descriptor.id.clone(),
            command_config,
            allowed_hosts,
            egress_policy,
            crate::download_client_adapter::DOWNLOAD_CLIENT_PLUGIN_TIMEOUT,
            None,
            archive_provider,
            proxy_config.map(|proxy_config| crate::plugin_http_host::ProxyPolicy {
                consumer_id: config.id.clone(),
                consumer_name: config.name.clone(),
                config: proxy_config.clone(),
            }),
        );
        Some(Arc::new(WasmDownloadClient::new_component(
            wasm_bytes,
            loaded.descriptor.clone(),
            config.id.clone(),
            config.name.clone(),
            host_services,
            folders,
        )))
    }
}

impl DownloadClientPluginProvider for WasmDownloadClientPluginProvider {
    fn client_for_config(&self, config: &DownloadClientConfig) -> Option<Arc<dyn DownloadClient>> {
        self.client_for_config_with_proxy(config, None)
    }

    fn client_for_config_with_proxy(
        &self,
        config: &DownloadClientConfig,
        proxy_config: Option<&ProxyConfig>,
    ) -> Option<Arc<dyn DownloadClient>> {
        let provider = config.client_type.trim().to_ascii_lowercase();
        let loaded = self.get_loaded(&provider)?;
        Self::create_download_client(loaded, config, self.archive_provider.clone(), proxy_config)
    }

    fn available_provider_types(&self) -> Vec<String> {
        self.plugins.keys().cloned().collect()
    }

    fn builtin_provider_types(&self) -> Vec<String> {
        vec![]
    }

    fn plugin_version_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.version.clone())
    }

    fn plugin_sdk_version_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.sdk_version.clone())
    }

    fn plugin_sdk_constraint_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| plugin_descriptor_sdk_constraint(&loaded.descriptor))
    }

    fn config_fields_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        self.get_loaded(provider_type)
            .map_or_default(|loaded| config_fields_to_domain(loaded.descriptor.config_fields()))
    }

    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.name.clone())
    }

    fn plugin_description_for_provider(&self, provider_type: &str) -> Option<String> {
        crate::builtins::builtin_description_for_provider(provider_type).map(str::to_string)
    }

    fn default_base_url_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .and_then(|loaded| loaded.descriptor.default_base_url().map(ToOwned::to_owned))
    }

    fn accepted_inputs_for_provider(&self, provider_type: &str) -> Vec<String> {
        self.get_loaded(provider_type)
            .and_then(|loaded| loaded.descriptor.download_client())
            .map_or_default(|download_client| {
                download_client
                    .accepted_inputs
                    .iter()
                    .map(|kind| serde_json::to_value(kind).unwrap_or_default())
                    .filter_map(|value| value.as_str().map(ToOwned::to_owned))
                    .collect()
            })
    }

    fn host_fs_required_for_provider(&self, provider_type: &str) -> bool {
        self.get_loaded(provider_type)
            .and_then(|loaded| loaded.descriptor.download_client())
            .is_some_and(|download_client| download_client.capabilities.host_fs_required)
    }

    fn http_capabilities_for_provider(
        &self,
        provider_type: &str,
    ) -> Option<scryer_domain::DownloadClientHttpCapabilities> {
        self.get_loaded(provider_type)
            .and_then(|loaded| loaded.descriptor.download_client())
            .and_then(|download_client| download_client.capabilities.http.as_ref())
            .map(crate::types::download_client_http_capabilities_to_domain)
    }

    fn reload_plugins(
        &self,
        _external_wasm_bytes: &[ExternalPluginWasm<'_>],
        _disabled_builtins: &[String],
    ) -> Result<(), String> {
        Err("use DynamicDownloadClientPluginProvider for reload".to_string())
    }
}

pub struct DynamicDownloadClientPluginProvider {
    inner: std::sync::RwLock<WasmDownloadClientPluginProvider>,
    client_cache: DownloadClientCache,
}

impl DynamicDownloadClientPluginProvider {
    pub fn new(provider: WasmDownloadClientPluginProvider) -> Self {
        Self {
            inner: std::sync::RwLock::new(provider),
            client_cache: std::sync::Mutex::new(HashMap::new()),
        }
    }

    fn invalidate_provider_keys(&self, provider_keys: &[String]) {
        if provider_keys.is_empty() {
            return;
        }
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.retain(|(provider_type, _, _, _, _), _| !provider_keys.contains(provider_type));
        }
    }

    pub fn reload(&self, mut new_provider: WasmDownloadClientPluginProvider) {
        let mut guard = self
            .inner
            .write()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        new_provider.archive_provider = guard.archive_provider.clone();
        *guard = new_provider;
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.clear();
        }
        info!("download client plugin provider reloaded");
    }
}

impl DownloadClientPluginProvider for DynamicDownloadClientPluginProvider {
    fn client_for_config(&self, config: &DownloadClientConfig) -> Option<Arc<dyn DownloadClient>> {
        self.client_for_config_with_proxy(config, None)
    }

    fn client_for_config_with_proxy(
        &self,
        config: &DownloadClientConfig,
        proxy_config: Option<&ProxyConfig>,
    ) -> Option<Arc<dyn DownloadClient>> {
        let provider_key = config.client_type.trim().to_ascii_lowercase();
        // The proxy revision is part of the key for exactly the reason it is on
        // the indexer side: editing the proxy has to rebuild the client, and
        // unassigning it has to stop serving the proxied build.
        let (proxy_id, proxy_revision) =
            proxy_config.map_or_default(|proxy| (proxy.id.clone(), proxy.updated_at.to_rfc3339()));
        let cache_key = (
            provider_key.clone(),
            config.id.clone(),
            config.updated_at.to_rfc3339(),
            proxy_id,
            proxy_revision,
        );

        if let Ok(cache) = self.client_cache.lock()
            && let Some(client) = cache.get(&cache_key)
        {
            return Some(Arc::clone(client));
        }

        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        let client = guard.client_for_config_with_proxy(config, proxy_config)?;

        if let Ok(mut cache) = self.client_cache.lock() {
            return Some(insert_download_client_cache(
                &mut cache,
                cache_key,
                Arc::clone(&client),
            ));
        }

        Some(client)
    }

    fn available_provider_types(&self) -> Vec<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.available_provider_types()
    }

    fn builtin_provider_types(&self) -> Vec<String> {
        vec![]
    }

    fn plugin_version_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.plugin_version_for_provider(provider_type)
    }

    fn plugin_sdk_version_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.plugin_sdk_version_for_provider(provider_type)
    }

    fn plugin_sdk_constraint_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.plugin_sdk_constraint_for_provider(provider_type)
    }

    fn config_fields_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.config_fields_for_provider(provider_type)
    }

    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.plugin_name_for_provider(provider_type)
    }

    fn plugin_description_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.plugin_description_for_provider(provider_type)
    }

    fn default_base_url_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.default_base_url_for_provider(provider_type)
    }

    fn accepted_inputs_for_provider(&self, provider_type: &str) -> Vec<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.accepted_inputs_for_provider(provider_type)
    }

    fn host_fs_required_for_provider(&self, provider_type: &str) -> bool {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.host_fs_required_for_provider(provider_type)
    }

    fn http_capabilities_for_provider(
        &self,
        provider_type: &str,
    ) -> Option<scryer_domain::DownloadClientHttpCapabilities> {
        let guard = self
            .inner
            .read()
            .expect("DynamicDownloadClientPluginProvider lock poisoned");
        guard.http_capabilities_for_provider(provider_type)
    }

    fn reload_plugins(
        &self,
        external_wasm_bytes: &[ExternalPluginWasm<'_>],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reload(build_download_client_plugin_provider(
            external_wasm_bytes,
            disabled_builtins,
        ));
        Ok(())
    }

    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reload(build_download_client_plugin_provider_from_runtime_plugins(
            runtime_plugins,
            disabled_builtins,
        ));
        Ok(())
    }

    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicDownloadClientPluginProvider lock poisoned");
            guard.upsert_runtime_plugin_record(plugin)?
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }

    fn remove_runtime_plugin(&self, provider_type: &str) -> Result<(), String> {
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicDownloadClientPluginProvider lock poisoned");
            guard.remove_provider_type(provider_type)
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }
}

/// Validate a plugin descriptor, optionally filtering by a specific plugin type.
/// If `expected_type` is None, any supported type passes.
pub(crate) fn validate_descriptor_for_type(
    descriptor: &PluginDescriptor,
    expected_type: Option<&str>,
    load_source: PluginLoadSource,
) -> bool {
    if let Err(error) = validate_plugin_descriptor_sdk_contract(descriptor, SDK_VERSION) {
        warn!(
            plugin = descriptor.name.as_str(),
            sdk_version = descriptor.sdk_version.as_str(),
            sdk_constraint = plugin_descriptor_sdk_constraint(descriptor),
            host_sdk_version = SDK_VERSION,
            error = error.as_str(),
            "skipping plugin: incompatible sdk contract"
        );
        return false;
    }

    if let Some(expected) = expected_type
        && descriptor.plugin_type() != expected
    {
        return false;
    }

    for host in descriptor.allowed_hosts() {
        if !allowed_host_pattern_is_valid(host) {
            warn!(
                plugin = descriptor.name.as_str(),
                provider_type = descriptor.provider_type(),
                host,
                "skipping plugin: invalid network permission pattern"
            );
            return false;
        }
    }

    if let Err(error) = scryer_plugin_sdk::validate_plugin_descriptor_resources(descriptor) {
        warn!(
            plugin = descriptor.name.as_str(),
            error = error.as_str(),
            "skipping plugin: invalid generator resources"
        );
        return false;
    }

    let provider_matches_kind = matches!(
        (descriptor.kind(), &descriptor.provider),
        (PluginKind::Indexer, ProviderDescriptor::Indexer(_))
            | (
                PluginKind::Notification,
                ProviderDescriptor::Notification(_)
            )
            | (
                PluginKind::DownloadClient,
                ProviderDescriptor::DownloadClient(_)
            )
            | (
                PluginKind::SubtitleProvider,
                ProviderDescriptor::Subtitle(_)
            )
            | (
                PluginKind::ArchiveExtractor,
                ProviderDescriptor::ArchiveExtractor(_)
            )
            | (
                PluginKind::ListProvider,
                ProviderDescriptor::ListProvider(_)
            )
    );
    if !provider_matches_kind {
        warn!(
            plugin = descriptor.name.as_str(),
            plugin_type = descriptor.plugin_type(),
            "skipping plugin: descriptor kind and provider block do not match"
        );
        return false;
    }

    for field in descriptor.config_fields() {
        match field.value_source {
            ConfigFieldValueSource::User => {
                if field.host_binding.is_some() {
                    warn!(
                        plugin = descriptor.name.as_str(),
                        provider_type = descriptor.provider_type(),
                        field_key = field.key.as_str(),
                        "skipping plugin: user-sourced config field must not declare host_binding"
                    );
                    return false;
                }
            }
            ConfigFieldValueSource::HostBinding => {
                let Some(binding) = field.host_binding else {
                    warn!(
                        plugin = descriptor.name.as_str(),
                        provider_type = descriptor.provider_type(),
                        field_key = field.key.as_str(),
                        "skipping plugin: host-binding field must declare host_binding"
                    );
                    return false;
                };

                if !binding_allowed_for_plugin(binding, descriptor, load_source) {
                    warn!(
                        plugin = descriptor.name.as_str(),
                        provider_type = descriptor.provider_type(),
                        binding = binding.as_str(),
                        "skipping plugin: host_binding is not permitted for this plugin"
                    );
                    return false;
                }
            }
        }
    }

    true
}

fn is_indexer_plugin_type(plugin_type: &str) -> bool {
    INDEXER_PLUGIN_TYPES.contains(&plugin_type)
}

fn validate_indexer_descriptor(
    descriptor: &PluginDescriptor,
    load_source: PluginLoadSource,
) -> bool {
    if descriptor.provider_type().eq_ignore_ascii_case("prowlarr") {
        warn!(
            plugin = descriptor.id.as_str(),
            provider_type = descriptor.provider_type(),
            "skipping plugin: prowlarr is reserved for the first-party provider"
        );
        return false;
    }
    validate_descriptor_for_type(descriptor, None, load_source)
        && is_indexer_plugin_type(descriptor.plugin_type())
        && validate_indexer_config_contract(descriptor)
}

fn validate_indexer_config_contract(descriptor: &PluginDescriptor) -> bool {
    if let Some(indexer) = descriptor.indexer() {
        if let Err(error) = crate::newznab_profiles::validate_newznab_profiles(indexer) {
            warn!(
                plugin = descriptor.id.as_str(),
                provider_type = descriptor.provider_type(),
                error = %error,
                "indexer descriptor rejected: invalid provider profile"
            );
            return false;
        }
        let invalid_facets = indexer
            .capabilities
            .supported_query_facets
            .iter()
            .filter(|facet| {
                !scryer_domain::IndexerProviderCapabilities::QUERY_FACETS
                    .iter()
                    .any(|allowed| allowed.eq_ignore_ascii_case(facet.trim()))
            })
            .cloned()
            .collect::<Vec<_>>();
        if !invalid_facets.is_empty() {
            warn!(
                plugin = descriptor.id.as_str(),
                provider_type = descriptor.provider_type(),
                facets = ?invalid_facets,
                "indexer descriptor rejected: unsupported query facet"
            );
            return false;
        }
    }

    let connection_url_count = descriptor
        .config_fields()
        .iter()
        .filter(|field| field.role == Some(ConfigFieldRole::ConnectionUrl))
        .count();

    let has_valid_connection_url_count = match connection_url_count {
        0 | 1 => true,
        _ => {
            warn!(
                plugin = descriptor.id.as_str(),
                provider_type = descriptor.provider_type(),
                "indexer descriptor rejected: multiple connection_url config field roles"
            );
            false
        }
    };
    if !has_valid_connection_url_count {
        return false;
    }

    // The host shows one sign-in challenge beside one answer field.
    let login_challenge_answers = descriptor
        .config_fields()
        .iter()
        .filter(|field| field.role == Some(ConfigFieldRole::LoginChallengeAnswer))
        .collect::<Vec<_>>();
    if login_challenge_answers.len() > 1
        || login_challenge_answers.iter().any(|field| {
            !matches!(
                field.field_type,
                scryer_plugin_sdk::ConfigFieldType::String
                    | scryer_plugin_sdk::ConfigFieldType::Password
            )
        })
    {
        warn!(
            plugin = descriptor.id.as_str(),
            provider_type = descriptor.provider_type(),
            "indexer descriptor rejected: login_challenge_answer must be one string or password field"
        );
        return false;
    }

    true
}

fn default_indexer_connection_url(descriptor: &PluginDescriptor) -> Option<String> {
    descriptor
        .config_fields()
        .iter()
        .find(|field| field.role == Some(ConfigFieldRole::ConnectionUrl))
        .and_then(|field| field.default_value.clone())
        .filter(|value| !value.trim().is_empty())
}

fn binding_allowed_for_plugin(
    binding: SdkHostBinding,
    descriptor: &PluginDescriptor,
    load_source: PluginLoadSource,
) -> bool {
    match binding {
        SdkHostBinding::SmgOpenSubtitlesApiKey => {
            load_source.can_use_first_party_host_bindings()
                && descriptor.plugin_type() == "subtitle_provider"
                && descriptor.id.eq_ignore_ascii_case("opensubtitles")
                && descriptor
                    .provider_type()
                    .eq_ignore_ascii_case("opensubtitles")
        }
    }
}

/// Wire the host-process host for a notification plugin.
///
/// The host-process capability lets a plugin spawn real OS processes on the host
/// and is therefore reserved for Scryer's own first-party plugins. Any plugin
/// that is not first-party (including community and operator-supplied notifiers)
/// receives a disabled host with an empty allowlist, so `scryer_process_exec`
/// always returns PermissionDenied regardless of a self-declared
/// `requires_host_process`. This reuses the same first-party trust gate as
/// first-party host bindings (`can_use_first_party_host_bindings`).
fn process_host_for_notification(
    loaded: &LoadedPlugin,
    config: Option<&SavedConfig>,
) -> ProcessHost {
    if loaded.load_source.can_use_first_party_host_bindings() {
        ProcessHost::from_descriptor(&loaded.descriptor, config)
    } else {
        ProcessHost::disabled()
    }
}

/// Wire raw socket permissions for first-party notification plugins.
///
/// SMTP-style notification providers need local/LAN sockets, but the grant must
/// come from Scryer's first-party descriptor plus the channel config. Community
/// and operator-supplied plugins receive a disabled host even if they
/// self-declare socket permissions.
fn socket_host_for_notification(loaded: &LoadedPlugin, config: Option<&SavedConfig>) -> SocketHost {
    if loaded.load_source.can_use_first_party_host_bindings() {
        SocketHost::from_descriptor(&loaded.descriptor, config)
    } else {
        SocketHost::disabled()
    }
}

fn allowed_host_pattern_is_valid(host: &str) -> bool {
    let host = host.trim();
    if host.is_empty()
        || host == "*"
        || host.contains("://")
        || host.contains('/')
        || host.contains('?')
        || host.contains('#')
        || host.contains(':')
    {
        return false;
    }

    if let Some(suffix) = host.strip_prefix("*.") {
        return !suffix.is_empty() && !suffix.contains('*') && url::Host::parse(suffix).is_ok();
    }

    !host.contains('*') && url::Host::parse(host).is_ok()
}

pub fn build_indexer_plugin_provider(
    external_wasm_bytes: &[ExternalPluginWasm<'_>],
    disabled_builtins: &[String],
) -> WasmIndexerPluginProvider {
    let mut provider = WasmIndexerPluginProvider::empty();

    for plugin in external_wasm_bytes {
        provider = provider.with_external_plugin(*plugin);
    }

    for asset in crate::builtins::INDEXER_BUILTINS {
        provider = provider.with_builtin_asset(*asset);
    }

    for provider_type in disabled_builtins {
        provider = provider.without_provider_type(provider_type);
    }

    provider
}

pub fn build_indexer_plugin_provider_from_runtime_plugins(
    runtime_plugins: &[RuntimePluginLoad],
    disabled_builtins: &[String],
) -> WasmIndexerPluginProvider {
    let mut provider = WasmIndexerPluginProvider::empty();

    for plugin in runtime_plugins.iter().cloned() {
        provider = provider.with_runtime_plugin(plugin);
    }

    for asset in crate::builtins::INDEXER_BUILTINS {
        provider = provider.with_builtin_asset(*asset);
    }

    for provider_type in disabled_builtins {
        provider = provider.without_provider_type(provider_type);
    }

    provider
}

pub fn build_download_client_plugin_provider(
    external_wasm_bytes: &[ExternalPluginWasm<'_>],
    disabled_builtins: &[String],
) -> WasmDownloadClientPluginProvider {
    let mut provider = WasmDownloadClientPluginProvider::empty();

    for plugin in external_wasm_bytes {
        provider = provider.with_external_plugin(*plugin);
    }

    for provider_type in disabled_builtins {
        provider = provider.without_provider_type(provider_type);
    }

    provider
}

pub fn build_download_client_plugin_provider_from_runtime_plugins(
    runtime_plugins: &[RuntimePluginLoad],
    disabled_builtins: &[String],
) -> WasmDownloadClientPluginProvider {
    let mut provider = WasmDownloadClientPluginProvider::empty();

    for plugin in runtime_plugins.iter().cloned() {
        provider = provider.with_runtime_plugin(plugin);
    }

    for provider_type in disabled_builtins {
        provider = provider.without_provider_type(provider_type);
    }

    provider
}

// ── Subtitle provider plugin provider ────────────────────────────────

pub struct WasmSubtitlePluginProvider {
    plugins: HashMap<String, LoadedPlugin>,
    aliases: HashMap<String, String>,
    archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
}

impl WasmSubtitlePluginProvider {
    pub fn empty() -> Self {
        Self {
            plugins: HashMap::new(),
            aliases: HashMap::new(),
            archive_provider: None,
        }
    }

    pub fn with_archive_extractor_provider(
        mut self,
        archive_provider: Arc<dyn ArchiveExtractorPluginProvider>,
    ) -> Self {
        self.archive_provider = Some(archive_provider);
        self
    }

    pub fn with_external_bytes(self, wasm_bytes: &[u8]) -> Self {
        self.with_external_plugin(ExternalPluginWasm {
            bytes: wasm_bytes,
            first_party: false,
        })
    }

    fn prepare_external_plugin_record(
        plugin: ExternalPluginWasm<'_>,
    ) -> Result<LoadedPluginRecord, String> {
        let (descriptor, wasm_bytes) = load_from_bytes(plugin.bytes)?;
        if !validate_descriptor_for_type(
            &descriptor,
            Some("subtitle_provider"),
            PluginLoadSource::External {
                first_party: plugin.first_party,
            },
        ) {
            return Err("subtitle provider descriptor rejected".to_string());
        }
        Ok(LoadedPluginRecord::new(LoadedPlugin::from_owned(
            descriptor, wasm_bytes,
        )))
    }

    fn prepare_runtime_plugin_record(
        plugin: RuntimePluginLoad,
    ) -> Result<LoadedPluginRecord, String> {
        if !validate_descriptor_for_type(
            &plugin.descriptor,
            Some("subtitle_provider"),
            PluginLoadSource::External {
                first_party: plugin.first_party,
            },
        ) {
            return Err("subtitle provider descriptor rejected".to_string());
        }
        check_held_payload_contract(&plugin.descriptor, &plugin.wasm_bytes)?;
        Ok(LoadedPluginRecord::new(
            LoadedPlugin::from_owned(plugin.descriptor, plugin.wasm_bytes)
                .with_installation_id(plugin.installation_id)
                .with_settings(plugin.settings),
        ))
    }

    fn with_external_plugin(mut self, plugin: ExternalPluginWasm<'_>) -> Self {
        match Self::prepare_external_plugin_record(plugin) {
            Ok(record) => {
                info!(
                    plugin = record.loaded.descriptor.name.as_str(),
                    version = record.loaded.descriptor.version.as_str(),
                    provider_type = record.primary_key.as_str(),
                    "registered external subtitle provider plugin"
                );
                register_loaded_plugin(&mut self.plugins, &mut self.aliases, record);
            }
            Err(error) => {
                warn!(error = %error, "failed to load external subtitle provider plugin");
            }
        }
        self
    }

    fn with_runtime_plugin(mut self, plugin: RuntimePluginLoad) -> Self {
        match Self::prepare_runtime_plugin_record(plugin) {
            Ok(record) => {
                register_loaded_plugin(&mut self.plugins, &mut self.aliases, record);
            }
            Err(error) => {
                warn!(error = %error, "failed to load runtime subtitle provider plugin");
            }
        }
        self
    }

    pub fn without_provider_type(mut self, provider_type: &str) -> Self {
        let _ = remove_loaded_plugin(&mut self.plugins, &mut self.aliases, provider_type);
        self
    }

    /// This build ships no built-in subtitle provider.
    fn restore_builtin_provider_type(
        &mut self,
        provider_type: &str,
    ) -> Result<Vec<String>, String> {
        Err(no_builtin_subtitle_provider(provider_type))
    }

    /// This build ships no built-in subtitle provider.
    fn prepare_builtin_provider_type(&self, provider_type: &str) -> Result<(), String> {
        Err(no_builtin_subtitle_provider(provider_type))
    }

    fn upsert_runtime_plugin_record(
        &mut self,
        plugin: RuntimePluginLoad,
    ) -> Result<Vec<String>, String> {
        let record = Self::prepare_runtime_plugin_record(plugin)?;
        insert_loaded_plugin(
            &mut self.plugins,
            &mut self.aliases,
            record,
            ExistingPlugin::Replace,
        )
        .map_err(|error| error.to_string())
    }

    fn remove_provider_type(&mut self, provider_type: &str) -> Vec<String> {
        remove_loaded_plugin(&mut self.plugins, &mut self.aliases, provider_type)
    }

    fn get_loaded(&self, provider_type: &str) -> Option<&LoadedPlugin> {
        resolve_loaded_plugin(&self.plugins, &self.aliases, provider_type)
    }

    /// Build the align client for a loaded subtitle-*sync* plugin.
    ///
    /// Alignment travels as `PluginSubtitleCommand::Sync`, whose payload is a
    /// `SubtitleSyncPluginProcessRequest`, inside the command envelope the
    /// `scryer:subtitle/subtitle-provider` world's opaque JSON payload carries.
    /// A sync plugin therefore needs no world of its own and routes through the
    /// ordinary subtitle component host. See [`crate::subtitle_sync_adapter`].
    fn subtitle_sync_client_from_loaded(
        loaded: &LoadedPlugin,
    ) -> Option<Arc<dyn SubtitleSyncClient>> {
        let wasm_bytes = match loaded.materialize_wasm() {
            Ok(wasm_bytes) => wasm_bytes,
            Err(error) => {
                warn!(
                    plugin_id = loaded.descriptor.id.as_str(),
                    provider_type = loaded.descriptor.provider_type(),
                    error = %error,
                    "failed to materialize WASM subtitle sync plugin bytes"
                );
                return None;
            }
        };
        // The client refuses a file that is not a component, so that reaches
        // the log at load and not an hour into an align job.
        match WasmSubtitleSyncClient::new(wasm_bytes, &loaded.descriptor) {
            Ok(client) => Some(Arc::new(
                client.with_plugin_settings(loaded.settings.clone()),
            )),
            Err(error) => {
                warn!(
                    plugin_id = loaded.descriptor.id.as_str(),
                    provider_type = loaded.descriptor.provider_type(),
                    error = %error,
                    "subtitle sync plugin rejected"
                );
                None
            }
        }
    }
}

/// The languages an image subtitle generator reads: the ones it says it
/// supports, and the ones its downloaded resources are for. A generator that
/// carries its models declares no resource. Empty means any language.
fn image_generator_languages(capabilities: &crate::types::SubtitleCapabilities) -> Vec<String> {
    let mut languages: Vec<String> = capabilities
        .supported_languages
        .iter()
        .chain(
            capabilities
                .generator_resources
                .iter()
                .flat_map(|resource| resource.languages.iter()),
        )
        .cloned()
        .collect();
    languages.sort();
    languages.dedup();
    languages
}

impl SubtitlePluginProvider for WasmSubtitlePluginProvider {
    fn client_for_config(
        &self,
        config: &SubtitleProviderConfig,
        host_bindings: &HashMap<PluginHostBindingId, String>,
    ) -> Option<Arc<dyn SubtitleProviderClient>> {
        let provider = config.provider_type.trim().to_ascii_lowercase();
        let loaded = self.get_loaded(&provider)?;
        let wasm_bytes = match loaded.materialize_wasm() {
            Ok(wasm_bytes) => wasm_bytes,
            Err(error) => {
                warn!(
                    subtitle_provider = config.name.as_str(),
                    provider_type = provider.as_str(),
                    error = %error,
                    "failed to materialize WASM subtitle provider bytes"
                );
                return None;
            }
        };
        match WasmSubtitleClient::new_with_plugin_settings(
            wasm_bytes,
            loaded.descriptor.clone(),
            config.clone(),
            host_bindings.clone(),
            self.archive_provider.clone(),
            loaded.settings.clone(),
        ) {
            Ok(client) => Some(Arc::new(client)),
            Err(error) => {
                warn!(
                    subtitle_provider = config.name.as_str(),
                    provider_type = provider.as_str(),
                    error = %error,
                    "failed to instantiate WASM subtitle provider plugin"
                );
                None
            }
        }
    }

    fn subtitle_sync_client(&self) -> Option<Arc<dyn SubtitleSyncClient>> {
        self.plugins
            .values()
            .find(|loaded| loaded.descriptor.provider_type() == "enhanced-subtitle-sync")
            .and_then(Self::subtitle_sync_client_from_loaded)
    }

    fn image_subtitle_generators(&self) -> Vec<scryer_application::ImageSubtitleGenerator> {
        use scryer_application::subtitles::image_input::ImageSubtitleCodec;
        let mut generators: Vec<_> = self
            .plugins
            .iter()
            .filter_map(|(provider_type, loaded)| {
                let capabilities = &loaded.descriptor.subtitle()?.capabilities;
                if capabilities.mode != SubtitleProviderMode::Generator {
                    return None;
                }
                let codecs: Vec<_> = [
                    (
                        crate::types::SubtitleImageCodec::Pgs,
                        ImageSubtitleCodec::Pgs,
                    ),
                    (
                        crate::types::SubtitleImageCodec::Vobsub,
                        ImageSubtitleCodec::Vobsub,
                    ),
                ]
                .into_iter()
                .filter(|(sdk, _)| capabilities.generates_from_image_codec(*sdk))
                .map(|(_, codec)| codec)
                .collect();
                if codecs.is_empty() {
                    return None;
                }
                Some(scryer_application::ImageSubtitleGenerator {
                    provider_type: provider_type.clone(),
                    codecs,
                    languages: image_generator_languages(capabilities),
                })
            })
            .collect();
        generators.sort_by(|left, right| left.provider_type.cmp(&right.provider_type));
        generators
    }

    fn generator_client(&self, provider_type: &str) -> Option<Arc<dyn SubtitleProviderClient>> {
        let provider = provider_type.trim().to_ascii_lowercase();
        let loaded = self.get_loaded(&provider)?;
        let capabilities = &loaded.descriptor.subtitle()?.capabilities;
        if capabilities.mode != SubtitleProviderMode::Generator
            && !capabilities.supports_text_cleanup
        {
            return None;
        }
        // Generators and cleanup take no provider configuration: they run on
        // the operator's own files, not against a catalog account.
        let now = chrono::Utc::now();
        let config = SubtitleProviderConfig {
            id: format!("generator:{provider}"),
            name: loaded.descriptor.name.clone(),
            provider_type: provider.clone(),
            config_json: "{}".to_string(),
            enabled_facets: Default::default(),
            is_enabled: true,
            last_health_status: None,
            last_error: None,
            last_error_at: None,
            disabled_until: None,
            created_at: now,
            updated_at: now,
        };
        self.client_for_config(&config, &HashMap::new())
    }

    fn text_cleanup_client(&self, language: &str) -> Option<Arc<dyn SubtitleProviderClient>> {
        let mut candidates: Vec<_> = self
            .plugins
            .iter()
            .filter(|(_, loaded)| {
                loaded.descriptor.subtitle().is_some_and(|subtitle| {
                    let capabilities = &subtitle.capabilities;
                    capabilities.supports_text_cleanup
                        && (capabilities.text_cleanup_languages.is_empty()
                            || capabilities
                                .text_cleanup_languages
                                .iter()
                                .any(|candidate| candidate.eq_ignore_ascii_case(language)))
                })
            })
            .map(|(provider_type, _)| provider_type.clone())
            .collect();
        candidates.sort();
        candidates
            .into_iter()
            .find_map(|provider_type| self.generator_client(&provider_type))
    }

    fn available_provider_types(&self) -> Vec<String> {
        self.plugins.keys().cloned().collect()
    }

    fn builtin_provider_types(&self) -> Vec<String> {
        Vec::new()
    }

    fn plugin_version_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.version.clone())
    }

    fn plugin_sdk_version_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.sdk_version.clone())
    }

    fn plugin_sdk_constraint_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| plugin_descriptor_sdk_constraint(&loaded.descriptor))
    }

    fn supports_catalog_search_for_provider(&self, provider_type: &str) -> bool {
        self.get_loaded(provider_type)
            .and_then(|loaded| loaded.descriptor.subtitle())
            .is_some_and(|subtitle| subtitle.capabilities.mode == SubtitleProviderMode::Catalog)
    }

    fn recommended_facets_for_provider(&self, provider_type: &str) -> Vec<String> {
        self.get_loaded(provider_type)
            .and_then(|loaded| loaded.descriptor.subtitle())
            .map_or_default(|subtitle| subtitle.capabilities.recommended_facets.clone())
    }

    fn config_fields_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        self.get_loaded(provider_type)
            .map_or_default(|loaded| config_fields_to_domain(loaded.descriptor.config_fields()))
    }

    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.name.clone())
    }

    fn plugin_description_for_provider(&self, provider_type: &str) -> Option<String> {
        crate::builtins::builtin_description_for_provider(provider_type).map(str::to_string)
    }

    fn reload_plugins(
        &self,
        _external_wasm_bytes: &[ExternalPluginWasm<'_>],
        _disabled_builtins: &[String],
    ) -> Result<(), String> {
        Err("use DynamicSubtitlePluginProvider for reload".to_string())
    }
}

pub struct DynamicSubtitlePluginProvider {
    inner: std::sync::RwLock<WasmSubtitlePluginProvider>,
    client_cache: SubtitleClientCache,
}

impl DynamicSubtitlePluginProvider {
    pub fn new(provider: WasmSubtitlePluginProvider) -> Self {
        Self {
            inner: std::sync::RwLock::new(provider),
            client_cache: std::sync::Mutex::new(HashMap::new()),
        }
    }

    fn invalidate_provider_keys(&self, provider_keys: &[String]) {
        if provider_keys.is_empty() {
            return;
        }
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.retain(|(provider_type, _, _, _, _), _| !provider_keys.contains(provider_type));
        }
    }

    pub fn reload(&self, mut new_provider: WasmSubtitlePluginProvider) {
        let mut guard = self
            .inner
            .write()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        new_provider.archive_provider = guard.archive_provider.clone();
        *guard = new_provider;
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.clear();
        }
        info!("subtitle plugin provider reloaded");
    }
}

impl SubtitlePluginProvider for DynamicSubtitlePluginProvider {
    fn set_installed_plugins(&self, installed: &[scryer_application::InstalledPluginResources]) {
        if let Some(cache) = crate::resource_cache::shared() {
            cache.set_installed(installed);
        }
    }

    fn builtin_descriptor_for_provider(&self, provider_type: &str) -> Option<PluginDescriptor> {
        let _ = provider_type;
        None
    }

    fn restore_builtin_plugin_with_settings(
        &self,
        provider_type: &str,
        settings: std::collections::BTreeMap<String, String>,
    ) -> Result<(), String> {
        // This build ships no built-in subtitle provider to apply them to.
        let _ = (provider_type, settings);
        Err("builtin settings target is unavailable".to_string())
    }

    fn reload_runtime_plugins_with_builtin_settings(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
        settings: &std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
    ) -> Result<(), String> {
        let mut provider =
            build_subtitle_plugin_provider_from_runtime_plugins(runtime_plugins, disabled_builtins);
        apply_builtin_settings(&mut provider.plugins, settings)?;
        self.reload(provider);
        Ok(())
    }

    fn client_for_config(
        &self,
        config: &SubtitleProviderConfig,
        host_bindings: &HashMap<PluginHostBindingId, String>,
    ) -> Option<Arc<dyn SubtitleProviderClient>> {
        let provider_key = config.provider_type.trim().to_ascii_lowercase();
        let cache_key = (
            provider_key.clone(),
            config.id.clone(),
            config.updated_at.to_rfc3339(),
            cache_fingerprint(&config.config_json),
            host_binding_cache_key(host_bindings),
        );

        if let Ok(cache) = self.client_cache.lock()
            && let Some(client) = cache.get(&cache_key)
        {
            return Some(Arc::clone(client));
        }

        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        let client = guard.client_for_config(config, host_bindings)?;

        if let Ok(mut cache) = self.client_cache.lock() {
            return Some(insert_subtitle_client_cache(
                &mut cache,
                cache_key,
                Arc::clone(&client),
            ));
        }

        Some(client)
    }

    fn subtitle_sync_client(&self) -> Option<Arc<dyn SubtitleSyncClient>> {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.subtitle_sync_client()
    }

    fn image_subtitle_generators(&self) -> Vec<scryer_application::ImageSubtitleGenerator> {
        self.inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned")
            .image_subtitle_generators()
    }

    fn generator_client(&self, provider_type: &str) -> Option<Arc<dyn SubtitleProviderClient>> {
        self.inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned")
            .generator_client(provider_type)
    }

    fn text_cleanup_client(&self, language: &str) -> Option<Arc<dyn SubtitleProviderClient>> {
        self.inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned")
            .text_cleanup_client(language)
    }

    fn available_provider_types(&self) -> Vec<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.available_provider_types()
    }

    fn builtin_provider_types(&self) -> Vec<String> {
        Vec::new()
    }

    fn plugin_version_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.plugin_version_for_provider(provider_type)
    }

    fn plugin_sdk_version_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.plugin_sdk_version_for_provider(provider_type)
    }

    fn plugin_sdk_constraint_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.plugin_sdk_constraint_for_provider(provider_type)
    }

    fn supports_catalog_search_for_provider(&self, provider_type: &str) -> bool {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.supports_catalog_search_for_provider(provider_type)
    }

    fn recommended_facets_for_provider(&self, provider_type: &str) -> Vec<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.recommended_facets_for_provider(provider_type)
    }

    fn config_fields_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.config_fields_for_provider(provider_type)
    }

    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.plugin_name_for_provider(provider_type)
    }

    fn plugin_description_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned");
        guard.plugin_description_for_provider(provider_type)
    }

    fn reload_plugins(
        &self,
        external_wasm_bytes: &[ExternalPluginWasm<'_>],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reload(build_subtitle_plugin_provider(
            external_wasm_bytes,
            disabled_builtins,
        ));
        Ok(())
    }

    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reload(build_subtitle_plugin_provider_from_runtime_plugins(
            runtime_plugins,
            disabled_builtins,
        ));
        Ok(())
    }

    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        if let Some(cache) = crate::resource_cache::shared() {
            cache.add_installed(&plugin.descriptor);
        }
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicSubtitlePluginProvider lock poisoned");
            guard.upsert_runtime_plugin_record(plugin)?
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }

    fn remove_runtime_plugin(&self, provider_type: &str) -> Result<(), String> {
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicSubtitlePluginProvider lock poisoned");
            guard.remove_provider_type(provider_type)
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }

    fn restore_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicSubtitlePluginProvider lock poisoned");
            guard.restore_builtin_provider_type(provider_type)?
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }

    fn prepare_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        self.inner
            .read()
            .expect("DynamicSubtitlePluginProvider lock poisoned")
            .prepare_builtin_provider_type(provider_type)
    }
}

fn no_builtin_subtitle_provider(provider_type: &str) -> String {
    format!("no built-in subtitle plugin is available for provider '{provider_type}'")
}

fn host_binding_cache_key(host_bindings: &HashMap<PluginHostBindingId, String>) -> String {
    let mut entries = host_bindings
        .iter()
        .map(|(binding, value)| (binding.as_str(), value))
        .collect::<Vec<_>>();
    entries.sort_by(|left, right| left.0.cmp(right.0));
    cache_fingerprint(
        &entries
            .into_iter()
            .map(|(binding, value)| format!("{binding}={value}"))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

// ── Archive extractor plugin provider ────────────────────────────────

pub struct WasmArchiveExtractorPluginProvider {
    plugins: HashMap<String, LoadedPlugin>,
}

impl WasmArchiveExtractorPluginProvider {
    pub fn empty() -> Self {
        Self {
            plugins: HashMap::new(),
        }
    }

    fn prepare_external_plugin_record(
        plugin: ExternalPluginWasm<'_>,
    ) -> Result<LoadedPluginRecord, String> {
        let (descriptor, wasm_bytes) = load_from_bytes(plugin.bytes)?;
        if !validate_descriptor_for_type(
            &descriptor,
            Some("archive_extractor"),
            PluginLoadSource::External {
                first_party: plugin.first_party,
            },
        ) {
            return Err("archive extractor descriptor rejected".to_string());
        }
        Ok(LoadedPluginRecord::new(LoadedPlugin::from_owned(
            descriptor, wasm_bytes,
        )))
    }

    fn prepare_runtime_plugin_record(
        plugin: RuntimePluginLoad,
    ) -> Result<LoadedPluginRecord, String> {
        if !validate_descriptor_for_type(
            &plugin.descriptor,
            Some("archive_extractor"),
            PluginLoadSource::External {
                first_party: plugin.first_party,
            },
        ) {
            return Err("archive extractor descriptor rejected".to_string());
        }
        check_held_payload_contract(&plugin.descriptor, &plugin.wasm_bytes)?;
        if plugin.installation_id.as_deref().is_none_or(str::is_empty) {
            return Err("archive extractor installation identity is unavailable".into());
        }
        Ok(LoadedPluginRecord::new(
            LoadedPlugin::from_owned(plugin.descriptor, plugin.wasm_bytes)
                .with_installation_id(plugin.installation_id)
                .with_settings(plugin.settings),
        ))
    }

    fn with_external_plugin(mut self, plugin: ExternalPluginWasm<'_>) -> Self {
        match Self::prepare_external_plugin_record(plugin) {
            Ok(record) => {
                info!(
                    plugin = record.loaded.descriptor.name.as_str(),
                    version = record.loaded.descriptor.version.as_str(),
                    provider_type = record.primary_key.as_str(),
                    "registered external archive extractor plugin"
                );
                self.insert_archive_plugin(record.loaded);
            }
            Err(error) => {
                warn!(error = %error, "failed to load external archive extractor plugin");
            }
        }
        self
    }

    fn with_runtime_plugin(mut self, plugin: RuntimePluginLoad) -> Self {
        match Self::prepare_runtime_plugin_record(plugin) {
            Ok(record) => {
                self.insert_archive_plugin(record.loaded);
            }
            Err(error) => {
                warn!(error = %error, "failed to load runtime archive extractor plugin");
            }
        }
        self
    }

    pub fn without_provider_type(mut self, provider_type: &str) -> Self {
        self.plugins.retain(|_, loaded| {
            !loaded
                .descriptor
                .provider_type()
                .eq_ignore_ascii_case(provider_type)
        });
        self
    }

    fn insert_archive_plugin(&mut self, loaded: LoadedPlugin) {
        let key = loaded
            .installation_id
            .clone()
            .unwrap_or_else(|| format!("external:{}", loaded.descriptor.id));
        self.plugins.insert(key, loaded);
    }

    fn provider_supports_format(loaded: &LoadedPlugin, format: ArchivePluginFormat) -> bool {
        loaded
            .descriptor
            .archive_extractor()
            .map_or_default(|descriptor| descriptor.capabilities.formats.contains(&format))
    }

    fn provider_for_format(&self, format: ArchivePluginFormat) -> AppResult<Option<&LoadedPlugin>> {
        let mut eligible = self
            .plugins
            .values()
            .filter(|loaded| Self::provider_supports_format(loaded, format));
        let selected = eligible.next();
        if eligible.next().is_some() {
            return Err(AppError::validation_refused(
                crate::error_reasons::PluginHostReason::ArchiveExtractorConflict,
                "Multiple enabled archive extraction plugins support this format. Disable one in Settings → Plugins.",
            ));
        }
        Ok(selected)
    }

    fn selection_for_loaded(loaded: &LoadedPlugin) -> AppResult<ArchiveExtractorSelection> {
        let wasm_bytes = loaded.materialize_wasm().map_err(AppError::Repository)?;
        let client = WasmArchiveExtractorClient::new(wasm_bytes, loaded.descriptor.clone())?;
        let mut selection = ArchiveExtractorSelection {
            installation_id: loaded.installation_id.clone(),
            client: Arc::new(client),
            passwords: Default::default(),
        };
        if loaded.installation_id.is_some() {
            selection.passwords.extend_settings(
                loaded
                    .settings
                    .get("additional_passwords")
                    .map_or_default(String::as_str),
            );
        }
        Ok(selection)
    }
}

impl ArchiveExtractorPluginProvider for WasmArchiveExtractorPluginProvider {
    fn client_for_format(
        &self,
        format: ArchivePluginFormat,
    ) -> Option<Arc<dyn ArchiveExtractorClient>> {
        self.select_for_format(format)
            .ok()
            .flatten()
            .map(|selection| selection.client)
    }

    fn select_for_format(
        &self,
        format: ArchivePluginFormat,
    ) -> AppResult<Option<ArchiveExtractorSelection>> {
        self.provider_for_format(format)?
            .map(Self::selection_for_loaded)
            .transpose()
    }

    fn available_provider_types(&self) -> Vec<String> {
        let mut keys = self
            .plugins
            .values()
            .map(|loaded| loaded.descriptor.provider_type().to_string())
            .collect::<Vec<_>>();
        keys.sort();
        keys.dedup();
        keys
    }

    fn reload_runtime_plugins(
        &self,
        _runtime_plugins: &[RuntimePluginLoad],
        _disabled_builtins: &[String],
    ) -> Result<(), String> {
        Err("use DynamicArchiveExtractorPluginProvider for reload".to_string())
    }
}

pub struct DynamicArchiveExtractorPluginProvider {
    inner: std::sync::RwLock<WasmArchiveExtractorPluginProvider>,
    client_cache: ArchiveExtractorClientCache,
}

impl DynamicArchiveExtractorPluginProvider {
    pub fn new(provider: WasmArchiveExtractorPluginProvider) -> Self {
        Self {
            inner: std::sync::RwLock::new(provider),
            client_cache: std::sync::Mutex::new(HashMap::new()),
        }
    }

    pub fn reload(&self, new_provider: WasmArchiveExtractorPluginProvider) {
        let mut guard = self
            .inner
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = new_provider;
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.clear();
        }
    }
}

impl ArchiveExtractorPluginProvider for DynamicArchiveExtractorPluginProvider {
    fn client_for_format(
        &self,
        format: ArchivePluginFormat,
    ) -> Option<Arc<dyn ArchiveExtractorClient>> {
        self.select_for_format(format)
            .ok()
            .flatten()
            .map(|selection| selection.client)
    }

    fn select_for_format(
        &self,
        format: ArchivePluginFormat,
    ) -> AppResult<Option<ArchiveExtractorSelection>> {
        // Keep the registry read lock through cache access so reload cannot
        // repopulate the cache with an older installation's client/settings.
        let guard = self
            .inner
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(loaded) = guard.provider_for_format(format)? else {
            return Ok(None);
        };
        let cache_key = loaded
            .installation_id
            .clone()
            .unwrap_or_else(|| format!("external:{}", loaded.descriptor.id));
        if let Ok(cache) = self.client_cache.lock()
            && let Some(selection) = cache.get(&cache_key)
        {
            return Ok(Some(selection.clone()));
        }
        let selection = WasmArchiveExtractorPluginProvider::selection_for_loaded(loaded)?;
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.insert(cache_key, selection.clone());
        }
        Ok(Some(selection))
    }

    fn available_provider_types(&self) -> Vec<String> {
        let guard = self
            .inner
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.available_provider_types()
    }

    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        let mut guard = self
            .inner
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let record = WasmArchiveExtractorPluginProvider::prepare_runtime_plugin_record(plugin)?;
        guard.insert_archive_plugin(record.loaded);
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.clear();
        }
        Ok(())
    }

    fn remove_runtime_plugin(&self, installation_id: &str) -> Result<(), String> {
        let mut guard = self
            .inner
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.plugins.remove(installation_id);
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.clear();
        }
        Ok(())
    }

    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reload(
            build_archive_extractor_plugin_provider_from_runtime_plugins(
                runtime_plugins,
                disabled_builtins,
            ),
        );
        Ok(())
    }
}

fn cache_fingerprint(value: &str) -> String {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

#[expect(
    clippy::disallowed_methods,
    reason = "hashed: the client revision must not change with the encoder"
)]
fn indexer_client_revision(config: &IndexerConfig, now: chrono::DateTime<chrono::Utc>) -> String {
    let caps = scryer_application::cached_indexer_caps(config, now).snapshot;
    let caps = serde_json::to_string(&caps).expect("capabilities are JSON serializable");
    // Caps write-back deliberately leaves updated_at unchanged. Replace a
    // retained client only when its capability content changes, not its TTL.
    format!(
        "{}:{}",
        config.updated_at.to_rfc3339(),
        cache_fingerprint(&caps)
    )
}

pub fn build_subtitle_plugin_provider(
    external_wasm_bytes: &[ExternalPluginWasm<'_>],
    disabled_builtins: &[String],
) -> WasmSubtitlePluginProvider {
    let mut provider = WasmSubtitlePluginProvider::empty();

    for plugin in external_wasm_bytes {
        provider = provider.with_external_plugin(*plugin);
    }

    for provider_type in disabled_builtins {
        provider = provider.without_provider_type(provider_type);
    }

    provider
}

pub fn build_subtitle_plugin_provider_from_runtime_plugins(
    runtime_plugins: &[RuntimePluginLoad],
    disabled_builtins: &[String],
) -> WasmSubtitlePluginProvider {
    let mut provider = WasmSubtitlePluginProvider::empty();

    for plugin in runtime_plugins.iter().cloned() {
        provider = provider.with_runtime_plugin(plugin);
    }

    for provider_type in disabled_builtins {
        provider = provider.without_provider_type(provider_type);
    }

    provider
}

pub fn build_archive_extractor_plugin_provider(
    external_wasm_bytes: &[ExternalPluginWasm<'_>],
    disabled_builtins: &[String],
) -> WasmArchiveExtractorPluginProvider {
    let mut provider = WasmArchiveExtractorPluginProvider::empty();

    for plugin in external_wasm_bytes {
        provider = provider.with_external_plugin(*plugin);
    }

    for provider_type in disabled_builtins {
        provider = provider.without_provider_type(provider_type);
    }

    provider
}

pub fn build_archive_extractor_plugin_provider_from_runtime_plugins(
    runtime_plugins: &[RuntimePluginLoad],
    _disabled_builtins: &[String],
) -> WasmArchiveExtractorPluginProvider {
    let mut provider = WasmArchiveExtractorPluginProvider::empty();

    for plugin in runtime_plugins.iter().cloned() {
        provider = provider.with_runtime_plugin(plugin);
    }

    provider
}

/// Scan `plugins_dir` for subdirectories containing `plugin.wasm`, load each,
/// call `describe()` to get the plugin descriptor, and return a provider that
/// can create indexer clients for any loaded plugin type.
pub fn load_indexer_plugins(plugins_dir: &Path) -> Result<WasmIndexerPluginProvider, String> {
    use scryer_application::disk::{Disk, EntryKind};
    let mut provider = WasmIndexerPluginProvider::empty();

    let disk = Disk::process();
    let entries = disk
        .list_blocking(plugins_dir)
        .map_err(|e| format!("failed to read plugins directory: {e}"))?;

    for entry in entries {
        let dir = entry.path;
        // A link, or an entry the listing could not classify, is followed.
        let is_dir = match entry.reading.kind() {
            Some(EntryKind::Directory) => true,
            Some(EntryKind::File | EntryKind::Other) => false,
            Some(EntryKind::Symlink) | None => {
                disk.follow_blocking(&dir).kind() == Some(EntryKind::Directory)
            }
        };
        if !is_dir {
            continue;
        }

        let wasm_path = dir.join("plugin.wasm");
        if disk.follow_blocking(&wasm_path).exists() != Some(true) {
            continue;
        }

        match load_single_plugin(&wasm_path) {
            Ok((descriptor, wasm_bytes)) => {
                if !validate_indexer_descriptor(
                    &descriptor,
                    PluginLoadSource::External { first_party: false },
                ) {
                    continue;
                }

                let provider_type = descriptor.provider_type().trim().to_ascii_lowercase();

                // Check for duplicates
                if provider.plugins.contains_key(&provider_type) {
                    warn!(
                        plugin = descriptor.name.as_str(),
                        provider_type = provider_type.as_str(),
                        "skipping plugin: duplicate provider_type already loaded"
                    );
                    continue;
                }

                info!(
                    plugin = descriptor.name.as_str(),
                    version = descriptor.version.as_str(),
                    provider_type = provider_type.as_str(),
                    "loaded indexer plugin"
                );

                let record =
                    LoadedPluginRecord::new(LoadedPlugin::from_owned(descriptor, wasm_bytes));
                register_loaded_plugin(&mut provider.plugins, &mut provider.aliases, record);
            }
            Err(e) => {
                warn!(
                    path = %wasm_path.display(),
                    error = %e,
                    "failed to load plugin"
                );
            }
        }
    }

    Ok(provider)
}

fn load_single_plugin(wasm_path: &Path) -> Result<(PluginDescriptor, Vec<u8>), String> {
    let wasm_bytes = scryer_application::disk::Disk::process()
        .read_blocking(wasm_path)
        .map_err(|e| e.to_string())?;

    load_from_bytes(&wasm_bytes).map_err(String::from)
}

pub(crate) fn parse_config_json_entries(json_str: &str) -> Result<HashMap<String, String>, String> {
    parse_config_json(json_str).map(config_entries)
}

/// A saved configuration as its JSON object. The settings are the operator's
/// own, so a value may be any JSON.
pub(crate) type SavedConfig = serde_json::Map<String, serde_json::Value>;

#[cfg(test)]
pub(crate) fn saved_config(json_str: &str) -> SavedConfig {
    parse_config_json(json_str).expect("the configuration is a JSON object")
}

fn parse_config_json(json_str: &str) -> Result<SavedConfig, String> {
    match scryer_codec::json::from_str(json_str).map_err(|error| error.to_string())? {
        serde_json::Value::Object(object) => Ok(object),
        _ => Err("config_json must be a JSON object".to_string()),
    }
}

/// Each setting as the text a plugin reads. A `null` setting is not set.
fn config_entries(config: SavedConfig) -> HashMap<String, String> {
    config
        .into_iter()
        .filter_map(|(key, value)| match value {
            serde_json::Value::Null => None,
            serde_json::Value::String(value) => Some((key, value.trim().to_string())),
            other => Some((key, other.to_string())),
        })
        .collect()
}

/// Compute a base URL from host/port/use_ssl/url_base in a saved
/// configuration.
fn compute_base_url(parsed: &SavedConfig) -> Option<String> {
    let host = parsed
        .get("host")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())?;
    let port = parsed.get("port").and_then(|v| match v {
        serde_json::Value::String(s) => Some(s.as_str().to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    });
    let use_ssl = parsed
        .get("use_ssl")
        .or_else(|| parsed.get("useSsl"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let url_base = parsed
        .get("url_base")
        .or_else(|| parsed.get("urlBase"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty());

    let protocol = if use_ssl { "https" } else { "http" };
    let mut url = format!("{protocol}://{host}");
    if let Some(p) = port.filter(|p| !p.is_empty()) {
        url.push(':');
        url.push_str(&p);
    }
    if let Some(base) = url_base {
        let normalized = base.trim_start_matches('/');
        if !normalized.is_empty() {
            url.push('/');
            url.push_str(normalized);
        }
    }
    Some(url)
}

/// Build the list of hosts a plugin may reach.
///
/// The allowed hosts are derived from:
/// 1. The plugin's `allowed_hosts` descriptor field (static declarations).
/// 2. The hostname from `base_url` (indexer plugins).
/// 3. Hostnames from `config_values` that parse as URLs (notification plugins).
///
/// If the resulting set is empty, no hosts are allowed (plugin has no network access).
pub(crate) fn allowed_hosts_for_descriptor<'a>(
    descriptor: &PluginDescriptor,
    base_url: Option<&str>,
    config_values: impl IntoIterator<Item = &'a String>,
) -> Vec<String> {
    let mut hosts: Vec<String> = descriptor.allowed_hosts().to_vec();

    // Add hostname from base_url (indexer plugins)
    if let Some(url_str) = base_url
        && let Some(host) = host_from_url(url_str)
    {
        hosts.push(host);
    }

    // Add hostnames from saved settings that parse as URLs (notification plugins)
    hosts.extend(
        config_values
            .into_iter()
            .filter_map(|value| host_from_url(value)),
    );

    hosts
}

/// Build the operator egress authority for a plugin instance.
///
/// Mirrors [`allowed_hosts_for_descriptor`]: the origins come from the
/// configured `base_url` plus every saved setting that parses as an
/// absolute HTTP URL. Those are addresses the operator typed, so they may
/// resolve into link-local space (a rootless container's host bridge); anything
/// the plugin chooses on its own stays under the default egress guard.
pub(crate) fn operator_egress_policy_for_descriptor<'a>(
    base_url: Option<&'a str>,
    config_values: impl IntoIterator<Item = &'a String>,
) -> scryer_outbound_http::PluginEgressPolicy {
    scryer_outbound_http::PluginEgressPolicy::for_operator_configured_urls(
        base_url
            .into_iter()
            .chain(config_values.into_iter().map(String::as_str)),
    )
}

fn host_from_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }

    url::Url::parse(trimmed)
        .ok()
        .and_then(|parsed| parsed.host_str().map(ToOwned::to_owned))
}

/// The `descriptor_source` label for one loaded descriptor.
///
/// The five component worlds are structurally identical — `describe` /
/// `process` over `list<u8>` — so a component built for one family can link and
/// answer against another family's host. The *descriptor* is what discriminates,
/// so the label is derived from it rather than from which `describe` attempt
/// happened to return first; deriving it from the loop position mislabelled the
/// family in the load log.
fn descriptor_source_label(descriptor: &PluginDescriptor) -> &'static str {
    match descriptor.provider {
        ProviderDescriptor::Indexer(_) => "indexer_component",
        ProviderDescriptor::ArchiveExtractor(_) => "archive_component",
        ProviderDescriptor::Subtitle(_) => "subtitle_component",
        ProviderDescriptor::DownloadClient(_) => "download_client_component",
        ProviderDescriptor::Notification(_) => "notification_component",
        ProviderDescriptor::ListProvider(_) => "list_component",
    }
}

/// Why an artifact is not a plugin this host can load.
#[derive(Debug)]
pub(crate) enum PluginLoadError {
    /// The file is not a WebAssembly component.
    NotAComponent,
    /// Its descriptor and its component disagree about held payloads.
    HeldPayload(HeldPayloadRefusal),
    /// It uses WASI in a way this host cannot serve.
    UnsupportedWasi(UnsupportedWasi),
    /// It cannot be read, linked or described.
    Artifact(ArtifactFailure),
}

/// Where reading, linking or describing an artifact ended.
#[derive(Debug)]
pub(crate) enum ArtifactFailure {
    /// The component host's own cause.
    Component(ComponentLoadError),
    /// The artifact of an indexer descriptor belongs to another family.
    NotAnIndexer(PluginRuntimeBacking),
    /// No family describes the component, and it embeds no descriptor.
    NoDescriptor,
    /// The thread that enters an indexer once got no runtime of its own.
    InitializationRuntime(std::io::Error),
    InitializationPanicked,
    /// A cause without a type: the words of the embedded descriptor's reader
    /// or of the indexer host's settings.
    Untyped(String),
}

impl std::fmt::Display for ArtifactFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Component(error) => error.fmt(formatter),
            Self::NotAnIndexer(backing) => write!(
                formatter,
                "runtime {backing:?} is not valid for an indexer descriptor"
            ),
            Self::NoDescriptor => {
                formatter.write_str("indexer components must embed a top-level plugin descriptor")
            }
            Self::InitializationRuntime(error) => error.fmt(formatter),
            Self::InitializationPanicked => {
                formatter.write_str("component initialization thread panicked")
            }
            Self::Untyped(detail) => formatter.write_str(detail),
        }
    }
}

impl std::fmt::Display for PluginLoadError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAComponent => {
                formatter.write_str("the plugin file is not a WebAssembly component")
            }
            Self::HeldPayload(refusal) => refusal.fmt(formatter),
            Self::UnsupportedWasi(error) => error.fmt(formatter),
            Self::Artifact(failure) => failure.fmt(formatter),
        }
    }
}

impl std::error::Error for PluginLoadError {}

impl From<UnsupportedWasi> for PluginLoadError {
    fn from(error: UnsupportedWasi) -> Self {
        Self::UnsupportedWasi(error)
    }
}

impl From<String> for PluginLoadError {
    fn from(detail: String) -> Self {
        Self::Artifact(ArtifactFailure::Untyped(detail))
    }
}

impl From<ComponentLoadError> for PluginLoadError {
    fn from(error: ComponentLoadError) -> Self {
        match error {
            ComponentLoadError::UnsupportedWasi(error) => Self::UnsupportedWasi(error),
            error @ (ComponentLoadError::WasiLink(_) | ComponentLoadError::Host(_)) => {
                Self::Artifact(ArtifactFailure::Component(error))
            }
        }
    }
}

impl From<HeldPayloadRefusal> for PluginLoadError {
    fn from(refusal: HeldPayloadRefusal) -> Self {
        Self::HeldPayload(refusal)
    }
}

impl From<PluginLoadError> for String {
    fn from(error: PluginLoadError) -> Self {
        error.to_string()
    }
}

impl From<PluginLoadError> for AppError {
    fn from(error: PluginLoadError) -> Self {
        match error {
            PluginLoadError::NotAComponent => Self::validation_refused(
                crate::error_reasons::PluginHostReason::ArtifactNotComponent,
                error.to_string(),
            ),
            PluginLoadError::HeldPayload(refusal) => {
                Self::validation_refused(refusal, refusal.to_string())
            }
            PluginLoadError::UnsupportedWasi(error) => unsupported_wasi_refusal(&error),
            PluginLoadError::Artifact(failure) => Self::Validation(failure.to_string()),
        }
    }
}

pub(crate) fn load_from_bytes(
    wasm_bytes: &[u8],
) -> Result<(PluginDescriptor, Vec<u8>), PluginLoadError> {
    let started_at = Instant::now();
    require_component(wasm_bytes)?;
    module_cache::reset_failed_modules(wasm_bytes);
    let bytes = wasm_bytes.to_vec();

    if let Some(embedded) = embedded_descriptor_from_wasm(&bytes)? {
        let backing = PluginRuntimeBacking::for_artifact(&embedded.descriptor, &bytes)?;
        // Before linking, whose own message would not name the declaration.
        check_held_payload_contract(&embedded.descriptor, &bytes)?;
        match backing {
            PluginRuntimeBacking::Archive => {
                crate::wasmtime_host::validate_archive_component(&bytes)?;
            }
            PluginRuntimeBacking::Indexer => {
                crate::wasmtime_host::validate_indexer_component(&bytes)?;
            }
            PluginRuntimeBacking::Subtitle => {
                crate::wasmtime_host::validate_subtitle_component(&bytes)?;
            }
            PluginRuntimeBacking::DownloadClient => {
                crate::wasmtime_host::validate_download_client_component(&bytes)?;
            }
            PluginRuntimeBacking::Notification => {
                crate::wasmtime_host::validate_notification_component(&bytes)?;
            }
            PluginRuntimeBacking::List => {
                crate::wasmtime_host::validate_list_component(&bytes)?;
            }
        }
        let descriptor = embedded.descriptor;
        debug!(
            descriptor_source = "embedded",
            descriptor_load_ms = started_at.elapsed().as_millis() as u64,
            plugin_id = descriptor.id.as_str(),
            "loaded plugin descriptor"
        );
        return Ok((descriptor, bytes));
    }

    // A component with no embedded descriptor can still self-describe through
    // its world's `describe` export. The worlds are structurally identical, so
    // an attempt against the wrong host can succeed — the returned descriptor,
    // not the attempt order, is what identifies the family.
    for describe in [
        crate::wasmtime_host::archive_component_describe
            as fn(&[u8]) -> Result<PluginDescriptor, ComponentLoadError>,
        crate::wasmtime_host::subtitle_component_describe,
        crate::wasmtime_host::download_client_component_describe,
        crate::wasmtime_host::notification_component_describe,
        crate::wasmtime_host::list_component_describe,
    ] {
        let descriptor = match describe(&bytes) {
            Ok(descriptor) => descriptor,
            // No family can run it, so no other attempt can succeed.
            Err(ComponentLoadError::UnsupportedWasi(error)) => return Err(error.into()),
            Err(ComponentLoadError::WasiLink(_) | ComponentLoadError::Host(_)) => continue,
        };
        check_held_payload_contract(&descriptor, &bytes)?;
        debug!(
            descriptor_source = descriptor_source_label(&descriptor),
            descriptor_load_ms = started_at.elapsed().as_millis() as u64,
            plugin_id = descriptor.id.as_str(),
            "loaded plugin descriptor"
        );
        return Ok((descriptor, bytes));
    }
    Err(PluginLoadError::Artifact(ArtifactFailure::NoDescriptor))
}

/// Deadline for entering a trusted indexer component once at startup.
#[cfg(not(test))]
const STARTUP_COMPONENT_INIT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
/// Unit tests only: an unoptimized build on a loaded runner can need well over
/// five seconds to initialize a component.
#[cfg(test)]
const STARTUP_COMPONENT_INIT_TIMEOUT: std::time::Duration = std::time::Duration::from_mins(1);

#[derive(Clone, Copy, Debug, Default)]
pub struct WasmPluginDescriptorLoader;

impl PluginDescriptorLoader for WasmPluginDescriptorLoader {
    fn load_descriptor_from_wasm_bytes(&self, wasm_bytes: &[u8]) -> AppResult<PluginDescriptor> {
        load_from_bytes(wasm_bytes)
            .map(|(descriptor, _)| descriptor)
            .map_err(AppError::from)
    }

    fn validate_startup_component(&self, wasm_bytes: &[u8]) -> AppResult<PluginDescriptor> {
        let descriptor = self.load_descriptor_from_wasm_bytes(wasm_bytes)?;
        let initialized_descriptor = match &descriptor.provider {
            ProviderDescriptor::Indexer(_) => {
                // Indexers describe themselves through embedded metadata.
                // Still enter the guest once: linking does not detect a trap
                // or resource failure in component initialization.
                std::thread::scope(|scope| {
                    scope
                        .spawn(|| -> Result<(), PluginLoadError> {
                            let executor = tokio::runtime::Builder::new_current_thread()
                                .enable_all()
                                .build()
                                .map_err(|error| {
                                    PluginLoadError::Artifact(
                                        ArtifactFailure::InitializationRuntime(error),
                                    )
                                })?;
                            executor.block_on(async {
                                use crate::wasmtime_host::component_host::{
                                    ComponentHost, ComponentRuntime,
                                };
                                let runtime = ComponentRuntime::new(
                                    crate::wasmtime_host::engine::shared_async_engine(),
                                    wasm_bytes,
                                )?;
                                // An empty host allowlist denies every HTTP request.
                                // No operator configuration, filesystem preopens,
                                // credentials, or provider services are available.
                                let host = ComponentHost::for_indexer_with_provider_profile(
                                    Default::default(),
                                    Vec::new(),
                                    Default::default(),
                                    None,
                                    STARTUP_COMPONENT_INIT_TIMEOUT,
                                    None,
                                    None,
                                    None,
                                )?;
                                runtime.instantiate(&host).await?;
                                Ok(())
                            })
                        })
                        .join()
                        .map_err(|_| {
                            PluginLoadError::Artifact(ArtifactFailure::InitializationPanicked)
                        })?
                })
                .map_err(AppError::from)?;
                descriptor.clone()
            }
            ProviderDescriptor::ArchiveExtractor(_) => {
                crate::wasmtime_host::archive_component_describe(wasm_bytes)
                    .map_err(PluginLoadError::from)?
            }
            ProviderDescriptor::Subtitle(_) => {
                crate::wasmtime_host::subtitle_component_describe(wasm_bytes)
                    .map_err(PluginLoadError::from)?
            }
            ProviderDescriptor::DownloadClient(_) => {
                crate::wasmtime_host::download_client_component_describe(wasm_bytes)
                    .map_err(PluginLoadError::from)?
            }
            ProviderDescriptor::Notification(_) => {
                crate::wasmtime_host::notification_component_describe(wasm_bytes)
                    .map_err(PluginLoadError::from)?
            }
            ProviderDescriptor::ListProvider(_) => {
                crate::wasmtime_host::list_component_describe(wasm_bytes)
                    .map_err(PluginLoadError::from)?
            }
        };
        if serde_json::to_value(&initialized_descriptor).ok()
            != serde_json::to_value(&descriptor).ok()
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::PluginHostReason::ComponentDescriptorMismatch,
                "Initialized component descriptor differs from embedded metadata",
            ));
        }
        Ok(descriptor)
    }
}

// ── Notification plugin provider ───────────────────────────────────────

pub struct WasmNotificationPluginProvider {
    plugins: HashMap<String, LoadedPlugin>,
    aliases: HashMap<String, String>,
    archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
}

impl WasmNotificationPluginProvider {
    pub fn empty() -> Self {
        Self {
            plugins: HashMap::new(),
            aliases: HashMap::new(),
            archive_provider: None,
        }
    }

    /// Give this provider's plugins the host-owned archive-extraction service.
    pub fn with_archive_extractor_provider(
        mut self,
        archive_provider: Arc<dyn ArchiveExtractorPluginProvider>,
    ) -> Self {
        self.archive_provider = Some(archive_provider);
        self
    }

    pub fn with_external_bytes(self, wasm_bytes: &[u8]) -> Self {
        self.with_external_plugin(ExternalPluginWasm {
            bytes: wasm_bytes,
            first_party: false,
        })
    }

    fn prepare_external_plugin_record(
        plugin: ExternalPluginWasm<'_>,
    ) -> Result<LoadedPluginRecord, String> {
        let (descriptor, wasm_bytes) = load_from_bytes(plugin.bytes)?;
        let load_source = PluginLoadSource::External {
            first_party: plugin.first_party,
        };
        if !validate_descriptor_for_type(&descriptor, Some("notification"), load_source) {
            return Err("notification descriptor rejected".to_string());
        }
        Ok(LoadedPluginRecord::new(
            LoadedPlugin::from_owned(descriptor, wasm_bytes).with_load_source(load_source),
        ))
    }

    fn prepare_runtime_plugin_record(
        plugin: RuntimePluginLoad,
    ) -> Result<LoadedPluginRecord, String> {
        let load_source = PluginLoadSource::External {
            first_party: plugin.first_party,
        };
        if !validate_descriptor_for_type(&plugin.descriptor, Some("notification"), load_source) {
            return Err("notification descriptor rejected".to_string());
        }
        check_held_payload_contract(&plugin.descriptor, &plugin.wasm_bytes)?;
        Ok(LoadedPluginRecord::new(
            LoadedPlugin::from_owned(plugin.descriptor, plugin.wasm_bytes)
                .with_load_source(load_source)
                .with_installation_id(plugin.installation_id)
                .with_settings(plugin.settings),
        ))
    }

    fn with_external_plugin(mut self, plugin: ExternalPluginWasm<'_>) -> Self {
        match Self::prepare_external_plugin_record(plugin) {
            Ok(record) => {
                info!(
                    plugin = record.loaded.descriptor.name.as_str(),
                    version = record.loaded.descriptor.version.as_str(),
                    provider_type = record.primary_key.as_str(),
                    "registered external notification plugin"
                );
                register_loaded_plugin(&mut self.plugins, &mut self.aliases, record);
            }
            Err(error) => {
                warn!(error = %error, "failed to load external notification plugin");
            }
        }
        self
    }

    fn with_runtime_plugin(mut self, plugin: RuntimePluginLoad) -> Self {
        match Self::prepare_runtime_plugin_record(plugin) {
            Ok(record) => {
                register_loaded_plugin(&mut self.plugins, &mut self.aliases, record);
            }
            Err(error) => {
                warn!(error = %error, "failed to load runtime notification plugin");
            }
        }
        self
    }

    pub fn without_provider_type(mut self, provider_type: &str) -> Self {
        let _ = remove_loaded_plugin(&mut self.plugins, &mut self.aliases, provider_type);
        self
    }

    fn upsert_runtime_plugin_record(
        &mut self,
        plugin: RuntimePluginLoad,
    ) -> Result<Vec<String>, String> {
        let record = Self::prepare_runtime_plugin_record(plugin)?;
        insert_loaded_plugin(
            &mut self.plugins,
            &mut self.aliases,
            record,
            ExistingPlugin::Replace,
        )
        .map_err(|error| error.to_string())
    }

    fn remove_provider_type(&mut self, provider_type: &str) -> Vec<String> {
        remove_loaded_plugin(&mut self.plugins, &mut self.aliases, provider_type)
    }

    fn get_loaded(&self, provider_type: &str) -> Option<&LoadedPlugin> {
        resolve_loaded_plugin(&self.plugins, &self.aliases, provider_type)
    }

    fn create_notification_client(
        loaded: &LoadedPlugin,
        config: &NotificationChannelConfig,
        archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
    ) -> Option<Arc<dyn NotificationClient>> {
        let wasm_bytes = match loaded.materialize_wasm() {
            Ok(wasm_bytes) => wasm_bytes,
            Err(error) => {
                warn!(
                    channel = config.name.as_str(),
                    error = %error,
                    "failed to materialize WASM notification plugin bytes"
                );
                return None;
            }
        };

        // Classify from the artifact: the descriptor alone does not say that
        // the file is a component.
        let backing = match PluginRuntimeBacking::for_artifact(&loaded.descriptor, &wasm_bytes) {
            Ok(backing) => backing,
            Err(error) => {
                warn!(
                    channel = config.name.as_str(),
                    provider_type = config.channel_type.as_str(),
                    error = %error,
                    "notification channel has an invalid runtime marker"
                );
                return None;
            }
        };

        if backing != PluginRuntimeBacking::Notification {
            warn!(
                channel = config.name.as_str(),
                provider_type = config.channel_type.as_str(),
                "notification channel selected a runtime that is not valid for this descriptor family"
            );
            return None;
        }

        // ONE construction. The socket and process grants, the allowed hosts,
        // the timeout, the config map and the archive-provider `HostServices`
        // are decided here, once; `socket_host` reaches both the service layer
        // (through the `HostServices`) and the adapter's per-send cleanup, and
        // because it is an `Arc` clone over shared state, both see the same
        // resolved permission set and the same socket handle table.
        let saved = match parse_config_json(&config.config_json) {
            Ok(saved) => Some(saved),
            Err(error) => {
                warn!(
                    channel = config.name.as_str(),
                    error = %error,
                    "failed to parse notification channel config_json"
                );
                None
            }
        };
        // An unreadable config grants no configured host and no command.
        let socket_host = socket_host_for_notification(loaded, saved.as_ref());
        let process_host = process_host_for_notification(loaded, saved.as_ref());
        let mut channel_config = saved
            .map(config_entries)
            .unwrap_or_default()
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>();
        let allowed_hosts =
            allowed_hosts_for_descriptor(&loaded.descriptor, None, channel_config.values());
        let egress_policy = operator_egress_policy_for_descriptor(None, channel_config.values());
        let timeout = crate::notification_adapter::NOTIFICATION_PLUGIN_TIMEOUT;

        loaded.bind_settings(&mut channel_config);
        let host_services = crate::wasmtime_host::host_services::HostServices::for_notification(
            loaded.descriptor.id.clone(),
            channel_config,
            allowed_hosts,
            egress_policy,
            timeout,
            None,
            archive_provider,
            socket_host.clone(),
            process_host,
        );

        Some(Arc::new(WasmNotificationClient::new_component(
            PluginInstanceSpec {
                wasm: wasm_bytes,
                // This family has never been granted filesystem authority.
                preopens: Vec::new(),
                timeout,
                memory_max_bytes: None,
                host_services,
            },
            loaded.descriptor.clone(),
            config.name.clone(),
            Some(socket_host),
        )))
    }
}

impl NotificationPluginProvider for WasmNotificationPluginProvider {
    fn client_for_channel(
        &self,
        config: &NotificationChannelConfig,
    ) -> Option<Arc<dyn NotificationClient>> {
        let provider = config.channel_type.as_str().to_ascii_lowercase();
        let loaded = self.get_loaded(&provider)?;
        Self::create_notification_client(loaded, config, self.archive_provider.clone())
    }

    fn available_provider_types(&self) -> Vec<String> {
        self.plugins.keys().cloned().collect()
    }

    fn builtin_provider_types(&self) -> Vec<String> {
        vec![]
    }

    fn plugin_version_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.version.clone())
    }

    fn plugin_sdk_version_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.sdk_version.clone())
    }

    fn plugin_sdk_constraint_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| plugin_descriptor_sdk_constraint(&loaded.descriptor))
    }

    fn config_fields_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        self.get_loaded(provider_type)
            .map_or_default(|loaded| config_fields_to_domain(loaded.descriptor.config_fields()))
    }

    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String> {
        self.get_loaded(provider_type)
            .map(|loaded| loaded.descriptor.name.clone())
    }

    fn plugin_description_for_provider(&self, provider_type: &str) -> Option<String> {
        crate::builtins::builtin_description_for_provider(provider_type).map(str::to_string)
    }

    fn supported_events_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::NotificationEventType> {
        self.get_loaded(provider_type)
            .map_or_default(notification_supported_events_from_loaded)
    }

    fn supports_test_for_provider(&self, provider_type: &str) -> bool {
        self.get_loaded(provider_type)
            .map_or_default(notification_supports_test_from_loaded)
    }

    fn reload_plugins(
        &self,
        _external_wasm_bytes: &[ExternalPluginWasm<'_>],
        _disabled_builtins: &[String],
    ) -> Result<(), String> {
        Err("use DynamicNotificationPluginProvider for reload".to_string())
    }
}

/// Thread-safe wrapper around `WasmNotificationPluginProvider` that supports runtime reload.
pub struct DynamicNotificationPluginProvider {
    inner: std::sync::RwLock<WasmNotificationPluginProvider>,
    client_cache: NotificationClientCache,
}

impl DynamicNotificationPluginProvider {
    pub fn new(provider: WasmNotificationPluginProvider) -> Self {
        Self {
            inner: std::sync::RwLock::new(provider),
            client_cache: std::sync::Mutex::new(HashMap::new()),
        }
    }

    fn invalidate_provider_keys(&self, provider_keys: &[String]) {
        if provider_keys.is_empty() {
            return;
        }
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.retain(|(provider_type, _, _), _| !provider_keys.contains(provider_type));
        }
    }

    pub fn reload(&self, mut new_provider: WasmNotificationPluginProvider) {
        let mut guard = self
            .inner
            .write()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        new_provider.archive_provider = guard.archive_provider.clone();
        *guard = new_provider;
        if let Ok(mut cache) = self.client_cache.lock() {
            cache.clear();
        }
        info!("notification plugin provider reloaded");
    }
}

impl NotificationPluginProvider for DynamicNotificationPluginProvider {
    fn client_for_channel(
        &self,
        config: &NotificationChannelConfig,
    ) -> Option<Arc<dyn NotificationClient>> {
        let provider_key = config.channel_type.as_str().to_ascii_lowercase();
        let cache_key = (
            provider_key.clone(),
            config.id.clone(),
            config.updated_at.to_rfc3339(),
        );

        if let Ok(cache) = self.client_cache.lock()
            && let Some(client) = cache.get(&cache_key)
        {
            return Some(Arc::clone(client));
        }

        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        let client = guard.client_for_channel(config)?;

        if let Ok(mut cache) = self.client_cache.lock() {
            return Some(insert_notification_client_cache(
                &mut cache,
                cache_key,
                Arc::clone(&client),
            ));
        }

        Some(client)
    }

    fn available_provider_types(&self) -> Vec<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        guard.available_provider_types()
    }

    fn builtin_provider_types(&self) -> Vec<String> {
        vec![]
    }

    fn plugin_version_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        guard.plugin_version_for_provider(provider_type)
    }

    fn plugin_sdk_version_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        guard.plugin_sdk_version_for_provider(provider_type)
    }

    fn plugin_sdk_constraint_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        guard.plugin_sdk_constraint_for_provider(provider_type)
    }

    fn config_fields_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        guard.config_fields_for_provider(provider_type)
    }

    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        guard.plugin_name_for_provider(provider_type)
    }

    fn plugin_description_for_provider(&self, provider_type: &str) -> Option<String> {
        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        guard.plugin_description_for_provider(provider_type)
    }

    fn supported_events_for_provider(
        &self,
        provider_type: &str,
    ) -> Vec<scryer_domain::NotificationEventType> {
        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        guard.supported_events_for_provider(provider_type)
    }

    fn supports_test_for_provider(&self, provider_type: &str) -> bool {
        let guard = self
            .inner
            .read()
            .expect("DynamicNotificationPluginProvider lock poisoned");
        guard.supports_test_for_provider(provider_type)
    }

    fn reload_plugins(
        &self,
        external_wasm_bytes: &[ExternalPluginWasm<'_>],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reload(build_notification_plugin_provider(
            external_wasm_bytes,
            disabled_builtins,
        ));
        Ok(())
    }

    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reload(build_notification_plugin_provider_from_runtime_plugins(
            runtime_plugins,
            disabled_builtins,
        ));
        Ok(())
    }

    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicNotificationPluginProvider lock poisoned");
            guard.upsert_runtime_plugin_record(plugin)?
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }

    fn remove_runtime_plugin(&self, provider_type: &str) -> Result<(), String> {
        let affected = {
            let mut guard = self
                .inner
                .write()
                .expect("DynamicNotificationPluginProvider lock poisoned");
            guard.remove_provider_type(provider_type)
        };
        self.invalidate_provider_keys(&affected);
        Ok(())
    }
}

pub fn build_notification_plugin_provider(
    external_wasm_bytes: &[ExternalPluginWasm<'_>],
    disabled_builtins: &[String],
) -> WasmNotificationPluginProvider {
    let mut provider = WasmNotificationPluginProvider::empty();

    for plugin in external_wasm_bytes {
        provider = provider.with_external_plugin(*plugin);
    }

    for provider_type in disabled_builtins {
        provider = provider.without_provider_type(provider_type);
    }

    provider
}

pub fn build_notification_plugin_provider_from_runtime_plugins(
    runtime_plugins: &[RuntimePluginLoad],
    disabled_builtins: &[String],
) -> WasmNotificationPluginProvider {
    let mut provider = WasmNotificationPluginProvider::empty();

    for plugin in runtime_plugins.iter().cloned() {
        provider = provider.with_runtime_plugin(plugin);
    }

    for provider_type in disabled_builtins {
        provider = provider.without_provider_type(provider_type);
    }

    provider
}

fn notification_supported_events_from_loaded(
    loaded: &LoadedPlugin,
) -> Vec<scryer_domain::NotificationEventType> {
    loaded
        .descriptor
        .notification()
        .map_or_default(|notification| {
            notification
                .capabilities
                .supported_events
                .iter()
                .filter_map(|event| scryer_domain::NotificationEventType::parse(event.as_str()))
                .collect()
        })
}

fn notification_supports_test_from_loaded(loaded: &LoadedPlugin) -> bool {
    loaded
        .descriptor
        .notification()
        .map_or_default(|notification| notification.capabilities.supports_test)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins::{NEWZNAB, TORZNAB};
    use crate::types::{
        ArchiveExtractorCapabilities, ArchiveExtractorDescriptor, ArchivePluginFormat,
        ConfigFieldDef, ConfigFieldType, ConfigFieldValueSource, DownloadClientCapabilities,
        DownloadClientDescriptor, IndexerDescriptor, IndexerSourceKind, NotificationCapabilities,
        NotificationDescriptor, PluginHostBindingId, SubtitleCapabilities, SubtitleDescriptor,
    };
    use std::assert_matches;

    #[test]
    fn a_generator_that_carries_its_models_still_names_its_languages() {
        let carried = SubtitleCapabilities {
            supported_languages: vec!["eng".to_string()],
            ..SubtitleCapabilities::default()
        };
        assert_eq!(image_generator_languages(&carried), ["eng"]);

        let fetched = SubtitleCapabilities {
            supported_languages: vec!["eng".to_string()],
            generator_resources: vec![crate::types::PluginResource {
                id: "model-fra".to_string(),
                url: "https://example.invalid/fra".to_string(),
                blake3: String::new(),
                size_bytes: 1,
                languages: vec!["fra".to_string(), "eng".to_string()],
            }],
            ..SubtitleCapabilities::default()
        };
        assert_eq!(image_generator_languages(&fetched), ["eng", "fra"]);

        // Neither list: the generator takes any language.
        assert!(image_generator_languages(&SubtitleCapabilities::default()).is_empty());
    }

    fn builtin_descriptor(builtin: crate::builtins::BuiltinIndexer) -> PluginDescriptor {
        serde_json::from_str(builtin.descriptor_json()).expect("built-in descriptor")
    }

    #[test]
    fn builtins_run_natively() {
        for (asset, provider) in [
            (NEWZNAB, scryer_nab::providers::NabProvider::Newznab),
            (TORZNAB, scryer_nab::providers::NabProvider::Torznab),
        ] {
            let loaded = LoadedPlugin::from_builtin(builtin_descriptor(asset), asset);
            assert_eq!(loaded.native_indexer(), Some(provider));
        }
    }

    #[test]
    fn overrides_run_as_components() {
        // Installed bytes under the built-in's own name and release.
        let wasm = b"synthetic-component".to_vec();
        let installed = LoadedPlugin::from_owned(builtin_descriptor(NEWZNAB), wasm.clone())
            .with_load_source(PluginLoadSource::External { first_party: true });
        assert_eq!(installed.native_indexer(), None);
        assert_eq!(*installed.materialize_wasm().unwrap(), wasm);
        // Owned bytes keep the component path whatever their load source.
        let owned_builtin = LoadedPlugin::from_owned(builtin_descriptor(NEWZNAB), wasm)
            .with_load_source(PluginLoadSource::Builtin);
        assert_eq!(owned_builtin.native_indexer(), None);
        // A built-in carried as an external plugin.
        let external = LoadedPlugin::from_builtin(builtin_descriptor(NEWZNAB), NEWZNAB)
            .with_load_source(PluginLoadSource::External { first_party: true });
        assert_eq!(external.native_indexer(), None);
    }

    struct DummyIndexerClient;

    #[async_trait::async_trait]
    impl IndexerClient for DummyIndexerClient {
        async fn search(
            &self,
            _query: String,
            _ids: std::collections::HashMap<String, String>,
            _category: Option<String>,
            _facet: Option<String>,
            _id_search_facet: Option<String>,
            _newznab_categories: Option<Vec<String>>,
            _indexer_routing: Option<scryer_application::IndexerRoutingPlan>,
            _mode: scryer_application::SearchMode,
            _operation: scryer_application::IndexerErrorOperation,
            _season: Option<u32>,
            _episode: Option<u32>,
            _absolute_episode: Option<u32>,
            _year: Option<i32>,
            _tagged_aliases: Vec<scryer_domain::TaggedAlias>,
            _learning_context: Option<scryer_application::IndexerSearchLearningContext>,
            _cancel_token: tokio_util::sync::CancellationToken,
        ) -> scryer_application::AppResult<scryer_application::IndexerSearchResponse> {
            unreachable!("dummy indexer client should not be called")
        }
    }

    fn indexer_cache_key(
        provider_type: &str,
        config_id: &str,
        revision: &str,
    ) -> IndexerClientCacheKey {
        (
            provider_type.to_string(),
            config_id.to_string(),
            revision.to_string(),
            String::new(),
            String::new(),
        )
    }

    fn download_cache_key(
        provider_type: &str,
        config_id: &str,
        revision: &str,
    ) -> DownloadClientCacheKey {
        (
            provider_type.to_string(),
            config_id.to_string(),
            revision.to_string(),
            String::new(),
            String::new(),
        )
    }

    struct DummyDownloadClient;

    #[async_trait::async_trait]
    impl DownloadClient for DummyDownloadClient {
        async fn submit_download(
            &self,
            _request: &scryer_application::DownloadClientAddRequest,
        ) -> scryer_application::AppResult<scryer_application::DownloadGrabResult> {
            unreachable!("dummy download client should not be called")
        }
    }

    struct DummyNotificationClient;

    #[async_trait::async_trait]
    impl NotificationClient for DummyNotificationClient {
        async fn send_notification(
            &self,
            _payload: &scryer_application::NotificationPayload,
        ) -> scryer_application::AppResult<()> {
            unreachable!("dummy notification client should not be called")
        }
    }

    struct DummySubtitleProviderClient;

    #[async_trait::async_trait]
    impl SubtitleProviderClient for DummySubtitleProviderClient {
        async fn search(
            &self,
            _query: &scryer_application::subtitles::SubtitleQuery,
        ) -> scryer_application::AppResult<Vec<scryer_application::subtitles::SubtitleMatch>>
        {
            unreachable!("dummy subtitle provider client should not be called")
        }

        async fn download(
            &self,
            _provider_file_id: &str,
        ) -> scryer_application::AppResult<scryer_application::subtitles::SubtitleFile> {
            unreachable!("dummy subtitle provider client should not be called")
        }

        async fn validate_connection(
            &self,
        ) -> scryer_application::AppResult<scryer_application::SubtitleProviderValidationResult>
        {
            unreachable!("dummy subtitle provider client should not be called")
        }

        fn name(&self) -> &str {
            "dummy-subtitle-provider"
        }
    }

    fn indexer_config_fields() -> Vec<ConfigFieldDef> {
        vec![ConfigFieldDef {
            key: "base_url".to_string(),
            label: "Base URL".to_string(),
            field_type: ConfigFieldType::String,
            required: true,
            default_value: None,
            value_source: ConfigFieldValueSource::User,
            role: Some(ConfigFieldRole::ConnectionUrl),
            host_binding: None,
            options: vec![],
            help_text: None,
            ..Default::default()
        }]
    }

    fn descriptor(plugin_type: &str) -> PluginDescriptor {
        let provider = match plugin_type {
            "indexer" => ProviderDescriptor::Indexer(IndexerDescriptor {
                provider_type: "test".to_string(),
                provider_aliases: vec![],
                provider_profiles: vec![],
                source_kind: IndexerSourceKind::Generic,
                capabilities: Default::default(),
                scoring_policies: vec![],
                config_fields: indexer_config_fields(),
                allowed_hosts: vec![],
                rate_limit_seconds: None,
                search_semantics_version: Some(1),
                strategy_plan: None,
            }),
            "usenet_indexer" => ProviderDescriptor::Indexer(IndexerDescriptor {
                provider_type: "test".to_string(),
                provider_aliases: vec![],
                provider_profiles: vec![],
                source_kind: IndexerSourceKind::Usenet,
                capabilities: Default::default(),
                scoring_policies: vec![],
                config_fields: indexer_config_fields(),
                allowed_hosts: vec![],
                rate_limit_seconds: None,
                search_semantics_version: Some(1),
                strategy_plan: None,
            }),
            "torrent_indexer" => ProviderDescriptor::Indexer(IndexerDescriptor {
                provider_type: "test".to_string(),
                provider_aliases: vec![],
                provider_profiles: vec![],
                source_kind: IndexerSourceKind::Torrent,
                capabilities: Default::default(),
                scoring_policies: vec![],
                config_fields: indexer_config_fields(),
                allowed_hosts: vec![],
                rate_limit_seconds: None,
                search_semantics_version: Some(1),
                strategy_plan: None,
            }),
            "notification" => ProviderDescriptor::Notification(NotificationDescriptor {
                provider_type: "test".to_string(),
                provider_aliases: vec![],
                config_fields: vec![],
                default_base_url: None,
                allowed_hosts: vec![],
                capabilities: NotificationCapabilities::default(),
            }),
            "download_client" => ProviderDescriptor::DownloadClient(DownloadClientDescriptor {
                provider_type: "test".to_string(),
                provider_aliases: vec![],
                config_fields: vec![],
                default_base_url: None,
                allowed_hosts: vec![],
                accepted_inputs: vec![],
                isolation_modes: vec![],
                capabilities: DownloadClientCapabilities::default(),
            }),
            "subtitle_provider" => ProviderDescriptor::Subtitle(SubtitleDescriptor {
                provider_type: "test".to_string(),
                provider_aliases: vec![],
                config_fields: vec![],
                default_base_url: None,
                allowed_hosts: vec![],
                capabilities: SubtitleCapabilities::default(),
            }),
            "archive_extractor" => {
                ProviderDescriptor::ArchiveExtractor(ArchiveExtractorDescriptor {
                    provider_type: "test".to_string(),
                    provider_aliases: vec![],
                    config_fields: vec![],
                    default_base_url: None,
                    allowed_hosts: vec![],
                    capabilities: ArchiveExtractorCapabilities {
                        host_held_payload: false,
                        enforced_limits: false,
                        formats: vec![
                            ArchivePluginFormat::Rar,
                            ArchivePluginFormat::SevenZip,
                            ArchivePluginFormat::Zip,
                        ],
                    },
                })
            }
            other => panic!("unsupported test plugin type: {other}"),
        };

        PluginDescriptor {
            settings: Vec::new(),
            id: "test".to_string(),
            name: "Test".to_string(),
            version: "0.1.0".to_string(),
            sdk_version: SDK_VERSION.to_string(),
            sdk_constraint: scryer_plugin_sdk::current_sdk_constraint(),
            socket_permissions: vec![],
            provider,
        }
    }

    fn set_provider_type(descriptor: &mut PluginDescriptor, provider_type: &str) {
        match &mut descriptor.provider {
            ProviderDescriptor::Indexer(provider) => {
                provider.provider_type = provider_type.to_string()
            }
            ProviderDescriptor::Notification(provider) => {
                provider.provider_type = provider_type.to_string()
            }
            ProviderDescriptor::DownloadClient(provider) => {
                provider.provider_type = provider_type.to_string()
            }
            ProviderDescriptor::Subtitle(provider) => {
                provider.provider_type = provider_type.to_string()
            }
            ProviderDescriptor::ArchiveExtractor(provider) => {
                provider.provider_type = provider_type.to_string()
            }
            ProviderDescriptor::ListProvider(provider) => {
                provider.provider_type = provider_type.to_string()
            }
        }
    }

    fn set_provider_aliases(descriptor: &mut PluginDescriptor, aliases: Vec<String>) {
        match &mut descriptor.provider {
            ProviderDescriptor::Indexer(provider) => provider.provider_aliases = aliases,
            ProviderDescriptor::Notification(provider) => provider.provider_aliases = aliases,
            ProviderDescriptor::DownloadClient(provider) => provider.provider_aliases = aliases,
            ProviderDescriptor::Subtitle(provider) => provider.provider_aliases = aliases,
            ProviderDescriptor::ArchiveExtractor(provider) => provider.provider_aliases = aliases,
            ProviderDescriptor::ListProvider(provider) => provider.provider_aliases = aliases,
        }
    }

    fn set_allowed_hosts(descriptor: &mut PluginDescriptor, allowed_hosts: Vec<String>) {
        match &mut descriptor.provider {
            ProviderDescriptor::Indexer(provider) => provider.allowed_hosts = allowed_hosts,
            ProviderDescriptor::Notification(provider) => provider.allowed_hosts = allowed_hosts,
            ProviderDescriptor::DownloadClient(provider) => provider.allowed_hosts = allowed_hosts,
            ProviderDescriptor::Subtitle(provider) => provider.allowed_hosts = allowed_hosts,
            ProviderDescriptor::ArchiveExtractor(provider) => {
                provider.allowed_hosts = allowed_hosts
            }
            ProviderDescriptor::ListProvider(provider) => provider.allowed_hosts = allowed_hosts,
        }
    }

    /// `wasm` with `descriptor` in the custom section plugins embed it in.
    fn with_embedded_descriptor(mut wasm: Vec<u8>, descriptor: &PluginDescriptor) -> Vec<u8> {
        fn encode_u32_leb(mut value: u32, output: &mut Vec<u8>) {
            loop {
                let mut byte = (value & 0x7f) as u8;
                value >>= 7;
                if value != 0 {
                    byte |= 0x80;
                }
                output.push(byte);
                if value == 0 {
                    break;
                }
            }
        }

        let descriptor_json = serde_json::to_vec(descriptor).unwrap();
        let section_name = crate::embedded_descriptor::PLUGIN_DESCRIPTOR_CUSTOM_SECTION_V1;
        let mut section = Vec::new();
        encode_u32_leb(section_name.len() as u32, &mut section);
        section.extend_from_slice(section_name.as_bytes());
        section.extend_from_slice(&descriptor_json);
        wasm.push(0);
        encode_u32_leb(section.len() as u32, &mut wasm);
        wasm.extend_from_slice(&section);
        wasm
    }

    fn declare_host_held_payload(descriptor: &mut PluginDescriptor) {
        match &mut descriptor.provider {
            ProviderDescriptor::Indexer(provider) => provider.capabilities.host_held_payload = true,
            ProviderDescriptor::DownloadClient(provider) => {
                provider.capabilities.host_held_payload = true
            }
            ProviderDescriptor::Subtitle(provider) => {
                provider.capabilities.host_held_payload = true
            }
            ProviderDescriptor::Notification(provider) => {
                provider.capabilities.host_held_payload = true
            }
            ProviderDescriptor::ArchiveExtractor(provider) => {
                provider.capabilities.host_held_payload = true
            }
            ProviderDescriptor::ListProvider(provider) => {
                provider.capabilities.host_held_payload = true
            }
        }
    }

    /// The refusal names the mismatch, whatever else the component lacks, and
    /// comes from every way in: the bytes of an install, and a stored plugin.
    #[test]
    fn a_held_payload_declaration_without_its_import_is_refused_and_the_reverse() {
        let plain = wat::parse_str("(component)").unwrap();
        for (family, import) in [
            ("torrent_indexer", "scryer:payload/held@1.0.0"),
            ("subtitle_provider", "scryer:payload/archive@1.0.0"),
            ("download_client", "scryer:download-client/payload@1.1.0"),
            ("notification", "scryer:payload/held@1.0.0"),
            ("archive_extractor", "scryer:payload/held@1.0.0"),
        ] {
            let importing =
                wat::parse_str(format!(r#"(component (import "{import}" (instance)))"#)).unwrap();
            let undeclared = descriptor(family);
            let mut declared = descriptor(family);
            declare_host_held_payload(&mut declared);
            for (descriptor, component, reason) in [
                (&declared, &plain, "PLUGIN_HELD_PAYLOAD_NOT_IMPORTED"),
                (&undeclared, &importing, "PLUGIN_HELD_PAYLOAD_NOT_DECLARED"),
            ] {
                let wasm = with_embedded_descriptor(component.clone(), descriptor);
                let error = WasmPluginDescriptorLoader
                    .load_descriptor_from_wasm_bytes(&wasm)
                    .expect_err("the plugin is refused");
                assert_eq!(error.validation_reason(), Some(reason), "{family}: {error}");
            }
        }

        let mut stored = runtime_plugin_load("download_client", "fixture", &[]);
        stored.wasm_bytes = plain;
        declare_host_held_payload(&mut stored.descriptor);
        stored.descriptor.sdk_constraint = ">=3.24.0, <4.0.0".to_string();
        assert_eq!(
            WasmDownloadClientPluginProvider::prepare_runtime_plugin_record(stored)
                .err()
                .as_deref(),
            Some(HeldPayloadRefusal::DeclaredNotImported.to_string().as_str())
        );
    }

    /// The embedded descriptor short-circuits guest describe execution: the
    /// fixture component self-describes as something else through its own
    /// `describe` export, so the loaded descriptor can only have come from the
    /// custom section.
    #[test]
    fn embedded_descriptor_avoids_guest_descriptor_execution() {
        let embedded = descriptor("subtitle_provider");
        let wasm = with_embedded_descriptor(
            crate::wasmtime_host::subtitle_component_host::tests::fixture_component(),
            &embedded,
        );

        let (loaded_descriptor, loaded_wasm) = load_from_bytes(&wasm).unwrap();

        assert_eq!(
            serde_json::to_value(loaded_descriptor).unwrap(),
            serde_json::to_value(embedded).unwrap()
        );
        assert_eq!(loaded_wasm, wasm);
        let error = WasmPluginDescriptorLoader
            .validate_startup_component(&wasm)
            .expect_err("startup repair must compare the initialized descriptor too");
        assert!(
            error.to_string().contains("differs from embedded metadata"),
            "{error}"
        );
    }

    /// The loader refuses a file that is not a component, and the refusal
    /// reaches the application with its reason.
    #[test]
    fn a_file_that_is_not_a_component_is_refused() {
        let core_module = wat::parse_str(r#"(module (memory (export "memory") 1))"#).unwrap();

        for bytes in [core_module.as_slice(), b"not WebAssembly", b""] {
            let error = load_from_bytes(bytes).expect_err("only a component loads");
            assert_matches!(error, PluginLoadError::NotAComponent);
            assert_eq!(
                AppError::from(error).validation_reason(),
                Some(crate::error_reasons::PluginHostReason::ArtifactNotComponent.code())
            );
        }
    }

    /// A component that needs a WASI version this host does not serve is
    /// refused for that, whether or not it carries a descriptor.
    #[test]
    fn a_component_of_another_wasi_version_is_refused() {
        for interface in ["wasi:cli/environment@0.4.0", "wasi:cli/environment"] {
            let bare = wat::parse_str(format!(r#"(component (import "{interface}" (instance)))"#))
                .unwrap();
            let described = with_embedded_descriptor(bare.clone(), &descriptor("indexer"));
            for bytes in [bare, described] {
                let error = load_from_bytes(&bytes).expect_err("no host serves this version");
                assert_matches!(error, PluginLoadError::UnsupportedWasi(_));
                assert_eq!(
                    AppError::from(error).validation_reason(),
                    Some(crate::error_reasons::PluginHostReason::WasiVersionUnsupported.code())
                );
            }
        }
    }

    fn runtime_plugin_load(
        plugin_type: &str,
        provider_type: &str,
        aliases: &[&str],
    ) -> RuntimePluginLoad {
        let mut descriptor = descriptor(plugin_type);
        descriptor.id = provider_type.to_string();
        descriptor.name = format!("{provider_type} plugin");
        descriptor.sdk_version = SDK_VERSION.to_string();
        descriptor.sdk_constraint = scryer_plugin_sdk::current_sdk_constraint();
        set_provider_type(&mut descriptor, provider_type);
        set_provider_aliases(
            &mut descriptor,
            aliases.iter().map(|alias| (*alias).to_string()).collect(),
        );

        RuntimePluginLoad {
            installation_id: Some(provider_type.to_string()),
            descriptor,
            wasm_bytes: provider_type.as_bytes().to_vec(),
            first_party: true,
            settings: Default::default(),
        }
    }

    #[test]
    fn builtin_settings_bind_before_publication_and_preserve_provenance() {
        let mut descriptor = parse_builtin_descriptor(NEWZNAB).unwrap();
        descriptor.settings = serde_json::from_value(serde_json::json!([
            {"key":"passwords", "label":"Passwords", "field_type":"multiline", "sensitive":true, "default_value":"synthetic-default"}
        ])).unwrap();
        let loaded = LoadedPlugin::from_builtin(descriptor, NEWZNAB);
        assert_eq!(loaded.settings["passwords"], "synthetic-default");
        let mut plugins = HashMap::from([("newznab".into(), loaded)]);
        apply_builtin_settings(
            &mut plugins,
            &std::collections::BTreeMap::from([(
                "newznab".into(),
                std::collections::BTreeMap::from([
                    ("passwords".into(), "synthetic-saved".into()),
                    ("undeclared".into(), "ignored".into()),
                ]),
            )]),
        )
        .unwrap();
        let loaded = &plugins["newznab"];
        assert!(loaded.stores_builtin_asset());
        assert_matches!(loaded.load_source, PluginLoadSource::Builtin);
        assert_eq!(loaded.settings.len(), 1);
        assert_eq!(loaded.settings["passwords"], "synthetic-saved");
        let snapshot = loaded.settings.clone();
        apply_builtin_settings(
            &mut plugins,
            &std::collections::BTreeMap::from([("newznab".into(), Default::default())]),
        )
        .unwrap();
        assert_eq!(
            plugins["newznab"].settings["passwords"],
            "synthetic-default"
        );
        assert_eq!(snapshot["passwords"], "synthetic-saved");
    }

    #[test]
    fn builtin_settings_for_an_unshipped_or_replaced_target_are_skipped() {
        let descriptor = parse_builtin_descriptor(NEWZNAB).unwrap();
        let mut plugins = HashMap::from([
            (
                "newznab".to_string(),
                LoadedPlugin::from_builtin(descriptor, NEWZNAB),
            ),
            (
                "synthetic-external".to_string(),
                LoadedPlugin::from_owned(
                    runtime_plugin_load("indexer", "synthetic-external", &[]).descriptor,
                    b"synthetic-wasm".to_vec(),
                ),
            ),
        ]);
        let before = plugins["synthetic-external"].settings.clone();
        apply_builtin_settings(
            &mut plugins,
            &std::collections::BTreeMap::from([
                ("synthetic-removed".to_string(), Default::default()),
                (
                    "synthetic-external".to_string(),
                    std::collections::BTreeMap::from([("ignored".to_string(), "x".to_string())]),
                ),
                ("newznab".to_string(), Default::default()),
            ]),
        )
        .expect("an unshipped or replaced target never fails the reload");
        assert_eq!(plugins.len(), 2, "nothing is added or removed");
        assert_eq!(
            plugins["synthetic-external"].settings, before,
            "the external plugin keeps its own settings"
        );
        assert_matches!(plugins["newznab"].load_source, PluginLoadSource::Builtin);
    }

    #[test]
    fn builtin_settings_restore_replaces_external_override_and_aliases() {
        let provider = DynamicPluginProvider::new(WasmIndexerPluginProvider::empty());
        provider
            .upsert_runtime_plugin(runtime_plugin_load("indexer", "newznab", &["old-alias"]))
            .unwrap();
        provider
            .restore_builtin_plugin_with_settings("newznab", Default::default())
            .unwrap();
        let guard = provider.inner.read().unwrap();
        let loaded = guard.get_loaded("newznab").unwrap();
        assert_matches!(loaded.load_source, PluginLoadSource::Builtin);
        assert!(loaded.stores_builtin_asset());
        assert!(guard.get_loaded("old-alias").is_none());
        assert_eq!(
            loaded.descriptor.id,
            parse_builtin_descriptor(NEWZNAB).unwrap().id
        );
    }

    fn loaded_record(
        id: &str,
        plugin_type: &str,
        provider_type: &str,
        aliases: &[&str],
    ) -> LoadedPluginRecord {
        let mut plugin = runtime_plugin_load(plugin_type, provider_type, aliases);
        plugin.descriptor.id = id.to_string();
        LoadedPluginRecord::new(LoadedPlugin::from_owned(
            plugin.descriptor,
            plugin.wasm_bytes,
        ))
    }

    #[test]
    fn a_registered_name_and_alias_stay_with_their_plugin() {
        for plugin_type in [
            "indexer",
            "download_client",
            "subtitle_provider",
            "notification",
        ] {
            let mut plugins = HashMap::new();
            let mut aliases = HashMap::new();
            insert_loaded_plugin(
                &mut plugins,
                &mut aliases,
                loaded_record("owner", plugin_type, "synthetic-name", &["synthetic-alias"]),
                ExistingPlugin::Replace,
            )
            .unwrap();

            assert!(
                insert_loaded_plugin(
                    &mut plugins,
                    &mut aliases,
                    loaded_record("other", plugin_type, "synthetic-name", &[]),
                    ExistingPlugin::Replace,
                )
                .is_err()
            );
            insert_loaded_plugin(
                &mut plugins,
                &mut aliases,
                loaded_record(
                    "other",
                    plugin_type,
                    "synthetic-second",
                    &["synthetic-name", "synthetic-alias", "synthetic-own"],
                ),
                ExistingPlugin::Replace,
            )
            .unwrap();
            let found = |name: &str| {
                resolve_loaded_plugin(&plugins, &aliases, name)
                    .map(|loaded| loaded.descriptor.id.as_str())
            };
            assert_eq!(found("synthetic-name"), Some("owner"));
            assert_eq!(found("synthetic-alias"), Some("owner"));
            assert_eq!(found("synthetic-own"), Some("other"));

            // The same plugin still updates in place.
            insert_loaded_plugin(
                &mut plugins,
                &mut aliases,
                loaded_record("owner", plugin_type, "synthetic-name", &["synthetic-alias"]),
                ExistingPlugin::Replace,
            )
            .unwrap();
            assert!(remove_loaded_plugin(&mut plugins, &mut aliases, "synthetic-own").is_empty());
            assert_eq!(
                plugins.len(),
                2,
                "an alias never removes the plugin behind it"
            );
        }
    }

    #[test]
    fn plugin_settings_binding_preserves_provider_authority_and_snapshot() {
        let settings =
            std::collections::BTreeMap::from([("passwords".into(), "synthetic secret".into())]);
        let mut config = std::collections::BTreeMap::from([
            ("base_url".into(), "https://provider.invalid".into()),
            ("api_key".into(), "synthetic provider key".into()),
            ("plugin.settings.passwords".into(), "forged".into()),
            ("plugin.settings.undeclared".into(), "forged".into()),
        ]);
        bind_plugin_settings(&mut config, &settings);
        assert_eq!(
            config.get("base_url").map(String::as_str),
            Some("https://provider.invalid")
        );
        assert_eq!(
            config.get("api_key").map(String::as_str),
            Some("synthetic provider key")
        );
        assert_eq!(
            config.get("plugin.settings.passwords").map(String::as_str),
            Some("synthetic secret")
        );
        assert!(!config.contains_key("plugin.settings.undeclared"));
        let snapshot = config.clone();
        bind_plugin_settings(&mut config, &Default::default());
        assert!(!config.contains_key("plugin.settings.passwords"));
        assert!(snapshot.contains_key("plugin.settings.passwords"));
    }

    #[test]
    fn notification_process_host_gated_to_first_party() {
        let mut descriptor = descriptor("notification");
        if let ProviderDescriptor::Notification(provider) = &mut descriptor.provider {
            provider.capabilities.requires_host_process = true;
        }
        let config = saved_config(r#"{"path":"/usr/bin/env"}"#);

        let first_party = LoadedPlugin::from_owned(descriptor.clone(), Vec::new())
            .with_load_source(PluginLoadSource::External { first_party: true });
        let builtin = LoadedPlugin::from_owned(descriptor.clone(), Vec::new())
            .with_load_source(PluginLoadSource::Builtin);
        let untrusted = LoadedPlugin::from_owned(descriptor, Vec::new())
            .with_load_source(PluginLoadSource::External { first_party: false });

        // First-party and builtin notifiers keep a working, non-empty allowlist.
        assert!(
            process_host_for_notification(&first_party, Some(&config)).allowed_command_count() > 0
        );
        assert!(process_host_for_notification(&builtin, Some(&config)).allowed_command_count() > 0);
        // Operator-supplied (Unverified) notifiers get a disabled host even though
        // the descriptor self-declares `requires_host_process`.
        assert_eq!(
            process_host_for_notification(&untrusted, Some(&config)).allowed_command_count(),
            0
        );
    }

    #[test]
    fn builtin_descriptors_match_current_sdk_line() {
        for builtin in [NEWZNAB, TORZNAB] {
            validate_plugin_descriptor_sdk_contract(&builtin_descriptor(builtin), SDK_VERSION)
                .expect("built-in should match current SDK line");
        }
    }

    #[test]
    fn builtin_records_run_natively_and_have_no_component() {
        for builtin in [NEWZNAB, TORZNAB] {
            let record = WasmIndexerPluginProvider::prepare_builtin_asset_record(builtin)
                .expect("builtin loads");
            assert!(record.loaded.stores_builtin_asset());
            assert_eq!(record.loaded.native_indexer(), Some(builtin.engine));
            assert!(record.loaded.materialize_wasm().is_err());
        }
    }

    #[test]
    fn external_component_overrides_builtin_of_the_same_provider() {
        let provider = WasmIndexerPluginProvider::empty()
            .with_runtime_plugin(runtime_plugin_load("indexer", "newznab", &[]))
            .with_builtin_asset(NEWZNAB);
        let types = provider.available_provider_types();
        assert_eq!(types.iter().filter(|t| *t == "newznab").count(), 1);
        let loaded = provider.get_loaded("newznab").unwrap();
        assert_matches!(loaded.load_source, PluginLoadSource::External { .. });
        assert_eq!(loaded.native_indexer(), None);
    }

    #[test]
    fn preparing_a_builtin_reads_its_tracked_descriptor() {
        let provider = WasmIndexerPluginProvider::empty();
        for provider_type in ["newznab", "torznab", "Newznab"] {
            provider
                .prepare_builtin_provider_type(provider_type)
                .expect("built-in prepares");
        }
        assert!(provider.prepare_builtin_provider_type("nzbgeek").is_err());
    }

    #[test]
    fn builtin_providers_expose_embedded_plugins() {
        let indexers = build_indexer_plugin_provider(&[], &[]);
        for provider_type in ["newznab", "torznab"] {
            assert!(
                indexers.plugin_name_for_provider(provider_type).is_some(),
                "expected builtin indexer provider '{provider_type}' to be available"
            );
        }
        assert!(
            build_subtitle_plugin_provider(&[], &[])
                .builtin_provider_types()
                .is_empty()
        );
    }

    #[test]
    fn endpoint_resolution_requires_host_provenance_and_cardigann_identity() {
        let mut descriptor = descriptor("indexer");
        descriptor.id = "cardigann-engine".into();
        let ProviderDescriptor::Indexer(indexer) = &mut descriptor.provider else {
            panic!("indexer fixture")
        };
        indexer.provider_type = "cardigann".into();
        indexer.capabilities.resolve_network_endpoints = true;
        for first_party in [false, true] {
            let record =
                WasmIndexerPluginProvider::prepare_runtime_plugin_record(RuntimePluginLoad {
                    installation_id: Some("endpoint-fixture".into()),
                    descriptor: descriptor.clone(),
                    wasm_bytes: vec![],
                    first_party,
                    settings: Default::default(),
                })
                .unwrap();
            assert_eq!(
                record.loaded.load_source,
                PluginLoadSource::External { first_party }
            );
            assert_eq!(
                record
                    .loaded
                    .load_source
                    .can_resolve_indexer_endpoints(&record.loaded.descriptor),
                first_party
            );
        }
        assert!(
            !PluginLoadSource::External { first_party: false }
                .can_resolve_indexer_endpoints(&descriptor)
        );
        for source in [
            PluginLoadSource::Builtin,
            PluginLoadSource::External { first_party: true },
        ] {
            assert!(source.can_resolve_indexer_endpoints(&descriptor));
            let mut wrong_id = descriptor.clone();
            wrong_id.id = "other-indexer".into();
            assert!(!source.can_resolve_indexer_endpoints(&wrong_id));
            let mut wrong_provider = descriptor.clone();
            let ProviderDescriptor::Indexer(indexer) = &mut wrong_provider.provider else {
                unreachable!()
            };
            indexer.provider_type = "other-provider".into();
            assert!(!source.can_resolve_indexer_endpoints(&wrong_provider));
        }
    }

    #[test]
    fn indexer_family_types_are_accepted() {
        assert!(validate_indexer_descriptor(
            &descriptor("indexer"),
            PluginLoadSource::External { first_party: false }
        ));
        assert!(validate_indexer_descriptor(
            &descriptor("usenet_indexer"),
            PluginLoadSource::External { first_party: false }
        ));
        assert!(validate_indexer_descriptor(
            &descriptor("torrent_indexer"),
            PluginLoadSource::External { first_party: false }
        ));
    }

    #[test]
    fn an_unloaded_indexer_is_assumed_to_answer_text_queries_for_every_facet() {
        let capabilities =
            WasmIndexerPluginProvider::empty().capabilities_for_provider("not-loaded");
        assert_eq!(
            capabilities.supported_query_facets,
            ["movie", "series", "anime"]
        );
    }

    #[test]
    fn indexer_query_facets_must_be_known_search_facets() {
        let mut descriptor = descriptor("indexer");
        if let ProviderDescriptor::Indexer(indexer) = &mut descriptor.provider {
            indexer.capabilities.supported_query_facets =
                vec!["movie".to_string(), "music".to_string()];
        } else {
            unreachable!("test descriptor should be an indexer");
        }

        assert!(!validate_indexer_descriptor(
            &descriptor,
            PluginLoadSource::External { first_party: false }
        ));
    }

    #[test]
    fn non_indexer_types_are_rejected_for_indexer_provider() {
        assert!(!validate_indexer_descriptor(
            &descriptor("notification"),
            PluginLoadSource::External { first_party: false }
        ));
        assert!(!validate_indexer_descriptor(
            &descriptor("download_client"),
            PluginLoadSource::External { first_party: false }
        ));
    }

    #[test]
    fn provider_type_collision_is_allowed_across_plugin_families() {
        let mut indexer = descriptor("indexer");
        set_provider_type(&mut indexer, "example_provider");

        let mut subtitle = descriptor("subtitle_provider");
        set_provider_type(&mut subtitle, "example_provider");

        assert!(validate_indexer_descriptor(
            &indexer,
            PluginLoadSource::External { first_party: false }
        ));
        assert!(validate_descriptor_for_type(
            &subtitle,
            Some("subtitle_provider"),
            PluginLoadSource::External { first_party: false }
        ));
    }

    #[test]
    fn indexers_without_connection_fields_are_accepted() {
        let mut descriptor = descriptor("usenet_indexer");

        let ProviderDescriptor::Indexer(indexer) = &mut descriptor.provider else {
            panic!("expected indexer descriptor");
        };
        indexer.config_fields.clear();

        assert!(validate_indexer_descriptor(
            &descriptor,
            PluginLoadSource::External { first_party: false }
        ));
    }

    #[test]
    fn indexers_with_multiple_connection_fields_are_rejected() {
        let mut descriptor = descriptor("usenet_indexer");

        let ProviderDescriptor::Indexer(indexer) = &mut descriptor.provider else {
            panic!("expected indexer descriptor");
        };
        indexer.config_fields.push(ConfigFieldDef {
            key: "alternate_url".to_string(),
            label: "Alternate URL".to_string(),
            field_type: ConfigFieldType::String,
            required: false,
            default_value: None,
            value_source: ConfigFieldValueSource::User,
            role: Some(ConfigFieldRole::ConnectionUrl),
            host_binding: None,
            options: vec![],
            help_text: None,
            ..Default::default()
        });

        assert!(!validate_indexer_descriptor(
            &descriptor,
            PluginLoadSource::External { first_party: false }
        ));
    }

    fn indexer_config_field(key: &str, role: Option<ConfigFieldRole>) -> ConfigFieldDef {
        ConfigFieldDef {
            key: key.to_string(),
            label: key.to_string(),
            field_type: ConfigFieldType::String,
            required: true,
            default_value: None,
            value_source: ConfigFieldValueSource::User,
            role,
            host_binding: None,
            options: vec![],
            help_text: None,
            ..Default::default()
        }
    }

    /// An indexer may own its endpoint internally and expose no
    /// `connection_url` field at all ("config-free" to the user); a URL-typed
    /// field without the role is not a contract violation.
    #[test]
    fn indexer_without_connection_url_role_is_accepted_as_url_less() {
        let mut descriptor = descriptor("torrent_indexer");

        let ProviderDescriptor::Indexer(indexer) = &mut descriptor.provider else {
            panic!("expected indexer descriptor");
        };
        indexer.config_fields = vec![indexer_config_field("feed_url", None)];

        assert!(validate_indexer_descriptor(
            &descriptor,
            PluginLoadSource::External { first_party: false }
        ));
    }

    /// Exactly one connection URL may drive host-side routing; two is ambiguous.
    #[test]
    fn indexer_with_multiple_connection_url_roles_is_rejected() {
        let mut descriptor = descriptor("torrent_indexer");

        let ProviderDescriptor::Indexer(indexer) = &mut descriptor.provider else {
            panic!("expected indexer descriptor");
        };
        indexer.config_fields = vec![
            indexer_config_field("base_url", Some(ConfigFieldRole::ConnectionUrl)),
            indexer_config_field("mirror_url", Some(ConfigFieldRole::ConnectionUrl)),
        ];

        assert!(!validate_indexer_descriptor(
            &descriptor,
            PluginLoadSource::External { first_party: false }
        ));
    }

    /// One answer field takes the sign-in challenge; two, or one that is not
    /// a text field, leaves the host nowhere sensible to show it.
    #[test]
    fn indexer_login_challenge_answer_role_is_one_text_field() {
        let with_fields = |fields: Vec<ConfigFieldDef>| {
            let mut descriptor = descriptor("torrent_indexer");
            let ProviderDescriptor::Indexer(indexer) = &mut descriptor.provider else {
                panic!("expected indexer descriptor");
            };
            indexer.config_fields = fields;
            validate_indexer_descriptor(
                &descriptor,
                PluginLoadSource::External { first_party: false },
            )
        };
        assert!(with_fields(vec![
            indexer_config_field("base_url", Some(ConfigFieldRole::ConnectionUrl)),
            indexer_config_field("answer", Some(ConfigFieldRole::LoginChallengeAnswer)),
        ]));
        assert!(!with_fields(vec![
            indexer_config_field("answer", Some(ConfigFieldRole::LoginChallengeAnswer)),
            indexer_config_field("again", Some(ConfigFieldRole::LoginChallengeAnswer)),
        ]));
        assert!(!with_fields(vec![ConfigFieldDef {
            field_type: ConfigFieldType::Bool,
            ..indexer_config_field("answer", Some(ConfigFieldRole::LoginChallengeAnswer))
        }]));
    }

    #[test]
    fn subtitle_provider_rejects_notification_expected_type() {
        let descriptor = descriptor("subtitle_provider");
        assert!(!validate_descriptor_for_type(
            &descriptor,
            Some("notification"),
            PluginLoadSource::Builtin
        ));
    }

    #[test]
    fn constrained_allowed_host_glob_is_accepted() {
        let mut descriptor = descriptor("subtitle_provider");
        set_allowed_hosts(&mut descriptor, vec!["*.opensubtitles.com".to_string()]);

        assert!(validate_descriptor_for_type(
            &descriptor,
            Some("subtitle_provider"),
            PluginLoadSource::External { first_party: false }
        ));
    }

    #[test]
    fn malformed_allowed_host_patterns_are_rejected() {
        for pattern in [
            "*",
            "http://*.example.com",
            "*.*.example.com",
            "foo*bar.com",
            "example.com/path",
            "example.com:443",
        ] {
            let mut descriptor = descriptor("subtitle_provider");
            set_allowed_hosts(&mut descriptor, vec![pattern.to_string()]);
            assert!(
                !validate_descriptor_for_type(
                    &descriptor,
                    Some("subtitle_provider"),
                    PluginLoadSource::External { first_party: false }
                ),
                "pattern should be rejected: {pattern}"
            );
        }
    }

    #[test]
    fn official_external_opensubtitles_plugin_may_request_api_key_binding() {
        let mut descriptor = descriptor("subtitle_provider");
        descriptor.id = "opensubtitles".to_string();
        set_provider_type(&mut descriptor, "opensubtitles");
        let ProviderDescriptor::Subtitle(subtitle) = &mut descriptor.provider else {
            panic!("expected subtitle descriptor");
        };
        subtitle.config_fields = vec![ConfigFieldDef {
            key: "api_key".to_string(),
            label: "API Key".to_string(),
            field_type: ConfigFieldType::Password,
            required: true,
            default_value: None,
            value_source: ConfigFieldValueSource::HostBinding,
            role: None,
            host_binding: Some(PluginHostBindingId::SmgOpenSubtitlesApiKey),
            options: vec![],
            help_text: None,
            ..Default::default()
        }];

        assert!(validate_descriptor_for_type(
            &descriptor,
            Some("subtitle_provider"),
            PluginLoadSource::External { first_party: true }
        ));
    }

    #[test]
    fn non_official_external_plugins_cannot_request_opensubtitles_api_key_binding() {
        let mut descriptor = descriptor("subtitle_provider");
        descriptor.id = "opensubtitles".to_string();
        set_provider_type(&mut descriptor, "opensubtitles");
        let ProviderDescriptor::Subtitle(subtitle) = &mut descriptor.provider else {
            panic!("expected subtitle descriptor");
        };
        subtitle.config_fields = vec![ConfigFieldDef {
            key: "api_key".to_string(),
            label: "API Key".to_string(),
            field_type: ConfigFieldType::Password,
            required: true,
            default_value: None,
            value_source: ConfigFieldValueSource::HostBinding,
            role: None,
            host_binding: Some(PluginHostBindingId::SmgOpenSubtitlesApiKey),
            options: vec![],
            help_text: None,
            ..Default::default()
        }];

        assert!(!validate_descriptor_for_type(
            &descriptor,
            Some("subtitle_provider"),
            PluginLoadSource::External { first_party: false }
        ));
    }

    #[test]
    fn non_subtitle_plugins_cannot_request_subtitle_host_bindings() {
        let mut descriptor = descriptor("notification");
        let ProviderDescriptor::Notification(notification) = &mut descriptor.provider else {
            panic!("expected notification descriptor");
        };
        notification.config_fields = vec![ConfigFieldDef {
            key: "api_key".to_string(),
            label: "API Key".to_string(),
            field_type: ConfigFieldType::Password,
            required: true,
            default_value: None,
            value_source: ConfigFieldValueSource::HostBinding,
            role: None,
            host_binding: Some(PluginHostBindingId::SmgOpenSubtitlesApiKey),
            options: vec![],
            help_text: None,
            ..Default::default()
        }];

        assert!(!validate_descriptor_for_type(
            &descriptor,
            Some("notification"),
            PluginLoadSource::External { first_party: false }
        ));
    }

    #[test]
    fn parse_config_json_entries_stringifies_scalar_values() {
        let entries = parse_config_json_entries(
            r#"{"username":" alice ","api_path":" /api ","use_ssl":false,"port":8080,"meta":{"tag":"series"}}"#,
        )
        .unwrap();

        assert_eq!(entries.get("username"), Some(&"alice".to_string()));
        assert_eq!(entries.get("api_path"), Some(&"/api".to_string()));
        assert_eq!(entries.get("use_ssl"), Some(&"false".to_string()));
        assert_eq!(entries.get("port"), Some(&"8080".to_string()));
        assert_eq!(
            entries.get("meta"),
            Some(&r#"{"tag":"series"}"#.to_string())
        );
    }

    #[test]
    fn parse_config_json_entries_requires_object_root() {
        let error = parse_config_json_entries(r#"["not","an","object"]"#).unwrap_err();
        assert_eq!(error, "config_json must be a JSON object");
    }

    #[test]
    fn subtitle_client_cache_fingerprint_changes_with_config_json() {
        assert_ne!(
            cache_fingerprint(r#"{"username":"alice"}"#),
            cache_fingerprint(r#"{"username":"bob"}"#)
        );
    }

    #[test]
    fn dynamic_client_cache_insert_returns_existing_for_duplicate_key() {
        let mut cache = HashMap::new();
        let cache_key = indexer_cache_key("newznab", "idx-1", "revision-1");

        let first = insert_indexer_client_cache(
            &mut cache,
            cache_key.clone(),
            Arc::new(DummyIndexerClient),
        );
        let duplicate =
            insert_indexer_client_cache(&mut cache, cache_key, Arc::new(DummyIndexerClient));

        assert!(Arc::ptr_eq(&first, &duplicate));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn indexer_client_revision_tracks_caps_content_but_not_cache_timestamp() {
        let mut config: IndexerConfig = serde_json::from_value(serde_json::json!({
            "id": "caps-client", "name": "Synthetic", "provider_type": "newznab",
            "base_url": "https://indexer.example.test", "is_enabled": true,
            "enable_auto_search": true, "enable_interactive_search": true,
            "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z",
        }))
        .unwrap();
        let now = chrono::DateTime::parse_from_rfc3339("2026-02-01T12:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let missing = indexer_client_revision(&config, now);
        let mut caps = serde_json::json!({
            "parser_version": scryer_domain::INDEXER_CAPS_PARSER_VERSION,
            "searching_present": true, "search": { "available": true, "supported_params": ["q"] },
            "cache_fetched_at": now.to_rfc3339(),
        });
        config.caps_snapshot_json = Some(caps.to_string());
        let fresh = indexer_client_revision(&config, now);
        assert_ne!(missing, fresh);
        caps["cache_fetched_at"] =
            serde_json::json!((now - chrono::Duration::hours(1)).to_rfc3339());
        config.caps_snapshot_json = Some(caps.to_string());
        assert_eq!(fresh, indexer_client_revision(&config, now));
        caps["search"]["available"] = serde_json::json!(false);
        config.caps_snapshot_json = Some(caps.to_string());
        assert_ne!(fresh, indexer_client_revision(&config, now));
    }

    #[test]
    fn dynamic_client_cache_insert_bounds_same_identity_for_all_plugin_families() {
        let mut indexer_cache = HashMap::new();
        let first_indexer = insert_indexer_client_cache(
            &mut indexer_cache,
            indexer_cache_key("newznab", "idx-1", "revision-1"),
            Arc::new(DummyIndexerClient),
        );
        let second_indexer = insert_indexer_client_cache(
            &mut indexer_cache,
            indexer_cache_key("newznab", "idx-1", "revision-2"),
            Arc::new(DummyIndexerClient),
        );
        assert!(!Arc::ptr_eq(&first_indexer, &second_indexer));
        assert_eq!(indexer_cache.len(), 1);
        assert!(indexer_cache.contains_key(&indexer_cache_key("newznab", "idx-1", "revision-2")));

        let mut download_cache = HashMap::new();
        let first_download = insert_download_client_cache(
            &mut download_cache,
            download_cache_key("sabnzbd", "download-1", "revision-1"),
            Arc::new(DummyDownloadClient),
        );
        let second_download = insert_download_client_cache(
            &mut download_cache,
            download_cache_key("sabnzbd", "download-1", "revision-2"),
            Arc::new(DummyDownloadClient),
        );
        assert!(!Arc::ptr_eq(&first_download, &second_download));
        assert_eq!(download_cache.len(), 1);
        assert!(download_cache.contains_key(&download_cache_key(
            "sabnzbd",
            "download-1",
            "revision-2"
        )));

        // Reassigning the proxy on an otherwise unchanged client is also a new
        // build, and the stale proxied entry is evicted rather than kept.
        let proxied_download = insert_download_client_cache(
            &mut download_cache,
            (
                "sabnzbd".to_string(),
                "download-1".to_string(),
                "revision-2".to_string(),
                "proxy-1".to_string(),
                "2026-09-01T00:00:00+00:00".to_string(),
            ),
            Arc::new(DummyDownloadClient),
        );
        assert!(!Arc::ptr_eq(&second_download, &proxied_download));
        assert_eq!(download_cache.len(), 1);

        let mut subtitle_cache = HashMap::new();
        let first_subtitle = insert_subtitle_client_cache(
            &mut subtitle_cache,
            (
                "opensubtitles".to_string(),
                "subtitle-1".to_string(),
                "revision-1".to_string(),
                "config-a".to_string(),
                "bindings-a".to_string(),
            ),
            Arc::new(DummySubtitleProviderClient),
        );
        let second_subtitle = insert_subtitle_client_cache(
            &mut subtitle_cache,
            (
                "opensubtitles".to_string(),
                "subtitle-1".to_string(),
                "revision-2".to_string(),
                "config-b".to_string(),
                "bindings-b".to_string(),
            ),
            Arc::new(DummySubtitleProviderClient),
        );
        assert!(!Arc::ptr_eq(&first_subtitle, &second_subtitle));
        assert_eq!(subtitle_cache.len(), 1);
        assert!(subtitle_cache.contains_key(&(
            "opensubtitles".to_string(),
            "subtitle-1".to_string(),
            "revision-2".to_string(),
            "config-b".to_string(),
            "bindings-b".to_string()
        )));

        let mut notification_cache = HashMap::new();
        let first_notification = insert_notification_client_cache(
            &mut notification_cache,
            (
                "webhook".to_string(),
                "channel-1".to_string(),
                "revision-1".to_string(),
            ),
            Arc::new(DummyNotificationClient),
        );
        let second_notification = insert_notification_client_cache(
            &mut notification_cache,
            (
                "webhook".to_string(),
                "channel-1".to_string(),
                "revision-2".to_string(),
            ),
            Arc::new(DummyNotificationClient),
        );
        assert!(!Arc::ptr_eq(&first_notification, &second_notification));
        assert_eq!(notification_cache.len(), 1);
        assert!(notification_cache.contains_key(&(
            "webhook".to_string(),
            "channel-1".to_string(),
            "revision-2".to_string()
        )));
    }

    #[test]
    fn archive_extractor_provider_routes_by_declared_format_capability() {
        let provider = WasmArchiveExtractorPluginProvider::empty().with_runtime_plugin(
            runtime_plugin_load("archive_extractor", "archive-tools", &[]),
        );

        assert_eq!(provider.available_provider_types(), vec!["archive-tools"]);
        assert!(
            provider
                .provider_for_format(ArchivePluginFormat::Rar)
                .unwrap()
                .is_some()
        );
        assert!(
            provider
                .provider_for_format(ArchivePluginFormat::Zip)
                .unwrap()
                .is_some()
        );
        assert!(
            provider
                .provider_for_format(ArchivePluginFormat::SevenZip)
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn archive_extractor_runtime_mutation_updates_dynamic_provider() {
        let provider =
            DynamicArchiveExtractorPluginProvider::new(WasmArchiveExtractorPluginProvider::empty());
        provider
            .upsert_runtime_plugin(runtime_plugin_load(
                "archive_extractor",
                "archive-tools",
                &[],
            ))
            .expect("upsert archive extractor");
        provider
            .upsert_runtime_plugin(runtime_plugin_load(
                "archive_extractor",
                "archive-tools-two",
                &[],
            ))
            .expect("upsert second archive extractor");

        assert_eq!(
            provider.available_provider_types(),
            vec!["archive-tools", "archive-tools-two"]
        );

        provider
            .remove_runtime_plugin("archive-tools")
            .expect("remove archive extractor");

        assert_eq!(
            provider.available_provider_types(),
            vec!["archive-tools-two"]
        );
    }

    fn installed_archive_fixture(
        id: &str,
        plugin_id: &str,
        format: ArchivePluginFormat,
        password: &str,
    ) -> RuntimePluginLoad {
        let mut plugin = runtime_plugin_load("archive_extractor", "shared-archive-type", &[]);
        plugin.installation_id = Some(id.into());
        plugin.descriptor.id = plugin_id.into();
        plugin.descriptor.settings = serde_json::from_value(serde_json::json!([
            {"key":"additional_passwords", "label":"Additional passwords", "field_type":"string", "sensitive":true}
        ])).unwrap();
        if let ProviderDescriptor::ArchiveExtractor(ref mut descriptor) = plugin.descriptor.provider
        {
            descriptor.capabilities.formats = vec![format];
        }
        plugin
            .settings
            .insert("additional_passwords".into(), password.into());
        plugin.wasm_bytes = wat::parse_str("(component)").unwrap();
        plugin
    }

    #[test]
    fn archive_installation_identity_isolates_settings_and_pins_attempt_snapshots() {
        let mut first = installed_archive_fixture(
            "install-a",
            "archive-a",
            ArchivePluginFormat::Rar,
            "synthetic-a",
        );
        let second = installed_archive_fixture(
            "install-b",
            "archive-b",
            ArchivePluginFormat::Zip,
            "synthetic-b",
        );
        let provider = DynamicArchiveExtractorPluginProvider::new(
            build_archive_extractor_plugin_provider_from_runtime_plugins(
                &[first.clone(), second.clone()],
                &[],
            ),
        );
        let before = provider
            .select_for_format(ArchivePluginFormat::Rar)
            .unwrap()
            .unwrap();
        assert_eq!(before.installation_id.as_deref(), Some("install-a"));
        assert_eq!(
            before
                .passwords
                .iter()
                .map(|candidate| candidate.value())
                .collect::<Vec<_>>(),
            ["synthetic-a"]
        );
        let zip = provider
            .select_for_format(ArchivePluginFormat::Zip)
            .unwrap()
            .unwrap();
        assert_eq!(zip.installation_id.as_deref(), Some("install-b"));
        assert_eq!(
            zip.passwords
                .iter()
                .map(|candidate| candidate.value())
                .collect::<Vec<_>>(),
            ["synthetic-b"]
        );
        assert_eq!(provider.inner.read().unwrap().plugins.len(), 2);
        first
            .settings
            .insert("additional_passwords".into(), "synthetic-updated".into());
        provider.upsert_runtime_plugin(first.clone()).unwrap();
        let after = provider
            .select_for_format(ArchivePluginFormat::Rar)
            .unwrap()
            .unwrap();
        assert!(!Arc::ptr_eq(&before.client, &after.client));
        assert_eq!(
            after
                .passwords
                .iter()
                .map(|candidate| candidate.value())
                .collect::<Vec<_>>(),
            ["synthetic-updated"]
        );
        assert_eq!(
            before
                .passwords
                .iter()
                .map(|candidate| candidate.value())
                .collect::<Vec<_>>(),
            ["synthetic-a"]
        );
        provider
            .reload_runtime_plugins(
                &[first.clone(), second.clone()],
                &["shared-archive-type".into()],
            )
            .unwrap();
        assert_eq!(
            provider
                .select_for_format(ArchivePluginFormat::Zip)
                .unwrap()
                .unwrap()
                .installation_id
                .as_deref(),
            Some("install-b")
        );
        provider.remove_runtime_plugin("install-a").unwrap();
        assert!(
            provider
                .select_for_format(ArchivePluginFormat::Rar)
                .unwrap()
                .is_none()
        );
        first.installation_id = Some("reinstalled-a".into());
        first.settings.clear();
        provider.upsert_runtime_plugin(first).unwrap();
        let reinstalled = provider
            .select_for_format(ArchivePluginFormat::Rar)
            .unwrap()
            .unwrap();
        assert_eq!(
            reinstalled.installation_id.as_deref(),
            Some("reinstalled-a")
        );
        assert!(reinstalled.passwords.is_empty());
        assert_eq!(
            provider
                .select_for_format(ArchivePluginFormat::Zip)
                .unwrap()
                .unwrap()
                .passwords
                .iter()
                .next()
                .unwrap()
                .value(),
            "synthetic-b"
        );
    }

    #[test]
    fn archive_format_overlap_fails_before_cached_selection_and_disable_resolves_it() {
        for same_type in [true, false] {
            let first = installed_archive_fixture(
                "install-a",
                "archive-a",
                ArchivePluginFormat::Rar,
                "synthetic-a",
            );
            let mut second = installed_archive_fixture(
                "install-b",
                "archive-b",
                ArchivePluginFormat::Rar,
                "synthetic-b",
            );
            if !same_type {
                set_provider_type(&mut second.descriptor, "other-archive-type");
            }
            let provider = DynamicArchiveExtractorPluginProvider::new(
                build_archive_extractor_plugin_provider_from_runtime_plugins(
                    std::slice::from_ref(&first),
                    &[],
                ),
            );
            provider
                .select_for_format(ArchivePluginFormat::Rar)
                .unwrap()
                .unwrap();
            provider.upsert_runtime_plugin(second).unwrap();
            let error = provider
                .select_for_format(ArchivePluginFormat::Rar)
                .err()
                .expect("overlap must not reuse cached selection");
            assert!(error.to_string().contains("Disable one in Settings"));
            provider.remove_runtime_plugin("install-a").unwrap();
            let remaining = provider
                .select_for_format(ArchivePluginFormat::Rar)
                .unwrap()
                .unwrap();
            assert_eq!(remaining.installation_id.as_deref(), Some("install-b"));
            assert_eq!(
                remaining.passwords.iter().next().unwrap().value(),
                "synthetic-b"
            );
        }
    }

    #[test]
    fn indexer_runtime_mutation_invalidates_only_changed_provider_cache_entries() {
        let provider = DynamicPluginProvider::new(build_indexer_plugin_provider(&[], &[]));
        provider
            .upsert_runtime_plugin(runtime_plugin_load(
                "indexer",
                "example_indexer",
                &["example-indexer-alias"],
            ))
            .expect("upsert example indexer");
        provider
            .upsert_runtime_plugin(runtime_plugin_load("indexer", "newznab", &[]))
            .expect("upsert newznab");

        {
            let mut cache = provider.client_cache.lock().expect("indexer cache lock");
            cache.insert(
                indexer_cache_key("example_indexer", "cfg-a", "1"),
                Arc::new(DummyIndexerClient),
            );
            cache.insert(
                indexer_cache_key("example-indexer-alias", "cfg-b", "1"),
                Arc::new(DummyIndexerClient),
            );
            cache.insert(
                indexer_cache_key("newznab", "cfg-c", "1"),
                Arc::new(DummyIndexerClient),
            );
        }

        provider
            .remove_runtime_plugin("example_indexer")
            .expect("remove target provider");

        let cache = provider.client_cache.lock().expect("indexer cache lock");
        assert_eq!(cache.len(), 1);
        assert!(
            cache
                .keys()
                .all(|(provider_type, _, _, _, _)| provider_type == "newznab")
        );
        let providers = provider.available_provider_types();
        assert!(
            providers
                .iter()
                .any(|provider_type| provider_type == "newznab")
        );
        assert!(
            !providers
                .iter()
                .any(|provider_type| provider_type == "example_indexer")
        );
    }

    #[test]
    fn indexer_reload_keeps_bootstrap_request_tracker_and_error_recorder() {
        let indexer_stats: Arc<dyn IndexerStatsTracker> = Arc::new(NullIndexerStatsTracker);
        let indexer_error_recorder: Arc<dyn IndexerErrorRecorder> =
            Arc::new(NullIndexerErrorRecorder);
        let provider = DynamicPluginProvider::new(
            build_indexer_plugin_provider(&[], &[])
                .with_indexer_stats_tracker(Arc::clone(&indexer_stats))
                .with_indexer_error_recorder(Arc::clone(&indexer_error_recorder)),
        );

        provider.reload(build_indexer_plugin_provider(&[], &[]));

        let guard = provider.inner.read().expect("indexer provider lock");
        assert!(Arc::ptr_eq(&guard.indexer_stats, &indexer_stats));
        assert!(Arc::ptr_eq(
            &guard.indexer_error_recorder,
            &indexer_error_recorder
        ));
    }

    #[test]
    fn download_runtime_mutation_invalidates_only_changed_provider_cache_entries() {
        let provider = DynamicDownloadClientPluginProvider::new(
            build_download_client_plugin_provider(&[], &[]),
        );
        provider
            .upsert_runtime_plugin(runtime_plugin_load(
                "download_client",
                "qbittorrent",
                &["qbt"],
            ))
            .expect("upsert qbittorrent");
        provider
            .upsert_runtime_plugin(runtime_plugin_load("download_client", "rtorrent", &[]))
            .expect("upsert rtorrent");

        {
            let mut cache = provider.client_cache.lock().expect("download cache lock");
            cache.insert(
                download_cache_key("qbittorrent", "cfg-a", "1"),
                Arc::new(DummyDownloadClient),
            );
            cache.insert(
                download_cache_key("qbt", "cfg-b", "1"),
                Arc::new(DummyDownloadClient),
            );
            cache.insert(
                download_cache_key("rtorrent", "cfg-c", "1"),
                Arc::new(DummyDownloadClient),
            );
        }

        provider
            .remove_runtime_plugin("qbittorrent")
            .expect("remove target provider");

        let cache = provider.client_cache.lock().expect("download cache lock");
        assert_eq!(cache.len(), 1);
        assert!(
            cache
                .keys()
                .all(|(provider_type, _, _, _, _)| provider_type == "rtorrent")
        );
        assert_eq!(
            provider.available_provider_types(),
            vec!["rtorrent".to_string()]
        );
    }

    #[test]
    fn notification_runtime_mutation_invalidates_only_changed_provider_cache_entries() {
        let provider =
            DynamicNotificationPluginProvider::new(build_notification_plugin_provider(&[], &[]));
        provider
            .upsert_runtime_plugin(runtime_plugin_load(
                "notification",
                "email",
                &["smtp-email"],
            ))
            .expect("upsert email");
        provider
            .upsert_runtime_plugin(runtime_plugin_load("notification", "webhook", &[]))
            .expect("upsert webhook");

        {
            let mut cache = provider
                .client_cache
                .lock()
                .expect("notification cache lock");
            cache.insert(
                (
                    "email".to_string(),
                    "channel-a".to_string(),
                    "1".to_string(),
                ),
                Arc::new(DummyNotificationClient),
            );
            cache.insert(
                (
                    "smtp-email".to_string(),
                    "channel-b".to_string(),
                    "1".to_string(),
                ),
                Arc::new(DummyNotificationClient),
            );
            cache.insert(
                (
                    "webhook".to_string(),
                    "channel-c".to_string(),
                    "1".to_string(),
                ),
                Arc::new(DummyNotificationClient),
            );
        }

        provider
            .remove_runtime_plugin("email")
            .expect("remove target provider");

        let cache = provider
            .client_cache
            .lock()
            .expect("notification cache lock");
        assert_eq!(cache.len(), 1);
        assert!(
            cache
                .keys()
                .all(|(provider_type, _, _)| provider_type == "webhook")
        );
        assert_eq!(
            provider.available_provider_types(),
            vec!["webhook".to_string()]
        );
    }

    #[test]
    fn subtitle_builtin_restore_rejects_removed_builtin() {
        let provider = DynamicSubtitlePluginProvider::new(build_subtitle_plugin_provider(&[], &[]));
        provider
            .upsert_runtime_plugin(runtime_plugin_load(
                "subtitle_provider",
                "opensubtitles",
                &[],
            ))
            .expect("upsert opensubtitles");

        let providers = provider.available_provider_types();
        assert!(
            providers
                .iter()
                .any(|provider_type| provider_type == "opensubtitles")
        );
        assert!(
            !providers
                .iter()
                .any(|provider_type| provider_type == "jimaku")
        );

        assert!(provider.restore_builtin_plugin("jimaku").is_err());
        let providers = provider.available_provider_types();
        assert!(
            providers
                .iter()
                .any(|provider_type| provider_type == "opensubtitles")
        );
        assert!(
            providers
                .iter()
                .all(|provider_type| provider_type != "jimaku")
        );
    }

    /// Indexers accept exactly one runtime, and the two ways an artifact can
    /// fail to reach it are different errors: a file that is not a component,
    /// and a component whose descriptor belongs to another family.
    #[test]
    fn indexer_runtime_backing_accepts_only_the_indexer_component() {
        let indexer = descriptor("indexer");
        let component = wat::parse_str("(component)").expect("component WAT must parse");
        let core_module = wat::parse_str("(module (memory (export \"memory\") 1))")
            .expect("core module WAT must parse");

        assert_eq!(
            indexer_runtime_backing(&indexer, &component).expect("an indexer component is usable"),
            PluginRuntimeBacking::Indexer
        );

        assert_matches!(
            indexer_runtime_backing(&indexer, &core_module),
            Err(PluginLoadError::NotAComponent)
        );

        let archive = descriptor("archive_extractor");
        assert_matches!(
            indexer_runtime_backing(&archive, &component),
            Err(PluginLoadError::Artifact(_))
        );
    }
}
