#[derive(Clone, Debug)]
struct PreparedManagedIndexerChild {
    child_key: String,
    name: String,
    provider_type: String,
    base_url: String,
    config_json: String,
    is_enabled: bool,
    enable_interactive_search: bool,
    enable_auto_search: bool,
    managed_metadata_json: Option<String>,
    caps_snapshot_json: Option<String>,
    routing_by_scope: HashMap<String, Vec<String>>,
}

const PROWLARR_MANAGED_CHILD_RATE_LIMIT_SECONDS: i64 = 2;
const MANAGED_CHILD_LOCAL_DISABLES_KEY: &str = "locally_disabled_children";

fn managed_child_is_locally_disabled(metadata: Option<&str>, child_key: &str) -> bool {
    metadata
        .and_then(|raw| scryer_codec::json::from_str::<serde_json::Value>(raw).ok())
        .and_then(|value| {
            value
                .get(MANAGED_CHILD_LOCAL_DISABLES_KEY)?
                .as_array()
                .cloned()
        })
        .is_some_and(|keys| {
            keys.iter()
                .filter_map(serde_json::Value::as_str)
                .any(|key| key == child_key)
        })
}

fn with_managed_child_local_disable(
    metadata: Option<&str>,
    child_key: &str,
    locally_disabled: bool,
) -> AppResult<Option<String>> {
    let mut value = match metadata.map(str::trim).filter(|raw| !raw.is_empty()) {
        Some(raw) => scryer_codec::json::from_str::<serde_json::Value>(raw).map_err(|error| {
            AppError::Repository(format!("invalid managed child metadata: {error}"))
        })?,
        None => serde_json::json!({}),
    };
    let object = value.as_object_mut().ok_or_else(|| {
        AppError::Repository("managed indexer metadata must be a JSON object".into())
    })?;
    let mut disabled_children = object
        .get(MANAGED_CHILD_LOCAL_DISABLES_KEY)
        .and_then(serde_json::Value::as_array)
        .map_or_default(|keys| {
            keys.iter()
                .filter_map(serde_json::Value::as_str)
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        });
    if locally_disabled {
        if !disabled_children.iter().any(|key| key == child_key) {
            disabled_children.push(child_key.to_string());
        }
    } else {
        disabled_children.retain(|key| key != child_key);
    }
    if disabled_children.is_empty() {
        object.remove(MANAGED_CHILD_LOCAL_DISABLES_KEY);
    } else {
        object.insert(
            MANAGED_CHILD_LOCAL_DISABLES_KEY.to_string(),
            serde_json::Value::Array(
                disabled_children
                    .into_iter()
                    .map(serde_json::Value::String)
                    .collect(),
            ),
        );
    }
    if object.is_empty() {
        Ok(None)
    } else {
        scryer_codec::json::to_string(&value)
            .map(Some)
            .map_err(|error| AppError::Repository(error.to_string()))
    }
}

fn merge_managed_child_metadata(existing: Option<&str>, desired: Option<&str>) -> Option<String> {
    let desired = desired?.trim();
    if desired.is_empty() {
        return None;
    }

    let mut desired_value = scryer_codec::json::from_str::<serde_json::Value>(desired).ok()?;
    let desired_object = desired_value.as_object_mut()?;
    if desired_object
        .get("caps_snapshot")
        .is_some_and(|value| !value.is_null())
    {
        return Some(desired.to_string());
    }

    let existing_snapshot = existing
        .and_then(|raw| scryer_codec::json::from_str::<serde_json::Value>(raw).ok())
        .and_then(|value| value.as_object().cloned())
        .and_then(|object| object.get("caps_snapshot").cloned())
        .filter(|value| !value.is_null())?;

    desired_object.insert("caps_snapshot".to_string(), existing_snapshot);
    scryer_codec::json::to_string(&desired_value).ok()
}

/// Whether a sync rewrite of a managed child changed anything besides its
/// write time.
fn managed_child_visibly_changed(before: &IndexerConfig, after: &IndexerConfig) -> bool {
    let mut after = after.clone();
    after.updated_at = before.updated_at;
    *before != after
}

/// A query budget is a positive count; `None` means the indexer has none.
/// A parent that syncs managed children never searches under its own rate
/// limit domain, so a budget there would pace nothing.
fn validate_max_queries_per_minute(
    value: Option<i64>,
    syncs_managed_children: bool,
) -> AppResult<Option<i64>> {
    match value {
        Some(budget) if budget < 1 => Err(AppError::validation_refused(crate::error_reasons::integration::MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE, "max queries per minute must be at least 1, or empty for no budget")),
        Some(_) if syncs_managed_children => Err(AppError::validation_refused(crate::error_reasons::integration::MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM, "max queries per minute is set on each managed indexer, not on the indexer that syncs them"
                )),
        other => Ok(other),
    }
}

fn validate_monthly_indexer_limit(value: Option<i64>, name: &str) -> AppResult<Option<i64>> {
    validate_indexer_usage_limit(
        value,
        name,
        crate::error_reasons::indexer_monthly_quota::CONFIGURATION_INVALID,
    )
}

fn validate_daily_indexer_limit(value: Option<i64>, name: &str) -> AppResult<Option<i64>> {
    validate_indexer_usage_limit(
        value,
        name,
        crate::error_reasons::indexer_daily_quota::CONFIGURATION_INVALID,
    )
}

fn validate_indexer_usage_limit(
    value: Option<i64>,
    name: &str,
    reason: &'static str,
) -> AppResult<Option<i64>> {
    match value {
        Some(limit) if limit < 1 => Err(AppError::validation_refused(
            reason,
            format!("{name} must be at least 1, or empty for no limit"),
        )),
        other => Ok(other),
    }
}

fn next_indexer_routing_priority(entries: &[IndexerRoutingSettingsEntry]) -> i32 {
    entries
        .iter()
        .map(|entry| entry.priority)
        .max()
        .unwrap_or(0)
        + 1
}
fn upsert_indexer_routing_entry(
    entries: &mut Vec<IndexerRoutingSettingsEntry>,
    indexer_id: &str,
    categories: Vec<String>,
) {
    // Capabilities seed new routes; existing categories (including an empty
    // selection), enabled state and priority belong to the operator.
    if entries.iter().any(|entry| entry.indexer_id == indexer_id) {
        return;
    }

    entries.push(IndexerRoutingSettingsEntry {
        indexer_id: indexer_id.to_string(),
        enabled: true,
        categories,
        priority: next_indexer_routing_priority(entries),
    });
}
fn parse_indexer_config_json(
    config_json: Option<&str>,
) -> AppResult<serde_json::Map<String, serde_json::Value>> {
    let raw = config_json.unwrap_or_default().trim();
    if raw.is_empty() {
        return Ok(serde_json::Map::new());
    }

    let parsed: serde_json::Value = scryer_codec::json::from_str(raw).map_err(|error| {
        AppError::validation_refused(
            crate::error_reasons::integration::INDEXER_CONFIG_INVALID,
            error.to_string(),
        )
    })?;
    parsed.as_object().cloned().ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::integration::INDEXER_CONFIG_JSON_INVALID,
            "indexer config_json must be a JSON object",
        )
    })
}
fn indexer_connection_url_field(
    fields: &[scryer_domain::ConfigFieldDef],
) -> AppResult<Option<&scryer_domain::ConfigFieldDef>> {
    let mut connection_fields = fields
        .iter()
        .filter(|field| field.role == Some(scryer_domain::ConfigFieldRole::ConnectionUrl));
    let Some(field) = connection_fields.next() else {
        return Ok(None);
    };
    if connection_fields.next().is_some() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS, "indexer provider declares multiple connection_url config fields"));
    }
    Ok(Some(field))
}
pub(crate) fn derive_indexer_base_url_from_config_fields(
    fields: &[scryer_domain::ConfigFieldDef],
    config_json: Option<&str>,
) -> AppResult<String> {
    let Some(field) = indexer_connection_url_field(fields)? else {
        return Ok(String::new());
    };
    let object = parse_indexer_config_json(config_json)?;
    let raw = object
        .get(&field.key)
        .and_then(config_value_to_string)
        .or_else(|| {
            field
                .default_value
                .as_deref()
                .map(str::trim)
                .map(str::to_string)
        })
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::integration::INDEXER_CONNECTION_URL_REQUIRED,
                "indexer connection URL is required",
            )
        })?;

    if (field.key.contains("feed") || field.key.contains("rss"))
        && let Some(origin) = extract_base_url_origin(&raw)
    {
        return Ok(origin);
    }

    Ok(raw)
}
/// Scheme-preserving origin for base-URL derivation (`https://host[:port]`).
/// Distinct from `extract_url_origin`, which was repurposed for display
/// labels and returns the bare host — a base URL must keep its scheme or it
/// fails downstream URL validation.
fn extract_base_url_origin(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let (scheme, remainder) = trimmed.split_once("://")?;
    if scheme.is_empty() {
        return None;
    }

    let authority = remainder.split(['/', '?', '#']).next()?.trim();
    if authority.is_empty() {
        return None;
    }

    Some(format!("{scheme}://{authority}"))
}
pub(crate) fn normalize_indexer_config_json(
    fields: &[scryer_domain::ConfigFieldDef],
    config_json: Option<&str>,
    persisted_config_json: Option<&str>,
) -> AppResult<String> {
    let connection_url_field = indexer_connection_url_field(fields)?;
    let option_supplies_connection_url = connection_url_field.is_some_and(|connection_field| {
        fields.iter().any(|field| {
            field
                .options
                .iter()
                .any(|option| option.config_overrides.contains_key(&connection_field.key))
        })
    });

    let mut object = parse_indexer_config_json(config_json)?;
    let persisted = parse_indexer_config_json(persisted_config_json)?;

    // Guidance fields are read-only text: whatever a client sends under their
    // keys is dropped, never saved, defaulted, or required.
    let value_fields = fields
        .iter()
        .filter(|field| field.field_type != scryer_domain::ConfigFieldType::Info)
        .cloned()
        .collect::<Vec<_>>();
    for field in fields
        .iter()
        .filter(|field| field.field_type == scryer_domain::ConfigFieldType::Info)
    {
        object.remove(&field.key);
    }
    let fields = value_fields.as_slice();

    for field in fields {
        if field.role == Some(scryer_domain::ConfigFieldRole::ConnectionUrl)
            && let Some(value) = object
                .get(&field.key)
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .map(str::to_string)
        {
            object.insert(field.key.clone(), serde_json::Value::String(value));
        }
        if field.field_type == scryer_domain::ConfigFieldType::Password {
            let masked = object
                .get(&field.key)
                .and_then(serde_json::Value::as_str)
                .is_some_and(|value| {
                    !value.trim().is_empty() && value.trim().chars().all(|c| c == '*')
                });
            if (masked || config_value_is_empty(object.get(&field.key)))
                && let Some(stored) = persisted.get(&field.key)
                && !config_value_is_empty(Some(stored))
            {
                object.insert(field.key.clone(), stored.clone());
            } else if masked {
                return Err(AppError::validation_refused(crate::error_reasons::integration::API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY, "API key appears to be a masked placeholder — enter the real key"));
            }
        }
    }

    for field in fields {
        if !object.contains_key(&field.key)
            && let Some(stored) = persisted.get(&field.key)
            && !config_value_is_empty(Some(stored))
        {
            object.insert(field.key.clone(), stored.clone());
        }
    }

    for field in fields {
        let Some(selected_value) = object.get(&field.key).and_then(serde_json::Value::as_str)
        else {
            continue;
        };
        let Some(selected_option) = field
            .options
            .iter()
            .find(|option| option.value == selected_value)
        else {
            continue;
        };
        for (key, value) in &selected_option.config_overrides {
            if fields.iter().any(|candidate| candidate.key == *key)
                && config_value_is_empty(object.get(key))
            {
                object.insert(key.clone(), serde_json::Value::String(value.clone()));
            }
        }
    }

    for field in fields {
        if config_value_is_empty(object.get(&field.key))
            && let Some(default_value) = field
                .default_value
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
        {
            object.insert(
                field.key.clone(),
                serde_json::Value::String(default_value.to_string()),
            );
        }

        // Requiredness is read through the shared evaluator rather than off
        // `required` alone: a field the form is hiding must not be demanded
        // here, or the operator is left with an error about a field they
        // cannot see.
        let value_of = |key: &str| object.get(key).and_then(serde_json::Value::as_str);
        if scryer_domain::config_field_is_required(field, value_of)
            && config_value_is_empty(object.get(&field.key))
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::FIELD_REQUIRED,
                format!("{} is required", field.label.trim()),
            ));
        }
    }

    if option_supplies_connection_url
        && let Some(connection_field) = connection_url_field
        && config_value_is_empty(object.get(&connection_field.key))
    {
        return Err(AppError::validation_refused(
            crate::error_reasons::integration::FIELD_REQUIRED,
            format!("{} is required", connection_field.label.trim()),
        ));
    }

    scryer_codec::json::to_string(&serde_json::Value::Object(object))
        .map_err(|error| AppError::Repository(error.to_string()))
}
impl AppUseCase {
    pub fn indexer_config_fields_for_provider_type(
        &self,
        provider_type: &str,
    ) -> AppResult<Vec<scryer_domain::ConfigFieldDef>> {
        let normalized = provider_type.trim().to_lowercase();
        let Some(provider) = self.services.integrations.plugin_provider.available() else {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::INDEXER_PROVIDER_UNAVAILABLE,
                "indexer provider is unavailable",
            ));
        };
        if !provider
            .available_provider_types()
            .into_iter()
            .any(|value| value == normalized)
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::INDEXER_PROVIDER_TYPE_UNSUPPORTED,
                format!("unsupported indexer provider type '{provider_type}'"),
            ));
        }

        let fields = provider.config_fields_for_provider(&normalized);
        indexer_connection_url_field(&fields)?;
        Ok(fields)
    }
}
impl AppUseCase {
    fn indexer_management_capabilities_for_provider_type(
        &self,
        provider_type: &str,
    ) -> scryer_domain::IndexerManagementCapabilities {
        self.services
            .integrations
            .plugin_provider
            .available()
            .map_or_default(|provider| provider.management_capabilities_for_provider(provider_type))
    }
}
impl AppUseCase {
    pub(crate) async fn fetch_caps_snapshot_json_for_config(
        &self,
        config: &IndexerConfig,
    ) -> AppResult<Option<String>> {
        if self
            .services
            .integrations
            .indexer_caps_refresher
            .available()
            .is_none()
        {
            return Ok(None);
        }
        // Only a direct Newznab indexer has its caps fetched by Scryer itself;
        // for every other kind the refresher sends nothing, so there is no
        // request to route.
        let proxy = if config.is_direct_nab() {
            self.assigned_indexer_proxy(config).await?
        } else {
            None
        };
        self.fetch_caps_snapshot_json_for_config_with_accounting(
            config,
            proxy.as_ref(),
            crate::IndexerAccountingContext::for_config(config).as_ref(),
        )
        .await
    }

    /// The proxy a stored indexer's own requests must travel through.
    ///
    /// Resolved the way the search client resolves it, so a caps fetch leaves
    /// by the same route as the indexer's searches: an assignment that points at
    /// a missing or disabled proxy is an error, never a reason to send the
    /// request directly.
    pub(crate) async fn assigned_indexer_proxy(
        &self,
        config: &IndexerConfig,
    ) -> AppResult<Option<scryer_domain::ProxyConfig>> {
        let Some(proxy_config_id) = config.proxy_config_id.as_deref() else {
            return Ok(None);
        };
        let proxy = self
            .services
            .integrations
            .proxy_configs
            .get_by_id(proxy_config_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::integration::PROXY_CONFIGURATION_NOT_FOUND,
                    "Proxy configuration was not found.",
                )
            })?;
        if !proxy.is_enabled {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::PROXY_DISABLED_INDEXER,
                "Proxy is disabled for this indexer.",
            ));
        }
        Ok(Some(proxy))
    }

    pub(crate) async fn fetch_caps_snapshot_json_for_config_with_accounting(
        &self,
        config: &IndexerConfig,
        proxy: Option<&scryer_domain::ProxyConfig>,
        accounting: Option<&crate::IndexerAccountingContext>,
    ) -> AppResult<Option<String>> {
        let Some(refresher) = self
            .services
            .integrations
            .indexer_caps_refresher
            .available()
        else {
            return Ok(None);
        };
        self.services
            .integrations
            .indexer_caps_cache
            .refresh(
                config,
                crate::integration::indexer_caps_cache::IndexerCapsRefreshContext {
                    configs: self.services.integrations.indexer_configs.as_ref(),
                    refresher: refresher.as_ref(),
                    proxy,
                    accounting,
                    intent: crate::SchedulerIntent::Maintenance,
                    now: self.runtime.environment.now(),
                },
            )
            .await
    }
}
impl AppUseCase {
    pub(crate) async fn prune_indexer_search_learning_best_effort(
        &self,
        indexer_id: &str,
        reason: &'static str,
    ) {
        if let Err(error) = self
            .services
            .integrations
            .indexer_client
            .prune_search_learning(indexer_id)
            .await
        {
            tracing::warn!(
                config_id = indexer_id,
                reason,
                error = %error,
                "failed to invalidate indexer search learning"
            );
        }
    }

    async fn record_caps_refresh_failure(&self, config: &IndexerConfig, error: &AppError) {
        let message = format!("Indexer capability refresh failed: {error}");
        match self
            .services
            .integrations
            .indexer_configs
            .set_last_error_if_unchanged(
                config,
                Some(message),
                Some(crate::error_reasons::indexer_caps::REFRESH_FAILED.to_string()),
            )
            .await
        {
            Ok(true) => {}
            Ok(false) => return,
            Err(record_error) => {
                tracing::warn!(config_id = %config.id, error = %record_error, "failed to persist indexer caps health error");
                return;
            }
        }
        if let Err(prune_error) = self
            .services
            .integrations
            .scope_indexer_coverage
            .prune_indexer(&config.id)
            .await
        {
            tracing::warn!(config_id = %config.id, error = %prune_error, "failed to invalidate coverage after caps refresh failure");
        }
        self.prune_indexer_search_learning_best_effort(&config.id, "caps_refresh_failure")
            .await;
    }
}
impl AppUseCase {
    pub async fn list_indexer_configs(
        &self,
        actor: &User,
        provider_filter: Option<String>,
    ) -> AppResult<Vec<IndexerConfig>> {
        let settings_permissions = scryer_domain::AppPermissionMask::from_permissions([
            scryer_domain::AppPermission::ManageSystemSettings,
            scryer_domain::AppPermission::ManageCatalogSettings,
        ]);
        if !self
            .has_any_app_permission(actor, settings_permissions)
            .await?
        {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::integration::ACTION_PERMISSION_DENIED,
                "You do not have permission to perform this action".to_string(),
            ));
        }
        self.services
            .integrations
            .indexer_configs
            .list(provider_filter.map(|provider| provider.trim().to_lowercase()))
            .await
    }
}
impl AppUseCase {
    /// The unattended caps pass (startup and daily). It is not an operator
    /// action, so it holds off every indexer that search dispatch is holding
    /// off: a caps request is a counted API hit, and a restart inside a quota
    /// backoff must not buy a send. Saving changed connection settings or testing an indexer is the
    /// operator's explicit retry, but fresh capabilities still need no fetch.
    pub async fn refresh_enabled_direct_nab_caps_snapshots(
        &self,
        actor: &User,
    ) -> AppResult<(u32, Vec<String>)> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let indexer_configs = &self.services.integrations.indexer_configs;
        let configs = indexer_configs.list(None).await?;
        // Without the persisted backoffs the pass cannot tell which indexers
        // may be contacted, so it fails rather than risk a send; every indexer
        // keeps its last known snapshot until the next pass.
        let system_backoffs = indexer_configs.list_system_backoffs().await?;
        let now = Utc::now();
        let mut refreshed = 0_u32;
        let mut failures = Vec::new();

        for config in configs {
            if !config.is_enabled
                || !config.is_direct_nab()
                || crate::integration::indexer_caps_cache::fresh_snapshot(&config, now).is_some()
            {
                continue;
            }
            if let Some(disabled_until) = config
                .disabled_until
                .into_iter()
                .chain(
                    system_backoffs
                        .get(&config.id)
                        .map(|backoff| backoff.disabled_until),
                )
                .filter(|until| *until > now)
                .max()
            {
                tracing::info!(
                    config_id = %config.id,
                    indexer = %config.name,
                    disabled_until = %disabled_until,
                    "skipping direct indexer caps refresh while the indexer is backed off"
                );
                continue;
            }

            match self.fetch_caps_snapshot_json_for_config(&config).await {
                Ok(Some(snapshot_json)) => {
                    let Some(updated) = indexer_configs.get_by_id(&config.id).await? else {
                        continue;
                    };
                    if crate::integration::indexer_caps_cache::connection_identity(&updated)
                        != crate::integration::indexer_caps_cache::connection_identity(&config)
                        || updated.caps_snapshot_json.as_deref() != Some(snapshot_json.as_str())
                    {
                        continue;
                    }
                    if crate::indexer_search_identity(&config, None)
                        != crate::indexer_search_identity(&updated, None)
                    {
                        self.prune_indexer_search_learning_best_effort(
                            &config.id,
                            "caps_snapshot_change",
                        )
                        .await;
                    }
                    if updated.last_error_code.as_deref()
                        == Some(crate::error_reasons::indexer_caps::REFRESH_FAILED)
                        && let Err(error) = self
                            .services
                            .integrations
                            .indexer_configs
                            .set_last_error_if_unchanged(&updated, None, None)
                            .await
                    {
                        tracing::warn!(config_id = %config.id, error = %error, "failed to clear recovered indexer caps error");
                    }
                    refreshed += 1;
                }
                Ok(None) => {}
                Err(error) => {
                    // A local monthly limit refused the request before it was
                    // sent. The indexer did not fail, so its health is left
                    // alone and nothing is written.
                    if !error.is_indexer_monthly_limit_refusal() {
                        self.record_caps_refresh_failure(&config, &error).await;
                    }
                    tracing::warn!(
                        config_id = %config.id,
                        provider_type = %config.provider_type,
                        error = %error,
                        "failed to refresh direct indexer caps snapshot"
                    );
                    failures.push(format!("{}: {}", config.name, error));
                }
            }
        }

        Ok((refreshed, failures))
    }
}
impl AppUseCase {
    pub async fn sync_enabled_prowlarr_indexers(
        &self,
        actor: &User,
    ) -> AppResult<ProwlarrSyncReport> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let parents = self
            .services
            .integrations
            .indexer_configs
            .list(Some("prowlarr".to_string()))
            .await?
            .into_iter()
            .filter(|config| config.managed_parent_config_id.is_none() && config.is_enabled)
            .collect::<Vec<_>>();

        let mut report = ProwlarrSyncReport::default();
        for parent in parents {
            match self.sync_indexer_config(actor, &parent.id).await {
                Ok(synced) => {
                    report.synced += 1;
                    report.changed += u32::from(synced.changed);
                }
                Err(error) => report.failures.push(format!("{}: {error}", parent.name)),
            }
        }

        Ok(report)
    }
}
impl AppUseCase {
    async fn validate_enabled_proxy_config_id_for_provider(
        &self,
        provider_type: &str,
        raw_id: &str,
    ) -> AppResult<String> {
        let id = raw_id.trim();
        if id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::PROXY_CONFIG_ID_REQUIRED,
                "proxy config id cannot be empty",
            ));
        }
        let config = self
            .services
            .integrations
            .proxy_configs
            .get_by_id(id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::integration::PROXY_CONFIGURATION_NOT_FOUND,
                    "Proxy configuration was not found.",
                )
            })?;
        if !config.is_enabled {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::PROXY_DISABLED_INDEXER,
                "Proxy is disabled for this indexer.",
            ));
        }
        // Prowlarr owns challenge handling for the indexers it fronts, so a
        // challenge solver can never sit in front of it. Transport and tunnel
        // proxies only carry bytes and remain allowed.
        if config.is_challenge_solver() && provider_type.trim().eq_ignore_ascii_case("prowlarr") {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS,
                "Prowlarr indexers cannot use challenge solvers; Prowlarr owns challenge handling.",
            ));
        }
        Ok(config.id)
    }
}
impl AppUseCase {
    pub async fn get_indexer_config(
        &self,
        actor: &User,
        config_id: &str,
    ) -> AppResult<Option<IndexerConfig>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.services
            .integrations
            .indexer_configs
            .get_by_id(config_id)
            .await
    }
}
impl AppUseCase {
    pub async fn create_indexer_config(
        &self,
        actor: &User,
        input: NewIndexerConfig,
    ) -> AppResult<IndexerConfig> {
        let config = self.prepare_indexer_config(actor, input).await?;
        self.save_prepared_indexer_config(actor, config).await
    }

    /// Validate and probe without changing persisted configuration or routing.
    pub(crate) async fn prepare_indexer_config(
        &self,
        actor: &User,
        input: NewIndexerConfig,
    ) -> AppResult<IndexerConfig> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::INDEXER_NAME_REQUIRED,
                "indexer name is required",
            ));
        }

        let provider_type = input.provider_type.trim().to_lowercase();
        if provider_type.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::PROVIDER_TYPE_REQUIRED,
                "provider type is required",
            ));
        }

        let fields = self
            .effective_indexer_config_fields(&provider_type, &[input.config_json.as_deref()])
            .await?;
        let management_capabilities =
            self.indexer_management_capabilities_for_provider_type(&provider_type);
        let max_queries_per_minute = validate_max_queries_per_minute(
            input.max_queries_per_minute,
            management_capabilities.supports_managed_children_sync,
        )?;
        let max_requests_per_month =
            validate_monthly_indexer_limit(input.max_requests_per_month, "monthly request limit")?;
        let max_grabs_per_month =
            validate_monthly_indexer_limit(input.max_grabs_per_month, "monthly grab limit")?;
        let max_requests_per_day =
            validate_daily_indexer_limit(input.max_requests_per_day, "daily request limit")?;
        let max_grabs_per_day =
            validate_daily_indexer_limit(input.max_grabs_per_day, "daily grab limit")?;
        let normalized_config_json =
            normalize_indexer_config_json(&fields, input.config_json.as_deref(), None)?;
        let base_url =
            derive_indexer_base_url_from_config_fields(&fields, Some(&normalized_config_json))?;
        let proxy_config_id = match input.proxy_config_id {
            Some(id) => Some(
                self.validate_enabled_proxy_config_id_for_provider(&provider_type, &id)
                    .await?,
            ),
            None => None,
        };
        let download_client_id = input
            .download_client_id
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty());
        self.services
            .integrations
            .plugin_provider
            .available()
            .ok_or_else(|| AppError::Repository("indexer provider not available".into()))?
            .validate_config_for_provider(&provider_type, &normalized_config_json)?;
        let caps_snapshot_json = if input.is_enabled {
            self.probe_indexer_connection(
                actor,
                &provider_type,
                Some(&normalized_config_json),
                None,
                Some(proxy_config_id.as_deref()),
            )
            .await?
            .caps_snapshot_json
        } else {
            None
        };

        let config = IndexerConfig {
            id: Id::new().0,
            name,
            provider_type,
            base_url,
            api_key_encrypted: None,
            rate_limit_seconds: input.rate_limit_seconds,
            rate_limit_burst: input.rate_limit_burst,
            max_queries_per_minute,
            max_requests_per_month,
            max_grabs_per_month,
            max_requests_per_day,
            max_grabs_per_day,
            disabled_until: None,
            is_enabled: input.is_enabled,
            enable_interactive_search: if management_capabilities.supports_managed_children_sync {
                false
            } else {
                input.enable_interactive_search
            },
            enable_auto_search: if management_capabilities.supports_managed_children_sync {
                false
            } else {
                input.enable_auto_search
            },
            proxy_config_id,
            download_client_id,
            seeding_profile_id: None,
            managed_parent_config_id: None,
            managed_child_key: None,
            managed_metadata_json: None,
            caps_snapshot_json,
            last_health_status: None,
            last_error_code: None,
            last_error_message: None,
            last_error_at: None,
            config_json: Some(normalized_config_json),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        if let Some(client_id) = config.download_client_id.as_deref() {
            let client = self
                .services
                .integrations
                .download_client_configs
                .get_by_id(client_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::integration::DOWNLOAD_CLIENT_CONFIG_NOT_FOUND,
                        format!("download client config '{client_id}' not found"),
                    )
                })?;
            self.validate_indexer_download_client_mapping(&config, &client)?;
        }
        Ok(config)
    }

    /// Commit a previously checked configuration and repair routing on retry.
    pub(crate) async fn save_prepared_indexer_config(
        &self,
        actor: &User,
        mut config: IndexerConfig,
    ) -> AppResult<IndexerConfig> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let proxy_assignment = if config.proxy_config_id.is_some() {
            Some(
                self.services
                    .integrations
                    .proxy_assignment_lock
                    .lock()
                    .await,
            )
        } else {
            None
        };
        if let Some(proxy_config_id) = config.proxy_config_id.clone() {
            config.proxy_config_id = Some(
                self.validate_enabled_proxy_config_id_for_provider(
                    &config.provider_type,
                    &proxy_config_id,
                )
                .await?,
            );
        }
        let created = match self
            .services
            .integrations
            .indexer_configs
            .get_by_id(&config.id)
            .await?
        {
            Some(existing) => existing,
            None => {
                self.services
                    .integrations
                    .indexer_configs
                    .create(config)
                    .await?
            }
        };
        drop(proxy_assignment);
        let management_capabilities =
            self.indexer_management_capabilities_for_provider_type(&created.provider_type);
        self.ensure_indexer_routing_entry_for_indexer(actor, &created.id)
            .await?;
        if management_capabilities.supports_managed_children_sync && created.is_enabled {
            self.queue_managed_indexer_sync(actor, &created.id);
        }
        self.publish_indexers_changed();
        Ok(created)
    }
}
impl AppUseCase {
    pub async fn update_indexer_config(
        &self,
        actor: &User,
        update: IndexerConfigUpdate,
    ) -> AppResult<IndexerConfig> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let config_id = update.id.trim();
        if config_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::INDEXER_CONFIG_ID_REQUIRED,
                "indexer config id is required",
            ));
        }
        if !update.has_changes() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::INDEXER_FIELD_REQUIRED,
                "at least one indexer field must be provided",
            ));
        }
        // A managed child owns its enabled flag, its search flags and its rate
        // limits locally; every other field comes from the parent sync.
        let mut changes_beyond_local = update.clone();
        changes_beyond_local.is_enabled = None;
        changes_beyond_local.enable_interactive_search = None;
        changes_beyond_local.enable_auto_search = None;
        changes_beyond_local.rate_limit_seconds = None;
        changes_beyond_local.rate_limit_burst = None;
        changes_beyond_local.max_queries_per_minute = None;
        changes_beyond_local.max_requests_per_month = None;
        changes_beyond_local.max_grabs_per_month = None;
        changes_beyond_local.max_requests_per_day = None;
        changes_beyond_local.max_grabs_per_day = None;
        let managed_local_only = !changes_beyond_local.has_changes();
        let managed_local_update = IndexerConfigUpdate {
            id: update.id.clone(),
            enable_interactive_search: update.enable_interactive_search,
            enable_auto_search: update.enable_auto_search,
            rate_limit_seconds: update.rate_limit_seconds,
            rate_limit_burst: update.rate_limit_burst,
            max_queries_per_minute: update
                .max_queries_per_minute
                .map(|budget| validate_max_queries_per_minute(budget, false))
                .transpose()?,
            max_requests_per_month: update
                .max_requests_per_month
                .map(|limit| validate_monthly_indexer_limit(limit, "monthly request limit"))
                .transpose()?,
            max_grabs_per_month: update
                .max_grabs_per_month
                .map(|limit| validate_monthly_indexer_limit(limit, "monthly grab limit"))
                .transpose()?,
            max_requests_per_day: update
                .max_requests_per_day
                .map(|limit| validate_daily_indexer_limit(limit, "daily request limit"))
                .transpose()?,
            max_grabs_per_day: update
                .max_grabs_per_day
                .map(|limit| validate_daily_indexer_limit(limit, "daily grab limit"))
                .transpose()?,
            ..Default::default()
        };

        let normalized_name = update.name.map(|value| value.trim().to_string());
        if normalized_name.as_ref().is_some_and(String::is_empty) {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::INDEXER_NAME_REQUIRED,
                "indexer name cannot be empty",
            ));
        }

        let normalized_provider = update
            .provider_type
            .map(|value| value.trim().to_lowercase());
        if normalized_provider.as_ref().is_some_and(String::is_empty) {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::PROVIDER_TYPE_REQUIRED,
                "provider type cannot be empty",
            ));
        }

        let existing = self
            .services
            .integrations
            .indexer_configs
            .get_by_id(config_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::integration::INDEXER_CONFIG_NOT_FOUND,
                    format!("indexer config '{config_id}' not found"),
                )
            })?;
        if existing.managed_parent_config_id.is_some() {
            if !managed_local_only {
                return Err(AppError::validation_refused(crate::error_reasons::integration::MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY, "managed child indexers are controlled by their parent sync and cannot be edited directly"
                        ));
            }
            let mut updated = existing.clone();
            if managed_local_update.has_changes() {
                updated = self
                    .services
                    .integrations
                    .indexer_configs
                    .update(managed_local_update)
                    .await?;
            }
            if let Some(requested_enabled) = update.is_enabled {
                return self
                    .set_managed_child_indexer_enabled(actor, &updated, requested_enabled)
                    .await;
            }
            self.publish_indexers_changed();
            return Ok(updated);
        }
        let effective_provider = normalized_provider
            .as_deref()
            .unwrap_or(existing.provider_type.as_str())
            .to_string();
        let normalized_download_client_id = update.download_client_id.clone().map(|value| {
            value
                .map(|id| id.trim().to_string())
                .filter(|id| !id.is_empty())
        });
        let same_provider_existing_json = existing
            .provider_type
            .trim()
            .eq_ignore_ascii_case(effective_provider.trim())
            .then_some(existing.config_json.as_deref())
            .flatten();
        let fields = self
            .effective_indexer_config_fields(
                &effective_provider,
                &[update.config_json.as_deref(), same_provider_existing_json],
            )
            .await?;
        let normalized_config_json = update
            .config_json
            .as_deref()
            .map(|raw| {
                let can_restore = crate::integration::indexer_connection::persisted_indexer_config_can_restore_secrets(
                    &fields, &effective_provider, &existing.provider_type, Some(raw), existing.config_json.as_deref(),
                );
                normalize_indexer_config_json(&fields, Some(raw),
                    if can_restore { existing.config_json.as_deref() } else { None })
            })
            .transpose()?;
        let normalized_base_url =
            if normalized_config_json.is_some() || normalized_provider.is_some() {
                let config_source = normalized_config_json
                    .as_deref()
                    .or(existing.config_json.as_deref());
                Some(derive_indexer_base_url_from_config_fields(
                    &fields,
                    config_source,
                )?)
            } else {
                None
            };
        let management_capabilities =
            self.indexer_management_capabilities_for_provider_type(&effective_provider);
        let max_queries_per_minute = validate_max_queries_per_minute(
            update
                .max_queries_per_minute
                .unwrap_or(existing.max_queries_per_minute),
            management_capabilities.supports_managed_children_sync,
        )?;
        let max_requests_per_month = validate_monthly_indexer_limit(
            update
                .max_requests_per_month
                .unwrap_or(existing.max_requests_per_month),
            "monthly request limit",
        )?;
        let max_grabs_per_month = validate_monthly_indexer_limit(
            update
                .max_grabs_per_month
                .unwrap_or(existing.max_grabs_per_month),
            "monthly grab limit",
        )?;
        let max_requests_per_day = validate_daily_indexer_limit(
            update
                .max_requests_per_day
                .unwrap_or(existing.max_requests_per_day),
            "daily request limit",
        )?;
        let max_grabs_per_day = validate_daily_indexer_limit(
            update.max_grabs_per_day.unwrap_or(existing.max_grabs_per_day),
            "daily grab limit",
        )?;
        // A provider switch to Prowlarr sheds a lingering challenge-solver
        // assignment; transport and tunnel proxies only carry bytes and stay.
        let existing_prowlarr_solver_assignment =
            if effective_provider.trim().eq_ignore_ascii_case("prowlarr")
                && let Some(existing_proxy_id) = existing.proxy_config_id.as_deref()
            {
                self.services
                    .integrations
                    .proxy_configs
                    .get_by_id(existing_proxy_id)
                    .await?
                    .is_some_and(|proxy| proxy.is_challenge_solver())
            } else {
                false
            };
        let mut normalized_proxy_config_id = match update.proxy_config_id.clone() {
            Some(Some(id)) => {
                if existing.managed_parent_config_id.is_some() {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::integration::MANAGED_INDEXERS_CANNOT_USE_PROXY,
                        "managed indexers cannot use a proxy; the managing application owns challenge solving",
                    ));
                }
                Some(Some(
                    self.validate_enabled_proxy_config_id_for_provider(&effective_provider, &id)
                        .await?,
                ))
            }
            Some(None) => Some(None),
            None if existing_prowlarr_solver_assignment => Some(None),
            None => None,
        };
        let should_sync_managed_children = management_capabilities.supports_managed_children_sync
            && updated_managed_parent_requires_sync(
                &existing,
                update.is_enabled,
                normalized_provider.is_some(),
                normalized_config_json.is_some(),
                normalized_proxy_config_id.is_some(),
            );

        let preview_config = IndexerConfig {
            id: existing.id.clone(),
            name: normalized_name
                .clone()
                .unwrap_or_else(|| existing.name.clone()),
            provider_type: normalized_provider
                .clone()
                .unwrap_or_else(|| existing.provider_type.clone()),
            base_url: normalized_base_url
                .clone()
                .unwrap_or_else(|| existing.base_url.clone()),
            api_key_encrypted: existing.api_key_encrypted.clone(),
            rate_limit_seconds: update.rate_limit_seconds.or(existing.rate_limit_seconds),
            rate_limit_burst: update.rate_limit_burst.or(existing.rate_limit_burst),
            max_queries_per_minute,
            max_requests_per_month,
            max_grabs_per_month,
            max_requests_per_day,
            max_grabs_per_day,
            disabled_until: existing.disabled_until,
            is_enabled: update.is_enabled.unwrap_or(existing.is_enabled),
            enable_interactive_search: if management_capabilities.supports_managed_children_sync {
                false
            } else {
                update
                    .enable_interactive_search
                    .unwrap_or(existing.enable_interactive_search)
            },
            enable_auto_search: if management_capabilities.supports_managed_children_sync {
                false
            } else {
                update
                    .enable_auto_search
                    .unwrap_or(existing.enable_auto_search)
            },
            proxy_config_id: normalized_proxy_config_id
                .clone()
                .unwrap_or_else(|| existing.proxy_config_id.clone()),
            download_client_id: normalized_download_client_id
                .clone()
                .unwrap_or_else(|| existing.download_client_id.clone()),
            seeding_profile_id: existing.seeding_profile_id.clone(),
            managed_parent_config_id: update
                .managed_parent_config_id
                .clone()
                .unwrap_or_else(|| existing.managed_parent_config_id.clone()),
            managed_child_key: update
                .managed_child_key
                .clone()
                .unwrap_or_else(|| existing.managed_child_key.clone()),
            managed_metadata_json: update
                .managed_metadata_json
                .clone()
                .unwrap_or_else(|| existing.managed_metadata_json.clone()),
            caps_snapshot_json: existing.caps_snapshot_json.clone(),
            last_health_status: existing.last_health_status.clone(),
            last_error_code: None,
            last_error_message: existing.last_error_message.clone(),
            last_error_at: existing.last_error_at,
            config_json: normalized_config_json
                .clone()
                .or_else(|| existing.config_json.clone()),
            created_at: existing.created_at,
            updated_at: existing.updated_at,
        };
        if (normalized_provider.is_some() || normalized_download_client_id.is_some())
            && let Some(client_id) = preview_config.download_client_id.as_deref()
        {
            let client = self
                .services
                .integrations
                .download_client_configs
                .get_by_id(client_id)
                .await?
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::error_reasons::integration::MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS,
                        format!("mapped download client '{client_id}' no longer exists"),
                    )
                })?;
            self.validate_indexer_download_client_mapping(&preview_config, &client)?;
        }
        let mut normalized_existing = existing.clone();
        let mut normalized_preview = preview_config.clone();
        if let Ok(config) =
            normalize_indexer_config_json(&fields, preview_config.config_json.as_deref(), None)
        {
            normalized_preview.config_json = Some(config);
        }
        if existing.provider_type == effective_provider
            && let Ok(config) =
                normalize_indexer_config_json(&fields, existing.config_json.as_deref(), None)
        {
            normalized_existing.config_json = Some(config);
        }
        let connection_changed =
            crate::integration::indexer_caps_cache::connection_identity(&normalized_existing)
                != crate::integration::indexer_caps_cache::connection_identity(&normalized_preview);
        if connection_changed {
            self.services
                .integrations
                .plugin_provider
                .available()
                .ok_or_else(|| AppError::Repository("indexer provider not available".into()))?
                .validate_config_for_provider(
                    &effective_provider,
                    preview_config.config_json.as_deref().unwrap_or("{}"),
                )?;
        }
        // Re-enabling is a "try again" even with an unchanged connection: the
        // indexer may have been disabled while failing, so probe it, refresh
        // its caps and clear the stale backoff/health below.
        let enabling = preview_config.is_enabled && !existing.is_enabled;
        let should_validate_connection =
            preview_config.is_enabled && (connection_changed || enabling);
        let caps_snapshot_update = if should_validate_connection {
            Some(
                self.probe_indexer_connection(
                    actor,
                    &effective_provider,
                    preview_config.config_json.as_deref(),
                    Some(&existing.id),
                    Some(preview_config.proxy_config_id.as_deref()),
                )
                .await?
                .caps_snapshot_json,
            )
        } else if connection_changed {
            Some(None)
        } else {
            None
        };

        let proxy_assignment = self
            .services
            .integrations
            .proxy_assignment_lock
            .lock()
            .await;
        let proxy_config_id_to_validate = match normalized_proxy_config_id.as_ref() {
            Some(Some(proxy_config_id)) => Some(proxy_config_id.as_str()),
            Some(None) => None,
            None if update.is_enabled == Some(true) && !existing.is_enabled => {
                existing.proxy_config_id.as_deref()
            }
            None => None,
        };
        if let Some(proxy_config_id) = proxy_config_id_to_validate {
            let validated_proxy_config_id = self
                .validate_enabled_proxy_config_id_for_provider(&effective_provider, proxy_config_id)
                .await?;
            if normalized_proxy_config_id.is_some() {
                normalized_proxy_config_id = Some(Some(validated_proxy_config_id));
            }
        }
        let mut updated = self
            .services
            .integrations
            .indexer_configs
            .update_if_unchanged(
                IndexerConfigUpdate {
                    id: config_id.to_string(),
                    name: normalized_name,
                    provider_type: normalized_provider,
                    derived_base_url: normalized_base_url,
                    rate_limit_seconds: update.rate_limit_seconds,
                    rate_limit_burst: update.rate_limit_burst,
                    max_queries_per_minute: update.max_queries_per_minute,
                    max_requests_per_month: update.max_requests_per_month,
                    max_grabs_per_month: update.max_grabs_per_month,
                    max_requests_per_day: update.max_requests_per_day,
                    max_grabs_per_day: update.max_grabs_per_day,
                    is_enabled: update.is_enabled,
                    enable_interactive_search: if management_capabilities
                        .supports_managed_children_sync
                    {
                        Some(false)
                    } else {
                        update.enable_interactive_search
                    },
                    enable_auto_search: if management_capabilities.supports_managed_children_sync {
                        Some(false)
                    } else {
                        update.enable_auto_search
                    },
                    proxy_config_id: normalized_proxy_config_id,
                    download_client_id: normalized_download_client_id,
                    seeding_profile_id: None,
                    managed_parent_config_id: update.managed_parent_config_id,
                    managed_child_key: update.managed_child_key,
                    managed_metadata_json: update.managed_metadata_json,
                    caps_snapshot_json: caps_snapshot_update,
                    config_json: normalized_config_json,
                },
                existing.updated_at,
            )
            .await?;
        drop(proxy_assignment);
        if crate::indexer_search_identity(&existing, None)
            != crate::indexer_search_identity(&updated, None)
        {
            self.prune_indexer_search_learning_best_effort(
                &updated.id,
                "search_relevant_config_change",
            )
            .await;
        }
        if should_validate_connection {
            let indexer_configs = &self.services.integrations.indexer_configs;
            let mut observed_health = existing.clone();
            observed_health.updated_at = updated.updated_at;
            if indexer_configs
                .set_last_error_if_unchanged(&observed_health, None, None)
                .await?
            {
                // A save that just passed validation is the operator's "try again":
                // drop the persisted system backoff and its in-memory mirror so the
                // next search dispatches to this indexer instead of skipping it.
                indexer_configs.clear_system_backoff(&updated.id).await?;
                updated.disabled_until = None;
                self.services
                    .integrations
                    .indexer_client
                    .reset_indexer_backoff(&updated.id)
                    .await;
            }
        }
        if should_sync_managed_children {
            if updated.is_enabled {
                self.queue_managed_indexer_sync(actor, &updated.id);
            } else if existing.is_enabled != updated.is_enabled
                && let Err(error) = self
                    .set_managed_child_indexers_enabled_state(&updated.id, false)
                    .await
            {
                self.publish_indexers_changed();
                return Err(error);
            }
        }
        self.publish_indexers_changed();
        Ok(updated)
    }
}
impl AppUseCase {
    pub async fn delete_indexer_config(&self, actor: &User, config_id: &str) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.delete_indexer_config_tree(config_id, false, "admin_graphql", Some(actor.id.clone()))
            .await?;
        Ok(())
    }

    pub(crate) async fn delete_indexer_config_tree(
        &self,
        config_id: &str,
        allow_managed_child: bool,
        source: &str,
        updated_by_user_id: Option<String>,
    ) -> AppResult<Vec<String>> {
        let config_id = config_id.trim();
        let config = self
            .services
            .integrations
            .indexer_configs
            .get_by_id(config_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::integration::INDEXER_CONFIG_NOT_FOUND,
                    format!("indexer config '{config_id}' not found"),
                )
            })?;
        if config.managed_parent_config_id.is_some() && !allow_managed_child {
            return Err(AppError::validation_refused(crate::error_reasons::integration::MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC, "managed child indexers are controlled by their parent sync"));
        }

        let configs = self
            .services
            .integrations
            .indexer_configs
            .list(None)
            .await?;
        let mut deletion_layers = vec![vec![config.id.clone()]];
        loop {
            let parent_ids = deletion_layers.last().expect("deletion tree has a root");
            let next_layer = configs
                .iter()
                .filter(|candidate| {
                    candidate
                        .managed_parent_config_id
                        .as_ref()
                        .is_some_and(|parent_id| parent_ids.contains(parent_id))
                })
                .map(|candidate| candidate.id.clone())
                .collect::<Vec<_>>();
            if next_layer.is_empty() {
                break;
            }
            deletion_layers.push(next_layer);
        }

        let deleted_ids = deletion_layers
            .iter()
            .rev()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
        let (root_id, descendant_ids) = deleted_ids
            .split_last()
            .expect("deletion tree always contains its root");
        for id in descendant_ids {
            self.services
                .integrations
                .indexer_configs
                .delete(id)
                .await?;
        }
        self.remove_indexer_routing_entries_internal(&deleted_ids, source, updated_by_user_id)
            .await?;
        self.services
            .integrations
            .indexer_configs
            .delete(root_id)
            .await?;
        // A deleted indexer's blocklist rows can never match again -- the key
        // carries its id -- but they would still render in the UI as blocks the
        // operator cannot reason about. Managed children churn ids on re-sync,
        // so this is the path that keeps that from accumulating.
        for id in &deleted_ids {
            if let Err(error) = self
                .services
                .workflow
                .blocklist_repo
                .delete_for_indexer(id)
                .await
            {
                tracing::warn!(
                    config_id = %id,
                    error = %error,
                    "failed to drop blocklist entries for deleted indexer"
                );
            }
        }
        self.publish_indexers_changed();
        Ok(deleted_ids)
    }

    pub async fn reconcile_orphaned_managed_indexer_configs(&self) -> AppResult<u32> {
        let configs = self
            .services
            .integrations
            .indexer_configs
            .list(None)
            .await?;
        let known_ids = configs
            .iter()
            .map(|config| config.id.as_str())
            .collect::<Vec<_>>();
        let mut orphan_ids = configs
            .iter()
            .filter_map(|config| {
                let parent_id = config.managed_parent_config_id.as_deref()?;
                (!known_ids.contains(&parent_id)).then(|| config.id.clone())
            })
            .collect::<Vec<_>>();

        loop {
            let mut added = false;
            for config in &configs {
                if orphan_ids.contains(&config.id) {
                    continue;
                }
                if config
                    .managed_parent_config_id
                    .as_ref()
                    .is_some_and(|parent_id| orphan_ids.contains(parent_id))
                {
                    orphan_ids.push(config.id.clone());
                    added = true;
                }
            }
            if !added {
                break;
            }
        }

        self.remove_indexer_routing_entries_internal(&orphan_ids, "startup_orphan_reconcile", None)
            .await?;
        for orphan_id in orphan_ids.iter().rev() {
            self.services
                .integrations
                .indexer_configs
                .delete(orphan_id)
                .await?;
        }
        if !orphan_ids.is_empty() {
            tracing::info!(
                deleted = orphan_ids.len(),
                "removed orphaned managed indexer configs"
            );
            self.publish_indexers_changed();
        }
        Ok(orphan_ids.len() as u32)
    }
}
impl AppUseCase {
    pub async fn sync_indexer_config(
        &self,
        actor: &User,
        config_id: &str,
    ) -> AppResult<IndexerConfigSyncResult> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let config_id = config_id.trim();
        if config_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::INDEXER_CONFIG_ID_REQUIRED,
                "indexer config id is required",
            ));
        }

        let _sync_guard = self
            .runtime
            .integrations
            .managed_indexer_sync_lock
            .clone()
            .lock_owned()
            .await;
        let mut indexers_changed = false;
        macro_rules! try_sync_step {
            ($expr:expr) => {
                match $expr {
                    Ok(value) => value,
                    Err(error) => {
                        if indexers_changed {
                            self.publish_indexers_changed();
                        }
                        return Err(error);
                    }
                }
            };
        }

        let parent = self
            .services
            .integrations
            .indexer_configs
            .get_by_id(config_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::integration::INDEXER_CONFIG_NOT_FOUND,
                    format!("indexer config '{config_id}' not found"),
                )
            })?;
        if parent.managed_parent_config_id.is_some() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY,
                "managed child indexers cannot be synced directly",
            ));
        }

        let provider = self
            .services
            .integrations
            .plugin_provider
            .available()
            .ok_or_else(|| AppError::Repository("indexer provider not available".into()))?;
        let management_capabilities =
            provider.management_capabilities_for_provider(&parent.provider_type);
        if !management_capabilities.supports_managed_children_sync {
            return Err(AppError::validation_refused(crate::error_reasons::integration::PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC, format!(
                "provider type '{}' does not support managed child sync",
                parent.provider_type
            )));
        }

        let parent = if parent.enable_interactive_search || parent.enable_auto_search {
            let updated = self
                .services
                .integrations
                .indexer_configs
                .update(IndexerConfigUpdate {
                    id: parent.id.clone(),
                    enable_interactive_search: Some(false),
                    enable_auto_search: Some(false),
                    ..Default::default()
                })
                .await?;
            indexers_changed = true;
            updated
        } else {
            parent
        };

        let client = try_sync_step!(provider.management_client_for_provider(&parent).ok_or_else(
            || {
                AppError::validation_refused(crate::error_reasons::integration::NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE, format!(
                    "no indexer management client available for provider type '{}'",
                    parent.provider_type
                ))
            }
        ));

        let plan = try_sync_step!(client.plan_sync(&parent.id).await);
        let desired_children =
            try_sync_step!(self.prepare_managed_indexer_sync_plan(&parent, plan).await);
        let existing_children =
            try_sync_step!(self.services.integrations.indexer_configs.list(None).await)
                .into_iter()
                .filter(|candidate| {
                    candidate.managed_parent_config_id.as_deref() == Some(parent.id.as_str())
                })
                .collect::<Vec<_>>();
        let mut existing_by_key = existing_children
            .into_iter()
            .filter_map(|candidate| {
                candidate
                    .managed_child_key
                    .clone()
                    .map(|child_key| (child_key, candidate))
            })
            .collect::<HashMap<_, _>>();
        let mut routing_by_scope = try_sync_step!(self.load_indexer_routing_by_scope(actor).await);
        let previous_routing_by_scope = routing_by_scope.clone();
        let mut result = IndexerConfigSyncResult {
            parent_config_id: parent.id.clone(),
            ..Default::default()
        };
        let managed_rate_limit_seconds = parent
            .provider_type
            .eq_ignore_ascii_case("prowlarr")
            .then_some(PROWLARR_MANAGED_CHILD_RATE_LIMIT_SECONDS);

        for desired in desired_children {
            if let Some(existing) = existing_by_key.remove(&desired.child_key) {
                let locally_disabled = managed_child_is_locally_disabled(
                    parent.managed_metadata_json.as_deref(),
                    &desired.child_key,
                );
                let managed_metadata_json = merge_managed_child_metadata(
                    existing.managed_metadata_json.as_deref(),
                    desired.managed_metadata_json.as_deref(),
                )
                .or_else(|| desired.managed_metadata_json.clone());
                let updated = try_sync_step!(
                    self.services
                        .integrations
                        .indexer_configs
                        .update(IndexerConfigUpdate {
                            id: existing.id.clone(),
                            name: Some(desired.name.clone()),
                            provider_type: Some(desired.provider_type.clone()),
                            derived_base_url: Some(desired.base_url.clone()),
                            rate_limit_seconds: if existing.rate_limit_seconds.is_none() {
                                managed_rate_limit_seconds
                            } else {
                                None
                            },
                            rate_limit_burst: None,
                            max_queries_per_minute: None,
                            max_requests_per_month: None,
                            max_grabs_per_month: None,
                            max_requests_per_day: None,
                            max_grabs_per_day: None,
                            is_enabled: Some(desired.is_enabled && !locally_disabled),
                            // The parent's sync profile seeds a child's search
                            // flags at creation; afterwards the operator owns
                            // them here, like the rate limit, and a sync must
                            // not undo that choice.
                            enable_interactive_search: None,
                            enable_auto_search: None,
                            proxy_config_id: Some(parent.proxy_config_id.clone()),
                            download_client_id: None,
                            seeding_profile_id: None,
                            managed_parent_config_id: Some(Some(parent.id.clone())),
                            managed_child_key: Some(Some(desired.child_key.clone())),
                            managed_metadata_json: Some(managed_metadata_json),
                            // Sync plans no longer fetch caps, so a plan without a
                            // snapshot must not clear the stored one — the background
                            // enrichment pass owns caps_snapshot_json refreshes.
                            caps_snapshot_json: desired.caps_snapshot_json.clone().map(Some),
                            config_json: Some(desired.config_json.clone()),
                        })
                        .await
                );
                // Capabilities fetched over the old connection stay usable but
                // become due, so the caps pass that follows this sync refetches
                // them instead of waiting out their week.
                let updated = match updated.caps_snapshot_json.as_deref().filter(|_| {
                    crate::integration::indexer_caps_cache::connection_identity(&existing)
                        != crate::integration::indexer_caps_cache::connection_identity(&updated)
                }) {
                    Some(snapshot) => {
                        match crate::integration::indexer_caps_cache::mark_snapshot_stale(snapshot)
                        {
                            Some(stale) => try_sync_step!(
                                self.services
                                    .integrations
                                    .indexer_configs
                                    .update(IndexerConfigUpdate {
                                        id: updated.id.clone(),
                                        caps_snapshot_json: Some(Some(stale)),
                                        ..Default::default()
                                    })
                                    .await
                            ),
                            None => updated,
                        }
                    }
                    None => updated,
                };
                if crate::indexer_search_identity(&existing, None)
                    != crate::indexer_search_identity(&updated, None)
                {
                    self.prune_indexer_search_learning_best_effort(
                        &updated.id,
                        "managed_indexer_search_change",
                    )
                    .await;
                }
                if managed_child_visibly_changed(&existing, &updated) {
                    indexers_changed = true;
                }
                apply_managed_child_routing(
                    &mut routing_by_scope,
                    &updated.id,
                    &desired.routing_by_scope,
                );
                result.updated_ids.push(updated.id);
            } else {
                let created = try_sync_step!(
                    self.services
                        .integrations
                        .indexer_configs
                        .create(IndexerConfig {
                            id: Id::new().0,
                            name: desired.name.clone(),
                            provider_type: desired.provider_type.clone(),
                            base_url: desired.base_url.clone(),
                            api_key_encrypted: None,
                            rate_limit_seconds: managed_rate_limit_seconds,
                            rate_limit_burst: None,
                            max_queries_per_minute: None,
                            max_requests_per_month: None,
                            max_grabs_per_month: None,
                            max_requests_per_day: None,
                            max_grabs_per_day: None,
                            disabled_until: None,
                            is_enabled: desired.is_enabled
                                && !managed_child_is_locally_disabled(
                                    parent.managed_metadata_json.as_deref(),
                                    &desired.child_key,
                                ),
                            enable_interactive_search: desired.enable_interactive_search,
                            enable_auto_search: desired.enable_auto_search,
                            proxy_config_id: parent.proxy_config_id.clone(),
                            download_client_id: None,
                            seeding_profile_id: None,
                            managed_parent_config_id: Some(parent.id.clone()),
                            managed_child_key: Some(desired.child_key.clone()),
                            managed_metadata_json: desired.managed_metadata_json.clone(),
                            caps_snapshot_json: desired.caps_snapshot_json.clone(),
                            last_health_status: None,
                            last_error_code: None,
                            last_error_message: None,
                            last_error_at: None,
                            config_json: Some(desired.config_json.clone()),
                            created_at: Utc::now(),
                            updated_at: Utc::now(),
                        })
                        .await
                );
                indexers_changed = true;
                apply_managed_child_routing(
                    &mut routing_by_scope,
                    &created.id,
                    &desired.routing_by_scope,
                );
                result.created_ids.push(created.id);
            }
        }

        for (_, obsolete) in existing_by_key {
            try_sync_step!(
                self.services
                    .integrations
                    .indexer_configs
                    .delete(&obsolete.id)
                    .await
            );
            indexers_changed = true;
            remove_indexer_routing_entries(&mut routing_by_scope, &obsolete.id);
            result.deleted_ids.push(obsolete.id);
        }

        routing_by_scope
            .retain(|scope, entries| previous_routing_by_scope.get(scope) != Some(entries));
        if !routing_by_scope.is_empty() {
            indexers_changed = true;
        }
        try_sync_step!(
            self.save_indexer_routing_by_scope(actor, routing_by_scope)
                .await
        );
        if indexers_changed {
            self.publish_indexers_changed();
        }
        self.queue_managed_indexer_enrichment(actor, &parent.id);
        result.changed = indexers_changed;
        Ok(result)
    }
}
impl AppUseCase {
    async fn set_managed_child_indexer_enabled(
        &self,
        actor: &User,
        child: &IndexerConfig,
        requested_enabled: bool,
    ) -> AppResult<IndexerConfig> {
        let child_id = child.id.clone();
        let (updated, parent_id) = self
            .set_managed_child_local_disable(&child_id, !requested_enabled)
            .await?;

        if !requested_enabled {
            self.publish_indexers_changed();
            return Ok(updated);
        }

        if let Err(error) = self.sync_indexer_config(actor, &parent_id).await {
            if let Err(restore_error) = self.set_managed_child_local_disable(&child_id, true).await
            {
                tracing::error!(
                    child_id = %child_id,
                    error = %restore_error,
                    "failed to restore managed child local disable after sync failure"
                );
            } else {
                self.publish_indexers_changed();
            }
            return Err(error);
        }
        self.services
            .integrations
            .indexer_configs
            .get_by_id(&child_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::integration::INDEXER_CONFIG_NOT_FOUND,
                    format!("indexer config '{child_id}' not found"),
                )
            })
    }

    async fn set_managed_child_local_disable(
        &self,
        child_id: &str,
        locally_disabled: bool,
    ) -> AppResult<(IndexerConfig, String)> {
        let child_id = child_id.to_string();
        let (updated, parent_id) = {
            let _sync_guard = self
                .runtime
                .integrations
                .managed_indexer_sync_lock
                .clone()
                .lock_owned()
                .await;
            let current = self
                .services
                .integrations
                .indexer_configs
                .get_by_id(&child_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::integration::INDEXER_CONFIG_NOT_FOUND,
                        format!("indexer config '{child_id}' not found"),
                    )
                })?;
            let parent_id = current.managed_parent_config_id.clone().ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::integration::MANAGED_CHILD_INDEXER_REQUIRES_PARENT,
                    "managed child indexer requires a parent",
                )
            })?;
            let child_key = current.managed_child_key.as_deref().ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::integration::MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY,
                    "managed child indexer requires a child key",
                )
            })?;
            let parent = self
                .services
                .integrations
                .indexer_configs
                .get_by_id(&parent_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::integration::INDEXER_CONFIG_NOT_FOUND,
                        format!("indexer config '{parent_id}' not found"),
                    )
                })?;
            let metadata = with_managed_child_local_disable(
                parent.managed_metadata_json.as_deref(),
                child_key,
                locally_disabled,
            )?;
            self.services
                .integrations
                .indexer_configs
                .update(IndexerConfigUpdate {
                    id: parent_id.clone(),
                    managed_metadata_json: Some(metadata),
                    ..Default::default()
                })
                .await?;
            let updated = self
                .services
                .integrations
                .indexer_configs
                .update(IndexerConfigUpdate {
                    id: child_id.clone(),
                    is_enabled: Some(false),
                    ..Default::default()
                })
                .await?;
            (updated, parent_id)
        };
        Ok((updated, parent_id))
    }

    async fn set_managed_child_indexers_enabled_state(
        &self,
        parent_config_id: &str,
        is_enabled: bool,
    ) -> AppResult<()> {
        let children = self
            .services
            .integrations
            .indexer_configs
            .list(None)
            .await?
            .into_iter()
            .filter(|candidate| {
                candidate.managed_parent_config_id.as_deref() == Some(parent_config_id)
                    && candidate.is_enabled != is_enabled
            })
            .collect::<Vec<_>>();

        for child in children {
            self.services
                .integrations
                .indexer_configs
                .update(IndexerConfigUpdate {
                    id: child.id,
                    is_enabled: Some(is_enabled),
                    ..Default::default()
                })
                .await?;
        }

        Ok(())
    }
}
impl AppUseCase {
    async fn load_indexer_routing_by_scope(
        &self,
        actor: &User,
    ) -> AppResult<HashMap<String, Vec<IndexerRoutingSettingsEntry>>> {
        let mut routing_by_scope = HashMap::new();
        for scope_id in managed_indexer_scope_ids() {
            routing_by_scope.insert(
                scope_id.to_string(),
                self.get_indexer_routing(actor, scope_id).await?,
            );
        }
        Ok(routing_by_scope)
    }
}
impl AppUseCase {
    async fn save_indexer_routing_by_scope(
        &self,
        actor: &User,
        mut routing_by_scope: HashMap<String, Vec<IndexerRoutingSettingsEntry>>,
    ) -> AppResult<()> {
        for scope_id in managed_indexer_scope_ids() {
            let Some(entries) = routing_by_scope.remove(scope_id) else {
                continue;
            };
            self.update_indexer_routing_without_sync_lock(actor, scope_id, entries)
                .await?;
        }
        Ok(())
    }
}
fn updated_managed_parent_requires_sync(
    existing: &IndexerConfig,
    updated_enabled_state: Option<bool>,
    provider_changed: bool,
    config_changed: bool,
    proxy_changed: bool,
) -> bool {
    if !existing.is_enabled && !matches!(updated_enabled_state, Some(true)) {
        return false;
    }

    provider_changed
        || config_changed
        || proxy_changed
        || (matches!(updated_enabled_state, Some(true)) && !existing.is_enabled)
        || (matches!(updated_enabled_state, Some(false)) && existing.is_enabled)
}
fn merge_tracked_download_background_work_state(
    tracked: &mut crate::tracked_downloads::TrackedDownload,
    finished: crate::tracked_downloads::TrackedDownload,
) {
    tracked.merge_background_work_state_from(finished);
}

fn protocol_families_from_capabilities(
    capabilities: &scryer_domain::IndexerProviderCapabilities,
) -> Option<Vec<&'static str>> {
    let mut families = Vec::new();
    for protocol in &capabilities.protocols {
        match protocol {
            scryer_domain::IndexerProtocolCapability::Usenet => families.push("usenet"),
            scryer_domain::IndexerProtocolCapability::Torrent => families.push("torrent"),
            scryer_domain::IndexerProtocolCapability::Http => families.push("http"),
            scryer_domain::IndexerProtocolCapability::Mixed => {
                families.push("usenet");
                families.push("torrent");
            }
            scryer_domain::IndexerProtocolCapability::Unknown => return None,
        }
    }
    families.sort_unstable();
    families.dedup();
    (!families.is_empty()).then_some(families)
}

fn download_client_supports_protocol_families(
    client_type: &str,
    plugin_provider: Option<&Arc<dyn DownloadClientPluginProvider>>,
    required_families: &[&str],
    indexer_http: Option<&scryer_domain::IndexerHttpCapabilities>,
) -> bool {
    let accepted_inputs = crate::accepted_inputs_for_client(client_type, plugin_provider);
    let supports_usenet = accepted_inputs.iter().any(|input| {
        matches!(
            input,
            DownloadSourceKind::NzbFile | DownloadSourceKind::NzbUrl
        )
    });
    let supports_torrent = accepted_inputs.iter().any(|input| {
        matches!(
            input,
            DownloadSourceKind::TorrentFile | DownloadSourceKind::MagnetUri
        )
    });
    let supports_http = accepted_inputs
        .iter()
        .any(|input| matches!(input, DownloadSourceKind::HttpResource))
        && download_client_supports_http_transports(
            crate::http_capabilities_for_client(client_type, plugin_provider).as_ref(),
            indexer_http,
        );
    required_families.iter().all(|family| match *family {
        "usenet" => supports_usenet,
        "torrent" => supports_torrent,
        "http" => supports_http,
        _ => false,
    })
}

/// Within the `http` family, a client is usable for an indexer only when
/// some transport the indexer may emit is one the client declared. A client
/// without an `http` capability block cannot take any HTTP release.
fn download_client_supports_http_transports(
    client_http: Option<&scryer_domain::DownloadClientHttpCapabilities>,
    indexer_http: Option<&scryer_domain::IndexerHttpCapabilities>,
) -> bool {
    let default_indexer_http = scryer_domain::IndexerHttpCapabilities::default();
    let indexer_http = indexer_http.unwrap_or(&default_indexer_http);
    client_http.is_some_and(|client_http| client_http.accepts_indexer(indexer_http))
}

impl AppUseCase {
    fn indexer_download_mapping_families(&self, provider_type: &str) -> Option<Vec<&'static str>> {
        let capabilities = self
            .services
            .integrations
            .plugin_provider
            .available()?
            .capabilities_for_provider(provider_type);
        protocol_families_from_capabilities(&capabilities)
    }

    fn indexer_http_capabilities(
        &self,
        provider_type: &str,
    ) -> Option<scryer_domain::IndexerHttpCapabilities> {
        self.services
            .integrations
            .plugin_provider
            .available()?
            .capabilities_for_provider(provider_type)
            .http
    }

    fn indexer_download_client_provider_compatibility(
        &self,
        provider_type: &str,
        is_managed_child: bool,
        clients: &[scryer_domain::DownloadClientConfig],
        plugin_provider: Option<&Arc<dyn DownloadClientPluginProvider>>,
    ) -> IndexerDownloadClientProviderCompatibility {
        let families = if provider_type.eq_ignore_ascii_case("prowlarr") && !is_managed_child {
            None
        } else {
            self.indexer_download_mapping_families(provider_type)
        };
        let indexer_http = self.indexer_http_capabilities(provider_type);
        let compatible_client_ids = families
            .as_ref()
            .map_or_default(|required_families| {
                clients
                    .iter()
                    .filter(|client| {
                        download_client_supports_protocol_families(
                            &client.client_type,
                            plugin_provider,
                            required_families,
                            indexer_http.as_ref(),
                        )
                    })
                    .map(|client| client.id.clone())
                    .collect()
            });
        IndexerDownloadClientProviderCompatibility {
            provider_type: provider_type.to_string(),
            protocol_families: families
                .clone()
                .unwrap_or_default()
                .into_iter()
                .map(str::to_string)
                .collect(),
            supports_mapping: families.is_some(),
            compatible_client_ids,
        }
    }

    pub(crate) fn validate_indexer_download_client_mapping(
        &self,
        indexer: &IndexerConfig,
        client: &scryer_domain::DownloadClientConfig,
    ) -> AppResult<()> {
        if indexer.provider_type.eq_ignore_ascii_case("prowlarr")
            && indexer.managed_parent_config_id.is_none()
        {
            return Err(AppError::validation_refused(crate::error_reasons::integration::PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT, "Prowlarr management parents cannot be mapped to a download client"));
        }

        let required_families = self
            .indexer_download_mapping_families(&indexer.provider_type)
            .ok_or_else(|| {
                AppError::validation_refused(crate::error_reasons::integration::INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY, format!(
                    "indexer provider '{}' does not declare a supported protocol family",
                    indexer.provider_type
                ))
            })?;
        let plugin_provider = self
            .services
            .integrations
            .download_client_plugin_provider
            .available();
        let indexer_http = self.indexer_http_capabilities(&indexer.provider_type);
        if !download_client_supports_protocol_families(
            &client.client_type,
            plugin_provider,
            &required_families,
            indexer_http.as_ref(),
        ) {
            return Err(AppError::validation_refused(crate::error_reasons::integration::DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER, format!(
                "download client '{}' does not support all protocol families required by indexer '{}'",
                client.name, indexer.name
            )));
        }
        Ok(())
    }

    pub async fn set_indexer_download_client_mapping(
        &self,
        actor: &User,
        indexer_id: &str,
        download_client_id: Option<&str>,
    ) -> AppResult<IndexerConfig> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let indexer_id = indexer_id.trim();
        if indexer_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::INDEXER_ID_REQUIRED,
                "indexer id is required",
            ));
        }
        let normalized_client_id = download_client_id
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let existing = self
            .services
            .integrations
            .indexer_configs
            .get_by_id(indexer_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::integration::INDEXER_CONFIG_NOT_FOUND,
                    format!("indexer config '{indexer_id}' not found"),
                )
            })?;
        if let Some(client_id) = normalized_client_id.as_deref() {
            let client = self
                .services
                .integrations
                .download_client_configs
                .get_by_id(client_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::integration::DOWNLOAD_CLIENT_CONFIG_NOT_FOUND,
                        format!("download client config '{client_id}' not found"),
                    )
                })?;
            self.validate_indexer_download_client_mapping(&existing, &client)?;
        }
        if existing.download_client_id == normalized_client_id {
            return Ok(existing);
        }

        let updated = self
            .services
            .integrations
            .indexer_configs
            .set_download_client_mapping(indexer_id, normalized_client_id)
            .await?;
        self.publish_indexers_changed();
        self.emit_configuration_changed_event(
            actor,
            "indexer",
            Some(updated.id.clone()),
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        Ok(updated)
    }

    pub async fn get_indexer_download_client_mapping_catalog(
        &self,
        actor: &User,
    ) -> AppResult<IndexerDownloadClientMappingCatalog> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let indexers = self
            .services
            .integrations
            .indexer_configs
            .list(None)
            .await?;
        let clients = self
            .services
            .integrations
            .download_client_configs
            .list(None)
            .await?;
        let plugin_provider = self
            .services
            .integrations
            .download_client_plugin_provider
            .available();
        let client_payloads = clients
            .iter()
            .map(|client| IndexerDownloadClientMappingClient {
                id: client.id.clone(),
                name: client.name.clone(),
                client_type: client.client_type.clone(),
                is_enabled: client.is_enabled,
                health_status: client.status.as_str().to_string(),
            })
            .collect();
        let indexer_payloads = indexers
            .iter()
            .map(|indexer| {
                let compatibility = self.indexer_download_client_provider_compatibility(
                    &indexer.provider_type,
                    indexer.managed_parent_config_id.is_some(),
                    &clients,
                    plugin_provider,
                );
                IndexerDownloadClientMappingIndexer {
                    id: indexer.id.clone(),
                    name: indexer.name.clone(),
                    download_client_id: indexer.download_client_id.clone(),
                    supports_mapping: compatibility.supports_mapping,
                    protocol_families: compatibility.protocol_families,
                    compatible_client_ids: compatibility.compatible_client_ids,
                }
            })
            .collect();
        let mut provider_types = self
            .available_indexer_provider_types()
            .into_iter()
            .map(|(provider_type, _, _, _)| provider_type)
            .chain(indexers.iter().map(|indexer| indexer.provider_type.clone()))
            .collect::<Vec<_>>();
        provider_types.sort_unstable();
        provider_types.dedup();
        let provider_compatibility = provider_types
            .into_iter()
            .map(|provider_type| {
                self.indexer_download_client_provider_compatibility(
                    &provider_type,
                    false,
                    &clients,
                    plugin_provider,
                )
            })
            .collect();
        Ok(IndexerDownloadClientMappingCatalog {
            clients: client_payloads,
            indexers: indexer_payloads,
            provider_compatibility,
        })
    }
}
