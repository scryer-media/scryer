//! Stable names for the conditions an SSH transcode host request is refused
//! on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released.

/// A condition an SSH transcode host request is refused on, or a session to one failed with: one variant per condition, each with its stable wire code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranscodeSshHostReason {
    /// No worker path was given.
    WorkerPathRequired,
    /// The worker path is too long, starts with `-`, holds a control
    /// character or (as a POSIX path) a backslash, or is not an absolute path.
    WorkerPathInvalid,
    /// The host has no name.
    NameRequired,
    /// The host's name is longer than a name may be.
    NameTooLong,
    /// Another SSH host already has this name.
    NameTaken,
    /// No SSH host has the given id.
    NotFound,
    /// As many SSH hosts are registered as an instance may hold.
    LimitReached,
    /// No proxy configuration was chosen.
    ProxyRequired,
    /// No proxy configuration has the chosen id.
    ProxyNotFound,
    /// The chosen proxy configuration is not an SSH tunnel.
    ProxyNotSshTunnel,
    /// An enabled host was given a proxy configuration that is turned off.
    ProxyDisabled,
    /// The ffmpeg path is empty, too long, holds a control character, or is
    /// neither a bare program name nor an absolute path.
    FfmpegPathInvalid,
    /// No scratch folder was given.
    ScratchDirRequired,
    /// The scratch folder is too long, holds a backslash in a POSIX path, or
    /// is not an absolute path.
    ScratchDirInvalid,
    /// The proxy configuration cannot be turned into an SSH session: no
    /// username, no usable private key, or an unusable address.
    ProxyUnusable,
    /// The host presented a host key other than the one pinned for its proxy.
    HostKeyMismatch,
    /// No SSH session could be set up: the host did not answer, or the
    /// transport or key exchange failed.
    ConnectFailed,
    /// The host refused the proxy configuration's credentials.
    AuthFailed,
    /// The host refused to run a command.
    ExecRefused,
    /// A command's channel closed before the command reported how it ended.
    ChannelClosed,
    /// The SSH connection ended while a command was running.
    ConnectionLost,
    /// The scratch folder holds a character a pass's file names or segment
    /// list would misread: `%` or a control character such as a newline.
    ScratchDirUnsafe,
}

impl TranscodeSshHostReason {
    /// Every variant, in the order the codes are listed.
    pub const ALL: [Self; 22] = [
        Self::WorkerPathRequired,
        Self::WorkerPathInvalid,
        Self::NameRequired,
        Self::NameTooLong,
        Self::NameTaken,
        Self::NotFound,
        Self::LimitReached,
        Self::ProxyRequired,
        Self::ProxyNotFound,
        Self::ProxyNotSshTunnel,
        Self::ProxyDisabled,
        Self::FfmpegPathInvalid,
        Self::ScratchDirRequired,
        Self::ScratchDirInvalid,
        Self::ProxyUnusable,
        Self::HostKeyMismatch,
        Self::ConnectFailed,
        Self::AuthFailed,
        Self::ExecRefused,
        Self::ChannelClosed,
        Self::ConnectionLost,
        Self::ScratchDirUnsafe,
    ];

    /// The stable wire code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::WorkerPathRequired => "TRANSCODE_SSH_HOST_WORKER_PATH_REQUIRED",
            Self::WorkerPathInvalid => "TRANSCODE_SSH_HOST_WORKER_PATH_INVALID",
            Self::NameRequired => "TRANSCODE_SSH_HOST_NAME_REQUIRED",
            Self::NameTooLong => "TRANSCODE_SSH_HOST_NAME_TOO_LONG",
            Self::NameTaken => "TRANSCODE_SSH_HOST_NAME_TAKEN",
            Self::NotFound => "TRANSCODE_SSH_HOST_NOT_FOUND",
            Self::LimitReached => "TRANSCODE_SSH_HOST_LIMIT_REACHED",
            Self::ProxyRequired => "TRANSCODE_SSH_HOST_PROXY_REQUIRED",
            Self::ProxyNotFound => "TRANSCODE_SSH_HOST_PROXY_NOT_FOUND",
            Self::ProxyNotSshTunnel => "TRANSCODE_SSH_HOST_PROXY_NOT_SSH_TUNNEL",
            Self::ProxyDisabled => "TRANSCODE_SSH_HOST_PROXY_DISABLED",
            Self::FfmpegPathInvalid => "TRANSCODE_SSH_HOST_FFMPEG_PATH_INVALID",
            Self::ScratchDirRequired => "TRANSCODE_SSH_HOST_SCRATCH_DIR_REQUIRED",
            Self::ScratchDirInvalid => "TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID",
            Self::ProxyUnusable => "TRANSCODE_SSH_HOST_PROXY_UNUSABLE",
            Self::HostKeyMismatch => "TRANSCODE_SSH_HOST_HOST_KEY_MISMATCH",
            Self::ConnectFailed => "TRANSCODE_SSH_HOST_CONNECT_FAILED",
            Self::AuthFailed => "TRANSCODE_SSH_HOST_AUTH_FAILED",
            Self::ExecRefused => "TRANSCODE_SSH_HOST_EXEC_REFUSED",
            Self::ChannelClosed => "TRANSCODE_SSH_HOST_CHANNEL_CLOSED",
            Self::ConnectionLost => "TRANSCODE_SSH_HOST_CONNECTION_LOST",
            Self::ScratchDirUnsafe => "TRANSCODE_SSH_HOST_SCRATCH_DIR_UNSAFE",
        }
    }

    /// The variant a code names; `None` for a code this build does not know.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|variant| variant.code() == code)
    }
}

/// The code of [`TranscodeSshHostReason::NameRequired`].
pub const NAME_REQUIRED: &str = TranscodeSshHostReason::NameRequired.code();
/// The code of [`TranscodeSshHostReason::NameTooLong`].
pub const NAME_TOO_LONG: &str = TranscodeSshHostReason::NameTooLong.code();
/// The code of [`TranscodeSshHostReason::NameTaken`].
pub const NAME_TAKEN: &str = TranscodeSshHostReason::NameTaken.code();
/// The code of [`TranscodeSshHostReason::NotFound`].
pub const NOT_FOUND: &str = TranscodeSshHostReason::NotFound.code();
/// The code of [`TranscodeSshHostReason::LimitReached`].
pub const LIMIT_REACHED: &str = TranscodeSshHostReason::LimitReached.code();
/// The code of [`TranscodeSshHostReason::ProxyRequired`].
pub const PROXY_REQUIRED: &str = TranscodeSshHostReason::ProxyRequired.code();
/// The code of [`TranscodeSshHostReason::ProxyNotFound`].
pub const PROXY_NOT_FOUND: &str = TranscodeSshHostReason::ProxyNotFound.code();
/// The code of [`TranscodeSshHostReason::ProxyNotSshTunnel`].
pub const PROXY_NOT_SSH_TUNNEL: &str = TranscodeSshHostReason::ProxyNotSshTunnel.code();
/// The code of [`TranscodeSshHostReason::ProxyDisabled`].
pub const PROXY_DISABLED: &str = TranscodeSshHostReason::ProxyDisabled.code();
/// The code of [`TranscodeSshHostReason::FfmpegPathInvalid`].
pub const FFMPEG_PATH_INVALID: &str = TranscodeSshHostReason::FfmpegPathInvalid.code();
/// The code of [`TranscodeSshHostReason::WorkerPathRequired`].
pub const WORKER_PATH_REQUIRED: &str = TranscodeSshHostReason::WorkerPathRequired.code();
/// The code of [`TranscodeSshHostReason::WorkerPathInvalid`].
pub const WORKER_PATH_INVALID: &str = TranscodeSshHostReason::WorkerPathInvalid.code();
/// The code of [`TranscodeSshHostReason::ScratchDirRequired`].
pub const SCRATCH_DIR_REQUIRED: &str = TranscodeSshHostReason::ScratchDirRequired.code();
/// The code of [`TranscodeSshHostReason::ScratchDirInvalid`].
pub const SCRATCH_DIR_INVALID: &str = TranscodeSshHostReason::ScratchDirInvalid.code();

// Why the SSH session to a host, or the worker command started over it,
// failed. A started worker's last exit carries one of these.

/// The code of [`TranscodeSshHostReason::ProxyUnusable`].
pub const PROXY_UNUSABLE: &str = TranscodeSshHostReason::ProxyUnusable.code();
/// The code of [`TranscodeSshHostReason::HostKeyMismatch`].
pub const HOST_KEY_MISMATCH: &str = TranscodeSshHostReason::HostKeyMismatch.code();
/// The code of [`TranscodeSshHostReason::ConnectFailed`].
pub const CONNECT_FAILED: &str = TranscodeSshHostReason::ConnectFailed.code();
/// The code of [`TranscodeSshHostReason::AuthFailed`].
pub const AUTH_FAILED: &str = TranscodeSshHostReason::AuthFailed.code();
/// The code of [`TranscodeSshHostReason::ExecRefused`].
pub const EXEC_REFUSED: &str = TranscodeSshHostReason::ExecRefused.code();
/// The code of [`TranscodeSshHostReason::ChannelClosed`].
pub const CHANNEL_CLOSED: &str = TranscodeSshHostReason::ChannelClosed.code();
/// The code of [`TranscodeSshHostReason::ConnectionLost`].
pub const CONNECTION_LOST: &str = TranscodeSshHostReason::ConnectionLost.code();
/// The code of [`TranscodeSshHostReason::ScratchDirUnsafe`].
pub const SCRATCH_DIR_UNSAFE: &str = TranscodeSshHostReason::ScratchDirUnsafe.code();

/// Every reason owned by SSH transcode hosts.
pub const ALL: &[&str] = &[
    WORKER_PATH_REQUIRED,
    WORKER_PATH_INVALID,
    NAME_REQUIRED,
    NAME_TOO_LONG,
    NAME_TAKEN,
    NOT_FOUND,
    LIMIT_REACHED,
    PROXY_REQUIRED,
    PROXY_NOT_FOUND,
    PROXY_NOT_SSH_TUNNEL,
    PROXY_DISABLED,
    FFMPEG_PATH_INVALID,
    SCRATCH_DIR_REQUIRED,
    SCRATCH_DIR_INVALID,
    PROXY_UNUSABLE,
    HOST_KEY_MISMATCH,
    CONNECT_FAILED,
    AUTH_FAILED,
    EXEC_REFUSED,
    CHANNEL_CLOSED,
    CONNECTION_LOST,
    SCRATCH_DIR_UNSAFE,
];

/// The most SSH hosts an instance may hold.
pub const MAX_SSH_HOSTS_FACT: &str = "maxSshHosts";
/// The longest a name may be, in characters.
pub const MAX_NAME_CHARS_FACT: &str = "maxNameChars";
/// The longest a path may be, in characters.
pub const MAX_PATH_CHARS_FACT: &str = "maxPathChars";

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[MAX_SSH_HOSTS_FACT, MAX_NAME_CHARS_FACT, MAX_PATH_CHARS_FACT];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in ALL {
            assert!(reason.starts_with("TRANSCODE_SSH_HOST_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
    }

    #[test]
    fn every_reason_has_one_listed_code_that_reads_back() {
        assert_eq!(TranscodeSshHostReason::ALL.len(), ALL.len());
        for (reason, code) in TranscodeSshHostReason::ALL.into_iter().zip(ALL) {
            assert_eq!(reason.code(), *code);
            assert_eq!(TranscodeSshHostReason::from_code(code), Some(reason));
        }
        assert_eq!(
            TranscodeSshHostReason::from_code("TRANSCODE_SSH_HOST_SYNTHETIC"),
            None
        );
    }

    #[test]
    fn released_codes_are_unchanged() {
        let codes: Vec<&str> = TranscodeSshHostReason::ALL
            .into_iter()
            .map(TranscodeSshHostReason::code)
            .collect();
        assert_eq!(
            codes,
            [
                "TRANSCODE_SSH_HOST_WORKER_PATH_REQUIRED",
                "TRANSCODE_SSH_HOST_WORKER_PATH_INVALID",
                "TRANSCODE_SSH_HOST_NAME_REQUIRED",
                "TRANSCODE_SSH_HOST_NAME_TOO_LONG",
                "TRANSCODE_SSH_HOST_NAME_TAKEN",
                "TRANSCODE_SSH_HOST_NOT_FOUND",
                "TRANSCODE_SSH_HOST_LIMIT_REACHED",
                "TRANSCODE_SSH_HOST_PROXY_REQUIRED",
                "TRANSCODE_SSH_HOST_PROXY_NOT_FOUND",
                "TRANSCODE_SSH_HOST_PROXY_NOT_SSH_TUNNEL",
                "TRANSCODE_SSH_HOST_PROXY_DISABLED",
                "TRANSCODE_SSH_HOST_FFMPEG_PATH_INVALID",
                "TRANSCODE_SSH_HOST_SCRATCH_DIR_REQUIRED",
                "TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID",
                "TRANSCODE_SSH_HOST_PROXY_UNUSABLE",
                "TRANSCODE_SSH_HOST_HOST_KEY_MISMATCH",
                "TRANSCODE_SSH_HOST_CONNECT_FAILED",
                "TRANSCODE_SSH_HOST_AUTH_FAILED",
                "TRANSCODE_SSH_HOST_EXEC_REFUSED",
                "TRANSCODE_SSH_HOST_CHANNEL_CLOSED",
                "TRANSCODE_SSH_HOST_CONNECTION_LOST",
                "TRANSCODE_SSH_HOST_SCRATCH_DIR_UNSAFE",
            ]
        );
    }

    #[test]
    fn every_fact_key_is_a_distinct_camel_case_extension_name() {
        let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
        assert_eq!(distinct.len(), ALL_FACTS.len());
        for key in ALL_FACTS {
            assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
            assert!(!matches!(*key, "code" | "reason"), "{key}");
        }
    }
}
