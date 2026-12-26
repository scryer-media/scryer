//! Reasons of searching for, choosing and submitting releases.

crate::reason_codes! {
    /// Why a search, a wanted item or a release submission was refused.
    pub enum AcquisitionReason {
        /// An acquisition search is already running.
        SearchRunning => "ACQUISITION_SEARCH_RUNNING",
        /// The indexer resolved a different item; refusing to submit.
        IndexerResolvedDifferentItem => "ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM",
        /// The indexer resolved a different page; refusing to submit.
        IndexerResolvedDifferentPage => "ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE",
        /// Canonical download submission requires a download id.
        CanonicalDownloadSubmissionRequiresDownloadId => "ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID",
        /// The selected library is unavailable or incompatible with this endpoint.
        SelectedLibraryUnavailableIncompatibleEndpoint => "ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT",
        /// Matched title was not found.
        MatchedTitleNoLongerExistsNotFound => "ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND",
        /// Release URL or flag list exceeds the input limit.
        ReleaseUrlFlagListExceedsInputLimit => "ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT",
        /// Release name and source are required and must be bounded.
        ReleaseNameSourceRequiredInvalid => "ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID",
        /// Release size must not be negative.
        ReleaseSizeOutOfRange => "ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE",
        /// A magnet requires the torrent protocol.
        MagnetRequiresTorrentProtocol => "ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL",
        /// Release download URL is invalid.
        ReleaseDownloadUrlInvalid => "ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID",
        /// Release URL must use HTTP, HTTPS, or a valid magnet.
        ReleaseUrlInvalid => "ACQUISITION_RELEASE_URL_INVALID",
        /// Unsupported release flag.
        ReleaseFlagUnsupported => "ACQUISITION_RELEASE_FLAG_UNSUPPORTED",
        /// Download submission was not found.
        DownloadSubmissionNotFound => "ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND",
        /// Wanted item was not found.
        WantedItemNotFound => "ACQUISITION_WANTED_ITEM_NOT_FOUND",
        /// Title was not found.
        TitleNotFound => "ACQUISITION_TITLE_NOT_FOUND",
        /// Acquisition is paused for content covered by this release. Resume it before searching.
        PausedContentCoveredRelease => "ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE",
        /// Title has no name or external IDs.
        TitleNoNameExternalIds => "ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS",
        /// Season and episode are required.
        SeasonEpisodeRequired => "ACQUISITION_SEASON_EPISODE_REQUIRED",
        /// Season and episode must include numeric values.
        SeasonEpisodeInvalid => "ACQUISITION_SEASON_EPISODE_INVALID",
        /// Invalid season value.
        SeasonValueInvalid => "ACQUISITION_SEASON_VALUE_INVALID",
        /// Invalid episode value.
        EpisodeValueInvalid => "ACQUISITION_EPISODE_VALUE_INVALID",
        /// Season pack search subject has no searchable title or external IDs.
        SeasonPackSearchSubjectNoSearchableTitleExternalIds => "ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS",
        /// Series movie search subject has no searchable title.
        SeriesMovieSearchSubjectNoSearchableTitle => "ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE",
        /// Season must be a whole number.
        SeasonInvalid => "ACQUISITION_SEASON_INVALID",
        /// Automatic search requires a title and cannot select a Wanted item.
        AutomaticSearchRequiresTitleCannotSelectWantedItem => "ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM",
        /// Another search is running. Wait for it to finish or cancel it before starting this search.
        AnotherSearchRunning => "ACQUISITION_ANOTHER_SEARCH_RUNNING",
        /// Lifecycle Search dispatch requires a preallocated job run id.
        LifecycleSearchDispatchRequiresPreallocatedJobRunId => "ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID",
        /// Lifecycle Search dispatch requires an accepted receipt intent.
        LifecycleSearchDispatchRequiresAcceptedReceiptIntent => "ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT",
        /// Recovery search job was not found.
        RecoverySearchJobNotFound => "ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND",
        /// Unsupported saved search version.
        SearchVersionUnsupported => "ACQUISITION_SEARCH_VERSION_UNSUPPORTED",
        /// Invalid saved wanted kind.
        WantedKindInvalid => "ACQUISITION_WANTED_KIND_INVALID",
        /// Invalid saved search facet.
        SearchFacetInvalid => "ACQUISITION_SEARCH_FACET_INVALID",
        /// Search actor is unavailable.
        SearchActorUnavailable => "ACQUISITION_SEARCH_ACTOR_UNAVAILABLE",
        /// Search actor no longer exists.
        SearchActorNoLongerExists => "ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS",
        /// Search actor is disabled.
        SearchActorDisabled => "ACQUISITION_SEARCH_ACTOR_DISABLED",
        /// Automatic search requires a title.
        AutomaticSearchRequiresTitle => "ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE",
        /// The selected title was not found.
        TitleNoLongerExistsNotFound => "ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND",
        /// This title is being moved. Search is available when the move finishes.
        TitleBeingMovedSearchUnavailable => "ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE",
        /// The selected season no longer matches this title. Refresh the title and try again.
        SelectedSeasonNoLongerMatchesTitle => "ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE",
        /// The matching episodes are paused or already downloading. Resume paused acquisition or wait for the download to finish.
        MatchingEpisodesPausedAlreadyDownloading => "ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING",
        /// No acquisition scope for was not found.
        ScopeNotFound => "ACQUISITION_SCOPE_NOT_FOUND",
        /// Acquisition was paused while this search was waiting. Resume it before searching.
        PausedWhileSearchWaiting => "ACQUISITION_PAUSED_WHILE_SEARCH_WAITING",
        /// The download client is still finishing an earlier operation that holds this entry, such as its own delete.
        DownloadClientDeleteInProgress => "ACQUISITION_DOWNLOAD_CLIENT_DELETE_IN_PROGRESS",
        /// A search named both a title and a wanted item, and the wanted item
        /// belongs to another title.
        WantedItemOtherTitle => "ACQUISITION_WANTED_ITEM_OTHER_TITLE",
    }
}
