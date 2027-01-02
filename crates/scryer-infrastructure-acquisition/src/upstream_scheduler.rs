use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::{
    AccountQuotaKey, AdmissionReason, AppResult, DeferralReason, RateLimitCooldownAction,
    RssFreshnessContext, SchedulerAdmission, SchedulerBatchDecision, SchedulerBatchRequest,
    SchedulerCandidate, SchedulerFeedback, SchedulerFeedbackOutcome, SchedulerIntent,
    SchedulerLease, SchedulerOperation, SchedulerSnapshot, SchedulerSnapshotEntry,
    SchedulerSnapshotFilter, SkipReason, UpstreamScheduler, rss_poll_reached_marker,
};
use scryer_outbound_http::PersistedDestinationCooldown;
use scryer_outbound_http::{DestinationKey, HostKey, RateLimitRegistry, RetryAfterSource};
use tracing::warn;
use uuid::Uuid;

use crate::queries::sql_runtime::{SqlArg, SqlRow, SqlRuntime, StoreDatastore};

const LOW_VALUE_BACKGROUND_THRESHOLD: f64 = 0.25;
const LOW_VALUE_SUBTITLE_THRESHOLD: f64 = 0.15;
const LOW_ACCOUNT_QUOTA_REMAINING_FRACTION: f64 = 0.20;
/// Below this remaining-account-quota fraction, background
/// acquisition is "under pressure" and yields shared quota. It is set above
/// `LOW_ACCOUNT_QUOTA_REMAINING_FRACTION` (0.20 — where RSS *begins* stretching
/// its own cadence) so background acquisition starts shedding low-value work at
/// a higher remaining fraction than RSS reacts at: a saturating convergence
/// backlog can never starve RSS polls of the shared account quota.
const BACKGROUND_QUOTA_PRESSURE_REMAINING_FRACTION: f64 = 0.35;
/// Under quota pressure, background candidates whose value is
/// below this bar defer (`Defer{LowValueBackground}`) while higher-value work
/// still admits. The convergence lane values (hot 1.0 / cold 0.25) straddle it,
/// so pressure sheds cold work first and keeps hot work converging.
const BACKGROUND_QUOTA_PRESSURE_VALUE_THRESHOLD: f64 = 0.5;
/// Same reasoning for the RSS due-check: the worker skips a cycle on exactly
/// the rule this scheduler defers a candidate on, so both read one predicate.
pub(crate) use scryer_application::rss_poll_is_due;
/// The RSS cadence knob is resolved once, in `scryer-application`, beside the
/// RSS lane it governs and beside the sync worker whose tick it also drives.
/// The scheduler honours that one value rather than parsing the env a second
/// time and risking two answers in one process.
pub(crate) use scryer_application::rss_target_interval;
const LOW_QUOTA_RSS_TARGET_INTERVAL: Duration = Duration::from_hours(1);
const QUOTA_OBSERVATION_STALE_AFTER: Duration = Duration::from_hours(24);
const EXHAUSTED_QUOTA_PROBE_AFTER: Duration = Duration::from_hours(6);
const SCHEDULER_STATE_RETENTION: Duration = Duration::from_hours(24 * 30);
const SCHEDULER_PRUNE_INTERVAL: Duration = Duration::from_hours(24);

#[derive(Clone, Default)]
pub struct InMemoryUpstreamScheduler {
    state: Arc<Mutex<SchedulerState>>,
    persistence: Option<Arc<SqlUpstreamSchedulerStore>>,
}

#[derive(Default)]
struct SchedulerState {
    entries: HashMap<SchedulerStateKey, SchedulerStateEntry>,
    quota_by_account: HashMap<AccountQuotaKey, SchedulerStateEntry>,
    rss_cadence: HashMap<SchedulerStateKey, RssCadenceEntry>,
    dirty: HashSet<SchedulerStateKey>,
    dirty_rss_cadence: HashSet<SchedulerStateKey>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct SchedulerStateKey {
    host_key: HostKey,
    destination_key: DestinationKey,
    account_quota_key: Option<AccountQuotaKey>,
    rss_request_key: Option<String>,
}

#[derive(Clone, Debug, Default)]
struct SchedulerStateEntry {
    last_decision: Option<String>,
    last_feedback_at: Option<DateTime<Utc>>,
    last_successful_at: Option<DateTime<Utc>>,
    last_attempt_at: Option<DateTime<Utc>>,
    api_current: Option<u64>,
    api_max: Option<u64>,
    grab_current: Option<u64>,
    grab_max: Option<u64>,
    quota_observed_at: Option<DateTime<Utc>>,
    quota_probe_after: Option<DateTime<Utc>>,
    quota_reset_at: Option<DateTime<Utc>>,
    quota_source: Option<String>,
    admitted_count: u64,
    deferred_count: u64,
    skipped_count: u64,
}

#[derive(Clone, Default)]
struct RssCadenceEntry {
    last_successful_poll_at: Option<DateTime<Utc>>,
    last_attempt_at: Option<DateTime<Utc>>,
    target_interval: Option<Duration>,
    latest_safe_poll_at: Option<DateTime<Utc>>,
    estimated_feed_depth: Option<u32>,
    freshness_risk: f64,
    destination_recent_activity_at: Option<DateTime<Utc>>,
    last_seen_release_identity: Option<String>,
    last_seen_release_published_at: Option<DateTime<Utc>>,
    last_feed_gap_start_at: Option<DateTime<Utc>>,
    last_feed_gap_end_at: Option<DateTime<Utc>>,
}

impl InMemoryUpstreamScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn new_persistent(datastore: StoreDatastore) -> AppResult<Self> {
        let store = Arc::new(SqlUpstreamSchedulerStore::new(datastore));
        store.prune_stale_rows(Utc::now()).await?;
        let entries = store.load_entries().await?;
        let quota_by_account = quota_index_from_entries(&entries);
        let rss_cadence = store.load_rss_cadence().await?;
        let destination_cooldowns = store.load_destination_cooldowns().await?;
        RateLimitRegistry::indexers().hydrate_destination_cooldowns(destination_cooldowns);
        let scheduler = Self {
            state: Arc::new(Mutex::new(SchedulerState {
                entries,
                quota_by_account,
                rss_cadence,
                dirty: HashSet::new(),
                dirty_rss_cadence: HashSet::new(),
            })),
            persistence: Some(store),
        };
        scheduler.spawn_flush_task();
        Ok(scheduler)
    }

    fn spawn_flush_task(&self) {
        let Some(store) = self.persistence.clone() else {
            return;
        };
        let state = self.state.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(500));
            let mut last_prune = Instant::now();
            loop {
                interval.tick().await;
                if let Err(error) = flush_dirty_state(&store, &state).await {
                    warn!(error = %error, "failed to flush upstream scheduler state");
                }
                if scheduler_prune_due(last_prune, Instant::now(), SCHEDULER_PRUNE_INTERVAL) {
                    last_prune = Instant::now();
                    if let Err(error) = store.prune_stale_rows(Utc::now()).await {
                        warn!(error = %error, "failed to prune stale upstream scheduler state");
                    }
                }
            }
        });
    }

    pub async fn flush_pending(&self) -> AppResult<()> {
        let Some(store) = self.persistence.clone() else {
            return Ok(());
        };
        flush_dirty_state(&store, &self.state).await
    }

    async fn forget_cooldown(
        &self,
        destination_key: &str,
        observed_at: DateTime<Utc>,
    ) -> AppResult<bool> {
        let store = self.persistence.clone();
        let _cooldown_writes = match store.as_ref() {
            Some(store) => Some(store.cooldown_writes.lock().await),
            None => None,
        };
        let registry = RateLimitRegistry::indexers();
        let destination = DestinationKey::from(destination_key);
        if registry
            .destination_cooldown_reason(&destination)
            .is_none_or(|(_, latest)| latest != observed_at)
        {
            return Ok(false);
        }
        // The stored row first: if that fails the cooldown stays, to be tried
        // again, and a restart cannot bring back one reported as lifted.
        if let Some(store) = store.as_ref() {
            store.delete_destination_cooldown(destination_key).await?;
        }
        // A refusal recorded meanwhile stays, and the next flush stores it.
        Ok(registry.clear_destination_cooldown_if_observed(&destination, observed_at))
    }
}

#[async_trait]
impl UpstreamScheduler for InMemoryUpstreamScheduler {
    async fn forget_destination_cooldown(
        &self,
        destination_key: &str,
        observed_at: DateTime<Utc>,
    ) -> AppResult<bool> {
        self.forget_cooldown(destination_key, observed_at).await
    }

    async fn admit_batch(
        &self,
        request: SchedulerBatchRequest,
    ) -> AppResult<SchedulerBatchDecision> {
        let mut scored = request
            .candidates
            .into_iter()
            .map(|candidate| {
                let score = candidate_score(&candidate, request.now);
                (candidate, score)
            })
            .collect::<Vec<_>>();
        scored.sort_by(|(_, left), (_, right)| {
            right.partial_cmp(left).unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut decisions = Vec::with_capacity(scored.len());
        {
            let mut state = self.state.lock().expect("upstream scheduler lock poisoned");
            for (candidate, _) in scored {
                let key = candidate_state_key(&candidate);
                let operation = candidate.operation;
                let intent = candidate.intent;
                let freshness = candidate.freshness.clone();
                let quota_entry = candidate
                    .account_quota_key
                    .as_ref()
                    .and_then(|account| state.quota_by_account.get(account));
                let decision =
                    decide_candidate(candidate, request.now, state.entries.get(&key), quota_entry);
                record_decision_in_state(
                    &mut state,
                    key,
                    &decision,
                    operation,
                    intent,
                    freshness.as_ref(),
                );
                decisions.push(decision);
            }
        }

        Ok(SchedulerBatchDecision {
            batch_id: request.batch_id,
            decisions,
        })
    }

    async fn record_feedback(&self, feedback: SchedulerFeedback) -> AppResult<()> {
        let is_rss_feedback = feedback.lease.as_ref().is_some_and(|lease| {
            lease.operation == SchedulerOperation::Rss
                || lease.intent == SchedulerIntent::BackgroundRss
        });
        let key = SchedulerStateKey {
            host_key: feedback.host_key.clone(),
            destination_key: feedback.destination_key.clone(),
            account_quota_key: feedback.account_quota_key.clone(),
            rss_request_key: feedback
                .lease
                .as_ref()
                .and_then(|lease| lease.rss_request_key.clone()),
        };
        let cooldown_record = if matches!(feedback.outcome, SchedulerFeedbackOutcome::RateLimited)
            && feedback.cooldown_action == RateLimitCooldownAction::RecordFallback
        {
            // `None` hands the wait to the registry's escalating ladder, which
            // is also what the transport records for a bare 429, so one event
            // cannot be sized twice by two different rules.
            Some(feedback.retry_after.filter(|delay| !delay.is_zero()))
        } else {
            None
        };
        {
            let mut state = self.state.lock().expect("upstream scheduler lock poisoned");
            let entry_snapshot = {
                let entry = state.entries.entry(key.clone()).or_default();
                entry.last_feedback_at = Some(feedback.observed_at);
                entry.last_attempt_at = Some(feedback.observed_at);
                if matches!(
                    feedback.outcome,
                    SchedulerFeedbackOutcome::Success | SchedulerFeedbackOutcome::EmptySuccess
                ) {
                    entry.last_successful_at = Some(feedback.observed_at);
                }
                apply_quota_observation(entry, &feedback);
                entry.last_decision = Some(
                    match feedback.outcome {
                        SchedulerFeedbackOutcome::Success => "feedback:success",
                        SchedulerFeedbackOutcome::EmptySuccess => "feedback:empty_success",
                        SchedulerFeedbackOutcome::RateLimited => "feedback:rate_limited",
                        SchedulerFeedbackOutcome::TransportFailure => "feedback:transport_failure",
                        SchedulerFeedbackOutcome::ProviderFailure => "feedback:provider_failure",
                        SchedulerFeedbackOutcome::Cancelled => "feedback:cancelled",
                    }
                    .to_string(),
                );
                entry.clone()
            };
            state.dirty.insert(key.clone());
            if let Some(account_key) = key.account_quota_key.clone() {
                update_account_quota_index(
                    &mut state.quota_by_account,
                    account_key,
                    &entry_snapshot,
                );
            }
            let quota_entry = key
                .account_quota_key
                .as_ref()
                .and_then(|account| state.quota_by_account.get(account))
                .unwrap_or(&entry_snapshot);
            let quota_is_fresh = !quota_is_stale(quota_entry, feedback.observed_at);
            let quota_exhausted = quota_is_fresh && observed_quota_exhausted(quota_entry);
            let api_remaining = quota_is_fresh
                .then(|| api_remaining_fraction(quota_entry))
                .flatten();
            if is_rss_feedback {
                let cadence = state.rss_cadence.entry(key.clone()).or_default();
                cadence.last_attempt_at = Some(feedback.observed_at);
                cadence.target_interval = Some(rss_target_interval_for_quota(
                    api_remaining,
                    quota_exhausted,
                ));
                if matches!(
                    feedback.outcome,
                    SchedulerFeedbackOutcome::Success | SchedulerFeedbackOutcome::EmptySuccess
                ) {
                    let previous_poll_at = cadence.last_successful_poll_at;
                    cadence.last_successful_poll_at = Some(feedback.observed_at);
                    cadence.estimated_feed_depth = feedback.rss_feed_result_count;
                    // A gap is only what the poll could not read back to: the
                    // window between the previous newest release and the
                    // oldest release this poll returned.
                    if !rss_poll_reached_marker(
                        cadence.last_seen_release_identity.as_deref(),
                        cadence.last_seen_release_published_at,
                        &feedback.rss_seen_release_identities,
                        feedback.rss_oldest_release_published_at,
                        feedback.rss_stopped_at_page_ceiling,
                    ) {
                        cadence.last_feed_gap_start_at =
                            cadence.last_seen_release_published_at.or(previous_poll_at);
                        cadence.last_feed_gap_end_at = feedback
                            .rss_oldest_release_published_at
                            .or(feedback.rss_last_seen_release_published_at)
                            .or(Some(feedback.observed_at));
                    }
                    // The marker only moves forward, and its identity and
                    // publish time always describe the same release. A
                    // publish time after the poll itself is bogus and must
                    // not become, or pin, the marker.
                    match (
                        feedback.rss_last_seen_release_published_at,
                        cadence.last_seen_release_published_at,
                    ) {
                        (Some(newest), _) if newest > feedback.observed_at => {}
                        (Some(newest), Some(previous)) if newest < previous => {}
                        (Some(newest), _) => {
                            cadence.last_seen_release_identity =
                                feedback.rss_last_seen_release_identity.clone();
                            cadence.last_seen_release_published_at = Some(newest);
                        }
                        (None, _) => {
                            if let Some(identity) = feedback.rss_last_seen_release_identity.clone()
                            {
                                cadence.last_seen_release_identity = Some(identity);
                                cadence.last_seen_release_published_at = None;
                            }
                        }
                    }
                }
                let target_interval = cadence.target_interval.unwrap_or_else(rss_target_interval);
                cadence.latest_safe_poll_at = chrono::Duration::from_std(target_interval)
                    .ok()
                    .map(|duration| feedback.observed_at + duration);
                cadence.freshness_risk = match feedback.outcome {
                    SchedulerFeedbackOutcome::Success | SchedulerFeedbackOutcome::EmptySuccess => {
                        0.0
                    }
                    SchedulerFeedbackOutcome::RateLimited => 0.5,
                    SchedulerFeedbackOutcome::TransportFailure
                    | SchedulerFeedbackOutcome::ProviderFailure => 0.75,
                    SchedulerFeedbackOutcome::Cancelled => cadence.freshness_risk,
                };
                cadence.destination_recent_activity_at = Some(feedback.observed_at);
                state.dirty_rss_cadence.insert(key.clone());
            }
        }
        if let Some(retry_after) = cooldown_record {
            let registry = RateLimitRegistry::indexers();
            let _ = match retry_after {
                Some(delay) => {
                    registry
                        .record_destination_cooldown(
                            &key.destination_key,
                            delay,
                            RetryAfterSource::Seconds,
                        )
                        .await
                }
                None => {
                    registry
                        .record_destination_fallback_cooldown(&key.destination_key)
                        .await
                }
            };
        }
        Ok(())
    }

    async fn snapshot(&self, filter: SchedulerSnapshotFilter) -> AppResult<SchedulerSnapshot> {
        let state = self.state.lock().expect("upstream scheduler lock poisoned");
        let entries = state
            .entries
            .iter()
            .filter(|(key, _)| {
                filter
                    .host_key
                    .as_ref()
                    .is_none_or(|host| host == &key.host_key)
                    && filter
                        .destination_key
                        .as_ref()
                        .is_none_or(|destination| destination == &key.destination_key)
                    && filter
                        .account_quota_key
                        .as_ref()
                        .is_none_or(|account| Some(account) == key.account_quota_key.as_ref())
            })
            .map(|(key, entry)| {
                let cadence = state.rss_cadence.get(key);
                let quota_entry = key
                    .account_quota_key
                    .as_ref()
                    .and_then(|account| state.quota_by_account.get(account))
                    .unwrap_or(entry);
                let now = Utc::now();
                SchedulerSnapshotEntry {
                    host_key: key.host_key.clone(),
                    destination_key: key.destination_key.clone(),
                    account_quota_key: key.account_quota_key.clone(),
                    rss_request_key: key.rss_request_key.clone(),
                    last_decision: entry.last_decision.clone(),
                    last_feedback_at: entry.last_feedback_at,
                    last_successful_at: entry.last_successful_at,
                    last_attempt_at: entry.last_attempt_at,
                    cooldown_until: destination_cooldown_until(&key.destination_key, now),
                    api_remaining_fraction: api_remaining_fraction(quota_entry),
                    quota_observed_at: quota_entry.quota_observed_at,
                    quota_probe_after: quota_entry.quota_probe_after,
                    quota_reset_at: quota_entry.quota_reset_at,
                    quota_source: quota_entry.quota_source.clone(),
                    quota_stale: quota_is_stale(quota_entry, now),
                    rss_last_successful_poll_at: cadence
                        .and_then(|entry| entry.last_successful_poll_at),
                    rss_last_attempt_at: cadence.and_then(|entry| entry.last_attempt_at),
                    rss_target_interval: cadence.and_then(|entry| entry.target_interval),
                    rss_latest_safe_poll_at: cadence.and_then(|entry| entry.latest_safe_poll_at),
                    rss_estimated_feed_depth: cadence.and_then(|entry| entry.estimated_feed_depth),
                    rss_freshness_risk: cadence.map(|entry| entry.freshness_risk),
                    rss_destination_recent_activity_at: cadence
                        .and_then(|entry| entry.destination_recent_activity_at),
                    rss_last_seen_release_identity: cadence
                        .and_then(|entry| entry.last_seen_release_identity.clone()),
                    rss_last_seen_release_published_at: cadence
                        .and_then(|entry| entry.last_seen_release_published_at),
                    rss_last_feed_gap_start_at: cadence
                        .and_then(|entry| entry.last_feed_gap_start_at),
                    rss_last_feed_gap_end_at: cadence.and_then(|entry| entry.last_feed_gap_end_at),
                    admitted_count: entry.admitted_count,
                    deferred_count: entry.deferred_count,
                    skipped_count: entry.skipped_count,
                }
            })
            .collect();

        Ok(SchedulerSnapshot { entries })
    }

    async fn flush_pending(&self) -> AppResult<()> {
        InMemoryUpstreamScheduler::flush_pending(self).await
    }
}

fn record_decision_in_state(
    state: &mut SchedulerState,
    key: SchedulerStateKey,
    decision: &SchedulerAdmission,
    operation: SchedulerOperation,
    intent: SchedulerIntent,
    freshness: Option<&RssFreshnessContext>,
) {
    let label = decision_label(decision);
    let entry = state.entries.entry(key.clone()).or_default();
    entry.last_decision = Some(label.to_string());
    match decision {
        SchedulerAdmission::Admit { .. } => entry.admitted_count += 1,
        SchedulerAdmission::Defer { .. } => entry.deferred_count += 1,
        SchedulerAdmission::Skip { .. } => entry.skipped_count += 1,
    }
    state.dirty.insert(key.clone());
    if matches!(decision, SchedulerAdmission::Defer { .. })
        && operation == SchedulerOperation::Rss
        && intent == SchedulerIntent::BackgroundRss
        && let Some(freshness) = freshness
    {
        let cadence = state.rss_cadence.entry(key.clone()).or_default();
        cadence.target_interval = Some(match decision {
            SchedulerAdmission::Defer {
                reason: DeferralReason::AccountQuotaProbePending,
                retry_after,
                ..
            } => std::cmp::max(
                freshness.target_interval,
                retry_after.unwrap_or(EXHAUSTED_QUOTA_PROBE_AFTER),
            ),
            _ => freshness.target_interval,
        });
        cadence.latest_safe_poll_at = Some(freshness.latest_safe_poll_at);
        cadence.estimated_feed_depth = freshness.estimated_feed_depth;
        cadence.freshness_risk = freshness.freshness_risk;
        cadence.destination_recent_activity_at = freshness.destination_recent_activity_at;
        state.dirty_rss_cadence.insert(key);
    }
}

fn quota_index_from_entries(
    entries: &HashMap<SchedulerStateKey, SchedulerStateEntry>,
) -> HashMap<AccountQuotaKey, SchedulerStateEntry> {
    let mut quota_by_account = HashMap::new();
    for (key, entry) in entries {
        let Some(account_key) = key.account_quota_key.clone() else {
            continue;
        };
        update_account_quota_index(&mut quota_by_account, account_key, entry);
    }
    quota_by_account
}

fn update_account_quota_index(
    quota_by_account: &mut HashMap<AccountQuotaKey, SchedulerStateEntry>,
    account_key: AccountQuotaKey,
    candidate: &SchedulerStateEntry,
) {
    if !entry_has_quota_observation(candidate) {
        return;
    }

    match quota_by_account.get(&account_key) {
        Some(existing) if !quota_observation_is_newer(candidate, existing) => {}
        _ => {
            quota_by_account.insert(account_key, candidate.clone());
        }
    }
}

fn entry_has_quota_observation(entry: &SchedulerStateEntry) -> bool {
    entry.quota_observed_at.is_some()
        || entry.api_current.is_some()
        || entry.api_max.is_some()
        || entry.grab_current.is_some()
        || entry.grab_max.is_some()
}

fn quota_observation_is_newer(
    candidate: &SchedulerStateEntry,
    existing: &SchedulerStateEntry,
) -> bool {
    match (candidate.quota_observed_at, existing.quota_observed_at) {
        (Some(candidate_at), Some(existing_at)) => candidate_at >= existing_at,
        (Some(_), None) => true,
        (None, Some(_)) => false,
        (None, None) => false,
    }
}

fn apply_quota_observation(entry: &mut SchedulerStateEntry, feedback: &SchedulerFeedback) {
    let observed_quota = feedback.observed_api_current.is_some()
        || feedback.observed_api_max.is_some()
        || feedback.observed_grab_current.is_some()
        || feedback.observed_grab_max.is_some();
    if !observed_quota {
        return;
    }

    if entry
        .quota_observed_at
        .is_some_and(|observed_at| feedback.observed_at < observed_at)
    {
        return;
    }

    if let Some(value) = feedback.observed_api_current {
        entry.api_current = Some(value);
    }
    if let Some(value) = feedback.observed_api_max {
        entry.api_max = Some(value);
    }
    if let Some(value) = feedback.observed_grab_current {
        entry.grab_current = Some(value);
    }
    if let Some(value) = feedback.observed_grab_max {
        entry.grab_max = Some(value);
    }
    entry.quota_observed_at = Some(feedback.observed_at);
    entry.quota_probe_after = observed_quota_exhausted(entry)
        .then(|| chrono::Duration::from_std(EXHAUSTED_QUOTA_PROBE_AFTER).ok())
        .flatten()
        .map(|delay| feedback.observed_at + delay);
    // TODO: Populate quota_reset_at only when provider/plugin feedback supplies a trusted reset time.
    entry.quota_source = Some("scheduler_feedback".to_string());
}

#[derive(Clone)]
struct SqlUpstreamSchedulerStore {
    datastore: StoreDatastore,
    /// Held from draining the dirty cooldowns until they are written, and
    /// while one is lifted: a flush already under way would restore its row.
    cooldown_writes: Arc<tokio::sync::Mutex<()>>,
}

impl SqlUpstreamSchedulerStore {
    fn new(datastore: StoreDatastore) -> Self {
        Self {
            datastore,
            cooldown_writes: Arc::default(),
        }
    }

    async fn prune_stale_rows(&self, now: DateTime<Utc>) -> AppResult<()> {
        let retention = chrono::Duration::from_std(SCHEDULER_STATE_RETENTION)
            .unwrap_or_else(|_| chrono::Duration::days(30));
        let state_cutoff = now - retention;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "prune_upstream_scheduler_rows",
            move |tx| {
                Box::pin(async move {
                    tx.execute(
                        "DELETE FROM upstream_destination_cooldowns
                         WHERE cooldown_until <= {}",
                        &[SqlArg::Timestamp(now)],
                    )
                    .await?;
                    tx.execute(
                        "DELETE FROM upstream_scheduler_states
                         WHERE updated_at < {}
                           AND NOT EXISTS (
                               SELECT 1
                               FROM upstream_destination_cooldowns
                               WHERE upstream_destination_cooldowns.destination_key = upstream_scheduler_states.destination_key
                                 AND upstream_destination_cooldowns.cooldown_until > {}
                           )",
                        &[SqlArg::Timestamp(state_cutoff), SqlArg::Timestamp(now)],
                    )
                    .await?;
                    tx.execute(
                        "DELETE FROM upstream_scheduler_rss_cadence
                         WHERE updated_at < {}
                           AND (latest_safe_poll_at IS NULL OR latest_safe_poll_at < {})
                           AND NOT EXISTS (
                               SELECT 1
                               FROM upstream_destination_cooldowns
                               WHERE upstream_destination_cooldowns.destination_key = upstream_scheduler_rss_cadence.destination_key
                                 AND upstream_destination_cooldowns.cooldown_until > {}
                           )",
                        &[
                            SqlArg::Timestamp(state_cutoff),
                            SqlArg::Timestamp(now),
                            SqlArg::Timestamp(now),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn load_entries(&self) -> AppResult<HashMap<SchedulerStateKey, SchedulerStateEntry>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT host_key, destination_key, account_quota_key, rss_request_key,
                    api_current, api_max, grab_current, grab_max, quota_observed_at,
                    quota_probe_after, quota_reset_at, quota_source, last_decision,
                    last_feedback_at, last_successful_at, last_attempt_at,
                    admitted_count, deferred_count, skipped_count
             FROM upstream_scheduler_states",
            &[],
        )
        .await?;

        let mut entries = HashMap::new();
        for row in rows {
            let (key, entry) = row_to_scheduler_entry(&row)?;
            entries.insert(key, entry);
        }
        Ok(entries)
    }

    async fn load_rss_cadence(&self) -> AppResult<HashMap<SchedulerStateKey, RssCadenceEntry>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT host_key, destination_key, account_quota_key, rss_request_key,
                    last_successful_poll_at, last_attempt_at, target_interval_seconds,
                    latest_safe_poll_at, estimated_feed_depth, freshness_risk,
                    destination_recent_activity_at, last_seen_release_identity,
                    last_seen_release_published_at, last_feed_gap_start_at,
                    last_feed_gap_end_at
             FROM upstream_scheduler_rss_cadence",
            &[],
        )
        .await?;

        let mut entries = HashMap::new();
        for row in rows {
            let account_quota_key = row.text("account_quota_key")?.trim().to_string();
            let rss_request_key = row
                .opt_text("rss_request_key")?
                .and_then(|value| (!value.trim().is_empty()).then(|| value.trim().to_string()));
            let key = SchedulerStateKey {
                host_key: HostKey::from(row.text("host_key")?),
                destination_key: DestinationKey::from(row.text("destination_key")?),
                account_quota_key: (!account_quota_key.is_empty())
                    .then(|| AccountQuotaKey::from(account_quota_key)),
                rss_request_key,
            };
            let target_interval = row
                .opt_i64("target_interval_seconds")?
                .and_then(|seconds| (seconds > 0).then(|| Duration::from_secs(seconds as u64)));
            let estimated_feed_depth = row
                .opt_i64("estimated_feed_depth")?
                .map(|value| value.max(0).min(u32::MAX as i64) as u32);
            entries.insert(
                key,
                RssCadenceEntry {
                    last_successful_poll_at: row.opt_timestamp("last_successful_poll_at")?,
                    last_attempt_at: row.opt_timestamp("last_attempt_at")?,
                    target_interval,
                    latest_safe_poll_at: row.opt_timestamp("latest_safe_poll_at")?,
                    estimated_feed_depth,
                    freshness_risk: row.opt_f64("freshness_risk")?.unwrap_or_default(),
                    destination_recent_activity_at: row
                        .opt_timestamp("destination_recent_activity_at")?,
                    last_seen_release_identity: row.opt_text("last_seen_release_identity")?,
                    last_seen_release_published_at: row
                        .opt_timestamp("last_seen_release_published_at")?,
                    last_feed_gap_start_at: row.opt_timestamp("last_feed_gap_start_at")?,
                    last_feed_gap_end_at: row.opt_timestamp("last_feed_gap_end_at")?,
                },
            );
        }
        Ok(entries)
    }

    async fn load_destination_cooldowns(&self) -> AppResult<Vec<PersistedDestinationCooldown>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT destination_key, cooldown_until, retry_after_seconds, source,
                    status_code, message, reason_code, observed_at
             FROM upstream_destination_cooldowns",
            &[],
        )
        .await?;

        let mut cooldowns = Vec::new();
        for row in rows {
            let source = RetryAfterSource::from_persistent_str(&row.text("source")?)
                .unwrap_or(RetryAfterSource::ExistingCooldown);
            let retry_after = row
                .opt_i64("retry_after_seconds")?
                .and_then(|seconds| (seconds > 0).then(|| Duration::from_secs(seconds as u64)));
            let status_code = row
                .opt_i64("status_code")?
                .and_then(|value| u16::try_from(value).ok());
            cooldowns.push(PersistedDestinationCooldown {
                destination_key: DestinationKey::from(row.text("destination_key")?),
                cooldown_until: row
                    .opt_timestamp("cooldown_until")?
                    .unwrap_or_else(Utc::now),
                retry_after,
                source,
                status_code,
                message: row.opt_text("message")?,
                reason_code: row.opt_text("reason_code")?,
                observed_at: row.opt_timestamp("observed_at")?.unwrap_or_else(Utc::now),
            });
        }
        Ok(cooldowns)
    }

    async fn flush_entries(
        &self,
        entries: Vec<(SchedulerStateKey, SchedulerStateEntry)>,
    ) -> AppResult<()> {
        self.flush_upserts(
            "flush_upstream_scheduler_states",
            vec![Self::scheduler_state_upserts(entries)],
        )
        .await
    }

    async fn flush_rss_cadence(
        &self,
        entries: Vec<(SchedulerStateKey, RssCadenceEntry)>,
    ) -> AppResult<()> {
        self.flush_upserts(
            "flush_upstream_scheduler_rss_cadence",
            vec![Self::rss_cadence_upserts(entries)],
        )
        .await
    }

    async fn delete_destination_cooldown(&self, destination_key: &str) -> AppResult<()> {
        let destination_key = destination_key.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_upstream_destination_cooldown",
            move |tx| {
                let destination_key = destination_key.clone();
                Box::pin(async move {
                    tx.execute(
                        "DELETE FROM upstream_destination_cooldowns
                         WHERE destination_key = {}",
                        &[SqlArg::Text(destination_key)],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn flush_destination_cooldowns(
        &self,
        cooldowns: Vec<PersistedDestinationCooldown>,
    ) -> AppResult<()> {
        self.flush_upserts(
            "flush_upstream_destination_cooldowns",
            vec![Self::destination_cooldown_upserts(cooldowns)],
        )
        .await
    }

    /// Run each batch's statement once per argument row, batches in order,
    /// in one transaction. Nothing to write opens no transaction.
    async fn flush_upserts(
        &self,
        op_name: &'static str,
        batches: Vec<UpsertBatch>,
    ) -> AppResult<()> {
        if batches.iter().all(|(_, rows)| rows.is_empty()) {
            return Ok(());
        }
        SqlRuntime::run_in_transaction(&self.datastore, op_name, move |tx| {
            let batches = batches.clone();
            Box::pin(async move {
                for (sql, rows) in &batches {
                    for args in rows {
                        tx.execute(sql, args).await?;
                    }
                }
                Ok(())
            })
        })
        .await
    }

    fn scheduler_state_upserts(
        entries: Vec<(SchedulerStateKey, SchedulerStateEntry)>,
    ) -> UpsertBatch {
        const UPSERT_STATE_SQL: &str = "INSERT INTO upstream_scheduler_states (
                    host_key, destination_key, account_quota_key, rss_request_key,
                    api_current, api_max, grab_current, grab_max, quota_observed_at,
                    quota_probe_after, quota_reset_at, quota_source, last_decision,
                    last_feedback_at, last_successful_at, last_attempt_at, admitted_count,
                    deferred_count, skipped_count, updated_at
                 )
                 VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
                 ON CONFLICT (host_key, destination_key, account_quota_key, rss_request_key)
                 DO UPDATE SET
                    api_current = CASE
                        WHEN excluded.quota_observed_at IS NOT NULL THEN excluded.api_current
                        ELSE upstream_scheduler_states.api_current
                    END,
                    api_max = CASE
                        WHEN excluded.quota_observed_at IS NOT NULL THEN excluded.api_max
                        ELSE upstream_scheduler_states.api_max
                    END,
                    grab_current = CASE
                        WHEN excluded.quota_observed_at IS NOT NULL THEN excluded.grab_current
                        ELSE upstream_scheduler_states.grab_current
                    END,
                    grab_max = CASE
                        WHEN excluded.quota_observed_at IS NOT NULL THEN excluded.grab_max
                        ELSE upstream_scheduler_states.grab_max
                    END,
                    quota_observed_at = COALESCE(excluded.quota_observed_at, upstream_scheduler_states.quota_observed_at),
                    quota_probe_after = COALESCE(excluded.quota_probe_after, upstream_scheduler_states.quota_probe_after),
                    quota_reset_at = COALESCE(excluded.quota_reset_at, upstream_scheduler_states.quota_reset_at),
                    quota_source = COALESCE(excluded.quota_source, upstream_scheduler_states.quota_source),
                    last_decision = COALESCE(excluded.last_decision, upstream_scheduler_states.last_decision),
                    last_feedback_at = COALESCE(excluded.last_feedback_at, upstream_scheduler_states.last_feedback_at),
                    last_successful_at = COALESCE(excluded.last_successful_at, upstream_scheduler_states.last_successful_at),
                    last_attempt_at = COALESCE(excluded.last_attempt_at, upstream_scheduler_states.last_attempt_at),
                    admitted_count = excluded.admitted_count,
                    deferred_count = excluded.deferred_count,
                    skipped_count = excluded.skipped_count,
                    updated_at = excluded.updated_at";

        let updated_at = Utc::now();
        let arg_rows: Vec<Vec<SqlArg>> = entries
            .into_iter()
            .map(|(key, entry)| {
                vec![
                    SqlArg::Text(key.host_key.to_string()),
                    SqlArg::Text(key.destination_key.to_string()),
                    SqlArg::Text(
                        key.account_quota_key
                            .as_ref()
                            .map_or_default(ToString::to_string),
                    ),
                    SqlArg::Text(key.rss_request_key.clone().unwrap_or_default()),
                    SqlArg::OptI64(entry.api_current.map(|value| value as i64)),
                    SqlArg::OptI64(entry.api_max.map(|value| value as i64)),
                    SqlArg::OptI64(entry.grab_current.map(|value| value as i64)),
                    SqlArg::OptI64(entry.grab_max.map(|value| value as i64)),
                    SqlArg::OptTimestamp(entry.quota_observed_at),
                    SqlArg::OptTimestamp(entry.quota_probe_after),
                    SqlArg::OptTimestamp(entry.quota_reset_at),
                    SqlArg::OptText(entry.quota_source),
                    SqlArg::OptText(entry.last_decision),
                    SqlArg::OptTimestamp(entry.last_feedback_at),
                    SqlArg::OptTimestamp(entry.last_successful_at),
                    SqlArg::OptTimestamp(entry.last_attempt_at),
                    SqlArg::I64(entry.admitted_count as i64),
                    SqlArg::I64(entry.deferred_count as i64),
                    SqlArg::I64(entry.skipped_count as i64),
                    SqlArg::Timestamp(updated_at),
                ]
            })
            .collect();
        (UPSERT_STATE_SQL, arg_rows)
    }

    fn rss_cadence_upserts(entries: Vec<(SchedulerStateKey, RssCadenceEntry)>) -> UpsertBatch {
        const UPSERT_CADENCE_SQL: &str = "INSERT INTO upstream_scheduler_rss_cadence (
                    host_key, destination_key, account_quota_key, rss_request_key,
                    last_successful_poll_at, last_attempt_at, target_interval_seconds,
                    latest_safe_poll_at, estimated_feed_depth, freshness_risk,
                    destination_recent_activity_at, last_seen_release_identity,
                    last_seen_release_published_at, last_feed_gap_start_at,
                    last_feed_gap_end_at, updated_at
                 )
                 VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
                 ON CONFLICT (host_key, destination_key, account_quota_key, rss_request_key)
                 DO UPDATE SET
                    last_successful_poll_at = COALESCE(excluded.last_successful_poll_at, upstream_scheduler_rss_cadence.last_successful_poll_at),
                    last_attempt_at = COALESCE(excluded.last_attempt_at, upstream_scheduler_rss_cadence.last_attempt_at),
                    target_interval_seconds = excluded.target_interval_seconds,
                    latest_safe_poll_at = COALESCE(excluded.latest_safe_poll_at, upstream_scheduler_rss_cadence.latest_safe_poll_at),
                    estimated_feed_depth = COALESCE(excluded.estimated_feed_depth, upstream_scheduler_rss_cadence.estimated_feed_depth),
                    freshness_risk = excluded.freshness_risk,
                    destination_recent_activity_at = COALESCE(excluded.destination_recent_activity_at, upstream_scheduler_rss_cadence.destination_recent_activity_at),
                    last_seen_release_identity = COALESCE(excluded.last_seen_release_identity, upstream_scheduler_rss_cadence.last_seen_release_identity),
                    last_seen_release_published_at = COALESCE(excluded.last_seen_release_published_at, upstream_scheduler_rss_cadence.last_seen_release_published_at),
                    last_feed_gap_start_at = COALESCE(excluded.last_feed_gap_start_at, upstream_scheduler_rss_cadence.last_feed_gap_start_at),
                    last_feed_gap_end_at = COALESCE(excluded.last_feed_gap_end_at, upstream_scheduler_rss_cadence.last_feed_gap_end_at),
                    updated_at = excluded.updated_at";

        let updated_at = Utc::now();
        let arg_rows: Vec<Vec<SqlArg>> = entries
            .into_iter()
            .map(|(key, entry)| {
                // An entry persisted before any feedback tick has no interval of
                // its own; the row reads back as `Some(..)` and outranks the
                // process default, so the fallback written here must be the
                // env-aware healthy tier or a restart resurrects the shipped
                // cadence over `SCRYER_RSS_TARGET_INTERVAL_SECS`.
                let target_interval_seconds = entry
                    .target_interval
                    .unwrap_or_else(rss_target_interval)
                    .as_secs()
                    .min(i64::MAX as u64) as i64;
                vec![
                    SqlArg::Text(key.host_key.to_string()),
                    SqlArg::Text(key.destination_key.to_string()),
                    SqlArg::Text(
                        key.account_quota_key
                            .as_ref()
                            .map_or_default(ToString::to_string),
                    ),
                    SqlArg::Text(key.rss_request_key.clone().unwrap_or_default()),
                    SqlArg::OptTimestamp(entry.last_successful_poll_at),
                    SqlArg::OptTimestamp(entry.last_attempt_at),
                    SqlArg::I64(target_interval_seconds),
                    SqlArg::OptTimestamp(entry.latest_safe_poll_at),
                    SqlArg::OptI64(entry.estimated_feed_depth.map(i64::from)),
                    SqlArg::F64(entry.freshness_risk),
                    SqlArg::OptTimestamp(entry.destination_recent_activity_at),
                    SqlArg::OptText(entry.last_seen_release_identity),
                    SqlArg::OptTimestamp(entry.last_seen_release_published_at),
                    SqlArg::OptTimestamp(entry.last_feed_gap_start_at),
                    SqlArg::OptTimestamp(entry.last_feed_gap_end_at),
                    SqlArg::Timestamp(updated_at),
                ]
            })
            .collect();
        (UPSERT_CADENCE_SQL, arg_rows)
    }

    fn destination_cooldown_upserts(cooldowns: Vec<PersistedDestinationCooldown>) -> UpsertBatch {
        const UPSERT_COOLDOWN_SQL: &str = "INSERT INTO upstream_destination_cooldowns (
                    destination_key, cooldown_until, retry_after_seconds, source,
                    status_code, message, reason_code, observed_at, updated_at
                 )
                 VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {})
                 ON CONFLICT (destination_key)
                 DO UPDATE SET
                    cooldown_until = excluded.cooldown_until,
                    retry_after_seconds = excluded.retry_after_seconds,
                    source = excluded.source,
                    status_code = excluded.status_code,
                    message = excluded.message,
                    reason_code = excluded.reason_code,
                    observed_at = excluded.observed_at,
                    updated_at = excluded.updated_at";

        let updated_at = Utc::now();
        let arg_rows: Vec<Vec<SqlArg>> = cooldowns
            .into_iter()
            .map(|cooldown| {
                let retry_after_seconds = cooldown
                    .retry_after
                    .map(|duration| duration.as_secs().min(i64::MAX as u64) as i64);
                vec![
                    SqlArg::Text(cooldown.destination_key.to_string()),
                    SqlArg::Timestamp(cooldown.cooldown_until),
                    SqlArg::OptI64(retry_after_seconds),
                    SqlArg::Text(cooldown.source.as_persistent_str().to_string()),
                    SqlArg::OptI64(cooldown.status_code.map(i64::from)),
                    SqlArg::OptText(cooldown.message),
                    SqlArg::OptText(cooldown.reason_code),
                    SqlArg::Timestamp(cooldown.observed_at),
                    SqlArg::Timestamp(updated_at),
                ]
            })
            .collect();
        (UPSERT_COOLDOWN_SQL, arg_rows)
    }
}

/// One upsert statement and the argument rows it runs with.
type UpsertBatch = (&'static str, Vec<Vec<SqlArg>>);

type DirtySchedulerEntries = Vec<(SchedulerStateKey, SchedulerStateEntry)>;
type DirtyRssCadenceEntries = Vec<(SchedulerStateKey, RssCadenceEntry)>;

fn drain_dirty_state(
    state: &Arc<Mutex<SchedulerState>>,
) -> (DirtySchedulerEntries, DirtyRssCadenceEntries) {
    let mut state = state.lock().expect("upstream scheduler lock poisoned");
    let dirty = std::mem::take(&mut state.dirty);
    let dirty_rss = std::mem::take(&mut state.dirty_rss_cadence);
    let entries = dirty
        .into_iter()
        .filter_map(|key| state.entries.get(&key).cloned().map(|entry| (key, entry)))
        .collect();
    let rss_cadence = dirty_rss
        .into_iter()
        .filter_map(|key| {
            state
                .rss_cadence
                .get(&key)
                .cloned()
                .map(|entry| (key, entry))
        })
        .collect();
    (entries, rss_cadence)
}

async fn flush_dirty_state(
    store: &SqlUpstreamSchedulerStore,
    state: &Arc<Mutex<SchedulerState>>,
) -> AppResult<()> {
    let _cooldown_writes = store.cooldown_writes.lock().await;
    let (entries, rss_cadence) = drain_dirty_state(state);
    let destination_cooldowns = RateLimitRegistry::indexers().drain_dirty_destination_cooldowns();
    if entries.is_empty() && rss_cadence.is_empty() && destination_cooldowns.is_empty() {
        return Ok(());
    }

    let entry_keys = entries
        .iter()
        .map(|(key, _)| key.clone())
        .collect::<Vec<_>>();
    let rss_keys = rss_cadence
        .iter()
        .map(|(key, _)| key.clone())
        .collect::<Vec<_>>();

    // One transaction for all three sets. If it fails nothing was written,
    // so the per-set sequence below runs and keeps its partial-write and
    // requeue behaviour.
    let combined = store
        .flush_upserts(
            "flush_upstream_scheduler_dirty_state",
            vec![
                SqlUpstreamSchedulerStore::scheduler_state_upserts(entries.clone()),
                SqlUpstreamSchedulerStore::rss_cadence_upserts(rss_cadence.clone()),
                SqlUpstreamSchedulerStore::destination_cooldown_upserts(
                    destination_cooldowns.clone(),
                ),
            ],
        )
        .await;
    if combined.is_ok() {
        return Ok(());
    }

    if let Err(error) = store.flush_entries(entries).await {
        requeue_dirty_entries(state, entry_keys);
        requeue_dirty_rss_cadence(state, rss_keys);
        RateLimitRegistry::indexers().requeue_dirty_destination_cooldowns(destination_cooldowns);
        return Err(error);
    }
    if let Err(error) = store.flush_rss_cadence(rss_cadence).await {
        requeue_dirty_rss_cadence(state, rss_keys);
        RateLimitRegistry::indexers().requeue_dirty_destination_cooldowns(destination_cooldowns);
        return Err(error);
    }
    if let Err(error) = store
        .flush_destination_cooldowns(destination_cooldowns.clone())
        .await
    {
        RateLimitRegistry::indexers().requeue_dirty_destination_cooldowns(destination_cooldowns);
        return Err(error);
    }
    Ok(())
}

fn requeue_dirty_entries(state: &Arc<Mutex<SchedulerState>>, keys: Vec<SchedulerStateKey>) {
    let mut state = state.lock().expect("upstream scheduler lock poisoned");
    state.dirty.extend(keys);
}

fn requeue_dirty_rss_cadence(state: &Arc<Mutex<SchedulerState>>, keys: Vec<SchedulerStateKey>) {
    let mut state = state.lock().expect("upstream scheduler lock poisoned");
    state.dirty_rss_cadence.extend(keys);
}

fn scheduler_prune_due(last_prune: Instant, now: Instant, interval: Duration) -> bool {
    now.duration_since(last_prune) >= interval
}

fn row_to_scheduler_entry(row: &SqlRow) -> AppResult<(SchedulerStateKey, SchedulerStateEntry)> {
    let account_quota_key = row.text("account_quota_key")?.trim().to_string();
    Ok((
        SchedulerStateKey {
            host_key: HostKey::from(row.text("host_key")?),
            destination_key: DestinationKey::from(row.text("destination_key")?),
            account_quota_key: (!account_quota_key.is_empty())
                .then(|| AccountQuotaKey::from(account_quota_key)),
            rss_request_key: row
                .opt_text("rss_request_key")?
                .and_then(|value| (!value.trim().is_empty()).then(|| value.trim().to_string())),
        },
        SchedulerStateEntry {
            last_decision: row.opt_text("last_decision")?,
            last_feedback_at: row.opt_timestamp("last_feedback_at")?,
            last_successful_at: row.opt_timestamp("last_successful_at")?,
            last_attempt_at: row.opt_timestamp("last_attempt_at")?,
            api_current: row.opt_i64("api_current")?.map(|value| value.max(0) as u64),
            api_max: row.opt_i64("api_max")?.map(|value| value.max(0) as u64),
            grab_current: row
                .opt_i64("grab_current")?
                .map(|value| value.max(0) as u64),
            grab_max: row.opt_i64("grab_max")?.map(|value| value.max(0) as u64),
            quota_observed_at: row.opt_timestamp("quota_observed_at")?,
            quota_probe_after: row.opt_timestamp("quota_probe_after")?,
            quota_reset_at: row.opt_timestamp("quota_reset_at")?,
            quota_source: row.opt_text("quota_source")?,
            admitted_count: row.i64("admitted_count")?.max(0) as u64,
            deferred_count: row.i64("deferred_count")?.max(0) as u64,
            skipped_count: row.i64("skipped_count")?.max(0) as u64,
        },
    ))
}

fn candidate_state_key(candidate: &SchedulerCandidate) -> SchedulerStateKey {
    SchedulerStateKey {
        host_key: candidate.host_key.clone(),
        destination_key: candidate.destination_key.clone(),
        account_quota_key: candidate.account_quota_key.clone(),
        rss_request_key: candidate.rss_request_key.clone(),
    }
}

fn decide_candidate(
    candidate: SchedulerCandidate,
    now: DateTime<Utc>,
    state_entry: Option<&SchedulerStateEntry>,
    quota_entry: Option<&SchedulerStateEntry>,
) -> SchedulerAdmission {
    if candidate.cancel_token.is_cancelled() {
        return SchedulerAdmission::Skip {
            candidate_id: candidate.candidate_id,
            reason: SkipReason::Cancelled,
            retry_after: None,
        };
    }

    if candidate
        .deadline_at
        .is_some_and(|deadline| deadline <= now)
    {
        return SchedulerAdmission::Skip {
            candidate_id: candidate.candidate_id,
            reason: SkipReason::DeadlineExpired,
            retry_after: None,
        };
    }

    if candidate
        .learning_context
        .as_ref()
        .is_some_and(|context| context.suppressed)
    {
        return SchedulerAdmission::Skip {
            candidate_id: candidate.candidate_id,
            reason: SkipReason::LearningSuppressed,
            retry_after: None,
        };
    }

    let effective_quota_entry = quota_entry.or(state_entry);

    if let Some(retry_after) = account_quota_retry_after(&candidate, effective_quota_entry, now) {
        return SchedulerAdmission::Defer {
            candidate_id: candidate.candidate_id,
            retry_after,
            reason: DeferralReason::AccountQuotaProbePending,
        };
    }

    // A user-initiated interactive search must attempt the wire even while the
    // destination is cooling down: silently skipping here renders as an empty
    // "no releases found" in the UI. If the destination is still rate limited,
    // the HTTP layer fails fast and the failure is surfaced per indexer.
    if candidate.intent != SchedulerIntent::InteractiveSearch
        && let Some(retry_after) =
            RateLimitRegistry::indexers().active_destination_cooldown(&candidate.destination_key)
    {
        return SchedulerAdmission::Skip {
            candidate_id: candidate.candidate_id,
            reason: SkipReason::DestinationCooldown,
            retry_after: Some(retry_after),
        };
    }

    if should_defer(&candidate, effective_quota_entry, now) {
        let reason = deferral_reason(&candidate);
        let retry_after = retry_after_for_deferral(&candidate);
        return SchedulerAdmission::Defer {
            candidate_id: candidate.candidate_id,
            retry_after,
            reason,
        };
    }

    let reason = admission_reason(&candidate, now);
    SchedulerAdmission::Admit {
        candidate_id: candidate.candidate_id.clone(),
        lease: SchedulerLease {
            lease_id: Uuid::new_v4().to_string(),
            candidate_id: candidate.candidate_id,
            host_key: candidate.host_key,
            destination_key: candidate.destination_key,
            account_quota_key: candidate.account_quota_key,
            rss_request_key: candidate.rss_request_key,
            operation: candidate.operation,
            intent: candidate.intent,
            issued_at: now,
        },
        reason,
    }
}

fn account_quota_retry_after(
    candidate: &SchedulerCandidate,
    state_entry: Option<&SchedulerStateEntry>,
    now: DateTime<Utc>,
) -> Option<Option<Duration>> {
    if candidate.intent == SchedulerIntent::InteractiveSearch {
        return None;
    }

    let entry = state_entry?;

    if quota_is_stale(entry, now) || quota_probe_is_due(entry, now) {
        return None;
    }

    if quota_has_capacity_for(candidate, entry) {
        return None;
    }

    Some(entry.quota_probe_after.and_then(|probe_after| {
        (probe_after > now)
            .then(|| (probe_after - now).to_std().ok())
            .flatten()
    }))
}

fn quota_has_capacity_for(candidate: &SchedulerCandidate, entry: &SchedulerStateEntry) -> bool {
    if candidate.estimated_cost.api_calls > 0.0
        && let (Some(current), Some(max)) = (entry.api_current, entry.api_max)
        && max > 0
        && (max.saturating_sub(current.min(max)) as f64) < candidate.estimated_cost.api_calls
    {
        return false;
    }

    if candidate.estimated_cost.grab_calls > 0.0
        && let (Some(current), Some(max)) = (entry.grab_current, entry.grab_max)
        && max > 0
        && (max.saturating_sub(current.min(max)) as f64) < candidate.estimated_cost.grab_calls
    {
        return false;
    }

    true
}

fn observed_quota_exhausted(entry: &SchedulerStateEntry) -> bool {
    let api_exhausted = matches!((entry.api_current, entry.api_max), (Some(current), Some(max)) if max > 0 && current >= max);
    let grab_exhausted = matches!((entry.grab_current, entry.grab_max), (Some(current), Some(max)) if max > 0 && current >= max);
    api_exhausted || grab_exhausted
}

fn quota_is_stale(entry: &SchedulerStateEntry, now: DateTime<Utc>) -> bool {
    if entry.quota_reset_at.is_some_and(|reset_at| reset_at <= now) {
        return true;
    }

    let Some(observed_at) = entry.quota_observed_at else {
        return true;
    };

    let Ok(age) = (now - observed_at).to_std() else {
        return false;
    };
    age >= QUOTA_OBSERVATION_STALE_AFTER
}

fn quota_probe_is_due(entry: &SchedulerStateEntry, now: DateTime<Utc>) -> bool {
    entry
        .quota_probe_after
        .is_some_and(|probe_after| probe_after <= now)
}

/// The account's shared API quota is "under pressure" when a
/// fresh observation shows the remaining fraction below
/// `BACKGROUND_QUOTA_PRESSURE_REMAINING_FRACTION`. A stale/absent observation
/// (nothing to trust) is treated as not-under-pressure so background work still
/// probes; the hard capacity gate handles a genuinely exhausted account.
fn account_quota_under_pressure(
    quota_entry: Option<&SchedulerStateEntry>,
    now: DateTime<Utc>,
) -> bool {
    let Some(entry) = quota_entry else {
        return false;
    };
    if quota_is_stale(entry, now) {
        return false;
    }
    api_remaining_fraction(entry)
        .is_some_and(|remaining| remaining < BACKGROUND_QUOTA_PRESSURE_REMAINING_FRACTION)
}

fn rss_target_interval_for_quota(api_remaining: Option<f64>, quota_exhausted: bool) -> Duration {
    rss_target_interval_for_quota_with_default(
        rss_target_interval(),
        api_remaining,
        quota_exhausted,
    )
}

/// The override replaces the healthy tier only. The quota tiers keep their own
/// slowdowns, floored at the healthy tier so the ordering can never invert: a
/// low-quota or exhausted account must never be polled *more* often than a
/// healthy one, which is exactly what an override longer than an hour would
/// otherwise produce.
fn rss_target_interval_for_quota_with_default(
    default_interval: Duration,
    api_remaining: Option<f64>,
    quota_exhausted: bool,
) -> Duration {
    if quota_exhausted {
        return EXHAUSTED_QUOTA_PROBE_AFTER.max(default_interval);
    }

    if api_remaining.is_some_and(|remaining| remaining <= LOW_ACCOUNT_QUOTA_REMAINING_FRACTION) {
        return LOW_QUOTA_RSS_TARGET_INTERVAL.max(default_interval);
    }

    default_interval
}

fn destination_cooldown_until(
    destination: &DestinationKey,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let remaining = RateLimitRegistry::indexers().active_destination_cooldown(destination)?;
    chrono::Duration::from_std(remaining)
        .ok()
        .map(|duration| now + duration)
}

fn should_defer(
    candidate: &SchedulerCandidate,
    quota_entry: Option<&SchedulerStateEntry>,
    now: DateTime<Utc>,
) -> bool {
    match candidate.intent {
        SchedulerIntent::InteractiveSearch => false,
        // This soft gate runs *after* the hard
        // `account_quota_retry_after` capacity gate, so it never blocks RSS
        // (BackgroundRss defers here only by cadence). A background candidate
        // defers when it is either below the absolute low-value floor, or below
        // the pressure bar while the account's observed quota is running low —
        // draining cold work first and yielding shared quota to RSS and hot
        // acquisition. `historically_useful` scopes are immune.
        SchedulerIntent::BackgroundAcquisition => {
            if candidate
                .learning_context
                .as_ref()
                .is_some_and(|context| context.historically_useful)
            {
                return false;
            }
            if candidate.expected_value.score < LOW_VALUE_BACKGROUND_THRESHOLD {
                return true;
            }
            candidate.expected_value.score < BACKGROUND_QUOTA_PRESSURE_VALUE_THRESHOLD
                && account_quota_under_pressure(quota_entry, now)
        }
        SchedulerIntent::BackgroundRss => candidate.freshness.as_ref().is_some_and(|freshness| {
            !rss_poll_is_due(
                Some(freshness.latest_safe_poll_at),
                Some(freshness.freshness_risk),
                now,
            )
        }),
        SchedulerIntent::SubtitleSearch | SchedulerIntent::SubtitleDownload => {
            candidate.expected_value.score < LOW_VALUE_SUBTITLE_THRESHOLD
        }
        SchedulerIntent::Maintenance => {
            candidate.expected_value.score < LOW_VALUE_SUBTITLE_THRESHOLD
        }
    }
}

fn admission_reason(candidate: &SchedulerCandidate, now: DateTime<Utc>) -> AdmissionReason {
    match candidate.intent {
        SchedulerIntent::InteractiveSearch => AdmissionReason::InteractiveDeadline,
        SchedulerIntent::BackgroundAcquisition => {
            if candidate.expected_value.score >= 1.0 {
                AdmissionReason::HighCapacity
            } else {
                AdmissionReason::BackgroundValue
            }
        }
        SchedulerIntent::BackgroundRss => {
            if candidate
                .freshness
                .as_ref()
                .is_some_and(|freshness| now >= freshness.latest_safe_poll_at)
            {
                AdmissionReason::RssFreshness
            } else {
                AdmissionReason::BackgroundValue
            }
        }
        SchedulerIntent::SubtitleSearch | SchedulerIntent::SubtitleDownload => {
            AdmissionReason::SubtitleAllowed
        }
        SchedulerIntent::Maintenance => AdmissionReason::MaintenanceAllowed,
    }
}

fn deferral_reason(candidate: &SchedulerCandidate) -> DeferralReason {
    match candidate.intent {
        SchedulerIntent::BackgroundRss => DeferralReason::RssCadence,
        SchedulerIntent::SubtitleSearch | SchedulerIntent::SubtitleDownload => {
            DeferralReason::SubtitleYieldedToAcquisition
        }
        SchedulerIntent::Maintenance => DeferralReason::MaintenanceLowPriority,
        _ => DeferralReason::LowValueBackground,
    }
}

fn retry_after_for_deferral(candidate: &SchedulerCandidate) -> Option<Duration> {
    if let Some(freshness) = candidate.freshness.as_ref()
        && let Ok(delay) = (freshness.latest_safe_poll_at - Utc::now()).to_std()
    {
        return Some(delay);
    }
    Some(Duration::from_mins(1))
}

fn candidate_score(candidate: &SchedulerCandidate, now: DateTime<Utc>) -> f64 {
    let intent = match candidate.intent {
        SchedulerIntent::InteractiveSearch => 100.0,
        SchedulerIntent::BackgroundAcquisition => 70.0,
        SchedulerIntent::BackgroundRss => 55.0,
        SchedulerIntent::SubtitleDownload => 35.0,
        SchedulerIntent::SubtitleSearch => 30.0,
        SchedulerIntent::Maintenance => 10.0,
    };
    let learned = candidate
        .learning_context
        .as_ref()
        .map_or_default(|context| {
            if context.historically_useful {
                10.0
            } else {
                0.0
            }
        });
    let freshness = candidate.freshness.as_ref().map_or_default(|freshness| {
        if now >= freshness.latest_safe_poll_at {
            30.0
        } else {
            freshness.freshness_risk.clamp(0.0, 1.0) * 15.0
        }
    });

    intent + candidate.expected_value.score + learned + freshness
}

fn decision_label(decision: &SchedulerAdmission) -> &'static str {
    match decision {
        SchedulerAdmission::Admit { reason, .. } => admission_reason_label(*reason),
        SchedulerAdmission::Defer { reason, .. } => deferral_reason_label(*reason),
        SchedulerAdmission::Skip { reason, .. } => skip_reason_label(*reason),
    }
}

fn admission_reason_label(reason: AdmissionReason) -> &'static str {
    match reason {
        AdmissionReason::InteractiveDeadline => "admit:interactive_deadline",
        AdmissionReason::HighCapacity => "admit:high_capacity",
        AdmissionReason::BackgroundValue => "admit:background_value",
        AdmissionReason::RssFreshness => "admit:rss_freshness",
        AdmissionReason::SubtitleAllowed => "admit:subtitle_allowed",
        AdmissionReason::MaintenanceAllowed => "admit:maintenance_allowed",
    }
}

fn deferral_reason_label(reason: DeferralReason) -> &'static str {
    match reason {
        DeferralReason::LowValueBackground => "defer:low_value_background",
        DeferralReason::DestinationRecentlyUsed => "defer:destination_recently_used",
        DeferralReason::RssCadence => "defer:rss_cadence",
        DeferralReason::SubtitleYieldedToAcquisition => "defer:subtitle_yielded_to_acquisition",
        DeferralReason::MaintenanceLowPriority => "defer:maintenance_low_priority",
        DeferralReason::AccountQuotaProbePending => "defer:account_quota_probe_pending",
    }
}

fn skip_reason_label(reason: SkipReason) -> &'static str {
    match reason {
        SkipReason::Cancelled => "skip:cancelled",
        SkipReason::DeadlineExpired => "skip:deadline_expired",
        SkipReason::LearningSuppressed => "skip:learning_suppressed",
        SkipReason::AccountQuotaExhausted => "skip:account_quota_exhausted",
        SkipReason::DestinationCooldown => "skip:destination_cooldown",
        SkipReason::HostUnavailable => "skip:host_unavailable",
    }
}

fn api_remaining_fraction(entry: &SchedulerStateEntry) -> Option<f64> {
    let max = entry.api_max?;
    if max == 0 {
        return None;
    }
    let current = entry.api_current.unwrap_or_default().min(max);
    Some((max - current) as f64 / max as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;
    // The cadence knob itself now lives in `scryer-application`; these
    // assertions stay here because they pin the contract this scheduler's
    // deferral arithmetic is written against.
    use scryer_application::{
        DEFAULT_RSS_TARGET_INTERVAL, MINIMUM_RSS_TARGET_INTERVAL, RSS_TARGET_INTERVAL_ENV,
        parse_rss_target_interval,
    };
    use scryer_application::{
        EstimatedCost, ExpectedValueHint, RssFreshnessContext, SchedulerCandidateId,
        SchedulerOperation, SchedulerPluginKind,
    };
    use tokio_util::sync::CancellationToken;

    #[test]
    fn the_rss_target_interval_override_parses_and_clamps() {
        assert_eq!(parse_rss_target_interval(None), DEFAULT_RSS_TARGET_INTERVAL);
        assert_eq!(
            parse_rss_target_interval(Some("   ")),
            DEFAULT_RSS_TARGET_INTERVAL
        );
        assert_eq!(
            parse_rss_target_interval(Some("not-a-number")),
            DEFAULT_RSS_TARGET_INTERVAL
        );
        assert_eq!(
            parse_rss_target_interval(Some("-30")),
            DEFAULT_RSS_TARGET_INTERVAL
        );
        // A zero would remove the cadence gate entirely and hot-loop the
        // scheduler; it falls back rather than clamping, because it reads as
        // "unset" far more often than as "poll as fast as possible".
        assert_eq!(
            parse_rss_target_interval(Some("0")),
            DEFAULT_RSS_TARGET_INTERVAL
        );
        assert_eq!(
            parse_rss_target_interval(Some(" 30 ")),
            Duration::from_secs(30)
        );
        assert_eq!(
            parse_rss_target_interval(Some("1")),
            MINIMUM_RSS_TARGET_INTERVAL,
            "a sub-floor value is clamped up, never honoured"
        );
        assert_eq!(
            parse_rss_target_interval(Some("7200")),
            Duration::from_hours(2)
        );
    }

    /// The override replaces the healthy tier. The quota tiers keep their own
    /// slowdowns, floored at the healthy tier so a low-quota or exhausted
    /// account is never polled more often than a healthy one.
    #[test]
    fn the_quota_tiers_never_poll_faster_than_the_healthy_tier() {
        let short = Duration::from_secs(30);
        assert_eq!(
            rss_target_interval_for_quota_with_default(short, Some(0.9), false),
            short
        );
        assert_eq!(
            rss_target_interval_for_quota_with_default(short, Some(0.1), false),
            LOW_QUOTA_RSS_TARGET_INTERVAL
        );
        assert_eq!(
            rss_target_interval_for_quota_with_default(short, None, true),
            EXHAUSTED_QUOTA_PROBE_AFTER
        );

        let very_long = Duration::from_hours(12);
        assert_eq!(
            rss_target_interval_for_quota_with_default(very_long, Some(0.9), false),
            very_long
        );
        assert_eq!(
            rss_target_interval_for_quota_with_default(very_long, Some(0.1), false),
            very_long,
            "a low-quota account must not poll faster than a healthy one"
        );
        assert_eq!(
            rss_target_interval_for_quota_with_default(very_long, None, true),
            very_long,
            "an exhausted account must not poll faster than a healthy one"
        );
    }

    /// With no override set, the scheduler's live tier lookup is the shipped
    /// default — the tiers are unchanged for every install that does not set
    /// the env var.
    #[test]
    fn the_default_tier_is_the_shipped_interval_without_an_override() {
        assert_eq!(
            std::env::var(RSS_TARGET_INTERVAL_ENV).ok().as_deref(),
            None,
            "this test asserts the unset default; the suite must not set the override"
        );
        assert_eq!(rss_target_interval(), DEFAULT_RSS_TARGET_INTERVAL);
        assert_eq!(
            rss_target_interval_for_quota(Some(0.9), false),
            DEFAULT_RSS_TARGET_INTERVAL
        );
    }

    fn candidate(intent: SchedulerIntent, score: f64) -> SchedulerCandidate {
        SchedulerCandidate {
            candidate_id: SchedulerCandidateId::new(),
            plugin_config_id: Some("plugin-a".to_string()),
            plugin_kind: SchedulerPluginKind::Indexer,
            operation: if intent == SchedulerIntent::BackgroundRss {
                SchedulerOperation::Rss
            } else {
                SchedulerOperation::Search
            },
            intent,
            host_key: "example.test".into(),
            destination_key: "example.test".into(),
            account_quota_key: Some("indexer-a".into()),
            rss_request_key: None,
            estimated_cost: EstimatedCost::ONE_API_CALL,
            expected_value: ExpectedValueHint { score },
            learning_context: None,
            deadline_at: None,
            freshness: None,
            cancel_token: CancellationToken::new(),
        }
    }

    #[tokio::test]
    async fn interactive_search_bypasses_destination_cooldown_skip() {
        // Unique destination key: the rate-limit registry is process-global and
        // shared across tests.
        let dest = DestinationKey::from("interactive-cooldown-bypass.test");
        RateLimitRegistry::indexers()
            .record_destination_cooldown(&dest, Duration::from_mins(5), RetryAfterSource::Seconds)
            .await;

        let mut interactive = candidate(SchedulerIntent::InteractiveSearch, 10.0);
        interactive.host_key = HostKey::from("interactive-cooldown-bypass.test");
        interactive.destination_key = dest.clone();
        let decision = decide_candidate(interactive, Utc::now(), None, None);
        assert_matches!(
            decision,
            SchedulerAdmission::Admit { .. },
            "interactive search must attempt the wire during a destination cooldown: {decision:?}"
        );

        let mut background = candidate(SchedulerIntent::BackgroundAcquisition, 10.0);
        background.host_key = HostKey::from("interactive-cooldown-bypass.test");
        background.destination_key = dest;
        let decision = decide_candidate(background, Utc::now(), None, None);
        assert_matches!(
            decision,
            SchedulerAdmission::Skip {
                reason: SkipReason::DestinationCooldown,
                ..
            },
            "background work still honors the destination cooldown: {decision:?}"
        );
    }

    fn quota_feedback(
        candidate: &SchedulerCandidate,
        observed_api_current: Option<u64>,
        observed_api_max: Option<u64>,
        observed_at: DateTime<Utc>,
    ) -> SchedulerFeedback {
        SchedulerFeedback {
            lease: None,
            host_key: candidate.host_key.clone(),
            destination_key: candidate.destination_key.clone(),
            account_quota_key: candidate.account_quota_key.clone(),
            outcome: SchedulerFeedbackOutcome::Success,
            observed_api_current,
            observed_api_max,
            observed_grab_current: None,
            observed_grab_max: None,
            retry_after: None,
            cooldown_action: RateLimitCooldownAction::None,
            rss_last_seen_release_identity: None,
            rss_last_seen_release_published_at: None,
            rss_feed_result_count: None,
            rss_seen_release_identities: Vec::new(),
            rss_oldest_release_published_at: None,
            rss_stopped_at_page_ceiling: false,
            observed_at,
        }
    }

    fn lease_for(candidate: &SchedulerCandidate, issued_at: DateTime<Utc>) -> SchedulerLease {
        SchedulerLease {
            lease_id: format!("lease-{}", candidate.candidate_id),
            candidate_id: candidate.candidate_id.clone(),
            host_key: candidate.host_key.clone(),
            destination_key: candidate.destination_key.clone(),
            account_quota_key: candidate.account_quota_key.clone(),
            rss_request_key: candidate.rss_request_key.clone(),
            operation: candidate.operation,
            intent: candidate.intent,
            issued_at,
        }
    }

    fn decision_candidate_id(decision: &SchedulerAdmission) -> &SchedulerCandidateId {
        match decision {
            SchedulerAdmission::Admit { candidate_id, .. }
            | SchedulerAdmission::Defer { candidate_id, .. }
            | SchedulerAdmission::Skip { candidate_id, .. } => candidate_id,
        }
    }

    #[tokio::test]
    async fn batch_decisions_are_ranked_highest_priority_first() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let low = candidate(SchedulerIntent::InteractiveSearch, 1.0);
        let high = candidate(SchedulerIntent::InteractiveSearch, 50.0);
        let low_id = low.candidate_id.clone();
        let high_id = high.candidate_id.clone();

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "ranked".to_string(),
                now: Utc::now(),
                candidates: vec![low, high],
            })
            .await
            .expect("admission should succeed");

        assert_eq!(
            decision
                .decisions
                .iter()
                .map(decision_candidate_id)
                .collect::<Vec<_>>(),
            vec![&high_id, &low_id]
        );
    }

    #[tokio::test]
    async fn equally_ranked_batch_decisions_preserve_input_order() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let candidates = Vec::from_fn(3, |_| candidate(SchedulerIntent::InteractiveSearch, 10.0));
        let expected_ids = candidates
            .iter()
            .map(|candidate| candidate.candidate_id.clone())
            .collect::<Vec<_>>();

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "stable".to_string(),
                now: Utc::now(),
                candidates,
            })
            .await
            .expect("admission should succeed");

        assert_eq!(
            decision
                .decisions
                .iter()
                .map(decision_candidate_id)
                .cloned()
                .collect::<Vec<_>>(),
            expected_ids
        );
    }

    #[test]
    fn scheduler_prune_due_only_after_interval() {
        let last_prune = Instant::now();
        assert!(!scheduler_prune_due(
            last_prune,
            last_prune + SCHEDULER_PRUNE_INTERVAL - Duration::from_secs(1),
            SCHEDULER_PRUNE_INTERVAL,
        ));
        assert!(scheduler_prune_due(
            last_prune,
            last_prune + SCHEDULER_PRUNE_INTERVAL,
            SCHEDULER_PRUNE_INTERVAL,
        ));
    }

    #[tokio::test]
    async fn rss_sharded_quota_defers_search_for_same_account() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let now = Utc::now();
        let mut rss = candidate(SchedulerIntent::BackgroundRss, 1.0);
        rss.rss_request_key = Some("rss:5070".to_string());

        let mut feedback = quota_feedback(&rss, Some(100), Some(100), now);
        feedback.lease = Some(lease_for(&rss, now));
        scheduler
            .record_feedback(feedback)
            .await
            .expect("quota feedback should record");

        let mut search = candidate(SchedulerIntent::BackgroundAcquisition, 1.0);
        search.rss_request_key = None;
        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![search],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Defer {
                reason: DeferralReason::AccountQuotaProbePending,
                ..
            }],
            "unexpected decision: {:?}",
            decision.decisions
        );
    }

    #[tokio::test]
    async fn newer_quota_observation_wins_across_rss_shards() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let older = Utc::now() - chrono::Duration::hours(1);
        let newer = Utc::now();
        let mut rss_a = candidate(SchedulerIntent::BackgroundRss, 1.0);
        rss_a.rss_request_key = Some("rss:5070".to_string());
        let mut rss_b = candidate(SchedulerIntent::BackgroundRss, 1.0);
        rss_b.rss_request_key = Some("rss:5071".to_string());

        let mut exhausted = quota_feedback(&rss_a, Some(100), Some(100), older);
        exhausted.lease = Some(lease_for(&rss_a, older));
        scheduler
            .record_feedback(exhausted)
            .await
            .expect("older feedback should record");

        let mut healthy = quota_feedback(&rss_b, Some(1), Some(100), newer);
        healthy.lease = Some(lease_for(&rss_b, newer));
        scheduler
            .record_feedback(healthy)
            .await
            .expect("newer feedback should record");

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now: newer,
                candidates: vec![candidate(SchedulerIntent::BackgroundAcquisition, 1.0)],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit { .. }],
            "unexpected decision: {:?}",
            decision.decisions
        );
    }

    #[tokio::test]
    async fn stale_rss_sharded_quota_does_not_block_search_for_same_account() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let observed_at = Utc::now() - chrono::Duration::hours(25);
        let now = Utc::now();
        let mut rss = candidate(SchedulerIntent::BackgroundRss, 1.0);
        rss.rss_request_key = Some("rss:5070".to_string());

        let mut feedback = quota_feedback(&rss, Some(100), Some(100), observed_at);
        feedback.lease = Some(lease_for(&rss, observed_at));
        scheduler
            .record_feedback(feedback)
            .await
            .expect("stale feedback should record");

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![candidate(SchedulerIntent::BackgroundAcquisition, 1.0)],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit { .. }],
            "unexpected decision: {:?}",
            decision.decisions
        );
    }

    #[tokio::test]
    async fn rss_quota_feedback_widens_other_rss_category_for_same_account() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let now = Utc::now();
        let mut rss_a = candidate(SchedulerIntent::BackgroundRss, 1.0);
        rss_a.rss_request_key = Some("rss:5070".to_string());
        let mut rss_b = candidate(SchedulerIntent::BackgroundRss, 1.0);
        rss_b.rss_request_key = Some("rss:5071".to_string());
        rss_b.freshness = Some(RssFreshnessContext {
            last_successful_poll_at: None,
            last_attempt_at: None,
            target_interval: DEFAULT_RSS_TARGET_INTERVAL,
            latest_safe_poll_at: now + chrono::Duration::hours(1),
            estimated_feed_depth: None,
            freshness_risk: 0.1,
            destination_recent_activity_at: None,
            account_quota_budget: None,
        });

        let mut feedback = quota_feedback(&rss_a, Some(100), Some(100), now);
        feedback.lease = Some(lease_for(&rss_a, now));
        scheduler
            .record_feedback(feedback)
            .await
            .expect("quota feedback should record");

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![rss_b],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Defer {
                reason: DeferralReason::AccountQuotaProbePending,
                ..
            }],
            "unexpected decision: {:?}",
            decision.decisions
        );

        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");
        let widened = snapshot
            .entries
            .iter()
            .find(|entry| entry.rss_request_key.as_deref() == Some("rss:5071"))
            .and_then(|entry| entry.rss_target_interval)
            .expect("deferred RSS shard should have cadence");
        assert!(widened > DEFAULT_RSS_TARGET_INTERVAL);
    }

    #[tokio::test]
    async fn interactive_low_value_candidate_is_admitted() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now: Utc::now(),
                candidates: vec![candidate(SchedulerIntent::InteractiveSearch, 0.0)],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit {
                reason: AdmissionReason::InteractiveDeadline,
                ..
            }]
        );
    }

    #[tokio::test]
    async fn low_value_background_candidate_is_deferred() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now: Utc::now(),
                candidates: vec![candidate(SchedulerIntent::BackgroundAcquisition, 0.0)],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Defer {
                reason: DeferralReason::LowValueBackground,
                ..
            }]
        );
    }

    #[tokio::test]
    async fn deferred_decisions_are_visible_in_snapshot() {
        let scheduler = InMemoryUpstreamScheduler::new();
        scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now: Utc::now(),
                candidates: vec![candidate(SchedulerIntent::BackgroundAcquisition, 0.0)],
            })
            .await
            .expect("admission should succeed");

        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");

        assert_eq!(snapshot.entries.len(), 1);
        assert_eq!(snapshot.entries[0].deferred_count, 1);
        assert_eq!(
            snapshot.entries[0].last_decision.as_deref(),
            Some("defer:low_value_background")
        );
    }

    #[tokio::test]
    async fn rss_defer_persists_cadence_without_attempt() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let now = Utc::now();
        let mut candidate = candidate(SchedulerIntent::BackgroundRss, 0.0);
        let unique_host = HostKey::from(format!("rss-defer-{}.example.test", Uuid::new_v4()));
        candidate.host_key = unique_host.clone();
        candidate.destination_key = DestinationKey::from(unique_host.to_string());
        candidate.account_quota_key = Some(format!("rss-defer-{}", Uuid::new_v4()).into());
        candidate.freshness = Some(RssFreshnessContext {
            last_successful_poll_at: Some(now - chrono::Duration::minutes(20)),
            last_attempt_at: Some(now - chrono::Duration::minutes(10)),
            target_interval: Duration::from_mins(15),
            latest_safe_poll_at: now + chrono::Duration::minutes(30),
            estimated_feed_depth: Some(100),
            freshness_risk: 0.2,
            destination_recent_activity_at: Some(now - chrono::Duration::minutes(5)),
            account_quota_budget: Some(0.5),
        });

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "rss-batch".to_string(),
                now,
                candidates: vec![candidate],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Defer {
                reason: DeferralReason::RssCadence,
                ..
            }]
        );

        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");
        let entry = snapshot
            .entries
            .first()
            .expect("deferred RSS candidate should be visible");

        assert_eq!(entry.deferred_count, 1);
        assert_eq!(entry.rss_last_attempt_at, None);
        assert_eq!(entry.rss_target_interval, Some(Duration::from_mins(15)));
        assert_eq!(
            entry.rss_latest_safe_poll_at,
            Some(now + chrono::Duration::minutes(30))
        );
        assert_eq!(entry.rss_estimated_feed_depth, Some(100));
        assert_eq!(entry.rss_freshness_risk, Some(0.2));
        assert_eq!(
            entry.rss_destination_recent_activity_at,
            Some(now - chrono::Duration::minutes(5))
        );
    }

    #[tokio::test]
    async fn failed_feedback_records_attempt_but_not_success() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let mut candidate = candidate(SchedulerIntent::BackgroundRss, 1.0);
        // Unique keys keep the fallback destination cooldown this records in the
        // process-global RateLimitRegistry from leaking into sibling tests that
        // admit the shared "example.test" destination.
        let host = HostKey::from(format!("failed-feedback-{}.example.test", Uuid::new_v4()));
        candidate.host_key = host.clone();
        candidate.destination_key = DestinationKey::from(host.to_string());
        candidate.account_quota_key = Some(AccountQuotaKey::from(format!(
            "failed-feedback-{}",
            Uuid::new_v4()
        )));
        let observed_at = Utc::now();
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: None,
                host_key: candidate.host_key.clone(),
                destination_key: candidate.destination_key.clone(),
                account_quota_key: candidate.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::RateLimited,
                observed_api_current: None,
                observed_api_max: None,
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: Some(Duration::from_secs(30)),
                cooldown_action: RateLimitCooldownAction::RecordFallback,
                rss_last_seen_release_identity: None,
                rss_last_seen_release_published_at: None,
                rss_feed_result_count: None,
                rss_seen_release_identities: Vec::new(),
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at,
            })
            .await
            .expect("feedback should persist");

        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");

        assert_eq!(snapshot.entries[0].last_attempt_at, Some(observed_at));
        assert_eq!(snapshot.entries[0].last_successful_at, None);
        assert!(snapshot.entries[0].cooldown_until.is_some());
    }

    #[tokio::test]
    async fn active_destination_cooldown_skips_candidate() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let mut candidate = candidate(SchedulerIntent::BackgroundAcquisition, 1.0);
        // Unique keys keep this test's fallback cooldown isolated in the
        // process-global RateLimitRegistry.
        let host = HostKey::from(format!("active-cooldown-{}.example.test", Uuid::new_v4()));
        candidate.host_key = host.clone();
        candidate.destination_key = DestinationKey::from(host.to_string());
        candidate.account_quota_key = Some(AccountQuotaKey::from(format!(
            "active-cooldown-{}",
            Uuid::new_v4()
        )));
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: None,
                host_key: candidate.host_key.clone(),
                destination_key: candidate.destination_key.clone(),
                account_quota_key: candidate.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::RateLimited,
                observed_api_current: None,
                observed_api_max: None,
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: Some(Duration::from_mins(1)),
                cooldown_action: RateLimitCooldownAction::RecordFallback,
                rss_last_seen_release_identity: None,
                rss_last_seen_release_published_at: None,
                rss_feed_result_count: None,
                rss_seen_release_identities: Vec::new(),
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: Utc::now(),
            })
            .await
            .expect("feedback should persist");

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now: Utc::now(),
                candidates: vec![candidate],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Skip {
                reason: SkipReason::DestinationCooldown,
                retry_after: Some(_),
                ..
            }]
        );
    }

    #[tokio::test]
    async fn already_recorded_rate_limit_feedback_does_not_record_destination_cooldown() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let mut candidate = candidate(SchedulerIntent::BackgroundAcquisition, 1.0);
        let host = HostKey::from(format!("already-recorded-{}.example.test", Uuid::new_v4()));
        candidate.host_key = host.clone();
        candidate.destination_key = DestinationKey::from(host.to_string());
        candidate.account_quota_key = Some(AccountQuotaKey::from(format!(
            "already-recorded-{}",
            Uuid::new_v4()
        )));

        scheduler
            .record_feedback(SchedulerFeedback {
                lease: None,
                host_key: candidate.host_key.clone(),
                destination_key: candidate.destination_key.clone(),
                account_quota_key: candidate.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::RateLimited,
                observed_api_current: None,
                observed_api_max: None,
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: Some(Duration::from_mins(1)),
                cooldown_action: RateLimitCooldownAction::AlreadyRecorded,
                rss_last_seen_release_identity: None,
                rss_last_seen_release_published_at: None,
                rss_feed_result_count: None,
                rss_seen_release_identities: Vec::new(),
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: Utc::now(),
            })
            .await
            .expect("feedback should persist");

        assert!(
            RateLimitRegistry::indexers()
                .active_destination_cooldown(&candidate.destination_key)
                .is_none(),
            "scheduler feedback must not duplicate cooldowns already recorded by outbound HTTP"
        );
    }

    #[tokio::test]
    async fn fallback_rate_limit_feedback_records_destination_cooldown_without_retry_after() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let mut candidate = candidate(SchedulerIntent::BackgroundAcquisition, 1.0);
        let host = HostKey::from(format!("fallback-cooldown-{}.example.test", Uuid::new_v4()));
        candidate.host_key = host.clone();
        candidate.destination_key = DestinationKey::from(host.to_string());
        candidate.account_quota_key = Some(AccountQuotaKey::from(format!(
            "fallback-cooldown-{}",
            Uuid::new_v4()
        )));

        scheduler
            .record_feedback(SchedulerFeedback {
                lease: None,
                host_key: candidate.host_key.clone(),
                destination_key: candidate.destination_key.clone(),
                account_quota_key: candidate.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::RateLimited,
                observed_api_current: None,
                observed_api_max: None,
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::RecordFallback,
                rss_last_seen_release_identity: None,
                rss_last_seen_release_published_at: None,
                rss_feed_result_count: None,
                rss_seen_release_identities: Vec::new(),
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: Utc::now(),
            })
            .await
            .expect("feedback should persist");

        assert!(
            RateLimitRegistry::indexers()
                .active_destination_cooldown(&candidate.destination_key)
                .is_some(),
            "provider-only rate-limit feedback still needs a registry fallback cooldown"
        );
    }

    #[tokio::test]
    async fn host_rps_capacity_does_not_preempt_future_interactive_deadline() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let host = HostKey::from(format!("host-rps-{}.example.test", Uuid::new_v4()));
        let destination = DestinationKey::from(host.to_string());
        let registry = RateLimitRegistry::indexers();
        // A near-zero refill rate keeps the drained bucket empty for the rest
        // of the test, however slowly it runs.
        registry.register_host_profile(
            host.clone(),
            scryer_outbound_http::HostRpsProfile::limited(
                0.001,
                scryer_outbound_http::DEFAULT_HOST_RPS_BURST,
            ),
            scryer_outbound_http::HostRpsProfileSource::ExplicitRegistration,
        );

        for _ in 0..scryer_outbound_http::DEFAULT_HOST_RPS_BURST {
            assert_eq!(registry.acquire_host_rps(&host).await, None);
        }

        let now = Utc::now();
        let mut candidate = candidate(SchedulerIntent::InteractiveSearch, 1.0);
        candidate.host_key = host;
        candidate.destination_key = destination;
        candidate.account_quota_key = Some(AccountQuotaKey::from(format!(
            "host-rps-{}",
            Uuid::new_v4()
        )));
        candidate.deadline_at = Some(now + chrono::Duration::milliseconds(10));

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![candidate],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit { .. }]
        );
    }

    #[tokio::test]
    async fn fresh_account_quota_exhaustion_defers_background_candidate() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let candidate = candidate(SchedulerIntent::BackgroundAcquisition, 1.0);
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: None,
                host_key: candidate.host_key.clone(),
                destination_key: candidate.destination_key.clone(),
                account_quota_key: candidate.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: Some(10),
                observed_api_max: Some(10),
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: None,
                rss_last_seen_release_published_at: None,
                rss_feed_result_count: None,
                rss_seen_release_identities: Vec::new(),
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: Utc::now(),
            })
            .await
            .expect("feedback should persist");

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now: Utc::now(),
                candidates: vec![candidate],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Defer {
                reason: DeferralReason::AccountQuotaProbePending,
                retry_after: Some(_),
                ..
            }]
        );
    }

    #[tokio::test]
    async fn fresh_account_quota_exhaustion_does_not_block_interactive_probe() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let mut candidate = candidate(SchedulerIntent::InteractiveSearch, 1.0);
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: None,
                host_key: candidate.host_key.clone(),
                destination_key: candidate.destination_key.clone(),
                account_quota_key: candidate.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: Some(10),
                observed_api_max: Some(10),
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: None,
                rss_last_seen_release_published_at: None,
                rss_feed_result_count: None,
                rss_seen_release_identities: Vec::new(),
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: Utc::now(),
            })
            .await
            .expect("feedback should persist");

        candidate.intent = SchedulerIntent::InteractiveSearch;
        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now: Utc::now(),
                candidates: vec![candidate],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit {
                reason: AdmissionReason::InteractiveDeadline,
                ..
            }]
        );
    }

    #[tokio::test]
    async fn stale_account_quota_exhaustion_allows_background_probe() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let candidate = candidate(SchedulerIntent::BackgroundAcquisition, 1.0);
        let now = Utc::now();
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: None,
                host_key: candidate.host_key.clone(),
                destination_key: candidate.destination_key.clone(),
                account_quota_key: candidate.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: Some(10),
                observed_api_max: Some(10),
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: None,
                rss_last_seen_release_published_at: None,
                rss_feed_result_count: None,
                rss_seen_release_identities: Vec::new(),
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: now - chrono::Duration::hours(25),
            })
            .await
            .expect("feedback should persist");

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![candidate],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit {
                reason: AdmissionReason::HighCapacity,
                ..
            }]
        );
    }

    #[tokio::test]
    async fn newer_quota_observation_replaces_exhausted_quota() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let candidate = candidate(SchedulerIntent::BackgroundAcquisition, 1.0);
        let now = Utc::now();

        scheduler
            .record_feedback(quota_feedback(
                &candidate,
                Some(10),
                Some(10),
                now - chrono::Duration::minutes(1),
            ))
            .await
            .expect("exhausted feedback should persist");
        scheduler
            .record_feedback(quota_feedback(&candidate, Some(1), Some(10), now))
            .await
            .expect("fresh feedback should persist");

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![candidate],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit {
                reason: AdmissionReason::HighCapacity,
                ..
            }]
        );
    }

    #[tokio::test]
    async fn older_exhausted_quota_observation_does_not_overwrite_newer_capacity() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let candidate = candidate(SchedulerIntent::BackgroundAcquisition, 1.0);
        let now = Utc::now();

        scheduler
            .record_feedback(quota_feedback(&candidate, Some(1), Some(10), now))
            .await
            .expect("fresh feedback should persist");
        scheduler
            .record_feedback(quota_feedback(
                &candidate,
                Some(10),
                Some(10),
                now - chrono::Duration::minutes(1),
            ))
            .await
            .expect("older feedback should not replace newer state");

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![candidate],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit {
                reason: AdmissionReason::HighCapacity,
                ..
            }]
        );
    }

    #[tokio::test]
    async fn background_batch_defers_low_value_candidate() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let mut low_value = candidate(SchedulerIntent::BackgroundAcquisition, 0.0);
        low_value.host_key = "low-value.example".into();
        low_value.destination_key = "low-value.example".into();
        low_value.account_quota_key = Some("low-value".into());

        scheduler
            .record_feedback(SchedulerFeedback {
                lease: None,
                host_key: low_value.host_key.clone(),
                destination_key: low_value.destination_key.clone(),
                account_quota_key: low_value.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: Some(90),
                observed_api_max: Some(100),
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: None,
                rss_last_seen_release_published_at: None,
                rss_feed_result_count: None,
                rss_seen_release_identities: Vec::new(),
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: Utc::now(),
            })
            .await
            .expect("feedback should persist");

        let mut high_a = candidate(SchedulerIntent::BackgroundAcquisition, 2.0);
        high_a.account_quota_key = Some("high-a".into());
        let mut high_b = candidate(SchedulerIntent::BackgroundAcquisition, 2.0);
        high_b.host_key = "high-b.example".into();
        high_b.destination_key = "high-b.example".into();
        high_b.account_quota_key = Some("high-b".into());
        let mut high_c = candidate(SchedulerIntent::BackgroundAcquisition, 2.0);
        high_c.host_key = "high-c.example".into();
        high_c.destination_key = "high-c.example".into();
        high_c.account_quota_key = Some("high-c".into());

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now: Utc::now(),
                candidates: vec![low_value, high_a, high_b, high_c],
            })
            .await
            .expect("admission should succeed");

        assert_eq!(
            decision
                .decisions
                .iter()
                .filter(|decision| matches!(decision, SchedulerAdmission::Admit { .. }))
                .count(),
            3
        );
        assert!(decision.decisions.iter().any(|decision| matches!(
            decision,
            SchedulerAdmission::Defer {
                reason: DeferralReason::LowValueBackground,
                ..
            }
        )));
    }

    #[tokio::test]
    async fn rss_escalates_at_latest_safe_poll() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let now = Utc::now();
        let mut rss = candidate(SchedulerIntent::BackgroundRss, 0.0);
        rss.freshness = Some(RssFreshnessContext {
            last_successful_poll_at: None,
            last_attempt_at: None,
            target_interval: Duration::from_mins(15),
            latest_safe_poll_at: now,
            estimated_feed_depth: None,
            freshness_risk: 1.0,
            destination_recent_activity_at: None,
            account_quota_budget: None,
        });

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![rss],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit {
                reason: AdmissionReason::RssFreshness,
                ..
            }]
        );
    }

    #[tokio::test]
    async fn rss_feedback_records_cadence_and_feed_gap() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let now = Utc::now();
        let rss = candidate(SchedulerIntent::BackgroundRss, 1.0);
        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![rss.clone()],
            })
            .await
            .expect("admission should succeed");
        let lease = match decision.decisions.into_iter().next() {
            Some(SchedulerAdmission::Admit { lease, .. }) => lease,
            other => panic!("expected RSS admit, got {other:?}"),
        };

        scheduler
            .record_feedback(SchedulerFeedback {
                lease: Some(lease.clone()),
                host_key: rss.host_key.clone(),
                destination_key: rss.destination_key.clone(),
                account_quota_key: rss.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: None,
                observed_api_max: None,
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: Some("old-guid".to_string()),
                rss_last_seen_release_published_at: Some(now),
                rss_feed_result_count: Some(10),
                rss_seen_release_identities: vec!["old-guid".to_string(), "older-guid".to_string()],
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: now,
            })
            .await
            .expect("feedback should record");

        let later = now + chrono::Duration::minutes(20);
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: Some(lease),
                host_key: rss.host_key.clone(),
                destination_key: rss.destination_key.clone(),
                account_quota_key: rss.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: None,
                observed_api_max: None,
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: Some("new-guid".to_string()),
                rss_last_seen_release_published_at: Some(later),
                rss_feed_result_count: Some(5),
                rss_seen_release_identities: vec!["new-guid".to_string(), "newer-guid".to_string()],
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: later,
            })
            .await
            .expect("feedback should record");

        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");
        let entry = snapshot.entries.first().expect("snapshot entry");
        assert_eq!(
            entry.rss_last_seen_release_identity.as_deref(),
            Some("new-guid")
        );
        assert_eq!(entry.rss_estimated_feed_depth, Some(5));
        assert_eq!(entry.rss_last_feed_gap_start_at, Some(now));
        assert_eq!(entry.rss_last_feed_gap_end_at, Some(later));
    }

    struct RssPoll<'a> {
        newest: Option<(&'a str, DateTime<Utc>)>,
        oldest: Option<DateTime<Utc>>,
        seen: &'a [&'a str],
        observed_at: DateTime<Utc>,
    }

    /// Admits one RSS candidate and records each poll as successful feedback
    /// under its lease, returning the resulting snapshot entry.
    async fn record_rss_polls(polls: &[RssPoll<'_>]) -> SchedulerSnapshotEntry {
        let scheduler = InMemoryUpstreamScheduler::new();
        let rss = candidate(SchedulerIntent::BackgroundRss, 1.0);
        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now: polls[0].observed_at,
                candidates: vec![rss.clone()],
            })
            .await
            .expect("admission should succeed");
        let lease = match decision.decisions.into_iter().next() {
            Some(SchedulerAdmission::Admit { lease, .. }) => lease,
            other => panic!("expected RSS admit, got {other:?}"),
        };
        for poll in polls {
            scheduler
                .record_feedback(SchedulerFeedback {
                    lease: Some(lease.clone()),
                    host_key: rss.host_key.clone(),
                    destination_key: rss.destination_key.clone(),
                    account_quota_key: rss.account_quota_key.clone(),
                    outcome: SchedulerFeedbackOutcome::Success,
                    observed_api_current: None,
                    observed_api_max: None,
                    observed_grab_current: None,
                    observed_grab_max: None,
                    retry_after: None,
                    cooldown_action: RateLimitCooldownAction::None,
                    rss_last_seen_release_identity: poll
                        .newest
                        .map(|(identity, _)| identity.to_string()),
                    rss_last_seen_release_published_at: poll.newest.map(|(_, at)| at),
                    rss_feed_result_count: Some(poll.seen.len() as u32),
                    rss_seen_release_identities: poll
                        .seen
                        .iter()
                        .map(|identity| identity.to_string())
                        .collect(),
                    rss_oldest_release_published_at: poll.oldest,
                    rss_stopped_at_page_ceiling: false,
                    observed_at: poll.observed_at,
                })
                .await
                .expect("feedback should record");
        }
        scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed")
            .entries
            .into_iter()
            .next()
            .expect("snapshot entry")
    }

    #[tokio::test]
    async fn rss_poll_that_pages_back_past_the_marker_records_no_gap() {
        let marker_at = Utc::now() - chrono::Duration::hours(2);
        let later = marker_at + chrono::Duration::hours(1);
        let entry = record_rss_polls(&[
            RssPoll {
                newest: Some(("marker-guid", marker_at)),
                oldest: Some(marker_at - chrono::Duration::minutes(30)),
                seen: &["marker-guid", "before-marker-guid"],
                observed_at: marker_at,
            },
            // Several pages: the marker release itself was not returned (it
            // may have been removed), but the oldest release predates it.
            RssPoll {
                newest: Some(("paged-newest-guid", later)),
                oldest: Some(marker_at - chrono::Duration::minutes(5)),
                seen: &[
                    "paged-newest-guid",
                    "paged-middle-guid",
                    "paged-oldest-guid",
                ],
                observed_at: later,
            },
        ])
        .await;

        assert_eq!(
            entry.rss_last_seen_release_identity.as_deref(),
            Some("paged-newest-guid")
        );
        assert_eq!(entry.rss_last_seen_release_published_at, Some(later));
        assert_eq!(entry.rss_estimated_feed_depth, Some(3));
        assert_eq!(entry.rss_last_feed_gap_start_at, None);
        assert_eq!(entry.rss_last_feed_gap_end_at, None);
    }

    #[tokio::test]
    async fn rss_poll_that_stops_short_of_the_marker_records_the_uncovered_window() {
        let marker_at = Utc::now() - chrono::Duration::hours(2);
        let later = marker_at + chrono::Duration::hours(1);
        let oldest_returned = marker_at + chrono::Duration::minutes(10);
        let entry = record_rss_polls(&[
            RssPoll {
                newest: Some(("marker-guid", marker_at)),
                oldest: Some(marker_at),
                seen: &["marker-guid"],
                observed_at: marker_at,
            },
            RssPoll {
                newest: Some(("short-newest-guid", later)),
                oldest: Some(oldest_returned),
                seen: &["short-newest-guid", "short-oldest-guid"],
                observed_at: later,
            },
        ])
        .await;

        assert_eq!(entry.rss_last_feed_gap_start_at, Some(marker_at));
        assert_eq!(entry.rss_last_feed_gap_end_at, Some(oldest_returned));
        assert_eq!(
            entry.rss_last_seen_release_identity.as_deref(),
            Some("short-newest-guid")
        );
        assert_eq!(entry.rss_last_seen_release_published_at, Some(later));
    }

    #[tokio::test]
    async fn rss_marker_ignores_future_publish_times_and_never_moves_back() {
        let marker_at = Utc::now() - chrono::Duration::hours(3);
        let later = marker_at + chrono::Duration::hours(1);
        let latest = later + chrono::Duration::hours(1);
        let entry = record_rss_polls(&[
            RssPoll {
                newest: Some(("marker-guid", marker_at)),
                oldest: Some(marker_at),
                seen: &["marker-guid"],
                observed_at: marker_at,
            },
            // A release claiming to be published after the poll ran.
            RssPoll {
                newest: Some(("future-dated-guid", later + chrono::Duration::days(1))),
                oldest: Some(marker_at),
                seen: &["future-dated-guid", "marker-guid"],
                observed_at: later,
            },
            // An older newest than the stored marker leaves the marker alone.
            RssPoll {
                newest: Some((
                    "older-release-guid",
                    marker_at - chrono::Duration::minutes(1),
                )),
                oldest: Some(marker_at - chrono::Duration::minutes(1)),
                seen: &["older-release-guid", "marker-guid"],
                observed_at: latest,
            },
        ])
        .await;

        assert_eq!(
            entry.rss_last_seen_release_identity.as_deref(),
            Some("marker-guid")
        );
        assert_eq!(entry.rss_last_seen_release_published_at, Some(marker_at));
        assert_eq!(entry.rss_last_feed_gap_start_at, None);
    }

    #[tokio::test]
    async fn rss_request_keys_keep_feed_gap_state_separate() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let now = Utc::now();
        let host = HostKey::from(format!("rss-request-key-{}.example.test", Uuid::new_v4()));
        let destination = DestinationKey::from(host.to_string());
        let account = AccountQuotaKey::from(format!("rss-request-key-{}", Uuid::new_v4()));

        let mut anime = candidate(SchedulerIntent::BackgroundRss, 1.0);
        anime.host_key = host.clone();
        anime.destination_key = destination.clone();
        anime.account_quota_key = Some(account.clone());
        anime.rss_request_key = Some("rss:5070".to_string());

        let mut movies = candidate(SchedulerIntent::BackgroundRss, 1.0);
        movies.host_key = host;
        movies.destination_key = destination;
        movies.account_quota_key = Some(account);
        movies.rss_request_key = Some("rss:2000".to_string());

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "rss-request-keys".to_string(),
                now,
                candidates: vec![anime.clone(), movies.clone()],
            })
            .await
            .expect("admission should succeed");
        let mut anime_lease = None;
        let mut movies_lease = None;
        for decision in decision.decisions {
            if let SchedulerAdmission::Admit { lease, .. } = decision {
                match lease.rss_request_key.as_deref() {
                    Some("rss:5070") => anime_lease = Some(lease),
                    Some("rss:2000") => movies_lease = Some(lease),
                    other => panic!("unexpected RSS request key {other:?}"),
                }
            }
        }
        let anime_lease = anime_lease.expect("anime RSS candidate should be admitted");
        let movies_lease = movies_lease.expect("movie RSS candidate should be admitted");

        scheduler
            .record_feedback(SchedulerFeedback {
                lease: Some(anime_lease.clone()),
                host_key: anime.host_key.clone(),
                destination_key: anime.destination_key.clone(),
                account_quota_key: anime.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: None,
                observed_api_max: None,
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: Some("anime-old".to_string()),
                rss_last_seen_release_published_at: Some(now),
                rss_feed_result_count: Some(2),
                rss_seen_release_identities: vec!["anime-old".to_string()],
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: now,
            })
            .await
            .expect("anime feedback should record");
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: Some(movies_lease),
                host_key: movies.host_key.clone(),
                destination_key: movies.destination_key.clone(),
                account_quota_key: movies.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: None,
                observed_api_max: None,
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: Some("movie-old".to_string()),
                rss_last_seen_release_published_at: Some(now),
                rss_feed_result_count: Some(2),
                rss_seen_release_identities: vec!["movie-old".to_string()],
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: now,
            })
            .await
            .expect("movie feedback should record");

        let later = now + chrono::Duration::minutes(20);
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: Some(anime_lease),
                host_key: anime.host_key.clone(),
                destination_key: anime.destination_key.clone(),
                account_quota_key: anime.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: None,
                observed_api_max: None,
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: Some("anime-new".to_string()),
                rss_last_seen_release_published_at: Some(later),
                rss_feed_result_count: Some(1),
                rss_seen_release_identities: vec!["anime-new".to_string()],
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: later,
            })
            .await
            .expect("second anime feedback should record");

        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");
        let anime_entry = snapshot
            .entries
            .iter()
            .find(|entry| entry.rss_request_key.as_deref() == Some("rss:5070"))
            .expect("anime RSS entry should exist");
        let movie_entry = snapshot
            .entries
            .iter()
            .find(|entry| entry.rss_request_key.as_deref() == Some("rss:2000"))
            .expect("movie RSS entry should exist");

        assert_eq!(anime_entry.rss_last_feed_gap_start_at, Some(now));
        assert_eq!(anime_entry.rss_last_feed_gap_end_at, Some(later));
        assert_eq!(movie_entry.rss_last_feed_gap_start_at, None);
        assert_eq!(
            movie_entry.rss_last_seen_release_identity.as_deref(),
            Some("movie-old")
        );
    }

    #[tokio::test]
    async fn rss_feedback_widens_cadence_for_low_or_exhausted_quota() {
        let scheduler = InMemoryUpstreamScheduler::new();
        let now = Utc::now();
        let rss = candidate(SchedulerIntent::BackgroundRss, 1.0);
        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "batch".to_string(),
                now,
                candidates: vec![rss.clone()],
            })
            .await
            .expect("admission should succeed");
        let lease = match decision.decisions.into_iter().next() {
            Some(SchedulerAdmission::Admit { lease, .. }) => lease,
            other => panic!("expected RSS admit, got {other:?}"),
        };

        scheduler
            .record_feedback(SchedulerFeedback {
                lease: Some(lease.clone()),
                host_key: rss.host_key.clone(),
                destination_key: rss.destination_key.clone(),
                account_quota_key: rss.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: Some(90),
                observed_api_max: Some(100),
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: Some("low-quota-guid".to_string()),
                rss_last_seen_release_published_at: Some(now),
                rss_feed_result_count: Some(1),
                rss_seen_release_identities: vec!["low-quota-guid".to_string()],
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: now,
            })
            .await
            .expect("feedback should record");
        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");
        assert_eq!(
            snapshot
                .entries
                .first()
                .and_then(|entry| entry.rss_target_interval),
            Some(LOW_QUOTA_RSS_TARGET_INTERVAL)
        );

        let exhausted_at = now + chrono::Duration::minutes(1);
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: Some(lease.clone()),
                host_key: rss.host_key.clone(),
                destination_key: rss.destination_key.clone(),
                account_quota_key: rss.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: Some(100),
                observed_api_max: Some(100),
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: Some("exhausted-quota-guid".to_string()),
                rss_last_seen_release_published_at: Some(exhausted_at),
                rss_feed_result_count: Some(1),
                rss_seen_release_identities: vec!["exhausted-quota-guid".to_string()],
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: exhausted_at,
            })
            .await
            .expect("feedback should record");
        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");
        assert_eq!(
            snapshot
                .entries
                .first()
                .and_then(|entry| entry.rss_target_interval),
            Some(EXHAUSTED_QUOTA_PROBE_AFTER)
        );

        let healthy_at = now + chrono::Duration::minutes(2);
        scheduler
            .record_feedback(SchedulerFeedback {
                lease: Some(lease),
                host_key: rss.host_key.clone(),
                destination_key: rss.destination_key.clone(),
                account_quota_key: rss.account_quota_key.clone(),
                outcome: SchedulerFeedbackOutcome::Success,
                observed_api_current: Some(10),
                observed_api_max: Some(100),
                observed_grab_current: None,
                observed_grab_max: None,
                retry_after: None,
                cooldown_action: RateLimitCooldownAction::None,
                rss_last_seen_release_identity: Some("healthy-quota-guid".to_string()),
                rss_last_seen_release_published_at: Some(healthy_at),
                rss_feed_result_count: Some(1),
                rss_seen_release_identities: vec!["healthy-quota-guid".to_string()],
                rss_oldest_release_published_at: None,
                rss_stopped_at_page_ceiling: false,
                observed_at: healthy_at,
            })
            .await
            .expect("feedback should record");
        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");
        assert_eq!(
            snapshot
                .entries
                .first()
                .and_then(|entry| entry.rss_target_interval),
            Some(DEFAULT_RSS_TARGET_INTERVAL)
        );
    }

    // Records a fresh, near-exhausted-but-not-zero API observation for
    // `candidate`'s account: remaining fraction 0.10 (< the 0.35 pressure bar)
    // while remaining calls (10) still exceed the 1-call estimated cost, so the
    // hard capacity gate passes and the soft pressure gate is what decides.
    async fn record_quota_pressure(scheduler: &InMemoryUpstreamScheduler, c: &SchedulerCandidate) {
        scheduler
            .record_feedback(quota_feedback(c, Some(90), Some(100), Utc::now()))
            .await
            .expect("pressure feedback should record");
    }

    #[tokio::test]
    async fn low_value_background_defers_under_quota_pressure_while_high_value_admits() {
        // Under account-quota pressure, a cold (low-value)
        // convergence candidate defers so shared quota is spent on high-value
        // work; a hot (high-value) candidate on the same account still admits.
        let scheduler = InMemoryUpstreamScheduler::new();
        let now = Utc::now();

        let mut cold = candidate(SchedulerIntent::BackgroundAcquisition, 0.25);
        let host = HostKey::from(format!("pressure-{}.example.test", Uuid::new_v4()));
        cold.host_key = host.clone();
        cold.destination_key = DestinationKey::from(host.to_string());
        cold.account_quota_key = Some(AccountQuotaKey::from(format!(
            "pressure-{}",
            Uuid::new_v4()
        )));
        record_quota_pressure(&scheduler, &cold).await;

        // Same account/host, but hot value — must survive the pressure gate.
        let mut hot = cold.clone();
        hot.candidate_id = SchedulerCandidateId::new();
        hot.expected_value = ExpectedValueHint { score: 1.0 };

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "pressure".to_string(),
                now,
                candidates: vec![cold, hot],
            })
            .await
            .expect("admission should succeed");

        let cold_deferred = decision.decisions.iter().any(|d| {
            matches!(
                d,
                SchedulerAdmission::Defer {
                    reason: DeferralReason::LowValueBackground,
                    ..
                }
            )
        });
        let hot_admitted = decision
            .decisions
            .iter()
            .any(|d| matches!(d, SchedulerAdmission::Admit { .. }));
        assert!(
            cold_deferred,
            "cold candidate should defer under pressure: {:?}",
            decision.decisions
        );
        assert!(
            hot_admitted,
            "hot candidate should admit under pressure: {:?}",
            decision.decisions
        );
    }

    #[tokio::test]
    async fn low_value_background_admits_when_quota_is_healthy() {
        // Without quota pressure the cold lane still admits — pressure, not raw
        // value, is what sheds it.
        let scheduler = InMemoryUpstreamScheduler::new();
        let mut cold = candidate(SchedulerIntent::BackgroundAcquisition, 0.25);
        let host = HostKey::from(format!("healthy-{}.example.test", Uuid::new_v4()));
        cold.host_key = host.clone();
        cold.destination_key = DestinationKey::from(host.to_string());
        cold.account_quota_key = Some(AccountQuotaKey::from(format!("healthy-{}", Uuid::new_v4())));
        // Plenty of remaining quota (90/100 free → fraction 0.90).
        scheduler
            .record_feedback(quota_feedback(&cold, Some(10), Some(100), Utc::now()))
            .await
            .expect("healthy feedback should record");

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "healthy".to_string(),
                now: Utc::now(),
                candidates: vec![cold],
            })
            .await
            .expect("admission should succeed");

        assert_matches!(
            decision.decisions.as_slice(),
            [SchedulerAdmission::Admit { .. }],
            "cold candidate should admit when quota is healthy: {:?}",
            decision.decisions
        );
    }

    #[tokio::test]
    async fn rss_wins_shared_quota_over_background_acquisition() {
        // With the account's quota under
        // pressure, a saturating convergence backlog must never starve RSS.
        // The cold BackgroundAcquisition candidate defers on the pressure gate
        // while the overdue BackgroundRss candidate on the same account still
        // admits — proving RSS wins the shared quota.
        let scheduler = InMemoryUpstreamScheduler::new();
        let now = Utc::now();
        let host = HostKey::from(format!("rss-wins-{}.example.test", Uuid::new_v4()));
        let destination = DestinationKey::from(host.to_string());
        let account = AccountQuotaKey::from(format!("rss-wins-{}", Uuid::new_v4()));

        let mut background = candidate(SchedulerIntent::BackgroundAcquisition, 0.25);
        background.host_key = host.clone();
        background.destination_key = destination.clone();
        background.account_quota_key = Some(account.clone());
        record_quota_pressure(&scheduler, &background).await;

        let mut rss = candidate(SchedulerIntent::BackgroundRss, 1.0);
        rss.host_key = host.clone();
        rss.destination_key = destination.clone();
        rss.account_quota_key = Some(account.clone());
        rss.rss_request_key = Some("rss:5070".to_string());
        // Overdue poll → RSS escalates and admits on freshness rather than
        // deferring by cadence.
        rss.freshness = Some(RssFreshnessContext {
            last_successful_poll_at: None,
            last_attempt_at: None,
            target_interval: DEFAULT_RSS_TARGET_INTERVAL,
            latest_safe_poll_at: now - chrono::Duration::minutes(1),
            estimated_feed_depth: None,
            freshness_risk: 1.0,
            destination_recent_activity_at: None,
            account_quota_budget: None,
        });

        let decision = scheduler
            .admit_batch(SchedulerBatchRequest {
                batch_id: "rss-wins".to_string(),
                now,
                candidates: vec![background.clone(), rss.clone()],
            })
            .await
            .expect("admission should succeed");

        let mut background_deferred = false;
        let mut rss_admitted = false;
        for d in &decision.decisions {
            match d {
                SchedulerAdmission::Defer {
                    candidate_id,
                    reason: DeferralReason::LowValueBackground,
                    ..
                } if *candidate_id == background.candidate_id => background_deferred = true,
                SchedulerAdmission::Admit {
                    candidate_id,
                    reason: AdmissionReason::RssFreshness,
                    ..
                } if *candidate_id == rss.candidate_id => rss_admitted = true,
                _ => {}
            }
        }
        assert!(
            background_deferred,
            "background acquisition should defer under quota pressure: {:?}",
            decision.decisions
        );
        assert!(
            rss_admitted,
            "RSS must still admit against the shared account quota: {:?}",
            decision.decisions
        );
    }

    #[tokio::test]
    async fn empty_success_feedback_updates_observations_like_success() {
        // An EmptySuccess (fired query, zero results) is a
        // successful observation for the scheduler — same quota/cooldown effect
        // as Success. It marks last_successful_at and records the quota reading.
        let scheduler = InMemoryUpstreamScheduler::new();
        let mut c = candidate(SchedulerIntent::BackgroundAcquisition, 1.0);
        let host = HostKey::from(format!("empty-success-{}.example.test", Uuid::new_v4()));
        c.host_key = host.clone();
        c.destination_key = DestinationKey::from(host.to_string());
        c.account_quota_key = Some(AccountQuotaKey::from(format!(
            "empty-success-{}",
            Uuid::new_v4()
        )));
        let observed_at = Utc::now();

        let mut feedback = quota_feedback(&c, Some(5), Some(100), observed_at);
        feedback.outcome = SchedulerFeedbackOutcome::EmptySuccess;
        scheduler
            .record_feedback(feedback)
            .await
            .expect("empty-success feedback should record");

        let snapshot = scheduler
            .snapshot(SchedulerSnapshotFilter::default())
            .await
            .expect("snapshot should succeed");
        let entry = snapshot.entries.first().expect("entry should exist");
        assert_eq!(entry.last_successful_at, Some(observed_at));
        assert_eq!(
            entry.last_decision.as_deref(),
            Some("feedback:empty_success")
        );
        // Quota observation is recorded just like Success: 5/100 used → 0.95 free.
        assert_eq!(entry.api_remaining_fraction, Some(0.95));
    }

    async fn flush_fixture(fail_table: Option<&str>) -> SqlUpstreamSchedulerStore {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        for statement in include_str!("../../scryer/src/db/migrations/0140_0_17_release_rollup.sql")
            .split(';')
            .map(str::trim)
            .filter(|statement| {
                statement.contains("upstream_scheduler_states")
                    || statement.contains("upstream_scheduler_rss_cadence")
                    || statement.contains("upstream_destination_cooldowns")
            })
        {
            sqlx::query(statement)
                .execute(&pool)
                .await
                .expect("scheduler schema should apply");
        }
        sqlx::query(include_str!(
            "../../scryer/src/db/migrations/0388_upstream_cooldown_reason_code.sql"
        ))
        .execute(&pool)
        .await
        .expect("cooldown reason column should apply");
        if let Some(table) = fail_table {
            let trigger: &'static str = match table {
                "upstream_scheduler_states" => {
                    "CREATE TRIGGER fail_states BEFORE INSERT ON upstream_scheduler_states
                     BEGIN SELECT RAISE(ABORT, 'injected failure'); END"
                }
                "upstream_scheduler_rss_cadence" => {
                    "CREATE TRIGGER fail_cadence BEFORE INSERT ON upstream_scheduler_rss_cadence
                     BEGIN SELECT RAISE(ABORT, 'injected failure'); END"
                }
                "upstream_destination_cooldowns" => {
                    "CREATE TRIGGER fail_cooldowns BEFORE INSERT ON upstream_destination_cooldowns
                     BEGIN SELECT RAISE(ABORT, 'injected failure'); END"
                }
                other => panic!("no failure trigger for {other}"),
            };
            sqlx::query(trigger)
                .execute(&pool)
                .await
                .expect("failure trigger should apply");
        }
        SqlUpstreamSchedulerStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: Arc::new(tokio::sync::Mutex::new(())),
        })
    }

    fn flush_key(host: &str) -> SchedulerStateKey {
        SchedulerStateKey {
            host_key: host.into(),
            destination_key: host.into(),
            account_quota_key: Some("indexer-emberfall".into()),
            rss_request_key: None,
        }
    }

    fn dirty_flush_state() -> Arc<Mutex<SchedulerState>> {
        let mut state = SchedulerState::default();
        for host in ["emberfall.test", "cinderwake.test"] {
            let key = flush_key(host);
            state.entries.insert(
                key.clone(),
                SchedulerStateEntry {
                    last_decision: Some("admitted".to_string()),
                    admitted_count: 3,
                    ..SchedulerStateEntry::default()
                },
            );
            state.dirty.insert(key);
        }
        let rss_key = flush_key("emberfall.test");
        state.rss_cadence.insert(
            rss_key.clone(),
            RssCadenceEntry {
                target_interval: Some(Duration::from_mins(15)),
                ..RssCadenceEntry::default()
            },
        );
        state.dirty_rss_cadence.insert(rss_key);
        Arc::new(Mutex::new(state))
    }

    fn ashgrove_cooldown() -> PersistedDestinationCooldown {
        let now = Utc::now();
        PersistedDestinationCooldown {
            destination_key: "ashgrove.test".into(),
            cooldown_until: now + chrono::Duration::minutes(10),
            retry_after: Some(Duration::from_mins(10)),
            source: RetryAfterSource::Seconds,
            status_code: Some(429),
            message: None,
            reason_code: None,
            observed_at: now,
        }
    }

    #[tokio::test]
    async fn a_lifted_cooldown_leaves_no_stored_row() {
        let store = flush_fixture(None).await;
        let mut refused = ashgrove_cooldown();
        refused.reason_code = Some(
            scryer_outbound_http::DestinationCooldownReason::ProwlarrDisabled
                .code()
                .into(),
        );
        store
            .flush_destination_cooldowns(vec![refused])
            .await
            .expect("cooldown stores");
        let stored = store.load_destination_cooldowns().await.expect("loads");
        assert_eq!(
            stored[0].reason_code.as_deref(),
            Some(scryer_outbound_http::DestinationCooldownReason::ProwlarrDisabled.code())
        );

        store
            .delete_destination_cooldown("ashgrove.test")
            .await
            .expect("cooldown deletes");

        assert!(
            store
                .load_destination_cooldowns()
                .await
                .expect("loads")
                .is_empty()
        );
    }

    #[tokio::test]
    async fn a_flush_under_way_cannot_restore_a_lifted_cooldown() {
        let store = Arc::new(flush_fixture(None).await);
        let scheduler = InMemoryUpstreamScheduler {
            persistence: Some(store.clone()),
            ..InMemoryUpstreamScheduler::new()
        };
        let registry = RateLimitRegistry::indexers();
        let destination = DestinationKey::from("flush-gate.test");
        registry
            .record_destination_cooldown(
                &destination,
                std::time::Duration::from_secs(3600),
                scryer_outbound_http::RetryAfterSource::Seconds,
            )
            .await;
        registry.annotate_destination_cooldown(
            &destination,
            429,
            Some(scryer_outbound_http::DestinationCooldownReason::ProwlarrDisabled),
        );
        let (_, observed_at) = registry
            .destination_cooldown_reason(&destination)
            .expect("a refusal to lift");
        // A flush holds the gate with this cooldown drained and not yet written.
        let flush = store.cooldown_writes.lock().await;
        let mut lift = std::pin::pin!(scheduler.forget_cooldown("flush-gate.test", observed_at));
        assert!(futures_util::poll!(lift.as_mut()).is_pending());
        store
            .flush_destination_cooldowns(vec![PersistedDestinationCooldown {
                destination_key: "flush-gate.test".into(),
                ..ashgrove_cooldown()
            }])
            .await
            .expect("cooldown stores");
        drop(flush);

        assert!(lift.await.expect("cooldown lifts"));

        assert!(
            store
                .load_destination_cooldowns()
                .await
                .expect("loads")
                .is_empty()
        );
    }

    async fn persisted_counts(store: &SqlUpstreamSchedulerStore) -> (usize, usize, usize) {
        (
            store.load_entries().await.expect("entries load").len(),
            store.load_rss_cadence().await.expect("cadence loads").len(),
            store
                .load_destination_cooldowns()
                .await
                .expect("cooldowns load")
                .len(),
        )
    }

    /// Flushing all dirty sets in one transaction leaves the rows, the dirty
    /// sets and the cooldown queue exactly where the per-set flushes left
    /// them, including when a later set fails after earlier sets would have
    /// committed on their own.
    #[tokio::test]
    async fn dirty_state_flush_matches_the_per_set_outcome() {
        // (failing table, rows persisted, dirty entries, dirty cadence, cooldown requeued)
        let cases = [
            (None, (2, 1, 1), 0, 0, false),
            (
                Some("upstream_destination_cooldowns"),
                (2, 1, 0),
                0,
                0,
                true,
            ),
            (
                Some("upstream_scheduler_rss_cadence"),
                (2, 0, 0),
                0,
                1,
                true,
            ),
            (Some("upstream_scheduler_states"), (0, 0, 0), 2, 1, true),
        ];
        for (fail_table, expected_rows, dirty_entries, dirty_cadence, requeued) in cases {
            let registry = RateLimitRegistry::indexers();
            registry.drain_dirty_destination_cooldowns();
            registry.requeue_dirty_destination_cooldowns([ashgrove_cooldown()]);
            let store = flush_fixture(fail_table).await;
            let state = dirty_flush_state();

            let result = flush_dirty_state(&store, &state).await;

            assert_eq!(result.is_err(), fail_table.is_some(), "{fail_table:?}");
            assert_eq!(
                persisted_counts(&store).await,
                expected_rows,
                "{fail_table:?}"
            );
            let guard = state.lock().expect("state lock");
            assert_eq!(guard.dirty.len(), dirty_entries, "{fail_table:?}");
            assert_eq!(
                guard.dirty_rss_cadence.len(),
                dirty_cadence,
                "{fail_table:?}"
            );
            drop(guard);
            let requeued_cooldowns = registry.drain_dirty_destination_cooldowns();
            assert_eq!(!requeued_cooldowns.is_empty(), requeued, "{fail_table:?}");
        }
    }
}
