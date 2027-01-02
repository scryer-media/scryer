//! Whether episodes are of one library title. A draft and a final selection
//! both ask it, and a draft does so in every build.

use std::collections::HashMap;

use scryer_domain::Episode;

use super::refusal;
use crate::{AppError, AppResult, RefusalFact};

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
    Err(AppError::validation_refused_with_facts(
        refusal::OpticalReason::EpisodeNotInTitle,
        "An assigned episode is not one of the title's.",
        vec![RefusalFact::list(refusal::EPISODE_IDS_FACT, foreign)],
    ))
}
