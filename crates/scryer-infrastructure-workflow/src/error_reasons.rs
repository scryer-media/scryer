//! Stable reasons for conditions raised at this infrastructure boundary.

scryer_application::reason_codes! {
    /// Why the workflow stores refused an operation.
    pub enum WorkflowStoreReason {
        /// another import of this download holds its sources; refresh the queue
        ImportSourcesHeld => "WORKFLOW_IMPORT_SOURCES_HELD",
        /// canonical download for import retry
        ImportRetryDownloadNotFound => "WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND",
        /// download is awaiting retry reconciliation
        DownloadAwaitingRetryReconciliation => "WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION",
        /// download binding changed during retry; reconciliation required
        DownloadBindingChangedDuringRetry => "WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY",
        /// this download has no stable identity yet; its sources stay held
        DownloadIdentityUnresolved => "WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED",
        /// download retry no longer owns this job
        DownloadRetryOwnershipLost => "WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST",
        /// this download is still being imported; release its sources once that finishes
        ImportRunning => "WORKFLOW_IMPORT_RUNNING",
        /// download submission not found
        DownloadSubmissionNotFound => "WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND",
        /// the import changed while its release was requested; refresh the queue
        ImportReleaseStale => "WORKFLOW_IMPORT_RELEASE_STALE",
        /// import not found
        ImportNotFound => "WORKFLOW_IMPORT_NOT_FOUND",
        /// lifecycle Search requires an accepted receipt for its acquisition job run
        AcquisitionReceiptRequired => "WORKFLOW_ACQUISITION_RECEIPT_REQUIRED",
        /// manual cleanup requires title and facet
        CleanupIdentityRequired => "WORKFLOW_CLEANUP_IDENTITY_REQUIRED",
        /// password retry is awaiting reconciliation; binding preserved
        PasswordRetryAwaitingReconciliation => "WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION",
        /// retry response belongs to another download; reconciliation required
        RetryDownloadMismatch => "WORKFLOW_RETRY_DOWNLOAD_MISMATCH",
        /// retry response conflicts with observed progress; reconciliation required
        RetryProgressConflict => "WORKFLOW_RETRY_PROGRESS_CONFLICT",
        /// source cleanup already owns this download
        SourceCleanupAlreadyClaimed => "WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED",
        /// a disc import of this download placed a file copied from it, so its sources stay
        DiscDownloadKept => "WORKFLOW_DISC_DOWNLOAD_KEPT",
        /// workflow operation {id}
        OperationNotFound => "WORKFLOW_OPERATION_NOT_FOUND",
    }
}

#[cfg(test)]
mod tests {
    use super::WorkflowStoreReason;

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        assert_eq!(
            WorkflowStoreReason::CODES,
            [
                "WORKFLOW_IMPORT_SOURCES_HELD",
                "WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND",
                "WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION",
                "WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY",
                "WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED",
                "WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST",
                "WORKFLOW_IMPORT_RUNNING",
                "WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND",
                "WORKFLOW_IMPORT_RELEASE_STALE",
                "WORKFLOW_IMPORT_NOT_FOUND",
                "WORKFLOW_ACQUISITION_RECEIPT_REQUIRED",
                "WORKFLOW_CLEANUP_IDENTITY_REQUIRED",
                "WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION",
                "WORKFLOW_RETRY_DOWNLOAD_MISMATCH",
                "WORKFLOW_RETRY_PROGRESS_CONFLICT",
                "WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED",
                "WORKFLOW_DISC_DOWNLOAD_KEPT",
                "WORKFLOW_OPERATION_NOT_FOUND",
            ]
        );
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in WorkflowStoreReason::CODES {
            assert!(seen.insert(*code), "duplicate reason: {code}");
            assert!(["WORKFLOW_"].iter().any(|prefix| code.starts_with(prefix)));
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
            );
        }
    }
}
