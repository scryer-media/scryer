//! Why a bulk delete of chosen media files leaves one of them alone.

use crate::delete_refusal::DeleteRefusal;
use crate::{AppError, AppResult};

/// Why one chosen media file is not part of a bulk delete. The others are
/// still deleted; the excluded file, its row and its links stay as they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaFileDeletionExclusion {
    /// No such file, or it is in a library the caller may not see.
    NotFound,
    /// The caller may not manage the library the file is in.
    PermissionDenied,
    /// The file is a film another title also names. The single-file delete
    /// asks which names go; a bulk delete never chooses.
    SharedWithAnotherTitle,
    /// The title has no folder on record, so nothing proves the file is its.
    TitleFolderUnknown,
    /// The recorded path of the file, or of a subtitle that goes with it, is
    /// outside its title's folder.
    OutsideTitleFolder,
    /// The file or its title's folder is outside the library's root folders,
    /// or the title's folder is itself a root.
    OutsideLibraryRoots,
    /// The library root that holds the file cannot be reached.
    LibraryRootUnavailable,
    /// Recycling was chosen and the recycle bin of the file's library root is
    /// turned off.
    RecycleBinDisabled,
    /// What deleting the file would remove could not be determined.
    PreviewFailed,
}

impl MediaFileDeletionExclusion {
    pub const ALL: &'static [Self] = &[
        Self::NotFound,
        Self::PermissionDenied,
        Self::SharedWithAnotherTitle,
        Self::TitleFolderUnknown,
        Self::OutsideTitleFolder,
        Self::OutsideLibraryRoots,
        Self::LibraryRootUnavailable,
        Self::RecycleBinDisabled,
        Self::PreviewFailed,
    ];

    /// The stable code stored and sent for this reason.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotFound => "MEDIA_FILE_DELETE_NOT_FOUND",
            Self::PermissionDenied => "MEDIA_FILE_DELETE_PERMISSION_DENIED",
            Self::SharedWithAnotherTitle => "MEDIA_FILE_DELETE_SHARED_WITH_ANOTHER_TITLE",
            Self::TitleFolderUnknown => "MEDIA_FILE_DELETE_TITLE_FOLDER_UNKNOWN",
            Self::OutsideTitleFolder => "MEDIA_FILE_DELETE_OUTSIDE_TITLE_FOLDER",
            Self::OutsideLibraryRoots => "MEDIA_FILE_DELETE_OUTSIDE_LIBRARY_ROOTS",
            Self::LibraryRootUnavailable => "MEDIA_FILE_DELETE_LIBRARY_ROOT_UNAVAILABLE",
            Self::RecycleBinDisabled => "MEDIA_FILE_DELETE_RECYCLE_BIN_DISABLED",
            Self::PreviewFailed => "MEDIA_FILE_DELETE_PREVIEW_FAILED",
        }
    }

    /// The reason a stored code names; `None` for a code this enum does not own.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|reason| reason.as_str() == code)
    }

    /// The exclusion the single-file delete's refusal of a file amounts to.
    pub(crate) fn from_refusal(error: &AppError) -> Self {
        if matches!(
            error,
            AppError::NotFound(_) | AppError::NotFoundReason { .. }
        ) {
            return Self::NotFound;
        }
        let Some(reason) = error.reason() else {
            return Self::PreviewFailed;
        };
        if super::user_delete::TitleFolderReason::parse(reason).is_some() {
            Self::TitleFolderUnknown
        } else if matches!(
            crate::LibraryReason::parse(reason),
            Some(
                crate::LibraryReason::RecordedMediaPathOutsideTitleSOwnedFolder
                    | crate::LibraryReason::RecordedSubtitlePathOutsideTitleSOwnedFolder
            )
        ) {
            Self::OutsideTitleFolder
        } else if matches!(
            crate::error_reasons::folder_ownership::FolderOwnershipReason::parse(reason),
            Some(
                crate::error_reasons::folder_ownership::FolderOwnershipReason::PathOutsideLibraryRoot
                    | crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderNotTitleBoundary
            )
        ) || DeleteRefusal::parse(reason) == Some(DeleteRefusal::PathOutsideRoots)
        {
            Self::OutsideLibraryRoots
        } else if DeleteRefusal::parse(reason) == Some(DeleteRefusal::RootUnavailable) {
            Self::LibraryRootUnavailable
        } else {
            Self::PreviewFailed
        }
    }
}

impl serde::Serialize for MediaFileDeletionExclusion {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// One chosen file a bulk delete leaves alone, and why.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcludedMediaFile {
    pub file_id: String,
    pub reason: MediaFileDeletionExclusion,
}

/// `result`, with a refusal turned into the exclusion it amounts to.
pub(crate) fn or_excluded<T>(
    file_id: &str,
    result: AppResult<T>,
) -> Result<T, MediaFileDeletionExclusion> {
    result.map_err(|error| {
        let reason = MediaFileDeletionExclusion::from_refusal(&error);
        tracing::info!(
            file_id,
            reason = reason.as_str(),
            error = %error,
            "media file left out of a bulk delete"
        );
        reason
    })
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn exclusion_codes_are_distinct_and_read_back() {
        let codes = MediaFileDeletionExclusion::ALL
            .iter()
            .map(|reason| reason.as_str())
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(codes.len(), MediaFileDeletionExclusion::ALL.len());
        for reason in MediaFileDeletionExclusion::ALL {
            assert_eq!(
                MediaFileDeletionExclusion::parse(reason.as_str()),
                Some(*reason)
            );
            assert!(reason.as_str().starts_with("MEDIA_FILE_DELETE_"));
        }
        assert_eq!(
            MediaFileDeletionExclusion::parse("MEDIA_FILE_DELETE_OTHER"),
            None
        );
    }
}
