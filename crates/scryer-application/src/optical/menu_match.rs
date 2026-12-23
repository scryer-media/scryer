//! Which episode a menu button names, going by the text read of it.
//!
//! The rule prefers no answer to a wrong one:
//!
//! - The text is compared as a whole with each episode's title, in lower
//!   case and one Unicode form, without punctuation or spaces. A number in
//!   front ("05.", "Episode 5", "第5話") is also tried cut off. A part of a
//!   title is never a match.
//! - A text or title that is empty, one letter long or only a number names
//!   nothing.
//! - Text that is exactly one episode's title names it. Exactly two
//!   episodes' titles names neither.
//! - Else reading errors are allowed for: one letter in six of the shorter
//!   of the two, at most [`MAX_EDITS`], and never in a digit. The closest
//!   title is taken when every other is at least [`CLEAR_MARGIN`] edits
//!   further away. When one is only a single edit further, the number in
//!   front must be the closest episode's own. Two equally close name none,
//!   whatever the number.
//! - Each episode has its stored title and, when the menu is in another
//!   language, its name in that one. The two lists are asked apart. A text
//!   that names different episodes in them, or is torn between two in
//!   either, names none.
//! - A button whose words are painted into its page's frame was read in
//!   several places, and most hold other words or none. When two of them
//!   name different episodes, the place that names one for more of the
//!   page's buttons is taken; when as many, the button names none. So too
//!   when another button of the page names the same episode from a place
//!   that does for more: the words are that one's.
//! - A disc title whose buttons name different episodes gets none, and so
//!   do two disc titles that name the same one.

use std::collections::{HashMap, HashSet};

use scryer_domain::Episode;
use scryer_domain::title_spelling::normalize_title_spelling;

use super::episode_names::{EpisodeName, names_of};
use super::menu::{OpticalDiscMenu, OpticalMenuButton};
use super::menu_painted::OpticalMenuWordsPlace;
use super::suggestions::whole_number;
use crate::library::title_matching::bounded_levenshtein_distance;

/// Letters of a title for each one that may be read wrong.
const LETTERS_PER_EDIT: usize = 6;

/// The most letters that may be read wrong, however long the title.
const MAX_EDITS: usize = 6;

/// How many edits further the next closest title is for the closest to be
/// taken on its own.
const CLEAR_MARGIN: usize = 2;

/// Words that introduce an episode's number, in matching form.
const NUMBER_WORDS: [&str; 36] = [
    "episode",
    "ep",
    "chapter",
    "part",
    "folge",
    "kapitel",
    "teil",
    "episodio",
    "capítulo",
    "capitulo",
    "capitolo",
    "parte",
    "épisode",
    "chapitre",
    "partie",
    "aflevering",
    "hoofdstuk",
    "deel",
    "afsnit",
    "avsnitt",
    "episod",
    "episodul",
    "jakso",
    "osa",
    "epizod",
    "epizoda",
    "epizód",
    "odcinek",
    "díl",
    "bölüm",
    "επεισόδιο",
    "серия",
    "эпизод",
    "глава",
    "серія",
    "епизода",
];

/// What may stand between an episode's number and its title in Japanese,
/// Chinese and Korean.
const COUNTERS: [char; 8] = ['話', '话', '集', '回', '章', '夜', '화', '회'];

const HAN_DIGITS: &str = "〇零一二三四五六七八九十百";

/// A button's text or an episode's title in matching form: the words, and
/// the words without the number in front of them.
struct Form {
    whole: String,
    /// The number in front, when one is and it is written in digits.
    number: Option<u32>,
    /// What follows the number in front.
    rest: Option<String>,
}

impl Form {
    fn of(text: &str) -> Self {
        let words = normalize_title_spelling(text);
        let (number, rest) = match after_number(&words) {
            Some((number, rest)) => (number, Some(rest)),
            None => (None, None),
        };
        Self {
            number,
            rest: rest.filter(|rest| names_something(rest)).map(compact),
            whole: if names_something(&words) {
                compact(&words)
            } else {
                String::new()
            },
        }
    }

    /// The forms that name something, the whole one first.
    fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.whole.as_str())
            .chain(self.rest.as_deref())
            .filter(|name| !name.is_empty())
    }
}

fn compact(words: &str) -> String {
    words.split_whitespace().collect()
}

fn digits(form: &str) -> impl Iterator<Item = char> {
    form.chars().filter(char::is_ascii_digit)
}

/// The number `words` starts with, and what follows it; `None` when they
/// start with none. Digits need a word that introduces them, a counter or a
/// space after them, so "9th" is not one.
fn after_number(words: &str) -> Option<(Option<u32>, &str)> {
    let (introduced, at) = match words.split_once(' ') {
        Some((first, rest)) if NUMBER_WORDS.contains(&first) => (true, rest),
        _ => match words.strip_prefix(['第', '제']) {
            Some(rest) => (true, rest.trim_start()),
            None => (false, words),
        },
    };
    let end = at
        .find(|letter: char| !letter.is_ascii_digit())
        .unwrap_or(at.len());
    if end > 0 {
        let (number, rest) = at.split_at(end);
        let counted = rest.trim_start().strip_prefix(COUNTERS);
        return (introduced || counted.is_some() || rest.is_empty() || rest.starts_with(' '))
            .then(|| (whole_number(Some(number)), counted.unwrap_or(rest).trim()));
    }
    // 第一話: a number, but not one that is compared.
    let rest = at.trim_start_matches(|letter: char| HAN_DIGITS.contains(letter));
    (introduced && rest.len() < at.len())
        .then(|| rest.strip_prefix(COUNTERS))
        .flatten()
        .map(|rest| (None, rest.trim()))
}

/// Whether `words` say more than a number, in at least two letters.
fn names_something(words: &str) -> bool {
    words.chars().filter(|letter| *letter != ' ').count() > 1
        && !words.split(' ').all(|word| {
            NUMBER_WORDS.contains(&word)
                || word.bytes().all(|byte| byte.is_ascii_digit())
                || after_number(word).is_some_and(|(_, rest)| rest.is_empty())
        })
}

/// The episode a text names in one list of titles.
#[derive(Clone, Copy)]
enum Named<'a> {
    /// No title is close enough.
    None,
    /// One is, and another is too close to it to choose.
    Torn,
    One(&'a Episode),
}

impl<'a> Named<'a> {
    /// The episode two lists name together, or the one that only one of
    /// them names.
    fn with(self, other: Self) -> Option<&'a Episode> {
        match (self, other) {
            (Self::Torn, _) | (_, Self::Torn) | (Self::None, Self::None) => None,
            (Self::One(one), Self::None) | (Self::None, Self::One(one)) => Some(one),
            (Self::One(one), Self::One(two)) => (one.id == two.id).then_some(one),
        }
    }
}

/// The episodes of a series by what one list of their titles says, to be
/// asked for each button's text.
struct Titles<'a> {
    /// Each episode whose title names something, with the title's compared
    /// form and its length in letters.
    episodes: Vec<(&'a Episode, String, usize)>,
    /// Compared form to the places in `episodes` that have it.
    exact: HashMap<String, Vec<usize>>,
}

impl<'a> Titles<'a> {
    fn of<'t>(named: impl Iterator<Item = (&'a Episode, &'t str)>) -> Self {
        let mut titles = Self {
            episodes: Vec::new(),
            exact: HashMap::new(),
        };
        for (episode, title) in named {
            let form = Form::of(title).whole;
            if form.is_empty() {
                continue;
            }
            titles
                .exact
                .entry(form.clone())
                .or_default()
                .push(titles.episodes.len());
            let letters = form.chars().count();
            titles.episodes.push((episode, form, letters));
        }
        titles
    }

    /// The stored titles of `episodes`.
    fn stored(episodes: &'a [Episode]) -> Self {
        Self::of(
            episodes
                .iter()
                .filter_map(|episode| Some((episode, episode.title.as_deref()?))),
        )
    }

    /// The names of `episodes` in the menu's language.
    fn in_menu_language(episodes: &'a [Episode], names: &[EpisodeName]) -> Self {
        let names = names_of(episodes, names);
        Self::of(
            episodes
                .iter()
                .enumerate()
                .filter_map(|(at, episode)| Some((episode, *names.get(&at)?))),
        )
    }

    fn named_by(&self, form: &Form) -> Named<'a> {
        let exact: HashSet<usize> = form
            .names()
            .filter_map(|name| self.exact.get(name))
            .flatten()
            .copied()
            .collect();
        if !exact.is_empty() {
            let mut exact = exact
                .into_iter()
                .filter_map(|at| self.episodes.get(at))
                .map(|(episode, ..)| *episode);
            return match (exact.next(), exact.next()) {
                (Some(one), None) => Named::One(one),
                _ => Named::Torn,
            };
        }
        // The closest title, whether it is close enough to be taken, and
        // how far the next one is.
        let mut best: Option<(usize, &'a Episode, bool)> = None;
        let mut next = usize::MAX;
        for (episode, title, letters) in &self.episodes {
            let near = form
                .names()
                .filter_map(|name| {
                    let shorter = name.chars().count().min(*letters);
                    let allowed = (shorter / LETTERS_PER_EDIT).min(MAX_EDITS);
                    bounded_levenshtein_distance(name, title, MAX_EDITS + CLEAR_MARGIN).map(
                        |distance| {
                            let taken = distance <= allowed && digits(name).eq(digits(title));
                            (distance, !taken)
                        },
                    )
                })
                .min();
            let Some((distance, refused)) = near else {
                continue;
            };
            match best {
                Some((closest, ..)) if distance >= closest => next = next.min(distance),
                _ => {
                    next = best.map_or(usize::MAX, |(closest, ..)| closest);
                    best = Some((distance, episode, !refused));
                }
            }
        }
        let Some((distance, episode, true)) = best else {
            return Named::None;
        };
        let margin = next.saturating_sub(distance);
        let numbered =
            form.number.is_some() && form.number == whole_number(episode.episode_number.as_deref());
        if margin >= CLEAR_MARGIN || (margin > 0 && numbered) {
            Named::One(episode)
        } else {
            Named::Torn
        }
    }
}

/// The episode each button names, by its page's number and its own.
pub(super) type ButtonEpisodes = HashMap<(u32, u32), String>;

/// Everything read of a button, with where: its picture's text is on it.
fn texts_of(button: &OpticalMenuButton) -> impl Iterator<Item = (OpticalMenuWordsPlace, &str)> {
    let picture = button.text.as_deref();
    picture
        .map(|text| (OpticalMenuWordsPlace::OnButton, text))
        .into_iter()
        .chain(
            button
                .painted
                .iter()
                .filter_map(|painted| Some((painted.place, painted.text.as_deref()?))),
        )
}

/// The one episode each button of a page names, of those its places do:
/// `claims` holds a button, a place on it and the episode named there.
fn settle<'a>(
    claims: &[(u32, OpticalMenuWordsPlace, &'a Episode)],
) -> impl Iterator<Item = (u32, &'a Episode)> {
    let mut by_place: HashMap<OpticalMenuWordsPlace, usize> = HashMap::new();
    for (_, place, _) in claims {
        *by_place.entry(*place).or_default() += 1;
    }
    let weight = |place| by_place.get(place).copied().unwrap_or_default();
    // The heaviest place that names each episode anywhere on the page.
    let mut of_episode: HashMap<&str, usize> = HashMap::new();
    // Each button's heaviest claim; `None` when two episodes are as heavy.
    let mut of_button: HashMap<u32, (usize, Option<&'a Episode>)> = HashMap::new();
    for &(button, ref place, episode) in claims {
        let weight = weight(place);
        let heaviest = of_episode.entry(episode.id.as_str()).or_default();
        *heaviest = weight.max(*heaviest);
        of_button
            .entry(button)
            .and_modify(|(most, named)| {
                if weight > *most {
                    (*most, *named) = (weight, Some(episode));
                } else if weight == *most && named.is_some_and(|named| named.id != episode.id) {
                    *named = None;
                }
            })
            .or_insert((weight, Some(episode)));
    }
    of_button
        .into_iter()
        .filter_map(move |(button, (weight, named))| {
            let episode = named?;
            (of_episode.get(episode.id.as_str()) == Some(&weight)).then_some((button, episode))
        })
}

/// The episode the text of each button that leads to a disc title names;
/// one whose text names none is left out. `names` are the episodes' names in
/// the menu's language, empty when the stored titles are all there is.
///
/// A menu has at most `MAX_MENU_PICTURES` buttons with text, which bounds
/// how often the series' titles are gone through.
pub(super) fn button_episodes(
    menu: &OpticalDiscMenu,
    episodes: &[Episode],
    names: &[EpisodeName],
) -> ButtonEpisodes {
    let stored = Titles::stored(episodes);
    let translated = Titles::in_menu_language(episodes, names);
    let named_by = |text: &str| {
        let form = Form::of(text);
        stored.named_by(&form).with(translated.named_by(&form))
    };
    let leading: HashSet<(u32, u32)> = menu
        .titles
        .iter()
        .flat_map(|title| &title.buttons)
        .map(|at| (at.page, at.button))
        .collect();
    let mut read: HashMap<&str, Option<&Episode>> = HashMap::new();
    let mut found = ButtonEpisodes::new();
    for page in &menu.pages {
        let mut claims = Vec::new();
        for button in &page.buttons {
            if !leading.contains(&(page.number, button.number)) {
                continue;
            }
            for (place, text) in texts_of(button) {
                if let Some(episode) = *read.entry(text).or_insert_with(|| named_by(text)) {
                    claims.push((button.number, place, episode));
                }
            }
        }
        found.extend(
            settle(&claims).map(|(button, episode)| ((page.number, button), episode.id.clone())),
        );
    }
    found
}

/// The episode each disc title's buttons name, by title id, going by what
/// each button names; a title whose buttons name none, or different ones, is
/// left out, and so are titles that name the same episode.
pub(super) fn episodes_by_title(
    menu: &OpticalDiscMenu,
    named: &ButtonEpisodes,
) -> HashMap<String, String> {
    let mut found: HashMap<String, String> = HashMap::new();
    for title in &menu.titles {
        let named: HashSet<&str> = title
            .buttons
            .iter()
            .filter_map(|at| named.get(&(at.page, at.button)))
            .map(String::as_str)
            .collect();
        let mut named = named.into_iter();
        if let (Some(one), None) = (named.next(), named.next()) {
            found.insert(title.title_id.clone(), one.to_owned());
        }
    }
    keep_single_claims(&mut found);
    found
}

/// Leave out every title whose episode another title has too.
fn keep_single_claims(found: &mut HashMap<String, String>) {
    let mut claims: HashMap<String, usize> = HashMap::new();
    for episode in found.values() {
        *claims.entry(episode.clone()).or_default() += 1;
    }
    found.retain(|_, episode| claims.get(episode) == Some(&1));
}

#[cfg(test)]
#[path = "menu_match_tests.rs"]
mod tests;
