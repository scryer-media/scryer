pub async fn import_completed_download(
    app: &AppUseCase,
    actor: &User,
    completed: &CompletedDownload,
) -> AppResult<ImportResult> {
    import_completed_download_with_identity_policy(
        app,
        actor,
        completed,
        CompletedImportIdentityPolicy::RequireSubmission,
        None,
        None,
        None,
    )
    .await
}

pub async fn import_completed_download_for_manual_review(
    app: &AppUseCase,
    actor: &User,
    completed: &CompletedDownload,
) -> AppResult<ImportResult> {
    import_completed_download_with_identity_policy(
        app,
        actor,
        completed,
        CompletedImportIdentityPolicy::AllowUnresolved,
        None,
        None,
        None,
    )
    .await
}

pub(crate) async fn import_completed_download_for_manual_review_with_title_override(
    app: &AppUseCase,
    actor: &User,
    completed: &CompletedDownload,
    title_id: &str,
    release_evidence: Option<&ReleaseEvidence>,
) -> AppResult<ImportResult> {
    import_completed_download_with_identity_policy(
        app,
        actor,
        completed,
        CompletedImportIdentityPolicy::AllowUnresolved,
        Some(title_id),
        release_evidence,
        None,
    )
    .await
}

pub(crate) async fn import_completed_download_for_tracked(
    app: &AppUseCase,
    actor: &User,
    completed: &CompletedDownload,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    target_title_id: Option<&str>,
    release_evidence: Option<&ReleaseEvidence>,
    preparation_permit: tokio::sync::OwnedSemaphorePermit,
) -> AppResult<ImportResult> {
    import_completed_download_with_identity_policy_for_download(
        app,
        actor,
        completed,
        CompletedImportIdentityPolicy::RequireSubmission,
        target_title_id,
        release_evidence,
        canonical_download_id,
        Some(preparation_permit),
    )
    .await
}

/// Who chose the requested target title, which decides how a disagreement with a
/// durable Scryer submission is settled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CompletedImportIdentityPolicy {
    /// Automatic import: the target (if any) is the tracked download's
    /// validated title. A Scryer submission is authoritative over it — the
    /// submission wins and the disagreement is logged, never an error.
    RequireSubmission,
    /// Manual review: the target is an operator's explicit choice. It is
    /// passed through as-is so `resolve_completed_import_target` rejects a
    /// choice outside the durable Scryer submission title.
    AllowUnresolved,
}

async fn import_completed_download_with_identity_policy(
    app: &AppUseCase,
    actor: &User,
    completed: &CompletedDownload,
    identity_policy: CompletedImportIdentityPolicy,
    target_title_id: Option<&str>,
    release_evidence: Option<&ReleaseEvidence>,
    preparation_permit: Option<tokio::sync::OwnedSemaphorePermit>,
) -> AppResult<ImportResult> {
    import_completed_download_with_identity_policy_for_download(
        app,
        actor,
        completed,
        identity_policy,
        target_title_id,
        release_evidence,
        None,
        preparation_permit,
    )
    .await
}

#[expect(
    clippy::too_many_arguments,
    reason = "import orchestration keeps canonical ownership and preparation permits explicit"
)]
async fn import_completed_download_with_identity_policy_for_download(
    app: &AppUseCase,
    actor: &User,
    completed: &CompletedDownload,
    identity_policy: CompletedImportIdentityPolicy,
    target_title_id: Option<&str>,
    release_evidence: Option<&ReleaseEvidence>,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    preparation_permit: Option<tokio::sync::OwnedSemaphorePermit>,
) -> AppResult<ImportResult> {
    let _source_permit = app
        .runtime
        .imports
        .execution_coordinator
        .try_acquire_source(completed)
        .await
        .ok_or_else(|| AppError::validation_refused(crate::ImportReason::DownloadAlreadyBeingImported, "this download is already being imported"))?;
    let source = completed_download_identity(completed);
    let canonical = match canonical_download_id {
        Some(id) => Some(*id),
        None => active_canonical_download_id(app, &source).await?,
    };
    if let Some(id) = canonical
        && app
            .services
            .workflow
            .imports
            .get_import_retry_claim(&id)
            .await?
            .is_some()
    {
        return Err(AppError::validation_refused(crate::ImportReason::DownloadAwaitingImportRetryReconciliation, "this download is awaiting import retry reconciliation"));
    }
    let request = match prepare_completed_import_request(
        app,
        completed,
        identity_policy,
        target_title_id,
        release_evidence,
        canonical.as_ref(),
    )
    .await?
    {
        CompletedImportProgress::Ready(request) => *request,
        CompletedImportProgress::Finished(result) => return Ok(*result),
    };
    let request = match validate_completed_import_source_and_mark_processing(app, request).await? {
        CompletedImportProgress::Ready(request) => *request,
        CompletedImportProgress::Finished(result) => return Ok(*result),
    };

    execute_completed_import(app, actor, request, preparation_permit).await
}

struct CompletedImportRequest {
    completed: CompletedDownload,
    release_evidence: ReleaseEvidence,
    target_title_id: Option<String>,
    import_id: String,
    started_at: DateTime<Utc>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct CompletedImportRequestPayload {
    completed: CompletedDownload,
    release_evidence: ReleaseEvidence,
    /// The title the import must land in when the release evidence carries no
    /// Scryer identity: the tracked download's validated title for automatic
    /// imports, or the operator's chosen title for manual review. Persisted so
    /// a retry after the tracked download is gone still lands in it.
    #[serde(default, alias = "manual_title_id")]
    target_title_id: Option<String>,
}

/// Where the release evidence for an import attempt came from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CompletedImportEvidenceSource {
    /// The caller resolved it itself (tracked auto-import, manual selection).
    Override,
    /// A live `download_submissions` row for the completed download.
    FreshRow,
    /// No row exists any more; the evidence an earlier attempt persisted.
    Persisted,
    /// Nothing durable: the client-reported observation.
    FreshObservation,
}

struct CompletedImportEvidenceInputs<'a> {
    identity_policy: CompletedImportIdentityPolicy,
    /// The live submission lookup, or `None` when it failed transiently.
    fresh_resolution: Option<&'a CompletedDownloadSubmissionResolution>,
    release_evidence_override: Option<&'a ReleaseEvidence>,
    persisted_release_evidence: Option<&'a ReleaseEvidence>,
    persisted_target_title_id: Option<&'a str>,
    requested_target_title_id: Option<&'a str>,
    completed: &'a CompletedDownload,
}

struct SelectedCompletedImportEvidence {
    release_evidence: ReleaseEvidence,
    target_title_id: Option<String>,
    source: CompletedImportEvidenceSource,
}

fn non_empty_title_id(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// Chooses the release evidence and target title for an import attempt.
///
/// A live `download_submissions` row is authoritative over anything an earlier
/// attempt persisted: after an operator reassignment the row is rewritten to
/// name the new title, and a retry that replayed the stale persisted
/// `ScryerSubmission` would import into the old title. Persisted evidence is
/// used only when the row is gone (lost) or the live lookup failed
/// transiently. The persisted target follows the same rule: a live row that
/// names a title supersedes it.
fn select_completed_import_evidence(
    inputs: CompletedImportEvidenceInputs<'_>,
) -> SelectedCompletedImportEvidence {
    let fresh_match = inputs
        .fresh_resolution
        .and_then(|resolution| match resolution {
            CompletedDownloadSubmissionResolution::Matched(matched) => Some(matched.as_ref()),
            _ => None,
        });

    let (release_evidence, source) = if let Some(evidence) = inputs.release_evidence_override {
        (evidence.clone(), CompletedImportEvidenceSource::Override)
    } else if let (Some(resolution), Some(_)) = (inputs.fresh_resolution, fresh_match) {
        (
            release_evidence_for_resolution(inputs.completed, resolution),
            CompletedImportEvidenceSource::FreshRow,
        )
    } else if let Some(persisted) = inputs.persisted_release_evidence {
        (persisted.clone(), CompletedImportEvidenceSource::Persisted)
    } else {
        (
            ReleaseEvidence::from_completed_observation(inputs.completed),
            CompletedImportEvidenceSource::FreshObservation,
        )
    };

    let requested_target_title_id = non_empty_title_id(inputs.requested_target_title_id);
    let target_title_id = match release_evidence.title_id() {
        Some(submission_title_id) => match (inputs.identity_policy, requested_target_title_id) {
            (_, None) => None,
            (CompletedImportIdentityPolicy::AllowUnresolved, Some(requested)) => {
                Some(requested.to_string())
            }
            (CompletedImportIdentityPolicy::RequireSubmission, Some(requested)) => {
                if requested != submission_title_id {
                    tracing::warn!(
                        client_id = %inputs.completed.client_id,
                        client_type = %inputs.completed.client_type,
                        download_client_item_id = %inputs.completed.download_client_item_id,
                        requested_title_id = requested,
                        submission_title_id,
                        "import: requested target title disagrees with the durable Scryer submission; importing into the submission title"
                    );
                }
                None
            }
        },
        None => requested_target_title_id
            .map(str::to_string)
            .or_else(|| {
                // A live titled row without Scryer origin (defensive: a titled
                // orphan seen before it round-trips through the store) still
                // names the operator's choice, which outranks a stale target.
                fresh_match
                    .and_then(|matched| non_empty_title_id(Some(&matched.submission.title_id)))
                    .map(str::to_string)
            })
            .or_else(|| non_empty_title_id(inputs.persisted_target_title_id).map(str::to_string))
            .or_else(|| {
                // Last resort, when both the submission row and the tracked
                // state are gone: `*scryer_title_id` is Scryer's own stamp,
                // written only at Scryer add time (NZBGet PP parameter) or by
                // `with_tracked_metadata`, and 0.18.12 honored it directly.
                // It never outranks a Scryer submission title (handled above)
                // or any of the earlier target sources.
                extract_parameter(&inputs.completed.parameters, SCRYER_TITLE_ID_PARAM)
                    .as_deref()
                    .and_then(|value| non_empty_title_id(Some(value)))
                    .map(str::to_string)
            }),
    };

    SelectedCompletedImportEvidence {
        release_evidence,
        target_title_id,
        source,
    }
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
enum StoredCompletedImportRequestPayload {
    Current(CompletedImportRequestPayload),
    Legacy(CompletedDownload),
}

/// One provenance resolution for an import attempt, however it was reached
/// (tracked auto-import, poller/manual import, retry of a failed record).
struct ImportProvenanceRequest<'a> {
    identity_policy: CompletedImportIdentityPolicy,
    /// The live queue item when the caller has one (tracked auto-import); it
    /// sharpens the submission lookup by download id.
    queue_item: Option<&'a DownloadQueueItem>,
    /// The download being imported, when it is known. Its own grab decides
    /// the title before anything the client reports does.
    canonical_download_id: Option<&'a scryer_domain::download_identity::DownloadId>,
    requested_target_title_id: Option<&'a str>,
    release_evidence_override: Option<&'a ReleaseEvidence>,
    /// What an earlier attempt persisted for this identity, if any.
    persisted: Option<PersistedImportAttempt<'a>>,
    /// Retry: a transient live-lookup failure falls back to the persisted
    /// evidence instead of failing the attempt.
    tolerate_lookup_failure: bool,
}

/// An earlier attempt's request, offered for replay.
#[derive(Clone, Copy)]
struct PersistedImportAttempt<'a> {
    payload: &'a CompletedImportRequestPayload,
    /// Whether the attempt is recorded under the download being imported. One
    /// that is not may belong to another grab of the same client job, so it is
    /// not replayed while the job's grabs name several titles.
    attributed: bool,
}

/// An import record that may belong to the download at hand.
struct DownloadImportRecord {
    record: ImportRecord,
    /// The record carries the download's own id. Records written before
    /// imports carried one do not.
    attributed: bool,
}

/// Drops the records that belong to another download. A client that names its
/// jobs by torrent hash runs a second grab of one torrent under the same job,
/// so imports found by the job can be another title's. Records without a
/// download id are kept, and all are when the download at hand has none.
async fn import_records_of_download(
    app: &AppUseCase,
    records: Vec<ImportRecord>,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
) -> AppResult<Vec<DownloadImportRecord>> {
    let canonical_ids = if canonical_download_id.is_none() || records.is_empty() {
        std::collections::HashMap::new()
    } else {
        let ids = records
            .iter()
            .map(|record| record.id.clone())
            .collect::<Vec<_>>();
        app.services
            .workflow
            .imports
            .canonical_download_ids_for_imports(&ids)
            .await?
    };
    Ok(records
        .into_iter()
        .filter_map(|record| {
            let recorded = canonical_ids.get(&record.id);
            (recorded.is_none() || recorded == canonical_download_id).then(|| {
                DownloadImportRecord {
                    attributed: recorded.is_some(),
                    record,
                }
            })
        })
        .collect())
}

struct ImportProvenance {
    /// The completed download with its Scryer-origin parameters made
    /// authoritative (from the live submission, or the replayed attempt).
    completed: CompletedDownload,
    /// The live submission lookup, ambiguity/missing-id already downgraded to
    /// an observation; `None` only when the lookup failed transiently and the
    /// persisted evidence carried the attempt.
    submission_resolution: Option<CompletedDownloadSubmissionResolution>,
    release_evidence: ReleaseEvidence,
    target_title_id: Option<String>,
}

/// The single resolve → downgrade → select → stamp sequence every import
/// entry point runs; keeping it in one place is what stops the tracked path,
/// the poller path, and the retry path from disagreeing about where a
/// download came from.
async fn resolve_import_provenance(
    app: &AppUseCase,
    mut completed: CompletedDownload,
    mut request: ImportProvenanceRequest<'_>,
) -> AppResult<ImportProvenance> {
    let submission_resolution = match resolve_completed_download_submission(
        app,
        &completed,
        request.queue_item,
        request.canonical_download_id,
    )
    .await
    {
        Ok(resolution) => {
            // Several titles were grabbed for this job and nothing says which
            // grab this is: an earlier attempt not known to be this
            // download's must not decide it.
            if matches!(
                resolution,
                CompletedDownloadSubmissionResolution::AmbiguousDownloadId { .. }
            ) {
                request.persisted = request.persisted.filter(|attempt| attempt.attributed);
            }
            Some(downgrade_unresolved_submission_identity(
                &completed, resolution,
            ))
        }
        Err(error) => {
            if !request.tolerate_lookup_failure || request.persisted.is_none() {
                return Err(error);
            }
            tracing::warn!(
                client_id = %completed.client_id,
                client_type = %completed.client_type,
                download_client_item_id = %completed.download_client_item_id,
                error = %error,
                "import: live submission lookup failed; continuing with the persisted release evidence"
            );
            None
        }
    };
    let SelectedCompletedImportEvidence {
        release_evidence,
        target_title_id,
        source: evidence_source,
    } = select_completed_import_evidence(CompletedImportEvidenceInputs {
        identity_policy: request.identity_policy,
        fresh_resolution: submission_resolution.as_ref(),
        release_evidence_override: request.release_evidence_override,
        persisted_release_evidence: request
            .persisted
            .map(|attempt| &attempt.payload.release_evidence),
        persisted_target_title_id: request
            .persisted
            .and_then(|attempt| attempt.payload.target_title_id.as_deref()),
        requested_target_title_id: request.requested_target_title_id,
        completed: &completed,
    });
    // The Scryer origin parameters follow the evidence: a live Scryer submission
    // stamps its own (authoritative, idempotent with what callers already
    // applied); evidence replayed from an earlier attempt because the row is
    // gone brings that attempt's parameters along.
    if let Some(CompletedDownloadSubmissionResolution::Matched(matched)) =
        submission_resolution.as_ref()
        && submission_has_scryer_origin(&matched.submission)
    {
        completed = stamp_scryer_submission_origin(&completed, &matched.submission);
    } else if let Some(PersistedImportAttempt { payload, .. }) = request.persisted
        && evidence_source == CompletedImportEvidenceSource::Persisted
        && matches!(release_evidence, ReleaseEvidence::ScryerSubmission { .. })
    {
        completed.parameters = payload.completed.parameters.clone();
    }
    Ok(ImportProvenance {
        completed,
        submission_resolution,
        release_evidence,
        target_title_id,
    })
}

/// A completion that cannot resolve a durable Scryer submission is an
/// observation, not another application's property. It remains eligible for
/// the normal import flow using canonical NZB evidence.
fn downgrade_unresolved_submission_identity(
    completed: &CompletedDownload,
    resolution: CompletedDownloadSubmissionResolution,
) -> CompletedDownloadSubmissionResolution {
    match resolution {
        CompletedDownloadSubmissionResolution::AmbiguousDownloadId {
            download_id,
            matches,
        } => {
            tracing::warn!(
                client_id = %completed.client_id,
                client_type = %completed.client_type,
                download_client_item_id = %completed.download_client_item_id,
                download_id,
                matches,
                "import: ambiguous submission identity; importing as a downloader observation"
            );
            CompletedDownloadSubmissionResolution::DownloaderObservation
        }
        CompletedDownloadSubmissionResolution::MissingDownloadId { identity } => {
            tracing::debug!(
                client_id = %completed.client_id,
                client_type = %completed.client_type,
                download_client_item_id = %completed.download_client_item_id,
                download_id = ?identity.download_id,
                "import: no durable submission for the download id; importing as a downloader observation"
            );
            CompletedDownloadSubmissionResolution::DownloaderObservation
        }
        resolution => resolution,
    }
}

enum CompletedImportProgress {
    Ready(Box<CompletedImportRequest>),
    Finished(Box<ImportResult>),
}

async fn prepare_completed_import_request(
    app: &AppUseCase,
    completed: &CompletedDownload,
    identity_policy: CompletedImportIdentityPolicy,
    target_title_id: Option<&str>,
    release_evidence_override: Option<&ReleaseEvidence>,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
) -> AppResult<CompletedImportProgress> {
    let mut completed = completed.clone();
    remap_completed_download_for_client(app, &mut completed).await;
    let started_at = Utc::now();
    let source_identity = completed_download_identity(&completed);
    let earlier_records = app
        .services
        .workflow
        .imports
        .list_imports_for_identities(std::slice::from_ref(&source_identity))
        .await?;
    let persisted_request = import_records_of_download(app, earlier_records, canonical_download_id)
        .await?
        .into_iter()
        .find_map(|DownloadImportRecord { record, attributed }| {
            scryer_codec::json::from_str::<StoredCompletedImportRequestPayload>(&record.payload_json)
                .ok()
                .and_then(|payload| match payload {
                    StoredCompletedImportRequestPayload::Current(payload) => {
                        Some((payload, attributed))
                    }
                    // A 0.18.12 payload carries no evidence to replay.
                    StoredCompletedImportRequestPayload::Legacy(_) => None,
                })
        });
    let ImportProvenance {
        completed,
        submission_resolution,
        release_evidence,
        target_title_id: resolved_target_title_id,
    } = resolve_import_provenance(
        app,
        completed,
        ImportProvenanceRequest {
            identity_policy,
            queue_item: None,
            canonical_download_id,
            requested_target_title_id: target_title_id,
            release_evidence_override,
            persisted: persisted_request
                .as_ref()
                .map(|(payload, attributed)| PersistedImportAttempt {
                    payload,
                    attributed: *attributed,
                }),
            tolerate_lookup_failure: false,
        },
    )
    .await?;
    let submission_resolution = submission_resolution
        .unwrap_or(CompletedDownloadSubmissionResolution::DownloaderObservation);

    // Queue the import request for tracking
    let import_type = {
        let facet_str = extract_parameter(&completed.parameters, "*scryer_facet");
        let is_episode = facet_str
            .as_deref()
            .and_then(|f| app.facet_registry.all().find(|h| h.facet_id() == f))
            .is_some_and(|h| h.has_episodes());
        if is_episode {
            ImportType::SeriesDownload
        } else {
            ImportType::MovieDownload
        }
    };
    let import_id = app
        .services
        .workflow
        .imports
        .queue_import_request_with_identity_for_download(
            source_identity,
            import_type.as_str().to_string(),
            scryer_codec::json::to_string(&CompletedImportRequestPayload {
                completed: completed.clone(),
                release_evidence: release_evidence.clone(),
                target_title_id: resolved_target_title_id.clone(),
            })
            .unwrap_or_default(),
            completed_download_import_identity_for_resolution(&completed, &submission_resolution),
            canonical_download_id,
        )
        .await?;

    Ok(CompletedImportProgress::Ready(Box::new(CompletedImportRequest {
        completed,
        release_evidence,
        target_title_id: resolved_target_title_id,
        import_id,
        started_at,
    })))
}

async fn validate_completed_import_source_and_mark_processing(
    app: &AppUseCase,
    request: CompletedImportRequest,
) -> AppResult<CompletedImportProgress> {
    // If the source directory no longer exists, the files were already moved
    // by a previous import (possibly under a different source_ref). Mark as
    // skipped so the poller never retries this entry.
    let source_ref = &request.completed.download_client_item_id;
    let source_path = std::path::Path::new(&request.completed.dest_dir);
    if Disk::process().follow(source_path).await.exists() == Some(false) {
        tracing::debug!(
            source_ref,
            dest_dir = %request.completed.dest_dir,
            "import: source directory no longer exists, no files to import"
        );
        let result = ImportResult {
            decision: ImportDecision::Skipped,
            skip_reason: Some(ImportSkipReason::NoVideoFiles),
            release_burned: false,
            release_refused: false,
            title_id: completed_import_request_title_id(&request),
            ..base_completed_import_result(
                &request.import_id,
                &request.completed,
                &request.release_evidence,
                request.started_at,
            )
        };
        let result_json = scryer_codec::json::to_string(&result).ok();
        let _ = app
            .update_import_status_and_notify(&request.import_id, ImportStatus::Skipped, result_json)
            .await;
        return Ok(CompletedImportProgress::Finished(Box::new(result)));
    }

    // Mark as processing
    app.update_import_status_and_notify(&request.import_id, ImportStatus::Processing, None)
        .await?;

    Ok(CompletedImportProgress::Ready(Box::new(request)))
}

async fn execute_completed_import(
    app: &AppUseCase,
    actor: &User,
    request: CompletedImportRequest,
    preparation_permit: Option<tokio::sync::OwnedSemaphorePermit>,
) -> AppResult<ImportResult> {
    let owner = crate::WorkOwner::of(actor);
    let trigger_source = if owner.is_scryer() {
        crate::JobTriggerSource::SystemInternal
    } else {
        crate::JobTriggerSource::Manual
    };
    let owner_user_id = owner.user_id().map(str::to_string);
    let start = job_run::ImportRunStart {
        job_key: crate::JobKey::DownloadImport,
        trigger_source,
        owner_user_id,
        title_id: completed_import_request_title_id(&request),
    };
    let import_id = request.import_id.clone();
    job_run::run_import_as_job(
        app,
        &import_id,
        start,
        execute_completed_import_work(app, actor, request, preparation_permit),
        job_run::ImportRunEnd::from_completed,
    )
    .await
}

async fn execute_completed_import_work(
    app: &AppUseCase,
    actor: &User,
    request: CompletedImportRequest,
    preparation_permit: Option<tokio::sync::OwnedSemaphorePermit>,
) -> AppResult<ImportResult> {
    // From here on, any error must update the import record to "failed" rather than
    // propagating via `?`. Otherwise the record stays "processing" indefinitely.
    match Box::pin(run_import(
        app,
        actor,
        &request.import_id,
        &request.completed,
        &request.release_evidence,
        request.target_title_id.as_deref(),
        request.started_at,
        None,
        preparation_permit,
        None,
    ))
    .await
    {
        Ok(result) => Ok(result),
        Err(error) => finalize_completed_import_error(app, &request, error).await,
    }
}

/// The title an import request is for, as far as it is known before the
/// import runs. A result that ends early records it, so import history, which
/// lists only records of titles the reader may see, can show the record.
fn completed_import_request_title_id(request: &CompletedImportRequest) -> Option<String> {
    request
        .release_evidence
        .title_id()
        .map(str::to_string)
        .or_else(|| request.target_title_id.clone())
}

async fn finalize_completed_import_error(
    app: &AppUseCase,
    request: &CompletedImportRequest,
    error: AppError,
) -> AppResult<ImportResult> {
    let requires_reconciliation = error.requires_manual_reconciliation();
    let cancelled = matches!(&error, AppError::Canceled(_));
    let skip_reason = completed_import_error_skip_reason(&error);
    let result = ImportResult {
        decision: if cancelled {
            ImportDecision::Skipped
        } else if matches!(&error, AppError::ArchiveExtractionFailed { .. }) {
            ImportDecision::Rejected
        } else {
            ImportDecision::Failed
        },
        skip_reason,
        error_message: Some(if cancelled {
            "Import was cancelled. Use Manual Import to resume it.".to_string()
        } else {
            error.to_string()
        }),
        reason_code: error.reason().map(str::to_string),
        source_fault: error.import_source_fault(),
        needs_reconciliation: requires_reconciliation,
        disc_copy_end: None,
        release_burned: false,
        release_refused: false,
        title_id: completed_import_request_title_id(request),
        ..base_completed_import_result(
            &request.import_id,
            &request.completed,
            &request.release_evidence,
            request.started_at,
        )
    };
    let result_json = scryer_codec::json::to_string(&result).ok();
    // Decide retryability BEFORE the status write: a `Failed` write emits an
    // `ImportRejected` domain event (history + notifications), which must not
    // fire for an attempt the tracked layer is about to re-run automatically.
    let status = if cancelled {
        ImportStatus::Skipped
    } else {
        completed_import_status_for_result(&result, ImportStatus::Failed)
    };
    let _ = app
        .update_import_status_and_notify(&request.import_id, status, result_json)
        .await;
    if requires_reconciliation {
        return Err(error);
    }
    Ok(result)
}

pub(crate) fn completed_import_error_skip_reason(error: &AppError) -> Option<ImportSkipReason> {
    if crate::archive_extractor::is_password_required_error(error) {
        Some(ImportSkipReason::PasswordRequired)
    } else if matches!(error, AppError::ArchiveExtractionPluginRequired { .. }) {
        Some(ImportSkipReason::ArchiveExtractionPluginRequired)
    } else if crate::archive_extractor::is_timeout_error(error) {
        Some(ImportSkipReason::ArchiveExtractionTimedOut)
    } else if error
        .validation_reason()
        .and_then(crate::ArchiveExtractionReason::parse)
        .is_some_and(archive_extraction_waits_for_operator)
    {
        Some(ImportSkipReason::ArchiveExtractionBlocked)
    } else if error
        .validation_reason()
        .is_some_and(title_folder_refusal_needs_operator)
        // A title folder still a link takes nothing until a library scan or
        // refresh converts it into a real folder.
        || error.reason() == Some(crate::disk::reason::DISK_LINK_NOT_FOLLOWED)
    {
        Some(ImportSkipReason::TitleFolderConflict)
    } else {
        None
    }
}

/// Extraction refusals that stand until an operator retries the import: the
/// archives failed every attempt, the workspace path is held by something
/// else, or the extraction was blocked before its cause was recorded.
fn archive_extraction_waits_for_operator(reason: crate::ArchiveExtractionReason) -> bool {
    use crate::ArchiveExtractionReason as Reason;
    match reason {
        Reason::Blocked | Reason::WorkspaceOccupied | Reason::Held => true,
        Reason::InProgress | Reason::Interrupted | Reason::Failed | Reason::PasswordRequired | Reason::TimedOut | Reason::Waiting => false,
    }
}

/// Folder refusals that stay true until the operator changes a title's folder
/// or ownership. Retrying them only repeats the refusal, so the import waits
/// for the operator instead. A folder that cannot be read or compared right
/// now, or that changed mid-check, may clear by itself and keeps retrying.
fn title_folder_refusal_needs_operator(reason: &str) -> bool {
    [
        crate::error_reasons::folder_ownership::FolderOwnershipReason::TitleFolderInvalid.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::TitleFolderPathRequired.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::PathOutsideLibraryRoot.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderNotTitleBoundary.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderOverlapsFolderOwnedTitle.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderAlreadyOwnedTitle.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::TitleAlreadyOwnsAnotherFolder.code(),
        crate::error_reasons::folder_ownership::FolderOwnershipReason::CannotClaimLibraryRootTitleFolder.code(),
    ]
    .contains(&reason)
}

#[cfg(all(test, unit_test_group = "2"))]
mod poller_tests {
    use super::*;

    /// A destination folder that changed while the file was placed is an
    /// execution failure: the import keeps its code and is retried.
    #[test]
    fn a_destination_folder_that_changed_during_placement_is_retried() {
        let changed = AppError::RepositoryFailed {
            message: "the destination folder changed".into(),
            reason: crate::ImportReason::DestinationParentChanged.code(),
        };
        assert_eq!(completed_import_error_skip_reason(&changed), None);
        let result = ImportResult {
            decision: ImportDecision::Failed,
            skip_reason: completed_import_error_skip_reason(&changed),
            reason_code: changed.reason().map(str::to_string),
            import_id: "import-1".into(),
            title_id: None,
            source_system: None,
            source_ref: None,
            source_title: None,
            source_path: "/downloads/Sample.Show.S01E01.mkv".into(),
            dest_path: None,
            quality: None,
            episode_ids: Vec::new(),
            file_size_bytes: None,
            link_type: None,
            error_message: Some(changed.to_string()),
            declared_extent: None,
            source_fault: None,
            needs_reconciliation: changed.requires_manual_reconciliation(),
            disc_copy_end: None,
            source_cleanup_failed: false,
            release_burned: false,
            release_refused: false,
            started_at: Utc::now(),
            completed_at: Utc::now(),
            upgrade: false,
            upgrade_previous_path: None,
        };
        assert!(crate::import_workflow::completed_import_result_is_retryable(&result));
    }

    #[test]
    fn only_a_folder_refusal_the_operator_must_resolve_stops_retrying() {
        let owned = AppError::validation_refused(
            crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderAlreadyOwnedTitle,
            "folder is already owned by another title",
        );
        assert_eq!(
            completed_import_error_skip_reason(&owned),
            Some(ImportSkipReason::TitleFolderConflict)
        );
        let unreadable = AppError::validation_refused(
            crate::error_reasons::folder_ownership::FolderOwnershipReason::CannotInspectTitleFolder,
            "cannot inspect title folder",
        );
        assert_eq!(completed_import_error_skip_reason(&unreadable), None);
        let linked = AppError::RepositoryFailed {
            message: "the title folder is a link".into(),
            reason: crate::disk::reason::DISK_LINK_NOT_FOLLOWED,
        };
        assert_eq!(
            completed_import_error_skip_reason(&linked),
            Some(ImportSkipReason::TitleFolderConflict)
        );
    }

    #[test]
    fn missing_archive_extractor_is_not_an_automatic_retry() {
        let error = AppError::archive_extraction_plugin_required(None);

        assert_eq!(
            completed_import_error_skip_reason(&error),
            Some(ImportSkipReason::ArchiveExtractionPluginRequired)
        );
    }
}
