//! A series pinned to a TVDB order takes its episodes from that order.
//!
//! An order can hold episodes the official one lacks: the parts of a finale
//! that aired as one, or a finale merged from parts. Translating numbers
//! cannot show those, so the rows themselves follow the pinned order.
//!
//! Rows are matched across orders by TVDB episode id, so an episode both
//! orders hold keeps its row, and with it its files, monitoring and history.
//! A row the new order has no place for stays, without numbers, while a file
//! is linked to it, and is removed otherwise. No file is touched.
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
/// number; one it lacks is described by the entry itself. An official season
/// the order does not cover at all, commonly the specials, keeps its official
/// episodes. Empty when the order places no episode.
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
    let mut covered_seasons = placed
        .iter()
        .map(|episode| episode.season_number)
        .collect::<HashSet<_>>();
    covered_seasons.extend(
        official
            .iter()
            .filter(|episode| placed_ids.contains(&episode.tvdb_id))
            .map(|episode| episode.season_number),
    );
    placed.extend(
        official
            .iter()
            .filter(|episode| !covered_seasons.contains(&episode.season_number))
            .cloned(),
    );
    placed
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

/// Move `rows` to the numbers `target` gives their episodes.
///
/// A row whose stored id upstream no longer lists is identified by its
/// official number, but only while the rows follow the official order. A row
/// of a type this version does not know is left alone and keeps its number.
/// So does a row with no id, unless the new order gives its number away.
fn plan_switch(
    rows: &[Episode],
    followed: Option<NumberingBridgeSource>,
    follows: Option<NumberingBridgeSource>,
    target: &[EpisodeMetadata],
    official: &[EpisodeMetadata],
    season_collections: &HashMap<i32, String>,
) -> EpisodeOrderSwitch {
    let held = rows
        .iter()
        .filter(|row| !row.episode_type.is_known())
        .filter_map(stored_numbers)
        .collect::<HashSet<_>>();
    let mut target_numbers = HashSet::new();
    let mut target_by_id = HashMap::new();
    for episode in target {
        let numbers = (episode.season_number, episode.episode_number);
        target_numbers.insert(numbers);
        if episode.tvdb_id > 0 && !held.contains(&numbers) {
            target_by_id.entry(episode.tvdb_id).or_insert(numbers);
        }
    }
    let official_ids = official
        .iter()
        .map(|episode| episode.tvdb_id)
        .collect::<HashSet<_>>();
    let official_by_number = official
        .iter()
        .map(|episode| {
            (
                (episode.season_number, episode.episode_number),
                episode.tvdb_id,
            )
        })
        .collect::<HashMap<_, _>>();

    let mut claimed = HashSet::new();
    let mut placements = HashMap::new();
    let known_rows = || rows.iter().filter(|row| row.episode_type.is_known());
    // A row with numbers claims its episode before one without, which only
    // comes back when nothing else stands for it.
    for numbered in [true, false] {
        for row in known_rows().filter(|row| stored_numbers(row).is_some() == numbered) {
            if let Some(id) = stored_tvdb_id(row)
                && let Some(numbers) = target_by_id.get(&id)
                && claimed.insert(id)
            {
                placements.insert(row.id.as_str(), *numbers);
            }
        }
    }
    if followed.is_none() {
        for row in known_rows() {
            if placements.contains_key(row.id.as_str())
                || stored_tvdb_id(row).is_some_and(|id| official_ids.contains(&id))
            {
                continue;
            }
            if let Some(id) =
                stored_numbers(row).and_then(|numbers| official_by_number.get(&numbers))
                && let Some(numbers) = target_by_id.get(id)
                && claimed.insert(*id)
            {
                placements.insert(row.id.as_str(), *numbers);
            }
        }
    }

    let mut switch = EpisodeOrderSwitch {
        follows,
        ..Default::default()
    };
    for row in known_rows() {
        let current = stored_numbers(row);
        let Some((season, episode)) = placements.get(row.id.as_str()).copied() else {
            let keeps_its_place = stored_tvdb_id(row).is_none()
                && current.is_none_or(|numbers| !target_numbers.contains(&numbers));
            if !keeps_its_place {
                switch.unplaced_episode_ids.push(row.id.clone());
            }
            continue;
        };
        if current == Some((season, episode)) {
            continue;
        }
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
        switch.renumbered.push(EpisodeRenumber {
            episode_id: row.id.clone(),
            season_number: season.to_string(),
            episode_number: episode.to_string(),
            collection_id: if current_season == Some(season) {
                row.collection_id.clone()
            } else {
                season_collections.get(&season).cloned()
            },
            episode_type: (was_special != (season == 0)).then_some(if season == 0 {
                scryer_domain::EpisodeType::Special
            } else {
                scryer_domain::EpisodeType::Standard
            }),
        });
    }
    switch
}

impl AppUseCase {
    /// Renumber the title's rows to `target` when they follow another order,
    /// or when a row waits without numbers and its episode may have a place
    /// again. Any other hydration writes nothing here.
    pub(super) async fn switch_episode_order(
        &self,
        title: &Title,
        followed: Option<NumberingBridgeSource>,
        follows: Option<NumberingBridgeSource>,
        target: &[EpisodeMetadata],
        official: &[EpisodeMetadata],
    ) -> AppResult<()> {
        // A title on the official order that never followed another has no
        // row without numbers, and is not read for one.
        if followed.is_none() && follows.is_none() {
            return Ok(());
        }
        let shows = &self.services.catalog.shows;
        let rows = shows.list_episodes_for_title(&title.id).await?;
        if followed == follows && !rows.iter().any(Episode::is_outside_episode_order) {
            return Ok(());
        }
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
        let switch = plan_switch(
            &rows,
            followed,
            follows,
            target,
            official,
            &season_collections,
        );
        shows.apply_episode_order_switch(&title.id, &switch).await?;
        // The bridge's names leave with it, and targets carry the numbers.
        self.invalidate_monitored_title_matcher().await;
        self.runtime.acquisition.target_cache.mark_title(&title.id);
        info!(
            title_id = %title.id,
            order = follows.map_or("official", NumberingBridgeSource::as_str),
            renumbered = switch.renumbered.len(),
            unplaced = switch.unplaced_episode_ids.len(),
            "moved the series to another episode order"
        );
        Ok(())
    }
}

#[cfg(all(test, unit_test_group = "5"))]
#[path = "episode_order_tests.rs"]
mod tests;
