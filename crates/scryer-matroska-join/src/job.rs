//! The typed job description: inputs, the per-track ledger, and limits.

use std::fs::File;
use std::io::{self, BufReader, Cursor, Read};
use std::path::{Path, PathBuf};

/// Something the join can read from the start, as often as it needs. The
/// join opens each input at most three times: once for its header, once to
/// stream its blocks, and once more to copy attachments from the input that
/// carries them.
pub trait InputSource {
    fn open(&self) -> io::Result<Box<dyn Read + '_>>;
}

const FILE_BUFFER: usize = 128 * 1024;

impl InputSource for Path {
    fn open(&self) -> io::Result<Box<dyn Read + '_>> {
        Ok(Box::new(BufReader::with_capacity(
            FILE_BUFFER,
            File::open(self)?,
        )))
    }
}

impl InputSource for PathBuf {
    fn open(&self) -> io::Result<Box<dyn Read + '_>> {
        self.as_path().open()
    }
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
    pub limits: JoinLimits,
}
