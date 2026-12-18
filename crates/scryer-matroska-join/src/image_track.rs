//! Copying one embedded image subtitle track into the stream format a
//! subtitle generator reads.
//!
//! Two codecs are read: `S_HDMV/PGS` and `S_VOBSUB`. A PGS track is written
//! as a `.sup` stream: every segment of every block behind a `PG` header
//! with the block's time as both 90 kHz timestamps. A VobSub track is
//! written as records of an 8-byte big-endian time in milliseconds, a 4-byte
//! big-endian length and one SPU packet; its CodecPrivate (the `.idx`
//! header text) is returned for the caller to stage beside it.
//!
//! Frames stored with zlib or header-stripping compression are decoded;
//! any other ContentEncoding is refused. Laced blocks are skipped. The input
//! is walked front to back once: element headers and the chosen track's
//! blocks are read, and every other block's payload is passed over with a
//! seek. One block is held at a time; output goes straight to the writer.

use std::cell::Cell;
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::rc::Rc;

use crate::digest::{self, Frame, PayloadEncoding};
use crate::ebml::id;
use crate::reader::{Budget, MkvReader, RawErr, Taken};
use crate::{JoinError, JoinLimits, TextTrackBudget};

/// The Matroska TrackType of subtitle tracks.
const SUBTITLE_TRACK: u64 = 17;

/// The read buffer: small, so a read after a seek past a video frame
/// fetches little more than the next element header.
const READ_BUFFER: usize = 2 << 10;

/// The largest VobSub header kept from CodecPrivate.
pub const MAX_VOBSUB_HEADER_BYTES: usize = 64 << 10;

/// An image subtitle codec the host stages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageCodec {
    Pgs,
    Vobsub,
}

impl ImageCodec {
    fn of(codec_id: &[u8]) -> Option<Self> {
        match codec_id {
            b"S_HDMV/PGS" => Some(Self::Pgs),
            b"S_VOBSUB" => Some(Self::Vobsub),
            _ => None,
        }
    }
}

/// What copying an image track wrote, and what it cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageTrackRead {
    pub codec: ImageCodec,
    /// The VobSub `.idx` header text from CodecPrivate; `None` for PGS.
    pub header: Option<Vec<u8>>,
    /// Blocks copied.
    pub packets: u64,
    /// Bytes written to the output.
    pub written: u64,
    /// Bytes consumed, as counted against the budget's bytes.
    pub consumed: u64,
    /// Elements walked, as counted against the budget's elements.
    pub elements: u64,
}

/// Why an image track could not be copied.
#[derive(Debug)]
pub enum ImageTrackError {
    /// There is no subtitle track with that ordinal.
    NoSuchTrack,
    /// The track is not PGS or VobSub.
    NotImageTrack,
    /// The track's frames are stored with an encoding that is not read
    /// (encryption, lzo, bzlib, several encodings), or a VobSub track has
    /// no usable header.
    Unsupported,
    /// A stored frame does not decode.
    Undecodable,
    /// Reading on would consume more than the budget's bytes.
    ReadLimit {
        limit: u64,
    },
    /// Reading on would walk more than the budget's elements.
    ElementLimit {
        limit: u64,
    },
    /// Writing on would pass the output limit.
    OutputLimit {
        limit: u64,
    },
    /// The output could not be written.
    Write(io::ErrorKind),
    Join(JoinError),
}

struct Counted<R> {
    inner: R,
    seeks: Rc<Cell<u64>>,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

impl<R: Seek> Seek for Counted<R> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.seeks.set(self.seeks.get() + 1);
        self.inner.seek(pos)
    }
}

fn seek_by<R: Read + Seek>(r: &mut BufReader<Counted<R>>, by: i64) -> io::Result<()> {
    r.seek_relative(by)
}

/// A failure of the copy that is not the reader's.
enum Stop {
    Raw(RawErr),
    Image(ImageTrackError),
}

impl From<RawErr> for Stop {
    fn from(e: RawErr) -> Self {
        Self::Raw(e)
    }
}

/// Copies the input's subtitle track number `ordinal` (counting only
/// subtitle tracks, from 0, in the order the Tracks element lists them) to
/// `out` in its codec's staged format, reading from where the input stands.
/// At most `max_output` bytes are written.
pub fn image_track_stage<R: Read + Seek, W: Write>(
    mut r: R,
    limits: &JoinLimits,
    ordinal: usize,
    max_output: u64,
    budget: TextTrackBudget,
    out: &mut W,
) -> Result<ImageTrackRead, ImageTrackError> {
    let unreadable = |error: io::Error| {
        ImageTrackError::Join(JoinError::InputUnreadable {
            input: crate::error::InputRef::Output,
            kind: error.kind(),
        })
    };
    let start = r.stream_position().map_err(unreadable)?;
    let end = r.seek(SeekFrom::End(0)).map_err(unreadable)?;
    r.seek(SeekFrom::Start(start)).map_err(unreadable)?;
    let source = BufReader::with_capacity(
        READ_BUFFER,
        Counted {
            inner: r,
            seeks: Rc::new(Cell::new(0)),
        },
    );
    let raw = |error: RawErr| match error {
        RawErr::OverBudget(taken) if taken.bytes > budget.bytes => ImageTrackError::ReadLimit {
            limit: budget.bytes,
        },
        RawErr::OverBudget(_) => ImageTrackError::ElementLimit {
            limit: budget.elements,
        },
        error => ImageTrackError::Join(error.with(crate::error::InputRef::Output)),
    };
    let mut reader = MkvReader::open_seeking(
        source,
        limits,
        seek_by::<R>,
        end.saturating_sub(start),
        Budget {
            bytes: budget.bytes,
            elements: budget.elements,
        },
    )
    .map_err(raw)?;
    match copy(
        &mut reader,
        ordinal,
        limits.max_block_bytes,
        max_output,
        out,
    ) {
        Ok(mut read) => {
            let Taken { bytes, elements } = reader.taken();
            read.consumed = bytes;
            read.elements = elements;
            Ok(read)
        }
        Err(Stop::Raw(error)) => Err(raw(error)),
        Err(Stop::Image(error)) => Err(error),
    }
}

fn copy<R: Read + Seek, W: Write>(
    reader: &mut MkvReader<BufReader<Counted<R>>>,
    ordinal: usize,
    max_block: u64,
    max_output: u64,
    out: &mut W,
) -> Result<ImageTrackRead, Stop> {
    let track = reader
        .header
        .tracks
        .iter()
        .filter(|track| track.kind == SUBTITLE_TRACK)
        .nth(ordinal)
        .ok_or(Stop::Image(ImageTrackError::NoSuchTrack))?;
    let codec =
        ImageCodec::of(&track.codec_id).ok_or(Stop::Image(ImageTrackError::NotImageTrack))?;
    let encoding = digest::payload_encoding(track);
    if encoding == PayloadEncoding::Unsupported {
        return Err(Stop::Image(ImageTrackError::Unsupported));
    }
    let header = match codec {
        ImageCodec::Pgs => None,
        ImageCodec::Vobsub => {
            let private = track
                .children
                .iter()
                .find(|(eid, _)| *eid == id::CODEC_PRIVATE)
                .map(|(_, payload)| payload.as_slice())
                .filter(|payload| !payload.is_empty() && payload.len() <= MAX_VOBSUB_HEADER_BYTES)
                .ok_or(Stop::Image(ImageTrackError::Unsupported))?;
            Some(private.to_vec())
        }
    };
    let number = track.number;
    let scale = reader.header.timestamp_scale.max(1);
    reader.read_only_track(number);

    let mut sink = Sink {
        out,
        written: 0,
        limit: max_output,
    };
    let mut z = None;
    let mut packets = 0u64;
    while let Some(block) = reader.next_block()? {
        if block.track != number || block.flags & 0x06 != 0 {
            continue;
        }
        let Some(ms) = ticks_to_ms(block.ts, scale) else {
            continue;
        };
        let stored = block.data();
        let frame = digest::decode(&encoding, stored, max_block, &mut z)
            .map_err(|_| Stop::Image(ImageTrackError::Undecodable))?;
        let prefix = digest::stripped_header(&encoding);
        let (head, body): (&[u8], &[u8]) = match &frame {
            Frame::Stored => (prefix, stored),
            Frame::Inflated(bytes) => (&[], bytes),
        };
        if head.is_empty() && body.is_empty() {
            continue;
        }
        match codec {
            ImageCodec::Pgs => write_pgs(&mut sink, ms, head, body)?,
            ImageCodec::Vobsub => {
                let len = u32::try_from(head.len() + body.len())
                    .map_err(|_| Stop::Image(ImageTrackError::Undecodable))?;
                sink.put(&ms.to_be_bytes())?;
                sink.put(&len.to_be_bytes())?;
                sink.put(head)?;
                sink.put(body)?;
            }
        }
        packets += 1;
    }
    sink.out
        .flush()
        .map_err(|e| Stop::Image(ImageTrackError::Write(e.kind())))?;
    Ok(ImageTrackRead {
        codec,
        header,
        packets,
        written: sink.written,
        consumed: 0,
        elements: 0,
    })
}

/// A block time in milliseconds; `None` before zero or on overflow.
fn ticks_to_ms(ts: i64, scale: u64) -> Option<u64> {
    let ns = i128::from(ts).checked_mul(i128::from(scale))?;
    u64::try_from(ns / 1_000_000).ok()
}

struct Sink<'a, W> {
    out: &'a mut W,
    written: u64,
    limit: u64,
}

impl<W: Write> Sink<'_, W> {
    fn put(&mut self, bytes: &[u8]) -> Result<(), Stop> {
        let next = self.written.saturating_add(bytes.len() as u64);
        if next > self.limit {
            return Err(Stop::Image(ImageTrackError::OutputLimit {
                limit: self.limit,
            }));
        }
        self.out
            .write_all(bytes)
            .map_err(|e| Stop::Image(ImageTrackError::Write(e.kind())))?;
        self.written = next;
        Ok(())
    }
}

/// Writes the segments of one PGS block, each behind a `PG` header. The
/// block's frame is `head` followed by `body` (a header-stripped track's
/// prefix, then the stored bytes). A segment that runs past the frame ends
/// the block.
fn write_pgs<W: Write>(
    sink: &mut Sink<'_, W>,
    ms: u64,
    head: &[u8],
    body: &[u8],
) -> Result<(), Stop> {
    let joined;
    let frame: &[u8] = if head.is_empty() {
        body
    } else {
        joined = [head, body].concat();
        &joined
    };
    let pts = u32::try_from(ms.saturating_mul(90) & u64::from(u32::MAX)).unwrap_or(0);
    let mut at = 0usize;
    while at + 3 <= frame.len() {
        let size = usize::from(u16::from_be_bytes([frame[at + 1], frame[at + 2]]));
        let end = at + 3 + size;
        if end > frame.len() {
            break;
        }
        sink.put(b"PG")?;
        sink.put(&pts.to_be_bytes())?;
        sink.put(&0u32.to_be_bytes())?;
        sink.put(&frame[at..end])?;
        at = end;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ebml;
    use crate::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};

    const UNBOUNDED: TextTrackBudget = TextTrackBudget {
        bytes: u64::MAX,
        elements: u64::MAX,
    };

    fn stage(
        bytes: &[u8],
        ordinal: usize,
        max: u64,
    ) -> Result<(ImageTrackRead, Vec<u8>), ImageTrackError> {
        let mut out = Vec::new();
        let read = image_track_stage(
            std::io::Cursor::new(bytes),
            &JoinLimits::default(),
            ordinal,
            max,
            UNBOUNDED,
            &mut out,
        )?;
        Ok((read, out))
    }

    fn track(number: u64, codec: &str) -> SynthTrack {
        let mut t = SynthTrack::subtitles(number, number * 10);
        t.codec_id = codec.into();
        t
    }

    fn file(tracks: Vec<SynthTrack>) -> SynthFile {
        SynthFile {
            scale: 1_000_000,
            tracks,
            ..SynthFile::default()
        }
    }

    /// One PGS segment: type, 16-bit size, payload.
    fn segment(kind: u8, payload: &[u8]) -> Vec<u8> {
        let mut out = vec![kind];
        out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
        out.extend_from_slice(payload);
        out
    }

    fn zlib_encodings() -> Vec<u8> {
        let mut compression = Vec::new();
        ebml::put_uint(&mut compression, id::CONTENT_COMP_ALGO, 0);
        let mut encoding = Vec::new();
        ebml::put_elem(&mut encoding, id::CONTENT_COMPRESSION, &compression);
        let mut encodings = Vec::new();
        ebml::put_elem(&mut encodings, id::CONTENT_ENCODING, &encoding);
        encodings
    }

    fn zlib(bytes: &[u8]) -> Vec<u8> {
        let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        e.write_all(bytes).unwrap();
        e.finish().unwrap()
    }

    #[test]
    fn a_pgs_track_is_written_as_sup_segments_with_their_times() {
        let synth = file(vec![
            SynthTrack::video(1, 10),
            SynthTrack::subtitles(2, 20),
            track(3, "S_HDMV/PGS"),
        ]);
        let first = [segment(0x16, &[1, 2, 3]), segment(0x80, &[])].concat();
        let packets = vec![
            SynthPacket::simple(1, 0, true, packet_bytes(1, 0, 64)),
            SynthPacket::simple(2, 500, true, b"text".to_vec()),
            SynthPacket::simple(3, 1_000, true, first),
            SynthPacket::simple(3, 2_500, true, segment(0x80, &[])),
        ];
        let bytes = synth.to_bytes(&packets);

        let (read, out) = stage(&bytes, 1, u64::MAX).unwrap();
        assert_eq!(read.codec, ImageCodec::Pgs);
        assert_eq!(read.header, None);
        assert_eq!(read.packets, 2);
        let mut want = Vec::new();
        for (ms, seg) in [
            (1_000u32, segment(0x16, &[1, 2, 3])),
            (1_000, segment(0x80, &[])),
            (2_500, segment(0x80, &[])),
        ] {
            want.extend_from_slice(b"PG");
            want.extend_from_slice(&(ms * 90).to_be_bytes());
            want.extend_from_slice(&0u32.to_be_bytes());
            want.extend_from_slice(&seg);
        }
        assert_eq!(out, want);
        assert_eq!(read.written, want.len() as u64);
    }

    #[test]
    fn a_zlib_vobsub_track_is_written_as_records_with_its_header() {
        let mut vobsub = track(2, "S_VOBSUB");
        vobsub.codec_private = Some(b"size: 720x480\npalette: 000000\n".to_vec());
        vobsub.content_encodings = Some(zlib_encodings());
        let synth = file(vec![SynthTrack::video(1, 10), vobsub]);
        let spu_a = vec![0x00, 0x08, 0x00, 0x04, 0xAA, 0xBB, 0xCC, 0xFF];
        let spu_b = vec![0x00, 0x06, 0x00, 0x04, 0x01, 0xFF];
        let packets = vec![
            SynthPacket::simple(1, 0, true, packet_bytes(1, 0, 64)),
            SynthPacket::simple(2, 1_234, true, zlib(&spu_a)),
            SynthPacket::simple(2, 70_000, true, zlib(&spu_b)),
        ];
        let bytes = synth.to_bytes(&packets);

        let (read, out) = stage(&bytes, 0, u64::MAX).unwrap();
        assert_eq!(read.codec, ImageCodec::Vobsub);
        assert_eq!(
            read.header.as_deref(),
            Some(&b"size: 720x480\npalette: 000000\n"[..])
        );
        let mut want = Vec::new();
        for (ms, spu) in [(1_234u64, &spu_a), (70_000, &spu_b)] {
            want.extend_from_slice(&ms.to_be_bytes());
            want.extend_from_slice(&(spu.len() as u32).to_be_bytes());
            want.extend_from_slice(spu);
        }
        assert_eq!(out, want);
    }

    #[test]
    fn text_tracks_missing_tracks_and_headerless_vobsub_are_refused() {
        let synth = file(vec![SynthTrack::subtitles(2, 20), track(3, "S_VOBSUB")]);
        let bytes = synth.to_bytes(&[SynthPacket::simple(2, 0, true, b"x".to_vec())]);
        assert!(matches!(
            stage(&bytes, 0, u64::MAX),
            Err(ImageTrackError::NotImageTrack)
        ));
        assert!(matches!(
            stage(&bytes, 1, u64::MAX),
            Err(ImageTrackError::Unsupported)
        ));
        assert!(matches!(
            stage(&bytes, 2, u64::MAX),
            Err(ImageTrackError::NoSuchTrack)
        ));
    }

    #[test]
    fn output_past_the_limit_is_refused() {
        let synth = file(vec![track(2, "S_HDMV/PGS")]);
        let packets = vec![
            SynthPacket::simple(2, 0, true, segment(0x80, &[0; 40])),
            SynthPacket::simple(2, 10, true, segment(0x80, &[0; 40])),
        ];
        let bytes = synth.to_bytes(&packets);
        let one = 10 + 3 + 40;
        assert!(stage(&bytes, 0, one * 2).is_ok());
        assert!(matches!(
            stage(&bytes, 0, one * 2 - 1),
            Err(ImageTrackError::OutputLimit { .. })
        ));
    }

    #[test]
    fn the_read_budget_is_enforced() {
        let synth = file(vec![track(2, "S_HDMV/PGS")]);
        let packets: Vec<_> = (0..50)
            .map(|i| SynthPacket::simple(2, i * 10, true, segment(0x80, &[0; 100])))
            .collect();
        let bytes = synth.to_bytes(&packets);
        let mut out = Vec::new();
        let tight = TextTrackBudget {
            bytes: 1_000,
            elements: u64::MAX,
        };
        assert!(matches!(
            image_track_stage(
                std::io::Cursor::new(&bytes),
                &JoinLimits::default(),
                0,
                u64::MAX,
                tight,
                &mut out
            ),
            Err(ImageTrackError::ReadLimit { limit: 1_000 })
        ));
    }
}
