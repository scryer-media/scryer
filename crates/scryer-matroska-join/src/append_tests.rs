//! The appender over synthetic play-item pieces built here.

use std::io::Cursor;

use crate::ebml::{self, id};
use crate::pgs::build::{Object, display_set};
use crate::pgs::{clear_display_set, last_composition};
use crate::synth::{self, ReadPacket, SynthFile, SynthPacket, SynthTrack};
use crate::tests::{child, children_no_crc, layout_of, uint};
use crate::{
    AppendPlan, AppendReport, Appender, ChapterMark, Connection, InputRef, JoinError, JoinLimits,
    OutputTrack, PlanFault, PlayItem, RecordFault, SeamGap, SeamTolerance, Ticks45k, TrackMismatch,
    append_all, reasons,
};

const SCALE: u64 = 1_000_000;
/// Video frame, audio frame and GOP, in ms.
const FRAME: i64 = 40;
const AFRAME: i64 = 32;
const GOP: i64 = 12;

const F: Object = Object {
    forced: true,
    cropped: false,
};
const N: Object = Object {
    forced: false,
    cropped: false,
};

fn t45(ms: i64) -> Ticks45k {
    Ticks45k(ms as u64 * 45)
}

/// A play item's window on its clip's clock, in ms.
#[derive(Debug, Clone, Copy)]
struct Clip {
    in_ms: i64,
    out_ms: i64,
}

const C0: Clip = Clip {
    in_ms: 1000,
    out_ms: 3000,
};
const C1: Clip = Clip {
    in_ms: 5000,
    out_ms: 6000,
};

fn tracks(uid_base: u64) -> Vec<SynthTrack> {
    let mut v = SynthTrack::video(1, uid_base + 1);
    v.default_duration_ns = Some(FRAME as u64 * 1_000_000);
    vec![
        v,
        SynthTrack::ac3(2, uid_base + 2),
        SynthTrack::pgs(3, uid_base + 3),
    ]
}

/// Video frames in display order from `from` to before `to`, ms on the
/// clip's clock; a key frame where `key` says.
fn video(from: i64, to: i64, key: impl Fn(i64) -> bool) -> Vec<SynthPacket> {
    (0..)
        .map(|n| from + n * FRAME)
        .take_while(|t| *t < to)
        .map(|t| SynthPacket::simple(1, t, key(t), synth::packet_bytes(1, t as u64, 24)))
        .collect()
}

/// A key frame every GOP, one of them at the clip's in-time.
fn gop_video(c: Clip) -> Vec<SynthPacket> {
    video(c.in_ms - 4 * FRAME, c.out_ms + 4 * FRAME, move |t| {
        (t - c.in_ms).rem_euclid(GOP * FRAME) == 0
    })
}

fn audio(from: i64, to: i64) -> Vec<SynthPacket> {
    (0..)
        .map(|n| from + n * AFRAME)
        .take_while(|t| *t < to)
        .map(|t| SynthPacket::simple(2, t, true, synth::packet_bytes(2, t as u64, 12)))
        .collect()
}

fn frame_audio(c: Clip) -> Vec<SynthPacket> {
    audio(c.in_ms - 3 * AFRAME, c.out_ms + 3 * AFRAME)
}

fn ds(ts: i64, state: u8, number: u16, objects: &[Object]) -> SynthPacket {
    SynthPacket::simple(3, ts, true, display_set(state, number, objects, b"rle"))
}

/// A piece: the packets in time order, video kept in the order given.
fn piece_with(
    tracks: Vec<SynthTrack>,
    video: Vec<SynthPacket>,
    rest: Vec<SynthPacket>,
    tags: Option<Vec<u8>>,
) -> Vec<u8> {
    let mut rest = rest;
    rest.sort_by_key(|p| (p.ts, p.track));
    // Merge by timestamp, keeping the video's own (decode) order: a video
    // packet goes out once every other packet before it has.
    let mut out = vec![];
    let mut r = rest.into_iter().peekable();
    for v in video {
        while let Some(p) = r.next_if(|p| p.ts < v.ts) {
            out.push(p);
        }
        out.push(v);
    }
    out.extend(r);
    SynthFile {
        scale: SCALE,
        title: Some("piece".into()),
        tracks,
        tags,
        ..SynthFile::default()
    }
    .to_bytes(&out)
}

fn plain_piece(c: Clip, k: u64) -> Vec<u8> {
    piece_with(tracks(k * 0x100), gop_video(c), frame_audio(c), None)
}

fn item(c: Clip, connection: Connection) -> PlayItem {
    PlayItem {
        in_time: t45(c.in_ms),
        out_time: t45(c.out_ms),
        connection,
        tracks: vec![Some(1), Some(2), Some(3)],
    }
}

fn plan(items: Vec<PlayItem>) -> AppendPlan {
    AppendPlan {
        items,
        tracks: vec![
            OutputTrack {
                language: "eng".into(),
                codec_private: None,
            },
            OutputTrack {
                language: "eng".into(),
                codec_private: None,
            },
            OutputTrack {
                language: "eng".into(),
                codec_private: None,
            },
        ],
        chapters: vec![],
        forced_subtitle: None,
        title: Some("Synthetic Title".into()),
        tolerance: SeamTolerance::default(),
        limits: JoinLimits::default(),
    }
}

fn two(connection: Connection) -> AppendPlan {
    plan(vec![item(C0, Connection::Cut), item(C1, connection)])
}

fn run(plan: AppendPlan, pieces: &[Vec<u8>]) -> Result<(Vec<u8>, AppendReport), JoinError> {
    let mut out = Cursor::new(vec![]);
    let mut rec = Cursor::new(vec![]);
    let report = append_all(plan, pieces, &mut out, &mut rec)?;
    Ok((out.into_inner(), report))
}

fn packets(bytes: &[u8], track: u64) -> Vec<ReadPacket> {
    synth::read_packets(bytes)
        .unwrap()
        .into_iter()
        .filter(|p| p.track == track)
        .collect()
}

fn ts(bytes: &[u8], track: u64) -> Vec<i64> {
    packets(bytes, track).iter().map(|p| p.ts).collect()
}

fn range(from: i64, to: i64, step: i64) -> Vec<i64> {
    (0..)
        .map(|n| from + n * step)
        .take_while(|t| *t < to)
        .collect()
}

fn seam_error(r: Result<(Vec<u8>, AppendReport), JoinError>) -> (usize, u64, i64) {
    match r {
        Err(JoinError::AppendSeamCheckFailed {
            seam,
            track,
            gap_ns,
            ..
        }) => (seam, track, gap_ns),
        other => panic!("expected a seam check failure, got {other:?}"),
    }
}

// ---------------------------------------------------------------- timeline and trims

#[test]
fn two_items_are_rebased_onto_one_timeline_at_cut_and_seamless_joins() {
    for connection in [
        Connection::Cut,
        Connection::Seamless5,
        Connection::Seamless6,
    ] {
        let pieces = [plain_piece(C0, 0), plain_piece(C1, 1)];
        let (bytes, report) = run(two(connection), &pieces).unwrap();

        let mut want = range(0, 2000, FRAME);
        want.extend(range(2000, 3000, FRAME));
        assert_eq!(ts(&bytes, 1), want, "{connection:?}");
        // Key frames: one GOP after each item's in-time.
        let keys: Vec<i64> = packets(&bytes, 1)
            .iter()
            .filter(|p| p.key)
            .map(|p| p.ts)
            .collect();
        assert_eq!(keys, [0, 480, 960, 1440, 1920, 2000, 2480, 2960]);
        // The payloads are the clip's own frames, rebased.
        let first_of_second = packets(&bytes, 1)
            .into_iter()
            .find(|p| p.ts == 2000)
            .unwrap();
        assert_eq!(first_of_second.data, synth::packet_bytes(1, 5000, 24));

        // Audio: the frame straddling the first out-time (at 1984, to 2016)
        // stays with the first item; the second item's frame at its
        // in-time would overlap it and is dropped.
        let mut want = range(0, 2000, AFRAME);
        want.extend(range(2032, 3000, AFRAME));
        assert_eq!(ts(&bytes, 2), want);

        assert_eq!(
            report.seams,
            [
                SeamGap {
                    seam: 0,
                    track: 1,
                    gap_ns: 0
                },
                SeamGap {
                    seam: 0,
                    track: 2,
                    gap_ns: 0
                },
                SeamGap {
                    seam: 1,
                    track: 1,
                    gap_ns: 0
                },
                SeamGap {
                    seam: 1,
                    track: 2,
                    gap_ns: 16_000_000
                },
            ]
        );
        assert_eq!(report.duration_ns, 3_000_000_000);
        assert_eq!(report.items, 2);
        assert_eq!(report.timestamp_scale, SCALE);
        assert_eq!(report.tracks[0].end_ns, Some(3_000_000_000));
        assert_eq!(report.tracks[1].end_ns, Some(3_024_000_000));
        assert_eq!(report.bytes, bytes.len() as u64);
    }
}

#[test]
fn in_and_out_times_off_the_millisecond_grid_rebase_without_drift() {
    // Windows of 1001/45 ms steps: every item's start falls between ticks.
    let clips: Vec<Clip> = (0..9)
        .map(|k| Clip {
            in_ms: 1000 + 3 * k,
            out_ms: 2000 + 3 * k,
        })
        .collect();
    let mut items = vec![];
    let mut pieces = vec![];
    for (k, c) in clips.iter().enumerate() {
        let mut it = item(*c, Connection::Seamless6);
        // Move the window by 22 ticks (0.49 ms) each item: the copy pass's
        // millisecond timestamps then sit up to half a tick from the
        // window's edges.
        it.in_time.0 += 22 * k as u64 % 23;
        it.out_time.0 += 22 * k as u64 % 23;
        items.push(it);
        pieces.push(plain_piece(*c, k as u64));
    }
    let (bytes, report) = run(plan(items), &pieces).unwrap();
    let v = ts(&bytes, 1);
    assert_eq!(v.len(), 9 * 25);
    for (i, w) in v.windows(2).enumerate() {
        assert!((39..=41).contains(&(w[1] - w[0])), "frame {i}: {w:?}");
    }
    // The last frame starts one frame before the title ends.
    assert!((report.duration_ns as i64 / 1_000_000 - v[v.len() - 1] - FRAME).abs() <= 1);
}

#[test]
fn many_items_append_in_order_with_cut_and_seamless_joins() {
    let n = 40;
    let mut items = vec![];
    let mut pieces = vec![];
    for k in 0..n {
        let c = Clip {
            in_ms: 1000 + 37 * k,
            out_ms: 2000 + 37 * k,
        };
        let conn = if k % 3 == 1 {
            Connection::Cut
        } else {
            Connection::Seamless6
        };
        items.push(item(c, conn));
        pieces.push(plain_piece(c, k as u64));
    }
    let (bytes, report) = run(plan(items), &pieces).unwrap();
    assert_eq!(ts(&bytes, 1), range(0, n * 1000, FRAME));
    let a = ts(&bytes, 2);
    for w in a.windows(2) {
        // Never overlapping, never a frame missing.
        assert!(w[1] - w[0] >= AFRAME && w[1] - w[0] < 2 * AFRAME, "{w:?}");
    }
    assert_eq!(report.items, n as usize);
    assert_eq!(report.duration_ns, n as u64 * 1_000_000_000);
    assert_eq!(report.seams.len(), 2 * n as usize);
}

#[test]
fn leading_frames_are_dropped_and_anchors_kept_frames_need_are_kept() {
    // Decode order: each anchor, then the two B-frames before it.
    let reordered = |c: Clip| -> Vec<SynthPacket> {
        let mut v = vec![];
        let mut a = c.in_ms - 3 * 3 * FRAME;
        while a < c.out_ms + 9 * FRAME {
            let key = (a - c.in_ms).rem_euclid(GOP * FRAME) == 0;
            for t in [a, a - 2 * FRAME, a - FRAME] {
                v.push(SynthPacket::simple(
                    1,
                    t,
                    key && t == a,
                    synth::packet_bytes(1, t as u64, 24),
                ));
            }
            a += 3 * FRAME;
        }
        v
    };

    // The clip ends on an anchor one frame before its out-time: nothing
    // past it is needed, and the leading B-frames of the first key frame
    // (presented before it) are dropped.
    let c0 = Clip {
        in_ms: 1000,
        out_ms: 2960,
    };
    let pieces = [
        piece_with(tracks(0), reordered(c0), frame_audio(c0), None),
        plain_piece(C1, 1),
    ];
    let items = vec![item(c0, Connection::Cut), item(C1, Connection::Seamless5)];
    let (bytes, _) = run(plan(items), &pieces).unwrap();
    let mut v = ts(&bytes, 1);
    assert!(v.iter().all(|t| *t >= 0));
    assert!(packets(&bytes, 1)[0].key);
    v.sort_unstable();
    let mut want = range(0, 1960, FRAME);
    want.extend(range(1960, 2960, FRAME));
    assert_eq!(v, want);

    // Cut two frames after an anchor: the two B-frames before the out-time
    // follow the next anchor in decode order and need it, so it is kept,
    // and the seam then repeats it.
    let pieces = [
        piece_with(tracks(0), reordered(C0), frame_audio(C0), None),
        plain_piece(C1, 1),
    ];
    let r = run(two(Connection::Seamless5), &pieces);
    assert_eq!(seam_error(r), (1, 1, -80_000_000));
}

#[test]
fn an_item_whose_first_frame_is_not_a_key_frame_starts_at_its_next_key_frame() {
    let late_key = |c: Clip| {
        video(c.in_ms - 4 * FRAME, c.out_ms + 4 * FRAME, move |t| {
            (t - c.in_ms).rem_euclid(GOP * FRAME) == 3 * FRAME
        })
    };
    let pieces = [
        plain_piece(C0, 0),
        piece_with(tracks(0x100), late_key(C1), frame_audio(C1), None),
    ];
    // Seamless: three frames are lost.
    assert_eq!(
        seam_error(run(two(Connection::Seamless6), &pieces)),
        (1, 1, 120_000_000)
    );
    // A cut may leave the gap.
    let (bytes, report) = run(two(Connection::Cut), &pieces).unwrap();
    let second: Vec<ReadPacket> = packets(&bytes, 1)
        .into_iter()
        .filter(|p| p.ts >= 2000)
        .collect();
    assert_eq!(second[0].ts, 2120);
    assert!(second[0].key);
    assert!(report.seams.contains(&SeamGap {
        seam: 1,
        track: 1,
        gap_ns: 120_000_000
    }));
}

#[test]
fn planted_audio_gaps_fail_a_seamless_join_and_pass_a_cut() {
    let pieces = [
        plain_piece(C0, 0),
        piece_with(
            tracks(0x100),
            gop_video(C1),
            audio(C1.in_ms + 200, C1.out_ms + 96),
            None,
        ),
    ];
    assert_eq!(
        seam_error(run(two(Connection::Seamless5), &pieces)),
        (1, 2, 184_000_000)
    );
    run(two(Connection::Cut), &pieces).unwrap();

    // More than the cut tolerance fails a cut too.
    let mut p = two(Connection::Cut);
    p.tolerance.cut_max_gap_ns = 100_000_000;
    assert_eq!(seam_error(run(p, &pieces)), (1, 2, 184_000_000));
}

#[test]
fn a_track_missing_from_an_item_fails_the_seam_check() {
    let pieces = [
        plain_piece(C0, 0),
        piece_with(tracks(0x100), gop_video(C1), vec![], None),
    ];
    let (seam, track, gap) = seam_error(run(two(Connection::Seamless5), &pieces));
    assert_eq!((seam, track), (1, 2));
    assert_eq!(gap, 1_000_000_000 - 16_000_000);
}

#[test]
fn audio_going_backwards_within_an_item_is_refused() {
    // A piece whose audio blocks go backwards in file order: all video,
    // then audio before 5.5 s, then after 5.6 s, then the frames between.
    let mut v = gop_video(C1);
    let mut rest = frame_audio(C1);
    rest.sort_by_key(|p| p.ts);
    let mut out: Vec<SynthPacket> = vec![];
    out.append(&mut v);
    out.extend(rest.iter().filter(|p| p.ts < 5500).cloned());
    out.extend(rest.iter().filter(|p| p.ts >= 5600).cloned());
    out.extend(
        rest.iter()
            .filter(|p| (5500..5600).contains(&p.ts))
            .cloned(),
    );
    let piece = SynthFile {
        scale: SCALE,
        tracks: tracks(0x100),
        ..SynthFile::default()
    }
    .to_bytes(&out);
    let r = run(two(Connection::Seamless5), &[plain_piece(C0, 0), piece]);
    assert!(
        matches!(
            r,
            Err(JoinError::AppendNotMonotonic {
                item: 1,
                track: 2,
                ..
            })
        ),
        "{r:?}"
    );
}

// ---------------------------------------------------------------- PGS

#[test]
fn pgs_epochs_before_inside_and_across_a_seam() {
    let a = ds(500, 2, 1, &[N]); // before the in-time, on screen at it
    let b = ds(1300, 0, 2, &[]); // clears
    let c = ds(1600, 2, 3, &[F]); // inside
    let d = ds(1900, 0, 4, &[]);
    let e = ds(2700, 2, 5, &[F]); // on screen at the out-time
    let f = ds(3100, 0, 6, &[]); // after the out-time
    let g = ds(4800, 2, 7, &[F]); // before the second in-time, on screen at it
    let h = ds(5200, 0, 8, &[]);
    let mut rest0 = frame_audio(C0);
    rest0.extend([a.clone(), b.clone(), c.clone(), d.clone(), e.clone(), f]);
    let mut rest1 = frame_audio(C1);
    rest1.extend([g.clone(), h.clone()]);
    let pieces = [
        piece_with(tracks(0), gop_video(C0), rest0, None),
        piece_with(tracks(0x100), gop_video(C1), rest1, None),
    ];
    let (bytes, report) = run(two(Connection::Seamless6), &pieces).unwrap();
    let clear = clear_display_set(&last_composition(&e.data).unwrap());
    let got: Vec<(i64, Vec<u8>)> = packets(&bytes, 3)
        .into_iter()
        .map(|p| (p.ts, p.data))
        .collect();
    assert_eq!(
        got,
        [
            (0, a.data),
            (300, b.data),
            (600, c.data),
            (900, d.data),
            (1700, e.data),
            (2000, clear),
            (2000, g.data),
            (2200, h.data),
        ]
    );
    // Only display sets kept from the pieces are scanned: C and E show a
    // forced object, the rest clear.
    let scan = report.tracks[2].pgs.unwrap();
    assert_eq!(scan.forced.compositions_shown(), 2);
    assert!(scan.forced.all_forced());
    assert_eq!(scan.malformed_blocks, 0);
    assert!(report.tracks[0].pgs.is_none());
}

#[test]
fn a_self_contained_display_set_at_the_in_time_is_not_preceded_by_a_carry() {
    let g = ds(4800, 2, 7, &[F]);
    let i = ds(5000, 2, 8, &[N]);
    let mut rest1 = frame_audio(C1);
    rest1.extend([g, i.clone()]);
    let pieces = [
        plain_piece(C0, 0),
        piece_with(tracks(0x100), gop_video(C1), rest1, None),
    ];
    let (bytes, report) = run(two(Connection::Seamless6), &pieces).unwrap();
    let clear = clear_display_set(&last_composition(&i.data).unwrap());
    let got: Vec<(i64, Vec<u8>)> = packets(&bytes, 3)
        .into_iter()
        .map(|p| (p.ts, p.data))
        .collect();
    // I is on screen at the title's end: it is cleared there.
    assert_eq!(got, [(2000, i.data), (3000, clear)]);
    let scan = report.tracks[2].pgs.unwrap();
    assert_eq!(
        (scan.forced.compositions_shown(), scan.forced.all_forced()),
        (1, false)
    );
}

#[test]
fn an_unreadable_display_set_is_counted_and_carried_through() {
    let mut rest = frame_audio(C0);
    rest.push(SynthPacket::simple(3, 1500, true, vec![0x16, 0, 40, 1]));
    let pieces = [piece_with(tracks(0), gop_video(C0), rest, None)];
    let (bytes, report) = run(plan(vec![item(C0, Connection::Cut)]), &pieces).unwrap();
    assert_eq!(ts(&bytes, 3), [500]);
    assert_eq!(report.tracks[2].pgs.unwrap().malformed_blocks, 1);
}

// ---------------------------------------------------------------- consistency

#[test]
fn a_layout_mismatch_is_refused_naming_the_item_and_track() {
    let check = |t: Vec<SynthTrack>, what: TrackMismatch, track: u64| {
        let pieces = [
            plain_piece(C0, 0),
            piece_with(t, gop_video(C1), frame_audio(C1), None),
        ];
        let r = run(two(Connection::Seamless5), &pieces);
        assert_eq!(
            r.unwrap_err(),
            JoinError::AppendTrackMismatch {
                item: 1,
                track,
                what
            }
        );
    };
    let mut t = tracks(0x100);
    t[0].codec_private = Some(vec![0x81, 0x08, 0x0C, 0x01]);
    check(t, TrackMismatch::CodecPrivate, 1);
    let mut t = tracks(0x100);
    t[1].codec_id = "A_EAC3".into();
    check(t, TrackMismatch::CodecId, 2);
    let mut t = tracks(0x100);
    t[1].audio = Some((48_000.0, 2));
    check(t, TrackMismatch::Format, 2);
    let mut t = tracks(0x100);
    t[2].kind = 2;
    check(t, TrackMismatch::Kind, 3);
    let mut t = tracks(0x100);
    t.pop();
    check(t, TrackMismatch::Missing, 3);

    // Languages, names, flags and uids may differ: the plan states them.
    let mut t = tracks(0x100);
    t[1].language = Some("ger".into());
    t[1].name = Some("Other".into());
    t[1].flag_default = Some(false);
    let pieces = [
        plain_piece(C0, 0),
        piece_with(t, gop_video(C1), frame_audio(C1), None),
    ];
    run(two(Connection::Seamless5), &pieces).unwrap();

    // A different timestamp scale.
    let mut p = SynthFile {
        scale: 100_000,
        tracks: tracks(0x100),
        ..SynthFile::default()
    };
    p.title = None;
    let pieces = [plain_piece(C0, 0), p.to_bytes(&[])];
    assert_eq!(
        run(two(Connection::Seamless5), &pieces).unwrap_err(),
        JoinError::TimestampScaleMismatch {
            input: InputRef::PlayItem(1),
            scale: 100_000,
            expected: SCALE
        }
    );
}

#[test]
fn plan_faults_are_refused_before_anything_is_written() {
    let fault = |p: AppendPlan| match Appender::open(p, Cursor::new(vec![]), Cursor::new(vec![])) {
        Err(JoinError::AppendPlanInvalid { fault }) => fault,
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("accepted"),
    };
    assert_eq!(fault(plan(vec![])), PlanFault::ItemCount);
    let mut p = two(Connection::Cut);
    p.tracks.clear();
    assert_eq!(fault(p), PlanFault::TrackCount);
    let mut p = two(Connection::Cut);
    p.items[1].out_time = p.items[1].in_time;
    assert_eq!(fault(p), PlanFault::EmptyWindow { item: 1 });
    let mut p = two(Connection::Cut);
    p.items[1].tracks = vec![Some(1), Some(2)];
    assert_eq!(fault(p), PlanFault::TrackMap { item: 1 });
    let mut p = two(Connection::Cut);
    p.items[0].tracks = vec![Some(1), Some(1), Some(3)];
    assert_eq!(fault(p), PlanFault::TrackMap { item: 0 });
    let mut p = two(Connection::Cut);
    p.tracks[2].language = "e n".into();
    assert_eq!(fault(p), PlanFault::Language { track: 2 });
    let mut p = two(Connection::Cut);
    p.tracks[2].codec_private = Some(vec![0; 64 * 1024 + 1]);
    assert_eq!(fault(p), PlanFault::CodecPrivate { track: 2 });
    let mut p = two(Connection::Cut);
    p.forced_subtitle = Some(3);
    assert_eq!(fault(p), PlanFault::ForcedTrack);
    let mut p = two(Connection::Cut);
    p.chapters = vec![
        ChapterMark {
            at: t45(0),
            name: None,
        },
        ChapterMark {
            at: t45(0),
            name: None,
        },
    ];
    assert_eq!(fault(p), PlanFault::Chapter { index: 1 });
    let mut p = two(Connection::Cut);
    p.chapters = vec![ChapterMark {
        at: t45(3000),
        name: None,
    }];
    assert_eq!(fault(p), PlanFault::Chapter { index: 0 });
    let mut p = two(Connection::Cut);
    p.items[0].out_time = Ticks45k(1 << 41);
    assert_eq!(fault(p), PlanFault::TimelineTooLong);

    // A forced track that is not a subtitle track is found at the first piece.
    let mut p = two(Connection::Cut);
    p.forced_subtitle = Some(1);
    let r = run(p, &[plain_piece(C0, 0), plain_piece(C1, 1)]);
    assert_eq!(
        r.unwrap_err(),
        JoinError::AppendPlanInvalid {
            fault: PlanFault::ForcedTrack
        }
    );
    assert_eq!(
        JoinError::AppendPlanInvalid {
            fault: PlanFault::ItemCount
        }
        .reason(),
        reasons::TRANSCODE_JOIN_APPEND_PLAN_INVALID
    );
}

// ---------------------------------------------------------------- header, index, tags

fn entry_child(e: &crate::reader::TrackEntry, want: u32) -> Option<Vec<u8>> {
    e.children
        .iter()
        .find(|(c, _)| *c == want)
        .map(|(_, p)| p.clone())
}

#[test]
fn chapters_flags_languages_cues_and_tags_read_back() {
    let mut p = two(Connection::Seamless5);
    p.tracks[2].language = "eng".into();
    p.forced_subtitle = Some(2);
    p.chapters = vec![
        ChapterMark {
            at: t45(0),
            name: None,
        },
        ChapterMark {
            at: Ticks45k(67_500), // 1.5 s
            name: Some("Finale".into()),
        },
        ChapterMark {
            at: Ticks45k(90_001), // 2 s and 22.2 µs
            name: None,
        },
    ];
    let tags = synth::tags(&[(1, "ENCODER", "synthetic"), (0, "COMMENT", "title")]);
    let mut t0 = tracks(0);
    t0[2].flag_forced = Some(false);
    let pieces = [
        piece_with(t0, gop_video(C0), frame_audio(C0), Some(tags)),
        plain_piece(C1, 1),
    ];
    let (bytes, report) = run(p.clone(), &pieces).unwrap();

    let (h, _) = crate::reader::read_all(&bytes).unwrap();
    assert_eq!(h.title.as_deref(), Some(&b"Synthetic Title"[..]));
    assert_eq!(h.timestamp_scale, SCALE);
    for (j, t) in h.tracks.iter().enumerate() {
        assert_eq!(t.number, j as u64 + 1);
        assert_eq!(t.uid, Some(j as u64 + 1));
        assert_eq!(entry_child(t, id::LANGUAGE).unwrap(), b"eng");
        assert_eq!(entry_child(t, id::LANGUAGE_BCP47), None);
        let default = ebml::parse_uint(&entry_child(t, id::FLAG_DEFAULT).unwrap()).unwrap();
        let forced = entry_child(t, id::FLAG_FORCED).map(|f| ebml::parse_uint(&f).unwrap());
        // Video and the first audio track default; the forced subtitle
        // track too, as it is in the audio's language.
        assert_eq!(default, 1, "track {j}");
        assert_eq!(forced, (j == 2).then_some(1), "track {j}");
    }
    assert!(report.tracks.iter().all(|t| t.default));
    assert_eq!(
        report.tracks.iter().map(|t| t.forced).collect::<Vec<_>>(),
        [false, false, true]
    );

    // In another language, the forced track is not a default track.
    let mut p2 = p.clone();
    p2.tracks[2].language = "fre".into();
    let (bytes2, _) = run(p2, &pieces).unwrap();
    let (h2, _) = crate::reader::read_all(&bytes2).unwrap();
    assert_eq!(
        ebml::parse_uint(&entry_child(&h2.tracks[2], id::FLAG_DEFAULT).unwrap()),
        Some(0)
    );
    assert_eq!(entry_child(&h2.tracks[2], id::LANGUAGE).unwrap(), b"fre");

    // A plan's CodecPrivate replaces the pieces' own, once; a track the
    // plan gives none keeps the piece's.
    let mut p3 = p.clone();
    p3.tracks[2].codec_private = Some(b"size: 720x480\npalette: 000000\n".to_vec());
    let (bytes3, _) = run(p3, &pieces).unwrap();
    let (h3, _) = crate::reader::read_all(&bytes3).unwrap();
    let privates = |t: &crate::reader::TrackEntry| {
        t.children
            .iter()
            .filter(|(c, _)| *c == id::CODEC_PRIVATE)
            .map(|(_, p)| p.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        privates(&h3.tracks[2]),
        [b"size: 720x480\npalette: 000000\n".to_vec()]
    );
    for j in 0..2 {
        assert_eq!(privates(&h3.tracks[j]), privates(&h.tracks[j]), "track {j}");
    }

    // Chapters: one edition, uids 1.., times in ns.
    let chapters = h.chapters.unwrap();
    let editions: Vec<(u32, &[u8])> = children_no_crc(&chapters).collect();
    assert_eq!(editions.len(), 1);
    assert_eq!(editions[0].0, id::EDITION_ENTRY);
    let atoms: Vec<(u64, u64, Vec<u8>)> = children_no_crc(editions[0].1)
        .map(|(eid, a)| {
            assert_eq!(eid, id::CHAPTER_ATOM);
            let display = child(a, id::CHAPTER_DISPLAY);
            (
                uint(a, id::CHAPTER_UID),
                uint(a, id::CHAPTER_TIME_START),
                child(&display, id::CHAP_STRING),
            )
        })
        .collect();
    assert_eq!(
        atoms,
        [
            (1, 0, b"Chapter 01".to_vec()),
            (2, 1_500_000_000, b"Finale".to_vec()),
            (3, 2_000_022_222, b"Chapter 03".to_vec()),
        ]
    );
    assert_eq!(report.chapters, 3);

    // Every level-1 master carries a CRC-32; the Segment's size, Duration,
    // SeekHead and Cues are consistent.
    let l = layout_of(&bytes, true);
    assert_eq!(l.seg_data as u64 + l.seg_size, bytes.len() as u64);
    let find = |eid: u32| {
        l.level1
            .iter()
            .find(|(e, _, _)| *e == eid)
            .unwrap_or_else(|| panic!("no {eid:#x}"))
    };
    let info = &find(id::INFO).2;
    assert_eq!(ebml::parse_float(&child(info, id::DURATION)), Some(3000.0));
    let seek = &find(id::SEEK_HEAD).2;
    for (_, s) in children_no_crc(seek) {
        let target = child(s, id::SEEK_ID);
        let (eid, _) = ebml::parse_id(&target).unwrap();
        let pos = uint(s, id::SEEK_POSITION);
        assert!(
            l.level1.iter().any(|(e, p, _)| *e == eid && *p == pos),
            "seek to {eid:#x} at {pos}"
        );
    }
    let cues = &find(id::CUES).2;
    let mut cue_times = vec![];
    for (_, cp) in children_no_crc(cues) {
        let time = uint(cp, id::CUE_TIME);
        for (eid, ctp) in children_no_crc(cp) {
            if eid != id::CUE_TRACK_POSITIONS {
                continue;
            }
            assert_eq!(uint(ctp, id::CUE_TRACK), 1);
            let pos = uint(ctp, id::CUE_CLUSTER_POSITION);
            assert!(
                l.level1
                    .iter()
                    .any(|(e, p, _)| *e == id::CLUSTER && *p == pos)
            );
            cue_times.push(time);
        }
    }
    let keys: Vec<u64> = packets(&bytes, 1)
        .iter()
        .filter(|p| p.key)
        .map(|p| p.ts as u64)
        .collect();
    // Subtitle key blocks are indexed too, on their own track: none here.
    assert_eq!(cue_times, keys);
    assert_eq!(report.cue_points, keys.len() as u64);

    // Tags: the first piece's, retargeted to the output uids, plus one
    // DURATION per track.
    let tags = &find(id::TAGS).2;
    let mut seen = vec![];
    for (_, tag) in children_no_crc(tags) {
        let targets = child(tag, id::TARGETS);
        let uid = ebml::child(&targets, id::TAG_TRACK_UID)
            .unwrap()
            .map(|u| ebml::parse_uint(u).unwrap());
        let simple = child(tag, id::SIMPLE_TAG);
        let name = String::from_utf8(child(&simple, id::TAG_NAME)).unwrap();
        let value = String::from_utf8(child(&simple, id::TAG_STRING)).unwrap();
        seen.push((uid, name, value));
    }
    assert!(seen.contains(&(Some(1), "ENCODER".into(), "synthetic".into())));
    assert!(seen.contains(&(None, "COMMENT".into(), "title".into())));
    assert!(
        seen.iter()
            .any(|(u, n, v)| *u == Some(1) && n == "DURATION" && v.starts_with("00:00:03.0"))
    );
    assert!(report.tags);
}

#[test]
fn appending_is_deterministic() {
    let pieces = [plain_piece(C0, 0), plain_piece(C1, 1)];
    let a = run(two(Connection::Seamless5), &pieces).unwrap();
    let b = run(two(Connection::Seamless5), &pieces).unwrap();
    assert_eq!(a, b);
}

// ---------------------------------------------------------------- resume

fn four() -> (AppendPlan, Vec<Vec<u8>>) {
    let clips = [
        C0,
        C1,
        Clip {
            in_ms: 2000,
            out_ms: 3480,
        },
        Clip {
            in_ms: 800,
            out_ms: 1800,
        },
    ];
    let mut items = vec![];
    let mut pieces = vec![];
    for (k, c) in clips.iter().enumerate() {
        items.push(item(
            *c,
            if k == 2 {
                Connection::Cut
            } else {
                Connection::Seamless5
            },
        ));
        let mut rest = frame_audio(*c);
        rest.push(ds(c.in_ms - 100, 2, k as u16, &[F]));
        rest.push(ds(c.in_ms + 300, 0, k as u16 + 1, &[]));
        pieces.push(piece_with(
            tracks(k as u64 * 0x100),
            gop_video(*c),
            rest,
            None,
        ));
    }
    let mut p = plan(items);
    p.chapters = vec![
        ChapterMark {
            at: t45(0),
            name: None,
        },
        ChapterMark {
            at: t45(3000),
            name: None,
        },
    ];
    (p, pieces)
}

/// Appends the first `k` items and stops without finishing.
fn stop_after(
    plan: &AppendPlan,
    pieces: &[Vec<u8>],
    k: usize,
    out: &mut Cursor<Vec<u8>>,
    rec: &mut Cursor<Vec<u8>>,
) {
    let mut a = Appender::open(plan.clone(), out, rec).unwrap();
    for (i, piece) in pieces.iter().enumerate().take(k) {
        assert_eq!(a.next_item(), Some(i));
        a.append(piece).unwrap();
    }
}

#[test]
fn resuming_after_any_item_gives_the_same_bytes_without_reading_earlier_pieces() {
    let (p, pieces) = four();
    let (whole, report) = run(p.clone(), &pieces).unwrap();
    for k in 0..=pieces.len() {
        let mut out = Cursor::new(vec![]);
        let mut rec = Cursor::new(vec![]);
        stop_after(&p, &pieces, k, &mut out, &mut rec);
        // Earlier pieces are replaced by bytes that are not Matroska: they
        // must not be read again.
        let mixed: Vec<Vec<u8>> = (0..pieces.len())
            .map(|i| {
                if i < k {
                    b"not a piece".to_vec()
                } else {
                    pieces[i].clone()
                }
            })
            .collect();
        let r = append_all(p.clone(), &mixed, &mut out, &mut rec).unwrap();
        assert_eq!(out.get_ref(), &whole, "resumed after {k} items");
        assert_eq!(r, report);
    }
}

#[test]
fn a_resume_shortens_a_longer_output_and_drops_a_torn_record_tail() {
    let (p, pieces) = four();
    let (whole, _) = run(p.clone(), &pieces).unwrap();
    for k in 1..pieces.len() {
        let mut out = Cursor::new(vec![]);
        let mut rec = Cursor::new(vec![]);
        stop_after(&p, &pieces, k, &mut out, &mut rec);
        let recorded = out.get_ref().len();
        let record_len = rec.get_ref().len();
        // Part of the next item written, and part of its entry.
        out.get_mut().extend(synth::packet_bytes(7, k as u64, 5000));
        rec.get_mut().extend(synth::packet_bytes(8, k as u64, 13));
        let a = Appender::open(p.clone(), &mut out, &mut rec).unwrap();
        assert_eq!(a.next_item(), Some(k));
        drop(a);
        assert_eq!(out.get_ref().len(), recorded);
        assert_eq!(rec.get_ref().len(), record_len);
        append_all(p.clone(), &pieces, &mut out, &mut rec).unwrap();
        assert_eq!(out.get_ref(), &whole);
    }
}

#[test]
fn a_corrupt_record_entry_resumes_from_the_entry_before_it() {
    let (p, pieces) = four();
    let (whole, _) = run(p.clone(), &pieces).unwrap();
    let mut out = Cursor::new(vec![]);
    let mut rec = Cursor::new(vec![]);
    stop_after(&p, &pieces, 1, &mut out, &mut rec);
    let one = (out.get_ref().len(), rec.get_ref().len());
    stop_after_more(&p, &pieces, 1, 3, &mut out, &mut rec);
    // Flip a byte in the second item's entry: it and the third are dropped.
    rec.get_mut()[one.1 + 20] ^= 0x40;
    let a = Appender::open(p.clone(), &mut out, &mut rec).unwrap();
    assert_eq!(a.next_item(), Some(1));
    drop(a);
    assert_eq!(out.get_ref().len(), one.0);
    assert_eq!(rec.get_ref().len(), one.1);
    append_all(p, &pieces, &mut out, &mut rec).unwrap();
    assert_eq!(out.get_ref(), &whole);
}

fn stop_after_more(
    plan: &AppendPlan,
    pieces: &[Vec<u8>],
    from: usize,
    to: usize,
    out: &mut Cursor<Vec<u8>>,
    rec: &mut Cursor<Vec<u8>>,
) {
    let mut a = Appender::open(plan.clone(), out, rec).unwrap();
    for (i, piece) in pieces.iter().enumerate().take(to).skip(from) {
        assert_eq!(a.next_item(), Some(i));
        a.append(piece).unwrap();
    }
}

#[test]
fn a_shorter_output_or_another_plans_record_is_refused() {
    let (p, pieces) = four();
    let mut out = Cursor::new(vec![]);
    let mut rec = Cursor::new(vec![]);
    stop_after(&p, &pieces, 2, &mut out, &mut rec);
    let recorded = out.get_ref().len() as u64;
    let rec_bytes = rec.get_ref().clone();

    let mut other = p.clone();
    other.title = Some("Another Title".into());
    let r = Appender::open(other, &mut out, &mut rec);
    assert_eq!(
        r.err(),
        Some(JoinError::AppendRecordMismatch {
            fault: RecordFault::OtherPlan
        })
    );
    // Refused without touching either file.
    assert_eq!(out.get_ref().len() as u64, recorded);
    assert_eq!(rec.get_ref(), &rec_bytes);

    out.get_mut().truncate(recorded as usize - 1);
    let r = Appender::open(p, &mut out, &mut rec);
    assert_eq!(
        r.err(),
        Some(JoinError::AppendOutputShort {
            recorded,
            found: recorded - 1
        })
    );
    assert_eq!(rec.get_ref(), &rec_bytes);
}

#[test]
fn finishing_again_after_a_finish_gives_the_same_bytes() {
    let (p, pieces) = four();
    let mut out = Cursor::new(vec![]);
    let mut rec = Cursor::new(vec![]);
    let first = append_all(p.clone(), &pieces, &mut out, &mut rec).unwrap();
    let bytes = out.get_ref().clone();
    let a = Appender::open(p, &mut out, &mut rec).unwrap();
    assert_eq!(a.next_item(), None);
    assert_eq!(a.finish().unwrap(), first);
    assert_eq!(out.get_ref(), &bytes);
}

#[test]
fn an_empty_record_starts_afresh_and_finish_before_the_end_is_refused() {
    let (p, pieces) = four();
    let (whole, _) = run(p.clone(), &pieces).unwrap();
    let mut out = Cursor::new(b"left by an earlier attempt".to_vec());
    let mut rec = Cursor::new(vec![]);
    let mut a = Appender::open(p.clone(), &mut out, &mut rec).unwrap();
    a.append(&pieces[0]).unwrap();
    assert_eq!(
        a.finish().unwrap_err(),
        JoinError::AppendIncomplete { next_item: 1 }
    );
    let mut out = Cursor::new(b"left by an earlier attempt".to_vec());
    let mut rec = Cursor::new(vec![]);
    append_all(p, &pieces, &mut out, &mut rec).unwrap();
    assert_eq!(out.get_ref(), &whole);
}

// ---------------------------------------------------------------- malformed pieces

#[test]
fn malformed_and_truncated_pieces_are_refused_without_panicking() {
    let pieces = [plain_piece(C0, 0), plain_piece(C1, 1)];
    let r = run(
        two(Connection::Cut),
        &[pieces[0].clone(), b"not matroska at all".to_vec()],
    );
    assert_eq!(
        r.unwrap_err(),
        JoinError::NotMatroska {
            input: InputRef::PlayItem(1)
        }
    );
    let len = pieces[1].len();
    for cut in (1..len).step_by(97).chain([len - 1, len - 2, 40]) {
        let mut cut_pieces = pieces.clone();
        cut_pieces[1].truncate(cut);
        // A cut inside an element is refused as truncated; one between
        // elements loses packets the seam or duration check misses.
        if let Ok((_, report)) = run(two(Connection::Seamless5), &cut_pieces) {
            assert!(cut > len / 2, "cut at {cut} accepted");
            assert_eq!(report.items, 2);
        }
    }
    // A flipped byte anywhere either is refused or still writes a file.
    for at in (0..len).step_by(53) {
        let mut bad = pieces.clone();
        bad[1][at] ^= 0xA5;
        let _ = run(two(Connection::Cut), &bad);
    }
    // After a refusal the appender takes nothing more.
    let mut out = Cursor::new(vec![]);
    let mut rec = Cursor::new(vec![]);
    let mut a = Appender::open(two(Connection::Cut), &mut out, &mut rec).unwrap();
    a.append(&pieces[0]).unwrap();
    assert!(a.append(&b"junk"[..]).is_err());
    assert_eq!(a.append(&pieces[1]), Err(JoinError::JobOutOfBounds));
}

#[test]
fn append_codes_are_stable() {
    assert_eq!(
        JoinError::AppendSeamCheckFailed {
            seam: 1,
            track: 2,
            gap_ns: 5,
            allowed_overlap_ns: 1,
            allowed_gap_ns: 1
        }
        .reason(),
        "TRANSCODE_JOIN_APPEND_SEAM_CHECK_FAILED"
    );
    assert_eq!(
        JoinError::AppendTrackMismatch {
            item: 1,
            track: 1,
            what: TrackMismatch::Kind
        }
        .reason(),
        "TRANSCODE_JOIN_APPEND_TRACK_MISMATCH"
    );
    assert_eq!(
        JoinError::AppendOutputShort {
            recorded: 2,
            found: 1
        }
        .reason(),
        "TRANSCODE_JOIN_APPEND_OUTPUT_SHORT"
    );
}

#[test]
fn a_piece_lists_its_tracks_from_its_header() {
    let piece = plain_piece(C0, 1);
    let listed = crate::piece_tracks(&piece[..], &JoinLimits::default()).expect("tracks");
    let listed: Vec<(u64, &str)> = listed
        .iter()
        .map(|track| (track.number, track.codec_id.as_str()))
        .collect();
    assert_eq!(listed, vec![(1, "V_AV1"), (2, "A_AC3"), (3, "S_HDMV/PGS")]);
}

/// A five-second item, for audio that stops well short of the title's end.
const LONG: Clip = Clip {
    in_ms: 1000,
    out_ms: 6000,
};

fn frames_missing(r: Result<(Vec<u8>, AppendReport), JoinError>) -> (usize, u64, i64, Option<i64>) {
    match r {
        Err(e @ JoinError::AppendFramesMissing { .. }) => {
            assert_eq!(e.reason(), reasons::TRANSCODE_JOIN_APPEND_FRAMES_MISSING);
            let JoinError::AppendFramesMissing {
                item,
                track,
                expected_ns,
                found_ns,
                ..
            } = e
            else {
                unreachable!()
            };
            (item, track, expected_ns, found_ns)
        }
        other => panic!("expected missing frames, got {other:?}"),
    }
}

#[test]
fn audio_missing_frames_inside_an_item_is_refused() {
    // The audio of the first item stops at 1.5 s on its clip and goes on
    // at 2.5 s: the seams on either side are clean.
    let mut a = audio(C0.in_ms - 96, 1500);
    a.extend(audio(2500, C0.out_ms + 96));
    let pieces = [
        piece_with(tracks(0), gop_video(C0), a, None),
        plain_piece(C1, 1),
    ];
    // The last frame before the hole starts at 1.472 s on the clip, 0.472 s
    // on the title; the next at 2.5 s, 1.5 s on the title.
    assert_eq!(
        frames_missing(run(two(Connection::Seamless5), &pieces)),
        (0, 2, 512_000_000, Some(1_500_000_000))
    );
}

#[test]
fn video_missing_frames_inside_an_item_is_refused() {
    // Four frames between two key frames are gone.
    let v = gop_video(C0)
        .into_iter()
        .filter(|p| !(2040..=2160).contains(&p.ts))
        .collect();
    let pieces = [piece_with(tracks(0), v, frame_audio(C0), None)];
    assert_eq!(
        frames_missing(run(plan(vec![item(C0, Connection::Cut)]), &pieces)),
        (0, 1, 1_040_000_000, Some(1_200_000_000))
    );
}

#[test]
fn variable_frame_rate_video_is_not_a_hole() {
    // Frames shown for one, two and three frame periods in turn, as a clip
    // that mixes rates shows them, regular again near the out-time.
    let c = LONG;
    let mut times = range(c.in_ms - 4 * FRAME, c.in_ms, FRAME);
    let mut t = c.in_ms;
    for step in [1, 2, 1, 3].iter().cycle() {
        if t >= c.out_ms - 400 {
            break;
        }
        times.push(t);
        t += step * FRAME;
    }
    times.extend(range(t, c.out_ms + 4 * FRAME, FRAME));
    let v = times
        .iter()
        .map(|&t| SynthPacket::simple(1, t, t == c.in_ms, synth::packet_bytes(1, t as u64, 24)))
        .collect();
    let pieces = [piece_with(tracks(0), v, frame_audio(c), None)];
    let (bytes, _) = run(plan(vec![item(c, Connection::Cut)]), &pieces).unwrap();
    let kept: Vec<i64> = times
        .iter()
        .filter(|&&t| t >= c.in_ms && t < c.out_ms)
        .map(|t| t - c.in_ms)
        .collect();
    assert_eq!(ts(&bytes, 1), kept);
}

#[test]
fn a_track_with_no_frame_in_a_short_item_is_refused() {
    // The second item has no audio. At a cut the gap it leaves is inside
    // the cut tolerance, so the seam check alone would let it through.
    let pieces = [
        plain_piece(C0, 0),
        piece_with(tracks(0x100), gop_video(C1), vec![], None),
    ];
    assert_eq!(
        frames_missing(run(two(Connection::Cut), &pieces)),
        (1, 2, 2_000_000_000, None)
    );
}

#[test]
fn audio_stopping_far_short_of_the_title_end_is_refused() {
    let pieces = [piece_with(
        tracks(0),
        gop_video(LONG),
        audio(LONG.in_ms - 96, LONG.in_ms + 1000),
        None,
    )];
    match run(plan(vec![item(LONG, Connection::Cut)]), &pieces) {
        Err(e @ JoinError::AppendDurationMismatch { .. }) => {
            assert_eq!(e.reason(), reasons::TRANSCODE_JOIN_APPEND_DURATION_MISMATCH);
            let JoinError::AppendDurationMismatch {
                track,
                expected_ns,
                found_ns,
                allowed_ns,
            } = e
            else {
                unreachable!()
            };
            assert_eq!(
                (track, expected_ns, found_ns, allowed_ns),
                (2, 5_000_000_000, 1_024_000_000, 2_000_000_000)
            );
        }
        other => panic!("expected a duration mismatch, got {other:?}"),
    }
}

#[test]
fn audio_ending_a_little_early_at_the_title_end_is_accepted() {
    // Disc audio may stop before the last frame of video: 1.33 s on one
    // real disc, a frame or two on most.
    for stop in [LONG.out_ms - 1330, LONG.out_ms - 64] {
        let pieces = [piece_with(
            tracks(0),
            gop_video(LONG),
            audio(LONG.in_ms - 96, stop),
            None,
        )];
        let (bytes, _) = run(plan(vec![item(LONG, Connection::Cut)]), &pieces).unwrap();
        let last = *ts(&bytes, 2).last().unwrap();
        assert!(last < stop - LONG.in_ms && last >= stop - LONG.in_ms - AFRAME);
    }
}

/// TrueHD access units (1/1200 s) from `first_us` on the clip's clock,
/// rounded to ms, a major sync every 120 units from the first; `sync_at`
/// marks more.
fn truehd_units(first_us: i64, to_ms: i64, sync_at: &[i64]) -> Vec<SynthPacket> {
    (0..)
        .map(|k: i64| (k, first_us + k * 2500 / 3))
        .take_while(|(_, us)| *us < to_ms * 1000)
        .map(|(k, us)| {
            let mut d = vec![0x80, 0x10, (k >> 8) as u8, k as u8, 0, 0, 0, 0, 0xAA];
            if k % 120 == 0 || sync_at.contains(&k) {
                d[4..8].copy_from_slice(&[0xF8, 0x72, 0x6F, 0xBA]);
            }
            SynthPacket::simple(2, (us + 500).div_euclid(1000), true, d)
        })
        .collect()
}

fn truehd_tracks() -> Vec<SynthTrack> {
    let mut t = tracks(0);
    t[1] = SynthTrack::truehd(2, 2);
    t
}

fn is_sync(p: &ReadPacket) -> bool {
    p.data.get(4..8) == Some(&[0xF8, 0x72, 0x6F, 0xBA])
}

#[test]
fn a_truehd_major_sync_just_before_the_in_time_is_kept_when_the_next_unit_is_not_one() {
    // The clip's first unit, a major sync, starts 0.667 ms before the
    // in-time and rounds to the tick before it; the unit after it is not a
    // major sync, so nothing up to the next one decodes without it.
    let units = truehd_units(C0.in_ms * 1000 - 667, C0.out_ms + 10, &[]);
    let in_window = units
        .iter()
        .filter(|p| p.ts >= C0.in_ms && p.ts < C0.out_ms)
        .count();
    assert!(!is_sync_packet(&units[1]) && units[0].ts < C0.in_ms);
    let pieces = [piece_with(truehd_tracks(), gop_video(C0), units, None)];
    let (bytes, _) = run(plan(vec![item(C0, Connection::Cut)]), &pieces).unwrap();
    let kept = packets(&bytes, 2);
    assert_eq!(kept.len(), in_window + 1);
    assert!(
        is_sync(&kept[0]),
        "the title's TrueHD starts with a major sync"
    );
    assert_eq!(kept[0].ts, 0);
    assert_eq!(kept[0].data[2..4], [0, 0]);
}

#[test]
fn a_truehd_item_starting_on_a_major_sync_keeps_only_its_window() {
    // The second unit is a major sync too, as at every seamless seam of
    // the measured discs: the unit before the in-time stays out.
    let units = truehd_units(C0.in_ms * 1000 - 667, C0.out_ms + 10, &[1]);
    let in_window = units
        .iter()
        .filter(|p| p.ts >= C0.in_ms && p.ts < C0.out_ms)
        .count();
    let pieces = [piece_with(truehd_tracks(), gop_video(C0), units, None)];
    let (bytes, _) = run(plan(vec![item(C0, Connection::Cut)]), &pieces).unwrap();
    let kept = packets(&bytes, 2);
    assert_eq!(kept.len(), in_window);
    assert!(is_sync(&kept[0]));
    assert_eq!(kept[0].data[2..4], [0, 1]);
}

fn is_sync_packet(p: &SynthPacket) -> bool {
    p.data.get(4..8) == Some(&[0xF8, 0x72, 0x6F, 0xBA])
}

/// Video presented every `pattern` periods in turn (a period of
/// `period_us`), from four frames before the in-time to past the
/// out-time, rounded to ms; the key frame at the in-time. `lose` drops the
/// frames presented at those ms on the clip.
fn paced(c: Clip, period_us: i64, pattern: &[i64], lose: &[i64]) -> Vec<SynthPacket> {
    let mut times: Vec<i64> = (1..=4)
        .rev()
        .map(|n| c.in_ms - (n * period_us + 500) / 1000)
        .collect();
    let mut cum = 0;
    for p in pattern.iter().cycle() {
        let t = c.in_ms + (cum + 500) / 1000;
        if t >= c.out_ms + 4 * period_us / 1000 {
            break;
        }
        times.push(t);
        cum += p * period_us;
    }
    times
        .into_iter()
        .filter(|t| !lose.contains(t))
        .map(|t| SynthPacket::simple(1, t, t == c.in_ms, synth::packet_bytes(1, t as u64, 24)))
        .collect()
}

fn paced_tracks(frame_us: i64) -> Vec<SynthTrack> {
    let mut t = tracks(0);
    t[0].default_duration_ns = Some(frame_us as u64 * 1000);
    t
}

const P24: i64 = 1_001_000 / 24;
const P60: i64 = 1_001_000 / 60;

fn one_item(
    c: Clip,
    tracks: Vec<SynthTrack>,
    video: Vec<SynthPacket>,
) -> Result<(Vec<u8>, AppendReport), JoinError> {
    run(
        plan(vec![item(c, Connection::Cut)]),
        &[piece_with(tracks, video, frame_audio(c), None)],
    )
}

#[test]
fn film_rate_and_59_94_video_without_losses_is_accepted() {
    for period in [P24, P60] {
        one_item(C0, paced_tracks(period), paced(C0, period, &[1], &[])).unwrap();
    }
}

#[test]
fn one_frame_lost_in_film_rate_video_is_refused() {
    // 23.976 fps: steps of 41 and 42 ms; the frame at 2.001 s is lost.
    let v = paced(C0, P24, &[1], &[2001]);
    let (item, track, _, found) = frames_missing(one_item(C0, paced_tracks(P24), v));
    assert_eq!((item, track, found), (0, 1, Some(1_043_000_000)));
}

#[test]
fn one_frame_lost_in_59_94_video_is_refused() {
    // Steps of 16 and 17 ms; the frame at 2.001 s is lost.
    let v = paced(C0, P60, &[1], &[2001]);
    let (item, track, _, found) = frames_missing(one_item(C0, paced_tracks(P60), v));
    assert_eq!((item, track, found), (0, 1, Some(1_018_000_000)));
}

#[test]
fn one_frame_lost_beside_a_reorder_group_is_refused() {
    // Decode order: each anchor, then the two B-frames before it; the
    // B-frame at 2.04 s is lost.
    let mut v = vec![];
    let mut a = C0.in_ms;
    while a < C0.out_ms + 9 * FRAME {
        for t in [a, a - 2 * FRAME, a - FRAME] {
            if t >= C0.in_ms && t != 2040 {
                v.push(SynthPacket::simple(
                    1,
                    t,
                    t == C0.in_ms,
                    synth::packet_bytes(1, t as u64, 24),
                ));
            }
        }
        a += 3 * FRAME;
    }
    assert_eq!(
        frames_missing(run(
            plan(vec![item(C0, Connection::Cut)]),
            &[piece_with(tracks(0), v, frame_audio(C0), None)]
        )),
        (0, 1, 1_040_000_000, Some(1_080_000_000))
    );
}

#[test]
fn pulldown_at_59_94_is_accepted() {
    // 2:3 repeats: frames shown for two and three 59.94 periods in turn.
    let v = paced(C0, P60, &[2, 3], &[]);
    one_item(C0, paced_tracks(2 * P60), v).unwrap();
}

#[test]
fn a_clip_mixing_native_59_94_and_pulldown_is_accepted() {
    // Native 59.94 for 0.6 s, 2:3 repeats for 0.8 s, native again to the
    // end. Every 2:3 step is a long one: about a fifth of the item's steps.
    let native = paced(C0, P60, &[1], &[]);
    let pulled = paced(C0, P60, &[2, 3], &[]);
    let (from, to) = (C0.in_ms + 600, C0.in_ms + 1400);
    let mut v: Vec<SynthPacket> = native
        .iter()
        .filter(|p| p.ts < from)
        .cloned()
        .chain(pulled.into_iter().filter(|p| p.ts >= from && p.ts < to))
        .collect();
    let resume = v.last().unwrap().ts + 50;
    v.extend(native.into_iter().filter(|p| p.ts >= resume));
    one_item(C0, paced_tracks(P60), v).unwrap();
}

#[test]
fn one_frame_lost_in_a_short_item_is_refused() {
    let short = Clip {
        in_ms: 1000,
        out_ms: 1200,
    };
    let v = gop_video(short)
        .into_iter()
        .filter(|p| p.ts != 1080)
        .collect();
    assert_eq!(
        frames_missing(one_item(short, tracks(0), v)),
        (0, 1, 80_000_000, Some(120_000_000))
    );
}

#[test]
fn the_last_frame_lost_before_a_cut_is_refused() {
    // The seam's cut tolerance would let the gap through.
    let v = gop_video(C0).into_iter().filter(|p| p.ts != 2960).collect();
    let pieces = [
        piece_with(tracks(0), v, frame_audio(C0), None),
        plain_piece(C1, 1),
    ];
    assert_eq!(
        frames_missing(run(two(Connection::Cut), &pieces)),
        (0, 1, 1_960_000_000, Some(2_000_000_000))
    );
}

// ---------------------------------------------------------------- tracks an item does not carry

/// Video and audio only: a DVD title's piece with no subpicture packet.
fn av_tracks(uid_base: u64) -> Vec<SynthTrack> {
    let mut t = tracks(uid_base);
    t.truncate(2);
    t
}

#[test]
fn a_track_the_first_item_does_not_carry_takes_its_header_from_the_first_that_does() {
    let g = ds(5200, 2, 1, &[N]);
    let h = ds(5600, 0, 2, &[]);
    let mut rest1 = frame_audio(C1);
    rest1.extend([g.clone(), h.clone()]);
    let pieces = [
        piece_with(av_tracks(0), gop_video(C0), frame_audio(C0), None),
        piece_with(tracks(0x100), gop_video(C1), rest1, None),
    ];
    let mut p = two(Connection::Seamless5);
    p.items[0].tracks[2] = None;
    let (bytes, report) = run(p, &pieces).unwrap();
    let got: Vec<(i64, Vec<u8>)> = packets(&bytes, 3)
        .into_iter()
        .map(|p| (p.ts, p.data))
        .collect();
    assert_eq!(got, [(2200, g.data), (2600, h.data)]);
    assert_eq!(report.tracks.len(), 3);
    assert_eq!(report.tracks[2].packets, 2);
    assert!(report.tracks[2].pgs.is_some());
    // The other tracks are whole across the seam.
    assert_eq!(ts(&bytes, 1), range(0, 3000, FRAME));
}

#[test]
fn audio_an_item_does_not_carry_is_left_out_of_that_item_without_a_seam_failure() {
    // The middle item has no audio: a seamless join would fail on the gap
    // if the item were planned to carry it.
    let c2 = Clip {
        in_ms: 8000,
        out_ms: 9000,
    };
    let mid = piece_with(vec![tracks(0x100).remove(0)], gop_video(C1), vec![], None);
    let pieces = [
        plain_piece(C0, 0),
        mid,
        piece_with(tracks(0x200), gop_video(c2), frame_audio(c2), None),
    ];
    let mut p = plan(vec![
        item(C0, Connection::Cut),
        item(C1, Connection::Seamless5),
        item(c2, Connection::Seamless5),
    ]);
    p.items[1].tracks = vec![Some(1), None, None];
    let (bytes, report) = run(p, &pieces).unwrap();
    let audio = ts(&bytes, 2);
    assert!(audio.iter().all(|t| *t < 2000 || *t >= 3000), "{audio:?}");
    assert!(audio.iter().any(|t| *t >= 3000));
    assert_eq!(ts(&bytes, 1), range(0, 4000, FRAME));
    assert_eq!(report.duration_ns, 4_000_000_000);
}

#[test]
fn a_track_the_last_item_does_not_carry_skips_the_end_check() {
    let pieces = [
        plain_piece(C0, 0),
        piece_with(vec![tracks(0x100).remove(0)], gop_video(C1), vec![], None),
    ];
    let mut p = two(Connection::Seamless5);
    p.items[1].tracks = vec![Some(1), None, None];
    let (bytes, _) = run(p, &pieces).unwrap();
    assert!(ts(&bytes, 2).iter().all(|t| *t < 2000));
}

#[test]
fn a_track_no_item_carries_is_a_plan_fault() {
    let mut p = two(Connection::Cut);
    p.items[0].tracks[2] = None;
    p.items[1].tracks[2] = None;
    let pieces = [plain_piece(C0, 0), plain_piece(C1, 1)];
    match run(p, &pieces) {
        Err(JoinError::AppendPlanInvalid { fault }) => {
            assert_eq!(fault, PlanFault::TrackNotCarried { track: 2 })
        }
        other => panic!("expected a plan fault, got {other:?}"),
    }
}

#[test]
fn a_track_an_item_leaves_out_changes_the_plans_fingerprint() {
    let a = two(Connection::Cut);
    let mut b = two(Connection::Cut);
    b.items[1].tracks[2] = None;
    assert_ne!(
        crate::append::fingerprint(&a, None),
        crate::append::fingerprint(&b, None)
    );
}
