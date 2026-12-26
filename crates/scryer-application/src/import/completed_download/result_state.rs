use super::verification::{
    verify_import_inner_with_release_evidence, verify_skipped_import_with_release_evidence,
};
use super::*;

const IMPORT_MARK_RETRY_INITIAL_SECONDS: u64 = 15;
const IMPORT_MARK_RETRY_MAX_SECONDS: u64 = 300;
const IMPORT_MARK_RETRY_MAX_ATTEMPTS: usize = 5;

pub(crate) fn schedule_non_destructive_import_mark(
    app: &AppUseCase,
    td: &TrackedDownload,
    result: &ImportResult,
    completed: Option<&CompletedDownload>,
) {
    let client_id = completed
        .map(|item| item.client_id.trim())
        .filter(|client_id| !client_id.is_empty())
        .unwrap_or_else(|| td.client_id.trim());
    if client_id.is_empty() {
        return;
    }

    let request = if let Some(completed) = completed {
        download_client_mark_imported_request(td, completed, result)
    } else {
        crate::DownloadClientMarkImportedRequest {
            client_item_id: td.client_item.download_client_item_id.clone(),
            info_hash: crate::normalize_torrent_info_hash(td.client_item.download_id.as_deref())
                .or_else(|| {
                    crate::normalize_torrent_info_hash(Some(
                        &td.client_item.download_client_item_id,
                    ))
                }),
            title_id: td.title_id.clone(),
            title_name: (!td.client_item.title_name.trim().is_empty())
                .then(|| td.client_item.title_name.clone()),
            category: td.client_item.category.clone(),
            imported_path: result.dest_path.clone(),
            download_path: None,
        }
    };
    let client_id = client_id.to_string();
    let download_client = app.services.integrations.download_client.clone();

    tokio::spawn(async move {
        let mut retry_seconds = IMPORT_MARK_RETRY_INITIAL_SECONDS;
        for attempt in 1..=IMPORT_MARK_RETRY_MAX_ATTEMPTS {
            match download_client
                .mark_imported_non_destructive_for_client_id(&client_id, &request)
                .await
            {
                Ok(()) => break,
                Err(error) => {
                    if attempt == IMPORT_MARK_RETRY_MAX_ATTEMPTS {
                        tracing::warn!(
                            client_id,
                            client_item_id = %request.client_item_id,
                            attempts = attempt,
                            error = %error,
                            "giving up marking imported download in client after bounded retries"
                        );
                        break;
                    }
                    if attempt == 1 {
                        tracing::warn!(
                            client_id,
                            client_item_id = %request.client_item_id,
                            attempt,
                            retry_seconds,
                            error = %error,
                            "failed to mark imported download in client; retrying"
                        );
                    } else {
                        tracing::debug!(
                            client_id,
                            client_item_id = %request.client_item_id,
                            attempt,
                            retry_seconds,
                            error = %error,
                            "failed to mark imported download in client; retrying"
                        );
                    }
                    tokio::time::sleep(std::time::Duration::from_secs(retry_seconds)).await;
                    retry_seconds = retry_seconds
                        .saturating_mul(2)
                        .min(IMPORT_MARK_RETRY_MAX_SECONDS);
                }
            }
        }
    });
}

async fn apply_no_video_import_backoff(
    app: &AppUseCase,
    td: &mut TrackedDownload,
    result: &ImportResult,
) -> bool {
    if result.skip_reason != Some(ImportSkipReason::NoVideoFiles) {
        return false;
    }

    let signature = no_video_import_source_signature(&result.source_path);
    let attempts = td
        .no_video_import_retry
        .as_ref()
        .filter(|retry| retry.signature == signature)
        .map(|retry| retry.attempts.saturating_add(1))
        .unwrap_or(1);

    if attempts >= NO_VIDEO_BLOCK_AFTER_UNCHANGED_ATTEMPTS {
        let result_json = scryer_codec::json::to_string(result).ok();
        if let Err(err) = app
            .update_import_status_and_notify(&result.import_id, ImportStatus::Skipped, result_json)
            .await
        {
            tracing::warn!(
                import_id = result.import_id.as_str(),
                error = %err,
                "failed to mark exhausted no-video import attempt as skipped"
            );
        }
        td.block_no_video_import_after_retries(format!(
            "{} No video files were found after {attempts} unchanged checks. Manual review required.",
            import_result_message(result, ImportStatus::Skipped)
        ));
        return true;
    }

    let delay = match attempts {
        1 => Duration::seconds(NO_VIDEO_FIRST_RETRY_DELAY_SECS),
        2 => Duration::seconds(NO_VIDEO_SECOND_RETRY_DELAY_SECS),
        _ => Duration::seconds(NO_VIDEO_SLOW_RETRY_DELAY_SECS),
    };
    let next_retry_at = Utc::now() + delay;

    let result_json = scryer_codec::json::to_string(result).ok();
    if let Err(err) = app
        .update_import_status_and_notify(&result.import_id, ImportStatus::Pending, result_json)
        .await
    {
        tracing::warn!(
            import_id = result.import_id.as_str(),
            error = %err,
            "failed to restore no-video import attempt to pending status"
        );
    }

    td.schedule_no_video_import_retry(
        signature,
        attempts,
        next_retry_at,
        format!(
            "{} Retrying automatically at {}.",
            import_result_message(result, ImportStatus::Skipped),
            next_retry_at.to_rfc3339()
        ),
    );
    true
}

fn no_video_import_source_signature(source_path: &str) -> NoVideoImportSourceSignature {
    let path = Path::new(source_path);
    let mut signature = NoVideoImportSourceSignature {
        source_path: source_path.to_string(),
        file_count: 0,
        total_bytes: 0,
        latest_mtime: None,
    };
    accumulate_no_video_source_signature(path, &mut signature);
    signature
}

fn accumulate_no_video_source_signature(path: &Path, signature: &mut NoVideoImportSourceSignature) {
    let disk = crate::disk::Disk::process();
    let crate::disk::PathReading::Known {
        kind,
        len,
        modified,
        ..
    } = disk.follow_blocking(path)
    else {
        return;
    };
    update_no_video_signature_mtime(signature, modified);

    if kind == crate::disk::EntryKind::File {
        signature.file_count = signature.file_count.saturating_add(1);
        signature.total_bytes = signature.total_bytes.saturating_add(len.unwrap_or(0));
        return;
    }

    if kind == crate::disk::EntryKind::Directory
        && let Ok(entries) = disk.list_blocking(path)
    {
        for entry in entries {
            accumulate_no_video_source_signature(&entry.path, signature);
        }
    }
}

fn update_no_video_signature_mtime(
    signature: &mut NoVideoImportSourceSignature,
    modified: Option<std::time::SystemTime>,
) {
    let Some(modified) = modified else {
        return;
    };
    let modified = DateTime::<Utc>::from(modified);
    if signature
        .latest_mtime
        .is_none_or(|latest| modified > latest)
    {
        signature.latest_mtime = Some(modified);
    }
}

fn schedule_import_verification_retry(td: &mut TrackedDownload) {
    td.schedule_import_execution_retry(Utc::now(), |_, next_retry_at| {
        format!(
            "Import verification is temporarily unavailable. Retrying at {}.",
            next_retry_at.to_rfc3339()
        )
    });
}

/// A successful pass whose result could not be verified as complete goes back
/// to `ImportPending` behind the execution backoff, never straight back onto
/// the next poll. Progress (a pass that imported something new) resets the
/// backoff at the call site, so a client still delivering files is picked up
/// promptly while a download that can never verify settles at the 15 minute
/// cap instead of re-running its import every cycle. A pass that imported
/// nothing new also counts toward the stalled-pass limit, which blocks the
/// download for the operator instead of retrying it forever.
async fn schedule_partial_import_retry(
    app: &AppUseCase,
    td: &mut TrackedDownload,
    result: &ImportResult,
    progress: ImportPassProgress,
) {
    // A file left out because its source refused the read stays out until the
    // operator settles that; the files already placed are kept.
    if let Some(fault) = result.source_fault.filter(|fault| fault.needs_operator()) {
        td.block_import_for_source_fault(
            fault,
            import_result_message(result, ImportStatus::Skipped),
        );
        return;
    }
    if progress.new_units_this_pass > 0 {
        td.stalled_import_passes = 0;
    } else if td.record_stalled_import_pass() {
        block_import_at_retry_limit(
            app,
            td,
            result,
            "the import could not be verified as complete",
        )
        .await;
        return;
    }
    schedule_partial_import_backoff(td);
}

fn schedule_partial_import_backoff(td: &mut TrackedDownload) {
    td.schedule_import_execution_retry(Utc::now(), |_, next_retry_at| {
        format!(
            "Import partially completed; waiting for remaining files or verification. Retrying at {}.",
            next_retry_at.to_rfc3339()
        )
    });
}

/// Outcomes that clear by themselves: the source still being written, changed
/// or briefly unreadable, a full disk, a denied permission. Retrying them is
/// never counted against the stalled-pass limit.
fn import_outcome_is_transient(result: &ImportResult) -> bool {
    matches!(
        result.skip_reason,
        Some(
            ImportSkipReason::DownloadInProgress
                | ImportSkipReason::SourceChanged
                | ImportSkipReason::SourceUnavailable
                | ImportSkipReason::DiskFull
                | ImportSkipReason::PermissionDenied
        )
    )
}

/// Ends automatic retries of a download whose passes keep ending the same way
/// without importing anything new. The import record carries the coded reason
/// so the queue and history explain it; nothing is cleaned up.
async fn block_import_at_retry_limit(
    app: &AppUseCase,
    td: &mut TrackedDownload,
    result: &ImportResult,
    cause: &str,
) {
    let last = import_result_message(result, ImportStatus::Skipped);
    let message = format!(
        "Automatic import stopped after {} passes in a row imported nothing new: {cause}. \
         Last result: {last} Retry the import once the cause is fixed.",
        crate::tracked_downloads::IMPORT_STALLED_PASS_LIMIT,
    );
    let mut blocked = result.clone();
    blocked.reason_code = Some(crate::ImportReason::RetryLimitReached.code().to_string());
    blocked.error_message = Some(message.clone());
    let status = match result.decision {
        ImportDecision::Failed => ImportStatus::Failed,
        ImportDecision::Imported => ImportStatus::Completed,
        _ => ImportStatus::Skipped,
    };
    if let Err(err) = app
        .update_import_status_and_notify(
            &result.import_id,
            status,
            scryer_codec::json::to_string(&blocked).ok(),
        )
        .await
    {
        tracing::warn!(
            import_id = result.import_id.as_str(),
            error = %err,
            "failed to record the retry limit on the import attempt"
        );
    }
    tracing::warn!(
        id = %td.id,
        import_id = result.import_id.as_str(),
        passes = td.stalled_import_passes,
        cause,
        "import: stalled-pass limit reached; blocking for the operator"
    );
    td.client_item.attention_reason = Some(message.clone());
    td.client_item.attention_reason_code =
        Some(crate::ImportReason::RetryLimitReached.code().to_string());
    td.block_import_after_retry_limit(message);
}

/// What settling a released hold did to the tracked download.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ReleasedHoldVerdict {
    /// Verification proved the download complete.
    Imported,
    /// Not proven complete: back to `ImportPending` behind the ordinary retry
    /// backoff, with nothing cleaned up.
    AwaitingImport,
    /// A held import's reason means the download may hold content that was
    /// never extracted or imported, and verification did not prove every
    /// expected unit imported. It is left blocked for the operator, with no
    /// retry scheduled and nothing cleaned up.
    Unproven,
}

/// Shown on a download whose release was refused because nothing proves
/// every file in it was imported.
pub(crate) const RELEASED_HOLD_UNPROVEN_WARNING: &str = "Held sources were released, but nothing \
     proves every file in this download was imported, so it was not marked imported and \
     nothing was removed. Import the rest or remove the download yourself.";

/// Settle a download whose import was held, once an operator released that
/// hold, exactly as the import path would verify it: with the release
/// evidence resolved from the download's submission, and in the same mode the
/// held imports used. Imported only when that verification proves the
/// download complete. When `require_positive_proof` is set, anything short of
/// that proof, including a verdict that rests on the verifier's fallback
/// (expected units not established, partly covered, or only visible files
/// accounted for), leaves it blocked rather than returning it to the retry.
///
/// An error means nothing was settled and the download was left untouched:
/// its completed source is unknown, or the release evidence of a download
/// Scryer grabbed could not be resolved. Without that evidence a pack whose
/// name does not parse could verify against its imported files alone.
pub(crate) async fn settle_released_import_hold(
    app: &AppUseCase,
    td: &mut TrackedDownload,
    verification: crate::tracked_downloads::HeldImportVerification,
) -> AppResult<ReleasedHoldVerdict> {
    let Some(completed) = td.completed_source.clone() else {
        return Err(crate::AppError::validation_refused(
            crate::ImportReason::CompletedDownloadNotObservedYet,
            "the completed download has not been observed yet; release again once it has",
        ));
    };
    let (completed, release_evidence) = match resolve_completed_download_origin_for_import(
        app,
        &completed,
        Some(&td.client_item),
        td.canonical_download_id(),
    )
    .await?
    {
        ResolvedCompletedDownloadOriginForImport::Ready {
            completed,
            release_evidence,
        } => (*completed, Some(release_evidence)),
        ResolvedCompletedDownloadOriginForImport::NoScryerOrigin => {
            if td.client_item.is_scryer_origin {
                return Err(crate::AppError::validation_refused(
                    crate::ImportReason::GrabDownloadCameCouldNotResolved,
                    "the grab this download came from could not be resolved; release again \
                         once it can",
                ));
            }
            (completed, None)
        }
    };
    let snapshot = td.clone();
    let verified = async {
        use super::verification::{VerificationOutcome, verify_released_hold_outcome};
        let mut outcomes = Vec::with_capacity(2);
        // A held automatic import with no recorded mode is verified as one.
        if verification.automatic || verification.manual_expected_mapping_count.is_none() {
            outcomes.push(
                verify_released_hold_outcome(
                    app,
                    &snapshot,
                    &completed,
                    release_evidence.as_ref(),
                    None,
                )
                .await?,
            );
        }
        if let Some(expected) = verification.manual_expected_mapping_count {
            outcomes.push(
                verify_released_hold_outcome(
                    app,
                    &snapshot,
                    &completed,
                    release_evidence.as_ref(),
                    Some(expected),
                )
                .await?,
            );
        }
        Ok::<_, crate::AppError>(if outcomes.contains(&VerificationOutcome::NotProven) {
            VerificationOutcome::NotProven
        } else if outcomes.contains(&VerificationOutcome::Fallback) {
            VerificationOutcome::Fallback
        } else {
            VerificationOutcome::Proven
        })
    }
    .await;
    match verified {
        Ok(outcome)
            if outcome == super::verification::VerificationOutcome::Proven
                || (outcome == super::verification::VerificationOutcome::Fallback
                    && !verification.require_positive_proof) =>
        {
            td.clear_no_video_import_retry();
            td.clear_import_execution_retry();
            td.state = TrackedDownloadState::Imported;
            td.status = TrackedDownloadStatus::Ok;
            td.status_messages.clear();
            Ok(ReleasedHoldVerdict::Imported)
        }
        // The ordinary retry settles on the fallback verdict, so a download
        // that needs positive proof never goes back to it: it stays blocked
        // for the operator whether the proof fell short or is missing. When
        // the evidence could not be read at all, nothing is settled and the
        // release stays open for another attempt.
        Ok(_) if verification.require_positive_proof => {
            block_unproven_release(td);
            Ok(ReleasedHoldVerdict::Unproven)
        }
        Err(error) if verification.require_positive_proof => {
            tracing::warn!(tracked_id = %td.id, error = %error, "import verification evidence is unavailable");
            Err(error)
        }
        Ok(_) => {
            // The operator's release, not a repeat pass: it is not counted.
            schedule_partial_import_backoff(td);
            Ok(ReleasedHoldVerdict::AwaitingImport)
        }
        Err(error) => {
            tracing::warn!(tracked_id = %td.id, error = %error, "import verification evidence is unavailable");
            schedule_import_verification_retry(td);
            Ok(ReleasedHoldVerdict::AwaitingImport)
        }
    }
}

/// Leave a released download blocked for the operator, with no retry that
/// could later settle it and nothing cleaned up.
fn block_unproven_release(td: &mut TrackedDownload) {
    td.clear_no_video_import_retry();
    td.clear_import_execution_retry();
    td.state = TrackedDownloadState::ImportBlocked;
    td.status = TrackedDownloadStatus::Warning;
    td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from(
        RELEASED_HOLD_UNPROVEN_WARNING.to_string(),
    )];
}

#[cfg(test)]
pub(super) async fn apply_import_result(
    app: &AppUseCase,
    td: &mut TrackedDownload,
    result: ImportResult,
    files_imported_this_pass: usize,
) -> bool {
    apply_import_result_with_completed(app, td, result, files_imported_this_pass, None, None).await
}

/// What one import pass recorded, as two counts that answer different
/// questions.
#[derive(Clone, Copy, Debug)]
pub(super) struct ImportPassProgress {
    /// Success rows the pass wrote, including another row for a source and
    /// unit that had already succeeded. Verification reads this.
    pub(super) success_rows_this_pass: usize,
    /// Source-and-unit pairs that had no success before the pass. Only this
    /// resets the execution backoff.
    pub(super) new_units_this_pass: usize,
}

pub(crate) async fn apply_import_result_with_completed(
    app: &AppUseCase,
    td: &mut TrackedDownload,
    result: ImportResult,
    files_imported_this_pass: usize,
    completed: Option<&CompletedDownload>,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
) -> bool {
    apply_import_pass_result(
        app,
        td,
        result,
        ImportPassProgress {
            success_rows_this_pass: files_imported_this_pass,
            new_units_this_pass: files_imported_this_pass,
        },
        completed,
        release_evidence,
    )
    .await
}

/// Whether a completed import that took nothing ends its download as failed
/// rather than import-blocked: a torrent of Scryer's own grab whose files all
/// lost to the library, or whose archives failed every allowed extraction.
/// Refusals an operator has to resolve, extractions held for a reason other
/// than the archives themselves, downloads Scryer did not grab and Usenet
/// downloads stay import-blocked.
fn import_refusal_settles_torrent(
    app: &AppUseCase,
    td: &TrackedDownload,
    result: &ImportResult,
) -> bool {
    let archives_failed = result.skip_reason == Some(ImportSkipReason::ArchiveExtractionBlocked)
        && result
            .reason_code
            .as_deref()
            .and_then(crate::ArchiveExtractionReason::parse)
            == Some(crate::ArchiveExtractionReason::Blocked);
    result.decision != ImportDecision::Imported
        && !result.needs_reconciliation
        // A file nobody could read was not refused by the library.
        && !result
            .source_fault
            .is_some_and(scryer_domain::ImportSourceFault::needs_operator)
        && (result.release_refused || archives_failed)
        && td.client_item.is_scryer_origin
        && crate::seeding_gate::download_job_is_torrent(app, &td.client_type, td.job_protocol)
}

pub(super) async fn apply_import_pass_result(
    app: &AppUseCase,
    td: &mut TrackedDownload,
    result: ImportResult,
    progress: ImportPassProgress,
    completed: Option<&CompletedDownload>,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
) -> bool {
    let files_imported_this_pass = progress.success_rows_this_pass;
    // A member refused where only the operator can settle what is on disk
    // blocks the download as the same refusal of a single file does, however
    // much else the pass placed.
    if result.needs_reconciliation {
        td.clear_import_execution_retry();
        td.state = TrackedDownloadState::ImportBlocked;
        td.status = TrackedDownloadStatus::Error;
        let message = result
            .error_message
            .clone()
            .unwrap_or_else(|| "Import needs manual reconciliation".into());
        td.client_item.attention_reason = Some(message.clone());
        td.client_item.attention_reason_code = result.reason_code.clone();
        td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from(
            message,
        )];
        return false;
    }
    if result.decision == ImportDecision::Imported
        && crate::import_workflow::scene_subtitle_hold_from_fields(
            None,
            result.skip_reason.as_ref().map(ImportSkipReason::as_str),
            result.error_message.as_deref(),
        )
    {
        td.state = TrackedDownloadState::ImportBlocked;
        td.status = TrackedDownloadStatus::Warning;
        td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
            crate::tracked_downloads::TrackedStatusMessageKind::SceneSubtitlePending,
            crate::import_workflow::SCENE_SUBTITLE_PENDING_WARNING,
        )];
        return false;
    }
    let already_imported = result.decision == ImportDecision::Skipped
        && result.skip_reason == Some(ImportSkipReason::AlreadyImported);
    let intentionally_ignored_aggregate =
        result.decision == ImportDecision::Skipped && result.skip_reason.is_none();
    if result.decision == ImportDecision::Imported
        || already_imported
        || intentionally_ignored_aggregate
    {
        if result.decision == ImportDecision::Imported || already_imported {
            td.clear_no_video_import_retry();
            // Only progress resets the execution backoff. A pass that imported
            // nothing new (a duplicate refusal, a re-verification) must keep
            // growing the delay, or an unverifiable download re-runs its import
            // on every poll forever. Another success row for a source and
            // unit that had already succeeded is not progress.
            if progress.new_units_this_pass > 0 {
                td.clear_import_execution_retry();
                td.stalled_import_passes = 0;
            }
        }
        let verification = if intentionally_ignored_aggregate {
            verify_skipped_import_with_release_evidence(
                app,
                td,
                files_imported_this_pass,
                completed,
                release_evidence,
            )
            .await
        } else {
            verify_import_inner_with_release_evidence(
                app,
                td,
                files_imported_this_pass,
                completed,
                release_evidence,
            )
            .await
        };
        let verified = match verification {
            Ok(verified) => verified,
            Err(error) => {
                tracing::warn!(tracked_id = %td.id, error = %error, "import verification evidence is unavailable");
                schedule_import_verification_retry(td);
                return false;
            }
        };
        if verified {
            td.clear_no_video_import_retry();
            td.clear_import_execution_retry();
            td.stalled_import_passes = 0;
            td.state = TrackedDownloadState::Imported;
            td.status = TrackedDownloadStatus::Ok;
            td.status_messages.clear();
            schedule_non_destructive_import_mark(app, td, &result, completed);
            return true;
        }

        if result.decision == ImportDecision::Imported {
            schedule_partial_import_retry(app, td, &result, progress).await;
            return false;
        }
    }

    if result.decision == ImportDecision::Rejected && result.release_burned {
        // The series aggregate stores the completed download's job directory
        // in `source_path`; equality is safely inside that directory, so a
        // dedicated job directory is removed whole.
        td.clear_no_video_import_retry();
        td.clear_import_execution_retry();
        if !crate::seeding_gate::download_job_is_torrent(app, &td.client_type, td.job_protocol) {
            let (library_id, resolved_facet) =
                crate::import_workflow::cleanup_routing_scope_for_title_id(
                    app,
                    td.title_id.as_deref(),
                )
                .await;
            let facet = resolved_facet
                .or_else(|| crate::import_workflow::facet_from_tracked_label(td.facet.as_stored()));
            let routing_key = if td.client_id.trim().is_empty() {
                td.client_type.as_str()
            } else {
                td.client_id.as_str()
            };
            let should_remove = match facet.as_ref() {
                Some(facet) => {
                    app.should_remove_failed_download(library_id.as_deref(), facet, routing_key)
                        .await
                }
                None => false,
            };

            if should_remove {
                if let Some(completed) = completed {
                    let rejected_sources = vec![crate::stored_paths::stored_path_to_path_buf(
                        &result.source_path,
                    )];
                    match crate::import_workflow::delete_burned_download_data(
                        app,
                        completed,
                        &rejected_sources,
                    )
                    .await
                    {
                        crate::import_workflow::BurnedDataCleanupOutcome::DeletedDirectory(
                            path,
                        ) => {
                            tracing::info!(
                                path = %path.display(),
                                "import: deleted burned Usenet download directory"
                            );
                        }
                        crate::import_workflow::BurnedDataCleanupOutcome::DeletedFiles(paths) => {
                            tracing::info!(
                                paths = ?paths,
                                "import: deleted burned Usenet download source files"
                            );
                        }
                        crate::import_workflow::BurnedDataCleanupOutcome::Skipped(reason) => {
                            tracing::warn!(
                                import_id = result.import_id.as_str(),
                                job_dir = %completed.dest_dir,
                                reason,
                                "import: skipped burned Usenet download data cleanup"
                            );
                        }
                        crate::import_workflow::BurnedDataCleanupOutcome::Failed(error) => {
                            tracing::warn!(
                                import_id = result.import_id.as_str(),
                                job_dir = %completed.dest_dir,
                                error = %error,
                                "import: failed to clean up burned Usenet download data"
                            );
                        }
                        crate::import_workflow::BurnedDataCleanupOutcome::NotReached {
                            cause,
                            deleted_files,
                        } => {
                            tracing::warn!(
                                import_id = result.import_id.as_str(),
                                job_dir = %completed.dest_dir,
                                cause = %cause,
                                deleted_files = ?deleted_files,
                                "import: the share of the burned Usenet download did not answer; its data was kept"
                            );
                        }
                    }
                } else {
                    tracing::warn!(
                        import_id = result.import_id.as_str(),
                        "import: no completed download source available for burned data cleanup"
                    );
                }
            } else {
                tracing::info!(
                    client_id = routing_key,
                    "Remove failed is off for this client; keeping the client's copy of the burned download"
                );
            }
        }

        td.state = TrackedDownloadState::Failed;
        td.status = TrackedDownloadStatus::Error;
        td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from(
            import_result_message(&result, ImportStatus::Failed),
        )];
        td.burned_by_import_gate = true;
        return false;
    }

    if result.skip_reason == Some(ImportSkipReason::UnwantedExecutables) {
        // A download that holds nothing but executables is a bad posting, not
        // a download to review. A grab of Scryer's own goes to failure
        // handling, which blocklists the release, reopens the scope and lets
        // terminal cleanup remove the download and its files from the client.
        // A download Scryer did not grab stays blocked for the operator.
        td.clear_no_video_import_retry();
        td.clear_import_execution_retry();
        if td.client_item.is_scryer_origin {
            let message = result
                .error_message
                .clone()
                .unwrap_or_else(|| import_result_message(&result, ImportStatus::Failed));
            tracing::warn!(
                id = %td.id,
                reason = %message,
                "import: download holds only unwanted executables; routing to failure handling"
            );
            td.state = TrackedDownloadState::FailedPending;
            td.status = TrackedDownloadStatus::Error;
            td.client_item.attention_reason = Some(message.clone());
            td.client_item.attention_reason_code = None;
            td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
                crate::tracked_downloads::TrackedStatusMessageKind::UnwantedExecutables,
                message,
            )];
            td.burned_by_import_gate = true;
            return false;
        }
    }

    if result.skip_reason == Some(ImportSkipReason::NoVideoFiles) {
        match import_artifacts_for_completed_download(app, td, completed).await {
            Err(error) => {
                tracing::warn!(
                    tracked_id = %td.id,
                    error = %error,
                    "no-video retry cannot read artifact evidence; preserving retryable state"
                );
                schedule_import_verification_retry(td);
                return false;
            }
            Ok(artifacts) => {
                let successful_artifacts = artifacts
                    .iter()
                    .filter(|artifact| {
                        matches!(artifact.result.as_str(), "imported" | "already_present")
                    })
                    .count();
                if successful_artifacts > 0 {
                    let verified = match verify_import_inner_with_release_evidence(
                        app,
                        td,
                        files_imported_this_pass,
                        completed,
                        release_evidence,
                    )
                    .await
                    {
                        Ok(verified) => verified,
                        Err(error) => {
                            tracing::warn!(tracked_id = %td.id, error = %error, "import verification evidence is unavailable");
                            schedule_import_verification_retry(td);
                            return false;
                        }
                    };
                    if verified {
                        td.clear_no_video_import_retry();
                        td.clear_import_execution_retry();
                        td.stalled_import_passes = 0;
                        td.state = TrackedDownloadState::Imported;
                        td.status = TrackedDownloadStatus::Ok;
                        td.status_messages.clear();
                        schedule_non_destructive_import_mark(app, td, &result, completed);
                        return true;
                    }
                    schedule_partial_import_retry(app, td, &result, progress).await;
                    return false;
                }
            }
        }

        if apply_no_video_import_backoff(app, td, &result).await {
            return false;
        }
    }

    td.clear_no_video_import_retry();

    if completed_import_result_is_retryable(&result) {
        if progress.new_units_this_pass > 0 {
            td.stalled_import_passes = 0;
        } else if !import_outcome_is_transient(&result) && td.record_stalled_import_pass() {
            block_import_at_retry_limit(app, td, &result, "the same failure repeated").await;
            return false;
        }
        let result_json = scryer_codec::json::to_string(&result).ok();
        if let Err(err) = app
            .update_import_status_and_notify(&result.import_id, ImportStatus::Pending, result_json)
            .await
        {
            tracing::warn!(
                import_id = result.import_id.as_str(),
                error = %err,
                "failed to restore retryable import attempt to pending status"
            );
        }
        // Sonarr re-attempts an approved-but-failed import on every refresh;
        // Scryer does the same behind a capped backoff so a stuck share or a
        // slow unpack does not hammer the pipeline, and stops once the same
        // outcome has repeated past the stalled-pass limit.
        let attempts = td.schedule_import_execution_retry(Utc::now(), |attempts, next_retry_at| {
            retryable_import_result_message(&result, attempts, next_retry_at)
        });
        tracing::info!(
            id = %td.id,
            import_id = result.import_id.as_str(),
            decision = ?result.decision,
            skip_reason = ?result.skip_reason,
            error = result.error_message.as_deref().unwrap_or_default(),
            attempts,
            "import: execution failed; scheduled automatic retry"
        );
        return false;
    }

    td.clear_import_execution_retry();

    if import_refusal_settles_torrent(app, td, &result) {
        // A torrent of Scryer's own grab that import took nothing from goes
        // to failure handling, like a burned release: the release is
        // blocklisted, its scope is searched again, and terminal cleanup
        // seeds the torrent to its goal before the client removes it.
        let message = import_result_message(&result, ImportStatus::Failed);
        tracing::info!(
            id = %td.id,
            import_id = result.import_id.as_str(),
            skip_reason = ?result.skip_reason,
            reason = %message,
            "import: refused torrent routed to failure handling"
        );
        td.state = TrackedDownloadState::FailedPending;
        td.status = TrackedDownloadStatus::Error;
        td.client_item.attention_reason = Some(message.clone());
        td.client_item.attention_reason_code = None;
        td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
            crate::tracked_downloads::TrackedStatusMessageKind::ImportRefused,
            message,
        )];
        td.burned_by_import_gate = true;
        return false;
    }

    match result.decision {
        ImportDecision::Failed => {
            td.state = TrackedDownloadState::ImportBlocked;
            td.status = TrackedDownloadStatus::Error;
            let text = import_result_message(&result, ImportStatus::Failed);
            // Installing an extractor reopens this download.
            let message =
                if result.skip_reason == Some(ImportSkipReason::ArchiveExtractionPluginRequired) {
                    crate::tracked_downloads::TrackedStatusMessage::new(
                    crate::tracked_downloads::TrackedStatusMessageKind::ArchiveExtractorRequired,
                    text,
                )
                } else {
                    crate::tracked_downloads::TrackedStatusMessage::of_source_fault(
                        result.source_fault,
                        text,
                    )
                };
            td.status_messages = vec![message];
            false
        }
        _ => {
            td.state = TrackedDownloadState::ImportBlocked;
            td.status = TrackedDownloadStatus::Warning;
            td.status_messages = vec![
                crate::tracked_downloads::TrackedStatusMessage::of_source_fault(
                    result.source_fault,
                    import_result_message(&result, ImportStatus::Skipped),
                ),
            ];
            false
        }
    }
}

fn download_client_mark_imported_request(
    td: &TrackedDownload,
    completed: &CompletedDownload,
    result: &ImportResult,
) -> crate::DownloadClientMarkImportedRequest {
    crate::DownloadClientMarkImportedRequest {
        client_item_id: completed.download_client_item_id.clone(),
        info_hash: crate::normalize_torrent_info_hash(completed.download_id.as_deref()).or_else(
            || crate::normalize_torrent_info_hash(Some(&completed.download_client_item_id)),
        ),
        title_id: td.title_id.clone(),
        title_name: (!td.client_item.title_name.trim().is_empty())
            .then(|| td.client_item.title_name.clone()),
        category: completed
            .category
            .clone()
            .or_else(|| td.client_item.category.clone()),
        imported_path: result
            .dest_path
            .as_deref()
            .filter(|path| !path.trim().is_empty())
            .map(str::to_string),
        download_path: (!completed.dest_dir.trim().is_empty()).then(|| completed.dest_dir.clone()),
    }
}

fn retryable_import_result_message(
    result: &ImportResult,
    attempts: u32,
    next_retry_at: DateTime<Utc>,
) -> String {
    let detail = import_result_message(result, ImportStatus::Skipped);
    format!(
        "{detail} Retrying automatically (attempt {attempts}) at {}.",
        next_retry_at.to_rfc3339()
    )
}

fn import_result_message(result: &ImportResult, fallback_status: ImportStatus) -> String {
    if let Some(message) = result
        .error_message
        .as_ref()
        .filter(|message| !message.trim().is_empty())
    {
        return message.clone();
    }

    if let Some(skip_reason) = result.skip_reason.as_ref() {
        return format!("Import blocked: {}", skip_reason.as_str());
    }

    format!("Import ended with status {}", fallback_status.as_str())
}
