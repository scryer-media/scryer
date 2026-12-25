mod indexer_clients;
mod mutation;
mod network_shares;
mod optical;
mod optical_imports;
mod optical_menus;
mod optical_read_cause;
mod optical_read_evidence;
mod single_sign_on;
mod transcode_executors;
mod transcode_jobs;
mod transcode_profiles;
mod transcode_records;
mod transcode_worker_capabilities;
mod transcode_worker_schedules;
mod transcode_workers;
mod weaver_links;

use async_graphql::{Context, ID, Object, Result as GqlResult};
use chrono::{DateTime, Utc};
use scryer_interface_core::{
    AuthRuntimeStateSnapshot, actor_from_ctx, api_key_management_actor_from_ctx, app_from_ctx,
    auth_runtime_from_ctx, default_persist_session_from_ctx, to_gql_error,
};
use scryer_interface_media::mappers::{
    from_download_client_config_with_fields, from_download_client_routing_entry,
    from_indexer_config_with_fields, from_indexer_routing_entry, from_jellyfin_server_user,
    from_library_paths_settings, from_media_server_connection,
    from_media_server_connection_account, from_media_server_signal_sync_state,
    from_media_server_user_group, from_media_settings, from_proxy_config,
    from_public_url_change_preview, from_quality_profile_settings, from_seeding_profile,
    from_service_settings, from_subtitle_provider_config, from_user_with_auth_factor_status,
};
use scryer_interface_media::types::*;

pub use indexer_clients::{IndexerClientMutations, IndexerClientQueries};
pub use mutation::SettingsMutations;
pub use network_shares::{NetworkShareMutations, NetworkShareQueries};
pub use optical::{OpticalMutations, OpticalQueries};
pub use optical_menus::{
    OPTICAL_IMPORTS_PATH, optical_menu_picture_path, optical_preview_file_path,
};
pub use single_sign_on::{SingleSignOnMutations, SingleSignOnQueries};
pub use transcode_executors::{TranscodeExecutorMutations, TranscodeExecutorQueries};
pub use transcode_jobs::{TranscodeJobMutations, TranscodeJobQueries};
pub use transcode_profiles::{TranscodeProfileMutations, TranscodeProfileQueries};
pub use transcode_workers::{TranscodeWorkerMutations, TranscodeWorkerQueries};
pub use weaver_links::{WeaverLinkMutations, WeaverLinkQueries};

#[derive(Default)]
pub struct SettingsQueries;

fn parse_required_datetime(value: &str, field: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .unwrap_or_else(|error| panic!("invalid {field} timestamp: {error}"))
}

fn parse_optional_datetime(value: Option<String>, field: &str) -> Option<DateTime<Utc>> {
    value.map(|value| parse_required_datetime(&value, field))
}

fn from_subtitle_settings(
    settings: scryer_application::SubtitleSettings,
) -> SubtitleSettingsPayload {
    SubtitleSettingsPayload {
        enabled: settings.enabled,
        languages: settings
            .languages
            .into_iter()
            .map(SubtitleLanguagePreferencePayload::from)
            .collect(),
        auto_download_on_import: settings.auto_download_on_import,
        minimum_score_series: settings.minimum_score_series,
        minimum_score_movie: settings.minimum_score_movie,
        search_interval_hours: settings.search_interval_hours,
        include_ai_translated: settings.include_ai_translated,
        include_machine_translated: settings.include_machine_translated,
        sync_enabled: settings.sync_enabled,
        sync_threshold_series: settings.sync_threshold_series,
        sync_threshold_movie: settings.sync_threshold_movie,
        sync_max_offset_seconds: settings.sync_max_offset_seconds,
        count_embedded_image_subtitles: settings.count_embedded_image_subtitles,
        upgrade_enabled: settings.upgrade_enabled,
        upgrade_window_days: settings.upgrade_window_days,
        clean_downloaded_subtitles: settings.clean_downloaded_subtitles,
        ocr_enabled: settings.ocr_enabled,
        ocr_backlog_time: settings.ocr_backlog_time,
        ocr_backlog_hours: settings.ocr_backlog_hours,
    }
}

fn from_recycle_bin_settings(
    settings: scryer_application::RecycleBinSettings,
) -> RecycleBinSettingsPayload {
    RecycleBinSettingsPayload {
        enabled: settings.enabled,
        path: settings.path,
        retention_days: i32::try_from(settings.retention_days).unwrap_or(i32::MAX),
        free_space: RecycleBinFreeSpaceClearingPayload {
            enabled: settings.free_space.enabled,
            unit: match settings.free_space.unit {
                scryer_application::RecycleBinFreeSpaceUnit::Percent => {
                    RecycleBinFreeSpaceUnitValue::Percent
                }
                scryer_application::RecycleBinFreeSpaceUnit::Gigabytes => {
                    RecycleBinFreeSpaceUnitValue::Gigabytes
                }
            },
            value: i32::try_from(settings.free_space.value).unwrap_or(i32::MAX),
        },
        effective_paths: settings.effective_paths,
        validation_error: settings.validation_error,
        relocation: settings
            .relocation
            .map(|report| RecycleBinRelocationPayload {
                moved_count: i32::try_from(report.moved_count).unwrap_or(i32::MAX),
                failures: report
                    .failures
                    .into_iter()
                    .map(|failure| RecycleBinRelocationFailurePayload {
                        entry_id: failure.entry_id,
                        from_path: failure.from_path,
                        reason: failure.reason,
                    })
                    .collect(),
            }),
    }
}

fn from_verification_depth(depth: scryer_application::VerificationDepth) -> VerificationDepthValue {
    match depth {
        scryer_application::VerificationDepth::Full => VerificationDepthValue::Full,
        scryer_application::VerificationDepth::Quick => VerificationDepthValue::Quick,
    }
}

fn to_verification_depth(value: VerificationDepthValue) -> scryer_application::VerificationDepth {
    match value {
        VerificationDepthValue::Full => scryer_application::VerificationDepth::Full,
        VerificationDepthValue::Quick => scryer_application::VerificationDepth::Quick,
    }
}

fn from_verification_settings(
    settings: scryer_application::VerificationSettings,
) -> VerificationSettingsPayload {
    VerificationSettingsPayload {
        depth: from_verification_depth(settings.depth),
    }
}

fn from_plugin_auto_update_settings(
    settings: scryer_application::PluginAutoUpdateSettings,
) -> PluginAutoUpdateSettingsPayload {
    PluginAutoUpdateSettingsPayload {
        enabled: settings.enabled,
    }
}

fn from_oauth_connected_app(
    app: scryer_application::OAuthConnectedAppSummary,
) -> OAuthConnectedAppPayload {
    OAuthConnectedAppPayload {
        grant_id: app.grant_id.into(),
        client_id: app.client_id,
        client_name: app.client_name,
        authorized_at: app.authorized_at,
        last_used_at: app.last_used_at,
    }
}

pub(crate) use scryer_interface_media::mappers::from_api_key;

fn from_oauth_client_registration(
    client: scryer_application::OAuthClientInfo,
) -> OAuthClientRegistrationPayload {
    OAuthClientRegistrationPayload {
        client_id: client.client_id,
        display_name: client.name,
        redirect_uris: client.redirect_uris,
        enabled: client.enabled,
        source: match client.source {
            scryer_application::OAuthClientSource::Managed => OAuthClientSourceValue::Managed,
            scryer_application::OAuthClientSource::Custom => OAuthClientSourceValue::Custom,
        },
        kind: from_oauth_client_kind(client.kind),
    }
}

fn from_oauth_client_kind(kind: scryer_application::OAuthClientKind) -> OAuthClientKindValue {
    match kind {
        scryer_application::OAuthClientKind::Custom => OAuthClientKindValue::Custom,
        scryer_application::OAuthClientKind::JellyfinPlugin => OAuthClientKindValue::JellyfinPlugin,
    }
}

pub(crate) fn into_oauth_client_kind(
    kind: Option<OAuthClientKindValue>,
) -> scryer_application::OAuthClientKind {
    match kind {
        Some(OAuthClientKindValue::JellyfinPlugin) => {
            scryer_application::OAuthClientKind::JellyfinPlugin
        }
        Some(OAuthClientKindValue::Custom) | None => scryer_application::OAuthClientKind::Custom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_palettes_round_trip() {
        for palette in [
            UiPaletteValue::Classic,
            UiPaletteValue::ScryerDefault,
            UiPaletteValue::Slate,
            UiPaletteValue::Ocean,
            UiPaletteValue::Forest,
            UiPaletteValue::Plum,
            UiPaletteValue::Ember,
            UiPaletteValue::Graphite,
            UiPaletteValue::Papyrus,
            UiPaletteValue::Terminal,
            UiPaletteValue::Arctic,
            UiPaletteValue::HighContrast,
            UiPaletteValue::Dune,
            UiPaletteValue::Sequoia,
            UiPaletteValue::Dusk,
            UiPaletteValue::Lagoon,
            UiPaletteValue::Psychosis,
            UiPaletteValue::Neon,
            UiPaletteValue::Reactor,
            UiPaletteValue::Acid,
            UiPaletteValue::Synthwave,
        ] {
            let app = to_app_ui_palette(palette);
            assert!(from_ui_palette(app) == palette);
            assert_eq!(
                scryer_application::UiPalette::parse(app.as_str()),
                Some(app)
            );
        }
        assert_eq!(scryer_application::UiPalette::parse("CUSTOM"), None);
    }

    #[test]
    fn ui_styles_round_trip() {
        for style in [
            UiStyleValue::Standard,
            UiStyleValue::Square,
            UiStyleValue::Glass,
        ] {
            let app = to_app_ui_style(style);
            assert!(from_ui_style(app) == style);
            assert_eq!(scryer_application::UiStyle::parse(app.as_str()), Some(app));
        }
        assert_eq!(scryer_application::UiStyle::parse("ROUND"), None);
    }

    #[test]
    fn ui_theme_values_round_trip() {
        for theme in [
            UiThemeValue::Light,
            UiThemeValue::Dark,
            UiThemeValue::System,
        ] {
            assert!(from_ui_theme(to_app_ui_theme(theme)) == theme);
        }
    }

    #[test]
    fn external_auth_runtime_settings_maps_clean_connections() {
        let payload = from_external_auth_runtime_settings(
            scryer_application::ExternalAuthRuntimeSettings {
                login_providers: vec![scryer_domain::ExternalAccountProvider::Jellyfin],
                linking_providers: vec![scryer_domain::ExternalAccountProvider::Plex],
                connections: vec![
                    scryer_application::ExternalAuthRuntimeConnection {
                        id: "jellyfin-main".to_string(),
                        provider: scryer_domain::ExternalAccountProvider::Jellyfin,
                        display_name: "Main Jellyfin".to_string(),
                        login_enabled: true,
                        linking_enabled: false,
                        emby_connect_enabled: false,
                    },
                    scryer_application::ExternalAuthRuntimeConnection {
                        id: "plex-main".to_string(),
                        provider: scryer_domain::ExternalAccountProvider::Plex,
                        display_name: "Main Plex".to_string(),
                        login_enabled: false,
                        linking_enabled: true,
                        emby_connect_enabled: false,
                    },
                ],
            },
            true,
        );

        assert!(matches!(
            payload.login_providers.as_slice(),
            [ExternalAccountProviderValue::Jellyfin]
        ));
        assert!(matches!(
            payload.linking_providers.as_slice(),
            [ExternalAccountProviderValue::Plex]
        ));
        assert_eq!(payload.connections.len(), 2);
        assert_eq!(payload.connections[0].id, "jellyfin-main");
        assert!(matches!(
            payload.connections[0].provider,
            ExternalAccountProviderValue::Jellyfin
        ));
        assert_eq!(payload.connections[0].display_name, "Main Jellyfin");
        assert!(payload.connections[0].login_enabled);
        assert!(!payload.connections[0].linking_enabled);
    }

    #[test]
    fn external_auth_runtime_settings_hides_login_when_form_login_disabled() {
        let payload = from_external_auth_runtime_settings(
            scryer_application::ExternalAuthRuntimeSettings {
                login_providers: vec![scryer_domain::ExternalAccountProvider::Jellyfin],
                linking_providers: vec![scryer_domain::ExternalAccountProvider::Plex],
                connections: vec![scryer_application::ExternalAuthRuntimeConnection {
                    id: "jellyfin-main".to_string(),
                    provider: scryer_domain::ExternalAccountProvider::Jellyfin,
                    display_name: "Main Jellyfin".to_string(),
                    login_enabled: true,
                    linking_enabled: true,
                    emby_connect_enabled: false,
                }],
            },
            false,
        );

        assert!(payload.login_providers.is_empty());
        assert!(matches!(
            payload.linking_providers.as_slice(),
            [ExternalAccountProviderValue::Plex]
        ));
        assert_eq!(payload.connections.len(), 1);
        assert!(!payload.connections[0].login_enabled);
        assert!(payload.connections[0].linking_enabled);
    }
}

fn from_acquisition_settings(
    settings: scryer_application::AcquisitionSettings,
    movie_availability: scryer_application::MovieAvailabilitySettings,
) -> AcquisitionSettingsPayload {
    AcquisitionSettingsPayload {
        enabled: settings.enabled,
        // Deprecated no-op fields: nothing backs them, so they report 0.
        upgrade_cooldown_hours: 0,
        same_tier_min_delta: 0,
        cross_tier_min_delta: 0,
        forced_upgrade_delta_bypass: 0,
        poll_interval_seconds: settings.poll_interval_seconds,
        walk_interval_seconds: settings.walk_interval_seconds,
        walk_intensity: settings.walk_intensity.into(),
        long_tail_backfill_max_scopes_per_cycle: settings.long_tail_backfill_max_scopes_per_cycle,
        long_tail_reconverge_days: settings.long_tail_reconverge_days,
        stalled_torrent_recovery_enabled: settings.stalled_torrent_recovery_enabled,
        stalled_torrent_timeout_hours: settings.stalled_torrent_timeout_hours,
        // Deprecated: these report the Movie facet values they moved to.
        default_movie_availability: movie_availability.default_availability,
        movie_release_market: movie_availability.release_market,
        movie_availability_delay_days: movie_availability.delay_days,
    }
}

fn from_general_settings(settings: scryer_application::GeneralSettings) -> GeneralSettingsPayload {
    GeneralSettingsPayload {
        api_explorer_enabled: settings.api_explorer_enabled,
        experimental_features_enabled: settings.experimental_features_enabled,
        disabled_facets: settings
            .disabled_facets
            .into_iter()
            .map(MediaFacetValue::from_domain)
            .collect(),
        hidden_subsystems: settings
            .hidden_subsystems
            .into_iter()
            .map(SubsystemValue::from_domain)
            .collect(),
        personalized_discovery_enabled: settings.personalized_discovery_enabled,
        discovery_country: settings.discovery_country.as_str().to_string(),
        srrdb_filename_recovery_enabled: settings.srrdb_filename_recovery_enabled,
        thediscdb_lookup_enabled: settings.thediscdb_lookup_enabled,
        adult_content_allowed: settings.adult_content_allowed,
        keep_history_forever: settings.keep_history_forever,
        history_retention_days: settings.history_retention_days,
        image_cache_max_size_mb: settings.image_cache_max_size_mb,
        effective_image_cache_max_size_bytes: Long::from_u64_saturating(
            settings.effective_image_cache_max_size_bytes,
        ),
        effective_image_cache_max_size_mb: settings.effective_image_cache_max_size_mb,
        image_cache_max_size_env_override_active: settings.image_cache_max_size_env_override_active,
        plugin_http_ca_bundle_pem: settings.plugin_http_ca_bundle_pem,
        metadata_language: settings.metadata_language,
        plugin_http_trusted_certificates: settings
            .plugin_http_trusted_certificates
            .into_iter()
            .map(|certificate| PluginHttpTrustedCertificatePayload {
                fingerprint_sha256: certificate.fingerprint_sha256,
                pem: certificate.pem,
            })
            .collect(),
    }
}

fn from_auto_backup_settings(
    settings: scryer_application::AutoBackupSettings,
) -> AutoBackupSettingsPayload {
    AutoBackupSettingsPayload {
        enabled: settings.enabled,
        daily_time_local: settings.daily_time_local,
        auto_backup_key_present: settings.auto_backup_key_present,
        auto_backup_disabled_missing_key_notice: settings.auto_backup_disabled_missing_key_notice,
        next_run_at: parse_optional_datetime(settings.next_run_at, "auto backup next_run_at"),
    }
}

fn from_backup_settings(settings: scryer_application::BackupSettings) -> BackupSettingsPayload {
    BackupSettingsPayload {
        custom_backup_path: settings.custom_backup_path,
        default_backup_path: settings.default_backup_path,
        effective_backup_path: settings.effective_backup_path,
    }
}

fn from_security_settings(
    settings: scryer_application::SecuritySettings,
    auth_runtime: &AuthRuntimeStateSnapshot,
) -> SecuritySettingsPayload {
    SecuritySettingsPayload {
        form_login_enabled: settings.form_login_enabled,
        password_min_length: settings.password_min_length,
        session_duration_days: settings.session_duration_days,
        skip_login_for_local_ips: settings.skip_login_for_local_ips,
        api_keys_restrict_to_system_settings_users: settings
            .api_keys_restrict_to_system_settings_users,
        mcp_enabled: settings.mcp_enabled,
        mcp_enabled_env_override: settings.mcp_enabled_env_override,
        mfa_require_config_step_up: settings.mfa_require_config_step_up,
        mfa_require_password_login: settings.mfa_require_password_login,
        mfa_require_jellyfin_login: settings.totp_require_jellyfin_login,
        mfa_require_emby_login: settings.totp_require_emby_login,
        totp_require_jellyfin_login: settings.totp_require_jellyfin_login,
        totp_require_emby_login: settings.totp_require_emby_login,
        effective_form_login_enabled: auth_runtime.effective_form_login_enabled,
        env_override_active: auth_runtime.env_override_active,
        env_override_description: auth_runtime.env_override_description.clone(),
        local_trust_allowed_hosts: settings.local_trust_allowed_hosts,
        restrict_local_trust_to_trusted_proxies: settings.restrict_local_trust_to_trusted_proxies,
    }
}

fn from_ui_theme(theme: scryer_application::UiTheme) -> UiThemeValue {
    match theme {
        scryer_application::UiTheme::Light => UiThemeValue::Light,
        scryer_application::UiTheme::Dark => UiThemeValue::Dark,
        scryer_application::UiTheme::System => UiThemeValue::System,
    }
}

fn to_app_ui_theme(theme: UiThemeValue) -> scryer_application::UiTheme {
    match theme {
        UiThemeValue::Light => scryer_application::UiTheme::Light,
        UiThemeValue::Dark => scryer_application::UiTheme::Dark,
        UiThemeValue::System => scryer_application::UiTheme::System,
    }
}

fn from_ui_date_time_format(format: scryer_application::UiDateTimeFormat) -> UiDateTimeFormatValue {
    match format {
        scryer_application::UiDateTimeFormat::Locale => UiDateTimeFormatValue::Locale,
        scryer_application::UiDateTimeFormat::Iso24h => UiDateTimeFormatValue::Iso24h,
    }
}

fn to_app_ui_date_time_format(
    format: UiDateTimeFormatValue,
) -> scryer_application::UiDateTimeFormat {
    match format {
        UiDateTimeFormatValue::Locale => scryer_application::UiDateTimeFormat::Locale,
        UiDateTimeFormatValue::Iso24h => scryer_application::UiDateTimeFormat::Iso24h,
    }
}

fn from_ui_density(density: scryer_application::UiDensity) -> UiDensityValue {
    match density {
        scryer_application::UiDensity::Compact => UiDensityValue::Compact,
        scryer_application::UiDensity::Comfortable => UiDensityValue::Comfortable,
    }
}

fn to_app_ui_density(density: UiDensityValue) -> scryer_application::UiDensity {
    match density {
        UiDensityValue::Compact => scryer_application::UiDensity::Compact,
        UiDensityValue::Comfortable => scryer_application::UiDensity::Comfortable,
    }
}

fn from_ui_sidebar_mode(mode: scryer_application::UiSidebarMode) -> UiSidebarModeValue {
    match mode {
        scryer_application::UiSidebarMode::Collapsed => UiSidebarModeValue::Collapsed,
        scryer_application::UiSidebarMode::Expanded => UiSidebarModeValue::Expanded,
    }
}

fn to_app_ui_sidebar_mode(mode: UiSidebarModeValue) -> scryer_application::UiSidebarMode {
    match mode {
        UiSidebarModeValue::Collapsed => scryer_application::UiSidebarMode::Collapsed,
        UiSidebarModeValue::Expanded => scryer_application::UiSidebarMode::Expanded,
    }
}

fn from_ui_default_landing_view(
    view: scryer_application::UiDefaultLandingView,
) -> UiDefaultLandingViewValue {
    match view {
        scryer_application::UiDefaultLandingView::Movies => UiDefaultLandingViewValue::Movies,
        scryer_application::UiDefaultLandingView::Series => UiDefaultLandingViewValue::Series,
        scryer_application::UiDefaultLandingView::Anime => UiDefaultLandingViewValue::Anime,
        scryer_application::UiDefaultLandingView::Activity => UiDefaultLandingViewValue::Activity,
        scryer_application::UiDefaultLandingView::Calendar => UiDefaultLandingViewValue::Calendar,
        scryer_application::UiDefaultLandingView::Wanted => UiDefaultLandingViewValue::Wanted,
        scryer_application::UiDefaultLandingView::History => UiDefaultLandingViewValue::History,
        scryer_application::UiDefaultLandingView::Settings => UiDefaultLandingViewValue::Settings,
        scryer_application::UiDefaultLandingView::System => UiDefaultLandingViewValue::System,
    }
}

fn to_app_ui_default_landing_view(
    view: UiDefaultLandingViewValue,
) -> scryer_application::UiDefaultLandingView {
    match view {
        UiDefaultLandingViewValue::Movies => scryer_application::UiDefaultLandingView::Movies,
        UiDefaultLandingViewValue::Series => scryer_application::UiDefaultLandingView::Series,
        UiDefaultLandingViewValue::Anime => scryer_application::UiDefaultLandingView::Anime,
        UiDefaultLandingViewValue::Activity => scryer_application::UiDefaultLandingView::Activity,
        UiDefaultLandingViewValue::Calendar => scryer_application::UiDefaultLandingView::Calendar,
        UiDefaultLandingViewValue::Wanted => scryer_application::UiDefaultLandingView::Wanted,
        UiDefaultLandingViewValue::History => scryer_application::UiDefaultLandingView::History,
        UiDefaultLandingViewValue::Settings => scryer_application::UiDefaultLandingView::Settings,
        UiDefaultLandingViewValue::System => scryer_application::UiDefaultLandingView::System,
    }
}

fn from_ui_settings_facet(facet: scryer_application::UiSettingsFacet) -> UiSettingsFacetValue {
    match facet {
        scryer_application::UiSettingsFacet::Movies => UiSettingsFacetValue::Movies,
        scryer_application::UiSettingsFacet::Series => UiSettingsFacetValue::Series,
        scryer_application::UiSettingsFacet::Anime => UiSettingsFacetValue::Anime,
    }
}

fn to_app_ui_settings_facet(facet: UiSettingsFacetValue) -> scryer_application::UiSettingsFacet {
    match facet {
        UiSettingsFacetValue::Movies => scryer_application::UiSettingsFacet::Movies,
        UiSettingsFacetValue::Series => scryer_application::UiSettingsFacet::Series,
        UiSettingsFacetValue::Anime => scryer_application::UiSettingsFacet::Anime,
    }
}

fn from_ui_table_view_mode(mode: scryer_application::UiTableViewMode) -> UiTableViewModeValue {
    match mode {
        scryer_application::UiTableViewMode::Compact => UiTableViewModeValue::Compact,
        scryer_application::UiTableViewMode::PosterTable => UiTableViewModeValue::PosterTable,
    }
}

fn to_app_ui_table_view_mode(mode: UiTableViewModeValue) -> scryer_application::UiTableViewMode {
    match mode {
        UiTableViewModeValue::Compact => scryer_application::UiTableViewMode::Compact,
        UiTableViewModeValue::PosterTable => scryer_application::UiTableViewMode::PosterTable,
    }
}

fn from_ui_device_class(device_class: scryer_application::UiDeviceClass) -> UiDeviceClassValue {
    match device_class {
        scryer_application::UiDeviceClass::Desktop => UiDeviceClassValue::Desktop,
        scryer_application::UiDeviceClass::Mobile => UiDeviceClassValue::Mobile,
    }
}

fn to_app_ui_device_class(device_class: UiDeviceClassValue) -> scryer_application::UiDeviceClass {
    match device_class {
        UiDeviceClassValue::Desktop => scryer_application::UiDeviceClass::Desktop,
        UiDeviceClassValue::Mobile => scryer_application::UiDeviceClass::Mobile,
    }
}

fn from_ui_catalog_view_mode(
    mode: scryer_application::UiCatalogViewMode,
) -> UiCatalogViewModeValue {
    match mode {
        scryer_application::UiCatalogViewMode::Compact => UiCatalogViewModeValue::Compact,
        scryer_application::UiCatalogViewMode::PosterTable => UiCatalogViewModeValue::PosterTable,
        scryer_application::UiCatalogViewMode::Poster => UiCatalogViewModeValue::Poster,
        scryer_application::UiCatalogViewMode::Graph => UiCatalogViewModeValue::Graph,
    }
}

fn from_sort_direction(direction: scryer_application::SortDirection) -> SortDirectionValue {
    match direction {
        scryer_application::SortDirection::Asc => SortDirectionValue::Asc,
        scryer_application::SortDirection::Desc => SortDirectionValue::Desc,
    }
}

fn to_app_sort_direction(direction: SortDirectionValue) -> scryer_application::SortDirection {
    match direction {
        SortDirectionValue::Asc => scryer_application::SortDirection::Asc,
        SortDirectionValue::Desc => scryer_application::SortDirection::Desc,
    }
}

fn to_app_ui_catalog_view_mode(
    mode: UiCatalogViewModeValue,
) -> scryer_application::UiCatalogViewMode {
    match mode {
        UiCatalogViewModeValue::Compact => scryer_application::UiCatalogViewMode::Compact,
        UiCatalogViewModeValue::PosterTable => scryer_application::UiCatalogViewMode::PosterTable,
        UiCatalogViewModeValue::Poster => scryer_application::UiCatalogViewMode::Poster,
        UiCatalogViewModeValue::Graph => scryer_application::UiCatalogViewMode::Graph,
    }
}

fn from_ui_palette(value: scryer_application::UiPalette) -> UiPaletteValue {
    match value {
        scryer_application::UiPalette::Classic => UiPaletteValue::Classic,
        scryer_application::UiPalette::ScryerDefault => UiPaletteValue::ScryerDefault,
        scryer_application::UiPalette::Slate => UiPaletteValue::Slate,
        scryer_application::UiPalette::Ocean => UiPaletteValue::Ocean,
        scryer_application::UiPalette::Forest => UiPaletteValue::Forest,
        scryer_application::UiPalette::Plum => UiPaletteValue::Plum,
        scryer_application::UiPalette::Ember => UiPaletteValue::Ember,
        scryer_application::UiPalette::Graphite => UiPaletteValue::Graphite,
        scryer_application::UiPalette::Papyrus => UiPaletteValue::Papyrus,
        scryer_application::UiPalette::Terminal => UiPaletteValue::Terminal,
        scryer_application::UiPalette::Arctic => UiPaletteValue::Arctic,
        scryer_application::UiPalette::HighContrast => UiPaletteValue::HighContrast,
        scryer_application::UiPalette::Dune => UiPaletteValue::Dune,
        scryer_application::UiPalette::Sequoia => UiPaletteValue::Sequoia,
        scryer_application::UiPalette::Dusk => UiPaletteValue::Dusk,
        scryer_application::UiPalette::Lagoon => UiPaletteValue::Lagoon,
        scryer_application::UiPalette::Psychosis => UiPaletteValue::Psychosis,
        scryer_application::UiPalette::Neon => UiPaletteValue::Neon,
        scryer_application::UiPalette::Reactor => UiPaletteValue::Reactor,
        scryer_application::UiPalette::Acid => UiPaletteValue::Acid,
        scryer_application::UiPalette::Synthwave => UiPaletteValue::Synthwave,
    }
}

fn to_app_ui_palette(value: UiPaletteValue) -> scryer_application::UiPalette {
    match value {
        UiPaletteValue::Classic => scryer_application::UiPalette::Classic,
        UiPaletteValue::ScryerDefault => scryer_application::UiPalette::ScryerDefault,
        UiPaletteValue::Slate => scryer_application::UiPalette::Slate,
        UiPaletteValue::Ocean => scryer_application::UiPalette::Ocean,
        UiPaletteValue::Forest => scryer_application::UiPalette::Forest,
        UiPaletteValue::Plum => scryer_application::UiPalette::Plum,
        UiPaletteValue::Ember => scryer_application::UiPalette::Ember,
        UiPaletteValue::Graphite => scryer_application::UiPalette::Graphite,
        UiPaletteValue::Papyrus => scryer_application::UiPalette::Papyrus,
        UiPaletteValue::Terminal => scryer_application::UiPalette::Terminal,
        UiPaletteValue::Arctic => scryer_application::UiPalette::Arctic,
        UiPaletteValue::HighContrast => scryer_application::UiPalette::HighContrast,
        UiPaletteValue::Dune => scryer_application::UiPalette::Dune,
        UiPaletteValue::Sequoia => scryer_application::UiPalette::Sequoia,
        UiPaletteValue::Dusk => scryer_application::UiPalette::Dusk,
        UiPaletteValue::Lagoon => scryer_application::UiPalette::Lagoon,
        UiPaletteValue::Psychosis => scryer_application::UiPalette::Psychosis,
        UiPaletteValue::Neon => scryer_application::UiPalette::Neon,
        UiPaletteValue::Reactor => scryer_application::UiPalette::Reactor,
        UiPaletteValue::Acid => scryer_application::UiPalette::Acid,
        UiPaletteValue::Synthwave => scryer_application::UiPalette::Synthwave,
    }
}

fn from_ui_style(value: scryer_application::UiStyle) -> UiStyleValue {
    match value {
        scryer_application::UiStyle::Standard => UiStyleValue::Standard,
        scryer_application::UiStyle::Square => UiStyleValue::Square,
        scryer_application::UiStyle::Glass => UiStyleValue::Glass,
    }
}

fn to_app_ui_style(value: UiStyleValue) -> scryer_application::UiStyle {
    match value {
        UiStyleValue::Standard => scryer_application::UiStyle::Standard,
        UiStyleValue::Square => scryer_application::UiStyle::Square,
        UiStyleValue::Glass => scryer_application::UiStyle::Glass,
    }
}

pub(crate) fn from_ui_settings(settings: scryer_application::UiSettings) -> UiSettingsPayload {
    UiSettingsPayload {
        theme: from_ui_theme(settings.theme),
        palette: from_ui_palette(settings.palette),
        style: from_ui_style(settings.style),
        date_time_format: from_ui_date_time_format(settings.date_time_format),
        highlight_color: settings.highlight_color,
        secondary_color: settings.secondary_color,
        high_contrast_mode: settings.high_contrast_mode,
        reduce_motion: settings.reduce_motion,
        hide_sponsor_button: settings.hide_sponsor_button,
        discovery_grid_hide_owned: settings.discovery_grid_hide_owned,
        discovery_grid_hide_requested: settings.discovery_grid_hide_requested,
        discovery_hide_watched: settings.discovery_hide_watched,
        discovery_show_adult: settings.discovery_show_adult.saved_choice(),
        restore_last_catalog_filters: settings.restore_last_catalog_filters,
        density: from_ui_density(settings.density),
        sidebar_mode: from_ui_sidebar_mode(settings.sidebar_mode),
        default_landing_view: from_ui_default_landing_view(settings.default_landing_view),
        hidden_facets: settings
            .hidden_facets
            .into_iter()
            .map(from_ui_settings_facet)
            .collect(),
        language: settings.language,
        table_columns: settings
            .table_columns
            .into_iter()
            .map(|column| UiTableColumnSettingPayload {
                device_class: from_ui_device_class(column.device_class),
                facet: from_ui_settings_facet(column.facet),
                table_view_mode: from_ui_table_view_mode(column.table_view_mode),
                column_id: column.column_id,
                column_order: column.column_order,
                visible: column.visible,
            })
            .collect(),
        catalog_views: settings
            .catalog_views
            .into_iter()
            .map(|view| UiCatalogViewSettingPayload {
                device_class: from_ui_device_class(view.device_class),
                facet: from_ui_settings_facet(view.facet),
                view_mode: from_ui_catalog_view_mode(view.view_mode),
                sort: view.sort.map(|sort| UiCatalogSortPayload {
                    key: sort.key,
                    direction: from_sort_direction(sort.direction),
                }),
            })
            .collect(),
        dashboard_layouts: settings
            .dashboard_layouts
            .into_iter()
            .map(|layout| UiDashboardLayout {
                breakpoint: from_ui_dashboard_breakpoint(layout.breakpoint),
                columns: layout.columns,
                items: layout
                    .items
                    .into_iter()
                    .map(|item| UiDashboardLayoutItem {
                        panel_id: item.panel_id,
                        x: item.x,
                        y: item.y,
                        w: item.w,
                        h: item.h,
                        settings: item.settings.map(async_graphql::Json),
                    })
                    .collect(),
            })
            .collect(),
        tours: settings
            .tours
            .into_iter()
            .map(|tour| UiTourProgressPayload {
                tour_id: tour.tour_id,
                outcome: from_ui_tour_outcome(tour.outcome),
                recorded_at: tour.recorded_at,
            })
            .collect(),
    }
}

fn from_ui_tour_outcome(outcome: scryer_application::UiTourOutcome) -> UiTourOutcomeValue {
    match outcome {
        scryer_application::UiTourOutcome::Completed => UiTourOutcomeValue::Completed,
        scryer_application::UiTourOutcome::Skipped => UiTourOutcomeValue::Skipped,
    }
}

pub(crate) fn to_app_ui_tour_outcome(
    outcome: UiTourOutcomeValue,
) -> scryer_application::UiTourOutcome {
    match outcome {
        UiTourOutcomeValue::Completed => scryer_application::UiTourOutcome::Completed,
        UiTourOutcomeValue::Skipped => scryer_application::UiTourOutcome::Skipped,
    }
}

fn from_ui_dashboard_breakpoint(
    breakpoint: scryer_application::UiDashboardBreakpoint,
) -> UiDashboardBreakpoint {
    match breakpoint {
        scryer_application::UiDashboardBreakpoint::Xs => UiDashboardBreakpoint::Xs,
        scryer_application::UiDashboardBreakpoint::Sm => UiDashboardBreakpoint::Sm,
        scryer_application::UiDashboardBreakpoint::Md => UiDashboardBreakpoint::Md,
        scryer_application::UiDashboardBreakpoint::Lg => UiDashboardBreakpoint::Lg,
    }
}

pub(crate) fn to_app_ui_dashboard_breakpoint(
    breakpoint: UiDashboardBreakpoint,
) -> scryer_application::UiDashboardBreakpoint {
    match breakpoint {
        UiDashboardBreakpoint::Xs => scryer_application::UiDashboardBreakpoint::Xs,
        UiDashboardBreakpoint::Sm => scryer_application::UiDashboardBreakpoint::Sm,
        UiDashboardBreakpoint::Md => scryer_application::UiDashboardBreakpoint::Md,
        UiDashboardBreakpoint::Lg => scryer_application::UiDashboardBreakpoint::Lg,
    }
}

pub(crate) fn to_app_saved_filter_scope(
    scope: SavedFilterScopeValue,
) -> scryer_application::SavedFilterScope {
    match scope {
        SavedFilterScopeValue::Movies => scryer_application::SavedFilterScope::Movies,
        SavedFilterScopeValue::Series => scryer_application::SavedFilterScope::Series,
        SavedFilterScopeValue::Anime => scryer_application::SavedFilterScope::Anime,
        SavedFilterScopeValue::Discover => scryer_application::SavedFilterScope::Discover,
        SavedFilterScopeValue::Wanted => scryer_application::SavedFilterScope::Wanted,
        SavedFilterScopeValue::Calendar => scryer_application::SavedFilterScope::Calendar,
        SavedFilterScopeValue::History => scryer_application::SavedFilterScope::History,
        SavedFilterScopeValue::Files => scryer_application::SavedFilterScope::Files,
    }
}

fn from_saved_filter_scope(scope: scryer_application::SavedFilterScope) -> SavedFilterScopeValue {
    match scope {
        scryer_application::SavedFilterScope::Movies => SavedFilterScopeValue::Movies,
        scryer_application::SavedFilterScope::Series => SavedFilterScopeValue::Series,
        scryer_application::SavedFilterScope::Anime => SavedFilterScopeValue::Anime,
        scryer_application::SavedFilterScope::Discover => SavedFilterScopeValue::Discover,
        scryer_application::SavedFilterScope::Wanted => SavedFilterScopeValue::Wanted,
        scryer_application::SavedFilterScope::Calendar => SavedFilterScopeValue::Calendar,
        scryer_application::SavedFilterScope::History => SavedFilterScopeValue::History,
        scryer_application::SavedFilterScope::Files => SavedFilterScopeValue::Files,
    }
}

pub(crate) fn from_saved_filter(filter: scryer_application::SavedFilter) -> SavedFilterPayload {
    SavedFilterPayload {
        id: ID::from(filter.id),
        scope: from_saved_filter_scope(filter.scope),
        name: filter.name,
        conditions: async_graphql::Json(filter.conditions),
        view: filter.view.map(async_graphql::Json),
        default_for: filter
            .default_for
            .into_iter()
            .map(from_saved_filter_scope)
            .collect(),
        created_at: filter.created_at,
        updated_at: filter.updated_at,
    }
}

pub(crate) fn dashboard_layout_from_input(
    input: SetMyDashboardLayoutInput,
) -> scryer_application::UiDashboardLayout {
    scryer_application::UiDashboardLayout {
        breakpoint: to_app_ui_dashboard_breakpoint(input.breakpoint),
        columns: input.columns,
        items: input
            .items
            .into_iter()
            .map(|item| scryer_application::UiDashboardLayoutItem {
                panel_id: item.panel_id,
                x: item.x,
                y: item.y,
                w: item.w,
                h: item.h,
                settings: item.settings.map(|settings| settings.0),
            })
            .collect(),
    }
}

pub(crate) fn ui_settings_update_from_input(
    input: SetMyUiSettingsInput,
    current: &scryer_application::UiSettings,
) -> scryer_application::UiSettingsUpdate {
    scryer_application::UiSettingsUpdate {
        theme: to_app_ui_theme(input.theme),
        palette: input
            .palette
            .map(to_app_ui_palette)
            .unwrap_or(current.palette),
        style: input.style.map(to_app_ui_style).unwrap_or(current.style),
        date_time_format: input
            .date_time_format
            .map(to_app_ui_date_time_format)
            .unwrap_or(current.date_time_format),
        highlight_color: input.highlight_color,
        secondary_color: input.secondary_color,
        high_contrast_mode: input.high_contrast_mode,
        reduce_motion: input.reduce_motion,
        hide_sponsor_button: input.hide_sponsor_button,
        discovery_grid_hide_owned: input
            .discovery_grid_hide_owned
            .unwrap_or(current.discovery_grid_hide_owned),
        discovery_grid_hide_requested: input
            .discovery_grid_hide_requested
            .unwrap_or(current.discovery_grid_hide_requested),
        discovery_hide_watched: input
            .discovery_hide_watched
            .unwrap_or(current.discovery_hide_watched),
        discovery_show_adult: input
            .discovery_show_adult
            .map(scryer_application::AdultOptIn::from_saved)
            .unwrap_or(current.discovery_show_adult),
        restore_last_catalog_filters: input
            .restore_last_catalog_filters
            .unwrap_or(current.restore_last_catalog_filters),
        density: to_app_ui_density(input.density),
        sidebar_mode: to_app_ui_sidebar_mode(input.sidebar_mode),
        default_landing_view: to_app_ui_default_landing_view(input.default_landing_view),
        hidden_facets: input
            .hidden_facets
            .map(|facets| facets.into_iter().map(to_app_ui_settings_facet).collect())
            .unwrap_or_else(|| current.hidden_facets.clone()),
        // An empty string clears the language; validation treats blank as cleared.
        language: input.language.map(Some),
        table_columns: input.table_columns.map(|columns| {
            columns
                .into_iter()
                .map(|column| scryer_application::UiTableColumnSetting {
                    device_class: column.device_class.map_or_default(to_app_ui_device_class),
                    facet: to_app_ui_settings_facet(column.facet),
                    table_view_mode: to_app_ui_table_view_mode(column.table_view_mode),
                    column_id: column.column_id,
                    column_order: column.column_order,
                    visible: column.visible,
                })
                .collect()
        }),
    }
}

pub(crate) fn catalog_view_update_from_input(
    input: SetMyCatalogViewInput,
) -> scryer_application::UiCatalogViewUpdate {
    let device_class = to_app_ui_device_class(input.device_class);
    let facet = to_app_ui_settings_facet(input.facet);
    scryer_application::UiCatalogViewUpdate {
        device_class,
        facet,
        view_mode: input.view_mode.map(to_app_ui_catalog_view_mode),
        sort: input.sort.map(|sort| scryer_application::UiCatalogSort {
            key: sort.key,
            direction: to_app_sort_direction(sort.direction),
        }),
        columns: input.columns.map(|columns| {
            columns
                .into_iter()
                .map(|column| scryer_application::UiTableColumnSetting {
                    device_class,
                    facet,
                    table_view_mode: to_app_ui_table_view_mode(column.table_view_mode),
                    column_id: column.column_id,
                    column_order: column.column_order,
                    visible: column.visible,
                })
                .collect()
        }),
    }
}

fn from_external_auth_runtime_settings(
    settings: scryer_application::ExternalAuthRuntimeSettings,
    effective_form_login_enabled: bool,
) -> ExternalAuthRuntimeSettingsPayload {
    ExternalAuthRuntimeSettingsPayload {
        login_providers: if effective_form_login_enabled {
            settings
                .login_providers
                .into_iter()
                .map(ExternalAccountProviderValue::from_domain)
                .collect()
        } else {
            Vec::new()
        },
        linking_providers: settings
            .linking_providers
            .into_iter()
            .map(ExternalAccountProviderValue::from_domain)
            .collect(),
        connections: settings
            .connections
            .into_iter()
            .map(|connection| ExternalAuthRuntimeConnectionPayload {
                id: connection.id.into(),
                provider: ExternalAccountProviderValue::from_domain(connection.provider),
                display_name: connection.display_name,
                login_enabled: effective_form_login_enabled && connection.login_enabled,
                linking_enabled: connection.linking_enabled,
                emby_connect_enabled: connection.emby_connect_enabled,
            })
            .collect(),
    }
}

fn from_auth_runtime_state(
    auth_runtime: &AuthRuntimeStateSnapshot,
    security_settings: scryer_application::SecuritySettings,
    default_persist_session: bool,
) -> AuthRuntimeStatePayload {
    AuthRuntimeStatePayload {
        initial_authentication_stage: None,
        initial_authentication_code_required: false,
        bind_editable: false,
        bind_pinned_by: None,
        password_min_length: security_settings.password_min_length,
        effective_form_login_enabled: auth_runtime.effective_form_login_enabled,
        skip_login_for_local_ips: auth_runtime.skip_login_for_local_ips,
        passkey_enabled: auth_runtime.passkey_enabled,
        default_persist_session,
        env_override_active: auth_runtime.env_override_active,
        mfa_require_password_login: auth_runtime.effective_form_login_enabled
            && security_settings.mfa_require_password_login,
        mfa_require_config_step_up: auth_runtime.effective_form_login_enabled
            && security_settings.mfa_require_config_step_up,
        mfa_require_jellyfin_login: auth_runtime.effective_form_login_enabled
            && security_settings.totp_require_jellyfin_login,
        mfa_require_emby_login: auth_runtime.effective_form_login_enabled
            && security_settings.totp_require_emby_login,
        totp_require_jellyfin_login: auth_runtime.effective_form_login_enabled
            && security_settings.totp_require_jellyfin_login,
        totp_require_emby_login: auth_runtime.effective_form_login_enabled
            && security_settings.totp_require_emby_login,
    }
}

fn from_passkey_summary(summary: scryer_application::PasskeySummary) -> PasskeySummaryPayload {
    PasskeySummaryPayload {
        id: summary.id.into(),
        friendly_name: summary.friendly_name,
        created_at: parse_required_datetime(&summary.created_at, "passkey created_at"),
        last_used_at: parse_optional_datetime(summary.last_used_at, "passkey last_used_at"),
    }
}

fn from_totp_status(status: scryer_application::TotpStatus) -> TotpStatusPayload {
    TotpStatusPayload {
        enabled: status.enabled,
        created_at: parse_optional_datetime(status.created_at, "TOTP created_at"),
        last_used_at: parse_optional_datetime(status.last_used_at, "TOTP last_used_at"),
        recovery_codes_remaining: status.recovery_codes_remaining,
    }
}

fn from_delay_profile(profile: scryer_application::DelayProfile) -> DelayProfilePayload {
    // A profile limited to facets this build does not know applies to none, so
    // it is shown as off: its facet list reads as empty here.
    let enabled = profile.is_effective();
    let facets_unreadable = profile.facets_unreadable();
    DelayProfilePayload {
        id: profile.id.into(),
        name: profile.name,
        usenet_delay_minutes: profile.usenet_delay_minutes as i32,
        torrent_delay_minutes: profile.torrent_delay_minutes as i32,
        enable_usenet: profile.enable_usenet,
        enable_torrent: profile.enable_torrent,
        preferred_protocol: DelayProfilePreferredProtocolValue::from_application(
            profile.preferred_protocol,
        ),
        min_age_minutes: profile.min_age_minutes as i32,
        bypass_score_threshold: profile.bypass_score_threshold,
        bypass_if_highest_quality: profile.bypass_if_highest_quality,
        applies_to_facets: profile
            .applies_to_facets
            .known()
            .cloned()
            .map(MediaFacetValue::from_domain)
            .collect(),
        facets_unreadable,
        tags: profile.tags,
        library_ids: profile.library_ids.into_iter().map(ID::from).collect(),
        priority: profile.priority,
        enabled,
    }
}

/// Counts cross a `u64` application boundary and a signed GraphQL one. Nothing
/// here can plausibly exceed `i32::MAX`, and saturating beats wrapping a title
/// count into a negative number on the one pathological catalog that could.
fn title_tag_count(value: u64) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

pub(crate) fn from_title_tag_definition(
    definition: scryer_domain::TitleTagDefinition,
    title_count: u64,
    series_movie_count: u64,
) -> TitleTagDefinitionPayload {
    TitleTagDefinitionPayload {
        id: definition.id.into(),
        label: definition.label,
        description: definition.description,
        title_count: title_tag_count(title_count),
        series_movie_count: title_tag_count(series_movie_count),
        created_at: definition.created_at,
        updated_at: definition.updated_at,
    }
}

pub(crate) fn from_title_tag_summary(
    summary: scryer_application::TitleTagDefinitionSummary,
) -> TitleTagDefinitionPayload {
    from_title_tag_definition(
        summary.definition,
        summary.title_count,
        summary.series_movie_count,
    )
}

pub(crate) fn from_title_tag_rewrite_counts(
    counts: scryer_application::TitleTagRewriteCounts,
) -> TitleTagRewriteCountsPayload {
    TitleTagRewriteCountsPayload {
        titles: title_tag_count(counts.titles),
        series_movies: title_tag_count(counts.series_movies),
        delay_profiles: title_tag_count(counts.delay_profiles),
        lifecycle_rule_sets: title_tag_count(counts.lifecycle_rule_sets),
        release_rule_sets: title_tag_count(counts.release_rule_sets),
        managed_tag_filters: title_tag_count(counts.managed_tag_filters),
        request_rule_sets: title_tag_count(counts.request_rule_sets),
    }
}

#[allow(clippy::too_many_arguments)]
#[Object]
impl SettingsQueries {
    /// Returns the current subtitle settings available to the authenticated actor.
    async fn subtitle_settings(&self, ctx: &Context<'_>) -> GqlResult<SubtitleSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_subtitle_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_subtitle_settings(settings))
    }

    /// The installed plugins that make text subtitles from image subtitles.
    async fn subtitle_ocr_generators(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<SubtitleOcrGeneratorPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let generators = app
            .list_subtitle_ocr_generators(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(generators
            .into_iter()
            .map(SubtitleOcrGeneratorPayload::from_app)
            .collect())
    }

    /// Returns acquisition thresholds and polling settings for the authenticated actor.
    async fn acquisition_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<AcquisitionSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_acquisition_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        let movie_availability = app
            .get_movie_availability_facet_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_acquisition_settings(settings, movie_availability))
    }

    /// Returns system settings, effective image-cache limits, and trusted plugin certificates.
    async fn general_settings(&self, ctx: &Context<'_>) -> GqlResult<GeneralSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_general_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_general_settings(settings))
    }

    /// Returns the recycle-bin settings and the bin locations they resolve to.
    async fn recycle_bin_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<RecycleBinSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_recycle_bin_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_recycle_bin_settings(settings))
    }

    /// Returns the verification depth applied to download-client completed-download copies and to location operations (library moves, root changes, consolidations).
    async fn verification_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<VerificationSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_verification_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_verification_settings(settings))
    }

    /// Returns whether the scheduled plugin catalog refresh installs official patch updates automatically.
    async fn plugin_auto_update_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<PluginAutoUpdateSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_plugin_auto_update_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_plugin_auto_update_settings(settings))
    }

    /// Returns auto-backup scheduling metadata without exposing the backup key.
    async fn auto_backup_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<AutoBackupSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_auto_backup_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_auto_backup_settings(settings))
    }

    /// Returns configured, default, and effective backup paths.
    async fn backup_settings(&self, ctx: &Context<'_>) -> GqlResult<BackupSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_backup_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_backup_settings(settings))
    }

    /// Returns the current UI settings for the authenticated actor.
    async fn my_ui_settings(&self, ctx: &Context<'_>) -> GqlResult<UiSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app.get_my_ui_settings(&actor).await.map_err(to_gql_error)?;
        Ok(from_ui_settings(settings))
    }

    /// Returns the authenticated user's saved filters, ordered by name. Every saved filter applies on every page that filters titles.
    async fn my_saved_filters(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Only the filters saved on this page; omitted returns every saved filter."
        )]
        scope: Option<SavedFilterScopeValue>,
    ) -> GqlResult<Vec<SavedFilterPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let filters = app
            .list_my_saved_filters(&actor, scope.map(to_app_saved_filter_scope))
            .await
            .map_err(to_gql_error)?;
        Ok(filters.into_iter().map(from_saved_filter).collect())
    }

    /// Returns saved security settings together with effective and environment-overridden login state.
    async fn security_settings(&self, ctx: &Context<'_>) -> GqlResult<SecuritySettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let settings = app
            .get_security_settings(&actor)
            .await
            .map_err(to_gql_error)?;

        Ok(from_security_settings(settings, &auth_runtime.snapshot()))
    }

    /// Lists managed and administrator-created OAuth applications.
    async fn oauth_client_registrations(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<OAuthClientRegistrationPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_oauth_client_registrations(&actor)
            .await
            .map(|clients| {
                clients
                    .into_iter()
                    .map(from_oauth_client_registration)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Resolves the display name for an OAuth authorization request after validating its callback URL.
    async fn oauth_authorization_client(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "OAuth client identifier from the authorization request.")]
        client_id: String,
        #[graphql(desc = "Redirect URI from the authorization request.")] redirect_uri: String,
        #[graphql(desc = "Requested OAuth scopes, validated and canonicalized before display.")]
        scope: Option<String>,
    ) -> GqlResult<OAuthAuthorizationClientPayload> {
        let app = app_from_ctx(ctx)?;
        let form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        let client = app
            .validate_oauth_redirect_uri(&client_id, &redirect_uri)
            .await
            .map_err(to_gql_error)?;
        let scope = app
            .effective_oauth_authorization_scope(
                &client_id,
                &redirect_uri,
                scope.as_deref(),
                form_login_enabled,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(OAuthAuthorizationClientPayload {
            client_id: client.client_id,
            display_name: client.name,
            scope,
        })
    }

    /// Returns effective external-auth providers and connections, hiding login capability when form login is disabled.
    async fn external_auth_runtime_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<ExternalAuthRuntimeSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let effective_form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        app.get_external_auth_runtime_settings()
            .await
            .map(|settings| {
                from_external_auth_runtime_settings(settings, effective_form_login_enabled)
            })
            .map_err(to_gql_error)
    }

    /// Lists media-server connections, optionally restricted to one provider.
    async fn media_server_connections(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Optional provider filter; omit or pass null to list every connection.")]
        provider: Option<MediaServerProviderValue>,
    ) -> GqlResult<Vec<MediaServerConnectionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let connections = app
            .list_media_server_connections(
                &actor,
                provider.map(MediaServerProviderValue::into_domain),
            )
            .await
            .map_err(to_gql_error)?;
        // A store that cannot read the sweep state answers with none, so
        // `watchSignalSync` is null rather than the whole listing failing.
        let mut states = app
            .list_media_server_signal_sync_states(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(|status| (status.state.connection_id.clone(), status))
            .collect::<std::collections::HashMap<_, _>>();
        Ok(connections
            .into_iter()
            .map(|connection| {
                let state = states.remove(&connection.id);
                let mut payload = from_media_server_connection(connection);
                payload.watch_signal_sync = state.map(from_media_server_signal_sync_state);
                payload
            })
            .collect())
    }

    /// Lists users from the media-server connection identified by `connection_id`.
    async fn jellyfin_server_users(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the Jellyfin media-server connection to query.")] connection_id: ID,
        #[graphql(desc = "Optional user-name search; omit or pass null for no text filter.")]
        search: Option<String>,
    ) -> GqlResult<Vec<JellyfinServerUserPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_jellyfin_server_users(&actor, connection_id.as_ref(), search.as_deref())
            .await
            .map(|users| users.into_iter().map(from_jellyfin_server_user).collect())
            .map_err(to_gql_error)
    }

    /// Lists the accounts a Jellyfin or Emby connection's server knows, read
    /// with the connection's stored API key, so a user linking theirs can pick
    /// it instead of typing it. Requires the permission that manages
    /// media-server connections. Picking an account proves nothing; linking
    /// still signs in as it.
    async fn media_server_connection_accounts(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the Jellyfin or Emby media-server connection to list.")]
        connection_id: ID,
    ) -> GqlResult<Vec<MediaServerConnectionAccountPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let include_linked = ctx.look_ahead().field("linked").exists();
        app.list_media_server_connection_accounts(&actor, connection_id.as_ref(), include_linked)
            .await
            .map(|accounts| {
                accounts
                    .into_iter()
                    .map(from_media_server_connection_account)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Lists grouped media-server users, optionally filtered by search text.
    async fn media_server_users(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Optional user search; omit or pass null to return all groups.")]
        search: Option<String>,
    ) -> GqlResult<Vec<MediaServerUserGroupPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_media_server_users(&actor, search.as_deref())
            .await
            .map(|groups| {
                groups
                    .into_iter()
                    .map(from_media_server_user_group)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Returns effective authentication and MFA requirements after runtime overrides are applied.
    async fn auth_runtime_state(&self, ctx: &Context<'_>) -> GqlResult<AuthRuntimeStatePayload> {
        let app = app_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let security_settings = app.security_settings().await.map_err(to_gql_error)?;
        let setup = app
            .initial_authentication_state()
            .await
            .map_err(to_gql_error)?;
        let mut payload = from_auth_runtime_state(
            &auth_runtime.snapshot(),
            security_settings,
            default_persist_session_from_ctx(ctx),
        );
        payload.initial_authentication_stage = setup.as_ref().map(|state| state.stage().to_owned());
        let choice_pending = matches!(
            setup,
            Some(scryer_application::initial_auth::SetupState::Choice)
        );
        payload.initial_authentication_code_required =
            choice_pending && auth_runtime.initial_authentication.code_required();
        if choice_pending {
            let bind = app.public_url_runtime().addressing().bind.clone();
            payload.bind_editable = bind.editable();
            payload.bind_pinned_by = bind.pinned_by.map(BindPinValue::from_application);
        }
        Ok(payload)
    }

    /// Lists the authenticated actor's passkey summaries without credential material.
    async fn my_passkeys(&self, ctx: &Context<'_>) -> GqlResult<Vec<PasskeySummaryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        app.list_my_passkeys(&actor, auth_runtime.snapshot().effective_form_login_enabled)
            .await
            .map(|passkeys| passkeys.into_iter().map(from_passkey_summary).collect())
            .map_err(to_gql_error)
    }

    /// Returns TOTP status and recovery-code count without exposing the shared secret or codes.
    async fn my_totp(&self, ctx: &Context<'_>) -> GqlResult<TotpStatusPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.totp_status(&actor)
            .await
            .map(from_totp_status)
            .map_err(to_gql_error)
    }

    /// Lists OAuth grants authorized by the authenticated actor without client secrets.
    async fn my_oauth_apps(&self, ctx: &Context<'_>) -> GqlResult<Vec<OAuthConnectedAppPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_oauth_connected_apps(&actor)
            .await
            .map(|apps| apps.into_iter().map(from_oauth_connected_app).collect())
            .map_err(to_gql_error)
    }

    /// Lists the interactive actor's API keys without returning their secrets.
    async fn my_api_keys(&self, ctx: &Context<'_>) -> GqlResult<Vec<ApiKeyPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = api_key_management_actor_from_ctx(ctx)?;
        let owner_username = actor.username.clone();
        app.list_api_keys(&actor)
            .await
            .map(|keys| {
                keys.into_iter()
                    .map(|key| from_api_key(key, &owner_username))
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Whether the interactive actor may create API keys under the active security policy.
    async fn can_create_my_api_keys(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = api_key_management_actor_from_ctx(ctx)?;
        app.can_create_api_key(&actor).await.map_err(to_gql_error)
    }

    /// Lists delay profiles with minute-based delays and their media-facet assignments.
    async fn delay_profiles(&self, ctx: &Context<'_>) -> GqlResult<Vec<DelayProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let profiles = app.get_delay_profiles(&actor).await.map_err(to_gql_error)?;
        Ok(profiles.into_iter().map(from_delay_profile).collect())
    }

    /// Lists every administrator-defined title tag with the number of titles carrying it.
    ///
    /// Readable by any authenticated caller: the tag picker and the catalog
    /// filter both need the vocabulary, and the vocabulary says nothing about
    /// any particular title.
    async fn title_tag_definitions(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<TitleTagDefinitionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.title_tag_definitions(&actor)
            .await
            .map(|definitions| {
                definitions
                    .into_iter()
                    .map(from_title_tag_summary)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Returns media settings for the requested content scope.
    async fn media_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Content scope whose media settings should be returned.")]
        scope: ContentScopeValue,
    ) -> GqlResult<MediaSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_media_settings(&actor, scope.into_media_facet())
            .await
            .map(|settings| from_media_settings(scope, settings))
            .map_err(to_gql_error)
    }

    /// Returns the configured movie, series, and anime library paths.
    async fn library_paths(&self, ctx: &Context<'_>) -> GqlResult<LibraryPathsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_library_paths(&actor)
            .await
            .map(from_library_paths_settings)
            .map_err(to_gql_error)
    }

    /// Returns service TLS configuration and related settings.
    async fn service_settings(&self, ctx: &Context<'_>) -> GqlResult<ServiceSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_service_settings(&actor)
            .await
            .map(from_service_settings)
            .map_err(to_gql_error)
    }

    /// Previews saving a public URL, or clearing it, without saving: the
    /// stored form, any refusal, and the effect on passkeys after the next
    /// restart.
    async fn public_url_change_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Proposed public URL; omit it and set reset to preview clearing.")]
        public_url: Option<String>,
        #[graphql(desc = "Preview clearing the saved public URL.")] reset: Option<bool>,
    ) -> GqlResult<PublicUrlChangePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.preview_public_url_change(&actor, public_url.as_deref(), reset.unwrap_or(false))
            .await
            .map(from_public_url_change_preview)
            .map_err(to_gql_error)
    }

    /// Returns quality profiles and the current global and facet selections.
    async fn quality_profile_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<QualityProfileSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_quality_profile_settings(&actor)
            .await
            .map(from_quality_profile_settings)
            .map_err(to_gql_error)
    }

    /// Returns download-client routing entries for a content scope.
    async fn download_client_routing(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Content scope whose download-client routing should be returned.")]
        scope: ContentScopeValue,
    ) -> GqlResult<Vec<DownloadClientRoutingEntryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_download_client_routing(&actor, scope.as_scope_id())
            .await
            .map(|entries| {
                entries
                    .into_iter()
                    .map(from_download_client_routing_entry)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Returns indexer routing entries for a content scope.
    async fn indexer_routing(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Content scope whose indexer routing should be returned.")]
        scope: ContentScopeValue,
    ) -> GqlResult<Vec<IndexerRoutingEntryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_indexer_routing(&actor, scope.as_scope_id())
            .await
            .map(|entries| {
                entries
                    .into_iter()
                    .map(from_indexer_routing_entry)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Lists indexer configurations and current query statistics, optionally filtered by provider type.
    async fn indexers(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Optional provider-type filter; omit or pass null to list every indexer."
        )]
        provider_type: Option<String>,
    ) -> GqlResult<Vec<IndexerConfigPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let configs = app
            .list_indexer_configs(&actor, provider_type)
            .await
            .map_err(to_gql_error)?;
        let stats = app
            .indexer_query_stats(&actor)
            .await
            .map_err(to_gql_error)?;
        let mut payloads = Vec::with_capacity(configs.len());
        for config in configs {
            let config_fields = app.indexer_config_fields_for_config(&config).await;
            payloads.push(from_indexer_config_with_fields(config, &config_fields));
        }
        for payload in &mut payloads {
            if let Some(s) = stats.iter().find(|s| s.indexer_id == payload.id.as_ref()) {
                payload.last_query_at =
                    parse_optional_datetime(s.last_query_at.clone(), "indexer stats last_query_at");
            }
        }
        Ok(payloads)
    }

    /// Lists configured torrent seeding profiles.
    async fn seeding_profiles(&self, ctx: &Context<'_>) -> GqlResult<Vec<SeedingProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .list_seeding_profiles(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(from_seeding_profile)
            .collect())
    }

    /// Returns the seeding profile applied when nothing more specific matches.
    async fn default_seeding_profile(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<DefaultSeedingProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(DefaultSeedingProfilePayload {
            seeding_profile_id: app
                .get_default_seeding_profile_id(&actor)
                .await
                .map_err(to_gql_error)?
                .map(Into::into),
            minimum_seeders_floor: app
                .get_minimum_seeders_floor(&actor)
                .await
                .map_err(to_gql_error)?,
        })
    }

    /// Returns compatible download clients and indexers for routing configuration.
    async fn indexer_download_client_mapping_catalog(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<IndexerDownloadClientMappingCatalogPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let catalog = app
            .get_indexer_download_client_mapping_catalog(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(IndexerDownloadClientMappingCatalogPayload {
            clients: catalog
                .clients
                .into_iter()
                .map(|client| IndexerDownloadClientMappingClientPayload {
                    id: client.id.into(),
                    name: client.name,
                    client_type: client.client_type,
                    is_enabled: client.is_enabled,
                    health_status: client.health_status,
                })
                .collect(),
            indexers: catalog
                .indexers
                .into_iter()
                .map(|indexer| IndexerDownloadClientMappingIndexerPayload {
                    id: indexer.id.into(),
                    name: indexer.name,
                    download_client_id: indexer.download_client_id.map(Into::into),
                    protocol_families: indexer.protocol_families,
                    supports_mapping: indexer.supports_mapping,
                    compatible_client_ids: indexer
                        .compatible_client_ids
                        .into_iter()
                        .map(Into::into)
                        .collect(),
                })
                .collect(),
            provider_compatibility: catalog
                .provider_compatibility
                .into_iter()
                .map(
                    |provider| IndexerDownloadClientProviderCompatibilityPayload {
                        provider_type: provider.provider_type,
                        protocol_families: provider.protocol_families,
                        supports_mapping: provider.supports_mapping,
                        compatible_client_ids: provider
                            .compatible_client_ids
                            .into_iter()
                            .map(Into::into)
                            .collect(),
                    },
                )
                .collect(),
        })
    }

    /// Lists configured proxy settings.
    async fn proxy_configs(&self, ctx: &Context<'_>) -> GqlResult<Vec<ProxyConfigPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_proxy_configs(&actor)
            .await
            .map(|configs| configs.into_iter().map(from_proxy_config).collect())
            .map_err(to_gql_error)
    }

    /// Lists root folders for a media facet.
    async fn root_folders(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media facet whose root folders should be returned.")]
        facet: MediaFacetValue,
    ) -> GqlResult<Vec<RootFolderPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let media_facet = facet.into_domain();
        let entries = app
            .visible_root_folders_for_facet(&actor, &media_facet)
            .await
            .map_err(to_gql_error)?;
        Ok(entries
            .into_iter()
            .map(|e| RootFolderPayload {
                path: e.path,
                is_default: e.is_default,
            })
            .collect())
    }

    /// Lists download-client configurations with provider field metadata and redacted secrets.
    async fn download_client_configs(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<DownloadClientConfigPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let configs = app
            .list_download_client_configs(&actor, None)
            .await
            .map_err(to_gql_error)?;
        let field_map = app
            .available_download_client_provider_types()
            .into_iter()
            .map(|(provider_type, _, fields, _)| (provider_type, fields))
            .collect::<std::collections::HashMap<_, _>>();
        let statuses = app
            .list_download_client_statuses(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(configs
            .into_iter()
            .map(|config| {
                let fields = field_map
                    .get(config.client_type.as_str())
                    .map_or_default(Vec::as_slice);
                let status = statuses.get(config.id.as_str());
                from_download_client_config_with_fields(config, fields, status)
            })
            .collect())
    }

    /// Lists subtitle language profiles, the default first, with the
    /// libraries that name each. Needs the catalog-settings permission or the
    /// manage-subtitles permission on a library.
    async fn subtitle_language_profiles(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<SubtitleLanguageProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .list_subtitle_profiles(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(|listing| {
                SubtitleLanguageProfilePayload::from_profile(listing.profile, listing.library_ids)
            })
            .collect())
    }

    /// The subtitle language profile a title names, and the one it uses.
    async fn title_subtitle_language_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title to read.")] title_id: ID,
    ) -> GqlResult<TitleSubtitleProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let profile = app
            .title_subtitle_profile(&actor, title_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(TitleSubtitleProfilePayload {
            title_id,
            assigned_profile_id: profile.assigned_profile_id.map(ID::from),
            effective_profile_id: ID::from(profile.effective_profile_id),
        })
    }

    /// One page of the monitored files that miss a wanted subtitle language,
    /// in the libraries the viewer may manage subtitles in: by library, then
    /// title, then file.
    async fn subtitle_missing_files(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Keep files of these facets; null or empty keeps every facet.")]
        facets: Option<Vec<MediaFacetValue>>,
        #[graphql(desc = "Keep files of these libraries; null or empty keeps every library.")]
        library_ids: Option<Vec<ID>>,
        #[graphql(
            default,
            desc = "Keep files by their image subtitle OCR state; defaults to ANY."
        )]
        ocr_state: SubtitleMissingOcrFilterValue,
        #[graphql(desc = "The cursor of the page to read; null reads the first page.")]
        after: Option<String>,
        #[graphql(default = 50, desc = "Files to return, 1 to 200; defaults to 50.")] limit: i32,
    ) -> GqlResult<SubtitleMissingFilesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let facets = facets
            .unwrap_or_default()
            .into_iter()
            .map(MediaFacetValue::into_domain)
            .collect::<Vec<_>>();
        let library_ids = library_ids
            .unwrap_or_default()
            .into_iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>();
        // The libraries and the viewer's permissions are read once for the
        // page and its count.
        let libraries = app
            .subtitle_managed_library_ids(&actor, &facets, &library_ids)
            .await
            .map_err(to_gql_error)?;
        let ocr = ocr_state.into_application();
        let page = app
            .list_subtitle_missing_page_in(&libraries, ocr, after.as_deref(), limit.max(1) as usize)
            .await
            .map_err(to_gql_error)?;
        let total_count = if ctx.look_ahead().field("totalCount").exists() {
            Some(
                app.count_subtitle_missing_in(&libraries, ocr)
                    .await
                    .map_err(to_gql_error)?,
            )
        } else {
            None
        };
        let now = Utc::now();
        let items = page
            .rows
            .into_iter()
            // The store pages and counts only rows whose facet can be read.
            .filter_map(|entry| {
                let row = entry.row;
                let facet = scryer_domain::MediaFacet::from_stored(&row.facet).ok()?;
                let waiting = row.due_at > now;
                Some(SubtitleMissingFilePayload {
                    media_file_id: ID::from(row.media_file_id),
                    title_id: ID::from(row.title_id),
                    title_name: entry.title_name,
                    library_id: ID::from(row.library_id),
                    facet: MediaFacetValue::from_domain(facet),
                    file_name: std::path::Path::new(&entry.file_path)
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    missing: row.missing.into_iter().map(Into::into).collect(),
                    state: if waiting {
                        SubtitleMissingStateValue::NothingFound
                    } else {
                        SubtitleMissingStateValue::SearchDue
                    },
                    next_search_at: waiting.then_some(row.due_at),
                    ocr_state: row.ocr_state.map(Into::into),
                    ocr_failure_reason: row.ocr_failure_reason,
                })
            })
            .collect();
        Ok(SubtitleMissingFilesPayload {
            items,
            next_cursor: page.next_cursor,
            total_count,
        })
    }

    /// Lists subtitle-provider configurations, optionally filtered by provider type.
    async fn subtitle_provider_configs(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Optional provider-type filter; matching is case-insensitive and null returns all providers."
        )]
        provider_type: Option<String>,
    ) -> GqlResult<Vec<SubtitleProviderConfigPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let configs = app
            .list_subtitle_provider_configs(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(configs
            .into_iter()
            .filter(|config| {
                provider_type.as_ref().is_none_or(|provider_type| {
                    config.provider_type.eq_ignore_ascii_case(provider_type)
                })
            })
            .map(|config| {
                let config_fields = app.subtitle_provider_config_fields(&config.provider_type);
                from_subtitle_provider_config(config, &config_fields)
            })
            .collect())
    }

    /// Lists groups by name with member counts. Needs Manage Users or Manage Permissions.
    async fn permission_groups(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Most groups to return; defaults to and is capped at 200.")] limit: Option<
            i32,
        >,
        #[graphql(desc = "Groups to skip before the page starts.")] offset: Option<i32>,
    ) -> GqlResult<PermissionGroupPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let selection = ctx.look_ahead();
        let groups = selection.field("groups");
        let parts = scryer_application::GroupListParts {
            total: selection.field("total").exists(),
            member_counts: groups.field("memberCount").exists(),
            library_rows: groups.field("group").field("libraryPermissions").exists(),
        };
        let page = app
            .list_permission_groups(
                &actor,
                limit.map(|limit| limit.max(1) as usize),
                offset.unwrap_or(0).max(0) as usize,
                parts,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(scryer_interface_media::mappers::from_permission_group_page(
            page,
        ))
    }

    /// Reads one group. Needs Manage Users or Manage Permissions.
    async fn permission_group(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the group.")] id: ID,
    ) -> GqlResult<PermissionGroupPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let group = app
            .get_permission_group(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(scryer_interface_media::mappers::from_permission_group(
            group,
        ))
    }

    /// Lists a group's members by username, with where each membership comes from. Needs Manage Users or Manage Permissions.
    async fn permission_group_members(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the group.")] group_id: ID,
        #[graphql(desc = "Most members to return; defaults to and is capped at 200.")]
        limit: Option<i32>,
        #[graphql(desc = "Members to skip before the page starts.")] offset: Option<i32>,
    ) -> GqlResult<PermissionGroupMemberPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let page = app
            .list_permission_group_members(
                &actor,
                group_id.as_str(),
                limit.map(|limit| limit.max(1) as usize),
                offset.unwrap_or(0).max(0) as usize,
                scryer_application::MemberListParts {
                    total: ctx.look_ahead().field("total").exists(),
                    sources: ctx.look_ahead().field("members").field("sources").exists(),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(scryer_interface_media::mappers::from_permission_group_member_page(page))
    }

    /// Lists users with authorization and authentication-factor status, excluding secret values.
    async fn users(&self, ctx: &Context<'_>) -> GqlResult<Vec<UserPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let users = app.list_users(&actor).await.map_err(to_gql_error)?;
        let users = app
            .attach_users_authorization(users)
            .await
            .map_err(to_gql_error)?;
        let user_ids: Vec<String> = users.iter().map(|user| user.id.clone()).collect();
        let statuses = app
            .users_auth_factor_status(&user_ids)
            .await
            .map_err(to_gql_error)?;
        Ok(users
            .into_iter()
            .map(|user| {
                let auth_factor_status = statuses.get(&user.id).cloned().unwrap_or_default();
                from_user_with_auth_factor_status(user, auth_factor_status)
            })
            .collect())
    }
}
