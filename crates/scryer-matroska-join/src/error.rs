//! Typed refusals. Callers decide on [`JoinError`]'s variant or its
//! [`JoinError::reason`] code, never on the sentence.

use std::fmt;
use std::io;

/// Stable reason codes, one per [`JoinError`] variant. A released code is
/// never renamed or reused.
pub mod reasons {
    /// Reading an input failed below the container level.
    pub const TRANSCODE_JOIN_INPUT_UNREADABLE: &str = "TRANSCODE_JOIN_INPUT_UNREADABLE";
    /// Writing the output failed.
    pub const TRANSCODE_JOIN_OUTPUT_UNWRITABLE: &str = "TRANSCODE_JOIN_OUTPUT_UNWRITABLE";
    /// An input does not start with an EBML header for a Matroska or WebM document.
    pub const TRANSCODE_JOIN_NOT_MATROSKA: &str = "TRANSCODE_JOIN_NOT_MATROSKA";
    /// An input holds an element that cannot be parsed or overruns its parent.
    pub const TRANSCODE_JOIN_MALFORMED: &str = "TRANSCODE_JOIN_MALFORMED";
    /// An input ends inside an element, or before a packet the job needs.
    pub const TRANSCODE_JOIN_TRUNCATED: &str = "TRANSCODE_JOIN_TRUNCATED";
    /// An element is larger than the join's limit for its kind.
    pub const TRANSCODE_JOIN_ELEMENT_TOO_LARGE: &str = "TRANSCODE_JOIN_ELEMENT_TOO_LARGE";
    /// The job has more inputs or tracks than the join's limits allow, or none.
    pub const TRANSCODE_JOIN_JOB_OUT_OF_BOUNDS: &str = "TRANSCODE_JOIN_JOB_OUT_OF_BOUNDS";
    /// Inputs do not share one timestamp scale.
    pub const TRANSCODE_JOIN_TIMESTAMP_SCALE_MISMATCH: &str =
        "TRANSCODE_JOIN_TIMESTAMP_SCALE_MISMATCH";
    /// A packet timestamp cannot be represented in the output.
    pub const TRANSCODE_JOIN_TIMESTAMP_OUT_OF_RANGE: &str = "TRANSCODE_JOIN_TIMESTAMP_OUT_OF_RANGE";
    /// A block names a track its input's header does not declare.
    pub const TRANSCODE_JOIN_UNKNOWN_TRACK: &str = "TRANSCODE_JOIN_UNKNOWN_TRACK";
    /// A video segment does not hold exactly one video track.
    pub const TRANSCODE_JOIN_SEGMENT_NOT_VIDEO_ONLY: &str = "TRANSCODE_JOIN_SEGMENT_NOT_VIDEO_ONLY";
    /// A video segment's track differs from the first segment's.
    pub const TRANSCODE_JOIN_SEGMENT_TRACK_MISMATCH: &str = "TRANSCODE_JOIN_SEGMENT_TRACK_MISMATCH";
    /// A video segment holds no packets.
    pub const TRANSCODE_JOIN_SEGMENT_EMPTY: &str = "TRANSCODE_JOIN_SEGMENT_EMPTY";
    /// A video segment's first packet is not a key frame.
    pub const TRANSCODE_JOIN_SEGMENT_NOT_KEY_START: &str = "TRANSCODE_JOIN_SEGMENT_NOT_KEY_START";
    /// A video segment repeats or precedes a timestamp already joined.
    pub const TRANSCODE_JOIN_SEGMENT_OVERLAP: &str = "TRANSCODE_JOIN_SEGMENT_OVERLAP";
    /// A video segment starts later than one frame after the previous one ends.
    pub const TRANSCODE_JOIN_SEGMENT_GAP: &str = "TRANSCODE_JOIN_SEGMENT_GAP";
    /// A video segment holds more packets than the join's limit.
    pub const TRANSCODE_JOIN_SEGMENT_TOO_LONG: &str = "TRANSCODE_JOIN_SEGMENT_TOO_LONG";
    /// A side piece's track layout differs from the first piece's.
    pub const TRANSCODE_JOIN_SIDE_LAYOUT_MISMATCH: &str = "TRANSCODE_JOIN_SIDE_LAYOUT_MISMATCH";
    /// A side piece's ledger does not name each of its tracks exactly once.
    pub const TRANSCODE_JOIN_LEDGER_MISMATCH: &str = "TRANSCODE_JOIN_LEDGER_MISMATCH";
    /// A side piece's first kept packet is not the one the ledger names.
    pub const TRANSCODE_JOIN_SIDE_RESUME_MISMATCH: &str = "TRANSCODE_JOIN_SIDE_RESUME_MISMATCH";
    /// A side piece resumes a track on a packet that is not a key packet.
    pub const TRANSCODE_JOIN_SIDE_RESUME_NOT_KEY: &str = "TRANSCODE_JOIN_SIDE_RESUME_NOT_KEY";
    /// A side piece's first kept packet is not after the previous piece's last.
    pub const TRANSCODE_JOIN_SIDE_OVERLAP: &str = "TRANSCODE_JOIN_SIDE_OVERLAP";
    /// A side piece ends before the packets its ledger says to keep.
    pub const TRANSCODE_JOIN_SIDE_PIECE_SHORT: &str = "TRANSCODE_JOIN_SIDE_PIECE_SHORT";
    /// The metadata input holds no attachments before its first cluster,
    /// where the job expects them.
    pub const TRANSCODE_JOIN_METADATA_ATTACHMENTS_MISSING: &str =
        "TRANSCODE_JOIN_METADATA_ATTACHMENTS_MISSING";

    /// Every reason code.
    pub const ALL: &[&str] = &[
        TRANSCODE_JOIN_INPUT_UNREADABLE,
        TRANSCODE_JOIN_OUTPUT_UNWRITABLE,
        TRANSCODE_JOIN_NOT_MATROSKA,
        TRANSCODE_JOIN_MALFORMED,
        TRANSCODE_JOIN_TRUNCATED,
        TRANSCODE_JOIN_ELEMENT_TOO_LARGE,
        TRANSCODE_JOIN_JOB_OUT_OF_BOUNDS,
        TRANSCODE_JOIN_TIMESTAMP_SCALE_MISMATCH,
        TRANSCODE_JOIN_TIMESTAMP_OUT_OF_RANGE,
        TRANSCODE_JOIN_UNKNOWN_TRACK,
        TRANSCODE_JOIN_SEGMENT_NOT_VIDEO_ONLY,
        TRANSCODE_JOIN_SEGMENT_TRACK_MISMATCH,
        TRANSCODE_JOIN_SEGMENT_EMPTY,
        TRANSCODE_JOIN_SEGMENT_NOT_KEY_START,
        TRANSCODE_JOIN_SEGMENT_OVERLAP,
        TRANSCODE_JOIN_SEGMENT_GAP,
        TRANSCODE_JOIN_SEGMENT_TOO_LONG,
        TRANSCODE_JOIN_SIDE_LAYOUT_MISMATCH,
        TRANSCODE_JOIN_LEDGER_MISMATCH,
        TRANSCODE_JOIN_SIDE_RESUME_MISMATCH,
        TRANSCODE_JOIN_SIDE_RESUME_NOT_KEY,
        TRANSCODE_JOIN_SIDE_OVERLAP,
        TRANSCODE_JOIN_SIDE_PIECE_SHORT,
        TRANSCODE_JOIN_METADATA_ATTACHMENTS_MISSING,
    ];
}

/// Which input a refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputRef {
    /// The video segment at this index of [`crate::JoinJob::segments`].
    Segment(usize),
    /// The side piece at this index of [`crate::JoinJob::side`].
    SidePiece(usize),
    /// The source a verification walks.
    Source,
    /// The job's [`crate::JoinJob::metadata`] input.
    Metadata,
    /// The joined file a verification reads back.
    Output,
}

/// What was wrong with a malformed element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Malformation {
    /// An element id or size field is not a valid vint.
    BadVint,
    /// An element claims more bytes than its parent holds.
    OverrunsParent,
    /// An element that must have a known size has an unknown one.
    UnknownSize,
    /// The EBML header's limits or version are outside what the join reads.
    UnsupportedEbml,
    /// A block or block group is too short or lacks its Block.
    BadBlock,
    /// A block appears before its cluster's timestamp.
    MissingClusterTimestamp,
    /// A required header element is missing or holds an invalid value.
    BadHeader,
    /// A second EBML document or Segment starts inside the input.
    SecondDocument,
    /// A laced block's frame sizes do not fit its data.
    BadLacing,
    /// A frame of a compressed track does not decode.
    UndecodableFrame,
}

/// Why a join was refused. A refusal leaves the sink partly written; the
/// caller discards it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum JoinError {
    /// Reading an input failed below the container level.
    InputUnreadable {
        input: InputRef,
        kind: io::ErrorKind,
    },
    /// Writing the output failed.
    OutputUnwritable { kind: io::ErrorKind },
    /// The input is not a Matroska or WebM document.
    NotMatroska { input: InputRef },
    /// An element at byte `at` of the input is malformed.
    Malformed {
        input: InputRef,
        at: u64,
        what: Malformation,
    },
    /// The input ends inside an element (at byte `at`), or before the
    /// packets the job needs from it.
    Truncated { input: InputRef, at: u64 },
    /// An element of `size` bytes passes the join's `limit` for its kind.
    ElementTooLarge {
        input: InputRef,
        at: u64,
        element: u32,
        size: u64,
        limit: u64,
    },
    /// The job is empty or has more inputs or tracks than the limits allow.
    JobOutOfBounds,
    /// The input's timestamp scale differs from the first input's.
    TimestampScaleMismatch {
        input: InputRef,
        scale: u64,
        expected: u64,
    },
    /// A packet timestamp cannot be stored in the output's clusters.
    TimestampOutOfRange { input: InputRef, timestamp: i64 },
    /// A block names a track number the input's header does not declare.
    UnknownTrack { input: InputRef, track: u64 },
    /// The segment does not hold exactly one video track.
    SegmentNotVideoOnly { segment: usize },
    /// The segment's video track differs from the first segment's.
    SegmentTrackMismatch { segment: usize },
    /// The segment holds no packets.
    SegmentEmpty { segment: usize },
    /// The segment's first packet is not a key frame.
    SegmentNotKeyStart { segment: usize },
    /// The segment's earliest timestamp is at or before `previous_last`, or
    /// the segment repeats a timestamp of its own.
    SegmentOverlap {
        segment: usize,
        previous_last: i64,
        first: i64,
    },
    /// The segment starts more than `allowed_step` ticks after the previous
    /// segment's last frame.
    SegmentGap {
        segment: usize,
        previous_last: i64,
        first: i64,
        allowed_step: i64,
    },
    /// The segment holds more packets than the join's limit.
    SegmentTooLong { segment: usize, limit: usize },
    /// The piece's track layout differs from the first side piece's.
    SideLayoutMismatch { piece: usize },
    /// The piece's ledger does not name each of its tracks exactly once.
    LedgerMismatch { piece: usize },
    /// The piece's first kept packet of `track` has timestamp `found`
    /// (`None`: the piece keeps none) where the ledger or the previous piece
    /// says `expected`.
    SideResumeMismatch {
        piece: usize,
        track: u64,
        expected: i64,
        found: Option<i64>,
    },
    /// The piece resumes `track` on a packet that is not a key packet.
    SideResumeNotKey { piece: usize, track: u64 },
    /// The piece's first kept packet of `track` is not after the previous
    /// piece's last kept packet.
    SideOverlap {
        piece: usize,
        track: u64,
        previous_last: i64,
        first: i64,
    },
    /// The piece ends after `kept` packets of `track` where its ledger needs `needed`.
    SidePieceShort {
        piece: usize,
        track: u64,
        kept: u64,
        needed: u64,
    },
    /// The metadata input holds no attachments before its first cluster,
    /// where the job expects them.
    MetadataAttachmentsMissing,
}

impl JoinError {
    /// The stable reason code for this refusal.
    pub fn reason(&self) -> &'static str {
        use reasons::*;
        match self {
            Self::InputUnreadable { .. } => TRANSCODE_JOIN_INPUT_UNREADABLE,
            Self::OutputUnwritable { .. } => TRANSCODE_JOIN_OUTPUT_UNWRITABLE,
            Self::NotMatroska { .. } => TRANSCODE_JOIN_NOT_MATROSKA,
            Self::Malformed { .. } => TRANSCODE_JOIN_MALFORMED,
            Self::Truncated { .. } => TRANSCODE_JOIN_TRUNCATED,
            Self::ElementTooLarge { .. } => TRANSCODE_JOIN_ELEMENT_TOO_LARGE,
            Self::JobOutOfBounds => TRANSCODE_JOIN_JOB_OUT_OF_BOUNDS,
            Self::TimestampScaleMismatch { .. } => TRANSCODE_JOIN_TIMESTAMP_SCALE_MISMATCH,
            Self::TimestampOutOfRange { .. } => TRANSCODE_JOIN_TIMESTAMP_OUT_OF_RANGE,
            Self::UnknownTrack { .. } => TRANSCODE_JOIN_UNKNOWN_TRACK,
            Self::SegmentNotVideoOnly { .. } => TRANSCODE_JOIN_SEGMENT_NOT_VIDEO_ONLY,
            Self::SegmentTrackMismatch { .. } => TRANSCODE_JOIN_SEGMENT_TRACK_MISMATCH,
            Self::SegmentEmpty { .. } => TRANSCODE_JOIN_SEGMENT_EMPTY,
            Self::SegmentNotKeyStart { .. } => TRANSCODE_JOIN_SEGMENT_NOT_KEY_START,
            Self::SegmentOverlap { .. } => TRANSCODE_JOIN_SEGMENT_OVERLAP,
            Self::SegmentGap { .. } => TRANSCODE_JOIN_SEGMENT_GAP,
            Self::SegmentTooLong { .. } => TRANSCODE_JOIN_SEGMENT_TOO_LONG,
            Self::SideLayoutMismatch { .. } => TRANSCODE_JOIN_SIDE_LAYOUT_MISMATCH,
            Self::LedgerMismatch { .. } => TRANSCODE_JOIN_LEDGER_MISMATCH,
            Self::SideResumeMismatch { .. } => TRANSCODE_JOIN_SIDE_RESUME_MISMATCH,
            Self::SideResumeNotKey { .. } => TRANSCODE_JOIN_SIDE_RESUME_NOT_KEY,
            Self::SideOverlap { .. } => TRANSCODE_JOIN_SIDE_OVERLAP,
            Self::SidePieceShort { .. } => TRANSCODE_JOIN_SIDE_PIECE_SHORT,
            Self::MetadataAttachmentsMissing => TRANSCODE_JOIN_METADATA_ATTACHMENTS_MISSING,
        }
    }
}

impl fmt::Display for InputRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Segment(i) => write!(f, "video segment {i}"),
            Self::SidePiece(i) => write!(f, "side piece {i}"),
            Self::Source => write!(f, "the source"),
            Self::Metadata => write!(f, "the metadata input"),
            Self::Output => write!(f, "the joined file"),
        }
    }
}

impl fmt::Display for JoinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputUnreadable { input, kind } => write!(f, "{input} could not be read: {kind}"),
            Self::OutputUnwritable { kind } => {
                write!(f, "the joined file could not be written: {kind}")
            }
            Self::NotMatroska { input } => write!(f, "{input} is not a Matroska file"),
            Self::Malformed { input, at, what } => {
                write!(f, "{input} is malformed at byte {at}: {what:?}")
            }
            Self::Truncated { input, at } => write!(f, "{input} ends early, at byte {at}"),
            Self::ElementTooLarge {
                input,
                at,
                element,
                size,
                limit,
            } => write!(
                f,
                "{input} has an element {element:#x} of {size} bytes at byte {at}, over the limit of {limit}"
            ),
            Self::JobOutOfBounds => write!(f, "the join job is empty or exceeds the join's limits"),
            Self::TimestampScaleMismatch {
                input,
                scale,
                expected,
            } => {
                write!(
                    f,
                    "{input} has timestamp scale {scale}, the join uses {expected}"
                )
            }
            Self::TimestampOutOfRange { input, timestamp } => {
                write!(
                    f,
                    "{input} has a timestamp the output cannot hold: {timestamp}"
                )
            }
            Self::UnknownTrack { input, track } => {
                write!(f, "{input} has a block for undeclared track {track}")
            }
            Self::SegmentNotVideoOnly { segment } => {
                write!(
                    f,
                    "video segment {segment} does not hold exactly one video track"
                )
            }
            Self::SegmentTrackMismatch { segment } => {
                write!(
                    f,
                    "video segment {segment} has a different video track from the first segment"
                )
            }
            Self::SegmentEmpty { segment } => write!(f, "video segment {segment} holds no frames"),
            Self::SegmentNotKeyStart { segment } => {
                write!(f, "video segment {segment} does not start with a key frame")
            }
            Self::SegmentOverlap {
                segment,
                previous_last,
                first,
            } => write!(
                f,
                "video segment {segment} starts at {first}, not after the frame at {previous_last}"
            ),
            Self::SegmentGap {
                segment,
                previous_last,
                first,
                allowed_step,
            } => write!(
                f,
                "video segment {segment} starts at {first}, more than {allowed_step} after the frame at {previous_last}"
            ),
            Self::SegmentTooLong { segment, limit } => {
                write!(f, "video segment {segment} holds more than {limit} frames")
            }
            Self::SideLayoutMismatch { piece } => {
                write!(
                    f,
                    "side piece {piece} has a different track layout from the first piece"
                )
            }
            Self::LedgerMismatch { piece } => {
                write!(
                    f,
                    "the ledger for side piece {piece} does not match its tracks"
                )
            }
            Self::SideResumeMismatch {
                piece,
                track,
                expected,
                found,
            } => write!(
                f,
                "side piece {piece} resumes track {track} at {found:?}, expected {expected}"
            ),
            Self::SideResumeNotKey { piece, track } => {
                write!(
                    f,
                    "side piece {piece} resumes track {track} on a non-key packet"
                )
            }
            Self::SideOverlap {
                piece,
                track,
                previous_last,
                first,
            } => write!(
                f,
                "side piece {piece} resumes track {track} at {first}, not after {previous_last}"
            ),
            Self::SidePieceShort {
                piece,
                track,
                kept,
                needed,
            } => write!(
                f,
                "side piece {piece} ends after {kept} packets of track {track}, the ledger needs {needed}"
            ),
            Self::MetadataAttachmentsMissing => write!(
                f,
                "the metadata input has no attachments before its first cluster"
            ),
        }
    }
}

impl std::error::Error for JoinError {}

#[cfg(test)]
mod tests {
    use super::reasons;
    use std::collections::HashSet;

    #[test]
    fn reason_codes_are_distinct_and_area_prefixed() {
        let mut seen = HashSet::new();
        for code in reasons::ALL {
            assert!(code.starts_with("TRANSCODE_JOIN_"), "{code}");
            assert!(
                code.chars().all(|c| c.is_ascii_uppercase() || c == '_'),
                "{code}"
            );
            assert!(seen.insert(*code), "duplicate {code}");
        }
    }
}
