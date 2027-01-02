//! A series pinned to a TVDB order takes its episodes from that order.
//!
//! An order can hold episodes the official one lacks: the parts of a finale
//! that aired as one, or a finale merged from parts. Translating numbers
//! cannot show those, so the rows themselves follow the pinned order.
//!
//! An order is honoured for what it knows. An official episode it does not
//! mention keeps its number, unless the order gives that number to another
//! episode; see [`replaced_episodes`] for when it is then left out.
//!
//! Rows are matched across orders by TVDB episode id, so an episode both
//! orders hold keeps its row, and with it its files, monitoring and history.
//! A row the order replaces stays, without numbers, while a file is linked to
//! it, and is removed otherwise. A row that only lost its number always
//! stays. No file is touched.
//!
//! A change of order alone never asks for content: an episode it brings in
//! is created unmonitored where the library may already hold that content
//! under the other numbering.
//!
//! Library numbering = Community lays episodes out from their official
//! numbers, so its rows stay official and the pin only governs how release
//! names are read.

use super::*;
use crate::{EpisodeOrderSwitch, EpisodeRenumber};
use scryer_domain::{EpisodeOrderEntry, EpisodeOrderSet, LibraryNumbering, NumberingBridgeSource};

/// Which order this hydration leaves the title's rows in.
pub(super) enum RowNumbering {
    /// The official order, as upstream lists its episodes.
    Official,
    /// The pinned order, as built from upstream's entries for it.
    Pinned {
        order: NumberingBridgeSource,
        seasons: Vec<SeasonMetadata>,
        episodes: Vec<EpisodeMetadata>,
    },
    /// The rows follow the pinned order and this hydration carried no orders,
    /// so the episode list is left as it is.
    Unknown,
}

/// The order `title`'s rows are set to follow, when not the official one.
pub(super) fn pinned_row_order(title: &Title) -> Option<NumberingBridgeSource> {
    if !crate::facet_definition(&title.facet).has_episodes
        || title.options.effective_library_numbering() != LibraryNumbering::Official
    {
        return None;
    }
    title.options.effective_release_numbering().pinned_order()
}

pub(super) fn row_numbering(
    pinned: Option<NumberingBridgeSource>,
    followed: Option<NumberingBridgeSource>,
    orders: &[EpisodeOrderSet],
    seasons: &[SeasonMetadata],
    episodes: &[EpisodeMetadata],
) -> RowNumbering {
    let Some(order) = pinned else {
        return RowNumbering::Official;
    };
    if orders.is_empty() {
        return if followed.is_some() {
            RowNumbering::Unknown
        } else {
            RowNumbering::Official
        };
    }
    let entries = orders
        .iter()
        .find(|set| order.tvdb_season_type() == Some(set.season_type.as_str()))
        .map_or(&[][..], |set| set.entries.as_slice());
    let pinned_episodes = episodes_in_order(entries, episodes);
    if pinned_episodes.is_empty() {
        return RowNumbering::Official;
    }
    RowNumbering::Pinned {
        order,
        seasons: seasons_for(&pinned_episodes, seasons),
        episodes: pinned_episodes,
    }
}

/// The episode list of an order. An episode the official order also holds
/// keeps the official metadata, which is localized, under this order's
/// number; one it lacks is described by the entry itself. An official episode
/// the order does not mention keeps its official number while no entry has
/// that number: the order may not list a new episode yet, or hold one special
/// of many. Empty when the order places no episode.
fn episodes_in_order(
    entries: &[EpisodeOrderEntry],
    official: &[EpisodeMetadata],
) -> Vec<EpisodeMetadata> {
    let official_by_id = official
        .iter()
        .filter(|episode| episode.tvdb_id > 0)
        .map(|episode| (episode.tvdb_id, episode))
        .collect::<HashMap<_, _>>();
    let mut placed_ids = HashSet::new();
    let mut placed_numbers = HashSet::new();
    let mut placed = Vec::new();
    for entry in entries {
        let (Some(season_number), Some(episode_number)) =
            (entry.season_number, entry.episode_number)
        else {
            continue;
        };
        if entry.tvdb_id <= 0
            || season_number < 0
            || episode_number <= 0
            || placed_ids.contains(&entry.tvdb_id)
            || !placed_numbers.insert((season_number, episode_number))
        {
            continue;
        }
        placed_ids.insert(entry.tvdb_id);
        placed.push(match official_by_id.get(&entry.tvdb_id) {
            Some(known) => EpisodeMetadata {
                season_number,
                episode_number,
                ..(*known).clone()
            },
            None => EpisodeMetadata {
                tvdb_id: entry.tvdb_id,
                tmdb_id: entry.tmdb_id,
                season_number,
                episode_number,
                name: entry.name.clone(),
                aired: entry.aired.clone(),
                runtime_minutes: entry.runtime_minutes.unwrap_or_default(),
                is_filler: false,
                is_recap: false,
                overview: entry.overview.clone(),
                absolute_number: entry
                    .absolute_number
                    .filter(|number| *number > 0)
                    .map(|number| number.to_string())
                    .unwrap_or_default(),
                contiguous_absolute_number: None,
                image_url: entry.image_url.clone(),
            },
        });
    }
    if placed.is_empty() {
        return placed;
    }
    placed.extend(
        official
            .iter()
            .filter(|episode| {
                !placed_ids.contains(&episode.tvdb_id)
                    && !placed_numbers.contains(&(episode.season_number, episode.episode_number))
            })
            .cloned(),
    );
    placed
}

/// The official episodes whose content `target` holds under other episodes,
/// by TVDB id.
///
/// One is replaced when `target` lacks it and gives its number to an episode
/// the official order lacks: a part of a split episode, or the merged one.
/// When an official episode took the number, the order may only have moved on
/// without listing this one yet, so nothing is taken to stand in for it.
/// Specials have no running order to read this from, so a special is never
/// taken as replaced.
fn replaced_episodes(target: &[EpisodeMetadata], official: &[EpisodeMetadata]) -> HashSet<i64> {
    let official_ids = official
        .iter()
        .map(|episode| episode.tvdb_id)
        .collect::<HashSet<_>>();
    let own_numbers = target
        .iter()
        .filter(|episode| !official_ids.contains(&episode.tvdb_id))
        .map(|episode| (episode.season_number, episode.episode_number))
        .collect::<HashSet<_>>();
    let target_ids = target
        .iter()
        .map(|episode| episode.tvdb_id)
        .collect::<HashSet<_>>();
    official
        .iter()
        .filter(|episode| {
            episode.tvdb_id > 0
                && episode.season_number != 0
                && !target_ids.contains(&episode.tvdb_id)
                && own_numbers.contains(&(episode.season_number, episode.episode_number))
        })
        .map(|episode| episode.tvdb_id)
        .collect()
}

fn seasons_for(episodes: &[EpisodeMetadata], official: &[SeasonMetadata]) -> Vec<SeasonMetadata> {
    let numbers = episodes
        .iter()
        .map(|episode| episode.season_number)
        .collect::<std::collections::BTreeSet<_>>();
    let mut seasons = official
        .iter()
        .filter(|season| numbers.contains(&season.number))
        .cloned()
        .collect::<Vec<_>>();
    let known = seasons
        .iter()
        .map(|season| season.number)
        .collect::<HashSet<_>>();
    seasons.extend(
        numbers
            .into_iter()
            .filter(|number| !known.contains(number))
            .map(|number| SeasonMetadata {
                tvdb_id: 0,
                tmdb_id: None,
                number,
                label: if number == 0 {
                    "Specials".to_string()
                } else {
                    format!("Season {number}")
                },
                episode_type: "official".to_string(),
                poster_url: None,
            }),
    );
    seasons
}

fn stored_tvdb_id(episode: &Episode) -> Option<i64> {
    episode
        .tvdb_id
        .as_deref()
        .and_then(|id| id.trim().parse::<i64>().ok())
        .filter(|id| *id > 0)
}

fn stored_numbers(episode: &Episode) -> Option<(i32, i32)> {
    Some((
        episode.season_number.as_deref()?.trim().parse().ok()?,
        episode.episode_number.as_deref()?.trim().parse().ok()?,
    ))
}

fn has_numbers(episode: &Episode) -> bool {
    episode.season_number.is_some() || episode.episode_number.is_some()
}

fn by_number(episodes: &[EpisodeMetadata]) -> HashMap<(i32, i32), i64> {
    episodes
        .iter()
        .filter(|episode| episode.tvdb_id > 0)
        .map(|episode| {
            (
                (episode.season_number, episode.episode_number),
                episode.tvdb_id,
            )
        })
        .collect()
}

/// A title's stored rows and the order they are to follow.
struct OrderChange<'a> {
    rows: &'a [Episode],
    followed: Option<NumberingBridgeSource>,
    follows: Option<NumberingBridgeSource>,
    target: &'a [EpisodeMetadata],
    official: &'a [EpisodeMetadata],
    /// Every episode upstream lists in the order the rows follow now.
    followed_ids: &'a HashSet<i64>,
    /// The rows a file is linked to.
    linked: &'a HashSet<String>,
    season_collections: &'a HashMap<i32, String>,
}

struct OrderPlan {
    switch: EpisodeOrderSwitch,
    /// The episodes of the target, by TVDB id, that are created unmonitored
    /// should they have no row yet.
    created_unmonitored: HashSet<i64>,
}

impl OrderChange<'_> {
    /// Which row stands for which episode, by TVDB id.
    ///
    /// A row whose stored id upstream no longer lists is identified by its
    /// number, which is only sound against the order the rows follow now.
    fn identify(&self, target_by_id: &HashMap<i64, (i32, i32)>) -> HashMap<&str, i64> {
        let official_ids = self
            .official
            .iter()
            .map(|episode| episode.tvdb_id)
            .collect::<HashSet<_>>();
        let listed = |id: &i64| {
            target_by_id.contains_key(id)
                || official_ids.contains(id)
                || self.followed_ids.contains(id)
        };
        let mut claimed = HashSet::new();
        let mut identities = HashMap::new();
        // A row with numbers claims its episode before one without, which
        // only comes back when nothing else stands for it.
        for numbered in [true, false] {
            for row in self.known_rows().filter(|row| has_numbers(row) == numbered) {
                if let Some(id) = stored_tvdb_id(row).filter(listed)
                    && claimed.insert(id)
                {
                    identities.insert(row.id.as_str(), id);
                }
            }
        }
        let current_numbers = if self.followed.is_none() {
            by_number(self.official)
        } else if self.followed == self.follows {
            by_number(self.target)
        } else {
            return identities;
        };
        for row in self.known_rows() {
            if stored_tvdb_id(row).is_none_or(|id| !listed(&id))
                && let Some(id) =
                    stored_numbers(row).and_then(|numbers| current_numbers.get(&numbers))
                && claimed.insert(*id)
            {
                identities.insert(row.id.as_str(), *id);
            }
        }
        identities
    }

    /// The rows of a type this version knows. Any other is left alone and
    /// keeps its number.
    fn known_rows(&self) -> impl Iterator<Item = &Episode> {
        self.rows.iter().filter(|row| row.episode_type.is_known())
    }

    fn plan(&self) -> OrderPlan {
        let held = self
            .rows
            .iter()
            .filter(|row| !row.episode_type.is_known())
            .filter_map(stored_numbers)
            .collect::<HashSet<_>>();
        let mut target_numbers = HashSet::new();
        let mut target_by_id = HashMap::new();
        for episode in self.target {
            let numbers = (episode.season_number, episode.episode_number);
            target_numbers.insert(numbers);
            if episode.tvdb_id > 0 && !held.contains(&numbers) {
                target_by_id.entry(episode.tvdb_id).or_insert(numbers);
            }
        }
        let official_ids = self
            .official
            .iter()
            .map(|episode| episode.tvdb_id)
            .collect::<HashSet<_>>();
        let replaced = replaced_episodes(self.target, self.official);
        let identities = self.identify(&target_by_id);
        let season_of_collection = self
            .season_collections
            .iter()
            .map(|(season, id)| (id.as_str(), *season))
            .collect::<HashMap<_, _>>();

        let mut switch = EpisodeOrderSwitch {
            follows: self.follows,
            ..Default::default()
        };
        // Seasons whose content the library may hold, or was told not to
        // want, under an episode that has no number here.
        let mut settled_seasons = HashSet::new();
        for row in self.known_rows() {
            let current = stored_numbers(row);
            let identity = identities.get(row.id.as_str());
            if let Some((season, episode)) = identity.and_then(|id| target_by_id.get(id)).copied() {
                if current != Some((season, episode)) {
                    switch
                        .renumbered
                        .push(self.renumber(row, current, season, episode));
                }
                continue;
            }
            let linked = self.linked.contains(&row.id);
            let retired = identity.is_some_and(|id| {
                replaced.contains(id)
                    || (self.followed != self.follows
                        && self.followed_ids.contains(id)
                        && !official_ids.contains(id))
            });
            if retired {
                if !linked || has_numbers(row) {
                    switch.retired_episode_ids.push(row.id.clone());
                }
            } else if current.is_some_and(|numbers| target_numbers.contains(&numbers)) {
                switch.displaced_episode_ids.push(row.id.clone());
            } else if has_numbers(row) {
                // Nothing takes its number, so the row stays as it is.
                continue;
            }
            if (linked || (retired && !row.monitored))
                && let Some(season) = current.map(|(season, _)| season).or_else(|| {
                    season_of_collection
                        .get(row.collection_id.as_deref()?)
                        .copied()
                })
            {
                settled_seasons.insert(season);
            }
        }
        // While the order stays the same, an episode both orders hold is a
        // new one, and follows the series' own rule.
        let created_unmonitored = self
            .target
            .iter()
            .filter(|episode| {
                episode.tvdb_id > 0
                    && settled_seasons.contains(&episode.season_number)
                    && (self.followed != self.follows || !official_ids.contains(&episode.tvdb_id))
            })
            .map(|episode| episode.tvdb_id)
            .collect();
        OrderPlan {
            switch,
            created_unmonitored,
        }
    }

    fn renumber(
        &self,
        row: &Episode,
        current: Option<(i32, i32)>,
        season: i32,
        episode: i32,
    ) -> EpisodeRenumber {
        let current_season = current.map(|(season, _)| season);
        let was_special = current_season.map_or(
            !matches!(
                row.episode_type,
                scryer_domain::EpisodeType::Standard
                    | scryer_domain::EpisodeType::Official
                    | scryer_domain::EpisodeType::Alternate
            ),
            |season| season == 0,
        );
        EpisodeRenumber {
            episode_id: row.id.clone(),
            season_number: season.to_string(),
            episode_number: episode.to_string(),
            collection_id: if current_season == Some(season) {
                row.collection_id.clone()
            } else {
                self.season_collections.get(&season).cloned()
            },
            episode_type: (was_special != (season == 0)).then_some(if season == 0 {
                scryer_domain::EpisodeType::Special
            } else {
                scryer_domain::EpisodeType::Standard
            }),
        }
    }
}

impl AppUseCase {
    /// Bring the title's rows in line with `target`, and answer which of its
    /// episodes are to be created unmonitored. Writes nothing when the rows
    /// already are.
    pub(super) async fn switch_episode_order(
        &self,
        title: &Title,
        followed: Option<NumberingBridgeSource>,
        follows: Option<NumberingBridgeSource>,
        target: &[EpisodeMetadata],
        official: &[EpisodeMetadata],
        orders: &[EpisodeOrderSet],
    ) -> AppResult<HashSet<i64>> {
        // A title on the official order that never followed another has no
        // row without numbers, and is not read for one.
        if followed.is_none() && follows.is_none() {
            return Ok(HashSet::new());
        }
        let shows = &self.services.catalog.shows;
        let rows = shows.list_episodes_for_title(&title.id).await?;
        let linked = self
            .services
            .library
            .media_files
            .list_linked_episode_ids_for_title(&title.id)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let season_collections = shows
            .list_collections_for_title(&title.id)
            .await?
            .into_iter()
            .filter_map(|collection| {
                let number = if is_logical_specials_collection(&collection) {
                    0
                } else if collection.collection_type == CollectionType::Season {
                    collection.collection_index.trim().parse::<i32>().ok()?
                } else {
                    return None;
                };
                Some((number, collection.id))
            })
            .collect::<HashMap<_, _>>();
        let followed_ids = orders
            .iter()
            .filter(|set| {
                followed.and_then(NumberingBridgeSource::tvdb_season_type)
                    == Some(set.season_type.as_str())
            })
            .flat_map(|set| &set.entries)
            .map(|entry| entry.tvdb_id)
            .collect::<HashSet<_>>();
        let OrderPlan {
            mut switch,
            created_unmonitored,
        } = OrderChange {
            rows: &rows,
            followed,
            follows,
            target,
            official,
            followed_ids: &followed_ids,
            linked: &linked,
            season_collections: &season_collections,
        }
        .plan();
        let rows_change = !switch.renumbered.is_empty()
            || !switch.retired_episode_ids.is_empty()
            || !switch.displaced_episode_ids.is_empty();
        // The record of a left order outlives its numbers until the official
        // episodes are written. Should that stop half way, the next hydration
        // still knows which of them a change of order brings in.
        if follows.is_none() {
            switch.follows = followed;
        }
        if !rows_change && switch.follows == followed {
            return Ok(created_unmonitored);
        }
        shows.apply_episode_order_switch(&title.id, &switch).await?;
        // The bridge's names leave with it, and targets carry the numbers.
        self.invalidate_monitored_title_matcher().await;
        self.runtime.acquisition.target_cache.mark_title(&title.id);
        info!(
            title_id = %title.id,
            order = follows.map_or("official", NumberingBridgeSource::as_str),
            renumbered = switch.renumbered.len(),
            retired = switch.retired_episode_ids.len(),
            displaced = switch.displaced_episode_ids.len(),
            "moved the series to another episode order"
        );
        Ok(created_unmonitored)
    }
}

#[cfg(all(test, unit_test_group = "5"))]
#[path = "episode_order_tests.rs"]
mod tests;
