//! One pass of a transcode job on Scryer's own machine.
//!
//! ffmpeg reads the source where Scryer stores it, by its path: no link, no
//! storage mapping and no proof of the file are involved. It runs in the
//! run's folder inside the job's folder in Scryer's scratch
//! (`<scratch>/<job id>/run-<run>`), at a lower priority than Scryer, with
//! the executor's thread setting already in its pass. Each segment it closes
//! is moved into the job's folder as the run's piece file, checked and
//! recorded on the job; the side stream is written straight into its piece
//! file there.
//!
//! The pass is watched as the worker watches its own, through the same
//! code: a stall or Scryer's scratch falling below its floor stops it, and
//! its end is named with the link's [`end_of`].
//!
//! Files: a run writes only in its own folder and the job's piece files it
//! names, and removes only names Scryer builds there: the segments, the
//! segment list and its own piece files, each by its exact name, then the
//! run's folder with a plain directory removal that fails on anything else
//! left in it. Run folders an earlier, interrupted run of the job left are
//! cleared the same way before ffmpeg starts.

use std::io;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::atomic::Ordering;
use std::time::Duration;

use scryer_transcode_command::segments::segment_index;
use scryer_transcode_command::translate::SEGMENT_LIST;
use scryer_transcode_command::{Dialect, FfmpegRelease, ForkLevel, Input, Os, PassSpec};
use scryer_transcode_link::messages::PassEnd;
use scryer_transcode_link::pass::{Around, Ended, PassWatch, end_of};
use scryer_transcode_run::process::{self, StartError};
use scryer_transcode_run::segments::{
    SegmentSite, SegmentWatch, TakeError, TakeResult, dir_bytes, watch_segments,
};
use scryer_transcode_run::side::copy_side;
use scryer_transcode_run::stderr::{LineCut, read_log};
use scryer_transcode_run::supervise::{PassProcess, Supervision, supervise};
use tokio::sync::watch;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use super::refusal;
use crate::RefusalFact;
use crate::disk::{Disk, FileInFolderRemoval, FolderFilesRemoval, Parents, Remove, reason};
use crate::transcoding::jobs::refusal as jobs_refusal;
use crate::transcoding::jobs::{TranscodePassEnd, TranscodePassOutcome, TranscodeSource};
use crate::transcoding::ssh_hosts::executor::AbortOnDrop;
use crate::transcoding::ssh_hosts::run::{
    HostHold, ListedNames, Pieces, SshPassSink, cancelled_end, pass_context, refused_end,
    simple_end, wait_for_room,
};
use crate::transcoding::ssh_hosts::source_server::SourceServer;
use crate::transcoding::workers::capabilities::WorkerCapabilities;

/// How long a pass may do no work before it is stopped, as the worker's.
pub const DEFAULT_STALL: Duration = Duration::from_secs(120);
/// How often the segment list is read while ffmpeg runs, as the worker's.
pub const DEFAULT_POLL: Duration = Duration::from_secs(5);
/// How often Scryer's scratch free space is read while ffmpeg runs.
pub const DEFAULT_SPACE_EVERY: Duration = Duration::from_secs(60);
/// How often the pass's encoded time is reported as the job's progress.
pub const DEFAULT_PROGRESS_EVERY: Duration = Duration::from_secs(5);
/// How long a stopped ffmpeg is waited for before the run ends without it.
pub const DEFAULT_STOP_WAIT: Duration = Duration::from_secs(30);
/// The longest line of ffmpeg's log kept; the rest of a longer one is
/// dropped.
const LOG_LINE: usize = 4096;
/// The start of a run folder's name in the job's folder.
pub const RUN_DIR_PREFIX: &str = "run-";

/// One pass to run.
pub struct LocalPass<'a> {
    /// The managed ffmpeg.
    pub ffmpeg: &'a Path,
    pub job_id: &'a str,
    pub run: u32,
    pub spec: &'a PassSpec,
    /// The source, where Scryer stores it.
    pub source: &'a TranscodeSource,
    /// Scryer's transcode scratch folder.
    pub scratch: &'a Path,
    /// The first line the ffmpeg printed for `-version` at its last probe.
    pub ffmpeg_version: Option<&'a str>,
    /// What the ffmpeg listed at its last probe.
    pub capabilities: Option<&'a WorkerCapabilities>,
}

/// Bounds and intervals of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalPassLimits {
    pub stall: Duration,
    pub poll: Duration,
    pub space_every: Duration,
    pub progress_every: Duration,
    /// Below this many free bytes in Scryer's scratch a running pass is
    /// stopped (0: no floor).
    pub scratch_floor: u64,
    /// How long a stopped ffmpeg is waited for; one still there after it is
    /// handed back in [`LocalPassResult::lingering`].
    pub stop_wait: Duration,
    /// Set by a test: stopping ffmpeg sends it nothing, as a kill that does
    /// not take on a process stuck in the kernel.
    #[cfg(test)]
    pub kill_ignored: bool,
}

impl Default for LocalPassLimits {
    fn default() -> Self {
        Self {
            stall: DEFAULT_STALL,
            poll: DEFAULT_POLL,
            space_every: DEFAULT_SPACE_EVERY,
            progress_every: DEFAULT_PROGRESS_EVERY,
            scratch_floor: crate::transcoding::jobs::SCRATCH_FREE_FLOOR,
            stop_wait: DEFAULT_STOP_WAIT,
            #[cfg(test)]
            kill_ignored: false,
        }
    }
}

/// How a run ended, and whether the executor is held from its next job.
#[derive(Debug)]
pub struct LocalPassResult {
    pub end: TranscodePassEnd,
    pub hold: Option<HostHold>,
    /// The ffmpeg that was told to stop and had not ended
    /// [`LocalPassLimits::stop_wait`] later; the executor takes no other run
    /// until it has.
    pub lingering: Option<tokio::process::Child>,
}

/// Reads Scryer's scratch free space.
pub trait ScratchSpace: Send + Sync {
    /// The free bytes on the scratch's volume; `None` when they cannot be
    /// read.
    fn free_bytes(&self, scratch: &Path) -> impl Future<Output = Option<u64>> + Send;
}

/// A run that could not start: the job goes back to the queue, and the
/// executor is held.
fn not_held(reason: &'static str, detail: String, until_probe: bool) -> LocalPassResult {
    let mut end = simple_end(TranscodePassOutcome::NotHeld, reason, detail).end;
    end.facts = Vec::new();
    LocalPassResult {
        end,
        hold: Some(HostHold {
            reason,
            facts: Vec::new(),
            until_probe,
        }),
        lingering: None,
    }
}

fn plain(end: TranscodePassEnd) -> LocalPassResult {
    LocalPassResult {
        end,
        hold: None,
        lingering: None,
    }
}

/// Where the local ffmpeg reads a pass's source: the file where Scryer
/// stores it, or, for a source of extents, a server on the loopback
/// address that serves them as one source for as long as this is kept.
pub(crate) enum LocalInput {
    File(String),
    Served {
        url: String,
        _server: AbortOnDrop<()>,
    },
}

impl LocalInput {
    #[allow(clippy::result_large_err)]
    pub(crate) async fn open(source: &TranscodeSource) -> Result<Self, LocalPassResult> {
        if let TranscodeSource::File { path, .. } = source {
            return match path.to_str() {
                Some(path) => Ok(Self::File(path.to_string())),
                None => Err(plain(
                    simple_end(
                        TranscodePassOutcome::Failed,
                        refusal::SOURCE_PATH_UNUSABLE,
                        "the source's path is not valid UTF-8".to_string(),
                    )
                    .end,
                )),
            };
        }
        let server = SourceServer::for_source(source).map_err(|error| {
            plain(
                simple_end(
                    TranscodePassOutcome::Failed,
                    jobs_refusal::SOURCE_UNREADABLE,
                    error.to_string(),
                )
                .end,
            )
        })?;
        let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
            .await
            .and_then(|listener| Ok((listener.local_addr()?.port(), listener)));
        let (port, listener) = listener.map_err(|error| {
            not_held(
                refusal::START_FAILED,
                format!(
                    "could not serve the source on the loopback address: {:?}",
                    error.kind()
                ),
                false,
            )
        })?;
        let serving = AbortOnDrop::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let server = server.clone();
                tokio::spawn(async move { server.serve(stream).await });
            }
        });
        Ok(Self::Served {
            url: SourceServer::url(port),
            _server: serving,
        })
    }

    fn input(&self) -> Input<'_> {
        match self {
            Self::File(path) => Input::File(path),
            Self::Served { url, .. } => Input::Link(url),
        }
    }
}

/// The run's folder in the job's folder.
pub fn run_dir(job_dir: &Path, run: u32) -> PathBuf {
    job_dir.join(format!("{RUN_DIR_PREFIX}{run}"))
}

/// Run one pass. `cancel` turning `true` stops it.
pub async fn run_local_pass<S: ScratchSpace>(
    pass: LocalPass<'_>,
    limits: LocalPassLimits,
    sink: &dyn SshPassSink,
    space: &S,
    cancel: watch::Receiver<bool>,
) -> LocalPassResult {
    if !crate::transcoding::ssh_hosts::host_ops::plain_job_id(pass.job_id) {
        return plain(
            simple_end(
                TranscodePassOutcome::Failed,
                refusal::RUN_DIR_UNUSABLE,
                "the job's id cannot name a run folder".to_string(),
            )
            .end,
        );
    }
    let input = match LocalInput::open(pass.source).await {
        Ok(input) => input,
        Err(result) => return result,
    };

    // The pass is checked before anything is written.
    let names = ListedNames::of(pass.capabilities);
    let devices = std::collections::HashMap::new();
    let dialect = match Dialect::for_build(
        pass.ffmpeg_version
            .and_then(FfmpegRelease::from_version_line),
        Os::this_build(),
    ) {
        Ok(dialect) => dialect,
        Err(refused) => return plain(refused_end(refused).end),
    };
    let command = match scryer_transcode_command::translate(
        pass.spec,
        &dialect,
        &pass_context(
            input.input(),
            pass.capabilities,
            &devices,
            &names,
            pass.ffmpeg_version.and_then(ForkLevel::from_version_line),
        ),
    ) {
        Ok(command) => command,
        Err(refused) => return plain(refused_end(refused).end),
    };
    sink.command_built(&command.shown).await;

    let stop = CancellationToken::new();
    let watching = stop.clone();
    let mut cancel_watch = cancel.clone();
    let _cancel_relay = crate::transcoding::ssh_hosts::executor::AbortOnDrop::spawn(async move {
        if cancel_watch.wait_for(|cancelled| *cancelled).await.is_ok() {
            watching.cancel();
        }
    });
    if !wait_for_room(sink, &stop).await {
        return plain(cancelled_end(no_source(), String::new()).end);
    }

    let job_dir = pass.scratch.join(pass.job_id);
    let dir = run_dir(&job_dir, pass.run);
    let prepared = {
        let (job_dir, dir) = (job_dir.clone(), dir.clone());
        tokio::task::spawn_blocking(move || prepare_run_dir(&job_dir, &dir)).await
    };
    match prepared {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            return not_held(
                refusal::RUN_DIR_UNUSABLE,
                format!("could not prepare the run's folder: {:?}", error.kind()),
                false,
            );
        }
        Err(_) => {
            return not_held(
                refusal::RUN_DIR_UNUSABLE,
                "could not prepare the run's folder".to_string(),
                false,
            );
        }
    }

    let pieces = Pieces::new(&job_dir, pass.run);
    let side_part = pieces.part(None);
    let side_writer: Box<dyn tokio::io::AsyncWrite + Send + Unpin> = if command.stdout {
        match pieces.create(&side_part).await {
            Ok(file) => Box::new(file),
            Err(error) => {
                finish_run_dir(&dir).await;
                return plain(
                    simple_end(
                        TranscodePassOutcome::Failed,
                        PassEnd::PassUploadFailed.code(),
                        format!("could not create the side stream's piece file: {error}"),
                    )
                    .end,
                );
            }
        }
    } else {
        Box::new(tokio::io::sink())
    };

    let mut cmd = process::ffmpeg_command(pass.ffmpeg);
    cmd.args(&command.argv)
        .current_dir(&dir)
        .stdout(if command.stdout {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stderr(Stdio::piped());
    process::lower_priority(&mut cmd);
    // ffmpeg ends with Scryer on Linux and Windows. macOS cannot tie it: an
    // ffmpeg a killed Scryer left behind reads its source and writes into
    // its run folder until it finishes or fails; the next run of the job
    // uses another folder and clears this one by exact names.
    let mut child = match process::start(&mut cmd) {
        Ok(child) => child,
        Err(error) => {
            pieces.discard(&side_part).await;
            finish_run_dir(&dir).await;
            let detail = match error {
                StartError::Spawn(error) => format!("could not start ffmpeg: {:?}", error.kind()),
                StartError::Tie(error) => {
                    format!("could not tie ffmpeg to Scryer: {:?}", error.kind())
                }
            };
            return not_held(refusal::START_FAILED, detail, true);
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let lingering = CancellationToken::new();
    let mut process = Watched {
        child,
        status: None,
        stop_wait: limits.stop_wait,
        lingering: lingering.clone(),
        #[cfg(test)]
        kill_ignored: limits.kill_ignored,
    };
    let watch = PassWatch::default();
    let abort = CancellationToken::new();
    let quit = CancellationToken::new();
    let stall = limits.stall.max(Duration::from_secs(1));
    let (side_failed, side_failed_rx) = watch::channel(None);

    // An ffmpeg that does not end when stopped can keep its pipes open: what
    // reads them gives up once it is known to linger, keeping what it read.
    let side = until_lingering(
        &lingering,
        copy_side(
            stdout,
            side_writer,
            command.attachments,
            &watch,
            &side_failed,
        ),
    );
    let site = LocalSegments {
        dir: &dir,
        scratch: pass.scratch,
        pieces: &pieces,
        sink,
        space,
        quit: &quit,
        space_every: limits.space_every,
        next_space: std::sync::Mutex::new(Instant::now()),
    };
    let segments = async {
        let how = SegmentWatch {
            list: command.segment_list,
            poll: limits.poll,
            floor_bytes: limits.scratch_floor,
        };
        let result = watch_segments(&site, how, &watch, &abort).await;
        if let Err(error) = &result {
            tracing::debug!(job_id = pass.job_id, run = pass.run, error = %error, "a local transcode pass could not keep a segment");
            abort.cancel();
        }
        result
    };
    let errors = until_lingering(&lingering, async {
        let Some(stderr) = stderr else {
            return String::new();
        };
        let (_, tail) = read_log(stderr, LineCut::Truncate(LOG_LINE), &watch, |line| {
            if let Some(fault) = dialect.fault(line) {
                let _ = watch.fault.set(fault);
            }
            let (level, text) = dialect.classify_log(line);
            if dialect.read_failed(level, &text) {
                watch.input_read_failed.store(true, Ordering::SeqCst);
            }
        })
        .await;
        tail
    });
    let main = async {
        let mut reported = 0u64;
        let mut next_progress = Instant::now() + limits.progress_every;
        supervise(
            &mut process,
            Supervision {
                cancel: &stop,
                abort: &abort,
                quit: &quit,
                watch: &watch,
                stall,
            },
            || watch.activity(0),
            || {
                if side_failed_rx.borrow().is_some() {
                    abort.cancel();
                }
                let mut due = None;
                if Instant::now() >= next_progress {
                    next_progress = Instant::now() + limits.progress_every;
                    due = watch
                        .furthest()
                        .out_time_us
                        .and_then(|us| u64::try_from(us).ok())
                        .filter(|us| *us != reported);
                    if let Some(us) = due {
                        reported = us;
                    }
                }
                async move {
                    if let Some(us) = due {
                        sink.encoded_progress(us).await;
                    }
                }
            },
        )
        .await
    };
    let (side, segments, tail, ended) = tokio::join!(side, segments, errors, main);
    let side = side.unwrap_or_default();
    let tail = tail.unwrap_or_default();
    let lingers = lingering.is_cancelled();

    let around = Around {
        scratch_low: watch.scratch_low.load(Ordering::SeqCst),
        upload_failed: segments.is_err() || side.write_failed.is_some(),
        source_failed: watch.input_read_failed.load(Ordering::SeqCst),
    };
    let exit_code = ended.exit_code();
    let did_work = watch.progress_advances.load(Ordering::Relaxed) > 0
        || side.bytes > 0
        || watch.segments_up.load(Ordering::Relaxed) > 0;
    let failed_at_once = matches!(ended, Ended::Exited { success: false, .. }) && !did_work;
    let (pass_end, note) = end_of(ended, around, stall);
    let mut detail = tail;
    detail.push_str(&note);
    let mut outcome = match pass_end {
        PassEnd::PassDone => TranscodePassOutcome::Done,
        PassEnd::PassCancelled => TranscodePassOutcome::Cancelled,
        _ => TranscodePassOutcome::Failed,
    };
    let mut code = pass_end.code().to_string();
    let mut facts = Vec::new();
    // ffmpeg's own end decided the pass, and a signal or a crash status
    // ended it rather than an exit: the job layer fails the job at once.
    if pass_end == PassEnd::PassFfmpegFailed
        && let Some(crash) = process.status.as_ref().and_then(crash_of)
    {
        code = jobs_refusal::FFMPEG_CRASHED.to_string();
        facts = crash;
    }
    // ffmpeg exited after naming a fault every run of the source would hit;
    // the executor itself is fine, so it is not held for a probe.
    let fault = (code == PassEnd::PassFfmpegFailed.code())
        .then(|| {
            watch
                .fault
                .get()
                .copied()
                .and_then(jobs_refusal::for_ffmpeg_fault)
        })
        .flatten();
    if let Some(reason) = fault {
        code = reason.to_string();
    }
    if lingers {
        // The run ends without its ffmpeg. A cancel stays a cancel; any
        // other end is named by the ffmpeg that would not stop.
        if outcome != TranscodePassOutcome::Cancelled {
            outcome = TranscodePassOutcome::Failed;
            code = refusal::STOP_TIMED_OUT.to_string();
            facts = Vec::new();
        }
        detail.push_str(&format!(
            "ffmpeg had not ended {}s after it was told to stop\n",
            limits.stop_wait.as_secs()
        ));
    }
    let hold = if pass_end == PassEnd::PassScratchLow {
        Some(HostHold {
            reason: PassEnd::PassScratchLow.code(),
            facts: Vec::new(),
            until_probe: false,
        })
    } else if failed_at_once && fault.is_none() {
        // ffmpeg stopped before it did any work: an option or an encoder it
        // no longer has. It is probed again before its next job.
        Some(HostHold {
            reason: PassEnd::PassFfmpegFailed.code(),
            facts: Vec::new(),
            until_probe: true,
        })
    } else {
        None
    };

    let mut attachments = None;
    if outcome == TranscodePassOutcome::Done && command.stdout {
        match pieces
            .commit(&side_part, None, Some((side.bytes, side.crc64)), sink)
            .await
        {
            Ok(_) => attachments = side.attachments,
            Err(why) => {
                outcome = TranscodePassOutcome::Failed;
                code = PassEnd::PassUploadFailed.code().to_string();
                detail.push_str(&format!("the side stream could not be kept: {why}\n"));
            }
        }
    } else if pass.spec.kind == scryer_transcode_command::PassKind::Remux || side.bytes == 0 {
        pieces.discard(&side_part).await;
    }
    // Any other stopped run's side stream stays for the job's next run to
    // go on from; the job's end clears it by its name.
    finish_run_dir(&dir).await;

    LocalPassResult {
        end: TranscodePassEnd {
            ran: None,
            outcome,
            code,
            facts,
            guard: None,
            detail,
            source: None,
            attachments,
            guard_filter: None,
            guard_stream: None,
            exit_code,
        },
        hold,
        lingering: lingers.then_some(process.child),
    }
}

/// `work`'s output, or `None` once `lingering` is cancelled first.
async fn until_lingering<T>(
    lingering: &CancellationToken,
    work: impl Future<Output = T>,
) -> Option<T> {
    tokio::select! {
        out = work => Some(out),
        () = lingering.cancelled() => None,
    }
}

/// The running ffmpeg, keeping how it ended: [`Ended`] keeps only its exit
/// code, which a signal leaves empty.
struct Watched {
    child: tokio::process::Child,
    status: Option<ExitStatus>,
    stop_wait: Duration,
    /// Cancelled when ffmpeg had not ended `stop_wait` after it was killed.
    lingering: CancellationToken,
    #[cfg(test)]
    kill_ignored: bool,
}

impl PassProcess for Watched {
    async fn wait(&mut self) -> io::Result<ExitStatus> {
        let waited = self.child.wait().await;
        if let Ok(status) = &waited {
            self.status = Some(*status);
        }
        waited
    }

    /// Kill ffmpeg and wait for it, for at most `stop_wait`: one stuck in
    /// the kernel (on a share that went away) cannot be reaped, and the run
    /// must still end.
    async fn stop(&mut self) {
        #[cfg(test)]
        let kill = !self.kill_ignored;
        #[cfg(not(test))]
        let kill = true;
        if kill {
            let _ = self.child.start_kill();
        }
        match tokio::time::timeout(self.stop_wait, self.child.wait()).await {
            Ok(Ok(status)) => self.status = Some(status),
            Ok(Err(_)) => {}
            Err(_) => self.lingering.cancel(),
        }
    }
}

/// The facts of a crash, when one of [`jobs_refusal::CRASH_SIGNALS`] or a
/// crash status ended ffmpeg: the signal's name on Unix, and nothing more
/// than the exit status already carried on Windows. A kill from outside is
/// not a crash.
fn crash_of(status: &ExitStatus) -> Option<Vec<RefusalFact>> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        let name = match status.signal()? {
            libc::SIGSEGV => "SEGV",
            libc::SIGILL => "ILL",
            libc::SIGABRT => "ABRT",
            libc::SIGBUS => "BUS",
            libc::SIGFPE => "FPE",
            libc::SIGSYS => "SYS",
            libc::SIGTRAP => "TRAP",
            _ => return None,
        };
        debug_assert!(jobs_refusal::CRASH_SIGNALS.contains(&name));
        Some(vec![RefusalFact::new(jobs_refusal::SIGNAL_FACT, name)])
    }
    #[cfg(windows)]
    {
        // NTSTATUS error values (0xC0000000 and up): an access violation, an
        // illegal instruction, a stack overrun or a fail-fast abort.
        status
            .code()
            .filter(|code| (*code as u32) & 0xC000_0000 == 0xC000_0000)
            .map(|_| Vec::new())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = status;
        None
    }
}

fn no_source() -> crate::transcoding::jobs::TranscodeSourceUse {
    crate::transcoding::jobs::TranscodeSourceUse {
        mode: crate::transcoding::jobs::TranscodeSourceMode::Unknown,
        fallback: None,
    }
}

/// Where a local pass's segments are, and what taking one means: moving it
/// into the job's folder as the run's piece and recording it.
struct LocalSegments<'a, S> {
    dir: &'a Path,
    scratch: &'a Path,
    pieces: &'a Pieces,
    sink: &'a dyn SshPassSink,
    space: &'a S,
    quit: &'a CancellationToken,
    space_every: Duration,
    next_space: std::sync::Mutex<Instant>,
}

impl<S: ScratchSpace> SegmentSite for LocalSegments<'_, S> {
    async fn read_list(&self, list: &str) -> String {
        Disk::process()
            .read_to_string(self.dir.join(list))
            .await
            .unwrap_or_default()
    }

    async fn take(&self, index: u32, name: &str) -> TakeResult<u64> {
        if self.quit.is_cancelled() {
            return Err(TakeError::msg("the pass was stopped"));
        }
        let part = self.pieces.part(Some(index));
        // Both lie in the job's folder: a rename, not a copy. The part name
        // is this run's own, so a part an earlier attempt left is replaced.
        Disk::process()
            .move_replacing(self.dir.join(name), part.clone())
            .await
            .map_err(io::Error::from)?;
        // ffmpeg wrote the segment here itself: no bytes crossed a stream
        // to be checked, so it is kept as it is stored.
        self.pieces
            .commit(&part, Some(index), None, self.sink)
            .await
            .map_err(|why| TakeError::msg(format!("a piece could not be kept: {why}")))
    }

    async fn measure(&self, free: bool) -> (u64, Option<u64>) {
        let dir = self.dir.to_path_buf();
        let now = tokio::task::spawn_blocking(move || dir_bytes(&dir))
            .await
            .unwrap_or(0);
        let due = free && {
            let mut next = self
                .next_space
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let due = Instant::now() >= *next;
            if due {
                *next = Instant::now() + self.space_every;
            }
            due
        };
        let free = if due {
            self.space.free_bytes(self.scratch).await
        } else {
            None
        };
        (now, free)
    }
}

/// A name a pass writes in its run folder.
pub fn is_pass_file(name: &str) -> bool {
    name == SEGMENT_LIST || segment_index(name).is_some()
}

/// The run number a run folder's name gives, when it is one.
pub(crate) fn run_of(name: &str) -> Option<u32> {
    let digits = name.strip_prefix(RUN_DIR_PREFIX)?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

/// An entry's own name, when it is text.
fn pass_name(path: &Path) -> Option<&str> {
    path.file_name().and_then(|name| name.to_str())
}

/// Make the job's folder and the run's folder, after clearing run folders
/// an earlier run of the job left. Blocking.
pub(crate) fn prepare_run_dir(job_dir: &Path, dir: &Path) -> io::Result<()> {
    let disk = Disk::process();
    disk.create_dir_blocking(job_dir, Parents::Create)?;
    // Names only: whether one is a folder is settled by the clearing
    // itself, which holds the name without following a link and keeps
    // anything else.
    let mut runs = Vec::new();
    disk.visit_blocking(job_dir, |entry| {
        if let Ok(entry) = entry
            && pass_name(entry.path()).is_some_and(|name| run_of(name).is_some())
        {
            runs.push(entry.into_path());
        }
        ControlFlow::Continue(())
    })?;
    for run in runs {
        clear_run_dir(&run);
    }
    Ok(disk.create_dir_blocking(dir, Parents::MustExist)?)
}

/// Remove what a pass left in a run folder, each file by its exact name,
/// then the folder when that left it empty. Anything else is kept, and so
/// is the folder; a link at the folder's name is never followed. Blocking;
/// failures are logged.
pub(crate) fn clear_run_dir(dir: &Path) {
    let disk = Disk::process();
    let mut names: Vec<std::ffi::OsString> = Vec::new();
    let listed = disk.visit_blocking(dir, |entry| {
        if let Ok(entry) = entry
            && let Some(name) = pass_name(entry.path()).filter(|name| is_pass_file(name))
        {
            names.push(name.into());
        }
        ControlFlow::Continue(())
    });
    match listed {
        Ok(()) => {}
        Err(error) if error.reason() == reason::DISK_PATH_MISSING => return,
        Err(error) => {
            tracing::debug!(dir = %dir.display(), reason = error.reason(), error = %error, "could not list a local transcode run folder");
            return;
        }
    }
    match disk.remove_files_in_folder_unfollowed_blocking(dir, &names) {
        FolderFilesRemoval::Held(outcomes) => {
            for (name, outcome) in names.iter().zip(outcomes) {
                if let FileInFolderRemoval::Failed(error) = outcome {
                    tracing::debug!(dir = %dir.display(), file = %name.to_string_lossy(), reason = error.reason(), error = %error, "could not remove a local transcode pass's file");
                }
            }
        }
        FolderFilesRemoval::NotFound => return,
        FolderFilesRemoval::Link | FolderFilesRemoval::NotAFolder => {
            tracing::debug!(dir = %dir.display(), "kept a local transcode run folder that is not a plain folder");
            return;
        }
        FolderFilesRemoval::Failed { error, .. } => {
            tracing::debug!(dir = %dir.display(), reason = error.reason(), error = %error, "could not open a local transcode run folder");
            return;
        }
    }
    if let Err(error) = disk.remove_blocking(dir, Remove::EmptyDir) {
        tracing::debug!(dir = %dir.display(), reason = error.reason(), error = %error, "kept a local transcode run folder that is not empty");
    }
}

async fn finish_run_dir(dir: &Path) {
    let dir = dir.to_path_buf();
    let _ = tokio::task::spawn_blocking(move || clear_run_dir(&dir)).await;
}
