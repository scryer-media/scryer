//! What a transcode was made with: the profile as it was queued, the choices
//! Scryer made on its own, the encoder's input and the tools that ran it.
//!
//! A job's record is written when each run starts, and a placed file keeps a
//! copy beside its source row. Every choice is a code or a typed value; the
//! encoder's arguments carry fixed placeholders where a path, host or
//! device would be, never the real one. Nothing here probes a file or a
//! host: the record is built from the plan, the pass and the facts the
//! executor already reported.

use serde::{Deserialize, Serialize};

use crate::transcode_profiles::{
    TranscodeAudio, TranscodeEncoder, TranscodeLevel, TranscodeProfile, TranscodeVideo,
};
use crate::transcoding::content::ContentClassification;
use crate::transcoding::jobs::notice::PlanNotice;
use crate::transcoding::jobs::plan::{
    PassPreset, PassRate, PlannedBitDepth, PlannedEncoder, PlannedQuality, PlannedTransfer,
    TranscodePass, TranscodePlan,
};
use crate::transcoding::local_ffmpeg::release::ForkVersion;
use crate::transcoding::ssh_hosts::run::{ListedNames, pass_context};
use crate::transcoding::tuning::TuningChange;
use crate::transcoding::workers::{FfmpegRelease, FfmpegSource, WorkerCapabilities, WorkerCheckIn};

/// The profile a job was planned from, as it stood when the job was queued.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileSnapshot {
    pub profile_id: String,
    pub name: String,
    pub level: TranscodeLevel,
    pub encoder: TranscodeEncoder,
    pub video: Option<TranscodeVideo>,
    pub audio: Option<TranscodeAudio>,
    pub revision: i64,
}

impl ProfileSnapshot {
    pub fn of(profile: &TranscodeProfile) -> Self {
        Self {
            profile_id: profile.id.clone(),
            name: profile.name.clone(),
            level: profile.level,
            encoder: profile.encoder,
            video: profile.video.clone(),
            audio: profile.audio.clone(),
            revision: profile.revision,
        }
    }
}

/// Where a pass's speed preset came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresetSource {
    /// The Expert profile named it.
    Profile,
    /// The encoder's default for the profile's effort.
    EffortDefault,
}

/// What became of the source's HDR in the pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HdrOutcome {
    /// The source is not HDR.
    Sdr,
    /// The HDR picture and the metadata the source carries are written.
    Kept,
    /// The HDR picture is kept, but the chosen encoder does not write the
    /// source's mastering metadata.
    KeptWithoutMetadata,
}

/// The choices Scryer made that the profile did not spell out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordChoices {
    /// The encoder chosen for the run; `None` before a run starts or when
    /// the video is copied.
    pub encoder: Option<PlannedEncoder>,
    /// The quality the profile asked for.
    pub quality: Option<PlannedQuality>,
    /// That quality in the chosen encoder's own rate control.
    pub rate: Option<PassRate>,
    pub preset: Option<PassPreset>,
    pub preset_source: Option<PresetSource>,
    pub hdr: Option<HdrOutcome>,
    /// The depth the encode writes.
    pub bit_depth: Option<PlannedBitDepth>,
    /// The source's depth, when the analysis read it.
    pub source_bit_depth: Option<u8>,
    /// What the output will not carry from the source.
    pub notices: Vec<PlanNotice>,
    /// The title's content type and why, read when the job was queued.
    #[serde(default)]
    pub content: Option<ContentClassification>,
    /// The settings the tuning table changed for the content type.
    #[serde(default)]
    pub tuning: Vec<TuningChange>,
    /// Why the table changed nothing, when it changed nothing.
    #[serde(default)]
    pub tuning_none: Option<String>,
    /// The table's settings left out because the executor does not read
    /// them.
    #[serde(default)]
    pub tuning_skipped: Vec<String>,
}

/// Where the recorded encoder arguments come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArgumentsOrigin {
    /// Scryer built them and ran ffmpeg with them: its own ffmpeg or an SSH
    /// host.
    RunByScryer,
    /// The worker builds its own command; these are what Scryer's pinned
    /// command builder makes of the same pass for that worker.
    BuiltByScryer,
    /// The worker reported the arguments it ran.
    ReportedByWorker,
}

/// What the encoder was given.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncoderInput {
    pub origin: ArgumentsOrigin,
    /// The pass the executor was sent.
    pub pass: TranscodePass,
    /// ffmpeg's arguments, the program name left out, with the source as
    /// `<source>` and devices by their ids. `None` until a run Scryer drives
    /// has built them, or when no command could be built.
    pub arguments: Option<Vec<String>>,
    /// The command builder's code when it refused the pass.
    pub refused: Option<String>,
    /// The worker left out or shortened arguments past the link's bounds.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
}

/// Which kind of executor ran the pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordExecutor {
    /// Scryer's own managed ffmpeg.
    ScryerFfmpeg,
    SshHost,
    RemoteWorker,
}

impl RecordExecutor {
    /// The kind of the executor the dispatcher knows by `executor_id`.
    pub fn of(executor_id: &str) -> Self {
        if crate::transcoding::local_ffmpeg::is_local(executor_id) {
            Self::ScryerFfmpeg
        } else if crate::transcoding::ssh_hosts::dispatch::host_of(executor_id).is_some() {
            Self::SshHost
        } else {
            Self::RemoteWorker
        }
    }
}

/// Which ffmpeg build ran the pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FfmpegDistribution {
    /// The scryer-ffmpeg release Scryer installed and manages.
    ScryerManaged,
    /// A scryer-ffmpeg build on a worker or host.
    ScryerFork,
    /// The ffmpeg shipped in the worker's container.
    Bundled,
    /// A binary the operator named.
    Operator,
    /// Found on the executor's search path.
    Path,
    Jellyfin,
    Unknown,
}

/// The tools that ran the pass, as the executor reported them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolIdentity {
    pub executor: RecordExecutor,
    /// ffmpeg's name for the video encoder library, as `libsvtav1`.
    pub encoder_library: Option<String>,
    /// ffmpeg's version line as the executor reported it.
    pub ffmpeg_version: Option<String>,
    pub ffmpeg_release: Option<FfmpegRelease>,
    pub distribution: FfmpegDistribution,
    /// The scryer-ffmpeg release tag, as `n9.1-scryer.3`, when the version
    /// line names one.
    pub fork_release_tag: Option<String>,
    /// The fix level of a scryer-ffmpeg build.
    pub fork_level: Option<u32>,
}

impl ToolIdentity {
    /// The tools of a run on `executor`, from its check-in.
    pub fn of(
        executor: RecordExecutor,
        encoder: Option<PlannedEncoder>,
        check_in: Option<&WorkerCheckIn>,
    ) -> Self {
        let ffmpeg = check_in.map(|check_in| &check_in.ffmpeg);
        let version = ffmpeg.and_then(|ffmpeg| ffmpeg.version.clone());
        let fork_level = ffmpeg.and_then(|ffmpeg| ffmpeg.fork_level);
        let distribution = if executor == RecordExecutor::ScryerFfmpeg {
            FfmpegDistribution::ScryerManaged
        } else if fork_level.is_some() {
            FfmpegDistribution::ScryerFork
        } else {
            match ffmpeg.map(|ffmpeg| ffmpeg.source) {
                Some(FfmpegSource::Bundled) => FfmpegDistribution::Bundled,
                Some(FfmpegSource::Operator) => FfmpegDistribution::Operator,
                Some(FfmpegSource::Path) => FfmpegDistribution::Path,
                Some(FfmpegSource::Jellyfin) => FfmpegDistribution::Jellyfin,
                Some(FfmpegSource::Unknown) | None => FfmpegDistribution::Unknown,
            }
        };
        Self {
            executor,
            encoder_library: encoder.map(|encoder| encoder.ffmpeg_name().to_string()),
            fork_release_tag: version.as_deref().and_then(fork_release_tag),
            ffmpeg_release: ffmpeg.and_then(|ffmpeg| ffmpeg.release),
            ffmpeg_version: version,
            distribution,
            fork_level,
        }
    }
}

/// The ffmpeg a worker reported running a pass with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedFfmpeg {
    /// ffmpeg's version line.
    pub version: Option<String>,
    pub release: Option<FfmpegRelease>,
    /// The fix level of a scryer-ffmpeg build.
    pub fork_level: Option<u32>,
    pub source: FfmpegSource,
}

/// The ffmpeg command a worker reported it ran for a pass, already scrubbed
/// of its own paths and bounded by the link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedRun {
    /// The arguments after the program.
    pub arguments: Vec<String>,
    /// The worker left out or shortened arguments past the link's bounds.
    pub cut: bool,
    pub ffmpeg: ReportedFfmpeg,
}

impl ReportedRun {
    /// A report kept within the link's bounds, whatever the caller built:
    /// at most [`MAX_RAN_ARGS`](scryer_transcode_link::messages::MAX_RAN_ARGS)
    /// arguments of [`MAX_RAN_ARGV_BYTES`](scryer_transcode_link::messages::MAX_RAN_ARGV_BYTES)
    /// in all, each at most [`MAX_RAN_ARG`](scryer_transcode_link::messages::MAX_RAN_ARG).
    /// Anything over is left out and the report marked cut.
    pub fn bounded(arguments: Vec<String>, cut: bool, ffmpeg: ReportedFfmpeg) -> Self {
        use scryer_transcode_link::messages::{MAX_RAN_ARG, MAX_RAN_ARGS, MAX_RAN_ARGV_BYTES};
        let mut kept = Vec::with_capacity(arguments.len().min(MAX_RAN_ARGS));
        let mut total = 0usize;
        let mut cut = cut;
        for argument in arguments {
            if kept.len() == MAX_RAN_ARGS
                || argument.len() > MAX_RAN_ARG
                || total + argument.len() > MAX_RAN_ARGV_BYTES
            {
                cut = true;
                break;
            }
            total += argument.len();
            kept.push(argument);
        }
        Self {
            arguments: kept,
            cut,
            ffmpeg,
        }
    }
}

impl ToolIdentity {
    /// The tools a worker reported running a pass with: its own word on
    /// ffmpeg, which may differ from what it checked in with.
    pub fn reported(
        executor: RecordExecutor,
        encoder_library: Option<String>,
        ffmpeg: &ReportedFfmpeg,
    ) -> Self {
        let distribution = if ffmpeg.fork_level.is_some() {
            FfmpegDistribution::ScryerFork
        } else {
            match ffmpeg.source {
                FfmpegSource::Bundled => FfmpegDistribution::Bundled,
                FfmpegSource::Operator => FfmpegDistribution::Operator,
                FfmpegSource::Path => FfmpegDistribution::Path,
                FfmpegSource::Jellyfin => FfmpegDistribution::Jellyfin,
                FfmpegSource::Unknown => FfmpegDistribution::Unknown,
            }
        };
        Self {
            executor,
            encoder_library,
            ffmpeg_version: ffmpeg.version.clone(),
            ffmpeg_release: ffmpeg.release,
            distribution,
            fork_release_tag: ffmpeg.version.as_deref().and_then(fork_release_tag),
            fork_level: ffmpeg.fork_level,
        }
    }
}

/// The scryer-ffmpeg release tag in an ffmpeg version line, as
/// `ffmpeg version n9.1-scryer.3 Copyright …`; `None` for any other build.
pub fn fork_release_tag(version_line: &str) -> Option<String> {
    let mut words = version_line.split_whitespace();
    words.find(|word| *word == "version")?;
    let version = words.next()?;
    let version = version.strip_prefix('n').unwrap_or(version);
    ForkVersion::parse(version).map(|version| version.tag())
}

impl EncoderInput {
    /// The input of a run Scryer drives: its arguments are kept once the
    /// run has built them ([`TranscodeRecord::with_arguments`]).
    pub fn run_by_scryer(pass: &TranscodePass) -> Self {
        Self {
            origin: ArgumentsOrigin::RunByScryer,
            pass: pass.clone(),
            arguments: None,
            refused: None,
            cut: false,
        }
    }

    /// What Scryer's pinned command builder makes of `pass` for a worker,
    /// from the worker's check-in and its reported listings. The worker
    /// builds its own command; this is the same pass in Scryer's words.
    /// The worker reports no OS, so the dialect is macOS for VideoToolbox
    /// and Linux otherwise.
    pub fn built_by_scryer(
        pass: &TranscodePass,
        check_in: Option<&WorkerCheckIn>,
        capabilities: Option<&WorkerCapabilities>,
    ) -> Self {
        use scryer_transcode_command::{Dialect, ForkLevel, Input, Os};

        let mut input = Self {
            origin: ArgumentsOrigin::BuiltByScryer,
            pass: pass.clone(),
            arguments: None,
            refused: None,
            cut: false,
        };
        let ffmpeg = check_in.map(|check_in| &check_in.ffmpeg);
        let os = match pass.video.as_ref().map(|video| video.encoder) {
            Some(PlannedEncoder::HevcVideotoolbox) => Os::Macos,
            _ => Os::Linux,
        };
        let release = ffmpeg.and_then(|ffmpeg| ffmpeg.release).map(|release| {
            scryer_transcode_command::FfmpegRelease {
                major: release.major,
                minor: release.minor,
            }
        });
        let dialect = match Dialect::for_build(release, os) {
            Ok(dialect) => dialect,
            Err(refused) => {
                input.refused = Some(refused.code.to_string());
                return input;
            }
        };
        let names = ListedNames::of(capabilities);
        // Devices are shown by their ids, so each id stands for itself.
        let devices = capabilities
            .map(|caps| {
                caps.devices
                    .iter()
                    .map(|device| (device.id.clone(), device.id.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let spec = crate::transcoding::jobs::pass_spec::pass_spec(pass);
        match scryer_transcode_command::translate(
            &spec,
            &dialect,
            &pass_context(
                Input::File(SOURCE_PLACEHOLDER),
                capabilities,
                &devices,
                &names,
                ffmpeg.and_then(|ffmpeg| ffmpeg.fork_level).map(ForkLevel),
            ),
        ) {
            Ok(command) => input.arguments = Some(command.shown),
            Err(refused) => input.refused = Some(refused.code.to_string()),
        }
        input
    }
}

/// The source a built command names; the shown arguments replace it with
/// the command builder's own placeholder in any case.
const SOURCE_PLACEHOLDER: &str = "/source.mkv";

/// What a transcode was made with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeRecord {
    /// The job's run the record was written for; 0 before the first.
    pub run: u32,
    pub profile: ProfileSnapshot,
    pub choices: RecordChoices,
    /// `None` until a run starts.
    pub input: Option<EncoderInput>,
    /// `None` until a run starts.
    pub tool: Option<ToolIdentity>,
}

impl TranscodeRecord {
    /// The record of a job no run has started: the profile and what the
    /// plan decided.
    pub fn planned(plan: &TranscodePlan) -> Self {
        let video = plan.video.as_ref();
        Self {
            run: 0,
            profile: plan.profile.clone(),
            choices: RecordChoices {
                quality: video.map(|video| video.quality),
                preset: video.and_then(|video| video.preset),
                preset_source: video
                    .and_then(|video| video.preset)
                    .map(|_| PresetSource::Profile),
                bit_depth: video.map(|video| video.bit_depth),
                source_bit_depth: video.and_then(|video| video.source_bit_depth),
                notices: plan.notices.clone(),
                content: plan.content.clone(),
                ..RecordChoices::default()
            },
            input: None,
            tool: None,
        }
    }

    /// The record of `run`, which runs `pass` on `executor`.
    pub fn of_run(
        plan: &TranscodePlan,
        run: u32,
        pass: &TranscodePass,
        input: EncoderInput,
        tool: ToolIdentity,
    ) -> Self {
        let mut record = Self::planned(plan);
        record.run = run;
        if let (Some(planned), Some(video)) = (plan.video.as_ref(), pass.video.as_ref()) {
            let choices = &mut record.choices;
            choices.encoder = Some(video.encoder);
            choices.rate = Some(video.rate);
            choices.preset = video.preset;
            choices.preset_source = video.preset.map(|_| {
                if planned.preset.is_some() {
                    PresetSource::Profile
                } else {
                    PresetSource::EffortDefault
                }
            });
            choices.bit_depth = Some(video.bit_depth);
            let source_hdr = planned.hdr.is_some()
                || planned
                    .colour
                    .and_then(|colour| colour.transfer)
                    .is_some_and(|transfer| {
                        matches!(
                            transfer,
                            PlannedTransfer::Smpte2084 | PlannedTransfer::AribStdB67
                        )
                    });
            choices.hdr = Some(if !source_hdr {
                HdrOutcome::Sdr
            } else if planned.hdr.is_some() && video.hdr.is_none() {
                HdrOutcome::KeptWithoutMetadata
            } else {
                HdrOutcome::Kept
            });
            let table = crate::transcoding::tuning::for_pass(
                plan,
                video.encoder,
                crate::transcoding::jobs::plan::RunChoices::settled(plan),
            );
            choices.tuning = video.tuning.iter().copied().map(TuningChange::of).collect();
            choices.tuning_none = table.none_reason;
            choices.tuning_skipped = table.skipped;
        }
        record.input = Some(input);
        record.tool = Some(tool);
        record
    }

    /// Keep what a worker reported running for `run`: its arguments and
    /// its ffmpeg. Only the record of that run takes them; the encoder
    /// library stays the one the pass named.
    pub fn with_reported(&mut self, run: u32, reported: ReportedRun) -> bool {
        if self.run != run {
            return false;
        }
        let Some(input) = self.input.as_mut() else {
            return false;
        };
        input.arguments = Some(reported.arguments);
        input.cut = reported.cut;
        input.refused = None;
        input.origin = ArgumentsOrigin::ReportedByWorker;
        let (executor, library) = self
            .tool
            .as_ref()
            .map_or((RecordExecutor::RemoteWorker, None), |tool| {
                (tool.executor, tool.encoder_library.clone())
            });
        self.tool = Some(ToolIdentity::reported(executor, library, &reported.ffmpeg));
        true
    }

    /// Keep the arguments a run Scryer drove was started with. Only the
    /// record of that run takes them.
    pub fn with_arguments(&mut self, run: u32, arguments: Vec<String>) -> bool {
        match self.input.as_mut() {
            Some(input) if self.run == run => {
                input.arguments = Some(arguments);
                input.refused = None;
                input.cut = false;
                input.origin = ArgumentsOrigin::RunByScryer;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fork_release_tag_reads_only_scryer_builds() {
        assert_eq!(
            fork_release_tag("ffmpeg version n9.1-scryer.3 Copyright (c) 2000-2026"),
            Some("n9.1-scryer.3".to_string())
        );
        assert_eq!(
            fork_release_tag("ffmpeg version 9.1-scryer.12"),
            Some("n9.1-scryer.12".to_string())
        );
        assert_eq!(fork_release_tag("ffmpeg version 8.1.1 Copyright"), None);
        assert_eq!(fork_release_tag("ffmpeg version n9.1-10-gabc"), None);
        assert_eq!(fork_release_tag("not ffmpeg"), None);
    }

    #[test]
    fn executors_are_told_apart_by_id() {
        assert_eq!(RecordExecutor::of("local"), RecordExecutor::ScryerFfmpeg);
        assert_eq!(RecordExecutor::of("ssh:host-1"), RecordExecutor::SshHost);
        assert_eq!(
            RecordExecutor::of("6f1c2a52-0000-4000-8000-000000000001"),
            RecordExecutor::RemoteWorker
        );
    }

    #[test]
    fn a_fork_on_a_worker_is_named_as_the_fork() {
        let mut check_in = WorkerCheckIn::default();
        check_in.ffmpeg.version = Some("ffmpeg version n9.1-scryer.3".to_string());
        check_in.ffmpeg.fork_level = Some(3);
        check_in.ffmpeg.source = FfmpegSource::Bundled;
        let tool = ToolIdentity::of(
            RecordExecutor::RemoteWorker,
            Some(PlannedEncoder::SvtAv1),
            Some(&check_in),
        );
        assert_eq!(tool.distribution, FfmpegDistribution::ScryerFork);
        assert_eq!(tool.encoder_library.as_deref(), Some("libsvtav1"));
        assert_eq!(tool.fork_release_tag.as_deref(), Some("n9.1-scryer.3"));

        check_in.ffmpeg.fork_level = None;
        check_in.ffmpeg.version = Some("ffmpeg version 8.1".to_string());
        let tool = ToolIdentity::of(RecordExecutor::RemoteWorker, None, Some(&check_in));
        assert_eq!(tool.distribution, FfmpegDistribution::Bundled);
        assert_eq!(tool.fork_release_tag, None);

        let local = ToolIdentity::of(RecordExecutor::ScryerFfmpeg, None, Some(&check_in));
        assert_eq!(local.distribution, FfmpegDistribution::ScryerManaged);
    }

    fn reported_ffmpeg() -> ReportedFfmpeg {
        ReportedFfmpeg {
            version: Some("ffmpeg version n9.1-scryer.4".to_string()),
            release: Some(FfmpegRelease { major: 9, minor: 1 }),
            fork_level: Some(4),
            source: FfmpegSource::Bundled,
        }
    }

    #[test]
    fn a_reported_command_is_kept_within_the_links_bounds() {
        use scryer_transcode_link::messages::{MAX_RAN_ARG, MAX_RAN_ARGS, MAX_RAN_ARGV_BYTES};
        let short = ReportedRun::bounded(
            vec!["-i".to_string(), "x".to_string()],
            false,
            reported_ffmpeg(),
        );
        assert_eq!(short.arguments, vec!["-i".to_string(), "x".to_string()]);
        assert!(!short.cut);

        let many = ReportedRun::bounded(
            vec!["a".to_string(); MAX_RAN_ARGS + 1],
            false,
            reported_ffmpeg(),
        );
        assert_eq!(many.arguments.len(), MAX_RAN_ARGS);
        assert!(many.cut);

        let long = ReportedRun::bounded(
            vec![
                "a".to_string(),
                "b".repeat(MAX_RAN_ARG + 1),
                "c".to_string(),
            ],
            false,
            reported_ffmpeg(),
        );
        assert_eq!(long.arguments, vec!["a".to_string()]);
        assert!(long.cut);

        let big = "d".repeat(MAX_RAN_ARG);
        let count = MAX_RAN_ARGV_BYTES / MAX_RAN_ARG + 1;
        let heavy = ReportedRun::bounded(vec![big; count], false, reported_ffmpeg());
        assert_eq!(heavy.arguments.len(), count - 1);
        assert!(heavy.cut);

        // A worker that already cut its report stays marked cut.
        assert!(ReportedRun::bounded(Vec::new(), true, reported_ffmpeg()).cut);
    }

    #[test]
    fn a_reported_run_replaces_the_built_command_for_its_run_only() {
        let pass = TranscodePass {
            source_format: crate::transcoding::jobs::plan::PlannedSourceFormat::Matroska,
            video: None,
            tracks: Vec::new(),
            attachments: false,
            covers: false,
            stream_ids: Default::default(),
            threads: None,
        };
        let mut record = TranscodeRecord {
            run: 2,
            profile: crate::transcoding::jobs::plan::tests_snapshot(),
            choices: RecordChoices::default(),
            input: Some(EncoderInput::built_by_scryer(&pass, None, None)),
            tool: Some(ToolIdentity::of(
                RecordExecutor::RemoteWorker,
                Some(PlannedEncoder::SvtAv1),
                None,
            )),
        };
        let run = ReportedRun::bounded(vec!["-y".to_string()], true, reported_ffmpeg());
        assert!(!record.with_reported(1, run.clone()));
        assert_eq!(
            record.input.as_ref().map(|input| input.origin),
            Some(ArgumentsOrigin::BuiltByScryer)
        );

        assert!(record.with_reported(2, run));
        let input = record.input.as_ref().unwrap();
        assert_eq!(input.origin, ArgumentsOrigin::ReportedByWorker);
        assert_eq!(input.arguments, Some(vec!["-y".to_string()]));
        assert!(input.cut);
        assert_eq!(input.refused, None);
        let tool = record.tool.as_ref().unwrap();
        assert_eq!(tool.executor, RecordExecutor::RemoteWorker);
        // The library is the one the pass named, not a guess at its build.
        assert_eq!(tool.encoder_library.as_deref(), Some("libsvtav1"));
        assert_eq!(tool.distribution, FfmpegDistribution::ScryerFork);
        assert_eq!(tool.fork_level, Some(4));
        assert_eq!(tool.fork_release_tag.as_deref(), Some("n9.1-scryer.4"));
        assert_eq!(
            tool.ffmpeg_release,
            Some(FfmpegRelease { major: 9, minor: 1 })
        );
    }
}
