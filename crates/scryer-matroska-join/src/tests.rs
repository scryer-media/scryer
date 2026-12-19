//! Round trips over synthetic inputs built here, and every refusal.

use std::collections::BTreeMap;
use std::io::Cursor;
use std::ops::Range;

use crate::ebml::{self, id};
use crate::synth::{self, ReadPacket, SynthFile, SynthPacket, SynthTrack};
use crate::{
    Difference, InputRef, JoinError, JoinJob, JoinLimits, JoinReport, Malformation, MetadataInput,
    Outcome, SidePiece, TrackContinuation, TrackMapping, TrackRole, compare, digest_source, join,
    locate_difference, verify_reasons,
};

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
        if i.is_multiple_of(GOP) || i == range.start {
            order.push(i);
            i += 1;
        } else if i + 1 < range.end && !(i + 1).is_multiple_of(GOP) {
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
        lacing: 0,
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
        cluster_ticks: None,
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
        start: None,
        end: None,
    }
}

fn cont(track: u64, skip: u64, keep: Option<u64>, resume: Option<i64>) -> TrackContinuation {
    TrackContinuation {
        track,
        skip_packets: skip,
        keep_packets: keep,
        resume_timestamp: resume,
        start: None,
        end: None,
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
        metadata: None,
        video_turn: None,
        limits: JoinLimits::default(),
    };
    (job, video, side)
}

// ---------------------------------------------------------------- structure helpers

pub(crate) struct Layout {
    pub(crate) seg_data: usize,
    pub(crate) seg_size: u64,
    /// Level-1 elements: (id, offset from segment data start, payload).
    pub(crate) level1: Vec<(u32, u64, Vec<u8>)>,
}

/// The level-1 layout of a file; `crc` asserts that every level-1 master
/// carries a valid CRC-32 (the join's output does, the synthetic inputs do
/// not).
pub(crate) fn layout_of(bytes: &[u8], crc: bool) -> Layout {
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
pub(crate) fn children_no_crc(b: &[u8]) -> impl Iterator<Item = (u32, &[u8])> {
    ebml::children(b)
        .map(Result::unwrap)
        .filter(|(eid, _)| *eid != id::CRC32)
}

pub(crate) fn child(b: &[u8], want: u32) -> Vec<u8> {
    ebml::child(b, want)
        .unwrap()
        .unwrap_or_else(|| panic!("no child {want:#x}"))
        .to_vec()
}

pub(crate) fn uint(b: &[u8], want: u32) -> u64 {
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
/// A subtitle converted to SRT that yielded no cues leaves its track in the
/// side piece with no packets. The join reads that piece and writes the
/// track, empty, beside the others.
#[test]
fn a_side_track_with_no_packets_is_read_and_written_empty() {
    let (mut job, video, _) = plain_job();
    let side = side_packets(0..200, 0, 0..400, 0..0);
    job.side[0].source = side_file().to_bytes(&side);
    let (out, report) = run(&job).unwrap();
    assert_eq!(
        report.tracks.iter().map(|t| t.packets).collect::<Vec<_>>(),
        vec![96, 200, 400, 0]
    );
    assert_eq!(report.tracks[3].kind, TRACK_TYPE_SUBTITLE_FOR_TESTS);
    assert_eq!(report.tracks[3].first_timestamp, None);
    let got = by_track(&synth::read_packets(&out).unwrap());
    assert_eq!(got[&1], expect(video));
    assert!(!got.contains_key(&4));
}

const TRACK_TYPE_SUBTITLE_FOR_TESTS: u64 = 0x11;

/// A pass that encodes the video and nothing else writes a side piece with
/// no tracks that holds the source's chapters and attachments; the join
/// carries them beside the video.
#[test]
fn a_side_piece_of_only_chapters_and_attachments_is_carried() {
    let (mut job, video, _) = plain_job();
    let mut meta = side_file();
    meta.tracks.clear();
    meta.tags = None;
    job.side = vec![SidePiece {
        source: meta.to_bytes(&[]),
        tracks: vec![],
    }];
    let (out, report) = run(&job).unwrap();
    assert_eq!(report.tracks.len(), 1);
    assert_eq!(report.tracks[0].packets, 96);
    assert!(report.chapters && report.attachments);
    let got = by_track(&synth::read_packets(&out).unwrap());
    assert_eq!(got[&1], expect(video));

    // A file with no tracks and nothing else is still not an input.
    meta.chapters = None;
    meta.attachments.clear();
    job.side[0].source = meta.to_bytes(&[]);
    assert!(run(&job).is_err());
}

/// FFmpeg cannot write a side piece with no tracks, so a pass that encodes
/// the video and nothing else writes no side piece; the join then takes the
/// chapters and attachments from the source's own header.
#[test]
fn with_no_side_piece_the_metadata_input_gives_chapters_and_attachments() {
    let (mut job, video, _) = plain_job();
    job.side.clear();
    // The source: tracks and packets the join must not copy.
    let source = side_file().to_bytes(&side_packets(0..20, 0, 0..0, 0..0));
    job.metadata = Some(MetadataInput {
        source: source.clone(),
        attachments: true,
    });
    let (out, report) = run(&job).unwrap();
    assert_eq!(report.tracks.len(), 1);
    assert_eq!(report.tracks[0].packets, 96);
    assert!(report.chapters && report.attachments);
    let got = by_track(&synth::read_packets(&out).unwrap());
    assert_eq!(got.keys().copied().collect::<Vec<_>>(), vec![1]);
    assert_eq!(got[&1], expect(video));
    let (header, _) = crate::reader::read_all(&out).unwrap();
    let source_header = crate::reader::read_all(&source).unwrap().0;
    assert_eq!(header.chapters, source_header.chapters);
    let font = synth::packet_bytes(99, 0, 70_000);
    assert!(out.windows(font.len()).any(|w| w == font.as_slice()));

    // Attachments expected and none before the first cluster: refused.
    let mut bare = side_file();
    bare.attachments.clear();
    job.metadata = Some(MetadataInput {
        source: bare.to_bytes(&[]),
        attachments: true,
    });
    assert_eq!(
        run(&job).unwrap_err(),
        JoinError::MetadataAttachmentsMissing
    );
    // Not expected: the chapters alone are carried.
    job.metadata.as_mut().unwrap().attachments = false;
    let (_, report) = run(&job).unwrap();
    assert!(report.chapters && !report.attachments);
}

/// A side piece carries its own chapters and attachments; the metadata
/// input is not read then.
#[test]
fn a_side_piece_wins_over_the_metadata_input() {
    let (mut job, _, _) = plain_job();
    job.metadata = Some(MetadataInput {
        source: b"not matroska".to_vec(),
        attachments: true,
    });
    let (_, report) = run(&job).unwrap();
    assert!(report.chapters && report.attachments);
}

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
                    assert_eq!(first, payload, "the key frame opens its cluster");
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
        metadata: None,
        video_turn: None,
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
        metadata: None,
        video_turn: None,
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

#[test]
fn a_join_without_digests_writes_the_same_file_and_hashes_nothing() {
    let (job, video, side) = plain_job();
    let started = crate::digest::digests_started();
    let mut out = Cursor::new(vec![]);
    let report = crate::join_without_digests(&job, &mut out).unwrap();
    assert_eq!(
        crate::digest::digests_started(),
        started,
        "no packet digest is started"
    );
    let out = out.into_inner();
    let got = by_track(&synth::read_packets(&out).unwrap());
    assert_eq!(got[&1], expect(video));
    for (t, out_t) in [(1u64, 2u64), (2, 3), (3, 4)] {
        assert_eq!(
            got[&out_t],
            expect(side.iter().filter(|p| p.track == t).cloned())
        );
    }
    assert_eq!(
        report.tracks.iter().map(|t| t.packets).collect::<Vec<_>>(),
        vec![96, 200, 400, 8]
    );
    assert_eq!(report.bytes, out.len() as u64);
    let (digested, _) = run(&job).unwrap();
    assert_eq!(
        out, digested,
        "byte for byte what the digesting join writes"
    );
}

#[test]
fn a_join_without_digests_still_refuses_a_block_whose_lacing_does_not_fit() {
    let mut side = side_packets(0..200, 0, 0..400, 0..8);
    let bad = side
        .iter_mut()
        .find(|p| p.track == 1 && p.ts == 13)
        .unwrap();
    // Fixed lacing of four frames over 39 bytes.
    bad.data[0] = 3;
    bad.lacing = 2;
    let job = job_with_side(&side);
    let expected = JoinError::Malformed {
        input: InputRef::SidePiece(0),
        at: 13,
        what: Malformation::BadLacing,
    };
    let mut out = Cursor::new(vec![]);
    assert_eq!(
        crate::join_without_digests(&job, &mut out).unwrap_err(),
        expected
    );
    assert_eq!(refuse(&job), expected);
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

/// Frames at the given times (ms), a key frame first, in that order.
fn timed_frames(times: &[i64], seed: u64) -> Vec<SynthPacket> {
    times
        .iter()
        .enumerate()
        .map(|(i, ts)| {
            SynthPacket::simple(
                1,
                *ts,
                i == 0,
                synth::packet_bytes(1, i as u64 + seed, 64 + i % 7),
            )
        })
        .collect()
}

#[test]
fn a_seam_inside_the_slow_part_of_a_mixed_rate_source_joins() {
    // 24 fps declared, then a stretch at 12 fps: segment 1 is cut inside
    // the slow stretch, so the seam's step is one slow frame.
    let fast: Vec<i64> = (0..24).map(frame_ts).collect();
    let slow_start = fast[23] + 83;
    let slow: Vec<i64> = (0..24).map(|i| slow_start + i * 83).collect();
    let (first_half, second_half) = slow.split_at(12);
    let segment0: Vec<i64> = fast.iter().chain(first_half).copied().collect();
    let (mut job, _, _) = plain_job();
    job.segments = vec![
        segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&timed_frames(&segment0, 0)),
        segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&timed_frames(second_half, 100)),
    ];
    job.side[0].source = side_file().to_bytes(&side_packets(0..40, 0, 0..80, 0..2));
    let (_, report) = run(&job).expect("a long frame at the seam is the source's own");
    assert_eq!(report.tracks[0].packets, 48);
}

#[test]
fn a_lost_frame_in_the_slow_part_of_a_mixed_rate_source_is_refused() {
    let fast: Vec<i64> = (0..24).map(frame_ts).collect();
    let slow_start = fast[23] + 83;
    let slow: Vec<i64> = (0..24).map(|i| slow_start + i * 83).collect();
    let segment0: Vec<i64> = fast.iter().chain(&slow[..12]).copied().collect();
    let (mut job, _, _) = plain_job();
    job.segments = vec![
        segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&timed_frames(&segment0, 0)),
        segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&timed_frames(&slow[13..], 100)),
    ];
    job.side[0].source = side_file().to_bytes(&side_packets(0..40, 0, 0..80, 0..2));
    assert_eq!(
        refuse(&job),
        JoinError::SegmentGap {
            segment: 1,
            previous_last: slow[11],
            first: slow[13],
            allowed_step: 84
        }
    );
}

/// A pulled-down film's frame times: two fields then three, 33 and 50 ms.
fn pulled_down(from: i64, count: usize) -> Vec<i64> {
    let mut t = from;
    (0..count)
        .map(|i| {
            let at = t;
            t += if i % 2 == 0 { 33 } else { 50 };
            at
        })
        .collect()
}

#[test]
fn a_seam_on_a_long_frame_of_a_pulled_down_film_joins() {
    // The seam's step is a three-field frame; the steps next to it are
    // two-field ones.
    let times = pulled_down(0, 48);
    let (mut job, _, _) = plain_job();
    job.segments = vec![
        segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&timed_frames(&times[..24], 0)),
        segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&timed_frames(&times[24..], 100)),
    ];
    assert_eq!(times[24] - times[23], 50);
    assert_eq!(times[23] - times[22], 33);
    assert_eq!(times[25] - times[24], 33);
    job.side[0].source = side_file().to_bytes(&side_packets(0..40, 0, 0..80, 0..2));
    let (_, report) = run(&job).expect("a three-field frame at the seam is the film's own");
    assert_eq!(report.tracks[0].packets, 48);
}

#[test]
fn a_lost_frame_of_a_pulled_down_film_is_refused() {
    let times = pulled_down(0, 48);
    let (mut job, _, _) = plain_job();
    job.segments = vec![
        segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&timed_frames(&times[..24], 0)),
        segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&timed_frames(&times[25..], 100)),
    ];
    job.side[0].source = side_file().to_bytes(&side_packets(0..40, 0, 0..80, 0..2));
    assert_eq!(
        refuse(&job),
        JoinError::SegmentGap {
            segment: 1,
            previous_last: times[23],
            first: times[25],
            allowed_step: 51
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

/// The BlockAdditionMapping an AV1 encoder's muxer writes for Dolby Vision
/// profile 10: a 'dvvC' record of `compatibility` over level 6.
fn av1_dolby_vision_mapping(compatibility: u8) -> Vec<u8> {
    // dvvC: version 1.0, profile 10 level 6 with RPU and base layer, then
    // the compatibility id; the rest reserved.
    let mut record = vec![1, 0, 10 << 1, (6 << 3) | 0b101, compatibility << 4];
    record.resize(24, 0);
    let mut mapping = vec![];
    ebml::put_elem(
        &mut mapping,
        id::BLOCK_ADD_ID_NAME,
        b"Dolby Vision configuration",
    );
    ebml::put_uint(
        &mut mapping,
        id::BLOCK_ADD_ID_TYPE,
        u64::from_be_bytes(*b"\0\0\0\0dvvC"),
    );
    ebml::put_elem(&mut mapping, id::BLOCK_ADD_ID_EXTRA_DATA, &record);
    let mut out = vec![];
    ebml::put_elem(&mut out, id::BLOCK_ADDITION_MAPPING, &mapping);
    out
}

fn dolby_vision_segment(range: Range<u64>, compatibility: u8) -> (Vec<u8>, Vec<SynthPacket>) {
    let p = frames(range, 0);
    let video = SynthTrack {
        block_addition_mappings: Some(av1_dolby_vision_mapping(compatibility)),
        ..SynthTrack::video(1, VIDEO_UID)
    };
    (segment_file(video).to_bytes(&p), p)
}

#[test]
fn a_dolby_vision_mapping_every_segment_carries_is_kept_and_a_mismatch_refused() {
    let (mut job, _, _) = plain_job();
    let mut video = vec![];
    for s in 0..4 {
        let (bytes, packets) = dolby_vision_segment(s * GOP..(s + 1) * GOP, 1);
        job.segments[s as usize] = bytes;
        video.extend(packets);
    }
    let (out, _) = run(&job).unwrap();
    let (header, _) = crate::reader::read_all(&out).unwrap();
    let mapping: Vec<_> = header.tracks[0]
        .children
        .iter()
        .filter(|(eid, _)| *eid == id::BLOCK_ADDITION_MAPPING)
        .map(|(_, payload)| payload.clone())
        .collect();
    let mut written = vec![];
    ebml::put_elem(&mut written, id::BLOCK_ADDITION_MAPPING, &mapping.concat());
    assert_eq!(mapping.len(), 1, "one mapping, as the segments wrote it");
    assert_eq!(written, av1_dolby_vision_mapping(1));
    // Every frame, and so every metadata OBU in it, comes back as written.
    let got = by_track(&synth::read_packets(&out).unwrap());
    assert_eq!(got[&1], expect(video));

    // A segment whose record differs, or that has none, is another stream.
    for other in [dolby_vision_segment(48..72, 4).0, segment(48..72).0] {
        let mut mismatched = job.clone();
        mismatched.segments[2] = other;
        assert_eq!(
            refuse(&mismatched),
            JoinError::SegmentTrackMismatch { segment: 2 }
        );
        assert_eq!(
            refuse(&mismatched).reason(),
            crate::error::reasons::TRANSCODE_JOIN_SEGMENT_TRACK_MISMATCH
        );
    }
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

/// A TrueHD-like packet 5/6 ms long, so neighbours share a millisecond;
/// every seventh is a sync packet.
fn thd_shared(k: i64) -> SynthPacket {
    SynthPacket::simple(
        2,
        k * 5 / 6,
        k % 7 == 0,
        synth::packet_bytes(21, k as u64, 30),
    )
}

/// Two side pieces whose TrueHD track packets share milliseconds: the
/// first keeps `keep` of packets 0..100, the second holds 40..200 and goes
/// on `skip` packets in.
fn shared_millisecond_job(keep: u64, skip: u64) -> JoinJob<Vec<u8>> {
    let (mut job, _, _) = plain_job();
    let piece = |opus_k: Range<i64>, seed, thd_k: Range<i64>, sub_k: Range<i64>| {
        let mut p: Vec<SynthPacket> = opus_k.map(|k| opus(k, seed)).collect();
        p.extend(thd_k.map(thd_shared));
        p.extend(sub_k.map(sub));
        p.sort_by_key(|x| (x.ts, x.track));
        side_file().to_bytes(&p)
    };
    job.side = vec![
        SidePiece {
            source: piece(0..121, 0, 0..100, 0..5),
            tracks: vec![
                cont(1, 0, Some(100), None),
                cont(2, 0, Some(keep), None),
                cont(3, 0, Some(4), None),
            ],
        },
        SidePiece {
            source: piece(50..200, 1, 40..200, 2..8),
            tracks: vec![
                cont(1, 50, None, None),
                cont(2, skip, None, None),
                cont(3, 2, None, None),
            ],
        },
    ];
    job
}

#[test]
fn a_copied_track_goes_on_at_a_sync_packet_sharing_the_last_kept_millisecond() {
    // Packet 48 (kept) and sync packet 49 (the resume) are both at 40 ms.
    assert_eq!(thd_shared(48).ts, thd_shared(49).ts);
    let (out, _) = run(&shared_millisecond_job(49, 9)).expect("joins");
    let joined = by_track(&synth::read_packets(&out).unwrap());
    let expected: Vec<_> = (0..200)
        .map(thd_shared)
        .map(|p| (p.ts, p.key, p.data))
        .collect();
    // The joined file numbers video 1, so the TrueHD track is 3.
    assert_eq!(joined[&3], expected);
}

#[test]
fn refuses_a_copied_resume_that_repeats_a_sync_packet_of_the_last_kept_millisecond() {
    // The first piece ends on sync packet 42 and packet 43, both at 35 ms;
    // the second goes on at packet 42 again.
    assert_eq!(thd_shared(42).ts, thd_shared(43).ts);
    assert_eq!(
        refuse(&shared_millisecond_job(44, 2)),
        JoinError::SideOverlap {
            piece: 1,
            track: 2,
            previous_last: 35,
            first: 35,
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
        metadata: None,
        video_turn: None,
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
                metadata: None,
                video_turn: None,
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

/// A file input opened directly, as a caller with files on disk supplies one.
struct FileInput(std::path::PathBuf);

impl crate::InputSource for FileInput {
    fn open(&self) -> std::io::Result<Box<dyn std::io::Read + '_>> {
        Ok(Box::new(std::fs::File::open(&self.0)?))
    }
}

#[test]
fn refuses_an_input_that_cannot_be_opened() {
    let job = JoinJob {
        segments: vec![FileInput("/nonexistent/synthetic/v0000.mkv".into())],
        side: vec![],
        metadata: None,
        video_turn: None,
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

// ---------------------------------------------------------------- verification

/// A job whose single side piece is `side` (a whole-track copy of each).
fn job_with_side(side: &[SynthPacket]) -> JoinJob<Vec<u8>> {
    let (mut job, _, _) = plain_job();
    job.side = vec![SidePiece {
        source: side_file().to_bytes(side),
        tracks: vec![whole(1), whole(2), whole(3)],
    }];
    job
}

fn side_map() -> Vec<TrackMapping> {
    (1..=3)
        .map(|n| TrackMapping {
            output_track: n + 1,
            role: TrackRole::Copy { source_track: n },
        })
        .collect()
}

fn verify(source: &[u8], out_report: &JoinReport) -> Vec<Outcome> {
    let src = digest_source(source, &[], &JoinLimits::default()).unwrap();
    compare(&src, &side_map(), out_report)
        .into_iter()
        .map(|v| v.outcome)
        .collect()
}

#[test]
fn the_report_digests_are_those_of_a_walk_of_the_output() {
    let (job, _, _) = plain_job();
    let (out, report) = run(&job).unwrap();
    let walked = digest_source(&out, &[], &JoinLimits::default()).unwrap();
    assert_eq!(walked.tracks.len(), report.tracks.len());
    for (w, r) in walked.tracks.iter().zip(&report.tracks) {
        assert_eq!(w.number, r.number);
        assert_eq!(w.digest, r.digest);
        assert_eq!(r.digest.packets, r.packets);
        assert_eq!(r.digest.first_timestamp, r.first_timestamp);
        assert_eq!(r.digest.last_timestamp, r.last_timestamp);
    }
    // Chosen tracks only, in source order; an unknown number is left out.
    let some = digest_source(&out, &[3, 1, 99], &JoinLimits::default()).unwrap();
    let numbers: Vec<u64> = some.tracks.iter().map(|t| t.number).collect();
    assert_eq!(numbers, [1, 3]);
}

#[test]
fn copied_tracks_compare_identical_to_their_source() {
    let (job, _, side) = plain_job();
    let (_, report) = run(&job).unwrap();
    let source = side_file().to_bytes(&side);
    for o in verify(&source, &report) {
        assert!(o.is_identical(), "{o:?}");
        assert_eq!(o.reason(), verify_reasons::TRANSCODE_VERIFY_IDENTICAL);
    }
    // The same across two pieces joined at a resume.
    let job = two_piece_job(
        p1_ok(),
        vec![
            cont(1, 50, None, None),
            cont(2, 70, None, None),
            cont(3, 2, None, None),
        ],
    );
    let (_, report) = run(&job).unwrap();
    let source = side_file().to_bytes(&side_packets(0..200, 0, 0..400, 0..8));
    let o = verify(&source, &report);
    // Opus differs after the resume (piece 2 carries other bytes), the rest
    // is identical.
    assert_eq!(
        o[0].reason(),
        verify_reasons::TRANSCODE_VERIFY_PACKETS_DIFFER
    );
    assert_eq!(
        o[0],
        Outcome::PacketsDiffer {
            packets: 64..128,
            payloads: true,
            timestamps: false
        }
    );
    assert!(o[1].is_identical() && o[2].is_identical(), "{o:?}");
}

#[test]
fn a_missing_packet_is_found_at_its_index() {
    let full = side_packets(0..200, 0, 0..400, 0..8);
    let mut short = full.clone();
    short.retain(|p| !(p.track == 2 && p.ts == 123 * 10));
    let (out, report) = run(&job_with_side(&short)).unwrap();
    let source = side_file().to_bytes(&full);
    let o = verify(&source, &report);
    assert!(o[0].is_identical() && o[2].is_identical(), "{o:?}");
    assert_eq!(
        o[1],
        Outcome::PacketCountDiffers {
            source: 400,
            output: 399,
            first_difference: Some(64..128)
        }
    );
    assert_eq!(
        o[1].reason(),
        verify_reasons::TRANSCODE_VERIFY_PACKET_COUNT_DIFFERS
    );
    let d = locate_difference(
        &source[..],
        2,
        &out[..],
        3,
        &[64..128],
        &JoinLimits::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(d.packet, 123);
    assert_eq!(d.what, Difference::Missing);
    assert_eq!(
        d.what.reason(),
        verify_reasons::TRANSCODE_VERIFY_PACKET_MISSING
    );
    assert_eq!(d.source.unwrap().timestamp, Some(1230));
    assert_eq!(d.output.unwrap().timestamp, Some(1240));
    // The other way round: an extra packet.
    let mut extra = full.clone();
    let mut dup = thd(123);
    dup.ts += 5;
    extra.push(dup);
    extra.sort_by_key(|x| (x.ts, x.track));
    let (out, report) = run(&job_with_side(&extra)).unwrap();
    let o = verify(&source, &report);
    assert!(matches!(
        o[1],
        Outcome::PacketCountDiffers { output: 401, .. }
    ));
    let d = locate_difference(
        &source[..],
        2,
        &out[..],
        3,
        &[64..128],
        &JoinLimits::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!((d.packet, d.what), (124, Difference::Extra));
}

#[test]
fn a_changed_packet_is_found_with_what_changed() {
    let full = side_packets(0..200, 0, 0..400, 0..8);
    let source = side_file().to_bytes(&full);
    let changed = |f: &dyn Fn(&mut SynthPacket)| {
        let mut p = full.clone();
        for x in p.iter_mut().filter(|x| x.track == 2 && x.ts == 3000) {
            f(x);
        }
        run(&job_with_side(&p)).unwrap()
    };
    // (change, payloads differ, timestamps differ, what is named)
    type Case<'a> = (&'a dyn Fn(&mut SynthPacket), bool, bool, Difference);
    let cases: [Case; 4] = [
        (&|x| x.data[3] ^= 1, true, false, Difference::Payload),
        (&|x| x.data.push(0), true, false, Difference::Length),
        (&|x| x.ts += 1, false, true, Difference::Timestamp),
        (&|x| x.key = !x.key, true, false, Difference::KeyFlag),
    ];
    for (f, payloads, timestamps, what) in cases {
        let (out, report) = changed(f);
        let o = verify(&source, &report);
        assert_eq!(
            o[1],
            Outcome::PacketsDiffer {
                packets: 256..320,
                payloads,
                timestamps
            },
            "{what:?}"
        );
        let d = locate_difference(
            &source[..],
            2,
            &out[..],
            3,
            &[256..320],
            &JoinLimits::default(),
        )
        .unwrap()
        .unwrap();
        assert_eq!((d.packet, d.what), (300, what));
        assert!(o[0].is_identical() && o[2].is_identical());
    }
}

#[test]
fn an_encoded_video_compares_frame_count_and_timestamps_not_order() {
    let (job, video, _) = plain_job();
    let (_, report) = run(&job).unwrap();
    let map = |role| {
        [TrackMapping {
            output_track: 1,
            role,
        }]
    };
    let src = |mut p: Vec<SynthPacket>| {
        // The source in presentation order: same frames, another order.
        p.sort_by_key(|x| x.ts);
        let b = segment_file(SynthTrack::video(1, VIDEO_UID)).to_bytes(&p);
        digest_source(&b[..], &[], &JoinLimits::default()).unwrap()
    };
    let s = src(video.clone());
    let enc = compare(
        &s,
        &map(TrackRole::EncodedVideo { source_track: 1 }),
        &report,
    );
    assert!(enc[0].outcome.is_identical(), "{enc:?}");
    // As a copy, the order matters.
    let copy = compare(&s, &map(TrackRole::Copy { source_track: 1 }), &report);
    assert!(matches!(
        copy[0].outcome,
        Outcome::PacketsDiffer {
            timestamps: true,
            ..
        }
    ));
    // One frame a tick late.
    let mut moved = video.clone();
    moved[40].ts += 1;
    let enc = compare(
        &src(moved),
        &map(TrackRole::EncodedVideo { source_track: 1 }),
        &report,
    );
    assert_eq!(enc[0].outcome, Outcome::TimestampsDiffer { packets: 96 });
    assert_eq!(
        enc[0].outcome.reason(),
        verify_reasons::TRANSCODE_VERIFY_TIMESTAMPS_DIFFER
    );
    let mut fewer = video.clone();
    fewer.pop();
    let enc = compare(
        &src(fewer),
        &map(TrackRole::EncodedVideo { source_track: 1 }),
        &report,
    );
    assert_eq!(
        enc[0].outcome,
        Outcome::PacketCountDiffers {
            source: 95,
            output: 96,
            first_difference: None
        }
    );
}

#[test]
fn verdicts_for_tracks_that_cannot_be_compared() {
    let (job, _, side) = plain_job();
    let (_, report) = run(&job).unwrap();
    let src = digest_source(
        &side_file().to_bytes(&side)[..],
        &[1],
        &JoinLimits::default(),
    )
    .unwrap();
    let m = [
        TrackMapping {
            output_track: 2,
            role: TrackRole::Encoded,
        },
        TrackMapping {
            output_track: 3,
            role: TrackRole::Copy { source_track: 2 },
        },
        TrackMapping {
            output_track: 9,
            role: TrackRole::Copy { source_track: 1 },
        },
    ];
    let v: Vec<&str> = compare(&src, &m, &report)
        .iter()
        .map(|v| v.outcome.reason())
        .collect();
    assert_eq!(
        v,
        [
            verify_reasons::TRANSCODE_VERIFY_NOT_COMPARED,
            verify_reasons::TRANSCODE_VERIFY_SOURCE_TRACK_MISSING,
            verify_reasons::TRANSCODE_VERIFY_OUTPUT_TRACK_MISSING,
        ]
    );
    // A source in microsecond ticks.
    let mut f = side_file();
    f.scale = 1_000;
    let src = digest_source(&f.to_bytes(&side)[..], &[], &JoinLimits::default()).unwrap();
    assert_eq!(
        compare(&src, &side_map()[..1], &report)[0].outcome,
        Outcome::TimestampScaleDiffers {
            source: 1_000,
            output: 1_000_000
        }
    );
}

#[test]
fn the_source_walk_refuses_what_the_join_refuses() {
    let limits = JoinLimits::default();
    let e = digest_source(&b"not matroska"[..], &[], &limits).unwrap_err();
    assert_eq!(
        e,
        JoinError::NotMatroska {
            input: InputRef::Source
        }
    );
    let (job, _, _) = plain_job();
    let (out, _) = run(&job).unwrap();
    let e = digest_source(&out[..out.len() / 2], &[], &limits).unwrap_err();
    assert!(
        matches!(
            e,
            JoinError::Truncated {
                input: InputRef::Source,
                ..
            }
        ),
        "{e:?}"
    );
    let small = JoinLimits {
        max_block_bytes: 32,
        ..JoinLimits::default()
    };
    let e = digest_source(&out[..], &[], &small).unwrap_err();
    assert_eq!(e.reason(), crate::reasons::TRANSCODE_JOIN_ELEMENT_TOO_LARGE);
}

#[test]
fn only_a_matroska_file_is_read_back_as_the_output() {
    let limits = JoinLimits::default();
    let (job, _, _) = plain_job();
    let (out, _) = run(&job).unwrap();
    // The first box of an ISO file and the first packet of a transport
    // stream: containers the join never writes.
    let mut mp4 = vec![0, 0, 0, 0x18];
    mp4.extend_from_slice(b"ftypisom\0\0\x02\0isomiso2");
    let mut ts = vec![0x47, 0x40, 0x00, 0x10];
    ts.resize(188, 0xff);
    for other in [&mp4[..], &ts[..], &b""[..]] {
        let e = locate_difference(&out[..], 1, other, 1, &[0..1], &limits).unwrap_err();
        assert_eq!(
            e,
            JoinError::NotMatroska {
                input: InputRef::Output
            }
        );
        assert_eq!(e.reason(), crate::reasons::TRANSCODE_JOIN_NOT_MATROSKA);
        let e = digest_source(other, &[], &limits).unwrap_err();
        assert_eq!(
            e,
            JoinError::NotMatroska {
                input: InputRef::Source
            }
        );
    }
}

/// The source holds thd packet 123 and `extras` laced (Xiph) into one block
/// with no duration, so the extras have no timestamp; the output holds the
/// frames unlaced, `out_extras` after packet 123 at their timestamps.
fn laced_source_and_output(
    extras: &[Vec<u8>],
    out_extras: &[(i64, Vec<u8>)],
) -> (Vec<u8>, Vec<u8>, JoinReport) {
    let full = side_packets(0..200, 0, 0..400, 0..8);
    let mut src = full.clone();
    for p in src.iter_mut().filter(|p| p.track == 2 && p.ts == 1230) {
        let mut d = vec![extras.len() as u8, p.data.len() as u8];
        d.extend(extras[..extras.len() - 1].iter().map(|x| x.len() as u8));
        d.extend_from_slice(&p.data);
        extras.iter().for_each(|x| d.extend_from_slice(x));
        p.data = d;
        p.lacing = 1;
    }
    let mut out = full.clone();
    for (ts, data) in out_extras {
        out.push(SynthPacket::simple(2, *ts, false, data.clone()));
    }
    out.sort_by_key(|x| (x.ts, x.track));
    let (out, report) = run(&job_with_side(&out)).unwrap();
    (side_file().to_bytes(&src), out, report)
}

fn locate_thd(source: &[u8], out: &[u8], o: &Outcome) -> Option<(u64, Difference)> {
    locate_difference(source, 2, out, 3, &o.ranges(), &JoinLimits::default())
        .unwrap()
        .map(|d| (d.packet, d.what))
}

#[test]
fn a_laced_source_frame_without_a_timestamp_matches_only_ffmpegs_estimate() {
    let a = synth::packet_bytes(77, 0, 21);
    // FFmpeg's estimate: 1230 ms + 833 us, to the nearest ms.
    let (source, out, report) =
        laced_source_and_output(std::slice::from_ref(&a), &[(1231, a.clone())]);
    let walked = digest_source(&source[..], &[2], &JoinLimits::default()).unwrap();
    let thd_src = &walked.tracks[0].digest;
    assert_eq!(thd_src.packets, 401);
    assert_eq!(thd_src.packets_without_timestamp, 1);
    assert_eq!(thd_src.untimed_packets, [124]);
    let o = verify(&source, &report);
    assert!(o[0].is_identical() && o[2].is_identical(), "{o:?}");
    assert_eq!(
        o[1],
        Outcome::UntimedSourcePackets {
            packets: vec![124],
            windows: vec![64..128]
        }
    );
    assert_eq!(
        o[1].reason(),
        verify_reasons::TRANSCODE_VERIFY_SOURCE_PACKETS_WITHOUT_TIMESTAMP
    );
    assert_eq!(locate_thd(&source, &out, &o[1]), None);
    let d = locate_difference(
        &source[..],
        2,
        &out[..],
        3,
        &[124..125],
        &JoinLimits::default(),
    )
    .unwrap();
    assert_eq!(d, None);
    // Any other timestamp is refused, also one between the neighbours: the
    // previous packet's (a duplicated timestamp), one tick late, or later.
    for t in [1230, 1232, 1235] {
        let (_, out, report) = laced_source_and_output(std::slice::from_ref(&a), &[(t, a.clone())]);
        let o = verify(&source, &report);
        let got = locate_thd(&source, &out, &o[1]);
        assert_eq!(got, Some((124, Difference::Timestamp)), "{t}");
    }
    // Past the source's next timestamp the frame moves after it: the
    // output goes on with the source's next packet.
    let (_, out, report) = laced_source_and_output(std::slice::from_ref(&a), &[(1245, a.clone())]);
    let o = verify(&source, &report);
    assert_eq!(
        locate_thd(&source, &out, &o[1]),
        Some((124, Difference::Missing))
    );
    // Other content in the untimed frame.
    let mut other = a.clone();
    other[0] ^= 1;
    let (_, out, report) = laced_source_and_output(std::slice::from_ref(&a), &[(1231, other)]);
    let o = verify(&source, &report);
    assert_eq!(
        o[1],
        Outcome::PacketsDiffer {
            packets: 64..128,
            payloads: true,
            timestamps: true
        }
    );
    assert_eq!(
        locate_thd(&source, &out, &o[1]),
        Some((124, Difference::Payload))
    );
}

#[test]
fn untimed_frames_chain_the_estimate_and_keep_their_order() {
    let a = synth::packet_bytes(77, 0, 21);
    let b = synth::packet_bytes(78, 0, 22);
    let src = [a.clone(), b.clone()];
    // 1230.833 and 1231.666 ms.
    let (source, out, report) =
        laced_source_and_output(&src, &[(1231, a.clone()), (1232, b.clone())]);
    let o = verify(&source, &report);
    assert_eq!(
        o[1],
        Outcome::UntimedSourcePackets {
            packets: vec![124, 125],
            windows: vec![64..128]
        }
    );
    assert_eq!(locate_thd(&source, &out, &o[1]), None);
    let refused = |out_extras: &[(i64, Vec<u8>)]| {
        let (_, out, report) = laced_source_and_output(&src, out_extras);
        let o = verify(&source, &report);
        assert!(!o[1].is_identical());
        locate_thd(&source, &out, &o[1])
    };
    // A reordered pair, at the estimates.
    assert_eq!(
        refused(&[(1231, b.clone()), (1232, a.clone())]),
        Some((124, Difference::Length))
    );
    // Both at the first estimate.
    assert_eq!(
        refused(&[(1231, a.clone()), (1231, b.clone())]),
        Some((125, Difference::Timestamp))
    );
    // A duplicated frame in place of the second.
    assert_eq!(
        refused(&[(1231, a.clone()), (1232, a.clone())]),
        Some((125, Difference::Length))
    );
}

/// A ContentEncodings payload: one zlib ContentEncoding.
fn zlib_encodings() -> Vec<u8> {
    let mut comp = vec![];
    ebml::put_uint(&mut comp, ebml::id::CONTENT_COMP_ALGO, 0);
    let mut e = vec![];
    ebml::put_elem(&mut e, ebml::id::CONTENT_COMPRESSION, &comp);
    let mut out = vec![];
    ebml::put_elem(&mut out, ebml::id::CONTENT_ENCODING, &e);
    out
}

fn zlib(data: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut e = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
    e.write_all(data).unwrap();
    e.finish().unwrap()
}

#[test]
fn a_zlib_source_track_verifies_against_its_inflated_copy() {
    let full = side_packets(0..200, 0, 0..400, 0..8);
    let (out, report) = run(&job_with_side(&full)).unwrap();
    let source = |f: &dyn Fn(usize, &[u8]) -> Vec<u8>| {
        let mut file = side_file();
        file.tracks[2].content_encodings = Some(zlib_encodings());
        let mut n = 0;
        let packets: Vec<SynthPacket> = full
            .iter()
            .cloned()
            .map(|mut p| {
                if p.track == 3 {
                    p.data = f(n, &p.data);
                    n += 1;
                }
                p
            })
            .collect();
        file.to_bytes(&packets)
    };
    let s = source(&|_, d| zlib(d));
    let o = verify(&s, &report);
    assert!(o.iter().all(Outcome::is_identical), "{o:?}");
    let walked = digest_source(&s[..], &[3], &JoinLimits::default()).unwrap();
    assert_eq!(
        walked.tracks[0].digest.encoding,
        crate::PayloadEncoding::Zlib
    );
    // Bytes after the stream's end are ignored, as FFmpeg ignores them.
    let s = source(&|_, d| [zlib(d), vec![9, 9, 9]].concat());
    assert!(verify(&s, &report).iter().all(Outcome::is_identical));
    // A frame that fails its Adler-32 check is named; locate refuses it.
    let s = source(&|n, d| {
        let mut z = zlib(d);
        if n == 3 {
            *z.last_mut().unwrap() ^= 1;
        }
        z
    });
    let o = verify(&s, &report);
    let bad = Outcome::FrameUndecodable {
        packet: 3,
        why: crate::DecodeFailure::Corrupt,
    };
    assert_eq!(o[2], bad);
    assert_eq!(
        o[2].reason(),
        verify_reasons::TRANSCODE_VERIFY_FRAME_UNDECODABLE
    );
    assert!(o[0].is_identical() && o[1].is_identical());
    let e = locate_difference(&s[..], 3, &out[..], 4, &[0..8], &JoinLimits::default()).unwrap_err();
    assert!(
        matches!(
            e,
            JoinError::Malformed {
                input: InputRef::Source,
                what: Malformation::UndecodableFrame,
                ..
            }
        ),
        "{e:?}"
    );
    // Content that differs after inflation is located as usual.
    let s = source(&|n, d| {
        let mut d = d.to_vec();
        if n == 5 {
            d[0] ^= 1;
        }
        zlib(&d)
    });
    let o = verify(&s, &report);
    let d = locate_difference(
        &s[..],
        3,
        &out[..],
        4,
        &o[2].ranges(),
        &JoinLimits::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!((d.packet, d.what), (5, Difference::Payload));
}

// ---------------------------------------------------------------- digests

mod digests {
    use crate::digest::{
        self, DecodeFailure, Digests, LEAF_PACKETS, MAX_WINDOWS, PayloadEncoding, UndecodableFrame,
    };
    use crate::ebml::{self, id};
    use crate::error::Malformation;
    use crate::reader::{Block, TrackEntry};

    fn block(ts: i64, lacing: u8, data: Vec<u8>, duration: Option<u64>) -> Block {
        Block {
            track: 1,
            ts,
            key: true,
            simple: duration.is_none(),
            flags: 0x80 | lacing << 1,
            payload: data,
            body: 0,
            extra: vec![],
            duration,
        }
    }

    #[allow(clippy::type_complexity)]
    fn split(
        b: &Block,
        default_ns: Option<u64>,
    ) -> Result<Vec<(Option<i64>, Vec<u8>)>, Malformation> {
        let mut v = vec![];
        digest::frames(b, default_ns, 1_000_000, |ts, _, d| {
            v.push((ts, d.to_vec()))
        })?;
        Ok(v)
    }

    fn frame_bytes(sizes: &[usize]) -> Vec<Vec<u8>> {
        sizes
            .iter()
            .enumerate()
            .map(|(i, &n)| crate::synth::packet_bytes(5, i as u64, n))
            .collect()
    }

    fn xiph(f: &[Vec<u8>]) -> Vec<u8> {
        let mut d = vec![(f.len() - 1) as u8];
        for x in &f[..f.len() - 1] {
            let mut n = x.len();
            while n >= 255 {
                d.push(255);
                n -= 255;
            }
            d.push(n as u8);
        }
        f.iter().for_each(|x| d.extend_from_slice(x));
        d
    }

    fn ebml_laced(f: &[Vec<u8>]) -> Vec<u8> {
        let mut d = vec![(f.len() - 1) as u8];
        ebml::put_size(&mut d, f[0].len() as u64);
        for w in f[..f.len() - 1].windows(2) {
            let diff = w[1].len() as i64 - w[0].len() as i64;
            // A 2-byte signed vint: bias 2^13 - 1.
            let raw = (diff + 8191) as u16 | 0x4000;
            d.extend_from_slice(&raw.to_be_bytes());
        }
        f.iter().for_each(|x| d.extend_from_slice(x));
        d
    }

    #[test]
    fn every_lacing_splits_into_its_frames_with_ffmpeg_timestamps() {
        let f = frame_bytes(&[3, 300, 7, 600]);
        let ts = |v: Vec<(Option<i64>, Vec<u8>)>| -> Vec<Option<i64>> {
            v.into_iter().map(|x| x.0).collect()
        };
        for data in [xiph(&f), ebml_laced(&f)] {
            let lacing = if data == xiph(&f) { 1 } else { 3 };
            // BlockDuration 40 over four frames.
            let got = split(&block(100, lacing, data.clone(), Some(40)), None).unwrap();
            let frames: Vec<Vec<u8>> = got.iter().map(|x| x.1.clone()).collect();
            assert_eq!(frames, f);
            assert_eq!(ts(got), [Some(100), Some(110), Some(120), Some(130)]);
            // DefaultDuration 2.5 ms a frame: block duration 10 ticks.
            let got = split(&block(100, lacing, data.clone(), None), Some(2_500_000)).unwrap();
            assert_eq!(ts(got), [Some(100), Some(102), Some(105), Some(107)]);
            // No duration: only the first frame has a timestamp.
            let got = split(&block(100, lacing, data.clone(), None), None).unwrap();
            assert_eq!(ts(got), [Some(100), None, None, None]);
            // A share that rounds to zero ends the timestamps.
            let got = split(&block(100, lacing, data, Some(2)), None).unwrap();
            assert_eq!(ts(got), [Some(100), None, None, None]);
        }
        let same = frame_bytes(&[9, 9, 9]);
        let mut fixed = vec![2];
        fixed.extend(same.iter().flatten());
        let got = split(&block(7, 2, fixed, Some(3)), None).unwrap();
        assert_eq!(got.iter().map(|x| x.1.clone()).collect::<Vec<_>>(), same);
        assert_eq!(ts(got), [Some(7), Some(8), Some(9)]);
        // Unlaced: the block is the frame.
        let got = split(&block(5, 0, vec![1, 2, 3], None), None).unwrap();
        assert_eq!(got, [(Some(5), vec![1, 2, 3])]);
    }

    #[test]
    fn bad_lacing_is_refused() {
        let bad = |lacing, data: Vec<u8>| split(&block(0, lacing, data, None), None);
        assert_eq!(bad(1, vec![]), Err(Malformation::BadLacing));
        // Xiph sizes past the data.
        assert_eq!(bad(1, vec![1, 200, 1, 2]), Err(Malformation::BadLacing));
        // A size run that never ends.
        assert_eq!(bad(1, vec![1, 255, 255]), Err(Malformation::BadLacing));
        // Fixed sizes that do not divide the data.
        assert_eq!(bad(2, vec![2, 1, 2, 3, 4]), Err(Malformation::BadLacing));
        // EBML: a bad vint, then a negative size.
        assert_eq!(bad(3, vec![1, 0]), Err(Malformation::BadLacing));
        assert_eq!(
            bad(3, vec![2, 0x81, 0x40, 0x00, 9, 9]),
            Err(Malformation::BadLacing)
        );
    }

    fn entry(encodings: Option<Vec<u8>>) -> TrackEntry {
        TrackEntry {
            number: 1,
            uid: Some(1),
            kind: 2,
            codec_id: b"A_AC3".to_vec(),
            default_duration_ns: None,
            children: encodings
                .map(|e| (id::CONTENT_ENCODINGS, e))
                .into_iter()
                .collect(),
        }
    }

    fn encodings(kind: u64, algo: Option<u64>, settings: &[u8]) -> Vec<u8> {
        let mut comp = vec![];
        if let Some(a) = algo {
            ebml::put_uint(&mut comp, id::CONTENT_COMP_ALGO, a);
        }
        ebml::put_elem(&mut comp, id::CONTENT_COMP_SETTINGS, settings);
        let mut e = vec![];
        ebml::put_uint(&mut e, id::CONTENT_ENCODING_TYPE, kind);
        ebml::put_elem(&mut e, id::CONTENT_COMPRESSION, &comp);
        let mut out = vec![];
        ebml::put_elem(&mut out, id::CONTENT_ENCODING, &e);
        out
    }

    fn digest_of(e: &TrackEntry, blocks: Vec<Block>) -> digest::TrackDigest {
        digest_with(e, blocks, 64 << 20, u64::MAX)
    }

    /// With `max_frame` and the bytes hashed inline before the workers.
    fn digest_with(
        e: &TrackEntry,
        blocks: Vec<Block>,
        max_frame: u64,
        inline_bytes: u64,
    ) -> digest::TrackDigest {
        let mut d = Digests::new([e], 1_000_000, max_frame).with_inline_bytes(inline_bytes);
        for b in blocks {
            d.add_block(0, b).unwrap();
        }
        d.finish().remove(0)
    }

    #[test]
    fn header_stripped_frames_digest_as_the_plain_frames() {
        let prefix = [0x0B, 0x77];
        let frames = frame_bytes(&[50, 70, 20, 90]);
        let plain: Vec<Block> = frames
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let mut d = prefix.to_vec();
                d.extend_from_slice(f);
                block(i as i64 * 10, 0, d, None)
            })
            .collect();
        let stripped: Vec<Block> = frames
            .iter()
            .enumerate()
            .map(|(i, f)| block(i as i64 * 10, 0, f.clone(), None))
            .collect();
        let hs = entry(Some(encodings(0, Some(3), &prefix)));
        assert_eq!(
            digest::payload_encoding(&hs),
            PayloadEncoding::HeaderStripped(prefix.to_vec())
        );
        let a = digest_of(&entry(None), plain);
        let b = digest_of(&hs, stripped);
        assert_eq!(a.digest, b.digest);
        assert_eq!(a.windows, b.windows);
    }

    fn content_encoding(fields: &[(u32, u64)], compression: Option<&[u8]>) -> Vec<u8> {
        let mut e = vec![];
        for &(i, v) in fields {
            ebml::put_uint(&mut e, i, v);
        }
        if let Some(c) = compression {
            ebml::put_elem(&mut e, id::CONTENT_COMPRESSION, c);
        }
        let mut out = vec![];
        ebml::put_elem(&mut out, id::CONTENT_ENCODING, &e);
        out
    }

    #[test]
    fn content_encodings_are_read_as_ffmpeg_reads_them() {
        let enc = |b: Vec<u8>| digest::payload_encoding(&entry(Some(b)));
        let algo = |a: u64| {
            let mut c = vec![];
            ebml::put_uint(&mut c, id::CONTENT_COMP_ALGO, a);
            c
        };
        // ContentCompAlgo, or the whole ContentCompression, missing: zlib.
        assert_eq!(enc(encodings(0, None, &[])), PayloadEncoding::Zlib);
        assert_eq!(enc(content_encoding(&[], None)), PayloadEncoding::Zlib);
        assert_eq!(
            enc(content_encoding(&[], Some(&algo(0)))),
            PayloadEncoding::Zlib
        );
        // bzlib, lzo and unknown algorithms, and encryption: not undone.
        for a in [1, 2, 4] {
            assert_eq!(
                enc(content_encoding(&[], Some(&algo(a)))),
                PayloadEncoding::Unsupported
            );
        }
        assert_eq!(
            enc(encodings(1, Some(3), &[1])),
            PayloadEncoding::Unsupported
        );
        // A scope without frames (codec private only) leaves frames alone.
        let scope = id::CONTENT_ENCODING_SCOPE;
        assert_eq!(
            enc(content_encoding(&[(scope, 2)], Some(&algo(0)))),
            PayloadEncoding::Plain
        );
        assert_eq!(
            enc(content_encoding(&[(scope, 3)], Some(&algo(0)))),
            PayloadEncoding::Zlib
        );
        // Two encodings (header stripping and zlib, in either order): FFmpeg
        // decodes neither.
        for order in [[0u64, 1], [1, 0]] {
            let order_id = 0x5031;
            let mut both = content_encoding(&[(order_id, order[0])], Some(&algo(3)));
            both.extend(content_encoding(&[(order_id, order[1])], Some(&algo(0))));
            assert_eq!(enc(both), PayloadEncoding::Unsupported);
        }
    }

    #[test]
    fn zlib_frames_digest_as_the_inflated_frames() {
        let frames = frame_bytes(&[50, 20_000, 1, 300, 70_000]);
        let plain: Vec<Block> = frames
            .iter()
            .enumerate()
            .map(|(i, f)| block(i as i64, 0, f.clone(), None))
            .collect();
        let packed: Vec<Block> = frames
            .iter()
            .enumerate()
            .map(|(i, f)| block(i as i64, 0, super::zlib(f), None))
            .collect();
        let z = entry(Some(encodings(0, Some(0), &[])));
        let a = digest_of(&entry(None), plain.clone());
        for inline in [0, u64::MAX] {
            let b = digest_with(&z, packed.clone(), 64 << 20, inline);
            assert_eq!(b.undecodable, None);
            assert_eq!(a.digest, b.digest);
        }
        // Laced zlib frames, each inflated on its own.
        let packed_frames: Vec<Vec<u8>> = frames.iter().map(|f| super::zlib(f)).collect();
        let laced = block(0, 1, xiph(&packed_frames), Some(5));
        let plain_laced = block(0, 1, xiph(&frames), Some(5));
        assert_eq!(
            digest_of(&z, vec![laced]).digest,
            digest_of(&entry(None), vec![plain_laced]).digest
        );
    }

    #[test]
    fn a_zlib_frame_that_does_not_decode_is_named() {
        let z = entry(Some(encodings(0, Some(0), &[])));
        let good = super::zlib(b"synthetic subtitle line");
        let why = |frame: Vec<u8>, max_frame: u64| {
            let blocks = vec![
                block(0, 0, good.clone(), None),
                block(1, 0, frame, None),
                block(2, 0, good.clone(), None),
            ];
            let d = digest_with(&z, blocks, max_frame, u64::MAX);
            assert_eq!(d.packets, 3);
            d.undecodable.map(|u: UndecodableFrame| {
                assert_eq!(u.packet, 1);
                u.why
            })
        };
        let limit = 64 << 20;
        assert_eq!(why(good.clone(), limit), None);
        assert_eq!(why(vec![], limit), Some(DecodeFailure::Empty));
        assert_eq!(
            why(vec![0x78, 0x9C, 0xFF], limit),
            Some(DecodeFailure::Corrupt)
        );
        assert_eq!(why(vec![1, 2, 3, 4], limit), Some(DecodeFailure::Corrupt));
        let mut adler = good.clone();
        *adler.last_mut().unwrap() ^= 0x40;
        assert_eq!(why(adler, limit), Some(DecodeFailure::Corrupt));
        let cut = good[..good.len() - 6].to_vec();
        assert_eq!(why(cut, limit), Some(DecodeFailure::Truncated));
        // Trailing bytes after the stream's end are ignored.
        assert_eq!(why([good.clone(), vec![0; 9]].concat(), limit), None);
        // 8 MiB of zeros in about 8 KiB: within FFmpeg's buffer for its
        // size, so only a lower limit refuses it.
        let bomb = super::zlib(&vec![0u8; 8 << 20]);
        assert!(digest::ffmpeg_inflate_cap(bomb.len()) > 8 << 20);
        assert_eq!(why(bomb.clone(), limit), None);
        assert_eq!(why(bomb.clone(), 1 << 20), Some(DecodeFailure::TooLarge));
        let mut d = flate2::Decompress::new(true);
        let mut out = vec![];
        assert_eq!(
            digest::inflate(&mut d, &bomb, 1 << 20, &mut out),
            Err(DecodeFailure::TooLarge)
        );
        assert!(out.capacity() <= (1 << 20) + 1, "{}", out.capacity());
        assert_eq!(digest::ffmpeg_inflate_cap(1), 14_348_907);
        assert_eq!(digest::ffmpeg_inflate_cap(16_000), 11_664_000);
        assert_eq!(digest::ffmpeg_inflate_cap(4_000_000), 12_000_000);
        assert_eq!(digest::ffmpeg_inflate_cap(9_999_999), 29_999_997);
        // A zip bomb: 16 MiB of zeros in about 16 KiB, past FFmpeg's buffer
        // for its size, refused under any limit.
        let big = super::zlib(&vec![0u8; 16 << 20]);
        let cap = digest::ffmpeg_inflate_cap(big.len());
        assert!(cap < 16 << 20, "{cap}");
        assert_eq!(why(big, u64::MAX), Some(DecodeFailure::TooLarge));
        // A stored frame FFmpeg will not decode, for zlib and for a
        // non-empty stripped header; an empty one is no decoding at all.
        let huge = vec![0u8; 10_000_000];
        assert_eq!(
            why(huge.clone(), u64::MAX),
            Some(DecodeFailure::StoredTooLarge)
        );
        let mut z = None;
        let hs = |p: &[u8]| PayloadEncoding::HeaderStripped(p.to_vec());
        assert!(matches!(
            digest::decode(&hs(&[1]), &huge, u64::MAX, &mut z),
            Err(DecodeFailure::StoredTooLarge)
        ));
        assert!(matches!(
            digest::decode(&hs(&[]), &huge, u64::MAX, &mut z),
            Ok(digest::Frame::Stored)
        ));
        assert!(matches!(
            digest::decode(&hs(&[1]), &huge[1..], u64::MAX, &mut z),
            Ok(digest::Frame::Stored)
        ));
    }

    /// The tree rebuilt from every record, without windows or workers.
    fn naive(records: &[Vec<u8>]) -> (Vec<[u8; 32]>, [u8; 32]) {
        let leaves: Vec<[u8; 32]> = records
            .chunks(LEAF_PACKETS as usize)
            .map(|c| {
                let mut h = blake3::Hasher::new();
                h.update(&[0]);
                c.iter().for_each(|r| {
                    h.update(r);
                });
                *h.finalize().as_bytes()
            })
            .collect();
        (leaves.clone(), digest::root(leaves))
    }

    #[test]
    fn the_streamed_tree_is_the_whole_tree_past_window_merges() {
        // Leaves for two merges of the windows and a partial window.
        let n = LEAF_PACKETS * (MAX_WINDOWS as u64 * 2 + 3) + 17;
        let mut content = vec![];
        let mut timing = vec![];
        let blocks: Vec<Block> = (0..n)
            .map(|i| {
                // Some frames large enough to go to the workers uncopied.
                let len = if i % 997 == 0 {
                    20_000
                } else {
                    (i % 13) as usize
                };
                let data = crate::synth::packet_bytes(3, i, len);
                let ts = (i as i64) * 3 - 50;
                let mut r = vec![u8::from(i % 5 == 0)];
                r.extend_from_slice(&(len as u64).to_le_bytes());
                r.extend_from_slice(&data);
                content.push(r);
                timing.push(digest::timing_bytes(Some(ts)).to_vec());
                let mut b = block(ts, 0, data, None);
                b.key = i % 5 == 0;
                b
            })
            .collect();
        // Inline, pooled from the first byte, and switching part way.
        let all: Vec<_> = [u64::MAX, 0, 1 << 20]
            .into_iter()
            .map(|inline| digest_with(&entry(None), blocks.clone(), 64 << 20, inline))
            .collect();
        assert!(all.iter().all(|d| d == &all[0]));
        let d = all.into_iter().next().unwrap();
        let (leaves, croot) = naive(&content);
        let (tleaves, troot) = naive(&timing);
        assert_eq!(d.packets, n);
        assert_eq!(d.content_digest, croot);
        assert_eq!(d.timing_digest, troot);
        let mut h = blake3::Hasher::new();
        h.update(&[2]);
        h.update(&croot);
        h.update(&troot);
        assert_eq!(d.digest, *h.finalize().as_bytes());
        assert_eq!(d.window_level, 2);
        let up = |l: Vec<[u8; 32]>| digest::level_up(&digest::level_up(&l));
        assert_eq!(d.windows, up(leaves));
        assert_eq!(d.timing_windows, up(tleaves));
        assert_eq!(d.window_packets(), LEAF_PACKETS * 4);
    }
}

// ---------------------------------------------------------------- source tap

mod tap {
    use super::*;
    use crate::{SourceDigests, SourceTap, TapOptions, TapStats, mp4_walk, tap_reasons};

    const UNIT: u64 = 64 << 10;

    fn units(len: u64, unit: u64) -> Vec<(u64, u64)> {
        (0..len.div_ceil(unit))
            .map(|i| (i * unit, unit.min(len - i * unit)))
            .collect()
    }

    /// A server feeding a tap: it serves `order`, and after each unit what
    /// the tap says it needs, in units of `unit`. Bytes below `seen` count
    /// as served already. Returns the digests, the bytes served more than
    /// once, and the tap's stats.
    fn serve(
        mut tap: SourceTap,
        src: &[u8],
        order: &[(u64, u64)],
        seen: u64,
    ) -> (SourceDigests, u64, TapStats) {
        let mut served = vec![false; src.len()];
        served[..seen as usize].fill(true);
        let mut refed = 0;
        let mut give = |tap: &mut SourceTap, at: u64, len: u64| {
            for b in &mut served[at as usize..(at + len) as usize] {
                if std::mem::replace(b, true) {
                    refed += 1;
                }
            }
            tap.feed(at, &src[at as usize..(at + len) as usize])
                .unwrap_or_else(|e| panic!("{}: {e}", e.reason()));
        };
        let answer = |tap: &mut SourceTap, give: &mut dyn FnMut(&mut SourceTap, u64, u64)| {
            let mut rounds = 0;
            while let Some(n) = tap.need() {
                rounds += 1;
                assert!(rounds < 100_000, "need {n:?} never met");
                for (a, l) in units(n.end - n.start, UNIT) {
                    give(tap, n.start + a, l);
                }
            }
        };
        answer(&mut tap, &mut give);
        for &(at, len) in order {
            give(&mut tap, at, len);
            answer(&mut tap, &mut give);
        }
        let stats = tap.stats();
        let d = tap
            .finish()
            .unwrap_or_else(|e| panic!("{}: {e}", e.reason()));
        (d, refed, stats)
    }

    fn matroska(len: usize, opts: &TapOptions) -> SourceTap {
        SourceTap::matroska(len as u64, &[], &JoinLimits::default(), opts).unwrap()
    }

    /// A larger Matroska source: laced TrueHD blocks, zlib subtitles in
    /// BlockGroups, Opus SimpleBlocks.
    fn big_source(sized: bool) -> Vec<u8> {
        let mut file = side_file();
        file.tracks[2].content_encodings = Some(zlib_encodings());
        file.sized_segment = sized;
        let mut p = side_packets(0..3000, 3, 0..6000, 0..120);
        let mut out = vec![];
        let mut i = 0;
        while i < p.len() {
            let mut x = p[i].clone();
            if x.track == 3 {
                x.data = zlib(&x.data);
            }
            // Every 50th TrueHD frame laced (Xiph) with the next one.
            if x.track == 2
                && x.ts % 500 == 0
                && let Some(j) = (i + 1..p.len()).find(|&j| p[j].track == 2)
            {
                let next = p.remove(j);
                let mut d = vec![1, x.data.len() as u8];
                d.extend_from_slice(&x.data);
                d.extend_from_slice(&next.data);
                x.data = d;
                x.lacing = 1;
            }
            out.push(x);
            i += 1;
        }
        file.to_bytes(&out)
    }

    #[test]
    fn tap_digests_are_the_joins_and_the_walks() {
        let (job, _, side) = plain_job();
        let (out, report) = run(&job).unwrap();
        let source = side_file().to_bytes(&side);
        let walked = digest_source(&source[..], &[], &JoinLimits::default()).unwrap();
        for unit in [997, 4096, UNIT] {
            let tap = matroska(source.len(), &TapOptions::default());
            let (tapped, refed, _) = serve(tap, &source, &units(source.len() as u64, unit), 0);
            assert_eq!(refed, 0);
            assert_eq!(tapped, walked);
            for v in compare(&tapped, &side_map(), &report) {
                assert!(v.outcome.is_identical(), "{v:?}");
            }
        }
        // The output itself, fed the same way, gives the report's digests.
        let tap = matroska(out.len(), &TapOptions::default());
        let (tapped, refed, _) = serve(tap, &out, &units(out.len() as u64, UNIT), 0);
        assert_eq!(refed, 0);
        assert_eq!(tapped.tracks.len(), report.tracks.len());
        for (t, r) in tapped.tracks.iter().zip(&report.tracks) {
            assert_eq!((t.number, &t.digest), (r.number, &r.digest));
        }
        // Chosen tracks only.
        let tap = SourceTap::matroska(
            source.len() as u64,
            &[3, 1, 99],
            &JoinLimits::default(),
            &TapOptions::default(),
        )
        .unwrap();
        let (some, _, _) = serve(tap, &source, &units(source.len() as u64, UNIT), 0);
        let numbers: Vec<u64> = some.tracks.iter().map(|t| t.number).collect();
        assert_eq!(numbers, [1, 3]);
    }

    #[test]
    fn a_larger_laced_and_compressed_source_digests_as_the_walk() {
        for sized in [false, true] {
            let source = big_source(sized);
            let walked = digest_source(&source[..], &[], &JoinLimits::default()).unwrap();
            assert!(walked.tracks[1].digest.packets > 5000);
            let tap = matroska(source.len(), &TapOptions::default());
            let (tapped, refed, _) = serve(tap, &source, &units(source.len() as u64, UNIT), 0);
            assert_eq!(refed, 0);
            assert_eq!(tapped, walked);
        }
    }

    /// Units out of order: neighbours swapped and one served well ahead.
    fn shuffled(len: u64, unit: u64) -> Vec<(u64, u64)> {
        let mut u = units(len, unit);
        for pair in u.chunks_mut(2) {
            pair.reverse();
        }
        let far = u.remove(3);
        u.insert(9.min(u.len()), far);
        u
    }

    #[test]
    fn units_out_of_order_are_held_and_a_full_hold_asks_again() {
        let source = big_source(false);
        let walked = digest_source(&source[..], &[], &JoinLimits::default()).unwrap();
        let order = shuffled(source.len() as u64, 4096);
        let tap = matroska(source.len(), &TapOptions::default());
        let (tapped, refed, stats) = serve(tap, &source, &order, 0);
        assert_eq!(tapped, walked);
        assert_eq!(refed, 0);
        assert!(stats.held_peak > 0);
        assert_eq!(stats.dropped, 0);
        // A hold of one unit: what does not fit is dropped and asked for.
        let opts = TapOptions {
            hold_bytes: 4096,
            ..TapOptions::default()
        };
        let tap = matroska(source.len(), &opts);
        let (tapped, refed, stats) = serve(tap, &source, &order, 0);
        assert_eq!(tapped, walked);
        assert!(stats.dropped > 0 && refed > 0, "{stats:?} {refed}");
        assert!(stats.held_peak <= 4096);
    }

    #[test]
    fn a_resumed_tap_reads_its_open_frames_again_and_goes_on() {
        let source = big_source(true);
        let len = source.len() as u64;
        let walked = digest_source(&source[..], &[], &JoinLimits::default()).unwrap();
        let opts = TapOptions {
            checkpoint_every: 16 << 10,
            ..TapOptions::default()
        };
        let order = units(len, 4096);
        for cut in [len / 3, len * 4 / 5] {
            let mut tap = matroska(source.len(), &opts);
            let mut pos = 0;
            for &(a, l) in &order {
                tap.feed(a, &source[a as usize..(a + l) as usize]).unwrap();
                pos = a + l;
                if pos >= cut {
                    break;
                }
            }
            let cp = tap.checkpoint().expect("a checkpoint");
            drop(tap);
            // The checkpoint is checked.
            let mut bad = cp.clone();
            bad[20] ^= 1;
            let e = SourceTap::resume(&bad, len, &JoinLimits::default(), &opts).err();
            assert_eq!(
                e.map(|e| e.reason()),
                Some(tap_reasons::TRANSCODE_TAP_CHECKPOINT_INVALID)
            );
            assert!(SourceTap::resume(&cp, len + 1, &JoinLimits::default(), &opts).is_err());
            // The server goes on from where it stopped; the tap asks for what
            // it needs behind that.
            let tap = SourceTap::resume(&cp, len, &JoinLimits::default(), &opts).unwrap();
            let rest: Vec<_> = order.iter().filter(|(a, _)| *a >= pos).copied().collect();
            let (tapped, refed, _) = serve(tap, &source, &rest, pos);
            assert_eq!(tapped, walked);
            assert!(refed < pos, "{refed} {pos}");
        }
    }

    #[test]
    fn a_tap_finished_short_says_what_it_needs() {
        let source = big_source(true);
        let mut tap = matroska(source.len(), &TapOptions::default());
        tap.feed(0, &source[..source.len() / 2]).unwrap();
        let e = tap.finish().unwrap_err();
        assert_eq!(e.reason(), tap_reasons::TRANSCODE_TAP_SOURCE_INCOMPLETE);
        // Not Matroska: the walk's refusal.
        let mut tap = matroska(4096, &TapOptions::default());
        let _ = tap.feed(0, &[7u8; 4096]);
        let e = tap.finish().unwrap_err();
        assert_eq!(e.reason(), crate::reasons::TRANSCODE_JOIN_NOT_MATROSKA);
    }

    // ------------------------------------------------------------ MP4

    fn mbox(name: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut out = ((8 + payload.len()) as u32).to_be_bytes().to_vec();
        out.extend_from_slice(name);
        out.extend_from_slice(payload);
        out
    }

    /// A full box, version 0, no flags, of 32-bit fields.
    fn full(name: &[u8; 4], fields: &[u32]) -> Vec<u8> {
        let mut p = vec![0u8; 4];
        fields
            .iter()
            .for_each(|f| p.extend_from_slice(&f.to_be_bytes()));
        mbox(name, &p)
    }

    /// A counted table of rows.
    fn rows(name: &[u8; 4], prefix: &[u32], rows: &[Vec<u32>]) -> Vec<u8> {
        let mut f = prefix.to_vec();
        f.push(rows.len() as u32);
        rows.iter().for_each(|r| f.extend_from_slice(r));
        full(name, &f)
    }

    struct MTrack {
        id: u32,
        handler: &'static [u8; 4],
        entry: &'static [u8; 4],
        timescale: u32,
        delta: u32,
        sizes: Vec<u32>,
        ctts: Option<Vec<u32>>,
        sync: Option<Vec<u32>>,
        edit: Option<u32>,
        per_chunk: usize,
    }

    fn mp4_tracks() -> Vec<MTrack> {
        let n = 600;
        vec![
            MTrack {
                id: 1,
                handler: b"vide",
                entry: b"avc1",
                timescale: 24000,
                delta: 1001,
                sizes: (0..n).map(|i| 200 + (i * 7919 % 4800) as u32).collect(),
                // Decode order I P B B ...: B frames shown before P.
                ctts: Some(
                    (0..n)
                        .map(|i| match i % 3 {
                            0 => 1001,
                            1 => 3003,
                            _ => 0,
                        })
                        .collect(),
                ),
                sync: Some((0..n as u32).step_by(24).map(|i| i + 1).collect()),
                edit: Some(1001),
                per_chunk: 12,
            },
            MTrack {
                id: 2,
                handler: b"soun",
                entry: b"mp4a",
                timescale: 48000,
                delta: 1024,
                sizes: vec![371; 940],
                ctts: None,
                sync: None,
                edit: Some(1024),
                per_chunk: 20,
            },
        ]
    }

    fn mp4_trak(t: &MTrack, chunks: &[u64]) -> Vec<u8> {
        let mut entry = vec![0u8; 6];
        entry.extend_from_slice(&1u16.to_be_bytes());
        entry.extend_from_slice(&[0; 70]);
        let mut stsd = vec![0u8; 4];
        stsd.extend_from_slice(&1u32.to_be_bytes());
        stsd.extend(mbox(t.entry, &entry));
        let mut stbl = mbox(b"stsd", &stsd);
        let n = t.sizes.len() as u32;
        stbl.extend(rows(b"stts", &[], &[vec![n, t.delta]]));
        if let Some(c) = &t.ctts {
            stbl.extend(rows(
                b"ctts",
                &[],
                &c.iter().map(|&o| vec![1, o]).collect::<Vec<_>>(),
            ));
        }
        if let Some(s) = &t.sync {
            stbl.extend(rows(
                b"stss",
                &[],
                &s.iter().map(|&i| vec![i]).collect::<Vec<_>>(),
            ));
        }
        stbl.extend(rows(b"stsc", &[], &[vec![1, t.per_chunk as u32, 1]]));
        stbl.extend(rows(
            b"stsz",
            &[0],
            &t.sizes.iter().map(|&s| vec![s]).collect::<Vec<_>>(),
        ));
        stbl.extend(rows(
            b"stco",
            &[],
            &chunks.iter().map(|&c| vec![c as u32]).collect::<Vec<_>>(),
        ));
        let mut hdlr = vec![0u8; 8];
        hdlr.extend_from_slice(t.handler);
        hdlr.extend_from_slice(&[0; 12]);
        hdlr.extend_from_slice(b"synthetic\0");
        let mut mdia = full(b"mdhd", &[0, 0, t.timescale, 0, 0]);
        mdia.extend(mbox(b"hdlr", &hdlr));
        mdia.extend(mbox(b"minf", &mbox(b"stbl", &stbl)));
        let mut tkhd = vec![0u8, 0, 0, 3];
        tkhd.extend_from_slice(&[0; 8]);
        tkhd.extend_from_slice(&t.id.to_be_bytes());
        tkhd.extend_from_slice(&[0; 68]);
        let mut trak = mbox(b"tkhd", &tkhd);
        if let Some(m) = t.edit {
            let dur = 1000 * n * t.delta / t.timescale;
            trak.extend(mbox(
                b"edts",
                &rows(b"elst", &[], &[vec![dur, m, 0x0001_0000]]),
            ));
        }
        trak.extend(mbox(b"mdia", &mdia));
        mbox(b"trak", &trak)
    }

    /// An MP4 of the synthetic tracks, chunks interleaved, the movie box
    /// first or last. Returns the file and its `ftyp` + `moov` bytes.
    fn mp4_file(moov_first: bool) -> (Vec<u8>, Vec<u8>) {
        let tracks = mp4_tracks();
        // Chunk layout within the media: (track, first sample, count).
        let mut layout = vec![];
        let mut next = vec![0usize; tracks.len()];
        while tracks.iter().zip(&next).any(|(t, &n)| n < t.sizes.len()) {
            for (i, t) in tracks.iter().enumerate() {
                if next[i] < t.sizes.len() {
                    let c = t.per_chunk.min(t.sizes.len() - next[i]);
                    layout.push((i, next[i], c));
                    next[i] += c;
                }
            }
        }
        let build = |base: u64| {
            let mut media = vec![];
            let mut chunks = vec![vec![]; tracks.len()];
            for &(i, first, count) in &layout {
                chunks[i].push(base + media.len() as u64);
                for s in first..first + count {
                    media.extend(synth::packet_bytes(
                        u64::from(tracks[i].id),
                        s as u64,
                        tracks[i].sizes[s] as usize,
                    ));
                }
            }
            let mut mvhd = vec![0u8; 4];
            for f in [0u32, 0, 1000, 0, 0x0001_0000] {
                mvhd.extend_from_slice(&f.to_be_bytes());
            }
            mvhd.extend_from_slice(&[0x01, 0x00]);
            mvhd.extend_from_slice(&[0; 10 + 36 + 24]);
            mvhd.extend_from_slice(&3u32.to_be_bytes());
            let mut moov = mbox(b"mvhd", &mvhd);
            for (t, c) in tracks.iter().zip(&chunks) {
                moov.extend(mp4_trak(t, c));
            }
            (mbox(b"moov", &moov), mbox(b"mdat", &media))
        };
        let ftyp = mbox(b"ftyp", b"isom\0\0\0\0isom");
        let (moov, _) = build(0);
        let mut file = ftyp.clone();
        let mut index = ftyp.clone();
        if moov_first {
            let (moov, mdat) = build((ftyp.len() + moov.len() + 8) as u64);
            file.extend(&moov);
            file.extend(mdat);
            index.extend(moov);
        } else {
            let (moov, mdat) = build((ftyp.len() + 8) as u64);
            file.extend(mdat);
            file.extend(&moov);
            index.extend(moov);
        }
        (file, index)
    }

    fn mp4_tap(len: usize, opts: &TapOptions) -> SourceTap {
        SourceTap::mp4(len as u64, &[], &JoinLimits::default(), opts)
    }

    #[test]
    fn an_mp4_tap_digests_as_the_pull_reader_for_any_feed() {
        for moov_first in [true, false] {
            let (file, index) = mp4_file(moov_first);
            let len = file.len() as u64;
            let walked = mp4_walk(&file, &[], &JoinLimits::default()).unwrap();
            assert_eq!(walked.timestamp_scale, 1_000_000);
            assert_eq!(walked.tracks.len(), 2);
            assert_eq!(walked.tracks[0].codec_id, "avc1");
            assert_eq!((walked.tracks[0].kind, walked.tracks[1].kind), (1, 2));
            // The edit list's start is taken off: the first frame shown is
            // at 0, the audio's priming before it.
            assert_eq!(walked.tracks[0].digest.first_timestamp, Some(0));
            assert_eq!(walked.tracks[1].digest.first_timestamp, Some(-21));
            for unit in [997, UNIT] {
                let (tapped, refed, _) = serve(
                    mp4_tap(file.len(), &TapOptions::default()),
                    &file,
                    &units(len, unit),
                    0,
                );
                assert_eq!(tapped, walked);
                // A movie box at the end is reached past the media, which
                // the default hold keeps.
                assert_eq!(refed, 0);
            }
            let (tapped, refed, _) = serve(
                mp4_tap(file.len(), &TapOptions::default()),
                &file,
                &shuffled(len, 4096),
                0,
            );
            assert_eq!((tapped, refed), (walked.clone(), 0));
            // A small hold and the movie box at the end: the media is asked
            // for again; with the index in hand, never.
            let small = TapOptions {
                hold_bytes: 8192,
                ..TapOptions::default()
            };
            let (tapped, refed, _) =
                serve(mp4_tap(file.len(), &small), &file, &units(len, 4096), 0);
            assert_eq!(tapped, walked);
            assert_eq!(refed > 0, !moov_first);
            let tap =
                SourceTap::mp4_with_index(len, index, &[], &JoinLimits::default(), &small).unwrap();
            let (tapped, refed, _) = serve(tap, &file, &units(len, 4096), 0);
            assert_eq!((tapped, refed), (walked, 0));
        }
    }

    #[test]
    fn an_mp4_sources_edges_come_from_its_tables() {
        let (file, _) = mp4_file(false);
        let edges =
            crate::mp4_edges(std::io::Cursor::new(&file), &[1, 2], &JoinLimits::default()).unwrap();
        assert_eq!(edges.timestamp_scale, 1);
        // Video: frames of 1001/24000 s, shown out of decode order, the
        // edit's one frame taken off.
        assert_eq!(edges.first, [(1, 0), (2, -21_333_333)].into());
        assert_eq!(edges.first_key, [(1, 0), (2, -21_333_333)].into());
        assert_eq!(
            edges.last,
            [(1, 25_025_000_000), (2, 20_010_666_667)].into()
        );
        // A track not asked for is left out.
        let one =
            crate::mp4_edges(std::io::Cursor::new(&file), &[2], &JoinLimits::default()).unwrap();
        assert_eq!(one.first.keys().copied().collect::<Vec<_>>(), vec![2]);
        // Not an MP4: nothing is settled.
        let none = crate::mp4_edges(
            std::io::Cursor::new(b"not a movie".to_vec()),
            &[1],
            &JoinLimits::default(),
        )
        .unwrap();
        assert!(none.first.is_empty() && none.last.is_empty());
    }

    #[test]
    fn a_resumed_mp4_tap_reads_its_index_and_open_frames_again() {
        for moov_first in [true, false] {
            let (file, index) = mp4_file(moov_first);
            let len = file.len() as u64;
            let walked = mp4_walk(&file, &[2], &JoinLimits::default()).unwrap();
            let order = units(len, 4096);
            let opts = TapOptions::default();
            let lim = JoinLimits::default();
            for in_hand in [false, true] {
                // With the movie box at the end and not in hand, the
                // checkpoint comes once the index is read.
                let cuts = if in_hand || moov_first {
                    [len / 3, len * 3 / 4]
                } else {
                    [len - 10, len]
                };
                for cut in cuts {
                    let mut tap = if in_hand {
                        SourceTap::mp4_with_index(len, index.clone(), &[2], &lim, &opts).unwrap()
                    } else {
                        SourceTap::mp4(len, &[2], &lim, &opts)
                    };
                    let mut pos = 0;
                    for &(a, l) in &order {
                        tap.feed(a, &file[a as usize..(a + l) as usize]).unwrap();
                        pos = a + l;
                        if pos >= cut {
                            break;
                        }
                    }
                    let cp = tap.checkpoint().expect("a checkpoint");
                    drop(tap);
                    let tap = if in_hand {
                        assert!(SourceTap::resume(&cp, len, &lim, &opts).is_err());
                        let mut other = index.clone();
                        *other.last_mut().unwrap() ^= 1;
                        assert!(
                            SourceTap::resume_mp4_with_index(&cp, len, other, &lim, &opts).is_err()
                        );
                        SourceTap::resume_mp4_with_index(&cp, len, index.clone(), &lim, &opts)
                            .unwrap()
                    } else {
                        SourceTap::resume(&cp, len, &lim, &opts).unwrap()
                    };
                    let rest: Vec<_> = order.iter().filter(|(a, _)| *a >= pos).copied().collect();
                    let (tapped, _, _) = serve(tap, &file, &rest, pos);
                    assert_eq!(tapped, walked);
                }
            }
        }
    }

    #[test]
    fn an_mp4_without_a_movie_box_is_refused_with_mediaprobes_code() {
        let file = mbox(b"free", &[0; 100]);
        let mut tap = mp4_tap(file.len(), &TapOptions::default());
        let e = tap.feed(0, &file).unwrap_err();
        assert_eq!(e.reason(), tap_reasons::TRANSCODE_TAP_MP4_REFUSED);
        assert!(matches!(
            e,
            crate::TapError::Mp4 {
                code: "PACKETS_INDEX_MISSING",
                ..
            }
        ));
        assert_eq!(tap.feed(0, &file).unwrap_err(), e);
    }
}

// ---------------------------------------------------------------- display turn

/// A Projection as FFmpeg's muxer writes it for a display matrix: a
/// ProjectionPoseRoll alone, or a yaw of 180 too for a flipped one.
fn projection(roll: f64, flipped: bool) -> Vec<u8> {
    let mut p = vec![];
    if flipped {
        ebml::put_float(&mut p, id::PROJECTION_POSE_YAW, 180.0);
    }
    ebml::put_float(&mut p, id::PROJECTION_POSE_ROLL, roll);
    let mut out = vec![];
    ebml::put_elem(&mut out, id::PROJECTION, &p);
    out
}

/// A plain job whose segments carry `poses[i]` in their Video.
fn posed_job(poses: [Option<Vec<u8>>; 4], turn: Option<f64>) -> JoinJob<Vec<u8>> {
    let (mut job, _, _) = plain_job();
    for (s, pose) in poses.into_iter().enumerate() {
        let s64 = s as u64;
        let video = SynthTrack {
            video_extra: pose,
            ..SynthTrack::video(1, VIDEO_UID)
        };
        job.segments[s] = segment_file(video).to_bytes(&frames(s64 * GOP..(s64 + 1) * GOP, 0));
    }
    job.video_turn = turn;
    job
}

/// The joined file's video Video payload and the turn the report gives.
fn joined_video(job: &JoinJob<Vec<u8>>) -> (Vec<u8>, Option<f64>, Vec<u8>) {
    let (out, report) = run(job).unwrap();
    let (header, _) = crate::reader::read_all(&out).unwrap();
    let video = header.tracks[0]
        .children
        .iter()
        .find(|(cid, _)| *cid == id::VIDEO)
        .map(|(_, p)| p.clone())
        .unwrap();
    (video, report.tracks[0].turn, out)
}

fn bare_video(extra: &[u8]) -> Vec<u8> {
    let mut v = vec![];
    ebml::put_uint(&mut v, id::PIXEL_WIDTH, 1920);
    ebml::put_uint(&mut v, id::PIXEL_HEIGHT, 1080);
    v.extend_from_slice(extra);
    v
}

#[test]
fn a_planned_turn_is_written_to_segments_that_lost_it() {
    // The source's turn as mediaprobe reads it (counter-clockwise, in
    // [-180, 180)), and the roll FFmpeg writes for it.
    for (turn, roll) in [
        (90.0, 90.0),
        (-180.0, 180.0),
        (-90.0, -90.0),
        (270.0, -90.0),
    ] {
        let (video, reported, _) = joined_video(&posed_job([None, None, None, None], Some(turn)));
        assert_eq!(video, bare_video(&projection(roll, false)), "{turn}");
        assert!(crate::same_turn(reported.unwrap(), turn), "{turn}");
    }
}

#[test]
fn segments_that_kept_the_planned_turn_join_as_they_would_without_a_plan() {
    for (turn, roll) in [(90.0, 90.0), (-180.0, 180.0), (-90.0, -90.0)] {
        let poses = || std::array::from_fn(|_| Some(projection(roll, false)));
        let (_, reported, planned) = joined_video(&posed_job(poses(), Some(turn)));
        let (_, _, unplanned) = joined_video(&posed_job(poses(), None));
        assert_eq!(planned, unplanned, "{turn}");
        assert_eq!(reported, Some(roll));
    }
}

#[test]
fn a_resumed_encode_whose_runs_differ_in_carrying_the_turn_joins_with_it() {
    // The first run's ffmpeg dropped the turn; the resumed run's kept it,
    // and the other way round.
    let p = || Some(projection(90.0, false));
    for poses in [
        [None, None, p(), p()],
        [p(), p(), None, None],
        [None, p(), None, p()],
    ] {
        let (video, reported, _) = joined_video(&posed_job(poses, Some(90.0)));
        assert_eq!(video, bare_video(&projection(90.0, false)));
        assert_eq!(reported, Some(90.0));
    }
    // Without a planned turn the segments must still agree.
    let job = posed_job([None, None, p(), p()], None);
    assert_eq!(refuse(&job), JoinError::SegmentTrackMismatch { segment: 2 });
}

#[test]
fn a_segment_with_another_pose_than_the_planned_turn_fails_the_join() {
    let job = posed_job(
        [None, None, Some(projection(-90.0, false)), None],
        Some(90.0),
    );
    assert_eq!(refuse(&job), JoinError::SegmentTurnMismatch { segment: 2 });
    assert_eq!(
        refuse(&job).reason(),
        crate::reasons::TRANSCODE_JOIN_SEGMENT_TURN_MISMATCH
    );
    // A flip is another pose too.
    let job = posed_job([Some(projection(90.0, true)), None, None, None], Some(90.0));
    assert_eq!(refuse(&job), JoinError::SegmentTurnMismatch { segment: 0 });
}

#[test]
fn without_a_planned_turn_the_segments_pose_is_left_as_it_is() {
    // No turn known and none written: no Projection, as before.
    let (video, reported, _) = joined_video(&posed_job([None, None, None, None], None));
    assert_eq!(video, bare_video(&[]));
    assert_eq!(reported, None);
    // A mirrored source: mediaprobe gives no turn, and the flip ffmpeg
    // wrote stays.
    let flip = || Some(projection(90.0, true));
    let (video, reported, _) = joined_video(&posed_job([flip(), flip(), flip(), flip()], None));
    assert_eq!(video, bare_video(&projection(90.0, true)));
    assert_eq!(reported, None);
}
