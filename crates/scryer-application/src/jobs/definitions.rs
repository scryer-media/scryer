use chrono::{DateTime, FixedOffset, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::{Mutex, broadcast};
use tokio::time::{Duration, Sleep};

use crate::{LibraryScanSession, LibraryScanStatus};

const JOB_RUN_PUSH_INTERVAL: Duration = Duration::from_millis(500);

/// Default cadence of the lifecycle rule evaluator: Maintainerr's familiar
/// eight-hour rhythm. There is no clock-parity requirement, so this is a
/// default rather than a contract.
pub const LIFECYCLE_RULE_EVALUATION_INTERVAL_SECONDS: i64 = 8 * 3600;

/// Cadence of the lifecycle playback watcher, which reads what the media
/// servers are playing so rules that read watch progress can act while an
/// episode plays rather than after the next sweep.
pub const LIFECYCLE_PLAYBACK_WATCH_INTERVAL_SECONDS: i64 = 15 * 60;

/// Cadence of the media-server watch-signal sweep.
///
/// Six hours is chosen against what the data is for, not against how fast it
/// changes: signals feed grace-period lifecycle decisions measured in days,
/// so four sweeps a day is ample, and each sweep is a full read of every
/// participant's played set rather than a delta.
pub const MEDIA_SERVER_SIGNAL_SYNC_INTERVAL_SECONDS: i64 = 6 * 3600;

/// How often the list sweep looks for due subscriptions. Each subscription
/// keeps its own interval; this is only how often the job asks which are due.
pub const LIST_SYNC_INTERVAL_SECONDS: i64 = 15 * 60;

/// How long after startup the first list sweep waits, so a restart does not
/// stack list fetches on top of the startup scans.
pub const LIST_SYNC_INITIAL_DELAY_SECONDS: i64 = 5 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobCategory {
    Library,
    Acquisition,
    Maintenance,
    Subtitles,
    System,
}

impl JobCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Library => "library",
            Self::Acquisition => "acquisition",
            Self::Maintenance => "maintenance",
            Self::Subtitles => "subtitles",
            Self::System => "system",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobSection {
    Primary,
    Maintenance,
}

impl JobSection {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Maintenance => "maintenance",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobScheduleKind {
    Manual,
    Interval,
    StartupAndInterval,
    DailyAtTime,
    /// On a crontab expression; used by user-defined jobs.
    Cron,
    /// On chosen weekdays at a local time; used by user-defined jobs.
    WeeklyAtTime,
}

impl JobScheduleKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Interval => "interval",
            Self::StartupAndInterval => "startup_interval",
            Self::DailyAtTime => "daily_at_time",
            Self::Cron => "cron",
            Self::WeeklyAtTime => "weekly_at_time",
        }
    }
}

/// What decides when a built-in job runs. The numbers it needs travel beside it
/// in [`JobScheduleInfo`], so a client can word the schedule itself instead of
/// reading the description.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobScheduleBasis {
    /// Runs only when someone starts it.
    Manual,
    /// Every `interval_seconds`, inside `window` when there is one.
    FixedInterval,
    /// The scheduler paces each indexer, aiming at `interval_seconds`.
    IndexerPaced,
    /// On the interval in the subtitle settings.
    SubtitleSettings,
    /// Daily at the start time, and for the run length, in the OCR settings.
    OcrSettings,
    /// Daily at the time in the backup settings.
    BackupSettings,
    /// Once a day inside `window`.
    DailyWindow,
    /// As part of every RSS sync.
    RssSync,
    /// When the discovery evaluator asks for it, and at least every
    /// `interval_seconds`.
    DiscoveryEvaluator,
    /// On the interval in the overlay sync settings, inside `window`.
    OverlaySettings,
}

/// Whole hours of the day, in the host's local time, a job may run in. The end
/// hour is outside the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JobScheduleWindow {
    pub start_hour: u32,
    pub end_hour: u32,
}

/// Why a built-in job with work left to do is not running.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobWaitReason {
    /// Outside the nightly window.
    NightlyWindow,
    /// Library scans are running.
    LibraryScans,
    /// Nothing is pending.
    PendingWork,
    /// The last run failed; it is tried again in a minute.
    RetryAfterError,
    /// Repeated runs failed; it waits for the next window or new work.
    RepeatedErrors,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobTriggerSource {
    Manual,
    ScheduledStartup,
    ScheduledInterval,
    ScheduledDaily,
    SystemInternal,
    /// Started by a rule; the run's `trigger_ref_id` names the rule.
    Rule,
    /// Started by a quality profile; the run's `trigger_ref_id` names it.
    QualityProfile,
}

impl JobTriggerSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::ScheduledStartup => "scheduled_startup",
            Self::ScheduledInterval => "scheduled_interval",
            Self::ScheduledDaily => "scheduled_daily",
            Self::SystemInternal => "system_internal",
            Self::Rule => "rule",
            Self::QualityProfile => "quality_profile",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "manual" => Some(Self::Manual),
            "scheduled_startup" => Some(Self::ScheduledStartup),
            "scheduled_interval" => Some(Self::ScheduledInterval),
            "scheduled_daily" => Some(Self::ScheduledDaily),
            "system_internal" => Some(Self::SystemInternal),
            "rule" => Some(Self::Rule),
            "quality_profile" => Some(Self::QualityProfile),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobRunStatus {
    Queued,
    Discovering,
    Running,
    Completed,
    Warning,
    Failed,
    /// Stopped by its pause hook; resumes where it left off.
    Paused,
    /// Cancel was asked for; the job stops at its next safe point.
    Cancelling,
    /// Ended because it was cancelled.
    Cancelled,
}

impl JobRunStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Discovering => "discovering",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Warning => "warning",
            Self::Failed => "failed",
            Self::Paused => "paused",
            Self::Cancelling => "cancelling",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "queued" => Some(Self::Queued),
            "discovering" => Some(Self::Discovering),
            "running" => Some(Self::Running),
            "completed" => Some(Self::Completed),
            "warning" => Some(Self::Warning),
            "failed" => Some(Self::Failed),
            "paused" => Some(Self::Paused),
            "cancelling" => Some(Self::Cancelling),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Warning | Self::Failed | Self::Cancelled
        )
    }

    /// States set by a control (cancel or pause) rather than by the job. A
    /// job's own progress write does not move a run out of them; only the
    /// control that set them, or the run ending, does.
    pub fn is_control_held(self) -> bool {
        matches!(self, Self::Paused | Self::Cancelling)
    }

    /// Every status a run can be in before it ends.
    pub const ACTIVE: [Self; 5] = [
        Self::Queued,
        Self::Discovering,
        Self::Running,
        Self::Paused,
        Self::Cancelling,
    ];
}

/// Where a job run executes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobRunsOn {
    /// In the Scryer process itself.
    #[default]
    Scryer,
    /// On the named worker.
    Worker(String),
}

impl JobRunsOn {
    /// The worker name, or `None` for Scryer itself; the stored form.
    pub fn worker(&self) -> Option<&str> {
        match self {
            Self::Scryer => None,
            Self::Worker(name) => Some(name.as_str()),
        }
    }

    pub fn from_worker(worker: Option<String>) -> Self {
        worker.map_or(Self::Scryer, Self::Worker)
    }
}

/// What a run's `done` and `total` count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobProgressUnit {
    Items,
    Files,
    Titles,
    Bytes,
    Frames,
    /// Seconds of media time, such as the time an encode has written.
    Seconds,
}

impl JobProgressUnit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Items => "items",
            Self::Files => "files",
            Self::Titles => "titles",
            Self::Bytes => "bytes",
            Self::Frames => "frames",
            Self::Seconds => "seconds",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "items" => Some(Self::Items),
            "files" => Some(Self::Files),
            "titles" => Some(Self::Titles),
            "bytes" => Some(Self::Bytes),
            "frames" => Some(Self::Frames),
            "seconds" => Some(Self::Seconds),
            _ => None,
        }
    }
}

/// Progress every run can report in the same shape, so a client can draw it
/// without knowing the job. A job's own detail stays in `progress_json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct JobRunProgress {
    pub done: Option<i64>,
    pub total: Option<i64>,
    pub unit: Option<JobProgressUnit>,
    /// Units per second.
    pub rate: Option<f64>,
    pub estimated_finish_at: Option<DateTime<Utc>>,
    /// A stable code for the step the run is on, such as `DISCOVERING`.
    pub phase: Option<String>,
}

impl JobRunProgress {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

/// What a run acts on, in the subject columns runs already have.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobRunSubject {
    pub title_id: Option<String>,
    pub collection_id: Option<String>,
    pub episode_id: Option<String>,
    pub release_id: Option<String>,
    pub media_file_id: Option<String>,
}

/// The common fields of a run beyond its job, status and times.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct JobRunActivity {
    /// The rule or quality profile behind a `Rule` or `QualityProfile`
    /// trigger.
    pub trigger_ref_id: Option<String>,
    pub runs_on: JobRunsOn,
    pub subject: JobRunSubject,
    pub progress: JobRunProgress,
    /// Reason code of how the run ended, when the outcome has one.
    pub outcome_reason: Option<String>,
    /// The facts behind `outcome_reason`, stored in their own column.
    #[serde(default, skip)]
    pub outcome_facts: Vec<crate::RefusalFact>,
    /// Where a queued run stands in its lane and what it waits for, or why
    /// a held run is held. Kept in memory for active runs only; never
    /// stored.
    #[serde(default, skip)]
    pub queue: Option<JobRunQueueSlot>,
    /// How a run's source is read, for a run that reads one on a worker:
    /// from storage the worker maps, or over the link and why. Kept in
    /// memory for active runs only; never stored.
    #[serde(default, skip)]
    pub source_read: Option<JobRunSourceRead>,
    /// The transcode job a transcode run shows, so a client can tell the
    /// run from the job's waiting row and act on the job once the run has
    /// ended. Stored in its own column, and cleared when the job's row goes.
    #[serde(default, skip)]
    pub transcode_job_id: Option<String>,
}

/// Where a run's source is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobRunSourceMode {
    /// Over the link from Scryer.
    Link,
    /// From storage the worker maps.
    Mapped,
}

/// How a run's source is read, and the code of why the mapped source was
/// not used or stopped being used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobRunSourceRead {
    pub mode: JobRunSourceMode,
    pub fallback: Option<String>,
}

/// A queued or held run's place in its lane.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JobRunQueueSlot {
    /// 1 for the next run of the lane to start; `None` for a held run that
    /// is not waiting in order.
    pub position: Option<u32>,
    /// A stable code for what the run waits for.
    pub waiting_for: String,
    /// The facts behind the job's reason while it waits, for a run that
    /// shows a job with one.
    pub reason_facts: Vec<crate::RefusalFact>,
}

/// Which controls a run honours. Held in memory for active runs only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JobRunControls {
    pub cancellable: bool,
    pub pausable: bool,
}

/// A run's own work for pause, resume and the side of cancel that a token
/// cannot carry (a durable flag, a remote worker). Registered with the run.
#[async_trait::async_trait]
pub trait JobRunControlHooks: Send + Sync {
    /// Called once a cancel is accepted, after the run's token is cancelled.
    async fn cancel(&self) -> crate::AppResult<()> {
        Ok(())
    }
    /// Stop the work at its next safe point without ending the run.
    async fn pause(&self) -> crate::AppResult<()> {
        Err(crate::AppError::validation_refused(
            crate::error_reasons::jobs::RUN_NOT_PAUSABLE,
            "this run cannot be paused",
        ))
    }
    /// Continue work stopped by [`Self::pause`].
    async fn resume(&self) -> crate::AppResult<()> {
        Err(crate::AppError::validation_refused(
            crate::error_reasons::jobs::RUN_NOT_PAUSABLE,
            "this run cannot be paused",
        ))
    }
    /// Called once a resume has set the run's status back to running, for
    /// work that waits in a queue and shows its own status from there.
    async fn resumed(&self) {}
}

/// What the tracker holds for a registered run while it is active.
#[derive(Clone)]
pub(crate) struct JobRunControlEntry {
    pub(crate) owner_user_id: Option<String>,
    pub(crate) token: tokio_util::sync::CancellationToken,
    /// Set when a cancel was asked for through the run's controls, as
    /// opposed to its token being cancelled by a shutdown it inherits.
    pub(crate) cancel_requested: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) controls: JobRunControls,
    pub(crate) hooks: Option<Arc<dyn JobRunControlHooks>>,
}

impl JobRunControlEntry {
    /// Controls of a run that honours a cancel through its token alone.
    pub(crate) fn cancellable(
        owner_user_id: Option<String>,
        token: tokio_util::sync::CancellationToken,
    ) -> Self {
        Self {
            owner_user_id,
            token,
            cancel_requested: Arc::default(),
            controls: JobRunControls {
                cancellable: true,
                pausable: false,
            },
            hooks: None,
        }
    }

    pub(crate) fn is_cancel_requested(&self) -> bool {
        self.cancel_requested
            .load(std::sync::atomic::Ordering::Acquire)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobKey {
    LibraryScanMovies,
    LibraryScanSeries,
    LibraryScanAnime,
    BackgroundLibraryRefreshMovies,
    BackgroundLibraryRefreshSeries,
    BackgroundLibraryRefreshAnime,
    ProwlarrSync,
    RssSync,
    SubtitleSearch,
    /// The nightly OCR of image subtitles for files that waited for it.
    SubtitleOcrBacklog,
    PluginRegistryRefresh,
    Housekeeping,
    HealthChecks,
    AutoBackup,
    PendingReleaseProcessing,
    StagedNzbPrune,
    FullHashBackfill,
    DiscoverySync,
    ArtworkEncoding,
    TitleImageCacheRefresh,
    TitleDeletion,
    LibraryDeletion,
    TitleRename,
    MediaFileDeletion,
    MediaFileRescore,
    RecycleBinRestore,
    RecycleBinPurge,
    AcquisitionSearch,
    ReleaseGrab,
    ApplicationUpgrade,
    // Matches `as_str` and the stored `job_key`.
    #[serde(rename = "lifecycle_rule_evaluation")]
    LifecycleRuleEvaluation,
    MediaServerSignalSync,
    ListSync,
    LocationOperation,
    SourceImport,
    ExternalRuleImport,
    /// One import of a completed download into a library.
    DownloadImport,
    /// One pass of a queued manual import of a download's files.
    ManualImport,
    /// One background wanted walk that had scopes to search.
    WantedWalk,
    /// One library-wide pass of the poster overlay worker.
    PosterOverlayReconcile,
    /// One full reconciliation of media-server playback links.
    MediaServerPlaybackReconcile,
    /// One burst of background title hydration: from the first batch with
    /// work until the loop goes idle.
    TitleHydration,
    /// One backup restore attempt: checking an uploaded backup, or staging
    /// it to replace the instance's data at the next restart.
    BackupRestore,
    /// One interactive release search, for a title or a typed query.
    InteractiveReleaseSearch,
    /// One read of a Sonarr, Radarr or Prowlarr instance ahead of an import.
    ExternalImportWarmup,
    /// One transcode of one media file with one transcode profile, from the
    /// moment it is queued until it ends.
    Transcode,
    /// A user-defined scheduled script. Every one shares this key and is told
    /// apart by its operation type, `custom_job:<script id>`; it is never in
    /// [`ALL_JOB_KEYS`] because its definitions come from the scripts table.
    CustomJob,
}

/// Every job key [`JobKey::is_long_running`] is true for.
pub const LONG_RUNNING_JOB_KEYS: [JobKey; 14] = [
    JobKey::LibraryScanMovies,
    JobKey::LibraryScanSeries,
    JobKey::LibraryScanAnime,
    JobKey::Transcode,
    JobKey::LocationOperation,
    JobKey::TitleRename,
    JobKey::TitleDeletion,
    JobKey::LibraryDeletion,
    JobKey::MediaFileDeletion,
    JobKey::MediaFileRescore,
    JobKey::RecycleBinRestore,
    JobKey::RecycleBinPurge,
    JobKey::PosterOverlayReconcile,
    JobKey::ArtworkEncoding,
];

/// Operation-type prefix of a user-defined job's runs.
pub const CUSTOM_JOB_OPERATION_PREFIX: &str = "custom_job:";

/// Operation type of a run of the user-defined job backed by `script_id`.
pub fn custom_job_operation_type(script_id: &str) -> String {
    format!("{CUSTOM_JOB_OPERATION_PREFIX}{script_id}")
}

/// The script id behind a user-defined job run's operation type.
pub fn custom_job_id_from_operation_type(operation_type: &str) -> Option<&str> {
    operation_type
        .strip_prefix(CUSTOM_JOB_OPERATION_PREFIX)
        .filter(|id| !id.trim().is_empty())
}

impl JobKey {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LibraryScanMovies => "library_scan_movies",
            Self::LibraryScanSeries => "library_scan_series",
            Self::LibraryScanAnime => "library_scan_anime",
            Self::BackgroundLibraryRefreshMovies => "background_library_refresh_movies",
            Self::BackgroundLibraryRefreshSeries => "background_library_refresh_series",
            Self::BackgroundLibraryRefreshAnime => "background_library_refresh_anime",
            Self::ProwlarrSync => "prowlarr_sync",
            Self::RssSync => "rss_sync",
            Self::SubtitleSearch => "subtitle_search",
            Self::SubtitleOcrBacklog => "subtitle_ocr_backlog",
            Self::PluginRegistryRefresh => "plugin_registry_refresh",
            Self::Housekeeping => "housekeeping",
            Self::HealthChecks => "health_checks",
            Self::AutoBackup => "auto_backup",
            Self::PendingReleaseProcessing => "pending_release_processing",
            Self::StagedNzbPrune => "staged_nzb_prune",
            Self::FullHashBackfill => "full_hash_backfill",
            Self::DiscoverySync => "discovery_sync",
            Self::ArtworkEncoding => "artwork_encoding",
            Self::TitleImageCacheRefresh => "title_image_cache_refresh",
            Self::TitleDeletion => "title_deletion",
            Self::LibraryDeletion => "library_deletion",
            Self::TitleRename => "title_rename",
            Self::MediaFileRescore => "media_file_rescore",
            Self::MediaFileDeletion => "media_file_deletion",
            Self::RecycleBinRestore => "recycle_bin_restore",
            Self::RecycleBinPurge => "recycle_bin_purge",
            Self::AcquisitionSearch => "acquisition_search",
            Self::ReleaseGrab => "release_grab",
            Self::ApplicationUpgrade => "application_upgrade",
            Self::LifecycleRuleEvaluation => "lifecycle_rule_evaluation",
            Self::MediaServerSignalSync => "media_server_signal_sync",
            Self::ListSync => "list_sync",
            Self::LocationOperation => "location_operation",
            Self::CustomJob => "custom_job",
            Self::SourceImport => "source_import",
            Self::ExternalRuleImport => "external_rule_import",
            Self::DownloadImport => "download_import",
            Self::ManualImport => "manual_import",
            Self::WantedWalk => "wanted_walk",
            Self::PosterOverlayReconcile => "poster_overlay_reconcile",
            Self::MediaServerPlaybackReconcile => "media_server_playback_reconcile",
            Self::TitleHydration => "title_hydration",
            Self::BackupRestore => "backup_restore",
            Self::InteractiveReleaseSearch => "interactive_release_search",
            Self::ExternalImportWarmup => "external_import_warmup",
            Self::Transcode => "transcode",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "library_scan_movies" => Some(Self::LibraryScanMovies),
            "library_scan_series" => Some(Self::LibraryScanSeries),
            "library_scan_anime" => Some(Self::LibraryScanAnime),
            "background_library_refresh_movies" => Some(Self::BackgroundLibraryRefreshMovies),
            "background_library_refresh_series" => Some(Self::BackgroundLibraryRefreshSeries),
            "background_library_refresh_anime" => Some(Self::BackgroundLibraryRefreshAnime),
            "prowlarr_sync" => Some(Self::ProwlarrSync),
            "rss_sync" => Some(Self::RssSync),
            "subtitle_search" => Some(Self::SubtitleSearch),
            "subtitle_ocr_backlog" => Some(Self::SubtitleOcrBacklog),
            "plugin_registry_refresh" => Some(Self::PluginRegistryRefresh),
            "housekeeping" => Some(Self::Housekeeping),
            "health_checks" => Some(Self::HealthChecks),
            "auto_backup" => Some(Self::AutoBackup),
            "pending_release_processing" => Some(Self::PendingReleaseProcessing),
            "staged_nzb_prune" => Some(Self::StagedNzbPrune),
            "full_hash_backfill" => Some(Self::FullHashBackfill),
            "discovery_sync" => Some(Self::DiscoverySync),
            "artwork_encoding" => Some(Self::ArtworkEncoding),
            "title_image_cache_refresh" => Some(Self::TitleImageCacheRefresh),
            "title_deletion" => Some(Self::TitleDeletion),
            "library_deletion" => Some(Self::LibraryDeletion),
            "title_rename" => Some(Self::TitleRename),
            "media_file_rescore" => Some(Self::MediaFileRescore),
            "media_file_deletion" => Some(Self::MediaFileDeletion),
            "recycle_bin_restore" => Some(Self::RecycleBinRestore),
            "recycle_bin_purge" => Some(Self::RecycleBinPurge),
            "acquisition_search" => Some(Self::AcquisitionSearch),
            "release_grab" => Some(Self::ReleaseGrab),
            "application_upgrade" => Some(Self::ApplicationUpgrade),
            "lifecycle_rule_evaluation" => Some(Self::LifecycleRuleEvaluation),
            "media_server_signal_sync" => Some(Self::MediaServerSignalSync),
            "list_sync" => Some(Self::ListSync),
            "location_operation" => Some(Self::LocationOperation),
            "custom_job" => Some(Self::CustomJob),
            "source_import" => Some(Self::SourceImport),
            "external_rule_import" => Some(Self::ExternalRuleImport),
            "download_import" => Some(Self::DownloadImport),
            "manual_import" => Some(Self::ManualImport),
            "wanted_walk" => Some(Self::WantedWalk),
            "poster_overlay_reconcile" => Some(Self::PosterOverlayReconcile),
            "media_server_playback_reconcile" => Some(Self::MediaServerPlaybackReconcile),
            "title_hydration" => Some(Self::TitleHydration),
            "backup_restore" => Some(Self::BackupRestore),
            "interactive_release_search" => Some(Self::InteractiveReleaseSearch),
            "external_import_warmup" => Some(Self::ExternalImportWarmup),
            "transcode" => Some(Self::Transcode),
            _ => None,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::LibraryScanMovies => "Library Scan: Movies",
            Self::LibraryScanSeries => "Library Scan: Series",
            Self::LibraryScanAnime => "Library Scan: Anime",
            Self::BackgroundLibraryRefreshMovies => "Background Library Refresh: Movies",
            Self::BackgroundLibraryRefreshSeries => "Background Library Refresh: Series",
            Self::BackgroundLibraryRefreshAnime => "Background Library Refresh: Anime",
            Self::ProwlarrSync => "Prowlarr Sync",
            Self::RssSync => "RSS Sync",
            Self::SubtitleSearch => "Subtitle Search",
            Self::SubtitleOcrBacklog => "Image Subtitle OCR",
            Self::PluginRegistryRefresh => "Plugin Catalog Refresh",
            Self::Housekeeping => "Housekeeping",
            Self::HealthChecks => "Health Checks",
            Self::AutoBackup => "Automatic Backup",
            Self::PendingReleaseProcessing => "Pending Release Processing",
            Self::StagedNzbPrune => "Staged NZB Prune",
            Self::FullHashBackfill => "Full Hash Backfill",
            Self::DiscoverySync => "Discovery Sync",
            Self::ArtworkEncoding => "Artwork Encoding",
            Self::TitleImageCacheRefresh => "Title Image Cache Refresh",
            Self::TitleDeletion => "Title Deletion",
            Self::LibraryDeletion => "Library Deletion",
            Self::TitleRename => "Title Rename",
            Self::MediaFileRescore => "Refresh File Scores",
            Self::MediaFileDeletion => "Media File Deletion",
            Self::RecycleBinRestore => "Recycle Bin Restore",
            Self::RecycleBinPurge => "Recycle Bin Purge",
            Self::AcquisitionSearch => "Acquisition Search",
            Self::ReleaseGrab => "Release Grab",
            Self::ApplicationUpgrade => "Application Upgrade",
            Self::LifecycleRuleEvaluation => "Lifecycle Rule Evaluation",
            Self::MediaServerSignalSync => "Media Server Signal Sync",
            Self::ListSync => "List Sync",
            Self::LocationOperation => "Location Operation",
            Self::CustomJob => "Custom Job",
            Self::SourceImport => "Source Import",
            Self::ExternalRuleImport => "External Rule Import",
            Self::DownloadImport => "Download Import",
            Self::ManualImport => "Manual Import",
            Self::WantedWalk => "Wanted Walk",
            Self::PosterOverlayReconcile => "Poster Overlay Pass",
            Self::MediaServerPlaybackReconcile => "Media Server Playback Reconciliation",
            Self::TitleHydration => "Title Metadata Refresh",
            Self::BackupRestore => "Backup Restore",
            Self::InteractiveReleaseSearch => "Interactive Search",
            Self::ExternalImportWarmup => "Import Source Read",
            Self::Transcode => "Transcode",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::LibraryScanMovies => "Scan the movies library and import missing movie files.",
            Self::LibraryScanSeries => "Scan the series library and reconcile episodic files.",
            Self::LibraryScanAnime => "Scan the anime library and reconcile episodic files.",
            Self::BackgroundLibraryRefreshMovies => {
                "Lightweight movie library refresh for newly discovered folders or files."
            }
            Self::BackgroundLibraryRefreshSeries => {
                "Lightweight series refresh that discovers new folders and additive file changes."
            }
            Self::BackgroundLibraryRefreshAnime => {
                "Lightweight anime refresh that discovers new folders and additive file changes."
            }
            Self::ProwlarrSync => {
                "Sync enabled managed Prowlarr parents and reconcile child indexers."
            }
            Self::RssSync => "Fetch RSS feeds from enabled indexers and evaluate new releases.",
            Self::SubtitleSearch => "Search for missing subtitles for monitored media.",
            Self::SubtitleOcrBacklog => {
                "Make text subtitles from the image subtitle tracks of files that wait for OCR, one at a time, until the run length ends."
            }
            Self::PluginRegistryRefresh => "Refresh the installed plugin catalog metadata.",
            Self::Housekeeping => "Clean stale records and purge expired artifacts.",
            Self::HealthChecks => "Run configured system health checks.",
            Self::AutoBackup => {
                "Create a daily backup snapshot and keep the newest successful automatic backups."
            }
            Self::PendingReleaseProcessing => {
                "Compatibility job; pending releases are re-evaluated during RSS sync."
            }
            Self::StagedNzbPrune => "Prune expired staged NZB artifacts.",
            Self::FullHashBackfill => {
                "Slowly compute missing full-file content hashes so duplicate detection and move verification have something to compare."
            }
            Self::DiscoverySync => {
                "Evaluate local discovery freshness and refresh SMG discovery snapshots."
            }
            Self::ArtworkEncoding => {
                "Encode pending artwork overnight; Run now overrides the nightly window."
            }
            Self::TitleImageCacheRefresh => {
                "Refresh remote artwork URLs from SMG and rebuild locally processed title images."
            }
            Self::TitleDeletion => "Delete selected titles from the catalog.",
            Self::LibraryDeletion => {
                "Delete a library and remove its titles from the catalog, leaving files on disk."
            }
            Self::TitleRename => "Rename files for selected titles.",
            Self::MediaFileRescore => "Evaluate selected files under current scoring rules.",
            Self::MediaFileDeletion => "Delete a media file from disk and the catalog.",
            Self::RecycleBinRestore => "Restore a recycled file to its library.",
            Self::RecycleBinPurge => "Permanently delete selected recycled files.",
            Self::ReleaseGrab => {
                "Hand one operator-chosen release to a download client in the background."
            }
            Self::AcquisitionSearch => {
                "Interactive acquisition search over the selected wanted/upgrade scopes."
            }
            Self::ApplicationUpgrade => "Download, verify, and apply a signed application upgrade.",
            Self::LifecycleRuleEvaluation => {
                "Start and expire request leases on schedule. Each lifecycle rule evaluates on its own schedule; running this now evaluates every enabled rule and never executes an action."
            }
            Self::MediaServerSignalSync => {
                "Read played state for verified linked accounts on enabled media-server connections and store it as normalized watch signals."
            }
            Self::ListSync => {
                "Read due list subscriptions, then add, request, or record their titles according to each list's settings."
            }
            Self::LocationOperation => {
                "Move title content and catalog placement between roots or libraries."
            }
            Self::CustomJob => "Run a user-defined script on its own schedule.",
            Self::SourceImport => "Import selected indexers and download clients.",
            Self::ExternalRuleImport => {
                "Import Sonarr or Radarr custom formats, or Maintainerr rule groups, as disabled rules."
            }
            Self::DownloadImport => "Import a completed download into its library.",
            Self::ManualImport => "Import the files chosen in Manual Import.",
            Self::WantedWalk => "Search indexers for the wanted items that are due.",
            Self::PosterOverlayReconcile => {
                "Safety-net check. Bring every poster overlay up to date with its title and library."
            }
            Self::MediaServerPlaybackReconcile => {
                "Match library titles and episodes to their items on each media server."
            }
            Self::TitleHydration => "Fetch metadata for the titles that are due for it.",
            Self::BackupRestore => {
                "Check an uploaded backup, or stage it to replace this instance's data at the next restart."
            }
            Self::InteractiveReleaseSearch => {
                "Search indexers for releases of one title, or for a typed query."
            }
            Self::ExternalImportWarmup => {
                "Read titles and settings from Sonarr, Radarr or Prowlarr ahead of an import."
            }
            Self::Transcode => "Re-encode one media file with a transcode profile.",
        }
    }

    pub fn category(self) -> JobCategory {
        match self {
            Self::LibraryScanMovies
            | Self::LibraryScanSeries
            | Self::LibraryScanAnime
            | Self::BackgroundLibraryRefreshMovies
            | Self::BackgroundLibraryRefreshSeries
            | Self::BackgroundLibraryRefreshAnime => JobCategory::Library,
            Self::ProwlarrSync | Self::RssSync | Self::AcquisitionSearch | Self::ReleaseGrab => {
                JobCategory::Acquisition
            }
            Self::SubtitleSearch | Self::SubtitleOcrBacklog => JobCategory::Subtitles,
            Self::PluginRegistryRefresh
            | Self::HealthChecks
            | Self::AutoBackup
            | Self::ArtworkEncoding
            | Self::DiscoverySync
            | Self::TitleImageCacheRefresh
            | Self::TitleDeletion
            | Self::LibraryDeletion
            | Self::TitleRename
            | Self::MediaFileDeletion
            | Self::MediaFileRescore
            | Self::RecycleBinRestore
            | Self::RecycleBinPurge
            | Self::ApplicationUpgrade
            | Self::LocationOperation
            | Self::CustomJob
            | Self::SourceImport
            | Self::ExternalRuleImport
            | Self::BackupRestore
            | Self::ExternalImportWarmup => JobCategory::System,
            Self::Transcode => JobCategory::Library,
            Self::DownloadImport
            | Self::ManualImport
            | Self::PosterOverlayReconcile
            | Self::MediaServerPlaybackReconcile
            | Self::TitleHydration => JobCategory::Library,
            Self::WantedWalk | Self::InteractiveReleaseSearch => JobCategory::Acquisition,
            Self::Housekeeping
            | Self::PendingReleaseProcessing
            | Self::StagedNzbPrune
            | Self::FullHashBackfill
            | Self::LifecycleRuleEvaluation
            | Self::MediaServerSignalSync
            | Self::ListSync => JobCategory::Maintenance,
        }
    }

    pub fn section(self) -> JobSection {
        match self {
            Self::PendingReleaseProcessing | Self::StagedNzbPrune | Self::FullHashBackfill => {
                JobSection::Maintenance
            }
            _ => JobSection::Primary,
        }
    }

    pub fn schedule_kind(self) -> JobScheduleKind {
        match self {
            Self::BackgroundLibraryRefreshMovies
            | Self::BackgroundLibraryRefreshSeries
            | Self::BackgroundLibraryRefreshAnime => JobScheduleKind::StartupAndInterval,
            Self::ProwlarrSync
            | Self::RssSync
            | Self::SubtitleSearch
            | Self::PluginRegistryRefresh
            | Self::Housekeeping
            | Self::HealthChecks
            | Self::StagedNzbPrune
            | Self::FullHashBackfill
            | Self::LifecycleRuleEvaluation
            | Self::MediaServerSignalSync
            | Self::ListSync
            | Self::PosterOverlayReconcile => JobScheduleKind::Interval,
            Self::DiscoverySync => JobScheduleKind::StartupAndInterval,
            Self::AutoBackup | Self::ArtworkEncoding | Self::SubtitleOcrBacklog => {
                JobScheduleKind::DailyAtTime
            }
            Self::LibraryScanMovies
            | Self::LibraryScanSeries
            | Self::LibraryScanAnime
            | Self::TitleImageCacheRefresh
            | Self::TitleDeletion
            | Self::LibraryDeletion
            | Self::TitleRename
            | Self::MediaFileDeletion
            | Self::MediaFileRescore
            | Self::RecycleBinRestore
            | Self::RecycleBinPurge
            | Self::PendingReleaseProcessing
            | Self::AcquisitionSearch
            | Self::ReleaseGrab
            | Self::ApplicationUpgrade
            | Self::LocationOperation
            | Self::CustomJob
            | Self::SourceImport
            | Self::ExternalRuleImport
            | Self::DownloadImport
            | Self::ManualImport
            | Self::WantedWalk
            | Self::MediaServerPlaybackReconcile
            | Self::TitleHydration
            | Self::BackupRestore
            | Self::InteractiveReleaseSearch
            | Self::ExternalImportWarmup
            | Self::Transcode => JobScheduleKind::Manual,
        }
    }

    /// What decides when the job runs. `None` for a job that is not listed with
    /// a schedule: it is started by the work that needs it.
    pub fn schedule_basis(self) -> Option<JobScheduleBasis> {
        match self {
            Self::LibraryScanMovies
            | Self::LibraryScanSeries
            | Self::LibraryScanAnime
            | Self::TitleImageCacheRefresh => Some(JobScheduleBasis::Manual),
            Self::BackgroundLibraryRefreshMovies
            | Self::BackgroundLibraryRefreshSeries
            | Self::BackgroundLibraryRefreshAnime
            | Self::ProwlarrSync
            | Self::PluginRegistryRefresh
            | Self::Housekeeping
            | Self::HealthChecks
            | Self::StagedNzbPrune
            | Self::FullHashBackfill
            | Self::LifecycleRuleEvaluation
            | Self::MediaServerSignalSync
            | Self::ListSync => Some(JobScheduleBasis::FixedInterval),
            Self::RssSync => Some(JobScheduleBasis::IndexerPaced),
            Self::SubtitleSearch => Some(JobScheduleBasis::SubtitleSettings),
            Self::SubtitleOcrBacklog => Some(JobScheduleBasis::OcrSettings),
            Self::AutoBackup => Some(JobScheduleBasis::BackupSettings),
            Self::ArtworkEncoding => Some(JobScheduleBasis::DailyWindow),
            Self::PendingReleaseProcessing => Some(JobScheduleBasis::RssSync),
            Self::DiscoverySync => Some(JobScheduleBasis::DiscoveryEvaluator),
            Self::PosterOverlayReconcile => Some(JobScheduleBasis::OverlaySettings),
            Self::TitleDeletion
            | Self::LibraryDeletion
            | Self::TitleRename
            | Self::MediaFileDeletion
            | Self::MediaFileRescore
            | Self::RecycleBinRestore
            | Self::RecycleBinPurge
            | Self::AcquisitionSearch
            | Self::ReleaseGrab
            | Self::ApplicationUpgrade
            | Self::LocationOperation
            | Self::CustomJob
            | Self::SourceImport
            | Self::ExternalRuleImport
            | Self::DownloadImport
            | Self::ManualImport
            | Self::WantedWalk
            | Self::MediaServerPlaybackReconcile
            | Self::TitleHydration
            | Self::BackupRestore
            | Self::InteractiveReleaseSearch
            | Self::ExternalImportWarmup
            | Self::Transcode => None,
        }
    }

    /// The host-local hours a scheduled run is held to, when there are any.
    pub fn schedule_window(self) -> Option<JobScheduleWindow> {
        match self {
            Self::ArtworkEncoding | Self::PosterOverlayReconcile => {
                Some(crate::catalog::title_images::ARTWORK_WINDOW)
            }
            Self::FullHashBackfill => Some(crate::location::backfill::FULL_HASH_BACKFILL_WINDOW),
            Self::LibraryScanMovies
            | Self::LibraryScanSeries
            | Self::LibraryScanAnime
            | Self::TitleImageCacheRefresh
            | Self::BackgroundLibraryRefreshMovies
            | Self::BackgroundLibraryRefreshSeries
            | Self::BackgroundLibraryRefreshAnime
            | Self::ProwlarrSync
            | Self::PluginRegistryRefresh
            | Self::Housekeeping
            | Self::HealthChecks
            | Self::StagedNzbPrune
            | Self::LifecycleRuleEvaluation
            | Self::MediaServerSignalSync
            | Self::ListSync
            | Self::RssSync
            | Self::SubtitleSearch
            | Self::SubtitleOcrBacklog
            | Self::AutoBackup
            | Self::PendingReleaseProcessing
            | Self::DiscoverySync
            | Self::TitleDeletion
            | Self::LibraryDeletion
            | Self::TitleRename
            | Self::MediaFileDeletion
            | Self::MediaFileRescore
            | Self::RecycleBinRestore
            | Self::RecycleBinPurge
            | Self::AcquisitionSearch
            | Self::ReleaseGrab
            | Self::ApplicationUpgrade
            | Self::LocationOperation
            | Self::CustomJob
            | Self::SourceImport
            | Self::ExternalRuleImport
            | Self::DownloadImport
            | Self::ManualImport
            | Self::WantedWalk
            | Self::MediaServerPlaybackReconcile
            | Self::TitleHydration
            | Self::BackupRestore
            | Self::InteractiveReleaseSearch
            | Self::ExternalImportWarmup
            | Self::Transcode => None,
        }
    }

    pub fn schedule_description(self) -> &'static str {
        match self {
            Self::BackgroundLibraryRefreshMovies
            | Self::BackgroundLibraryRefreshSeries
            | Self::BackgroundLibraryRefreshAnime => "Every 2 hours",
            Self::ProwlarrSync => "Every 5 minutes",
            Self::RssSync => "Scheduler-paced per indexer (15-minute target)",
            Self::SubtitleSearch => "Based on subtitle settings interval",
            Self::SubtitleOcrBacklog => "Daily at the OCR start time, for the OCR run length",
            Self::PluginRegistryRefresh => "Every hour",
            Self::Housekeeping => "Every 24 hours",
            Self::HealthChecks => "Every 6 hours",
            Self::AutoBackup => "Daily at configured local time",
            Self::ArtworkEncoding => "Daily 03:00–09:00 host local time",
            Self::PendingReleaseProcessing => "Re-evaluated during RSS sync",
            Self::StagedNzbPrune => "Every hour",
            Self::FullHashBackfill => "Every 30 minutes, 02:00–06:00 host local time",
            Self::LifecycleRuleEvaluation => "Every 8 hours",
            Self::MediaServerSignalSync => "Every 6 hours",
            Self::ListSync => "Every 15 minutes",
            Self::DiscoverySync => "Dynamic discovery evaluator with daily backstop",
            Self::LibraryScanMovies
            | Self::LibraryScanSeries
            | Self::LibraryScanAnime
            | Self::TitleImageCacheRefresh
            | Self::TitleDeletion
            | Self::LibraryDeletion
            | Self::TitleRename
            | Self::MediaFileDeletion
            | Self::MediaFileRescore
            | Self::RecycleBinRestore
            | Self::RecycleBinPurge
            | Self::AcquisitionSearch
            | Self::ReleaseGrab
            | Self::ApplicationUpgrade
            | Self::LocationOperation => "Manual only",
            Self::CustomJob => "User-defined schedule",
            Self::SourceImport | Self::ExternalRuleImport => "Manual only",
            Self::DownloadImport => "When a download completes",
            Self::ManualImport => "When a manual import is queued",
            Self::WantedWalk => "On the wanted walk interval",
            Self::PosterOverlayReconcile => {
                "Based on overlay sync settings, 03:00–09:00 host local time"
            }
            Self::MediaServerPlaybackReconcile => "At startup and every 24 hours",
            Self::TitleHydration => "When titles are due for a metadata refresh",
            Self::BackupRestore => "When a backup is restored",
            Self::InteractiveReleaseSearch => "When someone searches interactively",
            Self::ExternalImportWarmup => {
                "When an import from Sonarr, Radarr or Prowlarr is prepared"
            }
            Self::Transcode => "When a transcode is queued",
        }
    }

    pub fn interval_seconds(self) -> Option<i64> {
        match self {
            Self::BackgroundLibraryRefreshMovies
            | Self::BackgroundLibraryRefreshSeries
            | Self::BackgroundLibraryRefreshAnime => Some(2 * 3600),
            Self::ProwlarrSync => Some(5 * 60),
            Self::RssSync => Some(15 * 60),
            Self::PluginRegistryRefresh => Some(3600),
            Self::Housekeeping => Some(24 * 3600),
            Self::HealthChecks => Some(6 * 3600),
            Self::StagedNzbPrune => Some(3600),
            Self::FullHashBackfill => Some(30 * 60),
            Self::LifecycleRuleEvaluation => Some(LIFECYCLE_RULE_EVALUATION_INTERVAL_SECONDS),
            Self::MediaServerSignalSync => Some(MEDIA_SERVER_SIGNAL_SYNC_INTERVAL_SECONDS),
            Self::ListSync => Some(LIST_SYNC_INTERVAL_SECONDS),
            Self::DiscoverySync => Some(24 * 3600),
            _ => None,
        }
    }

    pub fn initial_delay_seconds(self) -> Option<i64> {
        match self {
            Self::BackgroundLibraryRefreshMovies
            | Self::BackgroundLibraryRefreshSeries
            | Self::BackgroundLibraryRefreshAnime => None,
            Self::SubtitleSearch => Some(120),
            Self::HealthChecks => Some(30),
            Self::DiscoverySync => Some(30 * 60),
            Self::ListSync => Some(LIST_SYNC_INITIAL_DELAY_SECONDS),
            Self::FullHashBackfill => None,
            _ => None,
        }
    }

    pub fn manual_trigger_allowed(self) -> bool {
        !matches!(
            self,
            Self::AutoBackup
                | Self::TitleDeletion
                | Self::LibraryDeletion
                | Self::TitleRename
                | Self::MediaFileDeletion
                | Self::MediaFileRescore
                | Self::RecycleBinRestore
                | Self::RecycleBinPurge
                | Self::AcquisitionSearch
                | Self::ReleaseGrab
                | Self::ApplicationUpgrade
                | Self::LocationOperation
                | Self::SourceImport
                | Self::ExternalRuleImport
                | Self::DownloadImport
                | Self::ManualImport
                | Self::WantedWalk
                | Self::MediaServerPlaybackReconcile
                | Self::TitleHydration
                | Self::BackupRestore
                | Self::InteractiveReleaseSearch
                | Self::ExternalImportWarmup
                | Self::Transcode
        )
    }

    /// A routine pass of a background service. Such passes are frequent, so
    /// a history read can leave them out.
    pub fn is_service_pass(self) -> bool {
        matches!(
            self,
            Self::WantedWalk
                | Self::PosterOverlayReconcile
                | Self::MediaServerPlaybackReconcile
                | Self::TitleHydration
        )
    }

    /// Every job key that is a routine service pass.
    pub fn service_passes() -> impl Iterator<Item = JobKey> {
        [
            Self::WantedWalk,
            Self::PosterOverlayReconcile,
            Self::MediaServerPlaybackReconcile,
            Self::TitleHydration,
        ]
        .into_iter()
    }

    /// Work on the library that takes a while and that people wait for:
    /// scans, transcodes, moves and bulk changes. Activity shows these runs
    /// while they are active and keeps their failures until dismissed.
    pub fn is_long_running(self) -> bool {
        LONG_RUNNING_JOB_KEYS.contains(&self)
    }

    pub fn uses_library_scan_progress(self) -> bool {
        matches!(
            self,
            Self::LibraryScanMovies
                | Self::LibraryScanSeries
                | Self::LibraryScanAnime
                | Self::BackgroundLibraryRefreshMovies
                | Self::BackgroundLibraryRefreshSeries
                | Self::BackgroundLibraryRefreshAnime
        )
    }
}

pub const ALL_JOB_KEYS: [JobKey; 23] = [
    JobKey::LibraryScanMovies,
    JobKey::LibraryScanSeries,
    JobKey::LibraryScanAnime,
    JobKey::BackgroundLibraryRefreshMovies,
    JobKey::BackgroundLibraryRefreshSeries,
    JobKey::BackgroundLibraryRefreshAnime,
    JobKey::RssSync,
    JobKey::SubtitleSearch,
    JobKey::SubtitleOcrBacklog,
    JobKey::PluginRegistryRefresh,
    JobKey::Housekeeping,
    JobKey::HealthChecks,
    JobKey::AutoBackup,
    JobKey::PendingReleaseProcessing,
    JobKey::StagedNzbPrune,
    JobKey::FullHashBackfill,
    JobKey::DiscoverySync,
    JobKey::ArtworkEncoding,
    JobKey::TitleImageCacheRefresh,
    JobKey::LifecycleRuleEvaluation,
    JobKey::MediaServerSignalSync,
    JobKey::ListSync,
    JobKey::PosterOverlayReconcile,
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JobScheduleInfo {
    pub kind: JobScheduleKind,
    pub description: String,
    pub interval_seconds: Option<i64>,
    pub initial_delay_seconds: Option<i64>,
    /// `None` for a user-defined job, whose own schedule says when it runs.
    #[serde(default)]
    pub basis: Option<JobScheduleBasis>,
    #[serde(default)]
    pub window: Option<JobScheduleWindow>,
    /// The host's clock when the job was listed, for a schedule worded
    /// against it.
    #[serde(default)]
    pub host_clock: Option<DateTime<FixedOffset>>,
    pub next_run_at: Option<DateTime<Utc>>,
    /// When the scheduler last visited the job and found nothing to do, so
    /// recorded no run. Held in memory only; `None` after a restart.
    pub last_idle_check_at: Option<DateTime<Utc>>,
    /// Reason code when the job's stored schedule cannot be evaluated, so the
    /// job never runs on its schedule. `None` for a healthy schedule.
    #[serde(default)]
    pub error_reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JobDefinition {
    pub key: JobKey,
    /// The script behind a user-defined job; `None` for built-in jobs.
    pub custom_job_id: Option<String>,
    pub display_name: String,
    pub description: String,
    pub category: JobCategory,
    pub section: JobSection,
    pub manual_trigger_allowed: bool,
    pub uses_library_scan_progress: bool,
    /// Why the job is not running, when it is waiting for something.
    #[serde(default)]
    pub wait_reason: Option<JobWaitReason>,
    pub schedule: JobScheduleInfo,
}

impl JobDefinition {
    pub fn from_key(key: JobKey, next_run_at: Option<DateTime<Utc>>) -> Self {
        Self {
            key,
            custom_job_id: None,
            display_name: key.display_name().to_string(),
            description: key.description().to_string(),
            category: key.category(),
            section: key.section(),
            manual_trigger_allowed: key.manual_trigger_allowed(),
            uses_library_scan_progress: key.uses_library_scan_progress(),
            wait_reason: None,
            schedule: JobScheduleInfo {
                kind: key.schedule_kind(),
                description: key.schedule_description().to_string(),
                interval_seconds: key.interval_seconds(),
                initial_delay_seconds: key.initial_delay_seconds(),
                basis: key.schedule_basis(),
                window: key.schedule_window(),
                host_clock: None,
                next_run_at,
                last_idle_check_at: None,
                error_reason: None,
            },
        }
    }
}

pub fn all_job_definitions(next_runs: &HashMap<JobKey, DateTime<Utc>>) -> Vec<JobDefinition> {
    ALL_JOB_KEYS
        .iter()
        .copied()
        .map(|key| JobDefinition::from_key(key, next_runs.get(&key).copied()))
        .collect()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JobRunRecord {
    pub id: String,
    pub job_key: JobKey,
    pub operation_type: String,
    pub status: JobRunStatus,
    pub trigger_source: JobTriggerSource,
    pub actor_user_id: Option<String>,
    pub progress_json: Option<String>,
    pub summary_json: Option<String>,
    pub summary_text: Option<String>,
    pub error_text: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub activity: JobRunActivity,
}

/// Which runs a history read keeps. An empty list keeps every value of its
/// field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JobRunHistoryFilter {
    pub job_key: Option<JobKey>,
    pub statuses: Vec<JobRunStatus>,
    pub trigger_sources: Vec<JobTriggerSource>,
    /// Leave out routine service passes (see [`JobKey::is_service_pass`]),
    /// unless `job_key` names one.
    pub exclude_service_passes: bool,
}

impl JobRunHistoryFilter {
    /// Whether the read leaves service passes out.
    pub fn excludes_service_passes(&self) -> bool {
        self.exclude_service_passes && self.job_key.is_none()
    }

    pub fn matches(&self, run: &JobRunRecord) -> bool {
        self.job_key.is_none_or(|key| key == run.job_key)
            && !(self.excludes_service_passes() && run.job_key.is_service_pass())
            && (self.statuses.is_empty() || self.statuses.contains(&run.status))
            && (self.trigger_sources.is_empty()
                || self.trigger_sources.contains(&run.trigger_source))
    }
}

#[derive(Clone, Debug)]
pub struct JobRun {
    pub id: String,
    /// Internal operation metadata used to recover an interactive run's library scope.
    /// This is deliberately not exposed through the GraphQL payload.
    pub operation_type: String,
    /// Internal ownership metadata used to scope interactive job notifications.
    /// This is deliberately not exposed through the GraphQL payload.
    pub actor_user_id: Option<String>,
    pub job_key: JobKey,
    pub display_name: String,
    pub category: JobCategory,
    pub section: JobSection,
    pub status: JobRunStatus,
    pub trigger_source: JobTriggerSource,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub summary_json: Option<String>,
    pub summary_text: Option<String>,
    pub error_text: Option<String>,
    pub progress_json: Option<String>,
    pub library_scan_progress: Option<LibraryScanSession>,
    pub activity: JobRunActivity,
    /// Controls the run honours; set by the tracker from its registration.
    pub controls: JobRunControls,
}

impl JobRun {
    /// The script behind a user-defined job run; `None` for built-in jobs.
    pub fn custom_job_id(&self) -> Option<&str> {
        if self.job_key != JobKey::CustomJob {
            return None;
        }
        custom_job_id_from_operation_type(&self.operation_type)
    }

    pub fn from_record(
        record: &JobRunRecord,
        library_scan_progress: Option<LibraryScanSession>,
    ) -> Self {
        let status = if let Some(session) = library_scan_progress.as_ref() {
            match session.status {
                LibraryScanStatus::Discovering => JobRunStatus::Discovering,
                LibraryScanStatus::Running => JobRunStatus::Running,
                LibraryScanStatus::Completed => JobRunStatus::Completed,
                LibraryScanStatus::Canceled => JobRunStatus::Warning,
                LibraryScanStatus::Warning => JobRunStatus::Warning,
                LibraryScanStatus::Failed => JobRunStatus::Failed,
            }
        } else {
            record.status
        };

        Self {
            id: record.id.clone(),
            operation_type: record.operation_type.clone(),
            actor_user_id: record.actor_user_id.clone(),
            job_key: record.job_key,
            display_name: record.job_key.display_name().to_string(),
            category: record.job_key.category(),
            section: record.job_key.section(),
            status,
            trigger_source: record.trigger_source,
            started_at: record.started_at,
            completed_at: record.completed_at,
            summary_json: record.summary_json.clone(),
            summary_text: record.summary_text.clone(),
            error_text: record.error_text.clone(),
            // Conflict task progress is also its private recovery journal.
            // Generic Activity readers may lack access to its libraries; the
            // dedicated task query projects authorized counters and child IDs.
            progress_json: if record.operation_type == "pending_import_conflicts" {
                None
            } else {
                record.progress_json.clone()
            },
            library_scan_progress,
            activity: record.activity.clone(),
            controls: JobRunControls::default(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibraryProbeSignature {
    pub title_id: String,
    pub path: String,
    pub probe_signature_scheme: Option<String>,
    pub probe_signature_value: Option<String>,
    pub last_probed_at: Option<DateTime<Utc>>,
    pub last_changed_at: Option<DateTime<Utc>>,
}

#[derive(Default)]
struct JobRunTrackerState {
    active_runs: HashMap<String, JobRun>,
    next_run_at: HashMap<JobKey, DateTime<Utc>>,
    /// The last scheduler visit of each job that found nothing to do.
    idle_checks: HashMap<JobKey, DateTime<Utc>>,
    /// One more run asked for while a run of the job was active, with the
    /// user who asked. Taken when the last active run of that job ends.
    rerun_requests: HashMap<JobKey, scryer_domain::User>,
    /// Controls of each registered run, dropped when the run ends.
    controls: HashMap<String, JobRunControlEntry>,
}

#[derive(Clone)]
pub struct JobRunTracker {
    state: Arc<Mutex<JobRunTrackerState>>,
    broadcast: broadcast::Sender<JobRun>,
}

impl Default for JobRunTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl JobRunTracker {
    pub fn new() -> Self {
        let (broadcast, _) = broadcast::channel(256);
        Self {
            state: Arc::new(Mutex::new(JobRunTrackerState::default())),
            broadcast,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<JobRun> {
        let mut source = self.broadcast.subscribe();
        let (tx, rx) = broadcast::channel(256);

        tokio::spawn(async move {
            let mut ready = VecDeque::new();
            let mut pending_library_scan_runs: HashMap<String, JobRun> = HashMap::new();
            let mut flush_timer: Option<Pin<Box<Sleep>>> = None;
            let mut closed = false;

            loop {
                if let Some(run) = ready.pop_front() {
                    if tx.send(run).is_err() {
                        break;
                    }
                    continue;
                }

                if closed {
                    break;
                }

                if let Some(timer) = flush_timer.as_mut() {
                    tokio::select! {
                        recv_result = source.recv() => {
                            match recv_result {
                                Ok(run) => {
                                    if should_coalesce_job_run_event(&run) {
                                        pending_library_scan_runs.insert(run.id.clone(), run);
                                    } else {
                                        pending_library_scan_runs.remove(&run.id);
                                        ready.push_back(run);
                                    }
                                }
                                Err(broadcast::error::RecvError::Lagged(n)) => {
                                    tracing::debug!("job_run_events: receiver lagged, skipped {n} messages");
                                }
                                Err(broadcast::error::RecvError::Closed) => {
                                    flush_pending_job_run_events(&mut pending_library_scan_runs, &mut ready);
                                    flush_timer = None;
                                    closed = true;
                                }
                            }
                        }
                        _ = timer.as_mut() => {
                            flush_pending_job_run_events(&mut pending_library_scan_runs, &mut ready);
                            flush_timer = None;
                        }
                    }
                    continue;
                }

                match source.recv().await {
                    Ok(run) => {
                        if should_coalesce_job_run_event(&run) {
                            pending_library_scan_runs.insert(run.id.clone(), run);
                            flush_timer = Some(Box::pin(tokio::time::sleep(JOB_RUN_PUSH_INTERVAL)));
                        } else if tx.send(run).is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::debug!("job_run_events: receiver lagged, skipped {n} messages");
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });

        rx
    }

    pub async fn list_active(&self) -> Vec<JobRun> {
        let state = self.state.lock().await;
        let mut runs = state.active_runs.values().cloned().collect::<Vec<_>>();
        runs.sort_by_key(|run| run.started_at);
        runs
    }

    pub async fn has_active_job(&self, job_key: JobKey) -> bool {
        let state = self.state.lock().await;
        state.active_runs.values().any(|run| run.job_key == job_key)
    }

    /// Whether a run of `job_key` with exactly `operation_type` is active.
    /// Scheduled scripts share one job key and differ by operation type.
    pub async fn has_active_operation(&self, job_key: JobKey, operation_type: &str) -> bool {
        let state = self.state.lock().await;
        state
            .active_runs
            .values()
            .any(|run| run.job_key == job_key && run.operation_type == operation_type)
    }

    /// Whether the run `run_id` is active.
    pub async fn is_run_active(&self, run_id: &str) -> bool {
        self.state.lock().await.active_runs.contains_key(run_id)
    }

    pub async fn active_run_for_job(&self, job_key: JobKey) -> Option<JobRun> {
        let state = self.state.lock().await;
        state
            .active_runs
            .values()
            .find(|run| run.job_key == job_key)
            .cloned()
    }

    pub async fn all_next_runs(&self) -> HashMap<JobKey, DateTime<Utc>> {
        let state = self.state.lock().await;
        state.next_run_at.clone()
    }

    pub async fn upsert_active_run(&self, run: JobRun) {
        self.upsert_active_run_taking_rerun(run).await;
    }

    /// Record `run` like [`Self::upsert_active_run`]. When it ends the last
    /// active run of its job, also take that job's pending rerun request, in
    /// the same step, so a request made while the run was active is never
    /// left behind.
    pub async fn upsert_active_run_taking_rerun(
        &self,
        mut run: JobRun,
    ) -> Option<scryer_domain::User> {
        let rerun = {
            let mut state = self.state.lock().await;
            if run.status.is_terminal() {
                state.controls.remove(&run.id);
                state.active_runs.remove(&run.id);
                let still_active = state
                    .active_runs
                    .values()
                    .any(|active| active.job_key == run.job_key);
                if still_active {
                    None
                } else {
                    state.rerun_requests.remove(&run.job_key)
                }
            } else {
                let entry = state.controls.get(&run.id);
                run.controls = entry.map(|entry| entry.controls).unwrap_or_default();
                // A cancel asked for holds `Cancelling` over whatever the
                // work reports, the same rule as `set_control_status`.
                if entry.is_some_and(JobRunControlEntry::is_cancel_requested) {
                    run.status = JobRunStatus::Cancelling;
                }
                if let Some(existing) = state.active_runs.get(&run.id) {
                    // A pause or a cancel request holds until a control
                    // changes it or the run ends; the work's own updates
                    // still say "running".
                    if existing.status.is_control_held() && !run.status.is_control_held() {
                        run.status = existing.status;
                    }
                    if run.activity.progress.is_empty() {
                        run.activity.progress = existing.activity.progress.clone();
                    }
                }
                state.active_runs.insert(run.id.clone(), run.clone());
                None
            }
        };
        let _ = self.broadcast.send(run);
        rerun
    }

    /// Hold the controls of a run that is about to become active.
    pub(crate) async fn register_controls(&self, run_id: &str, entry: JobRunControlEntry) {
        let mut state = self.state.lock().await;
        state.controls.insert(run_id.to_string(), entry);
    }

    /// Enter a run's controls unless the run already has them. Returns
    /// whether they were entered.
    pub(crate) async fn reserve_controls(&self, run_id: &str, entry: JobRunControlEntry) -> bool {
        let mut state = self.state.lock().await;
        if state.controls.contains_key(run_id) {
            return false;
        }
        state.controls.insert(run_id.to_string(), entry);
        true
    }

    /// Forget a run's controls without ending it in the tracker.
    pub(crate) async fn release_controls(&self, run_id: &str) {
        let mut state = self.state.lock().await;
        state.controls.remove(run_id);
    }

    pub(crate) async fn control_entry(&self, run_id: &str) -> Option<JobRunControlEntry> {
        let state = self.state.lock().await;
        state.controls.get(run_id).cloned()
    }

    /// The status a job's own write of an active run should store: `status`,
    /// unless a control holds the run. A cancel asked for holds `Cancelling`,
    /// and a pause or cancel already in effect holds itself, the same rule as
    /// `set_control_status`. A terminal status is the run's end and passes.
    pub(crate) async fn status_for_job_write(
        &self,
        run_id: &str,
        status: JobRunStatus,
    ) -> JobRunStatus {
        if status.is_terminal() || status.is_control_held() {
            return status;
        }
        let state = self.state.lock().await;
        if state
            .controls
            .get(run_id)
            .is_some_and(JobRunControlEntry::is_cancel_requested)
        {
            return JobRunStatus::Cancelling;
        }
        match state.active_runs.get(run_id) {
            Some(existing) if existing.status.is_control_held() => existing.status,
            _ => status,
        }
    }

    /// The active run with this id, from memory.
    pub async fn active_run(&self, run_id: &str) -> Option<JobRun> {
        let state = self.state.lock().await;
        state.active_runs.get(run_id).cloned()
    }

    /// Move an active run to a status set by its controls (paused,
    /// cancelling, or back to running), and announce it. Once a cancel was
    /// asked for, nothing but `Cancelling` is written: the check and the write
    /// are one step under the tracker lock. Returns the run's status
    /// afterwards, or `None` when it is not active here.
    pub(crate) async fn set_control_status(
        &self,
        run_id: &str,
        status: JobRunStatus,
    ) -> Option<JobRunStatus> {
        let run = {
            let mut state = self.state.lock().await;
            let cancel_requested = state
                .controls
                .get(run_id)
                .is_some_and(JobRunControlEntry::is_cancel_requested);
            let run = state.active_runs.get_mut(run_id)?;
            let held_by_cancel = status != JobRunStatus::Cancelling
                && (cancel_requested || run.status == JobRunStatus::Cancelling);
            if held_by_cancel {
                return Some(run.status);
            }
            run.status = status;
            run.clone()
        };
        let _ = self.broadcast.send(run.clone());
        Some(run.status)
    }

    /// Change an active run's live activity and announce it when it changed.
    /// Returns false when no active run has this id.
    pub(crate) async fn update_activity(
        &self,
        run_id: &str,
        change: impl FnOnce(&mut JobRunActivity),
    ) -> bool {
        let run = {
            let mut state = self.state.lock().await;
            let Some(run) = state.active_runs.get_mut(run_id) else {
                return false;
            };
            let before = run.activity.clone();
            change(&mut run.activity);
            if run.activity == before {
                return true;
            }
            run.clone()
        };
        let _ = self.broadcast.send(run);
        true
    }

    /// Replace an active run's typed progress and announce it. Pushes are
    /// coalesced for subscribers like library-scan progress.
    pub(crate) async fn set_progress(&self, run_id: &str, progress: JobRunProgress) -> bool {
        let run = {
            let mut state = self.state.lock().await;
            let Some(run) = state.active_runs.get_mut(run_id) else {
                return false;
            };
            run.activity.progress = progress;
            run.clone()
        };
        let _ = self.broadcast.send(run);
        true
    }

    /// Ask for one more run of `job_key` once the active one ends. Returns
    /// false, recording nothing, when no run of the job is active. Requests
    /// made during one run collapse into a single rerun.
    pub async fn request_rerun_if_active(
        &self,
        job_key: JobKey,
        actor: &scryer_domain::User,
    ) -> bool {
        let mut state = self.state.lock().await;
        if !state.active_runs.values().any(|run| run.job_key == job_key) {
            return false;
        }
        state.rerun_requests.insert(job_key, actor.clone());
        true
    }

    pub async fn merge_library_scan_progress(&self, session: LibraryScanSession) {
        let maybe_run = {
            let mut state = self.state.lock().await;
            let Some(run) = state.active_runs.get_mut(&session.session_id) else {
                return;
            };
            run.library_scan_progress = Some(session.clone());
            let held = run.status.is_control_held().then_some(run.status);
            run.status = match session.status {
                LibraryScanStatus::Discovering => JobRunStatus::Discovering,
                LibraryScanStatus::Running => JobRunStatus::Running,
                LibraryScanStatus::Completed => JobRunStatus::Completed,
                LibraryScanStatus::Canceled => JobRunStatus::Warning,
                LibraryScanStatus::Warning => JobRunStatus::Warning,
                LibraryScanStatus::Failed => JobRunStatus::Failed,
            };
            if run.status.is_terminal() {
                run.completed_at = Some(session.updated_at);
            } else if let Some(held) = held {
                run.status = held;
            }
            run.clone()
        };
        let _ = self.broadcast.send(maybe_run);
    }

    pub async fn set_next_run_at(&self, job_key: JobKey, next_run_at: DateTime<Utc>) {
        let mut state = self.state.lock().await;
        state.next_run_at.insert(job_key, next_run_at);
        metrics::gauge!(
            crate::metrics_support::JOB_NEXT_RUN_TIMESTAMP_SECONDS,
            "job_key" => job_key.as_str()
        )
        .set(crate::metrics_support::unix_seconds(next_run_at));
    }

    pub async fn clear_next_run_at(&self, job_key: JobKey) {
        let mut state = self.state.lock().await;
        state.next_run_at.remove(&job_key);
        // Zero rather than a removed series: an unscheduled job stays visible
        // on the scrape, and `job_next_run == 0` is a condition PromQL can ask
        // about without absent-handling.
        metrics::gauge!(
            crate::metrics_support::JOB_NEXT_RUN_TIMESTAMP_SECONDS,
            "job_key" => job_key.as_str()
        )
        .set(0.0);
    }

    pub async fn next_run_at(&self, job_key: JobKey) -> Option<DateTime<Utc>> {
        let state = self.state.lock().await;
        state.next_run_at.get(&job_key).copied()
    }

    /// Remember that a scheduler visit of `job_key` found nothing to do.
    pub async fn record_idle_check(&self, job_key: JobKey, at: DateTime<Utc>) {
        let mut state = self.state.lock().await;
        state.idle_checks.insert(job_key, at);
    }

    pub async fn all_idle_checks(&self) -> HashMap<JobKey, DateTime<Utc>> {
        let state = self.state.lock().await;
        state.idle_checks.clone()
    }
}

fn should_coalesce_job_run_event(run: &JobRun) -> bool {
    (run.library_scan_progress.is_some() || !run.activity.progress.is_empty())
        && matches!(
            run.status,
            JobRunStatus::Discovering | JobRunStatus::Running
        )
}

fn flush_pending_job_run_events(
    pending_library_scan_runs: &mut HashMap<String, JobRun>,
    ready: &mut VecDeque<JobRun>,
) {
    if pending_library_scan_runs.is_empty() {
        return;
    }

    let mut pending = pending_library_scan_runs
        .drain()
        .map(|(_, run)| run)
        .collect::<Vec<_>>();
    pending.sort_by(|left, right| {
        left.started_at
            .cmp(&right.started_at)
            .then_with(|| left.id.cmp(&right.id))
    });
    ready.extend(pending);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LibraryScanMode, LibraryScanPhaseProgress, MediaFacet};

    #[test]
    fn background_library_refresh_definitions_advertise_two_hour_schedule() {
        let definition = JobDefinition::from_key(JobKey::BackgroundLibraryRefreshMovies, None);

        assert_eq!(definition.schedule.description, "Every 2 hours");
        assert_eq!(definition.schedule.initial_delay_seconds, None);
    }

    /// The sentence older clients show, worked out from the typed schedule, so
    /// the two cannot say different things.
    fn sentence(schedule: &JobScheduleInfo) -> String {
        let interval = match schedule.interval_seconds {
            Some(3600) => "Every hour".to_string(),
            Some(seconds) if seconds % 3600 == 0 => format!("Every {} hours", seconds / 3600),
            Some(seconds) => format!("Every {} minutes", seconds / 60),
            None => String::new(),
        };
        let window = schedule.window.map(|window| {
            format!(
                "{:02}:00–{:02}:00 host local time",
                window.start_hour, window.end_hour
            )
        });
        match (schedule.basis.expect("a listed job has a basis"), window) {
            (JobScheduleBasis::Manual, None) => "Manual only".to_string(),
            (JobScheduleBasis::FixedInterval, None) => interval,
            (JobScheduleBasis::FixedInterval, Some(window)) => format!("{interval}, {window}"),
            (JobScheduleBasis::IndexerPaced, None) => format!(
                "Scheduler-paced per indexer ({}-minute target)",
                schedule.interval_seconds.expect("a target") / 60
            ),
            (JobScheduleBasis::SubtitleSettings, None) => {
                "Based on subtitle settings interval".to_string()
            }
            (JobScheduleBasis::OcrSettings, None) => {
                "Daily at the OCR start time, for the OCR run length".to_string()
            }
            (JobScheduleBasis::BackupSettings, None) => {
                "Daily at configured local time".to_string()
            }
            (JobScheduleBasis::DailyWindow, Some(window)) => format!("Daily {window}"),
            (JobScheduleBasis::RssSync, None) => "Re-evaluated during RSS sync".to_string(),
            (JobScheduleBasis::DiscoveryEvaluator, None) => {
                "Dynamic discovery evaluator with daily backstop".to_string()
            }
            (JobScheduleBasis::OverlaySettings, Some(window)) => {
                format!("Based on overlay sync settings, {window}")
            }
            (basis, window) => panic!("{basis:?} does not go with window {window:?}"),
        }
    }

    #[test]
    fn every_listed_job_carries_the_schedule_its_sentence_describes() {
        for key in ALL_JOB_KEYS.into_iter().chain([JobKey::ProwlarrSync]) {
            let schedule = JobDefinition::from_key(key, None).schedule;
            assert_eq!(sentence(&schedule), schedule.description, "{key:?}");
        }
    }

    #[test]
    fn full_hash_backfill_has_no_artificial_startup_delay() {
        let definition = JobDefinition::from_key(JobKey::FullHashBackfill, None);

        assert_eq!(definition.schedule.interval_seconds, Some(30 * 60));
        assert_eq!(definition.schedule.initial_delay_seconds, None);
    }

    #[test]
    fn pending_release_processing_is_not_scheduled_separately_from_rss() {
        let definition = JobDefinition::from_key(JobKey::PendingReleaseProcessing, None);

        assert_eq!(definition.schedule.kind, JobScheduleKind::Manual);
        assert_eq!(definition.schedule.interval_seconds, None);
        assert_eq!(
            definition.schedule.description,
            "Re-evaluated during RSS sync"
        );
    }

    #[test]
    fn title_image_cache_refresh_is_registered_as_manual_system_job() {
        let definition = JobDefinition::from_key(JobKey::TitleImageCacheRefresh, None);

        assert_eq!(
            JobKey::TitleImageCacheRefresh.as_str(),
            "title_image_cache_refresh"
        );
        assert_eq!(
            JobKey::parse("title_image_cache_refresh"),
            Some(JobKey::TitleImageCacheRefresh)
        );
        assert!(ALL_JOB_KEYS.contains(&JobKey::TitleImageCacheRefresh));
        assert_eq!(definition.display_name, "Title Image Cache Refresh");
        assert_eq!(definition.category, JobCategory::System);
        assert_eq!(definition.schedule.kind, JobScheduleKind::Manual);
        assert_eq!(definition.schedule.description, "Manual only");
        assert!(definition.manual_trigger_allowed);
    }

    #[test]
    fn lifecycle_rule_evaluation_is_registered_as_a_recurring_maintenance_job() {
        let definition = JobDefinition::from_key(JobKey::LifecycleRuleEvaluation, None);

        assert_eq!(
            JobKey::LifecycleRuleEvaluation.as_str(),
            "lifecycle_rule_evaluation"
        );
        assert_eq!(
            JobKey::parse("lifecycle_rule_evaluation"),
            Some(JobKey::LifecycleRuleEvaluation)
        );
        assert!(
            ALL_JOB_KEYS.contains(&JobKey::LifecycleRuleEvaluation),
            "the evaluator has to appear in the system-jobs surface to be observable"
        );
        assert_eq!(definition.display_name, "Lifecycle Rule Evaluation");
        assert_eq!(definition.category, JobCategory::Maintenance);
        assert_eq!(definition.schedule.kind, JobScheduleKind::Interval);
        assert_eq!(definition.schedule.description, "Every 8 hours");
        assert_eq!(
            definition.schedule.interval_seconds,
            Some(LIFECYCLE_RULE_EVALUATION_INTERVAL_SECONDS)
        );
        assert_eq!(
            LIFECYCLE_RULE_EVALUATION_INTERVAL_SECONDS,
            8 * 3600,
            "the default evaluation cadence is eight hours"
        );
        assert!(
            definition.manual_trigger_allowed,
            "an operator must be able to run an evaluation on demand"
        );
    }

    #[test]
    fn media_server_signal_sync_is_registered_as_a_recurring_maintenance_job() {
        let definition = JobDefinition::from_key(JobKey::MediaServerSignalSync, None);

        assert_eq!(
            JobKey::MediaServerSignalSync.as_str(),
            "media_server_signal_sync"
        );
        assert_eq!(
            JobKey::parse("media_server_signal_sync"),
            Some(JobKey::MediaServerSignalSync)
        );
        assert!(
            ALL_JOB_KEYS.contains(&JobKey::MediaServerSignalSync),
            "the sweep has to appear in the system-jobs surface to be observable"
        );
        assert_eq!(definition.display_name, "Media Server Signal Sync");
        assert_eq!(definition.category, JobCategory::Maintenance);
        assert_eq!(definition.schedule.kind, JobScheduleKind::Interval);
        assert_eq!(definition.schedule.description, "Every 6 hours");
        assert_eq!(
            definition.schedule.interval_seconds,
            Some(MEDIA_SERVER_SIGNAL_SYNC_INTERVAL_SECONDS)
        );
        assert_eq!(MEDIA_SERVER_SIGNAL_SYNC_INTERVAL_SECONDS, 6 * 3600);
        assert!(
            definition.manual_trigger_allowed,
            "an operator must be able to refresh watch signals on demand"
        );
    }

    #[test]
    fn list_sync_is_registered_as_a_recurring_maintenance_job() {
        let definition = JobDefinition::from_key(JobKey::ListSync, None);

        assert_eq!(JobKey::ListSync.as_str(), "list_sync");
        assert_eq!(JobKey::parse("list_sync"), Some(JobKey::ListSync));
        assert!(ALL_JOB_KEYS.contains(&JobKey::ListSync));
        assert_eq!(definition.display_name, "List Sync");
        assert_eq!(definition.category, JobCategory::Maintenance);
        assert_eq!(definition.schedule.kind, JobScheduleKind::Interval);
        assert_eq!(definition.schedule.description, "Every 15 minutes");
        assert_eq!(
            definition.schedule.interval_seconds,
            Some(LIST_SYNC_INTERVAL_SECONDS)
        );
        assert_eq!(LIST_SYNC_INTERVAL_SECONDS, 15 * 60);
        assert_eq!(
            JobKey::ListSync.initial_delay_seconds(),
            Some(LIST_SYNC_INITIAL_DELAY_SECONDS)
        );
        assert!(
            definition.manual_trigger_allowed,
            "an operator must be able to sync lists on demand"
        );
    }

    #[tokio::test]
    async fn terminal_library_scan_merge_keeps_run_active_until_final_upsert() {
        let tracker = JobRunTracker::new();
        let now = Utc::now();
        let run = JobRun {
            activity: Default::default(),
            controls: Default::default(),
            id: "run-1".to_string(),
            operation_type: "background_library_refresh_series".to_string(),
            actor_user_id: None,
            job_key: JobKey::BackgroundLibraryRefreshSeries,
            display_name: JobKey::BackgroundLibraryRefreshSeries
                .display_name()
                .to_string(),
            category: JobCategory::Library,
            section: JobSection::Primary,
            status: JobRunStatus::Running,
            trigger_source: JobTriggerSource::ScheduledInterval,
            started_at: now,
            completed_at: None,
            summary_json: None,
            summary_text: None,
            error_text: None,
            progress_json: None,
            library_scan_progress: None,
        };
        tracker.upsert_active_run(run.clone()).await;

        tracker
            .merge_library_scan_progress(LibraryScanSession {
                session_id: run.id.clone(),
                facet: MediaFacet::Series,
                library_id: None,
                mode: LibraryScanMode::Additive,
                status: LibraryScanStatus::Completed,
                started_at: now,
                updated_at: now,
                found_titles: 1,
                title_match_total_known: true,
                metadata_total_known: true,
                file_total_known: true,
                title_match_progress: LibraryScanPhaseProgress {
                    total: 1,
                    completed: 1,
                    failed: 0,
                },
                metadata_progress: LibraryScanPhaseProgress {
                    total: 0,
                    completed: 0,
                    failed: 0,
                },
                file_progress: LibraryScanPhaseProgress {
                    total: 0,
                    completed: 0,
                    failed: 0,
                },
                summary: None,
                warning_message: None,
            })
            .await;

        let active_after_merge = tracker.list_active().await;
        assert_eq!(active_after_merge.len(), 1);
        assert_eq!(active_after_merge[0].status, JobRunStatus::Completed);

        tracker
            .upsert_active_run(active_after_merge[0].clone())
            .await;
        assert!(tracker.list_active().await.is_empty());
    }

    fn list_sync_run(id: &str, status: JobRunStatus) -> JobRun {
        let now = Utc::now();
        JobRun {
            activity: Default::default(),
            controls: Default::default(),
            id: id.to_string(),
            operation_type: JobKey::ListSync.as_str().to_string(),
            actor_user_id: None,
            job_key: JobKey::ListSync,
            display_name: JobKey::ListSync.display_name().to_string(),
            category: JobCategory::Maintenance,
            section: JobSection::Maintenance,
            status,
            trigger_source: JobTriggerSource::ScheduledInterval,
            started_at: now,
            completed_at: status.is_terminal().then_some(now),
            summary_json: None,
            summary_text: None,
            error_text: None,
            progress_json: None,
            library_scan_progress: None,
        }
    }

    #[tokio::test]
    async fn a_rerun_is_refused_when_no_run_of_the_job_is_active() {
        let tracker = JobRunTracker::new();
        let requester = scryer_domain::User::new_admin("requester");

        assert!(
            !tracker
                .request_rerun_if_active(JobKey::ListSync, &requester)
                .await
        );

        tracker
            .upsert_active_run(list_sync_run("run-1", JobRunStatus::Running))
            .await;
        let rerun = tracker
            .upsert_active_run_taking_rerun(list_sync_run("run-1", JobRunStatus::Completed))
            .await;
        assert!(rerun.is_none(), "a refused request leaves nothing behind");
    }

    #[tokio::test]
    async fn requests_during_a_run_collapse_into_one_rerun_taken_when_it_ends() {
        let tracker = JobRunTracker::new();
        let first = scryer_domain::User::new_admin("first-requester");
        let second = scryer_domain::User::new_admin("second-requester");
        tracker
            .upsert_active_run(list_sync_run("run-1", JobRunStatus::Running))
            .await;

        assert!(
            tracker
                .request_rerun_if_active(JobKey::ListSync, &first)
                .await
        );
        assert!(
            tracker
                .request_rerun_if_active(JobKey::ListSync, &second)
                .await
        );
        assert!(
            !tracker
                .request_rerun_if_active(JobKey::RssSync, &first)
                .await,
            "another job's run does not count"
        );

        let rerun = tracker
            .upsert_active_run_taking_rerun(list_sync_run("run-1", JobRunStatus::Failed))
            .await
            .expect("the run's end takes the request");
        assert_eq!(rerun.username, second.username);
        assert!(
            tracker
                .upsert_active_run_taking_rerun(list_sync_run("run-1", JobRunStatus::Completed))
                .await
                .is_none(),
            "the request is taken once"
        );
    }

    #[tokio::test]
    async fn a_rerun_waits_for_the_last_active_run_of_the_job() {
        let tracker = JobRunTracker::new();
        let requester = scryer_domain::User::new_admin("requester");
        tracker
            .upsert_active_run(list_sync_run("run-1", JobRunStatus::Running))
            .await;
        tracker
            .upsert_active_run(list_sync_run("run-2", JobRunStatus::Running))
            .await;
        assert!(
            tracker
                .request_rerun_if_active(JobKey::ListSync, &requester)
                .await
        );

        assert!(
            tracker
                .upsert_active_run_taking_rerun(list_sync_run("run-1", JobRunStatus::Completed))
                .await
                .is_none()
        );
        assert!(
            tracker
                .upsert_active_run_taking_rerun(list_sync_run("run-2", JobRunStatus::Completed))
                .await
                .is_some()
        );
    }

    /// One gauge series as seen by the local recorder: `(name, labels, value)`.
    type RecordedGauge = (String, Vec<(String, String)>, f64);

    /// Every gauge series the local recorder saw.
    fn recorded_gauges(snapshotter: &metrics_util::debugging::Snapshotter) -> Vec<RecordedGauge> {
        snapshotter
            .snapshot()
            .into_vec()
            .into_iter()
            .filter_map(|(key, _unit, _description, value)| match value {
                metrics_util::debugging::DebugValue::Gauge(gauge) => {
                    let key = key.key();
                    let labels = key
                        .labels()
                        .map(|label| (label.key().to_string(), label.value().to_string()))
                        .collect::<Vec<_>>();
                    Some((key.name().to_string(), labels, gauge.into_inner()))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn next_run_registry_publishes_the_job_freshness_gauge() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("current-thread runtime builds");
        let tracker = JobRunTracker::new();
        let next_run_at = DateTime::from_timestamp(1_700_000_000, 0).expect("timestamp in range");

        // Thread-local recorder, driven on the runtime's single thread, so the
        // assertion never depends on (or disturbs) a global recorder.
        let recorder = metrics_util::debugging::DebuggingRecorder::new();
        let snapshotter = recorder.snapshotter();
        let (after_set, after_clear) = metrics::with_local_recorder(&recorder, || {
            runtime.block_on(async {
                tracker.set_next_run_at(JobKey::RssSync, next_run_at).await;
                let after_set = recorded_gauges(&snapshotter);
                tracker.clear_next_run_at(JobKey::RssSync).await;
                (after_set, recorded_gauges(&snapshotter))
            })
        });

        let expected_labels = vec![("job_key".to_string(), "rss_sync".to_string())];
        assert_eq!(
            after_set,
            vec![(
                crate::metrics_support::JOB_NEXT_RUN_TIMESTAMP_SECONDS.to_string(),
                expected_labels.clone(),
                1_700_000_000.0,
            )]
        );
        assert_eq!(
            after_clear,
            vec![(
                crate::metrics_support::JOB_NEXT_RUN_TIMESTAMP_SECONDS.to_string(),
                expected_labels,
                0.0,
            )]
        );
    }
}
