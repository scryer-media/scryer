//! Per-track packet digests: what a join wrote, or what a Matroska source
//! holds, in a form two files can be compared by without either being
//! held in memory.
//!
//! A packet is one frame as FFmpeg's Matroska demuxer delivers it: a laced
//! block is split into its frames, a track with header-stripping
//! compression gets its stripped bytes back, and a zlib track's frames are
//! inflated. A packet has two canonical records:
//!
//! ```text
//! content    key (1 byte, 1 or 0), payload length (u64 LE), payload bytes
//! timing     1 byte tag (1 = present, 0 = none) + i64 LE timestamp, in the
//!            file's ticks as written (0 for none)
//! ```
//!
//! Each record stream is hashed as a BLAKE3 tree: a leaf is BLAKE3 over
//! [`LEAF_PACKETS`] consecutive records (prefixed with byte 0), a parent is
//! BLAKE3 over byte 1 and its two children, and a node whose right child
//! does not exist is its left child. The track digest is BLAKE3 over byte
//! 2, the content root and the timing root. The nodes at one level (the
//! windows) are kept, at most [`MAX_WINDOWS`] of them, so a difference is
//! placed to within a window without holding a record per packet.
//!
//! Content and timing are kept apart because a source can hold frames
//! without a timestamp (a laced block with no duration), which FFmpeg's
//! command line gives an estimated one: such a packet's content is still
//! compared exactly.
//!
//! Memory never grows with the file's length or packet count. Per
//! [`Digests`], with `B` = `max_block_bytes` and `T` the tracks digested:
//! payload handed to workers and not yet hashed, at most
//! `max(BYTES_IN_FLIGHT, B)` (32 MiB, or one larger piece alone, counted by
//! allocation); one inflated frame, at most `min(B, FFmpeg's buffer) + 1`;
//! per track a leaf buffer of `BUF_CAP` (272 KiB, only once hashing leaves
//! the calling thread), two trees of at most [`MAX_WINDOWS`] 32-byte windows
//! and a 64-level stack, at most [`MAX_UNTIMED`] untimed indices, two
//! hashers and, for zlib, one inflater; and at most `LEAVES_IN_FLIGHT + T`
//! leaf hashers open in the workers. The four worker threads are shared by
//! the process and started on first need.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

use crate::ebml::{self, id};
use crate::error::Malformation;
use crate::reader::{Block, TrackEntry};

/// Records per tree leaf.
pub(crate) const LEAF_PACKETS: u64 = 64;
/// Most windows kept per track; past it, neighbouring windows are merged.
pub(crate) const MAX_WINDOWS: usize = 1024;
/// Most indices of packets without a timestamp kept per track.
pub(crate) const MAX_UNTIMED: usize = 4096;

/// How a track's frames are stored, as FFmpeg's Matroska demuxer reads its
/// ContentEncodings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadEncoding {
    /// As is.
    Plain,
    /// Header-stripping compression: these bytes are put back in front of
    /// every frame.
    HeaderStripped(Vec<u8>),
    /// zlib compression: every frame is inflated.
    Zlib,
    /// Any other ContentEncoding (encryption, lzo, bzlib, several
    /// encodings). The digest is of the stored bytes, which are not what a
    /// decoder sees.
    Unsupported,
}

/// Why a stored frame of a compressed track could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeFailure {
    /// A zlib frame with no bytes.
    Empty,
    /// Not a zlib stream, or its Adler-32 check fails.
    Corrupt,
    /// The zlib stream ends before its last block.
    Truncated,
    /// The frame inflates past its bound: FFmpeg's buffer for a frame of
    /// its stored size, or [`crate::JoinLimits::max_block_bytes`], whichever
    /// is smaller.
    TooLarge,
    /// The stored frame is 10,000,000 bytes or more, which FFmpeg refuses
    /// to decode.
    StoredTooLarge,
}

impl DecodeFailure {
    pub fn reason(&self) -> &'static str {
        use crate::verify_reasons::*;
        match self {
            Self::Empty => TRANSCODE_VERIFY_DECODE_EMPTY,
            Self::Corrupt => TRANSCODE_VERIFY_DECODE_CORRUPT,
            Self::Truncated => TRANSCODE_VERIFY_DECODE_TRUNCATED,
            Self::TooLarge => TRANSCODE_VERIFY_DECODE_TOO_LARGE,
            Self::StoredTooLarge => TRANSCODE_VERIFY_DECODE_STORED_TOO_LARGE,
        }
    }
}

/// The first frame of a track that could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UndecodableFrame {
    /// Its packet index in the track.
    pub packet: u64,
    pub why: DecodeFailure,
}

/// The digests of one track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackDigest {
    /// The file's TimestampScale (ns per tick) the timestamps are in.
    pub timestamp_scale: u64,
    pub encoding: PayloadEncoding,
    pub packets: u64,
    /// Lowest and highest timestamp, in ticks.
    pub first_timestamp: Option<i64>,
    pub last_timestamp: Option<i64>,
    /// Packets without a timestamp: frames after the first of a laced block
    /// whose duration is unknown.
    pub packets_without_timestamp: u64,
    /// Indices of the first 4096 packets without a timestamp.
    pub untimed_packets: Vec<u64>,
    /// The first frame of a compressed track that does not decode. Its
    /// stored bytes are digested in its place.
    pub undecodable: Option<UndecodableFrame>,
    /// BLAKE3 over byte 2, the content tree's root and the timing tree's
    /// root.
    pub digest: [u8; 32],
    /// Root of the content tree.
    pub(crate) content_digest: [u8; 32],
    /// Root of the timing tree.
    pub(crate) timing_digest: [u8; 32],
    /// Order-independent digest of the timestamps present, for a track
    /// whose packet order may change (a re-encoded video).
    pub(crate) timestamp_set: [u8; 16],
    /// Packets per window: `LEAF_PACKETS << window_level`.
    pub(crate) window_level: u32,
    /// Content-tree nodes at `window_level`, the last possibly partial.
    pub(crate) windows: Vec<[u8; 32]>,
    /// Timing-tree nodes at the same level.
    pub(crate) timing_windows: Vec<[u8; 32]>,
}

impl TrackDigest {
    /// Packets in one window.
    #[cfg(test)]
    pub(crate) fn window_packets(&self) -> u64 {
        LEAF_PACKETS << self.window_level
    }
}

pub(crate) fn parent(l: &[u8; 32], r: &[u8; 32]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(&[1]);
    h.update(l);
    h.update(r);
    *h.finalize().as_bytes()
}

/// Nodes one level up: pairs combined, an odd last node carried up.
pub(crate) fn level_up(nodes: &[[u8; 32]]) -> Vec<[u8; 32]> {
    nodes
        .chunks(2)
        .map(|c| {
            if c.len() == 2 {
                parent(&c[0], &c[1])
            } else {
                c[0]
            }
        })
        .collect()
}

pub(crate) fn root(mut nodes: Vec<[u8; 32]>) -> [u8; 32] {
    if nodes.is_empty() {
        return *blake3::hash(&[0]).as_bytes();
    }
    while nodes.len() > 1 {
        nodes = level_up(&nodes);
    }
    nodes[0]
}

/// One tree built a leaf at a time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Tree {
    pub(crate) level: u32,
    pub(crate) windows: Vec<[u8; 32]>,
    /// Complete subtrees below `level`, largest first: (height, node).
    pub(crate) stack: Vec<(u32, [u8; 32])>,
}

/// Most entries of a [`Tree`]'s stack: one per level of a tree of 2^64
/// leaves.
pub(crate) const MAX_STACK: usize = 64;

/// A frame of a track's open leaf: where its stored bytes lie in the
/// source, to be read again when the digest goes on from a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OpenFrame {
    pub(crate) offset: u64,
    pub(crate) len: u64,
    pub(crate) ts: Option<i64>,
    pub(crate) key: bool,
}

/// A track's counters as they stood when its last leaf ended.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Boundary {
    pub(crate) packets: u64,
    pub(crate) first: Option<i64>,
    pub(crate) last: Option<i64>,
    pub(crate) no_ts: u64,
    pub(crate) untimed: usize,
    pub(crate) set: u128,
    pub(crate) undecodable: Option<UndecodableFrame>,
    pub(crate) leaf: u64,
}

/// One track's digest at its last leaf boundary, and the frames of the
/// leaf it has open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TrackSnap {
    pub(crate) tree: Tree,
    pub(crate) timing: Tree,
    pub(crate) at: Boundary,
    /// The first `at.untimed` untimed packet indices.
    pub(crate) untimed: Vec<u64>,
    pub(crate) open: Vec<OpenFrame>,
}

impl Tree {
    fn push(&mut self, leaf: [u8; 32]) {
        let mut node = (0u32, leaf);
        while let Some(&(h, l)) = self.stack.last() {
            if h != node.0 {
                break;
            }
            self.stack.pop();
            node = (h + 1, parent(&l, &node.1));
        }
        if node.0 == self.level {
            self.windows.push(node.1);
            if self.windows.len() == MAX_WINDOWS {
                self.windows = level_up(&self.windows);
                self.level += 1;
            }
        } else {
            self.stack.push(node);
        }
    }

    /// The windows, with the partial last one, and the root.
    fn finish(mut self) -> (u32, Vec<[u8; 32]>, [u8; 32]) {
        if let Some(partial) = self
            .stack
            .iter()
            .rev()
            .map(|(_, n)| *n)
            .reduce(|right, left| parent(&left, &right))
        {
            self.windows.push(partial);
        }
        let root = root(self.windows.clone());
        (self.level, self.windows, root)
    }
}

/// Splits a block into its frames with FFmpeg's timestamps: the first frame
/// at the block's timestamp, each next one a share of the block duration
/// later (BlockDuration, else DefaultDuration times the frame count), and
/// none once a share is zero.
pub(crate) fn frames(
    b: &Block,
    default_duration_ns: Option<u64>,
    scale: u64,
    mut out: impl FnMut(Option<i64>, bool, &[u8]),
) -> Result<(), Malformation> {
    let data = b.data();
    let lacing = (b.flags >> 1) & 3;
    if lacing == 0 {
        out(Some(b.ts), b.key, data);
        return Ok(());
    }
    let bad = Malformation::BadLacing;
    let (&count, mut rest) = data.split_first().ok_or(bad)?;
    let n = usize::from(count) + 1;
    let mut sizes = [0usize; 256];
    match lacing {
        // Xiph: each size but the last as a run of 255s and a final byte.
        1 => {
            for s in sizes.iter_mut().take(n - 1) {
                loop {
                    let (&v, r) = rest.split_first().ok_or(bad)?;
                    rest = r;
                    *s = s.checked_add(usize::from(v)).ok_or(bad)?;
                    if v != 255 {
                        break;
                    }
                }
            }
        }
        // Fixed: equal sizes.
        2 => {
            if rest.len() % n != 0 {
                return Err(bad);
            }
            sizes[..n - 1].fill(rest.len() / n);
        }
        // EBML: the first size as a vint, each next as a signed difference.
        _ => {
            let mut prev: i128 = 0;
            for (i, s) in sizes.iter_mut().take(n - 1).enumerate() {
                let len = rest.first().and_then(|&f| ebml::vint_len(f)).ok_or(bad)?;
                if len > 8 || rest.len() < len {
                    return Err(bad);
                }
                let raw = i128::from(ebml::size_value(&rest[..len]));
                rest = &rest[len..];
                let v = if i == 0 {
                    raw
                } else {
                    let bias = (1i128 << (7 * len - 1)) - 1;
                    prev + raw - bias
                };
                *s = usize::try_from(v).map_err(|_| bad)?;
                prev = v;
            }
        }
    }
    let known: usize = sizes[..n - 1]
        .iter()
        .try_fold(0usize, |a, &s| a.checked_add(s))
        .ok_or(bad)?;
    sizes[n - 1] = rest.len().checked_sub(known).ok_or(bad)?;
    let block_duration: u128 = match b.duration {
        Some(d) if d != 0 => u128::from(d),
        _ => default_duration_ns
            .filter(|&d| d != 0 && scale != 0)
            .map_or(0, |d| u128::from(d) * n as u128 / u128::from(scale)),
    };
    let mut ts = Some(b.ts);
    let mut at = 0usize;
    for (k, &s) in sizes[..n].iter().enumerate() {
        out(ts, b.key, &rest[at..at + s]);
        at += s;
        let share =
            block_duration * (k as u128 + 1) / n as u128 - block_duration * k as u128 / n as u128;
        ts = match (ts, i64::try_from(share)) {
            (Some(t), Ok(d)) if d != 0 => t.checked_add(d),
            _ => None,
        };
    }
    Ok(())
}

/// How a track entry stores its frames, from its ContentEncodings, read as
/// FFmpeg's matroskadec reads them: one ContentEncoding only (with several,
/// FFmpeg decodes nothing, so neither order nor combination arises),
/// ContentEncodingScope defaulting to 1 and Type to 0, a missing
/// ContentCompression or ContentCompAlgo meaning zlib (algorithm 0), and a
/// scope without bit 1 (frames) leaving the frames as stored.
pub(crate) fn payload_encoding(t: &TrackEntry) -> PayloadEncoding {
    let Some((_, encodings)) = t.children.iter().find(|(c, _)| *c == id::CONTENT_ENCODINGS) else {
        return PayloadEncoding::Plain;
    };
    let mut found = None;
    for c in ebml::children(encodings) {
        match c {
            Ok((id::CONTENT_ENCODING, e)) if found.is_none() => found = Some(e),
            Ok((id::VOID | id::CRC32, _)) => {}
            _ => return PayloadEncoding::Unsupported,
        }
    }
    let Some(e) = found else {
        return PayloadEncoding::Plain;
    };
    let (mut scope, mut kind, mut compression) = (1u64, 0u64, None);
    for c in ebml::children(e) {
        match c {
            Ok((id::CONTENT_ENCODING_SCOPE, v)) => scope = ebml::parse_uint(v).unwrap_or(0),
            Ok((id::CONTENT_ENCODING_TYPE, v)) => kind = ebml::parse_uint(v).unwrap_or(u64::MAX),
            Ok((id::CONTENT_COMPRESSION, v)) => compression = Some(v),
            Ok(_) => {}
            Err(_) => return PayloadEncoding::Unsupported,
        }
    }
    if kind != 0 {
        return PayloadEncoding::Unsupported;
    }
    if scope & 1 == 0 {
        return PayloadEncoding::Plain;
    }
    let (mut algo, mut settings) = (0u64, Vec::new());
    for c in ebml::children(compression.unwrap_or(&[])) {
        match c {
            Ok((id::CONTENT_COMP_ALGO, v)) => algo = ebml::parse_uint(v).unwrap_or(u64::MAX),
            Ok((id::CONTENT_COMP_SETTINGS, v)) => settings = v.to_vec(),
            Ok(_) => {}
            Err(_) => return PayloadEncoding::Unsupported,
        }
    }
    match algo {
        0 => PayloadEncoding::Zlib,
        3 => PayloadEncoding::HeaderStripped(settings),
        _ => PayloadEncoding::Unsupported,
    }
}

/// FFmpeg's matroskadec decodes no stored frame this long or longer.
const MAX_STORED_FRAME: usize = 10_000_000;

/// The largest frame FFmpeg inflates a zlib frame of `stored` bytes to: its
/// buffer starts at three times the stored size and triples while below
/// 10,000,000 bytes.
pub(crate) fn ffmpeg_inflate_cap(stored: usize) -> usize {
    let mut cap = stored.saturating_mul(3).max(1);
    while cap < MAX_STORED_FRAME {
        cap = cap.saturating_mul(3);
    }
    cap
}

/// A stored frame as FFmpeg's demuxer delivers it.
pub(crate) enum Frame {
    /// The stored bytes, behind the track's stripped header if it has one.
    Stored,
    Inflated(Vec<u8>),
}

/// The header a header-stripped track puts back in front of a
/// [`Frame::Stored`].
pub(crate) fn stripped_header(e: &PayloadEncoding) -> &[u8] {
    match e {
        PayloadEncoding::HeaderStripped(p) => p,
        _ => &[],
    }
}

/// Decodes one stored frame. `limit` bounds an inflated frame on top of
/// FFmpeg's own bound; `z` is the track's reusable inflater.
pub(crate) fn decode(
    e: &PayloadEncoding,
    data: &[u8],
    limit: u64,
    z: &mut Option<flate2::Decompress>,
) -> Result<Frame, DecodeFailure> {
    match e {
        PayloadEncoding::Plain | PayloadEncoding::Unsupported => Ok(Frame::Stored),
        // FFmpeg skips decoding for an empty stripped header.
        PayloadEncoding::HeaderStripped(p) if p.is_empty() => Ok(Frame::Stored),
        _ if data.len() >= MAX_STORED_FRAME => Err(DecodeFailure::StoredTooLarge),
        PayloadEncoding::HeaderStripped(_) => Ok(Frame::Stored),
        PayloadEncoding::Zlib => {
            let limit = usize::try_from(limit)
                .unwrap_or(usize::MAX)
                .min(ffmpeg_inflate_cap(data.len()));
            let mut out = Vec::new();
            inflate(
                z.get_or_insert_with(|| flate2::Decompress::new(true)),
                data,
                limit,
                &mut out,
            )?;
            Ok(Frame::Inflated(out))
        }
    }
}

/// Inflates one zlib stream into `out`, never holding more than `limit + 1`
/// bytes of output: the buffer grows threefold at a time from three times
/// the input, as FFmpeg's does, and inflation stops at the bound. Bytes after
/// the stream's end are ignored, as FFmpeg ignores them.
pub(crate) fn inflate(
    d: &mut flate2::Decompress,
    data: &[u8],
    limit: usize,
    out: &mut Vec<u8>,
) -> Result<(), DecodeFailure> {
    use flate2::{FlushDecompress, Status};
    if data.is_empty() {
        return Err(DecodeFailure::Empty);
    }
    d.reset(true);
    out.clear();
    let most = limit.saturating_add(1);
    let mut want = data.len().saturating_mul(3).clamp(64, most);
    loop {
        if out.capacity() < want {
            out.reserve_exact(want - out.len());
        }
        let (in0, out0) = (d.total_in(), d.total_out());
        let at = usize::try_from(in0).unwrap_or(usize::MAX).min(data.len());
        let status = d
            .decompress_vec(&data[at..], out, FlushDecompress::None)
            .map_err(|_| DecodeFailure::Corrupt)?;
        if out.len() > limit {
            return Err(DecodeFailure::TooLarge);
        }
        if status == Status::StreamEnd {
            return Ok(());
        }
        if out.len() == out.capacity() {
            if out.capacity() >= most {
                return Err(DecodeFailure::TooLarge);
            }
            want = out.capacity().saturating_mul(3).min(most);
            continue;
        }
        // Room left, no end: the input ran out, or nothing moved.
        if d.total_in() as usize >= data.len() {
            return Err(DecodeFailure::Truncated);
        }
        if (d.total_in(), d.total_out()) == (in0, out0) {
            return Err(DecodeFailure::Corrupt);
        }
    }
}

/// A 128-bit mix of a timestamp for the order-independent set digest.
fn ts_mix(t: i64) -> u128 {
    fn sm(mut z: u64) -> u64 {
        z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    let a = sm(t as u64);
    let b = sm(a ^ 0xD6E8_FEB8_6659_FD93);
    (u128::from(a) << 64) | u128::from(b)
}

/// The timing record.
pub(crate) fn timing_bytes(ts: Option<i64>) -> [u8; 9] {
    let mut b = [0u8; 9];
    if let Some(t) = ts {
        b[0] = 1;
        b[1..9].copy_from_slice(&t.to_le_bytes());
    }
    b
}

/// A piece at most this long is copied into the leaf's buffer; a longer one
/// is handed to a worker on its own.
const SMALL_FRAME: usize = 16 << 10;
/// A leaf's buffer is sent once it holds this much.
const FLUSH_BYTES: usize = 256 << 10;
/// A leaf buffer's capacity: it never grows past it.
const BUF_CAP: usize = FLUSH_BYTES + SMALL_FRAME;
/// Bytes of allocations handed to workers and not yet hashed, per
/// [`Digests`]. One piece may exceed it on its own; it is then sent alone.
const BYTES_IN_FLIGHT: u64 = 32 << 20;
/// Leaves ended and handed to workers whose hash is not yet back, per
/// [`Digests`].
const LEAVES_IN_FLIGHT: usize = 1024;
/// Hashing threads, shared by every [`Digests`] in the process.
const MAX_WORKERS: usize = 4;
/// A [`Digests`] hashes on the calling thread until it has seen this many
/// payload bytes, so a small input starts no thread and sends nothing.
const INLINE_BYTES: u64 = 8 << 20;

/// (digests id, track index, leaf index in the track).
type Key = (u64, usize, u64);

enum Part {
    Bytes(Vec<u8>),
    /// A whole unlaced block's payload.
    Shared(Arc<Vec<u8>>, Range<usize>),
}

impl Part {
    fn bytes(&self) -> &[u8] {
        match self {
            Part::Bytes(v) => v,
            Part::Shared(a, r) => &a[r.clone()],
        }
    }

    /// The allocation this part keeps alive until it is hashed.
    fn charge(&self) -> u64 {
        match self {
            Part::Bytes(v) => v.capacity() as u64,
            Part::Shared(a, _) => a.capacity() as u64,
        }
    }
}

type Budget = Arc<(Mutex<u64>, Condvar)>;
type Results = Sender<(Key, [u8; 32])>;

enum Msg {
    Data(Key, Part, Budget, u64),
    End(Key, Results),
}

/// The process's hashing threads, started on first use and kept. Leaves go
/// to the workers in turn; every message of one leaf goes to the same
/// worker, in order, so the hash is the same as hashing the leaf's bytes in
/// one pass.
struct Pool {
    senders: Vec<SyncSender<Msg>>,
}

static POOL: OnceLock<Pool> = OnceLock::new();
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// How many [`Digests`] this process has started.
#[cfg(test)]
pub(crate) fn digests_started() -> u64 {
    NEXT_ID.load(Ordering::Relaxed)
}

fn leaf_hasher() -> blake3::Hasher {
    let mut h = blake3::Hasher::new();
    h.update(&[0]);
    h
}

fn release(budget: &Budget, n: u64) {
    let (lock, cv) = &**budget;
    let mut used = lock.lock().unwrap_or_else(|e| e.into_inner());
    *used -= n;
    cv.notify_all();
}

impl Pool {
    fn get() -> &'static Pool {
        POOL.get_or_init(|| {
            let n = std::thread::available_parallelism()
                .map_or(1, |n| n.get())
                .clamp(1, MAX_WORKERS);
            let mut senders = vec![];
            for i in 0..n {
                let (tx, rx) = mpsc::sync_channel::<Msg>(256);
                let spawned = std::thread::Builder::new()
                    .name(format!("mkv-digest-{i}"))
                    .spawn(move || work(rx));
                // Without a thread every leaf is hashed inline.
                if spawned.is_ok() {
                    senders.push(tx);
                }
            }
            Pool { senders }
        })
    }
}

/// A worker: hashes leaves until the process ends. A dropped results
/// receiver only loses that leaf's hash.
fn work(rx: Receiver<Msg>) {
    let mut open: HashMap<Key, blake3::Hasher> = HashMap::new();
    for m in rx {
        match m {
            Msg::Data(key, part, budget, charge) => {
                open.entry(key)
                    .or_insert_with(leaf_hasher)
                    .update(part.bytes());
                drop(part);
                release(&budget, charge);
            }
            Msg::End(key, results) => {
                let h = open.remove(&key).unwrap_or_else(leaf_hasher);
                let _ = results.send((key, *h.finalize().as_bytes()));
            }
        }
    }
}

/// One track's state.
struct Track {
    scale: u64,
    default_duration_ns: Option<u64>,
    encoding: PayloadEncoding,
    inflater: Option<flate2::Decompress>,
    undecodable: Option<UndecodableFrame>,
    packets: u64,
    first: Option<i64>,
    last: Option<i64>,
    no_ts: u64,
    untimed: Vec<u64>,
    set: u128,
    timing_leaf: blake3::Hasher,
    in_leaf: u64,
    leaf: u64,
    /// The open leaf's hasher when it is hashed on the calling thread.
    inline: Option<blake3::Hasher>,
    worker: usize,
    buf: Vec<u8>,
    tree: Tree,
    timing: Tree,
    /// Leaf hashes returned ahead of an earlier leaf of the track.
    pending: BTreeMap<u64, [u8; 32]>,
    next_push: u64,
    /// With [`Digests::traced`]: the counters at the last leaf boundary and
    /// the frames added since.
    at: Boundary,
    open: Vec<OpenFrame>,
}

/// What [`Digests::add_frame`] hashes after the record header.
enum Body {
    /// The stored bytes in this range of the block's payload, behind the
    /// stripped header when the flag is set.
    Stored(Range<usize>, bool),
    Inflated(Vec<u8>),
}

/// Sends a part of leaf `k` to its worker once the budget allows it.
fn send(senders: &[SyncSender<Msg>], budget: &Budget, w: usize, k: Key, part: Part) {
    let n = part.charge();
    {
        let (lock, cv) = &**budget;
        let mut used = lock.lock().unwrap_or_else(|e| e.into_inner());
        while *used > 0 && *used + n > BYTES_IN_FLIGHT {
            used = cv.wait(used).unwrap_or_else(|e| e.into_inner());
        }
        *used += n;
    }
    if let Err(e) = senders[w].send(Msg::Data(k, part, budget.clone(), n)) {
        // Workers never stop; kept for completeness.
        if let Msg::Data(_, _, b, n) = e.0 {
            release(&b, n);
        }
    }
}

/// Sends a leaf buffer's bytes: a mostly empty buffer as an exact copy
/// (and kept), a full one as it is.
fn flush(buf: &mut Vec<u8>, senders: &[SyncSender<Msg>], budget: &Budget, w: usize, k: Key) {
    if buf.is_empty() {
        return;
    }
    let part = if buf.len() * 2 < buf.capacity() {
        let v = buf.as_slice().to_vec();
        buf.clear();
        v
    } else {
        std::mem::take(buf)
    };
    send(senders, budget, w, k, Part::Bytes(part));
}

/// Appends `b` to leaf `k`'s buffer, or sends it alone when long.
fn put(
    buf: &mut Vec<u8>,
    b: &[u8],
    senders: &[SyncSender<Msg>],
    budget: &Budget,
    w: usize,
    k: Key,
) {
    if b.len() > SMALL_FRAME {
        flush(buf, senders, budget, w, k);
        send(senders, budget, w, k, Part::Bytes(b.to_vec()));
        return;
    }
    if buf.len() + b.len() > BUF_CAP {
        flush(buf, senders, budget, w, k);
    }
    if buf.capacity() == 0 {
        buf.reserve_exact(BUF_CAP);
    }
    buf.extend_from_slice(b);
}

/// Builds the [`TrackDigest`] of every track one block at a time. The
/// first [`INLINE_BYTES`] of payload are hashed on the calling thread; past
/// that, leaves go to the process's hashing threads.
pub(crate) struct Digests {
    id: u64,
    tracks: Vec<Track>,
    /// Bound on an inflated frame.
    max_frame: u64,
    inline_bytes: u64,
    seen: u64,
    budget: Budget,
    results_tx: Results,
    results: Receiver<(Key, [u8; 32])>,
    /// Pooled leaves ended whose hash is not yet back.
    awaiting: usize,
    next_worker: usize,
    frames: Vec<(Option<i64>, bool, Range<usize>)>,
    /// Keep each track's leaf boundary and open frames, for snapshots.
    trace: bool,
}

impl Digests {
    /// `max_frame` bounds an inflated frame of a zlib track
    /// ([`crate::JoinLimits::max_block_bytes`]).
    pub(crate) fn new<'e>(
        entries: impl IntoIterator<Item = &'e TrackEntry>,
        scale: u64,
        max_frame: u64,
    ) -> Self {
        let tracks = entries
            .into_iter()
            .map(|e| Track {
                scale,
                default_duration_ns: e.default_duration_ns,
                encoding: payload_encoding(e),
                inflater: None,
                undecodable: None,
                packets: 0,
                first: None,
                last: None,
                no_ts: 0,
                untimed: vec![],
                set: 0,
                timing_leaf: leaf_hasher(),
                in_leaf: 0,
                leaf: 0,
                inline: None,
                worker: 0,
                buf: vec![],
                tree: Tree::default(),
                timing: Tree::default(),
                pending: BTreeMap::new(),
                next_push: 0,
                at: Boundary::default(),
                open: vec![],
            })
            .collect();
        let (results_tx, results) = mpsc::channel();
        Digests {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            tracks,
            max_frame,
            inline_bytes: INLINE_BYTES,
            seen: 0,
            budget: Arc::new((Mutex::new(0), Condvar::new())),
            results_tx,
            results,
            awaiting: 0,
            next_worker: 0,
            frames: vec![],
            trace: false,
        }
    }

    /// Keeps what [`Digests::snapshot`] needs: each track's counters at its
    /// last leaf boundary and the source offsets of the frames since (at
    /// most [`LEAF_PACKETS`] - 1 per track). Frames must then come with
    /// their offsets ([`Digests::add_block_at`], [`Digests::add_packet`]).
    pub(crate) fn traced(mut self) -> Self {
        self.trace = true;
        self
    }

    /// Each track's digest at its last leaf boundary and the frames of its
    /// open leaf. Waits for every leaf handed to the hashing threads.
    pub(crate) fn snapshot(&mut self) -> Vec<TrackSnap> {
        while self.awaiting > 0 {
            self.collect(true);
        }
        self.tracks
            .iter()
            .map(|tr| TrackSnap {
                tree: tr.tree.clone(),
                timing: tr.timing.clone(),
                at: tr.at,
                untimed: tr.untimed[..tr.at.untimed].to_vec(),
                open: tr.open.clone(),
            })
            .collect()
    }

    /// Puts each track back at the leaf boundary of `snaps` (one per track,
    /// in order) on a new [`Digests`]. The open frames are not added: the
    /// caller adds them again, from the source, with [`Digests::add_packet`].
    pub(crate) fn restore(&mut self, snaps: Vec<TrackSnap>) {
        for (tr, s) in self.tracks.iter_mut().zip(snaps) {
            tr.tree = s.tree;
            tr.timing = s.timing;
            tr.packets = s.at.packets;
            tr.first = s.at.first;
            tr.last = s.at.last;
            tr.no_ts = s.at.no_ts;
            tr.untimed = s.untimed;
            tr.set = s.at.set;
            tr.undecodable = s.at.undecodable;
            tr.leaf = s.at.leaf;
            tr.next_push = s.at.leaf;
            tr.in_leaf = 0;
            tr.at = s.at;
            tr.open.clear();
        }
    }

    /// Sets how many payload bytes are hashed inline before the workers
    /// take over.
    #[cfg(test)]
    pub(crate) fn with_inline_bytes(mut self, n: u64) -> Self {
        self.inline_bytes = n;
        self
    }

    /// Adds a block of track `t` (an index into the entries given to
    /// [`Digests::new`]).
    pub(crate) fn add_block(&mut self, t: usize, b: Block) -> Result<(), Malformation> {
        self.add_block_at(t, b, 0)
    }

    /// Adds a block whose payload starts at source offset `pos`.
    pub(crate) fn add_block_at(
        &mut self,
        t: usize,
        mut b: Block,
        pos: u64,
    ) -> Result<(), Malformation> {
        let tr = &self.tracks[t];
        let base = b.payload.as_ptr() as usize;
        let mut fr = std::mem::take(&mut self.frames);
        fr.clear();
        frames(&b, tr.default_duration_ns, tr.scale, |ts, key, data| {
            let at = data.as_ptr() as usize - base;
            fr.push((ts, key, at..at + data.len()));
        })?;
        let whole = (b.flags >> 1) & 3 == 0;
        let payload = Arc::new(std::mem::take(&mut b.payload));
        for (ts, key, r) in fr.drain(..) {
            if self.trace {
                self.tracks[t].open.push(OpenFrame {
                    offset: pos + r.start as u64,
                    len: r.len() as u64,
                    ts,
                    key,
                });
            }
            let body = self.body(t, &payload, r);
            self.add_frame(t, ts, key, &payload, whole, body);
        }
        self.frames = fr;
        Ok(())
    }

    /// Adds one stored frame of track `t` whose bytes start at source
    /// offset `offset`: an MP4 sample, or a frame added again after
    /// [`Digests::restore`].
    pub(crate) fn add_packet(
        &mut self,
        t: usize,
        ts: Option<i64>,
        key: bool,
        offset: u64,
        data: Vec<u8>,
    ) {
        if self.trace {
            self.tracks[t].open.push(OpenFrame {
                offset,
                len: data.len() as u64,
                ts,
                key,
            });
        }
        let payload = Arc::new(data);
        let body = self.body(t, &payload, 0..payload.len());
        self.add_frame(t, ts, key, &payload, true, body);
    }

    /// The bytes a stored frame is digested as.
    fn body(&mut self, t: usize, payload: &[u8], r: Range<usize>) -> Body {
        let tr = &mut self.tracks[t];
        match decode(
            &tr.encoding,
            &payload[r.clone()],
            self.max_frame,
            &mut tr.inflater,
        ) {
            Ok(Frame::Stored) => Body::Stored(r, true),
            Ok(Frame::Inflated(v)) => Body::Inflated(v),
            Err(why) => {
                tr.undecodable.get_or_insert(UndecodableFrame {
                    packet: tr.packets,
                    why,
                });
                Body::Stored(r, false)
            }
        }
    }

    fn start_leaf(&mut self, t: usize) {
        let pooled = self.seen >= self.inline_bytes && !Pool::get().senders.is_empty();
        let tr = &mut self.tracks[t];
        if pooled {
            tr.inline = None;
            tr.worker = self.next_worker;
            self.next_worker = (self.next_worker + 1) % Pool::get().senders.len();
        } else {
            tr.inline = Some(leaf_hasher());
        }
    }

    fn add_frame(
        &mut self,
        t: usize,
        ts: Option<i64>,
        key: bool,
        payload: &Arc<Vec<u8>>,
        whole: bool,
        body: Body,
    ) {
        if self.tracks[t].in_leaf == 0 {
            self.start_leaf(t);
        }
        let k = (self.id, t, self.tracks[t].leaf);
        let budget = &self.budget;
        let tr = &mut self.tracks[t];
        let header: &[u8] = match body {
            Body::Stored(_, true) => stripped_header(&tr.encoding),
            _ => &[],
        };
        let data: &[u8] = match &body {
            Body::Stored(r, _) => &payload[r.clone()],
            Body::Inflated(v) => v,
        };
        let len = header.len() + data.len();
        self.seen += len as u64;
        let mut head = [0u8; 9];
        head[0] = u8::from(key);
        head[1..].copy_from_slice(&(len as u64).to_le_bytes());
        if let Some(h) = tr.inline.as_mut() {
            h.update(&head);
            h.update(header);
            h.update(data);
        } else {
            let senders = &Pool::get().senders[..];
            let w = tr.worker;
            put(&mut tr.buf, &head, senders, budget, w, k);
            if !header.is_empty() {
                put(&mut tr.buf, header, senders, budget, w, k);
            }
            if data.len() <= SMALL_FRAME {
                put(&mut tr.buf, data, senders, budget, w, k);
            } else {
                flush(&mut tr.buf, senders, budget, w, k);
                let part = match body {
                    Body::Stored(r, _) if whole => Part::Shared(payload.clone(), r),
                    Body::Stored(r, _) => Part::Bytes(payload[r].to_vec()),
                    Body::Inflated(v) => Part::Bytes(v),
                };
                send(senders, budget, w, k, part);
            }
            if tr.buf.len() >= FLUSH_BYTES {
                flush(&mut tr.buf, senders, budget, w, k);
            }
        }
        tr.timing_leaf.update(&timing_bytes(ts));
        match ts {
            Some(t) => {
                tr.first = Some(tr.first.map_or(t, |f| f.min(t)));
                tr.last = Some(tr.last.map_or(t, |l| l.max(t)));
                tr.set = tr.set.wrapping_add(ts_mix(t));
            }
            None => {
                tr.no_ts += 1;
                if tr.untimed.len() < MAX_UNTIMED {
                    tr.untimed.push(tr.packets);
                }
            }
        }
        tr.packets += 1;
        tr.in_leaf += 1;
        if tr.in_leaf == LEAF_PACKETS {
            self.end_leaf(t);
        }
    }

    fn end_leaf(&mut self, t: usize) {
        let k = (self.id, t, self.tracks[t].leaf);
        let tr = &mut self.tracks[t];
        let timing = std::mem::replace(&mut tr.timing_leaf, leaf_hasher());
        tr.timing.push(*timing.finalize().as_bytes());
        tr.in_leaf = 0;
        tr.leaf += 1;
        if self.trace {
            tr.open.clear();
            tr.at = Boundary {
                packets: tr.packets,
                first: tr.first,
                last: tr.last,
                no_ts: tr.no_ts,
                untimed: tr.untimed.len(),
                set: tr.set,
                undecodable: tr.undecodable,
                leaf: tr.leaf,
            };
        }
        if let Some(h) = tr.inline.take() {
            self.place(k, *h.finalize().as_bytes());
            return;
        }
        let senders = &Pool::get().senders[..];
        flush(&mut tr.buf, senders, &self.budget, tr.worker, k);
        // A worker never stops, so the send only fails if it panicked.
        let _ = senders[tr.worker].send(Msg::End(k, self.results_tx.clone()));
        self.awaiting += 1;
        while self.awaiting > LEAVES_IN_FLIGHT {
            self.collect(true);
        }
        self.collect(false);
    }

    /// Puts a leaf hash in its track's tree, in leaf order.
    fn place(&mut self, (_, t, i): Key, h: [u8; 32]) {
        let tr = &mut self.tracks[t];
        tr.pending.insert(i, h);
        while let Some(h) = tr.pending.remove(&tr.next_push) {
            tr.tree.push(h);
            tr.next_push += 1;
        }
    }

    /// Places returned leaf hashes; with `wait`, waits for at least one.
    fn collect(&mut self, wait: bool) {
        let mut first = wait;
        loop {
            let got = if first {
                first = false;
                self.results.recv().ok()
            } else {
                self.results.try_recv().ok()
            };
            let Some((k, h)) = got else { return };
            self.awaiting -= 1;
            self.place(k, h);
        }
    }

    pub(crate) fn finish(mut self) -> Vec<TrackDigest> {
        for t in 0..self.tracks.len() {
            if self.tracks[t].in_leaf > 0 {
                self.end_leaf(t);
            }
        }
        while self.awaiting > 0 {
            self.collect(true);
        }
        self.tracks
            .drain(..)
            .map(|tr| {
                let (window_level, windows, content_digest) = tr.tree.finish();
                let (_, timing_windows, timing_digest) = tr.timing.finish();
                let mut h = blake3::Hasher::new();
                h.update(&[2]);
                h.update(&content_digest);
                h.update(&timing_digest);
                let digest = *h.finalize().as_bytes();
                let mut set = [0u8; 16];
                let mut h = blake3::Hasher::new();
                h.update(&tr.set.to_le_bytes());
                h.update(&(tr.packets - tr.no_ts).to_le_bytes());
                set.copy_from_slice(&h.finalize().as_bytes()[..16]);
                TrackDigest {
                    timestamp_scale: tr.scale,
                    encoding: tr.encoding,
                    packets: tr.packets,
                    first_timestamp: tr.first,
                    last_timestamp: tr.last,
                    packets_without_timestamp: tr.no_ts,
                    untimed_packets: tr.untimed,
                    undecodable: tr.undecodable,
                    digest,
                    content_digest,
                    timing_digest,
                    timestamp_set: set,
                    window_level,
                    windows,
                    timing_windows,
                }
            })
            .collect()
    }
}

impl Drop for Digests {
    /// Ends every open pooled leaf, so the workers drop its hasher.
    fn drop(&mut self) {
        let Some(pool) = POOL.get() else { return };
        for (t, tr) in self.tracks.iter().enumerate() {
            if tr.in_leaf > 0 && tr.inline.is_none() {
                let k = (self.id, t, tr.leaf);
                let _ = pool.senders[tr.worker].send(Msg::End(k, self.results_tx.clone()));
            }
        }
    }
}
