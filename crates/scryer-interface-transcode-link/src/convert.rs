//! The link's wire types as the worker use cases take them.

use chrono::{DateTime, Utc};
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
