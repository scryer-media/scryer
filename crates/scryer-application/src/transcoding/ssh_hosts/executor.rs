//! The SSH executor: a session to an SSH transcode host, the probe of its
//! ffmpeg and scratch folder, and the one place a tunnel error becomes a
//! reason code.
//!
//! The session is built from the proxy configuration the host names, through
//! the same path the SSH tunnels use ([`crate::tunnel_proxy::tunnel_spec`],
//! the host-key pin and the first-use ledger). Nothing here stores a
//! credential or connects any other way.
//!
//! Every command runs as an argument vector: the tunnel crate quotes it for
//! the account's POSIX login shell, so no argument is ever read by the shell.
//! A command's standard output and standard error are always read on
//! separate tasks, because a reader that falls behind on one channel holds
//! back every channel of the connection.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_tunnel::{
    ForwardedConnection, RemoteExit, RemoteOutput, SshTunnelProvider, TunnelError,
};
use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt;
use tokio::task::JoinHandle;
use tracing::warn;

use super::refusal;
use super::{SshExecutorTarget, SshTranscodeExecutor, TranscodeSshHost};
use crate::transcoding::workers::capabilities::{
    WorkerCapabilities, WorkerFfmpegCapabilities, WorkerFfmpegListing,
};
use crate::{AppError, AppResult, ProxyConfigRepository, RefusalFact};

/// How long a probe may take, connection included, unless told otherwise.
pub const DEFAULT_PROBE_TIMEOUT: Duration = Duration::from_secs(60);
/// The most a probe reads from one command's standard output or standard
/// error. Far beyond anything `ffmpeg -version` prints; output past it ends
/// the probe with [`refusal::PROBE_OUTPUT_TOO_LARGE`].
pub const DEFAULT_PROBE_MAX_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
/// The longest version line kept, in characters.
pub const MAX_VERSION_LINE_CHARS: usize = 512;
/// The start of the name of the file the scratch check creates and removes:
/// `<scratch>/.scryer-probe-<32 hex digits>.<8 characters from mktemp>`.
pub const PROBE_FILE_PREFIX: &str = ".scryer-probe-";
/// How many characters `mktemp` fills in at the end of the probe file's name.
const PROBE_FILE_RANDOM_CHARS: usize = 8;
/// The exit status a POSIX shell gives a command it cannot find.
const SHELL_NOT_FOUND: u32 = 127;
/// The exit status a POSIX shell gives a command it found and cannot run.
const SHELL_NOT_EXECUTABLE: u32 = 126;

/// A task that is aborted when its handle is dropped, so nothing a probe or a
/// run started outlives it.
pub(crate) struct AbortOnDrop<T>(JoinHandle<T>);

impl<T> AbortOnDrop<T> {
    pub(crate) fn spawn<F>(task: F) -> Self
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        Self(tokio::spawn(task))
    }
}

impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl<T> Future for AbortOnDrop<T> {
    type Output = Result<T, tokio::task::JoinError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.0).poll(cx)
    }
}

/// How talking to an SSH host, or a command on it, failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SshFailureKind {
    /// The proxy configuration cannot be turned into an SSH session.
    ProxyUnusable,
    HostKeyMismatch,
    ConnectFailed,
    AuthFailed,
    ExecRefused,
    ForwardRefused,
    /// A command's channel closed before it reported how it ended.
    ChannelClosed,
    ConnectionLost,
    /// A command exited with a status other than 0.
    ExitStatus {
        code: u32,
    },
    /// A command was ended by a signal, named without the `SIG` prefix.
    Signal {
        signal: String,
        core_dumped: bool,
    },
}

impl SshFailureKind {
    /// The stable code for this failure.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::ProxyUnusable => refusal::PROXY_UNUSABLE,
            Self::HostKeyMismatch => refusal::HOST_KEY_MISMATCH,
            Self::ConnectFailed => refusal::CONNECT_FAILED,
            Self::AuthFailed => refusal::AUTH_FAILED,
            Self::ExecRefused => refusal::EXEC_REFUSED,
            Self::ForwardRefused => refusal::FORWARD_REFUSED,
            Self::ChannelClosed => refusal::CHANNEL_CLOSED,
            Self::ConnectionLost => refusal::CONNECTION_LOST,
            Self::ExitStatus { .. } => refusal::FFMPEG_EXITED_NON_ZERO,
            Self::Signal { .. } => refusal::FFMPEG_SIGNALLED,
        }
    }
}

/// A failure with the sentence that explains it to a person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshFailure {
    pub kind: SshFailureKind,
    pub message: String,
}

impl SshFailure {
    pub fn reason(&self) -> &'static str {
        self.kind.reason()
    }

    /// The facts a client needs beside the code.
    pub fn facts(&self) -> Vec<RefusalFact> {
        match &self.kind {
            SshFailureKind::ExitStatus { code } => {
                vec![RefusalFact::new(
                    refusal::EXIT_STATUS_FACT,
                    code.to_string(),
                )]
            }
            SshFailureKind::Signal { signal, .. } => {
                vec![RefusalFact::new(refusal::SIGNAL_FACT, signal.clone())]
            }
            _ => Vec::new(),
        }
    }

    /// The failure as a coded refusal.
    pub fn into_app_error(self) -> AppError {
        let facts = self.facts();
        AppError::validation_refused_with_facts(self.reason(), self.message, facts)
    }
}

/// The one place a [`TunnelError`] becomes a failure kind. It goes by the
/// error's variant; the sentence is the tunnel crate's own, for people.
pub fn classify_tunnel_error(error: &TunnelError) -> SshFailure {
    let kind = match error {
        TunnelError::Configuration(_) => SshFailureKind::ProxyUnusable,
        TunnelError::HostKeyMismatch { .. } => SshFailureKind::HostKeyMismatch,
        TunnelError::Auth { .. } => SshFailureKind::AuthFailed,
        TunnelError::ExecRefused { .. } => SshFailureKind::ExecRefused,
        TunnelError::ForwardRefused { .. } => SshFailureKind::ForwardRefused,
        TunnelError::ChannelClosed { .. } => SshFailureKind::ChannelClosed,
        TunnelError::ConnectionLost { .. } => SshFailureKind::ConnectionLost,
        TunnelError::RemoteExitStatus { code } => SshFailureKind::ExitStatus { code: *code },
        TunnelError::RemoteExitSignal {
            signal,
            core_dumped,
        } => SshFailureKind::Signal {
            signal: signal.clone(),
            core_dumped: *core_dumped,
        },
        // Everything else is the session not coming up: the transport, a
        // channel to a destination, or the engine itself.
        _ => SshFailureKind::ConnectFailed,
    };
    SshFailure {
        kind,
        message: error.to_string(),
    }
}

/// How a remote command ended, as a failure unless it exited with status 0.
pub(crate) fn exit_failure(exit: &RemoteExit) -> Option<SshFailure> {
    match exit {
        RemoteExit::Status(0) => None,
        RemoteExit::Status(code) => Some(SshFailure {
            kind: SshFailureKind::ExitStatus { code: *code },
            message: format!("the remote command exited with status {code}"),
        }),
        RemoteExit::Signal {
            signal,
            core_dumped,
            ..
        } => Some(SshFailure {
            kind: SshFailureKind::Signal {
                signal: signal.clone(),
                core_dumped: *core_dumped,
            },
            message: format!("the remote command was ended by signal {signal}"),
        }),
    }
}

/// An SSH session to one host. Commands and remote forwards ride its one
/// connection, which opens on first use and closes when the session and
/// everything started on it are dropped.
#[derive(Clone)]
pub struct SshHostSession {
    provider: Arc<SshTunnelProvider>,
}

impl SshHostSession {
    pub(crate) fn provider(&self) -> &Arc<SshTunnelProvider> {
        &self.provider
    }

    /// Listen on a port of the host's choosing on the host's own
    /// `127.0.0.1`, and hand each connection made to it to `handler` on its
    /// own task. This is how a program on the host reaches a loopback
    /// endpoint of Scryer's. Dropping the forward stops listening and ends
    /// the handlers still running.
    pub async fn forward_remote<H, F>(&self, handler: H) -> Result<SshRemoteForward, SshFailure>
    where
        H: Fn(ForwardedConnection) -> F + Send + Sync + 'static,
        F: Future<Output = ()> + Send + 'static,
    {
        let mut forward = self
            .provider
            .forward_remote()
            .await
            .map_err(|error| classify_tunnel_error(&error))?;
        let port = forward.port();
        let accept_loop = AbortOnDrop::spawn(async move {
            let mut handlers = tokio::task::JoinSet::new();
            while let Ok(connection) = forward.accept().await {
                handlers.spawn(handler(connection));
                while handlers.try_join_next().is_some() {}
            }
        });
        Ok(SshRemoteForward {
            port,
            _accept_loop: accept_loop,
        })
    }
}

/// A port listening on the host's `127.0.0.1`, forwarded back to Scryer.
pub struct SshRemoteForward {
    port: u16,
    _accept_loop: AbortOnDrop<()>,
}

impl SshRemoteForward {
    /// The port, on the host's `127.0.0.1`.
    pub fn port(&self) -> u16 {
        self.port
    }
}

/// Bounds on a probe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SshProbeLimits {
    /// The whole probe, connection included.
    pub timeout: Duration,
    /// Per command and per stream.
    pub max_output_bytes: usize,
}

impl Default for SshProbeLimits {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_PROBE_TIMEOUT,
            max_output_bytes: DEFAULT_PROBE_MAX_OUTPUT_BYTES,
        }
    }
}

/// What the probe learned about the scratch folder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScratchCheck {
    /// The probe created a file in it and removed that file again.
    Writable,
    /// It is not a folder on the host.
    Missing,
    /// It is a folder, and the probe could not create a file in it.
    NotWritable,
    /// Not checked: the probe stopped earlier, the folder is a Windows path
    /// (the probe's commands are POSIX), or the file the probe created could
    /// not be told apart for certain, so it was left alone.
    #[default]
    #[serde(other)]
    NotChecked,
}

/// What a probe found, kept with its result.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SshProbeFacts {
    /// The first line `ffmpeg -version` printed.
    pub ffmpeg_version: Option<String>,
    /// The status a failed command exited with.
    pub exit_status: Option<u32>,
    /// The signal that ended a failed command.
    pub signal: Option<String>,
    /// The output bound a command went past.
    pub max_output_bytes: Option<u64>,
    /// The time bound the probe went past, in seconds.
    pub timeout_seconds: Option<u64>,
    pub scratch: ScratchCheck,
    /// What the host's ffmpeg can do. Only `ffmpeg -version` is read, so
    /// every listing is named in `ffmpeg.unavailable`; no encoder is offered.
    pub capabilities: Option<WorkerCapabilities>,
}

/// A probe of an SSH host's ffmpeg and scratch folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshFfmpegProbe {
    pub probed_at: DateTime<Utc>,
    /// The stable code of the first check that failed; `None` when every
    /// check passed.
    pub reason: Option<String>,
    /// The sentence for that failure.
    pub message: Option<String>,
    pub facts: SshProbeFacts,
}

impl SshFfmpegProbe {
    pub fn ok(&self) -> bool {
        self.reason.is_none()
    }

    /// What the probe found, as stored.
    pub fn facts_json(&self) -> AppResult<String> {
        serde_json::to_string(&self.facts).map_err(|error| {
            AppError::Repository(format!("could not encode an SSH host probe: {error}"))
        })
    }

    /// A stored probe. A document this build cannot read keeps the result
    /// and loses only the details.
    pub fn from_stored(
        probed_at: DateTime<Utc>,
        reason: Option<String>,
        message: Option<String>,
        facts_json: &str,
    ) -> Self {
        let facts = serde_json::from_str(facts_json).unwrap_or_else(|error| {
            warn!(%error, "a stored SSH host probe could not be read; its details are dropped");
            SshProbeFacts::default()
        });
        Self {
            probed_at,
            reason,
            message,
            facts,
        }
    }
}

/// The SSH executor, reaching each host through the proxy configuration it
/// names.
pub struct ProxySshTranscodeExecutor {
    proxy_configs: Arc<dyn ProxyConfigRepository>,
    limits: SshProbeLimits,
}

impl ProxySshTranscodeExecutor {
    pub fn new(proxy_configs: Arc<dyn ProxyConfigRepository>) -> Self {
        Self {
            proxy_configs,
            limits: SshProbeLimits::default(),
        }
    }

    pub fn with_limits(mut self, limits: SshProbeLimits) -> Self {
        self.limits = limits;
        self
    }

    /// A session to the host, through the proxy configuration it names.
    /// Refuses a configuration that is gone, is not an SSH tunnel, is turned
    /// off, or cannot be turned into a session. Nothing connects until the
    /// session is first used.
    pub async fn session(&self, host: &TranscodeSshHost) -> AppResult<SshHostSession> {
        let proxy = self
            .proxy_configs
            .get_by_id(&host.proxy_config_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::PROXY_NOT_FOUND,
                    "The SSH tunnel proxy this host is reached through no longer exists.",
                )
            })?;
        if proxy.provider_type != scryer_domain::ProxyProviderType::SshTunnel {
            return Err(AppError::validation_refused(
                refusal::PROXY_NOT_SSH_TUNNEL,
                "An SSH transcode host is reached through an SSH tunnel proxy.",
            ));
        }
        if !proxy.is_enabled {
            return Err(AppError::validation_refused(
                refusal::PROXY_DISABLED,
                "The SSH tunnel proxy this host is reached through is turned off.",
            ));
        }
        let provider = crate::tunnel_proxy::ssh_command_provider(&proxy).map_err(|detail| {
            AppError::validation_refused(
                refusal::PROXY_UNUSABLE,
                format!("The SSH tunnel proxy cannot be used to reach this host: {detail}"),
            )
        })?;
        Ok(SshHostSession {
            provider: Arc::new(provider),
        })
    }

    /// Probe a host. Refusals come only from the proxy configuration (see
    /// [`Self::session`]); everything after that is the probe's result.
    pub async fn probe(&self, host: &TranscodeSshHost) -> AppResult<SshFfmpegProbe> {
        let session = self.session(host).await?;
        let probed_at = Utc::now();
        let limits = self.limits;
        let outcome = tokio::time::timeout(
            limits.timeout,
            probe_host(&session, host, limits.max_output_bytes),
        )
        .await
        .unwrap_or_else(|_| {
            ProbeOutcome::failed(
                refusal::PROBE_TIMED_OUT,
                format!(
                    "The probe did not finish within {} seconds.",
                    limits.timeout.as_secs()
                ),
                SshProbeFacts {
                    timeout_seconds: Some(limits.timeout.as_secs()),
                    ..SshProbeFacts::default()
                },
            )
        });
        Ok(SshFfmpegProbe {
            probed_at,
            reason: outcome.reason.map(str::to_string),
            message: outcome.message,
            facts: outcome.facts,
        })
    }
}

#[async_trait]
impl SshTranscodeExecutor for ProxySshTranscodeExecutor {
    type Probe = SshFfmpegProbe;
    /// No pass can be described yet: the job layer supplies this type.
    type Pass = std::convert::Infallible;
    type Outcome = super::remote_ffmpeg::RemoteFfmpegReport;

    async fn probe_ffmpeg(&self, target: &SshExecutorTarget) -> AppResult<Self::Probe> {
        self.probe(&target.host).await
    }

    // No pass exists to run: `Pass` has no values.
    #[allow(unreachable_code)]
    async fn run_pass(
        &self,
        _target: &SshExecutorTarget,
        pass: Self::Pass,
    ) -> AppResult<Self::Outcome> {
        match pass {}
    }
}

/// A probe's result before it is stamped.
struct ProbeOutcome {
    reason: Option<&'static str>,
    message: Option<String>,
    facts: SshProbeFacts,
}

impl ProbeOutcome {
    fn failed(reason: &'static str, message: impl Into<String>, facts: SshProbeFacts) -> Self {
        Self {
            reason: Some(reason),
            message: Some(message.into()),
            facts,
        }
    }

    fn from_capture(error: CaptureError, max_output_bytes: usize, facts: SshProbeFacts) -> Self {
        match error {
            CaptureError::TooLarge => Self::failed(
                refusal::PROBE_OUTPUT_TOO_LARGE,
                format!("A probe command printed more than {max_output_bytes} bytes."),
                SshProbeFacts {
                    max_output_bytes: Some(max_output_bytes as u64),
                    ..facts
                },
            ),
            CaptureError::Failed(failure) => Self::failed(failure.reason(), failure.message, facts),
        }
    }
}

async fn probe_host(
    session: &SshHostSession,
    host: &TranscodeSshHost,
    max_output_bytes: usize,
) -> ProbeOutcome {
    let provider = session.provider();
    let argv = [host.ffmpeg_path.clone(), "-version".to_string()];
    let ran = match capture(provider, &argv, max_output_bytes).await {
        Ok(ran) => ran,
        Err(error) => {
            return ProbeOutcome::from_capture(error, max_output_bytes, SshProbeFacts::default());
        }
    };
    if let Some(failure) = exit_failure(&ran.exit) {
        let could_not_run = matches!(
            failure.kind,
            SshFailureKind::ExitStatus {
                code: SHELL_NOT_FOUND | SHELL_NOT_EXECUTABLE
            }
        );
        let (reason, message) = if could_not_run {
            match ffmpeg_exists(provider, &host.ffmpeg_path, &failure, max_output_bytes).await {
                Ok(false) => (
                    refusal::FFMPEG_NOT_FOUND,
                    "No ffmpeg was found at the ffmpeg path on the host.".to_string(),
                ),
                Ok(true) => (
                    refusal::FFMPEG_NOT_EXECUTABLE,
                    "The ffmpeg path on the host is not an executable program.".to_string(),
                ),
                Err(error) => {
                    return ProbeOutcome::from_capture(
                        error,
                        max_output_bytes,
                        SshProbeFacts::default(),
                    );
                }
            }
        } else {
            (failure.reason(), failure.message.clone())
        };
        let facts = match &failure.kind {
            SshFailureKind::ExitStatus { code } => SshProbeFacts {
                exit_status: Some(*code),
                ..SshProbeFacts::default()
            },
            SshFailureKind::Signal { signal, .. } => SshProbeFacts {
                signal: Some(signal.clone()),
                ..SshProbeFacts::default()
            },
            _ => SshProbeFacts::default(),
        };
        return ProbeOutcome::failed(reason, message, facts);
    }
    let Some(version) = version_line(&ran.stdout) else {
        return ProbeOutcome::failed(
            refusal::FFMPEG_NO_VERSION,
            "ffmpeg ran and printed no version line.",
            SshProbeFacts::default(),
        );
    };
    let mut facts = SshProbeFacts {
        ffmpeg_version: Some(version),
        capabilities: Some(version_only_capabilities()),
        ..SshProbeFacts::default()
    };
    match check_scratch(provider, &host.scratch_dir, max_output_bytes).await {
        Ok(scratch) => facts.scratch = scratch,
        Err(error) => return ProbeOutcome::from_capture(error, max_output_bytes, facts),
    }
    match facts.scratch {
        ScratchCheck::Missing => ProbeOutcome::failed(
            refusal::SCRATCH_DIR_MISSING,
            "The scratch folder is not a folder on the host.",
            facts,
        ),
        ScratchCheck::NotWritable => ProbeOutcome::failed(
            refusal::SCRATCH_DIR_NOT_WRITABLE,
            "A file could not be created in the scratch folder on the host.",
            facts,
        ),
        ScratchCheck::Writable | ScratchCheck::NotChecked => ProbeOutcome {
            reason: None,
            message: None,
            facts,
        },
    }
}

/// Whether the ffmpeg path names a file on the host, after the shell could
/// not run it. Shells differ on the status they give a missing program and
/// one they cannot run (126 or 127), so an absolute path is checked with
/// `test -e`; a bare program name goes by the status alone.
async fn ffmpeg_exists(
    provider: &SshTunnelProvider,
    ffmpeg_path: &str,
    failure: &SshFailure,
    max_output_bytes: usize,
) -> Result<bool, CaptureError> {
    if !ffmpeg_path.starts_with('/') {
        return Ok(failure.kind
            != SshFailureKind::ExitStatus {
                code: SHELL_NOT_FOUND,
            });
    }
    let found = capture(
        provider,
        &[
            "test".to_string(),
            "-e".to_string(),
            ffmpeg_path.to_string(),
        ],
        max_output_bytes,
    )
    .await?;
    Ok(found.exit == RemoteExit::Status(0))
}

/// The first line of `ffmpeg -version`, without control characters and cut
/// to [`MAX_VERSION_LINE_CHARS`].
fn version_line(stdout: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stdout);
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let line: String = line
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_VERSION_LINE_CHARS)
        .collect();
    (!line.is_empty()).then_some(line)
}

/// The capabilities `ffmpeg -version` alone can tell: none of the listings.
/// They are all named as unavailable, so nothing (no encoder in particular)
/// is offered from this probe.
fn version_only_capabilities() -> WorkerCapabilities {
    WorkerCapabilities {
        ffmpeg: WorkerFfmpegCapabilities {
            unavailable: vec![
                WorkerFfmpegListing::Decoders,
                WorkerFfmpegListing::Encoders,
                WorkerFfmpegListing::EncoderHelp,
                WorkerFfmpegListing::Hwaccels,
                WorkerFfmpegListing::Demuxers,
                WorkerFfmpegListing::Muxers,
                WorkerFfmpegListing::Filters,
                WorkerFfmpegListing::BitstreamFilters,
                WorkerFfmpegListing::Protocols,
                WorkerFfmpegListing::BuildConf,
            ],
            ..WorkerFfmpegCapabilities::default()
        },
        ..WorkerCapabilities::default()
    }
}

/// Check the scratch folder: it is a folder, and a file can be created in
/// it. The check creates one empty file with `mktemp`, whose name starts
/// with [`PROBE_FILE_PREFIX`] and a fresh UUID, and removes exactly the path
/// `mktemp` printed, once that path is confirmed to be the one asked for.
/// `rm` runs without `-r` or `-f`, on that one path. Nothing else on the host
/// is created or removed.
async fn check_scratch(
    provider: &SshTunnelProvider,
    dir: &str,
    max_output_bytes: usize,
) -> Result<ScratchCheck, CaptureError> {
    // The commands are POSIX; a Windows host's folder is not checked.
    if !dir.starts_with('/') {
        return Ok(ScratchCheck::NotChecked);
    }
    let is_dir = capture(
        provider,
        &["test".to_string(), "-d".to_string(), dir.to_string()],
        max_output_bytes,
    )
    .await?;
    if is_dir.exit != RemoteExit::Status(0) {
        return Ok(ScratchCheck::Missing);
    }
    let stem = format!(
        "{}/{PROBE_FILE_PREFIX}{}.",
        dir.trim_end_matches('/'),
        uuid::Uuid::new_v4().simple()
    );
    let template = format!("{stem}{}", "X".repeat(PROBE_FILE_RANDOM_CHARS));
    let made = capture(
        provider,
        &["mktemp".to_string(), template],
        max_output_bytes,
    )
    .await?;
    if made.exit != RemoteExit::Status(0) {
        return Ok(ScratchCheck::NotWritable);
    }
    let printed = String::from_utf8_lossy(&made.stdout);
    let path = printed.strip_suffix('\n').unwrap_or(&printed);
    if !is_probe_file(path, &stem) {
        warn!(
            scratch_dir = dir,
            "mktemp printed an unexpected path; the probe left its file in place"
        );
        return Ok(ScratchCheck::NotChecked);
    }
    let removed = capture(
        provider,
        &["rm".to_string(), "--".to_string(), path.to_string()],
        max_output_bytes,
    )
    .await?;
    if removed.exit != RemoteExit::Status(0) {
        warn!(
            probe_file = path,
            "the probe could not remove the empty file it created in the scratch folder"
        );
    }
    Ok(ScratchCheck::Writable)
}

/// Whether `path` is `stem` followed by exactly the characters `mktemp`
/// fills in, so removing it can only remove the file the probe created.
fn is_probe_file(path: &str, stem: &str) -> bool {
    path.strip_prefix(stem).is_some_and(|random| {
        random.len() == PROBE_FILE_RANDOM_CHARS
            && random.bytes().all(|byte| byte.is_ascii_alphanumeric())
    })
}

/// What a short command printed and how it ended.
struct Captured {
    stdout: Vec<u8>,
    exit: RemoteExit,
}

enum CaptureError {
    /// A stream went past the bound; the command was ended.
    TooLarge,
    Failed(SshFailure),
}

enum ReadError {
    TooLarge,
    /// The stream was cut short; how the command ended says why.
    CutShort,
}

/// Run a short command and keep its standard output, reading standard
/// output and standard error on separate tasks, each up to `max_bytes`.
async fn capture(
    provider: &SshTunnelProvider,
    argv: &[String],
    max_bytes: usize,
) -> Result<Captured, CaptureError> {
    let mut command = provider
        .exec(argv)
        .await
        .map_err(|error| CaptureError::Failed(classify_tunnel_error(&error)))?;
    // No input: end standard input at once.
    drop(command.stdin.take());
    let (Some(stdout), Some(stderr)) = (command.stdout.take(), command.stderr.take()) else {
        return Err(CaptureError::Failed(SshFailure {
            kind: SshFailureKind::ChannelClosed,
            message: "the command's output streams were not available".to_string(),
        }));
    };
    let mut out = AbortOnDrop::spawn(read_bounded(stdout, max_bytes, true));
    let mut err = AbortOnDrop::spawn(read_bounded(stderr, max_bytes, false));
    let mut kept = None;
    let mut stderr_done = false;
    while kept.is_none() || !stderr_done {
        let (is_stdout, read) = tokio::select! {
            read = &mut out, if kept.is_none() => (true, read),
            read = &mut err, if !stderr_done => (false, read),
        };
        let bytes = match read {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(ReadError::TooLarge)) => {
                let _ = command.terminate().await;
                return Err(CaptureError::TooLarge);
            }
            Ok(Err(ReadError::CutShort)) | Err(_) => Vec::new(),
        };
        if is_stdout {
            kept = Some(bytes);
        } else {
            stderr_done = true;
        }
    }
    let exit = command
        .wait()
        .await
        .map_err(|error| CaptureError::Failed(classify_tunnel_error(&error)))?;
    Ok(Captured {
        stdout: kept.unwrap_or_default(),
        exit,
    })
}

async fn read_bounded(
    mut stream: RemoteOutput,
    max_bytes: usize,
    keep: bool,
) -> Result<Vec<u8>, ReadError> {
    let mut kept = Vec::new();
    let mut total = 0usize;
    let mut buffer = vec![0u8; 32 * 1024];
    loop {
        let read = stream
            .read(&mut buffer)
            .await
            .map_err(|_| ReadError::CutShort)?;
        if read == 0 {
            return Ok(kept);
        }
        total = total.saturating_add(read);
        if total > max_bytes {
            return Err(ReadError::TooLarge);
        }
        if keep {
            kept.extend_from_slice(&buffer[..read]);
        }
    }
}

#[cfg(test)]
#[path = "executor_tests.rs"]
mod tests;
