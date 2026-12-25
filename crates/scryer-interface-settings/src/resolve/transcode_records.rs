use crate::transcode_records::*;
use graphql_turbo::ID;
use scryer_application::transcoding::content::{ContentClassification, ContentType};
use scryer_application::transcoding::jobs::plan::{
    PassPreset, PassRate, PlannedBitDepth, PlannedQuality,
};
use scryer_application::transcoding::record::{
    ArgumentsOrigin, EncoderInput, FfmpegDistribution, FieldsOutcome, FilmRateKept,
    FilmRateOutcome, HdrOutcome, PresetSource, ProfileSnapshot, RecordChoices, RecordExecutor,
    ToolIdentity, TranscodeRecord,
};
use scryer_application::transcoding::tuning::{TuningChange, TuningSkip};
use scryer_interface_media::types::Long;

impl From<ProfileSnapshot> for TranscodeRecordProfilePayload {
    fn from(value: ProfileSnapshot) -> Self {
        Self {
            profile_id: ID(value.profile_id),
            name: value.name,
            kind: value.kind.into(),
            level: value.level.map(Into::into),
            video: value.video.map(Into::into),
            audio: value.audio.map(Into::into),
            expert: value.expert.map(Into::into),
            revision: Long(value.revision),
        }
    }
}

impl From<PlannedQuality> for TranscodeRecordQualityPayload {
    fn from(value: PlannedQuality) -> Self {
        match value {
            PlannedQuality::Preset { preset } => Self {
                kind: TranscodeRecordQualityKind::Preset,
                preset: Some(preset.into()),
                value: None,
            },
            PlannedQuality::Scale { value } => Self {
                kind: TranscodeRecordQualityKind::Scale,
                preset: None,
                value: Some(i32::from(value)),
            },
            PlannedQuality::Factor { value } => Self {
                kind: TranscodeRecordQualityKind::Factor,
                preset: None,
                value: Some(i32::from(value)),
            },
        }
    }
}

impl From<PassRate> for TranscodeRecordRatePayload {
    fn from(value: PassRate) -> Self {
        let (kind, value) = match value {
            PassRate::Crf { value } => (TranscodeRecordRateKind::Crf, i64::from(value)),
            PassRate::Cq { value } => (TranscodeRecordRateKind::Cq, i64::from(value)),
            PassRate::Quality { value } => (TranscodeRecordRateKind::Quality, i64::from(value)),
            PassRate::Bitrate { bits_per_second } => {
                (TranscodeRecordRateKind::Bitrate, i64::from(bits_per_second))
            }
        };
        Self {
            kind,
            value: Long(value),
        }
    }
}

impl From<PresetSource> for TranscodeRecordPresetSource {
    fn from(value: PresetSource) -> Self {
        match value {
            PresetSource::Profile => Self::Profile,
            PresetSource::EffortDefault => Self::EffortDefault,
        }
    }
}

impl From<HdrOutcome> for TranscodeRecordHdr {
    fn from(value: HdrOutcome) -> Self {
        match value {
            HdrOutcome::Sdr => Self::Sdr,
            HdrOutcome::Kept => Self::Kept,
            HdrOutcome::KeptWithoutMetadata => Self::KeptWithoutMetadata,
            HdrOutcome::ToneMapped => Self::ToneMapped,
        }
    }
}

impl From<FieldsOutcome> for TranscodeRecordFields {
    fn from(value: FieldsOutcome) -> Self {
        match value {
            FieldsOutcome::Progressive => Self::Progressive,
            FieldsOutcome::SoftTelecine => Self::SoftTelecine,
            FieldsOutcome::HardTelecine => Self::HardTelecine,
            FieldsOutcome::Interlaced => Self::Interlaced,
            FieldsOutcome::Mixed => Self::Mixed,
            FieldsOutcome::Unknown => Self::Unknown,
        }
    }
}

impl From<FilmRateKept> for TranscodeRecordFilmRateKept {
    fn from(value: FilmRateKept) -> Self {
        match value {
            FilmRateKept::NoFirstFrame => Self::NoFirstFrame,
            FilmRateKept::NoTime => Self::NoTime,
            FilmRateKept::UnevenStep => Self::UnevenStep,
            FilmRateKept::OffRate => Self::OffRate,
            FilmRateKept::Unread => Self::Unread,
            FilmRateKept::OutOfTime => Self::OutOfTime,
            FilmRateKept::Comparison => Self::Comparison,
            FilmRateKept::Unknown => Self::Unknown,
        }
    }
}

impl From<FilmRateOutcome> for TranscodeRecordFilmRatePayload {
    fn from(value: FilmRateOutcome) -> Self {
        let (kind, kept_reason, frame) = match value {
            FilmRateOutcome::Applied => (TranscodeRecordFilmRateKind::Applied, None, None),
            FilmRateOutcome::Kept { why, frame } => (
                TranscodeRecordFilmRateKind::Kept,
                Some(why.into()),
                frame.and_then(|frame| i64::try_from(frame).ok()).map(Long),
            ),
            FilmRateOutcome::Unknown => (TranscodeRecordFilmRateKind::Unknown, None, None),
        };
        Self {
            kind,
            kept_reason,
            frame,
        }
    }
}

impl From<PlannedBitDepth> for TranscodeRecordBitDepth {
    fn from(value: PlannedBitDepth) -> Self {
        match value {
            PlannedBitDepth::Source => Self::Source,
            PlannedBitDepth::Eight => Self::Eight,
            PlannedBitDepth::Ten => Self::Ten,
        }
    }
}

impl From<ContentType> for TranscodeRecordContentType {
    fn from(value: ContentType) -> Self {
        match value {
            ContentType::Anime => Self::Anime,
            ContentType::Animation => Self::Animation,
            ContentType::Action => Self::Action,
            ContentType::Standard => Self::Standard,
        }
    }
}

impl From<ContentClassification> for TranscodeRecordContentPayload {
    fn from(value: ContentClassification) -> Self {
        Self {
            content_type: value.content_type.into(),
            evidence: value
                .evidence
                .iter()
                .map(|kind| kind.code().to_owned())
                .collect(),
        }
    }
}

impl From<TuningChange> for TranscodeRecordTuningChangePayload {
    fn from(value: TuningChange) -> Self {
        Self {
            setting: value.setting,
            before: value.before,
            after: value.after,
            table_version: i32::try_from(value.table_version).unwrap_or(i32::MAX),
        }
    }
}

impl From<TuningSkip> for TranscodeRecordTuningSkipPayload {
    fn from(value: TuningSkip) -> Self {
        Self {
            setting: value.setting,
            reason: value.reason.code().to_owned(),
        }
    }
}

pub(crate) fn preset_words(preset: PassPreset) -> String {
    match preset {
        PassPreset::SvtAv1 { level } => level.to_string(),
        PassPreset::Aom { cpu_used } => cpu_used.to_string(),
        PassPreset::Nvenc { level } => format!("p{level}"),
        PassPreset::X265 { speed } | PassPreset::X264 { speed } => serde_json::to_value(speed)
            .ok()
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_default(),
    }
}

impl From<RecordChoices> for TranscodeRecordChoicesPayload {
    fn from(value: RecordChoices) -> Self {
        Self {
            encoder: value
                .encoder
                .map(|encoder| encoder.ffmpeg_name().to_string()),
            quality: value.quality.map(Into::into),
            rate: value.rate.map(Into::into),
            preset: value.preset.map(preset_words),
            preset_source: value.preset_source.map(Into::into),
            hdr: value.hdr.map(Into::into),
            fields: value.fields.map(Into::into),
            film_rate: value.film_rate.map(Into::into),
            bit_depth: value.bit_depth.map(Into::into),
            source_bit_depth: value.source_bit_depth.map(i32::from),
            notices: value.notices.into_iter().map(Into::into).collect(),
            content: value.content.map(Into::into),
            tuning: value.tuning.into_iter().map(Into::into).collect(),
            tuning_none: value
                .tuning_none
                .as_ref()
                .map(|reason| reason.code().to_owned()),
            tuning_skipped: value.tuning_skipped.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<ArgumentsOrigin> for TranscodeRecordArgumentsOrigin {
    fn from(value: ArgumentsOrigin) -> Self {
        match value {
            ArgumentsOrigin::RunByScryer => Self::RunByScryer,
            ArgumentsOrigin::AwaitingReport => Self::AwaitingReport,
            ArgumentsOrigin::ReportedByWorker => Self::ReportedByWorker,
            ArgumentsOrigin::NotReported => Self::NotReported,
        }
    }
}

impl From<EncoderInput> for TranscodeRecordInputPayload {
    fn from(value: EncoderInput) -> Self {
        Self {
            origin: value.origin.into(),
            arguments: value.arguments,
            refused: value.refused,
            cut: value.cut,
            pass: value.pass,
        }
    }
}

impl From<RecordExecutor> for TranscodeRecordExecutor {
    fn from(value: RecordExecutor) -> Self {
        match value {
            RecordExecutor::ScryerFfmpeg => Self::ScryerFfmpeg,
            RecordExecutor::SshHost => Self::SshHost,
            RecordExecutor::RemoteWorker => Self::RemoteWorker,
        }
    }
}

impl From<FfmpegDistribution> for TranscodeRecordFfmpegDistribution {
    fn from(value: FfmpegDistribution) -> Self {
        match value {
            FfmpegDistribution::ScryerManaged => Self::ScryerManaged,
            FfmpegDistribution::ScryerFork => Self::ScryerFork,
            FfmpegDistribution::Bundled => Self::Bundled,
            FfmpegDistribution::Operator => Self::Operator,
            FfmpegDistribution::Path => Self::Path,
            FfmpegDistribution::Jellyfin => Self::Jellyfin,
            FfmpegDistribution::Unknown => Self::Unknown,
        }
    }
}

impl From<ToolIdentity> for TranscodeRecordToolPayload {
    fn from(value: ToolIdentity) -> Self {
        let (worker_id, worker_name) = value
            .worker
            .map(|worker| (ID(worker.id), worker.name))
            .unzip();
        Self {
            executor: value.executor.into(),
            worker_id,
            worker_name,
            encoder_library: value.encoder_library,
            ffmpeg_version: value.ffmpeg_version,
            ffmpeg_release: value
                .ffmpeg_release
                .map(|release| format!("{}.{}", release.major, release.minor)),
            distribution: value.distribution.into(),
            fork_release_tag: value.fork_release_tag,
            fork_level: value
                .fork_level
                .map(|level| i32::try_from(level).unwrap_or(i32::MAX)),
        }
    }
}

impl From<TranscodeRecord> for TranscodeRecordPayload {
    fn from(value: TranscodeRecord) -> Self {
        Self {
            run: Long(i64::from(value.run)),
            profile: value.profile.into(),
            choices: value.choices.into(),
            input: value.input.map(Into::into),
            tool: value.tool.map(Into::into),
        }
    }
}
