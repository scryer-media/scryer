//! How far each linked user has got through a series right now, from the
//! episodes media servers report them playing.
//!
//! A stored watch signal records an episode once it has been played. A
//! session playing an episode says more, sooner: the user has reached it.
//! The playback watcher writes what it sees here, and the progress facts read
//! it as reach: an episode being played counts toward how far a user has got
//! and when they last watched, never toward how many episodes they watched.
//!
//! Kept in memory only and never persisted. An entry for a connection is
//! dropped once that connection's next watch-signal sweep completes cleanly,
//! since the sweep's own record then answers, and any entry is dropped a day
//! after it was last seen whatever happens.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Duration, Utc};

/// How long a sighting counts after it was last seen.
pub const LIVE_REACH_MAX_AGE_HOURS: i64 = 24;

/// A season and episode number, ordered as a show is watched.
pub type LiveReachPlace = (i64, i64);

/// One episode a linked user was seen playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveReachPoint {
    pub place: LiveReachPlace,
    /// The last time it was seen playing.
    pub seen_at: DateTime<Utc>,
}

/// One session placed on a series episode and a linked Scryer user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveReachSighting {
    pub connection_id: String,
    pub title_id: String,
    pub user_id: String,
    pub place: LiveReachPlace,
}

/// Each title's furthest point per user: title id, then Scryer user id.
pub type LiveReachByTitle = HashMap<String, HashMap<String, LiveReachPoint>>;

/// Furthest point by title and user, then by connection.
type ReachEntries = HashMap<(String, String), HashMap<String, LiveReachPoint>>;

/// The live reach the watcher keeps. Cloning shares the same map.
#[derive(Clone, Debug, Default)]
pub struct LifecycleLiveReach {
    entries: Arc<Mutex<ReachEntries>>,
}

impl LifecycleLiveReach {
    /// Folds one probe's sightings in at `now` and returns the titles where
    /// some user's furthest point moved past anything already kept for them.
    /// Seeing the same episode again only refreshes when it was seen.
    pub(crate) fn record(
        &self,
        sightings: &[LiveReachSighting],
        now: DateTime<Utc>,
    ) -> BTreeSet<String> {
        let mut entries = self.entries.lock().expect("live reach lock");
        expire(&mut entries, now);
        let mut increased = BTreeSet::new();
        for sighting in sightings {
            let by_connection = entries
                .entry((sighting.title_id.clone(), sighting.user_id.clone()))
                .or_default();
            let before = by_connection.values().map(|point| point.place).max();
            let point = LiveReachPoint {
                place: sighting.place,
                seen_at: now,
            };
            by_connection
                .entry(sighting.connection_id.clone())
                .and_modify(|kept| {
                    if sighting.place >= kept.place {
                        *kept = point;
                    }
                })
                .or_insert(point);
            if before.is_none_or(|before| sighting.place > before) {
                increased.insert(sighting.title_id.clone());
            }
        }
        increased
    }

    /// Drops what `connection_id` was seen playing before `before`: its sweep
    /// that started then has read its plays since.
    pub(crate) fn clear_connection_seen_before(&self, connection_id: &str, before: DateTime<Utc>) {
        let mut entries = self.entries.lock().expect("live reach lock");
        for by_connection in entries.values_mut() {
            by_connection
                .retain(|connection, point| connection != connection_id || point.seen_at >= before);
        }
        entries.retain(|_, by_connection| !by_connection.is_empty());
    }

    /// The titles anyone has live reach in, as of `now`, over every
    /// connection.
    pub(crate) fn titles_with_reach(&self, now: DateTime<Utc>) -> HashSet<String> {
        let mut entries = self.entries.lock().expect("live reach lock");
        expire(&mut entries, now);
        entries.keys().map(|(title, _)| title.clone()).collect()
    }

    /// Each title's furthest point per user, over `connection_ids`, as of
    /// `now`.
    pub(crate) fn snapshot(
        &self,
        connection_ids: &HashSet<String>,
        now: DateTime<Utc>,
    ) -> LiveReachByTitle {
        let mut entries = self.entries.lock().expect("live reach lock");
        expire(&mut entries, now);
        let mut by_title = LiveReachByTitle::new();
        for ((title, user), by_connection) in entries.iter() {
            let furthest = by_connection
                .iter()
                .filter(|(connection, _)| connection_ids.contains(*connection))
                .map(|(_, point)| *point)
                .max_by_key(|point| (point.place, point.seen_at));
            if let Some(point) = furthest {
                by_title
                    .entry(title.clone())
                    .or_default()
                    .insert(user.clone(), point);
            }
        }
        by_title
    }
}

fn expire(entries: &mut ReachEntries, now: DateTime<Utc>) {
    let oldest = now - Duration::hours(LIVE_REACH_MAX_AGE_HOURS);
    for by_connection in entries.values_mut() {
        by_connection.retain(|_, point| point.seen_at > oldest);
    }
    entries.retain(|_, by_connection| !by_connection.is_empty());
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;

    fn sighting(
        connection: &str,
        title: &str,
        user: &str,
        place: LiveReachPlace,
    ) -> LiveReachSighting {
        LiveReachSighting {
            connection_id: connection.to_string(),
            title_id: title.to_string(),
            user_id: user.to_string(),
            place,
        }
    }

    fn connections(ids: &[&str]) -> HashSet<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn only_a_move_past_the_kept_point_counts_as_an_increase() {
        let reach = LifecycleLiveReach::default();
        let now = Utc::now();
        assert_eq!(
            reach.record(&[sighting("jf", "t", "alice", (1, 8))], now),
            BTreeSet::from(["t".to_string()])
        );
        // The same episode again, or an earlier one, is no increase.
        assert!(
            reach
                .record(&[sighting("jf", "t", "alice", (1, 8))], now)
                .is_empty()
        );
        assert!(
            reach
                .record(&[sighting("plex", "t", "alice", (1, 3))], now)
                .is_empty()
        );
        assert_eq!(
            reach.record(&[sighting("plex", "t", "alice", (1, 9))], now),
            BTreeSet::from(["t".to_string()])
        );
        let snapshot = reach.snapshot(&connections(&["jf", "plex"]), now);
        assert_eq!(snapshot["t"]["alice"].place, (1, 9));
    }

    #[test]
    fn a_clean_sweep_clears_only_its_connection() {
        let reach = LifecycleLiveReach::default();
        let seen = Utc::now();
        reach.record(
            &[
                sighting("jf", "t", "alice", (1, 8)),
                sighting("plex", "u", "bob", (2, 1)),
            ],
            seen,
        );
        reach.clear_connection_seen_before("jf", seen + Duration::seconds(1));
        let snapshot = reach.snapshot(&connections(&["jf", "plex"]), seen);
        assert!(!snapshot.contains_key("t"));
        assert_eq!(snapshot["u"]["bob"].place, (2, 1));
    }

    #[test]
    fn a_sweep_that_started_before_the_sighting_keeps_it() {
        let reach = LifecycleLiveReach::default();
        let seen = Utc::now();
        reach.record(&[sighting("jf", "t", "alice", (1, 8))], seen);
        reach.clear_connection_seen_before("jf", seen - Duration::seconds(1));
        assert!(
            reach
                .snapshot(&connections(&["jf"]), seen)
                .contains_key("t")
        );
    }

    #[test]
    fn a_sighting_expires_a_day_after_it_was_last_seen() {
        let reach = LifecycleLiveReach::default();
        let seen = Utc::now();
        reach.record(&[sighting("jf", "t", "alice", (1, 8))], seen);
        let ids = connections(&["jf"]);
        assert!(
            reach
                .snapshot(
                    &ids,
                    seen + Duration::hours(LIVE_REACH_MAX_AGE_HOURS) - Duration::seconds(1)
                )
                .contains_key("t")
        );
        assert!(
            reach
                .snapshot(&ids, seen + Duration::hours(LIVE_REACH_MAX_AGE_HOURS))
                .is_empty()
        );
        // Once expired, seeing it again is an increase.
        assert_eq!(
            reach.record(
                &[sighting("jf", "t", "alice", (1, 8))],
                seen + Duration::hours(LIVE_REACH_MAX_AGE_HOURS + 1)
            ),
            BTreeSet::from(["t".to_string()])
        );
    }

    #[test]
    fn a_disabled_connection_is_left_out_of_the_snapshot() {
        let reach = LifecycleLiveReach::default();
        let now = Utc::now();
        reach.record(&[sighting("jf", "t", "alice", (1, 8))], now);
        assert!(reach.snapshot(&connections(&["plex"]), now).is_empty());
    }
}
