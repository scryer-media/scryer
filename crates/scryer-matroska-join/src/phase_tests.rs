use std::io::Cursor;

use super::*;
use crate::synth::{SynthFile, SynthPacket, SynthTrack};

const RATE: i64 = 44_100;
const FRAME: i64 = 1_152;

fn grid() -> AudioGrid {
    AudioGrid {
        sample_rate: RATE,
        spacing: FRAME,
        key_offset: 0,
        frame: FRAME,
        first_sample: 0,
    }
}

/// A 40 s file: video with a key frame every second, and an audio track
/// of `FRAME`-sample packets, all keys, starting at the sample places in
/// `runs` (start sample, packets), timestamps in ms rounded to nearest.
fn file(runs: &[(i64, i64)], cues: bool) -> Vec<u8> {
    let mut audio = SynthTrack::truehd(2, 2);
    audio.audio = Some((RATE as f64, 2));
    let synth = SynthFile {
        scale: 1_000_000,
        tracks: vec![SynthTrack::video(1, 1), audio],
        sized_segment: true,
        ..SynthFile::default()
    };
    let mut packets: Vec<SynthPacket> = (0..1_000)
        .map(|k| SynthPacket::simple(1, k * 40, k % 25 == 0, vec![0; 8]))
        .collect();
    for (start, count) in runs {
        for i in 0..*count {
            let sample = start + i * FRAME;
            let ts = (2 * sample * 1_000 + RATE) / (2 * RATE);
            packets.push(SynthPacket::simple(2, ts, true, vec![1; 4]));
        }
    }
    packets.sort_by_key(|p| (p.ts, p.track));
    if cues {
        synth.to_bytes_with_cues(&packets)
    } else {
        synth.to_bytes(&packets)
    }
}

fn phase(bytes: Vec<u8>, seek_ms: i64, seam_ms: i64) -> Result<i64, PhaseFailure> {
    audio_phase(
        &mut Cursor::new(bytes),
        &PhaseRequest {
            index: 1,
            seek_ms,
            seam_ms,
            grid: grid(),
        },
        &JoinLimits::default(),
        &PhaseLimits::default(),
    )
}

/// Packets from `start` for the rest of the file.
fn until_end(start: i64) -> (i64, i64) {
    (start, (40 * RATE - start) / FRAME)
}

#[test]
fn a_track_with_no_break_keeps_its_own_phase() {
    assert_eq!(phase(file(&[until_end(0)], true), 20_000, 22_000), Ok(0));
}

#[test]
fn after_a_gap_the_phase_is_read_near_the_seek() {
    let gap_end = 10_200 * RATE / 1_000;
    let bytes = file(&[(0, 10 * RATE / FRAME), until_end(gap_end)], true);
    let found = phase(bytes, 20_000, 22_000).expect("a phase");
    let off = (found - gap_end).rem_euclid(FRAME);
    assert!(
        off <= 2 || off >= FRAME - 2,
        "{found} is off the packets' phase"
    );
}

#[test]
fn a_gap_where_the_demuxer_may_land_asks_for_an_earlier_seek() {
    // The latest cue before the seek is at 20 s; the one 200 ms before it
    // at 19 s. The audio stops at 19.9 s and goes on at 20.1 s.
    let before = 19_900 * RATE / 1_000 / FRAME;
    let bytes = file(&[(0, before), until_end(20_100 * RATE / 1_000)], true);
    let Err(PhaseFailure::SeekEarlier { before_ms }) = phase(bytes, 20_050, 22_000) else {
        panic!("no earlier seek asked for");
    };
    assert!((19_850..19_900).contains(&before_ms), "{before_ms}");
}

#[test]
fn a_gap_after_the_decoder_starts_is_followed() {
    let before = 20_500 * RATE / 1_000 / FRAME;
    let bytes = file(&[(0, before), until_end(20_700 * RATE / 1_000)], true);
    assert_eq!(phase(bytes, 20_050, 22_000), Ok(0));
}

#[test]
fn a_small_step_after_the_decoder_starts_is_refused() {
    let before = 20_500 * RATE / 1_000 / FRAME;
    let bytes = file(&[(0, before), until_end(before * FRAME + 220)], true);
    assert_eq!(phase(bytes, 20_050, 22_000), Err(PhaseFailure::SmallBreak));
}

#[test]
fn a_source_with_no_cues_has_no_phase() {
    assert_eq!(
        phase(file(&[until_end(0)], false), 20_000, 22_000),
        Err(PhaseFailure::NoCues)
    );
}

#[test]
fn a_video_track_has_no_phase() {
    let bytes = file(&[until_end(0)], true);
    let found = audio_phase(
        &mut Cursor::new(bytes),
        &PhaseRequest {
            index: 0,
            seek_ms: 20_000,
            seam_ms: 22_000,
            grid: grid(),
        },
        &JoinLimits::default(),
        &PhaseLimits::default(),
    );
    assert_eq!(found, Err(PhaseFailure::NoSuchTrack));
}
