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
//! A tick where nobody moved further writes nothing.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use chrono::Utc;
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

/// The enabled rules that read a progress fact, kept between ticks.
#[derive(Clone, Debug, Default)]
pub(crate) struct LifecycleProgressRuleCache {
    kept: Arc<Mutex<Option<(Instant, Arc<Vec<String>>)>>>,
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
    /// Of those, the titles evaluated (a disabled facet's are not).
    pub titles_evaluated: usize,
    /// Rules evaluated for those titles.
    pub rules_evaluated: usize,
}

impl AppUseCase {
    /// The enabled rules whose source reads a progress fact, from the kept
    /// answer while it is fresh. A rule whose facts cannot be read is left
    /// out: the engine refuses to run it anyway.
    pub(crate) async fn lifecycle_progress_rule_ids(&self) -> Arc<Vec<String>> {
        let cache = &self.runtime.integrations.lifecycle_progress_rules;
        if let Some(ids) = cache.fresh() {
            return ids;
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
                return Arc::new(Vec::new());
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
        ids
    }

    /// One tick of the playback watcher. See the module docs.
    pub(crate) async fn run_lifecycle_playback_watch_tick(&self) -> LifecyclePlaybackWatchTick {
        let mut tick = LifecyclePlaybackWatchTick::default();
        let rule_ids = self.lifecycle_progress_rule_ids().await;
        tick.progress_rules = rule_ids.len();
        if rule_ids.is_empty() {
            return tick;
        }

        // One probe, shared with the executor's playback hold.
        let picture = self.lifecycle_playback_picture().await;
        tick.probed = true;
        if picture.sightings.is_empty() {
            return tick;
        }
        let context = match self.lifecycle_watch_context().await {
            Ok(context) => context,
            Err(error) => {
                warn!(error = %error, "lifecycle playback watch: could not read the watch links");
                return tick;
            }
        };
        let sightings: Vec<LiveReachSighting> = picture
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
            .collect();
        tick.sightings = sightings.len();
        let advanced = self
            .runtime
            .integrations
            .lifecycle_live_reach
            .record(&sightings, Utc::now());
        tick.titles_advanced = advanced.len();
        if advanced.is_empty() {
            return tick;
        }

        let titles = match self.lifecycle_watch_titles(&advanced).await {
            Ok(titles) => titles,
            Err(error) => {
                warn!(error = %error, "lifecycle playback watch: could not read the titles");
                return tick;
            }
        };
        tick.titles_evaluated = titles.len();
        if titles.is_empty() {
            return tick;
        }
        for rule_set_id in rule_ids.iter() {
            if self.restore_coordinator().shutdown_workers.is_cancelled() {
                break;
            }
            // A rule already running is left to that run; it reads the same
            // live reach.
            let Some(_claim) = self.claim_lifecycle_rule_run(rule_set_id) else {
                continue;
            };
            match self
                .evaluate_lifecycle_rule_for_titles(rule_set_id, &titles)
                .await
            {
                Ok(report) => tick.rules_evaluated += report.rules_evaluated,
                Err(error) => {
                    warn!(
                        rule_set_id = rule_set_id.as_str(),
                        error = %error,
                        "lifecycle playback watch: evaluation failed"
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
    /// the instance. One read of each.
    async fn lifecycle_watch_titles(
        &self,
        title_ids: &BTreeSet<String>,
    ) -> crate::AppResult<Vec<scryer_domain::Title>> {
        let disabled = self.disabled_facets().await?;
        let ids = title_ids.iter().cloned().collect::<Vec<_>>();
        let mut titles = self.services.catalog.titles.get_by_ids(&ids).await?;
        titles.retain(|title| !disabled.contains(&title.facet));
        titles.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(titles)
    }
}

/// The watcher's loop: one tick every
/// [`LIFECYCLE_PLAYBACK_WATCH_INTERVAL_SECONDS`] until `token` is cancelled.
/// It runs as a runtime task, not a job, so a quiet tick records no run.
pub async fn run_lifecycle_playback_watcher(app: AppUseCase, token: CancellationToken) {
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
