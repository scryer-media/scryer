//! Typed GraphQL projections of the shared media analysis contract.
use super::Long;
use graphql_turbo::{Enum, ID, InputObject, SimpleObject};

#[derive(InputObject)]
/// Disc title override and explicit episode mappings for one intact image.
pub struct MediaDiscSelectionInput {
    /// Manual authored title ID; null requests automatic selection.
    pub title_id: Option<String>,
    /// Explicit authored-title-to-episode associations for this physical image.
    pub episode_mappings: Option<Vec<MediaDiscEpisodeMappingInput>>,
}

#[derive(InputObject)]
/// Associate one complete authored disc title with one catalogued episode.
pub struct MediaDiscEpisodeMappingInput {
    /// Authored disc title or playlist ID.
    pub disc_title_id: String,
    /// Catalogued episode ID.
    pub episode_id: ID,
}

#[derive(SimpleObject)]
/// An episode eligible for explicit disc-title mapping.
pub struct MediaDiscEpisodeTargetPayload {
    /// Catalogued episode ID.
    pub episode_id: ID,
    /// Display label for this episode.
    pub label: String,
    /// Playback duration in seconds, when established.
    pub duration_seconds: Option<Long>,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
/// Evidence source for a probed media fact.
pub enum MediaProvenanceValue {
    /// Evidence source is unknown.
    Unknown,
    /// Read from container metadata.
    Container,
    /// Read from encoded media headers.
    Bitstream,
    /// Derived from bounded observations.
    Observed,
    /// Estimated from a bounded sample.
    Estimated,
    /// Historical value with unverified provenance.
    Legacy,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
/// Outcome of bounded probing; complete metadata does not guarantee complete-file integrity.
pub enum MediaProbeStatusValue {
    /// No usable analysis status is available.
    Unknown,
    /// Configured metadata inspection completed; payload integrity is not guaranteed.
    Complete,
    /// Some requested facts could not be established within available coverage.
    Incomplete,
    /// Required container or filesystem features are not implemented.
    Unsupported,
    /// Encrypted payload prevents supported inspection.
    Encrypted,
    /// Inspected structures violate the supported format.
    Malformed,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
/// Media carried by a container stream.
pub enum MediaStreamKindValue {
    /// Video stream.
    Video,
    /// Audio stream.
    Audio,
    /// Subtitle stream.
    Subtitle,
}

#[derive(SimpleObject, Clone)]
/// Latest analysis attempt, retained separately from the last successful metadata.
pub struct MediaAnalysisAttemptPayload {
    /// Analysis schema revision; zero denotes legacy metadata.
    pub revision: i64,
    /// Timestamp of the analysis attempt in RFC 3339 form.
    pub attempted_at: String,
    /// Whether this attempt published successful metadata.
    pub succeeded: bool,
    /// Inspection status, coverage counters, and warnings.
    pub report: MediaProbeReportPayload,
    /// Detected disc metadata, when this source is a disc image.
    pub disc: Option<MediaDiscMetadataPayload>,
}

#[derive(SimpleObject, Clone)]
/// Probe coverage, resource usage, and reasons for incomplete metadata.
pub struct MediaProbeReportPayload {
    /// Outcome of this bounded inspection.
    pub status: MediaProbeStatusValue,
    /// Total bytes read while probing, including repeated reads.
    pub bytes_read: Long,
    /// Number of seek operations performed.
    pub seeks: Long,
    /// Elapsed probe time in milliseconds.
    pub elapsed_ms: Long,
    /// Whether any configured inspection budget was exhausted.
    pub budget_exhausted: bool,
    /// Structured warnings explaining conflicts, unsupported features, or incomplete coverage.
    pub warnings: Vec<MediaProbeWarningPayload>,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
/// What about a DVD title's navigation the disc reader could not follow.
pub enum MediaDvdNavigationWarningValue {
    /// The disc's own commands choose what the title plays.
    DynamicNavigation,
    /// The title's parts are not linked in the order the disc lists them, so
    /// its play order is not known.
    /// Automatic import then chooses a film only when a disc lookup names it.
    ProgramChainsNotLinked,
    /// The title returns to a part it has left, so its play order is not
    /// known.
    /// Automatic import then chooses a film only when a disc lookup names it.
    ProgramChainRevisited,
    /// The title's last part links back into the title, so it has no clear
    /// end.
    /// Automatic import then chooses a film only when a disc lookup names it.
    ProgramChainLoop,
    /// The title has several parts and several camera angles.
    /// Automatic import then chooses a film only when a disc lookup names it.
    ProgramChainAngles,
    /// The title's parts differ in their streams or subtitle colours.
    /// Automatic import then chooses a film only when a disc lookup names it.
    ProgramChainStreamsDiffer,
    /// The title holds on a still or does not play in order.
    InteractiveProgramChain,
    /// The disc's own commands can change what the title plays.
    ProgramChainCommands,
    /// The title's camera angles are interleaved.
    InterleavedAngles,
    /// Part of the title holds on a still or runs a command.
    CellNavigation,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
/// Why the disc reader could not describe what a disc title plays.
pub enum MediaUnsupportedTitleCauseValue {
    /// Part of the title holds on a still, or until something is chosen.
    HoldsOnStill,
    /// The disc does not list the same video, audio and subtitle tracks for
    /// each of the title's clips.
    ClipTracksDiffer,
    /// The disc's own description of one of the title's clips could not be
    /// used: it is of a kind Scryer does not know, damaged or unreadable.
    ClipDescriptionUnusable,
    /// The streams found in the title's clips differ in format.
    ClipFormatsDiffer,
    /// One of the title's clips is in a format Scryer cannot describe.
    ClipUnsupported,
    /// A cause this Scryer does not know.
    Unknown,
}

#[derive(SimpleObject, Clone)]
/// A structured warning from bounded media inspection.
pub struct MediaProbeWarningPayload {
    /// Stable warning code.
    pub code: String,
    /// Human-readable warning details.
    pub message: String,
    /// Container stream ID associated with this result.
    pub stream_id: Option<String>,
    /// Byte offset from the start of the inspected source.
    pub offset: Option<Long>,
    /// For a `container_truncated` warning, the structure that declares the
    /// file reaches further than it does; null for any other warning.
    pub declared_extent: Option<MediaDeclaredExtentPayload>,
    /// For a warning about a DVD title's navigation, what could not be
    /// followed; null for any other warning.
    pub dvd_navigation: Option<MediaDvdNavigationWarningValue>,
}

#[derive(SimpleObject, Clone, Debug, PartialEq, Eq)]
/// A container structure that declares the file reaches further than it does.
pub struct MediaDeclaredExtentPayload {
    /// The structure that makes the claim.
    pub structure: MediaExtentStructureValue,
    /// The byte offset the structure says the file reaches at least.
    pub declared_end: Long,
    /// The file's length in bytes when it was probed.
    pub file_length: Long,
    /// How many bytes the file lacks to reach the declared end.
    pub missing_bytes: Long,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
/// The container structure behind a declared extent.
pub enum MediaExtentStructureValue {
    /// A Matroska or WebM Segment with a known size.
    MatroskaSegment,
    /// A Matroska SeekHead entry for Cues, Tags, Attachments or Chapters.
    MatroskaSeekEntry,
    /// An MP4 or QuickTime top-level box, most often `mdat`.
    #[graphql(name = "MP4_TOP_LEVEL_BOX")]
    Mp4TopLevelBox,
    /// An MP4 or QuickTime track's sample table.
    #[graphql(name = "MP4_SAMPLE_TABLE")]
    Mp4SampleTable,
    /// The size in an AVI file's RIFF header.
    RiffSize,
    /// An AVI `movi` list.
    AviMovi,
    /// An AVI `idx1` index.
    AviIndex,
    /// Not recorded, or a structure this version does not know.
    Unknown,
}

#[derive(SimpleObject, Clone)]
/// Byte range read during structural diagnostics.
pub struct MediaDiagnosticCoveragePayload {
    /// Byte offset from the start of the inspected source.
    pub offset: Long,
    /// Length of this inspected range in bytes.
    pub length: Long,
}

#[derive(SimpleObject, Clone)]
/// Opt-in packet and frame-header sampling without decoding media.
pub struct MediaStructuralDiagnosticsPayload {
    /// Inspection status, coverage counters, and warnings.
    pub report: MediaProbeReportPayload,
    /// Length of the complete physical source in bytes.
    pub source_length: Long,
    /// Recorded byte ranges read during diagnostics.
    pub coverage: Vec<MediaDiagnosticCoveragePayload>,
    /// Whether the bounded coverage inventory omitted additional ranges.
    pub coverage_truncated: bool,
    /// Whether additional diagnostic warnings exceeded the inventory limit.
    pub warnings_truncated: bool,
    /// Number of packet headers inspected.
    pub packets_sampled: Long,
    /// Number of elementary frame headers inspected.
    pub frame_headers_sampled: Long,
    /// Names of structural checks performed.
    pub checks: Vec<String>,
}

#[derive(SimpleObject, Clone)]
/// Exact rational value with a nonzero denominator.
pub struct MediaRationalPayload {
    /// Signed numerator.
    pub numerator: Long,
    /// Positive denominator.
    pub denominator: Long,
}

#[derive(SimpleObject, Clone)]
/// Declared stream roles; null means the role is unknown.
pub struct MediaStreamDispositionPayload {
    /// Whether the container marks this stream as the default.
    pub default: Option<bool>,
    /// Whether the container marks this stream as forced.
    pub forced: Option<bool>,
    /// Whether the container marks this as the original track.
    pub original: Option<bool>,
    /// Whether this track is explicitly marked as commentary.
    pub commentary: Option<bool>,
    /// Whether this track is marked for viewers with hearing impairments.
    pub hearing_impaired: Option<bool>,
    /// Whether this track is marked as audio description.
    pub visual_impaired: Option<bool>,
    /// Whether this stream is an attached cover picture.
    pub attached_picture: Option<bool>,
    /// Whether this stream is explicitly marked as a still image.
    pub still_image: Option<bool>,
}

#[derive(SimpleObject, Clone)]
/// Color signaling and static HDR metadata, with evidence provenance.
pub struct MediaColorMetadataPayload {
    /// Numeric color primaries code.
    pub primaries: Option<u32>,
    /// Numeric transfer characteristic code.
    pub transfer: Option<u32>,
    /// Numeric matrix coefficients code.
    pub matrix: Option<u32>,
    /// Whether full-range samples are explicitly signaled.
    pub full_range: Option<bool>,
    /// Evidence source used for these values.
    pub provenance: MediaProvenanceValue,
    /// Static mastering display metadata, when present.
    pub mastering_display: Option<MediaMasteringDisplayPayload>,
    /// Static content light metadata, when present.
    pub content_light: Option<MediaContentLightPayload>,
}

#[derive(SimpleObject, Clone)]
/// Mastering display chromaticity coordinates and luminance.
pub struct MediaMasteringDisplayPayload {
    /// X chromaticity coordinate of the red primary.
    pub red_x: Option<f64>,
    /// Y chromaticity coordinate of the red primary.
    pub red_y: Option<f64>,
    /// X chromaticity coordinate of the green primary.
    pub green_x: Option<f64>,
    /// Y chromaticity coordinate of the green primary.
    pub green_y: Option<f64>,
    /// X chromaticity coordinate of the blue primary.
    pub blue_x: Option<f64>,
    /// Y chromaticity coordinate of the blue primary.
    pub blue_y: Option<f64>,
    /// X chromaticity coordinate of the white point.
    pub white_x: Option<f64>,
    /// Y chromaticity coordinate of the white point.
    pub white_y: Option<f64>,
    /// Minimum mastering display luminance in candelas per square metre.
    pub min_luminance: Option<f64>,
    /// Maximum mastering display luminance in candelas per square metre.
    pub max_luminance: Option<f64>,
}

#[derive(SimpleObject, Clone)]
/// Content light level metadata in candelas per square metre.
pub struct MediaContentLightPayload {
    /// Maximum content light level in candelas per square metre.
    pub max_cll: Option<u32>,
    /// Maximum frame-average light level in candelas per square metre.
    pub max_fall: Option<u32>,
}

#[derive(SimpleObject, Clone)]
/// Dolby Vision configuration reported by the container or bitstream.
pub struct MediaDolbyVisionPayload {
    /// Codec profile reported for this stream.
    pub profile: Option<u8>,
    /// Codec-specific level identifier.
    pub level: Option<u8>,
    /// Dolby Vision base layer compatibility identifier.
    pub base_layer_compatibility_id: Option<u8>,
    /// Whether Dolby Vision reference processing metadata is signaled.
    pub rpu_present: Option<bool>,
    /// Whether a Dolby Vision enhancement layer is signaled.
    pub enhancement_layer_present: Option<bool>,
    /// Whether a Dolby Vision base layer is signaled.
    pub base_layer_present: Option<bool>,
}

#[derive(SimpleObject, Clone)]
/// Independent HDR capabilities; combinations are preserved and null means unknown.
pub struct MediaHdrCapabilitiesPayload {
    /// Whether Dolby Vision is established by the available evidence.
    pub dolby_vision: Option<bool>,
    /// Whether HDR10+ dynamic metadata was detected.
    #[graphql(name = "hdr10Plus")]
    pub hdr10plus: Option<bool>,
    /// Whether the available bit-depth and color evidence establishes HDR10.
    pub hdr10: Option<bool>,
    /// Whether Hybrid Log-Gamma transfer is signaled.
    pub hlg: Option<bool>,
    /// Whether Perceptual Quantizer transfer is signaled; this alone does not establish HDR10.
    pub pq: Option<bool>,
    /// Dolby Vision configuration details.
    pub dovi: Option<MediaDolbyVisionPayload>,
}

#[derive(SimpleObject, Clone)]
/// Precise properties of one stream; missing values remain unknown.
pub struct MediaStreamMetadataPayload {
    /// Identifier within the source metadata.
    pub id: Option<String>,
    /// Program containing this stream, when known.
    pub program_id: Option<u32>,
    /// Original container language tag before normalization.
    pub original_language: Option<String>,
    /// Evidence source for the language tag.
    pub language_provenance: MediaProvenanceValue,
    /// Declared stream roles and accessibility flags.
    pub disposition: MediaStreamDispositionPayload,
    /// Playback duration in seconds, when established.
    pub duration_seconds: Option<f64>,
    /// Declared or completely accounted stream bitrate in bits per second.
    pub bitrate_bps: Option<Long>,
    /// Evidence source for the stream bitrate.
    pub bitrate_provenance: MediaProvenanceValue,
    /// Bounded stream bitrate estimate in bits per second, separate from measured bitrate.
    pub estimated_bitrate_bps: Option<Long>,
    /// Audio sample rate in samples per second.
    pub sample_rate: Option<u32>,
    /// Encoded sample representation, when known; no decoder output format is inferred.
    pub sample_format: Option<String>,
    /// Encoded audio sample precision in bits.
    pub sample_bit_depth: Option<u32>,
    /// Declared speaker layout; unknown layouts remain null.
    pub channel_layout: Option<String>,
    /// Video pixel sampling and component representation.
    pub pixel_format: Option<String>,
    /// Codec profile reported for this stream.
    pub profile: Option<String>,
    /// Codec-specific level identifier.
    pub level: Option<u32>,
    /// Video component precision in bits.
    pub bit_depth: Option<i32>,
    /// Declared or observed field order.
    pub field_order: Option<String>,
    /// Pixel width-to-height ratio.
    pub sample_aspect_ratio: Option<MediaRationalPayload>,
    /// Displayed image width-to-height ratio.
    pub display_aspect_ratio: Option<MediaRationalPayload>,
    /// Display rotation in degrees.
    pub rotation_degrees: Option<f64>,
    /// Container or bitstream frame-rate declaration in frames per second.
    pub declared_frame_rate: Option<MediaRationalPayload>,
    /// Rational frame rate from bounded timestamp observations.
    pub observed_frame_rate: Option<MediaRationalPayload>,
    /// Whether bounded timing observations establish variable frame rate; null is inconclusive.
    pub variable_frame_rate: Option<bool>,
    /// Color signaling and static HDR metadata.
    pub color: MediaColorMetadataPayload,
    /// Independent HDR capability evidence.
    pub hdr: MediaHdrCapabilitiesPayload,
}

#[derive(SimpleObject, Clone)]
/// One detected stream, including supplementary streams excluded from scoring.
pub struct MediaStreamDetailPayload {
    /// Video, audio, or subtitle stream kind.
    pub kind: MediaStreamKindValue,
    /// Normalized codec name.
    pub codec: Option<String>,
    /// Video width in pixels.
    pub width: Option<i32>,
    /// Video height in pixels.
    pub height: Option<i32>,
    /// Number of audio channels; this does not imply a speaker layout.
    pub channels: Option<i32>,
    /// Normalized language tag, when known.
    pub language: Option<String>,
    /// Language inferred from the track name when an audio stream has no language
    /// field in the container; null when the stream is tagged or nothing can be inferred.
    pub inferred_language: Option<String>,
    /// Name supplied by the container metadata.
    pub name: Option<String>,
    /// Precise stream properties and evidence.
    pub metadata: MediaStreamMetadataPayload,
}

#[derive(SimpleObject, Clone)]
/// Chapter timing on the relevant media or selected-title timeline.
pub struct MediaChapterPayload {
    /// Identifier within the source metadata.
    pub id: String,
    /// Authored chapter title, when supplied.
    pub title: Option<String>,
    /// Chapter start time in seconds.
    pub start_seconds: f64,
    /// Chapter end time in seconds, when known.
    pub end_seconds: Option<f64>,
}

#[derive(SimpleObject, Clone)]
/// Embedded attachment inventory without extracting the attachment.
pub struct MediaAttachmentPayload {
    /// Identifier within the source metadata.
    pub id: String,
    /// Name supplied by the container metadata.
    pub name: Option<String>,
    /// Attachment media type, when supplied.
    pub media_type: Option<String>,
    /// Attachment size in bytes.
    pub size_bytes: Long,
}

#[derive(SimpleObject, Clone)]
/// Caption service detected in sampled headers; no transcription is performed.
pub struct MediaCaptionServicePayload {
    /// Container stream ID associated with this result.
    pub stream_id: String,
    /// Caption standard, such as CEA-608 or CEA-708.
    pub standard: String,
    /// Caption service number, when available.
    pub service_number: Option<u8>,
    /// Normalized language tag, when known.
    pub language: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Container program and its member streams.
pub struct MediaProgramPayload {
    /// Identifier within the source metadata.
    pub id: u32,
    /// Name supplied by the container metadata.
    pub name: Option<String>,
    /// Container stream IDs belonging to this program.
    pub stream_ids: Vec<String>,
    /// Playback duration in seconds, when established.
    pub duration_seconds: Option<f64>,
}

#[derive(SimpleObject, Clone)]
/// One ordered segment and trim range in an authored playback sequence.
pub struct MediaDiscSegmentPayload {
    /// Referenced media path inside the disc image.
    pub path: String,
    /// Playback trim start in seconds.
    pub in_seconds: f64,
    /// Playback trim end in seconds.
    pub out_seconds: f64,
    /// Selected authored angle number.
    pub angle: u32,
    /// Authored sequence identifier used to preserve playback ordering.
    pub sequence_id: Option<i32>,
}

#[derive(SimpleObject, Clone)]
/// Distinct authored playback title, its timeline, and inspected stream facts.
pub struct MediaDiscTitlePayload {
    /// Identifier within the source metadata.
    pub id: String,
    /// Other title IDs with the same ordered segment and trim sequence.
    pub aliases: Vec<String>,
    /// Playback duration in seconds, when established.
    pub duration_seconds: Option<f64>,
    /// Number of authored angles reported for this title.
    pub angle_count: u32,
    /// Ordered playback segments including trims.
    pub segments: Vec<MediaDiscSegmentPayload>,
    /// Authored chapter titles and timing.
    pub chapters: Vec<MediaChapterPayload>,
    /// Detected streams in container order, including supplementary tracks.
    pub streams: Vec<MediaStreamDetailPayload>,
    /// Inspection status, coverage counters, and warnings.
    pub report: MediaProbeReportPayload,
}

#[derive(SimpleObject, Clone)]
/// Persisted association between an authored disc title and catalogued episodes.
pub struct MediaDiscEpisodeMappingPayload {
    /// Authored disc title or playlist ID.
    pub disc_title_id: String,
    /// Catalogued episodes explicitly associated with this authored title.
    pub episode_ids: Vec<String>,
}

#[derive(SimpleObject, Clone)]
/// Saved manual title override and episode mappings.
pub struct MediaDiscSelectionPayload {
    /// Manual authored title ID; null requests automatic selection.
    pub title_id: Option<String>,
    /// Explicit authored-title-to-episode associations for this physical image.
    pub episode_mappings: Vec<MediaDiscEpisodeMappingPayload>,
}

#[derive(SimpleObject, Clone)]
/// Detected disc structure, title inventory, and current selection.
pub struct MediaDiscMetadataPayload {
    /// Detected disc type, independent of the physical file extension.
    pub disc_type: String,
    /// Detected image filesystem.
    pub filesystem: String,
    /// Filesystem volume label, when present.
    pub volume_label: Option<String>,
    /// Distinct authored titles retained by bounded inspection.
    pub titles: Vec<MediaDiscTitlePayload>,
    /// Currently resolved authored title ID; null means no valid selection.
    pub selected_title_id: Option<String>,
    /// Whether the current title was chosen automatically.
    pub automatic_selection: bool,
    /// Persisted override and explicit episode mappings.
    pub selection: MediaDiscSelectionPayload,
}

#[derive(SimpleObject, Clone)]
/// Versioned native analysis shared by imports, scans, rules, and media details.
pub struct MediaAnalysisDetailsPayload {
    /// Explicit media metadata detected stereoscopic video.
    #[graphql(name = "is3D")]
    pub is_3d: bool,
    /// Analysis schema revision; zero denotes legacy metadata.
    pub revision: u32,
    /// Playback duration in seconds, when established.
    pub duration_seconds: Option<f64>,
    /// Evidence source for playback duration.
    pub duration_provenance: MediaProvenanceValue,
    /// Overall source bitrate in bits per second, distinct from video bitrate.
    pub overall_bitrate_bps: Option<Long>,
    /// Container ID of the primary non-cover video stream.
    pub selected_video_id: Option<String>,
    /// Program used for summary and scoring facts.
    pub selected_program_id: Option<u32>,
    /// Detected streams in container order, including supplementary tracks.
    pub streams: Vec<MediaStreamDetailPayload>,
    /// Detected programs, including programs excluded from summary scoring.
    pub programs: Vec<MediaProgramPayload>,
    /// Authored chapter titles and timing.
    pub chapters: Vec<MediaChapterPayload>,
    /// Embedded attachment inventory without extracted payloads.
    pub attachments: Vec<MediaAttachmentPayload>,
    /// Caption services detected within the inspected headers.
    pub caption_services: Vec<MediaCaptionServicePayload>,
    /// Detected disc metadata, when this source is a disc image.
    pub disc: Option<MediaDiscMetadataPayload>,
    /// Inspection status, coverage counters, and warnings.
    pub report: MediaProbeReportPayload,
}
