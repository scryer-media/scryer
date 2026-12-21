//! Stable names for the conditions Scryer refuses a request about its own
//! machine as a transcode executor, or its managed ffmpeg, on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, or as
//! the code of a run's end, so a client can say the same thing in its own
//! language instead of showing or matching the sentence. A name states the
//! condition, never the wording, and is API once released.

/// Scryer's own worker reads each source over its link, so it takes no
/// storage mappings.
pub const NO_STORAGE_MAPPINGS: &str = "TRANSCODE_LOCAL_FFMPEG_NO_STORAGE_MAPPINGS";
/// No longer raised: every host may run the local ffmpeg. Scryer 0.24.0
/// refused it on a host with little memory or few cores; the code stays
/// because it was released.
pub const HOST_TOO_SMALL: &str = "TRANSCODE_LOCAL_FFMPEG_HOST_TOO_SMALL";
/// No managed ffmpeg is installed.
pub const NOT_INSTALLED: &str = "TRANSCODE_LOCAL_FFMPEG_NOT_INSTALLED";
/// The managed ffmpeg did not run, exited with a status other than 0, or
/// printed no version line when checked.
pub const PROBE_FAILED: &str = "TRANSCODE_LOCAL_FFMPEG_PROBE_FAILED";
/// The managed ffmpeg is older than the oldest release passes run with, or
/// its release cannot be read from its version line.
pub const FFMPEG_TOO_OLD: &str = "TRANSCODE_LOCAL_FFMPEG_FFMPEG_TOO_OLD";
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
/// The release an install or update was for, beside
/// [`NEW_BINARY_CHECK_FAILED`].
pub const VERSION_FACT: &str = "version";
/// The installed release that stays in use, beside
/// [`NEW_BINARY_CHECK_FAILED`]; absent when none is installed.
pub const KEPT_VERSION_FACT: &str = "keptVersion";
/// Why the new binary's check failed, beside [`NEW_BINARY_CHECK_FAILED`].
pub const CHECK_REASON_FACT: &str = "checkReason";

/// Every reason owned by Scryer's own machine as an executor.
pub const ALL: &[&str] = &[
    NO_STORAGE_MAPPINGS,
    HOST_TOO_SMALL,
    NOT_INSTALLED,
    PROBE_FAILED,
    FFMPEG_TOO_OLD,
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
    }
}
