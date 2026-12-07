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
//!
//! Once `ffmpeg -version` has run, the probe reads what the build can do
//! with the worker link's own reader ([`scryer_transcode_link::listings`]):
//! the nine listings, then the encoder help for each encoder a pass may
//! name, a few commands at a time on the host's one connection. A listing
//! that fails, runs past its time limit or prints too much is named as
//! unavailable; the probe still completes. The host is read as Linux, since
//! its record names no system. Nothing probes the host's devices, so no
//! hardware path is proven and none is offered.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_transcode_command::{FfmpegRelease, Os};
use scryer_transcode_link::checkin::FfmpegSource as LinkFfmpegSource;
use scryer_transcode_link::listings::{self, LISTINGS, Listings, MAX_LISTING, Output, Query};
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
use crate::transcoding::workers::capabilities_from_link::ffmpeg_capabilities;
use crate::{AppError, AppResult, ProxyConfigRepository, RefusalFact};

/// How long a probe may take, connection included, unless told otherwise.
pub const DEFAULT_PROBE_TIMEOUT: Duration = Duration::from_secs(60);
/// The most a probe reads from one command's standard output or standard
/// error. Far beyond anything `ffmpeg -version` prints; output past it ends
/// the probe with [`refusal::PROBE_OUTPUT_TOO_LARGE`].
pub const DEFAULT_PROBE_MAX_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
/// How long one listing command may run unless told otherwise. One that runs
/// past it is ended and named as unavailable.
pub const DEFAULT_LISTING_TIMEOUT: Duration = Duration::from_secs(20);
/// How many listing commands a probe runs at once on the host's one SSH
/// connection.
pub const LISTING_CONCURRENCY: usize = 4;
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

/// Runs its arguments at the lowest CPU priority when the host has `nice`,
/// and as they are otherwise. Every short command Scryer sends a host goes
/// through it, as the pass's ffmpeg does through the supervisor: a transcode
/// host is often a shared machine.
pub const NICE_SCRIPT: &str =
    r#"if command -v nice >/dev/null 2>&1; then exec nice -n 19 "$@"; fi; exec "$@""#;

/// `argv` run through [`NICE_SCRIPT`]; every value stays a positional
/// parameter.
pub(crate) fn niced(argv: &[String]) -> Vec<String> {
    let mut command = vec![
        "sh".to_string(),
        "-c".to_string(),
        NICE_SCRIPT.to_string(),
        "scryer-nice".to_string(),
    ];
    command.extend(argv.iter().cloned());
    command
}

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
    /// Each listing command, after `-version` and the scratch check. The
    /// listings run after the probe's own time bound, each under this one.
    pub listing_timeout: Duration,
}

impl Default for SshProbeLimits {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_PROBE_TIMEOUT,
            max_output_bytes: DEFAULT_PROBE_MAX_OUTPUT_BYTES,
            listing_timeout: DEFAULT_LISTING_TIMEOUT,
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
    /// A command ran on the host: the SSH session came up and the host
    /// answered.
    pub connected: bool,
    /// The video encoders the host's ffmpeg lists that a pass may name.
    pub listed_video_encoders: Vec<String>,
    /// The listings the probe could not read from the host's ffmpeg.
    pub unavailable_listings: Vec<WorkerFfmpegListing>,
    /// The checks the dispatcher makes after the probe passes.
    pub readiness: super::readiness::SshReadinessFacts,
    /// What the host's ffmpeg can do, from its listings; `None` when ffmpeg
    /// did not run. Kept beside the probe, not in its document, and read
    /// only when asked for.
    #[serde(skip)]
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

    /// The stable code of the first check that keeps the host from jobs:
    /// the probe's own, then the readiness checks after it; `None` when the
    /// host is ready.
    pub fn ready_reason(&self) -> Option<&str> {
        if let Some(reason) = self.reason.as_deref() {
            return Some(reason);
        }
        let readiness = &self.facts.readiness;
        if !readiness.checked {
            return Some(refusal::READINESS_NOT_CHECKED);
        }
        readiness.reason.as_deref()
    }

    /// The sentence for [`Self::ready_reason`].
    pub fn ready_message(&self) -> Option<&str> {
        if self.reason.is_some() {
            return self.message.as_deref();
        }
        let readiness = &self.facts.readiness;
        if !readiness.checked {
            return Some(super::readiness::NOT_CHECKED_MESSAGE);
        }
        readiness.message.as_deref()
    }

    /// Whether every check the dispatcher makes before giving the host a
    /// job passed.
    pub fn ready(&self) -> bool {
        self.ready_reason().is_none()
    }

    /// What the probe found, as stored.
    pub fn facts_json(&self) -> AppResult<String> {
        serde_json::to_string(&self.facts).map_err(|error| {
            AppError::Repository(format!("could not encode an SSH host probe: {error}"))
        })
    }

    /// What the host's ffmpeg can do, as stored beside the probe; `None`
    /// when the probe did not run ffmpeg.
    pub fn capabilities_json(&self) -> AppResult<Option<String>> {
        self.facts
            .capabilities
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|error| {
                AppError::Repository(format!(
                    "could not encode an SSH host's ffmpeg capabilities: {error}"
                ))
            })
    }

    /// Stored capabilities. A document this build cannot read gives none.
    pub fn capabilities_from_stored(json: &str) -> Option<WorkerCapabilities> {
        serde_json::from_str(json)
            .inspect_err(|error| {
                warn!(%error, "stored SSH host capabilities could not be read; they are dropped");
            })
            .ok()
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
        Ok(self.probe_on(&session, host).await)
    }

    /// The probe's bounds.
    pub fn limits(&self) -> SshProbeLimits {
        self.limits
    }

    /// Probe a host over a session already made for it. Whatever happens is
    /// the probe's result.
    pub async fn probe_on(
        &self,
        session: &SshHostSession,
        host: &TranscodeSshHost,
    ) -> SshFfmpegProbe {
        let probed_at = Utc::now();
        let limits = self.limits;
        let connected = std::sync::atomic::AtomicBool::new(false);
        let mut outcome = tokio::time::timeout(
            limits.timeout,
            probe_host(session, host, limits.max_output_bytes, &connected),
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
                None,
            )
        });
        outcome.facts.connected = connected.load(std::sync::atomic::Ordering::Relaxed);
        if let Some(version) = outcome.version_stdout.take() {
            let capabilities =
                read_capabilities(session.provider(), host, &version, limits.listing_timeout).await;
            outcome.facts.listed_video_encoders = capabilities
                .ffmpeg
                .video_encoders
                .iter()
                .map(|encoder| encoder.name.clone())
                .collect();
            outcome.facts.unavailable_listings = capabilities.ffmpeg.unavailable.clone();
            outcome.facts.capabilities = Some(capabilities);
        }
        SshFfmpegProbe {
            probed_at,
            reason: outcome.reason.map(str::to_string),
            message: outcome.message,
            facts: outcome.facts,
        }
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
    /// What `ffmpeg -version` printed, when it ran and exited 0: the
    /// listings are read after it.
    version_stdout: Option<Vec<u8>>,
}

impl ProbeOutcome {
    fn failed(
        reason: &'static str,
        message: impl Into<String>,
        facts: SshProbeFacts,
        version_stdout: Option<Vec<u8>>,
    ) -> Self {
        Self {
            reason: Some(reason),
            message: Some(message.into()),
            facts,
            version_stdout,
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
                None,
            ),
            CaptureError::Failed(failure) => {
                Self::failed(failure.reason(), failure.message, facts, None)
            }
        }
    }
}

async fn probe_host(
    session: &SshHostSession,
    host: &TranscodeSshHost,
    max_output_bytes: usize,
    connected: &std::sync::atomic::AtomicBool,
) -> ProbeOutcome {
    let provider = session.provider();
    // The commands below are POSIX; a host whose scratch folder is not a
    // POSIX path is not one this supports.
    if !host.scratch_dir.starts_with('/') {
        return ProbeOutcome::failed(
            refusal::HOST_OS_UNSUPPORTED,
            "SSH transcoding supports hosts with a POSIX shell and scratch folder only.",
            SshProbeFacts::default(),
            None,
        );
    }
    if let Err(error) = super::check_scratch_dir_characters(&host.scratch_dir) {
        return ProbeOutcome::failed(
            refusal::SCRATCH_DIR_UNSAFE,
            error.to_string(),
            SshProbeFacts::default(),
            None,
        );
    }
    let shell = shell_answers_exactly(provider, max_output_bytes).await;
    // A command ran on the host: the session is up.
    if matches!(shell, Ok(_) | Err(CaptureError::TooLarge)) {
        connected.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    match shell {
        Ok(true) => {}
        Ok(false) => {
            return ProbeOutcome::failed(
                refusal::SHELL_UNSUPPORTED,
                "A command run on the host did not print exactly what it was given; \
                 its shell is not POSIX or its startup files print output.",
                SshProbeFacts::default(),
                None,
            );
        }
        Err(error) => {
            return ProbeOutcome::from_capture(error, max_output_bytes, SshProbeFacts::default());
        }
    }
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
        return ProbeOutcome::failed(reason, message, facts, None);
    }
    let Some(version) = version_line(&ran.stdout) else {
        return ProbeOutcome::failed(
            refusal::FFMPEG_NO_VERSION,
            "ffmpeg ran and printed no version line.",
            SshProbeFacts::default(),
            None,
        );
    };
    // The worker's floor, and its rule that a release it cannot read is
    // below it.
    if !FfmpegRelease::from_version_line(&version).is_some_and(FfmpegRelease::meets_floor) {
        return ProbeOutcome::failed(
            refusal::FFMPEG_TOO_OLD,
            format!(
                "The host's ffmpeg is older than {}, or its release cannot be read.",
                scryer_transcode_command::FFMPEG_FLOOR
            ),
            SshProbeFacts {
                ffmpeg_version: Some(version),
                ..SshProbeFacts::default()
            },
            None,
        );
    }
    let mut facts = SshProbeFacts {
        ffmpeg_version: Some(version),
        capabilities: Some(version_only_capabilities()),
        ..SshProbeFacts::default()
    };
    let version_stdout = Some(ran.stdout);
    match check_scratch(provider, &host.scratch_dir, max_output_bytes).await {
        Ok(scratch) => facts.scratch = scratch,
        Err(error) => {
            return ProbeOutcome {
                version_stdout,
                ..ProbeOutcome::from_capture(error, max_output_bytes, facts)
            };
        }
    }
    match facts.scratch {
        ScratchCheck::Missing => ProbeOutcome::failed(
            refusal::SCRATCH_DIR_MISSING,
            "The scratch folder is not a folder on the host.",
            facts,
            version_stdout,
        ),
        ScratchCheck::NotWritable => ProbeOutcome::failed(
            refusal::SCRATCH_DIR_NOT_WRITABLE,
            "A file could not be created in the scratch folder on the host.",
            facts,
            version_stdout,
        ),
        // Not confirmed is not healthy: nothing is dispatched to it.
        ScratchCheck::NotChecked => ProbeOutcome::failed(
            refusal::SCRATCH_DIR_UNVERIFIED,
            "The probe could not confirm a file can be created in the scratch folder.",
            facts,
            version_stdout,
        ),
        ScratchCheck::Writable => ProbeOutcome {
            reason: None,
            message: None,
            facts,
            version_stdout,
        },
    }
}

/// What one listing command printed and how it exited.
pub(crate) struct ListingRun {
    pub(crate) success: bool,
    /// At most [`MAX_LISTING`]` + 1` bytes.
    pub(crate) stdout: Vec<u8>,
}

impl ListingRun {
    pub(crate) fn output(&self) -> Output<'_> {
        Output {
            success: self.success,
            stdout: &self.stdout,
        }
    }
}

/// What the host's ffmpeg can do, read from its listings with the worker
/// link's reader, after `-version` printed `version_stdout`.
async fn read_capabilities(
    provider: &SshTunnelProvider,
    host: &TranscodeSshHost,
    version_stdout: &[u8],
    limit: Duration,
) -> WorkerCapabilities {
    let Ok(version) = listings::read_version(Some(Output {
        success: true,
        stdout: version_stdout,
    })) else {
        return version_only_capabilities();
    };
    // The host record names no system; SSH hosts are read as Linux.
    let dialect = version.dialect(Os::Linux);
    let runs = run_listings(provider, &host.ffmpeg_path, &LISTINGS, limit).await;
    let mut read = read_listings(&runs);
    let help = listings::encoder_help_queries(
        dialect.as_ref(),
        read.encoders.as_deref().unwrap_or_default(),
    );
    let help_runs = run_listings(provider, &host.ffmpeg_path, &help, limit).await;
    read.encoder_help = read_encoder_help(&help, &help_runs);
    let source = if host.ffmpeg_path.starts_with('/') {
        LinkFfmpegSource::Operator
    } else {
        LinkFfmpegSource::Path
    };
    capabilities_of(source, &version, read)
}

/// What the listings printed, run in [`LISTINGS`]' order, read with the
/// worker link's reader. The encoder help is read separately
/// ([`read_encoder_help`]), once the encoders are known.
pub(crate) fn read_listings(runs: &[Option<ListingRun>]) -> Listings {
    let mut read = Listings {
        encoders: Err(listings::Unavailable::NotRun),
        decoders: Err(listings::Unavailable::NotRun),
        hwaccels: Err(listings::Unavailable::NotRun),
        demuxers: Err(listings::Unavailable::NotRun),
        muxers: Err(listings::Unavailable::NotRun),
        filters: Err(listings::Unavailable::NotRun),
        bitstream_filters: Err(listings::Unavailable::NotRun),
        protocols: Err(listings::Unavailable::NotRun),
        build_configuration: Err(listings::Unavailable::NotRun),
        encoder_help: Vec::new(),
    };
    for (query, run) in LISTINGS.iter().zip(runs) {
        let out = run.as_ref().map(ListingRun::output);
        match query {
            Query::Encoders => read.encoders = listings::read_encoders(out),
            Query::Decoders => read.decoders = listings::read_decoders(out),
            Query::Hwaccels => read.hwaccels = listings::read_hwaccels(out),
            Query::Demuxers => read.demuxers = listings::read_demuxers(out),
            Query::Muxers => read.muxers = listings::read_muxers(out),
            Query::Filters => read.filters = listings::read_filters(out),
            Query::BitstreamFilters => {
                read.bitstream_filters = listings::read_bitstream_filters(out);
            }
            Query::Protocols => read.protocols = listings::read_protocols(out),
            Query::BuildConf => {
                read.build_configuration = listings::read_build_configuration(out);
            }
            Query::Version | Query::EncoderHelp(..) => {}
        }
    }
    read
}

/// What each encoder help query printed, read in the queries' order.
pub(crate) fn read_encoder_help(
    queries: &[Query],
    runs: &[Option<ListingRun>],
) -> Vec<listings::Read<Option<scryer_transcode_link::checkin::VideoEncoderDetail>>> {
    queries
        .iter()
        .zip(runs)
        .map(|(query, run)| {
            listings::read_encoder_help(*query, run.as_ref().map(ListingRun::output))
        })
        .collect()
}

/// What an ffmpeg can do, from its version and what its listings say.
pub(crate) fn capabilities_of(
    source: LinkFfmpegSource,
    version: &listings::Version,
    read: Listings,
) -> WorkerCapabilities {
    let assembled = listings::assemble(source, version, read);
    WorkerCapabilities {
        ffmpeg: ffmpeg_capabilities(&assembled.ffmpeg.capabilities),
        hwaccels: if assembled.ffmpeg.found {
            assembled.hwaccels
        } else {
            Vec::new()
        },
        ..WorkerCapabilities::default()
    }
}

/// Run each query against the host's ffmpeg, [`LISTING_CONCURRENCY`] at a
/// time, and give what each printed in the queries' order.
async fn run_listings(
    provider: &SshTunnelProvider,
    ffmpeg_path: &str,
    queries: &[Query],
    limit: Duration,
) -> Vec<Option<ListingRun>> {
    use futures_util::stream::{self, StreamExt};
    // The futures are built first so the stream holds no closure: a
    // closure's borrow here makes the probe's future not `Send`.
    let mut runs = Vec::with_capacity(queries.len());
    for query in queries {
        let mut argv = vec![ffmpeg_path.to_string()];
        argv.extend(query.args());
        runs.push(run_listing(provider, argv, limit));
    }
    stream::iter(runs)
        .buffered(LISTING_CONCURRENCY)
        .collect()
        .await
}

/// Run one listing command: standard output kept up to [`MAX_LISTING`]` +
/// 1` bytes and the rest read and dropped, standard error read and dropped.
/// `None` when it did not start, or did not finish within `limit`; it is
/// then ended.
async fn run_listing(
    provider: &SshTunnelProvider,
    argv: Vec<String>,
    limit: Duration,
) -> Option<ListingRun> {
    let deadline = tokio::time::Instant::now() + limit;
    let mut command = tokio::time::timeout_at(deadline, provider.exec(&niced(&argv)))
        .await
        .ok()?
        .ok()?;
    drop(command.stdin.take());
    let (Some(stdout), Some(stderr)) = (command.stdout.take(), command.stderr.take()) else {
        return None;
    };
    let out = AbortOnDrop::spawn(read_capped(stdout, MAX_LISTING + 1));
    let err = AbortOnDrop::spawn(read_capped(stderr, 0));
    let finished = tokio::time::timeout_at(deadline, async {
        let stdout = out.await.unwrap_or_default();
        let _ = err.await;
        let exit = command.wait().await;
        (stdout, exit)
    })
    .await;
    match finished {
        Ok((stdout, Ok(exit))) => Some(ListingRun {
            success: exit == RemoteExit::Status(0),
            stdout,
        }),
        Ok((_, Err(_))) => None,
        Err(_) => {
            let _ = command.terminate().await;
            None
        }
    }
}

/// Read a stream to its end, keeping its first `keep` bytes and dropping
/// the rest. A stream cut short gives what was kept.
async fn read_capped(mut stream: RemoteOutput, keep: usize) -> Vec<u8> {
    let mut kept = Vec::new();
    let mut buffer = vec![0u8; 32 * 1024];
    loop {
        let Ok(read) = stream.read(&mut buffer).await else {
            return kept;
        };
        if read == 0 {
            return kept;
        }
        let room = keep.saturating_sub(kept.len()).min(read);
        kept.extend_from_slice(&buffer[..room]);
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
pub(crate) fn version_line(stdout: &[u8]) -> Option<String> {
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
pub(crate) fn version_only_capabilities() -> WorkerCapabilities {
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

/// What the shell check prints: it must come back exactly, with nothing
/// before or after it.
const SHELL_TOKEN: &str = "scryer-shell-ok";

/// Whether a trivial command run through the host's login shell prints
/// exactly [`SHELL_TOKEN`] on standard output. A shell that is not POSIX
/// misreads the quoted argument vector, and startup files that print add
/// output around it; either would corrupt a pass's side stream.
async fn shell_answers_exactly(
    provider: &SshTunnelProvider,
    max_output_bytes: usize,
) -> Result<bool, CaptureError> {
    let ran = capture(
        provider,
        &[
            "printf".to_string(),
            "%s".to_string(),
            SHELL_TOKEN.to_string(),
        ],
        max_output_bytes,
    )
    .await?;
    Ok(ran.exit == RemoteExit::Status(0) && ran.stdout == SHELL_TOKEN.as_bytes())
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
pub(super) struct Captured {
    pub(super) stdout: Vec<u8>,
    pub(super) exit: RemoteExit,
}

pub(super) enum CaptureError {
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
pub(super) async fn capture(
    provider: &SshTunnelProvider,
    argv: &[String],
    max_bytes: usize,
) -> Result<Captured, CaptureError> {
    let mut command = provider
        .exec(&niced(argv))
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
pub(crate) mod tests;
