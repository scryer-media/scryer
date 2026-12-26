use super::{JobRunPayload, Long, MediaFacetValue, RuntimePathStyleValue, SubsystemValue};
use chrono::{DateTime, Utc};
use graphql_turbo::{Enum, ID, InputObject, SimpleObject};

/// Audio stream metadata for a media file.
#[derive(SimpleObject, Clone)]
pub struct AudioStreamDetailPayload {
    /// Codec profile, or null when unavailable.
    pub profile: Option<String>,
    /// Original container track name, or null when absent.
    pub name: Option<String>,
    /// Codec name, or null when unavailable.
    pub codec: Option<String>,
    /// Number of audio channels, or null when unavailable.
    pub channels: Option<i32>,
    /// Language code, or null when unavailable.
    pub language: Option<String>,
    /// Language inferred from the track name when the container has no language
    /// field for this track, or null when the track is tagged or nothing can be inferred.
    pub inferred_language: Option<String>,
    /// Bitrate in kilobits per second, or null when unavailable.
    pub bitrate_kbps: Option<i32>,
}

/// Subtitle stream metadata for a media file.
#[derive(SimpleObject, Clone)]
pub struct SubtitleStreamDetailPayload {
    /// Codec name, or null when unavailable.
    pub codec: Option<String>,
    /// Language code, or null when unavailable.
    pub language: Option<String>,
    /// Stream name, or null when unavailable.
    pub name: Option<String>,
    /// Whether the subtitle is forced.
    pub forced: bool,
    /// Whether the subtitle is the default stream.
    pub default: bool,
}

/// Current service health and catalog counters.
#[derive(SimpleObject, Clone)]
pub struct SystemHealthPayload {
    /// Whether the service is ready to accept work.
    pub service_ready: bool,
    /// Configured database path.
    pub db_path: String,
    /// Datastore engine name.
    pub datastore_engine: String,
    /// Datastore migration key, or null when unavailable.
    pub datastore_migration_key: Option<String>,
    /// Runtime path syntax.
    pub runtime_path_style: RuntimePathStyleValue,
    /// Total title count across facets.
    pub total_titles: i32,
    /// Number of monitored titles.
    pub monitored_titles: i32,
    /// Total user count.
    pub total_users: i32,
    /// Movie title count.
    pub titles_movie: i32,
    /// Series title count.
    pub titles_series: i32,
    /// Anime title count.
    pub titles_anime: i32,
    /// Titles outside the named facets.
    pub titles_other: i32,
    /// Number of recent events included in the preview window.
    pub recent_events: i32,
    /// Recent event preview messages in source order.
    pub recent_event_preview: Vec<String>,
    /// Datastore migration version, or null when unavailable.
    pub db_migration_version: Option<String>,
    /// Query statistics for configured indexers.
    pub indexer_stats: Vec<IndexerQueryStatsPayload>,
}

/// Runtime path information used by clients interpreting filesystem values.
#[derive(SimpleObject, Clone, Debug)]
pub struct RuntimeInfoPayload {
    /// Path syntax used by the running service.
    pub runtime_path_style: RuntimePathStyleValue,
}

/// Compatibility result comparing the connected SMG version with requirements.
#[derive(SimpleObject, Clone)]
pub struct SmgVersionCompatibilityNoticePayload {
    /// Compatibility status string.
    pub status: String,
    /// Minimum supported SMG version.
    pub minimum_version: String,
    /// Connected SMG version.
    pub your_version: String,
    /// Human-readable compatibility message.
    pub message: String,
    /// Optional UTC deadline for upgrading.
    pub upgrade_deadline: Option<String>,
}

/// Available Scryer update information.
#[derive(SimpleObject, Clone)]
pub struct SmgScryerUpdateNoticePayload {
    /// Whether a newer version is available.
    pub available: bool,
    /// Currently running version.
    pub current_version: String,
    /// Latest available version.
    pub latest_version: String,
    /// Latest release tag.
    pub latest_tag: String,
    /// Release URL, or null when unavailable.
    pub release_url: Option<String>,
    /// UTC publication time, or null when unavailable.
    pub published_at: Option<DateTime<Utc>>,
    /// UTC time when the check completed.
    pub checked_at: DateTime<Utc>,
}

/// Installation layout identified for the in-app upgrade surface.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ApplicationInstallationKindValue {
    /// A writable standalone installation.
    Portable,
    /// A directly installed Windows MSI package.
    DirectMsi,
    /// A macOS application bundle, upgraded by replacing the bundle in place.
    MacosAppBundle,
    /// A container-managed installation.
    Docker,
    /// A Homebrew-managed installation.
    Homebrew,
    /// A winget-managed Windows installation.
    Winget,
    /// A Windows service or session-zero installation.
    WindowsSupervised,
    /// In-app upgrades disabled by the operator.
    Disabled,
    /// An installation layout that is not supported for in-app upgrades.
    Unsupported,
}

/// Party responsible for managing application upgrades.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ApplicationUpgradeOwnerValue {
    /// The application can manage its own upgrade.
    InApp,
    /// The operator or an external package manager owns upgrades.
    Operator,
}

/// Current update availability and installation eligibility.
#[derive(SimpleObject, Clone)]
pub struct ApplicationUpgradeStatusPayload {
    /// Running application version.
    pub current_version: String,
    /// Available application version, or null when no update notice exists.
    pub update_version: Option<String>,
    /// Available release tag, or null when no update notice exists.
    pub update_tag: Option<String>,
    /// Whether the current update notice offers a newer version.
    pub update_available: bool,
    /// Installation layout identified at startup.
    pub installation_kind: ApplicationInstallationKindValue,
    /// Party responsible for managing application upgrades.
    pub management_owner: ApplicationUpgradeOwnerValue,
    /// Whether this installation is eligible for an in-app upgrade.
    pub eligible: bool,
    /// Stable snake_case code explaining eligibility.
    pub eligibility_reason: String,
    /// In-memory application-upgrade job still running in this process, if any.
    pub active_run: Option<JobRunPayload>,
    /// Most recent persisted application-upgrade job, if any.
    pub latest_run: Option<JobRunPayload>,
}

/// The exact update notice accepted by `startApplicationUpgrade`.
#[derive(InputObject, Clone)]
pub struct StartApplicationUpgradeInput {
    /// Release tag displayed by the current update notice.
    pub expected_tag: String,
    /// Release version displayed by the current update notice.
    pub expected_version: String,
}

/// Durable job run accepted for an application upgrade.
#[derive(SimpleObject, Clone)]
pub struct ApplicationUpgradeStartPayload {
    /// The registered application-upgrade job.
    pub job_run: JobRunPayload,
}

/// Query and quota counters for one indexer.
#[derive(SimpleObject, Clone)]
pub struct IndexerQueryStatsPayload {
    /// ID of the indexer.
    pub indexer_id: ID,
    /// Configured indexer name.
    pub indexer_name: String,
    /// Queries during the trailing 24 hours.
    #[graphql(name = "queriesLast24H")]
    pub queries_last_24h: i32,
    /// Successful queries during the trailing 24 hours.
    #[graphql(name = "successfulLast24H")]
    pub successful_last_24h: i32,
    /// Failed queries during the trailing 24 hours.
    #[graphql(name = "failedLast24H")]
    pub failed_last_24h: i32,
    /// Releases grabbed through this indexer during the trailing 24 hours, counted by Scryer rather than reported by the provider.
    #[graphql(name = "grabsLast24H")]
    pub grabs_last_24h: i32,
    /// UTC time of the most recent query, or null when never queried.
    pub last_query_at: Option<DateTime<Utc>>,
    /// Every HTTP request Scryer has sent to this indexer in the current quota window, counted at the send site: pagination, retries, RSS sweeps, caps refreshes and failures included. Persisted, so it survives a restart.
    pub api_requests_today: i32,
    /// UTC time the current api_requests_today window opened, or null when the counter has never been persisted.
    pub api_requests_window_started_at: Option<DateTime<Utc>>,
    /// UTC time corrected Scryer-owned API request observation began. The first UTC day is partial.
    pub api_requests_observed_since: Option<DateTime<Utc>>,
    /// Current API request count, or null when not reported.
    pub api_current: Option<i32>,
    /// API request limit, or null when not reported.
    pub api_max: Option<i32>,
    /// Current grab count, or null when not reported.
    pub grab_current: Option<i32>,
    /// Grab limit, or null when not reported.
    pub grab_max: Option<i32>,
}

#[derive(SimpleObject, Clone)]
/// Row count for one table in a backup.
pub struct BackupRowCountPayload {
    /// Table name.
    pub table: String,
    /// Number of rows copied from the table.
    pub row_count: Long,
}

#[derive(SimpleObject, Clone)]
/// Metadata and lifecycle result for one backup file.
pub struct BackupInfoPayload {
    /// Backup filename.
    pub filename: String,
    /// Backup size in bytes.
    pub size_bytes: Long,
    /// Backup creation time in UTC.
    pub created_at: DateTime<Utc>,
    /// Backup format version.
    pub format_version: String,
    /// Database engine that produced the backup.
    pub source_engine: String,
    /// Source migration key, when recorded.
    pub source_migration_key: Option<String>,
    /// Whether the backup is encrypted.
    pub encrypted: bool,
    /// Counts of rows included by table.
    pub row_counts: Vec<BackupRowCountPayload>,
    /// Operation that created the backup.
    pub trigger: String,
    /// Backup lifecycle status.
    pub status: String,
    /// Failure detail, or null when the operation succeeded.
    pub error_message: Option<String>,
}

#[derive(InputObject)]
/// Password used to encrypt a new backup.
pub struct CreateBackupInput {
    /// Encryption password; it is not returned in backup metadata.
    pub password: String,
}

#[derive(InputObject)]
/// Backup filename to prepare for download.
pub struct PrepareBackupDownloadInput {
    /// Existing backup filename.
    pub filename: String,
}

#[derive(InputObject)]
/// Backup filename to remove.
pub struct DeleteBackupInput {
    /// Existing backup filename.
    pub filename: String,
}

#[derive(SimpleObject, Clone)]
/// Result of attempting to delete a backup file.
pub struct DeleteBackupPayload {
    /// Filename targeted by the deletion.
    pub filename: String,
    /// False when no backup file with that name existed.
    pub deleted: bool,
}

#[derive(SimpleObject, Clone)]
/// Result of completing initial application setup.
pub struct CompleteSetupPayload {
    /// Whether setup is now complete.
    pub completed: bool,
}

#[derive(SimpleObject, Clone)]
/// Accepted request to clear cached title images.
pub struct ClearTitleImageCachePayload {
    /// When the cache-clear request was accepted.
    pub requested_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
/// Instance-wide feature switches readable by any signed-in user.
pub struct InstanceFeaturesPayload {
    /// Whether the API explorer is enabled and the current user may access it.
    pub api_explorer_enabled: bool,
    /// Whether surfaces that are still being finished are shown on this instance.
    pub experimental_features_enabled: bool,
    /// Whether this instance sends its library context to the metadata gateway for personalized discovery.
    pub personalized_discovery_enabled: bool,
    /// Facets an administrator turned off for the whole instance.
    pub disabled_facets: Vec<MediaFacetValue>,
    /// Subsystems an administrator hid in the web app for the whole instance.
    pub hidden_subsystems: Vec<SubsystemValue>,
    /// Whether an administrator allows adult content on this instance. A user
    /// can opt in to adult titles only while this is true.
    pub adult_content_allowed: bool,
    /// Facets the current user can view, request into, add titles to or
    /// manage a library of.
    pub viewable_facets: Vec<MediaFacetValue>,
    /// Whether the host that runs Scryer turned transcoding off for this
    /// instance with `SCRYER_DISABLE_TRANSCODING`. Nothing saved in Scryer
    /// turns it back on.
    pub transcoding_disabled_by_environment: bool,
}

#[derive(SimpleObject, Clone)]
/// Current setup prerequisites and completion state.
pub struct SetupStatusPayload {
    /// Whether initial setup has been completed.
    pub setup_complete: bool,
    /// Whether at least one download client is configured.
    pub has_download_clients: bool,
    /// Whether at least one indexer is configured.
    pub has_indexers: bool,
}

#[derive(Enum, Copy, Clone, Debug, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What kind of storage a folder browser starting point is.
pub enum StorageLocationKindValue {
    /// A folder the device keeps for Scryer alone, which needs no permission.
    OwnFolder,
    /// The device's built-in shared storage.
    Internal,
    /// A volume attached to the device, such as a USB drive or a mounted share.
    Attached,
    /// A share on a file server that Scryer connects to itself.
    NetworkShare,
}

#[derive(SimpleObject, Clone)]
/// Directory entry returned while browsing a configured path.
pub struct DirectoryEntryPayload {
    /// Entry name.
    pub name: String,
    /// Entry path.
    pub path: String,
    /// Whether the entry is a directory rather than a file.
    pub is_directory: bool,
    /// What kind of storage this entry is, when it is one of the places the
    /// folder browser starts from on a device that names them; null for every
    /// other entry.
    pub storage_kind: Option<StorageLocationKindValue>,
    /// Bytes available on the entry's volume. Read only for an entry that has
    /// a storageKind; null for every other entry and when the volume cannot
    /// be inspected.
    pub available_bytes: Option<Long>,
    /// Total bytes on the entry's volume, null in the same cases as
    /// availableBytes.
    pub total_bytes: Option<Long>,
}

impl DirectoryEntryPayload {
    /// An ordinary entry: not a starting point, and no figures.
    pub fn entry(name: String, path: String, is_directory: bool) -> Self {
        Self {
            name,
            path,
            is_directory,
            storage_kind: None,
            available_bytes: None,
            total_bytes: None,
        }
    }
}
