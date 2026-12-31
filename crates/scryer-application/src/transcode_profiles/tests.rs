use super::*;

pub(crate) fn simple_video() -> TranscodeVideo {
    TranscodeVideo {
        format: TranscodeVideoFormat::Av1,
        resolution: TranscodeResolution::SameAsSource,
        quality_preset: Some(TranscodeQualityPreset::Balanced),
        quality_scale: None,
        hdr: TranscodeHdr::Automatic,
        bit_depth: TranscodeBitDepth::Ten,
        effort: TranscodeEffort::Slow,
        hardware: TranscodeHardware::PreferGpu,
        by_content: true,
    }
}

pub(crate) fn simple_audio() -> TranscodeAudio {
    TranscodeAudio {
        action: TranscodeAudioAction::ConvertEveryTrack,
        format: TranscodeAudioFormat::Opus,
        quality_preset: Some(TranscodeQualityPreset::Balanced),
        bitrate_per_channel_kbps: None,
        channels: TranscodeAudioChannels::SameAsSource,
        lossless: TranscodeLosslessAudio::Keep,
        languages: TranscodeAudioLanguages::All,
    }
}

pub(crate) fn simple_draft(name: &str) -> TranscodeProfileDraft {
    TranscodeProfileDraft {
        name: name.to_string(),
        kind: TranscodeProfileKind::Encode,
        level: Some(TranscodeLevel::Simple),
        video: Some(simple_video()),
        audio: Some(simple_audio()),
        expert: None,
    }
}

pub(crate) fn remux_draft(name: &str) -> TranscodeProfileDraft {
    TranscodeProfileDraft {
        name: name.to_string(),
        kind: TranscodeProfileKind::Remux,
        level: None,
        video: None,
        audio: None,
        expert: None,
    }
}

fn intermediate_draft() -> TranscodeProfileDraft {
    let mut video = simple_video();
    video.quality_preset = None;
    video.quality_scale = Some(7);
    video.hdr = TranscodeHdr::Keep;
    let mut audio = simple_audio();
    audio.quality_preset = None;
    audio.bitrate_per_channel_kbps = Some(64);
    TranscodeProfileDraft {
        name: "Intermediate".to_string(),
        kind: TranscodeProfileKind::Encode,
        level: Some(TranscodeLevel::Intermediate),
        video: Some(video),
        audio: Some(audio),
        expert: None,
    }
}

/// Expert: ffmpeg arguments and nothing else.
pub(crate) fn expert_arguments_draft(
    video: Option<&str>,
    audio: Option<&str>,
) -> TranscodeProfileDraft {
    TranscodeProfileDraft {
        name: "Expert".to_string(),
        kind: TranscodeProfileKind::Encode,
        level: Some(TranscodeLevel::Expert),
        video: None,
        audio: None,
        expert: Some(TranscodeExpert {
            video_arguments: video.map(str::to_string),
            audio_arguments: audio.map(str::to_string),
        }),
    }
}

/// The value of the refusal fact `key`.
fn fact_of(error: &AppError, key: &str) -> Option<String> {
    error
        .refusal_facts()
        .iter()
        .find(|fact| fact.key == key)
        .map(|fact| match &fact.value {
            crate::RefusalFactValue::Text(text) => text.clone(),
            crate::RefusalFactValue::List(values) => values.join(","),
        })
}

/// The reason and `field` fact a refusal carries.
fn refusal_of(draft: &TranscodeProfileDraft) -> (&'static str, Option<String>) {
    let error = draft.validate().expect_err("the draft is refused");
    let field = fact_of(&error, refusal::FIELD_FACT);
    (error.validation_reason().expect("a named refusal"), field)
}

#[cfg_attr(unit_test_group = "5", test)]
fn each_level_accepts_its_own_settings() {
    simple_draft("Simple").validate().expect("simple");
    intermediate_draft().validate().expect("intermediate");

    expert_arguments_draft(
        Some("-c:v libsvtav1 -crf 28 -preset 4"),
        Some("-c:a libopus -b:a 128k"),
    )
    .validate()
    .expect("expert on a worker");
    expert_arguments_draft(Some("-c:v libx265 -crf 20"), None)
        .validate()
        .expect("audio copied");
    expert_arguments_draft(None, Some("-c:a libopus"))
        .validate()
        .expect("video copied");

    let mut gpu_at_simple = simple_draft("Simple on a GPU");
    for hardware in [
        TranscodeHardware::PreferGpu,
        TranscodeHardware::GpuOnly,
        TranscodeHardware::CpuOnly,
    ] {
        gpu_at_simple.video.as_mut().unwrap().hardware = hardware;
        gpu_at_simple
            .validate()
            .expect("Simple takes every hardware choice");
    }

    remux_draft("Remux")
        .validate()
        .expect("a remux takes nothing");

    let mut video_only = simple_draft("Video only");
    video_only.audio = None;
    video_only.validate().expect("audio copied");
    let mut audio_only = simple_draft("Audio only");
    audio_only.video = None;
    audio_only.validate().expect("video copied");
}

#[cfg_attr(unit_test_group = "5", test)]
fn a_profile_needs_a_name_of_bounded_length_and_something_to_convert() {
    assert_eq!(
        refusal_of(&simple_draft("").normalized()),
        (
            refusal::TranscodeProfileReason::NameRequired.code(),
            Some("name".to_string())
        )
    );
    assert_eq!(
        refusal_of(&simple_draft("   ").normalized()),
        (
            refusal::TranscodeProfileReason::NameRequired.code(),
            Some("name".to_string())
        )
    );
    simple_draft(&"n".repeat(NAME_MAX_CHARS))
        .validate()
        .expect("a name at the limit");
    assert_eq!(
        refusal_of(&simple_draft(&"n".repeat(NAME_MAX_CHARS + 1))),
        (
            refusal::TranscodeProfileReason::NameTooLong.code(),
            Some("name".to_string())
        )
    );
    // An Encode profile that copies everything is refused: that is Remux.
    let mut copies_everything = simple_draft("Copy");
    copies_everything.video = None;
    copies_everything.audio = None;
    assert_eq!(
        refusal_of(&copies_everything),
        (
            refusal::TranscodeProfileReason::NothingToEncode.code(),
            Some("video".to_string())
        )
    );
}

#[cfg_attr(unit_test_group = "5", test)]
fn an_encode_profile_needs_a_level_and_a_remux_profile_takes_no_settings() {
    let mut no_level = simple_draft("No level");
    no_level.level = None;
    assert_eq!(
        refusal_of(&no_level),
        (
            refusal::TranscodeProfileReason::SettingRequired.code(),
            Some("level".to_string())
        )
    );

    #[allow(clippy::type_complexity)]
    let cases: Vec<(fn(&mut TranscodeProfileDraft), &str)> = vec![
        (|d| d.level = Some(TranscodeLevel::Simple), "level"),
        (|d| d.video = Some(simple_video()), "video"),
        (|d| d.audio = Some(simple_audio()), "audio"),
        (
            |d| {
                d.expert = Some(TranscodeExpert {
                    video_arguments: Some("-c:v libsvtav1".to_string()),
                    audio_arguments: None,
                })
            },
            "expert",
        ),
    ];
    for (change, field) in cases {
        let mut draft = remux_draft("Remux");
        change(&mut draft);
        assert_eq!(
            refusal_of(&draft),
            (
                refusal::TranscodeProfileReason::SettingNotForKind.code(),
                Some(field.to_string())
            ),
            "{field}"
        );
    }
}

#[cfg_attr(unit_test_group = "5", test)]
fn expert_on_a_worker_takes_arguments_only() {
    let mut with_video = expert_arguments_draft(Some("-c:v libsvtav1"), None);
    with_video.video = Some(simple_video());
    assert_eq!(
        refusal_of(&with_video),
        (
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            Some("video".to_string())
        )
    );
    let mut with_audio = expert_arguments_draft(Some("-c:v libsvtav1"), None);
    with_audio.audio = Some(simple_audio());
    assert_eq!(
        refusal_of(&with_audio),
        (
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            Some("audio".to_string())
        )
    );
    let mut none = expert_arguments_draft(None, None);
    none.expert = None;
    assert_eq!(
        refusal_of(&none),
        (
            refusal::TranscodeProfileReason::NothingToEncode.code(),
            Some("expert".to_string())
        )
    );
    // Blank texts are dropped by normalizing, which leaves nothing.
    assert_eq!(
        refusal_of(&expert_arguments_draft(Some("   "), Some("")).normalized()),
        (
            refusal::TranscodeProfileReason::NothingToEncode.code(),
            Some("expert".to_string())
        )
    );

    let mut arguments_at_intermediate = intermediate_draft();
    arguments_at_intermediate.expert = expert_arguments_draft(Some("-c:v libsvtav1"), None).expert;
    assert_eq!(
        refusal_of(&arguments_at_intermediate),
        (
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            Some("expert".to_string())
        )
    );
    // Expert takes ffmpeg arguments only, never the modelled settings.
    let mut modelled_at_expert = intermediate_draft();
    modelled_at_expert.level = Some(TranscodeLevel::Expert);
    modelled_at_expert.expert = expert_arguments_draft(Some("-c:v libsvtav1"), None).expert;
    assert_eq!(
        refusal_of(&modelled_at_expert),
        (
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            Some("video".to_string())
        )
    );
}

#[cfg_attr(unit_test_group = "5", test)]
fn expert_arguments_are_refused_by_the_command_guard_with_their_side_and_argument() {
    use scryer_transcode_command::codes;
    type Case<'a> = (
        Option<&'a str>,
        Option<&'a str>,
        &'a str,
        &'a str,
        Option<&'a str>,
    );
    let cases: Vec<Case<'_>> = vec![
        (
            Some("-c:v libsvtav1 -i other.mkv"),
            None,
            codes::EXPERT_OPTION,
            "expert.videoArguments",
            Some("-i"),
        ),
        (
            Some("-c:v libsvtav1 -xerror /tmp/out.mkv"),
            None,
            codes::EXPERT_OPTION,
            "expert.videoArguments",
            Some("-xerror"),
        ),
        (
            None,
            Some("-c:a libopus out.mkv"),
            codes::EXPERT_WORD,
            "expert.audioArguments",
            Some("out.mkv"),
        ),
        (
            Some("-c:v libsvtav1 -f mp4"),
            None,
            codes::EXPERT_OPTION,
            "expert.videoArguments",
            Some("-f"),
        ),
        (
            Some("-crf 20"),
            None,
            codes::EXPERT_ENCODER,
            "expert.videoArguments",
            None,
        ),
    ];
    for (video, audio, reason, field, argument) in cases {
        let error = expert_arguments_draft(video, audio)
            .validate()
            .expect_err("refused");
        assert_eq!(
            error.validation_reason(),
            Some(reason),
            "{video:?} {audio:?}"
        );
        assert_eq!(fact_of(&error, refusal::FIELD_FACT).as_deref(), Some(field));
        assert_eq!(
            fact_of(&error, refusal::ARGUMENT_FACT).as_deref(),
            argument,
            "{video:?} {audio:?}"
        );
    }
    let unclosed = expert_arguments_draft(Some("-c:v libsvtav1"), Some("-metadata 'title=open"))
        .validate()
        .expect_err("refused");
    assert_eq!(
        fact_of(&unclosed, refusal::FIELD_FACT).as_deref(),
        Some("expert.audioArguments")
    );
    assert!(
        unclosed
            .validation_reason()
            .is_some_and(|reason| reason.starts_with("GUARD_EXPERT_")),
        "{unclosed:?}"
    );
    let too_long = format!(
        "-c:v libsvtav1 -metadata title={}",
        "x".repeat(scryer_transcode_command::expert::MAX_TEXT_BYTES)
    );
    assert_eq!(
        refusal_of(&expert_arguments_draft(Some(&too_long), None)),
        (
            codes::EXPERT_TOO_LONG,
            Some("expert.videoArguments".to_string())
        )
    );
}

#[cfg_attr(unit_test_group = "5", test)]
fn simple_offers_only_its_own_choices() {
    #[allow(clippy::type_complexity)]
    let cases: Vec<(fn(&mut TranscodeProfileDraft), &str, &str)> = vec![
        (
            |d| d.video.as_mut().unwrap().resolution = TranscodeResolution::P2160,
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            "video.resolution",
        ),
        (
            |d| d.video.as_mut().unwrap().quality_scale = Some(5),
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            "video.qualityScale",
        ),
        (
            |d| d.video.as_mut().unwrap().quality_preset = None,
            refusal::TranscodeProfileReason::SettingRequired.code(),
            "video.qualityPreset",
        ),
        (
            |d| d.video.as_mut().unwrap().hdr = TranscodeHdr::KeepDropDolbyVision,
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            "video.hdr",
        ),
        (
            |d| d.video.as_mut().unwrap().effort = TranscodeEffort::Fast,
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            "video.effort",
        ),
        (
            |d| d.video.as_mut().unwrap().by_content = false,
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            "video.byContent",
        ),
        (
            |d| d.audio.as_mut().unwrap().bitrate_per_channel_kbps = Some(64),
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            "audio.bitratePerChannelKbps",
        ),
        (
            |d| d.audio.as_mut().unwrap().quality_preset = None,
            refusal::TranscodeProfileReason::SettingRequired.code(),
            "audio.qualityPreset",
        ),
        (
            |d| d.audio.as_mut().unwrap().format = TranscodeAudioFormat::Aac,
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            "audio.format",
        ),
        (
            |d| d.audio.as_mut().unwrap().languages = TranscodeAudioLanguages::OriginalAndUser,
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            "audio.languages",
        ),
    ];
    for (change, reason, field) in cases {
        let mut draft = simple_draft("Simple");
        change(&mut draft);
        assert_eq!(
            refusal_of(&draft),
            (reason, Some(field.to_string())),
            "{field}"
        );
    }
}

#[cfg_attr(unit_test_group = "5", test)]
fn intermediate_takes_a_bounded_scale_and_an_offered_bitrate() {
    for (scale, accepted) in [(0, false), (1, true), (10, true), (11, false)] {
        let mut draft = intermediate_draft();
        draft.video.as_mut().unwrap().quality_scale = Some(scale);
        if accepted {
            draft.validate().expect("in range");
        } else {
            assert_eq!(
                refusal_of(&draft),
                (
                    refusal::TranscodeProfileReason::QualityOutOfRange.code(),
                    Some("video.qualityScale".to_string())
                )
            );
        }
    }
    let mut no_scale = intermediate_draft();
    no_scale.video.as_mut().unwrap().quality_scale = None;
    assert_eq!(
        refusal_of(&no_scale),
        (
            refusal::TranscodeProfileReason::SettingRequired.code(),
            Some("video.qualityScale".to_string())
        )
    );
    let mut automatic = intermediate_draft();
    automatic.video.as_mut().unwrap().hdr = TranscodeHdr::Automatic;
    assert_eq!(
        refusal_of(&automatic),
        (
            refusal::TranscodeProfileReason::SettingNotAtLevel.code(),
            Some("video.hdr".to_string())
        )
    );
    let mut odd_bitrate = intermediate_draft();
    odd_bitrate.audio.as_mut().unwrap().bitrate_per_channel_kbps = Some(65);
    assert_eq!(
        refusal_of(&odd_bitrate),
        (
            refusal::TranscodeProfileReason::AudioBitrateNotOffered.code(),
            Some("audio.bitratePerChannelKbps".to_string())
        )
    );
}

#[cfg_attr(unit_test_group = "5", test)]
fn normalizing_trims_the_name_and_the_expert_texts() {
    let mut draft = expert_arguments_draft(Some("  -c:v libsvtav1  "), Some("   "));
    draft.name = "  Archive  ".to_string();
    let draft = draft.normalized();
    assert_eq!(draft.name, "Archive");
    assert_eq!(
        draft.expert,
        Some(TranscodeExpert {
            video_arguments: Some("-c:v libsvtav1".to_string()),
            audio_arguments: None,
        })
    );
}

#[cfg_attr(unit_test_group = "5", test)]
fn stored_tokens_round_trip() {
    for level in TranscodeLevel::ALL {
        assert_eq!(TranscodeLevel::from_stored(level.as_str()), Some(*level));
    }
    for kind in TranscodeProfileKind::ALL {
        assert_eq!(
            TranscodeProfileKind::from_stored(kind.as_str()),
            Some(*kind)
        );
    }
    assert_eq!(TranscodeProfileKind::Remux.as_str(), "remux");
    for original in TranscodeOriginal::ALL {
        assert_eq!(
            TranscodeOriginal::from_stored(original.as_str()),
            Some(*original)
        );
    }
    assert_eq!(TranscodeProfileKind::from_stored("ffmpeg"), None);
}

#[cfg_attr(unit_test_group = "5", test)]
fn video_and_audio_settings_round_trip_through_json() {
    let draft = intermediate_draft();
    let video = draft.video.unwrap();
    let json = serde_json::to_string(&video).expect("encode");
    assert_eq!(
        serde_json::from_str::<TranscodeVideo>(&json).expect("decode"),
        video
    );
    let audio = draft.audio.unwrap();
    let json = serde_json::to_string(&audio).expect("encode");
    assert_eq!(
        serde_json::from_str::<TranscodeAudio>(&json).expect("decode"),
        audio
    );
}

fn machine(
    id: &str,
    software: &[&str],
    hardware: &[&str],
    hardware_only: bool,
) -> crate::transcoding::workers::TranscodeWorker {
    use crate::transcoding::workers::{TranscodeWorker, WorkerCheckIn, WorkerEnrolment};
    let mut check_in = WorkerCheckIn::default();
    check_in.ffmpeg.found = true;
    check_in.ffmpeg.encoders = software.iter().map(|name| name.to_string()).collect();
    check_in.hardware_encoders_passed = hardware.iter().map(|name| name.to_string()).collect();
    check_in.hardware_only = hardware_only;
    TranscodeWorker {
        id: id.to_string(),
        name: format!("{id} name"),
        enrolment: WorkerEnrolment::Enrolled,
        enrolment_expires_at: None,
        approved: false,
        public_key: None,
        created_at: chrono::Utc::now(),
        revoked_at: None,
        last_heartbeat_at: None,
        worker_version: None,
        protocol_version: None,
        protocol_min_version: None,
        current_run_id: None,
        ffmpeg_release: None,
        ffmpeg_source: crate::transcoding::workers::FfmpegSource::Unknown,
        check_in: Some(check_in),
        cpu_threads: Default::default(),
    }
}

#[cfg_attr(unit_test_group = "5", test)]
fn the_video_choices_are_what_the_machines_last_reported() {
    let mut never = machine("never", &[], &[], false);
    never.check_in = None;
    let mut revoked = machine("revoked", &["libx265"], &["hevc_nvenc"], false);
    revoked.revoked_at = Some(chrono::Utc::now());
    let mut h264 = machine("h264", &["libx264"], &["h264_videotoolbox"], false);
    if let Some(check_in) = h264.check_in.as_mut() {
        check_in.pass_fields = [
            scryer_transcode_command::fields::Field::H264,
            scryer_transcode_command::fields::Field::Tonemap,
        ]
        .into_iter()
        .collect();
    }
    let workers = vec![
        machine(
            "local",
            &["libsvtav1", "libaom-av1", "libx265"],
            &["hevc_videotoolbox"],
            false,
        ),
        machine("gpu", &["libx265"], &["av1_nvenc", "hevc_nvenc"], true),
        // A worker that does not read the H.264 field is offered no H.264
        // encoder, and one whose ffmpeg lacks the tone map's filters tone
        // maps nothing.
        machine("old", &["libx264"], &["h264_nvenc"], false),
        h264,
        never,
        revoked,
    ];
    let tone_maps = ["h264", "old", "never"]
        .into_iter()
        .map(str::to_string)
        .collect();
    let choices = video_choices(&workers, &tone_maps);
    let ids: Vec<&str> = choices.machines.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids,
        ["local", "gpu", "old", "h264"],
        "only machines that checked in and stand"
    );
    assert_eq!(choices.machines[0].name, "local name");
    let owned = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    assert_eq!(
        choices.formats,
        vec![
            VideoFormatChoice {
                format: TranscodeVideoFormat::Av1,
                software: owned(&["local"]),
                hardware: owned(&["gpu"]),
                hardware_encoders: vec!["av1_nvenc"],
            },
            VideoFormatChoice {
                format: TranscodeVideoFormat::Hevc,
                // A hardware-only machine offers no software encoder.
                software: owned(&["local"]),
                hardware: owned(&["local", "gpu"]),
                hardware_encoders: vec!["hevc_nvenc", "hevc_videotoolbox"],
            },
            VideoFormatChoice {
                format: TranscodeVideoFormat::H264,
                software: owned(&["h264"]),
                hardware: owned(&["h264"]),
                hardware_encoders: vec!["h264_videotoolbox"],
            },
        ]
    );
    // "old" lists the filters but reads no tone map; "never" never checked
    // in.
    assert_eq!(choices.tone_mapping, owned(&["h264"]));
}

#[cfg_attr(unit_test_group = "5", test)]
fn with_no_machine_reported_the_choices_name_no_machine() {
    let choices = video_choices(&[], &Default::default());
    assert!(choices.machines.is_empty());
    assert!(choices.tone_mapping.is_empty());
    assert_eq!(choices.formats.len(), TranscodeVideoFormat::ALL.len());
    assert!(
        choices
            .formats
            .iter()
            .all(|choice| choice.software.is_empty() && choice.hardware.is_empty())
    );
}

#[cfg_attr(unit_test_group = "5", test)]
fn content_tuning_is_on_for_simple_and_a_choice_for_intermediate() {
    let mut off = intermediate_draft();
    off.video.as_mut().unwrap().by_content = false;
    off.validate().expect("Intermediate may turn it off");
    intermediate_draft()
        .validate()
        .expect("Intermediate may leave it on");
}

#[cfg_attr(unit_test_group = "5", test)]
fn a_setting_no_transcode_carries_out_is_refused_by_its_field() {
    #[allow(clippy::type_complexity)]
    let cases: Vec<(fn(&mut TranscodeProfileDraft), &str)> = vec![(
        |d| d.audio.as_mut().unwrap().format = TranscodeAudioFormat::Aac,
        "audio.format",
    )];
    for (change, field) in cases {
        let mut draft = intermediate_draft();
        change(&mut draft);
        assert_eq!(
            refusal_of(&draft),
            (
                refusal::TranscodeProfileReason::SettingNotCarriedOut.code(),
                Some(field.to_string())
            ),
            "{field}"
        );
    }
}

#[cfg_attr(unit_test_group = "5", test)]
fn sdr_is_offered_at_simple_and_intermediate() {
    for mut draft in [simple_draft("SDR"), intermediate_draft()] {
        draft.video.as_mut().unwrap().hdr = TranscodeHdr::ToSdr;
        draft.validate().expect("SDR is carried out");
    }
}

#[cfg_attr(unit_test_group = "5", test)]
fn h264_is_8_bit_sdr_only() {
    let h264 = |hdr, bit_depth| {
        let mut draft = intermediate_draft();
        let video = draft.video.as_mut().unwrap();
        video.format = TranscodeVideoFormat::H264;
        video.hdr = hdr;
        video.bit_depth = bit_depth;
        draft
    };
    h264(TranscodeHdr::ToSdr, TranscodeBitDepth::Eight)
        .validate()
        .expect("8-bit SDR H.264 is kept");
    assert_eq!(
        refusal_of(&h264(TranscodeHdr::Keep, TranscodeBitDepth::Eight)),
        (
            refusal::TranscodeProfileReason::SdrOnlyFormat.code(),
            Some("video.hdr".to_string())
        )
    );
    assert_eq!(
        refusal_of(&h264(TranscodeHdr::ToSdr, TranscodeBitDepth::Ten)),
        (
            refusal::TranscodeProfileReason::SdrOnlyFormat.code(),
            Some("video.bitDepth".to_string())
        )
    );
    // Simple's fixed bit depth is 8 bits for H.264.
    let mut simple = simple_draft("H.264");
    let video = simple.video.as_mut().unwrap();
    video.format = TranscodeVideoFormat::H264;
    video.hdr = TranscodeHdr::ToSdr;
    video.bit_depth = TranscodeBitDepth::Eight;
    simple.validate().expect("Simple H.264 is kept");
    simple.video.as_mut().unwrap().bit_depth = TranscodeBitDepth::Ten;
    assert_eq!(
        refusal_of(&simple),
        (
            refusal::TranscodeProfileReason::SdrOnlyFormat.code(),
            Some("video.bitDepth".to_string())
        )
    );
}

#[cfg_attr(unit_test_group = "5", test)]
fn a_resolution_is_carried_out_at_intermediate() {
    let mut draft = intermediate_draft();
    draft.video.as_mut().unwrap().resolution = TranscodeResolution::P1080;
    draft.validate().expect("a resolution is no longer refused");
}
