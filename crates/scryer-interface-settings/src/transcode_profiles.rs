use crate::resolve::*;
use async_graphql::{Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject};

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

        #[cfg(feature = "resolvers")]
        impl From<$name> for app_profiles::$domain {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => Self::$variant),+
                }
            }
        }

        #[cfg(feature = "resolvers")]
        impl From<app_profiles::$domain> for $name {
            fn from(value: app_profiles::$domain) -> Self {
                match value {
                    $(app_profiles::$domain::$variant => Self::$variant),+
                }
            }
        }
    };
}

mirrored_enum!(
    /// What a transcode profile does with the files it is given.
    TranscodeProfileKindValue => TranscodeProfileKind {
        /// Re-encodes the video, the audio, or both, at the profile's level.
        Encode,
        /// Copies a Blu-ray disc's title into one Matroska file in its
        /// original codecs. Any other file gets no job.
        Remux,
    }
);
mirrored_enum!(
    /// How much of the encoder an Encode profile exposes.
    TranscodeLevelValue => TranscodeLevel {
        /// A few plain choices.
        Simple,
        /// Adds a quality scale and the main encoder choices.
        Intermediate,
        /// The operator's own ffmpeg arguments for video and audio.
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
        /// H.264, always 8-bit SDR: an HDR source is tone mapped.
        #[graphql(name = "H264")]
        H264,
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

/// How a profile converts video. A setting left out takes the level's default:
/// AV1, the source's size, Balanced at Simple, the best result on HDR, bit
/// depth and effort, and a GPU when one is offered.
#[derive(InputObject)]
pub struct TranscodeVideoInput {
    /// Defaults to AV1.
    pub(crate) format: Option<TranscodeVideoFormatValue>,
    /// Defaults to the source's size.
    pub(crate) resolution: Option<TranscodeResolutionValue>,
    /// Simple's quality.
    pub(crate) quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's quality, 1 to 10. Required at those levels.
    pub(crate) quality_scale: Option<u8>,
    /// Defaults to the level's choice.
    pub(crate) hdr: Option<TranscodeHdrValue>,
    /// Defaults to 10-bit.
    pub(crate) bit_depth: Option<TranscodeBitDepthValue>,
    /// Defaults to Slow.
    pub(crate) effort: Option<TranscodeEffortValue>,
    /// Defaults to a GPU when one is offered.
    pub(crate) hardware: Option<TranscodeHardwareValue>,
    /// Choose encoder settings by the title's content type. Defaults to on,
    /// except at Expert, which refuses it; Simple refuses it off.
    pub(crate) by_content: Option<bool>,
}

/// How a profile converts audio. A setting left out takes the level's default:
/// convert every track to Opus, Balanced at Simple, the source's channels,
/// lossless tracks kept, and every language kept.
#[derive(InputObject)]
pub struct TranscodeAudioInput {
    /// Defaults to converting every track.
    pub(crate) action: Option<TranscodeAudioActionValue>,
    /// Defaults to Opus.
    pub(crate) format: Option<TranscodeAudioFormatValue>,
    /// Simple's quality.
    pub(crate) quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's bitrate per channel, in kbit/s. Required at
    /// those levels: 32, 48, 64, 80, 96, 128 or 160.
    pub(crate) bitrate_per_channel_kbps: Option<u16>,
    /// Defaults to the source's channels.
    pub(crate) channels: Option<TranscodeAudioChannelsValue>,
    /// Defaults to keeping lossless tracks.
    pub(crate) lossless: Option<TranscodeLosslessAudioValue>,
    /// Defaults to every language.
    pub(crate) languages: Option<TranscodeAudioLanguagesValue>,
}

/// A transcode profile as sent to create or replace one.
#[derive(InputObject)]
pub struct TranscodeProfileInput {
    /// Unique ignoring case.
    pub(crate) name: String,
    /// Encode, or Remux for Blu-ray discs only.
    pub(crate) kind: TranscodeProfileKindValue,
    /// How many settings the profile exposes. Required for ENCODE; refused
    /// for REMUX.
    pub(crate) level: Option<TranscodeLevelValue>,
    /// Simple and Intermediate. Omit to copy the video unchanged. Refused at
    /// EXPERT and for REMUX.
    pub(crate) video: Option<TranscodeVideoInput>,
    /// Simple and Intermediate. Omit to copy every audio track unchanged.
    /// Refused at EXPERT and for REMUX.
    pub(crate) audio: Option<TranscodeAudioInput>,
    /// EXPERT only: at least one of the two texts must be set.
    pub(crate) expert: Option<TranscodeExpert>,
}

/// How a profile converts video.
#[derive(SimpleObject)]
pub struct TranscodeVideoPayload {
    /// The video format.
    pub(crate) format: TranscodeVideoFormatValue,
    /// The picture size.
    pub(crate) resolution: TranscodeResolutionValue,
    /// Simple's quality.
    pub(crate) quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's quality, 1 to 10.
    pub(crate) quality_scale: Option<u8>,
    /// What happens to HDR.
    pub(crate) hdr: TranscodeHdrValue,
    /// The bit depth.
    pub(crate) bit_depth: TranscodeBitDepthValue,
    /// The encode effort.
    pub(crate) effort: TranscodeEffortValue,
    /// Whether a GPU is used.
    pub(crate) hardware: TranscodeHardwareValue,
    /// Whether encoder settings are chosen by the title's content type.
    pub(crate) by_content: bool,
}

/// How a profile converts audio.
#[derive(SimpleObject)]
pub struct TranscodeAudioPayload {
    /// Convert every track or add a stereo track.
    pub(crate) action: TranscodeAudioActionValue,
    /// The audio format.
    pub(crate) format: TranscodeAudioFormatValue,
    /// Simple's quality.
    pub(crate) quality_preset: Option<TranscodeQualityPresetValue>,
    /// Intermediate's and Expert's bitrate per channel, in kbit/s.
    pub(crate) bitrate_per_channel_kbps: Option<u16>,
    /// The channel layout.
    pub(crate) channels: TranscodeAudioChannelsValue,
    /// What happens to lossless tracks.
    pub(crate) lossless: TranscodeLosslessAudioValue,
    /// Which languages are kept.
    pub(crate) languages: TranscodeAudioLanguagesValue,
}

/// A quality profile or lifecycle rule that names a transcode profile.
#[derive(SimpleObject, Clone)]
pub struct TranscodeProfileUser {
    /// The quality profile's or rule's id.
    pub(crate) id: ID,
    /// Its name.
    pub(crate) name: String,
}

/// What names a transcode profile.
#[derive(SimpleObject, Clone, Default)]
pub struct TranscodeProfileUsage {
    /// The quality profiles that choose it, by name.
    pub(crate) quality_profiles: Vec<TranscodeProfileUser>,
    /// The lifecycle rules whose transcode step names it in the revision in
    /// force, by name. Empty for a viewer who may not see rules.
    pub(crate) rules: Vec<TranscodeProfileUser>,
}

/// A saved transcode profile.
#[derive(SimpleObject)]
pub struct TranscodeProfilePayload {
    /// The profile's id.
    pub(crate) id: ID,
    /// The profile's name.
    pub(crate) name: String,
    /// Encode, or Remux for Blu-ray discs only.
    pub(crate) kind: TranscodeProfileKindValue,
    /// How many settings an Encode profile exposes; null for Remux.
    pub(crate) level: Option<TranscodeLevelValue>,
    /// Null when the video is copied unchanged, at Expert and for Remux.
    pub(crate) video: Option<TranscodeVideoPayload>,
    /// Null when every audio track is copied unchanged, at Expert and for
    /// Remux.
    pub(crate) audio: Option<TranscodeAudioPayload>,
    /// An Expert profile's own ffmpeg arguments; null otherwise.
    pub(crate) expert: Option<TranscodeExpert>,
    /// The quality profiles and lifecycle rules that name the profile.
    /// Computed only when selected.
    pub(crate) used_by: TranscodeProfileUsage,
    /// Rises when what the profile produces changes; a rename leaves it.
    pub(crate) revision: Long,
    /// When it was created.
    pub(crate) created_at: chrono::DateTime<chrono::Utc>,
    /// When it was last saved.
    pub(crate) updated_at: chrono::DateTime<chrono::Utc>,
}

/// The transcode profile a quality profile names, and what is to happen to
/// the original once a transcode of it is verified and placed.
#[derive(SimpleObject)]
pub struct QualityProfileTranscodingPayload {
    /// The quality profile.
    pub(crate) quality_profile_id: ID,
    /// The transcode profile it names.
    pub(crate) transcode_profile_id: ID,
    /// What is to happen to the original.
    pub(crate) original: TranscodeOriginalValue,
}

/// One weekly window transcoding may run in, in the instance's local time.
/// An end not after the start runs past midnight into the next day; an end
/// equal to the start lasts a full day.
#[derive(InputObject, SimpleObject, Clone)]
#[graphql(input_name = "TranscodeWindowInput")]
pub struct TranscodeWindow {
    /// The days the window starts on.
    pub(crate) days: Vec<ScheduleWeekdayValue>,
    /// `HH:MM`.
    pub(crate) start_local: String,
    /// `HH:MM`.
    pub(crate) end_local: String,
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
    pub(crate) paused: bool,
    /// No windows means transcoding is allowed at any time.
    pub(crate) windows: Vec<TranscodeWindow>,
    /// Whether transcoding is allowed at the moment the settings were read.
    pub(crate) allowed_now: bool,
    /// Null while allowed.
    pub(crate) blocked_by: Option<TranscodeBlockValue>,
    /// When the answer next changes on its own; null when it never does.
    pub(crate) changes_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// The transcoding settings to save.
#[derive(InputObject)]
pub struct UpdateTranscodeSettingsInput {
    /// Whether the pause switch is on.
    paused: bool,
    /// At most 28 windows; an empty list allows transcoding at any time.
    windows: Vec<TranscodeWindow>,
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
    /// The command, in order: what Scryer sets and the profile's own
    /// arguments, each marked as which.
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
        let profiles = app
            .list_transcode_profiles(&actor)
            .await
            .map_err(to_gql_error)?;
        let selected = ctx.look_ahead().field("usedBy").exists();
        profile_payloads(ctx, profiles, selected).await
    }

    /// The video formats and hardware a profile is offered: those Scryer
    /// supports that at least one of this instance's machines reported in
    /// its last check-in, connected or not, each with the machines that have
    /// it. While no machine has checked in, `machines` is empty and every
    /// choice is offered. A job still refuses a choice no connected machine
    /// can run.
    async fn transcode_profile_video_choices(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<TranscodeVideoChoicesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_profile_video_choices(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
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

    /// The viewer's comparison of a profile's encode with its source, if
    /// they have one. Its two files are served at
    /// `/api/transcode-comparisons/{id}/source` and `.../encode` once it is
    /// `READY`.
    async fn transcode_comparison(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<TranscodeComparisonPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_comparison(&actor)
            .await
            .map(|comparison| comparison.map(Into::into))
            .map_err(to_gql_error)
    }
}

/// Where a comparison of a profile's encode with its source stands.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum TranscodeComparisonState {
    /// The machine copies and encodes the stretch.
    Running,
    /// Both files can be fetched.
    Ready,
    /// It ended without both files; `reason` says why.
    Failed,
}

/// A comparison of a profile's encode with its source: a stretch of a
/// file's video copied as it is, and that copy encoded with the profile.
#[derive(SimpleObject)]
pub struct TranscodeComparisonPayload {
    /// Names the comparison in its files' paths.
    pub(crate) id: ID,
    /// Where it stands.
    pub(crate) state: TranscodeComparisonState,
    /// Where the stretch was asked to start, in seconds. The copy starts on
    /// the key frame at or before it.
    pub(crate) start_seconds: f64,
    /// How long the stretch is, in seconds.
    pub(crate) length_seconds: f64,
    /// How much of the stretch the encode has got through, in seconds, as
    /// the machine last reported it. At most `lengthSeconds`.
    pub(crate) encoded_seconds: f64,
    /// The copied stretch's size, once it arrived.
    pub(crate) source_bytes: Option<Long>,
    /// The encode's size, once it arrived.
    pub(crate) encode_bytes: Option<Long>,
    /// Why a comparison failed: a `TRANSCODE_TEST_*` reason, the machine's
    /// guard code for a pass it refused, or its pass end code.
    pub(crate) reason: Option<String>,
    /// What the machine said of a failure, for people.
    pub(crate) error_output: Option<String>,
}

/// What to compare: a library file, a profile's settings, and where to
/// start.
#[derive(InputObject)]
pub struct TranscodeComparisonInput {
    /// The library file whose video is compared.
    media_file_id: ID,
    /// The profile's settings as they stand, saved or not. They are checked
    /// as a save checks them, except that the name may be blank, and nothing
    /// is stored.
    profile: TranscodeProfileInput,
    /// Where the stretch starts, in seconds from the file's start.
    start_seconds: f64,
    /// Where the copy and the encode run.
    machine: TranscodeTestMachineInput,
}

/// The kind of machine a test of Expert arguments runs on.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum TranscodeTestMachineKind {
    /// Scryer's own ffmpeg, through Scryer's own worker.
    ScryerFfmpeg,
    /// An SSH host, through the worker Scryer starts on it.
    SshHost,
    /// A connected remote worker.
    RemoteWorker,
}

/// The machine a test of Expert arguments runs on.
#[derive(InputObject)]
pub struct TranscodeTestMachineInput {
    /// Which kind of machine it is.
    pub(crate) kind: TranscodeTestMachineKind,
    /// The SSH host's or the worker's id; not used for Scryer's own ffmpeg.
    pub(crate) id: Option<ID>,
}

/// How a test of Expert arguments ended. A test the machine did not take
/// is refused instead, with a `TRANSCODE_TEST_*` reason.
#[derive(SimpleObject)]
pub struct TranscodeArgumentsTestPayload {
    /// ffmpeg exited 0.
    pub(crate) passed: bool,
    /// The frames ffmpeg last reported.
    pub(crate) frames: Option<i32>,
    /// The output length ffmpeg last reported, in seconds.
    pub(crate) seconds: Option<f64>,
    /// The end of ffmpeg's log, for a test that did not pass.
    pub(crate) error_output: Option<String>,
    /// Why the test ended other than by ffmpeg's exit:
    /// `TRANSCODE_TEST_TIMED_OUT`, `TRANSCODE_TEST_MACHINE_UNABLE`, or the
    /// code the machine refused the arguments with.
    pub(crate) reason: Option<String>,
    /// The argument the machine refused, when it named one.
    pub(crate) argument: Option<String>,
    /// The spelling the machine accepts instead, when it named one.
    pub(crate) accepted: Option<String>,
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
        let profile = app
            .create_transcode_profile(&actor, input.into())
            .await
            .map_err(to_gql_error)?;
        profile_payload(ctx, profile).await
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
        let profile = app
            .update_transcode_profile(&actor, id.as_str(), input.into())
            .await
            .map_err(to_gql_error)?;
        profile_payload(ctx, profile).await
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
            transcoding::TranscodeSettings {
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

    /// Test Expert arguments with a very short encode of generated input
    /// on a machine. Takes the permission writing them takes. The result
    /// reports what ffmpeg said; a machine that cannot take the test now
    /// (unknown, not connected, too old, busy) is refused with a
    /// `TRANSCODE_TEST_*` reason, and a test neither waits for nor
    /// interrupts a job.
    async fn test_transcode_arguments(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The arguments to test.")] expert: TranscodeExpert,
        #[graphql(desc = "Where to run the test.")] machine: TranscodeTestMachineInput,
    ) -> GqlResult<TranscodeArgumentsTestPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.test_transcode_arguments(&actor, &expert.into(), machine.into())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Compare a profile's encode with its source: the machine copies 30
    /// seconds of the file's video from the key frame at or before the
    /// start, and encodes that copy with the given settings as a job would.
    /// The settings need not be saved, and are not saved by this. Replaces
    /// the viewer's last comparison. Returns once the machine has it; read
    /// its end with `transcodeComparison`. A comparison the machine cannot
    /// take now, or a file or profile it cannot show, is refused with a
    /// `TRANSCODE_TEST_*` reason.
    async fn start_transcode_comparison(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "What to compare.")] input: TranscodeComparisonInput,
    ) -> GqlResult<TranscodeComparisonPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.start_transcode_comparison(
            &actor,
            transcoding::compare::ComparisonRequest {
                media_file_id: input.media_file_id.0,
                profile: input.profile.into(),
                start_seconds: input.start_seconds,
                machine: input.machine.into(),
            },
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// Stop the viewer's test of Expert arguments that has not ended: the
    /// machine stops ffmpeg, and the waiting `testTranscodeArguments`
    /// answers with the reason `TRANSCODE_TEST_CANCELLED`. Returns whether a
    /// stop was asked for; `false` when the viewer has no test running.
    async fn cancel_transcode_arguments_test(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.cancel_transcode_arguments_test(&actor)
            .await
            .map_err(to_gql_error)
    }

    /// Stop the viewer's comparison while it runs: the machine stops the
    /// encode and is free again, and the comparison is removed. Returns
    /// whether one was stopped; `false` when the viewer has no running
    /// comparison with that id.
    async fn cancel_transcode_comparison(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The comparison to stop.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.cancel_transcode_comparison(&actor, id.as_str())
            .await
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

/// A machine this instance encodes on.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeEncodingMachine")]
pub struct TranscodeEncodingMachinePayload {
    /// Its worker id.
    pub(crate) id: ID,
    /// Its worker name.
    pub(crate) name: String,
}

/// What this instance's machines can encode in one video format.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeVideoFormatChoice")]
pub struct TranscodeVideoFormatChoicePayload {
    /// The video format.
    pub(crate) format: TranscodeVideoFormatValue,
    /// Ids of the machines with a software encoder for it.
    pub(crate) software_machine_ids: Vec<ID>,
    /// Ids of the machines with a hardware encoder for it that passed its
    /// probe.
    pub(crate) hardware_machine_ids: Vec<ID>,
    /// Those hardware encoders, by ffmpeg name.
    pub(crate) hardware_encoders: Vec<String>,
}

/// The video formats and hardware a profile is offered.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeVideoChoices")]
pub struct TranscodeVideoChoicesPayload {
    /// The machines that reported; empty while none has.
    pub(crate) machines: Vec<TranscodeEncodingMachinePayload>,
    /// Every video format Scryer encodes, with the machines that can.
    pub(crate) formats: Vec<TranscodeVideoFormatChoicePayload>,
    /// Ids of the machines that convert HDR to SDR, which an SDR profile
    /// needs for an HDR source.
    pub(crate) tone_mapping_machine_ids: Vec<ID>,
}
