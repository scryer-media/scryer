//! Stable names for the conditions the local ffmpeg executor refuses a
//! request on, or ends a run with before ffmpeg did its work.
//!
//! Each one travels beside the English sentence as `extensions.reason`, or as
//! the code of a run's end, so a client can say the same thing in its own
//! language instead of showing or matching the sentence. A name states the
//! condition, never the wording, and is API once released.

/// The local ffmpeg reads each source where Scryer reads it, so it takes no
/// storage mappings.
pub const NO_STORAGE_MAPPINGS: &str = "TRANSCODE_LOCAL_FFMPEG_NO_STORAGE_MAPPINGS";
/// Scryer's machine is a small host: it transcodes on remote workers and
/// SSH hosts only, so the local ffmpeg cannot be turned on and is never
/// offered.
pub const HOST_TOO_SMALL: &str = "TRANSCODE_LOCAL_FFMPEG_HOST_TOO_SMALL";
/// No managed ffmpeg is installed: the local executor is not offered, and a
/// run given to it before the ffmpeg went goes back to the queue.
pub const NOT_INSTALLED: &str = "TRANSCODE_LOCAL_FFMPEG_NOT_INSTALLED";
/// The managed ffmpeg did not run, exited with a status other than 0, or
/// printed no version line when probed.
pub const PROBE_FAILED: &str = "TRANSCODE_LOCAL_FFMPEG_PROBE_FAILED";
/// The managed ffmpeg is older than the oldest release passes run with, or
/// its release cannot be read from its version line.
pub const FFMPEG_TOO_OLD: &str = "TRANSCODE_LOCAL_FFMPEG_FFMPEG_TOO_OLD";
/// The managed ffmpeg changed after it was last probed: a run given to the
/// earlier one goes back to the queue, and the new one is probed first.
pub const FFMPEG_CHANGED: &str = "TRANSCODE_LOCAL_FFMPEG_FFMPEG_CHANGED";
/// Scryer has no transcode scratch folder, so nothing can be written.
pub const NO_SCRATCH: &str = "TRANSCODE_LOCAL_FFMPEG_NO_SCRATCH";
/// The run's folder in Scryer's scratch could not be made or cleared.
pub const RUN_DIR_UNUSABLE: &str = "TRANSCODE_LOCAL_FFMPEG_RUN_DIR_UNUSABLE";
/// The source's path cannot be given to ffmpeg as text.
pub const SOURCE_PATH_UNUSABLE: &str = "TRANSCODE_LOCAL_FFMPEG_SOURCE_PATH_UNUSABLE";
/// ffmpeg could not be started, or could not be tied to Scryer so that it
/// ends with it (it was ended at once).
pub const START_FAILED: &str = "TRANSCODE_LOCAL_FFMPEG_START_FAILED";
/// No build of the managed ffmpeg is made for Scryer's platform, or the
/// release has no artifact for it.
pub const PLATFORM_UNSUPPORTED: &str = "TRANSCODE_LOCAL_FFMPEG_PLATFORM_UNSUPPORTED";
/// An install or update of the managed ffmpeg is already running.
pub const INSTALL_IN_PROGRESS: &str = "TRANSCODE_LOCAL_FFMPEG_INSTALL_IN_PROGRESS";
/// A managed ffmpeg is already installed; it is changed by an update.
pub const ALREADY_INSTALLED: &str = "TRANSCODE_LOCAL_FFMPEG_ALREADY_INSTALLED";
/// No release newer than the installed managed ffmpeg is known.
pub const NO_UPDATE: &str = "TRANSCODE_LOCAL_FFMPEG_NO_UPDATE";
/// A release asset could not be downloaded, or the latest release could not
/// be looked up.
pub const RELEASE_UNREACHABLE: &str = "TRANSCODE_LOCAL_FFMPEG_RELEASE_UNREACHABLE";
/// The release manifest's signature is not the release workflow's at the
/// release's tag.
pub const RELEASE_SIGNATURE_INVALID: &str = "TRANSCODE_LOCAL_FFMPEG_RELEASE_SIGNATURE_INVALID";
/// The signed release manifest is not one Scryer reads, or names another
/// release than the one asked for.
pub const RELEASE_MANIFEST_INVALID: &str = "TRANSCODE_LOCAL_FFMPEG_RELEASE_MANIFEST_INVALID";
/// The downloaded archive's size or hashes differ from the manifest's.
pub const ARCHIVE_MISMATCH: &str = "TRANSCODE_LOCAL_FFMPEG_ARCHIVE_MISMATCH";
/// The archive holds an entry that is not a plain file or folder, or whose
/// path leaves the archive.
pub const ARCHIVE_UNSAFE: &str = "TRANSCODE_LOCAL_FFMPEG_ARCHIVE_UNSAFE";
/// The archive's ffmpeg is missing, or its size or hash differs from the
/// manifest's.
pub const BINARY_MISMATCH: &str = "TRANSCODE_LOCAL_FFMPEG_BINARY_MISMATCH";
/// Scryer's managed ffmpeg folder could not be written.
pub const INSTALL_WRITE_FAILED: &str = "TRANSCODE_LOCAL_FFMPEG_INSTALL_WRITE_FAILED";
/// This build of Scryer cannot verify a release's signature, so it installs
/// nothing.
pub const VERIFICATION_NOT_COMPILED: &str = "TRANSCODE_LOCAL_FFMPEG_VERIFICATION_NOT_COMPILED";
/// The release's Linux build needs a newer glibc than Scryer's host has.
/// The host's and the required versions travel as [`HOST_GLIBC_FACT`] and
/// [`REQUIRED_GLIBC_FACT`].
pub const GLIBC_TOO_OLD: &str = "TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD";
/// An install or update failed for a reason with no code of its own.
pub const INSTALL_FAILED: &str = "TRANSCODE_LOCAL_FFMPEG_INSTALL_FAILED";
/// The new release's binary was verified and unpacked, but did not pass
/// its own check (its version line and listings), so it was not made
/// active: the installed one, if any, stays in use. The release travels as
/// [`VERSION_FACT`], the one kept as [`KEPT_VERSION_FACT`], and why the
/// check failed ([`PROBE_FAILED`] or [`FFMPEG_TOO_OLD`]) as
/// [`CHECK_REASON_FACT`].
pub const NEW_BINARY_CHECK_FAILED: &str = "TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED";

/// The host's glibc version, beside [`GLIBC_TOO_OLD`].
pub const HOST_GLIBC_FACT: &str = "hostGlibc";
/// The glibc version the release's build needs, beside [`GLIBC_TOO_OLD`].
pub const REQUIRED_GLIBC_FACT: &str = "requiredGlibc";
/// ffmpeg was told to stop (the job was cancelled, stalled or failed
/// around it) and had not ended [`DEFAULT_STOP_WAIT`](super::run::DEFAULT_STOP_WAIT)
/// later, as when it is stuck reading a share that went away. The run ends
/// without it, and Scryer starts no other local run until that ffmpeg has
/// ended: a run given to it meanwhile goes back to the queue with this code.
pub const STOP_TIMED_OUT: &str = "TRANSCODE_LOCAL_FFMPEG_STOP_TIMED_OUT";
/// The release an install or update was for, beside
/// [`NEW_BINARY_CHECK_FAILED`].
pub const VERSION_FACT: &str = "version";
/// The installed release that stays in use, beside
/// [`NEW_BINARY_CHECK_FAILED`]; absent when none is installed.
pub const KEPT_VERSION_FACT: &str = "keptVersion";
/// Why the new binary's check failed, beside [`NEW_BINARY_CHECK_FAILED`].
pub const CHECK_REASON_FACT: &str = "checkReason";

/// Every reason owned by the local ffmpeg executor.
pub const ALL: &[&str] = &[
    NO_STORAGE_MAPPINGS,
    HOST_TOO_SMALL,
    NOT_INSTALLED,
    PROBE_FAILED,
    FFMPEG_TOO_OLD,
    FFMPEG_CHANGED,
    NO_SCRATCH,
    RUN_DIR_UNUSABLE,
    SOURCE_PATH_UNUSABLE,
    START_FAILED,
    PLATFORM_UNSUPPORTED,
    INSTALL_IN_PROGRESS,
    ALREADY_INSTALLED,
    NO_UPDATE,
    RELEASE_UNREACHABLE,
    RELEASE_SIGNATURE_INVALID,
    RELEASE_MANIFEST_INVALID,
    ARCHIVE_MISMATCH,
    ARCHIVE_UNSAFE,
    BINARY_MISMATCH,
    INSTALL_WRITE_FAILED,
    VERIFICATION_NOT_COMPILED,
    GLIBC_TOO_OLD,
    INSTALL_FAILED,
    NEW_BINARY_CHECK_FAILED,
    STOP_TIMED_OUT,
];

/// The reasons a run ends with when it could not start: the job goes back
/// to the queue without the run counting against it.
pub const NOT_HELD: &[&str] = &[
    NOT_INSTALLED,
    PROBE_FAILED,
    FFMPEG_TOO_OLD,
    FFMPEG_CHANGED,
    NO_SCRATCH,
    RUN_DIR_UNUSABLE,
    START_FAILED,
    STOP_TIMED_OUT,
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in ALL {
            assert!(reason.starts_with("TRANSCODE_LOCAL_FFMPEG_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
        for reason in NOT_HELD {
            assert!(ALL.contains(reason), "{reason}");
        }
    }
}
