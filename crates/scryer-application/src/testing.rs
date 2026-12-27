use std::path::Path;

use crate::{AppServicesBuilder, AppUseCase};

pub struct UpgradeForTestInput<'a> {
    pub actor: &'a scryer_domain::User,
    pub title: &'a scryer_domain::Title,
    pub existing_file: &'a crate::TitleMediaFile,
    pub source_path: &'a Path,
    pub dest_path: &'a Path,
    pub parsed: crate::ParsedReleaseMetadata,
    pub final_score: i32,
    pub target_episode_ids: &'a [String],
    pub media_root: Option<&'a str>,
    pub recycle_config: &'a crate::recycle_bin::RecycleBinConfig,
}

// disk-guard: test support; the snapshot is read straight from the fixture,
// as a test writes it.
#[allow(clippy::disallowed_methods)]
fn import_source_snapshot_for_test(
    path: &Path,
) -> crate::AppResult<scryer_domain::ImportSourceSnapshot> {
    let metadata = std::fs::metadata(path).map_err(|err| {
        crate::AppError::Repository(format!(
            "failed to stat test import source {}: {err}",
            path.display()
        ))
    })?;
    let bytes = std::fs::read(path).map_err(|err| {
        crate::AppError::Repository(format!(
            "failed to read test import source {}: {err}",
            path.display()
        ))
    })?;

    Ok(scryer_domain::ImportSourceSnapshot {
        identity: scryer_domain::ImportSourceIdentity {
            file: scryer_domain::ImportFileIdentity {
                len: metadata.len(),
                modified: metadata.modified().ok(),
                // File numbers are never compared; the importer writes zero.
                #[cfg(unix)]
                dev: 0,
                #[cfg(unix)]
                ino: 0,
            },
            kind: scryer_domain::ImportSourceIdentityKind::Regular,
        },
        proof: scryer_domain::ImportContentProof {
            size_bytes: metadata.len(),
            sample_bytes: bytes.len() as u64,
            sample_blake3: blake3::hash(&bytes).to_hex().to_string(),
        },
    })
}

/// Whether the import gate's bad-file check refuses the file at `path` for
/// the title, read the way an import reads it.
pub async fn bad_file_gate_refuses_for_test(
    app: &AppUseCase,
    title_id: &str,
    path: &Path,
) -> crate::AppResult<bool> {
    let proof = crate::fs_integrity::recorded_content_proof_async(path).await?;
    crate::post_download_gate::TitleBadFiles::for_title(title_id)
        .matches(app, title_id, &proof)
        .await
}

/// Whether an upgrade that would retire `incumbent` is held for its bad-file
/// mark.
pub async fn bad_file_upgrade_refused_for_test(
    app: &AppUseCase,
    incumbent: &crate::TitleMediaFile,
) -> bool {
    crate::post_download_gate::TitleBadFiles::for_title(&incumbent.title_id)
        .upgrade_refusal(app, &[incumbent])
        .await
        .is_some()
}

pub async fn execute_upgrade_for_test(
    app: &AppUseCase,
    input: UpgradeForTestInput<'_>,
) -> crate::AppResult<crate::upgrade::UpgradeResult> {
    execute_upgrade_for_test_with_import_mode(app, input, scryer_domain::ImportMode::HardlinkOrCopy)
        .await
}

pub async fn execute_upgrade_for_test_with_import_mode(
    app: &AppUseCase,
    input: UpgradeForTestInput<'_>,
    import_mode: scryer_domain::ImportMode,
) -> crate::AppResult<crate::upgrade::UpgradeResult> {
    execute_upgrade_for_test_in_profile_slot(app, input, import_mode, None).await
}

/// [`execute_upgrade_for_test_with_import_mode`] for an import filed under
/// `import_profile_slot`; `None` imports under the incumbent's own profile.
pub async fn execute_upgrade_for_test_in_profile_slot(
    app: &AppUseCase,
    input: UpgradeForTestInput<'_>,
    import_mode: scryer_domain::ImportMode,
    import_profile_slot: Option<&scryer_domain::ProfileSlot>,
) -> crate::AppResult<crate::upgrade::UpgradeResult> {
    let UpgradeForTestInput {
        actor,
        title,
        existing_file,
        source_path,
        dest_path,
        parsed,
        final_score,
        target_episode_ids,
        media_root,
        recycle_config,
    } = input;
    let prepared = crate::post_download_gate::PreparedImportCandidate {
        parsed,
        accepted: Box::new(crate::post_download_gate::ImportedFileAcceptance {
            analysis: None,
            scan_error: None,
            rule_file_doc: None,
            audio_language_warning: None,
            container_truncation: None,
        }),
        rescore_changes: Vec::new(),
        source_snapshot: import_source_snapshot_for_test(source_path)?,
        release_listing_json: None,
        produced_from: None,
        paired_link_proof: None,
    };
    let old_score = existing_file.acquisition_score.unwrap_or(0);
    let old_file_media_root = crate::fs_safety::most_specific_containing_root(
        &crate::stored_paths::stored_path_to_path_buf(&existing_file.file_path),
        &recycle_config.source_roots,
    )
    .map(|root| crate::stored_paths::path_to_stored_string(&root));

    // Tests exercise the upgrade without a queued import record; the
    // progress writes for this id simply match no row.
    let result = crate::upgrade::execute_upgrade(
        app,
        actor,
        "upgrade-for-test",
        title,
        existing_file,
        import_profile_slot.unwrap_or(&existing_file.profile_slot),
        source_path,
        dest_path,
        &prepared,
        prepared.parsed.quality.as_deref(),
        final_score,
        old_score,
        None,
        target_episode_ids,
        &[],
        media_root,
        old_file_media_root.as_deref().or(media_root),
        recycle_config,
        import_mode,
        None,
        None,
        &crate::post_download_gate::TitleBadFiles::for_title(&title.id),
    )
    .await?;
    if let crate::upgrade::UpgradeResult::Upgraded(outcome) = &result {
        crate::upgrade::finalize_upgrade_source_cleanup(app, outcome, None).await?;
    }
    Ok(result)
}

pub trait AppUseCaseTestExt {
    fn with_test_overrides<F>(&self, configure: F) -> AppUseCase
    where
        F: FnOnce(AppServicesBuilder) -> AppServicesBuilder;

    fn notification_wake_receiver(&self) -> tokio::sync::broadcast::Receiver<i64>;

    fn with_indexer_client_for_test(
        &self,
        client: std::sync::Arc<dyn crate::IndexerClient>,
    ) -> AppUseCase;

    /// Read the managed ffmpeg's and transcode worker's releases from
    /// `base_url` in place of the published ones, so a test that turns
    /// transcoding on this machine on never reaches GitHub.
    fn read_managed_releases_from(&self, base_url: &str);
}

impl AppUseCaseTestExt for AppUseCase {
    fn read_managed_releases_from(&self, base_url: &str) {
        use crate::transcoding::local_ffmpeg::release::{Product, ReleaseSource};
        for product in Product::ALL {
            self.managed_state(product)
                .set_source(ReleaseSource::at(base_url));
        }
    }

    fn with_test_overrides<F>(&self, configure: F) -> AppUseCase
    where
        F: FnOnce(AppServicesBuilder) -> AppServicesBuilder,
    {
        AppUseCase::with_test_overrides(self, configure)
    }

    fn notification_wake_receiver(&self) -> tokio::sync::broadcast::Receiver<i64> {
        self.runtime.events.notification_event_broadcast.subscribe()
    }

    fn with_indexer_client_for_test(
        &self,
        client: std::sync::Arc<dyn crate::IndexerClient>,
    ) -> AppUseCase {
        let mut app = self.clone();
        app.services.integrations.indexer_client = client;
        app
    }
}

/// Synthetic account metadata for integration tests that exercise owner checks.
#[derive(Clone)]
pub struct ListAccountFixtureProvider {
    descriptor: scryer_plugin_sdk::PluginDescriptor,
    account_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl Default for ListAccountFixtureProvider {
    fn default() -> Self {
        Self {
            account_calls: Default::default(),
            descriptor: serde_json::from_value(serde_json::json!({
                "id":"trakt-list", "name":"Fixture lists", "version":"1.0.0", "sdk_version":scryer_plugin_sdk::SDK_VERSION, "sdk_constraint":scryer_plugin_sdk::current_sdk_constraint(),
                "provider":{"kind":"list_provider","provider_type":"trakt","auth":{"type":"member_account","flow":{"type":"authorization_code","pkce":true},"exchange":"smg_relay"},"capabilities":{"account":true},
                "groups":[{"label":"Personal","auth_badge":"member_account","items":[{"id":"watchlist","name":"Watchlist","kinds":["movie"],"source_type":"watchlist","personal":true,"default_interval_seconds":3600}]}]}
            })).expect("synthetic list provider descriptor"),
        }
    }
}
impl ListAccountFixtureProvider {
    /// The same provider, taking a key each member supplies as their credential.
    pub fn with_member_key() -> Self {
        let mut provider = Self::default();
        if let scryer_plugin_sdk::ProviderDescriptor::ListProvider(list) =
            &mut provider.descriptor.provider
        {
            list.member_key = Some(scryer_plugin_sdk::ListMemberKey {
                label: "Fixture key".into(),
                help_text: None,
                help_url: None,
                use_as: scryer_plugin_sdk::ListMemberKeyUse::Credential,
            });
        }
        provider
    }
    pub fn account_calls(&self) -> usize {
        self.account_calls.load(std::sync::atomic::Ordering::SeqCst)
    }
}
#[async_trait::async_trait]
impl crate::lists::ListProviderClient for ListAccountFixtureProvider {
    fn descriptor(&self) -> &scryer_plugin_sdk::PluginDescriptor {
        &self.descriptor
    }
    async fn fetch(
        &self,
        _: scryer_plugin_sdk::ListPluginFetchRequest,
    ) -> crate::AppResult<scryer_plugin_sdk::PluginResult<scryer_plugin_sdk::ListPluginFetchResponse>>
    {
        Ok(scryer_plugin_sdk::PluginResult::Ok(Default::default()))
    }
    async fn account(
        &self,
        _: scryer_plugin_sdk::ListCredential,
    ) -> crate::AppResult<
        scryer_plugin_sdk::PluginResult<scryer_plugin_sdk::ListPluginAccountResponse>,
    > {
        self.account_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(scryer_plugin_sdk::PluginResult::Ok(
            scryer_plugin_sdk::ListPluginAccountResponse {
                external_user_id: "private-provider-identity".into(),
                username: "private-provider-member".into(),
                ..Default::default()
            },
        ))
    }
    async fn health(
        &self,
    ) -> crate::AppResult<
        scryer_plugin_sdk::PluginResult<scryer_plugin_sdk::ListPluginHealthResponse>,
    > {
        Ok(scryer_plugin_sdk::PluginResult::Ok(Default::default()))
    }
}
impl crate::lists::ListPluginProvider for ListAccountFixtureProvider {
    fn client_for_provider(
        &self,
        provider: &str,
        _: &std::collections::BTreeMap<String, String>,
    ) -> Option<std::sync::Arc<dyn crate::lists::ListProviderClient>> {
        (provider == "trakt").then(|| {
            std::sync::Arc::new(self.clone())
                as std::sync::Arc<dyn crate::lists::ListProviderClient>
        })
    }
    fn descriptors(&self) -> Vec<scryer_plugin_sdk::PluginDescriptor> {
        vec![self.descriptor.clone()]
    }
    fn available_provider_types(&self) -> Vec<String> {
        vec!["trakt".into()]
    }
}

/// A list plugin provider that offers nothing and counts full provider
/// reloads. Every full reload swaps the list providers exactly once, so a
/// test can tell whether a step reloaded the runtime plugins.
#[derive(Debug, Default)]
pub struct ReloadCountingListPluginProvider {
    reloads: std::sync::atomic::AtomicUsize,
}

impl ReloadCountingListPluginProvider {
    pub fn reloads(&self) -> usize {
        self.reloads.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl crate::lists::ListPluginProvider for ReloadCountingListPluginProvider {
    fn client_for_provider(
        &self,
        _provider: &str,
        _config: &std::collections::BTreeMap<String, String>,
    ) -> Option<std::sync::Arc<dyn crate::lists::ListProviderClient>> {
        None
    }
    fn descriptors(&self) -> Vec<scryer_plugin_sdk::PluginDescriptor> {
        Vec::new()
    }
    fn available_provider_types(&self) -> Vec<String> {
        Vec::new()
    }
    fn reload_runtime_plugins(
        &self,
        _runtime_plugins: &[crate::RuntimePluginLoad],
        _disabled_builtins: &[String],
    ) -> Result<(), String> {
        self.reloads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
}
