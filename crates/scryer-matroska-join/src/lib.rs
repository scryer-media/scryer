//! Container-level Matroska join for transcodes.
//!
//! An encode produces two things: the video as a run of closed Matroska
//! segments (each one video track, cut on key frames, with absolute source
//! timestamps), and one Matroska side stream with every other kept track.
//! A run that is killed and resumed leaves the side stream in several
//! pieces that continue each other. [`join`] assembles one Matroska file
//! from them: the segments' video packets in order plus the side tracks,
//! interleaved by timestamp, with track entries, cues, a seek head and the
//! duration written. It never decodes or encodes anything.
//!
//! # Inputs and memory
//!
//! Inputs are read as streams through [`InputSource`]. The join holds the
//! header elements of the first segment and the first side piece (each
//! element bounded by [`JoinLimits::max_header_element_bytes`]), one staged
//! block per open input (bounded by [`JoinLimits::max_block_bytes`]), the
//! current segment's frame timestamps (bounded by
//! [`JoinLimits::max_frames_per_segment`]) and one cue entry per video key
//! frame that starts a cluster (bounded by [`JoinLimits::max_cue_points`]).
//! One segment and every side piece are open at a time. No buffer is sized
//! by a length read from an input: element payloads grow only as their
//! bytes arrive. Parsing is iterative; nothing recurses on input structure.
//!
//! # Output
//!
//! The output is written front to back to a `Write + Seek` sink: the EBML
//! header, then the Segment with a reserved SeekHead, Info, Tracks and
//! Chapters, the clusters, then Cues, Tags and Attachments. Afterwards the
//! join seeks back to fill in the Segment and cluster sizes, the Duration
//! and the SeekHead. A cluster starts at each video key frame, and also
//! when it would pass 5 MiB, 5 s, or the 16-bit relative timestamp range.
//! Each cluster started by a video key frame gets a cue point.
//!
//! # Timestamps
//!
//! The output's TimestampScale is the inputs' own; inputs whose scales
//! differ are refused, so a packet's absolute timestamp (cluster timestamp
//! plus relative timestamp, an integer count of ticks) is carried
//! unchanged. Nothing is converted, so nothing rounds, and segment
//! boundaries cannot drift: every packet's output tick count equals its
//! input tick count. Packet bytes, key flags, lacing, BlockDuration,
//! ReferenceBlock, DiscardPadding and BlockAdditions are copied as read.
//! Packets before zero (Opus pre-skip shows its first packet a few ms
//! early) are stored with a negative relative timestamp in a cluster at 0;
//! below -32768 ticks they are refused.
//!
//! # Video segments
//!
//! Each segment must hold exactly one video track whose entry (everything
//! but its number and uid) matches the first segment's, must start with a
//! key frame, must not repeat a timestamp, and must start after the
//! previous segment's last frame by at most one frame: `ceil(DefaultDuration)
//! + 1` ticks, or, without a DefaultDuration, the previous segment's largest
//! frame step.
//!
//! # Side pieces and the ledger
//!
//! Every side piece has the same tracks as the first. For each track, the
//! piece's [`TrackContinuation`] says how many of its blocks to drop at the
//! head (a resumed encoder's pre-roll, or overlap a copied stream repeats)
//! and how many to keep after that. Blocks are counted per track in the
//! piece's order. The join checks, per track:
//!
//! - the first kept block carries `resume_timestamp` when one is given;
//! - after an earlier piece kept blocks of the track, the first kept block
//!   is a key block and is later than the last one joined;
//! - when an earlier piece read the block after its kept ones (the first
//!   one it dropped), the next piece that keeps blocks starts exactly at
//!   that block's timestamp;
//! - a piece holds every block its ledger keeps. A piece cut mid-element
//!   (a killed run) is accepted once every track has reached a finite
//!   `keep_packets`.
//!
//! Re-encoded AAC that restarts from its start is a piece that keeps none
//! of the track (`keep_packets: Some(0)`) followed by a piece that keeps it
//! from its first block.
//!
//! Blocks of one track from different pieces are never reordered: a piece's
//! block is joined only when no earlier piece may still deliver a block of
//! that track. Across tracks and pieces, blocks interleave by timestamp.
//!
//! # What is carried
//!
//! - Every TrackEntry child as read (codec id and private data, name,
//!   language, default and forced flags, CodecDelay, SeekPreRoll,
//!   DefaultDuration, video colour and HDR metadata, audio settings,
//!   ContentEncodings, BlockAdditionMapping), with TrackNumber renumbered
//!   (video 1, side tracks after it in their order) and TrackUID kept unless
//!   it is missing, zero or repeated.
//! - Title, Chapters and Attachments, from the first side piece (or the
//!   first segment when there is no side stream, or the side piece has
//!   none). Attachment data is streamed, not held.
//! - Tags from the first segment and first side piece, with track targets
//!   moved to the output uids; per-run statistics on track tags (DURATION,
//!   BPS, NUMBER_OF_FRAMES, NUMBER_OF_BYTES, `_STATISTICS_*`) are dropped
//!   and a DURATION tag measured from the joined packets is written for each
//!   track.
//!
//! # What is not carried
//!
//! - Header elements of later segments and pieces (they must describe the
//!   same tracks; their chapters, tags and attachments are ignored), and
//!   Chapters, Tags or Attachments that appear only after the first cluster.
//! - SegmentUID, linking elements, DateUTC and CRC-32 elements; the output
//!   gets a fresh MuxingApp and WritingApp.
//! - The inputs' Cues and SeekHead (rebuilt).
//! - Without video segments and without a video track in the side stream,
//!   no Cues are written.
//! - EBML Void and CRC-32 inside track entries and block groups.
//!
//! Refusals are [`JoinError`] variants with a stable
//! [`JoinError::reason`] code. A refusal can come after part of the output
//! is written; the caller discards the sink's contents. The join never
//! creates, moves or deletes files.

mod ebml;
mod error;
mod job;
mod join;
mod reader;
mod tags;

#[cfg(any(test, feature = "test-support"))]
pub mod synth;

#[cfg(test)]
mod tests;

pub use error::{InputRef, JoinError, Malformation, reasons};
pub use job::{InputSource, JoinJob, JoinLimits, SidePiece, TrackContinuation};
pub use join::{JoinReport, TrackReport, WRITING_APP, join};
