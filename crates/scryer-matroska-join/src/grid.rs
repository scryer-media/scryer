//! Where a decoder can start in a Matroska source's audio track, measured
//! from the track's own packets.
//!
//! An encode that converts the track restarts the audio encoder a little
//! before where the kept part of the track ends. The decoder can start only
//! at a key packet, and its first frame must land on the source sample it
//! holds, so the restart needs the track's packet grid: how many samples a
//! packet holds, how far apart key packets lie, and where packet 0 starts.
//! Those are read from the packet list, never from a table of codecs.

use std::io::Read;

use crate::ebml::{self, id};
use crate::error::{InputRef, JoinError};
use crate::job::JoinLimits;
use crate::reader::MkvReader;

/// The resume grid of an audio track, in source samples on the source's
/// timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioGrid {
    pub sample_rate: i64,
    /// Key packets lie at `spacing * k + key_offset`.
    pub spacing: i64,
    pub key_offset: i64,
    /// Samples per packet.
    pub frame: i64,
    /// The first sample an encode of the track puts out: past the codec's
    /// delay, and not before the track's first packet.
    pub first_sample: i64,
}

/// Why a track's grid could not be measured.
#[derive(Debug, Clone, PartialEq)]
pub enum GridFailure {
    /// The source could not be read as Matroska.
    Unreadable(JoinError),
    /// No audio track at that position.
    NoSuchTrack,
    /// The track names no sample rate, or one that is not a whole number
    /// of samples per 20 ms.
    SampleRate,
    /// The packets read do not lie on one frame size, or hold no key
    /// packet, or too few carry a timestamp.
    NoGrid(&'static str),
    /// Key packets lie closer together than the timestamps place them.
    TooFine,
}

/// How much of the track is read: enough packets for the frame size and
/// the key spacing, and never past this much of the source.
#[derive(Debug, Clone, Copy)]
pub struct GridLimits {
    pub max_packets: usize,
    /// Read no packet later than this past the track's first one.
    pub max_span_ns: u64,
}

impl Default for GridLimits {
    fn default() -> Self {
        Self {
            max_packets: 4096,
            max_span_ns: 3_000_000_000,
        }
    }
}

/// The grid of the audio track at `index` in the source's track list (the
/// order ffmpeg numbers its streams in).
pub fn audio_grid<R: Read>(
    r: R,
    index: usize,
    limits: &JoinLimits,
    grid: &GridLimits,
) -> Result<AudioGrid, GridFailure> {
    let input = InputRef::Source;
    let mut reader =
        MkvReader::open(r, limits).map_err(|e| GridFailure::Unreadable(e.with(input)))?;
    let header = reader.header.clone();
    let track = header.tracks.get(index).ok_or(GridFailure::NoSuchTrack)?;
    if track.kind != 2 {
        return Err(GridFailure::NoSuchTrack);
    }
    let (rate, delay_ns) = audio_facts(&track.children);
    let rate = rate.ok_or(GridFailure::SampleRate)?;
    if rate <= 0 || rate % 50 != 0 {
        return Err(GridFailure::SampleRate);
    }
    let scale = header.timestamp_scale.max(1) as i64;
    let number = track.number;
    let span = i64::try_from(grid.max_span_ns / scale as u64).unwrap_or(i64::MAX);
    // Per packet: its timestamp in ticks (None for the later frames of a
    // laced block) and whether it is a key packet.
    let mut packets: Vec<(Option<i64>, bool)> = Vec::new();
    let mut first: Option<i64> = None;
    while packets.len() < grid.max_packets {
        let Some(block) = reader
            .next_block()
            .map_err(|e| GridFailure::Unreadable(e.with(input)))?
        else {
            break;
        };
        if block.track != number {
            continue;
        }
        let first_ts = *first.get_or_insert(block.ts);
        if block.ts - first_ts > span {
            break;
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
    }
    let pad = delay_ns.map_or(0, |ns| (ns as i128 * rate as i128 / 1_000_000_000) as i64);
    measure(&packets, rate, scale, 1_000_000_000, pad)
}

/// SamplingFrequency and CodecDelay of a track entry's children.
fn audio_facts(children: &[(u32, Vec<u8>)]) -> (Option<i64>, Option<u64>) {
    let mut rate = None;
    let mut delay = None;
    for (eid, payload) in children {
        match *eid {
            id::AUDIO => {
                for child in ebml::children(payload).flatten() {
                    if child.0 == id::SAMPLING_FREQUENCY {
                        rate = ebml::parse_float(child.1).map(|f| f.round() as i64);
                    }
                }
            }
            id::CODEC_DELAY => delay = ebml::parse_uint(payload),
            _ => {}
        }
    }
    // Matroska's default sampling frequency.
    (Some(rate.unwrap_or(8000)), delay)
}

/// The grid of a packet list, with timestamps in ticks of `num / den`
/// seconds and `pad` samples of codec delay.
///
/// - `frame`: samples per packet, from the span of the timestamped
///   packets; every timestamped packet must sit within one tick of
///   `origin + i * frame` (untimestamped laced packets still count in `i`).
/// - `origin`: where packet 0 starts: `-pad` when the track has a codec
///   delay, else packet 0's own timestamp.
/// - `spacing`: `frame` times the gcd of the key packets' index gaps.
/// - `first_sample`: past the codec delay, and not before the first packet.
pub(crate) fn measure(
    packets: &[(Option<i64>, bool)],
    rate: i64,
    num: i64,
    den: i64,
    pad: i64,
) -> Result<AudioGrid, GridFailure> {
    // Ticks to samples, rounded half up, as a decoder's timestamps are.
    let to_samples = |t: i64| {
        let n = 2 * t as i128 * num as i128 * rate as i128 + den as i128;
        n.div_euclid(2 * den as i128) as i64
    };
    let timed: Vec<(i64, i64)> = packets
        .iter()
        .enumerate()
        .filter_map(|(i, (ts, _))| Some((i as i64, to_samples((*ts)?))))
        .collect();
    let (Some(&(i0, s0)), Some(&(i1, s1))) = (timed.first(), timed.last()) else {
        return Err(GridFailure::NoGrid("no timestamped packets"));
    };
    if i1 <= i0 {
        return Err(GridFailure::NoGrid("too few timestamped packets"));
    }
    let frame = ((s1 - s0) as f64 / (i1 - i0) as f64).round() as i64;
    let origin = if pad > 0 { -pad } else { s0 - i0 * frame };
    // One whole tick in samples, plus one for the conversion: a muxer may
    // round a timestamp down, so a packet can sit up to a tick early.
    let tolerance = ((rate as i128 * num as i128 + den as i128 - 1) / den as i128) as i64 + 1;
    if frame <= 0
        || timed
            .iter()
            .any(|(i, s)| (s - (origin + i * frame)).abs() > tolerance)
    {
        return Err(GridFailure::NoGrid(
            "the packets are not one frame size apart",
        ));
    }
    let keys: Vec<i64> = packets
        .iter()
        .enumerate()
        .filter(|(_, (_, key))| *key)
        .map(|(i, _)| i as i64)
        .collect();
    let Some(&k0) = keys.first() else {
        return Err(GridFailure::NoGrid("no key packets"));
    };
    let m = keys.iter().fold(0, |g, k| gcd(g, k - k0));
    let m = if m == 0 { packets.len() as i64 } else { m };
    let spacing = m * frame;
    if 2 * tolerance >= spacing {
        return Err(GridFailure::TooFine);
    }
    Ok(AudioGrid {
        sample_rate: rate,
        spacing,
        key_offset: origin + k0.rem_euclid(m) * frame,
        frame,
        first_sample: (origin + pad).max(s0 - i0 * frame),
    })
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Packets of `frame` samples at `rate`, timestamps in ms rounded to
    /// the nearest tick, a key every `key_every`.
    fn packets(
        n: i64,
        rate: i64,
        frame: i64,
        start: i64,
        key_every: i64,
    ) -> Vec<(Option<i64>, bool)> {
        (0..n)
            .map(|i| {
                let s = start + i * frame;
                (
                    Some((s * 1000 + rate / 2).div_euclid(rate)),
                    i % key_every == 0,
                )
            })
            .collect()
    }

    #[test]
    fn a_flac_track_has_a_key_at_every_packet() {
        let g = measure(&packets(300, 48000, 4608, 0, 1), 48000, 1, 1000, 0).expect("grid");
        assert_eq!(
            g,
            AudioGrid {
                sample_rate: 48000,
                spacing: 4608,
                key_offset: 0,
                frame: 4608,
                first_sample: 0
            }
        );
    }

    #[test]
    fn a_truehd_track_resumes_at_its_major_syncs() {
        let g = measure(&packets(2400, 48000, 40, 0, 8), 48000, 1, 1000, 0).expect("grid");
        assert_eq!((g.frame, g.spacing, g.key_offset), (40, 320, 0));
    }

    #[test]
    fn a_track_that_starts_late_keeps_its_start() {
        let g = measure(&packets(300, 44100, 1152, 44100 / 2, 1), 44100, 1, 1000, 0).expect("grid");
        assert_eq!(g.first_sample, 22050);
        assert_eq!(g.frame, 1152);
    }

    #[test]
    fn a_codec_delay_moves_the_first_sample() {
        // Matroska writes each packet at its start, before the delay.
        let p = packets(300, 48000, 1536, -256, 1);
        let g = measure(&p, 48000, 1, 1000, 256).expect("grid");
        assert_eq!((g.key_offset, g.first_sample), (-256, 0));
    }

    #[test]
    fn laced_packets_count_without_a_timestamp() {
        let mut p = packets(300, 44100, 1024, 0, 1);
        for (i, packet) in p.iter_mut().enumerate() {
            if i % 4 != 0 {
                packet.0 = None;
            }
        }
        assert_eq!(measure(&p, 44100, 1, 1000, 0).expect("grid").frame, 1024);
    }

    #[test]
    fn packets_off_one_frame_size_have_no_grid() {
        let mut p = packets(300, 48000, 1536, 0, 1);
        p[150].0 = Some(p[150].0.unwrap() + 9);
        assert_eq!(
            measure(&p, 48000, 1, 1000, 0),
            Err(GridFailure::NoGrid(
                "the packets are not one frame size apart"
            ))
        );
    }

    #[test]
    fn keys_finer_than_a_tick_have_no_grid() {
        assert_eq!(
            measure(&packets(2400, 48000, 40, 0, 1), 48000, 1, 1000, 0),
            Err(GridFailure::TooFine)
        );
    }
}
