//! One pass of a transcode job on an SSH host, from the checks before it to
//! the pieces it leaves in Scryer's scratch.
//!
//! A run does on the host what a worker does on its own: before ffmpeg
//! starts it ends an earlier run's ffmpeg that the pid file ties to its run
//! ([`host_ops::end_prior_run`]), reads the scratch folder's free space
//! against the floor, makes the job's run folder and removes the files an
//! earlier pass of the job left in it (by exact name). It reads the source
//! from the host's mount when the mapping holds it and the file there matches
//! Scryer's proof; otherwise it serves the source over a forward on the
//! host's loopback. ffmpeg runs under the supervisor ([`RemoteFfmpeg`]); its
//! side stream comes back on standard output into a piece file, and each
//! segment it closes is brought back with `cat` into a piece file, recorded
//! on the job, and only then removed on the host.
//!
//! The pass is watched as the worker watches its own: a stall (no source
//! read, no output and no progress for the stall limit) or the host's
//! scratch falling below the floor stops it, and its end is named with the
//! link's [`end_of`].
//!
//! A connection that stops carrying bytes without closing shows up as one of
//! three things, whichever comes first: the connection's keepalives give up,
//! the pass stalls, or a host command runs out of time. All three are named
//! the same way. A run whose connection went, or that was stopped and whose
//! exit the host never reported, ends as a lost connection: the job goes
//! back to the queue and the host is probed before its next job. Nothing more
//! is asked of the host then; the next run of the job removes what this one
//! left, and the supervisor ends ffmpeg by itself once it hears nothing.
//!
//! A host a run cannot start on, or loses on the way, is held back from the
//! next job until the hold clears ([`HostHold`]); the job goes back to the
//! queue without the run counting against it.
//!
//! Nothing in a run waits without a bound except for room in Scryer's own
//! scratch, and a cancel ends that wait too, before ffmpeg starts, while it
//! runs and after it has ended. Each host command has its time bound, a
//! segment being brought back fails when no byte of it arrives for the stall
//! limit, and a stop waits for the host's answer for the grace and a margin.
//!
//! Commands per run, besides ffmpeg's own channel: the prior-run check, a
//! `df`, the run folder's preparation, at most one removal of an earlier
//! pass's files, the mapped check (three, one when the size differs) when
//! the source is mapped, a read of the segment list each poll and a `df`
//! each space check, two per segment (bring back, remove), and three at the
//! end (list, remove, `rmdir`).

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use async_trait::async_trait;
use scryer_transcode_command::segments::{closed_segments, segment_index};
use scryer_transcode_command::translate::SEGMENT_LIST;
use scryer_transcode_command::{
    Codecs, Dialect, FfmpegRelease, Filters, ForkLevel, Input, Os, PassContext, PassSpec,
};
use scryer_transcode_link::messages::PassEnd;
use scryer_transcode_link::pass::{Around, Ended, PassWatch, Stall, end_of};
use tokio::io::AsyncWriteExt;
use tokio::sync::watch;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use super::TranscodeSshHost;
use super::executor::{SshFailure, SshFailureKind, SshHostSession};
use super::host_ops::{self, HostStepError, MappedCheck, PullError};
use super::refusal;
use super::remote_ffmpeg::{
    CANCEL_MARGIN, DEFAULT_GRACE, DEFAULT_HEARTBEAT, DEFAULT_QUIET, RemoteFfmpeg, RemoteFfmpegEnd,
    RemoteFfmpegOptions, RemoteFfmpegReport, RemoteRun, SideSink,
};
use super::source_server::SourceServer;
use crate::RefusalFact;
use crate::disk::{Disk, Open, Parents, Remove};
use crate::transcoding::jobs::refusal as jobs_refusal;
use crate::transcoding::jobs::served_taps::ServedTaps;
use crate::transcoding::jobs::{
    TranscodePassEnd, TranscodePassOutcome, TranscodePiece, TranscodeSource, TranscodeSourceMode,
    TranscodeSourceUse,
};
use crate::transcoding::storage_mappings::MappedSource;
use crate::transcoding::workers::capabilities::{WorkerCapabilities, WorkerFfmpegListing};

/// How long a pass may do no work before it is stopped, as the worker's.
pub const DEFAULT_STALL: Duration = Duration::from_secs(120);
/// How often the segment list is read while ffmpeg runs.
pub const DEFAULT_POLL: Duration = Duration::from_secs(5);
/// How often the host's scratch space is read while ffmpeg runs.
pub const DEFAULT_SPACE_EVERY: Duration = Duration::from_secs(60);
/// How often Scryer's own scratch is looked at again while it has no room.
pub const ROOM_RETRY: Duration = Duration::from_secs(30);
/// How often the pass's encoded time is reported as the job's progress.
pub const DEFAULT_PROGRESS_EVERY: Duration = Duration::from_secs(5);
/// The watch's tick: stall checks and cancels are seen this often.
const TICK: Duration = Duration::from_secs(1);

/// One pass to run.
pub struct SshPass<'a> {
    pub host: &'a TranscodeSshHost,
    pub job_id: &'a str,
    pub run: u32,
    pub spec: &'a PassSpec,
    /// The source as Scryer reads it, with its size when the job was
    /// queued.
    pub source: &'a TranscodeSource,
    /// The source on the host's mount, with Scryer's proof of it, when the
    /// host's mappings hold it.
    pub mapped: Option<&'a MappedSource>,
    /// The job's folder in Scryer's scratch: piece files go here.
    pub pieces_dir: &'a Path,
    /// The first line the host's ffmpeg printed for `-version` at its last
    /// probe.
    pub ffmpeg_version: Option<&'a str>,
    /// What the host's ffmpeg listed at its last probe.
    pub capabilities: Option<&'a WorkerCapabilities>,
}

/// Bounds and intervals of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SshPassLimits {
    /// Between `TERM` and `KILL` when ffmpeg is stopped.
    pub grace: Duration,
    /// How long a stop waits for the run's real exit beyond the grace.
    pub stop_margin: Duration,
    /// How often Scryer tells the host's supervisor it is still there, and
    /// how long the supervisor goes without hearing it before it ends ffmpeg.
    pub heartbeat: Duration,
    pub quiet: Duration,
    pub stall: Duration,
    pub poll: Duration,
    pub space_every: Duration,
    /// How often the pass's encoded time is reported, when it rose.
    pub progress_every: Duration,
    /// Below this much free space in the host's scratch no run starts, and a
    /// running one is stopped.
    pub scratch_floor: u64,
}

impl Default for SshPassLimits {
    fn default() -> Self {
        Self {
            grace: DEFAULT_GRACE,
            stop_margin: CANCEL_MARGIN,
            heartbeat: DEFAULT_HEARTBEAT,
            quiet: DEFAULT_QUIET,
            stall: DEFAULT_STALL,
            poll: DEFAULT_POLL,
            space_every: DEFAULT_SPACE_EVERY,
            progress_every: DEFAULT_PROGRESS_EVERY,
            scratch_floor: host_ops::HOST_SCRATCH_FLOOR,
        }
    }
}

/// What a run asks of the job layer.
#[async_trait]
pub trait SshPassSink: Send + Sync {
    /// How much media time the pass has encoded: ffmpeg's output time, in
    /// microseconds.
    async fn encoded_progress(&self, encoded_us: u64);
    /// Keep a piece written and checked in Scryer's scratch. `false` when
    /// the job no longer wants it: the run deletes it again.
    async fn record_piece(&self, piece: TranscodePiece) -> bool;
    /// Whether Scryer's scratch has room for another piece.
    async fn scratch_room(&self) -> bool;
    /// The host scratch floor as it stands now, read at each space check in
    /// place of [`SshPassLimits::scratch_floor`]; `None` keeps the limit.
    fn scratch_floor(&self) -> Option<u64> {
        None
    }
    /// The run built ffmpeg's command: its shown arguments, with the source
    /// and devices replaced by placeholders, for the transcode's record.
    async fn command_built(&self, arguments: &[String]) {
        let _ = arguments;
    }
}

/// Why a host is given no further job for now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostHold {
    pub reason: &'static str,
    pub facts: Vec<RefusalFact>,
    /// The hold lasts until the host is probed again; otherwise until its
    /// scratch is read again later.
    pub until_probe: bool,
}

/// How a run ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshPassResult {
    pub end: TranscodePassEnd,
    pub hold: Option<HostHold>,
    /// Whether the run could open a forward for reading its source: `None`
    /// when it did not try (its source was mapped, or it ended before).
    pub forward: Option<Result<(), HostHold>>,
}

/// How long a host whose forward failed is given no job that reads its
/// source over the SSH connection. Jobs whose source is mapped on the host
/// still run there; the first such job after this tries the forward again.
pub const FORWARD_RETRY: Duration = Duration::from_secs(10 * 60);

/// Why a host cannot open a forward for reading a source over the SSH
/// connection, with the failure's typed kind and where the host was asked
/// to listen. It does not hold the host: mapped jobs still run there.
pub fn forward_unavailable(failure: &SshFailure) -> HostHold {
    HostHold {
        reason: refusal::FORWARD_UNAVAILABLE,
        facts: vec![
            RefusalFact::new(refusal::FORWARD_CAUSE_FACT, failure.reason()),
            RefusalFact::new(refusal::FORWARD_ADDRESS_FACT, FORWARD_ADDRESS),
        ],
        until_probe: false,
    }
}

/// Where a forward listens on the host.
pub(crate) const FORWARD_ADDRESS: &str = "127.0.0.1";

pub(crate) fn source_use(mode: TranscodeSourceMode, fallback: Option<&str>) -> TranscodeSourceUse {
    TranscodeSourceUse {
        mode,
        fallback: fallback.map(str::to_string),
    }
}

/// A run that could not start on the host, or lost it: the job goes back to
/// the queue, and the host is held.
fn not_held(reason: &'static str, detail: String, hold: HostHold) -> SshPassResult {
    SshPassResult {
        end: TranscodePassEnd {
            ran: None,
            outcome: TranscodePassOutcome::NotHeld,
            code: reason.to_string(),
            facts: hold.facts.clone(),
            guard: None,
            detail,
            source: None,
            attachments: None,
            guard_filter: None,
            guard_stream: None,
            exit_code: None,
        },
        hold: Some(hold),
        forward: None,
    }
}

fn probe_hold(reason: &'static str) -> HostHold {
    HostHold {
        reason,
        facts: Vec::new(),
        until_probe: true,
    }
}

fn step_failed(error: &HostStepError) -> SshPassResult {
    not_held(error.reason(), error.message(), probe_hold(error.reason()))
}

fn scratch_low(space: host_ops::HostSpace, floor: u64) -> HostHold {
    HostHold {
        reason: refusal::SCRATCH_LOW,
        facts: vec![
            RefusalFact::new(refusal::FREE_BYTES_FACT, space.free_bytes.to_string()),
            RefusalFact::new(refusal::FLOOR_BYTES_FACT, floor.to_string()),
        ],
        until_probe: false,
    }
}

pub(crate) fn simple_end(
    outcome: TranscodePassOutcome,
    code: &str,
    detail: String,
) -> SshPassResult {
    SshPassResult {
        end: TranscodePassEnd {
            ran: None,
            outcome,
            code: code.to_string(),
            facts: Vec::new(),
            guard: None,
            detail,
            source: None,
            attachments: None,
            guard_filter: None,
            guard_stream: None,
            exit_code: None,
        },
        hold: None,
        forward: None,
    }
}

/// The context ffmpeg's command is resolved against: the host's listings
/// where the last probe read them, and nothing claimed where it did not.
pub(crate) fn pass_context<'a>(
    input: Input<'a>,
    capabilities: Option<&'a WorkerCapabilities>,
    devices: &'a std::collections::HashMap<String, String>,
    names: &'a ListedNames,
    fork: Option<ForkLevel>,
) -> PassContext<'a> {
    let listed = |listing: WorkerFfmpegListing| {
        capabilities.is_some_and(|caps| !caps.ffmpeg.unavailable.contains(&listing))
    };
    PassContext {
        input,
        devices,
        filters: if listed(WorkerFfmpegListing::Filters) {
            Filters::Listed(&names.filters)
        } else {
            Filters::Unknown
        },
        decoders: if listed(WorkerFfmpegListing::Decoders) {
            Codecs::Listed(&names.decoders)
        } else {
            Codecs::Unknown
        },
        encoders: if listed(WorkerFfmpegListing::Encoders) {
            Codecs::Listed(&names.encoders)
        } else {
            Codecs::Unknown
        },
        fork,
    }
}

/// The names the host's listings hold.
#[derive(Default)]
pub(crate) struct ListedNames {
    filters: Vec<String>,
    decoders: Vec<String>,
    encoders: Vec<String>,
}

impl ListedNames {
    pub(crate) fn of(capabilities: Option<&WorkerCapabilities>) -> Self {
        let Some(caps) = capabilities else {
            return Self::default();
        };
        Self {
            filters: caps.ffmpeg.filters.clone(),
            decoders: caps
                .ffmpeg
                .decoders
                .iter()
                .map(|codec| codec.name.clone())
                .collect(),
            encoders: caps
                .ffmpeg
                .encoders
                .iter()
                .map(|codec| codec.name.clone())
                .collect(),
        }
    }
}

/// A placeholder address for checking a pass before a forward is opened.
const CHECK_URL: &str = "http://127.0.0.1:1/source.mkv";

/// Wait until Scryer's scratch has room. `false` when cancelled first.
pub(crate) async fn wait_for_room(sink: &dyn SshPassSink, stop: &CancellationToken) -> bool {
    loop {
        if stop.is_cancelled() {
            return false;
        }
        if sink.scratch_room().await {
            return true;
        }
        tokio::select! {
            () = tokio::time::sleep(ROOM_RETRY) => {}
            () = stop.cancelled() => return false,
        }
    }
}

/// Run one pass on the host. `cancel` turning `true` stops it.
pub async fn run_ssh_pass(
    session: &SshHostSession,
    pass: SshPass<'_>,
    limits: SshPassLimits,
    sink: &dyn SshPassSink,
    cancel: watch::Receiver<bool>,
) -> SshPassResult {
    let host = pass.host;
    // The scratch path was checked when it was saved; it is checked again
    // here, where it reaches a shell as an argument.
    if !host.scratch_dir.starts_with('/') {
        return not_held(
            refusal::HOST_OS_UNSUPPORTED,
            "SSH transcoding supports hosts with a POSIX shell and scratch folder only."
                .to_string(),
            probe_hold(refusal::HOST_OS_UNSUPPORTED),
        );
    }
    if let Err(error) = super::check_scratch_dir_characters(&host.scratch_dir) {
        return not_held(
            refusal::SCRATCH_DIR_UNSAFE,
            error.to_string(),
            probe_hold(refusal::SCRATCH_DIR_UNSAFE),
        );
    }
    let Some(run_dir) = host_ops::run_dir(&host.scratch_dir, pass.job_id) else {
        return simple_end(
            TranscodePassOutcome::Failed,
            refusal::RUN_DIR_UNUSABLE,
            "the job's id cannot name a run folder".to_string(),
        );
    };
    let server = match SourceServer::for_source(pass.source) {
        Ok(server) => server,
        Err(error) => {
            return simple_end(
                TranscodePassOutcome::Failed,
                jobs_refusal::SOURCE_UNREADABLE,
                error.to_string(),
            );
        }
    };

    // The pass is checked before anything runs on the host.
    let names = ListedNames::of(pass.capabilities);
    let fork = pass.ffmpeg_version.and_then(ForkLevel::from_version_line);
    let devices = std::collections::HashMap::new();
    let dialect = match Dialect::for_build(
        pass.ffmpeg_version
            .and_then(FfmpegRelease::from_version_line),
        Os::Linux,
    ) {
        Ok(dialect) => dialect,
        Err(refused) => return refused_end(refused),
    };
    if let Err(refused) = scryer_transcode_command::translate(
        pass.spec,
        &dialect,
        &pass_context(
            Input::Link(CHECK_URL),
            pass.capabilities,
            &devices,
            &names,
            fork,
        ),
    ) {
        return refused_end(refused);
    }

    let pid_file = host_ops::pid_file(&host.scratch_dir);
    match host_ops::end_prior_run(session, &pid_file, &host.ffmpeg_path, limits.grace).await {
        Ok(prior) => {
            if let Some(reason) = prior.reason() {
                return not_held(
                    reason,
                    "an earlier ffmpeg on the host is still running".to_string(),
                    probe_hold(reason),
                );
            }
        }
        Err(error) => return step_failed(&error),
    }
    match host_ops::scratch_space(session, &host.scratch_dir).await {
        Ok(space) if space.free_bytes < limits.scratch_floor => {
            return not_held(
                refusal::SCRATCH_LOW,
                "the host's scratch folder is short of free space".to_string(),
                scratch_low(space, limits.scratch_floor),
            );
        }
        Ok(_) => {}
        Err(error) => return step_failed(&error),
    }
    match host_ops::prepare_run_dir(session, &run_dir, pass.job_id).await {
        Ok(left) => {
            if let Err(error) = host_ops::remove_pass_files(session, &run_dir, &left).await {
                return step_failed(&error);
            }
        }
        Err(error) => return step_failed(&error),
    }

    // Where ffmpeg reads the source.
    let mut fallback = None;
    let mapped_path = match pass.mapped {
        Some(mapped) => match host_ops::check_mapped_source(session, mapped).await {
            MappedCheck::Matches => Some(mapped.host_path.as_str()),
            other => {
                fallback = other.reason();
                None
            }
        },
        None => None,
    };
    let counters = server.counters();
    let (forward, url) = if mapped_path.is_some() {
        (None, None)
    } else {
        // What the host's ffmpeg reads through the forward is kept for the
        // check of the run's copied tracks.
        ServedTaps::process().begin(pass.job_id, pass.run, pass.source);
        let serving = server.clone().tapped(pass.job_id);
        let forward = session
            .forward_remote(move |connection| {
                let serving = serving.clone();
                async move { serving.serve(connection.stream).await }
            })
            .await;
        match forward {
            Ok(forward) => {
                let url = SourceServer::url(forward.port());
                (Some(forward), Some(url))
            }
            Err(failure) => {
                // The host is not held: jobs whose source is mapped there
                // still run. This one goes back to the queue with the
                // cause, and says how it would have read its source.
                let unavailable = forward_unavailable(&failure);
                let mut result = not_held(
                    refusal::FORWARD_UNAVAILABLE,
                    failure.message,
                    unavailable.clone(),
                );
                result.end.source = Some(source_use(TranscodeSourceMode::Link, fallback));
                result.hold = None;
                result.forward = Some(Err(unavailable));
                return result;
            }
        }
    };
    let opened_forward = forward.is_some();
    let used = match mapped_path {
        Some(_) => source_use(TranscodeSourceMode::Mapped, None),
        None => source_use(TranscodeSourceMode::Link, fallback),
    };
    let input = match (mapped_path, url.as_deref()) {
        (Some(path), _) => Input::File(path),
        (None, Some(url)) => Input::Link(url),
        (None, None) => unreachable!("a source is either mapped or forwarded"),
    };
    let command = match scryer_transcode_command::translate(
        pass.spec,
        &dialect,
        &pass_context(input, pass.capabilities, &devices, &names, fork),
    ) {
        Ok(command) => command,
        Err(refused) => return refused_end(refused),
    };
    sink.command_built(&command.shown).await;

    let stop = CancellationToken::new();
    let watching = stop.clone();
    let mut cancel_watch = cancel.clone();
    let _cancel_relay = super::executor::AbortOnDrop::spawn(async move {
        if cancel_watch.wait_for(|cancelled| *cancelled).await.is_ok() {
            watching.cancel();
        }
    });
    if !wait_for_room(sink, &stop).await {
        return cancelled_end(used, String::new());
    }
    let pieces = Pieces::new(pass.pieces_dir, pass.run);
    let side_part = pieces.part(None);
    let side_writer: Box<dyn tokio::io::AsyncWrite + Send + Unpin> = if command.stdout {
        match pieces.create(&side_part).await {
            Ok(file) => Box::new(file),
            Err(error) => {
                return simple_end(
                    TranscodePassOutcome::Failed,
                    PassEnd::PassUploadFailed.code(),
                    format!("could not create the side stream's piece file: {error}"),
                );
            }
        }
    } else {
        Box::new(tokio::io::sink())
    };

    let mut argv = vec![host.ffmpeg_path.clone()];
    argv.extend(command.argv.iter().cloned());
    let watch = Arc::new(PassWatch::default());
    let started = RemoteFfmpeg::start(
        session,
        RemoteRun {
            run_dir: &run_dir,
            pid_file: &pid_file,
            argv: &argv,
            grace: limits.grace,
            quiet: limits.quiet,
            stop_margin: limits.stop_margin,
        },
        SideSink {
            writer: side_writer,
            scan_attachments: command.attachments,
        },
        Arc::clone(&watch),
        RemoteFfmpegOptions {
            heartbeat: limits.heartbeat,
            dialect: Some(dialect),
            ..RemoteFfmpegOptions::default()
        },
    )
    .await;
    let mut running = match started {
        Ok(running) => running,
        Err(failure) => {
            pieces.discard(&side_part).await;
            let reason = failure.reason();
            return not_held(reason, failure.message, probe_hold(reason));
        }
    };
    if let Some(forward) = forward {
        running.hold_forward(forward);
    }
    // The log is read from the report's tail; nothing waits on its lines.
    drop(running.take_log_lines());

    let stopper = running.stopper();
    let (exited_tx, exited_rx) = watch::channel(false);
    let abort = CancellationToken::new();
    let pulls_done = CancellationToken::new();
    let puller = SegmentPuller {
        session,
        run_dir: &run_dir,
        scratch_dir: &host.scratch_dir,
        pieces: &pieces,
        sink,
        watch: &watch,
        limits,
        abort: &abort,
    };
    let main = async {
        let finish = running.finish();
        tokio::pin!(finish);
        let mut tick = tokio::time::interval(TICK);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let served = || counters.served.load(Ordering::Relaxed);
        let mut stall = Stall::new(
            watch.activity(served()),
            std::time::Instant::now(),
            limits.stall,
        );
        let mut stopped_by = None;
        let mut reported = 0u64;
        let mut next_progress = Instant::now() + limits.progress_every;
        let report = loop {
            tokio::select! {
                biased;
                report = &mut finish => break report,
                () = stop.cancelled(), if stopped_by.is_none() => {
                    stopper.stop();
                    stopped_by = Some(Ended::Cancelled);
                }
                () = abort.cancelled(), if stopped_by.is_none() => {
                    stopper.stop();
                    stopped_by = Some(Ended::Aborted);
                }
                _ = tick.tick() => {
                    if stopped_by.is_none()
                        && stall.stalled(watch.activity(served()), std::time::Instant::now())
                    {
                        stopper.stop();
                        stopped_by = Some(Ended::Stalled);
                    }
                    if Instant::now() >= next_progress {
                        next_progress = Instant::now() + limits.progress_every;
                        let encoded = watch
                            .furthest()
                            .out_time_us
                            .and_then(|us| u64::try_from(us).ok());
                        if let Some(encoded) = encoded.filter(|us| *us != reported) {
                            reported = encoded;
                            sink.encoded_progress(encoded).await;
                        }
                    }
                }
            }
        };
        // A run that stopped early leaves its last segments where they are,
        // and so does one whose host no longer answers; one that ended by
        // itself has them brought back first.
        if stopped_by.is_some() || host_gone(&report.end) {
            abort.cancel();
        }
        exited_tx.send_replace(true);
        // ffmpeg has ended; a cancel still stops what is left, the last
        // segments being brought back or a wait for room in Scryer's scratch.
        if stopped_by.is_none() {
            tokio::select! {
                biased;
                () = pulls_done.cancelled() => {}
                () = stop.cancelled() => {
                    abort.cancel();
                    stopped_by = Some(Ended::Cancelled);
                }
            }
        }
        (report, stopped_by)
    };
    let pulling = async {
        let pulled = puller.run(exited_rx).await;
        pulls_done.cancel();
        pulled
    };
    let ((report, stopped_by), pulled) = tokio::join!(main, pulling);
    let report: RemoteFfmpegReport = report;

    let ended = stopped_by.unwrap_or(match &report.end {
        RemoteFfmpegEnd::Finished => Ended::Exited {
            success: true,
            code: Some(0),
        },
        RemoteFfmpegEnd::Cancelled { .. } => Ended::Cancelled,
        RemoteFfmpegEnd::SideWriteFailed { .. } => Ended::Aborted,
        RemoteFfmpegEnd::Failed(failure) => match &failure.kind {
            SshFailureKind::ExitStatus { code } => Ended::Exited {
                success: false,
                code: i32::try_from(*code).ok(),
            },
            SshFailureKind::Signal { .. } => Ended::Exited {
                success: false,
                code: None,
            },
            _ => Ended::WaitFailed(io::ErrorKind::ConnectionAborted),
        },
    });
    let around = Around {
        scratch_low: matches!(pulled, Err(PullFailure::ScratchLow(..))),
        upload_failed: pulled.is_err() && !matches!(pulled, Err(PullFailure::ScratchLow(..)))
            || report.side.write_failed.is_some(),
        source_failed: counters.read_failed.load(Ordering::Relaxed),
    };
    let (pass_end, note) = end_of(ended, around, limits.stall);

    let mut detail = report.stderr_tail.clone();
    detail.push_str(&note);
    let mut hold = None;
    let mut crash_facts = Vec::new();
    // The host gave no answer while segments were brought back: it is gone
    // even when ffmpeg's exit had already arrived.
    let pull_lost = matches!(pulled, Err(PullFailure::Host { lost: true, .. }));
    let end_gone = host_gone(&report.end);
    let gone = end_gone || pull_lost;
    // ffmpeg's own failure, reported by the host before it stopped answering,
    // stays the pass's end.
    let own_failure =
        stopped_by.is_none() && !end_gone && matches!(report.end, RemoteFfmpegEnd::Failed(_));
    // A run Scryer stopped for a stall or a failed host step, whose exit the
    // host never reported, or one whose segments could not be brought back
    // because the host gave no answer: the host stopped answering, which is
    // what stalled the pass or failed the step.
    let lost = gone && stopped_by != Some(Ended::Cancelled) && !own_failure;
    let mut outcome = match pass_end {
        PassEnd::PassDone => TranscodePassOutcome::Done,
        PassEnd::PassCancelled => TranscodePassOutcome::Cancelled,
        _ => TranscodePassOutcome::Failed,
    };
    let mut code = pass_end.code().to_string();
    if lost {
        // The connection went, not the pass: the job starts again as a new
        // run, on this host once it answers a probe again.
        let reason = match &report.end {
            RemoteFfmpegEnd::Failed(_) if end_gone => report.end.reason(),
            _ => refusal::CONNECTION_LOST,
        };
        outcome = TranscodePassOutcome::NotHeld;
        code = reason.to_string();
        hold = Some(probe_hold(reason));
        if stopped_by.is_some() || pull_lost {
            detail = report.stderr_tail.clone();
            detail.push_str("the host stopped answering\n");
        }
    } else if gone {
        // Cancelled or failed by itself, and the host stopped answering: it
        // is probed before its next job.
        hold = Some(probe_hold(refusal::CONNECTION_LOST));
    } else if let Err(PullFailure::ScratchLow(space, floor)) = &pulled {
        code = refusal::RUN_SCRATCH_FULL.to_string();
        hold = Some(scratch_low(*space, *floor));
    } else if pass_end == PassEnd::PassStalled {
        code = refusal::RUN_STALLED.to_string();
    } else if let RemoteFfmpegEnd::Failed(failure) = &report.end
        && let SshFailureKind::Signal { signal, .. } = &failure.kind
        && own_failure
        && pass_end == PassEnd::PassFfmpegFailed
        && jobs_refusal::CRASH_SIGNALS.contains(&signal.as_str())
    {
        // The host's supervisor raises ffmpeg's own signal again, so the
        // channel names it: a crash fails the job at once.
        code = jobs_refusal::FFMPEG_CRASHED.to_string();
        crash_facts = vec![RefusalFact::new(jobs_refusal::SIGNAL_FACT, signal.clone())];
    } else if let RemoteFfmpegEnd::Failed(failure) = &report.end
        && matches!(failure.kind, SshFailureKind::ExitStatus { .. })
        && own_failure
        && pass_end == PassEnd::PassFfmpegFailed
        && let Some(reason) = watch
            .fault
            .get()
            .copied()
            .and_then(jobs_refusal::for_ffmpeg_fault)
    {
        // ffmpeg exited after naming a fault every run of the source would
        // hit; the host itself is fine, so it is not probed again.
        code = reason.to_string();
    } else if let RemoteFfmpegEnd::Failed(failure) = &report.end
        && matches!(failure.kind, SshFailureKind::ExitStatus { .. })
        && stopped_by.is_none()
        && watch.progress_advances.load(Ordering::Relaxed) == 0
        && report.side.bytes == 0
        && watch.segments_up.load(Ordering::Relaxed) == 0
    {
        // ffmpeg stopped before it did any work: an option or an encoder
        // the host's ffmpeg no longer has. The host is probed again before
        // its next job.
        hold = Some(probe_hold(report.end.reason()));
    }

    // ffmpeg's own exit status, when the host reported one.
    let exit_code = match &report.end {
        RemoteFfmpegEnd::Failed(failure) => match failure.kind {
            SshFailureKind::ExitStatus { code } => i32::try_from(code).ok(),
            _ => None,
        },
        _ => None,
    };
    let mut attachments = None;
    if outcome == TranscodePassOutcome::Done && command.stdout {
        match pieces
            .commit(
                &side_part,
                None,
                Some((report.side.bytes, report.side.crc64)),
                sink,
            )
            .await
        {
            Ok(_) => attachments = report.side.attachments,
            Err(why) => {
                outcome = TranscodePassOutcome::Failed;
                code = PassEnd::PassUploadFailed.code().to_string();
                detail.push_str(&format!("the side stream could not be kept: {why}\n"));
            }
        }
    } else if pass.spec.kind == scryer_transcode_command::PassKind::Remux || report.side.bytes == 0
    {
        pieces.discard(&side_part).await;
    }
    // Any other stopped run's side stream stays for the job's next run to
    // go on from; the job's end clears it by its name.
    if !gone {
        finish_run_dir(session, &run_dir).await;
    }

    SshPassResult {
        end: TranscodePassEnd {
            ran: None,
            outcome,
            code,
            facts: hold
                .as_ref()
                .filter(|_| outcome == TranscodePassOutcome::NotHeld)
                .map(|hold| hold.facts.clone())
                .unwrap_or(crash_facts),
            guard: None,
            detail,
            source: Some(used),
            attachments,
            guard_filter: None,
            guard_stream: None,
            exit_code,
        },
        hold,
        forward: opened_forward.then_some(Ok(())),
    }
}

/// The run's end did not come from the host: its connection or channel went,
/// or it was stopped and the exit never arrived.
fn host_gone(end: &RemoteFfmpegEnd) -> bool {
    match end {
        RemoteFfmpegEnd::Finished => false,
        RemoteFfmpegEnd::Cancelled { confirmed }
        | RemoteFfmpegEnd::SideWriteFailed { confirmed, .. } => !confirmed,
        RemoteFfmpegEnd::Failed(failure) => !matches!(
            failure.kind,
            SshFailureKind::ExitStatus { .. } | SshFailureKind::Signal { .. }
        ),
    }
}

pub(crate) fn refused_end(refused: scryer_transcode_command::Refusal) -> SshPassResult {
    SshPassResult {
        end: TranscodePassEnd {
            ran: None,
            outcome: TranscodePassOutcome::Refused,
            code: PassEnd::PassRefused.code().to_string(),
            facts: Vec::new(),
            guard: Some(refused.code.to_string()),
            detail: refused.detail,
            source: None,
            attachments: None,
            guard_filter: refused.filter,
            guard_stream: refused.stream,
            exit_code: None,
        },
        hold: None,
        forward: None,
    }
}

pub(crate) fn cancelled_end(used: TranscodeSourceUse, detail: String) -> SshPassResult {
    SshPassResult {
        end: TranscodePassEnd {
            ran: None,
            outcome: TranscodePassOutcome::Cancelled,
            code: PassEnd::PassCancelled.code().to_string(),
            facts: Vec::new(),
            guard: None,
            detail,
            source: Some(used),
            attachments: None,
            guard_filter: None,
            guard_stream: None,
            exit_code: None,
        },
        hold: None,
        forward: None,
    }
}

/// Remove what the pass left in its run folder, by exact name, then the
/// folder's marker and the folder if that left it empty. Up to four
/// commands; failures are logged, and the next run of the job, or the next
/// probe of the host once the job has ended, removes what is left.
async fn finish_run_dir(session: &SshHostSession, run_dir: &str) {
    let left = match host_ops::list_run_dir(session, run_dir).await {
        Ok(Some(left)) => left,
        Ok(None) => return,
        Err(error) => {
            tracing::debug!(
                run_dir,
                reason = error.reason(),
                "could not list an SSH run folder"
            );
            return;
        }
    };
    if let Err(error) = host_ops::remove_pass_files(session, run_dir, &left).await {
        tracing::debug!(
            run_dir,
            reason = error.reason(),
            "could not remove an SSH pass's files"
        );
        return;
    }
    // The marker goes only when nothing but the pass's files was there, so
    // a folder that keeps something else keeps the proof of who made it.
    let only_ours = left
        .iter()
        .all(|name| name == host_ops::RUN_MARKER_NAME || host_ops::is_pass_file(name));
    if !only_ours {
        return;
    }
    if left.iter().any(|name| name == host_ops::RUN_MARKER_NAME)
        && let Err(error) = host_ops::remove_run_marker(session, run_dir).await
    {
        tracing::debug!(
            run_dir,
            reason = error.reason(),
            "could not remove an SSH run folder's marker"
        );
        return;
    }
    if let Err(error) = host_ops::remove_run_dir(session, run_dir).await {
        tracing::debug!(
            run_dir,
            reason = error.reason(),
            "could not remove an SSH run folder"
        );
    }
}

/// Piece files of one run in the job's folder in Scryer's scratch. Only the
/// files this run creates are ever deleted, each by its exact path.
pub(crate) struct Pieces {
    dir: PathBuf,
    run: u32,
}

impl Pieces {
    pub(crate) fn new(dir: &Path, run: u32) -> Self {
        Self {
            dir: dir.to_path_buf(),
            run,
        }
    }

    /// The part file of the side stream (`None`) or of a segment, named as
    /// the link names its uploads.
    pub(crate) fn part(&self, segment: Option<u32>) -> PathBuf {
        let name = match segment {
            Some(index) => format!("r{}-v{index}", self.run),
            None => format!("r{}-side", self.run),
        };
        self.dir.join(format!("{name}.part"))
    }

    pub(crate) async fn create(&self, path: &Path) -> io::Result<tokio::fs::File> {
        let disk = Disk::process();
        disk.create_dir(self.dir.clone(), Parents::Create).await?;
        Ok(disk.open(path, Open::create()).await?)
    }

    /// Delete a part file this run created.
    pub(crate) async fn discard(&self, path: &Path) {
        if let Err(error) = Disk::process().remove(path, Remove::File).await {
            tracing::warn!(path = %path.display(), reason = error.reason(), error = %error, "could not delete an SSH pass's piece file");
        }
    }

    /// Check a written part file's size, sync it, rename it to its piece
    /// name and record it. A piece the job does not take is deleted.
    ///
    /// `sent` is the size and CRC64-NVMe the bytes had as they arrived, when
    /// they crossed a stream Scryer read; the piece must hold that many
    /// bytes. A piece Scryer's own ffmpeg wrote into the job's folder has
    /// none, and its size is what the file holds. Returns the size kept.
    pub(crate) async fn commit(
        &self,
        part: &Path,
        segment: Option<u32>,
        sent: Option<(u64, u64)>,
        sink: &dyn SshPassSink,
    ) -> Result<u64, String> {
        let checked = async {
            let disk = Disk::process();
            let file = disk.open(part, Open::write_existing()).await?;
            let len = file.metadata().await?.len();
            if let Some((size, _)) = sent
                && len != size
            {
                return Err(io::Error::other(format!(
                    "the piece holds {len} bytes, not {size}"
                )));
            }
            // A piece is kept only when the disk confirms it is stored.
            disk.finish(part, file).await?.required()?;
            Ok(len)
        }
        .await;
        let size = match checked {
            Ok(len) => len,
            Err(error) => {
                self.discard(part).await;
                return Err(error.to_string());
            }
        };
        let piece_path = part.with_extension("mkv");
        // The piece name is this run's own: a piece an earlier attempt left
        // under it is replaced.
        if let Err(error) = Disk::process().move_replacing(part, &piece_path).await {
            self.discard(part).await;
            return Err(error.to_string());
        }
        let piece = TranscodePiece {
            run: self.run,
            segment,
            path: piece_path.to_string_lossy().into_owned(),
            size,
            crc: sent.map(|(_, crc)| crc),
            item: None,
        };
        if sink.record_piece(piece).await {
            Ok(size)
        } else {
            self.discard(&piece_path).await;
            Err("the job no longer takes this run's pieces".to_string())
        }
    }
}

/// Why bringing segments back stopped the pass.
#[derive(Clone, Debug)]
enum PullFailure {
    /// The host's scratch fell below the floor.
    ScratchLow(host_ops::HostSpace, u64),
    /// A host command failed. `lost` when the host gave no answer at all: the
    /// command timed out or its connection went.
    Host { reason: &'static str, lost: bool },
    /// Writing or keeping a piece failed on Scryer's side.
    Piece(String),
    /// The pass was stopped first.
    Stopped,
}

fn host_failure(error: &HostStepError) -> PullFailure {
    let lost = match error {
        HostStepError::TimedOut => true,
        HostStepError::Failed(failure) => !matches!(
            failure.kind,
            SshFailureKind::ExitStatus { .. } | SshFailureKind::Signal { .. }
        ),
        HostStepError::TooLarge | HostStepError::Unreadable => false,
    };
    PullFailure::Host {
        reason: error.reason(),
        lost,
    }
}

/// Brings closed segments back while ffmpeg runs, and the rest once it has
/// exited.
struct SegmentPuller<'a> {
    session: &'a SshHostSession,
    run_dir: &'a str,
    scratch_dir: &'a str,
    pieces: &'a Pieces,
    sink: &'a dyn SshPassSink,
    watch: &'a PassWatch,
    limits: SshPassLimits,
    abort: &'a CancellationToken,
}

impl SegmentPuller<'_> {
    async fn run(&self, mut exited: watch::Receiver<bool>) -> Result<(), PullFailure> {
        let result = self.pull_all(&mut exited).await;
        if result.is_err() {
            self.abort.cancel();
        }
        result
    }

    /// A host command, given up when the pass is stopped: a host that no
    /// longer answers would hold it for the command's whole time bound.
    async fn step<T>(&self, work: impl Future<Output = T>) -> Result<T, PullFailure> {
        tokio::select! {
            biased;
            done = work => Ok(done),
            () = self.abort.cancelled() => Err(PullFailure::Stopped),
        }
    }

    async fn pull_all(&self, exited: &mut watch::Receiver<bool>) -> Result<(), PullFailure> {
        let mut pulled = BTreeSet::new();
        let mut next_space = Instant::now() + self.limits.space_every;
        loop {
            if self.abort.is_cancelled() {
                return Err(PullFailure::Stopped);
            }
            let last_look = *exited.borrow_and_update();
            let list = self
                .step(host_ops::read_segment_list(self.session, self.run_dir))
                .await?
                .map_err(|error| host_failure(&error))?;
            if let Some(csv) = list {
                for name in closed_segments(&csv) {
                    let Some(index) = segment_index(name) else {
                        continue;
                    };
                    if pulled.contains(&index) {
                        continue;
                    }
                    self.pull_one(index, name).await?;
                    pulled.insert(index);
                }
            }
            if last_look {
                return Ok(());
            }
            if Instant::now() >= next_space {
                next_space = Instant::now() + self.limits.space_every;
                let space = self
                    .step(host_ops::scratch_space(self.session, self.scratch_dir))
                    .await?
                    .map_err(|error| host_failure(&error))?;
                self.watch
                    .scratch_now
                    .store(space.free_bytes, Ordering::Relaxed);
                let floor = self
                    .sink
                    .scratch_floor()
                    .unwrap_or(self.limits.scratch_floor);
                if space.free_bytes < floor {
                    self.watch.scratch_low.store(true, Ordering::Relaxed);
                    return Err(PullFailure::ScratchLow(space, floor));
                }
            }
            tokio::select! {
                () = tokio::time::sleep(self.limits.poll) => {}
                _ = exited.changed() => {}
                () = self.abort.cancelled() => return Err(PullFailure::Stopped),
            }
        }
    }

    /// Bring one closed segment back, keep it, then remove it on the host.
    async fn pull_one(&self, index: u32, name: &str) -> Result<(), PullFailure> {
        if !wait_for_room(self.sink, self.abort).await {
            return Err(PullFailure::Stopped);
        }
        let part = self.pieces.part(Some(index));
        let mut file = self
            .pieces
            .create(&part)
            .await
            .map_err(|error| PullFailure::Piece(error.to_string()))?;
        let pulled = self
            .step(host_ops::pull_file(
                self.session,
                self.run_dir,
                name,
                &mut file,
                self.limits.stall,
            ))
            .await;
        let shut = file.shutdown().await;
        drop(file);
        let pulled = match pulled {
            Ok(pulled) => pulled,
            Err(stopped) => {
                self.pieces.discard(&part).await;
                return Err(stopped);
            }
        };
        let pulled = match (pulled, shut) {
            (Ok(pulled), Ok(())) => pulled,
            (Err(PullError::Host(error)), _) => {
                self.pieces.discard(&part).await;
                return Err(host_failure(&error));
            }
            (Err(PullError::Write(kind)), _) => {
                self.pieces.discard(&part).await;
                return Err(PullFailure::Piece(format!("{kind:?}")));
            }
            (Ok(_), Err(error)) => {
                self.pieces.discard(&part).await;
                return Err(PullFailure::Piece(error.to_string()));
            }
        };
        self.pieces
            .commit(
                &part,
                Some(index),
                Some((pulled.bytes, pulled.crc64)),
                self.sink,
            )
            .await
            .map_err(PullFailure::Piece)?;
        self.watch
            .segments_up
            .fetch_add(pulled.bytes, Ordering::Relaxed);
        let name = [name.to_string()];
        self.step(host_ops::remove_pass_files(
            self.session,
            self.run_dir,
            &name,
        ))
        .await?
        .map_err(|error| host_failure(&error))
    }
}

impl std::fmt::Display for PullFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ScratchLow(space, _) => {
                write!(f, "the host's scratch has {} bytes free", space.free_bytes)
            }
            Self::Host { reason, .. } => write!(f, "a command on the host failed ({reason})"),
            Self::Piece(why) => write!(f, "a piece could not be kept: {why}"),
            Self::Stopped => write!(f, "the pass was stopped"),
        }
    }
}

/// The segment list's name, for the cleanup's exact-name filter.
pub const RUN_SEGMENT_LIST: &str = SEGMENT_LIST;
