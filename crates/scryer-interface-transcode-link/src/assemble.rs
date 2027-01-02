//! Joins a finished run's pieces into one Matroska file with
//! `scryer-matroska-join`.
//!
//! The join reads the pieces and writes the output in Scryer's transcode
//! scratch. It creates only the output the queue named and deletes nothing:
//! when it fails, the queue discards the output by the exact path it
//! recorded before the join started.

use std::io::{self, BufReader, BufWriter, Read, Seek, Write};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;
use scryer_application::disk::{Disk, DiskFile, Open};
use scryer_application::reason_codes::StoredReason;
use scryer_application::transcoding::jobs::disc::{
    DiscChapter, DiscItem, DiscRemux, DiscTrackKind,
};
use scryer_application::transcoding::jobs::output_check::{
    EdgeFormat, OutputTrackTiming, SourceEdges, TrackCheck, TrackMismatch, Verdict,
};
use scryer_application::transcoding::jobs::pass_spec::{item_copy_spec, remux_track_outputs};
use scryer_application::transcoding::jobs::plan::PlannedTurn;
use scryer_application::transcoding::jobs::refusal::{
    self, JoinReason, PieceReason, StoredJoinReason,
};
use scryer_application::transcoding::jobs::resume::{
    CutSideEnds, OpusGrid, PhaseAsk, PhaseMiss, PieceReadFailure, SegmentTimes, TrackMark,
};
use scryer_application::transcoding::jobs::{
    AssembledFile, AssemblyCheck, AssemblyFailure, AssemblyMetadata, AssemblyRequest,
    AssemblySideEnd, DiscAppendFailure, DiscAppendFault, DiscAppendRequest, DiscAppended,
    JoinProgress, TranscodeAssembler,
};
use scryer_transcode_link::join::{
    AppendPlan, Appender, Boundary, ChapterMark, Connection, CopyCheck, DolbyVisionLayers,
    EdgeLimits, InputSource, JoinError, JoinJob, JoinLimits, JoinReport, MetadataInput,
    OutputTrack, PlayItem, RangeSource, SeamTolerance, ServedCopy, ServedOutcome, SidePiece,
    Ticks45k, TrackContinuation, append_all_layered, join_checking_copies, join_without_digests,
    piece_tracks, segment_span, side_piece_ends,
};
use scryer_transcode_link::kept_title as link_title;

/// The codec of the AC-3 core a TrueHD track's copy writes after it.
const TRUEHD_CORE_CODEC_ID: &str = "A_AC3";
/// The codec of a Dolby Vision enhancement layer's copy.
const DOLBY_VISION_LAYER_CODEC_ID: &str = "V_MPEGH/ISO/HEVC";

/// The timestamp scale the pieces are read in: ffmpeg's Matroska muxer
/// writes ticks of 1 ms.
const PIECE_TIMESTAMP_SCALE: u64 = 1_000_000;

/// How long a side track may go without a packet before the end of a cut
/// side stream and still count as idle there: three times as long as the
/// side stream's muxer is told to hold a stream's packets back to
/// interleave them.
const SIDE_IDLE_NS: u64 = scryer_transcode_command::translate::SIDE_INTERLEAVE_DELTA_US * 1_000 * 3;

/// Bytes read or written at a time: by the join from an input, and into the
/// output.
const IO_BUFFER: usize = 128 * 1024;

/// A piece or source the join reads, opened through the disk service.
struct DiskInput {
    path: PathBuf,
    /// Counts what is read of a piece; `None` for a source read only for its
    /// chapters and attachments.
    count: Option<PieceCount>,
}

impl DiskInput {
    fn piece(path: PathBuf, progress: &JoinProgress) -> Self {
        Self {
            path,
            count: Some(PieceCount {
                progress: progress.clone(),
                reached: AtomicU64::new(0),
            }),
        }
    }

    fn source(path: PathBuf) -> Self {
        Self { path, count: None }
    }
}

impl InputSource for DiskInput {
    fn open(&self) -> io::Result<Box<dyn Read + '_>> {
        let file = Disk::process().open_blocking(&self.path, Open::read().sequentially())?;
        Ok(match &self.count {
            Some(count) => Box::new(BufReader::with_capacity(IO_BUFFER, count.reading(file))),
            None => Box::new(BufReader::with_capacity(IO_BUFFER, file)),
        })
    }
}

/// How far a piece has been read, by any of the times it was opened.
struct PieceCount {
    progress: JoinProgress,
    reached: AtomicU64,
}

impl PieceCount {
    /// `file`, the piece from its start, counted as it is read.
    fn reading<R>(&self, file: R) -> CountedPiece<'_, R> {
        CountedPiece {
            inner: file,
            at: 0,
            count: self,
        }
    }
}

struct CountedPiece<'a, R> {
    inner: R,
    at: u64,
    count: &'a PieceCount,
}

impl<R: Read> Read for CountedPiece<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = self.inner.read(buf)?;
        self.at += read as u64;
        // Only bytes no earlier read of the piece reached are new.
        let before = self.count.reached.fetch_max(self.at, Ordering::Relaxed);
        self.count.progress.joined(self.at.saturating_sub(before));
        Ok(read)
    }
}

/// The join this build ships.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatroskaJoinAssembler;

#[async_trait]
impl TranscodeAssembler for MatroskaJoinAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        request: AssemblyRequest,
        progress: JoinProgress,
    ) -> Result<AssembledFile, AssemblyFailure> {
        tokio::task::spawn_blocking(move || {
            let joined = assemble_blocking(&request, &progress)?;
            progress.finish();
            Ok(joined)
        })
        .await
        .unwrap_or_else(|error| {
            Err(AssemblyFailure {
                code: None,
                detail: format!("the join task ended early: {error}"),
            })
        })
    }

    async fn cut_side_ends(
        &self,
        path: PathBuf,
        starts: Vec<Option<TrackMark>>,
    ) -> Result<CutSideEnds, PieceReadFailure> {
        tokio::task::spawn_blocking(move || cut_side_ends_blocking(&path, &starts))
            .await
            .unwrap_or_else(|error| {
                Err(read_failure(None, format!("the read ended early: {error}")))
            })
    }

    async fn segment_times(&self, path: PathBuf) -> Result<SegmentTimes, PieceReadFailure> {
        tokio::task::spawn_blocking(move || segment_times_blocking(&path))
            .await
            .unwrap_or_else(|error| {
                Err(read_failure(None, format!("the read ended early: {error}")))
            })
    }

    async fn audio_grid(&self, source: PathBuf, stream: u32) -> Result<OpusGrid, PieceReadFailure> {
        tokio::task::spawn_blocking(move || audio_grid_blocking(&source, stream))
            .await
            .unwrap_or_else(|error| {
                Err(read_failure(None, format!("the read ended early: {error}")))
            })
    }

    async fn audio_phase(
        &self,
        source: PathBuf,
        stream: u32,
        ask: PhaseAsk,
    ) -> Result<i64, PhaseMiss> {
        tokio::task::spawn_blocking(move || audio_phase_blocking(&source, stream, ask))
            .await
            .unwrap_or_else(|error| {
                Err(PhaseMiss::StartOver(read_failure(
                    None,
                    format!("the read ended early: {error}"),
                )))
            })
    }

    async fn append_disc(
        &self,
        request: DiscAppendRequest,
        progress: JoinProgress,
    ) -> Result<DiscAppended, DiscAppendFailure> {
        tokio::task::spawn_blocking(move || {
            let appended = append_disc_blocking(&request, &progress)?;
            progress.finish();
            Ok(appended)
        })
        .await
        .unwrap_or_else(|error| {
            Err(DiscAppendFailure {
                fault: DiscAppendFault::Other,
                code: None,
                track: None,
                detail: format!("the append task ended early: {error}"),
            })
        })
    }
}

/// The join library's reason for `error`.
fn join_reason(error: &JoinError) -> StoredJoinReason {
    StoredReason::parse(error.reason())
}

/// What kind of fault a join's `reason` is, for a title's file. One this
/// build does not know is of no kind.
pub(crate) fn append_fault(reason: &StoredJoinReason) -> DiscAppendFault {
    let Some(reason) = reason.known() else {
        return DiscAppendFault::Other;
    };
    match reason {
        JoinReason::AppendSeamCheckFailed
        | JoinReason::AppendDurationMismatch
        | JoinReason::AppendFramesMissing => DiscAppendFault::SeamCheck,
        JoinReason::AppendTrackMismatch => DiscAppendFault::Tracks,
        JoinReason::AppendDvLayerMismatch | JoinReason::AppendDvLayerMalformed => {
            DiscAppendFault::DolbyVision
        }
        JoinReason::InputUnreadable
        | JoinReason::OutputUnwritable
        | JoinReason::NotMatroska
        | JoinReason::Malformed
        | JoinReason::Truncated
        | JoinReason::ElementTooLarge
        | JoinReason::JobOutOfBounds
        | JoinReason::TimestampScaleMismatch
        | JoinReason::TimestampOutOfRange
        | JoinReason::UnknownTrack
        | JoinReason::SegmentNotVideoOnly
        | JoinReason::SegmentTrackMismatch
        | JoinReason::SegmentTurnMismatch
        | JoinReason::SegmentEmpty
        | JoinReason::SegmentNotKeyStart
        | JoinReason::SegmentOverlap
        | JoinReason::SegmentGap
        | JoinReason::SegmentTooLong
        | JoinReason::SideLayoutMismatch
        | JoinReason::LedgerMismatch
        | JoinReason::SideResumeMismatch
        | JoinReason::SideResumeNotKey
        | JoinReason::SideOverlap
        | JoinReason::SidePieceShort
        | JoinReason::MetadataAttachmentsMissing
        | JoinReason::AppendPlanInvalid
        | JoinReason::AppendNotMonotonic
        | JoinReason::AppendRecordMismatch
        | JoinReason::AppendRecordIo
        | JoinReason::AppendOutputShort
        | JoinReason::AppendIncomplete => DiscAppendFault::Other,
    }
}

fn append_failure(
    reason: impl Into<StoredJoinReason>,
    track: Option<u32>,
    detail: String,
) -> DiscAppendFailure {
    let reason = reason.into();
    DiscAppendFailure {
        fault: append_fault(&reason),
        code: Some(reason),
        track,
        detail,
    }
}

fn join_failure(error: &JoinError) -> DiscAppendFailure {
    let track = match error {
        JoinError::AppendTrackMismatch { track, .. }
        | JoinError::AppendSeamCheckFailed { track, .. }
        | JoinError::AppendDurationMismatch { track, .. }
        | JoinError::AppendFramesMissing { track, .. } => u32::try_from(*track).ok(),
        _ => None,
    };
    append_failure(join_reason(error), track, error.to_string())
}

/// Where each stream play item `index`'s copy reads lands in its piece: the
/// copy pass's output stream indexes per copied stream, one per stream
/// except a TrueHD track's two (the TrueHD, then its AC-3 core). The
/// title's tracks come first, in order; a Dolby Vision title's enhancement
/// layer is the last entry.
fn item_layout(disc: &DiscRemux, index: usize) -> Result<Vec<Range<u32>>, DiscAppendFailure> {
    let item = disc.items.get(index).ok_or_else(|| {
        append_failure(
            JoinReason::AppendPlanInvalid,
            None,
            format!("the title has no play item {index}"),
        )
    })?;
    let copied = disc.tracks.len() + usize::from(disc.has_dolby_vision());
    if item.tracks.len() != copied {
        return Err(append_failure(
            JoinReason::AppendPlanInvalid,
            None,
            format!(
                "play item {index} copies {} streams; the title copies {copied}",
                item.tracks.len(),
            ),
        ));
    }
    Ok(remux_track_outputs(&item.tracks))
}

/// A Dolby Vision title's layers for the appender: its video track, and per
/// play item the piece's TrackNumber of the enhancement layer's copy.
/// `None` for a title without the layer.
fn dolby_vision_layers(disc: &DiscRemux) -> Result<Option<DolbyVisionLayers>, DiscAppendFailure> {
    if !disc.has_dolby_vision() {
        return Ok(None);
    }
    let track = disc
        .tracks
        .iter()
        .position(|track| track.kind == DiscTrackKind::Video)
        .ok_or_else(|| {
            append_failure(
                JoinReason::AppendPlanInvalid,
                None,
                "the Dolby Vision title has no video track".to_string(),
            )
        })?;
    let enhancement_layer = (0..disc.items.len())
        .map(|index| {
            let layout = item_layout(disc, index)?;
            Ok(u64::from(layout[disc.tracks.len()].start) + 1)
        })
        .collect::<Result<Vec<_>, DiscAppendFailure>>()?;
    Ok(Some(DolbyVisionLayers {
        track,
        enhancement_layer,
    }))
}

/// The Matroska codec id of DVD subpictures.
const VOBSUB_CODEC_ID: &str = "S_VOBSUB";

/// The title's tracks the file is written with: for a DVD title whose items
/// are copied, each track some item's piece carries, by its stream id; a
/// track no item carries is left out of the file. Every track otherwise.
fn written_tracks(disc: &DiscRemux) -> Vec<usize> {
    (0..disc.tracks.len())
        .filter(|&track| {
            disc.items.iter().all(|item| item.carried.is_none())
                || disc
                    .items
                    .iter()
                    .any(|item| piece_number(item, track).is_some())
        })
        .collect()
}

/// The TrackNumber in a DVD item's piece of title track `track`: the
/// streams the item carries are written in output order, from 1. `None`
/// when the item does not carry it.
fn piece_number(item: &DiscItem, track: usize) -> Option<u64> {
    let carried = item.carried.as_deref()?;
    let id = item.tracks.get(track)?.stream_id();
    if !carried.contains(&id) {
        return None;
    }
    let before = item.tracks[..track]
        .iter()
        .filter(|earlier| carried.contains(&earlier.stream_id()))
        .count();
    Some(before as u64 + 1)
}

/// The appender's plan for a disc title. Each piece numbers its tracks from
/// 1 in output order, as the copy pass writes them; a title track is the
/// first stream its copy gives, so a TrueHD track's AC-3 core is left out.
/// A DVD item's piece holds only the tracks it carries, so each output
/// track is found in it by stream id, and is absent from it when the item
/// does not carry it.
fn append_plan(disc: &DiscRemux) -> Result<AppendPlan, DiscAppendFailure> {
    let written = written_tracks(disc);
    let items = disc
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let tracks = match item.carried {
                Some(_) => written
                    .iter()
                    .map(|&track| piece_number(item, track))
                    .collect(),
                None => item_layout(disc, index)?
                    .iter()
                    .take(disc.tracks.len())
                    .map(|outputs| Some(u64::from(outputs.start) + 1))
                    .collect(),
            };
            let connection = match index {
                0 => Some(Connection::Cut),
                _ => Connection::from_condition(item.connection),
            };
            let connection = connection.ok_or_else(|| {
                append_failure(
                    JoinReason::AppendPlanInvalid,
                    None,
                    format!(
                        "play item {index} has connection condition {}",
                        item.connection
                    ),
                )
            })?;
            Ok(PlayItem {
                in_time: Ticks45k(u64::from(item.in_45k)),
                out_time: Ticks45k(u64::from(item.out_45k)),
                connection,
                tracks,
            })
        })
        .collect::<Result<Vec<_>, DiscAppendFailure>>()?;
    Ok(AppendPlan {
        items,
        tracks: written
            .iter()
            .map(|&track| &disc.tracks[track])
            .map(|track| OutputTrack {
                language: track.language.clone().unwrap_or_else(|| "und".to_string()),
                // A DVD's subpictures take their colours from the title's
                // palette, which the copy of each item cannot write.
                codec_private: disc
                    .dvd
                    .as_ref()
                    .filter(|_| track.codec_id == VOBSUB_CODEC_ID)
                    .map(|dvd| dvd.vobsub_private().into_bytes()),
            })
            .collect(),
        chapters: chapter_marks(&disc.chapters),
        forced_subtitle: disc
            .forced_subtitle
            .and_then(|index| written.iter().position(|&track| track == index as usize)),
        title: None,
        tolerance: SeamTolerance::default(),
        limits: JoinLimits::default(),
    })
}

fn chapter_marks(chapters: &[DiscChapter]) -> Vec<ChapterMark> {
    chapters
        .iter()
        .map(|chapter| ChapterMark {
            at: Ticks45k(chapter.at_45k),
            name: chapter.name.clone(),
        })
        .collect()
}

/// The codec of each track the copy of a play item writes, in order, by the
/// item's `layout`: each title track with the codec the title writes in its
/// place, a TrueHD track's AC-3 core right after it, and a Dolby Vision
/// title's enhancement layer, HEVC, last.
fn item_codecs<'a>(disc: &'a DiscRemux, layout: &[Range<u32>]) -> Vec<&'a str> {
    disc.tracks
        .iter()
        .map(|track| track.codec_id.as_str())
        .chain(
            disc.has_dolby_vision()
                .then_some(DOLBY_VISION_LAYER_CODEC_ID),
        )
        .zip(layout)
        .flat_map(|(codec, outputs)| {
            std::iter::once(codec).chain((outputs.len() > 1).then_some(TRUEHD_CORE_CODEC_ID))
        })
        .collect()
}

/// `text` when the link carries it as part of a title.
fn title_text(text: &str) -> Option<String> {
    (!text.is_empty()
        && text.len() <= link_title::MAX_TITLE_TEXT
        && scryer_transcode_link::text::is_clean(text))
    .then(|| text.to_string())
}

/// How the worker that holds a disc makes the title of `kept`'s ranges: the
/// copies and the join Scryer makes of a title in its own scratch
/// ([`append_plan`]), for the worker to run itself. `None` for a title the
/// link does not carry.
pub(crate) fn kept_title(
    kept: &scryer_application::transcoding::jobs::KeptDiscSource,
) -> Option<link_title::KeptTitle> {
    let disc = kept.title.as_deref()?;
    let items = disc
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let layout = item_layout(disc, index).ok()?;
            let bytes = disc
                .kept_extents(item)?
                .extents
                .iter()
                .try_fold(0u64, |sum, extent| sum.checked_add(extent.length))?;
            Some(link_title::TitleItem {
                bytes,
                copy: item_copy_spec(item),
                codecs: item_codecs(disc, &layout)
                    .into_iter()
                    .map(str::to_string)
                    .collect(),
                tracks: layout
                    .iter()
                    .take(disc.tracks.len())
                    .map(|outputs| outputs.start + 1)
                    .collect(),
                in_45k: item.in_45k,
                out_45k: item.out_45k,
                // The first item's joins nothing.
                connection: if index == 0 { 1 } else { item.connection },
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let dolby_vision = match dolby_vision_layers(disc).ok()? {
        Some(layers) => Some(link_title::TitleLayers {
            track: u32::try_from(layers.track).ok()?,
            enhancement: layers
                .enhancement_layer
                .iter()
                .map(|&number| u32::try_from(number).ok())
                .collect::<Option<_>>()?,
        }),
        None => None,
    };
    let title = link_title::KeptTitle {
        items,
        tracks: disc
            .tracks
            .iter()
            .map(|track| link_title::TitleTrack {
                language: track
                    .language
                    .as_deref()
                    .and_then(title_text)
                    .unwrap_or_else(|| "und".to_string()),
            })
            .collect(),
        chapters: disc
            .chapters
            .iter()
            .map(|chapter| link_title::TitleChapter {
                at_45k: chapter.at_45k,
                name: chapter.name.as_deref().and_then(title_text),
            })
            .collect(),
        forced_subtitle: disc.forced_subtitle,
        dolby_vision,
    };
    let size = kept
        .extents
        .iter()
        .try_fold(0u64, |sum, extent| sum.checked_add(extent.length))?;
    title.valid_for(size).then_some(title)
}

/// The piece carries the streams the copy of play item `item` writes: as
/// many as its layout gives, each title track with the codec the title
/// writes in its place, a TrueHD track's AC-3 core right after it, and a
/// Dolby Vision title's enhancement layer, HEVC, last.
fn check_piece_tracks(
    disc: &DiscRemux,
    item: usize,
    piece: &DiskInput,
) -> Result<(), DiscAppendFailure> {
    let mut found =
        piece_tracks(piece, &JoinLimits::default()).map_err(|error| join_failure(&error))?;
    found.sort_by_key(|track| track.number);
    if let Some(copied) = disc
        .items
        .get(item)
        .filter(|copied| copied.carried.is_some())
    {
        return check_dvd_piece_tracks(disc, copied, &found);
    }
    let layout = item_layout(disc, item)?;
    let streams = layout.last().map_or(0, |outputs| outputs.end as usize);
    if found.len() != streams {
        return Err(append_failure(
            JoinReason::AppendTrackMismatch,
            None,
            format!(
                "the piece has {} tracks; the copy writes {streams}",
                found.len()
            ),
        ));
    }
    for ((number, codec), piece_track) in (1u32..).zip(item_codecs(disc, &layout)).zip(&found) {
        if piece_track.codec_id != codec {
            return Err(append_failure(
                JoinReason::AppendTrackMismatch,
                Some(number),
                format!(
                    "track {number} is {}; the copy writes {codec}",
                    piece_track.codec_id
                ),
            ));
        }
    }
    Ok(())
}

/// [`check_piece_tracks`] for a DVD item's piece: it holds the title tracks
/// the item carries, in output order, each with the codec the title writes
/// in its place, and nothing else.
fn check_dvd_piece_tracks(
    disc: &DiscRemux,
    item: &DiscItem,
    found: &[scryer_transcode_link::join::PieceTrack],
) -> Result<(), DiscAppendFailure> {
    let wanted: Vec<&str> = (0..disc.tracks.len())
        .filter(|&track| piece_number(item, track).is_some())
        .map(|track| disc.tracks[track].codec_id.as_str())
        .collect();
    if found.len() != wanted.len() {
        return Err(append_failure(
            JoinReason::AppendTrackMismatch,
            None,
            format!(
                "the piece has {} tracks; the item carries {}",
                found.len(),
                wanted.len()
            ),
        ));
    }
    for (index, (piece_track, codec)) in found.iter().zip(wanted).enumerate() {
        if piece_track.codec_id != codec {
            let number = index as u32 + 1;
            return Err(append_failure(
                JoinReason::AppendTrackMismatch,
                Some(number),
                format!(
                    "track {number} is {}; the copy writes {codec}",
                    piece_track.codec_id
                ),
            ));
        }
    }
    Ok(())
}

/// A file of the disk service, as the join's appender writes one.
struct JoinFile(DiskFile);

impl Read for JoinFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

impl Write for JoinFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

impl Seek for JoinFile {
    fn seek(&mut self, to: io::SeekFrom) -> io::Result<u64> {
        self.0.seek(to)
    }
}

impl scryer_transcode_link::join::WorkingFile for JoinFile {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        self.0.set_len(len)
    }
    fn sync(&mut self) -> io::Result<()> {
        self.0.sync_all()
    }
}

/// Open a working file of the title for reading and writing, creating it
/// when it is missing and keeping what it holds.
fn working_file(path: &std::path::Path, what: &str) -> Result<JoinFile, DiscAppendFailure> {
    Disk::process()
        .open_blocking(path, Open::create_or_keep())
        .map(JoinFile)
        .map_err(|error| {
            append_failure(
                JoinReason::OutputUnwritable,
                None,
                format!("opening {what}: {error}"),
            )
        })
}

fn append_disc_blocking(
    request: &DiscAppendRequest,
    progress: &JoinProgress,
) -> Result<DiscAppended, DiscAppendFailure> {
    let plan = append_plan(&request.disc)?;
    let layers = dolby_vision_layers(&request.disc)?;
    let last = plan.items.len();
    let output = working_file(&request.output, "the title's file")?;
    let record = working_file(&request.record, "the title's progress record")?;
    if !request.title_pieces.is_empty() {
        // A DVD title: every item's piece is in, and they are appended
        // together from where the record says the file goes on.
        if request.title_pieces.len() != last {
            return Err(append_failure(
                JoinReason::AppendPlanInvalid,
                None,
                format!(
                    "the title has {last} play items and {} pieces",
                    request.title_pieces.len()
                ),
            ));
        }
        let pieces: Vec<DiskInput> = request
            .title_pieces
            .iter()
            .cloned()
            .map(|piece| DiskInput::piece(piece, progress))
            .collect();
        for (item, piece) in pieces.iter().enumerate() {
            check_piece_tracks(&request.disc, item, piece)?;
        }
        append_all_layered(plan, layers, &pieces, output, record)
            .map_err(|error| join_failure(&error))?;
        return title_digest(request, progress);
    }
    let mut appender = Appender::open_layered(plan, layers, output, record)
        .map_err(|error| join_failure(&error))?;
    let next = appender.next_item().unwrap_or(last);
    if next == request.item {
        let Some(piece) = &request.piece else {
            return Err(append_failure(
                JoinReason::AppendRecordMismatch,
                None,
                format!("play item {} has no piece to add", request.item),
            ));
        };
        let piece = DiskInput::piece(piece.clone(), progress);
        check_piece_tracks(&request.disc, request.item, &piece)?;
        appender
            .append(&piece)
            .map_err(|error| join_failure(&error))?;
    } else if next != request.item + 1 {
        // The record holds neither the items before this one nor this one
        // as well: it is not this job's.
        return Err(append_failure(
            JoinReason::AppendRecordMismatch,
            None,
            format!(
                "the title's file goes on at play item {next}, not {}",
                request.item
            ),
        ));
    }
    if let Some(next) = appender.next_item() {
        return Ok(DiscAppended::Appended { next });
    }
    appender.finish().map_err(|error| join_failure(&error))?;
    title_digest(request, progress)
}

/// The finished title's file, digested.
fn title_digest(
    request: &DiscAppendRequest,
    progress: &JoinProgress,
) -> Result<DiscAppended, DiscAppendFailure> {
    let file = Disk::process()
        .open_blocking(&request.output, Open::read().sequentially())
        .map_err(|error| {
            append_failure(
                JoinReason::OutputUnwritable,
                None,
                format!("reading the title's file: {error}"),
            )
        })?;
    digest(file, progress)
        .map(DiscAppended::Finished)
        .map_err(|error| {
            append_failure(
                JoinReason::OutputUnwritable,
                None,
                format!("reading the title's file: {error}"),
            )
        })
}

fn read_failure(code: Option<StoredReason<PieceReason>>, detail: String) -> PieceReadFailure {
    PieceReadFailure { code, detail }
}

fn boundary(mark: TrackMark) -> Boundary {
    match mark {
        TrackMark::KeyAt { ts } => Boundary::KeyAt(ts),
        TrackMark::From { ts } => Boundary::From(ts),
    }
}

fn mark(boundary: Boundary) -> TrackMark {
    match boundary {
        Boundary::KeyAt(ts) => TrackMark::KeyAt { ts },
        Boundary::From(ts) => TrackMark::From { ts },
    }
}

fn open_piece(path: &std::path::Path) -> Result<DiskFile, PieceReadFailure> {
    Disk::process()
        .open_blocking(path, Open::read())
        .map_err(|error| {
            read_failure(
                Some(JoinReason::InputUnreadable.into()),
                format!("opening a held piece: {error}"),
            )
        })
}

fn scale_failure(scale: u64) -> PieceReadFailure {
    read_failure(
        None,
        format!("a held piece counts time in ticks of {scale} ns, not 1 ms"),
    )
}

/// Where each track of a stopped run's side stream ends; its tracks are
/// numbered from 1 in the plan's order.
fn cut_side_ends_blocking(
    path: &std::path::Path,
    starts: &[Option<TrackMark>],
) -> Result<CutSideEnds, PieceReadFailure> {
    let file = open_piece(path)?;
    let starts: Vec<(u64, Option<Boundary>)> = (1u64..)
        .zip(starts)
        .map(|(track, start)| (track, start.map(boundary)))
        .collect();
    let ends =
        side_piece_ends(file, &starts, SIDE_IDLE_NS, &JoinLimits::default()).map_err(|error| {
            read_failure(Some(StoredReason::parse(error.reason())), error.to_string())
        })?;
    if ends.timestamp_scale != PIECE_TIMESTAMP_SCALE {
        return Err(scale_failure(ends.timestamp_scale));
    }
    let by_track: std::collections::HashMap<u64, Option<Boundary>> = ends
        .tracks
        .iter()
        .map(|track| (track.track, track.end))
        .collect();
    Ok(CutSideEnds {
        ends: starts
            .iter()
            .map(|(track, _)| by_track.get(track).copied().flatten().map(mark))
            .collect(),
        first_ts: ends.first_ts,
    })
}

fn segment_times_blocking(path: &std::path::Path) -> Result<SegmentTimes, PieceReadFailure> {
    let file = open_piece(path)?;
    let span = segment_span(file, &JoinLimits::default()).map_err(|error| {
        read_failure(Some(StoredReason::parse(error.reason())), error.to_string())
    })?;
    if span.timestamp_scale != PIECE_TIMESTAMP_SCALE {
        return Err(scale_failure(span.timestamp_scale));
    }
    Ok(SegmentTimes {
        first_ts: span.first_ts,
        last_ts: span.last_ts,
    })
}

/// The grid of a Matroska source's audio stream, read from its first
/// packets through a bounded buffer.
fn audio_grid_blocking(
    source: &std::path::Path,
    stream: u32,
) -> Result<OpusGrid, PieceReadFailure> {
    let file = Disk::process()
        .open_blocking(source, Open::read())
        .map_err(|error| {
            read_failure(
                Some(JoinReason::InputUnreadable.into()),
                format!("opening the source: {error}"),
            )
        })?;
    let grid = scryer_transcode_link::join::audio_grid(
        BufReader::with_capacity(1 << 20, file),
        stream as usize,
        &JoinLimits::default(),
        &scryer_transcode_link::join::GridLimits::default(),
    )
    .map_err(|failure| match failure {
        scryer_transcode_link::join::GridFailure::Unreadable(error) => {
            read_failure(Some(StoredReason::parse(error.reason())), error.to_string())
        }
        other => read_failure(
            Some(refusal::JobReason::ResumeOpusNoGrid.into()),
            format!("{other:?}"),
        ),
    })?;
    Ok(OpusGrid {
        sample_rate: grid.sample_rate,
        spacing: grid.spacing,
        key_offset: grid.key_offset,
        frame: grid.frame,
        first_sample: grid.first_sample,
    })
}

/// The key phase a resumed run's decoder of a Matroska source's audio
/// stream starts on, read from the Cues and the packets near the seek
/// through a bounded buffer.
fn audio_phase_blocking(
    source: &std::path::Path,
    stream: u32,
    ask: PhaseAsk,
) -> Result<i64, PhaseMiss> {
    let file = Disk::process()
        .open_blocking(source, Open::read())
        .map_err(|error| {
            PhaseMiss::StartOver(read_failure(
                Some(JoinReason::InputUnreadable.into()),
                format!("opening the source: {error}"),
            ))
        })?;
    let grid = scryer_transcode_link::join::AudioGrid {
        sample_rate: ask.grid.sample_rate,
        spacing: ask.grid.spacing,
        key_offset: ask.grid.key_offset,
        frame: ask.grid.frame,
        first_sample: ask.grid.first_sample,
    };
    scryer_transcode_link::join::audio_phase(
        &mut BufReader::with_capacity(1 << 20, file),
        &scryer_transcode_link::join::PhaseRequest {
            index: stream as usize,
            seek_ms: ask.seek_ms,
            seam_ms: ask.seam_ms,
            grid,
        },
        &JoinLimits::default(),
        &scryer_transcode_link::join::PhaseLimits::default(),
    )
    .map_err(|failure| match failure {
        scryer_transcode_link::join::PhaseFailure::SeekEarlier { before_ms } => {
            PhaseMiss::SeekBefore(before_ms)
        }
        scryer_transcode_link::join::PhaseFailure::Unreadable(error) => PhaseMiss::StartOver(
            read_failure(Some(StoredReason::parse(error.reason())), error.to_string()),
        ),
        scryer_transcode_link::join::PhaseFailure::NoCues => PhaseMiss::StartOver(read_failure(
            Some(refusal::JobReason::ResumeOpusNoCues.into()),
            "the source names no Cues".to_string(),
        )),
        other => PhaseMiss::StartOver(read_failure(
            Some(refusal::JobReason::ResumeOpusPhaseBreak.into()),
            format!("{other:?}"),
        )),
    })
}

fn io_failure(reason: JoinReason, what: &str, error: &io::Error) -> AssemblyFailure {
    AssemblyFailure {
        code: Some(reason.into()),
        detail: format!("{what}: {error}"),
    }
}

/// Each joined track's packets and first and last timestamps, in ns.
fn track_timing(report: &JoinReport<()>) -> Vec<OutputTrackTiming> {
    let scale = i64::try_from(report.timestamp_scale).unwrap_or(i64::MAX);
    report
        .tracks
        .iter()
        .map(|track| OutputTrackTiming {
            packets: track.packets,
            first_ns: track
                .first_timestamp
                .map(|ticks| ticks.saturating_mul(scale)),
            last_ns: track
                .last_timestamp
                .map(|ticks| ticks.saturating_mul(scale)),
            turn: track.turn.and_then(PlannedTurn::from_degrees),
        })
        .collect()
}

fn assemble_blocking(
    request: &AssemblyRequest,
    progress: &JoinProgress,
) -> Result<AssembledFile, AssemblyFailure> {
    // `create_new`: the output must not exist, so nothing else is replaced.
    // Read back through the same handle for its digest.
    let file = Disk::process()
        .open_blocking(&request.output, Open::create_new().with_read_back())
        .map_err(|error| {
            io_failure(
                JoinReason::OutputUnwritable,
                "creating the joined file",
                &error.into(),
            )
        })?;
    let mut sink = BufWriter::with_capacity(IO_BUFFER, file);
    // What the run was served, to check its copies as they are written or
    // read for the digest; the tap ends here either way.
    let copies = request
        .check
        .as_ref()
        .and_then(|check| copy_check(&request.job_id, check));
    let mut outcomes = None;
    let mut tracks = None;
    let whole = |side: &scryer_application::transcoding::jobs::AssemblySide| {
        side.tracks
            .iter()
            .all(|track| track.start.is_none() && track.end == AssemblySideEnd::All)
    };
    if let [side] = request.side.as_slice()
        && request.video_segments.is_empty()
        && whole(side)
    {
        // The video was copied: the side stream is the whole file.
        let input = Disk::process()
            .open_blocking(&side.path, Open::read().sequentially())
            .map_err(|error| {
                io_failure(
                    JoinReason::InputUnreadable,
                    "reading the side stream",
                    &error.into(),
                )
            })?;
        let count = PieceCount {
            progress: progress.clone(),
            reached: AtomicU64::new(0),
        };
        let mut input = count.reading(input);
        io::copy(&mut input, &mut sink).map_err(|error| {
            io_failure(
                JoinReason::OutputUnwritable,
                "copying the side stream",
                &error,
            )
        })?;
    } else {
        if request.video_segments.is_empty() && request.side.is_empty() {
            return Err(AssemblyFailure {
                code: None,
                detail: "the transcode has no pieces to join".to_string(),
            });
        }
        let side = request
            .side
            .iter()
            .map(|side| SidePiece {
                source: DiskInput::piece(side.path.clone(), progress),
                tracks: (1u64..)
                    .zip(&side.tracks)
                    .map(|(track, given)| TrackContinuation {
                        track,
                        skip_packets: 0,
                        keep_packets: (given.end == AssemblySideEnd::Nothing).then_some(0),
                        resume_timestamp: match given.start {
                            Some(TrackMark::KeyAt { ts }) => Some(ts),
                            _ => None,
                        },
                        start: given.start.map(boundary),
                        end: match given.end {
                            AssemblySideEnd::Before(at) => Some(boundary(at)),
                            AssemblySideEnd::All | AssemblySideEnd::Nothing => None,
                        },
                    })
                    .collect(),
            })
            .filter(|piece| !piece.tracks.is_empty())
            .collect();
        let job: JoinJob<DiskInput> = JoinJob {
            segments: request
                .video_segments
                .iter()
                .cloned()
                .map(|segment| DiskInput::piece(segment, progress))
                .collect(),
            side,
            metadata: request.metadata.as_ref().map(|metadata| match metadata {
                AssemblyMetadata::File {
                    source,
                    attachments,
                } => MetadataInput::File {
                    source: DiskInput::source(source.clone()),
                    attachments: *attachments,
                },
                AssemblyMetadata::Chapters(chapters) => {
                    MetadataInput::Chapters(chapter_marks(chapters))
                }
            }),
            video_turn: request.video_turn.map(PlannedTurn::degrees),
            limits: JoinLimits::default(),
        };
        let failure = |error: JoinError| AssemblyFailure {
            code: Some(join_reason(&error)),
            detail: error.to_string(),
        };
        let report = match &copies {
            Some(copies) => {
                let (report, found) =
                    join_checking_copies(&job, &mut sink, copies).map_err(failure)?;
                outcomes = Some(found);
                report
            }
            None => join_without_digests(&job, &mut sink).map_err(failure)?,
        };
        tracks = Some(track_timing(&report));
    }
    let mut file = sink.into_inner().map_err(|error| {
        io_failure(
            JoinReason::OutputUnwritable,
            "writing the joined file",
            error.error(),
        )
    })?;
    file.flush()
        .and_then(|()| file.sync_all())
        .map_err(|error| {
            io_failure(
                JoinReason::OutputUnwritable,
                "writing the joined file",
                &error,
            )
        })?;
    file.rewind().map_err(|error| {
        io_failure(
            JoinReason::OutputUnwritable,
            "reading the joined file",
            &error,
        )
    })?;
    let mut joined = if tracks.is_some() {
        digest(file, progress)
    } else {
        // The side stream was copied whole: its tracks are read in the
        // same pass as its digest.
        digest_reading_tracks(file, copies.as_ref(), progress).map(|(mut joined, read, found)| {
            tracks = read;
            outcomes = found;
            joined.tracks = None;
            joined
        })
    }
    .map_err(|error| {
        io_failure(
            JoinReason::OutputUnwritable,
            "reading the joined file",
            &error,
        )
    })?;
    if let (Some(check), Some(read)) = (&request.check, &tracks)
        && check.check.verify(read, None) == Verdict::NeedsSource
    {
        joined.source_edges = check.worker_edges.clone().or_else(|| {
            let format = check.check.timing.edge_format?;
            source_edges(&check.source, format, &check.check.timing.track_numbers)
        });
    }
    if let (Some(check), Some(outcomes)) = (&request.check, outcomes) {
        joined.copy_mismatch = copy_mismatch(check, &outcomes);
    }
    joined.tracks = tracks;
    Ok(joined)
}

/// What `check`'s run was served of the tracks it copied; `None` when it
/// copied none, or nothing was served to compare. The run's tap ends here.
fn copy_check(job_id: &str, check: &AssemblyCheck) -> Option<CopyCheck> {
    use scryer_application::transcoding::jobs::served_taps::ServedTaps;
    let served = ServedTaps::process().finish(job_id, check.run)?;
    if check.copies.is_empty() {
        return None;
    }
    let copies = check
        .copies
        .iter()
        .map(|copy| ServedCopy {
            output_index: copy.output_index,
            source_track: copy.source_track,
        })
        .collect();
    Some(CopyCheck::new(served, copies))
}

/// The first copied track of `check` whose payloads differ from what its
/// run was served, from the `outcomes` of its copies, in order.
fn copy_mismatch(check: &AssemblyCheck, outcomes: &[ServedOutcome]) -> Option<TrackMismatch> {
    let ms = |ns: i64| ((ns as f64) / 1e6).round().to_string();
    check
        .copies
        .iter()
        .zip(outcomes)
        .find_map(|(copy, outcome)| match *outcome {
            ServedOutcome::Differs {
                source_ns,
                output_ns,
            } => Some(TrackMismatch {
                stream: Some(copy.stream),
                check: TrackCheck::Content,
                source: ms(source_ns),
                output: output_ns.map(ms).unwrap_or_default(),
            }),
            _ => None,
        })
}

/// The source's track edges from its head and tail, by source stream, in
/// ns; `None` when the source cannot be read.
fn source_edges(
    source: &std::path::Path,
    format: EdgeFormat,
    track_numbers: &std::collections::BTreeMap<u32, u64>,
) -> Option<SourceEdges> {
    let numbers: Vec<u64> = track_numbers.values().copied().collect();
    let edges = match format {
        EdgeFormat::Matroska => scryer_transcode_link::join::track_edges(
            &DiskRange::new(source)?,
            &numbers,
            &JoinLimits::default(),
            &EdgeLimits::default(),
        ),
        EdgeFormat::Mp4 => {
            let file = Disk::process().open_blocking(source, Open::read()).ok()?;
            scryer_transcode_link::join::mp4_edges(
                BufReader::with_capacity(IO_BUFFER, file),
                &numbers,
                &JoinLimits::default(),
            )
        }
    }
    .ok()?;
    let scale = i64::try_from(edges.timestamp_scale).unwrap_or(i64::MAX);
    let by_stream = |of: &std::collections::BTreeMap<u64, i64>| {
        track_numbers
            .iter()
            .filter_map(|(stream, number)| Some((*stream, of.get(number)?.saturating_mul(scale))))
            .collect()
    };
    Some(SourceEdges {
        first_ns: by_stream(&edges.first),
        first_key_ns: by_stream(&edges.first_key),
        last_ns: by_stream(&edges.last),
    })
}

/// A source read from any offset through the disk service.
struct DiskRange<'a> {
    path: &'a std::path::Path,
    length: u64,
}

impl<'a> DiskRange<'a> {
    fn new(path: &'a std::path::Path) -> Option<Self> {
        let file = Disk::process().open_blocking(path, Open::read()).ok()?;
        let length = file.len().ok()?;
        Some(Self { path, length })
    }
}

impl RangeSource for DiskRange<'_> {
    fn length(&self) -> u64 {
        self.length
    }
    fn open_at(&self, offset: u64) -> io::Result<Box<dyn Read + '_>> {
        let mut file = Disk::process().open_blocking(self.path, Open::read())?;
        file.seek(io::SeekFrom::Start(offset))?;
        Ok(Box::new(BufReader::with_capacity(IO_BUFFER, file)))
    }
}

/// Reads a hashing reader's bytes through to its hasher.
struct Hashing<'a, R> {
    inner: R,
    progress: &'a JoinProgress,
    hasher: blake3::Hasher,
    size: u64,
}

impl<R: Read> Read for Hashing<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = self.inner.read(buf)?;
        self.hasher.update(&buf[..read]);
        self.size += read as u64;
        self.progress.checked(read as u64);
        Ok(read)
    }
}

/// [`digest`], reading the file's tracks from the same bytes, and checking
/// its `copies` there. A file whose tracks cannot be read gives no tracks
/// and checks nothing; the digest still covers it all.
#[allow(clippy::type_complexity)]
fn digest_reading_tracks(
    file: DiskFile,
    copies: Option<&CopyCheck>,
    progress: &JoinProgress,
) -> io::Result<(
    AssembledFile,
    Option<Vec<OutputTrackTiming>>,
    Option<Vec<ServedOutcome>>,
)> {
    let mut hashing = Hashing {
        inner: BufReader::with_capacity(1 << 20, file),
        progress,
        hasher: blake3::Hasher::new(),
        size: 0,
    };
    let limits = JoinLimits::default();
    let (read, outcomes) = match copies {
        Some(copies) => {
            match scryer_transcode_link::join::file_tracks_checking_copies(
                &mut hashing,
                &limits,
                copies,
            ) {
                Ok((scale, tracks, outcomes)) => (Some((scale, tracks)), Some(outcomes)),
                Err(_) => (None, None),
            }
        }
        None => (
            scryer_transcode_link::join::file_tracks(&mut hashing, &limits).ok(),
            None,
        ),
    };
    io::copy(&mut hashing, &mut io::sink())?;
    let tracks = read.map(|(scale, tracks)| {
        let scale = i64::try_from(scale).unwrap_or(i64::MAX);
        tracks
            .iter()
            .map(|track| OutputTrackTiming {
                packets: track.packets,
                first_ns: track
                    .first_timestamp
                    .map(|ticks| ticks.saturating_mul(scale)),
                last_ns: track
                    .last_timestamp
                    .map(|ticks| ticks.saturating_mul(scale)),
                turn: track.turn.and_then(PlannedTurn::from_degrees),
            })
            .collect()
    });
    Ok((
        AssembledFile {
            size: hashing.size,
            blake3: hashing.hasher.finalize().to_hex().to_string(),
            tracks: None,
            source_edges: None,
            copy_mismatch: None,
        },
        tracks,
        outcomes,
    ))
}

fn digest(file: DiskFile, progress: &JoinProgress) -> io::Result<AssembledFile> {
    let mut reader = BufReader::with_capacity(1 << 20, file);
    let mut hasher = blake3::Hasher::new();
    let mut size = 0u64;
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        progress.checked(read as u64);
        size += read as u64;
    }
    Ok(AssembledFile {
        size,
        blake3: hasher.finalize().to_hex().to_string(),
        tracks: None,
        source_edges: None,
        copy_mismatch: None,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use scryer_application::transcoding::jobs::AssemblySide;
    use scryer_transcode_link::join::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("scryer-assemble-{name}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    fn segment(first: i64, count: i64) -> Vec<u8> {
        let file = SynthFile {
            scale: 1_000_000,
            tracks: vec![SynthTrack::video(1, 0xA1)],
            ..Default::default()
        };
        let packets: Vec<SynthPacket> = (first..first + count)
            .map(|k| SynthPacket::simple(1, k * 40, k == first, packet_bytes(1, k as u64, 64)))
            .collect();
        file.to_bytes(&packets)
    }

    #[test]
    fn every_reason_of_the_join_library_is_known() {
        assert_eq!(JoinReason::CODES, scryer_transcode_link::join::reasons::ALL);
    }

    /// Every byte of a piece counts once, however often the piece is opened.
    #[test]
    fn a_piece_read_again_from_its_start_counts_no_byte_twice() {
        let progress = JoinProgress::new(20, 0);
        let count = PieceCount {
            progress: progress.clone(),
            reached: AtomicU64::new(0),
        };
        let bytes = [7u8; 10];
        let mut buf = [0u8; 4];
        let mut seen = Vec::new();
        let mut first = count.reading(&bytes[..]);
        while first.read(&mut buf).unwrap() > 0 {
            seen.push(progress.done());
        }
        assert_eq!(seen, [4, 8, 10]);
        let mut again = count.reading(&bytes[..]);
        while again.read(&mut buf).unwrap() > 0 {
            assert_eq!(progress.done(), 10);
        }
        let mut other = [7u8; 5].as_slice();
        PieceCount {
            progress: progress.clone(),
            reached: AtomicU64::new(0),
        }
        .reading(&mut other)
        .read_exact(&mut buf)
        .unwrap();
        assert_eq!(progress.done(), 14, "another piece counts on");
    }

    /// The joined file is read back once, and a join ends at its total only
    /// when it succeeded.
    #[tokio::test]
    async fn a_join_counts_its_read_back_and_ends_at_its_total() {
        const EACH: u64 = 10_000_000;
        let dir = scratch("progress");
        let request = |segments: Vec<PathBuf>, output: &str| AssemblyRequest {
            check: None,
            job_id: "synthetic-job".into(),
            video_segments: segments,
            video_turn: None,
            side: Vec::new(),
            side_tracks: 0,
            output: dir.join(output),
            metadata: None,
        };
        let a = dir.join("r1-s0.mkv");
        let b = dir.join("r1-s1.mkv");
        std::fs::write(&a, segment(0, 5)).unwrap();
        std::fs::write(&b, segment(5, 5)).unwrap();
        for output in ["r1-joined.mkv", "r2-joined.mkv", "r3-joined.mkv"] {
            let _ = std::fs::remove_file(dir.join(output));
        }
        let progress = JoinProgress::new(EACH, EACH);
        let file = assemble_blocking(
            &request(vec![a.clone(), b.clone()], "r1-joined.mkv"),
            &progress,
        )
        .expect("joined");
        assert_eq!(progress.done(), (EACH + file.size) / 2);

        let pieces = [&a, &b]
            .iter()
            .map(|path| std::fs::metadata(path).unwrap().len())
            .sum();
        let progress = JoinProgress::new(pieces, pieces);
        MatroskaJoinAssembler
            .assemble(
                request(vec![a.clone(), b.clone()], "r2-joined.mkv"),
                progress.clone(),
            )
            .await
            .expect("joined");
        assert_eq!((progress.done(), progress.total()), (pieces, pieces));

        std::fs::write(&b, b"not matroska").unwrap();
        let progress = JoinProgress::new(pieces, pieces);
        MatroskaJoinAssembler
            .assemble(request(vec![a, b], "r3-joined.mkv"), progress.clone())
            .await
            .expect_err("not matroska");
        assert!(progress.done() < pieces);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn joins_segments_and_the_side_stream_with_its_attachments() {
        let dir = scratch("join");
        let a = dir.join("r1-s0.mkv");
        let b = dir.join("r1-s1.mkv");
        let side = dir.join("r1-side.mkv");
        std::fs::write(&a, segment(0, 5)).unwrap();
        std::fs::write(&b, segment(5, 5)).unwrap();
        let side_file = SynthFile {
            scale: 1_000_000,
            tracks: vec![SynthTrack::opus(1, 0xB1)],
            attachments: vec![(
                "synthetic.ttf".into(),
                "font/ttf".into(),
                packet_bytes(9, 0, 512),
                0xC1,
            )],
            ..Default::default()
        };
        let side_packets: Vec<SynthPacket> = (0..20)
            .map(|k| SynthPacket::simple(1, k * 20, true, packet_bytes(2, k as u64, 32)))
            .collect();
        std::fs::write(&side, side_file.to_bytes(&side_packets)).unwrap();
        let output = dir.join("r1-joined.mkv");
        let _ = std::fs::remove_file(&output);
        let file = MatroskaJoinAssembler
            .assemble(
                AssemblyRequest {
                    check: None,
                    job_id: "synthetic-job".into(),
                    video_segments: vec![a, b],
                    video_turn: None,
                    side: vec![AssemblySide::whole(side, 1)],
                    side_tracks: 1,
                    output: output.clone(),
                    metadata: None,
                },
                JoinProgress::new(0, 0),
            )
            .await
            .expect("joined");
        let bytes = std::fs::read(&output).unwrap();
        assert_eq!(file.size, bytes.len() as u64);
        assert_eq!(file.blake3, blake3::hash(&bytes).to_hex().to_string());
        let packets = scryer_transcode_link::join::synth::read_packets(&bytes).unwrap();
        assert_eq!(packets.iter().filter(|p| p.track == 1).count(), 10);
        assert_eq!(packets.iter().filter(|p| p.track == 2).count(), 20);
        let font = packet_bytes(9, 0, 512);
        assert!(
            bytes
                .windows(font.len())
                .any(|window| window == font.as_slice()),
            "the side piece's attachment is carried"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn the_joined_video_carries_the_planned_turn_and_refuses_another() {
        let dir = scratch("turn");
        let a = dir.join("r1-s0.mkv");
        let b = dir.join("r1-s1.mkv");
        std::fs::write(&a, segment(0, 5)).unwrap();
        std::fs::write(&b, segment(5, 5)).unwrap();
        let request = |turn: f64, output: &str| AssemblyRequest {
            check: None,
            job_id: "synthetic-job".into(),
            video_segments: vec![a.clone(), b.clone()],
            video_turn: PlannedTurn::from_degrees(turn),
            side: Vec::new(),
            side_tracks: 0,
            output: dir.join(output),
            metadata: None,
        };
        let file = MatroskaJoinAssembler
            .assemble(request(270.0, "r1-joined.mkv"), JoinProgress::new(0, 0))
            .await
            .expect("joined");
        let tracks = file.tracks.expect("the join's tracks");
        assert_eq!(tracks[0].turn, PlannedTurn::from_degrees(-90.0));

        // A segment already stating another turn is refused.
        std::fs::copy(dir.join("r1-joined.mkv"), &b).unwrap();
        let failure = MatroskaJoinAssembler
            .assemble(request(90.0, "r2-joined.mkv"), JoinProgress::new(0, 0))
            .await
            .expect_err("another turn");
        assert_eq!(
            failure.code.as_ref().map(StoredReason::code),
            Some(JoinReason::SegmentTurnMismatch.code())
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn with_the_video_copied_the_side_stream_is_the_file() {
        let dir = scratch("copied");
        let side = dir.join("r1-side.mkv");
        let side_bytes: Vec<u8> = (0..IO_BUFFER * 3 + 17).map(|i| (i * 7) as u8).collect();
        std::fs::write(&side, &side_bytes).unwrap();
        let output = dir.join("r1-joined.mkv");
        let _ = std::fs::remove_file(&output);
        let file = MatroskaJoinAssembler
            .assemble(
                AssemblyRequest {
                    check: None,
                    job_id: "synthetic-job".into(),
                    video_segments: vec![],
                    video_turn: None,
                    side: vec![AssemblySide::whole(side.clone(), 1)],
                    side_tracks: 1,
                    output: output.clone(),
                    metadata: None,
                },
                JoinProgress::new(0, 0),
            )
            .await
            .expect("copied");
        assert_eq!(std::fs::read(&output).unwrap(), side_bytes);
        assert_eq!(file.size, side_bytes.len() as u64);
        assert_eq!(file.blake3, blake3::hash(&side_bytes).to_hex().to_string());
        assert_eq!(
            std::fs::read(&side).unwrap(),
            side_bytes,
            "the side stream is read, not moved"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A copied video is checked like any track: the file's tracks are read
    /// while it is hashed, and a check the analysis cannot settle reads the
    /// source's head and tail.
    #[tokio::test]
    async fn a_copied_file_gives_its_tracks_and_the_source_edges_when_asked() {
        use scryer_application::transcoding::jobs::output_check::{OutputCheck, SourceTiming};
        let dir = scratch("copied-check");
        // Video for 2 s, audio for 4 s: the container's duration is the audio.
        let file = SynthFile {
            scale: 1_000_000,
            tracks: vec![SynthTrack::video(1, 0xA1), SynthTrack::opus(2, 0xB1)],
            ..Default::default()
        };
        let mut packets: Vec<SynthPacket> = (0..50)
            .map(|k| SynthPacket::simple(1, k * 40, k == 0, packet_bytes(1, k as u64, 64)))
            .collect();
        packets.extend(
            (0..200).map(|k| SynthPacket::simple(2, k * 20, true, packet_bytes(2, k as u64, 32))),
        );
        packets.sort_by_key(|packet| packet.ts);
        let bytes = file.to_bytes(&packets);
        let side = dir.join("r1-side.mkv");
        let source = dir.join("synthetic-source.mkv");
        std::fs::write(&side, &bytes).unwrap();
        std::fs::write(&source, &bytes).unwrap();
        let output = dir.join("r1-joined.mkv");
        let _ = std::fs::remove_file(&output);
        let check = OutputCheck {
            timing: SourceTiming {
                duration_ns: Some(4_000_000_000),
                frame_ns: Some(40_000_000),
                video_streams: [0].into(),
                edge_format: Some(
                    scryer_application::transcoding::jobs::output_check::EdgeFormat::Matroska,
                ),
                track_numbers: [(0, 1), (1, 2)].into(),
                ..SourceTiming::default()
            },
            tracks: vec![0, 1],
            encoded: None,
            turn: None,
        };
        let joined = MatroskaJoinAssembler
            .assemble(
                AssemblyRequest {
                    check: Some(scryer_application::transcoding::jobs::AssemblyCheck {
                        check,
                        source: source.clone(),
                        worker_edges: None,
                        run: 1,
                        copies: Vec::new(),
                    }),
                    job_id: "synthetic-job".into(),
                    video_segments: vec![],
                    video_turn: None,
                    side: vec![AssemblySide::whole(side, 2)],
                    side_tracks: 2,
                    output: output.clone(),
                    metadata: None,
                },
                JoinProgress::new(0, 0),
            )
            .await
            .expect("copied");
        let tracks = joined.tracks.expect("tracks read");
        assert_eq!(tracks.len(), 2);
        assert_eq!(
            (tracks[0].packets, tracks[0].last_ns),
            (50, Some(1_960_000_000))
        );
        assert_eq!(
            (tracks[1].packets, tracks[1].last_ns),
            (200, Some(3_980_000_000))
        );
        let edges = joined.source_edges.expect("source read");
        assert_eq!(edges.first_ns, [(0, 0), (1, 0)].into());
        assert_eq!(edges.first_key_ns, edges.first_ns);
        assert_eq!(
            edges.last_ns,
            [(0, 1_960_000_000), (1, 3_980_000_000)].into()
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A copied track is checked against the source bytes its run was
    /// served: a byte changed on the way through fails the check, an
    /// untouched copy passes, and a run that was not served compares
    /// nothing.
    #[tokio::test]
    async fn a_copied_track_is_checked_against_the_bytes_served() {
        use scryer_application::transcoding::jobs::TranscodeSource;
        use scryer_application::transcoding::jobs::output_check::{
            CopiedTrack, OutputCheck, SourceTiming,
        };
        use scryer_application::transcoding::jobs::served_taps::ServedTaps;
        let dir = scratch("copied-served");
        let file = SynthFile {
            scale: 1_000_000,
            tracks: vec![SynthTrack::video(1, 0xA1), SynthTrack::opus(2, 0xB1)],
            ..Default::default()
        };
        let mut packets: Vec<SynthPacket> = (0..100)
            .map(|k| SynthPacket::simple(1, k * 40, k % 25 == 0, packet_bytes(1, k as u64, 64)))
            .collect();
        packets.extend(
            (0..200).map(|k| SynthPacket::simple(2, k * 20, true, packet_bytes(2, k as u64, 32))),
        );
        packets.sort_by_key(|packet| (packet.ts, packet.track));
        let bytes = file.to_bytes(&packets);
        let source = dir.join("synthetic-source.mkv");
        std::fs::write(&source, &bytes).unwrap();
        // An audio packet inside the cluster at 2 s, which has one after it.
        let audio = packet_bytes(2, 110, 32);
        let at = bytes
            .windows(audio.len())
            .position(|w| w == &audio[..])
            .expect("the packet");
        let mut changed = bytes.clone();
        changed[at + 10] ^= 0x01;
        let check = AssemblyCheckFor {
            source: source.clone(),
            copies: vec![
                CopiedTrack {
                    output_index: 0,
                    stream: 0,
                    source_track: 1,
                },
                CopiedTrack {
                    output_index: 1,
                    stream: 1,
                    source_track: 2,
                },
            ],
        };
        let run = |job: &'static str, side_bytes: Vec<u8>, served: bool| {
            let dir = dir.clone();
            let check = check.clone();
            let bytes = bytes.clone();
            async move {
                let side = dir.join(format!("{job}-side.mkv"));
                std::fs::write(&side, &side_bytes).unwrap();
                let output = dir.join(format!("{job}-joined.mkv"));
                let _ = std::fs::remove_file(&output);
                if served {
                    let taps = ServedTaps::process();
                    taps.begin(
                        job,
                        1,
                        &TranscodeSource::File {
                            path: check.source.clone(),
                            size: bytes.len() as u64,
                        },
                    );
                    for (index, chunk) in bytes.chunks(4096).enumerate() {
                        taps.feed(job, (index * 4096) as u64, chunk.to_vec());
                    }
                }
                MatroskaJoinAssembler
                    .assemble(
                        AssemblyRequest {
                            check: Some(scryer_application::transcoding::jobs::AssemblyCheck {
                                check: OutputCheck {
                                    timing: SourceTiming::default(),
                                    tracks: vec![0, 1],
                                    encoded: None,
                                    turn: None,
                                },
                                source: check.source.clone(),
                                worker_edges: None,
                                run: 1,
                                copies: check.copies.clone(),
                            }),
                            job_id: job.into(),
                            video_segments: vec![],
                            video_turn: None,
                            side: vec![AssemblySide::whole(side, 2)],
                            side_tracks: 2,
                            output,
                            metadata: None,
                        },
                        JoinProgress::new(0, 0),
                    )
                    .await
                    .expect("copied")
            }
        };
        let untouched = run("served-untouched", bytes.clone(), true).await;
        assert_eq!(untouched.copy_mismatch, None);
        let flipped = run("served-flipped", changed.clone(), true).await;
        let mismatch = flipped.copy_mismatch.expect("the changed byte is found");
        assert_eq!(
            (mismatch.stream, mismatch.check),
            (Some(1), TrackCheck::Content)
        );
        assert_eq!(mismatch.source, "2000");
        let direct = run("served-direct", changed, false).await;
        assert_eq!(direct.copy_mismatch, None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[derive(Clone)]
    struct AssemblyCheckFor {
        source: PathBuf,
        copies: Vec<scryer_application::transcoding::jobs::output_check::CopiedTrack>,
    }

    #[tokio::test]
    async fn with_no_side_stream_the_sources_attachments_are_carried() {
        let dir = scratch("metadata");
        let a = dir.join("r1-s0.mkv");
        let source = dir.join("synthetic-source.mkv");
        std::fs::write(&a, segment(0, 5)).unwrap();
        let source_file = SynthFile {
            scale: 1_000_000,
            tracks: vec![SynthTrack::video(1, 0xA1)],
            attachments: vec![(
                "synthetic.ttf".into(),
                "font/ttf".into(),
                packet_bytes(9, 1, 512),
                0xC2,
            )],
            ..Default::default()
        };
        std::fs::write(&source, source_file.to_bytes(&[])).unwrap();
        let output = dir.join("r1-joined.mkv");
        let _ = std::fs::remove_file(&output);
        MatroskaJoinAssembler
            .assemble(
                AssemblyRequest {
                    check: None,
                    job_id: "synthetic-job".into(),
                    video_segments: vec![a],
                    video_turn: None,
                    side: Vec::new(),
                    side_tracks: 0,
                    output: output.clone(),
                    metadata: Some(AssemblyMetadata::File {
                        source: source.clone(),
                        attachments: true,
                    }),
                },
                JoinProgress::new(0, 0),
            )
            .await
            .expect("joined");
        let bytes = std::fs::read(&output).unwrap();
        let packets = scryer_transcode_link::join::synth::read_packets(&bytes).unwrap();
        assert_eq!(packets.len(), 5);
        let font = packet_bytes(9, 1, 512);
        assert!(
            bytes
                .windows(font.len())
                .any(|window| window == font.as_slice()),
            "the source's attachment is carried"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn a_join_failure_carries_the_joins_code_and_never_replaces_a_file() {
        let dir = scratch("fail");
        let a = dir.join("r1-s0.mkv");
        std::fs::write(&a, b"not matroska").unwrap();
        let output = dir.join("r1-joined.mkv");
        let _ = std::fs::remove_file(&output);
        let failure = MatroskaJoinAssembler
            .assemble(
                AssemblyRequest {
                    check: None,
                    job_id: "synthetic-job".into(),
                    video_segments: vec![a.clone()],
                    video_turn: None,
                    side: Vec::new(),
                    side_tracks: 0,
                    output: output.clone(),
                    metadata: None,
                },
                JoinProgress::new(0, 0),
            )
            .await
            .expect_err("not matroska");
        assert_eq!(
            failure.code.as_ref().map(StoredReason::code),
            Some(JoinReason::NotMatroska.code())
        );
        // An output that already exists is never written over.
        let failure = MatroskaJoinAssembler
            .assemble(
                AssemblyRequest {
                    check: None,
                    job_id: "synthetic-job".into(),
                    video_segments: vec![a],
                    video_turn: None,
                    side: Vec::new(),
                    side_tracks: 0,
                    output: output.clone(),
                    metadata: None,
                },
                JoinProgress::new(0, 0),
            )
            .await
            .expect_err("exists");
        assert_eq!(
            failure.code.as_ref().map(StoredReason::code),
            Some(JoinReason::OutputUnwritable.code())
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    pub(crate) mod disc {
        use super::*;
        use scryer_application::transcoding::jobs::disc::{
            DiscItem, DiscStage, DiscTrack, DiscTrackKind, RemuxTrack,
        };

        const FRAME: i64 = 40;
        const AFRAME: i64 = 32;

        /// A play item's window on its clip's clock, in ms.
        const ITEMS: [(i64, i64); 3] = [(1000, 3000), (5000, 6000), (8000, 9000)];

        /// [`disc`], whose clips a worker holds: `items` of 1000 bytes.
        pub(crate) fn held(items: usize) -> DiscRemux {
            use scryer_application::optical::{OpticalHeldCopy, OpticalHeldFile};
            let title = disc(items);
            let files = title.items.iter().enumerate();
            DiscRemux {
                worker_copy: Some(OpticalHeldCopy {
                    worker_id: "synthetic-worker".into(),
                    read: "ab".repeat(16),
                    files: files
                        .map(|(index, item)| OpticalHeldFile {
                            index: index as u32,
                            path: item.clip_path.clone(),
                            size: 1000,
                            blake3: blake3::hash(&[index as u8]).to_hex().to_string(),
                        })
                        .collect(),
                }),
                ..title
            }
        }

        fn chapter(at_45k: u64, name: Option<&str>) -> DiscChapter {
            DiscChapter {
                at_45k,
                name: name.map(str::to_string),
            }
        }

        fn as_kept(title: &DiscRemux) -> Option<link_title::KeptTitle> {
            kept_title(&title.kept_title().expect("the worker has the clips"))
        }

        /// The worker is told to make the title as Scryer makes one itself:
        /// the copy of each play item, what each track of it is, and how the
        /// copies join.
        #[test]
        fn a_worker_is_told_to_make_a_title_as_scryer_would() {
            let mut title = held(2);
            title.items[1].connection = 5;
            title.chapters = vec![chapter(0, Some("Opening")), chapter(90_000, None)];
            let kept = as_kept(&title).expect("a title the link carries");
            let plan = append_plan(&title).expect("plan");
            assert_eq!(
                kept.items
                    .iter()
                    .map(|item| (item.bytes, item.in_45k, item.out_45k, item.connection))
                    .collect::<Vec<_>>(),
                [(1000, 45_000, 135_000, 1), (1000, 225_000, 270_000, 5)]
            );
            for (item, planned) in kept.items.iter().zip(&plan.items) {
                assert_eq!(item.copy.tracks.len(), 2);
                assert_eq!(item.codecs, ["V_AV1", "A_AC3"]);
                let numbers: Vec<_> = item.tracks.iter().map(|&n| Some(u64::from(n))).collect();
                assert_eq!(numbers, planned.tracks);
            }
            let languages: Vec<_> = kept.tracks.iter().map(|t| t.language.as_str()).collect();
            assert_eq!(languages, ["und", "eng"]);
            assert_eq!(kept.chapters[0].name.as_deref(), Some("Opening"));
            assert_eq!(
                (kept.chapters[1].at_45k, &kept.chapters[1].name),
                (90_000, &None)
            );
            assert_eq!((kept.forced_subtitle, kept.dolby_vision), (None, None));
        }

        /// A Dolby Vision title in two layers names the layer's track in
        /// each item's copy, which is after the title's own.
        #[test]
        fn a_two_layer_title_names_its_layer_to_the_worker() {
            let mut title = held(2);
            title.tracks[0].codec_id = DOLBY_VISION_LAYER_CODEC_ID.into();
            title.dolby_vision_layer = Some(0x1015);
            for item in &mut title.items {
                item.tracks.push(RemuxTrack::Copy { stream_id: 0x1015 });
            }
            let kept = as_kept(&title).expect("a title the link carries");
            let layers = kept.dolby_vision.expect("two layers");
            assert_eq!((layers.track, layers.enhancement), (0, vec![3, 3]));
            assert_eq!(
                kept.items[0].codecs,
                [
                    DOLBY_VISION_LAYER_CODEC_ID,
                    "A_AC3",
                    DOLBY_VISION_LAYER_CODEC_ID
                ]
            );
        }

        /// A name the link does not carry is left out, not the title; ranges
        /// read as they are name no title.
        #[test]
        fn what_the_link_does_not_carry_of_a_title_is_left_out() {
            let mut title = held(1);
            title.chapters = vec![chapter(0, Some("two\nlines")), chapter(9, Some(""))];
            title.tracks[1].language = Some("\u{7}".into());
            let kept = as_kept(&title).expect("a title the link carries");
            assert!(kept.chapters.iter().all(|chapter| chapter.name.is_none()));
            assert_eq!(kept.tracks[1].language, "und");
            let ranges = title.kept_extents(&title.items[0]).expect("held");
            assert_eq!(kept_title(&ranges), None);
        }

        /// The chapters of a title whose file only its worker has come from
        /// the disc's record, when no side stream carries them.
        #[tokio::test]
        async fn a_joined_title_takes_its_chapters_from_the_disc_record() {
            let dir = super::scratch("title-chapters");
            let video = dir.join("r1-v0.mkv");
            std::fs::write(&video, segment(0, 5)).unwrap();
            let output = dir.join("r1-joined.mkv");
            let _ = std::fs::remove_file(&output);
            MatroskaJoinAssembler
                .assemble(
                    AssemblyRequest {
                        check: None,
                        job_id: "synthetic-job".into(),
                        video_segments: vec![video],
                        video_turn: None,
                        side: Vec::new(),
                        side_tracks: 0,
                        output: output.clone(),
                        metadata: Some(AssemblyMetadata::Chapters(vec![chapter(
                            0,
                            Some("Synthetic Opening"),
                        )])),
                    },
                    JoinProgress::new(0, 0),
                )
                .await
                .expect("joined");
            let bytes = std::fs::read(&output).unwrap();
            let name = b"Synthetic Opening";
            assert!(bytes.windows(name.len()).any(|window| window == name));
            std::fs::remove_dir_all(&dir).unwrap();
        }

        fn disc(items: usize) -> DiscRemux {
            DiscRemux {
                root: "/synthetic/disc".into(),
                title_id: "00800.mpls".into(),
                tracks: vec![
                    DiscTrack {
                        kind: DiscTrackKind::Video,
                        pid: 0x1011,
                        coding_type: 0x24,
                        codec_id: "V_AV1".into(),
                        language: None,
                    },
                    DiscTrack {
                        kind: DiscTrackKind::Audio,
                        pid: 0x1100,
                        coding_type: 0x81,
                        codec_id: "A_AC3".into(),
                        language: Some("eng".into()),
                    },
                ],
                items: ITEMS[..items]
                    .iter()
                    .enumerate()
                    .map(|(index, (in_ms, out_ms))| DiscItem {
                        clip_path: format!("BDMV/STREAM/0000{index}.m2ts"),
                        offset: 0,
                        length: 1000,
                        continued: Vec::new(),
                        in_45k: (*in_ms as u32) * 45,
                        out_45k: (*out_ms as u32) * 45,
                        connection: 1,
                        tracks: vec![
                            RemuxTrack::Copy { stream_id: 0x1011 },
                            RemuxTrack::Copy { stream_id: 0x1100 },
                        ],
                        carried: None,
                    })
                    .collect(),
                chapters: vec![],
                forced_subtitle: None,
                stage: DiscStage::Remux,
                clip_records: Default::default(),
                appended: 0,
                dolby_vision_layer: None,
                dvd: None,
                delivered: false,
                worker_copy: None,
                worker_title: None,
            }
        }

        #[test]
        fn a_dvd_titles_subpictures_carry_its_palette_and_its_other_tracks_their_own() {
            use scryer_application::transcoding::jobs::disc::DvdPicture;
            let mut dvd = disc(1);
            dvd.tracks.push(DiscTrack {
                kind: DiscTrackKind::Subtitle,
                pid: 0x20,
                coding_type: 0,
                codec_id: VOBSUB_CODEC_ID.into(),
                language: Some("fra".into()),
            });
            dvd.items[0]
                .tracks
                .push(RemuxTrack::Copy { stream_id: 0x20 });
            // Black, then studio white, then the rest black.
            let mut palette = vec![0x0010_8080; 16];
            palette[1] = 0x00eb_8080;
            dvd.dvd = Some(DvdPicture {
                video: scryer_application::transcoding::jobs::disc::DvdVideoCodec::Mpeg2,
                width: 720,
                height: 480,
                palette,
            });
            let plan = append_plan(&dvd).expect("plan");
            let private: Vec<Option<String>> = plan
                .tracks
                .iter()
                .map(|track| {
                    track
                        .codec_private
                        .clone()
                        .map(|bytes| String::from_utf8(bytes).unwrap())
                })
                .collect();
            let colours = std::iter::once("000000")
                .chain(std::iter::once("ffffff"))
                .chain(std::iter::repeat_n("000000", 14))
                .collect::<Vec<_>>()
                .join(", ");
            assert_eq!(
                private,
                [
                    None,
                    None,
                    Some(format!("size: 720x480\npalette: {colours}\n")),
                ]
            );
            // A Blu-ray title gives no track a CodecPrivate of its own.
            let plan = append_plan(&disc(1)).expect("plan");
            assert!(
                plan.tracks
                    .iter()
                    .all(|track| track.codec_private.is_none())
            );
        }

        /// A piece of the item: video with a key frame at its in-time and
        /// every 12 frames, and audio; both run a little past the window.
        fn piece(item: usize, audio: SynthTrack) -> Vec<u8> {
            let (in_ms, out_ms) = ITEMS[item];
            let mut packets: Vec<SynthPacket> = (0..)
                .map(|n| in_ms - 4 * FRAME + n * FRAME)
                .take_while(|t| *t < out_ms + 4 * FRAME)
                .map(|t| {
                    let key = (t - in_ms).rem_euclid(12 * FRAME) == 0;
                    SynthPacket::simple(1, t, key, packet_bytes(1, t as u64, 24))
                })
                .collect();
            packets.extend(
                (0..)
                    .map(|n| in_ms - 3 * AFRAME + n * AFRAME)
                    .take_while(|t| *t < out_ms + 3 * AFRAME)
                    .map(|t| SynthPacket::simple(2, t, true, packet_bytes(2, t as u64, 12))),
            );
            packets.sort_by_key(|packet| (packet.ts, packet.track));
            let mut video = SynthTrack::video(1, 0x100 * item as u64 + 1);
            video.default_duration_ns = Some(FRAME as u64 * 1_000_000);
            SynthFile {
                scale: 1_000_000,
                tracks: vec![video, audio],
                ..Default::default()
            }
            .to_bytes(&packets)
        }

        fn ac3(item: usize) -> SynthTrack {
            SynthTrack::ac3(2, 0x100 * item as u64 + 2)
        }

        fn request(
            dir: &std::path::Path,
            disc: &DiscRemux,
            item: usize,
            piece: Option<PathBuf>,
        ) -> DiscAppendRequest {
            DiscAppendRequest {
                job_id: "synthetic-job".into(),
                disc: disc.clone(),
                item,
                piece,
                title_pieces: Vec::new(),
                output: dir.join("title.mkv"),
                record: dir.join("title.mkv.append"),
            }
        }

        /// A DVD title like `disc`'s, each item's copy carrying `carried`.
        fn dvd(items: usize, carried: &[&[u32]]) -> DiscRemux {
            use scryer_application::transcoding::jobs::disc::{DvdPicture, DvdVideoCodec};
            let mut dvd = disc(items);
            dvd.dvd = Some(DvdPicture {
                video: DvdVideoCodec::Mpeg2,
                width: 720,
                height: 480,
                palette: vec![0; 16],
            });
            for (item, carried) in dvd.items.iter_mut().zip(carried) {
                item.carried = Some(carried.to_vec());
            }
            dvd
        }

        /// `piece`'s item without its audio, as a DVD cell whose video
        /// objects carry none writes it.
        fn video_piece(item: usize) -> Vec<u8> {
            let (in_ms, out_ms) = ITEMS[item];
            let packets: Vec<SynthPacket> = (0..)
                .map(|n| in_ms - 4 * FRAME + n * FRAME)
                .take_while(|t| *t < out_ms + 4 * FRAME)
                .map(|t| {
                    let key = (t - in_ms).rem_euclid(12 * FRAME) == 0;
                    SynthPacket::simple(1, t, key, packet_bytes(1, t as u64, 24))
                })
                .collect();
            let mut video = SynthTrack::video(1, 0x100 * item as u64 + 1);
            video.default_duration_ns = Some(FRAME as u64 * 1_000_000);
            SynthFile {
                scale: 1_000_000,
                tracks: vec![video],
                ..Default::default()
            }
            .to_bytes(&packets)
        }

        #[test]
        fn a_dvd_items_tracks_are_found_by_stream_id_and_a_track_no_item_carries_is_left_out() {
            let mut title = dvd(3, &[&[0x1011, 0x1100], &[0x1011], &[0x1011, 0x1100, 0x20]]);
            // A French subpicture track only the last item carries, and a
            // Spanish one none does, which is forced.
            for (pid, language) in [(0x20, "fra"), (0x21, "spa")] {
                title.tracks.push(DiscTrack {
                    kind: DiscTrackKind::Subtitle,
                    pid,
                    coding_type: 0,
                    codec_id: VOBSUB_CODEC_ID.into(),
                    language: Some(language.into()),
                });
                for item in &mut title.items {
                    item.tracks.push(RemuxTrack::Copy {
                        stream_id: u32::from(pid),
                    });
                }
            }
            title.forced_subtitle = Some(3);
            let plan = append_plan(&title).expect("plan");
            let languages: Vec<&str> = plan
                .tracks
                .iter()
                .map(|track| track.language.as_str())
                .collect();
            assert_eq!(
                languages,
                ["und", "eng", "fra"],
                "the Spanish track is left out"
            );
            assert_eq!(plan.items[0].tracks, vec![Some(1), Some(2), None]);
            assert_eq!(plan.items[1].tracks, vec![Some(1), None, None]);
            assert_eq!(plan.items[2].tracks, vec![Some(1), Some(2), Some(3)]);
            assert_eq!(
                plan.forced_subtitle, None,
                "the forced track is not written"
            );
            title.forced_subtitle = Some(2);
            assert_eq!(append_plan(&title).expect("plan").forced_subtitle, Some(2));
        }

        #[tokio::test]
        async fn a_dvd_titles_pieces_append_together_with_an_item_that_carries_no_audio() {
            let dir = scratch("dvd-title");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let title = dvd(3, &[&[0x1011, 0x1100], &[0x1011], &[0x1011, 0x1100]]);
            let pieces: Vec<PathBuf> = (0..3)
                .map(|item| {
                    let bytes = match item {
                        1 => video_piece(item),
                        _ => piece(item, ac3(item)),
                    };
                    write_piece(&dir, item, &bytes)
                })
                .collect();
            let before: Vec<Vec<u8>> = pieces
                .iter()
                .map(|path| std::fs::read(path).unwrap())
                .collect();
            let mut asked = request(&dir, &title, 2, None);
            asked.title_pieces = pieces.clone();
            let appended = MatroskaJoinAssembler
                .append_disc(asked.clone(), JoinProgress::new(0, 0))
                .await
                .expect("appended");
            let DiscAppended::Finished(file) = appended else {
                panic!("every piece finishes the title: {appended:?}");
            };
            let bytes = std::fs::read(dir.join("title.mkv")).unwrap();
            assert_eq!(file.blake3, blake3::hash(&bytes).to_hex().to_string());
            let packets = scryer_transcode_link::join::synth::read_packets(&bytes).unwrap();
            let on = |track: u64| -> Vec<i64> {
                packets
                    .iter()
                    .filter(|packet| packet.track == track)
                    .map(|packet| packet.ts)
                    .collect()
            };
            let video = on(1);
            assert_eq!(video.len(), 100, "every item's video");
            let audio = on(2);
            // The second item's 1000 ms, from 2000 to 3000 ms of the title,
            // has no audio; the audio on either side is there.
            assert!(!audio.is_empty());
            assert!(
                audio.iter().all(|&ts| !(2000..3000).contains(&ts)),
                "{audio:?}"
            );
            assert!(audio.iter().any(|&ts| ts < 2000) && audio.iter().any(|&ts| ts >= 3000));
            // The pieces are only read.
            for (path, bytes) in pieces.iter().zip(before) {
                assert_eq!(std::fs::read(path).unwrap(), bytes);
            }
            // Asked again after a stop, the finished title is not appended to.
            let again = MatroskaJoinAssembler
                .append_disc(asked, JoinProgress::new(0, 0))
                .await
                .expect("again");
            assert!(matches!(again, DiscAppended::Finished(_)));
            assert_eq!(std::fs::read(dir.join("title.mkv")).unwrap(), bytes);
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[tokio::test]
        async fn a_dvd_piece_that_holds_a_track_its_item_did_not_carry_is_refused() {
            let dir = scratch("dvd-extra");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let title = dvd(2, &[&[0x1011, 0x1100], &[0x1011]]);
            let pieces = vec![
                write_piece(&dir, 0, &piece(0, ac3(0))),
                write_piece(&dir, 1, &piece(1, ac3(1))),
            ];
            let mut asked = request(&dir, &title, 1, None);
            asked.title_pieces = pieces;
            let refused = MatroskaJoinAssembler
                .append_disc(asked, JoinProgress::new(0, 0))
                .await
                .expect_err("the second piece has audio its item did not carry");
            assert_eq!(refused.fault, DiscAppendFault::Tracks);
            std::fs::remove_dir_all(&dir).unwrap();
        }

        fn write_piece(dir: &std::path::Path, item: usize, bytes: &[u8]) -> PathBuf {
            let path = dir.join(format!("r{}-side.mkv", item + 1));
            std::fs::write(&path, bytes).unwrap();
            path
        }

        #[tokio::test]
        async fn items_append_in_order_and_the_last_finishes_the_title() {
            let dir = scratch("disc-order");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let disc = disc(3);
            for item in 0..3 {
                let bytes = piece(item, ac3(item));
                let path = write_piece(&dir, item, &bytes);
                let appended = MatroskaJoinAssembler
                    .append_disc(
                        request(&dir, &disc, item, Some(path.clone())),
                        JoinProgress::new(0, 0),
                    )
                    .await
                    .expect("appended");
                // The piece is only read.
                assert_eq!(std::fs::read(&path).unwrap(), bytes);
                if item < 2 {
                    assert_eq!(appended, DiscAppended::Appended { next: item + 1 });
                    continue;
                }
                let DiscAppended::Finished(file) = appended else {
                    panic!("the last item finishes the title: {appended:?}");
                };
                let title = std::fs::read(dir.join("title.mkv")).unwrap();
                assert_eq!(file.size, title.len() as u64);
                assert_eq!(file.blake3, blake3::hash(&title).to_hex().to_string());
                let packets = scryer_transcode_link::join::synth::read_packets(&title).unwrap();
                let video: Vec<i64> = packets
                    .iter()
                    .filter(|packet| packet.track == 1)
                    .map(|packet| packet.ts)
                    .collect();
                // 50 + 25 + 25 frames of 40 ms on one timeline.
                assert_eq!(video.len(), 100);
                assert!(video.windows(2).all(|pair| pair[0] < pair[1]));
            }
            std::fs::remove_dir_all(&dir).unwrap();
        }

        /// An append that does not finish the title counts its piece, which
        /// it opens more than once, and reads nothing back.
        #[test]
        fn an_append_counts_its_piece_once() {
            let dir = scratch("disc-progress");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let bytes = piece(0, ac3(0));
            let path = write_piece(&dir, 0, &bytes);
            let size = bytes.len() as u64;
            let progress = JoinProgress::new(size * 2, 0);
            let appended = append_disc_blocking(&request(&dir, &disc(3), 0, Some(path)), &progress)
                .expect("appended");
            assert_eq!(appended, DiscAppended::Appended { next: 1 });
            assert_eq!(progress.done(), size);
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[tokio::test]
        async fn an_item_already_in_the_title_is_not_added_again() {
            let dir = scratch("disc-resume");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let disc = disc(2);
            let first = write_piece(&dir, 0, &piece(0, ac3(0)));
            MatroskaJoinAssembler
                .append_disc(
                    request(&dir, &disc, 0, Some(first)),
                    JoinProgress::new(0, 0),
                )
                .await
                .expect("appended");
            let size = std::fs::metadata(dir.join("title.mkv")).unwrap().len();
            // A stop after the append and before the job recorded it asks
            // for the same item again, its piece gone.
            let again = MatroskaJoinAssembler
                .append_disc(request(&dir, &disc, 0, None), JoinProgress::new(0, 0))
                .await
                .expect("already in");
            assert_eq!(again, DiscAppended::Appended { next: 1 });
            assert_eq!(
                std::fs::metadata(dir.join("title.mkv")).unwrap().len(),
                size
            );
            // An item past the next is another job's record.
            let ahead = MatroskaJoinAssembler
                .append_disc(request(&dir, &disc, 1, None), JoinProgress::new(0, 0))
                .await
                .expect_err("no piece for the next item");
            assert_eq!(ahead.fault, DiscAppendFault::Other);
            let second = write_piece(&dir, 1, &piece(1, ac3(1)));
            let finished = MatroskaJoinAssembler
                .append_disc(
                    request(&dir, &disc, 1, Some(second)),
                    JoinProgress::new(0, 0),
                )
                .await
                .expect("finished");
            assert!(matches!(finished, DiscAppended::Finished(_)));
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[tokio::test]
        async fn a_piece_with_other_tracks_is_refused_naming_the_track() {
            let dir = scratch("disc-tracks");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let disc = disc(2);
            let wrong = write_piece(&dir, 0, &piece(0, SynthTrack::opus(2, 0x02)));
            let failure = MatroskaJoinAssembler
                .append_disc(
                    request(&dir, &disc, 0, Some(wrong)),
                    JoinProgress::new(0, 0),
                )
                .await
                .expect_err("opus is not the title's ac3");
            assert_eq!(failure.fault, DiscAppendFault::Tracks);
            assert_eq!(failure.track, Some(2));
            assert_eq!(
                failure.code.as_ref().map(StoredReason::code),
                Some(JoinReason::AppendTrackMismatch.code())
            );
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[tokio::test]
        async fn a_piece_shorter_than_its_item_fails_the_seam_check() {
            let dir = scratch("disc-seam");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let mut disc = disc(1);
            // The item says it runs a second longer than its piece does.
            disc.items[0].out_45k += 45_000;
            let path = write_piece(&dir, 0, &piece(0, ac3(0)));
            let failure = MatroskaJoinAssembler
                .append_disc(request(&dir, &disc, 0, Some(path)), JoinProgress::new(0, 0))
                .await
                .expect_err("too short");
            assert_eq!(failure.fault, DiscAppendFault::SeamCheck, "{failure:?}");
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[test]
        fn missing_frames_are_a_seam_check_failure_naming_the_track() {
            let failure = join_failure(&JoinError::AppendFramesMissing {
                item: 3,
                track: 2,
                expected_ns: 1_000,
                found_ns: None,
                allowed_ns: 0,
            });
            assert_eq!(failure.fault, DiscAppendFault::SeamCheck);
            assert_eq!(failure.track, Some(2));
            assert_eq!(
                failure.code.as_ref().map(StoredReason::code),
                Some(JoinReason::AppendFramesMissing.code())
            );
        }

        /// A one-item title of video and TrueHD audio.
        fn truehd_disc() -> DiscRemux {
            let mut disc = disc(1);
            disc.tracks[1].coding_type = 0x83;
            disc.tracks[1].codec_id = "A_TRUEHD".into();
            disc.items[0].tracks[1] = RemuxTrack::Truehd { stream_id: 0x1100 };
            disc
        }

        /// Item 0's piece with video and the given audio tracks, numbered
        /// from 2 in order.
        fn piece_with(audio: Vec<SynthTrack>) -> Vec<u8> {
            let (in_ms, out_ms) = ITEMS[0];
            let mut packets: Vec<SynthPacket> = (0..)
                .map(|n| in_ms - 4 * FRAME + n * FRAME)
                .take_while(|t| *t < out_ms + 4 * FRAME)
                .map(|t| {
                    let key = (t - in_ms).rem_euclid(12 * FRAME) == 0;
                    SynthPacket::simple(1, t, key, packet_bytes(1, t as u64, 24))
                })
                .collect();
            for track in &audio {
                packets.extend(
                    (0..)
                        .map(|n| in_ms - 3 * AFRAME + n * AFRAME)
                        .take_while(|t| *t < out_ms + 3 * AFRAME)
                        .map(|t| {
                            SynthPacket::simple(
                                track.number,
                                t,
                                true,
                                packet_bytes(track.number, t as u64, 12),
                            )
                        }),
                );
            }
            packets.sort_by_key(|packet| (packet.ts, packet.track));
            let mut video = SynthTrack::video(1, 1);
            video.default_duration_ns = Some(FRAME as u64 * 1_000_000);
            let mut tracks = vec![video];
            tracks.extend(audio);
            SynthFile {
                scale: 1_000_000,
                tracks,
                ..Default::default()
            }
            .to_bytes(&packets)
        }

        #[test]
        fn a_truehd_tracks_core_is_left_out_of_the_title_and_later_tracks_move_up() {
            let mut disc = truehd_disc();
            disc.tracks.push(DiscTrack {
                kind: DiscTrackKind::Subtitle,
                pid: 0x1200,
                coding_type: 0x90,
                codec_id: "S_HDMV/PGS".into(),
                language: None,
            });
            disc.items[0]
                .tracks
                .push(RemuxTrack::Copy { stream_id: 0x1200 });
            let plan = append_plan(&disc).expect("plan");
            assert_eq!(plan.items[0].tracks, vec![Some(1), Some(2), Some(4)]);
            assert_eq!(plan.tracks.len(), 3);
        }

        #[tokio::test]
        async fn a_truehd_piece_with_its_core_after_it_is_added_without_the_core() {
            let dir = scratch("disc-truehd");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let disc = truehd_disc();
            let path = write_piece(
                &dir,
                0,
                &piece_with(vec![SynthTrack::truehd(2, 2), SynthTrack::ac3(3, 3)]),
            );
            let appended = MatroskaJoinAssembler
                .append_disc(request(&dir, &disc, 0, Some(path)), JoinProgress::new(0, 0))
                .await
                .expect("appended");
            assert!(
                matches!(appended, DiscAppended::Finished(_)),
                "{appended:?}"
            );
            let title = std::fs::read(dir.join("title.mkv")).unwrap();
            let packets = scryer_transcode_link::join::synth::read_packets(&title).unwrap();
            assert!(packets.iter().all(|packet| packet.track <= 2), "no core");
            assert!(packets.iter().any(|packet| packet.track == 2));
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[tokio::test]
        async fn a_truehd_piece_without_its_core_or_with_another_after_it_is_refused() {
            let dir = scratch("disc-truehd-core");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let disc = truehd_disc();
            for (name, audio, track) in [
                ("no core", vec![SynthTrack::truehd(2, 2)], None),
                (
                    "not an AC-3 core",
                    vec![SynthTrack::truehd(2, 2), SynthTrack::opus(3, 3)],
                    Some(3),
                ),
                (
                    "core first",
                    vec![SynthTrack::ac3(2, 2), SynthTrack::truehd(3, 3)],
                    Some(2),
                ),
            ] {
                let path = write_piece(&dir, 0, &piece_with(audio));
                let failure = MatroskaJoinAssembler
                    .append_disc(request(&dir, &disc, 0, Some(path)), JoinProgress::new(0, 0))
                    .await
                    .expect_err(name);
                assert_eq!(failure.fault, DiscAppendFault::Tracks, "{name}");
                assert_eq!(failure.track, track, "{name}");
            }
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[test]
        fn an_unknown_connection_condition_is_refused_before_anything_is_written() {
            let mut disc = disc(2);
            disc.items[1].connection = 3;
            let failure = append_plan(&disc).expect_err("condition 3");
            assert_eq!(
                failure.code.as_ref().map(StoredReason::code),
                Some(JoinReason::AppendPlanInvalid.code())
            );
        }

        /// A one-item HEVC title of video and AC-3 whose copy also reads a
        /// Dolby Vision enhancement layer on 0x1015, last.
        fn dolby_vision_disc() -> DiscRemux {
            let mut disc = disc(1);
            disc.tracks[0].codec_id = DOLBY_VISION_LAYER_CODEC_ID.into();
            disc.items[0]
                .tracks
                .push(RemuxTrack::Copy { stream_id: 0x1015 });
            disc.dolby_vision_layer = Some(0x1015);
            disc
        }

        /// NAL units as a length-prefixed sample with 4-byte lengths.
        fn sample(nals: &[&[u8]], t: i64) -> Vec<u8> {
            let nals: Vec<Vec<u8>> = nals
                .iter()
                .map(|header| [*header, &t.to_be_bytes()[..]].concat())
                .collect();
            scryer_transcode_link::join::synth::length_prefixed(&nals, 4)
        }

        /// Item 0's piece: the base layer (track 1), AC-3 (track 2) and,
        /// as the copy writes it last, the enhancement layer (track 3),
        /// without its frame at `missing` when one is named.
        fn dolby_vision_piece(missing: Option<i64>) -> Vec<u8> {
            const AUD: &[u8] = &[0x46, 0x01];
            let (in_ms, out_ms) = ITEMS[0];
            let mut packets = Vec::new();
            let mut t = in_ms - 4 * FRAME;
            while t < out_ms + 4 * FRAME {
                let key = (t - in_ms).rem_euclid(12 * FRAME) == 0;
                // A slice in each layer; the enhancement layer also carries
                // its RPU (NAL type 62).
                packets.push(SynthPacket::simple(
                    1,
                    t,
                    key,
                    sample(&[AUD, &[0x02, 0x01, 0xB1]], t),
                ));
                if missing != Some(t) {
                    packets.push(SynthPacket::simple(
                        3,
                        t,
                        key,
                        sample(&[AUD, &[0x02, 0x01, 0xE1], &[0x7C, 0x01, 0x19]], t),
                    ));
                }
                t += FRAME;
            }
            packets.extend(
                (0..)
                    .map(|n| in_ms - 3 * AFRAME + n * AFRAME)
                    .take_while(|t| *t < out_ms + 3 * AFRAME)
                    .map(|t| SynthPacket::simple(2, t, true, packet_bytes(2, t as u64, 12))),
            );
            packets.sort_by_key(|packet| (packet.ts, packet.track));
            let mut base = SynthTrack::hevc(1, 1, 4, (3840, 2160), 153);
            base.default_duration_ns = Some(FRAME as u64 * 1_000_000);
            let mut layer = SynthTrack::hevc(3, 3, 4, (1920, 1080), 90);
            layer.default_duration_ns = Some(FRAME as u64 * 1_000_000);
            SynthFile {
                scale: 1_000_000,
                tracks: vec![base, SynthTrack::ac3(2, 2), layer],
                ..Default::default()
            }
            .to_bytes(&packets)
        }

        #[test]
        fn a_dolby_vision_titles_layer_is_merged_into_its_video_track() {
            // A title without the layer is appended as before.
            assert_eq!(dolby_vision_layers(&disc(2)).expect("none"), None);
            let disc = dolby_vision_disc();
            // The title's tracks keep their places; the layer is not one.
            let plan = append_plan(&disc).expect("plan");
            assert_eq!(plan.items[0].tracks, vec![Some(1), Some(2)]);
            assert_eq!(plan.tracks.len(), 2);
            assert_eq!(
                dolby_vision_layers(&disc).expect("layers"),
                Some(DolbyVisionLayers {
                    track: 0,
                    enhancement_layer: vec![3],
                })
            );
        }

        #[tokio::test]
        async fn a_dolby_vision_piece_is_appended_as_one_dual_layer_track() {
            let dir = scratch("disc-dolby-vision");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let disc = dolby_vision_disc();
            let bytes = dolby_vision_piece(None);
            let path = write_piece(&dir, 0, &bytes);
            let appended = MatroskaJoinAssembler
                .append_disc(
                    request(&dir, &disc, 0, Some(path.clone())),
                    JoinProgress::new(0, 0),
                )
                .await
                .expect("appended");
            assert!(
                matches!(appended, DiscAppended::Finished(_)),
                "{appended:?}"
            );
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "the piece is read");
            let title = std::fs::read(dir.join("title.mkv")).unwrap();
            let packets = scryer_transcode_link::join::synth::read_packets(&title).unwrap();
            assert!(
                packets.iter().all(|packet| packet.track <= 2),
                "no layer track"
            );
            let video: Vec<_> = packets.iter().filter(|packet| packet.track == 1).collect();
            assert!(!video.is_empty());
            // Every frame carries the layer's slice wrapped as NAL type 63.
            assert!(
                video
                    .iter()
                    .all(|packet| packet.data.windows(3).any(|w| w == [0x7E, 0x01, 0x02])),
                "each frame carries its enhancement layer"
            );
            let has = |needle: &[u8]| title.windows(needle.len()).any(|w| w == needle);
            assert!(has(b"Dolby Vision configuration"), "dvcC mapping");
            assert!(has(&0x6876_6345u32.to_be_bytes()), "hvcE mapping");
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[tokio::test]
        async fn a_dolby_vision_piece_whose_layers_do_not_pair_ends_as_a_layer_fault() {
            let dir = scratch("disc-dolby-vision-unpaired");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let disc = dolby_vision_disc();
            let (in_ms, _) = ITEMS[0];
            let path = write_piece(&dir, 0, &dolby_vision_piece(Some(in_ms + 5 * FRAME)));
            let failure = MatroskaJoinAssembler
                .append_disc(request(&dir, &disc, 0, Some(path)), JoinProgress::new(0, 0))
                .await
                .expect_err("a kept frame has no layer");
            assert_eq!(failure.fault, DiscAppendFault::DolbyVision, "{failure:?}");
            assert_eq!(
                failure.code.as_ref().map(StoredReason::code),
                Some(JoinReason::AppendDvLayerMismatch.code())
            );
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[tokio::test]
        async fn a_dolby_vision_piece_without_its_layer_track_is_refused() {
            let dir = scratch("disc-dolby-vision-missing");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let disc = dolby_vision_disc();
            // The base layer and audio only, as a copy that lost the layer.
            let path = write_piece(&dir, 0, &piece(0, ac3(0)));
            let failure = MatroskaJoinAssembler
                .append_disc(request(&dir, &disc, 0, Some(path)), JoinProgress::new(0, 0))
                .await
                .expect_err("no layer track");
            assert_eq!(failure.fault, DiscAppendFault::Tracks);
            assert_eq!(
                failure.code.as_ref().map(StoredReason::code),
                Some(JoinReason::AppendTrackMismatch.code())
            );
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }
}
