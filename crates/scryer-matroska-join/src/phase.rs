//! On which sample grid a resumed run's audio decoder starts, read from the
//! source's packets near where the run seeks.
//!
//! A run that goes on seeks the source a little before where an Opus
//! track's encoder restarts. The demuxer lands on the latest cue of the
//! default track at or before the seek, and the decoder starts at the
//! track's first key packet from there. The grid measured at the track's
//! start holds only while the packets keep one phase: a gap that is not a
//! whole number of packets moves every later packet off it. So the phase is
//! read again here, from the cue before the seek through the seam, and the
//! packets the decoder could start at must all share it.

use std::io::{Read, Seek, SeekFrom};

use crate::ebml::{self, UNKNOWN_SIZE, id};
use crate::error::{InputRef, JoinError};
use crate::grid::AudioGrid;
use crate::job::JoinLimits;
use crate::reader::{MkvReader, ReaderState};

/// Where a resumed run reads one audio track from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseRequest {
    /// The track's position in the source's track list.
    pub index: usize,
    /// Where the run seeks, in ms on the source's timeline.
    pub seek_ms: i64,
    /// The time of the first packet past what the decoder must reproduce,
    /// in ms: where the kept part of the converted track ends.
    pub seam_ms: i64,
    /// The track's grid, measured from its start.
    pub grid: AudioGrid,
}

/// Why no single phase was found for a resumed run's decoder.
#[derive(Debug, Clone, PartialEq)]
pub enum PhaseFailure {
    Unreadable(JoinError),
    /// No audio track at that position.
    NoSuchTrack,
    /// The source names no Cues, so where the demuxer lands is not known.
    NoCues,
    /// The packets the decoder could start at lie on different phases: a
    /// seek before the packet at `before_ms` starts it before the break.
    SeekEarlier {
        before_ms: i64,
    },
    /// Between the decoder's start and the seam, the packets move off their
    /// phase by less than a resampler corrects: the run would not follow
    /// the uninterrupted one there.
    SmallBreak,
    /// No key packet between where the decoder could start and the seam,
    /// or key packets off the track's key spacing.
    NoKey,
    /// The packets from the cue to the seam are more than the limits read.
    TooFar,
}

/// How much of the source is read.
#[derive(Debug, Clone, Copy)]
pub struct PhaseLimits {
    pub max_cues_bytes: u64,
    pub max_packets: usize,
    /// Read no further than this past the cue the read starts at.
    pub max_span_ms: i64,
}

impl Default for PhaseLimits {
    fn default() -> Self {
        Self {
            max_cues_bytes: 64 << 20,
            max_packets: 1 << 16,
            max_span_ms: 60_000,
        }
    }
}

/// How far before the seek the demuxer may land: a cue it picks for a seek
/// moved back for streams with delayed frames.
const LAND_BEFORE_MS: i64 = 200;
/// A step off the phase that a resampler pads or trims at once, in ms; a
/// smaller one it lets stand.
const HARD_STEP_MS: i64 = 20;

/// The key packet phase the decoder of the audio track at `req.index`
/// starts on when a run seeks to `req.seek_ms`: the `key_offset` of a grid
/// with the track's spacing and frame size. The track's own grid's phase is
/// kept when the packets near the seek still lie on it.
pub fn audio_phase<R: Read + Seek>(
    r: &mut R,
    req: &PhaseRequest,
    limits: &JoinLimits,
    phase: &PhaseLimits,
) -> Result<i64, PhaseFailure> {
    let input = InputRef::Source;
    let unreadable = |e: crate::reader::RawErr| PhaseFailure::Unreadable(e.with(input));
    let io = |e: std::io::Error| {
        PhaseFailure::Unreadable(JoinError::InputUnreadable {
            input,
            kind: e.kind(),
        })
    };
    r.seek(SeekFrom::Start(0)).map_err(io)?;
    let (header, state) = {
        let reader = MkvReader::open(&mut *r, limits).map_err(unreadable)?;
        (reader.header.clone(), reader.state())
    };
    let track = header
        .tracks
        .get(req.index)
        .ok_or(PhaseFailure::NoSuchTrack)?;
    if track.kind != 2 {
        return Err(PhaseFailure::NoSuchTrack);
    }
    let number = track.number;
    let scale = header.timestamp_scale.max(1) as i64;
    let ticks = |ms: i64| (ms as i128 * 1_000_000 / scale as i128) as i64;
    let to_ms = |t: i64| (t as i128 * scale as i128).div_euclid(1_000_000) as i64;
    let cues_at = header.cues_at.ok_or(PhaseFailure::NoCues)?;
    let cue_track = header
        .tracks
        .iter()
        .find(|t| t.kind == 1)
        .map_or(number, |t| t.number);
    let cues = read_cues(r, cues_at, header.segment_start, cue_track, phase)?;
    let seek = ticks(req.seek_ms);
    let latest = |t: i64| cues.iter().rev().find(|(time, _)| *time <= t).copied();
    let high = latest(seek);
    let low = latest(seek - ticks(LAND_BEFORE_MS));
    let (from_ts, from_pos) = match low {
        Some((time, pos)) => (time, pos),
        None => (i64::MIN, state.pos),
    };
    let until = high.map_or(i64::MIN, |(time, _)| time);
    r.seek(SeekFrom::Start(from_pos)).map_err(io)?;
    let mut reader = MkvReader::resume(
        &mut *r,
        limits,
        &ReaderState {
            pos: from_pos,
            in_cluster: false,
            cluster_end: None,
            cluster_ts: None,
            ..state
        },
    );
    let seam = ticks(req.seam_ms);
    let span = ticks(phase.max_span_ms);
    let mut packets: Vec<(Option<i64>, bool)> = Vec::new();
    // The first packet at or after the latest cue the demuxer may land on.
    let mut landed: Option<usize> = None;
    let mut first_ts: Option<i64> = None;
    loop {
        let Some(block) = reader.next_block().map_err(unreadable)? else {
            break;
        };
        if block.track != number || block.ts < from_ts {
            continue;
        }
        if block.ts - *first_ts.get_or_insert(block.ts) > span || packets.len() >= phase.max_packets
        {
            return Err(PhaseFailure::TooFar);
        }
        if landed.is_none() && block.ts >= until {
            landed = Some(packets.len());
        }
        let laced = block.flags & 0x06 != 0;
        let frames = if laced {
            block.data().first().map_or(1, |n| usize::from(*n) + 1)
        } else {
            1
        };
        packets.push((Some(block.ts), block.key));
        for _ in 1..frames {
            packets.push((None, false));
        }
        if block.ts > seam {
            break;
        }
    }
    let landed = landed.ok_or(PhaseFailure::NoKey)?;
    phase_of(&packets, landed, scale, 1_000_000_000, &req.grid).map_err(|failure| match failure {
        Phased::Failure(failure) => failure,
        Phased::BreakAt(index) => PhaseFailure::SeekEarlier {
            before_ms: packets[..index]
                .iter()
                .rev()
                .find_map(|(ts, _)| *ts)
                .map_or(req.seek_ms, to_ms),
        },
    })
}

/// The default track's cues: (time in ticks, cluster offset in the input),
/// by time. A file whose cues name none of that track gives all of them.
fn read_cues<R: Read + Seek>(
    r: &mut R,
    at: u64,
    segment_start: u64,
    track: u64,
    phase: &PhaseLimits,
) -> Result<Vec<(i64, u64)>, PhaseFailure> {
    let io = |e: std::io::Error| {
        PhaseFailure::Unreadable(JoinError::InputUnreadable {
            input: InputRef::Source,
            kind: e.kind(),
        })
    };
    r.seek(SeekFrom::Start(at)).map_err(io)?;
    let mut head = [0u8; 12];
    let mut got = 0;
    while got < head.len() {
        match r.read(&mut head[got..]) {
            Ok(0) => break,
            Ok(n) => got += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(io(e)),
        }
    }
    let head = &head[..got];
    let (eid, il) = ebml::parse_id(head).ok_or(PhaseFailure::NoCues)?;
    let (size, sl) = ebml::parse_size(&head[il..]).ok_or(PhaseFailure::NoCues)?;
    if eid != id::CUES || size == UNKNOWN_SIZE || size > phase.max_cues_bytes {
        return Err(PhaseFailure::NoCues);
    }
    r.seek(SeekFrom::Start(at + (il + sl) as u64)).map_err(io)?;
    let mut body = Vec::new();
    let read = (&mut *r).take(size).read_to_end(&mut body).map_err(io)?;
    if (read as u64) < size {
        return Err(PhaseFailure::NoCues);
    }
    let mut all = Vec::new();
    let mut own = Vec::new();
    for point in ebml::children(&body) {
        let Ok((eid, p)) = point else {
            return Err(PhaseFailure::NoCues);
        };
        if eid != id::CUE_POINT {
            continue;
        }
        let Some(time) = ebml::child(p, id::CUE_TIME)
            .ok()
            .flatten()
            .and_then(ebml::parse_uint)
            .and_then(|t| i64::try_from(t).ok())
        else {
            continue;
        };
        for positions in ebml::children(p).flatten() {
            if positions.0 != id::CUE_TRACK_POSITIONS {
                continue;
            }
            let uint = |want| {
                ebml::child(positions.1, want)
                    .ok()
                    .flatten()
                    .and_then(ebml::parse_uint)
            };
            let (Some(cue_track), Some(pos)) =
                (uint(id::CUE_TRACK), uint(id::CUE_CLUSTER_POSITION))
            else {
                continue;
            };
            let Some(pos) = segment_start.checked_add(pos) else {
                continue;
            };
            all.push((time, pos));
            if cue_track == track {
                own.push((time, pos));
            }
        }
    }
    let mut cues = if own.is_empty() { all } else { own };
    if cues.is_empty() {
        return Err(PhaseFailure::NoCues);
    }
    cues.sort_unstable();
    Ok(cues)
}

#[derive(Debug, PartialEq)]
pub(crate) enum Phased {
    Failure(PhaseFailure),
    /// The packets the decoder could start at break off one phase at this
    /// packet.
    BreakAt(usize),
}

/// The key phase of a packet list read from where the demuxer may land
/// first, with timestamps in ticks of `num / den` seconds. Packet 0 is the
/// first the demuxer may give, packet `landed` the first after the latest
/// cue it may land on; the decoder starts at the first key packet from
/// either. Every packet from 0 to the later start must lie on one phase,
/// within a tick. Past that, a step off the phase must be one a resampler
/// pads or trims at once, which the uninterrupted run then does the same.
pub(crate) fn phase_of(
    packets: &[(Option<i64>, bool)],
    landed: usize,
    num: i64,
    den: i64,
    grid: &AudioGrid,
) -> Result<i64, Phased> {
    let rate = grid.sample_rate;
    let frame = grid.frame;
    let spacing = grid.spacing;
    if frame <= 0 || spacing <= 0 || spacing % frame != 0 {
        return Err(Phased::Failure(PhaseFailure::NoKey));
    }
    let to_samples = |t: i64| {
        let n = 2 * t as i128 * num as i128 * rate as i128 + den as i128;
        n.div_euclid(2 * den as i128) as i64
    };
    // One whole tick in samples, plus one for the conversion.
    let tolerance = ((rate as i128 * num as i128 + den as i128 - 1) / den as i128) as i64 + 1;
    let hard = rate * HARD_STEP_MS / 1_000;
    let key_after = |from: usize| {
        packets[from..]
            .iter()
            .position(|(_, key)| *key)
            .map(|i| i + from)
    };
    let first_key = key_after(0).ok_or(Phased::Failure(PhaseFailure::NoKey))?;
    let last_start = key_after(landed.min(packets.len().saturating_sub(1)))
        .ok_or(Phased::Failure(PhaseFailure::NoKey))?;
    // Where packet `run_start` of the current run lies, as a range of samples.
    let (mut run_start, mut lo, mut hi) = (0usize, i64::MIN, i64::MAX);
    let mut start_range: Option<(i64, i64)> = None;
    for (index, (ts, _)) in packets.iter().enumerate() {
        let Some(ts) = ts else {
            continue;
        };
        let at = to_samples(*ts) - (index - run_start) as i64 * frame;
        let (new_lo, new_hi) = (lo.max(at - tolerance), hi.min(at + tolerance));
        if new_lo <= new_hi {
            (lo, hi) = (new_lo, new_hi);
        } else {
            if index <= last_start {
                return Err(Phased::BreakAt(index));
            }
            let expected = mid(lo, hi);
            if (at - expected).abs() <= hard + tolerance {
                return Err(Phased::Failure(PhaseFailure::SmallBreak));
            }
            start_range.get_or_insert((lo, hi));
            (run_start, lo, hi) = (
                index,
                to_samples(*ts) - tolerance,
                to_samples(*ts) + tolerance,
            );
        }
    }
    let (lo, hi) = start_range.unwrap_or((lo, hi));
    if lo > hi {
        return Err(Phased::Failure(PhaseFailure::NoKey));
    }
    // Every key the decoder could start at lies on the key spacing.
    let per_key = spacing / frame;
    let off_spacing = packets[first_key..=last_start]
        .iter()
        .enumerate()
        .any(|(i, (_, key))| *key && i as i64 % per_key != 0);
    if off_spacing {
        return Err(Phased::Failure(PhaseFailure::NoKey));
    }
    let key_lo = lo + first_key as i64 * frame;
    let key_hi = hi + first_key as i64 * frame;
    // The track's own grid, when one of its key places is in range.
    let own = grid.key_offset + (key_lo - grid.key_offset).div_euclid(spacing) * spacing;
    if [own, own + spacing]
        .iter()
        .any(|place| (key_lo..=key_hi).contains(place))
    {
        return Ok(grid.key_offset);
    }
    Ok(mid(key_lo, key_hi).rem_euclid(spacing))
}

fn mid(lo: i64, hi: i64) -> i64 {
    ((lo as i128 + hi as i128).div_euclid(2)) as i64
}

#[cfg(test)]
#[path = "phase_tests.rs"]
mod tests;
