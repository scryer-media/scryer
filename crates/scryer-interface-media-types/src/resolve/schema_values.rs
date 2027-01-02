use crate::types::schema_values::*;
use scryer_domain::{
    AppPermission, CollectionType, DomainEventActorKind, DomainEventType, DownloadQueueState,
    EpisodeType, ExecutionMode, ImportDecision, ImportErrorCode, ImportMode, ImportSkipReason,
    ImportSourceFault, ImportStatus, ImportTransferPhase, ImportType, LibraryPermission,
    MediaFacet, MediaRequestStatus, TitleMatchType, TrackedDownloadState, TrackedDownloadStatus,
};

impl SubsystemValue {
    pub fn into_domain(self) -> scryer_application::Subsystem {
        use scryer_application::Subsystem;
        match self {
            Self::Subtitles => Subsystem::Subtitles,
            Self::PosterOverlays => Subsystem::PosterOverlays,
            Self::Transcoding => Subsystem::Transcoding,
            Self::PostProcessing => Subsystem::PostProcessing,
            Self::Lists => Subsystem::Lists,
            Self::Proxies => Subsystem::Proxies,
        }
    }

    pub fn from_domain(value: scryer_application::Subsystem) -> Self {
        use scryer_application::Subsystem;
        match value {
            Subsystem::Subtitles => Self::Subtitles,
            Subsystem::PosterOverlays => Self::PosterOverlays,
            Subsystem::Transcoding => Self::Transcoding,
            Subsystem::PostProcessing => Self::PostProcessing,
            Subsystem::Lists => Self::Lists,
            Subsystem::Proxies => Self::Proxies,
        }
    }
}

impl UserAccountKindValue {
    pub fn from_domain(kind: scryer_domain::UserAccountKind) -> Self {
        match kind {
            scryer_domain::UserAccountKind::Local => Self::Local,
            scryer_domain::UserAccountKind::ExternalAutoProvisioned => {
                Self::ExternalAutoProvisioned
            }
        }
    }
}

impl AppPermissionValue {
    pub fn into_domain(self) -> AppPermission {
        match self {
            Self::ManageUsers => AppPermission::ManageUsers,
            Self::ManagePermissions => AppPermission::ManagePermissions,
            Self::ManageSystemSettings => AppPermission::ManageSystemSettings,
            Self::ManageCatalogSettings => AppPermission::ManageCatalogSettings,
            Self::ManageLists => AppPermission::ManageLists,
        }
    }

    pub fn from_domain(permission: AppPermission) -> Self {
        match permission {
            AppPermission::ManageUsers => Self::ManageUsers,
            AppPermission::ManagePermissions => Self::ManagePermissions,
            AppPermission::ManageSystemSettings => Self::ManageSystemSettings,
            AppPermission::ManageCatalogSettings => Self::ManageCatalogSettings,
            AppPermission::ManageLists => Self::ManageLists,
        }
    }
}

impl LibraryPermissionValue {
    pub fn into_domain(self) -> LibraryPermission {
        match self {
            Self::View => LibraryPermission::View,
            Self::ManageTitles => LibraryPermission::ManageTitles,
            Self::ResolveImports => LibraryPermission::ResolveImports,
            Self::ManageLibrary => LibraryPermission::ManageLibrary,
            Self::Request => LibraryPermission::Request,
            Self::AutoApproveRequests => LibraryPermission::AutoApproveRequests,
            Self::ManageSubtitles => LibraryPermission::ManageSubtitles,
        }
    }

    pub fn from_domain(permission: LibraryPermission) -> Self {
        match permission {
            LibraryPermission::View => Self::View,
            LibraryPermission::ManageTitles => Self::ManageTitles,
            LibraryPermission::ResolveImports => Self::ResolveImports,
            LibraryPermission::ManageLibrary => Self::ManageLibrary,
            LibraryPermission::Request => Self::Request,
            LibraryPermission::AutoApproveRequests => Self::AutoApproveRequests,
            LibraryPermission::ManageSubtitles => Self::ManageSubtitles,
        }
    }
}

impl MediaFacetValue {
    pub fn as_scope_id(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "series",
            Self::Anime => "anime",
        }
    }

    pub fn into_domain(self) -> MediaFacet {
        match self {
            Self::Movie => MediaFacet::Movie,
            Self::Series => MediaFacet::Series,
            Self::Anime => MediaFacet::Anime,
        }
    }

    pub fn from_domain(value: MediaFacet) -> Self {
        match value {
            MediaFacet::Movie => Self::Movie,
            MediaFacet::Series => Self::Series,
            MediaFacet::Anime => Self::Anime,
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "movie" => Some(Self::Movie),
            "series" => Some(Self::Series),
            "anime" => Some(Self::Anime),
            _ => None,
        }
    }
}

impl MediaRequestOrderValue {
    pub fn into_application(self) -> scryer_application::MediaRequestOrder {
        match self {
            Self::RecentlyUpdated => scryer_application::MediaRequestOrder::RecentlyUpdated,
            Self::OldestCreated => scryer_application::MediaRequestOrder::OldestCreated,
        }
    }
}

impl MediaRequestStatusValue {
    pub fn from_domain(value: MediaRequestStatus) -> Self {
        match value {
            MediaRequestStatus::Pending => Self::Pending,
            MediaRequestStatus::Approved => Self::Approved,
            MediaRequestStatus::Rejected => Self::Rejected,
            MediaRequestStatus::Canceled => Self::Canceled,
        }
    }

    pub fn into_domain(self) -> MediaRequestStatus {
        match self {
            Self::Pending => MediaRequestStatus::Pending,
            Self::Approved => MediaRequestStatus::Approved,
            Self::Rejected => MediaRequestStatus::Rejected,
            Self::Canceled => MediaRequestStatus::Canceled,
        }
    }
}

impl ContentScopeValue {
    pub fn as_scope_id(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "series",
            Self::Anime => "anime",
        }
    }

    pub fn into_media_facet(self) -> MediaFacet {
        match self {
            Self::Movie => MediaFacet::Movie,
            Self::Series => MediaFacet::Series,
            Self::Anime => MediaFacet::Anime,
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "movie" => Some(Self::Movie),
            "series" => Some(Self::Series),
            "anime" => Some(Self::Anime),
            _ => None,
        }
    }
}

impl AnimeMediaTypeValue {
    pub fn from_domain(value: scryer_domain::AnimeMediaType) -> Self {
        use scryer_domain::AnimeMediaType;
        match value {
            AnimeMediaType::Tv => Self::Tv,
            AnimeMediaType::TvSpecial => Self::TvSpecial,
            AnimeMediaType::Movie => Self::Movie,
            AnimeMediaType::Ova => Self::Ova,
            AnimeMediaType::Ona => Self::Ona,
            AnimeMediaType::Special => Self::Special,
            AnimeMediaType::Music => Self::Music,
            AnimeMediaType::Cm => Self::Cm,
            AnimeMediaType::Pv => Self::Pv,
            AnimeMediaType::Unknown => Self::Unknown,
        }
    }
}

impl AnimeStatusValue {
    pub fn from_domain(value: scryer_domain::AnimeStatus) -> Self {
        use scryer_domain::AnimeStatus;
        match value {
            AnimeStatus::FinishedAiring => Self::FinishedAiring,
            AnimeStatus::CurrentlyAiring => Self::CurrentlyAiring,
            AnimeStatus::NotYetAired => Self::NotYetAired,
            AnimeStatus::Unknown => Self::Unknown,
        }
    }
}

impl MonitorTypeValue {
    pub fn as_tag_value(self) -> &'static str {
        match self {
            Self::Monitored => "monitored",
            Self::Unmonitored => "unmonitored",
            Self::FutureEpisodes => "futureepisodes",
            Self::MissingAndFutureEpisodes => "missingandfutureepisodes",
            Self::AllEpisodes => "allepisodes",
            Self::Advanced => "advanced",
            Self::Pilot => "pilot",
            Self::AllSeasonPilots => "allseasonpilots",
            Self::FirstSeason => "firstseason",
            Self::NoneSelected => "none",
        }
    }

    pub fn from_tag_value(value: &str) -> Option<Self> {
        match value.trim() {
            "monitored" => Some(Self::Monitored),
            "unmonitored" => Some(Self::Unmonitored),
            "futureepisodes" | "futureEpisodes" => Some(Self::FutureEpisodes),
            "missingandfutureepisodes" | "missingAndFutureEpisodes" => {
                Some(Self::MissingAndFutureEpisodes)
            }
            "allepisodes" | "allEpisodes" => Some(Self::AllEpisodes),
            "advanced" => Some(Self::Advanced),
            "pilot" => Some(Self::Pilot),
            "allseasonpilots" | "allSeasonPilots" => Some(Self::AllSeasonPilots),
            "firstseason" | "firstSeason" => Some(Self::FirstSeason),
            "none" => Some(Self::NoneSelected),
            _ => None,
        }
    }

    /// The API value of a stored type; `None` for the types only an old
    /// tag bag produces, which no API value names.
    pub fn from_domain(value: scryer_domain::MonitorType) -> Option<Self> {
        use scryer_domain::MonitorType;
        Some(match value {
            MonitorType::Monitored => Self::Monitored,
            MonitorType::Unmonitored => Self::Unmonitored,
            MonitorType::FutureEpisodes => Self::FutureEpisodes,
            MonitorType::MissingAndFutureEpisodes => Self::MissingAndFutureEpisodes,
            MonitorType::AllEpisodes => Self::AllEpisodes,
            MonitorType::Advanced => Self::Advanced,
            MonitorType::Pilot => Self::Pilot,
            MonitorType::AllSeasonPilots => Self::AllSeasonPilots,
            MonitorType::FirstSeason => Self::FirstSeason,
            MonitorType::None => Self::NoneSelected,
            MonitorType::AllEpisodesWithoutMovies
            | MonitorType::MissingAndFutureEpisodesWithoutMovies
            | MonitorType::AdvancedWithoutMovies => return None,
        })
    }

    pub fn into_domain(self) -> scryer_domain::MonitorType {
        use scryer_domain::MonitorType;
        match self {
            Self::Monitored => MonitorType::Monitored,
            Self::Unmonitored => MonitorType::Unmonitored,
            Self::FutureEpisodes => MonitorType::FutureEpisodes,
            Self::MissingAndFutureEpisodes => MonitorType::MissingAndFutureEpisodes,
            Self::AllEpisodes => MonitorType::AllEpisodes,
            Self::Advanced => MonitorType::Advanced,
            Self::Pilot => MonitorType::Pilot,
            Self::AllSeasonPilots => MonitorType::AllSeasonPilots,
            Self::FirstSeason => MonitorType::FirstSeason,
            Self::NoneSelected => MonitorType::None,
        }
    }
}

impl DownloadQueueStateValue {
    pub fn from_domain(value: DownloadQueueState) -> Self {
        match value {
            DownloadQueueState::Queued => Self::Queued,
            DownloadQueueState::Downloading => Self::Downloading,
            DownloadQueueState::Verifying => Self::Verifying,
            DownloadQueueState::Repairing => Self::Repairing,
            DownloadQueueState::Extracting => Self::Extracting,
            DownloadQueueState::Paused => Self::Paused,
            DownloadQueueState::Completed => Self::Completed,
            DownloadQueueState::ImportPending => Self::ImportPending,
            DownloadQueueState::Warning => Self::Warning,
            DownloadQueueState::Failed => Self::Failed,
        }
    }
}

impl MediaFileRoleValue {
    pub fn into_application(self) -> scryer_application::MediaFileRole {
        match self {
            Self::Primary => scryer_application::MediaFileRole::Primary,
            Self::Additional => scryer_application::MediaFileRole::Additional,
        }
    }

    pub fn from_application(role: scryer_application::MediaFileRole) -> Self {
        match role {
            scryer_application::MediaFileRole::Primary => Self::Primary,
            scryer_application::MediaFileRole::Additional => Self::Additional,
        }
    }
}

impl LibraryMediaFileSortValue {
    pub fn into_application(self) -> scryer_application::LibraryMediaFileSortKey {
        use scryer_application::LibraryMediaFileSortKey;
        match self {
            Self::Title => LibraryMediaFileSortKey::Title,
            Self::Size => LibraryMediaFileSortKey::Size,
            Self::Quality => LibraryMediaFileSortKey::Quality,
            Self::ReleaseGroup => LibraryMediaFileSortKey::ReleaseGroup,
            Self::Added => LibraryMediaFileSortKey::Added,
        }
    }
}

impl MediaFileDeletionExclusionValue {
    pub fn from_application(reason: scryer_application::MediaFileDeletionExclusion) -> Self {
        use scryer_application::MediaFileDeletionExclusion;
        match reason {
            MediaFileDeletionExclusion::NotFound => Self::MediaFileDeleteNotFound,
            MediaFileDeletionExclusion::PermissionDenied => Self::MediaFileDeletePermissionDenied,
            MediaFileDeletionExclusion::SharedWithAnotherTitle => {
                Self::MediaFileDeleteSharedWithAnotherTitle
            }
            MediaFileDeletionExclusion::TitleFolderUnknown => {
                Self::MediaFileDeleteTitleFolderUnknown
            }
            MediaFileDeletionExclusion::OutsideTitleFolder => {
                Self::MediaFileDeleteOutsideTitleFolder
            }
            MediaFileDeletionExclusion::OutsideLibraryRoots => {
                Self::MediaFileDeleteOutsideLibraryRoots
            }
            MediaFileDeletionExclusion::LibraryRootUnavailable => {
                Self::MediaFileDeleteLibraryRootUnavailable
            }
            MediaFileDeletionExclusion::RecycleBinDisabled => {
                Self::MediaFileDeleteRecycleBinDisabled
            }
            MediaFileDeletionExclusion::PreviewFailed => Self::MediaFileDeletePreviewFailed,
        }
    }
}

impl DomainEventTypeValue {
    pub fn from_domain(value: DomainEventType) -> Self {
        match value {
            DomainEventType::ImportSpaceBlocked => Self::ImportSpaceBlocked,
            DomainEventType::ImportSpaceRestored => Self::ImportSpaceRestored,
            DomainEventType::MediaRequestSubmitted => Self::MediaRequestSubmitted,
            DomainEventType::MediaRequestUpdated => Self::MediaRequestUpdated,
            DomainEventType::MediaRequestReopened => Self::MediaRequestReopened,
            DomainEventType::MediaRequestApproved => Self::MediaRequestApproved,
            DomainEventType::MediaRequestRejected => Self::MediaRequestRejected,
            DomainEventType::MediaRequestCanceled => Self::MediaRequestCanceled,
            DomainEventType::MediaIssueSubmitted => Self::MediaIssueSubmitted,
            DomainEventType::MediaIssueApproved => Self::MediaIssueApproved,
            DomainEventType::MediaIssueRejected => Self::MediaIssueRejected,
            DomainEventType::MediaIssueRecycleExecution => Self::MediaIssueRecycleExecution,
            DomainEventType::MediaIssueUnmarked => Self::MediaIssueUnmarked,
            DomainEventType::TitleAdded => Self::TitleAdded,
            DomainEventType::TitleUpdated => Self::TitleUpdated,
            DomainEventType::TitleRematched => Self::TitleRematched,
            DomainEventType::TitleMoved => Self::TitleMoved,
            DomainEventType::TitleDeleted => Self::TitleDeleted,
            DomainEventType::ConfigurationChanged => Self::ConfigurationChanged,
            DomainEventType::DiscoverySearchCompleted => Self::DiscoverySearchCompleted,
            DomainEventType::MetadataHydrationUpdated => Self::MetadataHydrationUpdated,
            DomainEventType::ReleaseGrabbed => Self::ReleaseGrabbed,
            DomainEventType::DownloadFailed => Self::DownloadFailed,
            DomainEventType::DownloadIgnored => Self::DownloadIgnored,
            DomainEventType::DownloadMissing => Self::DownloadMissing,
            DomainEventType::ReleaseBlocklisted => Self::ReleaseBlocklisted,
            DomainEventType::ImportCompleted => Self::ImportCompleted,
            DomainEventType::ImportRejected => Self::ImportRejected,
            DomainEventType::MediaFileImported => Self::MediaFileImported,
            DomainEventType::MediaFileAnalyzed => Self::MediaFileAnalyzed,
            DomainEventType::MediaFileRenamed => Self::MediaFileRenamed,
            DomainEventType::MediaFileReassigned => Self::MediaFileReassigned,
            DomainEventType::MediaFileReleaseRecorded => Self::MediaFileReleaseRecorded,
            DomainEventType::FilmFileLinked => Self::FilmFileLinked,
            DomainEventType::FilmFileLinkBroken => Self::FilmFileLinkBroken,
            DomainEventType::FilmFileLinkCleared => Self::FilmFileLinkCleared,
            DomainEventType::MediaFileDeleted => Self::MediaFileDeleted,
            DomainEventType::MediaFileRestored => Self::MediaFileRestored,
            DomainEventType::MediaFileUpgraded => Self::MediaFileUpgraded,
            DomainEventType::AcquisitionSearchCompleted => Self::AcquisitionSearchCompleted,
            DomainEventType::AcquisitionCandidateRejected => Self::AcquisitionCandidateRejected,
            DomainEventType::ImportRequested => Self::ImportRequested,
            DomainEventType::ImportRecoveryCompleted => Self::ImportRecoveryCompleted,
            DomainEventType::DownloadQueueItemCommandIssued => Self::DownloadQueueItemCommandIssued,
            DomainEventType::PostProcessingCompleted => Self::PostProcessingCompleted,
            DomainEventType::SubtitleDownloaded => Self::SubtitleDownloaded,
            DomainEventType::SubtitleSearchFailed => Self::SubtitleSearchFailed,
            DomainEventType::SubtitleDeleted => Self::SubtitleDeleted,
            DomainEventType::SubtitleBlocklisted => Self::SubtitleBlocklisted,
            DomainEventType::LibraryScanStarted => Self::LibraryScanStarted,
            DomainEventType::LibraryScanTitleDiscovered => Self::LibraryScanTitleDiscovered,
            DomainEventType::LibraryScanDeltaRecorded => Self::LibraryScanDeltaRecorded,
            DomainEventType::LibraryScanProgressed => Self::LibraryScanProgressed,
            DomainEventType::LibraryScanCompleted => Self::LibraryScanCompleted,
            DomainEventType::LibraryScanCanceled => Self::LibraryScanCanceled,
            DomainEventType::LibraryScanFailed => Self::LibraryScanFailed,
            DomainEventType::JobRunStarted => Self::JobRunStarted,
            DomainEventType::JobRunCompleted => Self::JobRunCompleted,
            DomainEventType::JobRunFailed => Self::JobRunFailed,
            DomainEventType::JobNextRunUpdated => Self::JobNextRunUpdated,
            DomainEventType::DownloadQueueItemUpserted => Self::DownloadQueueItemUpserted,
            DomainEventType::DownloadQueueItemRemoved => Self::DownloadQueueItemRemoved,
            DomainEventType::SeedingStarted => Self::SeedingStarted,
            DomainEventType::SeedingCompleted => Self::SeedingCompleted,
            DomainEventType::ListTitleAdded => Self::ListTitleAdded,
            DomainEventType::ListRequestSubmitted => Self::ListRequestSubmitted,
            DomainEventType::ListTitleLeft => Self::ListTitleLeft,
            DomainEventType::ListSyncFailed => Self::ListSyncFailed,
            DomainEventType::ListUnfollowed => Self::ListUnfollowed,
            DomainEventType::ListSyncFinished => Self::ListSyncFinished,
            DomainEventType::ListSubscriptionChanged => Self::ListSubscriptionChanged,
            DomainEventType::LifecycleRuleNotified => Self::LifecycleRuleNotified,
            DomainEventType::LifecycleDeletionDatesChanged => Self::LifecycleDeletionDatesChanged,
            DomainEventType::TitleArtworkChanged => Self::TitleArtworkChanged,
        }
    }

    pub fn into_domain(self) -> DomainEventType {
        match self {
            Self::ImportSpaceBlocked => DomainEventType::ImportSpaceBlocked,
            Self::ImportSpaceRestored => DomainEventType::ImportSpaceRestored,
            Self::MediaRequestSubmitted => DomainEventType::MediaRequestSubmitted,
            Self::MediaRequestUpdated => DomainEventType::MediaRequestUpdated,
            Self::MediaRequestReopened => DomainEventType::MediaRequestReopened,
            Self::MediaRequestApproved => DomainEventType::MediaRequestApproved,
            Self::MediaRequestRejected => DomainEventType::MediaRequestRejected,
            Self::MediaRequestCanceled => DomainEventType::MediaRequestCanceled,
            Self::MediaIssueSubmitted => DomainEventType::MediaIssueSubmitted,
            Self::MediaIssueApproved => DomainEventType::MediaIssueApproved,
            Self::MediaIssueRejected => DomainEventType::MediaIssueRejected,
            Self::MediaIssueRecycleExecution => DomainEventType::MediaIssueRecycleExecution,
            Self::MediaIssueUnmarked => DomainEventType::MediaIssueUnmarked,
            Self::TitleAdded => DomainEventType::TitleAdded,
            Self::TitleUpdated => DomainEventType::TitleUpdated,
            Self::TitleRematched => DomainEventType::TitleRematched,
            Self::TitleMoved => DomainEventType::TitleMoved,
            Self::TitleDeleted => DomainEventType::TitleDeleted,
            Self::ConfigurationChanged => DomainEventType::ConfigurationChanged,
            Self::DiscoverySearchCompleted => DomainEventType::DiscoverySearchCompleted,
            Self::MetadataHydrationUpdated => DomainEventType::MetadataHydrationUpdated,
            Self::ReleaseGrabbed => DomainEventType::ReleaseGrabbed,
            Self::DownloadFailed => DomainEventType::DownloadFailed,
            Self::DownloadIgnored => DomainEventType::DownloadIgnored,
            Self::DownloadMissing => DomainEventType::DownloadMissing,
            Self::ReleaseBlocklisted => DomainEventType::ReleaseBlocklisted,
            Self::ImportCompleted => DomainEventType::ImportCompleted,
            Self::ImportRejected => DomainEventType::ImportRejected,
            Self::MediaFileImported => DomainEventType::MediaFileImported,
            Self::MediaFileAnalyzed => DomainEventType::MediaFileAnalyzed,
            Self::MediaFileRenamed => DomainEventType::MediaFileRenamed,
            Self::MediaFileReassigned => DomainEventType::MediaFileReassigned,
            Self::MediaFileReleaseRecorded => DomainEventType::MediaFileReleaseRecorded,
            Self::FilmFileLinked => DomainEventType::FilmFileLinked,
            Self::FilmFileLinkBroken => DomainEventType::FilmFileLinkBroken,
            Self::FilmFileLinkCleared => DomainEventType::FilmFileLinkCleared,
            Self::MediaFileDeleted => DomainEventType::MediaFileDeleted,
            Self::MediaFileRestored => DomainEventType::MediaFileRestored,
            Self::MediaFileUpgraded => DomainEventType::MediaFileUpgraded,
            Self::AcquisitionSearchCompleted => DomainEventType::AcquisitionSearchCompleted,
            Self::AcquisitionCandidateRejected => DomainEventType::AcquisitionCandidateRejected,
            Self::ImportRequested => DomainEventType::ImportRequested,
            Self::ImportRecoveryCompleted => DomainEventType::ImportRecoveryCompleted,
            Self::DownloadQueueItemCommandIssued => DomainEventType::DownloadQueueItemCommandIssued,
            Self::PostProcessingCompleted => DomainEventType::PostProcessingCompleted,
            Self::SubtitleDownloaded => DomainEventType::SubtitleDownloaded,
            Self::SubtitleSearchFailed => DomainEventType::SubtitleSearchFailed,
            Self::SubtitleDeleted => DomainEventType::SubtitleDeleted,
            Self::SubtitleBlocklisted => DomainEventType::SubtitleBlocklisted,
            Self::LibraryScanStarted => DomainEventType::LibraryScanStarted,
            Self::LibraryScanTitleDiscovered => DomainEventType::LibraryScanTitleDiscovered,
            Self::LibraryScanDeltaRecorded => DomainEventType::LibraryScanDeltaRecorded,
            Self::LibraryScanProgressed => DomainEventType::LibraryScanProgressed,
            Self::LibraryScanCompleted => DomainEventType::LibraryScanCompleted,
            Self::LibraryScanCanceled => DomainEventType::LibraryScanCanceled,
            Self::LibraryScanFailed => DomainEventType::LibraryScanFailed,
            Self::JobRunStarted => DomainEventType::JobRunStarted,
            Self::JobRunCompleted => DomainEventType::JobRunCompleted,
            Self::JobRunFailed => DomainEventType::JobRunFailed,
            Self::JobNextRunUpdated => DomainEventType::JobNextRunUpdated,
            Self::DownloadQueueItemUpserted => DomainEventType::DownloadQueueItemUpserted,
            Self::DownloadQueueItemRemoved => DomainEventType::DownloadQueueItemRemoved,
            Self::SeedingStarted => DomainEventType::SeedingStarted,
            Self::SeedingCompleted => DomainEventType::SeedingCompleted,
            Self::ListTitleAdded => DomainEventType::ListTitleAdded,
            Self::ListRequestSubmitted => DomainEventType::ListRequestSubmitted,
            Self::ListTitleLeft => DomainEventType::ListTitleLeft,
            Self::ListSyncFailed => DomainEventType::ListSyncFailed,
            Self::ListUnfollowed => DomainEventType::ListUnfollowed,
            Self::ListSyncFinished => DomainEventType::ListSyncFinished,
            Self::ListSubscriptionChanged => DomainEventType::ListSubscriptionChanged,
            Self::LifecycleRuleNotified => DomainEventType::LifecycleRuleNotified,
            Self::LifecycleDeletionDatesChanged => DomainEventType::LifecycleDeletionDatesChanged,
            Self::TitleArtworkChanged => DomainEventType::TitleArtworkChanged,
        }
    }
}

impl TrackedDownloadStateValue {
    pub fn from_domain(value: TrackedDownloadState) -> Self {
        match value {
            TrackedDownloadState::Downloading => Self::Downloading,
            TrackedDownloadState::Missing => Self::Missing,
            TrackedDownloadState::ImportPending => Self::ImportPending,
            TrackedDownloadState::Importing => Self::Importing,
            TrackedDownloadState::Imported => Self::Imported,
            TrackedDownloadState::ImportedSeeding => Self::ImportedSeeding,
            TrackedDownloadState::ImportBlocked => Self::ImportBlocked,
            TrackedDownloadState::FailedPending => Self::FailedPending,
            TrackedDownloadState::Failed => Self::Failed,
            TrackedDownloadState::ImportDismissed => Self::ImportDismissed,
            TrackedDownloadState::Ignored => Self::Ignored,
        }
    }
}

impl TrackedDownloadStatusValue {
    pub fn from_domain(value: TrackedDownloadStatus) -> Self {
        match value {
            TrackedDownloadStatus::Ok => Self::Ok,
            TrackedDownloadStatus::Warning => Self::Warning,
            TrackedDownloadStatus::Error => Self::Error,
        }
    }
}

impl TitleMatchTypeValue {
    pub fn from_domain(value: TitleMatchType) -> Self {
        match value {
            TitleMatchType::Submission => Self::Submission,
            TitleMatchType::ClientParameter => Self::ClientParameter,
            TitleMatchType::TitleParse => Self::TitleParse,
            TitleMatchType::IdOnly => Self::IdOnly,
            TitleMatchType::Unmatched => Self::Unmatched,
        }
    }
}

impl ImportStatusValue {
    pub fn from_domain(value: ImportStatus) -> Self {
        match value {
            ImportStatus::Pending => Self::Pending,
            ImportStatus::Running => Self::Running,
            ImportStatus::Processing => Self::Processing,
            ImportStatus::Completed => Self::Completed,
            ImportStatus::Failed => Self::Failed,
            ImportStatus::Skipped => Self::Skipped,
        }
    }
}

impl ImportTypeValue {
    pub fn from_domain(value: ImportType) -> Self {
        match value {
            ImportType::MovieDownload => Self::MovieDownload,
            ImportType::SeriesDownload => Self::SeriesDownload,
            ImportType::ManualImport => Self::ManualImport,
            ImportType::RenamePreview => Self::RenamePreview,
            ImportType::RenameApplyTitle => Self::RenameApplyTitle,
            ImportType::RenameApplyFacet => Self::RenameApplyFacet,
            ImportType::RenameApplyResult => Self::RenameApplyResult,
            ImportType::RenameIoFailed => Self::RenameIoFailed,
            ImportType::RenameMove => Self::RenameMove,
            ImportType::RenameStalePlan => Self::RenameStalePlan,
            ImportType::OpticalDisc => Self::OpticalDisc,
        }
    }
}

impl ImportErrorCodeValue {
    pub fn from_domain(value: ImportErrorCode) -> Self {
        match value {
            ImportErrorCode::FileNotFound => Self::FileNotFound,
            ImportErrorCode::EpisodeNotFound => Self::EpisodeNotFound,
            ImportErrorCode::EpisodeLookupFailed => Self::EpisodeLookupFailed,
            ImportErrorCode::SourceJobFailed => Self::SourceJobFailed,
            ImportErrorCode::PolicyMismatch => Self::PolicyMismatch,
            ImportErrorCode::IoFailed => Self::IoFailed,
            ImportErrorCode::PermissionDenied => Self::PermissionDenied,
            ImportErrorCode::SceneSubtitlePending => Self::SceneSubtitlePending,
            ImportErrorCode::DiskFull => Self::DiskFull,
            ImportErrorCode::Unknown => Self::Unknown,
        }
    }
}

impl DownloadPasswordFailureCodeValue {
    pub fn from_domain(value: scryer_domain::DownloadPasswordFailure) -> Self {
        match value {
            scryer_domain::DownloadPasswordFailure::Required => Self::ArchivePasswordRequired,
            scryer_domain::DownloadPasswordFailure::PasswordOrCorruption => {
                Self::ArchivePasswordOrCorruption
            }
        }
    }
}

impl DownloadQueueDeleteStatusValue {
    pub fn from_domain(value: scryer_domain::DownloadQueueDeleteStatus) -> Self {
        match value {
            scryer_domain::DownloadQueueDeleteStatus::Queued => Self::Queued,
            scryer_domain::DownloadQueueDeleteStatus::Running => Self::Running,
            scryer_domain::DownloadQueueDeleteStatus::Completed => Self::Completed,
            scryer_domain::DownloadQueueDeleteStatus::Failed => Self::Failed,
        }
    }
}

impl ImportDecisionValue {
    pub fn from_domain(value: ImportDecision) -> Self {
        match value {
            ImportDecision::Imported => Self::Imported,
            ImportDecision::Rejected => Self::Rejected,
            ImportDecision::Skipped => Self::Skipped,
            ImportDecision::Conflict => Self::Conflict,
            ImportDecision::Unmatched => Self::Unmatched,
            ImportDecision::Failed => Self::Failed,
        }
    }
}

impl ImportSkipReasonValue {
    pub fn from_domain(value: ImportSkipReason) -> Self {
        match value {
            ImportSkipReason::AlreadyImported => Self::AlreadyImported,
            ImportSkipReason::DuplicateFile => Self::DuplicateFile,
            ImportSkipReason::PostDownloadRuleBlocked => Self::PostDownloadRuleBlocked,
            ImportSkipReason::PolicyMismatch => Self::PolicyMismatch,
            ImportSkipReason::UnresolvedIdentity => Self::UnresolvedIdentity,
            ImportSkipReason::UnparseableEpisode => Self::UnparseableEpisode,
            ImportSkipReason::NoVideoFiles => Self::NoVideoFiles,
            ImportSkipReason::UnwantedExecutables => Self::UnwantedExecutables,
            ImportSkipReason::DownloadInProgress => Self::DownloadInProgress,
            ImportSkipReason::SourceChanged => Self::SourceChanged,
            ImportSkipReason::SourceUnavailable => Self::SourceUnavailable,
            ImportSkipReason::SceneSubtitlePending => Self::SceneSubtitlePending,
            ImportSkipReason::DiskFull => Self::DiskFull,
            ImportSkipReason::PermissionDenied => Self::PermissionDenied,
            ImportSkipReason::PasswordRequired => Self::PasswordRequired,
            ImportSkipReason::ArchiveExtractionPluginRequired => {
                Self::ArchiveExtractionPluginRequired
            }
            ImportSkipReason::ArchiveExtractionTimedOut => Self::ArchiveExtractionTimedOut,
            ImportSkipReason::ArchiveExtractionBlocked => Self::ArchiveExtractionBlocked,
            ImportSkipReason::TitleFolderConflict => Self::TitleFolderConflict,
        }
    }
}

impl ImportSourceFaultValue {
    pub fn from_domain(value: ImportSourceFault) -> Self {
        match value {
            ImportSourceFault::Missing => Self::Missing,
            ImportSourceFault::AccessDenied => Self::AccessDenied,
            ImportSourceFault::ShareNotConnected => Self::ShareNotConnected,
            ImportSourceFault::HostUnreachable => Self::HostUnreachable,
            ImportSourceFault::ConnectionRefused => Self::ConnectionRefused,
            ImportSourceFault::TimedOut => Self::TimedOut,
            ImportSourceFault::ConnectionLost => Self::ConnectionLost,
            ImportSourceFault::SignInRefused => Self::SignInRefused,
            ImportSourceFault::ShareNotFound => Self::ShareNotFound,
            ImportSourceFault::FolderShared => Self::FolderShared,
            ImportSourceFault::FilesNotReported => Self::FilesNotReported,
            ImportSourceFault::Unreadable => Self::Unreadable,
        }
    }
}

impl FillerPolicyValue {
    // The code a library setting and a title's own setting store.
    pub fn as_app_str(self) -> &'static str {
        match self {
            Self::DownloadAll => "download_all",
            Self::SkipFiller => "skip_filler",
        }
    }

    pub fn from_app_str(value: &str) -> Option<Self> {
        match value {
            "download_all" => Some(Self::DownloadAll),
            "skip_filler" => Some(Self::SkipFiller),
            _ => None,
        }
    }

    pub fn from_domain(value: scryer_domain::FillerPolicy) -> Self {
        match value {
            scryer_domain::FillerPolicy::DownloadAll => Self::DownloadAll,
            scryer_domain::FillerPolicy::SkipFiller => Self::SkipFiller,
        }
    }

    pub fn into_domain(self) -> scryer_domain::FillerPolicy {
        match self {
            Self::DownloadAll => scryer_domain::FillerPolicy::DownloadAll,
            Self::SkipFiller => scryer_domain::FillerPolicy::SkipFiller,
        }
    }
}

impl ReleaseNumberingValue {
    // The code the title's release numbering column stores.
    pub fn as_app_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Official => "official",
            Self::Alternate => "alternate",
            Self::Dvd => "dvd",
        }
    }

    pub fn from_app_str(value: &str) -> Option<Self> {
        match value {
            "auto" => Some(Self::Auto),
            "official" => Some(Self::Official),
            "alternate" => Some(Self::Alternate),
            "dvd" => Some(Self::Dvd),
            _ => None,
        }
    }

    pub fn from_domain(value: scryer_domain::ReleaseNumbering) -> Self {
        match value {
            scryer_domain::ReleaseNumbering::Auto => Self::Auto,
            scryer_domain::ReleaseNumbering::Official => Self::Official,
            scryer_domain::ReleaseNumbering::Alternate => Self::Alternate,
            scryer_domain::ReleaseNumbering::Dvd => Self::Dvd,
        }
    }

    pub fn into_domain(self) -> scryer_domain::ReleaseNumbering {
        match self {
            Self::Auto => scryer_domain::ReleaseNumbering::Auto,
            Self::Official => scryer_domain::ReleaseNumbering::Official,
            Self::Alternate => scryer_domain::ReleaseNumbering::Alternate,
            Self::Dvd => scryer_domain::ReleaseNumbering::Dvd,
        }
    }
}

impl LibraryNumberingValue {
    // The code the title's library numbering column stores.
    pub fn as_app_str(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Community => "community",
        }
    }

    pub fn from_app_str(value: &str) -> Option<Self> {
        match value {
            "official" => Some(Self::Official),
            "community" => Some(Self::Community),
            _ => None,
        }
    }

    pub fn from_domain(value: scryer_domain::LibraryNumbering) -> Self {
        match value {
            scryer_domain::LibraryNumbering::Official => Self::Official,
            scryer_domain::LibraryNumbering::Community => Self::Community,
        }
    }

    pub fn into_domain(self) -> scryer_domain::LibraryNumbering {
        match self {
            Self::Official => scryer_domain::LibraryNumbering::Official,
            Self::Community => scryer_domain::LibraryNumbering::Community,
        }
    }
}

impl RecapPolicyValue {
    pub fn as_app_str(self) -> &'static str {
        match self {
            Self::DownloadAll => "download_all",
            Self::SkipRecap => "skip_recap",
        }
    }

    pub fn from_app_str(value: &str) -> Option<Self> {
        match value {
            "download_all" => Some(Self::DownloadAll),
            "skip_recap" => Some(Self::SkipRecap),
            _ => None,
        }
    }

    pub fn from_domain(value: scryer_domain::RecapPolicy) -> Self {
        match value {
            scryer_domain::RecapPolicy::DownloadAll => Self::DownloadAll,
            scryer_domain::RecapPolicy::SkipRecap => Self::SkipRecap,
        }
    }

    pub fn into_domain(self) -> scryer_domain::RecapPolicy {
        match self {
            Self::DownloadAll => scryer_domain::RecapPolicy::DownloadAll,
            Self::SkipRecap => scryer_domain::RecapPolicy::SkipRecap,
        }
    }
}

impl From<ImportTransferPhase> for ImportTransferPhaseValue {
    fn from(value: ImportTransferPhase) -> Self {
        match value {
            ImportTransferPhase::Extracting => Self::Extracting,
            ImportTransferPhase::Waiting => Self::Waiting,
            ImportTransferPhase::Copying => Self::Copying,
            ImportTransferPhase::Verifying => Self::Verifying,
            ImportTransferPhase::Finalizing => Self::Finalizing,
        }
    }
}

impl From<ImportMode> for ImportModeValue {
    fn from(value: ImportMode) -> Self {
        match value {
            ImportMode::HardlinkOrCopy => Self::HardlinkOrCopy,
            ImportMode::Move => Self::Move,
        }
    }
}

impl From<ImportModeValue> for ImportMode {
    fn from(value: ImportModeValue) -> Self {
        match value {
            ImportModeValue::HardlinkOrCopy => Self::HardlinkOrCopy,
            ImportModeValue::Move => Self::Move,
        }
    }
}

impl From<scryer_domain::AfterFileDelete> for AfterFileDeleteValue {
    fn from(value: scryer_domain::AfterFileDelete) -> Self {
        match value {
            scryer_domain::AfterFileDelete::StopMonitoring => Self::StopMonitoring,
            scryer_domain::AfterFileDelete::KeepMonitoring => Self::KeepMonitoring,
        }
    }
}

impl From<AfterFileDeleteValue> for scryer_domain::AfterFileDelete {
    fn from(value: AfterFileDeleteValue) -> Self {
        match value {
            AfterFileDeleteValue::StopMonitoring => Self::StopMonitoring,
            AfterFileDeleteValue::KeepMonitoring => Self::KeepMonitoring,
        }
    }
}

impl From<scryer_application::StopMonitoringDefault> for StopMonitoringDefaultValue {
    fn from(value: scryer_application::StopMonitoringDefault) -> Self {
        match value {
            scryer_application::StopMonitoringDefault::Stop => Self::Stop,
            scryer_application::StopMonitoringDefault::Keep => Self::Keep,
            scryer_application::StopMonitoringDefault::Mixed => Self::Mixed,
        }
    }
}

impl From<CollectionType> for CollectionTypeValue {
    fn from(value: CollectionType) -> Self {
        match value {
            CollectionType::Season => Self::Season,
            CollectionType::Movie => Self::Movie,
            CollectionType::Arc => Self::Arc,
            CollectionType::Specials => Self::Specials,
            CollectionType::Unknown => Self::Unknown,
        }
    }
}

impl From<EpisodeType> for EpisodeTypeValue {
    fn from(value: EpisodeType) -> Self {
        match value {
            EpisodeType::Standard => Self::Standard,
            EpisodeType::Special => Self::Special,
            EpisodeType::Official => Self::Official,
            EpisodeType::Ova => Self::Ova,
            EpisodeType::Ona => Self::Ona,
            EpisodeType::Alternate => Self::Alternate,
            EpisodeType::Unknown => Self::Unknown,
        }
    }
}

impl From<DomainEventActorKind> for ActorKindValue {
    fn from(value: DomainEventActorKind) -> Self {
        match value {
            DomainEventActorKind::User => Self::User,
            DomainEventActorKind::Anonymous => Self::Anonymous,
            DomainEventActorKind::System => Self::System,
        }
    }
}

impl From<ExecutionMode> for ExecutionModeValue {
    fn from(value: ExecutionMode) -> Self {
        match value {
            ExecutionMode::Blocking => Self::Blocking,
            ExecutionMode::FireAndForget => Self::FireAndForget,
        }
    }
}

impl From<ExecutionModeValue> for ExecutionMode {
    fn from(value: ExecutionModeValue) -> Self {
        match value {
            ExecutionModeValue::Blocking => Self::Blocking,
            ExecutionModeValue::FireAndForget => Self::FireAndForget,
        }
    }
}
