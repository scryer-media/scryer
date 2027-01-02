use super::*;

#[derive(Clone)]
pub struct AppUseCase {
    pub(crate) services: AppServices,
    pub(crate) runtime: AppRuntimeState,
    pub auth: JwtAuthConfig,
    pub facet_registry: Arc<FacetRegistry>,
    pub(crate) pending_import_resolution_locks: Arc<std::sync::Mutex<HashSet<String>>>,
    pub(crate) jwt_signing_keys: Arc<RwLock<HashMap<String, Vec<u8>>>>,
    pub(crate) jwt_signing_keys_loaded: Arc<OnceCell<()>>,
    pub(crate) jwt_signing_keys_seed_lock: Arc<Mutex<()>>,
    /// The pairing code on offer on the device's own screen, if any.
    pub(crate) pairing_desk: Arc<crate::identity::paired_devices::DeviceDesk>,
    pub webauthn: RuntimeFeature<Arc<scryer_media_auth::passkey::Webauthn>>,
}

impl AppUseCase {
    /// Shared restore ownership for host admission and background processing.
    pub fn restore_coordinator(&self) -> &Arc<crate::RestoreCoordinator> {
        &self.runtime.jobs.restore
    }

    /// Install startup-recovered ownership before sharing this application.
    pub fn install_restore_coordinator(&mut self, coordinator: Arc<crate::RestoreCoordinator>) {
        self.runtime.jobs.restore = coordinator;
    }

    /// Install the executable-host restart callback used by application upgrades.
    pub fn set_application_upgrade_restart_handle(
        &self,
        handle: crate::application_upgrade::ApplicationUpgradeRestartHandle,
    ) {
        if let Ok(mut restart) = self.runtime.jobs.application_upgrade_restart.write() {
            *restart = Some(handle);
        }
    }

    /// Replace the staged-bundle signature check used by application upgrades.
    ///
    /// Test-only: the shipped build always runs the real `codesign`, and the
    /// promotion tests have no signing identity to satisfy it with.
    #[cfg(all(test, target_os = "macos"))]
    pub(crate) fn set_application_upgrade_bundle_signature_check(
        &self,
        check: application_updater::macos_bundle::BundleSignatureCheck,
    ) {
        if let Ok(mut current) = self
            .runtime
            .jobs
            .application_upgrade_bundle_signature_check
            .write()
        {
            *current = Some(check);
        }
    }

    /// Acquire the process-local coordinator for a destructive system-wide
    /// maintenance operation without waiting behind an existing operation.
    pub fn try_acquire_system_maintenance(&self) -> AppResult<tokio::sync::OwnedMutexGuard<()>> {
        self.runtime
            .jobs
            .system_maintenance_lock
            .clone()
            .try_lock_owned()
            .map_err(|_| {
                AppError::validation_refused(
                    crate::ServiceReason::MaintenanceOperationProgress,
                    "maintenance operation in progress".to_string(),
                )
            })
    }

    pub async fn upstream_scheduler_snapshot(
        &self,
        filter: SchedulerSnapshotFilter,
    ) -> AppResult<SchedulerSnapshot> {
        self.services
            .integrations
            .upstream_scheduler
            .snapshot(filter)
            .await
    }

    pub async fn flush_upstream_scheduler(&self) -> AppResult<()> {
        self.services
            .integrations
            .upstream_scheduler
            .flush_pending()
            .await
    }

    pub fn set_recovery_admin_login_enabled(&self, enabled: bool) {
        self.runtime
            .security
            .recovery_admin_login_enabled
            .store(enabled, std::sync::atomic::Ordering::SeqCst);
    }

    pub(crate) fn recovery_admin_login_enabled(&self) -> bool {
        self.runtime
            .security
            .recovery_admin_login_enabled
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Record that the catalog changed.
    ///
    /// The matcher no longer caches anything — resolution reads the persisted
    /// projection, which the same transaction that writes a title updates — so
    /// there is nothing to invalidate. What remains is the generation counter
    /// the tracked-download sweep compares against, so a download that matched
    /// nothing is re-resolved after a catalog change.
    pub(crate) async fn invalidate_monitored_title_matcher(&self) {
        self.runtime
            .catalog
            .catalog_generation
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// A matcher over the title repository. Cheap: it holds a handle, not a
    /// catalog, so it is built per use rather than cached and invalidated.
    pub(crate) async fn monitored_title_matcher(
        &self,
    ) -> AppResult<Arc<crate::import_title_resolution::MonitoredTitleMatcher>> {
        Ok(Arc::new(self.new_title_matcher()))
    }

    /// [`Self::monitored_title_matcher`] for a pass that hands one matcher to
    /// everything it resolves.
    pub(crate) fn new_title_matcher(
        &self,
    ) -> crate::import_title_resolution::MonitoredTitleMatcher {
        crate::import_title_resolution::MonitoredTitleMatcher::new(
            self.services.catalog.titles.clone(),
        )
        .with_reference_names(self.services.library.reference_bundle.clone())
    }

    pub fn runtime_build_lane(&self) -> BinaryLane {
        self.runtime.environment.build_lane
    }

    pub fn runtime_build_class(&self) -> BinaryClass {
        self.runtime.environment.build_class
    }

    pub(crate) fn runtime_supported_plugin_required_features(&self) -> Arc<HashSet<String>> {
        self.runtime
            .environment
            .supported_plugin_required_features
            .clone()
    }

    pub async fn runtime_performance(&self) -> RuntimePerformanceSnapshot {
        let environment = self.runtime.environment.clone();
        initialize_runtime_performance_snapshot(
            environment.performance_snapshot.as_ref(),
            environment.config_dir.clone(),
            Arc::new(probe_runtime_performance_snapshot),
        )
        .await
    }

    pub fn warm_runtime_performance(&self) {
        let app = self.clone();
        tokio::spawn(async move {
            let _ = app.runtime_performance().await;
        });
    }

    /// Test-only escape hatch for selectively overriding already-assembled services.
    ///
    /// Production assembly should go through `AppServices::builder(...).build()`.
    pub(crate) fn with_test_overrides<F>(&self, configure: F) -> Self
    where
        F: FnOnce(AppServicesBuilder) -> AppServicesBuilder,
    {
        let assembly = configure(AppServicesBuilder {
            services: self.services.clone(),
            runtime: self.runtime.clone(),
            configured: AppServicesBuildConfiguration::default(),
        })
        .build_partial_for_tests();
        Self {
            services: assembly.services,
            runtime: assembly.runtime,
            auth: self.auth.clone(),
            facet_registry: self.facet_registry.clone(),
            pending_import_resolution_locks: self.pending_import_resolution_locks.clone(),
            jwt_signing_keys: self.jwt_signing_keys.clone(),
            jwt_signing_keys_loaded: self.jwt_signing_keys_loaded.clone(),
            jwt_signing_keys_seed_lock: self.jwt_signing_keys_seed_lock.clone(),
            pairing_desk: self.pairing_desk.clone(),
            webauthn: self.webauthn.clone(),
        }
    }

    pub async fn append_domain_event(&self, mut event: NewDomainEvent) -> AppResult<DomainEvent> {
        crate::url_redaction::redact_new_domain_event(&mut event);
        let stored = self.services.events.domain_events.append(event).await?;
        self.publish_stored_domain_event(&stored).await;
        Ok(stored)
    }

    pub async fn publish_stored_domain_event(&self, stored: &DomainEvent) {
        crate::events::metrics::record_domain_event_metrics(stored);
        if should_invalidate_wanted_projection(&stored.payload) {
            self.runtime
                .acquisition
                .invalidate_wanted_projection_cache();
            mark_acquisition_targets_for_event(&self.runtime.acquisition, stored);
        }
        if should_invalidate_monitored_title_matcher(&stored.payload) {
            self.invalidate_monitored_title_matcher().await;
        }
        let _ = self
            .runtime
            .events
            .domain_event_broadcast
            .send(stored.sequence);
        if crate::subtitles::missing::subtitle_missing_follows(stored.payload.event_type()) {
            self.runtime.plugins.subtitle_missing_wake.notify_one();
        }
        if !matches!(stored.stream, scryer_domain::DomainEventStream::User { .. })
            && crate::notifications::dispatcher::notification_event_type(&stored.payload).is_some()
        {
            tracing::debug!(
                sequence = stored.sequence,
                event_type = stored.payload.event_type().as_str(),
                "queued notification dispatcher wake for notification-relevant domain event"
            );
            let _ = self
                .runtime
                .events
                .notification_event_broadcast
                .send(stored.sequence);
        }
        self.maybe_accelerate_discovery_sync_for_scan_completion(stored)
            .await;
        // A request lease's clock starts at the title's first import (spec 0003
        // FR-041). Hooked to the event rather than to the five import paths
        // that append it, so a new import path inherits the behaviour instead
        // of silently leaving leases dormant.
        self.maybe_activate_lifecycle_claims_for_import(stored)
            .await;
        // The quality profile's transcode is queued for what an import
        // brought in, once the import is stored.
        self.maybe_queue_transcodes_for_import(stored).await;
    }

    pub async fn append_domain_events(
        &self,
        mut events: Vec<NewDomainEvent>,
    ) -> AppResult<Vec<DomainEvent>> {
        events
            .iter_mut()
            .for_each(crate::url_redaction::redact_new_domain_event);
        let stored = self
            .services
            .events
            .domain_events
            .append_many(events)
            .await?;
        for event in &stored {
            crate::events::metrics::record_domain_event_metrics(event);
        }
        if stored
            .iter()
            .any(|event| should_invalidate_wanted_projection(&event.payload))
        {
            self.runtime
                .acquisition
                .invalidate_wanted_projection_cache();
            for event in stored
                .iter()
                .filter(|event| should_invalidate_wanted_projection(&event.payload))
            {
                mark_acquisition_targets_for_event(&self.runtime.acquisition, event);
            }
        }
        if stored
            .iter()
            .any(|event| should_invalidate_monitored_title_matcher(&event.payload))
        {
            self.invalidate_monitored_title_matcher().await;
        }
        if let Some(last) = stored.last() {
            let _ = self
                .runtime
                .events
                .domain_event_broadcast
                .send(last.sequence);
        }
        if stored.iter().any(|event| {
            crate::subtitles::missing::subtitle_missing_follows(event.payload.event_type())
        }) {
            self.runtime.plugins.subtitle_missing_wake.notify_one();
        }
        let notification_count = stored
            .iter()
            .filter(|event| {
                !matches!(event.stream, scryer_domain::DomainEventStream::User { .. })
                    && crate::notifications::dispatcher::notification_event_type(&event.payload)
                        .is_some()
            })
            .count();
        if notification_count > 0
            && let Some(last) = stored.last()
        {
            tracing::debug!(
                high_water_sequence = last.sequence,
                batch_len = stored.len(),
                notification_events = notification_count,
                "queued notification dispatcher wake for notification-relevant domain event batch"
            );
            let _ = self
                .runtime
                .events
                .notification_event_broadcast
                .send(last.sequence);
        }
        for event in &stored {
            self.maybe_accelerate_discovery_sync_for_scan_completion(event)
                .await;
            self.maybe_activate_lifecycle_claims_for_import(event).await;
            self.maybe_queue_transcodes_for_import(event).await;
        }
        Ok(stored)
    }

    async fn maybe_accelerate_discovery_sync_for_scan_completion(&self, event: &DomainEvent) {
        let scryer_domain::DomainEventPayload::LibraryScanCompleted(data) = &event.payload else {
            return;
        };
        if data.found_titles <= 0 {
            return;
        }

        match self
            .services
            .library
            .discovery
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
        {
            Ok(Some(state)) if state.last_success_generation_id.is_some() => {}
            Ok(_) => {
                if let Err(error) = self
                    .schedule_discovery_sync_soon_silent(
                        "library_scan_completed_before_first_snapshot",
                    )
                    .await
                {
                    tracing::warn!(
                        error = %error,
                        sequence = event.sequence,
                        facet = event.facet.as_ref().map(MediaFacet::as_str),
                        "failed to accelerate discovery sync after library scan"
                    );
                }
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    sequence = event.sequence,
                    facet = event.facet.as_ref().map(MediaFacet::as_str),
                    "failed to inspect discovery sync state for scan acceleration"
                );
            }
        }
    }

    pub(crate) async fn refresh_import_record_queue_snapshot(&self, import_id: &str) {
        let record = match self
            .services
            .workflow
            .imports
            .get_import_by_id(import_id)
            .await
        {
            Ok(Some(record)) => record,
            Ok(None) => {
                tracing::warn!(
                    import_id,
                    "import record disappeared before queue snapshot refresh"
                );
                return;
            }
            Err(error) => {
                tracing::warn!(import_id, error = %error, "failed to refresh queue snapshot from import record");
                return;
            }
        };
        let overlay = crate::integration::workflow::import_record_result_overlay(&record);
        self.runtime
            .acquisition
            .download_queue_snapshot
            .stage_import_record(&record, overlay)
            .await;
    }

    pub async fn update_import_status_and_notify(
        &self,
        import_id: &str,
        status: ImportStatus,
        result_json: Option<String>,
    ) -> AppResult<()> {
        // A result that waits for a disc copy is written where the copy's
        // end is decided, so the two never cross.
        if let Some(json) = result_json.as_deref()
            && crate::import::workflow::disc_import::result_waits_for_disc_copy(json)
        {
            return self
                .write_disc_import_wait(import_id, status, json.to_string())
                .await;
        }
        self.services
            .workflow
            .imports
            .update_import_status(import_id, status, result_json.clone())
            .await?;
        self.refresh_import_record_queue_snapshot(import_id).await;
        if matches!(status, ImportStatus::Completed | ImportStatus::Failed) {
            let _ = self.runtime.events.import_history_broadcast.send(());
        }

        if let Some(ref json) = result_json
            && let Ok(result) = scryer_codec::json::from_str::<ImportResult>(json)
            && matches!(status, ImportStatus::Failed | ImportStatus::Skipped)
        {
            let title = match result.title_id.as_ref() {
                Some(title_id) => self
                    .services
                    .catalog
                    .titles
                    .get_by_id(title_id)
                    .await?
                    .map(|title| crate::domain_events::title_context_snapshot(&title)),
                None => None,
            };
            let _ = self
                .append_domain_event(import_rejected_event(&result, status, title))
                .await;
        }
        Ok(())
    }

    /// [`Self::update_import_status_and_notify`] for several imports: one
    /// write, one read back for the queue, one read of their titles and one
    /// append of their events.
    pub(crate) async fn update_import_statuses_and_notify(
        &self,
        updates: Vec<crate::ImportStatusUpdate>,
    ) -> AppResult<()> {
        if updates.is_empty() {
            return Ok(());
        }
        let imports = &self.services.workflow.imports;
        imports.update_import_statuses(&updates).await?;
        let ids: Vec<String> = updates
            .iter()
            .map(|update| update.import_id.clone())
            .collect();
        // Imports a write left completed were not rejected: no event for them.
        let mut kept_completed = std::collections::HashSet::new();
        match imports.get_imports_by_ids(&ids).await {
            Ok(records) => {
                for record in &records {
                    if record.status == ImportStatus::Completed {
                        kept_completed.insert(record.id.clone());
                    }
                    let overlay =
                        crate::integration::workflow::import_record_result_overlay(record);
                    self.runtime
                        .acquisition
                        .download_queue_snapshot
                        .stage_import_record(record, overlay)
                        .await;
                }
            }
            Err(error) => {
                tracing::warn!(error = %error, "failed to refresh queue snapshot from import records");
            }
        }
        if updates.iter().any(|update| {
            matches!(
                update.status,
                ImportStatus::Completed | ImportStatus::Failed
            )
        }) {
            let _ = self.runtime.events.import_history_broadcast.send(());
        }
        let rejected: Vec<(ImportResult, ImportStatus)> = updates
            .iter()
            .filter(|update| matches!(update.status, ImportStatus::Failed | ImportStatus::Skipped))
            .filter(|update| !(update.keep_completed && kept_completed.contains(&update.import_id)))
            .filter_map(|update| {
                let json = update.result_json.as_deref()?;
                // A disc title queued for its copy was not rejected: the
                // disc job places it when the copy ends.
                if crate::import::workflow::disc_import::result_waits_for_disc_copy(json) {
                    return None;
                }
                let result = scryer_codec::json::from_str::<ImportResult>(json).ok()?;
                Some((result, update.status))
            })
            .collect();
        if rejected.is_empty() {
            return Ok(());
        }
        let mut title_ids: Vec<String> = rejected
            .iter()
            .filter_map(|(result, _)| result.title_id.clone())
            .collect();
        title_ids.sort_unstable();
        title_ids.dedup();
        let titles: std::collections::HashMap<String, _> = if title_ids.is_empty() {
            std::collections::HashMap::new()
        } else {
            self.services
                .catalog
                .titles
                .get_by_ids(&title_ids)
                .await?
                .into_iter()
                .map(|title| {
                    (
                        title.id.clone(),
                        crate::domain_events::title_context_snapshot(&title),
                    )
                })
                .collect()
        };
        let events = rejected
            .iter()
            .map(|(result, status)| {
                let title = result
                    .title_id
                    .as_ref()
                    .and_then(|title_id| titles.get(title_id).cloned());
                import_rejected_event(result, *status, title)
            })
            .collect();
        let _ = self.append_domain_events(events).await;
        Ok(())
    }

    pub fn publish_settings_changed(&self, changed_keys: Vec<String>) {
        // Availability policies, filler opt-ins and profiles are settings, and
        // each moves the walk's target set.
        if crate::acquisition::target_cache::settings_keys_may_move_targets(&changed_keys) {
            self.runtime.acquisition.target_cache.mark_everything();
        }
        let _ = self
            .runtime
            .events
            .settings_changed_broadcast
            .send(changed_keys);
    }

    pub fn publish_indexers_changed(&self) {
        let _ = self.runtime.events.indexers_changed_broadcast.send(());
    }

    pub fn publish_provider_catalog_changed(&self, families: Vec<ProviderCatalogFamily>) {
        if families.is_empty() {
            return;
        }

        let _ = self
            .runtime
            .events
            .provider_catalog_changed_broadcast
            .send(families);
    }

    pub async fn indexer_query_stats(&self, actor: &User) -> AppResult<Vec<IndexerQueryStats>> {
        let settings_permissions = scryer_domain::AppPermissionMask::from_permissions([
            scryer_domain::AppPermission::ManageSystemSettings,
            scryer_domain::AppPermission::ManageCatalogSettings,
        ]);
        if !self
            .has_any_app_permission(actor, settings_permissions)
            .await?
        {
            return Err(AppError::unauthorized_reason(
                crate::ServiceReason::ActionPermissionDenied,
                "You do not have permission to perform this action".to_string(),
            ));
        }
        Ok(self.services.integrations.indexer_stats.all_stats())
    }

    /// The name a grabbed release's indexer is counted under, for both
    /// `scryer_grabs_total{indexer}` and the trailing-24h indexer stats.
    ///
    /// Search results carry `source`, a display string the plugin adapter
    /// formats as `"<name> (<provider type>)"`, while queries are counted
    /// under the configured indexer name. Counting grabs under the display
    /// string split one indexer into two label values (and made the stats
    /// row's name flip with whichever event came last), so the configured
    /// name is resolved from the indexer id and `source` is only the fallback
    /// for a release whose indexer is gone or was never recorded. A lookup
    /// failure falls back the same way: a metric label must never fail a grab.
    pub(crate) async fn grab_indexer_name(
        &self,
        indexer_id: Option<&str>,
        source: Option<&str>,
    ) -> Option<String> {
        let fallback = || {
            source
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string)
        };
        let Some(indexer_id) = indexer_id.map(str::trim).filter(|id| !id.is_empty()) else {
            return fallback();
        };
        match self
            .services
            .integrations
            .indexer_configs
            .get_by_id(indexer_id)
            .await
        {
            Ok(Some(config)) if !config.name.trim().is_empty() => Some(config.name),
            Ok(_) => fallback(),
            Err(error) => {
                tracing::debug!(
                    indexer_id,
                    error = %error,
                    "indexer config lookup failed while naming a grab; using the release source"
                );
                fallback()
            }
        }
    }

    /// The release facts a grab event carries to history and notifications.
    ///
    /// `parsed` is the parse the grab was scored on when the caller has one;
    /// otherwise the release title is parsed here. `indexer` should be the name
    /// resolved through [`Self::grab_indexer_name`]. A download-client lookup
    /// failure only leaves the client name out: describing a grab must never
    /// fail it.
    pub(crate) async fn grabbed_release_facts(
        &self,
        release_title: &str,
        parsed: Option<&ParsedReleaseMetadata>,
        size_bytes: Option<i64>,
        source_kind: Option<DownloadSourceKind>,
        indexer: Option<String>,
        download_client_id: Option<&str>,
    ) -> scryer_domain::GrabbedReleaseFacts {
        let parsed_here;
        let parsed = match parsed {
            Some(parsed) => parsed,
            None => {
                parsed_here = parse_release_metadata(release_title);
                &parsed_here
            }
        };
        let protocol = source_kind.map(|kind| {
            if crate::delay_profile::is_usenet_source(Some(kind)) {
                "usenet".to_string()
            } else {
                "torrent".to_string()
            }
        });
        let download_client_name = match download_client_id
            .map(str::trim)
            .filter(|id| !id.is_empty())
        {
            Some(client_id) => match self
                .services
                .integrations
                .download_client_configs
                .get_by_id(client_id)
                .await
            {
                Ok(Some(config)) => Some(config.name).filter(|name| !name.trim().is_empty()),
                Ok(None) => None,
                Err(error) => {
                    tracing::debug!(
                        client_id,
                        error = %error,
                        "download client lookup failed while describing a grab"
                    );
                    None
                }
            },
            None => None,
        };

        scryer_domain::GrabbedReleaseFacts {
            scoring: None,
            quality: parsed.quality.clone(),
            release_group: parsed.release_group.clone(),
            audio_languages: parsed.languages_audio.clone(),
            dual_audio: Some(parsed.is_dual_audio),
            size_bytes,
            protocol,
            indexer: indexer.filter(|name| !name.trim().is_empty()),
            download_client_name,
        }
    }

    /// Count one release grabbed through `indexer_id` toward that indexer's
    /// trailing-24h grab total.
    ///
    /// Call this only after a download client has *accepted* the submission;
    /// failed submissions are not grabs. A submission with no indexer identity
    /// (a manual push, or a release whose provider Scryer never recorded) is
    /// skipped rather than bucketed under a placeholder, so the dashboard's
    /// per-indexer column stays attributable.
    pub(crate) fn record_indexer_grab(&self, indexer_id: Option<&str>, indexer_name: Option<&str>) {
        let Some(indexer_id) = indexer_id.map(str::trim).filter(|id| !id.is_empty()) else {
            return;
        };
        let indexer_name = indexer_name
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or(indexer_id);
        self.services
            .integrations
            .indexer_stats
            .record_grab(indexer_id, indexer_name);
    }

    pub(crate) async fn admit_indexer_monthly_grab(
        &self,
        indexer_id: Option<&str>,
    ) -> AppResult<()> {
        let Some(indexer_id) = indexer_id
            .map(str::trim)
            .filter(|id| !id.is_empty() && crate::indexer_error_history_is_persistable(id))
        else {
            return Ok(());
        };
        self.services
            .integrations
            .indexer_stats
            .admit_monthly_grab(indexer_id, self.runtime.environment.now())
            .await
    }

    /// Whether an automatic grab from this indexer is already known to be
    /// refused by a monthly limit. A memory read: automatic passes use it to
    /// pass a capped indexer's release over before writing anything for it.
    /// Operator grabs do not; they go through admission and get the refusal.
    pub(crate) fn indexer_monthly_grab_refused_now(&self, indexer_id: Option<&str>) -> bool {
        let Some(indexer_id) = indexer_id
            .map(str::trim)
            .filter(|id| !id.is_empty() && crate::indexer_error_history_is_persistable(id))
        else {
            return false;
        };
        self.services
            .integrations
            .indexer_stats
            .monthly_grab_refusal_remembered(indexer_id, self.runtime.environment.now())
    }

    pub async fn cached_health_check_results(
        &self,
        actor: &User,
    ) -> AppResult<Vec<HealthCheckResult>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        Ok(self.runtime.health.results.read().await.clone())
    }

    pub async fn list_import_history(
        &self,
        actor: &User,
        limit: usize,
    ) -> AppResult<Vec<ImportRecord>> {
        let allowed_library_ids = self
            .require_privileged_library_ids(actor, None)
            .await?
            .into_iter()
            .collect::<std::collections::HashSet<_>>();
        let records = self.services.workflow.imports.list_imports(limit).await?;
        let title_ids = records
            .iter()
            .map(import_record_title_id)
            .collect::<Vec<_>>();
        let mut distinct = title_ids.iter().flatten().cloned().collect::<Vec<_>>();
        distinct.sort();
        distinct.dedup();
        // One read for every title the page names; a title that no longer
        // exists has no library and its imports stay hidden.
        let library_by_title = if distinct.is_empty() {
            std::collections::HashMap::new()
        } else {
            self.services
                .catalog
                .titles
                .list_library_ids_for_titles(&distinct)
                .await?
                .into_iter()
                .collect::<std::collections::HashMap<_, _>>()
        };
        Ok(records
            .into_iter()
            .zip(title_ids)
            .filter(|(_, title_id)| {
                title_id
                    .as_ref()
                    .and_then(|title_id| library_by_title.get(title_id))
                    .is_some_and(|library_id| allowed_library_ids.contains(library_id))
            })
            .map(|(record, _)| record)
            .collect())
    }

    async fn require_privileged_access_for_title(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<()> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        self.require_privileged_library_access(actor, &title.library_id)
            .await
    }

    /// What opens metadata search and the film and series lookups a requester
    /// uses: browsing a library, requesting into one, or managing its titles.
    const METADATA_SEARCH_PERMISSIONS: &'static [scryer_domain::LibraryPermission] = &[
        scryer_domain::LibraryPermission::View,
        scryer_domain::LibraryPermission::Request,
        scryer_domain::LibraryPermission::ManageTitles,
    ];

    /// For each metadata search result, the libraries of its facet that
    /// already hold a title carrying one of its external ids, limited to the
    /// libraries the actor may view, request into or manage titles in.
    ///
    /// Identities match the way a request submit refuses a title already in
    /// its target library: source lowercased, value trimmed, kind ignored.
    /// Only the ids the search item carries are used; nothing is fetched to
    /// enrich them. One batched read covers every result, and an actor with
    /// no such library, or results with no ids, read nothing.
    pub async fn metadata_search_library_presence(
        &self,
        actor: &User,
        items: &[(MediaFacet, &[ExternalId])],
    ) -> AppResult<Vec<Vec<String>>> {
        let mut presence = vec![Vec::new(); items.len()];
        if items.is_empty() {
            return Ok(presence);
        }
        let context = self.library_permission_context(actor, None).await?;
        let eligible = context
            .libraries_with_any(Self::METADATA_SEARCH_PERMISSIONS)
            .map(|library| (library.id.clone(), library.facet.clone()))
            .collect::<Vec<_>>();
        if eligible.is_empty() {
            return Ok(presence);
        }

        let item_lookups = items
            .iter()
            .map(|(facet, external_ids)| {
                if !eligible
                    .iter()
                    .any(|(_, library_facet)| library_facet == facet)
                {
                    return Vec::new();
                }
                external_ids
                    .iter()
                    .filter_map(|external_id| {
                        let source = external_id.source.trim().to_ascii_lowercase();
                        let value = external_id.value.trim().to_string();
                        (!source.is_empty() && !value.is_empty()).then(|| {
                            crate::TitleExternalIdPresenceLookup {
                                facet: facet.clone(),
                                source,
                                value,
                            }
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let lookups = item_lookups
            .iter()
            .flatten()
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if lookups.is_empty() {
            return Ok(presence);
        }
        let library_ids = eligible
            .iter()
            .map(|(library_id, _)| library_id.clone())
            .collect::<Vec<_>>();
        let found = self
            .services
            .catalog
            .titles
            .list_existing_external_ids_in_libraries(&library_ids, &lookups)
            .await?;

        let library_order = eligible
            .iter()
            .enumerate()
            .map(|(index, (library_id, facet))| (library_id.as_str(), (index, facet)))
            .collect::<HashMap<_, _>>();
        let mut holders_by_lookup =
            HashMap::<&crate::TitleExternalIdPresenceLookup, Vec<usize>>::new();
        for hit in &found {
            // A library of another facet never answers for this result, and
            // a library outside the eligible set was never asked about.
            if let Some((index, facet)) = library_order.get(hit.library_id.as_str())
                && **facet == hit.lookup.facet
            {
                holders_by_lookup
                    .entry(&hit.lookup)
                    .or_default()
                    .push(*index);
            }
        }
        for (lookups, holders) in item_lookups.iter().zip(presence.iter_mut()) {
            let mut indices = lookups
                .iter()
                .filter_map(|lookup| holders_by_lookup.get(lookup))
                .flatten()
                .copied()
                .collect::<Vec<_>>();
            indices.sort_unstable();
            indices.dedup();
            *holders = indices
                .into_iter()
                .map(|index| eligible[index].0.clone())
                .collect();
        }
        Ok(presence)
    }

    /// Refuses with `LIBRARY_ACCESS_DENIED` unless the actor holds at least
    /// one of `permissions` on some library, read once for all of them.
    async fn require_any_library_permission_for_service(
        &self,
        actor: &User,
        permissions: &[scryer_domain::LibraryPermission],
    ) -> AppResult<()> {
        if !self
            .library_permission_context(actor, None)
            .await?
            .has_any_library_with_any(permissions)
        {
            Err(AppError::unauthorized_reason(
                crate::ServiceReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ))
        } else {
            Ok(())
        }
    }

    async fn derive_wanted_item_library_id(
        &self,
        wanted: &AcquisitionScopeState,
    ) -> AppResult<String> {
        if let Some(library_id) = wanted.library_id.as_deref() {
            return Ok(library_id.to_string());
        }
        self.services
            .catalog
            .titles
            .get_by_id(&wanted.title_id)
            .await?
            .map(|title| title.library_id)
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", wanted.title_id),
                )
            })
    }

    /// Retain only the acquisition scope states whose owning library the actor
    /// holds `permission` on. Mirrors the per-item permission derivation used by
    /// `get_wanted_item` / `get_wanted_item_for_management` (the joined
    /// `library_id` is the title's library), silently dropping forbidden or
    /// orphaned rows for batch/dataloader callers.
    pub(crate) async fn filter_wanted_items_for_permission(
        &self,
        actor: &User,
        items: Vec<AcquisitionScopeState>,
        permission: scryer_domain::LibraryPermission,
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let allowed_library_ids = self
            .authorized_library_ids(actor, None, permission)
            .await?
            .into_iter()
            .collect::<std::collections::HashSet<_>>();
        if allowed_library_ids.is_empty() {
            return Ok(Vec::new());
        }
        Ok(items
            .into_iter()
            .filter(|item| {
                item.library_id
                    .as_deref()
                    .is_some_and(|library_id| allowed_library_ids.contains(library_id))
            })
            .collect())
    }

    /// [`Self::filter_wanted_items_for_permission`] for privileged library
    /// access: wanted state, release decisions and grab history are reserved
    /// for actors who can manage the owning library's titles.
    pub(crate) async fn filter_wanted_items_for_privileged_access(
        &self,
        actor: &User,
        items: Vec<AcquisitionScopeState>,
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let allowed_library_ids = self
            .privileged_library_ids(actor, None)
            .await?
            .into_iter()
            .collect::<std::collections::HashSet<_>>();
        if allowed_library_ids.is_empty() {
            return Ok(Vec::new());
        }
        Ok(items
            .into_iter()
            .filter(|item| {
                item.library_id
                    .as_deref()
                    .is_some_and(|library_id| allowed_library_ids.contains(library_id))
            })
            .collect())
    }

    pub async fn find_download_submission_by_client_item_id(
        &self,
        actor: &User,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<DownloadSubmission>> {
        let submission = self
            .services
            .workflow
            .download_submissions
            .find_by_client_item_id(&ClientJobLocator::new(
                client_id,
                client_type,
                download_client_item_id,
            ))
            .await?;
        if let Some(submission) = submission.as_ref() {
            self.require_privileged_access_for_title(actor, &submission.title_id)
                .await?;
        }
        Ok(submission)
    }

    pub async fn search_metadata(
        &self,
        actor: &User,
        query: &str,
        type_hint: &str,
        limit: i32,
        language: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        self.require_any_library_permission_for_service(actor, Self::METADATA_SEARCH_PERMISSIONS)
            .await?;
        // Every kind goes through the title surface: a series SMG knows only
        // from TMDB has no TVDB id and is reachable nowhere else.
        let kind = type_hint.trim().to_ascii_lowercase();
        let adult_titles = self.adult_titles_for(actor).await?;
        let mut results = self
            .services
            .library
            .metadata_gateway
            .search_titles(query, &kind, limit, language, year, adult_titles)
            .await?;
        // The gateway was asked to leave them out. Its marks are followed too,
        // so what the user is shown never rests on that request alone.
        results.retain(|item| adult_titles.shows(item.is_adult));
        Ok(results)
    }

    pub async fn search_metadata_tvdb(
        &self,
        actor: &User,
        query: &str,
        type_hint: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        self.require_any_library_permission_for_service(
            actor,
            &[scryer_domain::LibraryPermission::View],
        )
        .await?;
        self.services
            .library
            .metadata_gateway
            .search_tvdb(query, type_hint, year)
            .await
    }

    pub async fn search_metadata_batch(
        &self,
        actor: &User,
        queries: &[MetadataSearchQuery],
        language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        self.require_any_library_permission_for_service(
            actor,
            &[scryer_domain::LibraryPermission::View],
        )
        .await?;
        self.services
            .library
            .metadata_gateway
            .search_tvdb_batch(queries, language)
            .await
    }

    pub async fn search_metadata_multi(
        &self,
        actor: &User,
        query: &str,
        limit: i32,
        language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        self.require_any_library_permission_for_service(actor, Self::METADATA_SEARCH_PERMISSIONS)
            .await?;
        let adult_titles = self.adult_titles_for(actor).await?;
        let mut results = self
            .services
            .library
            .metadata_gateway
            .search_titles_multi(query, limit, language, adult_titles)
            .await?;
        for items in [&mut results.movies, &mut results.series, &mut results.anime] {
            items.retain(|item| adult_titles.shows(item.is_adult));
        }
        Ok(results)
    }

    pub async fn get_metadata_movie(
        &self,
        actor: &User,
        tvdb_id: i64,
        language: &str,
    ) -> AppResult<MovieMetadata> {
        self.require_any_library_permission_for_service(
            actor,
            &[scryer_domain::LibraryPermission::View],
        )
        .await?;
        self.services
            .library
            .metadata_gateway
            .get_movie(tvdb_id, language)
            .await
    }

    pub async fn get_metadata_movie_by_ref(
        &self,
        actor: &User,
        movie_ref: &MovieTitleRef,
        language: &str,
    ) -> AppResult<MovieMetadata> {
        self.require_any_library_permission_for_service(actor, Self::METADATA_SEARCH_PERMISSIONS)
            .await?;
        if movie_ref.smg_id.is_none()
            && movie_ref.tvdb_id.is_none()
            && movie_ref.tmdb_id.is_none()
            && movie_ref
                .imdb_id
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
        {
            return Err(AppError::validation_refused(
                crate::ServiceReason::TitleIdentityRequired,
                "a title identity is required",
            ));
        }

        let result = self
            .get_movie_titles_for_current_release_market(std::slice::from_ref(movie_ref), language)
            .await?;
        result.by_ref_index.get(&0).cloned().ok_or_else(|| {
            AppError::not_found_reason(
                crate::ServiceReason::MovieMetadataResponseMissingTitleNotFound,
                "movie metadata response missing title",
            )
        })
    }

    /// The trailers of one title, by its gateway title id. Read only when a
    /// caller shows them; nothing about a title's own metadata load asks for it.
    pub async fn get_metadata_title_trailers(
        &self,
        actor: &User,
        smg_title_id: i64,
        language: &str,
    ) -> AppResult<Vec<crate::TitleTrailer>> {
        self.require_any_library_permission_for_service(actor, Self::METADATA_SEARCH_PERMISSIONS)
            .await?;
        if smg_title_id <= 0 {
            return Err(AppError::validation_refused(
                crate::ServiceReason::TitleIdsOutOfRange,
                "title ids must be positive",
            ));
        }
        self.services
            .library
            .metadata_gateway
            .title_trailers(smg_title_id, language)
            .await
    }

    /// Where one title can be watched, by its gateway title id, in the country
    /// discovery is read for. Read only when a caller shows it.
    pub async fn get_metadata_title_watch_providers(
        &self,
        actor: &User,
        smg_title_id: i64,
        language: &str,
    ) -> AppResult<Vec<crate::TitleWatchProvider>> {
        self.require_any_library_permission_for_service(actor, Self::METADATA_SEARCH_PERMISSIONS)
            .await?;
        if smg_title_id <= 0 {
            return Err(AppError::validation_refused(
                crate::ServiceReason::TitleIdsOutOfRange,
                "title ids must be positive",
            ));
        }
        let country = self.discovery_country().await?;
        self.services
            .library
            .metadata_gateway
            .title_watch_providers(smg_title_id, language, country.as_str())
            .await
    }

    /// Fetch one series by whichever identity the caller holds, in the order
    /// SMG title id, TVDB id, TMDB id, IMDb id, then the anime catalogues' ids.
    /// SMG's title surface answers every series, including one with no TVDB id
    /// whose data comes from TMDB or the anime catalogues; provider ids
    /// are resolved to an SMG title id first. There is no legacy fallback.
    pub async fn get_metadata_series_by_ref(
        &self,
        actor: &User,
        series_ref: &SeriesTitleRef,
        language: &str,
        include_episodes: bool,
    ) -> AppResult<SeriesMetadata> {
        self.require_any_library_permission_for_service(actor, Self::METADATA_SEARCH_PERMISSIONS)
            .await?;
        let ids = [
            series_ref.smg_id,
            series_ref.tvdb_id,
            series_ref.tmdb_id,
            series_ref.anidb_id,
            series_ref.mal_id,
            series_ref.anilist_id,
        ];
        if ids.iter().all(Option::is_none)
            && series_ref
                .imdb_id
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
        {
            return Err(AppError::validation_refused(
                crate::ServiceReason::TitleIdentityRequired,
                "a title identity is required",
            ));
        }
        if ids.into_iter().flatten().any(|id| id <= 0) {
            return Err(AppError::validation_refused(
                crate::ServiceReason::TitleIdsOutOfRange,
                "title ids must be positive",
            ));
        }
        crate::catalog_workflow::fetch_series_by_ref(
            self.services.library.metadata_gateway.as_ref(),
            series_ref,
            language,
            include_episodes,
            false,
        )
        .await
        .map(|(series, _)| series)
    }

    pub async fn list_title_media_files(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<Vec<TitleMediaFile>> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::View,
        )
        .await?;
        let files = self
            .services
            .library
            .media_files
            .list_media_files_for_title(title_id)
            .await?;
        self.redact_media_files_for_library(actor, &title.library_id, files)
            .await
    }

    pub async fn list_episode_media_files(
        &self,
        actor: &User,
        title_id: &str,
        episode_id: &str,
    ) -> AppResult<Vec<TitleMediaFile>> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::View,
        )
        .await?;
        let privileged = self
            .has_privileged_library_access(actor, &title.library_id)
            .await?;

        let episode_ids = vec![episode_id.to_string()];
        let scoped_files = self
            .services
            .library
            .media_files
            .list_live_media_files_for_episode_ids(title_id, &episode_ids)
            .await?;

        Ok(scoped_files
            .into_iter()
            .filter_map(|scoped_file| {
                if !scoped_file
                    .episode_ids
                    .iter()
                    .any(|scoped_episode_id| scoped_episode_id == episode_id)
                {
                    return None;
                }

                let is_primary = scoped_file
                    .primary_episode_ids
                    .iter()
                    .any(|primary_episode_id| primary_episode_id == episode_id);
                let mut media_file = scoped_file.media_file;
                media_file.episode_id = Some(episode_id.to_string());
                media_file.role = if is_primary {
                    crate::MediaFileRole::Primary
                } else {
                    crate::MediaFileRole::Additional
                };
                Some(if privileged {
                    media_file
                } else {
                    media_file.redacted_for_viewer()
                })
            })
            .collect())
    }

    /// Batch variant of [`Self::list_episode_media_files`] for one title:
    /// one permission check and one scoped-files fetch cover every requested
    /// episode id, grouped per episode. A missing or non-`View`-visible title
    /// yields an empty map (silent drop, matching the loader-facing batches).
    pub async fn list_episode_media_files_for_title(
        &self,
        actor: &User,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, Vec<TitleMediaFile>>> {
        Ok(self
            .list_episode_media_files_for_titles(
                actor,
                &[(title_id.to_string(), episode_ids.to_vec())],
            )
            .await?
            .into_iter()
            .map(|((_, episode_id), files)| (episode_id, files))
            .collect())
    }

    /// [`Self::list_episode_media_files_for_title`] for several titles at once,
    /// keyed `(title id, episode id)`: one library lookup and one files read
    /// for the whole batch.
    pub async fn list_episode_media_files_for_titles(
        &self,
        actor: &User,
        requests: &[(String, Vec<String>)],
    ) -> AppResult<std::collections::HashMap<(String, String), Vec<TitleMediaFile>>> {
        let requests = requests
            .iter()
            .filter(|(_, episode_ids)| !episode_ids.is_empty())
            .cloned()
            .collect::<Vec<_>>();
        if requests.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let title_ids = requests
            .iter()
            .map(|(title_id, _)| title_id.clone())
            .collect::<Vec<_>>();
        let library_by_title = self
            .services
            .catalog
            .titles
            .list_library_ids_for_titles(&title_ids)
            .await?
            .into_iter()
            .collect::<std::collections::HashMap<_, _>>();
        let allowed_library_ids = self
            .authorized_library_ids(actor, None, scryer_domain::LibraryPermission::View)
            .await?;
        let mut privileged_by_library = std::collections::HashMap::new();
        let mut visible = Vec::new();
        for (title_id, episode_ids) in requests {
            let Some(library_id) = library_by_title.get(&title_id) else {
                continue;
            };
            if !allowed_library_ids.contains(library_id) {
                continue;
            }
            if !privileged_by_library.contains_key(library_id) {
                let privileged = self
                    .has_privileged_library_access(actor, library_id)
                    .await?;
                privileged_by_library.insert(library_id.clone(), privileged);
            }
            visible.push((title_id, episode_ids));
        }
        if visible.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let scoped_by_title = self
            .services
            .library
            .media_files
            .list_live_media_files_for_titles_episode_ids(&visible)
            .await?;

        let mut files_by_episode: std::collections::HashMap<(String, String), Vec<TitleMediaFile>> =
            std::collections::HashMap::new();
        for (title_id, scoped_files) in scoped_by_title {
            let privileged = library_by_title
                .get(&title_id)
                .and_then(|library_id| privileged_by_library.get(library_id))
                .copied()
                .unwrap_or(false);
            let episode_ids = visible
                .iter()
                .filter(|(id, _)| *id == title_id)
                .flat_map(|(_, episode_ids)| episode_ids.iter())
                .collect::<Vec<_>>();
            Self::group_scoped_files_by_episode(
                &title_id,
                scoped_files,
                &episode_ids,
                privileged,
                &mut files_by_episode,
            );
        }
        Ok(files_by_episode)
    }

    fn group_scoped_files_by_episode(
        title_id: &str,
        scoped_files: Vec<crate::EpisodeScopedMediaFile>,
        episode_ids: &[&String],
        privileged: bool,
        files_by_episode: &mut std::collections::HashMap<(String, String), Vec<TitleMediaFile>>,
    ) {
        for scoped_file in scoped_files {
            for &episode_id in episode_ids {
                if scoped_file
                    .episode_ids
                    .iter()
                    .any(|scoped_episode_id| scoped_episode_id == episode_id)
                {
                    let mut media_file = scoped_file.media_file.clone();
                    media_file.episode_id = Some(episode_id.clone());
                    media_file.role = if scoped_file
                        .primary_episode_ids
                        .iter()
                        .any(|primary_episode_id| primary_episode_id == episode_id)
                    {
                        crate::MediaFileRole::Primary
                    } else {
                        crate::MediaFileRole::Additional
                    };
                    files_by_episode
                        .entry((title_id.to_string(), episode_id.clone()))
                        .or_default()
                        .push(if privileged {
                            media_file
                        } else {
                            media_file.redacted_for_viewer()
                        });
                }
            }
        }
    }

    pub async fn get_title_wanted_item(
        &self,
        actor: &User,
        title_id: &str,
        episode_id: Option<&str>,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        self.require_privileged_library_access(actor, &title.library_id)
            .await?;
        self.services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_for_title(title_id, episode_id)
            .await
    }

    /// Batch variant of [`Self::get_title_wanted_item`]: returns every acquisition
    /// scope state for the subset of `title_ids` in libraries the actor holds
    /// privileged access to. Other titles are silently dropped. Callers key the
    /// flat result by `(title_id, episode_id)`.
    pub async fn get_title_wanted_items_for_titles(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let privileged_library_ids = self
            .privileged_library_ids(actor, None)
            .await?
            .into_iter()
            .collect::<std::collections::HashSet<_>>();
        if privileged_library_ids.is_empty() {
            return Ok(Vec::new());
        }
        let visible_title_ids = self
            .get_titles_by_ids(actor, title_ids)
            .await?
            .into_iter()
            .filter(|title| privileged_library_ids.contains(&title.library_id))
            .map(|title| title.id)
            .collect::<Vec<_>>();
        if visible_title_ids.is_empty() {
            return Ok(Vec::new());
        }
        self.services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states_for_title_ids(&visible_title_ids)
            .await
    }

    pub async fn get_title_for_management(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<Option<Title>> {
        let title = self.services.catalog.titles.get_by_id(title_id).await?;
        if let Some(title) = title.as_ref() {
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
        }
        Ok(title)
    }

    pub async fn get_wanted_item_for_management(
        &self,
        actor: &User,
        wanted_item_id: &str,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        let wanted = self
            .services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_by_id(wanted_item_id)
            .await?;
        if let Some(wanted) = wanted.as_ref() {
            let library_id = self.derive_wanted_item_library_id(wanted).await?;
            self.require_library_permission(
                actor,
                &library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
        }
        Ok(wanted)
    }

    /// Batch variant of [`Self::get_wanted_item_for_management`]: loads wanted
    /// items by id and silently drops those the actor cannot manage.
    pub async fn get_wanted_items_by_ids_for_management(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let items = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states_by_ids(ids)
            .await?;
        self.filter_wanted_items_for_permission(
            actor,
            items,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await
    }

    pub async fn get_title_for_download_actions(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<Option<Title>> {
        let title = self.services.catalog.titles.get_by_id(title_id).await?;
        if let Some(title) = title.as_ref() {
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
        }
        Ok(title)
    }

    pub async fn get_completed_download(
        &self,
        actor: &User,
        download_client_item_id: &str,
    ) -> AppResult<CompletedDownload> {
        if self
            .authorized_library_ids(
                actor,
                None,
                scryer_domain::LibraryPermission::ResolveImports,
            )
            .await?
            .is_empty()
        {
            return Err(AppError::unauthorized_reason(
                crate::ServiceReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ));
        }
        let download_client_item_id = download_client_item_id.trim();
        if download_client_item_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::ServiceReason::DownloadClientItemIdRequired,
                "download client item id is required",
            ));
        }

        self.services
            .integrations
            .download_client
            .list_completed_downloads()
            .await?
            .into_iter()
            .find(|download| download.download_client_item_id == download_client_item_id)
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::ServiceReason::CompletedDownloadNotFound,
                    format!("completed download {download_client_item_id}"),
                )
            })
    }

    pub async fn connect_library_scan_tracker(&self) {
        self.runtime
            .library
            .library_scan_tracker
            .set_job_run_tracker(self.runtime.jobs.job_run_tracker.clone())
            .await;
    }

    pub fn wake_title_image_loops(&self) {
        self.runtime.catalog.poster_wake.notify_one();
        self.runtime.catalog.fanart_wake.notify_one();
    }

    pub async fn primary_enabled_download_client_config(
        &self,
    ) -> AppResult<Option<DownloadClientConfig>> {
        Ok(self
            .services
            .integrations
            .download_client_configs
            .list(None)
            .await?
            .into_iter()
            .filter(|config| config.is_enabled)
            .min_by_key(|config| config.client_priority))
    }

    /// The proxy assigned to a download client, for background workers that
    /// hold no actor.
    ///
    /// Fail-closed like the router's own resolution: an assignment that names
    /// a missing or disabled proxy is an error, so the caller stops rather than
    /// egressing directly.
    pub async fn proxy_config_for_download_client(
        &self,
        config: &DownloadClientConfig,
    ) -> AppResult<Option<scryer_domain::ProxyConfig>> {
        let Some(id) = config
            .proxy_config_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
        else {
            return Ok(None);
        };
        let proxy = self
            .services
            .integrations
            .proxy_configs
            .get_by_id(id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(crate::ServiceReason::DownloadClientReferencesProxyConfigurationWhichNotFound, format!(
                    "download client {} references proxy configuration {id}, which was not found",
                    config.id
                ))
            })?;
        if !proxy.is_enabled {
            return Err(AppError::validation_refused(
                crate::ServiceReason::DownloadClientAssignedProxyWhichDisabled,
                format!(
                    "download client {} is assigned proxy {id}, which is disabled",
                    config.id
                ),
            ));
        }
        Ok(Some(proxy))
    }

    pub async fn active_library_scan_sessions(&self) -> Vec<LibraryScanSession> {
        self.runtime
            .library
            .library_scan_tracker
            .list_active()
            .await
    }

    pub fn user_rules_engine_snapshot(&self) -> scryer_rules::UserRulesEngine {
        self.services
            .customization
            .user_rules
            .read()
            .unwrap()
            .clone()
    }
}

/// The title an import belongs to: the one its result names, else the one a
/// manual import request named.
pub(crate) fn import_record_title_id(record: &ImportRecord) -> Option<String> {
    record
        .result_json
        .as_deref()
        .and_then(|json| scryer_codec::json::from_str::<scryer_domain::ImportResult>(json).ok())
        .and_then(|result| result.title_id)
        .or_else(|| {
            scryer_codec::json::from_str::<crate::ManualImportRequestPayload>(&record.payload_json)
                .ok()
                .and_then(|payload| payload.title_id)
        })
}

fn should_invalidate_wanted_projection(payload: &scryer_domain::DomainEventPayload) -> bool {
    use scryer_domain::DomainEventPayload;

    match payload {
        DomainEventPayload::TitleAdded(_)
        | DomainEventPayload::TitleUpdated(_)
        | DomainEventPayload::TitleRematched(_)
        | DomainEventPayload::TitleDeleted(_)
        | DomainEventPayload::MetadataHydrationUpdated(_)
        | DomainEventPayload::MediaFileImported(_)
        | DomainEventPayload::MediaFileAnalyzed(_)
        | DomainEventPayload::MediaFileRenamed(_)
        | DomainEventPayload::MediaFileReassigned(_)
        | DomainEventPayload::MediaFileReleaseRecorded(_)
        | DomainEventPayload::FilmFileLinked(_)
        | DomainEventPayload::FilmFileLinkBroken(_)
        | DomainEventPayload::FilmFileLinkCleared(_)
        | DomainEventPayload::MediaFileDeleted(_)
        | DomainEventPayload::MediaFileRestored(_)
        | DomainEventPayload::MediaFileUpgraded(_)
        | DomainEventPayload::LibraryScanTitleDiscovered(_)
        | DomainEventPayload::LibraryScanDeltaRecorded(_)
        | DomainEventPayload::LibraryScanCompleted(_) => true,
        DomainEventPayload::ConfigurationChanged(data) => matches!(
            data.resource_type.trim().to_ascii_lowercase().as_str(),
            "quality_profile" | "quality_profiles" | "quality_definition" | "quality_definitions"
        ),
        _ => false,
    }
}

/// The same events that retire the wanted projection change the background
/// walk's target set: an event on a title's stream re-derives that title, a
/// scan or a profile change re-derives what it can move.
fn mark_acquisition_targets_for_event(
    acquisition: &crate::services::runtime::AppRuntimeAcquisitionState,
    stored: &DomainEvent,
) {
    use scryer_domain::{DomainEventPayload, DomainEventStream};

    let cache = &acquisition.target_cache;
    match (&stored.payload, &stored.stream) {
        (DomainEventPayload::ConfigurationChanged(_), _) => cache.mark_everything(),
        (_, DomainEventStream::Title { title_id }) => cache.mark_title(title_id),
        _ => cache.mark_all_missing(),
    }
}

fn should_invalidate_monitored_title_matcher(payload: &scryer_domain::DomainEventPayload) -> bool {
    matches!(
        payload,
        scryer_domain::DomainEventPayload::TitleAdded(_)
            | scryer_domain::DomainEventPayload::TitleUpdated(_)
            | scryer_domain::DomainEventPayload::TitleDeleted(_)
    )
}

pub(super) type RuntimePerformanceProbe =
    Arc<dyn Fn(PathBuf) -> RuntimePerformanceSnapshot + Send + Sync + 'static>;

pub(super) async fn initialize_runtime_performance_snapshot(
    cell: &OnceCell<RuntimePerformanceSnapshot>,
    config_dir: Arc<PathBuf>,
    probe: RuntimePerformanceProbe,
) -> RuntimePerformanceSnapshot {
    cell.get_or_init(|| async move {
        let config_dir_for_probe = config_dir.as_ref().clone();
        let config_dir_for_log = config_dir_for_probe.clone();
        let snapshot =
            match tokio::task::spawn_blocking(move || (probe)(config_dir_for_probe)).await {
                Ok(snapshot) => snapshot,
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        "runtime performance probe task failed; using conservative slow defaults"
                    );
                    RuntimePerformanceSnapshot::slow()
                }
            };
        tracing::info!(
            cpu_class = %snapshot.cpu_class,
            config_io_class = %snapshot.config_io_class,
            cpu_probe_elapsed_ms = snapshot.cpu_probe_elapsed_ms,
            config_io_probe_elapsed_ms = snapshot.config_io_probe_elapsed_ms,
            config_dir = %config_dir_for_log.display(),
            "runtime performance probe settled"
        );
        snapshot
    })
    .await
    .clone()
}

pub(super) fn probe_runtime_performance_snapshot(
    config_dir: PathBuf,
) -> RuntimePerformanceSnapshot {
    let (cpu_class, cpu_probe_elapsed_ms) = probe_cpu_performance();
    let (config_io_class, config_io_probe_elapsed_ms) = probe_config_io_performance(&config_dir);
    RuntimePerformanceSnapshot {
        cpu_class,
        config_io_class,
        cpu_probe_elapsed_ms,
        config_io_probe_elapsed_ms,
    }
}

pub(super) fn classify_cpu_elapsed(elapsed: std::time::Duration) -> RuntimePerformanceClass {
    if elapsed <= std::time::Duration::from_millis(125) {
        RuntimePerformanceClass::Fast
    } else {
        RuntimePerformanceClass::Slow
    }
}

pub(super) fn probe_cpu_performance() -> (RuntimePerformanceClass, Option<u64>) {
    const CPU_PROBE_BYTES: usize = 8 * 1024 * 1024;
    const CPU_PROBE_PASSES: usize = 32;
    const SLOW_CAP: std::time::Duration = std::time::Duration::from_millis(250);

    let mut buffer = vec![0_u64; CPU_PROBE_BYTES / std::mem::size_of::<u64>()];
    let start = std::time::Instant::now();
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;

    for pass in 0..CPU_PROBE_PASSES {
        for word in &mut buffer {
            state = state
                .wrapping_add(0xA076_1D64_78BD_642F_u64 ^ (pass as u64))
                .rotate_left(13);
            let mixed = state ^ word.rotate_left((state & 31) as u32) ^ 0xE703_7ED1_A0B4_28DB_u64;
            *word = word.wrapping_add(mixed).rotate_left(7) ^ mixed;
            std::hint::black_box(*word);
        }

        if start.elapsed() > SLOW_CAP {
            let elapsed_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
            return (RuntimePerformanceClass::Slow, Some(elapsed_ms));
        }
    }

    std::hint::black_box(state);
    let elapsed = start.elapsed();
    let elapsed_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
    (classify_cpu_elapsed(elapsed), Some(elapsed_ms))
}

pub(super) fn classify_config_io_elapsed(elapsed: std::time::Duration) -> RuntimePerformanceClass {
    if elapsed <= std::time::Duration::from_millis(200) {
        RuntimePerformanceClass::Fast
    } else {
        RuntimePerformanceClass::Slow
    }
}

pub(super) fn probe_config_io_performance(
    config_dir: &Path,
) -> (RuntimePerformanceClass, Option<u64>) {
    const PAYLOAD_BYTES: usize = 8 * 1024 * 1024;
    const CHUNK_BYTES: usize = 1024 * 1024;
    const SLOW_CAP: std::time::Duration = std::time::Duration::from_millis(500);

    let disk = crate::disk::Disk::process();
    if disk
        .create_dir_blocking(config_dir, crate::disk::Parents::Create)
        .is_err()
    {
        return (RuntimePerformanceClass::Slow, None);
    }

    let probe_name = format!(
        ".scry-rp-{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let probe_path = config_dir.join(probe_name);
    let chunk = vec![0x5Au8; CHUNK_BYTES];
    let start = std::time::Instant::now();

    let result = (|| -> std::io::Result<()> {
        let mut file = disk.open_blocking(&probe_path, crate::disk::Open::create())?;
        let mut written = 0;
        while written < PAYLOAD_BYTES {
            let to_write = std::cmp::min(CHUNK_BYTES, PAYLOAD_BYTES - written);
            file.write_all(&chunk[..to_write])?;
            written += to_write;
            if start.elapsed() > SLOW_CAP {
                return Ok(());
            }
        }
        file.flush()?;
        file.sync_all()?;

        let mut file = disk.open_blocking(&probe_path, crate::disk::Open::read())?;
        let mut read_buffer = vec![0_u8; CHUNK_BYTES];
        loop {
            let bytes_read = file.read(&mut read_buffer)?;
            if bytes_read == 0 {
                break;
            }
            std::hint::black_box(&read_buffer[..bytes_read]);
            if start.elapsed() > SLOW_CAP {
                return Ok(());
            }
        }

        Ok(())
    })();

    let cleanup_result = disk.remove_blocking(&probe_path, crate::disk::Remove::File);

    if result.is_err() || cleanup_result.is_err() {
        let elapsed_ms = u64::try_from(start.elapsed().as_millis()).ok();
        return (RuntimePerformanceClass::Slow, elapsed_ms);
    }

    let elapsed = start.elapsed();
    let elapsed_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
    (classify_config_io_elapsed(elapsed), Some(elapsed_ms))
}

/// The event of an import that was rejected or held, from its result.
fn import_rejected_event(
    result: &ImportResult,
    status: ImportStatus,
    title: Option<scryer_domain::TitleContextSnapshot>,
) -> NewDomainEvent {
    let reason = result.error_message.clone().or_else(|| {
        result
            .skip_reason
            .as_ref()
            .map(|reason| reason.as_str().to_string())
    });

    if let Some(title_id) = result.title_id.as_ref() {
        let facet = title.as_ref().map(|snapshot| snapshot.facet.clone());
        NewDomainEvent {
            event_id: Id::new().0,
            occurred_at: Utc::now(),
            actor_kind: scryer_domain::DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "System".to_string(),
            title_id: Some(title_id.clone()),
            facet,
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: scryer_domain::DomainEventStream::Title {
                title_id: title_id.clone(),
            },
            payload: scryer_domain::DomainEventPayload::ImportRejected(
                scryer_domain::ImportRejectedEventData {
                    title,
                    status,
                    import_id: Some(result.import_id.clone()),
                    source_system: result.source_system.clone(),
                    source_ref: result.source_ref.clone(),
                    source_title: result.source_title.clone(),
                    source_path: Some(result.source_path.clone()),
                    dest_path: result.dest_path.clone(),
                    quality: result.quality.clone(),
                    reason,
                    skip_reason: result.skip_reason.clone(),
                    episode_ids: result.episode_ids.clone(),
                    reason_code: None,
                    source_fault: result.source_fault,
                },
            ),
        }
    } else {
        crate::domain_events::new_global_domain_event(
            None,
            scryer_domain::DomainEventPayload::ImportRejected(
                scryer_domain::ImportRejectedEventData {
                    title: None,
                    status,
                    import_id: Some(result.import_id.clone()),
                    source_system: result.source_system.clone(),
                    source_ref: result.source_ref.clone(),
                    source_title: result.source_title.clone(),
                    source_path: Some(result.source_path.clone()),
                    dest_path: result.dest_path.clone(),
                    quality: result.quality.clone(),
                    reason,
                    skip_reason: result.skip_reason.clone(),
                    episode_ids: result.episode_ids.clone(),
                    reason_code: None,
                    source_fault: result.source_fault,
                },
            ),
        )
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod wanted_projection_invalidation_classifier_tests {
    use super::should_invalidate_wanted_projection;
    use scryer_domain::{
        ConfigurationChangeAction, ConfigurationChangedEventData, DomainEventPayload,
    };

    fn configuration(resource_type: &str) -> DomainEventPayload {
        DomainEventPayload::ConfigurationChanged(ConfigurationChangedEventData {
            resource_type: resource_type.to_string(),
            resource_id: None,
            action: ConfigurationChangeAction::Updated,
        })
    }

    #[test]
    fn quality_profile_configuration_changes_invalidate_wanted_projection() {
        assert!(should_invalidate_wanted_projection(&configuration(
            "quality_profiles"
        )));
        assert!(should_invalidate_wanted_projection(&configuration(
            "quality_profile"
        )));
    }

    #[test]
    fn unrelated_configuration_changes_do_not_invalidate_wanted_projection() {
        assert!(!should_invalidate_wanted_projection(&configuration(
            "download_client"
        )));
    }
}
