//! What only the resolvers need: their helpers, and the names their bodies use.
//! Built with the `resolvers` feature; the export of the schema leaves it out.

mod lists;
mod overlays;
mod root;

pub(crate) use overlays::*;
pub use root::*;

pub(crate) use base64_simd::STANDARD as BASE64;
pub(crate) use scryer_application::lists::public::{LIST_MEMBERSHIP_PAGE_MAX, LIST_SYNC_RUNS_MAX};
pub(crate) use scryer_application::overlays::{
    OverlayDiskEstimateParts, OverviewTemplates, PosterOverlayOverviewParts,
};
pub(crate) use scryer_application::{
    AppError, ExternalImportArrSourceKind as AppArrSourceKind, ExternalImportMonitorWarmupStatus,
    JwtSessionScope, OAuthAuthorizationSource, RuntimePathStyle, SCRYER_VERSION,
    TitleHistoryFilter,
};
pub(crate) use scryer_domain::AppPermission;
pub(crate) use scryer_interface_core as context;
pub(crate) use scryer_interface_core::{
    actor_from_ctx, actor_has_app_permission, app_from_ctx,
    application_upgrade_assessment_from_ctx, current_user_from_ctx, mfa_verification_from_ctx,
    require_app_permission, require_config_app_permission, to_gql_error,
};
pub(crate) use scryer_interface_media::mappers;
pub(crate) use scryer_interface_media::mappers::title_catalog_filter::{
    normalize_catalog_filter_values, title_catalog_filter_from_input,
};
pub(crate) use scryer_interface_media::mappers::{
    ExplanationSelection, catalog_discovery_query_from_input,
    discovery_collection_members_query_from_input, discovery_home_filter_options_query_from_input,
    discovery_home_query_from_input, discovery_item_detail_query_from_input,
    discovery_items_query_from_input, discovery_neighbors_query_from_input,
    from_active_import_stream, from_activity_event, from_application_upgrade_status,
    from_backup_info, from_catalog_discovery, from_change_title_folder_preview, from_collection,
    from_dashboard_activity_stats, from_delete_episode_files_preview, from_delete_preview,
    from_delete_titles_preview, from_discovery_dismissal_page, from_discovery_home,
    from_discovery_home_cards, from_discovery_home_filter_options, from_discovery_item,
    from_discovery_items_result, from_discovery_neighbors, from_domain_event,
    from_download_queue_item, from_episode, from_external_import_monitor_warmup_progress,
    from_job_definition, from_job_run, from_library, from_library_graph, from_library_scan_session,
    from_library_settings, from_linked_account, from_list_exclusion, from_list_membership_page,
    from_list_preview, from_list_provider, from_list_provider_settings, from_list_subscription,
    from_list_sync_run, from_location_operation, from_location_operation_asset_listing,
    from_location_retry_selection, from_media_rename_plan, from_media_request_counts,
    from_member_list_policy, from_pending_import_connection, from_pending_import_counts,
    from_pending_release, from_provider_type, from_root_move_preview, from_root_scope_preview,
    from_runtime_path_style, from_smg_scryer_update_notice, from_smg_version_compatibility_notice,
    from_storage_root_usage, from_system_health, from_title,
    from_title_acquisition_diagnostics_selecting, from_title_history_page,
    from_title_release_blocklist_entry, from_user_with_auth_factor_status,
    from_wanted_item_selecting, from_wanted_scope_view_selecting, library_graph_query_from_input,
    list_source_draft_from_input, location_destination_into_application,
    location_execution_mode_into_application, name_history_quality_profiles,
    root_scope_destination, title_catalog_filter,
};
