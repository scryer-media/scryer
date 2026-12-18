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
//! [`Appender`] (and [`append_all`]) joins a disc title instead: one
//! Matroska piece per play item, each copied from its clip with the clip's
//! own timestamps, trimmed to the item's in and out times and rebased onto
//! one timeline that starts at zero. It checks every seam, writes the
//! title's flags, chapters, cues and tags once, and records its progress so
//! a restart continues after the last appended item. The module
//! documentation of `append` states the trim rules and tolerances. The only
//! bytes it removes are its own: on resume it shortens its output and its
//! progress record back to the last recorded item.
//!
//! # Inputs and memory
//!
//! Inputs are read as streams through [`InputSource`]. The join holds the
//! header elements of the first segment and the first side piece (each
//! element bounded by [`JoinLimits::max_header_element_bytes`]), one staged
//! block per open input (bounded by [`JoinLimits::max_block_bytes`]), the
//! current segment's frame timestamps (bounded by
//! [`JoinLimits::max_frames_per_segment`]) and one cue entry per video key
//! frame and per subtitle block (bounded by [`JoinLimits::max_cue_points`]).
//! One segment is open at a time. A side piece is opened when it first
//! supplies the next packet of a track and released when its last track
//! ends, so at most one side piece per side track is open; a ledger that
//! would need more is refused. An open input keeps only its Tracks of its
//! header. No buffer is sized
//! by a length read from an input: element payloads grow only as their
//! bytes arrive. Parsing is iterative; nothing recurses on input structure.
//!
//! # Output
//!
//! The output is written front to back to a `Write + Seek` sink: the EBML
//! header, then the Segment with a reserved SeekHead, Info, Tracks,
//! Chapters and Attachments, the clusters, then Cues and Tags. Afterwards
//! the join seeks back to fill in the Segment and cluster sizes, the
//! Duration and the SeekHead. A cluster starts at each video key frame, and
//! also when it would pass 5 MiB, 5 s, or the 16-bit relative timestamp
//! range. Every video key frame (each one starts its cluster) and every
//! subtitle block gets a cue entry, the subtitle ones with a CueDuration;
//! entries at the same time share a CuePoint. The [reference
//! audit](#reference-audit) below sets each of these choices against
//! FFmpeg's muxer and mkvmerge.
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
//! previous segment's last frame by at most one frame:
//! `ceil(DefaultDuration) + 1` ticks, or, without a DefaultDuration, the previous segment's largest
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
//! - SegmentUID, linking elements and DateUTC; the output gets a fresh
//!   MuxingApp and WritingApp.
//! - The inputs' CRC-32 elements: every level-1 master the join writes gets
//!   its own, over the bytes it writes (see the audit below). A CRC-32 in
//!   an input's Chapters, Tags or Attachments is dropped, never copied
//!   beside the new one; one inside a nested master that is copied whole
//!   (a chapter atom, say) stays, and still matches the unchanged bytes it
//!   covers.
//! - The inputs' Cues and SeekHead (rebuilt).
//! - Audio blocks are never indexed: an output without video and without
//!   subtitles has no Cues.
//! - EBML Void and CRC-32 inside track entries and block groups.
//!
//! # Limits
//!
//! - Side-track continuity between pieces is checked only through the
//!   ledger: the resume timestamp, the key flag, the order against the
//!   last joined block, and the block after the kept ones. A gap that the
//!   ledger does not describe (no `resume_timestamp`, and an earlier piece
//!   that ended exactly at its kept blocks) is not detected.
//! - A piece whose ledger leaves a track open (`keep_packets: None`) owns
//!   that track until it ends, so a later piece's blocks of the track, and
//!   whatever that piece stages behind them, wait for it. The output is the
//!   same; the interleave of the two pieces is serialised.
//!
//! # Reference audit
//!
//! Each layout and semantic choice set against FFmpeg's Matroska muxer and
//! demuxer (`libavformat/matroskaenc.c`, `matroskadec.c`, `segment.c`;
//! master c707d0ca, December 2026) and mkvmerge (MKVToolNix bdafb8f6,
//! December 2026, on libebml 1f64c9a1 and libmatroska 68e93911). Function
//! names are the references' own. Where the crate differs from both, the
//! last column says why.
//!
//! | Choice | FFmpeg | mkvmerge | Crate |
//! |---|---|---|---|
//! | EBML header | `ebml_write_header`, called from `mkv_write_header`: EBMLVersion 1, EBMLReadVersion 1, MaxIDLength 4, MaxSizeLength 8, DocTypeVersion 4 (2 only for WebM without Opus, stereo or alpha), DocTypeReadVersion 2 | `src/common/doc_type_version_handler.cpp` `account` and `update_ebml_head`: both versions are the highest any written element needs (StereoMode raises the read version to 3); libebml defaults 4 and 8 for the lengths | 1, 1, 4, 8; DocTypeVersion and DocTypeReadVersion are FFmpeg's 4 and 2, raised to the highest any input declares, since every input's blocks and TrackEntry children are copied unread (mkvmerge's rule, applied to what is copied). Every input's EBML head and Tracks are read before any output, so the head is written once and nothing is buffered |
//! | Segment size | 8-byte unknown size, patched in `mkv_write_trailer` when seekable | `render_headers`: `WriteHead(out, 8)`, patched at the end | 8 bytes, patched |
//! | SeekHead | `mkv_start_seekhead` reserves room for 7 entries, `mkv_write_seekhead` fills it and voids the rest | `render_headers` reserves a 4096-byte Void, replaced at the end | a 256-byte reserve (room for every level-1 element the join writes), rest voided, never a 1-byte gap |
//! | Level-1 order | Info, Tracks, Chapters, Attachments, Tags (DURATION reserved, patched), Clusters, Cues | Info, Tracks, Void, Attachments, Chapters, Clusters, Cues, Tags (`render_headers`, `render_attachments`, `finish_file`) | Info, Tracks, Chapters, Attachments, Clusters, Cues, Tags: Tags last as mkvmerge does, so measured durations need no reserve |
//! | Void after Tracks | none (a Void inside Tracks for CodecPrivate updates) | 1024 bytes for header changes by packetizers | none: the header is final when written |
//! | Info | `mkv_write_info`: TimestampScale, Title, MuxingApp, WritingApp, SegmentUID (16 random bytes; left out in bit-exact mode), DateUTC only from `creation_time`, Duration patched | `render_headers`: DateUTC, SegmentUID, MuxingApp, WritingApp, Duration patched | TimestampScale, Title, MuxingApp, WritingApp, Duration patched. No SegmentUID and no DateUTC, as FFmpeg's bit-exact mode: the same inputs give the same bytes, and nothing links segments |
//! | TrackEntry | `mkv_write_track`, `mkv_write_track_video`: number, random UID, FlagLacing 0, Name, Language (`und` default), flags, CodecID, CodecPrivate (`mkv_assemble_codecprivate`), DefaultDuration, CodecDelay (any audio with initial padding), SeekPreRoll (Opus, 80 ms), Colour and mastering metadata, BlockAdditionMapping (Dolby Vision), MaxBlockAdditionID on seekable output | built per packetizer from the source headers | every child the encoder's muxer wrote, verbatim, number renumbered, UID kept. Every carried field describes the whole stream (codec setup, frame rate, delay, colour, mapping), and segments must agree on it, so the joined file needs the same entry |
//! | TrackUID | random (bit-exact: 1..n) | random unless asked | the input's, so Tags keep their targets; fresh only when missing, zero or repeated |
//! | Cluster cut | `mkv_write_packet`: over 5 MiB, over 5000 ms, or a video key frame once the cluster passes 4 KiB; `mkv_write_packet_internal`: relative time outside int16 | `cluster_helper.cpp` `render_before_adding_if_necessary`: every video key frame, the int16 range, gaps; `render_after_adding_if_necessary`: 5 s, 65535 blocks, about 1.5 MB | every video key frame (mkvmerge), 5 MiB and 5 s (FFmpeg), the int16 range (both) |
//! | Cluster timestamp | `FFMAX(0, ts)`; a block before zero gets a negative relative time | timestamps shifted so none is negative | 0 for blocks before zero, which keep their negative relative time (FFmpeg); below -32768 ticks refused instead of wrapping |
//! | Interleave | audio held back one packet so a video key frame opens its cluster | packets queued per cluster, rendered in timestamp order | merged by timestamp; video wins ties, so a key frame opens its cluster |
//! | SimpleBlock or BlockGroup | `mkv_write_block`: BlockGroup for subtitles, a duration that differs from DefaultDuration, Opus duration differing from its samples, DiscardPadding or BlockAdditions; otherwise SimpleBlock | `cluster_helper.cpp` `render` and `must_duration_be_set`: BlockGroup for a mandatory or non-default duration, BlockAdditions, codec state or DiscardPadding | the input's kind, with every BlockGroup child (BlockDuration, ReferenceBlock, DiscardPadding, BlockAdditions) copied |
//! | Key flags | SimpleBlock bit 0x80 from the packet; BlockGroup non-key blocks get ReferenceBlock; subtitles always key | from the packetizer; ReferenceBlock from backward and forward references | flags byte copied; a BlockGroup is a key block when it has no ReferenceBlock (how both demuxers read it) |
//! | Lacing | never (FlagLacing 0) | `LACING_AUTO` for tracks that allow it | lace bits and laced frames copied unparsed; the ledger counts blocks |
//! | Cues | `mkv_write_packet_internal` and `mkv_add_cuepoint`: video key frames, subtitle blocks with CueDuration, audio only without video (one per cluster); `mkv_assemble_cues`: CueTime, CueTrack, CueClusterPosition, CueRelativePosition, CueDuration, same-time entries in one CuePoint; after the clusters | `add_to_cues_maybe` with `CUE_STRATEGY_IFRAMES` for video and subtitles, `CUE_STRATEGY_SPARSE` (0.5 s) for audio without video; `cues_c::postprocess_cues` sets CueRelativePosition and, for subtitles (`wants_cue_duration`), CueDuration; after the clusters | video key frames and subtitle blocks with CueDuration, the same fields, same-time entries in one CuePoint, after the clusters. Audio is never indexed: a transcode always has video |
//! | Tags | `mkv_write_tags`: stream metadata plus a DURATION per track, reserved and patched | `set_track_statistics_tags`: BPS, DURATION, NUMBER_OF_FRAMES, NUMBER_OF_BYTES and `_STATISTICS_*` per track | the inputs' tags with targets moved; their per-run statistics dropped and one measured DURATION per track written (FFmpeg's set) |
//! | Chapters, Attachments | before the clusters (`mkv_write_chapters`, `mkv_write_attachments`) | Attachments before the clusters; Chapters in a placeholder Void | both before the clusters, copied from the first side piece |
//! | CRC-32 | in every level-1 master (`start_ebml_master_crc32` reserves 6 bytes as the first child; `end_ebml_master_crc32` stores `av_crc(AV_CRC_32_IEEE_LE, UINT32_MAX, ...) ^ UINT32_MAX` over every payload byte after it, little-endian with `AV_WL32`); option `write_crc32`, on by default, off for WebM. The demuxer skips CRC-32 elements without checking them (`ebml_parse`) | none by default (libebml `bChecksumUsedByDefault` is false); when used, `EbmlMaster::RenderData` puts it first and `EbmlCrc32::FillCRC32` covers the rest of the payload with the same IEEE CRC (`CRC32_NEGL` start and final XOR), and `EbmlMaster::VerifyChecksum` checks it on request | FFmpeg's: first child of SeekHead, Info, Tracks, Chapters, Attachments, every Cluster, Cues and Tags, the same CRC (crc-turbo's CRC-32/ISO-HDLC) over the same bytes, stored little-endian. Clusters and Attachments are streamed: the CRC runs over the bytes as they are written and is patched with the size; an AttachedFile's head, patched after its data, joins the running CRC by CRC combination. Info is rewritten whole when its Duration is known. Input CRC-32s are not verified, as neither reference does by default |
//! | Size widths | minimal (elements built in dynamic buffers) | minimal (libebml `CodedSizeLength`) | minimal, except Segment, Cluster, Attachments and AttachedFile sizes: 8 bytes, patched after the payload is written, so nothing is buffered |
//! | Live or pipe output | unknown-size Segment and Clusters, no Cues, 32 KiB and 1 s clusters | seekable output only | seekable output only (`Write + Seek`) |
//! | TimestampScale | `timestamp_scale` option, 1 ms default; demuxer sets each stream's time base to the scale (`matroska_read_header`, times TrackTimestampScale) | `--timestamp-scale`, 1 ms default; reader converts to ns | the inputs' scale, which must agree; ticks carried, nothing converted |
//! | EBML header checks on read | `matroska_read_header`: refuses EBMLReadVersion above 1, MaxSizeLength above 8, MaxIDLength above 4, DocTypeReadVersion above 3 (warns at 3) | `kax_reader_c` through libmatroska | the same refusals, as `UnsupportedEbml` |
//! | Unknown sizes on read | `ebml_parse` accepts unknown-size Segments and Clusters, and other masters with a warning | `kax_file_c`: unknown-size level-1 elements followed to the next level-1 id | Segment and Cluster only; any other unknown size is refused |
//! | Damaged input | `matroska_resync` scans for the next level-1 id | `kax_file_c::resync_to_level1_element` | refused, except an input that ends inside an element once its ledger is complete (a killed run's tail): a join must carry every packet exactly |
//! | Lacing on read | `matroska_parse_laces`: Xiph, EBML and fixed | unlaced by libmatroska | not unlaced; blocks carried whole (the verification walk splits them as FFmpeg does) |
//!
//! Per codec, the join keeps what the encoder's muxer wrote, so these rules
//! hold in the output exactly as in the inputs: H.264, HEVC and AV1
//! CodecPrivate (avcC, hvcC, av1C) and key flags from the encoder; Opus
//! pre-skip in CodecPrivate with CodecDelay and SeekPreRoll in the entry,
//! and DiscardPadding only on a stream's last block (a killed run never
//! reaches one, so none is joined mid-stream); TrueHD key flags only on
//! major sync frames, so a copied track resumes at a sync frame (the join
//! refuses a resume block that is not key); AC-3, E-AC-3 and DTS without
//! CodecPrivate; AAC and FLAC CodecPrivate as written; PGS and text
//! subtitles in BlockGroups with BlockDuration; Dolby Vision
//! BlockAdditionMapping and HDR mastering and content light metadata in
//! the video entry.
//!
//! # Digests and verification
//!
//! While copying, [`join`] computes a [`TrackDigest`] for every output
//! track ([`TrackReport::digest`]); [`join_without_digests`] writes the
//! same output without them. [`SourceTap`] computes the same for
//! chosen tracks of the source from the bytes a caller already serves, fed
//! in file order: Matroska as the join reads it, MP4 and QuickTime as
//! FFmpeg's stream copy writes them into Matroska. A standalone walk of a
//! Matroska source that computes the same is kept for tests
//! (`digest_source`, with the `test-support` feature). [`compare`] sets the
//! two against each other per [`TrackMapping`] and returns a [`TrackVerdict`] per track whose
//! [`Outcome::reason`] is a stable `TRANSCODE_VERIFY_` code.
//! [`locate_difference`] reads both files again over the packet ranges an
//! outcome names and returns the first packet that differs, and how.
//!
//! - A packet is one frame as FFmpeg's demuxer delivers it. Laced blocks
//!   (Xiph, EBML, fixed) are split into frames, so a laced source and an
//!   unlaced output with the same frames compare equal. Header-stripping
//!   and zlib compression are undone as FFmpeg's matroskadec undoes them
//!   (one ContentEncoding, scope bit 1). An inflated frame is bounded by
//!   FFmpeg's own buffer for its stored size and by
//!   [`JoinLimits::max_block_bytes`]; a frame that does not decode is
//!   `TRANSCODE_VERIFY_FRAME_UNDECODABLE` with a [`DecodeFailure`]. Any
//!   other ContentEncoding (encryption, lzo, bzlib, several encodings) is
//!   not undone: the track is `TRANSCODE_VERIFY_SOURCE_ENCODING_UNSUPPORTED`.
//! - Timestamps are compared as integer ticks of each file's own
//!   TimestampScale; nothing is converted, so nothing rounds. Different
//!   scales are their own outcome. A laced frame's timestamp follows
//!   FFmpeg's `matroska_parse_block`: the block's, plus each earlier
//!   frame's share of BlockDuration (or DefaultDuration times the frame
//!   count); with no duration, or a share that rounds to zero, the frames
//!   after the first have none. FFmpeg's command line writes such a frame
//!   with an estimated timestamp. Its content is still compared exactly;
//!   windows that differ only in timing and hold such a frame are
//!   `TRANSCODE_VERIFY_SOURCE_PACKETS_WITHOUT_TIMESTAMP`, and
//!   [`locate_difference`] over them accepts only the timestamp FFmpeg's
//!   estimate gives (TrueHD and MLP; see there).
//! - An encoded video is compared by frame count, first and last timestamp
//!   and the set of timestamps, not by payload or order. The set digest is
//!   a wrapping 128-bit sum of a mixed timestamp, hashed: it detects
//!   changes, it is not collision resistant against a crafted input.
//! - Memory is flat: per track and tree at most 1024 window hashes and
//!   4096 untimed packet indices; the first 8 MiB of
//!   payload are hashed on the calling thread, the rest on at most four
//!   process-wide threads with at most 32 MiB of buffers in flight per
//!   walk; [`locate_difference`] holds one block per side.
//!
//! Refusals are [`JoinError`] variants with a stable
//! [`JoinError::reason`] code. A refusal can come after part of the output
//! is written; the caller discards the sink's contents. The join never
//! creates, moves or deletes files.

// disk-guard: test, example and build-script code may call the filesystem directly.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
// A test names one window or one packet range as a list of one.
#![cfg_attr(test, allow(clippy::single_range_in_vec_init))]

mod append;
mod digest;
mod dovi;
mod ebml;
mod edges;
mod error;
mod grid;
mod image_track;
mod job;
mod join;
mod pgs;
mod phase;
mod pose;
mod reader;
mod scan;
mod served;
mod tags;
mod tap;
mod text_track;
mod verify;

#[cfg(any(test, feature = "test-support"))]
pub mod synth;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod append_tests;

#[cfg(test)]
mod scan_tests;

#[cfg(test)]
mod dovi_tests;

pub use append::{
    AppendReport, AppendTrackReport, Appender, DolbyVisionReport, PgsTrackScan, PieceTrack,
    SeamGap, append_all, append_all_layered, piece_tracks, scan_pgs_track,
};
pub use digest::{DecodeFailure, PayloadEncoding, TrackDigest, UndecodableFrame};
pub use edges::{
    EdgeLimits, FileTrack, RangeSource, TrackEdges, file_tracks, file_tracks_checking_copies,
    mp4_edges, track_edges,
};
pub use error::{
    DvLayerMalformation, DvLayerMismatch, InputRef, JoinError, Malformation, PlanFault,
    RecordFault, TrackMismatch, reasons,
};
pub use grid::{AudioGrid, GridFailure, GridLimits, audio_grid};
pub use image_track::{
    ImageCodec, ImageTrackError, ImageTrackRead, MAX_VOBSUB_HEADER_BYTES, image_track_stage,
};
pub use job::{
    AppendPlan, Boundary, ChapterMark, Connection, DolbyVisionLayers, InputSource, JoinJob,
    JoinLimits, MetadataInput, OutputTrack, PlayItem, SeamTolerance, SidePiece, Ticks45k,
    TrackContinuation, WorkingFile,
};
pub use join::{
    JoinReport, TrackReport, WRITING_APP, join, join_checking_copies, join_without_digests,
};
#[cfg(any(test, feature = "test-support"))]
pub use pgs::build as pgs_build;
pub use pgs::{PgsForcedScan, PgsMalformed, pgs_all_forced};
pub use phase::{PhaseFailure, PhaseLimits, PhaseRequest, audio_phase};
pub use pose::same_turn;
pub use scan::{PieceEnds, SegmentSpan, TrackEnd, segment_span, side_piece_ends};
pub use served::{
    CopyCheck, ServedCopy, ServedOptions, ServedOutcome, ServedPackets, ServedStop, ServedTap,
};
#[cfg(any(test, feature = "test-support"))]
pub use tap::mp4_walk;
pub use tap::{SourceTap, TapError, TapOptions, TapStats, tap_reasons};
pub use text_track::{
    TextCue, TextTrackBudget, TextTrackError, TextTrackRead, cues_to_srt, text_track_cues,
};
#[cfg(any(test, feature = "test-support"))]
pub use verify::digest_source;
pub use verify::{
    Difference, Outcome, PacketDifference, PacketFacts, SourceDigests, SourceTrack, TrackMapping,
    TrackRole, TrackVerdict, compare, locate_difference, verify_reasons,
};
