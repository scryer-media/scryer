use super::{
    ActorKindValue, ImportSourceFaultValue, Long, MediaFacetValue, QualityProfileAssignmentPayload,
    ReleaseDecidingStepValue, TitleCatalogDateOperatorValue,
};
use async_graphql::{ComplexObject, Enum, ID, InputObject, Json, SimpleObject};
use chrono::{DateTime, Utc};
use scryer_domain::TitleHistoryEventType;

// ── Subtitle downloads ──────────────────────────────────────────────────────

#[derive(SimpleObject)]
/// The text of an external subtitle, or of a timing change worked out for
/// it. Nothing is written.
pub struct SubtitleTextPreviewPayload {
    /// External subtitle the text belongs to.
    pub external_subtitle_id: ID,
    /// File extension, lower case.
    pub format: String,
    /// Size of the text in bytes before it was cut.
    pub size_bytes: i32,
    /// The text, cut to 256 KiB.
    pub text: String,
    /// Whether the text was cut.
    pub truncated: bool,
    /// Cues a shift moved; null for a plain preview.
    pub shifted_cues: Option<i32>,
    /// Replacements a cleanup made; null unless this is a cleanup preview.
    pub cleanup_changes: Option<i32>,
    /// BLAKE3 of the whole content, not only the text shown. An apply sends
    /// it back as `previewedContentHash`.
    pub content_hash: String,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Where an image subtitle is stored.
pub enum ImageSubtitleSourceKindValue {
    /// A track of the Matroska video.
    Embedded,
    /// A `.sup` file beside the video.
    Sup,
    /// A stream of an `.idx` and `.sub` pair beside the video.
    IdxSub,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// An image subtitle codec.
pub enum ImageSubtitleCodecValue {
    /// Blu-ray presentation graphics (PGS, `.sup`).
    Pgs,
    /// DVD subpictures (VobSub, `.idx` and `.sub`).
    Vobsub,
}

#[derive(SimpleObject)]
/// An image subtitle of a media file that text subtitles can be made from.
pub struct ImageSubtitleSourcePayload {
    /// Names the source to `startSubtitleGeneration`.
    pub source_id: String,
    /// Whether the subtitle is a track of the file or a sidecar beside it.
    pub kind: ImageSubtitleSourceKindValue,
    /// The image codec of the subtitle.
    pub codec: ImageSubtitleCodecValue,
    /// The track title, or the file name of a sidecar.
    pub label: Option<String>,
    /// The language the track or `.idx` names, if any.
    pub language: Option<String>,
    /// The track is flagged forced.
    pub forced: bool,
    /// The track is flagged for the hearing impaired.
    pub hearing_impaired: bool,
    /// An installed plugin reads this codec.
    pub generator_available: bool,
}

impl ImageSubtitleSourcePayload {
    pub fn from_app(
        option: scryer_application::subtitles::generation::ImageSubtitleSourceOption,
    ) -> Self {
        use scryer_application::subtitles::generation::ImageSubtitleSourceKind;
        use scryer_application::subtitles::image_input::ImageSubtitleCodec;
        Self {
            source_id: option.source_id,
            kind: match option.kind {
                ImageSubtitleSourceKind::Embedded => ImageSubtitleSourceKindValue::Embedded,
                ImageSubtitleSourceKind::Sup => ImageSubtitleSourceKindValue::Sup,
                ImageSubtitleSourceKind::IdxSub => ImageSubtitleSourceKindValue::IdxSub,
            },
            codec: match option.codec {
                ImageSubtitleCodec::Pgs => ImageSubtitleCodecValue::Pgs,
                ImageSubtitleCodec::Vobsub => ImageSubtitleCodecValue::Vobsub,
            },
            label: option.label,
            language: option.language,
            forced: option.forced,
            hearing_impaired: option.hearing_impaired,
            generator_available: option.generator_available,
        }
    }
}

#[derive(SimpleObject)]
/// An installed plugin that makes text subtitles from image subtitles.
pub struct SubtitleOcrGeneratorPayload {
    /// The plugin's provider type.
    pub provider_type: String,
    /// The image codecs it reads.
    pub codecs: Vec<ImageSubtitleCodecValue>,
    /// The languages it recognises, as subtitle language codes. Empty when
    /// it takes any language.
    pub languages: Vec<String>,
}

impl SubtitleOcrGeneratorPayload {
    pub fn from_app(generator: scryer_application::ImageSubtitleGenerator) -> Self {
        use scryer_application::subtitles::image_input::ImageSubtitleCodec;
        Self {
            provider_type: generator.provider_type,
            codecs: generator
                .codecs
                .into_iter()
                .map(|codec| match codec {
                    ImageSubtitleCodec::Pgs => ImageSubtitleCodecValue::Pgs,
                    ImageSubtitleCodec::Vobsub => ImageSubtitleCodecValue::Vobsub,
                })
                .collect(),
            languages: generator.languages,
        }
    }
}

#[derive(InputObject)]
/// Makes a text subtitle from an image subtitle of a media file, in the
/// background. The result is saved beside the video and never replaces a
/// file.
pub struct StartSubtitleGenerationInput {
    /// The media file the image subtitle belongs to.
    pub media_file_id: ID,
    /// A `sourceId` from `imageSubtitleSources`.
    pub source_id: String,
    /// The subtitle's language code; defaults to the source's own.
    pub language: Option<String>,
}

#[derive(InputObject)]
/// What to re-sync an external subtitle against. With no audio stream and no
/// reference, the default audio track is used. The sync engine tries the
/// audio first and the reference subtitle when the audio does not align.
pub struct SubtitleResyncInput {
    /// External subtitle to re-sync.
    pub external_subtitle_id: ID,
    /// Position in the media file's `audioStreams`; the stream needs a language.
    pub audio_stream: Option<i32>,
    /// Another external subtitle of the same media file to align against.
    pub reference_subtitle_id: Option<ID>,
    /// Position in the media file's `subtitleStreams`: a text track of a
    /// Matroska file to align against. Not with `referenceSubtitleId`.
    pub embedded_subtitle_stream: Option<i32>,
}

#[derive(SimpleObject)]
/// A re-sync worked out by the sync engine. Nothing is written.
pub struct SubtitleResyncPreviewPayload {
    /// External subtitle that was aligned.
    pub external_subtitle_id: ID,
    /// Whether the engine found a new timing.
    pub aligned: bool,
    /// Offset the engine found, in milliseconds.
    pub offset_ms: i32,
    /// Why the engine left the timing alone, such as `weak_alignment`.
    pub skipped_reason: Option<String>,
    /// The re-timed subtitle when the engine aligned it.
    pub preview: Option<SubtitleTextPreviewPayload>,
}

#[derive(InputObject)]
/// A subtitle to save beside a media file. The file goes in the `file`
/// upload; it is saved under Scryer's subtitle name and never replaces a file.
pub struct UploadSubtitleInput {
    /// Media file the subtitle belongs to.
    pub media_file_id: ID,
    /// Subtitle language code.
    pub language: String,
    /// Whether the subtitle is forced.
    #[graphql(default)]
    pub forced: bool,
    /// Whether the subtitle is for hearing-impaired viewers.
    #[graphql(default)]
    pub hearing_impaired: bool,
}

#[derive(SimpleObject)]
/// An uploaded subtitle as saved and recorded.
pub struct UploadSubtitlePayload {
    /// External subtitle record ID.
    pub external_subtitle_id: ID,
    /// Media file the subtitle belongs to.
    pub media_file_id: ID,
    /// Normalized language code.
    pub language: String,
    /// Where the subtitle was saved.
    pub file_path: String,
}

#[derive(InputObject)]
/// A cleanup to put in place of an external subtitle. The old file goes to
/// the recycle bin; with the bin off nothing is changed.
pub struct ApplySubtitleCleanupInput {
    /// External subtitle to clean.
    pub external_subtitle_id: ID,
    /// `contentHash` of the cleanup preview this applies. The apply is
    /// refused when the cleanup would now give anything else.
    pub previewed_content_hash: String,
}

#[derive(InputObject)]
/// A shift to put in place of an external subtitle. The old file goes to the
/// recycle bin; with the bin off nothing is changed.
pub struct ApplySubtitleShiftInput {
    /// External subtitle to shift.
    pub external_subtitle_id: ID,
    /// Milliseconds to move every cue; negative is earlier. At most ten
    /// hours either way.
    pub offset_ms: i32,
    /// `contentHash` of the shift preview this applies. The apply is
    /// refused when the shift would now give anything else.
    pub previewed_content_hash: String,
}

#[derive(InputObject)]
/// A previewed re-sync to put in place.
pub struct ApplySubtitleResyncInput {
    /// The same inputs the preview took.
    pub resync: SubtitleResyncInput,
    /// `contentHash` of the re-sync preview this applies. The apply is
    /// refused when the engine now gives anything else.
    pub previewed_content_hash: String,
}

#[derive(SimpleObject)]
/// An external subtitle after a shift or re-sync was put in place. The
/// record, path and name are unchanged; the old file is in the recycle bin.
pub struct AppliedSubtitlePayload {
    /// External subtitle record ID.
    pub external_subtitle_id: ID,
    /// Where the subtitle is.
    pub file_path: String,
    /// Whether the subtitle's timing was set by the sync engine.
    pub synced: bool,
}

impl AppliedSubtitlePayload {
    pub fn from_record(record: scryer_domain::SubtitleDownload) -> Self {
        Self {
            external_subtitle_id: record.id.into(),
            file_path: record.file_path,
            synced: record.synced,
        }
    }
}

impl SubtitleResyncInput {
    /// The application's request; a negative stream position is refused.
    pub fn to_request(
        &self,
    ) -> Result<
        scryer_application::subtitles::manual::SubtitleResyncRequest,
        scryer_application::AppError,
    > {
        let position = |value: Option<i32>| {
            value
                .map(|value| {
                    usize::try_from(value).map_err(|_| {
                        scryer_application::AppError::validation_refused(
                            scryer_application::error_reasons::subtitles::RESYNC_REFERENCE_INVALID,
                            "a stream position cannot be negative",
                        )
                    })
                })
                .transpose()
        };
        Ok(
            scryer_application::subtitles::manual::SubtitleResyncRequest {
                subtitle_id: self.external_subtitle_id.to_string(),
                audio_stream: position(self.audio_stream)?,
                reference_subtitle_id: self.reference_subtitle_id.as_ref().map(|id| id.to_string()),
                embedded_subtitle_stream: position(self.embedded_subtitle_stream)?,
            },
        )
    }
}

impl SubtitleTextPreviewPayload {
    pub fn from_app(preview: scryer_application::subtitles::manual::SubtitleTextPreview) -> Self {
        Self {
            external_subtitle_id: preview.subtitle_id.into(),
            format: preview.format,
            size_bytes: i32::try_from(preview.size_bytes).unwrap_or(i32::MAX),
            text: preview.text,
            truncated: preview.truncated,
            shifted_cues: preview
                .shifted_cues
                .map(|cues| i32::try_from(cues).unwrap_or(i32::MAX)),
            cleanup_changes: preview
                .cleanup_changes
                .map(|changes| i32::try_from(changes).unwrap_or(i32::MAX)),
            content_hash: preview.content_hash,
        }
    }
}

#[derive(async_graphql::SimpleObject)]
/// Subtitle file downloaded for a media file.
pub struct ExternalSubtitlePayload {
    /// Subtitle record ID.
    pub id: ID,
    /// Media file ID containing the subtitle.
    pub media_file_id: ID,
    /// Title ID owning the media file.
    pub title_id: ID,
    /// Episode ID, or null for movie or series-level subtitles.
    pub episode_id: Option<ID>,
    /// Subtitle source category: `downloaded` (saved from a provider),
    /// `discovered` (found beside the video or uploaded) or `adjusted`
    /// (downloaded, then shifted or re-synced by an operator).
    pub source_kind: String,
    /// Subtitle language code.
    pub language: String,
    /// Subtitle provider, or null when provider metadata is unavailable.
    pub provider: Option<String>,
    /// Provider subtitle file ID, or null when unavailable.
    pub provider_file_id: Option<String>,
    /// Local subtitle file path.
    pub file_path: String,
    /// Provider score, when supplied.
    pub score: Option<i32>,
    /// Provider score as a percentage, when supplied.
    pub score_percent: Option<i32>,
    /// Whether the subtitle is marked for hearing-impaired viewers.
    pub hearing_impaired: bool,
    /// Whether the subtitle is forced.
    pub forced: bool,
    /// Whether the subtitle was translated by an AI system.
    pub ai_translated: bool,
    /// Whether the subtitle was translated by a machine process.
    pub machine_translated: bool,
    /// Provider uploader, or null when unavailable.
    pub uploader: Option<String>,
    /// Provider release information, or null when unavailable.
    pub release_info: Option<String>,
    /// Whether the subtitle timing is synchronized.
    pub synced: bool,
    /// Download time in UTC.
    pub downloaded_at: DateTime<Utc>,
}

#[derive(async_graphql::SimpleObject)]
/// Subtitle provider record blocked for a media file.
pub struct ExternalSubtitleBlocklistEntryPayload {
    /// Blocklist entry ID.
    pub id: ID,
    /// Media file ID affected by the blocklist entry.
    pub media_file_id: ID,
    /// Subtitle provider.
    pub provider: String,
    /// Provider subtitle file ID.
    pub provider_file_id: String,
    /// Blocked subtitle language code.
    pub language: String,
    /// Blocklist reason, or null when none was recorded.
    pub reason: Option<String>,
    /// Creation time in UTC.
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// Title History
// ---------------------------------------------------------------------------

/// A recorded score contribution, including rule attribution and rejections.
#[derive(SimpleObject, Clone)]
pub struct ScoreEvaluationEntryPayload {
    /// Stable scoring rule or contribution code.
    pub code: String,
    /// Signed score difference.
    pub delta: i32,
    /// Contribution category: score_contribution, mandatory_rejection, or final_score_rejection.
    pub kind: String,
    /// Rule name, or null for a built-in contribution.
    pub source: Option<String>,
    /// Rule origin: user or system, or null for a built-in contribution or an
    /// entry recorded before origins were kept.
    pub origin: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// One incumbent file comparison captured at acquisition time.
pub struct HistoryScoreComparisonPayload {
    /// Existing file compared with the candidate at decision time.
    pub file_id: ID,
    /// Episodes covered by the compared file.
    pub episode_ids: Vec<ID>,
    /// Recorded score of the compared incumbent file.
    pub previous_score: i32,
    /// Signed score difference.
    pub delta: Long,
}

#[derive(SimpleObject, Clone)]
/// Immutable scoring evidence from the decision that produced a history event.
pub struct HistoryScoringPayload {
    /// Candidate score recorded at decision time.
    pub candidate_score: i32,
    /// Recorded incumbent score, or null when no single incumbent score applies.
    pub previous_score: Option<i32>,
    /// Signed score difference.
    pub delta: Option<Long>,
    /// Recorded acquisition decision code.
    pub decision_code: String,
    /// Individual incumbent comparisons without aggregating different scores.
    pub comparisons: Vec<HistoryScoreComparisonPayload>,
    /// Contributions and rejections recorded for the candidate.
    pub entries: Vec<ScoreEvaluationEntryPayload>,
    /// The step of the profile's decision order that settled the comparison
    /// with the file it replaced, or null for a first grab and for events
    /// recorded before this was captured.
    pub decided_by: Option<ReleaseDecidingStepValue>,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// One event in a title's acquisition and file history.
pub struct TitleHistoryEventPayload {
    /// Immutable decision-time evidence; absent for legacy events without scores.
    pub scoring: Option<HistoryScoringPayload>,
    /// History event ID.
    pub id: ID,
    /// Title ID associated with the event, or null when the event has no
    /// catalog title behind it: an unlinked grab is recorded against the
    /// release and the indexer, with no catalog title behind it (FR-026).
    pub title_id: Option<ID>,
    /// Title name, or null when no name was available.
    pub title_name: Option<String>,
    /// Poster URL of the title, or null when the title is gone or has no poster.
    pub poster_url: Option<String>,
    /// Library owning the title, or null when the event cannot be attributed.
    pub library_id: Option<ID>,
    /// Media facet, or null when the event is not facet-specific.
    pub facet: Option<MediaFacetValue>,
    /// Bytes imported or upgraded; null for other event types and for events recorded before sizes were captured.
    pub size_bytes: Option<Long>,
    /// Episode ID, or null when not episode-specific.
    pub episode_id: Option<ID>,
    /// Episode IDs affected by the event.
    pub episode_ids: Vec<ID>,
    /// Collection ID, or null when not collection-specific.
    pub collection_id: Option<ID>,
    /// Stable domain event code represented by this history row.
    pub event_type: String,
    /// Kind of actor that caused the event, or null when unknown.
    pub actor_kind: Option<ActorKindValue>,
    /// Acting user ID, or null for non-user actors.
    pub actor_user_id: Option<ID>,
    /// Acting user display name, or null when unavailable.
    pub actor_display_name: Option<String>,
    /// Title as supplied by the source, or null when unavailable.
    pub source_title: Option<String>,
    /// Display title recorded for the event, or null when unavailable.
    pub display_title: Option<String>,
    /// Source system name, or null when unavailable.
    pub source_system: Option<String>,
    /// Source reference, or null when unavailable.
    pub source_ref: Option<String>,
    /// Source provider, or null when unavailable.
    pub source_provider: Option<String>,
    /// Download source locator associated with the event, or null when unavailable.
    pub source_hint: Option<String>,
    /// Quality label, or null when unavailable.
    pub quality: Option<String>,
    /// Download identity, or null when unavailable.
    pub download_id: Option<String>,
    /// Download client ID, or null when unavailable.
    pub client_id: Option<ID>,
    /// Download client name, or null when unavailable.
    pub client_name: Option<String>,
    /// Import job ID, or null when unavailable.
    pub import_id: Option<ID>,
    /// Skip reason, or null when the event was not skipped.
    pub skip_reason: Option<String>,
    /// Whether retrying requires a password.
    pub retry_requires_password: bool,
    /// Failure reason, or null when the event did not fail.
    pub failure_reason: Option<String>,
    /// Stable failure condition separate from the human-readable reason.
    pub failure_reason_code: Option<String>,
    /// Why a failed import could not read its source, or null when that is not
    /// what failed.
    pub import_source_fault: Option<ImportSourceFaultValue>,
    /// Blocklist reason, or null when the event was not blocklisted.
    pub blocklist_reason: Option<String>,
    /// Source file path, or null when unavailable.
    pub source_path: Option<String>,
    /// Destination file path, or null when unavailable.
    pub dest_path: Option<String>,
    /// How each imported file was placed, as the event recorded it.
    #[graphql(skip)]
    pub file_placements: Vec<scryer_domain::ImportFilePlacement>,
    /// The quality profile of the title the event belongs to, when that is an
    /// added quality profile. Null for the main quality profile, for events
    /// with no title, and for a title no longer visible to the caller.
    pub quality_profile: Option<QualityProfileAssignmentPayload>,
    /// The quality profile key the event recorded; main for events recorded
    /// before keys were. Named into `quality_profile` when that is selected.
    #[graphql(skip)]
    pub profile_slot: scryer_domain::ProfileSlot,
    /// Additional event data as JSON, or null when absent.
    pub data_json: Option<Json<serde_json::Value>>,
    /// Time the event occurred in UTC.
    pub occurred_at: DateTime<Utc>,
    /// Time the event record was created in UTC.
    pub created_at: DateTime<Utc>,
}

#[ComplexObject]
impl TitleHistoryEventPayload {
    /// How each file of an import was placed in the library. Null for other
    /// event types and for imports recorded before placements were.
    async fn file_placements(&self) -> Option<Vec<ImportFilePlacementPayload>> {
        (!self.file_placements.is_empty()).then(|| {
            self.file_placements
                .iter()
                .map(ImportFilePlacementPayload::from_domain)
                .collect()
        })
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How an import put a file at its library path.
pub enum ImportPlacementValue {
    /// A hard link to the download's file: both names are one file.
    HardLink,
    /// A copy of the download's file, proven before the import went on.
    Copy,
    /// A copy of the download's file that the file server made on its own
    /// storage, proven before the import went on.
    ServerCopy,
    /// A symbolic link, made because the download's file is itself one.
    Symlink,
    /// The download's file was renamed into place.
    Renamed,
    /// The library already held the file; nothing was placed.
    AlreadyPresent,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Why a file was copied where a hard link was tried.
pub enum ImportLinkFallbackCauseValue {
    /// The hard link call failed with an error that does not say the
    /// destination cannot hold a link.
    Failed,
    /// The destination cannot hold a hard link to the source.
    NotPossible,
    /// A link could not be proven to be the source, so it was not used.
    Unverifiable,
}

#[derive(SimpleObject, Clone)]
/// A hard link that was tried and not used, so the file was copied.
pub struct ImportLinkFallbackPayload {
    /// Why the link was not used.
    pub cause: ImportLinkFallbackCauseValue,
    /// Stable disk reason code for the refusal.
    pub reason: String,
    /// The platform's error number for the failure, or null when the system
    /// gave none.
    pub os_error_code: Option<i32>,
}

#[derive(SimpleObject, Clone)]
/// How one imported file was placed.
pub struct ImportFilePlacementPayload {
    /// Library path the file was placed at.
    pub path: String,
    /// How the file was placed.
    pub placement: ImportPlacementValue,
    /// Set when the file was copied after a hard link was tried.
    pub link_fallback: Option<ImportLinkFallbackPayload>,
}

impl ImportFilePlacementPayload {
    fn from_domain(placement: &scryer_domain::ImportFilePlacement) -> Self {
        use scryer_domain::{ImportLinkFallbackCause, ImportPlacement};
        Self {
            path: placement.path.clone(),
            placement: match placement.placement {
                ImportPlacement::HardLink => ImportPlacementValue::HardLink,
                ImportPlacement::Copy => ImportPlacementValue::Copy,
                ImportPlacement::ServerCopy => ImportPlacementValue::ServerCopy,
                ImportPlacement::Symlink => ImportPlacementValue::Symlink,
                ImportPlacement::Renamed => ImportPlacementValue::Renamed,
                ImportPlacement::AlreadyPresent => ImportPlacementValue::AlreadyPresent,
            },
            link_fallback: placement.link_fallback.as_ref().map(|fallback| {
                ImportLinkFallbackPayload {
                    cause: match fallback.cause {
                        ImportLinkFallbackCause::Failed => ImportLinkFallbackCauseValue::Failed,
                        ImportLinkFallbackCause::NotPossible => {
                            ImportLinkFallbackCauseValue::NotPossible
                        }
                        ImportLinkFallbackCause::Unverifiable => {
                            ImportLinkFallbackCauseValue::Unverifiable
                        }
                    },
                    reason: fallback.reason.clone(),
                    os_error_code: fallback.os_error_code,
                }
            }),
        }
    }
}

#[derive(SimpleObject, Clone)]
/// A page of title history events and pagination state.
pub struct TitleHistoryPagePayload {
    /// Events in the requested page.
    pub items: Vec<TitleHistoryEventPayload>,
    /// Whether more matching events exist after this page.
    pub has_more: bool,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Event types available to title history filters.
pub enum TitleHistoryEventTypeValue {
    /// Title request was created.
    Requested,
    /// Release was accepted for grabbing.
    Grabbed,
    /// Download failed.
    DownloadFailed,
    /// Release was blocklisted.
    Blocklisted,
    /// Download completed.
    DownloadCompleted,
    /// File was imported.
    Imported,
    /// Import failed.
    ImportFailed,
    /// Import was skipped.
    ImportSkipped,
    /// A post-download rule refused the import.
    ImportRejectedByRule,
    /// Existing file was upgraded.
    FileUpgraded,
    /// File was moved to the recycle bin.
    FileRecycled,
    /// File was deleted.
    FileDeleted,
    /// File was restored from the recycle bin.
    FileRestored,
    /// File was renamed.
    FileRenamed,
    /// Title completed a root move or library transfer.
    TitleMoved,
    /// Download was ignored.
    DownloadIgnored,
    /// A successful client listing omitted an accepted download.
    DownloadMissing,
    /// Title or file was rematched.
    Rematched,
    /// Torrent was imported and its client entry retained while it seeds.
    SeedingStarted,
    /// Torrent's seeding obligation was discharged.
    SeedingCompleted,
    /// A subtitle was downloaded, automatically or by hand.
    SubtitleDownloaded,
    /// An automatic subtitle download failed.
    SubtitleFailed,
    /// A subtitle file was deleted.
    SubtitleDeleted,
    /// A subtitle was deleted and its provider file blocklisted.
    SubtitleBlocklisted,
    /// A library file was marked bad.
    MarkedBad,
}

impl TitleHistoryEventTypeValue {
    pub fn into_domain(self) -> TitleHistoryEventType {
        match self {
            Self::Requested => TitleHistoryEventType::Requested,
            Self::Grabbed => TitleHistoryEventType::Grabbed,
            Self::DownloadFailed => TitleHistoryEventType::DownloadFailed,
            Self::Blocklisted => TitleHistoryEventType::Blocklisted,
            Self::DownloadCompleted => TitleHistoryEventType::DownloadCompleted,
            Self::Imported => TitleHistoryEventType::Imported,
            Self::ImportFailed => TitleHistoryEventType::ImportFailed,
            Self::ImportSkipped => TitleHistoryEventType::ImportSkipped,
            Self::ImportRejectedByRule => TitleHistoryEventType::ImportRejectedByRule,
            Self::FileUpgraded => TitleHistoryEventType::FileUpgraded,
            Self::FileRecycled => TitleHistoryEventType::FileRecycled,
            Self::FileDeleted => TitleHistoryEventType::FileDeleted,
            Self::FileRestored => TitleHistoryEventType::FileRestored,
            Self::FileRenamed => TitleHistoryEventType::FileRenamed,
            Self::TitleMoved => TitleHistoryEventType::TitleMoved,
            Self::DownloadIgnored => TitleHistoryEventType::DownloadIgnored,
            Self::DownloadMissing => TitleHistoryEventType::DownloadMissing,
            Self::Rematched => TitleHistoryEventType::Rematched,
            Self::SeedingStarted => TitleHistoryEventType::SeedingStarted,
            Self::SeedingCompleted => TitleHistoryEventType::SeedingCompleted,
            Self::SubtitleDownloaded => TitleHistoryEventType::SubtitleDownloaded,
            Self::SubtitleFailed => TitleHistoryEventType::SubtitleFailed,
            Self::SubtitleDeleted => TitleHistoryEventType::SubtitleDeleted,
            Self::SubtitleBlocklisted => TitleHistoryEventType::SubtitleBlocklisted,
            Self::MarkedBad => TitleHistoryEventType::MarkedBad,
        }
    }
}

#[derive(InputObject)]
/// Filters and pagination controls for title history.
pub struct TitleHistoryFilterInput {
    /// Event types to include, or null for all types.
    pub event_types: Option<Vec<TitleHistoryEventTypeValue>>,
    /// Title IDs to include, or null for all titles.
    pub title_ids: Option<Vec<ID>>,
    /// Library IDs to include, or null for all libraries.
    pub library_ids: Option<Vec<ID>>,
    /// Case-insensitive title search text, or null for no text filter.
    pub title_search: Option<String>,
    /// Download identity to include, or null for all downloads.
    pub download_id: Option<String>,
    /// Episode ID to include, or null for all episodes.
    pub episode_id: Option<ID>,
    /// Season collection ID to include, or null for all collections.
    pub collection_id: Option<ID>,
    /// Whether equivalent events should be grouped.
    pub group_by_event: Option<bool>,
    /// When the event happened, or null for any time.
    pub event_time: Option<TitleHistoryEventTimeInput>,
    /// Who started the event: kept when any matches. A record with no recorded actor counts as `SYSTEM`.
    pub actor_kinds: Option<Vec<ActorKindValue>>,
    /// Who started the event: dropped when any matches.
    pub exclude_actor_kinds: Option<Vec<ActorKindValue>>,
    /// Maximum number of events to return.
    pub limit: Option<i32>,
    /// Number of matching events to skip.
    pub offset: Option<i32>,
}

#[derive(InputObject, Clone)]
/// When a history event happened. Days are whole days on the viewer's clock,
/// set by `utcOffsetMinutes`, or UTC days without it.
pub struct TitleHistoryEventTimeInput {
    /// How days are picked.
    pub operator: TitleCatalogDateOperatorValue,
    /// Day count for the relative operators.
    pub days: Option<i32>,
    /// A `YYYY-MM-DD` day for `BEFORE`, `AFTER` and `BETWEEN`.
    pub date: Option<String>,
    /// The last `YYYY-MM-DD` day for `BETWEEN`.
    pub end_date: Option<String>,
    /// Minutes the viewer's clock is ahead of UTC, so today and each day
    /// start at the viewer's midnight. Less than a day either way.
    pub utc_offset_minutes: Option<i32>,
}
