//! The appender merging two Dolby Vision layers into one track, over
//! synthetic two-layer HEVC pieces built here.

use std::io::Cursor;

use crate::ebml::id;
use crate::synth::{self, SynthFile, SynthPacket, SynthTrack};
use crate::tests::{child, children_no_crc, layout_of, uint};
use crate::{
    AppendPlan, AppendReport, Appender, Connection, DolbyVisionLayers, DolbyVisionReport,
    DvLayerMalformation, DvLayerMismatch, JoinError, JoinLimits, OutputTrack, PlanFault, PlayItem,
    SeamTolerance, Ticks45k, TrackMismatch, append_all, append_all_layered, reasons,
};

const SCALE: u64 = 1_000_000;
const FRAME: i64 = 40;
const AFRAME: i64 = 32;
const GOP: i64 = 12;

const AUD: [u8; 3] = [0x46, 0x01, 0x50];
const EOS: [u8; 2] = [0x48, 0x01];
const WRAP: [u8; 2] = [0x7E, 0x01];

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
const C2: Clip = Clip {
    in_ms: 2000,
    out_ms: 3480,
};

fn t45(ms: i64) -> Ticks45k {
    Ticks45k(ms as u64 * 45)
}

/// The base layer's slice at `t`: a TRAIL_R NAL unit carrying `t`.
fn bl_slice(t: i64) -> Vec<u8> {
    [&[0x02, 0x01, 0xB1][..], &t.to_be_bytes()].concat()
}

/// The enhancement layer's slice at `t`.
fn el_slice(t: i64) -> Vec<u8> {
    [&[0x02, 0x01, 0xE1][..], &t.to_be_bytes()].concat()
}

/// The enhancement layer's SEI at `t` (a prefix SEI, type 39).
fn el_sei(t: i64) -> Vec<u8> {
    [&[0x4E, 0x01, 0x05][..], &t.to_be_bytes()].concat()
}

/// The RPU at `t` (type 62).
fn rpu(t: i64) -> Vec<u8> {
    [&[0x7C, 0x01, 0x19][..], &t.to_be_bytes()].concat()
}

fn wrap(n: Vec<u8>) -> Vec<u8> {
    [&WRAP[..], &n].concat()
}

/// How the two layers' blocks are laid out in a piece.
#[derive(Clone, Copy)]
struct Layers {
    bl_size: usize,
    el_size: usize,
}

const L44: Layers = Layers {
    bl_size: 4,
    el_size: 4,
};

fn tracks(uid_base: u64, l: Layers, el_level: u8) -> Vec<SynthTrack> {
    let mut bl = SynthTrack::hevc(1, uid_base + 1, l.bl_size, (3840, 2160), 153);
    bl.default_duration_ns = Some(FRAME as u64 * 1_000_000);
    let mut el = SynthTrack::hevc(2, uid_base + 2, l.el_size, (1920, 1080), el_level);
    el.default_duration_ns = Some(FRAME as u64 * 1_000_000);
    vec![bl, el, SynthTrack::ac3(3, uid_base + 3)]
}

fn bl_frame(t: i64, size: usize) -> Vec<u8> {
    synth::length_prefixed(&[AUD.to_vec(), bl_slice(t)], size)
}

fn el_frame(t: i64, size: usize) -> Vec<u8> {
    synth::length_prefixed(
        &[AUD.to_vec(), el_sei(t), el_slice(t), rpu(t), EOS.to_vec()],
        size,
    )
}

/// The merged access unit the output should carry for source time `t`.
fn merged(t: i64, size: usize) -> Vec<u8> {
    synth::length_prefixed(
        &[
            AUD.to_vec(),
            bl_slice(t),
            wrap(el_sei(t)),
            wrap(el_slice(t)),
            rpu(t),
        ],
        size,
    )
}

/// Both layers' frames, each base layer block followed by its enhancement
/// layer block; a key frame every GOP, one at the in-time.
fn video(c: Clip, l: Layers) -> Vec<SynthPacket> {
    let mut v = vec![];
    let mut t = c.in_ms - 4 * FRAME;
    while t < c.out_ms + 4 * FRAME {
        let key = (t - c.in_ms).rem_euclid(GOP * FRAME) == 0;
        v.push(SynthPacket::simple(1, t, key, bl_frame(t, l.bl_size)));
        v.push(SynthPacket::simple(2, t, key, el_frame(t, l.el_size)));
        t += FRAME;
    }
    v
}

fn audio(c: Clip) -> Vec<SynthPacket> {
    (0..)
        .map(|n| c.in_ms - 3 * AFRAME + n * AFRAME)
        .take_while(|t| *t < c.out_ms + 3 * AFRAME)
        .map(|t| SynthPacket::simple(3, t, true, synth::packet_bytes(3, t as u64, 12)))
        .collect()
}

fn piece_of(tracks: Vec<SynthTrack>, video: Vec<SynthPacket>, audio: Vec<SynthPacket>) -> Vec<u8> {
    let mut out = vec![];
    let mut r = audio.into_iter().peekable();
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
        ..SynthFile::default()
    }
    .to_bytes(&out)
}

fn piece(c: Clip, k: u64, l: Layers) -> Vec<u8> {
    piece_with(c, k, l, |v| v)
}

fn piece_with(
    c: Clip,
    k: u64,
    l: Layers,
    edit: impl FnOnce(Vec<SynthPacket>) -> Vec<SynthPacket>,
) -> Vec<u8> {
    piece_of(tracks(k * 0x100, l, 90), edit(video(c, l)), audio(c))
}

fn item(c: Clip, connection: Connection) -> PlayItem {
    PlayItem {
        in_time: t45(c.in_ms),
        out_time: t45(c.out_ms),
        connection,
        tracks: vec![Some(1), Some(3)],
    }
}

fn plan(clips: &[Clip]) -> AppendPlan {
    AppendPlan {
        items: clips
            .iter()
            .enumerate()
            .map(|(k, c)| {
                item(
                    *c,
                    if k == 0 {
                        Connection::Cut
                    } else {
                        Connection::Seamless5
                    },
                )
            })
            .collect(),
        tracks: vec![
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

fn layers(n: usize) -> Option<DolbyVisionLayers> {
    Some(DolbyVisionLayers {
        track: 0,
        enhancement_layer: vec![2; n],
    })
}

fn run(
    plan: AppendPlan,
    layers: Option<DolbyVisionLayers>,
    pieces: &[Vec<u8>],
) -> Result<(Vec<u8>, AppendReport), JoinError> {
    let mut out = Cursor::new(vec![]);
    let mut rec = Cursor::new(vec![]);
    let report = append_all_layered(plan, layers, pieces, &mut out, &mut rec)?;
    Ok((out.into_inner(), report))
}

/// The output's video packets: (output ts, data).
fn video_out(bytes: &[u8]) -> Vec<(i64, Vec<u8>)> {
    synth::read_packets(bytes)
        .unwrap()
        .into_iter()
        .filter(|p| p.track == 1)
        .map(|p| (p.ts, p.data))
        .collect()
}

/// The source time a merged packet's base layer slice carries.
fn source_ts(data: &[u8], size: usize) -> i64 {
    // AUD (size + 3 bytes), then the slice: its length, 3 header bytes, t.
    let at = size + AUD.len() + size + 3;
    i64::from_be_bytes(data[at..at + 8].try_into().unwrap())
}

fn first_track_entry(bytes: &[u8]) -> Vec<u8> {
    let l = layout_of(bytes, true);
    let tracks = &l
        .level1
        .iter()
        .find(|(e, _, _)| *e == id::TRACKS)
        .unwrap()
        .2;
    child(tracks, id::TRACK_ENTRY)
}

fn mismatch(
    r: Result<(Vec<u8>, AppendReport), JoinError>,
) -> (usize, Option<i64>, DvLayerMismatch) {
    match r {
        Err(e @ JoinError::AppendDvLayerMismatch { .. }) => {
            assert_eq!(e.reason(), reasons::TRANSCODE_JOIN_APPEND_DV_LAYER_MISMATCH);
            let JoinError::AppendDvLayerMismatch {
                item,
                timestamp,
                what,
            } = e
            else {
                unreachable!()
            };
            (item, timestamp, what)
        }
        other => panic!("expected a layer mismatch, got {other:?}"),
    }
}

fn malformed(
    r: Result<(Vec<u8>, AppendReport), JoinError>,
) -> (usize, Option<i64>, DvLayerMalformation) {
    match r {
        Err(e @ JoinError::AppendDvLayerMalformed { .. }) => {
            assert_eq!(
                e.reason(),
                reasons::TRANSCODE_JOIN_APPEND_DV_LAYER_MALFORMED
            );
            let JoinError::AppendDvLayerMalformed {
                item,
                timestamp,
                what,
            } = e
            else {
                unreachable!()
            };
            (item, timestamp, what)
        }
        other => panic!("expected malformed layers, got {other:?}"),
    }
}

// ---------------------------------------------------------------- merging

#[test]
fn every_kept_frame_carries_its_enhancement_layer_with_the_rpu_last() {
    let clips = [C0, C1];
    let pieces: Vec<_> = clips
        .iter()
        .enumerate()
        .map(|(k, c)| piece(*c, k as u64, L44))
        .collect();
    let (bytes, report) = run(plan(&clips), layers(2), &pieces).unwrap();

    // The same frames as the base layer alone, each merged exactly.
    let (base_only, _) = run(plan(&clips), None, &pieces).unwrap();
    let got = video_out(&bytes);
    let want_ts: Vec<i64> = video_out(&base_only).iter().map(|p| p.0).collect();
    assert_eq!(got.iter().map(|p| p.0).collect::<Vec<_>>(), want_ts);
    assert!(!got.is_empty());
    for (_, data) in &got {
        let t = source_ts(data, 4);
        assert_eq!(data, &merged(t, 4), "frame at source {t} ms");
    }

    assert_eq!(
        report.tracks[0].dolby_vision,
        Some(DolbyVisionReport {
            profile: 7,
            // 3840x2160 at 25 frames a second.
            level: 7,
            access_units: got.len() as u64,
        })
    );
    assert_eq!(report.tracks[1].dolby_vision, None);
    // No enhancement layer track of its own.
    assert_eq!(report.tracks.len(), 2);
    assert!(
        synth::read_packets(&bytes)
            .unwrap()
            .iter()
            .all(|p| p.track != 3)
    );

    // The track keeps the base layer's hvcC and gains the mappings.
    let te = first_track_entry(&bytes);
    assert_eq!(child(&te, id::CODEC_PRIVATE), synth::hevcc(4, 153));
    let maps: Vec<&[u8]> = children_no_crc(&te)
        .filter(|(e, _)| *e == id::BLOCK_ADDITION_MAPPING)
        .map(|(_, p)| p)
        .collect();
    assert_eq!(maps.len(), 2);
    assert_eq!(uint(maps[0], id::BLOCK_ADD_ID_TYPE), 0x6476_6343);
    assert_eq!(
        child(maps[0], id::BLOCK_ADD_ID_NAME),
        b"Dolby Vision configuration"
    );
    let mut dvcc = vec![0x01, 0x00, 0x0E, 0x3F, 0x60];
    dvcc.resize(24, 0);
    assert_eq!(child(maps[0], id::BLOCK_ADD_ID_EXTRA_DATA), dvcc);
    assert_eq!(uint(maps[1], id::BLOCK_ADD_ID_TYPE), 0x6876_6345);
    assert_eq!(
        child(maps[1], id::BLOCK_ADD_ID_EXTRA_DATA),
        synth::hevcc(4, 90)
    );
}

#[test]
fn layers_with_different_nal_length_sizes_merge_at_the_base_layers() {
    for (bl_size, el_size) in [(4, 2), (2, 4), (4, 1), (1, 4)] {
        let l = Layers { bl_size, el_size };
        let (bytes, _) = run(plan(&[C0]), layers(1), &[piece(C0, 0, l)]).unwrap();
        let got = video_out(&bytes);
        assert!(!got.is_empty());
        for (_, data) in &got {
            let t = source_ts(data, bl_size);
            assert_eq!(data, &merged(t, bl_size), "{bl_size}/{el_size} at {t}");
        }
    }
}

#[test]
fn an_enhancement_layer_block_just_behind_its_base_layer_block_still_pairs() {
    // Each enhancement layer block two frames late in the file.
    let p = piece_with(C0, 0, L44, |v| {
        let (bl, el): (Vec<_>, Vec<_>) = v.into_iter().partition(|p| p.track == 1);
        let mut out = vec![];
        let mut el = el.into_iter();
        for (n, b) in bl.into_iter().enumerate() {
            out.push(b);
            if n >= 2 {
                out.extend(el.next());
            }
        }
        out.extend(el);
        out
    });
    let (a, _) = run(plan(&[C0]), layers(1), &[p]).unwrap();
    let (b, _) = run(plan(&[C0]), layers(1), &[piece(C0, 0, L44)]).unwrap();
    assert_eq!(video_out(&a), video_out(&b));
}

#[test]
fn a_plan_without_layers_ignores_the_enhancement_layer_track() {
    let clips = [C0, C1];
    let pieces: Vec<_> = clips
        .iter()
        .enumerate()
        .map(|(k, c)| piece(*c, k as u64, L44))
        .collect();
    let mut out = Cursor::new(vec![]);
    let mut rec = Cursor::new(vec![]);
    let report = append_all(plan(&clips), &pieces, &mut out, &mut rec).unwrap();
    let (bytes, layered_none) = run(plan(&clips), None, &pieces).unwrap();
    assert_eq!(out.get_ref(), &bytes);
    assert_eq!(report, layered_none);
    assert!(report.tracks.iter().all(|t| t.dolby_vision.is_none()));
    for (_, data) in video_out(&bytes) {
        let t = source_ts(&data, 4);
        assert_eq!(data, bl_frame(t, 4));
    }
    let te = first_track_entry(&bytes);
    assert!(children_no_crc(&te).all(|(e, _)| e != id::BLOCK_ADDITION_MAPPING));
}

// ---------------------------------------------------------------- trimming

#[test]
fn frames_outside_the_window_need_no_partner() {
    // Enhancement layer blocks missing before the in-time and past the
    // out-time; and one with no base layer block before the in-time.
    let p = piece_with(C0, 0, L44, |mut v| {
        v.retain(|p| p.track == 1 || (p.ts >= C0.in_ms && p.ts < C0.out_ms));
        v.insert(
            0,
            SynthPacket::simple(2, C0.in_ms - 300, false, el_frame(0, 4)),
        );
        v
    });
    let (a, ra) = run(plan(&[C0]), layers(1), &[p]).unwrap();
    let (b, rb) = run(plan(&[C0]), layers(1), &[piece(C0, 0, L44)]).unwrap();
    assert_eq!(a, b);
    assert_eq!(ra, rb);
}

#[test]
fn the_seam_trim_keeps_layers_together() {
    // Item 1 starts at a key frame after its in-time; frames held past
    // item 0's out-time are kept: every kept frame is merged with its own
    // enhancement layer.
    let late = Clip {
        in_ms: 5020,
        out_ms: 6000,
    };
    let clips = [C0, late, C2];
    let pieces = vec![
        piece(C0, 0, L44),
        piece_of(tracks(0x100, L44, 90), video(C1, L44), audio(late)),
        piece(C2, 2, L44),
    ];
    // A cut at the late start: the seam is not checked.
    let mut p = plan(&clips);
    p.items[1].connection = Connection::Cut;
    let (bytes, report) = run(p.clone(), layers(3), &pieces).unwrap();
    let got = video_out(&bytes);
    for (_, data) in &got {
        let t = source_ts(data, 4);
        assert_eq!(data, &merged(t, 4));
    }
    // Item 1's first frame is its first key frame at or after 5020 ms.
    assert!(got.iter().any(|(_, d)| source_ts(d, 4) == 5480));
    assert!(
        !got.iter()
            .any(|(_, d)| (5000..5480).contains(&source_ts(d, 4)))
    );
    let (base_only, base_report) = run(p, None, &pieces).unwrap();
    assert_eq!(
        got.iter().map(|p| p.0).collect::<Vec<_>>(),
        video_out(&base_only)
            .iter()
            .map(|p| p.0)
            .collect::<Vec<_>>()
    );
    assert_eq!(report.seams, base_report.seams);
}

// ---------------------------------------------------------------- refusals

#[test]
fn a_kept_frame_without_its_enhancement_layer_is_refused() {
    let gone = C0.in_ms + 5 * FRAME;
    let p = piece_with(C0, 0, L44, |mut v| {
        v.retain(|p| !(p.track == 2 && p.ts == gone));
        v
    });
    assert_eq!(
        mismatch(run(plan(&[C0]), layers(1), &[p])),
        (0, Some(gone), DvLayerMismatch::MissingEnhancement)
    );
}

#[test]
fn an_enhancement_layer_block_without_a_frame_is_refused() {
    let extra = C0.in_ms + 5 * FRAME + 20;
    let p = piece_with(C0, 0, L44, |mut v| {
        let at = v.iter().position(|p| p.ts > extra).unwrap();
        v.insert(at, SynthPacket::simple(2, extra, false, el_frame(extra, 4)));
        v
    });
    assert_eq!(
        mismatch(run(plan(&[C0]), layers(1), &[p])),
        (0, Some(extra), DvLayerMismatch::MissingBase)
    );
}

#[test]
fn rpu_count_other_than_one_is_refused() {
    let at = C0.in_ms + 3 * FRAME;
    for (nals, what) in [
        (
            vec![el_slice(at), rpu(at), rpu(at)],
            DvLayerMalformation::MultipleRpus,
        ),
        (vec![el_slice(at)], DvLayerMalformation::NoRpu),
    ] {
        let p = piece_with(C1, 1, L44, |mut v| {
            for x in v.iter_mut() {
                if x.track == 2 && x.ts == at + C1.in_ms - C0.in_ms {
                    x.data = synth::length_prefixed(&nals, 4);
                }
            }
            v
        });
        let ts = at + C1.in_ms - C0.in_ms;
        assert_eq!(
            malformed(run(plan(&[C0, C1]), layers(2), &[piece(C0, 0, L44), p])),
            (1, Some(ts), what)
        );
    }
}

#[test]
fn a_truncated_nal_length_is_refused() {
    let at = C0.in_ms + 2 * FRAME;
    let p = piece_with(C0, 0, L44, |mut v| {
        for x in v.iter_mut() {
            if x.track == 2 && x.ts == at {
                x.data.truncate(x.data.len() - 1);
            }
        }
        v
    });
    assert_eq!(
        malformed(run(plan(&[C0]), layers(1), &[p])),
        (0, Some(at), DvLayerMalformation::NalLength)
    );
}

#[test]
fn a_missing_enhancement_layer_stream_overflows_the_pairing_window() {
    // More base layer frames than the window holds, and no enhancement
    // layer at all.
    let long = Clip {
        in_ms: 1000,
        out_ms: 5000,
    };
    let p = piece_with(long, 0, L44, |mut v| {
        v.retain(|p| p.track == 1);
        v
    });
    let (item, ts, what) = mismatch(run(plan(&[long]), layers(1), &[p]));
    assert_eq!((item, what), (0, DvLayerMismatch::PairingWindow));
    assert!(ts.is_some());
}

#[test]
fn layer_tracks_must_be_hevc_and_consistent() {
    // A base layer that is not HEVC.
    let mut t = tracks(0, L44, 90);
    let mut av1 = SynthTrack::video(1, 1);
    av1.default_duration_ns = Some(FRAME as u64 * 1_000_000);
    t[0] = av1;
    let p = piece_of(t, video(C0, L44), audio(C0));
    assert_eq!(
        mismatch(run(plan(&[C0]), layers(1), &[p])),
        (0, None, DvLayerMismatch::NotHevc)
    );

    // An enhancement layer track the piece does not have.
    let l = Some(DolbyVisionLayers {
        track: 0,
        enhancement_layer: vec![9],
    });
    assert_eq!(
        mismatch(run(plan(&[C0]), l, &[piece(C0, 0, L44)])),
        (
            0,
            None,
            DvLayerMismatch::EnhancementTrack(TrackMismatch::Missing)
        )
    );

    // A later item's enhancement layer with another configuration.
    let other = piece_of(tracks(0x100, L44, 93), video(C1, L44), audio(C1));
    assert_eq!(
        mismatch(run(plan(&[C0, C1]), layers(2), &[piece(C0, 0, L44), other])),
        (
            1,
            None,
            DvLayerMismatch::EnhancementTrack(TrackMismatch::CodecPrivate)
        )
    );

    // A base layer with no frame rate.
    let mut t = tracks(0, L44, 90);
    t[0].default_duration_ns = None;
    let p = piece_of(t, video(C0, L44), audio(C0));
    assert_eq!(
        malformed(run(plan(&[C0]), layers(1), &[p])),
        (0, None, DvLayerMalformation::BaseLayerFormat)
    );
}

#[test]
fn layer_plans_that_do_not_fit_are_refused() {
    let fault = |l: DolbyVisionLayers| match run(plan(&[C0, C1]), Some(l), &[vec![], vec![]]) {
        Err(JoinError::AppendPlanInvalid { fault }) => fault,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        fault(DolbyVisionLayers {
            track: 2,
            enhancement_layer: vec![2, 2],
        }),
        PlanFault::DolbyVisionTrack
    );
    assert_eq!(
        fault(DolbyVisionLayers {
            track: 0,
            enhancement_layer: vec![2],
        }),
        PlanFault::DolbyVisionLayerMap { item: 1 }
    );
    assert_eq!(
        fault(DolbyVisionLayers {
            track: 0,
            enhancement_layer: vec![2, 3],
        }),
        PlanFault::DolbyVisionLayerMap { item: 1 }
    );
}

// ---------------------------------------------------------------- resume

#[test]
fn resuming_a_layered_append_gives_the_same_bytes() {
    let clips = [C0, C1, C2];
    let pieces: Vec<_> = clips
        .iter()
        .enumerate()
        .map(|(k, c)| piece(*c, k as u64, L44))
        .collect();
    let p = plan(&clips);
    let (whole, report) = run(p.clone(), layers(3), &pieces).unwrap();
    for k in 0..=pieces.len() {
        let mut out = Cursor::new(vec![]);
        let mut rec = Cursor::new(vec![]);
        {
            let mut a = Appender::open_layered(p.clone(), layers(3), &mut out, &mut rec).unwrap();
            for (i, piece) in pieces.iter().enumerate().take(k) {
                assert_eq!(a.next_item(), Some(i));
                a.append(piece).unwrap();
            }
        }
        let mixed: Vec<Vec<u8>> = (0..pieces.len())
            .map(|i| {
                if i < k {
                    b"not a piece".to_vec()
                } else {
                    pieces[i].clone()
                }
            })
            .collect();
        let r = append_all_layered(p.clone(), layers(3), &mixed, &mut out, &mut rec).unwrap();
        assert_eq!(out.get_ref(), &whole, "resumed after {k} items");
        assert_eq!(r, report);
    }

    // A record written without layers is another plan's.
    let mut out = Cursor::new(vec![]);
    let mut rec = Cursor::new(vec![]);
    {
        let mut a = Appender::open(p.clone(), &mut out, &mut rec).unwrap();
        a.append(&pieces[0]).unwrap();
    }
    assert!(matches!(
        Appender::open_layered(p, layers(3), &mut out, &mut rec).err(),
        Some(JoinError::AppendRecordMismatch { .. })
    ));
}
