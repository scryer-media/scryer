//! The link's wire types as the worker use cases take them.

use chrono::{DateTime, Utc};
use scryer_application::transcoding::jobs::TranscodePass;
use scryer_application::transcoding::jobs::plan::{
    PassPreset, PassRate, PlannedEncoder, PlannedMatrix, PlannedPrimaries, PlannedRange,
    PlannedSourceFormat, PlannedTrack, PlannedTransfer, X265Preset,
};
use scryer_application::transcoding::worker_logs::{
    WorkerLogBatch, WorkerLogLevel, WorkerLogOrigin, WorkerLogRecord,
};
use scryer_application::transcoding::workers::capabilities::{
    WorkerCapabilities, WorkerCodec, WorkerFfmpegBuild, WorkerFfmpegCapabilities,
    WorkerFfmpegLicence, WorkerFfmpegListing, WorkerGpuDevice, WorkerGpuVendor,
    WorkerHardwareFamily, WorkerHardwareProbe, WorkerLibVersion, WorkerLibraryVersion,
    WorkerMediaKind, WorkerProbeFailure, WorkerProbeKind, WorkerVideoEncoder,
    WorkerVideoEncoderDetail,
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
    self, CheckIn, CodecEntry, GpuVendor, LibVersion, Licence, Listing, MediaKind, ProbeFailure,
    ProbeKind, RuntimeKind, Status,
};
use scryer_transcode_link::log::{Admitted, Level, Source};
use scryer_transcode_link::messages::HwFamily;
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
    }
}

/// What the worker's ffmpeg and hardware can do, from its check-in.
pub fn capabilities(value: &CheckIn) -> WorkerCapabilities {
    let caps = &value.ffmpeg.capabilities;
    WorkerCapabilities {
        ffmpeg: WorkerFfmpegCapabilities {
            decoders: caps.decoders.iter().map(codec).collect(),
            encoders: caps.encoders.iter().map(codec).collect(),
            video_encoders: caps
                .video_encoders
                .iter()
                .map(|detail| WorkerVideoEncoderDetail {
                    name: detail.name.clone(),
                    encoder: video_encoder(detail.encoder),
                    hardware: detail.hardware,
                    hardware_devices: detail.hardware_devices.clone(),
                    pixel_formats: detail.pixel_formats.clone(),
                    bit_depths: detail.bit_depths.clone(),
                    profiles: detail.profiles.clone(),
                })
                .collect(),
            demuxers: caps.demuxers.clone(),
            muxers: caps.muxers.clone(),
            filters: caps.filters.clone(),
            bitstream_filters: caps.bitstream_filters.clone(),
            input_protocols: caps.input_protocols.clone(),
            output_protocols: caps.output_protocols.clone(),
            build: WorkerFfmpegBuild {
                configuration: caps.build.configuration.clone(),
                libraries: caps
                    .build
                    .libraries
                    .iter()
                    .map(|library| WorkerLibraryVersion {
                        name: library.name.clone(),
                        built: library.built.map(lib_version),
                        linked: library.linked.map(lib_version),
                    })
                    .collect(),
                licence: match caps.build.licence {
                    Licence::Lgpl21OrLater => WorkerFfmpegLicence::Lgpl21OrLater,
                    Licence::Lgpl3OrLater => WorkerFfmpegLicence::Lgpl3OrLater,
                    Licence::Gpl2OrLater => WorkerFfmpegLicence::Gpl2OrLater,
                    Licence::Gpl3OrLater => WorkerFfmpegLicence::Gpl3OrLater,
                    Licence::Nonfree => WorkerFfmpegLicence::Nonfree,
                    Licence::Unknown => WorkerFfmpegLicence::Unknown,
                },
                compiler: caps.build.compiler.clone(),
            },
            unavailable: caps
                .unavailable
                .iter()
                .map(|listing| match listing {
                    Listing::Decoders => WorkerFfmpegListing::Decoders,
                    Listing::Encoders => WorkerFfmpegListing::Encoders,
                    Listing::EncoderHelp => WorkerFfmpegListing::EncoderHelp,
                    Listing::Hwaccels => WorkerFfmpegListing::Hwaccels,
                    Listing::Demuxers => WorkerFfmpegListing::Demuxers,
                    Listing::Muxers => WorkerFfmpegListing::Muxers,
                    Listing::Filters => WorkerFfmpegListing::Filters,
                    Listing::BitstreamFilters => WorkerFfmpegListing::BitstreamFilters,
                    Listing::Protocols => WorkerFfmpegListing::Protocols,
                    Listing::BuildConf => WorkerFfmpegListing::BuildConf,
                    Listing::Unknown => WorkerFfmpegListing::Unknown,
                })
                .collect(),
        },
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

fn codec(entry: &CodecEntry) -> WorkerCodec {
    WorkerCodec {
        name: entry.name.clone(),
        kind: match entry.kind {
            MediaKind::Video => WorkerMediaKind::Video,
            MediaKind::Audio => WorkerMediaKind::Audio,
            MediaKind::Subtitle => WorkerMediaKind::Subtitle,
            MediaKind::Data => WorkerMediaKind::Data,
            MediaKind::Attachment => WorkerMediaKind::Attachment,
            MediaKind::Unknown => WorkerMediaKind::Unknown,
        },
        frame_threads: entry.frame_threads,
        slice_threads: entry.slice_threads,
        experimental: entry.experimental,
        hardware: entry.hardware,
        family: entry.family.map(family),
        codec: entry.codec.clone(),
        description: entry.description.clone(),
    }
}

fn family(value: HwFamily) -> WorkerHardwareFamily {
    match value {
        HwFamily::Vaapi => WorkerHardwareFamily::Vaapi,
        HwFamily::Qsv => WorkerHardwareFamily::Qsv,
        HwFamily::Nvenc => WorkerHardwareFamily::Nvenc,
        HwFamily::Videotoolbox => WorkerHardwareFamily::Videotoolbox,
        HwFamily::Vulkan => WorkerHardwareFamily::Vulkan,
        HwFamily::Amf => WorkerHardwareFamily::Amf,
        HwFamily::Unknown => WorkerHardwareFamily::Unknown,
    }
}

fn video_encoder(value: scryer_transcode_command::VideoEncoder) -> WorkerVideoEncoder {
    use scryer_transcode_command::VideoEncoder as E;
    match value {
        E::SvtAv1 => WorkerVideoEncoder::SvtAv1,
        E::Aom => WorkerVideoEncoder::Aom,
        E::X265 => WorkerVideoEncoder::X265,
        E::Av1Vaapi => WorkerVideoEncoder::Av1Vaapi,
        E::HevcVaapi => WorkerVideoEncoder::HevcVaapi,
        E::Av1Qsv => WorkerVideoEncoder::Av1Qsv,
        E::HevcQsv => WorkerVideoEncoder::HevcQsv,
        E::Av1Nvenc => WorkerVideoEncoder::Av1Nvenc,
        E::HevcNvenc => WorkerVideoEncoder::HevcNvenc,
        E::HevcVideotoolbox => WorkerVideoEncoder::HevcVideotoolbox,
        E::Av1Vulkan => WorkerVideoEncoder::Av1Vulkan,
        E::HevcVulkan => WorkerVideoEncoder::HevcVulkan,
        E::Av1Amf => WorkerVideoEncoder::Av1Amf,
        E::HevcAmf => WorkerVideoEncoder::HevcAmf,
        E::Unknown => WorkerVideoEncoder::Unknown,
    }
}

fn lib_version(value: LibVersion) -> WorkerLibVersion {
    WorkerLibVersion {
        major: value.major,
        minor: value.minor,
        micro: value.micro,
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

/// A pass as the worker runs it: always Matroska out, the video encoded
/// with an AV1 or HEVC encoder or copied as a side track, decoded in
/// software, read from the start of the source.
pub fn pass_spec(pass: &TranscodePass) -> command::PassSpec {
    command::PassSpec {
        source: command::Source {
            format: source_format(pass.source_format),
            seek_cs: 0,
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
            trim_us: None,
            key_frames_us: Vec::new(),
            cuts_us: Vec::new(),
            first_segment: 0,
        }),
        tracks: pass
            .tracks
            .iter()
            .map(|track| match *track {
                PlannedTrack::Copy { stream } => command::SideTrack::Copy {
                    stream,
                    drop_before: None,
                },
                PlannedTrack::Opus {
                    stream,
                    channels,
                    bits_per_second,
                } => command::SideTrack::Opus {
                    stream,
                    channels,
                    bits_per_second,
                    resume: None,
                    trim_samples: None,
                    preroll_packets: 0,
                },
            })
            .collect(),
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
            }),
            tracks: vec![
                PlannedTrack::Copy { stream: 2 },
                PlannedTrack::Opus {
                    stream: 1,
                    channels: 6,
                    bits_per_second: 256_000,
                },
            ],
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
                    drop_before: None
                },
                command::SideTrack::Opus {
                    stream: 1,
                    channels: 6,
                    bits_per_second: 256_000,
                    resume: None,
                    trim_samples: None,
                    preroll_packets: 0,
                },
            ]
        );
    }
}
