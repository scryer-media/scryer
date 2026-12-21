//! What a stream copy must hold, from the source bytes served to an encode.
//!
//! [`ServedTap`] is fed the bytes of a Matroska source by offset as they
//! are served to an encoder that reads the source by range. Reads repeated,
//! out of order or after a seek are normal: bytes behind what the tap has
//! are ignored, bytes a little ahead are held until the gap before them is
//! fed, and a read further on starts a new stretch.
//!
//! The tap keeps, per track, only the packets it saw whole and in order
//! from a known position: the file's head, or a cluster that reads cleanly
//! into the next one. It keeps them as spans: the packets of one track in
//! one cluster, with the hash of the first packet's payload and of every
//! packet's, so its memory grows with the clusters, not the packets. A
//! packet is one frame as FFmpeg's Matroska demuxer delivers it (see
//! [`crate::digest`]). Spans read one after the other in one stretch are
//! chained: nothing of the track lies between them.
//!
//! [`CopyCheck`] then checks each copied track of the joined file as the
//! join writes it ([`crate::join_checking_copies`]) or as a copied file is
//! read for its digest ([`crate::file_tracks_checking_copies`]), never in a
//! read of its own. Only payloads are compared. A stream copy keeps every
//! payload byte, but FFmpeg sets key flags itself (on intra-only codecs and
//! from its parsers) and rewrites timestamps (a DTS that goes backwards, a
//! codec delay), so key flags are not compared, and timestamps only find
//! where a span starts; the edge check judges timing. A span is judged to
//! differ only when the packets around it prove the output holds the same
//! number of packets in its place: the span that follows it in the chain is
//! found whole right after it. A span whose place cannot be proved (packets
//! FFmpeg dropped or split, a damaged block, the end of a chain) is not
//! compared.

use std::collections::{BTreeMap, HashMap};

use crate::digest::{
    DecodeFailure, Frame, PayloadEncoding, decode, frames, payload_encoding, stripped_header,
};
use crate::ebml::id;
use crate::job::JoinLimits;
use crate::reader::{Block, MkvReader, RawErr, ReaderState, TrackEntry};

/// How far an output packet's timestamp may lie from a span's first one
/// for the span to start there: 1 s. Timestamps only pick among spans whose
/// first payloads are the same; the closest one wins.
const SPAN_START_TOLERANCE_NS: i64 = 1_000_000_000;

/// Bounds for a [`ServedTap`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServedOptions {
    /// Bytes fed ahead of the tap that it holds; 16 MiB.
    pub hold_bytes: u64,
    /// Bytes buffered for one element (the head, or a block); 64 MiB.
    pub buffer_bytes: u64,
    /// Most spans kept; 262,144.
    pub max_spans: usize,
}

impl Default for ServedOptions {
    fn default() -> Self {
        Self {
            hold_bytes: 16 << 20,
            buffer_bytes: 64 << 20,
            max_spans: 1 << 18,
        }
    }
}

/// Why a [`ServedTap`] stopped: what it kept is not used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServedStop {
    /// The source does not read as Matroska from its head.
    NotMatroska,
    /// A stretch that read cleanly into a second cluster stopped reading.
    Malformed,
    /// An element longer than [`ServedOptions::buffer_bytes`].
    TooLarge,
    /// More spans than the options allow.
    Limit,
}

/// One track's packets in one cluster, as served.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Span {
    /// Where the span's first block is in the source.
    pos: u64,
    /// The first packet's timestamp, in ns.
    first_ts: i64,
    /// The first packet's payload hash.
    first: [u8; 16],
    packets: u32,
    /// The hash of every packet's payload hash, in order.
    content: [u8; 16],
    /// The span read right before this one in the same stretch: nothing of
    /// the track lies between them.
    after: Option<u64>,
}

struct Open {
    pos: u64,
    first_ts: i64,
    first: [u8; 16],
    packets: u32,
    content: blake3::Hasher,
    after: Option<u64>,
}

impl Open {
    fn close(self) -> Span {
        Span {
            pos: self.pos,
            first_ts: self.first_ts,
            first: self.first,
            packets: self.packets,
            content: short(self.content.finalize().as_bytes()),
            after: self.after,
        }
    }
}

fn short(h: &[u8; 32]) -> [u8; 16] {
    let mut out = [0u8; 16];
    out.copy_from_slice(&h[..16]);
    out
}

/// A frame's payload, hashed with its length: what a stream copy keeps.
fn payload_hash(header: &[u8], data: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(&((header.len() + data.len()) as u64).to_le_bytes());
    h.update(header);
    h.update(data);
    *h.finalize().as_bytes()
}

struct Codec {
    encoding: PayloadEncoding,
    default_duration_ns: Option<u64>,
    inflater: Option<flate2::Decompress>,
}

/// A frame's timestamp in ns and its payload hash.
type TimedHash = (Option<i64>, [u8; 32]);

impl Codec {
    fn of(t: &TrackEntry) -> Codec {
        Codec {
            encoding: payload_encoding(t),
            default_duration_ns: t.default_duration_ns,
            inflater: None,
        }
    }

    /// The payload hash of each frame of `b`, with its timestamp in ns.
    fn frames(
        &mut self,
        b: &Block,
        scale: u64,
        limit: u64,
    ) -> Result<Vec<TimedHash>, Option<DecodeFailure>> {
        let mut stored = Vec::new();
        frames(b, self.default_duration_ns, scale, |ts, _, data| {
            stored.push((ts, data.to_vec()));
        })
        .map_err(|_| None)?;
        let mut out = Vec::with_capacity(stored.len());
        for (ts, data) in stored {
            let hash = match decode(&self.encoding, &data, limit, &mut self.inflater) {
                Ok(Frame::Stored) => payload_hash(stripped_header(&self.encoding), &data),
                Ok(Frame::Inflated(v)) => payload_hash(&[], &v),
                Err(why) => return Err(Some(why)),
            };
            let ns = ts.and_then(|t| i64::try_from(i128::from(t) * i128::from(scale)).ok());
            out.push((ns, hash));
        }
        Ok(out)
    }
}

/// What the tap kept.
struct Book {
    scale: u64,
    codecs: HashMap<u64, Codec>,
    /// Tracks no longer kept: a frame did not decode, or the encoding is
    /// not one FFmpeg decodes.
    dropped: Vec<u64>,
    spans: BTreeMap<u64, BTreeMap<u64, Span>>,
    count: usize,
}

impl Book {
    fn commit(&mut self, track: u64, span: Span, options: &ServedOptions) -> bool {
        let spans = self.spans.entry(track).or_default();
        match spans.get_mut(&span.pos) {
            Some(kept) if kept.packets >= span.packets => {
                kept.after = kept.after.or(span.after);
            }
            Some(kept) => {
                let after = kept.after.or(span.after);
                *kept = Span { after, ..span };
            }
            None => {
                self.count += 1;
                spans.insert(span.pos, span);
            }
        }
        self.count <= options.max_spans
    }

    /// Adds `b`, whose payload is at `pos`, to its track's open span; a
    /// new span follows the stretch's `last` one of the track.
    fn add(
        &mut self,
        open: &mut BTreeMap<u64, Open>,
        last: &BTreeMap<u64, u64>,
        b: &Block,
        pos: u64,
        limit: u64,
    ) {
        if self.dropped.contains(&b.track) {
            return;
        }
        let Some(codec) = self.codecs.get_mut(&b.track) else {
            return;
        };
        if codec.encoding == PayloadEncoding::Unsupported {
            self.dropped.push(b.track);
            return;
        }
        let frames = match codec.frames(b, self.scale, limit) {
            Ok(frames) => frames,
            Err(_) => {
                open.remove(&b.track);
                self.dropped.push(b.track);
                return;
            }
        };
        for (ts, hash) in frames {
            let span = match open.get_mut(&b.track) {
                Some(span) => span,
                None => {
                    // A span starts at a block's first frame, which has
                    // the block's timestamp.
                    let Some(first_ts) = ts else { continue };
                    open.entry(b.track).or_insert(Open {
                        pos,
                        first_ts,
                        first: short(&hash),
                        packets: 0,
                        content: blake3::Hasher::new(),
                        after: last.get(&b.track).copied(),
                    })
                }
            };
            span.content.update(&hash);
            span.packets += 1;
        }
    }
}

enum Mode {
    /// Reading the head from offset 0.
    Head,
    /// Looking for a cluster to read from.
    Seek,
    /// Reading blocks from `state`, between two blocks at `base`.
    Blocks {
        state: ReaderState,
        /// The stretch has read into a second cluster (or began at the
        /// head): it is at a known position.
        known: bool,
        cluster: Option<(Option<u64>, Option<i64>)>,
    },
}

/// One stretch of bytes fed in order.
struct Run {
    /// The offset of `buf[0]`.
    base: u64,
    buf: Vec<u8>,
    mode: Mode,
    /// Parse again once `buf` holds this many bytes.
    wait: usize,
    open: BTreeMap<u64, Open>,
    /// Per track, the last span this stretch closed.
    last: BTreeMap<u64, u64>,
}

impl Run {
    fn new(base: u64, mode: Mode) -> Self {
        Self {
            base,
            buf: Vec::new(),
            mode,
            wait: 0,
            open: BTreeMap::new(),
            last: BTreeMap::new(),
        }
    }

    fn end(&self) -> u64 {
        self.base + self.buf.len() as u64
    }

    fn drain(&mut self, n: usize) {
        self.buf.drain(..n);
        self.base += n as u64;
    }
}

/// The packets of a Matroska source seen whole as it was served.
pub struct ServedTap {
    length: u64,
    limits: JoinLimits,
    options: ServedOptions,
    /// The reader's place at the first cluster, from the head.
    head: Option<ReaderState>,
    book: Option<Book>,
    run: Option<Run>,
    hold: BTreeMap<u64, Vec<u8>>,
    held: u64,
    stopped: Option<ServedStop>,
}

/// What a [`ServedTap`] kept: per source track, its spans.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServedPackets {
    /// The source's TimestampScale.
    pub timestamp_scale: u64,
    spans: BTreeMap<u64, Vec<Span>>,
}

impl ServedPackets {
    /// The packets kept of source track `track`.
    pub fn packets(&self, track: u64) -> u64 {
        self.spans
            .get(&track)
            .map_or(0, |spans| spans.iter().map(|s| u64::from(s.packets)).sum())
    }
}

impl ServedTap {
    /// A tap over a Matroska source of `length` bytes.
    pub fn matroska(length: u64, limits: &JoinLimits, options: &ServedOptions) -> Self {
        Self {
            length,
            limits: limits.clone(),
            options: options.clone(),
            head: None,
            book: None,
            run: None,
            hold: BTreeMap::new(),
            held: 0,
            stopped: None,
        }
    }

    /// Why the tap stopped, once it has.
    pub fn stopped(&self) -> Option<ServedStop> {
        self.stopped
    }

    /// Feeds `data`, the source's bytes from `offset`.
    ///
    /// # Errors
    ///
    /// The [`ServedStop`] that stopped the tap; later calls do nothing and
    /// return it again.
    pub fn feed(&mut self, offset: u64, data: &[u8]) -> Result<(), ServedStop> {
        if let Some(stop) = self.stopped {
            return Err(stop);
        }
        let end = offset.saturating_add(data.len() as u64).min(self.length);
        if end <= offset {
            return Ok(());
        }
        let data = &data[..(end - offset) as usize];
        // Before the head is read, what comes ahead of it is held for it.
        let run_end = self
            .run
            .as_ref()
            .map(Run::end)
            .or_else(|| self.head.is_none().then_some(0));
        match run_end {
            Some(_) if self.run.is_none() && offset == 0 => self.start(0, data),
            Some(run_end) if offset <= run_end => {
                if self.run.is_some() && end > run_end {
                    let run = self.run.as_mut().expect("a run");
                    run.buf
                        .extend_from_slice(&data[(run_end - offset) as usize..]);
                    self.take_held();
                    self.parse();
                }
            }
            Some(run_end) if offset - run_end <= self.options.hold_bytes => {
                let kept = self.hold.get(&offset).map_or(0, Vec::len);
                if kept >= data.len() {
                } else if self.held + (data.len() - kept) as u64 <= self.options.hold_bytes {
                    self.held += (data.len() - kept) as u64;
                    self.hold.insert(offset, data.to_vec());
                } else {
                    // What it waits for may never come: go on from what is
                    // held, as after a seek.
                    self.hold.insert(offset, data.to_vec());
                    self.restart_from_held();
                }
            }
            _ => {
                self.hold.clear();
                self.held = 0;
                self.start(offset, data);
            }
        }
        match self.stopped {
            Some(stop) => Err(stop),
            None => Ok(()),
        }
    }

    /// What the tap kept.
    ///
    /// # Errors
    ///
    /// The [`ServedStop`] that stopped it.
    pub fn finish(mut self) -> Result<ServedPackets, ServedStop> {
        // Read what was fed and not yet parsed, then what is held behind a
        // gap that will not be filled now.
        self.parse_now();
        while !self.hold.is_empty() && self.stopped.is_none() {
            self.restart_from_held();
            self.parse_now();
        }
        self.end_run();
        if let Some(stop) = self.stopped {
            return Err(stop);
        }
        let Some(book) = self.book else {
            return Ok(ServedPackets::default());
        };
        Ok(ServedPackets {
            timestamp_scale: book.scale,
            spans: book
                .spans
                .into_iter()
                .filter(|(track, _)| !book.dropped.contains(track))
                .map(|(track, spans)| (track, spans.into_values().collect()))
                .collect(),
        })
    }

    fn stop(&mut self, why: ServedStop) {
        self.stopped = Some(why);
        self.run = None;
        self.hold.clear();
        self.held = 0;
        self.book = None;
    }

    fn parse_now(&mut self) {
        if let Some(run) = self.run.as_mut() {
            run.wait = 0;
        }
        self.parse();
    }

    fn start(&mut self, offset: u64, data: &[u8]) {
        self.end_run();
        let mode = match (offset, &self.head) {
            (0, None) => Mode::Head,
            (_, Some(_)) => Mode::Seek,
            // Nothing can be read before the head.
            (_, None) => return,
        };
        let mut run = Run::new(offset, mode);
        run.buf.extend_from_slice(data);
        self.run = Some(run);
        self.take_held();
        self.parse();
    }

    fn restart_from_held(&mut self) {
        let hold = std::mem::take(&mut self.hold);
        self.held = 0;
        let mut pieces = hold.into_iter();
        let Some((offset, first)) = pieces.next() else {
            return;
        };
        self.start(offset, &first);
        for (at, piece) in pieces {
            if self.stopped.is_some() {
                return;
            }
            let _ = self.feed(at, &piece);
        }
    }

    /// Moves held bytes the run has reached onto it.
    fn take_held(&mut self) {
        let Some(run) = self.run.as_mut() else {
            return;
        };
        while let Some((&at, _)) = self.hold.first_key_value() {
            let end = run.end();
            if at > end {
                break;
            }
            let piece = self.hold.remove(&at).expect("held");
            self.held -= piece.len() as u64;
            let piece_end = at + piece.len() as u64;
            if piece_end > end {
                run.buf.extend_from_slice(&piece[(end - at) as usize..]);
            }
        }
    }

    /// Ends the current stretch: the spans it read from a known position
    /// are kept.
    fn end_run(&mut self) {
        let Some(run) = self.run.take() else {
            return;
        };
        if let Mode::Blocks { known: true, .. } = run.mode {
            self.close(run.open);
        }
    }

    fn close(&mut self, open: BTreeMap<u64, Open>) {
        let Some(book) = self.book.as_mut() else {
            return;
        };
        for (track, span) in open {
            if !book.commit(track, span.close(), &self.options) {
                self.stop(ServedStop::Limit);
                return;
            }
        }
    }

    fn parse(&mut self) {
        while self.stopped.is_none() {
            let Some(run) = self.run.as_mut() else {
                return;
            };
            let at_end = run.end() >= self.length;
            if run.buf.len() < run.wait && !at_end {
                return;
            }
            match run.mode {
                Mode::Head => {
                    let opened = MkvReader::open(&run.buf[..], &self.limits).map(|reader| {
                        (
                            reader.state(),
                            reader.header.timestamp_scale,
                            reader
                                .header
                                .tracks
                                .iter()
                                .map(|t| (t.number, Codec::of(t)))
                                .collect(),
                        )
                    });
                    match opened {
                        Ok((state, scale, codecs)) => {
                            self.book = Some(Book {
                                scale,
                                codecs,
                                dropped: Vec::new(),
                                spans: BTreeMap::new(),
                                count: 0,
                            });
                            self.head = Some(state.clone());
                            run.drain((state.pos - run.base) as usize);
                            run.wait = 0;
                            run.mode = Mode::Blocks {
                                state,
                                known: true,
                                cluster: None,
                            };
                        }
                        Err(RawErr::Eof { .. }) if !at_end => {
                            if run.buf.len() as u64 > self.options.buffer_bytes {
                                self.stop(ServedStop::TooLarge);
                                return;
                            }
                            run.wait = grow(run.buf.len());
                            return;
                        }
                        Err(_) => {
                            self.stop(ServedStop::NotMatroska);
                            return;
                        }
                    }
                }
                Mode::Seek => {
                    let head = self.head.as_ref().expect("a seek follows the head");
                    let cluster = id::CLUSTER.to_be_bytes();
                    let skip_to = head.pos.saturating_sub(run.base) as usize;
                    let found = run
                        .buf
                        .windows(4)
                        .enumerate()
                        .skip(skip_to)
                        .find(|(_, w)| *w == cluster)
                        .map(|(at, _)| at);
                    match found {
                        Some(at) => {
                            run.drain(at);
                            run.wait = 0;
                            run.mode = Mode::Blocks {
                                state: ReaderState {
                                    pos: run.base,
                                    cluster_end: None,
                                    in_cluster: false,
                                    cluster_ts: None,
                                    ..head.clone()
                                },
                                known: false,
                                cluster: None,
                            };
                        }
                        None => {
                            let keep = run.buf.len().min(3);
                            run.drain(run.buf.len() - keep);
                            run.wait = keep + 1;
                            return;
                        }
                    }
                }
                Mode::Blocks { .. } => {
                    if !self.blocks(at_end) {
                        return;
                    }
                }
            }
        }
    }

    /// Reads the run's blocks. Returns whether to parse again at once.
    fn blocks(&mut self, at_end: bool) -> bool {
        let limit = self.limits.max_block_bytes;
        let Some(mut run) = self.run.take() else {
            return false;
        };
        let Some(book) = self.book.as_mut() else {
            self.run = Some(run);
            return false;
        };
        let Mode::Blocks {
            mut state,
            mut known,
            mut cluster,
        } = std::mem::replace(&mut run.mode, Mode::Seek)
        else {
            unreachable!("blocks are read in block mode");
        };
        let mut closed = Vec::new();
        let mut consumed = 0usize;
        let outcome = {
            let mut reader = MkvReader::resume(&run.buf[..], &self.limits, &state);
            loop {
                match reader.next_block() {
                    Ok(Some(b)) => {
                        let now = reader.state();
                        let key = (now.cluster_end, now.cluster_ts);
                        if cluster.is_some_and(|c| c != key) {
                            known = true;
                            for (track, span) in std::mem::take(&mut run.open) {
                                run.last.insert(track, span.pos);
                                closed.push((track, span));
                            }
                        }
                        cluster = Some(key);
                        book.add(&mut run.open, &run.last, &b, reader.last_block_pos(), limit);
                        consumed = (now.pos - run.base) as usize;
                        state = now;
                    }
                    Ok(None) if at_end => break Step::End,
                    Ok(None) | Err(RawErr::Eof { .. }) if !at_end => break Step::More,
                    Ok(None) | Err(_) => break Step::Broken,
                }
            }
        };
        let options = self.options.clone();
        let within = closed
            .into_iter()
            .all(|(track, span)| book.commit(track, span.close(), &options));
        if !within {
            self.stop(ServedStop::Limit);
            return false;
        }
        match outcome {
            Step::End => {
                run.mode = Mode::Blocks {
                    state,
                    known: true,
                    cluster,
                };
                self.run = Some(run);
                self.end_run();
                false
            }
            Step::More => {
                run.drain(consumed);
                let pending = run.buf.len();
                if pending as u64 > options.buffer_bytes {
                    if known {
                        self.stop(ServedStop::TooLarge);
                        return false;
                    }
                    run.open.clear();
                    run.last.clear();
                    run.mode = Mode::Seek;
                    run.drain(1);
                    self.run = Some(run);
                    return true;
                }
                run.wait = grow(pending);
                run.mode = Mode::Blocks {
                    state,
                    known,
                    cluster,
                };
                self.run = Some(run);
                false
            }
            Step::Broken if known => {
                self.stop(ServedStop::Malformed);
                false
            }
            Step::Broken => {
                // Not a cluster after all: look again past where it was
                // taken to start.
                run.open.clear();
                run.last.clear();
                run.mode = Mode::Seek;
                run.wait = 0;
                run.drain(1.min(run.buf.len()));
                self.run = Some(run);
                true
            }
        }
    }
}

enum Step {
    End,
    More,
    Broken,
}

/// Parse again once the buffer has grown this far: twice what it holds, so
/// a long element is read again only a logarithmic number of times.
fn grow(pending: usize) -> usize {
    pending.saturating_mul(2).max(pending + (64 << 10))
}

/// A copied track of a joined file, and the source track it copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServedCopy {
    /// The track's place in the joined file's Tracks, from 0.
    pub output_index: usize,
    pub source_track: u64,
}

/// What a [`CopyCheck`] found for one copied track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServedOutcome {
    /// Every span found in the track holds the same payloads.
    Same { packets: u64 },
    /// No span was found in the track, or none could be judged.
    NotCompared,
    /// A span found in the track holds other payloads in the same number
    /// of packets: `source_ns` is the span's first timestamp, `output_ns`
    /// that of the output packet it was found at.
    Differs {
        source_ns: i64,
        output_ns: Option<i64>,
    },
}

/// The copied tracks of a joined file and what was served of their source,
/// to check as the joined file is written or read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CopyCheck {
    served: ServedPackets,
    copies: Vec<ServedCopy>,
}

impl CopyCheck {
    pub fn new(served: ServedPackets, copies: Vec<ServedCopy>) -> Self {
        Self { served, copies }
    }

    /// The matchers for an output with `tracks`, by output index.
    pub(crate) fn bind<'a>(
        &'a self,
        tracks: &[&TrackEntry],
        scale: u64,
        limit: u64,
    ) -> Checking<'a> {
        let mut matchers: Vec<Option<Matcher<'a>>> = tracks.iter().map(|_| None).collect();
        for copy in &self.copies {
            let (Some(entry), Some(spans)) = (
                tracks.get(copy.output_index),
                self.served.spans.get(&copy.source_track),
            ) else {
                continue;
            };
            matchers[copy.output_index] = Some(Matcher::new(spans, Codec::of(entry)));
        }
        Checking {
            matchers,
            scale,
            limit,
        }
    }

    /// Each copy's outcome from the per-track outcomes of [`Checking`].
    pub(crate) fn outcomes(&self, by_track: &[Option<ServedOutcome>]) -> Vec<ServedOutcome> {
        self.copies
            .iter()
            .map(|copy| {
                by_track
                    .get(copy.output_index)
                    .cloned()
                    .flatten()
                    .unwrap_or(ServedOutcome::NotCompared)
            })
            .collect()
    }
}

/// A [`CopyCheck`] bound to one output's tracks, fed its blocks in order.
pub(crate) struct Checking<'a> {
    matchers: Vec<Option<Matcher<'a>>>,
    scale: u64,
    limit: u64,
}

impl Checking<'_> {
    /// Takes a block of output track index `t`.
    pub(crate) fn block(&mut self, t: usize, b: &Block) {
        let Some(Some(matcher)) = self.matchers.get_mut(t) else {
            return;
        };
        match matcher.codec.frames(b, self.scale, self.limit) {
            Ok(frames) => {
                for (ts, hash) in frames {
                    matcher.frame(ts, &hash);
                }
            }
            // An output frame that does not decode: where the walk is
            // cannot be proved.
            Err(_) => matcher.lose(),
        }
    }

    /// The outcome per output track; `None` for a track not checked.
    pub(crate) fn finish(self) -> Vec<Option<ServedOutcome>> {
        self.matchers
            .into_iter()
            .map(|m| m.map(Matcher::outcome))
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    Unseen,
    /// Walked, but whether it holds the same payloads cannot be proved.
    Unsure,
    Same,
}

/// A span being walked: the output packets from where it was found.
struct Walk {
    span: usize,
    at: u32,
    content: blake3::Hasher,
    output_ns: Option<i64>,
    /// The span walked before this one, which did not hold the same
    /// payloads: it differs if this one is found whole right after it.
    pending: Option<(usize, Option<i64>)>,
}

struct Matcher<'a> {
    spans: &'a [Span],
    /// The span chained after each, by index.
    next: Vec<Option<usize>>,
    by_first: HashMap<[u8; 16], Vec<usize>>,
    seen: Vec<Seen>,
    walk: Option<Walk>,
    codec: Codec,
    same: u64,
    differs: Option<(i64, Option<i64>)>,
}

impl<'a> Matcher<'a> {
    fn new(spans: &'a [Span], codec: Codec) -> Self {
        let at: HashMap<u64, usize> = spans.iter().enumerate().map(|(j, s)| (s.pos, j)).collect();
        let mut next = vec![None; spans.len()];
        for (j, span) in spans.iter().enumerate() {
            if let Some(before) = span.after.and_then(|p| at.get(&p).copied())
                && next[before].is_none()
            {
                next[before] = Some(j);
            }
        }
        let mut by_first: HashMap<[u8; 16], Vec<usize>> = HashMap::new();
        for (j, span) in spans.iter().enumerate() {
            by_first.entry(span.first).or_default().push(j);
        }
        Self {
            spans,
            next,
            by_first,
            seen: vec![Seen::Unseen; spans.len()],
            walk: None,
            codec,
            same: 0,
            differs: None,
        }
    }

    /// The unseen span that starts with `hash` closest to `ts`, within
    /// [`SPAN_START_TOLERANCE_NS`].
    fn find(&self, ts: Option<i64>, hash: &[u8; 32]) -> Option<usize> {
        let ts = ts?;
        self.by_first
            .get(&short(hash))?
            .iter()
            .copied()
            .filter(|&j| self.seen[j] == Seen::Unseen)
            .map(|j| (self.spans[j].first_ts.abs_diff(ts), j))
            .filter(|&(off, _)| off <= SPAN_START_TOLERANCE_NS as u64)
            .min()
            .map(|(_, j)| j)
    }

    fn walk(span: usize, output_ns: Option<i64>, pending: Option<(usize, Option<i64>)>) -> Walk {
        Walk {
            span,
            at: 0,
            content: blake3::Hasher::new(),
            output_ns,
            pending,
        }
    }

    fn frame(&mut self, ts: Option<i64>, hash: &[u8; 32]) {
        if self.walk.is_none() {
            let Some(span) = self.find(ts, hash) else {
                return;
            };
            self.walk = Some(Self::walk(span, ts, None));
        }
        let spans = self.spans;
        let walk = self.walk.as_mut().expect("walking");
        if walk.at == 0 {
            walk.output_ns = ts;
        }
        walk.content.update(hash);
        walk.at += 1;
        let span = &spans[walk.span];
        if walk.at < span.packets {
            return;
        }
        let walk = self.walk.take().expect("walking");
        let same = short(walk.content.finalize().as_bytes()) == span.content;
        let next = self.next[walk.span].filter(|&n| self.seen[n] == Seen::Unseen);
        match (same, walk.pending) {
            (true, pending) => {
                // Found whole in its place: a span before it that did not
                // hold the same payloads had its packets' count right.
                if let Some((before, output_ns)) = pending {
                    self.seen[before] = Seen::Unsure;
                    self.note(self.spans[before].first_ts, output_ns);
                }
                self.seen[walk.span] = Seen::Same;
                self.same += u64::from(span.packets);
                self.walk = next.map(|n| Self::walk(n, None, None));
            }
            (false, Some((before, _))) => {
                // Two in a row: the walk lost its place.
                self.seen[before] = Seen::Unsure;
                self.seen[walk.span] = Seen::Unsure;
            }
            (false, None) => {
                self.seen[walk.span] = Seen::Unsure;
                self.walk = next.map(|n| Self::walk(n, None, Some((walk.span, walk.output_ns))));
            }
        }
    }

    /// The walk cannot go on from where it is.
    fn lose(&mut self) {
        self.walk = None;
    }

    fn note(&mut self, source_ns: i64, output_ns: Option<i64>) {
        if self.differs.is_none_or(|(s, _)| source_ns < s) {
            self.differs = Some((source_ns, output_ns));
        }
    }

    fn outcome(self) -> ServedOutcome {
        // A span the output began and did not finish ends with it, and a
        // span waiting for the next one to prove its place has none.
        match self.differs {
            Some((source_ns, output_ns)) => ServedOutcome::Differs {
                source_ns,
                output_ns,
            },
            None if self.same > 0 => ServedOutcome::Same { packets: self.same },
            None => ServedOutcome::NotCompared,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::{JoinJob, SidePiece, TrackContinuation};
    use crate::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};

    const LEN: usize = 200;

    fn file() -> SynthFile {
        SynthFile {
            tracks: vec![
                SynthTrack::video(1, 11),
                SynthTrack::opus(2, 12),
                SynthTrack::subtitles(3, 13),
            ],
            sized_segment: true,
            ..SynthFile::default()
        }
    }

    /// 20 s of video at 25 fps (a key frame each second), audio every 20 ms
    /// and a subtitle each 2 s, in 1 ms ticks, in the order written.
    fn packets() -> Vec<SynthPacket> {
        let mut packets = Vec::new();
        for i in 0..20 * 25 {
            packets.push((1, i * 40, i % 25 == 0));
        }
        for i in 0..20 * 50 {
            packets.push((2, i * 20, true));
        }
        for i in 0..10 {
            packets.push((3, i * 2000 + 500, true));
        }
        packets.sort_by_key(|p| (p.1, p.0));
        packets
            .into_iter()
            .enumerate()
            .map(|(i, (track, ts, key))| {
                SynthPacket::simple(track, ts, key, packet_bytes(track, i as u64, LEN))
            })
            .collect()
    }

    fn source() -> (Vec<u8>, Vec<SynthPacket>) {
        let packets = packets();
        (file().to_bytes(&packets), packets)
    }

    fn feed(tap: &mut ServedTap, bytes: &[u8], from: usize, to: usize, chunk: usize) {
        let mut at = from;
        while at < to {
            let end = (at + chunk).min(to);
            tap.feed(at as u64, &bytes[at..end]).expect("fed");
            at = end;
        }
    }

    /// What a tap kept of `bytes` served whole, in pieces of `chunk`.
    fn served(bytes: &[u8], chunk: usize) -> ServedPackets {
        let mut tap = ServedTap::matroska(
            bytes.len() as u64,
            &JoinLimits::default(),
            &ServedOptions::default(),
        );
        feed(&mut tap, bytes, 0, bytes.len(), chunk);
        tap.finish().expect("kept")
    }

    fn copies() -> Vec<ServedCopy> {
        (0..3)
            .map(|i| ServedCopy {
                output_index: i,
                source_track: i as u64 + 1,
            })
            .collect()
    }

    /// The copies checked as `output` is read.
    fn compare(served: &ServedPackets, output: &[u8]) -> Vec<ServedOutcome> {
        let check = CopyCheck::new(served.clone(), copies());
        crate::file_tracks_checking_copies(output, &JoinLimits::default(), &check)
            .expect("read")
            .2
    }

    fn index(packets: &[SynthPacket], track: u64, ts: i64) -> usize {
        packets
            .iter()
            .position(|p| p.track == track && p.ts == ts)
            .expect("a packet there")
    }

    /// `packets` with one byte flipped in the payload of packet `at`.
    fn flipped(packets: &[SynthPacket], at: usize) -> Vec<u8> {
        let mut out = packets.to_vec();
        out[at].data[LEN / 2] ^= 0x20;
        file().to_bytes(&out)
    }

    fn counts(packets: &[SynthPacket]) -> [u64; 3] {
        let mut out = [0u64; 3];
        for p in packets {
            out[p.track as usize - 1] += 1;
        }
        out
    }

    #[test]
    fn an_untouched_copy_holds_every_packet_served() {
        let (bytes, packets) = source();
        let [video, audio, subtitles] = counts(&packets);
        assert_eq!(
            compare(&served(&bytes, 4096), &bytes),
            vec![
                ServedOutcome::Same { packets: video },
                ServedOutcome::Same { packets: audio },
                ServedOutcome::Same { packets: subtitles },
            ]
        );
    }

    #[test]
    fn one_flipped_byte_in_a_copied_packet_is_found_where_it_is() {
        let (bytes, packets) = source();
        let served = served(&bytes, 65536);
        let outcome = compare(&served, &flipped(&packets, index(&packets, 2, 12_340)));
        assert_eq!(outcome[0], ServedOutcome::Same { packets: 500 });
        let ServedOutcome::Differs { source_ns, .. } = outcome[1] else {
            panic!("the audio differs: {outcome:?}");
        };
        // The cluster that holds the packet: one key frame a second.
        assert_eq!(source_ns, 12_000_000_000);
        assert!(matches!(outcome[2], ServedOutcome::Same { .. }));

        // The first packet of a cluster's audio: its span is still in place.
        let outcome = compare(&served, &flipped(&packets, index(&packets, 2, 15_000)));
        assert!(
            matches!(outcome[1], ServedOutcome::Differs { source_ns, .. } if source_ns == 15_000_000_000),
            "{outcome:?}"
        );
    }

    #[test]
    fn a_copy_is_checked_as_the_join_writes_it() {
        let (bytes, packets) = source();
        let served = served(&bytes, 65536);
        let join = |side: Vec<u8>| {
            let job = JoinJob {
                segments: Vec::<Vec<u8>>::new(),
                side: vec![SidePiece {
                    source: side,
                    tracks: (1..=3).map(TrackContinuation::whole).collect(),
                }],
                metadata: None,
                video_turn: None,
                limits: JoinLimits::default(),
            };
            let check = CopyCheck::new(served.clone(), copies());
            let mut out = std::io::Cursor::new(Vec::new());
            crate::join_checking_copies(&job, &mut out, &check)
                .expect("joined")
                .1
        };
        let [video, audio, subtitles] = counts(&packets);
        assert_eq!(
            join(bytes.clone()),
            vec![
                ServedOutcome::Same { packets: video },
                ServedOutcome::Same { packets: audio },
                ServedOutcome::Same { packets: subtitles },
            ]
        );
        let outcome = join(flipped(&packets, index(&packets, 2, 7_020)));
        assert!(
            matches!(outcome[1], ServedOutcome::Differs { source_ns, .. } if source_ns == 7_000_000_000),
            "{outcome:?}"
        );
    }

    #[test]
    fn key_flags_and_timestamps_ffmpeg_rewrites_are_not_a_difference() {
        let (bytes, packets) = source();
        let served = served(&bytes, 65536);
        // FFmpeg sets the key flag on audio from its parser, shifts a
        // codec's delay and moves a timestamp that goes backwards.
        let mut rewritten = packets.clone();
        for p in rewritten.iter_mut().filter(|p| p.track == 2) {
            p.key = !p.key;
            p.ts += 7;
        }
        let at = index(&rewritten, 2, 9_007);
        rewritten[at].ts += 400;
        let outcome = compare(&served, &file().to_bytes(&rewritten));
        assert!(
            outcome
                .iter()
                .all(|o| matches!(o, ServedOutcome::Same { .. })),
            "{outcome:?}"
        );
    }

    #[test]
    fn a_packet_ffmpeg_drops_or_splits_is_not_compared_but_never_differs() {
        let (bytes, packets) = source();
        let served = served(&bytes, 65536);
        let [_, audio, _] = counts(&packets);
        let mut dropped = packets.clone();
        dropped.remove(index(&packets, 2, 12_340));
        let outcome = compare(&served, &file().to_bytes(&dropped));
        let ServedOutcome::Same { packets } = outcome[1] else {
            panic!("the rest of the audio is still compared: {outcome:?}");
        };
        // The span that lost a packet and those the walk passed before it
        // found its place again.
        assert!(packets < audio && packets >= audio - 3 * 50, "{packets}");

        let mut split = self::packets();
        let at = index(&split, 2, 4_000);
        let mut half = split[at].clone();
        half.data.truncate(LEN / 2);
        split[at].data.drain(..LEN / 2);
        split.insert(at, half);
        let outcome = compare(&served, &file().to_bytes(&split));
        assert!(
            matches!(outcome[1], ServedOutcome::Same { .. }),
            "{outcome:?}"
        );
    }

    #[test]
    fn reads_repeated_or_out_of_order_still_count_every_packet() {
        let (bytes, packets) = source();
        let mut tap = ServedTap::matroska(
            bytes.len() as u64,
            &JoinLimits::default(),
            &ServedOptions::default(),
        );
        let chunk = 8192;
        let pieces: Vec<usize> = (0..bytes.len()).step_by(chunk).collect();
        let mut order: Vec<usize> = Vec::new();
        for pair in pieces.chunks(2) {
            order.extend(pair.iter().rev().copied());
        }
        for &at in &order {
            let end = (at + chunk).min(bytes.len());
            tap.feed(at as u64, &bytes[at..end]).expect("fed");
            // A reconnect reads part of it again.
            tap.feed(at as u64, &bytes[at..(at + 100).min(end)])
                .expect("fed");
        }
        let served = tap.finish().expect("kept");
        let [video, audio, subtitles] = counts(&packets);
        assert_eq!(served.packets(1), video);
        assert_eq!(served.packets(2), audio);
        assert_eq!(served.packets(3), subtitles);
    }

    #[test]
    fn a_run_that_read_from_the_middle_compares_only_what_it_read() {
        let (bytes, packets) = source();
        let first_cluster = bytes
            .windows(4)
            .position(|w| w == id::CLUSTER.to_be_bytes())
            .expect("a cluster");
        let mut tap = ServedTap::matroska(
            bytes.len() as u64,
            &JoinLimits::default(),
            &ServedOptions::default(),
        );
        // The head, then a seek to an offset that is no cluster's start.
        feed(&mut tap, &bytes, 0, first_cluster + 10, 4096);
        let middle = bytes.len() / 2 + 7;
        feed(&mut tap, &bytes, middle, bytes.len(), 4096);
        let served = tap.finish().expect("kept");
        let [_, audio, _] = counts(&packets);
        assert!(served.packets(2) > 0 && served.packets(2) < audio / 2 + 50);

        let outcome = compare(&served, &flipped(&packets, index(&packets, 2, 2_000)));
        assert!(
            matches!(outcome[1], ServedOutcome::Same { packets } if packets == served.packets(2)),
            "a difference in what this run did not read is not its to judge: {outcome:?}"
        );
        let outcome = compare(&served, &flipped(&packets, index(&packets, 2, 18_020)));
        assert!(
            matches!(outcome[1], ServedOutcome::Differs { .. }),
            "{outcome:?}"
        );
    }

    #[test]
    fn a_resumed_join_is_never_judged_different_by_its_latest_runs_tap() {
        use crate::job::Boundary;
        let (bytes, packets) = source();
        // The stopped run's side stream went past 10 s; the next run read
        // the source from about its middle on to the end.
        let earlier: Vec<SynthPacket> = packets.iter().filter(|p| p.ts < 11_000).cloned().collect();
        let later: Vec<SynthPacket> = packets.iter().filter(|p| p.ts >= 9_000).cloned().collect();
        let first_cluster = bytes
            .windows(4)
            .position(|w| w == id::CLUSTER.to_be_bytes())
            .expect("a cluster");
        let mut tap = ServedTap::matroska(
            bytes.len() as u64,
            &JoinLimits::default(),
            &ServedOptions::default(),
        );
        feed(&mut tap, &bytes, 0, first_cluster + 10, 4096);
        feed(&mut tap, &bytes, bytes.len() / 2 + 7, bytes.len(), 4096);
        let served = tap.finish().expect("kept");
        assert!(served.packets(2) > 0);

        let cut = Boundary::From(10_000);
        let piece = |source: Vec<u8>, start: Option<Boundary>, end: Option<Boundary>| SidePiece {
            source,
            tracks: (1..=3)
                .map(|track| TrackContinuation {
                    start,
                    end,
                    ..TrackContinuation::whole(track)
                })
                .collect(),
        };
        let job = JoinJob {
            segments: Vec::<Vec<u8>>::new(),
            side: vec![
                piece(file().to_bytes(&earlier), None, Some(cut)),
                piece(file().to_bytes(&later), Some(cut), None),
            ],
            metadata: None,
            video_turn: None,
            limits: JoinLimits::default(),
        };
        let check = CopyCheck::new(served, copies());
        let mut out = std::io::Cursor::new(Vec::new());
        let outcome = crate::join_checking_copies(&job, &mut out, &check)
            .expect("joined")
            .1;
        assert!(
            outcome
                .iter()
                .all(|o| !matches!(o, ServedOutcome::Differs { .. })),
            "the earlier run's packets were not served to this run: {outcome:?}"
        );
        assert!(
            matches!(outcome[1], ServedOutcome::Same { packets } if packets > 0),
            "what this run was served is still compared: {outcome:?}"
        );
    }

    #[test]
    fn a_tap_fed_nothing_compares_nothing() {
        let (bytes, _) = source();
        let tap = ServedTap::matroska(
            bytes.len() as u64,
            &JoinLimits::default(),
            &ServedOptions::default(),
        );
        let served = tap.finish().expect("kept");
        assert_eq!(
            compare(&served, &bytes),
            vec![ServedOutcome::NotCompared; 3]
        );
    }

    #[test]
    fn a_tap_past_its_bounds_stops_and_keeps_nothing() {
        let (bytes, _) = source();
        let options = ServedOptions {
            max_spans: 4,
            ..ServedOptions::default()
        };
        let mut tap = ServedTap::matroska(bytes.len() as u64, &JoinLimits::default(), &options);
        let mut stopped = None;
        for at in (0..bytes.len()).step_by(4096) {
            let end = (at + 4096).min(bytes.len());
            if let Err(why) = tap.feed(at as u64, &bytes[at..end]) {
                stopped = Some(why);
                break;
            }
        }
        assert_eq!(stopped, Some(ServedStop::Limit));
        assert_eq!(tap.finish(), Err(ServedStop::Limit));

        let mut tap = ServedTap::matroska(
            bytes.len() as u64,
            &JoinLimits::default(),
            &ServedOptions::default(),
        );
        assert_eq!(
            tap.feed(0, b"not a matroska file at all, just text"),
            Err(ServedStop::NotMatroska)
        );
        assert_eq!(tap.feed(37, &[0u8; 8]), Err(ServedStop::NotMatroska));
        assert_eq!(tap.finish(), Err(ServedStop::NotMatroska));
    }
}
