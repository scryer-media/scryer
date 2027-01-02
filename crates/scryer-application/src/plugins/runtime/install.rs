fn installation_is_host_blocked(installation: &PluginInstallation) -> bool {
    normalized_constraint(installation.scryer_constraint.as_deref()).is_some_and(|constraint| {
        host_version_matches_constraint(CURRENT_SCRYER_VERSION, &constraint)
            .map(|matches| !matches)
            .unwrap_or(true)
    })
}
fn merged_plugin_type(registry_type: &str, installed_type: Option<&str>) -> String {
    match installed_type {
        Some(installed)
            if is_indexer_plugin_type(registry_type) && is_indexer_plugin_type(installed) =>
        {
            if registry_type == LEGACY_INDEXER_PLUGIN_TYPE
                && installed != LEGACY_INDEXER_PLUGIN_TYPE
            {
                installed.to_string()
            } else {
                registry_type.to_string()
            }
        }
        _ => registry_type.to_string(),
    }
}
impl AppUseCase {
    async fn load_runtime_plugin_for_installation(
        &self,
        installation: &PluginInstallation,
    ) -> AppResult<RuntimePluginLoad> {
        let payload = self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation_wasm_payload(&installation.plugin_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(crate::PluginReason::MissingPersistedWasmPayload, format!(
                    "plugin '{}' is missing persisted WASM payload",
                    installation.plugin_id
                ))
            })?;
        let mut plugin =
            load_runtime_plugin_from_persisted_installation_payload(installation, &payload).await?;
        plugin.settings = self
            .runtime_plugin_settings(installation, &plugin.descriptor)
            .await?;
        Ok(plugin)
    }
}
impl AppUseCase {
    fn apply_runtime_plugin_upsert(
        &self,
        installation: &PluginInstallation,
        runtime_plugin: RuntimePluginLoad,
    ) -> AppResult<()> {
        if is_indexer_plugin_type(&installation.plugin_type) {
            let provider = self
                .services
                .integrations
                .plugin_provider
                .available()
                .ok_or_else(|| {
                    AppError::Repository("indexer plugin provider unavailable".to_string())
                })?;
            provider
                .upsert_runtime_plugin(runtime_plugin)
                .map_err(|e| {
                    AppError::Repository(format!("failed to upsert indexer plugin: {e}"))
                })?;
            return Ok(());
        }

        match installation.plugin_type.as_str() {
            "download_client" => {
                let provider = self
                    .services
                    .integrations
                    .download_client_plugin_provider
                    .available()
                    .ok_or_else(|| {
                        AppError::Repository(
                            "download client plugin provider unavailable".to_string(),
                        )
                    })?;
                provider
                    .upsert_runtime_plugin(runtime_plugin)
                    .map_err(|e| {
                        AppError::Repository(format!(
                            "failed to upsert download client plugin: {e}"
                        ))
                    })?;
            }
            "notification" => {
                let provider = self
                    .services
                    .notifications
                    .notification_provider()
                    .ok_or_else(|| {
                        AppError::Repository("notification plugin provider unavailable".to_string())
                    })?;
                provider
                    .upsert_runtime_plugin(runtime_plugin)
                    .map_err(|e| {
                        AppError::Repository(format!("failed to upsert notification plugin: {e}"))
                    })?;
            }
            "subtitle_provider" => {
                let provider = self
                    .services
                    .integrations
                    .subtitle_plugin_provider
                    .available()
                    .ok_or_else(|| {
                        AppError::Repository("subtitle plugin provider unavailable".to_string())
                    })?;
                provider
                    .upsert_runtime_plugin(runtime_plugin)
                    .map_err(|e| {
                        AppError::Repository(format!("failed to upsert subtitle plugin: {e}"))
                    })?;
            }
            "archive_extractor" => {
                let provider = self
                    .services
                    .integrations
                    .archive_extractor_plugin_provider
                    .available()
                    .ok_or_else(|| {
                        AppError::Repository(
                            "archive extractor plugin provider unavailable".to_string(),
                        )
                    })?;
                provider
                    .upsert_runtime_plugin(runtime_plugin)
                    .map_err(|e| {
                        AppError::Repository(format!(
                            "failed to upsert archive extractor plugin: {e}"
                        ))
                    })?;
            }
            "list_provider" => {
                self.services
                    .lists
                    .plugins
                    .upsert_runtime_plugin(runtime_plugin)
                    .map_err(|e| {
                        AppError::Repository(format!("failed to upsert list provider plugin: {e}"))
                    })?;
            }
            other => {
                return Err(AppError::validation_refused(crate::PluginReason::TypeRuntimeUpsertUnsupported, format!(
                    "unsupported plugin_type '{}' for runtime upsert",
                    other
                )));
            }
        }

        Ok(())
    }
}
impl AppUseCase {
    fn apply_runtime_plugin_replace(
        &self,
        previous_installation: &PluginInstallation,
        previous_holds_name: bool,
        next_installation: &PluginInstallation,
        runtime_plugin: RuntimePluginLoad,
    ) -> AppResult<()> {
        if previous_holds_name
            && (previous_installation.plugin_type != next_installation.plugin_type
                || previous_installation.provider_type != next_installation.provider_type)
        {
            self.apply_runtime_plugin_removal_for_values(
                previous_installation.plugin_type.as_str(),
                previous_installation.provider_type.as_str(),
                previous_installation.id.as_str(),
            )?;
        }

        self.apply_runtime_plugin_upsert(next_installation, runtime_plugin)
    }

    /// Returns how long it waited for the plugin settings lock, which a
    /// concurrent provider reload holds while it loads every enabled plugin.
    async fn publish_runtime_plugin(
        &self,
        previous: Option<&PluginInstallation>,
        installation: &PluginInstallation,
        mut plugin: RuntimePluginLoad,
    ) -> AppResult<Duration> {
        let lock_requested_at = std::time::Instant::now();
        let _settings_guard = self.runtime.plugins.settings_write_lock.lock().await;
        let lock_wait = lock_requested_at.elapsed();
        let current = self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(&installation.plugin_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::PluginReason::NoLongerInstalledNotFound, "plugin is no longer installed"))?;
        if current.id != installation.id
            || current.version != installation.version
            || !current.is_enabled
        {
            return Err(AppError::validation_refused(crate::PluginReason::ChangedWhileRuntimeBeingPrepared, "plugin changed while its runtime was being prepared"));
        }
        self.current_provider_ownership()
            .await?
            .drop_taken_aliases(&mut plugin.descriptor);
        plugin.installation_id = Some(current.id.clone());
        plugin.settings = self
            .runtime_plugin_settings(&current, &plugin.descriptor)
            .await?;
        if let Some(previous) = previous {
            let previous_holds_name = self.installation_holds_provider_name(previous).await?;
            self.apply_runtime_plugin_replace(previous, previous_holds_name, &current, plugin)?;
        } else {
            self.apply_runtime_plugin_upsert(&current, plugin)?;
        }
        Ok(lock_wait)
    }
}
impl AppUseCase {
    fn apply_runtime_plugin_removal(&self, installation: &PluginInstallation) -> AppResult<()> {
        self.apply_runtime_plugin_removal_for_values(
            installation.plugin_type.as_str(),
            installation.provider_type.as_str(),
            installation.id.as_str(),
        )
    }
}
impl AppUseCase {
    fn plugin_install_in_progress_error(plugin_id: &str) -> AppError {
        AppError::PluginInstallInProgress(plugin_id.trim().to_ascii_lowercase())
    }
}
impl AppUseCase {
    /// Uninstall a plugin. Uninstalling an override of a provider the host
    /// ships reverts to the built-in and keeps every indexer that uses it.
    pub async fn uninstall_plugin(&self, actor: &User, plugin_id: &str) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let settings_guard = self.runtime.plugins.settings_write_lock.lock().await;

        let installation = self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(plugin_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::PluginReason::ResourceNotFound, format!("plugin '{plugin_id}' not installed")))?;

        if installation.is_builtin && installation.source_kind == PluginSourceKind::Bundled {
            return Err(AppError::validation_refused(crate::PluginReason::CannotUninstallBuiltPlugins, "cannot uninstall built-in plugins; disable them instead".to_string()));
        }

        // What the host ships decides, not the row's `is_builtin`: a catalog
        // or uploaded build of a built-in is stored as an ordinary plugin.
        let builtin = self.reverted_to_bundled(&installation)?;
        if builtin.is_none()
            && installation.is_builtin
            && installation.source_kind == PluginSourceKind::Downloaded
        {
            return Err(AppError::validation_refused(crate::PluginReason::CannotRevertBuiltPluginNoBundledDefinitionUnavailable, format!(
                "cannot revert built-in plugin '{}' because no bundled definition is available",
                plugin_id
            )));
        }
        let host_ships_provider = builtin.is_some();

        // The built-in's own row is keyed by its provider type.
        if let Some(reverted) = builtin
            .filter(|reverted| normalize_provider_key(&reverted.plugin_id) == reverted.provider_type)
        {
            self.services
                .customization
                .plugin_installations
                .update_plugin_installation(&reverted, None)
                .await?;

            let runtime_touched = reverted.is_enabled;
            if runtime_touched {
                self.apply_runtime_builtin_restore(&reverted).await?;
            } else {
                self.apply_runtime_plugin_removal(&reverted)?;
            }
            // Finalizing may reload every provider, which takes the lock.
            drop(settings_guard);
            self.finalize_runtime_plugin_mutation(&reverted.plugin_type, runtime_touched)
                .await?;
            return Ok(());
        }

        // Delete all associated IndexerConfigs for this plugin's provider type,
        // unless the host's own built-in goes on serving them, or they belong
        // to the plugin that holds the provider name.
        let holds_provider_name = self.installation_holds_provider_name(&installation).await?;
        if is_indexer_plugin_type(&installation.plugin_type)
            && !host_ships_provider
            && holds_provider_name
        {
            let configs = self
                .services
                .integrations
                .indexer_configs
                .list(Some(installation.provider_type.clone()))
                .await?;
            for config in configs {
                if self
                    .services
                    .integrations
                    .indexer_configs
                    .get_by_id(&config.id)
                    .await?
                    .is_some()
                {
                    self.delete_indexer_config_tree(
                        &config.id,
                        true,
                        "plugin_uninstall",
                        Some(actor.id.clone()),
                    )
                    .await?;
                }
            }
        }

        self.services
            .customization
            .plugin_installations
            .delete_plugin_installation(plugin_id)
            .await?;

        self.services.config.settings.invalidate_cache();

        if holds_provider_name {
            self.apply_runtime_plugin_removal(&installation)?;
        }
        if host_ships_provider
            && let Some(builtin) = self
                .services
                .customization
                .plugin_installations
                .get_plugin_installation(&normalize_provider_key(&installation.provider_type))
                .await?
            && builtin.is_enabled
            && self.runs_on_host_builtin(&builtin)
        {
            self.apply_runtime_builtin_restore(&builtin).await?;
        }
        drop(settings_guard);
        self.finalize_runtime_plugin_mutation(&installation.plugin_type, installation.is_enabled)
            .await?;
        Ok(())
    }
}
impl AppUseCase {
    /// Toggle a plugin's enabled/disabled state.
    pub async fn get_plugin_installation(
        &self,
        actor: &User,
        plugin_id: &str,
    ) -> AppResult<Option<PluginInstallation>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.services
            .customization
            .plugin_installations
            .get_plugin_installation(plugin_id)
            .await
    }

    pub async fn plugin_declares_provider_alias(
        &self,
        actor: &User,
        plugin_id: &str,
        provider_alias: &str,
    ) -> AppResult<bool> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let installation = self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(plugin_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::PluginReason::ResourceNotFound, format!("plugin '{plugin_id}' not installed")))?;
        let runtime_plugin = self
            .load_runtime_plugin_for_installation(&installation)
            .await?;
        let descriptor_loader = self.services.customization.plugin_descriptor_loader.clone();
        let wasm_bytes = runtime_plugin.wasm_bytes;
        let descriptor = tokio::task::spawn_blocking(move || {
            descriptor_loader.load_descriptor_from_wasm_bytes(&wasm_bytes)
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!("plugin descriptor loading task failed: {error}"))
        })??;
        let provider_alias = provider_alias.trim().to_ascii_lowercase();
        Ok(descriptor
            .provider_aliases()
            .iter()
            .any(|alias| alias.trim().to_ascii_lowercase() == provider_alias))
    }

    pub async fn toggle_plugin(
        &self,
        actor: &User,
        plugin_id: &str,
        enabled: bool,
    ) -> AppResult<PluginInstallation> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let mut installation = self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(plugin_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::PluginReason::ResourceNotFound, format!("plugin '{plugin_id}' not installed")))?;

        if enabled {
            self.ensure_provider_name_available(
                &installation.plugin_id,
                &installation.plugin_type,
                &installation.provider_type,
                installation.source_kind,
            )
            .await?;
        }

        let prepared_runtime_plugin = if enabled {
            if installation.is_builtin && installation.source_kind == PluginSourceKind::Bundled {
                self.prepare_runtime_builtin(&installation).await?;
                None
            } else {
                let runtime_plugin = self
                    .load_runtime_plugin_for_installation(&installation)
                    .await?;
                let descriptor_loader =
                    self.services.customization.plugin_descriptor_loader.clone();
                let wasm_bytes = runtime_plugin.wasm_bytes.clone();
                tokio::task::spawn_blocking(move || {
                    descriptor_loader.load_descriptor_from_wasm_bytes(&wasm_bytes)
                })
                .await
                .map_err(|error| {
                    AppError::Repository(format!("plugin descriptor loading task failed: {error}"))
                })??;
                Some(runtime_plugin)
            }
        } else {
            None
        };

        installation.is_enabled = enabled;
        installation.updated_at = Utc::now();

        let settings_guard = self.runtime.plugins.settings_write_lock.lock().await;
        let result = self
            .services
            .customization
            .plugin_installations
            .update_plugin_installation(&installation, None)
            .await?;

        if enabled {
            if result.is_builtin && result.source_kind == PluginSourceKind::Bundled {
                self.apply_runtime_builtin_restore(&result).await?;
                drop(settings_guard);
            } else {
                let runtime_plugin = prepared_runtime_plugin.ok_or_else(|| {
                    AppError::Repository(
                        "enabled external plugin was not prepared before activation".to_string(),
                    )
                })?;
                drop(settings_guard);
                self.publish_runtime_plugin(None, &result, runtime_plugin)
                    .await?;
            }
        } else {
            if self.installation_holds_provider_name(&result).await? {
                self.apply_runtime_plugin_removal(&result)?;
            }
            drop(settings_guard);
        }
        // Finalizing may reload every provider, which takes the lock, so every
        // branch above has released it.
        self.finalize_runtime_plugin_mutation(&installation.plugin_type, true)
            .await?;
        Ok(result)
    }
}
