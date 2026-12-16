//! Reading where killed runs' pieces end, and joining the runs that
//! continue them.

use std::collections::BTreeMap;
use std::io::Cursor;

use crate::synth::{self, SynthFile, SynthPacket, SynthTrack};
use crate::{
    Boundary, JoinError, JoinJob, JoinLimits, SidePiece, TrackContinuation, join, segment_span,
    side_piece_ends,
};

const GOP: u64 = 24;
/// Thirty seconds of everything.
const SECONDS: u64 = 30;
/// Three seconds, in ns: no muxer holds a packet back this long.
const IDLE_NS: u64 = 3_000_000_000;

fn frame_ts(i: u64) -> i64 {
    ((u128::from(i) * 41_708_333 + 500_000) / 1_000_000) as i64
}

fn video(range: std::ops::Range<u64>) -> Vec<u8> {
    let file = SynthFile {
        scale: 1_000_000,
        tracks: vec![SynthTrack::video(1, 0xA1)],
        sized_segment: true,
        ..SynthFile::default()
    };
    let packets: Vec<SynthPacket> = range
        .clone()
        .map(|f| {
            SynthPacket::simple(
                1,
                frame_ts(f),
                f == range.start,
                synth::packet_bytes(1, f, 64),
            )
        })
        .collect();
    file.to_bytes(&packets)
}

fn side_file() -> SynthFile {
    SynthFile {
        scale: 1_000_000,
        tracks: vec![
            SynthTrack::opus(1, 0xB1),
            SynthTrack::truehd(2, 0xB2),
            SynthTrack::subtitles(3, 0xB3),
        ],
        cluster_ticks: Some(1000),
        ..SynthFile::default()
    }
}

/// Every side packet of the source, in time order.
fn all_side() -> Vec<SynthPacket> {
    let mut p: Vec<SynthPacket> = (0..1500)
        .map(|k| SynthPacket::simple(1, k * 20 - 7, true, synth::packet_bytes(10, k as u64, 40)))
        .collect();
    p.extend((0..3000).map(|k| {
        SynthPacket::simple(
            2,
            k * 10,
            k % 10 == 0,
            synth::packet_bytes(20, k as u64, 30 + (k % 5) as usize),
        )
    }));
    p.extend(
        [1000, 9000, 16_000, 20_000, 28_000]
            .into_iter()
            .map(|ts| SynthPacket::simple(3, ts, true, format!("line at {ts}").into_bytes())),
    );
    p.sort_by_key(|x| (x.ts, x.track));
    p
}

/// What a run that seeks to `from` ms reads of the source: each track from
/// its first key packet at or after it.
fn run_from(from: i64) -> Vec<SynthPacket> {
    let mut started = [false; 4];
    all_side()
        .into_iter()
        .filter(|p| {
            let s = &mut started[p.track as usize];
            if !*s && p.ts >= from && p.key {
                *s = true;
            }
            *s
        })
        .collect()
}

fn at(b: Boundary) -> i64 {
    match b {
        Boundary::KeyAt(t) | Boundary::From(t) => t,
    }
}

/// Where the run after a piece with `ends` seeks: a second before the
/// earliest track's restart point.
fn seek_after(ends: &[(u64, Option<Boundary>)]) -> i64 {
    ends.iter().filter_map(|(_, b)| b.map(at)).min().unwrap() - 1000
}

fn cut(bytes: Vec<u8>, share: f64) -> Vec<u8> {
    let n = (bytes.len() as f64 * share) as usize;
    bytes[..n].to_vec()
}

fn by_track(bytes: &[u8]) -> BTreeMap<u64, Vec<(i64, bool, Vec<u8>)>> {
    let mut m: BTreeMap<u64, Vec<_>> = BTreeMap::new();
    for p in synth::read_packets(bytes).unwrap() {
        m.entry(p.track).or_default().push((p.ts, p.key, p.data));
    }
    m
}

fn conts(
    starts: &[(u64, Option<Boundary>)],
    ends: &[(u64, Option<Boundary>)],
) -> Vec<TrackContinuation> {
    starts
        .iter()
        .zip(ends)
        .map(|(&(track, start), &(_, end))| {
            let mut c = TrackContinuation::whole(track);
            c.start = start;
            c.resume_timestamp = match start {
                Some(Boundary::KeyAt(t)) => Some(t),
                _ => None,
            };
            c.end = end;
            c
        })
        .collect()
}

fn ends_of(piece: &[u8], starts: &[(u64, Option<Boundary>)]) -> Vec<(u64, Option<Boundary>)> {
    let ends =
        side_piece_ends(Cursor::new(piece), starts, IDLE_NS, &JoinLimits::default()).unwrap();
    ends.tracks.iter().map(|t| (t.track, t.end)).collect()
}

fn segments() -> Vec<Vec<u8>> {
    let frames = SECONDS * 24;
    (0..frames.div_ceil(GOP))
        .map(|s| video(s * GOP..((s + 1) * GOP).min(frames)))
        .collect()
}

#[test]
fn a_side_stream_killed_twice_joins_into_every_packet_once() {
    let file = side_file();
    let none: Vec<(u64, Option<Boundary>)> = vec![(1, None), (2, None), (3, None)];

    let first = cut(file.to_bytes(&all_side()), 0.55);
    let ends1 = ends_of(&first, &none);
    let second = cut(file.to_bytes(&run_from(seek_after(&ends1))), 0.6);
    let ends2 = ends_of(&second, &ends1);
    let third = file.to_bytes(&run_from(seek_after(&ends2)));

    // The subtitle between lines ends at the window's start, the others at
    // their last key packet.
    assert!(matches!(ends1[0].1, Some(Boundary::KeyAt(_))));
    assert!(matches!(ends1[1].1, Some(Boundary::KeyAt(t)) if t % 100 == 0));
    assert!(ends2.iter().all(|(_, e)| e.is_some()));

    let job = JoinJob {
        segments: segments(),
        side: vec![
            SidePiece {
                source: first,
                tracks: conts(&none, &ends1),
            },
            SidePiece {
                source: second,
                tracks: conts(&ends1, &ends2),
            },
            SidePiece {
                source: third,
                tracks: conts(&ends2, &none),
            },
        ],
        metadata: None,
        video_turn: None,
        limits: JoinLimits::default(),
    };
    let mut out = Cursor::new(vec![]);
    join(&job, &mut out).unwrap();
    let got = by_track(&out.into_inner());
    let want = by_track(&file.to_bytes(&all_side()));
    for track in 1..=3u64 {
        assert_eq!(got[&(track + 1)], want[&track], "track {track}");
    }
}

#[test]
fn a_sparse_track_ends_at_the_idle_window_not_its_last_line() {
    let file = side_file();
    let none: Vec<(u64, Option<Boundary>)> = vec![(1, None), (2, None), (3, None)];
    // About 24.7 s: the last line, at 20 s, is older than the window.
    let piece = cut(file.to_bytes(&all_side()), 0.83);
    let ends =
        side_piece_ends(Cursor::new(&piece), &none, IDLE_NS, &JoinLimits::default()).unwrap();
    let last = ends.last_ts.unwrap();
    assert_eq!(ends.tracks[2].end, Some(Boundary::From(last - 3000)));
    assert!(last - 3000 > 20_000);
}

#[test]
fn a_track_that_never_passes_its_start_keeps_nothing() {
    let file = side_file();
    let piece = cut(file.to_bytes(&run_from(10_000)), 0.1);
    let starts = vec![(1, Some(Boundary::KeyAt(29_000 - 7))), (2, None), (3, None)];
    let ends = ends_of(&piece, &starts);
    assert_eq!(ends[0].1, None);
    assert!(ends[1].1.is_some());
}

#[test]
fn a_piece_that_lacks_its_recorded_end_is_refused() {
    let file = side_file();
    let none: Vec<(u64, Option<Boundary>)> = vec![(1, None), (2, None), (3, None)];
    let piece = cut(file.to_bytes(&all_side()), 0.3);
    let mut ends = ends_of(&piece, &none);
    // A key packet the piece does not hold.
    ends[1].1 = Some(Boundary::KeyAt(29_000));
    let job = JoinJob {
        segments: segments(),
        side: vec![SidePiece {
            source: piece,
            tracks: conts(&none, &ends),
        }],
        metadata: None,
        video_turn: None,
        limits: JoinLimits::default(),
    };
    let err = join(&job, &mut Cursor::new(vec![])).unwrap_err();
    assert!(matches!(err, JoinError::Truncated { .. }), "{err:?}");
}

#[test]
fn a_segment_span_is_its_first_and_latest_frame_time() {
    let span = segment_span(Cursor::new(video(48..72)), &JoinLimits::default()).unwrap();
    assert_eq!(span.first_ts, frame_ts(48));
    assert_eq!(span.last_ts, frame_ts(71));
    assert_eq!(span.timestamp_scale, 1_000_000);
}
