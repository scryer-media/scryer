//! Stable names for the conditions an SSH transcode host request is refused
//! on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released.

/// The host has no name.
pub const NAME_REQUIRED: &str = "TRANSCODE_SSH_HOST_NAME_REQUIRED";
/// The host's name is longer than a name may be.
pub const NAME_TOO_LONG: &str = "TRANSCODE_SSH_HOST_NAME_TOO_LONG";
/// Another SSH host already has this name.
pub const NAME_TAKEN: &str = "TRANSCODE_SSH_HOST_NAME_TAKEN";
/// No SSH host has the given id.
pub const NOT_FOUND: &str = "TRANSCODE_SSH_HOST_NOT_FOUND";
/// As many SSH hosts are registered as an instance may hold.
pub const LIMIT_REACHED: &str = "TRANSCODE_SSH_HOST_LIMIT_REACHED";
/// No proxy configuration was chosen.
pub const PROXY_REQUIRED: &str = "TRANSCODE_SSH_HOST_PROXY_REQUIRED";
/// No proxy configuration has the chosen id.
pub const PROXY_NOT_FOUND: &str = "TRANSCODE_SSH_HOST_PROXY_NOT_FOUND";
/// The chosen proxy configuration is not an SSH tunnel.
pub const PROXY_NOT_SSH_TUNNEL: &str = "TRANSCODE_SSH_HOST_PROXY_NOT_SSH_TUNNEL";
/// An enabled host was given a proxy configuration that is turned off.
pub const PROXY_DISABLED: &str = "TRANSCODE_SSH_HOST_PROXY_DISABLED";
/// The ffmpeg path is empty, too long, holds a control character, or is
/// neither a bare program name nor an absolute path.
pub const FFMPEG_PATH_INVALID: &str = "TRANSCODE_SSH_HOST_FFMPEG_PATH_INVALID";
/// No worker path was given.
pub const WORKER_PATH_REQUIRED: &str = "TRANSCODE_SSH_HOST_WORKER_PATH_REQUIRED";
/// The worker path is too long, starts with `-`, holds a control
/// character or (as a POSIX path) a backslash, or is not an absolute path.
pub const WORKER_PATH_INVALID: &str = "TRANSCODE_SSH_HOST_WORKER_PATH_INVALID";
/// No scratch folder was given.
pub const SCRATCH_DIR_REQUIRED: &str = "TRANSCODE_SSH_HOST_SCRATCH_DIR_REQUIRED";
/// The scratch folder is too long, holds a backslash in a POSIX path, or
/// is not an absolute path.
pub const SCRATCH_DIR_INVALID: &str = "TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID";

// Why the SSH session to a host, or the worker command started over it,
// failed. A started worker's last exit carries one of these.

/// The proxy configuration cannot be turned into an SSH session: no
/// username, no usable private key, or an unusable address.
pub const PROXY_UNUSABLE: &str = "TRANSCODE_SSH_HOST_PROXY_UNUSABLE";
/// The host presented a host key other than the one pinned for its proxy.
pub const HOST_KEY_MISMATCH: &str = "TRANSCODE_SSH_HOST_HOST_KEY_MISMATCH";
/// No SSH session could be set up: the host did not answer, or the
/// transport or key exchange failed.
pub const CONNECT_FAILED: &str = "TRANSCODE_SSH_HOST_CONNECT_FAILED";
/// The host refused the proxy configuration's credentials.
pub const AUTH_FAILED: &str = "TRANSCODE_SSH_HOST_AUTH_FAILED";
/// The host refused to run a command.
pub const EXEC_REFUSED: &str = "TRANSCODE_SSH_HOST_EXEC_REFUSED";
/// A command's channel closed before the command reported how it ended.
pub const CHANNEL_CLOSED: &str = "TRANSCODE_SSH_HOST_CHANNEL_CLOSED";
/// The SSH connection ended while a command was running.
pub const CONNECTION_LOST: &str = "TRANSCODE_SSH_HOST_CONNECTION_LOST";
/// The scratch folder holds a character a pass's file names or segment
/// list would misread: `%` or a control character such as a newline.
pub const SCRATCH_DIR_UNSAFE: &str = "TRANSCODE_SSH_HOST_SCRATCH_DIR_UNSAFE";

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
    fn every_fact_key_is_a_distinct_camel_case_extension_name() {
        let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
        assert_eq!(distinct.len(), ALL_FACTS.len());
        for key in ALL_FACTS {
            assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
            assert!(!matches!(*key, "code" | "reason"), "{key}");
        }
    }
}
