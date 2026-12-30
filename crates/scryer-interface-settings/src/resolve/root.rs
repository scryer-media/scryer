use crate::*;
use graphql_turbo::ID;
use scryer_interface_core::AuthRuntimeStateSnapshot;
use scryer_interface_media::types::*;

pub(crate) fn from_subtitle_settings(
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

pub(crate) fn from_recycle_bin_settings(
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

pub(crate) fn from_verification_depth(
    depth: scryer_application::VerificationDepth,
) -> VerificationDepthValue {
    match depth {
        scryer_application::VerificationDepth::Full => VerificationDepthValue::Full,
        scryer_application::VerificationDepth::Quick => VerificationDepthValue::Quick,
    }
}

pub(crate) fn to_verification_depth(
    value: VerificationDepthValue,
) -> scryer_application::VerificationDepth {
    match value {
        VerificationDepthValue::Full => scryer_application::VerificationDepth::Full,
        VerificationDepthValue::Quick => scryer_application::VerificationDepth::Quick,
    }
}

pub(crate) fn from_verification_settings(
    settings: scryer_application::VerificationSettings,
) -> VerificationSettingsPayload {
    VerificationSettingsPayload {
        depth: from_verification_depth(settings.depth),
    }
}

pub(crate) fn from_plugin_auto_update_settings(
    settings: scryer_application::PluginAutoUpdateSettings,
) -> PluginAutoUpdateSettingsPayload {
    PluginAutoUpdateSettingsPayload {
        enabled: settings.enabled,
    }
}

pub(crate) fn from_oauth_connected_app(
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

pub(crate) fn from_oauth_client_registration(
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

pub(crate) fn from_oauth_client_kind(
    kind: scryer_application::OAuthClientKind,
) -> OAuthClientKindValue {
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

pub(crate) fn from_acquisition_settings(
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

pub(crate) fn from_general_settings(
    settings: scryer_application::GeneralSettings,
) -> GeneralSettingsPayload {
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
        local_network_announce_enabled: settings.local_network_announce_enabled,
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

pub(crate) fn from_auto_backup_settings(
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

pub(crate) fn from_backup_settings(
    settings: scryer_application::BackupSettings,
) -> BackupSettingsPayload {
    BackupSettingsPayload {
        custom_backup_path: settings.custom_backup_path,
        default_backup_path: settings.default_backup_path,
        effective_backup_path: settings.effective_backup_path,
    }
}

pub(crate) fn from_security_settings(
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

pub(crate) fn from_ui_theme(theme: scryer_application::UiTheme) -> UiThemeValue {
    match theme {
        scryer_application::UiTheme::Light => UiThemeValue::Light,
        scryer_application::UiTheme::Dark => UiThemeValue::Dark,
        scryer_application::UiTheme::System => UiThemeValue::System,
    }
}

pub(crate) fn to_app_ui_theme(theme: UiThemeValue) -> scryer_application::UiTheme {
    match theme {
        UiThemeValue::Light => scryer_application::UiTheme::Light,
        UiThemeValue::Dark => scryer_application::UiTheme::Dark,
        UiThemeValue::System => scryer_application::UiTheme::System,
    }
}

pub(crate) fn from_ui_date_time_format(
    format: scryer_application::UiDateTimeFormat,
) -> UiDateTimeFormatValue {
    match format {
        scryer_application::UiDateTimeFormat::Locale => UiDateTimeFormatValue::Locale,
        scryer_application::UiDateTimeFormat::Iso24h => UiDateTimeFormatValue::Iso24h,
    }
}

pub(crate) fn to_app_ui_date_time_format(
    format: UiDateTimeFormatValue,
) -> scryer_application::UiDateTimeFormat {
    match format {
        UiDateTimeFormatValue::Locale => scryer_application::UiDateTimeFormat::Locale,
        UiDateTimeFormatValue::Iso24h => scryer_application::UiDateTimeFormat::Iso24h,
    }
}

pub(crate) fn from_ui_density(density: scryer_application::UiDensity) -> UiDensityValue {
    match density {
        scryer_application::UiDensity::Compact => UiDensityValue::Compact,
        scryer_application::UiDensity::Comfortable => UiDensityValue::Comfortable,
    }
}

pub(crate) fn to_app_ui_density(density: UiDensityValue) -> scryer_application::UiDensity {
    match density {
        UiDensityValue::Compact => scryer_application::UiDensity::Compact,
        UiDensityValue::Comfortable => scryer_application::UiDensity::Comfortable,
    }
}

pub(crate) fn from_ui_sidebar_mode(mode: scryer_application::UiSidebarMode) -> UiSidebarModeValue {
    match mode {
        scryer_application::UiSidebarMode::Collapsed => UiSidebarModeValue::Collapsed,
        scryer_application::UiSidebarMode::Expanded => UiSidebarModeValue::Expanded,
    }
}

pub(crate) fn to_app_ui_sidebar_mode(
    mode: UiSidebarModeValue,
) -> scryer_application::UiSidebarMode {
    match mode {
        UiSidebarModeValue::Collapsed => scryer_application::UiSidebarMode::Collapsed,
        UiSidebarModeValue::Expanded => scryer_application::UiSidebarMode::Expanded,
    }
}

pub(crate) fn from_ui_default_landing_view(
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

pub(crate) fn to_app_ui_default_landing_view(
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

pub(crate) fn from_ui_settings_facet(
    facet: scryer_application::UiSettingsFacet,
) -> UiSettingsFacetValue {
    match facet {
        scryer_application::UiSettingsFacet::Movies => UiSettingsFacetValue::Movies,
        scryer_application::UiSettingsFacet::Series => UiSettingsFacetValue::Series,
        scryer_application::UiSettingsFacet::Anime => UiSettingsFacetValue::Anime,
    }
}

pub(crate) fn to_app_ui_settings_facet(
    facet: UiSettingsFacetValue,
) -> scryer_application::UiSettingsFacet {
    match facet {
        UiSettingsFacetValue::Movies => scryer_application::UiSettingsFacet::Movies,
        UiSettingsFacetValue::Series => scryer_application::UiSettingsFacet::Series,
        UiSettingsFacetValue::Anime => scryer_application::UiSettingsFacet::Anime,
    }
}

pub(crate) fn from_ui_table_view_mode(
    mode: scryer_application::UiTableViewMode,
) -> UiTableViewModeValue {
    match mode {
        scryer_application::UiTableViewMode::Compact => UiTableViewModeValue::Compact,
        scryer_application::UiTableViewMode::PosterTable => UiTableViewModeValue::PosterTable,
    }
}

pub(crate) fn to_app_ui_table_view_mode(
    mode: UiTableViewModeValue,
) -> scryer_application::UiTableViewMode {
    match mode {
        UiTableViewModeValue::Compact => scryer_application::UiTableViewMode::Compact,
        UiTableViewModeValue::PosterTable => scryer_application::UiTableViewMode::PosterTable,
    }
}

pub(crate) fn from_ui_device_class(
    device_class: scryer_application::UiDeviceClass,
) -> UiDeviceClassValue {
    match device_class {
        scryer_application::UiDeviceClass::Desktop => UiDeviceClassValue::Desktop,
        scryer_application::UiDeviceClass::Mobile => UiDeviceClassValue::Mobile,
    }
}

pub(crate) fn to_app_ui_device_class(
    device_class: UiDeviceClassValue,
) -> scryer_application::UiDeviceClass {
    match device_class {
        UiDeviceClassValue::Desktop => scryer_application::UiDeviceClass::Desktop,
        UiDeviceClassValue::Mobile => scryer_application::UiDeviceClass::Mobile,
    }
}

pub(crate) fn from_ui_catalog_view_mode(
    mode: scryer_application::UiCatalogViewMode,
) -> UiCatalogViewModeValue {
    match mode {
        scryer_application::UiCatalogViewMode::Compact => UiCatalogViewModeValue::Compact,
        scryer_application::UiCatalogViewMode::PosterTable => UiCatalogViewModeValue::PosterTable,
        scryer_application::UiCatalogViewMode::Poster => UiCatalogViewModeValue::Poster,
        scryer_application::UiCatalogViewMode::Graph => UiCatalogViewModeValue::Graph,
    }
}

pub(crate) fn from_sort_direction(
    direction: scryer_application::SortDirection,
) -> SortDirectionValue {
    match direction {
        scryer_application::SortDirection::Asc => SortDirectionValue::Asc,
        scryer_application::SortDirection::Desc => SortDirectionValue::Desc,
    }
}

pub(crate) fn to_app_sort_direction(
    direction: SortDirectionValue,
) -> scryer_application::SortDirection {
    match direction {
        SortDirectionValue::Asc => scryer_application::SortDirection::Asc,
        SortDirectionValue::Desc => scryer_application::SortDirection::Desc,
    }
}

pub(crate) fn to_app_ui_catalog_view_mode(
    mode: UiCatalogViewModeValue,
) -> scryer_application::UiCatalogViewMode {
    match mode {
        UiCatalogViewModeValue::Compact => scryer_application::UiCatalogViewMode::Compact,
        UiCatalogViewModeValue::PosterTable => scryer_application::UiCatalogViewMode::PosterTable,
        UiCatalogViewModeValue::Poster => scryer_application::UiCatalogViewMode::Poster,
        UiCatalogViewModeValue::Graph => scryer_application::UiCatalogViewMode::Graph,
    }
}

pub(crate) fn from_ui_palette(value: scryer_application::UiPalette) -> UiPaletteValue {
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

pub(crate) fn to_app_ui_palette(value: UiPaletteValue) -> scryer_application::UiPalette {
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

pub(crate) fn from_ui_style(value: scryer_application::UiStyle) -> UiStyleValue {
    match value {
        scryer_application::UiStyle::Standard => UiStyleValue::Standard,
        scryer_application::UiStyle::Square => UiStyleValue::Square,
        scryer_application::UiStyle::Glass => UiStyleValue::Glass,
    }
}

pub(crate) fn to_app_ui_style(value: UiStyleValue) -> scryer_application::UiStyle {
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
                        settings: item.settings.map(graphql_turbo::Json),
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

pub(crate) fn from_ui_tour_outcome(
    outcome: scryer_application::UiTourOutcome,
) -> UiTourOutcomeValue {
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

pub(crate) fn from_ui_dashboard_breakpoint(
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
        SavedFilterScopeValue::MovieFiles => scryer_application::SavedFilterScope::MovieFiles,
        SavedFilterScopeValue::SeriesFiles => scryer_application::SavedFilterScope::SeriesFiles,
        SavedFilterScopeValue::AnimeFiles => scryer_application::SavedFilterScope::AnimeFiles,
    }
}

pub(crate) fn from_saved_filter_scope(
    scope: scryer_application::SavedFilterScope,
) -> SavedFilterScopeValue {
    match scope {
        scryer_application::SavedFilterScope::Movies => SavedFilterScopeValue::Movies,
        scryer_application::SavedFilterScope::Series => SavedFilterScopeValue::Series,
        scryer_application::SavedFilterScope::Anime => SavedFilterScopeValue::Anime,
        scryer_application::SavedFilterScope::Discover => SavedFilterScopeValue::Discover,
        scryer_application::SavedFilterScope::Wanted => SavedFilterScopeValue::Wanted,
        scryer_application::SavedFilterScope::Calendar => SavedFilterScopeValue::Calendar,
        scryer_application::SavedFilterScope::History => SavedFilterScopeValue::History,
        scryer_application::SavedFilterScope::MovieFiles => SavedFilterScopeValue::MovieFiles,
        scryer_application::SavedFilterScope::SeriesFiles => SavedFilterScopeValue::SeriesFiles,
        scryer_application::SavedFilterScope::AnimeFiles => SavedFilterScopeValue::AnimeFiles,
    }
}

pub(crate) fn from_saved_filter(filter: scryer_application::SavedFilter) -> SavedFilterPayload {
    SavedFilterPayload {
        id: ID::from(filter.id),
        scope: from_saved_filter_scope(filter.scope),
        name: filter.name,
        conditions: graphql_turbo::Json(filter.conditions),
        view: filter.view.map(graphql_turbo::Json),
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

pub(crate) fn from_external_auth_runtime_settings(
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

pub(crate) fn from_auth_runtime_state(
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
        device_session: false,
        pairs_devices: false,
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

pub(crate) fn from_passkey_summary(
    summary: scryer_application::PasskeySummary,
) -> PasskeySummaryPayload {
    PasskeySummaryPayload {
        id: summary.id.into(),
        friendly_name: summary.friendly_name,
        created_at: parse_required_datetime(&summary.created_at, "passkey created_at"),
        last_used_at: parse_optional_datetime(summary.last_used_at, "passkey last_used_at"),
    }
}

pub(crate) fn from_totp_status(status: scryer_application::TotpStatus) -> TotpStatusPayload {
    TotpStatusPayload {
        enabled: status.enabled,
        created_at: parse_optional_datetime(status.created_at, "TOTP created_at"),
        last_used_at: parse_optional_datetime(status.last_used_at, "TOTP last_used_at"),
        recovery_codes_remaining: status.recovery_codes_remaining,
    }
}

pub(crate) fn from_delay_profile(profile: scryer_application::DelayProfile) -> DelayProfilePayload {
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
