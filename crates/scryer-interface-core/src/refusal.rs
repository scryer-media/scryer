//! Stable conditions raised by public input adapters.

scryer_application::reason_codes! {
    /// Why a public input adapter refused a request.
    pub enum InterfaceReason {
        /// Automatic search requires a title and optional season without Wanted filters.
        AcquisitionScopeInvalid => "INTERFACE_ACQUISITION_SCOPE_INVALID",
        /// Choose an absolute directory path.
        BrowsePathNotAbsolute => "INTERFACE_BROWSE_PATH_NOT_ABSOLUTE",
        /// Choose a directory.
        BrowsePathNotDirectory => "INTERFACE_BROWSE_PATH_NOT_DIRECTORY",
        /// Catalog filter entries cannot be blank.
        CatalogFilterBlank => "INTERFACE_CATALOG_FILTER_BLANK",
        /// Choose a minimum rating between 0 and 10.
        CatalogRatingInvalid => "INTERFACE_CATALOG_RATING_INVALID",
        /// Choose valid catalog tags.
        CatalogTagFilterInvalid => "INTERFACE_CATALOG_TAG_FILTER_INVALID",
        /// The minimum year cannot exceed the maximum year.
        CatalogYearsInvalid => "INTERFACE_CATALOG_YEARS_INVALID",
        /// A filter holds more conditions or values than one filter may.
        FilterConditionsTooMany => "INTERFACE_FILTER_CONDITIONS_TOO_MANY",
        /// A filter value is longer than one filter value may be.
        FilterConditionValueTooLong => "INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG",
        /// A rating condition names a source Scryer does not know.
        FilterRatingSourceUnknown => "INTERFACE_FILTER_RATING_SOURCE_UNKNOWN",
        /// A number or rating condition has a missing, negative or inverted bound.
        FilterConditionRangeInvalid => "INTERFACE_FILTER_CONDITION_RANGE_INVALID",
        /// A date condition has a missing or unreadable date, an inverted range, or a
        /// day count out of range.
        FilterDateInvalid => "INTERFACE_FILTER_DATE_INVALID",
        /// Filter entries cannot be blank, on a page other than a catalog or Discover.
        FilterBlank => "INTERFACE_FILTER_BLANK",
        /// Enter a configuration key.
        ConfigKeyRequired => "INTERFACE_CONFIG_KEY_REQUIRED",
        /// Enter a valid finite number.
        ConfigNumberInvalid => "INTERFACE_CONFIG_NUMBER_INVALID",
        /// Provide exactly one configuration value.
        ConfigValueAmbiguous => "INTERFACE_CONFIG_VALUE_AMBIGUOUS",
        /// The configuration value is outside its allowed range.
        ConfigValueOutOfRange => "INTERFACE_CONFIG_VALUE_OUT_OF_RANGE",
        /// Choose the custom job to run.
        CustomJobIdRequired => "INTERFACE_CUSTOM_JOB_ID_REQUIRED",
        /// A custom job identifier can only be used with a custom job.
        CustomJobIdUnexpected => "INTERFACE_CUSTOM_JOB_ID_UNEXPECTED",
        /// Choose a supported media type.
        DiscoveryFacetUnsupported => "INTERFACE_DISCOVERY_FACET_UNSUPPORTED",
        /// Discovery filter entries cannot be blank.
        DiscoveryFilterBlank => "INTERFACE_DISCOVERY_FILTER_BLANK",
        /// A discovery section page needs a section id.
        DiscoverySectionBlank => "INTERFACE_DISCOVERY_SECTION_BLANK",
        /// Choose a valid number of results per section.
        DiscoveryLimitInvalid => "INTERFACE_DISCOVERY_LIMIT_INVALID",
        /// Choose a minimum rating between 0 and 10.
        DiscoveryRatingInvalid => "INTERFACE_DISCOVERY_RATING_INVALID",
        /// Choose a supported discovery surface.
        DiscoverySurfaceUnsupported => "INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED",
        /// The minimum year cannot exceed the maximum year.
        DiscoveryYearsInvalid => "INTERFACE_DISCOVERY_YEARS_INVALID",
        /// The download client could not be found.
        DownloadClientNotFound => "INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND",
        /// The selected download client uses a different provider type.
        DownloadClientProviderMismatch => "INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH",
        /// The download identifier is invalid.
        DownloadIdInvalid => "INTERFACE_DOWNLOAD_ID_INVALID",
        /// Choose a supported title history event type.
        HistoryEventTypeInvalid => "INTERFACE_HISTORY_EVENT_TYPE_INVALID",
        /// Each request must have a unique idempotency key.
        IdempotencyKeyDuplicate => "INTERFACE_IDEMPOTENCY_KEY_DUPLICATE",
        /// An idempotency key is required.
        IdempotencyKeyRequired => "INTERFACE_IDEMPOTENCY_KEY_REQUIRED",
        /// The selected library has a different media type.
        ImportLibraryFacetMismatch => "INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH",
        /// Each source root can only be mapped once.
        ImportMappingDuplicate => "INTERFACE_IMPORT_MAPPING_DUPLICATE",
        /// The mapping has an incompatible media type.
        ImportMappingFacetMismatch => "INTERFACE_IMPORT_MAPPING_FACET_MISMATCH",
        /// Map every source root before continuing.
        ImportMappingIncomplete => "INTERFACE_IMPORT_MAPPING_INCOMPLETE",
        /// Connect a source or add a mapping.
        ImportMappingRequired => "INTERFACE_IMPORT_MAPPING_REQUIRED",
        /// Reconnect to discover the source root before mapping it.
        ImportMappingRootUnknown => "INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN",
        /// The source mapping requires a source key and type.
        ImportMappingSourceIncomplete => "INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE",
        /// The mapping does not match the connected source.
        ImportMappingSourceMismatch => "INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH",
        /// The mapping refers to a source that was not selected.
        ImportMappingSourceUnselected => "INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED",
        /// Choose one Prowlarr source.
        ImportProwlarrSourceConflict => "INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT",
        /// Choose a root belonging to the selected library.
        ImportRootLibraryMismatch => "INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH",
        /// Wait for source discovery to finish before continuing.
        ImportSourceNotReady => "INTERFACE_IMPORT_SOURCE_NOT_READY",
        /// Connect at least one Arr or Prowlarr source.
        ImportSourceRequired => "INTERFACE_IMPORT_SOURCE_REQUIRED",
        /// Enter the Arr instance base URL.
        ImportUrlRequired => "INTERFACE_IMPORT_URL_REQUIRED",
        /// Choose between 1 and 100 indexer errors.
        IndexerErrorLimitInvalid => "INTERFACE_INDEXER_ERROR_LIMIT_INVALID",
        /// Sign in with an interactive session to continue.
        InteractiveSessionRequired => "INTERFACE_INTERACTIVE_SESSION_REQUIRED",
        /// Choose one episode policy for a series or anime list.
        ListEpisodePolicyInvalid => "INTERFACE_LIST_EPISODE_POLICY_INVALID",
        /// Choose valid canonical exclusions.
        ListExclusionsInvalid => "INTERFACE_LIST_EXCLUSIONS_INVALID",
        /// Choose the list to exclude.
        ListExclusionTargetRequired => "INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED",
        /// Choose a media type for this list filter.
        ListFacetRequired => "INTERFACE_LIST_FACET_REQUIRED",
        /// Choose a supported original language.
        ListLanguageUnsupported => "INTERFACE_LIST_LANGUAGE_UNSUPPORTED",
        /// Only public lists can be followed here.
        ListNotPublic => "INTERFACE_LIST_NOT_PUBLIC",
        /// Reduce the number of minimum rating filters.
        ListRatingLimitExceeded => "INTERFACE_LIST_RATING_LIMIT_EXCEEDED",
        /// Choose a minimum rating within the source scale.
        ListRatingOutOfRange => "INTERFACE_LIST_RATING_OUT_OF_RANGE",
        /// Choose a scale for the rating filter.
        ListRatingScaleRequired => "INTERFACE_LIST_RATING_SCALE_REQUIRED",
        /// Choose a supported rating source.
        ListRatingSourceUnsupported => "INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED",
        /// Enter a value for the rating filter.
        ListRatingValueRequired => "INTERFACE_LIST_RATING_VALUE_REQUIRED",
        /// Choose a destination path or root, not both.
        LocationDestinationInvalid => "INTERFACE_LOCATION_DESTINATION_INVALID",
        /// Choose either titles or a library root.
        LocationTargetInvalid => "INTERFACE_LOCATION_TARGET_INVALID",
        /// Choose consistent MFA requirements for this login method.
        LoginMfaConflict => "INTERFACE_LOGIN_MFA_CONFLICT",
        /// Choose an MFA requirement for Jellyfin login.
        LoginMfaRequired => "INTERFACE_LOGIN_MFA_REQUIRED",
        /// The lifecycle rule could not be found.
        LifecycleRuleNotFound => "INTERFACE_LIFECYCLE_RULE_NOT_FOUND",
        /// Enter a valid metadata date.
        MetadataDateInvalid => "INTERFACE_METADATA_DATE_INVALID",
        /// Enter a valid metadata identifier.
        MetadataIdInvalid => "INTERFACE_METADATA_ID_INVALID",
        /// The notification channel could not be found.
        NotificationChannelNotFound => "INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND",
        /// Choose a supported proxy protocol.
        ProxyProtocolUnsupported => "INTERFACE_PROXY_PROTOCOL_UNSUPPORTED",
        /// Choose a supported proxy provider.
        ProxyProviderUnsupported => "INTERFACE_PROXY_PROVIDER_UNSUPPORTED",
        /// The request timeout must be positive.
        ProxyTimeoutInvalid => "INTERFACE_PROXY_TIMEOUT_INVALID",
        /// A quality profile's decision order lists the same step more than once.
        QualityProfileDecisionPipelineDuplicateGate => "INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE",
        /// Enter a quality profile identifier.
        QualityProfileIdRequired => "INTERFACE_QUALITY_PROFILE_ID_REQUIRED",
        /// Enter a quality profile name.
        QualityProfileNameRequired => "INTERFACE_QUALITY_PROFILE_NAME_REQUIRED",
        /// A pack's minimum number of missing episodes must be at least 1.
        QualityProfilePackMinMissingEpisodesInvalid => "INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID",
        /// A multi-season pack's missing-episode percentage must be from 0 to 100.
        QualityProfileSeriesPackMinMissingPercentInvalid => "INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID",
        /// Add at least one quality tier.
        QualityProfileTiersRequired => "INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED",
        /// Enter a valid quality profile value.
        QualityProfileValueInvalid => "INTERFACE_QUALITY_PROFILE_VALUE_INVALID",
        /// Release extra data must be a JSON object.
        ReleaseExtraInvalid => "INTERFACE_RELEASE_EXTRA_INVALID",
        /// Choose both a season and episode.
        ReleaseSearchEpisodeIncomplete => "INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE",
        /// A series movie search cannot include a season or episode.
        ReleaseSearchMovieScopeInvalid => "INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID",
        /// A free-text query runs through the interactive release search, not the one-shot search.
        ReleaseSearchQueryUnsupported => "INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED",
        /// Choose a title to search for releases.
        ReleaseSearchTitleRequired => "INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED",
        /// Choose a lease duration or an unlimited lease, not both.
        RequestLeaseConflict => "INTERFACE_REQUEST_LEASE_CONFLICT",
        /// Use title options to change reserved tags.
        ReservedTag => "INTERFACE_RESERVED_TAG",
        /// Restore is only available before setup is complete.
        RestoreSetupRequired => "INTERFACE_RESTORE_SETUP_REQUIRED",
        /// Restore is not available for this installation.
        RestoreUnavailable => "INTERFACE_RESTORE_UNAVAILABLE",
        /// Inspect the restore bundle again before continuing.
        RestoreUploadIdInvalid => "INTERFACE_RESTORE_UPLOAD_ID_INVALID",
        /// The uploaded restore bundle is invalid.
        RestoreUploadInvalid => "INTERFACE_RESTORE_UPLOAD_INVALID",
        /// The restore upload could not be found. Inspect the bundle again.
        RestoreUploadNotFound => "INTERFACE_RESTORE_UPLOAD_NOT_FOUND",
        /// Choose a root folder.
        RootFolderRequired => "INTERFACE_ROOT_FOLDER_REQUIRED",
        /// Choose a subject for episode or season exclusions.
        RuleExclusionSubjectRequired => "INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED",
        /// Choose a saved rule or an unsaved matcher, not both.
        RulePreviewTargetConflict => "INTERFACE_RULE_PREVIEW_TARGET_CONFLICT",
        /// Choose a saved rule or provide a draft with its action.
        RulePreviewTargetRequired => "INTERFACE_RULE_PREVIEW_TARGET_REQUIRED",
        /// Choose titles or a library, not both.
        RuleScopeConflict => "INTERFACE_RULE_SCOPE_CONFLICT",
        /// Choose titles or a library to preview.
        RuleScopeRequired => "INTERFACE_RULE_SCOPE_REQUIRED",
        /// Enter rule source to preview this matcher.
        RuleSourceRequired => "INTERFACE_RULE_SOURCE_REQUIRED",
        /// Select titles when selecting subjects, without a library selection.
        RuleSubjectSelectionInvalid => "INTERFACE_RULE_SUBJECT_SELECTION_INVALID",
        /// Acknowledge running the inline shell script.
        ScriptAcknowledgementRequired => "INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED",
        /// The script could not be found.
        ScriptNotFound => "INTERFACE_SCRIPT_NOT_FOUND",
        /// The script path must be absolute.
        ScriptPathNotAbsolute => "INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE",
        /// Enter a script file path.
        ScriptPathRequired => "INTERFACE_SCRIPT_PATH_REQUIRED",
        /// Complete the fields required for this schedule.
        ScriptScheduleIncomplete => "INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE",
        /// Create a new script to use a different trigger.
        ScriptTriggerImmutable => "INTERFACE_SCRIPT_TRIGGER_IMMUTABLE",
        /// Choose a supported post-processing script type.
        ScriptTypeInvalid => "INTERFACE_SCRIPT_TYPE_INVALID",
        /// Preview and confirm the subtitle files before deleting them.
        SubtitleDeleteConfirmationRequired => "INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED",
        /// The title tag could not be found.
        TagNotFound => "INTERFACE_TAG_NOT_FOUND",
        /// Enter a valid timestamp.
        TimestampInvalid => "INTERFACE_TIMESTAMP_INVALID",
        /// This installation is not eligible for the requested upgrade.
        UpgradeIneligible => "INTERFACE_UPGRADE_INELIGIBLE",
        /// The title could not be found.
        TitleNotFound => "TITLE_NOT_FOUND",
        /// Choose an announced, cinema, or released availability.
        MinimumAvailabilityInvalid => "INTERFACE_MINIMUM_AVAILABILITY_INVALID",
        /// Minimum availability can only be set on a movie.
        MinimumAvailabilityFacetUnsupported => "INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED",
        /// Season folders can only be set for series or anime.
        SeasonFoldersFacetUnsupported => "INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED",
        /// Release numbering can only be set for series or anime.
        ReleaseNumberingFacetUnsupported => "INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED",
        /// Library numbering can only be set for series or anime.
        LibraryNumberingFacetUnsupported => "INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED",
        /// Advanced monitoring can only be set for series or anime.
        MonitorSelectionFacetUnsupported => "INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED",
        /// Choose at least one season or series movie for advanced monitoring.
        MonitorSelectionRequired => "INTERFACE_MONITOR_SELECTION_REQUIRED",
        /// Use advanced monitoring to choose seasons or series movies.
        MonitorSelectionModeInvalid => "INTERFACE_MONITOR_SELECTION_MODE_INVALID",
        /// Choose a supported metadata language.
        MetadataLanguageUnsupported => "INTERFACE_METADATA_LANGUAGE_UNSUPPORTED",
        /// Choose at most 32 search options.
        SearchOptionsLimitExceeded => "INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED",
        /// Search aliases must contain between 1 and 200 characters without control characters.
        SearchAliasInvalid => "INTERFACE_SEARCH_ALIAS_INVALID",
        /// Choose a configured library root.
        RootFolderNotFound => "INTERFACE_ROOT_FOLDER_NOT_FOUND",
        /// Choose a root on the title library.
        RootFolderLibraryMismatch => "INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH",
        /// The title library is unavailable.
        TitleLibraryUnavailable => "INTERFACE_TITLE_LIBRARY_UNAVAILABLE",
        /// Choose a supported search language.
        SearchLanguageUnsupported => "INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED",
        /// The configuration must be valid JSON.
        ConfigJsonInvalid => "INTERFACE_CONFIG_JSON_INVALID",
        /// The notification configuration must be valid JSON.
        NotificationJsonInvalid => "INTERFACE_NOTIFICATION_JSON_INVALID",
        /// Enable form login before enabling media server login.
        LoginFormRequired => "INTERFACE_LOGIN_FORM_REQUIRED",
        /// Use an OAuth session for this operation.
        OauthSessionRequired => "INTERFACE_OAUTH_SESSION_REQUIRED",
        /// The directory does not exist.
        BrowseDirectoryMissing => "INTERFACE_BROWSE_DIRECTORY_MISSING",
        /// The directory cannot be read.
        BrowseDirectoryUnreadable => "INTERFACE_BROWSE_DIRECTORY_UNREADABLE",
        /// The directory cannot be opened.
        BrowseDirectoryUnavailable => "INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE",
        /// The lifecycle action definition is invalid.
        RuleActionInvalid => "INTERFACE_RULE_ACTION_INVALID",
        /// The request rule sample is invalid.
        RequestRuleSampleInvalid => "INTERFACE_REQUEST_RULE_SAMPLE_INVALID",
        /// Choose an action or an action sequence, not both.
        ActionDefinitionConflict => "INTERFACE_ACTION_DEFINITION_CONFLICT",
        /// Choose an action or an action sequence.
        ActionDefinitionRequired => "INTERFACE_ACTION_DEFINITION_REQUIRED",
        /// Use an action sequence input to create a sequence.
        ActionSequenceInputRequired => "INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED",
        /// The action sequence schema version cannot be negative.
        ActionSchemaVersionInvalid => "INTERFACE_ACTION_SCHEMA_VERSION_INVALID",
        /// An unmonitor step only accepts the descendant option.
        ActionUnmonitorParametersInvalid => "INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID",
        /// Choose whether the unmonitor step includes descendants.
        ActionUnmonitorDescendantsRequired => "INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED",
        /// A quality profile step only accepts a target profile.
        ActionQualityParametersInvalid => "INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID",
        /// Choose a target quality profile for the step.
        ActionQualityProfileRequired => "INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED",
        /// A search step only accepts a search condition.
        ActionSearchParametersInvalid => "INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID",
        /// Choose a search condition for the step.
        ActionSearchConditionRequired => "INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED",
        /// A tag step only accepts tags.
        ActionTagParametersInvalid => "INTERFACE_ACTION_TAG_PARAMETERS_INVALID",
        /// Choose tags for the step.
        ActionTagsRequired => "INTERFACE_ACTION_TAGS_REQUIRED",
        /// This action step does not accept parameters.
        ActionParametersUnexpected => "INTERFACE_ACTION_PARAMETERS_UNEXPECTED",
        /// Choose a preview lease duration or an unlimited lease, not both.
        RequestSampleLeaseConflict => "INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT",
    }
}

scryer_application::reason_codes! {
    /// The class of a failure, sent as `extensions.code` on a GraphQL error.
    /// The reason beside it names the condition.
    pub enum GraphqlErrorCode {
        /// The caller is not signed in or may not do this.
        Unauthorized => "UNAUTHORIZED",
        /// The requested item does not exist.
        NotFound => "NOT_FOUND",
        /// The request was refused; the reason beside it says why.
        ValidationError => "VALIDATION_ERROR",
        /// Another location operation is running.
        LocationOperationBusy => "LOCATION_OPERATION_BUSY",
        /// A location plan was refused.
        LocationPlanRefused => "LOCATION_PLAN_REFUSED",
        /// A root-scoped location workflow was refused before planning.
        LocationRootRefused => "LOCATION_ROOT_REFUSED",
        /// A public URL change was refused.
        PublicUrlRejected => "PUBLIC_URL_REJECTED",
        /// The direct root write is retired; the move workflow replaces it.
        DirectRootWriteRetired => "DIRECT_ROOT_WRITE_RETIRED",
        /// The download client did not confirm in time.
        DownloadFeedbackTimeout => "DOWNLOAD_FEEDBACK_TIMEOUT",
        /// No download client could take the submission now.
        DownloadSubmitUnavailable => "DOWNLOAD_SUBMIT_UNAVAILABLE",
        /// The archive needs an extraction plugin.
        ArchiveExtractionPluginRequired => "ARCHIVE_EXTRACTION_PLUGIN_REQUIRED",
        /// Extracting the archive took too long.
        ArchiveExtractionTimedOut => "ARCHIVE_EXTRACTION_TIMED_OUT",
        /// The archive could not be extracted.
        ArchiveExtractionFailed => "ARCHIVE_EXTRACTION_FAILED",
        /// The archive needs a password.
        ArchivePasswordRequired => "ARCHIVE_PASSWORD_REQUIRED",
        /// A condition that clears with time.
        TemporaryUnavailable => "TEMPORARY_UNAVAILABLE",
        /// A plugin installation is already running.
        PluginInstallInProgress => "PLUGIN_INSTALL_IN_PROGRESS",
        /// Whether the download client took the submission is unknown.
        DownloadSubmitAmbiguous => "DOWNLOAD_SUBMIT_AMBIGUOUS",
        /// The download client refused the submission.
        DownloadSubmitRejected => "DOWNLOAD_SUBMIT_REJECTED",
        /// A second factor is needed to continue.
        MfaStepUpRequired => "MFA_STEP_UP_REQUIRED",
        /// The caller must sign in again to continue.
        ReauthenticationRequired => "REAUTHENTICATION_REQUIRED",
        /// An authenticator must be set up first.
        TotpEnrollmentRequired => "TOTP_ENROLLMENT_REQUIRED",
        /// A second factor must be set up first.
        MfaEnrollmentRequired => "MFA_ENROLLMENT_REQUIRED",
        /// The password must be replaced first.
        PasswordChangeRequired => "PASSWORD_CHANGE_REQUIRED",
        /// The authenticator code is wrong.
        TotpInvalidCode => "TOTP_INVALID_CODE",
        /// The recovery code was already used.
        TotpRecoveryCodeUsed => "TOTP_RECOVERY_CODE_USED",
        /// The operation was cancelled.
        Canceled => "CANCELED",
        /// An operator must settle the state by hand.
        ManualReconciliationRequired => "MANUAL_RECONCILIATION_REQUIRED",
        /// A plugin reported a failure.
        PluginFailed => "PLUGIN_FAILED",
        /// An internal failure whose detail is kept to the log.
        InternalError => "INTERNAL_ERROR",
        /// Sign-in failed; the cause is not disclosed.
        LoginFailed => "LOGIN_FAILED",
        /// The request carries no accepted sign-in.
        AuthenticationRequired => "AUTHENTICATION_REQUIRED",
        /// The request conflicts with the current state.
        RequestConflict => "REQUEST_CONFLICT",
        /// Too many requests were sent.
        RateLimited => "RATE_LIMITED",
        /// The GraphQL request ran past its time limit.
        GraphqlExecutionTimeout => "GRAPHQL_EXECUTION_TIMEOUT",
        /// The GraphQL batch holds too many operations.
        GraphqlBatchLimitExceeded => "GRAPHQL_BATCH_LIMIT_EXCEEDED",
        /// An authentication-sensitive mutation holds more than one field.
        AuthenticationMutationSingleFieldRequired => "AUTHENTICATION_MUTATION_SINGLE_FIELD_REQUIRED",
        /// Account linking was started from an address that is not allowed.
        ListAccountOriginNotAllowed => "LIST_ACCOUNT_ORIGIN_NOT_ALLOWED",
    }
}

#[cfg(test)]
mod tests {
    use super::{GraphqlErrorCode, InterfaceReason};

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        assert_eq!(
            InterfaceReason::CODES,
            [
                "INTERFACE_ACQUISITION_SCOPE_INVALID",
                "INTERFACE_BROWSE_PATH_NOT_ABSOLUTE",
                "INTERFACE_BROWSE_PATH_NOT_DIRECTORY",
                "INTERFACE_CATALOG_FILTER_BLANK",
                "INTERFACE_CATALOG_RATING_INVALID",
                "INTERFACE_CATALOG_TAG_FILTER_INVALID",
                "INTERFACE_CATALOG_YEARS_INVALID",
                "INTERFACE_FILTER_CONDITIONS_TOO_MANY",
                "INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG",
                "INTERFACE_FILTER_RATING_SOURCE_UNKNOWN",
                "INTERFACE_FILTER_CONDITION_RANGE_INVALID",
                "INTERFACE_FILTER_DATE_INVALID",
                "INTERFACE_FILTER_BLANK",
                "INTERFACE_CONFIG_KEY_REQUIRED",
                "INTERFACE_CONFIG_NUMBER_INVALID",
                "INTERFACE_CONFIG_VALUE_AMBIGUOUS",
                "INTERFACE_CONFIG_VALUE_OUT_OF_RANGE",
                "INTERFACE_CUSTOM_JOB_ID_REQUIRED",
                "INTERFACE_CUSTOM_JOB_ID_UNEXPECTED",
                "INTERFACE_DISCOVERY_FACET_UNSUPPORTED",
                "INTERFACE_DISCOVERY_FILTER_BLANK",
                "INTERFACE_DISCOVERY_SECTION_BLANK",
                "INTERFACE_DISCOVERY_LIMIT_INVALID",
                "INTERFACE_DISCOVERY_RATING_INVALID",
                "INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED",
                "INTERFACE_DISCOVERY_YEARS_INVALID",
                "INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND",
                "INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH",
                "INTERFACE_DOWNLOAD_ID_INVALID",
                "INTERFACE_HISTORY_EVENT_TYPE_INVALID",
                "INTERFACE_IDEMPOTENCY_KEY_DUPLICATE",
                "INTERFACE_IDEMPOTENCY_KEY_REQUIRED",
                "INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH",
                "INTERFACE_IMPORT_MAPPING_DUPLICATE",
                "INTERFACE_IMPORT_MAPPING_FACET_MISMATCH",
                "INTERFACE_IMPORT_MAPPING_INCOMPLETE",
                "INTERFACE_IMPORT_MAPPING_REQUIRED",
                "INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN",
                "INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE",
                "INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH",
                "INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED",
                "INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT",
                "INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH",
                "INTERFACE_IMPORT_SOURCE_NOT_READY",
                "INTERFACE_IMPORT_SOURCE_REQUIRED",
                "INTERFACE_IMPORT_URL_REQUIRED",
                "INTERFACE_INDEXER_ERROR_LIMIT_INVALID",
                "INTERFACE_INTERACTIVE_SESSION_REQUIRED",
                "INTERFACE_LIST_EPISODE_POLICY_INVALID",
                "INTERFACE_LIST_EXCLUSIONS_INVALID",
                "INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED",
                "INTERFACE_LIST_FACET_REQUIRED",
                "INTERFACE_LIST_LANGUAGE_UNSUPPORTED",
                "INTERFACE_LIST_NOT_PUBLIC",
                "INTERFACE_LIST_RATING_LIMIT_EXCEEDED",
                "INTERFACE_LIST_RATING_OUT_OF_RANGE",
                "INTERFACE_LIST_RATING_SCALE_REQUIRED",
                "INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED",
                "INTERFACE_LIST_RATING_VALUE_REQUIRED",
                "INTERFACE_LOCATION_DESTINATION_INVALID",
                "INTERFACE_LOCATION_TARGET_INVALID",
                "INTERFACE_LOGIN_MFA_CONFLICT",
                "INTERFACE_LOGIN_MFA_REQUIRED",
                "INTERFACE_LIFECYCLE_RULE_NOT_FOUND",
                "INTERFACE_METADATA_DATE_INVALID",
                "INTERFACE_METADATA_ID_INVALID",
                "INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND",
                "INTERFACE_PROXY_PROTOCOL_UNSUPPORTED",
                "INTERFACE_PROXY_PROVIDER_UNSUPPORTED",
                "INTERFACE_PROXY_TIMEOUT_INVALID",
                "INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE",
                "INTERFACE_QUALITY_PROFILE_ID_REQUIRED",
                "INTERFACE_QUALITY_PROFILE_NAME_REQUIRED",
                "INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID",
                "INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID",
                "INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED",
                "INTERFACE_QUALITY_PROFILE_VALUE_INVALID",
                "INTERFACE_RELEASE_EXTRA_INVALID",
                "INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE",
                "INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID",
                "INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED",
                "INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED",
                "INTERFACE_REQUEST_LEASE_CONFLICT",
                "INTERFACE_RESERVED_TAG",
                "INTERFACE_RESTORE_SETUP_REQUIRED",
                "INTERFACE_RESTORE_UNAVAILABLE",
                "INTERFACE_RESTORE_UPLOAD_ID_INVALID",
                "INTERFACE_RESTORE_UPLOAD_INVALID",
                "INTERFACE_RESTORE_UPLOAD_NOT_FOUND",
                "INTERFACE_ROOT_FOLDER_REQUIRED",
                "INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED",
                "INTERFACE_RULE_PREVIEW_TARGET_CONFLICT",
                "INTERFACE_RULE_PREVIEW_TARGET_REQUIRED",
                "INTERFACE_RULE_SCOPE_CONFLICT",
                "INTERFACE_RULE_SCOPE_REQUIRED",
                "INTERFACE_RULE_SOURCE_REQUIRED",
                "INTERFACE_RULE_SUBJECT_SELECTION_INVALID",
                "INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED",
                "INTERFACE_SCRIPT_NOT_FOUND",
                "INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE",
                "INTERFACE_SCRIPT_PATH_REQUIRED",
                "INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE",
                "INTERFACE_SCRIPT_TRIGGER_IMMUTABLE",
                "INTERFACE_SCRIPT_TYPE_INVALID",
                "INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED",
                "INTERFACE_TAG_NOT_FOUND",
                "INTERFACE_TIMESTAMP_INVALID",
                "INTERFACE_UPGRADE_INELIGIBLE",
                "TITLE_NOT_FOUND",
                "INTERFACE_MINIMUM_AVAILABILITY_INVALID",
                "INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED",
                "INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED",
                "INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED",
                "INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED",
                "INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED",
                "INTERFACE_MONITOR_SELECTION_REQUIRED",
                "INTERFACE_MONITOR_SELECTION_MODE_INVALID",
                "INTERFACE_METADATA_LANGUAGE_UNSUPPORTED",
                "INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED",
                "INTERFACE_SEARCH_ALIAS_INVALID",
                "INTERFACE_ROOT_FOLDER_NOT_FOUND",
                "INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH",
                "INTERFACE_TITLE_LIBRARY_UNAVAILABLE",
                "INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED",
                "INTERFACE_CONFIG_JSON_INVALID",
                "INTERFACE_NOTIFICATION_JSON_INVALID",
                "INTERFACE_LOGIN_FORM_REQUIRED",
                "INTERFACE_OAUTH_SESSION_REQUIRED",
                "INTERFACE_BROWSE_DIRECTORY_MISSING",
                "INTERFACE_BROWSE_DIRECTORY_UNREADABLE",
                "INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE",
                "INTERFACE_RULE_ACTION_INVALID",
                "INTERFACE_REQUEST_RULE_SAMPLE_INVALID",
                "INTERFACE_ACTION_DEFINITION_CONFLICT",
                "INTERFACE_ACTION_DEFINITION_REQUIRED",
                "INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED",
                "INTERFACE_ACTION_SCHEMA_VERSION_INVALID",
                "INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID",
                "INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED",
                "INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID",
                "INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED",
                "INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID",
                "INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED",
                "INTERFACE_ACTION_TAG_PARAMETERS_INVALID",
                "INTERFACE_ACTION_TAGS_REQUIRED",
                "INTERFACE_ACTION_PARAMETERS_UNEXPECTED",
                "INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT",
            ]
        );
    }

    #[test]
    fn public_reasons_are_unique_and_stable_identifiers() {
        let mut seen = std::collections::HashSet::new();
        for reason in InterfaceReason::CODES {
            assert!(reason.starts_with("INTERFACE_") || *reason == "TITLE_NOT_FOUND");
            assert!(
                reason
                    .bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
            );
            assert!(seen.insert(*reason));
        }
    }

    #[test]
    fn released_graphql_error_codes_are_unchanged() {
        assert_eq!(
            GraphqlErrorCode::CODES,
            [
                "UNAUTHORIZED",
                "NOT_FOUND",
                "VALIDATION_ERROR",
                "LOCATION_OPERATION_BUSY",
                "LOCATION_PLAN_REFUSED",
                "LOCATION_ROOT_REFUSED",
                "PUBLIC_URL_REJECTED",
                "DIRECT_ROOT_WRITE_RETIRED",
                "DOWNLOAD_FEEDBACK_TIMEOUT",
                "DOWNLOAD_SUBMIT_UNAVAILABLE",
                "ARCHIVE_EXTRACTION_PLUGIN_REQUIRED",
                "ARCHIVE_EXTRACTION_TIMED_OUT",
                "ARCHIVE_EXTRACTION_FAILED",
                "ARCHIVE_PASSWORD_REQUIRED",
                "TEMPORARY_UNAVAILABLE",
                "PLUGIN_INSTALL_IN_PROGRESS",
                "DOWNLOAD_SUBMIT_AMBIGUOUS",
                "DOWNLOAD_SUBMIT_REJECTED",
                "MFA_STEP_UP_REQUIRED",
                "REAUTHENTICATION_REQUIRED",
                "TOTP_ENROLLMENT_REQUIRED",
                "MFA_ENROLLMENT_REQUIRED",
                "PASSWORD_CHANGE_REQUIRED",
                "TOTP_INVALID_CODE",
                "TOTP_RECOVERY_CODE_USED",
                "CANCELED",
                "MANUAL_RECONCILIATION_REQUIRED",
                "PLUGIN_FAILED",
                "INTERNAL_ERROR",
                "LOGIN_FAILED",
                "AUTHENTICATION_REQUIRED",
                "REQUEST_CONFLICT",
                "RATE_LIMITED",
                "GRAPHQL_EXECUTION_TIMEOUT",
                "GRAPHQL_BATCH_LIMIT_EXCEEDED",
                "AUTHENTICATION_MUTATION_SINGLE_FIELD_REQUIRED",
                "LIST_ACCOUNT_ORIGIN_NOT_ALLOWED",
            ]
        );
    }
}
