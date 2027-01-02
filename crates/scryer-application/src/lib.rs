// disk-guard: test, example and build-script code may call the filesystem directly.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
// A test module names its unit-test group (see `build.rs`); a group number
// no build selects would leave its tests unrun.
#![deny(unexpected_cfgs)]
// A build of one group leaves the other groups' helpers without a caller.
#![cfg_attr(
    unit_test_group_partial,
    allow(
        dead_code,
        unused_imports,
        unused_macros,
        unused_attributes,
        unused_variables
    )
)]

mod acquisition;
mod answer_cache;
mod api_keys;
pub mod application_upgrade;
pub mod arr_compat;
pub(crate) use identity::authorization;
mod catalog;
pub mod challenge_solver;
pub mod child_process;
mod contracts;
pub mod delete_refusal;
#[cfg(feature = "runtime-diagnostics")]
pub mod diagnostics;
/// Read a media file's analysis with the probe Scryer analyses files with.
#[cfg(feature = "runtime-media-analysis")]
pub use mediaprobe::probe as probe_media_file;
mod discovery;
pub mod discovery_rank;
pub use discovery_rank::{
    DiscoveryRankComponentKind, DiscoveryRankComponentSource, DiscoveryTopReason,
    derive_discovery_top_reason,
};
pub mod disk;
pub use discovery::{
    CatalogOwnershipDecisions, DISCOVERY_COLLECTION_MEMBERS_DEFAULT_LIMIT,
    DISCOVERY_CREDIBLE_RATING_MIN_VOTES, DISCOVERY_DISMISSAL_BATCH_LIMIT,
    DISCOVERY_DISMISSALS_PER_USER, DISCOVERY_MIN_CREDIBLE_RATING_SOURCE_COUNT,
    DISCOVERY_NEIGHBORS_DEFAULT_LIMIT, DiscoveryCollectionMembersQuery, DiscoveryDismissalOutcome,
    DiscoveryDismissalPage, DiscoveryDismissalRecord, DiscoveryDismissalRefusal,
    DiscoveryDismissalRepository, DiscoveryItemRunKind, DiscoveryNeighborsQuery,
    DiscoveryNeighborsView, DiscoverySectionKind, DiscoveryTitleMedia, LibraryGraphCluster,
    LibraryGraphEdge, LibraryGraphNode, LibraryGraphQuery, LibraryGraphView,
    StoredDiscoveryItemRunKind, TitlePanel, TitlePanelCard, TitlePanelRequest,
    catalog_owned_probe_for_targets, catalog_ownership_decisions,
};
#[cfg(test)]
pub(crate) use discovery::{
    LIBRARY_GRAPH_AXIS, LIBRARY_GRAPH_MIN_COSINE, LIBRARY_GRAPH_NEIGHBORS_PER_NODE,
};
mod download_client_config;
mod download_client_path_mappings;
mod download_handoff;
mod download_identity;
mod download_output_share;
mod download_submit_refusal;
pub mod http_release_refusal;
pub mod indexer_clients;
pub mod initial_auth;
pub mod local_trust;
pub mod login_challenge_refusal;
pub mod network_bind;
pub mod public_url;
pub mod rate_limit_proxy_policy;
pub mod title_delete;
pub mod torbox_refusal;

/// Completed-history rows the poller considers each cycle.
///
/// Matched to the snapshot's own history page so a tick reads one page and
/// both projections come out of it. A download that has aged past this window
/// is recovered by the direct per-item history lookup
/// ([`DOWNLOAD_QUEUE_STUCK_COMPLETED_LOOKUP_LIMIT`]), which is what that path
/// exists for.
pub(crate) const DOWNLOAD_QUEUE_RECENT_COMPLETED_LIMIT: usize = 100;

/// Widened completed-history bound used when a stuck download misses the recent
/// window.
///
/// Deliberately larger than [`DOWNLOAD_QUEUE_RECENT_COMPLETED_LIMIT`]: a
/// download stranded for a while sinks below the recent cut-off, and this is
/// the retry path whose whole job is to find it again. Clients that bound the
/// fetch server-side (SABnzbd pages by limit) pay proportionally; clients that
/// cannot (nzbget returns its whole history regardless) pay nothing extra,
/// since the limit only decides how much of an already-fetched response is
/// retained.
pub(crate) const DOWNLOAD_QUEUE_STUCK_COMPLETED_LOOKUP_LIMIT: usize = 1_000;
pub use download_identity::{
    AcceptedDownloadIdentityInput, DOWNLOAD_ID_PARAMETER, ObservedDownloadIdentityInput,
    accepted_download_submission_identity, download_id_from_info_hash,
    download_submission_identity_is_empty, normalize_torrent_info_hash, observed_download_identity,
};
#[path = "import/arr_file_snapshot.rs"]
pub mod arr_file_snapshot;
pub mod error_reasons;
pub mod escalation_backoff;
mod events;
pub mod external_import;
pub mod file_source_signature;
mod folder_create;
mod folder_ownership;
pub mod fs_integrity;
pub mod fs_safety;
pub mod grabbed_file_names;
pub mod identity;
pub mod nzb_text;
pub mod rule_import;
pub mod rule_import_arr;
pub mod rule_import_maintainerr;
pub mod source_import;
pub use grabbed_file_names::GrabbedFileName;
pub use identity::{
    AccessChange, AccessChangeOutcome, AccessGuard, AccessRepository, AdminCensus, AdmittedKey,
    CallerCredential, CallerRequestFacts, ConnectionRevoker, GrantLimit, GrantScope, GrantedSets,
    GroupDraft, GroupListEntry, GroupListParts, GroupMember, GroupMemberPage, GroupPage,
    IdentifiedCaller, MemberListParts, NullAccessRepository, OAuthAuthorizer,
    OAuthAuthorizerCredential, OAuthAuthorizerRefusal, RegroupedMembers, UserGroupMembership,
    UserPermissionSets, WorkOwner, is_api_key_credential, restrict_to_api_key_access,
    restrict_to_oauth_access, same_permissions,
};
mod health;
mod helpers;
pub mod host_memory;
pub mod host_tier;
pub mod image_format;
mod image_proxy;
mod import;
mod indexer_category;
mod indexer_errors;
mod indexer_provider_registry;
mod indexer_requests;
mod indexer_search_failure;
pub use indexer_provider_registry::{IndexerProviderRegistry, NativeIndexerProvider};
pub mod transport_proxy;
pub mod tunnel_proxy;
pub use indexer_category::{
    CATEGORY_MISMATCH_CODE, IndexerCategoryFamily, NZB_HEAD_PROBE_BYTES, enforce_nzb_category_gate,
    indexer_category_contradicts_facet, indexer_category_family, nzb_head_category,
};
pub mod episode_file_reassign_refusal;
mod integration;
mod jobs;
mod library;
#[path = "library/scan/scanner.rs"]
mod library_scan;
#[path = "library/scan/coordinator.rs"]
mod library_scan_coordinator;
#[path = "library/scan/helpers.rs"]
mod library_scan_helpers;
#[path = "library/scan/metadata.rs"]
mod library_scan_metadata;
#[path = "library/scan/progress.rs"]
mod library_scan_progress;
#[path = "library/scan/titles.rs"]
mod library_scan_titles;
#[path = "library/scan/unmatched.rs"]
mod library_scan_unmatched;
pub use library::linked_adoption::LinkedFolderReason;
pub use library::refusal::LibraryReason;
pub use library_scan_unmatched::{
    AnimeIdLookupReason, LibraryScanReason, PendingImportReason, StoredPendingImportReason,
};
pub mod lifecycle_claims;
pub mod lists;
pub mod media_file_profile_move_refusal;
pub mod media_file_source;
pub use lists::{ListPluginProvider, ListProviderClient, NullListPluginProvider};
pub mod lifecycle_rules;
pub mod location;
mod media;
pub mod media_issues;
pub(crate) mod media_references;
mod media_requests;
pub mod media_server_signals;
mod media_servers;
mod metrics_support;
mod notifications;
mod null_repositories;
mod oauth;
pub mod optical;
pub mod overlays;
pub mod persisted_records;
pub mod plugin_failure;
pub(crate) mod present_or_null;
/// The serializer the reason macros name, so a crate that declares reasons
/// needs no dependency of its own for it.
#[doc(hidden)]
pub use serde as __serde;
pub mod reason_codes;
pub mod reference_bundle;
pub use download_submit_refusal::DownloadSubmitRefusal;
pub use health::runtime::{HealthCheckReason, HealthCheckSource};
pub use indexer_search_failure::IndexerSearchFailureReason;
pub use plugin_failure::{PluginFailure, PluginFailureReason, plugin_codes};
mod plugins;
mod polling_worker;
mod ports;
pub use acquisition::anime_numbering::{ExactCourTitleMatch, exact_cour_title_match};
pub use ports::ApprovalProfileChoices;
pub use ports::ClientOutputFolders;
pub use ports::ObservationTouch;
pub use ports::ReadyOpticalImport;
pub use ports::ReleaseDecisionCodeTally;
pub use ports::UnfinishedLibraryScanSession;
pub use ports::ensure_acquisition_scopes_grabbed_per_row;
pub use ports::{
    AnimeSearchNumberingContext, CatalogOwnedExternalIdRecord, CatalogOwnedProbe,
    CatalogOwnedSeriesMovieRecord, CatalogOwnedTitleRecord, DiscoveryItemTargetRecord,
    IndexerSearchNumberingContext, TitleOptionsPatch,
};
pub use ports::{
    ClientPresenceScopeUpdate, ClientPresenceTransition, DownloadStallRecord,
    IMPORT_BLOCKED_SUBMISSIONS_PER_PASS, ImportBlockedSubmission,
};
pub use ports::{
    DOWNLOAD_PASSWORD_AMBIGUOUS_REASON, DOWNLOAD_PASSWORD_REQUIRED_REASON,
    DOWNLOAD_PASSWORD_RETRY_DISPATCH_TIMEOUT, DOWNLOAD_PASSWORD_RETRY_REASON,
    DownloadPasswordRetryClaim, DownloadPasswordRetryClaimOutcome,
    DownloadPasswordRetryObservation,
};
pub use ports::{
    DownloadCleanupClaim, DownloadCleanupPayload, DownloadCleanupRecord, DownloadClientObservation,
};
pub use ports::{DownloadTitleReassignment, DownloadTitleReferences};
pub use ports::{
    IndexerFacetLearningPolicy, IndexerFacetLearningState, IndexerFacetSearchOutcome,
    IndexerFacetTransition,
};
mod quality;
mod rate_limit_signal;
mod release_facts;
pub mod request_rules;
mod rules;
pub use rules::arr_custom_format;
pub use rules::builder_model::{
    BuilderFamily, BuilderModelChange, MAX_BUILDER_MODEL_BYTES, RULE_BUILDER_FAMILIES,
    RuleBuilderOutputDescriptor, RuleBuilderOutputRule, RuleBuilderOutputRuleKind,
    RuleBuilderSchema, RuleBuilderValueKind, rule_builder_schema, stored_builder_model,
};
pub use rules::preview::{
    RuleSetTestContext, RuleSetTestDraft, RuleSetTestDraftContribution, RuleSetTestEntry,
    RuleSetTestError, RuleSetTestListingFacts, RuleSetTestListingInput, RuleSetTestParsed,
    RuleSetTestRequest, RuleSetTestResult, RuleSetTestRuleSetResult,
};
pub use rules::reasons::RuleReason;
pub use rules::tracked_packs::{RulePackPreviewChange, TrackedRulePackPreview};
pub use rules::workflow::{ClaimedNewRuleSet, ClaimedRuleSetOutcome, NewRuleSet};
mod scheduler;
pub mod scripts;
mod security;
mod services;
mod settings;
pub mod stored_paths;
pub mod subtitles;
pub mod testing;
pub mod title_folder_keys;
pub mod title_folder_repair;
pub mod title_folder_rules;
pub use title_folder_keys::{ExpectedTitleFolder, TitleFolderWrite};
pub mod transcode_profiles;
pub mod transcoding;
mod types;
pub mod upstream_scheduler;
pub mod url_redaction;

pub(crate) use acquisition::acquisition as acquisition_workflow;
pub(crate) use acquisition::admission;
pub(crate) use acquisition::anime_numbering;
pub(crate) use acquisition::coverage as acquisition_coverage;
pub use acquisition::decision_explanation::{
    Recorded, RecordedName, ReleaseDecisionExplanation, ReleaseExplanation,
};
pub(crate) use acquisition::decision_helpers as acquisition_decision_helpers;
pub(crate) use acquisition::decision_pipeline;
pub use acquisition::decision_pipeline::{
    DecisionGate, DecisionPipeline, DuplicateDecisionGate, ReleaseDecidingStep,
};
pub(crate) use acquisition::delay_profile;
pub use acquisition::match_facts::{
    SeriesReferenceNames, TitleMatchEpisode, aside_heads, scene_aliases_for_title,
    written_forms_for_title,
};
pub(crate) use acquisition::policy as acquisition_policy;
pub(crate) use acquisition::release_search as acquisition_release_search;
pub(crate) use acquisition::rss as app_usecase_rss;
pub(crate) use acquisition::search_queries as acquisition_search_queries;
pub(crate) use catalog::catalog as catalog_workflow;
pub(crate) use catalog::facets::handler as facet_handler;
pub(crate) use catalog::helpers as catalog_helpers;
pub(crate) use catalog::release_search as app_usecase_discovery;
pub(crate) use events::activity;
pub(crate) use events::domain_events;
pub(crate) use events::event_views;
pub use import::archive_extraction::{
    ARCHIVE_EXTRACTION_DIR_NAME, ArchiveExtractionFailureKind, ArchiveExtractionRecord,
    ArchiveExtractionRepository, ArchiveExtractionState, ArchiveScratchSummary,
    InMemoryArchiveExtractionRepository, UnsettledArchiveExtraction,
    sweep_archive_workspaces_at_startup,
};
pub(crate) use import::archive_extractor;
pub use import::archive_extractor::initialize_archive_workspace_ownership;
pub(crate) use import::checks as import_checks;
pub(crate) use import::decide as import_decide;
pub(crate) use import::import as import_workflow;
pub use import::import::{
    LibraryFileSameness, library_file_is_import_source_blocking,
    library_file_sameness_without_set_aside_blocking,
};
pub(crate) use import::parameters as import_parameters;
pub(crate) use import::post_download_gate;
pub(crate) use import::seeding_gate;
pub(crate) use import::title_resolution as import_title_resolution;
pub use import::upgrade::{
    LEGACY_UPGRADE_REPLACEMENT_PREFIX, UPGRADE_REPLACEMENT_PREFIX, is_upgrade_replacement_name,
};
pub(crate) use integration::integration as app_usecase_integration;
pub(crate) use library::discovery as library_discovery;
pub(crate) use library::filename_parser as library_filename_parser;
pub(crate) use library::nfo;
pub(crate) use library::rename as library_rename;
pub(crate) use library::title_matching;
pub(crate) use media::audio_requirements;
pub(crate) use media::language_data as media_language_data;
pub use media::language_preference::{
    AudioLanguageMatch, AudioLanguagePreferences, AudioLanguageRank,
};
pub(crate) use quality::canonical as canonical_scoring;
pub(crate) use quality::profile as quality_profile;
pub(crate) use quality::release_group_db;
pub(crate) use quality::release_parser;
pub(crate) use quality::scoring_weights;
pub(crate) use rules::user_rule_input;

pub(crate) use download_client_config::download_client_browser_url;
pub use download_client_config::resolve_download_client_base_url_from_config_json;
pub use import::archive_passwords::redact_archive_diagnostic;
pub use import::completed_download as completed_download_handler;
pub use ports::{
    CatalogDiscoveryCandidatesRecord, CatalogDiscoveryGroup, CatalogDiscoveryGroupKind,
    CatalogDiscoveryQuery, CatalogDiscoveryResult, CatalogDiscoverySectionCandidatesRecord,
    CatalogDiscoverySurface, CollectionPosterUrl, CollectionPosterUrlUpdate,
    DISCOVERY_DEFAULT_SCOPE_KEY, DiscoveryAffinitySignalRecord, DiscoveryBrowseLabel,
    DiscoveryBrowseLabelFamily, DiscoveryCanonicalTagFilterOption, DiscoveryConditions,
    DiscoveryContextIncrementalCommit, DiscoveryContextSnapshotCommit, DiscoveryExternalIdRecord,
    DiscoveryFacetRecord, DiscoveryHomeCandidate, DiscoveryHomeFilterOptions, DiscoveryHomeFilters,
    DiscoveryHomeQuery, DiscoveryHomeResult, DiscoveryHomeSectionCandidatesRecord,
    DiscoveryItemDetailQuery, DiscoveryItemLibraryProvenanceRecord, DiscoveryItemRecord,
    DiscoveryItemsPageRecord, DiscoveryItemsQuery, DiscoveryItemsResult,
    DiscoveryItemsStorageQuery, DiscoveryMatchedSubject, DiscoveryNeighborCacheRecord,
    DiscoveryNeighborItemRecord, DiscoveryNumberCondition, DiscoveryNumberField,
    DiscoveryPendingContextChangeRecord, DiscoveryProgrammeType, DiscoveryPruneReport,
    DiscoveryPublicFeedCommit, DiscoveryRelationKind, DiscoveryRelationSubtype,
    DiscoveryReleaseState, DiscoveryRepository, DiscoverySectionItemsQuery,
    DiscoverySectionItemsRecord, DiscoverySectionRecord, DiscoverySectionResult,
    DiscoverySectionSeed, DiscoverySectionSort, DiscoverySourceTagRecord,
    DiscoverySubmittedSubjectRecord, DiscoverySyncRunRecord, DiscoverySyncStateRecord,
    DiscoverySyncStatus, DiscoveryTextCondition, DiscoveryTextField, DiscoveryValueCondition,
    DiscoveryValueField, EpisodeImageUrlUpdate, EpisodeLayoutWrite, EpisodeOrderSwitch,
    EpisodeRenumber, EpisodeWrite, FilmFileLink, FilmFileLinkState, LibraryGraphClusterRecord,
    LibraryGraphEdgeRecord, LibraryGraphNodeRecord, LibraryGraphRunRecord,
    LibraryGraphSnapshotRecord, MediaRequestQualityProfileReferenceCounts, MediaRequestResolution,
    MediaRequestResolutionResult, MediaRequestSubmissionResult, MediaRequestUpdateResult,
    SeriesMovieExternalIdLookupMatch, SeriesMovieTmdbMatch, SubtitleSyncAlignment,
    SubtitleSyncClient, SubtitleSyncJob, SubtitleSyncRewrite, TitleArtworkUrlUpdate,
    TitleDeletePreviewInfo, TitleExternalIdLookup, TitleExternalIdLookupMatch,
    TitleExternalIdPresence, TitleExternalIdPresenceLookup, UnreadableLibrary,
    UserUiSettingsRepository,
};
pub(crate) mod normalize;
pub use acquisition::submission::describe_acquisition_metrics;
pub use api_keys::reasons::ApiKeyReason;
pub use api_keys::{
    API_KEY_PREFIX, ApiKeyAuthentication, ApiKeyExpiryPreset, ApiKeySummary, CreateApiKey,
    CreatedApiKey, DevelopmentApiKeySeed, UpdateApiKeyAccess, parse_api_key,
};
pub use events::metrics::describe_domain_event_metrics;
pub use events::retention::live_feed_domain_event_types;
pub use import::failed_download as failed_download_handler;
pub use import::post_processing as app_usecase_post_processing;
pub use import::refusal::ImportReason;
pub use import::source_fault::{
    import_read_reason_of, import_source_fault_fact, import_source_fault_of,
    import_source_fault_of_io, import_source_fault_sentence,
};
pub use import::srrdb::{SRRDB_API_BASE_URL, SrrdbHttpFilenameLookup};
pub use import::thediscdb::{THEDISCDB_BASE_URL, TheDiscDbHttpLookup};
pub use import::upgrade;
pub use import::workflow::held_download_recheck_max_seconds;
pub use integration::dynamic_config_fields::{
    download_client_stored_config_fallback_fields, stored_config_keys_as_secrets,
};
pub use integration::indexer_caps_cache::{
    CapsRequestCache, IndexerCapsDiagnostic, IndexerCapsRefreshContext, IndexerCapsSource,
    ResolvedIndexerCaps, cached_indexer_caps,
};
pub use integration::tracked_downloads;
pub use integration::weaver_link;
pub use library::filesystem_walk;
pub use library::leftover_title_folders::EmptyDuplicateTitleFolderReport;
pub use library::media_file_exclusion::{ExcludedMediaFile, MediaFileDeletionExclusion};
pub use library::media_file_page::{
    LibraryMediaFileFilter, LibraryMediaFileFilterOptions, LibraryMediaFilePage,
    LibraryMediaFilePageRequest, LibraryMediaFileProjection, LibraryMediaFileRow,
    LibraryMediaFileScope, LibraryMediaFileSelection, LibraryMediaFileSortKey,
    LibraryMediaFileTotals, LibraryMediaFileWindow, MediaFileRequestRefusal,
};
pub use library::pending_imports::{
    PENDING_IMPORT_FOLDER_OWNERSHIP_REASON_CODES, PENDING_IMPORT_IGNORE_BATCH_MAX,
    pending_import_item_requires_action,
};
pub use library::recycle_bin;
pub use metrics_support::describe_freshness_and_health_metrics;
pub use notifications::runtime::{
    NotificationSubscriptionTargetCreate, NotificationSubscriptionTargetUpdate,
};
pub use oauth::reasons::OAuthReason;
pub use oauth::{
    CreateOAuthClientRegistration, OAUTH_E2E_CLIENT_ENV, OAUTH_E2E_CLIENT_ID,
    OAUTH_GENERIC_NATIVE_CLIENT_ID, OAUTH_JELLYFIN_LINK_SCOPE, OAUTH_LIBRARY_SCOPE,
    OAuthClientInfo, OAuthClientKind, OAuthClientSource, OAuthConnectedAppSummary, OAuthIssuedCode,
    OAuthTokenPair, UpdateOAuthClientRegistration,
};
pub use plugins::catalog::blake3_digest as plugin_wasm_blake3_digest;
pub use plugins::catalog::decompress_zstd as plugin_wasm_decompress_zstd;
pub use plugins::catalog::verify_split_digest as plugin_wasm_verify_split_digest;
pub use plugins::managed_rules;
pub use plugins::plugins::decode_persisted_plugin_wasm_payload;
pub use plugins::plugins::{PluginBlocker, RuntimePluginLoadReport};
pub use plugins::reasons::PluginReason;
pub use plugins::settings::PluginSettingsView;
pub use plugins::update_refusal::PluginUpdateRefusalReason;
pub use plugins::wasi_target::{ADVERTISED_WASI_TARGETS, RUNNABLE_WASI_TARGETS, WasiTarget};
pub use quality::evaluations::{
    FileScoreEvaluation, FileScoreEvaluationView, ScoreEvaluationEntry, ScoreRefreshSelection,
};
pub use quality::release_dedup;
pub use quality::release_listing::{
    ReleaseListingView, release_listing_view, search_result_listing_json,
};
pub use release_facts::{ReleaseExternalIds, ReleaseFacts};
pub use rules::metrics::describe_rule_metrics;
pub use services::{
    ActiveImportStream, ActiveImportStreamHandle, ActiveImportStreamPhase, ActiveImportStreamSync,
    DownloadClientCategoryAdmissionSnapshot, DownloadClientCategorySnapshotStore,
    DownloadQueueSnapshotCache, DownloadQueueSync, ImportCancellation,
    PluginInstallInProgressError, PluginInstallOperationKind, PluginInstallOrchestrator,
    PluginInstallProgressSnapshot, PluginInstallState, RuntimeFeature, RuntimePerformanceClass,
    RuntimePerformanceSnapshot, describe_download_queue_metrics,
};
pub use transcoding::workers::metrics::describe_transcode_link_metrics;
pub use types::canonicalize_jellyfin_user_id;
pub use upstream_scheduler::{
    AccountQuotaKey, AdmissionReason, DeferralReason, EstimatedCost, ExpectedValueHint,
    OutboundDestinationCooldownSnapshotEntry, OutboundHostRpsSnapshotEntry,
    OutboundRateLimitSnapshot, RSS_FRESHNESS_ESCALATION_THRESHOLD, RateLimitCooldownAction,
    RssDueIndexers, RssFreshnessContext, SchedulerAdmission, SchedulerBatchDecision,
    SchedulerBatchRequest, SchedulerCandidate, SchedulerCandidateId, SchedulerFeedback,
    SchedulerFeedbackOutcome, SchedulerIntent, SchedulerLease, SchedulerOperation,
    SchedulerPluginKind, SchedulerSnapshot, SchedulerSnapshotEntry, SchedulerSnapshotFilter,
    SearchLearningContext, SkipReason, UpstreamScheduler, rss_poll_is_due, rss_poll_reached_marker,
};
pub const SCRYER_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const LIBRARY_SCAN_MAX_RECURSIVE_DEPTH: usize =
    library::discovery::LIBRARY_SCAN_MAX_RECURSIVE_DEPTH;

use chrono::{DateTime, Duration, Utc};
use scryer_domain::{
    AppPermission, AppPermissionMask, BlocklistEntry, CalendarEpisode, Collection, CollectionType,
    CompletedDownload, DomainEvent, DomainEventFilter, DomainEventType, DownloadClientConfig,
    DownloadQueueItem, DownloadQueueState, Episode, ExternalId, HistoryEvent, Id, ImportFileResult,
    ImportMode, ImportRecord, ImportResult, ImportStatus, IndexerConfig, Library, MediaFacet,
    MediaRequest, MediaRequestKeys, MediaServerConnection, MediaServerDefaultLibraryGrant,
    MediaServerPathMapping, MediaServerProvider, NewDomainEvent, NewDownloadClientConfig,
    NewIndexerConfig, NewTitle, PluginCatalogSource, PluginCatalogStatusRecord, PluginInstallation,
    PolicyInput, PolicyOutput, RulePackInstallation, RuleSet, SubtitleProviderConfig, TaggedAlias,
    Title, TitleHistoryEventType, TitleHistoryRecord, User,
};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{Mutex, OnceCell, RwLock, Semaphore, broadcast};

pub type AppResult<T> = Result<T, AppError>;

pub use scryer_domain::{
    EffectiveProfileSlot, LibraryProfileSlot, ProfileSlot, ProfileSlotPlacement,
    TitleProfileSlotOverride, effective_profile_slots,
};

use crate::quality_profile::resolve_profile_id_for_title;
pub use acquisition::admission::GrabAdmissionReason;
pub use acquisition::delay_profile::{
    DELAY_PROFILE_CATALOG_KEY, DelayDecision, DelayProfile, DelayProfileCatalogError,
    DelayProfileRefusal, PreferredProtocol, is_usenet_source, normalize_delay_profile,
    parse_delay_profile_catalog, resolve_delay_decision, resolve_delay_profile,
    validate_delay_profile_catalog,
};
pub use acquisition::grab_job::{GrabJobOutcome, GrabJobReport};
pub use acquisition::pending::StandbyReason;
pub use acquisition::policy::AcquisitionThresholds;
pub use acquisition::seed_goals::{
    ReleaseSeedMinimums, ResolvedSeedGoals, SeedGoalRequest, SeedGoalResolutionSource,
    SeedGoalResolver, prowlarr_managed_goal_profile, prowlarr_managed_minimum_seeders,
    release_extra_f64, release_extra_i64,
};
pub use acquisition::target_cache::AcquisitionTargetCacheStats;
pub use acquisition::targets::AcquisitionDerivationProfile;
pub use acquisition::walk_intensity::{AUTO_QUIET_TARGET_THRESHOLD, AcquisitionWalkIntensity};
pub use acquisition::wanted_views::{
    AcquisitionSearchJobView, AcquisitionSearchProgress, AcquisitionSearchRequest,
    PageConvergenceScope, WantedConvergenceState, WantedItemType, WantedScopeView,
    WantedViewConvergence, WantedViewFilter,
};
pub use acquisition_workflow::start_background_acquisition_poller;
pub use app_usecase_integration::derive_download_queue_display_state;
pub use app_usecase_integration::enrich_download_queue_items_from_submissions;
pub use app_usecase_integration::matches_download_activity_filter;
pub use app_usecase_integration::matches_download_queue_filter;
pub use app_usecase_integration::validate_persisted_proxy_config;
pub use app_usecase_integration::{DownloadImportActions, derive_download_queue_import_actions};
pub use app_usecase_integration::{
    DownloadQueuePollerOptions, start_download_queue_poller,
    start_download_queue_poller_with_options,
};
pub use app_usecase_integration::{DownloadSeedingState, derive_download_seeding_state};
pub use app_usecase_post_processing::{PostProcessingContext, run_post_processing};
pub use app_usecase_rss::RssSyncReport;
pub use application_upgrade::refusal::ApplicationUpgradeReason;
pub use audio_requirements::inferred_audio_track_language;
#[cfg(test)]
pub(crate) use audio_requirements::missing_required_audio_languages;
pub(crate) use audio_requirements::{RequiredAudioVerdict, classify_required_audio};
pub(crate) use audio_requirements::{
    normalize_required_audio_languages, normalize_required_audio_requirements,
    release_audio_language_hints_for_title, required_audio_languages_match,
    resolve_required_audio_requirements, title_audio_language_context,
};
pub use catalog::facets::definition::{
    FacetDefinition, FacetSettings, MediaClass, MetadataEntity, NamingFamily, PrimaryIdSource,
    SampleRule, TitleFiles, facet_definition, facet_definition_by_id, facet_definitions,
};
pub use catalog::facets::handler::{
    FacetHandler, HydrationResult, movie_to_hydration_result, series_to_hydration_result,
};
pub use catalog::facets::movie::MovieFacetHandler;
pub use catalog::facets::registry::FacetRegistry;
pub use catalog::facets::series::SeriesFacetHandler;
pub use catalog::interactive_release_search::RawSearchReason;
pub use catalog::interactive_release_search::{
    InteractiveIndexerSkipReason, InteractiveReleaseSearchIndexerStatus,
    InteractiveReleaseSearchIndexerView, InteractiveReleaseSearchRequest,
    InteractiveReleaseSearchSnapshot, InteractiveReleaseSearchState,
    InteractiveSearchArtifactBundle, InteractiveSearchArtifactTarget, QueueUnlinkedReleaseOutcome,
    RAW_SEARCH_PAGE_SIZE, RawSearchOutputLease, RawSearchPage, RawSearchRow,
    RawSearchSourceProgress, SearchPrincipal,
};
pub use catalog::reasons::CatalogReason;
pub use catalog::release_search::IndexerQueryBudgetReason;
pub use catalog::release_search::ReleaseSearchReason;
pub use catalog::release_search::{all_releases_blocklisted, release_candidate_fingerprint};
pub use catalog::title_artwork::{
    TitleArtworkGoneReporter, TitleArtworkOptionView, TitleArtworkView, is_image_source_gone,
};
pub use catalog::title_hydration::start_background_title_hydration_loop;
pub use catalog::title_images::ImageJobReason;
pub use catalog::title_images::start_background_title_image_loop;
pub use catalog::workflow::{
    DeleteEpisodeFilesJobAccepted, DeleteMediaFilesJobAccepted, DeleteTitlesJobAccepted,
    DeleteTitlesJobItem, DeleteTitlesJobRequest, SameFilmPairing,
};
pub use contracts::{
    AcquisitionScopeCoordinates, AcquisitionScopeKey, AcquisitionScopeStatesQuery,
    AcquisitionScopeStatusTally, ActivityWindowCounts, ArrFileEvidence, ArrFileOrigin,
    ArrFileReleaseType, ArrReleaseRevision, ArtifactBytes, AudioStreamDetail, BlocklistMatch,
    CanonicalDownloadIdentityDisposition, ClaimedMediaFile, ClientJobLocator, CollectionUpdate,
    ConfirmMediaIssue, DashboardActivityStats, DeleteExecutionConfirmation,
    DownloadClientAddRequest, DownloadClientBindingRecord, DownloadClientConfigUpdate,
    DownloadClientMarkImportedRequest, DownloadClientRetryOutcome, DownloadClientStatus,
    DownloadOrigin, DownloadPasswordCandidates, DownloadRecord, DownloadSubmission,
    DownloadSubmissionActorSnapshot, DownloadSubmissionIdentity, DownloadSubmissionPurpose,
    EpisodeFileReassignOutcome, EpisodeFileReassignRequest, EpisodeFileReassignment,
    EpisodeLinkReplacement, EpisodeUpdate, ExplanationRead, FileEpisodeLinkRecord,
    ImageSubtitleGenerator, ImportArtifact, IndexerArtifactLease, IndexerArtifactResolutionRequest,
    IndexerConfigSyncResult, IndexerConfigUpdate, IndexerDownloadClientMappingCatalog,
    IndexerDownloadClientMappingClient, IndexerDownloadClientMappingIndexer,
    IndexerDownloadClientProviderCompatibility, IndexerRoutingEntry, IndexerRoutingPlan,
    IndexerSearchEligibility, IndexerSyncPlan, IndexerValidationResult, InsertMediaFileInput,
    ManagedIndexerChildPlan, ManagedIndexerRoutingScope, MediaAnalysisOutcome, MediaFileAnalysis,
    MediaFileCatalogDisposition, MediaFileProfileMove, MediaFileProfileMoveOutcome,
    MediaFileProfileMoveRequest, MediaFileProfileRestore, MediaFileRole, MediaIssueRecycleIntent,
    NewBlocklistEntry, NewMediaIssue, NewProxyConfig, NewSeedingProfile, NotificationScopeIdUpdate,
    ObservationResolution, ObservedClientJob, PendingReleasePageSort, PendingReleasesPageQuery,
    PendingStagedNzb, PersistedSeedGoals, PreparedIndexerArtifact, ProwlarrSyncReport,
    ProxyConfigUpdate, ProxyTestResult, QueueDownloadOutcome, QueuedDownloadResult,
    QueuedManualImport, QueuedReleaseSelection, RecordedFacet, ReleaseDecisionsQuery,
    ResolvedDownloadArtifact, SearchMode, SeedingProfileUpdate, StagedNzbRef, StandbyQueueChoice,
    StandbyQueueOutcome, StorageRootUsage, SubmissionConflictPolicy, SubmissionScope,
    SubmissionScopeConflict, SubtitleCleanupInput, SubtitleCleanupOrigin, SubtitleCleanupOutput,
    SubtitleGenerationImage, SubtitleGenerationInput, SubtitleProviderConfigUpdate,
    SubtitleProviderValidationResult, SubtitleStreamDetail, SuccessfulGrabCommit,
    TerminalDownloadHistoryRow, TitleHistoryConditions, TitleHistoryFilter, TitleHistoryOccurred,
    TitleHistoryPage, UnconfirmedDownloadSubmission, UnmarkedMediaIssue, WantedSearchOutcome,
    indexer_search_eligibility,
};
pub use discovery::DiscoveryReason;
pub use discovery::LibraryGraphReason;
pub use disk::capacity::{
    CapacityCaveat, folder_space_blocking, sampled_available_bytes, start_storage_capacity_sampler,
};
pub use domain_events::DomainEventActor;
pub use download_client_config::DownloadClientConfigReason;
pub use download_client_path_mappings::DownloadPathMappingReason;
pub use download_client_path_mappings::completed_download_path_is_settled_here;
pub use download_client_path_mappings::{
    DownloadClientRemotePathMapping, RemotePathMappingOutcome,
    apply_remote_path_mappings_to_completed_download, apply_remote_path_mappings_to_status,
    has_download_client_remote_path_mappings, parse_download_client_remote_path_mappings,
    remap_remote_path,
};
pub use event_views::{
    apply_download_queue_projection_event, apply_job_next_run_projection_event,
    apply_job_run_projection_event, apply_library_scan_projection_event, replay_active_job_runs,
    replay_download_queue_state, replay_job_next_runs, replay_library_scan_state,
    sorted_download_queue_items,
};
pub use events::activity::{ActivityChannel, ActivityEvent, ActivityKind, ActivitySeverity};
pub use events::activity_api::EventReason;
pub use events::activity_api::{
    DOMAIN_EVENT_FEED_SOURCE_PAGE_BUDGET, DomainEventFeedPage,
    is_supported_title_history_event_type, supported_title_history_event_types,
};
pub use external_import::ExternalImportReason;
pub use folder_create::FolderCreateReason;
pub use fs_safety::FsSafetyReason;
pub use identity::authorization::AuthorizationReason;
pub use import::archive_extraction::ArchiveExtractionReason;
pub use import::decide::BlocklistReason;
pub use import::disc_folder_pick::{
    DiscAudioCodec, DiscAudioLayout, DiscFolderAudioTrack, DiscFolderSubtitleTrack,
    DiscFolderTitle, DiscFolderTitlePart, DiscFolderTitles,
};
pub use import::failed_download::DownloadFailureReason;
pub use import_workflow::IMPORT_STALE_RECOVERY_SECONDS;
pub use import_workflow::disc_import::{
    disc_pick_refusal, ended_disc_copy_for_same_title, manual_pick_payload_is_disc,
};
pub(crate) use import_workflow::fail_active_manual_import_for_source;
pub use import_workflow::film_link::reasons::FilmLinkReason;
pub use import_workflow::film_link::{
    FilmLinkAddCandidate, LinkedFilmChoice, LinkedFilmDelete, LinkedFilmOther,
    LinkedFilmOtherPreview, LinkedFilmPreview, LinkedFilmRemoval, film_link_failure_code,
};
pub use import_workflow::{
    HeldDownloadClientPolicy, HeldSourcesReason, HeldSourcesRelease, HeldSourcesReleaseOffer,
    HeldSourcesSettlement, HeldWorkspacePreserved, MANUAL_IMPORT_VERDICT_MAX_EPISODES_PER_ROW,
    MANUAL_IMPORT_VERDICT_MAX_ROWS, ManualImportCandidateMapping, ManualImportCurrentFile,
    ManualImportExecutionResult, ManualImportFileMapping, ManualImportFileResult,
    ManualImportRequestPayload, ManualImportVerdict, ManualImportVerdictRequest,
    ManualImportVerdictRow, begin_manual_import_selection, execute_manual_import,
    execute_queued_manual_import, import_completed_download, import_staging_path,
    manual_import_other_pick_queued, manual_import_verdicts, manual_pick_payload_is_queued,
    release_held_import_sources, retry_failed_import, start_background_manual_import_poller,
};
pub use indexer_category::IndexerCategoryReason;
pub use indexer_clients::IndexerClientReason;
pub use indexer_requests::{
    IndexerDailyQuotaReason, IndexerMonthlyQuotaReason, IndexerUsageLimitReason,
};
pub use integration::download_queue_commands::start_background_download_delete_poller;
pub use integration::indexer_caps_cache::IndexerCapsReason;
pub(crate) use integration::integration::ManualImportSourceResolution;
pub use integration::refusal::IntegrationReason;
pub use integration::tracked_downloads::DownloadOriginReason;
pub use integration::workflow::{
    ImportRecordResultOverlay, import_record_result_overlay, start_navigation_badge_facts_refresh,
};
pub use jobs::jobs::start_background_custom_job_scheduler;
pub use jobs::jobs::start_background_library_refresh_loop;
pub use jobs::reasons::JobsReason;
pub use library::rename::{
    LibraryNumberingSwitchResult, LibraryRenamer, NullLibraryRenamer, RenameApplyItemResult,
    RenameApplyResult, RenameApplyStatus, RenameCollisionPolicy, RenameMissingMetadataPolicy,
    RenamePlan, RenamePlanItem, RenamePlanTitleFolder, RenameReason, RenameWriteAction,
    StoredRenameReason, build_rename_plan_fingerprint, render_rename_template,
    sanitize_filesystem_component,
};
pub(crate) use library::rename::{
    effective_title_folder_path, normalize_season_folder_template_or_default,
    normalize_specials_folder_template_or_default, normalize_title_folder_template_or_default,
    render_episode_folder_name, validate_rename_template_for_facet,
    validate_season_folder_template, validate_specials_folder_template,
    validate_title_folder_template,
};
pub use lifecycle_rules::maintainerr::MaintainerrImportReason;
pub use lifecycle_rules::reasons::LifecycleReason;
pub use location::backfill::start_full_hash_backfill_worker;
pub use media::language::{
    MAX_SEARCH_LANGUAGES, METADATA_LANGUAGE_CODES, SEARCH_LANGUAGE_CODES,
    audio_languages_from_stored, metadata_language_choices, normalize_detected_audio_language_code,
    normalize_detected_audio_languages, normalize_detected_subtitle_language_code,
    normalize_detected_subtitle_languages, normalize_known_audio_language_code,
    normalize_metadata_language_code, normalize_search_language_code, normalize_search_languages,
    stored_audio_languages,
};
pub use media_file_source::{MediaFileSource, MediaFileSourceFacts, MediaFileSourceKind};
pub use media_requests::reasons::MediaRequestReason;
pub use media_requests::snapshot::{
    MEDIA_REQUEST_SNAPSHOT_SCHEMA_VERSION, MediaRequestMetadataSnapshot,
    MediaRequestMetadataSnapshotExt,
};
pub use media_requests::{
    ApproveMediaRequestOutcome, ApprovedAudioLanguages, CLAIM_RELEASE_REQUEST_CANCELED,
    CLAIM_RELEASE_REQUEST_REJECTED, ListMediaRequestsInput, MEDIA_REQUEST_LIST_DEFAULT_LIMIT,
    MEDIA_REQUEST_LIST_MAX_LIMIT, MediaRequestAdmission, SubmitMediaRequestInput,
    SubmitMediaRequestOutcome, UpdateMediaRequestInput,
};
pub use media_servers::refusal::MediaServerReason;
pub use media_servers::{
    EmbyConnectionMode, EmbyLocalSetupMethod, MediaServerConnectionAccount,
    MediaServerConnectionDraft, MediaServerConnectionPatch, MediaServerPlaybackLink,
    start_background_media_server_playback_reconciliation_loop,
};
pub use network_bind::NetworkReason;
pub use plugins::plugins::{
    ManualPluginPreview, PluginCatalogStatus, RegistryPlugin, RulePackRegistryEntry,
    RulePackTemplate, VerifiedRulePack, disabled_builtin_provider_types, is_indexer_plugin_type,
};
pub use ports::PortReason;
pub use ports::{
    MediaServerCatalogItem, MediaServerCatalogItemKind, RULE_SET_HISTORY_SOURCES_KEPT,
    RuleSetHistoryAction, RuleSetHistoryChange,
};
pub use quality::refusal::QualityReason;
pub use request_rules::reasons::RequestRuleReason;
pub use request_rules::{
    ArbitratedShaping, Arbitration, ArbitrationReason, LIBRARY_PERMISSION_DECIDER,
    PREFLIGHT_REQUEST_ID_PREFIX, REQUEST_MAX_LEASE_DAYS, RecordedVote, RequestDecisionReason,
    RequestDraft, RequestEvaluation, RequestEvaluationPurpose, RequestPreflight, RequestRuleDraft,
    RequestRulePreviewRequest, RequestRulePreviewResult, RequestRulePreviewSource,
    RequestRuleSample, RequestRuleScope, RequestRuleSetDetail, RequestRuleValidation,
    RequestRulesEngineCache, RequestRulesEngineHandle, ResolvedShaping, ScopedError, ScopedVote,
    ShapedValue, ShapingRefusal, arbitrate, validate_lease_days, validate_tag_list,
};
pub use request_rules::{
    MEDIA_ISSUE_DECISION_REQUEST_ID_PREFIX, ReportArbitration, ReportVerdict, RequestFallback,
    RequestRuleKind, RequestRuleReportSample, arbitrate_report,
};
pub use rules::arr_custom_format::ArrCustomFormatReason;
pub use rules::refusal as rule_refusal;
pub use scripts::schedule::ScriptReason;
pub use security::backup::{AutoBackupRunOutcome, start_background_auto_backup_scheduler};
pub use security::backup_bundle::{
    BACKUP_RESTORE_HYDRATION_DERIVED_TABLES, BACKUP_TABLE_CATALOG, BLOB_MARKER_BASE64,
    BLOB_MARKER_TYPE, BackupBundleExportRequest, BackupBundleInspectSummary,
    BackupBundleRestorePayload, BackupBundleStaging, BackupExportOutcome, BackupExportSecrets,
    BackupHydrationDerivedTable, BackupInstanceSecrets, BackupRestorePreparedBundle,
    BackupStagingTablesDir, BackupTableCatalogEntry, BackupTableClassification, EXPORT_BATCH_SIZE,
    PreparedBackupBundleDirectory, RESTORE_VERSION_CONTRACT_HINT, backup_export_table_names,
    backup_table_part_filename, inspect_backup_bundle, prepare_backup_restore_payload,
    restore_resets_hydration_derived_state, validate_inspected_bundle_is_restorable,
    validate_restore_manifest_table_set,
};
pub use security::external_accounts::{ExternalAuthRuntimeConnection, ExternalAuthRuntimeSettings};
pub use security::reasons::SecurityReason;
pub use security::restore_control::refusal as restore_refusal;
pub use security::restore_control::{
    RESTORE_WORK_BUDGET, RestoreDeadline, RestoreReader, check_restore_deadline,
    current_restore_deadline,
};
pub use security::restore_job::{
    RESTORE_JOB_FILENAME, RestoreCoordinator, RestoreJobKind, RestoreJobPhase, RestoreJobStatus,
    read_restore_job,
};
pub use security::restore_run::RestoreRun;
pub use services::refusal::ServiceReason;
pub use settings::runtime::MetadataGatewayReason;
pub use settings::settings::{
    AcquisitionSettings, AudioLanguagePreferenceOverrides, AudioLanguagePreferenceSettings,
    AutoBackupSettings, BackupSettings, DiscoveryCountry, DownloadClientRoutingSettingsEntry,
    ExternalImportLibrarySettingsAutoApplyDraft, ExternalImportLibrarySettingsAutoApplyResult,
    ExternalImportSettingsAutoApplySkip, FacetScoringPersonaSelection, GeneralSettings,
    IndexerRoutingSettingsEntry, InstanceFeatures, LibraryAudioLanguageDefaults,
    LibraryPathsSettings, LibrarySettings, LibrarySettingsOverrideDraft, MediaSettings,
    MovieAvailabilityOverrides, MovieAvailabilitySettings, PluginAutoUpdateSettings,
    PublicUrlChangePreview, PublicUrlSettings, QualityProfileSelection, QualityProfileSettings,
    RequestQualityProfileSettings, SaveQualityProfileSettings, SecuritySettings, ServiceSettings,
    StopMonitoringDefault, Subsystem, SubtitleSettings, UpdateAutoBackupSettings,
    UpdateBackupSettings, UpdateFacetScoringPersonaSelection, UpdateGeneralSettings,
    UpdateMediaSettings, UpdatePluginAutoUpdateSettings, UpdateQualityProfileSelection,
    UpdateScriptInterpreterSettings, UpdateSecuritySettings, UpdateServiceSettings,
    UpdateSubtitleSettings, validated_title_audio_overrides, validated_title_audio_patch,
};
pub use subtitles::orchestration::{
    DownloadSubtitleForMediaFileRequest, SubtitleFileSearchTrigger, SubtitleSearchOutcome,
    SubtitleSearchStatus, spawn_subtitle_search_for_file, start_background_subtitle_poller,
};
pub use subtitles::refusal::SubtitleReason;

pub(crate) const LIBRARY_SCAN_GLOBAL_TITLE_WALK_CONCURRENCY: usize = 4;
pub(crate) const LIBRARY_SCAN_MOVIE_TITLE_ANALYSIS_GROUP_CONCURRENCY: usize = 24;
pub(crate) const LIBRARY_SCAN_EPISODIC_TITLE_ANALYSIS_GROUP_CONCURRENCY: usize = 4;
pub(crate) const LIBRARY_SCAN_MOVIE_FILE_ANALYSIS_CONCURRENCY_PER_WALK: usize = 1;
pub(crate) const LIBRARY_SCAN_EPISODIC_FILE_ANALYSIS_CONCURRENCY_PER_WALK: usize = 6;
pub(crate) const GLOBAL_LIBRARY_SCAN_ANALYSIS_CONCURRENCY: usize = 24;
pub use acquisition::reasons::AcquisitionReason;
pub use acquisition::recorded_decision::RecordedReleaseDecisionCode;
pub use acquisition::release_search::{ReleaseAutoDecisionCode, release_strategy_kind_for_label};
pub use helpers::NATIVE_DOWNLOAD_CLIENT_TYPES;
pub use helpers::{
    HashDomain, IdentityEncodeError, MAX_USER_TAGS_PER_TITLE, MAX_USER_TITLE_TAG_LEN,
    RESERVED_TITLE_TAG_PREFIX, accepted_inputs_for_client, background_worker_priority,
    blake3_identity_bytes, blake3_identity_hex, blake3_identity_hex_of_bytes,
    http_capabilities_for_client, indexer_listing_page_fingerprint, is_password_protection_marker,
    is_reserved_title_tag, nice_thread, normalize_release_name, normalize_release_password,
    normalize_user_title_tag, normalize_user_title_tags, require_title_tag_count,
    title_tag_count_allowed,
};
pub(crate) use helpers::{
    INHERIT_QUALITY_PROFILE_VALUE, await_cancellable, await_cancellable_app_result,
    normalize_release_attempt_hint, normalize_release_selection_signature, normalize_show_text_opt,
    normalize_tags, parsed_episode_lookup_season, sanitize_ids, to_hex,
};
pub use image_format::{ImageFormat, MAX_SOURCE_IMAGE_BYTES};
pub use image_proxy::{
    ImageProxyVariant, image_proxy_source_token, image_proxy_variant, image_proxy_variants,
    image_upstream_variant_url,
};
pub use indexer_errors::{
    CONNECTION_TEST_INDEXER_ID, ClassifiedIndexerError, IndexerErrorRecorder,
    IndexerErrorRepository, NullIndexerErrorRecorder, PREVIEW_MANAGED_SYNC_INDEXER_ID,
    UNKNOWN_INDEXER_ERROR_MESSAGE, classify_indexer_http_response, classify_newznab_error_message,
    indexer_error_history_is_persistable, indexer_response_content_type,
    redact_indexer_response_headers, unknown_indexer_error,
};
pub use indexer_requests::{
    CALL_OTHER, CALL_SOLVER, INDEXER_API_REQUESTS_METRIC, IndexerRequestResult,
    IndexerRequestTally, newznab_call_label,
};
pub use jobs::definitions::{
    JobCategory, JobDefinition, JobKey, JobProgressUnit, JobRun, JobRunActivity,
    JobRunControlHooks, JobRunControls, JobRunHistoryFilter, JobRunProgress, JobRunQueueSlot,
    JobRunRecord, JobRunSourceMode, JobRunSourceRead, JobRunStatus, JobRunSubject, JobRunTracker,
    JobRunsOn, JobScheduleBasis, JobScheduleInfo, JobScheduleKind, JobScheduleWindow, JobSection,
    JobTriggerSource, JobWaitReason, LIFECYCLE_PLAYBACK_WATCH_INTERVAL_SECONDS,
    LIFECYCLE_RULE_EVALUATION_INTERVAL_SECONDS, LONG_RUNNING_JOB_KEYS, LibraryProbeSignature,
};
pub use jobs::handle::{AttachedControls, JobRunHandle, JobRunOutcome, JobRunRegistration};
pub use jobs::services::{ServiceKey, ServiceState, ServiceStatus, ServiceTracker};
pub use library::user_delete::{
    DeleteEpisodeFilePreviewResult, DeleteEpisodeFilesPreview, DeleteMediaFilePreviewResult,
    DeleteMediaFilesPreview, DeletePreview, DeleteTitlesPreview, MAX_BULK_DELETE_MEDIA_FILES,
    MediaFileDisposal, PolicyDeleteAuthorization,
};
pub use library_scan::{
    AdultTitles, AnimeEpisodeMapping, AnimeMapping, AnimeMovie, BulkArtworkUrlResult,
    BulkMetadataResult, DiscoveryChartSignal, DiscoveryContentCertification,
    DiscoveryContentRating, DiscoveryContextChangeType, DiscoveryContextChangedSubjectInput,
    DiscoveryContextChangesInput, DiscoveryContextChangesResult, DiscoveryContextMediumMixInput,
    DiscoveryContextSnapshotAckResult, DiscoveryContextSnapshotPageResult,
    DiscoveryContextSnapshotStatusResult, DiscoveryContextSnapshotSubmitInput,
    DiscoveryContextSnapshotSubmitResult, DiscoveryDashboardResult, DiscoveryDashboardSection,
    DiscoveryExternalIdInput, DiscoveryFacet, DiscoveryProviderSignal, DiscoveryPublicFeedInput,
    DiscoveryRankComponent, DiscoveryRatingProvenance, DiscoveryRelatedGroup,
    DiscoveryRelatedResult, DiscoverySnapshotFacetGroup, DiscoverySnapshotFacetValue,
    DiscoverySourceTag, DiscoverySubjectInput, DiscoveryTitle, EpisodeArtworkUrls, EpisodeMetadata,
    LibraryDirectoryScanResult, LibraryFile, LibraryFileBatch, LibraryFileBatchReceiver,
    LibraryGraphAxis, LibraryGraphGatewayCluster, LibraryGraphGatewayEdge,
    LibraryGraphGatewayInput, LibraryGraphGatewayNode, LibraryGraphGatewayResult,
    LibraryScanSummary, LibraryScanner, MetadataGateway, MetadataSearchItem, MetadataSearchQuery,
    MovieMetadata, MovieTitleBulkResult, MovieTitleRef, MultiMetadataSearchResult,
    RichMetadataSearchItem, SeasonMetadata, SeriesArtworkUrls, SeriesMetadata,
    SeriesTitleBulkResult, SeriesTitleRef, TITLE_RECOMMENDATIONS_BATCH_SIZE, TitleArtworkUrls,
    TitleExternalRef, TitleRecommendationRelation, TitleRecommendationsInput, TitleResolution,
    TitleResolutionReason,
};
pub use library_scan_progress::{LibraryScanPhaseProgress, LibraryScanSession, LibraryScanTracker};
pub use location::model::VerificationDepth;
pub use location::reasons::LocationReason;
pub use media::analyzer::NativeMediaAnalyzer;
pub use media::reasons::MediaReason;
pub use media::unreadable::{MediaSourceUnreadable, MediaSourceUnreadableCause};
pub use notifications::dispatcher::start_notification_dispatcher;
pub use notifications::reasons::NotificationReason;
pub use null_repositories::NullIndexerErrorRepository;
pub use null_repositories::{
    NullAcquisitionScopeStateRepository, NullAcquisitionStateRepository, NullBlocklistRepository,
    NullDomainEventRepository, NullDownloadQueueCommandRepository, NullDownloadRegistryRepository,
    NullDownloadSubmissionRepository, NullExternalImportMonitorSnapshotRepository,
    NullExternalImportSetupSecretDraftRepository, NullFileImporter, NullHousekeepingRepository,
    NullImportArtifactRepository, NullImportRepository, NullIndexerSearchLearningRepository,
    NullIndexerStatsTracker, NullJobRunRepository, NullLibraryProbeRepository,
    NullLibraryRepository, NullLibraryScanUnmatchedItemRepository, NullLifecycleClaimRepository,
    NullLifecycleEvaluationRepository, NullLifecycleRuleSetRepository,
    NullLocationOperationRepository, NullLogicalBackupExporter, NullMediaFileRepository,
    NullMediaRequestRepository, NullMediaServerConnectionRepository,
    NullNotificationChannelRepository, NullNotificationSubscriptionRepository, NullOAuthRepository,
    NullPendingReleaseRepository, NullPluginDescriptorLoader, NullPluginHttpTrustConfigRuntime,
    NullPluginInstallationRepository, NullPostProcessingScriptRepository,
    NullProxyConfigRepository, NullRequestRuleDecisionRepository, NullRequestRuleSetRepository,
    NullRuleSetRepository, NullScopeIndexerCoverageRepository, NullSettingsRepository,
    NullStagedNzbStore, NullSubtitleDownloadRepository, NullSystemInfoProvider,
    NullTitleImageProcessor, NullTitleImageRepository, NullUpstreamScheduler,
    NullWorkflowOperationRepository,
};
pub use scryer_domain::{LibraryScanMode, LibraryScanStatus};
// ── Lifecycle safety probes ─────────────────────────────────────────────
pub use null_repositories::NullMediaServerPlaybackProbe;
// ── Media-server watch signals ──────────────────────────────────────────────
/// The RSS cadence knob lives beside the RSS lane it governs, but the upstream
/// scheduler in the acquisition infrastructure crate has to honour the very same
/// value — so it is resolved once, here, rather than parsed on both sides.
pub use acquisition::rss::external::{
    ExternalReleaseInput, ExternalReleaseOutcome, ExternalReleaseProtocol, ExternalReleaseStatus,
};
pub use acquisition::rss::{
    DEFAULT_RSS_SYNC_TICK, DEFAULT_RSS_TARGET_INTERVAL, MINIMUM_RSS_TARGET_INTERVAL,
    RSS_SYNC_TICK_ENV, RSS_TARGET_INTERVAL_ENV, parse_rss_sync_tick, parse_rss_target_interval,
    rss_sync_tick_period, rss_target_interval,
};
/// Per-client failure record and its repository port.
///
/// The struct is re-exported under a distinct name because
/// `contracts::DownloadClientStatus` (the live health-probe result) already
/// owns `DownloadClientStatus` at the crate root.
pub use escalation_backoff::DownloadClientStatus as DownloadClientBackoffStatus;
pub use null_repositories::{NullMediaServerSignalRepository, NullMediaServerSignalSource};
pub use ports::{
    ARCHIVE_HOLD_REASON_PAYLOAD_KEY, ARCHIVE_HOLD_RELEASED_PAYLOAD_KEY,
    AcquisitionScopeStateRepository, AcquisitionStateRepository, AnalysisStart,
    ArchiveExtractorClient, ArchiveExtractorPluginProvider, ArchiveExtractorSelection,
    BackgroundIndexerSearchStrategyState, BlocklistRepository,
    BuiltinDownloadClientConnectionTester, CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY,
    DISC_DOWNLOAD_KEPT_PAYLOAD_KEY, DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY, DatastoreInfo,
    DelayProfileRepository, DiscDbItemKind, DiscDbLookup, DiscDbMediaKind, DiscDbOutage,
    DiscDbRecord, DiscDbTitle, DiscoveryAffinityTitle, DiscoveryContextTitle,
    DiscoveryHomeProjection, DomainEventRepository, DownloadClient, DownloadClientConfigRepository,
    DownloadClientFeedbackScope, DownloadClientListing, DownloadClientPluginProvider,
    DownloadClientSnapshotOutcome, DownloadClientStatusRepository, DownloadImportSources,
    DownloadQueueCommandRepository, DownloadRegistryRepository, DownloadSubmissionRepository,
    EmbyApiKeyExchange, EmbyApiKeyExchangeCleanup, EmbyAvatar, EmbyConnectAddressStatus,
    EmbyConnectIdentityVerification, EmbyConnectServer, EmbyConnectUserType, EmbyServerIdentity,
    EmbyServerUser, ExternalIdentityVerifier, ExternalImportMonitorSnapshotRepository,
    ExternalImportSetupInstanceApiKeyDraft, ExternalImportSetupSecretDraft,
    ExternalImportSetupSecretDraftInput, ExternalImportSetupSecretDraftRepository,
    ExternalImportSetupSecretDraftSaveResult, ExternalImportSetupSecretDraftStatus,
    ExternalImportSetupSecretInstanceKind, ExternalImportSetupSecretOverrideDraft,
    ExternalPluginWasm, FileImporter, HousekeepingMediaFileRootRow, HousekeepingRepository,
    IMPORT_RETRY_TRACKED_STATE_REASON, IdentityTrackedStateTarget, ImageProxyCacheControl,
    ImageProxyCacheEntryRecord, ImageProxyCacheUsage, ImageProxyFallbackClass, ImageProxyKind,
    ImageProxyOwnerType, ImageProxyRegistration, ImageProxyRepository, ImageProxySourceRecord,
    ImportArtifactRepository, ImportFileExecutionContext, ImportFilePermissions,
    ImportFileTransferProgress, ImportFileTransferProgressSender, ImportRepository,
    ImportRetryClaim, ImportRetryClaimOutcome, ImportRetryFinishOutcome, ImportSourceAfterImport,
    ImportStatusUpdate, ImportedMediaFileSource, IndexerAccountingContext, IndexerArtifactResolver,
    IndexerCapsSnapshotRefresher, IndexerClient, IndexerConfigRepository, IndexerDispatchGate,
    IndexerGrabClient, IndexerGrabSelection, IndexerLoginChallenge, IndexerManagementClient,
    IndexerPluginProvider, IndexerSearchCandidateWrite, IndexerSearchLearningBatch,
    IndexerSearchLearningContext, IndexerSearchLearningKey, IndexerSearchLearningRecord,
    IndexerSearchLearningRepository, IndexerSearchListing, IndexerSearchListingClaim,
    IndexerSearchListingReader, IndexerSearchListingScope, IndexerSearchListingStrategy,
    IndexerSearchRunWrite, IndexerStatsTracker, IndexerSystemBackoff, InstalledPluginResources,
    JellyfinServerUser, JobRunRepository, LIBRARY_HOLDS_PAYLOAD_KEY, LibraryProbeRepository,
    LibraryRepository, LibraryScanUnmatchedItemRepository, LifecycleActionJobReceiptClaim,
    LifecycleActionJobReceiptTransition, LifecycleActionRunRepository,
    LifecycleActionStepCandidateKey, LifecycleActionStepClaim, LifecycleActionStepRepository,
    LifecycleCandidateMatch, LifecycleCandidateQuery, LifecycleCandidateRepository,
    LifecycleClaimRepository, LifecycleDueCursor, LifecycleEvaluationRepository,
    LifecycleEvaluationRunRepository, LifecycleExclusionRepository, LifecyclePosterDeletionDateRow,
    LifecycleRuleScheduleAnchor, LifecycleRuleSetRepository, LifecycleSearchJobRunCreation,
    LifecycleSequenceCompletionRepository, LifecycleStepAct, LocationOperationProgress,
    LocationOperationRepository, LocationOwnershipClaim, LocationOwnershipOutcome,
    LogicalBackupExporter, MEDIA_REQUEST_TITLE_IDENTITY_MAX_IDS, MediaAnalyzer,
    MediaFileHashCandidate, MediaFileRepository, MediaRequestFingerprintSummary, MediaRequestOrder,
    MediaRequestQuery, MediaRequestRepository, MediaRequestRequesterSummary,
    MediaServerConnectionRepository, MediaServerUser, MediaServerUserGroup,
    MediaServerUserGroupStatus, NOTIFICATION_REQUEST_SCHEMA_VERSION, NewMediaRequest,
    NormalizedIndexerSearchCandidate, NotificationActorPayload, NotificationAppPayload,
    NotificationApplicationUpdatePayload, NotificationChannelRepository, NotificationClient,
    NotificationDownloadPayload, NotificationEpisodePayload, NotificationExternalIdsPayload,
    NotificationFilePayload, NotificationHealthPayload, NotificationImportPayload,
    NotificationManualInteractionPayload, NotificationMediaFilePayload,
    NotificationMediaUpdatePayload, NotificationMediaUpdateTypePayload, NotificationPayload,
    NotificationPluginProvider, NotificationReleasePayload, NotificationSeverityPayload,
    NotificationSubscriptionRepository, NotificationTitleMovePayload, NotificationTitlePayload,
    OAuthRepository, PendingReleaseRepository, PlexServerDiscovery, PlexServerUser,
    PluginDescriptorLoader, PluginDynamicConfigFields, PluginHttpTrustConfigRuntime,
    PluginInstallationRepository, PostProcessingScriptRepository, PrefetchedCompletedDownloads,
    ProxyConfigRepository, QualityProfileRepository, ReleaseAttemptRepository,
    RequestRuleDecisionRepository, RequestRuleSetRepository, ReusableIndexerSearchCandidate,
    ReusableIndexerSearchCandidatePage, ReusableIndexerSearchStrategy, RuleSetRepository,
    RuntimePluginLoad, SEARCH_STRATEGY_CONTAINED, SEARCH_STRATEGY_CONVERGED, SEARCH_STRATEGY_OPEN,
    STALLED_IMPORT_PASSES_TRACKED_STATE_REASON, ScopeCoverageRow, ScopeIndexerCoverageRepository,
    SeedingProfileRepository, SettingsRepository, ShowRepository, SrrdbFilenameLookup, SrrdbOutage,
    StagedMediaRequestMetadata, StagedNzbStore, SubtitleDownloadRepository, SubtitlePluginProvider,
    SubtitleProviderClient, SubtitleProviderConfigRepository, SubtitleWantedRepository,
    SystemInfoProvider, TitleCatalogMatch, TitleHistoryTitleScope, TitleImageBlobPrune,
    TitleImageProcessor, TitleImageRepository, TitleListProjection, TitleNameBucketQuery,
    TitleNameCandidate, TitleRepository, TitleRowProjection, TitleSqlPredicate, TotpRepository,
    UserExternalAccountRepository, UserRepository, VerifiedExternalIdentity, WebauthnRepository,
    WorkflowOperationInfo, WorkflowOperationRepository, client_job_keeps_disc, disc_download_held,
    own_disc_download_held,
};
pub use ports::{
    AudienceFavorite, AudienceFavoriteAccount, AudienceFavoriteAccountRead, AudienceFavoriteRead,
    AudiencePlay, AudienceRead, MediaServerSignalReader, MediaServerSignalRepository,
    MediaServerSignalSource, ProviderAccountFavorites, ProviderAudiencePlay, ProviderItemPlay,
    ProviderItemRecheck, ProviderPlayedItem, SignalReadFailure, SignalRosterEntry,
    SignalRosterLink, ViewerTitleHistory,
};
pub use ports::{
    ConnectionPlaybackActivity, MediaServerPlaybackProbe, PlaybackActivitySnapshot,
    PlaybackProbeStatus, PlayingMedia, lookup_keys_claimed_by_others, name_candidates_in_bucket,
    sort_library_scopes, title_lookup_forms, titles_matching_external_id,
    titles_matching_lookup_key_shapes, titles_matching_lookup_keys,
};
pub use quality::release_parser::{
    AudioCodec, ExternalIdSource, ParsedEpisodeMetadata, ParsedEpisodeReleaseType,
    ParsedReleaseMetadata, ParsedSpecialKind, ParsedStereoscopy, ReleaseParseAnalysis,
    ReleaseParseContext, ReleaseSource, StereoEncoding, StereoLayout, StereoPresentation,
    StereoSampling, StreamingService, TargetedReleaseParseAnalysis, VideoCodec,
    analyze_release_against_targets, analyze_release_for_target, apply_season_names,
    best_parse_for_target, build_candidate_bank_contexts, build_release_parse_context,
    build_release_parse_context_for_title, parse_release_metadata,
    parse_release_metadata_for_target,
};
pub use quality::scoring_weights::{ScoringOverrides, ScoringPersona};
pub use quality_profile::{
    BLOCK_SCORE, BUILTIN_DEFAULT_QUALITY_PROFILE_ID, DEFAULT_MIN_MISSING_EPISODES_FOR_PACK,
    DEFAULT_MIN_MISSING_PERCENT_FOR_SERIES_PACK, DEFAULT_MIN_UPGRADE_SCORE_DELTA,
    QUALITY_PROFILE_CATALOG_KEY, QUALITY_PROFILE_ID_KEY, QUALITY_PROFILE_INHERIT_VALUE,
    QualityProfile, QualityProfileCriteria, QualityProfileDecision, QualityProfileDecodeError,
    REQUEST_QUALITY_PROFILE_IDS_KEY, ScoringConfig, ScoringEntry, ScoringEntryKind, ScoringSource,
    builtin_4k_profile, builtin_8k_profile, builtin_1080p_profile, builtin_anime_profile,
    builtin_default_quality_profile, parse_profile_catalog_from_json, parse_published_at,
};
pub use rate_limit_signal::{RateLimitSignal, RateLimitSignalSource, destination_cooldown_until};
pub use services::{
    AppServices, AppServicesBuilder, AppUseCase, ExternalImportArrSourceKind,
    ExternalImportArrSourceSeriesEntry, ExternalImportArrSourceWarmupResult,
    ExternalImportMonitorWarmupBeginResult, ExternalImportMonitorWarmupPhase,
    ExternalImportMonitorWarmupPhaseProgress, ExternalImportMonitorWarmupProgressSnapshot,
    ExternalImportMonitorWarmupStatus, ExternalImportProwlarrWarmupResult, ProviderCatalogFamily,
};
pub use settings::adult::{AdultContentRefusal, AdultOptIn};
pub use settings::keys::{
    ADULT_CONTENT_ALLOWED_KEY, AFTER_FILE_DELETE_KEY, ANIME_FILLER_POLICY_KEY,
    ANIME_INTER_SEASON_MOVIES_KEY, ANIME_MONITOR_FILLER_MOVIES_KEY, ANIME_MONITOR_SPECIALS_KEY,
    ANIME_PATH_KEY, ANIME_RECAP_POLICY_KEY, ANIME_ROOT_FOLDERS_KEY, API_EXPLORER_ENABLED_KEY,
    API_KEYS_RESTRICT_TO_SYSTEM_SETTINGS_USERS_KEY, AUDIO_PERSONA_MIGRATION_SENTINEL_KEY,
    AUTO_BACKUP_DAILY_TIME_LOCAL_KEY, AUTO_BACKUP_DISABLED_MISSING_KEY_NOTICE_KEY,
    AUTO_BACKUP_ENABLED_KEY, AUTO_BACKUP_KEY_KEY, AUTO_BACKUP_POST_UPGRADE_PENDING_VERSION_KEY,
    BACKUP_PATH_KEY, CHOWN_GROUP_KEY, DEFAULT_ANIME_LIBRARY_PATH,
    DEFAULT_AUTO_BACKUP_DAILY_TIME_LOCAL, DEFAULT_FILLER_POLICY, DEFAULT_FOLDER_TEMPLATE_ANIME,
    DEFAULT_FOLDER_TEMPLATE_MOVIE, DEFAULT_FOLDER_TEMPLATE_SERIES, DEFAULT_IMAGE_CACHE_MAX_SIZE_MB,
    DEFAULT_MONITOR_TYPE_KEY, DEFAULT_MOVIE_LIBRARY_PATH, DEFAULT_RECAP_POLICY,
    DEFAULT_RENAME_COLLISION_POLICY, DEFAULT_RENAME_MISSING_METADATA_POLICY,
    DEFAULT_RENAME_TEMPLATE_ANIME, DEFAULT_RENAME_TEMPLATE_MOVIE, DEFAULT_RENAME_TEMPLATE_SERIES,
    DEFAULT_SEASON_FOLDER_TEMPLATE, DEFAULT_SEEDING_PROFILE_SETTING_KEY,
    DEFAULT_SERIES_LIBRARY_PATH, DEFAULT_SPECIALS_FOLDER_TEMPLATE, DEFAULT_TITLE_TAGS_KEY,
    DISABLED_FACETS_KEY, DISCOVERY_PERSONALIZED_ENABLED_KEY, DISCOVERY_REGION_KEY,
    DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY, DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
    EXPERIMENTAL_FEATURES_ENABLED_KEY, FILE_CHMOD_KEY, FOLDER_CHMOD_KEY, FOLDER_TEMPLATE_KEY,
    FORM_LOGIN_ENABLED_KEY, FULL_HASH_BACKFILL_CURSOR_KEY, HIDDEN_SUBSYSTEMS_DEFAULT_JSON,
    HIDDEN_SUBSYSTEMS_KEY, HISTORY_KEEP_FOREVER_KEY, HISTORY_RETENTION_DAYS_KEY,
    IMAGE_CACHE_MAX_BYTES_ENV, IMAGE_CACHE_MAX_SIZE_MB_KEY, IMPORT_MODE_KEY,
    INDEXER_ROUTING_SETTINGS_KEY, LEGACY_NZBGET_CATEGORY_SETTING_KEY,
    LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY, LIFECYCLE_GATE_DESTRUCTIVE_EFFECTS_KEY,
    LIFECYCLE_GATE_EVALUATION_KEY, LIFECYCLE_GATE_RESULT_DISPLAY_KEY,
    LIFECYCLE_GATE_REVERSIBLE_EFFECTS_KEY, LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY, MCP_ENABLED_ENV,
    MCP_ENABLED_KEY, METADATA_LANGUAGE_KEY, MFA_REQUIRE_CONFIG_STEP_UP_KEY,
    MFA_REQUIRE_PASSWORD_LOGIN_KEY, MINIMUM_SEEDERS_FLOOR_DEFAULT,
    MINIMUM_SEEDERS_FLOOR_DEFAULT_JSON, MINIMUM_SEEDERS_FLOOR_SETTING_KEY,
    MOVIE_AVAILABILITY_DELAY_DAYS_KEY, MOVIE_DEFAULT_AVAILABILITY_KEY, MOVIE_RELEASE_MARKET_KEY,
    MOVIES_PATH_KEY, MOVIES_ROOT_FOLDERS_KEY, NFO_WRITE_ON_IMPORT_ANIME_KEY,
    NFO_WRITE_ON_IMPORT_MOVIE_KEY, NFO_WRITE_ON_IMPORT_SERIES_KEY,
    NZBGET_OLDER_PRIORITY_SETTING_KEY, NZBGET_RECENT_PRIORITY_SETTING_KEY,
    OPTIONAL_AUDIO_LANGUAGES_KEEP_SEARCHING_KEY, OPTIONAL_AUDIO_LANGUAGES_KEY,
    PASSWORD_MIN_LENGTH_KEY, PASSWORD_MIN_LENGTH_MIN, PLEXMATCH_WRITE_ON_IMPORT_ANIME_KEY,
    PLEXMATCH_WRITE_ON_IMPORT_SERIES_KEY, PLUGIN_AUTO_UPDATE_ENABLED_KEY,
    PLUGIN_HTTP_CA_BUNDLE_PEM_KEY, POST_PROCESSING_SCRIPT_ANIME_KEY,
    POST_PROCESSING_SCRIPT_MOVIE_KEY, POST_PROCESSING_SCRIPT_SERIES_KEY,
    POST_PROCESSING_TIMEOUT_KEY, PREFERRED_AUDIO_LANGUAGES_KEY, RECYCLE_BIN_ENABLED_KEY,
    RECYCLE_BIN_FREE_SPACE_CLEARING_KEY, RECYCLE_BIN_PATH_KEY, RECYCLE_BIN_RETENTION_DAYS_KEY,
    RENAME_COLLISION_POLICY_ANIME_GLOBAL_KEY, RENAME_COLLISION_POLICY_GLOBAL_KEY,
    RENAME_COLLISION_POLICY_KEY, RENAME_COLLISION_POLICY_MOVIE_GLOBAL_KEY,
    RENAME_COLLISION_POLICY_SERIES_GLOBAL_KEY, RENAME_ENABLED_KEY,
    RENAME_MISSING_METADATA_POLICY_ANIME_GLOBAL_KEY, RENAME_MISSING_METADATA_POLICY_GLOBAL_KEY,
    RENAME_MISSING_METADATA_POLICY_KEY, RENAME_MISSING_METADATA_POLICY_MOVIE_GLOBAL_KEY,
    RENAME_MISSING_METADATA_POLICY_SERIES_GLOBAL_KEY, RENAME_TEMPLATE_ANIME_GLOBAL_KEY,
    RENAME_TEMPLATE_KEY, RENAME_TEMPLATE_MOVIE_GLOBAL_KEY, RENAME_TEMPLATE_SERIES_GLOBAL_KEY,
    REQUIRED_AUDIO_LANGUAGES_KEY, SCORING_PERSONA_KEY, SCRIPT_INTERPRETER_BATCH_KEY,
    SCRIPT_INTERPRETER_GO_KEY, SCRIPT_INTERPRETER_POWERSHELL_KEY, SCRIPT_INTERPRETER_PYTHON_KEY,
    SEARCH_LANGUAGES_KEY, SEASON_FOLDER_TEMPLATE_KEY, SERIES_MONITOR_SPECIALS_KEY, SERIES_PATH_KEY,
    SERIES_ROOT_FOLDERS_KEY, SESSION_DURATION_DAYS_KEY, SET_PERMISSIONS_LINUX_KEY,
    SETTINGS_SCOPE_MEDIA, SETTINGS_SCOPE_SYSTEM, SETTINGS_SOURCE_TYPED_GRAPHQL, SETUP_COMPLETE_KEY,
    SKIP_LOGIN_FOR_LOCAL_IPS_KEY, SPECIALS_FOLDER_TEMPLATE_KEY,
    SRRDB_FILENAME_RECOVERY_ENABLED_KEY, THEDISCDB_LOOKUP_ENABLED_KEY,
    TITLE_METADATA_LANGUAGE_OVERRIDE_KEY, TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
    TITLE_REQUIRED_AUDIO_OVERRIDE_KEY, TLS_CERT_PATH_KEY, TLS_KEY_PATH_KEY,
    TOTP_REQUIRE_EMBY_LOGIN_KEY, TOTP_REQUIRE_JELLYFIN_LOGIN_KEY, USE_SEASON_FOLDERS_KEY,
    VERIFICATION_DEPTH_KEY,
};
pub use settings::refusal::SettingsReason;
pub use settings::runtime::{is_bootstrap_default_library_root_set, mcp_enabled_env_override};
pub use types::DeleteLibraryJobAccepted;
pub(crate) use types::JwtClaims;
pub use types::MetadataFieldUpdate;
pub use types::PasskeyEnrollmentCounts;
#[cfg(test)]
pub(crate) use types::ReleaseCandidateTokenClaims;
pub use types::{
    AcquisitionScopeCompleteTransition, AcquisitionScopeGrabTransition,
    AcquisitionScopePauseTransition, AcquisitionScopeState, AcquisitionScopeStatus,
    AddTitleAndQueueDownloadOutcome, AddTitleHydrationState, AddTitleOutcome, AdultSearchResults,
    ApiKeyAccess, ApiKeyProvisioningSource, ApiKeyRecord, AuthenticatedTokenClaims,
    BackupDownloadTicket, BackupInfo, BackupStatus, BackupTrigger, CalendarEntryKind,
    CalendarFilter, CalendarTextCondition, CancelLibraryScanResult,
    CollectionEpisodeProgressSummary, CollectionMediaSizeSummary, ContentCertification,
    ContentRating, CreateTitleOutcome, CutoffUnmetItem, CutoffUnmetPage, CutoffUnmetQualitySummary,
    DecisionCodeCount, DiskSpaceInfo, DownloadActivityFilter, DownloadDisplayState,
    DownloadGrabResult, DownloadHistoryFilter, DownloadHistoryPage, DownloadHistorySort,
    DownloadHistorySortKey, DownloadImportFilter, DownloadImportPage, DownloadQueueCommandRecord,
    DownloadQueuePage, DownloadRemovalOptions, DownloadSourceKind, EpisodeMediaAvailability,
    EpisodeMediaAvailabilityState, EpisodeMediaSizeSummary, EpisodeScopedMediaFile,
    EpisodeScopedMediaFileSummary, EpisodeStreamFacts, FactorEnrollment, FixTitleMatchResult,
    HealthCheckResult, HealthCheckStatus, HousekeepingReport, IgnorePendingImportResult,
    IgnorePendingImportsResult, IndexerQueryStats, JwtAuthConfig, JwtSessionScope,
    LibraryManagedBytes, LibraryRootDraft, LibraryRootManagedBytes, LibraryScanUnmatchedItem,
    LibraryScanUnmatchedSearchAttempt, LoginFailureTimingClass, LoginVerificationChallengeRecord,
    LoginVerificationMethod, LoginVerificationRequirement, LoginVerificationSatisfied,
    ManualImportSelection, ManualImportSelectionCandidate, MdblistSummary, MediaFileAssociations,
    MediaFileCutoffSummary, MediaFileScanStatus, MediaFileSubtitleFacts, MediaFileSummary,
    MediaRequestCounts, MissingEpisodeCandidate, MissingScopeCandidates,
    MissingSeriesMovieLinkCandidate, MissingTitleCandidate, MoveMediaFileProfileResult,
    MovieAvailabilityDecision, MovieAvailabilityProjection, MovieAvailabilityStatus,
    OAuthAuthorizationCodeRecord, OAuthAuthorizationSource, OAuthClientRegistrationRecord,
    OAuthConnectedAppRecord, OAuthRefreshGrantRecord, OAuthRefreshRotation,
    OAuthRefreshRotationOutcome, OAuthRefreshTokenRecord, PasskeySummary,
    PendingImportBindingFilePreview, PendingImportBindingPreview, PendingImportConnection,
    PendingImportCounts, PendingImportItem, PendingImportReasonClass, PendingImportSearchAttempt,
    PendingImportStatus, PendingImportTitleSearchItem, PendingRelease, PendingReleaseObservation,
    PendingReleaseRole, PendingReleaseStatus, PendingReleaseStatusCount, PendingTitleHydration,
    PrimaryCollectionSummary, ReassignEpisodeFileResult, RecycleBinBatchJobAccepted,
    RecycleBinFreeSpaceClearing, RecycleBinFreeSpaceUnit, RecycleBinSettings,
    RecycleRestoreConflictPolicy, RecycleRestorePreview, RecycleRestorePreviewItem, RecycledItem,
    RecycledItemHistory, ReleaseDecision, ReleaseDownloadAttemptOutcome,
    ReleaseDownloadFailureRecord, ReleaseDownloadFailureSignature, ResolvePendingImportResult,
    RuntimePathStyle, SavedFilter, SavedFilterDraft, SavedFilterScope, SavedFilterUpdate,
    ScopedExternalId, SortDirection, SystemHealth, TITLE_ARTWORK_LIMIT_PER_KIND,
    TITLE_CATALOG_VALUE_OPTION_LIMIT, TITLE_IMAGE_VARIANTS, TitleAcquisitionDiagnostics,
    TitleArtworkCatalog, TitleArtworkListing, TitleArtworkRecord, TitleArtworkResolution,
    TitleAward, TitleCatalogAggregates, TitleCatalogConditions, TitleCatalogContentStatus,
    TitleCatalogDateCondition, TitleCatalogDateKind, TitleCatalogDateRange, TitleCatalogFilter,
    TitleCatalogFilterCounts, TitleCatalogFilterOptions, TitleCatalogMonitoredShare,
    TitleCatalogNumberComparison, TitleCatalogNumberCondition, TitleCatalogNumberField,
    TitleCatalogPresence, TitleCatalogProfileNames, TitleCatalogRatingCondition,
    TitleCatalogResult, TitleCatalogSort, TitleCatalogSortKey, TitleCatalogTagFilterOption,
    TitleCatalogTextCondition, TitleCatalogTextField, TitleCatalogTextOperator,
    TitleCatalogValueCondition, TitleCatalogValueField, TitleCredit, TitleEpisodeProgressSummary,
    TitleExternalRating, TitleImageBlob, TitleImageKind, TitleImageSourceResult,
    TitleImageSyncTask, TitleImageUpsert, TitleImageVariantRecord, TitleImageVariantSpec,
    TitleMediaFile, TitleMediaSizeSummary, TitleMetadataUpdate, TitleMovieMediaSummary,
    TitleQualitySummary, TitleRatingSummary, TitleReleaseBlocklistEntry, TitleReleaseDateWindow,
    TitleRequesters, TitleTagDefinitionSummary, TitleTagDefinitionUpdate, TitleTagMembershipCounts,
    TitleTagRewriteCounts, TitleTrailer, TitleTrailerKind, TitleTrailerSite, TitleWatchAccess,
    TitleWatchProvider, TotpCredentialRecord, TotpEnrollmentChallengeRecord,
    TotpEnrollmentComplete, TotpEnrollmentStart, TotpFailedAttemptRecord, TotpRecoveryCodeRecord,
    TotpStatus, UiCatalogSort, UiCatalogViewMode, UiCatalogViewSetting, UiCatalogViewUpdate,
    UiDashboardBreakpoint, UiDashboardLayout, UiDashboardLayoutItem, UiDateTimeFormat,
    UiDefaultLandingView, UiDensity, UiDeviceClass, UiPalette, UiSettings, UiSettingsFacet,
    UiSettingsUpdate, UiSidebarMode, UiStyle, UiTableColumnSetting, UiTableViewMode, UiTheme,
    UiTourOutcome, UiTourProgress, UpdateRecycleBinSettings, UpdateVerificationSettings,
    UpdatedLibrary, UserAccountTimestamps, UserAuthFactorStatus, UserLoginSnapshot,
    VerificationSettings, VerifiedLocalCredentials, WantedKind, WantedStatusCount,
    WebauthnChallengePurpose, WebauthnChallengeRecord, WebauthnChallengeStart,
    WebauthnChallengeType, WebauthnCredentialRecord, title_artwork_id, title_image_variant_specs,
};
pub use types::{
    CapturedIndexerHttpHeader, CapturedIndexerHttpResponse, INDEXER_PAGE_CURSOR_MAX_BYTES,
    IndexerErrorClassification, IndexerErrorDetail, IndexerErrorOperation, IndexerErrorPage,
    IndexerErrorSummary, IndexerFirstPageGate, IndexerFirstPageVerdict, IndexerQueryOutcome,
    IndexerResponseAttributes, IndexerRssCatchUp, IndexerSearchCompletion,
    IndexerSearchIncompleteReason, IndexerSearchOutcome, IndexerSearchPage,
    IndexerSearchPageMetadata, IndexerSearchPageReservation, IndexerSearchPageSink,
    IndexerSearchPlanCapability, IndexerSearchPlanRequest, IndexerSearchPlanSummary,
    IndexerSearchResponse, IndexerSearchResult, IndexerSearchStrategyEvent,
    IndexerSearchStrategyEventSink, IndexerSearchStrategyRequest, NewIndexerError,
    RawTextSearchPage, RawTextSearchRequest, ReleaseCandidateProvenance, ReleaseSearchSubjectKind,
    ReleaseStrategyKind, extract_magnet_info_hash, indexer_search_identity, is_valid_magnet_uri,
    search_relevant_indexer_caps, search_relevant_managed_indexer_metadata,
};
pub use types::{
    EXTERNAL_IMPORT_MONITOR_APPLY_SESSION_ID, EXTERNAL_IMPORT_MONITOR_APPLY_SESSION_PREFIX,
    ExternalIdHint, ExternalIdLookup, ExternalIdProvider, ExternalImportMonitorEpisodeEntry,
    ExternalImportMonitorMovieEntry, ExternalImportMonitorSeasonEntry,
    ExternalImportMonitorSeriesEntry, ExternalImportMonitorSnapshotChunk,
    ExternalImportMonitorSnapshotEntryKind, LibraryScanHint, LibraryScanHintFacet,
    LibraryScanHintSet, LibraryScanHintSource, derive_primary_quality_label,
    external_import_monitor_apply_session_id_for_library,
    is_external_import_monitor_apply_session_id, library_scan_file_full_path_key,
    library_scan_file_leaf_key, library_scan_folder_full_path_key, library_scan_folder_leaf_key,
};
pub use types::{
    SmgScryerUpdateNotice, SmgVersionCompatibilityNotice, SmgVersionCompatibilityStatus,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AutoEligibilityReason {
    pub code: String,
    pub summary: String,
    pub count: usize,
    /// Rule codes that vetoed the release when `code` is `quality_blocked`
    /// (for example `managed_required_audio_missing`). Empty for every other
    /// decision code, so the generic summary is the whole story there.
    pub block_codes: Vec<String>,
}

/// One value a refusal hands its client, published as the GraphQL extension
/// named `key`. The key is API once released, like the reason it travels with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalFact {
    pub key: &'static str,
    pub value: RefusalFactValue,
}

/// The shape of one refusal fact: a single value, or a list of them when the
/// refusal names several records (every root an edit would drop, say).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalFactValue {
    Text(String),
    List(Vec<String>),
}

impl RefusalFact {
    pub fn new(key: &'static str, value: impl Into<String>) -> Self {
        Self {
            key,
            value: RefusalFactValue::Text(value.into()),
        }
    }

    /// A fact naming several values, published as a GraphQL list.
    pub fn list(key: &'static str, values: Vec<String>) -> Self {
        Self {
            key,
            value: RefusalFactValue::List(values),
        }
    }
}

pub use scryer_rules::reads_configured_tags;
pub use scryer_rules::request::CERTIFICATION_LADDER;
/// Rule source facts retained by both validation and save refusals.
pub use scryer_rules::validation::ValidationDiagnostic as RuleValidationDiagnostic;
pub use scryer_rules::{ReleaseProtocol, TorrentTracker, TrackerTorrent};

/// Driver-independent classification retained at the repository boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepositoryErrorKind {
    UniqueViolation,
    TitleExternalIdConflict,
    ForeignKeyViolation,
    NotNullViolation,
    CheckViolation,
    Busy,
    StartupWindowExhausted,
    MissingTable,
    Other,
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum AppError {
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    /// An authorization failure with a stable public condition.
    #[error("unauthorized: {message}")]
    UnauthorizedReason {
        message: String,
        reason: &'static str,
    },

    #[error("validation: {0}")]
    Validation(String),

    /// A validation failure whose condition has a stable name. A validation
    /// error in every other respect (same wording, same `VALIDATION_ERROR`
    /// code, same status), but `reason` travels beside the sentence as
    /// `extensions.reason`, so a client can explain the failure in its own
    /// language instead of reading prose.
    ///
    /// One variant serves every feature. A feature adopts it by naming its
    /// reasons in SCREAMING_SNAKE (lists keep theirs in
    /// `lists::refusal::ListReason`), not by adding a variant. A reason names
    /// the condition, never the wording, and is part of the API once released.
    ///
    /// `facts` are values a client needs to act on the refusal (the id of the
    /// record in the way, say). Each travels as its own extension beside
    /// `reason`, never inside the sentence. Most refusals carry none.
    #[error("validation: {message}")]
    ValidationRefused {
        message: String,
        reason: &'static str,
        facts: Vec<RefusalFact>,
        diagnostics: Vec<RuleValidationDiagnostic>,
    },

    /// A named refusal carrying the candidate count needed to confirm again.
    #[error("validation: {message}")]
    ValidationRefusedWithCount {
        message: String,
        reason: &'static str,
        current_count: i64,
    },

    /// A title mutation is deferred until its location operation releases ownership.
    #[error("{0}")]
    LocationOperationBusy(String),

    /// A previewed location plan was refused at confirmation time. A validation
    /// error in every other respect, but the refusal carries the reason as a
    /// code so the client can re-preview or unblock without reading prose
    /// (FR-016, FR-081).
    #[error("validation: {message}")]
    LocationPlanRefused {
        message: String,
        code: crate::location::preview::PlanConfirmationError,
    },

    /// A root-scoped workflow (US4 change root, US5 consolidate root) refused
    /// its request before any plan was built: the destination is not admissible,
    /// the source root cannot be read, the two paths overlap, or the request
    /// belongs to the *other* half of FR-020's one control.
    ///
    /// The code is application vocabulary (`root_change::refusal_codes`,
    /// `consolidation::refusal_codes`) and travels typed rather than as a
    /// bracketed suffix on a sentence, so the API promotes it to
    /// `extensions.refusalCode` without parsing prose and the web client can
    /// cross-route FR-020's two halves on it.
    #[error("validation: {message}")]
    LocationRootRefused { message: String, code: &'static str },

    /// A public URL change was refused. The code comes from
    /// `public_url::PublicUrlErrorCode` so clients can explain it in their language.
    #[error("validation: {message}")]
    PublicUrlRejected {
        message: String,
        code: crate::public_url::PublicUrlErrorCode,
    },

    /// A direct `rootFolderId` write on a title that already has tracked files.
    /// Retired by FR-077: relocating a title with content on disk is the move
    /// workflow's job, so the refusal carries its own code and the title it
    /// refused for, and a client routes to the preview without parsing prose
    /// (FR-077, SC-009).
    #[error("validation: {message}")]
    DirectRootWriteRetired { message: String, title_id: String },

    #[error("no auto-eligible release found")]
    NoAutoEligibleRelease {
        candidate_count: usize,
        reasons: Vec<AutoEligibilityReason>,
    },

    #[error("plugin install already in progress for '{0}'")]
    PluginInstallInProgress(String),

    #[error("not found: {0}")]
    NotFound(String),

    /// A missing resource with a stable public condition.
    #[error("not found: {message}")]
    NotFoundReason {
        message: String,
        reason: &'static str,
    },

    #[error("{0}")]
    DownloadFeedbackTimeout(String),

    #[error("{0}")]
    DownloadSubmitAmbiguous(String),

    /// An ambiguous client mutation annotated by the router with the selected
    /// configured client. The display text intentionally remains identical to
    /// the underlying client error.
    #[error("{message}")]
    DownloadSubmitAmbiguousWithClient {
        message: String,
        client_id: Option<String>,
        client_type: String,
    },

    #[error("{0}")]
    DownloadSubmitRejected(String),

    #[error("{0}")]
    DownloadSubmitUnavailable(String),

    /// The indexer accepted the search result but no longer serves its download
    /// artifact. This is neither retryable client unavailability nor a release
    /// failure worth blocklisting.
    #[error("{0}")]
    DownloadSourceGone(String),

    /// Every eligible download client in the routing order was tried and none
    /// enqueued the release. A retryable submission failure like
    /// `DownloadSubmitUnavailable`, kept distinct for diagnostics; the payload
    /// is display-only context (the final client error when one was captured)
    /// and no consumer may inspect it to make an operational decision.
    #[error("{0}")]
    DownloadSubmitFailoverExhausted(String),

    #[error("{message}")]
    ArchiveExtractionPluginRequired {
        message: String,
        source_path: Option<String>,
    },

    #[error("{message}")]
    ArchiveExtractionTimedOut { message: String },

    /// A decoder explicitly requested or rejected an archive password.
    #[error("{message}")]
    ArchivePasswordRequired { message: String },

    /// The archive data or extraction policy requires operator intervention.
    #[error("{message}")]
    ArchiveExtractionFailed { message: String },

    #[error("{message}")]
    TemporaryUnavailable {
        message: String,
        reason: Option<&'static str>,
        retry_after: Option<std::time::Duration>,
        rate_limit_cooldown: RateLimitCooldownAction,
    },

    /// A quota document observed by the host, independent of a plugin's
    /// redacted public error. No provider reset time is inferred from the code.
    #[error("Newznab error {code}: {message}")]
    NewznabQuotaExceeded { code: u16, message: String },

    #[error("{0}")]
    MfaStepUpRequired(String),

    #[error("{0}")]
    ReauthenticationRequired(String),

    #[error("{0}")]
    TotpEnrollmentRequired(String),

    #[error("{0}")]
    MfaEnrollmentRequired(String),

    #[error("{0}")]
    PasswordChangeRequired(String),

    #[error("{0}")]
    TotpInvalidCode(String),

    #[error("{0}")]
    TotpRecoveryCodeUsed(String),

    #[error("canceled: {0}")]
    Canceled(String),

    #[error("manual reconciliation required: {0}")]
    ManualReconciliationRequired(String),

    /// [`AppError::ManualReconciliationRequired`] with a stable condition.
    /// The same failure to every workflow that parks or reports it; `reason`
    /// travels beside the sentence. Match both through
    /// [`AppError::manual_reconciliation_message`].
    #[error("manual reconciliation required: {message}")]
    ManualReconciliationRefused {
        message: String,
        reason: &'static str,
        /// Values the client needs, each its own extension beside `reason`.
        facts: Vec<RefusalFact>,
    },

    #[error("import evidence unavailable: {0}")]
    ImportEvidenceUnavailable(String),

    #[error("failed to inspect import source {path}: {message}")]
    ImportSourceInspection {
        path: String,
        message: String,
        /// Why it could not be read, when the disk service named a cause.
        fault: Option<scryer_domain::ImportSourceFault>,
    },

    #[error("unsupported import source type: {path}")]
    UnsupportedImportSource { path: String },

    #[error("import source changed while being inspected {path}: {message}")]
    ImportSourceChanged {
        path: String,
        message: String,
        /// Why it could not be read again, when that is how it changed.
        fault: Option<scryer_domain::ImportSourceFault>,
    },

    /// A discovery generation was built for a presentation (metadata language
    /// and revision) that changed before it could be committed. The commit is
    /// rolled back; the language change already scheduled a fresh run.
    #[error("discovery run {run_id} was superseded by a presentation change")]
    DiscoveryPresentationSuperseded { run_id: String },

    /// A plugin call failed. A repository failure to every workflow that
    /// retries, records, or reports it, but `message` is the host's own
    /// sentence and safe to show, and `failure` names why the call failed so a
    /// client can say it in its own language. See `plugin_failure`.
    #[error("{message}")]
    PluginFailed {
        message: String,
        failure: PluginFailure,
    },

    #[error("repository: {0}")]
    Repository(String),

    /// A repository failure with a driver-independent kind; its text stays internal.
    #[error("repository: {message}")]
    RepositoryFailure {
        message: String,
        kind: RepositoryErrorKind,
    },

    /// A repository fault with a stable workflow reason. The diagnostic remains
    /// internal; API adapters mask it just like `Repository` while exposing the reason.
    #[error("repository: {message}")]
    RepositoryFailed {
        message: String,
        reason: &'static str,
    },

    /// [`AppError::RepositoryFailed`] that also hands the client values it
    /// needs, each as its own extension beside `reason`, never only inside
    /// the masked sentence.
    #[error("repository: {message}")]
    RepositoryFailedWithFacts {
        message: String,
        reason: &'static str,
        facts: Vec<RefusalFact>,
    },
}

impl AppError {
    pub fn not_found_reason(
        reason: impl crate::reason_codes::IntoReasonCode,
        message: impl Into<String>,
    ) -> Self {
        let reason = reason.into_reason_code();
        Self::NotFoundReason {
            message: message.into(),
            reason,
        }
    }

    pub fn unauthorized_reason(
        reason: impl crate::reason_codes::IntoReasonCode,
        message: impl Into<String>,
    ) -> Self {
        let reason = reason.into_reason_code();
        Self::UnauthorizedReason {
            message: message.into(),
            reason,
        }
    }

    pub fn repository_failure(kind: RepositoryErrorKind, message: impl Into<String>) -> Self {
        Self::RepositoryFailure {
            message: message.into(),
            kind,
        }
    }

    pub fn repository_kind(&self) -> Option<RepositoryErrorKind> {
        match self {
            Self::RepositoryFailure { kind, .. } => Some(*kind),
            _ => None,
        }
    }

    pub fn validation_refused_with_count(
        reason: impl crate::reason_codes::IntoReasonCode,
        message: impl Into<String>,
        current_count: i64,
    ) -> Self {
        let reason = reason.into_reason_code();
        Self::ValidationRefusedWithCount {
            message: message.into(),
            reason,
            current_count,
        }
    }

    pub fn canceled(message: impl Into<String>) -> Self {
        Self::Canceled(message.into())
    }

    /// A validation failure that names its condition. See
    /// [`AppError::ValidationRefused`].
    pub fn validation_refused(
        reason: impl crate::reason_codes::IntoReasonCode,
        message: impl Into<String>,
    ) -> Self {
        let reason = reason.into_reason_code();
        Self::ValidationRefused {
            message: message.into(),
            reason,
            facts: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    /// A named validation failure that also hands the client the values it
    /// needs to act on it. See [`AppError::ValidationRefused`].
    pub fn validation_refused_with_facts(
        reason: impl crate::reason_codes::IntoReasonCode,
        message: impl Into<String>,
        facts: Vec<RefusalFact>,
    ) -> Self {
        let reason = reason.into_reason_code();
        Self::ValidationRefused {
            message: message.into(),
            reason,
            facts,
            diagnostics: Vec::new(),
        }
    }

    /// A source validation refusal retains diagnostics at the save boundary.
    pub fn validation_refused_with_diagnostics(
        reason: impl crate::reason_codes::IntoReasonCode,
        message: impl Into<String>,
        diagnostics: Vec<RuleValidationDiagnostic>,
    ) -> Self {
        let reason = reason.into_reason_code();
        Self::ValidationRefused {
            message: message.into(),
            reason,
            facts: Vec::new(),
            diagnostics,
        }
    }

    /// The facts a named failure carries beside its reason.
    pub fn refusal_facts(&self) -> &[RefusalFact] {
        match self {
            Self::ValidationRefused { facts, .. }
            | Self::ManualReconciliationRefused { facts, .. }
            | Self::RepositoryFailedWithFacts { facts, .. } => facts,
            _ => &[],
        }
    }

    /// The sentence of a failure that needs manual reconciliation, named or
    /// not; `None` for any other failure.
    pub fn manual_reconciliation_message(&self) -> Option<&str> {
        match self {
            Self::ManualReconciliationRequired(message)
            | Self::ManualReconciliationRefused { message, .. } => Some(message),
            _ => None,
        }
    }

    /// Whether the failure needs manual reconciliation, named or not.
    pub fn requires_manual_reconciliation(&self) -> bool {
        self.manual_reconciliation_message().is_some()
    }

    /// The stable reason a validation failure names, if it names one.
    pub fn validation_reason(&self) -> Option<&'static str> {
        match self {
            Self::ValidationRefused { reason, .. }
            | Self::ValidationRefusedWithCount { reason, .. } => Some(reason),
            _ => None,
        }
    }

    /// The stable condition named by a validation or repository failure.
    pub fn reason(&self) -> Option<&'static str> {
        match self {
            Self::RepositoryFailed { reason, .. }
            | Self::RepositoryFailedWithFacts { reason, .. }
            | Self::ManualReconciliationRefused { reason, .. }
            | Self::NotFoundReason { reason, .. }
            | Self::UnauthorizedReason { reason, .. } => Some(reason),
            Self::TemporaryUnavailable { reason, .. } => *reason,
            _ => self.validation_reason(),
        }
    }

    /// How long the refusing service asked callers to wait, when it said.
    pub fn retry_delay(&self) -> Option<std::time::Duration> {
        match self {
            Self::TemporaryUnavailable { retry_after, .. } => *retry_after,
            _ => None,
        }
    }

    /// The FR-077 refusal, worded once so every path that retires a direct root
    /// write says the same thing: the options update path and the reused-title
    /// branch of the creation path (SC-009).
    pub fn direct_root_write_retired(title_name: &str, title_id: &str) -> Self {
        Self::DirectRootWriteRetired {
            message: format!(
                "changing rootFolderId directly is retired for titles with tracked files: \
                 '{title_name}' already has files on disk, so preview the change with \
                 locationOperationPreview and run it with startLocationOperation"
            ),
            title_id: title_id.to_string(),
        }
    }

    pub fn download_submit_unavailable(message: impl Into<String>) -> Self {
        Self::DownloadSubmitUnavailable(message.into())
    }

    pub fn download_submit_failover_exhausted(message: impl Into<String>) -> Self {
        Self::DownloadSubmitFailoverExhausted(message.into())
    }

    pub fn with_ambiguous_download_submission_client(
        self,
        client_id: Option<String>,
        client_type: String,
    ) -> Self {
        match self {
            Self::DownloadSubmitAmbiguous(message) => Self::DownloadSubmitAmbiguousWithClient {
                message,
                client_id,
                client_type,
            },
            other => other,
        }
    }

    pub fn ambiguous_download_submission_client(&self) -> Option<(Option<&str>, &str)> {
        match self {
            Self::DownloadSubmitAmbiguousWithClient {
                client_id,
                client_type,
                ..
            } => Some((client_id.as_deref(), client_type.as_str())),
            _ => None,
        }
    }

    pub fn archive_extraction_plugin_required(source_path: Option<String>) -> Self {
        Self::ArchiveExtractionPluginRequired {
            message: "This import is blocked because the download contains archive files. Install, update, or enable the Archive Extraction plugin, then re-import.".to_string(),
            source_path,
        }
    }

    pub fn archive_extraction_timed_out(message: impl Into<String>) -> Self {
        Self::ArchiveExtractionTimedOut {
            message: message.into(),
        }
    }

    pub fn temporary_unavailable(
        message: impl Into<String>,
        retry_after: Option<std::time::Duration>,
    ) -> Self {
        Self::TemporaryUnavailable {
            message: message.into(),
            reason: None,
            retry_after,
            rate_limit_cooldown: RateLimitCooldownAction::None,
        }
    }

    pub fn rate_limited_temporary_unavailable(
        message: impl Into<String>,
        retry_after: Option<std::time::Duration>,
        rate_limit_cooldown: RateLimitCooldownAction,
    ) -> Self {
        Self::TemporaryUnavailable {
            message: message.into(),
            reason: None,
            retry_after,
            rate_limit_cooldown,
        }
    }

    /// Retryable failure with a stable condition beside its retry policy.
    pub fn temporary_unavailable_reason(
        reason: impl crate::reason_codes::IntoReasonCode,
        message: impl Into<String>,
        retry_after: Option<std::time::Duration>,
    ) -> Self {
        let reason = reason.into_reason_code();
        Self::TemporaryUnavailable {
            message: message.into(),
            reason: Some(reason),
            retry_after,
            rate_limit_cooldown: RateLimitCooldownAction::None,
        }
    }

    pub fn into_download_submit_unavailable(self) -> Self {
        match self {
            Self::DownloadSubmitUnavailable(_)
            | Self::DownloadSubmitFailoverExhausted(_)
            | Self::DownloadSubmitAmbiguous(_)
            | Self::DownloadSubmitAmbiguousWithClient { .. }
            | Self::DownloadSubmitRejected(_)
            | Self::DownloadSourceGone(_) => self,
            // A capped indexer says nothing about the download client, so the
            // refusal keeps its own code.
            _ if self.is_indexer_monthly_limit_refusal() => self,
            // Asking the same client again gives the same answer.
            _ if DownloadSubmitRefusal::of_validation(&self).is_some() => self,
            _ => Self::DownloadSubmitUnavailable(self.to_string()),
        }
    }

    pub fn is_download_submit_unavailable(&self) -> bool {
        matches!(self, Self::DownloadSubmitUnavailable(_))
    }

    pub fn is_download_source_gone(&self) -> bool {
        matches!(self, Self::DownloadSourceGone(_))
    }

    /// The typed retryable download-submission failures: the submitter was
    /// unavailable, an earlier download on the scope is awaiting lifecycle
    /// reconciliation, or every prioritized client was tried and failed. Text
    /// is never consulted — renaming, prefixing, or wrapping a message cannot
    /// change scheduling.
    pub fn is_retryable_download_submit_failure(&self) -> bool {
        matches!(
            self,
            Self::DownloadSubmitUnavailable(_) | Self::DownloadSubmitFailoverExhausted(_)
        )
    }

    /// A local monthly or daily indexer limit refused the request or grab, or
    /// its usage could not be checked. Nothing was sent to the indexer, so this is
    /// neither a verdict on a release nor a failure of the indexer or of a
    /// download client. Decided by reason code alone.
    pub fn is_indexer_monthly_limit_refusal(&self) -> bool {
        self.indexer_monthly_limit_refusal_reason().is_some()
    }

    /// The stable code of a local monthly or daily indexer limit refusal, when
    /// this error is one. See [`Self::is_indexer_monthly_limit_refusal`].
    pub fn indexer_monthly_limit_refusal_reason(&self) -> Option<IndexerUsageLimitReason> {
        use IndexerDailyQuotaReason as Daily;
        use IndexerMonthlyQuotaReason as Monthly;
        let reason = IndexerUsageLimitReason::of(self)?;
        match reason {
            IndexerUsageLimitReason::Monthly(
                Monthly::RequestLimitReached
                | Monthly::GrabLimitReached
                | Monthly::AccountingUnavailable,
            )
            | IndexerUsageLimitReason::Daily(
                Daily::RequestLimitReached | Daily::GrabLimitReached | Daily::AccountingUnavailable,
            ) => Some(reason),
            IndexerUsageLimitReason::Monthly(Monthly::ConfigurationInvalid)
            | IndexerUsageLimitReason::Daily(Daily::ConfigurationInvalid) => None,
        }
    }

    pub fn is_download_submit_ambiguous(&self) -> bool {
        matches!(
            self,
            Self::DownloadSubmitAmbiguous(_) | Self::DownloadSubmitAmbiguousWithClient { .. }
        )
    }

    pub fn is_canceled(&self) -> bool {
        matches!(self, Self::Canceled(_))
    }
}

#[cfg(all(test, unit_test_group = "1"))]
mod json_encoding_tests;
#[cfg(test)]
pub(crate) mod lib_tests;
#[cfg(test)]
pub(crate) mod test_wait;

pub use import::expiry::{
    EndedImport, ExpiredImport, ImportExpiryCutoffs, ImportExpiryReason, ended_import,
};
pub use library::profile_slots::{
    BulkQualityProfileSwitchOutcome, BulkQualityProfileSwitchSkip, LibraryProfileSlotInput,
    LibraryProfileSlotView, MAX_BULK_QUALITY_PROFILE_SWITCH_TITLES, TitleProfileSlotOverrideInput,
    TitleQualityProfileOrigin, TitleQualityProfileView, parse_quality_profile_key,
};
pub use ports::TitleCounts;
pub use ports::TitleEpisodeShape;
pub use ports::TitleRecyclePurge;
pub use ports::{LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY, UnsettledLibraryFile};
pub use ports::{PendingImportCursor, UntrackedPendingImports};
pub use ports::{
    ProfileSlotRetireScope, ProfileSlotRetirement, QualityProfileSlotCounts,
    QualityProfileSlotReference, QualityProfileSlotRepository, TitleProfileSlotRows,
};
pub use types::{DashboardImportEvidence, DashboardImportKind, DashboardRecentImport};
