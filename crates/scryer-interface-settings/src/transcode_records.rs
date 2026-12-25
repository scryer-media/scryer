//! The transcode record: what a transcode was made with.
use crate::resolve::*;
use crate::transcode_jobs::TranscodeJobNoticePayload;
use crate::transcode_profiles::{
    TranscodeAudioPayload, TranscodeExpert, TranscodeLevelValue, TranscodeProfileKindValue,
    TranscodeQualityPresetValue, TranscodeVideoPayload,
};
use graphql_turbo::{Enum, ID, SimpleObject};
use scryer_interface_media::types::Long;

/// The profile a transcode was planned from, as it stood when it was queued.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordProfile")]
pub struct TranscodeRecordProfilePayload {
    /// The profile's id.
    pub(crate) profile_id: ID,
    /// Its name then.
    pub(crate) name: String,
    /// Encode, or Remux.
    pub(crate) kind: TranscodeProfileKindValue,
    /// How many settings it exposed; null for Remux.
    pub(crate) level: Option<TranscodeLevelValue>,
    /// Null when the video is copied unchanged.
    pub(crate) video: Option<TranscodeVideoPayload>,
    /// Null when every audio track is copied unchanged.
    pub(crate) audio: Option<TranscodeAudioPayload>,
    /// Its Expert ffmpeg arguments then.
    pub(crate) expert: Option<TranscodeExpert>,
    /// Its revision then.
    pub(crate) revision: Long,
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
    pub(crate) kind: TranscodeRecordQualityKind,
    /// With `PRESET`.
    pub(crate) preset: Option<TranscodeQualityPresetValue>,
    /// With `SCALE` and `FACTOR`.
    pub(crate) value: Option<i32>,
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
    pub(crate) kind: TranscodeRecordRateKind,
    /// Its value: the factor, the quantizer, or bits per second.
    pub(crate) value: Long,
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

/// The title's content type, read when the transcode was queued.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordContent")]
pub struct TranscodeRecordContentPayload {
    /// The content type.
    pub(crate) content_type: TranscodeRecordContentType,
    /// The codes of what decided it, as `TRANSCODE_CONTENT_FACET_ANIME`.
    pub(crate) evidence: Vec<String>,
}

/// An encoder setting chosen for the title's content type.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordTuningChange")]
pub struct TranscodeRecordTuningChangePayload {
    /// The setting's stable name, as `x265.tune`.
    pub(crate) setting: String,
    /// Its value before; null when the pass left it to the encoder.
    pub(crate) before: Option<String>,
    /// Its value as the encoder spells it.
    pub(crate) after: String,
    /// The version of the table the change came from.
    pub(crate) table_version: i32,
}

/// A setting chosen for the content type that the run left out.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordTuningSkip")]
pub struct TranscodeRecordTuningSkipPayload {
    /// The setting's stable name, as `svtav1.variance-boost-strength`.
    pub(crate) setting: String,
    /// Why it was left out, as `TRANSCODE_TUNING_NOT_SCRYER_FFMPEG`.
    pub(crate) reason: String,
}

/// The choices Scryer made that the profile did not spell out.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordChoices")]
pub struct TranscodeRecordChoicesPayload {
    /// ffmpeg's name for the encoder chosen for the run, as `libsvtav1`;
    /// null before a run starts or when the video is copied.
    pub(crate) encoder: Option<String>,
    /// The quality the profile asked for.
    pub(crate) quality: Option<TranscodeRecordQualityPayload>,
    /// That quality in the chosen encoder's rate control.
    pub(crate) rate: Option<TranscodeRecordRatePayload>,
    /// The speed preset in the encoder's own words, as `4` or `slow`.
    pub(crate) preset: Option<String>,
    /// Where the preset came from.
    pub(crate) preset_source: Option<TranscodeRecordPresetSource>,
    /// What became of the source's HDR.
    pub(crate) hdr: Option<TranscodeRecordHdr>,
    /// What the worker found the source's pictures to be when it sampled
    /// them, and so what the encode did with its fields; null when it did
    /// not sample them.
    pub(crate) fields: Option<TranscodeRecordFields>,
    /// Whether film flagged for 3:2 pulldown was given film's rate; null
    /// when the source was not such film or the run did not ask.
    pub(crate) film_rate: Option<TranscodeRecordFilmRatePayload>,
    /// The depth the encode writes.
    pub(crate) bit_depth: Option<TranscodeRecordBitDepth>,
    /// The source's depth, when the analysis read it.
    pub(crate) source_bit_depth: Option<i32>,
    /// What the output will not carry from the source.
    pub(crate) notices: Vec<TranscodeJobNoticePayload>,
    /// The title's content type; null when its title was not found.
    pub(crate) content: Option<TranscodeRecordContentPayload>,
    /// The encoder settings chosen for the content type.
    pub(crate) tuning: Vec<TranscodeRecordTuningChangePayload>,
    /// The code saying why no setting was chosen for the content type, as
    /// `TRANSCODE_TUNING_NONE_FOR_CONTENT`; null when one was, or before a
    /// run starts.
    pub(crate) tuning_none: Option<String>,
    /// Settings chosen for the content type but left out of the run, each
    /// with the code saying why.
    pub(crate) tuning_skipped: Vec<TranscodeRecordTuningSkipPayload>,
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

/// What the encoder was given.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordInput", complex)]
pub struct TranscodeRecordInputPayload {
    /// Where the arguments come from.
    pub(crate) origin: TranscodeRecordArgumentsOrigin,
    /// ffmpeg's arguments without the program name, with `<source>` for the
    /// source and devices by id; null until the run's arguments are known,
    /// or when none could be built.
    pub(crate) arguments: Option<Vec<String>>,
    /// The command builder's code when it refused the pass.
    pub(crate) refused: Option<String>,
    /// Arguments or the pass were left out or shortened past the link's
    /// bounds.
    pub(crate) cut: bool,
    #[cfg(feature = "resolvers")]
    #[graphql(skip)]
    pub(crate) pass: Option<TranscodePass>,
}

#[graphql_turbo::ComplexObject]
impl TranscodeRecordInputPayload {
    /// The pass the executor was sent, as JSON; null when it was too large
    /// to keep.
    async fn pass_json(&self) -> Option<String> {
        self.pass
            .as_ref()
            .and_then(|pass| scryer_codec::json::to_string_pretty(pass).ok())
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

/// The tools that ran the pass.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordTool")]
pub struct TranscodeRecordToolPayload {
    /// The kind of executor.
    pub(crate) executor: TranscodeRecordExecutor,
    /// The id of the worker that ran it, which may since have been removed.
    /// Null for a run from before Scryer kept it.
    pub(crate) worker_id: Option<ID>,
    /// The worker's name when it ran it. Null for a run from before Scryer
    /// kept it.
    pub(crate) worker_name: Option<String>,
    /// ffmpeg's name for the video encoder library, as `libsvtav1`.
    pub(crate) encoder_library: Option<String>,
    /// ffmpeg's version line as the executor reported it.
    pub(crate) ffmpeg_version: Option<String>,
    /// The ffmpeg release, as `8.1`.
    pub(crate) ffmpeg_release: Option<String>,
    /// Which ffmpeg build ran it.
    pub(crate) distribution: TranscodeRecordFfmpegDistribution,
    /// The scryer-ffmpeg release tag, as `n9.1-scryer.3`.
    pub(crate) fork_release_tag: Option<String>,
    /// The fix level of a scryer-ffmpeg build.
    pub(crate) fork_level: Option<i32>,
}

/// What a transcode was made with: the profile as it was queued, the
/// choices Scryer made, the encoder's input and the tools that ran it.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecord")]
pub struct TranscodeRecordPayload {
    /// The job's run the record was written for; 0 before the first.
    pub(crate) run: Long,
    /// The profile as it was queued.
    pub(crate) profile: TranscodeRecordProfilePayload,
    /// The choices Scryer made.
    pub(crate) choices: TranscodeRecordChoicesPayload,
    /// Null until a run starts.
    pub(crate) input: Option<TranscodeRecordInputPayload>,
    /// Null until a run starts.
    pub(crate) tool: Option<TranscodeRecordToolPayload>,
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

/// What became of film flagged for 3:2 pulldown when the run asked its
/// worker for film's rate.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeRecordFilmRate")]
pub struct TranscodeRecordFilmRatePayload {
    /// What became of its rate.
    pub(crate) kind: TranscodeRecordFilmRateKind,
    /// Why the source's times were kept; null otherwise.
    pub(crate) kept_reason: Option<TranscodeRecordFilmRateKept>,
    /// The frame that decided it, counted from 0; null when no one frame
    /// did.
    pub(crate) frame: Option<Long>,
}
