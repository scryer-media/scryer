//! Appending a Blu-ray title's play-item pieces into one Matroska file.
//!
//! Each piece is the Matroska output of a copy pass over one play item,
//! with the clip's timestamps kept. [`Appender`] reads the pieces in play
//! order, one at a time and front to back, and writes one file whose
//! timeline starts at zero and runs the sum of the items' windows.
//!
//! # Timeline
//!
//! Item `k` covers `[IN_k, OUT_k)` on its clip's clock and starts at
//! `T_k = Σ_{j<k} (OUT_j − IN_j)` on the title's. Its packets move by
//! `T_k − IN_k`, rounded once per item to the output's ticks from exact
//! integer arithmetic on 45 kHz ticks (one tick is 200000/9 ns), so rounding
//! never accumulates across items.
//!
//! A packet is "at or after" a 45 kHz time `t` when its timestamp is at
//! least `t` less half a tick of the piece's TimestampScale: the copy pass
//! rounds 90 kHz times to the nearest tick, and a frame presented exactly at
//! `t` must count as at `t`.
//!
//! # Trim rules
//!
//! - **Video:** packets come in decode order. Nothing is kept before the
//!   first key frame at or after `IN`. From it on, a packet presented
//!   before that key frame (a leading frame, which needs the frame before
//!   the key) is dropped. A packet presented at or after `OUT` is held;
//!   when a later packet presented before `OUT` follows it in decode order,
//!   the held packets are written before it, since it may reference them.
//!   Held packets no kept packet follows are dropped at the item's end;
//!   more than eight in a row end the item's video.
//! - **Audio:** a frame belongs to the item it starts in: it is kept when
//!   its start is in `[IN, OUT)`, so a frame straddling a seam is kept by
//!   the earlier item. A frame of a later item that would start more than
//!   one output tick before the end of the last frame kept, or before that
//!   frame's start, is dropped. Audio never overlaps itself by more than
//!   that rounding tick, and the gap a seam leaves is under one frame.
//!   TrueHD decodes only from a major sync: when an item's first kept unit
//!   is not one, the last unit before `IN`, if it is a major sync, is kept
//!   too, at the item's start.
//! - **PGS subtitles:** a display set is kept when presented in
//!   `[IN, OUT)`. When the display sets before `IN` leave something on
//!   screen, the run from the last epoch start or acquisition point is
//!   written again at `T_k`, unless the item's first kept display set is
//!   itself at `IN` and self-contained. When something is on screen at the
//!   item's end, a display set that clears the screen is written at
//!   `T_{k+1}`.
//! - **Other tracks:** a packet is kept when it starts in `[IN, OUT)`.
//!
//! # Seam check
//!
//! At each seam, the start of the title included, every video and audio
//! track's gap (negative: overlap) between the end of what the earlier
//! items kept and the start of what this item keeps is measured, and must
//! be within:
//!
//! - video, seamless connection: less than half a frame either way, so no
//!   frame is lost or repeated;
//! - audio, seamless connection: at most one output tick of overlap and a
//!   gap under one frame (plus one tick of rounding);
//! - non-seamless connection and title start: the same overlap bounds and a
//!   gap of at most [`SeamTolerance::cut_max_gap_ns`].
//!
//! # Missing frames
//!
//! Within each item, every video and audio track must have a frame, and
//! the step between consecutive kept frames (in presentation order for
//! video, the base layer for Dolby Vision) must stay within what the
//! codec's own framing allows, measured against the item's shortest
//! step:
//!
//! - audio: the shortest step plus one output tick. Disc audio codecs
//!   have frames of one length, so the steps differ only by the rounding
//!   to ticks; a longer step is a lost frame.
//! - video: 1.5 times the shortest step (plus one tick). Pulldown shows a
//!   frame for at most 1.5 periods, so a longer step is a lost frame. An
//!   item that truly mixes rates, with many steps of two and three periods,
//!   is held to three times the shortest step instead.
//!
//! Video must also run to the item's end: from its last frame to the end
//! is at most the same step.
//!
//! [`Appender::finish`] then checks that every video track ends within one
//! frame of the title's duration, and that no audio track stops further
//! short of it than [`SeamTolerance::end_max_short_ns`].
//!
//! # Output
//!
//! The header carries the plan's languages, FlagDefault on the first video
//! and first audio track and on the forced subtitle track when it is in the
//! first audio track's language, FlagForced on the forced track, the plan's
//! chapters as one edition, and the plan's title. Track uids are the output
//! track numbers. Cues and Tags follow the join's conventions. Each item's
//! packets end in their own cluster.
//!
//! # Resume
//!
//! The progress record is an append-only working file: a setup entry (the
//! plan's fingerprint and the header facts finishing needs), then one entry
//! per item appended, each written and synced after the item's bytes are
//! synced to the output. Every entry is framed with its length and BLAKE3
//! checksum. [`Appender::open`] drops a torn or corrupt tail, shortens an
//! output longer than the last entry records back to that length, refuses
//! one shorter, and goes on with the next item; earlier pieces are never
//! read again. An empty record starts afresh and empties the output.
//!
//! The appender never creates, moves or deletes a file. It shortens only
//! the output and the record it is given, and only to the length the record
//! says was appended.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};

use crate::dovi;
use crate::ebml::{self, id};
use crate::error::{
    DvLayerMalformation, DvLayerMismatch, InputRef, JoinError, Malformation, PlanFault,
    RecordFault, TrackMismatch,
};
use crate::job::{
    AppendPlan, DolbyVisionLayers, InputSource, JoinLimits, PlayItem, SeamTolerance, WorkingFile,
};
use crate::join::{
    self, CLUSTER_MAX_NS, Clusters, Cue, OUT_BUFFER, Out, SEEKHEAD_RESERVE, TRACK_TYPE_SUBTITLE,
    WRITING_APP,
};
use crate::pgs::{self, Composition, PgsForcedScan};
use crate::reader::{Block, Header, TrackEntry};
use crate::tags::{self, TagSource};
use crate::tap::{R, W};

/// Starts a progress record.
const MAGIC: &[u8; 8] = b"SMJAPND\x01";
/// Video packets held past an item's out-time before its video ends.
const VIDEO_HOLD: usize = 8;
/// Kept video frames waiting to be put in presentation order for the
/// missing-frame check: twice the 16 frames the H.264 and HEVC decoded
/// picture buffers hold, so B-frame reordering stays inside it.
const VIDEO_REORDER: usize = 32;
/// The missing-frame bounds for video, in halves of the item's shortest
/// step (one output tick added to it, for rounding). Blu-ray video has a
/// fixed frame rate, and its pulldown shows a frame for two or three
/// fields, or two or three repeats at 720p: at most 1.5 times the shortest
/// period. A longer step is a lost frame. Measured on real discs (1080p and
/// UHD, 23.976 fps), every step within an item is 41 or 42 ms.
const VIDEO_STEP_HALVES: i64 = 3;
/// A clip that truly mixes rates (native 59.94p beside 2:3 repeats) has
/// steps of one, two and three periods; there the bound is three periods.
const VIDEO_MIXED_HALVES: i64 = 6;
/// The item mixes rates when its steps over the 1.5 period bound are at
/// least this many and at least one in [`VIDEO_MIXED_SHARE`] of its steps.
/// Every step of a 2:3 section is a long one (two or three periods), so
/// two thirds of a second of it reaches the count. Fewer lost frames than
/// this can never make an item look mixed, however short it is, and in a
/// long item it takes one lost frame in every sixteen steps.
const VIDEO_MIXED_MIN_LONG: u64 = 16;
/// See [`VIDEO_MIXED_MIN_LONG`].
const VIDEO_MIXED_SHARE: u64 = 16;
/// The most display sets and bytes re-emitted at an item's start.
const CARRY_MAX_BLOCKS: usize = 32;
const CARRY_MAX_BYTES: usize = 32 << 20;
const MAX_CHAPTERS: usize = 65_535;
const MAX_CHAPTER_NAME: usize = 1024;
const MAX_LANGUAGE: usize = 16;
/// The longest CodecPrivate a plan may give a track.
const MAX_CODEC_PRIVATE: usize = 64 * 1024;
/// The latest in-time, out-time or title length accepted, in 45 kHz ticks
/// (about 280 days).
const MAX_TIME_45K: u64 = 1 << 40;
/// The coarsest TimestampScale accepted: one second.
const MAX_SCALE: u64 = 1_000_000_000;
const ENTRY_SETUP: u8 = 0;
const ENTRY_ITEM: u8 = 1;
const PGS_CODEC: &[u8] = b"S_HDMV/PGS";
/// The most blocks of one Dolby Vision layer held while they wait for the
/// other layer's block at the same timestamp, and their most bytes.
const DV_PAIR_BLOCKS: usize = 64;
const DV_PAIR_BYTES: usize = 256 << 20;

/// What [`Appender::finish`] wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendReport {
    /// The output's TimestampScale (ns per tick): the pieces' own.
    pub timestamp_scale: u64,
    pub items: usize,
    /// The title's duration, Σ(OUT − IN), in ns: the Segment Duration.
    pub duration_ns: u64,
    pub tracks: Vec<AppendTrackReport>,
    /// Every gap the seam check measured, by seam and track.
    pub seams: Vec<SeamGap>,
    pub clusters: u64,
    pub cue_points: u64,
    pub chapters: usize,
    pub tags: bool,
    /// Bytes written.
    pub bytes: u64,
}

/// One output track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendTrackReport {
    pub number: u64,
    pub uid: u64,
    /// Matroska TrackType (1 video, 2 audio, 17 subtitle, ...).
    pub kind: u64,
    pub codec_id: String,
    pub language: String,
    pub default: bool,
    pub forced: bool,
    /// Blocks written, display sets written again and synthesised included.
    pub packets: u64,
    pub first_timestamp: Option<i64>,
    pub last_timestamp: Option<i64>,
    /// The end of the track's last packet, in ns.
    pub end_ns: Option<i64>,
    /// For a PGS track: the forced scan of the display sets kept.
    pub pgs: Option<PgsTrackScan>,
    /// For the track that merges two Dolby Vision layers: what it carries.
    pub dolby_vision: Option<DolbyVisionReport>,
}

/// A video track written as one Dolby Vision dual-layer HEVC stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DolbyVisionReport {
    /// The Dolby Vision profile the configuration record declares: 7.
    pub profile: u8,
    pub level: u8,
    /// Access units written, each a base layer block with its enhancement
    /// layer merged in.
    pub access_units: u64,
}

/// A PGS track's forced scan.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PgsTrackScan {
    pub forced: PgsForcedScan,
    /// Blocks whose segments could not be read; they count for nothing.
    pub malformed_blocks: u64,
}

/// One measurement of the seam check: at the seam before play item `seam`
/// (0: the title's start), output track number `track` starts `gap_ns`
/// after the end of what came before (negative: overlaps it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeamGap {
    pub seam: usize,
    pub track: u64,
    pub gap_ns: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Video,
    Audio,
    Pgs,
    Other,
}

impl Class {
    fn of(e: &TrackEntry) -> Self {
        match e.kind {
            1 => Self::Video,
            2 => Self::Audio,
            TRACK_TYPE_SUBTITLE if trim_nul(&e.codec_id) == PGS_CODEC => Self::Pgs,
            _ => Self::Other,
        }
    }
    fn code(self) -> u8 {
        match self {
            Self::Video => 0,
            Self::Audio => 1,
            Self::Pgs => 2,
            Self::Other => 3,
        }
    }
    fn from_code(c: u8) -> Option<Self> {
        Some(match c {
            0 => Self::Video,
            1 => Self::Audio,
            2 => Self::Pgs,
            3 => Self::Other,
            _ => return None,
        })
    }
}

fn trim_nul(b: &[u8]) -> &[u8] {
    let end = b.iter().rposition(|&c| c != 0).map_or(0, |i| i + 1);
    &b[..end]
}

/// An output track as the first item's piece defines it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct OutTrack {
    kind: u64,
    class: Class,
    codec_id: Vec<u8>,
    /// BLAKE3 of the CodecPrivate, and of the Video and Audio settings.
    private: [u8; 32],
    format: [u8; 32],
    default_duration_ns: Option<u64>,
    /// The first piece's TrackUID, for its tags.
    source_uid: Option<u64>,
}

/// The facts of the written header that later items and finishing need.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Setup {
    scale: u64,
    seg_size_at: u64,
    seg0_at: u64,
    info_at: u64,
    dur_in_info: u64,
    info: Vec<u8>,
    seeks: Vec<(u32, u64)>,
    tracks: Vec<OutTrack>,
    tags: Option<Vec<u8>>,
    /// The Dolby Vision track's facts, when the plan merges two layers.
    dv: Option<DvSetup>,
}

/// What the first item's piece fixes for the Dolby Vision track.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DvSetup {
    level: u8,
    /// BLAKE3 of the enhancement layer's CodecPrivate, and of its Video and
    /// Audio settings.
    el_private: [u8; 32],
    el_format: [u8; 32],
}

/// Per output track, what carries from one item to the next.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct TrackState {
    packets: u64,
    first: Option<i64>,
    last: Option<i64>,
    end_ns: Option<i64>,
    /// The timestamp of the last block written.
    written: Option<i64>,
    /// The end of what the items so far kept, in ns (video and audio).
    prev_end_ns: Option<i64>,
    /// One frame, learned from the packets when the track has no
    /// DefaultDuration.
    frame_ns: Option<i64>,
    pgs_shown: u64,
    pgs_forced: u64,
    pgs_malformed: u64,
}

/// Per output track, what one item tracks.
#[derive(Default)]
struct ItemTrack {
    // video
    started: bool,
    key_pts: i64,
    ended: bool,
    /// Held blocks, each with its enhancement layer block on the Dolby
    /// Vision track.
    held: Vec<(Block, Option<Block>)>,
    max_pts: Option<i64>,
    second_pts: Option<i64>,
    // kept, output ticks
    first: Option<i64>,
    // audio
    last_start: Option<i64>,
    last_piece_ts: Option<i64>,
    last_dur_ns: Option<i64>,
    seen: Option<i64>,
    step_ns: Option<i64>,
    // the missing-frame check, output ticks: kept video frames not yet in
    // presentation order, the last frame in it, the shortest positive step
    // and the longest step with the frame before it
    order: BinaryHeap<Reverse<i64>>,
    shown: Option<i64>,
    min_step: Option<i64>,
    max_step: Option<(i64, i64)>,
    /// Video only: how many steps of each length.
    steps: BTreeMap<i64, u64>,
    // truehd: the last unit before the in-time, when it is a major sync
    lead: Option<Block>,
    // pgs
    chain: Vec<Block>,
    chain_bytes: usize,
    decided: bool,
    on_screen: Option<Composition>,
}

impl ItemTrack {
    /// Records the step from a kept frame at `prev` to the next at `ts`.
    fn step(&mut self, prev: i64, ts: i64) {
        let d = ts.saturating_sub(prev);
        if d > 0 && self.min_step.is_none_or(|m| d < m) {
            self.min_step = Some(d);
        }
        if self.max_step.is_none_or(|(m, _)| d > m) {
            self.max_step = Some((d, prev));
        }
    }

    /// Takes a kept video frame in decode order, and steps the frames no
    /// later frame can precede in presentation order.
    fn present(&mut self, ts: i64) {
        self.order.push(Reverse(ts));
        self.step_shown(VIDEO_REORDER);
    }

    /// Steps the waiting video frames, in presentation order, until
    /// `keep` wait.
    fn step_shown(&mut self, keep: usize) {
        while self.order.len() > keep {
            let Some(Reverse(next)) = self.order.pop() else {
                break;
            };
            match self.shown {
                // Presented before a frame already stepped: it reordered
                // further than the window, and is not measured.
                Some(s) if next < s => {}
                Some(s) => {
                    self.step(s, next);
                    if next > s {
                        *self.steps.entry(next - s).or_default() += 1;
                    }
                    self.shown = Some(next);
                }
                None => self.shown = Some(next),
            }
        }
    }

    /// The first missing-frame fault of the item, in output ticks:
    /// `(due, found, allowed step)`.
    fn missing(&self, class: Class) -> Option<(i64, i64, i64)> {
        let (min, (max, at)) = (self.min_step?, self.max_step?);
        let allowed = match class {
            Class::Video => self.video_step_allowed(min),
            _ => min.saturating_add(1),
        };
        (max > allowed).then(|| (at.saturating_add(min), at.saturating_add(max), allowed))
    }

    /// The longest step a video track may show in this item, in ticks.
    fn video_step_allowed(&self, min: i64) -> i64 {
        let halves = |h: i64| (h.saturating_mul(min.saturating_add(1)) + 1) / 2;
        let strict = halves(VIDEO_STEP_HALVES);
        let total: u64 = self.steps.values().sum();
        let long: u64 = self
            .steps
            .range(strict.saturating_add(1)..)
            .map(|(_, n)| n)
            .sum();
        if long >= VIDEO_MIXED_MIN_LONG && long.saturating_mul(VIDEO_MIXED_SHARE) >= total {
            halves(VIDEO_MIXED_HALVES)
        } else {
            strict
        }
    }
}

/// The header and cluster state once the first item's header is written.
struct Live {
    setup: Setup,
    clusters: Clusters,
}

/// Appends play-item pieces into one Matroska file, item by item, with a
/// progress record to resume from. See the module documentation for the
/// rules.
///
/// Blocking; run it off the async runtime. After a refusal from
/// [`Appender::append`], the appender refuses further calls; open it again
/// from the record to go on.
pub struct Appender<O: WorkingFile, Rec: WorkingFile> {
    plan: AppendPlan,
    layers: Option<DolbyVisionLayers>,
    /// T_k for every item, and the title's length last.
    starts: Vec<u64>,
    fingerprint: [u8; 32],
    out: Out<O>,
    record: Rec,
    live: Option<Live>,
    states: Vec<TrackState>,
    seams: Vec<SeamGap>,
    next: usize,
    broken: bool,
}

fn plan_fault(fault: PlanFault) -> JoinError {
    JoinError::AppendPlanInvalid { fault }
}

fn record_io(e: io::Error) -> JoinError {
    JoinError::AppendRecordIo { kind: e.kind() }
}

fn unreadable() -> JoinError {
    JoinError::AppendRecordMismatch {
        fault: RecordFault::Unreadable,
    }
}

impl<O: WorkingFile, Rec: WorkingFile> Appender<O, Rec> {
    /// Checks `plan` and reads the progress record. An empty record starts
    /// afresh: the output is emptied. Otherwise the appender goes on after
    /// the last item the record holds: a torn or corrupt tail of the record
    /// is dropped, an output longer than recorded is shortened back to the
    /// recorded length, and one shorter is refused.
    pub fn open(plan: AppendPlan, output: O, record: Rec) -> Result<Self, JoinError> {
        Self::open_layered(plan, None, output, record)
    }

    /// [`Self::open`] for a plan whose video track merges two Dolby Vision
    /// layers into one profile 7 dual-layer stream, as `layers` says.
    /// `None` is [`Self::open`].
    pub fn open_layered(
        plan: AppendPlan,
        layers: Option<DolbyVisionLayers>,
        mut output: O,
        mut record: Rec,
    ) -> Result<Self, JoinError> {
        let starts = validate(&plan)?;
        if let Some(l) = &layers {
            validate_layers(&plan, l)?;
        }
        let fingerprint = fingerprint(&plan, layers.as_ref());
        let n_tracks = plan.tracks.len();
        let max_entry = max_entry_bytes(&plan.limits);

        let mut setup: Option<Setup> = None;
        let mut states = vec![TrackState::default(); n_tracks];
        let mut cues: Vec<Cue> = vec![];
        let mut seams = vec![];
        let mut next = 0usize;
        let mut out_len = 0u64;
        let mut cluster_count = 0u64;
        let mut valid = 0u64;
        let mut pending = 0u64;
        record.seek(SeekFrom::Start(0)).map_err(record_io)?;
        {
            let mut r = BufReader::new(&mut record);
            while let Some(entry) = read_entry(&mut r, max_entry).map_err(record_io)? {
                let framed = 8 + entry.len() as u64 + 32;
                match &setup {
                    None => {
                        setup = Some(decode_setup(
                            &entry,
                            &fingerprint,
                            n_tracks,
                            layers.is_some(),
                        )?);
                        pending = framed;
                    }
                    Some(_) => {
                        let e = decode_item(&entry, n_tracks, plan.limits.max_cue_points)?;
                        if e.item != next
                            || e.item >= plan.items.len()
                            || e.out_len < out_len
                            || cues.len() + e.cues.len() > plan.limits.max_cue_points
                        {
                            return Err(unreadable());
                        }
                        states = e.tracks;
                        cues.extend(e.cues);
                        seams.extend(e.seams.into_iter().map(|(track, gap_ns)| SeamGap {
                            seam: next,
                            track,
                            gap_ns,
                        }));
                        cluster_count = e.clusters;
                        out_len = e.out_len;
                        next += 1;
                        valid += pending + framed;
                        pending = 0;
                    }
                }
            }
        }
        if next == 0 {
            // A setup entry without its first item is a torn start.
            setup = None;
        }
        let record_len = record.seek(SeekFrom::End(0)).map_err(record_io)?;
        if record_len > valid {
            record.set_len(valid).map_err(record_io)?;
            record.sync().map_err(record_io)?;
        }
        record.seek(SeekFrom::Start(valid)).map_err(record_io)?;

        let found = output.seek(SeekFrom::End(0)).map_err(join::out_err)?;
        if found < out_len {
            return Err(JoinError::AppendOutputShort {
                recorded: out_len,
                found,
            });
        }
        if found > out_len {
            output.set_len(out_len).map_err(join::out_err)?;
            output.sync().map_err(join::out_err)?;
        }
        output
            .seek(SeekFrom::Start(out_len))
            .map_err(join::out_err)?;

        let live = setup.map(|s| Live {
            clusters: clusters_for(&s, &plan.limits, cluster_count, cues),
            setup: s,
        });
        Ok(Self {
            plan,
            layers,
            starts,
            fingerprint,
            out: Out {
                w: BufWriter::with_capacity(OUT_BUFFER, output),
                pos: out_len,
                crc: None,
            },
            record,
            live,
            states,
            seams,
            next,
            broken: false,
        })
    }

    /// The play item [`Self::append`] takes next, or `None` once every item
    /// is appended.
    pub fn next_item(&self) -> Option<usize> {
        (self.next < self.plan.items.len()).then_some(self.next)
    }

    /// Appends the piece of play item [`Self::next_item`], then records it.
    pub fn append<S: InputSource + ?Sized>(&mut self, piece: &S) -> Result<(), JoinError> {
        if self.broken || self.next >= self.plan.items.len() {
            return Err(JoinError::JobOutOfBounds);
        }
        let r = self.append_item(piece, &[]);
        if r.is_err() {
            self.broken = true;
        }
        r
    }

    /// [`Self::append`] for the first item when it does not carry every
    /// output track: `later` gives, for each output track it does not
    /// carry, the TrackEntry of the first later piece that does.
    fn append_first<S: InputSource + ?Sized>(
        &mut self,
        piece: &S,
        later: &[(usize, TrackEntry)],
    ) -> Result<(), JoinError> {
        if self.broken || self.next != 0 {
            return Err(JoinError::JobOutOfBounds);
        }
        let r = self.append_item(piece, later);
        if r.is_err() {
            self.broken = true;
        }
        r
    }

    /// Checks the title's duration, writes the Cues and Tags and fills in
    /// the Segment's size, the Duration and the SeekHead. Done again in
    /// full on a resume after every item is appended.
    pub fn finish(mut self) -> Result<AppendReport, JoinError> {
        if self.broken {
            return Err(JoinError::JobOutOfBounds);
        }
        if self.next < self.plan.items.len() {
            return Err(JoinError::AppendIncomplete {
                next_item: self.next,
            });
        }
        let Some(live) = self.live.as_mut() else {
            return Err(JoinError::JobOutOfBounds);
        };
        let setup = &live.setup;
        let scale = to_i64(i128::from(setup.scale))?;
        let total = self.starts[self.plan.items.len()];
        let title_ns = to_i64(div_round(x9(total), 9))?;
        let short = i64::try_from(self.plan.tolerance.end_max_short_ns).unwrap_or(i64::MAX);
        let last = &self.plan.items[self.plan.items.len() - 1];
        for (j, t) in setup.tracks.iter().enumerate() {
            // A track the last item does not carry ends where the disc
            // stops carrying it.
            if last.tracks[j].is_none() {
                continue;
            }
            let st = &self.states[j];
            let found = st.prev_end_ns.unwrap_or(0);
            let (allowed, off) = match t.class {
                Class::Video => {
                    let allowed = frame_ns(t, st).unwrap_or(scale).max(scale);
                    (allowed, (found - title_ns).abs() > allowed)
                }
                // The title's end is a cut: audio may stop short of it,
                // never run past it (no frame starts at or after OUT).
                Class::Audio => (short, title_ns.saturating_sub(found) > short),
                Class::Pgs | Class::Other => continue,
            };
            if off {
                return Err(JoinError::AppendDurationMismatch {
                    track: j as u64 + 1,
                    expected_ns: title_ns,
                    found_ns: found,
                    allowed_ns: allowed,
                });
            }
        }

        let w = &mut self.out;
        let mut seeks = setup.seeks.clone();
        let (cues, cue_points) = join::cues_payload(&mut live.clusters.cues);
        if cue_points > 0 {
            seeks.push((id::CUES, w.pos - setup.seg0_at));
            let mut buf = vec![];
            ebml::put_master_crc(&mut buf, id::CUES, &cues);
            w.put(&buf)?;
        }
        let durations: Vec<(u64, u64)> = self
            .states
            .iter()
            .enumerate()
            .filter(|(_, s)| s.packets > 0)
            .map(|(j, s)| (j as u64 + 1, s.end_ns.unwrap_or(0).max(0) as u64))
            .collect();
        let uids: HashMap<u64, u64> = setup
            .tracks
            .iter()
            .enumerate()
            .filter_map(|(j, t)| t.source_uid.map(|u| (u, j as u64 + 1)))
            .collect();
        let mut sources = vec![];
        if let Some(t) = &setup.tags {
            sources.push(TagSource {
                tags: t,
                uids: &uids,
                keep_untargeted: true,
            });
        }
        let tags_payload =
            tags::rebuild(&sources, &durations).map_err(|()| JoinError::Malformed {
                input: InputRef::PlayItem(0),
                at: 0,
                what: Malformation::BadHeader,
            })?;
        let wrote_tags = !tags_payload.is_empty();
        if wrote_tags {
            seeks.push((id::TAGS, w.pos - setup.seg0_at));
            let mut buf = vec![];
            ebml::put_master_crc(&mut buf, id::TAGS, &tags_payload);
            w.put(&buf)?;
        }

        let bytes = w.pos;
        w.patch(setup.seg_size_at, &ebml::size8(bytes - setup.seg0_at))?;
        let mut info = setup.info.clone();
        let at = usize::try_from(setup.dur_in_info).map_err(|_| unreadable())?;
        let duration_ticks = title_ns as f64 / setup.scale as f64;
        info.get_mut(at..at + 8)
            .ok_or_else(unreadable)?
            .copy_from_slice(&duration_ticks.to_be_bytes());
        let mut buf = vec![];
        ebml::put_master_crc(&mut buf, id::INFO, &info);
        w.patch(setup.info_at, &buf)?;
        w.patch(setup.seg0_at, &join::seek_head(&seeks))?;
        w.w.flush().map_err(join::out_err)?;
        w.w.get_mut().sync().map_err(join::out_err)?;

        let flags = track_flags(setup.tracks.iter().map(|t| t.kind), &self.plan);
        Ok(AppendReport {
            timestamp_scale: setup.scale,
            items: self.plan.items.len(),
            duration_ns: title_ns as u64,
            tracks: setup
                .tracks
                .iter()
                .zip(&self.states)
                .enumerate()
                .map(|(j, (t, s))| AppendTrackReport {
                    number: j as u64 + 1,
                    uid: j as u64 + 1,
                    kind: t.kind,
                    codec_id: String::from_utf8_lossy(trim_nul(&t.codec_id)).into_owned(),
                    language: self.plan.tracks[j].language.clone(),
                    default: flags[j].0,
                    forced: flags[j].1,
                    packets: s.packets,
                    first_timestamp: s.first,
                    last_timestamp: s.last,
                    end_ns: s.end_ns,
                    pgs: (t.class == Class::Pgs).then(|| PgsTrackScan {
                        forced: PgsForcedScan::from_counts(s.pgs_shown, s.pgs_forced),
                        malformed_blocks: s.pgs_malformed,
                    }),
                    dolby_vision: match (&self.layers, &setup.dv) {
                        (Some(l), Some(dv)) if l.track == j => Some(DolbyVisionReport {
                            profile: dovi::PROFILE,
                            level: dv.level,
                            access_units: s.packets,
                        }),
                        _ => None,
                    },
                })
                .collect(),
            seams: self.seams,
            clusters: live.clusters.count,
            cue_points,
            chapters: self.plan.chapters.len(),
            tags: wrote_tags,
            bytes,
        })
    }

    fn append_item<S: InputSource + ?Sized>(
        &mut self,
        piece: &S,
        later: &[(usize, TrackEntry)],
    ) -> Result<(), JoinError> {
        let k = self.next;
        let input = InputRef::PlayItem(k);
        let mut reader = join::open(piece, input, &self.plan.limits)?;
        let header = std::mem::take(&mut reader.header);
        let first_item = self.live.is_none();
        if first_item {
            self.start(&header, input, later)?;
        } else {
            self.check_item(k, &header, input)?;
        }
        let dv = match &self.layers {
            Some(l) => Some(dv_item(l, &self.plan.items[k], k, &header)?.0),
            None => None,
        };
        drop(header);

        let Self {
            plan,
            starts,
            out,
            live,
            states,
            seams,
            record,
            fingerprint,
            ..
        } = self;
        let Some(live) = live.as_mut() else {
            return Err(JoinError::JobOutOfBounds);
        };
        let item = &plan.items[k];
        let tracks = &live.setup.tracks;
        let map: HashMap<u64, usize> = item
            .tracks
            .iter()
            .enumerate()
            .filter_map(|(j, n)| n.map(|n| (n, j)))
            .collect();
        let scale = live.setup.scale;
        let s = i128::from(scale);
        let in45 = item.in_time.0;
        let out45 = item.out_time.0;
        let (tk, tk1) = (starts[k], starts[k + 1]);
        let delta = to_i64(div_round(x9(tk) - x9(in45), 9 * s))?;
        let tk_ticks = to_i64(div_round(x9(tk), 9 * s))?;
        let tk1_ticks = to_i64(div_round(x9(tk1), 9 * s))?;
        let tk_ns = to_i64(div_round(x9(tk), 9))?;
        let tk1_ns = to_i64(div_round(x9(tk1), 9))?;
        let cues_before = live.clusters.cues.len();
        let mut sink = Sink {
            w: out,
            clusters: &mut live.clusters,
            scale: to_i64(s)?,
            input,
        };
        let shift = |ts: i64| {
            ts.checked_add(delta).ok_or(JoinError::TimestampOutOfRange {
                input,
                timestamp: ts,
            })
        };
        let mut its: Vec<ItemTrack> = (0..tracks.len()).map(|_| ItemTrack::default()).collect();
        let window = Window {
            scale,
            in45,
            out45,
            delta,
            input,
            item: k,
            dv: dv.as_ref(),
        };
        let mut pairer = dv.as_ref().map(|d| Pairer::new(d, k));
        let mut units = vec![];

        while let Some(b) = reader.next_block().map_err(|e| e.with(input))? {
            if let (Some(p), Some(d)) = (pairer.as_mut(), dv.as_ref())
                && (b.track == p.base || b.track == p.el)
            {
                p.offer(b, &mut units)?;
                let j = d.track;
                for u in units.drain(..) {
                    dv_unit(
                        &mut sink,
                        &mut states[j],
                        &mut its[j],
                        j,
                        &tracks[j],
                        &window,
                        u,
                    )?;
                }
                continue;
            }
            let Some(&j) = map.get(&b.track) else {
                continue;
            };
            let t = &tracks[j];
            let it = &mut its[j];
            let st = &mut states[j];
            match t.class {
                Class::Video => video_unit(&mut sink, st, it, j, t, &window, b, None)?,
                Class::Audio => {
                    if let Some(prev) = it.seen
                        && b.ts > prev
                    {
                        it.step_ns = Some((b.ts - prev).saturating_mul(sink.scale));
                    }
                    it.seen = Some(b.ts);
                    if let (Some(lp), None) = (it.last_piece_ts, it.last_dur_ns)
                        && b.ts > lp
                    {
                        it.last_dur_ns = Some((b.ts - lp).saturating_mul(sink.scale));
                    }
                    let truehd = t.codec_id == b"A_TRUEHD";
                    if !at_or_after(b.ts, scale, in45) {
                        if truehd && it.first.is_none() {
                            it.lead = truehd_major_sync(&b).then_some(b);
                        }
                        continue;
                    }
                    if at_or_after(b.ts, scale, out45) {
                        continue;
                    }
                    let ts = shift(b.ts)?;
                    let start_ns = ts.saturating_mul(sink.scale);
                    if it.first.is_none() {
                        // The item's first kept frame: drop what would
                        // overlap the frames earlier items kept.
                        let overlaps = st
                            .prev_end_ns
                            .is_some_and(|pe| start_ns.saturating_add(sink.scale) < pe);
                        if overlaps || st.written.is_some_and(|w| ts < w) {
                            if truehd && truehd_major_sync(&b) {
                                it.lead = Some(b);
                            }
                            continue;
                        }
                    } else if let Some(w) = st.written
                        && ts < w
                    {
                        return Err(JoinError::AppendNotMonotonic {
                            item: k,
                            track: j as u64 + 1,
                            previous: w,
                            timestamp: ts,
                        });
                    }
                    if let Some(lead) = it.lead.take()
                        && it.first.is_none()
                        && !truehd_major_sync(&b)
                    {
                        // TrueHD decodes only from a major sync. When the
                        // item's first unit is not one, the major sync just
                        // before the in-time (less than one 0.83 ms unit
                        // before it) is kept too, at the item's start, so
                        // the units up to the next major sync are not lost.
                        let at = shift(lead.ts)?
                            .max(tk_ticks)
                            .max(st.written.unwrap_or(i64::MIN))
                            .min(ts);
                        let d = block_dur_ns(&lead, t.default_duration_ns, scale);
                        it.first = Some(at);
                        it.last_start = Some(at);
                        sink.emit(st, j, lead, at, d.unwrap_or(0))?;
                    }
                    let d = block_dur_ns(&b, t.default_duration_ns, scale);
                    if let Some(prev) = it.last_start {
                        it.step(prev, ts);
                    }
                    it.first.get_or_insert(ts);
                    it.last_start = Some(ts);
                    it.last_piece_ts = Some(b.ts);
                    it.last_dur_ns = d;
                    sink.emit(st, j, b, ts, d.unwrap_or(0))?;
                }
                Class::Pgs => {
                    if !at_or_after(b.ts, scale, in45) {
                        let comp = pgs::last_composition(b.data());
                        if comp.is_some_and(|c| c.self_contained()) {
                            it.chain.clear();
                            it.chain_bytes = 0;
                        } else if it.chain.is_empty() {
                            continue;
                        }
                        let len = b.payload.len() + b.extra.len();
                        if it.chain.len() >= CARRY_MAX_BLOCKS
                            || it.chain_bytes + len > CARRY_MAX_BYTES
                        {
                            return Err(JoinError::JobOutOfBounds);
                        }
                        it.chain_bytes += len;
                        it.chain.push(b);
                        continue;
                    }
                    if at_or_after(b.ts, scale, out45) {
                        continue;
                    }
                    let ts = shift(b.ts)?;
                    if !it.decided {
                        carry(&mut sink, st, j, it, Some((ts, &b)), tk_ticks)?;
                    }
                    let mut scan = PgsForcedScan::default();
                    match scan.add_packet(b.data()) {
                        Ok(()) => {
                            st.pgs_shown += scan.compositions_shown();
                            st.pgs_forced += scan.compositions_forced();
                        }
                        Err(_) => st.pgs_malformed += 1,
                    }
                    if let Some(c) = pgs::last_composition(b.data()) {
                        it.on_screen = (c.objects > 0).then_some(c);
                    }
                    let d = block_dur_ns(&b, t.default_duration_ns, scale);
                    it.first.get_or_insert(ts);
                    sink.emit(st, j, b, ts, d.unwrap_or(0))?;
                }
                Class::Other => {
                    if !at_or_after(b.ts, scale, in45) || at_or_after(b.ts, scale, out45) {
                        continue;
                    }
                    let ts = shift(b.ts)?;
                    let d = block_dur_ns(&b, t.default_duration_ns, scale);
                    it.first.get_or_insert(ts);
                    sink.emit(st, j, b, ts, d.unwrap_or(0))?;
                }
            }
        }
        drop(reader);
        if let (Some(p), Some(d)) = (pairer.as_mut(), dv.as_ref()) {
            p.finish(&mut units);
            let j = d.track;
            for u in units.drain(..) {
                dv_unit(
                    &mut sink,
                    &mut states[j],
                    &mut its[j],
                    j,
                    &tracks[j],
                    &window,
                    u,
                )?;
            }
        }

        // ---- the item's end
        for (j, t) in tracks.iter().enumerate() {
            if t.class != Class::Pgs || item.tracks[j].is_none() {
                continue;
            }
            let (it, st) = (&mut its[j], &mut states[j]);
            if !it.decided {
                carry(&mut sink, st, j, it, None, tk_ticks)?;
            }
            if let Some(c) = it.on_screen.take() {
                let clear = Block {
                    track: 0,
                    ts: tk1_ticks,
                    key: true,
                    simple: true,
                    flags: 0x80,
                    payload: pgs::clear_display_set(&c),
                    body: 0,
                    extra: vec![],
                    duration: None,
                };
                sink.emit(st, j, clear, tk1_ticks, 0)?;
            }
        }
        let scale_ns = sink.scale;
        sink.clusters.close(sink.w)?;

        // ---- the seam check
        let seamless = k > 0 && item.connection.is_seamless();
        let mut item_seams = vec![];
        for (j, t) in tracks.iter().enumerate() {
            if item.tracks[j].is_none() {
                continue;
            }
            // A track no earlier item carried, or that the item before did
            // not carry, starts afresh here: its gap is the disc's.
            let resumed = k > 0 && plan.items[k - 1].tracks[j].is_none();
            let (it, st) = (&mut its[j], &mut states[j]);
            let (start, end) = match t.class {
                Class::Video => {
                    it.step_shown(0);
                    if t.default_duration_ns.is_none()
                        && let (Some(m), Some(s2)) = (it.max_pts, it.second_pts)
                    {
                        st.frame_ns = Some((m - s2).saturating_mul(scale_ns));
                    }
                    let frame = frame_ns(t, st).unwrap_or(0);
                    (
                        it.first.map(|f| f.saturating_mul(scale_ns)),
                        it.max_pts
                            .map(|m| m.saturating_mul(scale_ns).saturating_add(frame)),
                    )
                }
                Class::Audio => {
                    if t.default_duration_ns.is_none() && it.step_ns.is_some() {
                        st.frame_ns = it.step_ns;
                    }
                    let last = it.last_dur_ns.or(it.step_ns).or(st.frame_ns).unwrap_or(0);
                    (
                        it.first.map(|f| f.saturating_mul(scale_ns)),
                        it.last_start
                            .map(|s1| s1.saturating_mul(scale_ns).saturating_add(last)),
                    )
                }
                Class::Pgs | Class::Other => continue,
            };
            let base = if k == 0 {
                0
            } else {
                st.prev_end_ns.unwrap_or(tk_ns)
            };
            let gap_ns = start.unwrap_or(tk1_ns).saturating_sub(base);
            let (overlap, gap) = seam_bounds(
                t.class,
                seamless,
                frame_ns(t, st),
                scale_ns,
                &plan.tolerance,
            );
            if !resumed && (gap_ns < -overlap || gap_ns > gap) {
                return Err(JoinError::AppendSeamCheckFailed {
                    seam: k,
                    track: j as u64 + 1,
                    gap_ns,
                    allowed_overlap_ns: overlap,
                    allowed_gap_ns: gap,
                });
            }
            // A track the seam check let through (a short item at a cut)
            // still needs a frame in the item.
            if it.first.is_none() {
                return Err(JoinError::AppendFramesMissing {
                    item: k,
                    track: j as u64 + 1,
                    expected_ns: tk_ns,
                    found_ns: None,
                    allowed_ns: 0,
                });
            }
            if let Some((due, found, allowed)) = it.missing(t.class) {
                return Err(JoinError::AppendFramesMissing {
                    item: k,
                    track: j as u64 + 1,
                    expected_ns: due.saturating_mul(scale_ns),
                    found_ns: Some(found.saturating_mul(scale_ns)),
                    allowed_ns: allowed.saturating_mul(scale_ns),
                });
            }
            // Video runs to the item's end: a lost last frame leaves more
            // than one step to it, which a cut's seam tolerance would hide.
            if t.class == Class::Video
                && let (Some(min), Some(last)) = (it.min_step, it.max_pts)
            {
                let allowed = it.video_step_allowed(min);
                if tk1_ticks.saturating_sub(last) > allowed {
                    return Err(JoinError::AppendFramesMissing {
                        item: k,
                        track: j as u64 + 1,
                        expected_ns: last.saturating_add(min).saturating_mul(scale_ns),
                        found_ns: Some(tk1_ns),
                        allowed_ns: allowed.saturating_mul(scale_ns),
                    });
                }
            }
            item_seams.push((j as u64 + 1, gap_ns));
            if let Some(e) = end {
                st.prev_end_ns = Some(e);
                st.end_ns = Some(st.end_ns.map_or(e, |x| x.max(e)));
            }
        }

        // ---- durable, then recorded
        out.w.flush().map_err(join::out_err)?;
        out.w.get_mut().sync().map_err(join::out_err)?;
        let mut bytes = vec![];
        if first_item {
            frame_entry(&mut bytes, &encode_setup(&live.setup, fingerprint));
        }
        frame_entry(
            &mut bytes,
            &encode_item(
                k,
                out.pos,
                live.clusters.count,
                &live.clusters.cues[cues_before..],
                states,
                &item_seams,
            ),
        );
        record.write_all(&bytes).map_err(record_io)?;
        record.flush().map_err(record_io)?;
        record.sync().map_err(record_io)?;
        seams.extend(item_seams.into_iter().map(|(track, gap_ns)| SeamGap {
            seam: k,
            track,
            gap_ns,
        }));
        self.next += 1;
        Ok(())
    }

    /// Writes the header from the first item's piece.
    fn start(
        &mut self,
        h: &Header,
        input: InputRef,
        later: &[(usize, TrackEntry)],
    ) -> Result<(), JoinError> {
        let plan = &self.plan;
        let scale = h.timestamp_scale;
        if scale == 0 || scale > MAX_SCALE {
            return Err(JoinError::Malformed {
                input,
                at: 0,
                what: Malformation::BadHeader,
            });
        }
        let by_number: HashMap<u64, &TrackEntry> = h.tracks.iter().map(|t| (t.number, t)).collect();
        let mut entries = vec![];
        let mut tracks = vec![];
        for (j, n) in plan.items[0].tracks.iter().enumerate() {
            // A track the first piece does not carry takes its entry from
            // the first piece that does.
            let found = match n {
                Some(n) => by_number.get(n).copied(),
                None => later.iter().find(|(t, _)| *t == j).map(|(_, e)| e),
            };
            let Some(e) = found else {
                return Err(JoinError::AppendTrackMismatch {
                    item: 0,
                    track: j as u64 + 1,
                    what: TrackMismatch::Missing,
                });
            };
            entries.push(e);
            tracks.push(OutTrack {
                kind: e.kind,
                class: Class::of(e),
                codec_id: e.codec_id.clone(),
                private: child_hash(e, &[id::CODEC_PRIVATE]),
                format: child_hash(e, &[id::VIDEO, id::AUDIO]),
                default_duration_ns: e.default_duration_ns,
                source_uid: e.uid,
            });
        }
        if let Some(f) = plan.forced_subtitle
            && tracks[f].kind != TRACK_TYPE_SUBTITLE
        {
            return Err(plan_fault(PlanFault::ForcedTrack));
        }
        // The Dolby Vision track: its output index, its configuration
        // mappings, and what later items must match.
        let dv = match &self.layers {
            Some(l) => {
                let (d, base, el) = dv_item(l, &plan.items[0], 0, h)?;
                let level = dv_level(base)?;
                let setup = DvSetup {
                    level,
                    el_private: child_hash(el, &[id::CODEC_PRIVATE]),
                    el_format: child_hash(el, &[id::VIDEO, id::AUDIO]),
                };
                let mappings = dv_mappings(level, codec_private(el).unwrap_or_default());
                Some((d.track, mappings, setup))
            }
            None => None,
        };
        let flags = track_flags(tracks.iter().map(|t| t.kind), plan);

        let w = &mut self.out;
        let mut ebml_head = vec![];
        ebml::put_uint(&mut ebml_head, id::EBML_VERSION, 1);
        ebml::put_uint(&mut ebml_head, id::EBML_READ_VERSION, 1);
        ebml::put_uint(&mut ebml_head, id::EBML_MAX_ID_LENGTH, 4);
        ebml::put_uint(&mut ebml_head, id::EBML_MAX_SIZE_LENGTH, 8);
        ebml::put_elem(&mut ebml_head, id::DOC_TYPE, b"matroska");
        ebml::put_uint(
            &mut ebml_head,
            id::DOC_TYPE_VERSION,
            h.doc_type_version.max(4),
        );
        ebml::put_uint(
            &mut ebml_head,
            id::DOC_TYPE_READ_VERSION,
            h.doc_type_read_version.max(2),
        );
        let mut buf = vec![];
        ebml::put_elem(&mut buf, id::EBML, &ebml_head);
        ebml::put_id(&mut buf, id::SEGMENT);
        w.put(&buf)?;
        let seg_size_at = w.pos;
        w.put(&ebml::SIZE8_UNKNOWN)?;
        let seg0_at = w.pos;
        w.put(&ebml::void(SEEKHEAD_RESERVE))?;
        let mut seeks: Vec<(u32, u64)> = vec![];

        seeks.push((id::INFO, w.pos - seg0_at));
        let mut info = vec![];
        ebml::put_uint(&mut info, id::TIMESTAMP_SCALE, scale);
        if let Some(t) = &plan.title {
            ebml::put_elem(&mut info, id::TITLE, t.as_bytes());
        }
        ebml::put_elem(&mut info, id::MUXING_APP, WRITING_APP.as_bytes());
        ebml::put_elem(&mut info, id::WRITING_APP, WRITING_APP.as_bytes());
        let dur_in_info = info.len() as u64 + 3; // Duration id (2) + size (1)
        ebml::put_float(&mut info, id::DURATION, 0.0);
        let mut buf = vec![];
        ebml::put_master_crc(&mut buf, id::INFO, &info);
        let info_at = w.pos;
        w.put(&buf)?;

        seeks.push((id::TRACKS, w.pos - seg0_at));
        let mut tracks_payload = vec![];
        for (j, e) in entries.iter().enumerate() {
            let mut te = vec![];
            ebml::put_uint(&mut te, id::TRACK_NUMBER, j as u64 + 1);
            ebml::put_uint(&mut te, id::TRACK_UID, j as u64 + 1);
            let dv_track = dv.as_ref().filter(|(t, _, _)| *t == j);
            let private = plan.tracks[j].codec_private.as_deref();
            for (cid, p) in &e.children {
                if matches!(
                    *cid,
                    id::LANGUAGE | id::LANGUAGE_BCP47 | id::FLAG_DEFAULT | id::FLAG_FORCED
                ) || (dv_track.is_some() && *cid == id::BLOCK_ADDITION_MAPPING)
                    || (private.is_some() && *cid == id::CODEC_PRIVATE)
                {
                    continue;
                }
                ebml::put_elem(&mut te, *cid, p);
            }
            if let Some(private) = private {
                ebml::put_elem(&mut te, id::CODEC_PRIVATE, private);
            }
            if let Some((_, mappings, _)) = dv_track {
                te.extend_from_slice(mappings);
            }
            let (default, forced) = flags[j];
            ebml::put_uint(&mut te, id::FLAG_DEFAULT, u64::from(default));
            if forced {
                ebml::put_uint(&mut te, id::FLAG_FORCED, 1);
            }
            ebml::put_elem(&mut te, id::LANGUAGE, plan.tracks[j].language.as_bytes());
            ebml::put_elem(&mut tracks_payload, id::TRACK_ENTRY, &te);
        }
        let mut buf = vec![];
        ebml::put_master_crc(&mut buf, id::TRACKS, &tracks_payload);
        w.put(&buf)?;

        if !plan.chapters.is_empty() {
            seeks.push((id::CHAPTERS, w.pos - seg0_at));
            let mut buf = vec![];
            ebml::put_master_crc(&mut buf, id::CHAPTERS, &chapters_payload(plan));
            w.put(&buf)?;
        }

        let setup = Setup {
            scale,
            seg_size_at,
            seg0_at,
            info_at,
            dur_in_info,
            info,
            seeks,
            tracks,
            tags: h.tags.clone(),
            dv: dv.map(|(_, _, setup)| setup),
        };
        self.live = Some(Live {
            clusters: clusters_for(&setup, &self.plan.limits, 0, vec![]),
            setup,
        });
        Ok(())
    }

    /// Checks a later item's piece against the first item's.
    fn check_item(&self, k: usize, h: &Header, input: InputRef) -> Result<(), JoinError> {
        let Some(live) = &self.live else {
            return Err(JoinError::JobOutOfBounds);
        };
        if h.timestamp_scale != live.setup.scale {
            return Err(JoinError::TimestampScaleMismatch {
                input,
                scale: h.timestamp_scale,
                expected: live.setup.scale,
            });
        }
        let by_number: HashMap<u64, &TrackEntry> = h.tracks.iter().map(|t| (t.number, t)).collect();
        for (j, (n, t)) in self.plan.items[k]
            .tracks
            .iter()
            .zip(&live.setup.tracks)
            .enumerate()
        {
            let Some(n) = n else {
                continue;
            };
            let what = match by_number.get(n) {
                None => Some(TrackMismatch::Missing),
                Some(e) if e.kind != t.kind => Some(TrackMismatch::Kind),
                Some(e) if e.codec_id != t.codec_id => Some(TrackMismatch::CodecId),
                Some(e) if child_hash(e, &[id::CODEC_PRIVATE]) != t.private => {
                    Some(TrackMismatch::CodecPrivate)
                }
                Some(e) if child_hash(e, &[id::VIDEO, id::AUDIO]) != t.format => {
                    Some(TrackMismatch::Format)
                }
                Some(_) => None,
            };
            if let Some(what) = what {
                return Err(JoinError::AppendTrackMismatch {
                    item: k,
                    track: j as u64 + 1,
                    what,
                });
            }
        }
        if let (Some(l), Some(dv)) = (&self.layers, &live.setup.dv) {
            let (_, _, el) = dv_item(l, &self.plan.items[k], k, h)?;
            let what = if child_hash(el, &[id::CODEC_PRIVATE]) != dv.el_private {
                Some(TrackMismatch::CodecPrivate)
            } else if child_hash(el, &[id::VIDEO, id::AUDIO]) != dv.el_format {
                Some(TrackMismatch::Format)
            } else {
                None
            };
            if let Some(what) = what {
                return Err(dv_mismatch(
                    k,
                    None,
                    DvLayerMismatch::EnhancementTrack(what),
                ));
            }
        }
        Ok(())
    }
}

/// Appends every piece of `plan`, in order, from the item the record says
/// comes next, and finishes. `pieces[k]` is play item `k`'s piece; pieces
/// before the next item are not read.
pub fn append_all<S: InputSource, O: WorkingFile, Rec: WorkingFile>(
    plan: AppendPlan,
    pieces: &[S],
    output: O,
    record: Rec,
) -> Result<AppendReport, JoinError> {
    append_all_layered(plan, None, pieces, output, record)
}

/// [`append_all`] with the Dolby Vision layers of
/// [`Appender::open_layered`].
pub fn append_all_layered<S: InputSource, O: WorkingFile, Rec: WorkingFile>(
    plan: AppendPlan,
    layers: Option<DolbyVisionLayers>,
    pieces: &[S],
    output: O,
    record: Rec,
) -> Result<AppendReport, JoinError> {
    if pieces.len() != plan.items.len() {
        return Err(plan_fault(PlanFault::ItemCount));
    }
    let mut a = Appender::open_layered(plan, layers, output, record)?;
    if a.next_item() == Some(0) {
        let later = later_entries(&a.plan, pieces)?;
        a.append_first(&pieces[0], &later)?;
    }
    while let Some(k) = a.next_item() {
        a.append(&pieces[k])?;
    }
    a.finish()
}

/// For each output track the first item does not carry, the TrackEntry of
/// the first piece that does: what the title's header writes for it.
fn later_entries<S: InputSource>(
    plan: &AppendPlan,
    pieces: &[S],
) -> Result<Vec<(usize, TrackEntry)>, JoinError> {
    let mut later = vec![];
    for (j, n) in plan.items[0].tracks.iter().enumerate() {
        if n.is_some() {
            continue;
        }
        let Some((k, n)) = plan
            .items
            .iter()
            .enumerate()
            .find_map(|(k, it)| it.tracks[j].map(|n| (k, n)))
        else {
            return Err(plan_fault(PlanFault::TrackNotCarried { track: j }));
        };
        let input = InputRef::PlayItem(k);
        let reader = join::open(&pieces[k], input, &plan.limits)?;
        let Some(e) = reader.header.tracks.iter().find(|t| t.number == n) else {
            return Err(JoinError::AppendTrackMismatch {
                item: k,
                track: j as u64 + 1,
                what: TrackMismatch::Missing,
            });
        };
        later.push((j, e.clone()));
    }
    Ok(later)
}

/// A track of a piece, as its header states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceTrack {
    /// The TrackNumber.
    pub number: u64,
    /// The CodecID, as written.
    pub codec_id: String,
}

/// The tracks a piece's header lists, in header order. Reads the header
/// only.
pub fn piece_tracks<S: InputSource + ?Sized>(
    source: &S,
    limits: &JoinLimits,
) -> Result<Vec<PieceTrack>, JoinError> {
    let reader = join::open(source, InputRef::Source, limits)?;
    Ok(reader
        .header
        .tracks
        .iter()
        .map(|track| PieceTrack {
            number: track.number,
            codec_id: String::from_utf8_lossy(&track.codec_id).into_owned(),
        })
        .collect())
}

/// The forced scan of every block of track `track` (its TrackNumber) in a
/// piece, whatever the track's codec.
pub fn scan_pgs_track<S: InputSource + ?Sized>(
    source: &S,
    track: u64,
    limits: &JoinLimits,
) -> Result<PgsTrackScan, JoinError> {
    let input = InputRef::Source;
    let mut r = join::open(source, input, limits)?;
    let mut out = PgsTrackScan::default();
    while let Some(b) = r.next_block().map_err(|e| e.with(input))? {
        if b.track == track && out.forced.add_packet(b.data()).is_err() {
            out.malformed_blocks += 1;
        }
    }
    Ok(out)
}

/// Writes rebased blocks into the clusters and keeps the track's state.
struct Sink<'a, O: Write + Seek> {
    w: &'a mut Out<O>,
    clusters: &'a mut Clusters,
    scale: i64,
    input: InputRef,
}

impl<O: Write + Seek> Sink<'_, O> {
    fn emit(
        &mut self,
        st: &mut TrackState,
        j: usize,
        mut b: Block,
        ts: i64,
        dur_ns: i64,
    ) -> Result<(), JoinError> {
        b.ts = ts;
        self.clusters.write(self.w, j as u64 + 1, &b, self.input)?;
        st.packets += 1;
        st.first = Some(st.first.map_or(ts, |f| f.min(ts)));
        st.last = Some(st.last.map_or(ts, |l| l.max(ts)));
        st.written = Some(ts);
        let end = ts.saturating_mul(self.scale).saturating_add(dur_ns);
        st.end_ns = Some(st.end_ns.map_or(end, |e| e.max(end)));
        Ok(())
    }
}

/// Decides whether to write the display sets before the item's in-time
/// again at its start, and does. `first` is the item's first kept display
/// set and its output timestamp; `at` is the item's start in output ticks.
fn carry<O: Write + Seek>(
    sink: &mut Sink<'_, O>,
    st: &mut TrackState,
    j: usize,
    it: &mut ItemTrack,
    first: Option<(i64, &Block)>,
    at: i64,
) -> Result<(), JoinError> {
    it.decided = true;
    let chain = std::mem::take(&mut it.chain);
    it.chain_bytes = 0;
    let Some(showing) = chain
        .iter()
        .rev()
        .find_map(|b| pgs::last_composition(b.data()))
    else {
        return Ok(());
    };
    if showing.objects == 0 {
        return Ok(());
    }
    if let Some((ts, b)) = first
        && ts <= at
        && pgs::last_composition(b.data()).is_some_and(|c| c.self_contained())
    {
        return Ok(());
    }
    for b in chain {
        sink.emit(st, j, b, at, 0)?;
    }
    it.on_screen = Some(showing);
    Ok(())
}

/// Where an item's window lies on its piece's clock and how its packets
/// move onto the title's.
struct Window<'a> {
    scale: u64,
    in45: u64,
    out45: u64,
    delta: i64,
    input: InputRef,
    item: usize,
    dv: Option<&'a DvItem>,
}

/// One block of a video track through the video trim rules; `el` is the
/// enhancement layer block at its timestamp on the Dolby Vision track,
/// merged in when the block is written.
#[allow(clippy::too_many_arguments)]
fn video_unit<O: Write + Seek>(
    sink: &mut Sink<'_, O>,
    st: &mut TrackState,
    it: &mut ItemTrack,
    j: usize,
    t: &OutTrack,
    w: &Window<'_>,
    b: Block,
    el: Option<Block>,
) -> Result<(), JoinError> {
    if it.ended {
        return Ok(());
    }
    if !it.started {
        if !(b.key && at_or_after(b.ts, w.scale, w.in45)) {
            return Ok(());
        }
        it.started = true;
        it.key_pts = b.ts;
    }
    if b.ts < it.key_pts {
        return Ok(());
    }
    if at_or_after(b.ts, w.scale, w.out45) {
        if it.held.len() >= VIDEO_HOLD {
            it.held.clear();
            it.ended = true;
        } else {
            it.held.push((b, el));
        }
        return Ok(());
    }
    for (h, e) in std::mem::take(&mut it.held).into_iter().chain([(b, el)]) {
        let h = match w.dv {
            Some(d) if d.track == j => merge_unit(w, d, h, e)?,
            _ => h,
        };
        let ts =
            h.ts.checked_add(w.delta)
                .ok_or(JoinError::TimestampOutOfRange {
                    input: w.input,
                    timestamp: h.ts,
                })?;
        let d = block_dur_ns(&h, t.default_duration_ns, w.scale);
        let h_ts = h.ts;
        sink.emit(st, j, h, ts, d.unwrap_or(0))?;
        // A frame presented at or after the out-time is the next item's
        // (kept only as a reference): the seam check judges it.
        if !at_or_after(h_ts, w.scale, w.out45) {
            it.present(ts);
        }
        it.first = Some(it.first.map_or(ts, |f| f.min(ts)));
        match it.max_pts {
            None => it.max_pts = Some(ts),
            Some(m) if ts > m => {
                it.second_pts = Some(m);
                it.max_pts = Some(ts);
            }
            Some(m) if ts < m && it.second_pts.is_none_or(|s2| ts > s2) => {
                it.second_pts = Some(ts);
            }
            Some(_) => {}
        }
    }
    Ok(())
}

/// One item's Dolby Vision layers as its piece declares them.
struct DvItem {
    /// The output track index.
    track: usize,
    /// The piece's TrackNumbers of the base and enhancement layers.
    base: u64,
    el: u64,
    /// Their NAL length sizes; the output keeps the base layer's.
    base_size: usize,
    el_size: usize,
}

fn dv_mismatch(item: usize, timestamp: Option<i64>, what: DvLayerMismatch) -> JoinError {
    JoinError::AppendDvLayerMismatch {
        item,
        timestamp,
        what,
    }
}

fn dv_malformed(item: usize, timestamp: Option<i64>, what: DvLayerMalformation) -> JoinError {
    JoinError::AppendDvLayerMalformed {
        item,
        timestamp,
        what,
    }
}

fn codec_private(e: &TrackEntry) -> Option<&[u8]> {
    e.children
        .iter()
        .find(|(c, _)| *c == id::CODEC_PRIVATE)
        .map(|(_, p)| p.as_slice())
}

/// Finds play item `k`'s two layers in its piece's header and reads their
/// NAL length sizes: (the layers, the base entry, the enhancement entry).
fn dv_item<'h>(
    layers: &DolbyVisionLayers,
    item: &PlayItem,
    k: usize,
    h: &'h Header,
) -> Result<(DvItem, &'h TrackEntry, &'h TrackEntry), JoinError> {
    let base = item.tracks[layers.track];
    let el = layers.enhancement_layer[k];
    let find = |n: u64| h.tracks.iter().find(|t| t.number == n);
    let Some(b) = base.and_then(find) else {
        return Err(JoinError::AppendTrackMismatch {
            item: k,
            track: layers.track as u64 + 1,
            what: TrackMismatch::Missing,
        });
    };
    let Some(e) = find(el) else {
        return Err(dv_mismatch(
            k,
            None,
            DvLayerMismatch::EnhancementTrack(TrackMismatch::Missing),
        ));
    };
    let hevc = |t: &TrackEntry| t.kind == 1 && trim_nul(&t.codec_id) == dovi::HEVC_CODEC;
    if !hevc(b) || !hevc(e) {
        return Err(dv_mismatch(k, None, DvLayerMismatch::NotHevc));
    }
    let size = |t: &TrackEntry| {
        codec_private(t)
            .and_then(dovi::hvcc_length_size)
            .ok_or_else(|| dv_malformed(k, None, DvLayerMalformation::CodecPrivate))
    };
    Ok((
        DvItem {
            track: layers.track,
            base: b.number,
            el,
            base_size: size(b)?,
            el_size: size(e)?,
        },
        b,
        e,
    ))
}

/// The Dolby Vision level of the base layer: its pixel size and frame
/// duration (DefaultDuration).
fn dv_level(b: &TrackEntry) -> Result<u8, JoinError> {
    let video = b
        .children
        .iter()
        .find(|(c, _)| *c == id::VIDEO)
        .map(|(_, p)| p.as_slice());
    let dim = |eid: u32| {
        video
            .and_then(|v| ebml::child(v, eid).ok().flatten())
            .and_then(ebml::parse_uint)
    };
    match (
        dim(id::PIXEL_WIDTH),
        dim(id::PIXEL_HEIGHT),
        b.default_duration_ns,
    ) {
        (Some(w), Some(h), Some(d)) => dovi::level(w, h, d),
        _ => None,
    }
    .ok_or_else(|| dv_malformed(0, None, DvLayerMalformation::BaseLayerFormat))
}

/// The Dolby Vision track's BlockAdditionMapping elements: its
/// configuration record ('dvcC') and the enhancement layer's HEVC
/// configuration ('hvcE').
fn dv_mappings(level: u8, el_hvcc: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    for (name, kind, data) in [
        (
            dovi::DVCC_NAME,
            dovi::BLOCK_ADD_ID_TYPE_DVCC,
            &dovi::dvcc(level)[..],
        ),
        (dovi::HVCE_NAME, dovi::BLOCK_ADD_ID_TYPE_HVCE, el_hvcc),
    ] {
        let mut m = vec![];
        ebml::put_elem(&mut m, id::BLOCK_ADD_ID_NAME, name.as_bytes());
        ebml::put_uint(&mut m, id::BLOCK_ADD_ID_TYPE, kind);
        ebml::put_elem(&mut m, id::BLOCK_ADD_ID_EXTRA_DATA, data);
        ebml::put_elem(&mut out, id::BLOCK_ADDITION_MAPPING, &m);
    }
    out
}

/// A kept base layer block with its enhancement layer merged in.
fn merge_unit(w: &Window<'_>, d: &DvItem, b: Block, el: Option<Block>) -> Result<Block, JoinError> {
    let ts = b.ts;
    let Some(e) = el else {
        return Err(dv_mismatch(
            w.item,
            Some(ts),
            DvLayerMismatch::MissingEnhancement,
        ));
    };
    if (b.flags | e.flags) & 0x06 != 0 {
        return Err(dv_malformed(w.item, Some(ts), DvLayerMalformation::Lacing));
    }
    let data = dovi::merge(b.data(), d.base_size, e.data(), d.el_size)
        .map_err(|what| dv_malformed(w.item, Some(ts), what))?;
    Ok(Block {
        payload: data,
        body: 0,
        ..b
    })
}

/// What pairing the two layers yields, in the base layer's order.
enum Unit {
    Pair(Block, Block),
    /// A base layer block with no enhancement layer block.
    Base(Block),
    /// An enhancement layer block with no base layer block.
    El(Block),
}

fn dv_unit<O: Write + Seek>(
    sink: &mut Sink<'_, O>,
    st: &mut TrackState,
    it: &mut ItemTrack,
    j: usize,
    t: &OutTrack,
    w: &Window<'_>,
    u: Unit,
) -> Result<(), JoinError> {
    match u {
        Unit::Pair(b, e) => video_unit(sink, st, it, j, t, w, b, Some(e)),
        Unit::Base(b) => video_unit(sink, st, it, j, t, w, b, None),
        // Inside the kept window (from the start key frame to the
        // out-time), an enhancement layer block needs its base layer block.
        Unit::El(e) => {
            if it.started && !it.ended && e.ts >= it.key_pts && !at_or_after(e.ts, w.scale, w.out45)
            {
                return Err(dv_mismatch(
                    w.item,
                    Some(e.ts),
                    DvLayerMismatch::MissingBase,
                ));
            }
            Ok(())
        }
    }
}

/// Pairs the two layers' blocks by timestamp. Both layers come in decode
/// order, frame for frame, interleaved in the piece but not necessarily
/// adjacent: a block waits here until the other layer's block at its
/// timestamp arrives. When it does, every block that waited before them
/// has no partner (the other layer has passed its timestamp) and goes out
/// alone, before the pair.
struct Pairer {
    base: u64,
    el: u64,
    item: usize,
    b: VecDeque<Block>,
    e: VecDeque<Block>,
}

impl Pairer {
    fn new(d: &DvItem, item: usize) -> Self {
        Self {
            base: d.base,
            el: d.el,
            item,
            b: VecDeque::new(),
            e: VecDeque::new(),
        }
    }

    fn offer(&mut self, blk: Block, out: &mut Vec<Unit>) -> Result<(), JoinError> {
        let is_base = blk.track == self.base;
        let other = if is_base { &self.e } else { &self.b };
        match other.iter().position(|x| x.ts == blk.ts) {
            Some(p) if is_base => {
                out.extend(self.b.drain(..).map(Unit::Base));
                out.extend(self.e.drain(..p).map(Unit::El));
                if let Some(e) = self.e.pop_front() {
                    out.push(Unit::Pair(blk, e));
                }
            }
            Some(p) => {
                out.extend(self.b.drain(..p).map(Unit::Base));
                out.extend(self.e.drain(..).map(Unit::El));
                if let Some(b) = self.b.pop_front() {
                    out.push(Unit::Pair(b, blk));
                }
            }
            None => {
                let ts = blk.ts;
                if is_base {
                    self.b.push_back(blk);
                } else {
                    self.e.push_back(blk);
                }
                let bytes: usize = self.b.iter().chain(&self.e).map(|x| x.payload.len()).sum();
                if self.b.len() + self.e.len() > DV_PAIR_BLOCKS || bytes > DV_PAIR_BYTES {
                    return Err(dv_mismatch(
                        self.item,
                        Some(ts),
                        DvLayerMismatch::PairingWindow,
                    ));
                }
            }
        }
        Ok(())
    }

    /// At the piece's end, every block still waiting has no partner.
    fn finish(&mut self, out: &mut Vec<Unit>) {
        out.extend(self.b.drain(..).map(Unit::Base));
        out.extend(self.e.drain(..).map(Unit::El));
    }
}

/// Checks the Dolby Vision layers against the plan.
fn validate_layers(plan: &AppendPlan, l: &DolbyVisionLayers) -> Result<(), JoinError> {
    if l.track >= plan.tracks.len() {
        return Err(plan_fault(PlanFault::DolbyVisionTrack));
    }
    if l.enhancement_layer.len() != plan.items.len() {
        return Err(plan_fault(PlanFault::DolbyVisionLayerMap {
            item: l.enhancement_layer.len().min(plan.items.len()),
        }));
    }
    for (k, (it, el)) in plan.items.iter().zip(&l.enhancement_layer).enumerate() {
        if it.tracks.contains(&Some(*el)) {
            return Err(plan_fault(PlanFault::DolbyVisionLayerMap { item: k }));
        }
    }
    Ok(())
}

/// The allowed (overlap, gap) at a seam, in ns.
fn seam_bounds(
    class: Class,
    seamless: bool,
    frame: Option<i64>,
    scale: i64,
    tol: &SeamTolerance,
) -> (i64, i64) {
    let cut = i64::try_from(tol.cut_max_gap_ns).unwrap_or(i64::MAX);
    match class {
        Class::Video => {
            let half = frame.map_or(scale, |f| ((f - 1) / 2).max(scale));
            (half, if seamless { half } else { cut })
        }
        _ => {
            let frame = frame.unwrap_or(0);
            let gap = if seamless {
                frame.saturating_add(scale - 1).max(scale)
            } else {
                cut
            };
            (scale, gap)
        }
    }
}

/// Whether a TrueHD access unit starts with a major sync, the only place
/// a decoder can start.
fn truehd_major_sync(b: &Block) -> bool {
    b.data().get(4..8) == Some(&[0xF8, 0x72, 0x6F, 0xBA])
}

/// One frame of a video or audio track, in ns.
fn frame_ns(t: &OutTrack, st: &TrackState) -> Option<i64> {
    t.default_duration_ns
        .and_then(|d| i64::try_from(d).ok())
        .or(st.frame_ns)
}

/// A block's duration in ns: its BlockDuration, else the track's
/// DefaultDuration per laced frame.
fn block_dur_ns(b: &Block, default_ns: Option<u64>, scale: u64) -> Option<i64> {
    if let Some(d) = b.duration {
        return i64::try_from(d.checked_mul(scale)?).ok();
    }
    let frames = if b.flags & 0x06 != 0 {
        b.data().first().map_or(1, |n| u64::from(*n) + 1)
    } else {
        1
    };
    i64::try_from(default_ns?.checked_mul(frames)?).ok()
}

/// A 45 kHz time in ns, times 9 (exact).
fn x9(t: u64) -> i128 {
    i128::from(t) * 200_000
}

/// `v / d` rounded to the nearest integer, halves away from zero; `d > 0`.
fn div_round(v: i128, d: i128) -> i128 {
    if v >= 0 {
        (v + d / 2) / d
    } else {
        -((-v + d / 2) / d)
    }
}

fn to_i64(v: i128) -> Result<i64, JoinError> {
    i64::try_from(v).map_err(|_| plan_fault(PlanFault::TimelineTooLong))
}

/// Whether a packet at `p` ticks of `scale` ns is at or after the 45 kHz
/// time `t`, allowing half a tick for the copy pass's rounding.
fn at_or_after(p: i64, scale: u64, t: u64) -> bool {
    let s = i128::from(scale);
    18 * i128::from(p) * s + 9 * s >= 2 * x9(t)
}

/// (FlagDefault, FlagForced) per output track.
fn track_flags(kinds: impl Iterator<Item = u64>, plan: &AppendPlan) -> Vec<(bool, bool)> {
    let kinds: Vec<u64> = kinds.collect();
    let first_video = kinds.iter().position(|&k| k == 1);
    let first_audio = kinds.iter().position(|&k| k == 2);
    let audio_language = first_audio.map(|a| plan.tracks[a].language.as_str());
    (0..kinds.len())
        .map(|j| {
            let forced = plan.forced_subtitle == Some(j);
            let default = Some(j) == first_video
                || Some(j) == first_audio
                || (forced && audio_language == Some(plan.tracks[j].language.as_str()));
            (default, forced)
        })
        .collect()
}

fn chapters_payload(plan: &AppendPlan) -> Vec<u8> {
    let mut edition = vec![];
    for (i, m) in plan.chapters.iter().enumerate() {
        let mut atom = vec![];
        ebml::put_uint(&mut atom, id::CHAPTER_UID, i as u64 + 1);
        ebml::put_uint(
            &mut atom,
            id::CHAPTER_TIME_START,
            div_round(x9(m.at.0), 9) as u64,
        );
        let name = m
            .name
            .clone()
            .unwrap_or_else(|| format!("Chapter {:02}", i + 1));
        let mut display = vec![];
        ebml::put_elem(&mut display, id::CHAP_STRING, name.as_bytes());
        ebml::put_elem(&mut atom, id::CHAPTER_DISPLAY, &display);
        ebml::put_elem(&mut edition, id::CHAPTER_ATOM, &atom);
    }
    let mut out = vec![];
    ebml::put_elem(&mut out, id::EDITION_ENTRY, &edition);
    out
}

fn clusters_for(setup: &Setup, limits: &JoinLimits, count: u64, cues: Vec<Cue>) -> Clusters {
    Clusters {
        current: None,
        count,
        cues,
        cue_track: setup
            .tracks
            .iter()
            .position(|t| t.kind == 1)
            .map(|i| i as u64 + 1),
        subtitle: setup
            .tracks
            .iter()
            .map(|t| t.kind == TRACK_TYPE_SUBTITLE)
            .collect(),
        max_cues: limits.max_cue_points,
        max_ticks: i64::try_from((CLUSTER_MAX_NS / setup.scale).max(1)).unwrap_or(i64::MAX),
        seg0_at: setup.seg0_at,
    }
}

fn child_hash(e: &TrackEntry, ids: &[u32]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    for want in ids {
        match e.children.iter().find(|(c, _)| c == want) {
            Some((_, p)) => {
                h.update(&[1]);
                h.update(&(p.len() as u64).to_le_bytes());
                h.update(p);
            }
            None => {
                h.update(&[0]);
            }
        }
    }
    *h.finalize().as_bytes()
}

fn valid_language(l: &str) -> bool {
    !l.is_empty()
        && l.len() <= MAX_LANGUAGE
        && l.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

/// Checks the plan; returns T_k for every item and the title's length last.
fn validate(plan: &AppendPlan) -> Result<Vec<u64>, JoinError> {
    let l = &plan.limits;
    if plan.items.is_empty() || plan.items.len() > l.max_segments {
        return Err(plan_fault(PlanFault::ItemCount));
    }
    if plan.tracks.is_empty() || plan.tracks.len() > l.max_tracks {
        return Err(plan_fault(PlanFault::TrackCount));
    }
    for (j, t) in plan.tracks.iter().enumerate() {
        if !valid_language(&t.language) {
            return Err(plan_fault(PlanFault::Language { track: j }));
        }
        if t.codec_private
            .as_ref()
            .is_some_and(|private| private.len() > MAX_CODEC_PRIVATE)
        {
            return Err(plan_fault(PlanFault::CodecPrivate { track: j }));
        }
    }
    let mut starts = Vec::with_capacity(plan.items.len() + 1);
    let mut t = 0u64;
    starts.push(0);
    for (i, it) in plan.items.iter().enumerate() {
        if it.out_time.0 > MAX_TIME_45K {
            return Err(plan_fault(PlanFault::TimelineTooLong));
        }
        if it.in_time >= it.out_time {
            return Err(plan_fault(PlanFault::EmptyWindow { item: i }));
        }
        let mut seen = HashSet::with_capacity(it.tracks.len());
        if it.tracks.len() != plan.tracks.len()
            || !it.tracks.iter().flatten().all(|n| seen.insert(*n))
        {
            return Err(plan_fault(PlanFault::TrackMap { item: i }));
        }
        t += it.out_time.0 - it.in_time.0;
        if t > MAX_TIME_45K {
            return Err(plan_fault(PlanFault::TimelineTooLong));
        }
        starts.push(t);
    }
    if let Some(track) =
        (0..plan.tracks.len()).find(|&j| plan.items.iter().all(|it| it.tracks[j].is_none()))
    {
        return Err(plan_fault(PlanFault::TrackNotCarried { track }));
    }
    if plan.forced_subtitle.is_some_and(|f| f >= plan.tracks.len()) {
        return Err(plan_fault(PlanFault::ForcedTrack));
    }
    if plan.chapters.len() > MAX_CHAPTERS {
        return Err(plan_fault(PlanFault::Chapter {
            index: MAX_CHAPTERS,
        }));
    }
    let mut prev: Option<u64> = None;
    for (i, c) in plan.chapters.iter().enumerate() {
        if c.at.0 >= t
            || prev.is_some_and(|p| c.at.0 <= p)
            || c.name.as_ref().is_some_and(|n| n.len() > MAX_CHAPTER_NAME)
        {
            return Err(plan_fault(PlanFault::Chapter { index: i }));
        }
        prev = Some(c.at.0);
    }
    Ok(starts)
}

pub(crate) fn fingerprint(plan: &AppendPlan, layers: Option<&DolbyVisionLayers>) -> [u8; 32] {
    let mut w = W(MAGIC.to_vec());
    w.u64(plan.items.len() as u64);
    for it in &plan.items {
        w.u64(it.in_time.0);
        w.u64(it.out_time.0);
        w.u64(it.connection.code());
        w.u64(it.tracks.len() as u64);
        // Track numbers start at 1: 0 is a track the piece does not carry.
        for n in &it.tracks {
            w.u64(n.unwrap_or(0));
        }
    }
    w.u64(plan.tracks.len() as u64);
    for t in &plan.tracks {
        w.bytes(t.language.as_bytes());
        w.u8(u8::from(t.codec_private.is_some()));
        w.bytes(t.codec_private.as_deref().unwrap_or_default());
    }
    w.u64(plan.chapters.len() as u64);
    for c in &plan.chapters {
        w.u64(c.at.0);
        w.u8(u8::from(c.name.is_some()));
        w.bytes(c.name.as_deref().unwrap_or("").as_bytes());
    }
    w.opt_u64(plan.forced_subtitle.map(|f| f as u64));
    w.u8(u8::from(plan.title.is_some()));
    w.bytes(plan.title.as_deref().unwrap_or("").as_bytes());
    w.u64(plan.tolerance.cut_max_gap_ns);
    w.u64(plan.tolerance.end_max_short_ns);
    let l = &plan.limits;
    for v in [
        l.max_header_element_bytes,
        l.max_block_bytes,
        l.max_tracks as u64,
        l.max_segments as u64,
        l.max_side_pieces as u64,
        l.max_frames_per_segment as u64,
        l.max_cue_points as u64,
    ] {
        w.u64(v);
    }
    // Only a plan with layers adds them: a plan without keeps the
    // fingerprint it always had.
    if let Some(l) = layers {
        w.0.extend_from_slice(b"DOVI");
        w.u64(l.track as u64);
        w.u64(l.enhancement_layer.len() as u64);
        for n in &l.enhancement_layer {
            w.u64(*n);
        }
    }
    *blake3::hash(&w.0).as_bytes()
}

/// The largest record entry read: the setup's Info, seeks and tags, or an
/// item's cues, track states and seams.
fn max_entry_bytes(l: &JoinLimits) -> u64 {
    (l.max_cue_points as u64)
        .saturating_mul(64)
        .saturating_add((l.max_tracks as u64).saturating_mul(256))
        .saturating_add(l.max_header_element_bytes.saturating_mul(2))
        .saturating_add(1 << 16)
}

/// Appends `payload` framed: its length, the payload, its BLAKE3 hash.
fn frame_entry(out: &mut Vec<u8>, payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(blake3::hash(payload).as_bytes());
}

/// Reads as many bytes as `buf` holds or the input has; returns how many.
fn read_full(r: &mut impl Read, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(m) => n += m,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// The next entry's payload, or `None` at the end of the record or at an
/// entry that is torn, too large or fails its checksum.
fn read_entry(r: &mut impl Read, max: u64) -> io::Result<Option<Vec<u8>>> {
    let mut len = [0u8; 8];
    if read_full(r, &mut len)? < 8 {
        return Ok(None);
    }
    let len = u64::from_le_bytes(len);
    if len > max {
        return Ok(None);
    }
    let mut payload = vec![];
    if r.take(len).read_to_end(&mut payload)? as u64 != len {
        return Ok(None);
    }
    let mut sum = [0u8; 32];
    if read_full(r, &mut sum)? < 32 || blake3::hash(&payload).as_bytes() != &sum {
        return Ok(None);
    }
    Ok(Some(payload))
}

fn encode_setup(s: &Setup, fingerprint: &[u8; 32]) -> Vec<u8> {
    let mut w = W(vec![ENTRY_SETUP]);
    w.0.extend_from_slice(MAGIC);
    w.0.extend_from_slice(fingerprint);
    w.u64(s.scale);
    w.u64(s.seg_size_at);
    w.u64(s.seg0_at);
    w.u64(s.info_at);
    w.u64(s.dur_in_info);
    w.bytes(&s.info);
    w.u64(s.seeks.len() as u64);
    for (eid, pos) in &s.seeks {
        w.u64(u64::from(*eid));
        w.u64(*pos);
    }
    w.u64(s.tracks.len() as u64);
    for t in &s.tracks {
        w.u64(t.kind);
        w.u8(t.class.code());
        w.bytes(&t.codec_id);
        w.0.extend_from_slice(&t.private);
        w.0.extend_from_slice(&t.format);
        w.opt_u64(t.default_duration_ns);
        w.opt_u64(t.source_uid);
    }
    w.u8(u8::from(s.tags.is_some()));
    w.bytes(s.tags.as_deref().unwrap_or(&[]));
    if let Some(dv) = &s.dv {
        w.u8(dv.level);
        w.0.extend_from_slice(&dv.el_private);
        w.0.extend_from_slice(&dv.el_format);
    }
    w.0
}

fn decode_setup(
    b: &[u8],
    fingerprint: &[u8; 32],
    n_tracks: usize,
    dv: bool,
) -> Result<Setup, JoinError> {
    let mut r = R(b);
    if r.u8() != Some(ENTRY_SETUP) || r.take(8) != Some(&MAGIC[..]) {
        return Err(unreadable());
    }
    if r.take(32) != Some(&fingerprint[..]) {
        return Err(JoinError::AppendRecordMismatch {
            fault: RecordFault::OtherPlan,
        });
    }
    let s = (|| {
        let scale = r.u64()?;
        let seg_size_at = r.u64()?;
        let seg0_at = r.u64()?;
        let info_at = r.u64()?;
        let dur_in_info = r.u64()?;
        let info = r.bytes(1 << 20)?;
        let n = r.count(16)?;
        let seeks = (0..n)
            .map(|_| Some((r.u32()?, r.u64()?)))
            .collect::<Option<Vec<_>>>()?;
        let n = r.count(n_tracks)?;
        let tracks = (0..n)
            .map(|_| {
                Some(OutTrack {
                    kind: r.u64()?,
                    class: Class::from_code(r.u8()?)?,
                    codec_id: r.bytes(1 << 16)?,
                    private: r.hash()?,
                    format: r.hash()?,
                    default_duration_ns: r.opt_u64()?,
                    source_uid: r.opt_u64()?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let has_tags = r.bool()?;
        let tags = r.bytes(u64::MAX)?;
        let dv = if dv {
            Some(DvSetup {
                level: r.u8()?,
                el_private: r.hash()?,
                el_format: r.hash()?,
            })
        } else {
            None
        };
        Some(Setup {
            scale,
            seg_size_at,
            seg0_at,
            info_at,
            dur_in_info,
            info,
            seeks,
            tracks,
            tags: has_tags.then_some(tags),
            dv,
        })
    })()
    .ok_or_else(unreadable)?;
    if !r.0.is_empty()
        || s.tracks.len() != n_tracks
        || s.scale == 0
        || s.scale > MAX_SCALE
        || s.dur_in_info.saturating_add(8) > s.info.len() as u64
    {
        return Err(unreadable());
    }
    Ok(s)
}

/// One decoded item entry.
struct ItemEntry {
    item: usize,
    out_len: u64,
    clusters: u64,
    cues: Vec<Cue>,
    tracks: Vec<TrackState>,
    /// (output track number, gap ns)
    seams: Vec<(u64, i64)>,
}

fn encode_item(
    item: usize,
    out_len: u64,
    clusters: u64,
    cues: &[Cue],
    tracks: &[TrackState],
    seams: &[(u64, i64)],
) -> Vec<u8> {
    let mut w = W(vec![ENTRY_ITEM]);
    w.u64(item as u64);
    w.u64(out_len);
    w.u64(clusters);
    w.u64(cues.len() as u64);
    for c in cues {
        w.u64(c.ts);
        w.u64(c.track);
        w.u64(c.cluster);
        w.u64(c.rel);
        w.opt_u64(c.duration);
    }
    w.u64(tracks.len() as u64);
    for s in tracks {
        w.u64(s.packets);
        w.opt_i64(s.first);
        w.opt_i64(s.last);
        w.opt_i64(s.end_ns);
        w.opt_i64(s.written);
        w.opt_i64(s.prev_end_ns);
        w.opt_i64(s.frame_ns);
        w.u64(s.pgs_shown);
        w.u64(s.pgs_forced);
        w.u64(s.pgs_malformed);
    }
    w.u64(seams.len() as u64);
    for (t, g) in seams {
        w.u64(*t);
        w.i64(*g);
    }
    w.0
}

fn decode_item(b: &[u8], n_tracks: usize, max_cues: usize) -> Result<ItemEntry, JoinError> {
    let mut r = R(b);
    let e = (|| {
        if r.u8()? != ENTRY_ITEM {
            return None;
        }
        let item = usize::try_from(r.u64()?).ok()?;
        let out_len = r.u64()?;
        let clusters = r.u64()?;
        let n = r.count(max_cues)?;
        let cues = (0..n)
            .map(|_| {
                Some(Cue {
                    ts: r.u64()?,
                    track: r.u64()?,
                    cluster: r.u64()?,
                    rel: r.u64()?,
                    duration: r.opt_u64()?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let n = r.count(n_tracks)?;
        let tracks = (0..n)
            .map(|_| {
                Some(TrackState {
                    packets: r.u64()?,
                    first: r.opt_i64()?,
                    last: r.opt_i64()?,
                    end_ns: r.opt_i64()?,
                    written: r.opt_i64()?,
                    prev_end_ns: r.opt_i64()?,
                    frame_ns: r.opt_i64()?,
                    pgs_shown: r.u64()?,
                    pgs_forced: r.u64()?,
                    pgs_malformed: r.u64()?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let n = r.count(n_tracks)?;
        let seams = (0..n)
            .map(|_| Some((r.u64()?, r.i64()?)))
            .collect::<Option<Vec<_>>>()?;
        Some(ItemEntry {
            item,
            out_len,
            clusters,
            cues,
            tracks,
            seams,
        })
    })()
    .ok_or_else(unreadable)?;
    if !r.0.is_empty() || e.tracks.len() != n_tracks {
        return Err(unreadable());
    }
    Ok(e)
}
