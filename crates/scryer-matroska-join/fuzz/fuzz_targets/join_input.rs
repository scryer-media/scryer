#![no_main]

//! Feeds arbitrary bytes to the join as a video segment or as a side piece,
//! or to the source walk and the packet locator as a source, or as the
//! frames of a zlib-compressed track of a well-formed source. Each must
//! refuse or finish; none may panic, hang or allocate past its limits.

use std::io::Cursor;

use libfuzzer_sys::fuzz_target;
use scryer_matroska_join::synth::{SynthFile, SynthPacket, SynthTrack};
use scryer_matroska_join::{
    JoinJob, JoinLimits, SidePiece, digest_source, join, locate_difference,
};

/// ContentEncodings: one ContentEncoding, ContentCompression with
/// ContentCompAlgo 0 (zlib).
const ZLIB: [u8; 10] = [0x62, 0x40, 0x87, 0x50, 0x34, 0x84, 0x42, 0x54, 0x81, 0x00];

/// A file whose one subtitle track is zlib-compressed and whose frames are
/// the input's pieces, each led by a 16-bit little-endian length.
fn zlib_source(mut input: &[u8]) -> Vec<u8> {
    let mut track = SynthTrack::subtitles(1, 1);
    track.content_encodings = Some(ZLIB.to_vec());
    let file = SynthFile {
        scale: 1_000_000,
        tracks: vec![track],
        ..SynthFile::default()
    };
    let mut packets = vec![];
    while input.len() >= 2 && packets.len() < 64 {
        let n = usize::from(u16::from_le_bytes([input[0], input[1]])).min(input.len() - 2);
        let ts = packets.len() as i64 * 10;
        packets.push(SynthPacket::simple(1, ts, true, input[2..2 + n].to_vec()));
        input = &input[2 + n..];
    }
    file.to_bytes(&packets)
}

fn walk_and_locate(input: &[u8], limits: &JoinLimits) {
    let Ok(walk) = digest_source(input, &[], limits) else {
        return;
    };
    // Read the first track's packets again, as the locator does.
    if let Some(t) = walk.tracks.first() {
        let end = t.digest.packets.min(256);
        let r = locate_difference(input, t.number, input, t.number, &[0..end], limits);
        // A file never differs from itself.
        assert!(!matches!(r, Ok(Some(_))), "{r:?}");
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, input)) = data.split_first() else {
        return;
    };
    let limits = JoinLimits::default();
    match mode & 3 {
        0 => {
            let job = JoinJob {
                segments: vec![input],
                side: vec![],
                metadata: None,
                video_turn: None,
                limits,
            };
            let _ = join(&job, Cursor::new(Vec::new()));
        }
        1 => {
            let job = JoinJob {
                segments: vec![],
                side: vec![SidePiece {
                    source: input,
                    tracks: vec![],
                }],
                metadata: None,
                video_turn: None,
                limits,
            };
            let _ = join(&job, Cursor::new(Vec::new()));
        }
        2 => walk_and_locate(input, &limits),
        _ => {
            // A low bound keeps an inflating frame cheap to refuse.
            let limits = JoinLimits {
                max_block_bytes: 1 << 20,
                ..limits
            };
            walk_and_locate(&zlib_source(input), &limits);
        }
    }
});
