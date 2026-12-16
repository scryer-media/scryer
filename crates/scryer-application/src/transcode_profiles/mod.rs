//! Saved transcode profiles, and the choice a quality profile makes of one.
//!
//! A transcode profile is one of two kinds. An Encode profile says how a file
//! is re-encoded: which encoder, at which level of detail the profile was
//! written, and what happens to its video and its audio, or at Expert the
//! ffmpeg arguments for each. A Remux profile copies a Blu-ray disc's title
//! into one Matroska file and changes nothing else; it applies to discs only.
//! A quality profile may name one, with a choice to keep or delete the
//! original. This module stores and validates both; nothing here runs an
//! encode, and the keep-or-delete choice is a stored setting only.

pub mod arguments_test;
pub mod not_carried_out;
pub mod refusal;

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_transcode_command::codes::Refusal as GuardRefusal;
use scryer_transcode_command::expert;
use serde::{Deserialize, Serialize};

use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

/// The longest name a transcode profile may have, in characters.
pub const NAME_MAX_CHARS: usize = 100;
/// The video quality scale offered at Intermediate and Expert.
pub const QUALITY_SCALE: std::ops::RangeInclusive<u8> = 1..=10;
/// The audio bitrates per channel offered at Intermediate and Expert, in kbit/s.
pub const AUDIO_BITRATES_PER_CHANNEL_KBPS: &[u16] = &[32, 48, 64, 80, 96, 128, 160];

/// Where a profile's encode runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeEncoder {
    /// rav1e, in the Scryer process. AV1 only.
    InScryer,
    /// ffmpeg on a remote worker. AV1 or HEVC.
    RemoteWorker,
}

/// What a profile does with the files it is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeProfileKind {
    /// Re-encodes the video, the audio, or both, at the profile's level.
    Encode,
    /// Copies a Blu-ray disc's title into one Matroska file, every stream
    /// in its original codec. Any other file gets no job.
    Remux,
}

/// How much of the encoder an Encode profile exposes. It belongs to the
/// profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeLevel {
    Simple,
    Intermediate,
    Expert,
}

/// What a quality profile does with the file a transcode was made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranscodeOriginal {
    Keep,
    Delete,
}

macro_rules! stored_tokens {
    ($name:ident { $($variant:ident => $token:literal),+ $(,)? }) => {
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The token this value is stored as.
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $token),+
                }
            }

            /// Reads a stored token back; `None` for a token this build does
            /// not write.
            pub fn from_stored(value: &str) -> Option<Self> {
                match value {
                    $($token => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

stored_tokens!(TranscodeEncoder { InScryer => "in_scryer", RemoteWorker => "remote_worker" });
stored_tokens!(TranscodeProfileKind { Encode => "encode", Remux => "remux" });

impl TranscodeEncoder {
    /// Whether the encode runs on Scryer's own hardware.
    pub fn runs_on_this_host(self) -> bool {
        match self {
            Self::InScryer => true,
            Self::RemoteWorker => false,
        }
    }

    /// Whether Scryer can run this encoder's jobs. Encoding in Scryer is to
    /// be done in a future phase: the choice is kept in the model and is
    /// offered to no profile until then.
    pub fn is_built(self) -> bool {
        match self {
            Self::InScryer => false,
            Self::RemoteWorker => true,
        }
    }
}

/// The encoders a new profile may name: those Scryer can run.
pub fn encoders_offered() -> Vec<TranscodeEncoder> {
    TranscodeEncoder::ALL
        .iter()
        .copied()
        .filter(|encoder| encoder.is_built())
        .collect()
}

/// Refuse a profile that newly names an encoder Scryer cannot run. `saved`
/// is the encoder the profile already has, which it may keep.
fn ensure_encoder_offered(
    encoder: TranscodeEncoder,
    saved: Option<TranscodeEncoder>,
) -> AppResult<()> {
    if saved == Some(encoder) || encoders_offered().contains(&encoder) {
        return Ok(());
    }
    Err(refused(
        refusal::ENCODER_NOT_AVAILABLE_ON_HOST,
        "encoder",
        "Encoding in Scryer is not available yet; choose an encoder that runs remotely.",
    ))
}

/// A machine this instance encodes on, as the video choices name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodingMachine {
    /// Its worker id.
    pub id: String,
    /// Its worker name.
    pub name: String,
}

/// What this instance's machines can encode in one video format, by the
/// ids of the machines whose last check-in reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoFormatChoice {
    pub format: TranscodeVideoFormat,
    /// Machines with a software encoder for it.
    pub software: Vec<String>,
    /// Machines with a hardware encoder for it that passed its probe.
    pub hardware: Vec<String>,
    /// The hardware encoders, by ffmpeg name, that some machine has for it.
    pub hardware_encoders: Vec<&'static str>,
}

/// The video formats and hardware a profile is offered, from the last
/// check-in of every machine this instance encodes on, connected or not.
/// `machines` is empty while none has checked in; every choice is then
/// offered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeVideoChoices {
    pub machines: Vec<EncodingMachine>,
    pub formats: Vec<VideoFormatChoice>,
}

/// Build the video choices from the workers' records.
pub fn video_choices(
    workers: &[crate::transcoding::workers::TranscodeWorker],
) -> TranscodeVideoChoices {
    use crate::transcoding::jobs::plan::{PlannedEncoder, worker_offers};
    let reporting: Vec<_> = workers
        .iter()
        .filter(|worker| worker.revoked_at.is_none())
        .filter_map(|worker| worker.check_in.as_ref().map(|check_in| (worker, check_in)))
        .collect();
    let formats = [TranscodeVideoFormat::Av1, TranscodeVideoFormat::Hevc]
        .into_iter()
        .map(|format| {
            let encoders = || {
                PlannedEncoder::ALL
                    .into_iter()
                    .filter(move |encoder| encoder.format() == format)
            };
            let machines_with = |software: bool| -> Vec<String> {
                reporting
                    .iter()
                    .filter(|(_, check_in)| {
                        encoders()
                            .filter(|encoder| encoder.is_software() == software)
                            .any(|encoder| worker_offers(check_in, encoder))
                    })
                    .map(|(worker, _)| worker.id.clone())
                    .collect()
            };
            VideoFormatChoice {
                format,
                software: machines_with(true),
                hardware: machines_with(false),
                hardware_encoders: encoders()
                    .filter(|encoder| !encoder.is_software())
                    .filter(|encoder| {
                        reporting
                            .iter()
                            .any(|(_, check_in)| worker_offers(check_in, *encoder))
                    })
                    .map(PlannedEncoder::ffmpeg_name)
                    .collect(),
            }
        })
        .collect();
    TranscodeVideoChoices {
        machines: reporting
            .iter()
            .map(|(worker, _)| EncodingMachine {
                id: worker.id.clone(),
                name: worker.name.clone(),
            })
            .collect(),
        formats,
    }
}
stored_tokens!(TranscodeLevel {
    Simple => "simple",
    Intermediate => "intermediate",
    Expert => "expert",
});
stored_tokens!(TranscodeOriginal { Keep => "keep", Delete => "delete" });

/// The video format an encode produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeVideoFormat {
    Av1,
    Hevc,
}

/// The picture size an encode produces. It never scales up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeResolution {
    SameAsSource,
    P2160,
    P1080,
    P720,
    P480,
}

/// A named quality, the choice Simple offers for video and for audio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeQualityPreset {
    High,
    Balanced,
    SmallFile,
}

/// What an encode does with HDR.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeHdr {
    /// Simple's rule: converted to SDR when scaled below 2160p, kept otherwise.
    Automatic,
    ToSdr,
    Keep,
    KeepDropDolbyVision,
}

/// The bit depth an encode produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeBitDepth {
    Ten,
    Eight,
    SameAsSource,
}

/// How much time the encoder spends for a better result.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeEffort {
    Slow,
    Normal,
    Fast,
}

/// Which hardware a remote worker encodes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeHardware {
    /// The worker's GPU when it has one, its CPU otherwise.
    PreferGpu,
    GpuOnly,
    CpuOnly,
}

/// What a profile does with audio when it converts audio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeAudioAction {
    ConvertEveryTrack,
    AddStereoTrack,
}

/// The audio format an encode produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeAudioFormat {
    Opus,
    Aac,
}

/// The channel layout converted audio gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeAudioChannels {
    Stereo,
    SameAsSource,
    Surround51,
}

/// What an encode does with lossless audio tracks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeLosslessAudio {
    Keep,
    Convert,
}

/// Which audio tracks an encode keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeAudioLanguages {
    All,
    OriginalAndUser,
}

/// rav1e's tuning target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rav1eTune {
    Psnr,
    Psychovisual,
}

/// The largest rate-control buffer a planned encode is given, kbit.
pub const MAX_RATE_BUFFER_KBITS: u32 = 4_000_000;

/// rav1e's settings, named, for an Expert in-Scryer profile.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rav1eSettings {
    pub speed: Option<u8>,
    pub quantizer: Option<u8>,
    pub tiles: Option<u16>,
    pub min_keyframe_interval: Option<u32>,
    pub max_keyframe_interval: Option<u32>,
    pub tune: Option<Rav1eTune>,
    pub film_grain: Option<u8>,
    pub low_latency: bool,
}

/// An Expert profile's own ffmpeg arguments, one text for the video and one
/// for the audio, split and checked by [`check_expert_side`]. A
/// side left out copies that side's streams.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TranscodeExpert {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_arguments: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_arguments: Option<String>,
}

impl TranscodeExpert {
    /// The path of each text in the profile input.
    pub const VIDEO_FIELD: &'static str = "expert.videoArguments";
    pub const AUDIO_FIELD: &'static str = "expert.audioArguments";

    /// The video arguments, split and checked; empty when the video is
    /// copied.
    pub fn video(&self) -> AppResult<Vec<String>> {
        check_expert_side(
            self.video_arguments.as_deref(),
            expert::Side::Video,
            Self::VIDEO_FIELD,
        )
    }

    /// The audio arguments, split and checked; empty when every audio
    /// track is copied.
    pub fn audio(&self) -> AppResult<Vec<String>> {
        check_expert_side(
            self.audio_arguments.as_deref(),
            expert::Side::Audio,
            Self::AUDIO_FIELD,
        )
    }

    fn is_empty(&self) -> bool {
        self.video_arguments.is_none() && self.audio_arguments.is_none()
    }
}

/// One side's Expert argument text split and checked by the transcode
/// command's own guard ([`expert::split`], [`expert::check`]): the same
/// check every pass makes before it runs. Empty when the text is absent
/// (the side is copied). A refusal carries the guard's `GUARD_EXPERT_*`
/// code, with `field`, and the `argument` and `accepted` facts when the
/// guard names them.
pub fn check_expert_side(
    text: Option<&str>,
    side: expert::Side,
    field: &'static str,
) -> AppResult<Vec<String>> {
    let Some(text) = text else {
        return Ok(Vec::new());
    };
    let arguments = expert::split(text).map_err(|refused| expert_refusal(&refused, field))?;
    expert::check(&arguments, side).map_err(|refused| expert_refusal(&refused, field))?;
    Ok(arguments)
}

/// The guard's refusal of Expert argument text as an application refusal
/// naming the profile field it was written in.
pub fn expert_refusal(refused: &GuardRefusal, field: &'static str) -> AppError {
    let mut facts = vec![RefusalFact::new(refusal::FIELD_FACT, field)];
    facts.extend(guard_facts(refused));
    AppError::validation_refused_with_facts(
        refused.code,
        format!("The ffmpeg arguments are refused: {}.", refused.detail),
        facts,
    )
}

/// The argument a guard refusal names and the spelling to use instead, as
/// the `argument` and `accepted` facts, when it names them.
pub fn guard_facts(refused: &GuardRefusal) -> Vec<RefusalFact> {
    let mut facts = Vec::new();
    if let Some(argument) = refused.argument.as_deref() {
        facts.push(RefusalFact::new(refusal::ARGUMENT_FACT, argument));
    }
    if let Some(accepted) = refused.accepted {
        facts.push(RefusalFact::new(refusal::ACCEPTED_FACT, accepted));
    }
    facts
}

/// How a profile converts video.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeVideo {
    pub format: TranscodeVideoFormat,
    pub resolution: TranscodeResolution,
    /// Simple's quality.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality_preset: Option<TranscodeQualityPreset>,
    /// Intermediate's and Expert's quality, 1 to 10, higher is better and larger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality_scale: Option<u8>,
    pub hdr: TranscodeHdr,
    pub bit_depth: TranscodeBitDepth,
    pub effort: TranscodeEffort,
    pub hardware: TranscodeHardware,
    /// Choose encoder settings by the title's content type
    /// ([`crate::transcoding::tuning`]). Always on at Simple, a choice at
    /// Intermediate, and never at Expert.
    pub by_content: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rav1e: Option<Rav1eSettings>,
}

/// How a profile converts audio.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeAudio {
    pub action: TranscodeAudioAction,
    pub format: TranscodeAudioFormat,
    /// Simple's quality.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality_preset: Option<TranscodeQualityPreset>,
    /// Intermediate's and Expert's bitrate per channel, in kbit/s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bitrate_per_channel_kbps: Option<u16>,
    pub channels: TranscodeAudioChannels,
    pub lossless: TranscodeLosslessAudio,
    pub languages: TranscodeAudioLanguages,
}

/// What a caller sends to create or change a transcode profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeProfileDraft {
    pub name: String,
    pub kind: TranscodeProfileKind,
    pub encoder: TranscodeEncoder,
    /// Required for Encode; a Remux profile has none.
    pub level: Option<TranscodeLevel>,
    /// `None` copies the video stream unchanged. Simple and Intermediate.
    pub video: Option<TranscodeVideo>,
    /// `None` copies every audio track unchanged. Simple and Intermediate.
    pub audio: Option<TranscodeAudio>,
    /// Expert's own ffmpeg arguments.
    pub expert: Option<TranscodeExpert>,
}

/// A saved transcode profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeProfile {
    pub id: String,
    pub name: String,
    pub kind: TranscodeProfileKind,
    pub encoder: TranscodeEncoder,
    pub level: Option<TranscodeLevel>,
    pub video: Option<TranscodeVideo>,
    pub audio: Option<TranscodeAudio>,
    pub expert: Option<TranscodeExpert>,
    /// Starts at 1 and goes up by one each time what the profile produces
    /// changes. A rename alone does not change it.
    pub revision: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TranscodeProfile {
    fn produces_the_same_as(&self, draft: &TranscodeProfileDraft) -> bool {
        self.kind == draft.kind
            && self.encoder == draft.encoder
            && self.level == draft.level
            && self.video == draft.video
            && self.audio == draft.audio
            && self.expert == draft.expert
    }

    /// Whether this is a Remux profile, which applies to discs only.
    pub fn is_remux(&self) -> bool {
        self.kind == TranscodeProfileKind::Remux
    }
}

/// The transcode profile a quality profile names, and what happens to the
/// original once a transcode of it is placed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualityProfileTranscoding {
    pub quality_profile_id: String,
    pub transcode_profile_id: String,
    /// The operator's keep or delete choice. There is no default.
    pub original: TranscodeOriginal,
}

impl QualityProfileTranscoding {
    /// True only when the operator chose to delete the original.
    pub fn removes_original(&self) -> bool {
        self.original == TranscodeOriginal::Delete
    }
}

/// The default a setting takes when a caller leaves it out: the choice that
/// gives the better result, except hardware, where a GPU is preferred.
impl TranscodeLevel {
    pub fn default_hdr(self) -> TranscodeHdr {
        match self {
            Self::Simple => TranscodeHdr::Automatic,
            Self::Intermediate | Self::Expert => TranscodeHdr::Keep,
        }
    }
}

impl TranscodeProfileDraft {
    /// Trims the name and the Expert texts, and drops Expert texts left
    /// empty.
    pub fn normalized(mut self) -> Self {
        self.name = self.name.trim().to_string();
        if let Some(expert) = self.expert.as_mut() {
            trim_optional(&mut expert.video_arguments);
            trim_optional(&mut expert.audio_arguments);
        }
        if self.expert.as_ref().is_some_and(TranscodeExpert::is_empty) {
            self.expert = None;
        }
        self
    }

    /// Checks the draft against its encoder and level. The name's uniqueness
    /// is checked where it is stored.
    pub fn validate(&self) -> AppResult<()> {
        if self.name.is_empty() {
            return Err(refused(
                refusal::NAME_REQUIRED,
                "name",
                "A transcode profile needs a name.",
            ));
        }
        if self.name.chars().count() > NAME_MAX_CHARS {
            return Err(refused(
                refusal::NAME_TOO_LONG,
                "name",
                format!("A transcode profile's name is at most {NAME_MAX_CHARS} characters."),
            ));
        }
        let level = match self.kind {
            TranscodeProfileKind::Remux => return self.validate_remux(),
            TranscodeProfileKind::Encode => self.level.ok_or_else(|| setting_required("level"))?,
        };
        if level == TranscodeLevel::Expert && self.encoder == TranscodeEncoder::RemoteWorker {
            return self.validate_expert_arguments();
        }
        if self.expert.is_some() {
            return Err(if level == TranscodeLevel::Expert {
                other_encoder("expert")
            } else {
                not_at_level_error("expert")
            });
        }
        if self.video.is_none() && self.audio.is_none() {
            return Err(nothing_to_encode("video"));
        }
        if let Some(video) = &self.video {
            self.validate_video(level, video)?;
        }
        if let Some(audio) = &self.audio {
            self.validate_audio(level, audio)?;
        }
        self.ensure_carried_out()
    }

    /// A Remux profile copies a disc's title as it is: it takes no level and
    /// no settings.
    fn validate_remux(&self) -> AppResult<()> {
        for (given, field) in [
            (self.level.is_some(), "level"),
            (self.video.is_some(), "video"),
            (self.audio.is_some(), "audio"),
            (self.expert.is_some(), "expert"),
        ] {
            if given {
                return Err(refused(
                    refusal::SETTING_NOT_FOR_KIND,
                    field,
                    format!("A Remux profile does not take {field}."),
                ));
            }
        }
        Ok(())
    }

    /// Expert on a remote worker is the operator's own ffmpeg arguments:
    /// no modelled video or audio settings, and at least one text.
    fn validate_expert_arguments(&self) -> AppResult<()> {
        not_at_level(self.video.is_some(), "video")?;
        not_at_level(self.audio.is_some(), "audio")?;
        let Some(expert) = &self.expert else {
            return Err(nothing_to_encode("expert"));
        };
        expert.video()?;
        expert.audio()?;
        Ok(())
    }

    /// Refuse a setting that holds a value no transcode carries out yet, so
    /// a profile is never saved with one. A saved profile that holds one
    /// still loads, and saves once the setting is changed.
    fn ensure_carried_out(&self) -> AppResult<()> {
        let video = self.video.iter().flat_map(not_carried_out::in_video);
        let audio = self.audio.iter().flat_map(not_carried_out::in_audio);
        match video.chain(audio).next() {
            Some(field) => Err(refused(
                refusal::SETTING_NOT_CARRIED_OUT,
                field,
                format!("A transcode cannot carry out the profile's {field} setting yet."),
            )),
            None => Ok(()),
        }
    }

    fn validate_video(&self, level: TranscodeLevel, video: &TranscodeVideo) -> AppResult<()> {
        let simple = level == TranscodeLevel::Simple;
        let in_scryer = self.encoder == TranscodeEncoder::InScryer;
        if in_scryer && video.format != TranscodeVideoFormat::Av1 {
            return Err(refused(
                refusal::FORMAT_NOT_OFFERED_BY_ENCODER,
                "video.format",
                "Encoding in Scryer makes AV1 only.",
            ));
        }
        if in_scryer && video.hardware != TranscodeHardware::PreferGpu {
            return Err(refused(
                refusal::HARDWARE_NOT_OFFERED_BY_ENCODER,
                "video.hardware",
                "Encoding in Scryer has no hardware choice.",
            ));
        }
        if simple {
            not_at_level(
                video.resolution == TranscodeResolution::P2160,
                "video.resolution",
            )?;
            not_at_level(video.quality_scale.is_some(), "video.qualityScale")?;
            required(video.quality_preset.is_some(), "video.qualityPreset")?;
            not_at_level(video.hdr != TranscodeHdr::Automatic, "video.hdr")?;
            not_at_level(video.bit_depth != TranscodeBitDepth::Ten, "video.bitDepth")?;
            not_at_level(video.effort != TranscodeEffort::Slow, "video.effort")?;
            not_at_level(!video.by_content, "video.byContent")?;
        } else {
            not_at_level(video.quality_preset.is_some(), "video.qualityPreset")?;
            let scale = video
                .quality_scale
                .ok_or_else(|| setting_required("video.qualityScale"))?;
            if !QUALITY_SCALE.contains(&scale) {
                return Err(refused(
                    refusal::QUALITY_OUT_OF_RANGE,
                    "video.qualityScale",
                    "Video quality is a number from 1 to 10.",
                ));
            }
            not_at_level(video.hdr == TranscodeHdr::Automatic, "video.hdr")?;
        }
        if level != TranscodeLevel::Expert {
            not_at_level(video.rav1e.is_some(), "video.rav1e")?;
            return Ok(());
        }
        // Only an in-Scryer profile reaches here: Expert on a remote worker
        // takes ffmpeg arguments instead.
        not_at_level(video.by_content, "video.byContent")?;
        match &video.rav1e {
            Some(rav1e) => validate_rav1e(rav1e),
            None => Ok(()),
        }
    }

    fn validate_audio(&self, level: TranscodeLevel, audio: &TranscodeAudio) -> AppResult<()> {
        if level == TranscodeLevel::Simple {
            not_at_level(
                audio.bitrate_per_channel_kbps.is_some(),
                "audio.bitratePerChannelKbps",
            )?;
            required(audio.quality_preset.is_some(), "audio.qualityPreset")?;
            not_at_level(audio.format != TranscodeAudioFormat::Opus, "audio.format")?;
            not_at_level(
                audio.channels != TranscodeAudioChannels::SameAsSource,
                "audio.channels",
            )?;
            not_at_level(
                audio.lossless != TranscodeLosslessAudio::Keep,
                "audio.lossless",
            )?;
            not_at_level(
                audio.languages != TranscodeAudioLanguages::All,
                "audio.languages",
            )?;
        } else {
            not_at_level(audio.quality_preset.is_some(), "audio.qualityPreset")?;
            let bitrate = audio
                .bitrate_per_channel_kbps
                .ok_or_else(|| setting_required("audio.bitratePerChannelKbps"))?;
            if !AUDIO_BITRATES_PER_CHANNEL_KBPS.contains(&bitrate) {
                return Err(refused(
                    refusal::AUDIO_BITRATE_NOT_OFFERED,
                    "audio.bitratePerChannelKbps",
                    "That audio bitrate per channel is not one of the offered values.",
                ));
            }
        }
        Ok(())
    }
}

fn validate_rav1e(settings: &Rav1eSettings) -> AppResult<()> {
    at_most(settings.speed, 10, "video.rav1e.speed")?;
    positive_at_most(settings.tiles, 4096, "video.rav1e.tiles")?;
    positive_at_most(
        settings.min_keyframe_interval,
        100_000,
        "video.rav1e.minKeyframeInterval",
    )?;
    positive_at_most(
        settings.max_keyframe_interval,
        100_000,
        "video.rav1e.maxKeyframeInterval",
    )?;
    if let (Some(min), Some(max)) = (
        settings.min_keyframe_interval,
        settings.max_keyframe_interval,
    ) && min > max
    {
        return Err(expert_value_invalid("video.rav1e.minKeyframeInterval"));
    }
    at_most(settings.film_grain, 50, "video.rav1e.filmGrain")
}

pub(crate) fn trim_optional(value: &mut Option<String>) {
    *value = value
        .take()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
}

fn at_most<T: PartialOrd>(value: Option<T>, max: T, field: &'static str) -> AppResult<()> {
    match value {
        Some(value) if value > max => Err(expert_value_invalid(field)),
        _ => Ok(()),
    }
}

fn positive_at_most<T: PartialOrd + Default>(
    value: Option<T>,
    max: T,
    field: &'static str,
) -> AppResult<()> {
    match value {
        Some(value) if value <= T::default() || value > max => Err(expert_value_invalid(field)),
        _ => Ok(()),
    }
}

fn refused(reason: &'static str, field: &'static str, message: impl Into<String>) -> AppError {
    AppError::validation_refused_with_facts(
        reason,
        message,
        vec![RefusalFact::new(refusal::FIELD_FACT, field)],
    )
}

fn not_at_level_error(field: &'static str) -> AppError {
    refused(
        refusal::SETTING_NOT_AT_LEVEL,
        field,
        format!("The profile's level does not offer {field}."),
    )
}

fn not_at_level(given: bool, field: &'static str) -> AppResult<()> {
    if given {
        Err(not_at_level_error(field))
    } else {
        Ok(())
    }
}

fn setting_required(field: &'static str) -> AppError {
    refused(
        refusal::SETTING_REQUIRED,
        field,
        format!("The profile's level asks for {field}."),
    )
}

fn required(given: bool, field: &'static str) -> AppResult<()> {
    if given {
        Ok(())
    } else {
        Err(setting_required(field))
    }
}

fn nothing_to_encode(field: &'static str) -> AppError {
    refused(
        refusal::NOTHING_TO_ENCODE,
        field,
        "An Encode profile converts the video, the audio or both; a profile that copies everything is a Remux profile.",
    )
}

fn other_encoder(field: &'static str) -> AppError {
    refused(
        refusal::EXPERT_SETTINGS_FOR_OTHER_ENCODER,
        field,
        "These expert settings belong to the other encoder.",
    )
}

fn expert_value_invalid(field: &'static str) -> AppError {
    refused(
        refusal::EXPERT_VALUE_INVALID,
        field,
        format!("{field} is not a value that setting accepts."),
    )
}

/// The stored transcode profiles and the quality profiles' choices of them.
#[async_trait]
pub trait TranscodeProfileRepository: Send + Sync {
    /// Every profile, by name.
    async fn list(&self) -> AppResult<Vec<TranscodeProfile>>;
    async fn get(&self, id: &str) -> AppResult<Option<TranscodeProfile>>;
    /// Refused with [`refusal::NAME_TAKEN`] when another profile has the name,
    /// ignoring case.
    async fn create(&self, profile: TranscodeProfile) -> AppResult<TranscodeProfile>;
    /// Refused with [`refusal::NAME_TAKEN`] as `create`, and with
    /// [`refusal::NOT_FOUND`] when no profile has the id.
    async fn update(&self, profile: TranscodeProfile) -> AppResult<TranscodeProfile>;
    /// Refused with [`refusal::IN_USE`] while a quality profile names it, and
    /// with [`refusal::NOT_FOUND`] when no profile has the id.
    async fn delete(&self, id: &str) -> AppResult<()>;
    /// Every quality profile's choice, by quality profile id.
    async fn list_quality_profile_transcodings(&self) -> AppResult<Vec<QualityProfileTranscoding>>;
    /// Stores a quality profile's choice. Refused with [`refusal::NOT_FOUND`]
    /// when the transcode profile does not exist.
    async fn set_quality_profile_transcoding(
        &self,
        transcoding: QualityProfileTranscoding,
    ) -> AppResult<()>;
    /// Drops a quality profile's choice; nothing when it had none.
    async fn clear_quality_profile_transcoding(&self, quality_profile_id: &str) -> AppResult<()>;
}

pub fn not_found(id: &str) -> AppError {
    AppError::not_found_reason(refusal::NOT_FOUND, format!("transcode profile {id}"))
}

pub fn name_taken(name: &str) -> AppError {
    refused(
        refusal::NAME_TAKEN,
        "name",
        format!("Another transcode profile is named '{name}'."),
    )
}

pub fn in_use(id: &str, quality_profiles: usize) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::IN_USE,
        format!("transcode profile {id} is used by {quality_profiles} quality profile(s)"),
        vec![RefusalFact::new(
            refusal::QUALITY_PROFILE_COUNT_FACT,
            quality_profiles.to_string(),
        )],
    )
}

/// Profiles held in memory: the default for assemblies that do not wire the
/// datastore, with the same refusals as the store.
#[derive(Default)]
pub struct InMemoryTranscodeProfileRepository {
    state: tokio::sync::Mutex<(Vec<TranscodeProfile>, Vec<QualityProfileTranscoding>)>,
}

#[async_trait]
impl TranscodeProfileRepository for InMemoryTranscodeProfileRepository {
    async fn list(&self) -> AppResult<Vec<TranscodeProfile>> {
        let mut profiles = self.state.lock().await.0.clone();
        profiles.sort_by(|left, right| {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(profiles)
    }

    async fn get(&self, id: &str) -> AppResult<Option<TranscodeProfile>> {
        Ok(self
            .state
            .lock()
            .await
            .0
            .iter()
            .find(|p| p.id == id)
            .cloned())
    }

    async fn create(&self, profile: TranscodeProfile) -> AppResult<TranscodeProfile> {
        let mut state = self.state.lock().await;
        if state
            .0
            .iter()
            .any(|other| other.name.to_lowercase() == profile.name.to_lowercase())
        {
            return Err(name_taken(&profile.name));
        }
        state.0.push(profile.clone());
        Ok(profile)
    }

    async fn update(&self, profile: TranscodeProfile) -> AppResult<TranscodeProfile> {
        let mut state = self.state.lock().await;
        if state.0.iter().any(|other| {
            other.id != profile.id && other.name.to_lowercase() == profile.name.to_lowercase()
        }) {
            return Err(name_taken(&profile.name));
        }
        let stored = state
            .0
            .iter_mut()
            .find(|other| other.id == profile.id)
            .ok_or_else(|| not_found(&profile.id))?;
        *stored = profile.clone();
        Ok(profile)
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        let mut state = self.state.lock().await;
        let users = state
            .1
            .iter()
            .filter(|choice| choice.transcode_profile_id == id)
            .count();
        if users > 0 {
            return Err(in_use(id, users));
        }
        let before = state.0.len();
        state.0.retain(|profile| profile.id != id);
        if state.0.len() == before {
            return Err(not_found(id));
        }
        Ok(())
    }

    async fn list_quality_profile_transcodings(&self) -> AppResult<Vec<QualityProfileTranscoding>> {
        let mut choices = self.state.lock().await.1.clone();
        choices.sort_by(|left, right| left.quality_profile_id.cmp(&right.quality_profile_id));
        Ok(choices)
    }

    async fn set_quality_profile_transcoding(
        &self,
        transcoding: QualityProfileTranscoding,
    ) -> AppResult<()> {
        let mut state = self.state.lock().await;
        if !state
            .0
            .iter()
            .any(|profile| profile.id == transcoding.transcode_profile_id)
        {
            return Err(not_found(&transcoding.transcode_profile_id));
        }
        state
            .1
            .retain(|choice| choice.quality_profile_id != transcoding.quality_profile_id);
        state.1.push(transcoding);
        Ok(())
    }

    async fn clear_quality_profile_transcoding(&self, quality_profile_id: &str) -> AppResult<()> {
        self.state
            .lock()
            .await
            .1
            .retain(|choice| choice.quality_profile_id != quality_profile_id);
        Ok(())
    }
}

const RESOURCE_TYPE: &str = "transcode_profile";

impl AppUseCase {
    pub async fn list_transcode_profiles(&self, actor: &User) -> AppResult<Vec<TranscodeProfile>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        self.services.config.transcode_profiles.list().await
    }

    /// The encoders a new profile may name.
    pub async fn transcode_profile_encoders(
        &self,
        actor: &User,
    ) -> AppResult<Vec<TranscodeEncoder>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        Ok(encoders_offered())
    }

    /// The video formats and hardware a profile is offered, from what this
    /// instance's machines last reported. One read of the worker records.
    pub async fn transcode_profile_video_choices(
        &self,
        actor: &User,
    ) -> AppResult<TranscodeVideoChoices> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        let workers = self.services.config.transcode_workers.list().await?;
        Ok(video_choices(&workers))
    }

    /// Refuse an actor who may not write Expert ffmpeg arguments: they run
    /// on SSH hosts and on Scryer's own ffmpeg, so writing them, previewing
    /// them or testing them takes the system-settings permission on top of
    /// the catalog-settings one. Lowering or deleting an Expert profile does
    /// not.
    pub async fn ensure_may_write_expert_arguments(&self, actor: &User) -> AppResult<()> {
        if self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?
        {
            return Ok(());
        }
        Err(AppError::unauthorized_reason(
            refusal::EXPERT_NOT_PERMITTED,
            "Writing Expert ffmpeg arguments takes the system settings permission.",
        ))
    }

    pub async fn create_transcode_profile(
        &self,
        actor: &User,
        draft: TranscodeProfileDraft,
    ) -> AppResult<TranscodeProfile> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        self.ensure_transcoding_allowed()?;
        let draft = draft.normalized();
        draft.validate()?;
        if draft.level == Some(TranscodeLevel::Expert) {
            self.ensure_may_write_expert_arguments(actor).await?;
        }
        ensure_encoder_offered(draft.encoder, None)?;
        let now = Utc::now();
        let profile = self
            .services
            .config
            .transcode_profiles
            .create(TranscodeProfile {
                id: scryer_domain::Id::new().0,
                name: draft.name,
                kind: draft.kind,
                encoder: draft.encoder,
                level: draft.level,
                video: draft.video,
                audio: draft.audio,
                expert: draft.expert,
                revision: 1,
                created_at: now,
                updated_at: now,
            })
            .await?;
        self.emit_configuration_changed_event(
            actor,
            RESOURCE_TYPE,
            Some(profile.id.clone()),
            scryer_domain::ConfigurationChangeAction::Saved,
        )
        .await;
        Ok(profile)
    }

    pub async fn update_transcode_profile(
        &self,
        actor: &User,
        id: &str,
        draft: TranscodeProfileDraft,
    ) -> AppResult<TranscodeProfile> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        self.ensure_transcoding_allowed()?;
        let draft = draft.normalized();
        draft.validate()?;
        if draft.level == Some(TranscodeLevel::Expert) {
            self.ensure_may_write_expert_arguments(actor).await?;
        }
        let repository = &self.services.config.transcode_profiles;
        let current = repository.get(id).await?.ok_or_else(|| not_found(id))?;
        ensure_encoder_offered(draft.encoder, Some(current.encoder))?;
        let revision = if current.produces_the_same_as(&draft) {
            current.revision
        } else {
            current.revision + 1
        };
        let profile = repository
            .update(TranscodeProfile {
                id: current.id,
                name: draft.name,
                kind: draft.kind,
                encoder: draft.encoder,
                level: draft.level,
                video: draft.video,
                audio: draft.audio,
                expert: draft.expert,
                revision,
                created_at: current.created_at,
                updated_at: Utc::now(),
            })
            .await?;
        self.emit_configuration_changed_event(
            actor,
            RESOURCE_TYPE,
            Some(profile.id.clone()),
            scryer_domain::ConfigurationChangeAction::Saved,
        )
        .await;
        Ok(profile)
    }

    pub async fn delete_transcode_profile(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        self.services.config.transcode_profiles.delete(id).await?;
        self.emit_configuration_changed_event(
            actor,
            RESOURCE_TYPE,
            Some(id.to_string()),
            scryer_domain::ConfigurationChangeAction::Deleted,
        )
        .await;
        Ok(())
    }

    pub async fn list_quality_profile_transcodings(
        &self,
        actor: &User,
    ) -> AppResult<Vec<QualityProfileTranscoding>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        self.services
            .config
            .transcode_profiles
            .list_quality_profile_transcodings()
            .await
    }

    /// Sets the transcode profile a quality profile names, and whether its
    /// original is kept, or clears it with `None`. Keep or delete is a forced
    /// choice: a profile given without one is refused.
    pub async fn set_quality_profile_transcoding(
        &self,
        actor: &User,
        quality_profile_id: &str,
        choice: Option<(String, Option<TranscodeOriginal>)>,
    ) -> AppResult<Option<QualityProfileTranscoding>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        // Clearing the choice only stops; naming a profile sets transcoding up.
        if choice.is_some() {
            self.ensure_transcoding_allowed()?;
        }
        let choice = match choice {
            None => None,
            Some((transcode_profile_id, Some(original))) => Some((transcode_profile_id, original)),
            Some((_, None)) => {
                return Err(AppError::validation_refused(
                    refusal::ORIGINAL_NOT_CHOSEN,
                    "choose whether the original is kept or deleted once a transcode of it is placed",
                ));
            }
        };
        // Held like a quality profile save, so a save cannot remove the profile
        // between this check and the write.
        let _profile_reference_guard = self
            .runtime
            .catalog
            .quality_profile_reference_lock
            .lock()
            .await;
        let settings = self.load_quality_profile_settings().await?;
        let quality_profile_id = crate::settings::runtime::quality_profile_by_id(
            &settings.profiles,
            quality_profile_id,
        )?
        .map(|profile| profile.id.clone())
        .ok_or_else(|| {
            AppError::not_found_reason(
                refusal::QUALITY_PROFILE_NOT_FOUND,
                format!("quality profile {quality_profile_id}"),
            )
        })?;
        // A choice is kept for as long as the quality profile's stored row. A
        // built-in default shown while no profile is stored has no row: the next
        // quality profile save would drop the choice without a word, so it is
        // refused until the profile is saved.
        if choice.is_some()
            && !self
                .services
                .config
                .quality_profiles
                .list_quality_profiles(crate::settings::keys::SETTINGS_SCOPE_SYSTEM, None)
                .await?
                .iter()
                .any(|profile| profile.id == quality_profile_id)
        {
            return Err(AppError::validation_refused(
                refusal::QUALITY_PROFILE_NOT_SAVED,
                format!(
                    "quality profile {quality_profile_id} is a built-in default that has not been saved yet; save it before choosing a transcode profile for it"
                ),
            ));
        }
        let repository = &self.services.config.transcode_profiles;
        let stored = match choice {
            None => {
                repository
                    .clear_quality_profile_transcoding(&quality_profile_id)
                    .await?;
                None
            }
            Some((transcode_profile_id, original)) => {
                let transcoding = QualityProfileTranscoding {
                    quality_profile_id: quality_profile_id.clone(),
                    transcode_profile_id,
                    original,
                };
                repository
                    .set_quality_profile_transcoding(transcoding.clone())
                    .await?;
                Some(transcoding)
            }
        };
        self.emit_configuration_changed_event(
            actor,
            "quality_profile",
            Some(quality_profile_id),
            scryer_domain::ConfigurationChangeAction::Saved,
        )
        .await;
        Ok(stored)
    }

    /// What names each of `profiles`, keyed by profile id: the quality
    /// profiles that choose it, and the lifecycle rules whose transcode step
    /// names it in the revision in force. Rules are listed only to an actor
    /// who may see them. A fixed number of reads, whatever the number of
    /// profiles.
    pub async fn transcode_profile_usage(
        &self,
        actor: &User,
        profiles: &[TranscodeProfile],
    ) -> AppResult<HashMap<String, TranscodeProfileUsage>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        let mut usage: HashMap<String, TranscodeProfileUsage> = profiles
            .iter()
            .map(|profile| (profile.id.clone(), TranscodeProfileUsage::default()))
            .collect();
        if profiles.is_empty() {
            return Ok(usage);
        }

        let transcodings = self
            .services
            .config
            .transcode_profiles
            .list_quality_profile_transcodings()
            .await?;
        if transcodings
            .iter()
            .any(|choice| usage.contains_key(&choice.transcode_profile_id))
        {
            let quality_profiles: HashMap<String, String> = self
                .services
                .config
                .quality_profiles
                .list_quality_profiles(crate::settings::keys::SETTINGS_SCOPE_SYSTEM, None)
                .await?
                .into_iter()
                .map(|profile| (profile.id, profile.name))
                .collect();
            for choice in transcodings {
                let Some(entry) = usage.get_mut(&choice.transcode_profile_id) else {
                    continue;
                };
                let name = quality_profiles
                    .get(&choice.quality_profile_id)
                    .cloned()
                    .unwrap_or_else(|| choice.quality_profile_id.clone());
                entry.quality_profiles.push(TranscodeProfileUser {
                    id: choice.quality_profile_id,
                    name,
                });
            }
        }

        if self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?
        {
            let ids_by_name: HashMap<&str, &str> = profiles
                .iter()
                .map(|profile| (profile.name.as_str(), profile.id.as_str()))
                .collect();
            let repository = &self.services.customization.lifecycle_rule_sets;
            let rule_sets = repository.list_rule_sets().await?;
            let keys: Vec<(String, i64)> = rule_sets
                .iter()
                .map(|rule_set| (rule_set.id.clone(), rule_set.current_revision_number))
                .collect();
            let revisions = repository.get_revisions(&keys).await?;
            for (rule_set, revision) in rule_sets.into_iter().zip(revisions) {
                let Some(revision) = revision else { continue };
                // A revision whose actions no longer read names no profile
                // here; its own detail view reports the fault.
                let Ok(Some(actions)) =
                    crate::lifecycle_rules::declared_actions::LifecycleDeclaredActions::from_persisted_json(
                        &revision.declared_actions_json,
                    )
                else {
                    continue;
                };
                let mut named: Vec<&str> = actions
                    .transcode_profiles
                    .iter()
                    .filter_map(|name| ids_by_name.get(name.as_str()).copied())
                    .collect();
                named.sort_unstable();
                named.dedup();
                for profile_id in named {
                    if let Some(entry) = usage.get_mut(profile_id) {
                        entry.rules.push(TranscodeProfileUser {
                            id: rule_set.id.clone(),
                            name: rule_set.name.clone(),
                        });
                    }
                }
            }
        }

        for entry in usage.values_mut() {
            entry
                .quality_profiles
                .sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
            entry
                .rules
                .sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
        }
        Ok(usage)
    }
}

/// A quality profile or lifecycle rule that names a transcode profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeProfileUser {
    pub id: String,
    pub name: String,
}

/// What names a transcode profile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscodeProfileUsage {
    pub quality_profiles: Vec<TranscodeProfileUser>,
    pub rules: Vec<TranscodeProfileUser>,
}

#[cfg(test)]
pub(crate) mod tests;
