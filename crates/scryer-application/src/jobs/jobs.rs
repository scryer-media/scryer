use super::*;
use crate::discovery::{
    DiscoveryContextDefaults, DiscoveryLibraryContext, LibraryGraphRebuildSummary, SnapshotRecords,
    build_projected_discovery_library_context, coalesce_pending_context_change,
    discovery_library_growth_warrants_snapshot, incremental_item_records,
    library_graph_facets_for_changes, pending_context_change_from_domain_event,
    pending_context_changes_need_snapshot_reconciliation, public_feed_item_records,
    public_feed_section_records,
};
use crate::domain_events::{DomainEventActor, new_job_run_domain_event};
use crate::scheduler;
use chrono::{DateTime, Utc};
use scryer_domain::{
    DomainEvent, DomainEventFilter, DomainEventPayload, DomainEventType, JobRunCompletedEventData,
    JobRunFailedEventData,
};
use scryer_logging::{ActorContext, LogContext, ResourceContext, WorkflowContext, context_span};
use serde_json::json;
use std::collections::{BTreeSet, HashMap};
use std::time::UNIX_EPOCH;
use tokio::sync::broadcast;
use tracing::{Instrument, debug, error, info, warn};

const BACKGROUND_LIBRARY_REFRESH_INTERVAL_SECONDS: i64 = 6 * 60 * 60;
const BACKGROUND_LIBRARY_REFRESH_STAGGER_SECONDS: i64 = 15 * 60;
const DISCOVERY_SYNC_INCREMENTAL_CADENCE_SECONDS: i64 = 4 * 60 * 60;
const DISCOVERY_SYNC_LEASE_SECONDS: i64 = 30 * 60;
const DISCOVERY_SYNC_MANUAL_CONTEXT_COOLDOWN_SECONDS: i64 = 15 * 60;
const DISCOVERY_SYNC_DAILY_BACKSTOP_SECONDS: i64 = 24 * 60 * 60;
const DISCOVERY_SYNC_JITTER_WINDOW_SECONDS: i64 = 6 * 60 * 60;
const DISCOVERY_SYNC_ACCELERATED_DELAY_SECONDS: i64 = 60;
const DISCOVERY_SYNC_ACCELERATED_JITTER_WINDOW_SECONDS: i64 = 5 * 60;
const DISCOVERY_SYNC_BOOTSTRAP_JITTER_WINDOW_SECONDS: i64 = 10 * 60;
const DISCOVERY_SYNC_BOOTSTRAP_QUIET_SECONDS: i64 = 10 * 60;
const DISCOVERY_SYNC_DOMAIN_EVENT_CATCH_UP_BATCH_LIMIT: usize = 500;
const DISCOVERY_SYNC_DOMAIN_EVENT_CATCH_UP_MAX_BATCHES: usize = 20;
const DISCOVERY_DIRTY_REASON_TITLE_CHANGE: i64 = 1 << 0;
const DISCOVERY_DIRTY_REASON_SCAN_BOUNDARY: i64 = 1 << 1;
const DISCOVERY_PUBLIC_FEED_REQUEST_TIMEOUT_SECONDS: u64 = 30;
pub(crate) const SCHEDULER_INSTANCE_ID_KEY: &str = "scheduler.instance_id";

#[path = "custom_jobs.rs"]
mod custom_jobs;
pub use custom_jobs::start_background_custom_job_scheduler;

#[derive(Clone)]
enum JobExecutionPrincipal {
    User(User),
    System,
}

fn job_log_span(run: &JobRunRecord, actor: &User) -> tracing::Span {
    context_span(
        LogContext::workflow(WorkflowContext {
            kind: run.job_key.as_str().to_owned(),
            id: run.id.clone(),
        })
        .with_actor(ActorContext {
            kind: if actor.is_system_execution_actor() {
                "system".to_owned()
            } else {
                "user".to_owned()
            },
            id: Some(actor.id.clone()),
            display_name: Some(actor.username.clone()),
            source: None,
        })
        .with_resource(ResourceContext {
            job_id: Some(run.id.clone()),
            ..ResourceContext::default()
        }),
    )
}

impl JobExecutionPrincipal {
    fn into_actor(self) -> User {
        match self {
            Self::User(actor) => actor,
            Self::System => crate::identity::scryer_caller(),
        }
    }
}

fn apply_library_scan_session_to_job_run(run: &mut JobRun, session: LibraryScanSession) {
    run.library_scan_progress = Some(session.clone());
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
    }
}

fn is_background_library_refresh_job(job_key: JobKey) -> bool {
    matches!(
        job_key,
        JobKey::BackgroundLibraryRefreshMovies
            | JobKey::BackgroundLibraryRefreshSeries
            | JobKey::BackgroundLibraryRefreshAnime
    )
}

fn is_library_scan_job(job_key: JobKey) -> bool {
    matches!(
        job_key,
        JobKey::LibraryScanMovies | JobKey::LibraryScanSeries | JobKey::LibraryScanAnime
    )
}

fn library_job_operation_type(job_key: JobKey, library_id: &str) -> String {
    format!("{}:{library_id}", job_key.as_str())
}

fn job_run_library_id(run: &JobRunRecord) -> Option<&str> {
    run.operation_type
        .strip_prefix(run.job_key.as_str())
        .and_then(|value| value.strip_prefix(':'))
        .filter(|value| !value.trim().is_empty())
}

/// Set to a true value in a debug build to have every discovery sync rebuild
/// each owned facet's library graph, so a new gateway build shows at once.
#[cfg(debug_assertions)]
const DEV_LIBRARY_GRAPH_REBUILD_ENV: &str = "SCRYER_DEV_LIBRARY_GRAPH_REBUILD";

/// Whether the development rebuild override's value asks for a rebuild.
#[cfg(debug_assertions)]
fn dev_library_graph_rebuild_requested(value: Option<&str>) -> bool {
    value.is_some_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

fn background_library_refresh_enabled() -> bool {
    std::env::var("SCRYER_BACKGROUND_LIBRARY_REFRESH")
        .map(|value| {
            !matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "false" | "0" | "no" | "off"
            )
        })
        .unwrap_or(true)
}

fn discovery_jitter_seconds(seed: &str, stream: &str, window_seconds: i64) -> i64 {
    scheduler::stable_jitter_offset(
        seed,
        "discovery_sync",
        stream,
        std::time::Duration::from_secs(window_seconds.max(1) as u64),
    )
    .as_secs() as i64
}

fn discovery_accelerated_at(now: DateTime<Utc>, scheduler_seed: &str) -> DateTime<Utc> {
    now + chrono::Duration::seconds(
        DISCOVERY_SYNC_ACCELERATED_DELAY_SECONDS
            + discovery_jitter_seconds(
                scheduler_seed,
                "first_personalized_snapshot",
                DISCOVERY_SYNC_ACCELERATED_JITTER_WINDOW_SECONDS,
            ),
    )
}

fn discovery_status_is(actual: &str, expected: &str) -> bool {
    actual.trim().eq_ignore_ascii_case(expected)
}

fn discovery_snapshot_status_is_polling(status: &str) -> bool {
    discovery_status_is(status, "ACCEPTED")
        || discovery_status_is(status, "RUNNING")
        || discovery_status_is(status, "BUILDING")
}

fn discovery_snapshot_status_is_terminal(status: &str) -> bool {
    discovery_status_is(status, "FAILED")
        || discovery_status_is(status, "CANCELED")
        || discovery_status_is(status, "EXPIRED")
}

fn discovery_retry_after(now: DateTime<Utc>, retry_after_seconds: i32) -> DateTime<Utc> {
    let seconds = i64::from(retry_after_seconds).clamp(5 * 60, 6 * 60 * 60);
    now + chrono::Duration::seconds(seconds)
}

fn discovery_transient_retry_after(
    state: &mut DiscoverySyncStateRecord,
    now: DateTime<Utc>,
) -> DateTime<Utc> {
    state.transient_failure_count = state.transient_failure_count.saturating_add(1);
    let seconds = match state.transient_failure_count {
        0 | 1 => 15 * 60,
        2 => 60 * 60,
        _ => 6 * 60 * 60,
    };
    now + chrono::Duration::seconds(seconds)
}

fn discovery_reset_transient_failure_count(state: &mut DiscoverySyncStateRecord) {
    state.transient_failure_count = 0;
}

fn discovery_schedule_context_snapshot_retry(
    state: &mut DiscoverySyncStateRecord,
    retry_at: DateTime<Utc>,
) {
    state.backoff_until = Some(retry_at);
    state.next_context_snapshot_eligible_at = Some(retry_at);
}

fn discovery_schedule_incremental_retry(
    state: &mut DiscoverySyncStateRecord,
    retry_at: DateTime<Utc>,
) {
    state.backoff_until = Some(retry_at);
    state.next_incremental_reload_eligible_at = Some(retry_at);
}

fn discovery_schedule_public_feed_retry(
    state: &mut DiscoverySyncStateRecord,
    retry_at: DateTime<Utc>,
) {
    state.backoff_until = Some(retry_at);
    state.next_public_feed_eligible_at = Some(retry_at);
}

fn discovery_prefer_earlier_gate(
    gate: &mut Option<DateTime<Utc>>,
    candidate: DateTime<Utc>,
) -> bool {
    if gate.is_none_or(|existing| candidate < existing) {
        *gate = Some(candidate);
        return true;
    }
    false
}

struct DiscoveryNextRunCandidates {
    next_incremental: DateTime<Utc>,
    /// An incremental reload only ever runs against an existing personalized
    /// snapshot (`incremental_due` requires `last_success_generation_id`), so
    /// its cadence bucket is not a reason to wake before the first snapshot
    /// has landed. Waking for it anyway was pure waste — and, because the
    /// bucket is seed-jittered, it could land inside the first-snapshot
    /// window and pre-empt the wake the state actually scheduled.
    incremental_reload_possible: bool,
    /// False when the instance-wide personalized discovery switch is off. Both
    /// personalized candidates are then excluded and the fallback settles on
    /// the public feed slot instead of waking on an incremental bucket that
    /// cannot do any work.
    personalized_enabled: bool,
    next_context: DateTime<Utc>,
    next_public: DateTime<Utc>,
    bootstrap_quiet_until: Option<DateTime<Utc>>,
    backoff_until: Option<DateTime<Utc>>,
    scan_blocked_retry_at: Option<DateTime<Utc>>,
    pending_changes_quiet_at: Option<DateTime<Utc>>,
}

fn discovery_next_run_at(
    now: DateTime<Utc>,
    candidates: DiscoveryNextRunCandidates,
) -> DateTime<Utc> {
    let DiscoveryNextRunCandidates {
        next_incremental,
        incremental_reload_possible,
        personalized_enabled,
        next_context,
        next_public,
        bootstrap_quiet_until,
        backoff_until,
        scan_blocked_retry_at,
        pending_changes_quiet_at,
    } = candidates;
    [
        (personalized_enabled && incremental_reload_possible).then_some(next_incremental),
        personalized_enabled.then_some(next_context),
        Some(next_public),
        personalized_enabled
            .then_some(bootstrap_quiet_until)
            .flatten(),
        backoff_until,
        // A blocked scan only ever holds up personalized work; the public feed
        // does not care, so it is not a wake reason while the switch is off.
        personalized_enabled
            .then_some(scan_blocked_retry_at)
            .flatten(),
        personalized_enabled
            .then_some(pending_changes_quiet_at)
            .flatten(),
    ]
    .into_iter()
    .flatten()
    .filter(|candidate| *candidate >= now)
    .min()
    .unwrap_or(if personalized_enabled {
        next_incremental
    } else {
        next_public
    })
}

fn discovery_pending_changes_quiet_at(
    pending_changes: &[DiscoveryPendingContextChangeRecord],
) -> Option<DateTime<Utc>> {
    pending_changes
        .iter()
        .map(|change| change.last_seen_at)
        .max()
        .map(|last_seen| {
            last_seen + chrono::Duration::seconds(DISCOVERY_SYNC_BOOTSTRAP_QUIET_SECONDS)
        })
}

fn discovery_pending_changes_are_quiet(
    now: DateTime<Utc>,
    pending_changes: &[DiscoveryPendingContextChangeRecord],
) -> bool {
    pending_changes
        .iter()
        .map(|change| change.last_seen_at)
        .max()
        .is_none_or(|last_seen| {
            now >= last_seen + chrono::Duration::seconds(DISCOVERY_SYNC_BOOTSTRAP_QUIET_SECONDS)
        })
}

fn mark_discovery_context_dirty(state: &mut DiscoverySyncStateRecord, occurred_at: DateTime<Utc>) {
    state.dirty_since = Some(
        state
            .dirty_since
            .map(|existing| existing.min(occurred_at))
            .unwrap_or(occurred_at),
    );
    state.dirty_reason_mask |= DISCOVERY_DIRTY_REASON_TITLE_CHANGE;
}

fn extend_discovery_bootstrap_quiet_window(
    state: &mut DiscoverySyncStateRecord,
    occurred_at: DateTime<Utc>,
) {
    if state.bootstrap_started_at.is_none() {
        state.bootstrap_started_at = Some(occurred_at);
    }
    let quiet_until = occurred_at
        + chrono::Duration::seconds(
            DISCOVERY_SYNC_BOOTSTRAP_QUIET_SECONDS + state.startup_jitter_seconds,
        );
    state.bootstrap_quiet_until = Some(
        state
            .bootstrap_quiet_until
            .map(|existing| existing.max(quiet_until))
            .unwrap_or(quiet_until),
    );
}

fn discovery_scan_boundary_event(event: &DomainEvent) -> bool {
    matches!(
        &event.payload,
        DomainEventPayload::LibraryScanCompleted(_)
            | DomainEventPayload::LibraryScanCanceled(_)
            | DomainEventPayload::LibraryScanFailed(_)
    )
}

fn discovery_context_dirty_event_types() -> Vec<DomainEventType> {
    vec![
        DomainEventType::TitleAdded,
        DomainEventType::TitleUpdated,
        DomainEventType::TitleRematched,
        DomainEventType::TitleDeleted,
        DomainEventType::LibraryScanCompleted,
        DomainEventType::LibraryScanCanceled,
        DomainEventType::LibraryScanFailed,
    ]
}

/// How long a started-but-never-ended scan session is left alone before it is
/// recorded as failed.
///
/// This is only ever consulted from the third tier of
/// `active_library_scan_run_count`, which runs when *neither* the job-run
/// tracker nor the library-scan tracker knows of a scan — that is, when this
/// process believes nothing is scanning. A session the log still calls running
/// at that point belongs to a process lifetime that has ended. The grace period
/// is therefore not about telling a slow scan from a dead one; it is a margin
/// against clock skew between the log's timestamps and this host, and against
/// a session written moments before a restart that is still settling.
///
/// One hour is orders of magnitude above the cadence of scan progress events
/// (a running scan writes one per title and per file) and well inside the 4 h
/// discovery cycle, so an orphan is cleaned up by the first cycle that sees it.
const ORPHANED_LIBRARY_SCAN_SESSION_GRACE: chrono::Duration = chrono::Duration::hours(1);

/// Recorded as the failure reason for a scan session nobody ever ended.
const ORPHANED_LIBRARY_SCAN_FAILURE_MESSAGE: &str =
    "library scan did not finish; the process that started it is no longer running";

/// A stable event id for the terminal event of an orphaned session, so two
/// writers racing on the same session collapse onto one row via `append_once`.
fn orphaned_library_scan_failure_event_id(session_id: &str) -> String {
    format!("library-scan-orphan-failed:{session_id}")
}

fn non_empty_discovery_string(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn next_hash_jittered_bucket(
    now: chrono::DateTime<Utc>,
    jitter_seconds: i64,
) -> chrono::DateTime<Utc> {
    let cadence = DISCOVERY_SYNC_INCREMENTAL_CADENCE_SECONDS;
    let now_system_time =
        UNIX_EPOCH + std::time::Duration::from_secs(now.timestamp().max(0) as u64);
    let delay = scheduler::next_jittered_cycle_delay(
        now_system_time,
        std::time::Duration::from_secs(cadence as u64),
        std::time::Duration::from_secs(jitter_seconds.clamp(0, cadence - 1) as u64),
        std::time::Duration::ZERO,
    );
    let next_seconds = now.timestamp().saturating_add(delay.as_secs() as i64);
    chrono::DateTime::from_timestamp(next_seconds, 0)
        .unwrap_or_else(|| now + chrono::Duration::seconds(cadence))
}

/// The persisted incremental gate only advances when a reload or snapshot
/// completes, so on quiet runs it can sit hours in the past. Printing it then
/// would claim a "next" window that already elapsed; the gate is simply open.
fn discovery_sync_evaluated_message(
    subject_count: usize,
    next_incremental: chrono::DateTime<Utc>,
    now: chrono::DateTime<Utc>,
) -> String {
    if next_incremental > now {
        format!(
            "Discovery sync evaluated {subject_count} local subjects; next incremental reload window at {}",
            next_incremental.to_rfc3339()
        )
    } else {
        format!(
            "Discovery sync evaluated {subject_count} local subjects; incremental reload window is open"
        )
    }
}

#[derive(Clone, Debug, serde::Serialize)]
struct HealthChecksSummary {
    total: usize,
    errors: usize,
    warnings: usize,
    checks: Vec<HealthCheckSummaryItem>,
}

#[derive(Clone, Debug, serde::Serialize)]
struct HealthCheckSummaryItem {
    source: String,
    status: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'static str>,
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    facts: std::collections::BTreeMap<&'static str, u64>,
}

#[derive(Clone, Debug, serde::Serialize)]
struct CountSummary {
    count: u32,
}

const PLUGIN_CATALOG_REFRESHED_MESSAGE: &str = "Plugin catalog refreshed";

/// Outcome for the plugin catalog refresh job. The message and summary stay
/// exactly as they were whenever automatic plugin updates did nothing, so the
/// default (opt-out) configuration is indistinguishable from before.
fn plugin_registry_refresh_outcome(
    report: crate::plugins::runtime::PluginAutoUpdateReport,
) -> JobExecutionOutcome {
    if !report.did_work() {
        return JobExecutionOutcome::new(Some(PLUGIN_CATALOG_REFRESHED_MESSAGE.to_string()), None)
            .idle_unless(false);
    }

    let failed_count = report.failed.len() + usize::from(report.error.is_some());
    let mut message = format!(
        "{PLUGIN_CATALOG_REFRESHED_MESSAGE}; auto-updated {} plugin(s)",
        report.updated.len()
    );
    if failed_count > 0 {
        message.push_str(&format!("; {failed_count} failed"));
    }

    let summary_json = scryer_codec::json::to_string(&json!({
        "updated": report.updated,
        "failed": report.failed,
        "error": report.error,
    }))
    .ok();

    if report.has_failures() {
        JobExecutionOutcome::warning(Some(message), summary_json)
    } else {
        JobExecutionOutcome::new(Some(message), summary_json)
    }
}

#[derive(Clone, Debug, serde::Serialize)]
struct LibraryScanRunSummary {
    scanned: usize,
    matched: usize,
    imported: usize,
    skipped: usize,
    unmatched: usize,
}

#[derive(Clone, Debug, serde::Serialize)]
struct RssSyncRunSummary {
    releases_fetched: usize,
    releases_matched: usize,
    releases_grabbed: usize,
    releases_held: usize,
}

#[derive(Clone, Debug, serde::Serialize)]
struct HousekeepingRunSummary {
    orphaned_media_files: u32,
    stale_release_decisions: u32,
    stale_release_attempts: u32,
    stale_indexer_errors: u32,
    stale_history_events: u32,
    stale_history_records: u32,
    expired_pending_imports: u32,
    staged_nzb_artifacts_pruned: u32,
    recycled_purged: u32,
    recycled_pending_reconciled: u32,
    discovery_pruned_runs: u32,
    title_image_blobs_pruned: u32,
}

#[derive(Clone, Debug, serde::Serialize)]
struct DiscoverySyncRunSummary {
    state_created: bool,
    /// False when the instance-wide personalized discovery switch is off. The
    /// run then refreshes the public feed and sends nothing else to SMG.
    personalized_discovery_enabled: bool,
    trigger_source: String,
    subject_count: usize,
    subject_fingerprint: String,
    subject_context_changed: bool,
    ack_recovery: Option<DiscoveryAckRecoveryRunSummary>,
    context_snapshot: Option<DiscoveryContextSnapshotRunSummary>,
    context_incremental: Option<DiscoveryContextIncrementalRunSummary>,
    public_feed: Option<DiscoveryPublicFeedRunSummary>,
    /// Library graph rebuilds this run asked for; empty when none was due.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    library_graphs: Vec<LibraryGraphRebuildSummary>,
    next_run_at: String,
    next_incremental_reload_eligible_at: String,
    next_context_snapshot_eligible_at: String,
    next_public_feed_eligible_at: String,
    startup_jitter_seconds: i64,
    context_jitter_seconds: i64,
    incremental_reload_jitter_seconds: i64,
    public_feed_jitter_seconds: i64,
}

impl DiscoverySyncRunSummary {
    /// Whether the run exchanged anything with the metadata gateway or built
    /// anything, rather than finding every window closed.
    fn did_work(&self) -> bool {
        self.state_created
            || self
                .ack_recovery
                .as_ref()
                .is_some_and(|recovery| recovery.attempted > 0)
            || self.context_snapshot.is_some()
            || self.context_incremental.is_some()
            || self.public_feed.is_some()
            || !self.library_graphs.is_empty()
    }
}

#[derive(Clone, Debug, serde::Serialize)]
struct DiscoveryAckRecoveryRunSummary {
    attempted: i64,
    acknowledged: i64,
    failed_run_id: Option<String>,
    next_retry_at: Option<String>,
}

#[derive(Clone, Debug, serde::Serialize)]
struct DiscoveryContextSnapshotRunSummary {
    run_id: String,
    committed: bool,
    smg_request_id: Option<String>,
    smg_status: Option<String>,
    page_count: i32,
    item_count: i64,
    facet_count: i64,
}

#[derive(Clone, Debug, serde::Serialize)]
struct DiscoveryContextIncrementalRunSummary {
    run_id: String,
    committed: bool,
    smg_status: Option<String>,
    changed_subject_count: i64,
    affected_target_count: i64,
    item_count: i64,
}

#[derive(Clone, Debug, serde::Serialize)]
struct DiscoveryPublicFeedRunSummary {
    run_id: String,
    committed: bool,
    section_count: i64,
    item_count: i64,
}

#[derive(Clone, Debug)]
struct JobExecutionOutcome {
    summary_text: Option<String>,
    summary_json: Option<String>,
    library_scan_progress: Option<LibraryScanSession>,
    status_override: Option<JobRunStatus>,
    auto_backup_outcome: Option<crate::security::backup::AutoBackupRunOutcome>,
    /// Reason code the run records for how it ended, when the outcome has
    /// one.
    outcome_reason: Option<&'static str>,
    /// The run found nothing to do and changed nothing. A scheduled run of a
    /// job in [`records_only_runs_with_work`] then leaves no record.
    idle: bool,
}

impl JobExecutionOutcome {
    fn new(summary_text: Option<String>, summary_json: Option<String>) -> Self {
        Self {
            summary_text,
            summary_json,
            library_scan_progress: None,
            status_override: None,
            auto_backup_outcome: None,
            outcome_reason: None,
            idle: false,
        }
    }

    /// Mark the run idle unless it did work.
    fn idle_unless(mut self, did_work: bool) -> Self {
        self.idle = !did_work;
        self
    }

    /// Whether the run may end unrecorded: nothing done, and nothing in how
    /// it ended that an operator has to see.
    fn leaves_no_record(&self) -> bool {
        self.idle && self.status_override.is_none() && self.outcome_reason.is_none()
    }

    fn warning(summary_text: Option<String>, summary_json: Option<String>) -> Self {
        Self {
            summary_text,
            summary_json,
            library_scan_progress: None,
            status_override: Some(JobRunStatus::Warning),
            auto_backup_outcome: None,
            outcome_reason: None,
            idle: false,
        }
    }

    fn with_auto_backup_outcome(
        mut self,
        outcome: crate::security::backup::AutoBackupRunOutcome,
    ) -> Self {
        self.auto_backup_outcome = Some(outcome);
        self
    }

    fn from_library_scan(summary: &LibraryScanSummary) -> Self {
        Self::new(
            Some(summary_text_from_library_scan(summary)),
            scryer_codec::json::to_string(&LibraryScanRunSummary {
                scanned: summary.scanned,
                matched: summary.matched,
                imported: summary.imported,
                skipped: summary.skipped,
                unmatched: summary.unmatched,
            })
            .ok(),
        )
    }
}

impl AppUseCase {
    /// Boot-time reconciliation of persisted job runs orphaned by a restart.
    ///
    /// Invariant: a persisted running run is only advanced by its in-memory
    /// worker; once the process restarts that worker is gone and the run is
    /// unfinishable. Fail those rows in the store so pollers (the jobs UI, the
    /// GraphQL `acquisitionSearchJob` view, the e2e suite) stop waiting on a
    /// run that can never complete. The in-memory tracker starts empty on a
    /// fresh boot, so there is normally nothing to clear there — but any active
    /// run the tracker still holds that the store just failed is a ghost, so we
    /// push it through `upsert_active_run` (which drops terminal runs from the
    /// active registry) to evict it. Returns the number of runs reconciled.
    pub async fn reconcile_interrupted_job_runs(
        &self,
        excluded_run_ids: &[String],
    ) -> AppResult<u64> {
        let reconciled = self
            .services
            .events
            .job_runs
            .reconcile_interrupted_job_runs(excluded_run_ids)
            .await?;
        if reconciled == 0 {
            return Ok(0);
        }
        warn!(
            reconciled,
            "failed interrupted job runs left running by a previous process"
        );
        // Evict any tracker entry the store no longer considers active.
        let spared: std::collections::HashSet<&str> =
            excluded_run_ids.iter().map(String::as_str).collect();
        for mut run in self.runtime.jobs.job_run_tracker.list_active().await {
            if !run.status.is_terminal() && !spared.contains(run.id.as_str()) {
                run.status = JobRunStatus::Failed;
                run.completed_at = Some(Utc::now());
                self.runtime
                    .jobs
                    .job_run_tracker
                    .upsert_active_run(run)
                    .await;
            }
        }
        Ok(reconciled)
    }

    async fn load_active_job_runs_for_listing(&self) -> AppResult<Vec<JobRun>> {
        let tracker_runs = self.runtime.jobs.job_run_tracker.list_active().await;
        if !tracker_runs.is_empty() {
            return Ok(self.attach_active_library_scan_sessions(tracker_runs).await);
        }

        let scan_sessions = self.active_library_scan_sessions_by_id().await;
        let mut runs = self
            .services
            .events
            .job_runs
            .list_active_job_runs()
            .await?
            .into_iter()
            .map(|record| JobRun::from_record(&record, scan_sessions.get(&record.id).cloned()))
            .collect::<Vec<_>>();
        runs.sort_by_key(|run| run.started_at);
        Ok(runs)
    }

    async fn attach_active_library_scan_sessions(&self, mut runs: Vec<JobRun>) -> Vec<JobRun> {
        let scan_sessions = self.active_library_scan_sessions_by_id().await;
        if scan_sessions.is_empty() {
            return runs;
        }
        for run in &mut runs {
            if let Some(session) = scan_sessions.get(&run.id) {
                apply_library_scan_session_to_job_run(run, session.clone());
            }
        }
        runs
    }

    async fn active_library_scan_sessions_by_id(&self) -> HashMap<String, LibraryScanSession> {
        self.runtime
            .library
            .library_scan_tracker
            .list_active()
            .await
            .into_iter()
            .map(|session| (session.session_id.clone(), session))
            .collect()
    }

    async fn active_library_scan_run_count(&self) -> AppResult<usize> {
        let runs = self.runtime.jobs.job_run_tracker.list_active().await;
        let tracker_scan_count = runs
            .iter()
            .filter(|run| job_key_library_facet(run.job_key).is_some())
            .count();
        if tracker_scan_count > 0 {
            return Ok(tracker_scan_count);
        }

        let runtime_scan_count = self
            .active_library_scan_sessions()
            .await
            .iter()
            .filter(|session| !session.status.is_terminal())
            .count();
        if runtime_scan_count > 0 {
            return Ok(runtime_scan_count);
        }

        // Neither in-process tracker knows of a scan, so ask the log which
        // sessions it still believes are running. This used to page every
        // library-scan event in and replay the projection just to count them,
        // which on a 111k-title library is 251,634 rows and a 182-215 MB
        // transient, re-materialised every discovery cycle.
        let unfinished = self
            .services
            .events
            .domain_events
            .list_unfinished_library_scan_sessions()
            .await?;
        if unfinished.is_empty() {
            return Ok(0);
        }

        let stale_before = Utc::now() - ORPHANED_LIBRARY_SCAN_SESSION_GRACE;
        let (stale, live): (Vec<_>, Vec<_>) = unfinished
            .into_iter()
            .partition(|session| session.last_event_at <= stale_before);

        self.finish_orphaned_library_scan_sessions(&stale).await;

        Ok(live.len())
    }

    /// Write the terminal event an abandoned scan session never got.
    ///
    /// A `library_scan_started` with no terminal event stays non-terminal
    /// forever, so `scans_active` reads true on every later cycle and the
    /// discovery snapshot is deferred indefinitely. Nothing else ever writes
    /// that terminal event: the process that owned the session is gone.
    ///
    /// Appending it is idempotent by construction — the next call's
    /// `list_unfinished_library_scan_sessions` no longer returns the session,
    /// because it now has a terminal row — and the event id is derived from the
    /// session id so a racing second writer collapses onto the same row.
    async fn finish_orphaned_library_scan_sessions(
        &self,
        sessions: &[crate::ports::UnfinishedLibraryScanSession],
    ) {
        for session in sessions {
            let event = NewDomainEvent {
                event_id: orphaned_library_scan_failure_event_id(&session.session_id),
                occurred_at: Utc::now(),
                actor_kind: scryer_domain::DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: None,
                facet: session.facet.clone(),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::LibraryScan {
                    session_id: session.session_id.clone(),
                },
                payload: DomainEventPayload::LibraryScanFailed(
                    scryer_domain::LibraryScanFailedEventData {
                        session_id: session.session_id.clone(),
                        error_message: ORPHANED_LIBRARY_SCAN_FAILURE_MESSAGE.to_string(),
                    },
                ),
            };
            match self.services.events.domain_events.append_once(event).await {
                Ok(_) => tracing::warn!(
                    session_id = %session.session_id,
                    library_id = ?session.library_id,
                    started_at = %session.started_at,
                    last_event_at = %session.last_event_at,
                    "library scan session was abandoned; recording it as failed"
                ),
                Err(error) => tracing::warn!(
                    session_id = %session.session_id,
                    %error,
                    "failed to record an abandoned library scan session as failed"
                ),
            }
        }
    }

    pub async fn list_jobs(&self, actor: &User) -> AppResult<Vec<JobDefinition>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let next_runs = self.runtime.jobs.job_run_tracker.all_next_runs().await;
        let idle_checks = self.runtime.jobs.job_run_tracker.all_idle_checks().await;
        let mut definitions = crate::jobs::all_job_definitions(&next_runs);
        for job in &mut definitions {
            job.schedule.last_idle_check_at = idle_checks.get(&job.key).copied();
        }
        if let Some(job) = definitions
            .iter_mut()
            .find(|job| job.key == JobKey::ArtworkEncoding)
        {
            let now = self.runtime.environment.now().with_timezone(&chrono::Local);
            job.schedule.description = format!(
                "Daily 03:00–09:00 host local time; host now {} (UTC{})",
                now.format("%Y-%m-%d %H:%M"),
                now.format("%:z")
            );
            job.schedule.host_clock = Some(now.fixed_offset());
            let state = self.runtime.catalog.artwork_job_state.read().await;
            job.description = format!(
                "Encode pending artwork. Run now overrides the nightly window. {}.",
                *state,
            );
            job.wait_reason = state.wait_reason();
        }
        definitions.extend(self.custom_job_definitions());
        Ok(definitions)
    }

    async fn actor_can_view_interactive_job_run(
        &self,
        actor: &User,
        run: &JobRun,
    ) -> AppResult<bool> {
        if run.actor_user_id.as_deref() != Some(actor.id.as_str()) {
            return Ok(false);
        }
        match run.job_key {
            JobKey::SubtitleSearch => {
                let Some(scope) = run.operation_type.strip_prefix("episode_subtitle_search:")
                else {
                    return Ok(false);
                };
                let Some((library_id, _title_id)) = scope.split_once(':') else {
                    return Ok(false);
                };
                let actor = self.attach_user_authorization(actor.clone()).await?;
                match self
                    .require_library_permission(
                        &actor,
                        library_id,
                        scryer_domain::LibraryPermission::ManageSubtitles,
                    )
                    .await
                {
                    Ok(()) => Ok(true),
                    Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
                        Ok(false)
                    }
                    Err(error) => Err(error),
                }
            }

            // The library is gone once the run finishes, so a library grant
            // cannot be checked again; the run's own actor passed it at start.
            JobKey::TitleDeletion
            | JobKey::LibraryDeletion
            | JobKey::TitleRename
            | JobKey::ReleaseGrab => Ok(true),
            // Only the user who asked for the search sees it, and the search
            // was checked against their grants when it started.
            JobKey::AcquisitionSearch => Ok(true),
            // Runs a user starts and may cancel as their owner: each start
            // was checked against the user's grants, so the owner sees the
            // run they control, its end included.
            JobKey::InteractiveReleaseSearch
            | JobKey::ExternalImportWarmup
            | JobKey::Transcode
            | JobKey::DownloadImport
            | JobKey::ManualImport
            | JobKey::LocationOperation
            | JobKey::LibraryScanMovies
            | JobKey::LibraryScanSeries
            | JobKey::LibraryScanAnime => Ok(true),
            JobKey::MediaFileRescore
            | JobKey::MediaFileDeletion
            | JobKey::RecycleBinRestore
            | JobKey::RecycleBinPurge => {
                let Some((prefix, remainder)) = run.operation_type.split_once(':') else {
                    return Ok(false);
                };
                let library_ids = match (run.job_key, prefix) {
                    (JobKey::MediaFileDeletion, "media_file_deletion")
                    | (JobKey::RecycleBinRestore, "recycle_bin_restore") => {
                        let Some((library_id, _resource_id)) = remainder.split_once(':') else {
                            // Legacy rows did not persist a library scope and must not
                            // remain visible after the original grant is gone.
                            return Ok(false);
                        };
                        if library_id.is_empty() {
                            return Ok(false);
                        }
                        vec![library_id]
                    }
                    (JobKey::MediaFileRescore, "media_file_rescore")
                    | (JobKey::MediaFileDeletion, "media_file_deletion_batch")
                    | (JobKey::RecycleBinRestore, "recycle_bin_restore_batch")
                    | (JobKey::RecycleBinPurge, "recycle_bin_purge_batch") => {
                        let Some((library_ids, batch_size)) = remainder.rsplit_once(':') else {
                            return Ok(false);
                        };
                        if batch_size
                            .parse::<usize>()
                            .ok()
                            .filter(|size| *size > 0)
                            .is_none()
                        {
                            return Ok(false);
                        }
                        let library_ids = library_ids
                            .split(',')
                            .filter(|library_id| !library_id.is_empty())
                            .collect::<Vec<_>>();
                        if library_ids.is_empty() {
                            return Ok(false);
                        }
                        library_ids
                    }
                    _ => return Ok(false),
                };
                for library_id in library_ids {
                    match self
                        .require_library_permission(
                            actor,
                            library_id,
                            scryer_domain::LibraryPermission::ManageTitles,
                        )
                        .await
                    {
                        Ok(()) => {}
                        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
                            return Ok(false);
                        }
                        Err(error) => return Err(error),
                    }
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    async fn filter_interactive_job_runs_for_actor(
        &self,
        actor: &User,
        runs: Vec<JobRun>,
    ) -> AppResult<Vec<JobRun>> {
        let mut visible = Vec::with_capacity(runs.len());
        for run in runs {
            if self.actor_can_view_interactive_job_run(actor, &run).await? {
                visible.push(run);
            }
        }
        Ok(visible)
    }

    pub async fn active_job_runs(&self, actor: &User) -> AppResult<Vec<JobRun>> {
        let runs = self.load_active_job_runs_for_listing().await?;
        if self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?
        {
            return Ok(runs);
        }
        self.filter_interactive_job_runs_for_actor(actor, runs)
            .await
    }

    pub async fn list_job_runs(
        &self,
        actor: &User,
        job_key: JobKey,
        limit: usize,
    ) -> AppResult<Vec<JobRun>> {
        let can_manage_system = self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        if !can_manage_system
            && !matches!(
                job_key,
                JobKey::SubtitleSearch
                    | JobKey::TitleDeletion
                    | JobKey::LibraryDeletion
                    | JobKey::TitleRename
                    | JobKey::ReleaseGrab
                    | JobKey::AcquisitionSearch
                    | JobKey::MediaFileDeletion
                    | JobKey::MediaFileRescore
                    | JobKey::RecycleBinRestore
                    | JobKey::RecycleBinPurge
            )
        {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::jobs::ACTION_PERMISSION_DENIED,
                "You do not have permission to perform this action".to_string(),
            ));
        }
        let active_runs = self.runtime.jobs.job_run_tracker.list_active().await;
        let active_runs_by_id = active_runs
            .into_iter()
            .map(|run| (run.id.clone(), run))
            .collect::<HashMap<_, _>>();

        let records = if can_manage_system {
            self.services
                .events
                .job_runs
                .list_job_runs(Some(job_key), limit.max(1))
                .await?
        } else {
            self.services
                .events
                .job_runs
                .list_job_runs_for_actor(Some(job_key), &actor.id, limit.max(1))
                .await?
        };

        let runs = records
            .into_iter()
            .map(|record| {
                active_runs_by_id
                    .get(&record.id)
                    .cloned()
                    .unwrap_or_else(|| JobRun::from_record(&record, None))
            })
            .collect::<Vec<_>>();
        if can_manage_system {
            Ok(runs)
        } else {
            self.filter_interactive_job_runs_for_actor(actor, runs)
                .await
        }
    }

    pub async fn list_recent_job_runs(&self, actor: &User, limit: usize) -> AppResult<Vec<JobRun>> {
        self.list_job_run_history(actor, &crate::JobRunHistoryFilter::default(), None, limit)
            .await
    }

    /// One page of recent job runs, newest first, kept by `filter` and
    /// started before the `before` run (its start time and id). Active runs
    /// carry their live state.
    pub async fn list_job_run_history(
        &self,
        actor: &User,
        filter: &crate::JobRunHistoryFilter,
        before: Option<(chrono::DateTime<chrono::Utc>, String)>,
        limit: usize,
    ) -> AppResult<Vec<JobRun>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let active_runs = self.runtime.jobs.job_run_tracker.list_active().await;
        let active_runs_by_id = active_runs
            .into_iter()
            .map(|run| (run.id.clone(), run))
            .collect::<HashMap<_, _>>();

        let job_runs = &self.services.events.job_runs;
        let records = if before.is_none() && *filter == crate::JobRunHistoryFilter::default() {
            // The unfiltered first page is the recent-runs read.
            job_runs.list_job_runs(None, limit.max(1)).await?
        } else {
            job_runs
                .list_job_run_history(filter, before, limit.max(1))
                .await?
        };

        Ok(records
            .into_iter()
            .map(|record| {
                active_runs_by_id
                    .get(&record.id)
                    .cloned()
                    .unwrap_or_else(|| JobRun::from_record(&record, None))
            })
            .collect())
    }

    /// Failed runs of long-running jobs nobody dismissed, newest first. A
    /// system settings manager sees every one, anyone else their own.
    pub async fn list_failed_long_running_job_runs(
        &self,
        actor: &User,
        limit: usize,
    ) -> AppResult<Vec<JobRun>> {
        let owner = self.job_run_owner_scope(actor).await?;
        let runs = self
            .services
            .events
            .job_runs
            .list_undismissed_failed_job_runs(
                &crate::jobs::LONG_RUNNING_JOB_KEYS,
                owner,
                limit.max(1),
            )
            .await?
            .iter()
            .map(|record| JobRun::from_record(record, None))
            .collect();
        if owner.is_none() {
            return Ok(runs);
        }
        self.filter_interactive_job_runs_for_actor(actor, runs)
            .await
    }

    /// Dismiss failed runs, so Activity stops showing them. They stay in the
    /// job history. A system settings manager may dismiss any, anyone else
    /// their own; other ids change nothing. Returns how many were dismissed.
    pub async fn dismiss_failed_job_runs(
        &self,
        actor: &User,
        run_ids: &[String],
    ) -> AppResult<u64> {
        let owner = self.job_run_owner_scope(actor).await?;
        self.services
            .events
            .job_runs
            .dismiss_failed_job_runs(run_ids, owner)
            .await
    }

    /// Whose runs `actor` may act on: every user's (none) for a system
    /// settings manager, otherwise only their own.
    async fn job_run_owner_scope<'a>(&self, actor: &'a User) -> AppResult<Option<&'a str>> {
        Ok((!self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?)
            .then_some(actor.id.as_str()))
    }

    /// The most recent run of every listed job. A window of recent runs across
    /// all jobs is filled by the frequent ones, so a job's last run is read
    /// per job instead.
    pub async fn list_latest_job_runs(&self, actor: &User) -> AppResult<Vec<JobRun>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let active_runs = self.runtime.jobs.job_run_tracker.list_active().await;
        let active_runs_by_id = active_runs
            .into_iter()
            .map(|run| (run.id.clone(), run))
            .collect::<HashMap<_, _>>();

        let records = self
            .services
            .events
            .job_runs
            .list_latest_job_run_per_job_key(&crate::jobs::ALL_JOB_KEYS)
            .await?;
        let mut runs = Vec::with_capacity(crate::jobs::ALL_JOB_KEYS.len());
        runs.extend(records.into_iter().map(|record| {
            active_runs_by_id
                .get(&record.id)
                .cloned()
                .unwrap_or_else(|| JobRun::from_record(&record, None))
        }));
        runs.extend(self.latest_custom_job_runs(&active_runs_by_id).await?);
        Ok(runs)
    }

    pub async fn discovery_sync_status(&self, actor: &User) -> AppResult<DiscoverySyncStatus> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let state = self
            .services
            .library
            .discovery
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await?
            .unwrap_or_default();
        let recent_runs = self
            .services
            .library
            .discovery
            .list_recent_discovery_sync_runs(10)
            .await?;
        let pending_context_change_count = self
            .services
            .library
            .discovery
            .count_pending_discovery_context_changes(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await?;

        Ok(DiscoverySyncStatus {
            state,
            recent_runs,
            pending_context_change_count,
        })
    }

    pub async fn subscribe_job_run_events(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<JobRun>> {
        let can_manage_system = self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let (tx, rx) = broadcast::channel(128);
        let app = self.clone();
        let actor = actor.clone();
        self.restore_coordinator().spawn_task(async move {
            let mut receiver = app.runtime.jobs.job_run_tracker.subscribe();
            let initial_runs = match app.active_job_runs(&actor).await {
                Ok(runs) => runs,
                Err(error) => {
                    tracing::warn!("job run subscription initial load failed: {error}");
                    return;
                }
            };
            for run in initial_runs {
                if tx.send(run).is_err() {
                    return;
                }
            }

            loop {
                match tokio::select! {
                    _ = app.restore_coordinator().shutdown_workers.cancelled() => break,
                    event = receiver.recv() => event,
                } {
                    Ok(run) => {
                        if !can_manage_system {
                            match app.actor_can_view_interactive_job_run(&actor, &run).await {
                                Ok(true) => {}
                                Ok(false) => continue,
                                Err(error) => {
                                    tracing::warn!(
                                        "job run subscription authorization failed: {error}"
                                    );
                                    continue;
                                }
                            }
                        }
                        if tx.send(run).is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        tracing::debug!("job run subscription lagged, skipped {n} tracker updates");
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        Ok(rx)
    }

    /// The tracker a loop outside this crate reports its service state to.
    pub fn service_tracker(&self) -> crate::ServiceTracker {
        self.runtime.jobs.service_tracker.clone()
    }

    /// The services of this process, from memory. Operators see them; other
    /// users see none.
    pub async fn list_services(&self, actor: &User) -> AppResult<Vec<crate::ServiceStatus>> {
        if !self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?
        {
            return Ok(Vec::new());
        }
        Ok(self.runtime.jobs.service_tracker.list())
    }

    /// Changes to the services of this process, for operators. Other users
    /// get a stream that carries nothing.
    pub async fn subscribe_service_events(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<crate::ServiceStatus>> {
        let can_manage_system = self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let (tx, rx) = broadcast::channel(64);
        if !can_manage_system {
            return Ok(rx);
        }
        let app = self.clone();
        self.restore_coordinator().spawn_task(async move {
            let tracker = app.runtime.jobs.service_tracker.clone();
            let mut receiver = tracker.subscribe();
            'forward: loop {
                match tokio::select! {
                    _ = app.restore_coordinator().shutdown_workers.cancelled() => break,
                    event = receiver.recv() => event,
                } {
                    Ok(status) => {
                        if tx.send(status).is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        // The skipped changes are replaced by every service
                        // as it is now, so the subscriber is not left with a
                        // stale state.
                        tracing::debug!("service subscription lagged, skipped {n} updates");
                        for status in tracker.resync_after_lag(&mut receiver) {
                            if tx.send(status).is_err() {
                                break 'forward;
                            }
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        Ok(rx)
    }

    /// Admit one image-maintenance invocation. Mutex waiters are FIFO, and a
    /// queued image invocation prevents backfill's nonblocking acquisition.
    /// Call only at the invocation boundary, never from nested cache operations.
    pub async fn acquire_image_maintenance(
        &self,
        shutdown: &tokio_util::sync::CancellationToken,
    ) -> Option<tokio::sync::OwnedMutexGuard<()>> {
        tokio::select! {
            biased;
            _ = shutdown.cancelled() => None,
            guard = self.runtime.jobs.background_disk_maintenance.clone().lock_owned() => Some(guard),
        }
    }

    pub async fn trigger_job(&self, actor: &User, job_key: JobKey) -> AppResult<JobRun> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.start_manual_job_run(actor, job_key).await
    }

    /// Start a manual run of `job_key` for `actor`. Callers own the permission
    /// check: `trigger_job` requires system settings, while a narrower use
    /// case (a list's "sync now") checks its own permission first.
    pub(crate) async fn start_manual_job_run(
        &self,
        actor: &User,
        job_key: JobKey,
    ) -> AppResult<JobRun> {
        if job_key == JobKey::CustomJob {
            return Err(AppError::validation_refused(
                crate::error_reasons::jobs::CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN,
                "a custom job run needs the id of the scheduled script to run".to_string(),
            ));
        }
        if job_key == JobKey::PosterOverlayReconcile {
            return self.start_manual_overlay_pass(actor).await;
        }
        let hash_start = if job_key == JobKey::FullHashBackfill {
            let guard = self.runtime.jobs.full_hash_start_lock.lock().await;
            if self.runtime.jobs.full_hash_shutdown.is_cancelled() {
                return Err(AppError::validation_refused(
                    crate::error_reasons::jobs::FULL_HASH_BACKFILL_SHUTTING_DOWN,
                    "Full-hash backfill is shutting down",
                ));
            }
            if let Some(active) = self
                .runtime
                .jobs
                .job_run_tracker
                .active_run_for_job(job_key)
                .await
            {
                return Ok(active);
            }
            Some(guard)
        } else {
            None
        };
        let artwork_start = if job_key == JobKey::ArtworkEncoding {
            let guard = self.runtime.catalog.artwork_job_start_lock.lock().await;
            if self.runtime.catalog.artwork_shutdown.is_cancelled() {
                return Err(AppError::validation_refused(
                    crate::error_reasons::jobs::ARTWORK_ENCODING_SHUTTING_DOWN,
                    "Artwork encoding is shutting down",
                ));
            }
            if let Some(active) = self
                .runtime
                .jobs
                .job_run_tracker
                .active_run_for_job(job_key)
                .await
            {
                return Ok(active);
            }
            Some(guard)
        } else {
            None
        };
        if !job_key.manual_trigger_allowed() {
            return Err(AppError::validation_refused(
                crate::error_reasons::jobs::ONLY_RUN_CONFIGURED_SCHEDULE,
                format!(
                    "{} can only run on its configured schedule",
                    job_key.display_name()
                ),
            ));
        }
        self.ensure_job_can_start(job_key, None).await?;

        let handle = self
            .register_job_run(super::image_runs::with_run_token(
                self,
                job_key,
                generic_job_registration(
                    job_key,
                    JobTriggerSource::Manual,
                    Some(actor.id.clone()),
                    None,
                    DomainEventActor::from(actor),
                ),
            ))
            .await?;
        drop(artwork_start);
        drop(hash_start);
        let run_payload = self.registered_run_payload(&handle).await;

        let log_span = job_log_span(handle.record(), actor);
        let app = self.clone();
        let actor = actor.clone();
        self.restore_coordinator().spawn_task(
            async move {
                if let Err(error) = app
                    .run_job_run(handle, JobExecutionPrincipal::User(actor))
                    .await
                {
                    warn!(job_key = job_key.as_str(), error = %error, "manual job trigger failed");
                }
            }
            .instrument(log_span),
        );

        Ok(run_payload)
    }

    /// Whether a scheduled tick of `job_key` has anything to do, answered
    /// before any durable trace of the tick exists.
    ///
    /// The acquisition worker deliberately wakes faster than the cadences it
    /// serves, so most ticks of the frequent jobs decide to do nothing. Those
    /// ticks used to create a `workflow_operations` row and three domain
    /// events each before the job body reached its own gate: on an idle
    /// 12k-title instance that was ~1,000 rows and ~1.5 MB of `domain_events`
    /// per 110 minutes, none of it describing anything that happened. A tick
    /// that decides not to run now records nothing at all; the decision to run
    /// is still the job body's, which re-checks the same gates.
    ///
    /// Only the scheduler is gated. An explicit trigger is a user asking for a
    /// run and is always recorded, including the run that found nothing.
    async fn scheduled_tick_has_work(
        &self,
        job_key: JobKey,
        trigger_source: JobTriggerSource,
    ) -> bool {
        if trigger_source == JobTriggerSource::Manual {
            return true;
        }
        // A facet turned off for the instance runs no scheduled scan or
        // refresh. A failed read says yes, so the run records the failure.
        if let Some(facet) = job_key_library_facet(job_key)
            && self.facet_disabled(&facet).await.unwrap_or(false)
        {
            self.runtime
                .jobs
                .job_run_tracker
                .record_idle_check(job_key, self.runtime.environment.now())
                .await;
            return false;
        }
        let has_work = match job_key {
            JobKey::RssSync => self.rss_sync_tick_has_work().await,
            JobKey::PendingReleaseProcessing => self.pending_release_tick_has_work().await,
            JobKey::ProwlarrSync => self.prowlarr_sync_tick_has_work().await,
            JobKey::StagedNzbPrune => self.staged_nzb_prune_tick_has_work().await,
            JobKey::ListSync => self.list_sync_tick_has_work().await,
            JobKey::FullHashBackfill => self.full_hash_backfill_tick_has_work().await,
            JobKey::SubtitleOcrBacklog => self.subtitle_ocr_backlog_tick_has_work().await,
            _ => return true,
        };
        if !has_work {
            // The jobs view shows this visit in place of a recorded run.
            self.runtime
                .jobs
                .job_run_tracker
                .record_idle_check(job_key, self.runtime.environment.now())
                .await;
        }
        has_work
    }

    /// Whether the full-hash queue holds any file the job may read. Files in
    /// libraries with the backfill off are not in it. A failed read says yes,
    /// so the run records the failure.
    pub(crate) async fn full_hash_backfill_tick_has_work(&self) -> bool {
        self.services
            .library
            .media_files
            .list_media_files_missing_full_hash(None, 1)
            .await
            .map_or(true, |page| !page.is_empty())
    }

    /// Whether a Prowlarr sync would sync anything: the same parents the job
    /// body selects. A failed read says yes, so the run records the failure.
    async fn prowlarr_sync_tick_has_work(&self) -> bool {
        match self
            .services
            .integrations
            .indexer_configs
            .list(Some("prowlarr".to_string()))
            .await
        {
            Ok(configs) => configs
                .iter()
                .any(|config| config.managed_parent_config_id.is_none() && config.is_enabled),
            Err(_) => true,
        }
    }

    /// Whether the staged-NZB prune would remove anything, with the job
    /// body's cutoff. A failed read says yes, so the run records the failure.
    async fn staged_nzb_prune_tick_has_work(&self) -> bool {
        self.services
            .workflow
            .staged_nzb_store
            .has_staged_nzbs_older_than(Utc::now() - chrono::Duration::hours(1))
            .await
            .unwrap_or(true)
    }

    /// Whether a list sync has a due subscription. Expired account links are
    /// pruned here as well as in the job body, because an idle tick no longer
    /// reaches the body and the prune must not wait for a due list. A failed
    /// read says yes, so the run records the failure.
    async fn list_sync_tick_has_work(&self) -> bool {
        self.services
            .lists
            .account_runtime
            .prune_expired_links(Utc::now());
        self.services
            .lists
            .subscriptions
            .has_due(Utc::now())
            .await
            .unwrap_or(true)
    }

    pub async fn run_scheduled_job_now(
        &self,
        job_key: JobKey,
        trigger_source: JobTriggerSource,
    ) -> AppResult<()> {
        if !self.scheduled_tick_has_work(job_key, trigger_source).await {
            debug!(
                job_key = job_key.as_str(),
                "scheduled tick has no work; not recording a run"
            );
            return Ok(());
        }
        let hash_start = if job_key == JobKey::FullHashBackfill {
            let guard = self.runtime.jobs.full_hash_start_lock.lock().await;
            if self.runtime.jobs.full_hash_shutdown.is_cancelled()
                || self
                    .runtime
                    .jobs
                    .job_run_tracker
                    .has_active_job(job_key)
                    .await
            {
                return Ok(());
            }
            Some(guard)
        } else {
            None
        };
        let artwork_start = if job_key == JobKey::ArtworkEncoding {
            let guard = self.runtime.catalog.artwork_job_start_lock.lock().await;
            if self.runtime.catalog.artwork_shutdown.is_cancelled() {
                return Ok(());
            }
            if self
                .runtime
                .jobs
                .job_run_tracker
                .has_active_job(job_key)
                .await
            {
                return Ok(());
            }
            Some(guard)
        } else {
            None
        };
        // A facet's scheduled scan and refresh are one run per library, so a
        // second library of the facet is scanned rather than skipped.
        if is_background_library_refresh_job(job_key) || is_library_scan_job(job_key) {
            return self
                .run_scheduled_library_jobs_now(job_key, trigger_source)
                .await;
        }

        self.ensure_job_can_start(job_key, None).await?;
        let handle = self
            .register_job_run(super::image_runs::with_run_token(
                self,
                job_key,
                generic_job_registration(
                    job_key,
                    trigger_source,
                    None,
                    None,
                    DomainEventActor::system(),
                ),
            ))
            .await?;
        drop(artwork_start);
        drop(hash_start);
        let system_actor = crate::identity::scryer_caller();
        let log_span = job_log_span(handle.record(), &system_actor);
        self.run_job_run(handle, JobExecutionPrincipal::System)
            .instrument(log_span)
            .await
    }

    pub async fn run_scheduled_auto_backup_job_now(
        &self,
        trigger_source: JobTriggerSource,
    ) -> AppResult<crate::security::backup::AutoBackupRunOutcome> {
        let job_key = JobKey::AutoBackup;
        self.ensure_job_can_start(job_key, None).await?;
        let handle = self
            .register_job_run(generic_job_registration(
                job_key,
                trigger_source,
                None,
                None,
                DomainEventActor::system(),
            ))
            .await?;
        let system_actor = crate::identity::scryer_caller();
        let log_span = job_log_span(handle.record(), &system_actor);
        self.run_job_run_with_auto_backup_outcome(handle, None)
            .instrument(log_span)
            .await?
            .ok_or_else(|| {
                AppError::Repository("auto backup job did not return an outcome".to_string())
            })
    }

    /// Run a facet-scoped library job once per library of that facet, each
    /// as its own run carrying the library id, one after another.
    async fn run_scheduled_library_jobs_now(
        &self,
        job_key: JobKey,
        trigger_source: JobTriggerSource,
    ) -> AppResult<()> {
        // First-run import supplies authoritative source identities. Automatic
        // scans must not bind those folders before the wizard has installed them.
        if trigger_source != JobTriggerSource::Manual && !self.setup_complete().await? {
            return Ok(());
        }
        let facet = job_key_library_facet(job_key).expect("library job facet");
        let libraries = self.services.catalog.libraries.list(Some(facet)).await?;
        if libraries.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::jobs::NO_LIBRARIES,
                format!("{} has no libraries", job_key.display_name()),
            ));
        }

        let mut first_error = None;
        for library in libraries {
            // Setup can finish before its hinted full scan starts. Keep automatic
            // scans behind that scan until it consumes the source monitoring state.
            if trigger_source != JobTriggerSource::Manual
                && self
                    .has_pending_external_import_monitor_snapshot_for_library(
                        &library.facet,
                        &library.id,
                    )
                    .await?
            {
                continue;
            }
            if let Err(error) = self.ensure_job_can_start(job_key, Some(&library.id)).await {
                if first_error.is_none() {
                    first_error = Some(error.to_string());
                }
                continue;
            }

            let handle = self
                .register_job_run(generic_job_registration(
                    job_key,
                    trigger_source,
                    None,
                    Some(library_job_operation_type(job_key, &library.id)),
                    DomainEventActor::system(),
                ))
                .await?;

            if let Err(error) = self
                .run_job_run(handle, JobExecutionPrincipal::System)
                .await
                && first_error.is_none()
            {
                first_error = Some(error.to_string());
            }
        }

        if let Some(error) = first_error {
            Err(AppError::validation_refused(
                crate::error_reasons::jobs::TASK_FAILED,
                error,
            ))
        } else {
            Ok(())
        }
    }

    pub(crate) async fn schedule_discovery_sync_soon_silent(
        &self,
        reason: &str,
    ) -> AppResult<DateTime<Utc>> {
        let now = self.runtime.environment.now();
        let scheduler_seed = self.discovery_scheduler_seed().await?;
        let next_run_at = discovery_accelerated_at(now, &scheduler_seed);
        let existing = self
            .runtime
            .jobs
            .job_run_tracker
            .next_run_at(JobKey::DiscoverySync)
            .await;
        if existing.is_none_or(|existing| next_run_at < existing) {
            info!(
                reason,
                next_run_at = %next_run_at,
                "accelerating discovery sync"
            );
            self.runtime
                .jobs
                .job_run_tracker
                .set_next_run_at(JobKey::DiscoverySync, next_run_at)
                .await;
            self.runtime.jobs.discovery_sync_wake.notify_waiters();
        } else {
            self.runtime.jobs.discovery_sync_wake.notify_waiters();
        }
        Ok(next_run_at)
    }

    /// Advertise a job's next wake.
    ///
    /// The advertised next run lives in the in-memory tracker, which is what
    /// the jobs view reads through [`Self::list_jobs`]. It is worked out again
    /// at every start, so nothing is stored: the `job_next_run_updated` event
    /// that used to follow it had no reader.
    pub async fn advertise_job_next_run_at(
        &self,
        job_key: JobKey,
        next_run_at: chrono::DateTime<Utc>,
    ) {
        self.runtime
            .jobs
            .job_run_tracker
            .set_next_run_at(job_key, next_run_at)
            .await;
        if job_key == JobKey::DiscoverySync {
            self.runtime.jobs.discovery_sync_wake.notify_waiters();
        }
    }

    pub(crate) async fn refresh_public_discovery_feed_now(
        &self,
        trigger_source: JobTriggerSource,
    ) -> AppResult<()> {
        let now = self.runtime.environment.now();
        // The metadata language change path owns the presentation revision
        // bump; the sync run it triggers below re-checks it cheaply.
        let language = self.metadata_language().await;
        self.services
            .library
            .discovery
            .refresh_discovery_presentation(&language, now)
            .await?;
        let mut state = self
            .services
            .library
            .discovery
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await?
            .unwrap_or_default();
        state.next_public_feed_eligible_at = Some(now);
        state.next_context_snapshot_eligible_at = Some(now);
        state.dirty_since = Some(now);
        state.dirty_reason_mask |= 1;
        state.updated_at = now;
        self.services
            .library
            .discovery
            .upsert_discovery_sync_state(&state)
            .await?;
        self.advertise_job_next_run_at(JobKey::DiscoverySync, now)
            .await;
        self.run_scheduled_job_now(JobKey::DiscoverySync, trigger_source)
            .await
    }

    pub async fn clear_job_next_run_at(&self, job_key: JobKey) {
        self.runtime
            .jobs
            .job_run_tracker
            .clear_next_run_at(job_key)
            .await;
        if job_key == JobKey::DiscoverySync {
            self.runtime.jobs.discovery_sync_wake.notify_waiters();
        }
    }

    pub(crate) async fn ensure_job_can_start(
        &self,
        job_key: JobKey,
        library_id: Option<&str>,
    ) -> AppResult<()> {
        if self
            .runtime
            .jobs
            .job_run_tracker
            .has_active_job(job_key)
            .await
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::jobs::ALREADY_RUNNING,
                format!("{} is already running", job_key.display_name()),
            ));
        }

        if let Some(facet) = job_key_library_facet(job_key) {
            self.ensure_facet_enabled(&facet, job_key.display_name())
                .await?;
            let library_id = match library_id {
                Some(library_id) => library_id.to_string(),
                None => self
                    .services
                    .catalog
                    .libraries
                    .default_for_facet(facet.clone())
                    .await?
                    .map(|library| library.id)
                    .unwrap_or_else(|| scryer_domain::default_library_id_for_facet(&facet)),
            };
            if self
                .runtime
                .library
                .library_scan_tracker
                .has_conflicting_session(&facet, Some(&library_id))
                .await
            {
                return Err(AppError::validation_refused(
                    crate::error_reasons::library::SCAN_ALREADY_RUNNING,
                    format!("{} library scan is already running", facet.as_str()),
                ));
            }
        }

        Ok(())
    }

    /// The run a registration just started, as the tracker holds it (with
    /// its controls).
    pub(crate) async fn registered_run_payload(&self, handle: &JobRunHandle) -> JobRun {
        self.runtime
            .jobs
            .job_run_tracker
            .active_run(handle.id())
            .await
            .unwrap_or_else(|| JobRun::from_record(handle.record(), None))
    }

    async fn run_job_run(
        &self,
        handle: JobRunHandle,
        actor: JobExecutionPrincipal,
    ) -> AppResult<()> {
        self.run_job_run_with_auto_backup_outcome(handle, Some(actor.into_actor()))
            .await
            .map(|_| ())
    }

    pub(crate) async fn run_job_run_with_auto_backup_outcome(
        &self,
        handle: JobRunHandle,
        actor: Option<User>,
    ) -> AppResult<Option<crate::security::backup::AutoBackupRunOutcome>> {
        let run = handle.record().clone();
        let token = handle.cancellation();
        let library_scan = is_library_scan_job(run.job_key);
        if library_scan {
            // The scan session takes this run's token as its own, so a cancel
            // through either surface stops the same scan.
            self.runtime
                .library
                .library_scan_cancellation_tokens
                .lock()
                .await
                .insert(run.id.clone(), token.clone());
        }
        let result = self.execute_job_body(&run, actor, &token).await;
        if library_scan {
            self.clear_library_scan_cancellation_token(&run.id).await;
        }
        // A cancelled library scan keeps ending as a warning, the way its
        // scan session reports it.
        let cancelled = handle.is_cancel_requested() && !library_scan;
        let mut handle = handle;
        let image_job = super::image_runs::is_image_job(run.job_key);
        if image_job {
            super::image_runs::hold_tracked_progress(self, &mut handle).await;
        }
        match result {
            Ok(outcome) if cancelled => {
                handle
                    .finish(JobRunOutcome::Cancelled {
                        summary_text: outcome.summary_text,
                        summary_json: outcome.summary_json,
                    })
                    .await?;
                Ok(outcome.auto_backup_outcome)
            }
            Ok(outcome) if handle.is_recorded_only_with_work() && outcome.leaves_no_record() => {
                handle.finish_idle(outcome.summary_text).await;
                Ok(outcome.auto_backup_outcome)
            }
            Ok(outcome) => {
                let auto_backup_outcome = outcome.auto_backup_outcome.clone();
                if let Some(reason) = outcome.outcome_reason {
                    super::image_runs::record_outcome_reason(&mut handle, reason).await;
                }
                handle
                    .finish(JobRunOutcome::Finished {
                        summary_text: outcome.summary_text,
                        summary_json: outcome.summary_json,
                        library_scan_progress: outcome.library_scan_progress,
                        status: outcome.status_override,
                    })
                    .await?;
                Ok(auto_backup_outcome)
            }
            Err(_) if cancelled => {
                handle
                    .finish(JobRunOutcome::Cancelled {
                        summary_text: None,
                        summary_json: None,
                    })
                    .await?;
                Ok(None)
            }
            Err(error) => {
                if image_job {
                    super::image_runs::record_outcome_reason(
                        &mut handle,
                        super::image_runs::failure_reason(&error),
                    )
                    .await;
                }
                handle
                    .finish(JobRunOutcome::Failed {
                        error_text: error.to_string(),
                    })
                    .await?;
                Err(error)
            }
        }
    }

    /// Finishes a scheduled library job cleanly when its library's only root
    /// was never created, so an unused facet does not show up as a failure on
    /// every run. A manual run still fails, since someone asked for that scan.
    async fn scheduled_library_job_skip(
        &self,
        run: &JobRunRecord,
    ) -> AppResult<Option<JobExecutionOutcome>> {
        if run.trigger_source == JobTriggerSource::Manual {
            return Ok(None);
        }
        let Some(facet) = job_key_library_facet(run.job_key) else {
            return Ok(None);
        };
        let Some(library_path) = self
            .sole_missing_library_root(&facet, job_run_library_id(run))
            .await?
        else {
            return Ok(None);
        };
        info!(
            job_key = run.job_key.as_str(),
            library_path = %library_path,
            "skipping scheduled library job: the only root folder does not exist"
        );
        let mut outcome = JobExecutionOutcome::from_library_scan(&LibraryScanSummary::default());
        outcome.summary_text = Some(format!(
            "Skipped: library folder {library_path} does not exist"
        ));
        Ok(Some(outcome))
    }

    async fn execute_job_body(
        &self,
        run: &JobRunRecord,
        actor: Option<User>,
        cancellation: &tokio_util::sync::CancellationToken,
    ) -> AppResult<JobExecutionOutcome> {
        let job_key = run.job_key;
        let run_id = run.id.as_str();
        let actor = actor.unwrap_or_else(User::system_execution_actor);
        match job_key {
            JobKey::CustomJob => self.execute_custom_job(run, cancellation).await,
            JobKey::LibraryScanMovies | JobKey::LibraryScanSeries | JobKey::LibraryScanAnime => {
                if let Some(outcome) = self.scheduled_library_job_skip(run).await? {
                    return Ok(outcome);
                }
                let summary = if let Some(library_id) = job_run_library_id(run) {
                    self.scan_library_by_id_with_tracking(
                        &actor,
                        library_id,
                        Some(run_id.to_string()),
                        LibraryScanMode::Full,
                    )
                    .await?
                } else {
                    let facet = job_key_library_facet(job_key).expect("library scan facet");
                    self.scan_library_with_tracking(
                        &actor,
                        facet,
                        Some(run_id.to_string()),
                        LibraryScanMode::Full,
                    )
                    .await?
                };
                Ok(JobExecutionOutcome::from_library_scan(&summary))
            }
            JobKey::BackgroundLibraryRefreshMovies
            | JobKey::BackgroundLibraryRefreshSeries
            | JobKey::BackgroundLibraryRefreshAnime => {
                if !background_library_refresh_enabled() {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::jobs::BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED,
                        "background library refresh is temporarily disabled",
                    ));
                }
                if let Some(outcome) = self.scheduled_library_job_skip(run).await? {
                    return Ok(outcome);
                }
                // The scan's own events follow the run: kept back until the
                // refresh is known to have done something.
                let held = recorded_only_with_work(job_key, run.trigger_source).then(|| {
                    self.runtime
                        .library
                        .library_scan_tracker
                        .hold_events(run_id)
                });
                let result = if let Some(library_id) = job_run_library_id(run) {
                    self.background_library_refresh_by_id_with_tracking(&actor, library_id, run_id)
                        .await
                } else {
                    let facet = job_key_library_facet(job_key).expect("background refresh facet");
                    self.background_library_refresh_with_tracking(&actor, facet, run_id)
                        .await
                };
                if let Some(held) = held
                    && result
                        .as_ref()
                        .map_or(true, LibraryScanSummary::changed_library)
                {
                    let events = held.release();
                    if !events.is_empty() {
                        let _ = self.append_domain_events(events).await;
                    }
                }
                let summary = result?;
                Ok(JobExecutionOutcome::from_library_scan(&summary)
                    .idle_unless(summary.changed_library()))
            }
            JobKey::ProwlarrSync => {
                let crate::ProwlarrSyncReport {
                    synced: synced_count,
                    changed,
                    failures,
                } = self.sync_enabled_prowlarr_indexers(&actor).await?;
                if failures.is_empty() {
                    Ok(JobExecutionOutcome::new(
                        Some(format!("Synced {synced_count} enabled Prowlarr parent(s)")),
                        scryer_codec::json::to_string(&CountSummary {
                            count: synced_count,
                        })
                        .ok(),
                    )
                    .idle_unless(changed > 0))
                } else {
                    Ok(JobExecutionOutcome::warning(
                        Some(format!(
                            "Synced {synced_count} enabled Prowlarr parent(s); {} failed",
                            failures.len()
                        )),
                        scryer_codec::json::to_string(&json!({
                            "syncedCount": synced_count,
                            "failedCount": failures.len(),
                            "failures": failures,
                        }))
                        .ok(),
                    ))
                }
            }
            JobKey::RssSync => {
                let report = self.run_scheduled_rss_sync().await?;
                Ok(JobExecutionOutcome::new(
                    Some(format!(
                        "Fetched {}, matched {}, grabbed {}",
                        report.releases_fetched, report.releases_matched, report.releases_grabbed
                    )),
                    scryer_codec::json::to_string(&RssSyncRunSummary {
                        releases_fetched: report.releases_fetched,
                        releases_matched: report.releases_matched,
                        releases_grabbed: report.releases_grabbed,
                        releases_held: report.releases_held,
                    })
                    .ok(),
                )
                .idle_unless(
                    report.releases_matched > 0
                        || report.releases_grabbed > 0
                        || report.releases_held > 0,
                ))
            }
            JobKey::SubtitleSearch => {
                let searched = self.run_subtitle_search_job().await?;
                Ok(JobExecutionOutcome::new(
                    Some("Subtitle search cycle completed".to_string()),
                    None,
                )
                .idle_unless(searched))
            }
            JobKey::PluginRegistryRefresh => {
                self.refresh_plugin_catalog_internal().await?;
                let mut outcome =
                    plugin_registry_refresh_outcome(self.run_scheduled_plugin_auto_update().await);
                let packs = self.run_scheduled_rule_pack_auto_update().await;
                if !packs.updated.is_empty() || !packs.failed.is_empty() {
                    let message = outcome.summary_text.get_or_insert_with(String::new);
                    message.push_str(&format!(
                        "; auto-updated {} rule pack(s); {} pack update(s) failed",
                        packs.updated.len(),
                        packs.failed.len()
                    ));
                    let mut summary = outcome
                        .summary_json
                        .as_deref()
                        .and_then(|value| {
                            scryer_codec::json::from_str::<serde_json::Value>(value).ok()
                        })
                        .unwrap_or_else(|| json!({}));
                    summary["rulePacks"] = json!(packs);
                    outcome.summary_json = scryer_codec::json::to_string(&summary).ok();
                    outcome.idle = false;
                    if !packs.failed.is_empty() {
                        outcome.status_override = Some(JobRunStatus::Warning);
                    }
                }
                Ok(outcome)
            }
            JobKey::Housekeeping => {
                let report = self
                    .run_scheduled_housekeeping_until(Some(cancellation))
                    .await?;
                Ok(JobExecutionOutcome::new(
                    Some(format!(
                        "Removed {} orphaned media files and {} stale release decisions",
                        report.orphaned_media_files, report.stale_release_decisions
                    )),
                    scryer_codec::json::to_string(&HousekeepingRunSummary {
                        orphaned_media_files: report.orphaned_media_files,
                        stale_release_decisions: report.stale_release_decisions,
                        stale_release_attempts: report.stale_release_attempts,
                        stale_indexer_errors: report.stale_indexer_errors,
                        stale_history_events: report.stale_history_events,
                        stale_history_records: report.stale_history_records,
                        expired_pending_imports: report.expired_pending_imports,
                        staged_nzb_artifacts_pruned: report.staged_nzb_artifacts_pruned,
                        recycled_purged: report.recycled_purged,
                        recycled_pending_reconciled: report.recycled_pending_reconciled,
                        discovery_pruned_runs: report.discovery_pruned_runs,
                        title_image_blobs_pruned: report.title_image_blobs_pruned,
                    })
                    .ok(),
                )
                .idle_unless(report.did_work()))
            }
            JobKey::HealthChecks => {
                let results = self.run_health_checks().await;
                let previous = std::mem::replace(
                    &mut *self.runtime.health.results.write().await,
                    results.clone(),
                );
                let conditions_changed =
                    health_conditions(&previous) != health_conditions(&results);
                let errors = results
                    .iter()
                    .filter(|result| matches!(result.status, HealthCheckStatus::Error))
                    .count();
                let warnings = results
                    .iter()
                    .filter(|result| matches!(result.status, HealthCheckStatus::Warning))
                    .count();
                Ok(JobExecutionOutcome::new(
                    Some(format!(
                        "Completed {} health checks ({} errors, {} warnings)",
                        results.len(),
                        errors,
                        warnings
                    )),
                    scryer_codec::json::to_string(&HealthChecksSummary {
                        total: results.len(),
                        errors,
                        warnings,
                        checks: results
                            .iter()
                            .map(|result| HealthCheckSummaryItem {
                                source: result.source.clone(),
                                status: result.status.as_str().to_string(),
                                message: result.message.clone(),
                                reason: result.reason,
                                facts: result.facts.iter().copied().collect(),
                            })
                            .collect(),
                    })
                    .ok(),
                )
                .idle_unless(conditions_changed))
            }
            JobKey::AutoBackup => {
                let outcome = self.run_auto_backup_job().await?;
                match outcome.clone() {
                    crate::security::backup::AutoBackupRunOutcome::Created {
                        info,
                        pruned_count,
                    } => {
                        let summary_text = Some(format!(
                            "Created {} (encrypted) and pruned {} older automatic backup{}",
                            info.filename,
                            pruned_count,
                            if pruned_count == 1 { "" } else { "s" },
                        ));
                        let summary_json = serde_json::json!({
                            "filename": info.filename,
                            "encrypted": info.encrypted,
                            "prunedCount": pruned_count,
                            "trigger": info.trigger.as_str(),
                        })
                        .to_string();
                        Ok(JobExecutionOutcome::new(summary_text, Some(summary_json))
                            .with_auto_backup_outcome(outcome))
                    }
                    crate::security::backup::AutoBackupRunOutcome::Skipped { reason } => {
                        Ok(JobExecutionOutcome::warning(Some(reason), None)
                            .with_auto_backup_outcome(outcome))
                    }
                }
            }
            JobKey::PendingReleaseProcessing => {
                let run = self.process_external_pending_releases().await?;
                let count = run.submitted;
                Ok(JobExecutionOutcome::new(
                    Some(format!(
                        "Submitted {count} externally announced pending releases; indexed releases remain evaluated by RSS"
                    )),
                    scryer_codec::json::to_string(&CountSummary {
                        count: count.try_into().unwrap_or(u32::MAX),
                    })
                    .ok(),
                )
                .idle_unless(run.did_work()))
            }
            JobKey::StagedNzbPrune => {
                let count = self
                    .services
                    .workflow
                    .staged_nzb_store
                    .prune_staged_nzbs_older_than(Utc::now() - chrono::Duration::hours(1))
                    .await?;
                Ok(JobExecutionOutcome::new(
                    Some(format!("Pruned {count} staged NZB artifacts")),
                    scryer_codec::json::to_string(&CountSummary { count }).ok(),
                )
                .idle_unless(count > 0))
            }
            JobKey::LifecycleRuleEvaluation if run.trigger_source != JobTriggerSource::Manual => {
                // Each rule evaluates on its own schedule; the instance-wide
                // tick keeps only the lease clock.
                let report = self.run_lifecycle_lease_reconciliation_job().await;
                Ok(JobExecutionOutcome::new(
                    Some(format!(
                        "{} request lease(s) expired, {} started; rules run on their own schedules",
                        report.leases_expired, report.leases_activated
                    )),
                    scryer_codec::json::to_string(&report).ok(),
                )
                .idle_unless(report.leases_expired > 0 || report.leases_activated > 0))
            }
            JobKey::LifecycleRuleEvaluation => {
                let report = self.run_lifecycle_rule_evaluation_job().await?;
                let summary_json = scryer_codec::json::to_string(&report).ok();
                // Lease bookkeeping runs whether or not the gate is open, so it
                // is reported on both paths: an operator reading "nothing was
                // evaluated" still needs to see that leases moved.
                let lease_text = format!(
                    "{} request lease(s) expired, {} started",
                    report.leases_expired, report.leases_activated
                );
                if !report.gate_enabled {
                    return Ok(JobExecutionOutcome::new(
                        Some(format!(
                            "Lifecycle evaluation is disabled by the instance gate; nothing was evaluated ({lease_text})"
                        )),
                        summary_json,
                    ));
                }
                let summary_text = format!(
                    "Evaluated {} rule(s) over {} title(s): {} candidate(s) opened, {} canceled, {} superseded, {} held; {lease_text}",
                    report.rules_evaluated,
                    report.titles_evaluated,
                    report.candidates_created,
                    report.candidates_canceled,
                    report.candidates_superseded,
                    report.candidates_held,
                );
                if report.rules_failed > 0 {
                    Ok(JobExecutionOutcome::warning(
                        Some(format!(
                            "{summary_text}; {} rule(s) failed and their candidates were held",
                            report.rules_failed
                        )),
                        summary_json,
                    ))
                } else {
                    Ok(JobExecutionOutcome::new(Some(summary_text), summary_json))
                }
            }
            JobKey::ListSync => {
                let report = self
                    .run_list_sync_job_until(Some(run_id.to_string()), Some(cancellation))
                    .await?;
                crate::lists::sync::log_list_sync_report(&report);
                let summary_json = scryer_codec::json::to_string(&report).ok();
                let summary_text = crate::lists::list_sync_summary(&report);
                // A failed list is a warning: the others still synced, and the
                // failed subscription carries its own reason.
                if report.failed > 0 {
                    Ok(JobExecutionOutcome::warning(
                        Some(summary_text),
                        summary_json,
                    ))
                } else {
                    Ok(JobExecutionOutcome::new(Some(summary_text), summary_json))
                }
            }
            JobKey::MediaServerSignalSync => {
                let report = self.run_media_server_signal_sync_job().await?;
                crate::media_server_signals::log_signal_sync_report(&report);
                let summary_json = scryer_codec::json::to_string(&report).ok();
                let summary_text = crate::media_server_signals::signal_sync_summary(&report);
                // A failed connection, participant or audience read is a
                // warning, not an error: the sweep still stored everything it
                // could read, and the per-connection state row or the log
                // carries the reason.
                if report.connections_failed > 0
                    || report.participants_failed > 0
                    || report.audience_reads_failed > 0
                {
                    Ok(JobExecutionOutcome::warning(
                        Some(format!(
                            "{summary_text}; {} connection(s), {} participant(s) and {} audience read(s) failed",
                            report.connections_failed,
                            report.participants_failed,
                            report.audience_reads_failed
                        )),
                        summary_json,
                    ))
                } else {
                    Ok(JobExecutionOutcome::new(Some(summary_text), summary_json)
                        .idle_unless(report.signals_written > 0))
                }
            }
            JobKey::FullHashBackfill => {
                use futures_util::FutureExt;
                // Keep a panicking backfill from leaving an active tracker
                // entry that would block every later manual/scheduled retry.
                let summary = std::panic::AssertUnwindSafe(
                    self.run_full_hash_backfill_job(run.trigger_source),
                )
                .catch_unwind()
                .await
                .map_err(|_| AppError::Repository("Full-hash backfill panicked".into()))??;
                let mut outcome = JobExecutionOutcome::new(
                    Some(summary.summary_text()),
                    scryer_codec::json::to_string(&summary).ok(),
                );
                outcome.status_override = summary.run_status_override();
                Ok(outcome)
            }
            JobKey::DiscoverySync => self.run_discovery_sync_job(run.trigger_source).await,
            JobKey::SubtitleOcrBacklog => {
                let summary = self.run_subtitle_ocr_backlog(cancellation).await?;
                let mut outcome = JobExecutionOutcome::new(
                    Some(summary.text()),
                    scryer_codec::json::to_string(&summary).ok(),
                );
                if summary.failed > 0 {
                    outcome.status_override = Some(JobRunStatus::Warning);
                }
                outcome.outcome_reason = summary.outcome;
                Ok(outcome)
            }
            JobKey::ArtworkEncoding => {
                let summary = self.run_artwork_encoding(run, cancellation).await?;
                let mut outcome = JobExecutionOutcome::new(
                    Some(summary.text()),
                    scryer_codec::json::to_string(&summary).ok(),
                );
                if summary.failed > 0 {
                    outcome.status_override = Some(JobRunStatus::Warning);
                }
                outcome.outcome_reason =
                    summary.outcome.or((summary.failed > 0)
                        .then_some(crate::error_reasons::image_jobs::IMAGES_FAILED));
                Ok(outcome)
            }
            JobKey::TitleImageCacheRefresh => {
                let summary = self
                    .run_title_image_cache_refresh_for_run(Some(&run.id))
                    .await?;
                Ok(JobExecutionOutcome::new(
                    Some(format!(
                        "Refreshed artwork URLs for {} title(s) and {} episode(s); image cache reset",
                        summary.title_urls_updated, summary.episode_urls_updated
                    )),
                    scryer_codec::json::to_string(&summary).ok(),
                ))
            }
            JobKey::TitleDeletion => Err(AppError::validation_refused(
                crate::error_reasons::jobs::TITLE_DELETION_JOBS_INVALID,
                "title deletion jobs must be started from the title deletion mutation",
            )),
            JobKey::LibraryDeletion => Err(AppError::validation_refused(
                crate::error_reasons::jobs::LIBRARY_DELETION_JOBS_INVALID,
                "library deletion jobs must be started from the library deletion mutation",
            )),
            JobKey::TitleRename => Err(AppError::validation_refused(
                crate::error_reasons::jobs::TITLE_RENAME_JOBS_INVALID,
                "title rename jobs must be started from the rename mutation",
            )),
            JobKey::MediaFileDeletion => Err(AppError::validation_refused(
                crate::error_reasons::jobs::MEDIA_FILE_DELETION_JOBS_INVALID,
                "media file deletion jobs must be started from the media file deletion mutation",
            )),
            JobKey::MediaFileRescore => Err(AppError::validation_refused(
                crate::error_reasons::jobs::SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES,
                "select files, seasons, or titles to refresh scores",
            )),
            JobKey::RecycleBinRestore => Err(AppError::validation_refused(
                crate::error_reasons::jobs::RECYCLE_RESTORE_JOBS_INVALID,
                "recycle restore jobs must be started from the recycle restore mutation",
            )),
            JobKey::RecycleBinPurge => Err(AppError::validation_refused(
                crate::error_reasons::jobs::RECYCLE_PURGE_JOBS_INVALID,
                "recycle purge jobs must be started from the recycle bin mutation",
            )),
            JobKey::ReleaseGrab => Err(AppError::validation_refused(
                crate::error_reasons::jobs::RELEASE_GRAB_JOBS_INVALID,
                "release grab jobs must be started from the grab mutation",
            )),
            JobKey::AcquisitionSearch => Err(AppError::validation_refused(
                crate::error_reasons::jobs::ACQUISITION_SEARCH_JOBS_INVALID,
                "acquisition search jobs must be started from the acquisition search mutation",
            )),
            JobKey::ApplicationUpgrade => Err(AppError::validation_refused(
                crate::error_reasons::jobs::APPLICATION_UPGRADE_JOBS_INVALID,
                "application upgrade jobs must be started from the application upgrade mutation",
            )),
            JobKey::LocationOperation => Err(AppError::validation_refused(
                crate::error_reasons::jobs::LOCATION_OPERATIONS_INVALID,
                "location operations must be started from the location operation mutation",
            )),
            JobKey::SourceImport => Err(AppError::validation_refused(
                crate::source_import::refusal::INVALID_REQUEST,
                "source imports must be started from setup",
            )),
            JobKey::ExternalRuleImport => Err(AppError::validation_refused(
                crate::rule_import::refusal::INVALID_REQUEST,
                "rule imports must be started from the rule import mutation",
            )),
            JobKey::DownloadImport | JobKey::ManualImport => Err(AppError::validation_refused(
                crate::error_reasons::jobs::IMPORT_JOBS_INVALID,
                "imports run when a download completes or a manual import is queued",
            )),
            JobKey::WantedWalk
            | JobKey::PosterOverlayReconcile
            | JobKey::MediaServerPlaybackReconcile
            | JobKey::TitleHydration => Err(AppError::validation_refused(
                crate::error_reasons::jobs::SERVICE_PASS_JOBS_INVALID,
                "this pass runs when its background service starts it",
            )),
            JobKey::BackupRestore
            | JobKey::InteractiveReleaseSearch
            | JobKey::ExternalImportWarmup
            | JobKey::Transcode => Err(AppError::validation_refused(
                crate::error_reasons::jobs::OWN_FLOW_JOBS_INVALID,
                "this job starts from its own screen",
            )),
        }
    }

    async fn run_discovery_sync_job(
        &self,
        trigger_source: JobTriggerSource,
    ) -> AppResult<JobExecutionOutcome> {
        let lease_owner_id = format!("discovery-sync-{}", uuid::Uuid::new_v4());
        let acquired_at = self.runtime.environment.now();
        let acquired = self
            .services
            .library
            .discovery
            .try_acquire_discovery_sync_lease(
                DISCOVERY_DEFAULT_SCOPE_KEY,
                &lease_owner_id,
                acquired_at + chrono::Duration::seconds(DISCOVERY_SYNC_LEASE_SECONDS),
                acquired_at,
            )
            .await?;
        if !acquired {
            return Ok(JobExecutionOutcome::warning(
                Some("Discovery sync is already running on another worker".to_string()),
                None,
            ));
        }

        let result = match self
            .run_discovery_sync_job_for_current_country(trigger_source, &lease_owner_id)
            .await
        {
            Err(AppError::DiscoveryPresentationSuperseded { run_id }) => {
                self.skip_superseded_discovery_run(&run_id).await
            }
            other => other,
        };
        let released_at = self.runtime.environment.now();
        let release_result = self
            .services
            .library
            .discovery
            .release_discovery_sync_lease(DISCOVERY_DEFAULT_SCOPE_KEY, &lease_owner_id, released_at)
            .await;
        if let Err(error) = release_result {
            warn!(
                error = %error,
                "failed to release discovery sync lease after job run"
            );
        }
        result
    }

    /// A language change landed while this run was building a generation for
    /// the previous presentation. Its commit rolled back and the change already
    /// marked discovery dirty, so the next run rebuilds it: this is a clean
    /// skip, not a failure, and it must not enter the retry ladder.
    async fn skip_superseded_discovery_run(&self, run_id: &str) -> AppResult<JobExecutionOutcome> {
        info!(
            run_id,
            "discovery sync run superseded by a metadata language change; skipping its commit"
        );
        if let Some(mut run) = self
            .services
            .library
            .discovery
            .get_discovery_sync_run(run_id)
            .await?
        {
            let now = self.runtime.environment.now();
            run.status = "superseded".to_string();
            run.completed_at = Some(now);
            run.updated_at = now;
            self.services
                .library
                .discovery
                .upsert_discovery_sync_run(&run)
                .await?;
        } else {
            // Every commit path persists its run as running before committing,
            // so a missing row means that invariant broke and the skip would
            // otherwise leave no run history.
            warn!(
                run_id,
                "superseded discovery sync run has no persisted run row; nothing to mark superseded"
            );
        }
        Ok(JobExecutionOutcome::new(
            Some(
                "Discovery sync skipped: the metadata language changed during the run".to_string(),
            ),
            Some(json!({ "superseded_run_id": run_id }).to_string()),
        ))
    }

    /// Runs one evaluation for the discovery country as it is now. When an
    /// administrator changes the country while it runs, what it published
    /// belongs to the previous country, so another evaluation is asked for at
    /// once; it finds that generation out of date and rebuilds it.
    async fn run_discovery_sync_job_for_current_country(
        &self,
        trigger_source: JobTriggerSource,
        lease_owner_id: &str,
    ) -> AppResult<JobExecutionOutcome> {
        let country = self.discovery_country().await?;
        let outcome = self
            .run_discovery_sync_job_with_lease(trigger_source, country, lease_owner_id)
            .await?;
        if self.discovery_country().await? != country {
            self.advertise_job_next_run_at(JobKey::DiscoverySync, self.runtime.environment.now())
                .await;
        }
        Ok(outcome)
    }

    /// Whether a stored generation was built for a country other than
    /// `country`. A generation whose run is gone cannot be told apart and is
    /// left to its normal schedule.
    async fn discovery_generation_is_for_another_country(
        &self,
        run_id: Option<&str>,
        country: crate::DiscoveryCountry,
    ) -> AppResult<bool> {
        let Some(run_id) = run_id else {
            return Ok(false);
        };
        Ok(self
            .services
            .library
            .discovery
            .get_discovery_sync_run(run_id)
            .await?
            .is_some_and(|run| run.region != country.as_str()))
    }

    async fn run_discovery_sync_job_with_lease(
        &self,
        trigger_source: JobTriggerSource,
        country: crate::DiscoveryCountry,
        lease_owner_id: &str,
    ) -> AppResult<JobExecutionOutcome> {
        let now = self.runtime.environment.now();
        let scheduler_seed = self.discovery_scheduler_seed().await?;
        // Instance-wide opt out. When off, nothing about the local library
        // leaves this instance: no context snapshot, no incremental change
        // submit, and no scheduling bookkeeping for either. The public feed
        // (region and language only) keeps refreshing.
        let personalized_discovery_enabled = self.personalized_discovery_enabled().await?;
        let defaults = DiscoveryContextDefaults {
            region: country.as_str().to_string(),
            language: self.metadata_language().await,
            ..DiscoveryContextDefaults::default()
        };
        self.services
            .library
            .discovery
            .refresh_discovery_presentation(&defaults.language, now)
            .await?;
        let existing_state = self
            .services
            .library
            .discovery
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await?;
        let state_created = existing_state.is_none();
        let stored_state = existing_state.clone();
        let mut state = existing_state.unwrap_or_default();

        state.startup_jitter_seconds = discovery_jitter_seconds(
            &scheduler_seed,
            "startup",
            DISCOVERY_SYNC_BOOTSTRAP_JITTER_WINDOW_SECONDS,
        );
        state.context_jitter_seconds = discovery_jitter_seconds(
            &scheduler_seed,
            "context_snapshot",
            DISCOVERY_SYNC_JITTER_WINDOW_SECONDS,
        );
        state.incremental_reload_jitter_seconds = discovery_jitter_seconds(
            &scheduler_seed,
            "incremental_reload",
            DISCOVERY_SYNC_INCREMENTAL_CADENCE_SECONDS,
        );
        state.public_feed_jitter_seconds = discovery_jitter_seconds(
            &scheduler_seed,
            "public_feed",
            DISCOVERY_SYNC_JITTER_WINDOW_SECONDS,
        );

        let next_incremental =
            next_hash_jittered_bucket(now, state.incremental_reload_jitter_seconds);
        let next_context = now
            + chrono::Duration::seconds(
                DISCOVERY_SYNC_DAILY_BACKSTOP_SECONDS + state.context_jitter_seconds,
            );
        let next_public = now
            + chrono::Duration::seconds(
                DISCOVERY_SYNC_DAILY_BACKSTOP_SECONDS + state.public_feed_jitter_seconds,
            );

        if personalized_discovery_enabled && state.last_success_generation_id.is_some() {
            if state.next_incremental_reload_eligible_at.is_none() {
                state.next_incremental_reload_eligible_at = Some(next_incremental);
                state.updated_at = now;
            }
            if state.next_context_snapshot_eligible_at.is_none() {
                state.next_context_snapshot_eligible_at = Some(next_context);
                state.updated_at = now;
            }
        }
        if state.last_public_feed_generation_id.is_some()
            && state.next_public_feed_eligible_at.is_none()
        {
            state.next_public_feed_eligible_at = Some(next_public);
            state.updated_at = now;
        }

        // A generation built for another country is due now, whatever its
        // schedule says. While a retry is waiting, that retry time stands.
        if state.backoff_until.is_none_or(|until| now >= until) {
            if self
                .discovery_generation_is_for_another_country(
                    state.last_public_feed_generation_id.as_deref(),
                    country,
                )
                .await?
                && discovery_prefer_earlier_gate(&mut state.next_public_feed_eligible_at, now)
            {
                state.updated_at = now;
            }
            if personalized_discovery_enabled
                && self
                    .discovery_generation_is_for_another_country(
                        state.last_success_generation_id.as_deref(),
                        country,
                    )
                    .await?
                && discovery_prefer_earlier_gate(&mut state.next_context_snapshot_eligible_at, now)
            {
                state.updated_at = now;
            }
        }

        let ack_recovery = self
            .retry_unacked_discovery_context_snapshot_acks(&mut state, now)
            .await?;

        self.catch_up_discovery_context_dirty_state(&mut state, now)
            .await?;
        let mut pending_changes = self
            .services
            .library
            .discovery
            .list_all_pending_discovery_context_changes(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await?;
        let pending_changes_are_quiet = discovery_pending_changes_are_quiet(now, &pending_changes);
        // Public work and acknowledgement recovery do not need library evidence.
        let public_feed_due = trigger_source == JobTriggerSource::Manual
            || trigger_source == JobTriggerSource::ScheduledStartup
            || state.last_public_feed_generation_id.is_none()
            || state
                .next_public_feed_eligible_at
                .is_some_and(|gate| now >= gate);
        let public_feed = if public_feed_due {
            Some(
                self.execute_discovery_public_feed(trigger_source, &defaults, &mut state, now)
                    .await?,
            )
        } else {
            None
        };
        let scans_active =
            personalized_discovery_enabled && self.active_library_scan_run_count().await? > 0;
        let first_snapshot_pending = state.last_success_generation_id.is_none();
        let quiet_blocked = trigger_source != JobTriggerSource::Manual
            && state.inflight_context_snapshot_run_id.is_none()
            && first_snapshot_pending
            && state.bootstrap_quiet_until.is_some_and(|gate| now < gate);
        let backoff_blocked = state.backoff_until.is_some_and(|gate| now < gate);
        if personalized_discovery_enabled
            && first_snapshot_pending
            && quiet_blocked
            && !scans_active
            && !backoff_blocked
        {
            let candidate = state
                .bootstrap_quiet_until
                .unwrap_or(now)
                .max(discovery_accelerated_at(now, &scheduler_seed));
            if discovery_prefer_earlier_gate(
                &mut state.next_context_snapshot_eligible_at,
                candidate,
            ) {
                state.updated_at = now;
            }
        }
        if !personalized_discovery_enabled || scans_active || quiet_blocked || backoff_blocked {
            let next_run_at = discovery_next_run_at(
                now,
                DiscoveryNextRunCandidates {
                    next_incremental: state
                        .next_incremental_reload_eligible_at
                        .unwrap_or(next_incremental),
                    incremental_reload_possible: !first_snapshot_pending,
                    personalized_enabled: personalized_discovery_enabled,
                    next_context: state
                        .next_context_snapshot_eligible_at
                        .unwrap_or(next_context),
                    next_public: state.next_public_feed_eligible_at.unwrap_or(next_public),
                    bootstrap_quiet_until: state.bootstrap_quiet_until,
                    backoff_until: state.backoff_until,
                    scan_blocked_retry_at: scans_active.then_some(if first_snapshot_pending {
                        discovery_accelerated_at(now, &scheduler_seed)
                    } else {
                        now + chrono::Duration::seconds(DISCOVERY_SYNC_BOOTSTRAP_QUIET_SECONDS)
                    }),
                    pending_changes_quiet_at: (!pending_changes_are_quiet)
                        .then(|| discovery_pending_changes_quiet_at(&pending_changes))
                        .flatten(),
                },
            );
            self.store_changed_discovery_sync_state(stored_state.as_ref(), &state)
                .await?;
            self.advertise_job_next_run_at(JobKey::DiscoverySync, next_run_at)
                .await;
            let did_work = state_created
                || public_feed.is_some()
                || ack_recovery
                    .as_ref()
                    .is_some_and(|recovery| recovery.attempted > 0);
            return Ok(JobExecutionOutcome::new(
                Some("Discovery evaluated without building library context".to_string()),
                Some(
                    json!({
                        "personalized_discovery_enabled": personalized_discovery_enabled,
                        "context_build_deferred": true,
                        "scans_active": scans_active,
                        "quiet_blocked": quiet_blocked,
                        "backoff_blocked": backoff_blocked,
                        "ack_recovery": ack_recovery,
                        "public_feed": public_feed,
                        "next_run_at": next_run_at.to_rfc3339(),
                    })
                    .to_string(),
                ),
            )
            .idle_unless(did_work));
        }
        let titles = self
            .services
            .catalog
            .titles
            .list_discovery_context_titles()
            .await?;
        let library_context = build_projected_discovery_library_context(&titles, defaults.clone());
        let subject_context_changed =
            state.last_subject_fingerprint.as_deref() != Some(library_context.fingerprint.as_str());
        // A scan may have started while the repository read was in flight.
        let scans_active = self.active_library_scan_run_count().await? > 0;
        let unchanged_fingerprint_cleanup_due = state.last_success_generation_id.is_some()
            && !scans_active
            && state.inflight_context_snapshot_run_id.is_none()
            && !subject_context_changed
            && state.dirty_since.is_some()
            && pending_changes_are_quiet;
        let cleanup_sequence = pending_changes
            .iter()
            .filter_map(|change| change.last_seen_sequence)
            .max();
        if unchanged_fingerprint_cleanup_due
            && (pending_changes.is_empty() || cleanup_sequence.is_some())
        {
            if let Some(sequence) = cleanup_sequence {
                self.services
                    .library
                    .discovery
                    .clear_pending_discovery_context_changes_through_sequence(
                        DISCOVERY_DEFAULT_SCOPE_KEY,
                        sequence,
                    )
                    .await?;
            }
            state.dirty_since = None;
            state.dirty_reason_mask = 0;
            state.bootstrap_started_at = None;
            state.bootstrap_quiet_until = None;
            if let Some(sequence) = cleanup_sequence {
                state.last_seen_domain_event_sequence = Some(
                    state
                        .last_seen_domain_event_sequence
                        .unwrap_or_default()
                        .max(sequence),
                );
            }
            state.updated_at = now;
            pending_changes.clear();
        }
        let incremental_changes_need_snapshot_reconciliation =
            pending_context_changes_need_snapshot_reconciliation(&pending_changes);
        let full_snapshot_reconciliation_due = state.last_success_generation_id.is_some()
            && !pending_changes.is_empty()
            && pending_changes_are_quiet
            && incremental_changes_need_snapshot_reconciliation;

        // A fresh install rebuilds its library over hours: the first snapshot
        // lands on whatever had been imported by then, and the normal cadence
        // would leave the user looking at rails built for a library they no
        // longer have. Growth past the label-support floor, or by a quarter,
        // buys a new snapshot instead of a day of waiting.
        let last_snapshot_subject_count = match state.last_success_generation_id.as_deref() {
            Some(run_id) => self
                .services
                .library
                .discovery
                .get_discovery_sync_run(run_id)
                .await?
                .map(|run| run.subject_count.max(0) as usize),
            None => None,
        };
        let library_growth_snapshot_due = personalized_discovery_enabled
            && subject_context_changed
            && last_snapshot_subject_count.is_some_and(|previous| {
                discovery_library_growth_warrants_snapshot(previous, library_context.subjects.len())
            });

        let snapshot_backoff_ready = state.backoff_until.is_none_or(|until| now >= until);
        // With personalized discovery off there is no first snapshot to reach
        // for, so the acceleration, the bootstrap-quiet wake, and the silent
        // wake below all stay inert and none of them writes a
        // `next_context_snapshot_eligible_at`.
        let first_snapshot_pending = personalized_discovery_enabled
            && state.last_success_generation_id.is_none()
            && !library_context.subjects.is_empty();
        let discovery_sync_tracker_due = trigger_source == JobTriggerSource::ScheduledInterval
            && self
                .runtime
                .jobs
                .job_run_tracker
                .next_run_at(JobKey::DiscoverySync)
                .await
                .is_some_and(|next_run_at| now >= next_run_at);
        let first_snapshot_silent_wake_due = first_snapshot_pending
            && state.next_context_snapshot_eligible_at.is_none()
            && discovery_sync_tracker_due;
        let first_snapshot_bootstrap_quiet_due = first_snapshot_pending
            && state
                .bootstrap_quiet_until
                .is_some_and(|quiet_until| now >= quiet_until);
        let first_snapshot_candidate_at = state
            .bootstrap_quiet_until
            .filter(|quiet_until| *quiet_until > now)
            .map(|quiet_until| quiet_until.max(discovery_accelerated_at(now, &scheduler_seed)))
            .unwrap_or_else(|| discovery_accelerated_at(now, &scheduler_seed));
        if first_snapshot_pending
            && state.inflight_context_snapshot_run_id.is_none()
            && snapshot_backoff_ready
            && !first_snapshot_bootstrap_quiet_due
            && !first_snapshot_silent_wake_due
            && discovery_prefer_earlier_gate(
                &mut state.next_context_snapshot_eligible_at,
                first_snapshot_candidate_at,
            )
        {
            state.updated_at = now;
        }
        let scan_blocked_retry_at = scans_active.then_some(if first_snapshot_pending {
            discovery_accelerated_at(now, &scheduler_seed)
        } else {
            now + chrono::Duration::seconds(DISCOVERY_SYNC_BOOTSTRAP_QUIET_SECONDS)
        });
        let snapshot_resume_due = state.inflight_context_snapshot_run_id.is_some()
            && !scans_active
            && snapshot_backoff_ready;
        let last_context_reload_completed_at = [
            state.last_context_snapshot_completed_at,
            state.last_incremental_reload_completed_at,
        ]
        .into_iter()
        .flatten()
        .max();
        let manual_context_cooldown_active = trigger_source == JobTriggerSource::Manual
            && state.last_success_generation_id.is_some()
            && last_context_reload_completed_at.is_some_and(|completed_at| {
                now < completed_at
                    + chrono::Duration::seconds(DISCOVERY_SYNC_MANUAL_CONTEXT_COOLDOWN_SECONDS)
            });
        let snapshot_can_submit = !library_context.subjects.is_empty()
            && !scans_active
            && state.inflight_context_snapshot_run_id.is_none()
            && !manual_context_cooldown_active
            && snapshot_backoff_ready;
        let context_snapshot_due = if !personalized_discovery_enabled {
            false
        } else if snapshot_resume_due {
            true
        } else if snapshot_can_submit && state.last_success_generation_id.is_none() {
            // First snapshot: let the bootstrap quiet window elapse so library churn
            // settles before the initial SMG submission. An explicit manual trigger
            // skips the settle window (backoff still applies via snapshot_can_submit).
            subject_context_changed
                && (trigger_source == JobTriggerSource::Manual
                    || first_snapshot_bootstrap_quiet_due
                    || (state
                        .next_context_snapshot_eligible_at
                        .is_none_or(|gate| now >= gate)
                        && state
                            .bootstrap_quiet_until
                            .is_none_or(|quiet_until| now >= quiet_until)))
        } else {
            snapshot_can_submit
                && (state
                    .next_context_snapshot_eligible_at
                    .is_some_and(|gate| now >= gate)
                    || full_snapshot_reconciliation_due
                    || library_growth_snapshot_due)
                && state.last_success_generation_id.is_some()
        };

        let context_snapshot = if context_snapshot_due {
            Some(
                self.execute_discovery_context_snapshot(
                    trigger_source,
                    &defaults,
                    &library_context,
                    &mut state,
                    lease_owner_id,
                    now,
                )
                .await?,
            )
        } else {
            None
        };

        let incremental_due = personalized_discovery_enabled
            && context_snapshot.is_none()
            && !scans_active
            && state.last_success_generation_id.is_some()
            && !pending_changes.is_empty()
            && pending_changes_are_quiet
            && !incremental_changes_need_snapshot_reconciliation
            && state
                .next_incremental_reload_eligible_at
                .is_some_and(|gate| now >= gate)
            && state.inflight_context_snapshot_run_id.is_none()
            && !manual_context_cooldown_active
            && state.backoff_until.is_none_or(|until| now >= until);

        let context_incremental = if incremental_due {
            Some(
                self.execute_discovery_context_incremental(
                    trigger_source,
                    &defaults,
                    &library_context,
                    &pending_changes,
                    &mut state,
                    now,
                )
                .await?,
            )
        } else {
            None
        };

        let effective_next_incremental = state
            .next_incremental_reload_eligible_at
            .unwrap_or(next_incremental);
        let effective_next_incremental = if state.last_success_generation_id.is_none() {
            state
                .bootstrap_quiet_until
                .map(|quiet_until| effective_next_incremental.max(quiet_until))
                .unwrap_or(effective_next_incremental)
        } else {
            effective_next_incremental
        };
        let effective_next_context = state
            .next_context_snapshot_eligible_at
            .unwrap_or(next_context);
        let effective_next_public = state.next_public_feed_eligible_at.unwrap_or(next_public);
        let pending_changes_quiet_at = (!pending_changes_are_quiet)
            .then(|| discovery_pending_changes_quiet_at(&pending_changes))
            .flatten();

        let next_run_at = discovery_next_run_at(
            now,
            DiscoveryNextRunCandidates {
                next_incremental: effective_next_incremental,
                incremental_reload_possible: state.last_success_generation_id.is_some(),
                personalized_enabled: personalized_discovery_enabled,
                next_context: effective_next_context,
                next_public: effective_next_public,
                bootstrap_quiet_until: state.bootstrap_quiet_until,
                backoff_until: state.backoff_until,
                scan_blocked_retry_at,
                pending_changes_quiet_at,
            },
        );

        self.store_changed_discovery_sync_state(stored_state.as_ref(), &state)
            .await?;
        self.advertise_job_next_run_at(JobKey::DiscoverySync, next_run_at)
            .await;

        // A committed full snapshot rebuilds every facet's library graph; a
        // committed incremental reload rebuilds the facets its changes
        // touched. Any run also rebuilds a facet whose graph never landed or
        // whose last build failed, once its backoff has passed. Graph
        // failures are recorded per facet and never fail this run.
        let owned_graph_facets = library_context
            .subject_provenance
            .iter()
            .map(|subject| subject.facet.clone())
            .collect::<BTreeSet<_>>();
        let mut library_graph_facets = if context_snapshot
            .as_ref()
            .is_some_and(|snapshot| snapshot.committed)
        {
            // Every facet, so one left with no owned titles drops its graph.
            [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
                .iter()
                .map(|facet| facet.as_str().to_string())
                .chain(owned_graph_facets.iter().cloned())
                .collect::<BTreeSet<_>>()
        } else if context_incremental
            .as_ref()
            .is_some_and(|incremental| incremental.committed)
        {
            library_graph_facets_for_changes(&pending_changes)
        } else {
            BTreeSet::new()
        };
        if personalized_discovery_enabled
            && !scans_active
            && state.last_success_generation_id.is_some()
        {
            let unscheduled = owned_graph_facets
                .difference(&library_graph_facets)
                .cloned()
                .collect::<BTreeSet<_>>();
            library_graph_facets.extend(
                self.library_graph_facets_due_for_retry(&unscheduled, now)
                    .await,
            );
        }
        // Debug builds only, set by `cargo xtask serve`:
        // every sync rebuilds every owned facet's graph, past the cooldowns,
        // backoffs and scan gate above. Release builds never compile it.
        #[cfg(debug_assertions)]
        if dev_library_graph_rebuild_requested(
            std::env::var(DEV_LIBRARY_GRAPH_REBUILD_ENV).ok().as_deref(),
        ) {
            library_graph_facets.extend(owned_graph_facets.iter().cloned());
        }
        let library_graphs = if library_graph_facets.is_empty() {
            Vec::new()
        } else {
            self.rebuild_library_graphs(&titles, &library_context, &library_graph_facets)
                .await
        };

        let summary = DiscoverySyncRunSummary {
            state_created,
            personalized_discovery_enabled,
            trigger_source: trigger_source.as_str().to_string(),
            subject_count: library_context.subjects.len(),
            subject_fingerprint: library_context.fingerprint.clone(),
            subject_context_changed,
            ack_recovery,
            context_snapshot,
            context_incremental,
            public_feed,
            library_graphs,
            next_run_at: next_run_at.to_rfc3339(),
            next_incremental_reload_eligible_at: effective_next_incremental.to_rfc3339(),
            next_context_snapshot_eligible_at: effective_next_context.to_rfc3339(),
            next_public_feed_eligible_at: effective_next_public.to_rfc3339(),
            startup_jitter_seconds: state.startup_jitter_seconds,
            context_jitter_seconds: state.context_jitter_seconds,
            incremental_reload_jitter_seconds: state.incremental_reload_jitter_seconds,
            public_feed_jitter_seconds: state.public_feed_jitter_seconds,
        };
        let summary_json = scryer_codec::json::to_string(&summary).ok();
        let did_work = summary.did_work();

        if trigger_source == JobTriggerSource::Manual
            && summary
                .ack_recovery
                .as_ref()
                .is_none_or(|ack_recovery| ack_recovery.attempted == 0)
            && summary.context_snapshot.is_none()
            && summary.context_incremental.is_none()
            && summary.public_feed.is_none()
        {
            self.record_deferred_discovery_sync_run(
                trigger_source,
                &defaults,
                &state,
                library_context.subjects.len(),
                Some(library_context.fingerprint.clone()),
                now,
                "No discovery sync work is currently eligible",
            )
            .await?;
            return Ok(JobExecutionOutcome::warning(
                Some(if personalized_discovery_enabled {
                    "Discovery sync deferred; no work is currently eligible".to_string()
                } else {
                    "Discovery sync deferred; personalized discovery disabled; public feed only"
                        .to_string()
                }),
                summary_json,
            ));
        }

        Ok(JobExecutionOutcome::new(
            Some(if personalized_discovery_enabled {
                discovery_sync_evaluated_message(
                    library_context.subjects.len(),
                    effective_next_incremental,
                    now,
                )
            } else {
                format!(
                    "Discovery sync: personalized discovery disabled; public feed only; next public feed window at {}",
                    effective_next_public.to_rfc3339()
                )
            }),
            summary_json,
        )
        .idle_unless(did_work))
    }

    /// Write the discovery sync state when this run moved it. A run that only
    /// looked leaves the stored row alone.
    async fn store_changed_discovery_sync_state(
        &self,
        stored: Option<&DiscoverySyncStateRecord>,
        state: &DiscoverySyncStateRecord,
    ) -> AppResult<()> {
        if stored == Some(state) {
            return Ok(());
        }
        self.services
            .library
            .discovery
            .upsert_discovery_sync_state(state)
            .await
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "deferred discovery sync records the observed state and scheduling reason explicitly"
    )]
    async fn record_deferred_discovery_sync_run(
        &self,
        trigger_source: JobTriggerSource,
        defaults: &DiscoveryContextDefaults,
        state: &DiscoverySyncStateRecord,
        subject_count: usize,
        subject_fingerprint: Option<String>,
        observed_at: DateTime<Utc>,
        reason: &str,
    ) -> AppResult<()> {
        let run = DiscoverySyncRunRecord {
            id: format!("deferred-{}", uuid::Uuid::new_v4()),
            kind: "deferred".to_string(),
            status: "deferred".to_string(),
            trigger_source: trigger_source.as_str().to_string(),
            region: defaults.region.clone(),
            language: defaults.language.clone(),
            subject_count: subject_count as i64,
            subject_fingerprint,
            previous_subject_fingerprint: state.last_subject_fingerprint.clone(),
            base_generation_id: state.last_success_generation_id.clone(),
            changed_subject_count: 0,
            affected_target_count: 0,
            smg_request_id: None,
            smg_status: None,
            discovery_index_watermark: None,
            page_count: None,
            item_count: None,
            facet_count: None,
            acknowledged_at: None,
            error_text: Some(reason.to_string()),
            started_at: Some(observed_at),
            completed_at: Some(observed_at),
            created_at: observed_at,
            updated_at: observed_at,
        };
        self.services
            .library
            .discovery
            .upsert_discovery_sync_run(&run)
            .await
    }

    async fn catch_up_discovery_context_dirty_state(
        &self,
        state: &mut DiscoverySyncStateRecord,
        now: DateTime<Utc>,
    ) -> AppResult<usize> {
        let start_sequence = state.last_seen_domain_event_sequence.unwrap_or_default();
        let mut after_sequence = start_sequence;
        let mut max_seen_sequence = after_sequence;
        let mut subject_change_count = 0usize;
        let event_types = discovery_context_dirty_event_types();

        for _ in 0..DISCOVERY_SYNC_DOMAIN_EVENT_CATCH_UP_MAX_BATCHES {
            let events = self
                .services
                .events
                .domain_events
                .list(&DomainEventFilter {
                    after_sequence: Some(after_sequence),
                    event_types: Some(event_types.clone()),
                    limit: DISCOVERY_SYNC_DOMAIN_EVENT_CATCH_UP_BATCH_LIMIT,
                    ..DomainEventFilter::default()
                })
                .await?;
            if events.is_empty() {
                break;
            }

            let batch_len = events.len();
            for event in events {
                after_sequence = after_sequence.max(event.sequence);
                max_seen_sequence = max_seen_sequence.max(event.sequence);
                let pending_change =
                    pending_context_change_from_domain_event(DISCOVERY_DEFAULT_SCOPE_KEY, &event)?;
                if let Some(change) = pending_change {
                    subject_change_count += 1;
                    mark_discovery_context_dirty(state, event.occurred_at);
                    if state.last_success_generation_id.is_some() {
                        let existing = self
                            .services
                            .library
                            .discovery
                            .get_pending_discovery_context_change(&change.id)
                            .await?;
                        match coalesce_pending_context_change(existing.as_ref(), change)? {
                            Some(change) => {
                                self.services
                                    .library
                                    .discovery
                                    .upsert_pending_discovery_context_change(&change)
                                    .await?;
                            }
                            None => {
                                if let Some(existing) = existing.as_ref() {
                                    self.services
                                        .library
                                        .discovery
                                        .delete_pending_discovery_context_change(&existing.id)
                                        .await?;
                                }
                            }
                        }
                    } else {
                        extend_discovery_bootstrap_quiet_window(state, event.occurred_at);
                    }
                } else if discovery_scan_boundary_event(&event) && state.dirty_since.is_some() {
                    state.dirty_reason_mask |= DISCOVERY_DIRTY_REASON_SCAN_BOUNDARY;
                }
            }

            if batch_len < DISCOVERY_SYNC_DOMAIN_EVENT_CATCH_UP_BATCH_LIMIT {
                break;
            }
        }

        if max_seen_sequence > start_sequence {
            state.last_seen_domain_event_sequence = Some(
                state
                    .last_seen_domain_event_sequence
                    .unwrap_or_default()
                    .max(max_seen_sequence),
            );
            state.updated_at = now;
        }

        Ok(subject_change_count)
    }

    async fn retry_unacked_discovery_context_snapshot_acks(
        &self,
        state: &mut DiscoverySyncStateRecord,
        now: DateTime<Utc>,
    ) -> AppResult<Option<DiscoveryAckRecoveryRunSummary>> {
        let mut runs = self
            .services
            .library
            .discovery
            .list_unacked_discovery_context_snapshot_runs(10)
            .await?;
        if runs.is_empty() {
            return Ok(None);
        }

        let mut summary = DiscoveryAckRecoveryRunSummary {
            attempted: 0,
            acknowledged: 0,
            failed_run_id: None,
            next_retry_at: None,
        };

        for run in &mut runs {
            let Some(request_id) = run.smg_request_id.clone() else {
                continue;
            };
            summary.attempted += 1;
            match self
                .services
                .library
                .metadata_gateway
                .acknowledge_discovery_context_snapshot(&request_id)
                .await
            {
                Ok(_) => {
                    run.acknowledged_at = Some(now);
                    run.status = "complete".to_string();
                    run.error_text = None;
                    run.updated_at = now;
                    self.services
                        .library
                        .discovery
                        .upsert_discovery_sync_run(run)
                        .await?;
                    discovery_reset_transient_failure_count(state);
                    summary.acknowledged += 1;
                }
                Err(error) => {
                    let failed_at = now;
                    let retry_at = discovery_transient_retry_after(state, failed_at);
                    run.status = "warning".to_string();
                    run.error_text = Some(format!(
                        "local discovery snapshot committed but SMG ack retry failed: {error}"
                    ));
                    run.updated_at = failed_at;
                    self.services
                        .library
                        .discovery
                        .upsert_discovery_sync_run(run)
                        .await?;
                    state.backoff_until = Some(retry_at);
                    state.updated_at = failed_at;
                    summary.failed_run_id = Some(run.id.clone());
                    summary.next_retry_at = Some(retry_at.to_rfc3339());
                    break;
                }
            }
        }

        if summary.attempted == 0 {
            Ok(None)
        } else {
            Ok(Some(summary))
        }
    }

    async fn execute_discovery_public_feed(
        &self,
        trigger_source: JobTriggerSource,
        defaults: &DiscoveryContextDefaults,
        state: &mut DiscoverySyncStateRecord,
        started_at: DateTime<Utc>,
    ) -> AppResult<DiscoveryPublicFeedRunSummary> {
        let run_id = format!("public-feed-{}", uuid::Uuid::new_v4());
        let mut run = DiscoverySyncRunRecord {
            id: run_id.clone(),
            kind: "public_feed".to_string(),
            status: "running".to_string(),
            trigger_source: trigger_source.as_str().to_string(),
            region: defaults.region.clone(),
            language: defaults.language.clone(),
            subject_count: 0,
            subject_fingerprint: None,
            previous_subject_fingerprint: None,
            base_generation_id: None,
            changed_subject_count: 0,
            affected_target_count: 0,
            smg_request_id: None,
            smg_status: None,
            discovery_index_watermark: None,
            page_count: None,
            item_count: None,
            facet_count: None,
            acknowledged_at: None,
            error_text: None,
            started_at: Some(started_at),
            completed_at: None,
            created_at: started_at,
            updated_at: started_at,
        };
        self.services
            .library
            .discovery
            .upsert_discovery_sync_run(&run)
            .await?;

        let input = defaults.public_feed_input();
        let result = match tokio::time::timeout(
            std::time::Duration::from_secs(DISCOVERY_PUBLIC_FEED_REQUEST_TIMEOUT_SECONDS),
            self.services
                .library
                .metadata_gateway
                .discover_public_feed(&input),
        )
        .await
        {
            Ok(Ok(result)) => result,
            Ok(Err(error)) => {
                self.fail_discovery_sync_run(&mut run, &error.to_string())
                    .await?;
                let failed_at = self.runtime.environment.now();
                let retry_at = discovery_transient_retry_after(state, failed_at);
                discovery_schedule_public_feed_retry(state, retry_at);
                state.updated_at = failed_at;
                return Ok(DiscoveryPublicFeedRunSummary {
                    run_id,
                    committed: false,
                    section_count: 0,
                    item_count: 0,
                });
            }
            Err(_) => {
                let error = format!(
                    "SMG discovery public feed request timed out after {DISCOVERY_PUBLIC_FEED_REQUEST_TIMEOUT_SECONDS}s"
                );
                self.fail_discovery_sync_run(&mut run, &error).await?;
                let failed_at = self.runtime.environment.now();
                let retry_at = discovery_transient_retry_after(state, failed_at);
                discovery_schedule_public_feed_retry(state, retry_at);
                state.updated_at = failed_at;
                return Ok(DiscoveryPublicFeedRunSummary {
                    run_id,
                    committed: false,
                    section_count: 0,
                    item_count: 0,
                });
            }
        };

        let completed_at = self.runtime.environment.now();
        let sections = public_feed_section_records(&run_id, &result, completed_at)?;
        let items = public_feed_item_records(&run_id, &result, completed_at)?;
        let facet_count = result
            .sections
            .iter()
            .filter(|section| {
                !section
                    .section_type
                    .trim()
                    .eq_ignore_ascii_case("COMPLETE_THE_COLLECTION")
            })
            .map(|section| section.facets.len() as i64)
            .sum::<i64>();

        run.status = "complete".to_string();
        run.smg_status = Some("COMPLETE".to_string());
        run.page_count = Some(sections.len() as i32);
        run.item_count = Some(items.len() as i64);
        run.facet_count = Some(facet_count);
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;

        state.last_public_feed_generation_id = Some(run_id.clone());
        state.last_public_feed_completed_at = Some(completed_at);
        state.next_public_feed_eligible_at = Some(
            completed_at
                + chrono::Duration::seconds(
                    DISCOVERY_SYNC_DAILY_BACKSTOP_SECONDS + state.public_feed_jitter_seconds,
                ),
        );
        state.updated_at = completed_at;

        let section_count = sections.len() as i64;
        let item_count = items.len() as i64;
        self.services
            .library
            .discovery
            .commit_discovery_public_feed(&DiscoveryPublicFeedCommit {
                state: state.clone(),
                run: run.clone(),
                sections,
                items,
            })
            .await?;

        Ok(DiscoveryPublicFeedRunSummary {
            run_id,
            committed: true,
            section_count,
            item_count,
        })
    }

    async fn renew_discovery_sync_lease(&self, lease_owner_id: &str) -> AppResult<bool> {
        let now = self.runtime.environment.now();
        self.services
            .library
            .discovery
            .renew_discovery_sync_lease(
                DISCOVERY_DEFAULT_SCOPE_KEY,
                lease_owner_id,
                now + chrono::Duration::seconds(DISCOVERY_SYNC_LEASE_SECONDS),
                now,
            )
            .await
    }

    async fn execute_discovery_context_snapshot(
        &self,
        trigger_source: JobTriggerSource,
        defaults: &DiscoveryContextDefaults,
        library_context: &DiscoveryLibraryContext,
        state: &mut DiscoverySyncStateRecord,
        lease_owner_id: &str,
        started_at: DateTime<Utc>,
    ) -> AppResult<DiscoveryContextSnapshotRunSummary> {
        let mut resumed_run = None;
        if let Some(run_id) = state.inflight_context_snapshot_run_id.clone() {
            let presentation_current = self
                .services
                .library
                .discovery
                .discovery_run_matches_presentation(&run_id)
                .await?;
            match self
                .services
                .library
                .discovery
                .get_discovery_sync_run(&run_id)
                .await?
            {
                Some(run)
                    if presentation_current
                        && run.smg_request_id.is_some()
                        && crate::normalize_metadata_language_code(&run.language).as_deref()
                            == Some(defaults.language.as_str())
                        && run.region == defaults.region =>
                {
                    resumed_run = Some(run);
                }
                _ => {
                    state.inflight_context_snapshot_run_id = None;
                    state.inflight_subject_fingerprint = None;
                    state.inflight_domain_event_sequence = None;
                }
            }
        }

        let (run_id, mut run, request_id) = if let Some(mut run) = resumed_run {
            run.status = "running".to_string();
            run.error_text = None;
            run.updated_at = started_at;
            let request_id = run
                .smg_request_id
                .clone()
                .expect("resumed discovery snapshot run has request id");
            (run.id.clone(), run, request_id)
        } else {
            let run_id = format!("context-snapshot-{}", uuid::Uuid::new_v4());
            let mut run = DiscoverySyncRunRecord {
                id: run_id.clone(),
                kind: "context_snapshot".to_string(),
                status: "running".to_string(),
                trigger_source: trigger_source.as_str().to_string(),
                region: defaults.region.clone(),
                language: defaults.language.clone(),
                subject_count: library_context.subjects.len() as i64,
                subject_fingerprint: Some(library_context.fingerprint.clone()),
                previous_subject_fingerprint: state.last_subject_fingerprint.clone(),
                base_generation_id: None,
                changed_subject_count: 0,
                affected_target_count: 0,
                smg_request_id: None,
                smg_status: None,
                discovery_index_watermark: None,
                page_count: None,
                item_count: None,
                facet_count: None,
                acknowledged_at: None,
                error_text: None,
                started_at: Some(started_at),
                completed_at: None,
                created_at: started_at,
                updated_at: started_at,
            };
            self.services
                .library
                .discovery
                .upsert_discovery_sync_run(&run)
                .await?;

            let submit_input = library_context.snapshot_submit_input(defaults);
            let submit_result = match self
                .services
                .library
                .metadata_gateway
                .submit_discovery_context_snapshot(&submit_input)
                .await
            {
                Ok(result) => result,
                Err(error) => {
                    let failed_at = self.runtime.environment.now();
                    run.status = "deferred".to_string();
                    run.error_text = Some(format!("SMG discovery snapshot submit failed: {error}"));
                    run.completed_at = Some(failed_at);
                    run.updated_at = failed_at;
                    let retry_at = discovery_transient_retry_after(state, failed_at);
                    discovery_schedule_context_snapshot_retry(state, retry_at);
                    state.updated_at = failed_at;
                    self.services
                        .library
                        .discovery
                        .upsert_discovery_sync_run(&run)
                        .await?;
                    return Ok(DiscoveryContextSnapshotRunSummary {
                        run_id,
                        committed: false,
                        smg_request_id: None,
                        smg_status: run.smg_status.clone(),
                        page_count: 0,
                        item_count: 0,
                        facet_count: 0,
                    });
                }
            };

            let now = self.runtime.environment.now();
            run.smg_status = Some(submit_result.status.clone());
            run.smg_request_id = submit_result.request_id.clone();
            run.updated_at = now;

            let Some(request_id) = submit_result.request_id.clone() else {
                run.status = "deferred".to_string();
                run.error_text = Some("SMG discovery snapshot was not accepted".to_string());
                run.completed_at = Some(now);
                let retry_at = discovery_retry_after(now, submit_result.retry_after_seconds);
                discovery_schedule_context_snapshot_retry(state, retry_at);
                state.updated_at = now;
                self.services
                    .library
                    .discovery
                    .upsert_discovery_sync_run(&run)
                    .await?;
                return Ok(DiscoveryContextSnapshotRunSummary {
                    run_id,
                    committed: false,
                    smg_request_id: None,
                    smg_status: run.smg_status.clone(),
                    page_count: 0,
                    item_count: 0,
                    facet_count: 0,
                });
            };

            state.inflight_context_snapshot_run_id = Some(run_id.clone());
            state.inflight_subject_fingerprint = Some(library_context.fingerprint.clone());
            state.inflight_domain_event_sequence = state.last_seen_domain_event_sequence;
            state.updated_at = now;
            self.services
                .library
                .discovery
                .upsert_discovery_sync_run(&run)
                .await?;
            (run_id, run, request_id)
        };

        let status_result = match self
            .services
            .library
            .metadata_gateway
            .discovery_context_snapshot_status(&request_id)
            .await
        {
            Ok(result) => result,
            Err(error) => {
                let failed_at = self.runtime.environment.now();
                run.status = "deferred".to_string();
                run.error_text = Some(format!("SMG discovery snapshot status failed: {error}"));
                run.completed_at = Some(failed_at);
                run.updated_at = failed_at;
                let retry_at = discovery_transient_retry_after(state, failed_at);
                discovery_schedule_context_snapshot_retry(state, retry_at);
                state.updated_at = failed_at;
                self.services
                    .library
                    .discovery
                    .upsert_discovery_sync_run(&run)
                    .await?;
                return Ok(DiscoveryContextSnapshotRunSummary {
                    run_id,
                    committed: false,
                    smg_request_id: Some(request_id),
                    smg_status: run.smg_status.clone(),
                    page_count: 0,
                    item_count: 0,
                    facet_count: 0,
                });
            }
        };

        let status_checked_at = self.runtime.environment.now();
        run.smg_status = Some(status_result.status.clone());
        run.discovery_index_watermark =
            non_empty_discovery_string(status_result.discovery_index_watermark.as_str());
        run.page_count = Some(status_result.page_count);
        run.item_count = Some(i64::from(status_result.item_count));
        run.facet_count = Some(i64::from(status_result.facet_count));
        run.updated_at = status_checked_at;

        if !discovery_status_is(&status_result.status, "COMPLETE") {
            run.status = if discovery_snapshot_status_is_terminal(&status_result.status) {
                "failed".to_string()
            } else {
                "deferred".to_string()
            };
            run.error_text = Some(format!(
                "SMG discovery snapshot status is {}",
                status_result.status
            ));
            run.completed_at = Some(status_checked_at);
            state.inflight_subject_fingerprint = Some(library_context.fingerprint.clone());
            let retry_at =
                discovery_retry_after(status_checked_at, status_result.retry_after_seconds);
            discovery_schedule_context_snapshot_retry(state, retry_at);
            if discovery_snapshot_status_is_polling(&status_result.status) {
                state.inflight_context_snapshot_run_id = Some(run_id.clone());
                state.inflight_subject_fingerprint = Some(library_context.fingerprint.clone());
            } else {
                state.inflight_context_snapshot_run_id = None;
                state.inflight_subject_fingerprint = None;
                state.inflight_domain_event_sequence = None;
            }
            state.updated_at = status_checked_at;
            self.services
                .library
                .discovery
                .upsert_discovery_sync_run(&run)
                .await?;
            return Ok(DiscoveryContextSnapshotRunSummary {
                run_id,
                committed: false,
                smg_request_id: Some(request_id),
                smg_status: run.smg_status.clone(),
                page_count: status_result.page_count,
                item_count: i64::from(status_result.item_count),
                facet_count: i64::from(status_result.facet_count),
            });
        }

        if !self.renew_discovery_sync_lease(lease_owner_id).await? {
            let failed_at = self.runtime.environment.now();
            run.status = "deferred".to_string();
            run.error_text = Some("discovery sync lease was lost before page fetch".to_string());
            run.completed_at = Some(failed_at);
            run.updated_at = failed_at;
            let retry_at = discovery_transient_retry_after(state, failed_at);
            discovery_schedule_context_snapshot_retry(state, retry_at);
            state.updated_at = failed_at;
            self.services
                .library
                .discovery
                .upsert_discovery_sync_run(&run)
                .await?;
            return Ok(DiscoveryContextSnapshotRunSummary {
                run_id,
                committed: false,
                smg_request_id: Some(request_id),
                smg_status: run.smg_status.clone(),
                page_count: status_result.page_count,
                item_count: i64::from(status_result.item_count),
                facet_count: i64::from(status_result.facet_count),
            });
        }

        let subject_provenance = library_context.subject_provenance_by_key();
        let mut snapshot_records = SnapshotRecords::new(&run_id, &subject_provenance);
        for page_number in 1..=status_result.page_count.max(0) {
            let page = match self
                .services
                .library
                .metadata_gateway
                .discovery_context_snapshot_page(&request_id, page_number)
                .await
            {
                Ok(page) => page,
                Err(error) => {
                    let failed_at = self.runtime.environment.now();
                    run.status = "deferred".to_string();
                    run.error_text =
                        Some(format!("SMG discovery snapshot page fetch failed: {error}"));
                    run.completed_at = Some(failed_at);
                    run.updated_at = failed_at;
                    state.inflight_context_snapshot_run_id = Some(run_id.clone());
                    state.inflight_subject_fingerprint = Some(library_context.fingerprint.clone());
                    let retry_at = discovery_transient_retry_after(state, failed_at);
                    discovery_schedule_context_snapshot_retry(state, retry_at);
                    state.updated_at = failed_at;
                    self.services
                        .library
                        .discovery
                        .upsert_discovery_sync_run(&run)
                        .await?;
                    return Ok(DiscoveryContextSnapshotRunSummary {
                        run_id,
                        committed: false,
                        smg_request_id: Some(request_id),
                        smg_status: run.smg_status.clone(),
                        page_count: status_result.page_count,
                        item_count: i64::from(status_result.item_count),
                        facet_count: i64::from(status_result.facet_count),
                    });
                }
            };
            snapshot_records.push_page(page)?;
        }

        if !self.renew_discovery_sync_lease(lease_owner_id).await? {
            let failed_at = self.runtime.environment.now();
            run.status = "deferred".to_string();
            run.error_text =
                Some("discovery sync lease was lost before snapshot commit".to_string());
            run.completed_at = Some(failed_at);
            run.updated_at = failed_at;
            let retry_at = discovery_transient_retry_after(state, failed_at);
            discovery_schedule_context_snapshot_retry(state, retry_at);
            state.updated_at = failed_at;
            self.services
                .library
                .discovery
                .upsert_discovery_sync_run(&run)
                .await?;
            return Ok(DiscoveryContextSnapshotRunSummary {
                run_id,
                committed: false,
                smg_request_id: Some(request_id),
                smg_status: run.smg_status.clone(),
                page_count: status_result.page_count,
                item_count: i64::from(status_result.item_count),
                facet_count: i64::from(status_result.facet_count),
            });
        }

        let completed_at = self.runtime.environment.now();
        let (items, facets) = snapshot_records.finish(completed_at);
        let submitted_subjects = library_context.submitted_subject_records(&run_id)?;

        run.status = "complete".to_string();
        run.discovery_index_watermark =
            non_empty_discovery_string(status_result.discovery_index_watermark.as_str());
        run.page_count = Some(status_result.page_count);
        run.item_count = Some(items.len() as i64);
        run.facet_count = Some(facets.len() as i64);
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;

        state.last_success_generation_id = Some(run_id.clone());
        state.last_subject_fingerprint = Some(library_context.fingerprint.clone());
        state.last_context_snapshot_completed_at = Some(completed_at);
        state.next_context_snapshot_eligible_at = Some(
            completed_at
                + chrono::Duration::seconds(
                    DISCOVERY_SYNC_DAILY_BACKSTOP_SECONDS + state.context_jitter_seconds,
                ),
        );
        state.next_incremental_reload_eligible_at = Some(next_hash_jittered_bucket(
            completed_at,
            state.incremental_reload_jitter_seconds,
        ));
        let clear_pending_through_sequence = state.inflight_domain_event_sequence;
        let submitted_fingerprint_still_current = state
            .inflight_subject_fingerprint
            .as_deref()
            .is_some_and(|fingerprint| fingerprint == library_context.fingerprint);
        let has_newer_dirty_events = match (
            state.last_seen_domain_event_sequence,
            clear_pending_through_sequence,
        ) {
            (Some(last_seen), Some(captured)) => last_seen > captured,
            _ => false,
        };
        if !has_newer_dirty_events && submitted_fingerprint_still_current {
            state.dirty_since = None;
            state.dirty_reason_mask = 0;
        }
        state.bootstrap_started_at = None;
        state.bootstrap_quiet_until = None;
        state.backoff_until = None;
        discovery_reset_transient_failure_count(state);
        state.inflight_context_snapshot_run_id = None;
        state.inflight_subject_fingerprint = None;
        state.inflight_domain_event_sequence = None;
        state.updated_at = completed_at;

        let item_count = items.len() as i64;
        let facet_count = facets.len() as i64;
        self.services
            .library
            .discovery
            .commit_discovery_context_snapshot(&DiscoveryContextSnapshotCommit {
                state: state.clone(),
                run: run.clone(),
                submitted_subjects,
                items,
                facets,
                clear_pending_through_sequence,
            })
            .await?;

        match self
            .services
            .library
            .metadata_gateway
            .acknowledge_discovery_context_snapshot(&request_id)
            .await
        {
            Ok(_) => {
                let acknowledged_at = self.runtime.environment.now();
                run.acknowledged_at = Some(acknowledged_at);
                run.updated_at = acknowledged_at;
                self.services
                    .library
                    .discovery
                    .upsert_discovery_sync_run(&run)
                    .await?;
            }
            Err(error) => {
                let failed_at = self.runtime.environment.now();
                run.status = "warning".to_string();
                run.error_text = Some(format!(
                    "local discovery snapshot committed but SMG ack failed: {error}"
                ));
                run.updated_at = failed_at;
                state.backoff_until = Some(discovery_transient_retry_after(state, failed_at));
                state.updated_at = failed_at;
                self.services
                    .library
                    .discovery
                    .upsert_discovery_sync_run(&run)
                    .await?;
            }
        }

        Ok(DiscoveryContextSnapshotRunSummary {
            run_id,
            committed: true,
            smg_request_id: Some(request_id),
            smg_status: run.smg_status.clone(),
            page_count: status_result.page_count,
            item_count,
            facet_count,
        })
    }

    async fn execute_discovery_context_incremental(
        &self,
        trigger_source: JobTriggerSource,
        defaults: &DiscoveryContextDefaults,
        library_context: &DiscoveryLibraryContext,
        pending_changes: &[DiscoveryPendingContextChangeRecord],
        state: &mut DiscoverySyncStateRecord,
        started_at: DateTime<Utc>,
    ) -> AppResult<DiscoveryContextIncrementalRunSummary> {
        let run_id = format!("context-incremental-{}", uuid::Uuid::new_v4());
        let base_generation_id = state.last_success_generation_id.clone().ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::jobs::DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION,
                "discovery incremental requires an active generation",
            )
        })?;
        let previous_fingerprint = state.last_subject_fingerprint.clone().ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::jobs::DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT,
                "discovery incremental requires a previous fingerprint",
            )
        })?;
        let covered_sequence = pending_changes
            .iter()
            .filter_map(|change| change.last_seen_sequence)
            .max();
        let input = library_context.incremental_changes_input(
            defaults,
            pending_changes,
            &previous_fingerprint,
        )?;

        let mut run = DiscoverySyncRunRecord {
            id: run_id.clone(),
            kind: "context_incremental".to_string(),
            status: "running".to_string(),
            trigger_source: trigger_source.as_str().to_string(),
            region: defaults.region.clone(),
            language: defaults.language.clone(),
            subject_count: library_context.subjects.len() as i64,
            subject_fingerprint: Some(library_context.fingerprint.clone()),
            previous_subject_fingerprint: Some(previous_fingerprint),
            base_generation_id: Some(base_generation_id.clone()),
            changed_subject_count: pending_changes.len() as i64,
            affected_target_count: 0,
            smg_request_id: None,
            smg_status: None,
            discovery_index_watermark: None,
            page_count: None,
            item_count: None,
            facet_count: None,
            acknowledged_at: None,
            error_text: None,
            started_at: Some(started_at),
            completed_at: None,
            created_at: started_at,
            updated_at: started_at,
        };
        self.services
            .library
            .discovery
            .upsert_discovery_sync_run(&run)
            .await?;

        let result = match self
            .services
            .library
            .metadata_gateway
            .discovery_context_changes(&input)
            .await
        {
            Ok(result) => result,
            Err(error) => {
                let failed_at = self.runtime.environment.now();
                run.status = "deferred".to_string();
                run.error_text = Some(format!("SMG discovery incremental request failed: {error}"));
                run.completed_at = Some(failed_at);
                run.updated_at = failed_at;
                let retry_at = discovery_transient_retry_after(state, failed_at);
                discovery_schedule_incremental_retry(state, retry_at);
                state.updated_at = failed_at;
                self.services
                    .library
                    .discovery
                    .upsert_discovery_sync_run(&run)
                    .await?;
                return Ok(DiscoveryContextIncrementalRunSummary {
                    run_id,
                    committed: false,
                    smg_status: run.smg_status.clone(),
                    changed_subject_count: run.changed_subject_count,
                    affected_target_count: run.affected_target_count,
                    item_count: 0,
                });
            }
        };

        let completed_at = self.runtime.environment.now();
        run.smg_status = Some(result.status.clone());
        run.discovery_index_watermark =
            non_empty_discovery_string(&result.discovery_index_watermark);
        run.changed_subject_count = i64::from(result.changed_subject_count);
        run.affected_target_count = result.affected_target_keys.len() as i64;
        run.item_count = Some(result.items.len() as i64);
        run.updated_at = completed_at;

        if !discovery_status_is(&result.status, "COMPLETE") {
            run.status = "deferred".to_string();
            run.error_text = Some(format!(
                "SMG discovery incremental status is {}",
                result.status
            ));
            run.completed_at = Some(completed_at);
            let retry_at = discovery_retry_after(completed_at, result.retry_after_seconds);
            discovery_schedule_incremental_retry(state, retry_at);
            state.updated_at = completed_at;
            self.services
                .library
                .discovery
                .upsert_discovery_sync_run(&run)
                .await?;
            return Ok(DiscoveryContextIncrementalRunSummary {
                run_id,
                committed: false,
                smg_status: run.smg_status.clone(),
                changed_subject_count: run.changed_subject_count,
                affected_target_count: run.affected_target_count,
                item_count: 0,
            });
        }

        let subject_provenance = library_context.subject_provenance_by_key();
        let items = incremental_item_records(
            &run_id,
            &base_generation_id,
            &result.items,
            &subject_provenance,
            completed_at,
        )?;
        let mut tombstone_target_keys = result
            .affected_target_keys
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        tombstone_target_keys.extend(result.items.iter().map(|item| item.target_key.clone()));
        let tombstone_target_keys = tombstone_target_keys.into_iter().collect::<Vec<_>>();

        run.status = "complete".to_string();
        run.item_count = Some(items.len() as i64);
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;

        state.last_subject_fingerprint = Some(library_context.fingerprint.clone());
        state.last_incremental_reload_completed_at = Some(completed_at);
        state.next_incremental_reload_eligible_at = Some(next_hash_jittered_bucket(
            completed_at,
            state.incremental_reload_jitter_seconds,
        ));
        let has_newer_dirty_events = match (state.last_seen_domain_event_sequence, covered_sequence)
        {
            (Some(last_seen), Some(covered)) => last_seen > covered,
            _ => false,
        };
        if !has_newer_dirty_events {
            state.dirty_since = None;
            state.dirty_reason_mask = 0;
        }
        state.backoff_until = None;
        discovery_reset_transient_failure_count(state);
        if let Some(sequence) = covered_sequence {
            state.last_seen_domain_event_sequence = Some(
                state
                    .last_seen_domain_event_sequence
                    .unwrap_or_default()
                    .max(sequence),
            );
        }
        state.updated_at = completed_at;

        let item_count = items.len() as i64;
        self.services
            .library
            .discovery
            .commit_discovery_context_incremental(&DiscoveryContextIncrementalCommit {
                state: state.clone(),
                run: run.clone(),
                items,
                tombstone_target_keys,
                clear_pending_through_sequence: covered_sequence,
            })
            .await?;

        Ok(DiscoveryContextIncrementalRunSummary {
            run_id,
            committed: true,
            smg_status: run.smg_status.clone(),
            changed_subject_count: run.changed_subject_count,
            affected_target_count: run.affected_target_count,
            item_count,
        })
    }

    async fn fail_discovery_sync_run(
        &self,
        run: &mut DiscoverySyncRunRecord,
        error_text: &str,
    ) -> AppResult<()> {
        let now = self.runtime.environment.now();
        run.status = "failed".to_string();
        run.error_text = Some(error_text.to_string());
        run.completed_at = Some(now);
        run.updated_at = now;
        self.services
            .library
            .discovery
            .upsert_discovery_sync_run(run)
            .await
    }

    /// Stable per-instance seed for schedule jitter. Named for its first
    /// consumer; every scheduled job that wants a deterministic offset uses it.
    pub(crate) async fn discovery_scheduler_seed(&self) -> AppResult<String> {
        if let Some(existing) = self.stored_scheduler_seed().await? {
            return Ok(existing);
        }

        // Several scheduled workers resolve the seed concurrently at startup.
        // The settings upsert is read-then-insert, so two first callers would
        // both miss the row and the second insert would trip the unique index
        // (seen on Postgres as a duplicate-key warning). Serialize creation
        // within this process and re-read under the lock; a loser of a race
        // across processes re-reads the winner's row after its insert fails.
        static SEED_CREATION: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
        let _creating = SEED_CREATION.lock().await;
        if let Some(existing) = self.stored_scheduler_seed().await? {
            return Ok(existing);
        }

        let seed = uuid::Uuid::new_v4().to_string();
        let value_json = scryer_codec::json::to_string(&seed)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        let inserted = self
            .services
            .config
            .settings
            .upsert_setting_json(
                SETTINGS_SCOPE_SYSTEM,
                SCHEDULER_INSTANCE_ID_KEY,
                None,
                value_json,
                "system",
                None,
            )
            .await;
        match inserted {
            Ok(()) => Ok(seed),
            Err(error) => match self.stored_scheduler_seed().await? {
                Some(existing) => Ok(existing),
                None => Err(error),
            },
        }
    }

    async fn stored_scheduler_seed(&self) -> AppResult<Option<String>> {
        Ok(self
            .read_setting_string_value(SCHEDULER_INSTANCE_ID_KEY, None)
            .await?
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty()))
    }

    pub(crate) async fn finish_job_run(
        &self,
        mut run: JobRunRecord,
        event_actor: DomainEventActor,
        summary_text: Option<String>,
        summary_json: Option<String>,
        library_scan_progress: Option<LibraryScanSession>,
        status_override: Option<JobRunStatus>,
    ) -> AppResult<()> {
        let completed_at = Utc::now();
        run.status = status_override.unwrap_or_else(|| {
            match library_scan_progress
                .as_ref()
                .map(|session| &session.status)
            {
                Some(LibraryScanStatus::Warning) => JobRunStatus::Warning,
                Some(LibraryScanStatus::Canceled) => JobRunStatus::Warning,
                Some(LibraryScanStatus::Failed) => JobRunStatus::Failed,
                _ => JobRunStatus::Completed,
            }
        });
        run.progress_json = Some(json!({ "status": run.status.as_str() }).to_string());
        run.summary_text = summary_text;
        run.summary_json = summary_json;
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        record_job_freshness_gauges(run.job_key, run.status, completed_at);
        let (ended, rerun, write_error) = self
            .end_job_run_in_store_and_tracker(&run, library_scan_progress)
            .await;
        let payload = if matches!(run.status, JobRunStatus::Failed) {
            DomainEventPayload::JobRunFailed(JobRunFailedEventData {
                run_id: run.id.clone(),
                job_key: run.job_key.as_str().to_string(),
                error_text: run.error_text.clone(),
            })
        } else {
            DomainEventPayload::JobRunCompleted(JobRunCompletedEventData {
                run_id: run.id.clone(),
                job_key: run.job_key.as_str().to_string(),
                summary_text: run.summary_text.clone(),
            })
        };
        let _ = self
            .append_domain_event(new_job_run_domain_event(
                event_actor,
                ended.id.clone(),
                payload,
            ))
            .await;
        if let Some(actor) = rerun {
            self.start_requested_rerun(actor, ended.job_key);
        }
        write_error.map_or(Ok(()), Err)
    }

    /// End a run that found nothing to do and was never recorded. The tracker
    /// drops it like any finished run, the jobs view shows the visit as an
    /// idle check, and a rerun asked for meanwhile still starts. Nothing is
    /// written.
    pub(crate) async fn end_idle_job_run(&self, mut run: JobRunRecord) {
        let completed_at = Utc::now();
        run.status = JobRunStatus::Completed;
        run.progress_json = Some(json!({ "status": run.status.as_str() }).to_string());
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        record_job_freshness_gauges(run.job_key, run.status, completed_at);
        let tracker = &self.runtime.jobs.job_run_tracker;
        tracker
            .record_idle_check(run.job_key, self.runtime.environment.now())
            .await;
        let rerun = tracker
            .upsert_active_run_taking_rerun(JobRun::from_record(&run, None))
            .await;
        if let Some(actor) = rerun {
            self.start_requested_rerun(actor, run.job_key);
        }
    }

    /// Store `run`, which has just reached a terminal status, and end it in
    /// the job run tracker.
    ///
    /// The tracker is the duplicate-start guard, so it is moved to the
    /// terminal state whether or not the store accepts the write: a run left
    /// active there would reject every later start of its job, and hold back
    /// any rerun requested meanwhile, until the process restarts. When the
    /// write fails, the tracker ends the run from `run` itself and the store
    /// error is handed back for the caller to report.
    ///
    /// Returns the run as it ended (the stored row, or `run` when the write
    /// failed), the rerun taken from the tracker, and the store error.
    async fn end_job_run_in_store_and_tracker(
        &self,
        run: &JobRunRecord,
        library_scan_progress: Option<LibraryScanSession>,
    ) -> (JobRunRecord, Option<User>, Option<AppError>) {
        let (ended, write_error) = match self.services.events.job_runs.update_job_run(run).await {
            Ok(updated) => (updated, None),
            Err(error) => {
                error!(
                    run_id = %run.id,
                    job_key = run.job_key.as_str(),
                    status = run.status.as_str(),
                    error = %error,
                    "could not store the end of a job run; ending it in the tracker anyway"
                );
                metrics::counter!(
                    JOB_RUN_TERMINAL_WRITE_FAILURES_TOTAL,
                    "job_key" => run.job_key.as_str()
                )
                .increment(1);
                (run.clone(), Some(error))
            }
        };
        let rerun = self
            .runtime
            .jobs
            .job_run_tracker
            .upsert_active_run_taking_rerun(JobRun::from_record(&ended, library_scan_progress))
            .await;
        (ended, rerun, write_error)
    }

    /// Start the run asked for while the one that just ended was active.
    /// Boxed with a named `Send` future so the job runner, which ends runs
    /// here, does not recurse into its own future type.
    fn start_requested_rerun(&self, actor: User, job_key: JobKey) {
        let app = self.clone();
        let start: std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> =
            Box::pin(async move {
                if let Err(error) = app.start_manual_job_run(&actor, job_key).await {
                    warn!(
                        job_key = job_key.as_str(),
                        error = %error,
                        "could not start a job run requested while the job was running"
                    );
                }
            });
        self.restore_coordinator().spawn_task(start);
    }

    pub(crate) async fn fail_job_run(
        &self,
        mut run: JobRunRecord,
        event_actor: DomainEventActor,
        error_text: String,
    ) -> AppResult<()> {
        let completed_at = Utc::now();
        run.status = JobRunStatus::Failed;
        run.progress_json = Some(json!({ "status": run.status.as_str() }).to_string());
        run.error_text = Some(error_text.clone());
        run.summary_text = Some(format!("Failed: {error_text}"));
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        record_job_freshness_gauges(run.job_key, run.status, completed_at);
        let (ended, rerun, write_error) = self.end_job_run_in_store_and_tracker(&run, None).await;
        let _ = self
            .append_domain_event(new_job_run_domain_event(
                event_actor,
                ended.id.clone(),
                DomainEventPayload::JobRunFailed(JobRunFailedEventData {
                    run_id: ended.id.clone(),
                    job_key: ended.job_key.as_str().to_string(),
                    error_text: ended.error_text.clone(),
                }),
            ))
            .await;
        if let Some(actor) = rerun {
            self.start_requested_rerun(actor, ended.job_key);
        }
        write_error.map_or(Ok(()), Err)
    }
}

/// Whether a scheduled run of `job_key` is recorded only when it did work or
/// failed. These jobs learn whether there is work by doing their pass, so a
/// gate ahead of the run cannot answer for them. The rest are recorded from
/// their start: either a gate already keeps idle ticks out, the work is long
/// enough to need a row a restart can find, or a person asked for it.
fn records_only_runs_with_work(job_key: JobKey) -> bool {
    match job_key {
        JobKey::BackgroundLibraryRefreshMovies
        | JobKey::BackgroundLibraryRefreshSeries
        | JobKey::BackgroundLibraryRefreshAnime
        | JobKey::ProwlarrSync
        | JobKey::RssSync
        | JobKey::SubtitleSearch
        | JobKey::PluginRegistryRefresh
        | JobKey::Housekeeping
        | JobKey::HealthChecks
        | JobKey::PendingReleaseProcessing
        | JobKey::StagedNzbPrune
        | JobKey::DiscoverySync
        | JobKey::LifecycleRuleEvaluation
        | JobKey::MediaServerSignalSync => true,
        JobKey::LibraryScanMovies
        | JobKey::LibraryScanSeries
        | JobKey::LibraryScanAnime
        | JobKey::SubtitleOcrBacklog
        | JobKey::AutoBackup
        | JobKey::FullHashBackfill
        | JobKey::ListSync
        | JobKey::ArtworkEncoding
        | JobKey::TitleImageCacheRefresh
        | JobKey::CustomJob
        | JobKey::TitleDeletion
        | JobKey::LibraryDeletion
        | JobKey::TitleRename
        | JobKey::MediaFileDeletion
        | JobKey::MediaFileRescore
        | JobKey::RecycleBinRestore
        | JobKey::RecycleBinPurge
        | JobKey::AcquisitionSearch
        | JobKey::ReleaseGrab
        | JobKey::ApplicationUpgrade
        | JobKey::LocationOperation
        | JobKey::SourceImport
        | JobKey::ExternalRuleImport
        | JobKey::DownloadImport
        | JobKey::ManualImport
        | JobKey::WantedWalk
        | JobKey::PosterOverlayReconcile
        | JobKey::MediaServerPlaybackReconcile
        | JobKey::TitleHydration
        | JobKey::BackupRestore
        | JobKey::InteractiveReleaseSearch
        | JobKey::ExternalImportWarmup
        | JobKey::Transcode => false,
    }
}

/// Whether this run is recorded only when it does work or fails. A run a
/// person started is always recorded: they are waiting for its answer.
fn recorded_only_with_work(job_key: JobKey, trigger_source: JobTriggerSource) -> bool {
    trigger_source != JobTriggerSource::Manual && records_only_runs_with_work(job_key)
}

/// The checks that are not healthy, for telling whether a run of the health
/// checks found anything different from the last one.
fn health_conditions(
    results: &[HealthCheckResult],
) -> std::collections::BTreeSet<(&str, &'static str, Option<&'static str>)> {
    results
        .iter()
        .filter(|result| {
            matches!(
                result.status,
                HealthCheckStatus::Warning | HealthCheckStatus::Error
            )
        })
        .map(|result| {
            (
                result.source.as_str(),
                result.status.as_str(),
                result.reason,
            )
        })
        .collect()
}

/// The registration every generically run job starts with. Jobs whose body
/// stops on its token are declared cancellable. A scheduled run of a job in
/// [`records_only_runs_with_work`] is recorded only when it does work.
pub(crate) fn generic_job_registration(
    job_key: JobKey,
    trigger_source: JobTriggerSource,
    actor_user_id: Option<String>,
    operation_type: Option<String>,
    event_actor: DomainEventActor,
) -> JobRunRegistration {
    let mut registration =
        JobRunRegistration::new(job_key, trigger_source, event_actor).owner(actor_user_id);
    if let Some(operation_type) = operation_type {
        registration = registration.operation_type(operation_type);
    }
    if job_honours_cancel(job_key) {
        registration = registration.cancellable();
    }
    if recorded_only_with_work(job_key, trigger_source) {
        registration = registration.recorded_only_with_work();
    }
    registration
}

/// Jobs whose body stops when its run's token is cancelled.
fn job_honours_cancel(job_key: JobKey) -> bool {
    matches!(
        job_key,
        JobKey::CustomJob
            | JobKey::Housekeeping
            | JobKey::ListSync
            | JobKey::SubtitleOcrBacklog
            | JobKey::LibraryScanMovies
            | JobKey::LibraryScanSeries
            | JobKey::LibraryScanAnime
    )
}

/// Job runs whose terminal status the job run store refused, labelled by job
/// key. Each one is a run the store still shows unfinished until the next
/// boot reconciles it, although the tracker has already ended it.
const JOB_RUN_TERMINAL_WRITE_FAILURES_TOTAL: &str = "scryer_job_run_terminal_write_failures_total";

/// Records the freshness gauges for a job run that has just reached a terminal
/// status.
///
/// Both terminal paths (`finish_job_run` and `fail_job_run`) go through here so
/// "when did this job last run, and when did it last succeed" is answered the
/// same way on both. Which statuses count as a success lives in
/// [`crate::metrics_support::job_completion_gauge_values`].
fn record_job_freshness_gauges(job_key: JobKey, status: JobRunStatus, completed_at: DateTime<Utc>) {
    for (name, value) in crate::metrics_support::job_completion_gauge_values(status, completed_at) {
        metrics::gauge!(name, "job_key" => job_key.as_str()).set(value);
    }
}

pub async fn start_background_library_refresh_loop(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
) {
    if !background_library_refresh_enabled() {
        info!(
            "background library refresh loop is disabled (SCRYER_BACKGROUND_LIBRARY_REFRESH=false)"
        );
        return;
    }
    app.runtime
        .jobs
        .service_tracker
        .register(crate::ServiceKey::LibraryRefresh);

    let scheduler_seed = match app.discovery_scheduler_seed().await {
        Ok(seed) => seed,
        Err(error) => {
            warn!(
                error = %error,
                "background library refresh scheduler seed unavailable; using ephemeral seed"
            );
            uuid::Uuid::new_v4().to_string()
        }
    };

    for job_key in [
        JobKey::BackgroundLibraryRefreshMovies,
        JobKey::BackgroundLibraryRefreshSeries,
        JobKey::BackgroundLibraryRefreshAnime,
    ] {
        let app = app.clone();
        let token = token.child_token();
        let initial_delay_seconds =
            background_library_refresh_initial_delay_seconds(&scheduler_seed, job_key)
                .expect("background refresh job");
        app.restore_coordinator().clone().spawn_task(async move {
            run_background_library_refresh_worker(app, token, job_key, initial_delay_seconds).await;
        });
    }

    token.cancelled().await;
}

async fn run_background_library_refresh_worker(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
    job_key: JobKey,
    initial_delay_seconds: i64,
) {
    let initial_delay = initial_delay_seconds.max(1) as u64;
    let interval_seconds = job_key
        .interval_seconds()
        .unwrap_or(BACKGROUND_LIBRARY_REFRESH_INTERVAL_SECONDS)
        .max(1) as u64;
    let initial_next_run_at = Utc::now() + chrono::Duration::seconds(initial_delay as i64);
    app.advertise_job_next_run_at(job_key, initial_next_run_at)
        .await;

    tokio::select! {
        _ = token.cancelled() => return,
        _ = tokio::time::sleep(std::time::Duration::from_secs(initial_delay)) => {}
    }

    let services = app.runtime.jobs.service_tracker.clone();
    services.shared_busy(crate::ServiceKey::LibraryRefresh);
    match app
        .run_scheduled_job_now(job_key, JobTriggerSource::ScheduledStartup)
        .await
    {
        Ok(()) => services.shared_done(crate::ServiceKey::LibraryRefresh, None),
        Err(error) => {
            warn!(job_key = job_key.as_str(), error = %error, "startup background job failed");
            services.shared_done(crate::ServiceKey::LibraryRefresh, Some(&error.to_string()));
        }
    }

    let mut interval = tokio::time::interval(std::time::Duration::from_secs(interval_seconds));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    interval.tick().await;
    app.advertise_job_next_run_at(
        job_key,
        Utc::now() + chrono::Duration::seconds(interval_seconds as i64),
    )
    .await;

    loop {
        tokio::select! {
            _ = token.cancelled() => return,
            _ = interval.tick() => {
                app.advertise_job_next_run_at(
                    job_key,
                    Utc::now() + chrono::Duration::seconds(interval_seconds as i64),
                ).await;
                services.shared_busy(crate::ServiceKey::LibraryRefresh);
                match app
                    .run_scheduled_job_now(job_key, JobTriggerSource::ScheduledInterval)
                    .await
                {
                    Ok(()) => services.shared_done(crate::ServiceKey::LibraryRefresh, None),
                    Err(error) => {
                        warn!(job_key = job_key.as_str(), error = %error, "scheduled background job failed");
                        services.shared_done(crate::ServiceKey::LibraryRefresh, Some(&error.to_string()));
                    }
                }
            }
        }
    }
}

fn background_library_refresh_initial_delay_seconds(
    scheduler_seed: &str,
    job_key: JobKey,
) -> Option<i64> {
    let order = match job_key {
        JobKey::BackgroundLibraryRefreshMovies => 0,
        JobKey::BackgroundLibraryRefreshSeries => 1,
        JobKey::BackgroundLibraryRefreshAnime => 2,
        _ => return None,
    };

    let base = scheduler::stable_jitter_offset(
        scheduler_seed,
        "background_library_refresh",
        "base",
        std::time::Duration::from_secs(BACKGROUND_LIBRARY_REFRESH_INTERVAL_SECONDS as u64),
    )
    .as_secs() as i64;
    Some(
        (base + order * BACKGROUND_LIBRARY_REFRESH_STAGGER_SECONDS)
            .rem_euclid(BACKGROUND_LIBRARY_REFRESH_INTERVAL_SECONDS),
    )
}

fn job_key_library_facet(job_key: JobKey) -> Option<MediaFacet> {
    match job_key {
        JobKey::LibraryScanMovies | JobKey::BackgroundLibraryRefreshMovies => {
            Some(MediaFacet::Movie)
        }
        JobKey::LibraryScanSeries | JobKey::BackgroundLibraryRefreshSeries => {
            Some(MediaFacet::Series)
        }
        JobKey::LibraryScanAnime | JobKey::BackgroundLibraryRefreshAnime => Some(MediaFacet::Anime),
        _ => None,
    }
}

fn summary_text_from_library_scan(summary: &LibraryScanSummary) -> String {
    format!(
        "Scanned {}, imported {}, skipped {}, unmatched {}",
        summary.scanned, summary.imported, summary.skipped, summary.unmatched
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::runtime::{
        PluginAutoUpdateFailure, PluginAutoUpdateReport, PluginAutoUpdateUpgrade,
    };
    use chrono::TimeZone;

    #[test]
    fn plugin_catalog_refresh_outcome_is_unchanged_when_automation_does_nothing() {
        let outcome = plugin_registry_refresh_outcome(PluginAutoUpdateReport::default());

        assert_eq!(
            outcome.summary_text.as_deref(),
            Some("Plugin catalog refreshed")
        );
        assert!(outcome.summary_json.is_none());
        assert!(outcome.status_override.is_none());
    }

    #[test]
    fn plugin_catalog_refresh_outcome_reports_applied_updates() {
        let outcome = plugin_registry_refresh_outcome(PluginAutoUpdateReport {
            updated: vec![PluginAutoUpdateUpgrade {
                plugin_id: "alpha".to_string(),
                from_version: "1.2.3".to_string(),
                to_version: "1.2.4".to_string(),
            }],
            ..Default::default()
        });

        assert!(outcome.status_override.is_none());
        let summary_text = outcome.summary_text.expect("summary text");
        assert_eq!(
            summary_text,
            "Plugin catalog refreshed; auto-updated 1 plugin(s)"
        );
        let summary: serde_json::Value =
            scryer_codec::json::from_str(&outcome.summary_json.expect("summary json"))
                .expect("summary json parses");
        assert_eq!(summary["updated"][0]["pluginId"], "alpha");
        assert_eq!(summary["updated"][0]["fromVersion"], "1.2.3");
        assert_eq!(summary["updated"][0]["toVersion"], "1.2.4");
        assert!(
            summary["failed"]
                .as_array()
                .expect("failed array")
                .is_empty()
        );
        assert!(summary["error"].is_null());
    }

    #[test]
    fn plugin_catalog_refresh_outcome_warns_on_failures() {
        let outcome = plugin_registry_refresh_outcome(PluginAutoUpdateReport {
            failed: vec![PluginAutoUpdateFailure {
                plugin_id: "alpha".to_string(),
                error: "validation: boom".to_string(),
                rolled_back: false,
                rollback_error: Some("restore failed".to_string()),
            }],
            error: Some("catalog unavailable".to_string()),
            ..Default::default()
        });

        assert_eq!(outcome.status_override, Some(JobRunStatus::Warning));
        assert!(
            outcome
                .summary_text
                .expect("summary text")
                .contains("2 failed")
        );
        let summary: serde_json::Value =
            scryer_codec::json::from_str(&outcome.summary_json.expect("summary json"))
                .expect("summary json parses");
        assert_eq!(summary["failed"][0]["pluginId"], "alpha");
        assert_eq!(summary["failed"][0]["error"], "validation: boom");
        assert_eq!(summary["failed"][0]["rolledBack"], false);
        assert_eq!(summary["failed"][0]["rollbackError"], "restore failed");
        assert_eq!(summary["error"], "catalog unavailable");
    }

    #[test]
    fn discovery_next_run_ignores_the_incremental_bucket_before_the_first_snapshot() {
        // Before a personalized snapshot exists there is nothing to reload
        // incrementally, so the seed-jittered incremental bucket must not be
        // the wake reason — otherwise it can pre-empt the first-snapshot gate
        // the state scheduled. Once a snapshot exists it is a normal candidate.
        let now = Utc.timestamp_opt(10_000, 0).unwrap();
        let candidates = |incremental_reload_possible: bool| DiscoveryNextRunCandidates {
            next_incremental: now + chrono::Duration::seconds(37),
            incremental_reload_possible,
            personalized_enabled: true,
            next_context: now + chrono::Duration::seconds(358),
            next_public: now + chrono::Duration::days(1),
            bootstrap_quiet_until: None,
            backoff_until: None,
            scan_blocked_retry_at: None,
            pending_changes_quiet_at: None,
        };

        assert_eq!(
            discovery_next_run_at(now, candidates(false)),
            now + chrono::Duration::seconds(358),
            "first snapshot pending: the context gate wins even though the incremental bucket is earlier"
        );
        assert_eq!(
            discovery_next_run_at(now, candidates(true)),
            now + chrono::Duration::seconds(37),
            "after the first snapshot the incremental bucket is a normal wake candidate"
        );
    }

    #[test]
    fn discovery_next_run_settles_on_the_public_slot_when_personalized_is_disabled() {
        // With personalized discovery off, neither the incremental bucket nor
        // the context gate can do any work, so waking on either is pure waste.
        // The public feed slot is the only real candidate, including in the
        // fallback branch where every remaining candidate is already in the
        // past.
        let now = Utc.timestamp_opt(10_000, 0).unwrap();
        let next_public = now + chrono::Duration::days(1);
        let disabled = DiscoveryNextRunCandidates {
            next_incremental: now + chrono::Duration::seconds(37),
            incremental_reload_possible: true,
            personalized_enabled: false,
            next_context: now + chrono::Duration::seconds(358),
            next_public,
            bootstrap_quiet_until: Some(now + chrono::Duration::seconds(90)),
            backoff_until: None,
            scan_blocked_retry_at: Some(now + chrono::Duration::seconds(120)),
            pending_changes_quiet_at: Some(now + chrono::Duration::seconds(60)),
        };
        assert_eq!(
            discovery_next_run_at(now, disabled),
            next_public,
            "disabled: only the public feed slot is a wake reason"
        );

        let elapsed_public = now - chrono::Duration::seconds(5);
        let fallback = DiscoveryNextRunCandidates {
            next_incremental: now + chrono::Duration::seconds(37),
            incremental_reload_possible: true,
            personalized_enabled: false,
            next_context: now + chrono::Duration::seconds(358),
            next_public: elapsed_public,
            bootstrap_quiet_until: None,
            backoff_until: None,
            scan_blocked_retry_at: None,
            pending_changes_quiet_at: None,
        };
        assert_eq!(
            discovery_next_run_at(now, fallback),
            elapsed_public,
            "disabled fallback: the public slot, not the incremental bucket"
        );
    }

    #[test]
    fn background_library_refresh_initial_delays_are_staggered_by_facet() {
        let scheduler_seed = "stable-scheduler-seed";
        let movie = background_library_refresh_initial_delay_seconds(
            scheduler_seed,
            JobKey::BackgroundLibraryRefreshMovies,
        )
        .expect("movie delay");
        let series = background_library_refresh_initial_delay_seconds(
            scheduler_seed,
            JobKey::BackgroundLibraryRefreshSeries,
        )
        .expect("series delay");
        let anime = background_library_refresh_initial_delay_seconds(
            scheduler_seed,
            JobKey::BackgroundLibraryRefreshAnime,
        )
        .expect("anime delay");

        assert!((0..BACKGROUND_LIBRARY_REFRESH_INTERVAL_SECONDS).contains(&movie));
        assert!((0..BACKGROUND_LIBRARY_REFRESH_INTERVAL_SECONDS).contains(&series));
        assert!((0..BACKGROUND_LIBRARY_REFRESH_INTERVAL_SECONDS).contains(&anime));
        assert_eq!(
            (series - movie).rem_euclid(BACKGROUND_LIBRARY_REFRESH_INTERVAL_SECONDS),
            BACKGROUND_LIBRARY_REFRESH_STAGGER_SECONDS
        );
        assert_eq!(
            (anime - series).rem_euclid(BACKGROUND_LIBRARY_REFRESH_INTERVAL_SECONDS),
            BACKGROUND_LIBRARY_REFRESH_STAGGER_SECONDS
        );
    }

    #[test]
    fn discovery_sync_job_metadata_matches_dynamic_evaluator_contract() {
        assert_eq!(JobKey::DiscoverySync.as_str(), "discovery_sync");
        assert_eq!(JobKey::parse("discovery_sync"), Some(JobKey::DiscoverySync));
        assert_eq!(
            JobKey::DiscoverySync.schedule_kind(),
            JobScheduleKind::StartupAndInterval
        );
        assert_eq!(
            JobKey::DiscoverySync.schedule_description(),
            "Dynamic discovery evaluator with daily backstop"
        );
        assert_eq!(JobKey::DiscoverySync.interval_seconds(), Some(24 * 3600));
        assert_eq!(JobKey::DiscoverySync.initial_delay_seconds(), Some(30 * 60));
        assert!(ALL_JOB_KEYS.contains(&JobKey::DiscoverySync));
    }

    #[test]
    fn discovery_incremental_bucket_uses_next_jitter_slot_after_offset_passes() {
        let jitter = 2 * 60 * 60;
        let before_jitter = chrono::DateTime::from_timestamp(60 * 60, 0).expect("valid time");
        let after_jitter = chrono::DateTime::from_timestamp(3 * 60 * 60, 0).expect("valid time");

        assert_eq!(
            next_hash_jittered_bucket(before_jitter, jitter).timestamp(),
            jitter
        );
        assert_eq!(
            next_hash_jittered_bucket(after_jitter, jitter).timestamp(),
            DISCOVERY_SYNC_INCREMENTAL_CADENCE_SECONDS + jitter
        );
    }

    #[test]
    fn discovery_jitter_is_stable_and_stream_specific() {
        let first = discovery_jitter_seconds("instance-a", "incremental_reload", 4 * 60 * 60);
        let second = discovery_jitter_seconds("instance-a", "incremental_reload", 4 * 60 * 60);
        let different_stream = discovery_jitter_seconds("instance-a", "public_feed", 4 * 60 * 60);

        assert_eq!(first, second);
        assert_ne!(first, different_stream);
        assert!((0..4 * 60 * 60).contains(&first));
    }

    #[cfg(debug_assertions)]
    #[test]
    fn dev_library_graph_rebuild_reads_only_true_values() {
        for value in ["1", "true", " TRUE ", "yes", "on"] {
            assert!(dev_library_graph_rebuild_requested(Some(value)), "{value}");
        }
        for value in ["", "0", "false", "off", "rebuild"] {
            assert!(!dev_library_graph_rebuild_requested(Some(value)), "{value}");
        }
        assert!(!dev_library_graph_rebuild_requested(None));
    }
}
