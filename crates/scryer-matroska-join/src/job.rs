//! The typed job description: inputs, the per-track ledger, and limits.

use std::io::{self, Cursor, Read, Seek, Write};

/// Something the join can read from the start, as often as it needs. The
/// join opens each input at most three times: once for its header, once to
/// stream its blocks, and once more to copy attachments from the input that
/// carries them.
///
/// The crate reads no files itself: a caller with files on disk supplies a
/// source that opens them the way it reaches its disk.
pub trait InputSource {
    fn open(&self) -> io::Result<Box<dyn Read + '_>>;
}

impl InputSource for [u8] {
    fn open(&self) -> io::Result<Box<dyn Read + '_>> {
        Ok(Box::new(Cursor::new(self)))
    }
}

impl InputSource for Vec<u8> {
    fn open(&self) -> io::Result<Box<dyn Read + '_>> {
        self.as_slice().open()
    }
}

impl<T: InputSource + ?Sized> InputSource for &T {
    fn open(&self) -> io::Result<Box<dyn Read + '_>> {
        (**self).open()
    }
}

/// Where one track of one side piece starts and ends. Counts are of blocks
/// of that track in the piece, in the piece's order.
///
/// A piece keeps blocks `skip_packets .. skip_packets + keep_packets` of the
/// track (`keep_packets: None`: every block after the skip, to the end of
/// the piece). A run that was killed leaves a piece whose tail is cut
/// mid-element; that is accepted only after every track of the piece has
/// reached a finite `keep_packets`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackContinuation {
    /// The track number in the side piece.
    pub track: u64,
    /// Blocks at the head of the piece that an earlier piece already
    /// delivered (overlap) or that are encoder pre-roll; dropped.
    pub skip_packets: u64,
    /// Blocks kept after the skip; `None` keeps all that follow.
    pub keep_packets: Option<u64>,
    /// The container timestamp (in the inputs' timestamp scale) the first
    /// kept block must carry, as the checkpoint recorded it. `None` skips
    /// this check; the ordering checks still run.
    pub resume_timestamp: Option<i64>,
    /// After `skip_packets`, the blocks before this one are dropped as
    /// well: the track starts at the first block that meets it. `None`
    /// starts right after the skip.
    pub start: Option<Boundary>,
    /// The first block that meets this, and every block after it, is not
    /// kept: the track ends just before it. A killed run's piece whose
    /// track ends at [`Boundary::From`] may be cut before that block.
    /// `None` ends where `keep_packets` says.
    pub end: Option<Boundary>,
}

impl TrackContinuation {
    /// Every block of `track`, from the start of the piece to its end.
    pub fn whole(track: u64) -> Self {
        Self {
            track,
            skip_packets: 0,
            keep_packets: None,
            resume_timestamp: None,
            start: None,
            end: None,
        }
    }
}

/// A block of one track of a side piece, found by what it is rather than
/// by its place in the count: a piece made by a restart holds the same
/// blocks of the source as the piece it continues, at the same timestamps,
/// whatever came before them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boundary {
    /// The first key block with this timestamp.
    KeyAt(i64),
    /// The first block with this timestamp or a later one.
    From(i64),
}

impl Boundary {
    pub(crate) fn met_by(self, ts: i64, key: bool) -> bool {
        match self {
            Boundary::KeyAt(t) => key && ts == t,
            Boundary::From(t) => ts >= t,
        }
    }
}

/// One piece of the side stream and its ledger entry for every track.
#[derive(Debug, Clone)]
pub struct SidePiece<S> {
    pub source: S,
    /// One entry per track of the piece, in any order.
    pub tracks: Vec<TrackContinuation>,
}

/// Bounds on what the join reads and holds. Every one is checked before the
/// corresponding allocation or loop.
///
/// The defaults sit far above any real file (a 12-hour, 120 fps segment is
/// 5.2M frames; a 40-track file is a third of the track limit) and bound
/// memory: at the defaults the frame timestamps of one segment take at most
/// 64 MiB, the cue entries and the Cues element built from them about
/// 128 MiB, and each open side piece its read buffer, its Tracks and one
/// staged block. At most one side piece per side track is open at a time, so
/// the side pieces' share is the number of side tracks times that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinLimits {
    /// Largest Info, Tracks, Chapters or Tags element held in memory.
    pub max_header_element_bytes: u64,
    /// Largest SimpleBlock or BlockGroup.
    pub max_block_bytes: u64,
    /// Most tracks in one input, and in the output.
    pub max_tracks: usize,
    /// Most video segments.
    pub max_segments: usize,
    /// Most side pieces in a job.
    pub max_side_pieces: usize,
    /// Most frames in one video segment (their timestamps are held while
    /// the segment is checked).
    pub max_frames_per_segment: usize,
    /// Most cue points written; past it, later key frames get no cue.
    pub max_cue_points: usize,
}

impl Default for JoinLimits {
    fn default() -> Self {
        Self {
            max_header_element_bytes: 16 << 20,
            max_block_bytes: 64 << 20,
            max_tracks: 128,
            max_segments: 1 << 20,
            max_side_pieces: 256,
            max_frames_per_segment: 1 << 23,
            max_cue_points: 1 << 20,
        }
    }
}

/// A Matroska file whose header the join reads for the chapters and
/// attachments a job with no side piece would otherwise lose: the source of
/// a pass that encodes the video and nothing else. Only its header is read
/// (up to its first cluster), and its attachments are copied from there.
#[derive(Debug, Clone)]
pub struct MetadataInput<S> {
    pub source: S,
    /// The job expects attachments: an input with none before its first
    /// cluster refuses the join instead of joining without them.
    pub attachments: bool,
}

/// A file the appender writes and, on a resume, reads back, shortens and
/// syncs: its output and its progress record. Both are working files the
/// caller creates in a directory it owns; the appender never creates,
/// moves or deletes a file, and shortens only these two, only on a resume
/// and only back to what the record says was appended.
pub trait WorkingFile: Read + Write + Seek {
    /// Shortens (or extends) the file to `len` bytes.
    fn set_len(&mut self, len: u64) -> io::Result<()>;
    /// Makes what was written durable.
    fn sync(&mut self) -> io::Result<()>;
}

impl WorkingFile for std::fs::File {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        std::fs::File::set_len(self, len)
    }
    fn sync(&mut self) -> io::Result<()> {
        self.sync_all()
    }
}

impl WorkingFile for Cursor<Vec<u8>> {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        let len = usize::try_from(len).map_err(|_| io::Error::from(io::ErrorKind::OutOfMemory))?;
        self.get_mut().resize(len, 0);
        Ok(())
    }
    fn sync(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<T: WorkingFile + ?Sized> WorkingFile for &mut T {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        (**self).set_len(len)
    }
    fn sync(&mut self) -> io::Result<()> {
        (**self).sync()
    }
}

/// A time on a Blu-ray playlist's 45 kHz clock, as MPLS states in-times,
/// out-times and marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ticks45k(pub u64);

/// How a play item connects to the one before it (MPLS connection
/// condition).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    /// Condition 1: not seamless.
    Cut,
    /// Condition 5: seamless, with a clean break.
    Seamless5,
    /// Condition 6: seamless, the stream continues.
    Seamless6,
}

impl Connection {
    /// The connection for an MPLS connection condition; `None` for a value
    /// the format does not define for a play item.
    pub fn from_condition(cc: u8) -> Option<Self> {
        match cc {
            1 => Some(Self::Cut),
            5 => Some(Self::Seamless5),
            6 => Some(Self::Seamless6),
            _ => None,
        }
    }

    pub fn is_seamless(self) -> bool {
        !matches!(self, Self::Cut)
    }

    pub(crate) fn code(self) -> u64 {
        match self {
            Self::Cut => 1,
            Self::Seamless5 => 5,
            Self::Seamless6 => 6,
        }
    }
}

/// One play item: the piece's window on its clip's clock and how its
/// tracks map to the output's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayItem {
    /// The item's in-time on its clip's clock: the copy pass keeps the
    /// clip's timestamps, so this is the piece's own timeline.
    pub in_time: Ticks45k,
    /// The item's out-time on the same clock; after `in_time`.
    pub out_time: Ticks45k,
    /// How the item connects to the one before it; ignored for the first.
    pub connection: Connection,
    /// Per output track, in output order: the piece's TrackNumber that
    /// carries it, or `None` when the piece does not carry the track (a
    /// DVD title's stream that has no packet in this item). A track gets
    /// no frames, no seam check and no end check for an item that does not
    /// carry it, and starts afresh at the next item that does.
    pub tracks: Vec<Option<u64>>,
}

/// One output track: what the piece does not state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputTrack {
    /// ISO 639-2 language code (written as the track's Language).
    pub language: String,
    /// The track's CodecPrivate, written in place of the pieces' own; `None`
    /// keeps the first piece's. A DVD's VobSub tracks carry their palette
    /// here, which a copy pass cannot write.
    pub codec_private: Option<Vec<u8>>,
}

/// A chapter mark on the title's timeline (zero at the first item's
/// in-time).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterMark {
    pub at: Ticks45k,
    /// The chapter's display string; `None` writes "Chapter NN".
    pub name: Option<String>,
}

/// What a seam may leave between two play items beyond what the trim
/// rules already bound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeamTolerance {
    /// The largest gap a video or audio track may leave at a non-seamless
    /// connection (condition 1) and at the start of the title, where a
    /// player resets its decoders and the disc need not carry continuous
    /// streams. Seamless connections accept less than half a video frame
    /// either way, and an audio gap under one audio frame.
    pub cut_max_gap_ns: u64,
    /// How far short of the title's end an audio track may stop. The end
    /// of a title is a cut: a disc need not carry every audio stream to
    /// the last frame of video. Measured on real discs, a UHD disc's DTS
    /// tracks stop 1.33 s before its title's end; past this, audio was
    /// lost.
    pub end_max_short_ns: u64,
}

impl Default for SeamTolerance {
    fn default() -> Self {
        Self {
            cut_max_gap_ns: 1_000_000_000,
            end_max_short_ns: 2_000_000_000,
        }
    }
}

/// A title to append from per-play-item pieces: one Matroska file per
/// item, each the output of a copy pass over that item's bytes with the
/// clip's timestamps kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendPlan {
    pub items: Vec<PlayItem>,
    /// The output tracks in output order.
    pub tracks: Vec<OutputTrack>,
    /// Chapters on the title's timeline, strictly increasing, each before
    /// the title's end. Written as one edition.
    pub chapters: Vec<ChapterMark>,
    /// The output track index (into `tracks`) of the forced subtitle track.
    pub forced_subtitle: Option<usize>,
    /// The Segment title.
    pub title: Option<String>,
    pub tolerance: SeamTolerance,
    pub limits: JoinLimits,
}

/// A Dolby Vision profile 7 title whose pieces carry the base layer and
/// the enhancement layer as two HEVC tracks. The appender writes them as
/// one track: the output video track `track` takes its base layer from the
/// piece track [`PlayItem::tracks`] maps to it, and its enhancement layer
/// (with the RPU) from `enhancement_layer[k]` of play item `k`. The two
/// tracks' blocks pair by timestamp, one to one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DolbyVisionLayers {
    /// The output track index (into [`AppendPlan::tracks`]) of the video
    /// track.
    pub track: usize,
    /// Per play item, in plan order: the piece's TrackNumber of the
    /// enhancement layer. Not mapped to an output track of its own.
    pub enhancement_layer: Vec<u64>,
}

/// A join: the video segments in order and the side pieces in order.
#[derive(Debug, Clone)]
pub struct JoinJob<S> {
    /// Closed Matroska files, each with exactly one video track. May be
    /// empty when the side stream carries every track.
    pub segments: Vec<S>,
    /// The side stream's pieces, each continuing the previous one per its ledger.
    pub side: Vec<SidePiece<S>>,
    /// Read only when there is no side piece: the chapters and attachments
    /// the segments do not carry come from here.
    pub metadata: Option<MetadataInput<S>>,
    /// The source video's display turn in degrees, counter-clockwise, as
    /// its display matrix states it; `None` when none is known. When set,
    /// the joined video track carries it: a segment that states the same
    /// turn is copied as it is, one that states none gets the Projection
    /// FFmpeg writes, and one that states another pose is refused. When
    /// `None`, the segments' entries are copied as they are.
    pub video_turn: Option<f64>,
    pub limits: JoinLimits,
}
