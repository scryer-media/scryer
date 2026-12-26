//! Reasons of analysing media files, importing and replacing them, and
//! reporting and recycling bad ones.

crate::reason_codes! {
    /// Why a media file, disc title or image was refused, held or reported.
    pub enum MediaReason {
        /// The file's content matches one of the title's bad-file blocklist entries.
        ImportMatchesBadFile => "MEDIA_IMPORT_MATCHES_BAD_FILE",
        /// The title's bad-file entries could not be read, so the import waits for review.
        BadFileLookupFailed => "MEDIA_BAD_FILE_LOOKUP_FAILED",
        /// An upgrade would replace a file marked bad, so it waits for review.
        UpgradeReplacesBadFile => "MEDIA_UPGRADE_REPLACES_BAD_FILE",
        /// The report is not, or is no longer, an authorized delete.
        RemediationNotAvailable => "MEDIA_REMEDIATION_NOT_AVAILABLE",
        /// A confirmed delete stopped before it finished.
        RecycleFailed => "MEDIA_RECYCLE_FAILED",
        /// A report's details are longer than the limit.
        DetailsTooLong => "MEDIA_DETAILS_TOO_LONG",
        /// A report with the reason `other` needs details.
        ReasonRequiresDetails => "MEDIA_REASON_REQUIRES_DETAILS",
        /// A report reason is not one of the known reasons.
        ReasonUnknown => "MEDIA_REASON_UNKNOWN",
        /// The reported file has other hard links, so deleting it would not free it.
        RecycleHardlinkedFile => "MEDIA_RECYCLE_HARDLINKED_FILE",
        /// The reported file's only other name is its copy in the download folder;
        /// the delete takes both names only when the operator chooses that.
        RecycleHardlinkedDownloadCopy => "MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY",
        /// A title manager's delete of a file they mark bad needs its confirmed
        /// recycle preview.
        RecycleConfirmationRequired => "MEDIA_RECYCLE_CONFIRMATION_REQUIRED",
        /// Deleting a reported file is not supported on this platform.
        RecycleUnsupportedPlatform => "MEDIA_RECYCLE_UNSUPPORTED_PLATFORM",
        /// The recycled item is a file marked bad; confirm to restore it and clear the mark.
        RestoreMatchesBadFile => "MEDIA_RESTORE_MATCHES_BAD_FILE",
        /// Unavailable media analysis cannot authorize replacement of an existing file.
        UnverifiedReplacement => "MEDIA_UNVERIFIED_REPLACEMENT",
        /// References or companion files cannot safely survive relocation.
        ReferencesRequireReview => "MEDIA_REFERENCES_REQUIRE_REVIEW",
        /// The source could not be read during media analysis.
        ProbeIoFailed => "MEDIA_PROBE_IO_FAILED",
        /// The source has malformed media structure.
        ProbeMalformed => "MEDIA_PROBE_MALFORMED",
        /// Encrypted media requires manual review.
        ProbeEncrypted => "MEDIA_PROBE_ENCRYPTED",
        /// The file is shorter than its container declares, so part of it is
        /// missing; it is held for review instead of imported.
        ProbeContainerTruncated => "MEDIA_PROBE_CONTAINER_TRUNCATED",
        /// Media file was not found.
        FileNotFound => "MEDIA_FILE_NOT_FOUND",
        /// Registered media path changed before inspection.
        RegisteredMediaPathChangedBeforeInspection => "MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION",
        /// Media source changed during inspection.
        SourceChangedDuringInspection => "MEDIA_SOURCE_CHANGED_DURING_INSPECTION",
        /// Disc episode mapping limit exceeded.
        DiscEpisodeMappingLimitExceeded => "MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED",
        /// Map each complete disc title to one episode; combined episodes require separate authored playback titles.
        MapEachCompleteDiscTitleOneEpisode => "MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE",
        /// A mapped disc title no longer exists; review the mapping.
        MappedDiscTitleNoLongerExists => "MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS",
        /// A mapped disc title has incomplete or unsupported analysis.
        MappedDiscTitleIncompleteUnsupportedAnalysis => "MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS",
        /// Each episode and distinct playback title can occur in only one mapping.
        EachEpisodeDistinctPlaybackTitleOccurOnlyOneMapping => "MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING",
        /// Mapped episode does not belong to this title.
        MappedEpisodeDoesNotBelongTitle => "MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE",
        /// A mapped disc title has no established runtime.
        MappedDiscTitleNoEstablishedRuntime => "MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME",
        /// A disc title's runtime is implausible for the episode it is mapped to.
        DiscTitleRuntimeSecondsImplausibleEpisode => "MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE",
        /// Image has no recognized disc titles.
        ImageNoRecognizedDiscTitles => "MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES",
        /// Episode mappings require a series title.
        EpisodeMappingsRequireSeriesTitle => "MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE",
        /// Disc episode mappings require an ISO image.
        DiscEpisodeMappingsRequireIsoImage => "MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE",
        /// Disc analysis requires review before episodes can be made available.
        DiscAnalysisRequiresReviewBeforeEpisodesMadeAvailable => "MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE",
        /// Media source or selection changed during mapping; refresh and retry.
        SourceSelectionChangedDuringMapping => "MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING",
        /// Disc selection requires an ISO image.
        DiscSelectionRequiresIsoImage => "MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE",
        /// A disc title was chosen for a source that is not a disc: neither an
        /// ISO image nor a clip of a Blu-ray folder.
        DiscSelectionRequiresDisc => "MEDIA_DISC_SELECTION_REQUIRES_DISC",
        /// Invalid numeric disc title identity.
        NumericDiscTitleIdentityInvalid => "MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID",
        /// The requested disc title could not be established; review its inspection status.
        RequestedDiscTitleCouldNotEstablished => "MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED",
        /// Media source or selection changed during inspection; refresh and retry.
        SourceSelectionChangedDuringInspection => "MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION",
        /// A search language is unknown; choose a language offered by the search language picker.
        SearchLanguageChooseLanguageOfferedSearchLanguagePickerUnknown => "MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN",
        /// At most 16 search languages are allowed.
        MostSearchLanguagesAllowed => "MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED",
        /// Native diagnostics are not compiled into this target.
        NativeDiagnosticsNotCompiledIntoTarget => "MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET",
        /// No video stream was found in the selected media.
        VideoNotFound => "MEDIA_VIDEO_NOT_FOUND",
        /// The media analysis result is invalid.
        AnalysisInvalid => "MEDIA_ANALYSIS_INVALID",
        /// An image host answered that the address no longer serves an image
        /// (HTTP 403, 404 or 410).
        ImageSourceGone => "MEDIA_IMAGE_SOURCE_GONE",
    }
}
