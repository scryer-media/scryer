//! A planned pass as the transcode command crate's spec: the one place a
//! [`TranscodePass`] becomes the [`command::PassSpec`] a worker or an SSH
//! host runs.

use scryer_transcode_command as command;
use scryer_transcode_command::fields::Field;

use super::TranscodePass;
use super::disc::{DvdVideoCodec, RemuxTrack};
use super::plan::{
    FieldTreatment, PassPreset, PassRate, PlannedBitDepth, PlannedEncoder, PlannedFields,
    PlannedMatrix, PlannedPrimaries, PlannedRange, PlannedSourceFormat, PlannedSubtitleAction,
    PlannedTonemapSource, PlannedTrack, PlannedTransfer, RemuxSide, X265Preset,
};
use crate::transcoding::tuning::{SvtAv1TuneValue, TunedSetting, X265TuneValue};

/// The copy of one of a disc title's play items, as the title's worker runs
/// it when it makes the title itself.
pub fn item_copy_spec(item: &super::disc::DiscItem) -> command::PassSpec {
    let side = RemuxSide {
        tracks: item.tracks.clone(),
        ..RemuxSide::default()
    };
    remux_spec(PlannedSourceFormat::Mpegts, &side, None)
}

/// How often the encoded video is cut into a new segment, and so how much
/// of it a stopped run can lose. The odd microsecond keeps the cuts off the
/// round times frames often fall on.
pub const CUT_EVERY_US: u64 = 150_000_337;

/// How far ffmpeg reads into an MPEG-TS source to find its streams.
const MPEGTS_PROBE_US: u64 = 600_000_000;
const MPEGTS_PROBE_BYTES: u64 = 256 << 20;

/// The field treatment a pass names: the one a pass before it found, else
/// a sampling of the pictures; `None` for pictures left as they are, and
/// for whole frames this run's worker is not asked about.
pub(crate) fn field_treatment(fields: PlannedFields) -> Option<command::Fields> {
    match fields.known() {
        None | Some(FieldTreatment::Unknown) => {
            fields.treats().then_some(command::Fields::Measure {
                duration_us: fields.duration_us,
                film_rate: fields.film_rate,
            })
        }
        Some(FieldTreatment::None) => None,
        Some(FieldTreatment::Deinterlace) => Some(command::Fields::Deinterlace),
        Some(FieldTreatment::InverseTelecine { first_frame_us }) => {
            Some(command::Fields::InverseTelecine { first_frame_us })
        }
        Some(FieldTreatment::FilmRate { first_frame_us }) => {
            Some(command::Fields::FilmRate { first_frame_us })
        }
    }
}

/// The pass fields `spec` sets that a worker must read, which the command
/// crate gives by name; `None` when it sets one this build has no name for,
/// so no worker is known to read it.
pub(crate) fn fields_of(spec: &command::PassSpec) -> Option<Vec<Field>> {
    spec.fields_used().into_iter().map(Field::named).collect()
}

/// A pass as the worker runs it: always Matroska out, the video encoded
/// with an AV1 or HEVC encoder into segments cut every [`CUT_EVERY_US`] or
/// copied as a side track, decoded in software, read from the start of the
/// source or from where the run resumes. A disc job's copy pass is
/// a remux of one play item's streams.
pub fn pass_spec(pass: &TranscodePass) -> command::PassSpec {
    if pass.builds_title() {
        return command::PassSpec::title_build();
    }
    if let Some(side) = &pass.remux {
        return remux_spec(pass.source_format, side, pass.threads);
    }
    command::PassSpec {
        kind: command::PassKind::Transcode,
        threads: pass.threads,
        source: Some(command::Source {
            format: source_format(pass.source_format),
            seek_cs: pass.resume.map_or(0, |resume| resume.seek_cs),
            // An MPEG-TS source can bury a stream's first packet deep in
            // the file; ffmpeg reads further than its default before it
            // gives up on finding the stream.
            probe: (pass.source_format == PlannedSourceFormat::Mpegts).then_some(command::Probe {
                duration_us: MPEGTS_PROBE_US,
                bytes: MPEGTS_PROBE_BYTES,
            }),
            video_codec: None,
        }),
        video: pass.video.as_ref().map(|video| match &video.expert {
            Some(arguments) => expert_video(pass, video.encoder, video.stream, arguments),
            None => command::VideoEncode {
                encoder: pass_encoder(video.encoder),
                decode: command::Decode::Software,
                rate: Some(match video.rate {
                    PassRate::Crf { value } => command::RateControl::Crf { value },
                    PassRate::Cq { value } => command::RateControl::Cq { value },
                    PassRate::Quality { value } => command::RateControl::Quality { value },
                    PassRate::Bitrate { bits_per_second } => {
                        command::RateControl::Bitrate { bits_per_second }
                    }
                }),
                cap: video.rate_cap.map(|cap| command::RateCap {
                    max_kbps: cap.max_kbps,
                    buffer_kbits: cap.buffer_kbits,
                }),
                preset: video.preset.map(|preset| match preset {
                    PassPreset::SvtAv1 { level } => command::Preset::SvtAv1 { level },
                    PassPreset::Aom { cpu_used } => command::Preset::Aom { cpu_used },
                    PassPreset::X265 { speed } => command::Preset::X265 {
                        speed: x265_speed(speed),
                    },
                    PassPreset::Nvenc { level } => command::Preset::Nvenc { level },
                    PassPreset::X264 { speed } => command::Preset::X264 {
                        speed: x265_speed(speed),
                    },
                }),
                tune: video_tune(&video.tuning),
                tuning: encoder_tuning(&video.tuning),
                film_grain: video.film_grain,
                key_interval: video.key_interval,
                colour: video.colour.map(|colour| command::Colour {
                    primaries: colour.primaries.map(|value| match value {
                        PlannedPrimaries::Bt709 => command::Primaries::Bt709,
                        PlannedPrimaries::Bt2020 => command::Primaries::Bt2020,
                    }),
                    transfer: colour.transfer.map(|value| match value {
                        PlannedTransfer::Bt709 => command::Transfer::Bt709,
                        PlannedTransfer::Smpte2084 => command::Transfer::Smpte2084,
                        PlannedTransfer::AribStdB67 => command::Transfer::AribStdB67,
                    }),
                    matrix: colour.matrix.map(|value| match value {
                        PlannedMatrix::Bt709 => command::Matrix::Bt709,
                        PlannedMatrix::Bt2020Nc => command::Matrix::Bt2020Nc,
                    }),
                    range: colour.range.map(|value| match value {
                        PlannedRange::Tv => command::Range::Tv,
                        PlannedRange::Pc => command::Range::Pc,
                    }),
                }),
                hdr: video.hdr.map(|hdr| command::Hdr {
                    mastering: hdr.mastering.map(|mastering| command::MasteringDisplay {
                        red: mastering.red,
                        green: mastering.green,
                        blue: mastering.blue,
                        white: mastering.white,
                        max_luminance: mastering.max_luminance,
                        min_luminance: mastering.min_luminance,
                    }),
                    content_light: hdr
                        .content_light
                        .map(|[max_cll, max_fall]| command::ContentLight { max_cll, max_fall }),
                }),
                bit_depth: match video.bit_depth {
                    PlannedBitDepth::Source => command::BitDepth::Source,
                    PlannedBitDepth::Eight => command::BitDepth::Eight,
                    PlannedBitDepth::Ten => command::BitDepth::Ten,
                },
                stream: video.stream,
                stream_id: video
                    .stream
                    .and_then(|stream| pass.stream_ids.get(&stream).copied()),
                crop_even: video.crop_even,
                scale: video.scale.map(|scale| command::Scale {
                    width: scale.width,
                    height: scale.height,
                }),
                tonemap: video.tonemap.map(|tonemap| command::Tonemap {
                    source: match tonemap.source {
                        PlannedTonemapSource::Pq => command::TonemapSource::Pq,
                        PlannedTonemapSource::Hlg => command::TonemapSource::Hlg,
                    },
                    peak_nits: tonemap.peak_nits,
                }),
                dolby_vision: video.dolby_vision,
                dolby_vision_dual_layer: video.dolby_vision_dual_layer,
                trim_us: pass.resume.and_then(|resume| resume.trim_us),
                key_frames_us: Vec::new(),
                cuts_us: Vec::new(),
                first_segment: pass.resume.map_or(0, |resume| resume.first_segment),
                cut_every_us: Some(CUT_EVERY_US),
                expert: None,
                fields: video.fields.and_then(field_treatment),
            },
        }),
        tracks: pass
            .tracks
            .iter()
            .enumerate()
            .map(|(index, track)| match track {
                PlannedTrack::Copy {
                    stream,
                    subtitle,
                    default,
                } => command::SideTrack::Copy {
                    stream: *stream,
                    stream_id: pass.stream_ids.get(stream).copied(),
                    drop_before: None,
                    subtitle: subtitle.as_ref().map(|subtitle| command::Subtitle {
                        codec: subtitle.command_codec(),
                        action: match subtitle.action {
                            PlannedSubtitleAction::Copy => command::SubtitleAction::Copy,
                            PlannedSubtitleAction::Srt => command::SubtitleAction::Srt,
                        },
                    }),
                    title: command::Title::Keep,
                    default: default_flag(*default),
                },
                PlannedTrack::Opus {
                    stream,
                    channels,
                    bits_per_second,
                    added,
                    default,
                } => {
                    let opus = pass.opus.get(&index);
                    command::SideTrack::Opus {
                        stream: *stream,
                        stream_id: pass.stream_ids.get(stream).copied(),
                        channels: *channels,
                        bits_per_second: *bits_per_second,
                        resume: opus.map(|o| command::ResumeGrid {
                            spacing: o.grid.spacing,
                            frame: o.grid.frame,
                            key_offset: o.grid.key_offset,
                        }),
                        trim_samples: opus.and_then(|o| o.trim_samples),
                        preroll_packets: opus.map_or(0, |o| o.preroll_packets),
                        // A track added beside the source's takes no title from
                        // the stream it is made of and is never the default.
                        title: if *added {
                            command::Title::Clear
                        } else {
                            command::Title::Keep
                        },
                        default: if *added {
                            command::DefaultFlag::Off
                        } else {
                            default_flag(*default)
                        },
                    }
                }
                PlannedTrack::Audio { stream, default } => command::SideTrack::Audio {
                    stream: *stream,
                    stream_id: pass.stream_ids.get(stream).copied(),
                    title: command::Title::Keep,
                    default: default_flag(*default),
                },
            })
            .collect(),
        attachments: pass.attachments,
        covers: pass.covers,
        audio_arguments: pass.audio_arguments.clone(),
        length_us: pass.length_us,
        disc_read: None,
        title_read: None,
        range_read: None,
        stills: None,
        preview_clip: None,
        menu_text: None,
        compare: None,
    }
}

/// An Expert profile's video encode: its arguments and the encoder they
/// name, decoded in software, cut and resumed as every encode is. None of
/// the modelled settings are given.
fn expert_video(
    pass: &TranscodePass,
    encoder: PlannedEncoder,
    stream: Option<u32>,
    arguments: &[String],
) -> command::VideoEncode {
    command::VideoEncode {
        encoder: pass_encoder(encoder),
        decode: command::Decode::Software,
        rate: None,
        cap: None,
        preset: None,
        tune: None,
        tuning: None,
        film_grain: None,
        key_interval: None,
        colour: None,
        hdr: None,
        bit_depth: command::BitDepth::Source,
        stream,
        stream_id: stream.and_then(|stream| pass.stream_ids.get(&stream).copied()),
        crop_even: false,
        scale: None,
        tonemap: None,
        dolby_vision: false,
        dolby_vision_dual_layer: false,
        trim_us: pass.resume.and_then(|resume| resume.trim_us),
        key_frames_us: Vec::new(),
        cuts_us: Vec::new(),
        first_segment: pass.resume.map_or(0, |resume| resume.first_segment),
        cut_every_us: Some(CUT_EVERY_US),
        expert: Some(arguments.to_vec()),
        fields: None,
    }
}

/// A copy pass of `side`'s tracks, read from an MPEG-TS byte range or a
/// DVD's program stream, whose video is read as the IFO names it.
fn remux_spec(
    format: PlannedSourceFormat,
    side: &RemuxSide,
    threads: Option<u16>,
) -> command::PassSpec {
    command::PassSpec {
        kind: command::PassKind::Remux,
        threads,
        source: Some(command::Source {
            format: source_format(format),
            seek_cs: 0,
            probe: Some(command::Probe {
                duration_us: MPEGTS_PROBE_US,
                bytes: MPEGTS_PROBE_BYTES,
            }),
            video_codec: side.dvd_video.map(dvd_video_codec),
        }),
        video: None,
        tracks: side
            .tracks
            .iter()
            .map(|track| remux_track(*track))
            .collect(),
        attachments: false,
        covers: false,
        audio_arguments: Vec::new(),
        length_us: None,
        disc_read: None,
        title_read: None,
        range_read: None,
        stills: None,
        preview_clip: None,
        menu_text: None,
        compare: None,
    }
}

/// Where a copy pass of `tracks` writes each of them in its piece: per
/// track, in order, the indexes of the output streams it gives. A TrueHD
/// track gives two, the TrueHD and then the AC-3 core its packet id also
/// carries; every other track gives one.
pub fn remux_track_outputs(tracks: &[RemuxTrack]) -> Vec<std::ops::Range<u32>> {
    let side = RemuxSide {
        tracks: tracks.to_vec(),
        ..RemuxSide::default()
    };
    remux_spec(PlannedSourceFormat::Mpegts, &side, None).track_outputs()
}

/// The codec ffmpeg reads a DVD title's video as.
pub fn dvd_video_codec(video: DvdVideoCodec) -> command::InputVideoCodec {
    match video {
        DvdVideoCodec::Mpeg1 => command::InputVideoCodec::Mpeg1video,
        DvdVideoCodec::Mpeg2 => command::InputVideoCodec::Mpeg2video,
    }
}

/// A copy pass's stream, named by its packet id.
fn remux_track(track: RemuxTrack) -> command::SideTrack {
    match track {
        RemuxTrack::Copy { stream_id } => command::SideTrack::Copy {
            stream: stream_id,
            stream_id: Some(stream_id),
            drop_before: None,
            subtitle: None,
            title: command::Title::Keep,
            default: command::DefaultFlag::Keep,
        },
        RemuxTrack::Lpcm { stream_id } => command::SideTrack::Lpcm {
            stream_id,
            title: command::Title::Keep,
            default: command::DefaultFlag::Keep,
        },
        RemuxTrack::Truehd { stream_id } => command::SideTrack::Truehd {
            stream_id,
            title: command::Title::Keep,
            default: command::DefaultFlag::Keep,
        },
    }
}

/// The tune the tuning table chose, when it chose one.
fn video_tune(tuning: &[TunedSetting]) -> Option<command::Tune> {
    tuning.iter().find_map(|setting| match setting {
        TunedSetting::X265Tune {
            value: X265TuneValue::Animation,
        } => Some(command::Tune::X265 {
            tune: command::X265Tune::Animation,
        }),
        TunedSetting::SvtAv1Tune {
            value: SvtAv1TuneValue::VisualQuality,
        } => Some(command::Tune::SvtAv1 {
            metric: command::SvtAv1Tune::VisualQuality,
        }),
        TunedSetting::SvtAv1VarianceBoostStrength { .. } => None,
    })
}

/// The encoder parameters the tuning table chose; `None` when it chose
/// none, so the encoder keeps its own defaults.
fn encoder_tuning(tuning: &[TunedSetting]) -> Option<command::Tuning> {
    let mut svt = None::<command::SvtAv1Tuning>;
    for setting in tuning {
        match *setting {
            TunedSetting::SvtAv1VarianceBoostStrength { value } => {
                svt.get_or_insert_default().variance_boost = Some(command::VarianceBoost {
                    strength: Some(value),
                    ..Default::default()
                });
            }
            TunedSetting::X265Tune { .. } | TunedSetting::SvtAv1Tune { .. } => {}
        }
    }
    svt.map(command::Tuning::SvtAv1)
}

fn default_flag(flag: Option<bool>) -> command::DefaultFlag {
    match flag {
        None => command::DefaultFlag::Keep,
        Some(true) => command::DefaultFlag::On,
        Some(false) => command::DefaultFlag::Off,
    }
}

fn source_format(value: PlannedSourceFormat) -> command::SourceFormat {
    match value {
        PlannedSourceFormat::Matroska => command::SourceFormat::Matroska,
        PlannedSourceFormat::Mov => command::SourceFormat::Mov,
        PlannedSourceFormat::Mpegts => command::SourceFormat::Mpegts,
        PlannedSourceFormat::Avi => command::SourceFormat::Avi,
        PlannedSourceFormat::Flv => command::SourceFormat::Flv,
        PlannedSourceFormat::Asf => command::SourceFormat::Asf,
        PlannedSourceFormat::Ogg => command::SourceFormat::Ogg,
        PlannedSourceFormat::Mxf => command::SourceFormat::Mxf,
        PlannedSourceFormat::Mpeg => command::SourceFormat::Mpeg,
    }
}

pub(crate) fn pass_encoder(value: PlannedEncoder) -> command::VideoEncoder {
    match value {
        PlannedEncoder::SvtAv1 => command::VideoEncoder::SvtAv1,
        PlannedEncoder::Aom => command::VideoEncoder::Aom,
        PlannedEncoder::X265 => command::VideoEncoder::X265,
        PlannedEncoder::Av1Vaapi => command::VideoEncoder::Av1Vaapi,
        PlannedEncoder::HevcVaapi => command::VideoEncoder::HevcVaapi,
        PlannedEncoder::Av1Qsv => command::VideoEncoder::Av1Qsv,
        PlannedEncoder::HevcQsv => command::VideoEncoder::HevcQsv,
        PlannedEncoder::Av1Nvenc => command::VideoEncoder::Av1Nvenc,
        PlannedEncoder::HevcNvenc => command::VideoEncoder::HevcNvenc,
        PlannedEncoder::HevcVideotoolbox => command::VideoEncoder::HevcVideotoolbox,
        PlannedEncoder::Av1Vulkan => command::VideoEncoder::Av1Vulkan,
        PlannedEncoder::HevcVulkan => command::VideoEncoder::HevcVulkan,
        PlannedEncoder::Av1Amf => command::VideoEncoder::Av1Amf,
        PlannedEncoder::HevcAmf => command::VideoEncoder::HevcAmf,
        PlannedEncoder::X264 => command::VideoEncoder::X264,
        PlannedEncoder::H264Vaapi => command::VideoEncoder::H264Vaapi,
        PlannedEncoder::H264Qsv => command::VideoEncoder::H264Qsv,
        PlannedEncoder::H264Nvenc => command::VideoEncoder::H264Nvenc,
        PlannedEncoder::H264Videotoolbox => command::VideoEncoder::H264Videotoolbox,
        PlannedEncoder::H264Vulkan => command::VideoEncoder::H264Vulkan,
        PlannedEncoder::H264Amf => command::VideoEncoder::H264Amf,
    }
}

fn x265_speed(value: X265Preset) -> command::X265Speed {
    match value {
        X265Preset::Ultrafast => command::X265Speed::Ultrafast,
        X265Preset::Superfast => command::X265Speed::Superfast,
        X265Preset::Veryfast => command::X265Speed::Veryfast,
        X265Preset::Faster => command::X265Speed::Faster,
        X265Preset::Fast => command::X265Speed::Fast,
        X265Preset::Medium => command::X265Speed::Medium,
        X265Preset::Slow => command::X265Speed::Slow,
        X265Preset::Slower => command::X265Speed::Slower,
        X265Preset::Veryslow => command::X265Speed::Veryslow,
        X265Preset::Placebo => command::X265Speed::Placebo,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::plan::{PassVideo, PlannedColour, PlannedHdr, PlannedRateCap};

    use super::*;

    pub(crate) fn pass(encoder: PlannedEncoder) -> TranscodePass {
        TranscodePass {
            resume: None,
            opus: Default::default(),
            remux: None,
            title: None,
            source_format: PlannedSourceFormat::Mov,
            video: Some(PassVideo {
                encoder,
                rate: PassRate::Crf { value: 30 },
                preset: Some(PassPreset::SvtAv1 { level: 6 }),
                film_grain: Some(8),
                key_interval: Some(240),
                colour: Some(PlannedColour {
                    primaries: Some(PlannedPrimaries::Bt2020),
                    transfer: Some(PlannedTransfer::Smpte2084),
                    matrix: Some(PlannedMatrix::Bt2020Nc),
                    range: Some(PlannedRange::Tv),
                }),
                hdr: Some(PlannedHdr {
                    mastering: None,
                    content_light: Some([1000, 400]),
                }),
                bit_depth: PlannedBitDepth::Ten,
                stream: Some(0),
                rate_cap: None,
                crop_even: false,
                scale: None,
                tonemap: None,
                fields: None,
                dolby_vision: false,
                dolby_vision_dual_layer: false,
                tuning: Vec::new(),
                expert: None,
            }),
            tracks: vec![
                PlannedTrack::copy(2),
                PlannedTrack::Opus {
                    stream: 1,
                    channels: 6,
                    bits_per_second: 256_000,
                    added: false,
                    default: None,
                },
            ],
            attachments: true,
            covers: false,
            stream_ids: Default::default(),
            threads: None,
            audio_arguments: Vec::new(),
            length_us: None,
        }
    }

    #[cfg_attr(unit_test_group = "9", test)]
    fn every_planned_encoder_is_an_encoder_of_its_format_the_worker_knows() {
        for encoder in PlannedEncoder::ALL {
            let mapped = pass_encoder(encoder);
            assert_eq!(mapped.is_software(), encoder.is_software(), "{encoder:?}");
            let codec = mapped.codec().expect("a known encoder has a codec");
            let expected = match encoder.format() {
                crate::transcode_profiles::TranscodeVideoFormat::Av1 => command::Codec::Av1,
                crate::transcode_profiles::TranscodeVideoFormat::Hevc => command::Codec::Hevc,
                crate::transcode_profiles::TranscodeVideoFormat::H264 => command::Codec::H264,
            };
            assert_eq!(codec, expected, "{encoder:?}");
        }
    }

    #[cfg_attr(unit_test_group = "9", test)]
    fn a_tone_mapped_x264_pass_becomes_a_spec_the_worker_accepts() {
        let mut pass = pass(PlannedEncoder::X264);
        let video = pass.video.as_mut().expect("an encoded video");
        video.rate = PassRate::Crf { value: 20 };
        video.preset = Some(PassPreset::X264 {
            speed: X265Preset::Slow,
        });
        video.colour = None;
        video.hdr = None;
        video.bit_depth = PlannedBitDepth::Source;
        video.film_grain = None;
        video.tonemap = Some(super::super::plan::PlannedTonemap {
            source: PlannedTonemapSource::Pq,
            peak_nits: Some(4000),
        });
        let spec = pass_spec(&pass);
        spec.validate().expect("the spec is valid");
        let video = spec.video.as_ref().expect("an encoded video");
        assert_eq!(video.encoder, command::VideoEncoder::X264);
        assert_eq!(
            video.preset,
            Some(command::Preset::X264 {
                speed: command::X265Speed::Slow
            })
        );
        assert_eq!(
            video.tonemap,
            Some(command::Tonemap {
                source: command::TonemapSource::Pq,
                peak_nits: Some(4000),
            })
        );
        assert!(fields_of(&spec).unwrap().contains(&Field::Tonemap));
        assert!(fields_of(&spec).unwrap().contains(&Field::H264));
    }

    #[cfg_attr(unit_test_group = "9", test)]
    fn a_planned_pass_becomes_a_spec_the_worker_accepts() {
        let spec = pass_spec(&pass(PlannedEncoder::SvtAv1));
        spec.validate().expect("the spec is valid");
        assert_eq!(spec.source.unwrap().format, command::SourceFormat::Mov);
        let video = spec.video.as_ref().expect("an encoded video");
        assert_eq!(video.encoder, command::VideoEncoder::SvtAv1);
        assert_eq!(video.decode, command::Decode::Software);
        assert_eq!(video.rate, Some(command::RateControl::Crf { value: 30 }));
        assert_eq!(
            video.hdr.and_then(|hdr| hdr.content_light),
            Some(command::ContentLight {
                max_cll: 1000,
                max_fall: 400
            })
        );
        assert_eq!(
            spec.tracks,
            vec![
                command::SideTrack::Copy {
                    stream: 2,
                    stream_id: None,
                    drop_before: None,
                    subtitle: None,
                    title: command::Title::Keep,
                    default: command::DefaultFlag::Keep,
                },
                command::SideTrack::Opus {
                    stream: 1,
                    stream_id: None,
                    channels: 6,
                    bits_per_second: 256_000,
                    resume: None,
                    trim_samples: None,
                    preroll_packets: 0,
                    title: command::Title::Keep,
                    default: command::DefaultFlag::Keep,
                },
            ]
        );
        assert!(spec.attachments);
    }

    /// An x265 pass that keeps Dolby Vision carries its HRD to the worker,
    /// which turns Dolby Vision on over that VBV.
    #[cfg_attr(unit_test_group = "9", test)]
    fn an_x265_dolby_vision_pass_writes_its_vbv() {
        let mut pass = pass(PlannedEncoder::X265);
        let video = pass.video.as_mut().unwrap();
        video.preset = None;
        video.film_grain = None;
        video.dolby_vision = true;
        video.rate_cap = Some(PlannedRateCap {
            max_kbps: 130_000,
            buffer_kbits: Some(160_000),
        });
        pass.attachments = false;
        let spec = pass_spec(&pass);
        spec.validate().expect("the spec is valid");
        let devices = std::collections::HashMap::new();
        let dialect = command::Dialect::for_build(Some(command::FFMPEG_FLOOR), command::Os::Linux)
            .expect("dialect");
        let argv = command::translate(
            &spec,
            &dialect,
            &command::PassContext {
                input: command::Input::Link("http://127.0.0.1:1/source.mkv"),
                devices: &devices,
                filters: command::Filters::Unknown,
                decoders: Default::default(),
                encoders: Default::default(),
                fork: None,
            },
        )
        .expect("x265 writes Dolby Vision")
        .argv;
        let at = argv.iter().position(|a| a == "-maxrate").expect("a VBV");
        assert_eq!(
            argv[at..at + 4],
            ["-maxrate", "130000k", "-bufsize", "160000k"]
        );
        assert!(argv.windows(2).any(|w| w == ["-dolbyvision", "1"]));
    }

    /// The core decides which worker reads a pass from its own list of the
    /// fields the pass sets; it must be the list the worker's spec names.
    #[cfg_attr(unit_test_group = "9", test)]
    fn the_fields_a_pass_sets_are_the_ones_its_spec_names() {
        let mut passes = vec![pass(PlannedEncoder::SvtAv1)];
        let mut plain = pass(PlannedEncoder::SvtAv1);
        plain.attachments = false;
        if let Some(video) = &mut plain.video {
            video.bit_depth = PlannedBitDepth::Source;
            video.stream = None;
        }
        passes.push(plain);
        passes.push(full_pass());
        let mut tuned = full_pass();
        if let Some(video) = &mut tuned.video {
            video.tuning = vec![TunedSetting::SvtAv1VarianceBoostStrength { value: 1 }];
        }
        passes.push(tuned);
        let mut x265 = pass(PlannedEncoder::X265);
        if let Some(video) = &mut x265.video {
            video.preset = None;
            video.film_grain = None;
            video.tuning = vec![TunedSetting::X265Tune {
                value: X265TuneValue::Animation,
            }];
        }
        passes.push(x265);
        let mut visual = full_pass();
        if let Some(video) = &mut visual.video {
            video.tuning = vec![TunedSetting::SvtAv1Tune {
                value: SvtAv1TuneValue::VisualQuality,
            }];
        }
        passes.push(visual);
        let mut scaled = pass(PlannedEncoder::SvtAv1);
        if let Some(video) = &mut scaled.video {
            video.scale = Some(super::super::plan::PlannedScale {
                width: 1920,
                height: 1080,
            });
        }
        passes.push(scaled);
        let mut tone_mapped = pass(PlannedEncoder::H264Nvenc);
        if let Some(video) = &mut tone_mapped.video {
            video.tonemap = Some(super::super::plan::PlannedTonemap {
                source: PlannedTonemapSource::Hlg,
                peak_nits: None,
            });
        }
        passes.push(tone_mapped);
        for pass in passes {
            let mut planned = pass.fields_used();
            let mut named = fields_of(&pass_spec(&pass)).unwrap();
            planned.sort_unstable();
            named.sort_unstable();
            assert_eq!(planned, named, "{pass:?}");
        }
    }

    /// A pass that sets every field the core plans: stream ids, an MPEG-TS
    /// probe, an added stereo track and a converted subtitle.
    fn full_pass() -> TranscodePass {
        use super::super::plan::PlannedSubtitle;
        let mut pass = pass(PlannedEncoder::SvtAv1);
        pass.source_format = PlannedSourceFormat::Mpegts;
        pass.tracks = vec![
            PlannedTrack::Copy {
                stream: 2,
                subtitle: Some(PlannedSubtitle {
                    codec: "mov_text".into(),
                    action: PlannedSubtitleAction::Srt,
                }),
                default: None,
            },
            PlannedTrack::Opus {
                stream: 1,
                channels: 2,
                bits_per_second: 128_000,
                added: true,
                default: None,
            },
        ];
        pass.stream_ids = [(0, 256), (1, 257), (2, 258)].into_iter().collect();
        pass.threads = Some(12);
        if let Some(video) = &mut pass.video {
            video.rate_cap = Some(PlannedRateCap {
                max_kbps: 8_000,
                buffer_kbits: None,
            });
        }
        pass
    }

    #[cfg_attr(unit_test_group = "9", test)]
    fn an_executor_thread_count_reaches_the_spec() {
        let spec = pass_spec(&full_pass());
        spec.validate().expect("the spec is valid");
        assert_eq!(spec.threads, Some(12));
        assert_eq!(pass_spec(&pass(PlannedEncoder::SvtAv1)).threads, None);
    }

    #[cfg_attr(unit_test_group = "9", test)]
    fn a_full_pass_names_ids_probe_subtitle_and_an_untitled_added_track() {
        let spec = pass_spec(&full_pass());
        spec.validate().expect("the spec is valid");
        assert!(spec.source.unwrap().probe.is_some());
        assert_eq!(
            spec.video.as_ref().and_then(|video| video.stream_id),
            Some(256)
        );
        match &spec.tracks[0] {
            command::SideTrack::Copy {
                stream_id,
                subtitle,
                ..
            } => {
                assert_eq!(*stream_id, Some(258));
                let subtitle = subtitle.as_ref().expect("a subtitle");
                assert_eq!(subtitle.codec, command::SubtitleCodec::MovText);
                assert_eq!(subtitle.action, command::SubtitleAction::Srt);
            }
            other => panic!("{other:?}"),
        }
        match &spec.tracks[1] {
            command::SideTrack::Opus {
                stream_id,
                title,
                default,
                ..
            } => {
                assert_eq!(*stream_id, Some(257));
                assert_eq!(*title, command::Title::Clear);
                assert_eq!(*default, command::DefaultFlag::Off);
            }
            other => panic!("{other:?}"),
        }
    }

    fn remux_pass(tracks: Vec<RemuxTrack>) -> TranscodePass {
        use super::super::disc::DiscItem;
        use super::super::plan::TranscodePlan;
        let lpcm = tracks
            .iter()
            .any(|track| matches!(track, RemuxTrack::Lpcm { .. }));
        let plan: TranscodePlan = serde_json::from_value(serde_json::json!({
            "profile": super::super::plan::tests_snapshot(),
            "source_format": "mpegts",
            "video": null,
            "tracks": [],
            "attachments": 0,
            "remux": { "lpcm": lpcm },
        }))
        .expect("plan");
        let item = DiscItem {
            clip_path: "BDMV/STREAM/00001.m2ts".into(),
            offset: 0,
            length: 192 * 100,
            continued: Vec::new(),
            in_45k: 0,
            out_45k: 45_000,
            connection: 1,
            tracks,
            carried: None,
        };
        super::super::plan::remux_pass(&plan, &item)
    }

    #[cfg_attr(unit_test_group = "9", test)]
    fn a_copy_pass_is_a_remux_the_command_accepts_and_names_its_field() {
        let pass = remux_pass(vec![
            RemuxTrack::Copy { stream_id: 0x1011 },
            RemuxTrack::Truehd { stream_id: 0x1100 },
            RemuxTrack::Lpcm { stream_id: 0x1101 },
            RemuxTrack::Copy { stream_id: 0x1200 },
        ]);
        let spec = pass_spec(&pass);
        spec.validate().expect("the remux spec is valid");
        assert_eq!(spec.kind, command::PassKind::Remux);
        assert_eq!(spec.source.unwrap().format, command::SourceFormat::Mpegts);
        assert!(spec.video.is_none());
        assert_eq!(
            spec.tracks[1],
            command::SideTrack::Truehd {
                stream_id: 0x1100,
                title: command::Title::Keep,
                default: command::DefaultFlag::Keep,
            }
        );
        let mut planned = pass.fields_used();
        let mut named = fields_of(&spec).unwrap();
        planned.sort_unstable();
        named.sort_unstable();
        assert_eq!(planned, named);
        assert!(planned.contains(&Field::Remux));
    }

    #[cfg_attr(unit_test_group = "9", test)]
    fn a_truehd_copy_gives_two_streams_and_moves_later_tracks_up() {
        assert_eq!(
            remux_track_outputs(&[
                RemuxTrack::Copy { stream_id: 0x1011 },
                RemuxTrack::Truehd { stream_id: 0x1100 },
                RemuxTrack::Copy { stream_id: 0x1101 },
                RemuxTrack::Truehd { stream_id: 0x1102 },
                RemuxTrack::Lpcm { stream_id: 0x1103 },
            ]),
            vec![0..1, 1..3, 3..4, 4..6, 6..7]
        );
    }

    #[cfg_attr(unit_test_group = "9", test)]
    fn an_lpcm_copy_is_refused_by_an_ffmpeg_without_its_decoder() {
        let spec = pass_spec(&remux_pass(vec![
            RemuxTrack::Copy { stream_id: 0x1011 },
            RemuxTrack::Lpcm { stream_id: 0x1100 },
        ]));
        let devices = std::collections::HashMap::new();
        let encoders = vec![command::FLAC_ENCODER.to_string()];
        let without = vec!["h264".to_string()];
        let with = vec![command::LPCM_DECODER.to_string()];
        let dialect = command::Dialect::for_build(Some(command::FFMPEG_FLOOR), command::Os::Linux)
            .expect("dialect");
        let translate = |decoders: &[String], fork: Option<command::ForkLevel>| {
            command::translate(
                &spec,
                &dialect,
                &command::PassContext {
                    input: command::Input::Link("http://127.0.0.1:1/source.m2ts"),
                    devices: &devices,
                    filters: command::Filters::Unknown,
                    decoders: command::Codecs::Listed(decoders),
                    encoders: command::Codecs::Listed(&encoders),
                    fork,
                },
            )
        };
        let fixed = Some(command::ForkLevel::LPCM_TO_FLAC);
        let refused = translate(&without, fixed).expect_err("no pcm_bluray decoder");
        assert_eq!(refused.code, command::codes::AUDIO_CODEC);
        translate(&with, fixed).expect("the decoder and encoder are listed");
        // Below the fix level the conversion is refused as a build matter.
        let refused = translate(&with, None).expect_err("not Scryer's ffmpeg");
        assert_eq!(refused.code, command::codes::FFMPEG_BUILD);
    }
}
