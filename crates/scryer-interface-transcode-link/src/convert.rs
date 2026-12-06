//! The link's wire types as the worker use cases take them.

use chrono::{DateTime, Utc};
use scryer_application::transcoding::jobs::TranscodePass;
use scryer_application::transcoding::jobs::plan::{
    PassPreset, PassRate, PlannedBitDepth, PlannedEncoder, PlannedMatrix, PlannedPrimaries,
    PlannedRange, PlannedSourceFormat, PlannedSubtitleAction, PlannedTrack, PlannedTransfer,
    X265Preset,
};
use scryer_application::transcoding::worker_logs::{
    WorkerLogBatch, WorkerLogLevel, WorkerLogOrigin, WorkerLogRecord,
};
use scryer_application::transcoding::workers::capabilities::{
    WorkerCapabilities, WorkerGpuDevice, WorkerGpuVendor, WorkerHardwareProbe, WorkerProbeFailure,
    WorkerProbeKind,
};
use scryer_application::transcoding::workers::capabilities_from_link::{
    family, ffmpeg_capabilities,
};
use scryer_application::transcoding::workers::check_in::{
    ScratchWriteTest, WorkerArch, WorkerDistribution, WorkerFfmpeg, WorkerRuntime,
};
use scryer_application::transcoding::workers::{
    FfmpegRelease, FfmpegSource, ParkedJobReport, WorkerCheckIn, WorkerLiveStatus,
    WorkerMetricBucket, WorkerMetricKind, WorkerMetricSample, WorkerMetricsSnapshot,
};
use scryer_transcode_command as command;
use scryer_transcode_link::checkin::{
    self, CheckIn, GpuVendor, ProbeFailure, ProbeKind, RuntimeKind, Status,
};
use scryer_transcode_link::log::{Admitted, Level, Source};
use scryer_transcode_link::metrics::{MetricKind, MetricsSnapshot};
use scryer_transcode_link::park::ParkReport;
use scryer_transcode_link::version::{Arch, Distribution};

/// A check-in as the worker record keeps it.
pub fn check_in(value: &CheckIn) -> WorkerCheckIn {
    let live = live_status(&value.status);
    WorkerCheckIn {
        runtime: match value.runtime.kind {
            RuntimeKind::Container => WorkerRuntime::Container,
            RuntimeKind::Native => WorkerRuntime::Native,
            RuntimeKind::Unknown => WorkerRuntime::Unknown,
        },
        distribution: match value.distribution {
            Distribution::Container => WorkerDistribution::Container,
            Distribution::Standalone => WorkerDistribution::Standalone,
            Distribution::Unknown => WorkerDistribution::Unknown,
        },
        os_name: value.system.os_name.clone(),
        os_version: value.system.os_version.clone(),
        arch: match value.system.arch {
            Arch::X86_64 => WorkerArch::X86_64,
            Arch::Aarch64 => WorkerArch::Aarch64,
            Arch::Unknown => WorkerArch::Unknown,
        },
        cpu_model: value.system.cpu_model.clone(),
        cpu_threads: Some(value.system.cpu_threads).filter(|threads| *threads > 0),
        memory_total_bytes: value.system.memory_total_bytes,
        scratch_total_bytes: live.scratch_total_bytes,
        scratch_free_bytes: live.scratch_free_bytes,
        scratch_write_test: live.scratch_write_test,
        scratch_below_floor: live.scratch_below_floor,
        ffmpeg: WorkerFfmpeg {
            found: value.ffmpeg.found,
            version: value.ffmpeg.version.clone(),
            release: value.ffmpeg.release.map(|release| FfmpegRelease {
                major: release.major,
                minor: release.minor,
            }),
            source: match value.ffmpeg.source {
                checkin::FfmpegSource::Bundled => FfmpegSource::Bundled,
                checkin::FfmpegSource::Operator => FfmpegSource::Operator,
                checkin::FfmpegSource::Path => FfmpegSource::Path,
                checkin::FfmpegSource::Jellyfin => FfmpegSource::Jellyfin,
                checkin::FfmpegSource::Unknown => FfmpegSource::Unknown,
            },
            encoders: value.ffmpeg.encoders.clone(),
        },
        hardware_encoders_passed: value
            .hardware
            .probes
            .iter()
            .filter(|probe| probe.kind == ProbeKind::Encode && probe.passed())
            .map(|probe| probe.name.clone())
            .collect(),
        hardware_only: value.hardware_only,
        health_problems: live.health_problems,
        parked_total: live.parked_total,
        pass_fields: value.pass_fields.clone(),
        proven_depths: proven_depths(&value.hardware.encoder_depths),
    }
}

/// The depths each hardware encoder wrote in the worker's probe; for one
/// probed on several devices, only the depths every device wrote, since the
/// job does not choose the device. `None` when the worker sent none.
fn proven_depths(
    probed: &[checkin::EncoderDepths],
) -> Option<std::collections::BTreeMap<String, Vec<u8>>> {
    if probed.is_empty() {
        return None;
    }
    let mut proven: std::collections::BTreeMap<String, Vec<u8>> = Default::default();
    for entry in probed {
        proven
            .entry(entry.encoder.clone())
            .and_modify(|depths| depths.retain(|depth| entry.bit_depths.contains(depth)))
            .or_insert_with(|| entry.bit_depths.clone());
    }
    Some(proven)
}

/// What the worker's ffmpeg and hardware can do, from its check-in.
pub fn capabilities(value: &CheckIn) -> WorkerCapabilities {
    WorkerCapabilities {
        ffmpeg: ffmpeg_capabilities(&value.ffmpeg.capabilities),
        hwaccels: value.hardware.hwaccels.clone(),
        devices: value
            .hardware
            .devices
            .iter()
            .map(|device| WorkerGpuDevice {
                id: device.id.clone(),
                families: device.families.iter().copied().map(family).collect(),
                vendor: match device.vendor {
                    GpuVendor::Intel => WorkerGpuVendor::Intel,
                    GpuVendor::Amd => WorkerGpuVendor::Amd,
                    GpuVendor::Nvidia => WorkerGpuVendor::Nvidia,
                    GpuVendor::Apple => WorkerGpuVendor::Apple,
                    GpuVendor::Qualcomm => WorkerGpuVendor::Qualcomm,
                    GpuVendor::Arm => WorkerGpuVendor::Arm,
                    GpuVendor::Virtio => WorkerGpuVendor::Virtio,
                    GpuVendor::Unknown => WorkerGpuVendor::Unknown,
                },
                vendor_id: device.vendor_id,
                device_id: device.device_id,
                driver: device.driver.clone(),
                encoders: device.encoders.clone(),
                decoders: device.decoders.clone(),
            })
            .collect(),
        probes: value
            .hardware
            .probes
            .iter()
            .map(|probe| WorkerHardwareProbe {
                kind: match probe.kind {
                    ProbeKind::Encode => WorkerProbeKind::Encode,
                    ProbeKind::Decode => WorkerProbeKind::Decode,
                    ProbeKind::Unknown => WorkerProbeKind::Unknown,
                },
                name: probe.name.clone(),
                family: family(probe.family),
                device: probe.device.clone(),
                failure: probe.failure.map(|failure| match failure {
                    ProbeFailure::DeviceMissing => WorkerProbeFailure::DeviceMissing,
                    ProbeFailure::SpawnFailed => WorkerProbeFailure::SpawnFailed,
                    ProbeFailure::ExitedNonZero => WorkerProbeFailure::ExitedNonZero,
                    ProbeFailure::Timeout => WorkerProbeFailure::Timeout,
                    ProbeFailure::NoOutput => WorkerProbeFailure::NoOutput,
                    ProbeFailure::Unknown => WorkerProbeFailure::Unknown,
                }),
            })
            .collect(),
    }
}

/// The changing facts a heartbeat or check-in carries.
pub fn live_status(status: &Status) -> WorkerLiveStatus {
    WorkerLiveStatus {
        scratch_total_bytes: status.scratch.total_bytes,
        scratch_free_bytes: status.scratch.free_bytes,
        scratch_below_floor: status.scratch.below_floor,
        scratch_write_test: match status.scratch.write_test {
            None => ScratchWriteTest::NotRun,
            Some(test) if test.failure.is_some() => ScratchWriteTest::Failed,
            Some(_) => ScratchWriteTest::Passed,
        },
        health_problems: status
            .health
            .iter()
            .map(|problem| problem.code.code().to_string())
            .collect(),
        parked_total: status.parked_total,
    }
}

/// A worker's metrics snapshot as the use cases take it.
pub fn metrics_snapshot(value: MetricsSnapshot) -> WorkerMetricsSnapshot {
    WorkerMetricsSnapshot {
        boot_id: value.boot_id,
        seq: value.seq,
        taken_ms: value.taken_ms,
        samples: value
            .samples
            .into_iter()
            .map(|sample| WorkerMetricSample {
                name: sample.name,
                kind: match sample.kind {
                    MetricKind::Counter => WorkerMetricKind::Counter,
                    MetricKind::Gauge => WorkerMetricKind::Gauge,
                    MetricKind::Histogram => WorkerMetricKind::Histogram,
                    MetricKind::Unknown => WorkerMetricKind::Unknown,
                },
                help: sample.help,
                labels: sample.labels,
                value: sample.value,
                buckets: sample
                    .buckets
                    .into_iter()
                    .map(|bucket| WorkerMetricBucket {
                        le: bucket.le,
                        count: bucket.count,
                    })
                    .collect(),
                count: sample.count,
            })
            .collect(),
    }
}

/// A park report as the use cases take it.
pub fn park_report(value: ParkReport) -> ParkedJobReport {
    ParkedJobReport {
        job_id: value.job,
        run: value.run,
        reason: value.reason.code().to_string(),
        strikes: value.strikes,
        error: value.error,
        parked_at: i64::try_from(value.at_ms)
            .ok()
            .and_then(DateTime::from_timestamp_millis)
            .unwrap_or_else(Utc::now),
    }
}

/// An admitted log batch as Scryer's worker log intake takes it.
pub fn log_batch(admitted: Admitted) -> WorkerLogBatch {
    WorkerLogBatch {
        records: admitted
            .records
            .into_iter()
            .map(|received| {
                let record = received.record;
                WorkerLogRecord {
                    time_ms: record.time_ms,
                    level: match record.level {
                        Level::Error => WorkerLogLevel::Error,
                        Level::Warn => WorkerLogLevel::Warn,
                        Level::Info => WorkerLogLevel::Info,
                        Level::Debug => WorkerLogLevel::Debug,
                        Level::Trace => WorkerLogLevel::Trace,
                        Level::Unknown => WorkerLogLevel::Unknown,
                    },
                    source: match record.source {
                        Source::Worker => WorkerLogOrigin::Worker,
                        Source::Ffmpeg => WorkerLogOrigin::Ffmpeg,
                        Source::Unknown => WorkerLogOrigin::Unknown,
                    },
                    target: record.target,
                    message: record.message,
                    job: record.job,
                    run: record.run,
                    fields: record.fields,
                }
            })
            .collect(),
        dropped: admitted.dropped,
    }
}

/// How far ffmpeg reads into an MPEG-TS source to find its streams.
const MPEGTS_PROBE_US: u64 = 600_000_000;
const MPEGTS_PROBE_BYTES: u64 = 256 << 20;

/// A pass as the worker runs it: always Matroska out, the video encoded
/// with an AV1 or HEVC encoder or copied as a side track, decoded in
/// software, read from the start of the source.
pub fn pass_spec(pass: &TranscodePass) -> command::PassSpec {
    command::PassSpec {
        source: command::Source {
            format: source_format(pass.source_format),
            seek_cs: 0,
            // An MPEG-TS source can bury a stream's first packet deep in
            // the file; ffmpeg reads further than its default before it
            // gives up on finding the stream.
            probe: (pass.source_format == PlannedSourceFormat::Mpegts).then_some(command::Probe {
                duration_us: MPEGTS_PROBE_US,
                bytes: MPEGTS_PROBE_BYTES,
            }),
        },
        video: pass.video.as_ref().map(|video| command::VideoEncode {
            encoder: pass_encoder(video.encoder),
            decode: command::Decode::Software,
            rate: Some(match video.rate {
                PassRate::Crf { value } => command::RateControl::Crf { value },
                PassRate::Cq { value } => command::RateControl::Cq { value },
                PassRate::Bitrate { bits_per_second } => {
                    command::RateControl::Bitrate { bits_per_second }
                }
            }),
            preset: video.preset.map(|preset| match preset {
                PassPreset::SvtAv1 { level } => command::Preset::SvtAv1 { level },
                PassPreset::Aom { cpu_used } => command::Preset::Aom { cpu_used },
                PassPreset::X265 { speed } => command::Preset::X265 {
                    speed: x265_speed(speed),
                },
                PassPreset::Nvenc { level } => command::Preset::Nvenc { level },
            }),
            tune: None,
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
            trim_us: None,
            key_frames_us: Vec::new(),
            cuts_us: Vec::new(),
            first_segment: 0,
        }),
        tracks: pass
            .tracks
            .iter()
            .map(|track| match track {
                PlannedTrack::Copy { stream, subtitle } => command::SideTrack::Copy {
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
                    default: command::DefaultFlag::Keep,
                },
                PlannedTrack::Opus {
                    stream,
                    channels,
                    bits_per_second,
                    added,
                } => command::SideTrack::Opus {
                    stream: *stream,
                    stream_id: pass.stream_ids.get(stream).copied(),
                    channels: *channels,
                    bits_per_second: *bits_per_second,
                    resume: None,
                    trim_samples: None,
                    preroll_packets: 0,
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
                        command::DefaultFlag::Keep
                    },
                },
            })
            .collect(),
        attachments: pass.attachments,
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

fn pass_encoder(value: PlannedEncoder) -> command::VideoEncoder {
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
mod tests {
    use scryer_application::transcoding::jobs::plan::{PassVideo, PlannedColour, PlannedHdr};

    use super::*;

    fn pass(encoder: PlannedEncoder) -> TranscodePass {
        TranscodePass {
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
            }),
            tracks: vec![
                PlannedTrack::copy(2),
                PlannedTrack::Opus {
                    stream: 1,
                    channels: 6,
                    bits_per_second: 256_000,
                    added: false,
                },
            ],
            attachments: true,
            stream_ids: Default::default(),
        }
    }

    #[test]
    fn every_planned_encoder_is_an_av1_or_hevc_encoder_the_worker_knows() {
        for encoder in PlannedEncoder::ALL {
            let mapped = pass_encoder(encoder);
            assert_eq!(mapped.is_software(), encoder.is_software(), "{encoder:?}");
            let codec = mapped.codec().expect("a known encoder has a codec");
            let expected = match encoder.format() {
                scryer_application::transcode_profiles::TranscodeVideoFormat::Av1 => {
                    command::Codec::Av1
                }
                _ => command::Codec::Hevc,
            };
            assert_eq!(codec, expected, "{encoder:?}");
        }
    }

    #[test]
    fn a_planned_pass_becomes_a_spec_the_worker_accepts() {
        let spec = pass_spec(&pass(PlannedEncoder::SvtAv1));
        spec.validate().expect("the spec is valid");
        assert_eq!(spec.source.format, command::SourceFormat::Mov);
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

    /// The core decides which worker reads a pass from its own list of the
    /// fields the pass sets; it must be the list the worker's spec names.
    #[test]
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
        for pass in passes {
            let mut planned = pass.fields_used();
            let mut named = pass_spec(&pass).fields_used();
            planned.sort_unstable();
            named.sort_unstable();
            assert_eq!(planned, named, "{pass:?}");
        }
    }

    /// A pass that sets every field the core plans: stream ids, an MPEG-TS
    /// probe, an added stereo track and a converted subtitle.
    fn full_pass() -> TranscodePass {
        use scryer_application::transcoding::jobs::plan::PlannedSubtitle;
        let mut pass = pass(PlannedEncoder::SvtAv1);
        pass.source_format = PlannedSourceFormat::Mpegts;
        pass.tracks = vec![
            PlannedTrack::Copy {
                stream: 2,
                subtitle: Some(PlannedSubtitle {
                    codec: "mov_text".into(),
                    action: PlannedSubtitleAction::Srt,
                }),
            },
            PlannedTrack::Opus {
                stream: 1,
                channels: 2,
                bits_per_second: 128_000,
                added: true,
            },
        ];
        pass.stream_ids = [(0, 256), (1, 257), (2, 258)].into_iter().collect();
        pass
    }

    #[test]
    fn a_full_pass_names_ids_probe_subtitle_and_an_untitled_added_track() {
        let spec = pass_spec(&full_pass());
        spec.validate().expect("the spec is valid");
        assert!(spec.source.probe.is_some());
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
}
