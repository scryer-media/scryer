/// Why an installed plugin is held out of service on this host.
#[derive(Clone, Debug)]
pub enum PluginBlocker {
    /// The plugin's saved settings do not validate.
    SettingsRequired,
    /// The compatibility check refused the installation. The typed cause keeps
    /// its own reason code.
    Incompatible(Arc<AppError>),
    /// Another installation, a built-in or a native client holds the plugin's
    /// provider name.
    ProviderNameTaken,
}

impl PluginBlocker {
    /// The sentence shown to the operator.
    pub fn sentence(&self) -> String {
        match self {
            Self::SettingsRequired => "plugin settings require configuration".to_string(),
            Self::Incompatible(error) => error.to_string(),
            Self::ProviderNameTaken => {
                "the provider name of this plugin belongs to another installed plugin or to a client built into Scryer".to_string()
            }
        }
    }

    /// The stable code of the condition, where it has one.
    pub fn reason_code(&self) -> Option<&'static str> {
        match self {
            Self::SettingsRequired => None,
            Self::Incompatible(error) => error.validation_reason(),
            Self::ProviderNameTaken => Some(crate::PluginReason::ProviderNameTaken.code()),
        }
    }

    /// Whether every reload works this blocker out again from what is
    /// installed, so that the last answer is dropped first.
    fn is_recomputed_by_reload(&self) -> bool {
        match self {
            Self::SettingsRequired | Self::ProviderNameTaken => true,
            Self::Incompatible(_) => false,
        }
    }

    /// Whether this blocker says anything about the provider the plugin
    /// names. A plugin kept off a name another one holds says nothing about
    /// that one.
    fn concerns_provider(&self) -> bool {
        match self {
            Self::SettingsRequired | Self::Incompatible(_) => true,
            Self::ProviderNameTaken => false,
        }
    }
}

fn same_plugin_identity(installation: &PluginInstallation, descriptor: &PluginDescriptor) -> bool {
    installation.plugin_id == descriptor.id
        && normalize_provider_key(&installation.provider_type)
            == normalize_provider_key(descriptor.provider_type())
        && (installation.plugin_type == descriptor.plugin_type()
            || (is_indexer_plugin_type(&installation.plugin_type)
                && is_indexer_plugin_type(descriptor.plugin_type())))
}

/// Whether two descriptors say the same, in the form they are stored in.
fn same_descriptor(left: &PluginDescriptor, right: &PluginDescriptor) -> AppResult<bool> {
    Ok(persisted_plugin_descriptor_json(left)? == persisted_plugin_descriptor_json(right)?)
}

fn replacement_has_same_origin(
    installation: &PluginInstallation,
    resolved: &CatalogPluginResolution,
) -> bool {
    installation.plugin_id == resolved.catalog_entry.id
        && normalize_provider_key(&installation.provider_type)
            == normalize_provider_key(&resolved.catalog_entry.provider_type)
        && (installation.plugin_type == resolved.catalog_entry.plugin_type
            || (is_indexer_plugin_type(&installation.plugin_type)
                && is_indexer_plugin_type(&resolved.catalog_entry.plugin_type)))
        && installation.publisher.as_deref() == Some(resolved.catalog_entry.publisher.as_str())
        && installation.source_repo.as_deref() == Some(resolved.catalog_entry.source_repo.as_str())
        && installation.support_tier == resolved.effective_support_tier
        && installation.source_kind == resolved.source_kind
}

const BLOCKER_RETAINED: &str =
    "The original installation and its configuration have been retained.";

/// Whether a catalog entry serves the same provider as an installed plugin.
///
/// Deliberately looser than `replacement_has_same_origin`: it ignores
/// the provenance an in-place upgrade needs, so it can find the build an
/// operator could install by hand.
fn catalog_entry_serves_same_provider(
    installation: &PluginInstallation,
    entry: &CatalogV3PluginEntry,
) -> bool {
    normalize_provider_key(&installation.provider_type)
        == normalize_provider_key(&entry.provider_type)
        && (installation.plugin_type == entry.plugin_type
            || (is_indexer_plugin_type(&installation.plugin_type)
                && is_indexer_plugin_type(&entry.plugin_type)))
}

/// The catalog entry that replaces a deprecated one, or `None`.
///
/// The catalog schema carries no successor field, so the replacement is only
/// claimed when exactly one live entry publishes the same product name for the
/// same plugin type — which is how `xbmc` resolves to `kodi`. Anything
/// ambiguous falls back to the terminal message rather than naming a guess.
fn catalog_successor_for<'a>(
    catalog: &'a CatalogV3,
    deprecated: &CatalogV3PluginEntry,
) -> Option<&'a CatalogV3PluginEntry> {
    let mut candidates = catalog.plugins.iter().filter(|entry| {
        entry.id != deprecated.id
            && entry.status != PluginLifecycleStatus::Deprecated
            && entry.plugin_type == deprecated.plugin_type
            && entry
                .name
                .trim()
                .eq_ignore_ascii_case(deprecated.name.trim())
    });
    let successor = candidates.next()?;
    candidates.next().is_none().then_some(successor)
}

/// An installed plugin that may run on this host.
struct CheckedStoredPlugin {
    /// What its component says about itself.
    descriptor: PluginDescriptor,
    /// The row with that descriptor, when the stored one differs.
    refreshed: Option<PluginInstallation>,
}

impl AppUseCase {
    /// Repair one startup compatibility target, independently of routine
    /// auto-update policy. The caller journals the original row and digest.
    /// Validation completes before the store atomically replaces row + bytes.
    /// Hand every catalog build of a provider the host runs itself back to
    /// the host, and say how many there were.
    ///
    /// Such a build was installed when the provider was still a plugin and
    /// went on running in its place. The installation keeps its id, its
    /// enabled switch and everything saved under its provider name; only what
    /// runs the provider changes. A build the operator uploaded or installed
    /// from a repository is their own choice and stays.
    ///
    /// Nothing is reloaded here: this runs before the boot load of runtime
    /// plugins.
    pub async fn return_catalog_builds_of_host_providers(&self) -> AppResult<usize> {
        let installations = self
            .services
            .customization
            .plugin_installations
            .list_plugin_installations()
            .await?;
        let mut returned = 0usize;
        for installation in installations {
            if !installation_is_catalog_official(&installation) {
                continue;
            }
            let Some(reverted) = self.reverted_to_bundled(&installation)? else {
                continue;
            };
            if !self
                .bundled_plugin_descriptor(&reverted)
                .is_some_and(|descriptor| same_plugin_identity(&installation, &descriptor))
            {
                continue;
            }
            self.services
                .customization
                .plugin_installations
                .update_plugin_installation(&reverted, None)
                .await?;
            returned += 1;
        }
        Ok(returned)
    }

    pub async fn repair_plugin_installation_compatibility(
        &self,
        installation: PluginInstallation,
    ) -> AppResult<bool> {
        // A bundled built-in runs on the host's own engine. It has no
        // component to validate or replace.
        if self
            .bundled_plugin_descriptor(&installation)
            .is_some_and(|descriptor| same_plugin_identity(&installation, &descriptor))
        {
            return Ok(false);
        }
        if installation.source_kind != PluginSourceKind::Bundled
            && !installation_is_host_blocked(&installation)
            && let Ok(checked) = self.check_stored_plugin(&installation).await
        {
            self.store_refreshed_descriptor(checked.refreshed).await?;
            return Ok(false);
        }

        // The catalog build of a built-in gives way to the built-in itself, so
        // an unusable override recovers without the catalog. An installation
        // from any other origin never does.
        if installation_is_catalog_official(&installation)
            && let Some(reverted) = self.reverted_to_bundled(&installation)?
            && self
                .bundled_plugin_descriptor(&reverted)
                .is_some_and(|descriptor| same_plugin_identity(&installation, &descriptor))
        {
            self.services
                .customization
                .plugin_installations
                .update_plugin_installation(&reverted, None)
                .await?;
            return Ok(true);
        }

        let resolutions = self.resolved_catalog_plugins().await?;
        let Some(resolved) = resolutions
            .iter()
            .find(|resolved| replacement_has_same_origin(&installation, resolved))
            .cloned()
        else {
            // One generic sentence covered three different operator actions.
            // Say which one this is.
            return Err(AppError::validation_refused(
                crate::PluginReason::ComponentUpgradeBlocked,
                self.compatibility_blocker_reason(&installation, &resolutions)
                    .await,
            ));
        };
        let reporter = PluginInstallProgressReporter::new(self, "system", &installation.plugin_id);
        let prepared = self
            .prepare_catalog_plugin_install(&resolved, &reporter)
            .await?;
        let validated = self
            .validate_prepared_catalog_plugin_install(prepared)
            .await?;
        let bytes = validated.persisted_wasm_bytes.clone();
        let (updated, runtime) = validated.into_updated_installation(installation.clone())?;
        self.validate_replacement_component(&installation, runtime)
            .await?;
        self.services
            .customization
            .plugin_installations
            .update_plugin_installation(&updated, Some(&bytes))
            .await?;
        Ok(true)
    }

    /// Why this installation has no compatible replacement, phrased as the step
    /// the operator can actually take.
    async fn compatibility_blocker_reason(
        &self,
        installation: &PluginInstallation,
        resolutions: &[CatalogPluginResolution],
    ) -> String {
        // A build for this provider does resolve, just not from this
        // installation's origin, so it cannot be swapped in place. This is the
        // manual-upload case: the operator installs the catalog build instead.
        if let Some(available) = resolutions.iter().find(|resolved| {
            catalog_entry_serves_same_provider(installation, &resolved.catalog_entry)
        }) {
            return format!(
                "This build was not installed from the plugin catalog, so it cannot be upgraded in place. A compatible build of {} ({}) is available in the catalog; install it to replace this one. {BLOCKER_RETAINED}",
                available.catalog_entry.name, available.release.version,
            );
        }

        // A deprecated entry publishes no runnable release, so it never reaches
        // `resolutions`. The raw catalog is the only place left that can say
        // what became of the plugin.
        if let Ok(Some(catalog)) = self.cached_central_catalog().await
            && let Some(entry) = catalog.plugins.iter().find(|entry| {
                entry.id == installation.plugin_id
                    || catalog_entry_serves_same_provider(installation, entry)
            })
            && entry.status == PluginLifecycleStatus::Deprecated
        {
            return match catalog_successor_for(&catalog, entry) {
                Some(successor) => format!(
                    "{} is deprecated and has no build for this version of Scryer. It is replaced by {} ({}); install that plugin and move this configuration to it. {BLOCKER_RETAINED}",
                    entry.name, successor.name, successor.id,
                ),
                None => format!(
                    "{} is deprecated, has no build for this version of Scryer, and has no replacement in the catalog, so it cannot run on this version. {BLOCKER_RETAINED}",
                    entry.name,
                ),
            };
        }

        format!(
            "No compatible component is published for {} by its original publisher and source repository. {BLOCKER_RETAINED}",
            installation.name,
        )
    }

    /// Check an installed plugin against its own component.
    ///
    /// Loading verifies the recorded digest, so the bytes are the ones that
    /// were installed and what they say about themselves is the truth. The
    /// stored descriptor is only a copy: a host that did not know a field yet
    /// stored it without that field. Every check runs on the component's own
    /// descriptor, and nothing is written here.
    async fn check_stored_plugin(
        &self,
        installation: &PluginInstallation,
    ) -> AppResult<CheckedStoredPlugin> {
        let stored = self
            .load_runtime_plugin_for_installation(installation)
            .await?;
        let descriptor = self
            .checked_component_descriptor(installation, stored.wasm_bytes)
            .await?;
        if same_descriptor(&descriptor, &stored.descriptor)? {
            return Ok(CheckedStoredPlugin {
                descriptor,
                refreshed: None,
            });
        }
        // The rest of what loading checked on the stored copy, so that the
        // refreshed row loads too.
        validate_downloaded_plugin_descriptor(
            &installation.plugin_id,
            &installation.plugin_type,
            &installation.provider_type,
            &installation_runtime_release(installation),
            &descriptor,
            installation.support_tier,
            false,
        )?;
        let refreshed = PluginInstallation {
            descriptor_json: Some(persisted_plugin_descriptor_json(&descriptor)?),
            ..installation.clone()
        };
        Ok(CheckedStoredPlugin {
            descriptor,
            refreshed: Some(refreshed),
        })
    }

    /// Store the row of a [`CheckedStoredPlugin`]. The component stays as it is.
    async fn store_refreshed_descriptor(
        &self,
        refreshed: Option<PluginInstallation>,
    ) -> AppResult<()> {
        let Some(refreshed) = refreshed else {
            return Ok(());
        };
        self.services
            .customization
            .plugin_installations
            .update_plugin_installation(&refreshed, None)
            .await?;
        tracing::info!(
            plugin_id = refreshed.plugin_id.as_str(),
            version = refreshed.version.as_str(),
            "stored plugin descriptor refreshed from its component"
        );
        Ok(())
    }

    /// Check a downloaded component before it replaces an installed one. Its
    /// descriptor was read from the same bytes a moment ago, so a difference
    /// here is a fault of the component.
    async fn validate_replacement_component(
        &self,
        installation: &PluginInstallation,
        replacement: RuntimePluginLoad,
    ) -> AppResult<()> {
        let descriptor = self
            .checked_component_descriptor(installation, replacement.wasm_bytes)
            .await?;
        if same_descriptor(&descriptor, &replacement.descriptor)? {
            Ok(())
        } else {
            Err(AppError::validation_refused(
                crate::PluginReason::ComponentDescriptorDiffersPersistedMetadata,
                "Component descriptor differs from its persisted metadata",
            ))
        }
    }

    /// Start a component and check what it says about itself against the
    /// installation it belongs to.
    async fn checked_component_descriptor(
        &self,
        installation: &PluginInstallation,
        wasm_bytes: Vec<u8>,
    ) -> AppResult<PluginDescriptor> {
        let loader = self.services.customization.plugin_descriptor_loader.clone();
        let descriptor =
            tokio::task::spawn_blocking(move || loader.validate_startup_component(&wasm_bytes))
                .await
                .map_err(|error| {
                    AppError::Repository(format!("Component validation task failed: {error}"))
                })??;
        if !same_plugin_identity(installation, &descriptor) {
            return Err(AppError::validation_refused(
                crate::PluginReason::ComponentReplacementChangedPluginIdentity,
                "Component replacement changed plugin identity",
            ));
        }
        ensure_host_process_capability_allowed(&descriptor, installation.support_tier)?;
        validate_sdk_contract(
            &descriptor.id,
            &descriptor.sdk_version,
            &plugin_descriptor_sdk_constraint(&descriptor),
            SDK_VERSION,
        )
        .map_err(|message| {
            AppError::validation_refused(crate::PluginReason::DescriptorSdkIncompatible, message)
        })?;
        Ok(descriptor)
    }

    /// The compatibility blocker standing in the way of a provider, if any.
    ///
    /// Blockers are keyed by plugin id, but the provider-test and health paths
    /// only know the provider type the operator configured, so fall back to
    /// resolving through the installation list.
    pub async fn plugin_blocker_for_provider(&self, provider_type: &str) -> Option<PluginBlocker> {
        let blockers = self
            .runtime
            .plugins
            .compatibility_blockers
            .read()
            .await
            .iter()
            .filter(|(_, blocker)| blocker.concerns_provider())
            .map(|(plugin_id, blocker)| (plugin_id.clone(), blocker.clone()))
            .collect::<HashMap<_, _>>();
        if blockers.is_empty() {
            return None;
        }
        let key = normalize_provider_key(provider_type);
        if let Some(blocker) = blockers.get(&key) {
            return Some(blocker.clone());
        }
        self.services
            .customization
            .plugin_installations
            .list_plugin_installations()
            .await
            .ok()?
            .iter()
            .filter(|installation| normalize_provider_key(&installation.provider_type) == key)
            .find_map(|installation| blockers.get(&installation.plugin_id).cloned())
    }

    /// [`Self::plugin_blocker_for_provider`] for each provider in
    /// order, reading the blockers once and the installation list at most once.
    pub async fn plugin_blockers_for_providers(
        &self,
        provider_types: &[&str],
    ) -> Vec<Option<PluginBlocker>> {
        let blockers = self
            .runtime
            .plugins
            .compatibility_blockers
            .read()
            .await
            .iter()
            .filter(|(_, blocker)| blocker.concerns_provider())
            .map(|(plugin_id, blocker)| (plugin_id.clone(), blocker.clone()))
            .collect::<HashMap<_, _>>();
        if blockers.is_empty() {
            return vec![None; provider_types.len()];
        }
        let mut installations: Option<Option<Vec<PluginInstallation>>> = None;
        let mut found = Vec::with_capacity(provider_types.len());
        for provider_type in provider_types {
            let key = normalize_provider_key(provider_type);
            if let Some(blocker) = blockers.get(&key) {
                found.push(Some(blocker.clone()));
                continue;
            }
            if installations.is_none() {
                installations = Some(
                    self.services
                        .customization
                        .plugin_installations
                        .list_plugin_installations()
                        .await
                        .ok(),
                );
            }
            found.push(
                installations
                    .as_ref()
                    .and_then(Option::as_ref)
                    .and_then(|installations| {
                        installations
                            .iter()
                            .filter(|installation| {
                                normalize_provider_key(&installation.provider_type) == key
                            })
                            .find_map(|installation| {
                                blockers.get(&installation.plugin_id).cloned()
                            })
                    }),
            );
        }
        found
    }

    /// Refuse a provider connection or notification test when the plugin behind
    /// it is blocked.
    ///
    /// Without this the test paths fall through to their generic "provider
    /// unavailable" or "does not support test notifications" messages, which
    /// send the operator hunting for a configuration mistake that is not there.
    pub(crate) async fn ensure_provider_plugin_not_blocked(
        &self,
        provider_type: &str,
    ) -> AppResult<()> {
        match self.plugin_blocker_for_provider(provider_type).await {
            Some(blocker) => Err(AppError::validation_refused(
                crate::PluginReason::BlockedVersionScryerSoCannotTested,
                format!(
                    "The '{provider_type}' plugin is blocked on this version of Scryer, so it cannot be tested. {}",
                    blocker.sentence()
                ),
            )),
            None => Ok(()),
        }
    }

    /// Hold an installation out of service, or clear what held it.
    pub async fn set_plugin_blocker(
        &self,
        installation: &PluginInstallation,
        blocker: Option<PluginBlocker>,
    ) -> AppResult<()> {
        let mut blockers = self.runtime.plugins.compatibility_blockers.write().await;
        if let Some(blocker) = blocker {
            blockers.insert(installation.plugin_id.clone(), blocker);
        } else {
            blockers.remove(&installation.plugin_id);
        }
        Ok(())
    }
}
