//! Synthetic Matroska inputs for tests and measurements: small files whose
//! every byte is known, with no real media. Packet data is opaque bytes; the
//! join never decodes it.

use std::io::{self, Write};

use crate::ebml::{self, id};
use crate::error::JoinError;

/// One track of a synthetic file.
#[derive(Debug, Clone)]
pub struct SynthTrack {
    pub number: u64,
    pub uid: u64,
    /// 1 video, 2 audio, 17 subtitle.
    pub kind: u64,
    pub codec_id: String,
    pub codec_private: Option<Vec<u8>>,
    pub default_duration_ns: Option<u64>,
    pub codec_delay_ns: Option<u64>,
    pub seek_pre_roll_ns: Option<u64>,
    pub name: Option<String>,
    pub language: Option<String>,
    pub flag_default: Option<bool>,
    pub flag_forced: Option<bool>,
    /// (width, height) for video.
    pub pixels: Option<(u64, u64)>,
    /// (sampling frequency, channels) for audio.
    pub audio: Option<(f64, u64)>,
    /// A ContentEncodings payload.
    pub content_encodings: Option<Vec<u8>>,
    /// BlockAdditionMapping elements, encoded, as the track entry carries
    /// them.
    pub block_addition_mappings: Option<Vec<u8>>,
    /// Encoded elements appended to Video after the picture size, such as
    /// a Projection.
    pub video_extra: Option<Vec<u8>>,
}

impl SynthTrack {
    pub fn video(number: u64, uid: u64) -> Self {
        Self {
            number,
            uid,
            kind: 1,
            codec_id: "V_AV1".into(),
            // A minimal av1C: marker/version, profile/level, flags, no OBUs.
            codec_private: Some(vec![0x81, 0x08, 0x0C, 0x00]),
            default_duration_ns: Some(41_708_333),
            codec_delay_ns: None,
            seek_pre_roll_ns: None,
            name: None,
            language: None,
            flag_default: None,
            flag_forced: None,
            pixels: Some((1920, 1080)),
            audio: None,
            content_encodings: None,
            block_addition_mappings: None,
            video_extra: None,
        }
    }

    /// An HEVC track as FFmpeg's muxer writes a copied stream: an hvcC
    /// CodecPrivate declaring `length_size`-byte NAL lengths, a
    /// DefaultDuration and the picture size. `level_idc` tells two such
    /// tracks' records apart.
    pub fn hevc(
        number: u64,
        uid: u64,
        length_size: usize,
        pixels: (u64, u64),
        level_idc: u8,
    ) -> Self {
        Self {
            codec_id: "V_MPEGH/ISO/HEVC".into(),
            codec_private: Some(hevcc(length_size, level_idc)),
            default_duration_ns: Some(41_708_333),
            pixels: Some(pixels),
            ..Self::video(number, uid)
        }
    }

    pub fn opus(number: u64, uid: u64) -> Self {
        let mut head = b"OpusHead".to_vec();
        head.extend_from_slice(&[1, 2]); // version, channels
        head.extend_from_slice(&312u16.to_le_bytes()); // pre-skip
        head.extend_from_slice(&48_000u32.to_le_bytes());
        head.extend_from_slice(&[0, 0, 0]); // gain, mapping family
        Self {
            number,
            uid,
            kind: 2,
            codec_id: "A_OPUS".into(),
            codec_private: Some(head),
            default_duration_ns: Some(20_000_000),
            codec_delay_ns: Some(6_500_000),
            seek_pre_roll_ns: Some(80_000_000),
            name: Some("Stereo".into()),
            language: Some("eng".into()),
            flag_default: Some(true),
            flag_forced: None,
            pixels: None,
            audio: Some((48_000.0, 2)),
            content_encodings: None,
            block_addition_mappings: None,
            video_extra: None,
        }
    }

    /// A copied stream with sync packets far apart (TrueHD-like).
    pub fn truehd(number: u64, uid: u64) -> Self {
        Self {
            number,
            uid,
            kind: 2,
            codec_id: "A_TRUEHD".into(),
            codec_private: None,
            default_duration_ns: None,
            codec_delay_ns: None,
            seek_pre_roll_ns: None,
            name: Some("Surround".into()),
            language: Some("ger".into()),
            flag_default: Some(false),
            flag_forced: None,
            pixels: None,
            audio: Some((48_000.0, 8)),
            content_encodings: None,
            block_addition_mappings: None,
            video_extra: None,
        }
    }

    /// A copied AC-3 stream as FFmpeg's muxer writes it: 32 ms frames
    /// with a DefaultDuration, no CodecPrivate.
    pub fn ac3(number: u64, uid: u64) -> Self {
        Self {
            number,
            uid,
            kind: 2,
            codec_id: "A_AC3".into(),
            codec_private: None,
            default_duration_ns: Some(32_000_000),
            codec_delay_ns: None,
            seek_pre_roll_ns: None,
            name: None,
            language: Some("und".into()),
            flag_default: Some(true),
            flag_forced: None,
            pixels: None,
            audio: Some((48_000.0, 6)),
            content_encodings: None,
            block_addition_mappings: None,
            video_extra: None,
        }
    }

    /// A copied HDMV presentation graphics stream: one display set per
    /// block, no DefaultDuration.
    pub fn pgs(number: u64, uid: u64) -> Self {
        Self {
            number,
            uid,
            kind: 17,
            codec_id: "S_HDMV/PGS".into(),
            codec_private: None,
            default_duration_ns: None,
            codec_delay_ns: None,
            seek_pre_roll_ns: None,
            name: None,
            language: Some("und".into()),
            flag_default: Some(true),
            flag_forced: None,
            pixels: None,
            audio: None,
            content_encodings: None,
            block_addition_mappings: None,
            video_extra: None,
        }
    }

    pub fn subtitles(number: u64, uid: u64) -> Self {
        Self {
            number,
            uid,
            kind: 17,
            codec_id: "S_TEXT/UTF8".into(),
            codec_private: None,
            default_duration_ns: None,
            codec_delay_ns: None,
            seek_pre_roll_ns: None,
            name: Some("Signs".into()),
            language: Some("fre".into()),
            flag_default: Some(false),
            flag_forced: Some(true),
            pixels: None,
            audio: None,
            content_encodings: None,
            block_addition_mappings: None,
            video_extra: None,
        }
    }

    fn entry(&self) -> Vec<u8> {
        let mut e = vec![];
        ebml::put_uint(&mut e, id::TRACK_NUMBER, self.number);
        ebml::put_uint(&mut e, id::TRACK_UID, self.uid);
        ebml::put_uint(&mut e, id::TRACK_TYPE, self.kind);
        if let Some(v) = self.flag_default {
            ebml::put_uint(&mut e, id::FLAG_DEFAULT, u64::from(v));
        }
        if let Some(v) = self.flag_forced {
            ebml::put_uint(&mut e, id::FLAG_FORCED, u64::from(v));
        }
        if let Some(v) = &self.name {
            ebml::put_elem(&mut e, id::NAME, v.as_bytes());
        }
        if let Some(v) = &self.language {
            ebml::put_elem(&mut e, id::LANGUAGE, v.as_bytes());
        }
        ebml::put_elem(&mut e, id::CODEC_ID, self.codec_id.as_bytes());
        if let Some(v) = &self.codec_private {
            ebml::put_elem(&mut e, id::CODEC_PRIVATE, v);
        }
        if let Some(v) = &self.content_encodings {
            ebml::put_elem(&mut e, id::CONTENT_ENCODINGS, v);
        }
        if let Some(v) = &self.block_addition_mappings {
            e.extend_from_slice(v);
        }
        if let Some(v) = self.codec_delay_ns {
            ebml::put_uint(&mut e, id::CODEC_DELAY, v);
        }
        if let Some(v) = self.seek_pre_roll_ns {
            ebml::put_uint(&mut e, id::SEEK_PRE_ROLL, v);
        }
        if let Some(v) = self.default_duration_ns {
            ebml::put_uint(&mut e, id::DEFAULT_DURATION, v);
        }
        if let Some((w, h)) = self.pixels {
            let mut v = vec![];
            ebml::put_uint(&mut v, id::PIXEL_WIDTH, w);
            ebml::put_uint(&mut v, id::PIXEL_HEIGHT, h);
            if let Some(extra) = &self.video_extra {
                v.extend_from_slice(extra);
            }
            ebml::put_elem(&mut e, id::VIDEO, &v);
        }
        if let Some((f, c)) = self.audio {
            let mut a = vec![];
            ebml::put_float(&mut a, id::SAMPLING_FREQUENCY, f);
            ebml::put_uint(&mut a, id::CHANNELS, c);
            ebml::put_elem(&mut e, id::AUDIO, &a);
        }
        e
    }
}

/// One packet of a synthetic file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SynthPacket {
    pub track: u64,
    /// Absolute timestamp in ticks.
    pub ts: i64,
    pub key: bool,
    pub data: Vec<u8>,
    /// Written as a BlockGroup with this BlockDuration; otherwise a SimpleBlock.
    pub group_duration: Option<u64>,
    /// The block's lacing bits (0 none, 1 Xiph, 2 fixed, 3 EBML); `data`
    /// then holds the lace header and frames as stored.
    pub lacing: u8,
}

impl SynthPacket {
    pub fn simple(track: u64, ts: i64, key: bool, data: Vec<u8>) -> Self {
        Self {
            track,
            ts,
            key,
            data,
            group_duration: None,
            lacing: 0,
        }
    }
}

/// A minimal HEVC configuration record (hvcC) with no parameter set
/// arrays: version 1, Main 10 at `level_idc`, `length_size`-byte NAL
/// lengths (1, 2 or 4).
pub fn hevcc(length_size: usize, level_idc: u8) -> Vec<u8> {
    let mut h = vec![0u8; 23];
    h[0] = 1; // configurationVersion
    h[1] = 2; // general_profile_idc: Main 10
    h[12] = level_idc;
    h[13] = 0xF0; // min_spatial_segmentation_idc, reserved bits set
    h[15] = 0xFC; // parallelismType
    h[16] = 0xFD; // chroma_format_idc 4:2:0
    h[17] = 0xFA; // bit_depth_luma_minus8 2
    h[18] = 0xFA; // bit_depth_chroma_minus8 2
    h[21] = 0x0C | ((length_size as u8).wrapping_sub(1) & 3);
    h
}

/// NAL units as a length-prefixed HEVC sample, each length `size` bytes.
pub fn length_prefixed(nals: &[Vec<u8>], size: usize) -> Vec<u8> {
    let mut out = vec![];
    for n in nals {
        out.extend_from_slice(&(n.len() as u64).to_be_bytes()[8 - size..]);
        out.extend_from_slice(n);
    }
    out
}

/// Deterministic opaque packet bytes for packet `index` of `track`.
pub fn packet_bytes(track: u64, index: u64, len: usize) -> Vec<u8> {
    let mut x = (track << 40) ^ index.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 24) as u8
        })
        .collect()
}

/// The header of a synthetic file.
#[derive(Debug, Clone, Default)]
pub struct SynthFile {
    /// TimestampScale; 0 writes none (the 1 ms default applies).
    pub scale: u64,
    pub title: Option<String>,
    pub tracks: Vec<SynthTrack>,
    /// A Chapters payload.
    pub chapters: Option<Vec<u8>>,
    /// A Tags payload.
    pub tags: Option<Vec<u8>>,
    /// (file name, media type, data, uid).
    pub attachments: Vec<(String, String, Vec<u8>, u64)>,
    /// Write the Segment with a known size (otherwise unknown, as a muxer
    /// writing to a pipe does). Clusters always have known sizes.
    pub sized_segment: bool,
    /// Start a new cluster once one spans this many ticks; `None` splits
    /// only at video key frames and where a cluster runs out of room.
    pub cluster_ticks: Option<i64>,
}

impl SynthFile {
    /// The whole file in memory.
    pub fn to_bytes(&self, packets: &[SynthPacket]) -> Vec<u8> {
        let mut body = vec![];
        self.write_body(packets.iter().cloned(), &mut body)
            .expect("writing to memory");
        let mut out = self.ebml_head();
        ebml::put_id(&mut out, id::SEGMENT);
        if self.sized_segment {
            ebml::put_size(&mut out, body.len() as u64);
        } else {
            out.extend_from_slice(&ebml::SIZE8_UNKNOWN);
        }
        out.extend_from_slice(&body);
        out
    }

    /// The whole file in memory, with a SeekHead before the Info that names
    /// Cues written after the last cluster, as a muxer does. Each cluster
    /// that starts with a key block of a video track gets a cue for that
    /// block; a file with no video track gets one for every cluster.
    pub fn to_bytes_with_cues(&self, packets: &[SynthPacket]) -> Vec<u8> {
        let mut body = vec![];
        self.write_body(packets.iter().cloned(), &mut body)
            .expect("writing to memory");
        let video: Vec<u64> = self
            .tracks
            .iter()
            .filter(|t| t.kind == 1)
            .map(|t| t.number)
            .collect();
        // A SeekHead of one Seek whose position takes eight bytes.
        let seek_head = |cues_pos: u64| {
            let mut seek = vec![];
            ebml::put_elem(&mut seek, id::SEEK_ID, &id::CUES.to_be_bytes());
            ebml::put_id(&mut seek, id::SEEK_POSITION);
            ebml::put_size(&mut seek, 8);
            seek.extend_from_slice(&cues_pos.to_be_bytes());
            let mut head = vec![];
            ebml::put_elem(&mut head, id::SEEK, &seek);
            let mut out = vec![];
            ebml::put_elem(&mut out, id::SEEK_HEAD, &head);
            out
        };
        let lead = seek_head(0).len() as u64;
        let mut cues = vec![];
        let mut at = 0usize;
        for child in ebml::children(&body) {
            let (eid, payload) = child.expect("a written body");
            let start = at;
            at = payload.as_ptr() as usize - body.as_ptr() as usize + payload.len();
            if eid != id::CLUSTER {
                continue;
            }
            let mut cts = 0i64;
            let mut first = None;
            for c in ebml::children(payload) {
                let (cid, p) = c.expect("a written cluster");
                if cid == id::CLUSTER_TIMESTAMP {
                    cts = ebml::parse_uint(p).unwrap_or(0) as i64;
                } else if cid == id::SIMPLE_BLOCK || cid == id::BLOCK_GROUP {
                    let block = if cid == id::SIMPLE_BLOCK {
                        Some((p, None))
                    } else {
                        ebml::child(p, id::BLOCK).ok().flatten().map(|b| {
                            let unreferenced =
                                ebml::child(p, id::REFERENCE_BLOCK).ok().flatten().is_none();
                            (b, Some(unreferenced))
                        })
                    };
                    first = block.and_then(|(b, group_key)| {
                        let (track, n) = ebml::parse_size(b)?;
                        let rel = i16::from_be_bytes([*b.get(n)?, *b.get(n + 1)?]);
                        let key = group_key.unwrap_or(b.get(n + 2)? & 0x80 != 0);
                        Some((track, cts + i64::from(rel), key))
                    });
                    break;
                }
            }
            let Some((track, ts, key)) = first else {
                continue;
            };
            if !video.is_empty() && !(key && video.contains(&track)) {
                continue;
            }
            let mut positions = vec![];
            ebml::put_uint(&mut positions, id::CUE_TRACK, track);
            ebml::put_uint(
                &mut positions,
                id::CUE_CLUSTER_POSITION,
                lead + start as u64,
            );
            let mut point = vec![];
            ebml::put_uint(&mut point, id::CUE_TIME, ts.max(0) as u64);
            ebml::put_elem(&mut point, id::CUE_TRACK_POSITIONS, &positions);
            ebml::put_elem(&mut cues, id::CUE_POINT, &point);
        }
        let mut segment = seek_head(lead + body.len() as u64);
        segment.extend_from_slice(&body);
        ebml::put_elem(&mut segment, id::CUES, &cues);
        let mut out = self.ebml_head();
        ebml::put_elem(&mut out, id::SEGMENT, &segment);
        out
    }

    /// Streams the file with an unknown-size Segment, one cluster in
    /// memory at a time.
    pub fn write_stream(
        &self,
        packets: impl Iterator<Item = SynthPacket>,
        w: &mut impl Write,
    ) -> io::Result<()> {
        let mut head = self.ebml_head();
        ebml::put_id(&mut head, id::SEGMENT);
        head.extend_from_slice(&ebml::SIZE8_UNKNOWN);
        w.write_all(&head)?;
        self.write_body(packets, w)
    }

    fn ebml_head(&self) -> Vec<u8> {
        let mut h = vec![];
        ebml::put_uint(&mut h, id::EBML_VERSION, 1);
        ebml::put_uint(&mut h, id::EBML_READ_VERSION, 1);
        ebml::put_uint(&mut h, id::EBML_MAX_ID_LENGTH, 4);
        ebml::put_uint(&mut h, id::EBML_MAX_SIZE_LENGTH, 8);
        ebml::put_elem(&mut h, id::DOC_TYPE, b"matroska");
        ebml::put_uint(&mut h, id::DOC_TYPE_VERSION, 4);
        ebml::put_uint(&mut h, id::DOC_TYPE_READ_VERSION, 2);
        let mut out = vec![];
        ebml::put_elem(&mut out, id::EBML, &h);
        out
    }

    fn write_body(
        &self,
        packets: impl Iterator<Item = SynthPacket>,
        w: &mut impl Write,
    ) -> io::Result<()> {
        let mut out = vec![];
        let mut info = vec![];
        if self.scale != 0 {
            ebml::put_uint(&mut info, id::TIMESTAMP_SCALE, self.scale);
        }
        if let Some(t) = &self.title {
            ebml::put_elem(&mut info, id::TITLE, t.as_bytes());
        }
        ebml::put_elem(&mut info, id::MUXING_APP, b"synthetic");
        ebml::put_elem(&mut out, id::INFO, &info);
        let mut tracks = vec![];
        for t in &self.tracks {
            ebml::put_elem(&mut tracks, id::TRACK_ENTRY, &t.entry());
        }
        ebml::put_elem(&mut out, id::TRACKS, &tracks);
        if let Some(c) = &self.chapters {
            ebml::put_elem(&mut out, id::CHAPTERS, c);
        }
        if let Some(t) = &self.tags {
            ebml::put_elem(&mut out, id::TAGS, t);
        }
        if !self.attachments.is_empty() {
            let mut a = vec![];
            for (name, mime, data, uid) in &self.attachments {
                let mut f = vec![];
                ebml::put_elem(&mut f, id::FILE_NAME, name.as_bytes());
                ebml::put_elem(&mut f, id::FILE_MEDIA_TYPE, mime.as_bytes());
                ebml::put_elem(&mut f, id::FILE_DATA, data);
                ebml::put_uint(&mut f, id::FILE_UID, *uid);
                ebml::put_elem(&mut a, id::ATTACHED_FILE, &f);
            }
            ebml::put_elem(&mut out, id::ATTACHMENTS, &a);
        }
        w.write_all(&out)?;
        let video: Vec<u64> = self
            .tracks
            .iter()
            .filter(|t| t.kind == 1)
            .map(|t| t.number)
            .collect();
        let mut cluster: Option<(i64, Vec<u8>)> = None;
        for p in packets {
            let new = match &cluster {
                None => true,
                Some((cts, body)) => {
                    let rel = p.ts - cts;
                    (p.key && video.contains(&p.track) && body.len() > 12)
                        || !(-32768..=32767).contains(&rel)
                        || self.cluster_ticks.is_some_and(|t| rel >= t)
                        || body.len() > (2 << 20)
                }
            };
            if new {
                if let Some((_, body)) = cluster.take() {
                    let mut c = vec![];
                    ebml::put_elem(&mut c, id::CLUSTER, &body);
                    w.write_all(&c)?;
                }
                let cts = p.ts.max(0);
                let mut body = vec![];
                ebml::put_uint(&mut body, id::CLUSTER_TIMESTAMP, cts as u64);
                cluster = Some((cts, body));
            }
            let Some((cts, body)) = cluster.as_mut() else {
                continue;
            };
            let mut head = vec![];
            ebml::put_size(&mut head, p.track);
            head.extend_from_slice(&((p.ts - *cts) as i16).to_be_bytes());
            match p.group_duration {
                None => {
                    head.push(if p.key { 0x80 } else { 0 } | (p.lacing & 3) << 1);
                    head.extend_from_slice(&p.data);
                    ebml::put_elem(body, id::SIMPLE_BLOCK, &head);
                }
                Some(d) => {
                    head.push((p.lacing & 3) << 1);
                    head.extend_from_slice(&p.data);
                    let mut g = vec![];
                    ebml::put_elem(&mut g, id::BLOCK, &head);
                    ebml::put_uint(&mut g, id::BLOCK_DURATION, d);
                    if !p.key {
                        ebml::put_elem(&mut g, id::REFERENCE_BLOCK, &[0xFF]);
                    }
                    ebml::put_elem(body, id::BLOCK_GROUP, &g);
                }
            }
        }
        if let Some((_, body)) = cluster.take() {
            let mut c = vec![];
            ebml::put_elem(&mut c, id::CLUSTER, &body);
            w.write_all(&c)?;
        }
        Ok(())
    }
}

/// A Chapters payload with one edition: (uid, start ns) per chapter.
pub fn chapters(list: &[(u64, u64)]) -> Vec<u8> {
    let mut ed = vec![];
    for (uid, start) in list {
        let mut a = vec![];
        ebml::put_uint(&mut a, id::CHAPTER_UID, *uid);
        ebml::put_uint(&mut a, id::CHAPTER_TIME_START, *start);
        ebml::put_elem(&mut ed, id::CHAPTER_ATOM, &a);
    }
    let mut out = vec![];
    ebml::put_elem(&mut out, id::EDITION_ENTRY, &ed);
    out
}

/// A Tags payload: one tag per (track uid, name, value); uid 0 is global.
pub fn tags(list: &[(u64, &str, &str)]) -> Vec<u8> {
    let mut out = vec![];
    for (uid, name, value) in list {
        let mut tg = vec![];
        if *uid == 0 {
            ebml::put_uint(&mut tg, id::TARGET_TYPE_VALUE, 50);
        } else {
            ebml::put_uint(&mut tg, id::TAG_TRACK_UID, *uid);
        }
        let mut s = vec![];
        ebml::put_elem(&mut s, id::TAG_NAME, name.as_bytes());
        ebml::put_elem(&mut s, id::TAG_STRING, value.as_bytes());
        let mut t = vec![];
        ebml::put_elem(&mut t, id::TARGETS, &tg);
        ebml::put_elem(&mut t, id::SIMPLE_TAG, &s);
        ebml::put_elem(&mut out, id::TAG, &t);
    }
    out
}

/// A packet read back from a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadPacket {
    pub track: u64,
    pub ts: i64,
    pub key: bool,
    pub data: Vec<u8>,
    pub duration: Option<u64>,
}

/// Calls `f` with every packet of a Matroska stream, in file order,
/// holding one packet at a time.
pub fn for_each_packet(
    r: impl std::io::Read,
    mut f: impl FnMut(ReadPacket),
) -> Result<(), JoinError> {
    let input = crate::InputRef::Segment(0);
    let mut reader = crate::reader::MkvReader::open(r, &crate::JoinLimits::default())
        .map_err(|e| e.with(input))?;
    while let Some(b) = reader.next_block().map_err(|e| e.with(input))? {
        f(ReadPacket {
            track: b.track,
            ts: b.ts,
            key: b.key,
            data: b.data().to_vec(),
            duration: b.duration,
        });
    }
    Ok(())
}

/// Every packet of a Matroska file, in file order, read with the join's
/// own reader.
pub fn read_packets(bytes: &[u8]) -> Result<Vec<ReadPacket>, JoinError> {
    let (_, blocks) = crate::reader::read_all(bytes)?;
    Ok(blocks
        .into_iter()
        .map(|b| ReadPacket {
            track: b.track,
            ts: b.ts,
            key: b.key,
            data: b.data().to_vec(),
            duration: b.duration,
        })
        .collect())
}
