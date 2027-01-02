use super::*;

#[derive(Clone)]
pub struct AppAssembly {
    pub services: AppServices,
    pub runtime: AppRuntimeState,
}

#[derive(Clone)]
pub struct AppCatalogServices {
    pub(crate) titles: Arc<dyn TitleRepository>,
    pub(crate) shows: Arc<dyn ShowRepository>,
    pub(crate) libraries: Arc<dyn LibraryRepository>,
    pub(crate) network_shares: Arc<dyn crate::disk::network_shares::NetworkShareRepository>,
    pub(crate) media_requests: Arc<dyn MediaRequestRepository>,
    /// Title leases and keep claims (spec 0003 FR-041…FR-044). Catalog-side
    /// because a claim is a hold on a title, not on the request that produced
    /// it: an operator pin has no request at all.
    pub(crate) lifecycle_claims: Arc<dyn crate::ports::LifecycleClaimRepository>,
    /// Integer ids and narrow catalog reads for the Sonarr/Radarr
    /// compatibility API.
    pub(crate) arr_compat: Arc<dyn crate::arr_compat::ArrCompatRepository>,
}

#[derive(Clone)]
pub struct AppIdentityServices {
    pub(crate) users: Arc<dyn UserRepository>,
    pub(crate) ui_settings: Arc<dyn UserUiSettingsRepository>,
    pub(crate) external_accounts: Arc<dyn UserExternalAccountRepository>,
    pub(crate) webauthn: Arc<dyn WebauthnRepository>,
    pub(crate) totp: Arc<dyn TotpRepository>,
    pub(crate) oauth: Arc<dyn OAuthRepository>,
    pub(crate) access: Arc<dyn crate::identity::AccessRepository>,
    pub(crate) oidc: Arc<dyn crate::identity::oidc::OidcRepository>,
    /// What requests loaded from `users` and `access`. The builder wraps the
    /// stores whose writes decide access, so each write forgets it.
    pub(crate) loaded_accounts: Arc<crate::identity::LoadedAccounts>,
}

#[derive(Clone)]
pub struct AppEventServices {
    pub(crate) domain_events: Arc<dyn DomainEventRepository>,
    pub(crate) job_runs: Arc<dyn JobRunRepository>,
}

#[derive(Clone, Default)]
pub enum RuntimeFeature<T> {
    #[default]
    Disabled,
    Enabled(T),
}

impl<T> RuntimeFeature<T> {
    pub fn enabled(value: T) -> Self {
        Self::Enabled(value)
    }

    pub fn available(&self) -> Option<&T> {
        match self {
            Self::Disabled => None,
            Self::Enabled(value) => Some(value),
        }
    }
}

#[derive(Clone)]
pub struct AppLibraryServices {
    pub(crate) metadata_gateway: Arc<dyn MetadataGateway>,
    pub(crate) discovery: Arc<dyn DiscoveryRepository>,
    pub(crate) discovery_dismissals: Arc<dyn crate::DiscoveryDismissalRepository>,
    pub(crate) library_scanner: Arc<dyn LibraryScanner>,
    pub(crate) library_renamer: Arc<dyn LibraryRenamer>,
    pub(crate) media_files: Arc<dyn MediaFileRepository>,
    /// The quality profiles libraries add to their titles, and titles' own
    /// choices for them.
    pub(crate) quality_profile_slots: Arc<dyn crate::ports::QualityProfileSlotRepository>,
    pub(crate) media_analyzer: Arc<dyn MediaAnalyzer>,
    pub(crate) title_images: Arc<dyn TitleImageRepository>,
    pub(crate) image_proxy: Arc<dyn ImageProxyRepository>,
    pub(crate) image_proxy_cache_control: Arc<dyn ImageProxyCacheControl>,
    pub(crate) title_image_processor: Arc<dyn TitleImageProcessor>,
    pub(crate) library_probe_signatures: Arc<dyn LibraryProbeRepository>,
    pub(crate) library_scan_unmatched_items: Arc<dyn LibraryScanUnmatchedItemRepository>,
    /// Persisted location-operation state, read by the ownership guard (FR-084).
    pub(crate) location_operations: Arc<dyn crate::ports::LocationOperationRepository>,
    /// The US7 merge engine's Group 0 read and Groups 1–5 transaction. Read at
    /// preview time to plan the merge (FR-066/FR-071) and again at the title
    /// checkpoint to run it (FR-063–FR-067).
    pub(crate) title_merges: Arc<dyn crate::location::merge::engine::TitleMergeRepository>,
    /// Scene numbering and known release groups fetched from the gateway.
    pub(crate) reference_bundle: Arc<dyn crate::reference_bundle::ReferenceBundleRepository>,
}

#[derive(Clone)]
pub struct AppIntegrationServices {
    pub(crate) indexer_configs: Arc<dyn IndexerConfigRepository>,
    pub(crate) indexer_clients:
        RuntimeFeature<Arc<dyn crate::indexer_clients::IndexerClientRepository>>,
    pub(crate) indexer_errors: Arc<dyn IndexerErrorRepository>,
    pub(crate) proxy_configs: Arc<dyn ProxyConfigRepository>,
    /// Serializes proxy assignment, disablement, and deletion so no client or
    /// indexer can retain a reference to a missing or disabled proxy.
    pub(crate) proxy_assignment_lock: Arc<tokio::sync::Mutex<()>>,
    pub(crate) scope_indexer_coverage: Arc<dyn ScopeIndexerCoverageRepository>,
    pub(crate) indexer_caps_cache: Arc<crate::integration::indexer_caps_cache::CapsRequestCache>,
    pub(crate) indexer_caps_refresher: RuntimeFeature<Arc<dyn IndexerCapsSnapshotRefresher>>,
    pub(crate) indexer_client: Arc<dyn IndexerClient>,
    pub(crate) indexer_artifact_resolver: Option<Arc<dyn IndexerArtifactResolver>>,
    pub(crate) download_client: Arc<dyn DownloadClient>,
    pub(crate) builtin_download_client_connection_tester:
        Arc<dyn BuiltinDownloadClientConnectionTester>,
    pub(crate) download_client_configs: Arc<dyn DownloadClientConfigRepository>,
    /// Per-client failure status and escalation backoff (migration 0241). Read
    /// to route grabs away from a client that is down; written by the refresh
    /// tick as each client's listing succeeds or fails.
    pub(crate) download_client_status: Arc<dyn crate::ports::DownloadClientStatusRepository>,
    /// The OAuth links of Weaver download clients. The download router and
    /// the Weaver event bridge use the same instance.
    pub(crate) weaver_links: crate::weaver_link::WeaverLinks,
    pub(crate) seeding_profiles: Arc<dyn SeedingProfileRepository>,
    pub(crate) subtitle_provider_configs: RuntimeFeature<Arc<dyn SubtitleProviderConfigRepository>>,
    pub(crate) external_identity_verifier: Arc<dyn ExternalIdentityVerifier>,
    /// Movies a media server holds as several items, from its last full scan.
    pub(crate) media_server_edition_items: crate::media_servers::EditionItems,
    pub(crate) media_server_connections: Arc<dyn MediaServerConnectionRepository>,
    pub(crate) indexer_stats: Arc<dyn IndexerStatsTracker>,
    pub(crate) upstream_scheduler: Arc<dyn UpstreamScheduler>,
    pub(crate) plugin_provider: RuntimeFeature<Arc<dyn IndexerPluginProvider>>,
    pub(crate) download_client_plugin_provider:
        RuntimeFeature<Arc<dyn DownloadClientPluginProvider>>,
    pub(crate) subtitle_plugin_provider: RuntimeFeature<Arc<dyn SubtitlePluginProvider>>,
    pub(crate) archive_extractor_plugin_provider:
        RuntimeFeature<Arc<dyn ArchiveExtractorPluginProvider>>,
    /// srrdb.com filename recovery for obfuscated automatic imports. Disabled
    /// in every assembly that does not wire the production adapter, which is
    /// indistinguishable from the admin setting being off.
    pub(crate) srrdb_filename_lookup: RuntimeFeature<Arc<dyn crate::ports::SrrdbFilenameLookup>>,
    /// TheDiscDB lookup for choosing a disc's film. Disabled in every
    /// assembly that does not wire the production adapter, which is
    /// indistinguishable from the admin setting being off.
    pub(crate) disc_db_lookup: RuntimeFeature<Arc<dyn crate::ports::DiscDbLookup>>,
    /// Live playback observation across the media-server connections above.
    /// Read-only; consulted by lifecycle safety.
    pub(crate) media_server_playback_probe: Arc<dyn crate::ports::MediaServerPlaybackProbe>,
    /// Per-participant played-item reads from the same connections.
    /// Provider dispatch lives inside the adapter.
    pub(crate) media_server_signal_source: Arc<dyn crate::ports::MediaServerSignalSource>,
    /// Durable normalized watch signals produced by that adapter.
    pub(crate) media_server_signals: Arc<dyn crate::ports::MediaServerSignalRepository>,
}

#[derive(Clone)]
pub struct AppWorkflowServices {
    pub(crate) imports: Arc<dyn ImportRepository>,
    pub(crate) external_import_monitor_snapshots: Arc<dyn ExternalImportMonitorSnapshotRepository>,
    pub(crate) external_import_setup_secret_drafts:
        Arc<dyn ExternalImportSetupSecretDraftRepository>,
    pub(crate) download_queue_commands: Arc<dyn DownloadQueueCommandRepository>,
    pub(crate) workflow_operations: Arc<dyn WorkflowOperationRepository>,
    pub(crate) file_importer: Arc<dyn FileImporter>,
    pub(crate) import_artifacts: Arc<dyn ImportArtifactRepository>,
    pub(crate) archive_extractions: Arc<dyn crate::ArchiveExtractionRepository>,
    pub(crate) release_attempts: Arc<dyn ReleaseAttemptRepository>,
    pub(crate) acquisition_state: Arc<dyn AcquisitionStateRepository>,
    pub(crate) download_registry: Arc<dyn DownloadRegistryRepository>,
    pub(crate) download_submissions: Arc<dyn DownloadSubmissionRepository>,
    pub(crate) acquisition_scope_states: Arc<dyn AcquisitionScopeStateRepository>,
    pub(crate) housekeeping: Arc<dyn HousekeepingRepository>,
    pub(crate) pending_releases: Arc<dyn PendingReleaseRepository>,
    pub(crate) blocklist_repo: Arc<dyn BlocklistRepository>,
    pub(crate) subtitle_downloads: Arc<dyn SubtitleDownloadRepository>,
    pub(crate) subtitle_wanted: Arc<dyn crate::SubtitleWantedRepository>,
    pub(crate) staged_nzb_store: Arc<dyn StagedNzbStore>,
    pub(crate) staged_nzb_pipeline_limit: Arc<Semaphore>,
}

#[derive(Clone)]
pub struct AppConfigServices {
    pub(crate) settings: Arc<dyn SettingsRepository>,
    pub(crate) quality_profiles: Arc<dyn QualityProfileRepository>,
    pub(crate) delay_profiles: Arc<dyn crate::ports::DelayProfileRepository>,
    pub(crate) transcode_profiles: Arc<dyn crate::transcode_profiles::TranscodeProfileRepository>,
    pub(crate) transcode_workers: Arc<dyn crate::transcoding::workers::TranscodeWorkerRepository>,
    pub(crate) transcode_executors:
        Arc<dyn crate::transcoding::executors::TranscodeExecutorRepository>,
    pub(crate) transcode_worker_releases: Arc<crate::transcoding::workers::WorkerReleaseLookup>,
    pub(crate) transcode_worker_connections:
        Arc<dyn crate::transcoding::workers::TranscodeWorkerConnections>,
    pub(crate) transcode_worker_logs: Arc<crate::transcoding::worker_logs::WorkerLogIntake>,
    pub(crate) transcode_worker_metrics: Arc<crate::transcoding::workers::WorkerMetricsHub>,
    pub(crate) transcode_jobs: Arc<dyn crate::transcoding::jobs::TranscodeJobRepository>,
    pub(crate) transcode_queue: Arc<crate::transcoding::jobs::TranscodeQueue>,
    pub(crate) transcode_assembler: Arc<dyn crate::transcoding::jobs::TranscodeAssembler>,
    /// Scryer's transcode scratch folder; a transcode deletes nothing
    /// outside it, and nothing at all without it.
    pub(crate) transcode_scratch: Option<PathBuf>,
    /// Free bytes the transcode scratch keeps beyond what a job writes
    /// next; below it the job waits.
    pub(crate) transcode_scratch_floor: u64,
    /// The managed ffmpeg the local executor runs.
    pub(crate) managed_ffmpeg: Arc<dyn crate::transcoding::local_ffmpeg::ManagedBinary>,
    /// The managed transcode worker Scryer starts for "Transcode on this
    /// machine".
    pub(crate) managed_worker: Arc<dyn crate::transcoding::local_ffmpeg::ManagedBinary>,
    /// The tier this host runs as, in place of the machine's: it sizes the
    /// artwork run and decides whether this host transcodes on its own
    /// hardware. `None` reads the machine.
    pub(crate) host_tier: Option<crate::host_tier::HostTier>,
    pub(crate) system_info: Arc<dyn SystemInfoProvider>,
    pub(crate) plugin_http_trust_runtime: RuntimeFeature<Arc<dyn PluginHttpTrustConfigRuntime>>,
    pub(crate) logical_backup_exporter: Arc<dyn LogicalBackupExporter>,
    pub(crate) backup_dir: PathBuf,
    /// Root directory inline scripts are materialized under.
    pub(crate) scripts_dir: PathBuf,
    /// The folder the operator's own disc key files are kept in, each under
    /// a name Scryer builds.
    pub(crate) optical_keys_dir: PathBuf,
    pub(crate) smg_registration_secret: Option<String>,
    pub(crate) smg_gateway_url: Option<String>,
}

#[derive(Clone)]
pub struct AppCustomizationServices {
    pub(crate) rule_sets: Arc<dyn RuleSetRepository>,
    pub(crate) lifecycle_rule_sets: Arc<dyn LifecycleRuleSetRepository>,
    pub(crate) lifecycle_evaluation: Arc<dyn crate::ports::LifecycleEvaluationRepository>,
    /// User-authored request rules (spec 0003). Ships dark behind the same
    /// experimental gate as lifecycle.
    pub(crate) request_rule_sets: Arc<dyn crate::ports::RequestRuleSetRepository>,
    /// Append-only traces of every request evaluation (spec 0003 FR-016).
    pub(crate) request_rule_decisions: Arc<dyn crate::ports::RequestRuleDecisionRepository>,
    /// The compiled request-rules engine and the per-rule library scope map,
    /// rebuilt by every mutating authoring call. It lives beside
    /// [`Self::user_rules`] — the release engine — because both are compiled
    /// artefacts of stored sources, swapped under a lock rather than rebuilt per
    /// evaluation.
    pub(crate) request_rules_engine: crate::request_rules::RequestRulesEngineHandle,
    pub(crate) pp_scripts: Arc<dyn PostProcessingScriptRepository>,
    pub(crate) plugin_installations: Arc<dyn PluginInstallationRepository>,
    pub(crate) plugin_descriptor_loader: Arc<dyn PluginDescriptorLoader>,
    pub(crate) user_rules: Arc<std::sync::RwLock<scryer_rules::UserRulesEngine>>,
    pub(crate) rule_mutation_lock: Arc<tokio::sync::Mutex<()>>,
    /// Held across each lifecycle rule set insert and rename, so a write that
    /// checks names first never interleaves with another write.
    pub(crate) lifecycle_rule_mutation_lock: Arc<tokio::sync::Mutex<()>>,
}

#[derive(Clone)]
pub enum AppNotificationServices {
    Disabled,
    Store {
        notification_channels: Arc<dyn NotificationChannelRepository>,
        notification_subscriptions: Arc<dyn NotificationSubscriptionRepository>,
    },
    Provider {
        notification_provider: Arc<dyn NotificationPluginProvider>,
    },
    Runtime {
        notification_channels: Arc<dyn NotificationChannelRepository>,
        notification_subscriptions: Arc<dyn NotificationSubscriptionRepository>,
        notification_provider: Arc<dyn NotificationPluginProvider>,
    },
}

impl AppNotificationServices {
    pub fn notification_channels(&self) -> Option<&Arc<dyn NotificationChannelRepository>> {
        match self {
            Self::Store {
                notification_channels,
                ..
            }
            | Self::Runtime {
                notification_channels,
                ..
            } => Some(notification_channels),
            Self::Disabled | Self::Provider { .. } => None,
        }
    }

    pub fn notification_subscriptions(
        &self,
    ) -> Option<&Arc<dyn NotificationSubscriptionRepository>> {
        match self {
            Self::Store {
                notification_subscriptions,
                ..
            }
            | Self::Runtime {
                notification_subscriptions,
                ..
            } => Some(notification_subscriptions),
            Self::Disabled | Self::Provider { .. } => None,
        }
    }

    pub fn notification_provider(&self) -> Option<&Arc<dyn NotificationPluginProvider>> {
        match self {
            Self::Provider {
                notification_provider,
            }
            | Self::Runtime {
                notification_provider,
                ..
            } => Some(notification_provider),
            Self::Disabled | Self::Store { .. } => None,
        }
    }
}

/// Lists: subscriptions, memberships, exclusions, member accounts and policies.
/// One store implements all five ports in production; the null store answers
/// "no lists" everywhere else.
#[derive(Clone)]
pub struct AppListServices {
    pub(crate) subscriptions: Arc<dyn crate::lists::ListSubscriptionRepository>,
    pub(crate) memberships: Arc<dyn crate::lists::ListMembershipRepository>,
    pub(crate) exclusions: Arc<dyn crate::lists::ListExclusionRepository>,
    pub(crate) accounts: Arc<dyn crate::lists::UserListAccountRepository>,
    pub(crate) policies: Arc<dyn crate::lists::UserListPolicyRepository>,
    pub(crate) plugins: Arc<dyn crate::lists::ListPluginProvider>,
    pub(crate) auth: Arc<dyn crate::lists::account_transport::ListAccountAuthGateway>,
    pub(crate) account_runtime: Arc<crate::lists::accounts::ListAccountRuntime>,
    pub(crate) vocabulary: Arc<crate::lists::vocabulary::VocabularyRuntime>,
    pub(crate) chart_catalog: Arc<crate::lists::public::ListChartCatalogCache>,
}

impl AppListServices {
    pub(crate) fn disabled() -> Self {
        let store = Arc::new(crate::lists::null_repositories::NullListStore);
        Self {
            subscriptions: store.clone(),
            memberships: store.clone(),
            exclusions: store.clone(),
            accounts: store.clone(),
            policies: store,
            plugins: Arc::new(crate::lists::NullListPluginProvider),
            auth: Arc::new(crate::lists::account_transport::NullListAccountAuthGateway),
            account_runtime: Arc::new(crate::lists::accounts::ListAccountRuntime::default()),
            vocabulary: Arc::new(crate::lists::vocabulary::VocabularyRuntime::default()),
            chart_catalog: Arc::new(crate::lists::public::ListChartCatalogCache::default()),
        }
    }
}

#[derive(Clone)]
pub struct AppServices {
    pub(crate) catalog: AppCatalogServices,
    pub(crate) identity: AppIdentityServices,
    pub(crate) events: AppEventServices,
    pub(crate) library: AppLibraryServices,
    pub(crate) integrations: AppIntegrationServices,
    pub(crate) workflow: AppWorkflowServices,
    pub(crate) config: AppConfigServices,
    pub(crate) customization: AppCustomizationServices,
    pub(crate) notifications: AppNotificationServices,
    pub(crate) lists: AppListServices,
    pub(crate) poster_overlays: Option<crate::overlays::AppPosterOverlayServices>,
}

impl AppServices {
    #[expect(
        clippy::too_many_arguments,
        reason = "service assembly intentionally enumerates each root dependency explicitly"
    )]
    pub fn builder(
        titles: Arc<dyn TitleRepository>,
        shows: Arc<dyn ShowRepository>,
        users: Arc<dyn UserRepository>,
        indexer_configs: Arc<dyn IndexerConfigRepository>,
        indexer_client: Arc<dyn IndexerClient>,
        download_client: Arc<dyn DownloadClient>,
        download_client_configs: Arc<dyn DownloadClientConfigRepository>,
        release_attempts: Arc<dyn ReleaseAttemptRepository>,
        settings: Arc<dyn SettingsRepository>,
        quality_profiles: Arc<dyn QualityProfileRepository>,
        backup_dir: impl Into<PathBuf>,
    ) -> AppServicesBuilder {
        AppServicesBuilder {
            services: Self::with_placeholder_defaults(
                titles,
                shows,
                users,
                indexer_configs,
                indexer_client,
                download_client,
                download_client_configs,
                release_attempts,
                settings,
                quality_profiles,
                backup_dir.into(),
            ),
            runtime: AppRuntimeState::default(),
            configured: AppServicesBuildConfiguration::default(),
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "placeholder wiring intentionally follows the full service dependency surface"
    )]
    fn with_placeholder_defaults(
        titles: Arc<dyn TitleRepository>,
        shows: Arc<dyn ShowRepository>,
        users: Arc<dyn UserRepository>,
        indexer_configs: Arc<dyn IndexerConfigRepository>,
        indexer_client: Arc<dyn IndexerClient>,
        download_client: Arc<dyn DownloadClient>,
        download_client_configs: Arc<dyn DownloadClientConfigRepository>,
        release_attempts: Arc<dyn ReleaseAttemptRepository>,
        settings: Arc<dyn SettingsRepository>,
        quality_profiles: Arc<dyn QualityProfileRepository>,
        backup_dir: PathBuf,
    ) -> Self {
        let loaded_accounts = Arc::new(crate::identity::LoadedAccounts::default());
        Self {
            catalog: AppCatalogServices {
                titles,
                shows,
                libraries: Arc::new(NullLibraryRepository),
                network_shares: Arc::new(crate::disk::network_shares::NullNetworkShareRepository),
                media_requests: Arc::new(NullMediaRequestRepository),
                lifecycle_claims: Arc::new(null_repositories::NullLifecycleClaimRepository),
                arr_compat: Arc::new(crate::arr_compat::NullArrCompatRepository),
            },
            identity: AppIdentityServices {
                users: loaded_accounts.watch_users(users),
                ui_settings: Arc::new(null_repositories::NullUserUiSettingsRepository),
                external_accounts: Arc::new(null_repositories::NullUserExternalAccountRepository),
                webauthn: Arc::new(null_repositories::NullWebauthnRepository),
                totp: Arc::new(null_repositories::NullTotpRepository),
                oauth: Arc::new(null_repositories::NullOAuthRepository),
                access: Arc::new(crate::identity::NullAccessRepository),
                oidc: Arc::new(crate::identity::oidc::NullOidcRepository),
                loaded_accounts,
            },
            events: AppEventServices {
                domain_events: Arc::new(NullDomainEventRepository),
                job_runs: Arc::new(null_repositories::NullJobRunRepository),
            },
            library: AppLibraryServices {
                metadata_gateway: Arc::new(crate::library_scan::NullMetadataGateway),
                discovery: Arc::new(null_repositories::NullDiscoveryRepository),
                discovery_dismissals: Arc::new(null_repositories::NullDiscoveryRepository),
                library_scanner: Arc::new(crate::library_scan::NullLibraryScanner),
                library_renamer: Arc::new(crate::library_rename::NullLibraryRenamer),
                media_files: Arc::new(NullMediaFileRepository),
                quality_profile_slots: Arc::new(
                    null_repositories::NullQualityProfileSlotRepository,
                ),
                media_analyzer: Arc::new(NativeMediaAnalyzer),
                title_images: Arc::new(NullTitleImageRepository),
                image_proxy: Arc::new(null_repositories::NullImageProxyRepository),
                image_proxy_cache_control: Arc::new(null_repositories::NullImageProxyCacheControl),
                title_image_processor: Arc::new(NullTitleImageProcessor),
                library_probe_signatures: Arc::new(null_repositories::NullLibraryProbeRepository),
                library_scan_unmatched_items: Arc::new(
                    null_repositories::NullLibraryScanUnmatchedItemRepository,
                ),
                location_operations: Arc::new(null_repositories::NullLocationOperationRepository),
                title_merges: Arc::new(null_repositories::NullTitleMergeRepository),
                reference_bundle: Arc::new(crate::reference_bundle::NullReferenceBundleRepository),
            },
            integrations: AppIntegrationServices {
                indexer_configs,
                indexer_clients: RuntimeFeature::Disabled,
                indexer_errors: Arc::new(null_repositories::NullIndexerErrorRepository),
                proxy_configs: Arc::new(null_repositories::NullProxyConfigRepository),
                proxy_assignment_lock: Arc::new(tokio::sync::Mutex::new(())),
                scope_indexer_coverage: Arc::new(
                    null_repositories::NullScopeIndexerCoverageRepository,
                ),
                indexer_caps_refresher: RuntimeFeature::Disabled,
                indexer_caps_cache: Arc::new(
                    crate::integration::indexer_caps_cache::CapsRequestCache::default(),
                ),
                indexer_client,
                download_client,
                builtin_download_client_connection_tester: Arc::new(
                    null_repositories::NullBuiltinDownloadClientConnectionTester,
                ),
                download_client_configs,
                download_client_status: Arc::new(
                    null_repositories::NullDownloadClientStatusRepository,
                ),
                weaver_links: crate::weaver_link::WeaverLinks::new(
                    Arc::new(null_repositories::NullWeaverLinkRepository),
                    Arc::new(chrono::Utc::now),
                ),
                seeding_profiles: Arc::new(null_repositories::NullSeedingProfileRepository),
                subtitle_provider_configs: RuntimeFeature::Disabled,
                external_identity_verifier: Arc::new(
                    null_repositories::NullExternalIdentityVerifier,
                ),
                media_server_edition_items: Default::default(),
                media_server_connections: Arc::new(
                    null_repositories::NullMediaServerConnectionRepository,
                ),
                indexer_stats: Arc::new(NullIndexerStatsTracker),
                upstream_scheduler: Arc::new(NullUpstreamScheduler),
                indexer_artifact_resolver: None,
                plugin_provider: RuntimeFeature::Disabled,
                download_client_plugin_provider: RuntimeFeature::Disabled,
                subtitle_plugin_provider: RuntimeFeature::Disabled,
                archive_extractor_plugin_provider: RuntimeFeature::Disabled,
                srrdb_filename_lookup: RuntimeFeature::Disabled,
                disc_db_lookup: RuntimeFeature::Disabled,
                media_server_playback_probe: Arc::new(
                    null_repositories::NullMediaServerPlaybackProbe,
                ),
                media_server_signal_source: Arc::new(
                    null_repositories::NullMediaServerSignalSource,
                ),
                media_server_signals: Arc::new(null_repositories::NullMediaServerSignalRepository),
            },
            workflow: AppWorkflowServices {
                imports: Arc::new(NullImportRepository),
                external_import_monitor_snapshots: Arc::new(
                    null_repositories::NullExternalImportMonitorSnapshotRepository,
                ),
                external_import_setup_secret_drafts: Arc::new(
                    null_repositories::NullExternalImportSetupSecretDraftRepository,
                ),
                download_queue_commands: Arc::new(
                    null_repositories::NullDownloadQueueCommandRepository,
                ),
                workflow_operations: Arc::new(NullWorkflowOperationRepository),
                file_importer: Arc::new(NullFileImporter),
                import_artifacts: Arc::new(null_repositories::NullImportArtifactRepository),
                archive_extractions: Arc::new(crate::InMemoryArchiveExtractionRepository::default()),
                release_attempts,
                acquisition_state: Arc::new(NullAcquisitionStateRepository),
                download_registry: Arc::new(null_repositories::NullDownloadRegistryRepository),
                download_submissions: Arc::new(NullDownloadSubmissionRepository),
                acquisition_scope_states: Arc::new(NullAcquisitionScopeStateRepository),
                housekeeping: Arc::new(NullHousekeepingRepository),
                pending_releases: Arc::new(NullPendingReleaseRepository),
                blocklist_repo: Arc::new(NullBlocklistRepository),
                subtitle_downloads: Arc::new(null_repositories::NullSubtitleDownloadRepository),
                subtitle_wanted: Arc::new(
                    crate::subtitles::missing::InMemorySubtitleWantedRepository::default(),
                ),
                staged_nzb_store: Arc::new(null_repositories::NullStagedNzbStore),
                staged_nzb_pipeline_limit: Arc::new(Semaphore::new(4)),
            },
            config: AppConfigServices {
                settings,
                quality_profiles,
                delay_profiles: Arc::new(
                    null_repositories::InMemoryDelayProfileRepository::default(),
                ),
                transcode_profiles: Arc::new(
                    crate::transcode_profiles::InMemoryTranscodeProfileRepository::default(),
                ),
                transcode_workers: Arc::new(
                    crate::transcoding::workers::InMemoryTranscodeWorkerRepository::default(),
                ),
                transcode_executors: Arc::new(
                    crate::transcoding::executors::InMemoryTranscodeExecutorRepository::new(),
                ),
                transcode_worker_releases:
                    crate::transcoding::workers::github_worker_release_lookup(),
                transcode_worker_connections: Arc::new(
                    crate::transcoding::workers::NoTranscodeWorkerConnections,
                ),
                transcode_worker_logs: Arc::default(),
                transcode_worker_metrics: Arc::default(),
                transcode_jobs: Arc::new(
                    crate::transcoding::jobs::InMemoryTranscodeJobRepository::default(),
                ),
                transcode_queue: Arc::default(),
                transcode_assembler: Arc::new(
                    crate::transcoding::jobs::UnavailableTranscodeAssembler,
                ),
                transcode_scratch: None,
                transcode_scratch_floor: crate::transcoding::jobs::SCRATCH_FREE_FLOOR,
                managed_ffmpeg: Arc::new(
                    crate::transcoding::local_ffmpeg::InMemoryManagedBinary::default(),
                ),
                managed_worker: Arc::new(
                    crate::transcoding::local_ffmpeg::InMemoryManagedBinary::default(),
                ),
                host_tier: None,
                system_info: Arc::new(NullSystemInfoProvider),
                plugin_http_trust_runtime: RuntimeFeature::Disabled,
                logical_backup_exporter: Arc::new(NullLogicalBackupExporter),
                scripts_dir: default_scripts_dir(&backup_dir),
                optical_keys_dir: default_data_subdir(&backup_dir, "optical-keys"),
                backup_dir,
                smg_registration_secret: None,
                smg_gateway_url: None,
            },
            customization: AppCustomizationServices {
                rule_sets: Arc::new(NullRuleSetRepository),
                lifecycle_rule_sets: Arc::new(null_repositories::NullLifecycleRuleSetRepository),
                lifecycle_evaluation: Arc::new(
                    null_repositories::NullLifecycleEvaluationRepository,
                ),
                request_rule_sets: Arc::new(null_repositories::NullRequestRuleSetRepository),
                request_rule_decisions: Arc::new(
                    null_repositories::NullRequestRuleDecisionRepository,
                ),
                request_rules_engine: Arc::new(std::sync::RwLock::new(Arc::new(
                    crate::request_rules::RequestRulesEngineCache::default(),
                ))),
                pp_scripts: Arc::new(NullPostProcessingScriptRepository),
                plugin_installations: Arc::new(NullPluginInstallationRepository),
                plugin_descriptor_loader: Arc::new(NullPluginDescriptorLoader),
                user_rules: Arc::new(std::sync::RwLock::new(
                    scryer_rules::UserRulesEngine::empty(),
                )),
                rule_mutation_lock: Arc::new(tokio::sync::Mutex::new(())),
                lifecycle_rule_mutation_lock: Arc::new(tokio::sync::Mutex::new(())),
            },
            notifications: AppNotificationServices::Disabled,
            lists: AppListServices::disabled(),
            poster_overlays: None,
        }
    }
}

/// Scripts live beside backups under the data directory unless the assembly
/// names another directory.
fn default_scripts_dir(backup_dir: &std::path::Path) -> PathBuf {
    default_data_subdir(backup_dir, "scripts")
}

/// A folder beside backups under the data directory.
fn default_data_subdir(backup_dir: &std::path::Path, name: &str) -> PathBuf {
    backup_dir
        .parent()
        .map(|data_dir| data_dir.join(name))
        .unwrap_or_else(|| backup_dir.join(name))
}
