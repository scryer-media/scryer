use async_graphql::{Enum, InputValueError, InputValueResult, Scalar, ScalarType, Value};
use chrono::NaiveDate;
use scryer_domain::{
    AppPermission, CollectionType, DomainEventActorKind, DomainEventType, DownloadQueueState,
    EpisodeType, ExecutionMode, ImportDecision, ImportErrorCode, ImportMode, ImportSkipReason,
    ImportStatus, ImportTransferPhase, ImportType, LibraryPermission, MediaFacet,
    MediaRequestStatus, TitleMatchType, TrackedDownloadState, TrackedDownloadStatus,
};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Long(pub i64);

impl Long {
    pub fn from_u64_saturating(value: u64) -> Self {
        Self(i64::try_from(value).unwrap_or(i64::MAX))
    }
}

impl From<i64> for Long {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<Long> for i64 {
    fn from(value: Long) -> Self {
        value.0
    }
}

/// Signed 64-bit integer scalar for counts, sizes, sequences, and other values that exceed GraphQL `Int` range.
#[Scalar(name = "Long")]
impl ScalarType for Long {
    fn parse(value: Value) -> InputValueResult<Self> {
        match value {
            Value::Number(number) => number
                .as_i64()
                .map(Self)
                .ok_or_else(|| InputValueError::custom("Long must be a signed 64-bit integer")),
            other => Err(InputValueError::expected_type(other)),
        }
    }

    fn is_valid(value: &Value) -> bool {
        matches!(value, Value::Number(number) if number.as_i64().is_some())
    }

    fn to_value(&self) -> Value {
        Value::Number(self.0.into())
    }
}

/// Calendar date scalar serialized as an ISO-8601 `YYYY-MM-DD` string without a time zone.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Date(pub NaiveDate);

impl Date {
    pub fn parse_iso(value: &str) -> Result<Self, chrono::ParseError> {
        NaiveDate::parse_from_str(value, "%Y-%m-%d").map(Self)
    }

    pub fn to_iso_string(self) -> String {
        self.0.format("%Y-%m-%d").to_string()
    }
}

impl From<NaiveDate> for Date {
    fn from(value: NaiveDate) -> Self {
        Self(value)
    }
}

impl From<Date> for NaiveDate {
    fn from(value: Date) -> Self {
        value.0
    }
}

/// Calendar date scalar serialized as an ISO-8601 `YYYY-MM-DD` string without a time zone.
#[Scalar(name = "Date")]
impl ScalarType for Date {
    fn parse(value: Value) -> InputValueResult<Self> {
        match value {
            Value::String(value) => {
                Self::parse_iso(&value).map_err(|error| InputValueError::custom(error.to_string()))
            }
            other => Err(InputValueError::expected_type(other)),
        }
    }

    fn is_valid(value: &Value) -> bool {
        matches!(value, Value::String(value) if Self::parse_iso(value).is_ok())
    }

    fn to_value(&self) -> Value {
        Value::String(self.to_iso_string())
    }
}

/// Media facet used to distinguish movie, series, and anime catalog records.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum MediaFacetValue {
    /// Movie content.
    Movie,
    /// Series content.
    Series,
    /// Anime content.
    Anime,
}

/// A part of Scryer an administrator can hide in the web app for the whole instance. Hiding changes what the web app offers and nothing else: the API, background work and saved data are unaffected.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum SubsystemValue {
    /// External subtitle search, download and sync.
    Subtitles,
    /// Poster overlays, their collections and media-server sync.
    PosterOverlays,
    /// Transcoding and its workers.
    Transcoding,
    /// Scripts that run after an import.
    PostProcessing,
    /// List subscriptions.
    Lists,
    /// Outbound proxies.
    Proxies,
}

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

/// Library permission granted within a specific library.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum LibraryPermissionValue {
    /// Allows viewing library content.
    View,
    /// Allows managing titles in the library.
    ManageTitles,
    /// Allows resolving imports for the library.
    ResolveImports,
    /// Allows changing library configuration.
    ManageLibrary,
    /// Allows submitting requests for the library.
    Request,
    /// Allows automatically approving requests for the library.
    AutoApproveRequests,
    /// Allows searching, downloading, and removing external subtitles for
    /// titles in the library, using the providers an administrator configured.
    ManageSubtitles,
}

/// Application-wide permission independent of a library.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum AppPermissionValue {
    /// Allows creating, changing, and deleting users.
    ManageUsers,
    /// Allows changing user permission grants.
    ManagePermissions,
    /// Allows changing system settings.
    ManageSystemSettings,
    /// Allows changing catalog settings.
    ManageCatalogSettings,
    /// Allows following public lists, managing list exclusions, and setting members' list policies.
    ManageLists,
}

/// Account origin used for login and authorization behavior.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum UserAccountKindValue {
    /// Account created and managed locally.
    Local,
    /// Account created automatically from an external provider login.
    ExternalAutoProvisioned,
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

/// State of a pending import record.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum PendingImportStatusValue {
    /// Import is awaiting a decision or action.
    Pending,
    /// Import was intentionally ignored.
    Ignored,
}

/// Lifecycle state of a media request.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum MediaRequestStatusValue {
    /// Request awaits a decision.
    Pending,
    /// Request was approved.
    Approved,
    /// Request was rejected.
    Rejected,
    /// Request was canceled.
    Canceled,
}

/// Order of a media request list.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum MediaRequestOrderValue {
    /// Most recently changed first.
    RecentlyUpdated,
    /// Longest waiting first, by when the request was created.
    OldestCreated,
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

/// Content scope used by settings and catalog operations.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ContentScopeValue {
    /// Movie scope.
    Movie,
    /// Series scope.
    Series,
    /// Anime scope.
    Anime,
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

/// Scoring persona that selects a quality-scoring strategy.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ScoringPersonaValue {
    /// Balanced scoring across quality and compatibility.
    Balanced,
    /// Favors audio quality.
    Audiophile,
    /// Favors efficient storage or delivery.
    Efficient,
    /// Favors broad playback compatibility.
    Compatible,
}

/// Both GraphQL views of the decision steps, and their conversions, from one
/// list. A new step adds one entry here: its variant (named as in
/// `scryer_application::DecisionGate`), the description it carries as a
/// profile step, and the one it carries as the step that decided.
macro_rules! decision_step_values {
    (
        gate_enum: { $(#[$gate_enum_doc:meta])* }
        decided_enum: { $(#[$decided_enum_doc:meta])* }
        steps: {
            $(
                $variant:ident {
                    gate: { $(#[$gate_doc:meta])* }
                    decided: { $(#[$decided_doc:meta])* }
                }
            )*
        }
        score: { $(#[$score_doc:meta])* }
    ) => {
        $(#[$gate_enum_doc])*
        #[derive(Enum, Copy, Clone, Eq, PartialEq)]
        #[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
        pub enum QualityDecisionGateValue {
            $(
                $(#[$gate_doc])*
                $variant,
            )*
        }

        $(#[$decided_enum_doc])*
        #[derive(Enum, Copy, Clone, Eq, PartialEq)]
        #[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
        pub enum ReleaseDecidingStepValue {
            $(
                $(#[$decided_doc])*
                $variant,
            )*
            $(#[$score_doc])*
            Score,
        }

        impl QualityDecisionGateValue {
            pub fn from_gate(gate: scryer_application::DecisionGate) -> Self {
                match gate {
                    $(scryer_application::DecisionGate::$variant => Self::$variant,)*
                }
            }

            pub fn into_gate(self) -> scryer_application::DecisionGate {
                match self {
                    $(Self::$variant => scryer_application::DecisionGate::$variant,)*
                }
            }
        }

        impl ReleaseDecidingStepValue {
            pub fn from_step(step: scryer_application::ReleaseDecidingStep) -> Self {
                use scryer_application::{DecisionGate, ReleaseDecidingStep};
                match step {
                    $(ReleaseDecidingStep::Gate(DecisionGate::$variant) => Self::$variant,)*
                    ReleaseDecidingStep::Score => Self::Score,
                }
            }
        }
    };
}

decision_step_values! {
    gate_enum: {
        /// One step of a quality profile's decision order. Releases are compared on
        /// each step in turn; the first step that tells two releases apart decides,
        /// and the score decides when none does.
    }
    decided_enum: {
        /// The step of a quality profile's decision order that settled a comparison
        /// with what was already on disk.
    }
    steps: {
        QualityTier {
            gate: {
                /// The profile's quality tier order. Without it the cutoff tier does not
                /// apply.
            }
            decided: {
                /// The quality tier decided.
            }
        }
        Revision {
            gate: {
                /// PROPER and REPACK releases from the same group. Without it they rank
                /// like the original release.
            }
            decided: {
                /// PROPER or REPACK decided.
            }
        }
        PreferredLanguage {
            gate: {
                /// The library's ordered preferred audio languages.
            }
            decided: {
                /// The preferred audio language decided.
            }
        }
        OptionalLanguages {
            gate: {
                /// How many of the library's optional audio languages a release carries.
            }
            decided: {
                /// The optional audio languages decided.
            }
        }
    }
    score: {
        /// No step told the releases apart, so the score decided.
    }
}

/// The kind of anime MyAnimeList lists a title as.
#[derive(Enum, Copy, Clone, Debug, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum AnimeMediaTypeValue {
    /// A television series.
    Tv,
    /// A television special.
    TvSpecial,
    /// A film.
    Movie,
    /// An original video animation, released on disc first.
    Ova,
    /// An original net animation, released online first.
    Ona,
    /// A special released with or beside a series.
    Special,
    /// A music video.
    Music,
    /// A commercial.
    Cm,
    /// A promotional video.
    Pv,
    /// Metadata named a type this version does not know.
    Unknown,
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

/// Whether an anime has aired, as MyAnimeList reports it.
#[derive(Enum, Copy, Clone, Debug, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum AnimeStatusValue {
    /// Every episode has aired.
    FinishedAiring,
    /// Episodes are airing now.
    CurrentlyAiring,
    /// No episode has aired yet.
    NotYetAired,
    /// Metadata named a status this version does not know.
    Unknown,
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

/// Monitoring mode applied to episodic content.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum MonitorTypeValue {
    /// Monitor all selected episodes.
    Monitored,
    /// Monitor no episodes.
    Unmonitored,
    /// Monitor future episodes only.
    FutureEpisodes,
    /// Monitor missing and future episodes.
    MissingAndFutureEpisodes,
    /// Monitor every episode, including already released episodes.
    AllEpisodes,
    /// Monitor exactly the seasons and canon series movies the user selected.
    Advanced,
    /// Monitor the first episode of season 1 only.
    Pilot,
    /// Monitor the first episode of every season.
    AllSeasonPilots,
    /// Monitor every episode of season 1 only.
    FirstSeason,
    /// Explicitly select no episodes; exposed as `NONE` in GraphQL.
    #[graphql(name = "NONE")]
    NoneSelected,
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

/// Source form used to acquire a release.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadSourceKindValue {
    /// NZB supplied as a file.
    NzbFile,
    /// NZB supplied by URL.
    NzbUrl,
    /// Torrent supplied as a file.
    TorrentFile,
    /// Torrent supplied as a magnet URI.
    MagnetUri,
    /// HTTP-family release: a provider page, direct file, or streaming manifest.
    HttpResource,
}

/// Reason a queued download was requested.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum QueueDownloadPurposeValue {
    /// Normal download request.
    Standard,
    /// Download requested for an additional file.
    AdditionalFile,
}

/// Path syntax used by the runtime.
#[derive(Enum, Copy, Clone, Debug, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum RuntimePathStyleValue {
    /// Unix path syntax.
    Unix,
    /// Windows path syntax.
    Windows,
}

/// Preferred download protocol for a delay profile.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DelayProfilePreferredProtocolValue {
    /// Prefer Usenet.
    Usenet,
    /// Prefer torrents.
    Torrent,
}

/// Processing state of a queued download.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadQueueStateValue {
    /// Queued but not started.
    Queued,
    /// Download is in progress.
    Downloading,
    /// Download is being verified.
    Verifying,
    /// Download is being repaired.
    Repairing,
    /// Download is being extracted.
    Extracting,
    /// Download is paused.
    Paused,
    /// Download completed.
    Completed,
    /// Download awaits import.
    ImportPending,
    /// The client reports a recoverable problem; the download is untouched by
    /// failed-download handling.
    Warning,
    /// Download failed.
    Failed,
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

/// Display state combining download and post-processing lifecycle information.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadDisplayStateValue {
    /// Waiting in the download queue.
    Queued,
    /// Downloading data.
    Downloading,
    /// Paused by an operator or policy.
    Paused,
    /// Running post-processing.
    PostProcessing,
    /// Download and processing completed.
    Completed,
    /// Import completed, but the torrent remains managed while seeding.
    ImportedSeeding,
    /// Download or processing failed.
    Failed,
    /// The client reports a recoverable problem on a download that is still
    /// live.
    Warning,
    /// Import is running.
    Importing,
    /// Import is waiting to run.
    ImportPending,
    /// Import is blocked by policy or prerequisites.
    ImportBlocked,
    /// Import failed.
    ImportFailed,
    /// Item was ignored.
    Ignored,
    /// Removal is running.
    Removing,
    /// Removal failed.
    RemoveFailed,
}

/// Seeding obligation state for a torrent download.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadSeedingStateValue {
    /// Nothing to report yet: still downloading, or the client exposes no seeding state.
    None,
    /// Seeding towards an obligation that is not yet discharged.
    Seeding,
    /// The seeding obligation is discharged.
    GoalMet,
    /// Observed as a private torrent with no resolved goals, so it is never removed automatically.
    HeldPrivate,
    /// The seeding profile keeps this entry forever.
    NeverRemove,
}

/// Filter for active download activity.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadActivityFilterValue {
    /// Include every activity state.
    All,
    /// Include downloading items.
    Downloading,
    /// Include queued items.
    Queued,
    /// Include paused items.
    Paused,
    /// Include post-processing items.
    PostProcessing,
    /// Include imported torrents still retained for seeding.
    Seeding,
    /// Include items the client reported a recoverable problem for.
    Warning,
}

/// Filter for import activity.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadImportFilterValue {
    /// Show dismissed import warnings for explicitly resuming their tracking.
    Dismissed,
    /// Include every import state.
    All,
    /// Include imports awaiting attention rather than actively executing.
    Attention,
    /// Include imports currently running.
    Importing,
    /// Include imports awaiting action.
    Pending,
    /// Include imports blocked by policy.
    Blocked,
    /// Include failed imports.
    Failed,
}

/// Filter for download history outcomes.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadHistoryFilterValue {
    /// Include all history entries.
    All,
    /// Include successful entries.
    Success,
    /// Include failed entries.
    Failed,
}

/// Sort key for download history.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadHistorySortKeyValue {
    /// Sort by title.
    Title,
    /// Sort by download client.
    Client,
    /// Sort by status.
    Status,
    /// Sort by progress.
    Progress,
    /// Sort by size.
    Size,
}

/// Sort key for the active download queue.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadQueueSortKeyValue {
    /// Sort by title.
    Title,
    /// Sort by download client.
    Client,
    /// Sort by status.
    Status,
    /// Sort by progress.
    Progress,
    /// Sort by size.
    Size,
}

/// Direction for sortable list results.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum SortDirectionValue {
    /// Lowest or earliest values first.
    Asc,
    /// Highest or latest values first.
    Desc,
}

/// Role of a media file: the one a title or episode is played from, or an additional one.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum MediaFileRoleValue {
    /// The file its title or episode is played from.
    Primary,
    /// A further file kept beside the primary one.
    Additional,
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

/// What the media-file page is ordered by. Every order ends with the file ID, so pages are stable.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum LibraryMediaFileSortValue {
    /// Title sort name, then season, episode and file path.
    Title,
    /// File size.
    Size,
    /// Quality tier; an unknown quality is the lowest.
    Quality,
    /// Release group, ignoring case; a file without one is the lowest.
    ReleaseGroup,
    /// When the file was added to the catalog.
    Added,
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

/// Why a bulk media-file delete leaves one of the chosen files alone.
#[derive(Enum, Copy, Clone, Debug, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum MediaFileDeletionExclusionValue {
    /// No such file, or it is in a library the caller cannot see.
    MediaFileDeleteNotFound,
    /// The caller may not manage the library the file is in.
    MediaFileDeletePermissionDenied,
    /// The file is a film another title also names; delete it on its own to choose which names go.
    MediaFileDeleteSharedWithAnotherTitle,
    /// The title has no folder on record, so nothing proves the file is its.
    MediaFileDeleteTitleFolderUnknown,
    /// The recorded path of the file, or of a subtitle that goes with it, is outside its title's folder.
    MediaFileDeleteOutsideTitleFolder,
    /// The file or its title's folder is outside the library's root folders, or the title's folder is itself a root.
    MediaFileDeleteOutsideLibraryRoots,
    /// The library root that holds the file cannot be reached.
    MediaFileDeleteLibraryRootUnavailable,
    /// `RECYCLE` was chosen and the recycle bin of the file's library root is turned off.
    MediaFileDeleteRecycleBinDisabled,
    /// What deleting the file would remove could not be determined.
    MediaFileDeletePreviewFailed,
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

#[cfg(test)]
mod media_file_deletion_exclusion_tests {
    use super::MediaFileDeletionExclusionValue;

    #[test]
    fn every_exclusion_is_sent_under_its_code() {
        for reason in scryer_application::MediaFileDeletionExclusion::ALL {
            let sent = async_graphql::resolver_utils::enum_value(
                MediaFileDeletionExclusionValue::from_application(*reason),
            );
            assert_eq!(
                sent,
                async_graphql::Value::Enum(async_graphql::Name::new(reason.as_str()))
            );
        }
    }
}

/// Domain event name emitted by the application.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DomainEventTypeValue {
    /// Imports on a destination became blocked by insufficient disk space.
    ImportSpaceBlocked,
    /// All remaining blocked imports passed their normal space checks.
    ImportSpaceRestored,
    /// A media request was submitted.
    MediaRequestSubmitted,
    /// A media request changed.
    MediaRequestUpdated,
    /// A dismissed media request was reopened.
    MediaRequestReopened,
    /// A media request was approved.
    MediaRequestApproved,
    /// A media request was rejected.
    MediaRequestRejected,
    /// A media request was canceled.
    MediaRequestCanceled,
    /// A title was added.
    TitleAdded,
    /// A title was updated.
    TitleUpdated,
    /// A title was rematched.
    TitleRematched,
    /// A title completed a root move or library transfer.
    TitleMoved,
    /// A title was deleted.
    TitleDeleted,
    /// Configuration changed.
    ConfigurationChanged,
    /// A discovery search completed.
    DiscoverySearchCompleted,
    /// Metadata hydration changed.
    MetadataHydrationUpdated,
    /// A release was grabbed.
    ReleaseGrabbed,
    /// A download failed.
    DownloadFailed,
    /// A download was ignored.
    DownloadIgnored,
    /// A successful client listing omitted an accepted download.
    DownloadMissing,
    /// A release was blocklisted.
    ReleaseBlocklisted,
    /// An import completed.
    ImportCompleted,
    /// An import was rejected.
    ImportRejected,
    /// A media file was imported.
    MediaFileImported,
    /// A media file was analyzed.
    MediaFileAnalyzed,
    /// A media file was renamed.
    MediaFileRenamed,
    /// An operator assigned a media file to different episodes of its title.
    MediaFileReassigned,
    /// A series movie and a movie title of the same film began sharing one file.
    FilmFileLinked,
    /// A series movie and a movie title stopped sharing one file.
    FilmFileLinkBroken,
    /// The shared film file record was removed from a pair.
    FilmFileLinkCleared,
    /// A media file was deleted.
    MediaFileDeleted,
    /// A media file was restored from the recycle bin.
    MediaFileRestored,
    /// A media file was upgraded.
    MediaFileUpgraded,
    /// An acquisition search completed.
    AcquisitionSearchCompleted,
    /// An acquisition candidate was rejected.
    AcquisitionCandidateRejected,
    /// An import was requested.
    ImportRequested,
    /// Import recovery completed.
    ImportRecoveryCompleted,
    /// A download queue command was issued.
    DownloadQueueItemCommandIssued,
    /// Post-processing completed.
    PostProcessingCompleted,
    /// A subtitle was downloaded.
    SubtitleDownloaded,
    /// A subtitle search failed.
    SubtitleSearchFailed,
    /// A subtitle file was deleted.
    SubtitleDeleted,
    /// A subtitle was deleted and its provider file blocklisted.
    SubtitleBlocklisted,
    /// A library scan started.
    LibraryScanStarted,
    /// A title was discovered during a library scan.
    LibraryScanTitleDiscovered,
    /// A library scan delta was recorded.
    LibraryScanDeltaRecorded,
    /// Library scan progress changed.
    LibraryScanProgressed,
    /// A library scan completed.
    LibraryScanCompleted,
    /// A library scan was canceled.
    LibraryScanCanceled,
    /// A library scan failed.
    LibraryScanFailed,
    /// A job run started.
    JobRunStarted,
    /// A job run completed.
    JobRunCompleted,
    /// A job run failed.
    JobRunFailed,
    /// A job's next-run time changed.
    JobNextRunUpdated,
    /// A download queue item was added or updated.
    DownloadQueueItemUpserted,
    /// A download queue item was removed.
    DownloadQueueItemRemoved,
    /// A torrent was imported and its client entry retained while it seeds.
    SeedingStarted,
    /// A torrent's seeding obligation was discharged.
    SeedingCompleted,
    /// A public list added a title to a library.
    ListTitleAdded,
    /// A public list submitted a media request.
    ListRequestSubmitted,
    /// A title a public list added has left that list.
    ListTitleLeft,
    /// A public list could not sync.
    ListSyncFailed,
    /// A public list was unfollowed.
    ListUnfollowed,
    /// A bad-media report was submitted.
    MediaIssueSubmitted,
    /// A bad-media report was approved.
    MediaIssueApproved,
    /// A bad-media report was rejected.
    MediaIssueRejected,
    /// A recycle-and-search execution state changed.
    MediaIssueRecycleExecution,
    /// A file marked bad was unmarked; the report stays approved.
    MediaIssueUnmarked,
    /// A sync of a list ended and its run was recorded, whatever the outcome.
    ListSyncFinished,
    /// A list was followed, changed, turned on or off, or unfollowed.
    ListSubscriptionChanged,
    /// A lifecycle rule applied its actions and sent its own message.
    LifecycleRuleNotified,
    /// The dates lifecycle rules will delete titles, seasons or episodes on
    /// may have moved, for posters that show them.
    LifecycleDeletionDatesChanged,
    /// The poster or background Scryer presents for a title changed.
    TitleArtworkChanged,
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

/// Lifecycle state of a tracked download.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TrackedDownloadStateValue {
    /// Accepted download is absent from a successful client listing.
    Missing,
    /// Download is in progress.
    Downloading,
    /// Download awaits import.
    ImportPending,
    /// Import is in progress.
    Importing,
    /// Import completed successfully.
    Imported,
    /// Import completed, but the torrent is still seeding toward its goal and
    /// cannot be removed from the client yet.
    ImportedSeeding,
    /// Import is blocked.
    ImportBlocked,
    /// Failure awaits retry or handling.
    FailedPending,
    /// Download or import failed.
    Failed,
    /// Import tracking was dismissed without changing the client entry or payload.
    ImportDismissed,
    /// Download was ignored.
    Ignored,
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

/// Severity of a tracked-download health result.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TrackedDownloadStatusValue {
    /// No issue was detected.
    Ok,
    /// The item needs attention but is not failed.
    Warning,
    /// The item has an error.
    Error,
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

/// Source used to match a release to a title.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TitleMatchTypeValue {
    /// Matched from the original submission.
    Submission,
    /// Matched from a client-supplied parameter.
    ClientParameter,
    /// Matched by parsing the title.
    TitleParse,
    /// Matched by an explicit ID.
    IdOnly,
    /// No title match was found.
    Unmatched,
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

/// Lifecycle state of an import operation.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ImportStatusValue {
    /// Import is queued.
    Pending,
    /// Import work is running.
    Running,
    /// Import is processing results.
    Processing,
    /// Import completed successfully.
    Completed,
    /// Import failed.
    Failed,
    /// Import was skipped.
    Skipped,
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

/// Kind of import or rename operation.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ImportTypeValue {
    /// Movie download import.
    MovieDownload,
    /// Series download import.
    SeriesDownload,
    /// User-requested manual import.
    ManualImport,
    /// Rename plan preview.
    RenamePreview,
    /// Rename operation for one title.
    RenameApplyTitle,
    /// Rename operation for one facet.
    RenameApplyFacet,
    /// Rename operation result handling.
    RenameApplyResult,
    /// Rename operation failed during I/O.
    RenameIoFailed,
    /// Rename operation moved a file.
    RenameMove,
    /// Rename plan was stale.
    RenameStalePlan,
    /// The titles of a disc read from a worker's drive.
    OpticalDisc,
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

/// Machine-readable reason an import failed.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ImportErrorCodeValue {
    /// Source file was not found.
    FileNotFound,
    /// Target episode was not found.
    EpisodeNotFound,
    /// Episode lookup failed.
    EpisodeLookupFailed,
    /// The source job failed.
    SourceJobFailed,
    /// Import policy did not match.
    PolicyMismatch,
    /// File I/O failed.
    IoFailed,
    /// Permission denied.
    PermissionDenied,
    /// Scene subtitles are still being prepared.
    SceneSubtitlePending,
    /// Storage is full.
    DiskFull,
    /// Failure has no more specific code.
    Unknown,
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

/// Password-related reason a download failed; never contains credentials.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadPasswordFailureCodeValue {
    /// The archive needs a new password.
    ArchivePasswordRequired,
    /// The password may be incorrect or the archive may be damaged.
    ArchivePasswordOrCorruption,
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

/// State of a queued download deletion request.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum DownloadQueueDeleteStatusValue {
    /// Deletion is queued.
    Queued,
    /// Deletion is running.
    Running,
    /// Deletion completed.
    Completed,
    /// Deletion failed.
    Failed,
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

/// Outcome of an import decision.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ImportDecisionValue {
    /// File was imported.
    Imported,
    /// File was rejected.
    Rejected,
    /// File was skipped.
    Skipped,
    /// File conflicted with another candidate.
    Conflict,
    /// File could not be matched.
    Unmatched,
    /// Import failed.
    Failed,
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

/// Reason an import candidate was skipped.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ImportSkipReasonValue {
    /// File was already imported.
    AlreadyImported,
    /// File duplicated another candidate.
    DuplicateFile,
    /// Post-download rules blocked the file.
    PostDownloadRuleBlocked,
    /// Import policy did not match.
    PolicyMismatch,
    /// Title identity could not be resolved.
    UnresolvedIdentity,
    /// Episode metadata could not be parsed.
    UnparseableEpisode,
    /// No video files were found.
    NoVideoFiles,
    /// No video files were found and the download held only executables.
    UnwantedExecutables,
    /// The download client is still writing or unpacking the source file.
    DownloadInProgress,
    /// The source changed after it was inspected.
    SourceChanged,
    /// The source snapshot is temporarily unavailable.
    SourceUnavailable,
    /// Scene subtitles are still being prepared.
    SceneSubtitlePending,
    /// Storage is full.
    DiskFull,
    /// Permission was denied.
    PermissionDenied,
    /// A password is required before retrying.
    PasswordRequired,
    /// An archive extractor must be installed or enabled before retrying.
    ArchiveExtractionPluginRequired,
    /// Archive extraction exceeded its configured time limit.
    ArchiveExtractionTimedOut,
    /// Archive extraction failed on every allowed attempt; retry the import to try again.
    ArchiveExtractionBlocked,
    /// The title's folder must be resolved before the import can run.
    TitleFolderConflict,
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

/// Policy for filler episodes or scenes.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum FillerPolicyValue {
    /// Download filler content.
    DownloadAll,
    /// Skip filler content.
    SkipFiller,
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

/// Which episode numbering a title's releases are read in.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ReleaseNumberingValue {
    /// Bridge to a differing TVDB alternate order when one exists, and require
    /// corroboration before a reading through it moves an import.
    Auto,
    /// Always read releases in the catalog's official numbering.
    Official,
    /// Trust TVDB's alternate order for this title's releases.
    Alternate,
    /// Trust TVDB's DVD order for this title's releases.
    Dvd,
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

/// How a title's episodes are laid out in the library.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum LibraryNumberingValue {
    /// The catalog's official season and episode numbers.
    Official,
    /// The community (AniDB) order SMG serves: a TVDB season the community
    /// splits becomes its consecutive seasons. Only titles whose
    /// `communityLayoutAvailable` is true have such a layout; others keep
    /// official numbers.
    Community,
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

/// Policy for recap episodes or scenes.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum RecapPolicyValue {
    /// Download recap content.
    DownloadAll,
    /// Skip recap content.
    SkipRecap,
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

/// Phase of transferring an imported file.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ImportTransferPhaseValue {
    /// Archive contents are being extracted before file transfer.
    Extracting,
    /// Waiting for a destination-volume copy slot.
    Waiting,
    /// File bytes are being copied.
    Copying,
    /// Reading back the destination to validate its contents.
    Verifying,
    /// Transfer is finalizing metadata and filesystem state.
    Finalizing,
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

/// Health state reported by the plugin catalog runtime.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum CatalogRefreshStateValue {
    /// Catalog is ready for use.
    Ready,
    /// Catalog is usable with degraded availability.
    Degraded,
}

impl CatalogRefreshStateValue {
    // The plugin-catalog runtime reports this as a string; parse at the API
    // boundary and fail safe to Ready.
    pub fn from_app_str(value: &str) -> Self {
        match value {
            "degraded" => Self::Degraded,
            _ => Self::Ready,
        }
    }
}

/// Stream identifier scope for event subscriptions.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum StreamKindValue {
    /// Events from the global stream.
    Global,
    /// Private events for the authenticated member.
    User,
    /// Events for one title.
    Title,
    /// Events for one library scan.
    LibraryScan,
    /// Events for one job run.
    JobRun,
    /// Events for one download queue item.
    DownloadQueueItem,
}

/// File operation used during import.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ImportModeValue {
    /// Hardlink when possible, otherwise copy.
    HardlinkOrCopy,
    /// Move the source file.
    Move,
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

/// What deleting a library file does to the monitoring of what it belonged to.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum AfterFileDeleteValue {
    /// Stop monitoring an episode or film once its files are gone.
    StopMonitoring,
    /// Leave monitoring as it is.
    KeepMonitoring,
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

/// What a file delete does to monitoring when the request does not say.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum StopMonitoringDefaultValue {
    /// Every file is in a library that stops monitoring.
    Stop,
    /// Every file is in a library that keeps monitoring.
    Keep,
    /// The files are in libraries with different settings; each follows its own.
    Mixed,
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

/// Action when a rename destination already exists.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum RenameCollisionPolicyValue {
    /// Leave the existing destination and skip the rename.
    Skip,
    /// Treat an existing destination as an error.
    Error,
    /// Replace only when the incoming file is better.
    ReplaceIfBetter,
}

impl RenameCollisionPolicyValue {
    // The application/settings layer stores these as canonical strings; the
    // enum exists at the API boundary only.
    pub fn as_app_str(self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::Error => "error",
            Self::ReplaceIfBetter => "replace_if_better",
        }
    }

    pub fn from_app_str(value: &str) -> Option<Self> {
        // Tolerant like the application-layer parser (trim + case-insensitive):
        // the stored value is a raw settings string.
        match value.trim().to_ascii_lowercase().as_str() {
            "skip" => Some(Self::Skip),
            "error" => Some(Self::Error),
            "replace_if_better" => Some(Self::ReplaceIfBetter),
            _ => None,
        }
    }
}

/// Fallback when required metadata is missing during rename.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum RenameMissingMetadataPolicyValue {
    /// Skip the rename.
    Skip,
    /// Use the title as fallback metadata.
    FallbackTitle,
}

impl RenameMissingMetadataPolicyValue {
    pub fn as_app_str(self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::FallbackTitle => "fallback_title",
        }
    }

    pub fn from_app_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "skip" => Some(Self::Skip),
            "fallback_title" => Some(Self::FallbackTitle),
            _ => None,
        }
    }
}

/// Collection grouping type.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum CollectionTypeValue {
    /// A season grouping.
    Season,
    /// A movie grouping.
    Movie,
    /// An arc grouping.
    Arc,
    /// A specials grouping.
    Specials,
    /// The stored type is not one this version knows.
    Unknown,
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

/// Episode classification.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum EpisodeTypeValue {
    /// Standard episode.
    Standard,
    /// Special episode.
    Special,
    /// Official episode classification.
    Official,
    /// Original video animation episode.
    Ova,
    /// Original net animation episode.
    Ona,
    /// Alternate episode version.
    Alternate,
    /// The stored type is not one this version knows.
    Unknown,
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

/// Actor origin attached to an event.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ActorKindValue {
    /// A registered user caused the event.
    User,
    /// An unauthenticated actor caused the event.
    Anonymous,
    /// The system caused the event.
    System,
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

/// Execution strategy for a job or script.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ExecutionModeValue {
    /// Complete work before returning.
    Blocking,
    /// Start work and return without waiting for completion.
    FireAndForget,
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

/// Kind of activity event shown to clients.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ActivityKindValue {
    /// A setting was saved.
    SettingSaved,
    /// A movie was fetched.
    MovieFetched,
    /// A title was added.
    TitleAdded,
    /// A title was updated.
    TitleUpdated,
    /// Metadata hydration started.
    MetadataHydrationStarted,
    /// Metadata hydration completed.
    MetadataHydrationCompleted,
    /// Metadata hydration failed.
    MetadataHydrationFailed,
    /// A movie was downloaded.
    MovieDownloaded,
    /// A series episode was imported.
    SeriesEpisodeImported,
    /// An acquisition search completed.
    AcquisitionSearchCompleted,
    /// An acquisition candidate was accepted.
    AcquisitionCandidateAccepted,
    /// An acquisition candidate was rejected.
    AcquisitionCandidateRejected,
    /// An acquisition download failed.
    AcquisitionDownloadFailed,
    /// Post-processing completed.
    PostProcessingCompleted,
    /// A file was analyzed.
    FileAnalyzed,
    /// A file was upgraded.
    FileUpgraded,
    /// An import was rejected.
    ImportRejected,
    /// A subtitle was downloaded.
    SubtitleDownloaded,
    /// A subtitle search failed.
    SubtitleSearchFailed,
    /// A system notice was emitted.
    SystemNotice,
}

/// Severity of an activity event.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ActivitySeverityValue {
    /// Informational event.
    Info,
    /// Successful operation.
    Success,
    /// Operation needs attention.
    Warning,
    /// Operation failed.
    Error,
}

/// Delivery channel associated with an activity event.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ActivityChannelValue {
    /// Web application activity channel.
    WebUi,
    /// Toast notification channel.
    Toast,
}

/// Lifecycle state of a wanted acquisition target.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum WantedStatusValue {
    /// Target is wanted and not yet grabbed.
    Wanted,
    /// A release was grabbed for the target.
    Grabbed,
    /// Target processing is paused.
    Paused,
    /// Target has completed acquisition.
    Completed,
}

impl WantedStatusValue {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wanted => "wanted",
            Self::Grabbed => "grabbed",
            Self::Paused => "paused",
            Self::Completed => "completed",
        }
    }
}

/// Media shape represented by a wanted target.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum WantedMediaTypeValue {
    /// A movie target.
    Movie,
    /// An episode target.
    Episode,
    /// A movie belonging to a series.
    SeriesMovie,
}

impl WantedMediaTypeValue {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Episode => "episode",
            Self::SeriesMovie => "series_movie",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "movie" => Some(Self::Movie),
            "episode" => Some(Self::Episode),
            "series_movie" => Some(Self::SeriesMovie),
            _ => None,
        }
    }
}

/// Search and RSS convergence state of an acquisition scope.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ConvergenceStateValue {
    /// No indexer has been searched under the current fingerprint and the cursor has not begun.
    Queued,
    /// Some, but not all, routed indexers are covered and the sweep is in progress.
    Searching,
    /// Every routed indexer is covered under the current fingerprint and RSS watches the scope.
    Converged,
    /// The scope is not converged and every uncovered indexer is currently unavailable.
    Deferred,
}

/// Recency lane used to prioritize acquisition convergence.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum RecencyLaneValue {
    /// Prioritized for prompt convergence.
    Hot,
    /// Drained under backpressure.
    Cold,
}

/// Derived set represented by a wanted view: acquisition targets, or the movies search waits on.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Default)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum WantedKindValue {
    #[default]
    /// Scope has no primary file; this is the default target set.
    Missing,
    /// Scope has a file below the effective profile cutoff.
    CutoffUpgrade,
    /// Monitored movie with no file whose availability gate has not opened.
    /// It is not searched until it becomes Missing.
    AwaitingAvailability,
}

impl WantedKindValue {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::CutoffUpgrade => "cutoff_upgrade",
            Self::AwaitingAvailability => "awaiting_availability",
        }
    }
}

/// Lifecycle state of a pending release candidate.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum PendingReleaseStatusValue {
    /// Candidate is waiting for processing.
    Waiting,
    /// Candidate is held in standby.
    Standby,
    /// Candidate is being processed.
    Processing,
    /// Candidate was grabbed.
    Grabbed,
    /// Candidate was superseded.
    Superseded,
    /// Candidate expired before processing.
    Expired,
    /// Candidate was dismissed.
    Dismissed,
    /// Candidate needs manual review.
    NeedsReview,
}

/// Arbitration role of an active pending release candidate.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum PendingReleaseRoleValue {
    /// The highest-ranked active candidate for its overlap group.
    Primary,
    /// A lower-ranked active candidate retained as a fallback.
    Fallback,
}

/// How thoroughly a copied file is proven before its source may be touched.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum VerificationDepthValue {
    /// Read the destination back in full and compare it against the CRC streamed
    /// during the copy.
    Full,
    /// Compare the sampled head and tail content proof plus the file size. This
    /// is also the floor full verification falls back to when a full read-back
    /// cannot run.
    Quick,
}
