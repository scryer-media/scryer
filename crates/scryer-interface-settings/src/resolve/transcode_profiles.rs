use crate::transcode_profiles::*;
use async_graphql::{Context, ID, Result as GqlResult};
use scryer_application::transcode_profiles as app_profiles;
use scryer_application::transcoding;
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::types::Long;

impl From<TranscodeExpert> for app_profiles::TranscodeExpert {
    fn from(value: TranscodeExpert) -> Self {
        Self {
            video_arguments: value.video_arguments,
            audio_arguments: value.audio_arguments,
        }
    }
}

impl From<app_profiles::TranscodeExpert> for TranscodeExpert {
    fn from(value: app_profiles::TranscodeExpert) -> Self {
        Self {
            video_arguments: value.video_arguments,
            audio_arguments: value.audio_arguments,
        }
    }
}

impl TranscodeVideoInput {
    pub(crate) fn into_domain(
        self,
        level: app_profiles::TranscodeLevel,
    ) -> app_profiles::TranscodeVideo {
        let simple = level == app_profiles::TranscodeLevel::Simple;
        app_profiles::TranscodeVideo {
            format: self
                .format
                .map_or(app_profiles::TranscodeVideoFormat::Av1, Into::into),
            resolution: self
                .resolution
                .map_or(app_profiles::TranscodeResolution::SameAsSource, Into::into),
            quality_preset: match self.quality_preset {
                Some(preset) => Some(preset.into()),
                None if simple => Some(app_profiles::TranscodeQualityPreset::Balanced),
                None => None,
            },
            quality_scale: self.quality_scale,
            hdr: self.hdr.map_or(level.default_hdr(), Into::into),
            bit_depth: self
                .bit_depth
                .map_or(app_profiles::TranscodeBitDepth::Ten, Into::into),
            effort: self
                .effort
                .map_or(app_profiles::TranscodeEffort::Slow, Into::into),
            hardware: self
                .hardware
                .map_or(app_profiles::TranscodeHardware::PreferGpu, Into::into),
            by_content: self
                .by_content
                .unwrap_or(level != app_profiles::TranscodeLevel::Expert),
        }
    }
}

impl TranscodeAudioInput {
    pub(crate) fn into_domain(
        self,
        level: app_profiles::TranscodeLevel,
    ) -> app_profiles::TranscodeAudio {
        app_profiles::TranscodeAudio {
            action: self.action.map_or(
                app_profiles::TranscodeAudioAction::ConvertEveryTrack,
                Into::into,
            ),
            format: self
                .format
                .map_or(app_profiles::TranscodeAudioFormat::Opus, Into::into),
            quality_preset: match self.quality_preset {
                Some(preset) => Some(preset.into()),
                None if level == app_profiles::TranscodeLevel::Simple => {
                    Some(app_profiles::TranscodeQualityPreset::Balanced)
                }
                None => None,
            },
            bitrate_per_channel_kbps: self.bitrate_per_channel_kbps,
            channels: self.channels.map_or(
                app_profiles::TranscodeAudioChannels::SameAsSource,
                Into::into,
            ),
            lossless: self
                .lossless
                .map_or(app_profiles::TranscodeLosslessAudio::Keep, Into::into),
            languages: self
                .languages
                .map_or(app_profiles::TranscodeAudioLanguages::All, Into::into),
        }
    }
}

impl From<TranscodeProfileInput> for app_profiles::TranscodeProfileDraft {
    fn from(value: TranscodeProfileInput) -> Self {
        let level: Option<app_profiles::TranscodeLevel> = value.level.map(Into::into);
        // Defaults follow the level; without one (a Remux profile, which
        // refuses settings) they follow Simple's.
        let defaults = level.unwrap_or(app_profiles::TranscodeLevel::Simple);
        Self {
            name: value.name,
            kind: value.kind.into(),
            level,
            video: value.video.map(|video| video.into_domain(defaults)),
            audio: value.audio.map(|audio| audio.into_domain(defaults)),
            expert: value.expert.map(Into::into),
        }
    }
}

impl From<app_profiles::TranscodeVideo> for TranscodeVideoPayload {
    fn from(value: app_profiles::TranscodeVideo) -> Self {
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
        }
    }
}

impl From<app_profiles::TranscodeAudio> for TranscodeAudioPayload {
    fn from(value: app_profiles::TranscodeAudio) -> Self {
        Self {
            action: value.action.into(),
            format: value.format.into(),
            quality_preset: value.quality_preset.map(Into::into),
            bitrate_per_channel_kbps: value.bitrate_per_channel_kbps,
            channels: value.channels.into(),
            lossless: value.lossless.into(),
            languages: value.languages.into(),
        }
    }
}

impl From<app_profiles::TranscodeProfileUser> for TranscodeProfileUser {
    fn from(value: app_profiles::TranscodeProfileUser) -> Self {
        Self {
            id: ID(value.id),
            name: value.name,
        }
    }
}

impl From<app_profiles::TranscodeProfileUsage> for TranscodeProfileUsage {
    fn from(value: app_profiles::TranscodeProfileUsage) -> Self {
        Self {
            quality_profiles: value.quality_profiles.into_iter().map(Into::into).collect(),
            rules: value.rules.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<app_profiles::TranscodeProfile> for TranscodeProfilePayload {
    fn from(value: app_profiles::TranscodeProfile) -> Self {
        Self {
            id: ID(value.id),
            name: value.name,
            kind: value.kind.into(),
            level: value.level.map(Into::into),
            video: value.video.map(Into::into),
            audio: value.audio.map(Into::into),
            expert: value.expert.map(Into::into),
            used_by: TranscodeProfileUsage::default(),
            revision: Long(value.revision),
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

impl From<app_profiles::QualityProfileTranscoding> for QualityProfileTranscodingPayload {
    fn from(value: app_profiles::QualityProfileTranscoding) -> Self {
        Self {
            quality_profile_id: ID(value.quality_profile_id),
            transcode_profile_id: ID(value.transcode_profile_id),
            original: value.original.into(),
        }
    }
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

impl From<transcoding::schedule::TranscodeBlock> for TranscodeBlockValue {
    fn from(block: transcoding::schedule::TranscodeBlock) -> Self {
        match block {
            transcoding::schedule::TranscodeBlock::Paused => Self::Paused,
            transcoding::schedule::TranscodeBlock::OutsideWindow => Self::OutsideWindow,
        }
    }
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
            blocked_by: value.allowance.blocked_by.map(Into::into),
            changes_at: value.allowance.changes_at,
        }
    }
}

/// `profiles` as payloads, with `usedBy` filled in only when `selected`:
/// one usage read for the whole list.

pub(crate) async fn profile_payloads(
    ctx: &Context<'_>,
    profiles: Vec<app_profiles::TranscodeProfile>,
    selected: bool,
) -> GqlResult<Vec<TranscodeProfilePayload>> {
    let mut usage = if selected {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_profile_usage(&actor, &profiles)
            .await
            .map_err(to_gql_error)?
    } else {
        Default::default()
    };
    Ok(profiles
        .into_iter()
        .map(|profile| {
            let used_by = usage.remove(&profile.id).unwrap_or_default();
            let mut payload = TranscodeProfilePayload::from(profile);
            payload.used_by = used_by.into();
            payload
        })
        .collect())
}

/// One profile as a payload, `usedBy` filled in only when selected.

pub(crate) async fn profile_payload(
    ctx: &Context<'_>,
    profile: app_profiles::TranscodeProfile,
) -> GqlResult<TranscodeProfilePayload> {
    let selected = ctx.look_ahead().field("usedBy").exists();
    Ok(profile_payloads(ctx, vec![profile], selected)
        .await?
        .pop()
        .expect("one profile in, one payload out"))
}

impl From<transcoding::compare::TranscodeComparison> for TranscodeComparisonPayload {
    fn from(value: transcoding::compare::TranscodeComparison) -> Self {
        use transcoding::compare::ComparisonState;
        let bytes =
            |bytes: Option<u64>| bytes.map(|bytes| Long(i64::try_from(bytes).unwrap_or(i64::MAX)));
        Self {
            id: ID(value.id),
            state: match value.state {
                ComparisonState::Running => TranscodeComparisonState::Running,
                ComparisonState::Ready => TranscodeComparisonState::Ready,
                ComparisonState::Failed => TranscodeComparisonState::Failed,
            },
            start_seconds: value.start_seconds,
            length_seconds: value.length_seconds,
            encoded_seconds: value.encoded_seconds,
            source_bytes: bytes(value.source_bytes),
            encode_bytes: bytes(value.encode_bytes),
            reason: value.reason.as_ref().map(|reason| reason.code().to_owned()),
            error_output: value.error_output,
        }
    }
}

impl From<TranscodeTestMachineInput> for app_profiles::arguments_test::TestMachine {
    fn from(value: TranscodeTestMachineInput) -> Self {
        let id = value.id.map(|id| id.0).unwrap_or_default();
        match value.kind {
            TranscodeTestMachineKind::ScryerFfmpeg => Self::ScryerFfmpeg,
            TranscodeTestMachineKind::SshHost => Self::SshHost(id),
            TranscodeTestMachineKind::RemoteWorker => Self::RemoteWorker(id),
        }
    }
}

impl From<app_profiles::arguments_test::ArgumentsTest> for TranscodeArgumentsTestPayload {
    fn from(value: app_profiles::arguments_test::ArgumentsTest) -> Self {
        Self {
            passed: value.passed,
            frames: value
                .frames
                .map(|frames| i32::try_from(frames).unwrap_or(i32::MAX)),
            seconds: value.seconds,
            error_output: value.error_output,
            reason: value.reason.as_ref().map(|reason| reason.code().to_owned()),
            argument: value.argument,
            accepted: value.accepted,
        }
    }
}

impl From<app_profiles::TranscodeVideoChoices> for TranscodeVideoChoicesPayload {
    fn from(value: app_profiles::TranscodeVideoChoices) -> Self {
        Self {
            machines: value
                .machines
                .into_iter()
                .map(|machine| TranscodeEncodingMachinePayload {
                    id: ID(machine.id),
                    name: machine.name,
                })
                .collect(),
            formats: value
                .formats
                .into_iter()
                .map(|choice| TranscodeVideoFormatChoicePayload {
                    format: choice.format.into(),
                    software_machine_ids: choice.software.into_iter().map(ID).collect(),
                    hardware_machine_ids: choice.hardware.into_iter().map(ID).collect(),
                    hardware_encoders: choice
                        .hardware_encoders
                        .into_iter()
                        .map(str::to_string)
                        .collect(),
                })
                .collect(),
            tone_mapping_machine_ids: value.tone_mapping.into_iter().map(ID).collect(),
        }
    }
}
