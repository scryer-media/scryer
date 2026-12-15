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
        ffmpeg: None,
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
        ffmpeg: None,
    }
}

pub(crate) fn simple_draft(name: &str) -> TranscodeProfileDraft {
    TranscodeProfileDraft {
        name: name.to_string(),
        encoder: TranscodeEncoder::RemoteWorker,
        level: TranscodeLevel::Simple,
        video: Some(simple_video()),
        audio: Some(simple_audio()),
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
        encoder,
        level: TranscodeLevel::Intermediate,
        video: Some(video),
        audio: Some(audio),
    }
}

fn expert_draft(encoder: TranscodeEncoder) -> TranscodeProfileDraft {
    let mut draft = TranscodeProfileDraft {
        level: TranscodeLevel::Expert,
        ..intermediate_draft(encoder)
    };
    draft.video.as_mut().unwrap().by_content = false;
    draft
}

/// The reason and `field` fact a refusal carries.
fn refusal_of(draft: &TranscodeProfileDraft) -> (&'static str, Option<String>) {
    let error = draft.validate().expect_err("the draft is refused");
    let field = error
        .refusal_facts()
        .iter()
        .find(|fact| fact.key == refusal::FIELD_FACT)
        .map(|fact| match &fact.value {
            crate::RefusalFactValue::Text(text) => text.clone(),
            crate::RefusalFactValue::List(values) => values.join(","),
        });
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

    let mut worker = expert_draft(TranscodeEncoder::RemoteWorker);
    worker.video.as_mut().unwrap().format = TranscodeVideoFormat::Hevc;
    worker.video.as_mut().unwrap().hardware = TranscodeHardware::GpuOnly;
    worker.video.as_mut().unwrap().ffmpeg = Some(FfmpegVideoSettings {
        encoder: Some("libsvtav1".to_string()),
        crf: Some(30),
        preset: Some("6".to_string()),
        film_grain: Some(8),
        keyframe_interval: Some(240),
        max_bitrate_kbps: Some(20_000),
        ..FfmpegVideoSettings::default()
    });
    worker.audio.as_mut().unwrap().ffmpeg = Some(FfmpegAudioSettings {
        encoder: Some("libopus".to_string()),
        bitrate_kbps: Some(384),
        ..FfmpegAudioSettings::default()
    });
    worker.validate().expect("expert on a worker");

    let mut in_scryer = expert_draft(TranscodeEncoder::InScryer);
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
    // A remux: video and audio are both copied unchanged.
    let mut remux = simple_draft("Remux");
    remux.video = None;
    remux.audio = None;
    remux.validate().expect("a profile that copies everything");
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
    for level in [TranscodeLevel::Intermediate, TranscodeLevel::Expert] {
        for (scale, accepted) in [(0, false), (1, true), (10, true), (11, false)] {
            let mut draft = intermediate_draft(TranscodeEncoder::RemoteWorker);
            draft.level = level;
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
        let mut no_scale = intermediate_draft(TranscodeEncoder::RemoteWorker);
        no_scale.level = level;
        no_scale.video.as_mut().unwrap().by_content = level != TranscodeLevel::Expert;
        no_scale.video.as_mut().unwrap().quality_scale = None;
        assert_eq!(
            refusal_of(&no_scale),
            (
                refusal::SETTING_REQUIRED,
                Some("video.qualityScale".to_string())
            )
        );
        let mut automatic = intermediate_draft(TranscodeEncoder::RemoteWorker);
        automatic.level = level;
        automatic.video.as_mut().unwrap().by_content = level != TranscodeLevel::Expert;
        automatic.video.as_mut().unwrap().hdr = TranscodeHdr::Automatic;
        assert_eq!(
            refusal_of(&automatic),
            (refusal::SETTING_NOT_AT_LEVEL, Some("video.hdr".to_string()))
        );
        let mut odd_bitrate = intermediate_draft(TranscodeEncoder::RemoteWorker);
        odd_bitrate.level = level;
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
    let mut ffmpeg_at_intermediate = intermediate_draft(TranscodeEncoder::RemoteWorker);
    ffmpeg_at_intermediate.audio.as_mut().unwrap().ffmpeg = Some(FfmpegAudioSettings::default());
    assert_eq!(
        refusal_of(&ffmpeg_at_intermediate),
        (
            refusal::SETTING_NOT_AT_LEVEL,
            Some("audio.ffmpeg".to_string())
        )
    );
}

#[test]
fn expert_settings_belong_to_the_profiles_encoder_and_stay_in_bounds() {
    let mut ffmpeg_in_scryer = expert_draft(TranscodeEncoder::InScryer);
    ffmpeg_in_scryer.video.as_mut().unwrap().ffmpeg = Some(FfmpegVideoSettings::default());
    assert_eq!(
        refusal_of(&ffmpeg_in_scryer),
        (
            refusal::EXPERT_SETTINGS_FOR_OTHER_ENCODER,
            Some("video.ffmpeg".to_string())
        )
    );
    let mut rav1e_on_worker = expert_draft(TranscodeEncoder::RemoteWorker);
    rav1e_on_worker.video.as_mut().unwrap().rav1e = Some(Rav1eSettings::default());
    assert_eq!(
        refusal_of(&rav1e_on_worker),
        (
            refusal::EXPERT_SETTINGS_FOR_OTHER_ENCODER,
            Some("video.rav1e".to_string())
        )
    );
    let mut audio_in_scryer = expert_draft(TranscodeEncoder::InScryer);
    audio_in_scryer.audio.as_mut().unwrap().ffmpeg = Some(FfmpegAudioSettings::default());
    assert_eq!(
        refusal_of(&audio_in_scryer),
        (
            refusal::EXPERT_SETTINGS_FOR_OTHER_ENCODER,
            Some("audio.ffmpeg".to_string())
        )
    );

    let worker_cases: Vec<(FfmpegVideoSettings, &str)> = vec![
        (
            FfmpegVideoSettings {
                crf: Some(64),
                ..Default::default()
            },
            "video.ffmpeg.crf",
        ),
        (
            FfmpegVideoSettings {
                preset: Some("slow; rm".to_string()),
                ..Default::default()
            },
            "video.ffmpeg.preset",
        ),
        (
            FfmpegVideoSettings {
                keyframe_interval: Some(0),
                ..Default::default()
            },
            "video.ffmpeg.keyframeInterval",
        ),
        (
            FfmpegVideoSettings {
                extra_args: Some("-a\n-b".to_string()),
                ..Default::default()
            },
            "video.ffmpeg.extraArgs",
        ),
    ];
    for (settings, field) in worker_cases {
        let mut draft = expert_draft(TranscodeEncoder::RemoteWorker);
        draft.video.as_mut().unwrap().ffmpeg = Some(settings);
        assert_eq!(
            refusal_of(&draft),
            (refusal::EXPERT_VALUE_INVALID, Some(field.to_string())),
            "{field}"
        );
    }

    let mut backwards = expert_draft(TranscodeEncoder::InScryer);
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
fn a_rate_cap_is_refused_only_where_no_encoder_could_keep_it() {
    let with = |format, hardware, encoder: Option<&str>, cap: Option<u32>, buffer: Option<u32>| {
        let mut draft = expert_draft(TranscodeEncoder::RemoteWorker);
        let video = draft.video.as_mut().unwrap();
        video.format = format;
        video.hardware = hardware;
        video.ffmpeg = Some(FfmpegVideoSettings {
            encoder: encoder.map(str::to_string),
            max_bitrate_kbps: cap,
            buffer_kbits: buffer,
            ..Default::default()
        });
        draft
    };
    let av1 = TranscodeVideoFormat::Av1;
    let hevc = TranscodeVideoFormat::Hevc;
    let prefer = TranscodeHardware::PreferGpu;
    let refused = |draft: TranscodeProfileDraft, reason: &'static str, field: &str| {
        assert_eq!(
            refusal_of(&draft),
            (reason, Some(field.to_string())),
            "{draft:?}"
        );
    };
    let cap = "video.ffmpeg.maxBitrateKbps";
    let buffer = "video.ffmpeg.bufferKbits";
    refused(
        with(hevc, prefer, None, None, Some(20_000)),
        refusal::BUFFER_WITHOUT_RATE_CAP,
        buffer,
    );
    refused(
        with(hevc, prefer, None, Some(0), None),
        refusal::EXPERT_VALUE_INVALID,
        cap,
    );
    refused(
        with(hevc, prefer, None, Some(MAX_RATE_CAP_KBPS + 1), None),
        refusal::EXPERT_VALUE_INVALID,
        cap,
    );
    refused(
        with(
            hevc,
            prefer,
            None,
            Some(10_000),
            Some(MAX_RATE_BUFFER_KBITS + 1),
        ),
        refusal::EXPERT_VALUE_INVALID,
        buffer,
    );
    // VAAPI has no maximum rate over a rate factor.
    refused(
        with(hevc, prefer, Some("hevc_vaapi"), Some(10_000), None),
        refusal::RATE_CAP_NOT_HONOURED,
        cap,
    );
    // SVT-AV1 keeps a cap with no buffer, and it is the AV1 encoder a CPU
    // runs when none is pinned.
    refused(
        with(av1, prefer, Some("libsvtav1"), Some(10_000), Some(20_000)),
        refusal::RATE_CAP_NOT_HONOURED,
        buffer,
    );
    refused(
        with(av1, prefer, None, Some(10_000), Some(20_000)),
        refusal::RATE_CAP_NOT_HONOURED,
        buffer,
    );

    for accepted in [
        with(av1, prefer, None, Some(10_000), None),
        with(av1, prefer, Some("libsvtav1"), Some(10_000), None),
        with(av1, prefer, Some("libaom-av1"), Some(10_000), Some(20_000)),
        with(
            av1,
            TranscodeHardware::GpuOnly,
            None,
            Some(10_000),
            Some(20_000),
        ),
        with(hevc, prefer, None, Some(10_000), Some(20_000)),
        with(hevc, prefer, Some("libx265"), Some(10_000), None),
        with(
            hevc,
            prefer,
            Some("hevc_nvenc"),
            Some(MAX_RATE_CAP_KBPS),
            Some(MAX_RATE_BUFFER_KBITS),
        ),
    ] {
        draft_ok(&accepted);
    }
}

fn draft_ok(draft: &TranscodeProfileDraft) {
    if let Err(error) = draft.validate() {
        panic!("{draft:?} is refused: {error:?}");
    }
}

#[test]
fn normalizing_trims_the_name_and_drops_empty_expert_texts() {
    let mut draft = expert_draft(TranscodeEncoder::RemoteWorker);
    draft.name = "  Archive  ".to_string();
    draft.video.as_mut().unwrap().ffmpeg = Some(FfmpegVideoSettings {
        preset: Some("  slow ".to_string()),
        extra_args: Some("   ".to_string()),
        ..Default::default()
    });
    let draft = draft.normalized();
    assert_eq!(draft.name, "Archive");
    let ffmpeg = draft.video.unwrap().ffmpeg.unwrap();
    assert_eq!(ffmpeg.preset.as_deref(), Some("slow"));
    assert_eq!(ffmpeg.extra_args, None);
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
    let mut draft = expert_draft(TranscodeEncoder::InScryer);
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
fn encoding_in_scryer_is_offered_on_no_host() {
    use crate::host_tier::HostTier;
    for tier in [HostTier::Standard, HostTier::Small] {
        assert_eq!(encoders_offered(tier), vec![TranscodeEncoder::RemoteWorker]);
    }
}

#[test]
fn a_profile_that_newly_encodes_in_scryer_is_refused() {
    use crate::host_tier::HostTier;
    let reason = |encoder, saved, tier| {
        ensure_encoder_offered(encoder, saved, tier)
            .err()
            .and_then(|error| error.validation_reason().map(str::to_string))
    };
    let (in_scryer, remote) = (TranscodeEncoder::InScryer, TranscodeEncoder::RemoteWorker);
    for tier in [HostTier::Standard, HostTier::Small] {
        assert_eq!(
            reason(in_scryer, None, tier).as_deref(),
            Some(refusal::ENCODER_NOT_AVAILABLE_ON_HOST)
        );
        assert_eq!(
            reason(in_scryer, Some(remote), tier).as_deref(),
            Some(refusal::ENCODER_NOT_AVAILABLE_ON_HOST)
        );
        // A profile saved before keeps its encoder; a remote one is always offered.
        assert_eq!(reason(in_scryer, Some(in_scryer), tier), None);
        assert_eq!(reason(remote, None, tier), None);
    }
}

#[test]
fn content_tuning_is_on_for_simple_a_choice_for_intermediate_and_off_for_expert() {
    let mut off = intermediate_draft(TranscodeEncoder::RemoteWorker);
    off.video.as_mut().unwrap().by_content = false;
    off.validate().expect("Intermediate may turn it off");
    intermediate_draft(TranscodeEncoder::RemoteWorker)
        .validate()
        .expect("Intermediate may leave it on");
    let mut expert = intermediate_draft(TranscodeEncoder::RemoteWorker);
    expert.level = TranscodeLevel::Expert;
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
            TranscodeLevel::Simple,
            |d| d.video.as_mut().unwrap().resolution = TranscodeResolution::P1080,
            "video.resolution",
        ),
        (
            TranscodeLevel::Intermediate,
            |d| d.video.as_mut().unwrap().resolution = TranscodeResolution::P2160,
            "video.resolution",
        ),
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
        (
            TranscodeLevel::Expert,
            |d| {
                d.video.as_mut().unwrap().ffmpeg = Some(FfmpegVideoSettings {
                    deinterlace: true,
                    ..Default::default()
                })
            },
            "video.ffmpeg.deinterlace",
        ),
        (
            TranscodeLevel::Expert,
            |d| {
                d.video.as_mut().unwrap().ffmpeg = Some(FfmpegVideoSettings {
                    pixel_format: Some("yuv420p10le".to_string()),
                    ..Default::default()
                })
            },
            "video.ffmpeg.pixelFormat",
        ),
        (
            TranscodeLevel::Expert,
            |d| {
                d.video.as_mut().unwrap().ffmpeg = Some(FfmpegVideoSettings {
                    extra_args: Some("-svtav1-params tune=0".to_string()),
                    ..Default::default()
                })
            },
            "video.ffmpeg.extraArgs",
        ),
        (
            TranscodeLevel::Expert,
            |d| {
                d.audio.as_mut().unwrap().ffmpeg = Some(FfmpegAudioSettings {
                    downmix: Some("dpl2".to_string()),
                    ..Default::default()
                })
            },
            "audio.ffmpeg.downmix",
        ),
    ];
    for (level, change, field) in cases {
        let mut draft = match level {
            TranscodeLevel::Simple => simple_draft("Simple"),
            TranscodeLevel::Intermediate => intermediate_draft(TranscodeEncoder::RemoteWorker),
            TranscodeLevel::Expert => expert_draft(TranscodeEncoder::RemoteWorker),
        };
        change(&mut draft);
        assert_eq!(
            refusal_of(&draft),
            (refusal::SETTING_NOT_CARRIED_OUT, Some(field.to_string())),
            "{field}"
        );
    }
}
