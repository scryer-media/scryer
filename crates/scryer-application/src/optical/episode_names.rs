//! The names of a series' episodes in the language of a disc's menu, for
//! matching the text of its buttons (`menu_match.rs`).
//!
//! Scryer stores one title per episode, in the series' metadata language.
//! When the menu is in another, SMG is asked for the series' episodes in
//! the menu's, once for a series and language however often suggestions are
//! asked for. An outage, or a series SMG does not know, leaves the stored
//! titles as the only names.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use scryer_domain::{Episode, Title};
use scryer_transcode_command::menu_text::MenuLanguage;
use tracing::warn;

use super::suggestions::whole_number;
use crate::answer_cache::AnswerCache;
use crate::{AppUseCase, EpisodeMetadata, SeriesTitleRef};

/// How long a series' names are reused. SMG may gain translations later.
const NAMES_TTL: Duration = Duration::from_secs(6 * 60 * 60);

/// The most series and languages kept.
const NAMES_CAPACITY: usize = 16;

/// One episode's name in the asked language, with what tells which of the
/// series' stored episodes it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct EpisodeName {
    tvdb_id: Option<i64>,
    tmdb_id: Option<i64>,
    season: u32,
    number: u32,
    name: String,
}

impl EpisodeName {
    /// `None` for an episode without a name, or whose numbers are none.
    fn of(episode: EpisodeMetadata) -> Option<Self> {
        let name = episode.name.trim();
        if name.is_empty() {
            return None;
        }
        Some(Self {
            tvdb_id: Some(episode.tvdb_id).filter(|id| *id > 0),
            tmdb_id: episode.tmdb_id.filter(|id| *id > 0),
            season: u32::try_from(episode.season_number).ok()?,
            number: u32::try_from(episode.episode_number).ok()?,
            name: name.to_owned(),
        })
    }
}

/// The names SMG gave, by series title id and SMG language code.
pub(crate) struct EpisodeNames(AnswerCache<(String, &'static str), Arc<Vec<EpisodeName>>>);

impl Default for EpisodeNames {
    fn default() -> Self {
        Self(AnswerCache::new(NAMES_TTL, NAMES_CAPACITY))
    }
}

/// SMG's code for a menu's language; `None` for one that is not known.
fn metadata_language_of(language: MenuLanguage) -> Option<&'static str> {
    Some(match language {
        MenuLanguage::Cs => "ces",
        MenuLanguage::Da => "dan",
        MenuLanguage::De => "deu",
        MenuLanguage::El => "ell",
        MenuLanguage::En => "eng",
        MenuLanguage::Es => "spa",
        MenuLanguage::Fi => "fin",
        MenuLanguage::Fr => "fra",
        MenuLanguage::Hu => "hun",
        MenuLanguage::It => "ita",
        MenuLanguage::Ja => "jpn",
        MenuLanguage::Ko => "kor",
        MenuLanguage::Nb => "nor",
        MenuLanguage::Nl => "nld",
        MenuLanguage::Pl => "pol",
        MenuLanguage::Pt => "por",
        MenuLanguage::Ro => "ron",
        MenuLanguage::Ru => "rus",
        MenuLanguage::Sr => "srp",
        MenuLanguage::Sv => "swe",
        MenuLanguage::Tr => "tur",
        MenuLanguage::Uk => "ukr",
        MenuLanguage::Zh => "zho",
        MenuLanguage::Unknown => return None,
    })
}

impl AppUseCase {
    /// The names of the episodes of the series `title` in a menu's
    /// `language`. Empty when the stored titles are in that language
    /// already, when the language is not known, and when SMG has none or
    /// cannot be reached.
    pub(super) async fn episode_names_in(
        &self,
        title: &Title,
        language: MenuLanguage,
    ) -> Arc<Vec<EpisodeName>> {
        let Some(code) = metadata_language_of(language) else {
            return Arc::default();
        };
        if self.resolve_metadata_language_for_title(title).await == code {
            return Arc::default();
        }
        let Some(reference) = SeriesTitleRef::from_title(title) else {
            return Arc::default();
        };
        let gateway = &self.services.library.metadata_gateway;
        let names = self
            .optical_previews_state()
            .episode_names
            .0
            .get_or_ask((title.id.clone(), code), || async {
                let mut answer = gateway
                    .get_series_titles(std::slice::from_ref(&reference), code, true, false)
                    .await?;
                let episodes = answer
                    .by_ref_index
                    .remove(&0)
                    .map(|series| series.episodes)
                    .unwrap_or_default();
                let names = episodes.into_iter().filter_map(EpisodeName::of).collect();
                Ok::<_, crate::AppError>(Arc::new(names))
            })
            .await;
        names.unwrap_or_else(|error| {
            warn!(
                title_id = %title.id,
                language = code,
                error = %error,
                "could not get episode names in the language of a disc's menu"
            );
            Arc::default()
        })
    }
}

/// The name of each of `episodes` among `names`, by its place in
/// `episodes`.
///
/// A name belongs to the episode that holds its TVDB or TMDB id. One whose
/// ids no episode holds goes by season and episode number, and only to an
/// episode with no id of its own that says otherwise. An episode given two
/// different names has none.
pub(super) fn names_of<'a>(
    episodes: &[Episode],
    names: &'a [EpisodeName],
) -> HashMap<usize, &'a str> {
    let id = |text: Option<&str>| text.and_then(|text| text.trim().parse::<i64>().ok());
    let mut by_tvdb = HashMap::new();
    let mut by_tmdb = HashMap::new();
    let mut by_number: HashMap<(u32, u32), Option<usize>> = HashMap::new();
    for (at, episode) in episodes.iter().enumerate() {
        if let Some(tvdb_id) = id(episode.tvdb_id.as_deref()) {
            by_tvdb.insert(tvdb_id, at);
        }
        if let Some(tmdb_id) = id(episode.tmdb_id.as_deref()) {
            by_tmdb.insert(tmdb_id, at);
        }
        let numbers = whole_number(episode.season_number.as_deref())
            .zip(whole_number(episode.episode_number.as_deref()));
        if let Some(numbers) = numbers {
            // Numbers two episodes share tell neither.
            by_number
                .entry(numbers)
                .and_modify(|at| *at = None)
                .or_insert(Some(at));
        }
    }
    let differ = |ours: Option<&str>, theirs: Option<i64>| {
        id(ours)
            .zip(theirs)
            .is_some_and(|(ours, theirs)| ours != theirs)
    };
    let mut found: HashMap<usize, Option<&str>> = HashMap::new();
    for name in names {
        let held = name
            .tvdb_id
            .and_then(|id| by_tvdb.get(&id))
            .or_else(|| name.tmdb_id.and_then(|id| by_tmdb.get(&id)))
            .copied();
        let numbered = || {
            let at = (*by_number.get(&(name.season, name.number))?)?;
            let episode = episodes.get(at)?;
            let other = differ(episode.tvdb_id.as_deref(), name.tvdb_id)
                || differ(episode.tmdb_id.as_deref(), name.tmdb_id);
            (!other).then_some(at)
        };
        if let Some(at) = held.or_else(numbered) {
            found
                .entry(at)
                .and_modify(|kept| *kept = kept.filter(|kept| *kept == name.name))
                .or_insert(Some(&name.name));
        }
    }
    found
        .into_iter()
        .filter_map(|(at, name)| name.map(|name| (at, name)))
        .collect()
}

#[cfg(test)]
#[path = "episode_names_tests.rs"]
pub(super) mod tests;
