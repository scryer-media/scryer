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
        rav1e: None,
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
        encoder: TranscodeEncoder::RemoteWorker,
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
        encoder: TranscodeEncoder::RemoteWorker,
        level: None,
        video: None,
        audio: None,
        expert: None,
    }
}

fn intermediate_draft(encoder: TranscodeEncoder) -> TranscodeProfileDraft {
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
        encoder,
        level: Some(TranscodeLevel::Intermediate),
        video: Some(video),
        audio: Some(audio),
        expert: None,
    }
}

/// Expert in Scryer: the modelled settings with rav1e's own.
fn expert_in_scryer_draft() -> TranscodeProfileDraft {
    let mut draft = TranscodeProfileDraft {
        level: Some(TranscodeLevel::Expert),
        ..intermediate_draft(TranscodeEncoder::InScryer)
    };
    draft.video.as_mut().unwrap().by_content = false;
    draft
}

/// Expert on a remote worker: ffmpeg arguments and nothing else.
pub(crate) fn expert_arguments_draft(
    video: Option<&str>,
    audio: Option<&str>,
) -> TranscodeProfileDraft {
    TranscodeProfileDraft {
        name: "Expert".to_string(),
        kind: TranscodeProfileKind::Encode,
        encoder: TranscodeEncoder::RemoteWorker,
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

#[test]
fn each_level_accepts_its_own_settings() {
    simple_draft("Simple").validate().expect("simple");
    intermediate_draft(TranscodeEncoder::InScryer)
        .validate()
        .expect("intermediate in Scryer");
    intermediate_draft(TranscodeEncoder::RemoteWorker)
        .validate()
        .expect("intermediate on a worker");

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

    let mut in_scryer = expert_in_scryer_draft();
    in_scryer.video.as_mut().unwrap().rav1e = Some(Rav1eSettings {
        speed: Some(6),
        quantizer: Some(100),
        tiles: Some(4),
        min_keyframe_interval: Some(12),
        max_keyframe_interval: Some(240),
        tune: Some(Rav1eTune::Psychovisual),
        film_grain: Some(8),
        low_latency: false,
    });
    in_scryer.validate().expect("expert in Scryer");

    let mut video_only = simple_draft("Video only");
    video_only.audio = None;
    video_only.validate().expect("audio copied");
    let mut audio_only = simple_draft("Audio only");
    audio_only.video = None;
    audio_only.validate().expect("video copied");
}

#[test]
fn a_profile_needs_a_name_of_bounded_length_and_something_to_convert() {
    assert_eq!(
        refusal_of(&simple_draft("").normalized()),
        (refusal::NAME_REQUIRED, Some("name".to_string()))
    );
    assert_eq!(
        refusal_of(&simple_draft("   ").normalized()),
        (refusal::NAME_REQUIRED, Some("name".to_string()))
    );
    simple_draft(&"n".repeat(NAME_MAX_CHARS))
        .validate()
        .expect("a name at the limit");
    assert_eq!(
        refusal_of(&simple_draft(&"n".repeat(NAME_MAX_CHARS + 1))),
        (refusal::NAME_TOO_LONG, Some("name".to_string()))
    );
    // An Encode profile that copies everything is refused: that is Remux.
    let mut copies_everything = simple_draft("Copy");
    copies_everything.video = None;
    copies_everything.audio = None;
    assert_eq!(
        refusal_of(&copies_everything),
        (refusal::NOTHING_TO_ENCODE, Some("video".to_string()))
    );
}

#[test]
fn an_encode_profile_needs_a_level_and_a_remux_profile_takes_no_settings() {
    let mut no_level = simple_draft("No level");
    no_level.level = None;
    assert_eq!(
        refusal_of(&no_level),
        (refusal::SETTING_REQUIRED, Some("level".to_string()))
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
            (refusal::SETTING_NOT_FOR_KIND, Some(field.to_string())),
            "{field}"
        );
    }
}

#[test]
fn expert_on_a_worker_takes_arguments_only() {
    let mut with_video = expert_arguments_draft(Some("-c:v libsvtav1"), None);
    with_video.video = Some(simple_video());
    assert_eq!(
        refusal_of(&with_video),
        (refusal::SETTING_NOT_AT_LEVEL, Some("video".to_string()))
    );
    let mut with_audio = expert_arguments_draft(Some("-c:v libsvtav1"), None);
    with_audio.audio = Some(simple_audio());
    assert_eq!(
        refusal_of(&with_audio),
        (refusal::SETTING_NOT_AT_LEVEL, Some("audio".to_string()))
    );
    let mut none = expert_arguments_draft(None, None);
    none.expert = None;
    assert_eq!(
        refusal_of(&none),
        (refusal::NOTHING_TO_ENCODE, Some("expert".to_string()))
    );
    // Blank texts are dropped by normalizing, which leaves nothing.
    assert_eq!(
        refusal_of(&expert_arguments_draft(Some("   "), Some("")).normalized()),
        (refusal::NOTHING_TO_ENCODE, Some("expert".to_string()))
    );

    let mut arguments_at_intermediate = intermediate_draft(TranscodeEncoder::RemoteWorker);
    arguments_at_intermediate.expert = expert_arguments_draft(Some("-c:v libsvtav1"), None).expert;
    assert_eq!(
        refusal_of(&arguments_at_intermediate),
        (refusal::SETTING_NOT_AT_LEVEL, Some("expert".to_string()))
    );
    let mut arguments_in_scryer = expert_in_scryer_draft();
    arguments_in_scryer.expert = expert_arguments_draft(Some("-c:v libsvtav1"), None).expert;
    assert_eq!(
        refusal_of(&arguments_in_scryer),
        (
            refusal::EXPERT_SETTINGS_FOR_OTHER_ENCODER,
            Some("expert".to_string())
        )
    );
}

#[test]
fn expert_arguments_are_refused_by_the_command_guard_with_their_side_and_argument() {
    use scryer_transcode_command::codes;
    let cases: Vec<(Option<&str>, Option<&str>, &str, &str, Option<&str>)> = vec![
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

#[test]
fn encoding_in_scryer_makes_av1_with_no_hardware_choice() {
    let mut hevc = intermediate_draft(TranscodeEncoder::InScryer);
    hevc.video.as_mut().unwrap().format = TranscodeVideoFormat::Hevc;
    assert_eq!(
        refusal_of(&hevc),
        (
            refusal::FORMAT_NOT_OFFERED_BY_ENCODER,
            Some("video.format".to_string())
        )
    );
    let mut gpu = intermediate_draft(TranscodeEncoder::InScryer);
    gpu.video.as_mut().unwrap().hardware = TranscodeHardware::CpuOnly;
    assert_eq!(
        refusal_of(&gpu),
        (
            refusal::HARDWARE_NOT_OFFERED_BY_ENCODER,
            Some("video.hardware".to_string())
        )
    );
}

#[test]
fn simple_offers_only_its_own_choices() {
    #[allow(clippy::type_complexity)]
    let cases: Vec<(fn(&mut TranscodeProfileDraft), &str, &str)> = vec![
        (
            |d| d.video.as_mut().unwrap().resolution = TranscodeResolution::P2160,
            refusal::SETTING_NOT_AT_LEVEL,
            "video.resolution",
        ),
        (
            |d| d.video.as_mut().unwrap().quality_scale = Some(5),
            refusal::SETTING_NOT_AT_LEVEL,
            "video.qualityScale",
        ),
        (
            |d| d.video.as_mut().unwrap().quality_preset = None,
            refusal::SETTING_REQUIRED,
            "video.qualityPreset",
        ),
        (
            |d| d.video.as_mut().unwrap().hdr = TranscodeHdr::ToSdr,
            refusal::SETTING_NOT_AT_LEVEL,
            "video.hdr",
        ),
        (
            |d| d.video.as_mut().unwrap().effort = TranscodeEffort::Fast,
            refusal::SETTING_NOT_AT_LEVEL,
            "video.effort",
        ),
        (
            |d| d.video.as_mut().unwrap().rav1e = Some(Rav1eSettings::default()),
            refusal::SETTING_NOT_AT_LEVEL,
            "video.rav1e",
        ),
        (
            |d| d.video.as_mut().unwrap().by_content = false,
            refusal::SETTING_NOT_AT_LEVEL,
            "video.byContent",
        ),
        (
            |d| d.audio.as_mut().unwrap().bitrate_per_channel_kbps = Some(64),
            refusal::SETTING_NOT_AT_LEVEL,
            "audio.bitratePerChannelKbps",
        ),
        (
            |d| d.audio.as_mut().unwrap().quality_preset = None,
            refusal::SETTING_REQUIRED,
            "audio.qualityPreset",
        ),
        (
            |d| d.audio.as_mut().unwrap().format = TranscodeAudioFormat::Aac,
            refusal::SETTING_NOT_AT_LEVEL,
            "audio.format",
        ),
        (
            |d| d.audio.as_mut().unwrap().languages = TranscodeAudioLanguages::OriginalAndUser,
            refusal::SETTING_NOT_AT_LEVEL,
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

#[test]
fn intermediate_and_expert_take_a_bounded_scale_and_an_offered_bitrate() {
    // Expert takes the modelled settings in Scryer only.
    for (level, encoder) in [
        (TranscodeLevel::Intermediate, TranscodeEncoder::RemoteWorker),
        (TranscodeLevel::Expert, TranscodeEncoder::InScryer),
    ] {
        for (scale, accepted) in [(0, false), (1, true), (10, true), (11, false)] {
            let mut draft = intermediate_draft(encoder);
            draft.level = Some(level);
            draft.video.as_mut().unwrap().by_content = level != TranscodeLevel::Expert;
            draft.video.as_mut().unwrap().quality_scale = Some(scale);
            if accepted {
                draft.validate().expect("in range");
            } else {
                assert_eq!(
                    refusal_of(&draft),
                    (
                        refusal::QUALITY_OUT_OF_RANGE,
                        Some("video.qualityScale".to_string())
                    )
                );
            }
        }
        let mut no_scale = intermediate_draft(encoder);
        no_scale.level = Some(level);
        no_scale.video.as_mut().unwrap().by_content = level != TranscodeLevel::Expert;
        no_scale.video.as_mut().unwrap().quality_scale = None;
        assert_eq!(
            refusal_of(&no_scale),
            (
                refusal::SETTING_REQUIRED,
                Some("video.qualityScale".to_string())
            )
        );
        let mut automatic = intermediate_draft(encoder);
        automatic.level = Some(level);
        automatic.video.as_mut().unwrap().by_content = level != TranscodeLevel::Expert;
        automatic.video.as_mut().unwrap().hdr = TranscodeHdr::Automatic;
        assert_eq!(
            refusal_of(&automatic),
            (refusal::SETTING_NOT_AT_LEVEL, Some("video.hdr".to_string()))
        );
        let mut odd_bitrate = intermediate_draft(encoder);
        odd_bitrate.level = Some(level);
        odd_bitrate.video.as_mut().unwrap().by_content = level != TranscodeLevel::Expert;
        odd_bitrate.audio.as_mut().unwrap().bitrate_per_channel_kbps = Some(65);
        assert_eq!(
            refusal_of(&odd_bitrate),
            (
                refusal::AUDIO_BITRATE_NOT_OFFERED,
                Some("audio.bitratePerChannelKbps".to_string())
            )
        );
    }
}

#[test]
fn rav1e_settings_belong_to_encoding_in_scryer_and_stay_in_bounds() {
    let mut rav1e_at_intermediate = intermediate_draft(TranscodeEncoder::InScryer);
    rav1e_at_intermediate.video.as_mut().unwrap().rav1e = Some(Rav1eSettings::default());
    assert_eq!(
        refusal_of(&rav1e_at_intermediate),
        (
            refusal::SETTING_NOT_AT_LEVEL,
            Some("video.rav1e".to_string())
        )
    );

    let mut backwards = expert_in_scryer_draft();
    backwards.video.as_mut().unwrap().rav1e = Some(Rav1eSettings {
        min_keyframe_interval: Some(300),
        max_keyframe_interval: Some(240),
        ..Default::default()
    });
    assert_eq!(
        refusal_of(&backwards),
        (
            refusal::EXPERT_VALUE_INVALID,
            Some("video.rav1e.minKeyframeInterval".to_string())
        )
    );
}

#[test]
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

#[test]
fn stored_tokens_round_trip() {
    for encoder in TranscodeEncoder::ALL {
        assert_eq!(
            TranscodeEncoder::from_stored(encoder.as_str()),
            Some(*encoder)
        );
    }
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
    assert_eq!(TranscodeEncoder::from_stored("ffmpeg"), None);
}

#[test]
fn video_and_audio_settings_round_trip_through_json() {
    let mut draft = expert_in_scryer_draft();
    draft.video.as_mut().unwrap().rav1e = Some(Rav1eSettings {
        speed: Some(4),
        tune: Some(Rav1eTune::Psnr),
        ..Default::default()
    });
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

#[test]
fn encoding_in_scryer_is_not_offered() {
    assert_eq!(encoders_offered(), vec![TranscodeEncoder::RemoteWorker]);
}

#[test]
fn a_profile_that_newly_encodes_in_scryer_is_refused() {
    let reason = |encoder, saved| {
        ensure_encoder_offered(encoder, saved)
            .err()
            .and_then(|error| error.validation_reason().map(str::to_string))
    };
    let (in_scryer, remote) = (TranscodeEncoder::InScryer, TranscodeEncoder::RemoteWorker);
    assert_eq!(
        reason(in_scryer, None).as_deref(),
        Some(refusal::ENCODER_NOT_AVAILABLE_ON_HOST)
    );
    assert_eq!(
        reason(in_scryer, Some(remote)).as_deref(),
        Some(refusal::ENCODER_NOT_AVAILABLE_ON_HOST)
    );
    // A profile saved before keeps its encoder; a remote one is always offered.
    assert_eq!(reason(in_scryer, Some(in_scryer)), None);
    assert_eq!(reason(remote, None), None);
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

#[test]
fn the_video_choices_are_what_the_machines_last_reported() {
    let mut never = machine("never", &[], &[], false);
    never.check_in = None;
    let mut revoked = machine("revoked", &["libx265"], &["hevc_nvenc"], false);
    revoked.revoked_at = Some(chrono::Utc::now());
    let workers = vec![
        machine(
            "local",
            &["libsvtav1", "libaom-av1", "libx265"],
            &["hevc_videotoolbox"],
            false,
        ),
        machine("gpu", &["libx265"], &["av1_nvenc", "hevc_nvenc"], true),
        // Not an encoder Scryer runs: ignored.
        machine("odd", &["libx264"], &["h264_nvenc"], false),
        never,
        revoked,
    ];
    let choices = video_choices(&workers);
    let ids: Vec<&str> = choices.machines.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids,
        ["local", "gpu", "odd"],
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
        ]
    );
}

#[test]
fn with_no_machine_reported_the_choices_name_no_machine() {
    let choices = video_choices(&[]);
    assert!(choices.machines.is_empty());
    assert_eq!(choices.formats.len(), 2);
    assert!(
        choices
            .formats
            .iter()
            .all(|choice| choice.software.is_empty() && choice.hardware.is_empty())
    );
}

#[test]
fn content_tuning_is_on_for_simple_a_choice_for_intermediate_and_off_for_expert() {
    let mut off = intermediate_draft(TranscodeEncoder::RemoteWorker);
    off.video.as_mut().unwrap().by_content = false;
    off.validate().expect("Intermediate may turn it off");
    intermediate_draft(TranscodeEncoder::RemoteWorker)
        .validate()
        .expect("Intermediate may leave it on");
    let mut expert = intermediate_draft(TranscodeEncoder::InScryer);
    expert.level = Some(TranscodeLevel::Expert);
    assert_eq!(
        refusal_of(&expert),
        (
            refusal::SETTING_NOT_AT_LEVEL,
            Some("video.byContent".to_string())
        )
    );
    expert.video.as_mut().unwrap().by_content = false;
    expert.validate().expect("Expert takes its own settings");
}

#[test]
fn a_setting_no_transcode_carries_out_is_refused_by_its_field() {
    #[allow(clippy::type_complexity)]
    let cases: Vec<(TranscodeLevel, fn(&mut TranscodeProfileDraft), &str)> = vec![
        (
            TranscodeLevel::Intermediate,
            |d| d.video.as_mut().unwrap().hdr = TranscodeHdr::ToSdr,
            "video.hdr",
        ),
        (
            TranscodeLevel::Intermediate,
            |d| d.audio.as_mut().unwrap().format = TranscodeAudioFormat::Aac,
            "audio.format",
        ),
    ];
    for (level, change, field) in cases {
        let mut draft = match level {
            TranscodeLevel::Simple => simple_draft("Simple"),
            TranscodeLevel::Intermediate => intermediate_draft(TranscodeEncoder::RemoteWorker),
            TranscodeLevel::Expert => expert_in_scryer_draft(),
        };
        change(&mut draft);
        assert_eq!(
            refusal_of(&draft),
            (refusal::SETTING_NOT_CARRIED_OUT, Some(field.to_string())),
            "{field}"
        );
    }
}

#[test]
fn a_resolution_is_carried_out_at_intermediate() {
    let mut draft = intermediate_draft(TranscodeEncoder::RemoteWorker);
    draft.video.as_mut().unwrap().resolution = TranscodeResolution::P1080;
    draft.validate().expect("a resolution is no longer refused");
}
