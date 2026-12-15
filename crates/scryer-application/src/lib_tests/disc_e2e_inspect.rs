//! A read of a placed Matroska file for the end-to-end disc test, made with
//! its own small EBML walk rather than the join's reader, so the join is not
//! checked by itself. It keeps every video presentation time and every audio
//! block start, the chapters, and, per video frame, whether it carries a
//! Dolby Vision RPU (HEVC NAL 62, or an AV1 ITU-T T.35 metadata OBU with the
//! Dolby provider codes) and an enhancement layer (HEVC NAL 63).
//!
//! Only test code reads with it; it reads the file front to back once.

use std::collections::BTreeMap;
use std::io::{BufReader, Read};
use std::path::Path;

const EBML: u32 = 0x1A45_DFA3;
const SEGMENT: u32 = 0x1853_8067;
const INFO: u32 = 0x1549_A966;
const TIMESTAMP_SCALE: u32 = 0x2A_D7B1;
const TRACKS: u32 = 0x1654_AE6B;
const TRACK_ENTRY: u32 = 0xAE;
const TRACK_NUMBER: u32 = 0xD7;
const TRACK_TYPE: u32 = 0x83;
const CODEC_ID: u32 = 0x86;
const CODEC_PRIVATE: u32 = 0x63A2;
const LANGUAGE: u32 = 0x22_B59C;
const DEFAULT_DURATION: u32 = 0x23_E383;
const FLAG_DEFAULT: u32 = 0x88;
const FLAG_FORCED: u32 = 0x55AA;
const BLOCK_ADDITION_MAPPING: u32 = 0x41E4;
const BLOCK_ADD_ID_TYPE: u32 = 0x41E7;
const BLOCK_ADD_ID_EXTRA_DATA: u32 = 0x41ED;
const CHAPTERS: u32 = 0x1043_A770;
const EDITION_ENTRY: u32 = 0x45B9;
const CHAPTER_ATOM: u32 = 0xB6;
const CHAPTER_TIME_START: u32 = 0x91;
const CLUSTER: u32 = 0x1F43_B675;
const CLUSTER_TIMESTAMP: u32 = 0xE7;
const SIMPLE_BLOCK: u32 = 0xA3;
const BLOCK_GROUP: u32 = 0xA0;
const BLOCK: u32 = 0xA1;
const BLOCK_ADDITIONS: u32 = 0x75A1;

const TYPE_VIDEO: u64 = 1;
const TYPE_AUDIO: u64 = 2;
const TYPE_SUBTITLE: u64 = 17;

/// One track's entry and what its blocks showed.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub(super) struct Track {
    pub number: u64,
    pub kind: u64,
    pub codec_id: String,
    pub language: Option<String>,
    pub default: Option<bool>,
    pub forced: Option<bool>,
    pub default_duration_ns: Option<u64>,
    /// The av1C bit depth (8, 10 or 12), for AV1.
    pub av1_bit_depth: Option<u8>,
    /// Each BlockAdditionMapping: its type as four characters and its
    /// Dolby Vision profile, level and layer flags when it is one.
    pub mappings: Vec<String>,
    pub dv_profile: Option<u8>,
    pub blocks: u64,
    pub laced_blocks: u64,
    pub key_blocks: u64,
    /// Video frames with a Dolby Vision RPU, and with an enhancement layer.
    pub rpu_frames: u64,
    pub el_frames: u64,
    /// Blocks in a BlockGroup with BlockAdditions.
    pub addition_blocks: u64,
    #[serde(skip)]
    pub times: Vec<i64>,
}

/// What the walk read.
#[derive(Debug, Default)]
pub(super) struct Inspected {
    pub timestamp_scale: u64,
    pub tracks: BTreeMap<u64, Track>,
    /// Top-level chapter starts of the first edition, in ns.
    pub chapters_ns: Vec<u64>,
}

struct Walk {
    r: BufReader<std::fs::File>,
    pos: u64,
}

impl Walk {
    fn byte(&mut self) -> std::io::Result<u8> {
        let mut b = [0u8; 1];
        self.r.read_exact(&mut b)?;
        self.pos += 1;
        Ok(b[0])
    }

    fn id(&mut self) -> std::io::Result<u32> {
        let first = self.byte()?;
        let len = first.leading_zeros() + 1;
        if len > 4 {
            return Err(bad("an element id longer than four bytes"));
        }
        let mut id = u32::from(first);
        for _ in 1..len {
            id = (id << 8) | u32::from(self.byte()?);
        }
        Ok(id)
    }

    /// The element size; `None` for the unknown size.
    fn size(&mut self) -> std::io::Result<Option<u64>> {
        let first = self.byte()?;
        let len = first.leading_zeros() + 1;
        if len > 8 {
            return Err(bad("an element size longer than eight bytes"));
        }
        let mask = if len == 8 { 0 } else { 0xFFu8 >> len };
        let mut value = u64::from(first & mask);
        let mut all_ones = (first & mask) == mask;
        for _ in 1..len {
            let b = self.byte()?;
            all_ones &= b == 0xFF;
            value = (value << 8) | u64::from(b);
        }
        Ok((!all_ones).then_some(value))
    }

    fn known_size(&mut self) -> std::io::Result<u64> {
        self.size()?
            .ok_or_else(|| bad("an unknown size where a size is needed"))
    }

    fn bytes(&mut self, len: u64) -> std::io::Result<Vec<u8>> {
        if len > 64 << 20 {
            return Err(bad("an element larger than 64 MiB"));
        }
        let mut buf = vec![0u8; len as usize];
        self.r.read_exact(&mut buf)?;
        self.pos += len;
        Ok(buf)
    }

    /// Skips within the buffer when it can, so a run of small skipped
    /// blocks does not drop and refill it.
    fn skip(&mut self, len: u64) -> std::io::Result<()> {
        self.r.seek_relative(len as i64)?;
        self.pos += len;
        Ok(())
    }
}

fn bad(what: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, what.to_string())
}

fn uint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0u64, |acc, b| (acc << 8) | u64::from(*b))
}

/// The children of a master element held whole in memory.
fn children(mut bytes: &[u8]) -> Vec<(u32, &[u8])> {
    let mut out = Vec::new();
    let vint = |bytes: &[u8], id: bool| -> Option<(u64, usize)> {
        let first = *bytes.first()?;
        let len = first.leading_zeros() as usize + 1;
        if len > 8 || bytes.len() < len {
            return None;
        }
        let mut value = if id {
            u64::from(first)
        } else {
            u64::from(first & (0xFFu8.checked_shr(len as u32).unwrap_or(0)))
        };
        for b in &bytes[1..len] {
            value = (value << 8) | u64::from(*b);
        }
        Some((value, len))
    };
    while let Some((id, id_len)) = vint(bytes, true) {
        let Some((size, size_len)) = vint(&bytes[id_len..], false) else {
            break;
        };
        let start = id_len + size_len;
        let end = start.saturating_add(size as usize).min(bytes.len());
        out.push((id as u32, &bytes[start..end]));
        bytes = &bytes[end..];
    }
    out
}

fn track_entry(bytes: &[u8]) -> Track {
    let mut track = Track::default();
    for (id, data) in children(bytes) {
        match id {
            TRACK_NUMBER => track.number = uint(data),
            TRACK_TYPE => track.kind = uint(data),
            CODEC_ID => track.codec_id = String::from_utf8_lossy(data).into_owned(),
            LANGUAGE => track.language = Some(String::from_utf8_lossy(data).into_owned()),
            FLAG_DEFAULT => track.default = Some(uint(data) != 0),
            FLAG_FORCED => track.forced = Some(uint(data) != 0),
            DEFAULT_DURATION => track.default_duration_ns = Some(uint(data)),
            CODEC_PRIVATE if data.len() >= 3 && data[0] == 0x81 => {
                // av1C: high_bitdepth and twelve_bit in its third byte.
                let high = data[2] & 0x40 != 0;
                let twelve = data[2] & 0x20 != 0;
                track.av1_bit_depth = Some(match (high, twelve) {
                    (true, true) => 12,
                    (true, false) => 10,
                    _ => 8,
                });
            }
            BLOCK_ADDITION_MAPPING => {
                let mut kind = String::new();
                let mut extra: &[u8] = &[];
                for (id, data) in children(data) {
                    match id {
                        BLOCK_ADD_ID_TYPE => {
                            kind = String::from_utf8_lossy(&(uint(data) as u32).to_be_bytes())
                                .into_owned();
                        }
                        BLOCK_ADD_ID_EXTRA_DATA => extra = data,
                        _ => {}
                    }
                }
                if kind.starts_with("dv") && extra.len() >= 5 {
                    let profile = extra[2] >> 1;
                    let level = ((extra[2] & 1) << 5) | (extra[3] >> 3);
                    track.dv_profile = Some(profile);
                    kind = format!(
                        "{kind} profile {profile} level {level} rpu {} el {} bl {} compatibility {}",
                        extra[3] & 4 != 0,
                        extra[3] & 2 != 0,
                        extra[3] & 1 != 0,
                        extra[4] >> 4
                    );
                }
                track.mappings.push(kind);
            }
            _ => {}
        }
    }
    track
}

/// Whether one AV1 temporal unit carries a Dolby Vision RPU: a metadata OBU
/// of type ITU-T T.35 with country code 0xB5, provider 0x003B and oriented
/// code 0x00000800.
fn av1_has_dovi(mut data: &[u8]) -> bool {
    let leb = |bytes: &[u8]| -> Option<(u64, usize)> {
        let mut value = 0u64;
        for (at, b) in bytes.iter().take(8).enumerate() {
            value |= u64::from(b & 0x7F) << (7 * at);
            if b & 0x80 == 0 {
                return Some((value, at + 1));
            }
        }
        None
    };
    while let Some(&header) = data.first() {
        let obu_type = (header >> 3) & 0x0F;
        let extension = header & 0x04 != 0;
        let has_size = header & 0x02 != 0;
        let mut at = 1 + usize::from(extension);
        let size = if has_size {
            let Some((size, len)) = data.get(at..).and_then(leb) else {
                return false;
            };
            at += len;
            size as usize
        } else {
            data.len().saturating_sub(at)
        };
        let Some(payload) = data.get(at..at.saturating_add(size)) else {
            return false;
        };
        if obu_type == 5
            && let Some((metadata_type, len)) = leb(payload)
            && metadata_type == 4
            && payload.get(len..len + 7) == Some(&[0xB5, 0x00, 0x3B, 0x00, 0x00, 0x08, 0x00])
        {
            return true;
        }
        data = &data[at + size..];
    }
    false
}

/// The HEVC NAL unit types of one length-prefixed access unit.
fn hevc_nal_types(mut data: &[u8], length_size: usize) -> Vec<u8> {
    let mut types = Vec::new();
    while data.len() > length_size {
        let len = uint(&data[..length_size]) as usize;
        let Some(nal) = data.get(length_size..length_size + len) else {
            break;
        };
        if let Some(first) = nal.first() {
            types.push((first >> 1) & 0x3F);
        }
        data = &data[length_size + len..];
    }
    types
}

/// Reads `path` front to back.
pub(super) fn inspect(path: &Path) -> std::io::Result<Inspected> {
    let file = std::fs::File::open(path)?;
    let mut walk = Walk {
        r: BufReader::with_capacity(8 << 20, file),
        pos: 0,
    };
    let mut out = Inspected {
        timestamp_scale: 1_000_000,
        ..Inspected::default()
    };
    if walk.id()? != EBML {
        return Err(bad("not an EBML file"));
    }
    let header = walk.known_size()?;
    walk.skip(header)?;
    if walk.id()? != SEGMENT {
        return Err(bad("no Segment"));
    }
    let segment_end = walk.size()?.map(|size| walk.pos + size);
    let mut hevc_length_size = 4usize;
    let mut payload = Vec::new();
    loop {
        if segment_end.is_some_and(|end| walk.pos >= end) {
            break;
        }
        let id = match walk.id() {
            Ok(id) => id,
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(error) => return Err(error),
        };
        let size = walk.known_size()?;
        match id {
            INFO => {
                let bytes = walk.bytes(size)?;
                for (id, data) in children(&bytes) {
                    if id == TIMESTAMP_SCALE {
                        out.timestamp_scale = uint(data);
                    }
                }
            }
            TRACKS => {
                let bytes = walk.bytes(size)?;
                for (id, data) in children(&bytes) {
                    if id == TRACK_ENTRY {
                        let track = track_entry(data);
                        if track.codec_id == "V_MPEGH/ISO/HEVC" {
                            for (id, private) in children(data) {
                                if id == CODEC_PRIVATE && private.len() > 21 {
                                    hevc_length_size = usize::from(private[21] & 3) + 1;
                                }
                            }
                        }
                        out.tracks.insert(track.number, track);
                    }
                }
            }
            CHAPTERS => {
                let bytes = walk.bytes(size)?;
                if let Some((_, edition)) = children(&bytes)
                    .into_iter()
                    .find(|(id, _)| *id == EDITION_ENTRY)
                {
                    for (id, atom) in children(edition) {
                        if id == CHAPTER_ATOM {
                            for (id, data) in children(atom) {
                                if id == CHAPTER_TIME_START {
                                    out.chapters_ns.push(uint(data));
                                }
                            }
                        }
                    }
                }
            }
            CLUSTER => {
                let end = walk.pos + size;
                let mut cluster_ts = 0i64;
                while walk.pos < end {
                    let id = walk.id()?;
                    let size = walk.known_size()?;
                    match id {
                        CLUSTER_TIMESTAMP => cluster_ts = uint(&walk.bytes(size)?) as i64,
                        SIMPLE_BLOCK => {
                            block(
                                &mut walk,
                                &mut out,
                                size,
                                cluster_ts,
                                true,
                                hevc_length_size,
                                &mut payload,
                            )?;
                        }
                        BLOCK_GROUP => {
                            let group_end = walk.pos + size;
                            let mut group_track = None;
                            while walk.pos < group_end {
                                let id = walk.id()?;
                                let size = walk.known_size()?;
                                if id == BLOCK_ADDITIONS {
                                    if let Some(track) =
                                        group_track.and_then(|number| out.tracks.get_mut(&number))
                                    {
                                        track.addition_blocks += 1;
                                    }
                                    walk.skip(size)?;
                                } else if id == BLOCK {
                                    group_track = block(
                                        &mut walk,
                                        &mut out,
                                        size,
                                        cluster_ts,
                                        false,
                                        hevc_length_size,
                                        &mut payload,
                                    )?;
                                } else {
                                    walk.skip(size)?;
                                }
                            }
                        }
                        _ => walk.skip(size)?,
                    }
                }
            }
            _ => walk.skip(size)?,
        }
    }
    Ok(out)
}

fn block(
    walk: &mut Walk,
    out: &mut Inspected,
    size: u64,
    cluster_ts: i64,
    simple: bool,
    hevc_length_size: usize,
    payload: &mut Vec<u8>,
) -> std::io::Result<Option<u64>> {
    let start = walk.pos;
    let first = walk.byte()?;
    let len = first.leading_zeros() + 1;
    let mut number = u64::from(first & (0xFFu8.checked_shr(len).unwrap_or(0)));
    for _ in 1..len {
        number = (number << 8) | u64::from(walk.byte()?);
    }
    let relative = i16::from_be_bytes([walk.byte()?, walk.byte()?]);
    let flags = walk.byte()?;
    let rest = size - (walk.pos - start);
    let Some(track) = out.tracks.get_mut(&number) else {
        walk.skip(rest)?;
        return Ok(None);
    };
    let ts = cluster_ts + i64::from(relative);
    track.blocks += 1;
    if simple && flags & 0x80 != 0 {
        track.key_blocks += 1;
    }
    if flags & 0x06 != 0 {
        track.laced_blocks += 1;
    }
    match track.kind {
        TYPE_VIDEO => {
            track.times.push(ts);
            payload.clear();
            payload.resize(rest as usize, 0);
            walk.r.read_exact(&mut payload[..])?;
            walk.pos += rest;
            if track.codec_id == "V_AV1" {
                if av1_has_dovi(payload) {
                    track.rpu_frames += 1;
                }
            } else if track.codec_id == "V_MPEGH/ISO/HEVC" {
                let types = hevc_nal_types(payload, hevc_length_size);
                if types.contains(&62) {
                    track.rpu_frames += 1;
                }
                if types.contains(&63) {
                    track.el_frames += 1;
                }
            }
        }
        TYPE_AUDIO | TYPE_SUBTITLE => {
            track.times.push(ts);
            walk.skip(rest)?;
        }
        _ => walk.skip(rest)?,
    }
    Ok(Some(number))
}

/// One seam's measured gaps, in ms: video as the step between the frames
/// either side less one frame, audio as the step between the blocks either
/// side less the track's mean block step before the seam, and on the
/// output grid as that step less the step before it (the rounded duration
/// of the last block kept).
#[derive(Debug, serde::Serialize)]
pub(super) struct SeamGaps {
    pub seam: usize,
    pub at_ms: f64,
    pub video_ms: Option<f64>,
    pub audio_ms: Vec<Option<f64>>,
    pub audio_grid_ms: Vec<Option<f64>>,
}

/// One video frame in the file's ticks: the track's DefaultDuration, or
/// without one the mean step of its presentation times.
pub(super) fn frame_ticks(video: &Track, timestamp_scale: u64) -> Option<f64> {
    if let Some(ns) = video.default_duration_ns {
        return Some(ns as f64 / timestamp_scale as f64);
    }
    let first = video.times.iter().min()?;
    let last = video.times.iter().max()?;
    (video.times.len() > 1).then(|| (last - first) as f64 / (video.times.len() - 1) as f64)
}

/// The first index of `sorted` at or after `at` less half a tick.
fn first_at(sorted: &[i64], at_ticks: f64) -> usize {
    sorted.partition_point(|ts| (*ts as f64) < at_ticks - 0.5)
}

/// The gaps at each seam `seams_ns` (the title's start excluded).
pub(super) fn seam_gaps(file: &Inspected, seams_ns: &[f64]) -> Vec<SeamGaps> {
    let tick_ms = file.timestamp_scale as f64 / 1e6;
    let video = file.tracks.values().find(|track| track.kind == TYPE_VIDEO);
    let mut video_times = video.map(|track| track.times.clone()).unwrap_or_default();
    video_times.sort_unstable();
    let frame_ticks = video.and_then(|track| frame_ticks(track, file.timestamp_scale));
    let audio: Vec<&Track> = file
        .tracks
        .values()
        .filter(|track| track.kind == TYPE_AUDIO)
        .collect();
    seams_ns
        .iter()
        .enumerate()
        .map(|(seam, at_ns)| {
            let at = at_ns / file.timestamp_scale as f64;
            let video_ms = frame_ticks.and_then(|frame| {
                let i = first_at(&video_times, at);
                (i > 0 && i < video_times.len())
                    .then(|| ((video_times[i] - video_times[i - 1]) as f64 - frame) * tick_ms)
            });
            let audio_grid_ms = audio
                .iter()
                .map(|track| {
                    let times = &track.times;
                    let i = first_at(times, at);
                    (i > 1 && i < times.len()).then(|| {
                        ((times[i] - times[i - 1]) - (times[i - 1] - times[i - 2])) as f64 * tick_ms
                    })
                })
                .collect();
            let audio_ms = audio
                .iter()
                .map(|track| {
                    let times = &track.times;
                    let i = first_at(times, at);
                    const WINDOW: usize = 256;
                    (i > WINDOW && i < times.len()).then(|| {
                        let mean = (times[i - 1] - times[i - 1 - WINDOW]) as f64 / WINDOW as f64;
                        ((times[i] - times[i - 1]) as f64 - mean) * tick_ms
                    })
                })
                .collect();
            SeamGaps {
                seam: seam + 1,
                at_ms: at_ns / 1e6,
                video_ms,
                audio_ms,
                audio_grid_ms,
            }
        })
        .collect()
}

/// The video's presentation steps that are not one frame, each as
/// (presentation time in ms, step in ms); at most `limit`, and how many.
/// A step into the first frame at or after a seam of `seams_ns` is
/// regular within half a frame, the join's seam rule; every other step
/// within one tick.
pub(super) fn irregular_video_steps(
    file: &Inspected,
    seams_ns: &[f64],
    limit: usize,
) -> (usize, Vec<(f64, f64)>) {
    let Some(video) = file.tracks.values().find(|track| track.kind == TYPE_VIDEO) else {
        return (0, Vec::new());
    };
    let Some(frame) = frame_ticks(video, file.timestamp_scale) else {
        return (0, Vec::new());
    };
    let tick_ms = file.timestamp_scale as f64 / 1e6;
    let mut times = video.times.clone();
    times.sort_unstable();
    let seam_starts: std::collections::HashSet<usize> = seams_ns
        .iter()
        .map(|at_ns| first_at(&times, at_ns / file.timestamp_scale as f64))
        .collect();
    let mut count = 0;
    let mut listed = Vec::new();
    for (index, pair) in times.windows(2).enumerate() {
        let step = (pair[1] - pair[0]) as f64;
        // A step is regular when it is one frame to within one tick, the
        // rounding of each timestamp to the file's ticks; into a seam's
        // first frame, to within half a frame.
        let allowed = if seam_starts.contains(&(index + 1)) {
            frame / 2.0
        } else {
            1.0
        };
        if (step - frame).abs() > allowed {
            count += 1;
            if listed.len() < limit {
                listed.push((pair[0] as f64 * tick_ms, step * tick_ms));
            }
        }
    }
    (count, listed)
}

/// Per audio track, the steps between successive block starts that differ
/// from the track's mean step by more than `threshold_ms`, outside the seams:
/// (track number, count, first few as (time ms, step ms)), and the mean
/// step in ms.
#[allow(clippy::type_complexity)]
pub(super) fn audio_irregularities(
    file: &Inspected,
    threshold_ms: f64,
    limit: usize,
) -> Vec<(u64, f64, usize, Vec<(f64, f64)>)> {
    let tick_ms = file.timestamp_scale as f64 / 1e6;
    file.tracks
        .values()
        .filter(|track| track.kind == TYPE_AUDIO && track.times.len() > 1)
        .map(|track| {
            let times = &track.times;
            let mean = (times[times.len() - 1] - times[0]) as f64 / (times.len() - 1) as f64;
            let mut count = 0;
            let mut listed = Vec::new();
            for pair in times.windows(2) {
                let step = (pair[1] - pair[0]) as f64;
                if ((step - mean) * tick_ms).abs() > threshold_ms {
                    count += 1;
                    if listed.len() < limit {
                        listed.push((pair[0] as f64 * tick_ms, step * tick_ms));
                    }
                }
            }
            (track.number, mean * tick_ms, count, listed)
        })
        .collect()
}

/// A BLAKE3 over the sorted video presentation times, to compare two files'
/// frame timelines.
pub(super) fn video_timeline_digest(file: &Inspected) -> Option<(usize, String)> {
    let video = file
        .tracks
        .values()
        .find(|track| track.kind == TYPE_VIDEO)?;
    let mut times = video.times.clone();
    times.sort_unstable();
    let mut hasher = blake3::Hasher::new();
    for ts in &times {
        hasher.update(&ts.to_le_bytes());
    }
    Some((times.len(), hasher.finalize().to_hex().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_av1_unit_with_a_dolby_t35_metadata_obu_is_found() {
        // Temporal delimiter, then a metadata OBU of type T.35 (4) with the
        // Dolby codes, then a padding OBU.
        let metadata = [4u8, 0xB5, 0x00, 0x3B, 0x00, 0x00, 0x08, 0x00, 0x01];
        let mut unit = vec![0x12, 0x00];
        unit.push((5 << 3) | 0x02);
        unit.push(metadata.len() as u8);
        unit.extend_from_slice(&metadata);
        unit.extend_from_slice(&[(15 << 3) | 0x02, 1, 0]);
        assert!(av1_has_dovi(&unit));
        // A metadata OBU of another provider is not one.
        unit[6] = 0x3C;
        assert!(!av1_has_dovi(&unit));
    }

    #[test]
    fn hevc_nal_types_are_read_from_length_prefixed_units() {
        let unit = [0, 0, 0, 2, 62 << 1, 1, 0, 0, 0, 3, 63 << 1, 1, 9];
        assert_eq!(hevc_nal_types(&unit, 4), vec![62, 63]);
    }
}
