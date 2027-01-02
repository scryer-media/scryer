/// Reevaluate a failed or skipped import without bypassing current policy.
pub async fn retry_failed_import(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    password: Option<&str>,
) -> AppResult<ImportResult> {
    let record = app
        .services
        .workflow
        .imports
        .get_import_by_id(import_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::ImportReason::ResourceNotFound,
                format!("import {import_id}"),
            )
        })?;

    if !matches!(record.status, ImportStatus::Failed | ImportStatus::Skipped) {
        return Err(AppError::validation_refused(
            crate::ImportReason::StatusOnlyFailedSkippedImportsRetried,
            format!(
                "import {} has status '{}', only failed or skipped imports can be retried",
                import_id,
                record.status.as_str()
            ),
        ));
    }

    let payload: StoredCompletedImportRequestPayload = scryer_codec::json::from_str(&record.payload_json)
        .map_err(|e| {
        AppError::Repository(format!("failed to deserialize import payload: {e}"))
    })?;
    let (mut completed, persisted) = match payload {
        StoredCompletedImportRequestPayload::Current(payload) => {
            (payload.completed.clone(), Some(payload))
        }
        StoredCompletedImportRequestPayload::Legacy(completed) => (completed, None),
    };
    remap_completed_download_for_client(app, &mut completed).await;

    let download_id = validate_import_retry_source(app, &record, &completed).await?;

    // A live submission row is authoritative over what the failed attempt
    // persisted (an operator may have reassigned the download since). Lookup
    // failures must not silently restore an obsolete assignment.
    let ImportProvenance {
        completed,
        release_evidence,
        target_title_id,
        ..
    } = resolve_import_provenance(
        app,
        completed,
        ImportProvenanceRequest {
            identity_policy: CompletedImportIdentityPolicy::RequireSubmission,
            queue_item: None,
            canonical_download_id: Some(&download_id),
            requested_target_title_id: None,
            release_evidence_override: None,
            // The record's own payload, checked against this download above.
            persisted: persisted.as_ref().map(|payload| PersistedImportAttempt {
                payload,
                attributed: true,
            }),
            tolerate_lookup_failure: false,
        },
    )
    .await?;

    let authorization_title_id = release_evidence
        .title_id()
        .map(str::to_string)
        .or_else(|| target_title_id.clone())
        .or_else(|| {
            extract_parameter(&completed.parameters, "*scryer_title_id")
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        });
    if let Some(title_id) = authorization_title_id {
        let title = app
            .services
            .catalog
            .titles
            .get_by_id(&title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        app.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
    } else if app
        .authorized_library_ids(
            actor,
            None,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?
        .is_empty()
    {
        return Err(AppError::unauthorized_reason(
            crate::ImportReason::LibraryAccessDenied,
            "You do not have access to this library".to_string(),
        ));
    }

    let source_permit = app
        .runtime
        .imports
        .execution_coordinator
        .try_acquire_source(&completed)
        .await
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::ImportReason::DownloadAlreadyBeingImported,
                "this download is already being imported",
            )
        })?;
    let current = app
        .services
        .workflow
        .imports
        .get_import_by_id(import_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::ImportReason::ResourceNotFound,
                format!("import {import_id}"),
            )
        })?;
    if current.updated_at != record.updated_at
        || !matches!(current.status, ImportStatus::Failed | ImportStatus::Skipped)
    {
        return Err(AppError::validation_refused(
            crate::ImportReason::ChangedWhileRetryRequested,
            "the import changed while retry was requested; refresh its history",
        ));
    }
    if Disk::process().follow(&completed.dest_dir).await.exists() != Some(true) {
        return Err(AppError::validation_refused(
            crate::ImportReason::SourceUnavailable,
            "the import source is no longer available; restore the download or correct its path before retrying",
        ));
    }

    let previous_password_failure = current
        .result_json
        .as_deref()
        .and_then(|json| scryer_codec::json::from_str::<ImportResult>(json).ok())
        .is_some_and(|result| result.skip_reason == Some(ImportSkipReason::PasswordRequired));
    if password.is_some_and(str::is_empty) || (previous_password_failure && password.is_none()) {
        return Err(AppError::ArchivePasswordRequired {
            message: "Enter a new archive password before retrying this import".into(),
        });
    }
    if let Some(password) = password {
        let repository = &app.services.workflow.download_submissions;
        let previous = repository.password_candidates(&download_id).await?;
        let mut candidates = crate::DownloadPasswordCandidates::default();
        candidates.push(password);
        candidates.extend(previous.iter().map(String::as_str));
        // Commit the replacement before scheduling work, without adding it to plugin settings.
        repository
            .set_password_candidates(&download_id, &candidates)
            .await?;
    }
    // An operator retry gives the download's archive extraction its attempts
    // back, and a password it was waiting for lets it run again.
    if let Some(key) =
        crate::import::archive_extraction::DownloadExtractionKey::for_completed(&completed)
    {
        crate::import::archive_extraction::reset_download_extraction(app, &key).await;
    } else {
        crate::import::archive_extraction::reset_keyless_reextraction(app, &completed);
    }

    // Finish reconciliation even if the requesting browser disconnects.
    let app = app.clone();
    let actor = actor.clone();
    let import_id = import_id.to_string();
    let password = password.map(str::to_string);
    tokio::spawn(async move {
        let _source_permit = source_permit;
        let tracked_id = crate::tracked_downloads::tracked_download_id(
            Some(&completed.client_id),
            &completed.client_type,
            &completed.download_client_item_id,
        );
        let handle = app.runtime.acquisition.tracked_download_handle.clone();
        let mut tracked = if let Some(handle) = handle.as_ref() {
            handle
                .begin_history_retry(tracked_id.clone(), download_id)
                .await?
        } else {
            None
        };
        let mut finished = None;
        let outcome = async {
            if tracked.is_none() {
                tracked = retry_tracked_snapshot(&app, &import_id, &completed).await?;
            }
            let claim = crate::ImportRetryClaim {
                download_id,
                import_id: import_id.clone(),
                attempt_id: Id::new().0,
                started_at: Utc::now(),
                source: completed_download_identity(&completed),
                previous_result_json: record.result_json.clone(),
            };
            let mut recovery_source = completed.clone();
            // Recovery uses resolved evidence; client parameters can contain archive passwords.
            recovery_source.parameters.clear();
            let recovery_payload = scryer_codec::json::to_string(&CompletedImportRequestPayload {
                completed: recovery_source,
                release_evidence: release_evidence.clone(),
                target_title_id: target_title_id.clone(),
            })
            .map_err(|e| AppError::Repository(format!("could not record retry context: {e}")))?;
            if !app
                .services
                .workflow
                .imports
                .claim_import_retry(
                    &claim,
                    DateTime::parse_from_rfc3339(&record.updated_at)
                        .map_err(|e| {
                            AppError::Repository(format!("invalid import timestamp: {e}"))
                        })?
                        .with_timezone(&Utc),
                    &recovery_payload,
                )
                .await?
                .is_claimed()
            {
                return Err(AppError::validation_refused(
                    crate::ImportReason::DownloadBusyImportChanged,
                    "the download is busy or the import changed; refresh and retry",
                ));
            }
            if let Some(handle) = handle.as_ref() {
                handle
                    .publish_history_retry(tracked_id.clone(), download_id)
                    .await?;
            }
            let (result, refusal) = execute_history_retry(
                &app,
                &actor,
                &import_id,
                &completed,
                &release_evidence,
                target_title_id.as_deref(),
                password.as_deref(),
            )
            .await?;
            let td = tracked.as_mut().ok_or_else(|| {
                AppError::Repository("retry download snapshot unavailable".into())
            })?;
            reconcile_claimed_history_retry(
                &app,
                td,
                &completed,
                &release_evidence,
                &result,
                &claim,
            )
            .await?;
            finished = tracked.take().map(Box::new);
            match refusal {
                Some(refusal) => Err(refusal),
                None => Ok(result),
            }
        }
        .await;
        // An execution or reconciliation failure leaves the durable claim for recovery.
        if let Some(handle) = handle {
            handle
                .finish_history_retry(tracked_id, download_id, finished)
                .await?;
        }
        outcome
    })
    .await
    .map_err(|error| AppError::Repository(format!("import retry task failed: {error}")))?
}

async fn execute_history_retry(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    target_title_id: Option<&str>,
    password: Option<&str>,
) -> AppResult<(ImportResult, Option<AppError>)> {
    // The repository claim already persisted Processing and retained the previous result.
    app.refresh_import_record_queue_snapshot(import_id).await;
    let started_at = Utc::now();
    match run_import(
        app,
        actor,
        import_id,
        completed,
        release_evidence,
        target_title_id,
        started_at,
        password,
        None,
        // A titleless retry is admitted before its title is known; the
        // resolved title's library must also allow this actor to resolve.
        Some(actor),
    )
    .await
    {
        Ok(result) => Ok((result, None)),
        Err(error) => {
            // A refusal is recorded like any failed attempt so the claim is
            // reconciled, then surfaced to the requester instead of a result.
            let refusal = match &error {
                error @ (AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
                    Some(error.clone())
                }
                _ => None,
            };
            let skip_reason = completed_import_error_skip_reason(&error);
            let result = ImportResult {
                decision: ImportDecision::Failed,
                skip_reason,
                source_fault: error.import_source_fault(),
                error_message: Some(error.to_string()),
                reason_code: error.reason().map(str::to_string),
                // A failure the operator must settle, such as a source cleanup
                // that found the library file is the source's own entry, is
                // never taken for an import however much this attempt placed.
                needs_reconciliation: error.requires_manual_reconciliation(),
                disc_copy_end: None,
                release_burned: false,
                release_refused: false,
                title_id: release_evidence
                    .title_id()
                    .map(str::to_string)
                    .or_else(|| target_title_id.map(str::to_string)),
                ..base_completed_import_result(import_id, completed, release_evidence, started_at)
            };
            let result_json = scryer_codec::json::to_string(&result).ok();
            app.update_import_status_and_notify(import_id, ImportStatus::Failed, result_json)
                .await?;
            Ok((result, refusal))
        }
    }
}
async fn retry_tracked_snapshot(
    app: &AppUseCase,
    import_id: &str,
    completed: &CompletedDownload,
) -> AppResult<Option<crate::tracked_downloads::TrackedDownload>> {
    let Some(download_id) = app
        .services
        .workflow
        .imports
        .canonical_download_id_for_import(import_id)
        .await?
    else {
        return Ok(None);
    };
    let id = crate::tracked_downloads::tracked_download_id(
        Some(&completed.client_id),
        &completed.client_type,
        &completed.download_client_item_id,
    );
    let item = scryer_domain::DownloadQueueItem {
        post_processing_stage: None,
        client_job_protocol: None,
        downloaded_bytes: None,
        supports_pause: true,
        supports_resume: true,
        id: id.clone(),
        title_id: None,
        episode_id: None,
        title_name: completed.name.clone(),
        facet: None,
        category: completed.category.clone(),
        client_id: completed.client_id.clone(),
        client_name: completed.client_id.clone(),
        client_type: completed.client_type.clone(),
        state: scryer_domain::DownloadQueueState::Completed,
        progress_percent: 100,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: None,
        remaining_seconds: None,
        queued_at: None,
        last_updated_at: None,
        attention_required: false,
        attention_reason_code: None,
        attention_reason: None,
        download_client_item_id: completed.download_client_item_id.clone(),
        download_id: completed.download_id.clone(),
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        is_scryer_origin: false,
        source_provider: None,
        tracked_state: None,
        tracked_status: None,
        tracked_status_messages: Vec::new(),
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    };
    Ok(Some(
        crate::tracked_downloads::TrackedDownloadService::build_new_tracked_download(
            app,
            download_id,
            id,
            item,
        )
        .await,
    ))
}

async fn compute_history_retry_state(
    app: &AppUseCase,
    td: &mut crate::tracked_downloads::TrackedDownload,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    result: &ImportResult,
) -> AppResult<()> {
    let source = completed_download_identity(completed);
    let artifacts = app
        .services
        .workflow
        .import_artifacts
        .list_by_source_identity_for_download(td.canonical_download_id(), &source)
        .await?;
    let count = artifacts
        .iter()
        .filter(|artifact| {
            artifact.import_id.as_deref() == Some(result.import_id.as_str())
                && artifact.result == "imported"
        })
        .count();
    td.reset_for_import_retry();
    td.import_attempted = true;
    td.completed_source = Some(completed.clone());
    td.title_id = result.title_id.clone().or_else(|| td.title_id.clone());
    if let Some(title_id) = td.title_id.as_deref()
        && let Some(title) = app.services.catalog.titles.get_by_id(title_id).await?
    {
        td.facet = crate::RecordedFacet::from(&title.facet);
    }
    // Blocked the way the automatic import blocks the same refusal.
    if result.needs_reconciliation {
        td.clear_import_execution_retry();
        td.state = TrackedDownloadState::ImportBlocked;
        td.status = scryer_domain::TrackedDownloadStatus::Error;
        let message = result
            .error_message
            .clone()
            .unwrap_or_else(|| "Import needs manual reconciliation".into());
        td.client_item.attention_reason = Some(message.clone());
        td.client_item.attention_reason_code = result.reason_code.clone();
        td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from(
            message,
        )];
        return Ok(());
    }
    // Placed and cataloged, with the removal of its sources unfinished: never
    // a success, since nothing has settled whether the download's file is the
    // library file and an imported download may be removed with its data. It
    // waits as the retry the automatic import schedules for the same result,
    // and that pass settles it.
    if result.source_cleanup_failed {
        crate::completed_download_handler::apply_import_result_with_completed(
            app,
            td,
            result.clone(),
            count,
            Some(completed),
            Some(release_evidence),
        )
        .await;
        return Ok(());
    }
    let success = result.decision == ImportDecision::Imported
        || (result.decision == ImportDecision::Skipped
            && result.skip_reason == Some(ImportSkipReason::AlreadyImported))
        || ((result.skip_reason == Some(ImportSkipReason::NoVideoFiles)
            // An execution failure, including a folder refusal, can still
            // follow an earlier pass that already placed every file.
            || (result.decision == ImportDecision::Failed
                && matches!(
                    result.skip_reason,
                    None | Some(ImportSkipReason::TitleFolderConflict)
                )))
            && artifacts.iter().any(|artifact| {
                matches!(artifact.result.as_str(), "imported" | "already_present")
            }));
    let ignored = result.decision == ImportDecision::Skipped && result.skip_reason.is_none();
    let verified = if success {
        crate::completed_download_handler::verify_retry_import_with_release_evidence(
            app,
            td,
            count,
            completed,
            release_evidence,
        )
        .await?
    } else if ignored {
        crate::completed_download_handler::verify_skipped_import_with_release_evidence(
            app,
            td,
            count,
            Some(completed),
            Some(release_evidence),
        )
        .await?
    } else {
        false
    };
    if verified {
        td.state = TrackedDownloadState::Imported;
        td.status = scryer_domain::TrackedDownloadStatus::Ok;
        td.status_messages.clear();
    } else if result.decision == ImportDecision::Rejected && result.release_burned {
        // Preserve the existing disposition for independently sufficient rejections.
        crate::completed_download_handler::apply_import_result_with_completed(
            app,
            td,
            result.clone(),
            count,
            Some(completed),
            Some(release_evidence),
        )
        .await;
    } else {
        td.state = TrackedDownloadState::ImportBlocked;
        td.status = scryer_domain::TrackedDownloadStatus::Warning;
        td.status_messages = vec![
            crate::tracked_downloads::TrackedStatusMessage::of_source_fault(
                result.source_fault,
                result.error_message.clone().unwrap_or_else(|| {
                    if success {
                        "Import is incomplete; review the retained files and retry import".into()
                    } else {
                        "Import could not complete; review the source and retry import".into()
                    }
                }),
            ),
        ];
    }
    Ok(())
}

#[cfg(test)]
pub(crate) async fn reconcile_history_retry_result(
    app: &AppUseCase,
    td: &mut crate::tracked_downloads::TrackedDownload,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    result: &ImportResult,
) -> AppResult<()> {
    compute_history_retry_state(app, td, completed, release_evidence, result).await?;
    let reason = if td.state == scryer_domain::TrackedDownloadState::ImportBlocked {
        Some(crate::tracked_downloads::ImportBlockedReason::after_import(td).as_str())
    } else if td.burned_by_import_gate {
        Some(crate::tracked_downloads::TrackedFailureReason::ImportGateRejected.code())
    } else {
        None
    };
    if !crate::tracked_downloads::persist_tracked_download_state_marker(
        app,
        td,
        td.state,
        reason,
        td.status_messages
            .first()
            .map(|message| message.text.as_str()),
    )
    .await
    {
        return Err(AppError::Repository(
            "could not persist the retried download state".into(),
        ));
    }
    Ok(())
}

/// Identifies why a failed download reached terminal cleanup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TerminalFailureOrigin {
    ClientFailure,
    ImportGate,
    ManualBlocklist,
    /// The stall clock failed a torrent that never finished downloading. It
    /// has nothing to seed, so its partial data goes with the entry unless its
    /// profile never removes or the client reports it as private.
    StalledUnfinished,
    /// The stall clock failed a torrent that has all of its data by now. It is
    /// removed on the terms of a failure in the client: the client's verdict
    /// and the seeding gate both have to release it.
    StalledFinished,
}

/// Whether a terminal download is a torrent whose import Scryer refused.
///
/// Such a torrent ends the way an imported one does, whatever the client's
/// "Remove failed" setting says: it seeds until its goal is met, then the
/// client is asked to remove it (or stop it, or hand it off, as the profile
/// says). With no goal it is removed at once. A download that failed in the
/// client, a warning that outlasted its timeout, and every Usenet download
/// keep following "Remove failed". So does a torrent that stalled: no import
/// refused it.
pub(crate) fn rejected_torrent_goes_to_seeding_gate(
    app: &AppUseCase,
    tracked: &crate::tracked_downloads::TrackedDownload,
    state: TrackedDownloadState,
) -> bool {
    state == TrackedDownloadState::Failed
        && tracked.burned_by_import_gate
        && !tracked.manual_failure_cleanup
        && !tracked.status_messages.iter().any(|message| {
            message.kind == crate::tracked_downloads::TrackedStatusMessageKind::WarningTimeout
        })
        && crate::seeding_gate::download_job_is_torrent(
            app,
            &tracked.client_type,
            tracked.job_protocol,
        )
}

pub(crate) async fn should_remove_terminal_download(
    app: &AppUseCase,
    client_id: &str,
    client_type: &str,
    library_id: Option<&str>,
    facet: Option<&MediaFacet>,
    state: TrackedDownloadState,
    cache: Option<&TerminalCleanupTickCache>,
) -> bool {
    let client_id = client_id.trim();
    let routing_key = if client_id.is_empty() {
        client_type
    } else {
        client_id
    };

    match state {
        TrackedDownloadState::Imported | TrackedDownloadState::ImportedSeeding => match facet {
            Some(facet) => {
                should_remove_completed_download_cached(app, library_id, facet, routing_key, cache)
                    .await
            }
            None => false,
        },
        TrackedDownloadState::Failed => match facet {
            Some(facet) => {
                app.should_remove_failed_download(library_id, facet, routing_key)
                    .await
            }
            None => false,
        },
        // Ignoring a download only stops Scryer tracking it: its client entry
        // and its data stay exactly as the client has them.
        _ => false,
    }
}

/// What the imports of a download's client job say about its sources, for a
/// cleanup without a claim of its own. `None` when an import holds them, or
/// when that could not be read, so nothing is removed or changed.
async fn unclaimed_cleanup_sources(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
) -> Option<crate::DownloadImportSources> {
    let locator =
        crate::ClientJobLocator::new(Some(client_id), client_type, download_client_item_id);
    let read = app
        .services
        .workflow
        .imports
        .download_import_sources(canonical_download_id, &locator)
        .await;
    match read {
        Ok(sources) if sources.held => None,
        Ok(sources) => Some(sources),
        Err(error) => {
            tracing::warn!(download_id = ?canonical_download_id, client_type, download_client_item_id, error = %error,
                "could not tell whether the download's sources are still held; cleanup deferred until they read");
            None
        }
    }
}

/// Remove a terminal download's entry from its client, subject to the
/// seeding-aware gate.
///
/// Removing a torrent's entry stops it seeding even with `remove_data: false`,
/// so for torrent-protocol items an `Imported` state is no longer sufficient
/// on its own — the gate has to agree that the seeding obligation is
/// discharged. Automatic failed-torrent cleanup also honors frozen profile
/// obligations and requires the client's removal verdict, except for a torrent
/// that stalled before it finished, which has neither. An ignored download
/// is never removed; blocklisting remains independent.
///
/// Once a removal is agreed, the payload goes with the entry (`remove_data`,
/// Sonarr's `deleteData: true`) the same way for completed and failed
/// downloads; see the call site for which states qualify.
#[expect(
    clippy::too_many_arguments,
    reason = "terminal cleanup carries client identity, routing scope, state, and the seeding gate's view of the client entry"
)]
async fn reconcile_terminal_download_cleanup(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    // What the job's grab record says it is; decides only on a client that
    // carries both usenet and torrent jobs.
    job_protocol: crate::seeding_gate::DownloadJobProtocol,
    library_id: Option<&str>,
    facet: Option<&MediaFacet>,
    state: TrackedDownloadState,
    failure_origin: TerminalFailureOrigin,
    precomputed_should_remove: Option<bool>,
    present_in_client: bool,
    // The freshest seeding observation the caller holds, or `None` to have the
    // gate look one up from the published tracked-download snapshot.
    observation: Option<crate::seeding_gate::TorrentSeedingObservation>,
    // The reconcile tick's shared reads, or `None` for callers outside a tick
    // (manual import), which take the per-row path.
    cache: Option<&TerminalCleanupTickCache>,
    record: Option<&crate::DownloadCleanupRecord>,
    // An import of the download found its file is the library file, so the
    // entry may go but never its data. The hold read below adds to it.
    library_holds_payload: bool,
    // Download files an import left on library files without telling
    // whether each is the library file itself. The hold read below adds to
    // them; they are settled before any data is removed.
    library_file_unsettled: &[crate::UnsettledLibraryFile],
) -> TerminalDownloadCleanup {
    let client_id = client_id.trim();
    let manual_cleanup = state == TrackedDownloadState::Failed
        && failure_origin == TerminalFailureOrigin::ManualBlocklist;
    if manual_cleanup
        && client_type
            .trim()
            .eq_ignore_ascii_case(crate::seeding_gate::TORRENT_BLACKHOLE_CLIENT_TYPE)
    {
        return TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::NotConfigured);
    }
    let should_remove = match precomputed_should_remove {
        _ if manual_cleanup => true,
        Some(should_remove) => should_remove,
        None => {
            should_remove_terminal_download(
                app,
                client_id,
                client_type,
                library_id,
                facet,
                state,
                cache,
            )
            .await
        }
    };

    if !should_remove {
        return TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::NotConfigured);
    }

    // Carried past the gate for the seeding history events: the gate consumes
    // the observation, and the release event has to report the ratio and seed
    // time the decision was actually taken on.
    let observed_ratio = observation
        .as_ref()
        .and_then(|observation| observation.seed_ratio);
    let observed_seed_time_seconds = observation
        .as_ref()
        .and_then(|observation| observation.seed_time_seconds);
    // The client's own removal verdict, post-trust-floor — the same value the
    // gate reads. Client-reported failures require this verdict in addition
    // to satisfying the persisted profile.
    let observed_can_remove = observation
        .as_ref()
        .and_then(|observation| observation.can_remove);
    let report = |reason: crate::seeding_gate::SeedingGateReason,
                  action: Option<SeedingReleaseAction>| SeedingGateReport {
        reason,
        action,
        seed_ratio: observed_ratio,
        seed_time_seconds: observed_seed_time_seconds,
    };

    let is_torrent = crate::seeding_gate::download_job_is_torrent(app, client_type, job_protocol);
    let is_blackhole = client_type
        .trim()
        .eq_ignore_ascii_case(crate::seeding_gate::TORRENT_BLACKHOLE_CLIENT_TYPE);
    if state == TrackedDownloadState::Failed
        && is_torrent
        && observed_can_remove != Some(true)
    {
        match failure_origin {
            TerminalFailureOrigin::ClientFailure => {
                return TerminalDownloadCleanup::bare(
                    TerminalDownloadCleanupOutcome::RetryableFailure,
                );
            }
            // Its data is complete, so it waits like any other finished
            // torrent the client has not released. A blackhole never gives a
            // verdict; the gate below keeps its entry for good.
            TerminalFailureOrigin::StalledFinished if !is_blackhole => {
                return TerminalDownloadCleanup::gated(
                    TerminalDownloadCleanupOutcome::HeldForSeeding,
                    report(
                        if observed_can_remove == Some(false) {
                            crate::seeding_gate::SeedingGateReason::ClientLimitUnmet
                        } else {
                            crate::seeding_gate::SeedingGateReason::ClientVerdictUnknown
                        },
                        None,
                    ),
                );
            }
            TerminalFailureOrigin::StalledFinished
            | TerminalFailureOrigin::StalledUnfinished
            | TerminalFailureOrigin::ImportGate
            | TerminalFailureOrigin::ManualBlocklist => {}
        }
    }
    let stalled_unfinished = state == TrackedDownloadState::Failed
        && failure_origin == TerminalFailureOrigin::StalledUnfinished;
    let mut seeding_report = None;
    if !manual_cleanup
        && (state.counts_as_imported() || (state == TrackedDownloadState::Failed && is_torrent))
    {
        let key = crate::seeding_gate::SeedGoalLookupKey {
            canonical_download_id: canonical_download_id.cloned(),
            client_id: client_id.to_string(),
            client_type: client_type.trim().to_string(),
            client_item_id: download_client_item_id.trim().to_string(),
            info_hash: crate::normalize_torrent_info_hash(Some(download_client_item_id)),
            // Already resolved by the caller, the client's report included.
            job_protocol,
            client_reported_protocol: None,
        };
        let goal_batch = cache.map(TerminalCleanupTickCache::goal_batch);
        let decision = if stalled_unfinished {
            crate::seeding_gate::evaluate_unfinished_torrent_with(
                app,
                &key,
                present_in_client,
                observation,
                goal_batch,
            )
            .await
        } else {
            crate::seeding_gate::evaluate_seeding_gate_with(
                app,
                &key,
                present_in_client,
                observation,
                goal_batch,
            )
            .await
        };
        match decision.outcome {
            crate::seeding_gate::SeedingGateOutcome::NotApplicable => {}
            crate::seeding_gate::SeedingGateOutcome::Vanished => {
                return TerminalDownloadCleanup::gated(
                    TerminalDownloadCleanupOutcome::AlreadyGone,
                    report(decision.reason, Some(SeedingReleaseAction::Vanished)),
                );
            }
            crate::seeding_gate::SeedingGateOutcome::HandedOff => {
                tracing::info!(
                    client_id,
                    client_type,
                    download_client_item_id,
                    state = state.as_str(),
                    reason = decision.reason.code(),
                    "post-import handoff: leaving the client entry untouched and no longer managing this torrent"
                );
                return TerminalDownloadCleanup::gated(
                    TerminalDownloadCleanupOutcome::HandedOff,
                    report(decision.reason, Some(SeedingReleaseAction::HandedOff)),
                );
            }
            crate::seeding_gate::SeedingGateOutcome::UnfinishedKept => {
                tracing::info!(
                    client_id,
                    client_type,
                    download_client_item_id,
                    reason = decision.reason.code(),
                    "stalled torrent never finished; its entry and data stay in the client"
                );
                return TerminalDownloadCleanup::gated(
                    TerminalDownloadCleanupOutcome::StalledEntryKept,
                    report(decision.reason, Some(SeedingReleaseAction::Kept)),
                );
            }
            // No seeding goal will release an unfinished torrent: the inputs
            // could not be read, and the next attempt reads them again.
            crate::seeding_gate::SeedingGateOutcome::Hold if stalled_unfinished => {
                return TerminalDownloadCleanup::gated(
                    TerminalDownloadCleanupOutcome::RetryableFailure,
                    report(decision.reason, None),
                );
            }
            crate::seeding_gate::SeedingGateOutcome::Hold => {
                tracing::debug!(
                    client_id,
                    client_type,
                    download_client_item_id,
                    state = state.as_str(),
                    reason = decision.reason.code(),
                    "seeding gate is holding a torrent entry after import"
                );
                return TerminalDownloadCleanup::gated(
                    TerminalDownloadCleanupOutcome::HeldForSeeding,
                    report(decision.reason, None),
                );
            }
            crate::seeding_gate::SeedingGateOutcome::Released { action } => match action {
                scryer_domain::SeedGoalMetAction::RemoveEntry => {
                    seeding_report =
                        Some(report(decision.reason, Some(SeedingReleaseAction::Removed)));
                }
                scryer_domain::SeedGoalMetAction::StopSeeding => {
                    // Stopping changes the client's entry, so a download whose
                    // sources an import holds is left seeding as it is.
                    if record.is_none()
                        && unclaimed_cleanup_sources(
                            app,
                            canonical_download_id,
                            client_id,
                            client_type,
                            download_client_item_id,
                        )
                        .await
                        .is_none()
                    {
                        return TerminalDownloadCleanup::gated(
                            TerminalDownloadCleanupOutcome::RetryableFailure,
                            report(decision.reason, None),
                        );
                    }
                    let stopped = stop_seeding_for_terminal_download(
                        app,
                        client_id,
                        client_type,
                        download_client_item_id,
                        decision.reason,
                    )
                    .await;
                    return TerminalDownloadCleanup::gated(
                        if stopped.is_some() {
                            TerminalDownloadCleanupOutcome::SeedingEntryKept
                        } else {
                            TerminalDownloadCleanupOutcome::RetryableFailure
                        },
                        report(decision.reason, stopped),
                    );
                }
                scryer_domain::SeedGoalMetAction::Keep => {
                    tracing::info!(
                        client_id,
                        client_type,
                        download_client_item_id,
                        reason = decision.reason.code(),
                        "seeding goal met; keeping the client entry per profile policy"
                    );
                    return TerminalDownloadCleanup::gated(
                        TerminalDownloadCleanupOutcome::SeedingEntryKept,
                        report(decision.reason, Some(SeedingReleaseAction::Kept)),
                    );
                }
            },
        }
    }

    let is_history = matches!(
        state,
        TrackedDownloadState::Imported
            | TrackedDownloadState::ImportedSeeding
            | TrackedDownloadState::Failed
            | TrackedDownloadState::Ignored
    );

    // One path for every way a download ends: once the removal policy and,
    // for torrents, the seeding gate agree, the payload goes with the entry.
    //
    // - Usenet removes its data whether the download was imported or failed,
    //   and whoever failed it. Sonarr treats every Usenet item as
    //   `CanBeRemoved` and deletes its data under "Remove failed". NZBGet is
    //   no exception: its failed-state history removal deletes DestDir on its
    //   own, so the host deletion below has to run first.
    // - Torrents remove their data once imported, burned by the import gate,
    //   or failed by the operator. A failure the client reported also needs
    //   the client's `can_remove` verdict and the seeding gate above: failure
    //   cannot erase a frozen profile obligation, private rail, or
    //   `never_remove` policy. A torrent that stalled before it finished has
    //   no verdict to wait for: the gate above kept it if its profile never
    //   removes or the client reports it as private.
    // - `Ignored` never reaches here: ignoring stops tracking and leaves the
    //   client entry and its data alone.
    //
    // `torrent-blackhole` never removes data. Its "remove" is a
    // `remove_dir_all` on a watch folder some *other* client is seeding from.
    let torrent_data_removal_allowed = is_torrent && !is_blackhole;
    let remove_data_by_state = match state {
        TrackedDownloadState::Failed if manual_cleanup => true,
        TrackedDownloadState::Imported | TrackedDownloadState::ImportedSeeding => {
            !is_torrent || torrent_data_removal_allowed
        }
        TrackedDownloadState::Failed if !is_torrent => true,
        TrackedDownloadState::Failed => {
            torrent_data_removal_allowed
                && match failure_origin {
                    TerminalFailureOrigin::ImportGate
                    | TerminalFailureOrigin::StalledUnfinished
                    | TerminalFailureOrigin::ManualBlocklist => true,
                    TerminalFailureOrigin::ClientFailure
                    | TerminalFailureOrigin::StalledFinished => observed_can_remove == Some(true),
                }
        }
        _ => false,
    };
    // Under that one "remove files" decision, a client that can delete its
    // own files is always asked to, and the host deletion follows as the
    // backup for whatever it left. A client that cannot (NZBGet, entry-only
    // torrent plugins) gets the host deletion before its entry is removed
    // instead: NZBGet's history removal deletes DestDir on its own.
    let client_can_delete_payload =
        remove_data_by_state && client_deletes_its_payload(app, client_id, client_type).await;

    // A claimed cleanup waits while an archive or subtitle delivery of the
    // download still holds its sources. A cleanup without a claim of its own
    // waits here the same way before anything is removed, on a read of this
    // download made now. It is the last read before the removal that can use
    // its answer: after it run only the "remove files" decision, the NZBGet
    // history-state read (NZBGet only), the NZBGet entry check, and, when the
    // client deletes its own files, the host backup's plan and the intent
    // checkpoint; then the host payload removal or the client's delete.
    // The read writes nothing, so a tick that finds every download held does
    // no write.
    let mut library_holds_payload = library_holds_payload;
    let mut library_file_unsettled = library_file_unsettled.to_vec();
    if record.is_none() {
        match unclaimed_cleanup_sources(
            app,
            canonical_download_id,
            client_id,
            client_type,
            download_client_item_id,
        )
        .await
        {
            Some(sources) => {
                library_holds_payload |= sources.library_holds_payload;
                library_file_unsettled.extend(sources.library_file_unsettled);
            }
            None => {
                return TerminalDownloadCleanup::bare(
                    TerminalDownloadCleanupOutcome::RetryableFailure,
                );
            }
        }
    }

    // An import that kept the download's file left open whether a library
    // file is that file itself, rather than set it aside while it seeded.
    // Only now, with the seeding gate agreed and the data about to go, and
    // before the client or the host removes anything, is the question
    // settled: one entry removes the client entry only, separate entries go
    // on as before, and a test that cannot tell keeps everything and retries.
    if remove_data_by_state && !library_holds_payload && !library_file_unsettled.is_empty() {
        match settle_unsettled_library_files(app, canonical_download_id, &library_file_unsettled)
            .await
        {
            Some(same) => library_holds_payload = same,
            None => {
                return TerminalDownloadCleanup::bare(
                    TerminalDownloadCleanupOutcome::RetryableFailure,
                );
            }
        }
    }

    // - A download whose file is the library file removes only the entry,
    //   whatever its state: its data is the library's.
    if library_holds_payload {
        tracing::info!(
            client_id,
            download_client_item_id,
            "the download's file is the library file; removing the client entry without its data"
        );
    }
    let remove_data = !library_holds_payload && remove_data_by_state;
    let client_deletes_payload = remove_data && client_can_delete_payload;
    let mut payload_disposition = None;
    // A retained, unreadable or unavailable NZBGet state is not a host
    // payload failure. It retries without spending the give-up budget below,
    // so it can never fall through to entry removal (a HistoryDelete) with
    // the payload unverified. This is the attempt's only NZBGet cleanup
    // read: payload removal and the native-deletion check both use it.
    // An entry-only removal of a payload the library holds reads it too, so
    // a history state NZBGet would delete DestDir for is refused below.
    let nzbget_payload = if client_type == "nzbget" && (remove_data || library_holds_payload) {
        match revalidate_nzbget_cleanup_state(
            app,
            canonical_download_id,
            client_id,
            download_client_item_id,
        )
        .await
        {
            Ok(payload) => Some(payload),
            Err(error) => {
                if cleanup_retry_log_due(record) {
                    tracing::warn!(
                        client_id,
                        download_client_item_id,
                        state = state.as_str(),
                        error = %error,
                        "NZBGet state does not authorize payload cleanup yet; retaining payload and history"
                    );
                } else {
                    tracing::debug!(
                        client_id,
                        download_client_item_id,
                        state = state.as_str(),
                        error = %error,
                        "NZBGet state does not authorize payload cleanup yet; retaining payload and history"
                    );
                }
                let seeding = seeding_report.map(|report| SeedingGateReport {
                    action: Some(SeedingReleaseAction::Kept),
                    ..report
                });
                return TerminalDownloadCleanup {
                    seeding,
                    ..TerminalDownloadCleanup::bare(
                        TerminalDownloadCleanupOutcome::RetryableFailure,
                    )
                };
            }
        }
    } else {
        None
    };
    // The row's payload checkpoint as this attempt last wrote it; each write
    // replaces the whole value, so the settlement below extends this one.
    let mut stored_checkpoint = record
        .and_then(|record| record.payload_checkpoint.as_deref())
        .and_then(|checkpoint| scryer_codec::json::from_str::<serde_json::Value>(checkpoint).ok());
    let mut payload_cleanup_checkpoint = if remove_data && !client_deletes_payload {
        match remove_host_payload(
            app,
            canonical_download_id,
            client_id,
            client_type,
            download_client_item_id,
            record,
            nzbget_payload
                .as_ref()
                .map(|payload| payload.download.clone()),
            None,
        )
        .await
        {
            Ok(Some(report)) => {
                payload_disposition = Some(report.disposition);
                stored_checkpoint = Some(report.stored_checkpoint);
                report.filesystem_checkpoint
            }
            other => {
                let error = other.err().unwrap_or_else(|| {
                    AppError::not_found_reason(crate::ImportReason::DownloadClientCompletedDownloadNotFound, format!(
                        "download client completed download {download_client_item_id} is unavailable for payload cleanup"
                    ))
                });
                // Counted on the checkpoint rather than the row's claim count
                // so seeding holds and client outages do not spend the host
                // deletion retry budget.
                let mut checkpoint = record
                    .and_then(|record| record.payload_checkpoint.as_deref())
                    .and_then(|checkpoint| {
                        scryer_codec::json::from_str::<serde_json::Value>(checkpoint).ok()
                    })
                    .filter(serde_json::Value::is_object)
                    .unwrap_or_else(|| serde_json::json!({}));
                let failures = checkpoint
                    .get("host_payload_failures")
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|failures| u32::try_from(failures).ok())
                    .unwrap_or(0)
                    .saturating_add(1);
                if let Some(record) = record {
                    checkpoint["host_payload_failures"] = serde_json::json!(failures);
                    if let Err(error) = app
                        .services
                        .workflow
                        .download_submissions
                        .checkpoint_download_cleanup_payload(
                            &record.download_id,
                            &checkpoint.to_string(),
                        )
                        .await
                    {
                        tracing::warn!(client_id, download_client_item_id, error = %error,
                            "failed to checkpoint host payload failure count");
                    } else {
                        stored_checkpoint = Some(checkpoint);
                    }
                }
                let attempts = failures;
                if attempts < HOST_PAYLOAD_CLEANUP_ATTEMPTS_BEFORE_ENTRY_REMOVAL {
                    tracing::warn!(
                        client_id,
                        client_type,
                        download_client_item_id,
                        state = state.as_str(),
                        attempts,
                        error = %error,
                        "failed to remove download client payload before removing the client entry; will retry"
                    );
                    let seeding = seeding_report.map(|report| SeedingGateReport {
                        action: Some(SeedingReleaseAction::Kept),
                        ..report
                    });
                    return TerminalDownloadCleanup {
                        seeding,
                        ..TerminalDownloadCleanup::bare(
                            TerminalDownloadCleanupOutcome::RetryableFailure,
                        )
                    };
                }
                // Sonarr parity: host-side data deletion is best-effort. After
                // repeated failures the client entry is removed anyway so the
                // scope is released; the payload stays for the operator and
                // the settled outcome says so.
                tracing::warn!(
                    client_id,
                    client_type,
                    download_client_item_id,
                    state = state.as_str(),
                    attempts,
                    error = %error,
                    "giving up on host payload deletion; removing the client entry with the payload retained on disk"
                );
                payload_disposition = Some(HostPayloadDisposition::Unverified);
                None
            }
        }
    } else {
        None
    };

    if let Some(payload) = nzbget_payload.as_ref()
        && let Err(error) = verify_nzbget_entry_cleanup(payload).await
    {
        if cleanup_retry_log_due(record) {
            tracing::warn!(client_id, download_client_item_id, error = %error,
                "retaining NZBGet history because native deletion could bypass payload preservation");
        } else {
            tracing::debug!(client_id, download_client_item_id, error = %error,
                "retaining NZBGet history because native deletion could bypass payload preservation");
        }
        return TerminalDownloadCleanup {
            seeding: seeding_report,
            payload: payload_disposition,
            ..TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::RetryableFailure)
        };
    }
    // The host backup deletion is planned while the client still lists the
    // job: its location and an inventory of what is on disk now. A failed job
    // never reaches the client's completed folder and has no location; the
    // client's own deletion is then the only one.
    let backup_plan = if client_deletes_payload {
        match plan_host_payload_backup(
            app,
            canonical_download_id,
            client_id,
            client_type,
            download_client_item_id,
            record,
        )
        .await
        {
            Ok(plan) => plan,
            Err(error) => {
                tracing::warn!(
                    client_id,
                    client_type,
                    download_client_item_id,
                    state = state.as_str(),
                    error = %error,
                    "host backup deletion cannot be planned; the client's own deletion has no backup"
                );
                payload_disposition = Some(HostPayloadDisposition::Unverified);
                None
            }
        }
    } else {
        None
    };
    if let Some(plan) = backup_plan.as_ref() {
        stored_checkpoint = Some(plan.clone());
    }
    let mut intent_record: Option<crate::DownloadCleanupRecord> = None;
    if (!remove_data || client_deletes_payload)
        && let Some(record) = record
    {
        // Persist the operation and identity only after policy and seeding
        // eligibility pass, so authoritative absence can recover a lost
        // response for either the client's own data deletion or an
        // entry-only removal.
        // Written over the backup plan, so a later attempt that finds the
        // entry gone still runs the host backup from it.
        let mut intent = backup_plan
            .clone()
            .filter(serde_json::Value::is_object)
            .unwrap_or_else(|| serde_json::json!({}));
        intent["native_remove_requested"] = serde_json::json!(client_deletes_payload);
        intent["entry_only_remove_requested"] = serde_json::json!(!remove_data);
        intent["download_id"] = serde_json::json!(record.download_id.to_string());
        intent["client_id"] = serde_json::json!(record.client_id);
        intent["client_type"] = serde_json::json!(record.client_type);
        intent["item_id"] = serde_json::json!(record.item_id);
        let checkpoint = intent.to_string();
        if let Err(error) = app
            .services
            .workflow
            .download_submissions
            .checkpoint_download_cleanup_payload(&record.download_id, &checkpoint)
            .await
        {
            tracing::warn!(client_id, download_client_item_id, error = %error,
                "failed to checkpoint native removal intent");
            return TerminalDownloadCleanup::bare(TerminalDownloadCleanupOutcome::RetryableFailure);
        }
        stored_checkpoint = Some(intent);
        intent_record = Some(crate::DownloadCleanupRecord {
            payload_checkpoint: Some(checkpoint),
            ..record.clone()
        });
    }
    let record = intent_record.as_ref().or(record);

    let client_payload = if client_deletes_payload {
        ClientPayloadDeletion::Requested
    } else {
        ClientPayloadDeletion::NotRequested
    };
    let delete_result = delete_terminal_download_entry(
        app,
        client_id,
        client_type,
        download_client_item_id,
        is_history,
        client_deletes_payload,
    )
    .await;

    let client_delete_in_progress = delete_result.as_ref().is_err_and(|error| {
        error.reason().and_then(crate::AcquisitionReason::parse)
            == Some(crate::AcquisitionReason::DownloadClientDeleteInProgress)
    });
    let outcome = match delete_result {
        Ok(()) => {
            tracing::info!(
                client_id,
                client_type,
                download_client_item_id,
                remove_data,
                client_payload = client_payload.as_str(),
                "terminal download entry removed"
            );
            TerminalDownloadCleanupOutcome::Removed
        }
        Err(error) => {
            // The request reached the client (or at least left this
            // process): a later authoritative absence may credit it as a
            // completed native deletion. A crash before this point leaves
            // no marker, and absence then settles as payload-unverified.
            if client_deletes_payload && let Some(record) = record {
                let mut checkpoint = record
                    .payload_checkpoint
                    .as_deref()
                    .and_then(|checkpoint| {
                        scryer_codec::json::from_str::<serde_json::Value>(checkpoint).ok()
                    })
                    .filter(serde_json::Value::is_object)
                    .unwrap_or_else(|| serde_json::json!({}));
                checkpoint[NATIVE_REMOVE_ATTEMPTED_KEY] = serde_json::json!(true);
                if let Err(error) = app
                    .services
                    .workflow
                    .download_submissions
                    .checkpoint_download_cleanup_payload(
                        &record.download_id,
                        &checkpoint.to_string(),
                    )
                    .await
                {
                    tracing::warn!(client_id, download_client_item_id, error = %error,
                        "failed to checkpoint the native removal attempt");
                }
            }
            if client_delete_in_progress {
                // The client is finishing an earlier delete of this entry.
                // Nothing more is sent: the next attempt, after the long
                // recheck, finds the entry gone or asks again.
                tracing::debug!(
                    client_id,
                    client_type,
                    download_client_item_id,
                    state = state.as_str(),
                    error = %error,
                    "download client is still deleting this entry; rechecking later"
                );
                TerminalDownloadCleanupOutcome::RetryableFailure
            } else if !remove_data
                && !terminal_download_item_is_still_visible(
                    app,
                    client_id,
                    client_type,
                    download_client_item_id,
                    is_history,
                )
                .await
            {
                tracing::debug!(
                    client_id,
                    client_type,
                    download_client_item_id,
                    state = state.as_str(),
                    error = %error,
                    "download item was already absent after delete error"
                );
                TerminalDownloadCleanupOutcome::AlreadyGone
            } else {
                if cleanup_retry_log_due(record) {
                    tracing::warn!(
                        client_id,
                        client_type,
                        download_client_item_id,
                        state = state.as_str(),
                        error = %error,
                        "failed to remove terminal download from client"
                    );
                } else {
                    tracing::debug!(
                        client_id,
                        client_type,
                        download_client_item_id,
                        state = state.as_str(),
                        error = %error,
                        "failed to remove terminal download from client"
                    );
                }
                TerminalDownloadCleanupOutcome::RetryableFailure
            }
        }
    };

    // The host backup deletion, for whatever the client left. The entry is
    // already gone, so a failure here
    // settles with the payload unverified rather than retrying.
    if client_deletes_payload
        && outcome == TerminalDownloadCleanupOutcome::Removed
        && backup_plan.is_some()
    {
        match remove_host_payload(
            app,
            canonical_download_id,
            client_id,
            client_type,
            download_client_item_id,
            record,
            None,
            stored_checkpoint.clone(),
        )
        .await
        {
            Ok(Some(report)) => {
                payload_disposition = Some(report.disposition);
                stored_checkpoint = Some(report.stored_checkpoint);
                payload_cleanup_checkpoint = report.filesystem_checkpoint;
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(
                    client_id,
                    client_type,
                    download_client_item_id,
                    state = state.as_str(),
                    client_payload = client_payload.as_str(),
                    error = %error,
                    "host backup payload deletion did not complete after the client entry was removed"
                );
                payload_disposition = Some(HostPayloadDisposition::Unverified);
            }
        }
    }

    // Kept beside the settlement so a deletion the client performed stays
    // distinguishable from one the host verified.
    if remove_data
        && outcome == TerminalDownloadCleanupOutcome::Removed
        && let Some(record) = record
        && let Some(mut checkpoint) = stored_checkpoint.filter(serde_json::Value::is_object)
    {
        checkpoint[CLIENT_PAYLOAD_KEY] = serde_json::json!(client_payload.as_str());
        if let Err(error) = app
            .services
            .workflow
            .download_submissions
            .checkpoint_download_cleanup_payload(&record.download_id, &checkpoint.to_string())
            .await
        {
            tracing::warn!(client_id, download_client_item_id, error = %error,
                "failed to checkpoint the client's payload deletion result");
        }
    }

    if matches!(
        outcome,
        TerminalDownloadCleanupOutcome::Removed | TerminalDownloadCleanupOutcome::AlreadyGone
    ) && let Some(checkpoint) = payload_cleanup_checkpoint.as_deref()
        && let Err(error) = clear_host_payload_cleanup_checkpoint(checkpoint).await
    {
        tracing::warn!(
            client_id,
            client_type,
            download_client_item_id,
            checkpoint = %checkpoint.display(),
            error = %error,
            "failed to clear completed download client payload cleanup checkpoint"
        );
    }

    // The removal may have failed after the gate released the entry; report
    // what actually happened rather than the intent.
    let seeding = seeding_report.map(|report| SeedingGateReport {
        action: match outcome {
            TerminalDownloadCleanupOutcome::Removed => Some(SeedingReleaseAction::Removed),
            TerminalDownloadCleanupOutcome::AlreadyGone => Some(SeedingReleaseAction::Vanished),
            _ => Some(SeedingReleaseAction::Kept),
        },
        ..report
    });
    TerminalDownloadCleanup {
        outcome,
        seeding,
        payload: payload_disposition,
        payload_requested: remove_data,
        client_payload,
        client_delete_in_progress: client_delete_in_progress
            && outcome == TerminalDownloadCleanupOutcome::RetryableFailure,
    }
}

/// Payload checkpoint field recording, once the entry is removed, whether the
/// client was asked to delete the files ([`ClientPayloadDeletion`]).
const CLIENT_PAYLOAD_KEY: &str = "client_payload";

/// Whether the client deletes a job's files when asked to remove its entry
/// with data (Weaver, SABnzbd, plugins with `remove_with_data`). NZBGet does
/// not: its failed-state history removal is guarded separately by
/// `verify_nzbget_entry_cleanup`.
async fn client_deletes_its_payload(app: &AppUseCase, client_id: &str, client_type: &str) -> bool {
    match client_type.trim() {
        "weaver" | "sabnzbd" => true,
        "nzbget" => false,
        _ => plugin_has_native_data_removal(app, client_id).await,
    }
}

/// Why an operator's removal may not ask the download client to delete the
/// download's files, or `None` when it may.
///
/// The files go only through the client's own delete, so a client that cannot
/// delete its files (NZBGet, entry-only plugins) or whose removal deletes a
/// folder another client seeds from (`torrent-blackhole`) never takes the
/// request. Files an import is still reading, and files that are or may be
/// the library's own, stay as automatic cleanup leaves them. With
/// `settle_unsettled`, a download whose files an import left on library files
/// without telling whether each is the library file itself is settled now, as
/// automatic cleanup settles it before removing data; without it such a
/// download is not refused here and is settled when the removal runs.
pub(crate) async fn operator_file_deletion_refusal(
    app: &AppUseCase,
    job: &crate::ClientJobLocator,
    download_id: Option<&scryer_domain::download_identity::DownloadId>,
    settle_unsettled: bool,
) -> AppResult<Option<crate::IntegrationReason>> {
    if job.client_type == crate::seeding_gate::TORRENT_BLACKHOLE_CLIENT_TYPE
        || !client_deletes_its_payload(app, job.client_id_or_empty(), &job.client_type).await
    {
        return Ok(Some(crate::IntegrationReason::DownloadFilesDeleteUnsupported));
    }
    // Without the download's identity nothing tells whether an import left
    // its files in the library.
    let Some(download_id) = download_id else {
        return Ok(Some(crate::IntegrationReason::DownloadFilesMayBeLibraryFiles));
    };
    let sources = app
        .services
        .workflow
        .imports
        .download_import_sources(Some(download_id), job)
        .await?;
    if sources.held {
        return Ok(Some(crate::IntegrationReason::DownloadFilesInUse));
    }
    if sources.library_holds_payload {
        return Ok(Some(crate::IntegrationReason::DownloadFilesMayBeLibraryFiles));
    }
    if settle_unsettled
        && !sources.library_file_unsettled.is_empty()
        && settle_unsettled_library_files(app, Some(download_id), &sources.library_file_unsettled)
            .await
            != Some(false)
    {
        return Ok(Some(crate::IntegrationReason::DownloadFilesMayBeLibraryFiles));
    }
    Ok(None)
}

async fn delete_terminal_download_entry(
    app: &AppUseCase,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    is_history: bool,
    remove_data: bool,
) -> AppResult<()> {
    let download_client = &app.services.integrations.download_client;
    if client_id.is_empty() {
        download_client
            .delete_queue_item_for_client(
                client_type,
                download_client_item_id,
                is_history,
                remove_data,
            )
            .await
    } else {
        download_client
            .delete_queue_item_for_client_id(
                client_id,
                download_client_item_id,
                is_history,
                remove_data,
            )
            .await
    }
}

async fn plugin_has_native_data_removal(app: &AppUseCase, client_id: &str) -> bool {
    let Some(provider) = app
        .services
        .integrations
        .download_client_plugin_provider
        .available()
    else {
        return false;
    };
    let Ok(Some(config)) = app
        .services
        .integrations
        .download_client_configs
        .get_by_id(client_id)
        .await
    else {
        return false;
    };
    provider
        .client_for_config(&config)
        .is_some_and(|client| client.supports_native_data_removal())
}

const PAYLOAD_INVENTORY_MAX_ENTRIES: usize = 10_000;
const PAYLOAD_INVENTORY_MAX_DEPTH: usize = 8;
/// A host payload cleanup that keeps failing is retried this many times before
/// the client entry is removed anyway. Sonarr's `DeleteItemData` is
/// best-effort for the same reason: the client entry is what blocks the scope,
/// and an operator can sweep a leftover folder, whereas an entry that never
/// leaves the client keeps every future grab for that scope on hold.
pub(crate) const HOST_PAYLOAD_CLEANUP_ATTEMPTS_BEFORE_ENTRY_REMOVAL: u32 = 3;

/// What host-side payload deletion actually achieved for one terminal cleanup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum HostPayloadDisposition {
    /// Every inventoried file was re-verified and removed, and the job
    /// directory (when there was one) is gone.
    Removed,
    /// Only verified files were removed; something unrecognised, changed, or
    /// not provably this job's stayed behind, and so did its directory.
    PartiallyRetained,
    /// Host deletion kept failing; the entry was removed with the payload
    /// left in place for the operator.
    Unverified,
}

/// What a host payload cleanup found where the client says the payload is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HostPayloadFound {
    /// A file or folder was there.
    Present,
    /// The disk, or the share it is on, answered that nothing is there. A
    /// share that cannot be asked is never this: that cleanup fails.
    AlreadyGone,
    /// An earlier attempt settled the payload, so nothing was read again.
    SettledEarlier,
}

pub(crate) struct HostPayloadCleanupReport {
    pub(crate) disposition: HostPayloadDisposition,
    pub(crate) found: HostPayloadFound,
    filesystem_checkpoint: Option<std::path::PathBuf>,
    /// The cleanup row's payload checkpoint as this deletion left it.
    pub(crate) stored_checkpoint: serde_json::Value,
}

/// One file Scryer expects to delete, captured before the first deletion and
/// re-verified file by file on every attempt. A file the disk service says no
/// longer fits its record is not the file that was inventoried and is left
/// alone.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct PayloadInventoryEntry {
    path: String,
    /// The disk service's opaque record of the file, from
    /// [`crate::disk::Disk::record_of`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    record: Option<String>,
    /// What an inventory an earlier build wrote holds instead of a record.
    /// File numbers it may carry are not read.
    #[serde(flatten, default, skip_serializing_if = "Option::is_none")]
    earlier: Option<EarlierPayloadProof>,
}

/// The length, time and content sample an earlier build recorded of an
/// inventoried file. Read only by [`earlier_entry_still_holds`].
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct EarlierPayloadProof {
    len: u64,
    #[serde(default)]
    modified_unix_nanos: Option<i64>,
    sample_bytes: u64,
    sample_blake3: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct PayloadInventory {
    pub(crate) target: String,
    pub(crate) entries: Vec<PayloadInventoryEntry>,
    /// Relative paths inside the job directory that are not payload-class
    /// files (or are symlinks) and are never deleted by Scryer.
    pub(crate) retained: Vec<String>,
    pub(crate) directories: Vec<String>,
}

struct PayloadRemovalResult {
    removed: usize,
    retained: Vec<String>,
    directory_removed: bool,
}

/// The media suffixes payload cleanup removes. This is deliberately the list
/// cleanup has always covered, not the wider format registry: a suffix the
/// registry recognizes for import stays on disk after import until cleanup for
/// it is approved separately.
const PAYLOAD_MEDIA_EXTENSIONS: &[&str] = &[
    "mkv", "mp4", "avi", "wmv", "mov", "m4v", "ts", "m2ts", "webm", "flv", "ogv", "strm", "mpg",
    "mpeg", "vob", "iso",
];

/// Payload classes a download client leaves behind for a job: the media
/// itself, its subtitles and artwork, archive volumes, parity, and the scene
/// sidecars. Anything else is unknown to Scryer and stays on disk.
fn is_payload_class_file(path: &std::path::Path) -> bool {
    if scryer_domain::canonical_video_extension(path)
        .is_some_and(|extension| PAYLOAD_MEDIA_EXTENSIONS.contains(&extension))
        || scryer_domain::is_subtitle_file(path)
    {
        return true;
    }
    let Some(extension) = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
    else {
        return false;
    };
    const SIDECAR_EXTENSIONS: &[&str] = &[
        "rar", "zip", "7z", "par2", "nfo", "sfv", "srr", "srs", "txt", "log", "md5", "sha1",
        "sha256", "url", "diz", "m3u", "torrent", "nzb", "jpg", "jpeg", "png", "webp", "gif",
    ];
    if SIDECAR_EXTENSIONS.contains(&extension.as_str()) {
        return true;
    }
    // Multi-volume archives: `.r00`..`.r99` (and `.s00`, `.z00` continuations)
    // plus raw split volumes `.001`...
    let bytes = extension.as_bytes();
    bytes.len() == 3
        && bytes[1..].iter().all(u8::is_ascii_digit)
        && (matches!(bytes[0], b'r' | b's' | b'z') || bytes[0].is_ascii_digit())
}

/// The folders that make up a Blu-ray disc folder, side by side in the folder
/// that holds `BDMV`: the disc's own two, and what disc copying tools add.
const DISC_PART_FOLDERS: &[&str] = &["BDMV", "CERTIFICATE", "AACS", "ANY!", "MAKEMKV"];
/// The file disc copying tools leave beside those folders.
const DISC_PART_FILES: &[&str] = &["disc.inf"];

fn is_named_one_of(name: &std::ffi::OsStr, names: &[&str]) -> bool {
    name.to_str()
        .is_some_and(|name| names.iter().any(|part| name.eq_ignore_ascii_case(part)))
}

/// A job directory is Scryer's to sweep when its name is the release Scryer
/// grabbed. Clients sanitise names differently (SABnzbd and NZBGet both strip
/// or replace characters), so the comparison ignores everything but
/// alphanumerics.
fn payload_directory_name_matches_release(name: &str, source_title: &str) -> bool {
    if name == source_title {
        return true;
    }
    let normalize = |value: &str| {
        value
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|ch| ch.to_ascii_lowercase())
            .collect::<String>()
    };
    let title = normalize(source_title);
    !title.is_empty() && normalize(name) == title
}

#[cfg(test)]
fn unix_nanos(time: Option<std::time::SystemTime>) -> Option<i64> {
    let time = time?;
    match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_nanos()).ok(),
        Err(error) => i64::try_from(error.duration().as_nanos())
            .ok()
            .map(|nanos| -nanos),
    }
}

/// Whether a file an earlier build inventoried still holds what that build
/// recorded, by the disk service's legacy check of that build's inventory:
/// see [`crate::disk::Disk::legacy_payload_entry_fits_blocking`].
/// Inventories written now carry the disk service's record instead. Probes:
/// one read of the name, links not followed; where it fits, one open, two
/// stats of the handle and the sample's reads.
fn earlier_entry_still_holds(
    path: &std::path::Path,
    earlier: &EarlierPayloadProof,
) -> crate::disk::Fit {
    Disk::process().legacy_payload_entry_fits_blocking(
        path,
        earlier.len,
        earlier.modified_unix_nanos,
        earlier.sample_bytes,
        &earlier.sample_blake3,
    )
}

/// Lists what cleanup may delete of the job directory `target`: its
/// payload-class files. With `disc_let_go`, the job is a disc download whose
/// title is in the library and whose import let it go, so the parts of each
/// disc folder in it count too, whatever their type. A file beside those
/// parts that is neither stays.
///
/// Probes: one listing per folder, whose own kinds are used, and one fresh
/// read, links not followed, of each payload-class file for its record.
pub(crate) fn inventory_payload_directory_blocking(
    target: &std::path::Path,
    disc_let_go: bool,
) -> AppResult<PayloadInventory> {
    let mut inventory = PayloadInventory {
        target: target.to_string_lossy().into_owned(),
        ..PayloadInventory::default()
    };
    let disk = Disk::process();
    let mut stack = vec![(target.to_path_buf(), 0usize, false)];
    let mut seen = 0usize;
    while let Some((directory, depth, in_disc_part)) = stack.pop() {
        let mut listed = Vec::new();
        let mut unread = None;
        disk.visit_blocking(&directory, |entry| {
            match entry {
                Ok(entry) => listed.push(entry),
                Err(error) => unread = Some(error),
            }
            if unread.is_some() || seen + listed.len() > PAYLOAD_INVENTORY_MAX_ENTRIES {
                std::ops::ControlFlow::Break(())
            } else {
                std::ops::ControlFlow::Continue(())
            }
        })
        .map_err(|error| {
            payload_disk_error("inventory download payload directory", &directory, error)
        })?;
        if let Some(error) = unread {
            return Err(payload_disk_error(
                "read download payload directory",
                &directory,
                error,
            ));
        }
        let holds_disc = disc_let_go
            && listed
                .iter()
                .any(|entry| is_named_one_of(entry.name(), &["BDMV"]));
        for entry in listed {
            seen += 1;
            if seen > PAYLOAD_INVENTORY_MAX_ENTRIES {
                return Err(AppError::validation_refused(crate::ImportReason::DownloadPayloadDirectoryTooManyEntriesInventorySafely, format!(
                    "download payload directory {} has too many entries to inventory safely",
                    target.display()
                )));
            }
            let path = entry.path().to_path_buf();
            let relative = path
                .strip_prefix(target)
                .map_err(|_| {
                    AppError::Repository(format!(
                        "download payload entry {} escaped {}",
                        path.display(),
                        target.display()
                    ))
                })?
                .to_string_lossy()
                .into_owned();
            let kind = entry.kind().map_err(|error| {
                payload_disk_error("inspect download payload entry", &path, error)
            })?;
            if kind == EntryKind::Symlink {
                inventory.retained.push(relative);
                continue;
            }
            if kind == EntryKind::Directory {
                if depth + 1 > PAYLOAD_INVENTORY_MAX_DEPTH {
                    inventory.retained.push(relative);
                    continue;
                }
                inventory.directories.push(relative);
                let disc_part = in_disc_part
                    || (holds_disc && is_named_one_of(entry.name(), DISC_PART_FOLDERS));
                stack.push((path, depth + 1, disc_part));
                continue;
            }
            let disc_part =
                in_disc_part || (holds_disc && is_named_one_of(entry.name(), DISC_PART_FILES));
            if kind != EntryKind::File || !(disc_part || is_payload_class_file(&path)) {
                inventory.retained.push(relative);
                continue;
            }
            let read = disk
                .read_name_blocking(&path)
                .map_err(|fault| payload_fault("inspect download payload entry", &path, &fault))?;
            // `None` for anything but a regular file, such as a link put
            // there since the listing.
            let Some(record) = disk.record_of_read(&read.mark) else {
                inventory.retained.push(relative);
                continue;
            };
            inventory.entries.push(PayloadInventoryEntry {
                path: relative,
                record: Some(record),
                earlier: None,
            });
        }
    }
    Ok(inventory)
}

/// Whether `path` is where network shares appear, connected or not.
fn is_where_shares_appear(path: &std::path::Path) -> bool {
    path.starts_with(scryer_disk::NETWORK_ROOT)
}

/// The cause when `error` says a share itself failed, so that nothing is
/// known of the file asked for. `None` for an answer about the file, such as
/// a refused removal, and for any error of a local disk.
fn share_failure_cause(error: &std::io::Error) -> Option<crate::disk::PathFaultCause> {
    use crate::disk::PathFaultCause as Cause;
    use scryer_disk::ShareProblem as Problem;
    Some(match Problem::of(error)? {
        Problem::HostNotFound | Problem::Unreachable => Cause::HostUnreachable,
        Problem::ConnectionRefused => Cause::ConnectionRefused,
        Problem::TimedOut => Cause::TimedOut,
        Problem::ConnectionLost => Cause::ConnectionLost,
        Problem::SignInRefused | Problem::GuestOnly | Problem::SessionRefused => {
            Cause::SignInRefused
        }
        Problem::ShareNotFound => Cause::ShareNotFound,
        Problem::AccessDenied => Cause::AccessDenied,
        Problem::NotBuiltIn => Cause::ShareNotConnected,
        Problem::EncryptionUnavailable
        | Problem::EncryptionRequired
        | Problem::BadAnswer
        | Problem::Other => Cause::Other,
    })
}

/// Whether a read of a path where shares appear failed without an answer
/// about the entry itself. A share that says the entry is missing, or that
/// this account may not see it, has answered. Always false for a local path.
fn share_left_unanswered(path: &std::path::Path, cause: crate::disk::PathFaultCause) -> bool {
    use crate::disk::PathFaultCause as Cause;
    is_where_shares_appear(path)
        && match cause {
            Cause::Missing | Cause::AccessDenied => false,
            Cause::ShareNotConnected
            | Cause::HostUnreachable
            | Cause::ConnectionRefused
            | Cause::TimedOut
            | Cause::ConnectionLost
            | Cause::SignInRefused
            | Cause::ShareNotFound
            | Cause::Other => true,
        }
}

/// The failure of a payload cleanup that could not read `path`. It ends the
/// attempt with everything not yet removed kept; the cleanup is retried and
/// never settles as removed on it.
fn payload_fault(what: &str, path: &std::path::Path, fault: &crate::disk::PathFault) -> AppError {
    let reason = crate::import_read_reason_of(fault.cause()).code();
    AppError::RepositoryFailed {
        message: format!("failed to {what} {}: {fault}", path.display()),
        reason,
    }
}

/// [`payload_fault`] for a listing, a resolve or a removal that failed.
fn payload_disk_error(
    what: &str,
    path: &std::path::Path,
    error: crate::disk::DiskError,
) -> AppError {
    let error = std::io::Error::from(error);
    let denied = share_failure_cause(&error).is_none()
        && error.kind() == std::io::ErrorKind::PermissionDenied;
    AppError::RepositoryFailed {
        message: format!("failed to {what} {}: {error}", path.display()),
        reason: if denied {
            crate::ImportReason::PermissionDenied.code()
        } else {
            crate::ImportReason::IoFailed.code()
        },
    }
}

/// Holds the disk service's answer that `path` is already gone to the share
/// it is on: a path of a share that is not connected reads as gone too. False
/// when something is there after all. Probes: none for a local path, one read
/// where shares appear.
fn payload_is_gone_blocking(path: &std::path::Path) -> AppResult<bool> {
    if !is_where_shares_appear(path) {
        return Ok(true);
    }
    match Disk::process().read_name_blocking(path) {
        Ok(_) => Ok(false),
        Err(fault) if fault.cause() == crate::disk::PathFaultCause::Missing => Ok(true),
        Err(fault) => Err(payload_fault("confirm the removal of", path, &fault)),
    }
}

/// Removes one verified payload file, clearing a Windows read-only attribute
/// as payload files always had it cleared. `AlreadyAbsent` only when the file
/// is known to be gone.
fn remove_payload_file_blocking(path: &std::path::Path) -> AppResult<Removal> {
    match Disk::process().remove_blocking(path, Remove::FileEvenReadOnly) {
        Ok(Removal::Removed) => Ok(Removal::Removed),
        Ok(Removal::AlreadyAbsent) if payload_is_gone_blocking(path)? => Ok(Removal::AlreadyAbsent),
        Ok(Removal::AlreadyAbsent) => Err(AppError::RepositoryFailed {
            message: format!(
                "download payload file {} was not removed: it is still there",
                path.display()
            ),
            reason: crate::ImportReason::IoFailed.code(),
        }),
        Err(error) => Err(payload_disk_error(
            "remove download payload file",
            path,
            error,
        )),
    }
}

/// Removes one payload folder if it is empty. `None` when it stays, because
/// it holds something or may not be removed. A share that did not answer is
/// an error: the folder may be there or not.
fn remove_empty_payload_folder_blocking(path: &std::path::Path) -> AppResult<Option<Removal>> {
    match Disk::process().remove_blocking(path, Remove::EmptyDir) {
        Ok(removal) => Ok(Some(removal)),
        Err(error) => {
            let error = std::io::Error::from(error);
            if share_failure_cause(&error).is_none() {
                return Ok(None);
            }
            Err(AppError::RepositoryFailed {
                message: format!(
                    "failed to remove download payload directory {}: {error}",
                    path.display()
                ),
                reason: crate::ImportReason::IoFailed.code(),
            })
        }
    }
}

/// Whether a payload path and a protected root overlap. Where shares appear
/// two spellings of one folder that differ in case also count: a share keeps
/// names without regard to case, and has no real spelling to resolve to.
fn payload_overlaps_root(path: &str, root: &str) -> bool {
    use crate::catalog_workflow::library_root_paths_overlap;
    library_root_paths_overlap(path, root)
        || (is_where_shares_appear(std::path::Path::new(path))
            && library_root_paths_overlap(&path.to_lowercase(), &root.to_lowercase()))
}

fn relative_payload_path_is_safe(relative: &str) -> bool {
    let path = std::path::Path::new(relative);
    !relative.is_empty()
        && !path.is_absolute()
        && path
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_)))
}

/// Re-checks, immediately before one file is deleted, that the path still
/// lands where the inventory saw it: every directory between the job
/// directory and the file is a real directory (not a symlink planted since),
/// and the file's real parent is still inside the job directory and outside
/// every library and recycle root. An inode-and-hash match alone would follow
/// a moved directory into a library.
///
/// A share follows no links, so there a folder that reads as a real one is
/// its own real path: the job directory is read again as part of the chain
/// instead of being resolved. A share that does not answer is an error, for
/// the cleanup to stop on; any other unreadable folder is not verified.
/// Probes: one fresh read per folder below the job directory, and one resolve
/// of the parent, or on a share one read of the job directory.
fn payload_file_location_is_verified(
    target: &std::path::Path,
    canonical_target: &std::path::Path,
    path: &std::path::Path,
    protected_roots: &[String],
) -> AppResult<bool> {
    let disk = Disk::process();
    let Ok(relative) = path.strip_prefix(target) else {
        return Ok(false);
    };
    let components: Vec<_> = relative.components().collect();
    let Some((_, ancestors)) = components.split_last() else {
        return Ok(false);
    };
    let Some(parent) = path.parent() else {
        return Ok(false);
    };
    let on_share = is_where_shares_appear(target);
    let mut cursor = target.to_path_buf();
    let mut chain = Vec::with_capacity(components.len());
    if on_share {
        chain.push(cursor.clone());
    }
    for component in ancestors {
        cursor.push(component);
        chain.push(cursor.clone());
    }
    for folder in &chain {
        match disk.read_name_blocking(folder) {
            Ok(read) if read.kind == EntryKind::Directory => {}
            Err(fault) if share_left_unanswered(folder, fault.cause()) => {
                return Err(payload_fault(
                    "inspect download payload directory",
                    folder,
                    &fault,
                ));
            }
            _ => return Ok(false),
        }
    }
    let canonical_parent = if on_share {
        parent.to_path_buf()
    } else {
        match disk.canonicalize_blocking(parent) {
            Ok(canonical) => canonical,
            Err(_) => return Ok(false),
        }
    };
    if !canonical_parent.starts_with(canonical_target) {
        return Ok(false);
    }
    let canonical_parent = canonical_parent.to_string_lossy();
    Ok(!protected_roots
        .iter()
        .any(|root| payload_overlaps_root(&canonical_parent, root)))
}

/// The real path of the job directory, which must be a real directory. Probes:
/// one fresh read, and one resolve for a local path; a share follows no links,
/// so a real directory there is its own real path.
fn canonical_payload_directory(target: &std::path::Path) -> AppResult<std::path::PathBuf> {
    let disk = Disk::process();
    match disk.read_name_blocking(target) {
        Ok(read) if read.kind == EntryKind::Directory => {}
        Ok(_) => {
            return Err(AppError::validation_refused(
                crate::ImportReason::DownloadPayloadDirectoryNoLongerRealDirectory,
                format!(
                    "download payload directory {} is no longer a real directory",
                    target.display()
                ),
            ));
        }
        Err(fault) => {
            return Err(payload_fault(
                "inspect download payload directory",
                target,
                &fault,
            ));
        }
    }
    if is_where_shares_appear(target) {
        return Ok(target.to_path_buf());
    }
    disk.canonicalize_blocking(target)
        .map_err(|error| payload_disk_error("resolve download payload directory", target, error))
}

/// Deletes exactly the inventoried files the disk service says still fit
/// their records, then removes directories only once they are empty. File
/// numbers take no part. Never a recursive delete: an unknown, changed, or
/// symlinked entry keeps itself and every directory above it. Probes per
/// file: the location checks and one fresh read of the name, links not
/// followed. An entry an earlier build wrote adds the sample's open and
/// reads, see [`earlier_entry_still_holds`].
///
/// A share that stops answering ends it with an error at that step: nothing
/// further is removed, and the payload is never reported removed.
fn remove_inventoried_payload_blocking(
    target: &std::path::Path,
    inventory: &PayloadInventory,
    protected_roots: &[String],
) -> AppResult<PayloadRemovalResult> {
    let disk = Disk::process();
    let canonical_target = canonical_payload_directory(target)?;
    let mut removed = 0usize;
    let mut retained = Vec::new();
    for entry in &inventory.entries {
        if !relative_payload_path_is_safe(&entry.path) {
            return Err(AppError::validation_refused(crate::ImportReason::DownloadPayloadInventoryEntryNotSafeRelativePath, format!(
                "download payload inventory entry {:?} is not a safe relative path",
                entry.path
            )));
        }
        let path = target.join(&entry.path);
        if !payload_file_location_is_verified(target, &canonical_target, &path, protected_roots)? {
            retained.push(entry.path.clone());
            continue;
        }
        let fit = match (&entry.record, &entry.earlier) {
            (Some(record), _) => disk.still_fits_record_blocking(&path, record),
            (None, Some(earlier)) => earlier_entry_still_holds(&path, earlier),
            (None, None) => crate::disk::Fit::Moved,
        };
        match fit {
            crate::disk::Fit::Fits => {}
            crate::disk::Fit::Gone if payload_is_gone_blocking(&path)? => continue,
            crate::disk::Fit::Gone | crate::disk::Fit::Moved => {
                retained.push(entry.path.clone());
                continue;
            }
            crate::disk::Fit::Unread(said) => {
                return Err(AppError::RepositoryFailed {
                    message: format!(
                        "failed to inspect download payload file {}: {said}",
                        path.display()
                    ),
                    reason: crate::ImportReason::IoFailed.code(),
                });
            }
        }
        match remove_payload_file_blocking(&path)? {
            Removal::Removed => removed += 1,
            Removal::AlreadyAbsent => {}
        }
    }

    // Deepest directories first; a directory that still holds anything simply
    // stays, and so do its ancestors.
    let mut directories: Vec<&String> = inventory
        .directories
        .iter()
        .filter(|directory| relative_payload_path_is_safe(directory))
        .collect();
    directories.sort_by_key(|directory| {
        std::cmp::Reverse(directory.matches(std::path::MAIN_SEPARATOR).count())
    });
    for directory in directories {
        remove_empty_payload_folder_blocking(&target.join(directory))?;
    }
    let directory_removed = match remove_empty_payload_folder_blocking(target)? {
        Some(Removal::Removed) => true,
        Some(Removal::AlreadyAbsent) => payload_is_gone_blocking(target)?,
        None => false,
    };
    if !directory_removed {
        // Report what is still there, bounded, so the outcome explains itself.
        let mut leftovers = Vec::new();
        let mut stack = vec![target.to_path_buf()];
        while let Some(directory) = stack.pop() {
            let Ok(entries) = disk.list_blocking(&directory) else {
                continue;
            };
            for entry in entries {
                if leftovers.len() >= 50 {
                    break;
                }
                let relative = entry
                    .path
                    .strip_prefix(target)
                    .map(|relative| relative.to_string_lossy().into_owned())
                    .unwrap_or_else(|_| entry.path.to_string_lossy().into_owned());
                match entry.reading.kind() {
                    Some(EntryKind::Directory) => stack.push(entry.path),
                    _ => leftovers.push(relative),
                }
            }
        }
        for leftover in leftovers {
            if !retained.contains(&leftover) {
                retained.push(leftover);
            }
        }
    }
    Ok(PayloadRemovalResult {
        removed,
        retained,
        directory_removed,
    })
}

/// What the removal of a job's own imported files, and nothing else, did.
#[derive(Debug, PartialEq, Eq)]
struct ImportedSourcesRemoval {
    removed: usize,
    /// Sources that no longer resolve inside the job directory; kept.
    displaced: Vec<std::path::PathBuf>,
    directory_removed: bool,
}

/// Removes only the files Scryer itself imported from `target`, a folder that
/// is not provably the job's own: each must still lie inside it as a regular
/// file of the size the import recorded. With `prune_parents`, the folders
/// that held them go too, up to `target`, while they are empty; `target`
/// itself goes only when it is empty.
///
/// A share that stops answering ends it with an error at that step, and
/// nothing further is removed. Probes per file: the location checks, one
/// fresh read, one removal; per pruned folder the same.
fn remove_imported_sources_blocking(
    target: &std::path::Path,
    sources: &[(std::path::PathBuf, Option<u64>)],
    protected_roots: &[String],
    prune_parents: bool,
) -> AppResult<ImportedSourcesRemoval> {
    let disk = Disk::process();
    let canonical_target = canonical_payload_directory(target)?;
    let mut removed = 0usize;
    let mut displaced = Vec::new();
    for (source, size) in sources {
        if !payload_file_location_is_verified(target, &canonical_target, source, protected_roots)? {
            displaced.push(source.clone());
            continue;
        }
        match disk.read_name_blocking(source) {
            Ok(read)
                if read.kind == EntryKind::File && size.is_none_or(|size| size == read.size) =>
            {
                remove_payload_file_blocking(source)?;
                removed += 1;
            }
            Ok(_) => continue,
            Err(fault) if fault.cause() == crate::disk::PathFaultCause::Missing => {}
            Err(fault) => return Err(payload_fault("inspect imported source", source, &fault)),
        }
        if !prune_parents {
            continue;
        }
        // Prune only this imported source's empty ancestors, stopping before
        // the job boundary or any retained entry.
        for directory in source.ancestors().skip(1) {
            if directory == target || !directory.starts_with(target) {
                break;
            }
            if !payload_file_location_is_verified(
                target,
                &canonical_target,
                directory,
                protected_roots,
            )? {
                break;
            }
            match disk.read_name_blocking(directory) {
                Ok(read) if read.kind == EntryKind::Directory => {}
                Err(fault) if share_left_unanswered(directory, fault.cause()) => {
                    return Err(payload_fault(
                        "inspect download payload directory",
                        directory,
                        &fault,
                    ));
                }
                _ => break,
            }
            if remove_empty_payload_folder_blocking(directory)? != Some(Removal::Removed) {
                break;
            }
        }
    }
    // Only ever an empty-directory removal; anything left keeps it.
    let directory_removed = remove_empty_payload_folder_blocking(target)? == Some(Removal::Removed);
    Ok(ImportedSourcesRemoval {
        removed,
        displaced,
        directory_removed,
    })
}

/// Checkpoint flag set once a native data-deletion request has actually been
/// sent (the client answered, even with an error). Written *after* the
/// request, unlike `native_remove_requested`, so a crash between the intent
/// checkpoint and the request cannot pass off entry absence as a completed
/// payload deletion.
pub(crate) const NATIVE_REMOVE_ATTEMPTED_KEY: &str = "native_remove_attempted";

fn verify_nzbget_cleanup_identity(
    download: &scryer_domain::CompletedDownload,
    download_id: Option<&scryer_domain::download_identity::DownloadId>,
    item_id: &str,
) -> AppResult<()> {
    if download.download_client_item_id != item_id
        || download
            .download_id
            .as_deref()
            .and_then(scryer_domain::download_identity::DownloadId::from_wire)
            .is_some_and(|id| Some(&id) != download_id)
    {
        return Err(AppError::validation_refused(
            crate::ImportReason::NzbgetCleanupIdentityChanged,
            "NZBGet cleanup identity changed",
        ));
    }
    Ok(())
}

/// NZBGet's current terminal metadata for this exact job, or an error while the
/// job is retained (non-terminal, warning, password hold, unreadable state),
/// absent, or re-identified. Cleanup must not proceed past an error here.
async fn revalidate_nzbget_cleanup_state(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    client_id: &str,
    item_id: &str,
) -> AppResult<crate::DownloadCleanupPayload> {
    let payload = app
        .services
        .integrations
        .download_client
        .get_cleanup_payload_for_source(client_id.trim(), "nzbget", item_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::ImportReason::NzbgetTerminalCleanupMetadataNotFound,
                "NZBGet terminal cleanup metadata is unavailable",
            )
        })?;
    verify_nzbget_cleanup_identity(&payload.download, canonical_download_id, item_id)?;
    Ok(payload)
}

/// Whether a repeating cleanup warning is due on this attempt: the first, then
/// one in every twelve, mirroring "terminal cleanup remains pending". Calls
/// outside a durable claim (manual import) always warn.
fn cleanup_retry_log_due(record: Option<&crate::DownloadCleanupRecord>) -> bool {
    record.is_none_or(|record| record.attempts <= 1 || record.attempts.is_multiple_of(12))
}

// NZBGet has no entry-only switch for the failed-history states that delete
// DestDir. The metadata comes from this attempt's single revalidated read
// (identity already checked there), even on checkpoint recovery, and the
// filesystem is inspected now: a recreated directory must never be deleted by
// an otherwise entry-only retry.
async fn verify_nzbget_entry_cleanup(payload: &crate::DownloadCleanupPayload) -> AppResult<()> {
    for path in &payload.native_delete_paths {
        let path = std::path::Path::new(path);
        let parent = path.parent().filter(|_| {
            path.is_absolute()
                && !path
                    .components()
                    .any(|part| matches!(part, std::path::Component::ParentDir))
        });
        let Some(parent) = parent else {
            return Err(AppError::validation_refused(crate::ImportReason::NzbgetNativeDeletionPathUnverified, "NZBGet native deletion path is unverified"));
        };
        let disk = Disk::process();
        match disk.read_name(path).await {
            Err(fault) if fault.cause() == crate::disk::PathFaultCause::Missing => {
                // A missing mount or parent is not evidence that its data is gone.
                if !disk
                    .fingerprint_followed(parent)
                    .await
                    .is_ok_and(|read| read.kind() == Some(EntryKind::Directory))
                {
                    return Err(AppError::validation_refused(
                        crate::ImportReason::NzbgetNativeDeletionParentUnavailable,
                        "NZBGet native deletion parent is unavailable",
                    ));
                }
            }
            _ => {
                return Err(AppError::validation_refused(crate::ImportReason::NzbgetHistoryRemovalWouldDeleteRetainedUnverifiedData, "NZBGet history removal would delete retained or unverified data"));
            }
        }
    }
    Ok(())
}

/// Host-side payload deletion. It runs whenever a payload is removed: the only
/// deletion for clients that cannot delete their own data (NZBGet, entry-only
/// torrent plugins), run before their entry is removed, and the backup for
/// those that can, run after the client was asked to delete its files.
/// `None` when no payload location is known for the job. Deletion is inventory-and-verify,
/// never a recursive wipe:
///
/// 1. The job directory must be provably this job's (named for the release
///    Scryer grabbed), or Scryer's own completed import record must place an
///    imported source file inside it (in which case only those imported files
///    are removed, nothing else).
/// 2. Its contents are inventoried (identity + content sample) and persisted on
///    the cleanup row before anything is deleted, restricted to payload classes.
/// 3. Each inventoried file is re-verified against that record immediately
///    before its own `remove_file`; anything else stays, and directories are
///    only removed once empty.
///
/// Operator path mappings are still honoured for remote-to-local translation
/// and, when a mapped root contains the payload, for the root-availability and
/// symlink-ancestor checks; they are no longer required to exist. Library and
/// recycle roots are refused outright.
#[expect(
    clippy::too_many_arguments,
    reason = "host payload deletion carries client identity, the cleanup row, NZBGet's revalidated state, and a stored plan"
)]
pub(crate) async fn remove_host_payload(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    record: Option<&crate::DownloadCleanupRecord>,
    revalidated_nzbget_download: Option<scryer_domain::CompletedDownload>,
    planned: Option<serde_json::Value>,
) -> AppResult<Option<HostPayloadCleanupReport>> {
    match run_host_payload_cleanup(
        app,
        canonical_download_id,
        client_id,
        client_type,
        download_client_item_id,
        record,
        revalidated_nzbget_download,
        planned,
        false,
    )
    .await?
    {
        Some(HostPayloadStep::Settled(report)) => {
            match report.found {
                HostPayloadFound::AlreadyGone => tracing::info!(
                    client_id,
                    client_type,
                    download_client_item_id,
                    path = %report.stored_checkpoint["target"],
                    "terminal download payload was already gone"
                ),
                HostPayloadFound::Present | HostPayloadFound::SettledEarlier => {}
            }
            Ok(Some(report))
        }
        Some(HostPayloadStep::Planned(_)) => Err(AppError::Repository(
            "host payload deletion stopped at its plan".into(),
        )),
        None => Ok(None),
    }
}

/// Plans the host backup deletion for a client about to delete the job
/// itself: resolves the payload location while the client still lists the
/// job and inventories it on the cleanup row, deleting nothing. The backup
/// then removes only what still matches that inventory, never content that
/// reappeared after the client's deletion. `None` when the client reports no
/// location for the job.
async fn plan_host_payload_backup(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    record: Option<&crate::DownloadCleanupRecord>,
) -> AppResult<Option<serde_json::Value>> {
    Ok(run_host_payload_cleanup(
        app,
        canonical_download_id,
        client_id,
        client_type,
        download_client_item_id,
        record,
        None,
        None,
        true,
    )
    .await?
    .map(|step| match step {
        HostPayloadStep::Planned(plan) => plan,
        HostPayloadStep::Settled(report) => report.stored_checkpoint,
    }))
}

/// Whether an import of this download read its files from a held share.
async fn imported_from_a_held_share(
    app: &AppUseCase,
    imports: &[ImportRecord],
    completed: &CompletedDownload,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
) -> AppResult<bool> {
    let from_a_share: Vec<ImportRecord> = imports
        .iter()
        .filter(|import| import_read_a_held_share(import, completed))
        .cloned()
        .collect();
    if from_a_share.is_empty() {
        return Ok(false);
    }
    Ok(
        !import_records_of_download(app, from_a_share, canonical_download_id)
            .await?
            .is_empty(),
    )
}

fn import_read_a_held_share(import: &ImportRecord, completed: &CompletedDownload) -> bool {
    if let Ok(request) =
        scryer_codec::json::from_str::<StoredCompletedImportRequestPayload>(&import.payload_json)
    {
        let origin = match request {
            StoredCompletedImportRequestPayload::Current(payload) => {
                payload.completed.dest_dir_origin
            }
            StoredCompletedImportRequestPayload::Legacy(completed) => completed.dest_dir_origin,
        };
        return match origin {
            DestDirOrigin::Client => false,
            DestDirOrigin::HeldShare | DestDirOrigin::Unknown => true,
        };
    }
    // A manual import keeps the files chosen and the folder they were chosen
    // from. A client that itself reports a path where shares appear is
    // cleaned up there as always.
    if is_where_shares_appear(std::path::Path::new(completed.dest_dir.trim())) {
        return false;
    }
    scryer_codec::json::from_str::<ManualImportRequestPayload>(&import.payload_json).is_ok_and(|request| {
        // Files unpacked from an archive no longer say where it was.
        (request.archive_workspace_root.is_some() && completed.output_share.is_some())
            || request
                .trusted_source_root
                .iter()
                .chain(request.files.iter().map(|file| &file.file_path))
                .any(|path| is_where_shares_appear(&stored_path_to_path_buf(path)))
    })
}

enum HostPayloadStep {
    /// The deletion plan, stored on the cleanup row; nothing was deleted.
    Planned(serde_json::Value),
    Settled(HostPayloadCleanupReport),
}

#[expect(
    clippy::too_many_arguments,
    reason = "host payload deletion carries client identity, the cleanup row, NZBGet's revalidated state, a stored plan, and the plan-only mode"
)]
async fn run_host_payload_cleanup(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    record: Option<&crate::DownloadCleanupRecord>,
    revalidated_nzbget_download: Option<scryer_domain::CompletedDownload>,
    planned: Option<serde_json::Value>,
    plan_only: bool,
) -> AppResult<Option<HostPayloadStep>> {
    let client_id = client_id.trim();
    if client_id.is_empty() {
        return Err(AppError::validation_refused(crate::ImportReason::DownloadClientPayloadCleanupRequiresConfiguredClientId, "download client payload cleanup requires a configured client id".to_string()));
    }

    // A cleanup claim/checkpoint can outlive a client retry. Revalidate NZBGet's
    // current terminal state before any filesystem step, including recovery.
    let current_nzbget_download = match (client_type == "nzbget", revalidated_nzbget_download) {
        (true, Some(download)) => Some(download),
        (true, None) => Some(
            revalidate_nzbget_cleanup_state(
                app,
                canonical_download_id,
                client_id,
                download_client_item_id,
            )
            .await?
            .download,
        ),
        (false, _) => None,
    };

    let saved = match planned {
        Some(planned) => Some(planned),
        None => record
            .and_then(|record| record.payload_checkpoint.as_deref())
            .map(scryer_codec::json::from_str::<serde_json::Value>)
            .transpose()
            .map_err(|error| {
                AppError::Repository(format!("invalid payload checkpoint: {error}"))
            })?,
    };
    if let Some(saved) = saved.as_ref()
        && saved
            .get("payload_removed")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
    {
        tracing::info!(
            client_id,
            client_type,
            download_client_item_id,
            "payload deletion already checkpointed; retrying entry operation only"
        );
        return Ok(Some(HostPayloadStep::Settled(HostPayloadCleanupReport {
            disposition: saved
                .get("disposition")
                .and_then(|value| <HostPayloadDisposition as serde::Deserialize>::deserialize(value).ok())
                .unwrap_or(HostPayloadDisposition::Removed),
            found: HostPayloadFound::SettledEarlier,
            filesystem_checkpoint: saved
                .get("filesystem_checkpoint")
                .and_then(serde_json::Value::as_str)
                .map(std::path::PathBuf::from),
            stored_checkpoint: saved.clone(),
        })));
    }

    let mut completed = if let Some(completed) = saved
        .as_ref()
        .and_then(|checkpoint| checkpoint.get("completed"))
        .and_then(|completed| <scryer_domain::CompletedDownload as serde::Deserialize>::deserialize(completed).ok())
    {
        completed
    } else if let Some(completed) = current_nzbget_download {
        completed
    } else {
        match app
            .services
            .integrations
            .download_client
            .get_cleanup_payload_for_source(client_id, client_type, download_client_item_id)
            .await?
        {
            Some(payload) => payload.download,
            None => return Ok(None),
        }
    };
    if client_type == "nzbget" {
        verify_nzbget_cleanup_identity(&completed, canonical_download_id, download_client_item_id)?;
    }
    let reported_completed = completed.clone();
    let config = app
        .services
        .integrations
        .download_client_configs
        .get_by_id(client_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::ImportReason::DownloadClientNotFound,
                format!("download client {client_id}"),
            )
        })?;
    let mappings = parse_download_client_remote_path_mappings(&config.config_json)?;
    let mapping = apply_remote_path_mappings_to_completed_download(&mut completed, &mappings);
    let location =
        crate::download_output_share::settle_cleanup_location(app, &mut completed, mapping)
            .await?
            .map_err(ShareCleanupRefusal::into_error)?;

    // Every import of this job, read once: which files came from here is
    // checked against it below.
    let share_missing = match location {
        HeldShareOutcome::Applied(_) | HeldShareOutcome::AlreadySettled => None,
        HeldShareOutcome::NotReported => Some(ShareCleanupRefusal::NotReported),
        HeldShareOutcome::Missed(miss) => Some(ShareCleanupRefusal::Unresolved(miss)),
    };
    let imports = if canonical_download_id.is_some() || share_missing.is_some() {
        let locator =
            crate::ClientJobLocator::new(Some(client_id), client_type, download_client_item_id);
        app.services
            .workflow
            .imports
            .list_imports_for_identities(&[locator])
            .await?
    } else {
        Vec::new()
    };
    // The client's own path is not where files imported from a share are, so
    // a folder there is not this download's to remove.
    if let Some(refusal) = share_missing
        && imported_from_a_held_share(app, &imports, &completed, canonical_download_id).await?
    {
        return Err(refusal.into_error());
    }
    // A location found on a share is kept in the plan, so a retry checks that
    // same folder. Any other plan keeps the row as the client reported it.
    let authoritative_completed = match completed.dest_dir_origin {
        DestDirOrigin::HeldShare => completed.clone(),
        DestDirOrigin::Client | DestDirOrigin::Unknown => reported_completed,
    };

    // Mapped roots translate paths and, when one contains the payload, add the
    // root-availability and symlink-ancestor checks. Deletion authority itself
    // comes from the per-file verification below, not from the roots.
    let roots = mappings
        .iter()
        .map(|mapping| {
            let root = mapping.local_root();
            let root = std::path::PathBuf::from(root.trim());
            if !root.is_absolute()
                || root == std::path::Path::new("/")
                || root
                    .components()
                    .any(|component| matches!(component, std::path::Component::ParentDir))
            {
                return Err(AppError::validation_refused(
                    crate::ImportReason::DownloadClientPathMappingUnusableLocalRoot,
                    format!(
                        "download client path mapping has an unusable local root: {}",
                        root.display()
                    ),
                ));
            }
            Ok(root)
        })
        .collect::<AppResult<Vec<_>>>()?;

    let target = std::path::PathBuf::from(completed.dest_dir.trim());
    if !target.is_absolute() {
        return Err(AppError::validation_refused(
            crate::ImportReason::DownloadClientPayloadPathInvalid,
            format!(
                "download client payload path must be absolute: {}",
                target.display()
            ),
        ));
    }
    if target
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
        || target.parent().is_none()
    {
        return Err(AppError::validation_refused(
            crate::ImportReason::PayloadPathUnsafe,
            format!(
                "download client payload path must not be a filesystem root or contain traversal: {}",
                target.display()
            ),
        ));
    }
    if roots.contains(&target) {
        return Err(AppError::validation_refused(
            crate::ImportReason::CleanupTargetIsOutputRoot,
            format!(
                "refusing to delete download client output root {}",
                target.display()
            ),
        ));
    }
    let containing_root = crate::fs_safety::most_specific_containing_root(&target, &roots);
    if let Some(root) = containing_root.as_deref() {
        let (root_target, root_choices) = (target.clone(), roots.clone());
        tokio::task::spawn_blocking(move || {
            crate::fs_safety::resolve_available_root_for_path(&root_target, &root_choices)
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!("payload root check task panicked: {error}"))
        })??;
        ensure_payload_target_parents_are_not_symlinks(root, &target).await?;
    }

    let library_roots = app.all_library_root_paths().await?;
    // Protection must fail closed when the configured recycle path cannot be
    // read. Display-oriented recycle configuration intentionally uses defaults
    // on read errors and is not suitable as deletion authority.
    let custom_recycle = app
        .read_setting_string_value_for_scope(
            crate::settings::keys::SETTINGS_SCOPE_MEDIA,
            crate::settings::keys::RECYCLE_BIN_PATH_KEY,
            None,
        )
        .await?;
    let mut recycle_roots: Vec<std::path::PathBuf> = library_roots
        .iter()
        .map(|root| std::path::Path::new(root).join(".scryer-recycle"))
        .collect();
    if let Some(path) = custom_recycle
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
    {
        recycle_roots.push(path.into());
    }
    if library_roots.is_empty() {
        recycle_roots.push("/tmp/.scryer-recycle".into());
    }
    let protected_roots: Vec<String> = library_roots
        .iter()
        .cloned()
        .chain(
            recycle_roots
                .iter()
                .map(|root| root.to_string_lossy().into_owned()),
        )
        .collect();
    // The path as reported and, when it resolves differently, the path as it
    // actually lands on disk: a symlinked job folder must not reach a library.
    let mut protected_candidates = vec![target.to_string_lossy().into_owned()];
    let disk = Disk::process();
    // A path on a share is its own real path, so there is nothing to resolve.
    if !is_where_shares_appear(&target)
        && let Ok(canonical) = disk.canonicalize(&target).await
        && canonical != target
    {
        protected_candidates.push(canonical.to_string_lossy().into_owned());
    }
    for candidate in &protected_candidates {
        if recycle_roots
            .iter()
            .any(|root| payload_overlaps_root(candidate, &root.to_string_lossy()))
        {
            return Err(AppError::validation_refused(
                crate::ImportReason::PayloadOverlapsRecycleRoot,
                "payload overlaps a recycle root",
            ));
        }
        if library_roots
            .iter()
            .any(|root| payload_overlaps_root(candidate, root))
        {
            return Err(AppError::validation_refused(
                crate::ImportReason::CleanupTargetOverlapsLibraryRoot,
                format!(
                    "refusing to delete download client payload {} because it overlaps a configured library root",
                    target.display()
                ),
            ));
        }
    }

    let checkpoint = containing_root.as_deref().map(|root| {
        host_payload_cleanup_checkpoint(
            root,
            client_id,
            client_type,
            download_client_item_id,
            &target,
        )
    });
    if let Some(checkpoint) = checkpoint.as_deref() {
        ensure_host_payload_cleanup_checkpoint(checkpoint).await?;
    }

    // Scryer's own completed import records for this canonical job: the files
    // it actually imported from this payload, with the sizes it verified.
    let mut imported_sources: Vec<(std::path::PathBuf, Option<u64>)> = Vec::new();
    // Whether one of them placed a disc's title and let the disc go.
    let mut disc_let_go = false;
    if let Some(download_id) = canonical_download_id {
        for import in imports {
            if import.status != ImportStatus::Completed
                || app
                    .services
                    .workflow
                    .imports
                    .canonical_download_id_for_import(&import.id)
                    .await?
                    != Some(*download_id)
            {
                continue;
            }
            disc_let_go |= crate::import_workflow::disc_import::disc_download_released(&import);
            let Some(result) = import
                .result_json
                .as_deref()
                .and_then(|json| scryer_codec::json::from_str::<serde_json::Value>(json).ok())
            else {
                continue;
            };
            if result.get("decision").and_then(|v| v.as_str()) != Some("imported") {
                continue;
            }
            if let Some(source) = result.get("source_path").and_then(|v| v.as_str()) {
                imported_sources.push((
                    std::path::PathBuf::from(source),
                    result
                        .get("file_size_bytes")
                        .and_then(serde_json::Value::as_i64)
                        .and_then(|size| u64::try_from(size).ok()),
                ));
            }
        }
    }

    // Host deletion failures are counted on the checkpoint, separately from
    // the row's claim count: seeding holds and client outages must not eat
    // the retry budget promised to a temporarily unavailable mount.
    let prior_failures = saved
        .as_ref()
        .and_then(|checkpoint| checkpoint.get("host_payload_failures").cloned());
    let persist_plan = |mut plan: serde_json::Value| {
        let prior_failures = prior_failures.clone();
        async move {
            if let Some(failures) = prior_failures {
                plan["host_payload_failures"] = failures;
            }
            if let Some(record) = record {
                app.services
                    .workflow
                    .download_submissions
                    .checkpoint_download_cleanup_payload(&record.download_id, &plan.to_string())
                    .await?;
            }
            AppResult::Ok(plan)
        }
    };

    let mut found = HostPayloadFound::Present;
    let mut disposition = match disk.read_name(&target).await {
        Ok(read) if matches!(read.kind, EntryKind::Symlink | EntryKind::File) => {
            // A single-file job: the client's path and name are not proof.
            // Require Scryer's persisted import result for this canonical job.
            if canonical_download_id.is_none() {
                return Err(AppError::validation_refused(crate::ImportReason::FilePayloadCleanupRequiresDurableJobOwnership, "file payload cleanup requires durable job ownership"));
            }
            if !imported_sources
                .iter()
                .any(|(source, _)| source.as_path() == target)
            {
                return Err(AppError::validation_refused(
                    crate::ImportReason::FilePayloadOwnershipUnverified,
                    "file payload ownership is unverified; retaining source and client entry",
                ));
            }
            // The import record names the path, not whatever occupies it now.
            // A file replaced since the import (a re-download into the same
            // name while cleanup waited on seeding or a retry) is not the one
            // Scryer imported: its recorded size must still match.
            let current_size = if read.kind == EntryKind::Symlink {
                if is_where_shares_appear(&target)
                    && imported_sources
                        .iter()
                        .any(|(source, size)| source.as_path() == target && size.is_some())
                {
                    // A share does not follow a link, so the size behind this
                    // one cannot be held to the import's: nothing is removed.
                    return Err(AppError::validation_refused(
                        crate::ImportReason::FilePayloadOwnershipUnverified,
                        "file payload is a link on a network share and cannot be verified; retaining source and client entry",
                    ));
                }
                disk.fingerprint_followed(&target)
                    .await
                    .ok()
                    .and_then(|resolved| resolved.len())
            } else {
                Some(read.size)
            };
            let size_matches = imported_sources.iter().any(|(source, size)| {
                source.as_path() == target
                    && match (*size, current_size) {
                        (Some(recorded), Some(current)) => recorded == current,
                        _ => true,
                    }
            });
            if !size_matches {
                return Err(AppError::validation_refused(
                    crate::ImportReason::FilePayloadChangedSinceImport,
                    "file payload changed since import; retaining source and client entry",
                ));
            }
            let plan = persist_plan(serde_json::json!({
                "completed": authoritative_completed, "payload_removed": false,
                "target": target,
            }))
            .await?;
            if plan_only {
                return Ok(Some(HostPayloadStep::Planned(plan)));
            }
            let remove_target = target.clone();
            tokio::task::spawn_blocking(move || remove_payload_file_blocking(&remove_target))
                .await
                .map_err(|error| {
                    AppError::Repository(format!("payload removal task panicked: {error}"))
                })??;
            HostPayloadDisposition::Removed
        }
        Ok(read) if read.kind == EntryKind::Directory => {
            // The release Scryer grabbed, from the durable cleanup row or the
            // submission it was copied from. Legacy jobs whose client-side id
            // is not a canonical Scryer id still have a submission for this
            // exact client/item locator.
            let mut source_title = match record {
                Some(record) => record.source_title.clone(),
                None => match canonical_download_id {
                    Some(id) => app
                        .services
                        .workflow
                        .download_submissions
                        .find_by_canonical_download_id(id)
                        .await?
                        .and_then(|submission| submission.source_title),
                    None => None,
                },
            };
            if source_title.is_none() {
                let locator = crate::ClientJobLocator::new(
                    Some(client_id),
                    client_type,
                    download_client_item_id,
                );
                source_title = app
                    .services
                    .workflow
                    .download_submissions
                    .list_for_client_items(&[locator])
                    .await?
                    .into_iter()
                    .filter_map(|submission| submission.source_title)
                    .next_back();
            }
            // A folder the client shares between downloads is never the job's.
            let name_matches_release = !matches!(
                completed.content,
                scryer_domain::DownloadContent::Shared
                    | scryer_domain::DownloadContent::Unsettled
            ) && target
                .file_name()
                .and_then(|name| name.to_str())
                .zip(source_title.as_deref())
                .is_some_and(|(name, title)| payload_directory_name_matches_release(name, title));
            let imported_here: Vec<&(std::path::PathBuf, Option<u64>)> = imported_sources
                .iter()
                .filter(|(source, _)| source.starts_with(&target) && source.as_path() != target)
                .collect();
            if name_matches_release {
                // The release's own job directory: inventory it once, then
                // delete only what re-verifies.
                let inventory = match saved
                    .as_ref()
                    .and_then(|checkpoint| checkpoint.get("inventory"))
                    .and_then(|value| <PayloadInventory as serde::Deserialize>::deserialize(value).ok())
                    .filter(|inventory| std::path::Path::new(&inventory.target) == target.as_path())
                {
                    Some(_) if plan_only => {
                        return Ok(saved.map(HostPayloadStep::Planned));
                    }
                    Some(inventory) => inventory,
                    None => {
                        let walk_target = target.clone();
                        let inventory = tokio::task::spawn_blocking(move || {
                            inventory_payload_directory_blocking(&walk_target, disc_let_go)
                        })
                        .await
                        .map_err(|error| {
                            AppError::Repository(format!(
                                "payload inventory task panicked: {error}"
                            ))
                        })??;
                        let plan = persist_plan(serde_json::json!({
                            "completed": authoritative_completed, "payload_removed": false,
                            "target": target, "inventory": inventory,
                        }))
                        .await?;
                        if plan_only {
                            return Ok(Some(HostPayloadStep::Planned(plan)));
                        }
                        inventory
                    }
                };
                let remove_target = target.clone();
                let remove_protected = protected_roots.clone();
                let result = tokio::task::spawn_blocking(move || {
                    remove_inventoried_payload_blocking(
                        &remove_target,
                        &inventory,
                        &remove_protected,
                    )
                })
                .await
                .map_err(|error| {
                    AppError::Repository(format!("payload removal task panicked: {error}"))
                })??;
                if result.directory_removed && result.retained.is_empty() {
                    tracing::info!(client_id, client_type, download_client_item_id,
                        path = %target.display(), removed = result.removed,
                        "terminal download payload removed");
                    HostPayloadDisposition::Removed
                } else {
                    tracing::warn!(client_id, client_type, download_client_item_id,
                        path = %target.display(), removed = result.removed,
                        retained = ?result.retained,
                        "terminal download payload partially retained: unrecognised or changed files were left in place");
                    HostPayloadDisposition::PartiallyRetained
                }
            } else if !imported_here.is_empty()
                || (client_type == "sabnzbd"
                    && imported_sources.iter().any(|(source, _)| source == &target))
            {
                // Not provably the job's own directory (a shared completed
                // folder, or a client-renamed duplicate). Remove only the files
                // Scryer itself imported from it, verified by size, and leave
                // everything else alone; remove directories only when empty.
                let plan = persist_plan(serde_json::json!({
                    "completed": authoritative_completed, "payload_removed": false,
                    "target": target,
                    "imported_sources": imported_here.iter().map(|(source, _)| source).collect::<Vec<_>>(),
                }))
                .await?;
                if plan_only {
                    return Ok(Some(HostPayloadStep::Planned(plan)));
                }
                let remove_target = target.clone();
                let remove_sources: Vec<_> = imported_here.into_iter().cloned().collect();
                let remove_protected = protected_roots.clone();
                let prune_parents = matches!(client_type, "sabnzbd" | "nzbget");
                let ImportedSourcesRemoval {
                    removed,
                    displaced,
                    directory_removed,
                } = tokio::task::spawn_blocking(move || {
                    remove_imported_sources_blocking(
                        &remove_target,
                        &remove_sources,
                        &remove_protected,
                        prune_parents,
                    )
                })
                .await
                .map_err(|error| {
                    AppError::Repository(format!("payload removal task panicked: {error}"))
                })??;
                for source in displaced {
                    tracing::warn!(client_id, client_type, download_client_item_id,
                        path = %source.display(),
                        "imported source no longer resolves inside the job directory; retained");
                }
                tracing::warn!(client_id, client_type, download_client_item_id,
                    path = %target.display(), removed, directory_removed,
                    "payload directory is not provably this job's; removed only Scryer's own imported files");
                if directory_removed {
                    HostPayloadDisposition::Removed
                } else {
                    HostPayloadDisposition::PartiallyRetained
                }
            } else {
                return Err(AppError::validation_refused(
                    crate::ImportReason::PayloadDirectoryOwnershipUnverified,
                    "payload directory ownership is unverified; refusing shared-directory deletion",
                ));
            }
        }
        Ok(_) => {
            return Err(AppError::validation_refused(crate::ImportReason::DownloadClientPayloadPathNotFileDirectorySymlink, format!(
                "download client payload path {} is not a file, directory, or symlink",
                target.display()
            )));
        }
        Err(fault) if fault.cause() == crate::disk::PathFaultCause::Missing => {
            if plan_only {
                // Nothing to inventory; the backup still confirms absence
                // and prunes empty job parents.
                let plan = persist_plan(serde_json::json!({
                    "completed": authoritative_completed, "payload_removed": false,
                    "target": target,
                }))
                .await?;
                return Ok(Some(HostPayloadStep::Planned(plan)));
            }
            found = HostPayloadFound::AlreadyGone;
            HostPayloadDisposition::Removed
        }
        Err(fault) => {
            return Err(payload_fault(
                "inspect download client payload",
                &target,
                &fault,
            ));
        }
    };
    if client_type == "sabnzbd"
        && canonical_download_id.is_some()
        && disposition == HostPayloadDisposition::Removed
        && let Some(source_title) = record.and_then(|record| record.source_title.as_deref())
    {
        let parent_target = target.clone();
        let parent_roots = roots.clone();
        let parent_protected = protected_roots.clone();
        let source_title = source_title.to_owned();
        let parent_removed = tokio::task::spawn_blocking(move || {
            remove_empty_sab_job_parents(
                &parent_target,
                &source_title,
                &parent_roots,
                &parent_protected,
            )
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!("empty job folder cleanup task panicked: {error}"))
        })??;
        if parent_removed == Some(false) {
            disposition = HostPayloadDisposition::PartiallyRetained;
        }
    }
    let stored_checkpoint = persist_plan(serde_json::json!({
        "completed": authoritative_completed, "payload_removed": true,
        "target": target, "disposition": disposition,
        "filesystem_checkpoint": checkpoint,
    }))
    .await?;
    Ok(Some(HostPayloadStep::Settled(HostPayloadCleanupReport {
        disposition,
        found,
        filesystem_checkpoint: checkpoint,
        stored_checkpoint,
    })))
}

/// Removes the job's own folder, and the folders in it that led to the
/// payload at `target`, once they are empty. `None` when no folder above the
/// payload is named for the release, `Some(false)` when one stays, and
/// `Some(true)` only when the job's folder is known to be gone.
///
/// Every reading here is a fresh one, links not followed: each gates a
/// removal and must see a link planted a moment ago.
fn remove_empty_sab_job_parents(
    target: &std::path::Path,
    source_title: &str,
    output_roots: &[std::path::PathBuf],
    protected_roots: &[String],
) -> AppResult<Option<bool>> {
    let parents: Vec<_> = target
        .ancestors()
        .skip(1)
        .take(PAYLOAD_INVENTORY_MAX_DEPTH)
        .collect();
    let Some(index) = parents.iter().position(|parent| {
        parent
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| payload_directory_name_matches_release(name, source_title))
    }) else {
        return Ok(None);
    };
    let job = parents[index];
    if output_roots.iter().any(|root| root.starts_with(job)) {
        return Ok(Some(false));
    }
    // Check ancestors up to the explicitly configured output root. System
    // aliases above that root (such as /var on macOS) do not change ownership.
    // Nothing above a share's own folder is on the share.
    let disk = Disk::process();
    let boundary = crate::fs_safety::most_specific_containing_root(job, output_roots)
        .or_else(|| disk.network_share_root_of(job));
    for parent in job.ancestors() {
        match disk.read_name_blocking(parent) {
            Ok(read) if read.kind == EntryKind::Directory => {}
            Err(fault)
                if fault.cause() == crate::disk::PathFaultCause::Missing && parent == job =>
            {
                return Ok(Some(true));
            }
            _ => return Ok(Some(false)),
        }
        if boundary.as_deref() == Some(parent) {
            break;
        }
    }
    let canonical = canonical_payload_directory(job)?;
    if protected_roots
        .iter()
        .any(|root| payload_overlaps_root(&canonical.to_string_lossy(), root))
    {
        return Ok(Some(false));
    }
    for directory in &parents[..=index] {
        if *directory != job
            && !payload_file_location_is_verified(job, &canonical, directory, protected_roots)?
        {
            return Ok(Some(false));
        }
        if disk
            .read_name_blocking(directory)
            .is_ok_and(|read| read.kind == EntryKind::Symlink)
        {
            return Ok(Some(false));
        }
        match disk.remove_blocking(directory, Remove::EmptyDir) {
            Ok(Removal::Removed) => {}
            Ok(Removal::AlreadyAbsent) if payload_is_gone_blocking(directory)? => {}
            Ok(Removal::AlreadyAbsent) => return Ok(Some(false)),
            Err(error) if error.reason() == reason::DISK_DIRECTORY_NOT_EMPTY => {
                return Ok(Some(false));
            }
            Err(error) => {
                // The payload is already gone; failing here would rerun the
                // same prune on every retry and never settle the cleanup row.
                tracing::warn!(
                    path = %directory.display(),
                    error = %error,
                    "failed to remove empty SAB job folder; retaining it"
                );
                return Ok(Some(false));
            }
        }
    }
    Ok(Some(true))
}

fn host_payload_cleanup_checkpoint(
    root: &std::path::Path,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    target: &std::path::Path,
) -> std::path::PathBuf {
    let mut hasher = blake3::Hasher::new();
    for value in [client_id, client_type, download_client_item_id] {
        hasher.update(value.as_bytes());
        hasher.update(&[0]);
    }
    hasher.update(target.to_string_lossy().as_bytes());
    root.join(format!(
        ".scryer-rtorrent-cleanup-{}",
        hasher.finalize().to_hex()
    ))
}

async fn ensure_host_payload_cleanup_checkpoint(checkpoint: &std::path::Path) -> AppResult<()> {
    let disk = Disk::process();
    match disk
        .create_dir(checkpoint, crate::disk::Parents::MustExist)
        .await
    {
        Ok(()) => Ok(()),
        Err(error) if error.reason() == reason::DISK_DESTINATION_EXISTS => {
            let reading = disk.uncached(checkpoint).await;
            let Some(kind) = reading.kind() else {
                return Err(AppError::Repository(format!(
                    "failed to inspect download client payload cleanup checkpoint {}: {}",
                    checkpoint.display(),
                    reading
                        .unknown_reason()
                        .unwrap_or(reason::DISK_PATH_MISSING)
                )));
            };
            if kind != EntryKind::Directory {
                return Err(AppError::validation_refused(crate::ImportReason::DownloadClientPayloadCleanupCheckpointNotDirectory, format!(
                    "download client payload cleanup checkpoint {} is not a directory",
                    checkpoint.display()
                )));
            }
            Ok(())
        }
        Err(error) => Err(AppError::Repository(format!(
            "failed to create download client payload cleanup checkpoint {}: {error}",
            checkpoint.display()
        ))),
    }
}

async fn clear_host_payload_cleanup_checkpoint(checkpoint: &std::path::Path) -> AppResult<()> {
    match Disk::process().remove(checkpoint, Remove::EmptyDir).await {
        Ok(_) => Ok(()),
        Err(error) => Err(AppError::Repository(format!(
            "failed to remove download client payload cleanup checkpoint {}: {error}",
            checkpoint.display()
        ))),
    }
}

/// Refuses a payload that lies behind a link below its output root. Each
/// folder on the way is read fresh, so a link planted a moment ago is seen.
async fn ensure_payload_target_parents_are_not_symlinks(
    root: &std::path::Path,
    target: &std::path::Path,
) -> AppResult<()> {
    let relative = target.strip_prefix(root).map_err(|_| {
        AppError::validation_refused(
            crate::ImportReason::DownloadClientPayloadPathOutsideOutputRoot,
            format!(
                "download client payload path {} is outside output root {}",
                target.display(),
                root.display()
            ),
        )
    })?;
    let mut parent = root.to_path_buf();
    for component in relative.components() {
        let std::path::Component::Normal(component) = component else {
            continue;
        };
        let candidate = parent.join(component);
        if candidate == target {
            break;
        }
        match Disk::process().read_name(&candidate).await {
            Ok(read) if read.kind == EntryKind::Symlink => {
                return Err(AppError::validation_refused(crate::ImportReason::DownloadClientPayloadPathTraversesSymlink, format!(
                    "download client payload path {} traverses symlink {}",
                    target.display(),
                    candidate.display()
                )));
            }
            Ok(_) => parent = candidate,
            Err(fault) if fault.cause() == crate::disk::PathFaultCause::Missing => {
                return Ok(());
            }
            Err(fault) => {
                return Err(payload_fault(
                    "inspect download client payload ancestor",
                    &candidate,
                    &fault,
                ));
            }
        }
    }
    Ok(())
}

/// `SeedGoalMetAction::StopSeeding`: leave the entry in the client but stop it
/// uploading.
///
/// Pause is the only stop control the download-client port exposes
/// (`DownloadControlAction::Pause` in the plugin SDK), and for a torrent that
/// has finished downloading, paused *is* stopped seeding. A failed pause
/// remains unresolved so a transient client outage does not discard the action.
/// A client that refuses the pause because it has no way to stop this entry
/// degrades to `Kept`: retrying can never succeed.
async fn stop_seeding_for_terminal_download(
    app: &AppUseCase,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    reason: crate::seeding_gate::SeedingGateReason,
) -> Option<SeedingReleaseAction> {
    let paused = if client_id.is_empty() {
        app.services
            .integrations
            .download_client
            .pause_queue_item(download_client_item_id)
            .await
    } else {
        app.services
            .integrations
            .download_client
            .pause_queue_item_for_client(client_id, download_client_item_id)
            .await
    };

    match paused {
        Ok(()) => {
            tracing::info!(
                client_id,
                client_type,
                download_client_item_id,
                reason = reason.code(),
                "seeding goal met; paused the torrent per profile policy"
            );
            Some(SeedingReleaseAction::Paused)
        }
        Err(error) if pause_is_unsupported(&error) => {
            tracing::info!(
                client_id,
                client_type,
                download_client_item_id,
                reason = reason.code(),
                error = %error,
                "seeding goal met but the client cannot pause this entry; keeping it"
            );
            Some(SeedingReleaseAction::Kept)
        }
        Err(error) => {
            tracing::warn!(
                client_id,
                client_type,
                download_client_item_id,
                reason = reason.code(),
                error = %error,
                "seeding goal met but pause failed; retaining cleanup for retry"
            );
            None
        }
    }
}

/// Whether a pause refusal says the client has no stop control for the entry,
/// as opposed to a failure that may clear on retry.
fn pause_is_unsupported(error: &AppError) -> bool {
    crate::torbox_refusal::TorboxRefusal::of_validation(error)
        == Some(crate::torbox_refusal::TorboxRefusal::ActionUnsupported)
}

fn skip_reason_for_import_check_code(
    code: crate::import_checks::ImportCheckCode,
) -> ImportSkipReason {
    match code {
        crate::import_checks::ImportCheckCode::DuplicateFile => ImportSkipReason::AlreadyImported,
        crate::import_checks::ImportCheckCode::InsufficientDiskSpace => ImportSkipReason::DiskFull,
        crate::import_checks::ImportCheckCode::StillUnpacking => {
            ImportSkipReason::DownloadInProgress
        }
        crate::import_checks::ImportCheckCode::InvalidExtension
        | crate::import_checks::ImportCheckCode::SampleFile
        | crate::import_checks::ImportCheckCode::SampleDirectory => {
            ImportSkipReason::PolicyMismatch
        }
    }
}

/// Whether any of the download files an import left unsettled is the
/// library file itself, told by the file importer's set-aside test in each
/// source's turn, stopping at the first that is. With the download's id, the
/// answer is written once for all of its imports. `None` when a test or the
/// write fails, so the cleanup keeps everything and tries again.
///
/// Probes: per file, those of the set-aside test (two renames of the
/// download's file, reads of each file, and a listing of the library file's
/// folder where file numbers cannot tell), and only on the cleanup that is
/// about to remove the download's data.
async fn settle_unsettled_library_files(
    app: &AppUseCase,
    download_id: Option<&scryer_domain::download_identity::DownloadId>,
    files: &[crate::UnsettledLibraryFile],
) -> Option<bool> {
    let mut same = false;
    let depth = app.resolve_verification_depth().await;
    for file in files {
        let source = file.source();
        let library_path = file.library();
        match app
            .services
            .workflow
            .file_importer
            .library_file_is_import_source(&source, &library_path, depth)
            .await
        {
            Ok(true) => {
                same = true;
                break;
            }
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(source = %source.display(), library_path = %library_path.display(),
                    error = %error,
                    "could not tell whether a library file is the download's file; cleanup deferred and nothing removed");
                return None;
            }
        }
    }
    if let Some(download_id) = download_id
        && let Err(error) = app
            .services
            .workflow
            .imports
            .settle_library_files_unsettled(download_id, same)
            .await
    {
        tracing::warn!(%download_id, error = %error,
            "could not record whether the download's file is the library file; cleanup deferred and nothing removed");
        return None;
    }
    Some(same)
}

/// The skip reason for a refused check. A duplicate of a cataloged library
/// file is already imported, and this run placed nothing: for a download, so
/// whether its file is that library file itself is settled before anything
/// records the skip, and before its client may remove it with its data.
async fn skip_reason_for_import_check_rejection(
    app: &AppUseCase,
    import_id: &str,
    completed: Option<&CompletedDownload>,
    code: crate::import_checks::ImportCheckCode,
    source_path: &Path,
    dest_path: &Path,
) -> AppResult<ImportSkipReason> {
    if code.is_duplicate_file() {
        let stored_dest_path = path_to_stored_string(dest_path);
        let cataloged = app
            .services
            .library
            .media_files
            .get_media_file_summary_by_path(&stored_dest_path)
            .await?
            .is_some();
        if !cataloged {
            return Ok(ImportSkipReason::DuplicateFile);
        }
        if completed.is_some()
            && settle_already_imported_source(app, import_id, source_path, dest_path).await?
                == crate::LibraryFileSameness::Unsettled
        {
            record_library_files_unsettled(
                app,
                import_id,
                &[crate::UnsettledLibraryFile::new(source_path, dest_path)],
            )
            .await?;
        }
    }
    Ok(skip_reason_for_import_check_code(code))
}

/// The guard a move import must hand to source removal, or `None` when the
/// source was renamed into place and nothing is left at its path, or when the
/// source is the library file and nothing may be removed.
fn move_import_source_cleanup_guard(
    file_result: &scryer_domain::ImportFileResult,
) -> AppResult<Option<scryer_domain::ImportSourceCleanupGuard>> {
    // The destination is the source's own entry: nothing was placed and
    // nothing is removed. That answer never comes with a guard or a copy.
    if file_result.source_disposition == scryer_domain::ImportSourceDisposition::IsLibraryFile {
        if file_result.source_cleanup.is_some() || file_result.verification.is_some() {
            return Err(AppError::Repository(format!(
                "move import of {} reported the library file together with a source cleanup or copy verification",
                file_result.source_path.display()
            )));
        }
        return Ok(None);
    }

    // The source itself was renamed into place: the move already happened.
    // Only that rename sets this disposition, and it never comes with a guard
    // or a copy to verify, so either one means the result cannot be trusted.
    if file_result.source_disposition == scryer_domain::ImportSourceDisposition::RenamedIntoPlace {
        if file_result.source_cleanup.is_some() || file_result.verification.is_some() {
            return Err(AppError::Repository(format!(
                "move import of {} reported a rename together with a source cleanup or copy verification",
                file_result.source_path.display()
            )));
        }
        return Ok(None);
    }

    // FR-044, at the application-level gate as well as inside the copy. The
    // importer already refuses to build a cleanup guard for a copy it could not
    // prove, so this is belt-and-braces — but source removal is irreversible,
    // and a guard that arrives next to a non-passing verification is a bug this
    // must not act on.
    if let Some(verification) = file_result.verification.as_ref()
        && !verification.permits_source_removal()
    {
        return Err(AppError::Repository(format!(
            "move import source cleanup blocked because the destination copy was not verified: {} ({})",
            file_result.dest_path.display(),
            verification.stamp(),
        )));
    }

    file_result.source_cleanup.clone().map(Some).ok_or_else(|| {
        AppError::Repository(format!(
            "move import did not return a source cleanup guard for {}",
            file_result.source_path.display()
        ))
    })
}

pub(crate) struct DeferredImportSourceCleanup {
    guard: scryer_domain::ImportSourceCleanupGuard,
    destination: PathBuf,
    completed: Option<CompletedDownload>,
}

tokio::task_local! {
    static DEFERRED_IMPORT_SOURCE_CLEANUP: std::cell::RefCell<Vec<DeferredImportSourceCleanup>>;
}

async fn collect_deferred_import_source_cleanup<T>(
    operation: impl std::future::Future<Output = T>,
) -> (T, Vec<DeferredImportSourceCleanup>) {
    DEFERRED_IMPORT_SOURCE_CLEANUP
        .scope(std::cell::RefCell::new(Vec::new()), async {
            let result = operation.await;
            let cleanups = DEFERRED_IMPORT_SOURCE_CLEANUP.with(|pending| pending.take());
            (result, cleanups)
        })
        .await
}

pub(crate) fn defer_import_source_cleanup(
    guard: &scryer_domain::ImportSourceCleanupGuard,
    destination: &Path,
    completed: Option<&CompletedDownload>,
) -> bool {
    DEFERRED_IMPORT_SOURCE_CLEANUP
        .try_with(|pending| {
            pending.borrow_mut().push(DeferredImportSourceCleanup {
                guard: guard.clone(),
                destination: destination.to_path_buf(),
                completed: completed.cloned(),
            });
        })
        .is_ok()
}

/// The failure of a deferred source cleanup that must reach the operator
/// as an import needing reconciliation, with its reason, rather than as a
/// hold an operator may release: a source set aside that could not be put
/// back, or, where the import holds its sources (`holds_sources`), a cleanup
/// that could not tell whether the destination names the source. Releasing
/// such a hold would let the download client's removal take the library
/// file with the download. `None` for any other failure.
fn deferred_cleanup_needing_reconciliation(
    error: &AppError,
    holds_sources: bool,
) -> Option<AppError> {
    if error.requires_manual_reconciliation() {
        return Some(error.clone());
    }
    let reason = error.reason()?;
    (holds_sources && crate::ImportReason::of(error) == Some(crate::ImportReason::DestinationAliasUnknown)).then(
        || AppError::ManualReconciliationRefused {
            message: error.to_string(),
            reason,
            facts: error.refusal_facts().to_vec(),
        },
    )
}

/// The deferred source cleanups of one import, in order. A failure that
/// needs reconciliation ([`deferred_cleanup_needing_reconciliation`]) comes
/// back as [`DeferredCleanupFailure::NeedsReconciliation`], to be raised.
/// Any other is [`DeferredCleanupFailure::Held`] where the import holds its
/// sources (`holds_sources`), which leaves them held, and
/// [`DeferredCleanupFailure::Failed`] where it does not.
async fn complete_deferred_import_source_cleanup(
    app: &AppUseCase,
    import_id: &str,
    pending: Vec<DeferredImportSourceCleanup>,
    holds_sources: bool,
) -> Result<(), DeferredCleanupFailure> {
    run_deferred_import_source_cleanups(app, import_id, pending)
        .await
        .map_err(
            |error| match deferred_cleanup_needing_reconciliation(&error, holds_sources) {
                Some(escalated) => DeferredCleanupFailure::NeedsReconciliation(escalated),
                None if holds_sources => DeferredCleanupFailure::Held(error),
                None => DeferredCleanupFailure::Failed(error),
            },
        )
}

/// How a deferred source cleanup failed.
#[derive(Debug)]
enum DeferredCleanupFailure {
    /// The import must end needing reconciliation with this error; no hold
    /// is recorded for it.
    NeedsReconciliation(AppError),
    /// The sources stay held, and the hold may be released.
    Held(AppError),
    /// The import holds no sources, so nothing is held: the attempt ends
    /// failed with this error and is retried as any failed import is, but it
    /// is recorded pending, never as a failed import, since its files are
    /// placed and cataloged. A re-run finds the placed file already imported
    /// and, before the download may be removed with its data, settles
    /// whether its file is that file.
    Failed(AppError),
}

async fn run_deferred_import_source_cleanups(
    app: &AppUseCase,
    import_id: &str,
    pending: Vec<DeferredImportSourceCleanup>,
) -> AppResult<()> {
    for cleanup in pending {
        let source = cleanup.guard.source_path.clone();
        let removed = finalize_deferred_import_source_cleanup(
            app,
            Some(cleanup.guard),
            &cleanup.destination,
            cleanup.completed.as_ref(),
        )
        .await;
        match removed {
            Ok(()) => {}
            // The cleanup found the library file is the source's own entry:
            // the source is the library file, so nothing is removed and the
            // import is done. A download client's removal then takes its
            // entry only; with no client, nothing else reaches the file.
            Err(error)
                if crate::ImportReason::of(&error) == Some(crate::ImportReason::DestinationIsSource) =>
            {
                if cleanup.completed.is_some() {
                    record_library_file_for_download(app, import_id, &source, &cleanup.destination)
                        .await?;
                }
                tracing::info!(
                    import_id,
                    source = %source.display(),
                    destination = %cleanup.destination.display(),
                    "import source is the library file; nothing removed"
                );
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

async fn finalize_import_source_cleanup(
    app: &AppUseCase,
    import_mode: scryer_domain::ImportMode,
    file_result: &scryer_domain::ImportFileResult,
    final_dest_path: &Path,
    completed: Option<&scryer_domain::CompletedDownload>,
) -> AppResult<scryer_domain::ImportStrategy> {
    if import_mode != scryer_domain::ImportMode::Move {
        return Ok(file_result.strategy);
    }

    let Some(guard) = move_import_source_cleanup_guard(file_result)? else {
        return Ok(scryer_domain::ImportStrategy::Move);
    };
    if defer_import_source_cleanup(&guard, final_dest_path, completed) {
        return Ok(scryer_domain::ImportStrategy::Move);
    }

    if let Some(verification) = file_result.verification.as_ref() {
        // FR-043: the applied depth is recorded wherever the import surface can
        // carry it today. Activity stamping is a later package; the fact is
        // already persisted on the media file (migration 0205).
        tracing::info!(
            dest_path = %file_result.dest_path.display(),
            verification = %verification.stamp(),
            bytes = file_result.size_bytes,
            "verified import copy before removing the source"
        );
    }

    let execution_context = crate::ImportFileExecutionContext::new(
        completed.map_or("", |item| item.client_id.as_str()),
        completed.map_or("", |item| item.client_type.as_str()),
    );
    app.services
        .workflow
        .file_importer
        .remove_import_source_after_verified_import_with_context(
            guard,
            final_dest_path,
            &execution_context,
        )
        .await?;

    Ok(scryer_domain::ImportStrategy::Move)
}

async fn finalize_deferred_import_source_cleanup(
    app: &AppUseCase,
    source_cleanup: Option<scryer_domain::ImportSourceCleanupGuard>,
    final_dest_path: &Path,
    completed: Option<&scryer_domain::CompletedDownload>,
) -> AppResult<()> {
    let Some(guard) = source_cleanup else {
        return Ok(());
    };
    if defer_import_source_cleanup(&guard, final_dest_path, completed) {
        return Ok(());
    }
    let execution_context = crate::ImportFileExecutionContext::new(
        completed.map_or("", |item| item.client_id.as_str()),
        completed.map_or("", |item| item.client_type.as_str()),
    );
    app.services
        .workflow
        .file_importer
        .remove_import_source_after_verified_import_with_context(
            guard,
            final_dest_path,
            &execution_context,
        )
        .await
}
/// Sonarr's phase rule, not an error-string catalogue: an import that was
/// approved but failed while *executing* (`ImportDecision::Failed` — locked or
/// still-growing files, IO, network shares, DB hiccups) is transient by
/// construction and is re-attempted automatically at a capped cadence.
/// Decision-phase outcomes (rejections, policy skips, unmatched identity) are
/// permanent and stay blocked for review. Two exceptions in each direction:
/// a password-protected archive can never succeed without operator input, and
/// disk-full / permission-denied skips are environmental and clear on their own.
/// Source-change races carry their own skip reasons, regardless of wording.
/// A source whose read was refused for a cause only the operator can change
/// (access, sign-in, a share that does not exist) is never re-attempted.
pub(crate) fn completed_import_result_is_retryable(result: &ImportResult) -> bool {
    // Its files are placed; only the removal of their sources is left, and
    // that is retried whatever else the attempt says.
    if result.source_cleanup_failed {
        return true;
    }
    // The source refused in a way no wait changes: the operator settles it.
    if result
        .source_fault
        .is_some_and(scryer_domain::ImportSourceFault::needs_operator)
    {
        return false;
    }
    match result.decision {
        ImportDecision::Failed => !matches!(
            result.skip_reason,
            Some(
                ImportSkipReason::PasswordRequired
                    | ImportSkipReason::ArchiveExtractionPluginRequired
                    | ImportSkipReason::ArchiveExtractionTimedOut
                    | ImportSkipReason::ArchiveExtractionBlocked
                    | ImportSkipReason::TitleFolderConflict
            )
        ),
        // A post-download rule outcome is a decision, never a transient
        // execution failure. Its message quotes operator-authored rule names
        // and rule source, so the message allowlist must not be consulted.
        _ if result.skip_reason == Some(ImportSkipReason::PostDownloadRuleBlocked) => false,
        // Unwanted executables are a verdict on the download's contents, and
        // the message quotes a file name from the download.
        _ if result.skip_reason == Some(ImportSkipReason::UnwantedExecutables) => false,
        _ => {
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
    }
}

fn completed_import_status_for_result(
    result: &ImportResult,
    fallback_status: ImportStatus,
) -> ImportStatus {
    if result.skip_reason == Some(ImportSkipReason::NoVideoFiles)
        || completed_import_result_is_retryable(result)
    {
        ImportStatus::Pending
    } else {
        fallback_status
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod move_import_source_cleanup_gate_tests {
    use super::move_import_source_cleanup_guard;
    use scryer_domain::{
        ImportContentProof, ImportDestinationDisposition, ImportFileIdentity, ImportFileResult,
        ImportSourceCleanupGuard, ImportSourceDisposition, ImportSourceIdentity,
        ImportSourceIdentityKind, ImportStrategy,
    };
    use std::path::PathBuf;

    #[test]
    fn sab_cleanup_empty_parent_preserves_output_library_and_recycle_roots() {
        let root = tempfile::tempdir().unwrap();
        let root_path = root.path().canonicalize().unwrap();
        let job = root_path.join("Fixture.Release");
        std::fs::create_dir(&job).unwrap();
        let leaf = job.join("missing.mkv");
        assert_eq!(
            super::remove_empty_sab_job_parents(
                &leaf,
                "Fixture.Release",
                std::slice::from_ref(&job),
                &[]
            )
            .unwrap(),
            Some(false)
        );
        for protected in [
            job.clone(),
            job.join("library"),
            job.join(".scryer-recycle"),
        ] {
            assert_eq!(
                super::remove_empty_sab_job_parents(
                    &leaf,
                    "Fixture.Release",
                    std::slice::from_ref(&root_path),
                    &[protected.display().to_string()]
                )
                .unwrap(),
                Some(false)
            );
            assert!(job.is_dir());
        }
        assert_eq!(
            super::remove_empty_sab_job_parents(
                &leaf,
                "Other.Release",
                std::slice::from_ref(&root_path),
                &[]
            )
            .unwrap(),
            None
        );
        assert!(job.is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn sab_cleanup_empty_parent_never_follows_a_job_symlink() {
        let root = tempfile::tempdir().unwrap();
        let root_path = root.path().canonicalize().unwrap();
        let real = root_path.join("unrelated");
        std::fs::create_dir(&real).unwrap();
        let job = root_path.join("Fixture.Release");
        std::os::unix::fs::symlink(&real, &job).unwrap();
        assert_eq!(
            super::remove_empty_sab_job_parents(
                &job.join("missing.mkv"),
                "Fixture.Release",
                std::slice::from_ref(&root_path),
                &[]
            )
            .unwrap(),
            Some(false)
        );
        assert!(real.is_dir());
        assert!(job.is_symlink());
    }

    #[cfg(unix)]
    #[test]
    fn sab_cleanup_empty_parent_retains_job_when_removal_fails() {
        use std::os::unix::fs::PermissionsExt;
        if std::env::var("USER").as_deref() == Ok("root") {
            return;
        }
        let root = tempfile::tempdir().unwrap();
        let root_path = root.path().canonicalize().unwrap();
        let locked = root_path.join("locked");
        std::fs::create_dir(&locked).unwrap();
        let job = locked.join("Fixture.Release");
        std::fs::create_dir(&job).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
        let result = super::remove_empty_sab_job_parents(
            &job.join("missing.mkv"),
            "Fixture.Release",
            std::slice::from_ref(&root_path),
            &[],
        );
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(result.unwrap(), Some(false));
        assert!(job.is_dir());
    }

    fn proof() -> ImportContentProof {
        ImportContentProof {
            size_bytes: 23,
            sample_bytes: 23,
            sample_blake3: "synthetic".to_string(),
        }
    }

    fn guard() -> ImportSourceCleanupGuard {
        ImportSourceCleanupGuard {
            source_path: PathBuf::from("/downloads/Synthetic.Show.S01E01.mkv"),
            dest_path: PathBuf::from("/library/Synthetic Show/Season 01/S01E01.mkv"),
            size_bytes: 23,
            source_identity: ImportSourceIdentity {
                file: ImportFileIdentity {
                    len: 23,
                    modified: None,
                    #[cfg(unix)]
                    dev: 1,
                    #[cfg(unix)]
                    ino: 2,
                },
                kind: ImportSourceIdentityKind::Regular,
            },
            source_proof: Some(proof()),
            dest_proof: Some(proof()),
            depth: None,
            adopted_destination_mark: None,
        }
    }

    /// A deferred cleanup refusal that waits for an operator, such as a source
    /// left at its set-aside name, ends the import needing reconciliation
    /// with its reason. One that could not tell whether the destination
    /// names the source does too where the import holds its sources, since
    /// its hold could be released; where it holds none, the import fails and
    /// is retried, as on any other cleanup failure.
    #[test]
    fn a_deferred_cleanup_refusal_needs_reconciliation_and_keeps_its_reason() {
        use crate::AppError;

        for refused in [
            AppError::ManualReconciliationRefused {
                message: "the destination is the source".into(),
                reason: crate::ImportReason::DestinationIsSource.code(),
                facts: Vec::new(),
            },
            AppError::ManualReconciliationRefused {
                message: "the source was left at its set-aside name".into(),
                reason: crate::ImportReason::DestinationAliasUnknown.code(),
                facts: Vec::new(),
            },
        ] {
            for holds_sources in [true, false] {
                let raised =
                    super::deferred_cleanup_needing_reconciliation(&refused, holds_sources)
                        .expect("raised, not held");
                assert!(raised.requires_manual_reconciliation());
                assert_eq!(raised.reason(), refused.reason());
            }
        }

        let unknown = AppError::RepositoryFailed {
            message: "could not tell".into(),
            reason: crate::ImportReason::DestinationAliasUnknown.code(),
        };
        let raised = super::deferred_cleanup_needing_reconciliation(&unknown, true)
            .expect("a hold that could be released is raised instead");
        assert!(raised.requires_manual_reconciliation());
        assert_eq!(crate::ImportReason::of(&raised), Some(crate::ImportReason::DestinationAliasUnknown));
        assert!(super::deferred_cleanup_needing_reconciliation(&unknown, false).is_none());

        for held in [
            AppError::Repository("the source could not be removed".into()),
            AppError::RepositoryFailed {
                message: "the source could not be removed".into(),
                reason: crate::ImportReason::PermissionDenied.code(),
            },
        ] {
            for holds_sources in [true, false] {
                assert!(
                    super::deferred_cleanup_needing_reconciliation(&held, holds_sources).is_none(),
                    "{held:?}"
                );
            }
        }
    }

    #[tokio::test]
    async fn source_removal_is_deferred_until_the_sidecar_workflow_releases_it() {
        let cleanup = guard();
        assert!(!super::defer_import_source_cleanup(
            &cleanup,
            &cleanup.dest_path,
            None
        ));
        let (_, pending) = super::collect_deferred_import_source_cleanup(async {
            assert!(super::defer_import_source_cleanup(
                &cleanup,
                &cleanup.dest_path,
                None
            ));
        })
        .await;
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].guard.source_path, cleanup.source_path);
        assert_eq!(pending[0].destination, cleanup.dest_path);
        // Abandoning this collection performs no removal; the workflow can
        // retain sources when subtitle delivery fails or gets cancelled.
        drop(pending);
        assert!(!super::defer_import_source_cleanup(
            &cleanup,
            &cleanup.dest_path,
            None
        ));
    }

    fn result(
        source_disposition: ImportSourceDisposition,
        source_cleanup: Option<ImportSourceCleanupGuard>,
    ) -> ImportFileResult {
        ImportFileResult {
            strategy: ImportStrategy::Move,
            source_path: PathBuf::from("/downloads/Synthetic.Show.S01E01.mkv"),
            dest_path: PathBuf::from("/library/Synthetic Show/Season 01/S01E01.mkv"),
            size_bytes: 23,
            destination_disposition: ImportDestinationDisposition::Created,
            source_disposition,
            source_cleanup,
            verification: None,
            library_file_unsettled: false,
            link_fallback: None,
        }
    }

    #[test]
    fn a_renamed_source_needs_no_cleanup_guard() {
        let guard = move_import_source_cleanup_guard(&result(
            ImportSourceDisposition::RenamedIntoPlace,
            None,
        ))
        .expect("a rename completes the move");
        assert!(guard.is_none(), "nothing is left at the source to remove");
    }

    #[test]
    fn a_retained_source_without_a_guard_is_still_refused() {
        let error =
            move_import_source_cleanup_guard(&result(ImportSourceDisposition::Retained, None))
                .expect_err("a retained source must come with its guard");
        assert!(
            error
                .to_string()
                .contains("did not return a source cleanup guard"),
            "{error}"
        );
    }

    #[test]
    fn a_retained_source_hands_its_guard_to_removal() {
        let returned = move_import_source_cleanup_guard(&result(
            ImportSourceDisposition::Retained,
            Some(guard()),
        ))
        .expect("guarded move");
        assert_eq!(
            returned.map(|guard| guard.source_path),
            Some(PathBuf::from("/downloads/Synthetic.Show.S01E01.mkv"))
        );
    }

    #[test]
    fn a_rename_that_also_carries_a_guard_is_refused() {
        move_import_source_cleanup_guard(&result(
            ImportSourceDisposition::RenamedIntoPlace,
            Some(guard()),
        ))
        .expect_err("a rename never builds a guard, so this result is inconsistent");
    }

    #[test]
    fn payload_cleanup_removes_verified_media_and_preserves_unknown_or_changed_files() {
        let directory = tempfile::tempdir().expect("tempdir");
        for name in ["Movie.mkv", "Episode.MKV_", "changed.mkv", "notes.unknown"] {
            std::fs::write(directory.path().join(name), b"synthetic payload").expect("fixture");
        }
        let inventory = super::inventory_payload_directory_blocking(directory.path(), false)
            .expect("inventory");
        assert_eq!(inventory.entries.len(), 3);
        assert_eq!(inventory.retained, ["notes.unknown"]);
        // A different length makes the proof mismatch independent of timestamp resolution.
        std::fs::write(directory.path().join("changed.mkv"), b"replacement")
            .expect("change fixture");
        let removed = super::remove_inventoried_payload_blocking(directory.path(), &inventory, &[])
            .expect("remove verified payload");
        assert_eq!(removed.removed, 2);
        assert!(!removed.directory_removed);
        for name in ["Movie.mkv", "Episode.MKV_"] {
            assert!(!directory.path().join(name).exists());
        }
        assert_eq!(
            std::fs::read(directory.path().join("changed.mkv")).unwrap(),
            b"replacement"
        );
        assert_eq!(
            std::fs::read(directory.path().join("notes.unknown")).unwrap(),
            b"synthetic payload"
        );
    }

    /// Puts `bytes` at `path` as a new file the volume numbers anew, with
    /// `path`'s modification time.
    fn renumber_keeping_time(path: &std::path::Path, bytes: &[u8]) {
        let modified = std::fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .expect("fixture time");
        let twin = path.with_extension("twin");
        std::fs::write(&twin, bytes).expect("write twin");
        std::fs::File::options()
            .write(true)
            .open(&twin)
            .and_then(|file| file.set_modified(modified))
            .expect("keep the recorded time");
        std::fs::rename(&twin, path).expect("renumber");
    }

    /// An inventoried file the volume gives a new number, with its recorded
    /// length and time, still fits its record and is removed; one rewritten
    /// in place keeps itself and its folder, as does a file Scryer does not
    /// know. New inventories carry the disk service's record and no sample.
    #[test]
    fn payload_cleanup_removes_a_renumbered_file_and_keeps_a_rewritten_one() {
        let directory = tempfile::tempdir().expect("tempdir");
        let renumbered = directory.path().join("Movie.mkv");
        let rewritten = directory.path().join("Movie.nfo");
        let unknown = directory.path().join("notes.unknown");
        std::fs::write(&renumbered, b"synthetic payload").expect("fixture");
        std::fs::write(&rewritten, b"synthetic sidecar").expect("fixture");
        std::fs::write(&unknown, b"keep me").expect("fixture");
        let inventory = super::inventory_payload_directory_blocking(directory.path(), false)
            .expect("inventory");
        assert_eq!(inventory.entries.len(), 2);
        for entry in &inventory.entries {
            assert!(
                entry.record.is_some() && entry.earlier.is_none(),
                "{entry:?}"
            );
        }
        let stored = serde_json::to_value(&inventory).expect("inventory serializes");
        let reloaded: super::PayloadInventory =
            serde_json::from_value(stored).expect("the inventory loads");
        assert_eq!(reloaded, inventory);

        renumber_keeping_time(&renumbered, b"synthetic payload");
        std::fs::write(&rewritten, b"other sidecar text").expect("rewrite");

        let removed = super::remove_inventoried_payload_blocking(directory.path(), &reloaded, &[])
            .expect("remove verified payload");
        assert_eq!(removed.removed, 1);
        assert!(!removed.directory_removed);
        assert!(!renumbered.exists());
        assert_eq!(std::fs::read(&rewritten).unwrap(), b"other sidecar text");
        assert_eq!(std::fs::read(&unknown).unwrap(), b"keep me");
    }

    /// An inventory an earlier build wrote, with length, time, content sample
    /// and file numbers per entry, still loads and is honoured: a renumbered
    /// file of the recorded bytes and time is removed, its numbers not read,
    /// and a file rewritten in place is kept.
    #[test]
    fn payload_cleanup_honours_an_inventory_an_earlier_build_wrote() {
        let directory = tempfile::tempdir().expect("tempdir");
        let renumbered = directory.path().join("Movie.mkv");
        let rewritten = directory.path().join("Movie.nfo");
        std::fs::write(&renumbered, b"synthetic payload").expect("fixture");
        std::fs::write(&rewritten, b"synthetic sidecar").expect("fixture");
        let earlier_entry = |path: &std::path::Path| {
            let metadata = std::fs::metadata(path).expect("fixture");
            // Fixtures shorter than both windows: that build hashed them whole.
            let bytes = std::fs::read(path).expect("fixture");
            assert!(bytes.len() as u64 <= 2 * crate::disk::LEGACY_PAYLOAD_SAMPLE_BYTES);
            let (sample_bytes, sample_blake3) = (
                bytes.len() as u64,
                blake3::hash(&bytes).to_hex().to_string(),
            );
            serde_json::json!({
                "path": path.file_name().unwrap().to_string_lossy(),
                "len": metadata.len(),
                "modified_unix_nanos": super::unix_nanos(metadata.modified().ok()),
                "sample_bytes": sample_bytes,
                "sample_blake3": sample_blake3,
                "dev": 4_242_u64,
                "ino": 9_191_u64,
            })
        };
        let stored = serde_json::json!({
            "target": directory.path().to_string_lossy(),
            "entries": [earlier_entry(&renumbered), earlier_entry(&rewritten)],
            "retained": [],
            "directories": [],
        });
        let earlier: super::PayloadInventory =
            serde_json::from_value(stored).expect("an earlier inventory loads");
        assert_eq!(earlier.entries.len(), 2);
        for entry in &earlier.entries {
            assert!(
                entry.record.is_none() && entry.earlier.is_some(),
                "{entry:?}"
            );
        }

        renumber_keeping_time(&renumbered, b"synthetic payload");
        std::fs::write(&rewritten, b"other sidecar text").expect("rewrite");

        let removed = super::remove_inventoried_payload_blocking(directory.path(), &earlier, &[])
            .expect("remove verified payload");
        assert_eq!(removed.removed, 1);
        assert!(!removed.directory_removed);
        assert!(!renumbered.exists());
        assert_eq!(std::fs::read(&rewritten).unwrap(), b"other sidecar text");
    }

    #[test]
    fn newly_registered_media_suffixes_are_never_payload_cleanup_targets() {
        // Cleanup keeps the release-0.22.0 scope: suffixes the registry added
        // for import stay on disk, each retaining only itself.
        let directory = tempfile::tempdir().unwrap();
        let added = [
            "Movie.ogm",
            "Movie.xvid",
            "Movie.wtv",
            "Movie.mts",
            "Movie.ogg",
            "Movie.dat",
            "Movie.bin",
            "Movie.img",
            "Movie.nrg",
            "VIDEO_TS.ifo",
            "Movie.asx",
            "Movie.wpl",
        ];
        for name in added.iter().chain(["Movie.mkv", "Movie.nfo"].iter()) {
            std::fs::write(directory.path().join(name), b"synthetic payload").unwrap();
        }
        let inventory =
            super::inventory_payload_directory_blocking(directory.path(), false).unwrap();
        let mut retained = inventory.retained.clone();
        retained.sort();
        let mut expected = added.map(str::to_owned).to_vec();
        expected.sort();
        assert_eq!(retained, expected);
        let result =
            super::remove_inventoried_payload_blocking(directory.path(), &inventory, &[]).unwrap();
        assert_eq!(result.removed, 2);
        assert!(!result.directory_removed);
        for name in added {
            assert_eq!(
                std::fs::read(directory.path().join(name)).unwrap(),
                b"synthetic payload",
                "{name}"
            );
        }
        assert!(!directory.path().join("Movie.mkv").exists());
        assert!(!directory.path().join("Movie.nfo").exists());
    }

    #[test]
    fn imported_disc_image_payload_is_cleaned_as_before() {
        let directory = tempfile::tempdir().unwrap();
        for name in ["Movie.iso", "Movie.nfo"] {
            std::fs::write(directory.path().join(name), b"synthetic payload").unwrap();
        }
        let inventory =
            super::inventory_payload_directory_blocking(directory.path(), false).unwrap();
        assert!(inventory.retained.is_empty());
        let result =
            super::remove_inventoried_payload_blocking(directory.path(), &inventory, &[]).unwrap();
        assert_eq!(result.removed, 2);
        assert!(result.directory_removed);
    }

    /// A disc download that was let go loses its whole disc folder, whatever
    /// the types of the disc's own files. A file beside the disc's parts that
    /// is no release file stays, and so does a folder of that name that is
    /// not part of a disc.
    #[test]
    fn a_disc_let_go_is_cleaned_with_the_parts_of_its_disc_folder_only() {
        let parts = [
            "BDMV/index.bdmv",
            "BDMV/PLAYLIST/00800.mpls",
            "BDMV/CLIPINF/00010.clpi",
            "BDMV/STREAM/00010.m2ts",
            "BDMV/BACKUP/PLAYLIST/00800.mpls",
            "BDMV/META/DL/bdmt_eng.xml",
            "BDMV/JAR/00000.jar",
            "CERTIFICATE/id.bdmv",
            "ANY!/ANYDVD.cci",
            "disc.inf",
            "Extras/interview.mkv",
        ];
        let strangers = ["notes.unknown", "Other/CERTIFICATE/id.bdmv"];
        for (disc_let_go, with_strangers) in [(true, false), (true, true), (false, false)] {
            let case = format!("{disc_let_go} {with_strangers}");
            let parent = tempfile::tempdir().unwrap();
            let job = parent.path().join("Release");
            let neighbour = parent.path().join("Neighbour/BDMV/index.bdmv");
            let files: Vec<_> = parts
                .iter()
                .chain(strangers.iter().filter(|_| with_strangers))
                .map(|name| job.join(name))
                .chain([neighbour.clone()])
                .collect();
            for file in &files {
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, b"synthetic disc file").unwrap();
            }
            let inventory = super::inventory_payload_directory_blocking(&job, disc_let_go).unwrap();
            let result = super::remove_inventoried_payload_blocking(&job, &inventory, &[]).unwrap();

            assert_eq!(
                result.directory_removed,
                disc_let_go && !with_strangers,
                "{case}"
            );
            let mut left: Vec<&str> = parts
                .iter()
                .chain(&strangers)
                .copied()
                .filter(|name| job.join(name).exists())
                .collect();
            left.sort_unstable();
            let mut expected: Vec<&str> = match (disc_let_go, with_strangers) {
                (true, false) => Vec::new(),
                (true, true) => strangers.to_vec(),
                (false, _) => parts
                    .iter()
                    .copied()
                    .filter(|name| !name.ends_with("m2ts") && !name.ends_with("mkv"))
                    .collect(),
            };
            expected.sort_unstable();
            assert_eq!(left, expected, "{case}");
            assert_eq!(std::fs::read(&neighbour).unwrap(), b"synthetic disc file");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_retains_only_itself() {
        let directory = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let target = outside.path().join("target.mkv");
        std::fs::write(&target, b"link target").unwrap();
        std::fs::write(directory.path().join("Movie.mkv"), b"synthetic video").unwrap();
        std::os::unix::fs::symlink(&target, directory.path().join("Linked.mkv")).unwrap();
        let inventory =
            super::inventory_payload_directory_blocking(directory.path(), false).unwrap();
        assert_eq!(inventory.retained, ["Linked.mkv"]);
        let result =
            super::remove_inventoried_payload_blocking(directory.path(), &inventory, &[]).unwrap();
        assert_eq!(result.removed, 1);
        assert!(!result.directory_removed);
        assert!(!directory.path().join("Movie.mkv").exists());
        assert!(
            std::fs::symlink_metadata(directory.path().join("Linked.mkv"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"link target");
    }

    #[test]
    fn playlists_and_stream_links_are_cleaned_without_fetching_them() {
        let directory = tempfile::tempdir().unwrap();
        for name in ["Movie.m3u", "Movie.strm"] {
            std::fs::write(directory.path().join(name), "https://example.invalid/movie").unwrap();
        }
        let inventory =
            super::inventory_payload_directory_blocking(directory.path(), false).unwrap();
        assert!(inventory.retained.is_empty());
        let result =
            super::remove_inventoried_payload_blocking(directory.path(), &inventory, &[]).unwrap();
        assert_eq!(result.removed, 2);
        assert!(result.directory_removed);
    }

    /// A streaming client's handoff folders under host payload cleanup. A
    /// link handoff holds only links into the mount: every one stays, and so
    /// does the folder and the mount file. A STRM handoff holds pointer and
    /// subtitle files: both are payload, and the folder goes once empty.
    #[cfg(unix)]
    #[test]
    fn handoff_cleanup_keeps_mount_links_and_removes_strm_handoff_files() {
        let root = tempfile::tempdir().unwrap();
        let mount_file = root.path().join("mount/.ids/1/f/4/a/8/1f4a8b2c");
        std::fs::create_dir_all(mount_file.parent().unwrap()).unwrap();
        std::fs::write(&mount_file, b"synthetic streamed video").unwrap();
        let links = root.path().join("links/Example.Show.S01E01");
        std::fs::create_dir_all(&links).unwrap();
        std::os::unix::fs::symlink(&mount_file, links.join("Example.Show.S01E01.mkv")).unwrap();

        let inventory = super::inventory_payload_directory_blocking(&links, false).unwrap();
        assert!(inventory.entries.is_empty());
        assert_eq!(inventory.retained, ["Example.Show.S01E01.mkv"]);
        let result = super::remove_inventoried_payload_blocking(&links, &inventory, &[]).unwrap();
        assert_eq!(result.removed, 0);
        assert!(!result.directory_removed);
        assert!(
            std::fs::symlink_metadata(links.join("Example.Show.S01E01.mkv"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&mount_file).unwrap(), b"synthetic streamed video");

        let strm = root.path().join("strm/Example.Show.S01E01");
        std::fs::create_dir_all(&strm).unwrap();
        std::fs::write(
            strm.join("Example.Show.S01E01.strm"),
            "https://stream.example.invalid/view/.ids/1/f/4/a/8/1f4a8b2c",
        )
        .unwrap();
        std::fs::write(strm.join("Example.Show.S01E01.en.srt"), "1\n").unwrap();
        let inventory = super::inventory_payload_directory_blocking(&strm, false).unwrap();
        assert!(inventory.retained.is_empty());
        let result = super::remove_inventoried_payload_blocking(&strm, &inventory, &[]).unwrap();
        assert_eq!(result.removed, 2);
        assert!(result.directory_removed);
        assert_eq!(std::fs::read(&mount_file).unwrap(), b"synthetic streamed video");
    }
}

/// Payload cleanup on a share Scryer reaches itself, held to what the same
/// cleanup does on a local disk.
#[cfg(all(test, unit_test_group = "2"))]
mod share_payload_cleanup_tests {
    use super::*;
    use crate::disk::test_support::{
        CallRefusal, ConnectRefusal, LostAnswer, ShareCall, TestShare,
    };

    const COMPLETE: &str = "downloads/complete";
    const JOB: &str = "downloads/complete/Fixture.Movie.2000.1080p-GRP";
    const VIDEO: &str = "downloads/complete/Fixture.Movie.2000.1080p-GRP/fixture.mkv";
    const NOTES: &str = "downloads/complete/Fixture.Movie.2000.1080p-GRP/fixture.nfo";
    const NEIGHBOUR: &str = "downloads/complete/Other.Fixture.2001-GRP/other.mkv";

    fn share_with_job() -> TestShare {
        let share = TestShare::mount();
        share.put_file(VIDEO, b"synthetic video");
        share.put_file(NOTES, b"synthetic notes");
        share.put_file(NEIGHBOUR, b"someone else's");
        share
    }

    fn inventoried(share: &TestShare) -> PayloadInventory {
        let inventory = inventory_payload_directory_blocking(&share.path(JOB), false).unwrap();
        assert_eq!(inventory.entries.len(), 2);
        share.reset_calls();
        inventory
    }

    fn assert_neighbour(share: &TestShare) {
        assert_eq!(
            share.file_bytes(NEIGHBOUR).as_deref(),
            Some(b"someone else's".as_slice())
        );
    }

    fn assert_job_untouched(share: &TestShare) {
        assert_eq!(
            share.file_bytes(VIDEO).as_deref(),
            Some(b"synthetic video".as_slice())
        );
        assert_eq!(
            share.file_bytes(NOTES).as_deref(),
            Some(b"synthetic notes".as_slice())
        );
        assert_neighbour(share);
    }

    #[test]
    fn an_inventoried_payload_goes_and_its_neighbours_stay() {
        let share = share_with_job();
        share.reset_calls();
        let inventory = inventory_payload_directory_blocking(&share.path(JOB), false).unwrap();
        assert_eq!(inventory.entries.len(), 2);
        assert!(inventory.retained.is_empty());
        // One listing (opened, its names, its end), and one read per payload
        // file for its record.
        assert_eq!(share.calls(ShareCall::List), 1);
        assert_eq!(share.calls(ShareCall::ListMore), 2);
        assert_eq!(share.calls(ShareCall::Stat), 2);
        assert_eq!(share.total_calls(), 5);

        share.reset_calls();
        let result =
            remove_inventoried_payload_blocking(&share.path(JOB), &inventory, &[]).unwrap();
        assert_eq!(result.removed, 2);
        assert!(result.retained.is_empty());
        assert!(result.directory_removed);
        assert_eq!(
            share.names(COMPLETE),
            Some(vec!["Other.Fixture.2001-GRP".to_owned()])
        );
        assert_neighbour(&share);
        // The folder once, then per file the folder again and the file.
        assert_eq!(share.calls(ShareCall::Stat), 5);
        assert_eq!(share.calls(ShareCall::List), 0);
        assert_eq!(share.calls(ShareCall::RemoveFile), 2);
        assert_eq!(share.calls(ShareCall::RemoveFolder), 1);
        assert_eq!(share.total_calls(), 8);
    }

    #[test]
    fn a_file_changed_or_unknown_since_the_inventory_stays_with_its_folder() {
        let share = share_with_job();
        let inventory = inventoried(&share);
        Disk::process()
            .remove_blocking(&share.path(VIDEO), Remove::File)
            .unwrap();
        share.put_file(VIDEO, b"another download of the same name");
        share.put_file(&format!("{JOB}/keep.unknown"), b"not Scryer's");

        let result =
            remove_inventoried_payload_blocking(&share.path(JOB), &inventory, &[]).unwrap();

        assert_eq!(result.removed, 1);
        assert!(!result.directory_removed);
        assert_eq!(result.retained, ["fixture.mkv", "keep.unknown"]);
        assert_eq!(
            share.file_bytes(VIDEO).as_deref(),
            Some(b"another download of the same name".as_slice())
        );
        assert!(share.file_bytes(&format!("{JOB}/keep.unknown")).is_some());
        assert_eq!(share.file_bytes(NOTES), None);
        assert_neighbour(&share);
    }

    /// A share keeps names without regard to case, so a library folder written
    /// another way is still the library folder.
    #[test]
    fn a_protected_root_in_another_spelling_keeps_the_payload() {
        let share = share_with_job();
        let inventory = inventoried(&share);
        let protected = share
            .path("downloads/COMPLETE/fixture.movie.2000.1080p-grp")
            .display()
            .to_string();

        let result =
            remove_inventoried_payload_blocking(&share.path(JOB), &inventory, &[protected])
                .unwrap();

        assert_eq!(result.removed, 0);
        assert!(!result.directory_removed);
        assert_job_untouched(&share);
    }

    #[test]
    fn an_unreachable_share_keeps_the_payload_and_is_an_error() {
        let share = share_with_job();
        let inventory = inventoried(&share);
        share.refuse_connections(Some(ConnectRefusal::HostUnreachable));

        let error = remove_inventoried_payload_blocking(&share.path(JOB), &inventory, &[])
            .err()
            .expect("an unreachable share removes nothing");
        assert_eq!(error.reason(), Some(crate::ImportReason::IoFailed.code()));
        let error = inventory_payload_directory_blocking(&share.path(JOB), false)
            .expect_err("an unreachable share lists nothing");
        assert_eq!(error.reason(), Some(crate::ImportReason::IoFailed.code()));

        share.refuse_connections(None);
        assert_job_untouched(&share);
    }

    /// A share taken away reads as an empty local path; that is not "gone".
    #[test]
    fn a_share_that_is_no_longer_connected_is_an_error() {
        let share = share_with_job();
        let inventory = inventoried(&share);
        let (job, video) = (share.path(JOB), share.path(VIDEO));
        drop(share);

        let error = remove_inventoried_payload_blocking(&job, &inventory, &[])
            .err()
            .expect("nothing is known of the payload");
        assert_eq!(error.reason(), Some(crate::ImportReason::IoFailed.code()));
        assert_eq!(
            remove_payload_file_blocking(&video)
                .expect_err("not known to be gone")
                .reason(),
            Some(crate::ImportReason::IoFailed.code())
        );
    }

    #[test]
    fn a_refused_removal_keeps_the_payload_and_is_an_error() {
        for (refusal, reason) in [
            (CallRefusal::AccessDenied, crate::ImportReason::PermissionDenied.code()),
            (CallRefusal::InUse, crate::ImportReason::IoFailed.code()),
            (CallRefusal::TimedOut, crate::ImportReason::IoFailed.code()),
        ] {
            let share = share_with_job();
            let inventory = inventoried(&share);
            share.refuse(ShareCall::RemoveFile, Some(refusal));

            let error = remove_inventoried_payload_blocking(&share.path(JOB), &inventory, &[])
                .err()
                .expect("a refused removal");

            assert_eq!(error.reason(), Some(reason), "{refusal:?}");
            assert_eq!(share.calls(ShareCall::RemoveFolder), 0, "{refusal:?}");
            assert_job_untouched(&share);
        }
    }

    /// A folder the server will not remove stays, as on a local disk; a server
    /// that does not answer about it is an error.
    #[test]
    fn a_folder_that_stays_is_never_reported_removed() {
        let share = share_with_job();
        let inventory = inventoried(&share);
        share.refuse(ShareCall::RemoveFolder, Some(CallRefusal::AccessDenied));
        let result =
            remove_inventoried_payload_blocking(&share.path(JOB), &inventory, &[]).unwrap();
        assert_eq!(result.removed, 2);
        assert!(!result.directory_removed);
        assert_eq!(share.names(JOB), Some(Vec::new()));

        share.refuse(ShareCall::RemoveFolder, Some(CallRefusal::TimedOut));
        let error = remove_inventoried_payload_blocking(&share.path(JOB), &inventory, &[])
            .err()
            .expect("no answer about the folder");
        assert_eq!(error.reason(), Some(crate::ImportReason::IoFailed.code()));
        assert_eq!(share.names(JOB), Some(Vec::new()));
    }

    /// The connection is lost at every call of the removal in turn, before and
    /// after the server carried it out. A read is asked again and the removal
    /// goes on; a change is not, and is the last thing asked of the share.
    #[test]
    fn a_connection_lost_at_any_call_never_reads_as_removed() {
        for when in [LostAnswer::BeforeItRan, LostAnswer::AfterItRan] {
            let (mut finished, mut stopped) = (0, 0);
            for nth in 1..=8 {
                let share = share_with_job();
                let inventory = inventoried(&share);
                share.lose_connection_at(nth, when);
                match remove_inventoried_payload_blocking(&share.path(JOB), &inventory, &[]) {
                    Ok(result) => {
                        finished += 1;
                        assert!(result.directory_removed, "{when:?} {nth}");
                        assert_eq!(share.names(JOB), None, "{when:?} {nth}");
                    }
                    Err(error) => {
                        stopped += 1;
                        assert_eq!(error.reason(), Some(crate::ImportReason::IoFailed.code()), "{when:?} {nth}");
                        assert_eq!(share.total_calls(), u64::from(nth), "{when:?} {nth}");
                    }
                }
                assert_neighbour(&share);
            }
            // Five reads, and three changes: two files and their folder.
            assert_eq!((finished, stopped), (5, 3), "{when:?}");
        }
    }

    #[test]
    fn only_the_imported_files_leave_a_folder_that_is_not_the_jobs_own() {
        let share = share_with_job();
        let nested = format!("{COMPLETE}/unpacked/nested.mkv");
        share.put_file(&nested, b"synthetic nested");
        share.put_folder("library/Movies");
        share.put_file("library/Movies/fixture.mkv", b"library file");
        share.reset_calls();
        let sources = [
            (share.path(VIDEO), Some(15)),
            // Another file took the name since the import.
            (share.path(NOTES), Some(99)),
            (share.path(&nested), None),
            (share.path("library/Movies/fixture.mkv"), Some(12)),
        ];

        let result =
            remove_imported_sources_blocking(&share.path(COMPLETE), &sources, &[], true).unwrap();

        assert_eq!(
            result,
            ImportedSourcesRemoval {
                removed: 2,
                displaced: vec![share.path("library/Movies/fixture.mkv")],
                directory_removed: false,
            }
        );
        assert_eq!(share.file_bytes(VIDEO), None);
        assert!(share.file_bytes(NOTES).is_some());
        assert_eq!(share.names(&format!("{COMPLETE}/unpacked")), None);
        assert!(share.file_bytes("library/Movies/fixture.mkv").is_some());
        assert_neighbour(&share);
        assert_eq!(share.calls(ShareCall::List), 0);
        assert_eq!(share.calls(ShareCall::RemoveFile), 2);
    }

    #[test]
    fn an_imported_source_is_removed_in_a_few_round_trips() {
        let share = share_with_job();
        share.reset_calls();
        let sources = [(share.path(VIDEO), Some(15))];
        let result =
            remove_imported_sources_blocking(&share.path(JOB), &sources, &[], false).unwrap();
        assert_eq!(result.removed, 1);
        assert!(!result.directory_removed);
        assert!(share.file_bytes(NOTES).is_some());
        assert_eq!(share.calls(ShareCall::Stat), 3);
        assert_eq!(share.calls(ShareCall::RemoveFile), 1);
        assert_eq!(share.calls(ShareCall::RemoveFolder), 1);
        assert_eq!(share.total_calls(), 5);
    }

    #[test]
    fn imported_sources_stay_when_the_share_does_not_answer_or_refuses() {
        let share = share_with_job();
        let sources = [(share.path(VIDEO), Some(15)), (share.path(NOTES), Some(15))];
        let removal = || remove_imported_sources_blocking(&share.path(JOB), &sources, &[], true);

        share.refuse_connections(Some(ConnectRefusal::HostUnreachable));
        assert_eq!(removal().unwrap_err().reason(), Some(crate::ImportReason::IoFailed.code()));
        share.refuse_connections(None);
        assert_job_untouched(&share);

        share.refuse(ShareCall::RemoveFile, Some(CallRefusal::AccessDenied));
        assert_eq!(removal().unwrap_err().reason(), Some(crate::ImportReason::PermissionDenied.code()));
        share.refuse(ShareCall::RemoveFile, None);
        assert_job_untouched(&share);

        // Folder, folder, file, then the first removal.
        share.reset_calls();
        share.lose_connection_at(4, LostAnswer::BeforeItRan);
        assert_eq!(removal().unwrap_err().reason(), Some(crate::ImportReason::IoFailed.code()));
        assert_eq!(share.total_calls(), 4);
        assert_job_untouched(&share);

        // Asked again, everything goes; asked once more, nothing is there.
        let result = removal().unwrap();
        assert_eq!((result.removed, result.directory_removed), (2, true));
        assert_eq!(share.names(JOB), None);
        assert_eq!(
            removal().unwrap_err().reason(),
            Some(crate::ImportReason::FileNotFound.code())
        );
        assert_neighbour(&share);
    }

    /// What the same removal does on a local disk.
    #[test]
    fn imported_sources_leave_a_local_folder_the_same_way() {
        let root = tempfile::tempdir().unwrap();
        let shared = root.path().join("complete");
        let (nested, kept, changed) = (
            shared.join("unpacked/nested.mkv"),
            shared.join("keep.mkv"),
            shared.join("changed.mkv"),
        );
        std::fs::create_dir_all(shared.join("unpacked")).unwrap();
        std::fs::write(&nested, b"synthetic nested").unwrap();
        std::fs::write(&kept, b"someone else's").unwrap();
        std::fs::write(&changed, b"another file").unwrap();
        let outside = root.path().join("outside.mkv");
        std::fs::write(&outside, b"outside").unwrap();
        let sources = [
            (nested.clone(), Some(16)),
            (changed.clone(), Some(99)),
            (outside.clone(), Some(7)),
        ];

        let result = remove_imported_sources_blocking(&shared, &sources, &[], true).unwrap();

        assert_eq!(
            result,
            ImportedSourcesRemoval {
                removed: 1,
                displaced: vec![outside.clone()],
                directory_removed: false,
            }
        );
        assert!(!shared.join("unpacked").exists());
        assert!(kept.is_file() && changed.is_file() && outside.is_file());
    }

    /// NZBGet may delete a job's folder itself only once it is known gone.
    #[tokio::test]
    async fn nzbget_may_only_delete_a_folder_a_share_says_is_gone() {
        let share = share_with_job();
        let payload = |below: &str| crate::DownloadCleanupPayload {
            native_delete_paths: vec![share.path(below).display().to_string()],
            download: scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "nzbget".into(),
                client_id: "client".into(),
                download_client_item_id: "job".into(),
                download_id: None,
                name: "Fixture.Movie.2000.1080p-GRP".into(),
                release_name: None,
                dest_dir: share.path(JOB).display().to_string(),
                category: None,
                size_bytes: None,
                completed_at: None,
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            },
        };
        let gone = payload("downloads/complete/Absent.Fixture");
        verify_nzbget_entry_cleanup(&gone).await.unwrap();
        let refused = async |payload| {
            verify_nzbget_entry_cleanup(&payload)
                .await
                .unwrap_err()
                .validation_reason()
        };
        let retained = crate::ImportReason::NzbgetHistoryRemovalWouldDeleteRetainedUnverifiedData.code();
        assert_eq!(refused(payload(JOB)).await, Some(retained));
        assert_eq!(
            refused(payload("elsewhere/Absent.Fixture")).await,
            Some(crate::ImportReason::NzbgetNativeDeletionParentUnavailable.code())
        );
        share.refuse_connections(Some(ConnectRefusal::HostUnreachable));
        assert_eq!(refused(gone).await, Some(retained));
    }

    #[test]
    fn empty_job_parents_on_a_share_are_pruned_only_when_known_empty() {
        let share = TestShare::mount();
        share.put_folder(JOB);
        share.put_file(NEIGHBOUR, b"someone else's");
        let leaf = share.path(VIDEO);
        // With and without the output folder configured as a root.
        for roots in [vec![share.path(COMPLETE)], Vec::new()] {
            share.put_folder(JOB);
            let prune =
                || remove_empty_sab_job_parents(&leaf, "Fixture.Movie.2000.1080p-GRP", &roots, &[]);

            share.refuse_connections(Some(ConnectRefusal::HostUnreachable));
            assert_eq!(prune().unwrap(), Some(false));
            share.refuse_connections(None);
            assert_eq!(share.names(JOB), Some(Vec::new()));

            assert_eq!(prune().unwrap(), Some(true));
            assert_eq!(share.names(JOB), None);
            // Already gone on a share that answers.
            assert_eq!(prune().unwrap(), Some(true));
        }
        assert_neighbour(&share);

        drop(share);
        assert_eq!(
            remove_empty_sab_job_parents(&leaf, "Fixture.Movie.2000.1080p-GRP", &[], &[]).unwrap(),
            Some(false),
            "a share that is not connected does not say the folder is gone"
        );
    }
}
