use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::pin::Pin;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use chrono::{DateTime, NaiveDate, Utc};
use scryer_application::{IndexerDispatchGate, IndexerQueryStats, IndexerStatsTracker};

use crate::indexers::db::{
    IndexerMonthlyLimitRow, MonthlyUsageKind, UsageAdmission, UsageLimits, UsageWindow,
};
use crate::queries::sql_runtime::{SqlArg, SqlRuntime, StoreDatastore};

const INDEXER_REQUEST_ACCOUNTING_V2_STARTED_AT_KEY: &str =
    "indexer.request_accounting_v2_started_at";

const QUOTA_FLUSH_INTERVAL: Duration = Duration::from_millis(500);

struct IndexerEntry {
    indexer_name: String,
    queries: Vec<(DateTime<Utc>, bool)>,
    /// Timestamps of releases Scryer grabbed through this indexer. Shares the
    /// rolling 24-hour window and in-memory-only lifetime of `queries`; unlike
    /// `grab_current` below, this is Scryer's own count rather than a
    /// provider-reported quota reading, so it is never persisted.
    grabs: Vec<DateTime<Utc>>,
    api_current: Option<u32>,
    api_max: Option<u32>,
    grab_current: Option<u32>,
    grab_max: Option<u32>,
    /// Requests sent to this indexer in the current quota window. Mirrors the
    /// persisted `indexer_api_quotas.queries_today` so the dashboard can be
    /// read without touching the database, and is seeded from it at boot by
    /// [`InMemoryIndexerStatsTracker::hydrate`].
    api_requests_today: u32,
    /// UTC day the current `api_requests_today` window opened on.
    api_requests_window_started_on: Option<NaiveDate>,
}

impl IndexerEntry {
    fn new(indexer_name: &str) -> Self {
        Self {
            indexer_name: indexer_name.to_string(),
            queries: Vec::new(),
            grabs: Vec::new(),
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
            api_requests_today: 0,
            api_requests_window_started_on: None,
        }
    }

    /// Roll the request counter over when the UTC day has changed, matching
    /// the reset the persisted row performs on its next write.
    fn roll_request_window(&mut self, today: NaiveDate) {
        match self.api_requests_window_started_on {
            Some(started_on) if started_on >= today => {}
            Some(_) => {
                self.api_requests_today = 0;
                self.api_requests_window_started_on = Some(today);
            }
            None => self.api_requests_window_started_on = Some(today),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct PendingQuotaUpdate {
    api_current: Option<u32>,
    api_max: Option<u32>,
    grab_current: Option<u32>,
    grab_max: Option<u32>,
    /// Requests sent since the last flush. The only thing that advances the
    /// persisted `queries_today`.
    query_delta: u32,
}

impl PendingQuotaUpdate {
    fn merge(
        &mut self,
        api_current: Option<u32>,
        api_max: Option<u32>,
        grab_current: Option<u32>,
        grab_max: Option<u32>,
    ) {
        if api_current.is_some() {
            self.api_current = api_current;
        }
        if api_max.is_some() {
            self.api_max = api_max;
        }
        if grab_current.is_some() {
            self.grab_current = grab_current;
        }
        if grab_max.is_some() {
            self.grab_max = grab_max;
        }
        // Reporting a provider quota reading is not itself an API hit. Hits are
        // counted at the send site by `record_api_request_sent`; counting them
        // here too both double-counted successful searches and missed every
        // request that never produced a parsed response.
    }

    fn merge_request_sent(&mut self) {
        self.query_delta = self.query_delta.saturating_add(1);
    }

    fn is_empty(&self) -> bool {
        self.query_delta == 0
            && self.api_current.is_none()
            && self.api_max.is_none()
            && self.grab_current.is_none()
            && self.grab_max.is_none()
    }

    fn merge_requeued(&mut self, older: Self) {
        self.api_current = self.api_current.or(older.api_current);
        self.api_max = self.api_max.or(older.api_max);
        self.grab_current = self.grab_current.or(older.grab_current);
        self.grab_max = self.grab_max.or(older.grab_max);
        self.query_delta = self.query_delta.saturating_add(older.query_delta);
    }
}

/// The monthly and daily limits configured on one indexer, per counter.
/// `None` means no limit in that window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexerLimitValues {
    pub requests: UsageLimits,
    pub grabs: UsageLimits,
}

impl IndexerLimitValues {
    fn for_kind(self, kind: MonthlyUsageKind) -> UsageLimits {
        match kind {
            MonthlyUsageKind::Request => self.requests,
            MonthlyUsageKind::Grab => self.grabs,
        }
    }

    fn is_unlimited(self) -> bool {
        self.requests.is_unlimited() && self.grabs.is_unlimited()
    }
}

const USAGE_KINDS: [MonthlyUsageKind; 2] = [MonthlyUsageKind::Request, MonthlyUsageKind::Grab];
/// Monthly first, so a refusal by both limits reports the longer wait.
const USAGE_WINDOWS: [UsageWindow; 2] = [UsageWindow::Month, UsageWindow::Day];

#[derive(Default)]
struct MonthlyLimitState {
    /// Whether `limits` reflects the stored indexer configuration. Until it
    /// does, admission cannot tell a limited indexer from an unlimited one.
    loaded: bool,
    /// Advanced by every configuration change, so a load that raced one is
    /// discarded instead of overwriting the newer value.
    generation: u64,
    /// Indexers with at least one monthly or daily limit. Absent means
    /// unlimited.
    limits: HashMap<String, IndexerLimitValues>,
    /// The window and limit an admission was last refused for, per counter
    /// and window. While both still hold, further attempts are refused
    /// without another statement.
    refused: HashMap<(String, MonthlyUsageKind, UsageWindow), (NaiveDate, i64)>,
}

/// What admission knows about one indexer's limits for one counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MonthlyLimitLookup {
    /// The stored configuration has not been read yet.
    NotLoaded,
    Unlimited,
    Limited(UsageLimits),
}

/// In-memory copy of every indexer's monthly and daily limits, shared between
/// the indexer configuration store, which keeps it current on create, update
/// and delete, and the stats tracker, which consults it on every admission.
///
/// It exists so an indexer without a limit costs no database work per
/// request: the tracker reads the limits here and only issues a statement for
/// an indexer that has one.
#[derive(Clone, Default)]
pub struct IndexerMonthlyLimits {
    state: Arc<Mutex<MonthlyLimitState>>,
}

impl IndexerMonthlyLimits {
    fn state(&self) -> std::sync::MutexGuard<'_, MonthlyLimitState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Record the limits now stored for `indexer_id`.
    pub fn set(&self, indexer_id: &str, values: IndexerLimitValues) {
        let mut state = self.state();
        state.generation = state.generation.wrapping_add(1);
        if values.is_unlimited() {
            state.limits.remove(indexer_id);
        } else {
            state.limits.insert(indexer_id.to_string(), values);
        }
        for kind in USAGE_KINDS {
            for window in USAGE_WINDOWS {
                let key = (indexer_id.to_string(), kind, window);
                let still_refused = matches!(
                    (state.refused.get(&key), values.for_kind(kind).for_window(window)),
                    (Some((_, refused_limit)), Some(limit)) if *refused_limit == limit
                );
                if !still_refused {
                    state.refused.remove(&key);
                }
            }
        }
    }

    /// Drop everything known about a deleted indexer.
    pub fn forget(&self, indexer_id: &str) {
        let mut state = self.state();
        state.generation = state.generation.wrapping_add(1);
        state.limits.remove(indexer_id);
        for kind in USAGE_KINDS {
            for window in USAGE_WINDOWS {
                state
                    .refused
                    .remove(&(indexer_id.to_string(), kind, window));
            }
        }
    }

    fn lookup(&self, indexer_id: &str, kind: MonthlyUsageKind) -> MonthlyLimitLookup {
        let state = self.state();
        if !state.loaded {
            return MonthlyLimitLookup::NotLoaded;
        }
        match state
            .limits
            .get(indexer_id)
            .map(|values| values.for_kind(kind))
        {
            Some(limits) if !limits.is_unlimited() => MonthlyLimitLookup::Limited(limits),
            _ => MonthlyLimitLookup::Unlimited,
        }
    }

    fn generation(&self) -> u64 {
        self.state().generation
    }

    /// Install limits read from the datastore, unless the configuration
    /// changed after `generation` was taken. Returns whether they were kept.
    fn install(&self, generation: u64, rows: Vec<IndexerMonthlyLimitRow>) -> bool {
        let mut state = self.state();
        if state.generation != generation {
            return false;
        }
        state.limits = rows
            .into_iter()
            .map(|row| {
                (
                    row.indexer_id,
                    IndexerLimitValues {
                        requests: UsageLimits {
                            monthly: row.max_requests_per_month,
                            daily: row.max_requests_per_day,
                        },
                        grabs: UsageLimits {
                            monthly: row.max_grabs_per_month,
                            daily: row.max_grabs_per_day,
                        },
                    },
                )
            })
            .collect();
        state.loaded = true;
        true
    }

    fn is_refused(
        &self,
        indexer_id: &str,
        kind: MonthlyUsageKind,
        window: UsageWindow,
        window_start: NaiveDate,
        limit: i64,
    ) -> bool {
        self.state()
            .refused
            .get(&(indexer_id.to_string(), kind, window))
            == Some(&(window_start, limit))
    }

    fn remember_refusal(
        &self,
        indexer_id: &str,
        kind: MonthlyUsageKind,
        window: UsageWindow,
        window_start: NaiveDate,
        limit: i64,
    ) {
        self.state().refused.insert(
            (indexer_id.to_string(), kind, window),
            (window_start, limit),
        );
    }
}

/// Thread-safe indexer stats tracker with in-memory 24-hour rolling window
/// and optional SQLite persistence for API quota enforcement.
#[derive(Clone)]
pub struct InMemoryIndexerStatsTracker {
    entries: Arc<Mutex<HashMap<String, IndexerEntry>>>,
    datastore: Option<StoreDatastore>,
    pending_quota_updates: Arc<Mutex<BTreeMap<(String, NaiveDate), PendingQuotaUpdate>>>,
    /// Ensures an explicit shutdown drain cannot overlap the scheduled flush.
    quota_flush_lock: Arc<tokio::sync::Mutex<()>>,
    dispatch_gate: IndexerDispatchGate,
    quota_flush_scheduled: Arc<AtomicBool>,
    quota_runtime: Arc<Mutex<Option<tokio::runtime::Handle>>>,
    observation_started_at: Arc<Mutex<Option<String>>>,
    monthly_limits: IndexerMonthlyLimits,
}

impl Default for InMemoryIndexerStatsTracker {
    fn default() -> Self {
        Self::new(None)
    }
}

impl InMemoryIndexerStatsTracker {
    pub fn new(datastore: Option<StoreDatastore>) -> Self {
        Self {
            entries: Arc::new(Mutex::new(HashMap::new())),
            datastore,
            pending_quota_updates: Arc::new(Mutex::new(BTreeMap::new())),
            quota_flush_lock: Arc::new(tokio::sync::Mutex::new(())),
            dispatch_gate: IndexerDispatchGate::default(),
            quota_flush_scheduled: Arc::new(AtomicBool::new(false)),
            quota_runtime: Arc::new(Mutex::new(tokio::runtime::Handle::try_current().ok())),
            observation_started_at: Arc::new(Mutex::new(None)),
            monthly_limits: IndexerMonthlyLimits::default(),
        }
    }

    /// Share the monthly limits the indexer configuration store maintains, so
    /// a limit set, changed or cleared there takes effect on the next request.
    pub fn with_monthly_limits(mut self, monthly_limits: IndexerMonthlyLimits) -> Self {
        self.monthly_limits = monthly_limits;
        self
    }

    /// Seed the in-memory counters from the persisted quota rows.
    ///
    /// Called once at boot, before any indexer traffic. Without it the
    /// dashboard restarts at zero every time the process does while the
    /// indexer's own counter keeps climbing, which is exactly the discrepancy
    /// operators were reporting. Rows from an earlier UTC day are ignored: the
    /// window has already rolled over and the next persisted write resets them.
    pub async fn hydrate(&self) {
        self.quota_runtime_handle();
        let Some(datastore) = &self.datastore else {
            return;
        };
        if let Err(error) = self.load_monthly_limits(datastore).await {
            tracing::warn!(
                error = %error,
                "failed to load monthly indexer limits; the first indexer request retries"
            );
        }
        let quotas = match crate::queries::indexer::load_indexer_quotas(datastore).await {
            Ok(quotas) => quotas,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "failed to load persisted indexer quotas; API hit counts start from zero"
                );
                return;
            }
        };
        let observation_started_at = match SqlRuntime::fetch_optional(
            datastore.read_exec(),
            "SELECT CAST(settings_values.value_json AS TEXT) AS value_json
               FROM settings_values
               JOIN settings_definitions
                 ON settings_definitions.id = settings_values.setting_definition_id
              WHERE settings_definitions.category = {}
                AND settings_definitions.scope = {}
                AND settings_definitions.key_name = {}
                AND settings_values.scope = {}
                AND settings_values.scope_id IS NULL",
            &[
                SqlArg::Text("service".to_string()),
                SqlArg::Text("system".to_string()),
                SqlArg::Text(INDEXER_REQUEST_ACCOUNTING_V2_STARTED_AT_KEY.to_string()),
                SqlArg::Text("system".to_string()),
            ],
        )
        .await
        {
            Ok(Some(row)) => row
                .text("value_json")
                .ok()
                .and_then(|value| scryer_codec::json::from_str::<Option<String>>(&value).ok())
                .flatten(),
            Ok(None) => None,
            Err(error) => {
                tracing::warn!(error = %error, "failed to load indexer request accounting observation epoch");
                None
            }
        };
        *self.observation_started_at.lock().unwrap() = observation_started_at;

        let today = Utc::now().date_naive();
        let mut entries = self.entries.lock().unwrap();
        for quota in quotas {
            let window_started_on = quota
                .window_started_on
                .as_deref()
                .and_then(|day| day.parse::<NaiveDate>().ok());
            let entry = entries
                .entry(quota.indexer_id.clone())
                // The name is unknown until this indexer is first used; the
                // first send overwrites this placeholder.
                .or_insert_with(|| IndexerEntry::new(&quota.indexer_id));
            entry.api_current = quota.api_current;
            entry.api_max = quota.api_max;
            entry.grab_current = quota.grab_current;
            entry.grab_max = quota.grab_max;
            match window_started_on {
                Some(started_on) if started_on == today => {
                    entry.api_requests_today = quota.api_requests_today;
                    entry.api_requests_window_started_on = Some(started_on);
                }
                _ => {
                    entry.api_requests_today = 0;
                    entry.api_requests_window_started_on = Some(today);
                }
            }
        }
    }

    fn prune_old(entry: &mut IndexerEntry) {
        let cutoff = Utc::now() - chrono::Duration::hours(24);
        entry.queries.retain(|(ts, _)| *ts > cutoff);
        entry.grabs.retain(|ts| *ts > cutoff);
    }

    fn quota_runtime_handle(&self) -> Option<tokio::runtime::Handle> {
        let mut runtime = self.quota_runtime.lock().unwrap();
        if runtime.is_none() {
            *runtime = tokio::runtime::Handle::try_current().ok();
        }
        runtime.clone()
    }

    fn schedule_quota_flush(&self) {
        if self.datastore.is_none() {
            return;
        }
        // Legacy plugins invoke the tracker from ordinary worker threads. Use
        // the application runtime captured at construction or hydration there.
        let Some(runtime) = self.quota_runtime_handle() else {
            // Keep the updates queued for a later flush if no runtime has
            // been attached yet, without wedging the scheduled flag.
            return;
        };
        if self.quota_flush_scheduled.swap(true, Ordering::AcqRel) {
            return;
        }

        let tracker = self.clone();
        runtime.spawn(async move {
            tokio::time::sleep(QUOTA_FLUSH_INTERVAL).await;
            tracker.flush_pending_quota_updates().await;
        });
    }

    pub async fn flush_pending_quota_updates(&self) {
        let _flush_guard = self.quota_flush_lock.lock().await;
        let Some(datastore) = &self.datastore else {
            self.quota_flush_scheduled.store(false, Ordering::Release);
            return;
        };
        let datastore = datastore.clone();
        let updates = {
            let mut pending = self.pending_quota_updates.lock().unwrap();
            if pending.is_empty() {
                self.quota_flush_scheduled.store(false, Ordering::Release);
                return;
            }
            std::mem::take(&mut *pending)
        };

        let mut failed_updates = Vec::new();
        for ((indexer_id, sent_on), update) in updates {
            if update.is_empty() {
                continue;
            }
            if let Err(error) = crate::queries::indexer::upsert_indexer_quota(
                &datastore,
                &indexer_id,
                update.api_current,
                update.api_max,
                update.grab_current,
                update.grab_max,
                crate::queries::indexer::DailyRequestCount {
                    sent_on,
                    count: update.query_delta,
                },
            )
            .await
            {
                tracing::warn!(
                    indexer_id,
                    error = %error,
                    "failed to flush coalesced indexer quota update; requeueing"
                );
                failed_updates.push(((indexer_id, sent_on), update));
            }
        }

        if !failed_updates.is_empty() {
            let mut pending = self.pending_quota_updates.lock().unwrap();
            for (indexer_id, update) in failed_updates {
                pending
                    .entry(indexer_id)
                    .or_default()
                    .merge_requeued(update);
            }
        }

        self.quota_flush_scheduled.store(false, Ordering::Release);
        if !self.pending_quota_updates.lock().unwrap().is_empty() {
            self.schedule_quota_flush();
        }
    }

    /// Final, awaited drain for orderly shutdown. Call only after request
    /// producers have stopped; a failed write remains queued and is surfaced
    /// to the caller instead of being mistaken for durable accounting.
    pub async fn drain_pending_quota_updates(&self) -> scryer_application::AppResult<()> {
        self.flush_pending_quota_updates().await;
        if self.pending_quota_updates.lock().unwrap().is_empty() {
            Ok(())
        } else {
            Err(scryer_application::AppError::Repository(
                "indexer request accounting could not be persisted during shutdown".into(),
            ))
        }
    }

    /// Stop admitting new observed indexer HTTP dispatches before final drain.
    pub fn close_dispatch_gate(&self) {
        self.dispatch_gate.close();
    }

    /// Await completion of dispatches admitted before the gate was closed.
    pub async fn wait_for_admitted_dispatches(&self) {
        self.dispatch_gate.wait_for_idle().await;
    }
}

impl IndexerStatsTracker for InMemoryIndexerStatsTracker {
    fn dispatch_gate(&self) -> Option<IndexerDispatchGate> {
        Some(self.dispatch_gate.clone())
    }

    fn record_query(&self, indexer_id: &str, indexer_name: &str, success: bool) {
        let mut entries = self.entries.lock().unwrap();
        let entry = entries
            .entry(indexer_id.to_string())
            .or_insert_with(|| IndexerEntry::new(indexer_name));
        entry.indexer_name = indexer_name.to_string();
        entry.queries.push((Utc::now(), success));
        Self::prune_old(entry);
    }

    fn record_grab(&self, indexer_id: &str, indexer_name: &str) {
        let mut entries = self.entries.lock().unwrap();
        let entry = entries
            .entry(indexer_id.to_string())
            .or_insert_with(|| IndexerEntry::new(indexer_name));
        entry.indexer_name = indexer_name.to_string();
        entry.grabs.push(Utc::now());
        Self::prune_old(entry);
    }

    fn record_api_limits(
        &self,
        indexer_id: &str,
        api_current: Option<u32>,
        api_max: Option<u32>,
        grab_current: Option<u32>,
        grab_max: Option<u32>,
    ) {
        let mut entries = self.entries.lock().unwrap();
        if let Some(entry) = entries.get_mut(indexer_id) {
            if api_current.is_some() {
                entry.api_current = api_current;
            }
            if api_max.is_some() {
                entry.api_max = api_max;
            }
            if grab_current.is_some() {
                entry.grab_current = grab_current;
            }
            if grab_max.is_some() {
                entry.grab_max = grab_max;
            }
        }
        drop(entries);

        if self.datastore.is_some() {
            let mut pending = self.pending_quota_updates.lock().unwrap();
            pending
                .entry((indexer_id.to_string(), Utc::now().date_naive()))
                .or_default()
                .merge(api_current, api_max, grab_current, grab_max);
            drop(pending);
            self.schedule_quota_flush();
        }
    }

    fn record_api_request_sent(&self, indexer_id: &str, indexer_name: &str) {
        self.record_api_request_sent_on(indexer_id, indexer_name, Utc::now().date_naive());
    }

    fn record_api_request_sent_at(
        &self,
        indexer_id: &str,
        indexer_name: &str,
        dispatched_at: DateTime<Utc>,
    ) {
        self.record_api_request_sent_on(indexer_id, indexer_name, dispatched_at.date_naive());
    }

    fn admit_monthly_request<'a>(
        &'a self,
        indexer_id: &'a str,
        at: DateTime<Utc>,
    ) -> Pin<Box<dyn Future<Output = scryer_application::AppResult<()>> + Send + 'a>> {
        Box::pin(self.admit_monthly_usage(indexer_id, at, MonthlyUsageKind::Request))
    }

    fn admit_monthly_request_blocking(
        &self,
        indexer_id: &str,
        at: DateTime<Utc>,
    ) -> scryer_application::AppResult<()> {
        let kind = MonthlyUsageKind::Request;
        if self.datastore.is_none() {
            return Ok(());
        }
        // Decided from memory, so neither needs a runtime to wait on.
        let mut known_limits = None;
        match self.monthly_limits.lookup(indexer_id, kind) {
            MonthlyLimitLookup::Unlimited => return Ok(()),
            MonthlyLimitLookup::Limited(limits) => {
                if let Some(window) = self.refused_window_from_memory(indexer_id, kind, at, limits)
                {
                    return Err(usage_limit_reached(kind, window));
                }
                known_limits = Some(limits);
            }
            MonthlyLimitLookup::NotLoaded => {}
        }
        if tokio::runtime::Handle::try_current().is_ok() {
            // Blocking here would panic the runtime worker. Refuse instead:
            // async callers must use `admit_monthly_request`.
            tracing::error!(
                indexer_id,
                "blocking monthly indexer admission was called on an async runtime thread"
            );
            return Err(usage_accounting_unavailable(kind, known_limits));
        }
        let runtime = self
            .quota_runtime_handle()
            .ok_or_else(|| usage_accounting_unavailable(kind, known_limits))?;
        runtime.block_on(self.admit_monthly_usage(indexer_id, at, kind))
    }

    /// Admit one grab against the indexer's monthly and daily grab limits.
    ///
    /// A grab is followed by a fetch of the release from the indexer, which
    /// passes request admission. While one of the indexer's request limits is
    /// remembered as reached for its current window and limit, that fetch is
    /// already known to be refused, so the grab is refused here with the
    /// request reason before anything is counted: from memory, with no
    /// statement, and without spending a grab.
    ///
    /// This also refuses a grab that would not have contacted the indexer,
    /// such as a magnet link. That is accepted: an indexer at a request limit
    /// is treated as out of use until that window ends.
    fn admit_monthly_grab<'a>(
        &'a self,
        indexer_id: &'a str,
        at: DateTime<Utc>,
    ) -> Pin<Box<dyn Future<Output = scryer_application::AppResult<()>> + Send + 'a>> {
        Box::pin(async move {
            if self.datastore.is_some()
                && let MonthlyLimitLookup::Limited(request_limits) = self
                    .monthly_limits
                    .lookup(indexer_id, MonthlyUsageKind::Request)
                && let Some(window) = self.refused_window_from_memory(
                    indexer_id,
                    MonthlyUsageKind::Request,
                    at,
                    request_limits,
                )
            {
                return Err(usage_limit_reached(MonthlyUsageKind::Request, window));
            }
            self.admit_monthly_usage(indexer_id, at, MonthlyUsageKind::Grab)
                .await
        })
    }

    fn monthly_grab_refusal_remembered(&self, indexer_id: &str, at: DateTime<Utc>) -> bool {
        if self.datastore.is_none() {
            return false;
        }
        [MonthlyUsageKind::Grab, MonthlyUsageKind::Request]
            .into_iter()
            .any(|kind| match self.monthly_limits.lookup(indexer_id, kind) {
                MonthlyLimitLookup::Limited(limits) => self
                    .refused_window_from_memory(indexer_id, kind, at, limits)
                    .is_some(),
                MonthlyLimitLookup::Unlimited | MonthlyLimitLookup::NotLoaded => false,
            })
    }

    fn all_stats(&self) -> Vec<IndexerQueryStats> {
        self.collect_stats()
    }
}

impl InMemoryIndexerStatsTracker {
    /// Read the stored monthly limits into memory. A configuration change
    /// that lands while the read is in flight wins, and the read is repeated.
    async fn load_monthly_limits(
        &self,
        datastore: &StoreDatastore,
    ) -> scryer_application::AppResult<()> {
        const ATTEMPTS: usize = 3;
        for _ in 0..ATTEMPTS {
            let generation = self.monthly_limits.generation();
            let rows = crate::queries::indexer::load_indexer_monthly_limits(datastore).await?;
            if self.monthly_limits.install(generation, rows) {
                return Ok(());
            }
        }
        Err(scryer_application::AppError::Repository(
            "monthly indexer limits kept changing while they were loaded".into(),
        ))
    }

    /// The window whose limit is already known to refuse this admission: a
    /// limit below one, or a refusal remembered for the current window under
    /// the same limit.
    fn refused_window_from_memory(
        &self,
        indexer_id: &str,
        kind: MonthlyUsageKind,
        at: DateTime<Utc>,
        limits: UsageLimits,
    ) -> Option<UsageWindow> {
        USAGE_WINDOWS.into_iter().find(|window| {
            limits.for_window(*window).is_some_and(|limit| {
                limit <= 0
                    || self.monthly_limits.is_refused(
                        indexer_id,
                        kind,
                        *window,
                        window.start(at),
                        limit,
                    )
            })
        })
    }

    /// Admit one request or grab against the indexer's monthly and daily
    /// limits.
    ///
    /// An indexer without either limit is admitted from memory: no read, no
    /// write, and its usage is not counted. A limited indexer costs one
    /// statement per admission until a limit is reached; after that, further
    /// attempts in the same window under the same limit are refused from
    /// memory.
    async fn admit_monthly_usage(
        &self,
        indexer_id: &str,
        at: DateTime<Utc>,
        kind: MonthlyUsageKind,
    ) -> scryer_application::AppResult<()> {
        let Some(datastore) = self.datastore.as_ref() else {
            return Ok(());
        };
        let mut lookup = self.monthly_limits.lookup(indexer_id, kind);
        if lookup == MonthlyLimitLookup::NotLoaded {
            // Only reached when the boot-time load failed or was skipped. A
            // limit that cannot be read cannot be enforced, so refuse.
            if let Err(error) = self.load_monthly_limits(datastore).await {
                tracing::warn!(
                    indexer_id,
                    error = %error,
                    "failed to load monthly indexer limits"
                );
                return Err(usage_accounting_unavailable(kind, None));
            }
            lookup = self.monthly_limits.lookup(indexer_id, kind);
        }
        let limits = match lookup {
            MonthlyLimitLookup::Unlimited => return Ok(()),
            MonthlyLimitLookup::Limited(limits) => limits,
            MonthlyLimitLookup::NotLoaded => {
                return Err(usage_accounting_unavailable(kind, None));
            }
        };
        if let Some(window) = self.refused_window_from_memory(indexer_id, kind, at, limits) {
            return Err(usage_limit_reached(kind, window));
        }
        match crate::queries::indexer::admit_monthly_indexer_usage(
            datastore, indexer_id, at, kind, limits,
        )
        .await
        {
            Ok(UsageAdmission::Admitted) => Ok(()),
            Ok(UsageAdmission::Refused(window)) => {
                if let Some(limit) = limits.for_window(window) {
                    self.monthly_limits.remember_refusal(
                        indexer_id,
                        kind,
                        window,
                        window.start(at),
                        limit,
                    );
                }
                Err(usage_limit_reached(kind, window))
            }
            Err(error) => {
                tracing::warn!(
                    indexer_id,
                    ?kind,
                    error = %error,
                    "failed to durably admit indexer usage"
                );
                Err(usage_accounting_unavailable(kind, Some(limits)))
            }
        }
    }

    fn record_api_request_sent_on(&self, indexer_id: &str, indexer_name: &str, today: NaiveDate) {
        if !scryer_application::indexer_error_history_is_persistable(indexer_id) {
            return;
        }
        {
            let mut entries = self.entries.lock().unwrap();
            let entry = entries
                .entry(indexer_id.to_string())
                .or_insert_with(|| IndexerEntry::new(indexer_name));
            entry.indexer_name = indexer_name.to_string();
            entry.roll_request_window(today);
            if entry.api_requests_window_started_on == Some(today) {
                entry.api_requests_today = entry.api_requests_today.saturating_add(1);
            }
        }

        if self.datastore.is_some() {
            self.pending_quota_updates
                .lock()
                .unwrap()
                .entry((indexer_id.to_string(), today))
                .or_default()
                .merge_request_sent();
            self.schedule_quota_flush();
        }
    }

    fn collect_stats(&self) -> Vec<IndexerQueryStats> {
        let observation_started_at = self.observation_started_at.lock().unwrap().clone();
        let mut entries = self.entries.lock().unwrap();
        let cutoff = Utc::now() - chrono::Duration::hours(24);
        let today = Utc::now().date_naive();
        entries
            .iter_mut()
            .map(|(id, entry)| {
                entry.roll_request_window(today);
                entry.queries.retain(|(ts, _)| *ts > cutoff);
                entry.grabs.retain(|ts| *ts > cutoff);
                let successful = entry.queries.iter().filter(|(_, s)| *s).count() as u32;
                let total = entry.queries.len() as u32;
                let last_query_at = entry.queries.last().map(|(ts, _)| ts.to_rfc3339());
                IndexerQueryStats {
                    indexer_id: id.clone(),
                    indexer_name: entry.indexer_name.clone(),
                    queries_last_24h: total,
                    successful_last_24h: successful,
                    failed_last_24h: total - successful,
                    grabs_last_24h: entry.grabs.len() as u32,
                    last_query_at,
                    api_requests_today: entry.api_requests_today,
                    api_requests_window_started_at: entry
                        .api_requests_window_started_on
                        .map(|day| day.to_string()),
                    api_requests_observed_since: observation_started_at.clone(),
                    api_current: entry.api_current,
                    api_max: entry.api_max,
                    grab_current: entry.grab_current,
                    grab_max: entry.grab_max,
                }
            })
            .collect()
    }
}

fn usage_limit_reached(
    kind: MonthlyUsageKind,
    window: UsageWindow,
) -> scryer_application::AppError {
    let (reason, message): (scryer_application::IndexerUsageLimitReason, _) = match (window, kind) {
        (UsageWindow::Month, MonthlyUsageKind::Request) => (
            scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into(),
            "This indexer's locally configured monthly request limit has been reached.",
        ),
        (UsageWindow::Month, MonthlyUsageKind::Grab) => (
            scryer_application::IndexerMonthlyQuotaReason::GrabLimitReached.into(),
            "This indexer's locally configured monthly grab limit has been reached.",
        ),
        (UsageWindow::Day, MonthlyUsageKind::Request) => (
            scryer_application::IndexerDailyQuotaReason::RequestLimitReached.into(),
            "This indexer's locally configured daily request limit has been reached.",
        ),
        (UsageWindow::Day, MonthlyUsageKind::Grab) => (
            scryer_application::IndexerDailyQuotaReason::GrabLimitReached.into(),
            "This indexer's locally configured daily grab limit has been reached.",
        ),
    };
    scryer_application::AppError::validation_refused(reason, message)
}

/// Usage could not be durably checked. The daily code is used only when the
/// indexer is known to have a daily limit and no monthly one.
fn usage_accounting_unavailable(
    kind: MonthlyUsageKind,
    limits: Option<UsageLimits>,
) -> scryer_application::AppError {
    let daily_only = limits.is_some_and(|limits| limits.monthly.is_none());
    let (reason, message): (scryer_application::IndexerUsageLimitReason, _) =
        match (daily_only, kind) {
            (false, MonthlyUsageKind::Request) => (
                scryer_application::IndexerMonthlyQuotaReason::AccountingUnavailable.into(),
                "Monthly indexer request usage could not be durably checked; request was refused.",
            ),
            (false, MonthlyUsageKind::Grab) => (
                scryer_application::IndexerMonthlyQuotaReason::AccountingUnavailable.into(),
                "Monthly indexer grab usage could not be durably checked; grab was refused.",
            ),
            (true, MonthlyUsageKind::Request) => (
                scryer_application::IndexerDailyQuotaReason::AccountingUnavailable.into(),
                "Daily indexer request usage could not be durably checked; request was refused.",
            ),
            (true, MonthlyUsageKind::Grab) => (
                scryer_application::IndexerDailyQuotaReason::AccountingUnavailable.into(),
                "Daily indexer grab usage could not be durably checked; grab was refused.",
            ),
        };
    scryer_application::AppError::temporary_unavailable_reason(reason, message, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::{Row, SqlitePool, sqlite::SqlitePoolOptions};
    use tokio::time::{Duration, timeout};

    fn monthly_limit_values(requests: Option<i64>, grabs: Option<i64>) -> IndexerLimitValues {
        IndexerLimitValues {
            requests: UsageLimits {
                monthly: requests,
                daily: None,
            },
            grabs: UsageLimits {
                monthly: grabs,
                daily: None,
            },
        }
    }

    fn tracker_with_gate(
        pool: &SqlitePool,
        writer_gate: Arc<tokio::sync::Mutex<()>>,
    ) -> InMemoryIndexerStatsTracker {
        InMemoryIndexerStatsTracker::new(Some(StoreDatastore::sqlite(pool.clone(), writer_gate)))
    }

    /// Backdate every recorded grab for one indexer, standing in for time
    /// passing without making the test sleep.
    fn backdate_grabs(
        tracker: &InMemoryIndexerStatsTracker,
        indexer_id: &str,
        age: chrono::Duration,
    ) {
        let mut entries = tracker.entries.lock().unwrap();
        let entry = entries.get_mut(indexer_id).expect("indexer entry");
        for grab in entry.grabs.iter_mut() {
            *grab -= age;
        }
    }

    fn grabs_for(tracker: &InMemoryIndexerStatsTracker, indexer_id: &str) -> u32 {
        tracker
            .all_stats()
            .into_iter()
            .find(|stats| stats.indexer_id == indexer_id)
            .map_or_default(|stats| stats.grabs_last_24h)
    }

    #[test]
    fn record_grab_increments_the_rolling_24h_count() {
        let tracker = InMemoryIndexerStatsTracker::default();
        assert_eq!(grabs_for(&tracker, "idx-grab"), 0);

        tracker.record_grab("idx-grab", "Grabby Indexer");
        tracker.record_grab("idx-grab", "Grabby Indexer");

        assert_eq!(grabs_for(&tracker, "idx-grab"), 2);
        let stats = tracker.all_stats();
        let entry = stats
            .iter()
            .find(|stats| stats.indexer_id == "idx-grab")
            .expect("grab-only indexer should appear in stats");
        assert_eq!(entry.indexer_name, "Grabby Indexer");
        // Grabs must not be confused with queries or with provider quota counters.
        assert_eq!(entry.queries_last_24h, 0);
        assert_eq!(entry.grab_current, None);
        assert_eq!(entry.grab_max, None);
    }

    #[test]
    fn grabs_older_than_the_window_are_pruned() {
        let tracker = InMemoryIndexerStatsTracker::default();
        tracker.record_grab("idx-prune", "Pruned Indexer");
        assert_eq!(grabs_for(&tracker, "idx-prune"), 1);

        backdate_grabs(&tracker, "idx-prune", chrono::Duration::hours(25));
        assert_eq!(
            grabs_for(&tracker, "idx-prune"),
            0,
            "a grab older than 24 hours must leave the window"
        );

        // A fresh grab after pruning still counts, and recording prunes too.
        tracker.record_grab("idx-prune", "Pruned Indexer");
        assert_eq!(grabs_for(&tracker, "idx-prune"), 1);
    }

    #[test]
    fn recording_a_grab_prunes_expired_grabs_for_that_indexer() {
        let tracker = InMemoryIndexerStatsTracker::default();
        tracker.record_grab("idx-prune-on-write", "Indexer");
        backdate_grabs(&tracker, "idx-prune-on-write", chrono::Duration::hours(25));

        tracker.record_grab("idx-prune-on-write", "Indexer");

        let entries = tracker.entries.lock().unwrap();
        assert_eq!(
            entries
                .get("idx-prune-on-write")
                .expect("indexer entry")
                .grabs
                .len(),
            1,
            "record_grab should drop expired grabs like record_query does"
        );
    }

    #[test]
    fn grabs_do_not_bleed_between_indexers() {
        let tracker = InMemoryIndexerStatsTracker::default();
        tracker.record_grab("idx-a", "Indexer A");
        tracker.record_grab("idx-a", "Indexer A");
        tracker.record_grab("idx-b", "Indexer B");
        tracker.record_query("idx-c", "Indexer C", true);

        assert_eq!(grabs_for(&tracker, "idx-a"), 2);
        assert_eq!(grabs_for(&tracker, "idx-b"), 1);
        assert_eq!(
            grabs_for(&tracker, "idx-c"),
            0,
            "an indexer that was only queried has no grabs"
        );
    }

    #[test]
    fn grabs_and_queries_share_an_entry_without_overwriting_each_other() {
        let tracker = InMemoryIndexerStatsTracker::default();
        tracker.record_query("idx-mixed", "Mixed Indexer", true);
        tracker.record_grab("idx-mixed", "Mixed Indexer");
        tracker.record_query("idx-mixed", "Mixed Indexer", false);

        let stats = tracker.all_stats();
        let entry = stats
            .iter()
            .find(|stats| stats.indexer_id == "idx-mixed")
            .expect("mixed indexer stats");
        assert_eq!(entry.queries_last_24h, 2);
        assert_eq!(entry.successful_last_24h, 1);
        assert_eq!(entry.failed_last_24h, 1);
        assert_eq!(entry.grabs_last_24h, 1);
    }

    #[test]
    fn requeued_updates_preserve_newer_limits_and_sum_deltas() {
        let mut older = PendingQuotaUpdate::default();
        older.merge(Some(1), Some(100), Some(2), Some(20));
        older.merge_request_sent();

        let mut newer = PendingQuotaUpdate::default();
        newer.merge(Some(5), None, None, Some(50));
        newer.merge_request_sent();
        newer.merge_requeued(older);

        assert_eq!(newer.api_current, Some(5));
        assert_eq!(newer.api_max, Some(100));
        assert_eq!(newer.grab_current, Some(2));
        assert_eq!(newer.grab_max, Some(50));
        assert_eq!(newer.query_delta, 2);
    }

    /// A database with the monthly quota schema and two indexers: `idx-open`
    /// has no monthly limit, `idx-capped` allows two requests a month.
    async fn monthly_quota_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        for statement in [
            "CREATE TABLE indexers (
                id TEXT PRIMARY KEY NOT NULL,
                max_requests_per_month INTEGER,
                max_grabs_per_month INTEGER,
                max_requests_per_day INTEGER,
                max_grabs_per_day INTEGER
            )",
            "CREATE TABLE indexer_monthly_usage (
                indexer_id TEXT PRIMARY KEY NOT NULL,
                month_start TEXT NOT NULL,
                request_count INTEGER NOT NULL DEFAULT 0,
                grab_count INTEGER NOT NULL DEFAULT 0,
                day_start TEXT,
                day_request_count INTEGER NOT NULL DEFAULT 0,
                day_grab_count INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            )",
            "INSERT INTO indexers (id, max_requests_per_month) VALUES
                ('idx-open', NULL), ('idx-capped', 2)",
        ] {
            sqlx::query(statement)
                .execute(&pool)
                .await
                .expect("monthly quota fixture should be created");
        }
        pool
    }

    fn monthly_tracker(pool: &SqlitePool) -> InMemoryIndexerStatsTracker {
        tracker_with_gate(pool, Arc::new(tokio::sync::Mutex::new(())))
    }

    fn utc(value: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(value)
            .expect("fixture time should parse")
            .with_timezone(&Utc)
    }

    fn refusal(
        result: scryer_application::AppResult<()>,
    ) -> Option<scryer_application::IndexerUsageLimitReason> {
        result.err().map(|error| {
            scryer_application::IndexerUsageLimitReason::of(&error)
                .expect("a refusal by a usage limit")
        })
    }

    async fn monthly_usage_rows(pool: &SqlitePool) -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM indexer_monthly_usage")
            .fetch_one(pool)
            .await
            .expect("usage rows should be countable")
    }

    #[tokio::test]
    async fn an_indexer_without_a_monthly_limit_costs_no_database_work() {
        let pool = monthly_quota_pool().await;
        let tracker = monthly_tracker(&pool);
        let at = utc("2026-03-10T12:00:00Z");
        tracker
            .load_monthly_limits(tracker.datastore.as_ref().expect("datastore"))
            .await
            .expect("limits should load");

        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-open", at).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-open", at).await),
            None
        );
        // `idx-capped` limits requests only, so its grabs are unlimited too.
        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-capped", at).await),
            None
        );
        assert_eq!(
            monthly_usage_rows(&pool).await,
            0,
            "usage is counted only against a configured limit"
        );

        // With the database gone, any read or write would fail the admission.
        pool.close().await;
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-open", at).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-open", at).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_request_blocking("idx-open", at)),
            None
        );
    }

    #[tokio::test]
    async fn a_reached_daily_limit_carries_the_daily_code_and_resets_at_utc_midnight() {
        let pool = monthly_quota_pool().await;
        sqlx::query(
            "INSERT INTO indexers (id, max_requests_per_month, max_requests_per_day, max_grabs_per_day)
             VALUES ('idx-daily', 3, 1, 1)",
        )
        .execute(&pool)
        .await
        .expect("daily fixture indexer should insert");
        let tracker = monthly_tracker(&pool);
        let day_one = utc("2026-03-10T23:59:59Z");

        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-daily", day_one).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-daily", day_one).await),
            Some(scryer_application::IndexerDailyQuotaReason::GrabLimitReached.into())
        );
        assert!(tracker.monthly_grab_refusal_remembered("idx-daily", day_one));
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-daily", day_one).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-daily", day_one).await),
            Some(scryer_application::IndexerDailyQuotaReason::RequestLimitReached.into())
        );
        // Remembered refusals keep the daily code without asking again.
        assert_eq!(
            refusal(tracker.admit_monthly_request_blocking("idx-daily", day_one)),
            Some(scryer_application::IndexerDailyQuotaReason::RequestLimitReached.into())
        );

        // The next UTC day admits again; the monthly limit still applies.
        let day_two = utc("2026-03-11T00:00:00Z");
        assert!(!tracker.monthly_grab_refusal_remembered("idx-daily", day_two));
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-daily", day_two).await),
            None
        );
        let day_three = utc("2026-03-12T08:00:00Z");
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-daily", day_three).await),
            None
        );
        let day_four = utc("2026-03-13T08:00:00Z");
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-daily", day_four).await),
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into())
        );
        let (requests, day_requests): (i64, i64) = sqlx::query_as(
            "SELECT request_count, day_request_count FROM indexer_monthly_usage
             WHERE indexer_id = 'idx-daily'",
        )
        .fetch_one(&pool)
        .await
        .expect("usage row should exist");
        assert_eq!((requests, day_requests), (3, 1), "refusals count nothing");
    }

    #[tokio::test]
    async fn a_reached_monthly_limit_is_refused_from_memory_until_the_month_or_limit_changes() {
        let pool = monthly_quota_pool().await;
        // Not hydrated: the first admission loads the limits itself.
        let tracker = monthly_tracker(&pool);
        let march = utc("2026-03-10T12:00:00Z");

        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", march).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", march).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", march).await),
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into())
        );

        // Park the usage table: a further statement could only fail, which
        // would surface as the accounting-unavailable reason instead.
        sqlx::query("ALTER TABLE indexer_monthly_usage RENAME TO parked_usage")
            .execute(&pool)
            .await
            .expect("usage table should be parked");
        for _ in 0..3 {
            assert_eq!(
                refusal(tracker.admit_monthly_request("idx-capped", march).await),
                Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into())
            );
        }
        assert_eq!(
            refusal(tracker.admit_monthly_request_blocking("idx-capped", march)),
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into())
        );
        sqlx::query("ALTER TABLE parked_usage RENAME TO indexer_monthly_usage")
            .execute(&pool)
            .await
            .expect("usage table should be restored");

        // A new UTC month is asked of the database again and admitted.
        let april = utc("2026-04-01T00:00:00Z");
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", april).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", april).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", april).await),
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into())
        );

        // So is a changed limit.
        tracker
            .monthly_limits
            .set("idx-capped", monthly_limit_values(Some(3), None));
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", april).await),
            None
        );
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", april).await),
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into())
        );
        let counted: i64 = sqlx::query_scalar(
            "SELECT request_count FROM indexer_monthly_usage WHERE indexer_id = 'idx-capped'",
        )
        .fetch_one(&pool)
        .await
        .expect("usage should be readable");
        assert_eq!(counted, 3, "refused attempts are not counted");
    }

    #[tokio::test]
    async fn a_reached_request_limit_refuses_a_grab_before_it_is_counted() {
        let pool = monthly_quota_pool().await;
        sqlx::query("UPDATE indexers SET max_grabs_per_month = 5 WHERE id = 'idx-capped'")
            .execute(&pool)
            .await
            .expect("grab limit should be set");
        let tracker = monthly_tracker(&pool);
        let march = utc("2026-03-10T12:00:00Z");
        let grab_count = || async {
            sqlx::query_scalar::<_, i64>(
                "SELECT grab_count FROM indexer_monthly_usage WHERE indexer_id = 'idx-capped'",
            )
            .fetch_one(&pool)
            .await
            .expect("usage should be readable")
        };

        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-capped", march).await),
            None,
            "a grab is admitted while requests remain"
        );
        for expected in [
            None,
            None,
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into()),
        ] {
            assert_eq!(
                refusal(tracker.admit_monthly_request("idx-capped", march).await),
                expected
            );
        }
        assert_eq!(grab_count().await, 1);

        // Park the usage table: a statement could only fail, which would
        // surface as the accounting-unavailable reason instead.
        sqlx::query("ALTER TABLE indexer_monthly_usage RENAME TO parked_usage")
            .execute(&pool)
            .await
            .expect("usage table should be parked");
        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-capped", march).await),
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into()),
            "the fetch is already known to be refused, so the grab is too"
        );
        sqlx::query("ALTER TABLE parked_usage RENAME TO indexer_monthly_usage")
            .execute(&pool)
            .await
            .expect("usage table should be restored");
        assert_eq!(grab_count().await, 1, "the refused grab spent no slot");

        // A new UTC month admits the grab again.
        assert_eq!(
            refusal(
                tracker
                    .admit_monthly_grab("idx-capped", utc("2026-04-01T00:00:00Z"))
                    .await
            ),
            None
        );
    }

    #[tokio::test]
    async fn a_remembered_refusal_answers_whether_a_grab_would_be_refused() {
        let pool = monthly_quota_pool().await;
        sqlx::query("UPDATE indexers SET max_grabs_per_month = 1 WHERE id = 'idx-capped'")
            .execute(&pool)
            .await
            .expect("grab limit should be set");
        let tracker = monthly_tracker(&pool);
        let march = utc("2026-03-10T12:00:00Z");
        let april = utc("2026-04-01T00:00:00Z");
        let usage = || async {
            sqlx::query_as::<_, (i64, i64)>(
                "SELECT request_count, grab_count FROM indexer_monthly_usage
                 WHERE indexer_id = 'idx-capped'",
            )
            .fetch_one(&pool)
            .await
            .expect("usage should be readable")
        };

        assert!(
            !tracker.monthly_grab_refusal_remembered("idx-capped", march),
            "nothing is remembered before admission has refused"
        );
        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-capped", march).await),
            None
        );
        assert!(
            !tracker.monthly_grab_refusal_remembered("idx-capped", march),
            "an admitted grab is not a refusal"
        );
        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-capped", march).await),
            Some(scryer_application::IndexerMonthlyQuotaReason::GrabLimitReached.into())
        );

        assert!(tracker.monthly_grab_refusal_remembered("idx-capped", march));
        assert!(!tracker.monthly_grab_refusal_remembered("idx-open", march));
        assert_eq!(usage().await, (0, 1), "asking counts nothing");

        assert!(
            !tracker.monthly_grab_refusal_remembered("idx-capped", april),
            "a new UTC month is not remembered as refused"
        );
        tracker
            .monthly_limits
            .set("idx-capped", monthly_limit_values(Some(2), Some(5)));
        assert!(
            !tracker.monthly_grab_refusal_remembered("idx-capped", march),
            "a raised limit is not remembered as refused"
        );

        // A reached request limit refuses a grab too.
        for expected in [
            None,
            None,
            Some(scryer_application::IndexerMonthlyQuotaReason::RequestLimitReached.into()),
        ] {
            assert_eq!(
                refusal(tracker.admit_monthly_request("idx-capped", march).await),
                expected
            );
        }
        assert!(tracker.monthly_grab_refusal_remembered("idx-capped", march));
        assert_eq!(usage().await, (2, 1));
    }

    #[tokio::test]
    async fn a_monthly_limit_that_cannot_be_checked_refuses_the_request() {
        let pool = monthly_quota_pool().await;
        let tracker = monthly_tracker(&pool);
        let at = utc("2026-03-10T12:00:00Z");
        tracker
            .load_monthly_limits(tracker.datastore.as_ref().expect("datastore"))
            .await
            .expect("limits should load");

        // Waiting on the database from a runtime thread is refused, not run.
        assert_eq!(
            refusal(tracker.admit_monthly_request_blocking("idx-capped", at)),
            Some(scryer_application::IndexerMonthlyQuotaReason::AccountingUnavailable.into())
        );

        sqlx::query("ALTER TABLE indexer_monthly_usage RENAME TO parked_usage")
            .execute(&pool)
            .await
            .expect("usage table should be parked");
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", at).await),
            Some(scryer_application::IndexerMonthlyQuotaReason::AccountingUnavailable.into())
        );

        // The failure is not remembered as a reached limit.
        sqlx::query("ALTER TABLE parked_usage RENAME TO indexer_monthly_usage")
            .execute(&pool)
            .await
            .expect("usage table should be restored");
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", at).await),
            None
        );

        // Limits that were never readable refuse rather than admit.
        let unreadable = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        let tracker = monthly_tracker(&unreadable);
        assert_eq!(
            refusal(tracker.admit_monthly_request("idx-capped", at).await),
            Some(scryer_application::IndexerMonthlyQuotaReason::AccountingUnavailable.into())
        );
        assert_eq!(
            refusal(tracker.admit_monthly_grab("idx-capped", at).await),
            Some(scryer_application::IndexerMonthlyQuotaReason::AccountingUnavailable.into())
        );
    }

    async fn create_quota_table(pool: &SqlitePool) {
        sqlx::query("CREATE TABLE indexers (id TEXT PRIMARY KEY NOT NULL)")
            .execute(pool)
            .await
            .expect("indexer table should be created");
        sqlx::query(
            "CREATE TABLE indexer_api_quotas (
                indexer_id TEXT PRIMARY KEY NOT NULL,
                api_current INTEGER,
                api_max INTEGER,
                grab_current INTEGER,
                grab_max INTEGER,
                queries_today INTEGER NOT NULL DEFAULT 0,
                last_query_at TEXT,
                last_reset_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            )",
        )
        .execute(pool)
        .await
        .expect("quota table should be created");
    }

    async fn seed_indexer(pool: &SqlitePool, id: &str) {
        sqlx::query("INSERT INTO indexers (id) VALUES (?)")
            .bind(id)
            .execute(pool)
            .await
            .expect("seed retained indexer");
    }

    #[tokio::test]
    async fn hydrate_exposes_the_observation_epoch_and_ignores_synthetic_test_requests() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        create_quota_table(&pool).await;
        sqlx::query(
            "CREATE TABLE settings_definitions (
                id TEXT PRIMARY KEY, category TEXT NOT NULL, scope TEXT NOT NULL,
                key_name TEXT NOT NULL)",
        )
        .execute(&pool)
        .await
        .expect("settings definitions table");
        sqlx::query(
            "CREATE TABLE settings_values (
                id TEXT PRIMARY KEY, setting_definition_id TEXT NOT NULL, scope TEXT NOT NULL,
                scope_id TEXT, value_json TEXT NOT NULL)",
        )
        .execute(&pool)
        .await
        .expect("settings values table");
        sqlx::query(
            "INSERT INTO settings_definitions (id, category, scope, key_name)
             VALUES ('epoch', 'service', 'system', 'indexer.request_accounting_v2_started_at')",
        )
        .execute(&pool)
        .await
        .expect("epoch definition");
        sqlx::query(
            "INSERT INTO settings_values (id, setting_definition_id, scope, scope_id, value_json)
             VALUES ('epoch-value', 'epoch', 'system', NULL, '\"2026-09-06T12:00:00Z\"')",
        )
        .execute(&pool)
        .await
        .expect("epoch value");

        let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        tracker.hydrate().await;
        tracker.record_api_request_sent("test-connection", "Test connection");
        assert!(tracker.all_stats().is_empty());

        tracker.record_api_request_sent("idx-observed", "Observed Indexer");
        let stat = tracker.all_stats().pop().expect("observed stat");
        assert_eq!(
            stat.api_requests_observed_since.as_deref(),
            Some("2026-09-06T12:00:00Z")
        );
    }

    #[tokio::test]
    async fn worker_thread_requests_flush_on_the_application_runtime() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        create_quota_table(&pool).await;

        for constructed_on_worker in [false, true] {
            let datastore =
                StoreDatastore::sqlite(pool.clone(), Arc::new(tokio::sync::Mutex::new(())));
            let tracker = if constructed_on_worker {
                std::thread::spawn(move || InMemoryIndexerStatsTracker::new(Some(datastore)))
                    .join()
                    .expect("construct tracker outside the runtime")
            } else {
                InMemoryIndexerStatsTracker::new(Some(datastore))
            };
            tracker.hydrate().await;
            let indexer_id = format!("idx-worker-{constructed_on_worker}");
            let worker_id = indexer_id.clone();
            std::thread::spawn(move || {
                assert!(tokio::runtime::Handle::try_current().is_err());
                tracker.record_api_request_sent(&worker_id, "Worker Indexer");
                tracker.record_api_limits(&worker_id, Some(7), Some(100), None, None);
            })
            .join()
            .expect("worker callback must not require an entered runtime");

            let row = timeout(Duration::from_secs(30), async {
                loop {
                    if let Some(row) = sqlx::query(
                        "SELECT queries_today, api_current FROM indexer_api_quotas WHERE indexer_id = ?",
                    )
                    .bind(&indexer_id)
                    .fetch_optional(&pool)
                    .await
                    .expect("read worker quota")
                    {
                        break row;
                    }
                    tokio::time::sleep(Duration::from_millis(25)).await;
                }
            })
            .await
            .expect("worker update should flush without another callback");
            assert_eq!(row.get::<i64, _>("queries_today"), 1);
            assert_eq!(row.get::<i64, _>("api_current"), 7);
        }
    }

    #[tokio::test]
    async fn quota_flush_coalesces_updates_and_preserves_query_delta() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        create_quota_table(&pool).await;

        let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        tracker.record_query("idx-1", "Indexer One", true);
        // Two requests sent, then the quota readings those responses carried.
        tracker.record_api_request_sent("idx-1", "Indexer One");
        tracker.record_api_request_sent("idx-1", "Indexer One");
        tracker.record_api_limits("idx-1", Some(1), Some(100), None, None);
        tracker.record_api_limits("idx-1", Some(2), None, Some(3), Some(50));
        tracker.flush_pending_quota_updates().await;

        let row = sqlx::query(
            "SELECT api_current, api_max, grab_current, grab_max, queries_today
             FROM indexer_api_quotas WHERE indexer_id = ?",
        )
        .bind("idx-1")
        .fetch_one(&pool)
        .await
        .expect("quota row should exist");

        assert_eq!(row.get::<i64, _>("api_current"), 2);
        assert_eq!(row.get::<i64, _>("api_max"), 100);
        assert_eq!(row.get::<i64, _>("grab_current"), 3);
        assert_eq!(row.get::<i64, _>("grab_max"), 50);
        assert_eq!(row.get::<i64, _>("queries_today"), 2);

        tracker.record_api_request_sent("idx-1", "Indexer One");
        tracker.record_api_limits("idx-1", None, Some(101), None, None);
        tracker.flush_pending_quota_updates().await;

        let row = sqlx::query(
            "SELECT api_current, api_max, queries_today
             FROM indexer_api_quotas WHERE indexer_id = ?",
        )
        .bind("idx-1")
        .fetch_one(&pool)
        .await
        .expect("quota row should still exist");

        assert_eq!(row.get::<i64, _>("api_current"), 2);
        assert_eq!(row.get::<i64, _>("api_max"), 101);
        assert_eq!(row.get::<i64, _>("queries_today"), 3);
    }

    #[tokio::test]
    async fn sent_requests_are_the_persisted_hit_count_and_quota_readings_are_not() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        create_quota_table(&pool).await;

        let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        // Four requests left for this indexer: two search pages, a caps
        // refresh and a retry that timed out. None of them parsed a quota.
        for _ in 0..4 {
            tracker.record_api_request_sent("idx-hits", "Hit Counter");
        }
        // A quota reading is a report about the account, not a request.
        tracker.record_api_limits("idx-hits", Some(11), Some(1000), None, None);
        tracker.flush_pending_quota_updates().await;

        let row = sqlx::query(
            "SELECT queries_today, api_current, api_max
             FROM indexer_api_quotas WHERE indexer_id = ?",
        )
        .bind("idx-hits")
        .fetch_one(&pool)
        .await
        .expect("quota row should exist");
        assert_eq!(row.get::<i64, _>("queries_today"), 4);
        assert_eq!(row.get::<i64, _>("api_current"), 11);
        assert_eq!(row.get::<i64, _>("api_max"), 1000);

        let stats = tracker
            .all_stats()
            .into_iter()
            .find(|stats| stats.indexer_id == "idx-hits")
            .expect("indexer stats");
        assert_eq!(stats.api_requests_today, 4);
        assert_eq!(
            stats.queries_last_24h, 0,
            "search runs and API hits are different numbers"
        );
    }

    #[tokio::test]
    async fn a_quota_reading_alone_still_persists() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        create_quota_table(&pool).await;

        let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        tracker.record_api_limits("idx-quota-only", Some(7), Some(100), None, None);
        tracker.flush_pending_quota_updates().await;

        let row = sqlx::query(
            "SELECT queries_today, api_current FROM indexer_api_quotas WHERE indexer_id = ?",
        )
        .bind("idx-quota-only")
        .fetch_one(&pool)
        .await
        .expect("a quota-only update must not be skipped by the flush");
        assert_eq!(row.get::<i64, _>("api_current"), 7);
        assert_eq!(
            row.get::<i64, _>("queries_today"),
            0,
            "reporting a quota reading must not invent an API hit"
        );
    }

    #[tokio::test]
    async fn hydrate_restores_todays_count_and_drops_a_stale_window() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        create_quota_table(&pool).await;
        sqlx::query(
            "INSERT INTO indexer_api_quotas
                (indexer_id, api_current, api_max, queries_today, last_reset_at)
             VALUES ('idx-today', 5, 500, 123, datetime('now')),
                    ('idx-stale', 9, 900, 456, datetime('now', '-3 days')),
                    ('idx-deleted', 3, 300, 100, datetime('now'))",
        )
        .execute(&pool)
        .await
        .expect("seed quota rows");
        seed_indexer(&pool, "idx-today").await;
        seed_indexer(&pool, "idx-stale").await;

        let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        tracker.hydrate().await;

        let stats = tracker.all_stats();
        assert_eq!(
            stats.len(),
            2,
            "orphan quota rows must not create ghost indexers"
        );
        let today = stats
            .iter()
            .find(|stats| stats.indexer_id == "idx-today")
            .expect("today's row");
        assert_eq!(
            today.api_requests_today, 123,
            "a restart must not zero the day's spend"
        );
        assert_eq!(today.api_current, Some(5));
        assert_eq!(today.api_max, Some(500));

        let stale = stats
            .iter()
            .find(|stats| stats.indexer_id == "idx-stale")
            .expect("stale row");
        assert_eq!(
            stale.api_requests_today, 0,
            "a window from an earlier UTC day has already rolled over"
        );

        // Counting continues from the hydrated value rather than from zero.
        tracker.record_api_request_sent("idx-today", "Today Indexer");
        let resumed = tracker
            .all_stats()
            .into_iter()
            .find(|stats| stats.indexer_id == "idx-today")
            .expect("today's row");
        assert_eq!(resumed.api_requests_today, 124);
    }

    #[tokio::test]
    async fn midnight_batches_and_retries_preserve_the_send_day_through_hydration() {
        for fail_first_flush in [false, true] {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .expect("in-memory sqlite should open");
            if !fail_first_flush {
                create_quota_table(&pool).await;
            }
            let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
            let today = Utc::now().date_naive();
            let yesterday = today.pred_opt().unwrap();
            tracker.record_api_request_sent_on("idx-midnight", "Midnight Indexer", yesterday);
            tracker.record_api_request_sent_on("idx-midnight", "Midnight Indexer", yesterday);
            if fail_first_flush {
                tracker.flush_pending_quota_updates().await;
                assert_eq!(tracker.pending_quota_updates.lock().unwrap().len(), 1);
                create_quota_table(&pool).await;
            }
            seed_indexer(&pool, "idx-midnight").await;
            tracker.record_api_request_sent_on("idx-midnight", "Midnight Indexer", today);
            assert_eq!(tracker.pending_quota_updates.lock().unwrap().len(), 2);
            assert_eq!(tracker.all_stats()[0].api_requests_today, 1);
            tracker.flush_pending_quota_updates().await;

            let restored = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
            restored.hydrate().await;
            assert_eq!(
                restored.all_stats()[0].api_requests_today,
                1,
                "yesterday's requests must not become today's after restart"
            );
            assert!(tracker.pending_quota_updates.lock().unwrap().is_empty());
        }
    }

    #[tokio::test]
    async fn explicit_send_timestamps_survive_out_of_order_requeue_and_reopen() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        let today = Utc::now().date_naive();
        let yesterday = today.pred_opt().expect("previous UTC day");
        let at_noon = |day: NaiveDate| {
            DateTime::from_naive_utc_and_offset(day.and_hms_opt(12, 0, 0).expect("valid noon"), Utc)
        };

        // Arrival order is intentionally inverted. The queued key retains the
        // transport send day, so the eventual database replay is day-correct.
        tracker.record_api_request_sent_at("idx-order", "Ordered Indexer", at_noon(today));
        tracker.record_api_request_sent_at("idx-order", "Ordered Indexer", at_noon(yesterday));
        assert_eq!(
            tracker
                .all_stats()
                .pop()
                .expect("live quota stat")
                .api_requests_today,
            1,
            "a delayed callback from yesterday must not reset today's live count"
        );
        assert!(
            tracker.drain_pending_quota_updates().await.is_err(),
            "a failed final drain must report failure rather than discard its batch"
        );
        assert_eq!(tracker.pending_quota_updates.lock().unwrap().len(), 2);

        create_quota_table(&pool).await;
        seed_indexer(&pool, "idx-order").await;
        tracker
            .drain_pending_quota_updates()
            .await
            .expect("final drain should replay both queued UTC days");
        let reopened = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        reopened.hydrate().await;
        let stat = reopened.all_stats().pop().expect("reopened quota stat");
        assert_eq!(
            stat.api_requests_today, 1,
            "yesterday's replay must not become today's usage"
        );
    }

    #[tokio::test]
    async fn final_drain_persists_concurrent_requests_and_reopens_their_total() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        create_quota_table(&pool).await;
        seed_indexer(&pool, "idx-drain").await;
        let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        let mut workers = Vec::new();
        for _ in 0..24 {
            let tracker = tracker.clone();
            workers.push(std::thread::spawn(move || {
                tracker.record_api_request_sent("idx-drain", "Drain Indexer");
            }));
        }
        for worker in workers {
            worker.join().expect("request worker should finish");
        }

        tracker
            .drain_pending_quota_updates()
            .await
            .expect("final drain should persist every admitted request");
        let reopened = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        reopened.hydrate().await;
        let stat = reopened.all_stats().pop().expect("reopened quota stat");
        assert_eq!(stat.api_requests_today, 24);
    }

    #[tokio::test]
    async fn the_persisted_window_resets_on_a_utc_day_boundary_not_a_rolling_day() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        create_quota_table(&pool).await;
        // Opened 20 hours ago but on the previous UTC day: a rolling 24-hour
        // window would keep accumulating, a calendar day resets.
        sqlx::query(
            "INSERT INTO indexer_api_quotas (indexer_id, queries_today, last_reset_at)
             VALUES ('idx-day', 40, datetime('now', 'start of day', '-4 hours'))",
        )
        .execute(&pool)
        .await
        .expect("seed quota row");

        let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        tracker.record_api_request_sent("idx-day", "Day Indexer");
        tracker.flush_pending_quota_updates().await;

        let queries_today: i64 =
            sqlx::query_scalar("SELECT queries_today FROM indexer_api_quotas WHERE indexer_id = ?")
                .bind("idx-day")
                .fetch_one(&pool)
                .await
                .expect("quota row should exist");
        assert_eq!(
            queries_today, 1,
            "a new UTC day starts the count over instead of adding to yesterday's"
        );
    }

    #[tokio::test]
    async fn quota_flush_waits_for_the_shared_sqlite_writer_gate() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        create_quota_table(&pool).await;

        let writer_gate = Arc::new(tokio::sync::Mutex::new(()));
        let tracker = tracker_with_gate(&pool, Arc::clone(&writer_gate));
        let guard = writer_gate.lock().await;
        tracker.record_api_request_sent("idx-gated", "Gated Indexer");
        tracker.record_api_limits("idx-gated", Some(7), Some(100), None, None);

        let flushing_tracker = tracker.clone();
        let flush_task = tokio::spawn(async move {
            flushing_tracker.flush_pending_quota_updates().await;
        });
        // Wait until a flush has taken the pending updates. This runtime is
        // single-threaded, so once the test observes that, the flush has run
        // up to its next await on the write path.
        timeout(Duration::from_secs(30), async {
            while !tracker.pending_quota_updates.lock().unwrap().is_empty() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("a quota flush should take the pending updates");

        // The pool has one connection, so this read queues behind any write
        // that went around the gate and would then see its row.
        let count_while_held: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM indexer_api_quotas")
            .fetch_one(&pool)
            .await
            .expect("quota table should remain readable");
        assert_eq!(
            count_while_held, 0,
            "quota persistence must wait for the shared writer gate"
        );
        assert!(!flush_task.is_finished());

        drop(guard);
        timeout(Duration::from_secs(30), flush_task)
            .await
            .expect("quota flush should finish after releasing the writer gate")
            .expect("quota flush task should not panic");

        let queries_today: i64 =
            sqlx::query_scalar("SELECT queries_today FROM indexer_api_quotas WHERE indexer_id = ?")
                .bind("idx-gated")
                .fetch_one(&pool)
                .await
                .expect("gated quota update should persist");
        assert_eq!(queries_today, 1);
    }

    #[tokio::test]
    async fn quota_flush_requeues_failed_updates() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        let tracker = tracker_with_gate(&pool, Arc::new(tokio::sync::Mutex::new(())));
        tracker.record_api_request_sent("idx-retry", "Retry Indexer");
        tracker.record_api_limits("idx-retry", Some(9), Some(200), None, None);

        tracker.flush_pending_quota_updates().await;
        assert_eq!(tracker.pending_quota_updates.lock().unwrap().len(), 1);

        create_quota_table(&pool).await;
        let row = timeout(Duration::from_secs(30), async {
            loop {
                if let Some(row) = sqlx::query(
                    "SELECT api_current, api_max, queries_today
                     FROM indexer_api_quotas WHERE indexer_id = ?",
                )
                .bind("idx-retry")
                .fetch_optional(&pool)
                .await
                .expect("query requeued quota update")
                {
                    break row;
                }
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        })
        .await
        .expect("requeued quota update should flush without new indexer activity");
        assert_eq!(row.get::<i64, _>("api_current"), 9);
        assert_eq!(row.get::<i64, _>("api_max"), 200);
        assert_eq!(row.get::<i64, _>("queries_today"), 1);
        assert!(tracker.pending_quota_updates.lock().unwrap().is_empty());
    }
}
