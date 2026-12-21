//! A source digest fed the bytes a caller already serves.
//!
//! [`SourceTap`] produces the [`SourceDigests`] that `digest_source`
//! produces, without reading anything itself: the caller feeds it the
//! source's bytes by offset as it serves them to someone else, in whatever
//! units it serves them. The tap takes what it needs in file order:
//!
//! - bytes behind what it needs next are ignored;
//! - bytes ahead of it are held, within [`TapOptions::hold_bytes`], until the
//!   gap before them is fed; past that bound they are dropped, and
//!   [`SourceTap::need`] names the range the caller must supply again;
//! - [`SourceTap::need`] only names bytes already fed: dropped from the
//!   hold, behind the reader (an MP4 movie box after its media), or fed
//!   before a resume. A resume reads again the frames of each track's open
//!   leaf and, for Matroska, the bytes after the reader's last checkpoint
//!   (at most [`TapOptions::checkpoint_every`]).
//!
//! A Matroska source is read by the join's own streaming reader on a thread
//! fed through a bounded pipe; an MP4 or QuickTime source by mediaprobe's
//! [`PacketPush`], whose samples are digested as the frames FFmpeg's
//! Matroska muxer writes for them on a stream copy (see [`SourceTap::mp4`]).
//!
//! [`SourceTap::checkpoint`] serialises the digest at each track's last
//! 64-packet leaf boundary, with the source offsets of the frames since.
//! [`SourceTap::resume`] goes on from it: it first needs those frames and
//! (for MP4) the index boxes, then the bytes from where the checkpoint was
//! taken.
//!
//! Memory: the hold bound, the pipe (at most `PIPE_CHUNKS` pieces of at
//! most `PIPE_PIECE` bytes), what `digest_source` holds for the
//! same source, and for MP4 the sample index (bounded by mediaprobe's
//! [`PacketOptions`]) and one packet.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read};
use std::ops::Range;
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use mediaprobe::{PacketData, PacketIndex, PacketOptions, PacketPush, PacketStream, PushEvent};

use crate::digest::{
    Boundary, DecodeFailure, Digests, LEAF_PACKETS, MAX_STACK, MAX_UNTIMED, MAX_WINDOWS, OpenFrame,
    TrackSnap, Tree, UndecodableFrame,
};
use crate::error::{InputRef, JoinError};
use crate::job::JoinLimits;
use crate::reader::{MkvReader, ReaderState, TrackEntry};
use crate::verify::{SourceDigests, SourceTrack, codec};

/// Stable codes for tap refusals other than the walk's own ([`TapError::Source`]
/// carries a [`JoinError`] and its `TRANSCODE_JOIN_` code).
pub mod tap_reasons {
    /// The tap was finished before it had every byte it needs.
    pub const TRANSCODE_TAP_SOURCE_INCOMPLETE: &str = "TRANSCODE_TAP_SOURCE_INCOMPLETE";
    /// mediaprobe's packet reader refused the MP4 source; its own
    /// `PACKETS_` code is carried beside this one.
    pub const TRANSCODE_TAP_MP4_REFUSED: &str = "TRANSCODE_TAP_MP4_REFUSED";
    /// An MP4 track's edit list is not one the tap applies as FFmpeg's
    /// demuxer does: anything but none or a single edit at normal rate.
    pub const TRANSCODE_TAP_EDIT_LIST_UNSUPPORTED: &str = "TRANSCODE_TAP_EDIT_LIST_UNSUPPORTED";
    /// The checkpoint was not written by this tap for this source, or is
    /// damaged.
    pub const TRANSCODE_TAP_CHECKPOINT_INVALID: &str = "TRANSCODE_TAP_CHECKPOINT_INVALID";
    /// The tap's reading thread could not start, or stopped without a
    /// result.
    pub const TRANSCODE_TAP_THREAD_FAILED: &str = "TRANSCODE_TAP_THREAD_FAILED";

    /// Every reason code.
    pub const ALL: &[&str] = &[
        TRANSCODE_TAP_SOURCE_INCOMPLETE,
        TRANSCODE_TAP_MP4_REFUSED,
        TRANSCODE_TAP_EDIT_LIST_UNSUPPORTED,
        TRANSCODE_TAP_CHECKPOINT_INVALID,
        TRANSCODE_TAP_THREAD_FAILED,
    ];
}

use tap_reasons::*;

/// Why the tap stopped. Once returned, every later call returns it again.
#[derive(Debug, Clone, PartialEq)]
pub enum TapError {
    /// The Matroska source is refused as `digest_source` refuses
    /// it.
    Source(JoinError),
    /// mediaprobe's packet reader refused the MP4 source.
    Mp4 {
        /// mediaprobe's reason code (`PACKETS_...`).
        code: &'static str,
        detail: String,
    },
    /// The MP4 track's edit list is not applied by the tap.
    EditListUnsupported {
        track: u64,
    },
    CheckpointInvalid,
    /// Finished short: `need` is the first range still needed (`None` when
    /// the next byte needed has not been served yet).
    Incomplete {
        wanted: u64,
        need: Option<Range<u64>>,
    },
    ThreadFailed,
}

impl TapError {
    /// The stable reason code.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Source(e) => e.reason(),
            Self::Mp4 { .. } => TRANSCODE_TAP_MP4_REFUSED,
            Self::EditListUnsupported { .. } => TRANSCODE_TAP_EDIT_LIST_UNSUPPORTED,
            Self::CheckpointInvalid => TRANSCODE_TAP_CHECKPOINT_INVALID,
            Self::Incomplete { .. } => TRANSCODE_TAP_SOURCE_INCOMPLETE,
            Self::ThreadFailed => TRANSCODE_TAP_THREAD_FAILED,
        }
    }
}

impl fmt::Display for TapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(e) => write!(f, "{e}"),
            Self::Mp4 { code, detail } => write!(f, "the MP4 source is refused ({code}): {detail}"),
            Self::EditListUnsupported { track } => {
                write!(
                    f,
                    "MP4 track {track} has an edit list the tap does not apply"
                )
            }
            Self::CheckpointInvalid => write!(f, "the checkpoint is not valid for this source"),
            Self::Incomplete { wanted, .. } => {
                write!(f, "the source ended before byte {wanted} was fed")
            }
            Self::ThreadFailed => write!(f, "the tap's reading thread failed"),
        }
    }
}

impl std::error::Error for TapError {}

/// Bounds for a [`SourceTap`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TapOptions {
    /// Bytes fed ahead of what the tap needs that it holds; 64 MiB.
    pub hold_bytes: u64,
    /// Source bytes between two checkpoints of a Matroska source; 256 MiB.
    /// An MP4 checkpoint is taken when asked for.
    pub checkpoint_every: u64,
}

impl Default for TapOptions {
    fn default() -> Self {
        Self {
            hold_bytes: 64 << 20,
            checkpoint_every: 256 << 20,
        }
    }
}

/// What the tap was fed and did with it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TapStats {
    /// Bytes passed to [`SourceTap::feed`].
    pub fed: u64,
    /// Bytes the tap consumed (for MP4, bytes the reader stepped past
    /// count too).
    pub used: u64,
    /// Most bytes held at once.
    pub held_peak: u64,
    /// Bytes ahead of the tap it could not hold.
    pub dropped: u64,
}

/// Pieces in flight to the Matroska reading thread.
const PIPE_CHUNKS: usize = 8;
/// Largest piece sent to the Matroska reading thread.
const PIPE_PIECE: usize = 1 << 20;
/// Most separate ranges of fed bytes the tap tracks.
const MAX_SEEN_RANGES: usize = 4096;

/// A per-track digest of a source, fed the source's bytes.
pub struct SourceTap {
    length: u64,
    limits: JoinLimits,
    options: TapOptions,
    stage: Stage,
    hold: BTreeMap<u64, Vec<u8>>,
    held: u64,
    /// The byte ranges fed so far, start to end, merged.
    seen: BTreeMap<u64, u64>,
    stats: TapStats,
    failed: Option<TapError>,
}

enum Stage {
    /// Frames of open leaves (and MP4 index boxes) read again after a
    /// resume, before the rest.
    Gather(Box<Gather>),
    Mkv(MkvRun),
    Mp4(Box<Mp4Run>),
}

impl SourceTap {
    /// A tap over a Matroska source of `length` bytes digesting the tracks
    /// numbered in `tracks` (every track when empty), as
    /// `digest_source` does.
    pub fn matroska(
        length: u64,
        tracks: &[u64],
        limits: &JoinLimits,
        options: &TapOptions,
    ) -> Result<Self, TapError> {
        let start = MkvStart::Fresh {
            tracks: tracks.to_vec(),
        };
        let run = MkvRun::spawn(start, 0, length, limits, options)?;
        Ok(Self::with(length, limits, options, Stage::Mkv(run)))
    }

    /// A tap over an MP4 or QuickTime source of `length` bytes digesting
    /// the tracks whose ids are in `tracks` (every track when empty). The
    /// boxes before the movie box are walked as fed; a movie box at the end
    /// makes the tap need the media again (see [`SourceTap::need`]) unless
    /// it was held, or the movie box was fed before the media.
    ///
    /// A track's packets are digested as FFmpeg writes them into Matroska on
    /// a stream copy with `-copyts`: the sample's bytes as stored, its
    /// sync-sample flag (every sample of a track without a sync table), and
    /// its presentation time with the edit list applied as FFmpeg's demuxer
    /// applies it, in milliseconds rounded to nearest (halves away from
    /// zero), at TimestampScale 1,000,000. Payload transforms a muxer makes
    /// (ADTS, Annex B, `tx3g` text) are not applied.
    pub fn mp4(length: u64, tracks: &[u64], limits: &JoinLimits, options: &TapOptions) -> Self {
        let push = PacketPush::mp4(length, &packet_options(limits));
        let run = Mp4Run::new(push, tracks.to_vec(), None, 0);
        Self::with(length, limits, options, Stage::Mp4(Box::new(run)))
    }

    /// As [`SourceTap::mp4`], with the `ftyp` and `moov` boxes already in
    /// hand: the first bytes needed are the first packet's.
    pub fn mp4_with_index(
        length: u64,
        index_boxes: Vec<u8>,
        tracks: &[u64],
        limits: &JoinLimits,
        options: &TapOptions,
    ) -> Result<Self, TapError> {
        let sum = *blake3::hash(&index_boxes).as_bytes();
        let index =
            PacketIndex::from_mp4_boxes(index_boxes, &packet_options(limits)).map_err(mp4_error)?;
        let push = PacketPush::from_index(length, index).map_err(mp4_error)?;
        let mut run = Mp4Run::new(push, tracks.to_vec(), None, 0);
        run.index_sum = Some(sum);
        Ok(Self::with(
            length,
            limits,
            options,
            Stage::Mp4(Box::new(run)),
        ))
    }

    /// Goes on from a [`SourceTap::checkpoint`] of a source of `length`
    /// bytes. The bytes fed before the checkpoint without a gap from the
    /// start count as fed: what the tap needs again among them it asks for
    /// with [`SourceTap::need`].
    ///
    /// # Errors
    ///
    /// [`TapError::CheckpointInvalid`] for a checkpoint that does not decode,
    /// is of another length, or was taken from
    /// [`SourceTap::mp4_with_index`] (see [`SourceTap::resume_mp4_with_index`]).
    pub fn resume(
        checkpoint: &[u8],
        length: u64,
        limits: &JoinLimits,
        options: &TapOptions,
    ) -> Result<Self, TapError> {
        Self::resume_from(checkpoint, length, None, limits, options)
    }

    /// As [`SourceTap::resume`], for a checkpoint of a tap made with
    /// [`SourceTap::mp4_with_index`], given the same index boxes again.
    ///
    /// # Errors
    ///
    /// As [`SourceTap::resume`]; also when the index boxes differ.
    pub fn resume_mp4_with_index(
        checkpoint: &[u8],
        length: u64,
        index_boxes: Vec<u8>,
        limits: &JoinLimits,
        options: &TapOptions,
    ) -> Result<Self, TapError> {
        Self::resume_from(checkpoint, length, Some(index_boxes), limits, options)
    }

    fn resume_from(
        checkpoint: &[u8],
        length: u64,
        index: Option<Vec<u8>>,
        limits: &JoinLimits,
        options: &TapOptions,
    ) -> Result<Self, TapError> {
        let (cp, served) =
            Checkpoint::decode(checkpoint, limits).ok_or(TapError::CheckpointInvalid)?;
        if cp.length != length || served.iter().any(|r| r.end > length) {
            return Err(TapError::CheckpointInvalid);
        }
        let gather = Gather::new(cp, index, limits)?;
        let mut tap = Self::with(length, limits, options, Stage::Gather(Box::new(gather)));
        for r in served {
            tap.mark(r.start, r.end);
        }
        tap.settle()?;
        Ok(tap)
    }

    fn with(length: u64, limits: &JoinLimits, options: &TapOptions, stage: Stage) -> Self {
        Self {
            length,
            limits: limits.clone(),
            options: options.clone(),
            stage,
            hold: BTreeMap::new(),
            held: 0,
            seen: BTreeMap::new(),
            stats: TapStats::default(),
            failed: None,
        }
    }

    /// The next source offset the tap needs; `None` once it needs nothing
    /// more (it is done, or has failed).
    pub fn wanted(&self) -> Option<u64> {
        if self.failed.is_some() {
            return None;
        }
        match &self.stage {
            Stage::Gather(g) => Some(g.want()),
            Stage::Mkv(m) => m.want(),
            Stage::Mp4(m) => m.push.wanted().map(|r| r.start),
        }
    }

    /// The lowest offset the tap may still need.
    fn floor(&self) -> u64 {
        match &self.stage {
            Stage::Gather(g) => g.want(),
            Stage::Mkv(m) => m.cursor,
            Stage::Mp4(m) => m.push.floor(),
        }
    }

    /// Bytes the caller must feed again for the tap to go on: the range
    /// from what it needs next to the end of the bytes fed around it (or
    /// the next bytes it holds), when what it needs was fed already and not
    /// kept. `None` while feeding on is enough, including when what it
    /// needs has not been fed yet.
    pub fn need(&self) -> Option<Range<u64>> {
        let w = self.wanted()?;
        let (_, &fed_end) = self.seen.range(..=w).next_back()?;
        if fed_end <= w {
            return None;
        }
        // A resume's gather asks only for the range it is reading.
        let fed_end = match &self.stage {
            Stage::Gather(g) => fed_end.min(g.want_end()),
            _ => fed_end,
        };
        let end = self
            .hold
            .range(w + 1..)
            .next()
            .map_or(fed_end, |(&k, _)| k.min(fed_end));
        Some(w..end)
    }

    pub fn stats(&self) -> TapStats {
        self.stats
    }

    /// Feeds `data`, the source's bytes from `offset`.
    ///
    /// # Errors
    ///
    /// The [`TapError`] that stopped the tap; every later call returns it
    /// again.
    pub fn feed(&mut self, offset: u64, data: &[u8]) -> Result<(), TapError> {
        if let Some(e) = &self.failed {
            return Err(e.clone());
        }
        self.stats.fed += data.len() as u64;
        let end = offset.saturating_add(data.len() as u64).min(self.length);
        let data = &data[..(end.saturating_sub(offset)) as usize];
        self.mark(offset, end);
        let r = self.offer(offset, data).and_then(|()| self.drain());
        if let Err(e) = &r {
            self.fail(e.clone());
        }
        r
    }

    fn fail(&mut self, e: TapError) {
        self.failed = Some(e);
        self.hold.clear();
        self.held = 0;
        if let Stage::Mkv(m) = &mut self.stage {
            m.tx = None;
        }
    }

    /// Hands the part of `data` the tap needs to it, and holds what it may
    /// need later.
    fn offer(&mut self, offset: u64, data: &[u8]) -> Result<(), TapError> {
        let end = offset + data.len() as u64;
        let mut last = None;
        while let Some(w) = self.wanted() {
            if w < offset || w >= end || last == Some(w) {
                break;
            }
            last = Some(w);
            self.deliver(w, &data[(w - offset) as usize..])?;
        }
        if self.wanted().is_none() {
            return Ok(());
        }
        let from = offset.max(self.floor());
        if from >= end {
            return Ok(());
        }
        let piece = &data[(from - offset) as usize..];
        let len = piece.len() as u64;
        if self.hold.get(&from).is_some_and(|h| h.len() as u64 >= len) {
            return Ok(());
        }
        if self.held + len > self.options.hold_bytes {
            self.stats.dropped += len;
            return Ok(());
        }
        if let Some(old) = self.hold.insert(from, piece.to_vec()) {
            self.held -= old.len() as u64;
        }
        self.held += len;
        self.stats.held_peak = self.stats.held_peak.max(self.held);
        Ok(())
    }

    /// Feeds held bytes the tap now needs, and drops those it never will.
    fn drain(&mut self) -> Result<(), TapError> {
        loop {
            let floor = self.floor();
            while let Some((&k, v)) = self.hold.first_key_value() {
                if k + v.len() as u64 > floor {
                    break;
                }
                self.held -= v.len() as u64;
                self.hold.pop_first();
            }
            let Some(w) = self.wanted() else {
                self.hold.clear();
                self.held = 0;
                return Ok(());
            };
            let hit = self
                .hold
                .range(..=w)
                .rev()
                .find(|(k, v)| *k + v.len() as u64 > w)
                .map(|(&k, _)| k);
            let Some(k) = hit else { return Ok(()) };
            let v = self.hold.remove(&k).unwrap_or_default();
            self.held -= v.len() as u64;
            self.offer(k, &v)?;
            if self.wanted() == Some(w) {
                return Ok(());
            }
        }
    }

    /// Hands `data`, which starts at the offset the tap needs next, to the
    /// stage.
    fn deliver(&mut self, at: u64, data: &[u8]) -> Result<(), TapError> {
        let before = self.wanted();
        match &mut self.stage {
            Stage::Gather(g) => {
                self.stats.used += g.take(data)?;
                self.settle()?;
            }
            Stage::Mkv(m) => {
                self.stats.used += m.take(data)?;
            }
            Stage::Mp4(m) => {
                m.feed(at, data)?;
            }
        }
        if let (Stage::Mp4(_), Some(b)) = (&self.stage, before) {
            // Bytes the MP4 reader consumed: up to where it wants next, or
            // all of them when it jumped back or finished.
            let len = data.len() as u64;
            let consumed = match (self.wanted(), &self.stage) {
                (Some(w), _) if w > b => (w - b).min(len),
                // Jumped back from the movie box: up to its end.
                (_, Stage::Mp4(m)) => m
                    .index_ranges
                    .iter()
                    .find(|r| r.contains(&b))
                    .map_or(len, |r| (r.end - b).min(len)),
                _ => len,
            };
            self.stats.used += consumed;
        }
        Ok(())
    }

    /// Moves on from a finished gather.
    fn settle(&mut self) -> Result<(), TapError> {
        let Stage::Gather(g) = &mut self.stage else {
            return Ok(());
        };
        if !g.complete() {
            return Ok(());
        }
        let Stage::Gather(g) = std::mem::replace(
            &mut self.stage,
            Stage::Mkv(MkvRun::finished(Err(TapError::ThreadFailed))),
        ) else {
            unreachable!()
        };
        self.stage = g.into_stage(self.length, &self.limits, &self.options)?;
        Ok(())
    }

    /// The digest at each track's last leaf boundary and the source offsets
    /// of the frames since, serialised; `None` before there is one (for
    /// Matroska, until [`TapOptions::checkpoint_every`] bytes are read), for
    /// a fragmented MP4, during a resume's gather, or after a failure.
    /// Taking an MP4 checkpoint waits for leaves being hashed.
    pub fn checkpoint(&mut self) -> Option<Vec<u8>> {
        if self.failed.is_some() {
            return None;
        }
        let served: Vec<Range<u64>> = self.seen.iter().map(|(&s, &e)| s..e).collect();
        match &mut self.stage {
            Stage::Gather(_) => None,
            Stage::Mkv(m) => m
                .checkpoint
                .lock()
                .ok()
                .and_then(|c| c.as_ref().map(|c| c.encode(&served))),
            Stage::Mp4(m) => m.checkpoint(self.length).map(|c| c.encode(&served)),
        }
    }

    /// Notes `a..b` as fed.
    fn mark(&mut self, mut a: u64, mut b: u64) {
        if a >= b {
            return;
        }
        // Ranges touching or overlapping a..b merge into it.
        if let Some((&s, &e)) = self.seen.range(..=a).next_back()
            && e >= a
        {
            a = s;
            b = b.max(e);
        }
        let inside: Vec<u64> = self.seen.range(a..=b).map(|(&s, _)| s).collect();
        for s in inside {
            if let Some(e) = self.seen.remove(&s) {
                b = b.max(e);
            }
        }
        self.seen.insert(a, b);
        // Past the bound, the two ranges with the smallest gap merge, as if
        // the gap was fed: the tap may then ask for bytes not yet served,
        // never fail to ask for bytes it lost.
        while self.seen.len() > MAX_SEEN_RANGES {
            let mut best: Option<(u64, u64)> = None;
            let mut prev: Option<u64> = None;
            for &s in self.seen.keys() {
                if let Some(p) = prev {
                    let gap = s - self.seen[&p];
                    if best.is_none_or(|(_, g)| gap < g) {
                        best = Some((p, gap));
                    }
                }
                prev = Some(s);
            }
            let Some((p, _)) = best else { break };
            let next = self.seen.range(p + 1..).next().map(|(&s, &e)| (s, e));
            if let Some((s, e)) = next {
                self.seen.remove(&s);
                self.seen.insert(p, e);
            }
        }
    }

    /// Says the caller has fed all it will, and returns the digests.
    ///
    /// # Errors
    ///
    /// [`TapError::Incomplete`] when bytes are still needed, or the error
    /// that stopped the tap.
    pub fn finish(mut self) -> Result<SourceDigests, TapError> {
        if let Some(e) = self.failed.take() {
            return Err(e);
        }
        let incomplete = |tap: &SourceTap, w: u64| TapError::Incomplete {
            wanted: w,
            need: tap.need(),
        };
        match std::mem::replace(
            &mut self.stage,
            Stage::Mkv(MkvRun::finished(Err(TapError::ThreadFailed))),
        ) {
            Stage::Gather(g) => Err(incomplete(&self, g.want())),
            Stage::Mkv(mut m) => {
                if let Some(w) = m.want() {
                    m.tx = None;
                    return Err(incomplete(&self, w));
                }
                m.result()
            }
            Stage::Mp4(mut m) => {
                let w = m.push.wanted().map(|r| r.start);
                let mut sink = |e: PushEvent<'_>| m.state.on_event(e);
                let done = m.push.finish(&mut sink);
                if let Some(e) = m.state.err.take() {
                    return Err(e);
                }
                match done {
                    Ok(()) => m.state.finish(),
                    Err(_) if w.is_some() => Err(incomplete(&self, w.unwrap_or(0))),
                    Err(e) => Err(mp4_error(e)),
                }
            }
        }
    }
}

pub(crate) fn packet_options(limits: &JoinLimits) -> PacketOptions {
    PacketOptions::new().with_max_packet_bytes(limits.max_block_bytes)
}

fn mp4_error(e: mediaprobe::PacketError) -> TapError {
    TapError::Mp4 {
        code: e.code(),
        detail: e.to_string(),
    }
}

// ---------------------------------------------------------------- Matroska

enum MkvStart {
    Fresh {
        tracks: Vec<u64>,
    },
    Resume {
        state: ReaderState,
        entries: Vec<TrackEntry>,
        digests: Box<Digests>,
    },
}

struct MkvRun {
    tx: Option<SyncSender<Vec<u8>>>,
    /// The next offset sent to the reading thread.
    cursor: u64,
    length: u64,
    handle: Option<JoinHandle<Result<SourceDigests, TapError>>>,
    result: Option<Result<SourceDigests, TapError>>,
    checkpoint: Arc<Mutex<Option<Checkpoint>>>,
}

impl MkvRun {
    fn finished(r: Result<SourceDigests, TapError>) -> Self {
        Self {
            tx: None,
            cursor: 0,
            length: 0,
            handle: None,
            result: Some(r),
            checkpoint: Arc::default(),
        }
    }

    fn spawn(
        start: MkvStart,
        cursor: u64,
        length: u64,
        limits: &JoinLimits,
        options: &TapOptions,
    ) -> Result<Self, TapError> {
        let (tx, rx) = mpsc::sync_channel(PIPE_CHUNKS);
        let checkpoint: Arc<Mutex<Option<Checkpoint>>> = Arc::default();
        let shared = checkpoint.clone();
        let (limits, every) = (limits.clone(), options.checkpoint_every.max(1));
        let handle = std::thread::Builder::new()
            .name("mkv-tap".into())
            .spawn(move || {
                let pipe = Pipe {
                    rx,
                    cur: vec![],
                    at: 0,
                };
                read_mkv(pipe, start, length, &limits, every, &shared)
            })
            .map_err(|_| TapError::ThreadFailed)?;
        Ok(Self {
            tx: Some(tx),
            cursor,
            length,
            handle: Some(handle),
            result: None,
            checkpoint,
        })
    }

    fn want(&self) -> Option<u64> {
        if self.result.is_some() || self.tx.is_none() {
            return None;
        }
        if self.handle.as_ref().is_some_and(|h| h.is_finished()) {
            return None;
        }
        Some(self.cursor)
    }

    /// Sends `data` (from the cursor) to the thread; the bytes taken.
    fn take(&mut self, data: &[u8]) -> Result<u64, TapError> {
        let n = (data.len() as u64).min(self.length - self.cursor) as usize;
        let mut sent = 0;
        for piece in data[..n].chunks(PIPE_PIECE) {
            let Some(tx) = &self.tx else { break };
            if tx.send(piece.to_vec()).is_err() {
                // The thread ended: at the end of its Segment, or refused.
                self.tx = None;
                self.reap();
                if let Some(Err(e)) = &self.result {
                    return Err(e.clone());
                }
                break;
            }
            sent += piece.len();
        }
        self.cursor += sent as u64;
        if self.cursor == self.length {
            self.tx = None;
        }
        Ok(sent as u64)
    }

    fn reap(&mut self) {
        if let Some(h) = self.handle.take() {
            self.result = Some(h.join().unwrap_or(Err(TapError::ThreadFailed)));
        }
    }

    fn result(mut self) -> Result<SourceDigests, TapError> {
        self.tx = None;
        self.reap();
        self.result.unwrap_or(Err(TapError::ThreadFailed))
    }
}

/// The reading end of the pipe: the pieces sent, as one stream; the end of
/// input once the sender is gone.
struct Pipe {
    rx: Receiver<Vec<u8>>,
    cur: Vec<u8>,
    at: usize,
}

impl Read for Pipe {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        while self.at == self.cur.len() {
            match self.rx.recv() {
                Ok(v) => {
                    self.cur = v;
                    self.at = 0;
                }
                Err(_) => return Ok(0),
            }
        }
        let n = buf.len().min(self.cur.len() - self.at);
        buf[..n].copy_from_slice(&self.cur[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

fn read_mkv(
    pipe: Pipe,
    start: MkvStart,
    length: u64,
    limits: &JoinLimits,
    every: u64,
    shared: &Mutex<Option<Checkpoint>>,
) -> Result<SourceDigests, TapError> {
    let input = InputRef::Source;
    let src = |e: crate::reader::RawErr| TapError::Source(e.with(input));
    let (mut r, entries, mut digests) = match start {
        MkvStart::Fresh { tracks } => {
            let r = MkvReader::open(pipe, limits).map_err(src)?;
            let entries: Vec<TrackEntry> = r
                .header
                .tracks
                .iter()
                .filter(|t| tracks.is_empty() || tracks.contains(&t.number))
                .cloned()
                .collect();
            let d = Digests::new(&entries, r.header.timestamp_scale, limits.max_block_bytes);
            (r, entries, Box::new(d.traced()))
        }
        MkvStart::Resume {
            state,
            entries,
            digests,
        } => (MkvReader::resume(pipe, limits, &state), entries, digests),
    };
    let scale = r.header.timestamp_scale;
    let mut last = r.state().pos;
    while let Some(b) = r.next_block().map_err(src)? {
        if let Some(i) = entries.iter().position(|e| e.number == b.track) {
            let at = b.ts as u64;
            digests
                .add_block_at(i, b, r.last_block_pos())
                .map_err(|what| TapError::Source(JoinError::Malformed { input, at, what }))?;
        }
        let state = r.state();
        if state.pos - last >= every {
            last = state.pos;
            let cp = Checkpoint {
                length,
                kind: Kind::Mkv {
                    state,
                    entries: entries.clone(),
                },
                snaps: digests.snapshot(),
            };
            if let Ok(mut slot) = shared.lock() {
                *slot = Some(cp);
            }
        }
    }
    Ok(SourceDigests {
        timestamp_scale: scale,
        tracks: entries
            .iter()
            .zip(digests.finish())
            .map(|(e, digest)| SourceTrack {
                number: e.number,
                kind: e.kind,
                codec_id: codec(e),
                digest,
            })
            .collect(),
    })
}

// ---------------------------------------------------------------- MP4

/// One chosen MP4 track.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Mp4Track {
    id: u64,
    kind: u64,
    codec: String,
    /// Set once the index is read.
    timescale: u32,
    shift: i64,
}

struct Mp4State {
    /// The ids asked for; empty for every track.
    want: Vec<u64>,
    tracks: Vec<Mp4Track>,
    digests: Option<Box<Digests>>,
    /// (track index, timestamp, key, offset, bytes so far) of the packet
    /// being handed on, for a chosen track.
    #[allow(clippy::type_complexity)]
    cur: Option<(usize, Option<i64>, bool, u64, Vec<u8>)>,
    /// Packets of every stream handed on whole.
    packets: u64,
    fragmented: bool,
    err: Option<TapError>,
}

struct Mp4Run {
    push: PacketPush,
    state: Mp4State,
    /// Where the index boxes are, once known.
    index_ranges: Vec<Range<u64>>,
    /// The BLAKE3 hash of index boxes handed over by the caller.
    index_sum: Option<[u8; 32]>,
}

const MS_SCALE: u64 = 1_000_000;

impl Mp4Run {
    fn new(
        push: PacketPush,
        want: Vec<u64>,
        resumed: Option<(Vec<Mp4Track>, Box<Digests>)>,
        packets: u64,
    ) -> Self {
        let mut state = Mp4State::new(want);
        state.packets = packets;
        if let Some((t, d)) = resumed {
            state.tracks = t;
            state.digests = Some(d);
        }
        Self {
            push,
            state,
            index_ranges: vec![],
            index_sum: None,
        }
    }

    fn feed(&mut self, at: u64, data: &[u8]) -> Result<(), TapError> {
        let state = &mut self.state;
        let r = self.push.feed(at, data, &mut |e| state.on_event(e));
        if let Some(e) = self.state.err.take() {
            return Err(e);
        }
        r.map_err(mp4_error)?;
        // The movie box comes in after the file type box; a resumed reader
        // names none and keeps the ranges it was given.
        let found = self.push.index_ranges();
        if found.len() > self.index_ranges.len() {
            self.index_ranges = found.to_vec();
        }
        Ok(())
    }

    fn checkpoint(&mut self, length: u64) -> Option<Checkpoint> {
        let digests = self.state.digests.as_mut()?;
        if self.state.fragmented || (self.index_ranges.is_empty() && self.index_sum.is_none()) {
            return None;
        }
        let cp = Checkpoint {
            length,
            kind: Kind::Mp4 {
                want: self.state.want.clone(),
                packets: self.state.packets,
                index_ranges: self.index_ranges.clone(),
                index_sum: self.index_sum,
                tracks: self
                    .state
                    .tracks
                    .iter()
                    .map(|t| (t.id, t.kind, t.codec.clone()))
                    .collect(),
            },
            snaps: digests.snapshot(),
        };
        Some(cp)
    }
}

fn mp4_kind(handler: &str) -> u64 {
    match handler {
        "vide" => 1,
        "soun" => 2,
        "sbtl" | "subt" | "text" | "clcp" => 17,
        _ => 0,
    }
}

/// `a * b / c`, rounded to nearest with halves away from zero, as FFmpeg's
/// `av_rescale_rnd` with `AV_ROUND_NEAR_INF`.
pub(crate) fn rescale(a: i128, b: i128, c: i128) -> Option<i64> {
    if c <= 0 {
        return None;
    }
    let half = c / 2;
    let v = if a < 0 {
        -((-a * b + half) / c)
    } else {
        (a * b + half) / c
    };
    i64::try_from(v).ok()
}

/// The shift FFmpeg's MP4 demuxer gives a track's timestamps for its edit
/// list, in the track's timescale: none without one, and the edit's start
/// taken off for a single edit at normal rate. `None` for any other list.
pub(crate) fn edit_shift(s: &PacketStream) -> Option<i64> {
    match s.edits.as_slice() {
        [] => Some(0),
        [e] if e.media_time >= 0 && e.rate == 0x10000 => Some(-e.media_time),
        _ => None,
    }
}

impl Mp4State {
    fn new(want: Vec<u64>) -> Self {
        Self {
            want,
            tracks: vec![],
            digests: None,
            cur: None,
            packets: 0,
            fragmented: false,
            err: None,
        }
    }

    fn on_event(&mut self, e: PushEvent<'_>) {
        if self.err.is_some() {
            return;
        }
        match e {
            PushEvent::Streams(streams) => self.on_streams(streams),
            PushEvent::Packet(p) => {
                let Some(i) = self
                    .tracks
                    .iter()
                    .position(|t| t.id == u64::from(p.stream_id))
                else {
                    return;
                };
                let t = &self.tracks[i];
                let ts = rescale(
                    i128::from(p.pts) + i128::from(t.shift),
                    1000,
                    i128::from(t.timescale),
                );
                let PacketData::Range { offset, size } = p.data.clone() else {
                    return;
                };
                self.cur = Some((i, ts, p.key, offset, Vec::with_capacity(size as usize)));
            }
            PushEvent::Payload(b) => {
                if let Some(c) = &mut self.cur {
                    c.4.extend_from_slice(b);
                }
            }
            PushEvent::PacketEnd => {
                self.packets += 1;
                if let (Some((i, ts, key, offset, data)), Some(d)) =
                    (self.cur.take(), self.digests.as_mut())
                {
                    d.add_packet(i, ts, key, offset, data);
                }
            }
            _ => {}
        }
    }

    fn on_streams(&mut self, streams: &[PacketStream]) {
        let chosen: Vec<&PacketStream> = streams
            .iter()
            .filter(|s| self.want.is_empty() || self.want.contains(&u64::from(s.id)))
            .collect();
        self.fragmented = streams.iter().any(|s| s.packets.is_none());
        let mut tracks = vec![];
        for s in &chosen {
            let Some(shift) = edit_shift(s) else {
                self.err = Some(TapError::EditListUnsupported {
                    track: u64::from(s.id),
                });
                return;
            };
            tracks.push(Mp4Track {
                id: u64::from(s.id),
                kind: mp4_kind(&s.handler),
                codec: s.codec.clone(),
                timescale: s.timescale,
                shift,
            });
        }
        if self.digests.is_some() {
            // Resumed: the index must list the tracks the checkpoint did.
            let same = tracks.len() == self.tracks.len()
                && tracks
                    .iter()
                    .zip(&self.tracks)
                    .all(|(a, b)| (a.id, a.kind, &a.codec) == (b.id, b.kind, &b.codec));
            if !same {
                self.err = Some(TapError::CheckpointInvalid);
                return;
            }
        } else {
            let entries: Vec<TrackEntry> = tracks.iter().map(mp4_entry).collect();
            self.digests = Some(Box::new(
                Digests::new(&entries, MS_SCALE, u64::MAX).traced(),
            ));
        }
        self.tracks = tracks;
    }

    fn finish(&mut self) -> Result<SourceDigests, TapError> {
        let digests = match self.digests.take() {
            Some(d) => d.finish(),
            None => vec![],
        };
        Ok(SourceDigests {
            timestamp_scale: MS_SCALE,
            tracks: self
                .tracks
                .iter()
                .zip(digests)
                .map(|(t, digest)| SourceTrack {
                    number: t.id,
                    kind: t.kind,
                    codec_id: t.codec.clone(),
                    digest,
                })
                .collect(),
        })
    }
}

/// The entry a chosen MP4 track is digested under: stored bytes as they
/// are, no default duration.
fn mp4_entry(t: &Mp4Track) -> TrackEntry {
    TrackEntry {
        number: t.id,
        uid: None,
        kind: t.kind,
        codec_id: t.codec.as_bytes().to_vec(),
        default_duration_ns: None,
        children: vec![],
    }
}

// ---------------------------------------------------------------- resume

/// The ranges a resume reads first, in file order, and what each is for.
struct Gather {
    cp_kind: Kind,
    ranges: Vec<(Range<u64>, Piece)>,
    next: usize,
    buf: Vec<u8>,
    index: Vec<u8>,
    digests: Box<Digests>,
}

#[derive(Clone, Copy)]
enum Piece {
    Index,
    /// Track index, timestamp, key.
    Frame(usize, Option<i64>, bool),
}

impl Gather {
    fn new(cp: Checkpoint, index: Option<Vec<u8>>, limits: &JoinLimits) -> Result<Self, TapError> {
        // An index handed over is the one the checkpoint was taken with, and
        // only such a checkpoint takes one.
        let index = match (&cp.kind, index) {
            (
                Kind::Mp4 {
                    index_sum: Some(sum),
                    index_ranges,
                    ..
                },
                Some(i),
            ) if index_ranges.is_empty() && blake3::hash(&i).as_bytes() == sum => i,
            (
                Kind::Mp4 {
                    index_sum: None, ..
                }
                | Kind::Mkv { .. },
                None,
            ) => vec![],
            _ => return Err(TapError::CheckpointInvalid),
        };
        let (entries, scale, max_frame) = match &cp.kind {
            Kind::Mkv { state, entries } => (
                entries.clone(),
                state.timestamp_scale,
                limits.max_block_bytes,
            ),
            Kind::Mp4 { tracks, .. } => (
                tracks
                    .iter()
                    .map(|(id, kind, codec)| {
                        mp4_entry(&Mp4Track {
                            id: *id,
                            kind: *kind,
                            codec: codec.clone(),
                            timescale: 0,
                            shift: 0,
                        })
                    })
                    .collect(),
                MS_SCALE,
                u64::MAX,
            ),
        };
        if entries.len() != cp.snaps.len() {
            return Err(TapError::CheckpointInvalid);
        }
        let mut digests = Box::new(Digests::new(&entries, scale, max_frame).traced());
        let mut ranges = vec![];
        if let Kind::Mp4 { index_ranges, .. } = &cp.kind {
            ranges.extend(index_ranges.iter().map(|r| (r.clone(), Piece::Index)));
        }
        for (t, s) in cp.snaps.iter().enumerate() {
            for f in &s.open {
                ranges.push((f.offset..f.offset + f.len, Piece::Frame(t, f.ts, f.key)));
            }
        }
        // Each track's frames stay in their order: offsets rise within a track.
        ranges.sort_by_key(|(r, _)| (r.start, r.end));
        let resume_at = match &cp.kind {
            Kind::Mkv { state, .. } => state.pos,
            Kind::Mp4 { .. } => 0,
        };
        let mut end = 0;
        for (r, _) in &ranges {
            if r.start < end || r.end > cp.length || (resume_at > 0 && r.end > resume_at) {
                return Err(TapError::CheckpointInvalid);
            }
            end = r.end;
        }
        digests.restore(cp.snaps);
        let mut g = Self {
            cp_kind: cp.kind,
            ranges,
            next: 0,
            buf: vec![],
            index,
            digests,
        };
        g.skip_empty();
        Ok(g)
    }

    fn want(&self) -> u64 {
        match self.ranges.get(self.next) {
            Some((r, _)) => r.start + self.buf.len() as u64,
            None => 0,
        }
    }

    /// The end of the range being read.
    fn want_end(&self) -> u64 {
        self.ranges.get(self.next).map_or(0, |(r, _)| r.end)
    }

    fn complete(&self) -> bool {
        self.next == self.ranges.len()
    }

    /// Completes ranges of no bytes at the front.
    fn skip_empty(&mut self) {
        while let Some((r, p)) = self.ranges.get(self.next) {
            if !r.is_empty() {
                return;
            }
            if let Piece::Frame(t, ts, key) = *p {
                self.digests.add_packet(t, ts, key, r.start, vec![]);
            }
            self.next += 1;
        }
    }

    /// Takes the bytes of the current range from `data`, which starts where
    /// it is wanted; the bytes taken.
    fn take(&mut self, data: &[u8]) -> Result<u64, TapError> {
        let Some((r, p)) = self.ranges.get(self.next).cloned() else {
            return Ok(0);
        };
        let left = (r.end - r.start) as usize - self.buf.len();
        let n = left.min(data.len());
        self.buf.extend_from_slice(&data[..n]);
        if self.buf.len() as u64 == r.end - r.start {
            let bytes = std::mem::take(&mut self.buf);
            match p {
                Piece::Index => self.index.extend_from_slice(&bytes),
                Piece::Frame(t, ts, key) => self.digests.add_packet(t, ts, key, r.start, bytes),
            }
            self.next += 1;
            self.skip_empty();
        }
        Ok(n as u64)
    }

    fn into_stage(
        self,
        length: u64,
        limits: &JoinLimits,
        options: &TapOptions,
    ) -> Result<Stage, TapError> {
        match self.cp_kind {
            Kind::Mkv { state, entries } => {
                let cursor = state.pos;
                let start = MkvStart::Resume {
                    state,
                    entries,
                    digests: self.digests,
                };
                Ok(Stage::Mkv(MkvRun::spawn(
                    start, cursor, length, limits, options,
                )?))
            }
            Kind::Mp4 {
                want,
                packets,
                index_ranges,
                index_sum,
                tracks,
            } => {
                let mut index = PacketIndex::from_mp4_boxes(self.index, &packet_options(limits))
                    .map_err(|_| TapError::CheckpointInvalid)?;
                if packets > 0 {
                    match index.nth((packets - 1) as usize) {
                        Some(Ok(_)) => {}
                        _ => return Err(TapError::CheckpointInvalid),
                    }
                }
                let push = PacketPush::from_index(length, index).map_err(mp4_error)?;
                let tracks = tracks
                    .into_iter()
                    .map(|(id, kind, codec)| Mp4Track {
                        id,
                        kind,
                        codec,
                        timescale: 0,
                        shift: 0,
                    })
                    .collect();
                let mut run = Mp4Run::new(push, want, Some((tracks, self.digests)), packets);
                run.index_ranges = index_ranges;
                run.index_sum = index_sum;
                // The index is announced on the first feed; a reader with
                // nothing left to want announces it now.
                let state = &mut run.state;
                if run.push.wanted().is_none() || run.push.is_done() {
                    let _ = run.push.finish(&mut |e| state.on_event(e));
                }
                Ok(Stage::Mp4(Box::new(run)))
            }
        }
    }
}

// ---------------------------------------------------------------- checkpoint

const MAGIC: &[u8; 8] = b"SMJTAP\0\x01";
/// Most index boxes a checkpoint names (`ftyp`, `moov`).
const MAX_INDEX_RANGES: usize = 2;
/// Most children of a TrackEntry a checkpoint carries.
const MAX_ENTRY_CHILDREN: usize = 4096;

enum Kind {
    Mkv {
        state: ReaderState,
        entries: Vec<TrackEntry>,
    },
    Mp4 {
        want: Vec<u64>,
        packets: u64,
        index_ranges: Vec<Range<u64>>,
        /// For index boxes the caller handed over, their BLAKE3 hash.
        index_sum: Option<[u8; 32]>,
        tracks: Vec<(u64, u64, String)>,
    },
}

struct Checkpoint {
    length: u64,
    kind: Kind,
    snaps: Vec<TrackSnap>,
}

pub(crate) struct W(pub(crate) Vec<u8>);

impl W {
    pub(crate) fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    pub(crate) fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(crate) fn i64(&mut self, v: i64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(crate) fn opt_u64(&mut self, v: Option<u64>) {
        self.u8(u8::from(v.is_some()));
        self.u64(v.unwrap_or(0));
    }
    pub(crate) fn opt_i64(&mut self, v: Option<i64>) {
        self.u8(u8::from(v.is_some()));
        self.i64(v.unwrap_or(0));
    }
    pub(crate) fn bytes(&mut self, b: &[u8]) {
        self.u64(b.len() as u64);
        self.0.extend_from_slice(b);
    }
    fn tree(&mut self, t: &Tree) {
        self.u64(u64::from(t.level));
        self.u64(t.windows.len() as u64);
        for w in &t.windows {
            self.0.extend_from_slice(w);
        }
        self.u64(t.stack.len() as u64);
        for (h, n) in &t.stack {
            self.u64(u64::from(*h));
            self.0.extend_from_slice(n);
        }
    }
}

pub(crate) struct R<'a>(pub(crate) &'a [u8]);

impl<'a> R<'a> {
    pub(crate) fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.0.len() < n {
            return None;
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Some(a)
    }
    pub(crate) fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    pub(crate) fn bool(&mut self) -> Option<bool> {
        match self.u8()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
    pub(crate) fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    pub(crate) fn i64(&mut self) -> Option<i64> {
        Some(i64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    pub(crate) fn u32(&mut self) -> Option<u32> {
        u32::try_from(self.u64()?).ok()
    }
    pub(crate) fn count(&mut self, most: usize) -> Option<usize> {
        usize::try_from(self.u64()?).ok().filter(|&n| n <= most)
    }
    pub(crate) fn opt_u64(&mut self) -> Option<Option<u64>> {
        let some = self.bool()?;
        let v = self.u64()?;
        Some(some.then_some(v))
    }
    pub(crate) fn opt_i64(&mut self) -> Option<Option<i64>> {
        let some = self.bool()?;
        let v = self.i64()?;
        Some(some.then_some(v))
    }
    pub(crate) fn bytes(&mut self, most: u64) -> Option<Vec<u8>> {
        let n = self.u64()?;
        if n > most {
            return None;
        }
        Some(self.take(usize::try_from(n).ok()?)?.to_vec())
    }
    pub(crate) fn hash(&mut self) -> Option<[u8; 32]> {
        self.take(32)?.try_into().ok()
    }
    fn tree(&mut self) -> Option<Tree> {
        let level = self.u32()?;
        let n = self.count(MAX_WINDOWS)?;
        let windows = (0..n).map(|_| self.hash()).collect::<Option<Vec<_>>>()?;
        let n = self.count(MAX_STACK)?;
        let stack = (0..n)
            .map(|_| Some((self.u32()?, self.hash()?)))
            .collect::<Option<Vec<_>>>()?;
        Some(Tree {
            level,
            windows,
            stack,
        })
    }
}

fn failure_code(f: DecodeFailure) -> u8 {
    match f {
        DecodeFailure::Empty => 0,
        DecodeFailure::Corrupt => 1,
        DecodeFailure::Truncated => 2,
        DecodeFailure::TooLarge => 3,
        DecodeFailure::StoredTooLarge => 4,
    }
}

fn failure_from(c: u8) -> Option<DecodeFailure> {
    Some(match c {
        0 => DecodeFailure::Empty,
        1 => DecodeFailure::Corrupt,
        2 => DecodeFailure::Truncated,
        3 => DecodeFailure::TooLarge,
        4 => DecodeFailure::StoredTooLarge,
        _ => return None,
    })
}

impl Checkpoint {
    /// Serialised, with `served`, the byte ranges fed.
    fn encode(&self, served: &[Range<u64>]) -> Vec<u8> {
        let mut w = W(MAGIC.to_vec());
        w.u64(self.length);
        w.u64(served.len() as u64);
        for r in served {
            w.u64(r.start);
            w.u64(r.end);
        }
        match &self.kind {
            Kind::Mkv { state, entries } => {
                w.u8(0);
                w.u64(state.timestamp_scale);
                w.u64(state.track_numbers.len() as u64);
                for n in &state.track_numbers {
                    w.u64(*n);
                }
                w.opt_u64(state.seg_end);
                w.opt_u64(state.cluster_end);
                w.u8(u8::from(state.in_cluster));
                w.opt_i64(state.cluster_ts);
                w.u64(state.pos);
                w.u64(entries.len() as u64);
                for e in entries {
                    w.u64(e.number);
                    w.opt_u64(e.uid);
                    w.u64(e.kind);
                    w.bytes(&e.codec_id);
                    w.opt_u64(e.default_duration_ns);
                    w.u64(e.children.len() as u64);
                    for (id, p) in &e.children {
                        w.u64(u64::from(*id));
                        w.bytes(p);
                    }
                }
            }
            Kind::Mp4 {
                want,
                packets,
                index_ranges,
                index_sum,
                tracks,
            } => {
                w.u8(1);
                w.u64(want.len() as u64);
                for n in want {
                    w.u64(*n);
                }
                w.u64(*packets);
                w.u64(index_ranges.len() as u64);
                for r in index_ranges {
                    w.u64(r.start);
                    w.u64(r.end);
                }
                match index_sum {
                    Some(h) => {
                        w.u8(1);
                        w.0.extend_from_slice(h);
                    }
                    None => w.u8(0),
                }
                w.u64(tracks.len() as u64);
                for (id, kind, codec) in tracks {
                    w.u64(*id);
                    w.u64(*kind);
                    w.bytes(codec.as_bytes());
                }
            }
        }
        w.u64(self.snaps.len() as u64);
        for s in &self.snaps {
            w.tree(&s.tree);
            w.tree(&s.timing);
            let a = &s.at;
            w.u64(a.packets);
            w.opt_i64(a.first);
            w.opt_i64(a.last);
            w.u64(a.no_ts);
            w.u64(a.set as u64);
            w.u64((a.set >> 64) as u64);
            match a.undecodable {
                Some(u) => {
                    w.u8(1);
                    w.u64(u.packet);
                    w.u8(failure_code(u.why));
                }
                None => w.u8(0),
            }
            w.u64(a.leaf);
            w.u64(s.untimed.len() as u64);
            for i in &s.untimed {
                w.u64(*i);
            }
            w.u64(s.open.len() as u64);
            for f in &s.open {
                w.u64(f.offset);
                w.u64(f.len);
                w.opt_i64(f.ts);
                w.u8(u8::from(f.key));
            }
        }
        let sum = *blake3::hash(&w.0).as_bytes();
        w.0.extend_from_slice(&sum);
        w.0
    }

    fn decode(bytes: &[u8], limits: &JoinLimits) -> Option<(Self, Vec<Range<u64>>)> {
        let (body, sum) = bytes.split_at_checked(bytes.len().checked_sub(32)?)?;
        if blake3::hash(body).as_bytes() != sum {
            return None;
        }
        let mut r = R(body);
        if r.take(MAGIC.len())? != MAGIC {
            return None;
        }
        let length = r.u64()?;
        let n = r.count(MAX_SEEN_RANGES)?;
        let served = (0..n)
            .map(|_| {
                let (s, e) = (r.u64()?, r.u64()?);
                (s < e && e <= length).then_some(s..e)
            })
            .collect::<Option<Vec<_>>>()?;
        let header = limits.max_header_element_bytes;
        let kind = match r.u8()? {
            0 => {
                let timestamp_scale = r.u64()?;
                let n = r.count(limits.max_tracks)?;
                let track_numbers = (0..n).map(|_| r.u64()).collect::<Option<Vec<_>>>()?;
                let state = ReaderState {
                    timestamp_scale,
                    track_numbers,
                    seg_end: r.opt_u64()?,
                    cluster_end: r.opt_u64()?,
                    in_cluster: r.bool()?,
                    cluster_ts: r.opt_i64()?,
                    pos: r.u64()?,
                };
                let n = r.count(limits.max_tracks)?;
                let mut entries = Vec::with_capacity(n);
                for _ in 0..n {
                    let number = r.u64()?;
                    let uid = r.opt_u64()?;
                    let kind = r.u64()?;
                    let codec_id = r.bytes(header)?;
                    let default_duration_ns = r.opt_u64()?;
                    let c = r.count(MAX_ENTRY_CHILDREN)?;
                    let children = (0..c)
                        .map(|_| Some((r.u32()?, r.bytes(header)?)))
                        .collect::<Option<Vec<_>>>()?;
                    entries.push(TrackEntry {
                        number,
                        uid,
                        kind,
                        codec_id,
                        default_duration_ns,
                        children,
                    });
                }
                Kind::Mkv { state, entries }
            }
            1 => {
                let n = r.count(limits.max_tracks)?;
                let want = (0..n).map(|_| r.u64()).collect::<Option<Vec<_>>>()?;
                let packets = r.u64()?;
                let n = r.count(MAX_INDEX_RANGES)?;
                let index_ranges = (0..n)
                    .map(|_| {
                        let (s, e) = (r.u64()?, r.u64()?);
                        (s <= e).then_some(s..e)
                    })
                    .collect::<Option<Vec<_>>>()?;
                let index_sum = match r.u8()? {
                    0 => None,
                    1 => Some(r.hash()?),
                    _ => return None,
                };
                let n = r.count(limits.max_tracks)?;
                let tracks = (0..n)
                    .map(|_| {
                        let (id, kind) = (r.u64()?, r.u64()?);
                        let codec = String::from_utf8(r.bytes(64)?).ok()?;
                        Some((id, kind, codec))
                    })
                    .collect::<Option<Vec<_>>>()?;
                Kind::Mp4 {
                    want,
                    packets,
                    index_ranges,
                    index_sum,
                    tracks,
                }
            }
            _ => return None,
        };
        let n = r.count(limits.max_tracks)?;
        let mut snaps = Vec::with_capacity(n);
        for _ in 0..n {
            let tree = r.tree()?;
            let timing = r.tree()?;
            let packets = r.u64()?;
            let first = r.opt_i64()?;
            let last = r.opt_i64()?;
            let no_ts = r.u64()?;
            let set = u128::from(r.u64()?) | (u128::from(r.u64()?) << 64);
            let undecodable = match r.u8()? {
                0 => None,
                1 => Some(UndecodableFrame {
                    packet: r.u64()?,
                    why: failure_from(r.u8()?)?,
                }),
                _ => return None,
            };
            let leaf = r.u64()?;
            let u = r.count(MAX_UNTIMED)?;
            let untimed = (0..u).map(|_| r.u64()).collect::<Option<Vec<_>>>()?;
            let o = r.count(LEAF_PACKETS as usize - 1)?;
            let open = (0..o)
                .map(|_| {
                    let offset = r.u64()?;
                    let len = r.u64()?;
                    let ts = r.opt_i64()?;
                    let key = r.bool()?;
                    (len <= limits.max_block_bytes && offset.checked_add(len)? <= length).then_some(
                        OpenFrame {
                            offset,
                            len,
                            ts,
                            key,
                        },
                    )
                })
                .collect::<Option<Vec<_>>>()?;
            if leaf.checked_mul(LEAF_PACKETS)? != packets || no_ts > packets {
                return None;
            }
            snaps.push(TrackSnap {
                tree,
                timing,
                at: Boundary {
                    packets,
                    first,
                    last,
                    no_ts,
                    untimed: u,
                    set,
                    undecodable,
                    leaf,
                },
                untimed,
                open,
            });
        }
        if !r.0.is_empty() {
            return None;
        }
        Some((
            Self {
                length,
                kind,
                snaps,
            },
            served,
        ))
    }
}

/// The digests of an MP4 source read with mediaprobe's pull reader, for
/// checking the tap against.
#[cfg(any(test, feature = "test-support"))]
pub fn mp4_walk(
    bytes: &[u8],
    tracks: &[u64],
    limits: &JoinLimits,
) -> Result<SourceDigests, TapError> {
    let mut p = mediaprobe::packets(std::io::Cursor::new(bytes), "mp4", &packet_options(limits))
        .map_err(mp4_error)?;
    let mut st = Mp4State::new(tracks.to_vec());
    let streams = p.streams().to_vec();
    st.on_event(PushEvent::Streams(&streams));
    let mut buf = vec![];
    while let Some(pk) = p.next() {
        let pk = pk.map_err(mp4_error)?;
        st.on_event(PushEvent::Packet(&pk));
        p.read_data(&pk, &mut buf).map_err(mp4_error)?;
        st.on_event(PushEvent::Payload(&buf));
        st.on_event(PushEvent::PacketEnd);
    }
    if let Some(e) = st.err.take() {
        return Err(e);
    }
    st.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn tap_reason_codes_are_distinct_and_area_prefixed() {
        let mut seen: HashSet<&str> = crate::reasons::ALL.iter().copied().collect();
        seen.extend(crate::verify_reasons::ALL.iter().copied());
        for code in tap_reasons::ALL {
            assert!(code.starts_with("TRANSCODE_TAP_"), "{code}");
            assert!(
                code.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{code}"
            );
            assert!(seen.insert(*code), "duplicate {code}");
        }
    }

    #[test]
    fn rescale_rounds_halves_away_from_zero() {
        assert_eq!(rescale(1, 1000, 2000), Some(1));
        assert_eq!(rescale(-1, 1000, 2000), Some(-1));
        assert_eq!(rescale(-1024, 1000, 48000), Some(-21));
        assert_eq!(rescale(3, 1000, 90000), Some(0));
        assert_eq!(rescale(1, 1, 0), None);
    }
}
