//! Saved transcode profiles, and the choice a quality profile makes of one.
//!
//! A transcode profile says how a file is re-encoded: which encoder, at which
//! level of detail the profile was written, and what happens to its video and
//! its audio. A quality profile may name one, with a choice to keep or delete
//! the original. This module stores and validates both; nothing here runs an
//! encode, and the keep-or-delete choice is a stored setting only.

pub mod not_carried_out;
pub mod refusal;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::host_tier::HostTier;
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

/// How much of the encoder a profile exposes. It belongs to the profile.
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

/// The encoders a new profile may name on a host of `tier`: only those
/// Scryer can run, and a small host offers none that runs on its own
/// hardware.
pub fn encoders_offered(tier: HostTier) -> Vec<TranscodeEncoder> {
    TranscodeEncoder::ALL
        .iter()
        .copied()
        .filter(|encoder| encoder.is_built())
        .filter(|encoder| tier.transcodes_locally() || !encoder.runs_on_this_host())
        .collect()
}

/// Refuse a profile that newly names an encoder this host does not offer.
/// `saved` is the encoder the profile already has, which it may keep.
fn ensure_encoder_offered(
    encoder: TranscodeEncoder,
    saved: Option<TranscodeEncoder>,
    tier: HostTier,
) -> AppResult<()> {
    if saved == Some(encoder) || encoders_offered(tier).contains(&encoder) {
        return Ok(());
    }
    let message = if encoder.is_built() {
        "This host is too small to transcode on; choose an encoder that runs remotely."
    } else {
        "Encoding in Scryer is not available yet; choose an encoder that runs remotely."
    };
    Err(refused(
        refusal::ENCODER_NOT_AVAILABLE_ON_HOST,
        "encoder",
        message,
    ))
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

/// ffmpeg's video settings, named, for an Expert remote-worker profile.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FfmpegVideoSettings {
    pub encoder: Option<String>,
    pub crf: Option<u8>,
    pub preset: Option<String>,
    pub film_grain: Option<u8>,
    pub tune: Option<String>,
    pub keyframe_interval: Option<u32>,
    pub pixel_format: Option<String>,
    pub tone_map: Option<String>,
    pub scaler: Option<String>,
    pub deinterlace: bool,
    pub encoder_params: Option<String>,
    pub extra_args: Option<String>,
    /// The most the video may average over the buffer, kbit/s.
    pub max_bitrate_kbps: Option<u32>,
    /// The rate-control buffer the maximum is kept over, kbit. None: the
    /// encoder's own, or twice the maximum for x265, which needs one.
    pub buffer_kbits: Option<u32>,
}

/// The highest maximum bit rate a profile may set, kbit/s.
pub const MAX_RATE_CAP_KBPS: u32 = 1_000_000;
/// The largest rate-control buffer a profile may set, kbit.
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

/// ffmpeg's audio settings, named, for an Expert remote-worker profile.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FfmpegAudioSettings {
    pub encoder: Option<String>,
    pub bitrate_kbps: Option<u16>,
    pub vbr: Option<String>,
    pub frame_duration: Option<String>,
    pub application: Option<String>,
    pub downmix: Option<String>,
    pub loudness: Option<String>,
    pub track_rule: Option<String>,
    pub extra_args: Option<String>,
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
    pub ffmpeg: Option<FfmpegVideoSettings>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ffmpeg: Option<FfmpegAudioSettings>,
}

/// What a caller sends to create or change a transcode profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeProfileDraft {
    pub name: String,
    pub encoder: TranscodeEncoder,
    pub level: TranscodeLevel,
    /// `None` copies the video stream unchanged.
    pub video: Option<TranscodeVideo>,
    /// `None` copies every audio track unchanged.
    pub audio: Option<TranscodeAudio>,
}

/// A saved transcode profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeProfile {
    pub id: String,
    pub name: String,
    pub encoder: TranscodeEncoder,
    pub level: TranscodeLevel,
    pub video: Option<TranscodeVideo>,
    pub audio: Option<TranscodeAudio>,
    /// Starts at 1 and goes up by one each time what the profile produces
    /// changes. A rename alone does not change it.
    pub revision: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TranscodeProfile {
    fn produces_the_same_as(&self, draft: &TranscodeProfileDraft) -> bool {
        self.encoder == draft.encoder
            && self.level == draft.level
            && self.video == draft.video
            && self.audio == draft.audio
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
    /// Trims the name and every expert text, and drops expert texts left empty.
    pub fn normalized(mut self) -> Self {
        self.name = self.name.trim().to_string();
        if let Some(video) = self.video.as_mut()
            && let Some(ffmpeg) = video.ffmpeg.as_mut()
        {
            for value in [
                &mut ffmpeg.encoder,
                &mut ffmpeg.preset,
                &mut ffmpeg.tune,
                &mut ffmpeg.pixel_format,
                &mut ffmpeg.tone_map,
                &mut ffmpeg.scaler,
                &mut ffmpeg.encoder_params,
                &mut ffmpeg.extra_args,
            ] {
                trim_optional(value);
            }
        }
        if let Some(ffmpeg) = self.audio.as_mut().and_then(|audio| audio.ffmpeg.as_mut()) {
            for value in [
                &mut ffmpeg.encoder,
                &mut ffmpeg.vbr,
                &mut ffmpeg.frame_duration,
                &mut ffmpeg.application,
                &mut ffmpeg.downmix,
                &mut ffmpeg.loudness,
                &mut ffmpeg.track_rule,
                &mut ffmpeg.extra_args,
            ] {
                trim_optional(value);
            }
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
        if let Some(video) = &self.video {
            self.validate_video(video)?;
        }
        if let Some(audio) = &self.audio {
            self.validate_audio(audio)?;
        }
        self.ensure_carried_out()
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

    fn validate_video(&self, video: &TranscodeVideo) -> AppResult<()> {
        let simple = self.level == TranscodeLevel::Simple;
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
            not_at_level(
                video.hardware != TranscodeHardware::PreferGpu,
                "video.hardware",
            )?;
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
        if self.level != TranscodeLevel::Expert {
            not_at_level(video.ffmpeg.is_some(), "video.ffmpeg")?;
            not_at_level(video.rav1e.is_some(), "video.rav1e")?;
            return Ok(());
        }
        not_at_level(video.by_content, "video.byContent")?;
        match (in_scryer, &video.ffmpeg, &video.rav1e) {
            (true, Some(_), _) => Err(other_encoder("video.ffmpeg")),
            (false, _, Some(_)) => Err(other_encoder("video.rav1e")),
            (_, Some(ffmpeg), _) => validate_ffmpeg_video(ffmpeg, video),
            (_, _, Some(rav1e)) => validate_rav1e(rav1e),
            (_, None, None) => Ok(()),
        }
    }

    fn validate_audio(&self, audio: &TranscodeAudio) -> AppResult<()> {
        if self.level == TranscodeLevel::Simple {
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
        let Some(ffmpeg) = &audio.ffmpeg else {
            return Ok(());
        };
        if self.level != TranscodeLevel::Expert {
            return Err(not_at_level_error("audio.ffmpeg"));
        }
        if self.encoder == TranscodeEncoder::InScryer {
            return Err(other_encoder("audio.ffmpeg"));
        }
        validate_ffmpeg_audio(ffmpeg)
    }
}

/// The longest token an expert setting such as a preset or pixel format takes.
const TOKEN_MAX_CHARS: usize = 64;
/// The longest free-text expert setting, such as extra arguments.
const TEXT_MAX_CHARS: usize = 2048;

fn validate_ffmpeg_video(settings: &FfmpegVideoSettings, video: &TranscodeVideo) -> AppResult<()> {
    validate_rate_cap(settings, video)?;
    token(&settings.encoder, "video.ffmpeg.encoder")?;
    at_most(settings.crf, 63, "video.ffmpeg.crf")?;
    token(&settings.preset, "video.ffmpeg.preset")?;
    at_most(settings.film_grain, 50, "video.ffmpeg.filmGrain")?;
    token(&settings.tune, "video.ffmpeg.tune")?;
    positive_at_most(
        settings.keyframe_interval,
        100_000,
        "video.ffmpeg.keyframeInterval",
    )?;
    token(&settings.pixel_format, "video.ffmpeg.pixelFormat")?;
    token(&settings.tone_map, "video.ffmpeg.toneMap")?;
    token(&settings.scaler, "video.ffmpeg.scaler")?;
    text(&settings.encoder_params, "video.ffmpeg.encoderParams")?;
    text(&settings.extra_args, "video.ffmpeg.extraArgs")
}

/// The maximum bit rate and its buffer, against the encoders the profile
/// can run on. An encoder the plan may choose that cannot keep them is left
/// out when the job is planned, so only a profile no encoder can keep them
/// for is refused here.
fn validate_rate_cap(settings: &FfmpegVideoSettings, video: &TranscodeVideo) -> AppResult<()> {
    use crate::transcoding::jobs::plan::PlannedEncoder;
    const CAP: &str = "video.ffmpeg.maxBitrateKbps";
    const BUFFER: &str = "video.ffmpeg.bufferKbits";
    positive_at_most(settings.max_bitrate_kbps, MAX_RATE_CAP_KBPS, CAP)?;
    positive_at_most(settings.buffer_kbits, MAX_RATE_BUFFER_KBITS, BUFFER)?;
    if settings.max_bitrate_kbps.is_none() {
        return match settings.buffer_kbits {
            Some(_) => Err(refused(
                refusal::BUFFER_WITHOUT_RATE_CAP,
                BUFFER,
                "A rate-control buffer needs a maximum bit rate.",
            )),
            None => Ok(()),
        };
    }
    let buffer = settings.buffer_kbits.is_some();
    // A name the plan does not know is refused when the job is planned.
    let pinned = settings
        .encoder
        .as_deref()
        .and_then(PlannedEncoder::from_ffmpeg_name);
    let kept = match pinned {
        Some(encoder) => encoder.keeps_rate_cap(buffer),
        // SVT-AV1 has no buffer for a capped rate factor, and it is the AV1
        // encoder a CPU runs; libaom would be chosen in its place.
        None if buffer => {
            video.format != TranscodeVideoFormat::Av1
                || video.hardware == TranscodeHardware::GpuOnly
        }
        None => true,
    };
    if kept {
        return Ok(());
    }
    Err(refused(
        refusal::RATE_CAP_NOT_HONOURED,
        if buffer && pinned.is_none_or(|encoder| encoder.keeps_rate_cap(false)) {
            BUFFER
        } else {
            CAP
        },
        "The profile's encoder cannot keep this maximum bit rate. x265, libaom-av1 and NVENC keep one with a buffer; SVT-AV1 keeps one without.",
    ))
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

fn validate_ffmpeg_audio(settings: &FfmpegAudioSettings) -> AppResult<()> {
    token(&settings.encoder, "audio.ffmpeg.encoder")?;
    positive_at_most(settings.bitrate_kbps, 4096, "audio.ffmpeg.bitrateKbps")?;
    token(&settings.vbr, "audio.ffmpeg.vbr")?;
    token(&settings.frame_duration, "audio.ffmpeg.frameDuration")?;
    token(&settings.application, "audio.ffmpeg.application")?;
    token(&settings.downmix, "audio.ffmpeg.downmix")?;
    text(&settings.loudness, "audio.ffmpeg.loudness")?;
    text(&settings.track_rule, "audio.ffmpeg.trackRule")?;
    text(&settings.extra_args, "audio.ffmpeg.extraArgs")
}

fn trim_optional(value: &mut Option<String>) {
    *value = value
        .take()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
}

fn token(value: &Option<String>, field: &'static str) -> AppResult<()> {
    match value {
        Some(value)
            if value.chars().count() > TOKEN_MAX_CHARS
                || !value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')) =>
        {
            Err(expert_value_invalid(field))
        }
        _ => Ok(()),
    }
}

fn text(value: &Option<String>, field: &'static str) -> AppResult<()> {
    match value {
        Some(value)
            if value.chars().count() > TEXT_MAX_CHARS || value.chars().any(char::is_control) =>
        {
            Err(expert_value_invalid(field))
        }
        _ => Ok(()),
    }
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

    /// The encoders a new profile may name on this host.
    pub async fn transcode_profile_encoders(
        &self,
        actor: &User,
    ) -> AppResult<Vec<TranscodeEncoder>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        Ok(encoders_offered(crate::host_tier::host_tier()))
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
        ensure_encoder_offered(draft.encoder, None, crate::host_tier::host_tier())?;
        let now = Utc::now();
        let profile = self
            .services
            .config
            .transcode_profiles
            .create(TranscodeProfile {
                id: scryer_domain::Id::new().0,
                name: draft.name,
                encoder: draft.encoder,
                level: draft.level,
                video: draft.video,
                audio: draft.audio,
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
        let repository = &self.services.config.transcode_profiles;
        let current = repository.get(id).await?.ok_or_else(|| not_found(id))?;
        ensure_encoder_offered(
            draft.encoder,
            Some(current.encoder),
            crate::host_tier::host_tier(),
        )?;
        let revision = if current.produces_the_same_as(&draft) {
            current.revision
        } else {
            current.revision + 1
        };
        let profile = repository
            .update(TranscodeProfile {
                id: current.id,
                name: draft.name,
                encoder: draft.encoder,
                level: draft.level,
                video: draft.video,
                audio: draft.audio,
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
}

#[cfg(test)]
pub(crate) mod tests;
