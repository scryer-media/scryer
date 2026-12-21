//! The episodes the operator assigns to the titles chosen from a read disc.
//! Scryer never assigns an episode itself: no runtime, order or count picks
//! one. It only refuses an assignment that cannot be placed as given.

use std::collections::{HashMap, HashSet};

use scryer_domain::{Episode, OpticalSelectedTitle};

use super::refusal;
use crate::{AppError, AppResult, RefusalFact};

/// How far two clip times may differ and still be the same time, in
/// seconds: playlists round their ticks.
const SAME_TIME_SECONDS: f64 = 0.05;

/// One clip range a title plays: the clip, where it starts and ends.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PlayedRange {
    pub clip: String,
    pub in_seconds: f64,
    pub out_seconds: f64,
}

/// Whether every range of `inner` lies within one range of `outer` on the
/// same clip.
fn covers(outer: &[PlayedRange], inner: &[PlayedRange]) -> bool {
    !inner.is_empty()
        && inner.iter().all(|range| {
            outer.iter().any(|around| {
                around.clip == range.clip
                    && around.in_seconds <= range.in_seconds + SAME_TIME_SECONDS
                    && range.out_seconds <= around.out_seconds + SAME_TIME_SECONDS
            })
        })
}

fn refused(code: &'static str, message: &str, fact: &'static str, ids: Vec<String>) -> AppError {
    AppError::validation_refused_with_facts(code, message, vec![RefusalFact::list(fact, ids)])
}

/// The shape of a series disc's assignment: every chosen title carries at
/// least one episode, no episode is carried by two titles, and no chosen
/// title only plays what other chosen titles play: a play-all, which plays
/// two or more of them, or a duplicate of one. `ranges` are the clip ranges
/// each chosen title plays, by its id. `play_alls` are the chosen titles
/// whose play items the disc reader also lists as titles of their own: one
/// of them holds several episodes or none, and is never chosen with a title
/// it plays.
pub(crate) fn check_series_assignment(
    titles: &[OpticalSelectedTitle],
    ranges: &HashMap<String, Vec<PlayedRange>>,
    play_alls: &HashSet<&str>,
) -> AppResult<()> {
    let bare: Vec<String> = titles
        .iter()
        .filter(|title| title.episode_ids.is_empty())
        .map(|title| title.disc_title_id.clone())
        .collect();
    if !bare.is_empty() {
        return Err(refused(
            refusal::EPISODES_REQUIRED,
            "Each chosen title of a series disc needs its episodes.",
            refusal::TITLE_IDS_FACT,
            bare,
        ));
    }
    let mut carried = HashSet::new();
    let mut twice: Vec<String> = titles
        .iter()
        .flat_map(|title| title.episode_ids.iter())
        .filter(|id| !carried.insert(id.as_str()))
        .cloned()
        .collect();
    if !twice.is_empty() {
        twice.sort();
        twice.dedup();
        return Err(refused(
            refusal::EPISODE_CHOSEN_TWICE,
            "An episode is assigned to two titles of the disc.",
            refusal::EPISODE_IDS_FACT,
            twice,
        ));
    }
    let empty = Vec::new();
    let played = |id: &str| ranges.get(id).unwrap_or(&empty);
    for title in titles {
        let outer = played(&title.disc_title_id);
        let covered: Vec<&OpticalSelectedTitle> = titles
            .iter()
            .filter(|other| other.disc_title_id != title.disc_title_id)
            .filter(|other| covers(outer, played(&other.disc_title_id)))
            .collect();
        if play_alls.contains(title.disc_title_id.as_str())
            && (title.episode_ids.len() == 1 || !covered.is_empty())
        {
            return Err(refused(
                refusal::TITLE_PLAY_ALL,
                "A chosen title plays the disc's episode titles one after another; choose the episode's own title.",
                refusal::TITLE_IDS_FACT,
                vec![title.disc_title_id.clone()],
            ));
        }
        match covered.as_slice() {
            [] => {}
            [one] => {
                // Only the later of two titles that play the same is named,
                // so the operator keeps one of them.
                if covers(played(&one.disc_title_id), outer)
                    && one.disc_title_id < title.disc_title_id
                {
                    return Err(refused(
                        refusal::TITLE_DUPLICATE,
                        "Two chosen titles play the same; choose one of them.",
                        refusal::TITLE_IDS_FACT,
                        vec![title.disc_title_id.clone(), one.disc_title_id.clone()],
                    ));
                }
            }
            _ => {
                return Err(refused(
                    refusal::TITLE_PLAY_ALL,
                    "A chosen title plays other chosen titles one after another.",
                    refusal::TITLE_IDS_FACT,
                    vec![title.disc_title_id.clone()],
                ));
            }
        }
    }
    Ok(())
}

/// Every assigned episode is one of the library title's, and one title's
/// episodes share a season: one file lands in one season folder. `episodes`
/// are those the catalog holds of the assigned ids.
pub(crate) fn check_assigned_episodes(
    title_id: &str,
    titles: &[OpticalSelectedTitle],
    episodes: &[Episode],
) -> AppResult<()> {
    let known: HashMap<&str, &Episode> = episodes
        .iter()
        .filter(|episode| episode.title_id == title_id)
        .map(|episode| (episode.id.as_str(), episode))
        .collect();
    let mut foreign: Vec<String> = titles
        .iter()
        .flat_map(|title| title.episode_ids.iter())
        .filter(|id| !known.contains_key(id.as_str()))
        .cloned()
        .collect();
    if !foreign.is_empty() {
        foreign.sort();
        return Err(refused(
            refusal::EPISODE_NOT_IN_TITLE,
            "An assigned episode is not one of the title's.",
            refusal::EPISODE_IDS_FACT,
            foreign,
        ));
    }
    for title in titles {
        let seasons: HashSet<&str> = title
            .episode_ids
            .iter()
            .filter_map(|id| known.get(id.as_str()))
            .map(|episode| episode.season_number.as_deref().unwrap_or_default().trim())
            .collect();
        if seasons.len() > 1 {
            return Err(refused(
                refusal::EPISODE_SEASONS_MIXED,
                "One title's episodes are in different seasons.",
                refusal::TITLE_IDS_FACT,
                vec![title.disc_title_id.clone()],
            ));
        }
    }
    Ok(())
}

/// No chosen title is one whose contents the disc reader could not
/// describe: Scryer cannot copy it. `unsupported` are the disc's titles the
/// reader marked so. Films and series alike.
pub(crate) fn check_supported_titles(
    titles: &[OpticalSelectedTitle],
    unsupported: &HashSet<&str>,
) -> AppResult<()> {
    let mut named: Vec<String> = titles
        .iter()
        .filter(|title| unsupported.contains(title.disc_title_id.as_str()))
        .map(|title| title.disc_title_id.clone())
        .collect();
    if named.is_empty() {
        return Ok(());
    }
    named.sort();
    Err(refused(
        refusal::TITLE_UNSUPPORTED,
        "A chosen title cannot be copied: the disc reader could not describe its contents.",
        refusal::TITLE_IDS_FACT,
        named,
    ))
}

/// A film's chosen title carries no episodes.
pub(crate) fn check_film_assignment(titles: &[OpticalSelectedTitle]) -> AppResult<()> {
    let carrying: Vec<String> = titles
        .iter()
        .filter(|title| !title.episode_ids.is_empty())
        .map(|title| title.disc_title_id.clone())
        .collect();
    if carrying.is_empty() {
        Ok(())
    } else {
        Err(refused(
            refusal::SELECTION_INVALID,
            "A film's title carries no episodes.",
            refusal::TITLE_IDS_FACT,
            carrying,
        ))
    }
}

#[cfg(test)]
#[path = "episodes_tests.rs"]
mod tests;
