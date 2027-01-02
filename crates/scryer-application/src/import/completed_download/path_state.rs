use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CompletedDownloadPathState {
    Ready,
    /// Still inside the grace window.
    Retry,
    /// Past the grace window: an automatic retry is scheduled.
    RetryAfterGrace,
    Blocked,
    /// The path refused the read for a cause only the operator can change:
    /// no wait changes it, so nothing is retried.
    Refused(scryer_domain::ImportSourceFault),
}

pub(super) fn evaluate_completed_download_path(
    td: &mut TrackedDownload,
    completed: &CompletedDownload,
    now: DateTime<Utc>,
) -> CompletedDownloadPathState {
    if completed_download_path_is_unsupported_url(&completed.dest_dir) {
        td.path_missing_since = None;
        td.status = TrackedDownloadStatus::Warning;
        td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
            crate::tracked_downloads::TrackedStatusMessageKind::PathUnsupported,
            PATH_URL_UNSUPPORTED_MESSAGE,
        )];
        return CompletedDownloadPathState::Blocked;
    }

    // One read answers whether the path is there and, when it is not, why. No
    // path at all names no cause.
    let fault = if completed.dest_dir.trim().is_empty() {
        Some(None)
    } else {
        crate::disk::Disk::process()
            .read_target_blocking(Path::new(&completed.dest_dir))
            .err()
            .map(|fault| Some(crate::import_source_fault_of(fault.cause())))
    };

    // A path that is there is no use while it may hold other downloads' files
    // and nobody can say which are this one's.
    let fault = fault.or_else(|| {
        crate::import::source::ImportSource::of(completed)
            .refusal()
            .map(Some)
    });

    let Some(fault) = fault else {
        if td.path_missing_since.take().is_some() {
            td.clear_import_execution_retry();
            td.status_messages.clear();
            if td.status == TrackedDownloadStatus::Warning {
                td.status = TrackedDownloadStatus::Ok;
            }
        }
        return CompletedDownloadPathState::Ready;
    };
    if let Some(fault) = fault.filter(|fault| fault.needs_operator()) {
        td.block_import_for_source_fault(fault, crate::import_source_fault_sentence(fault));
        return CompletedDownloadPathState::Refused(fault);
    }

    let missing_since = td.path_missing_since.get_or_insert(now);
    let elapsed = now.signed_duration_since(*missing_since);
    if elapsed < Duration::minutes(COMPLETED_PATH_GRACE_PERIOD_MINUTES) {
        td.status = TrackedDownloadStatus::Warning;
        td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
            crate::tracked_downloads::TrackedStatusMessageKind::PathWaiting(fault),
            match fault {
                Some(fault @ scryer_domain::ImportSourceFault::FilesNotReported) => {
                    crate::import_source_fault_sentence(fault)
                }
                _ => PATH_WAITING_MESSAGE,
            },
        )];
        return CompletedDownloadPathState::Retry;
    }

    td.status = TrackedDownloadStatus::Warning;
    td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
        crate::tracked_downloads::TrackedStatusMessageKind::PathUnavailable(fault),
        match fault {
            Some(fault @ scryer_domain::ImportSourceFault::FilesNotReported) => {
                crate::import_source_fault_sentence(fault).to_string()
            }
            _ => missing_completed_download_path_message(completed),
        },
    )];
    td.import_execution_retry = Some(crate::tracked_downloads::ImportExecutionRetryState {
        attempts: 1,
        next_retry_at: now + Duration::minutes(5),
        cause: crate::tracked_downloads::RetryCause::Failure,
    });
    CompletedDownloadPathState::RetryAfterGrace
}

fn missing_completed_download_path_message(completed: &CompletedDownload) -> String {
    if completed.dest_dir.contains("/completed-symlinks/") {
        PATH_BLOCKED_NZBDAV_SYMLINK_MESSAGE.to_string()
    } else {
        PATH_BLOCKED_MESSAGE.to_string()
    }
}

fn completed_download_path_is_unsupported_url(dest_dir: &str) -> bool {
    let normalized = dest_dir.trim().to_ascii_lowercase();
    normalized.contains("://") || normalized.starts_with("webdav:")
}
