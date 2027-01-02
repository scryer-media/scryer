//! Reasons of making, approving and holding media requests.

crate::reason_codes! {
    /// Why a media request or its approval was refused.
    pub enum MediaRequestReason {
        /// External ids map to multiple titles.
        ExternalIdsMapMultipleTitles => "MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES",
        /// Title is being modified; retry approval.
        TitleBeingModified => "MEDIA_REQUEST_TITLE_BEING_MODIFIED",
        /// Title changed during approval; retry.
        TitleChangedDuringApproval => "MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL",
        /// Request title is required.
        RequestTitleRequired => "MEDIA_REQUEST_REQUEST_TITLE_REQUIRED",
        /// Media requests must include a searchable SMG identifier.
        MediaRequestsInvalid => "MEDIA_REQUEST_MEDIA_REQUESTS_INVALID",
        /// Library was not found.
        LibraryNotFound => "MEDIA_REQUEST_LIBRARY_NOT_FOUND",
        /// Library facet does not match requested media facet.
        LibraryFacetDoesNotMatchRequestedMediaFacet => "MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET",
        /// A list movie approval must retain its selected movie.
        ListMovieApprovalMustRetainSelectedMovie => "MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE",
        /// Media request id is required.
        IdRequired => "MEDIA_REQUEST_ID_REQUIRED",
        /// Media request was not found.
        ResourceNotFound => "MEDIA_REQUEST_RESOURCE_NOT_FOUND",
        /// Only a dismissed media request can be reopened.
        OnlyDismissedMediaRequestReopened => "MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED",
        /// A list movie request must retain its selected movie.
        ListMovieRequestMustRetainSelectedMovie => "MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE",
        /// Approved quality profile is required.
        ApprovedQualityProfileRequired => "MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED",
        /// Approved quality profile name is required.
        ApprovedQualityProfileNameRequired => "MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED",
        /// Title was not found.
        TitleNotFound => "MEDIA_REQUEST_TITLE_NOT_FOUND",
        /// Claim extension must lengthen a finite lease into the future.
        ClaimExtensionMustLengthenFiniteLeaseIntoFuture => "MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE",
        /// A release reason is required.
        ReleaseReasonRequired => "MEDIA_REQUEST_RELEASE_REASON_REQUIRED",
        /// Lifecycle claim was not found.
        LifecycleClaimNotFound => "MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND",
        /// Media request is no longer pending.
        NoLongerPending => "MEDIA_REQUEST_NO_LONGER_PENDING",
        /// You do not own this media request.
        DoNotOwnMediaRequest => "MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST",
        /// Title already exists in the target library.
        TitleAlreadyExistsTargetLibrary => "MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY",
        /// Requested quality profile is not allowed for this library.
        RequestedQualityProfileNotAllowedLibrary => "MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY",
        /// Quality profile id is required.
        QualityProfileIdRequired => "MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED",
        /// The selected quality profile is unknown.
        QualityProfileUnknown => "MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN",
        /// Movie metadata response missing title was not found.
        MovieMetadataResponseMissingTitleNotFound => "MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND",
        /// Advanced monitoring is only valid for series and anime titles.
        AdvancedMonitoringOnlyValidSeriesAnimeTitles => "MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES",
        /// The request monitor type is not supported.
        RequestMonitorTypeUnsupported => "MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED",
        /// Advanced monitoring requires at least one season or series movie.
        MonitoringTargetRequired => "MEDIA_REQUEST_MONITORING_TARGET_REQUIRED",
    }
}
