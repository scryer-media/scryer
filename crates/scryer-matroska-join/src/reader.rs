//! A streaming Matroska reader: the header elements before the first
//! cluster, then one block at a time. Memory is bounded by the largest
//! header element and the largest block the limits allow; nothing else of
//! the input is held.

use std::collections::HashSet;
use std::io::{self, Read};

use crate::ebml::{self, UNKNOWN_SIZE, id};
use crate::error::{InputRef, JoinError, Malformation};
use crate::job::JoinLimits;

/// The highest DocTypeReadVersion the join reads.
pub(crate) const MAX_DOC_TYPE_READ_VERSION: u64 = 3;

/// A failure before it is tied to an input.
#[derive(Debug)]
pub(crate) enum RawErr {
    Io(io::ErrorKind),
    Eof {
        at: u64,
    },
    NotMatroska,
    Malformed {
        at: u64,
        what: Malformation,
    },
    TooLarge {
        at: u64,
        element: u32,
        size: u64,
        limit: u64,
    },
    UnknownTrack(u64),
    TimestampOutOfRange(i64),
    TooManyTracks,
    /// A seeking reader went past its [`Budget`], with what it had taken.
    OverBudget(Taken),
}

impl RawErr {
    pub(crate) fn with(self, input: InputRef) -> JoinError {
        match self {
            Self::Io(kind) => JoinError::InputUnreadable { input, kind },
            Self::Eof { at } => JoinError::Truncated { input, at },
            Self::NotMatroska => JoinError::NotMatroska { input },
            Self::Malformed { at, what } => JoinError::Malformed { input, at, what },
            Self::TooLarge {
                at,
                element,
                size,
                limit,
            } => JoinError::ElementTooLarge {
                input,
                at,
                element,
                size,
                limit,
            },
            Self::UnknownTrack(track) => JoinError::UnknownTrack { input, track },
            Self::TimestampOutOfRange(timestamp) => {
                JoinError::TimestampOutOfRange { input, timestamp }
            }
            Self::TooManyTracks | Self::OverBudget(_) => JoinError::JobOutOfBounds,
        }
    }
}

type Res<T> = Result<T, RawErr>;

fn malformed<T>(at: u64, what: Malformation) -> Res<T> {
    Err(RawErr::Malformed { at, what })
}

/// Moves a source by a signed offset from where it stands.
pub(crate) type SeekBy<R> = fn(&mut R, i64) -> io::Result<()>;

/// What a seeking reader may take from its input: bytes it consumes
/// (element headers, header elements and the blocks it returns; never what
/// it passes over) and elements it walks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Budget {
    pub(crate) bytes: u64,
    pub(crate) elements: u64,
}

/// What a seeking reader has taken so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Taken {
    pub(crate) bytes: u64,
    pub(crate) elements: u64,
}

/// A source [`MkvReader::open_seeking`] moves instead of reading.
struct Seeking<R> {
    by: SeekBy<R>,
    /// The input's length, from where the reader started.
    len: u64,
    budget: Budget,
    taken: Taken,
}

/// The byte source with its position.
struct Src<R> {
    r: R,
    pos: u64,
    /// Set only by [`MkvReader::open_seeking`]: skips then move the source
    /// instead of reading the skipped bytes. Every other reader reads them.
    seek: Option<Seeking<R>>,
}

impl<R: Read> Src<R> {
    /// Counts `bytes` consumed and, with `element`, one element walked,
    /// against a seeking reader's budget. Nothing for other readers.
    fn charge(&mut self, bytes: u64, element: bool) -> Res<()> {
        let Some(seeking) = self.seek.as_mut() else {
            return Ok(());
        };
        seeking.taken.bytes = seeking.taken.bytes.saturating_add(bytes);
        seeking.taken.elements += u64::from(element);
        if seeking.taken.bytes > seeking.budget.bytes
            || seeking.taken.elements > seeking.budget.elements
        {
            return Err(RawErr::OverBudget(seeking.taken));
        }
        Ok(())
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Res<()> {
        if self.seek.is_some() {
            return self.read_exact_counted(buf);
        }
        match self.r.read_exact(buf) {
            Ok(()) => {
                self.pos += buf.len() as u64;
                Ok(())
            }
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Err(RawErr::Eof { at: self.pos }),
            Err(e) => Err(RawErr::Io(e.kind())),
        }
    }

    /// [`Self::read_exact`] for a seeking source: `pos` follows every byte
    /// taken, a failed read included, so a later seek from it is exact.
    fn read_exact_counted(&mut self, buf: &mut [u8]) -> Res<()> {
        self.charge(buf.len() as u64, false)?;
        let mut filled = 0;
        while filled < buf.len() {
            match self.r.read(&mut buf[filled..]) {
                Ok(0) => return Err(RawErr::Eof { at: self.pos }),
                Ok(n) => {
                    filled += n;
                    self.pos += n as u64;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(RawErr::Io(e.kind())),
            }
        }
        Ok(())
    }

    /// One byte, or `None` at a clean end of input.
    fn first_byte(&mut self) -> Res<Option<u8>> {
        let mut b = [0u8; 1];
        loop {
            match self.r.read(&mut b) {
                Ok(0) => return Ok(None),
                Ok(_) => {
                    self.pos += 1;
                    self.charge(1, true)?;
                    return Ok(Some(b[0]));
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(RawErr::Io(e.kind())),
            }
        }
    }

    /// The next element header: (id, size, offset of the element), or
    /// `None` when the input ends cleanly before it.
    fn header(&mut self) -> Res<Option<(u32, u64, u64)>> {
        let start = self.pos;
        let Some(first) = self.first_byte()? else {
            return Ok(None);
        };
        let Some(il) = ebml::vint_len(first).filter(|l| *l <= 4) else {
            return malformed(start, Malformation::BadVint);
        };
        let mut idb = [0u8; 4];
        idb[0] = first;
        self.read_exact(&mut idb[1..il])?;
        let eid = idb[..il].iter().fold(0u32, |v, &x| (v << 8) | u32::from(x));
        let mut sb = [0u8; 8];
        self.read_exact(&mut sb[..1])?;
        let Some(sl) = ebml::vint_len(sb[0]).filter(|l| *l <= 8) else {
            return malformed(start, Malformation::BadVint);
        };
        self.read_exact(&mut sb[1..sl])?;
        Ok(Some((eid, ebml::size_value(&sb[..sl]), start)))
    }

    /// Reads `size` bytes. The buffer grows only as bytes arrive, so a
    /// lying size costs no more than the bytes actually present.
    fn payload(&mut self, size: u64, limit: u64, element: u32, at: u64) -> Res<Vec<u8>> {
        if size == UNKNOWN_SIZE {
            return malformed(at, Malformation::UnknownSize);
        }
        if size > limit {
            return Err(RawErr::TooLarge {
                at,
                element,
                size,
                limit,
            });
        }
        self.charge(size, false)?;
        let mut v = Vec::new();
        let got = (&mut self.r)
            .take(size)
            .read_to_end(&mut v)
            .map_err(|e| RawErr::Io(e.kind()))?;
        self.pos += got as u64;
        if (got as u64) < size {
            return Err(RawErr::Eof { at: self.pos });
        }
        Ok(v)
    }

    fn skip(&mut self, size: u64, at: u64) -> Res<()> {
        if size == UNKNOWN_SIZE {
            return malformed(at, Malformation::UnknownSize);
        }
        if self.seek.is_some() {
            return self.seek_to(self.pos.checked_add(size).ok_or(RawErr::Malformed {
                at,
                what: Malformation::OverrunsParent,
            })?);
        }
        let got = io::copy(&mut (&mut self.r).take(size), &mut io::sink())
            .map_err(|e| RawErr::Io(e.kind()))?;
        self.pos += got;
        if got < size {
            return Err(RawErr::Eof { at: self.pos });
        }
        Ok(())
    }

    /// Moves a seeking source to `to`. A move past the end of the input is
    /// a truncated input, as a read of the bytes passed over would find.
    fn seek_to(&mut self, to: u64) -> Res<()> {
        let Some(seeking) = self.seek.as_ref() else {
            return Err(RawErr::Io(io::ErrorKind::Unsupported));
        };
        if to > seeking.len {
            return Err(RawErr::Eof { at: seeking.len });
        }
        let seek = seeking.by;
        let by = i128::from(to) - i128::from(self.pos);
        let by = i64::try_from(by).map_err(|_| RawErr::Io(io::ErrorKind::InvalidInput))?;
        seek(&mut self.r, by).map_err(|e| RawErr::Io(e.kind()))?;
        self.pos = to;
        Ok(())
    }
}

/// The position of the Cues element a SeekHead names, from the Segment's
/// payload; `None` when it names none or is malformed.
fn cues_seek(seek_head: &[u8]) -> Option<u64> {
    for seek in ebml::children(seek_head) {
        let (eid, p) = seek.ok()?;
        if eid != id::SEEK {
            continue;
        }
        let target = ebml::child(p, id::SEEK_ID).ok()??;
        let target = (target.len() <= 4)
            .then(|| target.iter().fold(0u32, |v, &x| (v << 8) | u32::from(x)))?;
        if target == id::CUES {
            return ebml::parse_uint(ebml::child(p, id::SEEK_POSITION).ok()??);
        }
    }
    None
}

/// One TrackEntry as read.
#[derive(Debug, Clone)]
pub(crate) struct TrackEntry {
    pub number: u64,
    pub uid: Option<u64>,
    pub kind: u64,
    pub codec_id: Vec<u8>,
    pub default_duration_ns: Option<u64>,
    /// Every child except TrackNumber, TrackUID, Void and CRC-32, as
    /// (id, payload), in input order.
    pub children: Vec<(u32, Vec<u8>)>,
}

impl TrackEntry {
    fn parse(raw: &[u8], at: u64) -> Res<Self> {
        let bad = || RawErr::Malformed {
            at,
            what: Malformation::BadHeader,
        };
        let mut t = TrackEntry {
            number: 0,
            uid: None,
            kind: 0,
            codec_id: vec![],
            default_duration_ns: None,
            children: vec![],
        };
        for c in ebml::children(raw) {
            let (eid, p) = c.map_err(|()| bad())?;
            match eid {
                id::TRACK_NUMBER => t.number = ebml::parse_uint(p).ok_or_else(bad)?,
                id::TRACK_UID => t.uid = Some(ebml::parse_uint(p).ok_or_else(bad)?),
                id::VOID | id::CRC32 => {}
                _ => {
                    match eid {
                        id::TRACK_TYPE => t.kind = ebml::parse_uint(p).ok_or_else(bad)?,
                        id::CODEC_ID => t.codec_id = p.to_vec(),
                        id::DEFAULT_DURATION => {
                            t.default_duration_ns = Some(ebml::parse_uint(p).ok_or_else(bad)?)
                        }
                        _ => {}
                    }
                    t.children.push((eid, p.to_vec()));
                }
            }
        }
        if t.number == 0 || t.kind == 0 || t.codec_id.is_empty() {
            return Err(bad());
        }
        Ok(t)
    }

    /// The entry with everything but its number and uid, for comparing
    /// tracks across inputs.
    pub(crate) fn same_stream(&self, other: &TrackEntry) -> bool {
        self.children == other.children
    }
}

/// The header elements read before the first cluster.
#[derive(Debug, Clone, Default)]
pub(crate) struct Header {
    /// DocTypeVersion and DocTypeReadVersion from the EBML header, 1 when
    /// absent (the EBML default).
    pub doc_type_version: u64,
    pub doc_type_read_version: u64,
    pub timestamp_scale: u64,
    pub title: Option<Vec<u8>>,
    pub tracks: Vec<TrackEntry>,
    pub chapters: Option<Vec<u8>>,
    pub tags: Option<Vec<u8>>,
    /// The Attachments element: offset of its payload in the input, and its size.
    pub attachments: Option<(u64, u64)>,
    /// Offset of the Segment's payload in the input.
    pub segment_start: u64,
    /// Offset of the Cues element in the input, from a SeekHead or a Cues
    /// element before the first cluster.
    pub cues_at: Option<u64>,
}

/// One block (SimpleBlock or BlockGroup).
#[derive(Debug, Clone)]
pub(crate) struct Block {
    pub track: u64,
    /// Absolute timestamp in the input's timestamp scale.
    pub ts: i64,
    pub key: bool,
    /// A SimpleBlock; otherwise a BlockGroup.
    pub simple: bool,
    /// The flags byte as read.
    pub flags: u8,
    /// The block payload; frame data (lacing included) starts at `body`.
    pub payload: Vec<u8>,
    pub body: usize,
    /// BlockGroup children other than the Block, Void and CRC-32, encoded.
    pub extra: Vec<u8>,
    /// BlockDuration, in ticks.
    pub duration: Option<u64>,
}

impl Block {
    pub(crate) fn data(&self) -> &[u8] {
        &self.payload[self.body..]
    }
}

pub(crate) struct MkvReader<R> {
    src: Src<R>,
    limits: JoinLimits,
    pub header: Header,
    track_numbers: HashSet<u64>,
    seg_end: Option<u64>,
    cluster_end: Option<u64>,
    in_cluster: bool,
    cluster_ts: Option<i64>,
    /// The input ended cleanly while reading the header.
    ended: bool,
    /// File offset of the last block's payload (its track number).
    last_pos: u64,
    /// With a seeking source: the only track whose blocks are read. The
    /// payload of every other track's block is passed over with a seek.
    only_track: Option<u64>,
}

/// Where a [`MkvReader`] stands between two blocks, for reading on from
/// there with a new source that starts at `pos`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReaderState {
    pub timestamp_scale: u64,
    pub track_numbers: Vec<u64>,
    pub seg_end: Option<u64>,
    pub cluster_end: Option<u64>,
    pub in_cluster: bool,
    pub cluster_ts: Option<i64>,
    pub pos: u64,
}

impl<R: Read> MkvReader<R> {
    /// Reads the EBML header and every Segment child up to the first cluster.
    pub(crate) fn open(r: R, limits: &JoinLimits) -> Res<Self> {
        let mut me = Self::open_lazy(r, limits);
        me.read_header()?;
        Ok(me)
    }

    /// As [`Self::open`], over a source of `len` bytes that `seek` can
    /// move: skipped elements are passed over instead of read, and after
    /// [`Self::read_only_track`] so is every other track's block payload.
    /// Reading refuses with [`RawErr::OverBudget`] past `budget`.
    pub(crate) fn open_seeking(
        r: R,
        limits: &JoinLimits,
        seek: SeekBy<R>,
        len: u64,
        budget: Budget,
    ) -> Res<Self> {
        let mut me = Self::open_lazy(r, limits);
        me.src.seek = Some(Seeking {
            by: seek,
            len,
            budget,
            taken: Taken::default(),
        });
        me.read_header()?;
        Ok(me)
    }

    /// What a seeking reader has consumed so far.
    pub(crate) fn taken(&self) -> Taken {
        self.src.seek.as_ref().map(|s| s.taken).unwrap_or_default()
    }

    fn open_lazy(r: R, limits: &JoinLimits) -> Self {
        MkvReader {
            src: Src {
                r,
                pos: 0,
                seek: None,
            },
            limits: limits.clone(),
            header: Header::default(),
            track_numbers: HashSet::new(),
            seg_end: None,
            cluster_end: None,
            in_cluster: false,
            cluster_ts: None,
            ended: false,
            last_pos: 0,
            only_track: None,
        }
    }

    /// With a seeking source, [`Self::next_block`] returns only `track`'s
    /// blocks from here on. Without one this changes nothing.
    pub(crate) fn read_only_track(&mut self, track: u64) {
        self.only_track = Some(track);
    }

    /// Where the reader stands, between two blocks.
    pub(crate) fn state(&self) -> ReaderState {
        let mut track_numbers: Vec<u64> = self.track_numbers.iter().copied().collect();
        track_numbers.sort_unstable();
        ReaderState {
            timestamp_scale: self.header.timestamp_scale,
            track_numbers,
            seg_end: self.seg_end,
            cluster_end: self.cluster_end,
            in_cluster: self.in_cluster,
            cluster_ts: self.cluster_ts,
            pos: self.src.pos,
        }
    }

    /// A reader that goes on from `state`; `r` yields the input from
    /// `state.pos`. Only the header's TimestampScale is known.
    pub(crate) fn resume(r: R, limits: &JoinLimits, state: &ReaderState) -> Self {
        MkvReader {
            src: Src {
                r,
                pos: state.pos,
                seek: None,
            },
            limits: limits.clone(),
            header: Header {
                timestamp_scale: state.timestamp_scale,
                ..Header::default()
            },
            track_numbers: state.track_numbers.iter().copied().collect(),
            seg_end: state.seg_end,
            cluster_end: state.cluster_end,
            in_cluster: state.in_cluster,
            cluster_ts: state.cluster_ts,
            ended: false,
            last_pos: state.pos,
            only_track: None,
        }
    }

    /// File offset of the payload of the block [`Self::next_block`] returned
    /// last: [`Block::payload`]`[i]` is at this offset plus `i`.
    pub(crate) fn last_block_pos(&self) -> u64 {
        self.last_pos
    }

    fn read_header(&mut self) -> Res<()> {
        let Some((eid, size, at)) = self.src.header().map_err(|e| match e {
            RawErr::Eof { .. } | RawErr::Malformed { .. } => RawErr::NotMatroska,
            e => e,
        })?
        else {
            return Err(RawErr::NotMatroska);
        };
        if eid != id::EBML {
            return Err(RawErr::NotMatroska);
        }
        let ebml_head = self.src.payload(size, 4096, eid, at)?;
        let mut doc_ok = false;
        self.header.doc_type_version = 1;
        self.header.doc_type_read_version = 1;
        for c in ebml::children(&ebml_head) {
            let (cid, p) = c.map_err(|()| RawErr::Malformed {
                at,
                what: Malformation::UnsupportedEbml,
            })?;
            let v = || ebml::parse_uint(p);
            let unsupported = match cid {
                id::DOC_TYPE => {
                    let d = p.split(|b| *b == 0).next().unwrap_or(&[]);
                    doc_ok = d == b"matroska" || d == b"webm";
                    false
                }
                id::EBML_MAX_ID_LENGTH => v().is_none_or(|n| n > 4),
                id::EBML_MAX_SIZE_LENGTH => v().is_none_or(|n| n > 8),
                id::EBML_READ_VERSION => v().is_none_or(|n| n > 1),
                id::DOC_TYPE_VERSION => match v() {
                    Some(n) => {
                        self.header.doc_type_version = n;
                        false
                    }
                    None => true,
                },
                // A reader must understand this version to read the file.
                // FFmpeg's demuxer refuses above 3, and the join copies
                // elements it does not interpret, so it refuses the same.
                id::DOC_TYPE_READ_VERSION => match v() {
                    Some(n) if n <= MAX_DOC_TYPE_READ_VERSION => {
                        self.header.doc_type_read_version = n;
                        false
                    }
                    _ => true,
                },
                _ => false,
            };
            if unsupported {
                return malformed(at, Malformation::UnsupportedEbml);
            }
        }
        if !doc_ok {
            return Err(RawErr::NotMatroska);
        }
        // The Segment, after any Void at level 0.
        let seg_payload = loop {
            let Some((eid, size, at)) = self.src.header()? else {
                return Err(RawErr::NotMatroska);
            };
            match eid {
                id::SEGMENT => break (size, self.src.pos),
                id::VOID | id::CRC32 => self.src.skip(size, at)?,
                _ => return Err(RawErr::NotMatroska),
            }
        };
        self.header.segment_start = seg_payload.1;
        if seg_payload.0 != UNKNOWN_SIZE {
            self.seg_end = Some(seg_payload.1.checked_add(seg_payload.0).ok_or(
                RawErr::Malformed {
                    at: seg_payload.1,
                    what: Malformation::OverrunsParent,
                },
            )?);
        }
        self.header.timestamp_scale = 1_000_000;
        let (mut saw_info, mut saw_tracks) = (false, false);
        let lim = self.limits.max_header_element_bytes;
        loop {
            if self.seg_end.is_some_and(|e| self.src.pos >= e) {
                self.ended = true;
                break;
            }
            let Some((eid, size, at)) = self.src.header()? else {
                if self.seg_end.is_some() {
                    return Err(RawErr::Eof { at: self.src.pos });
                }
                self.ended = true;
                break;
            };
            self.check_fits(size, at, self.seg_end, eid == id::CLUSTER)?;
            let bad = RawErr::Malformed {
                at,
                what: Malformation::BadHeader,
            };
            match eid {
                id::CLUSTER => {
                    self.enter_cluster(size);
                    break;
                }
                id::INFO => {
                    if std::mem::replace(&mut saw_info, true) {
                        return Err(bad);
                    }
                    let b = self.src.payload(size, lim, eid, at)?;
                    for c in ebml::children(&b) {
                        let Ok((cid, p)) = c else {
                            return Err(bad);
                        };
                        match cid {
                            id::TIMESTAMP_SCALE => match ebml::parse_uint(p) {
                                Some(s) if s > 0 => self.header.timestamp_scale = s,
                                _ => return Err(bad),
                            },
                            id::TITLE => self.header.title = Some(p.to_vec()),
                            _ => {}
                        }
                    }
                }
                id::TRACKS => {
                    if std::mem::replace(&mut saw_tracks, true) {
                        return Err(bad);
                    }
                    let b = self.src.payload(size, lim, eid, at)?;
                    for c in ebml::children(&b) {
                        let Ok((cid, p)) = c else {
                            return Err(bad);
                        };
                        if cid != id::TRACK_ENTRY {
                            continue;
                        }
                        if self.header.tracks.len() >= self.limits.max_tracks {
                            return Err(RawErr::TooManyTracks);
                        }
                        let t = TrackEntry::parse(p, at)?;
                        if !self.track_numbers.insert(t.number) {
                            return Err(bad);
                        }
                        self.header.tracks.push(t);
                    }
                }
                id::CHAPTERS | id::TAGS => {
                    let b = self.src.payload(size, lim, eid, at)?;
                    if !ebml::well_formed(&b) {
                        return Err(bad);
                    }
                    let slot = if eid == id::CHAPTERS {
                        &mut self.header.chapters
                    } else {
                        &mut self.header.tags
                    };
                    if slot.is_none() {
                        // The input's own CRC-32 is not carried: the join
                        // writes a fresh one over what it writes.
                        *slot = Some(ebml::without_crc32(&b));
                    }
                }
                id::ATTACHMENTS => {
                    if self.header.attachments.is_none() {
                        self.header.attachments = Some((self.src.pos, size));
                    }
                    self.src.skip(size, at)?;
                }
                id::SEEK_HEAD if size <= lim => {
                    let b = self.src.payload(size, lim, eid, at)?;
                    if self.header.cues_at.is_none() {
                        self.header.cues_at = cues_seek(&b)
                            .and_then(|pos| self.header.segment_start.checked_add(pos));
                    }
                }
                id::CUES => {
                    self.header.cues_at.get_or_insert(at);
                    self.src.skip(size, at)?;
                }
                id::EBML | id::SEGMENT => return malformed(at, Malformation::SecondDocument),
                _ => self.src.skip(size, at)?,
            }
        }
        // A file with no tracks is accepted only when it carries chapters
        // or attachments: the side piece of a pass that encodes the video
        // and nothing else holds just those.
        if self.header.tracks.is_empty()
            && self.header.chapters.is_none()
            && self.header.attachments.is_none()
        {
            return malformed(0, Malformation::BadHeader);
        }
        Ok(())
    }

    /// Checks that an element of `size` starting after its header fits in
    /// the parent ending at `end`. Only clusters may have an unknown size.
    fn check_fits(&self, size: u64, at: u64, end: Option<u64>, may_be_unknown: bool) -> Res<()> {
        if size == UNKNOWN_SIZE {
            return if may_be_unknown {
                Ok(())
            } else {
                malformed(at, Malformation::UnknownSize)
            };
        }
        match end {
            Some(e) if self.src.pos.checked_add(size).is_none_or(|x| x > e) => {
                malformed(at, Malformation::OverrunsParent)
            }
            _ => Ok(()),
        }
    }

    fn enter_cluster(&mut self, size: u64) {
        self.in_cluster = true;
        self.cluster_ts = None;
        self.cluster_end = (size != UNKNOWN_SIZE).then(|| self.src.pos + size);
    }

    /// The next block, `Ok(None)` at a clean end, `Err(Eof)` when the input
    /// ends inside an element or a sized parent.
    pub(crate) fn next_block(&mut self) -> Res<Option<Block>> {
        if self.ended {
            return Ok(None);
        }
        loop {
            if self.in_cluster && self.cluster_end.is_some_and(|e| self.src.pos >= e) {
                self.in_cluster = false;
            }
            if self.seg_end.is_some_and(|e| self.src.pos >= e) {
                self.ended = true;
                return Ok(None);
            }
            let Some((eid, size, at)) = self.src.header()? else {
                let sized_open =
                    self.seg_end.is_some() || (self.in_cluster && self.cluster_end.is_some());
                if sized_open {
                    return Err(RawErr::Eof { at: self.src.pos });
                }
                self.ended = true;
                return Ok(None);
            };
            if ebml::is_level1(eid) {
                // A level-1 element ends an unknown-size cluster; inside a
                // sized cluster it is an overrun.
                if self.in_cluster && self.cluster_end.is_some() {
                    return malformed(at, Malformation::OverrunsParent);
                }
                self.in_cluster = false;
                self.check_fits(size, at, self.seg_end, eid == id::CLUSTER)?;
                if eid == id::CLUSTER {
                    self.enter_cluster(size);
                } else {
                    self.src.skip(size, at)?;
                }
                continue;
            }
            if eid == id::EBML || eid == id::SEGMENT {
                return malformed(at, Malformation::SecondDocument);
            }
            let parent_end = if self.in_cluster {
                self.cluster_end
            } else {
                self.seg_end
            };
            self.check_fits(size, at, parent_end, false)?;
            if !self.in_cluster {
                self.src.skip(size, at)?;
                continue;
            }
            match eid {
                id::CLUSTER_TIMESTAMP => {
                    let b = self.src.payload(size, 8, eid, at)?;
                    let v = ebml::parse_uint(&b).and_then(|v| i64::try_from(v).ok());
                    match v {
                        Some(v) => self.cluster_ts = Some(v),
                        None => return Err(RawErr::TimestampOutOfRange(i64::MAX)),
                    }
                }
                id::SIMPLE_BLOCK if self.passes_over(size, false)? => {}
                id::BLOCK_GROUP if self.passes_over(size, true)? => {}
                id::SIMPLE_BLOCK => {
                    self.last_pos = self.src.pos;
                    let b = self
                        .src
                        .payload(size, self.limits.max_block_bytes, eid, at)?;
                    return self.block(b, true, vec![], None, false, at).map(Some);
                }
                id::BLOCK_GROUP => {
                    let group_pos = self.src.pos;
                    let g = self
                        .src
                        .payload(size, self.limits.max_block_bytes, eid, at)?;
                    let bad = RawErr::Malformed {
                        at,
                        what: Malformation::BadBlock,
                    };
                    let (mut blk, mut extra, mut dur, mut has_ref) = (None, vec![], None, false);
                    for c in ebml::children(&g) {
                        let Ok((cid, p)) = c else {
                            return Err(bad);
                        };
                        match cid {
                            id::BLOCK if blk.is_none() => blk = Some(p),
                            id::BLOCK => return Err(bad),
                            id::VOID | id::CRC32 => {}
                            _ => {
                                if cid == id::BLOCK_DURATION {
                                    dur = Some(ebml::parse_uint(p).ok_or(RawErr::Malformed {
                                        at,
                                        what: Malformation::BadBlock,
                                    })?);
                                }
                                has_ref |= cid == id::REFERENCE_BLOCK;
                                ebml::put_elem(&mut extra, cid, p);
                            }
                        }
                    }
                    let Some(p) = blk else {
                        return Err(bad);
                    };
                    self.last_pos = group_pos + (p.as_ptr() as usize - g.as_ptr() as usize) as u64;
                    return self
                        .block(p.to_vec(), false, extra, dur, !has_ref, at)
                        .map(Some);
                }
                _ => self.src.skip(size, at)?,
            }
        }
    }

    /// With [`Self::read_only_track`] set: when the block (or the Block of
    /// the BlockGroup) of `size` bytes starting here belongs to another
    /// track, moves past it and answers true. Otherwise moves back to its
    /// start for the ordinary read, which also reports any malformation.
    fn passes_over(&mut self, size: u64, group: bool) -> Res<bool> {
        let Some(want) = self.only_track.filter(|_| self.src.seek.is_some()) else {
            return Ok(false);
        };
        let start = self.src.pos;
        let Some(end) = start.checked_add(size) else {
            return Ok(false);
        };
        match self.peek_track(end, group) {
            Some(track) if track != want => {
                self.src.seek_to(end)?;
                Ok(true)
            }
            _ => {
                self.src.seek_to(start)?;
                Ok(false)
            }
        }
    }

    /// The track number of the block starting here, reading only element
    /// headers and the number itself; `None` when it cannot be told. A
    /// seeking source's position follows every byte read, so the caller's
    /// move back to the block's start is exact even after a failed read.
    fn peek_track(&mut self, end: u64, group: bool) -> Option<u64> {
        if group {
            loop {
                if self.src.pos >= end {
                    return None;
                }
                let (cid, size, _) = self.src.header().ok()??;
                let child_end = self.src.pos.checked_add(size).filter(|e| *e <= end)?;
                if cid == id::BLOCK {
                    break;
                }
                self.src.seek_to(child_end).ok()?;
            }
        }
        // The track number lies inside the block, or it cannot be told.
        let mut b = [0u8; 8];
        if self.src.pos >= end {
            return None;
        }
        self.src.read_exact(&mut b[..1]).ok()?;
        let len = ebml::vint_len(b[0]).filter(|l| *l <= 8)?;
        if self.src.pos.checked_add(len as u64 - 1)? > end {
            return None;
        }
        self.src.read_exact(&mut b[1..len]).ok()?;
        ebml::parse_size(&b[..len]).map(|(track, _)| track)
    }

    fn block(
        &self,
        payload: Vec<u8>,
        simple: bool,
        extra: Vec<u8>,
        duration: Option<u64>,
        group_key: bool,
        at: u64,
    ) -> Res<Block> {
        let bad = RawErr::Malformed {
            at,
            what: Malformation::BadBlock,
        };
        let Some((track, n)) = ebml::parse_size(&payload) else {
            return Err(bad);
        };
        if track == UNKNOWN_SIZE || payload.len() < n + 3 {
            return Err(bad);
        }
        if !self.track_numbers.contains(&track) {
            return Err(RawErr::UnknownTrack(track));
        }
        let Some(cts) = self.cluster_ts else {
            return malformed(at, Malformation::MissingClusterTimestamp);
        };
        let rel = i64::from(i16::from_be_bytes([payload[n], payload[n + 1]]));
        let ts = cts
            .checked_add(rel)
            .ok_or(RawErr::TimestampOutOfRange(cts))?;
        let flags = payload[n + 2];
        Ok(Block {
            track,
            ts,
            key: if simple { flags & 0x80 != 0 } else { group_key },
            simple,
            flags,
            payload,
            body: n + 3,
            extra,
            duration,
        })
    }
}

/// Reads the input's header and every block, for tests and tools that
/// check a joined file: (header, blocks).
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn read_all(bytes: &[u8]) -> Result<(Header, Vec<Block>), JoinError> {
    let input = InputRef::Segment(0);
    let mut r = MkvReader::open(bytes, &JoinLimits::default()).map_err(|e| e.with(input))?;
    let mut blocks = vec![];
    while let Some(b) = r.next_block().map_err(|e| e.with(input))? {
        blocks.push(b);
    }
    Ok((r.header.clone(), blocks))
}
