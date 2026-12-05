#![no_main]

//! Feeds arbitrary bytes to the join as a video segment or as a side piece.
//! The join must refuse or finish; it must never panic, hang or allocate
//! past its limits.

use std::io::Cursor;

use libfuzzer_sys::fuzz_target;
use scryer_matroska_join::{JoinJob, JoinLimits, SidePiece, join};

fuzz_target!(|data: &[u8]| {
    let Some((&mode, input)) = data.split_first() else {
        return;
    };
    let limits = JoinLimits::default();
    let job = if mode & 1 == 0 {
        JoinJob {
            segments: vec![input],
            side: vec![],
            limits,
        }
    } else {
        JoinJob {
            segments: vec![],
            side: vec![SidePiece {
                source: input,
                tracks: vec![],
            }],
            limits,
        }
    };
    let _ = join(&job, Cursor::new(Vec::new()));
});
