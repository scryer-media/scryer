//! Choosing the film on a Blu-ray disc kept as a folder: the titles an
//! operator picks from in manual import.
//!
//! The titles listed, the automatic choice and the hold reason all come from
//! `media::disc_selection`, the rules the import itself applies; nothing here
//! judges a title on its own. Folders are read through the disc import's
//! reader, once per folder.

#[cfg(any(feature = "runtime-media-analysis", test))]
use std::collections::{HashMap, HashSet};
use std::path::Path;
#[cfg(any(feature = "runtime-media-analysis", test))]
use std::path::PathBuf;

#[cfg(any(feature = "runtime-media-analysis", test))]
use scryer_domain::DiscTitleId;
use scryer_domain::OpticalChapterRange;
#[cfg(any(feature = "runtime-media-analysis", test))]
use scryer_media_types::{
    Codec, DiscClip, DiscMetadata, DiscStreamTable, DiscTitle, StreamDetail, StreamKind,
};

use crate::error_reasons::disc::DiscHoldReason;
#[cfg(any(feature = "runtime-media-analysis", test))]
use crate::media::disc_pieces::is_chapter_piece;
use crate::optical::OpticalTitleSplit;

/// The most titles listed for one disc. The automatic selection holds any
/// disc with more film-length candidates than this, so a longer list would
/// show the operator titles nothing else weighs either.
#[cfg(any(feature = "runtime-media-analysis", test))]
pub(crate) const LISTED_TITLE_LIMIT: usize = 20;

/// The most disc folders read for one download, by the import and by the
/// manual-import preview alike. A download with more is a collection, which
/// does not say which disc is the film: the import holds it, and the preview
/// lists the first ones under that hold and the rest as plain clips.
#[cfg(any(feature = "runtime-media-analysis", test))]
pub(crate) const MAX_DISC_FOLDERS_READ: usize = 4;

/// The disc folders a preview reads, and whether the download has more.
#[cfg(any(feature = "runtime-media-analysis", test))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DiscFolders {
    /// Each folder with the index of its largest clip, which stands for the
    /// disc; at most [`MAX_DISC_FOLDERS_READ`].
    pub(crate) read: Vec<(usize, PathBuf)>,
    /// The download holds more disc folders than [`MAX_DISC_FOLDERS_READ`].
    pub(crate) more: bool,
}

/// The codec of a disc audio stream, by its Blu-ray coding type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscAudioCodec {
    /// Linear PCM (0x80).
    Lpcm,
    /// Dolby Digital (0x81).
    Ac3,
    /// DTS (0x82).
    Dts,
    /// Dolby TrueHD (0x83).
    TrueHd,
    /// Dolby Digital Plus (0x84).
    Eac3,
    /// DTS-HD High Resolution Audio (0x85).
    DtsHdHra,
    /// DTS-HD Master Audio (0x86).
    DtsHdMa,
    /// Any other coding type.
    Other,
}

impl DiscAudioCodec {
    #[cfg(any(feature = "runtime-media-analysis", test))]
    fn from_coding_type(coding_type: u8) -> Self {
        match coding_type {
            0x80 => Self::Lpcm,
            0x81 => Self::Ac3,
            0x82 => Self::Dts,
            0x83 => Self::TrueHd,
            0x84 => Self::Eac3,
            0x85 => Self::DtsHdHra,
            0x86 => Self::DtsHdMa,
            _ => Self::Other,
        }
    }

    /// The codec a DVD title set names for an audio stream.
    #[cfg(any(feature = "runtime-media-analysis", test))]
    fn of_dvd(stream: &StreamDetail) -> Self {
        match stream.codec {
            Some(Codec::Ac3) => Self::Ac3,
            Some(Codec::Dts) => Self::Dts,
            Some(Codec::PcmDvd) => Self::Lpcm,
            _ => Self::Other,
        }
    }
}

/// The channel layout a clip declares for an audio stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscAudioLayout {
    Mono,
    Stereo,
    MultiChannel,
    /// A stereo and a multi-channel presentation in one stream.
    StereoAndMultiChannel,
}

impl DiscAudioLayout {
    /// The layout a clip's audio format code names; `None` for reserved codes.
    #[cfg(any(feature = "runtime-media-analysis", test))]
    fn from_format_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::Mono),
            3 => Some(Self::Stereo),
            6 => Some(Self::MultiChannel),
            12 => Some(Self::StereoAndMultiChannel),
            _ => None,
        }
    }

    /// The layout of a stream with this many channels.
    #[cfg(any(feature = "runtime-media-analysis", test))]
    fn of_channels(channels: i32) -> Option<Self> {
        match channels {
            1 => Some(Self::Mono),
            2 => Some(Self::Stereo),
            3.. => Some(Self::MultiChannel),
            _ => None,
        }
    }
}

/// An audio stream of a title, as the title's stream list and the clip
/// information describe it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscFolderAudioTrack {
    pub language: Option<String>,
    pub codec: DiscAudioCodec,
    /// Channels the clip declares; known only for mono and stereo.
    pub channels: Option<u8>,
    pub layout: Option<DiscAudioLayout>,
}

/// A subtitle stream of a title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscFolderSubtitleTrack {
    pub language: Option<String>,
}

/// One title of a disc folder, with what the pick dialog shows.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscFolderTitle {
    /// The playlist id, as the disc reader reports title ids.
    pub id: String,
    /// The title's length; `None` when the playlist did not establish one.
    pub duration_seconds: Option<f64>,
    pub chapter_count: usize,
    /// How many clips the title plays, one per play item.
    pub clip_count: usize,
    pub angle_count: u32,
    /// The audio streams of the title's first stream list, in player order.
    pub audio: Vec<DiscFolderAudioTrack>,
    /// The subtitle streams of that list, in player order.
    pub subtitles: Vec<DiscFolderSubtitleTrack>,
    /// The title plays a Dolby Vision enhancement layer.
    pub dolby_vision: bool,
    /// Other listed titles that play exactly the same clips.
    pub same_clips_as: Vec<String>,
    /// Among this title and `same_clips_as`, the listed one whose streams
    /// hold every other's, which the automatic import copies.
    pub same_clips_copied_title_id: Option<String>,
    /// The title this one is a part of: one play item of a playlist, or a
    /// run of a title's chapters.
    pub part_of: Option<DiscFolderTitlePart>,
    /// How this title of a series disc is split by its chapters.
    pub split: OpticalTitleSplit,
    /// How many titles the disc reader made of this title's play items.
    pub part_count: usize,
    /// A series disc's play-all, which is not offered: its episodes are the
    /// titles it plays. It plays three or more, or two that the disc's menu
    /// starts together and each on its own.
    pub play_all: bool,
    /// A series disc's title that plays two others, and no menu says it is a
    /// play-all: one of two episodes, or one long episode the disc also
    /// lists in two halves. It
    /// is offered; the operator tells which.
    pub possible_play_all: bool,
}

/// What a title that is a part of another plays of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscFolderTitlePart {
    /// The other title's id.
    pub title_id: String,
    /// The play item, from 0; `None` for a run of chapters.
    pub item: Option<u32>,
    /// The chapters; `None` for a play item.
    pub chapters: Option<OpticalChapterRange>,
}

#[cfg(any(feature = "runtime-media-analysis", test))]
impl DiscFolderTitlePart {
    /// What `title` is a part of.
    fn of(title: &DiscTitle) -> Option<Self> {
        let of = title.part_of.as_ref()?;
        Some(match DiscTitleId::parse(&title.id) {
            DiscTitleId::Chapters {
                parent,
                first,
                last,
            } => Self {
                title_id: parent,
                item: None,
                chapters: Some(OpticalChapterRange { first, last }),
            },
            DiscTitleId::Whole(_) | DiscTitleId::PlayItem { .. } => Self {
                title_id: of.title_id.clone(),
                item: Some(of.item),
                chapters: None,
            },
        })
    }
}

/// The titles of a disc folder an operator picks the film from.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscFolderTitles {
    /// Why automatic import holds the disc, as an `import` reason code;
    /// `None` when the disc names its film on its own.
    pub hold_reason: Option<DiscHoldReason>,
    /// The title automatic selection chooses; `None` when it holds.
    pub automatic_title_id: Option<String>,
    /// How many titles the disc has, listed or not; a run of a title's
    /// chapters is not one.
    pub title_count: usize,
    /// For a film, every title that could be the film, longest first, at
    /// most [`LISTED_TITLE_LIMIT`]; the automatic choice is always among
    /// them. For a series disc, every title that could hold an episode, in
    /// the disc's order.
    pub titles: Vec<DiscFolderTitle>,
}

/// The folder holding the disc whose `BDMV/STREAM` or `VIDEO_TS` directory
/// holds `clip`, whatever the letter case of the names. Judged from the path
/// alone.
pub(crate) fn disc_folder_root(clip: &Path) -> Option<&Path> {
    let named = |dir: &Path, name: &str| {
        dir.file_name()
            .and_then(|found| found.to_str())
            .is_some_and(|found| found.eq_ignore_ascii_case(name))
    };
    let parent = clip.parent()?;
    if named(parent, "VIDEO_TS") {
        return parent.parent();
    }
    let bdmv = parent.parent()?;
    if named(parent, "STREAM") && named(bdmv, "BDMV") {
        bdmv.parent()
    } else {
        None
    }
}

#[cfg(any(feature = "runtime-media-analysis", test))]
/// What the pick dialog lists for `disc`, judged on `evidence`, the evidence
/// the import weighs.
pub(crate) fn list_titles(
    disc: &DiscMetadata,
    evidence: &crate::media::disc_selection::DiscEvidence<'_>,
) -> DiscFolderTitles {
    use crate::media::disc_selection;
    let (automatic_title_id, hold_reason) = match disc_selection::decide(disc, evidence) {
        Ok(choice) => (Some(choice.title_id), None),
        Err(hold) => (None, Some(hold.reason)),
    };
    let mut candidates = disc_selection::candidates(disc);
    candidates.truncate(LISTED_TITLE_LIMIT);
    let titles = folder_titles(
        disc,
        &candidates,
        &crate::media::disc_selection::SeriesPlayAlls::default(),
    );
    DiscFolderTitles {
        hold_reason,
        automatic_title_id,
        title_count: disc.titles.len(),
        titles,
    }
}

/// What the series mapping lists for `disc`: every title at least
/// `floor_seconds` long that could hold an episode and every run of a
/// title's chapters `disc` was given, or, when `ids` names
/// titles, those of them that could be offered at all, whatever their
/// length. A series disc has no automatic choice. Its play-alls among the
/// titles at least `floor_seconds` long are marked and not offered; `menu`
/// makes one of two titles sure.
#[cfg(any(feature = "runtime-media-analysis", test))]
pub(crate) fn list_series_titles(
    disc: &DiscMetadata,
    floor_seconds: f64,
    ids: Option<&[String]>,
    menu: &crate::media::disc_selection::MenuPlayAlls,
) -> DiscFolderTitles {
    use crate::media::disc_selection;
    let candidates = match ids {
        Some(ids) => disc_selection::named_candidates(disc, ids),
        None => disc_selection::episode_candidates(disc, floor_seconds),
    };
    let offered: Vec<&DiscTitle> = disc_selection::episode_titles(disc, floor_seconds).collect();
    let play_alls = disc_selection::series_play_alls(&offered, menu);
    DiscFolderTitles {
        hold_reason: None,
        automatic_title_id: None,
        title_count: disc
            .titles
            .iter()
            .filter(|title| !is_chapter_piece(title))
            .count(),
        titles: folder_titles(disc, &candidates, &play_alls),
    }
}

/// Each of `candidates` as the dialogs list it; titles a candidate shares
/// its clips with are named only when they are listed too. `play_alls` are
/// the series disc's play-alls.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn folder_titles(
    disc: &DiscMetadata,
    candidates: &[crate::media::disc_selection::FilmCandidate<'_>],
    play_alls: &crate::media::disc_selection::SeriesPlayAlls<'_>,
) -> Vec<DiscFolderTitle> {
    use crate::media::disc_selection;
    let listed: HashSet<&str> = candidates
        .iter()
        .map(|candidate| candidate.title.id.as_str())
        .collect();
    let clips: HashMap<&str, &DiscClip> = disc
        .clips
        .iter()
        .map(|clip| (clip.path.as_str(), clip))
        .collect();
    let mut part_counts: HashMap<&str, usize> = HashMap::new();
    for title in &disc.titles {
        if let Some(of) = title.part_of.as_ref().filter(|_| !is_chapter_piece(title)) {
            *part_counts.entry(of.title_id.as_str()).or_default() += 1;
        }
    }
    candidates
        .iter()
        .map(|candidate| {
            let title = candidate.title;
            let own;
            let table = if disc_selection::is_dvd(disc) {
                own = disc_selection::dvd_streams(title).ok();
                own.as_ref()
            } else {
                first_stream_table(title)
            };
            DiscFolderTitle {
                id: title.id.clone(),
                duration_seconds: title.duration_seconds.filter(|seconds| seconds.is_finite()),
                chapter_count: title.chapters.len(),
                clip_count: title.segments.len(),
                angle_count: title.angle_count,
                audio: table
                    .map(|table| audio_tracks(title, table, &clips))
                    .unwrap_or_default(),
                subtitles: table
                    .into_iter()
                    .flat_map(|table| &table.subtitles)
                    .map(|stream| DiscFolderSubtitleTrack {
                        language: stream.language.clone(),
                    })
                    .collect(),
                dolby_vision: disc_selection::plays_dolby_vision_layer(title),
                same_clips_as: candidate
                    .same_clips_as
                    .iter()
                    .filter(|id| listed.contains(**id))
                    .map(|id| (*id).to_owned())
                    .collect(),
                same_clips_copied_title_id: candidate
                    .fullest_of_same_clips
                    .filter(|id| listed.contains(id))
                    .map(str::to_owned),
                part_of: DiscFolderTitlePart::of(title),
                split: OpticalTitleSplit::default(),
                part_count: part_counts.get(title.id.as_str()).copied().unwrap_or(0),
                play_all: play_alls.sure.contains(title.id.as_str()),
                possible_play_all: play_alls.possible.contains(title.id.as_str()),
            }
        })
        .collect()
}

/// The audio streams of `table`, each with the layout its clip declares. The
/// declaration is the one in the program the title's first play item plays.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn audio_tracks(
    title: &DiscTitle,
    table: &DiscStreamTable,
    clips: &HashMap<&str, &DiscClip>,
) -> Vec<DiscFolderAudioTrack> {
    let first_item = title.play_items.first();
    let program = title
        .segments
        .first()
        .and_then(|segment| clips.get(segment.path.as_str()))
        .and_then(|clip| clip.programs.get(first_item?.program? as usize));
    // A DVD title states its streams itself, in the table's order; a
    // Blu-ray title states none.
    let mut stated = title
        .streams
        .iter()
        .filter(|stream| stream.kind == StreamKind::Audio);
    table
        .audio
        .iter()
        .map(|stream| {
            let dvd_stream = stated.next();
            let declared = program.and_then(|program| {
                program
                    .streams
                    .iter()
                    .find(|declared| Some(declared.pid) == stream.pid)
            });
            DiscFolderAudioTrack {
                language: stream.language.clone(),
                codec: match dvd_stream {
                    Some(stream) => DiscAudioCodec::of_dvd(stream),
                    None => DiscAudioCodec::from_coding_type(stream.coding_type),
                },
                channels: match dvd_stream {
                    Some(stream) => stream.channels.and_then(|count| u8::try_from(count).ok()),
                    None => declared.and_then(|declared| declared.channels),
                },
                layout: match dvd_stream {
                    Some(stream) => stream.channels.and_then(DiscAudioLayout::of_channels),
                    None => declared
                        .and_then(|declared| declared.format_code)
                        .and_then(DiscAudioLayout::from_format_code),
                },
            }
        })
        .collect()
}

#[cfg(any(feature = "runtime-media-analysis", test))]
/// The stream table of the title's first play item, or its first table when
/// the first item names none.
fn first_stream_table(title: &DiscTitle) -> Option<&DiscStreamTable> {
    title
        .play_items
        .first()
        .and_then(|item| item.stream_table)
        .and_then(|at| title.stream_tables.get(at as usize))
        .or_else(|| title.stream_tables.first())
}

/// The disc folders among `clips`, each with the index of its largest
/// clip, which stands for the disc; at most [`MAX_DISC_FOLDERS_READ`], in the
/// order their first clip comes, and whether there are more. Ties on size go
/// to the earliest clip.
#[cfg(any(feature = "runtime-media-analysis", test))]
pub(crate) fn folders_for_clips<'a>(
    clips: impl IntoIterator<Item = (&'a Path, i64)>,
) -> DiscFolders {
    let mut folders: Vec<(PathBuf, usize, i64)> = Vec::new();
    let mut by_root: HashMap<PathBuf, usize> = HashMap::new();
    for (index, (clip, size)) in clips.into_iter().enumerate() {
        let Some(root) = disc_folder_root(clip) else {
            continue;
        };
        match by_root.get(root) {
            Some(&at) => {
                let folder = &mut folders[at];
                if size > folder.2 {
                    folder.1 = index;
                    folder.2 = size;
                }
            }
            None => {
                by_root.insert(root.to_path_buf(), folders.len());
                folders.push((root.to_path_buf(), index, size));
            }
        }
    }
    let more = folders.len() > MAX_DISC_FOLDERS_READ;
    DiscFolders {
        read: folders
            .into_iter()
            .take(MAX_DISC_FOLDERS_READ)
            .map(|(root, index, _)| (index, root))
            .collect(),
        more,
    }
}

/// What a folder whose disc could not be read lists.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) fn unreadable() -> DiscFolderTitles {
    DiscFolderTitles {
        hold_reason: Some(
            crate::error_reasons::disc::DiscImportReason::NavigationIncomplete.into(),
        ),
        automatic_title_id: None,
        title_count: 0,
        titles: Vec::new(),
    }
}

/// Reads the disc in the folder `root` once, off the async runtime. `None`
/// when the folder holds no disc the reader understands, or the read could
/// not run.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) async fn read_disc(root: &Path) -> Option<DiscMetadata> {
    crate::import_workflow::disc_import::read_disc_folders(&[root.to_path_buf()])
        .await
        .into_iter()
        .next()
        .flatten()
}

#[cfg(all(test, unit_test_group = "2"))]
#[path = "disc_folder_pick_tests.rs"]
mod tests;
