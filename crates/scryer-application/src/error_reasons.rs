//! Stable conditions owned by application policy. Sentences remain display-only.

pub mod metadata_gateway {
    pub const ALL: &[&str] = &[
        crate::MetadataGatewayReason::ClockSkew.code(),
        crate::MetadataGatewayReason::QueueFull.code(),
    ];
}

pub mod indexer_clients {
    pub const ALL: &[&str] = &[
        crate::IndexerClientReason::InteractiveSessionRequired.code(),
        crate::IndexerClientReason::AllPermissionsRequired.code(),
        crate::IndexerClientReason::EnableRequiresKey.code(),
        crate::IndexerClientReason::KeyInvalid.code(),
        crate::IndexerClientReason::Unavailable.code(),
        crate::IndexerClientReason::NotFound.code(),
        crate::IndexerClientReason::ConfigurationChanged.code(),
        crate::IndexerClientReason::NameInvalid.code(),
        crate::IndexerClientReason::GrantInvalid.code(),
        crate::IndexerClientReason::RevisionExhausted.code(),
        crate::IndexerClientReason::ProtocolForbidden.code(),
        crate::IndexerClientReason::SearchUnsupported.code(),
        crate::IndexerClientReason::CategoryInvalid.code(),
        crate::IndexerClientReason::SourceChanged.code(),
        crate::IndexerClientReason::RequestInvalid.code(),
        crate::IndexerClientReason::CredentialsAmbiguous.code(),
        crate::IndexerClientReason::ReferenceInvalid.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    #[test]
    fn reasons_are_distinct_and_area_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for reason in ALL {
            assert!(reason.starts_with("INDEXER_CLIENTS_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
            assert!(seen.insert(reason));
        }
    }
}

pub mod raw_search {
    pub const ALL: &[&str] = &[
        crate::RawSearchReason::RetainedStateFull.code(),
        crate::RawSearchReason::CursorRepeated.code(),
        crate::RawSearchReason::CursorInvalid.code(),
        crate::RawSearchReason::OffsetInvalid.code(),
        crate::RawSearchReason::Cancelled.code(),
        crate::RawSearchReason::HistoryExpired.code(),
        crate::RawSearchReason::AllSourcesLimited.code(),
        crate::RawSearchReason::NoSourceSucceeded.code(),
        crate::RawSearchReason::SearchFailed.code(),
        crate::RawSearchReason::RecentPagingWithRssCatchUp.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    #[test]
    fn reasons_are_distinct_and_area_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for reason in ALL {
            assert!(reason.starts_with("RAW_SEARCH_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
            assert!(seen.insert(reason));
        }
    }
}

pub mod library {
    crate::reason_codes! {
        /// What a library or root still holds that keeps it from being removed.
        pub enum HeldLibraryReason {
            /// A title of the library, or of the root being removed, has a stored
            /// media type this version cannot read.
            UnreadableTitles => "LIBRARY_HOLDS_UNREADABLE_TITLES",
        }
    }

    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        HeldLibraryReason::UnreadableTitles.code(),
        crate::LibraryReason::TemplateQualityProfileTokenRequired.code(),
        crate::LibraryReason::TemplateQualityProfileTokenAfterDot.code(),
        crate::LibraryReason::ScanAlreadyRunning.code(),
        crate::LibraryReason::RootDuplicated.code(),
        crate::LibraryReason::RootAlreadyAssigned.code(),
        crate::LibraryReason::RootCannotUsed.code(),
        crate::LibraryReason::ResourceNotFound.code(),
        crate::LibraryReason::NameRequired.code(),
        crate::LibraryReason::RootRequired.code(),
        crate::LibraryReason::RootTitlesBusy.code(),
        crate::LibraryReason::RootIdRequired.code(),
        crate::LibraryReason::RootRemovalNotAcknowledged.code(),
        crate::LibraryReason::RootRemovalMismatch.code(),
        crate::LibraryReason::RootIdDuplicated.code(),
        crate::LibraryReason::NameTaken.code(),
        crate::LibraryReason::DefaultLibrariesCannotDeleted.code(),
        crate::LibraryReason::DeletionAlreadyRunning.code(),
        crate::LibraryReason::ScanSessionNotFound.code(),
        crate::LibraryReason::ScanCancelUnavailable.code(),
        crate::LibraryReason::RootsNotConfigured.code(),
        crate::LibraryReason::PathNotDirectory.code(),
        crate::LibraryReason::DefaultLibraryNotFound.code(),
        crate::LibraryReason::RequestedFacetDoesNotMatchTitleFacet.code(),
        crate::LibraryReason::RenamerDisabled.code(),
        crate::LibraryReason::RenameStalePlan.code(),
        crate::LibraryReason::NumberingChangeRequiresRename.code(),
        crate::LibraryReason::NumberingSwitchPlanBlocked.code(),
        crate::LibraryReason::LayoutNotWritten.code(),
        crate::LibraryReason::NumberingRestoreFailed.code(),
        crate::LibraryReason::NumberingChoiceNotPending.code(),
        crate::LibraryReason::FolderNotTitleBoundary.code(),
        crate::LibraryReason::PathOutsideLibraryRoot.code(),
        crate::LibraryReason::PathComponentInvalid.code(),
        crate::LibraryReason::TemplateIdentityTokenRequired.code(),
        crate::LibraryReason::EpisodeFolderOptionalGroupInvalid.code(),
        crate::LibraryReason::UnclosedEpisodeFolderToken.code(),
        crate::LibraryReason::EpisodeFolderPatternInvalid.code(),
        crate::LibraryReason::TemplateBracesUnbalanced.code(),
        crate::LibraryReason::TemplateTokenUnsupported.code(),
        crate::LibraryReason::TemplateRequired.code(),
        crate::LibraryReason::PendingImportPathInvalid.code(),
        crate::LibraryReason::PendingImportFileUnavailable.code(),
        crate::LibraryReason::PendingImportPathNotFile.code(),
        crate::LibraryReason::FolderOwnershipConflict.code(),
        crate::LibraryReason::PendingImportAlreadyBeingResolved.code(),
        crate::LibraryReason::PendingImportPathFolderNotFileSoCannotBoundEpisodes.code(),
        crate::LibraryReason::PendingImportIdRequired.code(),
        crate::LibraryReason::PendingImportIgnoreBatchTooLarge.code(),
        crate::LibraryReason::PendingImportNotFound.code(),
        crate::LibraryReason::PendingImportRequiresExplicitEpisodeBinding.code(),
        crate::LibraryReason::TitleIdentityRequired.code(),
        crate::LibraryReason::TitleAlreadyExistsLibrary.code(),
        crate::LibraryReason::PendingImportPathUnavailable.code(),
        crate::LibraryReason::PendingImportPathNotFileDirectory.code(),
        crate::LibraryReason::PendingImportDirectoryContainsNoFilesAttach.code(),
        crate::LibraryReason::PendingImportPathNoParentFolder.code(),
        crate::LibraryReason::FailedAttachPendingImportFileSelectedMovie.code(),
        crate::LibraryReason::PendingImportDoesNotKnownTitle.code(),
        crate::LibraryReason::CollectionDoesNotBelongTitle.code(),
        crate::LibraryReason::EpisodeSelectionRequired.code(),
        crate::LibraryReason::OneMoreSelectedEpisodesDoNotBelongTargetTitle.code(),
        crate::LibraryReason::FailedBindPendingImportFileSelectedEpisodes.code(),
        crate::LibraryReason::RecycleEntryIdNotValidOpaqueId.code(),
        crate::LibraryReason::SymlinkRefused.code(),
        crate::LibraryReason::RegularFileRequired.code(),
        crate::LibraryReason::RecycleBinPathUnsafe.code(),
        crate::LibraryReason::MediaRootRequired.code(),
        crate::LibraryReason::DestinationOccupied.code(),
        crate::LibraryReason::EpisodeIdRequired.code(),
        crate::LibraryReason::ScopedPolicyDeletionCannotRemoveDirectories.code(),
        crate::LibraryReason::LifecycleDeletionTargetsChanged.code(),
        crate::LibraryReason::LifecycleDeletionFileChanged.code(),
        crate::LibraryReason::LifecycleDeletionFingerprintChanged.code(),
        crate::LibraryReason::ExternalSubtitleNotFound.code(),
        crate::LibraryReason::OnlyProviderBackedDownloadedSubtitlesBlocklisted.code(),
        crate::LibraryReason::MediaFileNotFound.code(),
        crate::LibraryReason::RecordedMediaPathOutsideTitleSOwnedFolder.code(),
        crate::LibraryReason::TitleFolderOverlapsAnotherTitle.code(),
        crate::LibraryReason::RecordedSubtitlePathOutsideTitleSOwnedFolder.code(),
        crate::LibraryReason::RecordedMediaPathNoFolder.code(),
        crate::LibraryReason::TitleNoRecordedMedia.code(),
        crate::LibraryReason::BatchSizeOutOfRange.code(),
        crate::LibraryReason::TitleDirectoryNotDirectory.code(),
        crate::LibraryReason::TitleNoOwnedFolder.code(),
        crate::LibraryReason::OwnedFolderUnavailable.code(),
        crate::LibraryReason::ScanUnsupported.code(),
        crate::LibraryReason::TitleLibraryScanOnlySupportedEpisodicTitles.code(),
        crate::LibraryReason::SelectedFolderOrganizingFolderMixedTitleLayout.code(),
        crate::LibraryReason::MediaIdentityConflictsProposedTitleFolder.code(),
        crate::LibraryReason::LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning.code(),
        crate::LinkedFolderReason::TargetInLibrary.code(),
        crate::LinkedFolderReason::TargetInTitleFolder.code(),
        crate::LinkedFolderReason::TargetUnavailable.code(),
        crate::LinkedFolderReason::LinksNotSupported.code(),
        crate::LinkedFolderReason::ConversionFailed.code(),
        crate::LibraryReason::AutomaticTitleDiscoveryDepthLimitReached.code(),
        crate::LibraryReason::DestinationFolderContainsIndependentUnresolvedTitleBoundary.code(),
        crate::LibraryReason::TitleRequired.code(),
        crate::LibraryReason::TitleIdRenameRequestDuplicated.code(),
        crate::LibraryReason::RenameAlreadyRunning.code(),
        crate::LibraryReason::DeleteTargetParentRequired.code(),
        crate::LibraryReason::DeleteTargetOutsideRoots.code(),
        crate::LibraryReason::ConfiguredRootFolderInvalid.code(),
        crate::LibraryReason::NoRootFoldersUnavailable.code(),
        crate::LibraryReason::PathInvalid.code(),
        crate::LibraryReason::PathCannotEscapeRoot.code(),
        crate::LibraryReason::DeleteTargetNotFile.code(),
        crate::LibraryReason::RenamePathOutsideRoot.code(),
        crate::LibraryReason::RenameFoldersOverlap.code(),
        crate::LibraryReason::RenameAdditionalFolderMoveBlocked.code(),
        crate::LibraryReason::TemplateOptionalGroupInvalid.code(),
        crate::LibraryReason::ScanFolderBoundaryInvalid.code(),
        crate::LibraryReason::DefaultMonitorTypeInvalid.code(),
    ];

    /// Ids of the stored roots an edit drops without listing them as removed.
    pub const ROOT_REMOVAL_UNACKNOWLEDGED_IDS_FACT: &str = "unacknowledgedRootIds";
    /// Paths of those roots, in the same order as their ids.
    pub const ROOT_REMOVAL_UNACKNOWLEDGED_PATHS_FACT: &str = "unacknowledgedRootPaths";
    /// Ids listed as removed that the edit keeps or the library does not have.
    pub const ROOT_REMOVAL_MISMATCHED_IDS_FACT: &str = "mismatchedRootIds";
    /// The most distinct pending imports one bulk ignore accepts.
    pub const PENDING_IMPORT_IGNORE_MAX_IDS_FACT: &str = "maxPendingImportIds";
    /// How many distinct pending imports the refused bulk ignore named.
    pub const PENDING_IMPORT_IGNORE_REQUESTED_IDS_FACT: &str = "requestedPendingImportIds";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[
        ROOT_REMOVAL_UNACKNOWLEDGED_IDS_FACT,
        ROOT_REMOVAL_UNACKNOWLEDGED_PATHS_FACT,
        ROOT_REMOVAL_MISMATCHED_IDS_FACT,
        PENDING_IMPORT_IGNORE_MAX_IDS_FACT,
        PENDING_IMPORT_IGNORE_REQUESTED_IDS_FACT,
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod external_import {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::ExternalImportReason::SourceUnreachable.code(),
        crate::ExternalImportReason::SourceUnauthorized.code(),
        crate::ExternalImportReason::SourceRateLimited.code(),
        crate::ExternalImportReason::SourceEndpointMissing.code(),
        crate::ExternalImportReason::SourceUnexpectedResponse.code(),
        crate::ExternalImportReason::SourceResponseTooLarge.code(),
        crate::ExternalImportReason::SessionGone.code(),
        crate::ExternalImportReason::CouldNotDetermineVersion.code(),
        crate::ExternalImportReason::VersionExpectedMajorNewerUnsupported.code(),
        crate::ExternalImportReason::DidNotReportApiVersion.code(),
        crate::ExternalImportReason::ApiVersionExpectedOneUnsupported.code(),
        crate::ExternalImportReason::SourceUrlQueryOrFragment.code(),
        crate::ExternalImportReason::InvalidHost.code(),
        crate::ExternalImportReason::SourceApplicationMismatch.code(),
        crate::ExternalImportReason::SourceUrlInvalid.code(),
    ];
}

pub mod catalog {
    crate::reason_codes! {
        /// Why SMG has no metadata yet for a series that only the anime
        /// catalogues know.
        pub enum AnimeSeriesReason {
            /// SMG is fetching the series; its metadata comes later.
            Pending => "CATALOG_ANIME_SERIES_PENDING",
            /// AniDB lists the id but serves no record for it now. SMG asks
            /// again by itself.
            AniDbRecordUnavailable => "CATALOG_ANIME_SERIES_ANIDB_RECORD_UNAVAILABLE",
            /// AniDB has no anime with this id.
            AniDbIdUnknown => "CATALOG_ANIME_SERIES_ANIDB_ID_UNKNOWN",
            /// MyAnimeList has no anime with this id.
            MalIdUnknown => "CATALOG_ANIME_SERIES_MAL_ID_UNKNOWN",
            /// SMG does not add series from the anime catalogues for now.
            CreateDisabled => "CATALOG_ANIME_SERIES_CREATE_DISABLED",
        }
    }

    impl AnimeSeriesReason {
        /// The reason behind an unresolved title resolution; `None` when the
        /// answer says nothing about an anime-only series.
        pub fn from_resolution(
            reference: &crate::SeriesTitleRef,
            reason: crate::TitleResolutionReason,
        ) -> Option<Self> {
            use crate::TitleResolutionReason as Resolution;
            match reason {
                Resolution::AnimePending => Some(Self::Pending),
                Resolution::AniDbRecordUnavailable => Some(Self::AniDbRecordUnavailable),
                Resolution::AniDbUnknown => Some(Self::AniDbIdUnknown),
                Resolution::MalUnknown => Some(Self::MalIdUnknown),
                Resolution::AnimeCreateDisabled => Some(Self::CreateDisabled),
                // Shared with series of the other catalogues: only a series SMG
                // would have started from this ref is one to wait for.
                Resolution::TemporarilyUnavailable | Resolution::CreateLimit => {
                    reference.is_anime_creatable().then_some(Self::Pending)
                }
                Resolution::Id
                | Resolution::ExternalId
                | Resolution::Created
                | Resolution::NotFound
                | Resolution::KindMismatch
                | Resolution::CreateDisabled
                | Resolution::TmdbNotFound
                | Resolution::Unknown => None,
            }
        }

        /// Whether the series can still arrive without anyone acting.
        pub const fn is_waiting(self) -> bool {
            match self {
                Self::Pending | Self::AniDbRecordUnavailable | Self::CreateDisabled => true,
                Self::AniDbIdUnknown | Self::MalIdUnknown => false,
            }
        }

        /// The refusal that carries this reason.
        pub fn refusal(self) -> crate::AppError {
            self.refusal_with(self.sentence().to_string())
        }

        /// The refusal that carries this reason, with a sentence already
        /// written for it.
        pub(crate) fn refusal_with(self, message: String) -> crate::AppError {
            match self.retry_after() {
                Some(retry_after) => crate::AppError::TemporaryUnavailable {
                    message,
                    reason: Some(self.code()),
                    retry_after: Some(retry_after),
                    rate_limit_cooldown: crate::RateLimitCooldownAction::None,
                },
                None => crate::AppError::not_found_reason(self, message),
            }
        }

        /// How long to leave the series alone before asking SMG again; `None`
        /// when asking again cannot help.
        const fn retry_after(self) -> Option<std::time::Duration> {
            match self {
                Self::Pending => Some(std::time::Duration::from_mins(5)),
                Self::AniDbRecordUnavailable | Self::CreateDisabled => {
                    Some(std::time::Duration::from_hours(24))
                }
                Self::AniDbIdUnknown | Self::MalIdUnknown => None,
            }
        }

        const fn sentence(self) -> &'static str {
            match self {
                Self::Pending => "the metadata service is still fetching this series",
                Self::AniDbRecordUnavailable => "AniDB has no record to serve for this series now",
                Self::AniDbIdUnknown => "AniDB has no anime with this id",
                Self::MalIdUnknown => "MyAnimeList has no anime with this id",
                Self::CreateDisabled => {
                    "the metadata service does not add series from the anime catalogues for now"
                }
            }
        }
    }

    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        AnimeSeriesReason::Pending.code(),
        AnimeSeriesReason::AniDbRecordUnavailable.code(),
        AnimeSeriesReason::AniDbIdUnknown.code(),
        AnimeSeriesReason::MalIdUnknown.code(),
        AnimeSeriesReason::CreateDisabled.code(),
        crate::CatalogReason::EpisodeMonitorBatchTooLarge.code(),
        crate::CatalogReason::EpisodeMonitorBatchUnknownEpisodes.code(),
        crate::CatalogReason::TagInvalid.code(),
        crate::CatalogReason::TitleNotFound.code(),
        crate::CatalogReason::SearchQueryRequired.code(),
        crate::CatalogReason::RawSearchPageRequiresSingleIndexer.code(),
        crate::CatalogReason::RawSearchPagingUnsupported.code(),
        crate::CatalogReason::ProvideExactlyOneTitleIdQuery.code(),
        crate::CatalogReason::IndexerUnknown.code(),
        crate::CatalogReason::TooManyConcurrentInteractiveSearches.code(),
        crate::CatalogReason::ReleaseNoUsableDownloadSource.code(),
        crate::CatalogReason::DownloadClientDoesNotExist.code(),
        crate::CatalogReason::DownloadClientDisabled.code(),
        crate::CatalogReason::ReleaseDownloadRequired.code(),
        crate::CatalogReason::MostReleasesDownloadedOnce.code(),
        crate::CatalogReason::NoUsableDownloadSource.code(),
        crate::CatalogReason::MagnetLinkNoFileDownload.code(),
        crate::CatalogReason::SelectedReleaseFilesExceed64MibDownloadBundleLimit.code(),
        crate::CatalogReason::InteractiveReleaseSearchNotFound.code(),
        crate::CatalogReason::ReleaseNoLongerSearchNotFound.code(),
        crate::CatalogReason::MovieSearchesCannotIncludeSeasonEpisode.code(),
        crate::CatalogReason::SeriesMovieNotFound.code(),
        crate::CatalogReason::SeriesMovieDoesNotBelongTitle.code(),
        crate::CatalogReason::EpisodeSearchesRequireSeason.code(),
        crate::CatalogReason::SeriesMovieSearchesCannotIncludeSeasonEpisode.code(),
        crate::CatalogReason::TitlesNoSeriesMetadata.code(),
        crate::CatalogReason::MediaFileNotFound.code(),
        crate::CatalogReason::MediaFileNotLinkedToEpisode.code(),
        crate::CatalogReason::AdditionalFileTitleQueueingSupportsOnlyMovieTitles.code(),
        crate::CatalogReason::AdditionalFileQueueingSupportsOnlyTitleSingleEpisodeScopes.code(),
        crate::CatalogReason::AdditionalFileQueueingDoesNotSupportCollectionScopesYet.code(),
        crate::CatalogReason::AdditionalFileQueueingRequiresTitleEpisodeScope.code(),
        crate::CatalogReason::BlocklistEntryNotFound.code(),
        crate::CatalogReason::AdditionalFileQueueingCannotReplaceExistingMedia.code(),
        crate::CatalogReason::TitleArtworkNotFound.code(),
        crate::CatalogReason::TitleArtworkUnavailable.code(),
        crate::CatalogReason::TitleArtworkFetchFailed.code(),
        crate::CatalogReason::ReleaseSizeDoesNotMatchSignedCandidate.code(),
        crate::CatalogReason::ReleaseNoProtocol.code(),
        crate::CatalogReason::DownloadClientUnavailable.code(),
        crate::CatalogReason::DownloadAlreadyQueuedTitle.code(),
        crate::CatalogReason::EpisodeNotFound.code(),
        crate::CatalogReason::EpisodeMissingSeasonNumber.code(),
        crate::CatalogReason::EpisodeMissingEpisodeNumber.code(),
        crate::CatalogReason::BestReleaseSearchUnsupported.code(),
        crate::CatalogReason::SeriesMovieLinkNotFound.code(),
        crate::CatalogReason::SnapshotJsonColumnInvalid.code(),
        crate::CatalogReason::MetadataLanguageInvalid.code(),
        crate::CatalogReason::TitleFieldRequired.code(),
        crate::CatalogReason::ChangingTitleFacetUnsupported.code(),
        crate::CatalogReason::MinimumAvailabilityOnlyValidMovieTitles.code(),
        crate::CatalogReason::MinimumAvailabilityInvalid.code(),
        crate::CatalogReason::PrimaryMovieFileOnlySetMovieTitlesSeriesMovieFilesEpisodeFiles.code(),
        crate::CatalogReason::MovieTitleDoesNotCanonicalFolderPath.code(),
        crate::CatalogReason::SelectedFileOutsideTitleSCanonicalMovieFolder.code(),
        crate::CatalogReason::TvdbIdInvalid.code(),
        crate::CatalogReason::SmgIdOutOfRange.code(),
        crate::CatalogReason::TitleIdentityRequired.code(),
        crate::CatalogReason::MovieMetadataResponseMissingTitleNotFound.code(),
        crate::CatalogReason::IdAlreadyAssignedTitle.code(),
        crate::CatalogReason::TitleFacetUnsupported.code(),
        crate::CatalogReason::MediaFileDeletionAlreadyRunning.code(),
        crate::CatalogReason::DeletePreviewConfirmationRequiredBeforeDeletingFilesDisk.code(),
        crate::CatalogReason::LibraryNotFound.code(),
        crate::CatalogReason::RootfolderidMustReferenceRootTitleLibrary.code(),
        crate::CatalogReason::RootRequired.code(),
        crate::CatalogReason::PendingRenameRefersMissingTitleTag.code(),
        crate::CatalogReason::TitleTagChangedWhileRenamePending.code(),
        crate::CatalogReason::TagAddRemoveRequired.code(),
        crate::CatalogReason::TitleRequired.code(),
        crate::CatalogReason::SeriesMovieRequired.code(),
        crate::CatalogReason::NotDefinedTag.code(),
        crate::CatalogReason::ListedBothAddRemove.code(),
        crate::CatalogReason::TitleCarryMostTags.code(),
        crate::CatalogReason::CollectionNotFound.code(),
        crate::CatalogReason::ConfiguredQualityProfileMissingCatalog.code(),
        crate::CatalogReason::NoQualityProfileNotConfigured.code(),
        crate::CatalogReason::ExistingDownloadNoLongerSafeReplace.code(),
        crate::CatalogReason::SnapshotTitleMissingAmbiguous.code(),
        crate::CatalogReason::SnapshotTitleNoLongerExists.code(),
        crate::CatalogReason::CollectionTypeRequired.code(),
        crate::CatalogReason::CollectionTypeUnknown.code(),
        crate::CatalogReason::CollectionIndexRequired.code(),
        crate::CatalogReason::CollectionFieldRequired.code(),
        crate::CatalogReason::EpisodeTypeRequired.code(),
        crate::CatalogReason::EpisodeTypeUnknown.code(),
        crate::CatalogReason::EpisodeFieldRequired.code(),
        crate::CatalogReason::TitleNameRequired.code(),
        crate::CatalogReason::SmgNoSeriesNotFound.code(),
        crate::CatalogReason::MovieEntityNotFound.code(),
    ];

    /// The most distinct episodes one monitoring change accepts.
    pub const EPISODE_MONITOR_BATCH_MAX_IDS_FACT: &str = "maxEpisodeIds";
    /// How many distinct episodes the refused monitoring change named.
    pub const EPISODE_MONITOR_BATCH_REQUESTED_IDS_FACT: &str = "requestedEpisodeIds";
    /// The requested episode ids that match no episode, in request order.
    pub const EPISODE_MONITOR_BATCH_UNKNOWN_IDS_FACT: &str = "unknownEpisodeIds";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[
        EPISODE_MONITOR_BATCH_MAX_IDS_FACT,
        EPISODE_MONITOR_BATCH_REQUESTED_IDS_FACT,
        EPISODE_MONITOR_BATCH_UNKNOWN_IDS_FACT,
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod security {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::SecurityReason::ExternalAccountLinkFailed.code(),
        crate::SecurityReason::ReleaseTokenExpired.code(),
        crate::SecurityReason::ReleaseTokenInvalid.code(),
        crate::SecurityReason::ExternalAccountLinkedElsewhere.code(),
        crate::SecurityReason::ExternalAccountIdentityMismatch.code(),
        crate::SecurityReason::ConnectionNotConfigured.code(),
        crate::SecurityReason::ConnectionDisabled.code(),
        crate::SecurityReason::NotEnabled.code(),
        crate::SecurityReason::PlexServerDiscoveryRequiredBeforeUsingPlexAuth.code(),
        crate::SecurityReason::VerifiedExternalIdentityProviderDidNotMatchRequestedProvider.code(),
        crate::SecurityReason::VerifiedExternalIdentityConnectionDidNotMatchRequestedConnection
            .code(),
        crate::SecurityReason::UserNotFound.code(),
        crate::SecurityReason::JellyfinInvitesRequireSelectingJellyfinUserPicker.code(),
        crate::SecurityReason::JellyfinInviteApiKeyRequired.code(),
        crate::SecurityReason::SelectedJellyfinUserNotFoundConfiguredServer.code(),
        crate::SecurityReason::JellyfinAccountAlreadyLinkedInvited.code(),
        crate::SecurityReason::PlexInvitesRequireSelectingPlexUserPicker.code(),
        crate::SecurityReason::PlexInviteTokenRequired.code(),
        crate::SecurityReason::SelectedPlexUserNotFoundConfiguredAccount.code(),
        crate::SecurityReason::PlexAccountAlreadyLinkedInvited.code(),
        crate::SecurityReason::EmbyInvitesRequireSelectingEmbyUserPicker.code(),
        crate::SecurityReason::EmbyInvitesRequireSavedIntegrationApiKey.code(),
        crate::SecurityReason::SelectedEmbyUserNotFoundConfiguredServer.code(),
        crate::SecurityReason::EmbyAccountAlreadyLinkedInvited.code(),
        crate::SecurityReason::EmbySignFailed.code(),
        crate::SecurityReason::EmbyConnectionNoVerifiedServerIdentity.code(),
        crate::SecurityReason::EmbyConnectSignDisabledConnection.code(),
        crate::SecurityReason::ExternalAccountDisabledInvalid.code(),
        crate::SecurityReason::JellyfinUserIdInvalid.code(),
        crate::SecurityReason::OauthGrantUnavailable.code(),
        crate::SecurityReason::OauthClientUnavailable.code(),
        crate::SecurityReason::JellyfinConnectionUnavailable.code(),
        crate::SecurityReason::JellyfinConnectionAuthorizationChanged.code(),
        crate::SecurityReason::JellyfinUserVerificationFailed.code(),
        crate::SecurityReason::JellyfinLinkAuthorizationChanged.code(),
        crate::SecurityReason::JellyfinCredentialsInvalid.code(),
        crate::SecurityReason::ExternalAccountNotInvited.code(),
        crate::SecurityReason::CredentialsUnavailable.code(),
        crate::SecurityReason::ExternalAccountDisabled.code(),
        crate::SecurityReason::CouldNotAllocateScryerUsernameExternalAccount.code(),
        crate::SecurityReason::ExternalAccountNotFound.code(),
        crate::SecurityReason::LastExternalLoginRemovalForbidden.code(),
        crate::SecurityReason::PasswordRequired.code(),
        crate::SecurityReason::ReleaseCandidateExpired.code(),
        crate::SecurityReason::PasswordOutOfRange.code(),
        crate::SecurityReason::V2PasswordHashInvalid.code(),
        crate::SecurityReason::PasswordHashVersionUnsupported.code(),
        crate::SecurityReason::ActorCapabilityClaimUnknown.code(),
        crate::SecurityReason::TokenSubjectNoLongerExists.code(),
        crate::SecurityReason::SessionDurationOutOfRange.code(),
        crate::SecurityReason::AuthenticationSessionInvalidated.code(),
        crate::SecurityReason::CannotResolveBackupDownloadSigningKeyActor.code(),
        crate::SecurityReason::CannotResolveReleaseCandidateSigningKeyActor.code(),
        crate::SecurityReason::ReleaseCandidateTokenMissingEpisodeScopeId.code(),
        crate::SecurityReason::ReleaseCandidateTokenMissingEpisodeSetScopeId.code(),
        crate::SecurityReason::ReleaseCandidateTokenEmptyEpisodeSetScope.code(),
        crate::SecurityReason::ReleaseCandidateTokenMissingCollectionScopeId.code(),
        crate::SecurityReason::ReleaseCandidateTokenMissingSeriesMovieScopeId.code(),
        crate::SecurityReason::ReleaseCandidateTokenUnknownScope.code(),
        crate::SecurityReason::ReleaseCandidateTokenRequiresSourceHint.code(),
        crate::SecurityReason::ReleaseCandidateTokenRequiresSourceTitle.code(),
        crate::SecurityReason::ReleaseCandidateTokenScopeDoesNotMatchRequest.code(),
        crate::SecurityReason::MalformedBackupDownloadToken.code(),
        crate::SecurityReason::BackupDownloadTokenSubjectEmpty.code(),
        crate::SecurityReason::BackupDownloadTokenInvalid.code(),
        crate::SecurityReason::BackupDownloadTokenKindInvalid.code(),
        crate::SecurityReason::BackupDownloadTokenSubjectDoesNotMatchActor.code(),
        crate::SecurityReason::BackupDownloadTokenFilenameDoesNotMatchRequest.code(),
        crate::SecurityReason::BackupDownloadSubjectUnknown.code(),
        crate::SecurityReason::ReleaseCandidateTokenKindInvalid.code(),
        crate::SecurityReason::ReleaseCandidateTokenSubjectDoesNotMatchActor.code(),
        crate::SecurityReason::ReleaseCandidateTokenTitleDoesNotMatchRequest.code(),
        crate::SecurityReason::ReleaseReportsSeedersBelowMinimumIndexer.code(),
        crate::SecurityReason::MalformedToken.code(),
        crate::SecurityReason::TokenSubjectUnknown.code(),
        crate::SecurityReason::TokenInvalid.code(),
        crate::SecurityReason::OauthTokenClaimsInvalid.code(),
        crate::SecurityReason::OauthTokensCannotCarryAppPermissions.code(),
        crate::SecurityReason::PasswordChangeEnrollmentTokenClaimsInvalid.code(),
        crate::SecurityReason::OauthTokensCannotCarryActorCapabilities.code(),
        crate::SecurityReason::RestrictedAuthenticationTokensCannotCarryActorCapabilities.code(),
        crate::SecurityReason::UsernameRequired.code(),
        crate::SecurityReason::CredentialsInvalid.code(),
        crate::SecurityReason::CurrentPasswordRequiredReauthentication.code(),
        crate::SecurityReason::PasswordReauthenticationUnavailableAccount.code(),
        crate::SecurityReason::CurrentPasswordInvalid.code(),
        crate::SecurityReason::TotpAlreadyEnabled.code(),
        crate::SecurityReason::TotpChallengeNotFound.code(),
        crate::SecurityReason::TotpEnrollmentChallengeExpired.code(),
        crate::SecurityReason::BackupPasswordRequiredFullBackups.code(),
        crate::SecurityReason::BackupExportRequiresConfiguredEncryptionMasterKey.code(),
        crate::SecurityReason::ManualBackupAlreadyRunning.code(),
        crate::SecurityReason::BackupFilenameInvalid.code(),
        crate::SecurityReason::BackupMetadataNotFound.code(),
        crate::SecurityReason::BackupBundleStillBeingCreated.code(),
        crate::SecurityReason::BackupBundleNotFound.code(),
        crate::SecurityReason::FailedResolveConfiguredLocalBackupTime.code(),
        crate::SecurityReason::FailedComputeNextBackupDay.code(),
        crate::SecurityReason::BackupEncryptionMetadataInvalid.code(),
        crate::SecurityReason::EncryptedBackupPayloadTruncatedInvalid.code(),
        crate::SecurityReason::FailedDecryptBackupBundle.code(),
        crate::SecurityReason::BackupBundleTableSetDoesNotMatchCurrentRestoreCatalog.code(),
        crate::SecurityReason::BackupExportRequiresNonEmptyPassword.code(),
        crate::SecurityReason::BackupBundleEncryptedRequiresPassword.code(),
        crate::SecurityReason::BackupBundleTooManyEntries.code(),
        crate::SecurityReason::BackupBundleEntryTypeUnsupported.code(),
        crate::SecurityReason::BackupBundleScratchSpaceLow.code(),
        crate::SecurityReason::LoginVerificationChallengeUnavailable.code(),
        crate::SecurityReason::LoginVerificationChallengeExpired.code(),
        crate::SecurityReason::RequestedLoginVerificationFactorUnavailable.code(),
        crate::SecurityReason::LoginVerificationUserUnavailable.code(),
        crate::SecurityReason::LoginVerificationChallengeInvalidated.code(),
        crate::SecurityReason::LoginVerificationChallengeAlreadyUsed.code(),
        crate::SecurityReason::PasskeyAuthenticationNotConfigured.code(),
        crate::SecurityReason::PasskeyAuthenticationUnavailableWhileFormLoginDisabled.code(),
        crate::SecurityReason::FailedStartPasskeyRegistration.code(),
        crate::SecurityReason::PasskeyChallengeNotFound.code(),
        crate::SecurityReason::PasskeyChallengeDoesNotBelongCurrentUser.code(),
        crate::SecurityReason::PasskeyChallengeNotRegistrationCeremony.code(),
        crate::SecurityReason::PasskeyChallengeUnexpectedRegistrationPurpose.code(),
        crate::SecurityReason::PasskeyChallengeExpired.code(),
        crate::SecurityReason::PasskeyRegistrationResponsePayloadInvalid.code(),
        crate::SecurityReason::PasskeyChallengeStoredAuthenticationCeremony.code(),
        crate::SecurityReason::FailedFinishPasskeyRegistration.code(),
        crate::SecurityReason::PasskeyCredentialIdAlreadyRegistered.code(),
        crate::SecurityReason::PasskeyReauthenticationUnavailableAccount.code(),
        crate::SecurityReason::FailedStartPasskeyAuthentication.code(),
        crate::SecurityReason::FailedStartDiscoverablePasskeyAuthentication.code(),
        crate::SecurityReason::PasskeyReauthenticationChallengeBelongsAnotherUser.code(),
        crate::SecurityReason::PasskeyChallengeNotAuthenticationCeremony.code(),
        crate::SecurityReason::PasskeyChallengeUnexpectedAuthenticationPurpose.code(),
        crate::SecurityReason::PasskeyChallengeDoesNotBelongLoginVerification.code(),
        crate::SecurityReason::PasskeyChallengeNotActorBound.code(),
        crate::SecurityReason::PasskeyChallengeSessionInvalidated.code(),
        crate::SecurityReason::PasskeyAuthenticationResponsePayloadInvalid.code(),
        crate::SecurityReason::PasskeyChallengeStoredRegistrationCeremony.code(),
        crate::SecurityReason::PasskeyCredentialNotFound.code(),
        crate::SecurityReason::PasskeyCredentialDoesNotBelongChallengeUser.code(),
        crate::SecurityReason::FailedFinishPasskeyAuthentication.code(),
        crate::SecurityReason::PasskeyCredentialChangedDuringAuthentication.code(),
        crate::SecurityReason::FailedIdentifyDiscoverablePasskeyAuthentication.code(),
        crate::SecurityReason::DiscoverablePasskeyCredentialNotFound.code(),
        crate::SecurityReason::DiscoverablePasskeyCredentialDoesNotBelongResolvedUser.code(),
        crate::SecurityReason::FailedFinishDiscoverablePasskeyAuthentication.code(),
        crate::SecurityReason::DiscoverablePasskeyCredentialChangedDuringAuthentication.code(),
        crate::SecurityReason::PasskeyFactorUnavailable.code(),
        crate::SecurityReason::PasskeyCredentialDoesNotBelongLoginVerification.code(),
        crate::SecurityReason::AnonymousReservedAuthlessAuditAttribution.code(),
        crate::SecurityReason::ReservedInstanceRecovery.code(),
        crate::SecurityReason::AdminUsernameRequired.code(),
        crate::SecurityReason::AdminPasswordRequired.code(),
        crate::SecurityReason::AdminDisabledScryerDisableDefaultAdmin.code(),
        crate::SecurityReason::ScryerAdminUsernameMustNameNonReservedLocalAdministrator.code(),
        crate::SecurityReason::AdminResetPasswordRequired.code(),
        crate::SecurityReason::CannotProvisionSelectAdminWhileScryerDisableDefaultAdminTrue.code(),
        crate::SecurityReason::ScryerAdminUsernameConflictsExistingUsername.code(),
        crate::SecurityReason::SelectedBootstrapAccountMustAlreadyEnabledLocalFullAdministrator
            .code(),
        crate::SecurityReason::BootstrapAdminPasswordRequired.code(),
        crate::SecurityReason::AlternativeLocalAdminRequired.code(),
        crate::SecurityReason::BootstrapAdministratorNoUsableCredentials.code(),
        crate::SecurityReason::CannotDisableAdminWithoutAnotherUsableAdministrator.code(),
        crate::SecurityReason::RecoveryAdminUserExternallyManagedCannotRepairedLocalLogin.code(),
        crate::SecurityReason::CannotCreateAdminWhileScryerDisableDefaultAdminTrue.code(),
        crate::SecurityReason::UserAlreadyExists.code(),
        crate::SecurityReason::ExternallyManagedUsersCannotSetScryerPassword.code(),
        crate::SecurityReason::AccountNoPasswordSet.code(),
        crate::SecurityReason::CurrentPasswordIncorrect.code(),
        crate::SecurityReason::CurrentPasswordRequired.code(),
        crate::SecurityReason::UseChangeOwnPasswordUpdateOwnPassword.code(),
        crate::SecurityReason::NewPasswordMustDifferTemporaryPassword.code(),
        crate::SecurityReason::CannotRemoveOwnUserManagementPermissionManagementAccess.code(),
        crate::SecurityReason::CannotDemoteLastFullAdministrator.code(),
        crate::SecurityReason::CannotChangeLoginStatusCurrentUser.code(),
        crate::SecurityReason::RecoveryAdminLoginManagedEnvironment.code(),
        crate::SecurityReason::CannotDisableLastUsableFullAdministrator.code(),
        crate::SecurityReason::CannotDeleteCurrentUser.code(),
        crate::SecurityReason::CannotDeleteDefaultAdmin.code(),
        crate::SecurityReason::CannotDeleteLastFullAdministrator.code(),
        crate::SecurityReason::CannotResetOwnAuthenticationFactors.code(),
        crate::SecurityReason::EncryptedBackupHeaderTruncated.code(),
        crate::SecurityReason::EncryptedBackupVersionUnsupported.code(),
        crate::SecurityReason::EncryptedBackupMetadataHeaderTruncated.code(),
        crate::SecurityReason::EncryptedBackupMetadataTruncated.code(),
        crate::SecurityReason::FailedDeriveBackupEncryptionKeyPassword.code(),
        crate::SecurityReason::EncryptedBackupPayloadLengthInvalid.code(),
        crate::SecurityReason::EncryptedBackupPayloadLengthTruncated.code(),
        crate::SecurityReason::BackupManifestMissing.code(),
        crate::SecurityReason::BackupManifestInvalid.code(),
        crate::SecurityReason::BackupSecretsPayloadMissing.code(),
        crate::SecurityReason::BackupSecretsPayloadInvalid.code(),
        crate::SecurityReason::PreparedBackupDirectoryContainsUnsupportedEntry.code(),
        crate::SecurityReason::BackupFormatVersionUnsupported.code(),
        crate::SecurityReason::BackupPartPathInvalid.code(),
        crate::SecurityReason::BackupPartPathEscapesBundleRoot.code(),
        crate::SecurityReason::BackupPartPathUnreadable.code(),
        crate::SecurityReason::BackupChecksumMismatch.code(),
        crate::SecurityReason::BackupChecksumManifestIncomplete.code(),
        crate::SecurityReason::BackupCreationFailed.code(),
        crate::SecurityReason::BackupBundleInvalid.code(),
    ];
}

pub mod rules {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::RuleReason::BuilderModelInvalid.code(),
        crate::RuleReason::BuilderModelTooLarge.code(),
        crate::RuleReason::BuilderFamilyUnknown.code(),
        crate::RuleReason::PackUpToDate.code(),
        crate::RuleReason::InputRetired.code(),
        crate::RuleReason::TargetsPerson.code(),
        crate::RuleReason::ValidationFailed.code(),
        crate::RuleReason::SetFieldRequired.code(),
        crate::RuleReason::SetNotFound.code(),
        crate::RuleReason::TrackedCommunityPack.code(),
        crate::RuleReason::ManagedConvenienceSetting.code(),
        crate::RuleReason::ManagedLocaleFilterForbidden.code(),
        crate::RuleReason::TagFilterOnlyAppliesManagedRuleSets.code(),
        crate::RuleReason::ValidationError.code(),
        crate::RuleReason::OnlyOneEnabledRuleMayUseExclusiveGroup.code(),
        crate::RuleReason::FailedBuildRulesEngine.code(),
        crate::RuleReason::MediaFileNotFound.code(),
        crate::RuleReason::MediaFileDoesNotCoverEpisode.code(),
        crate::RuleReason::EpisodeNotFound.code(),
        crate::RuleReason::EpisodeDoesNotBelongTitle.code(),
        crate::RuleReason::EpisodeCannotSelectedWhenTestingMovieRule.code(),
        crate::RuleReason::EpisodeRequiredWhenTestingSeriesAnimeRule.code(),
        crate::RuleReason::TestingSavedRuleCannotIncludeDraftEditCopyContext.code(),
        crate::RuleReason::PreviewRequiresEitherDraftSavedRuleSet.code(),
        crate::RuleReason::PreviewCannotEditCopyRuleSameTime.code(),
        crate::RuleReason::CopyDisablesSourceRequiresCopySourceRuleSet.code(),
        crate::RuleReason::ManagedTrackedRulesInvalid.code(),
        crate::RuleReason::RulesPackCannotCopied.code(),
        crate::RuleReason::CopyingTrackedRuleRequiresDisablingSource.code(),
        crate::RuleReason::SourceUsesRetiredFields.code(),
        crate::RuleReason::TitleRequired.code(),
        crate::RuleReason::TestEitherReleaseNameStoredMediaFileNotBoth.code(),
        crate::RuleReason::TitleEitherReleaseNameStoredMediaFileRequired.code(),
        crate::RuleReason::ReleaseNameTooLargeScoringPreview.code(),
        crate::RuleReason::StoredMediaFileScoredOwnSizeListingFacts.code(),
        crate::RuleReason::SizeBytesCannotNegative.code(),
        crate::RuleReason::PublishedInvalid.code(),
        crate::RuleReason::VotesCannotNegative.code(),
        crate::RuleReason::IndexerLanguagesTooLargeScoringPreview.code(),
        crate::RuleReason::BundledRulePackInstallationConflictedAnotherChange.code(),
        crate::RuleReason::EnabledTemplatesInvalid.code(),
        crate::RuleReason::PackAlreadyInstalled.code(),
        crate::RuleReason::PackInstallationConflictedAnotherChange.code(),
        crate::RuleReason::PackVersionDigestDidNotMatchVerifiedCatalogRelease.code(),
        crate::RuleReason::TrackedRulePackNotFound.code(),
        crate::RuleReason::PackTemplateIdDuplicated.code(),
        crate::RuleReason::PackPriorityTemplateIdDuplicated.code(),
        crate::RuleReason::PackTagFilterTemplateIdDuplicated.code(),
        crate::RuleReason::PackSettingsReferenceUnknownRemovedTemplate.code(),
        crate::RuleReason::TrackedRuleRequired.code(),
        crate::RuleReason::SetNotTrackedRulePack.code(),
        crate::RuleReason::TrackedRulePackAutomaticUpdatesDisabled.code(),
        crate::RuleReason::PackUpdateInvalid.code(),
        crate::RuleReason::AutomaticRulePackUpdatesRequireStablePatchInstalledMajorMinor.code(),
        crate::RuleReason::VersionInvalid.code(),
        crate::RuleReason::CannotAdoptDuplicateLegacyLocaleRules.code(),
        crate::RuleReason::PackFacetInvalid.code(),
        crate::RuleReason::TrackedRulePackChanged.code(),
        crate::RuleReason::BundledTrashPackInvalid.code(),
        crate::RuleReason::BundledTrashPackUnsupportedIdentitySchema.code(),
        crate::RuleReason::BundledTrashPackContainsNoTemplates.code(),
        crate::RuleReason::SourceInvalid.code(),
    ];
}

pub mod oauth {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::OAuthReason::InvalidScope.code(),
        crate::OAuthReason::ClientUnknown.code(),
        crate::OAuthReason::RedirectUriInvalid.code(),
        crate::OAuthReason::RedirectUriNotAllowedOauthClient.code(),
        crate::OAuthReason::ClientNotFound.code(),
        crate::OAuthReason::ClientDisabledUnavailable.code(),
        crate::OAuthReason::GrantRevokedUnavailable.code(),
        crate::OAuthReason::CodeChallengeMethodInvalid.code(),
        crate::OAuthReason::AuthorizationCodeInvalid.code(),
        crate::OAuthReason::AuthorizationCodeExpiredAlreadyUsed.code(),
        crate::OAuthReason::AuthorizationCodeBindingMismatch.code(),
        crate::OAuthReason::AuthlessAuthorizationCodeNoLongerAllowed.code(),
        crate::OAuthReason::PkceVerificationFailed.code(),
        crate::OAuthReason::UserNoLongerExists.code(),
        crate::OAuthReason::AuthorizationCodeSessionUnavailable.code(),
        crate::OAuthReason::AuthorizationCodeUnavailable.code(),
        crate::OAuthReason::RefreshTokenInvalid.code(),
        crate::OAuthReason::RefreshTokenClientMismatch.code(),
        crate::OAuthReason::RefreshTokenRevoked.code(),
        crate::OAuthReason::AuthlessRefreshGrantNoLongerAllowed.code(),
        crate::OAuthReason::RefreshTokenReused.code(),
        crate::OAuthReason::RefreshTokenSessionUnavailable.code(),
        crate::OAuthReason::ClientDisplayNameRequired.code(),
        crate::OAuthReason::ClientDisplayNameTooLong.code(),
        crate::OAuthReason::RedirectUriRequired.code(),
        crate::OAuthReason::CustomOauthRedirectUrisInvalid.code(),
        crate::OAuthReason::RedirectUrisInvalid.code(),
        crate::OAuthReason::TokenMalformed.code(),
        crate::OAuthReason::CodeChallengeInvalid.code(),
        crate::OAuthReason::CodeVerifierInvalid.code(),
        crate::OAuthReason::RedirectUriFragmentForbidden.code(),
        crate::OAuthReason::JellyfinConnectionAmbiguous.code(),
    ];
}

pub mod lifecycle {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::LifecycleReason::ArmCountMismatch.code(),
        crate::LifecycleReason::ExclusionNotFound.code(),
        crate::LifecycleReason::RuleCompileFailed.code(),
        crate::LifecycleReason::FileCoverageAmbiguous.code(),
        crate::LifecycleReason::ChildDeletionSubjectRequired.code(),
        crate::LifecycleReason::CandidateTitleMismatch.code(),
        crate::LifecycleReason::FileTargetsChanged.code(),
        crate::LifecycleReason::FileOwnershipChanged.code(),
        crate::LifecycleReason::SystemRuleReadOnly.code(),
        crate::LifecycleReason::SystemRuleRenameRefused.code(),
        crate::LifecycleReason::SystemRuleDeleteRefused.code(),
        crate::LifecycleReason::RuleDeleteHasActionHistory.code(),
        crate::LifecycleReason::RuleDeleteHasActiveCandidates.code(),
        crate::LifecycleReason::RuleValidationFailed.code(),
        crate::LifecycleReason::PreviewSubjectCountOutOfRange.code(),
        crate::LifecycleReason::RuleEvaluationFailed.code(),
        crate::LifecycleReason::PreviewSubjectOutsideLibraries.code(),
        crate::LifecycleReason::PersonTargetingPermissionRequired.code(),
        crate::LifecycleReason::RuleSetNotFound.code(),
        crate::LifecycleReason::PreviewTitleLimitExceeded.code(),
        crate::LifecycleReason::GracePeriodInvalid.code(),
        crate::LifecycleReason::GracePeriodOutOfRange.code(),
        crate::LifecycleReason::RuleActionsUnreadable.code(),
        crate::LifecycleReason::RuleArmedWithoutMaxTitlesPerRun.code(),
        crate::LifecycleReason::RuleRevisionConflict.code(),
        crate::LifecycleReason::PreviewNoDecision.code(),
        crate::LifecycleReason::FieldRequired.code(),
        crate::LifecycleReason::MovieHasNoEpisodes.code(),
        crate::LifecycleReason::SubjectKindInvalid.code(),
        crate::LifecycleReason::SubjectIdRequired.code(),
        crate::LifecycleReason::SubjectNotFound.code(),
        crate::LifecycleReason::RuleHasNoEffect.code(),
        crate::LifecycleReason::ArmConfirmationStale.code(),
        crate::LifecycleReason::RuleChangedWhileConfirming.code(),
        crate::LifecycleReason::SequenceStepParametersInvalid.code(),
        crate::LifecycleReason::DeleteFilesUnmonitorStepMissing.code(),
        crate::LifecycleReason::DeleteFilesUnmonitorStepMismatch.code(),
        crate::LifecycleReason::RuleSourceInvalid.code(),
        crate::LifecycleReason::ActionHeadRequired.code(),
        crate::LifecycleReason::QualityProfileNotFound.code(),
        crate::LifecycleReason::MoveLibraryNotFound.code(),
        crate::LifecycleReason::MoveLibraryFacetMismatch.code(),
        crate::LifecycleReason::MoveRootNotFound.code(),
        crate::LifecycleReason::TranscodeProfileNotFound.code(),
        crate::LifecycleReason::RuleMaxTitlesPerRunRequired.code(),
        crate::LifecycleReason::RuleMaxTitlesPerRunInvalid.code(),
        crate::LifecycleReason::ActionRunRuleRequired.code(),
        crate::LifecycleReason::QualityProfilePartialDeleteUnsupported.code(),
        crate::LifecycleReason::WholeTitleFileDeleteRefused.code(),
    ];

    /// The deleting action heads that make a rule's per-run maximum required.
    pub const RULE_MAX_TITLES_PER_RUN_DESTRUCTIVE_ACTIONS_FACT: &str = "destructiveActions";
}

pub mod acquisition {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::AcquisitionReason::SearchRunning.code(),
        crate::AcquisitionReason::IndexerResolvedDifferentItem.code(),
        crate::AcquisitionReason::IndexerResolvedDifferentPage.code(),
        crate::AcquisitionReason::CanonicalDownloadSubmissionRequiresDownloadId.code(),
        crate::AcquisitionReason::SelectedLibraryUnavailableIncompatibleEndpoint.code(),
        crate::AcquisitionReason::MatchedTitleNoLongerExistsNotFound.code(),
        crate::AcquisitionReason::ReleaseUrlFlagListExceedsInputLimit.code(),
        crate::AcquisitionReason::ReleaseNameSourceRequiredInvalid.code(),
        crate::AcquisitionReason::ReleaseSizeOutOfRange.code(),
        crate::AcquisitionReason::MagnetRequiresTorrentProtocol.code(),
        crate::AcquisitionReason::ReleaseDownloadUrlInvalid.code(),
        crate::AcquisitionReason::ReleaseUrlInvalid.code(),
        crate::AcquisitionReason::ReleaseFlagUnsupported.code(),
        crate::AcquisitionReason::DownloadSubmissionNotFound.code(),
        crate::AcquisitionReason::WantedItemNotFound.code(),
        crate::AcquisitionReason::TitleNotFound.code(),
        crate::AcquisitionReason::PausedContentCoveredRelease.code(),
        crate::AcquisitionReason::TitleNoNameExternalIds.code(),
        crate::AcquisitionReason::SeasonEpisodeRequired.code(),
        crate::AcquisitionReason::SeasonEpisodeInvalid.code(),
        crate::AcquisitionReason::SeasonValueInvalid.code(),
        crate::AcquisitionReason::EpisodeValueInvalid.code(),
        crate::AcquisitionReason::SeasonPackSearchSubjectNoSearchableTitleExternalIds.code(),
        crate::AcquisitionReason::SeriesMovieSearchSubjectNoSearchableTitle.code(),
        crate::AcquisitionReason::SeasonInvalid.code(),
        crate::AcquisitionReason::AutomaticSearchRequiresTitleCannotSelectWantedItem.code(),
        crate::AcquisitionReason::AnotherSearchRunning.code(),
        crate::AcquisitionReason::LifecycleSearchDispatchRequiresPreallocatedJobRunId.code(),
        crate::AcquisitionReason::LifecycleSearchDispatchRequiresAcceptedReceiptIntent.code(),
        crate::AcquisitionReason::RecoverySearchJobNotFound.code(),
        crate::AcquisitionReason::SearchVersionUnsupported.code(),
        crate::AcquisitionReason::WantedKindInvalid.code(),
        crate::AcquisitionReason::SearchFacetInvalid.code(),
        crate::AcquisitionReason::SearchActorUnavailable.code(),
        crate::AcquisitionReason::SearchActorNoLongerExists.code(),
        crate::AcquisitionReason::SearchActorDisabled.code(),
        crate::AcquisitionReason::AutomaticSearchRequiresTitle.code(),
        crate::AcquisitionReason::TitleNoLongerExistsNotFound.code(),
        crate::AcquisitionReason::TitleBeingMovedSearchUnavailable.code(),
        crate::AcquisitionReason::SelectedSeasonNoLongerMatchesTitle.code(),
        crate::AcquisitionReason::MatchingEpisodesPausedAlreadyDownloading.code(),
        crate::AcquisitionReason::ScopeNotFound.code(),
        crate::AcquisitionReason::PausedWhileSearchWaiting.code(),
        crate::AcquisitionReason::DownloadClientDeleteInProgress.code(),
        crate::AcquisitionReason::WantedItemOtherTitle.code(),
    ];
}

/// Refusals of an operator's "queue now" on a saved standby candidate.
pub mod standby {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::StandbyReason::NotFound.code(),
        crate::StandbyReason::NotAvailable.code(),
        crate::StandbyReason::NotQueueable.code(),
        crate::StandbyReason::ReleaseBlocklisted.code(),
        crate::StandbyReason::AlreadyActive.code(),
        crate::StandbyReason::TitleBusy.code(),
    ];
}

pub mod location {
    crate::reason_codes! {
        /// What the destination of a title move holds that keeps the move from
        /// being planned.
        pub enum HeldDestinationReason {
            /// A title of the destination library, or of the destination root of a
            /// move inside one library, has a stored media type this version
            /// cannot read, so it cannot be compared with the titles moved.
            UnreadableTitles => "LOCATION_DESTINATION_HOLDS_UNREADABLE_TITLES",
        }
    }

    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        HeldDestinationReason::UnreadableTitles.code(),
        crate::LocationReason::MergeQualityProfileNotOnDestination.code(),
        crate::LocationReason::StalePlan.code(),
        crate::LocationReason::MergeUnavailable.code(),
        crate::LocationReason::VerificationMismatch.code(),
        crate::LocationReason::LibraryNotFound.code(),
        crate::LocationReason::RootNotFound.code(),
        crate::LocationReason::RootNewPathRequired.code(),
        crate::LocationReason::LibraryRootNotFound.code(),
        crate::LocationReason::OperationNotFound.code(),
        crate::LocationReason::VerificationFailed.code(),
        crate::LocationReason::TransferredFileNeedsVerifiedAgainBeforeCatalogEntryUpdated.code(),
        crate::LocationReason::TransferredFileNotFinishedVerification.code(),
        crate::LocationReason::DestinationOccupied.code(),
        crate::LocationReason::PathNotFound.code(),
        crate::LocationReason::SelectionNothingMove.code(),
        crate::LocationReason::OperationStillRunning.code(),
        crate::LocationReason::OperationSourceLibrariesUnavailable.code(),
        crate::LocationReason::TitleSelectionRequired.code(),
        crate::LocationReason::DestinationRequired.code(),
        crate::LocationReason::RootMoveSpansOneLibrary.code(),
        crate::LocationReason::CatalogCannotMapFileOutsideRecordedFolder.code(),
        crate::LocationReason::CatalogPathAmbiguous.code(),
        crate::LocationReason::MoreOneCatalogRecordWouldPoint.code(),
        crate::LocationReason::DestinationTitleNotFound.code(),
        crate::LocationReason::FolderPathRequired.code(),
        crate::LocationReason::PathComponentInvalid.code(),
        crate::LocationReason::FolderNotInsideRootLibrary.code(),
        crate::LocationReason::FolderNotTitleBoundary.code(),
        crate::LocationReason::PathOutsideLibraryRoot.code(),
        crate::LocationReason::SelectedFolderOverlapsAnotherTitleSFolder.code(),
        crate::LocationReason::FolderNotOwnedAnotherTitle.code(),
        crate::LocationReason::FolderAlreadyOwnedTitle.code(),
        crate::LocationReason::TitleOwnsNoFolderSwap.code(),
        crate::LocationReason::RecordedFolderLibraryRootNotFolderSwap.code(),
        crate::LocationReason::MergeTitleIntoBlocked.code(),
        crate::LocationReason::SourceDestinationSamePath.code(),
        crate::LocationReason::SourceChangedDuringFilePlacement.code(),
        crate::LocationReason::UnprovenLinkNotRemoved.code(),
        crate::LocationReason::SetAsideSourceNotPutBack.code(),
        crate::LocationReason::DestinationNoSpace.code(),
        crate::LocationReason::DestinationPermissionDenied.code(),
        crate::LocationReason::ConfirmedPlanNoInstructionsTitle.code(),
        crate::LocationReason::FileChangedBeforeSourceCleanup.code(),
        crate::LocationReason::DestinationCopyNoLongerHoldsContentMoveProvedIdenticalSource.code(),
        crate::LocationReason::SourceDestinationChangedBeforeCleanup.code(),
        crate::LocationReason::SourceChangedBeforeCleanup.code(),
        crate::LocationReason::RelatedMediaFileCouldNotTransferred.code(),
        crate::LocationReason::RelatedMediaTransferInterrupted.code(),
        crate::LocationReason::DestinationChangedDuringComparison.code(),
        crate::LocationReason::SourceChangedDuringTransfer.code(),
        crate::LocationReason::CouldNotCompare.code(),
        crate::LocationReason::ExistingPathNotRegularFile.code(),
        crate::LocationReason::FileChangedWhileBeingCompared.code(),
        crate::LocationReason::FullHashBackfillAlreadyRunning.code(),
        crate::LocationReason::FullHashBackfillCancelled.code(),
        crate::LocationReason::FileChangedWhileHashing.code(),
        crate::LocationReason::BackfillSizeMismatch.code(),
        crate::LocationReason::OwnershipBusy.code(),
        crate::LocationReason::RecoveryRootsChanged.code(),
        crate::LocationReason::RecoveryTitleNotFound.code(),
        crate::LocationReason::RecoveryOwnershipChanged.code(),
        crate::LocationReason::RecoveryTrackedMediaChanged.code(),
        crate::LocationReason::RecoveryDestinationUnproven.code(),
        crate::LocationReason::RecoveryDestinationRootUnproven.code(),
        crate::LocationReason::RecoveryDestinationBoundaryInvalid.code(),
        crate::LocationReason::RecoveryDestinationOwnershipConflict.code(),
        crate::LocationReason::RecoveryFileOwnershipConflict.code(),
        crate::LocationReason::RecoveryDestinationRecordConflict.code(),
        crate::LocationReason::RecoveryDestinationPathInvalid.code(),
        crate::LocationReason::RecoveryNativeAbsolutePathRequired.code(),
        crate::LocationReason::RecoveryDotSegmentPathForbidden.code(),
        crate::LocationReason::RecoveryReparsePointForbidden.code(),
        crate::LocationReason::RecoverySymlinkForbidden.code(),
        crate::LocationReason::RecoveryPathUnavailable.code(),
        crate::LocationReason::RecoveryRegularFileRequired.code(),
        crate::LocationReason::RecoveryFileIdentityUnavailable.code(),
        crate::LocationReason::RecoveryFileIdentityUnsupported.code(),
        crate::LocationReason::RecoveryIdentitySidecarInvalid.code(),
        crate::LocationReason::RecoveryIdentityEvidenceConflict.code(),
        crate::LocationReason::RecoveryFolderTitleIdentityMismatch.code(),
        crate::LocationReason::RecoveryContentDiscoveryLimitReached.code(),
        crate::LocationReason::RecoveryDestinationChanged.code(),
        crate::LocationReason::RecoveryDestinationHashAmbiguous.code(),
        crate::LocationReason::RecoveryDestinationHashNotFound.code(),
        crate::LocationReason::RecoveryRootCorruptionRequired.code(),
        crate::LocationReason::RecoveryRootsRequired.code(),
        crate::LocationReason::RecoveryFolderDiscoveryLimitReached.code(),
        crate::LocationReason::RecoveryFolderIdentityAmbiguous.code(),
        crate::LocationReason::RecoveryFolderOwnershipUnproven.code(),
        crate::LocationReason::RecoverySelectedRootNotFound.code(),
        crate::LocationReason::RecoverySelectedRootOutsideAncestor.code(),
        crate::LocationReason::RecoveryMediaParentRequired.code(),
        crate::LocationReason::RecoveryMediaNotLooseAtAncestor.code(),
        crate::LocationReason::RecoveryRecycleStorageOverlap.code(),
        crate::LocationReason::RecoveryDestinationOutsideLibrary.code(),
        crate::LocationReason::RecoverySourceParentUnavailable.code(),
        crate::LocationReason::RecoverySourceLocationUnproven.code(),
        crate::LocationReason::RecoverySourceFilenameRequired.code(),
        crate::LocationReason::RecoverySourceChanged.code(),
        crate::LocationReason::RecoverySourceFullHashRequired.code(),
        crate::LocationReason::RecoveryFullHashRequired.code(),
        crate::LocationReason::RecoveryDestinationNameSizeNotFound.code(),
        crate::LocationReason::RecoveryDestinationNameSizeAmbiguous.code(),
        crate::LocationReason::RecoveryDestinationNotFound.code(),
        crate::LocationReason::RecoveryGeneratedDestinationNotDirectory.code(),
        crate::LocationReason::RecoveryGeneratedDestinationUnclaimed.code(),
        crate::LocationReason::RecoveryGeneratedDestinationIdentityMismatch.code(),
        crate::LocationReason::RecoveryDestinationInventoryLimitReached.code(),
        crate::LocationReason::RecoveryDestinationUnrelatedContent.code(),
        crate::LocationReason::RecoveryAlreadyRunning.code(),
        crate::LocationReason::RecoveryPlanNotFound.code(),
        crate::LocationReason::RecoveryPlanUnsupported.code(),
        crate::LocationReason::RecoveryRootNotFound.code(),
        crate::LocationReason::RecoveryFolderIdentityChanged.code(),
        crate::LocationReason::RecoveryCommitReceiptRequired.code(),
        crate::LocationReason::RecoveryFileNotInPlan.code(),
        crate::LocationReason::RecoverySourceAndDestinationNotFound.code(),
        crate::LocationReason::RecoveryDestinationParentRequired.code(),
        crate::LocationReason::RecoveryDestinationClaimFailed.code(),
        crate::LocationReason::RecoveryDestinationParentNotDirectory.code(),
        crate::LocationReason::RecoveryDestinationAncestorNotFound.code(),
        crate::LocationReason::RecoveryIndependentCopyRequired.code(),
        crate::LocationReason::RecoverySourceContentProofRequired.code(),
        crate::LocationReason::RecoveryDestinationContentMismatch.code(),
        crate::LocationReason::RecoveryTitleChanged.code(),
    ];

    /// The path a file was left at: an unproven link that could not be
    /// removed, or a source a cleanup set aside and could not put back.
    pub const LEFT_BEHIND_PATH_FACT: &str = "leftBehindPath";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[LEFT_BEHIND_PATH_FACT];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod downloads {
    crate::reason_codes! {
        /// Why a download Scryer accepted cannot be followed any further.
        pub enum DownloadItemReason {
            /// A successful client listing omitted an accepted download.
            ClientItemMissing => "DOWNLOAD_CLIENT_ITEM_MISSING",
        }
    }
}

pub mod plugins {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::PluginReason::DescriptorSdkIncompatible.code(),
        crate::PluginReason::DescriptorHostPermissionsInvalid.code(),
        crate::PluginReason::DescriptorResourcesInvalid.code(),
        crate::PluginReason::ArtifactDestinationForbidden.code(),
        crate::PluginReason::ArtifactHostUnavailable.code(),
        crate::PluginReason::AlreadyInstalled.code(),
        crate::PluginReason::ResourceNotFound.code(),
        crate::PluginReason::SettingUnknown.code(),
        crate::PluginReason::InstalledPluginSettingsDescriptorUnavailable.code(),
        crate::PluginReason::RequiredPluginSettingRequired.code(),
        crate::PluginReason::SettingValueInvalid.code(),
        crate::PluginReason::ComponentReplacementChangedPluginIdentity.code(),
        crate::PluginReason::ComponentDescriptorDiffersPersistedMetadata.code(),
        crate::PluginReason::BlockedVersionScryerSoCannotTested.code(),
        crate::PluginReason::ManualPluginRepoMustPublishExactlyOnePluginEntry.code(),
        crate::PluginReason::ManualPluginRepoPublishedPluginSourceRepo.code(),
        crate::PluginReason::ManualPluginUploadInvalid.code(),
        crate::PluginReason::ManualPluginRepoNoSdkCompatibleRelease.code(),
        crate::PluginReason::ManualPluginCatalogNotUtf8.code(),
        crate::PluginReason::ManualPluginUploadRequiresExplicitRiskAcknowledgement.code(),
        crate::PluginReason::ManualPluginUploadFileNameRequired.code(),
        crate::PluginReason::ManualPluginUploadPayloadInvalid.code(),
        crate::PluginReason::ProviderTypeReservedFirstPartyCode.code(),
        crate::PluginReason::BundledPlugin.code(),
        crate::PluginReason::ProviderNameTaken.code(),
        crate::PluginReason::UploadReplacesOtherSource.code(),
        crate::PluginReason::RulePackCatalogChangedDuringDownload.code(),
        crate::PluginReason::TypeBuiltPreparationUnsupported.code(),
        crate::PluginReason::TypeBuiltRestoreUnsupported.code(),
        crate::PluginReason::DoesNotIncludeBlake3Digest.code(),
        crate::PluginReason::MissingPersistedWasmDigestAlgorithm.code(),
        crate::PluginReason::MissingPersistedWasmDigestValue.code(),
        crate::PluginReason::MissingPersistedDescriptorJson.code(),
        crate::PluginReason::InvalidPersistedDescriptorJson.code(),
        crate::PluginReason::RequestsHostProcessCapabilityWhichReservedOfficialPlugins.code(),
        crate::PluginReason::DescriptorIdMismatch.code(),
        crate::PluginReason::DownloadedPluginPluginTypeButRegistryExpects.code(),
        crate::PluginReason::DownloadedPluginProviderTypeButRegistryExpects.code(),
        crate::PluginReason::DownloadedPluginVersionButSelectedRelease.code(),
        crate::PluginReason::DownloadedPluginSdkVersionButSelectedRelease.code(),
        crate::PluginReason::NoLongerHostCompatibleReleaseScryerVersion.code(),
        crate::PluginReason::MissingPersistedWasmPayload.code(),
        crate::PluginReason::TypeRuntimeRemovalUnsupported.code(),
        crate::PluginReason::NotAvailablePluginCatalogNotFound.code(),
        crate::PluginReason::WasmArtifactTooLarge.code(),
        crate::PluginReason::SelectedArtifactUnsupportedEncoding.code(),
        crate::PluginReason::SelectedArtifactTooLargeValidateBytes.code(),
        crate::PluginReason::SelectedArtifactBytesMismatch.code(),
        crate::PluginReason::CatalogVersionInvalid.code(),
        crate::PluginReason::InstalledVersionInvalid.code(),
        crate::PluginReason::AlreadyVersionSelectedRelease.code(),
        crate::PluginReason::OfficialNzbgeekPluginNotAvailableBuiltinMigrationNotFound.code(),
        crate::PluginReason::ManualPluginMissingSourceRepo.code(),
        crate::PluginReason::TypeRuntimeUpsertUnsupported.code(),
        crate::PluginReason::NoLongerInstalledNotFound.code(),
        crate::PluginReason::ChangedWhileRuntimeBeingPrepared.code(),
        crate::PluginReason::CannotUninstallBuiltPlugins.code(),
        crate::PluginReason::CannotRevertBuiltPluginNoBundledDefinitionUnavailable.code(),
        crate::PluginReason::ProxyConfigurationNotFound.code(),
        crate::PluginReason::ProxyDisabledDownloadClient.code(),
        crate::PluginReason::TestConnectionUnsupported.code(),
        crate::PluginReason::ClientConfigJsonInvalid.code(),
        crate::PluginReason::GithubRepositoryUrlInvalid.code(),
        crate::PluginReason::ManualPluginRepositoriesInvalid.code(),
        crate::PluginReason::GithubOwnerRequired.code(),
        crate::PluginReason::GithubRepoNameRequired.code(),
        crate::PluginReason::GithubRepositoryInvalid.code(),
        crate::PluginReason::CatalogV3JsonInvalid.code(),
        crate::PluginReason::CatalogRedirectJsonInvalid.code(),
        crate::PluginReason::SignatureVerificationNotCompiledIntoTarget.code(),
        crate::PluginReason::DecompressedSizeLimitExceedsPlatformSMaximumBufferSize.code(),
        crate::PluginReason::DecompressedPayloadExceedsMaximumSizeBytes.code(),
        crate::PluginReason::PayloadTooLargeValidateDecompressedSize.code(),
        crate::PluginReason::PayloadExceedsMaximumSizeBytes.code(),
        crate::PluginReason::ZstdDecompressionNotCompiledIntoTarget.code(),
        crate::PluginReason::BrotliDecompressionNotCompiledIntoTarget.code(),
        crate::PluginReason::ZstdCompressionNotCompiledIntoTarget.code(),
        crate::PluginReason::DigestStringInvalid.code(),
        crate::PluginReason::DigestAlgorithmRequired.code(),
        crate::PluginReason::DigestMismatch.code(),
        crate::PluginReason::UsesUnsupportedDigestAlgorithm.code(),
        crate::PluginReason::MissingUsableBlake3Digest.code(),
        crate::PluginReason::ArtifactDigestRequired.code(),
        crate::PluginReason::CatalogRedirectSchemaUnsupported.code(),
        crate::PluginReason::CatalogRedirectCatalogVersionOutOfRange.code(),
        crate::PluginReason::CatalogRedirectOutOfRange.code(),
        crate::PluginReason::CatalogSchemaUnsupported.code(),
        crate::PluginReason::CatalogVersionOutOfRange.code(),
        crate::PluginReason::IdPluginCatalogDuplicated.code(),
        crate::PluginReason::SignerRepoDoesNotMatchSourceRepo.code(),
        crate::PluginReason::CommunitySourceSupportTierInvalid.code(),
        crate::PluginReason::CommunitySourceIdPluginCatalogDuplicated.code(),
        crate::PluginReason::RulePackIdPluginCatalogDuplicated.code(),
        crate::PluginReason::RulePackReleaseVersionDuplicated.code(),
        crate::PluginReason::RulePackInvalidMinScryerVersion.code(),
        crate::PluginReason::RulePackReleaseInvalid.code(),
        crate::PluginReason::SdkConstraintPluginInvalid.code(),
        crate::PluginReason::ReleaseInvalidMinScryerVersion.code(),
        crate::PluginReason::ReleaseInvalidMaxScryerVersion.code(),
        crate::PluginReason::ReleaseMinScryerVersionGreaterMaxScryerVersion.code(),
        crate::PluginReason::ReleaseVersionPluginDuplicated.code(),
        crate::PluginReason::ReleaseOutOfRange.code(),
        crate::PluginReason::ReleaseDuplicateArtifactVariantEncodingRows.code(),
        crate::PluginReason::ReleaseArtifactInvalid.code(),
        crate::PluginReason::ReleaseArtifactBytesOutOfRange.code(),
        crate::PluginReason::UrlInvalid.code(),
        crate::PluginReason::FieldRequired.code(),
        crate::PluginReason::ReleaseVersionInvalid.code(),
        crate::PluginReason::MustUseSupportedAlgorithmHexDigest.code(),
        crate::PluginReason::DigestValueRequired.code(),
        crate::PluginReason::DigestValueInvalid.code(),
        crate::PluginReason::RulePackSelectedArtifactUnsupportedEncoding.code(),
        crate::PluginReason::CommunityCatalogSourceApprovedTierInvalid.code(),
        crate::PluginReason::CommunityCatalogSourceMustPublishExactlyOnePlugin.code(),
        crate::PluginReason::CommunityRulePackPublishForbidden.code(),
        crate::PluginReason::CommunitySourceNestingForbidden.code(),
        crate::PluginReason::CommunityCatalogSourcePublishedPlugin.code(),
        crate::PluginReason::CommunityCatalogSourceSupportTierDoesNotMatchApprovedTier.code(),
        crate::PluginReason::CommunityCatalogSourceSignerRepoDoesNotMatchApprovedRepo.code(),
        crate::PluginReason::CommunityCatalogSourceSourceRepoDoesNotMatchApprovedRepo.code(),
        crate::PluginReason::ManualPluginCatalogSourceMissingGithubRepo.code(),
        crate::PluginReason::CatalogArtifactsMissing.code(),
        crate::PluginReason::CatalogRedirectDidNotYieldUsableCatalog.code(),
        crate::PluginReason::InstalledPackVersionInvalid.code(),
        crate::PluginReason::RulePackNotFound.code(),
        crate::PluginReason::RulePackNoCompatibleArtifact.code(),
        crate::PluginReason::RulePackUsesUnsupportedSchemaVersion.code(),
        crate::PluginReason::RulePackDoesNotMatchCatalogIdVersion.code(),
        crate::PluginReason::RulePackEmpty.code(),
        crate::PluginReason::RulePackContainsNoRules.code(),
        crate::PluginReason::RulePackContainsRuleRequiredFieldsMissing.code(),
        crate::PluginReason::RulePackContainsDuplicateRuleId.code(),
        crate::PluginReason::ArtifactRedirectsNotAllowed.code(),
        crate::PluginReason::ArtifactRedirectLimitExceeded.code(),
        crate::PluginReason::ArtifactRedirectDidNotIncludeLocationHeader.code(),
        crate::PluginReason::ArtifactRedirectIncludedInvalidLocationHeader.code(),
        crate::PluginReason::ArtifactRedirectIncludedInvalidLocationUrl.code(),
        crate::PluginReason::ArtifactUntrusted.code(),
        crate::PluginReason::ComponentUpgradeBlocked.code(),
        crate::PluginUpdateRefusalReason::BuiltIntoHost.code(),
    ];
}

pub mod ports {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::PortReason::MultipleTitlesFoundSlugLookup.code(),
        crate::PortReason::CachedJpegEncodingUnavailable.code(),
        crate::PortReason::IndexerConfigurationNotFound.code(),
        crate::PortReason::IndexerSettingsChangedDuringValidation.code(),
        crate::PortReason::StructuralDiagnosticsUnsupportedAnalyzer.code(),
        crate::PortReason::DiscTitleSelectionUnsupportedAnalyzer.code(),
        crate::PortReason::SelectDownloadClient.code(),
        crate::PortReason::CategoryOutOfRange.code(),
        crate::PortReason::ClientRoutingDiscoveryUnsupported.code(),
        crate::PortReason::ArtifactDownloadUnsupported.code(),
    ];
}

pub mod folder_ownership {
    crate::reason_codes! {
        /// A condition folder ownership refuses on: one variant per condition, each with its stable wire code.
        pub enum FolderOwnershipReason {
            /// Title folder must be an absolute path without parent traversal.
            TitleFolderInvalid => "FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID",
            /// Cannot resolve the title folder.
            CannotResolveTitleFolder => "FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER",
            /// The drive or volume of the title folder is missing.
            TitleFolderNoExistingAncestor => "FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR",
            /// Cannot inspect the title folder.
            CannotInspectTitleFolder => "FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER",
            /// Cannot claim a title folder outside its library roots.
            PathOutsideLibraryRoot => "FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT",
            /// The title's recorded folder is a library root, not a title folder; correct the title's folder first.
            FolderNotTitleBoundary => "FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY",
            /// Cannot inspect a folder owned by another title.
            CannotInspectFolderOwnedAnotherTitle => "FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE",
            /// Title folder path is required.
            TitleFolderPathRequired => "FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED",
            /// Cannot compare the folder with a folder owned by another title.
            CannotCompareFolderFolderOwnedTitle => "FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE",
            /// The folder overlaps a folder owned by another title.
            FolderOverlapsFolderOwnedTitle => "FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE",
            /// Recycle restore path is outside the title's current owned folder; resolve the folder change before restoring.
            RecycleRestorePathOutsideTitleSCurrentOwnedFolder => "FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER",
            /// Recycle restore destination overlaps another title's owned folder; recycled files were preserved.
            RecycleRestoreDestinationOverlapsAnotherTitleSOwnedFolder => "FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER",
            /// The folder is already owned by another title.
            FolderAlreadyOwnedTitle => "FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE",
            /// This title already owns another folder.
            TitleAlreadyOwnsAnotherFolder => "FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER",
            /// Cannot claim a library root as a title folder.
            CannotClaimLibraryRootTitleFolder => "FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER",
            /// The title's recorded folder changed between reading it and writing a new one.
            TitleFolderChanged => "FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED",
        }
    }

    /// The extension naming the title folder on a
    /// [`FolderOwnershipReason::TitleFolderNoExistingAncestor`] refusal.
    pub const MISSING_DRIVE_TITLE_FOLDER_FACT: &str = "titleFolder";
    /// The extension naming the missing drive or volume on a
    /// [`FolderOwnershipReason::TitleFolderNoExistingAncestor`] refusal.
    pub const MISSING_DRIVE_FACT: &str = "missingDrive";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::error_reasons::folder_ownership::FolderOwnershipReason::TitleFolderInvalid.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::CannotResolveTitleFolder.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::TitleFolderNoExistingAncestor.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::CannotInspectTitleFolder.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::PathOutsideLibraryRoot.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderNotTitleBoundary.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::CannotInspectFolderOwnedAnotherTitle.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::TitleFolderPathRequired.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::CannotCompareFolderFolderOwnedTitle.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderOverlapsFolderOwnedTitle.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::RecycleRestorePathOutsideTitleSCurrentOwnedFolder.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::RecycleRestoreDestinationOverlapsAnotherTitleSOwnedFolder.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderAlreadyOwnedTitle.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::TitleAlreadyOwnsAnotherFolder.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::CannotClaimLibraryRootTitleFolder.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::TitleFolderChanged.code(),
    ];
}

pub mod indexer_category {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[crate::IndexerCategoryReason::Mismatch.code()];
}

pub mod download_client_path_mappings {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::DownloadPathMappingReason::RemotePathMappingsLineInvalid.code(),
        crate::DownloadPathMappingReason::RemotePathMappingsLineRequiresLocalPath.code(),
        crate::DownloadPathMappingReason::RemotePathMappingsLineLocalPathInvalid.code(),
        crate::DownloadPathMappingReason::RemotePathMappingsLineDuplicatesExistingRemotePathRoot
            .code(),
        crate::DownloadPathMappingReason::DownloadClientConfigJsonInvalid.code(),
        crate::DownloadPathMappingReason::RemotePathMappingsInvalid.code(),
        crate::DownloadPathMappingReason::RemotePathMappingsLineRequiresRemotePath.code(),
        crate::DownloadPathMappingReason::RemotePathMappingsLineRemotePathCannotStartWhitespace
            .code(),
        crate::DownloadPathMappingReason::RemotePathMappingsLineRemotePathCannotEndWhitespace
            .code(),
    ];
}

pub mod media_requests {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::MediaRequestReason::ExternalIdsMapMultipleTitles.code(),
        crate::MediaRequestReason::TitleBeingModified.code(),
        crate::MediaRequestReason::TitleChangedDuringApproval.code(),
        crate::MediaRequestReason::RequestTitleRequired.code(),
        crate::MediaRequestReason::MediaRequestsInvalid.code(),
        crate::MediaRequestReason::LibraryNotFound.code(),
        crate::MediaRequestReason::LibraryFacetDoesNotMatchRequestedMediaFacet.code(),
        crate::MediaRequestReason::ListMovieApprovalMustRetainSelectedMovie.code(),
        crate::MediaRequestReason::IdRequired.code(),
        crate::MediaRequestReason::ResourceNotFound.code(),
        crate::MediaRequestReason::OnlyDismissedMediaRequestReopened.code(),
        crate::MediaRequestReason::ListMovieRequestMustRetainSelectedMovie.code(),
        crate::MediaRequestReason::ApprovedQualityProfileRequired.code(),
        crate::MediaRequestReason::ApprovedQualityProfileNameRequired.code(),
        crate::MediaRequestReason::TitleNotFound.code(),
        crate::MediaRequestReason::ClaimExtensionMustLengthenFiniteLeaseIntoFuture.code(),
        crate::MediaRequestReason::ReleaseReasonRequired.code(),
        crate::MediaRequestReason::LifecycleClaimNotFound.code(),
        crate::MediaRequestReason::NoLongerPending.code(),
        crate::MediaRequestReason::DoNotOwnMediaRequest.code(),
        crate::MediaRequestReason::TitleAlreadyExistsTargetLibrary.code(),
        crate::MediaRequestReason::RequestedQualityProfileNotAllowedLibrary.code(),
        crate::MediaRequestReason::QualityProfileIdRequired.code(),
        crate::MediaRequestReason::QualityProfileUnknown.code(),
        crate::MediaRequestReason::MovieMetadataResponseMissingTitleNotFound.code(),
        crate::MediaRequestReason::AdvancedMonitoringOnlyValidSeriesAnimeTitles.code(),
        crate::MediaRequestReason::RequestMonitorTypeUnsupported.code(),
        crate::MediaRequestReason::MonitoringTargetRequired.code(),
    ];
}

pub mod api_keys {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::ApiKeyReason::EnvironmentSeededApiKeysManagedScryerDevApiKeys.code(),
        crate::ApiKeyReason::ValueInvalid.code(),
        crate::ApiKeyReason::ExpiredRevoked.code(),
        crate::ApiKeyReason::OwnerNoLongerExists.code(),
        crate::ApiKeyReason::OwnerDisabled.code(),
        crate::ApiKeyReason::DevelopmentApiKeyDeclarationInvalid.code(),
        crate::ApiKeyReason::DevelopmentApiKeyDeclarationsInvalid.code(),
        crate::ApiKeyReason::DevelopmentApiKeyOwnerDoesNotExist.code(),
        crate::ApiKeyReason::DevelopmentApiKeyLookupIdCollidesUserManagedKey.code(),
        crate::ApiKeyReason::DevelopmentApiKeyLookupIdDifferentSecret.code(),
        crate::ApiKeyReason::ApiKeysRestrictedUsersWhoManageSystemSettings.code(),
        crate::ApiKeyReason::LabelRequired.code(),
        crate::ApiKeyReason::LabelTooLong.code(),
        crate::ApiKeyReason::LabelControlCharacter.code(),
        crate::ApiKeyReason::PermissionNotHeld.code(),
        crate::ApiKeyReason::PermissionNotOffered.code(),
        crate::ApiKeyReason::LibraryNotFound.code(),
        crate::ApiKeyReason::NotFound.code(),
        crate::ApiKeyReason::OutsideKeyPermissions.code(),
    ];
}

pub mod fs_safety {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::FsSafetyReason::ConfiguredMediaRootUnavailable.code(),
        crate::FsSafetyReason::ConfiguredMediaRootSymlink.code(),
        crate::FsSafetyReason::ConfiguredMediaRootNotDirectory.code(),
        crate::FsSafetyReason::ConfiguredMediaRootUnreadable.code(),
        crate::FsSafetyReason::ConfiguredMediaRootEmpty.code(),
        crate::FsSafetyReason::NetworkShareNotConnected.code(),
        crate::FsSafetyReason::NetworkShareAccessDenied.code(),
        crate::FsSafetyReason::NetworkShareUnreachable.code(),
        crate::FsSafetyReason::NetworkShareUnreadable.code(),
        crate::FsSafetyReason::NetworkShareLinkCountUnknown.code(),
    ];
}

/// Why the folder picker could not create a new folder. Every way the
/// operating system can refuse lands on one of these, so a client never sees
/// raw OS error text.
pub mod folder_create {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::FolderCreateReason::NameRequired.code(),
        crate::FolderCreateReason::NameReserved.code(),
        crate::FolderCreateReason::NameInvalidCharacters.code(),
        crate::FolderCreateReason::NameTrailingDot.code(),
        crate::FolderCreateReason::NameHidden.code(),
        crate::FolderCreateReason::NameTooLong.code(),
        crate::FolderCreateReason::NameNotAllowed.code(),
        crate::FolderCreateReason::ParentNotAbsolute.code(),
        crate::FolderCreateReason::ParentMissing.code(),
        crate::FolderCreateReason::ParentNotDirectory.code(),
        crate::FolderCreateReason::AlreadyExists.code(),
        crate::FolderCreateReason::PermissionDenied.code(),
        crate::FolderCreateReason::ReadOnly.code(),
        crate::FolderCreateReason::DiskFull.code(),
        crate::FolderCreateReason::FolderFull.code(),
        crate::FolderCreateReason::NotSupported.code(),
        crate::FolderCreateReason::DriveUnavailable.code(),
        crate::FolderCreateReason::Failed.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("FOLDER_CREATE_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

pub mod authorization {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::AuthorizationReason::ActionPermissionDenied.code(),
        crate::AuthorizationReason::LibraryAccessDenied.code(),
    ];
}

pub mod download_client_config {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[crate::DownloadClientConfigReason::JsonInvalid.code()];
}

pub mod settings {
    /// Fact on an added-profile reference refusal: the quality profile that
    /// is still in use.
    pub const ADDED_PROFILE_REFERENCE_QUALITY_PROFILE_ID_FACT: &str = "qualityProfileId";
    /// Fact on an added-profile reference refusal: the library that adds the
    /// quality profile; absent when a title's own choice holds it.
    pub const ADDED_PROFILE_REFERENCE_LIBRARY_ID_FACT: &str = "libraryId";
    /// The extension naming the rejected code on an
    /// [`AUDIO_LANGUAGE_UNKNOWN`] refusal, and on the list route refusal that
    /// relays it.
    pub const AUDIO_LANGUAGE_FACT: &str = "audioLanguage";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::SettingsReason::SavedFilterNameRequired.code(),
        crate::SettingsReason::SavedFilterNameTooLong.code(),
        crate::SettingsReason::SavedFilterNameTaken.code(),
        crate::SettingsReason::SavedFilterLimitReached.code(),
        crate::SettingsReason::SavedFilterNotFound.code(),
        crate::SettingsReason::SavedFilterTooLarge.code(),
        crate::SettingsReason::SavedFilterInvalid.code(),
        crate::SettingsReason::DelayProfileCatalogInvalid.code(),
        crate::SettingsReason::TrustedProxyPolicyInvalid.code(),
        crate::SettingsReason::LocalTrustHostInvalid.code(),
        crate::SettingsReason::LocalTrustHostsWouldLockOut.code(),
        crate::SettingsReason::LocalTrustProxyListEmpty.code(),
        crate::SettingsReason::AudioLanguageUnknown.code(),
        crate::SettingsReason::CatalogViewColumnsInvalid.code(),
        crate::SettingsReason::CatalogSortKeyUnsupported.code(),
        crate::SettingsReason::CatalogViewModeRequired.code(),
        crate::SettingsReason::DashboardLayoutColumnsOutOfRange.code(),
        crate::SettingsReason::DashboardLayoutTooManyItems.code(),
        crate::SettingsReason::DashboardPanelIdInvalid.code(),
        crate::SettingsReason::DashboardPanelIdDuplicated.code(),
        crate::SettingsReason::DashboardItemPositionOutOfRange.code(),
        crate::SettingsReason::DashboardItemSizeOutOfRange.code(),
        crate::SettingsReason::DashboardItemExceedsColumns.code(),
        crate::SettingsReason::DashboardPanelSettingsInvalid.code(),
        crate::SettingsReason::LanguageOutOfRange.code(),
        crate::SettingsReason::UiTourIdInvalid.code(),
        crate::SettingsReason::UiAllFacetsHidden.code(),
        crate::SettingsReason::AllFacetsDisabled.code(),
        crate::SettingsReason::FacetDisabled.code(),
        crate::SettingsReason::DiscoveryCountryInvalid.code(),
        crate::SettingsReason::UiTourCountOutOfRange.code(),
        crate::SettingsReason::MustRrggbbHexColor.code(),
        crate::SettingsReason::UiTableColumnSettingColumnDuplicated.code(),
        crate::SettingsReason::TableColumnOrderOutOfRange.code(),
        crate::SettingsReason::TableColumnUnsupported.code(),
        crate::SettingsReason::MoviesTableSettingsCannotIncludeEpisodesColumn.code(),
        crate::SettingsReason::TitleImageCacheRefreshAlreadyRunning.code(),
        crate::SettingsReason::SessionDurationOutOfRange.code(),
        crate::SettingsReason::PasswordMinimumLengthOutOfRange.code(),
        crate::SettingsReason::ChangeDefaultAdminPasswordBeforeEnablingFormLogin.code(),
        crate::SettingsReason::ConfigureEnabledFullAdministratorLoginBeforeEnablingFormLogin.code(),
        crate::SettingsReason::FormLoginRequiredDefaultAdminDisabled.code(),
        crate::SettingsReason::CannotSaveResetTrustedProxiesTogether.code(),
        crate::SettingsReason::DefaultMovieAvailabilityInvalid.code(),
        crate::SettingsReason::MovieReleaseMarketInvalid.code(),
        crate::SettingsReason::RootFolderPathRequired.code(),
        crate::SettingsReason::RootRequired.code(),
        crate::SettingsReason::MustAbsolutePathCommandNameWithoutPathSeparators.code(),
        crate::SettingsReason::ViewVerificationSettingsPermissionDenied.code(),
        crate::SettingsReason::SubtitleSearchIntervalOutOfRange.code(),
        crate::SettingsReason::SubtitleMinimumScorePercentagesOutOfRange.code(),
        crate::SettingsReason::SubtitleSyncThresholdPercentagesOutOfRange.code(),
        crate::SettingsReason::SubtitleSyncMaxOffsetCannotNegative.code(),
        crate::SettingsReason::SubtitleUpgradeWindowOutOfRange.code(),
        crate::SettingsReason::SubtitleOcrBacklogTimeInvalid.code(),
        crate::SettingsReason::SubtitleOcrBacklogHoursOutOfRange.code(),
        crate::SettingsReason::SettingValueInvalid.code(),
        crate::SettingsReason::PermissionsChownGroupSettingValueInvalid.code(),
        crate::SettingsReason::SeasonFolderTemplatesOnlySupportedSeriesAnime.code(),
        crate::SettingsReason::MovieAvailabilitySettingsRequireScopeMovie.code(),
        crate::SettingsReason::PlexmatchWriteImportOnlyValidSeriesAnime.code(),
        crate::SettingsReason::AnimeSpecificSettingsRequireScopeAnime.code(),
        crate::SettingsReason::MediaSettingChangeRequired.code(),
        crate::SettingsReason::AutomaticBackupKeyOutOfRange.code(),
        crate::SettingsReason::AutomaticBackupKeyCannotReplacedClearedSameRequest.code(),
        crate::SettingsReason::AutomaticBackupKeyCannotClearedWhileAutomaticBackupsDisabled.code(),
        crate::SettingsReason::AutomaticBackupsRequireBackupKey.code(),
        crate::SettingsReason::TrustedCertificateBundleInvalid.code(),
        crate::SettingsReason::TrustedCertificateBundleMayOnlyContainX509CertificatePemBlocks
            .code(),
        crate::SettingsReason::CertificateBundleEmpty.code(),
        crate::SettingsReason::FailedParseTrustedCertificatePemBlock.code(),
        crate::SettingsReason::FailedParseTrailingPemContentTrustedCertificate.code(),
        crate::SettingsReason::EachTrustedCertificateEntryInvalid.code(),
        crate::SettingsReason::BackupPathInvalid.code(),
        crate::SettingsReason::FailedCreateBackupDirectory.code(),
        crate::SettingsReason::BackupPathNotWritable.code(),
        crate::SettingsReason::FailedRemoveBackupPathProbe.code(),
        crate::SettingsReason::HistoryRetentionDaysOutOfRange.code(),
        crate::SettingsReason::ImageCacheMaximumSizeOutOfRange.code(),
        crate::SettingsReason::AcquisitionThresholdsCannotNegative.code(),
        crate::SettingsReason::AcquisitionPollIntervalOutOfRange.code(),
        crate::SettingsReason::AcquisitionWalkIntervalOutOfRange.code(),
        crate::SettingsReason::StalledTorrentTimeoutOutOfRange.code(),
        crate::SettingsReason::ConvergencePerCycleScopeCeilingOutOfRange.code(),
        crate::SettingsReason::ReConvergeBackstopCannotNegative.code(),
        crate::SettingsReason::QualityProfileIdAmbiguousProfileIdsDifferOnlyAsciiCase.code(),
        crate::SettingsReason::QualityProfileIdRequired.code(),
        crate::SettingsReason::QualityProfileIdsDifferOnlyAsciiCase.code(),
        crate::SettingsReason::DelayProfileNamesUnknownLibrary.code(),
        crate::SettingsReason::ViewQualityProfilesPermissionDenied.code(),
        crate::SettingsReason::QualityProfileUnknown.code(),
        crate::SettingsReason::CannotRemoveQualityProfileGlobalDefault.code(),
        crate::SettingsReason::CannotRemoveQualityProfileNotConfigured.code(),
        crate::SettingsReason::CannotRemoveQualityProfileLibraryReferences.code(),
        crate::SettingsReason::CannotRemoveQualityProfileLibraryAllowsRequests.code(),
        crate::SettingsReason::CannotRemoveQualityProfileTitleSReference.code(),
        crate::SettingsReason::CannotRemoveQualityProfilePendingMediaRequestSReference.code(),
        crate::SettingsReason::CannotRemoveQualityProfileAddedProfileReferences.code(),
        crate::SettingsReason::ProfileIdRequiredWhenInheritGlobalFalse.code(),
        crate::SettingsReason::PersonaRequiredWhenInheritGlobalFalse.code(),
        crate::SettingsReason::ProfileIdRequired.code(),
        crate::SettingsReason::QualityProfileNotFound.code(),
        crate::SettingsReason::DelayProfileIdRequired.code(),
        crate::SettingsReason::DelayProfileNotFound.code(),
        crate::SettingsReason::DownloadClientRoutingEntryRequiresClientId.code(),
        crate::SettingsReason::IndexerRoutingEntryRequiresIndexerId.code(),
        crate::SettingsReason::ViewRecycleBinSettingsPermissionDenied.code(),
        crate::SettingsReason::RecycleBinRetentionOutOfRange.code(),
        crate::SettingsReason::RecycleBinFreeSpaceThresholdOutOfRange.code(),
        crate::SettingsReason::LimitRequiredOutOfRange.code(),
        crate::SettingsReason::SourceRequired.code(),
        crate::SettingsReason::DefaultLibraryNotFound.code(),
        crate::SettingsReason::LibraryNotFound.code(),
        crate::SettingsReason::LibraryAccessDenied.code(),
        crate::SettingsReason::MonitorSpecialsOnlyValidAnimeLibraries.code(),
        crate::SettingsReason::MonitorSpecialsNotValidForMovies.code(),
        crate::SettingsReason::PlexmatchWriteImportOnlyValidSeriesAnimeLibraries.code(),
        crate::SettingsReason::MetadataLanguageInvalid.code(),
        crate::SettingsReason::AnimeSpecificSettingsRequireAnimeLibrary.code(),
        crate::SettingsReason::SeasonFoldersOnlyValidSeriesAnimeLibraries.code(),
        crate::SettingsReason::MovieAvailabilitySettingsRequireMovieLibrary.code(),
        crate::SettingsReason::RequestQualityProfileUnknown.code(),
        crate::SettingsReason::RecycleBinPathUnsafe.code(),
    ];
}

pub mod request_rules {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::RequestRuleReason::RuleValidationFailed.code(),
        crate::RequestRuleReason::SampleRequesterNotFound.code(),
        crate::RequestRuleReason::SampleLibraryNotFound.code(),
        crate::RequestRuleReason::CompileFailed.code(),
        crate::RequestRuleReason::RuleEvaluationFailed.code(),
        crate::RequestRuleReason::PersonTargetingPermissionRequired.code(),
        crate::RequestRuleReason::SetNotFound.code(),
        crate::RequestRuleReason::FieldRequired.code(),
        crate::RequestRuleReason::TagLimitExceeded.code(),
        crate::RequestRuleReason::TagRequired.code(),
        crate::RequestRuleReason::TagTooLong.code(),
        crate::RequestRuleReason::TagUsesReservedPrefix.code(),
        crate::RequestRuleReason::TagContainsUnsupportedCharacter.code(),
        crate::RequestRuleReason::LeaseOutOfRange.code(),
        crate::RequestRuleReason::LibraryNotFound.code(),
        crate::RequestRuleReason::LibraryFacetMismatch.code(),
        crate::RequestRuleReason::MediaRequestsInvalid.code(),
        crate::RequestRuleReason::MediaRequestIdRequired.code(),
        crate::RequestRuleReason::MediaRequestNotFound.code(),
        crate::RequestRuleReason::DecisionReadForbidden.code(),
        crate::RequestRuleReason::EngineBuildFailed.code(),
    ];
}

pub mod quality {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::QualityReason::ScoreRefreshUserNoLongerExists.code(),
        crate::QualityReason::MediaFileNotFound.code(),
        crate::QualityReason::MediaTitleNotFound.code(),
        crate::QualityReason::FileScoreEvaluationFailed.code(),
        crate::QualityReason::FileScoringInputsChanged.code(),
        crate::QualityReason::SelectBetween11000FilesSeasonsTitles.code(),
        crate::QualityReason::FileNotFound.code(),
        crate::QualityReason::SeasonNotFound.code(),
        crate::QualityReason::TitleNotFound.code(),
        crate::QualityReason::ScoreRefreshQueueFull.code(),
        crate::QualityReason::ScoreRefreshBelongsAnotherUser.code(),
    ];
}

pub mod lists {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::lists::refusal::ListReason::SourceRateLimited.code(),
        crate::lists::refusal::ListReason::SourceUnavailable.code(),
        crate::lists::refusal::ListReason::SourceFailed.code(),
        crate::lists::refusal::ListReason::OwnerNotFound.code(),
        crate::lists::refusal::ListReason::OwnerDisabled.code(),
        crate::lists::refusal::ListReason::TitleNotFound.code(),
        crate::lists::refusal::ListReason::ProviderNotFound.code(),
        crate::lists::refusal::ListReason::SubscriptionNotFound.code(),
        crate::lists::refusal::ListReason::ExclusionNotFound.code(),
        crate::lists::refusal::ListReason::UserNotFound.code(),
        crate::lists::refusal::ListReason::SubscriptionChangedNotFound.code(),
        crate::lists::refusal::ListReason::AddSearchNeedTitleManagementPermission.code(),
        crate::lists::refusal::ListReason::DepartureChangesNeedTitleManagementPermission.code(),
        crate::lists::refusal::ListReason::AccountNotFound.code(),
        crate::lists::refusal::ListReason::AccountLinkNotFound.code(),
        crate::lists::refusal::ListReason::CouldNotStartAccountLink.code(),
        crate::lists::refusal::ListReason::AccountDisabled.code(),
        crate::lists::refusal::ListReason::PersonalListsNotAllowedMember.code(),
    ];
}

pub mod media_servers {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::MediaServerReason::BaseUrlRequired.code(),
        crate::MediaServerReason::BaseUrlInvalid.code(),
        crate::MediaServerReason::BaseUrlQueryOrFragment.code(),
        crate::MediaServerReason::ExternalUrlInvalid.code(),
        crate::MediaServerReason::ExternalUrlCredentialsForbidden.code(),
        crate::MediaServerReason::ExternalUrlQueryOrFragment.code(),
        crate::MediaServerReason::PathMappingsInvalid.code(),
        crate::MediaServerReason::SiloApiUrlInvalid.code(),
        crate::MediaServerReason::SiloNotDetected.code(),
        crate::MediaServerReason::PlexDidNotReturnAnyAccessibleServersAccount.code(),
        crate::MediaServerReason::SelectedPlexServerNotReturnedPlexDiscovery.code(),
        crate::MediaServerReason::SelectPlexServerBeforeSavingConnection.code(),
        crate::MediaServerReason::SignPlexBeforeSelectingPlexServer.code(),
        crate::MediaServerReason::ConnectionIdRequired.code(),
        crate::MediaServerReason::ConnectionNotFound.code(),
        crate::MediaServerReason::CannotChangeProviderConnectionLinkedAccounts.code(),
        crate::MediaServerReason::EnabledEmbyConnectionMustRetainVerifiedApiKey.code(),
        crate::MediaServerReason::ChangingEmbyServerUrlRequiresStoredApiKey.code(),
        crate::MediaServerReason::EmbyConnectLoginRequiresVerifiedServerIdentity.code(),
        crate::MediaServerReason::ConnectionReferencedLinkedAccounts.code(),
        crate::MediaServerReason::ConnectionReferencedNotificationChannels.code(),
        crate::MediaServerReason::EmbyConnectionTestRequiresSavedIntegrationApiKey.code(),
        crate::MediaServerReason::DiscoverSelectPlexServerBeforeEnablingLoginLinkingAutoAdd.code(),
        crate::MediaServerReason::SignPlexTestConnection.code(),
        crate::MediaServerReason::PlexAccountDoesNotAccessSelectedServer.code(),
        crate::MediaServerReason::EmbyConnectionRequiresVerifiedIntegrationApiKey.code(),
        crate::MediaServerReason::EmbyServerIdentityDoesNotMatchSavedConnection.code(),
        crate::MediaServerReason::EpisodeNotFound.code(),
        crate::MediaServerReason::JellyfinUserListingRequiresJellyfinConnection.code(),
        crate::MediaServerReason::JellyfinUserListingRequiresSavedApiKey.code(),
        crate::MediaServerReason::ChooseEitherJellyfinApiKeyJellyfinAdminLoginCredentialsNotBoth
            .code(),
        crate::MediaServerReason::BothJellyfinAdminUsernamePasswordRequired.code(),
        crate::MediaServerReason::EmbyConnectTestRequiresEmbyConnection.code(),
        crate::MediaServerReason::EmbyConnectSignDisabledConnection.code(),
        crate::MediaServerReason::EmbyConnectionNoVerifiedServerIdentity.code(),
        crate::MediaServerReason::EmbyUserListingRequiresEmbyConnection.code(),
        crate::MediaServerReason::EmbyUserListingRequiresSavedIntegrationApiKey.code(),
        crate::MediaServerReason::AccountListingRequiresJellyfinOrEmbyConnection.code(),
        crate::MediaServerReason::EmbyAvatarNotFound.code(),
        crate::MediaServerReason::LocalEmbySetupDoesNotAcceptEmbyConnectCredentials.code(),
        crate::MediaServerReason::ChooseEitherEmbyApiKeyLocalAdministratorCredentialsNotBoth.code(),
        crate::MediaServerReason::EmbyApiKeyRequired.code(),
        crate::MediaServerReason::BothEmbyAdministratorUsernamePasswordRequired.code(),
        crate::MediaServerReason::EmbyConnectLocalCredentialsForbidden.code(),
        crate::MediaServerReason::EmbyConnectUsernameEmailRequired.code(),
        crate::MediaServerReason::EmbyConnectPasswordRequired.code(),
        crate::MediaServerReason::SelectEmbyConnectServer.code(),
        crate::MediaServerReason::SelectedEmbyConnectServerIdentityDoesNotMatchReachableServer
            .code(),
    ];
}

pub mod indexer_caps {
    /// Every reason owned by capability resolution.
    pub const ALL: &[&str] = &[
        crate::IndexerCapsReason::RefreshFailed.code(),
        crate::IndexerCapsReason::RefreshDeferred.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("INDEXER_CAPS_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

/// Why an interactive search did not wait for an indexer's query budget.
pub mod indexer_query_budget {
    /// Every reason owned by interactive query-budget pacing.
    pub const ALL: &[&str] = &[
        crate::IndexerQueryBudgetReason::NotSearched.code(),
        crate::IndexerQueryBudgetReason::PartlySearched.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("INDEXER_QUERY_BUDGET_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

pub mod indexer_monthly_quota {
    /// Every reason owned by local indexer monthly quota admission.
    pub const ALL: &[&str] = &[
        crate::IndexerMonthlyQuotaReason::RequestLimitReached.code(),
        crate::IndexerMonthlyQuotaReason::GrabLimitReached.code(),
        crate::IndexerMonthlyQuotaReason::AccountingUnavailable.code(),
        crate::IndexerMonthlyQuotaReason::ConfigurationInvalid.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("INDEXER_MONTHLY_QUOTA_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

/// Local per-indexer daily limits, counted over the UTC calendar day beside the
/// monthly ones.
pub mod indexer_daily_quota {
    /// Every reason owned by local indexer daily quota admission.
    pub const ALL: &[&str] = &[
        crate::IndexerDailyQuotaReason::RequestLimitReached.code(),
        crate::IndexerDailyQuotaReason::GrabLimitReached.code(),
        crate::IndexerDailyQuotaReason::AccountingUnavailable.code(),
        crate::IndexerDailyQuotaReason::ConfigurationInvalid.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL
                .iter()
                .chain(super::super::indexer_monthly_quota::ALL)
            {
                assert!(
                    reason.starts_with("INDEXER_DAILY_QUOTA_")
                        || reason.starts_with("INDEXER_MONTHLY_QUOTA_")
                );
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

/// Why a title search removed an indexer's releases before scoring them.
pub mod release_search {
    /// Every reason a title search reports for removed releases.
    pub const ALL: &[&str] = &[
        crate::ReleaseSearchReason::NoUsenetClient.code(),
        crate::ReleaseSearchReason::NoTorrentClient.code(),
        crate::ReleaseSearchReason::NoHttpClient.code(),
        crate::ReleaseSearchReason::UsenetClientPluginUnavailable.code(),
        crate::ReleaseSearchReason::TorrentClientPluginUnavailable.code(),
        crate::ReleaseSearchReason::HttpClientPluginUnavailable.code(),
        crate::ReleaseSearchReason::IndexerGrabQuotaExhausted.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("RELEASE_SEARCH_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

pub mod integration {
    /// Fact on `PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS`: how many solvers
    /// stand in the way.
    pub const PROXY_REACHED_THROUGH_SOLVER_COUNT_FACT: &str = "solverCount";
    /// Fact on the SSH transcode host guards: the name of the first such host.
    pub const TRANSCODE_SSH_HOST_NAME_FACT: &str = "hostName";
    /// Fact on the SSH transcode host guards: how many such hosts there are.
    pub const TRANSCODE_SSH_HOST_COUNT_FACT: &str = "hostCount";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::IntegrationReason::SeedingProfileInvalid.code(),
        crate::IntegrationReason::DownloadFilesDeleteUnsupported.code(),
        crate::IntegrationReason::DownloadFilesMayBeLibraryFiles.code(),
        crate::IntegrationReason::DownloadFilesInUse.code(),
        crate::IntegrationReason::IndexerProviderUnavailable.code(),
        crate::IntegrationReason::PluginReturnedInvalidConfigFields.code(),
        crate::IntegrationReason::IndexerSettingsChangedDuringValidation.code(),
        crate::IntegrationReason::NoIndexerManagementClientAvailableProviderType.code(),
        crate::IntegrationReason::NoIndexerProviderAvailableProviderType.code(),
        crate::IntegrationReason::IndexerConnectionTestDidNotReturnValidNewznabCapsDocument.code(),
        crate::IntegrationReason::ApiKeyAppearsMaskedPlaceholderEnterRealKey.code(),
        crate::IntegrationReason::ProxyConfigurationNotFound.code(),
        crate::IntegrationReason::ProxyDisabledIndexer.code(),
        crate::IntegrationReason::ProwlarrIndexersCannotUseChallengeSolvers.code(),
        crate::IntegrationReason::ProviderTypeDoesNotSupportManagedChildSync.code(),
        crate::IntegrationReason::IndexerConnectionTestFailed.code(),
        crate::IntegrationReason::DownloadClientConnectionTestFailed.code(),
        crate::IntegrationReason::DownloadClientFolderUnreachable.code(),
        crate::IntegrationReason::DownloadClientReadOnlyFolderInsideWritable.code(),
        crate::IntegrationReason::DownloadClientWritableFolderInsideWritable.code(),
        crate::IntegrationReason::DownloadClientFolderBehindLink.code(),
        crate::IntegrationReason::BaseUrlInvalid.code(),
        crate::IntegrationReason::BaseUrlHostRequired.code(),
        crate::IntegrationReason::BaseUrlCredentialsForbidden.code(),
        crate::IntegrationReason::DownloadSubmissionNotFound.code(),
        crate::IntegrationReason::DownloadClientDoesNotSupportPasswordRetries.code(),
        crate::IntegrationReason::PasswordRetryRequiresExactDownloadClient.code(),
        crate::IntegrationReason::DownloadUnavailable.code(),
        crate::IntegrationReason::SeedingProfileIdRequired.code(),
        crate::IntegrationReason::SeedingProfileFieldRequired.code(),
        crate::IntegrationReason::SeedingProfileNotFound.code(),
        crate::IntegrationReason::SeedingProfileStillAssigned.code(),
        crate::IntegrationReason::IndexerIdRequired.code(),
        crate::IntegrationReason::IndexerConfigNotFound.code(),
        crate::IntegrationReason::ProwlarrManagementParentsCannotAssignedSeedingProfile.code(),
        crate::IntegrationReason::IndexerProviderDoesNotDeclareSupportedProtocolFamily.code(),
        crate::IntegrationReason::IndexerDoesNotSupportTorrentsSoSeedingProfileCannotAssigned
            .code(),
        crate::IntegrationReason::MinimumSeedersFloorCannotNegative.code(),
        crate::IntegrationReason::LibraryAccessDenied.code(),
        crate::IntegrationReason::ClientTypeRequired.code(),
        crate::IntegrationReason::DownloadClientTypeUnsupported.code(),
        crate::IntegrationReason::ActionPermissionDenied.code(),
        crate::IntegrationReason::ClientIdRequired.code(),
        crate::IntegrationReason::ProxyConfigIdRequired.code(),
        crate::IntegrationReason::ProxyDisabledDownloadClient.code(),
        crate::IntegrationReason::DownloadClientNameRequired.code(),
        crate::IntegrationReason::DownloadClientFieldRequired.code(),
        crate::IntegrationReason::ClientNameRequired.code(),
        crate::IntegrationReason::DownloadClientConfigNotFound.code(),
        crate::IntegrationReason::ManualImportSelectionUnavailable.code(),
        crate::IntegrationReason::ManualImportSelectionTitleUnavailable.code(),
        crate::IntegrationReason::ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload
            .code(),
        crate::IntegrationReason::ManualImportFilesUnavailable.code(),
        crate::IntegrationReason::ManualImportSelectionChanged.code(),
        crate::IntegrationReason::ManualImportOtherPickQueued.code(),
        crate::IntegrationReason::ManualImportCandidateUnavailable.code(),
        crate::IntegrationReason::DownloadClientItemIdRequired.code(),
        crate::IntegrationReason::DownloadNotStateImportedHandRightNow.code(),
        crate::IntegrationReason::StoredProxyProtocolDoesNotMatchProvider.code(),
        crate::IntegrationReason::ProxyFieldRequired.code(),
        crate::IntegrationReason::ProxyConfigNotFound.code(),
        crate::IntegrationReason::ProxyConfigAssignedEnabledIndexerS.code(),
        crate::IntegrationReason::ProxyConfigAssignedEnabledDownloadClientS.code(),
        crate::IntegrationReason::ProxyConfigAssignedOneMoreIndexers.code(),
        crate::IntegrationReason::ProxyConfigAssignedOneMoreDownloadClients.code(),
        crate::IntegrationReason::ProxyReachThroughIsSolver.code(),
        crate::IntegrationReason::ProxyReachThroughSelf.code(),
        crate::IntegrationReason::ProxyReachThroughNotFound.code(),
        crate::IntegrationReason::ProxyReachThroughDisabled.code(),
        crate::IntegrationReason::ProxyReachThroughRequiresSolver.code(),
        crate::IntegrationReason::ProxyConfigReachedThroughBySolvers.code(),
        crate::IntegrationReason::ProxyConfigUsedByTranscodeSshHosts.code(),
        crate::IntegrationReason::ProxyConfigUsedByEnabledTranscodeSshHosts.code(),
        crate::IntegrationReason::OnlySshTunnelProxiesPinHostKey.code(),
        crate::IntegrationReason::WireguardTunnelsNoHostKeyReset.code(),
        crate::IntegrationReason::EnableProxyBeforeTestingOutboundRoute.code(),
        crate::IntegrationReason::AssignIndexerTestHttp3ConnectThroughDestination.code(),
        crate::IntegrationReason::TestUrlInvalid.code(),
        crate::IntegrationReason::ProxyNameRequired.code(),
        crate::IntegrationReason::ProxyBaseUrlRequired.code(),
        crate::IntegrationReason::ProxyBaseUrlInvalid.code(),
        crate::IntegrationReason::ProxyBaseUrlHostRequired.code(),
        crate::IntegrationReason::ProxyUrlCredentialsForbidden.code(),
        crate::IntegrationReason::Http3ConnectEndpointInvalid.code(),
        crate::IntegrationReason::Http3ConnectRequiresHttpsEndpoint.code(),
        crate::IntegrationReason::SshTunnelBaseUrlInvalid.code(),
        crate::IntegrationReason::WireguardBaseUrlInvalid.code(),
        crate::IntegrationReason::HttpProxyBaseUrlInvalid.code(),
        crate::IntegrationReason::Socks4ProxyBaseUrlInvalid.code(),
        crate::IntegrationReason::Socks5ProxyBaseUrlInvalid.code(),
        crate::IntegrationReason::ProxiesDoNotUseChallengeSolverProtocol.code(),
        crate::IntegrationReason::ChallengeSolverProxiesDoNotAcceptUsernamePassword.code(),
        crate::IntegrationReason::Socks4ProxiesDoNotCarryCredentials.code(),
        crate::IntegrationReason::ProxyPasswordRequiresUsername.code(),
        crate::IntegrationReason::PrivateKeyInvalid.code(),
        crate::IntegrationReason::WireguardFieldsWrongTunnelKind.code(),
        crate::IntegrationReason::OnlySshTunnelsTakePrivateKeyPassphrase.code(),
        crate::IntegrationReason::OnlyTunnelsTakePrivateKey.code(),
        crate::IntegrationReason::SshTunnelsRequireUsername.code(),
        crate::IntegrationReason::SshTunnelsDoNotAcceptPasswords.code(),
        crate::IntegrationReason::SshTunnelsRequireEd25519PrivateKey.code(),
        crate::IntegrationReason::WireguardTunnelsAuthenticateKeysNotUsernamePassword.code(),
        crate::IntegrationReason::WireguardTunnelsRequirePrivateKey.code(),
        crate::IntegrationReason::WireguardTunnelsRequirePeerSPublicKeyPeerSection.code(),
        crate::IntegrationReason::WireguardAddressRequired.code(),
        crate::IntegrationReason::NotDnsServerAddress.code(),
        crate::IntegrationReason::TunnelMtuOutOfRange.code(),
        crate::IntegrationReason::Socks5hSocks4aResolveNamesProxy.code(),
        crate::IntegrationReason::RemoteDnsAppliesOnlySocksProxies.code(),
        crate::IntegrationReason::ProxyTimeoutOutOfRange.code(),
        crate::IntegrationReason::DownloadAlreadyResolved.code(),
        crate::IntegrationReason::DownloadNotGrabbed.code(),
        crate::IntegrationReason::TrackedDownloadNotFound.code(),
        crate::IntegrationReason::TrackedDownloadBusyProcessing.code(),
        crate::IntegrationReason::TrackedDownloadNotIgnorable.code(),
        crate::IntegrationReason::TrackedDownloadNotWaitingForImportRetry.code(),
        crate::IntegrationReason::ImportTrackingStateNotEligible.code(),
        crate::IntegrationReason::ImportTrackingDownloadChanged.code(),
        crate::IntegrationReason::ImportTrackingAlreadyResolved.code(),
        crate::IntegrationReason::MaxQueriesPerMinuteOutOfRange.code(),
        crate::IntegrationReason::MaxQueriesPerMinuteSetEachManagedIndexerNotIndexerSyncsThem
            .code(),
        crate::IntegrationReason::IndexerConfigJsonInvalid.code(),
        crate::IntegrationReason::IndexerProviderDeclaresMultipleConnectionUrlConfigFields.code(),
        crate::IntegrationReason::IndexerConnectionUrlRequired.code(),
        crate::IntegrationReason::FieldRequired.code(),
        crate::IntegrationReason::IndexerProviderTypeUnsupported.code(),
        crate::IntegrationReason::IndexerNameRequired.code(),
        crate::IntegrationReason::ProviderTypeRequired.code(),
        crate::IntegrationReason::IndexerConfigIdRequired.code(),
        crate::IntegrationReason::IndexerFieldRequired.code(),
        crate::IntegrationReason::ManagedChildIndexersControlledTheirParentSyncCannotEditedDirectly
            .code(),
        crate::IntegrationReason::ManagedIndexersCannotUseProxy.code(),
        crate::IntegrationReason::MappedDownloadClientNoLongerExists.code(),
        crate::IntegrationReason::ManagedChildIndexersControlledTheirParentSync.code(),
        crate::IntegrationReason::ManagedChildIndexersCannotSyncedDirectly.code(),
        crate::IntegrationReason::ManagedChildIndexerRequiresParent.code(),
        crate::IntegrationReason::ManagedChildIndexerRequiresChildKey.code(),
        crate::IntegrationReason::ProwlarrManagementParentsCannotMappedDownloadClient.code(),
        crate::IntegrationReason::DownloadClientDoesNotSupportAllProtocolFamiliesRequiredIndexer
            .code(),
        crate::IntegrationReason::ManagedChildRoutingScopeUnsupported.code(),
        crate::IntegrationReason::ManagedChildRoutingContainsDuplicateScope.code(),
        crate::IntegrationReason::ManagedChildPlanEntriesRequireChildKey.code(),
        crate::IntegrationReason::ManagedChildPlanContainsDuplicateChildKey.code(),
        crate::IntegrationReason::ManagedChildRequiresName.code(),
        crate::IntegrationReason::ManagedChildRequiresProviderType.code(),
        crate::IntegrationReason::DownloadAlreadyBeingProcessed.code(),
        crate::IntegrationReason::HeldSourcesCouldNotSettled.code(),
        crate::IntegrationReason::IndexerConfigInvalid.code(),
        crate::IntegrationReason::IndexerConnectionUnreachable.code(),
        crate::IntegrationReason::IndexerRequestRejected.code(),
        crate::IntegrationReason::DownloadClientConfigInvalid.code(),
        crate::IntegrationReason::ProxyCredentialsInvalid.code(),
        crate::IntegrationReason::SshPrivateKeyInvalid.code(),
        crate::IntegrationReason::WireguardKeysInvalid.code(),
        crate::IntegrationReason::WireguardAddressInvalid.code(),
    ];

    /// The key of the download-client setting whose folder is refused.
    pub const DOWNLOAD_CLIENT_FOLDER_FIELD_FACT: &str = "fieldKey";
    /// The folder that setting names, as saved.
    pub const DOWNLOAD_CLIENT_FOLDER_FACT: &str = "folder";
    /// The link at that folder, or on the way to it.
    pub const DOWNLOAD_CLIENT_FOLDER_LINK_FACT: &str = "link";
    /// That folder's path with every link resolved: the one to enter instead.
    /// Absent when the link leads nowhere.
    pub const DOWNLOAD_CLIENT_FOLDER_REAL_PATH_FACT: &str = "realPath";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[
        DOWNLOAD_CLIENT_FOLDER_FIELD_FACT,
        DOWNLOAD_CLIENT_FOLDER_FACT,
        DOWNLOAD_CLIENT_FOLDER_LINK_FACT,
        DOWNLOAD_CLIENT_FOLDER_REAL_PATH_FACT,
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod discovery {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::DiscoveryReason::PendingDiscoveryRemovalMissingSubjectKey.code(),
        crate::DiscoveryReason::PendingDiscoveryRematchMissingPreviousSubjectKey.code(),
        crate::DiscoveryReason::PendingDiscoveryChangeMissingSubjectKey.code(),
        crate::DiscoveryReason::PendingDiscoveryChangeMissingRawSubjectJson.code(),
        crate::DiscoveryReason::PendingDiscoveryChangeInvalidRawSubjectJson.code(),
        crate::DiscoveryReason::PendingDiscoveryChangeInvalidPreviousSubjectJson.code(),
        crate::DiscoveryReason::ContextChangeTypeUnsupported.code(),
        crate::DiscoveryReason::HomeHeroNotFound.code(),
        crate::DiscoveryReason::IncrementalReloadResolvesChangedSubjectsAboveSmgLimit.code(),
        crate::DiscoveryReason::NeighborTargetKeyUnsupported.code(),
        crate::DiscoveryReason::NeighborTargetKeyFacetMismatch.code(),
    ];
}

pub mod library_graph {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::LibraryGraphReason::GatewayQueueFull.code(),
        crate::LibraryGraphReason::GatewayUnavailable.code(),
        crate::LibraryGraphReason::GatewayFailed.code(),
        crate::LibraryGraphReason::StoreFailed.code(),
        crate::LibraryGraphReason::ReadSuperseded.code(),
    ];
}

pub mod application_upgrade {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::ApplicationUpgradeReason::InstallerDigestInvalid.code(),
        crate::ApplicationUpgradeReason::ExpectedtagRequired.code(),
        crate::ApplicationUpgradeReason::ExpectedversionRequired.code(),
        crate::ApplicationUpgradeReason::NoApplicationUpdateNoticeUnavailable.code(),
        crate::ApplicationUpgradeReason::ApplicationUpdateNoticeUnavailable.code(),
        crate::ApplicationUpgradeReason::ExpectedtagDoesNotMatchCurrentApplicationUpdateNotice
            .code(),
        crate::ApplicationUpgradeReason::ExpectedversionDoesNotMatchCurrentApplicationUpdateNotice
            .code(),
        crate::ApplicationUpgradeReason::ExpectedversionInvalid.code(),
        crate::ApplicationUpgradeReason::InstallationUnavailable.code(),
        crate::ApplicationUpgradeReason::JobAlreadyRunning.code(),
        crate::ApplicationUpgradeReason::UpgradeManifestTagDoesNotMatchExpectedtag.code(),
        crate::ApplicationUpgradeReason::UpgradeManifestVersionDoesNotMatchExpectedversion.code(),
        crate::ApplicationUpgradeReason::RunningExecutableNoParentDirectory.code(),
        crate::ApplicationUpgradeReason::BackupAlreadyExists.code(),
        crate::ApplicationUpgradeReason::JournalSchemaUnsupported.code(),
        crate::ApplicationUpgradeReason::JournalPhaseUnsupported.code(),
        crate::ApplicationUpgradeReason::RunNotFound.code(),
        crate::ApplicationUpgradeReason::InsufficientFreeSpaceApplicationUpgrade.code(),
    ];
}

pub mod subtitles {

    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::SubtitleReason::BatchSelectionInvalid.code(),
        crate::SubtitleReason::BatchDisabled.code(),
        crate::SubtitleReason::BatchLanguagesRequired.code(),
        crate::SubtitleReason::BatchAlreadyRunning.code(),
        crate::SubtitleReason::SubtitleLanguageCodeInvalid.code(),
        crate::SubtitleReason::SubtitleFormatUnsupported.code(),
        crate::SubtitleReason::SubtitleProviderConfigNameRequired.code(),
        crate::SubtitleReason::SubtitleProviderTypeRequired.code(),
        crate::SubtitleReason::SubtitleProviderConfigFieldRequired.code(),
        crate::SubtitleReason::SubtitleProviderConfigNotFound.code(),
        crate::SubtitleReason::SubtitlePluginProviderTypeNotFound.code(),
        crate::SubtitleReason::SubtitleProviderConfigJsonInvalid.code(),
        crate::SubtitleReason::FileTooSmallSubtitleFileHash.code(),
        crate::SubtitleReason::SubtitleArtifactFormatUnsupported.code(),
        crate::SubtitleReason::SidecarSymlinkForbidden.code(),
        crate::SubtitleReason::SubtitleSidecarInvalid.code(),
        crate::SubtitleReason::SubtitleSidecarExceedsContentProbeSizeLimit.code(),
        crate::SubtitleReason::SubtitleSidecarChangedDuringContentProbe.code(),
        crate::SubtitleReason::NoEnabledSubtitleProvidersNotConfigured.code(),
        crate::SubtitleReason::SubtitleProviderNotNotFound.code(),
        crate::SubtitleReason::MediaFileNotFound.code(),
        crate::SubtitleReason::TitleNotFound.code(),
        crate::SubtitleReason::ArchiveSubtitleNotFound.code(),
        crate::SubtitleReason::SubtitleArtifactExceedsNestingInputLimits.code(),
        crate::SubtitleReason::SubtitleArtifactsContainTooManyFiles.code(),
        crate::SubtitleReason::ArchivePluginDoesNotSupportSubtitleArchiveFormat.code(),
        crate::SubtitleReason::SubtitleArchiveMultipleEquallyRankedSubtitleFiles.code(),
        crate::SubtitleReason::SubtitleArchiveContainsTooManyFiles.code(),
        crate::SubtitleReason::ArchivePluginOutputEscapedOutputRoot.code(),
        crate::SubtitleReason::SubtitleArtifactExpandsBeyondByteLimit.code(),
        crate::SubtitleReason::ExistingSubtitleNotDownloaded.code(),
        crate::SubtitleReason::ProfileNotFound.code(),
        crate::SubtitleReason::ProfileInUse.code(),
        crate::SubtitleReason::ProfileDefaultNotDeletable.code(),
        crate::SubtitleReason::ProfileNameRequired.code(),
        crate::SubtitleReason::ProfileNameTaken.code(),
        crate::SubtitleReason::ProfileCutoffNotInProfile.code(),
        crate::SubtitleReason::MissingCursorInvalid.code(),
        crate::SubtitleReason::SubtitleNotFound.code(),
        crate::SubtitleReason::UploadEmpty.code(),
        crate::SubtitleReason::UploadUnreadable.code(),
        crate::SubtitleReason::UploadNotRecorded.code(),
        crate::SubtitleReason::UploadTooLarge.code(),
        crate::SubtitleReason::UploadFormatUnsupported.code(),
        crate::SubtitleReason::UploadDestinationTaken.code(),
        crate::SubtitleReason::TimingFormatUnsupported.code(),
        crate::SubtitleReason::ShiftOutOfRange.code(),
        crate::SubtitleReason::ResyncReferenceInvalid.code(),
        crate::SubtitleReason::ResyncAudioTrackInvalid.code(),
        crate::SubtitleReason::ResyncEmbeddedReadLimit.code(),
        crate::SubtitleReason::SyncPluginUnavailable.code(),
        crate::SubtitleReason::GenerateSourceInvalid.code(),
        crate::SubtitleReason::GenerateTrackUnsupported.code(),
        crate::SubtitleReason::GenerateInputUnreadable.code(),
        crate::SubtitleReason::GenerateInputEmpty.code(),
        crate::SubtitleReason::GenerateInputTooLarge.code(),
        crate::SubtitleReason::GenerateReadLimit.code(),
        crate::SubtitleReason::GenerateGeneratorUnavailable.code(),
        crate::SubtitleReason::GenerateAlreadyRunning.code(),
        crate::SubtitleReason::GenerateDestinationTaken.code(),
        crate::SubtitleReason::GenerateNotRecorded.code(),
        crate::SubtitleReason::GenerateLanguageRequired.code(),
        crate::SubtitleReason::GenerateResourceUnavailable.code(),
        crate::SubtitleReason::GenerateDisabled.code(),
        crate::SubtitleReason::GenerateNoText.code(),
        crate::SubtitleReason::GenerateOutputTooLarge.code(),
        crate::SubtitleReason::GenerateTimedOut.code(),
        crate::SubtitleReason::GenerateFailed.code(),
        crate::SubtitleReason::CleanupLanguageUnsupported.code(),
        crate::SubtitleReason::CleanupFormatUnsupported.code(),
        crate::SubtitleReason::CleanupFailed.code(),
        crate::SubtitleReason::OcrBacklogWindowEnded.code(),
        crate::SubtitleReason::OcrBacklogFilesFailed.code(),
        crate::SubtitleReason::ApplyBusy.code(),
        crate::SubtitleReason::ApplyRecycleBinUnavailable.code(),
        crate::SubtitleReason::ApplyFileChanged.code(),
        crate::SubtitleReason::ApplyUnchanged.code(),
        crate::SubtitleReason::ApplyResyncNotAligned.code(),
        crate::SubtitleReason::ApplyPreviewChanged.code(),
    ];
}

pub mod jobs {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::JobsReason::ScriptNotScheduledScript.code(),
        crate::JobsReason::ScheduledScriptDisabled.code(),
        crate::JobsReason::ScriptNotFound.code(),
        crate::JobsReason::AlreadyRunning.code(),
        crate::JobsReason::ScheduledScriptAlreadyRunning.code(),
        crate::JobsReason::CustomJobRunDoesNotNameScript.code(),
        crate::JobsReason::ScheduledScriptNoLongerExists.code(),
        crate::JobsReason::ActionPermissionDenied.code(),
        crate::JobsReason::CustomJobRunNeedsIdScheduledScriptRun.code(),
        crate::JobsReason::FullHashBackfillShuttingDown.code(),
        crate::JobsReason::ArtworkEncodingShuttingDown.code(),
        crate::JobsReason::OnlyRunConfiguredSchedule.code(),
        crate::JobsReason::NoLibraries.code(),
        crate::JobsReason::BackgroundLibraryRefreshTemporarilyDisabled.code(),
        crate::JobsReason::TitleDeletionJobsInvalid.code(),
        crate::JobsReason::TitleRenameJobsInvalid.code(),
        crate::JobsReason::LibraryDeletionJobsInvalid.code(),
        crate::JobsReason::MediaFileDeletionJobsInvalid.code(),
        crate::JobsReason::SelectFilesSeasonsTitlesRefreshScores.code(),
        crate::JobsReason::RecycleRestoreJobsInvalid.code(),
        crate::JobsReason::RecyclePurgeJobsInvalid.code(),
        crate::JobsReason::AcquisitionSearchJobsInvalid.code(),
        crate::JobsReason::ReleaseGrabJobsInvalid.code(),
        crate::JobsReason::ApplicationUpgradeJobsInvalid.code(),
        crate::JobsReason::LocationOperationsInvalid.code(),
        crate::JobsReason::ImportJobsInvalid.code(),
        crate::JobsReason::ServicePassJobsInvalid.code(),
        crate::JobsReason::OwnFlowJobsInvalid.code(),
        crate::JobsReason::DiscoveryIncrementalRequiresActiveGeneration.code(),
        crate::JobsReason::DiscoveryIncrementalRequiresPreviousFingerprint.code(),
        crate::JobsReason::RecycleBinItemRequired.code(),
        crate::JobsReason::RecycleBinBatchesLimitedItems.code(),
        crate::JobsReason::RecycleBinBatchesCannotIncludeSameItemMoreOnce.code(),
        crate::JobsReason::SymlinkRefused.code(),
        crate::JobsReason::RegularFileRequired.code(),
        crate::JobsReason::ReplaceRecycleBinUnavailable.code(),
        crate::JobsReason::ViewRecycleBinPermissionDenied.code(),
        crate::JobsReason::RecycleRestoreAlreadyRunning.code(),
        crate::JobsReason::SelectedRecycleEntriesCannotShareSameRestoreDestination.code(),
        crate::JobsReason::RecycleRestorePreviewStale.code(),
        crate::JobsReason::RecycleRestoreAlreadyRunningOneSelectedDestinations.code(),
        crate::JobsReason::RecycleEntryNotFound.code(),
        crate::JobsReason::RecycleOperationAlreadyRunning.code(),
        crate::JobsReason::LibraryAccessDenied.code(),
        crate::JobsReason::PathOutsideLibraryRoot.code(),
        crate::JobsReason::RestoreDestinationChangedAfterConfirmation.code(),
        crate::JobsReason::EmptyingRecycleBinAlreadyRunning.code(),
        crate::JobsReason::TaskFailed.code(),
        crate::JobsReason::RunNotActive.code(),
        crate::JobsReason::RunNotCancellable.code(),
        crate::JobsReason::RunNotPausable.code(),
        crate::JobsReason::RunNotPaused.code(),
        crate::JobsReason::RunCancelRequested.code(),
        crate::JobsReason::RunControlDenied.code(),
        crate::JobsReason::RunSharedCancelDenied.code(),
        crate::JobsReason::RunAbandoned.code(),
        crate::JobsReason::RunCancelled.code(),
    ];
}

pub mod events {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::EventReason::LibraryAccessDenied.code(),
        crate::EventReason::ActivePluginInstallProgressNotFound.code(),
        crate::EventReason::EpisodeNotFound.code(),
    ];
}

/// Conditions of the one extraction a tracked download's archives get.
pub mod archive_extraction {
    pub const ALL: &[&str] = &[
        crate::ArchiveExtractionReason::InProgress.code(),
        crate::ArchiveExtractionReason::Interrupted.code(),
        crate::ArchiveExtractionReason::WorkspaceOccupied.code(),
        crate::ArchiveExtractionReason::Failed.code(),
        crate::ArchiveExtractionReason::PasswordRequired.code(),
        crate::ArchiveExtractionReason::TimedOut.code(),
        crate::ArchiveExtractionReason::Waiting.code(),
        crate::ArchiveExtractionReason::Blocked.code(),
        crate::ArchiveExtractionReason::Held.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    #[test]
    fn reasons_are_distinct_and_area_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for reason in ALL {
            assert!(reason.starts_with("ARCHIVE_EXTRACTION_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
            assert!(seen.insert(reason));
        }
    }
}

/// The kinds of download failure Scryer classifies itself, rather than
/// relaying the download client's report.
pub mod download_failure {
    pub const ALL: &[&str] = &[
        crate::DownloadFailureReason::UnwantedExecutables.code(),
        crate::DownloadFailureReason::ImportRefused.code(),
        crate::DownloadFailureReason::Stalled.code(),
        crate::DownloadFailureReason::StalledEntryKept.code(),
    ];
}

/// Why Scryer itself wrote a blocklist entry. Stored as the entry's reason.
pub mod blocklist {
    pub const ALL: &[&str] = &[crate::BlocklistReason::ImportNotAnUpgrade.code()];
}

/// Why automatic grab admission refused a candidate, where the refusal has a
/// code of its own.
pub mod admission {
    pub const ALL: &[&str] = &[
        crate::GrabAdmissionReason::QueuedItemBlocksUpgrade.code(),
        crate::GrabAdmissionReason::HeldForOtherProfile.code(),
        crate::GrabAdmissionReason::AboveArchivalQuality.code(),
    ];
}

/// What the archive workspace health check reports. Each result carries its
/// counts as facts beside the sentence.
pub mod archive_workspace_health {
    pub const ALL: &[&str] = &[
        crate::HealthCheckReason::ArchiveScratchInUse.as_str(),
        crate::HealthCheckReason::ArchiveExtractionsBlocked.as_str(),
        crate::HealthCheckReason::ArchiveUnmarkedEntries.as_str(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    #[test]
    fn reasons_are_distinct_and_area_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for reason in ALL {
            assert!(reason.starts_with("ARCHIVE_WORKSPACE_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
            assert!(seen.insert(reason));
        }
    }
}

pub mod disc;
#[cfg(all(test, unit_test_group = "7"))]
mod released_codes_tests;

pub mod import {
    use super::disc::DiscImportReason;

    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::error_reasons::import::DiscImportReason::TitleUnclear.code(),
        crate::error_reasons::import::DiscImportReason::StreamsUnclear.code(),
        crate::error_reasons::import::DiscImportReason::Scrambled.code(),
        crate::error_reasons::import::DiscImportReason::NavigationIncomplete.code(),
        crate::error_reasons::import::DiscImportReason::MultiAngle.code(),
        crate::error_reasons::import::DiscImportReason::BdjUnresolved.code(),
        crate::error_reasons::import::DiscImportReason::StillOrInteractive.code(),
        crate::error_reasons::import::DiscImportReason::FormatUnsupported.code(),
        crate::error_reasons::import::DiscImportReason::RemuxQueued.code(),
        crate::error_reasons::import::DiscImportReason::RemuxEnded.code(),
        crate::error_reasons::import::DiscImportReason::NoRemuxPolicy.code(),
        crate::error_reasons::import::DiscImportReason::SeamUnaligned.code(),
        crate::error_reasons::import::DiscImportReason::LayoutTooLarge.code(),
        crate::error_reasons::import::DiscImportReason::DolbyVisionUnclear.code(),
        crate::error_reasons::import::DiscImportReason::DolbyVisionNeedsRemux.code(),
        crate::error_reasons::import::DiscImportReason::OtherTitleQueued.code(),
        crate::error_reasons::import::DiscImportReason::TitleAlreadyPlaced.code(),
        crate::error_reasons::import::DiscImportReason::TranscodingDisabled.code(),
        crate::ImportReason::IncumbentOtherQualityProfile.code(),
        crate::ImportReason::DestinationOtherQualityProfile.code(),
        crate::ImportReason::QualityProfileNotOnTitle.code(),
        crate::ImportReason::ReportedSourceIsLibraryFile.code(),
        crate::ImportReason::ReportedSourceInRecycleFolder.code(),
        crate::ImportReason::ManualImportVerdictRequestTooLarge.code(),
        crate::ImportReason::IncumbentIdentityUndecided.code(),
        crate::ImportReason::RetryLimitReached.code(),
        crate::ImportReason::IncumbentPlacedByThisDownload.code(),
        crate::ImportReason::UnparseableEpisodeMember.code(),
        crate::ImportReason::EpisodeTitleNamesAnotherEpisode.code(),
        crate::ImportReason::DestinationParentChanged.code(),
        crate::ImportReason::UpgradePreparationFailed.code(),
        crate::ImportReason::MediaRootRequired.code(),
        crate::ImportReason::PathOutsideLibraryRoot.code(),
        crate::ImportReason::RecycleBinConfigRequired.code(),
        crate::ImportReason::SymlinkRefused.code(),
        crate::ImportReason::RegularFileRequired.code(),
        crate::ImportReason::UpgradeRecycleBinPathUnsafe.code(),
        crate::ImportReason::DestinationOccupied.code(),
        crate::ImportReason::ScriptSTriggerCannotChangedAfterCreated.code(),
        crate::ImportReason::ScriptNotFound.code(),
        crate::ImportReason::ScheduledScriptsRequireSchedule.code(),
        crate::ImportReason::ArrSourceWarmupResultNotFound.code(),
        crate::ImportReason::ProwlarrWarmupResultNotFound.code(),
        crate::ImportReason::ExternalImportSetupSecretDraftCannotEmpty.code(),
        crate::ImportReason::ExternalImportSetupSecretDraftSupportsMostInstanceApiKeys.code(),
        crate::ImportReason::ExternalImportSetupSecretDraftSupportsMost.code(),
        crate::ImportReason::ExternalImportSetupInstanceidDuplicated.code(),
        crate::ImportReason::ExternalImportSetupDedupkeyDuplicated.code(),
        crate::ImportReason::ExternalImportSetupSecretDraftRequired.code(),
        crate::ImportReason::ExternalImportSetupSecretDraftOutOfRange.code(),
        crate::ImportReason::CompletedDownloadNotObservedYet.code(),
        crate::ImportReason::GrabDownloadCameCouldNotResolved.code(),
        crate::ImportReason::ManualImportPathUnavailable.code(),
        crate::ImportReason::ManualImportFileInvalid.code(),
        crate::ImportReason::ManualImportSourceRootUnavailable.code(),
        crate::ImportReason::ManualImportFileUnavailable.code(),
        crate::ImportReason::ManualImportFileOutsideTrustedSourceRoot.code(),
        crate::ImportReason::ManualImportSourceRootNotFileDirectory.code(),
        crate::ImportReason::ManualImportFilePathOutsideTrustedSourceRoot.code(),
        crate::ImportReason::ManualImportSourceNotFile.code(),
        crate::ImportReason::DiscImportTargetsInvalid.code(),
        crate::ImportReason::ResourceNotFound.code(),
        crate::ImportReason::StatusOnlyFailedSkippedImportsRetried.code(),
        crate::ImportReason::LibraryAccessDenied.code(),
        crate::ImportReason::DownloadAlreadyBeingImported.code(),
        crate::ImportReason::ChangedWhileRetryRequested.code(),
        crate::ImportReason::SourceUnavailable.code(),
        crate::ImportReason::DownloadBusyImportChanged.code(),
        crate::ImportReason::DownloadNoTitleAuthorizeReleaseAgainst.code(),
        crate::ImportReason::ReleasingTheseSourcesAlsoReleasesImportTitleMayNotResolveImports
            .code(),
        crate::ImportReason::DownloadNoStableIdentityYet.code(),
        crate::ImportReason::DownloadStillBeingImported.code(),
        crate::ImportReason::NotHoldingSources.code(),
        crate::ImportReason::ArchiveMatchedTitleButExtractedWorkspaceCouldNotMovedWithoutCopying
            .code(),
        crate::ImportReason::ArchiveReextractionFailed.code(),
        crate::ImportReason::ManualTitleOutsideDurableScryerSubmissionTitle.code(),
        crate::ImportReason::SceneSubtitleFileCountLimitExceeded.code(),
        crate::ImportReason::SceneSubtitleAggregateSizeLimitExceeded.code(),
        crate::ImportReason::SceneSubtitleDeliveryContextUnavailable.code(),
        crate::ImportReason::ImportedVideoNoFilenameStem.code(),
        crate::ImportReason::ImportedVideoNoParentDirectory.code(),
        crate::ImportReason::MultipleSceneSubtitlesMapSameDestination.code(),
        crate::ImportReason::SceneSubtitleStagingWorkspaceUnavailable.code(),
        crate::ImportReason::InsufficientDiskAllowanceSceneSubtitles.code(),
        crate::ImportReason::SceneSubtitleLiesOutsideOwnedWorkspace.code(),
        crate::ImportReason::SceneSubtitleWorkspaceIdentityChanged.code(),
        crate::ImportReason::SceneSubtitlePathComponentInvalid.code(),
        crate::ImportReason::SceneSubtitlePathInvalid.code(),
        crate::ImportReason::SceneSubtitleNotRegularFile.code(),
        crate::ImportReason::SceneSubtitlePathNoFilename.code(),
        crate::ImportReason::SceneSubtitleHandleLiesOutsideOwnedWorkspaceReparsePoint.code(),
        crate::ImportReason::SceneSubtitleHandlePathInvalidUtf16.code(),
        crate::ImportReason::SceneSubtitlePathContainsSymlink.code(),
        crate::ImportReason::ClientReportedSubtitleReparsePoint.code(),
        crate::ImportReason::ClientReportedSubtitleNotRegularFile.code(),
        crate::ImportReason::SceneSubtitleDirectoryNestingLimitExceeded.code(),
        crate::ImportReason::SceneSubtitleDirectoryEntryLimitExceeded.code(),
        crate::ImportReason::SceneSubtitleStagingRequiresOwnedArchiveWorkspace.code(),
        crate::ImportReason::SceneSubtitleNotBoundedRegularFile.code(),
        crate::ImportReason::SceneSubtitleSizeLimitExceeded.code(),
        crate::ImportReason::SceneSubtitleDestinationAlreadyExistsDifferentContents.code(),
        crate::ImportReason::RecordConflictsCompletedSourceIdentity.code(),
        crate::ImportReason::CompletedSourceNoTrustworthyDownloadIdentity.code(),
        crate::ImportReason::ClientJobIdNowBelongsDifferentDownload.code(),
        crate::ImportReason::RetryAlreadyRunningAwaitingReconciliation.code(),
        crate::ImportReason::DownloadFailed.code(),
        crate::ImportReason::DownloadAlreadySettled.code(),
        crate::ImportReason::DownloadClientConfigurationNoLongerMatchesSource.code(),
        crate::ImportReason::ClientReturnedDifferentDownloadIdentity.code(),
        crate::ImportReason::ClientDoesNotReportCompletedDownload.code(),
        crate::ImportReason::DownloadStateUnavailable.code(),
        crate::ImportReason::NoCompletedImportAttemptUnavailable.code(),
        crate::ImportReason::NewerImportAttemptOwnsDownload.code(),
        crate::ImportReason::RetryImportRecordNotFound.code(),
        crate::ImportReason::DownloadAwaitingImportRetryReconciliation.code(),
        crate::ImportReason::MediaFileNotFound.code(),
        crate::ImportReason::SavedDiscSelectionChangedBeforeImportMetadataPublished.code(),
        crate::ImportReason::MediaFileChangedBeforeImportMetadataPublished.code(),
        crate::ImportReason::ArchiveExtractionRequiresResolvedImportDestinationBeforeStagingOutput
            .code(),
        crate::ImportReason::ArchiveHoldsArchivesNestedMoreLevelsDeep.code(),
        crate::ImportReason::ArchiveHoldsMoreNestedArchives.code(),
        crate::ImportReason::ArchiveOutputDirectoryNotInsideStagingWorkspace.code(),
        crate::ImportReason::ArchiveStagingOutputDirectoryNotEmpty.code(),
        crate::ImportReason::ArchiveSourceLiesInsideOwnExtractionOutput.code(),
        crate::ImportReason::ArchiveSourceSymlinkForbidden.code(),
        crate::ImportReason::ArchiveSourceOnNetworkShare.code(),
        crate::ImportReason::DownloadHoldsMoreArchiveSets.code(),
        crate::ImportReason::ArchiveSourceMetadataExceedsEntryLimit.code(),
        crate::ImportReason::ArchiveSourceMetadataMustIdentifyRegularFile.code(),
        crate::ImportReason::ArchiveSourceMetadataEscapesSourceDirectory.code(),
        crate::ImportReason::ArchivePluginDoesNotSupportExtraction.code(),
        crate::ImportReason::ArchivePluginManifestOutputNotRegularFile.code(),
        crate::ImportReason::ArchivePluginManifestSizeMismatch.code(),
        crate::ImportReason::ArchivePluginOutputContainsTooManyEntries.code(),
        crate::ImportReason::ArchivePluginOutputContainsSymlink.code(),
        crate::ImportReason::ArchivePluginOutputContainsTooManyDirectories.code(),
        crate::ImportReason::ArchivePluginOutputNotRegularFile.code(),
        crate::ImportReason::ArchivePluginOutputContainsTooManyFiles.code(),
        crate::ImportReason::ArchivePluginOutputTooLarge.code(),
        crate::ImportReason::ArchivePluginOutputExceedsBytes.code(),
        crate::ImportReason::UnsafeArchiveEntryPath.code(),
        crate::ImportReason::ArchiveEntryEscapesExtractionDirectory.code(),
        crate::ImportReason::ArchiveSourceNotRegularDirectory.code(),
        crate::ImportReason::ArchiveDiscoveryEntryLimitExceeded.code(),
        crate::ImportReason::ArchiveDiscoveryDirectoryDepthLimitExceeded.code(),
        crate::ImportReason::ManualImportSourceConflictingCanonicalDownloadIdentity.code(),
        crate::ImportReason::ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload.code(),
        crate::ImportReason::ExtractedArchiveWorkspaceUnavailable.code(),
        crate::ImportReason::DiscSelectionCannotIncludeSeparateEpisodeSeriesMovieTarget.code(),
        crate::ImportReason::DiscSelectionMappingLimitExceededInvalid.code(),
        crate::ImportReason::DiscTitlesRequireDistinctExplicitSingleEpisodeMappings.code(),
        crate::ImportReason::EpisodicDiscsRequirePlaybackTitleMappings.code(),
        crate::ImportReason::ManualImportMappingRequiresEpisodeIdSeriesMovieLinkId.code(),
        crate::ImportReason::ManualImportMappingCannotIncludeBothEpisodeIdSeriesMovieLinkId.code(),
        crate::ImportReason::ManualImportCandidateRequired.code(),
        crate::ImportReason::ManualImportCandidateIdRequired.code(),
        crate::ImportReason::ManualImportCandidateIdsInvalid.code(),
        crate::ImportReason::ManualImportEpisodeTargetUnavailable.code(),
        crate::ImportReason::ManualImportEpisodeTargetDoesNotBelongTitle.code(),
        crate::ImportReason::ManualImportSeriesMovieTargetUnavailable.code(),
        crate::ImportReason::ManualImportSeriesMovieTargetDoesNotBelongTitle.code(),
        crate::ImportReason::ManualImportSourceRootRequired.code(),
        crate::ImportReason::MappedDiscEpisodeNoLongerBelongsImportTitle.code(),
        crate::ImportReason::ManualImportRequestMissingActor.code(),
        crate::ImportReason::ManualImportRequestActorNoLongerExists.code(),
        crate::ImportReason::CleanupLocatorReusedIdentityAmbiguous.code(),
        crate::ImportReason::DownloadClientCompletedDownloadNotFound.code(),
        crate::ImportReason::DownloadPayloadDirectoryTooManyEntriesInventorySafely.code(),
        crate::ImportReason::DownloadPayloadDirectoryNoLongerRealDirectory.code(),
        crate::ImportReason::DownloadPayloadInventoryEntryNotSafeRelativePath.code(),
        crate::ImportReason::NzbgetCleanupIdentityChanged.code(),
        crate::ImportReason::NzbgetTerminalCleanupMetadataNotFound.code(),
        crate::ImportReason::NzbgetNativeDeletionPathUnverified.code(),
        crate::ImportReason::NzbgetNativeDeletionParentUnavailable.code(),
        crate::ImportReason::NzbgetHistoryRemovalWouldDeleteRetainedUnverifiedData.code(),
        crate::ImportReason::DownloadClientPayloadCleanupRequiresConfiguredClientId.code(),
        crate::ImportReason::DownloadClientNotFound.code(),
        crate::ImportReason::DownloadClientPathMappingUnusableLocalRoot.code(),
        crate::ImportReason::DownloadClientPayloadPathInvalid.code(),
        crate::ImportReason::PayloadPathUnsafe.code(),
        crate::ImportReason::CleanupTargetIsOutputRoot.code(),
        crate::ImportReason::PayloadOverlapsRecycleRoot.code(),
        crate::ImportReason::CleanupTargetOverlapsLibraryRoot.code(),
        crate::ImportReason::FilePayloadCleanupRequiresDurableJobOwnership.code(),
        crate::ImportReason::FilePayloadOwnershipUnverified.code(),
        crate::ImportReason::FilePayloadChangedSinceImport.code(),
        crate::ImportReason::PayloadDirectoryOwnershipUnverified.code(),
        crate::ImportReason::PayloadShareLocationUnresolved.code(),
        crate::ImportReason::DownloadClientPayloadPathNotFileDirectorySymlink.code(),
        crate::ImportReason::DownloadClientPayloadCleanupCheckpointNotDirectory.code(),
        crate::ImportReason::DownloadClientPayloadPathOutsideOutputRoot.code(),
        crate::ImportReason::DownloadClientPayloadPathTraversesSymlink.code(),
        crate::ImportReason::DoNotAccessAnyLibraries.code(),
        crate::ImportReason::ActiveImportStreamNotFound.code(),
        crate::ImportReason::Unavailable.code(),
        crate::ImportReason::CleanupStateInvalid.code(),
        crate::ImportReason::CleanupAttributionMissing.code(),
        crate::ImportReason::FileNotFound.code(),
        crate::ImportReason::PermissionDenied.code(),
        crate::ImportReason::DiskFull.code(),
        crate::ImportReason::IoFailed.code(),
        crate::ImportReason::EpisodeNotFound.code(),
        crate::ImportReason::EpisodeLookupFailed.code(),
        crate::ImportReason::SourceJobFailed.code(),
        crate::ImportReason::DestinationIsSource.code(),
        crate::ImportReason::DestinationAliasUnknown.code(),
        crate::ImportReason::CopyKeptSourceGone.code(),
        crate::ImportReason::DestinationContentDiffers.code(),
    ];

    /// The path where a failed copy was kept.
    pub const KEPT_PATH_FACT: &str = "keptPath";
    /// Why an import's source could not be read: a code of
    /// `scryer_domain::ImportSourceFault`.
    pub const SOURCE_FAULT_FACT: &str = "sourceFault";
    /// The quality profile key a refusal is about; empty for the main profile.
    pub const PROFILE_SLOT_FACT: &str = "profileSlot";

    /// How many titles on the disc are long enough to be the film.
    pub const DISC_CANDIDATE_COUNT_FACT: &str = "discCandidateCount";
    /// The durations of the two longest such titles, in whole seconds, longest first.
    pub const DISC_TOP_DURATIONS_FACT: &str = "discTopDurationsSeconds";
    /// The disc title a hold is about, by its playlist id.
    pub const DISC_TITLE_FACT: &str = "discTitle";
    /// The position, from 0, of the play item whose stream list is the cause.
    pub const DISC_PLAY_ITEM_FACT: &str = "discPlayItem";
    /// The stream list a hold is about: `video`, `audio`, `subtitle` or `table`.
    pub const DISC_STREAM_CATEGORY_FACT: &str = "discStreamCategory";
    /// The position, from 0, of the stream in its list.
    pub const DISC_STREAM_POSITION_FACT: &str = "discStreamPosition";
    /// How many camera angles the title has.
    pub const DISC_ANGLE_COUNT_FACT: &str = "discAngleCount";
    /// The disc format found, for example `dvd`.
    pub const DISC_FORMAT_FACT: &str = "discFormat";
    /// Which Dolby Vision check a disc failed: `layer_paths` (not exactly one enhancement-layer path), `layer_clips` (its clips are not the title's), `layer_stream` (a clip does not hold exactly one layer stream) or `layer_packet_id` (the layer's packet id changes between clips).
    pub const DISC_DOLBY_VISION_CHECK_FACT: &str = "discDolbyVisionCheck";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[
        KEPT_PATH_FACT,
        SOURCE_FAULT_FACT,
        PROFILE_SLOT_FACT,
        DISC_CANDIDATE_COUNT_FACT,
        DISC_TOP_DURATIONS_FACT,
        DISC_TITLE_FACT,
        DISC_PLAY_ITEM_FACT,
        DISC_STREAM_CATEGORY_FACT,
        DISC_STREAM_POSITION_FACT,
        DISC_ANGLE_COUNT_FACT,
        DISC_FORMAT_FACT,
        DISC_DOLBY_VISION_CHECK_FACT,
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod notifications {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::NotificationReason::EventTypeUnknown.code(),
        crate::NotificationReason::EventTypeNotSubscribable.code(),
        crate::NotificationReason::ChannelNameRequired.code(),
        crate::NotificationReason::ChannelTypeInvalid.code(),
        crate::NotificationReason::MediaServerNotificationTargetsInvalid.code(),
        crate::NotificationReason::ChannelsCannotReferenceMediaServerConnections.code(),
        crate::NotificationReason::ChannelNotFound.code(),
        crate::NotificationReason::ProviderDoesNotSupportTestNotifications.code(),
        crate::NotificationReason::PluginChannelTypeNotFound.code(),
        crate::NotificationReason::SubscriptionNotFound.code(),
        crate::NotificationReason::ChannelDisabled.code(),
        crate::NotificationReason::MediaServerNotificationProvidersInvalid.code(),
        crate::NotificationReason::MediaServerConnectionNotFound.code(),
        crate::NotificationReason::MediaServerConnectionDisabled.code(),
        crate::NotificationReason::ProviderUnavailable.code(),
        crate::NotificationReason::ProviderDoesNotSupportEvent.code(),
        crate::NotificationReason::MediaServerProviderInvalid.code(),
        crate::NotificationReason::ChannelMediaServerConnectionProviderDoesNotMatchChannelType
            .code(),
        crate::NotificationReason::PlexMediaServerBaseUrlInvalid.code(),
        crate::NotificationReason::ConfigurationInvalid.code(),
        crate::NotificationReason::ProviderRequires.code(),
        crate::NotificationReason::TargetKindInvalid.code(),
        crate::NotificationReason::TargetIdRequiredTargetKind.code(),
        crate::NotificationReason::TargetKindRequiredWhenTargetIdProvided.code(),
        crate::NotificationReason::SubscriptionTargetRequired.code(),
    ];
}

pub mod services {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::ServiceReason::MaintenanceOperationProgress.code(),
        crate::ServiceReason::ActionPermissionDenied.code(),
        crate::ServiceReason::LibraryAccessDenied.code(),
        crate::ServiceReason::TitleIdentityRequired.code(),
        crate::ServiceReason::MovieMetadataResponseMissingTitleNotFound.code(),
        crate::ServiceReason::TitleIdsOutOfRange.code(),
        crate::ServiceReason::DownloadClientItemIdRequired.code(),
        crate::ServiceReason::CompletedDownloadNotFound.code(),
        crate::ServiceReason::DownloadClientReferencesProxyConfigurationWhichNotFound.code(),
        crate::ServiceReason::DownloadClientAssignedProxyWhichDisabled.code(),
    ];
}

pub mod media {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::MediaReason::ImageSourceGone.code(),
        crate::MediaReason::ImportMatchesBadFile.code(),
        crate::MediaReason::BadFileLookupFailed.code(),
        crate::MediaReason::UpgradeReplacesBadFile.code(),
        crate::MediaReason::RemediationNotAvailable.code(),
        crate::MediaReason::RecycleFailed.code(),
        crate::MediaReason::DetailsTooLong.code(),
        crate::MediaReason::ReasonRequiresDetails.code(),
        crate::MediaReason::ReasonUnknown.code(),
        crate::MediaReason::RecycleHardlinkedFile.code(),
        crate::MediaReason::RecycleHardlinkedDownloadCopy.code(),
        crate::MediaReason::RecycleConfirmationRequired.code(),
        crate::MediaReason::RecycleUnsupportedPlatform.code(),
        crate::MediaReason::RestoreMatchesBadFile.code(),
        crate::MediaReason::UnverifiedReplacement.code(),
        crate::MediaReason::ReferencesRequireReview.code(),
        crate::MediaReason::ProbeIoFailed.code(),
        crate::MediaReason::ProbeMalformed.code(),
        crate::MediaReason::ProbeEncrypted.code(),
        crate::MediaReason::ProbeContainerTruncated.code(),
        crate::MediaReason::FileNotFound.code(),
        crate::MediaReason::RegisteredMediaPathChangedBeforeInspection.code(),
        crate::MediaReason::SourceChangedDuringInspection.code(),
        crate::MediaReason::DiscEpisodeMappingLimitExceeded.code(),
        crate::MediaReason::MapEachCompleteDiscTitleOneEpisode.code(),
        crate::MediaReason::MappedDiscTitleNoLongerExists.code(),
        crate::MediaReason::MappedDiscTitleIncompleteUnsupportedAnalysis.code(),
        crate::MediaReason::EachEpisodeDistinctPlaybackTitleOccurOnlyOneMapping.code(),
        crate::MediaReason::MappedEpisodeDoesNotBelongTitle.code(),
        crate::MediaReason::MappedDiscTitleNoEstablishedRuntime.code(),
        crate::MediaReason::DiscTitleRuntimeSecondsImplausibleEpisode.code(),
        crate::MediaReason::ImageNoRecognizedDiscTitles.code(),
        crate::MediaReason::EpisodeMappingsRequireSeriesTitle.code(),
        crate::MediaReason::DiscEpisodeMappingsRequireIsoImage.code(),
        crate::MediaReason::DiscAnalysisRequiresReviewBeforeEpisodesMadeAvailable.code(),
        crate::MediaReason::SourceSelectionChangedDuringMapping.code(),
        crate::MediaReason::DiscSelectionRequiresIsoImage.code(),
        crate::MediaReason::DiscSelectionRequiresDisc.code(),
        crate::MediaReason::NumericDiscTitleIdentityInvalid.code(),
        crate::MediaReason::RequestedDiscTitleCouldNotEstablished.code(),
        crate::error_reasons::disc::DiscImportReason::RequestedTitleMissing.code(),
        crate::MediaReason::SourceSelectionChangedDuringInspection.code(),
        crate::MediaReason::SearchLanguageChooseLanguageOfferedSearchLanguagePickerUnknown.code(),
        crate::MediaReason::MostSearchLanguagesAllowed.code(),
        crate::MediaReason::NativeDiagnosticsNotCompiledIntoTarget.code(),
        crate::MediaReason::VideoNotFound.code(),
        crate::MediaReason::AnalysisInvalid.code(),
    ];
}

pub mod network {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::NetworkReason::BindHostInvalid.code(),
        crate::NetworkReason::BindEnvPinned.code(),
        crate::NetworkReason::BindSaveAndReset.code(),
        crate::NetworkReason::BindFallbackUnbindable.code(),
        crate::NetworkReason::BindStoredHostInvalid.code(),
        crate::NetworkReason::BindStoredHostUnreadable.code(),
        crate::NetworkReason::RestartNotRequired.code(),
        crate::NetworkReason::RestartUnavailable.code(),
    ];
}

pub mod scripts {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[crate::ScriptReason::ScheduleInvalid.code()];
}

pub mod download_origin {
    /// Every reason owned by this area.
    pub const ALL: &[&str] = &[crate::DownloadOriginReason::LookupFailed.code()];
}

pub mod arr_custom_formats {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::ArrCustomFormatReason::JsonTooLarge.code(),
        crate::ArrCustomFormatReason::JsonInvalid.code(),
        crate::ArrCustomFormatReason::FormatsEmpty.code(),
        crate::ArrCustomFormatReason::FormatsTooMany.code(),
    ];

    /// The largest accepted paste, in UTF-8 bytes.
    pub const MAX_BYTES_FACT: &str = "maxBytes";
    /// The most custom formats one import accepts.
    pub const MAX_FORMATS_FACT: &str = "maxFormats";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[MAX_BYTES_FACT, MAX_FORMATS_FACT];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

/// Reasons for the hard link between a series movie and the movie title of the
/// same film.
pub mod film_link {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::FilmLinkReason::NotSameFilm.code(),
        crate::FilmLinkReason::AlreadyPaired.code(),
        crate::FilmLinkReason::BothSidesHaveFiles.code(),
        crate::FilmLinkReason::AmbiguousFiles.code(),
        crate::FilmLinkReason::CrossVolume.code(),
        crate::FilmLinkReason::NotSupported.code(),
        crate::FilmLinkReason::Unverifiable.code(),
        crate::FilmLinkReason::DestinationOccupied.code(),
        crate::FilmLinkReason::PlacementFailed.code(),
        crate::FilmLinkReason::RecordFailed.code(),
        crate::FilmLinkReason::OtherSideDeclined.code(),
        crate::FilmLinkReason::FacetDisabled.code(),
        crate::FilmLinkReason::MovedAcrossVolumes.code(),
        crate::FilmLinkReason::NotShared.code(),
        crate::FilmLinkReason::DeleteChoiceRequired.code(),
        crate::FilmLinkReason::FileOnlyDeleteSharedFile.code(),
        crate::FilmLinkReason::DeleteOtherPermissionDenied.code(),
        crate::FilmLinkReason::SecondDeleteFailed.code(),
        crate::FilmLinkReason::OtherTitleBusy.code(),
        crate::FilmLinkReason::SharingUnknown.code(),
        crate::FilmLinkReason::PermissionDenied.code(),
        crate::FilmLinkReason::NotFound.code(),
        crate::FilmLinkReason::UnexpectedFailure.code(),
    ];

    /// The other title of a pair a refusal or partial result is about.
    pub const OTHER_TITLE_ID_FACT: &str = "otherTitleId";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[OTHER_TITLE_ID_FACT];
}

pub mod maintainerr_import {
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        crate::MaintainerrImportReason::JsonTooLarge.code(),
        crate::MaintainerrImportReason::GroupsJsonInvalid.code(),
        crate::MaintainerrImportReason::ConstantsJsonInvalid.code(),
        crate::MaintainerrImportReason::GroupsTooMany.code(),
        crate::MaintainerrImportReason::ProfilesJsonInvalid.code(),
    ];

    /// The largest accepted export document, in UTF-8 bytes.
    pub const MAX_BYTES_FACT: &str = "maxBytes";
    /// The most rule groups one import accepts.
    pub const MAX_GROUPS_FACT: &str = "maxGroups";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[MAX_BYTES_FACT, MAX_GROUPS_FACT];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;

    #[test]
    fn profile_slots_reasons_read_back_and_keep_their_released_codes() {
        assert_eq!(
            profile_slots::ProfileSlotsReason::ALL.len(),
            profile_slots::ALL.len()
        );
        for (reason, code) in profile_slots::ProfileSlotsReason::ALL
            .iter()
            .copied()
            .zip(profile_slots::ALL)
        {
            assert_eq!(reason.code(), *code);
            assert_eq!(profile_slots::ProfileSlotsReason::parse(code), Some(reason));
        }
        assert_eq!(
            profile_slots::ProfileSlotsReason::parse("SYNTHETIC_UNKNOWN_REASON"),
            None
        );
        let codes: Vec<&str> = profile_slots::ProfileSlotsReason::CODES.to_vec();
        assert_eq!(
            codes,
            [
                "PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY",
                "PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE",
                "PROFILE_SLOTS_BULK_TOO_MANY_TITLES",
                "PROFILE_SLOTS_KEY_MISMATCH",
                "PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE",
                "PROFILE_SLOTS_SAME_AS_MAIN_PROFILE",
                "PROFILE_SLOTS_DUPLICATE_PROFILE",
                "PROFILE_SLOTS_UNKNOWN_PROFILE",
                "PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE",
                "PROFILE_SLOTS_INVALID_KEY",
                "PROFILE_SLOTS_UNKNOWN_KEY",
                "PROFILE_SLOTS_LIBRARY_NOT_FOUND",
                "PROFILE_SLOTS_TITLE_NOT_FOUND",
                "PROFILE_SLOTS_MAIN_KEY_NOT_ADDED",
                "PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE",
            ]
        );
    }

    #[test]
    fn folder_ownership_reasons_read_back_and_keep_their_released_codes() {
        assert_eq!(
            folder_ownership::FolderOwnershipReason::ALL.len(),
            folder_ownership::ALL.len()
        );
        for (reason, code) in folder_ownership::FolderOwnershipReason::ALL
            .iter()
            .copied()
            .zip(folder_ownership::ALL)
        {
            assert_eq!(reason.code(), *code);
            assert_eq!(
                folder_ownership::FolderOwnershipReason::parse(code),
                Some(reason)
            );
        }
        assert_eq!(
            folder_ownership::FolderOwnershipReason::parse("SYNTHETIC_UNKNOWN_REASON"),
            None
        );
        let codes: Vec<&str> = folder_ownership::FolderOwnershipReason::CODES.to_vec();
        assert_eq!(
            codes,
            [
                "FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID",
                "FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER",
                "FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR",
                "FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER",
                "FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT",
                "FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY",
                "FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE",
                "FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED",
                "FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE",
                "FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE",
                "FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER",
                "FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER",
                "FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE",
                "FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER",
                "FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER",
                "FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED",
            ]
        );
    }

    #[test]
    fn library_reasons_read_back_and_keep_their_released_codes() {
        for reason in crate::LibraryReason::ALL.iter().copied() {
            assert!(library::ALL.contains(&reason.code()));
            assert_eq!(crate::LibraryReason::parse(reason.code()), Some(reason));
        }
        // Every code of the area belongs to exactly one enum, but for the one
        // a refused rename plan and a rename item both carry.
        for code in library::ALL {
            let owners = [
                crate::LibraryReason::parse(code).is_some(),
                library::HeldLibraryReason::parse(code).is_some(),
                crate::LinkedFolderReason::parse(code).is_some(),
                crate::RenameReason::parse(code).is_some(),
            ];
            let shared = *code == crate::LibraryReason::RenameAdditionalFolderMoveBlocked.code();
            assert_eq!(
                owners.into_iter().filter(|owns| *owns).count(),
                if shared { 2 } else { 1 },
                "{code}"
            );
        }
        assert_eq!(
            crate::LibraryReason::parse("SYNTHETIC_UNKNOWN_REASON"),
            None
        );
        let mut codes: Vec<&str> = crate::LibraryReason::ALL
            .iter()
            .map(|reason| reason.code())
            .collect();
        codes.sort_unstable();
        let mut released = [
            "LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED",
            "LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED",
            "LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT",
            "LIBRARY_SCAN_ALREADY_RUNNING",
            "LIBRARY_ROOT_DUPLICATED",
            "LIBRARY_ROOT_ALREADY_ASSIGNED",
            "LIBRARY_ROOT_CANNOT_USED",
            "LIBRARY_RESOURCE_NOT_FOUND",
            "LIBRARY_NAME_REQUIRED",
            "LIBRARY_ROOT_REQUIRED",
            "LIBRARY_ROOT_TITLES_BUSY",
            "LIBRARY_ROOT_ID_REQUIRED",
            "LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED",
            "LIBRARY_ROOT_REMOVAL_MISMATCH",
            "LIBRARY_ROOT_ID_DUPLICATED",
            "LIBRARY_NAME_TAKEN",
            "LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED",
            "LIBRARY_DELETION_ALREADY_RUNNING",
            "LIBRARY_SCAN_SESSION_NOT_FOUND",
            "LIBRARY_SCAN_CANCEL_UNAVAILABLE",
            "LIBRARY_ROOTS_NOT_CONFIGURED",
            "LIBRARY_PATH_NOT_DIRECTORY",
            "LIBRARY_DEFAULT_LIBRARY_NOT_FOUND",
            "LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET",
            "LIBRARY_RENAMER_DISABLED",
            "LIBRARY_RENAME_STALE_PLAN",
            "LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME",
            "LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED",
            "LIBRARY_LAYOUT_NOT_WRITTEN",
            "LIBRARY_NUMBERING_RESTORE_FAILED",
            "LIBRARY_NUMBERING_CHOICE_NOT_PENDING",
            "LIBRARY_FOLDER_NOT_TITLE_BOUNDARY",
            "LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT",
            "LIBRARY_PATH_COMPONENT_INVALID",
            "LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED",
            "LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID",
            "LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN",
            "LIBRARY_EPISODE_FOLDER_PATTERN_INVALID",
            "LIBRARY_TEMPLATE_BRACES_UNBALANCED",
            "LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED",
            "LIBRARY_TEMPLATE_REQUIRED",
            "LIBRARY_PENDING_IMPORT_PATH_INVALID",
            "LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE",
            "LIBRARY_PENDING_IMPORT_PATH_NOT_FILE",
            "LIBRARY_FOLDER_OWNERSHIP_CONFLICT",
            "LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED",
            "LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES",
            "LIBRARY_PENDING_IMPORT_ID_REQUIRED",
            "LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE",
            "LIBRARY_PENDING_IMPORT_NOT_FOUND",
            "LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING",
            "LIBRARY_TITLE_IDENTITY_REQUIRED",
            "LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY",
            "LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE",
            "LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY",
            "LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH",
            "LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER",
            "LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE",
            "LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE",
            "LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE",
            "LIBRARY_EPISODE_SELECTION_REQUIRED",
            "LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE",
            "LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES",
            "LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID",
            "LIBRARY_SYMLINK_REFUSED",
            "LIBRARY_REGULAR_FILE_REQUIRED",
            "LIBRARY_RECYCLE_BIN_PATH_UNSAFE",
            "LIBRARY_MEDIA_ROOT_REQUIRED",
            "LIBRARY_DESTINATION_OCCUPIED",
            "LIBRARY_EPISODE_ID_REQUIRED",
            "LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES",
            "LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED",
            "LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED",
            "LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED",
            "LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND",
            "LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED",
            "LIBRARY_MEDIA_FILE_NOT_FOUND",
            "LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER",
            "LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE",
            "LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER",
            "LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER",
            "LIBRARY_TITLE_NO_RECORDED_MEDIA",
            "LIBRARY_BATCH_SIZE_OUT_OF_RANGE",
            "LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY",
            "LIBRARY_TITLE_NO_OWNED_FOLDER",
            "LIBRARY_OWNED_FOLDER_UNAVAILABLE",
            "LIBRARY_SCAN_UNSUPPORTED",
            "LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES",
            "LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT",
            "LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER",
            "LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING",
            "LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED",
            "LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY",
            "LIBRARY_TITLE_REQUIRED",
            "LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED",
            "LIBRARY_RENAME_ALREADY_RUNNING",
            "LIBRARY_DELETE_TARGET_PARENT_REQUIRED",
            "LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS",
            "LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID",
            "LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE",
            "LIBRARY_PATH_INVALID",
            "LIBRARY_PATH_CANNOT_ESCAPE_ROOT",
            "LIBRARY_DELETE_TARGET_NOT_FILE",
            "LIBRARY_RENAME_PATH_OUTSIDE_ROOT",
            "LIBRARY_RENAME_FOLDERS_OVERLAP",
            "LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID",
            "LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID",
            "LIBRARY_DEFAULT_MONITOR_TYPE_INVALID",
        ];
        released.sort_unstable();
        assert_eq!(codes, released);
    }
    #[test]
    fn every_area_reason_is_distinct_and_screaming_snake() {
        let areas: &[(&str, &[&str])] = &[
            ("METADATA_GATEWAY_", metadata_gateway::ALL),
            ("SCRIPTS_", scripts::ALL),
            ("NETWORK_", network::ALL),
            ("LIBRARY_", library::ALL),
            ("EXTERNAL_IMPORT_", external_import::ALL),
            ("CATALOG_", catalog::ALL),
            ("SECURITY_", security::ALL),
            ("RULE_", rules::ALL),
            ("OAUTH_", oauth::ALL),
            ("LIFECYCLE_", lifecycle::ALL),
            ("ACQUISITION_", acquisition::ALL),
            ("STANDBY_", standby::ALL),
            ("LOCATION_", location::ALL),
            (
                "LOCATION_CONFLICT_",
                crate::location::conflicts::refusal::LocationConflictRefusal::CODES,
            ),
            ("PLUGIN_", plugins::ALL),
            ("PORTS_", ports::ALL),
            ("FOLDER_OWNERSHIP_", folder_ownership::ALL),
            ("INDEXER_CATEGORY_", indexer_category::ALL),
            ("DOWNLOAD_PATH_MAPPING_", download_client_path_mappings::ALL),
            ("MEDIA_REQUEST_", media_requests::ALL),
            ("API_KEY_", api_keys::ALL),
            ("FS_SAFETY_", fs_safety::ALL),
            ("AUTHORIZATION_", authorization::ALL),
            ("DOWNLOAD_CLIENT_CONFIG_", download_client_config::ALL),
            ("SETTINGS_", settings::ALL),
            ("REQUEST_RULE_", request_rules::ALL),
            ("QUALITY_", quality::ALL),
            ("LIST_", lists::ALL),
            ("GROUP_", crate::identity::refusal::GroupRefusal::CODES),
            ("MEDIA_SERVER_", media_servers::ALL),
            ("INTEGRATION_", integration::ALL),
            ("DISCOVERY_", discovery::ALL),
            ("LIBRARY_GRAPH_", library_graph::ALL),
            ("APPLICATION_UPGRADE_", application_upgrade::ALL),
            ("SUBTITLES_", subtitles::ALL),
            ("JOB_", jobs::ALL),
            ("IMAGE_JOB_", image_jobs::ALL),
            ("EVENTS_", events::ALL),
            ("IMPORT_", import::ALL),
            ("ARCHIVE_EXTRACTION_", archive_extraction::ALL),
            ("DOWNLOAD_FAILURE_", download_failure::ALL),
            ("BLOCKLIST_", blocklist::ALL),
            ("ADMISSION_", admission::ALL),
            ("NOTIFICATION_", notifications::ALL),
            ("SERVICES_", services::ALL),
            ("MEDIA_", media::ALL),
            ("ARR_CUSTOM_FORMAT_", arr_custom_formats::ALL),
            ("MAINTAINERR_IMPORT_", maintainerr_import::ALL),
            ("FILM_LINK_", film_link::ALL),
            ("DOWNLOAD_ORIGIN_", download_origin::ALL),
            (
                "TRANSCODE_PROFILE_",
                crate::transcode_profiles::refusal::TranscodeProfileReason::CODES,
            ),
            ("TRANSCODE_SCHEDULE_", crate::transcoding::refusal::ScheduleReason::CODES),
            (
                "TRANSCODE_DISABLED_",
                crate::transcoding::availability::refusal::AvailabilityReason::CODES,
            ),
            (
                "TRANSCODE_WORKER_",
                crate::transcoding::workers::refusal::WorkerReason::CODES,
            ),
            (
                "TRANSCODE_WORKER_SCHEDULE_",
                crate::transcoding::worker_schedule::WorkerScheduleRefusal::CODES,
            ),
            ("TRANSCODE_JOB_", crate::transcoding::jobs::refusal::JobReason::CODES),
            (
                "TRANSCODE_STORAGE_MAPPING_",
                crate::transcoding::storage_mappings::refusal::StorageMappingReason::CODES,
            ),
            (
                "TRANSCODE_MAPPED_SOURCE_",
                crate::transcoding::storage_mappings::refusal::unavailable::MappedSourceReason::CODES,
            ),
            (
                "TRANSCODE_SSH_HOST_",
                crate::transcoding::ssh_hosts::refusal::SshHostReason::CODES,
            ),
            (
                "TRANSCODE_STARTED_WORKER_",
                crate::transcoding::started_workers::refusal::StartedWorkerReason::CODES,
            ),
            (
                "TRANSCODE_SSH_WORKER_",
                crate::transcoding::ssh_workers::refusal::SshWorkerReason::CODES,
            ),
            (
                "TRANSCODE_LOCAL_FFMPEG_",
                crate::transcoding::local_ffmpeg::refusal::LocalFfmpegReason::CODES,
            ),
            (
                "TRANSCODE_MANAGED_WORKER_",
                crate::transcoding::local_ffmpeg::refusal::worker::ManagedWorkerReason::CODES,
            ),
            (
                "TRANSCODE_LOCAL_WORKER_EXIT_",
                crate::transcoding::local_worker::LocalWorkerExit::CODES,
            ),
            (
                "TRANSCODE_LOCAL_WORKER_",
                crate::transcoding::local_worker::LocalWorkerRestartRefusal::CODES,
            ),
            (
                "TRANSCODE_TEST_",
                crate::transcode_profiles::arguments_test::refusal::ArgumentsTestReason::CODES,
            ),
            // The worker link's own health codes, passed through unchanged.
            ("WORKER_", scryer_transcode_link::checkin::codes::ALL),
        ];
        let mut distinct = std::collections::BTreeSet::new();
        for (prefix, codes) in areas {
            for code in *codes {
                assert!(distinct.insert(*code), "duplicate reason {code}");
                // These resource/auth families predate the area registry.
                assert!(
                    code.starts_with(prefix)
                        || code.starts_with("TITLE_")
                        || code.starts_with("RELEASE_TOKEN_")
                        || code.starts_with("EXTERNAL_ACCOUNT_"),
                    "{code}"
                );
                assert!(
                    code.chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                    "{code}"
                );
                assert!(!code.ends_with('_') && !code.contains("__"), "{code}");
            }
        }
    }
}

/// Why a library's added quality profile, or a title's choice for one, was
/// refused.
pub mod profile_slots {
    crate::reason_codes! {
        /// A condition an added quality profile request is refused on or a title is left alone for: one variant per condition, each with its stable wire code.
        pub enum ProfileSlotsReason {
            /// The title's library does not add the quality profile a bulk change
            /// switches on or off.
            NotAddedByLibrary => "PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY",
            /// The title chose another quality profile for the key under which its
            /// library adds the quality profile a bulk change switches on or off.
            TitleChoseOtherProfile => "PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE",
            /// A bulk change names more titles than one request may change.
            BulkTooManyTitles => "PROFILE_SLOTS_BULK_TOO_MANY_TITLES",
            /// The request names another quality profile than the one the wanted
            /// item or search result it acts on belongs to.
            KeyMismatch => "PROFILE_SLOTS_KEY_MISMATCH",
            /// The facet's file name template cannot tell an added quality profile's
            /// files from the main profile's in the same folder.
            SameFolderTemplateLacksQualityProfile => "PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE",
            /// The added quality profile is the library's main quality profile.
            SameAsMainProfile => "PROFILE_SLOTS_SAME_AS_MAIN_PROFILE",
            /// The library already adds this quality profile under another key.
            DuplicateProfile => "PROFILE_SLOTS_DUPLICATE_PROFILE",
            /// No quality profile has the given id.
            UnknownProfile => "PROFILE_SLOTS_UNKNOWN_PROFILE",
            /// Files under a second root folder are not available yet.
            SecondRootUnavailable => "PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE",
            /// The key is not one an added quality profile was given.
            InvalidKey => "PROFILE_SLOTS_INVALID_KEY",
            /// The library does not add a quality profile under this key.
            UnknownKey => "PROFILE_SLOTS_UNKNOWN_KEY",
            /// The library was not found.
            LibraryNotFound => "PROFILE_SLOTS_LIBRARY_NOT_FOUND",
            /// The title was not found.
            TitleNotFound => "PROFILE_SLOTS_TITLE_NOT_FOUND",
            /// The main quality profile's key was given where only an added
            /// quality profile's key is stored.
            MainKeyNotAdded => "PROFILE_SLOTS_MAIN_KEY_NOT_ADDED",
            /// An upgrade's replacement file is kept for another quality profile
            /// than the file it would replace.
            ReplacementOtherProfile => "PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE",
        }
    }

    /// Every reason owned by added quality profiles.
    pub const ALL: &[&str] = &[
        crate::error_reasons::profile_slots::ProfileSlotsReason::NotAddedByLibrary.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::TitleChoseOtherProfile.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::BulkTooManyTitles.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::KeyMismatch.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::SameFolderTemplateLacksQualityProfile.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::SameAsMainProfile.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::DuplicateProfile.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownProfile.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::SecondRootUnavailable.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::InvalidKey.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::LibraryNotFound.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::TitleNotFound.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::MainKeyNotAdded.code(),
        crate::error_reasons::profile_slots::ProfileSlotsReason::ReplacementOtherProfile.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("PROFILE_SLOTS_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

/// Why an image processing run (artwork encoding, the title image cache
/// refresh, the poster overlay pass) ended the way it did.
pub mod image_jobs {
    /// Every reason owned by image processing runs.
    pub const ALL: &[&str] = &[
        crate::ImageJobReason::OutsideWindow.code(),
        crate::ImageJobReason::ImagesFailed.code(),
        crate::ImageJobReason::CollectionSyncFailed.code(),
    ];

    #[cfg(all(test, unit_test_group = "7"))]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("IMAGE_JOB_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}
