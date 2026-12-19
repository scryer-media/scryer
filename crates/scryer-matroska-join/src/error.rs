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
    /// A video segment's track states another display turn than the job's.
    pub const TRANSCODE_JOIN_SEGMENT_TURN_MISMATCH: &str = "TRANSCODE_JOIN_SEGMENT_TURN_MISMATCH";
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
    /// An append plan is empty, out of bounds or contradicts itself.
    pub const TRANSCODE_JOIN_APPEND_PLAN_INVALID: &str = "TRANSCODE_JOIN_APPEND_PLAN_INVALID";
    /// A play item's piece lacks a mapped track or carries a different stream for it.
    pub const TRANSCODE_JOIN_APPEND_TRACK_MISMATCH: &str = "TRANSCODE_JOIN_APPEND_TRACK_MISMATCH";
    /// A track's gap or overlap at a seam between two play items is past its tolerance.
    pub const TRANSCODE_JOIN_APPEND_SEAM_CHECK_FAILED: &str =
        "TRANSCODE_JOIN_APPEND_SEAM_CHECK_FAILED";
    /// A video track ends further than one frame from the title's duration,
    /// or an audio track stops further short of it than the tolerance.
    pub const TRANSCODE_JOIN_APPEND_DURATION_MISMATCH: &str =
        "TRANSCODE_JOIN_APPEND_DURATION_MISMATCH";
    /// A video or audio track has no frame in a play item, or frames
    /// missing between two it kept.
    pub const TRANSCODE_JOIN_APPEND_FRAMES_MISSING: &str = "TRANSCODE_JOIN_APPEND_FRAMES_MISSING";
    /// An audio track's timestamps go backwards on the appended timeline.
    pub const TRANSCODE_JOIN_APPEND_NOT_MONOTONIC: &str = "TRANSCODE_JOIN_APPEND_NOT_MONOTONIC";
    /// The progress record belongs to another plan or cannot be read as one.
    pub const TRANSCODE_JOIN_APPEND_RECORD_MISMATCH: &str = "TRANSCODE_JOIN_APPEND_RECORD_MISMATCH";
    /// Reading or writing the progress record failed.
    pub const TRANSCODE_JOIN_APPEND_RECORD_IO: &str = "TRANSCODE_JOIN_APPEND_RECORD_IO";
    /// The output is shorter than the progress record says was appended.
    pub const TRANSCODE_JOIN_APPEND_OUTPUT_SHORT: &str = "TRANSCODE_JOIN_APPEND_OUTPUT_SHORT";
    /// The append was finished before every play item was appended.
    pub const TRANSCODE_JOIN_APPEND_INCOMPLETE: &str = "TRANSCODE_JOIN_APPEND_INCOMPLETE";
    /// A Dolby Vision base layer and enhancement layer do not pair one to
    /// one inside an item's kept window, or a layer's track is missing or
    /// changes between items.
    pub const TRANSCODE_JOIN_APPEND_DV_LAYER_MISMATCH: &str =
        "TRANSCODE_JOIN_APPEND_DV_LAYER_MISMATCH";
    /// A Dolby Vision layer's NAL units, configuration or access unit
    /// cannot be merged as read.
    pub const TRANSCODE_JOIN_APPEND_DV_LAYER_MALFORMED: &str =
        "TRANSCODE_JOIN_APPEND_DV_LAYER_MALFORMED";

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
        TRANSCODE_JOIN_SEGMENT_TURN_MISMATCH,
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
        TRANSCODE_JOIN_APPEND_PLAN_INVALID,
        TRANSCODE_JOIN_APPEND_TRACK_MISMATCH,
        TRANSCODE_JOIN_APPEND_SEAM_CHECK_FAILED,
        TRANSCODE_JOIN_APPEND_DURATION_MISMATCH,
        TRANSCODE_JOIN_APPEND_FRAMES_MISSING,
        TRANSCODE_JOIN_APPEND_NOT_MONOTONIC,
        TRANSCODE_JOIN_APPEND_RECORD_MISMATCH,
        TRANSCODE_JOIN_APPEND_RECORD_IO,
        TRANSCODE_JOIN_APPEND_OUTPUT_SHORT,
        TRANSCODE_JOIN_APPEND_INCOMPLETE,
        TRANSCODE_JOIN_APPEND_DV_LAYER_MISMATCH,
        TRANSCODE_JOIN_APPEND_DV_LAYER_MALFORMED,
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
    /// The piece of the play item at this index of [`crate::AppendPlan::items`].
    PlayItem(usize),
}

/// What is wrong with an [`crate::AppendPlan`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanFault {
    /// The plan has no play items, or more than the appender takes.
    ItemCount,
    /// The plan has no output tracks, or more than the limits allow.
    TrackCount,
    /// The play item's out-time is not after its in-time.
    EmptyWindow { item: usize },
    /// The play item maps a different number of tracks from the plan's
    /// output tracks, or maps one piece track twice.
    TrackMap { item: usize },
    /// No play item carries the output track.
    TrackNotCarried { track: usize },
    /// The output track's language is empty, too long or not printable ASCII.
    Language { track: usize },
    /// The output track's CodecPrivate is longer than the appender writes.
    CodecPrivate { track: usize },
    /// The forced subtitle names no output track, or one that is not a
    /// subtitle track.
    ForcedTrack,
    /// The chapter is not after the one before it, or not before the
    /// title's end; or there are more chapters than the appender takes.
    Chapter { index: usize },
    /// The title's timeline does not fit the output's timestamps.
    TimelineTooLong,
    /// The Dolby Vision layers name no output track.
    DolbyVisionTrack,
    /// The Dolby Vision layers name no enhancement layer track for the play
    /// item (there is not one per item), or name one the item also maps to
    /// an output track.
    DolbyVisionLayerMap { item: usize },
}

/// How a play item's Dolby Vision layers fail to pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DvLayerMismatch {
    /// The base layer or the enhancement layer track is not HEVC video.
    NotHevc,
    /// The enhancement layer track is missing from the piece, or differs
    /// from the first item's.
    EnhancementTrack(TrackMismatch),
    /// A kept base layer block has no enhancement layer block at its
    /// timestamp.
    MissingEnhancement,
    /// An enhancement layer block inside the kept window has no base layer
    /// block at its timestamp.
    MissingBase,
    /// More blocks of one layer wait for the other than the appender holds.
    PairingWindow,
}

/// What is wrong with a Dolby Vision layer as read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DvLayerMalformation {
    /// A layer's CodecPrivate is not an HEVC configuration record with a
    /// NAL length size of 1, 2 or 4 bytes.
    CodecPrivate,
    /// The base layer lacks the pixel size or frame duration the Dolby
    /// Vision level is computed from, or they pass every level.
    BaseLayerFormat,
    /// A layer's block is laced.
    Lacing,
    /// A NAL unit's length prefix is cut short, shorter than a NAL unit
    /// header or overruns the block.
    NalLength,
    /// The enhancement layer's access unit carries no RPU.
    NoRpu,
    /// The enhancement layer's access unit carries more than one RPU.
    MultipleRpus,
    /// A merged NAL unit is too long for the output's NAL length size.
    LengthOverflow,
}

/// How a play item's piece differs from the first item's for one output track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackMismatch {
    /// The piece has no track with the mapped number.
    Missing,
    /// Matroska TrackType differs.
    Kind,
    CodecId,
    CodecPrivate,
    /// The Video or Audio settings (dimensions, colour, sampling rate,
    /// channels) differ.
    Format,
}

/// Why a progress record cannot be resumed from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordFault {
    /// The record was written for a different plan.
    OtherPlan,
    /// An entry of the record that passed its checksum cannot be decoded,
    /// or the entries do not follow each other.
    Unreadable,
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
    /// The segment's video track states a pose other than the job's
    /// [`crate::JoinJob::video_turn`].
    SegmentTurnMismatch { segment: usize },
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
    /// The piece's first kept packet of `track` is before the previous
    /// piece's last kept packet, or is at the time of a key packet the
    /// previous pieces already hold.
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
    /// The append plan is invalid.
    AppendPlanInvalid { fault: PlanFault },
    /// Play item `item`'s piece differs from the first item's for output
    /// track number `track`.
    AppendTrackMismatch {
        item: usize,
        track: u64,
        what: TrackMismatch,
    },
    /// At the seam before play item `seam`, output track number `track`
    /// starts `gap_ns` after the end of the item before (negative: overlaps
    /// it), outside `-allowed_overlap_ns ..= allowed_gap_ns`.
    AppendSeamCheckFailed {
        seam: usize,
        track: u64,
        gap_ns: i64,
        allowed_overlap_ns: i64,
        allowed_gap_ns: i64,
    },
    /// Track `track` ends at `found_ns` where the title runs
    /// `expected_ns`: a video track more than `allowed_ns` either way, an
    /// audio track more than `allowed_ns` short.
    AppendDurationMismatch {
        track: u64,
        expected_ns: i64,
        found_ns: i64,
        allowed_ns: i64,
    },
    /// In play item `item`, output track number `track` (video or audio)
    /// has no frame where one was due by `expected_ns` on the title. The
    /// next frame starts at `found_ns`, more than `allowed_ns` after the
    /// frame before it; `None`: the item has no frame of the track at all.
    AppendFramesMissing {
        item: usize,
        track: u64,
        expected_ns: i64,
        found_ns: Option<i64>,
        allowed_ns: i64,
    },
    /// In play item `item`, audio track `track` has a packet at
    /// `timestamp` ticks after one at `previous`.
    AppendNotMonotonic {
        item: usize,
        track: u64,
        previous: i64,
        timestamp: i64,
    },
    /// The progress record cannot be resumed from.
    AppendRecordMismatch { fault: RecordFault },
    /// Reading or writing the progress record failed.
    AppendRecordIo { kind: io::ErrorKind },
    /// The output holds `found` bytes where the record says `recorded`
    /// were appended.
    AppendOutputShort { recorded: u64, found: u64 },
    /// Finished with play item `next_item` not yet appended.
    AppendIncomplete { next_item: usize },
    /// Play item `item`'s Dolby Vision layers do not pair. `timestamp` is
    /// the block's, in the piece's own ticks, when a block is at fault.
    AppendDvLayerMismatch {
        item: usize,
        timestamp: Option<i64>,
        what: DvLayerMismatch,
    },
    /// Play item `item`'s Dolby Vision layers cannot be merged. `timestamp`
    /// is the access unit's, in the piece's own ticks, when one is at fault.
    AppendDvLayerMalformed {
        item: usize,
        timestamp: Option<i64>,
        what: DvLayerMalformation,
    },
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
            Self::SegmentTurnMismatch { .. } => TRANSCODE_JOIN_SEGMENT_TURN_MISMATCH,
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
            Self::AppendPlanInvalid { .. } => TRANSCODE_JOIN_APPEND_PLAN_INVALID,
            Self::AppendTrackMismatch { .. } => TRANSCODE_JOIN_APPEND_TRACK_MISMATCH,
            Self::AppendSeamCheckFailed { .. } => TRANSCODE_JOIN_APPEND_SEAM_CHECK_FAILED,
            Self::AppendDurationMismatch { .. } => TRANSCODE_JOIN_APPEND_DURATION_MISMATCH,
            Self::AppendFramesMissing { .. } => TRANSCODE_JOIN_APPEND_FRAMES_MISSING,
            Self::AppendNotMonotonic { .. } => TRANSCODE_JOIN_APPEND_NOT_MONOTONIC,
            Self::AppendRecordMismatch { .. } => TRANSCODE_JOIN_APPEND_RECORD_MISMATCH,
            Self::AppendRecordIo { .. } => TRANSCODE_JOIN_APPEND_RECORD_IO,
            Self::AppendOutputShort { .. } => TRANSCODE_JOIN_APPEND_OUTPUT_SHORT,
            Self::AppendIncomplete { .. } => TRANSCODE_JOIN_APPEND_INCOMPLETE,
            Self::AppendDvLayerMismatch { .. } => TRANSCODE_JOIN_APPEND_DV_LAYER_MISMATCH,
            Self::AppendDvLayerMalformed { .. } => TRANSCODE_JOIN_APPEND_DV_LAYER_MALFORMED,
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
            Self::PlayItem(i) => write!(f, "play item {i}"),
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
            Self::SegmentTurnMismatch { segment } => {
                write!(
                    f,
                    "video segment {segment} states another display turn than the source's"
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
            Self::AppendPlanInvalid { fault } => write!(f, "the append plan is invalid: {fault:?}"),
            Self::AppendTrackMismatch { item, track, what } => write!(
                f,
                "play item {item} differs from the first item for output track {track}: {what:?}"
            ),
            Self::AppendSeamCheckFailed {
                seam,
                track,
                gap_ns,
                allowed_overlap_ns,
                allowed_gap_ns,
            } => write!(
                f,
                "output track {track} has a gap of {gap_ns} ns at the seam before play item {seam}, \
                 outside -{allowed_overlap_ns} to {allowed_gap_ns} ns"
            ),
            Self::AppendDurationMismatch {
                track,
                expected_ns,
                found_ns,
                allowed_ns,
            } => write!(
                f,
                "track {track} ends at {found_ns} ns, the title runs {expected_ns} ns \
                 (allowed difference {allowed_ns} ns)"
            ),
            Self::AppendFramesMissing {
                item,
                track,
                expected_ns,
                found_ns: Some(found_ns),
                allowed_ns,
            } => write!(
                f,
                "play item {item} is missing frames of track {track}: one was due by \
                 {expected_ns} ns, the next starts at {found_ns} ns (allowed step {allowed_ns} ns)"
            ),
            Self::AppendFramesMissing {
                item,
                track,
                expected_ns,
                found_ns: None,
                ..
            } => write!(
                f,
                "play item {item} has no frame of track {track}; one was due from {expected_ns} ns"
            ),
            Self::AppendNotMonotonic {
                item,
                track,
                previous,
                timestamp,
            } => write!(
                f,
                "play item {item} puts a packet of track {track} at {timestamp} after one at {previous}"
            ),
            Self::AppendRecordMismatch { fault } => {
                write!(
                    f,
                    "the append progress record cannot be resumed from: {fault:?}"
                )
            }
            Self::AppendRecordIo { kind } => {
                write!(f, "the append progress record could not be used: {kind}")
            }
            Self::AppendOutputShort { recorded, found } => write!(
                f,
                "the appended file holds {found} bytes, the progress record says {recorded}"
            ),
            Self::AppendIncomplete { next_item } => {
                write!(f, "the append was finished before play item {next_item}")
            }
            Self::AppendDvLayerMismatch {
                item,
                timestamp,
                what,
            } => write!(
                f,
                "play item {item}'s Dolby Vision layers do not pair at {timestamp:?}: {what:?}"
            ),
            Self::AppendDvLayerMalformed {
                item,
                timestamp,
                what,
            } => write!(
                f,
                "play item {item}'s Dolby Vision layers cannot be merged at {timestamp:?}: {what:?}"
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
