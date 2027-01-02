//! Decides whether a Blu-ray or DVD disc says, on its own, which title is
//! the film and which streams it has. Anything short of that is a hold for
//! review.
//!
//! The rules read only what the disc reader reported; nothing here touches
//! the disk.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};

use scryer_domain::OpticalDiscType;
use scryer_media_types::{
    DiscIndex, DiscMetadata, DiscSegment, DiscStreamTable, DiscTableStream, DiscTitle,
    DvdNavigationWarning, ProbeStatus, warning,
};
use serde_json::{Value, json};

use super::disc_files::{DiscFiles, dvd_title_set, plays_on, sectors_read_past};
use super::disc_pieces::{SAME_START_SECONDS, is_chapter_piece};
use super::disc_segments::{SAME_TIME_SECONDS, filler_endings, without_filler};
use super::discs::disc_type;
use crate::error_reasons::disc::{DiscHoldReason, DiscImportReason};
use crate::error_reasons::import as reason;

/// A title shorter than this is not a film.
const MIN_FILM_SECONDS: f64 = 40.0 * 60.0;
/// The shortest title a series disc lists as one that could hold an
/// episode when Scryer knows no runtime for the series' episodes. It only
/// shortens the list: a title reached another way, by a menu button or by
/// its id, is offered whatever its length.
const DEFAULT_EPISODE_FLOOR_SECONDS: f64 = 5.0 * 60.0;
/// More long titles than this is a disc that hides its film among copies.
const MAX_CANDIDATES: usize = 20;
/// Two different titles this close in length cannot be told apart.
const SIMILAR_LENGTH: f64 = 0.10;
/// How far the film may be from the runtime Scryer knows for the movie.
const RUNTIME_BAND: f64 = 0.15;
/// How far a looked-up title's length may be from the local playlist's.
const LOOKUP_DURATION_SLACK_SECONDS: f64 = 1.0;

/// Blu-ray coding types the remux carries over.
const AUDIO_CODING_TYPES: [u8; 7] = [0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86];
const PRESENTATION_GRAPHICS: u8 = 0x90;

/// Whether the disc reader read the disc as a DVD.
pub(crate) fn is_dvd(disc: &DiscMetadata) -> bool {
    disc_type(disc) == Some(OpticalDiscType::Dvd)
}

/// Whether the disc is one whose titles can be copied.
fn copyable_format(disc: &DiscMetadata) -> bool {
    disc_type(disc).is_some()
}

/// What a disc lookup says the film is.
///
/// The caller has already checked that the record matches this disc's
/// content, belongs to this movie, and names exactly one main title.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LookedUpTitle {
    /// The playlist id, as the disc reader reports title ids.
    pub(crate) title_id: String,
    /// The clips the record says the title plays, in order, by clip number.
    pub(crate) clips: Vec<u32>,
    pub(crate) duration_seconds: f64,
}

/// What is known about the film from outside the disc.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct DiscEvidence<'a> {
    /// The movie's runtime, when Scryer has one.
    pub(crate) runtime_seconds: Option<f64>,
    /// A disc lookup's answer, when there is one.
    pub(crate) lookup: Option<&'a LookedUpTitle>,
}

/// How the film's title was established.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClearBy {
    Lookup,
    DiscEvidence,
    /// The operator picked the title.
    Operator,
}

/// The film's title and its streams, in the order a player numbers them.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DiscChoice {
    pub(crate) title_id: String,
    pub(crate) by: ClearBy,
    pub(crate) video: DiscTableStream,
    pub(crate) audio: Vec<DiscTableStream>,
    pub(crate) subtitles: Vec<DiscTableStream>,
}

/// Why a disc waits for review: a reason and its facts.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DiscHold {
    pub(crate) reason: DiscHoldReason,
    pub(crate) facts: Vec<(&'static str, Value)>,
}

impl DiscHold {
    pub(crate) fn new(reason: impl Into<DiscHoldReason>) -> Self {
        Self {
            reason: reason.into(),
            facts: Vec::new(),
        }
    }

    pub(crate) fn fact(mut self, key: &'static str, value: Value) -> Self {
        self.facts.push((key, value));
        self
    }

    /// The facts as the JSON object stored beside the reason; `None` when
    /// there are none.
    pub(crate) fn facts_json(&self) -> Option<String> {
        (!self.facts.is_empty()).then(|| {
            let object: serde_json::Map<String, Value> = self
                .facts
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone()))
                .collect();
            Value::Object(object).to_string()
        })
    }
}

/// The film's title and streams, or the reason the disc is held.
pub(crate) fn decide(
    disc: &DiscMetadata,
    evidence: &DiscEvidence<'_>,
) -> Result<DiscChoice, DiscHold> {
    if !copyable_format(disc) {
        return Err(DiscHold::new(DiscImportReason::FormatUnsupported)
            .fact(reason::DISC_FORMAT_FACT, json!(disc.disc_type)));
    }
    // A DVD has no Blu-ray index; its titles are the video manager's.
    let index = disc.index.as_ref();
    if index.is_none() && !is_dvd(disc) {
        return Err(DiscHold::new(DiscImportReason::NavigationIncomplete));
    }
    // A playlist that could not be read has no length, so it cannot be ruled
    // out as the film.
    if let Some(title) = disc
        .titles
        .iter()
        .find(|title| title.report.status == ProbeStatus::Malformed)
    {
        return Err(DiscHold::new(DiscImportReason::NavigationIncomplete)
            .fact(reason::DISC_TITLE_FACT, json!(title.id)));
    }
    let long = |title: &&DiscTitle| seconds(title) >= MIN_FILM_SECONDS;
    if let Some(title) = disc
        .titles
        .iter()
        .filter(long)
        .find(|title| title.report.status == ProbeStatus::Encrypted)
    {
        return Err(DiscHold::new(DiscImportReason::Scrambled)
            .fact(reason::DISC_TITLE_FACT, json!(title.id)));
    }

    let candidates = film_candidates(disc);
    // A DVD title whose play order is unknown has no length to compare, so
    // only a lookup that names another title rules it out as the film.
    let unordered = disc.titles.iter().find(|title| play_order_unknown(title));
    let unclear = || {
        let hold = DiscHold::new(DiscImportReason::TitleUnclear)
            .fact(reason::DISC_CANDIDATE_COUNT_FACT, json!(candidates.len()))
            .fact(
                reason::DISC_TOP_DURATIONS_FACT,
                json!(
                    candidates
                        .iter()
                        .take(2)
                        .map(|title| seconds(title).round() as u64)
                        .collect::<Vec<_>>()
                ),
            );
        match unordered {
            Some(title) => hold.fact(reason::DISC_TITLE_FACT, json!(title.id)),
            None => hold,
        }
    };
    if candidates.is_empty() {
        return Err(
            match disc.titles.iter().filter(long).find(|t| is_still(t)) {
                Some(still) => DiscHold::new(DiscImportReason::StillOrInteractive)
                    .fact(reason::DISC_TITLE_FACT, json!(still.id)),
                None => unclear(),
            },
        );
    }
    if candidates.len() > MAX_CANDIDATES {
        return Err(unclear());
    }
    // Titles that play the same clips are one film offered with different
    // stream lists. The film is the offer that holds every stream of the
    // others; a disc with no such offer does not say which to copy.
    let offers = offers(&candidates);
    // Longest first, as the candidates are.
    let mut films: Vec<&DiscTitle> = Vec::with_capacity(offers.len());
    for offer in &offers {
        let Some(fullest) = fullest(offer) else {
            return Err(unclear());
        };
        films.push(fullest);
    }
    // Different cuts, or copies made to hide the film.
    for pair in films.windows(2) {
        if seconds(pair[0]) - seconds(pair[1]) <= seconds(pair[0]) * SIMILAR_LENGTH {
            return Err(unclear());
        }
    }

    let looked_up = evidence.lookup.and_then(|lookup| {
        let named = candidates.iter().copied().find(|title| {
            title.id == lookup.title_id
                && clips(title)
                    .map(clip_number)
                    .eq(lookup.clips.iter().copied().map(Some))
                && (seconds(title) - lookup.duration_seconds).abs() <= LOOKUP_DURATION_SLACK_SECONDS
        })?;
        // The record names the film; the copy takes its fullest offer.
        films
            .iter()
            .copied()
            .find(|film| clips(film).eq(clips(named)))
    });
    let (film, by) = match looked_up {
        Some(title) => (title, ClearBy::Lookup),
        None => {
            if unordered.is_some() {
                return Err(unclear());
            }
            let java = index.is_some_and(|index| {
                index
                    .first_play
                    .iter()
                    .chain(&index.titles)
                    .any(|entry| entry.java_object.is_some())
            });
            if java {
                return Err(DiscHold::new(DiscImportReason::BdjUnresolved));
            }
            let film = films[0];
            // A Blu-ray starts the film through any of its offers. A DVD's
            // titles are each reachable from its menus; the commands that
            // pick one are not followed, so its film must stand out by
            // length alone.
            let started = match index {
                Some(index) => {
                    let playlists = started_playlists(disc, index);
                    offers[0].iter().any(|(title, _)| {
                        title
                            .id
                            .parse()
                            .is_ok_and(|playlist: u32| playlists.contains(&playlist))
                    })
                }
                None => true,
            };
            // A long title left out for a still or a play item mediaprobe
            // cannot read may still be the film, so it competes here as any
            // other title does. One that repeats a clip is a loop, not a film,
            // and a play item's own title is part of its playlist.
            let doubtful: Vec<&DiscTitle> = disc
                .titles
                .iter()
                .filter(long)
                .filter(|title| {
                    title.part_of.is_none() && !could_be_film(title) && !repeats_a_clip(title)
                })
                .collect();
            // With a known runtime the film is the only title near it; with
            // none it is the only long title the disc has.
            let stands_out = match evidence.runtime_seconds {
                Some(runtime) => {
                    let near = |title: &DiscTitle| {
                        runtime > 0.0 && (seconds(title) - runtime).abs() <= runtime * RUNTIME_BAND
                    };
                    near(film) && !films[1..].iter().chain(&doubtful).any(|other| near(other))
                }
                None => films.len() == 1 && doubtful.is_empty(),
            };
            if !(started && stands_out) {
                return Err(unclear());
            }
            (film, ClearBy::DiscEvidence)
        }
    };
    if film.angle_count > 1 {
        return Err(DiscHold::new(DiscImportReason::MultiAngle)
            .fact(reason::DISC_ANGLE_COUNT_FACT, json!(film.angle_count)));
    }

    let table = title_streams(disc, film)?;
    Ok(DiscChoice {
        title_id: film.id.clone(),
        by,
        video: table.video[0].clone(),
        audio: table.audio.clone(),
        subtitles: table.subtitles.clone(),
    })
}

/// The film's title and streams: the title `picked` names, by its id or one
/// of its aliases, or [`decide`]'s choice when nothing is picked. A picked
/// title passes the same stream checks; one the disc does not have is held
/// with [`media::REQUESTED_DISC_TITLE_DOES_NOT_EXIST`](DiscImportReason::RequestedTitleMissing).
pub(crate) fn film_title(
    disc: &DiscMetadata,
    evidence: &DiscEvidence<'_>,
    picked: Option<&str>,
) -> Result<DiscChoice, DiscHold> {
    let Some(picked) = picked else {
        return decide(disc, evidence);
    };
    if !copyable_format(disc) {
        return Err(DiscHold::new(DiscImportReason::FormatUnsupported)
            .fact(reason::DISC_FORMAT_FACT, json!(disc.disc_type)));
    }
    let Some(film) = find_title(disc, picked) else {
        return Err(DiscHold::new(DiscImportReason::RequestedTitleMissing)
            .fact(reason::DISC_TITLE_FACT, json!(picked)));
    };
    match film.report.status {
        ProbeStatus::Encrypted => {
            return Err(DiscHold::new(DiscImportReason::Scrambled)
                .fact(reason::DISC_TITLE_FACT, json!(film.id)));
        }
        ProbeStatus::Malformed => {
            return Err(DiscHold::new(DiscImportReason::NavigationIncomplete)
                .fact(reason::DISC_TITLE_FACT, json!(film.id)));
        }
        _ => {}
    }
    if film.angle_count > 1 {
        return Err(DiscHold::new(DiscImportReason::MultiAngle)
            .fact(reason::DISC_ANGLE_COUNT_FACT, json!(film.angle_count)));
    }
    let table = title_streams(disc, film)?;
    Ok(DiscChoice {
        title_id: film.id.clone(),
        by: ClearBy::Operator,
        video: table.video[0].clone(),
        audio: table.audio.clone(),
        subtitles: table.subtitles.clone(),
    })
}

/// Whether one of the disc's titles is long enough to be a film and plays
/// pictures rather than a still or a menu, or is a DVD title of unknown play
/// order, whose length is not known. A download with several discs for which
/// this holds does not say which disc is the film.
pub(crate) fn could_hold_film(disc: &DiscMetadata) -> bool {
    disc.titles
        .iter()
        .any(|title| could_be_film(title) || play_order_unknown(title))
}

/// The disc title `id` names, by its id or one of its aliases.
pub(crate) fn find_title<'a>(disc: &'a DiscMetadata, id: &str) -> Option<&'a DiscTitle> {
    disc.titles
        .iter()
        .find(|title| title.id == id || title.aliases.iter().any(|alias| alias == id))
}

/// A title that could be the film, with the titles that play the same clips.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FilmCandidate<'a> {
    pub(crate) title: &'a DiscTitle,
    /// The other candidates that play exactly the same clips, longest first.
    pub(crate) same_clips_as: Vec<&'a str>,
    /// Among this title and `same_clips_as`, the one whose streams hold
    /// every other's: the one [`decide`] copies. `None` when the title shares
    /// its clips with no other candidate, or no offer holds every stream.
    pub(crate) fullest_of_same_clips: Option<&'a str>,
}

/// Every title that could be the film, as [`decide`] weighs them: long
/// enough, playable, not a still and not a loop. Longest first; equal
/// lengths keep the disc's order.
pub(crate) fn candidates(disc: &DiscMetadata) -> Vec<FilmCandidate<'_>> {
    with_same_clips(film_candidates(disc))
}

/// The shortest title a series disc lists, in seconds, for the series being
/// imported: half the shortest runtime Scryer knows among its episodes
/// outside season 0, so a short episode is still listed while menu loops,
/// trailers and extras are not. [`DEFAULT_EPISODE_FLOOR_SECONDS`] when no
/// such runtime is known. `shortest_by_season` is each season's number, as
/// stored, with its shortest known runtime in seconds; a runtime of zero or
/// less is not known.
pub(crate) fn episode_floor_seconds(shortest_by_season: &[(Option<String>, i64)]) -> f64 {
    let specials = |season: &Option<String>| {
        season
            .as_deref()
            .and_then(|number| number.trim().parse::<i64>().ok())
            == Some(0)
    };
    shortest_by_season
        .iter()
        .filter(|(season, runtime)| *runtime > 0 && !specials(season))
        .map(|(_, runtime)| *runtime)
        .min()
        .map_or(DEFAULT_EPISODE_FLOOR_SECONDS, |runtime| {
            runtime as f64 / 2.0
        })
}

/// Every title of a series disc that could hold an episode: at least
/// `floor_seconds` long ([`episode_floor_seconds`]), playable, not a still
/// and not a loop. In the disc's order, the titles the disc reader made of
/// a playlist's items right after that playlist, in item order.
pub(crate) fn episode_candidates(
    disc: &DiscMetadata,
    floor_seconds: f64,
) -> Vec<FilmCandidate<'_>> {
    with_same_clips(in_disc_order(episode_titles(disc, floor_seconds)))
}

/// The titles of a series disc that could hold an episode, as
/// [`episode_candidates`] lists them, in the disc's own order. A run of a
/// title's chapters is one whatever its length: the disc's menu or the
/// operator made it.
pub(crate) fn episode_titles(
    disc: &DiscMetadata,
    floor_seconds: f64,
) -> impl Iterator<Item = &DiscTitle> {
    disc.titles
        .iter()
        .filter(move |title| long_enough(title, floor_seconds) && could_be_offered(title))
}

/// Whether a title is as long as an episode, or was made as one.
fn long_enough(title: &DiscTitle, floor_seconds: f64) -> bool {
    seconds(title) >= floor_seconds || is_chapter_piece(title)
}

/// The titles of a series disc that hold, or may hold, several episodes: the
/// play-alls among all titles as long as an episode, those that cannot be
/// offered included, and the titles listed with parts.
pub(crate) fn titles_of_several(disc: &DiscMetadata, floor_seconds: f64) -> HashSet<String> {
    let long: Vec<&DiscTitle> = disc
        .titles
        .iter()
        .filter(|title| long_enough(title, floor_seconds))
        .collect();
    // Sure or possible, it holds several.
    let play_alls = series_play_alls(&long, &MenuPlayAlls::default());
    let split = long
        .iter()
        .filter(|title| is_chapter_piece(title))
        .filter_map(|title| Some(title.part_of.as_ref()?.title_id.as_str()));
    play_alls
        .sure
        .into_iter()
        .chain(play_alls.possible)
        .chain(split)
        .map(str::to_owned)
        .collect()
}

/// Why a title is not offered for import, whatever its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TitleWithheld {
    /// The disc reader could not tell what it plays.
    Unsupported,
    /// It is a still.
    Still,
    /// It plays one of its clips more than once: a loop.
    RepeatsClip,
}

fn withheld(title: &DiscTitle) -> Option<TitleWithheld> {
    if title.report.status == ProbeStatus::Unsupported {
        Some(TitleWithheld::Unsupported)
    } else if is_still(title) {
        Some(TitleWithheld::Still)
    } else if repeats_a_clip(title) {
        Some(TitleWithheld::RepeatsClip)
    } else {
        None
    }
}

/// The titles of a series disc as long as an episode that
/// [`episode_titles`] leaves out, each with why, in the disc's own order.
/// One whose length is not known is not among them.
pub(crate) fn withheld_titles(
    disc: &DiscMetadata,
    floor_seconds: f64,
) -> impl Iterator<Item = (&DiscTitle, TitleWithheld)> {
    disc.titles
        .iter()
        .filter(move |title| seconds(title) >= floor_seconds)
        .filter_map(|title| Some((title, withheld(title)?)))
}

/// The titles `ids` name, by id or alias, that could be offered at all:
/// playable, not a still and not a loop. Each once, in the disc's order as
/// [`episode_candidates`] gives it.
pub(crate) fn named_candidates<'a>(
    disc: &'a DiscMetadata,
    ids: &[String],
) -> Vec<FilmCandidate<'a>> {
    let named: HashSet<*const DiscTitle> = ids
        .iter()
        .filter_map(|id| find_title(disc, id))
        .map(std::ptr::from_ref)
        .collect();
    with_same_clips(in_disc_order(disc.titles.iter().filter(|title| {
        named.contains(&std::ptr::from_ref(*title)) && could_be_offered(title)
    })))
}

/// Whether a title could be offered for import at all, whatever its length.
pub(crate) fn could_be_offered(title: &DiscTitle) -> bool {
    withheld(title).is_none()
}

/// `titles` in the disc's order, each title the disc reader made of a
/// playlist's item right after that playlist, in item order; one whose
/// playlist is not among them stays where it is.
fn in_disc_order<'a>(titles: impl Iterator<Item = &'a DiscTitle>) -> Vec<&'a DiscTitle> {
    let titles: Vec<&DiscTitle> = titles.collect();
    let listed: HashSet<&str> = titles
        .iter()
        .filter(|title| title.part_of.is_none())
        .map(|title| title.id.as_str())
        .collect();
    let mut by_parent: HashMap<&str, Vec<&DiscTitle>> = HashMap::new();
    for title in &titles {
        if let Some(of) = &title.part_of
            && listed.contains(of.title_id.as_str())
        {
            by_parent
                .entry(of.title_id.as_str())
                .or_default()
                .push(title);
        }
    }
    let mut ordered = Vec::with_capacity(titles.len());
    for title in &titles {
        match &title.part_of {
            // Listed with its playlist.
            Some(of) if listed.contains(of.title_id.as_str()) => {}
            Some(_) => ordered.push(*title),
            None => {
                ordered.push(*title);
                if let Some(mut parts) = by_parent.remove(title.id.as_str()) {
                    parts.sort_by_key(|part| part.part_of.as_ref().map(|of| of.item));
                    ordered.extend(parts);
                }
            }
        }
    }
    ordered
}

/// `candidates`, in their order, each with the others that play the same
/// clips.
fn with_same_clips(candidates: Vec<&DiscTitle>) -> Vec<FilmCandidate<'_>> {
    let position: HashMap<*const DiscTitle, usize> = candidates
        .iter()
        .enumerate()
        .map(|(at, title)| (std::ptr::from_ref::<DiscTitle>(title), at))
        .collect();
    let mut found: Vec<(usize, FilmCandidate<'_>)> = Vec::with_capacity(candidates.len());
    for offer in offers(&candidates) {
        let fullest = (offer.len() > 1)
            .then(|| fullest(&offer))
            .flatten()
            .map(|title| title.id.as_str());
        for (title, _) in &offer {
            found.push((
                position[&std::ptr::from_ref::<DiscTitle>(title)],
                FilmCandidate {
                    title,
                    same_clips_as: offer
                        .iter()
                        .filter(|(other, _)| !std::ptr::eq(*other, *title))
                        .map(|(other, _)| other.id.as_str())
                        .collect(),
                    fullest_of_same_clips: fullest,
                },
            ));
        }
    }
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, candidate)| candidate).collect()
}

/// Whether `title` plays a Dolby Vision enhancement layer sub-path.
pub(crate) fn plays_dolby_vision_layer(title: &DiscTitle) -> bool {
    use crate::transcoding::jobs::disc::SUBPATH_DOLBY_VISION_LAYER;
    title
        .subpaths
        .iter()
        .any(|path| path.kind == SUBPATH_DOLBY_VISION_LAYER)
}

/// Whether `title` could be the film. A title the disc reader made from one
/// play item of a playlist is a part of that playlist, never the film on its
/// own: a film played as several items (seamless branching, a film in
/// parts) is its playlist.
fn could_be_film(title: &DiscTitle) -> bool {
    title.part_of.is_none()
        && seconds(title) >= MIN_FILM_SECONDS
        && title.report.status != ProbeStatus::Unsupported
        && !is_still(title)
        && !repeats_a_clip(title)
}

/// The titles that could be the film, longest first; equal lengths keep the
/// disc's order.
fn film_candidates(disc: &DiscMetadata) -> Vec<&DiscTitle> {
    let mut candidates: Vec<&DiscTitle> = disc.titles.iter().filter(|t| could_be_film(t)).collect();
    candidates.sort_by(|a, b| seconds(b).total_cmp(&seconds(a)));
    candidates
}

/// A title and every stream its tables offer.
type Offer<'a> = (&'a DiscTitle, BTreeSet<(usize, Option<u16>, u8)>);

/// `candidates` grouped by the clips they play: each group is one film
/// offered with different stream lists. Groups, and titles within them,
/// keep the candidates' order.
fn offers<'a>(candidates: &[&'a DiscTitle]) -> Vec<Vec<Offer<'a>>> {
    let mut offers: Vec<Vec<Offer<'a>>> = Vec::new();
    let mut by_clips: HashMap<Vec<&'a str>, usize> = HashMap::with_capacity(candidates.len());
    for &title in candidates {
        let entry = (title, offered(title));
        match by_clips.entry(clips(title).collect()) {
            std::collections::hash_map::Entry::Occupied(found) => offers[*found.get()].push(entry),
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(offers.len());
                offers.push(vec![entry]);
            }
        }
    }
    offers
}

/// The offer whose streams hold every other offer's, the first such.
fn fullest<'a>(offer: &[Offer<'a>]) -> Option<&'a DiscTitle> {
    offer
        .iter()
        .find(|(_, streams)| offer.iter().all(|(_, other)| other.is_subset(streams)))
        .map(|(title, _)| *title)
}

/// The most play items one disc job copies.
const MAX_REMUX_ITEMS: usize = 65_536;

/// The copy of `choice`'s title: its tracks, and per play item the byte range
/// of the clip and how each stream is written. `root` is the disc folder as
/// stored; `stream_dir` and `clip_files` are its `BDMV/STREAM` folder as
/// listed on disk, whose names may differ in case from the disc's own.
///
/// Every item must have a byte range inside one program sequence of its clip
/// ([`DiscImportReason::SeamUnaligned`]) and a clip file in the listing
/// ([`DiscImportReason::StreamsUnclear`]); a layout no source can carry is
/// [`DiscImportReason::LayoutTooLarge`]. A title with a Dolby Vision
/// enhancement layer copies it too, or is held ([`dolby_vision_layer`]).
///
/// A DVD title is copied by [`dvd_remux`]; `stream_dir` and `clip_files`
/// are then its `VIDEO_TS` folder as listed.
pub(crate) fn remux(
    disc: &DiscMetadata,
    choice: &DiscChoice,
    root: String,
    stream_dir: &str,
    clip_files: &[(String, u64)],
) -> Result<crate::transcoding::jobs::disc::DiscRemux, DiscHold> {
    use crate::transcoding::jobs::disc::{
        self, DiscChapter, DiscItem, DiscRemux, DiscStage, DiscTrack, DiscTrackKind, RemuxTrack,
    };
    let Some(film) = disc.titles.iter().find(|title| title.id == choice.title_id) else {
        return Err(DiscHold::new(DiscImportReason::RequestedTitleMissing)
            .fact(reason::DISC_TITLE_FACT, json!(choice.title_id)));
    };
    if is_dvd(disc) {
        return dvd_remux(disc, film, root, stream_dir, clip_files);
    }
    let table = streams(disc, film)?;
    if film.segments.len() > MAX_REMUX_ITEMS || film.play_items.len() != film.segments.len() {
        return Err(DiscHold::new(DiscImportReason::LayoutTooLarge));
    }
    let hold = |item: usize, category: &'static str, position: usize| {
        DiscHold::new(DiscImportReason::StreamsUnclear)
            .fact(reason::DISC_PLAY_ITEM_FACT, json!(item))
            .fact(reason::DISC_STREAM_CATEGORY_FACT, json!(category))
            .fact(reason::DISC_STREAM_POSITION_FACT, json!(position))
    };
    let kinds = [
        DiscTrackKind::Video,
        DiscTrackKind::Audio,
        DiscTrackKind::Subtitle,
    ];
    let mut tracks = Vec::new();
    for ((category, list), kind) in lists(table).into_iter().zip(kinds) {
        for (position, stream) in list.iter().enumerate() {
            let (Some(pid), Some(codec_id)) =
                (stream.pid, disc::matroska_codec_id(stream.coding_type))
            else {
                return Err(hold(0, category, position));
            };
            tracks.push(DiscTrack {
                kind,
                pid,
                coding_type: stream.coding_type,
                codec_id: codec_id.to_owned(),
                language: stream.language.clone(),
            });
        }
    }

    let mut items = Vec::with_capacity(film.segments.len());
    let by_name: HashMap<String, &String> = clip_files
        .iter()
        .map(|(name, _)| (name.to_ascii_lowercase(), name))
        .collect();
    for (at, (segment, play)) in film.segments.iter().zip(&film.play_items).enumerate() {
        let unaligned = || {
            DiscHold::new(DiscImportReason::SeamUnaligned)
                .fact(reason::DISC_PLAY_ITEM_FACT, json!(at))
        };
        let (Some(offset), Some(length), Some(false)) =
            (play.byte_offset, play.byte_length, play.crosses_programs)
        else {
            return Err(unaligned());
        };
        if length == 0 {
            return Err(unaligned());
        }
        if offset.checked_add(length).is_none() {
            return Err(DiscHold::new(DiscImportReason::LayoutTooLarge));
        }
        let wanted = segment
            .path
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let Some(&name) = by_name.get(wanted.as_str()) else {
            return Err(hold(at, "clip", 0));
        };
        // The item's own table: the same streams as the first item's, in the
        // same order, though their packet ids may differ.
        let table = play
            .stream_table
            .and_then(|index| film.stream_tables.get(index as usize))
            .ok_or_else(|| hold(at, "table", 0))?;
        let mut item_tracks = Vec::with_capacity(tracks.len());
        for (category, list) in lists(table) {
            for (position, stream) in list.iter().enumerate() {
                let Some(pid) = stream.pid else {
                    return Err(hold(at, category, position));
                };
                let stream_id = u32::from(pid);
                item_tracks.push(match stream.coding_type {
                    disc::CODING_LPCM => RemuxTrack::Lpcm { stream_id },
                    disc::CODING_TRUEHD => RemuxTrack::Truehd { stream_id },
                    _ => RemuxTrack::Copy { stream_id },
                });
            }
        }
        if item_tracks.len() != tracks.len() {
            return Err(hold(at, "table", item_tracks.len().min(tracks.len())));
        }
        items.push(DiscItem {
            clip_path: format!("{stream_dir}/{name}"),
            offset,
            length,
            continued: Vec::new(),
            in_45k: play.in_time_45k,
            out_45k: play.out_time_45k,
            connection: play.connection_condition,
            tracks: item_tracks,
            carried: None,
        });
    }
    // The enhancement layer is copied last, so the title's own tracks keep
    // the stream indexes they have without it.
    let dolby_vision_layer = dolby_vision_layer(disc, film)?;
    if let Some(pid) = dolby_vision_layer {
        for item in &mut items {
            item.tracks.push(RemuxTrack::Copy {
                stream_id: u32::from(pid),
            });
        }
    }
    let chapters = film
        .chapters
        .iter()
        .filter(|chapter| chapter.start_seconds.is_finite() && chapter.start_seconds >= 0.0)
        .map(|chapter| DiscChapter {
            at_45k: (chapter.start_seconds * 45_000.0).round() as u64,
            name: chapter.title.clone(),
        })
        .collect();
    let end_45k = items
        .iter()
        .map(|item| u64::from(item.out_45k.saturating_sub(item.in_45k)))
        .sum();
    let chapters = kept_chapters(chapters, end_45k);
    Ok(DiscRemux {
        root,
        title_id: film.id.clone(),
        tracks,
        items,
        chapters,
        forced_subtitle: None,
        stage: DiscStage::Remux,
        clip_records: Default::default(),
        appended: 0,
        dolby_vision_layer,
        dvd: None,
        delivered: false,
        worker_copy: None,
        worker_title: None,
    })
}

/// The title's chapter marks, of a title that ends at `end_45k`, without a
/// last one that has less than a second left to it: discs mark their end so,
/// and a player would show it as a chapter with nothing in it. The only
/// chapter stays. The disc's own chapter numbers, which a title is split by,
/// are not these.
fn kept_chapters(
    mut chapters: Vec<crate::transcoding::jobs::disc::DiscChapter>,
    end_45k: u64,
) -> Vec<crate::transcoding::jobs::disc::DiscChapter> {
    const LEAST_45K: u64 = 45_000;
    if chapters.len() > 1
        && chapters
            .last()
            .is_some_and(|last| end_45k.saturating_sub(last.at_45k) < LEAST_45K)
    {
        chapters.pop();
    }
    chapters
}

/// The packet id Blu-ray gives a Dolby Vision enhancement layer.
const DOLBY_VISION_LAYER_PID: u16 = 0x1015;

/// The title `disc_title_id` as one file the disc's read already made of
/// it: what the disc says of its tracks and play items, for the file's name
/// and its plan. No clip is read by it, so a layout [`remux`] cannot copy
/// holds nothing here. A title with a Dolby Vision enhancement layer is
/// known to have one even when the disc is unclear about which stream it is.
pub(crate) fn delivered_title(
    disc: &DiscMetadata,
    disc_title_id: &str,
    root: String,
) -> Result<crate::transcoding::jobs::disc::DiscRemux, DiscHold> {
    use crate::transcoding::jobs::disc::{
        self, DiscItem, DiscRemux, DiscStage, DiscTrack, DiscTrackKind, RemuxTrack,
    };
    let Some(film) = disc.titles.iter().find(|title| title.id == disc_title_id) else {
        return Err(DiscHold::new(DiscImportReason::RequestedTitleMissing)
            .fact(reason::DISC_TITLE_FACT, json!(disc_title_id)));
    };
    let kinds = [
        DiscTrackKind::Video,
        DiscTrackKind::Audio,
        DiscTrackKind::Subtitle,
    ];
    let table = film
        .play_items
        .first()
        .and_then(|item| item.stream_table)
        .and_then(|index| film.stream_tables.get(index as usize));
    let streams: Vec<(DiscTrackKind, &DiscTableStream)> = table
        .map(|table| {
            lists(table)
                .into_iter()
                .zip(kinds)
                .flat_map(|((_, list), kind)| list.iter().map(move |stream| (kind, stream)))
                .collect()
        })
        .unwrap_or_default();
    let tracks = streams
        .iter()
        .filter_map(|(kind, stream)| {
            Some(DiscTrack {
                kind: *kind,
                pid: stream.pid?,
                coding_type: stream.coding_type,
                codec_id: disc::matroska_codec_id(stream.coding_type)?.to_owned(),
                language: stream.language.clone(),
            })
        })
        .collect();
    let item_tracks: Vec<RemuxTrack> = streams
        .iter()
        .filter_map(|(_, stream)| {
            let stream_id = u32::from(stream.pid?);
            Some(match stream.coding_type {
                disc::CODING_LPCM => RemuxTrack::Lpcm { stream_id },
                disc::CODING_TRUEHD => RemuxTrack::Truehd { stream_id },
                _ => RemuxTrack::Copy { stream_id },
            })
        })
        .collect();
    let items: Vec<DiscItem> = film
        .segments
        .iter()
        .zip(&film.play_items)
        .map(|(segment, play)| DiscItem {
            clip_path: segment.path.clone(),
            offset: play.byte_offset.unwrap_or(0),
            length: play.byte_length.unwrap_or(0),
            continued: Vec::new(),
            in_45k: play.in_time_45k,
            out_45k: play.out_time_45k,
            connection: play.connection_condition,
            tracks: item_tracks.clone(),
            carried: None,
        })
        .collect();
    Ok(DiscRemux {
        root,
        title_id: film.id.clone(),
        tracks,
        appended: u32::try_from(items.len()).unwrap_or(u32::MAX),
        items,
        chapters: Vec::new(),
        forced_subtitle: None,
        stage: DiscStage::Remux,
        clip_records: Default::default(),
        dolby_vision_layer: dolby_vision_layer(disc, film).unwrap_or(Some(DOLBY_VISION_LAYER_PID)),
        dvd: None,
        delivered: true,
        worker_copy: None,
        worker_title: None,
    })
}

/// The packet id of `film`'s Dolby Vision enhancement layer; `None` for a
/// title that plays no enhancement-layer sub-path.
///
/// A title that plays one must play exactly one, over the same clips as its
/// play items in the same order, and each item's clip must declare, in the
/// item's program, exactly one HEVC stream besides the item's video, on the
/// same packet id in every clip. Anything else is
/// [`DiscImportReason::DolbyVisionUnclear`]: the layer is never dropped.
fn dolby_vision_layer(disc: &DiscMetadata, film: &DiscTitle) -> Result<Option<u16>, DiscHold> {
    use crate::transcoding::jobs::disc::{CODING_HEVC, SUBPATH_DOLBY_VISION_LAYER};
    let mut paths = film
        .subpaths
        .iter()
        .filter(|path| path.kind == SUBPATH_DOLBY_VISION_LAYER);
    let Some(path) = paths.next() else {
        return Ok(None);
    };
    let unclear = |check: &'static str| {
        DiscHold::new(DiscImportReason::DolbyVisionUnclear)
            .fact(reason::DISC_DOLBY_VISION_CHECK_FACT, json!(check))
    };
    if paths.next().is_some() {
        return Err(unclear("layer_paths"));
    }
    if path.clips.len() != film.segments.len()
        || !path
            .clips
            .iter()
            .zip(clips(film))
            .all(|(layer, main)| layer.eq_ignore_ascii_case(main))
    {
        return Err(unclear("layer_clips"));
    }
    let wanted: HashSet<&str> = clips(film).collect();
    let declared: HashMap<&str, &scryer_media_types::DiscClip> = disc
        .clips
        .iter()
        .filter(|clip| wanted.contains(clip.path.as_str()))
        .map(|clip| (clip.path.as_str(), clip))
        .collect();
    let mut layer: Option<u16> = None;
    for (at, (segment, play)) in film.segments.iter().zip(&film.play_items).enumerate() {
        let at_item =
            |check: &'static str| unclear(check).fact(reason::DISC_PLAY_ITEM_FACT, json!(at));
        let video = play
            .stream_table
            .and_then(|index| film.stream_tables.get(index as usize))
            .and_then(|table| table.video.first())
            .and_then(|stream| stream.pid);
        let program = play.program.and_then(|program| {
            declared
                .get(segment.path.as_str())?
                .programs
                .get(program as usize)
        });
        let (Some(video), Some(program)) = (video, program) else {
            return Err(at_item("layer_stream"));
        };
        let mut others = program
            .streams
            .iter()
            .filter(|stream| stream.coding_type == CODING_HEVC && stream.pid != video);
        let (Some(stream), None) = (others.next(), others.next()) else {
            return Err(at_item("layer_stream"));
        };
        match layer {
            None => layer = Some(stream.pid),
            Some(pid) if pid != stream.pid => return Err(at_item("layer_packet_id")),
            Some(_) => {}
        }
    }
    Ok(layer)
}

/// The playlists the disc can start from its first title or its first-play
/// entry, by playlist number: those the two entries' movie objects name, and
/// those of every object and title they jump to. The commands are not run,
/// so a playlist here is one the disc holds a command for, not one it is
/// sure to play.
fn started_playlists(disc: &DiscMetadata, index: &DiscIndex) -> HashSet<u32> {
    let mut playlists = HashSet::new();
    let mut visited = HashSet::new();
    let mut pending: Vec<u32> = index
        .first_play
        .iter()
        .chain(index.titles.first())
        .filter_map(|entry| entry.movie_object)
        .map(u32::from)
        .collect();
    while let Some(at) = pending.pop() {
        if !visited.insert(at) {
            continue;
        }
        let Some(object) = disc.movie_objects.get(at as usize) else {
            continue;
        };
        playlists.extend(&object.playlists);
        pending.extend(&object.objects);
        pending.extend(object.titles.iter().filter_map(|title| {
            let entry = match *title {
                0 => index.top_menu.as_ref(),
                0xffff => index.first_play.as_ref(),
                number => index.titles.get(number as usize - 1),
            };
            entry?.movie_object.map(u32::from)
        }));
    }
    playlists
}

/// One clip range a title plays: the clip, where it starts and ends.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PlayedRange {
    pub clip: String,
    pub in_seconds: f64,
    pub out_seconds: f64,
}

/// The clip ranges `title` plays. The first angle stands for the title;
/// another angle plays the same story.
pub(crate) fn played_ranges(title: &DiscTitle) -> Vec<PlayedRange> {
    ranges_of(&title.segments)
}

fn ranges_of(segments: &[DiscSegment]) -> Vec<PlayedRange> {
    let angle = segments.iter().map(|segment| segment.angle).min();
    segments
        .iter()
        .filter(|segment| Some(segment.angle) == angle)
        .map(|segment| PlayedRange {
            clip: segment.path.clone(),
            in_seconds: segment.in_seconds,
            out_seconds: segment.out_seconds,
        })
        .collect()
}

/// Whether every range of `inner` lies within one range of `outer` on the
/// same clip.
pub(crate) fn covers(outer: &[PlayedRange], inner: &[PlayedRange]) -> bool {
    !inner.is_empty()
        && inner.iter().all(|range| {
            outer.iter().any(|around| {
                around.clip == range.clip
                    && around.in_seconds <= range.in_seconds + SAME_TIME_SECONDS
                    && range.out_seconds <= around.out_seconds + SAME_TIME_SECONDS
            })
        })
}

/// The titles of a series disc that play its other titles one after
/// another, by id.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct SeriesPlayAlls<'a> {
    /// Three titles or more, or two that the menu plays together and each on
    /// its own: never offered, as its episodes are the titles it plays.
    pub sure: HashSet<&'a str>,
    /// Two titles: a play-all of two episodes, or one long episode the disc
    /// also lists in two halves. The disc cannot tell; the operator does.
    pub possible: HashSet<&'a str>,
}

/// The play-alls of a disc's menu: for each, the titles it plays, in order,
/// every one of which the menu also starts on its own. Two halves of one
/// long episode have no buttons of their own. Empty without a menu.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct MenuPlayAlls(pub Vec<Vec<String>>);

/// The most of a play-all's length no title it plays accounts for: a logo or
/// a warning between two episodes.
const PLAY_ALL_UNACCOUNTED: f64 = 0.1;

/// The most range comparisons one disc's play-alls are looked for with. A
/// disc made of thousands of playlists of the same clips is left unmarked
/// past them; nothing is refused for it.
const PLAY_ALL_COMPARISONS: usize = 4_000_000;

/// The titles among `offered`, the titles a series disc offers, that play
/// two or more others whole, in order and without overlap, with next to
/// nothing left over. `menu` makes one of two titles sure. Two titles that play the same are duplicates, not a
/// play-all of each other. The filler cell every title of a DVD's title set
/// ends with is no part of any of them.
pub(crate) fn series_play_alls<'a>(
    offered: &[&'a DiscTitle],
    menu: &MenuPlayAlls,
) -> SeriesPlayAlls<'a> {
    let filler = filler_endings(offered);
    let ranges: Vec<Vec<PlayedRange>> = offered
        .iter()
        .map(|title| ranges_of(without_filler(title, &filler)))
        .collect();
    let mut by_first_clip: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, played) in ranges.iter().enumerate() {
        if let Some(first) = played.first() {
            by_first_clip
                .entry(first.clip.as_str())
                .or_default()
                .push(at);
        }
    }
    let played_by_menu = played_by_menu(menu, offered, &ranges);
    let mut found = SeriesPlayAlls::default();
    let mut left = PLAY_ALL_COMPARISONS;
    for (at, title) in offered.iter().enumerate() {
        let Some(played) = titles_played(at, &ranges, &by_first_clip, &mut left) else {
            break;
        };
        match played {
            0 | 1 => {}
            2 if !played_by_menu
                .iter()
                .any(|played| same_ranges(played, &ranges[at])) =>
            {
                found.possible.insert(title.id.as_str());
            }
            _ => {
                found.sure.insert(title.id.as_str());
            }
        }
    }
    found
}

/// What each play-all of `menu` plays, from the `ranges` of `offered`; one
/// with a title that is not offered is left out.
fn played_by_menu<'r>(
    menu: &MenuPlayAlls,
    offered: &[&DiscTitle],
    ranges: &'r [Vec<PlayedRange>],
) -> Vec<Vec<&'r PlayedRange>> {
    if menu.0.is_empty() {
        return Vec::new();
    }
    let by_id: HashMap<&str, &Vec<PlayedRange>> = offered
        .iter()
        .zip(ranges)
        .map(|(title, ranges)| (title.id.as_str(), ranges))
        .collect();
    menu.0
        .iter()
        .filter_map(|titles| {
            let played: Vec<_> = titles
                .iter()
                .map(|id| by_id.get(id.as_str()).copied())
                .collect::<Option<_>>()?;
            Some(played.into_iter().flatten().collect())
        })
        .collect()
}

fn same_ranges(played: &[&PlayedRange], title: &[PlayedRange]) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= SAME_TIME_SECONDS;
    played.len() == title.len()
        && played.iter().zip(title).all(|(a, b)| {
            a.clip == b.clip
                && near(a.in_seconds, b.in_seconds)
                && near(a.out_seconds, b.out_seconds)
        })
}

/// How many other titles the title at `at` plays one after another, when
/// they account for it; 0 when they do not. `None` once `left` is used up.
fn titles_played(
    at: usize,
    ranges: &[Vec<PlayedRange>],
    by_first_clip: &HashMap<&str, Vec<usize>>,
    left: &mut usize,
) -> Option<usize> {
    let outer = &ranges[at];
    let ticks = |seconds: f64| (seconds * 1000.0).round() as i64;
    // Where each range starts on the title's own timeline.
    let mut starts = Vec::with_capacity(outer.len());
    let mut length = 0;
    for range in outer {
        starts.push(length);
        length += ticks(range.out_seconds - range.in_seconds).max(0);
    }
    let same = ticks(SAME_TIME_SECONDS);
    // Each title it plays whole, as the stretch of its timeline it fills.
    // Its ends are taken from the title's own ranges where they meet, so
    // stretches that follow one another touch.
    let mut stretches: Vec<(i64, i64)> = Vec::new();
    for (from, range) in outer.iter().enumerate() {
        let Some(others) = by_first_clip.get(range.clip.as_str()) else {
            continue;
        };
        for other in others {
            if *other == at {
                continue;
            }
            let inner = &ranges[*other];
            *left = left.checked_sub(1)?;
            let Some(within) = outer.get(from..from + inner.len()) else {
                continue;
            };
            let last = inner.len() - 1;
            let mut whole = true;
            for (step, (around, part)) in within.iter().zip(inner).enumerate() {
                *left = left.checked_sub(1)?;
                let (begins, ends) = (
                    part.in_seconds - around.in_seconds,
                    around.out_seconds - part.out_seconds,
                );
                whole = around.clip == part.clip
                    && begins >= -SAME_TIME_SECONDS
                    && ends >= -SAME_TIME_SECONDS
                    && (step == 0 || begins <= SAME_TIME_SECONDS)
                    && (step == last || ends <= SAME_TIME_SECONDS);
                if !whole {
                    break;
                }
            }
            if !whole {
                continue;
            }
            let end_of = |range: usize| starts.get(range + 1).copied().unwrap_or(length);
            let begins = ticks(inner[0].in_seconds - range.in_seconds);
            let start = starts[from] + if begins <= same { 0 } else { begins };
            let short = ticks(within[last].out_seconds - inner[last].out_seconds);
            let end = end_of(from + last) - if short <= same { 0 } else { short };
            if end > start && (start, end) != (0, length) {
                stretches.push((start, end));
            }
        }
    }
    // The stretches without overlap that account for the most of the title,
    // and among those the most of them.
    stretches.sort_unstable_by_key(|(start, end)| (*end, *start));
    stretches.dedup();
    let mut best: Vec<(i64, usize)> = vec![(0, 0)];
    for (nth, (start, end)) in stretches.iter().enumerate() {
        let before = stretches[..nth].partition_point(|(_, earlier)| *earlier <= start + same);
        let (accounted, count) = best[before];
        let taken = (accounted + (end - start), count + 1);
        best.push(taken.max(best[nth]));
    }
    let (accounted, count) = best[stretches.len()];
    let unaccounted = (length - accounted) as f64;
    Some(if unaccounted <= length as f64 * PLAY_ALL_UNACCOUNTED {
        count
    } else {
        0
    })
}

fn seconds(title: &DiscTitle) -> f64 {
    title
        .duration_seconds
        .filter(|seconds| seconds.is_finite())
        .unwrap_or(0.0)
}

/// Whether the disc reader could not tell in which order a DVD title plays
/// its program chains, so the title may be the film though it has no length.
fn play_order_unknown(title: &DiscTitle) -> bool {
    DvdNavigationWarning::of(title).any(DvdNavigationWarning::blocks_automatic_choice)
}

fn is_still(title: &DiscTitle) -> bool {
    title
        .report
        .warnings
        .iter()
        .any(|found| found.code == warning::BLURAY_STILL)
}

/// Whether a title plays one of its clips more than once: a loop behind a
/// menu, never a film.
fn repeats_a_clip(title: &DiscTitle) -> bool {
    let mut seen = HashSet::new();
    !clips(title).all(|clip| seen.insert(clip))
}

/// Every stream a title's tables offer, by list, packet id and coding.
fn offered(title: &DiscTitle) -> BTreeSet<(usize, Option<u16>, u8)> {
    title
        .stream_tables
        .iter()
        .flat_map(|table| {
            lists(table)
                .into_iter()
                .enumerate()
                .flat_map(|(list, (_, streams))| {
                    streams
                        .iter()
                        .map(move |stream| (list, stream.pid, stream.coding_type))
                })
        })
        .collect()
}

/// The clips a title plays, in order.
fn clips(title: &DiscTitle) -> impl Iterator<Item = &str> {
    title.segments.iter().map(|segment| segment.path.as_str())
}

/// The number in a clip's file name: `10` for `BDMV/STREAM/00010.M2TS`.
pub(crate) fn clip_number(path: &str) -> Option<u32> {
    let name = path.rsplit('/').next()?;
    name.split('.').next()?.parse().ok()
}

/// A table's stream lists that the remux carries, by name.
fn lists(table: &DiscStreamTable) -> [(&'static str, &[DiscTableStream]); 3] {
    [
        ("video", table.video.as_slice()),
        ("audio", table.audio.as_slice()),
        ("subtitle", table.subtitles.as_slice()),
    ]
}

/// The title's streams, in the order a player numbers them: a Blu-ray
/// title's stream list ([`streams`]), or a DVD title's ([`dvd_streams`]).
fn title_streams<'a>(
    disc: &DiscMetadata,
    title: &'a DiscTitle,
) -> Result<Cow<'a, DiscStreamTable>, DiscHold> {
    if is_dvd(disc) {
        dvd_streams(title).map(Cow::Owned)
    } else {
        streams(disc, title).map(Cow::Borrowed)
    }
}

/// The id ffmpeg's program stream reader gives a DVD stream the disc
/// reader names `id`: a private stream's substream (`bd80`) by its
/// substream number, any other stream by its stream id with `0x100` added.
fn dvd_stream_id(id: &str) -> Option<u32> {
    let id = u32::from_str_radix(id, 16).ok()?;
    match id {
        0xbd00..=0xbdff => Some(id & 0xff),
        0xc0..=0xef => Some(id | 0x100),
        _ => None,
    }
}

/// A DVD title's streams, from its title set's stream attributes, each
/// named by its ffmpeg program stream id: exactly one MPEG video stream,
/// and audio and subpictures the copy carries
/// ([`crate::transcoding::jobs::disc::dvd_codec`]). Languages are ISO
/// 639-2.
pub(crate) fn dvd_streams(title: &DiscTitle) -> Result<DiscStreamTable, DiscHold> {
    use crate::transcoding::jobs::disc::{DiscTrackKind, dvd_codec};
    use scryer_media_types::StreamKind;
    let mut table = DiscStreamTable::default();
    let hold = |category: &'static str, position: usize| {
        DiscHold::new(DiscImportReason::StreamsUnclear)
            .fact(reason::DISC_PLAY_ITEM_FACT, json!(0))
            .fact(reason::DISC_STREAM_CATEGORY_FACT, json!(category))
            .fact(reason::DISC_STREAM_POSITION_FACT, json!(position))
    };
    for stream in &title.streams {
        let (category, wanted, list) = match stream.kind {
            StreamKind::Video => ("video", DiscTrackKind::Video, &mut table.video),
            StreamKind::Audio => ("audio", DiscTrackKind::Audio, &mut table.audio),
            StreamKind::Subtitle => ("subtitle", DiscTrackKind::Subtitle, &mut table.subtitles),
        };
        let position = list.len();
        let id = stream.metadata.id.as_deref().and_then(dvd_stream_id);
        let carried = id
            .and_then(dvd_codec)
            .is_some_and(|(kind, _, _)| kind == wanted);
        let (Some(id), true) = (id, carried) else {
            return Err(hold(category, position));
        };
        list.push(DiscTableStream {
            pid: Some(id as u16),
            coding_type: 0,
            codec: stream.codec.as_ref().map(|codec| codec.as_str().to_owned()),
            language: stream
                .language
                .as_deref()
                .and_then(super::language::normalize_known_audio_language_code),
            subpath: None,
        });
    }
    if table.video.len() != 1 {
        return Err(hold("video", table.video.len().min(1)));
    }
    Ok(table)
}

/// Where a DVD cell's pictures and sound end. A cell's own end time can
/// fall short of the next cell's start while the stream runs on between
/// them: the pictures shown there are coded with the next cell. When the
/// next cell follows seamlessly on the same clock, this cell runs to its
/// start, so nothing between the two is left out.
fn dvd_cell_end(end_90k: u32, next: Option<&scryer_media_types::DvdCell>) -> u32 {
    next.filter(|next| next.seamless && !next.stc_discontinuity)
        .and_then(|next| next.start_90k)
        .filter(|start| {
            (1..=super::disc_files::DVD_CELL_RUN_ON_90K).contains(&start.saturating_sub(end_90k))
        })
        .unwrap_or(end_90k)
}

/// The copy of a DVD title: per run of its cells that play on from one
/// another ([`plays_on`]), one play item that reads the run's sectors from
/// the title set's video object files, in order, across files. A title cut
/// off inside a video object reads a little past its end
/// ([`sectors_read_past`]); its last item still ends where the title does, so
/// only sound that belongs before the end is kept of it.
///
/// A cell with no presentation times, or with an end before its start, is
/// [`DiscImportReason::SeamUnaligned`]; sectors past the files' end, or a file
/// the listing lacks, [`DiscImportReason::StreamsUnclear`]; subpictures without
/// the title's sixteen palette colours, too.
fn dvd_remux(
    disc: &DiscMetadata,
    film: &DiscTitle,
    root: String,
    stream_dir: &str,
    files: &[(String, u64)],
) -> Result<crate::transcoding::jobs::disc::DiscRemux, DiscHold> {
    use crate::transcoding::jobs::disc::{
        DiscChapter, DiscItem, DiscPart, DiscRemux, DiscStage, DiscTrack, DiscTrackKind,
        DvdPicture, DvdVideoCodec, RemuxTrack, dvd_codec,
    };
    let table = dvd_streams(film)?;
    if film.segments.len() > MAX_REMUX_ITEMS {
        return Err(DiscHold::new(DiscImportReason::LayoutTooLarge));
    }
    let unclear = |item: usize, category: &'static str| {
        DiscHold::new(DiscImportReason::StreamsUnclear)
            .fact(reason::DISC_PLAY_ITEM_FACT, json!(item))
            .fact(reason::DISC_STREAM_CATEGORY_FACT, json!(category))
            .fact(reason::DISC_STREAM_POSITION_FACT, json!(0))
    };
    let mut tracks = Vec::new();
    let mut item_tracks = Vec::new();
    for (_, list) in lists(&table) {
        for stream in list {
            let id = u32::from(stream.pid.unwrap_or_default());
            let Some((kind, codec_id, lpcm)) = dvd_codec(id) else {
                return Err(unclear(0, "table"));
            };
            tracks.push(DiscTrack {
                kind,
                pid: id as u16,
                coding_type: 0,
                codec_id: codec_id.to_owned(),
                language: stream.language.clone(),
            });
            item_tracks.push(if lpcm {
                RemuxTrack::Lpcm { stream_id: id }
            } else {
                RemuxTrack::Copy { stream_id: id }
            });
        }
    }
    let picture = film
        .streams
        .iter()
        .find(|stream| stream.kind == scryer_media_types::StreamKind::Video)
        .map(|video| {
            let codec = video.codec.as_ref().map(|codec| codec.as_str());
            (codec.and_then(DvdVideoCodec::of), video.width, video.height)
        });
    let dvd = match picture {
        Some((Some(video), Some(width), Some(height))) if width > 0 && height > 0 => DvdPicture {
            video,
            width: width as u32,
            height: height as u32,
            palette: film.subpicture_palette.clone(),
        },
        _ => return Err(unclear(0, "video")),
    };
    if !table.subtitles.is_empty() && dvd.palette.len() != 16 {
        return Err(unclear(0, "palette"));
    }
    // The video track is written as the IFO names it.
    for track in tracks.iter_mut().filter(|t| t.kind == DiscTrackKind::Video) {
        track.codec_id = dvd.video.matroska_codec_id().to_owned();
        track.coding_type = dvd.video.coding_type();
    }

    let mut set: Option<u8> = None;
    let mut items: Vec<DiscItem> = Vec::new();
    let mut last: Option<scryer_media_types::DvdCell> = None;
    let mut runs: Vec<(usize, u32, u32, u32, u32, u8)> = Vec::new();
    // Per cell, where it starts on the title's timeline as the disc's cell
    // playback times count it (seconds) and as the copy lays it out (45 kHz
    // ticks), so a chapter at a cell's start lands on that cell's first
    // frame.
    let mut cell_starts: Vec<(f64, u64)> = Vec::with_capacity(film.segments.len());
    let (mut listed, mut laid) = (0.0f64, 0u64);
    for (at, segment) in film.segments.iter().enumerate() {
        let unaligned = || {
            DiscHold::new(DiscImportReason::SeamUnaligned)
                .fact(reason::DISC_PLAY_ITEM_FACT, json!(at))
        };
        let Some(cell) = segment.dvd_cell else {
            return Err(unaligned());
        };
        let (Some(start), Some(end)) = (cell.start_90k, cell.end_90k) else {
            return Err(unaligned());
        };
        let next = film.segments.get(at + 1).and_then(|next| next.dvd_cell);
        let end = dvd_cell_end(end, next.as_ref());
        if end <= start || cell.last_sector < cell.first_sector {
            return Err(unaligned());
        }
        cell_starts.push((listed, laid));
        listed += (segment.out_seconds - segment.in_seconds).max(0.0);
        laid += u64::from(end / 2 - start / 2);
        let own = dvd_title_set(&segment.path).ok_or_else(|| unclear(at, "clip"))?;
        if *set.get_or_insert(own) != own {
            return Err(unclear(at, "clip"));
        }
        let joins = last.is_some_and(|before| plays_on(&before, &cell));
        match runs.last_mut() {
            Some(run) if joins => {
                run.2 = cell.last_sector;
                run.4 = end;
            }
            _ => {
                let connection = if cell.seamless && !cell.stc_discontinuity {
                    5
                } else {
                    1
                };
                runs.push((
                    at,
                    cell.first_sector,
                    cell.last_sector,
                    start,
                    end,
                    connection,
                ));
            }
        }
        last = Some(cell);
    }
    let set = set.ok_or_else(|| DiscHold::new(DiscImportReason::SeamUnaligned))?;
    let files = DiscFiles::new(files.iter().map(|(name, length)| (name.as_str(), *length)));
    let past = sectors_read_past(disc, film);
    let last_run = runs.len().saturating_sub(1);
    for (nth, (at, first, last_sector, start_90k, end_90k, connection)) in
        runs.into_iter().enumerate()
    {
        let read_to = if nth == last_run {
            last_sector.saturating_add(past)
        } else {
            last_sector
        };
        let mut parts = files
            .of_sectors(set, first, read_to)
            .ok_or_else(|| unclear(at, "clip"))?
            .into_iter()
            .map(|range| DiscPart {
                clip_path: format!("{stream_dir}/{}", range.path),
                offset: range.offset,
                length: range.length,
            });
        let Some(head) = parts.next() else {
            return Err(unclear(at, "clip"));
        };
        let continued: Vec<DiscPart> = parts.collect();
        items.push(DiscItem {
            clip_path: head.clip_path,
            offset: head.offset,
            length: head.length,
            continued,
            in_45k: start_90k / 2,
            out_45k: end_90k / 2,
            connection,
            tracks: item_tracks.clone(),
            carried: None,
        });
    }
    // A chapter starts a program, which starts at a cell; one that matches
    // no cell's start is placed by its own time.
    let chapters = film
        .chapters
        .iter()
        .filter(|chapter| chapter.start_seconds.is_finite() && chapter.start_seconds >= 0.0)
        .map(|chapter| DiscChapter {
            at_45k: cell_starts
                .iter()
                .find(|(listed, _)| (listed - chapter.start_seconds).abs() <= SAME_START_SECONDS)
                .map_or_else(
                    || (chapter.start_seconds * 45_000.0).round() as u64,
                    |(_, laid)| *laid,
                ),
            name: chapter.title.clone(),
        })
        .collect();
    let chapters = kept_chapters(chapters, laid);
    // The first track the disc marks as carrying forced captions only.
    let forced_subtitle = film
        .streams
        .iter()
        .filter(|stream| {
            stream.kind == scryer_media_types::StreamKind::Subtitle
                && stream.metadata.disposition.forced == Some(true)
        })
        .filter_map(|stream| stream.metadata.id.as_deref().and_then(dvd_stream_id))
        .find_map(|id| {
            tracks.iter().position(|track| {
                track.kind == DiscTrackKind::Subtitle && u32::from(track.pid) == id
            })
        })
        .and_then(|index| u32::try_from(index).ok());
    Ok(DiscRemux {
        root,
        title_id: film.id.clone(),
        tracks,
        items,
        chapters,
        forced_subtitle,
        stage: DiscStage::Remux,
        clip_records: Default::default(),
        appended: 0,
        dolby_vision_layer: None,
        dvd: Some(dvd),
        delivered: false,
        worker_copy: None,
        worker_title: None,
    })
}

/// The title's stream list, when every clip it plays offers the same one and
/// every stream in it can be carried over.
fn streams<'a>(disc: &DiscMetadata, title: &'a DiscTitle) -> Result<&'a DiscStreamTable, DiscHold> {
    let hold = |item: usize, category: &'static str, position: usize| {
        DiscHold::new(DiscImportReason::StreamsUnclear)
            .fact(reason::DISC_PLAY_ITEM_FACT, json!(item))
            .fact(reason::DISC_STREAM_CATEGORY_FACT, json!(category))
            .fact(reason::DISC_STREAM_POSITION_FACT, json!(position))
    };
    let table_of = |item: usize| {
        title
            .play_items
            .get(item)
            .and_then(|play| play.stream_table)
            .and_then(|at| title.stream_tables.get(at as usize))
            .ok_or_else(|| hold(item, "table", 0))
    };
    let first = table_of(0)?;
    if first.video.len() != 1 {
        return Err(hold(0, "video", first.video.len().min(1)));
    }
    let carried = |category: &'static str, stream: &DiscTableStream| match category {
        "video" => stream.codec.is_some(),
        "audio" => AUDIO_CODING_TYPES.contains(&stream.coding_type),
        _ => stream.coding_type == PRESENTATION_GRAPHICS,
    };
    for (category, list) in lists(first) {
        for (position, stream) in list.iter().enumerate() {
            if stream.pid.is_none() || stream.subpath.is_some() || !carried(category, stream) {
                return Err(hold(0, category, position));
            }
        }
    }
    // One play item per clip; a title with fewer has clips with no list.
    // Tables are stored once each, so each distinct one is compared once.
    let mut same = HashSet::new();
    same.insert(title.play_items[0].stream_table);
    #[allow(clippy::needless_range_loop)]
    for item in 1..title.segments.len().max(title.play_items.len()) {
        let table = table_of(item)?;
        if !same.insert(title.play_items[item].stream_table) {
            continue;
        }
        for ((category, list), (_, expected)) in lists(table).into_iter().zip(lists(first)) {
            let differs = list
                .iter()
                .zip(expected)
                .position(|(found, wanted)| {
                    found.coding_type != wanted.coding_type
                        || found.language != wanted.language
                        || found.pid.is_none()
                        || found.subpath.is_some()
                })
                .or((list.len() != expected.len()).then(|| list.len().min(expected.len())));
            if let Some(position) = differs {
                return Err(hold(item, category, position));
            }
        }
    }
    // Every packet id a list names is a stream its clip declares, with the
    // same coding. Each clip is checked once per distinct table.
    let wanted: HashSet<&str> = clips(title).collect();
    let declared: HashMap<&str, HashSet<(u16, u8)>> = disc
        .clips
        .iter()
        .filter(|clip| wanted.contains(clip.path.as_str()))
        .map(|clip| {
            let streams = clip
                .programs
                .iter()
                .flat_map(|program| &program.streams)
                .map(|stream| (stream.pid, stream.coding_type))
                .collect();
            (clip.path.as_str(), streams)
        })
        .collect();
    let mut checked = HashSet::new();
    for (item, segment) in title.segments.iter().enumerate() {
        let table = table_of(item)?;
        if !checked.insert((title.play_items[item].stream_table, segment.path.as_str())) {
            continue;
        }
        let Some(clip) = declared.get(segment.path.as_str()) else {
            return Err(hold(item, "clip", 0));
        };
        for (category, list) in lists(table) {
            let missing = list.iter().position(|stream| {
                !stream
                    .pid
                    .is_some_and(|pid| clip.contains(&(pid, stream.coding_type)))
            });
            if let Some(position) = missing {
                return Err(hold(item, category, position));
            }
        }
    }
    Ok(first)
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;

    #[test]
    fn a_dvd_cell_runs_to_a_seamless_next_cell_on_the_same_clock() {
        let next =
            |seamless: bool, stc_discontinuity: bool, start: u32| scryer_media_types::DvdCell {
                first_sector: 0,
                last_sector: 1,
                last_unit_sector: 1,
                vob_id: 1,
                cell_id: 2,
                seamless,
                stc_discontinuity,
                start_90k: Some(start),
                end_90k: Some(start + 90_000),
            };
        // 108 ms on: the next cell's first pictures are shown there.
        assert_eq!(
            dvd_cell_end(900_000, Some(&next(true, false, 909_756))),
            909_756
        );
        // No next cell, one on another clock, one not seamless, one that
        // starts no later, and one too far on: the cell's own end.
        assert_eq!(dvd_cell_end(900_000, None), 900_000);
        assert_eq!(
            dvd_cell_end(900_000, Some(&next(true, true, 909_756))),
            900_000
        );
        assert_eq!(
            dvd_cell_end(900_000, Some(&next(false, false, 909_756))),
            900_000
        );
        assert_eq!(
            dvd_cell_end(900_000, Some(&next(true, false, 900_000))),
            900_000
        );
        assert_eq!(
            dvd_cell_end(900_000, Some(&next(true, false, 890_000))),
            900_000
        );
        assert_eq!(
            dvd_cell_end(900_000, Some(&next(true, false, 990_001))),
            900_000
        );
    }
    use scryer_media_types::{
        DiscClip, DiscClipProgram, DiscClipStream, DiscIndexEntry, DiscMovieObject, DiscPlayItem,
        DiscSegment, ProbeReport, ProbeWarning,
    };

    fn stream(pid: u16, coding_type: u8, language: Option<&str>) -> DiscTableStream {
        DiscTableStream {
            pid: Some(pid),
            coding_type,
            codec: Some("named".into()),
            language: language.map(str::to_owned),
            subpath: None,
        }
    }

    fn table() -> DiscStreamTable {
        DiscStreamTable {
            video: vec![stream(0x1011, 0x1b, None)],
            audio: vec![
                stream(0x1100, 0x86, Some("eng")),
                stream(0x1101, 0x81, Some("fra")),
            ],
            subtitles: vec![stream(0x1200, 0x90, Some("eng"))],
            ..Default::default()
        }
    }

    /// A title that plays `clips` for `minutes` in all, every clip with the
    /// same stream table.
    fn title(id: &str, minutes: f64, clips: &[&str]) -> DiscTitle {
        DiscTitle {
            id: id.into(),
            duration_seconds: Some(minutes * 60.0),
            angle_count: 1,
            segments: clips
                .iter()
                .map(|clip| DiscSegment {
                    path: format!("BDMV/STREAM/{clip}.m2ts"),
                    ..Default::default()
                })
                .collect(),
            play_items: clips
                .iter()
                .map(|_| DiscPlayItem {
                    connection_condition: 1,
                    stream_table: Some(0),
                    ..Default::default()
                })
                .collect(),
            stream_tables: vec![table()],
            report: ProbeReport {
                status: ProbeStatus::Incomplete,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    fn disc(titles: Vec<DiscTitle>) -> DiscMetadata {
        DiscMetadata {
            disc_type: "bluray".into(),
            index: Some(DiscIndex {
                first_play: Some(DiscIndexEntry {
                    movie_object: Some(0),
                    ..Default::default()
                }),
                top_menu: None,
                titles: vec![DiscIndexEntry {
                    movie_object: Some(1),
                    ..Default::default()
                }],
            }),
            // First play jumps to title 1, which plays playlist 800.
            movie_objects: vec![
                DiscMovieObject {
                    titles: vec![1],
                    ..Default::default()
                },
                DiscMovieObject {
                    playlists: vec![800],
                    ..Default::default()
                },
            ],
            clips: declared(&titles),
            titles,
            ..Default::default()
        }
    }

    #[test]
    fn a_film_played_as_several_items_is_its_playlist_and_never_one_of_its_parts() {
        // Seamless branching: the film plays three clips, each long enough
        // to be a film, and the disc reader lists each item as a part.
        let film = title("00800", 135.0, &["00001", "00002", "00003"]);
        let mut titles = vec![film];
        for (item, clip) in ["00001", "00002", "00003"].into_iter().enumerate() {
            let mut part = title(&format!("00800.{}", item + 1), 45.0, &[clip]);
            part.part_of = Some(scryer_media_types::DiscTitlePart {
                title_id: "00800".into(),
                item: u32::try_from(item).unwrap(),
            });
            titles.push(part);
        }
        let disc = disc(titles);
        let ids: Vec<&str> = candidates(&disc)
            .iter()
            .map(|candidate| candidate.title.id.as_str())
            .collect();
        assert_eq!(ids, ["00800"]);
        let choice = decide(&disc, &DiscEvidence::default()).unwrap();
        assert_eq!(choice.title_id, "00800");
        assert!(could_hold_film(&disc));
    }

    /// Every clip the titles play, declaring the streams its tables name.
    fn declared(titles: &[DiscTitle]) -> Vec<DiscClip> {
        let mut clips = std::collections::BTreeMap::<&str, Vec<DiscClipStream>>::new();
        for title in titles {
            for (item, segment) in title.segments.iter().enumerate() {
                let streams = clips.entry(segment.path.as_str()).or_default();
                let table = title
                    .play_items
                    .get(item)
                    .and_then(|play| play.stream_table)
                    .and_then(|at| title.stream_tables.get(at as usize));
                for (_, list) in table.map(lists).into_iter().flatten() {
                    for stream in list {
                        let Some(pid) = stream.pid else { continue };
                        if !streams.iter().any(|found| found.pid == pid) {
                            streams.push(DiscClipStream {
                                pid,
                                coding_type: stream.coding_type,
                                codec: None,
                                ..Default::default()
                            });
                        }
                    }
                }
            }
        }
        clips
            .into_iter()
            .map(|(path, streams)| DiscClip {
                path: path.to_owned(),
                programs: vec![DiscClipProgram {
                    start_packet: 0,
                    streams,
                }],
                ..Default::default()
            })
            .collect()
    }

    /// The movie runs 120 minutes.
    fn evidence() -> DiscEvidence<'static> {
        DiscEvidence {
            runtime_seconds: Some(120.0 * 60.0),
            lookup: None,
        }
    }

    fn held(disc: &DiscMetadata, evidence: &DiscEvidence<'_>) -> DiscHold {
        decide(disc, evidence).expect_err("the disc is held")
    }

    fn fact(hold: &DiscHold, key: &str) -> Value {
        hold.facts
            .iter()
            .find(|(found, _)| *found == key)
            .map(|(_, value)| value.clone())
            .unwrap_or(Value::Null)
    }

    #[test]
    fn one_long_title_the_disc_starts_is_the_film() {
        let disc = disc(vec![
            title("00001", 3.0, &["00001"]),
            title("00800", 121.0, &["00010", "00011"]),
            title("00801", 45.0, &["00020"]),
        ]);
        let choice = decide(&disc, &evidence()).expect("clear");
        assert_eq!(choice.title_id, "00800");
        assert_eq!(choice.by, ClearBy::DiscEvidence);
        assert_eq!(choice.video.pid, Some(0x1011));
        assert_eq!(
            choice
                .audio
                .iter()
                .map(|stream| stream.language.as_deref())
                .collect::<Vec<_>>(),
            [Some("eng"), Some("fra")]
        );
        assert_eq!(choice.subtitles.len(), 1);
    }

    #[test]
    fn disc_evidence_needs_the_start_link_the_runtime_and_a_clear_lead() {
        let film = || title("00800", 121.0, &["00010"]);

        // The disc has no readable movie objects.
        let mut unknown = disc(vec![film()]);
        unknown.movie_objects.clear();
        assert_eq!(
            held(&unknown, &evidence()).reason,
            DiscImportReason::TitleUnclear.into()
        );
        // The disc starts some other playlist.
        let mut other = disc(vec![film()]);
        other.movie_objects[1].playlists = vec![1];
        assert_eq!(
            held(&other, &evidence()).reason,
            DiscImportReason::TitleUnclear.into()
        );
        // The film is reached through a chain of objects and titles that
        // loops back on itself.
        let mut chained = disc(vec![film()]);
        chained.movie_objects = vec![
            DiscMovieObject {
                objects: vec![2, 9],
                ..Default::default()
            },
            DiscMovieObject {
                titles: vec![0xffff, 0, 7],
                ..Default::default()
            },
            DiscMovieObject {
                objects: vec![0],
                playlists: vec![5, 800],
                ..Default::default()
            },
        ];
        assert!(decide(&chained, &evidence()).is_ok());
        // The movie is known to run far longer than the title.
        let long_movie = DiscEvidence {
            runtime_seconds: Some(180.0 * 60.0),
            ..evidence()
        };
        assert_eq!(
            held(&disc(vec![film()]), &long_movie).reason,
            DiscImportReason::TitleUnclear.into()
        );
        // No known runtime: the check is skipped.
        let no_runtime = DiscEvidence {
            runtime_seconds: None,
            ..evidence()
        };
        assert!(decide(&disc(vec![film()]), &no_runtime).is_ok());
        // Another long title is also near the movie's runtime.
        let close = disc(vec![film(), title("00801", 105.0, &["00020"])]);
        let hold = held(&close, &evidence());
        assert_eq!(hold.reason, DiscImportReason::TitleUnclear.into());
        assert_eq!(fact(&hold, reason::DISC_CANDIDATE_COUNT_FACT), json!(2));
        assert_eq!(
            fact(&hold, reason::DISC_TOP_DURATIONS_FACT),
            json!([7260, 6300])
        );
        // Another long title far from the runtime does not compete, however
        // close in length it is to the film.
        let feature = disc(vec![film(), title("00801", 100.0, &["00020"])]);
        assert_eq!(decide(&feature, &evidence()).unwrap().title_id, "00800");
        // With no runtime to tell them apart, two long titles are held.
        assert_eq!(
            held(&feature, &no_runtime).reason,
            DiscImportReason::TitleUnclear.into()
        );
        // A title of any length that plays the same clips is the same film.
        let same = disc(vec![film(), title("00801", 120.0, &["00010"])]);
        assert!(decide(&same, &evidence()).is_ok());
    }

    #[test]
    fn a_title_that_repeats_a_clip_is_never_the_film() {
        let film = || title("00800", 121.0, &["00010"]);
        // A menu loop: one clip played over and over, longer than the film.
        let looped = title("00900", 265.0, &["00002"; 201]);
        let with_loop = disc(vec![film(), looped.clone()]);
        assert_eq!(decide(&with_loop, &evidence()).unwrap().title_id, "00800");
        let no_runtime = DiscEvidence {
            runtime_seconds: None,
            ..evidence()
        };
        assert_eq!(decide(&with_loop, &no_runtime).unwrap().title_id, "00800");
        // A disc with nothing else has no film.
        assert_eq!(
            held(&disc(vec![looped.clone()]), &no_runtime).reason,
            DiscImportReason::TitleUnclear.into()
        );
        assert!(!could_hold_film(&disc(vec![looped])));
    }

    #[test]
    fn titles_that_play_the_same_clips_give_the_fullest_stream_list() {
        let film = || title("00800", 121.0, &["00010"]);
        // The disc starts a playlist with one audio track; another plays the
        // same clips and offers that track and a TrueHD one.
        let mut full = title("00801", 121.0, &["00010"]);
        full.stream_tables[0]
            .audio
            .insert(0, stream(0x1108, 0x83, Some("eng")));
        let both = disc(vec![film(), full.clone()]);
        let choice = decide(&both, &evidence()).unwrap();
        assert_eq!(choice.title_id, "00801");
        assert_eq!(choice.audio.len(), film().stream_tables[0].audio.len() + 1);
        // The order on the disc does not matter.
        let reversed = disc(vec![full.clone(), film()]);
        assert_eq!(decide(&reversed, &evidence()).unwrap().title_id, "00801");
        // Neither list holds the other: the disc does not say which to copy.
        let mut other = title("00802", 121.0, &["00010"]);
        other.stream_tables[0].audio = vec![stream(0x1105, 0x81, Some("fra"))];
        let split = disc(vec![film(), other]);
        assert_eq!(
            held(&split, &evidence()).reason,
            DiscImportReason::TitleUnclear.into()
        );
    }

    #[test]
    fn two_cuts_of_similar_length_are_held_even_with_a_lookup() {
        let disc = disc(vec![
            title("00800", 121.0, &["00010", "00011"]),
            title("00801", 128.0, &["00010", "00012", "00011"]),
        ]);
        let lookup = LookedUpTitle {
            title_id: "00800".into(),
            clips: vec![10, 11],
            duration_seconds: 121.0 * 60.0,
        };
        let with_lookup = DiscEvidence {
            lookup: Some(&lookup),
            ..evidence()
        };
        assert_eq!(
            held(&disc, &with_lookup).reason,
            DiscImportReason::TitleUnclear.into()
        );
    }

    #[test]
    fn a_disc_that_hides_the_film_among_copies_is_held() {
        let mut titles = vec![title("00800", 121.0, &["00010"])];
        // Twenty more long titles, all far shorter and all different.
        for at in 0..20 {
            titles.push(title(
                &format!("{:05}", 100 + at),
                41.0 + f64::from(at) * 0.01,
                &["00030"],
            ));
        }
        let hold = held(&disc(titles), &evidence());
        assert_eq!(hold.reason, DiscImportReason::TitleUnclear.into());
        assert_eq!(fact(&hold, reason::DISC_CANDIDATE_COUNT_FACT), json!(21));
    }

    #[test]
    fn a_java_disc_needs_a_lookup() {
        let mut java = disc(vec![
            title("00800", 121.0, &["00010"]),
            title("00801", 50.0, &["00020"]),
        ]);
        java.index.as_mut().expect("index").titles[0] = DiscIndexEntry {
            movie_object: None,
            java_object: Some("00000".into()),
            interactive: true,
        };
        assert_eq!(
            held(&java, &evidence()).reason,
            DiscImportReason::BdjUnresolved.into()
        );

        let lookup = |title_id: &str, clip: u32, minutes: f64| LookedUpTitle {
            title_id: title_id.into(),
            clips: vec![clip],
            duration_seconds: minutes * 60.0,
        };
        let matching = lookup("00800", 10, 121.0);
        let choice = decide(
            &java,
            &DiscEvidence {
                lookup: Some(&matching),
                ..Default::default()
            },
        )
        .expect("clear by lookup");
        assert_eq!(choice.title_id, "00800");
        assert_eq!(choice.by, ClearBy::Lookup);

        // A record whose clips or length differ from the disc is no match.
        for wrong in [
            lookup("00800", 99, 121.0),
            lookup("00800", 10, 121.5),
            lookup("00999", 10, 121.0),
        ] {
            let evidence = DiscEvidence {
                lookup: Some(&wrong),
                ..Default::default()
            };
            assert_eq!(
                held(&java, &evidence).reason,
                DiscImportReason::BdjUnresolved.into()
            );
        }
    }

    #[test]
    fn a_multi_angle_film_is_held() {
        let mut film = title("00800", 121.0, &["00010"]);
        film.angle_count = 3;
        let hold = held(&disc(vec![film]), &evidence());
        assert_eq!(hold.reason, DiscImportReason::MultiAngle.into());
        assert_eq!(fact(&hold, reason::DISC_ANGLE_COUNT_FACT), json!(3));
    }

    #[test]
    fn discs_that_cannot_be_read_as_a_film_are_held_with_the_cause() {
        let film = || title("00800", 121.0, &["00010"]);

        let mut hd_dvd = disc(vec![film()]);
        hd_dvd.disc_type = "hd_dvd".into();
        let hold = held(&hd_dvd, &evidence());
        assert_eq!(hold.reason, DiscImportReason::FormatUnsupported.into());
        assert_eq!(fact(&hold, reason::DISC_FORMAT_FACT), json!("hd_dvd"));

        let mut no_index = disc(vec![film()]);
        no_index.index = None;
        assert_eq!(
            held(&no_index, &evidence()).reason,
            DiscImportReason::NavigationIncomplete.into()
        );

        let mut unread = DiscTitle {
            id: "00900".into(),
            ..Default::default()
        };
        unread.report.status = ProbeStatus::Malformed;
        let hold = held(&disc(vec![film(), unread]), &evidence());
        assert_eq!(hold.reason, DiscImportReason::NavigationIncomplete.into());
        assert_eq!(fact(&hold, reason::DISC_TITLE_FACT), json!("00900"));

        let mut scrambled = film();
        scrambled.report.status = ProbeStatus::Encrypted;
        let hold = held(&disc(vec![scrambled]), &evidence());
        assert_eq!(hold.reason, DiscImportReason::Scrambled.into());
        assert_eq!(fact(&hold, reason::DISC_TITLE_FACT), json!("00800"));

        // A short scrambled title is not the film and holds nothing.
        let mut short = title("00002", 2.0, &["00002"]);
        short.report.status = ProbeStatus::Encrypted;
        assert!(decide(&disc(vec![film(), short]), &evidence()).is_ok());

        let mut still = film();
        still.report.status = ProbeStatus::Unsupported;
        still.report.warnings.push(ProbeWarning {
            code: warning::BLURAY_STILL.into(),
            ..Default::default()
        });
        let hold = held(&disc(vec![still]), &evidence());
        assert_eq!(hold.reason, DiscImportReason::StillOrInteractive.into());

        let hold = held(&disc(vec![title("00001", 12.0, &["00001"])]), &evidence());
        assert_eq!(hold.reason, DiscImportReason::TitleUnclear.into());
        assert_eq!(fact(&hold, reason::DISC_CANDIDATE_COUNT_FACT), json!(0));
    }

    /// A long title left out of the candidates for a still, or for a play
    /// item mediaprobe cannot read, still competes with the film by the
    /// runtime rules; a loop does not.
    #[test]
    fn a_long_still_or_unreadable_title_competes_with_the_film() {
        let film = || title("00800", 121.0, &["00010"]);
        let still = |minutes: f64| {
            let mut still = title("00801", minutes, &["00020"]);
            still.report.status = ProbeStatus::Unsupported;
            still.report.warnings.push(ProbeWarning {
                code: warning::BLURAY_STILL.into(),
                ..Default::default()
            });
            still
        };
        let unreadable = |minutes: f64| {
            let mut unreadable = title("00802", minutes, &["00021"]);
            unreadable.report.status = ProbeStatus::Unsupported;
            unreadable
        };
        let still_only = |minutes: f64| {
            let mut still = title("00803", minutes, &["00022"]);
            still.report.warnings.push(ProbeWarning {
                code: warning::BLURAY_STILL.into(),
                ..Default::default()
            });
            still
        };
        let no_runtime = DiscEvidence {
            runtime_seconds: None,
            ..evidence()
        };
        for other in [still(118.0), unreadable(118.0), still_only(118.0)] {
            let id = other.id.clone();
            let near = disc(vec![film(), other.clone()]);
            let hold = held(&near, &evidence());
            assert_eq!(hold.reason, DiscImportReason::TitleUnclear.into(), "{id}");
            assert_eq!(
                held(&near, &no_runtime).reason,
                DiscImportReason::TitleUnclear.into(),
                "{id}"
            );
        }
        // Far from the known runtime, such a title does not compete.
        for other in [still(90.0), unreadable(90.0), still_only(90.0)] {
            let id = other.id.clone();
            let far = disc(vec![film(), other]);
            assert_eq!(decide(&far, &evidence()).unwrap().title_id, "00800", "{id}");
            assert_eq!(
                held(&far, &no_runtime).reason,
                DiscImportReason::TitleUnclear.into(),
                "{id}"
            );
        }
        // A short one never does.
        let short = disc(vec![film(), still(2.0), unreadable(2.0)]);
        assert_eq!(decide(&short, &no_runtime).unwrap().title_id, "00800");
        // A loop over one clip stays out, near the runtime or not.
        let looped = disc(vec![film(), title("00804", 119.0, &["00030", "00030"])]);
        assert_eq!(decide(&looped, &evidence()).unwrap().title_id, "00800");
        assert_eq!(decide(&looped, &no_runtime).unwrap().title_id, "00800");
    }

    #[test]
    fn a_stream_list_that_changes_between_clips_is_held_at_the_first_difference() {
        let film = |change: &dyn Fn(&mut DiscStreamTable)| {
            let mut film = title("00800", 121.0, &["00010", "00011", "00012"]);
            let mut other = table();
            change(&mut other);
            film.stream_tables.push(other);
            film.play_items[2].stream_table = Some(1);
            disc(vec![film])
        };
        #[allow(clippy::type_complexity)]
        let cases: [(&dyn Fn(&mut DiscStreamTable), &str, usize); 5] = [
            (&|t| t.audio[1].language = Some("deu".into()), "audio", 1),
            (&|t| t.audio[0].coding_type = 0x82, "audio", 0),
            (&|t| t.audio.truncate(1), "audio", 1),
            (
                &|t| t.subtitles.push(stream(0x1201, 0x90, Some("fra"))),
                "subtitle",
                1,
            ),
            (&|t| t.video[0].coding_type = 0x24, "video", 0),
        ];
        for (change, category, position) in cases {
            let hold = held(&film(change), &evidence());
            assert_eq!(hold.reason, DiscImportReason::StreamsUnclear.into());
            assert_eq!(fact(&hold, reason::DISC_PLAY_ITEM_FACT), json!(2));
            assert_eq!(
                fact(&hold, reason::DISC_STREAM_CATEGORY_FACT),
                json!(category)
            );
            assert_eq!(
                fact(&hold, reason::DISC_STREAM_POSITION_FACT),
                json!(position)
            );
        }
        // A different packet id for the same stream is still the same list.
        assert!(decide(&film(&|t| t.audio[0].pid = Some(0x1105)), &evidence()).is_ok());
    }

    #[test]
    fn a_stream_its_clip_does_not_declare_is_held() {
        let film = || title("00800", 121.0, &["00010", "00011"]);
        let second = "BDMV/STREAM/00011.m2ts";
        #[allow(clippy::type_complexity)]
        let cases: [(&dyn Fn(&mut DiscMetadata), &str, usize); 3] = [
            // The second clip has no stream with the French track's id.
            (
                &|d| {
                    let clip = d.clips.iter_mut().find(|c| c.path == second).unwrap();
                    clip.programs[0].streams.retain(|s| s.pid != 0x1101);
                },
                "audio",
                1,
            ),
            // The id is there under another coding.
            (
                &|d| {
                    let clip = d.clips.iter_mut().find(|c| c.path == second).unwrap();
                    let stream = clip.programs[0].streams.iter_mut();
                    stream
                        .filter(|s| s.pid == 0x1200)
                        .for_each(|s| s.coding_type = 0x92);
                },
                "subtitle",
                0,
            ),
            // The clip's own stream list was not read.
            (&|d| d.clips.retain(|c| c.path != second), "clip", 0),
        ];
        for (change, category, position) in cases {
            let mut disc = disc(vec![film()]);
            change(&mut disc);
            let hold = held(&disc, &evidence());
            assert_eq!(hold.reason, DiscImportReason::StreamsUnclear.into());
            assert_eq!(fact(&hold, reason::DISC_PLAY_ITEM_FACT), json!(1));
            assert_eq!(
                fact(&hold, reason::DISC_STREAM_CATEGORY_FACT),
                json!(category)
            );
            assert_eq!(
                fact(&hold, reason::DISC_STREAM_POSITION_FACT),
                json!(position)
            );
        }
        // A stream declared by a later program of the clip counts.
        let mut disc = disc(vec![film()]);
        let clip = disc.clips.iter_mut().find(|c| c.path == second).unwrap();
        let moved = clip.programs[0].streams.split_off(1);
        clip.programs.push(DiscClipProgram {
            start_packet: 900,
            streams: moved,
        });
        decide(&disc, &evidence()).expect("clear");
    }

    #[test]
    fn a_stream_that_cannot_be_carried_over_is_held() {
        let film = |change: &dyn Fn(&mut DiscTitle)| {
            let mut film = title("00800", 121.0, &["00010", "00011"]);
            change(&mut film);
            disc(vec![film])
        };
        #[allow(clippy::type_complexity)]
        let cases: [(&dyn Fn(&mut DiscTitle), usize, &str, usize); 8] = [
            // An audio coding the remux does not carry.
            (
                &|f| f.stream_tables[0].audio[1].coding_type = 0xa2,
                0,
                "audio",
                1,
            ),
            // A stream kept outside the film's own clips.
            (
                &|f| f.stream_tables[0].audio[0].subpath = Some(0),
                0,
                "audio",
                0,
            ),
            (
                &|f| f.stream_tables[0].subtitles[0].pid = None,
                0,
                "subtitle",
                0,
            ),
            // Text subtitles.
            (
                &|f| f.stream_tables[0].subtitles[0].coding_type = 0x92,
                0,
                "subtitle",
                0,
            ),
            (&|f| f.stream_tables[0].video[0].codec = None, 0, "video", 0),
            (&|f| f.stream_tables[0].video.clear(), 0, "video", 0),
            (
                &|f| {
                    let second = f.stream_tables[0].video[0].clone();
                    f.stream_tables[0].video.push(second);
                },
                0,
                "video",
                1,
            ),
            // A clip with no stream list.
            (&|f| f.play_items[1].stream_table = None, 1, "table", 0),
        ];
        for (change, item, category, position) in cases {
            let hold = held(&film(change), &evidence());
            assert_eq!(hold.reason, DiscImportReason::StreamsUnclear.into());
            assert_eq!(fact(&hold, reason::DISC_PLAY_ITEM_FACT), json!(item));
            assert_eq!(
                fact(&hold, reason::DISC_STREAM_CATEGORY_FACT),
                json!(category)
            );
            assert_eq!(
                fact(&hold, reason::DISC_STREAM_POSITION_FACT),
                json!(position)
            );
        }
        // Fewer play items than clips: the last clip has no list.
        let short = film(&|f| {
            f.play_items.pop();
        });
        let hold = held(&short, &evidence());
        assert_eq!(fact(&hold, reason::DISC_PLAY_ITEM_FACT), json!(1));
        assert_eq!(
            fact(&hold, reason::DISC_STREAM_CATEGORY_FACT),
            json!("table")
        );
    }

    /// A title whose items each read 9600 bytes from 768 on, in one program
    /// sequence, with a TrueHD track and an LPCM track, and a chapter.
    fn copyable(id: &str, minutes: f64, clips: &[&str]) -> DiscTitle {
        let mut film = title(id, minutes, clips);
        for play in &mut film.play_items {
            play.byte_offset = Some(768);
            play.byte_length = Some(9600);
            play.crosses_programs = Some(false);
            play.in_time_45k = 45_000;
            play.out_time_45k = 90_000;
        }
        film.stream_tables[0].video = vec![stream(0x1011, 0x24, None)];
        film.stream_tables[0].audio = vec![
            stream(0x1100, 0x83, Some("eng")),
            stream(0x1101, 0x80, Some("fra")),
        ];
        film.chapters = vec![scryer_media_types::Chapter {
            id: "1".into(),
            start_seconds: 2.5,
            ..Default::default()
        }];
        film
    }

    /// The clip files as listed on disk, in lower case.
    fn listed(clips: &[&str]) -> Vec<(String, u64)> {
        clips
            .iter()
            .map(|clip| (format!("{clip}.m2ts"), 20_000))
            .collect()
    }

    #[test]
    fn a_picked_title_replaces_the_choice_and_passes_the_stream_checks() {
        let disc = disc(vec![
            title("00800", 121.0, &["00010"]),
            title("00801", 118.0, &["00020"]),
        ]);
        // The disc alone does not say which cut is the film.
        assert_eq!(
            film_title(&disc, &evidence(), None)
                .expect_err("unclear")
                .reason,
            DiscImportReason::TitleUnclear.into()
        );
        let choice = film_title(&disc, &evidence(), Some("00801")).expect("picked");
        assert_eq!(choice.title_id, "00801");
        assert_eq!(choice.by, ClearBy::Operator);

        let hold = film_title(&disc, &evidence(), Some("00999")).expect_err("not on the disc");
        assert_eq!(hold.reason, DiscImportReason::RequestedTitleMissing.into());

        let mut changing = disc.clone();
        changing.titles[1].stream_tables[0].video[0].subpath = Some(1);
        assert_eq!(
            film_title(&changing, &evidence(), Some("00801"))
                .expect_err("its stream checks still apply")
                .reason,
            DiscImportReason::StreamsUnclear.into()
        );
    }

    #[test]
    fn a_disc_could_hold_the_film_only_with_a_long_moving_title() {
        assert!(could_hold_film(&disc(vec![title(
            "00800",
            41.0,
            &["00010"]
        )])));
        assert!(!could_hold_film(&disc(vec![
            title("00001", 30.0, &["00001"]),
            title("00002", 12.0, &["00002"]),
        ])));
    }

    #[test]
    fn the_copy_reads_each_items_range_and_its_tables_packet_ids() {
        use crate::transcoding::jobs::disc::{DiscTrackKind, RemuxTrack};
        let mut film = copyable("00800", 121.0, &["00010", "00011"]);
        // The second clip carries the same streams on other packet ids.
        let mut second = film.stream_tables[0].clone();
        second.audio[0].pid = Some(0x1105);
        film.stream_tables.push(second);
        film.play_items[1].stream_table = Some(1);
        let disc = disc(vec![film]);
        let choice = decide(&disc, &evidence()).expect("clear");
        let remux = remux(
            &disc,
            &choice,
            "/synthetic/disc".into(),
            "BDMV/STREAM",
            &listed(&["00010", "00011"]),
        )
        .expect("copyable");
        assert_eq!(remux.title_id, "00800");
        assert_eq!(remux.root, "/synthetic/disc");
        assert_eq!(
            remux
                .tracks
                .iter()
                .map(|track| (track.kind, track.pid, track.codec_id.as_str()))
                .collect::<Vec<_>>(),
            [
                (DiscTrackKind::Video, 0x1011, "V_MPEGH/ISO/HEVC"),
                (DiscTrackKind::Audio, 0x1100, "A_TRUEHD"),
                (DiscTrackKind::Audio, 0x1101, "A_FLAC"),
                (DiscTrackKind::Subtitle, 0x1200, "S_HDMV/PGS"),
            ]
        );
        assert_eq!(remux.items.len(), 2);
        // Clip names come from the listing, not the disc's upper case.
        assert_eq!(remux.items[0].clip_path, "BDMV/STREAM/00010.m2ts");
        assert_eq!((remux.items[0].offset, remux.items[0].length), (768, 9600));
        assert_eq!(
            (remux.items[0].in_45k, remux.items[0].out_45k),
            (45_000, 90_000)
        );
        assert_eq!(
            remux.items[1].tracks,
            [
                RemuxTrack::Copy { stream_id: 0x1011 },
                RemuxTrack::Truehd { stream_id: 0x1105 },
                RemuxTrack::Lpcm { stream_id: 0x1101 },
                RemuxTrack::Copy { stream_id: 0x1200 },
            ]
        );
        // The only chapter stays, however near the end it is.
        assert_eq!(remux.chapters.len(), 1);
        assert_eq!(remux.chapters[0].at_45k, 112_500);
        // Each clip is recorded when the job is queued, not here.
        assert!(remux.clip_records.is_empty());
        assert_eq!(remux.appended, 0);
        assert_eq!(remux.dolby_vision_layer, None);
    }

    #[test]
    fn a_blu_rays_end_mark_is_not_a_chapter() {
        // Three clips of a second each.
        let clips = ["00010", "00011", "00012"];
        for (last, kept) in [(2.5, vec![0]), (2.0, vec![0, 90_000])] {
            let mut film = copyable("00800", 121.0, &clips);
            film.chapters = [0.0, last]
                .into_iter()
                .map(|start_seconds| scryer_media_types::Chapter {
                    start_seconds,
                    ..Default::default()
                })
                .collect();
            let disc = disc(vec![film]);
            let choice = decide(&disc, &evidence()).expect("clear");
            let remux = remux(
                &disc,
                &choice,
                "/synthetic/disc".into(),
                "BDMV/STREAM",
                &listed(&clips),
            )
            .expect("copyable");
            assert_eq!(
                remux
                    .chapters
                    .iter()
                    .map(|chapter| chapter.at_45k)
                    .collect::<Vec<_>>(),
                kept
            );
        }
    }

    /// `clips` as a copyable title whose clips each carry a Dolby Vision
    /// enhancement layer on 0x1015 beside the video, played by a layer
    /// sub-path that names the clips in the disc's upper case.
    fn dolby_vision(clips: &[&str]) -> DiscMetadata {
        let mut film = copyable("00800", 121.0, clips);
        for play in &mut film.play_items {
            play.program = Some(0);
        }
        film.subpaths = vec![
            // Another kind of sub-path is not a layer.
            scryer_media_types::DiscSubpath {
                kind: 5,
                clips: vec!["BDMV/STREAM/00090.M2TS".into()],
            },
            scryer_media_types::DiscSubpath {
                kind: crate::transcoding::jobs::disc::SUBPATH_DOLBY_VISION_LAYER,
                clips: clips
                    .iter()
                    .map(|clip| format!("BDMV/STREAM/{clip}.M2TS"))
                    .collect(),
            },
        ];
        let mut disc = disc(vec![film]);
        for clip in &mut disc.clips {
            clip.programs[0].streams.push(DiscClipStream {
                pid: 0x1015,
                coding_type: 0x24,
                ..Default::default()
            });
        }
        disc
    }

    fn copy_of(
        disc: &DiscMetadata,
        clips: &[&str],
    ) -> Result<crate::transcoding::jobs::disc::DiscRemux, DiscHold> {
        let choice = decide(disc, &evidence()).expect("clear");
        remux(
            disc,
            &choice,
            "/synthetic/disc".into(),
            "BDMV/STREAM",
            &listed(clips),
        )
    }

    #[test]
    fn a_dolby_vision_title_copies_its_enhancement_layer_last() {
        use crate::transcoding::jobs::disc::RemuxTrack;
        let clips = ["00010", "00011"];
        let disc = dolby_vision(&clips);
        let remux = copy_of(&disc, &clips).expect("copyable");
        assert_eq!(remux.dolby_vision_layer, Some(0x1015));
        assert!(remux.has_dolby_vision());
        // The layer is not a track of the title.
        assert_eq!(remux.tracks.len(), 4);
        for item in &remux.items {
            assert_eq!(
                item.tracks,
                [
                    RemuxTrack::Copy { stream_id: 0x1011 },
                    RemuxTrack::Truehd { stream_id: 0x1100 },
                    RemuxTrack::Lpcm { stream_id: 0x1101 },
                    RemuxTrack::Copy { stream_id: 0x1200 },
                    RemuxTrack::Copy { stream_id: 0x1015 },
                ]
            );
        }
        // The stored description keeps the layer.
        let stored = serde_json::to_string(&remux).expect("stored");
        let read: crate::transcoding::jobs::disc::DiscRemux =
            scryer_codec::json::from_str(&stored).expect("read");
        assert_eq!(read, remux);
    }

    #[test]
    fn a_dolby_vision_layer_that_cannot_be_carried_is_held() {
        let clips = ["00010", "00011"];
        /// The second clip's declared streams.
        fn layer_streams(disc: &mut DiscMetadata) -> &mut Vec<DiscClipStream> {
            let clip = disc
                .clips
                .iter_mut()
                .find(|c| c.path == "BDMV/STREAM/00011.m2ts")
                .unwrap();
            &mut clip.programs[0].streams
        }
        fn layer_path(disc: &mut DiscMetadata) -> &mut scryer_media_types::DiscSubpath {
            disc.titles[0].subpaths.last_mut().unwrap()
        }
        #[allow(clippy::type_complexity)]
        let cases: [(&dyn Fn(&mut DiscMetadata), &str, Option<usize>); 8] = [
            // Two layer paths.
            (
                &|d| {
                    let again = layer_path(d).clone();
                    d.titles[0].subpaths.push(again);
                },
                "layer_paths",
                None,
            ),
            // The layer plays fewer clips than the title.
            (&|d| drop(layer_path(d).clips.pop()), "layer_clips", None),
            // The layer plays the title's clips in another order.
            (&|d| layer_path(d).clips.reverse(), "layer_clips", None),
            // The layer plays another clip.
            (
                &|d| layer_path(d).clips[1] = "BDMV/STREAM/00012.M2TS".into(),
                "layer_clips",
                None,
            ),
            // The second clip has no layer stream.
            (
                &|d| layer_streams(d).retain(|s| s.pid != 0x1015),
                "layer_stream",
                Some(1),
            ),
            // The second clip has two HEVC streams besides the video.
            (
                &|d| {
                    layer_streams(d).push(DiscClipStream {
                        pid: 0x1016,
                        coding_type: 0x24,
                        ..Default::default()
                    })
                },
                "layer_stream",
                Some(1),
            ),
            // The second clip carries the layer on another packet id.
            (
                &|d| {
                    layer_streams(d)
                        .iter_mut()
                        .filter(|s| s.pid == 0x1015)
                        .for_each(|s| s.pid = 0x1016)
                },
                "layer_packet_id",
                Some(1),
            ),
            // The second item's program is not known.
            (
                &|d| d.titles[0].play_items[1].program = None,
                "layer_stream",
                Some(1),
            ),
        ];
        for (change, check, item) in cases {
            let mut disc = dolby_vision(&clips);
            change(&mut disc);
            let hold = copy_of(&disc, &clips).expect_err(check);
            assert_eq!(
                hold.reason,
                DiscImportReason::DolbyVisionUnclear.into(),
                "{check}"
            );
            assert_eq!(
                fact(&hold, reason::DISC_DOLBY_VISION_CHECK_FACT),
                json!(check)
            );
            assert_eq!(
                fact(&hold, reason::DISC_PLAY_ITEM_FACT),
                item.map_or(Value::Null, |item| json!(item)),
                "{check}"
            );
        }
        // Without a layer path, the extra stream is not read as a layer.
        let mut plain = dolby_vision(&clips);
        plain.titles[0].subpaths.pop();
        let remux = copy_of(&plain, &clips).expect("copyable");
        assert_eq!(remux.dolby_vision_layer, None);
        assert!(remux.items.iter().all(|item| item.tracks.len() == 4));
    }

    #[test]
    fn an_item_without_a_range_in_one_program_sequence_is_held() {
        for change in [
            (|play: &mut scryer_media_types::DiscPlayItem| play.byte_offset = None)
                as fn(&mut scryer_media_types::DiscPlayItem),
            |play| play.crosses_programs = Some(true),
            |play| play.crosses_programs = None,
            |play| play.byte_length = Some(0),
        ] {
            let mut film = copyable("00800", 121.0, &["00010", "00011"]);
            change(&mut film.play_items[1]);
            let disc = disc(vec![film]);
            let choice = decide(&disc, &evidence()).expect("clear");
            let hold = remux(
                &disc,
                &choice,
                "/synthetic/disc".into(),
                "BDMV/STREAM",
                &listed(&["00010", "00011"]),
            )
            .expect_err("held");
            assert_eq!(hold.reason, DiscImportReason::SeamUnaligned.into());
            assert_eq!(fact(&hold, reason::DISC_PLAY_ITEM_FACT), json!(1));
        }
    }

    #[test]
    fn a_clip_missing_from_the_listing_or_an_overflowing_range_is_held() {
        let disc_of = |film: DiscTitle| disc(vec![film]);
        let film = disc_of(copyable("00800", 121.0, &["00010", "00011"]));
        let choice = decide(&film, &evidence()).expect("clear");
        let hold = remux(
            &film,
            &choice,
            "/synthetic/disc".into(),
            "BDMV/STREAM",
            &listed(&["00010"]),
        )
        .expect_err("held");
        assert_eq!(hold.reason, DiscImportReason::StreamsUnclear.into());
        assert_eq!(
            fact(&hold, reason::DISC_STREAM_CATEGORY_FACT),
            json!("clip")
        );

        let mut overflowing = copyable("00800", 121.0, &["00010"]);
        overflowing.play_items[0].byte_offset = Some(u64::MAX - 10);
        let overflowing = disc_of(overflowing);
        let choice = decide(&overflowing, &evidence()).expect("clear");
        assert_eq!(
            remux(
                &overflowing,
                &choice,
                "/synthetic/disc".into(),
                "BDMV/STREAM",
                &listed(&["00010"]),
            )
            .expect_err("held")
            .reason,
            DiscImportReason::LayoutTooLarge.into()
        );
    }

    mod dvd {
        use super::*;
        use crate::transcoding::jobs::disc::{DiscPart, DvdPicture, RemuxTrack};
        use scryer_media_types::{Chapter, DvdCell, StreamDetail, StreamKind, StreamMetadata};

        fn stream(kind: StreamKind, codec: &str, id: &str, language: Option<&str>) -> StreamDetail {
            StreamDetail {
                kind,
                codec: Some(codec.into()),
                width: (kind == StreamKind::Video).then_some(720),
                height: (kind == StreamKind::Video).then_some(480),
                language: language.map(str::to_owned),
                metadata: StreamMetadata {
                    id: Some(id.into()),
                    ..Default::default()
                },
                ..Default::default()
            }
        }

        /// One cell of title set 1: its sectors, its video object, its
        /// presentation times (90 kHz) and its listed length.
        fn cell(
            sectors: (u32, u32),
            vob_id: u16,
            times: Option<(u32, u32)>,
            joins: bool,
            seconds: f64,
        ) -> DiscSegment {
            DiscSegment {
                path: format!("VIDEO_TS/VTS_01_TITLE.VOB#{}-{}", sectors.0, sectors.1),
                out_seconds: seconds,
                dvd_cell: Some(DvdCell {
                    first_sector: sectors.0,
                    last_sector: sectors.1,
                    last_unit_sector: sectors.1,
                    vob_id,
                    cell_id: 1,
                    seamless: joins,
                    stc_discontinuity: !joins,
                    start_90k: times.map(|times| times.0),
                    end_90k: times.map(|times| times.1),
                }),
                ..Default::default()
            }
        }

        /// A 90-minute film of three cells: the first two play on in video
        /// object 1, the third restarts the clock in video object 2 and runs
        /// past the end of the first video object file.
        fn film() -> DiscTitle {
            DiscTitle {
                id: "1".into(),
                duration_seconds: Some(90.0 * 60.0),
                angle_count: 1,
                segments: vec![
                    cell((0, 99), 1, Some((9_000, 90_009_000)), false, 1000.0),
                    cell((100, 199), 1, Some((90_009_000, 180_009_000)), true, 1000.0),
                    cell((200, 349), 2, Some((4_500, 306_004_500)), false, 3400.0),
                ],
                chapters: vec![
                    Chapter {
                        start_seconds: 0.0,
                        ..Default::default()
                    },
                    Chapter {
                        start_seconds: 2000.0,
                        ..Default::default()
                    },
                ],
                streams: vec![
                    stream(StreamKind::Video, "mpeg2video", "00e0", None),
                    stream(StreamKind::Audio, "ac3", "bd81", Some("es")),
                    stream(StreamKind::Audio, "pcm_dvd", "bda0", Some("en")),
                    stream(StreamKind::Audio, "mp2", "00c0", None),
                    stream(StreamKind::Subtitle, "dvd_subtitle", "bd20", Some("en")),
                    stream(StreamKind::Subtitle, "dvd_subtitle", "bd21", Some("en")),
                ],
                subpicture_palette: vec![0x0010_8080; 16],
                report: ProbeReport {
                    status: ProbeStatus::Complete,
                    ..Default::default()
                },
                ..Default::default()
            }
        }

        fn extra() -> DiscTitle {
            DiscTitle {
                id: "2".into(),
                duration_seconds: Some(20.0 * 60.0),
                segments: vec![cell((350, 399), 3, Some((0, 900)), false, 20.0 * 60.0)],
                ..film()
            }
        }

        fn dvd(titles: Vec<DiscTitle>) -> DiscMetadata {
            DiscMetadata {
                disc_type: "dvd".into(),
                titles,
                ..Default::default()
            }
        }

        /// Title set 1's files: 300 sectors, then 100, as listed.
        fn listing() -> Vec<(String, u64)> {
            vec![
                ("VIDEO_TS.IFO".into(), 2048),
                ("vts_01_2.vob".into(), 100 * 2048),
                ("VTS_01_0.VOB".into(), 2048),
                ("VTS_01_1.VOB".into(), 300 * 2048),
                ("VTS_02_1.VOB".into(), 2048),
            ]
        }

        /// A title as the disc reader holds it for `found`: no length and no
        /// cells.
        fn held_for(found: DvdNavigationWarning) -> DiscTitle {
            DiscTitle {
                id: "3".into(),
                angle_count: 1,
                report: ProbeReport {
                    status: ProbeStatus::Unsupported,
                    warnings: vec![ProbeWarning {
                        code: found.code().into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                ..Default::default()
            }
        }

        /// A title whose play order the disc does not give may be the film,
        /// so no other title is chosen by its length, with a runtime or
        /// without; a lookup or the operator still names one.
        #[test]
        fn a_title_of_unknown_play_order_holds_the_automatic_choice() {
            for found in [
                DvdNavigationWarning::ProgramChainsNotLinked,
                DvdNavigationWarning::ProgramChainRevisited,
                DvdNavigationWarning::ProgramChainLoop,
                DvdNavigationWarning::ProgramChainAngles,
                DvdNavigationWarning::ProgramChainStreamsDiffer,
            ] {
                let disc = dvd(vec![film(), held_for(found)]);
                for runtime_seconds in [None, Some(90.0 * 60.0)] {
                    let hold = held(
                        &disc,
                        &DiscEvidence {
                            runtime_seconds,
                            lookup: None,
                        },
                    );
                    assert_eq!(
                        hold.reason,
                        DiscImportReason::TitleUnclear.into(),
                        "{found:?}"
                    );
                    assert_eq!(fact(&hold, reason::DISC_TITLE_FACT), json!("3"));
                }
                let picked = film_title(&disc, &DiscEvidence::default(), Some("1")).unwrap();
                assert_eq!(picked.title_id, "1", "{found:?}");
                assert!(could_hold_film(&dvd(vec![held_for(found)])), "{found:?}");
                assert!(offered_titles_exclude(&disc, "3"), "{found:?}");
            }
        }

        fn offered_titles_exclude(disc: &DiscMetadata, id: &str) -> bool {
            candidates(disc)
                .iter()
                .all(|candidate| candidate.title.id != id)
        }

        #[test]
        fn a_title_held_for_other_navigation_leaves_the_film_clear() {
            for found in [
                DvdNavigationWarning::DynamicNavigation,
                DvdNavigationWarning::InteractiveProgramChain,
                DvdNavigationWarning::ProgramChainCommands,
                DvdNavigationWarning::InterleavedAngles,
                DvdNavigationWarning::CellNavigation,
            ] {
                let disc = dvd(vec![film(), held_for(found)]);
                let evidence = DiscEvidence {
                    runtime_seconds: Some(90.0 * 60.0),
                    lookup: None,
                };
                assert_eq!(decide(&disc, &evidence).unwrap().title_id, "1", "{found:?}");
                assert!(!could_hold_film(&dvd(vec![held_for(found)])), "{found:?}");
            }
        }

        /// A title whose first commands may call a menu before it plays has
        /// its cells and its length, and is chosen by them as any other.
        #[test]
        fn a_title_guarded_at_its_start_is_chosen_like_any_other() {
            let guarded = DiscTitle {
                dvd_entry_guards: vec![
                    serde_json::from_value(json!({
                        "kind": "call",
                        "target": { "kind": "manager_chain", "chain": 2 },
                        "comparison": {
                            "left": { "general": 0 },
                            "operator": "equal",
                            "right": { "value": 0 },
                        },
                        "resume_cell": 1,
                    }))
                    .expect("a guard"),
                ],
                ..film()
            };
            let disc = dvd(vec![guarded, extra()]);
            let choice = decide(&disc, &DiscEvidence::default()).expect("the film");
            assert_eq!(choice.title_id, "1");
            assert!(!offered_titles_exclude(&disc, "1"));
        }

        #[test]
        fn a_dvd_film_is_chosen_and_copied_cell_run_by_cell_run_across_its_files() {
            let disc = dvd(vec![film(), extra()]);
            let choice = decide(&disc, &DiscEvidence::default()).expect("the film");
            assert_eq!(choice.title_id, "1");
            assert_eq!(choice.video.pid, Some(0x1e0));
            assert_eq!(
                choice
                    .audio
                    .iter()
                    .map(|stream| (stream.pid, stream.language.as_deref()))
                    .collect::<Vec<_>>(),
                [
                    (Some(0x81), Some("spa")),
                    (Some(0xa0), Some("eng")),
                    (Some(0x1c0), None)
                ]
            );

            let remux = remux(
                &disc,
                &choice,
                "/synthetic/dvd".into(),
                "VIDEO_TS",
                &listing(),
            )
            .expect("the copy");
            assert_eq!(
                remux
                    .tracks
                    .iter()
                    .map(|track| (track.codec_id.as_str(), track.language.as_deref()))
                    .collect::<Vec<_>>(),
                [
                    ("V_MPEG2", None),
                    ("A_AC3", Some("spa")),
                    ("A_FLAC", Some("eng")),
                    ("A_MPEG/L2", None),
                    ("S_VOBSUB", Some("eng")),
                    ("S_VOBSUB", Some("eng")),
                ]
            );
            assert_eq!(
                remux.dvd,
                Some(DvdPicture {
                    video: crate::transcoding::jobs::disc::DvdVideoCodec::Mpeg2,
                    width: 720,
                    height: 480,
                    palette: vec![0x0010_8080; 16],
                })
            );
            // Two items: cells 1 and 2 as one, then cell 3, which starts a
            // new clock and reads on into the second file.
            assert_eq!(remux.items.len(), 2);
            let first = &remux.items[0];
            assert_eq!(
                (first.clip_path.as_str(), first.offset, first.length),
                ("VIDEO_TS/VTS_01_1.VOB", 0, 200 * 2048)
            );
            assert!(first.continued.is_empty());
            assert_eq!((first.in_45k, first.out_45k), (4_500, 90_004_500));
            let second = &remux.items[1];
            assert_eq!(
                (second.clip_path.as_str(), second.offset, second.length),
                ("VIDEO_TS/VTS_01_1.VOB", 200 * 2048, 100 * 2048)
            );
            assert_eq!(
                second.continued,
                [DiscPart {
                    clip_path: "VIDEO_TS/vts_01_2.vob".into(),
                    offset: 0,
                    length: 50 * 2048,
                }]
            );
            assert_eq!(
                (second.in_45k, second.out_45k, second.connection),
                (2_250, 153_002_250, 1)
            );
            assert_eq!(second.bytes(), 150 * 2048);
            assert_eq!(
                second.tracks,
                [
                    RemuxTrack::Copy { stream_id: 0x1e0 },
                    RemuxTrack::Copy { stream_id: 0x81 },
                    RemuxTrack::Lpcm { stream_id: 0xa0 },
                    RemuxTrack::Copy { stream_id: 0x1c0 },
                    RemuxTrack::Copy { stream_id: 0x20 },
                    RemuxTrack::Copy { stream_id: 0x21 },
                ]
            );
            // The second chapter starts the third cell: where the copy lays
            // that cell, not the listed 2000 s.
            assert_eq!(
                remux
                    .chapters
                    .iter()
                    .map(|chapter| chapter.at_45k)
                    .collect::<Vec<_>>(),
                [0, 90_000_000]
            );
            assert_eq!(remux.forced_subtitle, None);
        }

        /// A last chapter with less than a second left to the title's end is
        /// the disc's end mark, not a chapter.
        #[test]
        fn a_dvds_end_mark_is_not_a_chapter() {
            // The cells are laid out over 5400 s.
            for (at, kept) in [(5_399.5, 2), (5_398.9, 3)] {
                let mut title = film();
                title.chapters.push(Chapter {
                    start_seconds: at,
                    ..Default::default()
                });
                let remux = copied(title);
                assert_eq!(remux.chapters.len(), kept, "{at}");
            }
        }

        /// The subtitle track the disc marks as forced captions keeps the
        /// mark in the copy.
        #[test]
        fn a_dvds_forced_captions_are_marked_in_the_copy() {
            let mut title = film();
            for stream in &mut title.streams {
                stream.metadata.disposition.forced =
                    Some(stream.metadata.id.as_deref() == Some("bd21"));
            }
            let remux = copied(title);
            let forced = remux.forced_subtitle.expect("marked") as usize;
            assert_eq!(remux.tracks[forced].pid, 0x21);
        }

        fn copied(title: DiscTitle) -> crate::transcoding::jobs::disc::DiscRemux {
            let disc = dvd(vec![title]);
            let choice = film_title(&disc, &DiscEvidence::default(), Some("1")).expect("the film");
            remux(
                &disc,
                &choice,
                "/synthetic/dvd".into(),
                "VIDEO_TS",
                &listing(),
            )
            .expect("copyable")
        }

        #[test]
        fn a_dvd_title_the_copy_cannot_lay_out_is_held_with_its_reason() {
            let fact = |hold: &DiscHold, key: &str| {
                hold.facts
                    .iter()
                    .find(|(name, _)| *name == key)
                    .map(|(_, value)| value.clone())
            };
            let copy = |title: DiscTitle, listing: &[(String, u64)]| {
                let disc = dvd(vec![title]);
                let choice = film_title(&disc, &DiscEvidence::default(), Some("1"))?;
                remux(&disc, &choice, "/synthetic/dvd".into(), "VIDEO_TS", listing)
            };

            // A cell whose navigation packs gave no times.
            let mut untimed = film();
            untimed.segments[1].dvd_cell.as_mut().unwrap().end_90k = None;
            let hold = copy(untimed, &listing()).unwrap_err();
            assert_eq!(hold.reason, DiscImportReason::SeamUnaligned.into());
            assert_eq!(fact(&hold, reason::DISC_PLAY_ITEM_FACT), Some(json!(1)));

            // Subpictures with no palette to show them in.
            let mut unpainted = film();
            unpainted.subpicture_palette.clear();
            let hold = copy(unpainted, &listing()).unwrap_err();
            assert_eq!(hold.reason, DiscImportReason::StreamsUnclear.into());
            assert_eq!(
                fact(&hold, reason::DISC_STREAM_CATEGORY_FACT),
                Some(json!("palette"))
            );

            // A stream the copy does not carry.
            let mut odd = film();
            odd.streams[1].metadata.id = Some("bdff".into());
            let hold = copy(odd, &listing()).unwrap_err();
            assert_eq!(hold.reason, DiscImportReason::StreamsUnclear.into());
            assert_eq!(
                fact(&hold, reason::DISC_STREAM_CATEGORY_FACT),
                Some(json!("audio"))
            );

            // A video object file the folder does not have.
            let short: Vec<(String, u64)> = listing()
                .into_iter()
                .filter(|(name, _)| !name.eq_ignore_ascii_case("VTS_01_2.VOB"))
                .collect();
            let hold = copy(film(), &short).unwrap_err();
            assert_eq!(hold.reason, DiscImportReason::StreamsUnclear.into());
            assert_eq!(fact(&hold, reason::DISC_PLAY_ITEM_FACT), Some(json!(2)));
            assert_eq!(
                fact(&hold, reason::DISC_STREAM_CATEGORY_FACT),
                Some(json!("clip"))
            );

            // Two films of one length are no clearer on a DVD.
            let twin = DiscTitle {
                id: "2".into(),
                segments: vec![cell((400, 499), 3, Some((0, 900)), false, 5400.0)],
                ..film()
            };
            let hold = decide(&dvd(vec![film(), twin]), &DiscEvidence::default()).unwrap_err();
            assert_eq!(hold.reason, DiscImportReason::TitleUnclear.into());
        }
    }
}
