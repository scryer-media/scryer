//! Stable refusal and outcome reasons for title deletion.

mod recycle;
pub(crate) use recycle::{RecordedTitleRecyclePurges, RecyclePurgeOutcome};

/// Execution-only exclusion. Durable bindings govern observations after it ends.
pub(crate) struct TitleDeletionGuard {
    pub(crate) _lock: tokio::sync::OwnedMutexGuard<()>,
    pub(crate) title_id: String,
    pub(crate) active: std::sync::Arc<std::sync::RwLock<std::collections::HashSet<String>>>,
}

impl TitleDeletionGuard {
    /// Block new imports after permission and any retirement preflight, before
    /// capturing and validating the file manifest.
    pub(crate) fn activate(&self) {
        self.active
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(self.title_id.clone());
    }
}

impl Drop for TitleDeletionGuard {
    fn drop(&mut self) {
        self.active
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&self.title_id);
    }
}

impl crate::AppUseCase {
    pub(crate) fn title_is_being_deleted(&self, id: &str) -> bool {
        self.runtime
            .acquisition
            .titles_in_deletion
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(id)
    }
}

crate::reason_codes! {
    /// Why a title deletion is refused, waits or stops.
    pub enum TitleDeleteReason {
        /// No titles were supplied.
        EmptyRequest => "TITLE_DELETE_EMPTY_REQUEST",
        /// Another bulk title deletion is running.
        JobAlreadyRunning => "TITLE_DELETE_JOB_ALREADY_RUNNING",
        /// The request repeats a title.
        DuplicateTitle => "TITLE_DELETE_DUPLICATE_TITLE",
        /// Disk deletion needs a preview confirmation.
        ConfirmationRequired => "TITLE_DELETE_CONFIRMATION_REQUIRED",
        /// The confirmed file set has changed.
        PreviewStale => "TITLE_DELETE_PREVIEW_STALE",
        /// The selection requires typed confirmation.
        TypedConfirmationRequired => "TITLE_DELETE_TYPED_CONFIRMATION_REQUIRED",
        /// The selected folder equals a library root.
        FolderIsRoot => "TITLE_DELETE_FOLDER_IS_ROOT",
        /// The selected folder is outside its library roots.
        FolderOutsideRoots => "TITLE_DELETE_FOLDER_OUTSIDE_ROOTS",
        /// Another title owns an overlapping folder.
        FolderOverlapsTitle => "TITLE_DELETE_FOLDER_OVERLAPS_TITLE",
        /// The title folder is a symbolic link.
        FolderIsSymlink => "TITLE_DELETE_FOLDER_IS_SYMLINK",
        /// The title folder is not a directory.
        FolderNotDirectory => "TITLE_DELETE_FOLDER_NOT_DIRECTORY",
        /// No recorded media verifies folder ownership.
        NoVerifiedMedia => "TITLE_DELETE_NO_VERIFIED_MEDIA",
        /// The folder contains another title's recorded media.
        ForeignMedia => "TITLE_DELETE_FOREIGN_MEDIA",
        /// The folder contains a mixed or organizing layout.
        MixedLayout => "TITLE_DELETE_MIXED_LAYOUT",
        /// The library root is unavailable.
        RootUnavailable => "TITLE_DELETE_ROOT_UNAVAILABLE",
        /// Another deletion holds the title.
        InProgress => "TITLE_DELETE_IN_PROGRESS",
        /// Another operation changed the inferred folder claim.
        FolderClaimLost => "TITLE_DELETE_FOLDER_CLAIM_LOST",
        /// Some recycle entries could not be purged. No longer raised: deletion leaves
        /// recycle cleanup to housekeeping. Kept because released codes are API.
        RecyclePurgeIncomplete => "TITLE_DELETE_RECYCLE_PURGE_INCOMPLETE",
        /// A recycle entry is held by another operation. No longer raised: deletion
        /// leaves recycle cleanup to housekeeping. Kept because released codes are API.
        RecycleEntryBusy => "TITLE_DELETE_RECYCLE_ENTRY_BUSY",
        /// Catalog cleanup did not complete.
        CatalogCleanupFailed => "TITLE_DELETE_CATALOG_CLEANUP_FAILED",
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    #[test]
    fn title_delete_reasons_are_distinct_and_stable() {
        let mut seen = std::collections::HashSet::new();
        for reason in super::TitleDeleteReason::CODES {
            assert!(reason.starts_with("TITLE_DELETE_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
            assert!(seen.insert(*reason));
        }
    }
}
