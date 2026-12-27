//! The episodes the operator assigns to the titles chosen from a read disc.
//! Scryer never assigns an episode itself: no runtime, order or count picks
//! one. It only refuses an assignment that cannot be placed as given.

use std::collections::{HashMap, HashSet};

use scryer_domain::{DiscTitleId, Episode, OpticalSelectedTitle};

use super::refusal;
pub(crate) use crate::media::disc_selection::PlayedRange;
use crate::media::disc_selection::{SeriesPlayAlls, covers};
use crate::reason_codes::ReasonCode;
use crate::{AppError, AppResult, RefusalFact};

fn refused(
    reason: impl ReasonCode,
    message: &str,
    fact: &'static str,
    ids: Vec<String>,
) -> AppError {
    AppError::validation_refused_with_facts(reason, message, vec![RefusalFact::list(fact, ids)])
}

/// The shape of a series disc's assignment: no two chosen runs of one
/// title's chapters share a chapter, every chosen title carries at
/// least one episode, no episode is carried by two titles, and no chosen
/// title only plays what other chosen titles play: a play-all, which plays
/// two or more of them, or a duplicate of one. `ranges` are the clip ranges
/// each chosen title plays, by its id. `play_alls` are the chosen titles
/// whose play items the disc reader also lists as titles of their own: one
/// of them is never chosen with a title it plays. Alone it may be one long
/// episode the disc lists in halves. `listed` are the play-alls the series
/// list finds ([`crate::media::disc_selection::series_play_alls`]): a sure
/// one is never chosen, a possible one never with a title it plays.
pub(crate) fn check_series_assignment(
    titles: &[OpticalSelectedTitle],
    ranges: &HashMap<String, Vec<PlayedRange>>,
    play_alls: &HashSet<&str>,
    listed: &SeriesPlayAlls<'_>,
) -> AppResult<()> {
    let overlapping = overlapping_pieces(titles);
    if !overlapping.is_empty() {
        return Err(refused(
            scryer_domain::OpticalPieceReason::Overlap,
            "Two chosen parts of a disc title play the same chapters.",
            refusal::TITLE_IDS_FACT,
            overlapping,
        ));
    }
    let mut never: Vec<String> = titles
        .iter()
        .filter(|title| listed.sure.contains(title.disc_title_id.as_str()))
        .map(|title| title.disc_title_id.clone())
        .collect();
    if !never.is_empty() {
        never.sort();
        return Err(refused(
            refusal::OpticalReason::TitlePlayAll,
            "A chosen title plays the disc's episode titles one after another; choose the episodes' own titles.",
            refusal::TITLE_IDS_FACT,
            never,
        ));
    }
    let bare: Vec<String> = titles
        .iter()
        .filter(|title| title.episode_ids.is_empty())
        .map(|title| title.disc_title_id.clone())
        .collect();
    if !bare.is_empty() {
        return Err(refused(
            refusal::OpticalReason::EpisodesRequired,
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
            refusal::OpticalReason::EpisodeChosenTwice,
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
        let id = title.disc_title_id.as_str();
        if (play_alls.contains(id) || listed.possible.contains(id)) && !covered.is_empty() {
            return Err(refused(
                refusal::OpticalReason::TitlePlayAll,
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
                        refusal::OpticalReason::TitleDuplicate,
                        "Two chosen titles play the same; choose one of them.",
                        refusal::TITLE_IDS_FACT,
                        vec![title.disc_title_id.clone(), one.disc_title_id.clone()],
                    ));
                }
            }
            _ => {
                return Err(refused(
                    refusal::OpticalReason::TitlePlayAll,
                    "A chosen title plays other chosen titles one after another.",
                    refusal::TITLE_IDS_FACT,
                    vec![title.disc_title_id.clone()],
                ));
            }
        }
    }
    Ok(())
}

/// The chosen runs of chapters that share a chapter with another chosen run
/// of the same title, in chapter order.
fn overlapping_pieces(titles: &[OpticalSelectedTitle]) -> Vec<String> {
    let mut runs: Vec<(String, u32, u32, &str)> = titles
        .iter()
        .filter_map(|title| match DiscTitleId::parse(&title.disc_title_id) {
            DiscTitleId::Chapters {
                parent,
                first,
                last,
            } => Some((parent, first, last, title.disc_title_id.as_str())),
            DiscTitleId::Whole(_) | DiscTitleId::PlayItem { .. } => None,
        })
        .collect();
    runs.sort();
    let mut sharing: Vec<bool> = vec![false; runs.len()];
    // The run that reaches furthest so far, of the title being gone over.
    let mut reaching = 0;
    for at in 1..runs.len() {
        if runs[at].0 == runs[reaching].0 && runs[at].1 <= runs[reaching].2 {
            sharing[at] = true;
            sharing[reaching] = true;
            if runs[at].2 <= runs[reaching].2 {
                continue;
            }
        }
        reaching = at;
    }
    runs.iter()
        .zip(sharing)
        .filter(|(_, sharing)| *sharing)
        .map(|(run, _)| run.3.to_owned())
        .collect()
}

/// Every episode of `ids` is one of the library title's, by its id.
/// `episodes` are those the catalog holds of them.
pub(crate) fn check_episodes_of_title<'e, 'i>(
    title_id: &str,
    ids: impl Iterator<Item = &'i String>,
    episodes: &'e [Episode],
) -> AppResult<HashMap<&'e str, &'e Episode>> {
    let known: HashMap<&str, &Episode> = episodes
        .iter()
        .filter(|episode| episode.title_id == title_id)
        .map(|episode| (episode.id.as_str(), episode))
        .collect();
    let mut foreign: Vec<String> = ids
        .filter(|id| !known.contains_key(id.as_str()))
        .cloned()
        .collect();
    if foreign.is_empty() {
        return Ok(known);
    }
    foreign.sort();
    Err(refused(
        refusal::OpticalReason::EpisodeNotInTitle,
        "An assigned episode is not one of the title's.",
        refusal::EPISODE_IDS_FACT,
        foreign,
    ))
}

/// Every assigned episode is one of the library title's, and one title's
/// episodes share a season: one file lands in one season folder. `episodes`
/// are those the catalog holds of the assigned ids.
pub(crate) fn check_assigned_episodes(
    title_id: &str,
    titles: &[OpticalSelectedTitle],
    episodes: &[Episode],
) -> AppResult<()> {
    let known = check_episodes_of_title(
        title_id,
        titles.iter().flat_map(|title| title.episode_ids.iter()),
        episodes,
    )?;
    for title in titles {
        let seasons: HashSet<&str> = title
            .episode_ids
            .iter()
            .filter_map(|id| known.get(id.as_str()))
            .map(|episode| episode.season_number.as_deref().unwrap_or_default().trim())
            .collect();
        if seasons.len() > 1 {
            return Err(refused(
                refusal::OpticalReason::EpisodeSeasonsMixed,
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
        refusal::OpticalReason::TitleUnsupported,
        "A chosen title cannot be copied: the disc reader could not describe its contents.",
        refusal::TITLE_IDS_FACT,
        named,
    ))
}

/// A film's chosen title carries no episodes and is no run of a title's
/// chapters: only a series disc's titles are split.
pub(crate) fn check_film_assignment(titles: &[OpticalSelectedTitle]) -> AppResult<()> {
    let runs: Vec<String> = titles
        .iter()
        .map(|title| title.disc_title_id.as_str())
        .filter(|id| matches!(DiscTitleId::parse(id), DiscTitleId::Chapters { .. }))
        .map(str::to_owned)
        .collect();
    if !runs.is_empty() {
        return Err(refused(
            refusal::OpticalReason::SelectionInvalid,
            "Only a series disc's titles are split into episodes.",
            refusal::TITLE_IDS_FACT,
            runs,
        ));
    }
    let carrying: Vec<String> = titles
        .iter()
        .filter(|title| !title.episode_ids.is_empty())
        .map(|title| title.disc_title_id.clone())
        .collect();
    if carrying.is_empty() {
        Ok(())
    } else {
        Err(refused(
            refusal::OpticalReason::SelectionInvalid,
            "A film's title carries no episodes.",
            refusal::TITLE_IDS_FACT,
            carrying,
        ))
    }
}

#[cfg(test)]
#[path = "episodes_tests.rs"]
mod tests;
