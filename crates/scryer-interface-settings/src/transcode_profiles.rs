use async_graphql::{Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject};
use scryer_application::transcode_profiles as domain;
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::types::Long;

/// A GraphQL enum mirroring a domain enum, converted both ways.
macro_rules! mirrored_enum {
    ($(#[$meta:meta])* $name:ident => $domain:ident { $($(#[$vmeta:meta])* $variant:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Enum, Copy, Clone, Eq, PartialEq)]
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
    TranscodeLevelValue => TranscodeLevel { Simple, Intermediate, Expert }
);
mirrored_enum!(
    /// What a quality profile does with the file a transcode was made from.
    /// Stored only; nothing acts on it yet.
    TranscodeOriginalValue => TranscodeOriginal { Keep, Delete }
);
mirrored_enum!(
    /// The video format an encode produces.
    TranscodeVideoFormatValue => TranscodeVideoFormat { Av1, Hevc }
);
mirrored_enum!(
    /// The picture size an encode produces. It never scales up.
    TranscodeResolutionValue => TranscodeResolution { SameAsSource, P2160, P1080, P720, P480 }
);
mirrored_enum!(
    /// Simple's quality choice.
    TranscodeQualityPresetValue => TranscodeQualityPreset { High, Balanced, SmallFile }
);
mirrored_enum!(
    /// What an encode does with HDR and Dolby Vision.
    TranscodeHdrValue => TranscodeHdr { Automatic, ToSdr, Keep, KeepDropDolbyVision }
);
mirrored_enum!(
    /// The bit depth an encode produces.
    TranscodeBitDepthValue => TranscodeBitDepth { Ten, Eight, SameAsSource }
);
mirrored_enum!(
    /// How much time an encode spends for a smaller file.
    TranscodeEffortValue => TranscodeEffort { Slow, Normal, Fast }
);
mirrored_enum!(
    /// Whether a remote worker encodes on a GPU.
    TranscodeHardwareValue => TranscodeHardware { PreferGpu, GpuOnly, CpuOnly }
);
mirrored_enum!(
    /// Whether audio tracks are converted or a stereo track is added.
    TranscodeAudioActionValue => TranscodeAudioAction { ConvertEveryTrack, AddStereoTrack }
);
mirrored_enum!(
    /// The audio format an encode produces.
    TranscodeAudioFormatValue => TranscodeAudioFormat { Opus, Aac }
);
mirrored_enum!(
    /// The channel layout converted audio gets.
    TranscodeAudioChannelsValue => TranscodeAudioChannels { Stereo, SameAsSource, Surround51 }
);
mirrored_enum!(
    /// Whether lossless audio tracks are kept or converted.
    TranscodeLosslessAudioValue => TranscodeLosslessAudio { Keep, Convert }
);
mirrored_enum!(
    /// Which audio languages an encode keeps.
    TranscodeAudioLanguagesValue => TranscodeAudioLanguages { All, OriginalAndUser }
);
mirrored_enum!(
    /// What rav1e tunes for.
    Rav1eTuneValue => Rav1eTune { Psnr, Psychovisual }
);

/// ffmpeg's video settings for an Expert remote-worker profile.
#[derive(InputObject, SimpleObject, Clone, Default)]
#[graphql(input_name = "FfmpegVideoSettingsInput")]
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
    #[graphql(default)]
    pub deinterlace: bool,
    pub encoder_params: Option<String>,
    pub extra_args: Option<String>,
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
        }
    }
}

/// rav1e's settings for an Expert in-Scryer profile.
#[derive(InputObject, SimpleObject, Clone, Default)]
#[graphql(input_name = "Rav1eSettingsInput")]
pub struct Rav1eSettings {
    pub speed: Option<u8>,
    pub quantizer: Option<u8>,
    pub tiles: Option<u16>,
    pub min_keyframe_interval: Option<u32>,
    pub max_keyframe_interval: Option<u32>,
    pub tune: Option<Rav1eTuneValue>,
    pub film_grain: Option<u8>,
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
    format: Option<TranscodeVideoFormatValue>,
    resolution: Option<TranscodeResolutionValue>,
    /// Simple's quality.
    quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's quality, 1 to 10. Required at those levels.
    quality_scale: Option<u8>,
    hdr: Option<TranscodeHdrValue>,
    bit_depth: Option<TranscodeBitDepthValue>,
    effort: Option<TranscodeEffortValue>,
    hardware: Option<TranscodeHardwareValue>,
    /// Expert, remote worker only.
    ffmpeg: Option<FfmpegVideoSettings>,
    /// Expert, in Scryer only.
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
    action: Option<TranscodeAudioActionValue>,
    format: Option<TranscodeAudioFormatValue>,
    /// Simple's quality.
    quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's bitrate per channel, in kbit/s. Required at
    /// those levels: 32, 48, 64, 80, 96, 128 or 160.
    bitrate_per_channel_kbps: Option<u16>,
    channels: Option<TranscodeAudioChannelsValue>,
    lossless: Option<TranscodeLosslessAudioValue>,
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
    name: String,
    encoder: TranscodeEncoderValue,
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

#[derive(SimpleObject)]
pub struct TranscodeVideoPayload {
    format: TranscodeVideoFormatValue,
    resolution: TranscodeResolutionValue,
    quality_preset: Option<TranscodeQualityPresetValue>,
    quality_scale: Option<u8>,
    hdr: TranscodeHdrValue,
    bit_depth: TranscodeBitDepthValue,
    effort: TranscodeEffortValue,
    hardware: TranscodeHardwareValue,
    ffmpeg: Option<FfmpegVideoSettings>,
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
            ffmpeg: value.ffmpeg.map(Into::into),
            rav1e: value.rav1e.map(Into::into),
        }
    }
}

#[derive(SimpleObject)]
pub struct TranscodeAudioPayload {
    action: TranscodeAudioActionValue,
    format: TranscodeAudioFormatValue,
    quality_preset: Option<TranscodeQualityPresetValue>,
    bitrate_per_channel_kbps: Option<u16>,
    channels: TranscodeAudioChannelsValue,
    lossless: TranscodeLosslessAudioValue,
    languages: TranscodeAudioLanguagesValue,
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
    id: ID,
    name: String,
    encoder: TranscodeEncoderValue,
    level: TranscodeLevelValue,
    /// Null when the video is copied unchanged.
    video: Option<TranscodeVideoPayload>,
    /// Null when every audio track is copied unchanged.
    audio: Option<TranscodeAudioPayload>,
    /// Rises when what the profile produces changes; a rename leaves it.
    revision: Long,
    created_at: chrono::DateTime<chrono::Utc>,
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
/// the original. Stored only; nothing transcodes or deletes a file because of it.
#[derive(SimpleObject)]
pub struct QualityProfileTranscodingPayload {
    quality_profile_id: ID,
    transcode_profile_id: ID,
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
        input: TranscodeProfileInput,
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
        id: ID,
        input: TranscodeProfileInput,
    ) -> GqlResult<TranscodeProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.update_transcode_profile(&actor, id.as_str(), input.into())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Delete a transcode profile no quality profile names.
    async fn delete_transcode_profile(&self, ctx: &Context<'_>, id: ID) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.delete_transcode_profile(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Set the transcode profile a quality profile names and whether its
    /// original is kept, or clear it by leaving out the transcode profile.
    /// Only stored: nothing transcodes or deletes a file because of it.
    async fn set_quality_profile_transcoding(
        &self,
        ctx: &Context<'_>,
        quality_profile_id: ID,
        #[graphql(desc = "Omit to clear the quality profile's choice.")]
        transcode_profile_id: Option<ID>,
        #[graphql(desc = "Defaults to KEEP.")] original: Option<TranscodeOriginalValue>,
    ) -> GqlResult<Option<QualityProfileTranscodingPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let choice = transcode_profile_id.map(|id| {
            (
                id.0,
                original.map_or(domain::TranscodeOriginal::Keep, Into::into),
            )
        });
        app.set_quality_profile_transcoding(&actor, quality_profile_id.as_str(), choice)
            .await
            .map(|stored| stored.map(Into::into))
            .map_err(to_gql_error)
    }
}
