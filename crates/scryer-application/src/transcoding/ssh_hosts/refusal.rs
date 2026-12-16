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
/// character, or is not an absolute path.
pub const WORKER_PATH_INVALID: &str = "TRANSCODE_SSH_HOST_WORKER_PATH_INVALID";
/// No scratch folder was given.
pub const SCRATCH_DIR_REQUIRED: &str = "TRANSCODE_SSH_HOST_SCRATCH_DIR_REQUIRED";
/// The scratch folder is too long or is not an absolute path.
pub const SCRATCH_DIR_INVALID: &str = "TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID";

// Why talking to an SSH host, or a command run on it, failed. A probe stores
// one of these as its result; a remote ffmpeg run ends with one.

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
/// The host refused a remote port forward.
pub const FORWARD_REFUSED: &str = "TRANSCODE_SSH_HOST_FORWARD_REFUSED";
/// A remote port forward did not open within the probe's time bound.
pub const FORWARD_TIMED_OUT: &str = "TRANSCODE_SSH_HOST_FORWARD_TIMED_OUT";
/// A command's channel closed before the command reported how it ended.
pub const CHANNEL_CLOSED: &str = "TRANSCODE_SSH_HOST_CHANNEL_CLOSED";
/// The SSH connection ended while a command was running.
pub const CONNECTION_LOST: &str = "TRANSCODE_SSH_HOST_CONNECTION_LOST";
/// The host's shell found no program at the ffmpeg path.
pub const FFMPEG_NOT_FOUND: &str = "TRANSCODE_SSH_HOST_FFMPEG_NOT_FOUND";
/// The program at the ffmpeg path is not executable.
pub const FFMPEG_NOT_EXECUTABLE: &str = "TRANSCODE_SSH_HOST_FFMPEG_NOT_EXECUTABLE";
/// ffmpeg exited with a status other than 0; see `exitStatus`.
pub const FFMPEG_EXITED_NON_ZERO: &str = "TRANSCODE_SSH_HOST_FFMPEG_EXITED_NON_ZERO";
/// ffmpeg was ended by a signal; see `signal`.
pub const FFMPEG_SIGNALLED: &str = "TRANSCODE_SSH_HOST_FFMPEG_SIGNALLED";
/// ffmpeg ran and printed no version line.
pub const FFMPEG_NO_VERSION: &str = "TRANSCODE_SSH_HOST_FFMPEG_NO_VERSION";
/// A probe command printed more than a probe reads; see `maxOutputBytes`.
pub const PROBE_OUTPUT_TOO_LARGE: &str = "TRANSCODE_SSH_HOST_PROBE_OUTPUT_TOO_LARGE";
/// The probe did not finish in time; see `timeoutSeconds`.
pub const PROBE_TIMED_OUT: &str = "TRANSCODE_SSH_HOST_PROBE_TIMED_OUT";
/// The scratch folder does not exist on the host.
pub const SCRATCH_DIR_MISSING: &str = "TRANSCODE_SSH_HOST_SCRATCH_DIR_MISSING";
/// The scratch folder exists, and the probe could not create a file in it.
pub const SCRATCH_DIR_NOT_WRITABLE: &str = "TRANSCODE_SSH_HOST_SCRATCH_DIR_NOT_WRITABLE";
/// The scratch folder holds a character a pass's file names or segment
/// list would misread: `%` or a control character such as a newline.
pub const SCRATCH_DIR_UNSAFE: &str = "TRANSCODE_SSH_HOST_SCRATCH_DIR_UNSAFE";
/// The probe could not confirm a file can be created in the scratch folder:
/// `mktemp` printed something other than the file it was asked to make.
pub const SCRATCH_DIR_UNVERIFIED: &str = "TRANSCODE_SSH_HOST_SCRATCH_DIR_UNVERIFIED";
/// The host's ffmpeg is older than the oldest release passes run with, or
/// its release cannot be read from its version line.
pub const FFMPEG_TOO_OLD: &str = "TRANSCODE_SSH_HOST_FFMPEG_TOO_OLD";
/// A command run through the host's login shell did not print exactly what
/// it was given: the shell is not POSIX, or its startup files print output.
pub const SHELL_UNSUPPORTED: &str = "TRANSCODE_SSH_HOST_SHELL_UNSUPPORTED";
/// The host is not one SSH transcoding supports yet: its scratch folder is
/// not a POSIX path (Windows hosts are not supported).
pub const HOST_OS_UNSUPPORTED: &str = "TRANSCODE_SSH_HOST_OS_UNSUPPORTED";
/// A remote ffmpeg run was cancelled.
pub const RUN_CANCELLED: &str = "TRANSCODE_SSH_HOST_RUN_CANCELLED";
/// Not a refusal: a remote ffmpeg run exited with status 0. Listed so every
/// way a run ends has a code.
pub const RUN_FINISHED: &str = "TRANSCODE_SSH_HOST_RUN_FINISHED";
/// Writing the stream a remote ffmpeg sent back failed on Scryer's side, so
/// the run was stopped.
pub const RUN_SIDE_WRITE_FAILED: &str = "TRANSCODE_SSH_HOST_RUN_SIDE_WRITE_FAILED";
/// The run folder on the host could not be entered.
pub const RUN_DIR_UNUSABLE: &str = "TRANSCODE_SSH_HOST_RUN_DIR_UNUSABLE";
/// The pid file on the host could not be written, so ffmpeg was ended
/// before it did any work.
pub const RUN_PID_FILE_UNWRITABLE: &str = "TRANSCODE_SSH_HOST_RUN_PID_FILE_UNWRITABLE";
/// A command on the host did not finish within its time bound.
pub const RUN_TIMED_OUT: &str = "TRANSCODE_SSH_HOST_RUN_TIMED_OUT";
/// A command on the host gave an answer that could not be read.
pub const HOST_ANSWER_UNREADABLE: &str = "TRANSCODE_SSH_HOST_HOST_ANSWER_UNREADABLE";
/// A process still runs under the pid an earlier run recorded and cannot be
/// tied to that run, so it was left alone and no run starts on the host.
pub const PRIOR_RUN_UNVERIFIED: &str = "TRANSCODE_SSH_HOST_PRIOR_RUN_UNVERIFIED";
/// An earlier run's ffmpeg is still running on the host and did not end.
pub const PRIOR_RUN_STUCK: &str = "TRANSCODE_SSH_HOST_PRIOR_RUN_STUCK";
/// The host's scratch folder has less free space than a run needs. The job
/// waits.
pub const SCRATCH_LOW: &str = "TRANSCODE_SSH_HOST_SCRATCH_LOW";
/// The host's scratch folder fell below the free-space floor during a run,
/// so the run was stopped.
pub const RUN_SCRATCH_FULL: &str = "TRANSCODE_SSH_HOST_RUN_SCRATCH_FULL";
/// A remote ffmpeg made no progress for too long and was stopped.
pub const RUN_STALLED: &str = "TRANSCODE_SSH_HOST_RUN_STALLED";
/// The host could not open a forward for reading the source through the SSH
/// connection. Its facts name the cause, as the code of the SSH failure's
/// kind (`forwardCause`), and where the host was asked to listen
/// (`forwardAddress`). Jobs whose source is mapped on the host still run
/// there; the others go to another executor or wait.
pub const FORWARD_UNAVAILABLE: &str = "TRANSCODE_SSH_HOST_FORWARD_UNAVAILABLE";
/// The mapped source on the host is not the file Scryer holds, so the pass
/// read the source through the SSH connection instead.
pub const MAPPED_SOURCE_DIFFERS: &str = "TRANSCODE_SSH_HOST_MAPPED_SOURCE_DIFFERS";
/// The mapped source could not be read on the host, so the pass read the
/// source through the SSH connection instead.
pub const MAPPED_SOURCE_UNREADABLE: &str = "TRANSCODE_SSH_HOST_MAPPED_SOURCE_UNREADABLE";
/// The host's probe passed and the readiness checks after it (scratch free
/// space and the forward) have not run for that probe: it was kept before
/// those checks existed.
pub const READINESS_NOT_CHECKED: &str = "TRANSCODE_SSH_HOST_READINESS_NOT_CHECKED";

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
    FORWARD_REFUSED,
    FORWARD_TIMED_OUT,
    CHANNEL_CLOSED,
    CONNECTION_LOST,
    FFMPEG_NOT_FOUND,
    FFMPEG_NOT_EXECUTABLE,
    FFMPEG_EXITED_NON_ZERO,
    FFMPEG_SIGNALLED,
    FFMPEG_NO_VERSION,
    PROBE_OUTPUT_TOO_LARGE,
    PROBE_TIMED_OUT,
    SCRATCH_DIR_MISSING,
    SCRATCH_DIR_NOT_WRITABLE,
    SCRATCH_DIR_UNSAFE,
    SCRATCH_DIR_UNVERIFIED,
    FFMPEG_TOO_OLD,
    SHELL_UNSUPPORTED,
    HOST_OS_UNSUPPORTED,
    RUN_CANCELLED,
    RUN_FINISHED,
    RUN_SIDE_WRITE_FAILED,
    RUN_DIR_UNUSABLE,
    RUN_PID_FILE_UNWRITABLE,
    RUN_TIMED_OUT,
    HOST_ANSWER_UNREADABLE,
    PRIOR_RUN_UNVERIFIED,
    PRIOR_RUN_STUCK,
    SCRATCH_LOW,
    RUN_SCRATCH_FULL,
    RUN_STALLED,
    FORWARD_UNAVAILABLE,
    MAPPED_SOURCE_DIFFERS,
    MAPPED_SOURCE_UNREADABLE,
    READINESS_NOT_CHECKED,
];

/// The most SSH hosts an instance may hold.
pub const MAX_SSH_HOSTS_FACT: &str = "maxSshHosts";
/// The longest a name may be, in characters.
pub const MAX_NAME_CHARS_FACT: &str = "maxNameChars";
/// The longest a path may be, in characters.
pub const MAX_PATH_CHARS_FACT: &str = "maxPathChars";
/// The status a remote command exited with.
pub const EXIT_STATUS_FACT: &str = "exitStatus";
/// The signal that ended a remote command, without the `SIG` prefix.
pub const SIGNAL_FACT: &str = "signal";
/// The most bytes a probe reads from one command's output.
pub const MAX_OUTPUT_BYTES_FACT: &str = "maxOutputBytes";
/// How long a probe may take, in seconds.
pub const TIMEOUT_SECONDS_FACT: &str = "timeoutSeconds";
/// The free bytes in a host's scratch folder.
pub const FREE_BYTES_FACT: &str = "freeBytes";
/// The free bytes a host's scratch folder must keep.
pub const FLOOR_BYTES_FACT: &str = "floorBytes";
/// How long a run went without progress, in seconds.
pub const STALL_SECONDS_FACT: &str = "stallSeconds";
/// Why a forward failed: a code from this list for the SSH failure's kind,
/// such as [`FORWARD_REFUSED`] when the host's SSH server refuses to forward
/// ports for the user.
pub const FORWARD_CAUSE_FACT: &str = "forwardCause";
/// The address on the host a forward was asked to listen on.
pub const FORWARD_ADDRESS_FACT: &str = "forwardAddress";

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[
    FREE_BYTES_FACT,
    FLOOR_BYTES_FACT,
    STALL_SECONDS_FACT,
    MAX_SSH_HOSTS_FACT,
    MAX_NAME_CHARS_FACT,
    MAX_PATH_CHARS_FACT,
    EXIT_STATUS_FACT,
    SIGNAL_FACT,
    MAX_OUTPUT_BYTES_FACT,
    TIMEOUT_SECONDS_FACT,
    FORWARD_CAUSE_FACT,
    FORWARD_ADDRESS_FACT,
];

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
