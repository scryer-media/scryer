//! What only the resolvers need: their helpers, and the names their bodies use.
//! Built with the `resolvers` feature; the export of the schema leaves it out.

mod indexer_clients;
mod mutation;
mod network_shares;
mod optical;
mod optical_imports;
mod optical_menus;
mod optical_read_cause;
mod optical_read_evidence;
mod root;
mod single_sign_on;
mod transcode_executors;
mod transcode_jobs;
mod transcode_profiles;
mod transcode_records;
mod transcode_worker_capabilities;
mod transcode_worker_schedules;
mod transcode_workers;
mod weaver_links;

pub(crate) use indexer_clients::*;
pub(crate) use mutation::*;
pub(crate) use network_shares::*;
pub(crate) use optical::*;
pub(crate) use optical_imports::*;
pub use optical_menus::*;
pub(crate) use root::*;
pub(crate) use single_sign_on::*;
pub(crate) use transcode_executors::*;
pub(crate) use transcode_profiles::*;

pub(crate) use scryer_application::disk::network_shares::NetworkShareAccount;
pub(crate) use scryer_application::optical::{OpticalImportTitleParts, OpticalTitleProgress};
pub(crate) use scryer_application::transcoding::jobs::plan::TranscodePass;
pub(crate) use scryer_application::transcoding::jobs::{TranscodeJobQuery, TranscodeJobState};
pub(crate) use scryer_application::transcoding::storage_mappings::StorageMappingInput;
pub(crate) use scryer_application::transcoding::workers::{
    self as app_workers, TranscodeWorkerView, capabilities as app_capabilities,
};
pub(crate) use scryer_application::weaver_link::LINK_COOKIE_MAX_AGE_SECS;
pub(crate) use scryer_application::{
    AcquisitionSettings as AppAcquisitionSettings, ApiKeyExpiryPreset as AppApiKeyExpiryPreset,
    AppError, CreateApiKey, CreateOAuthClientRegistration, LoginFailureTimingClass,
    LoginVerificationMethod, LoginVerificationRequirement,
    UpdateAutoBackupSettings as AppUpdateAutoBackupSettings,
    UpdateBackupSettings as AppUpdateBackupSettings,
    UpdateGeneralSettings as AppUpdateGeneralSettings, UpdateOAuthClientRegistration,
    UpdatePluginAutoUpdateSettings as AppUpdatePluginAutoUpdateSettings,
    UpdateRecycleBinSettings as AppUpdateRecycleBinSettings,
    UpdateSecuritySettings as AppUpdateSecuritySettings,
    UpdateSubtitleSettings as AppUpdateSubtitleSettings,
    UpdateVerificationSettings as AppUpdateVerificationSettings,
    transcode_profiles as app_profiles, transcoding,
};
pub(crate) use scryer_interface_core::{
    AuthlessDefaultSession, LoginAttemptPrincipal, LoginErrorClassification,
    account_security_actor_from_ctx, actor_from_ctx, api_key_management_actor_from_ctx,
    app_from_ctx, auth_runtime_from_ctx, classify_login_error, default_persist_session_from_ctx,
    interactive_session_actor_from_ctx, login_attempt_limiter_from_ctx,
    login_verification_required_gql_error, mfa_enrollment_actor_from_ctx,
    mfa_verification_from_ctx, oidc_code_binding_from_ctx, password_change_required_actor_from_ctx,
    persist_session_or_default, request_address_from_ctx, request_client_ip_from_ctx,
    request_public_origin_from_ctx, require_config_app_permission, to_gql_error,
    to_login_gql_error, to_login_gql_error_after_timing, totp_enrollment_actor_from_ctx,
    totp_management_actor_from_ctx, weaver_link_cookie,
};
pub(crate) use scryer_interface_media::mappers::{
    from_api_key, from_download_client_config_with_fields, from_download_client_routing_entry,
    from_indexer_config_with_fields, from_indexer_routing_entry, from_jellyfin_server_user,
    from_job_run_progress, from_library_paths_settings, from_media_server_connection,
    from_media_server_connection_account, from_media_server_signal_sync_state,
    from_media_server_user_group, from_media_settings, from_plex_server_discovery,
    from_proxy_config, from_public_url_change_preview, from_quality_profile_settings,
    from_seeding_profile, from_service_settings, from_subtitle_provider_config,
    from_user_with_auth_factor_status,
};
