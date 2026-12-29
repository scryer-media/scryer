//! What only the resolvers need: their helpers, and the names their bodies use.
//! Built with the `resolvers` feature; the export of the schema leaves it out.

mod config;
mod context;
mod library;
mod lifecycle_rules;
mod location;
mod notifications;
mod quality_profiles;
mod request_rules;
mod rules;
mod subtitle;
mod titles;

pub(crate) use config::*;
pub use context::*;
pub(crate) use library::*;
pub(crate) use lifecycle_rules::*;
pub(crate) use location::*;
pub(crate) use notifications::*;
pub(crate) use quality_profiles::*;
pub(crate) use request_rules::*;
pub(crate) use rules::*;
pub(crate) use subtitle::*;
pub(crate) use titles::*;

pub(crate) use crate::mappers::{
    folder_match_resolution_into_application, from_abandoned_location_operation,
    from_cancel_library_scan_result, from_canceled_location_operation,
    from_change_title_folder_result, from_delete_episode_files_job_accepted,
    from_discovery_dismissal_outcome, from_download_client_config_with_fields, from_episode,
    from_ignore_pending_import_result, from_indexer_config_sync_result,
    from_indexer_config_with_fields, from_library, from_library_scan_session,
    from_library_scan_summary, from_list_exclusion, from_list_provider_settings,
    from_list_subscription, from_media_rename_apply, from_member_list_policy,
    from_notification_channel_with_fields, from_notification_subscription,
    from_pending_import_conflict_preview, from_pending_import_conflict_task, from_proxy_config,
    from_proxy_test_result, from_reassign_episode_file_result, from_resolve_pending_import_result,
    from_resumed_location_operation, from_rss_sync_report, from_seeding_profile,
    from_series_movie_link, from_started_location_operation, from_subtitle_provider_config,
    from_title, from_title_media_file, list_exclusion_input_from_input,
    list_provider_setting_changes_from_input, location_execution_mode_into_application,
    pending_import_conflict_request, post_import_tracking_from_value,
    provider_config_values_to_json, public_list_input_from_input, public_list_patch_from_input,
    root_scope_destination, season_pack_seed_mode_from_value, seed_goal_met_action_from_value,
    to_linked_film_delete,
};
pub use crate::metrics_extension::{GraphqlMetricsExtension, describe_graphql_metrics};
pub(crate) use crate::query::from_interactive_release_search_snapshot;
pub(crate) use crate::utils::{
    ResolvedTitleOptionsInput, map_add_input, parse_download_source_kind,
    parse_submitted_title_tags,
};
pub(crate) use base64_simd::STANDARD as BASE64;
pub(crate) use scryer_application::application_upgrade::{
    ApplicationUpgradeJobRequest, InstallationKind,
};
pub(crate) use scryer_application::lifecycle_rules::{
    LifecyclePreviewRequest, LifecycleRuleDraft, LifecycleSourceDraft,
};
pub(crate) use scryer_application::lists::accounts::ListAccountKeyLink;
pub(crate) use scryer_application::lists::refusal::{ListReason, refused};
pub(crate) use scryer_application::location::model::LocationExecutionMode;
pub(crate) use scryer_application::location::operations::{
    LocationAbandonDecision, LocationResumeDecision, StartRootMoveRequest,
};
pub(crate) use scryer_application::location::preview::{PlanConfirmationRequest, PlanFingerprint};
pub(crate) use scryer_application::location::root_scope_execution::{
    RootScopeCall, StartRootScopeRequest,
};
pub(crate) use scryer_application::overlays::{MAX_COLLECTION_LOGO_BYTES, reasons};
pub(crate) use scryer_application::request_rules::{RequestRuleDraft, RequestRulePreviewSource};
pub(crate) use scryer_application::{
    AppError, DeleteExecutionConfirmation, DeleteTitlesJobItem, DeleteTitlesJobRequest,
    DownloadClientConfigUpdate, DownloadSubtitleForMediaFileRequest, IndexerConfigUpdate,
    NewProxyConfig, NewSeedingProfile, NotificationScopeIdUpdate,
    NotificationSubscriptionTargetCreate, NotificationSubscriptionTargetUpdate, ProxyConfigUpdate,
    QueuedReleaseSelection, SeedingProfileUpdate, SubtitleProviderConfigUpdate, TitleOptionsPatch,
};
pub(crate) use scryer_domain::{
    AppPermission, NewDownloadClientConfig, NewIndexerConfig, ProxyProviderType,
};
pub(crate) use scryer_interface_core::application_upgrade_assessment_from_ctx;
pub use scryer_interface_core::loaders::RequestLoaders;
pub(crate) use scryer_interface_core::toast_history::ToastHistoryStore;
pub use scryer_interface_core::{
    ApiContext, ApiKeyManagementSession, AuthRuntimeStateHandle, AuthRuntimeStateSnapshot,
    AuthlessDefaultSession, ConnectionAuthEpoch, ConnectionUserRevocation,
    InitialAuthenticationRequest, InteractiveSession, ListAccountLinkOriginSource, LogBuffer,
    LoginAttemptLimiter, LoginAttemptPrincipal, MfaVerification, OAuthActorSession,
    RequestClientIp, RequestHost, RequestListAccountLinkOrigins, RequestOidcCodeBinding,
    RequestPublicOrigin, RequestReachedAt, RequestSessionPersistence, RequestUserAgent,
    RestoreContext, RestoreDatastoreConfig, RestoreDatastoreEngine, RestoreDatastoreHandle,
    RestoreMigrationMode, RestoreRestartHandle, RestoreSqliteDatastoreRequest, UserRevocationWatch,
    actor_from_ctx, actor_has_any_library_permission, actor_has_app_permission, app_from_ctx,
    auth_runtime_from_ctx, authentication_required_error, current_user_from_ctx,
    list_account_link_origin_from_ctx, login_attempt_limiter_from_ctx, mfa_verification_from_ctx,
    oauth_actor_session_from_ctx, require_app_permission, require_config_app_permission,
    restore_context_from_ctx, to_gql_error, to_login_gql_error, to_login_gql_error_after_timing,
    weaver_link_cookie,
};
pub use scryer_interface_media::mappers;
pub(crate) use scryer_interface_media::mappers::from_job_run;
