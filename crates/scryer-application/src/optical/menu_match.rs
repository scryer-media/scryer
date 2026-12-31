//! Which episode a menu button names, going by the text read of it.
//!
//! The rule prefers no answer to a wrong one:
//!
//! - The text is compared as a whole with each episode's title, in lower
//!   case and one Unicode form, without punctuation or spaces. A number in
//!   front ("05.", "Episode 5", "第5話") is also tried cut off. A part of a
//!   title is never a match.
//! - A number in front written as an English word ("Episode Nine: ...") is
//!   tried cut off too, after a word that introduces one. The title that
//!   follows is enough to name the episode. "Episode" with such a word must
//!   not say another number than that episode's, in its season or counted
//!   through the series: a text that contradicts itself names none. Numbers
//!   written out in other languages are not read, so such a text is only
//!   compared whole.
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
//! - A button that only leads to another page speaks for the one disc title
//!   that page's buttons play, and only for a suggestion. It says nothing
//!   when they play none or several, when what one of them plays is not
//!   known, or when the title holds several episodes.
//! - A disc title whose buttons name different episodes gets none, and so
//!   do two disc titles that name the same one.

use std::collections::{HashMap, HashSet};

use scryer_domain::Episode;
use scryer_domain::number_words::leading_cardinals;
use scryer_domain::title_spelling::normalize_title_spelling;

use super::episode_names::{EpisodeName, names_of};
use super::menu::{OpticalDiscMenu, OpticalMenuButton, OpticalMenuPage, OpticalMenuTargetKind};
use super::menu_painted::OpticalMenuWordsPlace;
use super::menu_targets::ResolvedMenuTarget;
use super::suggestions::{OpticalEpisodeSuggestionSource, whole_number};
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

/// The English words of [`NUMBER_WORDS`] that a number written out may
/// follow, and whether that number is the episode's: a part's or a chapter's
/// may count something else.
const ENGLISH_NUMBER_WORDS: [(&str, bool); 4] = [
    ("episode", true),
    ("ep", true),
    ("chapter", false),
    ("part", false),
];

/// What may stand between an episode's number and its title in Japanese,
/// Chinese and Korean.
const COUNTERS: [char; 8] = ['話', '话', '集', '回', '章', '夜', '화', '회'];

const HAN_DIGITS: &str = "〇零一二三四五六七八九十百";

/// A button's text or an episode's title in matching form: the words, and
/// the words without the number in front of them.
struct Form {
    whole: String,
    /// The readings of a number in front that leave something to name: one,
    /// or two of a number written out in words.
    numbered: Vec<Numbered>,
}

/// What follows the number in front of a text.
struct Numbered {
    rest: String,
    number: Option<FrontNumber>,
}

/// The number in front of a text, as far as it can be compared.
#[derive(Clone, Copy)]
enum FrontNumber {
    /// In digits: it may be the button's place on the page, so it only ever
    /// supports a title.
    Digits(u32),
    /// Written out after "Episode": it speaks of the episode, so it must not
    /// contradict the title.
    Spelled(u32),
}

impl FrontNumber {
    /// Whether `episode` has another number than the text says it has.
    fn contradicts(self, episode: &Episode) -> bool {
        let Self::Spelled(number) = self else {
            return false;
        };
        let mut known = [
            whole_number(episode.episode_number.as_deref()),
            whole_number(episode.absolute_number.as_deref()),
            episode
                .contiguous_absolute_number
                .and_then(|number| u32::try_from(number).ok()),
        ]
        .into_iter()
        .flatten()
        .peekable();
        known.peek().is_some() && known.all(|known| known != number)
    }

    /// Whether it is `episode`'s number in its season.
    fn is_of(self, episode: &Episode) -> bool {
        let (Self::Digits(number) | Self::Spelled(number)) = self;
        whole_number(episode.episode_number.as_deref()) == Some(number)
    }
}

impl Form {
    fn of(text: &str) -> Self {
        let words = normalize_title_spelling(text);
        let digits = after_number(&words)
            .into_iter()
            .map(|(number, rest)| (number.map(FrontNumber::Digits), rest));
        Self {
            numbered: digits
                .chain(after_written_number(&words))
                .filter(|(_, rest)| names_something(rest))
                .map(|(number, rest)| Numbered {
                    rest: compact(rest),
                    number,
                })
                .collect(),
            whole: if names_something(&words) {
                compact(&words)
            } else {
                String::new()
            },
        }
    }

    /// The forms that name something, the whole one first, each with the
    /// number that was in front of it.
    fn names(&self) -> impl Iterator<Item = (&str, Option<FrontNumber>)> {
        std::iter::once((self.whole.as_str(), None))
            .chain(
                self.numbered
                    .iter()
                    .map(|numbered| (numbered.rest.as_str(), numbered.number)),
            )
            .filter(|(name, _)| !name.is_empty())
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

/// The numbers written out in English words that `words` start with, after
/// a word that introduces one, and what follows each.
fn after_written_number(words: &str) -> impl Iterator<Item = (Option<FrontNumber>, &str)> {
    let introduced = words.split_once(' ').and_then(|(first, rest)| {
        let (_, of_episode) = ENGLISH_NUMBER_WORDS
            .iter()
            .find(|(word, _)| *word == first)?;
        Some((*of_episode, rest))
    });
    introduced.into_iter().flat_map(|(of_episode, rest)| {
        leading_cardinals(rest)
            .map(move |(number, rest)| (of_episode.then_some(FrontNumber::Spelled(number)), rest))
    })
}

/// Whether `words` say more than a number, in at least two letters. "Part
/// Two" does: an episode may have that title.
fn names_something(words: &str) -> bool {
    let episode_number =
        after_written_number(words).any(|(number, rest)| number.is_some() && rest.is_empty());
    !episode_number
        && words.chars().filter(|letter| *letter != ' ').count() > 1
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
        let mut exact: HashSet<usize> = HashSet::new();
        let mut contradicted = false;
        for (name, number) in form.names() {
            for at in self.exact.get(name).into_iter().flatten() {
                let Some((episode, ..)) = self.episodes.get(*at) else {
                    continue;
                };
                if number.is_some_and(|number| number.contradicts(episode)) {
                    contradicted = true;
                } else {
                    exact.insert(*at);
                }
            }
        }
        if contradicted || !exact.is_empty() {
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
                .filter_map(|(name, number)| {
                    let shorter = name.chars().count().min(*letters);
                    let allowed = (shorter / LETTERS_PER_EDIT).min(MAX_EDITS);
                    bounded_levenshtein_distance(name, title, MAX_EDITS + CLEAR_MARGIN).map(
                        |distance| {
                            let taken = distance <= allowed
                                && digits(name).eq(digits(title))
                                && !number.is_some_and(|number| number.contradicts(episode));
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
        let numbered = form
            .names()
            .any(|(_, number)| number.is_some_and(|number| number.is_of(episode)));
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
    // What a Java menu's program wrote itself is no guess at a picture.
    let picture = button.written.as_deref().or(button.text.as_deref());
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

/// The page a button leads to when it does nothing else: every target of it
/// is that page, and it is not the button's own.
pub(super) fn page_linked(page: u32, button: &OpticalMenuButton) -> Option<u32> {
    let mut pages = button.targets.iter().map(|target| match target.resolved {
        ResolvedMenuTarget::Page { page } => Some(page),
        ResolvedMenuTarget::Titles { .. }
        | ResolvedMenuTarget::Menu
        | ResolvedMenuTarget::Unresolved => None,
    });
    let linked = pages.next()??;
    (linked != page && pages.all(|other| other == Some(linked))).then_some(linked)
}

/// The episodes a menu's buttons name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct NamedButtons {
    /// By the buttons that lead to a disc title.
    pub(super) titles: ButtonEpisodes,
    /// By those that only lead to another page ([`page_linked`]). They play
    /// nothing, so they decide neither a split nor a button's target.
    pub(super) links: ButtonEpisodes,
}

/// The episode the text of each button that leads to a disc title names, and
/// of each that leads to another page when `links` asks for them; one whose
/// text names none is left out. `names` are the episodes' names in the
/// menu's language, empty when the stored titles are all there is.
///
/// A menu has at most `MAX_MENU_PICTURES` buttons with text, which bounds
/// how often the series' titles are gone through.
pub(super) fn button_episodes(
    menu: &OpticalDiscMenu,
    episodes: &[Episode],
    names: &[EpisodeName],
    links: bool,
) -> NamedButtons {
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
    let mut found = NamedButtons::default();
    for page in &menu.pages {
        let mut claims = Vec::new();
        let mut by_links = Vec::new();
        let mut linking: HashSet<u32> = HashSet::new();
        for button in &page.buttons {
            let leads = leading.contains(&(page.number, button.number));
            if !leads {
                if !links || page_linked(page.number, button).is_none() {
                    continue;
                }
                linking.insert(button.number);
            }
            for (place, text) in texts_of(button) {
                if let Some(episode) = *read.entry(text).or_insert_with(|| named_by(text)) {
                    let claims = if leads { &mut claims } else { &mut by_links };
                    claims.push((button.number, place, episode));
                }
            }
        }
        let id = |(button, episode): (u32, &Episode)| ((page.number, button), episode.id.clone());
        found.titles.extend(settle(&claims).map(id));
        if !by_links.is_empty() {
            // The page's words are told apart with all of its buttons.
            claims.append(&mut by_links);
            found.links.extend(
                settle(&claims)
                    .filter(|(button, _)| linking.contains(button))
                    .map(id),
            );
        }
    }
    found
}

/// The one title the buttons of a page play, whatever chapter they start it
/// at; `None` when they play none or several, or when one of them may play
/// something the disc does not tell.
fn only_title_played(page: &OpticalMenuPage) -> Option<&str> {
    let mut only: Option<&str> = None;
    for target in page.buttons.iter().flat_map(|button| &button.targets) {
        match &target.resolved {
            ResolvedMenuTarget::Page { .. } | ResolvedMenuTarget::Menu => {}
            ResolvedMenuTarget::Unresolved => match target.kind {
                OpticalMenuTargetKind::Page | OpticalMenuTargetKind::Menu => {}
                OpticalMenuTargetKind::Playlist
                | OpticalMenuTargetKind::Title
                | OpticalMenuTargetKind::Object
                | OpticalMenuTargetKind::Chapter => return None,
            },
            ResolvedMenuTarget::Titles {
                title_ids,
                play_all,
                ..
            } => {
                let [title] = title_ids.as_slice() else {
                    return None;
                };
                if *play_all || only.is_some_and(|only| only != title) {
                    return None;
                }
                only = Some(title);
            }
        }
    }
    only
}

/// The episode a menu names for a disc title, and which of its buttons do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MenuEpisode {
    pub(super) episode_id: String,
    /// At least one, each once.
    pub(super) sources: Vec<OpticalEpisodeSuggestionSource>,
}

/// The episode a menu names for each disc title, by title id: by the buttons
/// that lead to the title, and by those that lead to a page whose buttons
/// play that title and no other, unless it is one of `several`, the titles
/// that hold more than one episode. A title they name none for, or different
/// ones, is left out, and so are titles named for the same episode.
pub(super) fn episodes_by_title(
    menu: &OpticalDiscMenu,
    named: &NamedButtons,
    several: &HashSet<String>,
) -> HashMap<String, MenuEpisode> {
    use OpticalEpisodeSuggestionSource::{MenuPageLink, MenuText};
    // Each title's episode with where it is named; `None` when two are.
    let mut found: HashMap<&str, Option<MenuEpisode>> = HashMap::new();
    let mut name = |title, episode: &str, source| {
        let one = found.entry(title).or_insert_with(|| {
            Some(MenuEpisode {
                episode_id: episode.to_owned(),
                sources: Vec::new(),
            })
        });
        match one {
            Some(one) if one.episode_id == episode => {
                if !one.sources.contains(&source) {
                    one.sources.push(source);
                }
            }
            _ => *one = None,
        }
    };
    for title in &menu.titles {
        for at in &title.buttons {
            if let Some(episode) = named.titles.get(&(at.page, at.button)) {
                name(title.title_id.as_str(), episode, MenuText);
            }
        }
    }
    if !named.links.is_empty() {
        let only: HashMap<u32, &str> = menu
            .pages
            .iter()
            .filter_map(|page| Some((page.number, only_title_played(page)?)))
            .filter(|(_, title)| !several.contains(*title))
            .collect();
        for page in &menu.pages {
            for button in &page.buttons {
                if let Some(episode) = named.links.get(&(page.number, button.number))
                    && let Some(title) =
                        page_linked(page.number, button).and_then(|linked| only.get(&linked))
                {
                    name(title, episode, MenuPageLink);
                }
            }
        }
    }
    // Leave out every title whose episode another title has too.
    let mut claims: HashMap<String, usize> = HashMap::new();
    for one in found.values().flatten() {
        *claims.entry(one.episode_id.clone()).or_default() += 1;
    }
    found
        .into_iter()
        .filter_map(|(title, one)| Some((title.to_owned(), one?)))
        .filter(|(_, one)| claims.get(&one.episode_id) == Some(&1))
        .collect()
}

#[cfg(all(test, unit_test_group = "8"))]
#[path = "menu_match_tests.rs"]
mod tests;
