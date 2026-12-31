use scryer_domain::RuleEvaluationPhase;

/// A single rule template within a community rule pack.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RulePackTemplate {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    #[serde(alias = "regoSource")]
    pub rego_source: String,
    #[serde(default, alias = "appliedFacets")]
    pub applied_facets: Vec<String>,
    #[serde(default, alias = "evaluationPhase")]
    pub evaluation_phase: RuleEvaluationPhase,
    #[serde(default = "default_rule_enabled", alias = "defaultEnabled")]
    pub default_enabled: bool,
    #[serde(default, alias = "exclusiveGroup")]
    pub exclusive_group: Option<String>,
}
#[derive(Clone, Debug, Deserialize)]
struct RulePackRule {
    id: String,
    title: String,
    description: String,
    category: String,
    #[serde(alias = "regoSource")]
    rego_source: String,
    #[serde(default, alias = "appliedFacets")]
    applied_facets: Vec<String>,
    #[serde(default, alias = "evaluationPhase")]
    evaluation_phase: RuleEvaluationPhase,
    #[serde(default = "default_rule_enabled", alias = "defaultEnabled")]
    default_enabled: bool,
    #[serde(default, alias = "exclusiveGroup")]
    exclusive_group: Option<String>,
}

fn default_rule_enabled() -> bool {
    false
}

#[cfg(all(test, unit_test_group = "5"))]
mod manifest_metadata_tests {
    use super::*;

    #[test]
    fn legacy_manifest_rule_defaults_to_additional_and_disabled() {
        let rule: RulePackRule = scryer_codec::json::from_str(
            r#"{
                "id": "legacy",
                "title": "Legacy",
                "description": "Legacy manifest entry",
                "category": "test",
                "regoSource": "package scryer.rules.legacy"
            }"#,
        )
        .expect("legacy manifest rule should deserialize");

        assert_eq!(rule.evaluation_phase, RuleEvaluationPhase::Additional);
        assert!(!rule.default_enabled);
        assert_eq!(rule.exclusive_group, None);
    }
}

fn normalized_constraint(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|constraint| !constraint.is_empty())
        .map(str::to_string)
}
fn current_sdk_version() -> &'static semver::Version {
    static VERSION: LazyLock<semver::Version> = LazyLock::new(|| {
        semver::Version::parse(SDK_VERSION).expect("SDK_VERSION must be valid semver")
    });
    &VERSION
}
const SQLITE_PLUGIN_WASM_ZSTD_LEVEL: i32 = 3;
const LEGACY_INDEXER_PLUGIN_TYPE: &str = "indexer";
const USENET_INDEXER_PLUGIN_TYPE: &str = "usenet_indexer";
const TORRENT_INDEXER_PLUGIN_TYPE: &str = "torrent_indexer";
const HTTP_INDEXER_PLUGIN_TYPE: &str = "http_indexer";
const CURRENT_SCRYER_VERSION: &str = env!("CARGO_PKG_VERSION");
fn current_scryer_version() -> &'static semver::Version {
    static VERSION: LazyLock<semver::Version> = LazyLock::new(|| {
        semver::Version::parse(CURRENT_SCRYER_VERSION)
            .expect("CARGO_PKG_VERSION must be a valid semver version")
    });
    &VERSION
}
/// Whether a stored or declared plugin type names an indexer.
pub fn is_indexer_plugin_type(plugin_type: &str) -> bool {
    matches!(
        plugin_type,
        LEGACY_INDEXER_PLUGIN_TYPE
            | USENET_INDEXER_PLUGIN_TYPE
            | TORRENT_INDEXER_PLUGIN_TYPE
            | HTTP_INDEXER_PLUGIN_TYPE
    )
}
fn normalize_provider_key(provider_type: &str) -> String {
    provider_type.trim().to_ascii_lowercase()
}
fn is_reserved_first_party_provider(provider_type: &str) -> bool {
    provider_type.trim().eq_ignore_ascii_case("prowlarr")
}
fn lifecycle_status_label(status: PluginLifecycleStatus) -> String {
    match status {
        PluginLifecycleStatus::Beta => "beta".to_string(),
        PluginLifecycleStatus::Active => "active".to_string(),
        PluginLifecycleStatus::Deprecated => "deprecated".to_string(),
    }
}
fn plugin_type_belongs_to_indexer_family(plugin_type: &str) -> bool {
    matches!(
        plugin_type,
        "indexer" | "usenet_indexer" | "torrent_indexer" | "http_indexer"
    )
}
fn plugin_request_policy(
    scope: impl Into<String>,
    request_label: impl Into<String>,
) -> RequestPolicy {
    RequestPolicy::safe_read(scope.into(), request_label.into())
        .with_max_retries(2)
        .with_backoff(Duration::from_secs(1), Duration::from_secs(30))
        .without_redirects()
}
fn primary_and_mirrors(primary_url: &str, mirror_urls: &[String]) -> Vec<String> {
    std::iter::once(primary_url.to_string())
        .chain(mirror_urls.iter().cloned())
        .collect()
}
impl AppUseCase {
    fn default_base_url_for_plugin(
        &self,
        plugin_type: &str,
        provider_type: &str,
    ) -> Option<String> {
        match plugin_type {
            "download_client" => self
                .services
                .integrations
                .download_client_plugin_provider
                .available()
                .and_then(|provider| provider.default_base_url_for_provider(provider_type)),
            _ if is_indexer_plugin_type(plugin_type) => self
                .services
                .integrations
                .plugin_provider
                .available()
                .and_then(|provider| provider.default_base_url_for_provider(provider_type)),
            _ => None,
        }
    }
}
/// Whether an installation runs from its own persisted artifact rather than
/// a bundled builtin.
fn installation_runs_persisted_artifact(installation: &PluginInstallation) -> bool {
    matches!(
        installation.source_kind,
        PluginSourceKind::Downloaded | PluginSourceKind::Community | PluginSourceKind::Manual
    )
}

/// Whether an enabled installation's persisted artifact may load into the
/// runtime on this host.
///
/// The boot load and every later reload are the same reload, and it selects
/// candidates with this one rule, so a plugin is never running after a
/// restart and then gone after the next reload, or the other way round.
pub fn runtime_plugin_installation_is_loadable(installation: &PluginInstallation) -> bool {
    installation_runs_persisted_artifact(installation)
        && installation_sdk_contract_is_host_compatible(installation)
        && !installation_is_host_blocked(installation)
}

/// What one full provider reload put into service and what it held back.
#[derive(Debug, Default)]
pub struct RuntimePluginLoadReport {
    /// Persisted plugins now running, each with its saved settings bound.
    pub loaded: Vec<RuntimePluginLoad>,
    /// Plugin ids held back because their saved settings do not validate.
    pub settings_blocked: Vec<String>,
    /// Enabled plugin ids held back because another installation, a built-in
    /// or a native client holds their provider name.
    pub name_held: Vec<String>,
    /// Enabled plugin ids held back by a compatibility blocker.
    pub compatibility_blocked: Vec<String>,
    /// Plugin ids skipped because their SDK contract does not match this host.
    pub sdk_incompatible: Vec<String>,
    /// Plugin ids whose persisted artifact failed to decode or validate.
    pub failed: Vec<String>,
    /// Provider types whose bundled builtin is not running: disabled by the
    /// operator, or held back by a blocker.
    pub disabled_builtins: Vec<String>,
}

impl AppUseCase {
    /// Blockers that survive a reload. The others are worked out again on every
    /// load, so they are dropped here.
    async fn retained_compatibility_blockers(
        &self,
    ) -> std::collections::HashMap<String, PluginBlocker> {
        let mut blockers = self
            .runtime
            .plugins
            .compatibility_blockers
            .read()
            .await
            .clone();
        blockers.retain(|_, blocker| !blocker.is_recomputed_by_reload());
        blockers
    }

    /// Reload runtime plugin providers from database state + builtins.
    pub async fn reload_plugin_providers(&self) -> AppResult<()> {
        self.reload_runtime_plugin_providers().await.map(|_| ())
    }

    /// Load every runtime plugin once at boot.
    ///
    /// The providers the application is assembled with carry the bundled
    /// builtins only. This is the load that puts persisted plugins into
    /// service, binds saved settings to them and to the builtins, and records
    /// settings blockers. It runs after the startup plugin compatibility pass
    /// has made its repairs and set its blockers, and before anything that
    /// uses a plugin starts. It is the same reload every later plugin change
    /// runs, so a plugin behaves the same after a restart as after a save.
    pub async fn load_runtime_plugins_at_boot(&self) -> AppResult<RuntimePluginLoadReport> {
        let report = self.reload_runtime_plugin_providers().await?;
        if !report.sdk_incompatible.is_empty() {
            warn!(
                plugin_count = report.sdk_incompatible.len(),
                plugin_ids = %report.sdk_incompatible.join(","),
                "skipping installed plugins with incompatible sdk contracts; upgrade them from Plugins"
            );
        }
        tracing::info!(
            loaded = report.loaded.len(),
            settings_blocked = report.settings_blocked.len(),
            name_held = report.name_held.len(),
            compatibility_blocked = report.compatibility_blocked.len(),
            sdk_incompatible = report.sdk_incompatible.len(),
            failed = report.failed.len(),
            disabled_builtins = report.disabled_builtins.len(),
            "runtime plugins loaded at boot"
        );
        Ok(report)
    }

    async fn reload_runtime_plugin_providers(&self) -> AppResult<RuntimePluginLoadReport> {
        let _settings_guard = self.runtime.plugins.settings_write_lock.lock().await;
        let enabled = self
            .services
            .customization
            .plugin_installations
            .get_enabled_plugin_wasm_bytes()
            .await?;
        let compatibility_blockers = self.retained_compatibility_blockers().await;
        let mut report = RuntimePluginLoadReport::default();
        let mut enabled_installations = Vec::with_capacity(enabled.len());
        let mut candidates = Vec::new();
        for (installation, payload) in enabled {
            if compatibility_blockers.contains_key(&installation.plugin_id) {
                report
                    .compatibility_blocked
                    .push(installation.plugin_id.clone());
            } else if runtime_plugin_installation_is_loadable(&installation)
                && let Some(payload) = payload
            {
                candidates.push((installation.clone(), payload));
            } else if installation_runs_persisted_artifact(&installation)
                && validate_sdk_contract(
                    installation.plugin_id.as_str(),
                    installation.sdk_version.as_str(),
                    installation.sdk_constraint.as_str(),
                    SDK_VERSION,
                )
                .is_err()
            {
                report.sdk_incompatible.push(installation.plugin_id.clone());
            }
            enabled_installations.push(installation);
        }

        let mut loaded_plugins = Vec::new();
        let mut pending_plugins = candidates.into_iter();
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..RUNTIME_PLUGIN_LOAD_CONCURRENCY {
            let Some((installation, payload)) = pending_plugins.next() else {
                break;
            };
            tasks.spawn(async move {
                let plugin_id = installation.plugin_id.clone();
                let version = installation.version.clone();
                let loaded = load_runtime_plugin_from_persisted_installation_payload(
                    &installation,
                    &payload,
                )
                .await;
                (plugin_id, version, loaded)
            });
        }
        while let Some(result) = tasks.join_next().await {
            let (plugin_id, version, loaded) = result.map_err(|error| {
                AppError::Repository(format!("runtime plugin load task panicked: {error}"))
            })?;
            match loaded {
                Ok(runtime_plugin) => loaded_plugins.push(runtime_plugin),
                Err(error) => {
                    warn!(
                        plugin_id = plugin_id.as_str(),
                        version = version.as_str(),
                        error = %error,
                        "skipping installed plugin after persisted payload validation failed"
                    );
                    report.failed.push(plugin_id);
                }
            }

            if let Some((installation, payload)) = pending_plugins.next() {
                tasks.spawn(async move {
                    let plugin_id = installation.plugin_id.clone();
                    let version = installation.version.clone();
                    let loaded = load_runtime_plugin_from_persisted_installation_payload(
                        &installation,
                        &payload,
                    )
                    .await;
                    (plugin_id, version, loaded)
                });
            }
        }

        self.apply_loaded_runtime_plugins(&enabled_installations, loaded_plugins, report)
            .await
    }

    /// The single place that decides which decoded plugins and builtins run,
    /// records settings blockers, and swaps every provider family.
    async fn apply_loaded_runtime_plugins(
        &self,
        enabled_installations: &[PluginInstallation],
        loaded_plugins: Vec<RuntimePluginLoad>,
        mut report: RuntimePluginLoadReport,
    ) -> AppResult<RuntimePluginLoadReport> {
        let compatibility_blockers = self.retained_compatibility_blockers().await;
        // Every installation, not only the enabled ones: a disabled plugin
        // still holds its provider name, and a disabled built-in stays off.
        let all_installations = self
            .services
            .customization
            .plugin_installations
            .list_plugin_installations()
            .await?;
        let ownership = self.provider_ownership(&all_installations);
        let installations_by_id = enabled_installations
            .iter()
            .map(|installation| (installation.id.as_str(), installation))
            .collect::<std::collections::HashMap<_, _>>();
        let mut settings_blockers = std::collections::HashMap::new();
        let mut runtime_plugins = Vec::new();
        let mut loaded_plugins = loaded_plugins;
        // Loads finish in any order. Register them in a fixed one.
        loaded_plugins.sort_by(|left, right| left.descriptor.id.cmp(&right.descriptor.id));
        for mut runtime_plugin in loaded_plugins {
            let Some(installation) = runtime_plugin
                .installation_id
                .as_deref()
                .and_then(|id| installations_by_id.get(id).copied())
            else {
                warn!(
                    plugin_id = runtime_plugin.descriptor.id.as_str(),
                    "skipping loaded plugin whose installation is no longer enabled"
                );
                continue;
            };
            if compatibility_blockers.contains_key(&installation.plugin_id) {
                continue;
            }
            if ownership.holds(&installation.plugin_id) {
                warn!(
                    plugin_id = installation.plugin_id.as_str(),
                    "holding back plugin whose provider name another one holds"
                );
                report.name_held.push(installation.plugin_id.clone());
                continue;
            }
            ownership.drop_taken_aliases(&mut runtime_plugin.descriptor);
            match self
                .runtime_plugin_settings(installation, &runtime_plugin.descriptor)
                .await
            {
                Ok(settings) => {
                    runtime_plugin.settings = settings;
                    runtime_plugins.push(runtime_plugin);
                }
                Err(_) => {
                    warn!(
                        plugin_id = installation.plugin_id.as_str(),
                        "skipping plugin whose settings require configuration"
                    );
                    settings_blockers.insert(
                        installation.plugin_id.clone(),
                        PluginBlocker::SettingsRequired,
                    );
                }
            }
        }
        let indexer_plugins = runtime_plugins
            .iter()
            .filter(|plugin| plugin_type_belongs_to_indexer_family(plugin.descriptor.plugin_type()))
            .cloned()
            .collect::<Vec<_>>();
        let download_client_plugins = runtime_plugins
            .iter()
            .filter(|plugin| plugin.descriptor.plugin_type() == "download_client")
            .cloned()
            .collect::<Vec<_>>();
        let subtitle_plugins = runtime_plugins
            .iter()
            .filter(|plugin| plugin.descriptor.plugin_type() == "subtitle_provider")
            .cloned()
            .collect::<Vec<_>>();
        let archive_extractor_plugins = runtime_plugins
            .iter()
            .filter(|plugin| plugin.descriptor.plugin_type() == "archive_extractor")
            .cloned()
            .collect::<Vec<_>>();
        let notification_plugins = runtime_plugins
            .iter()
            .filter(|plugin| plugin.descriptor.plugin_type() == "notification")
            .cloned()
            .collect::<Vec<_>>();
        let list_plugins = runtime_plugins
            .iter()
            .filter(|plugin| plugin.descriptor.plugin_type() == "list_provider")
            .cloned()
            .collect::<Vec<_>>();

        // Collect provider_types of builtins the user has disabled. A plugin
        // held off its provider name has no say in whether that name runs.
        let name_holders = all_installations
            .iter()
            .filter(|installation| !ownership.holds(&installation.plugin_id))
            .cloned()
            .collect::<Vec<_>>();
        let mut disabled_builtins =
            disabled_builtin_provider_types(&name_holders, |plugin_type, provider_type| {
                self.host_builtin_descriptor(plugin_type, provider_type)
                    .is_some()
            });
        disabled_builtins.retain(|provider| !is_reserved_first_party_provider(provider));
        disabled_builtins.extend(
            name_holders
                .iter()
                .filter(|inst| {
                    compatibility_blockers.contains_key(&inst.plugin_id)
                        || settings_blockers.contains_key(&inst.plugin_id)
                })
                .map(|inst| inst.provider_type.clone()),
        );

        let mut indexer_builtin_settings = std::collections::BTreeMap::new();
        let mut subtitle_builtin_settings = std::collections::BTreeMap::new();
        for installation in &all_installations {
            if installation.source_kind != PluginSourceKind::Bundled
                || disabled_builtins.contains(&installation.provider_type)
            {
                continue;
            }
            let settings = match self.bundled_plugin_settings(installation).await {
                Ok(settings) => settings,
                Err(_) => {
                    warn!(
                        plugin_id = installation.plugin_id.as_str(),
                        "skipping builtin whose settings require configuration"
                    );
                    settings_blockers.insert(
                        installation.plugin_id.clone(),
                        PluginBlocker::SettingsRequired,
                    );
                    disabled_builtins.push(installation.provider_type.clone());
                    continue;
                }
            };
            if is_indexer_plugin_type(&installation.plugin_type) {
                indexer_builtin_settings.insert(installation.provider_type.clone(), settings);
            } else if installation.plugin_type == "subtitle_provider" {
                subtitle_builtin_settings.insert(installation.provider_type.clone(), settings);
            }
        }
        report.settings_blocked = settings_blockers.keys().cloned().collect();
        report.settings_blocked.sort();
        {
            let mut blockers = self.runtime.plugins.compatibility_blockers.write().await;
            blockers.retain(|_, blocker| !blocker.is_recomputed_by_reload());
            blockers.extend(settings_blockers);
            for plugin_id in &ownership.held {
                // A plugin this host cannot run anyway keeps saying why.
                blockers
                    .entry(plugin_id.clone())
                    .or_insert(PluginBlocker::ProviderNameTaken);
            }
        }
        if let Some(provider) = self.services.integrations.plugin_provider.available() {
            provider
                .reload_runtime_plugins_with_builtin_settings(
                    &indexer_plugins,
                    &disabled_builtins,
                    &indexer_builtin_settings,
                )
                .map_err(|e| {
                    AppError::Repository(format!("failed to reload plugin provider: {e}"))
                })?;
        }

        if let Some(provider) = self
            .services
            .integrations
            .download_client_plugin_provider
            .available()
        {
            provider
                .reload_runtime_plugins(&download_client_plugins, &disabled_builtins)
                .map_err(|e| {
                    AppError::Repository(format!(
                        "failed to reload download client plugin provider: {e}"
                    ))
                })?;
        }

        self.tell_installed_subtitle_plugins(&all_installations);
        if let Some(provider) = self
            .services
            .integrations
            .subtitle_plugin_provider
            .available()
        {
            let generators = provider.image_subtitle_generators();
            provider
                .reload_runtime_plugins_with_builtin_settings(
                    &subtitle_plugins,
                    &disabled_builtins,
                    &subtitle_builtin_settings,
                )
                .map_err(|e| {
                    AppError::Repository(format!("failed to reload subtitle plugin provider: {e}"))
                })?;
            // Files may have waited for a generator to serve them.
            let reloaded = provider.image_subtitle_generators();
            if !reloaded.is_empty() && reloaded != generators {
                self.runtime.plugins.subtitle_ocr_wake.notify_one();
            }
        }

        if let Some(provider) = self
            .services
            .integrations
            .archive_extractor_plugin_provider
            .available()
        {
            provider
                .reload_runtime_plugins(&archive_extractor_plugins, &disabled_builtins)
                .map_err(|e| {
                    AppError::Repository(format!(
                        "failed to reload archive extractor plugin provider: {e}"
                    ))
                })?;
        }

        // Also rebuild notification plugin provider
        if let Some(notif_provider) = self.services.notifications.notification_provider() {
            notif_provider
                .reload_runtime_plugins(&notification_plugins, &disabled_builtins)
                .map_err(|e| {
                    AppError::Repository(format!(
                        "failed to reload notification plugin provider: {e}"
                    ))
                })?;
        }

        self.services
            .lists
            .plugins
            .reload_runtime_plugins(&list_plugins, &disabled_builtins)
            .map_err(|e| {
                AppError::Repository(format!("failed to reload list provider plugins: {e}"))
            })?;

        report.loaded = runtime_plugins;
        report.disabled_builtins = disabled_builtins;
        Ok(report)
    }
}
impl AppUseCase {
    /// Rebuild the runtime plugin providers and rules engine from the latest plugin state.
    pub async fn rebuild_plugin_provider(&self) -> AppResult<()> {
        self.reload_plugin_providers().await?;
        self.seed_builtin_plugins().await?;
        self.rebuild_user_rules_engine().await?;
        Ok(())
    }
}
impl AppUseCase {
    /// Ensure every auto-provisionable indexer plugin with a default connection URL
    /// has at least one IndexerConfig. This covers the case where a plugin was
    /// installed before the auto-create logic existed, or when the registry was
    /// stale at install time.
    pub async fn reconcile_indexer_configs(&self) -> AppResult<()> {
        self.reconcile_orphaned_managed_indexer_configs().await?;
        let reserved = self.source_import_reserved_providers().await?;
        let Some(provider) = self.services.integrations.plugin_provider.available() else {
            return Ok(());
        };

        let now = Utc::now();
        for pt in provider.available_provider_types() {
            let fields = provider.config_fields_for_provider(&pt);
            let Some(connection_field) = fields
                .iter()
                .find(|field| field.role == Some(scryer_domain::ConfigFieldRole::ConnectionUrl))
            else {
                continue;
            };
            if reserved.contains(&pt) {
                continue;
            }
            let Some(default_url) = provider.default_base_url_for_provider(&pt) else {
                continue;
            };
            if !indexer_config_can_be_auto_created(&fields) {
                continue;
            }
            let existing = self
                .services
                .integrations
                .indexer_configs
                .list(Some(pt.clone()))
                .await
                .unwrap_or_default();
            if existing.is_empty() {
                let name = provider
                    .plugin_name_for_provider(&pt)
                    .unwrap_or_else(|| pt.clone());
                let config = IndexerConfig {
                    id: Id::new().0,
                    name,
                    provider_type: pt.clone(),
                    base_url: default_url.clone(),
                    api_key_encrypted: None,
                    is_enabled: true,
                    enable_interactive_search: true,
                    enable_auto_search: true,
                    rate_limit_seconds: provider.rate_limit_seconds_for_provider(&pt),
                    rate_limit_burst: None,
                    max_queries_per_minute: None,
                    max_requests_per_month: None,
                    max_grabs_per_month: None,
                    max_requests_per_day: None,
                    max_grabs_per_day: None,
                    disabled_until: None,
                    proxy_config_id: None,
                    download_client_id: None,
                    seeding_profile_id: None,
                    managed_parent_config_id: None,
                    managed_child_key: None,
                    managed_metadata_json: None,
                    caps_snapshot_json: None,
                    last_health_status: None,
                    last_error_code: None,
                    last_error_message: None,
                    last_error_at: None,
                    config_json: Some(
                        serde_json::json!({
                            connection_field.key.clone(): default_url,
                        })
                        .to_string(),
                    ),
                    created_at: now,
                    updated_at: now,
                };
                if let Err(e) = self
                    .services
                    .integrations
                    .indexer_configs
                    .create(config)
                    .await
                {
                    tracing::warn!(
                        error = %e,
                        provider_type = pt.as_str(),
                        "failed to auto-create indexer config during reconciliation"
                    );
                } else {
                    tracing::info!(
                        provider_type = pt.as_str(),
                        "auto-created indexer config for plugin"
                    );
                }
            }
        }
        Ok(())
    }
}
impl AppUseCase {
    /// How many installed plugins have a newer catalog release available.
    pub async fn plugin_update_count(&self, actor: &User) -> AppResult<i64> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        Ok(self
            .build_available_plugins()
            .await?
            .into_iter()
            .filter(|plugin| plugin.update_available)
            .count() as i64)
    }

    /// How many installed plugins are blocked on this version of Scryer.
    ///
    /// Kept apart from [`Self::plugin_update_count`]: an update is optional
    /// housekeeping, a blocked plugin is not running at all, and the navigation
    /// badges show them with different urgency.
    pub async fn plugin_blocked_count(&self, actor: &User) -> AppResult<i64> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        Ok(self
            .build_available_plugins()
            .await?
            .into_iter()
            .filter(|plugin| plugin.blocked_reason.is_some())
            .count() as i64)
    }
}
impl AppUseCase {
    pub async fn prime_plugin_trust_roots_internal(&self) -> AppResult<()> {
        let _ = self;
        super::catalog::prime_sigstore_trust_roots().await
    }
}
