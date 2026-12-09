//! Decides whether a Blu-ray disc says, on its own, which title is the film
//! and which streams it has. Anything short of that is a hold for review.
//!
//! The rules read only what the disc reader reported; nothing here touches
//! the disk.

use std::collections::{HashMap, HashSet};

use scryer_media_types::{
    DiscIndex, DiscMetadata, DiscStreamTable, DiscTableStream, DiscTitle, ProbeStatus, warning,
};
use serde_json::{Value, json};

use crate::error_reasons::import as reason;

/// A title shorter than this is not a film.
const MIN_FILM_SECONDS: f64 = 40.0 * 60.0;
/// More long titles than this is a disc that hides its film among copies.
const MAX_CANDIDATES: usize = 20;
/// Two different titles this close in length cannot be told apart.
const SIMILAR_LENGTH: f64 = 0.10;
/// The film must be this many times longer than any other title.
const CLEAR_LENGTH_RATIO: f64 = 1.5;
/// How far the film may be from the runtime Scryer knows for the movie.
const RUNTIME_BAND: f64 = 0.15;
/// How far a looked-up title's length may be from the local playlist's.
const LOOKUP_DURATION_SLACK_SECONDS: f64 = 1.0;

/// Blu-ray coding types the remux carries over.
const AUDIO_CODING_TYPES: [u8; 7] = [0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86];
const PRESENTATION_GRAPHICS: u8 = 0x90;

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

/// Why a disc waits for review: a reason from [`reason`] and its facts.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DiscHold {
    pub(crate) reason: &'static str,
    pub(crate) facts: Vec<(&'static str, Value)>,
}

impl DiscHold {
    fn new(reason: &'static str) -> Self {
        Self {
            reason,
            facts: Vec::new(),
        }
    }

    fn fact(mut self, key: &'static str, value: Value) -> Self {
        self.facts.push((key, value));
        self
    }
}

/// The film's title and streams, or the reason the disc is held.
pub(crate) fn decide(
    disc: &DiscMetadata,
    evidence: &DiscEvidence<'_>,
) -> Result<DiscChoice, DiscHold> {
    if !matches!(disc.disc_type.as_str(), "bluray" | "uhd_bluray") {
        return Err(DiscHold::new(reason::DISC_FORMAT_UNSUPPORTED)
            .fact(reason::DISC_FORMAT_FACT, json!(disc.disc_type)));
    }
    let Some(index) = &disc.index else {
        return Err(DiscHold::new(reason::DISC_NAVIGATION_INCOMPLETE));
    };
    // A playlist that could not be read has no length, so it cannot be ruled
    // out as the film.
    if let Some(title) = disc
        .titles
        .iter()
        .find(|title| title.report.status == ProbeStatus::Malformed)
    {
        return Err(DiscHold::new(reason::DISC_NAVIGATION_INCOMPLETE)
            .fact(reason::DISC_TITLE_FACT, json!(title.id)));
    }
    let long = |title: &&DiscTitle| seconds(title) >= MIN_FILM_SECONDS;
    if let Some(title) = disc
        .titles
        .iter()
        .filter(long)
        .find(|title| title.report.status == ProbeStatus::Encrypted)
    {
        return Err(
            DiscHold::new(reason::DISC_SCRAMBLED).fact(reason::DISC_TITLE_FACT, json!(title.id))
        );
    }

    let mut candidates: Vec<&DiscTitle> = disc
        .titles
        .iter()
        .filter(long)
        .filter(|title| title.report.status != ProbeStatus::Unsupported && !is_still(title))
        .collect();
    // Longest first; equal lengths keep the disc's order.
    candidates.sort_by(|a, b| seconds(b).total_cmp(&seconds(a)));
    let unclear = || {
        DiscHold::new(reason::DISC_TITLE_UNCLEAR)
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
            )
    };
    let Some(&longest) = candidates.first() else {
        return Err(
            match disc.titles.iter().filter(long).find(|t| is_still(t)) {
                Some(still) => DiscHold::new(reason::DISC_STILL_OR_INTERACTIVE)
                    .fact(reason::DISC_TITLE_FACT, json!(still.id)),
                None => unclear(),
            },
        );
    };
    if candidates.len() > MAX_CANDIDATES {
        return Err(unclear());
    }
    // Different cuts, or copies made to hide the film.
    for (at, a) in candidates.iter().enumerate() {
        for b in &candidates[at + 1..] {
            if seconds(a) - seconds(b) > seconds(a) * SIMILAR_LENGTH {
                // Sorted by length: every later title is further away still.
                break;
            }
            if clips(a).ne(clips(b)) {
                return Err(unclear());
            }
        }
    }

    let looked_up = evidence.lookup.and_then(|lookup| {
        candidates.iter().copied().find(|title| {
            title.id == lookup.title_id
                && clips(title)
                    .map(clip_number)
                    .eq(lookup.clips.iter().copied().map(Some))
                && (seconds(title) - lookup.duration_seconds).abs() <= LOOKUP_DURATION_SLACK_SECONDS
        })
    });
    let (film, by) = match looked_up {
        Some(title) => (title, ClearBy::Lookup),
        None => {
            let java = index
                .first_play
                .iter()
                .chain(&index.titles)
                .any(|entry| entry.java_object.is_some());
            if java {
                return Err(DiscHold::new(reason::DISC_BDJ_UNRESOLVED));
            }
            let stands_out = candidates[1..].iter().all(|other| {
                clips(other).eq(clips(longest))
                    || seconds(longest) >= seconds(other) * CLEAR_LENGTH_RATIO
            });
            let started = longest
                .id
                .parse()
                .is_ok_and(|playlist: u32| started_playlists(disc, index).contains(&playlist));
            let runtime_agrees = evidence.runtime_seconds.is_none_or(|runtime| {
                runtime > 0.0 && (seconds(longest) - runtime).abs() <= runtime * RUNTIME_BAND
            });
            if !(stands_out && started && runtime_agrees) {
                return Err(unclear());
            }
            (longest, ClearBy::DiscEvidence)
        }
    };
    if film.angle_count > 1 {
        return Err(DiscHold::new(reason::DISC_MULTI_ANGLE)
            .fact(reason::DISC_ANGLE_COUNT_FACT, json!(film.angle_count)));
    }

    let table = streams(disc, film)?;
    Ok(DiscChoice {
        title_id: film.id.clone(),
        by,
        video: table.video[0].clone(),
        audio: table.audio.clone(),
        subtitles: table.subtitles.clone(),
    })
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

fn seconds(title: &DiscTitle) -> f64 {
    title
        .duration_seconds
        .filter(|seconds| seconds.is_finite())
        .unwrap_or(0.0)
}

fn is_still(title: &DiscTitle) -> bool {
    title
        .report
        .warnings
        .iter()
        .any(|found| found.code == warning::BLURAY_STILL)
}

/// The clips a title plays, in order.
fn clips(title: &DiscTitle) -> impl Iterator<Item = &str> {
    title.segments.iter().map(|segment| segment.path.as_str())
}

/// The number in a clip's file name: `10` for `BDMV/STREAM/00010.M2TS`.
fn clip_number(path: &str) -> Option<u32> {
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

/// The title's stream list, when every clip it plays offers the same one and
/// every stream in it can be carried over.
fn streams<'a>(disc: &DiscMetadata, title: &'a DiscTitle) -> Result<&'a DiscStreamTable, DiscHold> {
    let hold = |item: usize, category: &'static str, position: usize| {
        DiscHold::new(reason::DISC_STREAMS_UNCLEAR)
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

#[cfg(test)]
mod tests {
    use super::*;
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
            reason::DISC_TITLE_UNCLEAR
        );
        // The disc starts some other playlist.
        let mut other = disc(vec![film()]);
        other.movie_objects[1].playlists = vec![1];
        assert_eq!(held(&other, &evidence()).reason, reason::DISC_TITLE_UNCLEAR);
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
            reason::DISC_TITLE_UNCLEAR
        );
        // No known runtime: the check is skipped.
        let no_runtime = DiscEvidence {
            runtime_seconds: None,
            ..evidence()
        };
        assert!(decide(&disc(vec![film()]), &no_runtime).is_ok());
        // Another title is more than two thirds as long.
        let close = disc(vec![film(), title("00801", 100.0, &["00020"])]);
        let hold = held(&close, &evidence());
        assert_eq!(hold.reason, reason::DISC_TITLE_UNCLEAR);
        assert_eq!(fact(&hold, reason::DISC_CANDIDATE_COUNT_FACT), json!(2));
        assert_eq!(
            fact(&hold, reason::DISC_TOP_DURATIONS_FACT),
            json!([7260, 6000])
        );
        // A title of any length that plays the same clips is the same film.
        let same = disc(vec![film(), title("00801", 120.0, &["00010"])]);
        assert!(decide(&same, &evidence()).is_ok());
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
        assert_eq!(held(&disc, &with_lookup).reason, reason::DISC_TITLE_UNCLEAR);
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
        assert_eq!(hold.reason, reason::DISC_TITLE_UNCLEAR);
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
        assert_eq!(held(&java, &evidence()).reason, reason::DISC_BDJ_UNRESOLVED);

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
            assert_eq!(held(&java, &evidence).reason, reason::DISC_BDJ_UNRESOLVED);
        }
    }

    #[test]
    fn a_multi_angle_film_is_held() {
        let mut film = title("00800", 121.0, &["00010"]);
        film.angle_count = 3;
        let hold = held(&disc(vec![film]), &evidence());
        assert_eq!(hold.reason, reason::DISC_MULTI_ANGLE);
        assert_eq!(fact(&hold, reason::DISC_ANGLE_COUNT_FACT), json!(3));
    }

    #[test]
    fn discs_that_cannot_be_read_as_a_film_are_held_with_the_cause() {
        let film = || title("00800", 121.0, &["00010"]);

        let mut dvd = disc(vec![film()]);
        dvd.disc_type = "dvd".into();
        let hold = held(&dvd, &evidence());
        assert_eq!(hold.reason, reason::DISC_FORMAT_UNSUPPORTED);
        assert_eq!(fact(&hold, reason::DISC_FORMAT_FACT), json!("dvd"));

        let mut no_index = disc(vec![film()]);
        no_index.index = None;
        assert_eq!(
            held(&no_index, &evidence()).reason,
            reason::DISC_NAVIGATION_INCOMPLETE
        );

        let mut unread = DiscTitle {
            id: "00900".into(),
            ..Default::default()
        };
        unread.report.status = ProbeStatus::Malformed;
        let hold = held(&disc(vec![film(), unread]), &evidence());
        assert_eq!(hold.reason, reason::DISC_NAVIGATION_INCOMPLETE);
        assert_eq!(fact(&hold, reason::DISC_TITLE_FACT), json!("00900"));

        let mut scrambled = film();
        scrambled.report.status = ProbeStatus::Encrypted;
        let hold = held(&disc(vec![scrambled]), &evidence());
        assert_eq!(hold.reason, reason::DISC_SCRAMBLED);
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
        assert_eq!(hold.reason, reason::DISC_STILL_OR_INTERACTIVE);

        let hold = held(&disc(vec![title("00001", 12.0, &["00001"])]), &evidence());
        assert_eq!(hold.reason, reason::DISC_TITLE_UNCLEAR);
        assert_eq!(fact(&hold, reason::DISC_CANDIDATE_COUNT_FACT), json!(0));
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
            assert_eq!(hold.reason, reason::DISC_STREAMS_UNCLEAR);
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
            assert_eq!(hold.reason, reason::DISC_STREAMS_UNCLEAR);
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
            assert_eq!(hold.reason, reason::DISC_STREAMS_UNCLEAR);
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
}
