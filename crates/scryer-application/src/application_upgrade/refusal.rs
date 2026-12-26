//! Stable names for the conditions an application upgrade is refused on: the
//! notice it was asked for, the installation it would replace, and the journal
//! of the run.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.

crate::reason_codes! {
    /// Every reason an application upgrade refusal can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum ApplicationUpgradeReason {
        /// Invalid installer digest.
        InstallerDigestInvalid => "APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID",
        /// ExpectedTag must not be empty.
        ExpectedtagRequired => "APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED",
        /// ExpectedVersion must not be empty.
        ExpectedversionRequired => "APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED",
        /// No application update notice is available.
        NoApplicationUpdateNoticeUnavailable => "APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE",
        /// The application update notice is not available.
        ApplicationUpdateNoticeUnavailable => "APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE",
        /// ExpectedTag does not match the current application update notice.
        ExpectedtagDoesNotMatchCurrentApplicationUpdateNotice => "APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE",
        /// ExpectedVersion does not match the current application update notice.
        ExpectedversionDoesNotMatchCurrentApplicationUpdateNotice => "APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE",
        /// ExpectedVersion must be strictly newer than the running version.
        ExpectedversionInvalid => "APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID",
        /// Application upgrade installation is not eligible.
        InstallationUnavailable => "APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE",
        /// An application upgrade job is already running.
        JobAlreadyRunning => "APPLICATION_UPGRADE_JOB_ALREADY_RUNNING",
        /// Upgrade manifest tag does not match expectedTag.
        UpgradeManifestTagDoesNotMatchExpectedtag => "APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG",
        /// Upgrade manifest version does not match expectedVersion.
        UpgradeManifestVersionDoesNotMatchExpectedversion => "APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION",
        /// Running executable has no parent directory.
        RunningExecutableNoParentDirectory => "APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY",
        /// Refusing to overwrite an existing application backup.
        BackupAlreadyExists => "APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS",
        /// The application upgrade journal uses an unsupported schema.
        JournalSchemaUnsupported => "APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED",
        /// The application upgrade journal records an unsupported phase.
        JournalPhaseUnsupported => "APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED",
        /// Application upgrade run was not found.
        RunNotFound => "APPLICATION_UPGRADE_RUN_NOT_FOUND",
        /// There is not enough free space for the application upgrade.
        InsufficientFreeSpaceApplicationUpgrade => "APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE",
    }
}
