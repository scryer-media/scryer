//! Checks a join's output against its Matroska source: a read-only walk of
//! the source producing the same per-track digests the join reports, a pure
//! comparison of the two, and a second read that names the first packet
//! that differs.
//!
//! The walk opens nothing for writing. Its memory is bounded by the
//! [`JoinLimits`] that bound the join and by the digest's own constants,
//! never by the file's length (see `digest`).

use std::ops::Range;

#[cfg(any(test, feature = "test-support"))]
use crate::digest::Digests;
use crate::digest::{self, PayloadEncoding, TrackDigest, level_up};
use crate::ebml;
use crate::error::{InputRef, JoinError, Malformation};
use crate::job::{InputSource, JoinLimits};
use crate::join::JoinReport;
use crate::reader::{Block, MkvReader, RawErr, TrackEntry};

/// Stable codes for verification outcomes.
pub mod verify_reasons {
    /// Every packet of the track is the same in the source and the output.
    pub const TRANSCODE_VERIFY_IDENTICAL: &str = "TRANSCODE_VERIFY_IDENTICAL";
    /// The track is an encode other than video; its packets are not compared.
    pub const TRANSCODE_VERIFY_NOT_COMPARED: &str = "TRANSCODE_VERIFY_NOT_COMPARED";
    /// Same packet count, but packets in a stated range differ.
    pub const TRANSCODE_VERIFY_PACKETS_DIFFER: &str = "TRANSCODE_VERIFY_PACKETS_DIFFER";
    /// The source and the output hold different packet counts.
    pub const TRANSCODE_VERIFY_PACKET_COUNT_DIFFERS: &str = "TRANSCODE_VERIFY_PACKET_COUNT_DIFFERS";
    /// An encoded video track's frame timestamps are not the source's.
    pub const TRANSCODE_VERIFY_TIMESTAMPS_DIFFER: &str = "TRANSCODE_VERIFY_TIMESTAMPS_DIFFER";
    /// The two files count time in different TimestampScales.
    pub const TRANSCODE_VERIFY_TIMESTAMP_SCALE_DIFFERS: &str =
        "TRANSCODE_VERIFY_TIMESTAMP_SCALE_DIFFERS";
    /// The mapping names a source track the walk did not digest.
    pub const TRANSCODE_VERIFY_SOURCE_TRACK_MISSING: &str = "TRANSCODE_VERIFY_SOURCE_TRACK_MISSING";
    /// The mapping names an output track the join did not write.
    pub const TRANSCODE_VERIFY_OUTPUT_TRACK_MISSING: &str = "TRANSCODE_VERIFY_OUTPUT_TRACK_MISSING";
    /// The source track's frames are stored with a ContentEncoding the walk
    /// does not undo (encryption, lzo, bzlib, several encodings), so its
    /// bytes are not comparable.
    pub const TRANSCODE_VERIFY_SOURCE_ENCODING_UNSUPPORTED: &str =
        "TRANSCODE_VERIFY_SOURCE_ENCODING_UNSUPPORTED";
    /// A packet's timestamp differs.
    pub const TRANSCODE_VERIFY_PACKET_TIMESTAMP_DIFFERS: &str =
        "TRANSCODE_VERIFY_PACKET_TIMESTAMP_DIFFERS";
    /// A packet's key flag differs.
    pub const TRANSCODE_VERIFY_PACKET_KEY_FLAG_DIFFERS: &str =
        "TRANSCODE_VERIFY_PACKET_KEY_FLAG_DIFFERS";
    /// A packet's payload length differs.
    pub const TRANSCODE_VERIFY_PACKET_LENGTH_DIFFERS: &str =
        "TRANSCODE_VERIFY_PACKET_LENGTH_DIFFERS";
    /// A packet's payload bytes differ at the same length.
    pub const TRANSCODE_VERIFY_PACKET_PAYLOAD_DIFFERS: &str =
        "TRANSCODE_VERIFY_PACKET_PAYLOAD_DIFFERS";
    /// The source's packet is absent from the output, which continues with
    /// the source's next packet.
    pub const TRANSCODE_VERIFY_PACKET_MISSING: &str = "TRANSCODE_VERIFY_PACKET_MISSING";
    /// The output holds a packet the source does not, then continues with
    /// the source's packet.
    pub const TRANSCODE_VERIFY_PACKET_EXTRA: &str = "TRANSCODE_VERIFY_PACKET_EXTRA";
    /// Content is identical and timestamps differ only around source
    /// packets that carry none; a second read settles those windows.
    pub const TRANSCODE_VERIFY_SOURCE_PACKETS_WITHOUT_TIMESTAMP: &str =
        "TRANSCODE_VERIFY_SOURCE_PACKETS_WITHOUT_TIMESTAMP";
    /// A frame of a compressed track does not decode; the track's packets
    /// are not compared. The frame's [`crate::DecodeFailure`] says why.
    pub const TRANSCODE_VERIFY_FRAME_UNDECODABLE: &str = "TRANSCODE_VERIFY_FRAME_UNDECODABLE";
    /// A zlib frame holds no bytes.
    pub const TRANSCODE_VERIFY_DECODE_EMPTY: &str = "TRANSCODE_VERIFY_DECODE_EMPTY";
    /// A zlib frame is not a valid stream, or fails its Adler-32 check.
    pub const TRANSCODE_VERIFY_DECODE_CORRUPT: &str = "TRANSCODE_VERIFY_DECODE_CORRUPT";
    /// A zlib frame ends before its stream does.
    pub const TRANSCODE_VERIFY_DECODE_TRUNCATED: &str = "TRANSCODE_VERIFY_DECODE_TRUNCATED";
    /// A zlib frame inflates past its bound.
    pub const TRANSCODE_VERIFY_DECODE_TOO_LARGE: &str = "TRANSCODE_VERIFY_DECODE_TOO_LARGE";
    /// A compressed frame's stored size is past what FFmpeg decodes.
    pub const TRANSCODE_VERIFY_DECODE_STORED_TOO_LARGE: &str =
        "TRANSCODE_VERIFY_DECODE_STORED_TOO_LARGE";

    /// Every reason code.
    pub const ALL: &[&str] = &[
        TRANSCODE_VERIFY_IDENTICAL,
        TRANSCODE_VERIFY_NOT_COMPARED,
        TRANSCODE_VERIFY_PACKETS_DIFFER,
        TRANSCODE_VERIFY_PACKET_COUNT_DIFFERS,
        TRANSCODE_VERIFY_TIMESTAMPS_DIFFER,
        TRANSCODE_VERIFY_TIMESTAMP_SCALE_DIFFERS,
        TRANSCODE_VERIFY_SOURCE_TRACK_MISSING,
        TRANSCODE_VERIFY_OUTPUT_TRACK_MISSING,
        TRANSCODE_VERIFY_SOURCE_ENCODING_UNSUPPORTED,
        TRANSCODE_VERIFY_PACKET_TIMESTAMP_DIFFERS,
        TRANSCODE_VERIFY_PACKET_KEY_FLAG_DIFFERS,
        TRANSCODE_VERIFY_PACKET_LENGTH_DIFFERS,
        TRANSCODE_VERIFY_PACKET_PAYLOAD_DIFFERS,
        TRANSCODE_VERIFY_PACKET_MISSING,
        TRANSCODE_VERIFY_PACKET_EXTRA,
        TRANSCODE_VERIFY_SOURCE_PACKETS_WITHOUT_TIMESTAMP,
        TRANSCODE_VERIFY_FRAME_UNDECODABLE,
        TRANSCODE_VERIFY_DECODE_EMPTY,
        TRANSCODE_VERIFY_DECODE_CORRUPT,
        TRANSCODE_VERIFY_DECODE_TRUNCATED,
        TRANSCODE_VERIFY_DECODE_TOO_LARGE,
        TRANSCODE_VERIFY_DECODE_STORED_TOO_LARGE,
    ];
}

/// One track of a source walk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceTrack {
    /// The source's TrackNumber.
    pub number: u64,
    /// Matroska TrackType.
    pub kind: u64,
    pub codec_id: String,
    pub digest: TrackDigest,
}

/// The digests of a source's chosen tracks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceDigests {
    pub timestamp_scale: u64,
    pub tracks: Vec<SourceTrack>,
}

pub(crate) fn codec(t: &TrackEntry) -> String {
    String::from_utf8_lossy(&t.codec_id)
        .trim_end_matches('\0')
        .to_string()
}

fn open_input<'a, S: InputSource + ?Sized>(
    s: &'a S,
    input: InputRef,
    limits: &JoinLimits,
) -> Result<MkvReader<Box<dyn std::io::Read + 'a>>, JoinError> {
    let r = s.open().map_err(|e| JoinError::InputUnreadable {
        input,
        kind: e.kind(),
    })?;
    let mut r = MkvReader::open(r, limits).map_err(|e| e.with(input))?;
    r.header.title = None;
    r.header.chapters = None;
    r.header.tags = None;
    Ok(r)
}

fn lacing_error(input: InputRef, b: &Block) -> JoinError {
    JoinError::Malformed {
        input,
        at: b.ts as u64,
        what: Malformation::BadLacing,
    }
}

/// Walks a Matroska source once and digests the tracks numbered in
/// `tracks` (every track when it is empty) as the join digests its output.
/// A number the source does not have is left out of the result. A test
/// oracle for [`crate::SourceTap`], which computes the same from bytes fed
/// to it.
#[cfg(any(test, feature = "test-support"))]
pub fn digest_source<S: InputSource + ?Sized>(
    source: &S,
    tracks: &[u64],
    limits: &JoinLimits,
) -> Result<SourceDigests, JoinError> {
    let input = InputRef::Source;
    let mut r = open_input(source, input, limits)?;
    let scale = r.header.timestamp_scale;
    let chosen: Vec<&TrackEntry> = r
        .header
        .tracks
        .iter()
        .filter(|t| tracks.is_empty() || tracks.contains(&t.number))
        .collect();
    let meta: Vec<(u64, u64, String)> = chosen
        .iter()
        .map(|t| (t.number, t.kind, codec(t)))
        .collect();
    let mut digests = Digests::new(chosen.iter().copied(), scale, limits.max_block_bytes);
    while let Some(b) = r.next_block().map_err(|e| e.with(input))? {
        if let Some(i) = meta.iter().position(|m| m.0 == b.track) {
            let at = b.ts as u64;
            digests
                .add_block(i, b)
                .map_err(|what| JoinError::Malformed { input, at, what })?;
        }
    }
    Ok(SourceDigests {
        timestamp_scale: scale,
        tracks: meta
            .into_iter()
            .zip(digests.finish())
            .map(|((number, kind, codec_id), digest)| SourceTrack {
                number,
                kind,
                codec_id,
                digest,
            })
            .collect(),
    })
}

/// What an output track is, relative to the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackRole {
    /// A stream copy of this source track: every packet must be the same.
    Copy { source_track: u64 },
    /// A re-encode of this source video track: the frame count and every
    /// frame timestamp must be the same; payloads and order are not
    /// compared.
    EncodedVideo { source_track: u64 },
    /// Any other encode: not compared.
    Encoded,
}

/// One output track and what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackMapping {
    /// The output's TrackNumber (as in [`crate::TrackReport::number`]).
    pub output_track: u64,
    pub role: TrackRole,
}

/// The comparison's result for one track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Identical {
        packets: u64,
    },
    NotCompared,
    /// Same count; the first difference lies in `packets`, in the payloads
    /// or key flags, the timestamps, or both. [`locate_difference`] names
    /// the packet.
    PacketsDiffer {
        packets: Range<u64>,
        payloads: bool,
        timestamps: bool,
    },
    /// The counts differ; the first difference lies in `first_difference`
    /// (`None` for an encoded video, whose order is not compared).
    PacketCountDiffers {
        source: u64,
        output: u64,
        first_difference: Option<Range<u64>>,
    },
    /// Every packet's content is the same, and every timestamp outside
    /// `windows`. Each of `windows` holds at least one of `packets`: source
    /// packets with no timestamp, to which the output gives one.
    /// [`locate_difference`] over `windows` checks the rest of their
    /// timestamps and that each given one keeps the packets in order.
    UntimedSourcePackets {
        packets: Vec<u64>,
        windows: Vec<Range<u64>>,
    },
    /// An encoded video with the source's frame count whose timestamps are
    /// not the source's.
    TimestampsDiffer {
        packets: u64,
    },
    TimestampScaleDiffers {
        source: u64,
        output: u64,
    },
    SourceTrackMissing {
        source_track: u64,
    },
    OutputTrackMissing,
    SourceEncodingUnsupported,
    /// A frame of the track (in the source, or failing that the output)
    /// does not decode.
    FrameUndecodable {
        packet: u64,
        why: crate::DecodeFailure,
    },
}

impl Outcome {
    pub fn reason(&self) -> &'static str {
        use verify_reasons::*;
        match self {
            Self::Identical { .. } => TRANSCODE_VERIFY_IDENTICAL,
            Self::NotCompared => TRANSCODE_VERIFY_NOT_COMPARED,
            Self::PacketsDiffer { .. } => TRANSCODE_VERIFY_PACKETS_DIFFER,
            Self::PacketCountDiffers { .. } => TRANSCODE_VERIFY_PACKET_COUNT_DIFFERS,
            Self::UntimedSourcePackets { .. } => TRANSCODE_VERIFY_SOURCE_PACKETS_WITHOUT_TIMESTAMP,
            Self::TimestampsDiffer { .. } => TRANSCODE_VERIFY_TIMESTAMPS_DIFFER,
            Self::TimestampScaleDiffers { .. } => TRANSCODE_VERIFY_TIMESTAMP_SCALE_DIFFERS,
            Self::SourceTrackMissing { .. } => TRANSCODE_VERIFY_SOURCE_TRACK_MISSING,
            Self::OutputTrackMissing => TRANSCODE_VERIFY_OUTPUT_TRACK_MISSING,
            Self::SourceEncodingUnsupported => TRANSCODE_VERIFY_SOURCE_ENCODING_UNSUPPORTED,
            Self::FrameUndecodable { .. } => TRANSCODE_VERIFY_FRAME_UNDECODABLE,
        }
    }

    pub fn is_identical(&self) -> bool {
        matches!(self, Self::Identical { .. })
    }

    /// The packet ranges [`locate_difference`] should read, if any.
    pub fn ranges(&self) -> Vec<Range<u64>> {
        match self {
            Self::PacketsDiffer { packets, .. } => vec![packets.clone()],
            Self::PacketCountDiffers {
                first_difference: Some(r),
                ..
            } => vec![r.clone()],
            Self::UntimedSourcePackets { windows, .. } => windows.clone(),
            _ => vec![],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackVerdict {
    pub output_track: u64,
    pub outcome: Outcome,
}

/// Window hashes raised to `level`.
fn windows_at(w: &[[u8; 32]], from: u32, level: u32) -> Vec<[u8; 32]> {
    let mut w = w.to_vec();
    for _ in from..level {
        w = level_up(&w);
    }
    w
}

/// Per window, from the first: (packets, content differs, timing differs),
/// for every window where either differs.
fn differing_windows(s: &TrackDigest, o: &TrackDigest) -> Vec<(Range<u64>, bool, bool)> {
    let level = s.window_level.max(o.window_level);
    let at = |d: &TrackDigest, w: &[[u8; 32]]| windows_at(w, d.window_level, level);
    let (sc, oc) = (at(s, &s.windows), at(o, &o.windows));
    let (st, ot) = (at(s, &s.timing_windows), at(o, &o.timing_windows));
    let width = digest::LEAF_PACKETS << level;
    let total = s.packets.max(o.packets);
    (0..sc.len().max(oc.len()))
        .filter_map(|i| {
            let content = sc.get(i) != oc.get(i);
            let timing = st.get(i) != ot.get(i);
            let start = i as u64 * width;
            (content || timing).then(|| (start..(start + width).min(total), content, timing))
        })
        .collect()
}

/// Compares a source walk with a join's report, track by track. Pure: it
/// reads nothing.
pub fn compare(
    source: &SourceDigests,
    mapping: &[TrackMapping],
    report: &JoinReport,
) -> Vec<TrackVerdict> {
    mapping
        .iter()
        .map(|m| TrackVerdict {
            output_track: m.output_track,
            outcome: compare_one(source, m, report),
        })
        .collect()
}

fn compare_one(source: &SourceDigests, m: &TrackMapping, report: &JoinReport) -> Outcome {
    let Some(out) = report.tracks.iter().find(|t| t.number == m.output_track) else {
        return Outcome::OutputTrackMissing;
    };
    let (source_track, video) = match m.role {
        TrackRole::Encoded => return Outcome::NotCompared,
        TrackRole::Copy { source_track } => (source_track, false),
        TrackRole::EncodedVideo { source_track } => (source_track, true),
    };
    let Some(src) = source.tracks.iter().find(|t| t.number == source_track) else {
        return Outcome::SourceTrackMissing { source_track };
    };
    let (s, o) = (&src.digest, &out.digest);
    if !video && s.encoding == PayloadEncoding::Unsupported {
        return Outcome::SourceEncodingUnsupported;
    }
    if let Some(u) = s.undecodable.or(o.undecodable).filter(|_| !video) {
        return Outcome::FrameUndecodable {
            packet: u.packet,
            why: u.why,
        };
    }
    if s.timestamp_scale != o.timestamp_scale {
        return Outcome::TimestampScaleDiffers {
            source: s.timestamp_scale,
            output: o.timestamp_scale,
        };
    }
    if video {
        if s.packets != o.packets {
            return Outcome::PacketCountDiffers {
                source: s.packets,
                output: o.packets,
                first_difference: None,
            };
        }
        let same = s.timestamp_set == o.timestamp_set
            && s.first_timestamp == o.first_timestamp
            && s.last_timestamp == o.last_timestamp
            && s.packets_without_timestamp == o.packets_without_timestamp;
        return if same {
            Outcome::Identical { packets: s.packets }
        } else {
            Outcome::TimestampsDiffer { packets: s.packets }
        };
    }
    if s.packets == o.packets && s.digest == o.digest {
        return Outcome::Identical { packets: s.packets };
    }
    let diff = differing_windows(s, o);
    // A window whose content is the same and which holds a source packet
    // without a timestamp may differ in timing only through the output's
    // estimate for it.
    let listed = s.untimed_packets.len() as u64 == s.packets_without_timestamp;
    let explained = |(r, content, _): &(Range<u64>, bool, bool)| {
        listed && !content && s.untimed_packets.iter().any(|i| r.contains(i))
    };
    if s.packets != o.packets {
        return Outcome::PacketCountDiffers {
            source: s.packets,
            output: o.packets,
            first_difference: diff.iter().find(|d| !explained(d)).map(|d| d.0.clone()),
        };
    }
    if o.packets_without_timestamp == 0 && !diff.is_empty() && diff.iter().all(explained) {
        return Outcome::UntimedSourcePackets {
            packets: s.untimed_packets.clone(),
            windows: diff.into_iter().map(|d| d.0).collect(),
        };
    }
    let mut diff = diff.into_iter().filter(|d| !explained(d));
    match diff.next() {
        Some((packets, payloads, timestamps)) => Outcome::PacketsDiffer {
            packets,
            payloads,
            timestamps,
        },
        // Equal windows, different digests: cannot happen for digests made
        // by this crate; reported over the whole track.
        None => Outcome::PacketsDiffer {
            packets: 0..s.packets,
            payloads: true,
            timestamps: true,
        },
    }
}

/// One packet as compared: timestamp, key flag, length and BLAKE3 of the
/// payload as FFmpeg's demuxer delivers it (stripped header put back, zlib
/// inflated).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketFacts {
    pub timestamp: Option<i64>,
    /// For a source packet without a timestamp, the one FFmpeg's command
    /// line gives it on a stream copy, when it can be derived (see
    /// [`locate_difference`]).
    pub estimated_timestamp: Option<i64>,
    pub key: bool,
    pub length: u64,
    pub payload: [u8; 32],
}

impl PacketFacts {
    /// The timestamp the output must carry for this source packet.
    fn expected(&self) -> Option<i64> {
        self.timestamp.or(self.estimated_timestamp)
    }
}

/// What differs at a packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difference {
    Timestamp,
    KeyFlag,
    Length,
    Payload,
    /// The source packet is absent; the output goes on with the next one.
    Missing,
    /// The output has a packet the source does not.
    Extra,
}

impl Difference {
    pub fn reason(&self) -> &'static str {
        use verify_reasons::*;
        match self {
            Self::Timestamp => TRANSCODE_VERIFY_PACKET_TIMESTAMP_DIFFERS,
            Self::KeyFlag => TRANSCODE_VERIFY_PACKET_KEY_FLAG_DIFFERS,
            Self::Length => TRANSCODE_VERIFY_PACKET_LENGTH_DIFFERS,
            Self::Payload => TRANSCODE_VERIFY_PACKET_PAYLOAD_DIFFERS,
            Self::Missing => TRANSCODE_VERIFY_PACKET_MISSING,
            Self::Extra => TRANSCODE_VERIFY_PACKET_EXTRA,
        }
    }
}

/// The first differing packet of a track: its index (from 0, in the
/// track's packet order) and both sides' facts there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacketDifference {
    pub packet: u64,
    pub what: Difference,
    pub source: Option<PacketFacts>,
    pub output: Option<PacketFacts>,
}

/// FFmpeg's command-line step, in microseconds, from one packet's dts
/// estimate to the next for a track whose frames are a fixed number of
/// samples (`ist_dts_update`: `AV_TIME_BASE * frame_size / sample_rate`).
/// Known for TrueHD and MLP only: an access unit is `40 << r` samples at
/// `48000 << r` or `44100 << r` Hz (FFmpeg's mlp_parser), so the step is
/// 833 or 907 for every rate of a family. `None` for any other track.
fn estimate_step_us(t: &TrackEntry) -> Option<i64> {
    let codec = codec(t);
    if codec != "A_TRUEHD" && codec != "A_MLP" {
        return None;
    }
    let audio = t.children.iter().find(|(c, _)| *c == ebml::id::AUDIO)?;
    let rate = ebml::child(&audio.1, ebml::id::SAMPLING_FREQUENCY)
        .ok()
        .flatten()
        .and_then(ebml::parse_float)?;
    [48_000i64, 44_100].into_iter().find_map(|base| {
        (0..8)
            .any(|r| rate == (base << r) as f64)
            .then(|| 1_000_000 * 40 / base)
    })
}

/// `a * b / c` rounded to nearest, halves away from zero (FFmpeg's
/// `av_rescale` with `AV_ROUND_NEAR_INF`).
fn rescale(a: i64, b: i128, c: i128) -> Option<i64> {
    let n = i128::from(a) * b;
    let r = if n >= 0 {
        (n + c / 2) / c
    } else {
        -((-n + c / 2) / c)
    };
    i64::try_from(r).ok()
}

/// One side of [`locate_difference`]: a track's packets read in order,
/// with the facts of the wanted ones, holding at most one block's frames.
struct Packets<'a> {
    r: MkvReader<Box<dyn std::io::Read + 'a>>,
    input: InputRef,
    track: u64,
    entry: Option<TrackEntry>,
    encoding: PayloadEncoding,
    inflater: Option<flate2::Decompress>,
    limit: u64,
    scale: u64,
    /// The source's estimate step; `None` for the output.
    step_us: Option<i64>,
    /// FFmpeg's running dts estimate in microseconds.
    est_us: Option<i64>,
    /// Index of the next packet to read.
    next: u64,
    held: std::collections::VecDeque<(u64, PacketFacts)>,
}

impl<'a> Packets<'a> {
    fn open<S: InputSource + ?Sized>(
        s: &'a S,
        input: InputRef,
        track: u64,
        estimate: bool,
        limits: &JoinLimits,
    ) -> Result<Self, JoinError> {
        let r = open_input(s, input, limits)?;
        let entry = r.header.tracks.iter().find(|t| t.number == track).cloned();
        Ok(Packets {
            encoding: entry
                .as_ref()
                .map_or(PayloadEncoding::Plain, digest::payload_encoding),
            step_us: entry
                .as_ref()
                .filter(|_| estimate)
                .and_then(estimate_step_us),
            scale: r.header.timestamp_scale,
            r,
            input,
            track,
            entry,
            inflater: None,
            limit: limits.max_block_bytes,
            est_us: None,
            next: 0,
            held: Default::default(),
        })
    }

    /// The facts of packet `i`, which must not be below an index asked for
    /// before; `None` past the track's end. Packets for which `wanted` is
    /// false are read but not hashed.
    fn get(
        &mut self,
        i: u64,
        wanted: &impl Fn(u64) -> bool,
    ) -> Result<Option<PacketFacts>, JoinError> {
        while self.held.front().is_some_and(|(j, _)| *j < i) {
            self.held.pop_front();
        }
        while self.next <= i {
            let Some(entry) = &self.entry else {
                return Ok(None);
            };
            let Some(b) = self
                .r
                .next_block()
                .map_err(|e: RawErr| e.with(self.input))?
            else {
                return Ok(None);
            };
            if b.track != self.track {
                continue;
            }
            let input = self.input;
            let at = b.ts as u64;
            let (scale, step) = (self.scale, self.step_us);
            let mut failed = None;
            digest::frames(&b, entry.default_duration_ns, scale, |ts, key, data| {
                let index = self.next;
                self.next += 1;
                // FFmpeg's command line: a packet with a timestamp sets the
                // estimate, one without takes the previous plus one step.
                let estimated = match ts {
                    Some(t) => {
                        self.est_us = rescale(t, i128::from(scale), 1000);
                        None
                    }
                    None => {
                        self.est_us = self.est_us.zip(step).and_then(|(e, s)| e.checked_add(s));
                        self.est_us
                            .and_then(|e| rescale(e, 1000, i128::from(scale.max(1))))
                    }
                };
                if failed.is_some() || !wanted(index) {
                    return;
                }
                let mut h = blake3::Hasher::new();
                let length =
                    match digest::decode(&self.encoding, data, self.limit, &mut self.inflater) {
                        Ok(digest::Frame::Stored) => {
                            let header = digest::stripped_header(&self.encoding);
                            h.update(header);
                            h.update(data);
                            header.len() + data.len()
                        }
                        Ok(digest::Frame::Inflated(v)) => {
                            h.update(&v);
                            v.len()
                        }
                        Err(_) => {
                            failed = Some(Malformation::UndecodableFrame);
                            return;
                        }
                    };
                self.held.push_back((
                    index,
                    PacketFacts {
                        timestamp: ts,
                        estimated_timestamp: estimated,
                        key,
                        length: length as u64,
                        payload: *h.finalize().as_bytes(),
                    },
                ));
            })
            .map_err(|_| lacing_error(input, &b))?;
            if let Some(what) = failed {
                return Err(JoinError::Malformed { input, at, what });
            }
        }
        Ok(self.held.iter().find(|(j, _)| *j == i).map(|(_, f)| *f))
    }
}

/// Reads the source and the output again, side by side, and names the
/// first packet of the track in `ranges` (from [`Outcome::ranges`]) that
/// differs, with one packet past each range's end to tell a missing packet
/// from a changed one. Memory is one block per side whatever the ranges.
///
/// Timestamps must be equal, except for a source packet without one
/// (a frame after the first of a laced block with no duration). FFmpeg's
/// demuxer leaves such a packet's pts unset, and on a stream copy the
/// command line gives it its running dts estimate: the previous packet's
/// timestamp in microseconds plus `AV_TIME_BASE * frame_size /
/// sample_rate`, rounded to the nearest tick. The output must carry exactly
/// that value, or likewise none. The step is derived for TrueHD and MLP
/// only; for any other track such a packet matches only an output packet
/// without a timestamp. `None` when nothing in the ranges differs.
pub fn locate_difference<S: InputSource + ?Sized, O: InputSource + ?Sized>(
    source: &S,
    source_track: u64,
    output: &O,
    output_track: u64,
    ranges: &[Range<u64>],
    limits: &JoinLimits,
) -> Result<Option<PacketDifference>, JoinError> {
    let mut ranges = ranges.to_vec();
    ranges.sort_by_key(|r| r.start);
    let wanted = |i: u64| {
        ranges
            .iter()
            .any(|r| i >= r.start && i <= r.end.saturating_add(1))
    };
    let mut s = Packets::open(source, InputRef::Source, source_track, true, limits)?;
    let mut o = Packets::open(output, InputRef::Output, output_track, false, limits)?;
    let content = |x: &PacketFacts, y: &PacketFacts| {
        (x.key, x.length, x.payload) == (y.key, y.length, y.payload)
    };
    let same = |x: &PacketFacts, y: &PacketFacts| {
        content(x, y) && (x.timestamp == y.timestamp || x.expected() == y.timestamp)
    };
    let mut from = 0u64;
    for r in &ranges {
        for i in r.start.max(from)..=r.end {
            let (a, b) = (s.get(i, &wanted)?, o.get(i, &wanted)?);
            let next_s = s.get(i + 1, &wanted)?;
            let next_o = o.get(i + 1, &wanted)?;
            let what = match (a, b) {
                (None, None) => break,
                (Some(a), Some(b)) => {
                    if same(&a, &b) {
                        continue;
                    }
                    if next_s.is_some_and(|n| same(&n, &b)) && !next_o.is_some_and(|n| same(&a, &n))
                    {
                        Difference::Missing
                    } else if next_o.is_some_and(|n| same(&a, &n))
                        && !next_s.is_some_and(|n| same(&n, &b))
                    {
                        Difference::Extra
                    } else if a.key != b.key {
                        Difference::KeyFlag
                    } else if a.length != b.length {
                        Difference::Length
                    } else if a.payload != b.payload {
                        Difference::Payload
                    } else {
                        Difference::Timestamp
                    }
                }
                (Some(_), None) => Difference::Missing,
                (None, Some(_)) => Difference::Extra,
            };
            return Ok(Some(PacketDifference {
                packet: i,
                what,
                source: a,
                output: b,
            }));
        }
        from = r.end.saturating_add(1);
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{estimate_step_us, rescale, verify_reasons};
    use crate::ebml::{self, id};
    use crate::reader::TrackEntry;

    fn audio(codec: &str, rate: Option<f64>) -> TrackEntry {
        let mut a = vec![];
        if let Some(r) = rate {
            ebml::put_float(&mut a, id::SAMPLING_FREQUENCY, r);
        }
        TrackEntry {
            number: 1,
            uid: None,
            kind: 2,
            codec_id: codec.as_bytes().to_vec(),
            default_duration_ns: None,
            children: vec![(id::AUDIO, a)],
        }
    }

    #[test]
    fn the_estimate_step_is_ffmpegs_for_truehd_and_mlp_only() {
        for r in [48_000.0, 96_000.0, 192_000.0] {
            assert_eq!(estimate_step_us(&audio("A_TRUEHD", Some(r))), Some(833));
        }
        for r in [44_100.0, 88_200.0, 176_400.0] {
            assert_eq!(estimate_step_us(&audio("A_MLP", Some(r))), Some(907));
        }
        assert_eq!(estimate_step_us(&audio("A_TRUEHD", Some(32_000.0))), None);
        assert_eq!(estimate_step_us(&audio("A_TRUEHD", None)), None);
        assert_eq!(estimate_step_us(&audio("A_AC3", Some(48_000.0))), None);
        // To the nearest tick, halves away from zero.
        assert_eq!(rescale(6_897_100_833, 1000, 1_000_000), Some(6_897_101));
        assert_eq!(rescale(1_230_500, 1000, 1_000_000), Some(1231));
        assert_eq!(rescale(-1_230_500, 1000, 1_000_000), Some(-1231));
        assert_eq!(rescale(1_230_499, 1000, 1_000_000), Some(1230));
    }

    #[test]
    fn reason_codes_are_distinct_and_area_prefixed() {
        let mut seen = HashSet::new();
        for code in verify_reasons::ALL {
            assert!(code.starts_with("TRANSCODE_VERIFY_"), "{code}");
            assert!(
                code.chars().all(|c| c.is_ascii_uppercase() || c == '_'),
                "{code}"
            );
            assert!(seen.insert(*code), "{code} repeated");
        }
    }
}
