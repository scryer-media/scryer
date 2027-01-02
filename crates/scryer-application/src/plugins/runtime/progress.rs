/// Wall-clock durations of one install or upgrade, logged once when it ends.
///
/// Phases are the user-visible states. The first one, `resolving`, is the
/// catalog lookup that runs while the row already reads "Downloading". Steps
/// split the "Installing" phase, which bundles component compilation, the
/// database write, runtime publication and provider finalization.
struct PluginInstallTimings {
    started_at: std::time::Instant,
    phase_started_at: std::time::Instant,
    phase: &'static str,
    phases: Vec<(&'static str, Duration)>,
    step_started_at: std::time::Instant,
    steps: Vec<(&'static str, Duration)>,
}

impl PluginInstallTimings {
    fn new() -> Self {
        let now = std::time::Instant::now();
        Self {
            started_at: now,
            phase_started_at: now,
            phase: "resolving",
            phases: Vec::new(),
            step_started_at: now,
            steps: Vec::new(),
        }
    }

    fn enter_phase(&mut self, phase: &'static str) {
        let now = std::time::Instant::now();
        self.phases.push((
            self.phase,
            now.saturating_duration_since(self.phase_started_at),
        ));
        self.phase = phase;
        self.phase_started_at = now;
        self.step_started_at = now;
    }

    fn end_step(&mut self, step: &'static str) {
        let now = std::time::Instant::now();
        self.steps
            .push((step, now.saturating_duration_since(self.step_started_at)));
        self.step_started_at = now;
    }

    fn record_step(&mut self, step: &'static str, duration: Duration) {
        self.steps.push((step, duration));
    }

    fn format(entries: &[(&'static str, Duration)]) -> String {
        entries
            .iter()
            .map(|(name, duration)| format!("{name}={}ms", duration.as_millis()))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Clone)]
struct PluginInstallProgressReporter {
    orchestrator: crate::services::PluginInstallOrchestrator,
    actor_user_id: String,
    plugin_id: String,
    timings: std::sync::Arc<std::sync::Mutex<PluginInstallTimings>>,
}
impl PluginInstallProgressReporter {
    fn new(app: &AppUseCase, actor_user_id: &str, plugin_id: &str) -> Self {
        Self {
            orchestrator: app.runtime.plugins.plugin_install_orchestrator.clone(),
            actor_user_id: actor_user_id.to_string(),
            plugin_id: plugin_id.to_string(),
            timings: std::sync::Arc::new(std::sync::Mutex::new(PluginInstallTimings::new())),
        }
    }

    fn with_timings<T>(&self, f: impl FnOnce(&mut PluginInstallTimings) -> T) -> T {
        let mut timings = self
            .timings
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        f(&mut timings)
    }

    /// Closes the current step of the "Installing" phase.
    fn end_step(&self, step: &'static str) {
        self.with_timings(|timings| timings.end_step(step));
    }

    /// Records a measured sub-interval, such as a lock wait, as its own step.
    fn record_step(&self, step: &'static str, duration: Duration) {
        self.with_timings(|timings| timings.record_step(step, duration));
    }

    fn log_timings(&self, outcome: &'static str) {
        let (total, phases, steps) = self.with_timings(|timings| {
            timings.enter_phase("done");
            (
                timings.started_at.elapsed(),
                PluginInstallTimings::format(&timings.phases),
                PluginInstallTimings::format(&timings.steps),
            )
        });
        tracing::info!(
            plugin_id = self.plugin_id.as_str(),
            outcome,
            total_ms = total.as_millis() as u64,
            phases = phases.as_str(),
            installing_steps = steps.as_str(),
            "plugin install timings"
        );
    }

    async fn downloading(&self) {
        self.with_timings(|timings| timings.enter_phase("downloading"));
        self.transition(PluginInstallState::Downloading, None, None)
            .await;
    }

    async fn verifying(&self) {
        self.with_timings(|timings| timings.enter_phase("verifying"));
        self.transition(PluginInstallState::Verifying, None, None)
            .await;
    }

    async fn installing(&self) {
        self.with_timings(|timings| timings.enter_phase("installing"));
        self.transition(PluginInstallState::Installing, None, None)
            .await;
    }

    async fn succeeded(&self) {
        self.log_timings("succeeded");
        self.transition(PluginInstallState::Succeeded, None, None)
            .await;
    }

    async fn failed(&self, error: &AppError) {
        self.log_timings("failed");
        self.transition(PluginInstallState::Failed, None, Some(error.to_string()))
            .await;
    }

    async fn transition(
        &self,
        state: PluginInstallState,
        message: Option<String>,
        error: Option<String>,
    ) {
        self.orchestrator
            .transition(&self.actor_user_id, &self.plugin_id, state, message, error)
            .await;
    }
}

async fn decode_catalog_wasm_artifact(
    compressed_artifact: Vec<u8>,
    wasm_encoding: PluginWasmEncoding,
    expected_bytes: u64,
    plugin_id: &str,
) -> AppResult<Vec<u8>> {
    if expected_bytes > MANUAL_PLUGIN_WASM_OUTPUT_LIMIT {
        return Err(AppError::validation_refused(crate::PluginReason::WasmArtifactTooLarge, format!(
            "plugin '{plugin_id}' WASM artifact declared size {expected_bytes} exceeds maximum size of {MANUAL_PLUGIN_WASM_OUTPUT_LIMIT} bytes"
        )));
    }

    match wasm_encoding {
        PluginWasmEncoding::Brotli => {
            decompress_brotli(
                compressed_artifact,
                expected_bytes,
                format!("plugin '{plugin_id}' WASM artifact"),
            )
            .await
        }
        PluginWasmEncoding::Zstd => {
            decompress_zstd(
                compressed_artifact,
                expected_bytes,
                format!("plugin '{plugin_id}' WASM artifact"),
            )
            .await
        }
        PluginWasmEncoding::Identity => bound_uncompressed_bytes(
            compressed_artifact,
            expected_bytes,
            &format!("plugin '{plugin_id}' WASM artifact"),
        ),
    }
}

impl AppUseCase {
    async fn fetch_catalog_release_wasm(
        &self,
        resolved: &CatalogPluginResolution,
        reporter: &PluginInstallProgressReporter,
    ) -> AppResult<FetchedCatalogArtifact> {
        reporter.downloading().await;
        let signer = if matches!(
            resolved.source_kind,
            PluginSourceKind::Downloaded | PluginSourceKind::Community
        ) {
            resolved.catalog_entry.required_signer.clone()
        } else {
            RequiredSigner {
                github_repository: resolved.github_repo.slug(),
                github_workflow: None,
                github_ref: None,
            }
        };
        let data_urls = primary_and_mirrors(&resolved.artifact.url, &resolved.artifact.mirror_urls);
        let signature_urls = primary_and_mirrors(
            &resolved.artifact.signature_url,
            &resolved.artifact.signature_mirror_urls,
        );
        // The artifact is held to its declared size once decoded, and never
        // past the WASM ceiling; its transfer gets the same allowance.
        let fetched_blob = fetch_signed_blob_from_locations(
            &data_urls,
            &signature_urls,
            "plugin artifact",
            plugin_transfer_limit(resolved.artifact.bytes.min(MANUAL_PLUGIN_WASM_OUTPUT_LIMIT)),
        )
        .await?;
        reporter.verifying().await;
        verify_signed_blob(
            fetched_blob.blob.bytes.clone(),
            fetched_blob.signature_bundle,
            signer,
        )
        .await?;
        decode_catalog_release_wasm(resolved, fetched_blob.blob).await
    }
}

/// The plugin in a downloaded artifact whose signature holds, once its bytes
/// are the ones the catalog declares.
async fn decode_catalog_release_wasm(
    resolved: &CatalogPluginResolution,
    artifact: FetchedPluginBytes,
) -> AppResult<FetchedCatalogArtifact> {
    let wasm_encoding = artifact_encoding_from_url(artifact.encoding_url());
    // The installed plugin is matched to the catalog by this address.
    let artifact_url = artifact.requested_url;
    let compressed_artifact = artifact.bytes;
    verify_digest_set(
        "compressed plugin artifact",
        &resolved.artifact.digests,
        &compressed_artifact,
    )?;
    let wasm_encoding = match wasm_encoding {
        Some("br") => PluginWasmEncoding::Brotli,
        Some("zst") => PluginWasmEncoding::Zstd,
        _ => {
            return Err(AppError::validation_refused(crate::PluginReason::SelectedArtifactUnsupportedEncoding, format!(
                "plugin '{}' selected artifact '{}' has unsupported encoding",
                resolved.catalog_entry.id, artifact_url
            )));
        }
    };
    let wasm = decode_catalog_wasm_artifact(
        compressed_artifact.clone(),
        wasm_encoding,
        resolved.artifact.bytes,
        &resolved.catalog_entry.id,
    )
    .await?;
    verify_digest_set(
        "decompressed plugin WASM",
        &resolved.artifact.wasm_digests,
        &wasm,
    )?;
    let actual_bytes = u64::try_from(wasm.len()).map_err(|_| {
        AppError::validation_refused(crate::PluginReason::SelectedArtifactTooLargeValidateBytes, format!(
            "plugin '{}' selected artifact '{}' is too large to validate bytes",
            resolved.catalog_entry.id, artifact_url
        ))
    })?;
    if actual_bytes != resolved.artifact.bytes {
        return Err(AppError::validation_refused(crate::PluginReason::SelectedArtifactBytesMismatch, format!(
            "plugin '{}' selected artifact '{}' bytes mismatch: expected {}, got {}",
            resolved.catalog_entry.id, artifact_url, resolved.artifact.bytes, actual_bytes
        )));
    }
    Ok(FetchedCatalogArtifact {
        persisted_wasm_bytes: compressed_artifact,
        wasm_bytes: wasm,
        artifact_url,
        artifact_digest: blake3_digest_string(
            &resolved.artifact.digests,
            "compressed plugin artifact",
        )?,
        wasm_encoding,
    })
}
impl AppUseCase {
    async fn prepare_catalog_plugin_install(
        &self,
        resolved: &CatalogPluginResolution,
        reporter: &PluginInstallProgressReporter,
    ) -> AppResult<PreparedCatalogPluginInstall> {
        if is_reserved_first_party_provider(&resolved.catalog_entry.provider_type) {
            return Err(AppError::validation_refused(crate::PluginReason::ProviderTypeReservedFirstPartyCode, format!(
                "provider type '{}' is reserved for first-party code",
                resolved.catalog_entry.provider_type
            )));
        }

        let fetched = self.fetch_catalog_release_wasm(resolved, reporter).await?;
        let release = DownloadedPluginReleaseContract {
            version: resolved.release.version.clone(),
            sdk_version: None,
            sdk_constraint: resolved.release.sdk_constraint.clone(),
            scryer_constraint: catalog_release_scryer_constraint(&resolved.release),
        };
        let (wasm_digest_algo, wasm_digest) =
            blake3_digest_components(&resolved.artifact.wasm_digests, "plugin artifact WASM")?;

        Ok(PreparedCatalogPluginInstall {
            plugin_id: resolved.catalog_entry.id.clone(),
            expected_plugin_type: resolved.catalog_entry.plugin_type.clone(),
            expected_provider_type: resolved.catalog_entry.provider_type.clone(),
            scryer_constraint: release.scryer_constraint.clone(),
            release,
            source_kind: resolved.source_kind,
            support_tier: resolved.effective_support_tier,
            persisted_wasm_bytes: fetched.persisted_wasm_bytes,
            runtime_wasm_bytes: fetched.wasm_bytes,
            runtime_first_party: catalog_resolution_is_first_party(resolved),
            wasm_encoding: fetched.wasm_encoding,
            wasm_digest_algo,
            source_url: fetched.artifact_url.clone(),
            publisher: resolved.catalog_entry.publisher.clone(),
            docs_url: resolved.catalog_entry.docs_url.clone(),
            source_repo: resolved.catalog_entry.source_repo.clone(),
            manifest_url: fetched.artifact_url,
            wasm_digest,
            artifact_digest: fetched.artifact_digest,
            description: resolved.catalog_entry.description.clone(),
        })
    }

    async fn validate_prepared_catalog_plugin_install(
        &self,
        prepared: PreparedCatalogPluginInstall,
    ) -> AppResult<ValidatedCatalogPluginInstall> {
        let descriptor_loader = self.services.customization.plugin_descriptor_loader.clone();
        let PreparedCatalogPluginInstall {
            plugin_id,
            expected_plugin_type,
            expected_provider_type,
            release,
            scryer_constraint,
            source_kind,
            support_tier,
            persisted_wasm_bytes,
            runtime_wasm_bytes,
            runtime_first_party,
            wasm_encoding,
            wasm_digest_algo,
            source_url,
            publisher,
            docs_url,
            source_repo,
            manifest_url,
            wasm_digest,
            artifact_digest,
            description,
        } = prepared;
        let (runtime_wasm_bytes, descriptor) = tokio::task::spawn_blocking(move || {
            let descriptor =
                descriptor_loader.load_descriptor_from_wasm_bytes(&runtime_wasm_bytes)?;
            Ok::<_, AppError>((runtime_wasm_bytes, descriptor))
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!("plugin descriptor loading panicked: {error}"))
        })??;
        let validated = validate_downloaded_plugin_descriptor(
            &plugin_id,
            &expected_plugin_type,
            &expected_provider_type,
            &release,
            &descriptor,
            support_tier,
            false,
        )?;
        Ok(ValidatedCatalogPluginInstall {
            descriptor: validated.descriptor,
            sdk_constraint: validated.sdk_constraint,
            scryer_constraint,
            source_kind,
            support_tier,
            persisted_wasm_bytes,
            runtime_wasm_bytes,
            runtime_first_party,
            wasm_encoding,
            wasm_digest_algo,
            source_url,
            publisher,
            docs_url,
            source_repo,
            manifest_url,
            wasm_digest,
            artifact_digest,
            description,
        })
    }
}
impl AppUseCase {
    /// The catalog entry answers for the plugin: a download whose descriptor
    /// names another provider is refused.
    async fn ensure_catalog_provider_name_available(
        &self,
        resolved: &CatalogPluginResolution,
    ) -> AppResult<()> {
        self.ensure_provider_name_available(
            &resolved.catalog_entry.id,
            &resolved.catalog_entry.plugin_type,
            &resolved.catalog_entry.provider_type,
            resolved.source_kind,
        )
        .await
    }

    async fn install_catalog_plugin(
        &self,
        resolved: CatalogPluginResolution,
        reporter: &PluginInstallProgressReporter,
    ) -> AppResult<PluginInstallation> {
        self.ensure_catalog_provider_name_available(&resolved).await?;
        let prepared = self
            .prepare_catalog_plugin_install(&resolved, reporter)
            .await?;
        reporter.installing().await;
        let prepared = self
            .validate_prepared_catalog_plugin_install(prepared)
            .await?;
        reporter.end_step("descriptor_compile");
        let persisted_wasm_bytes = prepared.persisted_wasm_bytes.clone();
        let (installation, runtime_plugin) =
            prepared.into_new_installation(resolved.catalog_entry.id.clone())?;

        let result = self
            .services
            .customization
            .plugin_installations
            .create_plugin_installation(&installation, Some(persisted_wasm_bytes.as_slice()))
            .await?;
        reporter.end_step("persist");

        let lock_wait = self
            .publish_runtime_plugin(None, &result, runtime_plugin)
            .await?;
        reporter.record_step("publish_lock_wait", lock_wait);
        reporter.end_step("publish");
        self.finalize_runtime_plugin_mutation(&result.plugin_type, true)
            .await?;
        reporter.end_step("finalize");
        Ok(result)
    }
}
impl AppUseCase {
    async fn upgrade_catalog_plugin(
        &self,
        resolved: CatalogPluginResolution,
        installation: PluginInstallation,
        reporter: &PluginInstallProgressReporter,
    ) -> AppResult<PluginInstallation> {
        self.ensure_catalog_plugin_update_allowed(&installation)?;
        let selected_version = semver::Version::parse(
            resolved.release.version.trim_start_matches('v'),
        )
        .map_err(|e| {
            AppError::validation_refused(crate::PluginReason::CatalogVersionInvalid, format!(
                "invalid catalog version '{}': {e}",
                resolved.release.version
            ))
        })?;
        let installed_version = semver::Version::parse(&installation.version).map_err(|e| {
            AppError::validation_refused(crate::PluginReason::InstalledVersionInvalid, format!(
                "invalid installed version '{}': {e}",
                installation.version
            ))
        })?;
        let same_version_optimized_update = selected_version == installed_version
            && same_version_simd_artifact_update_available(
                &installation,
                &resolved.release,
                &resolved.artifact,
            );
        if selected_version < installed_version
            || (selected_version == installed_version && !same_version_optimized_update)
        {
            return Err(AppError::validation_refused(crate::PluginReason::AlreadyVersionSelectedRelease, format!(
                "plugin '{}' is already at version {} (selected release is {})",
                resolved.catalog_entry.id, installation.version, resolved.release.version
            )));
        }

        self.ensure_catalog_provider_name_available(&resolved).await?;
        let prepared = self
            .prepare_catalog_plugin_install(&resolved, reporter)
            .await?;
        let previous_plugin_type = installation.plugin_type.clone();
        let previous_provider_type = installation.provider_type.clone();
        reporter.installing().await;
        let prepared = self
            .validate_prepared_catalog_plugin_install(prepared)
            .await?;
        reporter.end_step("descriptor_compile");
        let persisted_wasm_bytes = prepared.persisted_wasm_bytes.clone();
        let (updated, runtime_plugin) = prepared.into_updated_installation(installation)?;

        let result = self
            .services
            .customization
            .plugin_installations
            .update_plugin_installation(&updated, Some(persisted_wasm_bytes.as_slice()))
            .await?;
        reporter.end_step("persist");

        let runtime_touched = result.is_enabled;
        if runtime_touched {
            let mut previous_runtime_installation = result.clone();
            previous_runtime_installation.plugin_type = previous_plugin_type.clone();
            previous_runtime_installation.provider_type = previous_provider_type.clone();
            let lock_wait = self
                .publish_runtime_plugin(
                    Some(&previous_runtime_installation),
                    &result,
                    runtime_plugin,
                )
                .await?;
            reporter.record_step("publish_lock_wait", lock_wait);
            reporter.end_step("publish");
        }
        self.finalize_runtime_plugin_mutation_for_types(
            [previous_plugin_type.as_str(), result.plugin_type.as_str()],
            runtime_touched,
        )
        .await?;
        reporter.end_step("finalize");
        Ok(result)
    }
}
impl AppUseCase {
    pub async fn migrate_nzbgeek_builtin_to_official_internal(&self) -> AppResult<()> {
        let Some(installation) = self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(LEGACY_NZBGEEK_PLUGIN_ID)
            .await?
        else {
            return Ok(());
        };

        if !preserves_legacy_nzbgeek_builtin_for_catalog_migration(&installation) {
            return Ok(());
        }

        let resolved = self
            .resolved_catalog_plugins()
            .await?
            .into_iter()
            .find(|resolved| {
                resolved.catalog_entry.id == LEGACY_NZBGEEK_PLUGIN_ID
                    && resolved.source_kind == PluginSourceKind::Downloaded
                    && resolved.effective_support_tier == PluginSupportTier::Official
            })
            .ok_or_else(|| {
                AppError::not_found_reason(crate::PluginReason::OfficialNzbgeekPluginNotAvailableBuiltinMigrationNotFound, "official nzbgeek plugin is not available for builtin migration".to_string())
            })?;
        let reporter = PluginInstallProgressReporter::new(self, "system", LEGACY_NZBGEEK_PLUGIN_ID);
        let prepared = self
            .prepare_catalog_plugin_install(&resolved, &reporter)
            .await?;
        let previous_plugin_type = installation.plugin_type.clone();
        let previous_provider_type = installation.provider_type.clone();
        reporter.installing().await;
        let prepared = self
            .validate_prepared_catalog_plugin_install(prepared)
            .await?;
        let persisted_wasm_bytes = prepared.persisted_wasm_bytes.clone();
        let (updated, runtime_plugin) = prepared.into_updated_installation(installation)?;

        let result = self
            .services
            .customization
            .plugin_installations
            .update_plugin_installation(&updated, Some(persisted_wasm_bytes.as_slice()))
            .await?;

        let runtime_touched = result.is_enabled;
        if runtime_touched {
            let mut previous_runtime_installation = result.clone();
            previous_runtime_installation.plugin_type = previous_plugin_type.clone();
            previous_runtime_installation.provider_type = previous_provider_type.clone();
            self.publish_runtime_plugin(
                Some(&previous_runtime_installation),
                &result,
                runtime_plugin,
            )
            .await?;
        }
        self.finalize_runtime_plugin_mutation_for_types(
            [previous_plugin_type.as_str(), result.plugin_type.as_str()],
            runtime_touched,
        )
        .await?;
        Ok(())
    }
}
impl AppUseCase {
    pub async fn install_manual_plugin(
        &self,
        actor: &User,
        github_repo_url: &str,
    ) -> AppResult<PluginInstallation> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let (resolved, catalog_json) = self.resolve_manual_plugin_repo(github_repo_url).await?;
        if is_reserved_first_party_provider(&resolved.catalog_entry.provider_type) {
            return Err(AppError::validation_refused(crate::PluginReason::ProviderTypeReservedFirstPartyCode, format!(
                "provider type '{}' is reserved for first-party code",
                resolved.catalog_entry.provider_type
            )));
        }
        let _operation_guard = self
            .runtime
            .plugins
            .plugin_operation_guards
            .acquire(&resolved.catalog_entry.id)
            .await;
        if self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(&resolved.catalog_entry.id)
            .await?
            .is_some()
        {
            return Err(// Released startup migration 0002 still reads this sentence; preserve its wording.
            AppError::validation_refused(crate::PluginReason::AlreadyInstalled, format!(
                "plugin '{}' is already installed",
                resolved.catalog_entry.id
            )));
        }
        self.ensure_catalog_provider_name_available(&resolved).await?;
        let catalog_url = resolved.github_repo.catalog_v3_url();
        self.upsert_manual_plugin_catalog_source(
            &resolved.github_repo,
            &catalog_url,
            Some(catalog_json),
            None,
        )
        .await?;
        let reporter =
            PluginInstallProgressReporter::new(self, &actor.id, &resolved.catalog_entry.id);
        self.install_catalog_plugin(resolved, &reporter).await
    }
}
impl AppUseCase {
    async fn prepare_restored_plugin_recovery(
        &self,
        target: RestoredPluginRecoveryTarget,
        resolved: CatalogPluginResolution,
    ) -> AppResult<PreparedRestoredPluginRecovery> {
        let reporter = PluginInstallProgressReporter::new(
            self,
            RESTORE_PLUGIN_RECOVERY_ACTOR_ID,
            &target.installation.plugin_id,
        );
        let prepared = self
            .prepare_catalog_plugin_install(&resolved, &reporter)
            .await?;
        reporter.installing().await;
        let prepared = self
            .validate_prepared_catalog_plugin_install(prepared)
            .await?;
        let persisted_wasm_bytes = prepared.persisted_wasm_bytes.clone();
        let (updated_installation, _) = prepared.into_updated_installation(target.installation)?;
        Ok(PreparedRestoredPluginRecovery {
            updated_installation,
            persisted_wasm_bytes,
        })
    }
}
impl AppUseCase {
    async fn perform_catalog_install(
        &self,
        plugin_id: &str,
        reporter: &PluginInstallProgressReporter,
    ) -> AppResult<PluginInstallation> {
        if self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(plugin_id)
            .await?
            .is_some()
        {
            return Err(// Released startup migration 0002 still reads this sentence; preserve its wording.
            AppError::validation_refused(crate::PluginReason::AlreadyInstalled, format!(
                "plugin '{plugin_id}' is already installed"
            )));
        }

        if let Some(resolved) = self
            .resolved_catalog_plugins()
            .await?
            .into_iter()
            .find(|plugin| plugin.catalog_entry.id == plugin_id)
        {
            return self.install_catalog_plugin(resolved, reporter).await;
        }
        Err(AppError::not_found_reason(crate::PluginReason::NotAvailablePluginCatalogNotFound, format!(
            "plugin '{plugin_id}' is not available from the plugin catalog"
        )))
    }
}
impl AppUseCase {
    async fn perform_catalog_upgrade(
        &self,
        plugin_id: &str,
        reporter: &PluginInstallProgressReporter,
    ) -> AppResult<PluginInstallation> {
        let installation = self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(plugin_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::PluginReason::ResourceNotFound, format!("plugin '{plugin_id}' not installed")))?;

        if installation.source_kind == PluginSourceKind::Manual {
            let source_repo = installation.source_repo.as_deref().ok_or_else(|| {
                AppError::validation_refused(crate::PluginReason::ManualPluginMissingSourceRepo, format!(
                    "manual plugin '{plugin_id}' is missing source repo"
                ))
            })?;
            let (resolved, catalog_json) = self.resolve_manual_plugin_repo(source_repo).await?;
            let catalog_url = resolved.github_repo.catalog_v3_url();
            self.upsert_manual_plugin_catalog_source(
                &resolved.github_repo,
                &catalog_url,
                Some(catalog_json),
                None,
            )
            .await?;
            return self
                .upgrade_catalog_plugin(resolved, installation, reporter)
                .await;
        }

        if let Some(resolved) = self
            .resolved_catalog_plugins()
            .await?
            .into_iter()
            .find(|plugin| plugin.catalog_entry.id == plugin_id)
        {
            return self
                .upgrade_catalog_plugin(resolved, installation, reporter)
                .await;
        }
        Err(AppError::not_found_reason(crate::PluginReason::NotAvailablePluginCatalogNotFound, format!(
            "plugin '{plugin_id}' is not available from the plugin catalog"
        )))
    }
}
impl AppUseCase {
    pub async fn begin_install_plugin(
        &self,
        actor: &User,
        plugin_id: &str,
    ) -> AppResult<PluginInstallProgressSnapshot> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.validate_catalog_install_request(plugin_id).await?;
        let snapshot = self
            .runtime
            .plugins
            .plugin_install_orchestrator
            .begin(&actor.id, plugin_id, PluginInstallOperationKind::Install)
            .await
            .map_err(|_| Self::plugin_install_in_progress_error(plugin_id))?;
        let app = self.clone();
        let actor = actor.clone();
        let plugin_id = plugin_id.trim().to_string();
        tokio::spawn(async move {
            let reporter = PluginInstallProgressReporter::new(&app, &actor.id, &plugin_id);
            let result = app.perform_catalog_install(&plugin_id, &reporter).await;
            match result {
                Ok(_) => reporter.succeeded().await,
                Err(error) => {
                    reporter.failed(&error).await;
                    tracing::warn!(
                        plugin_id = plugin_id.as_str(),
                        error = %error,
                        "plugin install operation failed"
                    );
                }
            }
        });
        Ok(snapshot)
    }
}
impl AppUseCase {
    pub async fn begin_upgrade_plugin(
        &self,
        actor: &User,
        plugin_id: &str,
    ) -> AppResult<PluginInstallProgressSnapshot> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.validate_catalog_upgrade_request(plugin_id).await?;
        let snapshot = self
            .runtime
            .plugins
            .plugin_install_orchestrator
            .begin(&actor.id, plugin_id, PluginInstallOperationKind::Upgrade)
            .await
            .map_err(|_| Self::plugin_install_in_progress_error(plugin_id))?;
        let app = self.clone();
        let actor = actor.clone();
        let plugin_id = plugin_id.trim().to_string();
        tokio::spawn(async move {
            let reporter = PluginInstallProgressReporter::new(&app, &actor.id, &plugin_id);
            let result = app.perform_catalog_upgrade(&plugin_id, &reporter).await;
            match result {
                Ok(_) => reporter.succeeded().await,
                Err(error) => {
                    reporter.failed(&error).await;
                    tracing::warn!(
                        plugin_id = plugin_id.as_str(),
                        error = %error,
                        "plugin upgrade operation failed"
                    );
                }
            }
        });
        Ok(snapshot)
    }
}
impl AppUseCase {
    /// Install a plugin from the registry.
    pub async fn install_plugin(
        &self,
        actor: &User,
        plugin_id: &str,
    ) -> AppResult<PluginInstallation> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.validate_catalog_install_request(plugin_id).await?;
        self.runtime
            .plugins
            .plugin_install_orchestrator
            .begin(&actor.id, plugin_id, PluginInstallOperationKind::Install)
            .await
            .map_err(|_| Self::plugin_install_in_progress_error(plugin_id))?;
        let reporter = PluginInstallProgressReporter::new(self, &actor.id, plugin_id);
        let result = self.perform_catalog_install(plugin_id, &reporter).await;
        match &result {
            Ok(_) => reporter.succeeded().await,
            Err(error) => reporter.failed(error).await,
        }
        result
    }
}
impl AppUseCase {
    /// Upgrade a non-builtin plugin to the latest registry version.
    pub async fn upgrade_plugin(
        &self,
        actor: &User,
        plugin_id: &str,
    ) -> AppResult<PluginInstallation> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.validate_catalog_upgrade_request(plugin_id).await?;
        self.runtime
            .plugins
            .plugin_install_orchestrator
            .begin(&actor.id, plugin_id, PluginInstallOperationKind::Upgrade)
            .await
            .map_err(|_| Self::plugin_install_in_progress_error(plugin_id))?;
        let reporter = PluginInstallProgressReporter::new(self, &actor.id, plugin_id);
        let result = self.perform_catalog_upgrade(plugin_id, &reporter).await;
        match &result {
            Ok(_) => reporter.succeeded().await,
            Err(error) => reporter.failed(error).await,
        }
        result
    }
}
