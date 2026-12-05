//! Round trips over synthetic inputs built here, and every refusal.

use std::collections::BTreeMap;
use std::io::Cursor;
use std::ops::Range;

use crate::ebml::{self, id};
use crate::synth::{self, ReadPacket, SynthFile, SynthPacket, SynthTrack};
use crate::{JoinError, JoinJob, JoinLimits, JoinReport, SidePiece, TrackContinuation, join};

const VIDEO_UID: u64 = 0xA1;
const OPUS_UID: u64 = 0xB1;
const THD_UID: u64 = 0xB2;
const SUB_UID: u64 = 0xB3;
const GOP: u64 = 24;

/// Frame `i` at 24000/1001 fps, in ms, as a muxer rounds it.
fn frame_ts(i: u64) -> i64 {
    ((u128::from(i) * 41_708_333 + 500_000) / 1_000_000) as i64
}

/// Frames in decode order: a key frame every GOP, the rest in swapped
/// pairs, as B-frames arrive.
fn frames(range: Range<u64>, seed: u64) -> Vec<SynthPacket> {
    let mut order = vec![];
    let mut i = range.start;
    while i < range.end {
        if i % GOP == 0 || i == range.start {
            order.push(i);
            i += 1;
        } else if i + 1 < range.end && (i + 1) % GOP != 0 {
            order.push(i + 1);
            order.push(i);
            i += 2;
        } else {
            order.push(i);
            i += 1;
        }
    }
    order
        .into_iter()
        .map(|f| {
            SynthPacket::simple(
                1,
                frame_ts(f),
                f % GOP == 0 || f == range.start,
                synth::packet_bytes(1, f + seed, 64 + (f % 7) as usize),
            )
        })
        .collect()
}

fn segment_file(video: SynthTrack) -> SynthFile {
    let uid = video.uid;
    SynthFile {
        scale: 1_000_000,
        title: Some("segment".into()),
        tracks: vec![video],
        tags: Some(synth::tags(&[
            (uid, "DURATION", "00:00:01.000000000"),
            (uid, "ENCODER", "synthetic-av1"),
        ])),
        sized_segment: true,
        ..SynthFile::default()
    }
}

fn segment(range: Range<u64>) -> (Vec<u8>, Vec<SynthPacket>) {
    let p = frames(range, 0);
    (
        segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&p),
        p,
    )
}

fn opus(k: i64, seed: u64) -> SynthPacket {
    SynthPacket::simple(
        1,
        k * 20 - 7,
        true,
        synth::packet_bytes(10 + seed, k as u64, 40),
    )
}

fn thd(k: i64) -> SynthPacket {
    SynthPacket::simple(
        2,
        k * 10,
        k % 10 == 0,
        synth::packet_bytes(20, k as u64, 30 + (k % 5) as usize),
    )
}

fn sub(k: i64) -> SynthPacket {
    SynthPacket {
        track: 3,
        ts: k * 500 + 100,
        key: true,
        data: format!("line {k}").into_bytes(),
        group_duration: Some(400),
    }
}

fn side_file() -> SynthFile {
    SynthFile {
        scale: 1_000_000,
        title: Some("Synthetic Feature".into()),
        tracks: vec![
            SynthTrack::opus(1, OPUS_UID),
            SynthTrack::truehd(2, THD_UID),
            SynthTrack::subtitles(3, SUB_UID),
        ],
        chapters: Some(synth::chapters(&[(7, 0), (8, 2_000_000_000)])),
        tags: Some(synth::tags(&[
            (OPUS_UID, "DURATION", "00:00:01.000000000"),
            (THD_UID, "BPS", "123"),
            (SUB_UID, "TITLE", "signs"),
            (0, "COMMENT", "synthetic"),
        ])),
        attachments: vec![(
            "font.ttf".into(),
            "font/ttf".into(),
            synth::packet_bytes(99, 0, 70_000),
            0xF0,
        )],
        sized_segment: false,
    }
}

/// Side packets in time order (ties by track).
fn side_packets(
    opus_k: Range<i64>,
    opus_seed: u64,
    thd_k: Range<i64>,
    sub_k: Range<i64>,
) -> Vec<SynthPacket> {
    let mut p: Vec<SynthPacket> = opus_k.map(|k| opus(k, opus_seed)).collect();
    p.extend(thd_k.map(thd));
    p.extend(sub_k.map(sub));
    p.sort_by_key(|x| (x.ts, x.track));
    p
}

fn whole(track: u64) -> TrackContinuation {
    TrackContinuation {
        track,
        skip_packets: 0,
        keep_packets: None,
        resume_timestamp: None,
    }
}

fn cont(track: u64, skip: u64, keep: Option<u64>, resume: Option<i64>) -> TrackContinuation {
    TrackContinuation {
        track,
        skip_packets: skip,
        keep_packets: keep,
        resume_timestamp: resume,
    }
}

fn run(job: &JoinJob<Vec<u8>>) -> Result<(Vec<u8>, JoinReport), JoinError> {
    let mut out = Cursor::new(vec![]);
    let report = join(job, &mut out)?;
    Ok((out.into_inner(), report))
}

fn by_track(packets: &[ReadPacket]) -> BTreeMap<u64, Vec<(i64, bool, Vec<u8>)>> {
    let mut m: BTreeMap<u64, Vec<_>> = BTreeMap::new();
    for p in packets {
        m.entry(p.track)
            .or_default()
            .push((p.ts, p.key, p.data.clone()));
    }
    m
}

fn expect(packets: impl IntoIterator<Item = SynthPacket>) -> Vec<(i64, bool, Vec<u8>)> {
    packets.into_iter().map(|p| (p.ts, p.key, p.data)).collect()
}

/// Four segments of one GOP each, and the side packets they go with.
fn plain_job() -> (JoinJob<Vec<u8>>, Vec<SynthPacket>, Vec<SynthPacket>) {
    let mut segs = vec![];
    let mut video = vec![];
    for s in 0..4 {
        let (b, p) = segment(s * GOP..(s + 1) * GOP);
        segs.push(b);
        video.extend(p);
    }
    let side = side_packets(0..200, 0, 0..400, 0..8);
    let job = JoinJob {
        segments: segs,
        side: vec![SidePiece {
            source: side_file().to_bytes(&side),
            tracks: vec![whole(1), whole(2), whole(3)],
        }],
        limits: JoinLimits::default(),
    };
    (job, video, side)
}

// ---------------------------------------------------------------- structure helpers

struct Layout {
    seg_data: usize,
    seg_size: u64,
    /// Level-1 elements: (id, offset from segment data start, payload).
    level1: Vec<(u32, u64, Vec<u8>)>,
}

/// The level-1 layout of a file; `crc` asserts that every level-1 master
/// carries a valid CRC-32 (the join's output does, the synthetic inputs do
/// not).
fn layout_of(bytes: &[u8], crc: bool) -> Layout {
    let (eid, il) = ebml::parse_id(bytes).unwrap();
    assert_eq!(eid, id::EBML);
    let (size, sl) = ebml::parse_size(&bytes[il..]).unwrap();
    let seg = il + sl + size as usize;
    let (eid, il) = ebml::parse_id(&bytes[seg..]).unwrap();
    assert_eq!(eid, id::SEGMENT);
    let (seg_size, sl) = ebml::parse_size(&bytes[seg + il..]).unwrap();
    let seg_data = seg + il + sl;
    let mut level1 = vec![];
    let mut pos = seg_data;
    while pos < bytes.len() {
        let (eid, il) = ebml::parse_id(&bytes[pos..]).unwrap();
        let (size, sl) = ebml::parse_size(&bytes[pos + il..]).unwrap();
        let start = pos + il + sl;
        let end = start + size as usize;
        if crc && eid != id::VOID {
            assert_crc32(eid, &bytes[start..end]);
        }
        level1.push(((eid), (pos - seg_data) as u64, bytes[start..end].to_vec()));
        pos = end;
    }
    Layout {
        seg_data,
        seg_size,
        level1,
    }
}

fn layout(bytes: &[u8]) -> Layout {
    layout_of(bytes, false)
}

/// CRC-32/ISO-HDLC computed bit by bit, independently of the crate's
/// CRC-32: reflected polynomial 0xEDB88320, all-ones start and final XOR.
fn reference_crc32(b: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in b {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Whether a level-1 master's payload starts with a CRC-32 element whose
/// little-endian value is the CRC-32 of every byte after it.
fn crc32_ok(payload: &[u8]) -> bool {
    payload.len() >= 6
        && payload[..2] == [0xBF, 0x84]
        && u32::from_le_bytes(payload[2..6].try_into().unwrap()) == reference_crc32(&payload[6..])
}

fn assert_crc32(eid: u32, payload: &[u8]) {
    assert!(crc32_ok(payload), "CRC-32 of level-1 element {eid:#x}");
}

/// The children of a master, without its CRC-32.
fn children_no_crc(b: &[u8]) -> impl Iterator<Item = (u32, &[u8])> {
    ebml::children(b)
        .map(Result::unwrap)
        .filter(|(eid, _)| *eid != id::CRC32)
}

fn child(b: &[u8], want: u32) -> Vec<u8> {
    ebml::child(b, want)
        .unwrap()
        .unwrap_or_else(|| panic!("no child {want:#x}"))
        .to_vec()
}

fn uint(b: &[u8], want: u32) -> u64 {
    ebml::parse_uint(&child(b, want)).unwrap()
}

// ---------------------------------------------------------------- round trips

#[test]
fn plain_join_keeps_every_packet_timestamp_and_track_property() {
    let (job, video, side) = plain_job();
    let (out, report) = run(&job).unwrap();
    let got = by_track(&synth::read_packets(&out).unwrap());

    assert_eq!(
        got[&1],
        expect(video.clone()),
        "video, segments in order, decode order kept"
    );
    for (t, out_t) in [(1u64, 2u64), (2, 3), (3, 4)] {
        assert_eq!(
            got[&out_t],
            expect(side.iter().filter(|p| p.track == t).cloned()),
            "side track {t}"
        );
    }
    assert_eq!(report.timestamp_scale, 1_000_000);
    assert_eq!(
        report.tracks.iter().map(|t| t.packets).collect::<Vec<_>>(),
        vec![96, 200, 400, 8]
    );
    assert_eq!(
        report.tracks[1].first_timestamp,
        Some(-7),
        "the Opus packet before zero survives"
    );
    assert!(report.chapters && report.tags && report.attachments);

    // The Opus block before zero and the 41.708 ms frame grid come back
    // tick for tick: no conversion means no drift at any segment boundary.
    for s in 1..4u64 {
        let first = s * GOP;
        assert!(
            got[&1]
                .iter()
                .any(|(ts, key, _)| *ts == frame_ts(first) && *key)
        );
    }

    let (header, _) = crate::reader::read_all(&out).unwrap();
    assert_eq!(header.timestamp_scale, 1_000_000);
    assert_eq!(header.title.as_deref(), Some(&b"Synthetic Feature"[..]));
    let numbers: Vec<_> = header
        .tracks
        .iter()
        .map(|t| (t.number, t.uid, t.kind))
        .collect();
    assert_eq!(
        numbers,
        vec![
            (1, Some(VIDEO_UID), 1),
            (2, Some(OPUS_UID), 2),
            (3, Some(THD_UID), 2),
            (4, Some(SUB_UID), 17)
        ]
    );
    // Every property child as written by the source, in order.
    let side_header = crate::reader::read_all(&job.side[0].source).unwrap().0;
    let seg_header = crate::reader::read_all(&job.segments[0]).unwrap().0;
    assert_eq!(header.tracks[0].children, seg_header.tracks[0].children);
    for i in 0..3 {
        assert_eq!(
            header.tracks[i + 1].children,
            side_header.tracks[i].children
        );
    }
    assert_eq!(header.chapters, side_header.chapters);
}

/// Replaces the one-byte DocTypeVersion and DocTypeReadVersion values the
/// synthetic builder writes (4 and 2) in an input's EBML header.
fn set_doc_versions(file: &mut [u8], version: u8, read_version: u8) {
    let find = |f: &[u8], pat: &[u8]| f[..64].windows(pat.len()).position(|w| w == pat).unwrap();
    let v = find(file, &[0x42, 0x87, 0x81, 4]);
    file[v + 3] = version;
    let r = find(file, &[0x42, 0x85, 0x81, 2]);
    file[r + 3] = read_version;
}

#[test]
fn doc_type_versions_cover_the_inputs_and_unreadable_versions_are_refused() {
    // Plain inputs: FFmpeg's 4 and 2.
    let (mut job, _, _) = plain_job();
    let (out, _) = run(&job).unwrap();
    let (h, _) = crate::reader::read_all(&out).unwrap();
    assert_eq!((h.doc_type_version, h.doc_type_read_version), (4, 2));

    // A carried input declaring more raises the output to match.
    set_doc_versions(&mut job.side[0].source, 5, 3);
    let (out, _) = run(&job).unwrap();
    let (h, _) = crate::reader::read_all(&out).unwrap();
    assert_eq!((h.doc_type_version, h.doc_type_read_version), (5, 3));

    // Later inputs count too, not only the ones whose headers are carried:
    // the last segment needs a higher DocTypeVersion, the second side piece
    // a higher DocTypeReadVersion.
    let p2_ok = || {
        vec![
            cont(1, 50, None, None),
            cont(2, 70, None, None),
            cont(3, 2, None, None),
        ]
    };
    let mut later = two_piece_job(p1_ok(), p2_ok());
    let (out, _) = run(&later).unwrap();
    let (h, _) = crate::reader::read_all(&out).unwrap();
    assert_eq!((h.doc_type_version, h.doc_type_read_version), (4, 2));
    let last = later.segments.len() - 1;
    set_doc_versions(&mut later.segments[last], 6, 2);
    let (out, _) = run(&later).unwrap();
    let (h, _) = crate::reader::read_all(&out).unwrap();
    assert_eq!((h.doc_type_version, h.doc_type_read_version), (6, 2));
    set_doc_versions(&mut later.side[1].source, 4, 3);
    let (out, _) = run(&later).unwrap();
    let (h, _) = crate::reader::read_all(&out).unwrap();
    assert_eq!((h.doc_type_version, h.doc_type_read_version), (6, 3));

    // A read version above 3 needs features no reference demuxer reads.
    set_doc_versions(&mut job.segments[0], 4, 4);
    let err = run(&job).unwrap_err();
    assert!(
        matches!(
            err,
            JoinError::Malformed {
                what: crate::Malformation::UnsupportedEbml,
                ..
            }
        ),
        "{err:?}"
    );
}

#[test]
fn crc32_is_the_ieee_crc_as_ffmpeg_and_libebml_store_it() {
    // Catalogue check values for CRC-32/ISO-HDLC.
    assert_eq!(ebml::crc32(b""), 0);
    assert_eq!(ebml::crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(
        ebml::crc32(b"The quick brown fox jumps over the lazy dog"),
        0x414F_A339
    );
    // An Info element as FFmpeg's muxer wrote it (bit-exact mode, so the
    // only strings are "Lavf"): CRC-32 first, its value little-endian.
    let ffmpeg_info: [u8; 43] = [
        0x15, 0x49, 0xA9, 0x66, 0xA6, 0xBF, 0x84, 0x5A, 0x8A, 0x64, 0x35, 0x2A, 0xD7, 0xB1, 0x83,
        0x0F, 0x42, 0x40, 0x4D, 0x80, 0x84, 0x4C, 0x61, 0x76, 0x66, 0x57, 0x41, 0x84, 0x4C, 0x61,
        0x76, 0x66, 0x44, 0x89, 0x88, 0x40, 0x8F, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let payload = &ffmpeg_info[11..];
    assert_eq!(ebml::crc32(payload), 0x3564_8A5A);
    assert_eq!(ebml::crc32(payload), reference_crc32(payload));
    let mut ours = vec![];
    ebml::put_master_crc(&mut ours, id::INFO, payload);
    assert_eq!(ours, ffmpeg_info, "the same bytes FFmpeg writes");

    // Incremental: crc-turbo's running digest over arbitrary splits, and
    // its combine, give the one-shot value.
    let data = synth::packet_bytes(5, 0, 100_003);
    let whole = ebml::crc32(&data);
    for split in [0, 1, 4096, 50_000, 100_003] {
        let mut d = crc_turbo::Digest::new(ebml::CRC32_ALGORITHM);
        d.update(&data[..split]);
        d.update(&data[split..]);
        assert_eq!(d.finalize() as u32, whole);
        let mut a = crc_turbo::Digest::new(ebml::CRC32_ALGORITHM);
        a.update(&data[..split]);
        let mut b = crc_turbo::Digest::new(ebml::CRC32_ALGORITHM);
        b.update(&data[split..]);
        a.combine(&b);
        assert_eq!(a.finalize() as u32, whole);
    }
}

#[test]
fn every_level1_master_carries_a_crc32_that_detects_a_flipped_byte() {
    // An input whose Chapters already carry a CRC-32, as FFmpeg writes it.
    let (mut job, _, side) = plain_job();
    let mut f = side_file();
    let chapters = f.chapters.take().unwrap();
    let mut with_crc = ebml::crc32_element(ebml::crc32(&chapters)).to_vec();
    with_crc.extend_from_slice(&chapters);
    f.chapters = Some(with_crc);
    job.side[0].source = f.to_bytes(&side);

    let (out, _) = run(&job).unwrap();
    // Every level-1 master, Clusters and Attachments included, verifies.
    let l = layout_of(&out, true);
    let ids: std::collections::BTreeSet<u32> = l.level1.iter().map(|e| e.0).collect();
    for want in [
        id::SEEK_HEAD,
        id::INFO,
        id::TRACKS,
        id::CHAPTERS,
        id::ATTACHMENTS,
        id::CLUSTER,
        id::CUES,
        id::TAGS,
    ] {
        assert!(ids.contains(&want), "{want:#x} written");
    }
    // The input's CRC-32 is replaced, not kept beside the new one.
    let out_chapters = &l.level1.iter().find(|e| e.0 == id::CHAPTERS).unwrap().2;
    let crcs = ebml::children(out_chapters)
        .filter(|c| c.as_ref().unwrap().0 == id::CRC32)
        .count();
    assert_eq!(crcs, 1);
    assert_eq!(&out_chapters[6..], &chapters[..]);

    // A flipped byte in a block's data and in a TrackEntry fails the CRC-32
    // of its Cluster and of Tracks.
    for (eid, at_from_end) in [(id::CLUSTER, 3usize), (id::TRACKS, 2)] {
        let (_, off, payload) = l.level1.iter().find(|e| e.0 == eid).unwrap();
        assert!(crc32_ok(payload));
        let mut bad = out.clone();
        let payload_end = {
            let start = l.seg_data + *off as usize;
            let (_, il) = ebml::parse_id(&out[start..]).unwrap();
            let (size, sl) = ebml::parse_size(&out[start + il..]).unwrap();
            start + il + sl + size as usize
        };
        bad[payload_end - at_from_end] ^= 0x01;
        let bl = layout_of(&bad, false);
        let (_, _, p) = bl.level1.iter().find(|e| e.1 == *off).unwrap();
        assert!(!crc32_ok(p), "flip in {eid:#x} detected");
    }
}

#[test]
fn output_index_sizes_and_duration_are_consistent() {
    let (job, _, _) = plain_job();
    let (out, report) = run(&job).unwrap();
    let l = layout_of(&out, true);
    assert_eq!(l.seg_size, (out.len() - l.seg_data) as u64);
    assert_eq!(report.bytes, out.len() as u64);

    // SeekHead entries point at the elements they name.
    let seek_head = &l.level1[0];
    assert_eq!(seek_head.0, id::SEEK_HEAD);
    let mut sought = vec![];
    for (_, s) in children_no_crc(&seek_head.2) {
        let (sid, _) = ebml::parse_id(&child(s, id::SEEK_ID)).unwrap();
        let pos = uint(s, id::SEEK_POSITION);
        let at = l
            .level1
            .iter()
            .find(|e| e.1 == pos)
            .expect("seek position is an element");
        assert_eq!(at.0, sid);
        sought.push(sid);
    }
    assert_eq!(
        sought,
        vec![
            id::INFO,
            id::TRACKS,
            id::CHAPTERS,
            id::ATTACHMENTS,
            id::CUES,
            id::TAGS
        ]
    );
    // Attachments precede the first cluster, as both reference muxers
    // write them.
    let first_cluster = l.level1.iter().position(|e| e.0 == id::CLUSTER).unwrap();
    let attachments = l
        .level1
        .iter()
        .position(|e| e.0 == id::ATTACHMENTS)
        .unwrap();
    assert!(attachments < first_cluster);

    // Duration: the end of the last packet (subtitle 7 ends at 3600 + 400).
    let info = &l.level1.iter().find(|e| e.0 == id::INFO).unwrap().2;
    let dur = ebml::parse_float(&child(info, id::DURATION)).unwrap();
    assert_eq!(dur, report.duration_ticks);
    let video_end = frame_ts(95) as f64 + 41.708333;
    assert_eq!(
        dur,
        video_end
            .max(7.0 * 500.0 + 100.0 + 400.0)
            .max(199.0 * 20.0 - 7.0 + 20.0)
    );

    // Cues index every video key frame (each starts its cluster) and every
    // subtitle block with its CueDuration, as both reference muxers do.
    // Each position points at the indexed block, CueTimes ascend, and
    // entries at one time share a CuePoint.
    let cues = &l.level1.iter().find(|e| e.0 == id::CUES).unwrap().2;
    let (mut points, mut video, mut subs, mut last_time) = (0, 0, 0, None);
    for (_, cp) in children_no_crc(cues) {
        let time = uint(cp, id::CUE_TIME);
        assert!(last_time.is_none_or(|t| t < time), "CueTimes ascend");
        last_time = Some(time);
        points += 1;
        for e in ebml::children(cp) {
            let (eid, ctp) = e.unwrap();
            if eid != id::CUE_TRACK_POSITIONS {
                continue;
            }
            let track = uint(ctp, id::CUE_TRACK);
            let cluster_pos = uint(ctp, id::CUE_CLUSTER_POSITION);
            let rel = uint(ctp, id::CUE_RELATIVE_POSITION) as usize;
            let cluster = l.level1.iter().find(|e| e.1 == cluster_pos).unwrap();
            assert_eq!(cluster.0, id::CLUSTER);
            let cts = uint(&cluster.2, id::CLUSTER_TIMESTAMP);
            let (bid, il) = ebml::parse_id(&cluster.2[rel..]).unwrap();
            let (len, sl) = ebml::parse_size(&cluster.2[rel + il..]).unwrap();
            let payload = &cluster.2[rel + il + sl..][..len as usize];
            let block = match bid {
                id::SIMPLE_BLOCK => payload.to_vec(),
                id::BLOCK_GROUP => {
                    assert_eq!(
                        uint(ctp, id::CUE_DURATION),
                        uint(payload, id::BLOCK_DURATION),
                        "CueDuration is the block's duration"
                    );
                    child(payload, id::BLOCK)
                }
                other => panic!("cue points at element {other:x}"),
            };
            assert_eq!(u64::from(block[0] & 0x7F), track);
            let ts = cts as i64 + i64::from(i16::from_be_bytes([block[1], block[2]]));
            assert_eq!(ts as u64, time);
            match track {
                1 => {
                    assert_eq!(bid, id::SIMPLE_BLOCK);
                    assert!(block[3] & 0x80 != 0, "key frame");
                    let (_, first) = children_no_crc(&cluster.2)
                        .find(|(eid, _)| *eid != id::CLUSTER_TIMESTAMP)
                        .unwrap();
                    assert_eq!(first, &payload[..], "the key frame opens its cluster");
                    video += 1;
                }
                4 => subs += 1,
                t => panic!("cue for track {t}"),
            }
        }
    }
    assert_eq!((video, subs), (4, 8));
    assert_eq!(report.cue_points, points);

    // Tags: track targets moved, run statistics replaced by measured DURATION.
    let tags = &l.level1.iter().find(|e| e.0 == id::TAGS).unwrap().2;
    let mut seen = vec![];
    for (_, t) in children_no_crc(tags) {
        let targets = child(t, id::TARGETS);
        let uid = ebml::child(&targets, id::TAG_TRACK_UID)
            .unwrap()
            .map(|u| ebml::parse_uint(u).unwrap());
        for s in ebml::children(t) {
            let (sid, s) = s.unwrap();
            if sid == id::SIMPLE_TAG {
                let name = String::from_utf8(child(s, id::TAG_NAME)).unwrap();
                let value = String::from_utf8(child(s, id::TAG_STRING)).unwrap();
                seen.push((uid, name, value));
            }
        }
    }
    let s = |u: Option<u64>, n: &str, v: &str| (u, n.to_string(), v.to_string());
    assert_eq!(
        seen,
        vec![
            s(Some(VIDEO_UID), "ENCODER", "synthetic-av1"),
            s(Some(SUB_UID), "TITLE", "signs"),
            s(None, "COMMENT", "synthetic"),
            s(Some(VIDEO_UID), "DURATION", "00:00:04.003708333"),
            s(Some(OPUS_UID), "DURATION", "00:00:03.993000000"),
            s(Some(THD_UID), "DURATION", "00:00:03.990000000"),
            s(Some(SUB_UID), "DURATION", "00:00:04.000000000"),
        ]
    );

    // Attachments: the file comes through whole.
    let att = &l.level1.iter().find(|e| e.0 == id::ATTACHMENTS).unwrap().2;
    let f = child(att, id::ATTACHED_FILE);
    assert_eq!(child(&f, id::FILE_NAME), b"font.ttf");
    assert_eq!(child(&f, id::FILE_DATA), synth::packet_bytes(99, 0, 70_000));
    assert_eq!(uint(&f, id::FILE_UID), 0xF0);
}

#[test]
fn join_is_deterministic() {
    let (job, _, _) = plain_job();
    assert_eq!(run(&job).unwrap().0, run(&job).unwrap().0);
}

#[test]
fn clusters_hold_blocks_in_time_order_across_tracks() {
    let (job, _, _) = plain_job();
    let (out, report) = run(&job).unwrap();
    let packets = synth::read_packets(&out).unwrap();
    // The merge is by each input's running maximum, so the joined order
    // never steps back by more than the video's B-frame reorder.
    let mut max = i64::MIN;
    for p in &packets {
        assert!(p.ts >= max.saturating_sub(42), "{} after {max}", p.ts);
        max = max.max(p.ts);
    }
    assert!(report.clusters >= 4);
}

#[test]
fn resume_with_opus_pre_roll_and_copied_streams_drops_overlap_exactly_once() {
    let (mut job, video, _) = plain_job();
    // Run 1 was killed: Opus reached k=120, TrueHD k=230, subtitles k=4,
    // and the tail of the piece is cut mid-block.
    let p1 = side_packets(0..121, 0, 0..231, 0..5);
    let mut piece1 = side_file().to_bytes(&p1);
    piece1.truncate(piece1.len() - 5);
    // The checkpoint kept Opus k<100, TrueHD up to its last sync packet
    // (k<220), subtitles k<4.
    // Run 2: Opus re-encoded from one second early (k=50, new bytes), the
    // TrueHD copy restarted at the sync packet k=150, subtitles from k=2.
    let p2 = side_packets(50..200, 1, 150..400, 2..8);
    let piece2 = side_file().to_bytes(&p2);
    job.side = vec![
        SidePiece {
            source: piece1,
            tracks: vec![
                cont(1, 0, Some(100), None),
                cont(2, 0, Some(220), None),
                cont(3, 0, Some(4), None),
            ],
        },
        SidePiece {
            source: piece2,
            tracks: vec![
                cont(1, 50, None, Some(100 * 20 - 7)),
                cont(2, 70, None, Some(2200)),
                cont(3, 2, None, Some(4 * 500 + 100)),
            ],
        },
    ];
    let (out, report) = run(&job).unwrap();
    let got = by_track(&synth::read_packets(&out).unwrap());
    assert_eq!(got[&1], expect(video));
    let opus_expected: Vec<_> = (0..100)
        .map(|k| opus(k, 0))
        .chain((100..200).map(|k| opus(k, 1)))
        .collect();
    assert_eq!(
        got[&2],
        expect(opus_expected),
        "pre-roll dropped, run 2's packets from k=100"
    );
    assert_eq!(got[&3], expect((0..400).map(thd)), "TrueHD copy continuous");
    assert_eq!(got[&4], expect((0..8).map(sub)));
    assert_eq!(report.tracks[1].packets, 200);
}

#[test]
fn copied_stream_resumes_at_a_packet_position_without_a_resume_timestamp() {
    let (mut job, _, _) = plain_job();
    let p1 = side_packets(0..200, 0, 0..231, 0..8);
    let p2 = side_packets(200..200, 0, 150..400, 8..8);
    job.side = vec![
        SidePiece {
            source: side_file().to_bytes(&p1),
            tracks: vec![whole(1), cont(2, 0, Some(220), None), whole(3)],
        },
        SidePiece {
            source: side_file().to_bytes(&p2),
            tracks: vec![
                cont(1, 0, Some(0), None),
                cont(2, 70, None, None),
                cont(3, 0, Some(0), None),
            ],
        },
    ];
    let (out, _) = run(&job).unwrap();
    let got = by_track(&synth::read_packets(&out).unwrap());
    assert_eq!(got[&3], expect((0..400).map(thd)));
    assert_eq!(got[&2].len(), 200);
}

#[test]
fn a_track_re_encoded_from_its_start_replaces_the_earlier_piece() {
    // AAC is not spliced: run 1's packets of it are all dropped and run 2
    // carries the track from its first packet.
    let (mut job, _, _) = plain_job();
    let p1 = side_packets(0..120, 0, 0..400, 0..8);
    let p2 = side_packets(0..200, 1, 0..0, 0..0);
    job.side = vec![
        SidePiece {
            source: side_file().to_bytes(&p1),
            tracks: vec![cont(1, 0, Some(0), None), whole(2), whole(3)],
        },
        SidePiece {
            source: side_file().to_bytes(&p2),
            tracks: vec![
                whole(1),
                cont(2, 0, Some(0), None),
                cont(3, 0, Some(0), None),
            ],
        },
    ];
    let (out, _) = run(&job).unwrap();
    let got = by_track(&synth::read_packets(&out).unwrap());
    assert_eq!(got[&2], expect((0..200).map(|k| opus(k, 1))));
}

#[test]
fn a_finer_timestamp_scale_is_carried_without_conversion() {
    let mk = |scale: u64, ticks: &[i64]| {
        let f = SynthFile {
            scale,
            tracks: vec![SynthTrack {
                default_duration_ns: None,
                ..SynthTrack::video(1, 5)
            }],
            sized_segment: true,
            ..SynthFile::default()
        };
        let p: Vec<_> = ticks
            .iter()
            .enumerate()
            .map(|(i, t)| SynthPacket::simple(1, *t, i == 0, vec![i as u8; 9]))
            .collect();
        f.to_bytes(&p)
    };
    // 100 us ticks: 417, 834, 1251 ... frames of 41.7 ms.
    let a: Vec<i64> = (0..10).map(|i| i * 417).collect();
    let b: Vec<i64> = (10..20).map(|i| i * 417).collect();
    let job = JoinJob {
        segments: vec![mk(100_000, &a), mk(100_000, &b)],
        side: vec![],
        limits: JoinLimits::default(),
    };
    let (out, report) = run(&job).unwrap();
    assert_eq!(report.timestamp_scale, 100_000);
    let ts: Vec<i64> = synth::read_packets(&out)
        .unwrap()
        .iter()
        .map(|p| p.ts)
        .collect();
    assert_eq!(ts, a.iter().chain(&b).copied().collect::<Vec<_>>());
    // Cues come from the video track even with no side stream.
    assert_eq!(report.cue_points, 2);

    let job = JoinJob {
        segments: vec![mk(100_000, &a), mk(1_000_000, &b)],
        side: vec![],
        limits: JoinLimits::default(),
    };
    assert_eq!(
        run(&job).unwrap_err(),
        JoinError::TimestampScaleMismatch {
            input: crate::InputRef::Segment(1),
            scale: 1_000_000,
            expected: 100_000
        }
    );
}

#[test]
fn large_blocks_and_unknown_size_clusters_are_read() {
    // A muxer writing to a pipe may leave cluster sizes unknown.
    let f = side_file();
    let p = side_packets(0..50, 0, 0..0, 0..0);
    let sized = f.to_bytes(&p);
    // Rewrite every cluster size field as unknown.
    let mut bytes = vec![];
    let l = layout(&sized);
    bytes.extend_from_slice(&sized[..l.seg_data]);
    for (eid, _, payload) in &l.level1 {
        ebml::put_id(&mut bytes, *eid);
        if *eid == id::CLUSTER {
            bytes.extend_from_slice(&ebml::SIZE8_UNKNOWN);
        } else {
            ebml::put_size(&mut bytes, payload.len() as u64);
        }
        bytes.extend_from_slice(payload);
    }
    assert_eq!(synth::read_packets(&bytes).unwrap().len(), 50);
}

// ---------------------------------------------------------------- refusals

fn refuse(job: &JoinJob<Vec<u8>>) -> JoinError {
    match run(job) {
        Ok((_, report)) => panic!("the join must refuse; it wrote {report:?}"),
        Err(e) => e,
    }
}

#[test]
fn refuses_a_gap_between_segments() {
    let (mut job, _, _) = plain_job();
    // Segment 2 starts two frames late: frame 48 is missing.
    let p = frames(49..72, 0);
    job.segments[2] = segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&p);
    assert_eq!(
        refuse(&job),
        JoinError::SegmentGap {
            segment: 2,
            previous_last: frame_ts(47),
            first: frame_ts(49),
            allowed_step: 43
        }
    );
}

#[test]
fn refuses_an_overlap_between_segments() {
    let (mut job, _, _) = plain_job();
    let p = frames(47..72, 0);
    job.segments[2] = segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&p);
    assert_eq!(
        refuse(&job),
        JoinError::SegmentOverlap {
            segment: 2,
            previous_last: frame_ts(47),
            first: frame_ts(47)
        }
    );
}

#[test]
fn refuses_a_repeated_timestamp_inside_a_segment() {
    let (mut job, _, _) = plain_job();
    let mut p = frames(24..48, 0);
    p[5].ts = p[6].ts;
    job.segments[1] = segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&p);
    assert!(matches!(
        refuse(&job),
        JoinError::SegmentOverlap { segment: 1, .. }
    ));
}

#[test]
fn refuses_a_segment_whose_track_differs() {
    let (mut job, _, _) = plain_job();
    let mut v = SynthTrack::video(1, VIDEO_UID);
    v.codec_private = Some(vec![0x81, 0x09, 0x0C, 0x00]);
    job.segments[3] = segment_file(v).to_bytes(&frames(72..96, 0));
    assert_eq!(refuse(&job), JoinError::SegmentTrackMismatch { segment: 3 });

    let (mut job, _, _) = plain_job();
    let mut v = SynthTrack::video(1, VIDEO_UID);
    v.pixels = Some((1280, 720));
    job.segments[1] = segment_file(v).to_bytes(&frames(24..48, 0));
    assert_eq!(refuse(&job), JoinError::SegmentTrackMismatch { segment: 1 });

    // A different uid alone is the same stream.
    let (mut job, _, _) = plain_job();
    job.segments[1] = segment_file(SynthTrack::video(1, 0xEE)).to_bytes(&frames(24..48, 0));
    run(&job).unwrap();
}

#[test]
fn refuses_a_segment_that_is_not_one_video_track() {
    let (mut job, _, _) = plain_job();
    let mut f = segment_file(SynthTrack::video(1, VIDEO_UID));
    f.tracks.push(SynthTrack::opus(2, 9));
    job.segments[1] = f.to_bytes(&frames(24..48, 0));
    assert_eq!(refuse(&job), JoinError::SegmentNotVideoOnly { segment: 1 });

    let (mut job, _, _) = plain_job();
    job.segments[0] = segment_file(SynthTrack::opus(1, VIDEO_UID)).to_bytes(&[]);
    assert_eq!(refuse(&job), JoinError::SegmentNotVideoOnly { segment: 0 });
}

#[test]
fn refuses_an_empty_segment_and_one_without_a_key_start() {
    let (mut job, _, _) = plain_job();
    job.segments[2] = segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&[]);
    assert_eq!(refuse(&job), JoinError::SegmentEmpty { segment: 2 });

    let (mut job, _, _) = plain_job();
    let mut p = frames(48..72, 0);
    p[0].key = false;
    job.segments[2] = segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&p);
    assert_eq!(refuse(&job), JoinError::SegmentNotKeyStart { segment: 2 });
}

#[test]
fn refuses_a_truncated_segment() {
    let (mut job, _, _) = plain_job();
    let n = job.segments[1].len();
    job.segments[1].truncate(n - 10);
    assert!(matches!(
        refuse(&job),
        JoinError::Truncated {
            input: crate::InputRef::Segment(1),
            ..
        }
    ));
}

fn two_piece_job(
    p1_tracks: Vec<TrackContinuation>,
    p2_tracks: Vec<TrackContinuation>,
) -> JoinJob<Vec<u8>> {
    let (mut job, _, _) = plain_job();
    let p1 = side_packets(0..121, 0, 0..231, 0..5);
    let p2 = side_packets(50..200, 1, 150..400, 2..8);
    job.side = vec![
        SidePiece {
            source: side_file().to_bytes(&p1),
            tracks: p1_tracks,
        },
        SidePiece {
            source: side_file().to_bytes(&p2),
            tracks: p2_tracks,
        },
    ];
    job
}

fn p1_ok() -> Vec<TrackContinuation> {
    vec![
        cont(1, 0, Some(100), None),
        cont(2, 0, Some(220), None),
        cont(3, 0, Some(4), None),
    ]
}

#[test]
fn refuses_a_side_piece_that_does_not_continue_the_previous_one() {
    // Starts one Opus packet late: the packet run 1 dropped next is missing.
    let job = two_piece_job(
        p1_ok(),
        vec![
            cont(1, 51, None, None),
            cont(2, 70, None, None),
            cont(3, 2, None, None),
        ],
    );
    assert_eq!(
        refuse(&job),
        JoinError::SideResumeMismatch {
            piece: 1,
            track: 1,
            expected: 100 * 20 - 7,
            found: Some(101 * 20 - 7)
        }
    );
    // The checkpoint's timestamp disagrees with the piece.
    let job = two_piece_job(
        p1_ok(),
        vec![
            cont(1, 50, None, Some(1000)),
            cont(2, 70, None, None),
            cont(3, 2, None, None),
        ],
    );
    assert_eq!(
        refuse(&job),
        JoinError::SideResumeMismatch {
            piece: 1,
            track: 1,
            expected: 1000,
            found: Some(100 * 20 - 7)
        }
    );
}

#[test]
fn refuses_a_side_piece_that_overlaps_the_previous_one() {
    let job = two_piece_job(
        p1_ok(),
        vec![
            cont(1, 49, None, None),
            cont(2, 70, None, None),
            cont(3, 2, None, None),
        ],
    );
    assert_eq!(
        refuse(&job),
        JoinError::SideOverlap {
            piece: 1,
            track: 1,
            previous_last: 99 * 20 - 7,
            first: 99 * 20 - 7
        }
    );
}

#[test]
fn refuses_a_copied_resume_off_a_sync_packet() {
    let job = two_piece_job(
        vec![
            cont(1, 0, Some(100), None),
            cont(2, 0, Some(221), None),
            cont(3, 0, Some(4), None),
        ],
        vec![
            cont(1, 50, None, None),
            cont(2, 71, None, None),
            cont(3, 2, None, None),
        ],
    );
    assert_eq!(
        refuse(&job),
        JoinError::SideResumeNotKey { piece: 1, track: 2 }
    );
}

#[test]
fn refuses_a_side_piece_short_of_its_ledger() {
    let job = two_piece_job(
        vec![
            cont(1, 0, Some(100), None),
            cont(2, 0, Some(220), None),
            cont(3, 0, Some(4), None),
        ],
        vec![
            cont(1, 50, Some(500), None),
            cont(2, 70, None, None),
            cont(3, 2, None, None),
        ],
    );
    assert_eq!(
        refuse(&job),
        JoinError::SidePieceShort {
            piece: 1,
            track: 1,
            kept: 100,
            needed: 500
        }
    );
}

#[test]
fn refuses_a_cut_piece_whose_ledger_reaches_into_the_cut() {
    let (mut job, _, _) = plain_job();
    let n = job.side[0].source.len();
    job.side[0].source.truncate(n - 5);
    assert!(matches!(
        refuse(&job),
        JoinError::Truncated {
            input: crate::InputRef::SidePiece(0),
            ..
        }
    ));
}

#[test]
fn refuses_side_layouts_and_ledgers_that_do_not_match() {
    let (mut job, _, _) = plain_job();
    let mut f = side_file();
    f.tracks[1].codec_id = "A_AC3".into();
    job.side.push(SidePiece {
        source: f.to_bytes(&[]),
        tracks: vec![whole(1), whole(2), whole(3)],
    });
    assert_eq!(refuse(&job), JoinError::SideLayoutMismatch { piece: 1 });

    let (mut job, _, _) = plain_job();
    job.side[0].tracks = vec![whole(1), whole(2)];
    assert_eq!(refuse(&job), JoinError::LedgerMismatch { piece: 0 });
    job.side[0].tracks = vec![whole(1), whole(2), whole(2)];
    assert_eq!(refuse(&job), JoinError::LedgerMismatch { piece: 0 });
    job.side[0].tracks = vec![whole(1), whole(2), whole(9)];
    assert_eq!(refuse(&job), JoinError::LedgerMismatch { piece: 0 });
}

#[test]
fn refuses_inputs_that_are_not_matroska_or_are_malformed() {
    let (mut job, _, _) = plain_job();
    job.segments[0] = b"RIFF....AVI LIST".to_vec();
    assert_eq!(
        refuse(&job),
        JoinError::NotMatroska {
            input: crate::InputRef::Segment(0)
        }
    );

    // A block whose size field is a zero byte.
    let (mut job, _, _) = plain_job();
    let seg = &mut job.segments[1];
    let l = layout(seg);
    let first_cluster = l.level1.iter().find(|e| e.0 == id::CLUSTER).unwrap();
    // Cluster id (4) + size (8, synth writes minimal sizes: find it) then
    // the timestamp element; corrupt the byte after it.
    let cluster_at = l.seg_data + first_cluster.1 as usize;
    let (_, sl) = ebml::parse_size(&seg[cluster_at + 4..]).unwrap();
    let body = cluster_at + 4 + sl;
    let (_, tl) = ebml::parse_id(&seg[body..]).unwrap();
    let (tsize, tsl) = ebml::parse_size(&seg[body + tl..]).unwrap();
    let block_at = body + tl + tsl + tsize as usize;
    seg[block_at + 1] = 0x00;
    assert!(matches!(
        refuse(&job),
        JoinError::Malformed {
            input: crate::InputRef::Segment(1),
            what: crate::Malformation::BadVint,
            ..
        }
    ));
}

#[test]
fn refuses_elements_past_the_limits() {
    let (mut job, _, _) = plain_job();
    job.limits.max_block_bytes = 60;
    assert!(matches!(
        refuse(&job),
        JoinError::ElementTooLarge {
            element: 0xA3,
            limit: 60,
            ..
        }
    ));
    let (mut job, _, _) = plain_job();
    job.limits.max_header_element_bytes = 32;
    assert!(matches!(
        refuse(&job),
        JoinError::ElementTooLarge { limit: 32, .. }
    ));
    let (mut job, _, _) = plain_job();
    job.limits.max_frames_per_segment = 10;
    assert_eq!(
        refuse(&job),
        JoinError::SegmentTooLong {
            segment: 0,
            limit: 10
        }
    );
    let (mut job, _, _) = plain_job();
    job.limits.max_segments = 3;
    assert_eq!(refuse(&job), JoinError::JobOutOfBounds);
    let job: JoinJob<Vec<u8>> = JoinJob {
        segments: vec![],
        side: vec![],
        limits: JoinLimits::default(),
    };
    assert_eq!(refuse(&job), JoinError::JobOutOfBounds);
}

#[test]
fn bounds_tracks_side_pieces_and_cue_entries() {
    // Tracks: the side piece declares 3, so a limit of 2 stops the reader
    // before it parses the third TrackEntry.
    let (mut job, _, _) = plain_job();
    job.limits.max_tracks = 2;
    assert_eq!(refuse(&job), JoinError::JobOutOfBounds);
    // Every input fits 3, but the output would carry 4 (video + 3).
    let (mut job, _, _) = plain_job();
    job.limits.max_tracks = 3;
    assert_eq!(refuse(&job), JoinError::JobOutOfBounds);
    let (mut job, _, _) = plain_job();
    job.limits.max_tracks = 4;
    run(&job).unwrap();

    // Side pieces: refused before any input is opened.
    let p2 = || {
        vec![
            cont(1, 50, None, None),
            cont(2, 70, None, None),
            cont(3, 2, None, None),
        ]
    };
    let mut job = two_piece_job(p1_ok(), p2());
    job.limits.max_side_pieces = 1;
    assert_eq!(refuse(&job), JoinError::JobOutOfBounds);
    job.limits.max_side_pieces = 2;
    run(&job).unwrap();

    // Cue entries: past the limit later key frames get no cue; the packets
    // are the same as with the default.
    let (job, _, _) = plain_job();
    let (full, full_report) = run(&job).unwrap();
    let (mut job, _, _) = plain_job();
    job.limits.max_cue_points = 3;
    let (capped, report) = run(&job).unwrap();
    let entries = |out: &[u8]| -> usize {
        let l = layout_of(out, true);
        let cues = l.level1.iter().find(|e| e.0 == id::CUES).unwrap();
        children_no_crc(&cues.2)
            .map(|(_, cp)| {
                ebml::children(cp)
                    .filter(|c| matches!(c, Ok((id::CUE_TRACK_POSITIONS, _))))
                    .count()
            })
            .sum()
    };
    assert_eq!(entries(&full), 12);
    assert_eq!(entries(&capped), 3);
    assert!(report.cue_points <= 3 && report.cue_points < full_report.cue_points);
    assert_eq!(
        synth::read_packets(&capped).unwrap(),
        synth::read_packets(&full).unwrap()
    );
}

/// A ledger whose TrueHD runs move on piece by piece while the first piece
/// still owes Opus up to 4 s: every later piece stays open waiting for its
/// own Opus run, so `pieces` pieces are open at once.
fn stranded_job(pieces: i64) -> JoinJob<Vec<u8>> {
    let (mut job, _, _) = plain_job();
    let mut side = vec![SidePiece {
        source: side_file().to_bytes(&side_packets(0..200, 0, 0..50, 0..8)),
        tracks: vec![
            cont(1, 0, Some(200), None),
            cont(2, 0, Some(50), None),
            cont(3, 0, None, None),
        ],
    }];
    for p in 1..pieces {
        let last = p == pieces - 1;
        let keep = |n| if last { None } else { Some(n) };
        let opus_k = 190 + p * 10..200 + p * 10;
        let thd_k = p * 50..(p + 1) * 50;
        side.push(SidePiece {
            source: side_file().to_bytes(&side_packets(opus_k, 0, thd_k, 0..0)),
            tracks: vec![
                cont(1, 0, keep(10), None),
                cont(2, 0, keep(50), None),
                cont(3, 0, Some(0), None),
            ],
        });
    }
    job.side = side;
    job
}

#[test]
fn open_side_pieces_are_bounded_by_side_tracks() {
    // Three side tracks: three pieces open at once are accepted, a fourth is
    // refused rather than held open.
    let (out, _) = run(&stranded_job(3)).unwrap();
    let got = by_track(&synth::read_packets(&out).unwrap());
    assert_eq!(got[&2], expect((0..220).map(|k| opus(k, 0))));
    assert_eq!(got[&3], expect((0..150).map(thd)));
    assert_eq!(got[&4], expect((0..8).map(sub)));
    assert_eq!(refuse(&stranded_job(4)), JoinError::JobOutOfBounds);
}

#[test]
fn refuses_a_block_for_an_undeclared_track() {
    let (mut job, _, _) = plain_job();
    let mut p = frames(24..48, 0);
    p[3].track = 2;
    job.segments[1] = segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&p);
    assert_eq!(
        refuse(&job),
        JoinError::UnknownTrack {
            input: crate::InputRef::Segment(1),
            track: 2
        }
    );
}

#[test]
fn refuses_a_cluster_timestamp_past_the_signed_range() {
    let (mut job, _, _) = plain_job();
    let mut f = segment_file(SynthTrack::video(1, VIDEO_UID));
    f.sized_segment = false;
    let mut bytes = f.to_bytes(&[]);
    let mut cluster = vec![];
    ebml::put_uint(&mut cluster, id::CLUSTER_TIMESTAMP, u64::MAX - 1);
    ebml::put_elem(&mut cluster, id::SIMPLE_BLOCK, &[0x81, 0, 0, 0x80, 1, 2, 3]);
    ebml::put_elem(&mut bytes, id::CLUSTER, &cluster);
    job.segments[0] = bytes;
    assert!(matches!(
        refuse(&job),
        JoinError::TimestampOutOfRange {
            input: crate::InputRef::Segment(0),
            ..
        }
    ));
}

/// Every prefix of an input and every single-byte change to its header and
/// first clusters gives a result or a typed refusal, never a panic.
#[test]
fn damaged_inputs_never_panic() {
    let (job, _, _) = plain_job();
    let seg = job.segments[0].clone();
    let side = side_file().to_bytes(&side_packets(0..20, 0, 0..20, 0..2));
    for (which, input) in [(0usize, &seg), (1, &side)] {
        let mut variants: Vec<Vec<u8>> = (0..input.len())
            .step_by(3)
            .map(|n| input[..n].to_vec())
            .collect();
        for i in 0..input.len().min(600) {
            for x in [0x00u8, 0xFF, 0x01, 0x80] {
                let mut v = input.clone();
                v[i] = x;
                variants.push(v);
            }
        }
        for v in variants {
            let mut j = JoinJob {
                segments: vec![seg.clone()],
                side: vec![SidePiece {
                    source: side.clone(),
                    tracks: vec![whole(1), whole(2), whole(3)],
                }],
                limits: JoinLimits::default(),
            };
            if which == 0 {
                j.segments[0] = v;
            } else {
                j.side[0].source = v;
            }
            let _ = run(&j);
        }
    }
}

#[test]
fn refuses_an_input_that_cannot_be_opened() {
    let job = JoinJob {
        segments: vec![std::path::PathBuf::from("/nonexistent/synthetic/v0000.mkv")],
        side: vec![],
        limits: JoinLimits::default(),
    };
    let mut out = Cursor::new(vec![]);
    assert_eq!(
        join(&job, &mut out).unwrap_err(),
        JoinError::InputUnreadable {
            input: crate::InputRef::Segment(0),
            kind: std::io::ErrorKind::NotFound
        }
    );
}

/// A sink that accepts `room` bytes and then fails.
struct FullDisk {
    inner: Cursor<Vec<u8>>,
    room: u64,
}

impl std::io::Write for FullDisk {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if self.inner.position() + b.len() as u64 > self.room {
            return Err(std::io::Error::from(std::io::ErrorKind::StorageFull));
        }
        self.inner.write(b)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl std::io::Seek for FullDisk {
    fn seek(&mut self, p: std::io::SeekFrom) -> std::io::Result<u64> {
        self.inner.seek(p)
    }
}

#[test]
fn refuses_when_the_output_cannot_be_written() {
    let (job, _, _) = plain_job();
    let sink = FullDisk {
        inner: Cursor::new(vec![]),
        room: 4096,
    };
    assert_eq!(
        join(&job, sink).unwrap_err(),
        JoinError::OutputUnwritable {
            kind: std::io::ErrorKind::StorageFull
        }
    );
}
