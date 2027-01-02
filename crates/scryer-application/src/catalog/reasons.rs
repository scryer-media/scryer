//! Reasons of adding, editing, monitoring and removing titles, their episodes,
//! files and artwork, and of searching for releases.

crate::reason_codes! {
    /// Why a request on titles, episodes, media files, artwork or release
    /// searches was refused.
    pub enum CatalogReason {
        /// The title was not found.
        TitleNotFound => "TITLE_NOT_FOUND",
        /// The artwork is not one of the title's stored artworks of that kind.
        TitleArtworkNotFound => "TITLE_ARTWORK_NOT_FOUND",
        /// The image host no longer serves the artwork, so it cannot be used.
        TitleArtworkUnavailable => "TITLE_ARTWORK_UNAVAILABLE",
        /// The artwork could not be fetched right now; nothing changed.
        TitleArtworkFetchFailed => "TITLE_ARTWORK_FETCH_FAILED",
        /// Search query is required.
        SearchQueryRequired => "CATALOG_SEARCH_QUERY_REQUIRED",
        /// A raw page read must explicitly select exactly one source.
        RawSearchPageRequiresSingleIndexer => "CATALOG_RAW_SEARCH_PAGE_REQUIRES_SINGLE_INDEXER",
        /// The adapter does not implement raw page continuation.
        RawSearchPagingUnsupported => "CATALOG_RAW_SEARCH_PAGING_UNSUPPORTED",
        /// Provide exactly one of title id or query.
        ProvideExactlyOneTitleIdQuery => "CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY",
        /// One of the selected indexers is unknown.
        IndexerUnknown => "CATALOG_INDEXER_UNKNOWN",
        /// Too many concurrent interactive searches.
        TooManyConcurrentInteractiveSearches => "CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES",
        /// Release has no usable download source.
        ReleaseNoUsableDownloadSource => "CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE",
        /// The selected download client does not exist.
        DownloadClientDoesNotExist => "CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST",
        /// The selected download client is disabled.
        DownloadClientDisabled => "CATALOG_DOWNLOAD_CLIENT_DISABLED",
        /// Select at least one release to download.
        ReleaseDownloadRequired => "CATALOG_RELEASE_DOWNLOAD_REQUIRED",
        /// At most 50 releases can be downloaded at once.
        MostReleasesDownloadedOnce => "CATALOG_MOST_RELEASES_DOWNLOADED_ONCE",
        /// This release has no usable download source.
        NoUsableDownloadSource => "CATALOG_NO_USABLE_DOWNLOAD_SOURCE",
        /// This release is a magnet link and has no file to download.
        MagnetLinkNoFileDownload => "CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD",
        /// Selected release files exceed the 64 MiB download bundle limit.
        SelectedReleaseFilesExceed64MibDownloadBundleLimit => "CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT",
        /// Interactive release search was not found.
        InteractiveReleaseSearchNotFound => "CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND",
        /// Release is no longer in this search was not found.
        ReleaseNoLongerSearchNotFound => "CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND",
        /// Movie searches cannot include season or episode.
        MovieSearchesCannotIncludeSeasonEpisode => "CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE",
        /// Series movie was not found.
        SeriesMovieNotFound => "CATALOG_SERIES_MOVIE_NOT_FOUND",
        /// Series movie does not belong to title.
        SeriesMovieDoesNotBelongTitle => "CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE",
        /// Episode searches require a season.
        EpisodeSearchesRequireSeason => "CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON",
        /// Series movie searches cannot include season or episode.
        SeriesMovieSearchesCannotIncludeSeasonEpisode => "CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE",
        /// Titles of this type have no series metadata.
        TitlesNoSeriesMetadata => "CATALOG_TITLES_NO_SERIES_METADATA",
        /// Media file was not found.
        MediaFileNotFound => "CATALOG_MEDIA_FILE_NOT_FOUND",
        /// The media file does not hold the episode it was chosen for.
        MediaFileNotLinkedToEpisode => "CATALOG_MEDIA_FILE_NOT_LINKED_TO_EPISODE",
        /// Additional-file title queueing supports only movie titles.
        AdditionalFileTitleQueueingSupportsOnlyMovieTitles => "CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES",
        /// Additional-file queueing supports only title and single-episode scopes.
        AdditionalFileQueueingSupportsOnlyTitleSingleEpisodeScopes => "CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES",
        /// Additional-file queueing does not support collection scopes yet.
        AdditionalFileQueueingDoesNotSupportCollectionScopesYet => "CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET",
        /// Additional-file queueing requires a title or episode scope.
        AdditionalFileQueueingRequiresTitleEpisodeScope => "CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE",
        /// Blocklist entry was not found.
        BlocklistEntryNotFound => "CATALOG_BLOCKLIST_ENTRY_NOT_FOUND",
        /// Additional-file queueing cannot replace existing media.
        AdditionalFileQueueingCannotReplaceExistingMedia => "CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA",
        /// Release size does not match the signed candidate.
        ReleaseSizeDoesNotMatchSignedCandidate => "CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE",
        /// Release has no protocol.
        ReleaseNoProtocol => "CATALOG_RELEASE_NO_PROTOCOL",
        /// Selected download client is not eligible.
        DownloadClientUnavailable => "CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE",
        /// A download is already queued for this title.
        DownloadAlreadyQueuedTitle => "CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE",
        /// Episode was not found.
        EpisodeNotFound => "CATALOG_EPISODE_NOT_FOUND",
        /// Episode is missing season number.
        EpisodeMissingSeasonNumber => "CATALOG_EPISODE_MISSING_SEASON_NUMBER",
        /// Episode is missing episode number.
        EpisodeMissingEpisodeNumber => "CATALOG_EPISODE_MISSING_EPISODE_NUMBER",
        /// Best-release search is not supported for collection scopes.
        BestReleaseSearchUnsupported => "CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED",
        /// Series movie link was not found.
        SeriesMovieLinkNotFound => "CATALOG_SERIES_MOVIE_LINK_NOT_FOUND",
        /// Invalid snapshot JSON.
        SnapshotJsonColumnInvalid => "CATALOG_SNAPSHOT_JSON_COLUMN_INVALID",
        /// The metadata language is not one Scryer offers.
        MetadataLanguageInvalid => "CATALOG_METADATA_LANGUAGE_INVALID",
        /// At least one title field must be provided.
        TitleFieldRequired => "CATALOG_TITLE_FIELD_REQUIRED",
        /// Changing a title facet is not supported because titles cannot move between libraries.
        ChangingTitleFacetUnsupported => "CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED",
        /// Minimum availability is only valid for movie titles.
        MinimumAvailabilityOnlyValidMovieTitles => "CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES",
        /// Minimum availability must be announced, in_cinemas, or released.
        MinimumAvailabilityInvalid => "CATALOG_MINIMUM_AVAILABILITY_INVALID",
        /// Primary movie file can only be set for movie titles, series movie files, or episode files.
        PrimaryMovieFileOnlySetMovieTitlesSeriesMovieFilesEpisodeFiles => "CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES",
        /// Movie title does not have a canonical folder path.
        MovieTitleDoesNotCanonicalFolderPath => "CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH",
        /// Selected file is outside the title's canonical movie folder.
        SelectedFileOutsideTitleSCanonicalMovieFolder => "CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER",
        /// Tvdb id must be numeric.
        TvdbIdInvalid => "CATALOG_TVDB_ID_INVALID",
        /// Smg id must be positive.
        SmgIdOutOfRange => "CATALOG_SMG_ID_OUT_OF_RANGE",
        /// A title identity is required.
        TitleIdentityRequired => "CATALOG_TITLE_IDENTITY_REQUIRED",
        /// Movie metadata response missing title was not found.
        MovieMetadataResponseMissingTitleNotFound => "CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND",
        /// This external id is already assigned to another title.
        IdAlreadyAssignedTitle => "CATALOG_ID_ALREADY_ASSIGNED_TITLE",
        /// Unsupported title facet.
        TitleFacetUnsupported => "CATALOG_TITLE_FACET_UNSUPPORTED",
        /// A deletion is already running for this media file.
        MediaFileDeletionAlreadyRunning => "CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING",
        /// Delete preview confirmation is required before deleting files on disk.
        DeletePreviewConfirmationRequiredBeforeDeletingFilesDisk => "CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK",
        /// Library was not found.
        LibraryNotFound => "CATALOG_LIBRARY_NOT_FOUND",
        /// RootFolderId must reference a root on the title library.
        RootfolderidMustReferenceRootTitleLibrary => "CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY",
        /// Title library must have at least one root folder.
        RootRequired => "CATALOG_ROOT_REQUIRED",
        /// A pending rename refers to a title tag that no longer exists.
        PendingRenameRefersMissingTitleTag => "CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG",
        /// A title tag changed while its rename was pending.
        TitleTagChangedWhileRenamePending => "CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING",
        /// At least one tag to add or remove must be provided.
        TagAddRemoveRequired => "CATALOG_TAG_ADD_REMOVE_REQUIRED",
        /// At least one title must be provided.
        TitleRequired => "CATALOG_TITLE_REQUIRED",
        /// At least one series movie must be provided.
        SeriesMovieRequired => "CATALOG_SERIES_MOVIE_REQUIRED",
        /// This is not a defined tag; an administrator has to add it in Settings before it can be applied.
        NotDefinedTag => "CATALOG_NOT_DEFINED_TAG",
        /// A tag is listed both to add and to remove; choose one.
        ListedBothAddRemove => "CATALOG_LISTED_BOTH_ADD_REMOVE",
        /// A title can carry at most 50 tags; this change would leave it with more.
        TitleCarryMostTags => "CATALOG_TITLE_CARRY_MOST_TAGS",
        /// Collection was not found.
        CollectionNotFound => "CATALOG_COLLECTION_NOT_FOUND",
        /// A configured quality profile is missing from the catalog.
        ConfiguredQualityProfileMissingCatalog => "CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG",
        /// No quality profile is configured; choose a global, category, library, or title profile.
        NoQualityProfileNotConfigured => "CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED",
        /// The existing download is no longer safe to replace.
        ExistingDownloadNoLongerSafeReplace => "CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE",
        /// Snapshot title is missing or ambiguous.
        SnapshotTitleMissingAmbiguous => "CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS",
        /// Snapshot title no longer exists.
        SnapshotTitleNoLongerExists => "CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS",
        /// Collection type is required.
        CollectionTypeRequired => "CATALOG_COLLECTION_TYPE_REQUIRED",
        /// Unknown collection type.
        CollectionTypeUnknown => "CATALOG_COLLECTION_TYPE_UNKNOWN",
        /// Collection index is required.
        CollectionIndexRequired => "CATALOG_COLLECTION_INDEX_REQUIRED",
        /// At least one collection field must be provided.
        CollectionFieldRequired => "CATALOG_COLLECTION_FIELD_REQUIRED",
        /// Episode type is required.
        EpisodeTypeRequired => "CATALOG_EPISODE_TYPE_REQUIRED",
        /// Unknown episode type.
        EpisodeTypeUnknown => "CATALOG_EPISODE_TYPE_UNKNOWN",
        /// At least one episode field must be provided.
        EpisodeFieldRequired => "CATALOG_EPISODE_FIELD_REQUIRED",
        /// Title name is required.
        TitleNameRequired => "CATALOG_TITLE_NAME_REQUIRED",
        /// SMG has no series for this title.
        SmgNoSeriesNotFound => "CATALOG_SMG_NO_SERIES_NOT_FOUND",
        /// Movie entity was not found.
        MovieEntityNotFound => "CATALOG_MOVIE_ENTITY_NOT_FOUND",
        /// The title tag is invalid.
        TagInvalid => "CATALOG_TAG_INVALID",
        /// One episode monitoring change named more distinct episodes than it
        /// accepts. Carries [`EPISODE_MONITOR_BATCH_MAX_IDS_FACT`](crate::error_reasons::catalog::EPISODE_MONITOR_BATCH_MAX_IDS_FACT) and
        /// [`EPISODE_MONITOR_BATCH_REQUESTED_IDS_FACT`](crate::error_reasons::catalog::EPISODE_MONITOR_BATCH_REQUESTED_IDS_FACT).
        EpisodeMonitorBatchTooLarge => "CATALOG_EPISODE_MONITOR_BATCH_TOO_LARGE",
        /// One episode monitoring change named episodes that do not exist.
        /// Carries [`EPISODE_MONITOR_BATCH_UNKNOWN_IDS_FACT`](crate::error_reasons::catalog::EPISODE_MONITOR_BATCH_UNKNOWN_IDS_FACT).
        EpisodeMonitorBatchUnknownEpisodes => "CATALOG_EPISODE_MONITOR_BATCH_UNKNOWN_EPISODES",
    }
}
