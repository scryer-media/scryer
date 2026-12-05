//! The playback watcher: acts on watch progress while an episode plays.
//!
//! A stored watch signal records an episode once the next sweep reads it, up
//! to hours after it was played. A rule that fetches the next season as the
//! requester nears the end of this one should not wait for that. The watcher
//! reads what the media servers are playing every
//! [`LIFECYCLE_PLAYBACK_WATCH_INTERVAL_SECONDS`], folds each linked user's
//! episode into the live reach, and for each title where someone moved
//! further, evaluates the rules that read watch progress for that title and
//! runs their due actions, every safety check included.
//!
//! It costs nothing while no enabled rule reads a progress fact: a tick then
//! asks no server and reads nothing beyond its kept answer to that question.
//! A tick where nobody moved further and nothing owed from an earlier tick
//! is due writes nothing.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use tokio::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use super::live_reach::LiveReachSighting;
use crate::AppUseCase;

/// How often the watcher reads what is playing. The rolling-seasons template
/// promises the next season "within about 15 minutes of the requester
/// starting the episode".
pub use crate::jobs::definitions::LIFECYCLE_PLAYBACK_WATCH_INTERVAL_SECONDS;

/// How long the answer to "which enabled rules read watch progress" is kept
/// when no rule change is signalled.
const PROGRESS_RULES_MAX_AGE: Duration = Duration::from_secs(10 * 60);

/// The progress facts the watcher can move. A rule reading none of them has
/// nothing to gain from live reach.
pub const LIFECYCLE_PROGRESS_FACTS: &[&str] = &[
    "season_progress",
    "requester_furthest_season_number",
    "requester_furthest_episode_number",
    "requester_furthest_season_progress_percent",
    "requester_last_watched_season_number",
    "requester_last_watched_episode_number",
    "watch_progress_by_user",
];

type TimedRuleIds = (Instant, Arc<Vec<String>>);

/// The enabled rules that read a progress fact, kept between ticks.
#[derive(Clone, Debug, Default)]
pub(crate) struct LifecycleProgressRuleCache {
    kept: Arc<Mutex<Option<TimedRuleIds>>>,
}

impl LifecycleProgressRuleCache {
    /// Forget the kept answer; the next tick reads the rules again.
    pub(crate) fn invalidate(&self) {
        *self.kept.lock().expect("progress rule cache lock") = None;
    }

    fn fresh(&self) -> Option<Arc<Vec<String>>> {
        self.kept
            .lock()
            .expect("progress rule cache lock")
            .as_ref()
            .filter(|(read_at, _)| read_at.elapsed() < PROGRESS_RULES_MAX_AGE)
            .map(|(_, ids)| ids.clone())
    }

    fn keep(&self, ids: Arc<Vec<String>>) {
        *self.kept.lock().expect("progress rule cache lock") = Some((Instant::now(), ids));
    }
}

/// The first wait before an owed evaluation that failed is tried again. Each
/// further failure doubles it, up to [`PLAYBACK_RETRY_MAX_DELAY`].
pub(crate) const PLAYBACK_RETRY_FIRST_DELAY: chrono::TimeDelta = chrono::TimeDelta::hours(1);

/// The longest wait between attempts at an owed evaluation that keeps failing.
pub(crate) const PLAYBACK_RETRY_MAX_DELAY: chrono::TimeDelta = chrono::TimeDelta::hours(4);

/// How an owed (rule, title) evaluation has fared so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct OwedAttempts {
    /// Failed attempts in a row.
    failures: u32,
    /// Not tried again before this time; `None` while nothing has failed.
    next_attempt_at: Option<DateTime<Utc>>,
}

impl OwedAttempts {
    fn due(&self, now: DateTime<Utc>) -> bool {
        self.next_attempt_at.is_none_or(|at| at <= now)
    }

    fn failed(&mut self, now: DateTime<Utc>) {
        self.failures = self.failures.saturating_add(1);
        let doublings = self.failures.saturating_sub(1).min(16);
        let delay = PLAYBACK_RETRY_FIRST_DELAY
            .checked_mul(1_i32 << doublings)
            .unwrap_or(PLAYBACK_RETRY_MAX_DELAY)
            .min(PLAYBACK_RETRY_MAX_DELAY);
        self.next_attempt_at = Some(now + delay);
    }
}

type OwedByRule = BTreeMap<String, BTreeMap<String, OwedAttempts>>;

/// The (rule, title) evaluations the watcher owes: added when someone's live
/// reach in a title moves further, settled only once that rule's evaluation
/// of that title succeeded. A rule already running or a failed title read
/// leaves them for the next tick. A failed evaluation or a failed subject of
/// that title leaves them owed but backs off: the pair is next tried after
/// [`PLAYBACK_RETRY_FIRST_DELAY`], doubling with each further failure up to
/// [`PLAYBACK_RETRY_MAX_DELAY`]. A new advance in the title does not cut the
/// wait short. Dropped when the rule no longer reads progress, when nobody
/// has live reach in the title any more, or when the title's facet is turned
/// off. Kept in memory only.
#[derive(Clone, Debug, Default)]
pub(crate) struct LifecyclePlaybackPending {
    owed: Arc<Mutex<OwedByRule>>,
}

impl LifecyclePlaybackPending {
    fn lock(&self) -> std::sync::MutexGuard<'_, OwedByRule> {
        self.owed.lock().expect("playback pending lock")
    }

    fn add(&self, rule_ids: &[String], title_ids: &BTreeSet<String>) {
        if title_ids.is_empty() {
            return;
        }
        let mut owed = self.lock();
        for rule_id in rule_ids {
            let titles = owed.entry(rule_id.clone()).or_default();
            for title_id in title_ids {
                titles.entry(title_id.clone()).or_default();
            }
        }
    }

    fn retain_rules(&self, rule_ids: &[String]) {
        self.lock()
            .retain(|rule_id, _| rule_ids.iter().any(|id| id == rule_id));
    }

    fn retain_titles(&self, live: &HashSet<String>) {
        let mut owed = self.lock();
        for titles in owed.values_mut() {
            titles.retain(|title_id, _| live.contains(title_id));
        }
        owed.retain(|_, titles| !titles.is_empty());
    }

    fn forget_titles(&self, title_ids: &BTreeSet<String>) {
        if title_ids.is_empty() {
            return;
        }
        let mut owed = self.lock();
        for titles in owed.values_mut() {
            titles.retain(|title_id, _| !title_ids.contains(title_id));
        }
        owed.retain(|_, titles| !titles.is_empty());
    }

    /// The titles some rule's owed evaluation of is due at `now`.
    fn due_titles(&self, now: DateTime<Utc>) -> BTreeSet<String> {
        self.lock()
            .values()
            .flat_map(|titles| {
                titles
                    .iter()
                    .filter(move |(_, attempts)| attempts.due(now))
                    .map(|(title_id, _)| title_id.clone())
            })
            .collect()
    }

    /// The titles `rule_id`'s owed evaluation of is due at `now`.
    fn due_titles_for(&self, rule_id: &str, now: DateTime<Utc>) -> BTreeSet<String> {
        self.lock()
            .get(rule_id)
            .map(|titles| {
                titles
                    .iter()
                    .filter(|(_, attempts)| attempts.due(now))
                    .map(|(title_id, _)| title_id.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Back off `rule_id`'s owed evaluation of each of `title_ids` after a
    /// failed attempt at `now`.
    fn defer<'a>(
        &self,
        rule_id: &str,
        title_ids: impl Iterator<Item = &'a str>,
        now: DateTime<Utc>,
    ) {
        let mut owed = self.lock();
        if let Some(titles) = owed.get_mut(rule_id) {
            for title_id in title_ids {
                if let Some(attempts) = titles.get_mut(title_id) {
                    attempts.failed(now);
                }
            }
        }
    }

    fn settle<'a>(&self, rule_id: &str, title_ids: impl Iterator<Item = &'a str>) {
        let mut owed = self.lock();
        if let Some(titles) = owed.get_mut(rule_id) {
            for title_id in title_ids {
                titles.remove(title_id);
            }
            if titles.is_empty() {
                owed.remove(rule_id);
            }
        }
    }

    /// Every owed (rule, title) pair, for tests.
    #[cfg(test)]
    pub(crate) fn owed(&self) -> BTreeMap<String, BTreeSet<String>> {
        self.lock()
            .iter()
            .map(|(rule_id, titles)| (rule_id.clone(), titles.keys().cloned().collect()))
            .collect()
    }

    /// When `rule_id`'s owed evaluation of `title_id` is next tried, for
    /// tests: `None` while it is due on the next tick.
    #[cfg(test)]
    pub(crate) fn next_attempt_at(&self, rule_id: &str, title_id: &str) -> Option<DateTime<Utc>> {
        self.lock()
            .get(rule_id)
            .and_then(|titles| titles.get(title_id))
            .and_then(|attempts| attempts.next_attempt_at)
    }
}

/// What one watcher tick did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LifecyclePlaybackWatchTick {
    /// Enabled rules that read a progress fact.
    pub progress_rules: usize,
    /// Whether the media servers were asked what is playing.
    pub probed: bool,
    /// Episode sessions placed on a linked user.
    pub sightings: usize,
    /// Titles where someone's live reach moved further.
    pub titles_advanced: usize,
    /// Titles owed an evaluation that is due: those advanced now and those a
    /// previous tick could not finish, less those backing off after a
    /// failure.
    pub titles_pending: usize,
    /// Of those, the titles evaluated (a disabled facet's are not).
    pub titles_evaluated: usize,
    /// Rules evaluated for those titles.
    pub rules_evaluated: usize,
}

impl AppUseCase {
    /// The enabled rules whose source reads a progress fact, from the kept
    /// answer while it is fresh. A rule whose facts cannot be read is left
    /// out: the engine refuses to run it anyway. `None` when the rules could
    /// not be listed: nothing is known about them then, and nothing is kept.
    pub(crate) async fn lifecycle_progress_rule_ids(&self) -> Option<Arc<Vec<String>>> {
        let cache = &self.runtime.integrations.lifecycle_progress_rules;
        if let Some(ids) = cache.fresh() {
            return Some(ids);
        }
        let rule_sets = match self
            .services
            .customization
            .lifecycle_rule_sets
            .list_rule_sets()
            .await
        {
            Ok(rule_sets) => rule_sets,
            Err(error) => {
                warn!(error = %error, "lifecycle playback watch: could not read the rules");
                return None;
            }
        };
        let mut ids = Vec::new();
        for rule_set in rule_sets
            .into_iter()
            .filter(|rule_set| rule_set.evaluates())
        {
            let Ok(detail) = self.load_lifecycle_rule_detail(rule_set).await else {
                continue;
            };
            let reads_progress = scryer_rules::validation::lifecycle_referenced_facts(
                &detail.revision.rego_source,
                &detail.rule_set.id,
            )
            .is_ok_and(|facts| {
                LIFECYCLE_PROGRESS_FACTS
                    .iter()
                    .any(|fact| facts.contains(*fact))
            });
            if reads_progress {
                ids.push(detail.rule_set.id);
            }
        }
        let ids = Arc::new(ids);
        cache.keep(ids.clone());
        Some(ids)
    }

    /// One tick of the playback watcher. See the module docs.
    pub(crate) async fn run_lifecycle_playback_watch_tick(&self) -> LifecyclePlaybackWatchTick {
        self.run_lifecycle_playback_watch_tick_at(Utc::now()).await
    }

    /// One tick of the playback watcher at `now`.
    pub(crate) async fn run_lifecycle_playback_watch_tick_at(
        &self,
        now: DateTime<Utc>,
    ) -> LifecyclePlaybackWatchTick {
        let mut tick = LifecyclePlaybackWatchTick::default();
        let pending = &self.runtime.integrations.lifecycle_playback_pending;
        // Rules that could not be listed may still read progress: their
        // owed work is kept for a tick that can tell.
        let Some(rule_ids) = self.lifecycle_progress_rule_ids().await else {
            return tick;
        };
        tick.progress_rules = rule_ids.len();
        // Work for a rule that no longer reads progress is not owed.
        pending.retain_rules(&rule_ids);
        if rule_ids.is_empty() {
            return tick;
        }

        // One probe, shared with the executor's playback hold.
        let picture = self.lifecycle_playback_picture().await;
        tick.probed = true;
        let sightings = if picture.sightings.is_empty() {
            Vec::new()
        } else {
            match self.lifecycle_watch_context().await {
                Ok(context) => picture
                    .sightings
                    .iter()
                    .filter(|sighting| {
                        context
                            .enabled_connection_ids
                            .contains(&sighting.connection_id)
                    })
                    .flat_map(|sighting| {
                        context
                            .linked_accounts
                            .get(&(sighting.connection_id.clone(), sighting.account_id.clone()))
                            .into_iter()
                            .flatten()
                            .map(|user_id| LiveReachSighting {
                                connection_id: sighting.connection_id.clone(),
                                title_id: sighting.title_id.clone(),
                                user_id: user_id.clone(),
                                place: sighting.place,
                            })
                    })
                    .collect(),
                Err(error) => {
                    warn!(error = %error, "lifecycle playback watch: could not read the watch links");
                    Vec::new()
                }
            }
        };
        tick.sightings = sightings.len();
        let live_reach = &self.runtime.integrations.lifecycle_live_reach;
        let advanced = live_reach.record(&sightings, now);
        tick.titles_advanced = advanced.len();
        pending.add(&rule_ids, &advanced);
        // A title nobody has live reach in any more has nothing left to act
        // on before the regular pass; it is not retried.
        pending.retain_titles(&live_reach.titles_with_reach(now));
        let owed = pending.due_titles(now);
        tick.titles_pending = owed.len();
        if owed.is_empty() {
            return tick;
        }

        let (titles, skipped) = match self.lifecycle_watch_titles(&owed).await {
            Ok(read) => read,
            Err(error) => {
                warn!(error = %error, "lifecycle playback watch: could not read the titles");
                return tick;
            }
        };
        // A disabled facet's titles are not evaluated, so they are not owed.
        pending.forget_titles(&skipped);
        tick.titles_evaluated = titles.len();
        if titles.is_empty() {
            return tick;
        }
        for rule_set_id in rule_ids.iter() {
            if self.restore_coordinator().shutdown_workers.is_cancelled() {
                break;
            }
            let owed_by_rule = pending.due_titles_for(rule_set_id, now);
            let rule_titles = titles
                .iter()
                .filter(|title| owed_by_rule.contains(&title.id))
                .cloned()
                .collect::<Vec<_>>();
            if rule_titles.is_empty() {
                continue;
            }
            // A rule already running is left to that run, and its titles
            // stay owed: that run may be past them already.
            let Some(_claim) = self.claim_lifecycle_rule_run(rule_set_id) else {
                continue;
            };
            match self
                .evaluate_lifecycle_rule_for_titles(rule_set_id, &rule_titles)
                .await
            {
                Ok(report) => {
                    tick.rules_evaluated += report.rules_evaluated;
                    // A title with a failed subject stays owed and backs
                    // off; the rest of the rule's titles are settled.
                    pending.settle(
                        rule_set_id,
                        rule_titles
                            .iter()
                            .map(|title| title.id.as_str())
                            .filter(|id| !report.failed_title_ids.contains(*id)),
                    );
                    pending.defer(
                        rule_set_id,
                        rule_titles
                            .iter()
                            .map(|title| title.id.as_str())
                            .filter(|id| report.failed_title_ids.contains(*id)),
                        now,
                    );
                }
                Err(error) => {
                    warn!(
                        rule_set_id = rule_set_id.as_str(),
                        error = %error,
                        "lifecycle playback watch: evaluation failed"
                    );
                    pending.defer(
                        rule_set_id,
                        rule_titles.iter().map(|title| title.id.as_str()),
                        now,
                    );
                    continue;
                }
            }
            if self.restore_coordinator().shutdown_workers.is_cancelled() {
                break;
            }
            if let Err(error) = self.run_lifecycle_action_handling(Some(rule_set_id)).await {
                warn!(
                    rule_set_id = rule_set_id.as_str(),
                    error = %error,
                    "lifecycle playback watch: action handling failed"
                );
            }
        }
        info!(
            titles = tick.titles_evaluated,
            rules = tick.rules_evaluated,
            "lifecycle playback watch: acted on live watch progress"
        );
        tick
    }

    /// The titles of `title_ids`, without those of a facet turned off for
    /// the instance, and the ids left out for that reason. One read of each.
    async fn lifecycle_watch_titles(
        &self,
        title_ids: &BTreeSet<String>,
    ) -> crate::AppResult<(Vec<scryer_domain::Title>, BTreeSet<String>)> {
        let disabled = self.disabled_facets().await?;
        let ids = title_ids.iter().cloned().collect::<Vec<_>>();
        let mut titles = self.services.catalog.titles.get_by_ids(&ids).await?;
        let mut skipped = BTreeSet::new();
        titles.retain(|title| {
            let keep = !disabled.contains(&title.facet);
            if !keep {
                skipped.insert(title.id.clone());
            }
            keep
        });
        titles.sort_by(|a, b| a.id.cmp(&b.id));
        Ok((titles, skipped))
    }
}

/// The watcher's loop: one tick every
/// [`LIFECYCLE_PLAYBACK_WATCH_INTERVAL_SECONDS`] until `token` is cancelled.
/// It runs as a runtime task, not a job, so a quiet tick records no run.
pub async fn run_lifecycle_playback_watcher(app: AppUseCase, token: CancellationToken) {
    app.runtime
        .jobs
        .service_tracker
        .register(crate::ServiceKey::LifecyclePlaybackWatch);
    let period = Duration::from_secs(LIFECYCLE_PLAYBACK_WATCH_INTERVAL_SECONDS as u64);
    let mut interval = tokio::time::interval_at(Instant::now() + period, period);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            () = token.cancelled() => break,
            _ = interval.tick() => {}
        }
        // A tick is not cut off part way: it stops between rules once the
        // workers drain, and its action pass keeps the drain's own rules.
        app.run_lifecycle_playback_watch_tick().await;
    }
}
