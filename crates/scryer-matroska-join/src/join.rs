//! The join itself: header checks, the interleaving merge, and the writer.

use std::collections::{HashMap, HashSet};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};

use crate::digest::{Digests, TrackDigest, frames};
use crate::ebml::{self, id};
use crate::error::{InputRef, JoinError, Malformation};
use crate::job::{InputSource, JoinJob, JoinLimits};
use crate::pose;
use crate::reader::{Block, Header, MkvReader, RawErr, TrackEntry};
use crate::tags::{self, TagSource};

/// The muxing and writing application written to the output's Info.
pub const WRITING_APP: &str = "scryer-matroska-join";

/// Bytes kept at the head of the Segment for the SeekHead.
pub(crate) const SEEKHEAD_RESERVE: usize = 256;
/// A cluster closes once it holds this many bytes.
const CLUSTER_MAX_BYTES: u64 = 5 << 20;
/// A cluster closes once it spans this much time.
pub(crate) const CLUSTER_MAX_NS: u64 = 5_000_000_000;
/// Buffer for the output and for copying attachment data.
pub(crate) const OUT_BUFFER: usize = 1 << 20;
/// TrackType of a subtitle track.
pub(crate) const TRACK_TYPE_SUBTITLE: u64 = 0x11;

/// What the join wrote. `D` is what is kept per track of the packets as
/// written: their [`TrackDigest`] from [`join`], nothing from
/// [`join_without_digests`].
#[derive(Debug, Clone, PartialEq)]
pub struct JoinReport<D = TrackDigest> {
    /// The output's TimestampScale (ns per tick): the inputs' own, unchanged.
    pub timestamp_scale: u64,
    pub tracks: Vec<TrackReport<D>>,
    pub clusters: u64,
    pub cue_points: u64,
    /// Bytes written.
    pub bytes: u64,
    /// The Segment Duration written, in ticks.
    pub duration_ticks: f64,
    pub chapters: bool,
    pub tags: bool,
    pub attachments: bool,
}

/// One output track.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackReport<D = TrackDigest> {
    pub number: u64,
    pub uid: u64,
    /// Matroska TrackType (1 video, 2 audio, 17 subtitle, ...).
    pub kind: u64,
    pub codec_id: String,
    pub packets: u64,
    pub first_timestamp: Option<i64>,
    pub last_timestamp: Option<i64>,
    /// The display turn the written entry states, in degrees
    /// counter-clockwise; `None` when it states none or a pose that is not
    /// a plain turn (a flip or a spherical projection).
    pub turn: Option<f64>,
    /// The packets as written, in the form a source's are compared by.
    pub digest: D,
}

/// What the join keeps of the blocks it writes, per output track.
trait Kept {
    type Track;
    /// Takes a block of output track index `t`. A block whose lacing does
    /// not fit its data is refused either way.
    fn add_block(&mut self, t: usize, b: Block) -> Result<(), Malformation>;
    fn finish(self) -> Vec<Self::Track>;
}

impl Kept for Digests {
    type Track = TrackDigest;
    fn add_block(&mut self, t: usize, b: Block) -> Result<(), Malformation> {
        Digests::add_block(self, t, b)
    }
    fn finish(self) -> Vec<TrackDigest> {
        Digests::finish(self)
    }
}

/// Keeps nothing, but checks each block's lacing exactly as [`Digests`]
/// does when it splits the block into frames.
struct LacingChecked {
    /// Per output track: its DefaultDuration, in ns.
    default_duration_ns: Vec<Option<u64>>,
    scale: u64,
}

impl Kept for LacingChecked {
    type Track = ();
    fn add_block(&mut self, t: usize, b: Block) -> Result<(), Malformation> {
        frames(&b, self.default_duration_ns[t], self.scale, |_, _, _| {})
    }
    fn finish(self) -> Vec<()> {
        vec![(); self.default_duration_ns.len()]
    }
}

/// [`LacingChecked`], and each copied track checked against what was
/// served of its source as its blocks are written.
struct CopiesChecked<'a> {
    lacing: LacingChecked,
    checking: crate::served::Checking<'a>,
}

impl Kept for CopiesChecked<'_> {
    type Track = Option<crate::ServedOutcome>;
    fn add_block(&mut self, t: usize, b: Block) -> Result<(), Malformation> {
        let lacing = &self.lacing;
        frames(
            &b,
            lacing.default_duration_ns[t],
            lacing.scale,
            |_, _, _| {},
        )?;
        self.checking.block(t, &b);
        Ok(())
    }
    fn finish(self) -> Vec<Option<crate::ServedOutcome>> {
        self.checking.finish()
    }
}

pub(crate) type Reader<'a> = MkvReader<Box<dyn Read + 'a>>;

pub(crate) fn open<'a, S: InputSource + ?Sized>(
    s: &'a S,
    input: InputRef,
    limits: &JoinLimits,
) -> Result<Reader<'a>, JoinError> {
    let r = s.open().map_err(|e| JoinError::InputUnreadable {
        input,
        kind: e.kind(),
    })?;
    MkvReader::open(r, limits).map_err(|e| e.with(input))
}

/// Opens an input to stream its blocks. Its header was read and kept (or
/// dropped) before any output, so the copy held here is released: an open
/// input then holds its read buffer, its Tracks and one staged block.
fn open_to_stream<'a, S: InputSource + ?Sized>(
    s: &'a S,
    input: InputRef,
    limits: &JoinLimits,
) -> Result<Reader<'a>, JoinError> {
    let mut r = open(s, input, limits)?;
    r.header.title = None;
    r.header.chapters = None;
    r.header.tags = None;
    Ok(r)
}

pub(crate) fn out_err(e: io::Error) -> JoinError {
    JoinError::OutputUnwritable { kind: e.kind() }
}

/// Joins `job` into `sink`, front to back, then seeks back to fill in sizes,
/// the duration and the SeekHead. Blocking; run it off the async runtime.
///
/// Every packet is copied byte for byte with its timestamp unchanged: the
/// output uses the inputs' TimestampScale (inputs that differ are refused),
/// so no timestamp is converted or rounded.
///
/// Every output track's packets are digested as they are written, for
/// [`crate::compare`]. A caller that does not compare uses
/// [`join_without_digests`], which writes the same bytes and refuses the
/// same inputs.
pub fn join<S: InputSource, W: Write + Seek>(
    job: &JoinJob<S>,
    sink: W,
) -> Result<JoinReport, JoinError> {
    join_keeping(job, sink, |entries, scale, max_frame| {
        Digests::new(entries.iter().copied(), scale, max_frame)
    })
}

/// [`join`] without the per-track digests: the same output and the same
/// refusals, without hashing every packet.
pub fn join_without_digests<S: InputSource, W: Write + Seek>(
    job: &JoinJob<S>,
    sink: W,
) -> Result<JoinReport<()>, JoinError> {
    join_keeping(job, sink, |entries, scale, _| LacingChecked {
        default_duration_ns: entries.iter().map(|t| t.default_duration_ns).collect(),
        scale,
    })
}

/// [`join_without_digests`], checking each copied track of `check` as it
/// is written: the same output and refusals, and one
/// [`crate::ServedOutcome`] per copy, in `check`'s order. Nothing is read
/// back.
pub fn join_checking_copies<S: InputSource, W: Write + Seek>(
    job: &JoinJob<S>,
    sink: W,
    check: &crate::CopyCheck,
) -> Result<(JoinReport<()>, Vec<crate::ServedOutcome>), JoinError> {
    let report = join_keeping(job, sink, |entries, scale, max_frame| CopiesChecked {
        lacing: LacingChecked {
            default_duration_ns: entries.iter().map(|t| t.default_duration_ns).collect(),
            scale,
        },
        checking: check.bind(entries, scale, max_frame),
    })?;
    let by_track: Vec<Option<crate::ServedOutcome>> =
        report.tracks.iter().map(|t| t.digest.clone()).collect();
    let outcomes = check.outcomes(&by_track);
    let JoinReport {
        timestamp_scale,
        tracks,
        clusters,
        cue_points,
        bytes,
        duration_ticks,
        chapters,
        tags,
        attachments,
    } = report;
    let tracks = tracks
        .into_iter()
        .map(|t| TrackReport {
            number: t.number,
            uid: t.uid,
            kind: t.kind,
            codec_id: t.codec_id,
            packets: t.packets,
            first_timestamp: t.first_timestamp,
            last_timestamp: t.last_timestamp,
            turn: t.turn,
            digest: (),
        })
        .collect();
    Ok((
        JoinReport {
            timestamp_scale,
            tracks,
            clusters,
            cue_points,
            bytes,
            duration_ticks,
            chapters,
            tags,
            attachments,
        },
        outcomes,
    ))
}

fn join_keeping<S: InputSource, W: Write + Seek, K: Kept>(
    job: &JoinJob<S>,
    sink: W,
    keep: impl FnOnce(&[&TrackEntry], u64, u64) -> K,
) -> Result<JoinReport<K::Track>, JoinError> {
    let limits = &job.limits;
    if (job.segments.is_empty() && job.side.is_empty())
        || job.segments.len() > limits.max_segments
        || job.side.len() > limits.max_side_pieces
    {
        return Err(JoinError::JobOutOfBounds);
    }

    // ---- headers
    let mut scale: Option<u64> = None;
    let mut check_scale = |h: &Header, input: InputRef| -> Result<(), JoinError> {
        match scale {
            None => {
                scale = Some(h.timestamp_scale);
                Ok(())
            }
            Some(s) if s == h.timestamp_scale => Ok(()),
            Some(s) => Err(JoinError::TimestampScaleMismatch {
                input,
                scale: h.timestamp_scale,
                expected: s,
            }),
        }
    };
    // Every input's header is read here, before any output: the EBML head
    // must cover the DocType versions of every input whose blocks and
    // TrackEntry children are copied, and two numbers per input are all
    // that is kept of the inputs after the first.
    let mut doc_version = 4u64;
    let mut doc_read_version = 2u64;
    let mut seg0: Option<Header> = None;
    for (i, s) in job.segments.iter().enumerate() {
        let h = open(s, InputRef::Segment(i), limits)?.header;
        check_scale(&h, InputRef::Segment(i))?;
        doc_version = doc_version.max(h.doc_type_version);
        doc_read_version = doc_read_version.max(h.doc_type_read_version);
        if h.tracks.len() != 1 || h.tracks[0].kind != 1 {
            return Err(JoinError::SegmentNotVideoOnly { segment: i });
        }
        let mut h = h;
        if let Some(turn) = job.video_turn {
            // Segments of one encode can come from ffmpeg builds that
            // differ in whether they carry the turn: each states it or
            // none, and the rest of the entry is the same.
            let video = &mut h.tracks[0];
            video.children = pose::turned_children(&video.children, turn)
                .ok_or(JoinError::SegmentTurnMismatch { segment: i })?;
        }
        let same = |a: &TrackEntry, b: &TrackEntry| match job.video_turn {
            Some(_) => pose::without_pose(&a.children) == pose::without_pose(&b.children),
            None => a.same_stream(b),
        };
        match &seg0 {
            Some(h0) if !same(&h0.tracks[0], &h.tracks[0]) => {
                return Err(JoinError::SegmentTrackMismatch { segment: i });
            }
            Some(_) => {}
            None => seg0 = Some(h),
        }
    }
    let mut side0: Option<Header> = None;
    for (i, p) in job.side.iter().enumerate() {
        let h = open(&p.source, InputRef::SidePiece(i), limits)?.header;
        check_scale(&h, InputRef::SidePiece(i))?;
        doc_version = doc_version.max(h.doc_type_version);
        doc_read_version = doc_read_version.max(h.doc_type_read_version);
        if let Some(h0) = &side0 {
            let same = h.tracks.len() == h0.tracks.len()
                && h.tracks
                    .iter()
                    .zip(&h0.tracks)
                    .all(|(a, b)| a.number == b.number && a.same_stream(b));
            if !same {
                return Err(JoinError::SideLayoutMismatch { piece: i });
            }
        }
        let mut named = HashSet::new();
        let ledger_ok = p.tracks.len() == h.tracks.len()
            && p.tracks
                .iter()
                .all(|c| named.insert(c.track) && h.tracks.iter().any(|t| t.number == c.track));
        if !ledger_ok {
            return Err(JoinError::LedgerMismatch { piece: i });
        }
        if side0.is_none() {
            side0 = Some(h);
        }
    }
    // The metadata input is read only when no side piece carries the
    // chapters and attachments. Its timestamp scale is not checked: nothing
    // timed is copied from it (chapter times are in nanoseconds).
    let mut meta0: Option<Header> = None;
    if let (Some(m), true) = (&job.metadata, job.side.is_empty()) {
        let h = open(&m.source, InputRef::Metadata, limits)?.header;
        if m.attachments && h.attachments.is_none() {
            return Err(JoinError::MetadataAttachmentsMissing);
        }
        if h.chapters.is_some() || h.attachments.is_some() {
            doc_version = doc_version.max(h.doc_type_version);
            doc_read_version = doc_read_version.max(h.doc_type_read_version);
            meta0 = Some(h);
        }
    }
    let scale = scale.unwrap_or(1_000_000);

    // ---- output tracks: the video track first, then the side tracks in order
    let mut entries: Vec<&TrackEntry> = vec![];
    if let Some(h) = &seg0 {
        entries.push(&h.tracks[0]);
    }
    if let Some(h) = &side0 {
        entries.extend(h.tracks.iter());
    }
    if entries.len() > limits.max_tracks {
        return Err(JoinError::JobOutOfBounds);
    }
    let mut used = HashSet::new();
    let mut uids = vec![];
    for t in &entries {
        match t.uid.filter(|u| *u != 0 && !used.contains(u)) {
            Some(u) => {
                used.insert(u);
                uids.push(u);
            }
            None => uids.push(0),
        }
    }
    let mut next_uid = 1u64;
    for u in uids.iter_mut().filter(|u| **u == 0) {
        while used.contains(&next_uid) {
            next_uid += 1;
        }
        *u = next_uid;
        used.insert(next_uid);
    }
    let video_out = seg0.as_ref().map(|_| 1u64);
    let side_base = u64::from(seg0.is_some());
    let mut video_uids = HashMap::new();
    let mut side_uids = HashMap::new();
    for (i, t) in entries.iter().enumerate() {
        let Some(input_uid) = t.uid else { continue };
        if seg0.is_some() && i == 0 {
            video_uids.insert(input_uid, uids[i]);
        } else {
            side_uids.insert(input_uid, uids[i]);
        }
    }
    // Cues index the video track; without segments, the first video track
    // the side stream carries, if any.
    let cue_track = video_out.or_else(|| {
        entries
            .iter()
            .position(|t| t.kind == 1)
            .map(|i| i as u64 + 1)
    });

    // ---- what is carried from which input
    let (meta_header, meta_input) = match (&side0, &seg0) {
        (Some(h), _) => (h, InputRef::SidePiece(0)),
        (None, Some(h)) => (h, InputRef::Segment(0)),
        (None, None) => return Err(JoinError::JobOutOfBounds),
    };
    let chapters = side0
        .as_ref()
        .and_then(|h| h.chapters.as_ref())
        .or_else(|| seg0.as_ref().and_then(|h| h.chapters.as_ref()))
        .or_else(|| meta0.as_ref().and_then(|h| h.chapters.as_ref()));
    let from =
        |h: &Option<Header>, input| h.as_ref().and_then(|h| h.attachments).map(|a| (a, input));
    let attachments = from(&side0, InputRef::SidePiece(0))
        .or_else(|| from(&seg0, InputRef::Segment(0)))
        .or_else(|| from(&meta0, InputRef::Metadata));

    // ---- header out
    let mut w = Out {
        w: BufWriter::with_capacity(OUT_BUFFER, sink),
        pos: 0,
        crc: None,
    };
    let mut ebml_head = vec![];
    ebml::put_uint(&mut ebml_head, id::EBML_VERSION, 1);
    ebml::put_uint(&mut ebml_head, id::EBML_READ_VERSION, 1);
    ebml::put_uint(&mut ebml_head, id::EBML_MAX_ID_LENGTH, 4);
    ebml::put_uint(&mut ebml_head, id::EBML_MAX_SIZE_LENGTH, 8);
    ebml::put_elem(&mut ebml_head, id::DOC_TYPE, b"matroska");
    // At least what FFmpeg writes (4 and 2), and never below what any input
    // declares: its TrackEntry children and blocks are copied verbatim and
    // may need it.
    ebml::put_uint(&mut ebml_head, id::DOC_TYPE_VERSION, doc_version);
    ebml::put_uint(&mut ebml_head, id::DOC_TYPE_READ_VERSION, doc_read_version);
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
    if let Some(t) = &meta_header.title {
        ebml::put_elem(&mut info, id::TITLE, t);
    }
    ebml::put_elem(&mut info, id::MUXING_APP, WRITING_APP.as_bytes());
    ebml::put_elem(&mut info, id::WRITING_APP, WRITING_APP.as_bytes());
    let dur_in_info = info.len() + 3; // Duration id (2) + size (1)
    ebml::put_float(&mut info, id::DURATION, 0.0);
    let mut buf = vec![];
    ebml::put_master_crc(&mut buf, id::INFO, &info);
    // Rewritten whole once the Duration is known: its CRC-32 covers it.
    let info_at = w.pos;
    w.put(&buf)?;

    seeks.push((id::TRACKS, w.pos - seg0_at));
    let mut tracks_payload = vec![];
    for (i, t) in entries.iter().enumerate() {
        let mut e = vec![];
        ebml::put_uint(&mut e, id::TRACK_NUMBER, i as u64 + 1);
        ebml::put_uint(&mut e, id::TRACK_UID, uids[i]);
        for (cid, p) in &t.children {
            ebml::put_elem(&mut e, *cid, p);
        }
        ebml::put_elem(&mut tracks_payload, id::TRACK_ENTRY, &e);
    }
    let mut buf = vec![];
    ebml::put_master_crc(&mut buf, id::TRACKS, &tracks_payload);
    w.put(&buf)?;
    if let Some(c) = chapters {
        seeks.push((id::CHAPTERS, w.pos - seg0_at));
        let mut buf = vec![];
        ebml::put_master_crc(&mut buf, id::CHAPTERS, c);
        w.put(&buf)?;
    }
    // Attachments go before the first cluster, where FFmpeg's muxer and
    // mkvmerge both put them. The input's own copy sits before its first
    // cluster too (the reader records it only there), so this rereads only
    // the input's head.
    if let Some(((offset, size), input)) = attachments {
        seeks.push((id::ATTACHMENTS, w.pos - seg0_at));
        let src: &S = match (input, &job.metadata) {
            (InputRef::SidePiece(_), _) => &job.side[0].source,
            (InputRef::Metadata, Some(m)) => &m.source,
            _ => &job.segments[0],
        };
        copy_attachments(src, input, offset, size, &mut w)?;
    }

    // ---- packets
    let default_ticks: Vec<Option<f64>> = entries
        .iter()
        .map(|t| t.default_duration_ns.map(|d| d as f64 / scale as f64))
        .collect();
    let mut stats: Vec<TrackStats> = vec![TrackStats::default(); entries.len()];
    let mut digests = keep(&entries, scale, limits.max_block_bytes);
    let mut clusters = Clusters {
        current: None,
        count: 0,
        cues: vec![],
        cue_track,
        subtitle: entries
            .iter()
            .map(|t| t.kind == TRACK_TYPE_SUBTITLE)
            .collect(),
        max_cues: limits.max_cue_points,
        max_ticks: i64::try_from((CLUSTER_MAX_NS / scale).max(1)).unwrap_or(i64::MAX),
        seg0_at,
    };

    let mut video = match &seg0 {
        Some(h) => Some(VideoCursor {
            segments: &job.segments,
            limits,
            idx: 0,
            reader: None,
            staged: None,
            key: i64::MIN,
            pts: vec![],
            first: true,
            prev: None,
            frame_step: h.tracks[0]
                .default_duration_ns
                .and_then(|d| i64::try_from(d.div_ceil(scale)).ok())
                .map(|s| s.saturating_add(1)),
        }),
        None => None,
    };
    let side_index: HashMap<u64, usize> = side0
        .as_ref()
        .map(|h| {
            h.tracks
                .iter()
                .enumerate()
                .map(|(i, t)| (t.number, i))
                .collect()
        })
        .unwrap_or_default();
    let mut sides = vec![];
    for (pi, p) in job.side.iter().enumerate() {
        let mut states = vec![TrackState::default(); side_index.len()];
        for c in &p.tracks {
            let Some(&t) = side_index.get(&c.track) else {
                return Err(JoinError::LedgerMismatch { piece: pi });
            };
            let st = &mut states[t];
            st.skip = c.skip_packets;
            st.keep = c.keep_packets;
            st.resume = c.resume_timestamp;
            st.start = c.start;
            st.end = c.end;
        }
        sides.push(SideCursor {
            piece: pi,
            reader: None,
            opened: false,
            states,
            index: &side_index,
            staged: None,
            done: false,
            key: i64::MIN,
        });
    }
    if let Some(v) = &mut video {
        v.advance()?;
    }
    // Per side track: the earliest piece that may still deliver packets of
    // it. It only moves forward, so finding it is linear over the whole join.
    let mut owner = vec![0usize; side_index.len()];
    // Per side track: the last packet joined (piece, timestamp).
    let mut joined_last: Vec<Option<i64>> = vec![None; side_index.len()];
    // The timestamp of the last key packet joined per side track. Packets
    // of a fast track such as TrueHD share millisecond timestamps, so a
    // piece may go on at the timestamp the previous one ended on, but only
    // at a key packet the previous piece did not already hold.
    let mut joined_last_key: Vec<Option<i64>> = vec![None; side_index.len()];
    // A piece is opened when it first owns a track and released when its
    // last continuation ends, so the pieces open at once are those owning a
    // track plus those waiting on a track an earlier piece still owns.
    let max_open = side_index.len().max(1);

    loop {
        loop {
            for (t, o) in owner.iter_mut().enumerate() {
                while *o < sides.len() && !sides[*o].owes(t) {
                    *o += 1;
                }
            }
            let Some(&o) = owner.iter().find(|&&o| o < sides.len() && !sides[o].opened) else {
                break;
            };
            // Counted only when a piece is about to open: at most once per piece.
            if sides.iter().filter(|s| s.reader.is_some()).count() >= max_open {
                return Err(JoinError::JobOutOfBounds);
            }
            sides[o].open(&job.side[o].source, limits)?;
        }
        let mut pick: Option<(i64, usize)> = video
            .as_ref()
            .and_then(|v| v.staged.as_ref().map(|_| (v.key, 0)));
        for (i, s) in sides.iter().enumerate() {
            if let Some((t, _, _)) = &s.staged
                && owner[*t] == i
                && pick.is_none_or(|(k, _)| s.key < k)
            {
                pick = Some((s.key, i + 1));
            }
        }
        let Some((_, which)) = pick else { break };
        if which == 0 {
            let Some(v) = video.as_mut() else { break };
            let Some(b) = v.staged.take() else { break };
            let input = InputRef::Segment(v.idx);
            v.advance()?;
            clusters.write(&mut w, 1, &b, input)?;
            stats[0].add(&b, default_ticks[0]);
            let at = b.ts as u64;
            digests
                .add_block(0, b)
                .map_err(|what| malformed_block(input, at, what))?;
        } else {
            let s = &mut sides[which - 1];
            let Some((t, b, first)) = s.staged.take() else {
                break;
            };
            let piece = s.piece;
            if first {
                let track = side0.as_ref().map_or(0, |h| h.tracks[t].number);
                let st = &s.states[t];
                if let Some(r) = st.resume
                    && r != b.ts
                {
                    return Err(JoinError::SideResumeMismatch {
                        piece,
                        track,
                        expected: r,
                        found: Some(b.ts),
                    });
                }
                if let Some(prev) = joined_last[t] {
                    if !b.key {
                        return Err(JoinError::SideResumeNotKey { piece, track });
                    }
                    if b.ts < prev || joined_last_key[t] == Some(b.ts) {
                        return Err(JoinError::SideOverlap {
                            piece,
                            track,
                            previous_last: prev,
                            first: b.ts,
                        });
                    }
                }
            }
            joined_last[t] = Some(b.ts);
            if b.key {
                joined_last_key[t] = Some(b.ts);
            }
            s.advance()?;
            let out_track = side_base + t as u64 + 1;
            clusters.write(&mut w, out_track, &b, InputRef::SidePiece(piece))?;
            let o = out_track as usize - 1;
            stats[o].add(&b, default_ticks[o]);
            let at = b.ts as u64;
            digests
                .add_block(o, b)
                .map_err(|what| malformed_block(InputRef::SidePiece(piece), at, what))?;
        }
    }
    // A piece that keeps nothing never owned a track; it is still read
    // through, one at a time, so its structure and tail are checked.
    for (pi, s) in sides.iter_mut().enumerate() {
        if !s.opened {
            s.open(&job.side[pi].source, limits)?;
        }
    }
    clusters.close(&mut w)?;
    check_side_continuity(&sides, side0.as_ref())?;
    drop(sides);
    drop(video);

    // ---- index and trailing elements
    let mut cue_points = 0u64;
    if !clusters.cues.is_empty() {
        seeks.push((id::CUES, w.pos - seg0_at));
        let (cues, points) = cues_payload(&mut clusters.cues);
        cue_points = points;
        let mut buf = vec![];
        ebml::put_master_crc(&mut buf, id::CUES, &cues);
        w.put(&buf)?;
    }

    let durations: Vec<(u64, u64)> = stats
        .iter()
        .enumerate()
        .filter(|(_, s)| s.packets > 0)
        .map(|(i, s)| {
            (
                uids[i],
                (s.end_ticks.max(0.0) * scale as f64).round() as u64,
            )
        })
        .collect();
    let mut sources = vec![];
    if let Some(t) = seg0.as_ref().and_then(|h| h.tags.as_deref()) {
        sources.push(TagSource {
            tags: t,
            uids: &video_uids,
            keep_untargeted: side0.is_none(),
        });
    }
    if let Some(t) = side0.as_ref().and_then(|h| h.tags.as_deref()) {
        sources.push(TagSource {
            tags: t,
            uids: &side_uids,
            keep_untargeted: true,
        });
    }
    let tags_payload = tags::rebuild(&sources, &durations).map_err(|()| JoinError::Malformed {
        input: meta_input,
        at: 0,
        what: Malformation::BadHeader,
    })?;
    let wrote_tags = !tags_payload.is_empty();
    if wrote_tags {
        seeks.push((id::TAGS, w.pos - seg0_at));
        let mut buf = vec![];
        ebml::put_master_crc(&mut buf, id::TAGS, &tags_payload);
        w.put(&buf)?;
    }

    // ---- fix-ups
    let total = w.pos;
    let duration_ticks = stats.iter().map(|s| s.end_ticks).fold(0.0f64, f64::max);
    w.patch(seg_size_at, &ebml::size8(total - seg0_at))?;
    info[dur_in_info..dur_in_info + 8].copy_from_slice(&duration_ticks.to_be_bytes());
    let mut buf = vec![];
    ebml::put_master_crc(&mut buf, id::INFO, &info);
    w.patch(info_at, &buf)?;
    w.patch(seg0_at, &seek_head(&seeks))?;
    w.w.flush().map_err(out_err)?;

    Ok(JoinReport {
        timestamp_scale: scale,
        tracks: entries
            .iter()
            .zip(digests.finish())
            .enumerate()
            .map(|(i, (t, d))| TrackReport {
                number: i as u64 + 1,
                uid: uids[i],
                kind: t.kind,
                codec_id: String::from_utf8_lossy(&t.codec_id)
                    .trim_end_matches('\0')
                    .to_string(),
                packets: stats[i].packets,
                first_timestamp: stats[i].first,
                last_timestamp: stats[i].last,
                turn: pose::turn_of(&t.children),
                digest: d,
            })
            .collect(),
        clusters: clusters.count,
        cue_points,
        bytes: total,
        duration_ticks,
        chapters: chapters.is_some(),
        tags: wrote_tags,
        attachments: attachments.is_some(),
    })
}

/// The Cues payload for `cues` and its number of CuePoints. Blocks leave
/// in merge order, which a subtitle may precede by less than its own
/// duration, so the entries are sorted: CuePoints go out in CueTime order,
/// and entries with the same CueTime share one CuePoint, as FFmpeg's muxer
/// writes them.
pub(crate) fn cues_payload(cues: &mut [Cue]) -> (Vec<u8>, u64) {
    cues.sort_unstable();
    let mut out = vec![];
    let mut points = 0u64;
    for group in cues.chunk_by(|a, b| a.ts == b.ts) {
        let mut cp = vec![];
        ebml::put_uint(&mut cp, id::CUE_TIME, group[0].ts);
        for c in group {
            let mut ctp = vec![];
            ebml::put_uint(&mut ctp, id::CUE_TRACK, c.track);
            ebml::put_uint(&mut ctp, id::CUE_CLUSTER_POSITION, c.cluster);
            ebml::put_uint(&mut ctp, id::CUE_RELATIVE_POSITION, c.rel);
            if let Some(d) = c.duration {
                ebml::put_uint(&mut ctp, id::CUE_DURATION, d);
            }
            ebml::put_elem(&mut cp, id::CUE_TRACK_POSITIONS, &ctp);
        }
        ebml::put_elem(&mut out, id::CUE_POINT, &cp);
        points += 1;
    }
    (out, points)
}

/// A block whose lacing does not fit its data. The reader does not split
/// laces, so this is found as the block is joined; `at` is its timestamp.
fn malformed_block(input: InputRef, at: u64, what: Malformation) -> JoinError {
    JoinError::Malformed { input, at, what }
}

/// The SeekHead padded with Void to exactly [`SEEKHEAD_RESERVE`] bytes.
pub(crate) fn seek_head(seeks: &[(u32, u64)]) -> Vec<u8> {
    let mut entries = vec![];
    for (eid, pos) in seeks {
        let mut idb = vec![];
        ebml::put_id(&mut idb, *eid);
        let mut s = vec![];
        ebml::put_elem(&mut s, id::SEEK_ID, &idb);
        ebml::put_uint(&mut s, id::SEEK_POSITION, *pos);
        ebml::put_elem(&mut entries, id::SEEK, &s);
    }
    // Header: 4-byte id plus a size field whose length is chosen so that
    // the Void filling the rest is never one byte (a Void needs two).
    let payload = entries.len() + ebml::CRC32_ELEMENT_LEN;
    let base = 4 + payload;
    let mut size_len = ebml::size_len(payload as u64);
    if SEEKHEAD_RESERVE - (base + size_len) == 1 {
        size_len += 1;
    }
    let mut out = vec![];
    ebml::put_id(&mut out, id::SEEK_HEAD);
    let marked = (payload as u64) | (1u64 << (7 * size_len));
    out.extend_from_slice(&marked.to_be_bytes()[8 - size_len..]);
    out.extend_from_slice(&ebml::crc32_element(ebml::crc32(&entries)));
    out.extend_from_slice(&entries);
    let rest = SEEKHEAD_RESERVE - out.len();
    if rest > 0 {
        out.extend(ebml::void(rest));
    }
    out
}

pub(crate) struct Out<W: Write + Seek> {
    pub(crate) w: BufWriter<W>,
    pub(crate) pos: u64,
    /// The running CRC-32 of the streamed master being written (a Cluster
    /// or Attachments), over every byte after its CRC-32 element.
    pub(crate) crc: Option<crc_turbo::Digest>,
}

impl<W: Write + Seek> Out<W> {
    pub(crate) fn put(&mut self, b: &[u8]) -> Result<(), JoinError> {
        if let Some(c) = &mut self.crc {
            c.update(b);
        }
        self.put_raw(b)
    }

    /// Writes without adding to the running CRC-32.
    fn put_raw(&mut self, b: &[u8]) -> Result<(), JoinError> {
        self.w.write_all(b).map_err(out_err)?;
        self.pos += b.len() as u64;
        Ok(())
    }

    /// Starts a streamed level-1 master: its id, an 8-byte size and a
    /// CRC-32 element, both patched by [`Out::end_master`]. Returns where
    /// the size field starts.
    pub(crate) fn begin_master(&mut self, eid: u32) -> Result<u64, JoinError> {
        let mut buf = vec![];
        ebml::put_id(&mut buf, eid);
        self.put_raw(&buf)?;
        let size_at = self.pos;
        self.put_raw(&ebml::SIZE8_UNKNOWN)?;
        self.put_raw(&ebml::crc32_element(0))?;
        self.crc = Some(crc_turbo::Digest::new(ebml::CRC32_ALGORITHM));
        Ok(size_at)
    }

    /// Ends the master begun at `size_at`: patches its size and CRC-32.
    pub(crate) fn end_master(&mut self, size_at: u64) -> Result<(), JoinError> {
        let crc = self.crc.take().map_or(0, |c| c.finalize() as u32);
        let mut fix = ebml::size8(self.pos - size_at - 8).to_vec();
        fix.extend_from_slice(&ebml::crc32_element(crc));
        self.patch(size_at, &fix)
    }

    /// Takes the running CRC-32 of the bytes written so far and restarts it
    /// empty, for a stretch whose bytes are patched after they are written.
    fn take_crc(&mut self) -> Option<crc_turbo::Digest> {
        let fresh = self
            .crc
            .as_ref()
            .map(|_| crc_turbo::Digest::new(ebml::CRC32_ALGORITHM));
        std::mem::replace(&mut self.crc, fresh)
    }

    /// Restores a running CRC-32 taken with [`Out::take_crc`], extended by
    /// `patched` (the final bytes of the patched stretch) and by everything
    /// written since it was taken.
    fn rejoin_crc(&mut self, before: Option<crc_turbo::Digest>, patched: &[u8]) {
        let (Some(mut acc), Some(after)) = (before, self.crc.take()) else {
            return;
        };
        let mut mid = crc_turbo::Digest::new(ebml::CRC32_ALGORITHM);
        mid.update(patched);
        for part in [&mid, &after] {
            if part.get_amount() > 0 {
                acc.combine(part);
            }
        }
        self.crc = Some(acc);
    }

    /// Overwrites bytes already written at `at`, then returns to the end.
    pub(crate) fn patch(&mut self, at: u64, b: &[u8]) -> Result<(), JoinError> {
        self.w.seek(SeekFrom::Start(at)).map_err(out_err)?;
        self.w.write_all(b).map_err(out_err)?;
        self.w.seek(SeekFrom::Start(self.pos)).map_err(out_err)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Default)]
struct TrackStats {
    packets: u64,
    first: Option<i64>,
    last: Option<i64>,
    end_ticks: f64,
}

impl TrackStats {
    fn add(&mut self, b: &Block, default_ticks: Option<f64>) {
        self.packets += 1;
        self.first = Some(self.first.map_or(b.ts, |f| f.min(b.ts)));
        self.last = Some(self.last.map_or(b.ts, |l| l.max(b.ts)));
        let d = b
            .duration
            .map(|d| d as f64)
            .or(default_ticks)
            .unwrap_or(0.0);
        self.end_ticks = self.end_ticks.max(b.ts as f64 + d);
    }
}

pub(crate) struct OpenCluster {
    start: u64,
    size_at: u64,
    ts: i64,
    has_blocks: bool,
}

/// One cue entry: CueTime, CueTrack, CueClusterPosition (in the segment),
/// CueRelativePosition (in the cluster's data) and CueDuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Cue {
    pub(crate) ts: u64,
    pub(crate) track: u64,
    pub(crate) cluster: u64,
    pub(crate) rel: u64,
    pub(crate) duration: Option<u64>,
}

pub(crate) struct Clusters {
    pub(crate) current: Option<OpenCluster>,
    pub(crate) count: u64,
    pub(crate) cues: Vec<Cue>,
    /// The video track: its key frames start clusters and are indexed.
    pub(crate) cue_track: Option<u64>,
    /// Output tracks (by number - 1) whose key blocks are indexed with a
    /// CueDuration: the subtitle tracks.
    pub(crate) subtitle: Vec<bool>,
    pub(crate) max_cues: usize,
    pub(crate) max_ticks: i64,
    pub(crate) seg0_at: u64,
}

impl Clusters {
    pub(crate) fn write<W: Write + Seek>(
        &mut self,
        w: &mut Out<W>,
        track: u64,
        b: &Block,
        input: InputRef,
    ) -> Result<(), JoinError> {
        let cue_key = Some(track) == self.cue_track && b.key;
        let new = match &self.current {
            None => true,
            Some(c) => {
                let rel = b.ts.saturating_sub(c.ts);
                (cue_key && c.has_blocks)
                    || !(i64::from(i16::MIN)..=i64::from(i16::MAX)).contains(&rel)
                    || w.pos - c.start > CLUSTER_MAX_BYTES
                    || rel > self.max_ticks
            }
        };
        if new {
            self.close(w)?;
            let cts = if b.ts < 0 {
                if b.ts < i64::from(i16::MIN) {
                    return Err(JoinError::TimestampOutOfRange {
                        input,
                        timestamp: b.ts,
                    });
                }
                0
            } else {
                b.ts
            };
            let start = w.pos;
            let size_at = w.begin_master(id::CLUSTER)?;
            let mut buf = vec![];
            ebml::put_uint(&mut buf, id::CLUSTER_TIMESTAMP, cts as u64);
            w.put(&buf)?;
            self.current = Some(OpenCluster {
                start,
                size_at,
                ts: cts,
                has_blocks: false,
            });
            self.count += 1;
        }
        let Some(c) = self.current.as_mut() else {
            return Ok(());
        };
        let subtitle_key = b.key
            && usize::try_from(track - 1)
                .ok()
                .and_then(|i| self.subtitle.get(i))
                .copied()
                .unwrap_or(false);
        if (cue_key || subtitle_key) && b.ts >= 0 && self.cues.len() < self.max_cues {
            self.cues.push(Cue {
                ts: b.ts as u64,
                track,
                cluster: c.start - self.seg0_at,
                rel: w.pos - (c.size_at + 8),
                duration: if subtitle_key {
                    b.duration.filter(|d| *d > 0)
                } else {
                    None
                },
            });
        }
        c.has_blocks = true;
        let rel = i16::try_from(b.ts - c.ts).map_err(|_| JoinError::TimestampOutOfRange {
            input,
            timestamp: b.ts,
        })?;
        let mut head = vec![];
        ebml::put_size(&mut head, track);
        head.extend_from_slice(&rel.to_be_bytes());
        head.push(b.flags);
        let data = b.data();
        let inner = (head.len() + data.len()) as u64;
        let mut buf = vec![];
        if b.simple {
            ebml::put_id(&mut buf, id::SIMPLE_BLOCK);
            ebml::put_size(&mut buf, inner);
        } else {
            let mut block_head = vec![];
            ebml::put_id(&mut block_head, id::BLOCK);
            ebml::put_size(&mut block_head, inner);
            ebml::put_id(&mut buf, id::BLOCK_GROUP);
            ebml::put_size(
                &mut buf,
                block_head.len() as u64 + inner + b.extra.len() as u64,
            );
            buf.extend_from_slice(&block_head);
        }
        buf.extend_from_slice(&head);
        w.put(&buf)?;
        w.put(data)?;
        if !b.simple {
            w.put(&b.extra)?;
        }
        Ok(())
    }

    pub(crate) fn close<W: Write + Seek>(&mut self, w: &mut Out<W>) -> Result<(), JoinError> {
        if let Some(c) = self.current.take() {
            w.end_master(c.size_at)?;
        }
        Ok(())
    }
}

/// The video segments, read one after another.
struct VideoCursor<'a, S> {
    segments: &'a [S],
    limits: &'a JoinLimits,
    idx: usize,
    reader: Option<Reader<'a>>,
    staged: Option<Block>,
    /// Running maximum timestamp: the merge key.
    key: i64,
    /// Timestamps of the current segment.
    pts: Vec<i64>,
    first: bool,
    /// The previous segment's last timestamp, and its last frame step with
    /// one tick for rounding.
    prev: Option<(i64, Option<i64>)>,
    /// The largest step allowed between segments, from DefaultDuration.
    frame_step: Option<i64>,
}

impl<S: InputSource> VideoCursor<'_, S> {
    fn advance(&mut self) -> Result<(), JoinError> {
        loop {
            let input = InputRef::Segment(self.idx);
            if self.reader.is_none() {
                let Some(s) = self.segments.get(self.idx) else {
                    self.staged = None;
                    return Ok(());
                };
                self.reader = Some(open_to_stream(s, input, self.limits)?);
                self.pts.clear();
                self.first = true;
            }
            let Some(r) = self.reader.as_mut() else {
                return Ok(());
            };
            match r.next_block().map_err(|e| e.with(input))? {
                Some(b) => {
                    if self.first && !b.key {
                        return Err(JoinError::SegmentNotKeyStart { segment: self.idx });
                    }
                    self.first = false;
                    if self.pts.len() >= self.limits.max_frames_per_segment {
                        return Err(JoinError::SegmentTooLong {
                            segment: self.idx,
                            limit: self.limits.max_frames_per_segment,
                        });
                    }
                    self.pts.push(b.ts);
                    self.key = self.key.max(b.ts);
                    self.staged = Some(b);
                    return Ok(());
                }
                None => {
                    self.finish_segment()?;
                    self.reader = None;
                    self.idx += 1;
                }
            }
        }
    }

    /// Checks the segment just read against itself and the one before it.
    /// A seam may be as long as the longest of the [`CADENCE_STEPS`] frame
    /// steps on either side of it.
    fn finish_segment(&mut self) -> Result<(), JoinError> {
        let segment = self.idx;
        if self.pts.is_empty() {
            return Err(JoinError::SegmentEmpty { segment });
        }
        self.pts.sort_unstable();
        if let Some(w) = self.pts.windows(2).find(|w| w[0] == w[1]) {
            return Err(JoinError::SegmentOverlap {
                segment,
                previous_last: w[0],
                first: w[1],
            });
        }
        let n = self.pts.len();
        let (first, last) = (self.pts[0], self.pts[n - 1]);
        // The longest of the steps next to each end: a pulled-down film's
        // frames alternate short and long, so the step at a seam can be a
        // long one while its neighbours are short.
        let longest = |steps: &[i64]| steps.windows(2).map(|w| w[1] - w[0]).max();
        let first_step = longest(&self.pts[..n.min(CADENCE_STEPS + 1)]);
        let last_step = longest(&self.pts[n.saturating_sub(CADENCE_STEPS + 1)..]);
        if let Some((prev_last, prev_step)) = self.prev {
            if first <= prev_last {
                return Err(JoinError::SegmentOverlap {
                    segment,
                    previous_last: prev_last,
                    first,
                });
            }
            // The longest frame on either side of the seam, as the frames'
            // own times give it, or the declared frame duration when that
            // is longer: a mixed or variable rate source has real long
            // frames, and a seam inside its slow part is not a lost frame.
            if let Some(allowed) = [self.frame_step, prev_step, first_step.map(|s| s + 1)]
                .into_iter()
                .flatten()
                .max()
                && first - prev_last > allowed
            {
                return Err(JoinError::SegmentGap {
                    segment,
                    previous_last: prev_last,
                    first,
                    allowed_step: allowed,
                });
            }
        }
        self.prev = Some((last, last_step.map(|s| s + 1)));
        Ok(())
    }
}

/// How many frame steps next to a segment's end are read for the longest
/// frame a seam may have: one pull-down cadence, which repeats within five
/// frames.
const CADENCE_STEPS: usize = 5;

/// The ledger state of one track in one side piece.
#[derive(Debug, Clone, Default)]
struct TrackState {
    skip: u64,
    keep: Option<u64>,
    resume: Option<i64>,
    start: Option<crate::job::Boundary>,
    end: Option<crate::job::Boundary>,
    /// The start boundary was met (or there is none).
    started: bool,
    /// The end boundary was met.
    ended: bool,
    /// Blocks of the track read from the piece.
    seen: u64,
    /// Blocks kept.
    kept: u64,
    first_kept: Option<i64>,
    /// The first block read after the kept ones, when the piece has it.
    after_keep: Option<i64>,
}

impl TrackState {
    fn keep_reached(&self) -> bool {
        self.ended || self.keep.is_some_and(|k| self.kept >= k)
    }

    /// What a killed run's piece must hold of the track before its cut
    /// tail: what the ledger keeps, or every block before a
    /// [`crate::job::Boundary::From`] end.
    fn cut_allowed(&self) -> bool {
        self.keep_reached() || matches!(self.end, Some(crate::job::Boundary::From(_)))
    }
}

struct SideCursor<'a> {
    piece: usize,
    reader: Option<Reader<'a>>,
    /// Opened once, when the piece first owns a track (or at the end, for a
    /// piece that keeps nothing); `reader` is dropped when it finishes.
    opened: bool,
    /// Per side track index.
    states: Vec<TrackState>,
    /// Side track number to side track index.
    index: &'a HashMap<u64, usize>,
    /// (side track index, block, whether it is the track's first kept block).
    staged: Option<(usize, Block, bool)>,
    done: bool,
    key: i64,
}

impl<'a> SideCursor<'a> {
    fn open<S: InputSource + ?Sized>(
        &mut self,
        source: &'a S,
        limits: &JoinLimits,
    ) -> Result<(), JoinError> {
        self.opened = true;
        self.reader = Some(open_to_stream(
            source,
            InputRef::SidePiece(self.piece),
            limits,
        )?);
        self.advance()
    }

    /// Whether this piece may still deliver a packet of side track `t`.
    fn owes(&self, t: usize) -> bool {
        if self.staged.as_ref().is_some_and(|(s, _, _)| *s == t) {
            return true;
        }
        !self.done && !self.states[t].keep_reached()
    }

    fn advance(&mut self) -> Result<(), JoinError> {
        let input = InputRef::SidePiece(self.piece);
        loop {
            let Some(r) = self.reader.as_mut() else {
                self.staged = None;
                return Ok(());
            };
            match r.next_block() {
                Ok(Some(b)) => {
                    let Some(&t) = self.index.get(&b.track) else {
                        return Err(JoinError::UnknownTrack {
                            input,
                            track: b.track,
                        });
                    };
                    let st = &mut self.states[t];
                    st.seen += 1;
                    if st.seen <= st.skip {
                        continue;
                    }
                    if !st.started {
                        if st.start.is_some_and(|s| !s.met_by(b.ts, b.key)) {
                            continue;
                        }
                        st.started = true;
                    }
                    if !st.ended && st.end.is_some_and(|e| e.met_by(b.ts, b.key)) {
                        st.ended = true;
                    }
                    if st.keep_reached() {
                        if st.after_keep.is_none() {
                            st.after_keep = Some(b.ts);
                        }
                        continue;
                    }
                    let first = st.kept == 0;
                    if first {
                        st.first_kept = Some(b.ts);
                    }
                    st.kept += 1;
                    self.key = self.key.max(b.ts);
                    self.staged = Some((t, b, first));
                    return Ok(());
                }
                Ok(None) => {
                    for (t, st) in self.states.iter().enumerate() {
                        if let Some(k) = st.keep
                            && st.kept < k
                        {
                            let track = self
                                .index
                                .iter()
                                .find(|(_, i)| **i == t)
                                .map_or(0, |(n, _)| *n);
                            return Err(JoinError::SidePieceShort {
                                piece: self.piece,
                                track,
                                kept: st.kept,
                                needed: k,
                            });
                        }
                    }
                    self.finish();
                }
                Err(RawErr::Eof { at }) => {
                    // A killed run's piece: its cut tail is fine once every
                    // track has what the ledger keeps from it.
                    if self.states.iter().all(TrackState::cut_allowed) {
                        self.finish();
                    } else {
                        return Err(JoinError::Truncated { input, at });
                    }
                }
                Err(e) => return Err(e.with(input)),
            }
        }
    }

    fn finish(&mut self) {
        self.done = true;
        self.reader = None;
        self.staged = None;
    }
}

/// After the merge: each piece that names a resume timestamp kept a
/// packet, and where a piece read the packet after its kept ones, the next
/// piece that keeps packets of the track starts exactly there.
fn check_side_continuity(
    sides: &[SideCursor<'_>],
    side0: Option<&Header>,
) -> Result<(), JoinError> {
    let Some(h) = side0 else { return Ok(()) };
    for (t, entry) in h.tracks.iter().enumerate() {
        let track = entry.number;
        let mut after_prev: Option<i64> = None;
        for s in sides {
            let st = &s.states[t];
            if let Some(r) = st.resume
                && st.first_kept.is_none()
                && st.keep != Some(0)
            {
                return Err(JoinError::SideResumeMismatch {
                    piece: s.piece,
                    track,
                    expected: r,
                    found: None,
                });
            }
            if let Some(f) = st.first_kept {
                if let Some(a) = after_prev
                    && a != f
                {
                    return Err(JoinError::SideResumeMismatch {
                        piece: s.piece,
                        track,
                        expected: a,
                        found: Some(f),
                    });
                }
                after_prev = st.after_keep;
            }
        }
    }
    Ok(())
}

/// Copies the Attachments element's payload from `src`, checking its
/// structure and streaming file data in bounded chunks.
fn copy_attachments<S: InputSource + ?Sized, W: Write + Seek>(
    src: &S,
    input: InputRef,
    offset: u64,
    size: u64,
    w: &mut Out<W>,
) -> Result<(), JoinError> {
    let unreadable = |e: io::Error| JoinError::InputUnreadable {
        input,
        kind: e.kind(),
    };
    let mut r = src.open().map_err(unreadable)?;
    let skipped = io::copy(&mut (&mut r).take(offset), &mut io::sink()).map_err(unreadable)?;
    if skipped < offset {
        return Err(JoinError::Truncated { input, at: skipped });
    }
    let mut r = r.take(size);
    let mut pos = offset;
    let end = offset + size;
    let malformed = |at| JoinError::Malformed {
        input,
        at,
        what: Malformation::OverrunsParent,
    };

    let att_size_at = w.begin_master(id::ATTACHMENTS)?;
    let mut chunk = vec![0u8; 64 * 1024];
    while pos < end {
        let (eid, esize, at) = read_head(&mut r, &mut pos, input)?;
        if esize == ebml::UNKNOWN_SIZE || pos.checked_add(esize).is_none_or(|e| e > end) {
            return Err(malformed(at));
        }
        if eid != id::ATTACHED_FILE {
            copy_bytes(&mut r, esize, &mut io::sink(), &mut chunk, &mut pos, input)?;
            continue;
        }
        let file_end = pos + esize;
        // The file's size is patched once its children are copied, so the
        // CRC-32 skips its head here and takes in the final head after.
        let before = w.take_crc();
        let mut file_head = vec![];
        ebml::put_id(&mut file_head, id::ATTACHED_FILE);
        w.put_raw(&file_head)?;
        let file_size_at = w.pos;
        w.put_raw(&ebml::SIZE8_UNKNOWN)?;
        while pos < file_end {
            let (cid, csize, cat) = read_head(&mut r, &mut pos, input)?;
            if csize == ebml::UNKNOWN_SIZE || pos.checked_add(csize).is_none_or(|e| e > file_end) {
                return Err(malformed(cat));
            }
            if cid == id::VOID || cid == id::CRC32 {
                copy_bytes(&mut r, csize, &mut io::sink(), &mut chunk, &mut pos, input)?;
                continue;
            }
            let mut head = vec![];
            ebml::put_id(&mut head, cid);
            ebml::put_size(&mut head, csize);
            w.put(&head)?;
            let before = w.pos;
            {
                let mut sink = CountingSink { out: w };
                copy_bytes(&mut r, csize, &mut sink, &mut chunk, &mut pos, input)?;
            }
            debug_assert_eq!(w.pos - before, csize);
        }
        let size = ebml::size8(w.pos - file_size_at - 8);
        w.patch(file_size_at, &size)?;
        file_head.extend_from_slice(&size);
        w.rejoin_crc(before, &file_head);
    }
    w.end_master(att_size_at)
}

/// Writes through to the output, keeping its position.
struct CountingSink<'o, W: Write + Seek> {
    out: &'o mut Out<W>,
}

impl<W: Write + Seek> Write for CountingSink<'_, W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if let Some(c) = &mut self.out.crc {
            c.update(b);
        }
        self.out.w.write_all(b)?;
        self.out.pos += b.len() as u64;
        Ok(b.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn read_head(
    r: &mut impl Read,
    pos: &mut u64,
    input: InputRef,
) -> Result<(u32, u64, u64), JoinError> {
    let at = *pos;
    let trunc = |p| JoinError::Truncated { input, at: p };
    let bad = JoinError::Malformed {
        input,
        at,
        what: Malformation::BadVint,
    };
    let mut b = [0u8; 12];
    r.read_exact(&mut b[..1]).map_err(|_| trunc(at))?;
    let il = ebml::vint_len(b[0])
        .filter(|l| *l <= 4)
        .ok_or(bad.clone())?;
    r.read_exact(&mut b[1..il]).map_err(|_| trunc(at))?;
    r.read_exact(&mut b[il..=il]).map_err(|_| trunc(at))?;
    let sl = ebml::vint_len(b[il])
        .filter(|l| *l <= 8)
        .ok_or(bad.clone())?;
    r.read_exact(&mut b[il + 1..il + sl])
        .map_err(|_| trunc(at))?;
    let (eid, _) = ebml::parse_id(&b[..il]).ok_or(bad)?;
    *pos += (il + sl) as u64;
    Ok((eid, ebml::size_value(&b[il..il + sl]), at))
}

fn copy_bytes(
    r: &mut impl Read,
    mut n: u64,
    out: &mut impl Write,
    chunk: &mut [u8],
    pos: &mut u64,
    input: InputRef,
) -> Result<(), JoinError> {
    while n > 0 {
        let want = chunk.len().min(usize::try_from(n).unwrap_or(usize::MAX));
        let got = r
            .read(&mut chunk[..want])
            .map_err(|e| JoinError::InputUnreadable {
                input,
                kind: e.kind(),
            })?;
        if got == 0 {
            return Err(JoinError::Truncated { input, at: *pos });
        }
        out.write_all(&chunk[..got]).map_err(out_err)?;
        n -= got as u64;
        *pos += got as u64;
    }
    Ok(())
}
