//! The attention code a download's queue row carries for its import.
//!
//! An import result that names a reason of its own is shown under that
//! reason. One that names none is shown under the code its error code or its
//! skip reason stands for, so a client never reads the sentence to tell.

use scryer_domain::{ImportErrorCode, ImportSkipReason};

use super::expiry::ImportExpiryReason;

/// The code of an import result that names no reason of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportResultAttentionCode {
    /// A source file was gone.
    FileNotFound,
    /// The episode the file was for is not in the catalog.
    EpisodeNotFound,
    /// The episode could not be looked up.
    EpisodeLookupFailed,
    /// The job that produced the source failed.
    SourceJobFailed,
    /// The scene subtitle for the file has not arrived.
    SceneSubtitlePending,
    /// A rule or policy refused the file.
    PolicyMismatch,
    /// Reading or writing a file failed.
    IoFailed,
    /// The destination or source refused access.
    PermissionDenied,
    /// The destination has no room for the file.
    DiskFull,
    /// The import recorded an error it could not classify.
    Unknown,
    /// The import failed and recorded no error code.
    Failed,
}

impl ImportResultAttentionCode {
    pub const ALL: [Self; 11] = [
        Self::FileNotFound,
        Self::EpisodeNotFound,
        Self::EpisodeLookupFailed,
        Self::SourceJobFailed,
        Self::SceneSubtitlePending,
        Self::PolicyMismatch,
        Self::IoFailed,
        Self::PermissionDenied,
        Self::DiskFull,
        Self::Unknown,
        Self::Failed,
    ];

    /// The stable code sent for this result.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FileNotFound => "IMPORT_FILE_NOT_FOUND",
            Self::EpisodeNotFound => "IMPORT_EPISODE_NOT_FOUND",
            Self::EpisodeLookupFailed => "IMPORT_EPISODE_LOOKUP_FAILED",
            Self::SourceJobFailed => "IMPORT_SOURCE_JOB_FAILED",
            Self::SceneSubtitlePending => "IMPORT_SCENE_SUBTITLE_PENDING",
            Self::PolicyMismatch => "IMPORT_POLICY_MISMATCH",
            Self::IoFailed => "IMPORT_IO_FAILED",
            Self::PermissionDenied => "IMPORT_PERMISSION_DENIED",
            Self::DiskFull => "IMPORT_DISK_FULL",
            Self::Unknown => "IMPORT_UNKNOWN",
            Self::Failed => "IMPORT_FAILED",
        }
    }

    /// The result a code names; `None` for a code this enum does not own.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.as_str() == code)
    }

    /// The code an import error code is sent as.
    pub const fn from_error_code(code: ImportErrorCode) -> Self {
        match code {
            ImportErrorCode::FileNotFound => Self::FileNotFound,
            ImportErrorCode::EpisodeNotFound => Self::EpisodeNotFound,
            ImportErrorCode::EpisodeLookupFailed => Self::EpisodeLookupFailed,
            ImportErrorCode::SourceJobFailed => Self::SourceJobFailed,
            ImportErrorCode::SceneSubtitlePending => Self::SceneSubtitlePending,
            ImportErrorCode::PolicyMismatch => Self::PolicyMismatch,
            ImportErrorCode::IoFailed => Self::IoFailed,
            ImportErrorCode::PermissionDenied => Self::PermissionDenied,
            ImportErrorCode::DiskFull => Self::DiskFull,
            ImportErrorCode::Unknown => Self::Unknown,
        }
    }

    /// The code a skip is sent as when it has no error code. Only a skip
    /// for want of room has one.
    fn from_skip_reason(reason: &ImportSkipReason) -> Option<Self> {
        match reason {
            ImportSkipReason::DiskFull => Some(Self::DiskFull),
            ImportSkipReason::AlreadyImported
            | ImportSkipReason::DuplicateFile
            | ImportSkipReason::PostDownloadRuleBlocked
            | ImportSkipReason::PolicyMismatch
            | ImportSkipReason::UnresolvedIdentity
            | ImportSkipReason::UnparseableEpisode
            | ImportSkipReason::NoVideoFiles
            | ImportSkipReason::UnwantedExecutables
            | ImportSkipReason::DownloadInProgress
            | ImportSkipReason::SourceChanged
            | ImportSkipReason::SourceUnavailable
            | ImportSkipReason::SceneSubtitlePending
            | ImportSkipReason::PermissionDenied
            | ImportSkipReason::PasswordRequired
            | ImportSkipReason::ArchiveExtractionPluginRequired
            | ImportSkipReason::ArchiveExtractionTimedOut
            | ImportSkipReason::ArchiveExtractionBlocked
            | ImportSkipReason::TitleFolderConflict => None,
        }
    }
}

/// The code for an import result that names no reason of its own: its error
/// code's, else its skip reason's; `None` when it has neither.
pub(crate) fn import_result_attention_code(
    error_code: Option<ImportErrorCode>,
    skip_reason: Option<&ImportSkipReason>,
) -> Option<ImportResultAttentionCode> {
    error_code
        .map(ImportResultAttentionCode::from_error_code)
        .or_else(|| skip_reason.and_then(ImportResultAttentionCode::from_skip_reason))
}

/// Whether a queue row's attention code is one an import gave, as opposed to
/// the download client's or the tracker's.
pub(crate) fn is_import_attention_code(code: &str) -> bool {
    crate::error_reasons::import::ALL.contains(&code)
        || ImportResultAttentionCode::parse(code).is_some()
        || ImportExpiryReason::parse(code).is_some()
}

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;

    #[test]
    fn every_code_reads_back_and_is_distinct() {
        for code in ImportResultAttentionCode::ALL {
            assert_eq!(ImportResultAttentionCode::parse(code.as_str()), Some(code));
        }
        let distinct: std::collections::BTreeSet<_> = ImportResultAttentionCode::ALL
            .into_iter()
            .map(ImportResultAttentionCode::as_str)
            .collect();
        assert_eq!(distinct.len(), ImportResultAttentionCode::ALL.len());
        assert_eq!(
            ImportResultAttentionCode::parse("IMPORT_NO_SUCH_CODE"),
            None
        );
    }

    /// The released codes were built from the error code's own name.
    #[test]
    fn an_error_code_keeps_its_released_code() {
        for code in ImportErrorCode::ALL {
            assert_eq!(
                ImportResultAttentionCode::from_error_code(code).as_str(),
                format!("IMPORT_{}", code.as_str().to_ascii_uppercase()),
            );
        }
    }

    #[test]
    fn a_skip_for_want_of_room_is_coded_without_an_error_code() {
        assert_eq!(
            import_result_attention_code(None, Some(&ImportSkipReason::DiskFull)),
            Some(ImportResultAttentionCode::DiskFull),
        );
        assert_eq!(
            ImportResultAttentionCode::DiskFull.as_str(),
            crate::ImportReason::DiskFull.code(),
        );
        assert_eq!(
            import_result_attention_code(None, Some(&ImportSkipReason::DownloadInProgress)),
            None,
        );
        assert_eq!(import_result_attention_code(None, None), None);
        assert_eq!(
            import_result_attention_code(
                Some(ImportErrorCode::IoFailed),
                Some(&ImportSkipReason::DiskFull),
            ),
            Some(ImportResultAttentionCode::IoFailed),
        );
    }

    #[test]
    fn only_an_imports_codes_are_import_codes() {
        assert!(is_import_attention_code(
            crate::ImportReason::RetryLimitReached.code()
        ));
        assert!(is_import_attention_code("IMPORT_FAILED"));
        assert!(is_import_attention_code(
            ImportExpiryReason::DownloadNoLongerTracked.as_str()
        ));
        assert!(!is_import_attention_code(
            crate::MediaReason::ProbeContainerTruncated.code()
        ));
        assert!(!is_import_attention_code("IMPORT_NO_SUCH_CODE"));
    }
}
