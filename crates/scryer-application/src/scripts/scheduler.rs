//! In-memory schedule for user-defined scheduled scripts ("custom jobs") and
//! for lifecycle rules, each of which runs on a schedule of its own. Rules
//! load and reload with the scripts and share the one timer.
//!
//! The schedule set is loaded from the script store only when the worker
//! starts and when a scheduled script is created, updated, toggled or
//! deleted. Everything else reads the in-memory set:
//!
//! - the worker sleeps on one timer set to the earliest deadline, or parks on
//!   the reload notification alone when nothing is scheduled, and wakes only
//!   for that deadline, a reload, or shutdown;
//! - on a deadline it takes the due scripts from memory, hands each to the
//!   dispatcher, advances only those scripts' next fire, and re-arms;
//! - the jobs query reads `next_run_at` from the same set.
//!
//! An interval schedule anchors on its previous fire, or on the moment the
//! script was first scheduled (worker start, creation, or a schedule edit).
//! Daily, weekly and cron schedules evaluate their next occurrence after the
//! same anchor. A manual schedule never contributes a deadline.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_domain::{ExecutionMode, PostProcessingScript, ScriptSchedule, ScriptTrigger};
use tokio::sync::Notify;
use tracing::{info, warn};

use crate::AppResult;
use crate::jobs::JobTriggerSource;

use super::schedule::{ScheduleErrorKind, describe_schedule, next_fire_after};

/// How long after the worker starts a run-on-startup script fires. Matches the
/// delay of the startup health checks, so a restart does not stack script
/// runs on top of service initialization.
pub const CUSTOM_JOB_STARTUP_DELAY: chrono::Duration = chrono::Duration::seconds(30);

/// First wait before retrying a failed load of the scheduled scripts.
pub const CUSTOM_JOB_LOAD_RETRY_INITIAL: std::time::Duration = std::time::Duration::from_secs(5);

/// Longest wait between retries of a failed load.
pub const CUSTOM_JOB_LOAD_RETRY_MAX: std::time::Duration = std::time::Duration::from_secs(60);

/// Longest single sleep the worker takes toward a deadline. The sleep runs on
/// the monotonic clock, which on some hosts does not advance while the host
/// is suspended, so after a resume a long sleep would still wait out its
/// pre-suspend remainder and a daily or weekly script would fire hours late.
/// Capping it bounds that lateness: at the cap the worker only re-arms from
/// the wall clock, and anything that came due meanwhile fires then.
pub const CUSTOM_JOB_MAX_SLEEP: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// Wall-clock source the schedule evaluates against.
#[derive(Clone, Copy, Debug)]
pub enum SchedulerClock {
    /// The host wall clock. Deadlines are converted to a sleep at arm time,
    /// so a wall-clock jump is noticed at the next wake.
    System,
    /// Wall time derived from the tokio clock, so a paused test clock drives
    /// the schedule.
    Tokio {
        base_utc: DateTime<Utc>,
        base_instant: tokio::time::Instant,
    },
    /// The tokio-derived wall time shifted by `jump_seconds`, so a test can
    /// move the wall clock without the monotonic clock, as a suspend does.
    #[cfg(test)]
    Jumpable {
        base_utc: DateTime<Utc>,
        base_instant: tokio::time::Instant,
        jump_seconds: &'static std::sync::atomic::AtomicI64,
    },
}

impl SchedulerClock {
    pub fn tokio_at(base_utc: DateTime<Utc>) -> Self {
        Self::Tokio {
            base_utc,
            base_instant: tokio::time::Instant::now(),
        }
    }

    pub fn now(&self) -> DateTime<Utc> {
        match self {
            Self::System => Utc::now(),
            Self::Tokio {
                base_utc,
                base_instant,
            } => {
                let elapsed = tokio::time::Instant::now().saturating_duration_since(*base_instant);
                *base_utc
                    + chrono::Duration::from_std(elapsed)
                        .unwrap_or_else(|_| chrono::Duration::zero())
            }
            #[cfg(test)]
            Self::Jumpable {
                base_utc,
                base_instant,
                jump_seconds,
            } => {
                Self::Tokio {
                    base_utc: *base_utc,
                    base_instant: *base_instant,
                }
                .now()
                    + chrono::Duration::seconds(jump_seconds.load(Ordering::SeqCst))
            }
        }
    }

    fn instant_for(&self, deadline: DateTime<Utc>) -> tokio::time::Instant {
        let now = self.now();
        let delay = (deadline - now).to_std().unwrap_or_default();
        tokio::time::Instant::now() + delay
    }
}

/// One enabled scheduled script as the scheduler holds it.
#[derive(Clone, Debug)]
pub struct CustomJobEntry {
    pub script_id: String,
    pub name: String,
    pub description: String,
    pub schedule: ScriptSchedule,
    /// Human-readable schedule, computed when the schedule is loaded.
    pub schedule_description: String,
    pub execution_mode: ExecutionMode,
    pub run_on_startup: bool,
    /// Reason code when the stored schedule cannot be evaluated, set when the
    /// schedule is loaded. Such an entry gets no schedule-driven fire.
    pub schedule_error: Option<crate::ScriptReason>,
    /// Previous fire, or when the script was first scheduled.
    anchor: DateTime<Utc>,
    /// Next schedule-driven fire; `None` for a manual schedule.
    next_fire: Option<DateTime<Utc>>,
    /// Pending run-on-startup fire, cleared once it fires.
    startup_fire: Option<DateTime<Utc>>,
}

impl CustomJobEntry {
    /// The earliest pending fire, schedule-driven or startup.
    pub fn next_run_at(&self) -> Option<DateTime<Utc>> {
        match (self.next_fire, self.startup_fire) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }
}

/// What a due entry runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomJobTarget {
    /// A scheduled script; the id is the script's.
    Script,
    /// A lifecycle rule: evaluate it, then act on what it decided. The id
    /// is the rule's.
    LifecycleRule,
    /// Local midnight, when lifecycle deletion countdowns move on a day. The
    /// id is empty.
    LifecycleBadgeRollover,
}

/// A script or lifecycle rule that came due, as handed to the dispatcher.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DueCustomJob {
    pub target: CustomJobTarget,
    /// The script id, or the lifecycle rule id.
    pub script_id: String,
    pub trigger_source: JobTriggerSource,
    pub execution_mode: ExecutionMode,
}

/// A lifecycle rule that runs on its own schedule, as the source loads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduledLifecycleRule {
    pub id: String,
    pub name: String,
    pub schedule: ScriptSchedule,
    /// When the rule's latest evaluation started, if it ever ran. A rule
    /// newly scheduled (at start, or after a schedule edit) anchors here, so
    /// a restart neither skips nor postpones its cadence.
    pub last_run_at: Option<DateTime<Utc>>,
    /// A sequence of this rule was interrupted mid-run, so it resumes at the
    /// first fire rather than a full interval later.
    pub in_flight: bool,
}

/// Longest stagger added to the fires of rules that are overdue when they are
/// scheduled, so a restart does not start every overdue rule at once.
pub const LIFECYCLE_RULE_OVERDUE_JITTER_SECONDS: u64 = 5 * 60;

/// A per-rule stagger that is the same on every start: FNV-1a over the id.
fn lifecycle_rule_jitter(rule_id: &str) -> chrono::Duration {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in rule_id.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    chrono::Duration::seconds((hash % LIFECYCLE_RULE_OVERDUE_JITTER_SECONDS) as i64)
}

#[derive(Default)]
struct SchedulerState {
    entries: HashMap<String, CustomJobEntry>,
    /// Lifecycle rules, keyed by rule id. Held apart from the scripts so
    /// the two id spaces never collide and the scripts' job views never
    /// list a rule.
    rules: HashMap<String, CustomJobEntry>,
    /// Rules whose fire is still running; a rule never overlaps itself.
    running_rules: std::collections::HashSet<String>,
    /// The next local midnight, once the countdown rollover is on.
    badge_rollover: Option<DateTime<Utc>>,
    /// The one deadline the worker's timer is armed for, if any.
    armed: Option<DateTime<Utc>>,
}

impl SchedulerState {
    fn all_entries(&self) -> impl Iterator<Item = &CustomJobEntry> {
        self.entries.values().chain(self.rules.values())
    }

    fn earliest_deadline(&self) -> Option<DateTime<Utc>> {
        self.all_entries()
            .filter_map(CustomJobEntry::next_run_at)
            .chain(self.badge_rollover)
            .min()
    }
}

/// Marks a lifecycle rule's fire as running until it is dropped.
pub struct LifecycleRuleFireGuard {
    state: Arc<Mutex<SchedulerState>>,
    rule_id: String,
}

impl Drop for LifecycleRuleFireGuard {
    fn drop(&mut self) {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .running_rules
            .remove(&self.rule_id);
    }
}

/// Shared schedule state: written by the worker and the configuration-change
/// path, read by the jobs query.
#[derive(Clone)]
pub struct CustomJobScheduler {
    state: Arc<Mutex<SchedulerState>>,
    reload: Arc<Notify>,
    clock: SchedulerClock,
    /// Worker loop iterations; each one is a wake for a deadline, a reload
    /// or shutdown.
    wakes: Arc<AtomicUsize>,
    /// Held across every load and its apply, the worker's included, so an
    /// older read is never applied over a newer one.
    load_lock: Arc<tokio::sync::Mutex<()>>,
    /// The last load failed: the set may be behind the store until a load
    /// succeeds.
    stale: Arc<AtomicBool>,
}

impl Default for CustomJobScheduler {
    fn default() -> Self {
        Self::new(SchedulerClock::System)
    }
}

fn schedule_trigger_source(schedule: &ScriptSchedule) -> JobTriggerSource {
    match schedule {
        ScriptSchedule::Daily { .. } | ScriptSchedule::Weekly { .. } => {
            JobTriggerSource::ScheduledDaily
        }
        ScriptSchedule::Manual | ScriptSchedule::Interval { .. } | ScriptSchedule::Cron { .. } => {
            JobTriggerSource::ScheduledInterval
        }
    }
}

/// The reason code for a schedule that cannot be evaluated at all, judged
/// once when the schedule is loaded. A schedule that is well formed but could
/// not be resolved from this anchor has no reason.
fn schedule_error(schedule: &ScriptSchedule, anchor: DateTime<Utc>) -> Option<crate::ScriptReason> {
    match next_fire_after(schedule, anchor) {
        Err(error) if error.kind() == ScheduleErrorKind::Invalid => {
            Some(crate::ScriptReason::ScheduleInvalid)
        }
        _ => None,
    }
}

/// The first fire after `anchor`, never earlier than `not_before`: a fire
/// missed while the host was busy or asleep runs once, not once per missed
/// occurrence.
fn next_fire(
    schedule: &ScriptSchedule,
    anchor: DateTime<Utc>,
    not_before: Option<DateTime<Utc>>,
) -> Option<DateTime<Utc>> {
    let next = match next_fire_after(schedule, anchor) {
        Ok(next) => next?,
        Err(error) => {
            warn!(error = %error, "scheduled script has an invalid schedule; not scheduling it");
            return None;
        }
    };
    match not_before {
        Some(now) if next <= now => next_fire_after(schedule, now).ok().flatten(),
        _ => Some(next),
    }
}

impl CustomJobScheduler {
    pub fn new(clock: SchedulerClock) -> Self {
        Self {
            state: Arc::new(Mutex::new(SchedulerState::default())),
            reload: Arc::new(Notify::new()),
            clock,
            wakes: Arc::new(AtomicUsize::new(0)),
            load_lock: Arc::new(tokio::sync::Mutex::new(())),
            stale: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Load the schedule set from `source` and apply it after a
    /// configuration change. A failed load wakes the worker, which retries
    /// it with backoff until one succeeds.
    pub async fn reload_from(&self, source: &dyn CustomJobSource) -> AppResult<()> {
        let result = self.load_and_apply(source).await;
        if result.is_err() {
            self.reload.notify_one();
        }
        result
    }

    async fn load_and_apply(&self, source: &dyn CustomJobSource) -> AppResult<()> {
        let _load = self.load_lock.lock().await;
        // Scripts and rules load and apply independently: one failing must
        // not leave the other's schedule behind the store. Either failure
        // keeps the set stale, so the worker retries both.
        let scripts = source.load_scheduled_scripts().await;
        let rules = source.load_scheduled_lifecycle_rules().await;
        let mut failure = None;
        match rules {
            Ok(rules) => self.apply_lifecycle_rules(rules),
            Err(error) => failure = Some(error),
        }
        match scripts {
            Ok(scripts) => self.apply(scripts),
            Err(error) => failure = Some(error),
        }
        match failure {
            None => {
                self.stale.store(false, Ordering::SeqCst);
                Ok(())
            }
            Some(error) => {
                self.stale.store(true, Ordering::SeqCst);
                Err(error)
            }
        }
    }

    /// Load until a load succeeds, backing off between failures. False when
    /// shutdown interrupted it.
    async fn load_until_applied(
        &self,
        source: &dyn CustomJobSource,
        token: &tokio_util::sync::CancellationToken,
    ) -> bool {
        let mut retry_in = CUSTOM_JOB_LOAD_RETRY_INITIAL;
        loop {
            match self.load_and_apply(source).await {
                Ok(()) => return true,
                Err(error) => {
                    warn!(
                        error = %error,
                        retry_in_seconds = retry_in.as_secs(),
                        "failed to load scheduled scripts; retrying"
                    );
                    tokio::select! {
                        _ = token.cancelled() => return false,
                        _ = tokio::time::sleep(retry_in) => {}
                    }
                    retry_in = (retry_in * 2).min(CUSTOM_JOB_LOAD_RETRY_MAX);
                }
            }
        }
    }

    /// How many times the worker loop has run.
    pub fn wake_count(&self) -> usize {
        self.wakes.load(Ordering::SeqCst)
    }

    pub fn clock(&self) -> SchedulerClock {
        self.clock
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, SchedulerState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Replace the schedule set with `scripts` (enabled scheduled scripts).
    /// A script whose schedule is unchanged keeps its anchor and pending
    /// fires; a new or re-scheduled script anchors now. Wakes the worker so
    /// it re-arms its timer.
    pub fn apply(&self, scripts: Vec<PostProcessingScript>) {
        let now = self.clock.now();
        {
            let mut state = self.lock();
            let mut previous = std::mem::take(&mut state.entries);
            for script in scripts {
                if !script.is_effective() || script.trigger != ScriptTrigger::Schedule {
                    continue;
                }
                let Some(schedule) = script.schedule.clone() else {
                    continue;
                };
                let entry = match previous.remove(&script.id) {
                    Some(existing) if existing.schedule == schedule => CustomJobEntry {
                        name: script.name.clone(),
                        description: script.description.clone(),
                        execution_mode: script.execution_mode,
                        run_on_startup: script.run_on_startup,
                        startup_fire: existing.startup_fire.filter(|_| script.run_on_startup),
                        ..existing
                    },
                    existing => CustomJobEntry {
                        script_id: script.id.clone(),
                        name: script.name.clone(),
                        description: script.description.clone(),
                        next_fire: next_fire(&schedule, now, None),
                        schedule_error: schedule_error(&schedule, now),
                        schedule_description: describe_schedule(&schedule),
                        schedule,
                        execution_mode: script.execution_mode,
                        run_on_startup: script.run_on_startup,
                        anchor: now,
                        startup_fire: existing
                            .and_then(|entry| entry.startup_fire)
                            .filter(|_| script.run_on_startup),
                    },
                };
                state.entries.insert(script.id, entry);
            }
        }
        self.reload.notify_one();
    }

    /// Replace the lifecycle rules with `rules` (every rule that is not
    /// disabled). A rule whose schedule is unchanged keeps its anchor. A new
    /// or re-scheduled rule anchors on its latest evaluation, or now if it
    /// never ran. One that is overdue from that anchor, or has an
    /// interrupted sequence, also fires once soon, after its own stagger;
    /// its regular cadence then continues after that fire. A manual schedule is held
    /// without a deadline. Wakes the worker.
    pub fn apply_lifecycle_rules(&self, rules: Vec<ScheduledLifecycleRule>) {
        let now = self.clock.now();
        {
            let mut state = self.lock();
            let mut previous = std::mem::take(&mut state.rules);
            for rule in rules {
                let entry = match previous.remove(&rule.id) {
                    Some(existing) if existing.schedule == rule.schedule => CustomJobEntry {
                        name: rule.name,
                        ..existing
                    },
                    _ => {
                        let anchor = rule.last_run_at.map_or(now, |at| at.min(now));
                        let first = next_fire(&rule.schedule, anchor, None);
                        let catch_up = first.is_some()
                            && (rule.in_flight || first.is_some_and(|at| at <= now));
                        let startup_fire = catch_up.then(|| {
                            now + CUSTOM_JOB_STARTUP_DELAY + lifecycle_rule_jitter(&rule.id)
                        });
                        CustomJobEntry {
                            script_id: rule.id.clone(),
                            name: rule.name,
                            description: String::new(),
                            // The regular cadence resumes after the catch-up
                            // fire, never in the same moment as it.
                            next_fire: match startup_fire {
                                Some(at) => next_fire(&rule.schedule, anchor, Some(at)),
                                None => first,
                            },
                            schedule_description: describe_schedule(&rule.schedule),
                            schedule_error: schedule_error(&rule.schedule, anchor),
                            schedule: rule.schedule,
                            execution_mode: ExecutionMode::FireAndForget,
                            run_on_startup: false,
                            anchor,
                            startup_fire,
                        }
                    }
                };
                state.rules.insert(rule.id, entry);
            }
        }
        self.reload.notify_one();
    }

    /// When a lifecycle rule next runs on its schedule; `None` for a rule
    /// that is disabled, manual, or not loaded yet.
    pub fn lifecycle_rule_next_run_at(&self, rule_id: &str) -> Option<DateTime<Utc>> {
        self.lock()
            .rules
            .get(rule_id)
            .and_then(CustomJobEntry::next_run_at)
    }

    /// Claim a lifecycle rule's fire. `None` while an earlier fire of the
    /// same rule is still running, so a slow run is never doubled up.
    pub fn begin_lifecycle_rule_fire(&self, rule_id: &str) -> Option<LifecycleRuleFireGuard> {
        if !self.lock().running_rules.insert(rule_id.to_string()) {
            return None;
        }
        Some(LifecycleRuleFireGuard {
            state: self.state.clone(),
            rule_id: rule_id.to_string(),
        })
    }

    /// Queue the one run-on-startup fire for every script that asks for it.
    pub fn arm_startup_fires(&self, at: DateTime<Utc>) {
        let mut state = self.lock();
        for entry in state.entries.values_mut() {
            if entry.run_on_startup {
                entry.startup_fire = Some(at);
            }
        }
    }

    /// Every scheduled script, sorted by name then id.
    pub fn entries(&self) -> Vec<CustomJobEntry> {
        let mut entries = self.lock().entries.values().cloned().collect::<Vec<_>>();
        entries.sort_by(|a, b| {
            a.name
                .cmp(&b.name)
                .then_with(|| a.script_id.cmp(&b.script_id))
        });
        entries
    }

    pub fn next_run_at(&self, script_id: &str) -> Option<DateTime<Utc>> {
        self.lock()
            .entries
            .get(script_id)
            .and_then(CustomJobEntry::next_run_at)
    }

    #[cfg(test)]
    fn earliest_deadline(&self) -> Option<DateTime<Utc>> {
        self.lock().earliest_deadline()
    }

    /// Wake once at every local midnight from now on, for lifecycle
    /// deletion countdowns. Wakes the worker so it re-arms.
    pub fn enable_lifecycle_badge_rollover(&self) {
        let next =
            crate::lifecycle_rules::poster_badges::next_lifecycle_badge_rollover(self.clock.now());
        self.lock().badge_rollover = Some(next);
        self.reload.notify_one();
    }

    /// Pick the earliest deadline and record it as the one armed timer.
    fn arm(&self) -> Option<DateTime<Utc>> {
        let mut state = self.lock();
        let deadline = state.earliest_deadline();
        state.armed = deadline;
        deadline
    }

    /// The deadline the worker's single timer is currently armed for.
    pub fn armed_deadline(&self) -> Option<DateTime<Utc>> {
        self.lock().armed
    }

    /// Take every fire due at `now` and advance those entries only. Scripts
    /// come first, then lifecycle rules, each in id order, then the
    /// countdown rollover. A rollover missed while the host slept fires
    /// once, and the next is the first local midnight after `now`.
    pub fn take_due(&self, now: DateTime<Utc>) -> Vec<DueCustomJob> {
        let mut due = Vec::new();
        let mut state = self.lock();
        let state = &mut *state;
        let rollover_due = state.badge_rollover.is_some_and(|at| at <= now);
        if rollover_due {
            state.badge_rollover =
                Some(crate::lifecycle_rules::poster_badges::next_lifecycle_badge_rollover(now));
        }
        for (target, entries) in [
            (CustomJobTarget::Script, &mut state.entries),
            (CustomJobTarget::LifecycleRule, &mut state.rules),
        ] {
            let mut taken = Vec::new();
            for entry in entries.values_mut() {
                if entry.startup_fire.is_some_and(|at| at <= now) {
                    entry.startup_fire = None;
                    taken.push(DueCustomJob {
                        target,
                        script_id: entry.script_id.clone(),
                        trigger_source: JobTriggerSource::ScheduledStartup,
                        execution_mode: entry.execution_mode,
                    });
                }
                if let Some(scheduled) = entry.next_fire.filter(|at| *at <= now) {
                    entry.anchor = scheduled;
                    entry.next_fire = next_fire(&entry.schedule, scheduled, Some(now));
                    taken.push(DueCustomJob {
                        target,
                        script_id: entry.script_id.clone(),
                        trigger_source: schedule_trigger_source(&entry.schedule),
                        execution_mode: entry.execution_mode,
                    });
                }
            }
            taken.sort_by(|a, b| a.script_id.cmp(&b.script_id));
            due.extend(taken);
        }
        if rollover_due {
            due.push(DueCustomJob {
                target: CustomJobTarget::LifecycleBadgeRollover,
                script_id: String::new(),
                trigger_source: JobTriggerSource::ScheduledDaily,
                execution_mode: ExecutionMode::FireAndForget,
            });
        }
        due
    }
}

/// Where the worker loads the schedule set from at start.
#[async_trait]
pub trait CustomJobSource: Send + Sync {
    async fn load_scheduled_scripts(&self) -> AppResult<Vec<PostProcessingScript>>;

    /// Every lifecycle rule that runs on a schedule of its own.
    async fn load_scheduled_lifecycle_rules(&self) -> AppResult<Vec<ScheduledLifecycleRule>> {
        Ok(Vec::new())
    }
}

/// Starts a run for a due script or rule. Must return promptly; the run itself
/// executes in the background.
#[async_trait]
pub trait CustomJobDispatcher: Send + Sync {
    async fn dispatch(&self, due: DueCustomJob);
}

/// The scheduler worker. Loads the schedule set once, then sleeps until the
/// earliest deadline (or parks when there is none), waking only for that
/// deadline, at most `CUSTOM_JOB_MAX_SLEEP` on the way to it, a reload, or
/// shutdown.
pub async fn run_custom_job_scheduler(
    scheduler: CustomJobScheduler,
    source: &dyn CustomJobSource,
    dispatcher: &dyn CustomJobDispatcher,
    token: tokio_util::sync::CancellationToken,
) {
    info!("custom job scheduler started");
    // Retry a failed load with backoff until it succeeds. Once loaded, the
    // worker reads the store again only after a reload failed.
    if !scheduler.load_until_applied(source, &token).await {
        info!("custom job scheduler shutting down");
        return;
    }
    scheduler.arm_startup_fires(scheduler.clock.now() + CUSTOM_JOB_STARTUP_DELAY);

    loop {
        scheduler.wakes.fetch_add(1, Ordering::SeqCst);
        if scheduler.stale.load(Ordering::SeqCst)
            && !scheduler.load_until_applied(source, &token).await
        {
            info!("custom job scheduler shutting down");
            return;
        }
        let deadline = scheduler.arm();
        let reload = scheduler.reload.notified();
        tokio::select! {
            _ = token.cancelled() => {
                info!("custom job scheduler shutting down");
                scheduler.lock().armed = None;
                return;
            }
            _ = reload => {}
            reached = async {
                match deadline {
                    Some(deadline) => {
                        let at = scheduler.clock.instant_for(deadline);
                        let cap = tokio::time::Instant::now() + CUSTOM_JOB_MAX_SLEEP;
                        tokio::time::sleep_until(at.min(cap)).await;
                        at <= cap
                    }
                    None => std::future::pending().await,
                }
            } => {
                // At the cap, only re-arm: the next pass recomputes the
                // delay from the wall clock.
                if reached {
                    for due in scheduler.take_due(scheduler.clock.now()) {
                        dispatcher.dispatch(due).await;
                    }
                }
            }
        }
    }
}

#[cfg(all(test, unit_test_group = "3"))]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use scryer_domain::ScriptType;

    fn base() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 3, 2, 12, 0, 0).unwrap()
    }

    fn script(id: &str, schedule: ScriptSchedule) -> PostProcessingScript {
        PostProcessingScript {
            id: id.to_string(),
            name: format!("fixture {id}"),
            description: String::new(),
            script_type: ScriptType::Inline,
            script_content: "echo fixture".to_string(),
            applied_facets: Default::default(),
            execution_mode: ExecutionMode::Blocking,
            timeout_secs: 60,
            priority: 0,
            enabled: true,
            debug: false,
            language: Default::default(),
            trigger: ScriptTrigger::Schedule,
            schedule: Some(schedule),
            run_on_startup: false,
            created_at: base(),
            updated_at: base(),
        }
    }

    fn every(seconds: i64) -> ScriptSchedule {
        ScriptSchedule::Interval {
            every_seconds: seconds,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn an_interval_anchors_on_when_it_was_scheduled_then_on_each_fire() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        scheduler.apply(vec![script("a", every(600))]);
        assert_eq!(
            scheduler.next_run_at("a"),
            Some(base() + chrono::Duration::seconds(600))
        );

        // A fire noticed late still anchors on the scheduled instant, so the
        // cadence does not drift by the wake latency.
        let fired = scheduler.take_due(base() + chrono::Duration::seconds(605));
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].trigger_source, JobTriggerSource::ScheduledInterval);
        assert_eq!(
            scheduler.next_run_at("a"),
            Some(base() + chrono::Duration::seconds(1200))
        );
    }

    #[tokio::test(start_paused = true)]
    async fn missed_fires_collapse_into_one_and_the_next_is_after_now() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        scheduler.apply(vec![script("a", every(60))]);
        let late = base() + chrono::Duration::seconds(60 * 10 + 30);
        assert_eq!(scheduler.take_due(late).len(), 1);
        let next = scheduler.next_run_at("a").expect("rescheduled");
        assert!(next > late, "next fire {next} must be after {late}");
    }

    #[tokio::test(start_paused = true)]
    async fn an_unchanged_schedule_keeps_its_anchor_across_a_reload() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        scheduler.apply(vec![script("a", every(600))]);
        tokio::time::advance(std::time::Duration::from_secs(300)).await;
        scheduler.apply(vec![script("a", every(600))]);
        assert_eq!(
            scheduler.next_run_at("a"),
            Some(base() + chrono::Duration::seconds(600))
        );
        // A schedule edit re-anchors at the reload.
        scheduler.apply(vec![script("a", every(120))]);
        assert_eq!(
            scheduler.next_run_at("a"),
            Some(base() + chrono::Duration::seconds(300 + 120))
        );
    }

    #[tokio::test(start_paused = true)]
    async fn manual_schedules_never_have_a_deadline() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        scheduler.apply(vec![script("m", ScriptSchedule::Manual)]);
        assert_eq!(scheduler.entries().len(), 1);
        assert_eq!(scheduler.next_run_at("m"), None);
        assert_eq!(scheduler.earliest_deadline(), None);
        assert!(
            scheduler
                .take_due(base() + chrono::Duration::days(400))
                .is_empty()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_stored_schedule_that_no_longer_parses_loads_with_a_reason_and_never_fires() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let cron = |expression: &str| ScriptSchedule::Cron {
            expression: expression.to_string(),
        };
        scheduler.apply(vec![
            script("named-days", cron("MON TUE * * *")),
            script("bare-l", cron("L")),
            script("valid-cron", cron("30 1 * * *")),
            script("valid-interval", every(600)),
            script("manual", ScriptSchedule::Manual),
        ]);

        let reasons = scheduler
            .entries()
            .into_iter()
            .map(|entry| (entry.script_id, entry.schedule_error))
            .collect::<HashMap<_, _>>();
        let invalid = Some(crate::ScriptReason::ScheduleInvalid);
        assert_eq!(reasons["named-days"], invalid);
        assert_eq!(reasons["bare-l"], invalid);
        assert_eq!(reasons["valid-cron"], None);
        assert_eq!(reasons["valid-interval"], None);
        assert_eq!(reasons["manual"], None);

        assert_eq!(scheduler.next_run_at("named-days"), None);
        assert_eq!(scheduler.next_run_at("bare-l"), None);
        let fired = scheduler.take_due(base() + chrono::Duration::days(8));
        assert!(
            fired
                .iter()
                .all(|due| due.script_id != "named-days" && due.script_id != "bare-l"),
            "an unparseable schedule never fires: {fired:?}"
        );

        // A reload with the same stored schedule keeps the reason.
        scheduler.apply(vec![script("named-days", cron("MON TUE * * *"))]);
        assert_eq!(scheduler.entries()[0].schedule_error, invalid);
    }

    #[tokio::test(start_paused = true)]
    async fn disabled_and_import_scripts_are_not_scheduled() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let mut disabled = script("d", every(60));
        disabled.enabled = false;
        let mut import = script("i", every(60));
        import.trigger = ScriptTrigger::PostImport;
        scheduler.apply(vec![disabled, import]);
        assert!(scheduler.entries().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn a_startup_fire_runs_once_alongside_the_schedule() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let mut on_start = script("s", every(3600));
        on_start.run_on_startup = true;
        scheduler.apply(vec![on_start]);
        scheduler.arm_startup_fires(base() + CUSTOM_JOB_STARTUP_DELAY);
        assert_eq!(
            scheduler.next_run_at("s"),
            Some(base() + CUSTOM_JOB_STARTUP_DELAY)
        );
        let fired = scheduler.take_due(base() + CUSTOM_JOB_STARTUP_DELAY);
        assert_eq!(
            fired
                .iter()
                .map(|due| due.trigger_source)
                .collect::<Vec<_>>(),
            vec![JobTriggerSource::ScheduledStartup]
        );
        assert_eq!(
            scheduler.next_run_at("s"),
            Some(base() + chrono::Duration::seconds(3600))
        );
    }

    fn rule(id: &str, schedule: ScriptSchedule) -> ScheduledLifecycleRule {
        ScheduledLifecycleRule {
            id: id.to_string(),
            name: format!("rule {id}"),
            schedule,
            last_run_at: None,
            in_flight: false,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn lifecycle_rules_fire_on_their_own_schedules_beside_scripts() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        // A rule and a script may share an id; they never collide.
        scheduler.apply(vec![script("same", every(600))]);
        scheduler.apply_lifecycle_rules(vec![
            rule("same", every(300)),
            rule("manual", ScriptSchedule::Manual),
        ]);
        assert_eq!(
            scheduler.entries().len(),
            1,
            "the script views list scripts only"
        );
        assert_eq!(
            scheduler.lifecycle_rule_next_run_at("same"),
            Some(base() + chrono::Duration::seconds(300))
        );
        assert_eq!(scheduler.lifecycle_rule_next_run_at("manual"), None);
        assert_eq!(
            scheduler.earliest_deadline(),
            Some(base() + chrono::Duration::seconds(300))
        );

        let fired = scheduler.take_due(base() + chrono::Duration::seconds(600));
        assert_eq!(
            fired
                .iter()
                .map(|due| (due.target, due.script_id.as_str()))
                .collect::<Vec<_>>(),
            vec![
                (CustomJobTarget::Script, "same"),
                (CustomJobTarget::LifecycleRule, "same"),
            ]
        );
        assert_eq!(
            scheduler.lifecycle_rule_next_run_at("same"),
            Some(base() + chrono::Duration::seconds(900))
        );

        // Reapplying scripts leaves the rules alone, and the reverse.
        scheduler.apply(vec![]);
        assert!(scheduler.lifecycle_rule_next_run_at("same").is_some());
        scheduler.apply_lifecycle_rules(vec![]);
        assert_eq!(scheduler.lifecycle_rule_next_run_at("same"), None);
        assert_eq!(scheduler.earliest_deadline(), None);
    }

    #[tokio::test(start_paused = true)]
    async fn an_unchanged_rule_schedule_keeps_its_anchor_and_a_new_one_re_anchors() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        scheduler.apply_lifecycle_rules(vec![rule("r", every(600))]);
        tokio::time::advance(std::time::Duration::from_secs(300)).await;
        scheduler.apply_lifecycle_rules(vec![rule("r", every(600))]);
        assert_eq!(
            scheduler.lifecycle_rule_next_run_at("r"),
            Some(base() + chrono::Duration::seconds(600))
        );
        scheduler.apply_lifecycle_rules(vec![rule("r", every(120))]);
        assert_eq!(
            scheduler.lifecycle_rule_next_run_at("r"),
            Some(base() + chrono::Duration::seconds(300 + 120))
        );
    }

    #[test]
    fn a_rule_fire_never_overlaps_itself() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::System);
        let first = scheduler
            .begin_lifecycle_rule_fire("r")
            .expect("first fire");
        assert!(scheduler.begin_lifecycle_rule_fire("r").is_none());
        assert!(scheduler.begin_lifecycle_rule_fire("other").is_some());
        drop(first);
        assert!(scheduler.begin_lifecycle_rule_fire("r").is_some());
    }

    fn rule_last_ran(
        id: &str,
        schedule: ScriptSchedule,
        seconds_ago: i64,
    ) -> ScheduledLifecycleRule {
        ScheduledLifecycleRule {
            last_run_at: Some(base() - chrono::Duration::seconds(seconds_ago)),
            ..rule(id, schedule)
        }
    }

    #[tokio::test(start_paused = true)]
    async fn after_a_restart_a_rule_keeps_the_cadence_of_its_last_run() {
        // The process starts at base(); the rule last ran 200 s before.
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        scheduler.apply_lifecycle_rules(vec![
            rule_last_ran("ran", every(600), 200),
            rule("never", every(600)),
        ]);
        assert_eq!(
            scheduler.lifecycle_rule_next_run_at("ran"),
            Some(base() + chrono::Duration::seconds(400)),
            "a restart neither postpones nor re-anchors the cadence"
        );
        assert_eq!(
            scheduler.lifecycle_rule_next_run_at("never"),
            Some(base() + chrono::Duration::seconds(600))
        );
        assert!(
            scheduler
                .take_due(base() + chrono::Duration::seconds(399))
                .is_empty()
        );
        let fired = scheduler.take_due(base() + chrono::Duration::seconds(400));
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].script_id, "ran");
        assert_eq!(fired[0].trigger_source, JobTriggerSource::ScheduledInterval);
    }

    #[tokio::test(start_paused = true)]
    async fn a_rule_overdue_at_restart_fires_once_after_its_own_stable_stagger() {
        let start = base() + CUSTOM_JOB_STARTUP_DELAY;
        let jitter = lifecycle_rule_jitter("late");
        assert_eq!(jitter, lifecycle_rule_jitter("late"), "same on every start");
        assert!(jitter < chrono::Duration::seconds(LIFECYCLE_RULE_OVERDUE_JITTER_SECONDS as i64));
        let catch_up = start + jitter;

        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        // Overdue by far more than one interval: one catch-up, not a burst.
        scheduler.apply_lifecycle_rules(vec![rule_last_ran("late", every(600), 5000)]);
        assert_eq!(scheduler.lifecycle_rule_next_run_at("late"), Some(catch_up));
        assert!(
            scheduler
                .take_due(catch_up - chrono::Duration::seconds(1))
                .is_empty(),
            "nothing fires the moment the process starts"
        );
        let fired = scheduler.take_due(catch_up);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].trigger_source, JobTriggerSource::ScheduledStartup);
        let next = scheduler
            .lifecycle_rule_next_run_at("late")
            .expect("the cadence continues");
        assert!(
            next > catch_up,
            "the regular fire never doubles the catch-up"
        );
        assert!(next <= catch_up + chrono::Duration::seconds(600));
    }

    #[tokio::test(start_paused = true)]
    async fn an_interrupted_sequence_resumes_without_waiting_a_full_interval() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        scheduler.apply_lifecycle_rules(vec![
            ScheduledLifecycleRule {
                in_flight: true,
                ..rule_last_ran("busy", every(86_400), 60)
            },
            ScheduledLifecycleRule {
                in_flight: true,
                ..rule("manual", ScriptSchedule::Manual)
            },
        ]);
        let catch_up = base() + CUSTOM_JOB_STARTUP_DELAY + lifecycle_rule_jitter("busy");
        assert_eq!(scheduler.lifecycle_rule_next_run_at("busy"), Some(catch_up));
        assert_eq!(
            scheduler.lifecycle_rule_next_run_at("manual"),
            None,
            "a manual rule still never runs by itself"
        );
        let fired = scheduler.take_due(catch_up);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].script_id, "busy");
        assert_eq!(
            scheduler.lifecycle_rule_next_run_at("busy"),
            Some(base() - chrono::Duration::seconds(60) + chrono::Duration::seconds(86_400))
        );
    }

    /// Scripts fail to load; rules load fine.
    struct ScriptOutageSource;

    #[async_trait]
    impl CustomJobSource for ScriptOutageSource {
        async fn load_scheduled_scripts(&self) -> AppResult<Vec<PostProcessingScript>> {
            Err(crate::AppError::Repository("fixture outage".to_string()))
        }
        async fn load_scheduled_lifecycle_rules(&self) -> AppResult<Vec<ScheduledLifecycleRule>> {
            Ok(vec![rule("r", every(120))])
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_script_load_still_applies_the_rule_schedules() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        scheduler.apply_lifecycle_rules(vec![rule("r", every(600)), rule("gone", every(600))]);
        assert!(scheduler.reload_from(&ScriptOutageSource).await.is_err());
        assert_eq!(
            scheduler.lifecycle_rule_next_run_at("r"),
            Some(base() + chrono::Duration::seconds(120)),
            "the rule edit applies although scripts failed"
        );
        assert_eq!(scheduler.lifecycle_rule_next_run_at("gone"), None);
        assert!(
            scheduler.stale.load(Ordering::SeqCst),
            "the failed half is retried"
        );
    }

    #[derive(Default)]
    struct CountingSource {
        scripts: Mutex<Vec<PostProcessingScript>>,
        loads: AtomicUsize,
        /// Fail this many loads before succeeding.
        failures: AtomicUsize,
        /// Tokio instants of every load.
        load_times: Mutex<Vec<tokio::time::Instant>>,
        /// Signalled after every load.
        loaded: tokio::sync::Notify,
    }

    #[async_trait]
    impl CustomJobSource for CountingSource {
        async fn load_scheduled_scripts(&self) -> AppResult<Vec<PostProcessingScript>> {
            self.loads.fetch_add(1, Ordering::SeqCst);
            self.load_times
                .lock()
                .unwrap()
                .push(tokio::time::Instant::now());
            let failed = self
                .failures
                .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                    left.checked_sub(1)
                })
                .is_ok();
            self.loaded.notify_one();
            if failed {
                return Err(crate::AppError::Repository("fixture outage".to_string()));
            }
            Ok(self.scripts.lock().unwrap().clone())
        }
    }

    /// Answers its first load with `first` only once released, then every
    /// later load with `later`.
    struct GatedSource {
        first: Vec<PostProcessingScript>,
        later: Vec<PostProcessingScript>,
        loads: AtomicUsize,
        entered: tokio::sync::Notify,
        release: tokio::sync::Notify,
    }

    #[async_trait]
    impl CustomJobSource for GatedSource {
        async fn load_scheduled_scripts(&self) -> AppResult<Vec<PostProcessingScript>> {
            if self.loads.fetch_add(1, Ordering::SeqCst) == 0 {
                self.entered.notify_one();
                self.release.notified().await;
                return Ok(self.first.clone());
            }
            Ok(self.later.clone())
        }
    }

    const WAIT_BOUND: std::time::Duration = std::time::Duration::from_secs(24 * 3600);

    fn jumpable_clock() -> (SchedulerClock, &'static std::sync::atomic::AtomicI64) {
        let jump_seconds = Box::leak(Box::new(std::sync::atomic::AtomicI64::new(0)));
        (
            SchedulerClock::Jumpable {
                base_utc: base(),
                base_instant: tokio::time::Instant::now(),
                jump_seconds,
            },
            jump_seconds,
        )
    }

    #[tokio::test(start_paused = true)]
    async fn a_wall_clock_jump_past_the_deadline_fires_once_at_the_next_sleep_cap() {
        let (clock, jump_seconds) = jumpable_clock();
        let scheduler = CustomJobScheduler::new(clock);
        let source = Arc::new(CountingSource::default());
        *source.scripts.lock().unwrap() = vec![script("a", every(7200))];
        let (mut fires, token, handle) = spawn_worker(&scheduler, source.clone());
        settle().await;
        assert_eq!(
            scheduler.next_run_at("a"),
            Some(base() + chrono::Duration::seconds(7200))
        );

        // The host sleeps through the deadline: wall time moves on while the
        // monotonic clock does not.
        jump_seconds.store(7200, Ordering::SeqCst);

        let (at, due) = next_fire_event(&mut fires).await;
        let cap = CUSTOM_JOB_MAX_SLEEP.as_secs() as i64;
        assert_eq!(due.script_id, "a");
        assert_eq!(at, base() + chrono::Duration::seconds(cap + 7200));
        settle().await;
        assert!(fires.try_recv().is_err(), "the missed fire runs once");
        assert_eq!(
            scheduler.next_run_at("a"),
            Some(base() + chrono::Duration::seconds(2 * 7200)),
            "the next fire is the next occurrence after the late one"
        );

        token.cancel();
        handle.await.expect("worker exits");
    }

    #[tokio::test(start_paused = true)]
    async fn a_sleep_cap_with_an_unchanged_wall_clock_only_re_arms() {
        let (clock, _) = jumpable_clock();
        let scheduler = CustomJobScheduler::new(clock);
        let source = Arc::new(CountingSource::default());
        *source.scripts.lock().unwrap() = vec![script("a", every(7200))];
        let (mut fires, token, handle) = spawn_worker(&scheduler, source.clone());
        settle().await;
        let next = scheduler.next_run_at("a");
        let wakes = scheduler.wake_count();

        tokio::time::advance(CUSTOM_JOB_MAX_SLEEP).await;
        settle().await;

        assert_eq!(scheduler.wake_count(), wakes + 1, "one re-arm at the cap");
        assert!(fires.try_recv().is_err(), "nothing is due at the cap");
        assert_eq!(scheduler.next_run_at("a"), next);
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);

        token.cancel();
        handle.await.expect("worker exits");
    }

    #[tokio::test(start_paused = true)]
    async fn a_reload_during_the_startup_load_is_applied_after_it() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let source = Arc::new(GatedSource {
            first: vec![script("stale", every(600))],
            later: vec![script("fresh", every(600))],
            loads: AtomicUsize::new(0),
            entered: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        let (tx, _fires) = tokio::sync::mpsc::unbounded_channel();
        let dispatcher = RecordingDispatcher {
            fires: tx,
            clock: scheduler.clock(),
        };
        let token = tokio_util::sync::CancellationToken::new();
        let worker = tokio::spawn({
            let scheduler = scheduler.clone();
            let source = source.clone();
            let token = token.clone();
            async move {
                run_custom_job_scheduler(scheduler, source.as_ref(), &dispatcher, token).await;
            }
        });
        tokio::time::timeout(WAIT_BOUND, source.entered.notified())
            .await
            .expect("the worker starts its load");

        // A configuration change reloads while the startup read is in flight.
        let reload = tokio::spawn({
            let scheduler = scheduler.clone();
            let source = source.clone();
            async move { scheduler.reload_from(source.as_ref()).await }
        });
        source.release.notify_one();
        tokio::time::timeout(WAIT_BOUND, reload)
            .await
            .expect("the reload finishes")
            .expect("reload task")
            .expect("reload succeeds");

        assert!(scheduler.next_run_at("fresh").is_some());
        assert_eq!(
            scheduler.next_run_at("stale"),
            None,
            "the older startup read never lands over the reload"
        );

        token.cancel();
        worker.await.expect("worker exits");
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_reload_is_retried_by_the_worker() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let source = Arc::new(CountingSource::default());
        *source.scripts.lock().unwrap() = vec![script("a", every(3600))];
        let (_fires, token, handle) = spawn_worker(&scheduler, source.clone());
        tokio::time::timeout(WAIT_BOUND, source.loaded.notified())
            .await
            .expect("the startup load");
        settle().await;
        assert!(scheduler.next_run_at("a").is_some());

        *source.scripts.lock().unwrap() = vec![script("b", every(3600))];
        source.failures.store(1, Ordering::SeqCst);
        assert!(scheduler.reload_from(source.as_ref()).await.is_err());
        assert_eq!(scheduler.next_run_at("b"), None);

        // The failed reload consumed the outage; the worker's retry loads.
        tokio::time::timeout(WAIT_BOUND, source.loaded.notified())
            .await
            .expect("the failed reload's own load");
        tokio::time::timeout(WAIT_BOUND, source.loaded.notified())
            .await
            .expect("the worker retries the reload");
        settle().await;
        assert!(scheduler.next_run_at("b").is_some());
        assert_eq!(scheduler.next_run_at("a"), None);
        assert_eq!(source.loads.load(Ordering::SeqCst), 3);

        token.cancel();
        handle.await.expect("worker exits");
    }

    struct RecordingDispatcher {
        fires: tokio::sync::mpsc::UnboundedSender<(DateTime<Utc>, DueCustomJob)>,
        clock: SchedulerClock,
    }

    #[async_trait]
    impl CustomJobDispatcher for RecordingDispatcher {
        async fn dispatch(&self, due: DueCustomJob) {
            let _ = self.fires.send((self.clock.now(), due));
        }
    }

    type WorkerHandles = (
        tokio::sync::mpsc::UnboundedReceiver<(DateTime<Utc>, DueCustomJob)>,
        tokio_util::sync::CancellationToken,
        tokio::task::JoinHandle<()>,
    );

    /// Spawn the worker over `source`; returns its fire stream and handles.
    fn spawn_worker(scheduler: &CustomJobScheduler, source: Arc<CountingSource>) -> WorkerHandles {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let token = tokio_util::sync::CancellationToken::new();
        let dispatcher = RecordingDispatcher {
            fires: tx,
            clock: scheduler.clock(),
        };
        let worker_scheduler = scheduler.clone();
        let worker_token = token.clone();
        let handle = tokio::spawn(async move {
            run_custom_job_scheduler(worker_scheduler, source.as_ref(), &dispatcher, worker_token)
                .await;
        });
        (rx, token, handle)
    }

    /// Bounded wait for the next fire; a missed fire fails instead of hanging.
    async fn next_fire_event(
        rx: &mut tokio::sync::mpsc::UnboundedReceiver<(DateTime<Utc>, DueCustomJob)>,
    ) -> (DateTime<Utc>, DueCustomJob) {
        tokio::time::timeout(std::time::Duration::from_secs(24 * 3600), rx.recv())
            .await
            .expect("a fire within the bound")
            .expect("worker alive")
    }

    #[tokio::test(start_paused = true)]
    async fn the_worker_fires_an_interval_at_its_instants_and_reloads_after_a_toggle() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let source = Arc::new(CountingSource::default());
        *source.scripts.lock().unwrap() = vec![script("a", every(600))];
        let (mut fires, token, handle) = spawn_worker(&scheduler, source.clone());

        let (at, due) = next_fire_event(&mut fires).await;
        assert_eq!(at, base() + chrono::Duration::seconds(600));
        assert_eq!(due.script_id, "a");
        let (at, _) = next_fire_event(&mut fires).await;
        assert_eq!(at, base() + chrono::Duration::seconds(1200));
        assert_eq!(
            source.loads.load(Ordering::SeqCst),
            1,
            "fires never re-list the scripts"
        );

        // Toggling the script off is a configuration change: the change path
        // reloads the set and the worker re-arms with no deadline.
        let mut disabled = script("a", every(600));
        disabled.enabled = false;
        scheduler.apply(vec![disabled]);
        assert_eq!(scheduler.next_run_at("a"), None);
        tokio::time::advance(std::time::Duration::from_secs(3600)).await;
        assert!(fires.try_recv().is_err(), "a disabled script never fires");

        // Toggling it back on anchors at the reload.
        let reenabled_at = scheduler.clock().now();
        scheduler.apply(vec![script("a", every(600))]);
        let (at, _) = next_fire_event(&mut fires).await;
        assert_eq!(at, reenabled_at + chrono::Duration::seconds(600));

        token.cancel();
        handle.await.expect("worker exits");
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn the_worker_loads_once_and_does_nothing_until_a_fire() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let source = Arc::new(CountingSource::default());
        *source.scripts.lock().unwrap() = vec![script("a", every(3600))];
        let (mut fires, token, handle) = spawn_worker(&scheduler, source.clone());

        settle().await;
        let wakes = scheduler.wake_count();
        let tasks = alive_tasks();
        // Up to the deadline in sleep-cap steps, then to just before it.
        for _ in 0..3 {
            tokio::time::advance(CUSTOM_JOB_MAX_SLEEP).await;
            settle().await;
        }
        tokio::time::advance(std::time::Duration::from_secs(3599) - 3 * CUSTOM_JOB_MAX_SLEEP).await;
        settle().await;
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);
        assert_eq!(
            scheduler.wake_count(),
            wakes + 3,
            "before the deadline, only the re-arms at each sleep cap"
        );
        assert_eq!(alive_tasks(), tasks, "still the one worker task");
        assert!(
            fires.try_recv().is_err(),
            "nothing fires before the deadline"
        );

        let (at, _) = next_fire_event(&mut fires).await;
        assert_eq!(at, base() + chrono::Duration::seconds(3600));
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);

        token.cancel();
        handle.await.expect("worker exits");
    }

    #[tokio::test(start_paused = true)]
    async fn the_badge_rollover_fires_once_at_each_local_midnight() {
        use crate::lifecycle_rules::poster_badges::next_lifecycle_badge_rollover;

        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let source = Arc::new(CountingSource::default());
        assert_eq!(scheduler.earliest_deadline(), None, "off until enabled");
        scheduler.enable_lifecycle_badge_rollover();
        let first = next_lifecycle_badge_rollover(base());
        assert_eq!(scheduler.earliest_deadline(), Some(first));
        let (mut fires, token, handle) = spawn_worker(&scheduler, source.clone());
        // A day apart, so the bound is two days.
        let next_rollover = async |fires: &mut tokio::sync::mpsc::UnboundedReceiver<_>| {
            tokio::time::timeout(std::time::Duration::from_secs(48 * 3600), fires.recv())
                .await
                .expect("a rollover within the bound")
                .expect("worker alive")
        };

        let (at, due) = next_rollover(&mut fires).await;
        assert_eq!(at, first);
        assert_eq!(due.target, CustomJobTarget::LifecycleBadgeRollover);
        assert!(due.script_id.is_empty());
        let second = next_lifecycle_badge_rollover(first);
        assert_eq!(scheduler.armed_deadline(), Some(second));
        let (at, due) = next_rollover(&mut fires).await;
        assert_eq!(at, second);
        assert_eq!(due.target, CustomJobTarget::LifecycleBadgeRollover);
        assert!(fires.try_recv().is_err(), "one fire per midnight");
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);

        token.cancel();
        handle.await.expect("worker exits");
    }

    #[test]
    fn a_missed_rollover_fires_once_and_the_next_is_after_now() {
        use crate::lifecycle_rules::poster_badges::next_lifecycle_badge_rollover;

        let scheduler = CustomJobScheduler::new(SchedulerClock::System);
        scheduler.lock().badge_rollover = Some(base());
        // The host slept through three midnights.
        let now = base() + chrono::Duration::days(3) + chrono::Duration::hours(1);
        let due = scheduler.take_due(now);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].target, CustomJobTarget::LifecycleBadgeRollover);
        assert_eq!(
            scheduler.earliest_deadline(),
            Some(next_lifecycle_badge_rollover(now))
        );
        assert!(scheduler.take_due(now).is_empty());
    }

    /// Let every ready task run until it blocks on a timer or a channel.
    async fn settle() {
        for _ in 0..16 {
            tokio::task::yield_now().await;
        }
    }

    fn alive_tasks() -> usize {
        tokio::runtime::Handle::current()
            .metrics()
            .num_alive_tasks()
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_initial_load_is_retried_with_backoff_then_schedules() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let source = Arc::new(CountingSource::default());
        *source.scripts.lock().unwrap() = vec![script("a", every(600))];
        source.failures.store(5, Ordering::SeqCst);
        let started = tokio::time::Instant::now();
        let (mut fires, token, handle) = spawn_worker(&scheduler, source.clone());

        let (at, due) = next_fire_event(&mut fires).await;
        assert_eq!(due.script_id, "a");
        assert_eq!(
            source.loads.load(Ordering::SeqCst),
            6,
            "five failures, then one load"
        );
        let offsets = source
            .load_times
            .lock()
            .unwrap()
            .iter()
            .map(|at| at.duration_since(started).as_secs())
            .collect::<Vec<_>>();
        // 5 s doubling, capped at 60 s.
        assert_eq!(offsets, vec![0, 5, 15, 35, 75, 135]);
        // The interval anchors on the successful load.
        assert_eq!(at, base() + chrono::Duration::seconds(135 + 600));

        // Loaded: the idle loop reads the store no more.
        settle().await;
        let wakes = scheduler.wake_count();
        tokio::time::advance(std::time::Duration::from_secs(599)).await;
        settle().await;
        assert_eq!(scheduler.wake_count(), wakes);
        assert_eq!(source.loads.load(Ordering::SeqCst), 6);

        token.cancel();
        handle.await.expect("worker exits");
    }

    #[tokio::test(start_paused = true)]
    async fn a_failing_initial_load_stops_retrying_on_shutdown() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let source = Arc::new(CountingSource::default());
        source.failures.store(usize::MAX, Ordering::SeqCst);
        let (_fires, token, handle) = spawn_worker(&scheduler, source.clone());
        settle().await;
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);
        token.cancel();
        tokio::time::timeout(std::time::Duration::from_secs(1), handle)
            .await
            .expect("worker exits while waiting to retry")
            .expect("worker task");
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn one_task_and_one_timer_serve_every_script() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let source = Arc::new(CountingSource::default());
        *source.scripts.lock().unwrap() = vec![
            script("a", every(300)),
            script("b", every(500)),
            script("c", every(700)),
        ];
        let tasks_before = tokio::runtime::Handle::current()
            .metrics()
            .num_alive_tasks();
        let (mut fires, token, handle) = spawn_worker(&scheduler, source.clone());

        let seconds = |n: i64| base() + chrono::Duration::seconds(n);
        let expected = [
            (300, "a"),
            (500, "b"),
            (600, "a"),
            (700, "c"),
            (900, "a"),
            (1000, "b"),
        ];
        for (at_seconds, id) in expected {
            let (at, due) = next_fire_event(&mut fires).await;
            assert_eq!((at, due.script_id.as_str()), (seconds(at_seconds), id));
            // One worker task, whatever the number of scripts.
            assert_eq!(
                tokio::runtime::Handle::current()
                    .metrics()
                    .num_alive_tasks(),
                tasks_before + 1
            );
            // Let the worker re-arm, then check its single timer targets the
            // earliest pending fire across all three scripts.
            tokio::task::yield_now().await;
            assert_eq!(scheduler.armed_deadline(), scheduler.earliest_deadline());
        }
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);

        token.cancel();
        handle.await.expect("worker exits");
        assert_eq!(scheduler.armed_deadline(), None);
    }

    #[tokio::test(start_paused = true)]
    async fn with_nothing_scheduled_the_worker_stays_parked() {
        let scheduler = CustomJobScheduler::new(SchedulerClock::tokio_at(base()));
        let source = Arc::new(CountingSource::default());
        *source.scripts.lock().unwrap() = vec![script("m", ScriptSchedule::Manual)];
        let tasks_before = alive_tasks();
        let (mut fires, token, handle) = spawn_worker(&scheduler, source.clone());

        settle().await;
        let wakes = scheduler.wake_count();
        // A paused clock auto-advances only to a pending timer; a parked
        // worker has none, so a year passes with no wake and no store call.
        tokio::time::advance(std::time::Duration::from_secs(365 * 24 * 3600)).await;
        settle().await;
        assert_eq!(scheduler.wake_count(), wakes, "a parked worker never wakes");
        assert_eq!(alive_tasks(), tasks_before + 1, "one worker task");
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);
        assert!(fires.try_recv().is_err());
        assert_eq!(scheduler.earliest_deadline(), None);
        assert_eq!(scheduler.armed_deadline(), None, "no timer while parked");

        token.cancel();
        handle.await.expect("worker exits");
        assert_eq!(source.loads.load(Ordering::SeqCst), 1);
    }
}
