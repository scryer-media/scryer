//! What a viewer finished, by the ids metadata sources know it under.
//!
//! A play Scryer has no title for keeps only the media server's own item id,
//! so it cannot say which film or show it was. These rows can: a title that
//! left the library, or was never in one, still counts as watched. They stay
//! in the instance; only discovery reads them.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{DateTime, Duration, Utc};
use scryer_domain::MediaServerSignalKind;

use crate::ports::ProviderPlayedItem;

/// How far a row's last sighting may lag. Restating it on every sweep would
/// rewrite a whole watch history that did not change.
const SEEN_REFRESH_DAYS: i64 = 30;
/// Rows no sweep has seen for this long are removed: two years.
pub const WATCHED_IDENTITY_RETENTION_DAYS: i64 = 730;
/// Longer than any id the sources issue.
const MAX_EXTERNAL_ID_LEN: usize = 32;

/// What kind of title was finished. An episode counts for its series.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WatchedMediaKind {
    Movie,
    Series,
}

impl WatchedMediaKind {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "series",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "movie" => Some(Self::Movie),
            "series" => Some(Self::Series),
            _ => None,
        }
    }
}

/// A metadata source whose ids media servers report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WatchedIdentitySource {
    Tmdb,
    Tvdb,
    Imdb,
}

impl WatchedIdentitySource {
    pub const ALL: [Self; 3] = [Self::Tmdb, Self::Tvdb, Self::Imdb];

    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Tmdb => "tmdb",
            Self::Tvdb => "tvdb",
            Self::Imdb => "imdb",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|source| source.as_storage_str() == value)
    }

    /// `value` as this source writes its ids, or `None` when it is not one:
    /// a server may hold anything in the field.
    fn normalized_id(self, value: &str) -> Option<String> {
        let value = value.trim().to_ascii_lowercase();
        if value.len() > MAX_EXTERNAL_ID_LEN {
            return None;
        }
        let digits = match self {
            Self::Tmdb | Self::Tvdb => value.as_str(),
            Self::Imdb => value.strip_prefix("tt")?,
        };
        (digits.bytes().all(|byte| byte.is_ascii_digit())
            && digits.bytes().any(|byte| byte != b'0'))
        .then_some(value)
    }
}

/// One id of a finished movie or series.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WatchedIdentityKey {
    pub kind: WatchedMediaKind,
    pub source: WatchedIdentitySource,
    pub external_id: String,
}

impl WatchedIdentityKey {
    /// The key discovery knows the same title under, e.g. `tmdb:movie:603`.
    pub fn discovery_key(&self) -> String {
        format!(
            "{}:{}:{}",
            self.source.as_storage_str(),
            self.kind.as_storage_str(),
            self.external_id
        )
    }
}

/// What one read says about an id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchedIdentity {
    pub key: WatchedIdentityKey,
    /// 1 for a movie; for a series, how many of its episodes were finished.
    pub finished_items: i64,
    pub last_played_at: Option<DateTime<Utc>>,
}

/// A stored row, without the participant it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredWatchedIdentity {
    pub identity: WatchedIdentity,
    pub scryer_user_id: String,
    pub last_seen_at: DateTime<Utc>,
}

/// What one viewer watched, for discovery: each list newest first and bounded
/// by the caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WatchedDiscoveryIdentities {
    pub movies: Vec<WatchedIdentityKey>,
    /// Series with at least the asked number of finished episodes.
    pub series: Vec<WatchedIdentityKey>,
}

/// Folds one participant's read into a row per id. Only finished movies and
/// episodes count, and an episode the server holds twice counts once.
pub fn watched_identities(items: &[ProviderPlayedItem]) -> Vec<WatchedIdentity> {
    let mut found = BTreeMap::<WatchedIdentityKey, WatchedIdentity>::new();
    let mut counted_episodes = HashSet::<(WatchedIdentityKey, i64, i64)>::new();
    for item in items.iter().filter(|item| item.played) {
        let (kind, ids) = match item.kind {
            MediaServerSignalKind::Movie => (WatchedMediaKind::Movie, &item.external_ids),
            MediaServerSignalKind::Episode => (WatchedMediaKind::Series, &item.series_external_ids),
            MediaServerSignalKind::Series | MediaServerSignalKind::Season => continue,
        };
        for source in WatchedIdentitySource::ALL {
            let Some(external_id) = ids
                .get(source.as_storage_str())
                .and_then(|value| source.normalized_id(value))
            else {
                continue;
            };
            let key = WatchedIdentityKey {
                kind,
                source,
                external_id,
            };
            let finished = match (kind, item.season_number, item.episode_number) {
                (WatchedMediaKind::Movie, _, _) => 1,
                (WatchedMediaKind::Series, Some(season), Some(episode)) => {
                    i64::from(counted_episodes.insert((key.clone(), season, episode)))
                }
                (WatchedMediaKind::Series, _, _) => 1,
            };
            let entry = found.entry(key.clone()).or_insert(WatchedIdentity {
                key,
                finished_items: 0,
                last_played_at: None,
            });
            entry.finished_items = match kind {
                WatchedMediaKind::Movie => 1,
                WatchedMediaKind::Series => entry.finished_items.saturating_add(finished),
            };
            entry.last_played_at = entry.last_played_at.max(item.last_played_at);
        }
    }
    found.into_values().collect()
}

/// The rows a read changes, given what is stored for the same participant.
///
/// Nothing stored is ever taken back by a read: an item missing from it may
/// have been deleted from the server, which does not make it unwatched. A row
/// that says the same and was seen lately is not written again.
pub fn changed_watched_identities(
    stored: &HashMap<WatchedIdentityKey, StoredWatchedIdentity>,
    seen: &[WatchedIdentity],
    scryer_user_id: &str,
    seen_at: DateTime<Utc>,
) -> Vec<StoredWatchedIdentity> {
    seen.iter()
        .filter_map(|identity| {
            let Some(row) = stored
                .get(&identity.key)
                .filter(|row| row.scryer_user_id == scryer_user_id)
            else {
                return Some(StoredWatchedIdentity {
                    identity: identity.clone(),
                    scryer_user_id: scryer_user_id.to_string(),
                    last_seen_at: seen_at,
                });
            };
            let played_micros = |at: Option<DateTime<Utc>>| at.map(|at| at.timestamp_micros());
            let more_finished = identity.finished_items > row.identity.finished_items;
            let played_later =
                played_micros(identity.last_played_at) > played_micros(row.identity.last_played_at);
            let sighting_is_old = seen_at.signed_duration_since(row.last_seen_at)
                >= Duration::days(SEEN_REFRESH_DAYS);
            (more_finished || played_later || sighting_is_old).then(|| StoredWatchedIdentity {
                identity: WatchedIdentity {
                    key: identity.key.clone(),
                    finished_items: identity.finished_items.max(row.identity.finished_items),
                    last_played_at: identity.last_played_at.max(row.identity.last_played_at),
                },
                scryer_user_id: scryer_user_id.to_string(),
                last_seen_at: seen_at,
            })
        })
        .collect()
}

#[cfg(all(test, unit_test_group = "7"))]
#[path = "watched_identities_tests.rs"]
mod tests;
