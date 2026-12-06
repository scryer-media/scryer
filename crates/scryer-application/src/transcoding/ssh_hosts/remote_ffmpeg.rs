//! Running ffmpeg on an SSH host: start it with an argument vector, read its
//! standard output and standard error as lines, cancel it, and learn how it
//! ended.
//!
//! Each stream is drained on its own task into a bounded line channel. A
//! caller that falls behind loses lines (they are counted) rather than
//! holding back the connection, because a channel nobody reads stalls every
//! other channel on the same SSH connection.

use tokio::io::AsyncReadExt;
use tokio::sync::{mpsc, watch};

use super::executor::{
    AbortOnDrop, SshFailure, SshHostSession, SshRemoteForward, classify_tunnel_error, exit_failure,
};
use super::refusal;
use scryer_tunnel::{RemoteOutput, TunnelError};

/// Lines held for a caller that has not read them yet, per stream.
pub const DEFAULT_LINE_CAPACITY: usize = 256;
/// The longest line kept, in bytes; the rest of a longer line is dropped.
pub const DEFAULT_MAX_LINE_BYTES: usize = 64 * 1024;

/// Bounds on a remote run's line channels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoteFfmpegOptions {
    /// Lines held per stream for the caller.
    pub line_capacity: usize,
    /// The longest line kept, in bytes.
    pub max_line_bytes: usize,
}

impl Default for RemoteFfmpegOptions {
    fn default() -> Self {
        Self {
            line_capacity: DEFAULT_LINE_CAPACITY,
            max_line_bytes: DEFAULT_MAX_LINE_BYTES,
        }
    }
}

/// What one stream carried.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StreamStats {
    pub bytes: u64,
    /// Lines read, whether or not the caller received them.
    pub lines: u64,
    /// Lines the caller did not receive: its channel was full or gone.
    pub dropped_lines: u64,
    /// Lines longer than the bound, cut to it.
    pub truncated_lines: u64,
    /// The stream ended with an error rather than at its end.
    pub cut_short: bool,
}

/// How a remote run ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteFfmpegEnd {
    /// ffmpeg exited with status 0.
    Finished,
    /// The run was cancelled and ffmpeg was told to stop.
    Cancelled,
    /// ffmpeg exited with another status, was ended by a signal, or its
    /// channel or connection went first.
    Failed(SshFailure),
}

impl RemoteFfmpegEnd {
    /// The stable code for this end.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Finished => refusal::RUN_FINISHED,
            Self::Cancelled => refusal::RUN_CANCELLED,
            Self::Failed(failure) => failure.reason(),
        }
    }
}

/// How a remote run ended, and what its streams carried.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteFfmpegReport {
    pub end: RemoteFfmpegEnd,
    pub stdout: StreamStats,
    pub stderr: StreamStats,
}

/// ffmpeg running on an SSH host.
///
/// Dropping it before [`RemoteFfmpeg::finish`] closes the command's channel,
/// which ends the remote process, and drops any held forwards.
pub struct RemoteFfmpeg {
    stdout_lines: Option<mpsc::Receiver<String>>,
    stderr_lines: Option<mpsc::Receiver<String>>,
    cancel: watch::Sender<bool>,
    supervisor: AbortOnDrop<RemoteFfmpegReport>,
    forwards: Vec<SshRemoteForward>,
}

impl RemoteFfmpeg {
    /// Start `argv` (the program first) on the host. A refused command is a
    /// failure with [`refusal::EXEC_REFUSED`]; a session that cannot be set
    /// up is one of the connection failures.
    pub async fn start(
        session: &SshHostSession,
        argv: &[String],
        options: RemoteFfmpegOptions,
    ) -> Result<Self, SshFailure> {
        let mut command = session
            .provider()
            .exec(argv)
            .await
            .map_err(|error| classify_tunnel_error(&error))?;
        // ffmpeg reads no input from Scryer: end standard input at once.
        drop(command.stdin.take());
        let line_capacity = options.line_capacity.max(1);
        let (stdout_tx, stdout_rx) = mpsc::channel(line_capacity);
        let (stderr_tx, stderr_rx) = mpsc::channel(line_capacity);
        let stdout = command.stdout.take();
        let stderr = command.stderr.take();
        let max_line_bytes = options.max_line_bytes.max(1);
        let (cancel, mut cancelled) = watch::channel(false);
        let supervisor = AbortOnDrop::spawn(async move {
            let stdout_drain = AbortOnDrop::spawn(drain_lines(stdout, stdout_tx, max_line_bytes));
            let stderr_drain = AbortOnDrop::spawn(drain_lines(stderr, stderr_tx, max_line_bytes));
            let step = tokio::select! {
                biased;
                _ = cancelled.wait_for(|cancelled| *cancelled) => Step::Cancel,
                exit = command.wait() => Step::Exit(exit),
            };
            let end = match step {
                Step::Cancel => {
                    let _ = command.terminate().await;
                    RemoteFfmpegEnd::Cancelled
                }
                Step::Exit(Ok(exit)) => {
                    exit_failure(&exit).map_or(RemoteFfmpegEnd::Finished, RemoteFfmpegEnd::Failed)
                }
                Step::Exit(Err(error)) => RemoteFfmpegEnd::Failed(classify_tunnel_error(&error)),
            };
            // Output sent before the end is already queued; closing the
            // channel lets each drain reach the end of what arrived.
            drop(command);
            let stdout = stdout_drain.await.unwrap_or_default();
            let stderr = stderr_drain.await.unwrap_or_default();
            RemoteFfmpegReport {
                end,
                stdout,
                stderr,
            }
        });
        Ok(Self {
            stdout_lines: Some(stdout_rx),
            stderr_lines: Some(stderr_rx),
            cancel,
            supervisor,
            forwards: Vec::new(),
        })
    }

    /// ffmpeg's standard output, a line at a time. `None` once taken.
    pub fn take_stdout_lines(&mut self) -> Option<mpsc::Receiver<String>> {
        self.stdout_lines.take()
    }

    /// ffmpeg's standard error, a line at a time. `None` once taken.
    pub fn take_stderr_lines(&mut self) -> Option<mpsc::Receiver<String>> {
        self.stderr_lines.take()
    }

    /// Keep `forward` open for as long as this run lasts.
    pub fn hold_forward(&mut self, forward: SshRemoteForward) {
        self.forwards.push(forward);
    }

    /// Tell ffmpeg to stop: `TERM`, then the channel closes. The run then
    /// ends as [`RemoteFfmpegEnd::Cancelled`] unless it had already ended.
    pub fn cancel(&self) {
        self.cancel.send_replace(true);
    }

    /// Wait for the run to end.
    pub async fn finish(mut self) -> RemoteFfmpegReport {
        let report = (&mut self.supervisor).await;
        report.unwrap_or_else(|_| RemoteFfmpegReport {
            end: RemoteFfmpegEnd::Failed(SshFailure {
                kind: super::executor::SshFailureKind::ChannelClosed,
                message: "the remote run's supervisor ended unexpectedly".to_string(),
            }),
            stdout: StreamStats::default(),
            stderr: StreamStats::default(),
        })
    }
}

enum Step {
    Cancel,
    Exit(Result<scryer_tunnel::RemoteExit, TunnelError>),
}

/// Read `stream` to its end, sending each line (split at `\n` or `\r`, empty
/// lines skipped) without waiting on the receiver.
async fn drain_lines(
    stream: Option<RemoteOutput>,
    lines: mpsc::Sender<String>,
    max_line_bytes: usize,
) -> StreamStats {
    let mut stats = StreamStats::default();
    let Some(mut stream) = stream else {
        stats.cut_short = true;
        return stats;
    };
    let mut buffer = vec![0u8; 16 * 1024];
    let mut line = Vec::new();
    let mut truncated = false;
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
                emit(&mut line, &mut truncated, &lines, &mut stats);
            } else if line.len() < max_line_bytes {
                line.push(byte);
            } else {
                truncated = true;
            }
        }
    }
    emit(&mut line, &mut truncated, &lines, &mut stats);
    stats
}

fn emit(
    line: &mut Vec<u8>,
    truncated: &mut bool,
    lines: &mpsc::Sender<String>,
    stats: &mut StreamStats,
) {
    if line.is_empty() {
        return;
    }
    stats.lines += 1;
    if std::mem::take(truncated) {
        stats.truncated_lines += 1;
    }
    let text = String::from_utf8_lossy(line).into_owned();
    line.clear();
    if lines.try_send(text).is_err() {
        stats.dropped_lines += 1;
    }
}
