//! Reasons shared by media-file, episode-file, and subtitle deletion.

crate::reason_codes! {
    /// Why a media-file, episode-file or subtitle deletion is refused.
    pub enum DeleteRefusal {
        /// The confirmed file set changed.
        PreviewStale => "DELETE_PREVIEW_STALE",
        /// The selection requires typed confirmation.
        TypedConfirmationRequired => "DELETE_TYPED_CONFIRMATION_REQUIRED",
        /// A required library root is unavailable.
        RootUnavailable => "DELETE_ROOT_UNAVAILABLE",
        /// A path lies outside every configured library root.
        PathOutsideRoots => "DELETE_PATH_OUTSIDE_ROOTS",
        /// The recycle bin was turned on or off after the preview was shown.
        RecycleBinChanged => "DELETE_RECYCLE_BIN_CHANGED",
        /// Recycling was chosen while the recycle bin is turned off.
        RecycleBinDisabled => "DELETE_RECYCLE_BIN_DISABLED",
    }
}

/// Give root availability faults the deletion boundary's existing reason; retain other codes and error classes.
pub(crate) fn classify_validation(
    error: crate::AppError,
    reason: impl crate::reason_codes::IntoReasonCode,
) -> crate::AppError {
    match error {
        crate::AppError::Validation(message) => {
            crate::AppError::validation_refused(reason, message)
        }
        crate::AppError::ValidationRefused {
            message,
            reason: source,
            facts,
            diagnostics,
        } if matches!(
            crate::FsSafetyReason::parse(source),
            Some(
                crate::FsSafetyReason::ConfiguredMediaRootUnavailable
                    | crate::FsSafetyReason::ConfiguredMediaRootSymlink
                    | crate::FsSafetyReason::ConfiguredMediaRootNotDirectory
                    | crate::FsSafetyReason::ConfiguredMediaRootUnreadable
                    | crate::FsSafetyReason::ConfiguredMediaRootEmpty
            )
        ) =>
        {
            crate::AppError::ValidationRefused {
                message,
                reason: reason.into_reason_code(),
                facts,
                diagnostics,
            }
        }
        other => other,
    }
}

#[cfg(all(test, unit_test_group = "3"))]
mod tests {
    use super::*;
    use std::assert_matches;
    #[test]
    fn delete_refusals_are_distinct_and_preserve_error_classes() {
        let mut seen = std::collections::HashSet::new();
        for reason in DeleteRefusal::CODES {
            assert!(reason.starts_with("DELETE_"));
            assert!(reason.bytes().all(|c| c.is_ascii_uppercase() || c == b'_'));
            assert!(seen.insert(reason));
        }
        let error = classify_validation(
            crate::AppError::Repository("database unavailable".into()),
            DeleteRefusal::RootUnavailable,
        );
        assert_matches!(
            error,
            crate::AppError::Repository(_)
                | crate::AppError::RepositoryFailure { .. }
                | crate::AppError::RepositoryFailed { .. }
        );
        let error = classify_validation(
            crate::AppError::validation_refused(DeleteRefusal::PreviewStale, "changed"),
            DeleteRefusal::RootUnavailable,
        );
        assert_eq!(
            error.validation_reason(),
            Some(DeleteRefusal::PreviewStale.code())
        );
        let error = classify_validation(
            crate::AppError::Validation("offline".into()),
            DeleteRefusal::RootUnavailable,
        );
        assert_eq!(error.to_string(), "validation: offline");
    }

    #[test]
    fn root_availability_codes_keep_the_deletion_boundary_reason_after_rewording() {
        for source_reason in [
            crate::FsSafetyReason::ConfiguredMediaRootUnavailable,
            crate::FsSafetyReason::ConfiguredMediaRootSymlink,
            crate::FsSafetyReason::ConfiguredMediaRootNotDirectory,
            crate::FsSafetyReason::ConfiguredMediaRootUnreadable,
            crate::FsSafetyReason::ConfiguredMediaRootEmpty,
        ] {
            let error = classify_validation(
                crate::AppError::validation_refused(source_reason, "rewritten explanation"),
                DeleteRefusal::RootUnavailable,
            );
            assert_eq!(
                error.validation_reason(),
                Some(DeleteRefusal::RootUnavailable.code())
            );
            assert_eq!(error.to_string(), "validation: rewritten explanation");
        }
    }

    #[test]
    fn path_outside_every_root_keeps_its_own_reason() {
        let root = std::env::temp_dir().join("scryer-synthetic-delete-root");
        let error = crate::fs_safety::resolve_available_root_for_path(
            std::path::Path::new("/scryer-synthetic-elsewhere/file.mkv"),
            &[root],
        )
        .unwrap_err();
        let error = classify_validation(error, DeleteRefusal::RootUnavailable);
        assert_eq!(
            error.validation_reason(),
            Some(DeleteRefusal::PathOutsideRoots.code())
        );
    }
}
