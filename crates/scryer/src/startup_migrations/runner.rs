use std::collections::HashSet;
use std::future::Future;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use scryer_application::{AppUseCase, IndexerConfigRepository, SETTINGS_SCOPE_SYSTEM};
use scryer_infrastructure_configuration::settings::{
    quality_profile_store::QualityProfileStore, settings_store::SettingsStore,
};
use scryer_infrastructure_datastore::migrations::{MigrationProgress, MigrationStage};
use scryer_infrastructure_runtime::DatastoreCustomizationStore;
use scryer_infrastructure_sql::runtime::{SqlArg, SqlRuntime, StoreDatastore};

use super::{
    _0001_legacy_history_retention_forever_override as migration_0001,
    _0002_enhanced_subsync_plugin_016 as migration_0002,
    _0003_title_image_artwork_url_refresh as migration_0003,
    _0004_auto_backup_missing_key_disable as migration_0004,
    _0005_title_metadata_rehydration_017 as migration_0005,
    _0006_quality_profile_default_1080p as migration_0006,
    _0007_emby_plugin_compatibility as migration_0007,
    _0008_title_credits_rehydration_018 as migration_0008,
    _0010_download_client_remove_failed_default as migration_0010,
    _0011_long_tail_reconverge_default as migration_0011,
    _0012_legacy_newznab_wrappers_01822 as migration_0012,
    _0013_indexer_request_accounting as migration_0013,
    _0016_maintenance_show_fact_rearm as migration_0016,
    _0017_empty_duplicate_title_folders as migration_0017,
    _0026_hidden_subsystems_existing_installs as migration_0026,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MigrationPhase {
    Early,
    ApplicationReady,
    Compatibility,
    /// Started once the application is ready and left running: startup does
    /// not wait for it, so the upgrade screen does not count it.
    Background,
}

impl MigrationPhase {
    /// Whether startup waits for the migration before the instance is ready.
    const fn blocks_startup(self) -> bool {
        match self {
            Self::Early | Self::ApplicationReady | Self::Compatibility => true,
            Self::Background => false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct MigrationSpec {
    id: &'static str,
    description: &'static str,
    phase: MigrationPhase,
    legacy_state_key: Option<&'static str>,
}

const MIGRATIONS: &[MigrationSpec] = &[
    MigrationSpec {
        id: "0001_legacy_history_retention_forever_override",
        description: "clear the legacy history retention forever override",
        phase: MigrationPhase::Early,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: "0002_enhanced_subsync_plugin_016",
        description: "migrate enhanced subtitle sync for the 0.16 upgrade",
        phase: MigrationPhase::ApplicationReady,
        legacy_state_key: Some(migration_0002::ENHANCED_SUBSYNC_016_MIGRATION_STATE_KEY),
    },
    MigrationSpec {
        id: "0003_title_image_artwork_url_refresh",
        description: "refresh title image artwork URLs for the 0.16 upgrade",
        phase: MigrationPhase::ApplicationReady,
        legacy_state_key: Some(migration_0003::TITLE_IMAGE_ARTWORK_URL_REFRESH_STATE_KEY),
    },
    MigrationSpec {
        id: "0004_auto_backup_missing_key_disable",
        description: "disable automatic backups missing an encryption key",
        phase: MigrationPhase::ApplicationReady,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: "0005_title_metadata_rehydration_017",
        description: "rehydrate title metadata for the 0.17 upgrade",
        phase: MigrationPhase::Background,
        legacy_state_key: Some(migration_0005::TITLE_METADATA_REHYDRATION_017_STATE_KEY),
    },
    MigrationSpec {
        id: "0006_quality_profile_default_1080p",
        description: "clear the system-written legacy quality profile default",
        phase: MigrationPhase::ApplicationReady,
        legacy_state_key: Some(migration_0006::QUALITY_PROFILE_DEFAULT_1080P_MIGRATION_STATE_KEY),
    },
    MigrationSpec {
        id: "0007_emby_plugin_compatibility",
        description: "migrate the legacy Emby plugin installation",
        phase: MigrationPhase::ApplicationReady,
        legacy_state_key: Some(migration_0007::MIGRATION_STATE_KEY),
    },
    MigrationSpec {
        id: "0008_title_credits_rehydration_018",
        description: "rehydrate title credits for the 0.18 upgrade",
        phase: MigrationPhase::Background,
        legacy_state_key: Some(migration_0008::TITLE_CREDITS_REHYDRATION_018_STATE_KEY),
    },
    MigrationSpec {
        id: "0010_download_client_remove_failed_default",
        description: "flip the legacy download-client remove-failed default",
        phase: MigrationPhase::ApplicationReady,
        legacy_state_key: Some(
            migration_0010::DOWNLOAD_CLIENT_REMOVE_FAILED_DEFAULT_FLIPPED_0018_STATE_KEY,
        ),
    },
    MigrationSpec {
        id: "0011_long_tail_reconverge_default",
        description: "clear the legacy long-tail reconvergence default",
        phase: MigrationPhase::ApplicationReady,
        legacy_state_key: Some(migration_0011::MIGRATION_STATE_KEY),
    },
    MigrationSpec {
        id: "0012_legacy_newznab_wrappers_01822",
        description: "migrate legacy Newznab wrapper plugins to provider profiles",
        phase: MigrationPhase::Early,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: "0013_indexer_request_accounting",
        description: "establish the corrected indexer request accounting epoch",
        phase: MigrationPhase::Early,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0014_plugin_components_020::ID,
        description: "upgrade persisted plugins to compatible components",
        phase: MigrationPhase::Compatibility,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0015_proxy_compatibility_020::ID,
        description: "validate proxy configurations and retained provider assignments",
        phase: MigrationPhase::Compatibility,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: migration_0016::ID,
        description: "require destructive maintenance-rule review after show facts become executable",
        phase: MigrationPhase::Early,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: migration_0017::ID,
        description: "remove the empty title folders an old rename left behind",
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0018_title_folder_recovery::ID,
        description: "recover root title ownership while preserving original files",
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0019_show_tmdb_refresh::ID,
        description: super::_0019_show_tmdb_refresh::DESCRIPTION,
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0020_payload_blob_compression::ID,
        description: super::_0020_payload_blob_compression::DESCRIPTION,
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0021_title_content_ratings_refresh::ID,
        description: super::_0021_title_content_ratings_refresh::DESCRIPTION,
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0022_title_awards_refresh::ID,
        description: super::_0022_title_awards_refresh::DESCRIPTION,
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0023_empty_failed_import_files::ID,
        description: super::_0023_empty_failed_import_files::DESCRIPTION,
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0024_title_artwork_catalog_refresh::ID,
        description: super::_0024_title_artwork_catalog_refresh::DESCRIPTION,
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0025_rule_history_source_compression::ID,
        description: super::_0025_rule_history_source_compression::DESCRIPTION,
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: migration_0026::ID,
        description: migration_0026::DESCRIPTION,
        phase: MigrationPhase::Early,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0027_media_file_audio_languages::ID,
        description: super::_0027_media_file_audio_languages::DESCRIPTION,
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0028_media_analysis_attempt_move::ID,
        description: super::_0028_media_analysis_attempt_move::DESCRIPTION,
        phase: MigrationPhase::Background,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0029_plugin_code_cache_clear::ID,
        description: super::_0029_plugin_code_cache_clear::DESCRIPTION,
        phase: MigrationPhase::Early,
        legacy_state_key: None,
    },
    MigrationSpec {
        id: super::_0030_host_provider_catalog_builds::ID,
        description: super::_0030_host_provider_catalog_builds::DESCRIPTION,
        phase: MigrationPhase::Compatibility,
        legacy_state_key: None,
    },
];

#[derive(Clone)]
struct MigrationLedger {
    datastore: StoreDatastore,
}

impl MigrationLedger {
    async fn applied_ids(&self) -> Result<HashSet<String>, String> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT migration_id FROM application_migrations ORDER BY migration_id",
            &[],
        )
        .await
        .map_err(|error| error.to_string())?;
        rows.into_iter()
            .map(|row| row.text("migration_id").map_err(|error| error.to_string()))
            .collect()
    }

    async fn record(&self, spec: MigrationSpec, elapsed_ms: i64) -> Result<(), String> {
        self.insert(spec, elapsed_ms).await.map(|_| ())
    }

    /// Record `spec` and report whether this call is the one that recorded
    /// it. `false` means the row was already there.
    async fn claim(&self, spec: MigrationSpec) -> Result<bool, String> {
        self.insert(spec, 0).await.map(|inserted| inserted == 1)
    }

    async fn insert(&self, spec: MigrationSpec, elapsed_ms: i64) -> Result<u64, String> {
        SqlRuntime::execute_write(
            &self.datastore,
            "record_application_migration",
            "INSERT INTO application_migrations
             (migration_id, description, applied_at, execution_time_ms)
             VALUES ({}, {}, {}, {})
             ON CONFLICT (migration_id) DO NOTHING",
            vec![
                SqlArg::Text(spec.id.to_string()),
                SqlArg::Text(spec.description.to_string()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::I64(elapsed_ms),
            ],
        )
        .await
        .map_err(|error| error.to_string())
    }
}

pub(crate) struct ApplicationMigrator {
    ledger: MigrationLedger,
    applied: HashSet<String>,
    settings: Arc<SettingsStore>,
    progress: MigrationProgress,
}

impl ApplicationMigrator {
    /// Reads which migrations are done and counts the ones startup will wait
    /// for into `progress`, where the upgrade screen reads them.
    pub(crate) async fn load(
        datastore: StoreDatastore,
        settings: Arc<SettingsStore>,
        progress: MigrationProgress,
    ) -> Result<Self, String> {
        validate_registry(MIGRATIONS)?;
        let ledger = MigrationLedger { datastore };
        let applied = ledger.applied_ids().await?;
        let mut migrator = Self {
            ledger,
            applied,
            settings,
            progress,
        };
        migrator.adopt_legacy_completion_markers().await?;
        let pending = MIGRATIONS
            .iter()
            .filter(|spec| spec.phase.blocks_startup() && !migrator.applied.contains(spec.id))
            .count();
        migrator
            .progress
            .begin(MigrationStage::Application, pending);
        Ok(migrator)
    }

    async fn adopt_legacy_completion_markers(&mut self) -> Result<(), String> {
        for spec in MIGRATIONS {
            if self.applied.contains(spec.id) {
                continue;
            }
            let Some(key) = spec.legacy_state_key else {
                continue;
            };
            let state = self
                .settings
                .get_setting_with_defaults(SETTINGS_SCOPE_SYSTEM, key, None)
                .await
                .map_err(|error| {
                    format!(
                        "failed to read legacy state for application migration {}: {error}",
                        spec.id
                    )
                })?
                .and_then(|record| {
                    scryer_codec::json::from_str::<String>(&record.effective_value_json).ok()
                });
            if state.as_deref() == Some("completed") {
                self.ledger.record(*spec, 0).await?;
                self.applied.insert(spec.id.to_string());
                tracing::info!(
                    migration_id = spec.id,
                    "adopted completed legacy application migration"
                );
            }
        }
        Ok(())
    }

    pub(crate) async fn run_early(
        &mut self,
        indexer_configs: Arc<dyn IndexerConfigRepository>,
        plugin_installations: &DatastoreCustomizationStore,
        plugin_code_cache_dir: &Path,
    ) -> Result<(), String> {
        for spec in MIGRATIONS
            .iter()
            .copied()
            .filter(|spec| spec.phase == MigrationPhase::Early)
        {
            if self.applied.contains(spec.id) {
                continue;
            }
            self.progress.begin_step(spec.description);
            match spec.id {
                "0001_legacy_history_retention_forever_override" => {
                    let settings = self.settings.clone();
                    self.run_retryable(spec, async move {
                        migration_0001::clear_legacy_history_retention_forever_override(settings)
                            .await
                    })
                    .await;
                }
                "0012_legacy_newznab_wrappers_01822" => {
                    let started = Instant::now();
                    let report =
                        migration_0012::migrate(indexer_configs.clone(), plugin_installations)
                            .await?;
                    self.record_success(spec, started).await?;
                    if report.indexer_configs > 0 || report.plugin_installations > 0 {
                        tracing::info!(
                            indexer_configs = report.indexer_configs,
                            plugin_installations = report.plugin_installations,
                            "migrated legacy NZBGeek and DogNZB plugins to generic Newznab profiles"
                        );
                    }
                    if report.skipped_indexer_configs > 0 {
                        tracing::warn!(
                            skipped_indexer_configs = report.skipped_indexer_configs,
                            "legacy Newznab wrapper configurations were left unconverted; those indexers need operator attention"
                        );
                    }
                }
                "0013_indexer_request_accounting" => {
                    let started = Instant::now();
                    let migrated = migration_0013::migrate(&self.ledger.datastore).await;
                    // It writes settings_values directly, after earlier
                    // startup reads may have filled the settings cache.
                    self.settings.invalidate_cache();
                    migrated?;
                    self.record_success(spec, started).await?;
                }
                migration_0016::ID => {
                    let started = Instant::now();
                    migration_0016::migrate(&self.ledger.datastore).await?;
                    self.record_success(spec, started).await?;
                }
                // Required, not retryable: a start that went on without the
                // recorded decision could take a new install, set up or given
                // titles in the meantime, for an old one on the next start.
                migration_0026::ID => {
                    let started = Instant::now();
                    migration_0026::migrate(&self.ledger.datastore, &self.settings).await?;
                    self.record_success(spec, started).await?;
                }
                super::_0029_plugin_code_cache_clear::ID => {
                    self.run_retryable(
                        spec,
                        super::_0029_plugin_code_cache_clear::migrate(plugin_code_cache_dir),
                    )
                    .await;
                }
                _ => unreachable!("early migration registry and dispatcher must agree"),
            }
            self.progress.complete_step();
        }
        Ok(())
    }

    pub(crate) async fn run_proxy_compatibility(
        &mut self,
        proxies: Arc<dyn scryer_application::ProxyConfigRepository>,
    ) -> Result<(), String> {
        let datastore = self.ledger.datastore.clone();
        let spec = *MIGRATIONS
            .iter()
            .find(|spec| spec.id == super::_0015_proxy_compatibility_020::ID)
            .unwrap();
        let pending = !self.applied.contains(spec.id);
        if pending {
            self.progress.begin_step(spec.description);
        }
        let started = Instant::now();
        if super::_0015_proxy_compatibility_020::migrate(&datastore, proxies).await? {
            self.record_success(spec, started).await?;
        }
        if pending {
            self.progress.complete_step();
        }
        Ok(())
    }

    /// Catalog builds of built-in indexers go back to Scryer (0030), once.
    /// A failure is tried again at the next start and does not hold this one
    /// up: until it succeeds the catalog build simply keeps running.
    async fn run_host_provider_catalog_builds(&mut self, app: &AppUseCase) {
        let spec = *MIGRATIONS
            .iter()
            .find(|spec| spec.id == super::_0030_host_provider_catalog_builds::ID)
            .unwrap();
        if self.applied.contains(spec.id) {
            return;
        }
        self.progress.begin_step(spec.description);
        self.run_retryable(
            spec,
            super::_0030_host_provider_catalog_builds::migrate(app),
        )
        .await;
        self.progress.complete_step();
    }

    /// The plugin component compatibility pass (0014): journal, repair and
    /// blockers, with no provider reload. Boot loads the runtime plugins once,
    /// right after this, so they pick up its repairs and blockers.
    ///
    /// Runs on every boot, outside the applied-ledger check: a restored
    /// catalog can introduce another legacy artifact after global completion,
    /// and two builds can share a version while carrying different host
    /// capabilities.
    pub(crate) async fn run_plugin_component_compatibility(
        &mut self,
        app: &AppUseCase,
    ) -> Result<(), String> {
        self.run_host_provider_catalog_builds(app).await;
        let datastore = self.ledger.datastore.clone();
        let store = DatastoreCustomizationStore::new(datastore.clone());
        let spec = *MIGRATIONS
            .iter()
            .find(|spec| spec.id == super::_0014_plugin_components_020::ID)
            .unwrap();
        let pending = !self.applied.contains(spec.id);
        if pending {
            self.progress.begin_step(spec.description);
        }
        let started = Instant::now();
        if super::_0014_plugin_components_020::migrate(app, &datastore, &store).await? {
            self.record_success(spec, started).await?;
        }
        if pending {
            self.progress.complete_step();
        }
        Ok(())
    }

    /// Application-ready migrations. They run after the boot load of runtime
    /// plugins, so a migration that inspects a provider sees the plugins the
    /// operator has installed.
    pub(crate) async fn run_application_ready(
        &mut self,
        app: &AppUseCase,
        quality_profiles: Arc<QualityProfileStore>,
        previous_version: Option<&str>,
        current_version: &str,
    ) -> Result<(), String> {
        let datastore = self.ledger.datastore.clone();
        if let Err(error) = app.resume_pending_title_tag_renames().await {
            tracing::warn!(error = %error, "title tag rename recovery remains pending; retry the tag update after correcting the repository failure");
        }
        for spec in MIGRATIONS.iter().copied().filter(|spec| {
            matches!(
                spec.phase,
                MigrationPhase::ApplicationReady | MigrationPhase::Background
            )
        }) {
            if self.applied.contains(spec.id) {
                continue;
            }
            if spec.phase.blocks_startup() {
                self.progress.begin_step(spec.description);
            }
            match spec.id {
                "0002_enhanced_subsync_plugin_016" => {
                    self.run_retryable(
                        spec,
                        migration_0002::migrate_enhanced_subsync_plugin_for_016_upgrade(
                            app,
                            self.settings.clone(),
                            previous_version,
                            current_version,
                        ),
                    )
                    .await;
                }
                "0003_title_image_artwork_url_refresh" => {
                    self.run_retryable(
                        spec,
                        migration_0003::refresh_title_image_artwork_urls_for_upgrade(
                            app,
                            self.settings.clone(),
                            previous_version,
                            current_version,
                        ),
                    )
                    .await;
                }
                "0004_auto_backup_missing_key_disable" => {
                    self.run_retryable(
                        spec,
                        migration_0004::disable_auto_backups_without_key(self.settings.clone()),
                    )
                    .await;
                }
                "0005_title_metadata_rehydration_017" => {
                    let app = app.clone();
                    let settings = self.settings.clone();
                    let current_version = current_version.to_string();
                    let restore = app.restore_coordinator().clone();
                    std::mem::drop(self.spawn_retryable(restore, spec, async move {
                        migration_0005::rehydrate_title_metadata_for_017_upgrade(
                            &app,
                            settings,
                            &current_version,
                        )
                        .await
                    }));
                }
                "0006_quality_profile_default_1080p" => {
                    self.run_retryable(
                        spec,
                        migration_0006::clear_system_written_legacy_default_global_profile(
                            self.settings.clone(),
                            quality_profiles.clone(),
                        ),
                    )
                    .await;
                }
                "0007_emby_plugin_compatibility" => {
                    self.run_retryable(
                        spec,
                        migration_0007::migrate_emby_plugin_compatibility(
                            app,
                            self.settings.clone(),
                        ),
                    )
                    .await;
                }
                "0008_title_credits_rehydration_018" => {
                    let app = app.clone();
                    let settings = self.settings.clone();
                    let current_version = current_version.to_string();
                    let restore = app.restore_coordinator().clone();
                    std::mem::drop(self.spawn_retryable(restore, spec, async move {
                        migration_0008::rehydrate_title_credits_for_018_upgrade(
                            &app,
                            settings,
                            &current_version,
                        )
                        .await
                    }));
                }
                "0010_download_client_remove_failed_default" => {
                    self.run_retryable(
                        spec,
                        migration_0010::flip_download_client_remove_failed_default(
                            app,
                            self.settings.clone(),
                        ),
                    )
                    .await;
                }
                "0011_long_tail_reconverge_default" => {
                    self.run_retryable(spec, migration_0011::migrate(self.settings.clone()))
                        .await;
                }
                super::_0019_show_tmdb_refresh::ID => {
                    let datastore = datastore.clone();
                    let restore = app.restore_coordinator().clone();
                    std::mem::drop(self.spawn_retryable(restore, spec, async move {
                        super::_0019_show_tmdb_refresh::migrate(&datastore).await
                    }));
                }
                super::_0021_title_content_ratings_refresh::ID => {
                    let datastore = datastore.clone();
                    let restore = app.restore_coordinator().clone();
                    std::mem::drop(self.spawn_retryable(restore, spec, async move {
                        super::_0021_title_content_ratings_refresh::migrate(&datastore).await
                    }));
                }
                super::_0022_title_awards_refresh::ID => {
                    let datastore = datastore.clone();
                    let restore = app.restore_coordinator().clone();
                    std::mem::drop(self.spawn_retryable(restore, spec, async move {
                        super::_0022_title_awards_refresh::migrate(&datastore).await
                    }));
                }
                super::_0023_empty_failed_import_files::ID => {
                    let datastore = datastore.clone();
                    let restore = app.restore_coordinator().clone();
                    std::mem::drop(self.spawn_retryable(restore, spec, async move {
                        super::_0023_empty_failed_import_files::migrate(&datastore).await
                    }));
                }
                super::_0024_title_artwork_catalog_refresh::ID => {
                    let datastore = datastore.clone();
                    let restore = app.restore_coordinator().clone();
                    std::mem::drop(self.spawn_retryable(restore, spec, async move {
                        super::_0024_title_artwork_catalog_refresh::migrate(&datastore).await
                    }));
                }
                super::_0025_rule_history_source_compression::ID => {
                    let datastore = datastore.clone();
                    let restore = app.restore_coordinator().clone();
                    std::mem::drop(self.spawn_retryable(restore, spec, async move {
                        super::_0025_rule_history_source_compression::migrate(&datastore).await
                    }));
                }
                super::_0027_media_file_audio_languages::ID => {
                    let datastore = datastore.clone();
                    let restore = app.restore_coordinator().clone();
                    std::mem::drop(self.spawn_retryable(restore, spec, async move {
                        super::_0027_media_file_audio_languages::migrate(&datastore).await
                    }));
                }
                super::_0020_payload_blob_compression::ID => {
                    std::mem::drop(
                        self.spawn_payload_blob_compression(app.restore_coordinator().clone()),
                    );
                }
                super::_0028_media_analysis_attempt_move::ID => {
                    std::mem::drop(
                        self.spawn_media_analysis_attempt_move(app.restore_coordinator().clone()),
                    );
                }
                // Starts from `spawn_empty_duplicate_title_folder_cleanup`, once
                // the library roots are reconciled.
                migration_0017::ID | super::_0018_title_folder_recovery::ID => {}
                _ => unreachable!("application-ready migration registry and dispatcher must agree"),
            }
            if spec.phase.blocks_startup() {
                self.progress.complete_step();
            }
        }
        Ok(())
    }

    /// Starts the background compression of payloads stored as plain bytes,
    /// unless an earlier start already completed it. The receiver resolves
    /// when the pass ends, whether or not it finished.
    fn spawn_payload_blob_compression(
        &self,
        restore: Arc<scryer_application::RestoreCoordinator>,
    ) -> Option<tokio::sync::oneshot::Receiver<()>> {
        let spec = *MIGRATIONS
            .iter()
            .find(|spec| spec.id == super::_0020_payload_blob_compression::ID)
            .unwrap();
        if self.applied.contains(spec.id) {
            return None;
        }
        let datastore = self.ledger.datastore.clone();
        Some(self.spawn_retryable(restore, spec, async move {
            super::_0020_payload_blob_compression::migrate(&datastore).await
        }))
    }

    /// Starts the background move of failed analysis attempts into their own
    /// table, unless an earlier start already completed it. The receiver
    /// resolves when the pass ends, whether or not it finished.
    fn spawn_media_analysis_attempt_move(
        &self,
        restore: Arc<scryer_application::RestoreCoordinator>,
    ) -> Option<tokio::sync::oneshot::Receiver<()>> {
        let spec = *MIGRATIONS
            .iter()
            .find(|spec| spec.id == super::_0028_media_analysis_attempt_move::ID)
            .unwrap();
        if self.applied.contains(spec.id) {
            return None;
        }
        let datastore = self.ledger.datastore.clone();
        Some(self.spawn_retryable(restore, spec, async move {
            super::_0028_media_analysis_attempt_move::migrate(&datastore).await
        }))
    }

    pub(crate) fn spawn_title_folder_recovery(&self, app: &AppUseCase) {
        let spec = *MIGRATIONS
            .iter()
            .find(|spec| spec.id == super::_0018_title_folder_recovery::ID)
            .unwrap();
        if self.applied.contains(spec.id) {
            return;
        }
        let app = app.clone();
        let restore = app.restore_coordinator().clone();
        std::mem::drop(self.spawn_retryable(restore, spec, async move {
            app.enroll_title_folder_recovery()
                .await
                .map_err(|error| error.to_string())
        }));
    }

    /// The one-time removal of empty title folders an old rename left behind.
    ///
    /// It gets one attempt, ever: the ledger row is written first, and the
    /// cleanup starts only if this process is the one that wrote it and this
    /// start is an upgrade from an affected release. A failure, a skipped
    /// start, and an interrupted run are all final. The cleanup itself runs in
    /// the background so a large or unresponsive library cannot hold up
    /// startup.
    pub(crate) async fn spawn_empty_duplicate_title_folder_cleanup(
        &mut self,
        app: &AppUseCase,
        previous_version: Option<&str>,
    ) {
        let app = app.clone();
        self.queue_empty_duplicate_title_folder_cleanup(
            app.restore_coordinator().clone(),
            previous_version,
            async move {
                migration_0017::run(&app).await;
            },
        );
    }

    fn queue_empty_duplicate_title_folder_cleanup(
        &self,
        restore: Arc<scryer_application::RestoreCoordinator>,
        previous_version: Option<&str>,
        cleanup: impl Future<Output = ()> + Send + 'static,
    ) {
        let mut worker = Self {
            ledger: self.ledger.clone(),
            applied: self.applied.clone(),
            settings: self.settings.clone(),
            progress: self.progress.clone(),
        };
        let previous_version = previous_version.map(str::to_owned);
        restore.spawn_worker(async move {
            if worker
                .claim_empty_duplicate_title_folder_cleanup(previous_version.as_deref())
                .await
            {
                cleanup.await;
            }
        });
    }

    async fn claim_empty_duplicate_title_folder_cleanup(
        &mut self,
        previous_version: Option<&str>,
    ) -> bool {
        let spec = *MIGRATIONS
            .iter()
            .find(|spec| spec.id == migration_0017::ID)
            .unwrap();
        if self.applied.contains(spec.id) {
            return false;
        }
        match self.ledger.claim(spec).await {
            Ok(true) => {
                self.applied.insert(spec.id.to_string());
            }
            Ok(false) => {
                self.applied.insert(spec.id.to_string());
                return false;
            }
            Err(error) => {
                tracing::warn!(migration_id = spec.id, error = %error, "application migration skipped because it could not be recorded first");
                return false;
            }
        }
        migration_0017::applies_to_upgrade_from(previous_version)
    }

    async fn run_retryable<F>(&mut self, spec: MigrationSpec, migration: F)
    where
        F: Future<Output = Result<(), String>>,
    {
        let started = Instant::now();
        match migration.await {
            Ok(()) => {
                if let Err(error) = self.record_success(spec, started).await {
                    tracing::warn!(migration_id = spec.id, error = %error, "application migration completed but success could not be recorded");
                }
            }
            Err(error) => {
                tracing::warn!(migration_id = spec.id, error = %error, "application migration deferred until the next startup");
            }
        }
    }

    fn spawn_retryable<F>(
        &self,
        restore: Arc<scryer_application::RestoreCoordinator>,
        spec: MigrationSpec,
        migration: F,
    ) -> tokio::sync::oneshot::Receiver<()>
    where
        F: Future<Output = Result<(), String>> + Send + 'static,
    {
        let ledger = self.ledger.clone();
        let (finished, completion) = tokio::sync::oneshot::channel();
        restore.spawn_worker(async move {
            let started = Instant::now();
            match migration.await {
                Ok(()) => {
                    let elapsed_ms = elapsed_ms(started);
                    if let Err(error) = ledger.record(spec, elapsed_ms).await {
                        tracing::warn!(migration_id = spec.id, error = %error, "background application migration completed but success could not be recorded");
                    } else {
                        tracing::info!(
                            migration_id = spec.id,
                            "background application migration completed"
                        );
                    }
                }
                Err(error) => {
                    tracing::warn!(migration_id = spec.id, error = %error, "background application migration deferred until the next startup");
                }
            }
            let _ = finished.send(());
        });
        completion
    }

    async fn record_success(
        &mut self,
        spec: MigrationSpec,
        started: Instant,
    ) -> Result<(), String> {
        self.ledger.record(spec, elapsed_ms(started)).await?;
        self.applied.insert(spec.id.to_string());
        tracing::info!(migration_id = spec.id, "application migration completed");
        Ok(())
    }
}

fn elapsed_ms(started: Instant) -> i64 {
    started.elapsed().as_millis().min(i64::MAX as u128) as i64
}

fn validate_registry(registry: &[MigrationSpec]) -> Result<(), String> {
    let mut ids = HashSet::new();
    for spec in registry {
        if !ids.insert(spec.id) {
            return Err(format!("duplicate application migration id `{}`", spec.id));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use scryer_infrastructure_configuration::settings::settings_store::SettingsStore;
    use scryer_infrastructure_datastore::{MigrationMode, SqliteServices};

    use super::*;
    use crate::settings_bootstrap::seed_service_setting_definitions;

    async fn test_migrator() -> (tempfile::TempDir, Arc<SettingsStore>, ApplicationMigrator) {
        let temp = tempfile::tempdir().expect("tempdir");
        let services = SqliteServices::new_with_mode(
            temp.path().join("scryer.db").to_string_lossy().to_string(),
            MigrationMode::Apply,
        )
        .await
        .expect("sqlite services");
        let settings = Arc::new(SettingsStore::new(
            services.datastore(),
            services.encryption_key_state(),
        ));
        seed_service_setting_definitions(settings.clone())
            .await
            .expect("seed setting definitions");
        let migrator = ApplicationMigrator::load(
            services.datastore(),
            settings.clone(),
            MigrationProgress::default(),
        )
        .await
        .expect("load application migrator");
        (temp, settings, migrator)
    }

    #[test]
    fn migration_registry_is_ordered_and_unique() {
        validate_registry(MIGRATIONS).expect("registry should be valid");
        assert!(
            MIGRATIONS
                .array_windows::<2>()
                .all(|pair| pair[0].id < pair[1].id)
        );
    }

    #[tokio::test]
    async fn the_upgrade_screen_counts_only_the_migrations_startup_waits_for() {
        let (temp, settings, migrator) = test_migrator().await;
        let datastore = migrator.ledger.datastore.clone();
        let blocking = MIGRATIONS
            .iter()
            .copied()
            .filter(|spec| spec.phase.blocks_startup())
            .collect::<Vec<_>>();
        assert_eq!((blocking.len(), MIGRATIONS.len()), (16, 29));

        for spec in &blocking[1..] {
            migrator.ledger.record(*spec, 0).await.expect("record");
        }
        let progress = MigrationProgress::default();
        let mut migrator =
            ApplicationMigrator::load(datastore.clone(), settings.clone(), progress.clone())
                .await
                .expect("load migrator");
        let snapshot = progress.snapshot().expect("one migration is pending");
        assert_eq!(snapshot.stage, MigrationStage::Application);
        assert_eq!((snapshot.completed, snapshot.total), (0, 1));

        let indexers = Arc::new(
            scryer_infrastructure_acquisition::indexers::config_store::IndexerConfigStore::new(
                datastore.clone(),
                Arc::new(std::sync::RwLock::new(None)),
            ),
        );
        migrator
            .run_early(
                indexers,
                &DatastoreCustomizationStore::new(datastore.clone()),
                &temp.path().join("cache"),
            )
            .await
            .expect("early migrations");
        let snapshot = progress.snapshot().expect("the stage has ended");
        assert_eq!((snapshot.completed, snapshot.total), (1, 1));

        migrator
            .ledger
            .record(blocking[0], 0)
            .await
            .expect("record");
        let progress = MigrationProgress::default();
        ApplicationMigrator::load(datastore, settings, progress.clone())
            .await
            .expect("load migrator");
        assert_eq!(progress.snapshot(), None, "only background work is pending");
    }

    #[test]
    fn duplicate_migration_ids_are_rejected() {
        let duplicate = [MIGRATIONS[0], MIGRATIONS[0]];
        assert!(validate_registry(&duplicate).is_err());
    }

    #[tokio::test]
    async fn only_successful_migrations_are_recorded_and_reloaded() {
        let (_temp, settings, mut migrator) = test_migrator().await;
        let spec = MIGRATIONS[0];

        migrator
            .run_retryable(spec, async { Err("synthetic failure".to_string()) })
            .await;
        assert!(
            !migrator
                .ledger
                .applied_ids()
                .await
                .unwrap()
                .contains(spec.id)
        );

        migrator.run_retryable(spec, async { Ok(()) }).await;
        assert!(
            migrator
                .ledger
                .applied_ids()
                .await
                .unwrap()
                .contains(spec.id)
        );

        let restarted = ApplicationMigrator::load(
            migrator.ledger.datastore.clone(),
            settings,
            MigrationProgress::default(),
        )
        .await
        .expect("reload application migrator");
        assert!(restarted.applied.contains(spec.id));
    }

    #[tokio::test]
    async fn the_title_folder_cleanup_is_claimed_once_and_only_for_an_affected_upgrade() {
        let (_temp, settings, mut migrator) = test_migrator().await;
        let datastore = migrator.ledger.datastore.clone();

        // A second process that loaded the ledger before the first claimed it.
        let mut racing = ApplicationMigrator::load(
            datastore.clone(),
            settings.clone(),
            MigrationProgress::default(),
        )
        .await
        .expect("load racing migrator");

        assert!(
            migrator
                .claim_empty_duplicate_title_folder_cleanup(Some("0.21.13"))
                .await
        );
        assert!(
            migrator
                .ledger
                .applied_ids()
                .await
                .unwrap()
                .contains(migration_0017::ID),
            "recorded before the cleanup runs"
        );
        assert!(
            !migrator
                .claim_empty_duplicate_title_folder_cleanup(Some("0.21.13"))
                .await
        );
        assert!(
            !racing
                .claim_empty_duplicate_title_folder_cleanup(Some("0.21.13"))
                .await,
            "the row already existed"
        );

        let mut restarted =
            ApplicationMigrator::load(datastore, settings, MigrationProgress::default())
                .await
                .expect("reload application migrator");
        assert!(
            !restarted
                .claim_empty_duplicate_title_folder_cleanup(Some("0.21.13"))
                .await
        );
    }

    #[tokio::test]
    async fn the_title_folder_cleanup_is_spent_without_running_on_other_starts() {
        for previous in [None, Some("0.21.14"), Some("0.22.0"), Some("unreadable")] {
            let (_temp, _, mut migrator) = test_migrator().await;
            assert!(
                !migrator
                    .claim_empty_duplicate_title_folder_cleanup(previous)
                    .await,
                "{previous:?}"
            );
            assert!(
                migrator
                    .ledger
                    .applied_ids()
                    .await
                    .unwrap()
                    .contains(migration_0017::ID),
                "{previous:?}"
            );
            assert!(
                !migrator
                    .claim_empty_duplicate_title_folder_cleanup(Some("0.21.13"))
                    .await,
                "{previous:?}"
            );
        }
    }

    #[tokio::test]
    async fn accounting_epoch_failure_aborts_early_startup_and_remains_retryable() {
        let (temp, _, mut migrator) = test_migrator().await;
        let datastore = migrator.ledger.datastore.clone();
        let indexers = Arc::new(
            scryer_infrastructure_acquisition::indexers::config_store::IndexerConfigStore::new(
                datastore.clone(),
                Arc::new(std::sync::RwLock::new(None)),
            ),
        );
        let plugins = DatastoreCustomizationStore::new(datastore.clone());
        // A failed update must stop the runner, not just leave a ledger hole.
        SqlRuntime::execute_write(
            &datastore,
            "inject_accounting_failure",
            "CREATE TRIGGER reject_accounting_epoch BEFORE INSERT ON settings_values
             BEGIN SELECT RAISE(ABORT, 'synthetic epoch failure'); END",
            vec![],
        )
        .await
        .unwrap();
        let error = migrator
            .run_early(indexers.clone(), &plugins, &temp.path().join("cache"))
            .await
            .expect_err("required epoch failure");
        assert!(error.contains("accounting epoch"), "{error}");
        assert!(
            !migrator
                .ledger
                .applied_ids()
                .await
                .unwrap()
                .contains("0013_indexer_request_accounting")
        );
        SqlRuntime::execute_write(
            &datastore,
            "clear_accounting_failure",
            "DROP TRIGGER reject_accounting_epoch",
            vec![],
        )
        .await
        .unwrap();
        migrator
            .run_early(indexers, &plugins, &temp.path().join("cache"))
            .await
            .expect("retry required epoch");
        assert!(
            migrator
                .ledger
                .applied_ids()
                .await
                .unwrap()
                .contains("0013_indexer_request_accounting")
        );
    }

    #[tokio::test]
    async fn accounting_epoch_write_is_visible_through_a_warm_settings_cache() {
        use scryer_application::SettingsRepository;

        let (temp, settings, mut migrator) = test_migrator().await;
        let datastore = migrator.ledger.datastore.clone();
        let indexers = Arc::new(
            scryer_infrastructure_acquisition::indexers::config_store::IndexerConfigStore::new(
                datastore.clone(),
                Arc::new(std::sync::RwLock::new(None)),
            ),
        );
        let plugins = DatastoreCustomizationStore::new(datastore);
        let read_epoch = || {
            settings.get_setting_json(
                SETTINGS_SCOPE_SYSTEM,
                migration_0013::INDEXER_REQUEST_ACCOUNTING_V2_STARTED_AT_KEY,
                None,
            )
        };
        // Cache the unset epoch before the migration writes it behind the
        // settings store.
        let before = read_epoch().await.expect("read epoch before migration");
        migrator
            .run_early(indexers, &plugins, &temp.path().join("cache"))
            .await
            .expect("early migrations");
        let after = read_epoch().await.expect("read epoch after migration");
        assert_ne!(after, before);
        let epoch = serde_json::from_str::<Option<String>>(after.as_deref().expect("epoch row"))
            .expect("epoch json");
        assert!(epoch.is_some(), "{after:?}");
    }

    #[tokio::test]
    async fn a_new_install_set_up_after_its_first_start_keeps_the_hidden_default() {
        let (temp, settings, mut migrator) = test_migrator().await;
        let datastore = migrator.ledger.datastore.clone();
        let indexers = Arc::new(
            scryer_infrastructure_acquisition::indexers::config_store::IndexerConfigStore::new(
                datastore.clone(),
                Arc::new(std::sync::RwLock::new(None)),
            ),
        );
        let plugins = DatastoreCustomizationStore::new(datastore.clone());
        migrator
            .run_early(indexers.clone(), &plugins, &temp.path().join("cache"))
            .await
            .expect("first start");
        assert!(
            migrator
                .ledger
                .applied_ids()
                .await
                .unwrap()
                .contains(migration_0026::ID)
        );

        settings
            .upsert_setting_value(
                SETTINGS_SCOPE_SYSTEM,
                scryer_application::SETUP_COMPLETE_KEY,
                None,
                "true",
                "setup-wizard",
                None,
            )
            .await
            .expect("complete setup");
        ApplicationMigrator::load(datastore, settings.clone(), MigrationProgress::default())
            .await
            .expect("reload application migrator")
            .run_early(indexers, &plugins, &temp.path().join("cache"))
            .await
            .expect("second start");

        let record = settings
            .get_setting_with_defaults(
                SETTINGS_SCOPE_SYSTEM,
                scryer_application::HIDDEN_SUBSYSTEMS_KEY,
                None,
            )
            .await
            .expect("read hidden subsystems")
            .expect("definition is seeded");
        assert!(!record.has_override());
        assert_eq!(
            record.effective_value_json,
            scryer_application::HIDDEN_SUBSYSTEMS_DEFAULT_JSON
        );
    }

    #[tokio::test]
    async fn the_plugin_code_cache_is_cleared_once() {
        let (temp, settings, mut migrator) = test_migrator().await;
        let datastore = migrator.ledger.datastore.clone();
        let indexers = Arc::new(
            scryer_infrastructure_acquisition::indexers::config_store::IndexerConfigStore::new(
                datastore.clone(),
                Arc::new(std::sync::RwLock::new(None)),
            ),
        );
        let plugins = DatastoreCustomizationStore::new(datastore.clone());
        let cache = temp.path().join("cache").join("wasmtime");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("old"), "old code").unwrap();
        migrator
            .run_early(indexers.clone(), &plugins, &cache)
            .await
            .expect("first start");
        assert!(!cache.join("old").exists());

        std::fs::write(cache.join("new"), "new code").unwrap();
        ApplicationMigrator::load(datastore, settings, MigrationProgress::default())
            .await
            .expect("reload application migrator")
            .run_early(indexers, &plugins, &cache)
            .await
            .expect("second start");
        assert_eq!(
            std::fs::read_to_string(cache.join("new")).unwrap(),
            "new code"
        );
    }

    #[tokio::test]
    async fn completed_legacy_marker_is_adopted_without_dispatch() {
        let (temp, settings, migrator) = test_migrator().await;
        drop(migrator);
        settings
            .upsert_setting_value(
                SETTINGS_SCOPE_SYSTEM,
                migration_0011::MIGRATION_STATE_KEY,
                None,
                serde_json::to_string("completed").unwrap(),
                "system",
                None,
            )
            .await
            .expect("write legacy completion marker");

        let services = SqliteServices::new_with_mode(
            temp.path().join("scryer.db").to_string_lossy().to_string(),
            MigrationMode::Apply,
        )
        .await
        .expect("reopen sqlite services");
        let restarted =
            ApplicationMigrator::load(services.datastore(), settings, MigrationProgress::default())
                .await
                .expect("load application migrator");
        assert!(
            restarted
                .applied
                .contains("0011_long_tail_reconverge_default")
        );
    }

    #[tokio::test]
    async fn background_migration_is_recorded_only_after_completion() {
        let (_temp, _settings, migrator) = test_migrator().await;
        let spec = MIGRATIONS[0];
        let (release, wait) = tokio::sync::oneshot::channel();
        let (started_tx, started) = tokio::sync::oneshot::channel();
        let restore = Arc::new(scryer_application::RestoreCoordinator::default());
        let handle = migrator.spawn_retryable(restore.clone(), spec, async move {
            let _ = started_tx.send(());
            wait.await.map_err(|error| error.to_string())?;
            Ok(())
        });

        // Once the migration body is running, the runner has had every chance
        // to record it early.
        tokio::time::timeout(std::time::Duration::from_secs(30), started)
            .await
            .expect("background migration should start")
            .expect("migration start signal");
        assert!(
            !migrator
                .ledger
                .applied_ids()
                .await
                .unwrap()
                .contains(spec.id)
        );
        let deadline = scryer_application::RestoreDeadline::new();
        let drain = restore.drain(&deadline);
        tokio::pin!(drain);
        assert!(
            std::future::poll_fn(|context| {
                std::task::Poll::Ready(drain.as_mut().poll(context).is_pending())
            })
            .await
        );
        release.send(()).expect("release migration");
        tokio::time::timeout(std::time::Duration::from_mins(1), async {
            handle.await.expect("background migration task");
            drain.await.expect("migration drained");
        })
        .await
        .expect("migration completion must be bounded");
        assert!(
            migrator
                .ledger
                .applied_ids()
                .await
                .unwrap()
                .contains(spec.id)
        );
    }

    #[tokio::test]
    async fn background_restore_migration_waits_for_readiness_and_cancels_before_start() {
        let (temp, _settings, migrator) = test_migrator().await;
        let restore = Arc::new(scryer_application::RestoreCoordinator::default());
        restore
            .start(
                temp.path(),
                "fixture",
                scryer_application::RestoreJobKind::Apply,
            )
            .unwrap();
        let (started, observed) = tokio::sync::oneshot::channel();
        let completion = migrator.spawn_retryable(restore.clone(), MIGRATIONS[0], async move {
            started.send(()).unwrap();
            Ok(())
        });
        tokio::time::timeout(std::time::Duration::from_mins(1), async {
            restore
                .drain(&scryer_application::RestoreDeadline::new())
                .await
                .unwrap();
            assert!(completion.await.is_err());
            assert!(observed.await.is_err());
        })
        .await
        .expect("queued migration must drain without starting");
    }

    #[tokio::test]
    async fn background_restore_budget_never_interrupts_post_promotion_migrations() {
        // Migrations run after promotion has committed the restored data. An
        // exhausted restore budget must not stop them, or a large restored
        // database could never finish starting.
        let (_temp, _settings, mut migrator) = test_migrator().await;
        let expired = scryer_application::RestoreDeadline::with_budget(std::time::Duration::ZERO);
        let mut executed = false;
        expired
            .scope(async {
                migrator
                    .run_retryable(MIGRATIONS[0], async {
                        executed = true;
                        Ok(())
                    })
                    .await;
                migrator.adopt_legacy_completion_markers().await.unwrap();
            })
            .await;
        assert!(executed);
        assert!(
            migrator
                .ledger
                .applied_ids()
                .await
                .unwrap()
                .contains(MIGRATIONS[0].id)
        );
    }

    #[tokio::test]
    async fn payload_compression_records_completion_and_never_runs_again() {
        use super::super::_0020_payload_blob_compression::{ID, tests as pass};

        let (_temp, services, expected) = pass::seeded().await;
        let settings = Arc::new(SettingsStore::new(
            services.datastore(),
            services.encryption_key_state(),
        ));
        seed_service_setting_definitions(settings.clone())
            .await
            .expect("seed setting definitions");
        let migrator = ApplicationMigrator::load(
            services.datastore(),
            settings.clone(),
            MigrationProgress::default(),
        )
        .await
        .expect("load application migrator");
        let restore = Arc::new(scryer_application::RestoreCoordinator::default());
        let completion = migrator
            .spawn_payload_blob_compression(restore.clone())
            .expect("an unrecorded pass starts");
        tokio::time::timeout(std::time::Duration::from_mins(1), completion)
            .await
            .expect("pass completion must be bounded")
            .expect("pass completion signal");
        assert_eq!(pass::stored(&services).await, (expected, 0));
        assert!(migrator.ledger.applied_ids().await.unwrap().contains(ID));

        // With the tables gone, any statement the pass issued would fail; a
        // recorded pass starts nothing at all.
        sqlx::raw_sql("DROP TABLE location_operation_plans; DROP TABLE media_file_analyses;")
            .execute(services.pool())
            .await
            .expect("drop payload tables");
        let restarted =
            ApplicationMigrator::load(services.datastore(), settings, MigrationProgress::default())
                .await
                .expect("reload application migrator");
        assert!(restarted.spawn_payload_blob_compression(restore).is_none());
    }

    #[tokio::test]
    async fn attempt_move_records_completion_and_never_runs_again() {
        use super::super::_0028_media_analysis_attempt_move::{ID, tests as pass};

        let (_temp, services, expected) = pass::seeded().await;
        let settings = Arc::new(SettingsStore::new(
            services.datastore(),
            services.encryption_key_state(),
        ));
        seed_service_setting_definitions(settings.clone())
            .await
            .expect("seed setting definitions");
        let migrator = ApplicationMigrator::load(
            services.datastore(),
            settings.clone(),
            MigrationProgress::default(),
        )
        .await
        .expect("load application migrator");
        let restore = Arc::new(scryer_application::RestoreCoordinator::default());
        let completion = migrator
            .spawn_media_analysis_attempt_move(restore.clone())
            .expect("an unrecorded pass starts");
        tokio::time::timeout(std::time::Duration::from_mins(1), completion)
            .await
            .expect("pass completion must be bounded")
            .expect("pass completion signal");
        assert_eq!(pass::stored(&services).await, (expected, 0));
        assert!(migrator.ledger.applied_ids().await.unwrap().contains(ID));

        let restarted =
            ApplicationMigrator::load(services.datastore(), settings, MigrationProgress::default())
                .await
                .expect("reload application migrator");
        assert!(
            restarted
                .spawn_media_analysis_attempt_move(restore)
                .is_none()
        );
    }

    #[tokio::test]
    async fn background_restore_queued_cleanup_does_not_consume_its_claim() {
        let (temp, _settings, mut migrator) = test_migrator().await;
        let restore = Arc::new(scryer_application::RestoreCoordinator::default());
        restore
            .start(
                temp.path(),
                "fixture",
                scryer_application::RestoreJobKind::Apply,
            )
            .unwrap();
        migrator.queue_empty_duplicate_title_folder_cleanup(
            restore.clone(),
            Some("0.21.13"),
            async { panic!("cleanup must wait for readiness") },
        );
        tokio::time::timeout(std::time::Duration::from_mins(1), async {
            restore
                .drain(&scryer_application::RestoreDeadline::new())
                .await
                .unwrap();
            assert!(
                !migrator
                    .ledger
                    .applied_ids()
                    .await
                    .unwrap()
                    .contains(migration_0017::ID)
            );
            assert!(
                migrator
                    .claim_empty_duplicate_title_folder_cleanup(Some("0.21.13"))
                    .await
            );
        })
        .await
        .expect("cancelled cleanup must preserve its claim");
    }
}
