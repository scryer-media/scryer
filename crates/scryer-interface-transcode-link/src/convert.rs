//! The link's wire types as the worker use cases take them.

use chrono::{DateTime, Utc};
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
    FfmpegRelease, FfmpegSource, ParkedJobReport, PassFields, WorkerCheckIn, WorkerLiveStatus,
    WorkerMetricBucket, WorkerMetricKind, WorkerMetricSample, WorkerMetricsSnapshot,
};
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
            source: ffmpeg_source(value.ffmpeg.source),
            encoders: value.ffmpeg.encoders.clone(),
            fork_level: value.ffmpeg.fork.map(|level| level.0),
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
        pass_fields: PassFields::named(&value.pass_fields),
        proven_depths: proven_depths(&value.hardware.encoder_depths),
        proven_quality: proven_quality(&value.hardware.encoder_depths),
    }
}

/// The hardware encoders whose constant-quality probe encoded; for one
/// probed on several devices, only one that did so on every device, since
/// the job does not choose the device.
fn proven_quality(probed: &[checkin::EncoderDepths]) -> Vec<String> {
    let mut proven: Vec<String> = Vec::new();
    for entry in probed {
        let every = probed
            .iter()
            .filter(|other| other.encoder == entry.encoder)
            .all(|other| other.constant_quality);
        if every && !proven.contains(&entry.encoder) {
            proven.push(entry.encoder.clone());
        }
    }
    proven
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
        scratch_kept_bytes: status.scratch.kept_bytes,
        scratch_write_test: match status.scratch.write_test {
            None => ScratchWriteTest::NotRun,
            Some(test) if test.failure.is_some() => ScratchWriteTest::Failed,
            Some(_) => ScratchWriteTest::Passed,
        },
        health_problems: status
            .health
            .iter()
            .map(|problem| problem.code.clone())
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

/// A pass as the worker runs it; the application crate owns the conversion,
/// which an SSH host's run uses too.
pub use scryer_application::transcoding::jobs::pass_spec::pass_spec;

/// The pass of a disc read's run: its readers in order and its stream
/// files, or the chosen titles alone, in the order their uploads are
/// numbered.
pub fn disc_read_spec(
    start: &scryer_application::transcoding::jobs::OpticalReadStart,
) -> scryer_transcode_command::PassSpec {
    use scryer_application::optical::OpticalReaderKind;
    use scryer_transcode_command::{DiscFile, DiscRead, PassKind, PassSpec, ReaderKind, TitleRead};
    let titles = !start.titles.is_empty();
    let ranges = start.ranges.as_ref();
    PassSpec {
        kind: match ranges {
            Some(_) => PassKind::DiscRangeRead,
            None if titles => PassKind::DiscTitleRead,
            None => PassKind::DiscRead,
        },
        source: None,
        video: None,
        tracks: vec![],
        attachments: false,
        covers: false,
        threads: None,
        audio_arguments: vec![],
        length_us: None,
        compare: None,
        disc_read: (!titles && ranges.is_none()).then(|| DiscRead {
            readers: start
                .readers
                .iter()
                .map(|reader| match reader {
                    OpticalReaderKind::DvdCss => ReaderKind::DvdCss,
                    OpticalReaderKind::FreeMkv => ReaderKind::FreeMkv,
                    OpticalReaderKind::MakeMkv => ReaderKind::MakeMkv,
                })
                .collect(),
            files: start
                .files
                .iter()
                .map(|file| DiscFile {
                    path: file.path.clone(),
                    length: file.length,
                })
                .collect(),
        }),
        stills: None,
        preview_clip: None,
        menu_text: None,
        title_read: titles.then(|| TitleRead {
            titles: start.titles.clone(),
        }),
        range_read: ranges.map(|ranges| ranges.request()),
    }
}

/// How the read of a stretch of a clip ended, `None` when its reader vouched
/// for it.
pub(crate) fn range_reason(
    outcome: &scryer_transcode_link::clip_ranges::RangeOutcome,
) -> Option<scryer_application::optical::OpticalTitleReason> {
    use scryer_application::optical::OpticalTitleReason as Reason;
    use scryer_transcode_link::clip_ranges::RangeOutcome;
    Some(match outcome {
        RangeOutcome::VouchedByReader => return None,
        RangeOutcome::DriveReadError => Reason::ReadError,
        RangeOutcome::UnitNotDecrypted => Reason::NotDecrypted,
        RangeOutcome::SyncLost => Reason::SyncLost,
        RangeOutcome::LibraryEnded => Reason::LibraryEnded,
        RangeOutcome::LibraryMissing => Reason::LibraryMissing,
        RangeOutcome::LibraryNotLoaded => Reason::LibraryNotLoaded,
        RangeOutcome::DiscNotOpened => Reason::DiscNotOpened,
        RangeOutcome::DiscChanged => Reason::DiscChanged,
        RangeOutcome::NoRegistration => Reason::NoRegistration,
        RangeOutcome::NotOnDisc => Reason::NotOnDisc,
        RangeOutcome::Stopped => Reason::Stopped,
        RangeOutcome::TimedOut => Reason::TimedOut,
        RangeOutcome::NoRoom => Reason::NoRoom,
        RangeOutcome::NotWritten => Reason::NotWritten,
        RangeOutcome::HelperFailed => Reason::HelperFailed,
        RangeOutcome::NotReached => Reason::NotRead,
        RangeOutcome::Unknown(_) => Reason::Failed,
    })
}

/// How each title of a read of clip stretches ended: done only when the
/// reader vouched for every stretch it plays, and otherwise by the first of
/// them it did not vouch for.
pub(crate) fn range_titles(
    ranges: &scryer_application::transcoding::jobs::OpticalRangesRead,
    results: &[scryer_transcode_link::clip_ranges::RangeResult],
) -> Vec<scryer_application::optical::OpticalTitleRead> {
    use scryer_application::optical::{OpticalTitleRead, OpticalTitleReason};
    let vouched = scryer_transcode_link::clip_ranges::vouched(&ranges.request(), results);
    let is_vouched = |file: &u32| {
        usize::try_from(*file)
            .ok()
            .and_then(|file| vouched.get(file))
            .copied()
            .unwrap_or(false)
    };
    let outcomes: std::collections::HashMap<u32, _> = results
        .iter()
        .map(|result| (result.index, &result.outcome))
        .collect();
    ranges
        .titles
        .iter()
        .map(|title| {
            let failed = title.files.iter().find(|file| !is_vouched(file));
            let reason = match failed {
                // A title of no stretch has nothing that was read.
                None => title
                    .files
                    .is_empty()
                    .then_some(OpticalTitleReason::NotRead),
                // One said to be vouched for that is not of its stretch
                // vouches for nothing.
                Some(file) => Some(
                    outcomes
                        .get(file)
                        .map_or(OpticalTitleReason::NotRead, |outcome| {
                            range_reason(outcome).unwrap_or(OpticalTitleReason::Failed)
                        }),
                ),
            };
            OpticalTitleRead {
                disc_title_id: title.disc_title_id.clone(),
                reason,
            }
        })
        .collect()
}

/// The language the menu a disc read brings is wanted in. A read of clip
/// stretches brings none.
pub fn menu_language(
    start: &scryer_application::transcoding::jobs::OpticalReadStart,
) -> Option<scryer_transcode_link::menu_pages::DiscLanguage> {
    start
        .menu_language
        .filter(|_| start.ranges.is_none())
        .and_then(scryer_transcode_link::menu_pages::DiscLanguage::new)
}

/// How a title of a title read ended, `None` when its file arrived.
pub(crate) fn title_reason(
    result: &scryer_transcode_link::titles::TitleResult,
) -> Option<scryer_application::optical::OpticalTitleReason> {
    use scryer_application::optical::OpticalTitleReason as Reason;
    use scryer_transcode_link::titles::TitleOutcome;
    Some(match result.outcome {
        TitleOutcome::Done => return None,
        TitleOutcome::NotMapped => result.unmapped.map_or(
            Reason::NotMapped,
            scryer_application::optical::unmapped_reason,
        ),
        TitleOutcome::TooLarge => Reason::TooLarge,
        TitleOutcome::ReadError => Reason::ReadError,
        TitleOutcome::HashMismatch => Reason::HashMismatch,
        TitleOutcome::Failed | TitleOutcome::Unknown => Reason::Failed,
        TitleOutcome::Skipped => Reason::Skipped,
    })
}

/// Where a worker's ffmpeg came from, as the application names it.
pub(crate) fn ffmpeg_source(source: checkin::FfmpegSource) -> FfmpegSource {
    match source {
        checkin::FfmpegSource::Bundled => FfmpegSource::Bundled,
        checkin::FfmpegSource::Operator => FfmpegSource::Operator,
        checkin::FfmpegSource::Path => FfmpegSource::Path,
        checkin::FfmpegSource::Jellyfin => FfmpegSource::Jellyfin,
        checkin::FfmpegSource::Unknown => FfmpegSource::Unknown,
    }
}

/// Why a worker did not eject a disc, `None` when it gave no reason, as
/// Scryer keeps it. A code this build does not know is an eject
/// that failed for no named reason.
pub(crate) fn eject_code(
    reason: Option<&scryer_transcode_link::messages::EjectReason>,
) -> scryer_application::optical::OpticalEjectCode {
    use scryer_application::optical::OpticalEjectCode as Code;
    use scryer_transcode_link::messages::{EjectReason, EjectRefusal};
    let refusal = match reason {
        Some(EjectReason::Refused(refusal)) => Some(*refusal),
        Some(EjectReason::Unknown(_)) | None => None,
    };
    match refusal {
        Some(EjectRefusal::Disabled) => Code::Disabled,
        Some(EjectRefusal::DriveNotFound) => Code::DriveNotFound,
        Some(EjectRefusal::DriveBusy) => Code::DriveBusy,
        Some(EjectRefusal::DrivePermissionDenied) => Code::DrivePermissionDenied,
        Some(EjectRefusal::DiscChanged) => Code::DiscChanged,
        Some(EjectRefusal::DiscRemoved) => Code::DiscRemoved,
        Some(EjectRefusal::DiscUnreadable) => Code::DiscUnreadable,
        None => Code::Failed,
    }
}

#[cfg(test)]
mod eject_tests {
    use scryer_application::optical::OpticalEjectCode;
    use scryer_transcode_link::messages::{EjectReason, EjectRefusal};

    /// Every refusal the worker sends keeps its wire code; one this build
    /// does not know, or none, is a plain failure.
    #[test]
    fn a_workers_eject_refusal_keeps_its_code() {
        for refusal in EjectRefusal::ALL {
            let kept = super::eject_code(Some(&EjectReason::Refused(*refusal)));
            assert_eq!(kept.as_str(), refusal.code());
            assert_eq!(OpticalEjectCode::parse(kept.as_str()), Some(kept));
        }
        for unknown in [None, Some(EjectReason::Unknown("OPTICAL_LATER".into()))] {
            assert_eq!(
                super::eject_code(unknown.as_ref()),
                OpticalEjectCode::Failed
            );
        }
    }
}

/// What a worker's count of bytes read from a disc is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DiscProgress {
    /// The reader of a disc read.
    Reader(scryer_application::optical::OpticalReaderProgress),
    /// The disc's menu, which no reader reads.
    Menu(scryer_application::optical::early_menu::MenuFetchProgress),
}

/// How far a protected menu's read has come, by what a worker said of the
/// job; `None` when it said it does something else.
pub(crate) fn menu_progress(
    said: Option<DiscProgress>,
) -> Option<scryer_application::optical::early_menu::MenuFetchProgress> {
    match said {
        Some(DiscProgress::Menu(progress)) => Some(progress),
        Some(DiscProgress::Reader(_)) | None => None,
    }
}

/// A worker's reader as Scryer names it; `None` for one this Scryer does not
/// know.
pub(crate) fn reader_kind(
    reader: scryer_transcode_command::ReaderKind,
) -> Option<scryer_application::optical::OpticalReaderKind> {
    use scryer_application::optical::OpticalReaderKind;
    use scryer_transcode_command::ReaderKind;
    match reader {
        ReaderKind::DvdCss => Some(OpticalReaderKind::DvdCss),
        ReaderKind::FreeMkv => Some(OpticalReaderKind::FreeMkv),
        ReaderKind::MakeMkv => Some(OpticalReaderKind::MakeMkv),
        ReaderKind::Unknown => None,
    }
}

/// What a worker says it has read of a disc, or checked of what `reader`
/// read, as Scryer keeps it. A phase or reader this Scryer does not know is
/// as if it had said none.
pub(crate) fn disc_progress(
    read_bytes: u64,
    total_bytes: u64,
    phase: Option<scryer_transcode_link::messages::ReaderPhase>,
    reader: Option<scryer_transcode_command::ReaderKind>,
) -> DiscProgress {
    use scryer_application::optical::early_menu::{MenuFetchPhase, MenuFetchProgress};
    use scryer_application::optical::{OpticalReaderPhase, OpticalReaderProgress};
    use scryer_transcode_link::messages::ReaderPhase;
    let phase = match phase {
        Some(ReaderPhase::Reading) => Some(OpticalReaderPhase::Reading),
        Some(ReaderPhase::Finished) => Some(OpticalReaderPhase::Finished),
        Some(ReaderPhase::Checking) => Some(OpticalReaderPhase::Checking),
        Some(ReaderPhase::MenuImage) => {
            return DiscProgress::Menu(MenuFetchProgress::new(
                MenuFetchPhase::ReadingProtectedMenu,
                read_bytes,
                total_bytes,
            ));
        }
        Some(ReaderPhase::Unknown) | None => None,
    };
    DiscProgress::Reader(
        OpticalReaderProgress::new(read_bytes, total_bytes, phase).by(reader.and_then(reader_kind)),
    )
}

#[cfg(test)]
mod tests {
    use scryer_transcode_link::checkin::{EncoderDepths, ProbeFailure};
    use scryer_transcode_link::messages::HwFamily;

    fn probed(encoder: &str, device: &str, constant_quality: bool) -> EncoderDepths {
        EncoderDepths {
            encoder: encoder.into(),
            family: HwFamily::of_encoder(encoder).unwrap(),
            device: Some(device.into()),
            bit_depths: vec![8, 10],
            ten_bit_failure: None,
            constant_quality,
            quality_failure: (!constant_quality).then_some(ProbeFailure::ExitedNonZero),
        }
    }

    /// An encoder counts as proven in constant quality only where it encoded
    /// that way on every device it was probed on.
    #[test]
    fn constant_quality_is_proven_only_on_every_device() {
        let proven = super::proven_quality(&[
            probed("hevc_vaapi", "gpu0", true),
            probed("hevc_vaapi", "gpu1", false),
            probed("hevc_qsv", "gpu0", true),
            probed("hevc_qsv", "gpu1", true),
            probed("av1_qsv", "gpu0", false),
        ]);
        assert_eq!(proven, ["hevc_qsv"]);
        assert!(super::proven_quality(&[]).is_empty());
    }

    /// The worker's word stands beside any count of bytes; a worker that
    /// says none, or what this Scryer does not know, goes by its bytes.
    #[test]
    fn a_readers_phase_is_the_workers_word_or_else_its_bytes() {
        use super::{DiscProgress, disc_progress};
        use scryer_application::optical::OpticalReaderPhase;
        use scryer_transcode_link::messages::ReaderPhase;
        for (read, said, kept) in [
            (
                97,
                Some(ReaderPhase::Finished),
                OpticalReaderPhase::Finished,
            ),
            (100, Some(ReaderPhase::Reading), OpticalReaderPhase::Reading),
            (0, Some(ReaderPhase::Reading), OpticalReaderPhase::Preparing),
            (0, None, OpticalReaderPhase::Preparing),
            (97, None, OpticalReaderPhase::Reading),
            (100, None, OpticalReaderPhase::Finished),
            (97, Some(ReaderPhase::Unknown), OpticalReaderPhase::Reading),
            (
                100,
                Some(ReaderPhase::Unknown),
                OpticalReaderPhase::Finished,
            ),
            (0, Some(ReaderPhase::Checking), OpticalReaderPhase::Checking),
            (
                100,
                Some(ReaderPhase::Checking),
                OpticalReaderPhase::Checking,
            ),
        ] {
            let DiscProgress::Reader(progress) = disc_progress(read, 100, said, None) else {
                panic!("{read} {said:?}");
            };
            assert_eq!(progress.phase, kept, "{read} {said:?}");
        }
    }

    /// A reader is named as its worker names it; one this Scryer does not
    /// know is not named.
    #[test]
    fn a_readers_progress_names_the_reader_its_worker_named() {
        use super::{DiscProgress, disc_progress};
        use scryer_application::optical::OpticalReaderKind;
        use scryer_transcode_command::ReaderKind;
        use scryer_transcode_link::messages::ReaderPhase;
        for phase in [ReaderPhase::Reading, ReaderPhase::Checking] {
            for (said, kept) in [
                (Some(ReaderKind::DvdCss), Some(OpticalReaderKind::DvdCss)),
                (Some(ReaderKind::FreeMkv), Some(OpticalReaderKind::FreeMkv)),
                (Some(ReaderKind::MakeMkv), Some(OpticalReaderKind::MakeMkv)),
                (Some(ReaderKind::Unknown), None),
                (None, None),
            ] {
                let DiscProgress::Reader(progress) = disc_progress(40, 100, Some(phase), said)
                else {
                    panic!("{phase:?} {said:?}");
                };
                assert_eq!(progress.reader, kept, "{phase:?} {said:?}");
            }
        }
    }

    /// The bytes of a protected menu are never those of a read's reader.
    #[test]
    fn a_protected_menus_bytes_are_told_apart_from_a_readers() {
        use super::{DiscProgress, disc_progress, menu_progress};
        use scryer_application::optical::early_menu::{MenuFetchPhase, MenuFetchProgress};
        use scryer_transcode_link::messages::ReaderPhase;
        for (read, kept) in [(0, 0), (40, 40), (130, 100)] {
            let said = disc_progress(read, 100, Some(ReaderPhase::MenuImage), None);
            let progress = MenuFetchProgress {
                phase: MenuFetchPhase::ReadingProtectedMenu,
                read_bytes: kept,
                total_bytes: 100,
            };
            assert_eq!(said, DiscProgress::Menu(progress));
            assert_eq!(menu_progress(Some(said)), Some(progress));
        }
        // Drawing has no count of bytes, and a reader's is not the menu's.
        assert_eq!(menu_progress(None), None);
        let reader = disc_progress(40, 100, Some(ReaderPhase::Reading), None);
        assert_eq!(menu_progress(Some(reader)), None);
    }
}
