//! Stable names for the conditions Scryer refuses a request about its own
//! machine as a transcode executor, or its managed ffmpeg, on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, or as
//! the code of a run's end, so a client can say the same thing in its own
//! language instead of showing or matching the sentence. A name states the
//! condition, never the wording, and is API once released.

crate::reason_codes! {
    /// Why the ffmpeg on this machine is not used, installed or updated.
    pub enum LocalFfmpegReason {
        /// Scryer's own worker reads each source over its link, so it takes no
        /// storage mappings.
        NoStorageMappings => "TRANSCODE_LOCAL_FFMPEG_NO_STORAGE_MAPPINGS",
        /// No longer raised: every host may run the local ffmpeg. Scryer 0.24.0
        /// refused it on a host with little memory or few cores; the code stays
        /// because it was released.
        HostTooSmall => "TRANSCODE_LOCAL_FFMPEG_HOST_TOO_SMALL",
        /// No managed ffmpeg is installed.
        NotInstalled => "TRANSCODE_LOCAL_FFMPEG_NOT_INSTALLED",
        /// The managed ffmpeg did not run, exited with a status other than 0, or
        /// printed no version line when checked.
        ProbeFailed => "TRANSCODE_LOCAL_FFMPEG_PROBE_FAILED",
        /// The managed ffmpeg is older than the oldest release passes run with, or
        /// its release cannot be read from its version line.
        FfmpegTooOld => "TRANSCODE_LOCAL_FFMPEG_FFMPEG_TOO_OLD",
        /// The managed ffmpeg is below the level reading discs, drawing their
        /// menus and making previews need. An installed one still encodes; the
        /// default release replaces it. A new one is not made active.
        Outdated => "TRANSCODE_LOCAL_FFMPEG_OUTDATED",
        /// No build of the managed ffmpeg is made for Scryer's platform, or the
        /// release has no artifact for it.
        PlatformUnsupported => "TRANSCODE_LOCAL_FFMPEG_PLATFORM_UNSUPPORTED",
        /// An install, update or removal of the managed ffmpeg is already
        /// running.
        InstallInProgress => "TRANSCODE_LOCAL_FFMPEG_INSTALL_IN_PROGRESS",
        /// A managed ffmpeg is already installed; it is changed by an update.
        AlreadyInstalled => "TRANSCODE_LOCAL_FFMPEG_ALREADY_INSTALLED",
        /// No release newer than the installed managed ffmpeg is known.
        NoUpdate => "TRANSCODE_LOCAL_FFMPEG_NO_UPDATE",
        /// A release asset could not be downloaded, or the latest release could not
        /// be looked up.
        ReleaseUnreachable => "TRANSCODE_LOCAL_FFMPEG_RELEASE_UNREACHABLE",
        /// The release manifest's signature is not the release workflow's at the
        /// release's tag.
        ReleaseSignatureInvalid => "TRANSCODE_LOCAL_FFMPEG_RELEASE_SIGNATURE_INVALID",
        /// The signed release manifest is not one Scryer reads, or names another
        /// release than the one asked for.
        ReleaseManifestInvalid => "TRANSCODE_LOCAL_FFMPEG_RELEASE_MANIFEST_INVALID",
        /// The downloaded archive's size or hashes differ from the manifest's.
        ArchiveMismatch => "TRANSCODE_LOCAL_FFMPEG_ARCHIVE_MISMATCH",
        /// The archive holds an entry that is not a plain file or folder, or whose
        /// path leaves the archive.
        ArchiveUnsafe => "TRANSCODE_LOCAL_FFMPEG_ARCHIVE_UNSAFE",
        /// The archive's ffmpeg is missing, or its size or hash differs from the
        /// manifest's.
        BinaryMismatch => "TRANSCODE_LOCAL_FFMPEG_BINARY_MISMATCH",
        /// Scryer's managed ffmpeg folder could not be written.
        InstallWriteFailed => "TRANSCODE_LOCAL_FFMPEG_INSTALL_WRITE_FAILED",
        /// This build of Scryer cannot verify a release's signature, so it installs
        /// nothing.
        VerificationNotCompiled => "TRANSCODE_LOCAL_FFMPEG_VERIFICATION_NOT_COMPILED",
        /// The release's Linux build needs a newer glibc than Scryer's host has.
        /// The host's and the required versions travel as [`HOST_GLIBC_FACT`] and
        /// [`REQUIRED_GLIBC_FACT`].
        GlibcTooOld => "TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD",
        /// An install or update failed for a reason with no code of its own.
        InstallFailed => "TRANSCODE_LOCAL_FFMPEG_INSTALL_FAILED",
        /// "Transcode on this machine" is off, but the managed ffmpeg could not
        /// be removed. Scryer tries again on its own.
        RemoveFailed => "TRANSCODE_LOCAL_FFMPEG_REMOVE_FAILED",
        /// The new release's binary was verified and unpacked, but did not pass
        /// its own check (its version line), so it was not made
        /// active: the installed one, if any, stays in use. The release travels as
        /// [`VERSION_FACT`], the one kept as [`KEPT_VERSION_FACT`], and why the
        /// check failed ([`LocalFfmpegReason::ProbeFailed`], [`LocalFfmpegReason::FfmpegTooOld`] or
        /// [`LocalFfmpegReason::Outdated`]) as [`CHECK_REASON_FACT`].
        NewBinaryCheckFailed => "TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED",
    }
}

/// The host's glibc version, beside [`LocalFfmpegReason::GlibcTooOld`].
pub const HOST_GLIBC_FACT: &str = "hostGlibc";
/// The glibc version the release's build needs, beside [`LocalFfmpegReason::GlibcTooOld`].
pub const REQUIRED_GLIBC_FACT: &str = "requiredGlibc";
/// The release an install or update was for, beside
/// [`LocalFfmpegReason::NewBinaryCheckFailed`].
pub const VERSION_FACT: &str = "version";
/// The installed release that stays in use, beside
/// [`LocalFfmpegReason::NewBinaryCheckFailed`]; absent when none is installed.
pub const KEPT_VERSION_FACT: &str = "keptVersion";
/// Why the new binary's check failed, beside [`LocalFfmpegReason::NewBinaryCheckFailed`].
pub const CHECK_REASON_FACT: &str = "checkReason";

crate::reason_union! {
    /// A reason of either managed product.
    pub enum InstallReason {
        /// The managed ffmpeg's.
        Ffmpeg(LocalFfmpegReason),
        /// The managed worker's.
        Worker(worker::ManagedWorkerReason),
    }
}

/// The refusals one product's install, update and check raise. Each
/// product has its own codes, so a client can tell which install failed.
#[derive(Debug)]
pub struct InstallReasons {
    pub platform_unsupported: InstallReason,
    pub install_in_progress: InstallReason,
    pub already_installed: InstallReason,
    pub not_installed: InstallReason,
    pub no_update: InstallReason,
    pub release_unreachable: InstallReason,
    pub release_signature_invalid: InstallReason,
    pub release_manifest_invalid: InstallReason,
    pub archive_mismatch: InstallReason,
    pub archive_unsafe: InstallReason,
    pub binary_mismatch: InstallReason,
    pub install_write_failed: InstallReason,
    pub verification_not_compiled: InstallReason,
    pub glibc_too_old: InstallReason,
    pub install_failed: InstallReason,
    pub remove_failed: InstallReason,
    pub new_binary_check_failed: InstallReason,
}

/// The managed ffmpeg's install refusals.
pub const FFMPEG_INSTALL: InstallReasons = InstallReasons {
    platform_unsupported: InstallReason::Ffmpeg(LocalFfmpegReason::PlatformUnsupported),
    install_in_progress: InstallReason::Ffmpeg(LocalFfmpegReason::InstallInProgress),
    already_installed: InstallReason::Ffmpeg(LocalFfmpegReason::AlreadyInstalled),
    not_installed: InstallReason::Ffmpeg(LocalFfmpegReason::NotInstalled),
    no_update: InstallReason::Ffmpeg(LocalFfmpegReason::NoUpdate),
    release_unreachable: InstallReason::Ffmpeg(LocalFfmpegReason::ReleaseUnreachable),
    release_signature_invalid: InstallReason::Ffmpeg(LocalFfmpegReason::ReleaseSignatureInvalid),
    release_manifest_invalid: InstallReason::Ffmpeg(LocalFfmpegReason::ReleaseManifestInvalid),
    archive_mismatch: InstallReason::Ffmpeg(LocalFfmpegReason::ArchiveMismatch),
    archive_unsafe: InstallReason::Ffmpeg(LocalFfmpegReason::ArchiveUnsafe),
    binary_mismatch: InstallReason::Ffmpeg(LocalFfmpegReason::BinaryMismatch),
    install_write_failed: InstallReason::Ffmpeg(LocalFfmpegReason::InstallWriteFailed),
    verification_not_compiled: InstallReason::Ffmpeg(LocalFfmpegReason::VerificationNotCompiled),
    glibc_too_old: InstallReason::Ffmpeg(LocalFfmpegReason::GlibcTooOld),
    install_failed: InstallReason::Ffmpeg(LocalFfmpegReason::InstallFailed),
    remove_failed: InstallReason::Ffmpeg(LocalFfmpegReason::RemoveFailed),
    new_binary_check_failed: InstallReason::Ffmpeg(LocalFfmpegReason::NewBinaryCheckFailed),
};

/// Stable names for the conditions an install, update or check of Scryer's
/// managed transcode worker is refused on. The facts beside them are the
/// managed ffmpeg's: [`super::HOST_GLIBC_FACT`], [`super::VERSION_FACT`] and
/// the rest.
pub mod worker {
    use super::{InstallReason, InstallReasons};

    crate::reason_codes! {
        /// Why the managed worker is not started, installed or updated.
        pub enum ManagedWorkerReason {
            /// No managed worker is installed.
            NotInstalled => "TRANSCODE_MANAGED_WORKER_NOT_INSTALLED",
            /// No build of the worker is made for Scryer's platform, or the release
            /// has no artifact for it.
            PlatformUnsupported => "TRANSCODE_MANAGED_WORKER_PLATFORM_UNSUPPORTED",
            /// An install, update or removal of the managed worker is already
            /// running.
            InstallInProgress => "TRANSCODE_MANAGED_WORKER_INSTALL_IN_PROGRESS",
            /// A managed worker is already installed; it is changed by an update.
            AlreadyInstalled => "TRANSCODE_MANAGED_WORKER_ALREADY_INSTALLED",
            /// No release newer than the installed managed worker is known.
            NoUpdate => "TRANSCODE_MANAGED_WORKER_NO_UPDATE",
            /// A release asset could not be downloaded, or the latest release could
            /// not be looked up.
            ReleaseUnreachable => "TRANSCODE_MANAGED_WORKER_RELEASE_UNREACHABLE",
            /// The release manifest's signature is not the release workflow's at the
            /// release's tag.
            ReleaseSignatureInvalid => "TRANSCODE_MANAGED_WORKER_RELEASE_SIGNATURE_INVALID",
            /// The signed release manifest is not one Scryer reads, or names another
            /// release than the one asked for.
            ReleaseManifestInvalid => "TRANSCODE_MANAGED_WORKER_RELEASE_MANIFEST_INVALID",
            /// The downloaded archive's size or hashes differ from the manifest's.
            ArchiveMismatch => "TRANSCODE_MANAGED_WORKER_ARCHIVE_MISMATCH",
            /// The archive holds an entry that is not a plain file or folder, or
            /// whose path leaves the archive.
            ArchiveUnsafe => "TRANSCODE_MANAGED_WORKER_ARCHIVE_UNSAFE",
            /// The archive's worker or one of its helpers is missing, or its size or
            /// hash differs from the manifest's.
            BinaryMismatch => "TRANSCODE_MANAGED_WORKER_BINARY_MISMATCH",
            /// Scryer's managed worker folder could not be written.
            InstallWriteFailed => "TRANSCODE_MANAGED_WORKER_INSTALL_WRITE_FAILED",
            /// This build of Scryer cannot verify a release's signature, so it
            /// installs nothing.
            VerificationNotCompiled => "TRANSCODE_MANAGED_WORKER_VERIFICATION_NOT_COMPILED",
            /// The release's Linux build needs a newer glibc than Scryer's host has.
            GlibcTooOld => "TRANSCODE_MANAGED_WORKER_GLIBC_TOO_OLD",
            /// An install or update failed for a reason with no code of its own.
            InstallFailed => "TRANSCODE_MANAGED_WORKER_INSTALL_FAILED",
            /// "Transcode on this machine" is off, but the managed worker could
            /// not be stopped or removed. Scryer tries again on its own.
            RemoveFailed => "TRANSCODE_MANAGED_WORKER_REMOVE_FAILED",
            /// The new release's worker was verified and unpacked, but did not pass
            /// its own check (its version banner), so it was not made active: the
            /// installed one, if any, stays in use. Why travels as
            /// [`super::CHECK_REASON_FACT`]: [`ManagedWorkerReason::NewBinaryDidNotRun`] or
            /// [`ManagedWorkerReason::NewBinaryWrongVersion`].
            NewBinaryCheckFailed => "TRANSCODE_MANAGED_WORKER_NEW_BINARY_CHECK_FAILED",
            /// The new worker did not run, exited with a status other than 0, or
            /// printed no version banner.
            NewBinaryDidNotRun => "TRANSCODE_MANAGED_WORKER_NEW_BINARY_DID_NOT_RUN",
            /// The new worker's version banner names another release than the one
            /// installed.
            NewBinaryWrongVersion => "TRANSCODE_MANAGED_WORKER_NEW_BINARY_WRONG_VERSION",
            /// The installed worker is older than the release this build of Scryer
            /// is made against, so Scryer does not start it. It starts once that
            /// release is installed; an install that failed is in the last failure.
            Outdated => "TRANSCODE_MANAGED_WORKER_OUTDATED",
        }
    }

    /// The managed worker's install refusals.
    pub const INSTALL: InstallReasons = InstallReasons {
        platform_unsupported: InstallReason::Worker(ManagedWorkerReason::PlatformUnsupported),
        install_in_progress: InstallReason::Worker(ManagedWorkerReason::InstallInProgress),
        already_installed: InstallReason::Worker(ManagedWorkerReason::AlreadyInstalled),
        not_installed: InstallReason::Worker(ManagedWorkerReason::NotInstalled),
        no_update: InstallReason::Worker(ManagedWorkerReason::NoUpdate),
        release_unreachable: InstallReason::Worker(ManagedWorkerReason::ReleaseUnreachable),
        release_signature_invalid: InstallReason::Worker(
            ManagedWorkerReason::ReleaseSignatureInvalid,
        ),
        release_manifest_invalid: InstallReason::Worker(
            ManagedWorkerReason::ReleaseManifestInvalid,
        ),
        archive_mismatch: InstallReason::Worker(ManagedWorkerReason::ArchiveMismatch),
        archive_unsafe: InstallReason::Worker(ManagedWorkerReason::ArchiveUnsafe),
        binary_mismatch: InstallReason::Worker(ManagedWorkerReason::BinaryMismatch),
        install_write_failed: InstallReason::Worker(ManagedWorkerReason::InstallWriteFailed),
        verification_not_compiled: InstallReason::Worker(
            ManagedWorkerReason::VerificationNotCompiled,
        ),
        glibc_too_old: InstallReason::Worker(ManagedWorkerReason::GlibcTooOld),
        install_failed: InstallReason::Worker(ManagedWorkerReason::InstallFailed),
        remove_failed: InstallReason::Worker(ManagedWorkerReason::RemoveFailed),
        new_binary_check_failed: InstallReason::Worker(ManagedWorkerReason::NewBinaryCheckFailed),
    };
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in LocalFfmpegReason::CODES {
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

    #[test]
    fn worker_reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in worker::ManagedWorkerReason::CODES {
            assert!(reason.starts_with("TRANSCODE_MANAGED_WORKER_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
        for reasons in [&FFMPEG_INSTALL, &worker::INSTALL] {
            let reason = reasons.new_binary_check_failed;
            assert_eq!(InstallReason::parse(reason.code()), Some(reason));
        }
    }
}
