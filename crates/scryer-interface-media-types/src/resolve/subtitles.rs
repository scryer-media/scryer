use crate::types::subtitles::*;
use scryer_domain::TitleHistoryEventType;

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
                            scryer_application::SubtitleReason::ResyncReferenceInvalid,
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

impl From<scryer_application::subtitles::sync::SyncSkipReason> for SubtitleSyncSkipReasonValue {
    fn from(reason: scryer_application::subtitles::sync::SyncSkipReason) -> Self {
        use scryer_application::subtitles::sync::SyncSkipReason;
        match reason {
            SyncSkipReason::Disabled => Self::Disabled,
            SyncSkipReason::ForcedSubtitle => Self::ForcedSubtitle,
            SyncSkipReason::ScoreAboveThreshold => Self::ScoreAboveThreshold,
            SyncSkipReason::SubtitleSyncPluginNotInstalled => Self::SubtitleSyncPluginNotInstalled,
            SyncSkipReason::SubtitleSyncPluginRequired => Self::SubtitleSyncPluginRequired,
            SyncSkipReason::UnsupportedSubtitleFormat => Self::UnsupportedSubtitleFormat,
            SyncSkipReason::AudioDecodeFailed => Self::AudioDecodeFailed,
            SyncSkipReason::NotEnoughReferenceSpans => Self::NotEnoughReferenceSpans,
            SyncSkipReason::WeakAlignment => Self::WeakAlignment,
            SyncSkipReason::LowAlignmentConsistency => Self::LowAlignmentConsistency,
            SyncSkipReason::OffsetExceedsMaximum => Self::OffsetExceedsMaximum,
            SyncSkipReason::OffsetTooSmall => Self::OffsetTooSmall,
        }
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

impl ImportFilePlacementPayload {
    pub(crate) fn from_domain(placement: &scryer_domain::ImportFilePlacement) -> Self {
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
