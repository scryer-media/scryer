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

use crate::reason_codes::StoredReason;
use crate::transcode_profiles::{
    TranscodeAudio, TranscodeExpert, TranscodeLevel, TranscodeProfile, TranscodeProfileKind,
    TranscodeVideo,
};
use crate::transcoding::content::ContentClassification;
use crate::transcoding::jobs::notice::PlanNotice;
use crate::transcoding::jobs::plan::{
    PassPreset, PassRate, PlannedBitDepth, PlannedEncoder, PlannedQuality, PlannedTransfer,
    TranscodePass, TranscodePlan,
};
use crate::transcoding::local_ffmpeg::release::Product;
use crate::transcoding::tuning::reason::TuningReason;
use crate::transcoding::tuning::{TuningChange, TuningSkip};
use crate::transcoding::workers::{FfmpegRelease, FfmpegSource, WorkerCheckIn};

/// The profile a job was planned from, as it stood when the job was queued.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileSnapshot {
    pub profile_id: String,
    pub name: String,
    pub kind: TranscodeProfileKind,
    pub level: Option<TranscodeLevel>,
    pub video: Option<TranscodeVideo>,
    pub audio: Option<TranscodeAudio>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expert: Option<TranscodeExpert>,
    pub revision: i64,
}

impl ProfileSnapshot {
    pub fn of(profile: &TranscodeProfile) -> Self {
        Self {
            profile_id: profile.id.clone(),
            name: profile.name.clone(),
            kind: profile.kind,
            level: profile.level,
            video: profile.video.clone(),
            audio: profile.audio.clone(),
            expert: profile.expert.clone(),
            revision: profile.revision,
        }
    }

    /// The profile as it stood when the job was queued, for the steps that
    /// plan from it later. Its times are not kept and read as `at`.
    pub fn profile(&self, at: chrono::DateTime<chrono::Utc>) -> TranscodeProfile {
        TranscodeProfile {
            id: self.profile_id.clone(),
            name: self.name.clone(),
            kind: self.kind,
            level: self.level,
            video: self.video.clone(),
            audio: self.audio.clone(),
            expert: self.expert.clone(),
            revision: self.revision,
            created_at: at,
            updated_at: at,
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
    /// The HDR picture is tone mapped to SDR, and its Dolby Vision and HDR
    /// metadata dropped.
    ToneMapped,
}

/// What the worker's samples of the source's pictures found, and so what
/// the encode did with its fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldsOutcome {
    /// Whole frames: nothing was done.
    Progressive,
    /// Film flagged for 3:2 pulldown: its frames are whole. What became of
    /// its rate is [`FilmRateOutcome`]; without one, nothing was done.
    SoftTelecine,
    /// Film with the pulldown in its pictures: inverse telecined to film
    /// rate.
    HardTelecine,
    /// Interlaced video: deinterlaced at field rate.
    Interlaced,
    /// Telecined film and interlaced video, or too little to tell:
    /// deinterlaced at field rate.
    Mixed,
    /// A class this version does not know.
    #[serde(other)]
    Unknown,
}

/// Whether film flagged for 3:2 pulldown was given film's rate, when the
/// run asked its worker for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum FilmRateOutcome {
    /// Every frame fits film's rate, and the encode has it.
    Applied,
    /// The encode kept the source's own times.
    Kept {
        why: FilmRateKept,
        /// The frame that decided, counted from 0; `None` when no one frame
        /// did.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        frame: Option<u64>,
    },
    /// An outcome this version does not know.
    #[serde(other)]
    Unknown,
}

/// Why flagged film kept its own times.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilmRateKept {
    /// The source's first frame has no time to count from.
    NoFirstFrame,
    /// A frame has no time.
    NoTime,
    /// A frame is not shown for 2 or 3 fields.
    UnevenStep,
    /// A frame is too far from where film's rate would put it.
    OffRate,
    /// ffmpeg gave no frame times that read.
    Unread,
    /// Reading every frame's time took longer than the worker allows.
    OutOfTime,
    /// The pass was a comparison, which keeps its copy's times.
    Comparison,
    /// A reason this version does not know.
    #[serde(other)]
    Unknown,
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
    /// What the worker found the source's pictures to be, when it sampled
    /// them for the run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<FieldsOutcome>,
    /// Whether flagged film was given film's rate, when the run asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub film_rate: Option<FilmRateOutcome>,
    /// The depth the encode writes.
    pub bit_depth: Option<PlannedBitDepth>,
    /// The source's depth, when the analysis read it.
    pub source_bit_depth: Option<u8>,
    /// What the output will not carry from the source.
    pub notices: Vec<PlanNotice>,
    /// The title's content type and why, read when the job was queued.
    pub content: Option<ContentClassification>,
    /// The settings the tuning table changed for the content type.
    pub tuning: Vec<TuningChange>,
    /// Why the table changed nothing, when it changed nothing.
    pub tuning_none: Option<StoredReason<TuningReason>>,
    /// The table's settings the run left out, each with why.
    pub tuning_skipped: Vec<TuningSkip>,
}

/// Where the recorded encoder arguments come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArgumentsOrigin {
    /// Scryer built them and ran ffmpeg with them: its own ffmpeg or an SSH
    /// host.
    RunByScryer,
    /// The worker builds its own command and has not reported it yet; its
    /// ffmpeg is not known until it does.
    AwaitingReport,
    /// The worker reported the arguments it ran.
    ReportedByWorker,
    /// The run ended and the worker reported no arguments; its ffmpeg is
    /// not known.
    NotReported,
}

/// What the encoder was given.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncoderInput {
    pub origin: ArgumentsOrigin,
    /// The pass the executor was sent; `None` when it is larger than the
    /// record keeps ([`MAX_RAN_ARGV_BYTES`]).
    pub pass: Option<TranscodePass>,
    /// ffmpeg's arguments, the program name left out, with the source as
    /// `<source>` and devices by their ids. `None` until the run has built
    /// or reported them.
    pub arguments: Option<Vec<String>>,
    /// The command builder's code when it refused the pass.
    pub refused: Option<String>,
    /// Arguments were left out or shortened past the record's bounds, the
    /// same as the link's for a worker's report. A pass too large to keep
    /// is `None` in [`Self::pass`] and does not set this.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
}

use scryer_transcode_link::messages::{MAX_RAN_ARG, MAX_RAN_ARGS, MAX_RAN_ARGV_BYTES};

/// `arguments` kept within the link's bounds: at most [`MAX_RAN_ARGS`]
/// arguments of [`MAX_RAN_ARGV_BYTES`] in all, each at most
/// [`MAX_RAN_ARG`]. Everything from the first argument over is left out;
/// the flag says whether anything was.
fn bounded_arguments(arguments: Vec<String>) -> (Vec<String>, bool) {
    let mut kept = Vec::with_capacity(arguments.len().min(MAX_RAN_ARGS));
    let mut total = 0usize;
    for argument in arguments {
        if kept.len() == MAX_RAN_ARGS
            || argument.len() > MAX_RAN_ARG
            || total + argument.len() > MAX_RAN_ARGV_BYTES
        {
            return (kept, true);
        }
        total += argument.len();
        kept.push(argument);
    }
    (kept, false)
}

/// `pass` when its stored form is within [`MAX_RAN_ARGV_BYTES`]; `None`
/// past it.
fn bounded_pass(pass: &TranscodePass) -> Option<TranscodePass> {
    let size = scryer_codec::json::to_vec(pass).map_or(usize::MAX, |bytes| bytes.len());
    (size <= MAX_RAN_ARGV_BYTES).then(|| pass.clone())
}

/// Which kind of executor ran the pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordExecutor {
    /// Scryer's own machine: its local worker and managed ffmpeg.
    ScryerFfmpeg,
    SshHost,
    RemoteWorker,
}

impl RecordExecutor {
    /// The kind of the executor the dispatcher knows by `executor_id`.
    pub fn of(executor_id: &str) -> Self {
        if crate::transcoding::local_ffmpeg::is_local(executor_id) {
            Self::ScryerFfmpeg
        } else if crate::transcoding::ssh_workers::host_of(executor_id).is_some() {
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

/// The worker that ran the pass, as it was named then. Kept as a copy: a
/// worker can be renamed or removed later, and the record stays true.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordWorker {
    /// The dispatcher's id of the executor.
    pub id: String,
    pub name: String,
}

/// The tools that ran the pass, as the executor reported them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolIdentity {
    pub executor: RecordExecutor,
    /// `None` in a record written before records named the worker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker: Option<RecordWorker>,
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
            worker: None,
            encoder_library: encoder.map(|encoder| encoder.ffmpeg_name().to_string()),
            fork_release_tag: version.as_deref().and_then(fork_release_tag),
            ffmpeg_release: ffmpeg.and_then(|ffmpeg| ffmpeg.release),
            ffmpeg_version: version,
            distribution,
            fork_level,
        }
    }

    /// The same tools, run by `worker`.
    pub fn on_worker(mut self, worker: RecordWorker) -> Self {
        self.worker = Some(worker);
        self
    }
}

/// The ffmpeg a worker reported running a pass with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportedRun {
    /// The arguments after the program.
    pub arguments: Vec<String>,
    /// The worker left out or shortened arguments past the link's bounds.
    pub cut: bool,
    pub ffmpeg: ReportedFfmpeg,
    /// What the worker found the source's pictures to be, when it sampled
    /// them before the encode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<FieldsOutcome>,
    /// Whether it gave flagged film its rate, when it was asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub film_rate: Option<FilmRateOutcome>,
}

impl ReportedRun {
    /// A report kept within the link's bounds, whatever the caller built:
    /// at most [`MAX_RAN_ARGS`](scryer_transcode_link::messages::MAX_RAN_ARGS)
    /// arguments of [`MAX_RAN_ARGV_BYTES`](scryer_transcode_link::messages::MAX_RAN_ARGV_BYTES)
    /// in all, each at most [`MAX_RAN_ARG`](scryer_transcode_link::messages::MAX_RAN_ARG).
    /// Anything over is left out and the report marked cut.
    pub fn bounded(arguments: Vec<String>, cut: bool, ffmpeg: ReportedFfmpeg) -> Self {
        let (arguments, dropped) = bounded_arguments(arguments);
        Self {
            arguments,
            cut: cut || dropped,
            ffmpeg,
            fields: None,
            film_rate: None,
        }
    }

    /// This report with what the worker found the source's pictures to be,
    /// and whether it gave flagged film its rate.
    pub fn with_fields(
        self,
        fields: Option<FieldsOutcome>,
        film_rate: Option<FilmRateOutcome>,
    ) -> Self {
        Self {
            fields,
            film_rate,
            ..self
        }
    }
}

/// What a worker reported running for one of a job's runs. Stored apart
/// from the record, so the report is one write
/// ([`TranscodeRecord::with_reported`] when read).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunReport {
    /// The job's run the worker reported for.
    pub run: u32,
    pub reported: ReportedRun,
}

/// The arguments a run Scryer drives started ffmpeg with, kept within the
/// same bounds as a worker's report. Stored apart from the record, so the
/// run writes them in one statement ([`TranscodeRecord::with_run_arguments`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunArguments {
    /// The job's run that built them.
    pub run: u32,
    pub arguments: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
}

impl RunArguments {
    /// The arguments `run` built, bounded.
    pub fn bounded(run: u32, arguments: Vec<String>) -> Self {
        let (arguments, cut) = bounded_arguments(arguments);
        Self {
            run,
            arguments,
            cut,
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
        let distribution = if executor == RecordExecutor::ScryerFfmpeg {
            FfmpegDistribution::ScryerManaged
        } else if ffmpeg.fork_level.is_some() {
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
            worker: None,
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
    Product::Ffmpeg.parse(version).map(|version| version.tag())
}

impl EncoderInput {
    /// The input of a run Scryer drives: its arguments are kept once the
    /// run has built them ([`TranscodeRecord::with_run_arguments`]).
    pub fn run_by_scryer(pass: &TranscodePass) -> Self {
        Self::of(ArgumentsOrigin::RunByScryer, pass)
    }

    /// The input of a run on a worker, which builds its own command: its
    /// arguments are kept once it reports them
    /// ([`TranscodeRecord::with_reported`]).
    pub fn awaiting_report(pass: &TranscodePass) -> Self {
        Self::of(ArgumentsOrigin::AwaitingReport, pass)
    }

    fn of(origin: ArgumentsOrigin, pass: &TranscodePass) -> Self {
        Self {
            origin,
            cut: false,
            pass: bounded_pass(pass),
            arguments: None,
            refused: None,
        }
    }
}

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
        // What a pass before this one found; a pass that samples again
        // reports its own.
        let found = video
            .and_then(|video| video.fields)
            .and_then(|fields| fields.found);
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
                fields: found.map(|found| found.class),
                film_rate: found.and_then(|found| found.film_rate),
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
            choices.hdr = Some(if video.tonemap.is_some() {
                HdrOutcome::ToneMapped
            } else if !source_hdr {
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
    /// its ffmpeg. Only the record of that run takes them; the worker stays
    /// the one the run was given to, and the encoder library the one the
    /// pass named.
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
        if reported.fields.is_some() {
            self.choices.fields = reported.fields;
            self.choices.film_rate = reported.film_rate;
        }
        let (executor, worker, library) = self
            .tool
            .take()
            .map_or((RecordExecutor::RemoteWorker, None, None), |tool| {
                (tool.executor, tool.worker, tool.encoder_library)
            });
        self.tool = Some(ToolIdentity {
            worker,
            ..ToolIdentity::reported(executor, library, &reported.ffmpeg)
        });
        true
    }

    /// The record of a run that has ended: a worker that never reported
    /// what it ran is marked so, instead of waiting for a report that will
    /// not come.
    pub fn ended(mut self) -> Self {
        if let Some(input) = self.input.as_mut()
            && input.origin == ArgumentsOrigin::AwaitingReport
        {
            input.origin = ArgumentsOrigin::NotReported;
        }
        self
    }

    /// The record as read: with the arguments and the report kept beside
    /// it, each only when it is for this record's run, and [`Self::ended`]
    /// when the job has ended.
    pub fn merged(
        mut self,
        arguments: Option<RunArguments>,
        report: Option<RunReport>,
        job_ended: bool,
    ) -> Self {
        if let Some(arguments) = arguments {
            self.with_run_arguments(arguments);
        }
        if let Some(report) = report {
            self.with_reported(report.run, report.reported);
        }
        if job_ended { self.ended() } else { self }
    }

    /// Keep the arguments a run Scryer drove was started with. Only the
    /// record of that run, one Scryer drives, takes them.
    pub fn with_run_arguments(&mut self, kept: RunArguments) -> bool {
        match self.input.as_mut() {
            Some(input) if self.run == kept.run && input.origin == ArgumentsOrigin::RunByScryer => {
                input.arguments = Some(kept.arguments);
                input.refused = None;
                input.cut = kept.cut;
                true
            }
            _ => false,
        }
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_gives_back_the_profile_it_was_taken_of() {
        let snapshot = ProfileSnapshot {
            profile_id: "profile-1".into(),
            name: "Expert AV1".into(),
            kind: TranscodeProfileKind::Encode,
            level: Some(TranscodeLevel::Expert),
            video: None,
            audio: None,
            expert: Some(TranscodeExpert {
                video_arguments: Some("-c:v libsvtav1 -crf 28".into()),
                audio_arguments: None,
            }),
            revision: 7,
        };
        let at = chrono::DateTime::UNIX_EPOCH;
        let profile = snapshot.profile(at);
        assert_eq!(ProfileSnapshot::of(&profile), snapshot);
        assert_eq!((profile.created_at, profile.updated_at), (at, at));
    }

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

        // Scryer's own arguments are kept within the same bounds.
        let own = RunArguments::bounded(3, vec!["a".to_string(); MAX_RAN_ARGS + 1]);
        assert_eq!(
            (own.run, own.arguments.len(), own.cut),
            (3, MAX_RAN_ARGS, true)
        );
        let own = RunArguments::bounded(3, vec!["-y".to_string()]);
        assert!(!own.cut);
    }

    fn copy_pass() -> TranscodePass {
        TranscodePass {
            resume: None,
            opus: Default::default(),
            remux: None,
            title: None,
            source_format: crate::transcoding::jobs::plan::PlannedSourceFormat::Matroska,
            video: None,
            tracks: Vec::new(),
            attachments: false,
            covers: false,
            stream_ids: Default::default(),
            threads: None,
            audio_arguments: Vec::new(),
            length_us: None,
        }
    }

    fn record_of(run: u32, input: EncoderInput, executor: RecordExecutor) -> TranscodeRecord {
        TranscodeRecord {
            run,
            profile: crate::transcoding::jobs::plan::tests_snapshot(),
            choices: RecordChoices::default(),
            input: Some(input),
            tool: Some(ToolIdentity::of(
                executor,
                Some(PlannedEncoder::SvtAv1),
                None,
            )),
        }
    }

    #[test]
    fn a_run_scryer_drives_keeps_its_own_arguments_only() {
        let mut record = record_of(
            2,
            EncoderInput::run_by_scryer(&copy_pass()),
            RecordExecutor::SshHost,
        );
        assert!(!record.with_run_arguments(RunArguments::bounded(1, vec!["-old".to_string()])));
        assert_eq!(record.input.as_ref().unwrap().arguments, None);
        assert!(record.with_run_arguments(RunArguments::bounded(2, vec!["-y".to_string()])));
        let input = record.input.as_ref().unwrap();
        assert_eq!(input.arguments, Some(vec!["-y".to_string()]));
        assert!(!input.cut);

        // A worker's record never takes arguments Scryer did not run.
        let mut remote = record_of(
            2,
            EncoderInput::awaiting_report(&copy_pass()),
            RecordExecutor::RemoteWorker,
        );
        assert!(!remote.with_run_arguments(RunArguments::bounded(2, vec!["-y".to_string()])));
        assert_eq!(
            remote.input.as_ref().map(|input| input.origin),
            Some(ArgumentsOrigin::AwaitingReport)
        );
    }

    #[test]
    fn a_record_keeps_the_worker_through_its_report_and_storage() {
        let worker = RecordWorker {
            id: "worker-1".to_string(),
            name: "Synthetic worker".to_string(),
        };
        let mut record = record_of(
            2,
            EncoderInput::awaiting_report(&copy_pass()),
            RecordExecutor::RemoteWorker,
        );
        record.tool = record.tool.map(|tool| tool.on_worker(worker.clone()));
        let complete = ReportedRun::bounded(vec!["-y".to_string()], false, reported_ffmpeg());
        assert!(record.with_reported(2, complete));
        let stored = serde_json::to_value(&record).unwrap();
        let read: TranscodeRecord = serde_json::from_value(stored.clone()).unwrap();
        assert_eq!(read.tool.unwrap().worker, Some(worker));

        // A record written before records named the worker reads without one.
        let mut older = stored;
        older["tool"].as_object_mut().unwrap().remove("worker");
        let read: TranscodeRecord = serde_json::from_value(older).unwrap();
        assert_eq!(read.tool.unwrap().worker, None);
    }

    #[test]
    fn a_record_keeps_what_the_workers_field_samples_found() {
        let mut record = record_of(
            2,
            EncoderInput::awaiting_report(&copy_pass()),
            RecordExecutor::RemoteWorker,
        );
        let reported = ReportedRun::bounded(vec!["-y".to_string()], false, reported_ffmpeg())
            .with_fields(
                Some(FieldsOutcome::SoftTelecine),
                Some(FilmRateOutcome::Kept {
                    why: FilmRateKept::UnevenStep,
                    frame: Some(41),
                }),
            );
        assert!(record.with_reported(2, reported));
        assert_eq!(record.choices.fields, Some(FieldsOutcome::SoftTelecine));
        let stored = serde_json::to_value(&record).unwrap();
        assert_eq!(stored["choices"]["fields"], "soft_telecine");
        assert_eq!(
            stored["choices"]["film_rate"],
            serde_json::json!({"kind": "kept", "why": "uneven_step", "frame": 41})
        );
        let read: TranscodeRecord = serde_json::from_value(stored.clone()).unwrap();
        assert_eq!(read.choices.fields, Some(FieldsOutcome::SoftTelecine));
        assert_eq!(read.choices.film_rate, record.choices.film_rate);

        // A record written before records kept it reads without one, and a
        // class a newer version stored reads as unknown.
        let mut older = stored.clone();
        older["choices"].as_object_mut().unwrap().remove("fields");
        older["choices"]
            .as_object_mut()
            .unwrap()
            .remove("film_rate");
        let read: TranscodeRecord = serde_json::from_value(older).unwrap();
        assert_eq!((read.choices.fields, read.choices.film_rate), (None, None));
        let mut newer = stored;
        newer["choices"]["fields"] = "a_later_class".into();
        newer["choices"]["film_rate"]["why"] = "a_later_reason".into();
        let read: TranscodeRecord = serde_json::from_value(newer).unwrap();
        assert_eq!(read.choices.fields, Some(FieldsOutcome::Unknown));
        assert_eq!(
            read.choices.film_rate,
            Some(FilmRateOutcome::Kept {
                why: FilmRateKept::Unknown,
                frame: Some(41),
            })
        );
    }

    #[test]
    fn the_stored_pass_is_bounded() {
        let mut pass = copy_pass();
        assert!(EncoderInput::run_by_scryer(&pass).pass.is_some());
        // Each entry stores at least 6 bytes, so this is past the bound.
        let entries = u32::try_from(MAX_RAN_ARGV_BYTES / 6 + 1).unwrap();
        pass.stream_ids = (0..entries).map(|index| (index, index)).collect();
        let input = EncoderInput::awaiting_report(&pass);
        assert_eq!(input.pass, None);
        // Only left-out arguments are a cut; the missing pass says itself.
        assert!(!input.cut);

        // Complete arguments stay uncut when the pass was dropped.
        let mut record = record_of(
            2,
            EncoderInput::run_by_scryer(&pass),
            RecordExecutor::SshHost,
        );
        assert!(record.with_run_arguments(RunArguments::bounded(2, vec!["-y".to_string()])));
        let input = record.input.as_ref().unwrap();
        assert_eq!(input.pass, None);
        assert!(!input.cut);
        let mut remote = record_of(
            2,
            EncoderInput::awaiting_report(&pass),
            RecordExecutor::RemoteWorker,
        );
        let complete = ReportedRun::bounded(vec!["-y".to_string()], false, reported_ffmpeg());
        assert!(remote.with_reported(2, complete));
        assert!(!remote.input.as_ref().unwrap().cut);

        // Scryer's own arguments past the bound are a cut on a run it drove.
        let mut own = record_of(
            2,
            EncoderInput::run_by_scryer(&copy_pass()),
            RecordExecutor::ScryerFfmpeg,
        );
        let many = vec!["-y".to_string(); MAX_RAN_ARGS + 1];
        assert!(own.with_run_arguments(RunArguments::bounded(2, many)));
        let input = own.input.as_ref().unwrap();
        assert_eq!(input.origin, ArgumentsOrigin::RunByScryer);
        assert_eq!(input.arguments.as_ref().map(Vec::len), Some(MAX_RAN_ARGS));
        assert!(input.cut);
    }

    #[test]
    fn an_ended_run_without_a_report_says_so() {
        let awaiting = record_of(
            2,
            EncoderInput::awaiting_report(&copy_pass()),
            RecordExecutor::RemoteWorker,
        );
        let ended = awaiting.clone().ended();
        let input = ended.input.as_ref().unwrap();
        assert_eq!(input.origin, ArgumentsOrigin::NotReported);
        assert_eq!(input.arguments, None);

        // Records with arguments in hand keep their origin.
        let own = record_of(
            2,
            EncoderInput::run_by_scryer(&copy_pass()),
            RecordExecutor::SshHost,
        );
        assert_eq!(own.clone().ended(), own);
        let mut reported = awaiting;
        assert!(reported.with_reported(
            2,
            ReportedRun::bounded(vec!["-y".to_string()], false, reported_ffmpeg())
        ));
        assert_eq!(reported.clone().ended(), reported);
    }

    #[test]
    fn a_reported_run_fills_the_record_of_its_run_only() {
        let mut record = record_of(
            2,
            EncoderInput::awaiting_report(&copy_pass()),
            RecordExecutor::RemoteWorker,
        );
        let run = ReportedRun::bounded(vec!["-y".to_string()], true, reported_ffmpeg());
        assert!(!record.with_reported(1, run.clone()));
        assert_eq!(
            record.input.as_ref().map(|input| input.origin),
            Some(ArgumentsOrigin::AwaitingReport)
        );
        assert_eq!(record.input.as_ref().unwrap().arguments, None);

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
