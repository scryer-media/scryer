//! Running a pass's ffmpeg on an SSH host under a small supervisor.
//!
//! Closing an SSH channel does not end the command it ran: no terminal is
//! requested, so the server sends it no signal, and ffmpeg ignores `SIGPIPE`
//! and has no `SIGHUP` handler. A pass writing segments to files would keep
//! encoding after a cancel, a lost connection or a Scryer restart. So ffmpeg
//! never runs as the channel's own command. The channel runs
//! [`SUPERVISOR_SCRIPT`] with `sh -c`, which:
//!
//! - changes into the job's run folder (ffmpeg writes relative names there),
//! - starts ffmpeg in the background, at the lowest priority (`nice -n 19`)
//!   when the host has `nice`, with its standard input from `/dev/null`,
//! - records ffmpeg's pid, its start time and the run folder in the host's
//!   pid file (written whole, then renamed into place),
//! - ends ffmpeg (`TERM`, then `KILL` after a bounded grace) as soon as its
//!   own standard input reaches end-of-file, which is what a closed channel,
//!   a dead connection or a cancel produces,
//! - ends ffmpeg the same way when no line has arrived on its standard input
//!   for the quiet limit: a connection that stopped carrying bytes without
//!   closing never ends standard input, so the host would not learn that
//!   Scryer had gone,
//! - waits for ffmpeg and exits as it did.
//!
//! Scryer keeps the command's standard input open for the whole run and
//! writes one empty line to it at each heartbeat, nothing else. A cancel ends
//! standard input, waits for the real exit within a bound, and only then
//! closes the channel.
//!
//! Standard output is the pass's side stream, a binary Matroska stream: it
//! is copied byte for byte into a writer the caller gives, with
//! back-pressure, never split into lines and never dropped. Only standard
//! error is read as lines: ffmpeg's `-progress` report goes to the
//! [`PassWatch`], log lines go to a bounded tail kept for the failure record
//! and to a lossy line channel for whoever wants them.
//!
//! The connection carries the side stream, standard error and, for a pass
//! that reads its source over a forward, the source. A slow writer on
//! Scryer's side holds back the whole connection, the forward included, but
//! never into a deadlock: the writer is a local file, which does not wait on
//! anything the connection carries.

use std::io;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use scryer_transcode_command::Dialect;
use scryer_transcode_command::progress::{Line, ProgressReader};
use scryer_transcode_link::attachments::AttachmentScan;
use scryer_transcode_link::pass::PassWatch;
use scryer_tunnel::RemoteOutput;
use tokio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::{mpsc, watch};

use super::executor::{
    AbortOnDrop, SshFailure, SshFailureKind, SshHostSession, SshRemoteForward,
    classify_tunnel_error, exit_failure,
};
use super::refusal;

/// The supervisor, run as `sh -c SUPERVISOR_SCRIPT scryer-run <run folder>
/// <pid file> <grace seconds> <quiet seconds> <ffmpeg> <arguments...>`. Every value is a
/// positional parameter; nothing is read by the shell as code.
///
/// The pid file holds three lines: ffmpeg's pid, its start time as the host
/// tells it (field 22 of `/proc/<pid>/stat`, else `ps -o lstart=`, else
/// `none`) and the run folder as `pwd -P` gives it. It is written whole to
/// `<pid file>.new` and renamed over the pid file, so a reader never sees half
/// of it. When it cannot be written, ffmpeg is ended at once and the
/// supervisor exits with [`EXIT_PID_FILE`]: a run Scryer could not find again
/// after a restart is not let go on.
///
/// The watcher reads standard input until it ends and ends ffmpeg then. For
/// each line it reads it signals the quiet watch (`USR1`), which ends ffmpeg
/// when a whole quiet limit passes without one. `USR1` is ignored from before
/// the quiet watch starts until it sets its handler, so a line that arrives
/// first is lost, not fatal to it. A run that ends by itself stops both, and
/// the quiet watch also stops by itself within a second of ffmpeg's end, so
/// it never outlives the run to signal a pid that has since been reused.
///
/// Once ffmpeg and both watches are started the supervisor's own standard
/// error goes to `/dev/null`: the shell reports a child ended by a signal
/// there, and on a channel that has closed that write would end the
/// supervisor before it stopped the watches. ffmpeg's standard error is not
/// affected. A status above 128 that names
/// a signal is raised again on the supervisor, so the channel reports the
/// signal and not a number.
pub const SUPERVISOR_SCRIPT: &str = r#"dir=$1 pidfile=$2 grace=$3 quiet=$4
shift 4
cd -- "$dir" || exit 125
start_of() {
  if [ -r "/proc/$1/stat" ]; then
    sed 's/.*) //' "/proc/$1/stat" | cut -d' ' -f20
  else
    ps -o lstart= -p "$1" 2>/dev/null
  fi
}
exec 3<&0 0</dev/null
if command -v nice >/dev/null 2>&1; then
  nice -n 19 "$@" 3<&- &
else
  "$@" 3<&- &
fi
pid=$!
token=$(start_of "$pid")
if ! { printf '%s\n%s\n%s\n' "$pid" "${token:-none}" "$(pwd -P)" > "$pidfile.new" && mv -- "$pidfile.new" "$pidfile"; } 2>/dev/null; then
  kill -KILL "$pid" 2>/dev/null
  wait "$pid"
  exit 124
fi
end_run() {
  kill -TERM "$pid" 2>/dev/null
  waited=0
  while kill -0 "$pid" 2>/dev/null && [ "$waited" -lt "$grace" ]; do
    sleep 1
    waited=$((waited + 1))
  done
  kill -KILL "$pid" 2>/dev/null
}
trap '' USR1
(
  silent=0
  trap 'silent=0' USR1
  while kill -0 "$pid" 2>/dev/null && [ "$silent" -lt "$quiet" ]; do
    sleep 1
    silent=$((silent + 1))
  done
  [ "$silent" -ge "$quiet" ] && end_run
) 0</dev/null 1>/dev/null 2>&1 3<&- &
quietwatch=$!
(
  while IFS= read -r _line <&3; do kill -USR1 "$quietwatch" 2>/dev/null; done
  end_run
) 0</dev/null 1>/dev/null 2>&1 &
watcher=$!
exec 3<&- 2>/dev/null
wait "$pid"
status=$?
kill "$watcher" "$quietwatch" 2>/dev/null
if [ "$status" -gt 128 ] && [ "$status" -le 192 ]; then
  signal=$(kill -l "$status" 2>/dev/null)
  [ -n "$signal" ] && kill -s "$signal" "$$" 2>/dev/null
fi
exit "$status"
"#;

/// The supervisor's status when it could not change into the run folder.
pub const EXIT_NO_RUN_DIR: u32 = 125;
/// The supervisor's status when it could not write the pid file; ffmpeg was
/// ended at once.
pub const EXIT_PID_FILE: u32 = 124;

/// How long ffmpeg is given to stop after `TERM` before it is killed.
pub const DEFAULT_GRACE: Duration = Duration::from_secs(10);
/// How long a cancel waits for the run's real exit beyond the grace, before
/// it closes the channel without one.
pub const CANCEL_MARGIN: Duration = Duration::from_secs(20);
/// How long the host lets a run go on without a heartbeat before it ends
/// ffmpeg. Longer than every limit Scryer's side gives a silent connection
/// (the pass's stall limit, a host command's bound, the connection's own
/// keepalives), so Scryer has named the run's end before the host acts.
pub const DEFAULT_QUIET: Duration = Duration::from_secs(180);
/// How often Scryer writes a heartbeat line to the supervisor.
pub const DEFAULT_HEARTBEAT: Duration = Duration::from_secs(10);
/// Lines held for a caller that has not read them yet.
pub const DEFAULT_LINE_CAPACITY: usize = 256;
/// The longest log line kept, in bytes; the rest of a longer line is dropped.
pub const DEFAULT_MAX_LINE_BYTES: usize = 64 * 1024;
/// The tail of ffmpeg's log kept for the failure record, as the worker keeps
/// it.
pub const STDERR_KEEP: usize = 16 * 1024;

/// What the supervisor is told to run.
#[derive(Clone, Copy, Debug)]
pub struct RemoteRun<'a> {
    /// The job's run folder on the host, absolute.
    pub run_dir: &'a str,
    /// The host's pid file, absolute.
    pub pid_file: &'a str,
    /// ffmpeg and its arguments, the program first.
    pub argv: &'a [String],
    /// Between `TERM` and `KILL`; whole seconds, at least one.
    pub grace: Duration,
    /// How long without a heartbeat before the host ends ffmpeg; whole
    /// seconds, at least one.
    pub quiet: Duration,
    /// How long a stop waits for the run's real exit beyond the grace.
    pub stop_margin: Duration,
}

impl RemoteRun<'_> {
    /// The channel's argument vector.
    pub fn command(&self) -> Vec<String> {
        let mut command = vec![
            "sh".to_string(),
            "-c".to_string(),
            SUPERVISOR_SCRIPT.to_string(),
            "scryer-run".to_string(),
            self.run_dir.to_string(),
            self.pid_file.to_string(),
            grace_seconds(self.grace).to_string(),
            grace_seconds(self.quiet).to_string(),
        ];
        command.extend(self.argv.iter().cloned());
        command
    }

    /// How long a cancel waits for the real exit.
    fn cancel_wait(&self) -> Duration {
        Duration::from_secs(grace_seconds(self.grace)) + self.stop_margin
    }
}

fn grace_seconds(grace: Duration) -> u64 {
    grace.as_secs().max(1)
}

/// Bounds on the log line channel, and how its lines are read.
#[derive(Clone, Copy, Debug)]
pub struct RemoteFfmpegOptions {
    /// Log lines held for the caller.
    pub line_capacity: usize,
    /// The longest line kept, in bytes.
    pub max_line_bytes: usize,
    /// How often a heartbeat line is written to the supervisor.
    pub heartbeat: Duration,
    /// The host's ffmpeg dialect, which names the faults in its log lines;
    /// without one no line is read for a fault.
    pub dialect: Option<Dialect>,
}

impl Default for RemoteFfmpegOptions {
    fn default() -> Self {
        Self {
            line_capacity: DEFAULT_LINE_CAPACITY,
            max_line_bytes: DEFAULT_MAX_LINE_BYTES,
            heartbeat: DEFAULT_HEARTBEAT,
            dialect: None,
        }
    }
}

/// Where the side stream goes.
pub struct SideSink {
    pub writer: Box<dyn AsyncWrite + Send + Unpin>,
    /// Count the attached files of the side stream as it passes.
    pub scan_attachments: bool,
}

/// What the side stream carried.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideStats {
    pub bytes: u64,
    /// CRC64-NVMe of every byte written.
    pub crc64: u64,
    /// The attached files counted, when asked for and the stream was read
    /// whole.
    pub attachments: Option<u32>,
    /// The stream ended with an error rather than at its end.
    pub cut_short: bool,
    /// Writing it failed; the rest was read and dropped.
    pub write_failed: Option<io::ErrorKind>,
}

/// What standard error carried.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StreamStats {
    pub bytes: u64,
    /// Log lines read, whether or not the caller received them.
    pub lines: u64,
    /// Log lines the caller did not receive: its channel was full or gone.
    pub dropped_lines: u64,
    /// Lines longer than the bound, cut to it.
    pub truncated_lines: u64,
    /// The stream ended with an error rather than at its end.
    pub cut_short: bool,
}

/// How a remote run ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteFfmpegEnd {
    /// The supervisor exited with status 0: ffmpeg did.
    Finished,
    /// The run was cancelled. `confirmed` when its exit arrived within the
    /// bound; otherwise the channel was closed without one, and the host's
    /// pid file is what finds the process again.
    Cancelled { confirmed: bool },
    /// The side stream could not be written on Scryer's side; the run was
    /// stopped like a cancel.
    SideWriteFailed {
        kind: io::ErrorKind,
        confirmed: bool,
    },
    /// The supervisor (so ffmpeg) exited with another status or was ended by
    /// a signal, or its channel or connection went first.
    Failed(SshFailure),
}

impl RemoteFfmpegEnd {
    /// The stable code for this end.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Finished => refusal::RUN_FINISHED,
            Self::Cancelled { .. } => refusal::RUN_CANCELLED,
            Self::SideWriteFailed { .. } => refusal::RUN_SIDE_WRITE_FAILED,
            Self::Failed(failure) => match failure.kind {
                SshFailureKind::ExitStatus {
                    code: EXIT_NO_RUN_DIR,
                } => refusal::RUN_DIR_UNUSABLE,
                SshFailureKind::ExitStatus {
                    code: EXIT_PID_FILE,
                } => refusal::RUN_PID_FILE_UNWRITABLE,
                _ => failure.reason(),
            },
        }
    }
}

/// How a remote run ended, and what its streams carried.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteFfmpegReport {
    pub end: RemoteFfmpegEnd,
    pub side: SideStats,
    pub stderr: StreamStats,
    /// The last [`STDERR_KEEP`] bytes of ffmpeg's log lines, from a line
    /// start; progress lines are not kept.
    pub stderr_tail: String,
}

/// Cancels a remote run; see [`RemoteFfmpeg::stopper`].
#[derive(Clone, Debug)]
pub struct RemoteFfmpegStop(Arc<watch::Sender<bool>>);

impl RemoteFfmpegStop {
    pub fn stop(&self) {
        self.0.send_replace(true);
    }
}

/// ffmpeg running on an SSH host under the supervisor.
///
/// Dropping it before [`RemoteFfmpeg::finish`] closes the channel, whose
/// end-of-file makes the supervisor end ffmpeg, and drops any held forwards.
pub struct RemoteFfmpeg {
    log_lines: Option<mpsc::Receiver<String>>,
    cancel: Arc<watch::Sender<bool>>,
    supervisor: AbortOnDrop<RemoteFfmpegReport>,
    forwards: Vec<SshRemoteForward>,
}

enum Stop {
    Cancel,
    SideWrite(io::ErrorKind),
}

impl RemoteFfmpeg {
    /// Start `run` on the host. A refused command is a failure with
    /// [`refusal::EXEC_REFUSED`]; a session that cannot be set up is one of
    /// the connection failures.
    pub async fn start(
        session: &SshHostSession,
        run: RemoteRun<'_>,
        side: SideSink,
        watch: Arc<PassWatch>,
        options: RemoteFfmpegOptions,
    ) -> Result<Self, SshFailure> {
        let mut command = session
            .provider()
            .exec(&run.command())
            .await
            .map_err(|error| classify_tunnel_error(&error))?;
        // Held open for the whole run: its end is the supervisor's signal to
        // end ffmpeg, and a heartbeat line on it says Scryer is still there.
        let stdin = command.stdin.take();
        let heartbeat = options.heartbeat;
        let line_capacity = options.line_capacity.max(1);
        let (lines_tx, lines_rx) = mpsc::channel(line_capacity);
        let stdout = command.stdout.take();
        let stderr = command.stderr.take();
        let max_line_bytes = options.max_line_bytes.max(1);
        let dialect = options.dialect;
        let cancel_wait = run.cancel_wait();
        let (cancel, mut cancelled) = watch::channel(false);
        let supervisor = AbortOnDrop::spawn(async move {
            let (end_input, input_ended) = watch::channel(false);
            let input = AbortOnDrop::spawn(hold_input(stdin, heartbeat, input_ended));
            let (side_failed_tx, mut side_failed) = watch::channel(None);
            let side_drain =
                AbortOnDrop::spawn(copy_side(stdout, side, Arc::clone(&watch), side_failed_tx));
            let stderr_drain = AbortOnDrop::spawn(read_stderr(
                stderr,
                lines_tx,
                max_line_bytes,
                Arc::clone(&watch),
                dialect,
            ));
            // A side drain that ends without a write failure drops its
            // sender; that is not a stop.
            let side_write_failed = async {
                let failed = side_failed
                    .wait_for(Option::is_some)
                    .await
                    .map(|kind| kind.unwrap_or(io::ErrorKind::Other));
                match failed {
                    Ok(kind) => kind,
                    Err(_) => std::future::pending().await,
                }
            };
            // One wait for the whole run: the tunnel's `wait` gives up the
            // exit report when its future is dropped, so it is never raced
            // and dropped by the select.
            let mut exit = Box::pin(command.wait());
            let step = tokio::select! {
                biased;
                _ = cancelled.wait_for(|cancelled| *cancelled) => Err(Stop::Cancel),
                kind = side_write_failed => Err(Stop::SideWrite(kind)),
                exit = &mut exit => Ok(exit),
            };
            let end = match step {
                Ok(Ok(ran)) => {
                    drop(exit);
                    exit_failure(&ran).map_or(RemoteFfmpegEnd::Finished, RemoteFfmpegEnd::Failed)
                }
                Ok(Err(error)) => {
                    drop(exit);
                    RemoteFfmpegEnd::Failed(classify_tunnel_error(&error))
                }
                Err(stop) => {
                    // End of input: the supervisor ends ffmpeg and exits.
                    end_input.send_replace(true);
                    let confirmed = matches!(
                        tokio::time::timeout(cancel_wait, &mut exit).await,
                        Ok(Ok(_))
                    );
                    drop(exit);
                    if !confirmed {
                        let _ = command.terminate().await;
                    }
                    match stop {
                        Stop::Cancel => RemoteFfmpegEnd::Cancelled { confirmed },
                        Stop::SideWrite(kind) => {
                            RemoteFfmpegEnd::SideWriteFailed { kind, confirmed }
                        }
                    }
                }
            };
            // Output sent before the end is already queued; closing the
            // channel lets each drain reach the end of what arrived.
            drop(input);
            drop(command);
            let side = side_drain.await.unwrap_or_default();
            let (stderr, stderr_tail) = stderr_drain.await.unwrap_or_default();
            RemoteFfmpegReport {
                end,
                side,
                stderr,
                stderr_tail,
            }
        });
        Ok(Self {
            log_lines: Some(lines_rx),
            cancel: Arc::new(cancel),
            supervisor,
            forwards: Vec::new(),
        })
    }

    /// ffmpeg's log lines (progress lines left out), as many as the channel
    /// holds. `None` once taken.
    pub fn take_log_lines(&mut self) -> Option<mpsc::Receiver<String>> {
        self.log_lines.take()
    }

    /// Keep `forward` open for as long as this run lasts.
    pub fn hold_forward(&mut self, forward: SshRemoteForward) {
        self.forwards.push(forward);
    }

    /// Stop the run: its standard input ends, the supervisor ends ffmpeg,
    /// and the run ends as [`RemoteFfmpegEnd::Cancelled`] unless it had
    /// already ended.
    pub fn cancel(&self) {
        self.cancel.send_replace(true);
    }

    /// A handle that cancels this run as [`Self::cancel`] does, for whoever
    /// waits on [`Self::finish`] meanwhile.
    pub fn stopper(&self) -> RemoteFfmpegStop {
        RemoteFfmpegStop(Arc::clone(&self.cancel))
    }

    /// Wait for the run to end.
    pub async fn finish(mut self) -> RemoteFfmpegReport {
        let report = (&mut self.supervisor).await;
        report.unwrap_or_else(|_| RemoteFfmpegReport {
            end: RemoteFfmpegEnd::Failed(SshFailure {
                kind: SshFailureKind::ChannelClosed,
                message: "the remote run's supervisor ended unexpectedly".to_string(),
            }),
            side: SideStats::default(),
            stderr: StreamStats::default(),
            stderr_tail: String::new(),
        })
    }
}

/// Resolves when the run's input is to end, or nobody can say so any more.
async fn input_end(ended: &mut watch::Receiver<bool>) {
    let _ = ended.wait_for(|ended| *ended).await;
}

/// Hold the supervisor's standard input open, writing one empty line each
/// `every`, until `ended`; then end it. A write that fails stops the
/// heartbeats: the channel has gone, and its end reaches the supervisor by
/// itself.
async fn hold_input<W: AsyncWrite + Unpin>(
    stdin: Option<W>,
    every: Duration,
    mut ended: watch::Receiver<bool>,
) {
    let Some(mut stdin) = stdin else {
        return;
    };
    let mut beat = tokio::time::interval(every.max(Duration::from_millis(1)));
    beat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut speaking = true;
    loop {
        let beat_due = tokio::select! {
            biased;
            () = input_end(&mut ended) => false,
            _ = beat.tick(), if speaking => true,
        };
        if !beat_due {
            break;
        }
        let wrote = tokio::select! {
            biased;
            () = input_end(&mut ended) => break,
            wrote = async {
                stdin.write_all(b"\n").await?;
                stdin.flush().await
            } => wrote,
        };
        speaking = wrote.is_ok();
    }
    let _ = stdin.shutdown().await;
}

/// Copy standard output into the side sink. A write that fails is reported
/// once on `failed` and the rest of the stream is read and dropped, so the
/// connection is never held back by a writer that has given up.
async fn copy_side(
    stream: Option<RemoteOutput>,
    mut side: SideSink,
    watch: Arc<PassWatch>,
    failed: watch::Sender<Option<io::ErrorKind>>,
) -> SideStats {
    let mut stats = SideStats::default();
    let Some(mut stream) = stream else {
        stats.cut_short = true;
        return stats;
    };
    let mut crc = crc_turbo::Digest::new(crc_turbo::CrcAlgorithm::Crc64Nvme);
    let mut scan = side.scan_attachments.then(AttachmentScan::default);
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = match stream.read(&mut buffer).await {
            Ok(0) => break,
            Ok(read) => read,
            Err(_) => {
                stats.cut_short = true;
                break;
            }
        };
        if stats.write_failed.is_some() {
            continue;
        }
        let chunk = &buffer[..read];
        if let Err(error) = side.writer.write_all(chunk).await {
            stats.write_failed = Some(error.kind());
            failed.send_replace(Some(error.kind()));
            continue;
        }
        crc.update(chunk);
        if let Some(scan) = scan.as_mut() {
            scan.feed(chunk);
        }
        stats.bytes = stats.bytes.saturating_add(read as u64);
        watch.side_bytes.fetch_add(read as u64, Ordering::Relaxed);
    }
    if stats.write_failed.is_none()
        && let Err(error) = side.writer.shutdown().await
    {
        stats.write_failed = Some(error.kind());
    }
    stats.crc64 = crc.finalize();
    stats.attachments = scan.as_ref().and_then(AttachmentScan::finish);
    stats
}

/// Read standard error to its end: progress lines go to `watch`, log lines
/// to the tail and, without waiting on the receiver, to `lines`.
async fn read_stderr(
    stream: Option<RemoteOutput>,
    lines: mpsc::Sender<String>,
    max_line_bytes: usize,
    watch: Arc<PassWatch>,
    dialect: Option<Dialect>,
) -> (StreamStats, String) {
    let mut stats = StreamStats::default();
    let Some(mut stream) = stream else {
        stats.cut_short = true;
        return (stats, String::new());
    };
    let mut reader = LineReader {
        lines,
        max_line_bytes,
        watch,
        dialect,
        progress: ProgressReader::default(),
        tail: Vec::new(),
        line: Vec::new(),
        truncated: false,
    };
    let mut buffer = vec![0u8; 16 * 1024];
    loop {
        let read = match stream.read(&mut buffer).await {
            Ok(0) => break,
            Ok(read) => read,
            Err(_) => {
                stats.cut_short = true;
                break;
            }
        };
        stats.bytes = stats.bytes.saturating_add(read as u64);
        for &byte in &buffer[..read] {
            if byte == b'\n' || byte == b'\r' {
                reader.emit(&mut stats);
            } else if reader.line.len() < reader.max_line_bytes {
                reader.line.push(byte);
            } else {
                reader.truncated = true;
            }
        }
    }
    reader.emit(&mut stats);
    let tail = tail_from_line(&reader.tail, STDERR_KEEP);
    (stats, tail)
}

struct LineReader {
    lines: mpsc::Sender<String>,
    max_line_bytes: usize,
    watch: Arc<PassWatch>,
    dialect: Option<Dialect>,
    progress: ProgressReader,
    tail: Vec<u8>,
    line: Vec<u8>,
    truncated: bool,
}

impl LineReader {
    fn emit(&mut self, stats: &mut StreamStats) {
        if self.line.is_empty() {
            return;
        }
        let text = String::from_utf8_lossy(&self.line).into_owned();
        self.line.clear();
        let truncated = std::mem::take(&mut self.truncated);
        match self.progress.line(&text) {
            Line::Field => {}
            Line::Block(progress) => self.watch.progress(&progress),
            Line::Log => {
                if let Some(fault) = self.dialect.and_then(|dialect| dialect.fault(&text)) {
                    let _ = self.watch.fault.set(fault);
                }
                stats.lines += 1;
                if truncated {
                    stats.truncated_lines += 1;
                }
                self.tail.extend_from_slice(text.as_bytes());
                self.tail.push(b'\n');
                if self.tail.len() > 2 * STDERR_KEEP {
                    self.tail.drain(..self.tail.len() - STDERR_KEEP);
                }
                if self.lines.try_send(text).is_err() {
                    stats.dropped_lines += 1;
                }
            }
        }
    }
}

/// The last `max` bytes of `keep`, starting after the first line break in
/// them when the cut lands inside a line, so the tail never opens with a
/// partial line (or half a UTF-8 character).
fn tail_from_line(keep: &[u8], max: usize) -> String {
    let mut from = keep.len().saturating_sub(max);
    if from > 0
        && let Some(newline) = keep[from - 1..]
            .iter()
            .position(|&byte| byte == b'\n' || byte == b'\r')
    {
        from += newline;
    }
    String::from_utf8_lossy(&keep[from..]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tail_starts_at_a_line() {
        let keep = b"first line\nsecond line\nthird\n";
        assert_eq!(tail_from_line(keep, 8), "third\n");
        assert_eq!(
            tail_from_line(keep, 1024),
            "first line\nsecond line\nthird\n"
        );
    }

    #[test]
    fn the_command_passes_every_value_as_a_parameter() {
        let argv = vec!["/opt/ffmpeg".to_string(), "-i".to_string()];
        let run = RemoteRun {
            run_dir: "/scratch/.scryer-job-a",
            pid_file: "/scratch/.scryer-ffmpeg.pid",
            argv: &argv,
            grace: Duration::from_millis(10),
            quiet: Duration::from_secs(180),
            stop_margin: CANCEL_MARGIN,
        };
        let command = run.command();
        assert_eq!(command[..2], ["sh", "-c"]);
        assert_eq!(command[2], SUPERVISOR_SCRIPT);
        assert_eq!(
            command[3..],
            [
                "scryer-run",
                "/scratch/.scryer-job-a",
                "/scratch/.scryer-ffmpeg.pid",
                "1",
                "180",
                "/opt/ffmpeg",
                "-i"
            ]
        );
    }
}
