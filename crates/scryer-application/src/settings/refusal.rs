//! Stable names for the conditions a request about settings is refused on:
//! instance and interface settings, quality profiles, saved filters and views,
//! and the choices a library or a user keeps.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.

crate::reason_codes! {
    /// Every reason a settings refusal can name. Clients key translations
    /// on the codes, so adding, renaming, or removing one must be deliberate.
    pub enum SettingsReason {
        /// Catalog view columns must match the saved device class and facet.
        CatalogViewColumnsInvalid => "SETTINGS_CATALOG_VIEW_COLUMNS_INVALID",
        /// A catalog sort key is not one the catalog can sort by.
        CatalogSortKeyUnsupported => "SETTINGS_CATALOG_SORT_KEY_UNSUPPORTED",
        /// A catalog sort was saved for a device class and facet with no saved layout; a view mode creates one.
        CatalogViewModeRequired => "SETTINGS_CATALOG_VIEW_MODE_REQUIRED",
        /// A dashboard layout's column count is outside the supported range.
        DashboardLayoutColumnsOutOfRange => "SETTINGS_DASHBOARD_LAYOUT_COLUMNS_OUT_OF_RANGE",
        /// A dashboard layout has more panels than one layout may hold.
        DashboardLayoutTooManyItems => "SETTINGS_DASHBOARD_LAYOUT_TOO_MANY_ITEMS",
        /// A dashboard panel id is empty, too long, or uses characters other than lowercase letters, digits and hyphens.
        DashboardPanelIdInvalid => "SETTINGS_DASHBOARD_PANEL_ID_INVALID",
        /// A dashboard layout places the same panel more than once.
        DashboardPanelIdDuplicated => "SETTINGS_DASHBOARD_PANEL_ID_DUPLICATED",
        /// A dashboard panel starts at a negative row or column.
        DashboardItemPositionOutOfRange => "SETTINGS_DASHBOARD_ITEM_POSITION_OUT_OF_RANGE",
        /// A dashboard panel is less than one cell wide or tall.
        DashboardItemSizeOutOfRange => "SETTINGS_DASHBOARD_ITEM_SIZE_OUT_OF_RANGE",
        /// A dashboard panel extends past the layout's last column.
        DashboardItemExceedsColumns => "SETTINGS_DASHBOARD_ITEM_EXCEEDS_COLUMNS",
        /// A dashboard panel's settings are not a JSON object, or are larger than one panel may store.
        DashboardPanelSettingsInvalid => "SETTINGS_DASHBOARD_PANEL_SETTINGS_INVALID",
        /// Language must be a language code of at most 16 letters, digits or hyphens.
        LanguageOutOfRange => "SETTINGS_LANGUAGE_OUT_OF_RANGE",
        /// A tour id is empty, too long, or uses characters other than lowercase letters, digits, dots and hyphens.
        UiTourIdInvalid => "SETTINGS_UI_TOUR_ID_INVALID",
        /// Hidden facets would hide every facet; at least one must stay visible.
        UiAllFacetsHidden => "SETTINGS_UI_ALL_FACETS_HIDDEN",
        /// Disabled facets would turn off every facet; at least one must stay on.
        AllFacetsDisabled => "SETTINGS_ALL_FACETS_DISABLED",
        /// The work belongs to a facet an administrator turned off for this instance.
        FacetDisabled => "SETTINGS_FACET_DISABLED",
        /// The discovery country is not an assigned ISO 3166-1 alpha-2 country code.
        DiscoveryCountryInvalid => "SETTINGS_DISCOVERY_COUNTRY_INVALID",
        /// A tour progress update names no tour, or more tours than one update may record.
        UiTourCountOutOfRange => "SETTINGS_UI_TOUR_COUNT_OUT_OF_RANGE",
        /// The color must be a #RRGGBB hex color.
        MustRrggbbHexColor => "SETTINGS_MUST_RRGGBB_HEX_COLOR",
        /// A table's column settings list the same column more than once.
        UiTableColumnSettingColumnDuplicated => "SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED",
        /// Table column order must be greater than or equal to 0.
        TableColumnOrderOutOfRange => "SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE",
        /// A table column is not supported.
        TableColumnUnsupported => "SETTINGS_TABLE_COLUMN_UNSUPPORTED",
        /// Movies table settings cannot include the episodes column.
        MoviesTableSettingsCannotIncludeEpisodesColumn => "SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN",
        /// Title image cache refresh is already running.
        TitleImageCacheRefreshAlreadyRunning => "SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING",
        /// Session duration must be between 1 and 365 days.
        SessionDurationOutOfRange => "SETTINGS_SESSION_DURATION_OUT_OF_RANGE",
        /// Password minimum length must be at least 8.
        PasswordMinimumLengthOutOfRange => "SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE",
        /// Change the default admin password before enabling form login.
        ChangeDefaultAdminPasswordBeforeEnablingFormLogin => "SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN",
        /// Configure an enabled full administrator login before enabling form login.
        ConfigureEnabledFullAdministratorLoginBeforeEnablingFormLogin => "SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN",
        /// Form login cannot be turned off while SCRYER_DISABLE_DEFAULT_ADMIN is true, because running without login uses the default admin account; remove that setting and restart first.
        FormLoginRequiredDefaultAdminDisabled => "SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED",
        /// Cannot save and reset trusted proxies together.
        CannotSaveResetTrustedProxiesTogether => "SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER",
        /// Default movie availability must be announced, in_cinemas, or released.
        DefaultMovieAvailabilityInvalid => "SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID",
        /// Movie release market must be a two-letter ISO-3166 country code.
        MovieReleaseMarketInvalid => "SETTINGS_MOVIE_RELEASE_MARKET_INVALID",
        /// Root folder path is required.
        RootFolderPathRequired => "SETTINGS_ROOT_FOLDER_PATH_REQUIRED",
        /// At least one root folder is required.
        RootRequired => "SETTINGS_ROOT_REQUIRED",
        /// The interpreter must be an absolute path or a command name without path separators.
        MustAbsolutePathCommandNameWithoutPathSeparators => "SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS",
        /// You do not have permission to view verification settings.
        ViewVerificationSettingsPermissionDenied => "SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED",
        /// Subtitle search interval must be at least 1 hour.
        SubtitleSearchIntervalOutOfRange => "SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE",
        /// Subtitle minimum score percentages must be between 0 and 100.
        SubtitleMinimumScorePercentagesOutOfRange => "SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE",
        /// Subtitle sync threshold percentages must be between 0 and 100.
        SubtitleSyncThresholdPercentagesOutOfRange => "SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE",
        /// Subtitle sync max offset cannot be negative.
        SubtitleSyncMaxOffsetCannotNegative => "SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE",
        /// The subtitle upgrade window is outside 1 to 30 days.
        SubtitleUpgradeWindowOutOfRange => "SETTINGS_SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE",
        /// The nightly OCR start time is not a 24-hour `HH:MM` time.
        SubtitleOcrBacklogTimeInvalid => "SETTINGS_SUBTITLE_OCR_BACKLOG_TIME_INVALID",
        /// The nightly OCR run length is outside 1 to 24 hours.
        SubtitleOcrBacklogHoursOutOfRange => "SETTINGS_SUBTITLE_OCR_BACKLOG_HOURS_OUT_OF_RANGE",
        /// This setting value is invalid. A permissions mask takes a 3 or 4 digit octal number.
        SettingValueInvalid => "SETTINGS_SETTING_VALUE_INVALID",
        /// The permissions group is invalid: its numeric group id is out of range.
        PermissionsChownGroupSettingValueInvalid => "SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID",
        /// Season folder templates are only supported for series and anime.
        SeasonFolderTemplatesOnlySupportedSeriesAnime => "SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME",
        /// Movie availability settings require scope movie.
        MovieAvailabilitySettingsRequireScopeMovie => "SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE",
        /// Plexmatch_write_on_import is only valid for series and anime.
        PlexmatchWriteImportOnlyValidSeriesAnime => "SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME",
        /// Anime-specific settings require scope anime.
        AnimeSpecificSettingsRequireScopeAnime => "SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME",
        /// At least one media setting change is required.
        MediaSettingChangeRequired => "SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED",
        /// Automatic backup key must be at least 8 non-whitespace characters.
        AutomaticBackupKeyOutOfRange => "SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE",
        /// Automatic backup key cannot be replaced and cleared in the same request.
        AutomaticBackupKeyCannotReplacedClearedSameRequest => "SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST",
        /// Automatic backup key cannot be cleared while automatic backups are enabled.
        AutomaticBackupKeyCannotClearedWhileAutomaticBackupsDisabled => "SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED",
        /// Automatic backups require a backup key.
        AutomaticBackupsRequireBackupKey => "SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY",
        /// Trusted certificate bundle must contain PEM-encoded X.509 certificates.
        TrustedCertificateBundleInvalid => "SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID",
        /// Trusted certificate bundle may only contain X.509 certificate PEM blocks.
        TrustedCertificateBundleMayOnlyContainX509CertificatePemBlocks => "SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS",
        /// Trusted certificate bundle did not contain a readable X.509 certificate.
        CertificateBundleEmpty => "SETTINGS_CERTIFICATE_BUNDLE_EMPTY",
        /// Failed to parse trusted certificate PEM block.
        FailedParseTrustedCertificatePemBlock => "SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK",
        /// Failed to parse trailing PEM content for trusted certificate.
        FailedParseTrailingPemContentTrustedCertificate => "SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE",
        /// Each trusted certificate entry must contain exactly one X.509 certificate.
        EachTrustedCertificateEntryInvalid => "SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID",
        /// Backup path must be a directory.
        BackupPathInvalid => "SETTINGS_BACKUP_PATH_INVALID",
        /// Failed to create backup directory.
        FailedCreateBackupDirectory => "SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY",
        /// Backup path is not writable.
        BackupPathNotWritable => "SETTINGS_BACKUP_PATH_NOT_WRITABLE",
        /// Failed to remove backup path probe.
        FailedRemoveBackupPathProbe => "SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE",
        /// History retention days must be at least 1.
        HistoryRetentionDaysOutOfRange => "SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE",
        /// Image cache maximum size must be at least 1 MiB.
        ImageCacheMaximumSizeOutOfRange => "SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE",
        /// Acquisition thresholds cannot be negative.
        AcquisitionThresholdsCannotNegative => "SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE",
        /// Acquisition poll interval must be at least 1 second.
        AcquisitionPollIntervalOutOfRange => "SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE",
        /// Acquisition walk interval must be at least 1 second.
        AcquisitionWalkIntervalOutOfRange => "SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE",
        /// The stalled torrent timeout must be between 1 and 720 hours.
        StalledTorrentTimeoutOutOfRange => "SETTINGS_STALLED_TORRENT_TIMEOUT_OUT_OF_RANGE",
        /// Convergence per-cycle scope ceiling must be at least 1.
        ConvergencePerCycleScopeCeilingOutOfRange => "SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE",
        /// Re-converge backstop cannot be negative.
        ReConvergeBackstopCannotNegative => "SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE",
        /// This quality profile id is ambiguous because profile ids differ only by letter case.
        QualityProfileIdAmbiguousProfileIdsDifferOnlyAsciiCase => "SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE",
        /// Quality profile id is required.
        QualityProfileIdRequired => "SETTINGS_QUALITY_PROFILE_ID_REQUIRED",
        /// Two quality profile ids differ only by letter case.
        QualityProfileIdsDifferOnlyAsciiCase => "SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE",
        /// A delay profile names an unknown library.
        DelayProfileNamesUnknownLibrary => "SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY",
        /// You do not have permission to view quality profiles.
        ViewQualityProfilesPermissionDenied => "SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED",
        /// The quality profile is unknown.
        QualityProfileUnknown => "SETTINGS_QUALITY_PROFILE_UNKNOWN",
        /// Cannot remove this quality profile because it is the global default.
        CannotRemoveQualityProfileGlobalDefault => "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT",
        /// Cannot remove this quality profile because it is the configured profile for a media type.
        CannotRemoveQualityProfileNotConfigured => "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED",
        /// Cannot remove this quality profile because a library uses it.
        CannotRemoveQualityProfileLibraryReferences => "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES",
        /// Cannot remove this quality profile because a library allows it for requests.
        CannotRemoveQualityProfileLibraryAllowsRequests => "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS",
        /// Cannot remove this quality profile because titles use it.
        CannotRemoveQualityProfileTitleSReference => "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE",
        /// Cannot remove this quality profile because pending media requests use it.
        CannotRemoveQualityProfilePendingMediaRequestSReference => "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE",
        /// Cannot remove this quality profile because a library adds it beside
        /// its main one, or a title fills an added quality profile with it.
        CannotRemoveQualityProfileAddedProfileReferences => "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES",
        /// Profile_id is required when inherit_global is false.
        ProfileIdRequiredWhenInheritGlobalFalse => "SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE",
        /// Persona is required when inherit_global is false.
        PersonaRequiredWhenInheritGlobalFalse => "SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE",
        /// Profile_id is required.
        ProfileIdRequired => "SETTINGS_PROFILE_ID_REQUIRED",
        /// Quality profile was not found.
        QualityProfileNotFound => "SETTINGS_QUALITY_PROFILE_NOT_FOUND",
        /// Delay profile id is required.
        DelayProfileIdRequired => "SETTINGS_DELAY_PROFILE_ID_REQUIRED",
        /// Delay profile was not found.
        DelayProfileNotFound => "SETTINGS_DELAY_PROFILE_NOT_FOUND",
        /// Download client routing entry requires client_id.
        DownloadClientRoutingEntryRequiresClientId => "SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID",
        /// Indexer routing entry requires indexer_id.
        IndexerRoutingEntryRequiresIndexerId => "SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID",
        /// You do not have permission to view recycle bin settings.
        ViewRecycleBinSettingsPermissionDenied => "SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED",
        /// Recycle bin retention must be between 1 and 3650 days.
        RecycleBinRetentionOutOfRange => "SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE",
        /// The free space the recycle bin keeps clear is outside the range its
        /// unit allows.
        RecycleBinFreeSpaceThresholdOutOfRange => "SETTINGS_RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE",
        /// Limit is required and must be greater than zero.
        LimitRequiredOutOfRange => "SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE",
        /// Source is required.
        SourceRequired => "SETTINGS_SOURCE_REQUIRED",
        /// Default  library was not found.
        DefaultLibraryNotFound => "SETTINGS_DEFAULT_LIBRARY_NOT_FOUND",
        /// Library was not found.
        LibraryNotFound => "SETTINGS_LIBRARY_NOT_FOUND",
        /// You do not have access to this library.
        LibraryAccessDenied => "SETTINGS_LIBRARY_ACCESS_DENIED",
        /// Monitor_specials is only valid for anime libraries. No longer raised:
        /// series libraries take it too, and movies get
        /// [`Self::MonitorSpecialsNotValidForMovies`].
        MonitorSpecialsOnlyValidAnimeLibraries => "SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES",
        /// Monitor specials applies to series and anime; movies have no specials.
        MonitorSpecialsNotValidForMovies => "SETTINGS_MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES",
        /// Plexmatch_write_on_import is only valid for series and anime libraries.
        PlexmatchWriteImportOnlyValidSeriesAnimeLibraries => "SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES",
        /// The metadata language is not one Scryer offers.
        MetadataLanguageInvalid => "SETTINGS_METADATA_LANGUAGE_INVALID",
        /// Anime-specific settings require an anime library.
        AnimeSpecificSettingsRequireAnimeLibrary => "SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY",
        /// Season folders are only valid for series and anime libraries.
        SeasonFoldersOnlyValidSeriesAnimeLibraries => "SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES",
        /// Movie availability settings require a movie library.
        MovieAvailabilitySettingsRequireMovieLibrary => "SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY",
        /// A request quality profile is unknown.
        RequestQualityProfileUnknown => "SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN",
        /// The recycle bin path is unsafe or overlaps managed media.
        RecycleBinPathUnsafe => "SETTINGS_RECYCLE_BIN_PATH_UNSAFE",
        /// The delay profile catalog is invalid.
        DelayProfileCatalogInvalid => "SETTINGS_DELAY_PROFILE_CATALOG_INVALID",
        /// The trusted proxy policy is invalid.
        TrustedProxyPolicyInvalid => "SETTINGS_TRUSTED_PROXY_POLICY_INVALID",
        /// An allowed-host entry is not a host name or IP literal, or the list is
        /// longer than the limit.
        LocalTrustHostInvalid => "SETTINGS_LOCAL_TRUST_HOST_INVALID",
        /// The allowed-host list would refuse the host the saving request used.
        LocalTrustHostsWouldLockOut => "SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT",
        /// Restricting local trust to listed proxies needs a non-empty trusted
        /// proxy list.
        LocalTrustProxyListEmpty => "SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY",
        /// A required, preferred or optional audio language list names a language
        /// Scryer does not know.
        AudioLanguageUnknown => "SETTINGS_AUDIO_LANGUAGE_UNKNOWN",
        /// A saved filter was submitted with a blank name.
        SavedFilterNameRequired => "SETTINGS_SAVED_FILTER_NAME_REQUIRED",
        /// A saved filter name is longer than the allowed length.
        SavedFilterNameTooLong => "SETTINGS_SAVED_FILTER_NAME_TOO_LONG",
        /// The user already has a saved filter with this name in the same scope.
        SavedFilterNameTaken => "SETTINGS_SAVED_FILTER_NAME_TAKEN",
        /// The user already holds the maximum number of saved filters in this scope.
        SavedFilterLimitReached => "SETTINGS_SAVED_FILTER_LIMIT_REACHED",
        /// No saved filter with this id belongs to the user.
        SavedFilterNotFound => "SETTINGS_SAVED_FILTER_NOT_FOUND",
        /// The saved filter's conditions or view are larger than allowed.
        SavedFilterTooLarge => "SETTINGS_SAVED_FILTER_TOO_LARGE",
        /// The saved filter's conditions or view are not a JSON object.
        SavedFilterInvalid => "SETTINGS_SAVED_FILTER_INVALID",
    }
}
