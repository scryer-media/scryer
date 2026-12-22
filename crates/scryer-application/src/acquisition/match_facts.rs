//! What the RSS title decision knows about each candidate besides its names:
//! its episodes (air years, each season's last episode, episode titles) and
//! the reference bundle's names for its series (scene names with the season
//! each one stands for, and the names that mean one season).
//!
//! The facts are read once per batch for the batch's candidates and are only
//! ever asked about those candidates.

use std::collections::{BTreeSet, HashMap, HashSet};

use scryer_domain::{MediaFacet, Title};

use crate::reference_bundle::{SceneNumberingShow, SeasonName};

/// One catalog episode as the facts read it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TitleMatchEpisode {
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub air_date: Option<String>,
    pub title: Option<String>,
}

impl From<&scryer_domain::Episode> for TitleMatchEpisode {
    fn from(episode: &scryer_domain::Episode) -> Self {
        Self {
            season_number: episode.season_number.clone(),
            episode_number: episode.episode_number.clone(),
            air_date: episode.air_date.clone(),
            title: episode.title.clone(),
        }
    }
}

/// The reference bundle's names for one series.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeriesReferenceNames {
    pub tvdb_id: i64,
    pub scene: Option<SceneNumberingShow>,
    pub season_names: Vec<SeasonName>,
}

/// Reference names by TVDB id.
#[derive(Debug, Clone, Default)]
pub(crate) struct ReferenceNames {
    by_tvdb: HashMap<String, SeriesReferenceNames>,
}

impl ReferenceNames {
    pub(crate) fn new(series: impl IntoIterator<Item = SeriesReferenceNames>) -> Self {
        Self {
            by_tvdb: series
                .into_iter()
                .map(|names| (names.tvdb_id.to_string(), names))
                .collect(),
        }
    }

    fn get(&self, tvdb_id: &str) -> Option<&SeriesReferenceNames> {
        self.by_tvdb.get(tvdb_id)
    }

    pub(crate) fn scene(&self, tvdb_id: &str) -> Option<&SceneNumberingShow> {
        self.get(tvdb_id)?.scene.as_ref()
    }
}

#[derive(Debug, Clone, Default)]
struct TitleFacts {
    /// Air years of the title's episodes outside specials. Present for every
    /// series and anime, absent for a movie.
    air_years: Option<HashSet<i32>>,
    /// Each regular season's highest episode number. Present for every
    /// series and anime, absent for a movie.
    season_tops: Option<HashMap<u32, u32>>,
    /// (season, episode) -> the episode's title in plain words.
    episode_titles: HashMap<(u32, u32), String>,
    /// Lookup key -> the season a scene name stands for.
    alias_seasons: HashMap<String, u32>,
    /// Lookup keys the title holds only as one season's scene name.
    season_scoped: HashSet<String>,
    /// (quote-folded key, lookup key) of each bundle name long enough to
    /// tell two series apart.
    bundle_names: Vec<(String, String)>,
}

/// The facts of one batch's candidates, by title id.
#[derive(Debug, Clone, Default)]
pub(crate) struct TitleMatchFacts {
    by_title: HashMap<String, TitleFacts>,
}

fn plain_episode_title(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|ch| !matches!(ch, '\'' | '\u{2019}'))
        .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn number(value: Option<&str>) -> Option<u32> {
    value.and_then(|value| value.trim().parse::<u32>().ok())
}

/// Each scene name's TVDB season: the scene season mapped through the
/// series' ranges when they name exactly one TVDB season, else the same
/// number when the series follows TVDB. A name given two seasons carries none.
fn scene_name_seasons(show: &SceneNumberingShow) -> HashMap<String, Option<u32>> {
    let mut seasons: HashMap<String, Option<u32>> = HashMap::new();
    for name in &show.names {
        let Some(scene) = name.scene_season else {
            continue;
        };
        let mapped: BTreeSet<i32> = show
            .ranges
            .iter()
            .filter(|range| range.scene_season == scene)
            .map(|range| range.tvdb_season)
            .collect();
        let season = match mapped.len() {
            1 => mapped.into_iter().next(),
            0 if show.follows_tvdb => Some(scene),
            _ => None,
        }
        .filter(|season| (1..=99).contains(season))
        .map(|season| season as u32);
        let Some(season) = season else { continue };
        let key = crate::title_matching::canonical_lookup_key(&name.name);
        match seasons.get(&key) {
            Some(Some(existing)) if *existing != season => {
                seasons.insert(key, None);
            }
            Some(_) => {}
            None => {
                seasons.insert(key, Some(season));
            }
        }
    }
    seasons
}

/// The lookup keys a series gives only with a scene season: no season-free
/// name of the series has that key.
fn season_only_keys(show: &SceneNumberingShow) -> HashSet<String> {
    let mut free = HashSet::new();
    let mut scoped = HashSet::new();
    for name in &show.names {
        let key = crate::title_matching::canonical_lookup_key(&name.name);
        if name.scene_season.is_none() {
            free.insert(key);
        } else {
            scoped.insert(key);
        }
    }
    scoped.retain(|key| !free.contains(key));
    scoped
}

const QUOTE_MARKS: [char; 6] = ['\'', '\u{2019}', '\u{2BC}', '\u{2018}', '\u{B4}', '`'];

/// The lookup key of `text` with the quote marks release names drop or write
/// differently removed (`Wren's` and `Wrens` are one word), and `part <n>`
/// word pairs left out: the lookup form drops `Part 6:` from a stored name
/// but keeps it in a release name written `Part 6 - Copper Tide`.
fn quote_folded_key(text: &str) -> String {
    let folded: String = text
        .chars()
        .filter(|ch| !QUOTE_MARKS.contains(ch))
        .collect();
    let key = crate::title_matching::canonical_lookup_key(&folded);
    let words: Vec<&str> = key.split_whitespace().collect();
    let mut kept: Vec<&str> = Vec::with_capacity(words.len());
    let mut index = 0;
    while index < words.len() {
        if words[index] == "part"
            && words
                .get(index + 1)
                .is_some_and(|next| next.chars().all(|ch| ch.is_ascii_digit()))
        {
            index += 2;
            continue;
        }
        kept.push(words[index]);
        index += 1;
    }
    kept.join(" ")
}

fn quote_folded_compact(text: &str) -> String {
    quote_folded_key(text)
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

fn compact_key(key: &str) -> String {
    key.chars().filter(|ch| ch.is_alphanumeric()).collect()
}

#[cfg(test)]
fn title_names(title: &Title) -> impl Iterator<Item = &String> {
    std::iter::once(&title.name)
        .chain(title.aliases.iter())
        .chain(title.tagged_aliases.iter().map(|alias| &alias.name))
}

/// The scene names a series gives a title that the title does not already
/// hold, in the series' order: a name that is a word-prefix of a name the
/// title holds is left out, and so is a name the series gives only for one
/// season when `compact_owned` says a catalog name (this title's or
/// another's) compacts to it. `own_names` are the title's catalog names.
pub fn scene_aliases_for_title(
    own_names: &[&str],
    show: &SceneNumberingShow,
    compact_owned: impl Fn(&str) -> bool,
) -> Vec<String> {
    let season_only = season_only_keys(show);
    let mut held: HashSet<String> = own_names
        .iter()
        .map(|name| crate::title_matching::canonical_lookup_key(name))
        .collect();
    let own: Vec<String> = held.iter().cloned().collect();
    let own_compact: HashSet<String> = own.iter().map(|key| compact_key(key)).collect();
    let mut added = Vec::new();
    for name in &show.names {
        let key = crate::title_matching::canonical_lookup_key(&name.name);
        let prefix = format!("{key} ");
        if own.iter().any(|held_key| held_key.starts_with(&prefix)) {
            continue;
        }
        if key.chars().all(|ch| !ch.is_alphanumeric()) || !held.insert(key.clone()) {
            continue;
        }
        if season_only.contains(&key) {
            let compact = compact_key(&key);
            if own_compact.contains(&compact) || compact_owned(&compact) {
                continue;
            }
        }
        added.push(name.name.clone());
    }
    added
}

/// The lookup keys a series gives only with a scene season that `title`
/// does not hold among `own_names`: the keys that, when they name the title,
/// name one of its seasons rather than the whole series.
pub(crate) fn season_scoped_keys(own_names: &[&str], show: &SceneNumberingShow) -> HashSet<String> {
    let own: HashSet<String> = own_names
        .iter()
        .map(|name| crate::title_matching::canonical_lookup_key(name))
        .collect();
    let mut keys = season_only_keys(show);
    keys.retain(|key| {
        !own.contains(key) && !own.iter().any(|held| held.starts_with(&format!("{key} ")))
    });
    keys
}

/// The heads of `names` that [`written_forms_for_title`] asks about: a name
/// ending in a non-numeric aside, without the aside.
pub fn aside_heads(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .filter_map(|name| {
            let trimmed = name.trim_end();
            let open = trimmed.strip_suffix(')').and_then(|rest| rest.rfind('('))?;
            let inner = &trimmed[open + 1..trimmed.len() - 1];
            (open > 0 && !inner.trim().chars().all(|ch| ch.is_ascii_digit()))
                .then(|| crate::title_matching::canonical_lookup_key(name[..open].trim()))
        })
        .collect()
}

/// The forms a release writes for `names` that the catalog does not hold:
///
/// - each name with its apostrophes dropped (`Les Brassins`), and with `&`
///   written as the conjunction of the name's language and as `and`
///   (`languages` gives each name's language by position; a name past its
///   end has none);
/// - a name ending in a non-numeric aside, without the aside, when no other
///   title holds the head (`head_owned_elsewhere` answers that by lookup key)
///   or the aside names the title's own kind (`(live-action)`, `(drama)` on
///   a non-anime title; `(movie)`, `(film)`, `(the movie)` on a movie).
pub fn written_forms_for_title(
    facet: &MediaFacet,
    names: &[&str],
    languages: &[Option<&str>],
    head_owned_elsewhere: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut held: HashSet<String> = names
        .iter()
        .map(|name| crate::title_matching::canonical_lookup_key(name))
        .collect();
    let apostrophes = ['\'', '\u{2019}', '\u{2BC}', '`'];
    let mut added = Vec::new();
    for (index, name) in names.iter().enumerate() {
        let mut forms = Vec::new();
        if name.contains(apostrophes) {
            forms.push(name.replace(apostrophes, ""));
        }
        let language = languages.get(index).copied().flatten();
        for written in scryer_domain::title_spelling::ampersand_written_forms(name, language) {
            forms.push(written.replace(apostrophes, ""));
            forms.push(written);
        }
        let trimmed = name.trim_end();
        if let Some(open) = trimmed.strip_suffix(')').and_then(|rest| rest.rfind('(')) {
            let inner = &trimmed[open + 1..trimmed.len() - 1];
            let head = name[..open].trim().to_string();
            let free = !head_owned_elsewhere(&crate::title_matching::canonical_lookup_key(&head))
                || {
                    let aside = inner.trim().to_lowercase();
                    let movie = *facet == MediaFacet::Movie;
                    matches!(aside.as_str(), "live-action" | "live action" | "drama")
                        && *facet != MediaFacet::Anime
                        || movie && matches!(aside.as_str(), "movie" | "film" | "the movie")
                };
            if !inner.trim().chars().all(|ch| ch.is_ascii_digit()) && open > 0 && free {
                forms.push(head);
            }
        }
        for form in forms {
            let key = crate::title_matching::canonical_lookup_key(&form);
            if !key.is_empty() && held.insert(key) {
                added.push(form);
            }
        }
    }
    added
}

/// The names a release writes for a title that its catalog record does not
/// hold, added to every title of `titles` as aliases: its series' scene
/// names ([`scene_aliases_for_title`]), then the written forms of every name
/// ([`written_forms_for_title`]). The persisted name index is written from
/// the same two functions, one title at a time.
///
/// Returns each title's season-scoped lookup keys.
#[cfg(test)]
pub(crate) fn derive_catalog_names(
    titles: &mut [Title],
    reference: &ReferenceNames,
) -> HashMap<String, HashSet<String>> {
    let owned_compact: HashSet<String> = titles
        .iter()
        .flat_map(|title| {
            title_names(title)
                .map(|name| compact_key(&crate::title_matching::canonical_lookup_key(name)))
                .collect::<Vec<_>>()
        })
        .filter(|key| !key.is_empty())
        .collect();
    let mut season_scoped: HashMap<String, HashSet<String>> = HashMap::new();
    for title in titles.iter_mut() {
        if title.facet == MediaFacet::Movie {
            continue;
        }
        let Some(tvdb) =
            crate::acquisition_search_queries::tvdb_id_from_external_ids(&title.external_ids)
        else {
            continue;
        };
        let Some(show) = reference.get(&tvdb).and_then(|names| names.scene.as_ref()) else {
            continue;
        };
        let own: Vec<String> = title_names(title).cloned().collect();
        let own: Vec<&str> = own.iter().map(String::as_str).collect();
        let added = scene_aliases_for_title(&own, show, |compact| owned_compact.contains(compact));
        let added_keys: HashSet<String> = added
            .iter()
            .map(|name| crate::title_matching::canonical_lookup_key(name))
            .collect();
        let scoped: HashSet<String> = season_scoped_keys(&own, show)
            .into_iter()
            .filter(|key| added_keys.contains(key))
            .collect();
        if !scoped.is_empty() {
            season_scoped.insert(title.id.clone(), scoped);
        }
        title.aliases.extend(added);
    }

    let mut key_owners: HashMap<String, HashSet<String>> = HashMap::new();
    for title in titles.iter() {
        for name in title_names(title) {
            key_owners
                .entry(crate::title_matching::canonical_lookup_key(name))
                .or_default()
                .insert(title.id.clone());
        }
    }
    for title in titles.iter_mut() {
        let names: Vec<String> = title_names(title).cloned().collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let title_language = title.metadata_language.clone();
        let tagged: Vec<String> = title
            .tagged_aliases
            .iter()
            .map(|alias| alias.language.clone())
            .collect();
        let languages: Vec<Option<&str>> =
            std::iter::repeat_n(title_language.as_deref(), 1 + title.aliases.len())
                .chain(tagged.iter().map(|language| Some(language.as_str())))
                .collect();
        let added = written_forms_for_title(&title.facet, &names, &languages, |head| {
            key_owners
                .get(head)
                .is_some_and(|owners| owners.iter().any(|owner| owner != &title.id))
        });
        title.aliases.extend(added);
    }
    season_scoped
}

impl TitleMatchFacts {
    /// The facts of `titles`, from their episodes and their series' reference
    /// names. `season_scoped` is what [`derive_catalog_names`] returned.
    pub(crate) fn build<'a>(
        titles: impl IntoIterator<Item = &'a Title>,
        episodes: &HashMap<String, Vec<TitleMatchEpisode>>,
        reference: &ReferenceNames,
        season_scoped: &HashMap<String, HashSet<String>>,
    ) -> Self {
        let mut by_title = HashMap::new();
        for title in titles {
            let mut facts = TitleFacts {
                season_scoped: season_scoped.get(&title.id).cloned().unwrap_or_default(),
                ..TitleFacts::default()
            };
            if title.facet != MediaFacet::Movie {
                let mut years = HashSet::new();
                let mut tops: HashMap<u32, u32> = HashMap::new();
                for episode in episodes.get(&title.id).into_iter().flatten() {
                    let season = number(episode.season_number.as_deref());
                    let episode_number = number(episode.episode_number.as_deref());
                    // A special's air year is not a season's year.
                    if season != Some(0)
                        && let Some(year) = episode
                            .air_date
                            .as_deref()
                            .and_then(|day| day.get(..4))
                            .and_then(|year| year.parse::<i32>().ok())
                    {
                        years.insert(year);
                    }
                    if let (Some(season), Some(episode_number)) = (season, episode_number) {
                        if season > 0 {
                            let top = tops.entry(season).or_default();
                            *top = (*top).max(episode_number);
                        }
                        if let Some(name) = episode.title.as_deref() {
                            let plain = plain_episode_title(name);
                            if !plain.is_empty() {
                                facts.episode_titles.insert((season, episode_number), plain);
                            }
                        }
                    }
                }
                facts.air_years = Some(years);
                facts.season_tops = Some(tops);
                if let Some(names) = crate::acquisition_search_queries::tvdb_id_from_external_ids(
                    &title.external_ids,
                )
                .and_then(|tvdb| reference.get(&tvdb))
                {
                    if let Some(show) = &names.scene {
                        facts.alias_seasons = title_alias_seasons(title, show);
                    }
                    facts.bundle_names = names
                        .scene
                        .iter()
                        .flat_map(|show| show.names.iter().map(|name| name.name.as_str()))
                        .chain(names.season_names.iter().map(|name| name.name.as_str()))
                        .map(|name| {
                            (
                                quote_folded_key(name),
                                crate::title_matching::canonical_lookup_key(name),
                            )
                        })
                        .filter(|(folded, _)| {
                            folded.chars().filter(|ch| ch.is_alphanumeric()).count() >= 6
                        })
                        .collect();
                }
            }
            by_title.insert(title.id.clone(), facts);
        }
        Self { by_title }
    }

    /// The facts of `title_ids` only.
    pub(crate) fn subset<'a>(&self, title_ids: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            by_title: title_ids
                .into_iter()
                .filter_map(|id| Some((id.to_string(), self.by_title.get(id)?.clone())))
                .collect(),
        }
    }

    pub(crate) fn air_years(&self, title_id: &str) -> Option<&HashSet<i32>> {
        self.by_title.get(title_id)?.air_years.as_ref()
    }

    /// Whether a title has every named season and, within it, the highest
    /// named episode. A title with no season table (a movie) never fits.
    pub(crate) fn season_fit(
        &self,
        title_id: &str,
        seasons: &[u32],
        top_episode: Option<u32>,
    ) -> bool {
        let Some(map) = self
            .by_title
            .get(title_id)
            .and_then(|facts| facts.season_tops.as_ref())
        else {
            return false;
        };
        seasons.iter().all(|season| {
            map.get(season)
                .is_some_and(|top| top_episode.is_none_or(|episode| episode <= *top))
        })
    }

    /// A title's episode count outside specials (the sum of each regular
    /// season's highest episode); `None` when the title has no table.
    pub(crate) fn episode_total(&self, title_id: &str) -> Option<u32> {
        self.by_title
            .get(title_id)
            .and_then(|facts| facts.season_tops.as_ref())
            .map(|seasons| {
                seasons
                    .iter()
                    .filter(|(season, _)| **season > 0)
                    .map(|(_, top)| *top)
                    .sum()
            })
    }

    pub(crate) fn episode_title(&self, title_id: &str, season: u32, episode: u32) -> Option<&str> {
        self.by_title
            .get(title_id)?
            .episode_titles
            .get(&(season, episode))
            .map(String::as_str)
    }

    pub(crate) fn alias_seasons(&self, title_id: &str) -> HashMap<String, u32> {
        self.by_title
            .get(title_id)
            .map(|facts| facts.alias_seasons.clone())
            .unwrap_or_default()
    }

    pub(crate) fn alias_season_keys(&self, title_id: &str) -> Vec<String> {
        self.by_title
            .get(title_id)
            .map(|facts| facts.alias_seasons.keys().cloned().collect())
            .unwrap_or_default()
    }

    pub(crate) fn alias_season(&self, title_id: &str, name: &str) -> Option<u32> {
        self.by_title
            .get(title_id)?
            .alias_seasons
            .get(&crate::title_matching::canonical_lookup_key(name))
            .copied()
    }

    /// Whether `title_id` holds any name only as one season's scene name:
    /// without one, [`Self::season_scoped`] is false for every key.
    pub(crate) fn holds_season_scoped(&self, title_id: &str) -> bool {
        self.by_title
            .get(title_id)
            .is_some_and(|facts| !facts.season_scoped.is_empty())
    }

    pub(crate) fn season_scoped(&self, title_id: &str, key: &str) -> bool {
        self.by_title
            .get(title_id)
            .is_some_and(|facts| facts.season_scoped.contains(key))
    }

    /// The one title among `ids` whose longest bundle name found in the
    /// release name is longer than any other title's (quote-folded, matched
    /// as whole words, length counted in letters and digits), and whether the
    /// same title also wins when names are compared as whole lookup-key words
    /// without the fold. Only names longer than the shared key count: the
    /// bare series name settles nothing.
    pub(crate) fn bundle_name_owner(
        &self,
        release_title: &str,
        ids: &[&str],
        shared_key: &str,
    ) -> Option<(String, bool)> {
        let folded_words = format!(" {} ", quote_folded_key(release_title));
        let floor = quote_folded_compact(crate::import_title_resolution::strip_trailing_year_key(
            shared_key,
        ))
        .chars()
        .count();
        let words = format!(
            " {} ",
            crate::title_matching::canonical_lookup_key(release_title)
        );
        let unique = |score: &dyn Fn(&(String, String)) -> Option<usize>| -> Option<&str> {
            let mut best: Vec<(usize, &str)> = ids
                .iter()
                .filter_map(|id| {
                    let top = self
                        .by_title
                        .get(*id)?
                        .bundle_names
                        .iter()
                        .filter_map(score)
                        .filter(|len| *len > floor)
                        .max()?;
                    Some((top, *id))
                })
                .collect();
            best.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
            best.dedup_by(|a, b| a.1 == b.1);
            match best.as_slice() {
                [(_, only)] => Some(*only),
                [(top, first), (next, _), ..] if top > next => Some(*first),
                _ => None,
            }
        };
        let folded = unique(&|(name, _): &(String, String)| {
            folded_words
                .contains(&format!(" {name} "))
                .then(|| quote_folded_compact(name).chars().count())
        })?;
        let plain = unique(&|(_, key): &(String, String)| {
            (!key.is_empty() && words.contains(&format!(" {key} ")))
                .then(|| quote_folded_compact(key).chars().count())
        });
        Some((folded.to_string(), plain == Some(folded)))
    }
}

/// The season each of a title's scene names stands for, by lookup key; the
/// title's own main name stands for none.
pub(crate) fn title_alias_seasons(
    title: &Title,
    show: &SceneNumberingShow,
) -> HashMap<String, u32> {
    let canonical = crate::title_matching::canonical_lookup_key(&title.name);
    scene_name_seasons(show)
        .into_iter()
        .filter(|(key, _)| *key != canonical)
        .filter_map(|(key, season)| Some((key, season?)))
        .collect()
}

/// A series' scene names that each name one season, compacted to letters and
/// digits: seasons from 1, names of three or more letters and digits, and no
/// name the series also uses for every season.
pub(crate) fn scene_season_names(show: &SceneNumberingShow) -> Vec<(String, u32)> {
    let compact = |text: &str| compact_key(&crate::title_matching::canonical_lookup_key(text));
    let series_wide: HashSet<String> = show
        .names
        .iter()
        .filter(|name| name.scene_season.is_none())
        .map(|name| compact(&name.name))
        .filter(|name| name.chars().count() >= 3)
        .collect();
    show.names
        .iter()
        .filter_map(|name| {
            let season = name.scene_season.filter(|season| *season >= 1)?;
            let text = compact(&name.name);
            (text.chars().count() >= 3 && !series_wide.contains(&text))
                .then_some((text, season as u32))
        })
        .collect()
}

#[cfg(test)]
#[path = "match_facts_tests.rs"]
mod match_facts_tests;
