use async_graphql::{Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject};
use scryer_application::transcode_profiles as domain;
use scryer_application::transcoding;
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::types::{Long, ScheduleWeekdayValue};

/// A GraphQL enum mirroring a domain enum, converted both ways.
macro_rules! mirrored_enum {
    ($(#[$meta:meta])* $name:ident => $domain:ident { $($(#[$vmeta:meta])* $variant:ident),+ $(,)? }) => {
        #[derive(Enum, Copy, Clone, Eq, PartialEq)]
        $(#[$meta])*
        #[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
        pub enum $name {
            $($(#[$vmeta])* $variant),+
        }

        impl From<$name> for domain::$domain {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => Self::$variant),+
                }
            }
        }

        impl From<domain::$domain> for $name {
            fn from(value: domain::$domain) -> Self {
                match value {
                    $(domain::$domain::$variant => Self::$variant),+
                }
            }
        }
    };
}

mirrored_enum!(
    /// Where a transcode profile's encode runs.
    TranscodeEncoderValue => TranscodeEncoder {
        /// rav1e, in the Scryer process. AV1 only.
        InScryer,
        /// ffmpeg on a remote worker. AV1 or HEVC.
        RemoteWorker,
    }
);
mirrored_enum!(
    /// How much of the encoder a profile exposes.
    TranscodeLevelValue => TranscodeLevel {
        /// A few plain choices.
        Simple,
        /// Adds a quality scale and the main encoder choices.
        Intermediate,
        /// Every setting, including the encoder's own.
        Expert,
    }
);
mirrored_enum!(
    /// What a quality profile does with the file a transcode was made from,
    /// once the transcode is verified and placed.
    TranscodeOriginalValue => TranscodeOriginal {
        /// Keep the original next to the transcode.
        Keep,
        /// Delete the original once the transcode is in place.
        Delete,
    }
);
mirrored_enum!(
    /// The video format an encode produces.
    TranscodeVideoFormatValue => TranscodeVideoFormat {
        /// AV1.
        #[graphql(name = "AV_1")]
        Av1,
        /// HEVC (H.265). Remote workers only.
        Hevc,
    }
);
mirrored_enum!(
    /// The picture size an encode produces. It never scales up.
    TranscodeResolutionValue => TranscodeResolution {
        /// The source's size.
        SameAsSource,
        /// At most 2160 lines.
        P2160,
        /// At most 1080 lines.
        P1080,
        /// At most 720 lines.
        P720,
        /// At most 480 lines.
        P480,
    }
);
mirrored_enum!(
    /// Simple's quality choice.
    TranscodeQualityPresetValue => TranscodeQualityPreset {
        /// Close to the source, larger files.
        High,
        /// A balance of quality and size.
        Balanced,
        /// Smaller files at some cost to quality.
        SmallFile,
    }
);
mirrored_enum!(
    /// What an encode does with HDR and Dolby Vision.
    TranscodeHdrValue => TranscodeHdr {
        /// Keep HDR where the output can carry it, otherwise convert to SDR.
        Automatic,
        /// Convert HDR to SDR.
        ToSdr,
        /// Keep HDR and Dolby Vision.
        Keep,
        /// Keep HDR and drop Dolby Vision.
        KeepDropDolbyVision,
    }
);
mirrored_enum!(
    /// The bit depth an encode produces.
    TranscodeBitDepthValue => TranscodeBitDepth {
        /// 10-bit.
        Ten,
        /// 8-bit.
        Eight,
        /// The source's bit depth.
        SameAsSource,
    }
);
mirrored_enum!(
    /// How much time an encode spends for a smaller file.
    TranscodeEffortValue => TranscodeEffort {
        /// Slower, for the smallest file.
        Slow,
        /// A middle setting.
        Normal,
        /// Faster, for a larger file.
        Fast,
    }
);
mirrored_enum!(
    /// Whether a remote worker encodes on a GPU.
    TranscodeHardwareValue => TranscodeHardware {
        /// Use a GPU when the worker offers one.
        PreferGpu,
        /// Only on a worker with a usable GPU encoder.
        GpuOnly,
        /// Never use a GPU.
        CpuOnly,
    }
);
mirrored_enum!(
    /// Whether audio tracks are converted or a stereo track is added.
    TranscodeAudioActionValue => TranscodeAudioAction {
        /// Convert every audio track.
        ConvertEveryTrack,
        /// Keep the tracks and add a stereo track.
        AddStereoTrack,
    }
);
mirrored_enum!(
    /// The audio format an encode produces.
    TranscodeAudioFormatValue => TranscodeAudioFormat {
        /// Opus.
        Opus,
        /// AAC.
        Aac,
    }
);
mirrored_enum!(
    /// The channel layout converted audio gets.
    TranscodeAudioChannelsValue => TranscodeAudioChannels {
        /// Two channels.
        Stereo,
        /// The source's channels.
        SameAsSource,
        /// At most 5.1.
        #[graphql(name = "SURROUND_51")]
        Surround51,
    }
);
mirrored_enum!(
    /// Whether lossless audio tracks are kept or converted.
    TranscodeLosslessAudioValue => TranscodeLosslessAudio {
        /// Keep lossless tracks as they are.
        Keep,
        /// Convert lossless tracks too.
        Convert,
    }
);
mirrored_enum!(
    /// Which audio languages an encode keeps.
    TranscodeAudioLanguagesValue => TranscodeAudioLanguages {
        /// Every language.
        All,
        /// The original language and the users' languages.
        OriginalAndUser,
    }
);
mirrored_enum!(
    /// What rav1e tunes for.
    #[graphql(name = "Rav1ETuneValue")]
    Rav1eTuneValue => Rav1eTune {
        /// Measured fidelity.
        Psnr,
        /// How the picture looks to a viewer.
        Psychovisual,
    }
);

/// ffmpeg's video settings for an Expert remote-worker profile.
#[derive(InputObject, SimpleObject, Clone, Default)]
#[graphql(input_name = "FfmpegVideoSettingsInput")]
pub struct FfmpegVideoSettings {
    /// The ffmpeg video encoder, such as libsvtav1 or hevc_nvenc.
    pub encoder: Option<String>,
    /// Constant rate factor.
    pub crf: Option<u8>,
    /// The encoder preset.
    pub preset: Option<String>,
    /// Film grain synthesis strength.
    pub film_grain: Option<u8>,
    /// The encoder tune.
    pub tune: Option<String>,
    /// Frames between keyframes.
    pub keyframe_interval: Option<u32>,
    /// The output pixel format.
    pub pixel_format: Option<String>,
    /// The tone mapping used to convert HDR to SDR.
    pub tone_map: Option<String>,
    /// The scaler used to resize.
    pub scaler: Option<String>,
    /// Whether to deinterlace.
    #[graphql(default)]
    pub deinterlace: bool,
    /// Parameters passed to the encoder itself.
    pub encoder_params: Option<String>,
    /// Further ffmpeg arguments, on one line.
    pub extra_args: Option<String>,
    /// The most the video may average over the buffer, in kbit/s. Only an
    /// encoder that can keep it runs the profile.
    pub max_bitrate_kbps: Option<u32>,
    /// The rate-control buffer the maximum is kept over, in kbit. Needs
    /// `maxBitrateKbps`.
    pub buffer_kbits: Option<u32>,
}

impl From<FfmpegVideoSettings> for domain::FfmpegVideoSettings {
    fn from(value: FfmpegVideoSettings) -> Self {
        Self {
            encoder: value.encoder,
            crf: value.crf,
            preset: value.preset,
            film_grain: value.film_grain,
            tune: value.tune,
            keyframe_interval: value.keyframe_interval,
            pixel_format: value.pixel_format,
            tone_map: value.tone_map,
            scaler: value.scaler,
            deinterlace: value.deinterlace,
            encoder_params: value.encoder_params,
            extra_args: value.extra_args,
            max_bitrate_kbps: value.max_bitrate_kbps,
            buffer_kbits: value.buffer_kbits,
        }
    }
}

impl From<domain::FfmpegVideoSettings> for FfmpegVideoSettings {
    fn from(value: domain::FfmpegVideoSettings) -> Self {
        Self {
            encoder: value.encoder,
            crf: value.crf,
            preset: value.preset,
            film_grain: value.film_grain,
            tune: value.tune,
            keyframe_interval: value.keyframe_interval,
            pixel_format: value.pixel_format,
            tone_map: value.tone_map,
            scaler: value.scaler,
            deinterlace: value.deinterlace,
            encoder_params: value.encoder_params,
            extra_args: value.extra_args,
            max_bitrate_kbps: value.max_bitrate_kbps,
            buffer_kbits: value.buffer_kbits,
        }
    }
}

/// rav1e's settings for an Expert in-Scryer profile.
#[derive(InputObject, SimpleObject, Clone, Default)]
#[graphql(name = "Rav1ESettings", input_name = "Rav1eSettingsInput")]
pub struct Rav1eSettings {
    /// rav1e speed, 0 to 10.
    pub speed: Option<u8>,
    /// Base quantizer, 0 to 255.
    pub quantizer: Option<u8>,
    /// Tile count.
    pub tiles: Option<u16>,
    /// Fewest frames between keyframes.
    pub min_keyframe_interval: Option<u32>,
    /// Most frames between keyframes.
    pub max_keyframe_interval: Option<u32>,
    /// What rav1e tunes for.
    pub tune: Option<Rav1eTuneValue>,
    /// Film grain synthesis strength.
    pub film_grain: Option<u8>,
    /// Whether to encode for low latency.
    #[graphql(default)]
    pub low_latency: bool,
}

impl From<Rav1eSettings> for domain::Rav1eSettings {
    fn from(value: Rav1eSettings) -> Self {
        Self {
            speed: value.speed,
            quantizer: value.quantizer,
            tiles: value.tiles,
            min_keyframe_interval: value.min_keyframe_interval,
            max_keyframe_interval: value.max_keyframe_interval,
            tune: value.tune.map(Into::into),
            film_grain: value.film_grain,
            low_latency: value.low_latency,
        }
    }
}

impl From<domain::Rav1eSettings> for Rav1eSettings {
    fn from(value: domain::Rav1eSettings) -> Self {
        Self {
            speed: value.speed,
            quantizer: value.quantizer,
            tiles: value.tiles,
            min_keyframe_interval: value.min_keyframe_interval,
            max_keyframe_interval: value.max_keyframe_interval,
            tune: value.tune.map(Into::into),
            film_grain: value.film_grain,
            low_latency: value.low_latency,
        }
    }
}

/// ffmpeg's audio settings for an Expert remote-worker profile.
#[derive(InputObject, SimpleObject, Clone, Default)]
#[graphql(input_name = "FfmpegAudioSettingsInput")]
pub struct FfmpegAudioSettings {
    /// The ffmpeg audio encoder.
    pub encoder: Option<String>,
    /// Bitrate in kbit/s.
    pub bitrate_kbps: Option<u16>,
    /// The variable bitrate mode.
    pub vbr: Option<String>,
    /// Opus frame duration.
    pub frame_duration: Option<String>,
    /// Opus application.
    pub application: Option<String>,
    /// How channels are downmixed.
    pub downmix: Option<String>,
    /// Loudness normalisation.
    pub loudness: Option<String>,
    /// Which tracks the settings apply to.
    pub track_rule: Option<String>,
    /// Further ffmpeg arguments, on one line.
    pub extra_args: Option<String>,
}

impl From<FfmpegAudioSettings> for domain::FfmpegAudioSettings {
    fn from(value: FfmpegAudioSettings) -> Self {
        Self {
            encoder: value.encoder,
            bitrate_kbps: value.bitrate_kbps,
            vbr: value.vbr,
            frame_duration: value.frame_duration,
            application: value.application,
            downmix: value.downmix,
            loudness: value.loudness,
            track_rule: value.track_rule,
            extra_args: value.extra_args,
        }
    }
}

impl From<domain::FfmpegAudioSettings> for FfmpegAudioSettings {
    fn from(value: domain::FfmpegAudioSettings) -> Self {
        Self {
            encoder: value.encoder,
            bitrate_kbps: value.bitrate_kbps,
            vbr: value.vbr,
            frame_duration: value.frame_duration,
            application: value.application,
            downmix: value.downmix,
            loudness: value.loudness,
            track_rule: value.track_rule,
            extra_args: value.extra_args,
        }
    }
}

/// How a profile converts video. A setting left out takes the level's default:
/// AV1, the source's size, Balanced at Simple, the best result on HDR, bit
/// depth and effort, and a GPU when one is offered.
#[derive(InputObject)]
pub struct TranscodeVideoInput {
    /// Defaults to AV1.
    format: Option<TranscodeVideoFormatValue>,
    /// Defaults to the source's size.
    resolution: Option<TranscodeResolutionValue>,
    /// Simple's quality.
    quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's quality, 1 to 10. Required at those levels.
    quality_scale: Option<u8>,
    /// Defaults to the level's choice.
    hdr: Option<TranscodeHdrValue>,
    /// Defaults to 10-bit.
    bit_depth: Option<TranscodeBitDepthValue>,
    /// Defaults to Slow.
    effort: Option<TranscodeEffortValue>,
    /// Defaults to a GPU when one is offered.
    hardware: Option<TranscodeHardwareValue>,
    /// Choose encoder settings by the title's content type. Defaults to on,
    /// except at Expert, which refuses it; Simple refuses it off.
    by_content: Option<bool>,
    /// Expert, remote worker only.
    ffmpeg: Option<FfmpegVideoSettings>,
    /// Expert, in Scryer only.
    #[graphql(name = "rav1E")]
    rav1e: Option<Rav1eSettings>,
}

impl TranscodeVideoInput {
    fn into_domain(self, level: domain::TranscodeLevel) -> domain::TranscodeVideo {
        let simple = level == domain::TranscodeLevel::Simple;
        domain::TranscodeVideo {
            format: self
                .format
                .map_or(domain::TranscodeVideoFormat::Av1, Into::into),
            resolution: self
                .resolution
                .map_or(domain::TranscodeResolution::SameAsSource, Into::into),
            quality_preset: match self.quality_preset {
                Some(preset) => Some(preset.into()),
                None if simple => Some(domain::TranscodeQualityPreset::Balanced),
                None => None,
            },
            quality_scale: self.quality_scale,
            hdr: self.hdr.map_or(level.default_hdr(), Into::into),
            bit_depth: self
                .bit_depth
                .map_or(domain::TranscodeBitDepth::Ten, Into::into),
            effort: self
                .effort
                .map_or(domain::TranscodeEffort::Slow, Into::into),
            hardware: self
                .hardware
                .map_or(domain::TranscodeHardware::PreferGpu, Into::into),
            by_content: self
                .by_content
                .unwrap_or(level != domain::TranscodeLevel::Expert),
            ffmpeg: self.ffmpeg.map(Into::into),
            rav1e: self.rav1e.map(Into::into),
        }
    }
}

/// How a profile converts audio. A setting left out takes the level's default:
/// convert every track to Opus, Balanced at Simple, the source's channels,
/// lossless tracks kept, and every language kept.
#[derive(InputObject)]
pub struct TranscodeAudioInput {
    /// Defaults to converting every track.
    action: Option<TranscodeAudioActionValue>,
    /// Defaults to Opus.
    format: Option<TranscodeAudioFormatValue>,
    /// Simple's quality.
    quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's bitrate per channel, in kbit/s. Required at
    /// those levels: 32, 48, 64, 80, 96, 128 or 160.
    bitrate_per_channel_kbps: Option<u16>,
    /// Defaults to the source's channels.
    channels: Option<TranscodeAudioChannelsValue>,
    /// Defaults to keeping lossless tracks.
    lossless: Option<TranscodeLosslessAudioValue>,
    /// Defaults to every language.
    languages: Option<TranscodeAudioLanguagesValue>,
    /// Expert, remote worker only.
    ffmpeg: Option<FfmpegAudioSettings>,
}

impl TranscodeAudioInput {
    fn into_domain(self, level: domain::TranscodeLevel) -> domain::TranscodeAudio {
        domain::TranscodeAudio {
            action: self
                .action
                .map_or(domain::TranscodeAudioAction::ConvertEveryTrack, Into::into),
            format: self
                .format
                .map_or(domain::TranscodeAudioFormat::Opus, Into::into),
            quality_preset: match self.quality_preset {
                Some(preset) => Some(preset.into()),
                None if level == domain::TranscodeLevel::Simple => {
                    Some(domain::TranscodeQualityPreset::Balanced)
                }
                None => None,
            },
            bitrate_per_channel_kbps: self.bitrate_per_channel_kbps,
            channels: self
                .channels
                .map_or(domain::TranscodeAudioChannels::SameAsSource, Into::into),
            lossless: self
                .lossless
                .map_or(domain::TranscodeLosslessAudio::Keep, Into::into),
            languages: self
                .languages
                .map_or(domain::TranscodeAudioLanguages::All, Into::into),
            ffmpeg: self.ffmpeg.map(Into::into),
        }
    }
}

/// A transcode profile as sent to create or replace one.
#[derive(InputObject)]
pub struct TranscodeProfileInput {
    /// Unique ignoring case.
    name: String,
    /// Where the encode runs; decides which settings apply.
    encoder: TranscodeEncoderValue,
    /// How many settings the profile exposes.
    level: TranscodeLevelValue,
    /// Omit to copy the video unchanged.
    video: Option<TranscodeVideoInput>,
    /// Omit to copy every audio track unchanged.
    audio: Option<TranscodeAudioInput>,
}

impl From<TranscodeProfileInput> for domain::TranscodeProfileDraft {
    fn from(value: TranscodeProfileInput) -> Self {
        let level = value.level.into();
        Self {
            name: value.name,
            encoder: value.encoder.into(),
            level,
            video: value.video.map(|video| video.into_domain(level)),
            audio: value.audio.map(|audio| audio.into_domain(level)),
        }
    }
}

/// How a profile converts video.
#[derive(SimpleObject)]
pub struct TranscodeVideoPayload {
    /// The video format.
    format: TranscodeVideoFormatValue,
    /// The picture size.
    resolution: TranscodeResolutionValue,
    /// Simple's quality.
    quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's quality, 1 to 10.
    quality_scale: Option<u8>,
    /// What happens to HDR.
    hdr: TranscodeHdrValue,
    /// The bit depth.
    bit_depth: TranscodeBitDepthValue,
    /// The encode effort.
    effort: TranscodeEffortValue,
    /// Whether a GPU is used.
    hardware: TranscodeHardwareValue,
    /// Whether encoder settings are chosen by the title's content type.
    by_content: bool,
    /// Expert ffmpeg settings.
    ffmpeg: Option<FfmpegVideoSettings>,
    /// Expert rav1e settings.
    #[graphql(name = "rav1E")]
    rav1e: Option<Rav1eSettings>,
}

impl From<domain::TranscodeVideo> for TranscodeVideoPayload {
    fn from(value: domain::TranscodeVideo) -> Self {
        Self {
            format: value.format.into(),
            resolution: value.resolution.into(),
            quality_preset: value.quality_preset.map(Into::into),
            quality_scale: value.quality_scale,
            hdr: value.hdr.into(),
            bit_depth: value.bit_depth.into(),
            effort: value.effort.into(),
            hardware: value.hardware.into(),
            by_content: value.by_content,
            ffmpeg: value.ffmpeg.map(Into::into),
            rav1e: value.rav1e.map(Into::into),
        }
    }
}

/// How a profile converts audio.
#[derive(SimpleObject)]
pub struct TranscodeAudioPayload {
    /// Convert every track or add a stereo track.
    action: TranscodeAudioActionValue,
    /// The audio format.
    format: TranscodeAudioFormatValue,
    /// Simple's quality.
    quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's bitrate per channel, in kbit/s.
    bitrate_per_channel_kbps: Option<u16>,
    /// The channel layout.
    channels: TranscodeAudioChannelsValue,
    /// What happens to lossless tracks.
    lossless: TranscodeLosslessAudioValue,
    /// Which languages are kept.
    languages: TranscodeAudioLanguagesValue,
    /// Expert ffmpeg settings.
    ffmpeg: Option<FfmpegAudioSettings>,
}

impl From<domain::TranscodeAudio> for TranscodeAudioPayload {
    fn from(value: domain::TranscodeAudio) -> Self {
        Self {
            action: value.action.into(),
            format: value.format.into(),
            quality_preset: value.quality_preset.map(Into::into),
            bitrate_per_channel_kbps: value.bitrate_per_channel_kbps,
            channels: value.channels.into(),
            lossless: value.lossless.into(),
            languages: value.languages.into(),
            ffmpeg: value.ffmpeg.map(Into::into),
        }
    }
}

/// A saved transcode profile.
#[derive(SimpleObject)]
pub struct TranscodeProfilePayload {
    /// The profile's id.
    id: ID,
    /// The profile's name.
    name: String,
    /// Where the encode runs.
    encoder: TranscodeEncoderValue,
    /// How many settings the profile exposes.
    level: TranscodeLevelValue,
    /// Null when the video is copied unchanged.
    video: Option<TranscodeVideoPayload>,
    /// Null when every audio track is copied unchanged.
    audio: Option<TranscodeAudioPayload>,
    /// Rises when what the profile produces changes; a rename leaves it.
    revision: Long,
    /// When it was created.
    created_at: chrono::DateTime<chrono::Utc>,
    /// When it was last saved.
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<domain::TranscodeProfile> for TranscodeProfilePayload {
    fn from(value: domain::TranscodeProfile) -> Self {
        Self {
            id: ID(value.id),
            name: value.name,
            encoder: value.encoder.into(),
            level: value.level.into(),
            video: value.video.map(Into::into),
            audio: value.audio.map(Into::into),
            revision: Long(value.revision),
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

/// The transcode profile a quality profile names, and what is to happen to
/// the original once a transcode of it is verified and placed.
#[derive(SimpleObject)]
pub struct QualityProfileTranscodingPayload {
    /// The quality profile.
    quality_profile_id: ID,
    /// The transcode profile it names.
    transcode_profile_id: ID,
    /// What is to happen to the original.
    original: TranscodeOriginalValue,
}

impl From<domain::QualityProfileTranscoding> for QualityProfileTranscodingPayload {
    fn from(value: domain::QualityProfileTranscoding) -> Self {
        Self {
            quality_profile_id: ID(value.quality_profile_id),
            transcode_profile_id: ID(value.transcode_profile_id),
            original: value.original.into(),
        }
    }
}

/// One weekly window transcoding may run in, in the instance's local time.
/// An end not after the start runs past midnight into the next day; an end
/// equal to the start lasts a full day.
#[derive(InputObject, SimpleObject, Clone)]
#[graphql(input_name = "TranscodeWindowInput")]
pub struct TranscodeWindow {
    /// The days the window starts on.
    days: Vec<ScheduleWeekdayValue>,
    /// `HH:MM`.
    start_local: String,
    /// `HH:MM`.
    end_local: String,
}

impl From<TranscodeWindow> for transcoding::schedule::TranscodeWindow {
    fn from(value: TranscodeWindow) -> Self {
        Self {
            days: value.days.into_iter().map(Into::into).collect(),
            start_local: value.start_local,
            end_local: value.end_local,
        }
    }
}

impl From<transcoding::schedule::TranscodeWindow> for TranscodeWindow {
    fn from(value: transcoding::schedule::TranscodeWindow) -> Self {
        Self {
            days: value.days.into_iter().map(Into::into).collect(),
            start_local: value.start_local,
            end_local: value.end_local,
        }
    }
}

/// Why transcoding is not allowed now.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeBlockValue {
    /// The pause switch is on.
    Paused,
    /// Now is outside every window.
    OutsideWindow,
}

/// The transcoding settings and whether they allow transcoding at the moment
/// they were read.
#[derive(SimpleObject)]
pub struct TranscodeSettingsPayload {
    /// Whether the pause switch is on.
    paused: bool,
    /// No windows means transcoding is allowed at any time.
    windows: Vec<TranscodeWindow>,
    /// Whether transcoding is allowed at the moment the settings were read.
    allowed_now: bool,
    /// Null while allowed.
    blocked_by: Option<TranscodeBlockValue>,
    /// When the answer next changes on its own; null when it never does.
    changes_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<transcoding::TranscodeSettingsState> for TranscodeSettingsPayload {
    fn from(value: transcoding::TranscodeSettingsState) -> Self {
        Self {
            paused: value.settings.paused,
            windows: value
                .settings
                .schedule
                .windows
                .into_iter()
                .map(Into::into)
                .collect(),
            allowed_now: value.allowance.allowed,
            blocked_by: value.allowance.blocked_by.map(|block| match block {
                transcoding::schedule::TranscodeBlock::Paused => TranscodeBlockValue::Paused,
                transcoding::schedule::TranscodeBlock::OutsideWindow => {
                    TranscodeBlockValue::OutsideWindow
                }
            }),
            changes_at: value.allowance.changes_at,
        }
    }
}

/// The transcoding settings to save.
#[derive(InputObject)]
pub struct UpdateTranscodeSettingsInput {
    /// Whether the pause switch is on.
    paused: bool,
    /// At most 28 windows; an empty list allows transcoding at any time.
    windows: Vec<TranscodeWindow>,
}

/// An Expert profile's own ffmpeg arguments, passed to ffmpeg after
/// Scryer's input and before its output. Scryer refuses a second input
/// (`-i`), an output and a container (`-f`) in either text.
#[derive(InputObject, SimpleObject, Clone, Default)]
#[graphql(name = "TranscodeExpert", input_name = "TranscodeExpertInput")]
pub struct TranscodeExpert {
    /// ffmpeg video arguments, e.g. `-c:v libsvtav1 -crf 28`. Null or blank
    /// copies the video.
    pub video_arguments: Option<String>,
    /// ffmpeg audio arguments. Null or blank copies every audio track.
    pub audio_arguments: Option<String>,
}

/// One piece of a previewed ffmpeg command. The pieces, joined as they
/// are, make the command line.
#[derive(SimpleObject)]
pub struct TranscodeCommandSegment {
    /// The text, quoted as a POSIX shell reads it. The source is shown as
    /// `{input}` and the video's output as `{output}`.
    text: String,
    /// The command's own text, which the profile's arguments cannot change.
    fixed: bool,
}

/// The ffmpeg command an Expert profile's arguments run in.
#[derive(SimpleObject)]
pub struct TranscodeCommandPreview {
    segments: Vec<TranscodeCommandSegment>,
}

#[derive(Default)]
pub struct TranscodeProfileQueries;

#[Object]
impl TranscodeProfileQueries {
    /// Every transcode profile, by name.
    async fn transcode_profiles(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<TranscodeProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .list_transcode_profiles(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// The encoders a new profile may name on this host. A host too small to
    /// transcode on offers only those that run remotely.
    async fn transcode_profile_encoders(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<TranscodeEncoderValue>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .transcode_profile_encoders(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// The ffmpeg command Expert arguments run in, built as a job's command
    /// is built, for an hour-long HEVC source with one audio and one
    /// subtitle track. Arguments a job would refuse are refused the same
    /// way: the reason is the refusal's code, with `field`, `argument` and
    /// `accepted` extensions where they apply.
    async fn transcode_command_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The arguments to preview.")] expert: TranscodeExpert,
    ) -> GqlResult<TranscodeCommandPreview> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let segments = app
            .transcode_command_preview(
                &actor,
                expert.video_arguments.as_deref(),
                expert.audio_arguments.as_deref(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(TranscodeCommandPreview {
            segments: segments
                .into_iter()
                .map(|segment| TranscodeCommandSegment {
                    text: segment.text,
                    fixed: segment.fixed,
                })
                .collect(),
        })
    }

    /// The transcoding settings and whether transcoding is allowed now.
    async fn transcode_settings(&self, ctx: &Context<'_>) -> GqlResult<TranscodeSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_transcode_settings(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Each quality profile's choice of transcode profile.
    async fn quality_profile_transcodings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<QualityProfileTranscodingPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .list_quality_profile_transcodings(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(Into::into)
            .collect())
    }
}

#[derive(Default)]
pub struct TranscodeProfileMutations;

#[Object]
impl TranscodeProfileMutations {
    /// Create a transcode profile.
    async fn create_transcode_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The profile to create.")] input: TranscodeProfileInput,
    ) -> GqlResult<TranscodeProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.create_transcode_profile(&actor, input.into())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Replace a transcode profile's name and settings.
    async fn update_transcode_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The profile to replace.")] id: ID,
        #[graphql(desc = "Its new name and settings.")] input: TranscodeProfileInput,
    ) -> GqlResult<TranscodeProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.update_transcode_profile(&actor, id.as_str(), input.into())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Save the transcoding pause switch and schedule.
    async fn update_transcode_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The pause switch and the full list of windows to save.")]
        input: UpdateTranscodeSettingsInput,
    ) -> GqlResult<TranscodeSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.update_transcode_settings(
            &actor,
            transcoding::UpdateTranscodeSettings {
                paused: input.paused,
                schedule: transcoding::schedule::TranscodeSchedule {
                    windows: input.windows.into_iter().map(Into::into).collect(),
                },
            },
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// Delete a transcode profile no quality profile names.
    async fn delete_transcode_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The profile to delete.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.delete_transcode_profile(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Set the transcode profile a quality profile names and whether its
    /// original is kept, or clear it by leaving out the transcode profile.
    /// Keep or delete has no default: naming a transcode profile without
    /// `original` is refused with `TRANSCODE_PROFILE_ORIGINAL_NOT_CHOSEN`.
    async fn set_quality_profile_transcoding(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The quality profile whose choice is set.")] quality_profile_id: ID,
        #[graphql(desc = "Omit to clear the quality profile's choice.")]
        transcode_profile_id: Option<ID>,
        #[graphql(desc = "Required with a transcode profile; there is no default.")]
        original: Option<TranscodeOriginalValue>,
    ) -> GqlResult<Option<QualityProfileTranscodingPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let choice = transcode_profile_id.map(|id| (id.0, original.map(Into::into)));
        app.set_quality_profile_transcoding(&actor, quality_profile_id.as_str(), choice)
            .await
            .map(|stored| stored.map(Into::into))
            .map_err(to_gql_error)
    }
}
