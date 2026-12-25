//! The transcode record: what a transcode was made with.

use async_graphql::{Enum, ID, SimpleObject};
use scryer_application::transcoding::content::{ContentClassification, ContentType};
use scryer_application::transcoding::jobs::plan::{
    PassPreset, PassRate, PlannedBitDepth, PlannedQuality, TranscodePass,
};
use scryer_application::transcoding::record::{
    ArgumentsOrigin, EncoderInput, FfmpegDistribution, FieldsOutcome, FilmRateKept,
    FilmRateOutcome, HdrOutcome, PresetSource, ProfileSnapshot, RecordChoices, RecordExecutor,
    ToolIdentity, TranscodeRecord,
};
use scryer_application::transcoding::tuning::{TuningChange, TuningSkip};
use scryer_interface_media::types::Long;

use crate::transcode_jobs::TranscodeJobNoticePayload;
use crate::transcode_profiles::{
    TranscodeAudioPayload, TranscodeExpert, TranscodeLevelValue, TranscodeProfileKindValue,
    TranscodeQualityPresetValue, TranscodeVideoPayload,
};

/// The profile a transcode was planned from, as it stood when it was queued.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordProfile")]
pub struct TranscodeRecordProfilePayload {
    /// The profile's id.
    profile_id: ID,
    /// Its name then.
    name: String,
    /// Encode, or Remux.
    kind: TranscodeProfileKindValue,
    /// How many settings it exposed; null for Remux.
    level: Option<TranscodeLevelValue>,
    /// Null when the video is copied unchanged.
    video: Option<TranscodeVideoPayload>,
    /// Null when every audio track is copied unchanged.
    audio: Option<TranscodeAudioPayload>,
    /// Its Expert ffmpeg arguments then.
    expert: Option<TranscodeExpert>,
    /// Its revision then.
    revision: Long,
}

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

/// How the profile's quality was given.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordQualityKind")]
pub enum TranscodeRecordQualityKind {
    /// Simple's quality preset.
    Preset,
    /// Intermediate's and Expert's 1 to 10 scale.
    Scale,
    /// An Expert rate factor, used as the encoder's own.
    Factor,
}

/// The quality the profile asked for.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordQuality")]
pub struct TranscodeRecordQualityPayload {
    /// How the quality was given.
    kind: TranscodeRecordQualityKind,
    /// With `PRESET`.
    preset: Option<TranscodeQualityPresetValue>,
    /// With `SCALE` and `FACTOR`.
    value: Option<i32>,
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

/// The encoder's rate control.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordRateKind")]
pub enum TranscodeRecordRateKind {
    /// A constant rate factor.
    Crf,
    /// A constant quantizer.
    Cq,
    /// A hardware encoder's own constant quality, on its own scale.
    Quality,
    /// A target bit rate, in bits per second.
    Bitrate,
}

/// The profile's quality in the chosen encoder's own rate control.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordRate")]
pub struct TranscodeRecordRatePayload {
    /// The rate control.
    kind: TranscodeRecordRateKind,
    /// Its value: the factor, the quantizer, or bits per second.
    value: Long,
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

/// Where a speed preset came from.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordPresetSource")]
pub enum TranscodeRecordPresetSource {
    /// The Expert profile named it.
    Profile,
    /// The encoder's default for the profile's effort.
    EffortDefault,
}

impl From<PresetSource> for TranscodeRecordPresetSource {
    fn from(value: PresetSource) -> Self {
        match value {
            PresetSource::Profile => Self::Profile,
            PresetSource::EffortDefault => Self::EffortDefault,
        }
    }
}

/// What became of the source's HDR.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordHdr")]
pub enum TranscodeRecordHdr {
    /// The source is not HDR.
    Sdr,
    /// The HDR picture and its metadata are written.
    Kept,
    /// The HDR picture is kept; the encoder does not write the source's
    /// mastering metadata.
    KeptWithoutMetadata,
    /// The HDR picture is converted to SDR; its Dolby Vision and HDR
    /// metadata are dropped.
    ToneMapped,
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

/// What the worker's samples of the source's pictures found, and so what
/// the encode did with its fields.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordFields")]
pub enum TranscodeRecordFields {
    /// Whole frames: nothing was done.
    Progressive,
    /// Film flagged for 3:2 pulldown: its frames are whole. `filmRate` says
    /// what became of its rate; when that is null, nothing was done.
    SoftTelecine,
    /// Film with the pulldown in its pictures: inverse telecined to film
    /// rate.
    HardTelecine,
    /// Interlaced video: deinterlaced at field rate.
    Interlaced,
    /// Telecined film and interlaced video, or too little to tell:
    /// deinterlaced at field rate.
    Mixed,
    /// A class this version does not know.
    Unknown,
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

/// Whether film flagged for 3:2 pulldown was given film's rate.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordFilmRateKind")]
pub enum TranscodeRecordFilmRateKind {
    /// Every frame fits film's rate, and the encode has it.
    Applied,
    /// The encode kept the source's own times.
    Kept,
    /// An outcome this version does not know.
    Unknown,
}

/// Why flagged film kept its own times.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordFilmRateKept")]
pub enum TranscodeRecordFilmRateKept {
    /// The source's first frame has no time to count from.
    NoFirstFrame,
    /// A frame has no time.
    NoTime,
    /// A frame is not shown for 2 or 3 fields.
    UnevenStep,
    /// A frame is too far from where film's rate would put it.
    OffRate,
    /// ffmpeg gave no frame times that read.
    Unread,
    /// Reading every frame's time took longer than the worker allows.
    OutOfTime,
    /// The pass was a comparison, which keeps its copy's times.
    Comparison,
    /// A reason this version does not know.
    Unknown,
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

/// What became of film flagged for 3:2 pulldown when the run asked its
/// worker for film's rate.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordFilmRate")]
pub struct TranscodeRecordFilmRatePayload {
    /// What became of its rate.
    kind: TranscodeRecordFilmRateKind,
    /// Why the source's times were kept; null otherwise.
    kept_reason: Option<TranscodeRecordFilmRateKept>,
    /// The frame that decided it, counted from 0; null when no one frame
    /// did.
    frame: Option<Long>,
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

/// The depth an encode writes.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordBitDepth")]
pub enum TranscodeRecordBitDepth {
    /// The source's own depth.
    Source,
    /// 8 bits.
    Eight,
    /// 10 bits.
    Ten,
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

/// The kind of picture a title was classified as, for choosing encoder
/// settings.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordContentType")]
pub enum TranscodeRecordContentType {
    /// Japanese-style 2D animation.
    Anime,
    /// Other animation, mostly 3D rendered.
    Animation,
    /// Live action with fast motion.
    Action,
    /// Everything else.
    Standard,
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

/// The title's content type, read when the transcode was queued.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordContent")]
pub struct TranscodeRecordContentPayload {
    /// The content type.
    content_type: TranscodeRecordContentType,
    /// The codes of what decided it, as `TRANSCODE_CONTENT_FACET_ANIME`.
    evidence: Vec<String>,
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

/// An encoder setting chosen for the title's content type.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordTuningChange")]
pub struct TranscodeRecordTuningChangePayload {
    /// The setting's stable name, as `x265.tune`.
    setting: String,
    /// Its value before; null when the pass left it to the encoder.
    before: Option<String>,
    /// Its value as the encoder spells it.
    after: String,
    /// The version of the table the change came from.
    table_version: i32,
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

/// A setting chosen for the content type that the run left out.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordTuningSkip")]
pub struct TranscodeRecordTuningSkipPayload {
    /// The setting's stable name, as `svtav1.variance-boost-strength`.
    setting: String,
    /// Why it was left out, as `TRANSCODE_TUNING_NOT_SCRYER_FFMPEG`.
    reason: String,
}

impl From<TuningSkip> for TranscodeRecordTuningSkipPayload {
    fn from(value: TuningSkip) -> Self {
        Self {
            setting: value.setting,
            reason: value.reason.code().to_owned(),
        }
    }
}

/// The choices Scryer made that the profile did not spell out.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordChoices")]
pub struct TranscodeRecordChoicesPayload {
    /// ffmpeg's name for the encoder chosen for the run, as `libsvtav1`;
    /// null before a run starts or when the video is copied.
    encoder: Option<String>,
    /// The quality the profile asked for.
    quality: Option<TranscodeRecordQualityPayload>,
    /// That quality in the chosen encoder's rate control.
    rate: Option<TranscodeRecordRatePayload>,
    /// The speed preset in the encoder's own words, as `4` or `slow`.
    preset: Option<String>,
    /// Where the preset came from.
    preset_source: Option<TranscodeRecordPresetSource>,
    /// What became of the source's HDR.
    hdr: Option<TranscodeRecordHdr>,
    /// What the worker found the source's pictures to be when it sampled
    /// them, and so what the encode did with its fields; null when it did
    /// not sample them.
    fields: Option<TranscodeRecordFields>,
    /// Whether film flagged for 3:2 pulldown was given film's rate; null
    /// when the source was not such film or the run did not ask.
    film_rate: Option<TranscodeRecordFilmRatePayload>,
    /// The depth the encode writes.
    bit_depth: Option<TranscodeRecordBitDepth>,
    /// The source's depth, when the analysis read it.
    source_bit_depth: Option<i32>,
    /// What the output will not carry from the source.
    notices: Vec<TranscodeJobNoticePayload>,
    /// The title's content type; null when its title was not found.
    content: Option<TranscodeRecordContentPayload>,
    /// The encoder settings chosen for the content type.
    tuning: Vec<TranscodeRecordTuningChangePayload>,
    /// The code saying why no setting was chosen for the content type, as
    /// `TRANSCODE_TUNING_NONE_FOR_CONTENT`; null when one was, or before a
    /// run starts.
    tuning_none: Option<String>,
    /// Settings chosen for the content type but left out of the run, each
    /// with the code saying why.
    tuning_skipped: Vec<TranscodeRecordTuningSkipPayload>,
}

fn preset_words(preset: PassPreset) -> String {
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

/// Where the recorded arguments come from.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordArgumentsOrigin")]
pub enum TranscodeRecordArgumentsOrigin {
    /// Scryer built them and ran ffmpeg with them.
    RunByScryer,
    /// A remote worker builds its own command and has not reported it yet.
    AwaitingReport,
    /// The worker reported the arguments it ran.
    ReportedByWorker,
    /// The run ended and the worker reported no arguments; its ffmpeg is
    /// not known.
    NotReported,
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

/// What the encoder was given.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordInput", complex)]
pub struct TranscodeRecordInputPayload {
    /// Where the arguments come from.
    origin: TranscodeRecordArgumentsOrigin,
    /// ffmpeg's arguments without the program name, with `<source>` for the
    /// source and devices by id; null until the run's arguments are known,
    /// or when none could be built.
    arguments: Option<Vec<String>>,
    /// The command builder's code when it refused the pass.
    refused: Option<String>,
    /// Arguments or the pass were left out or shortened past the link's
    /// bounds.
    cut: bool,
    #[graphql(skip)]
    pass: Option<TranscodePass>,
}

#[async_graphql::ComplexObject]
impl TranscodeRecordInputPayload {
    /// The pass the executor was sent, as JSON; null when it was too large
    /// to keep.
    async fn pass_json(&self) -> Option<String> {
        self.pass
            .as_ref()
            .and_then(|pass| scryer_codec::json::to_string_pretty(pass).ok())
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

/// Which kind of executor ran the pass.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordExecutor")]
pub enum TranscodeRecordExecutor {
    /// Scryer's own managed ffmpeg.
    ScryerFfmpeg,
    /// An SSH host Scryer runs ffmpeg on.
    SshHost,
    /// A remote transcode worker.
    RemoteWorker,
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

/// Which ffmpeg build ran the pass.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeRecordFfmpegDistribution")]
pub enum TranscodeRecordFfmpegDistribution {
    /// The scryer-ffmpeg release Scryer installed and manages.
    ScryerManaged,
    /// A scryer-ffmpeg build on a worker or host.
    ScryerFork,
    /// Shipped in the worker's container.
    Bundled,
    /// A binary the operator named.
    Operator,
    /// Found on the executor's search path.
    Path,
    /// Jellyfin's ffmpeg build.
    Jellyfin,
    /// The executor did not say.
    Unknown,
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

/// The tools that ran the pass.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordTool")]
pub struct TranscodeRecordToolPayload {
    /// The kind of executor.
    executor: TranscodeRecordExecutor,
    /// The id of the worker that ran it, which may since have been removed.
    /// Null for a run from before Scryer kept it.
    worker_id: Option<ID>,
    /// The worker's name when it ran it. Null for a run from before Scryer
    /// kept it.
    worker_name: Option<String>,
    /// ffmpeg's name for the video encoder library, as `libsvtav1`.
    encoder_library: Option<String>,
    /// ffmpeg's version line as the executor reported it.
    ffmpeg_version: Option<String>,
    /// The ffmpeg release, as `8.1`.
    ffmpeg_release: Option<String>,
    /// Which ffmpeg build ran it.
    distribution: TranscodeRecordFfmpegDistribution,
    /// The scryer-ffmpeg release tag, as `n9.1-scryer.3`.
    fork_release_tag: Option<String>,
    /// The fix level of a scryer-ffmpeg build.
    fork_level: Option<i32>,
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

/// What a transcode was made with: the profile as it was queued, the
/// choices Scryer made, the encoder's input and the tools that ran it.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecord")]
pub struct TranscodeRecordPayload {
    /// The job's run the record was written for; 0 before the first.
    run: Long,
    /// The profile as it was queued.
    profile: TranscodeRecordProfilePayload,
    /// The choices Scryer made.
    choices: TranscodeRecordChoicesPayload,
    /// Null until a run starts.
    input: Option<TranscodeRecordInputPayload>,
    /// Null until a run starts.
    tool: Option<TranscodeRecordToolPayload>,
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
