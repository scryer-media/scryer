use super::{LibraryScanSummaryPayload, Long, MediaFacetValue};
use async_graphql::{
    ComplexObject, Context, Enum, ID, InputObject, Json, Result as GqlResult, SimpleObject,
};
use chrono::{DateTime, Utc};
use scryer_interface_core::{
    actor_from_ctx, app_from_ctx, loaders::loaders_from_ctx, to_gql_error,
};

/// Stable key identifying a scheduled or manually triggered job.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobKeyValue {
    /// Movie library scan.
    LibraryScanMovies,
    /// Series library scan.
    LibraryScanSeries,
    /// Anime library scan.
    LibraryScanAnime,
    /// Background movie library refresh.
    BackgroundLibraryRefreshMovies,
    /// Background series library refresh.
    BackgroundLibraryRefreshSeries,
    /// Background anime library refresh.
    BackgroundLibraryRefreshAnime,
    /// RSS synchronization.
    RssSync,
    /// Subtitle search.
    SubtitleSearch,
    /// The nightly OCR of image subtitles for files waiting for it.
    SubtitleOcrBacklog,
    /// Plugin registry refresh.
    PluginRegistryRefresh,
    /// Housekeeping work.
    Housekeeping,
    /// Health checks.
    HealthChecks,
    /// Automatic backup.
    AutoBackup,
    /// Prowlarr synchronization.
    ProwlarrSync,
    /// Pending-release processing.
    PendingReleaseProcessing,
    /// Staged NZB pruning.
    StagedNzbPrune,
    /// Background full-file content-hash backfill.
    FullHashBackfill,
    /// Discovery synchronization.
    DiscoverySync,
    /// Title-image cache refresh.
    TitleImageCacheRefresh,
    /// Scheduled background AVIF artwork encoding.
    ArtworkEncoding,
    /// Scheduled lifecycle rule evaluation.
    LifecycleRuleEvaluation,
    /// Scheduled media-server watch-signal synchronization.
    MediaServerSignalSync,
    /// Scheduled list-subscription synchronization.
    ListSync,
    /// Title deletion.
    TitleDeletion,
    /// Library deletion: the library and its titles' catalog records.
    LibraryDeletion,
    /// Title rename.
    TitleRename,
    /// Media-file deletion.
    MediaFileDeletion,
    /// On-demand file score refresh.
    MediaFileRescore,
    /// Recycle-bin restore.
    RecycleBinRestore,
    /// Recycle-bin purge.
    RecycleBinPurge,
    /// Acquisition search.
    AcquisitionSearch,
    /// One operator-chosen release handed to a download client.
    ReleaseGrab,
    /// Application upgrade.
    ApplicationUpgrade,
    /// Location operation: a root move, transfer, or other placement change.
    LocationOperation,
    /// Background import of selected indexers and download clients.
    SourceImport,
    /// Background import of rules from Sonarr, Radarr, or Maintainerr.
    ExternalRuleImport,
    /// One import of a completed download into a library.
    DownloadImport,
    /// One pass of a queued manual import of a download's files.
    ManualImport,
    /// One pass of the wanted walk that had items due for a search.
    WantedWalk,
    /// One pass that brings poster overlays up to date.
    PosterOverlayReconcile,
    /// One full match of library titles to media-server items.
    MediaServerPlaybackReconcile,
    /// One burst of background title metadata refresh, from its first batch
    /// until nothing is due.
    TitleHydration,
    /// One backup restore attempt: checking an uploaded backup, or staging it
    /// for the next restart.
    BackupRestore,
    /// One interactive release search, for a title or a typed query.
    InteractiveReleaseSearch,
    /// One read of a Sonarr, Radarr or Prowlarr instance ahead of an import.
    ExternalImportWarmup,
    /// One transcode of one media file with a transcode profile.
    Transcode,
    /// A user-defined scheduled script; each script is told apart by its
    /// `customJobId`.
    CustomJob,
}

/// Broad category assigned to a job.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobCategoryValue {
    /// Library work.
    Library,
    /// Acquisition work.
    Acquisition,
    /// Maintenance work.
    Maintenance,
    /// Subtitle work.
    Subtitles,
    /// System work.
    System,
}

/// Operational grouping assigned to a job.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobSectionValue {
    /// Primary operational jobs.
    Primary,
    /// Maintenance jobs.
    Maintenance,
}

/// Schedule rule used by a job definition.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobScheduleKindValue {
    /// Runs only when explicitly triggered.
    Manual,
    /// Repeats at a fixed interval.
    Interval,
    /// Runs at startup and then at a fixed interval.
    StartupAndInterval,
    /// Runs once per day at a configured local time.
    DailyAtTime,
    /// Runs on a five-field crontab expression in host-local time.
    Cron,
    /// Runs on chosen weekdays at a configured local time.
    WeeklyAtTime,
}

/// What decides when a built-in job runs. The numbers it needs are in the
/// other fields of the schedule.
#[derive(Enum, Copy, Clone, Debug, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobScheduleBasisValue {
    /// Runs only when someone starts it.
    Manual,
    /// Runs every `intervalSeconds`, inside `window` when there is one.
    FixedInterval,
    /// The scheduler paces each indexer, aiming at `intervalSeconds`.
    IndexerPaced,
    /// Runs on the interval in the subtitle settings.
    SubtitleSettings,
    /// Runs daily at the start time, and for the run length, in the OCR settings.
    OcrSettings,
    /// Runs daily at the time in the backup settings.
    BackupSettings,
    /// Runs daily inside `window`.
    DailyWindow,
    /// Runs as part of every RSS sync.
    RssSync,
    /// Runs when the discovery evaluator asks for it, and at least every
    /// `intervalSeconds`.
    DiscoveryEvaluator,
    /// Runs on the interval in the overlay sync settings, inside `window`.
    OverlaySettings,
}

/// Why a built-in job is waiting instead of running.
#[derive(Enum, Copy, Clone, Debug, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobWaitReasonValue {
    /// Waiting for the nightly window to open.
    NightlyWindow,
    /// Waiting for library scans to finish.
    LibraryScans,
    /// Waiting for work to become pending.
    PendingWork,
    /// Waiting a minute to try again after an error.
    RetryAfterError,
    /// Waiting for the next window or new work after repeated errors.
    RepeatedErrors,
}

/// Source that started a job run.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobTriggerSourceValue {
    /// Started by an explicit user or API action.
    Manual,
    /// Started by scheduled application startup.
    ScheduledStartup,
    /// Started by an interval schedule.
    ScheduledInterval,
    /// Started by a daily schedule.
    ScheduledDaily,
    /// Started internally by the system.
    SystemInternal,
    /// Started by a rule; `triggerRefId` names the rule.
    Rule,
    /// Started by a quality profile; `triggerRefId` names the profile.
    QualityProfile,
}

/// Lifecycle state of a job run.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobRunStatusValue {
    /// Run accepted but not started.
    Queued,
    /// Run is discovering work.
    Discovering,
    /// Run is executing work.
    Running,
    /// Run completed successfully.
    Completed,
    /// Run completed with non-fatal issues.
    Warning,
    /// Run failed.
    Failed,
    /// Run is paused and can be resumed.
    Paused,
    /// Cancel was asked for; the run stops at its next safe point.
    Cancelling,
    /// Run ended because it was cancelled.
    Cancelled,
}

/// What a run's progress counts.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobProgressUnitValue {
    /// Generic work items.
    Items,
    /// Files.
    Files,
    /// Titles.
    Titles,
    /// Bytes.
    Bytes,
    /// Video frames.
    Frames,
    /// Seconds of media time.
    Seconds,
}

/// Progress every run reports in the same shape. Each field is null when the
/// run does not report it.
#[derive(SimpleObject, Clone)]
pub struct JobRunProgressPayload {
    /// Units done so far.
    pub done: Option<Long>,
    /// Units in all, when known.
    pub total: Option<Long>,
    /// What `done` and `total` count.
    pub unit: Option<JobProgressUnitValue>,
    /// Units per second.
    pub rate: Option<f64>,
    /// UTC time the run is expected to finish.
    pub estimated_finish_at: Option<DateTime<Utc>>,
    /// Stable code for the step the run is on.
    pub phase: Option<String>,
}

/// A waiting or held run's place in its lane.
#[derive(SimpleObject, Clone)]
pub struct JobRunQueuePayload {
    /// 1 for the next run of the lane to start; null for a held run that is
    /// not waiting in order.
    pub position: Option<i32>,
    /// Stable code for what the run waits for.
    pub waiting_for: String,
    /// The facts behind the reason of the transcode job the run shows while
    /// it waits, such as `retryAt`; empty for any other run.
    pub reason_facts: Vec<TranscodeJobFactPayload>,
}

/// One fact behind a transcode job's reason code.
#[derive(SimpleObject, Clone)]
#[graphql(name = "TranscodeJobFact")]
pub struct TranscodeJobFactPayload {
    /// Stable fact name, such as `guard`, `passEnd` or `maxRuns`.
    pub key: String,
    /// The value, when the fact holds one.
    pub value: Option<String>,
    /// The values, when the fact holds a list; empty otherwise.
    pub values: Vec<String>,
}

impl From<scryer_application::RefusalFact> for TranscodeJobFactPayload {
    fn from(fact: scryer_application::RefusalFact) -> Self {
        let (value, values) = match fact.value {
            scryer_application::RefusalFactValue::Text(value) => (Some(value), Vec::new()),
            scryer_application::RefusalFactValue::List(values) => (None, values),
        };
        Self {
            key: fact.key.to_string(),
            value,
            values,
        }
    }
}

/// Where a transcode run's source is read from.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum JobRunSourceModeValue {
    /// Over the link from Scryer.
    Link,
    /// From storage the worker's host maps.
    Mapped,
}

/// How a transcode run reads its source.
#[derive(SimpleObject, Clone)]
pub struct JobRunSourceReadPayload {
    /// Where the source is read from.
    pub mode: JobRunSourceModeValue,
    /// Stable code for why the mapped source was not used or stopped being
    /// used, or null.
    pub fallback: Option<String>,
}

/// A background loop that runs for as long as Scryer does.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ServiceKeyValue {
    /// Searches indexers for wanted items that are due.
    WantedWalk,
    /// Fetches metadata for titles that need it.
    TitleHydration,
    /// Keeps poster overlays up to date.
    PosterOverlays,
    /// Matches library titles to media-server items.
    MediaServerPlayback,
    /// Polls the download clients for queue and history.
    DownloadQueue,
    /// Keeps the realtime bridge to a primary Weaver client.
    WeaverBridge,
    /// Starts the built-in scheduled jobs when they are due.
    JobScheduler,
    /// Starts the background library refreshes when they are due.
    LibraryRefresh,
    /// Starts artwork encoding in its nightly window.
    ArtworkSchedule,
    /// Starts the full-hash backfill in its window.
    FullHashBackfill,
    /// Starts the subtitle search when it is due.
    SubtitleSchedule,
    /// Starts the automatic backup when it is due.
    AutoBackupSchedule,
    /// Starts the nightly image subtitle OCR when it is due.
    SubtitleOcrSchedule,
    /// Starts scheduled user scripts.
    CustomJobSchedule,
    /// Runs queued manual imports.
    ManualImports,
    /// Runs queued removals from download clients.
    DownloadDeletes,
    /// Delivers notifications for new events.
    Notifications,
    /// Keeps the navigation badge counts current.
    NavigationBadges,
    /// Samples free space on the library roots.
    StorageCapacity,
    /// Checks playback for lifecycle rules.
    LifecyclePlaybackWatch,
    /// Watches the async runtime and the database pool.
    RuntimeHealth,
    /// Saves image sources and trims the image cache.
    ImageCache,
}

/// What a background service is doing.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ServiceStateValue {
    /// Nothing to do until its next wake or a signal.
    Idle,
    /// Working on a pass.
    Working,
    /// Has work but is held back until its next wake.
    Waiting,
    /// Its last attempt failed; it retries at its next wake.
    Failing,
}

/// The current state of one background service. Held in memory, so it starts
/// over when Scryer restarts.
#[derive(SimpleObject, Clone)]
pub struct ServiceStatusPayload {
    /// Which service.
    pub key: ServiceKeyValue,
    /// What it is doing.
    pub state: ServiceStateValue,
    /// UTC time it last did work, or null when it has not since Scryer started.
    pub last_activity_at: Option<DateTime<Utc>>,
    /// UTC time it next wakes on its own, or null when only a signal wakes it.
    pub next_wake_at: Option<DateTime<Utc>>,
    /// The error of its last attempt while it is failing, or null.
    pub last_error: Option<String>,
    /// ID of the job run of the pass it is working on, or null when the pass
    /// records no run.
    pub active_run_id: Option<ID>,
}

/// Where a run executes.
#[derive(SimpleObject, Clone)]
pub struct JobRunsOnPayload {
    /// Name of the worker the run executes on, or null when it runs in Scryer
    /// itself.
    pub worker: Option<String>,
}

/// Controls a run honours, so a client offers only what will work.
#[derive(SimpleObject, Clone)]
pub struct JobRunControlsPayload {
    /// Whether `cancelJobRun` can stop the run.
    pub cancellable: bool,
    /// Whether `pauseJobRun` and `resumeJobRun` apply to the run.
    pub pausable: bool,
}

/// Which runs a page of job-run history keeps. An omitted or empty field
/// keeps every value.
#[derive(InputObject, Clone, Default)]
pub struct JobRunHistoryFilterInput {
    /// Only runs of this job.
    pub job_key: Option<JobKeyValue>,
    /// Only runs in one of these states.
    pub statuses: Option<Vec<JobRunStatusValue>>,
    /// Only runs started by one of these sources.
    pub trigger_sources: Option<Vec<JobTriggerSourceValue>>,
    /// Leave out routine passes of background services (runs whose
    /// `servicePass` is true), unless `jobKey` names one. Omitted keeps them.
    pub exclude_service_passes: Option<bool>,
}

/// The last run of the previous page; the next page holds the runs that
/// started before it.
#[derive(InputObject, Clone)]
pub struct JobRunCursorInput {
    /// UTC start time of the last run of the previous page.
    pub started_at: DateTime<Utc>,
    /// ID of the last run of the previous page.
    pub id: ID,
}

/// Mode used by a library scan.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum LibraryScanModeValue {
    /// Reconcile the full library.
    Full,
    /// Add newly discovered content without a full reconciliation.
    Additive,
    /// The stored mode is one this version does not know.
    Unknown,
}

/// Lifecycle state of a library scan.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum LibraryScanStatusValue {
    /// Scan is discovering files or titles.
    Discovering,
    /// Scan is processing discovered work.
    Running,
    /// Scan completed successfully.
    Completed,
    /// Scan was canceled.
    Canceled,
    /// Scan completed with non-fatal issues.
    Warning,
    /// Scan failed.
    Failed,
    /// Scan ended, and its stored outcome is one this version does not know.
    Unknown,
}

/// Counts for one phase of a library scan.
#[derive(SimpleObject, Clone)]
pub struct LibraryScanPhaseProgressPayload {
    /// Total units in this phase; zero is valid when no work was found.
    pub total: i32,
    /// Units completed so far.
    pub completed: i32,
    /// Units that failed in this phase.
    pub failed: i32,
}

/// Progress snapshot for one library scan.
#[derive(SimpleObject, Clone)]
pub struct LibraryScanProgressPayload {
    /// ID of the scan session.
    pub session_id: ID,
    /// Media facet being scanned.
    pub facet: MediaFacetValue,
    /// ID of the library being scanned, or null for all libraries in the facet.
    pub library_id: Option<ID>,
    /// Scan mode.
    pub mode: LibraryScanModeValue,
    /// Current scan status.
    pub status: LibraryScanStatusValue,
    /// UTC time when the scan started.
    pub started_at: DateTime<Utc>,
    /// UTC time when the progress snapshot was updated.
    pub updated_at: DateTime<Utc>,
    /// Number of titles found so far.
    pub found_titles: i32,
    /// Whether the total title-match count is known.
    pub title_match_total_known: bool,
    /// Title matching progress counts.
    pub title_match_progress: LibraryScanPhaseProgressPayload,
    /// Whether the total hydration count is known.
    pub hydration_total_known: bool,
    /// Metadata hydration progress counts.
    pub hydration_progress: LibraryScanPhaseProgressPayload,
    /// Whether the total media-analysis count is known.
    pub media_analysis_total_known: bool,
    /// Media-analysis progress counts.
    pub media_analysis_progress: LibraryScanPhaseProgressPayload,
    /// Final scan summary, or null until a summary is available.
    pub summary: Option<LibraryScanSummaryPayload>,
}

/// Hours of the day a scheduled job is held to, in the host's local time.
#[derive(SimpleObject, Clone, Debug, Eq, PartialEq)]
pub struct JobScheduleWindowPayload {
    /// Host-local time the window opens, as 24-hour `HH:MM`.
    pub start_time_local: String,
    /// Host-local time the window closes, as 24-hour `HH:MM`.
    pub end_time_local: String,
}

/// The host's clock when a job was listed.
#[derive(SimpleObject, Clone, Debug, Eq, PartialEq)]
pub struct JobHostClockPayload {
    /// The time on the host as a UTC timestamp.
    pub now: DateTime<Utc>,
    /// Minutes the host's local time is ahead of UTC; negative when behind.
    pub utc_offset_minutes: i32,
}

/// Schedule details for a job definition.
#[derive(SimpleObject, Clone)]
pub struct JobScheduleInfoPayload {
    /// Schedule kind.
    pub kind: JobScheduleKindValue,
    /// Human-readable schedule description.
    pub description: String,
    /// Repeat interval in seconds, or null for non-interval schedules.
    pub interval_seconds: Option<i32>,
    /// Initial delay in seconds, or null when not applicable.
    pub initial_delay_seconds: Option<i32>,
    /// What decides when a built-in job runs, or null for a user-defined job,
    /// whose own schedule says so.
    pub basis: Option<JobScheduleBasisValue>,
    /// Host-local hours scheduled runs are held to, or null when they may
    /// start at any hour.
    pub window: Option<JobScheduleWindowPayload>,
    /// The host's clock, or null when the schedule is not worded against it.
    pub host_clock: Option<JobHostClockPayload>,
    /// Next scheduled run as a UTC timestamp, or null when no run is scheduled.
    pub next_run_at: Option<DateTime<Utc>>,
    /// UTC time the scheduler last visited the job and found nothing to do, so
    /// recorded no run. Null when no such visit happened since the server
    /// started.
    pub last_idle_check_at: Option<DateTime<Utc>>,
    /// Reason code when the stored schedule cannot be evaluated, so the job
    /// never runs on its schedule: `SCRIPTS_SCHEDULE_INVALID`. Null for a
    /// healthy schedule.
    pub error_reason: Option<String>,
}

/// Metadata describing a configured job.
#[derive(SimpleObject, Clone)]
pub struct JobDefinitionPayload {
    /// Stable job key.
    pub key: JobKeyValue,
    /// ID of the scheduled script behind a `CUSTOM_JOB` definition, or null
    /// for built-in jobs.
    pub custom_job_id: Option<ID>,
    /// Display name of the job.
    pub display_name: String,
    /// Human-readable job description.
    pub description: String,
    /// Broad job category.
    pub category: JobCategoryValue,
    /// Job section.
    pub section: JobSectionValue,
    /// Whether an explicit trigger is allowed.
    pub manual_trigger_allowed: bool,
    /// Whether the run reports library-scan progress.
    pub uses_library_scan_progress: bool,
    /// Why the job is waiting instead of running, or null when it is running or
    /// does not report it.
    pub wait_reason: Option<JobWaitReasonValue>,
    /// Configured schedule details.
    pub schedule: JobScheduleInfoPayload,
}

/// Current status and progress of one job run.
#[derive(SimpleObject, Clone)]
#[graphql(complex)]
pub struct JobRunPayload {
    /// ID of the job run.
    pub id: ID,
    /// Stable key of the job being run.
    pub job_key: JobKeyValue,
    /// ID of the scheduled script a `CUSTOM_JOB` run executes, or null for
    /// built-in jobs.
    pub custom_job_id: Option<ID>,
    /// Display name of the job.
    pub display_name: String,
    /// Broad job category.
    pub category: JobCategoryValue,
    /// Job section.
    pub section: JobSectionValue,
    /// Current run status.
    pub status: JobRunStatusValue,
    /// Source that started the run.
    pub trigger_source: JobTriggerSourceValue,
    /// UTC time when the run started.
    pub started_at: DateTime<Utc>,
    /// UTC completion time, or null while the run is active.
    pub completed_at: Option<DateTime<Utc>>,
    /// Structured result summary, or null before completion or when unavailable.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub summary_json: Option<Json<serde_json::Value>>,
    /// Human-readable result summary, or null when unavailable.
    pub summary_text: Option<String>,
    /// Failure detail, or null when the run has not failed.
    pub error_text: Option<String>,
    /// Structured progress data, or null when the job does not expose it.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub progress_json: Option<Json<serde_json::Value>>,
    /// Library-scan progress, or null for jobs without scan progress.
    pub library_scan_progress: Option<LibraryScanProgressPayload>,
    /// ID of the rule or quality profile that started the run, or null.
    pub trigger_ref_id: Option<ID>,
    /// Where the run executes.
    pub runs_on: JobRunsOnPayload,
    /// Typed progress common to every run.
    pub progress: JobRunProgressPayload,
    /// Where the run waits and for what, or null when it is not waiting.
    pub queue: Option<JobRunQueuePayload>,
    /// How a transcode run reads its source, or null when there is nothing
    /// to say beyond the usual read over the link.
    pub source_read: Option<JobRunSourceReadPayload>,
    /// The transcode job a transcode run shows, kept once the run has
    /// ended, so the job can be retried from it. Null for any other run, for
    /// a transcode run that never had a job, and once the job's row is gone.
    pub transcode_job_id: Option<ID>,
    /// Reason code of how the run ended, or null when the outcome has none.
    pub outcome_reason: Option<String>,
    /// The facts behind `outcomeReason`, such as `lostRuns`; empty when it
    /// has none.
    pub outcome_facts: Vec<TranscodeJobFactPayload>,
    /// Controls the run honours. Both are false once the run has ended.
    pub controls: JobRunControlsPayload,
    /// Whether the run is a routine pass of a background service, which
    /// history can leave out with `excludeServicePasses`.
    pub service_pass: bool,
    /// Whether the job is work on the library that takes a while and that
    /// people wait for, which Activity shows.
    pub long_running: bool,
    /// The title the run works on, named by `subject` when selected.
    #[graphql(skip)]
    pub title_id: Option<String>,
    /// The episode the run works on, named by `subject` when selected.
    #[graphql(skip)]
    pub episode_id: Option<String>,
}

#[ComplexObject]
impl JobRunPayload {
    /// What the run works on, or null when it names no title or the title is
    /// not available to the caller.
    async fn subject(&self, ctx: &Context<'_>) -> GqlResult<Option<JobSubjectPayload>> {
        JobSubjectPayload::load(ctx, self.title_id.as_deref(), self.episode_id.as_deref()).await
    }
}

/// The title a job works on, and the episode when it works on one.
#[derive(SimpleObject, Clone)]
#[graphql(name = "JobSubject")]
pub struct JobSubjectPayload {
    /// Name of the title.
    pub title_name: String,
    /// Season of the episode, or null for a whole title.
    pub season_number: Option<String>,
    /// Number of the episode in its season, or null for a whole title.
    pub episode_number: Option<String>,
}

impl JobSubjectPayload {
    /// Name a job's title and episode, through the request's loaders when
    /// there are any, so the rows of a list share one read of each.
    pub async fn load(
        ctx: &Context<'_>,
        title_id: Option<&str>,
        episode_id: Option<&str>,
    ) -> GqlResult<Option<Self>> {
        let Some(title_id) = title_id else {
            return Ok(None);
        };
        let (title, episode) = if let Some(loaders) = loaders_from_ctx(ctx) {
            let title = loaders.title.load_one(title_id.to_owned()).await?;
            let episode = match episode_id {
                Some(id) => loaders.episode.load_one(id.to_owned()).await?,
                None => None,
            };
            (title, episode)
        } else {
            let app = app_from_ctx(ctx)?;
            let actor = actor_from_ctx(ctx)?;
            let title = Box::pin(app.get_title(&actor, title_id))
                .await
                .map_err(to_gql_error)?;
            let episode = match episode_id {
                Some(id) => Box::pin(app.get_episode(&actor, id))
                    .await
                    .map_err(to_gql_error)?,
                None => None,
            };
            (title, episode)
        };
        Ok(title.map(|title| Self {
            title_name: title.name,
            season_number: episode
                .as_ref()
                .and_then(|episode| episode.season_number.clone()),
            episode_number: episode.and_then(|episode| episode.episode_number),
        }))
    }
}
