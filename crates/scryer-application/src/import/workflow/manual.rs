const MANUAL_IMPORT_POLLER_INTERVAL_SECONDS: u64 = 2;
const MANUAL_IMPORT_RECOVERY_BATCH_SIZE: usize = 500;
/// How far back the completed-manual-import recovery sweep looks. Older
/// records have long since terminalized (or their source is gone), and a
/// stale record must not be matched against a fresh download that merely
/// reuses the same client item id.
const MANUAL_IMPORT_RECOVERY_WINDOW_HOURS: i64 = 24;
const MANUAL_IMPORT_SOURCE_UNAVAILABLE: &str = "download is no longer available for manual import";
const MANUAL_MOVIE_NO_PRIMARY_FILE: &str =
    "no primary movie file to import: every mapped video is named as a sample";
pub async fn start_background_manual_import_poller(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
) {
    let worker = PollingWorker::new("manual_import_poller", token);
    tracing::info!(
        interval_seconds = MANUAL_IMPORT_POLLER_INTERVAL_SECONDS,
        "manual import poller started"
    );
    let services = app.runtime.jobs.service_tracker.clone();
    services.register(crate::ServiceKey::ManualImports);
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(
        MANUAL_IMPORT_POLLER_INTERVAL_SECONDS,
    ));
    // Completed manual-import records already reconciled against their
    // tracked download in this process; each record is decided once.
    let mut manual_import_recovery_memo: HashMap<String, ManualImportRecoveryMemo> = HashMap::new();
    let mut in_flight: HashMap<String, tokio::task::JoinHandle<()>> = HashMap::new();

    match app
        .services
        .workflow
        .imports
        .recover_stale_processing_imports_for_type(
            ImportType::ManualImport,
            IMPORT_STALE_RECOVERY_SECONDS,
        )
        .await
    {
        Ok(recovered) if recovered > 0 => {
            worker.warn_recovered("recover_stale_manual_imports", recovered);
        }
        Err(error) => worker.warn_error("recover_stale_manual_imports", &error),
        _ => {}
    }

    loop {
        if !worker.wait_for_tick(&mut interval).await {
            for (id, task) in in_flight.drain() {
                task.abort();
                let _ = task.await;
                mark_manual_import_reconciliation(
                    &app,
                    &id,
                    "manual import was interrupted during shutdown; inspect source and destination",
                )
                .await;
            }
            return;
        }

        let finished = in_flight
            .iter()
            .filter_map(|(id, task)| task.is_finished().then_some(id.clone()))
            .collect::<Vec<_>>();
        for id in finished {
            if let Some(task) = in_flight.remove(&id)
                && let Err(error) = task.await
            {
                tracing::warn!(import_id = %id, error = %error, "manual import task failed");
                mark_manual_import_reconciliation(
                    &app,
                    &id,
                    "manual import worker ended unexpectedly; inspect source and destination",
                )
                .await;
            }
        }

        recover_completed_manual_imports(&app, &worker, &mut manual_import_recovery_memo).await;

        let pending = match app
            .services
            .workflow
            .imports
            .list_pending_imports_for_type(ImportType::ManualImport)
            .await
        {
            Ok(records) => records,
            Err(error) => {
                worker.warn_error("list_pending_manual_imports", &error);
                services.failing(crate::ServiceKey::ManualImports, &error.to_string(), None);
                continue;
            }
        };

        for record in pending {
            if in_flight.contains_key(&record.id) {
                continue;
            }
            if let Some(gate) = ManualImportResultGate::parse(&record)
                && (gate.requires_reconciliation() || !gate.retry_is_due(Utc::now()))
            {
                continue;
            }
            let id = record.id.clone();
            let task_app = app.clone();
            let task = tokio::spawn(async move {
                process_pending_manual_import(task_app, record).await;
            });
            in_flight.insert(id, task);
        }
        // Both change nothing while the state holds, so a quiet tick is free.
        if in_flight.is_empty() {
            services.idle(crate::ServiceKey::ManualImports, None);
        } else {
            services.busy(crate::ServiceKey::ManualImports);
        }
    }
}

async fn mark_manual_import_reconciliation(app: &AppUseCase, import_id: &str, message: &str) {
    let record = match app
        .services
        .workflow
        .imports
        .get_import_by_id(import_id)
        .await
    {
        Ok(Some(record)) if record.status == ImportStatus::Processing => record,
        Ok(_) => return,
        Err(error) => {
            tracing::error!(import_id, error = %error, "failed to load interrupted manual import");
            return;
        }
    };
    let Ok(payload) = scryer_codec::json::from_str::<ManualImportRequestPayload>(&record.payload_json)
    else {
        tracing::error!(import_id, "interrupted manual import payload is invalid");
        return;
    };
    let file_results = record
        .result_json
        .as_deref()
        .and_then(|json| scryer_codec::json::from_str::<ManualImportExecutionResult>(json).ok())
        .map(|result| result.file_results)
        .unwrap_or_default();
    let result_json = manual_import_pending_result_json(
        import_id,
        &payload,
        format!("Manual reconciliation required: {message}"),
        true,
        0,
        None,
        file_results,
    );
    if let Err(error) = app
        .update_import_status_and_notify(import_id, ImportStatus::Pending, result_json)
        .await
    {
        tracing::error!(import_id, error = %error, "failed to preserve interrupted manual import");
    }
}

/// The parts of a stored manual-import result the poller decides on, read
/// with one parse of the stored JSON.
struct ManualImportResultGate {
    result: ManualImportExecutionResult,
    /// Whether the stored JSON names `requires_reconciliation`; a result
    /// written before the field existed does not.
    flag_stored: bool,
}

impl ManualImportResultGate {
    fn parse(record: &scryer_domain::ImportRecord) -> Option<Self> {
        Self::parse_json(record.result_json.as_deref())
    }

    fn parse_json(result_json: Option<&str>) -> Option<Self> {
        use serde::Deserialize as _;
        let value = scryer_codec::json::from_str::<serde_json::Value>(result_json?).ok()?;
        let result = ManualImportExecutionResult::deserialize(&value).ok()?;
        Some(Self {
            result,
            flag_stored: value.get("requires_reconciliation").is_some(),
        })
    }

    fn requires_reconciliation(&self) -> bool {
        if self.flag_stored {
            return self.result.requires_reconciliation;
        }
        // A result written before the flag existed said so only in its
        // message; this reads that old form and nothing newer.
        self.result.error_message.as_deref().is_some_and(|message| {
            message
                .to_ascii_lowercase()
                .starts_with("manual reconciliation required:")
        })
    }

    fn retry_is_due(&self, now: DateTime<Utc>) -> bool {
        self.result
            .next_retry_at
            .is_none_or(|next_retry_at| next_retry_at <= now)
    }
}

pub(crate) fn manual_import_record_requires_reconciliation(
    record: &scryer_domain::ImportRecord,
) -> bool {
    ManualImportResultGate::parse(record).is_some_and(|gate| gate.requires_reconciliation())
}

async fn process_pending_manual_import(app: AppUseCase, record: scryer_domain::ImportRecord) {
    let payload = match scryer_codec::json::from_str::<ManualImportRequestPayload>(&record.payload_json) {
        Ok(payload) => payload,
        Err(error) => {
            let result_json = manual_import_result_json(
                &record.id,
                &ManualImportRequestPayload {
                    requested_by_user_id: None,
                    requested_by_limit: None,
                    title_id: None,
                    download_client_item_id: record.source_ref.clone(),
                    client_id: None,
                    client_type: record.source_system.clone(),
                    files: Vec::new(),
                    selection_id: None,
                    release_evidence: None,
                    trusted_source_root: None,
                    archive_workspace_root: None,
                    requested_at: record.created_at.clone(),
                },
                ImportStatus::Failed,
                Some(ImportErrorCode::Unknown),
                Some(format!("invalid manual import payload: {error}")),
                Vec::new(),
            );
            let _ = app
                .update_import_status_and_notify(&record.id, ImportStatus::Failed, result_json)
                .await;
            return;
        }
    };

    let previous_result = record
        .result_json
        .as_deref()
        .and_then(|json| scryer_codec::json::from_str::<ManualImportExecutionResult>(json).ok());
    let previous_file_results = previous_result
        .as_ref()
        .map(|result| result.file_results.clone())
        .unwrap_or_default();

    let outcome = match execute_queued_manual_import_with_outcome(&app, &record.id, &payload).await
    {
        Ok(mut result) => {
            if let Some(retry) = result.cleanup_retry.as_ref() {
                let retry_attempts = previous_result
                    .as_ref()
                    .map_or(1, |result| result.retry_attempts.saturating_add(1));
                (result.status, result.result_json) =
                    retry.settle(&record.id, &payload, retry_attempts);
            }
            result
        }
        Err(
            AppError::ManualReconciliationRequired(message)
            | AppError::ManualReconciliationRefused { message, .. },
        ) => QueuedManualImportOutcome {
            status: ImportStatus::Pending,
            result_json: manual_import_pending_result_json(
                &record.id,
                &payload,
                format!("Manual reconciliation required: {message}"),
                true,
                0,
                None,
                previous_file_results.clone(),
            ),
            files_imported_this_pass: 0,
            completed: None,
            title_id: payload.title_id.clone(),
            expected_mapping_count: Some(payload.files.len()),
            prior_import_proven: false,
            cleanup_retry: None,
        },
        Err(AppError::ImportEvidenceUnavailable(message)) => {
            let retry_attempts = previous_result
                .as_ref()
                .map_or(1, |result| result.retry_attempts.saturating_add(1));
            let next_retry_at = Utc::now() + manual_import_recovery_retry_delay(retry_attempts);
            QueuedManualImportOutcome {
                status: ImportStatus::Pending,
                result_json: manual_import_pending_result_json(
                    &record.id,
                    &payload,
                    format!("Import evidence is temporarily unavailable: {message}"),
                    false,
                    retry_attempts,
                    Some(next_retry_at),
                    previous_file_results,
                ),
                files_imported_this_pass: 0,
                completed: None,
                title_id: payload.title_id.clone(),
                expected_mapping_count: Some(payload.files.len()),
                prior_import_proven: false,
                cleanup_retry: None,
            }
        }
        Err(error) => QueuedManualImportOutcome {
            status: ImportStatus::Failed,
            result_json: manual_import_result_json(
                &record.id,
                &payload,
                ImportStatus::Failed,
                Some(classify_manual_import_error(&error)),
                Some(error.to_string()),
                Vec::new(),
            ),
            files_imported_this_pass: 0,
            completed: None,
            title_id: payload.title_id.clone(),
            expected_mapping_count: None,
            prior_import_proven: false,
            cleanup_retry: None,
        },
    };

    if let Err(error) = app
        .update_import_status_and_notify(&record.id, outcome.status, outcome.result_json.clone())
        .await
    {
        tracing::warn!(import_id = %record.id, error = %error, "failed to finalize manual import request");
        return;
    }

    let has_successful_import = outcome.files_imported_this_pass > 0
        || outcome.status == ImportStatus::Completed
        || outcome.prior_import_proven;
    let subtitles_pending = outcome
        .result_json
        .as_deref()
        .and_then(|json| scryer_codec::json::from_str::<ManualImportExecutionResult>(json).ok())
        .is_some_and(|result| {
            result
                .file_results
                .iter()
                .any(manual_file_has_scene_subtitle_hold)
        });
    let terminalized = if has_successful_import && !subtitles_pending {
        let canonical_download_id = match app
            .services
            .workflow
            .imports
            .canonical_download_id_for_import(&record.id)
            .await
        {
            Ok(canonical_download_id) => canonical_download_id,
            Err(error) => {
                tracing::warn!(import_id = %record.id, error = %error, "failed to resolve manual import canonical identity");
                None
            }
        };
        if let Some(handle) = app.runtime.acquisition.tracked_download_handle.as_ref() {
            let tracked_id = crate::tracked_downloads::tracked_download_id(
                payload.client_id.as_deref(),
                &payload.client_type,
                &payload.download_client_item_id,
            );
            let reconciliation = if outcome.prior_import_proven {
                handle
                    .mark_imported_for_download(tracked_id, canonical_download_id)
                    .await
                    .map(|()| true)
            } else {
                handle
                    .reconcile_manual_import_for_download(
                        tracked_id,
                        canonical_download_id,
                        outcome.files_imported_this_pass,
                        outcome.expected_mapping_count,
                    )
                    .await
            };
            match reconciliation {
                Ok(terminalized) => terminalized,
                Err(error) => {
                    tracing::warn!(import_id = %record.id, error = %error, "failed to reconcile manual import");
                    false
                }
            }
        } else {
            false
        }
    } else {
        false
    };

    if terminalized {
        let source_identity = ClientJobLocator::for_import_artifact(
            payload.client_id.as_deref(),
            &payload.client_type,
            &payload.download_client_item_id,
        );
        if let Err(error) = app
            .services
            .workflow
            .imports
            .delete_manual_import_selections_for_source(&source_identity)
            .await
        {
            tracing::warn!(import_id = %record.id, error = %error, "failed to clean up terminal manual import selections");
        }
    }

    maybe_remove_completed_manual_import_download(
        &app,
        outcome.completed.as_ref(),
        outcome.title_id.as_deref(),
        terminalized,
    )
    .await;
}
pub(crate) async fn maybe_remove_completed_manual_import_download(
    app: &AppUseCase,
    completed: Option<&CompletedDownload>,
    title_id: Option<&str>,
    imported: bool,
) {
    if !imported {
        return;
    }

    let Some(completed) = completed else {
        return;
    };

    let (library_id, resolved_facet) = cleanup_routing_scope_for_title_id(app, title_id).await;
    let facet = resolved_facet.or_else(|| facet_for_completed_download(completed));

    let Some(facet) = facet else {
        return;
    };

    let locator = crate::ClientJobLocator::new(
        Some(&completed.client_id),
        &completed.client_type,
        &completed.download_client_item_id,
    );
    // A job Scryer neither submitted nor observed before the operator
    // imported it has no durable binding to hang a cleanup row on. The
    // import itself was verified, so it still gets the direct cleanup below
    // instead of being left in the client.
    let durable_binding = if app
        .services
        .workflow
        .download_submissions
        .supports_durable_download_cleanup()
    {
        match app
            .services
            .workflow
            .download_registry
            .find_active_binding_by_locator(&locator)
            .await
        {
            Ok(binding) => binding,
            Err(error) => {
                tracing::warn!(client_id = %completed.client_id,
                    item_id = %completed.download_client_item_id, error = %error,
                    "verified manual import cleanup remains unresolved");
                return;
            }
        }
    } else {
        None
    };
    if let Some(binding) = durable_binding {
        let result = async {
            if let Some(title_id) = title_id.filter(|id| !id.trim().is_empty()) {
                app.services
                    .workflow
                    .download_submissions
                    .set_download_cleanup_attribution(
                        &binding.download_id,
                        title_id,
                        facet.as_str(),
                    )
                    .await?;
            }
            app.services
                .workflow
                .download_submissions
                .record_identity_tracked_state_for_download(
                    Some(&binding.download_id),
                    &crate::DownloadSubmissionIdentity::default(),
                    Some(&locator),
                    "imported",
                    Some("manual_import_completed"),
                    None,
                )
                .await?;
            // A completion event, not a per-tick write: the store may have
            // rebound this download, so memoized resolutions are retired.
            app.runtime
                .acquisition
                .invalidate_download_registry_observations();
            if let crate::DownloadCleanupClaim::Claimed(record) = app
                .services
                .workflow
                .download_submissions
                .claim_download_cleanup(&binding.download_id)
                .await?
            {
                run_claimed_download_cleanup(app, *record, None).await;
            }
            Ok::<(), AppError>(())
        }
        .await;
        if let Err(error) = result {
            tracing::warn!(client_id = %completed.client_id,
                item_id = %completed.download_client_item_id, error = %error,
                "verified manual import cleanup remains unresolved");
        }
        return;
    }

    // No tracked row on this path, so the client entry is assumed present and
    // the seeding gate decides on the client's own evidence. A torrent still
    // working off its goal is left alone; the tracked poller picks it up and
    // parks it in `ImportedSeeding`. While an archive or subtitle delivery of
    // the same download still holds its sources, nothing is removed yet.
    let mut library_holds_payload = false;
    let mut library_file_unsettled = Vec::new();
    if let Some(download_id) = completed
        .download_id
        .as_deref()
        .and_then(scryer_domain::download_identity::DownloadId::parse)
    {
        match app
            .services
            .workflow
            .imports
            .download_import_sources(Some(&download_id), &locator)
            .await
        {
            Ok(sources) if sources.held => return,
            Ok(sources) => {
                library_holds_payload = sources.library_holds_payload;
                library_file_unsettled = sources.library_file_unsettled;
            }
            Err(error) => {
                tracing::warn!(%download_id, error = %error,
                    "could not tell whether the download's sources are still held; cleanup deferred");
                return;
            }
        }
    }
    let job_protocol = crate::seeding_gate::job_protocol_for_client_item(
        app,
        None,
        &locator,
        completed.client_job_protocol,
    )
    .await;
    let _ = reconcile_terminal_download_cleanup(
        app,
        None,
        &completed.client_id,
        &completed.client_type,
        &completed.download_client_item_id,
        job_protocol,
        library_id.as_deref(),
        Some(&facet),
        TrackedDownloadState::Imported,
        TerminalFailureOrigin::ClientFailure,
        None,
        true,
        // No tracked row here, so the gate reads the published snapshot.
        None,
        // Outside the reconcile tick: no shared prefetch, per-row reads.
        None,
        None,
        library_holds_payload,
        &library_file_unsettled,
    )
    .await;
}
// ---------------------------------------------------------------------------
// Manual import: preview & execute
// ---------------------------------------------------------------------------

/// A single file in a manual import preview with auto-detected episode info.
#[derive(Clone, Debug)]
pub struct ManualImportVideoFacts {
    pub container_format: Option<String>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub video_width: Option<i32>,
    pub video_height: Option<i32>,
    pub duration_seconds: Option<i32>,
    pub disc: Option<scryer_media_types::DiscMetadata>,
    pub report: scryer_media_types::ProbeReport,
}

struct ManualImportFilePreview {
    file_path: String,
    file_name: String,
    size_bytes: i64,
    video_facts: Option<ManualImportVideoFacts>,
    quality: Option<String>,
    parsed_season: Option<u32>,
    parsed_episodes: Vec<u32>,
    suggested_episode_id: Option<String>,
    /// Every episode the file is suggested to cover, in parsed order. Empty
    /// when no suggestion resolved; a single entry mirrors
    /// `suggested_episode_id`.
    suggested_episode_ids: Vec<String>,
    suggested_episode_label: Option<String>,
    suggested_series_movie_link_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ManualImportSeriesMovieTarget {
    pub series_movie_link_id: String,
    pub movie_title: String,
    pub year: Option<i32>,
    pub runtime_minutes: Option<i32>,
}

/// Internal file metadata used to construct a server-owned manual-import selection.
struct ManualImportPreview {
    files: Vec<ManualImportFilePreview>,
}

/// A file selected from a server-owned manual-import selection. Its source path remains internal.
pub struct ManualImportSelectionFilePreview {
    pub candidate_id: String,
    pub file_name: String,
    pub size_bytes: i64,
    pub video_facts: Option<ManualImportVideoFacts>,
    /// For a movie, on the largest file of a disc folder: the folder's
    /// titles to pick the film from. That clip stands for the disc.
    pub disc_folder: Option<crate::DiscFolderTitles>,
    pub quality: Option<String>,
    pub parsed_season: Option<u32>,
    pub parsed_episodes: Vec<u32>,
    pub suggested_episode_id: Option<String>,
    /// Every episode the file is suggested to cover, in parsed order. Empty
    /// when no suggestion resolved; a single entry mirrors
    /// `suggested_episode_id`.
    pub suggested_episode_ids: Vec<String>,
    pub suggested_episode_label: Option<String>,
    pub suggested_series_movie_link_id: Option<String>,
}

pub struct ManualImportSelectionPreview {
    pub selection_id: String,
    pub archive_extraction_needed: bool,
    pub files: Vec<ManualImportSelectionFilePreview>,
    pub available_episodes: Vec<scryer_domain::Episode>,
    pub available_series_movies: Vec<ManualImportSeriesMovieTarget>,
}

/// The only client-controlled portion of a manual-import mapping.
#[derive(Clone, Debug)]
pub struct ManualImportCandidateMapping {
    pub candidate_id: String,
    /// Every episode this file covers. Empty means the mapping is not
    /// episodic. A well-named multi-episode file carries more than one.
    pub episode_ids: Vec<String>,
    pub series_movie_link_id: Option<String>,
    pub disc_selection: Option<scryer_media_types::DiscSelection>,
    /// The title's quality profile this file is imported for. `None` keeps
    /// the download's own.
    pub profile_slot: Option<scryer_domain::ProfileSlot>,
}

async fn manual_import_preview_targets(
    app: &AppUseCase,
    title_id: &str,
) -> AppResult<(
    Vec<scryer_domain::Episode>,
    Vec<ManualImportSeriesMovieTarget>,
)> {
    let collections = app
        .services
        .catalog
        .shows
        .list_collections_for_title(title_id)
        .await?;
    let mut all_episodes = Vec::new();
    for collection in &collections {
        let episodes = app
            .services
            .catalog
            .shows
            .list_episodes_for_collection(&collection.id)
            .await?;
        all_episodes.extend(episodes);
    }

    let series_movies = app
        .services
        .catalog
        .shows
        .list_series_movie_links_for_title(title_id)
        .await?
        .into_iter()
        .map(|link| ManualImportSeriesMovieTarget {
            series_movie_link_id: link.id,
            movie_title: link.movie.title,
            year: link.movie.year,
            runtime_minutes: link.movie.runtime_minutes,
        })
        .collect();

    Ok((all_episodes, series_movies))
}

fn manual_import_source_unavailable() -> AppError {
    AppError::not_found_reason(
        crate::ImportReason::SourceUnavailable,
        MANUAL_IMPORT_SOURCE_UNAVAILABLE.to_string(),
    )
}

pub(crate) async fn resolve_current_manual_import_source(
    app: &AppUseCase,
    actor: &User,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    title_id: &str,
) -> AppResult<CompletedDownload> {
    let client_id = client_id.trim();
    let client_type = client_type.trim();
    let download_client_item_id = download_client_item_id.trim();
    let authorized = authorize_manual_import_source(
        app,
        actor,
        client_id,
        client_type,
        download_client_item_id,
        title_id,
    )
    .await?;
    resolve_authorized_manual_import_source(app, &authorized.identity).await
}

struct AuthorizedManualImportSource {
    identity: ClientJobLocator,
    /// The download that owns the client job now, when one is bound to it.
    canonical_download_id: Option<scryer_domain::download_identity::DownloadId>,
    title: scryer_domain::Title,
}

async fn authorize_manual_import_source(
    app: &AppUseCase,
    actor: &User,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    title_id: &str,
) -> AppResult<AuthorizedManualImportSource> {
    if client_id.is_empty() || client_type.is_empty() || download_client_item_id.is_empty() {
        return Err(manual_import_source_unavailable());
    }

    let source_identity =
        ClientJobLocator::new(Some(client_id), client_type, download_client_item_id);
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(title_id)
        .await?
        .ok_or_else(manual_import_source_unavailable)?;
    app.require_library_permission(
        actor,
        &title.library_id,
        scryer_domain::LibraryPermission::ResolveImports,
    )
    .await?;

    // The grab the download was made by names the only title it may go to.
    // When that grab is unknown, the job's recorded grabs do: a torrent grabbed
    // for two titles may be imported into either, and into no third one.
    let canonical_download_id = active_canonical_download_id(app, &source_identity).await?;
    let submissions =
        match titled_submission_of_download(app, canonical_download_id.as_ref()).await? {
            Some(submission) => vec![submission],
            None => {
                app.services
                    .workflow
                    .download_submissions
                    .list_by_client_item_id(&source_identity)
                    .await?
            }
        };
    let mut grabs = submissions
        .iter()
        .filter(|submission| !matches!(&submission.scope, crate::SubmissionScope::Orphan))
        .peekable();
    if grabs.peek().is_some() && !grabs.any(|submission| submission.title_id == title.id) {
        return Err(manual_import_source_unavailable());
    }

    Ok(AuthorizedManualImportSource {
        identity: source_identity,
        canonical_download_id,
        title,
    })
}

async fn resolve_authorized_manual_import_source(
    app: &AppUseCase,
    identity: &ClientJobLocator,
) -> AppResult<CompletedDownload> {
    if let Some(handle) = app.runtime.acquisition.tracked_download_handle.as_ref() {
        match handle.completed_source(identity.clone()).await {
            Ok(Some(mut completed)) if completed_download_matches_source(&completed, identity) => {
                if retained_manual_import_source_is_admitted(app, identity, &completed).await? {
                    // The row of a download held from import is kept as its
                    // client reported it.
                    remap_completed_download_for_client(app, &mut completed).await;
                    return Ok(completed);
                }
                return Err(manual_import_source_unavailable());
            }
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    client_id = ?identity.client_id,
                    client_type = %identity.client_type,
                    download_client_item_id = %identity.item_id,
                    "retained manual-import source lookup failed; falling back to live lookup"
                );
            }
        }
    }

    resolve_live_manual_import_source(app, identity).await
}

async fn retained_manual_import_source_is_admitted(
    app: &AppUseCase,
    identity: &ClientJobLocator,
    completed: &CompletedDownload,
) -> AppResult<bool> {
    let has_scryer_submission = app
        .services
        .workflow
        .download_submissions
        .find_by_client_item_id(identity)
        .await?
        .as_ref()
        .is_some_and(crate::import_parameters::submission_has_scryer_origin);
    Ok(app
        .completed_download_admission(has_scryer_submission, completed, None)
        .await
        == crate::services::CompletedDownloadAdmission::Admitted)
}

async fn resolve_live_manual_import_source(
    app: &AppUseCase,
    identity: &ClientJobLocator,
) -> AppResult<CompletedDownload> {
    let mut completed = match app
        .resolve_manual_import_source(
            identity.client_id.as_deref(),
            Some(identity.client_type.as_str()),
            identity.item_id.as_str(),
        )
        .await?
    {
        crate::ManualImportSourceResolution::Eligible {
            completed: Some(completed),
        } => *completed,
        _ => return Err(manual_import_source_unavailable()),
    };

    if !completed_download_matches_source(&completed, identity) {
        return Err(manual_import_source_unavailable());
    }
    remap_completed_download_for_client(app, &mut completed).await;

    Ok(completed)
}

fn completed_download_matches_source(
    completed: &CompletedDownload,
    identity: &ClientJobLocator,
) -> bool {
    completed
        .client_id
        .eq_ignore_ascii_case(identity.client_id.as_deref().unwrap_or_default())
        && completed
            .client_type
            .eq_ignore_ascii_case(identity.client_type.as_str())
        && completed.download_client_item_id == identity.item_id
}

fn import_record_proves_prior_import(record: &ImportRecord, current_import_id: &str) -> bool {
    if record.id == current_import_id {
        return false;
    }

    let canonical_result = record
        .result_json
        .as_deref()
        .and_then(|json| scryer_codec::json::from_str::<scryer_domain::ImportResult>(json).ok());
    match record.status {
        ImportStatus::Completed if record.import_type != ImportType::ManualImport => true,
        ImportStatus::Completed => canonical_result.is_some_and(|result| {
            result.decision == ImportDecision::Imported
                || result.skip_reason == Some(ImportSkipReason::AlreadyImported)
        }),
        ImportStatus::Skipped => canonical_result
            .is_some_and(|result| result.skip_reason == Some(ImportSkipReason::AlreadyImported)),
        _ => false,
    }
}

/// Whether another record already imported this source, so this manual
/// import can mark the download imported without placing anything. Neither
/// another record nor the download's tracked state counts while one of the
/// download's imports ended where only the operator can settle what is on
/// disk: that refusal is returned instead, and the import stays blocked.
async fn manual_import_source_was_already_imported(
    app: &AppUseCase,
    source: &AuthorizedManualImportSource,
    current_import_id: &str,
) -> AppResult<bool> {
    let tracked_imported = app
        .services
        .workflow
        .download_submissions
        .get_tracked_state(&source.identity)
        .await?
        .as_deref()
        .and_then(TrackedDownloadState::from_str_opt)
        .is_some_and(TrackedDownloadState::counts_as_imported);
    if !tracked_imported
        && crate::facet_definition(&source.title.facet).title_files
            != crate::TitleFiles::OnePrimary
    {
        return Ok(false);
    }

    let records = app
        .services
        .workflow
        .imports
        .list_imports_for_identities(std::slice::from_ref(&source.identity))
        .await?;
    // Another title's import of the same torrent proves nothing about this
    // download.
    let proven = tracked_imported
        || !import_records_of_download(
            app,
            records
                .iter()
                .filter(|record| import_record_proves_prior_import(record, current_import_id))
                .cloned()
                .collect(),
            source.canonical_download_id.as_ref(),
        )
        .await?
        .is_empty();
    if !proven {
        return Ok(false);
    }
    match records
        .iter()
        .find_map(|record| unresolved_reconciliation(record, current_import_id))
    {
        Some(refusal) => Err(refusal),
        None => Ok(true),
    }
}

/// The refusal a record of the download still stands on: its latest result
/// ended where only the operator can settle what is on disk. The refusal
/// carries the record's own reason code where it names a known one.
fn unresolved_reconciliation(record: &ImportRecord, current_import_id: &str) -> Option<AppError> {
    if record.id == current_import_id {
        return None;
    }
    let message = format!(
        "import {} of this download still needs manual reconciliation; another import is no proof this one was imported",
        record.id
    );
    if manual_import_record_requires_reconciliation(record) {
        return Some(AppError::ManualReconciliationRequired(message));
    }
    let result = record
        .result_json
        .as_deref()
        .and_then(|json| scryer_codec::json::from_str::<scryer_domain::ImportResult>(json).ok())
        .filter(|result| result.needs_reconciliation)?;
    let reason = result.reason_code.as_deref().and_then(|code| {
        crate::error_reasons::import::ALL
            .iter()
            .copied()
            .find(|known| *known == code)
    });
    Some(match reason {
        Some(reason) => AppError::ManualReconciliationRefused {
            message,
            reason,
            facts: Vec::new(),
        },
        None => AppError::ManualReconciliationRequired(message),
    })
}

fn source_path_canonical(source_path: &Path) -> AppResult<PathBuf> {
    Disk::process()
        .canonicalize_blocking(source_path)
        .map_err(|err| {
            let err = std::io::Error::from(err);
            manual_import_io_error(
                &err,
                format!(
                    "manual import path is not accessible: {} ({err})",
                    source_path.display()
                ),
            )
        })
}

fn source_entry_location_under_parent(source_path: &Path) -> AppResult<PathBuf> {
    let parent = source_path.parent().ok_or_else(|| {
        AppError::validation_refused(
            crate::ImportReason::ManualImportFileInvalid,
            format!(
                "manual import file must have a parent directory: {}",
                source_path.display()
            ),
        )
    })?;
    let file_name = source_path.file_name().ok_or_else(|| {
        AppError::validation_refused(
            crate::ImportReason::ManualImportFileInvalid,
            format!(
                "manual import file must have a file name: {}",
                source_path.display()
            ),
        )
    })?;
    let parent = source_path_canonical(parent)?;
    Ok(parent.join(file_name))
}

/// The kind and size a followed reading shows, or an I/O error when it does
/// not say; a refused read stays a permission error.
fn followed_manual_import_entry(reading: PathReading) -> std::io::Result<(EntryKind, u64)> {
    match reading {
        PathReading::Known { kind, len, .. } if kind != EntryKind::File || len.is_some() => {
            Ok((kind, len.unwrap_or(0)))
        }
        PathReading::Missing { .. } => Err(std::io::ErrorKind::NotFound.into()),
        reading if reading.unreachable_cause() == Some(reason::DISK_PERMISSION_DENIED) => {
            Err(std::io::ErrorKind::PermissionDenied.into())
        }
        reading => Err(std::io::Error::other(
            reading
                .unknown_reason()
                .unwrap_or(reason::DISK_PATH_UNREACHABLE),
        )),
    }
}

/// The canonical path of a manual import source that must lie under
/// `trusted_root`, with the size it read for that file. A link under the root
/// whose target is a regular file outside it answers with the link's own
/// location (its canonical parent joined with its name) instead, so the link
/// is what gets imported. The root is read only
/// when the source lies outside
/// it: a source strictly under the resolved root proves the root is a
/// directory, and a source that is the root is answered by its own reading.
fn canonical_manual_import_source_with_metadata(
    source_path: &Path,
    trusted_root: &Path,
) -> AppResult<(PathBuf, u64)> {
    let disk = Disk::process();
    let root_error = |err: std::io::Error| {
        manual_import_io_error(
            &err,
            format!(
                "manual import source root is not accessible: {} ({err})",
                trusted_root.display()
            ),
        )
    };
    let file_error = |err: std::io::Error| {
        manual_import_io_error(
            &err,
            format!(
                "manual import file is not accessible: {} ({err})",
                source_path.display()
            ),
        )
    };
    let canonical_trusted_root = disk
        .canonicalize_blocking(trusted_root)
        .map_err(|err| root_error(err.into()))?;
    let canonical = disk
        .canonicalize_blocking(source_path)
        .map_err(|err| file_error(err.into()))?;
    let outside = || {
        AppError::validation_refused(
            crate::ImportReason::ManualImportFileOutsideTrustedSourceRoot,
            format!(
                "manual import file is outside the trusted source root: {}",
                source_path.display()
            ),
        )
    };
    let not_file_or_directory = || {
        AppError::validation_refused(
            crate::ImportReason::ManualImportSourceRootNotFileDirectory,
            format!(
                "manual import source root is not a file or directory: {}",
                trusted_root.display()
            ),
        )
    };
    let not_file = || {
        AppError::validation_refused(
            crate::ImportReason::ManualImportSourceNotFile,
            format!(
                "manual import source is not a file: {}",
                source_path.display()
            ),
        )
    };
    let entry_inside_root = || -> AppResult<PathBuf> {
        let entry = source_entry_location_under_parent(source_path)?;
        if entry.starts_with(&canonical_trusted_root) {
            return Ok(entry);
        }
        Err(AppError::validation_refused(
            crate::ImportReason::ManualImportFilePathOutsideTrustedSourceRoot,
            format!(
                "manual import file path is outside the trusted source root: {}",
                source_path.display()
            ),
        ))
    };

    if canonical == canonical_trusted_root {
        return match followed_manual_import_entry(disk.follow_blocking(&canonical))
            .map_err(root_error)?
        {
            (EntryKind::File, len) => Ok((canonical, len)),
            (EntryKind::Directory, _) => entry_inside_root().and_then(|_| Err(not_file())),
            _ => Err(not_file_or_directory()),
        };
    }
    if !canonical.starts_with(&canonical_trusted_root) {
        return match followed_manual_import_entry(disk.follow_blocking(&canonical_trusted_root))
            .map_err(root_error)?
            .0
        {
            EntryKind::File => Err(outside()),
            EntryKind::Directory => {
                // An entry that sits under the root while its resolved path
                // does not is a link out of the root, as mount-style download
                // clients leave in their completed folder. A link to a regular
                // file is accepted under the link's own location, so the
                // importer receives the link and places it the way automatic
                // import does. Every other target stays outside the root.
                let entry = entry_inside_root()?;
                match followed_manual_import_entry(disk.follow_blocking(&canonical))
                    .map_err(file_error)?
                {
                    (EntryKind::File, len) => Ok((entry, len)),
                    _ => Err(outside()),
                }
            }
            _ => Err(not_file_or_directory()),
        };
    }

    entry_inside_root()?;
    match followed_manual_import_entry(disk.follow_blocking(&canonical)).map_err(file_error)? {
        (EntryKind::File, len) => Ok((canonical, len)),
        _ => Err(not_file()),
    }
}

#[cfg(test)]
fn validate_manual_import_source_under_trusted_root(
    source_path: &Path,
    trusted_root: &Path,
) -> AppResult<()> {
    canonical_manual_import_source_with_metadata(source_path, trusted_root).map(drop)
}

#[derive(Clone, Debug)]
pub(crate) struct QualifiedManualImportVideo {
    pub(crate) source_entry_path: PathBuf,
    pub(crate) canonical_path: PathBuf,
    pub(crate) size_bytes: i64,
    pub(crate) video_facts: Option<ManualImportVideoFacts>,
}

pub(crate) async fn qualify_manual_import_video_candidate(
    source_path: &Path,
    trusted_root: &Path,
) -> AppResult<Option<QualifiedManualImportVideo>> {
    let canonical = canonical_manual_import_source_with_metadata(source_path, trusted_root)?;
    qualify_manual_import_video_canonical(source_path, canonical).await
}

/// [`qualify_manual_import_video_candidate`] under `download_root` when the
/// source lies there, otherwise under `trusted_root`. The containment check
/// under the download root already resolved the source, so that answer is
/// used as is instead of resolving it a second time.
pub(crate) async fn qualify_manual_import_video_under_roots(
    source_path: &Path,
    download_root: Option<&Path>,
    trusted_root: &Path,
) -> AppResult<Option<QualifiedManualImportVideo>> {
    let canonical = match download_root
        .and_then(|root| canonical_manual_import_source_with_metadata(source_path, root).ok())
    {
        Some(canonical) => canonical,
        None => canonical_manual_import_source_with_metadata(source_path, trusted_root)?,
    };
    qualify_manual_import_video_canonical(source_path, canonical).await
}

/// [`qualify_manual_import_video_candidate`] for a source whose canonical
/// path and size [`canonical_manual_import_source_with_metadata`] just
/// returned.
async fn qualify_manual_import_video_canonical(
    source_path: &Path,
    (canonical_path, len): (PathBuf, u64),
) -> AppResult<Option<QualifiedManualImportVideo>> {
    Disk::process()
        .open(canonical_path.clone(), crate::disk::Open::read())
        .await
        .map_err(|error| {
            let error = std::io::Error::from(error);
            manual_import_io_error(
                &error,
                format!(
                    "manual import file is not accessible: {} ({error})",
                    source_path.display()
                ),
            )
        })?;
    let has_known_video_extension = is_video_file(source_path);
    if len == 0 {
        return Ok(None);
    }

    let is_disc_image = scryer_domain::is_disc_image(&canonical_path);
    if has_known_video_extension && !is_disc_image {
        return Ok(Some(QualifiedManualImportVideo {
            source_entry_path: source_path.to_path_buf(),
            canonical_path,
            size_bytes: i64::try_from(len).unwrap_or(i64::MAX),
            video_facts: None,
        }));
    }

    if !is_disc_image && !opaque_video_probe_applies(source_path, len) {
        return Ok(None);
    }

    let probe_path = canonical_path.clone();
    let named = source_path.to_path_buf();
    let video_facts = tokio::task::spawn_blocking(move || {
        crate::nice_thread();
        probe_video_content(&probe_path, is_disc_image, &named)
    })
    .await
    .map_err(|error| {
        AppError::Repository(format!("manual import media probe failed: {error}"))
    })??;
    let Some(video_facts) = video_facts else {
        return Ok(None);
    };

    Ok(Some(QualifiedManualImportVideo {
        source_entry_path: source_path.to_path_buf(),
        canonical_path,
        size_bytes: i64::try_from(len).unwrap_or(i64::MAX),
        video_facts: Some(video_facts),
    }))
}

async fn discover_manual_import_video_candidates(
    source: impl Into<ImportSource>,
) -> AppResult<Vec<QualifiedManualImportVideo>> {
    let source = source.into();
    let trusted_root = source.root();
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut gone = None;
    for scan_root in source.scan_roots()? {
        let root_reading = Disk::process().follow(scan_root).await;
        let root_kind = match followed_manual_import_entry(root_reading) {
            Ok((kind, _)) => kind,
            Err(error) => {
                let refused = manual_import_io_error(
                    &error,
                    format!(
                        "manual import source root is not accessible: {} ({error})",
                        scan_root.display()
                    ),
                );
                // A listed file an earlier import moved away leaves the rest.
                if source.lists_files() && error.kind() == std::io::ErrorKind::NotFound {
                    gone.get_or_insert(refused);
                    continue;
                }
                return Err(refused);
            }
        };
        if root_kind == EntryKind::File {
            paths.push(scan_root.to_path_buf());
        } else {
            paths.extend(
                crate::filesystem_walk::FilesystemWalker::new()
                    .skip_unreadable_subdirectories()
                    .confine_to_root()
                    .walk(scan_root)?
                    .into_iter()
                    .flat_map(|entry| entry.files.into_iter()),
            );
        }
    }
    paths.retain(|path| source.owns(path));
    if paths.is_empty()
        && let Some(refused) = gone
    {
        return Err(refused);
    }

    let mut candidates: Vec<QualifiedManualImportVideo> = Vec::new();
    let mut candidate_indexes: std::collections::HashMap<PathBuf, usize> =
        std::collections::HashMap::new();
    let mut first_error = None;
    for path in paths {
        match qualify_manual_import_video_candidate(&path, trusted_root).await {
            Ok(Some(candidate)) => {
                if let Some(index) = candidate_indexes.get(&candidate.canonical_path).copied() {
                    let existing = &mut candidates[index];
                    if is_video_file(&candidate.source_entry_path)
                        && !is_video_file(&existing.source_entry_path)
                    {
                        *existing = candidate;
                    }
                } else {
                    candidate_indexes.insert(candidate.canonical_path.clone(), candidates.len());
                    candidates.push(candidate);
                }
            }
            Ok(None) => {}
            Err(error) => {
                tracing::debug!(
                    path = %path.display(),
                    error = %error,
                    "skipping unavailable manual import candidate"
                );
                first_error.get_or_insert(error);
            }
        }
    }
    if candidates.is_empty()
        && let Some(error) = first_error
    {
        return Err(error);
    }
    Ok(candidates)
}

/// Scan a completed download's directory and attempt to auto-match files to episodes.
async fn preview_manual_import(
    app: &AppUseCase,
    source: impl Into<ImportSource>,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
    available_episodes: &[scryer_domain::Episode],
) -> AppResult<ManualImportPreview> {
    let source = source.into();
    let source_dir = source.root();
    let title_id = title.id.as_str();
    let facet = &title.facet;
    // Series/anime: recursive, no sample filtering — the user maps every file
    // explicitly and small specials are legitimate. Movies: a movie import
    // lands exactly one primary file, so sample-named files never become
    // candidates (offering one only invites a mapping that would be recorded
    // as skipped). Name only, never size: the automatic movie path does not
    // size-filter either, and a legitimately small movie must stay importable
    // by hand.
    let mut video_files = discover_manual_import_video_candidates(&source).await?;
    if crate::facet_definition(facet).title_files == crate::TitleFiles::OnePrimary {
        video_files.retain(|candidate| !is_sample_named_file(&candidate.source_entry_path));
    }
    let mut grabbed_episode_ids = match release_evidence.scope() {
        Some(SubmissionScope::Episode { episode_id }) => HashSet::from([episode_id.clone()]),
        Some(SubmissionScope::EpisodeSet { episode_ids }) => episode_ids.iter().cloned().collect(),
        Some(SubmissionScope::Collection { collection_id }) => available_episodes
            .iter()
            .filter(|episode| episode.collection_id.as_deref() == Some(collection_id))
            .map(|episode| episode.id.clone())
            .collect(),
        Some(
            SubmissionScope::Title | SubmissionScope::SeriesMovie { .. } | SubmissionScope::Orphan,
        )
        | None => HashSet::new(),
    };
    // Loaded once for the whole preview: the release numbering this title's
    // groups use, when the catalog stores one — community (per-cour) numbering
    // for anime, a TVDB alternate order for an ordinary series. `None` for
    // every title whose upstream numbering matches the catalog's, which is
    // almost all of them.
    let anime_numbering_bridge = app
        .services
        .catalog
        .shows
        .get_anime_numbering_bridge(title_id)
        .await?;
    // A verified pack vouches for every standard episode in the seasons its
    // release name declares, not only the season (or episode set) the grab was
    // scoped to: a two-season pack grabbed for season 1 imports its season 2
    // members automatically, so Manual Import keeps their suggestions instead
    // of erasing them as "outside the grab".
    let pack_verification = verified_episode_pack(
        release_evidence,
        title,
        available_episodes,
        anime_numbering_bridge.as_ref(),
        Some(&grabbed_episode_ids),
        // The preview has no download completion time in hand; each member
        // below reads its own file's mtime instead.
        None,
    );
    let unresolved_pack = matches!(&pack_verification, EpisodePackVerification::Unresolved);
    let verified_pack = match pack_verification {
        EpisodePackVerification::Verified(pack) => Some(pack),
        EpisodePackVerification::NotPack | EpisodePackVerification::Unresolved => None,
    };
    let exact_pack_scope = verified_pack
        .as_ref()
        .is_some_and(|pack| pack.exact_episode_ids.is_some());
    if let Some(pack) = verified_pack.as_ref() {
        let vouched_episode_ids = available_episodes
            .iter()
            .filter(|episode| pack.vouches_for(episode))
            .map(|episode| episode.id.clone())
            .collect::<HashSet<_>>();
        if pack.exact_episode_ids.is_some() {
            // Translation is a proof of this bounded set, not permission to
            // keep the collection scope that happened to acquire it.
            grabbed_episode_ids = vouched_episode_ids;
        } else {
            grabbed_episode_ids.extend(vouched_episode_ids);
        }
    }
    let grabbed_series_movie_link_id = match release_evidence.scope() {
        Some(SubmissionScope::SeriesMovie {
            series_movie_link_id,
        }) => Some(series_movie_link_id.clone()),
        _ => None,
    };
    let grabbed_fallback_path = (grabbed_episode_ids.len() == 1
        || grabbed_series_movie_link_id.is_some())
    .then(|| {
        video_files
            .iter()
            .max_by_key(|candidate| candidate.size_bytes)
            .map(|candidate| candidate.source_entry_path.clone())
    })
    .flatten();
    let expected_pack_episode_ids = match (verified_pack.as_ref(), release_evidence.scope()) {
        (Some(pack), _) if pack.exact_episode_ids.is_some() => pack.exact_episode_ids.clone(),
        (Some(_), Some(scope)) => {
            expected_episode_ids_from_submission_scope(app, title, scope, false).await
        }
        _ => None,
    };
    let mut leading_suggestions = HashMap::new();
    let mut leading_counts = HashMap::<String, usize>::new();
    if let Some(pack) = verified_pack.as_ref() {
        for candidate in &video_files {
            let path = &candidate.source_entry_path;
            if let PlannedMemberDraft::Resolved(episodes) = plan_episode_pack_member(
                title,
                source_dir,
                path,
                available_episodes,
                anime_numbering_bridge.as_ref(),
                file_reference_date(path),
                Some(pack),
            ) {
                for episode in &episodes {
                    *leading_counts.entry(episode.id.clone()).or_default() += 1;
                }
                let parsed = parsed_pack_member_for_catalog(title, path, available_episodes);
                if pack_member_episode_identity(title, path, &parsed, Some(pack)).is_none()
                    && let [episode] = episodes.as_slice()
                {
                    leading_suggestions.insert(path.clone(), episode.clone());
                }
            }
        }
    }
    leading_suggestions.retain(|_, episode| leading_counts.get(&episode.id) == Some(&1));

    // Built once for the whole preview: the context every file name is read
    // against. Facet, aliases, year and ids come from the title; the episode
    // list is the grab's intention — the episodes this grab covers (pack-vouched
    // members included), or the whole catalog when the grab named none. Without
    // it a member is read with a facet guessed from its own name, which for a
    // fansub-shaped name is no facet at all. Suggestions only: the import's
    // quality evidence still comes from the release name, never the file.
    let file_parse_context = {
        let intended = available_episodes
            .iter()
            .filter(|episode| grabbed_episode_ids.contains(&episode.id))
            .collect::<Vec<_>>();
        let episodes = if intended.is_empty() {
            available_episodes.iter().collect::<Vec<_>>()
        } else {
            intended
        };
        crate::quality::release_parser::build_release_parse_context_from_episodes(
            title,
            episodes,
            None,
            &std::collections::HashMap::new(),
        )
    };

    // Foreign downloads have no grabbed sub-target. Use the catalog's full movie
    // names before allowing their numeric title tokens to suggest an episode.
    let series_movie_links = if release_evidence.scope().is_none()
        && crate::facet_definition(facet).has_episodes
    {
        app.services
            .catalog
            .shows
            .list_series_movie_links_for_title(title_id)
            .await?
    } else {
        Vec::new()
    };

    // A title laid out by community seasons names its files by the layout;
    // index the laid-out episodes once so a file named that way is suggested
    // directly.
    let layout_episodes = if title.options.effective_library_numbering()
        == scryer_domain::LibraryNumbering::Community
    {
        manual_import_layout_index(
            available_episodes,
            title.options.library_layout_applied,
        )
    } else {
        HashMap::new()
    };

    // For each file, parse and attempt auto-match
    let mut previews = Vec::new();
    for candidate in &video_files {
        let path = &candidate.source_entry_path;
        let file_name = path
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or("unknown")
            .to_string();

        // File parsing is only for user-facing episode suggestions. It must
        // not become release/quality evidence for the later import. The
        // title's context is read first; when it yields no episode the old
        // contextless parse still runs, so no file that gets a suggestion
        // today can lose one.
        let mut parsed = source_video_stem(Some(path))
            .map(|stem| {
                normalize_release_title_signal(crate::parse_release_metadata_for_target(
                    &stem,
                    &file_parse_context,
                ))
            })
            .filter(|parsed| parsed.episode.is_some())
            .unwrap_or_else(|| parsed_release_from_file_stem(path));
        parsed.episode = pack_member_episode_identity(title, path, &parsed, verified_pack.as_ref());
        // Translate community anime numbering into the catalog's own before the
        // suggestion lookups, so a file named in per-cour numbering points at
        // the episode the user actually has. Inert without a bridge.
        let layout_match = parsed
            .episode
            .as_ref()
            .and_then(|episode| manual_import_layout_match(episode, &layout_episodes));
        let literal_parsed = parsed.clone();
        let mut numbering = if layout_match.is_some() {
            crate::anime_numbering::NumberingResolution::Unchanged
        } else {
            crate::anime_numbering::translate_release_numbering(
                anime_numbering_bridge.as_ref(),
                title,
                available_episodes,
                &mut parsed,
                file_reference_date(path),
            )
        };
        // A community season index can collide with an official season. The
        // recorded grab disambiguates that collision when every literal member
        // is inside its scope and the community reading is wholly outside it.
        // A named cour or an ambiguous reading is stronger evidence and must
        // still go through the normal refusal path.
        if matches!(
            &numbering,
            crate::anime_numbering::NumberingResolution::Resolved(candidate)
                if candidate.kind == crate::anime_numbering::NumberingCandidateKind::Community
                    && candidate.episode_ids.iter().all(|id| !grabbed_episode_ids.contains(id))
        ) && let Some(literal) = literal_parsed.episode.as_ref()
            && let Some(season) = literal.season
            && !literal.episode_numbers.is_empty()
            && literal.episode_numbers.iter().all(|number| {
                available_episodes.iter().any(|episode| {
                    episode.season_number.as_deref() == Some(season.to_string().as_str())
                        && episode.episode_number.as_deref() == Some(number.to_string().as_str())
                        && grabbed_episode_ids.contains(&episode.id)
                })
            })
        {
            parsed = literal_parsed;
            numbering = crate::anime_numbering::NumberingResolution::Unchanged;
        }
        // Several readings fit equally well: suggest nothing rather than the
        // wrong episode, and let the user pick.
        let numbering_ambiguous = numbering.is_ambiguous()
            || matches!(
                numbering,
                crate::anime_numbering::NumberingResolution::UnresolvedPack
            );
        if let Some(summary) = numbering.ambiguity_summary() {
            tracing::debug!(
                title_id = %title_id,
                file = %path.display(),
                readings = %summary,
                "manual import: anime numbering is ambiguous; leaving the episode unselected"
            );
        }
        // The quality shown is the one the import will score: the release
        // evidence parsed with the title's canonical context, never the file
        // name.
        let quality = release_evidence_quality_for_title(path, release_evidence, title);

        let mut suggested_episode_id = layout_match.map(|episode| episode.id.clone());
        let mut suggested_episode_label = layout_match.map(manual_import_episode_label);
        let mut parsed_season = None;
        let mut parsed_episodes = Vec::new();

        if let Some(ref ep_meta) = parsed.episode {
            parsed_season = ep_meta.season;
            parsed_episodes = ep_meta.episode_numbers.clone();

            let season_str = ep_meta
                .season
                .map(|s| s.to_string())
                .unwrap_or_else(|| "1".to_string());
            if let Some(ep_num) = ep_meta
                .episode_numbers
                .first()
                .filter(|_| !numbering_ambiguous && suggested_episode_id.is_none())
            {
                let ep_str = ep_num.to_string();
                if let Ok(Some(episode)) = app
                    .services
                    .catalog
                    .shows
                    .find_episode_by_title_and_numbers(title_id, &season_str, &ep_str)
                    .await
                {
                    suggested_episode_id = Some(episode.id.clone());
                    suggested_episode_label = Some(
                        if episode
                            .absolute_number
                            .as_deref()
                            .is_some_and(|value| !value.trim().is_empty())
                        {
                            manual_import_episode_label(&episode)
                        } else {
                            format!(
                                "S{:02}E{:02}{}",
                                ep_meta.season.unwrap_or(1),
                                ep_num,
                                episode
                                    .title
                                    .as_ref()
                                    .map(|title| format!(" - {title}"))
                                    .unwrap_or_default()
                            )
                        },
                    );
                }
            }

            // Anime absolute fallback. A resolved numbering already named the
            // catalog episode, and the absolute it stamped is the raw rendering
            // number rather than the title's matching scale, so it must not be
            // looked up again here.
            if suggested_episode_id.is_none()
                && !numbering_ambiguous
                && !matches!(
                    numbering,
                    crate::anime_numbering::NumberingResolution::Resolved(_)
                )
                && let Some(abs) = ep_meta.absolute_episode
            {
                let abs_str = abs.to_string();
                if let Ok(Some(episode)) = app
                    .services
                    .catalog
                    .shows
                    .find_episode_by_title_and_absolute_number(title_id, &abs_str)
                    .await
                {
                    suggested_episode_id = Some(episode.id.clone());
                    suggested_episode_label =
                        Some(manual_import_absolute_match_label(&episode, abs));
                }
            }
        }

        if suggested_episode_id.is_none()
            && let Some(episode) = reconcile_unresolved_scene_episode_from_scoped_release(
                app,
                title,
                release_evidence,
                path,
                video_files.len() > 1,
            )
            .await?
        {
            suggested_episode_id = Some(episode.id.clone());
            suggested_episode_label = Some(manual_import_episode_label(&episode));
        }

        if suggested_episode_id.is_none()
            && let Some(pack) = verified_pack.as_ref()
            && let ScopedPackMemberReconciliation::Resolved(episode_id) =
                reconcile_unresolved_pack_member_from_expected_scope(
                    title,
                    pack,
                    path,
                    available_episodes,
                    expected_pack_episode_ids.as_ref(),
                )
            && let Some(episode) = available_episodes
                .iter()
                .find(|episode| episode.id == episode_id)
        {
            suggested_episode_id = Some(episode.id.clone());
            suggested_episode_label = Some(manual_import_episode_label(episode));
        }

        let is_grabbed_fallback_path = grabbed_fallback_path
            .as_ref()
            .is_some_and(|fallback| fallback == path);
        let unresolved_leading_member =
            parsed.episode.is_none() && leading_numbered_pack_body(path).is_some();
        let scoped_suggestion = (!unresolved_pack && !numbering_ambiguous)
            .then(|| {
                manual_episode_suggestion_for_grabbed_scope(
                    suggested_episode_id.clone(),
                    &grabbed_episode_ids,
                    !exact_pack_scope
                        && !unresolved_leading_member
                        && manual_grabbed_episode_fallback_applies(
                            is_grabbed_fallback_path,
                            parsed.episode.as_ref(),
                        ),
                )
            })
            .flatten();
        if scoped_suggestion != suggested_episode_id {
            suggested_episode_label = scoped_suggestion.as_deref().and_then(|episode_id| {
                available_episodes
                    .iter()
                    .find(|episode| episode.id == episode_id)
                    .map(manual_import_episode_label)
            });
            suggested_episode_id = scoped_suggestion;
        }
        if unresolved_leading_member && let Some(episode) = leading_suggestions.get(path) {
            suggested_episode_id = Some(episode.id.clone());
            suggested_episode_label = Some(manual_import_episode_label(episode));
            parsed_season = catalog_episode_season(episode);
            parsed_episodes = catalog_episode_number(episode).into_iter().collect();
        }

        use crate::library::filename_parser::SeriesMovieFilenameMatch;
        let movie_match = if !unresolved_pack && !numbering_ambiguous {
            crate::library::filename_parser::match_series_movie_filename(
                &series_movie_links,
                &file_name,
                parsed.year,
            )
        } else {
            SeriesMovieFilenameMatch::NoMatch
        };
        let named_series_movie_link_id = match movie_match {
            SeriesMovieFilenameMatch::Unique(link) => Some(link.id.clone()),
            _ => None,
        };
        if !matches!(movie_match, SeriesMovieFilenameMatch::NoMatch) {
            suggested_episode_id = None;
            suggested_episode_label = None;
            parsed_season = None;
            parsed_episodes.clear();
        }

        // A well-named multi-episode file (`S01E27E28`) covers the whole set.
        // Suggest the set only when every parsed number resolves and the
        // single-episode pipeline already settled on the first of them: a
        // partial set would silently leave a sibling episode wanted, and a
        // scoped suggestion that pointed somewhere else must keep winning.
        let mut multi_suggestion: Option<(Vec<String>, String)> = None;
        if parsed_episodes.len() > 1
            && !numbering_ambiguous
            && let Some(first_suggestion) = suggested_episode_id.as_deref()
        {
            let season_str = parsed_season
                .map(|season| season.to_string())
                .unwrap_or_else(|| "1".to_string());
            let mut resolved = Vec::with_capacity(parsed_episodes.len());
            for number in &parsed_episodes {
                match app
                    .services
                    .catalog
                    .shows
                    .find_episode_by_title_and_numbers(title_id, &season_str, &number.to_string())
                    .await
                {
                    Ok(Some(episode)) => resolved.push(episode),
                    _ => {
                        resolved.clear();
                        break;
                    }
                }
            }
            if resolved.len() == parsed_episodes.len()
                && resolved
                    .first()
                    .is_some_and(|episode| episode.id == first_suggestion)
            {
                let label = manual_import_multi_episode_label(&resolved);
                multi_suggestion = Some((
                    resolved.into_iter().map(|episode| episode.id).collect(),
                    label,
                ));
            }
        }
        let (suggested_episode_ids, suggested_episode_label) = match multi_suggestion {
            Some((episode_ids, label)) => (episode_ids, Some(label)),
            None => (
                suggested_episode_id.iter().cloned().collect::<Vec<_>>(),
                suggested_episode_label,
            ),
        };

        previews.push(ManualImportFilePreview {
            file_path: path_to_stored_string(&candidate.canonical_path),
            file_name,
            size_bytes: candidate.size_bytes,
            video_facts: candidate.video_facts.clone(),
            quality,
            parsed_season,
            parsed_episodes,
            suggested_episode_id,
            suggested_episode_ids,
            suggested_episode_label,
            suggested_series_movie_link_id: named_series_movie_link_id.or_else(|| {
                grabbed_series_movie_link_id.clone().filter(|_| {
                    grabbed_fallback_path
                        .as_ref()
                        .is_some_and(|fallback| fallback == path)
                })
            }),
        });
    }

    Ok(ManualImportPreview { files: previews })
}

#[cfg(test)]
pub(crate) async fn preview_manual_import_episode_details_for_tests(
    app: &AppUseCase,
    source_dir: &Path,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
    available_episodes: &[scryer_domain::Episode],
) -> AppResult<Vec<(String, Option<u32>, Vec<u32>, Option<String>)>> {
    Ok(
        preview_manual_import(app, source_dir, title, release_evidence, available_episodes)
            .await?
            .files
            .into_iter()
            .map(|file| {
                (
                    file.file_name,
                    file.parsed_season,
                    file.parsed_episodes,
                    file.suggested_episode_id,
                )
            })
            .collect(),
    )
}

#[cfg(test)]
pub(crate) async fn preview_manual_import_suggested_episode_ids_for_tests(
    app: &AppUseCase,
    source_dir: &Path,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
    available_episodes: &[scryer_domain::Episode],
) -> AppResult<Vec<Option<String>>> {
    Ok(
        preview_manual_import(app, source_dir, title, release_evidence, available_episodes)
            .await?
            .files
            .into_iter()
            .map(|file| file.suggested_episode_id)
            .collect(),
    )
}

#[cfg(test)]
pub(crate) async fn preview_manual_import_suggested_episode_id_sets_for_tests(
    app: &AppUseCase,
    source_dir: &Path,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
    available_episodes: &[scryer_domain::Episode],
) -> AppResult<Vec<(Vec<String>, Option<String>)>> {
    Ok(
        preview_manual_import(app, source_dir, title, release_evidence, available_episodes)
            .await?
            .files
            .into_iter()
            .map(|file| (file.suggested_episode_ids, file.suggested_episode_label))
            .collect(),
    )
}

#[cfg(test)]
pub(crate) async fn preview_manual_import_suggested_targets_for_tests(
    app: &AppUseCase,
    source_dir: &Path,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
    available_episodes: &[scryer_domain::Episode],
) -> AppResult<Vec<(Option<String>, Option<String>)>> {
    Ok(
        preview_manual_import(app, source_dir, title, release_evidence, available_episodes)
            .await?
            .files
            .into_iter()
            .map(|file| {
                (
                    file.suggested_episode_id,
                    file.suggested_series_movie_link_id,
                )
            })
            .collect(),
    )
}

/// Whether the preview may pre-select the single grabbed episode for a file.
///
/// The grabbed episode is a starting point only for the largest video that
/// carries no episode evidence of its own. A file that positively parses to an
/// episode — inside or outside the grabbed scope — keeps its own parse (and is
/// left to the user when that parse falls outside the scope): "largest file"
/// says nothing about which episode a file that names a different one holds,
/// and pre-selecting the grabbed episode there would silently import the
/// wrong episode under the right number.
fn manual_grabbed_episode_fallback_applies(
    is_largest_video: bool,
    file_episode: Option<&crate::ParsedEpisodeMetadata>,
) -> bool {
    is_largest_video && file_episode.is_none()
}

/// Constrain a file's parsed episode suggestion to the grabbed scope.
///
/// A parsed suggestion inside the scope (or any suggestion when nothing was
/// grabbed) stands. Otherwise the single grabbed episode is offered only when
/// the caller established that the fallback applies to this file —
/// `manual_grabbed_episode_fallback_applies`, i.e. the largest video with no
/// episode parse of its own, so a file that parsed to an episode outside the
/// scope never gets the grabbed episode — and nothing is suggested otherwise.
fn manual_episode_suggestion_for_grabbed_scope(
    parsed_suggestion: Option<String>,
    grabbed_episode_ids: &HashSet<String>,
    grabbed_episode_fallback_applies: bool,
) -> Option<String> {
    if grabbed_episode_ids.is_empty()
        || parsed_suggestion
            .as_ref()
            .is_some_and(|episode_id| grabbed_episode_ids.contains(episode_id))
    {
        return parsed_suggestion;
    }
    if grabbed_episode_fallback_applies && grabbed_episode_ids.len() == 1 {
        return grabbed_episode_ids.iter().next().cloned();
    }
    None
}

/// Label for one file that covers several episodes, for example
/// `S01E27-E28 · Episode A / Episode B`.
///
/// The numbers come from the catalog rows, not the file name, so the label
/// names the episodes the import will actually link.
fn manual_import_multi_episode_label(episodes: &[scryer_domain::Episode]) -> String {
    let digits = |value: Option<&str>| {
        let digits = value
            .unwrap_or_default()
            .chars()
            .filter(char::is_ascii_digit)
            .collect::<String>();
        if digits.is_empty() {
            "??".to_string()
        } else {
            digits
        }
    };
    let season = episodes
        .first()
        .map(|episode| digits(episode.season_number.as_deref()))
        .unwrap_or_else(|| "??".to_string());
    let numbers = episodes
        .iter()
        .map(|episode| format!("E{:0>2}", digits(episode.episode_number.as_deref())))
        .collect::<Vec<_>>()
        .join("-");
    let titles = episodes
        .iter()
        .filter_map(|episode| {
            episode
                .title
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
        })
        .collect::<Vec<_>>()
        .join(" / ");
    let numbering = format!("S{season:0>2}{numbers}");
    if titles.is_empty() {
        numbering
    } else {
        format!("{numbering} · {titles}")
    }
}

/// The label for a suggestion found by the file's absolute number. The label
/// renders the episode's raw absolute like every other renderer; when the
/// title matches on its contiguous scale and the file's number differs from
/// that raw number, the label also names the number the file was matched on,
/// so `- 51` suggesting `S01E51 · Absolute 53` does not read as a mismatch.
fn manual_import_absolute_match_label(episode: &scryer_domain::Episode, matched: u32) -> String {
    let label = manual_import_episode_label(episode);
    let raw = episode
        .absolute_number
        .as_deref()
        .and_then(|value| value.trim().parse::<u32>().ok());
    if raw.is_none_or(|raw| raw == matched) {
        return label;
    }
    match label.split_once(" — ") {
        Some((numbering, title)) => format!("{numbering} (file {matched}) — {title}"),
        None => format!("{label} (file {matched})"),
    }
}

/// Laid-out episodes by their layout season and episode. A pair two episodes
/// claim is left out, so it never suggests either. Until `layout_applied`, a
/// pair the official numbering gives to a different episode is left out too:
/// a file may still carry its official numbers, so it goes through the usual
/// translation and ambiguity handling instead.
fn manual_import_layout_index(
    episodes: &[scryer_domain::Episode],
    layout_applied: bool,
) -> HashMap<(u32, u32), &scryer_domain::Episode> {
    let mut index = HashMap::new();
    let mut ambiguous = HashSet::new();
    for episode in episodes {
        let Some(layout) = episode.layout.as_ref() else {
            continue;
        };
        let (Ok(season), Ok(number)) = (
            u32::try_from(layout.season_number),
            u32::try_from(layout.episode_number),
        ) else {
            continue;
        };
        if season == 0 || number == 0 {
            continue;
        }
        if index.insert((season, number), episode).is_some() {
            ambiguous.insert((season, number));
        }
    }
    for key in ambiguous {
        index.remove(&key);
    }
    if !layout_applied && !index.is_empty() {
        for episode in episodes {
            if let Some(pair) = scryer_domain::official_episode_pair(episode)
                && index
                    .get(&pair)
                    .is_some_and(|laid_out| laid_out.id != episode.id)
            {
                index.remove(&pair);
            }
        }
    }
    index
}

/// The laid-out episode a file name points at: its first episode, when every
/// episode number the name carries is laid out. A file naming one number
/// that is not laid out goes through the usual translation instead, so a
/// multi-episode file is never matched on its first number alone.
fn manual_import_layout_match<'a>(
    parsed: &crate::ParsedEpisodeMetadata,
    index: &HashMap<(u32, u32), &'a scryer_domain::Episode>,
) -> Option<&'a scryer_domain::Episode> {
    if index.is_empty()
        || parsed.full_season
        || parsed.is_partial_season
        || parsed.is_multi_season
        || parsed.is_series_pack
        || parsed.special_kind.is_some()
    {
        return None;
    }
    let season = parsed.season.filter(|season| *season > 0)?;
    let (first, rest) = parsed.episode_numbers.split_first()?;
    if rest
        .iter()
        .any(|number| !index.contains_key(&(season, *number)))
    {
        return None;
    }
    index.get(&(season, *first)).copied()
}

fn manual_import_episode_label(episode: &scryer_domain::Episode) -> String {
    if let Some(absolute) = episode
        .absolute_number
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let normalized_number = |value: Option<&str>| {
            let digits = value
                .unwrap_or_default()
                .chars()
                .filter(char::is_ascii_digit)
                .collect::<String>();
            if digits.is_empty() {
                "??".to_string()
            } else {
                digits
            }
        };
        let season = normalized_number(episode.season_number.as_deref());
        let number = normalized_number(episode.episode_number.as_deref());
        let title = episode
            .title
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!(" — {value}"))
            .unwrap_or_default();
        return format!("S{season:0>2}E{number:0>2} · Absolute {absolute}{title}");
    }

    episode.episode_label.clone().unwrap_or_else(|| {
        let season = episode.season_number.as_deref().unwrap_or("1");
        let number = episode.episode_number.as_deref().unwrap_or("?");
        format!(
            "S{season:0>2}E{number:0>2}{}",
            episode
                .title
                .as_ref()
                .map(|title| format!(" - {title}"))
                .unwrap_or_default()
        )
    })
}

fn reusable_manual_archive_workspace(
    selection: &crate::ManualImportSelection,
) -> Option<(PathBuf, String)> {
    let workspace = selection.archive_workspace_root.as_deref()?;
    if selection.trusted_source_root.trim().is_empty() {
        return None;
    }
    let existing_root = Disk::process()
        .canonicalize_blocking(&stored_path_to_path_buf(workspace))
        .ok()?;
    (existing_root == stored_path_to_path_buf(&selection.trusted_source_root))
        .then(|| (existing_root, workspace.to_string()))
}

/// The titles of each disc folder among a movie's preview files, keyed by
/// the index of the folder's largest clip, judged as the import judges them.
/// Each folder is read once, all of them in one task off the async runtime.
/// Empty for series and anime, whose disc folders are held per member, and
/// in a build without the disc reader.
///
/// The evidence is the import's: the movie's runtime, and TheDiscDB's
/// answer for the one folder that could hold the film when the lookup is on
/// (answers are cached, so reopening the dialog asks again only after the
/// cache lets the answer go). What holds the whole download in the import
/// holds every folder here: more folders than the import reads, a folder
/// that cannot be read, or more than one that could hold the film. Only as
/// many folders as the import reads are read and listed; the rest are plain
/// clips.
pub(crate) async fn manual_import_disc_folder_titles(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    clips: &[(PathBuf, i64)],
) -> HashMap<usize, crate::DiscFolderTitles> {
    if crate::facet_definition(&title.facet).title_files != crate::TitleFiles::OnePrimary {
        return HashMap::new();
    }
    #[cfg(feature = "runtime-media-analysis")]
    {
        use crate::error_reasons::disc::DiscImportReason;
        use crate::import::disc_folder_pick;
        use crate::media::disc_selection;
        let disc_folder_pick::DiscFolders {
            read: folders,
            more,
        } = disc_folder_pick::folders_for_clips(
            clips.iter().map(|(clip, size)| (clip.as_path(), *size)),
        );
        if folders.is_empty() {
            return HashMap::new();
        }
        let roots: Vec<PathBuf> = folders.iter().map(|(_, root)| root.clone()).collect();
        let discs = disc_import::read_disc_folders(&roots).await;
        let films: Vec<usize> = discs
            .iter()
            .enumerate()
            .filter(|(_, disc)| disc.as_ref().is_some_and(disc_selection::could_hold_film))
            .map(|(at, _)| at)
            .collect();
        let download_hold = if more {
            Some(DiscImportReason::TitleUnclear)
        } else if discs.iter().any(Option::is_none) {
            Some(DiscImportReason::NavigationIncomplete)
        } else if films.len() > 1 {
            Some(DiscImportReason::TitleUnclear)
        } else {
            None
        };
        let looked_up = match (download_hold, films.as_slice()) {
            (None, [film]) => disc_import::disc_lookup_evidence(app, title, &roots[*film]).await,
            _ => None,
        };
        let runtime_seconds = disc_import::title_runtime_seconds(title);
        folders
            .into_iter()
            .zip(discs)
            .enumerate()
            .map(|(at, ((index, _), disc))| {
                let Some(disc) = disc else {
                    return (index, disc_folder_pick::unreadable());
                };
                let evidence = disc_selection::DiscEvidence {
                    runtime_seconds,
                    lookup: looked_up.as_ref().filter(|_| films == [at]),
                };
                let mut listed = disc_folder_pick::list_titles(&disc, &evidence);
                if let Some(hold) = download_hold {
                    listed.automatic_title_id = None;
                    listed.hold_reason = Some(hold.into());
                }
                (index, listed)
            })
            .collect()
    }
    #[cfg(not(feature = "runtime-media-analysis"))]
    {
        let _ = (app, clips);
        HashMap::new()
    }
}

/// Creates a durable, server-owned selection for files from a tracked completed download.
/// The caller receives opaque candidate IDs; canonical source paths remain in workflow storage.
///
/// `list_disc_folders` reads each disc folder of a movie download to list
/// its titles; a caller that shows no titles passes `false` and no disc is
/// read.
#[expect(
    clippy::too_many_arguments,
    reason = "the download identity, the title and the caller's two choices are separate inputs"
)]
pub async fn begin_manual_import_selection(
    app: &AppUseCase,
    actor: &User,
    client_id: &str,
    client_type: &str,
    download_client_item_id: &str,
    title_id: &str,
    extract_archives: bool,
    list_disc_folders: bool,
) -> AppResult<ManualImportSelectionPreview> {
    let client_id = client_id.trim();
    let client_type = client_type.trim().to_ascii_lowercase();
    let source_ref = download_client_item_id.trim();
    let authorized =
        authorize_manual_import_source(app, actor, client_id, &client_type, source_ref, title_id)
            .await?;
    // A disc import of the download that placed its file, or waits for its
    // copy, refuses with its own code whatever the live row says.
    app.require_disc_pick_allowed(&authorized.identity, None, false)
        .await?;
    // Same gate the queue row's Manual Import button is drawn from, so the two
    // can never disagree about which downloads may be imported by hand.
    app.require_manual_import_eligible_source(&authorized.identity)
        .await?;
    let completed = resolve_authorized_manual_import_source(app, &authorized.identity).await?;
    let canonical_download_id = match crate::download_identity::resolve_observed_client_job(
        app,
        crate::download_identity::observed_completed_job(&completed),
    )
    .await
    {
        crate::download_identity::ObservedClientJobResolution::Resolved(download_id) => {
            Some(download_id)
        }
        crate::download_identity::ObservedClientJobResolution::Conflict
        | crate::download_identity::ObservedClientJobResolution::BindingAlreadyEnded => {
            return Err(AppError::validation_refused(crate::ImportReason::ManualImportSourceConflictingCanonicalDownloadIdentity, "manual import source has a conflicting canonical download identity".to_string()));
        }
        crate::download_identity::ObservedClientJobResolution::Unavailable => None,
    };
    let release_evidence =
        resolve_release_evidence_for_completed_download(app, &completed, None).await?;
    if let Some(submission_title_id) = release_evidence.title_id()
        && submission_title_id != title_id
    {
        return Err(AppError::validation_refused(crate::ImportReason::ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload, "manual import title does not match the Scryer submission that grabbed this download"
                .to_string()));
    }
    let release_evidence_json = scryer_codec::json::to_string(&release_evidence)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    let download_root = Disk::process()
        .canonicalize(&completed.dest_dir)
        .await
        .map_err(|_| manual_import_source_unavailable())?;
    let source_identity = ClientJobLocator::new(
        Some(&completed.client_id),
        &completed.client_type,
        &completed.download_client_item_id,
    );
    let selection_id = scryer_domain::Id::new().0;
    let prior_selection = app
        .services
        .workflow
        .imports
        .find_manual_import_selection_for_download(
            canonical_download_id.as_ref(),
            &actor.id,
            title_id,
            &source_identity,
        )
        .await?;
    let prior_candidate_ids = prior_selection
        .as_ref()
        .map(|selection| {
            selection
                .candidates
                .iter()
                .map(|candidate| (candidate.canonical_path.clone(), candidate.id.clone()))
                .collect::<std::collections::HashMap<_, _>>()
        })
        .unwrap_or_default();
    let (all_episodes, available_series_movies) =
        manual_import_preview_targets(app, title_id).await?;

    // Other downloads' files may lie in the folder too, and nobody can say
    // which: they are listed for the user to pick from, and nothing is
    // extracted or suggested on their word.
    let folder_is_shared = ImportSource::of(&completed).refusal().is_some();
    let download_source = ImportSource::for_hand_pick(&completed).at(&download_root);
    let mut preview_source = download_source.clone();
    let mut trusted_root = download_root.clone();
    let mut archive_workspace_root = None;
    // Manual import ignores samples by name and retains loose media alongside
    // every archive set in a mixed release.
    let mut archive_extraction_needed = !folder_is_shared
        && crate::archive_extractor::archive_extraction_would_be_needed(
            &download_source,
            is_sample_named_file,
        )?;

    // A tracked download has one extraction, shared with its automatic
    // imports: one already made is read again, and one running is waited for.
    let download =
        crate::import::archive_extraction::DownloadExtractionKey::for_completed(&completed);
    // Not removed while the selection is built from it.
    let workspace_reader =
        crate::import::archive_extraction::read_download_workspace(app, &completed)?;
    let extracted_for_download = match &download {
        Some(download) if archive_extraction_needed => {
            crate::import::archive_extraction::completed_download_extraction(
                app,
                download,
                &download_source,
            )
            .await?
        }
        _ => None,
    };

    if archive_extraction_needed && (extract_archives || extracted_for_download.is_some()) {
        let extracted_root = match extracted_for_download {
            Some(extracted_root) => Some(extracted_root),
            None => {
                let destination = archive_extraction_destination_for_title(
                    app,
                    &selection_id,
                    download.as_ref(),
                    &authorized.title,
                )
                .await?;
                let passwords =
                    archive_password_candidates(app, &completed, &release_evidence, None).await;
                let archive_provider = app
                    .services
                    .integrations
                    .archive_extractor_plugin_provider
                    .available()
                    .cloned();
                let _archive_extraction_permit = app
                    .runtime
                    .imports
                    .execution_coordinator
                    .acquire_archive_extraction()
                    .await;
                match &download {
                    Some(download) => {
                        // The operator asked for this extraction, so it is an
                        // operator retry: it runs now, whatever an earlier
                        // failure's backoff or block said.
                        crate::import::archive_extraction::reset_download_extraction(app, download)
                            .await;
                        crate::import::archive_extraction::extract_download_archives(
                            app,
                            download,
                            &download_source,
                            is_sample_named_file,
                            destination,
                            &passwords,
                            archive_provider,
                            workspace_reader.as_ref(),
                        )
                        .await?
                    }
                    None => {
                        crate::archive_extractor::extract_archives_if_needed(
                            &download_source,
                            is_sample_named_file,
                            Some(destination),
                            &passwords,
                            archive_provider,
                        )
                        .await?
                    }
                }
            }
        };
        if let Some(extracted_root) = extracted_root {
            trusted_root = Disk::process()
                .canonicalize(&extracted_root)
                .await
                .map_err(|error| {
                    AppError::validation_refused(
                        crate::ImportReason::ExtractedArchiveWorkspaceUnavailable,
                        format!(
                            "extracted archive workspace is not accessible: {} ({error})",
                            extracted_root.display()
                        ),
                    )
                })?;
            preview_source = ImportSource::from(&trusted_root);
            archive_workspace_root = Some(path_to_stored_string(&trusted_root));
        }
        archive_extraction_needed = false;
    } else if archive_extraction_needed
        && let Some((existing_root, workspace)) = prior_selection
            .as_ref()
            .and_then(reusable_manual_archive_workspace)
    {
        preview_source = ImportSource::from(&existing_root);
        trusted_root = existing_root;
        archive_workspace_root = Some(workspace.to_string());
        archive_extraction_needed = false;
    }

    if archive_extraction_needed {
        app.services
            .workflow
            .imports
            .replace_manual_import_selection_for_download(
                crate::ManualImportSelection {
                    id: selection_id.clone(),
                    actor_user_id: actor.id.clone(),
                    title_id: title_id.to_string(),
                    source_identity,
                    canonical_download_id: None,
                    release_evidence_json: Some(release_evidence_json),
                    trusted_source_root: path_to_stored_string(&trusted_root),
                    archive_workspace_root: None,
                    candidates: Vec::new(),
                },
                canonical_download_id.as_ref(),
            )
            .await?;
        return Ok(ManualImportSelectionPreview {
            selection_id,
            archive_extraction_needed: true,
            files: Vec::new(),
            available_episodes: all_episodes,
            available_series_movies,
        });
    }

    let mut candidates = Vec::new();
    let mut files = Vec::new();
    let mut preview = preview_manual_import(
        app,
        &preview_source,
        &authorized.title,
        &release_evidence,
        &all_episodes,
    )
    .await?;
    if archive_workspace_root.is_some() && trusted_root != download_root {
        let replaced = crate::archive_extractor::replaced_archive_sources(&trusted_root)?;
        preview.files.extend(
            preview_manual_import(
                app,
                &download_source,
                &authorized.title,
                &release_evidence,
                &all_episodes,
            )
            .await?
            .files
            .into_iter()
            .filter(|file| !replaced.contains(&stored_path_to_path_buf(&file.file_path))),
        );
    }
    if folder_is_shared {
        for file in &mut preview.files {
            file.suggested_episode_id = None;
            file.suggested_episode_ids = Vec::new();
            file.suggested_episode_label = None;
            file.suggested_series_movie_link_id = None;
        }
    }
    let mut disc_folders = if list_disc_folders {
        {
            let clips: Vec<(PathBuf, i64)> = preview
                .files
                .iter()
                .map(|file| (stored_path_to_path_buf(&file.file_path), file.size_bytes))
                .collect();
            manual_import_disc_folder_titles(app, &authorized.title, &clips).await
        }
    } else {
        HashMap::new()
    };
    for (index, file) in preview.files.into_iter().enumerate() {
        let disc_folder = disc_folders.remove(&index);
        let canonical_path = file.file_path.clone();
        let candidate_id = prior_candidate_ids
            .get(&canonical_path)
            .cloned()
            .unwrap_or_else(|| scryer_domain::Id::new().0);
        candidates.push(crate::ManualImportSelectionCandidate {
            id: candidate_id.clone(),
            canonical_path: canonical_path.clone(),
            size_bytes: Some(file.size_bytes),
        });
        files.push(ManualImportSelectionFilePreview {
            candidate_id,
            file_name: file.file_name,
            size_bytes: file.size_bytes,
            video_facts: file.video_facts,
            disc_folder,
            quality: file.quality,
            parsed_season: file.parsed_season,
            parsed_episodes: file.parsed_episodes,
            suggested_episode_id: file.suggested_episode_id,
            suggested_episode_ids: file.suggested_episode_ids,
            suggested_episode_label: file.suggested_episode_label,
            suggested_series_movie_link_id: file.suggested_series_movie_link_id,
        });
    }

    app.services
        .workflow
        .imports
        .replace_manual_import_selection_for_download(
            crate::ManualImportSelection {
                id: selection_id.clone(),
                actor_user_id: actor.id.clone(),
                title_id: title_id.to_string(),
                source_identity,
                canonical_download_id: None,
                release_evidence_json: Some(release_evidence_json),
                trusted_source_root: path_to_stored_string(&trusted_root),
                archive_workspace_root: archive_workspace_root.clone(),
                candidates,
            },
            canonical_download_id.as_ref(),
        )
        .await?;

    if let Some(previous_workspace) = prior_selection
        .as_ref()
        .and_then(|selection| selection.archive_workspace_root.as_deref())
        .filter(|workspace| Some(*workspace) != archive_workspace_root.as_deref())
        // A download's own workspace outlives its selections.
        .filter(|workspace| {
            !crate::import::archive_extraction::is_download_workspace_path(
                &stored_path_to_path_buf(workspace),
            )
        })
    {
        crate::archive_extractor::cleanup_extracted_dir(&stored_path_to_path_buf(
            previous_workspace,
        ))
        .await;
    }

    Ok(ManualImportSelectionPreview {
        selection_id,
        archive_extraction_needed: false,
        files,
        available_episodes: all_episodes,
        available_series_movies,
    })
}
/// A user-specified mapping of one file to one manual import target.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ManualImportFileMapping {
    pub file_path: String,
    /// Legacy single-episode target. Kept so a manual-import request payload
    /// persisted by an older build still deserializes and executes; new
    /// requests carry `episode_ids` instead.
    #[serde(default)]
    pub episode_id: Option<String>,
    /// Every episode this file covers, in order. Empty falls back to
    /// `episode_id`.
    #[serde(default)]
    pub episode_ids: Vec<String>,
    #[serde(default)]
    pub series_movie_link_id: Option<String>,
    #[serde(default)]
    pub disc_selection: Option<scryer_media_types::DiscSelection>,
    /// The quality profile of the title this file is imported for. `None`
    /// keeps the download's own: the quality profile it was grabbed for, or
    /// the main one for a download Scryer did not grab.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_slot: Option<scryer_domain::ProfileSlot>,
}

#[derive(Clone)]
enum ManualImportMappingTarget<'a> {
    /// One or more episodes covered by a single file, in the order the
    /// operator (or the preview) named them. Never empty.
    Episode(Vec<&'a str>),
    SeriesMovie(&'a str),
    /// The title itself. A standalone movie has exactly one destination, so
    /// there is no sub-target to name.
    Movie,
}

fn normalize_manual_import_target(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// The episode targets a mapping addresses, in order and de-duplicated.
///
/// `episode_ids` is authoritative; the legacy single `episode_id` is honoured
/// only when the list is empty, so a request payload persisted by an older
/// build still resolves to the same episode.
fn manual_import_mapping_episode_ids(mapping: &ManualImportFileMapping) -> Vec<&str> {
    let mut seen = std::collections::HashSet::new();
    let mut ids = mapping
        .episode_ids
        .iter()
        .filter_map(|value| normalize_manual_import_target(Some(value)))
        .filter(|value| seen.insert(*value))
        .collect::<Vec<_>>();
    if ids.is_empty()
        && let Some(episode_id) = normalize_manual_import_target(mapping.episode_id.as_deref())
    {
        ids.push(episode_id);
    }
    ids
}

/// The episode targets a candidate mapping addresses, in order and
/// de-duplicated.
fn manual_import_candidate_episode_ids(mapping: &ManualImportCandidateMapping) -> Vec<&str> {
    let mut seen = std::collections::HashSet::new();
    mapping
        .episode_ids
        .iter()
        .filter_map(|value| normalize_manual_import_target(Some(value)))
        .filter(|value| seen.insert(*value))
        .collect()
}

/// Resolve which target a mapping addresses, given the facet of the title the
/// selection belongs to.
///
/// The facet matters because a MOVIE has no sub-target to name: its file maps
/// to the title. Requiring an `episode_id` or `series_movie_link_id`
/// unconditionally made movies unimportable through this path — the UI's
/// one-click action sends neither (there is nothing it could send) and the
/// request was rejected as invalid, so a completed movie awaiting manual
/// import had no action that could complete it.
fn manual_import_mapping_target<'a>(
    mapping: &'a ManualImportFileMapping,
    facet: &MediaFacet,
) -> AppResult<ManualImportMappingTarget<'a>> {
    let episode_ids = manual_import_mapping_episode_ids(mapping);
    let series_movie_link_id =
        normalize_manual_import_target(mapping.series_movie_link_id.as_deref());
    // A title with one primary file is addressed by the title alone.
    let one_primary =
        crate::facet_definition(facet).title_files == crate::TitleFiles::OnePrimary;

    if let Some(selection) = &mapping.disc_selection {
        if !episode_ids.is_empty() || series_movie_link_id.is_some() {
            return Err(AppError::validation_refused(crate::ImportReason::DiscSelectionCannotIncludeSeparateEpisodeSeriesMovieTarget, "disc selection cannot include a separate episode or series-movie target"));
        }
        let valid_id = |id: &str| {
            !id.is_empty() && id.len() <= 16 && id.bytes().all(|byte| byte.is_ascii_digit())
        };
        if selection
            .title_id
            .as_deref()
            .is_some_and(|id| !valid_id(id))
            || selection.episode_mappings.len() > 512
        {
            return Err(AppError::validation_refused(
                crate::ImportReason::DiscSelectionMappingLimitExceededInvalid,
                "invalid disc selection or mapping limit exceeded",
            ));
        }
        let mut episodes = std::collections::HashSet::new();
        for mapping in &selection.episode_mappings {
            if !valid_id(&mapping.disc_title_id)
                || mapping.episode_ids.len() != 1
                || mapping.episode_ids[0].trim().is_empty()
                || !episodes.insert(&mapping.episode_ids[0])
            {
                return Err(AppError::validation_refused(crate::ImportReason::DiscTitlesRequireDistinctExplicitSingleEpisodeMappings, "disc titles require distinct, explicit single-episode mappings"));
            }
        }
        if one_primary && selection.episode_mappings.is_empty() {
            return Ok(ManualImportMappingTarget::Movie);
        }
        if !one_primary
            && let Some(first) = selection.episode_mappings.first()
        {
            return Ok(ManualImportMappingTarget::Episode(vec![
                first.episode_ids[0].as_str(),
            ]));
        }
        return Err(AppError::validation_refused(
            crate::ImportReason::EpisodicDiscsRequirePlaybackTitleMappings,
            "episodic discs require playback-title mappings; movie discs cannot map episodes",
        ));
    }

    match (episode_ids.is_empty(), series_movie_link_id) {
        (false, None) => Ok(ManualImportMappingTarget::Episode(episode_ids)),
        (true, Some(series_movie_link_id)) => {
            Ok(ManualImportMappingTarget::SeriesMovie(series_movie_link_id))
        }
        (true, None) if one_primary => Ok(ManualImportMappingTarget::Movie),
        (true, None) => Err(AppError::validation_refused(crate::ImportReason::ManualImportMappingRequiresEpisodeIdSeriesMovieLinkId, "manual import mapping requires episode_id or series_movie_link_id".to_string())),
        (false, Some(_)) => Err(AppError::validation_refused(crate::ImportReason::ManualImportMappingCannotIncludeBothEpisodeIdSeriesMovieLinkId, "manual import mapping cannot include both episode_id and series_movie_link_id"
                .to_string())),
    }
}

/// A movie import lands exactly one file. Among the mappings that address the
/// movie itself, the primary is the largest readable video that is not named
/// as a sample; every other movie mapping is a sample, trailer, or featurette
/// that the user mapped along with it and must be recorded as skipped rather
/// than pushed through the movie importer (which would reject it or, worse,
/// treat it as a replacement for the primary it just imported).
///
/// Sample detection is by name only (`is_sample_named_file`): the automatic
/// movie path never size-filters, and manual import — the user's escape hatch —
/// must not be stricter than it, so a legitimately small movie still imports.
///
/// Returns the index into `files` of the primary mapping, or `None` when no
/// mapped movie file is importable (all sample-named, missing, or unreadable).
/// Ties on size resolve to the earliest mapping so the choice is stable.
#[cfg(test)]
fn select_manual_movie_primary_index(
    files: &[ManualImportFileMapping],
    facet: &MediaFacet,
    trusted_source_root: &Path,
) -> Option<usize> {
    select_manual_movie_primary(files, facet, trusted_source_root).map(|(index, _)| index)
}

/// The index of the largest importable mapped movie file and its size.
fn select_manual_movie_primary(
    files: &[ManualImportFileMapping],
    facet: &MediaFacet,
    trusted_source_root: &Path,
) -> Option<(usize, u64)> {
    let mut primary: Option<(usize, u64)> = None;
    for (index, mapping) in files.iter().enumerate() {
        if !matches!(
            manual_import_mapping_target(mapping, facet),
            Ok(ManualImportMappingTarget::Movie)
        ) {
            continue;
        }
        let source = stored_path_to_path_buf(&mapping.file_path);
        if is_sample_named_file(&source) {
            continue;
        }
        // The containment check already read the resolved file and its size.
        let Ok((_, size)) =
            canonical_manual_import_source_with_metadata(&source, trusted_source_root)
        else {
            continue;
        };
        if primary.is_none_or(|(_, primary_size)| size > primary_size) {
            primary = Some((index, size));
        }
    }
    primary
}

pub(crate) fn validate_manual_import_candidate_mapping_targets(
    files: &[ManualImportCandidateMapping],
    facet: &MediaFacet,
) -> AppResult<()> {
    if files.is_empty() {
        return Err(AppError::validation_refused(
            crate::ImportReason::ManualImportCandidateRequired,
            "at least one manual import candidate is required".to_string(),
        ));
    }
    let mut candidate_ids = std::collections::HashSet::new();
    for mapping in files {
        let candidate_id = mapping.candidate_id.trim();
        if candidate_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::ImportReason::ManualImportCandidateIdRequired,
                "manual import candidate id is required".to_string(),
            ));
        }
        if !candidate_ids.insert(candidate_id) {
            return Err(AppError::validation_refused(
                crate::ImportReason::ManualImportCandidateIdsInvalid,
                "manual import candidate ids must be unique".to_string(),
            ));
        }
        let target = ManualImportFileMapping {
            file_path: String::new(),
            episode_id: None,
            episode_ids: mapping.episode_ids.clone(),
            series_movie_link_id: mapping.series_movie_link_id.clone(),
            disc_selection: mapping.disc_selection.clone(),
            profile_slot: None,
        };
        manual_import_mapping_target(&target, facet)?;
    }
    Ok(())
}

pub(crate) async fn validate_manual_import_candidate_mapping_scope(
    app: &AppUseCase,
    title_id: &str,
    files: &[ManualImportCandidateMapping],
) -> AppResult<()> {
    fn disc_episode_ids(mapping: &ManualImportCandidateMapping) -> Vec<&str> {
        mapping
            .disc_selection
            .iter()
            .flat_map(|selection| &selection.episode_mappings)
            .flat_map(|mapping| &mapping.episode_ids)
            .map(String::as_str)
            .collect()
    }
    let episode_ids = files
        .iter()
        .flat_map(|mapping| {
            manual_import_candidate_episode_ids(mapping)
                .into_iter()
                .chain(disc_episode_ids(mapping))
        })
        .collect::<Vec<_>>();
    let episode_titles = load_manual_import_episode_titles(app, &episode_ids).await?;
    for mapping in files {
        for episode_id in manual_import_candidate_episode_ids(mapping) {
            check_manual_import_episode_target(&episode_titles, title_id, Some(episode_id))?;
        }
        validate_manual_import_target_scope(
            app,
            title_id,
            None,
            mapping.series_movie_link_id.as_deref(),
        )
        .await?;
        for episode_id in disc_episode_ids(mapping) {
            check_manual_import_episode_target(&episode_titles, title_id, Some(episode_id))?;
        }
    }

    Ok(())
}

/// The title of each episode among `episode_ids` that exists, read in one
/// batch so validating a mapping list costs one episode read, not one per
/// episode.
async fn load_manual_import_episode_titles(
    app: &AppUseCase,
    episode_ids: &[&str],
) -> AppResult<HashMap<String, String>> {
    let mut seen = HashSet::new();
    let ids = episode_ids
        .iter()
        .filter_map(|episode_id| normalize_manual_import_target(Some(*episode_id)))
        .filter(|episode_id| seen.insert(*episode_id))
        .map(str::to_string)
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(app
        .services
        .catalog
        .shows
        .get_episodes_by_ids(&ids)
        .await?
        .into_iter()
        .map(|episode| (episode.id, episode.title_id))
        .collect())
}

/// The episode half of [`validate_manual_import_target_scope`], answered
/// from [`load_manual_import_episode_titles`].
fn check_manual_import_episode_target(
    episode_titles: &HashMap<String, String>,
    title_id: &str,
    episode_id: Option<&str>,
) -> AppResult<()> {
    let Some(episode_id) = normalize_manual_import_target(episode_id) else {
        return Ok(());
    };
    let episode_title_id = episode_titles.get(episode_id).ok_or_else(|| {
        AppError::validation_refused(
            crate::ImportReason::ManualImportEpisodeTargetUnavailable,
            format!("manual import episode target is unavailable: {episode_id}"),
        )
    })?;
    if episode_title_id != title_id {
        return Err(AppError::validation_refused(
            crate::ImportReason::ManualImportEpisodeTargetDoesNotBelongTitle,
            format!(
                "manual import episode target {episode_id} does not belong to title {title_id}"
            ),
        ));
    }
    Ok(())
}

async fn validate_manual_import_target_scope(
    app: &AppUseCase,
    title_id: &str,
    episode_id: Option<&str>,
    series_movie_link_id: Option<&str>,
) -> AppResult<()> {
    if let Some(episode_id) = normalize_manual_import_target(episode_id) {
        let episode = app
            .services
            .catalog
            .shows
            .get_episode_by_id(episode_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::ImportReason::ManualImportEpisodeTargetUnavailable,
                    format!("manual import episode target is unavailable: {episode_id}"),
                )
            })?;
        if episode.title_id != title_id {
            return Err(AppError::validation_refused(
                crate::ImportReason::ManualImportEpisodeTargetDoesNotBelongTitle,
                format!(
                    "manual import episode target {episode_id} does not belong to title {title_id}"
                ),
            ));
        }
    }

    if let Some(series_movie_link_id) = normalize_manual_import_target(series_movie_link_id) {
        let link = app
            .services
            .catalog
            .shows
            .get_series_movie_link_by_id(series_movie_link_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::ImportReason::ManualImportSeriesMovieTargetUnavailable,
                    format!(
                        "manual import series movie target is unavailable: {series_movie_link_id}"
                    ),
                )
            })?;
        if link.series_title_id != title_id {
            return Err(AppError::validation_refused(crate::ImportReason::ManualImportSeriesMovieTargetDoesNotBelongTitle, format!(
                "manual import series movie target {series_movie_link_id} does not belong to title {title_id}"
            )));
        }
    }

    Ok(())
}

/// Per-file result of a manual import execution.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ManualImportFileResult {
    pub file_path: String,
    /// Primary episode this file was mapped to, kept for readers that predate
    /// multi-episode mappings.
    #[serde(default)]
    pub episode_id: Option<String>,
    /// Every episode this file was mapped to, in order.
    #[serde(default)]
    pub episode_ids: Vec<String>,
    #[serde(default)]
    pub series_movie_link_id: Option<String>,
    pub success: bool,
    /// The mapping was deliberately not imported (for example a non-primary
    /// movie file such as a sample or featurette). A skipped mapping is neither
    /// a success nor a failure: it does not block the import from completing.
    #[serde(default)]
    pub skipped: bool,
    pub dest_path: Option<String>,
    pub error_code: Option<ImportErrorCode>,
    pub error_message: Option<String>,
    /// `MEDIA_PROBE_CONTAINER_TRUNCATED` when the file is shorter than its
    /// container declares: the hold on a failed file, a warning on one the
    /// operator imported anyway. For a disc title that did not land, the
    /// disc's hold code, or `IMPORT_DISC_REMUX_QUEUED` when a disc job copies
    /// it, which is not a failure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    /// For a file shorter than its container declares, the structure behind
    /// the code, its declared end and the file's length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_extent: Option<scryer_media_types::DeclaredExtent>,
    /// Why the source could not be read, when that is what failed the file.
    #[serde(
        default,
        with = "scryer_domain::import_source_fault_code",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_fault: Option<scryer_domain::ImportSourceFault>,
}

fn manual_import_file_result(
    mapping: &ManualImportFileMapping,
    success: bool,
    dest_path: Option<String>,
    error_code: Option<ImportErrorCode>,
    error_message: Option<String>,
) -> ManualImportFileResult {
    let episode_ids = manual_import_mapping_episode_ids(mapping);
    ManualImportFileResult {
        file_path: mapping.file_path.clone(),
        episode_id: episode_ids.first().map(|id| (*id).to_string()),
        episode_ids: episode_ids
            .iter()
            .map(|id| (*id).to_string())
            .collect::<Vec<_>>(),
        series_movie_link_id: mapping.series_movie_link_id.clone(),
        success,
        skipped: false,
        dest_path,
        error_code,
        error_message,
        declared_extent: None,
        source_fault: None,
        reason_code: None,
    }
}

/// [`manual_import_file_result`] of a file whose import failed, with why its
/// source could not be read when that is the failure.
fn manual_import_failed_file(
    mapping: &ManualImportFileMapping,
    error: &AppError,
) -> ManualImportFileResult {
    ManualImportFileResult {
        source_fault: error.import_source_fault(),
        ..manual_import_file_result(
            mapping,
            false,
            None,
            Some(classify_manual_import_error(error)),
            Some(error.to_string()),
        )
    }
}

/// Records the truncated-container code and declared extent on a file
/// result: on a failed file the hold, so the queue can name it; on a file the
/// operator imported anyway, the warning. Other codes leave it unchanged.
fn with_container_truncation(
    mut result: ManualImportFileResult,
    reason_code: Option<&str>,
    declared_extent: Option<scryer_media_types::DeclaredExtent>,
) -> ManualImportFileResult {
    if reason_code.and_then(crate::MediaReason::parse)
        == Some(crate::MediaReason::ProbeContainerTruncated)
    {
        result.reason_code = reason_code.map(str::to_string);
        result.declared_extent = declared_extent;
    }
    result
}

/// [`with_container_truncation`] for a movie file the canonical movie import
/// judged, which also keeps any other import reason this release knows on a
/// file that did not land: a disc hold's code, or `IMPORT_DISC_REMUX_QUEUED`
/// when a disc job copies the picked title. A queued copy is not an error,
/// so it carries no error code.
fn with_movie_import_reason(
    result: ManualImportFileResult,
    reason_code: Option<&str>,
    declared_extent: Option<scryer_media_types::DeclaredExtent>,
) -> ManualImportFileResult {
    let mut result = with_container_truncation(result, reason_code, declared_extent);
    if !result.success
        && result.reason_code.is_none()
        && let Some(code) = crate::integration::workflow::known_import_reason_code(reason_code)
    {
        if crate::error_reasons::disc::DiscImportReason::parse(&code)
            == Some(crate::error_reasons::disc::DiscImportReason::RemuxQueued)
        {
            result.error_code = None;
        }
        result.reason_code = Some(code);
    }
    result
}

/// Whether a file result is a disc title whose copy a disc job runs: the
/// import places it when the job ends.
fn manual_file_disc_copy_queued(result: &ManualImportFileResult) -> bool {
    result.reason_code.as_deref().and_then(crate::error_reasons::disc::DiscImportReason::parse) == Some(crate::error_reasons::disc::DiscImportReason::RemuxQueued)
}

fn manual_import_skipped_file_result(
    mapping: &ManualImportFileMapping,
    message: String,
) -> ManualImportFileResult {
    ManualImportFileResult {
        skipped: true,
        error_message: Some(message),
        ..manual_import_file_result(mapping, false, None, None, None)
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ManualImportRequestPayload {
    pub requested_by_user_id: Option<String>,
    /// A copy of the limit of the API key that queued the import, so it
    /// runs with no more than that key may do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_by_limit: Option<scryer_domain::PermissionSet>,
    pub title_id: Option<String>,
    pub download_client_item_id: String,
    #[serde(default)]
    pub client_id: Option<String>,
    pub client_type: String,
    #[serde(default)]
    pub files: Vec<ManualImportFileMapping>,
    #[serde(default)]
    pub selection_id: Option<String>,
    /// Persisted at queue time so a manual review of a Scryer grab cannot
    /// degrade to downloader display-name or filename evidence.
    #[serde(default)]
    pub(crate) release_evidence: Option<ReleaseEvidence>,
    /// Server-owned root that the queued candidate paths were validated against.
    #[serde(default)]
    pub(crate) trusted_source_root: Option<String>,
    /// Temporary archive staging root to remove after execution.
    #[serde(default)]
    pub(crate) archive_workspace_root: Option<String>,
    pub requested_at: String,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ManualImportExecutionResult {
    pub import_id: String,
    pub client_type: String,
    pub download_client_item_id: String,
    pub title_id: Option<String>,
    pub status: ImportStatus,
    pub error_code: Option<ImportErrorCode>,
    pub error_message: Option<String>,
    /// A stable import reason code, beside `error_code`, for a condition the
    /// coarse error code cannot name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    #[serde(default)]
    pub requires_reconciliation: bool,
    #[serde(default)]
    pub retry_attempts: u32,
    #[serde(default)]
    pub next_retry_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub file_results: Vec<ManualImportFileResult>,
    /// For a picked disc title whose copy ended without placing it, how the
    /// copy's job ended; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disc_copy_end: Option<scryer_domain::DiscCopyEnd>,
    pub completed_at: DateTime<Utc>,
}
fn manual_import_error_from_skip_reason(skip_reason: Option<ImportSkipReason>) -> ImportErrorCode {
    match skip_reason {
        Some(ImportSkipReason::DiskFull) => ImportErrorCode::DiskFull,
        Some(ImportSkipReason::PermissionDenied) => ImportErrorCode::PermissionDenied,
        // A rule-error hold reports its own skip reason for routing; to the
        // operator it is the same policy refusal a review hold always was.
        Some(ImportSkipReason::PolicyMismatch | ImportSkipReason::PostDownloadRuleBlocked) => {
            ImportErrorCode::PolicyMismatch
        }
        _ => ImportErrorCode::Unknown,
    }
}
fn manual_import_io_error(error: &std::io::Error, message: String) -> AppError {
    let code = match error.kind() {
        std::io::ErrorKind::NotFound => crate::ImportReason::FileNotFound,
        std::io::ErrorKind::PermissionDenied => crate::ImportReason::PermissionDenied,
        std::io::ErrorKind::StorageFull => crate::ImportReason::DiskFull,
        _ => crate::ImportReason::IoFailed,
    };
    AppError::validation_refused(code, message)
}

fn classify_manual_import_io_error(error: &std::io::Error) -> ImportErrorCode {
    match error.kind() {
        std::io::ErrorKind::NotFound => ImportErrorCode::FileNotFound,
        std::io::ErrorKind::PermissionDenied => ImportErrorCode::PermissionDenied,
        std::io::ErrorKind::StorageFull => ImportErrorCode::DiskFull,
        _ => ImportErrorCode::IoFailed,
    }
}

fn classify_manual_import_error(error: &AppError) -> ImportErrorCode {
    match crate::ImportReason::of(error) {
        Some(crate::ImportReason::FileNotFound) => ImportErrorCode::FileNotFound,
        Some(crate::ImportReason::EpisodeNotFound) => ImportErrorCode::EpisodeNotFound,
        Some(crate::ImportReason::EpisodeLookupFailed) => ImportErrorCode::EpisodeLookupFailed,
        Some(crate::ImportReason::SourceJobFailed) => ImportErrorCode::SourceJobFailed,
        Some(crate::ImportReason::PermissionDenied) => ImportErrorCode::PermissionDenied,
        Some(crate::ImportReason::DiskFull) => ImportErrorCode::DiskFull,
        _ => ImportErrorCode::IoFailed,
    }
}

pub(crate) fn manual_import_result_json(
    import_id: &str,
    payload: &ManualImportRequestPayload,
    status: ImportStatus,
    error_code: Option<ImportErrorCode>,
    error_message: Option<String>,
    file_results: Vec<ManualImportFileResult>,
) -> Option<String> {
    scryer_codec::json::to_string(&ManualImportExecutionResult {
        import_id: import_id.to_string(),
        client_type: payload.client_type.clone(),
        download_client_item_id: payload.download_client_item_id.clone(),
        title_id: payload.title_id.clone(),
        status,
        error_code,
        error_message,
        reason_code: None,
        requires_reconciliation: false,
        retry_attempts: 0,
        next_retry_at: None,
        file_results,
        disc_copy_end: None,
        completed_at: Utc::now(),
    })
    .ok()
}

fn manual_import_pending_result_json(
    import_id: &str,
    payload: &ManualImportRequestPayload,
    message: String,
    requires_reconciliation: bool,
    retry_attempts: u32,
    next_retry_at: Option<DateTime<Utc>>,
    file_results: Vec<ManualImportFileResult>,
) -> Option<String> {
    scryer_codec::json::to_string(&ManualImportExecutionResult {
        import_id: import_id.to_string(),
        client_type: payload.client_type.clone(),
        download_client_item_id: payload.download_client_item_id.clone(),
        title_id: payload.title_id.clone(),
        status: ImportStatus::Pending,
        error_code: Some(ImportErrorCode::Unknown),
        error_message: Some(message),
        reason_code: None,
        requires_reconciliation,
        retry_attempts,
        next_retry_at,
        file_results,
        disc_copy_end: None,
        completed_at: Utc::now(),
    })
    .ok()
}

pub(crate) fn manual_import_source_failed_result_json(
    import_id: &str,
    payload: &ManualImportRequestPayload,
    message: String,
) -> Option<String> {
    manual_import_result_json(
        import_id,
        payload,
        ImportStatus::Failed,
        Some(ImportErrorCode::SourceJobFailed),
        Some(message),
        Vec::new(),
    )
}
pub(crate) fn manual_import_request_matches_source(
    payload: &ManualImportRequestPayload,
    client_id: Option<&str>,
    client_type: Option<&str>,
    download_client_item_id: &str,
) -> bool {
    if payload.download_client_item_id != download_client_item_id {
        return false;
    }

    let requested_client_id = client_id.map(str::trim).filter(|value| !value.is_empty());
    let payload_client_id = payload
        .client_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let client_id_matches = match (requested_client_id, payload_client_id) {
        (None, None) => true,
        (Some(requested), Some(payload)) => requested.eq_ignore_ascii_case(payload),
        _ => false,
    };
    if !client_id_matches {
        return false;
    }

    let requested_client_type = client_type.map(str::trim).filter(|value| !value.is_empty());
    requested_client_type
        .is_none_or(|client_type| payload.client_type.eq_ignore_ascii_case(client_type))
}
/// What a manual pick asks for, to compare two picks of one download: the
/// title, and each file with its targets, in no particular file order. Who
/// asked, when, and through which dialog make no difference.
fn manual_pick_request(
    title_id: Option<&str>,
    files: &[ManualImportFileMapping],
) -> (Option<String>, Vec<String>) {
    let mut files = files
        .iter()
        .map(|file| {
            let episodes = if file.episode_ids.is_empty() {
                file.episode_id.iter().collect::<Vec<_>>()
            } else {
                file.episode_ids.iter().collect()
            };
            serde_json::json!([
                file.file_path,
                episodes,
                file.series_movie_link_id,
                file.disc_selection,
                file.profile_slot,
            ])
            .to_string()
        })
        .collect::<Vec<_>>();
    files.sort_unstable();
    (title_id.map(str::to_string), files)
}

/// The refusal of a manual pick while another one of the same download is
/// queued or runs.
pub fn manual_import_other_pick_queued() -> AppError {
    AppError::validation_refused(
        crate::IntegrationReason::ManualImportOtherPickQueued,
        "Another manual import of this download is already queued or running, with other choices. This one was not used: wait for that import to finish, then import again.",
    )
}

/// Whether a manual pick of `files` for `title_id` is the one the stored
/// import of the same download already holds. `false` means the pick may be
/// queued over it: the import ended, or asks for reconciliation. An import
/// that is queued or runs with other choices refuses the pick. Decided from
/// the stored import alone, so the queue's own transaction decides it again
/// where it claims the import, and two picks queued at once are never both
/// answered as queued when only one landed.
pub(crate) fn manual_pick_is_queued(
    status: ImportStatus,
    payload_json: Option<&str>,
    result_json: Option<&str>,
    title_id: Option<&str>,
    files: &[ManualImportFileMapping],
) -> AppResult<bool> {
    if !status.is_active()
        || ManualImportResultGate::parse_json(result_json)
            .is_some_and(|gate| gate.requires_reconciliation())
    {
        return Ok(false);
    }
    // A request that does not read cannot run; a new pick replaces it.
    let Some(queued) = payload_json
        .and_then(|payload| scryer_codec::json::from_str::<ManualImportRequestPayload>(payload).ok())
    else {
        return Ok(false);
    };
    if manual_pick_request(queued.title_id.as_deref(), &queued.files)
        == manual_pick_request(title_id, files)
    {
        return Ok(true);
    }
    Err(manual_import_other_pick_queued())
}

/// [`manual_pick_is_queued`] for a pick as the queue stores it.
pub fn manual_pick_payload_is_queued(
    status: ImportStatus,
    payload_json: Option<&str>,
    result_json: Option<&str>,
    pick_payload_json: &str,
) -> AppResult<bool> {
    match scryer_codec::json::from_str::<ManualImportRequestPayload>(pick_payload_json) {
        Ok(pick) => manual_pick_is_queued(
            status,
            payload_json,
            result_json,
            pick.title_id.as_deref(),
            &pick.files,
        ),
        Err(_) => Ok(false),
    }
}

pub(crate) async fn find_active_manual_import_for_source(
    app: &AppUseCase,
    client_id: Option<&str>,
    client_type: &str,
    download_client_item_id: &str,
) -> AppResult<Option<ImportRecord>> {
    let normalized_client_type = client_type.trim().to_lowercase();
    let source_ref = download_client_item_id.trim();
    if normalized_client_type.is_empty() || source_ref.is_empty() {
        return Ok(None);
    }

    let records = app
        .services
        .workflow
        .imports
        .list_imports_for_identities(&[ClientJobLocator::new(
            client_id,
            normalized_client_type.as_str(),
            source_ref,
        )])
        .await?;

    Ok(records.into_iter().find(|record| {
        record.import_type == ImportType::ManualImport
            && record.status.is_active()
            && scryer_codec::json::from_str::<ManualImportRequestPayload>(&record.payload_json)
                .ok()
                .is_some_and(|payload| {
                    manual_import_request_matches_source(
                        &payload,
                        client_id,
                        Some(normalized_client_type.as_str()),
                        source_ref,
                    )
                })
    }))
}
pub(crate) async fn fail_active_manual_import_for_source(
    app: &AppUseCase,
    tracked: &crate::tracked_downloads::TrackedDownload,
    failure_reason: &str,
) {
    let record = match find_active_manual_import_for_source(
        app,
        Some(tracked.client_id.as_str()),
        tracked.client_type.as_str(),
        tracked.client_item.download_client_item_id.as_str(),
    )
    .await
    {
        Ok(Some(record)) => record,
        Ok(_) => return,
        Err(error) => {
            tracing::warn!(
                error = %error,
                item_id = %tracked.client_item.download_client_item_id,
                "failed to inspect manual import request for failed source"
            );
            return;
        }
    };

    let payload = scryer_codec::json::from_str::<ManualImportRequestPayload>(&record.payload_json)
        .unwrap_or_else(|_| ManualImportRequestPayload {
            requested_by_user_id: None,
            requested_by_limit: None,
            title_id: tracked.title_id.clone(),
            download_client_item_id: tracked.client_item.download_client_item_id.clone(),
            client_id: Some(tracked.client_id.clone()).filter(|value| !value.is_empty()),
            client_type: tracked.client_type.clone(),
            files: Vec::new(),
            selection_id: None,
            release_evidence: None,
            trusted_source_root: None,
            archive_workspace_root: None,
            requested_at: record.created_at.clone(),
        });
    let message = format!("source download failed before import: {failure_reason}");
    let result_json = manual_import_source_failed_result_json(&record.id, &payload, message);

    if let Err(error) = app
        .update_import_status_and_notify(&record.id, ImportStatus::Failed, result_json)
        .await
    {
        tracing::warn!(
            error = %error,
            import_id = %record.id,
            item_id = %tracked.client_item.download_client_item_id,
            "failed to terminate manual import request for failed source"
        );
    }
}
/// A manual import is `Completed` when every mapping that was actually
/// attempted succeeded and at least one file landed. Skipped mappings (movie
/// samples/extras beside the primary) are deliberate non-imports and never
/// count against completion; an import that attempted nothing is not complete.
///
/// A disc title whose copy a disc job runs is neither: the import is
/// `Skipped`, as an automatic import that queues the copy is, and the job
/// places the title through it when the copy ends. A real failure beside it
/// still fails the import, and it is never `Completed` while the copy is
/// open, so the job's placement is not taken as already done.
fn manual_import_terminal_status_and_error(
    results: &[ManualImportFileResult],
) -> (ImportStatus, Option<ImportErrorCode>, Option<String>) {
    let attempted = results.iter().filter(|result| !result.skipped);
    let mut succeeded = 0usize;
    let mut first_failure = None;
    let mut first_queued = None;
    for result in attempted {
        if result.success {
            succeeded += 1;
        } else if manual_file_disc_copy_queued(result) {
            first_queued.get_or_insert(result);
        } else if first_failure.is_none() {
            first_failure = Some(result);
        }
    }

    if let (None, Some(queued)) = (first_failure, first_queued) {
        return (
            ImportStatus::Skipped,
            None,
            queued
                .error_message
                .as_deref()
                .map(str::trim)
                .filter(|message| !message.is_empty())
                .map(str::to_string),
        );
    }

    match first_failure {
        None if succeeded > 0 => (
            ImportStatus::Completed,
            results
                .iter()
                .any(manual_file_has_scene_subtitle_hold)
                .then_some(ImportErrorCode::SceneSubtitlePending),
            results
                .iter()
                .any(manual_file_has_scene_subtitle_hold)
                .then(|| SCENE_SUBTITLE_PENDING_WARNING.into()),
        ),
        None => (
            ImportStatus::Failed,
            Some(ImportErrorCode::Unknown),
            Some("manual import did not import any file".to_string()),
        ),
        // A failed run must always carry a reason: the operator sees this
        // message and nothing else, so a file result that reported no message
        // still gets one rather than surfacing an empty failure.
        Some(failure) => (
            ImportStatus::Failed,
            failure.error_code.or(Some(ImportErrorCode::Unknown)),
            Some(
                failure
                    .error_message
                    .as_deref()
                    .map(str::trim)
                    .filter(|message| !message.is_empty())
                    .map_or_else(
                        || "manual import failed without a reported reason".to_string(),
                        str::to_string,
                    ),
            ),
        ),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "manual series-movie import needs source, title, and resolved path context"
)]
async fn execute_manual_series_movie_import(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title: &scryer_domain::Title,
    completed: Option<&CompletedDownload>,
    release_evidence: &ReleaseEvidence,
    source: &Path,
    content_qualified: Option<ContentQualifiedVideo>,
    mapping: &ManualImportFileMapping,
    series_movie_link_id: &str,
    full_folder_path: &Path,
    season_folder_template: &str,
    specials_folder_template: &str,
    rename_enabled: bool,
) -> AppResult<ManualImportFileResult> {
    let link = match app
        .services
        .catalog
        .shows
        .get_series_movie_link_by_id(series_movie_link_id)
        .await?
    {
        Some(link) if link.series_title_id == title.id => link,
        Some(_) => {
            return Ok(manual_import_file_result(
                mapping,
                false,
                None,
                Some(ImportErrorCode::Unknown),
                Some(format!(
                    "series movie link {series_movie_link_id} does not belong to title {}",
                    title.id
                )),
            ));
        }
        None => {
            return Ok(manual_import_file_result(
                mapping,
                false,
                None,
                Some(ImportErrorCode::Unknown),
                Some(format!(
                    "series movie link {series_movie_link_id} not found"
                )),
            ));
        }
    };

    // Same identity the series movie was grabbed under (see
    // `import_series_movie_download`).
    let search_title = crate::acquisition_release_search::series_movie_search_title(title, &link);
    let parsed =
        build_augmented_movie_import_metadata_for_title(source, release_evidence, &search_title);
    let PathReading::Known {
        len: Some(source_size),
        ..
    } = Disk::process().follow(source).await
    else {
        return Err(AppError::Repository(format!(
            "manual import source is not readable: {}",
            source.display()
        )));
    };
    let profile_slot = release_evidence.profile_slot().clone();
    let quality_profile = resolve_import_quality_profile(app, title, &profile_slot).await?;
    let all_title_files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await?;
    // Only the mapping's own quality profile's files are its incumbents.
    let existing_files = all_title_files
        .iter()
        .filter(|file| file.profile_slot == profile_slot)
        .cloned()
        .collect::<Vec<_>>();
    let prepared = match crate::post_download_gate::prepare_import_candidate_with_disc_selection(
        app,
        title,
        &parsed,
        &quality_profile,
        source,
        i64::try_from(source_size).unwrap_or(i64::MAX),
        !existing_files.is_empty(),
        None,
        false,
        crate::post_download_gate::RuntimeSampleValidation::manual_override(None),
        mapping.disc_selection.as_ref(),
        release_evidence.release_listing_json(),
        &crate::post_download_gate::TitleBadFiles::for_title(&title.id),
        &profile_slot,
    )
    .await
    {
        Ok(prepared) => prepared,
        Err(rejection) => {
            return Ok(with_container_truncation(
                ManualImportFileResult {
                    source_fault: rejection.source_fault,
                    ..manual_import_file_result(
                        mapping,
                        false,
                        None,
                        Some(ImportErrorCode::PolicyMismatch),
                        Some(rejection.message),
                    )
                },
                Some(rejection.recycle_reason.code()),
                rejection.declared_extent,
            ));
        }
    };
    let container_truncation = prepared.accepted.container_truncation;
    let parsed = &prepared.parsed;
    let ext = import_video_destination_extension(source, content_qualified).to_string();
    let linked_episode = resolve_series_movie_linked_episode(app, title, &link).await?;
    // The resolved episode, not `link.linked_episode_id`, is this import's episode
    // everywhere below, so a film the fallback identified is mapped and owned by
    // the special exactly as a real link would be.
    let linked_episode_id = linked_episode.as_ref().map(|episode| episode.id.clone());
    let season_episode = linked_episode
        .as_ref()
        .and_then(series_movie_season_episode_token);
    let rendered_filename = if rename_enabled {
        sanitize_filesystem_component(&series_movie_import_filename_for_profile(
            &title.name,
            season_episode.as_deref(),
            &link.movie.title,
            (!profile_slot.is_main()).then_some(quality_profile.name.as_str()),
            &ext,
        ))
    } else {
        preserved_import_filename(source)
    };
    let use_season_folders = app.resolve_use_season_folders(title).await?;
    let dest_path = episodic_import_parent_path(
        title,
        use_season_folders,
        full_folder_path,
        season_folder_template,
        specials_folder_template,
        0,
        None,
    )
    .join(rendered_filename);
    if destination_kept_for_other_profile(&all_title_files, &dest_path, &profile_slot).is_some() {
        return Ok(manual_import_file_result(
            mapping,
            false,
            None,
            Some(ImportErrorCode::PolicyMismatch),
            Some(destination_other_profile_message(&dest_path)),
        ));
    }
    let import_mode = crate::seeding_gate::resolve_seeding_safe_import_mode(
        app,
        Some(&title.library_id),
        &title.facet,
        completed,
    )
    .await?;
    let check_ctx = crate::import_checks::ImportCheckContext {
        import_mode,
        source_path: source,
        dest_path: &dest_path,
        source_size,
        parsed,
        existing_files: &existing_files,
        content_qualified_video: content_qualified.is_some(),
    };
    if let crate::import_checks::ImportVerdict::Reject { reason, code } =
        crate::import_checks::run_import_checks_and_report(app, &check_ctx, completed, title).await
    {
        if code.is_duplicate_file() {
            // The identical file already sits at the destination: the
            // operator's mapping is satisfied, as on the episode path, so the
            // import settles instead of failing on every retry. The manual
            // import's own event reports it.
            let link_episode_ids = linked_episode_id.iter().cloned().collect::<Vec<_>>();
            present_file_at_destination(
                app,
                title,
                &profile_slot,
                code,
                &dest_path,
                &PresentFileRelease {
                    parsed,
                    grabbed_title: release_evidence.release_title(Some(source)).as_deref(),
                    announced_size_bytes: release_evidence.announced_size_bytes(),
                    release_listing_json: release_evidence.release_listing_json(),
                    quality_profile: &quality_profile,
                    episode_ids: &link_episode_ids,
                    size_basis: crate::quality_profile::CoverageSizeBasis::single(
                        link.movie.runtime_minutes,
                    ),
                    is_filler: false,
                },
            )
            .await?;
            if let Some(completed) = completed {
                let present_file_id = existing_files
                    .iter()
                    .find(|file| Path::new(&file.file_path) == dest_path)
                    .map(|file| file.id.as_str());
                let linked_episode_artifacts = linked_episode.iter().cloned().collect::<Vec<_>>();
                persist_file_import_artifact(
                    app,
                    import_id,
                    completed,
                    title.id.as_str(),
                    source,
                    "movie",
                    "already_present",
                    Some(code.as_str()),
                    present_file_id,
                    &linked_episode_artifacts,
                )
                .await?;
            }
            return Ok(manual_import_file_result(
                mapping,
                true,
                Some(path_to_stored_string(&dest_path)),
                None,
                None,
            ));
        }
        return Ok(manual_import_file_result(
            mapping,
            false,
            None,
            Some(ImportErrorCode::PolicyMismatch),
            Some(reason),
        ));
    }
    persist_title_folder_path_if_missing(app, title, full_folder_path).await?;
    if let Some(parent) = dest_path.parent()
        && let Err(error) = Disk::process()
            .create_dir(parent, crate::disk::Parents::Create)
            .await
    {
        let error = std::io::Error::from(error);
        return Ok(manual_import_file_result(
            mapping,
            false,
            None,
            Some(classify_manual_import_io_error(&error)),
            Some(format!(
                "failed to create destination directory {}: {error}",
                parent.display()
            )),
        ));
    }

    let destination_ownership = ImportDestinationOwnership::series_movie(
        series_movie_link_id,
        linked_episode_id.as_deref(),
    )
    .in_profile_slot(&profile_slot);
    let file_result = match import_file_with_record_progress(
        app,
        import_id,
        &title.library_id,
        &title.facet,
        &destination_ownership,
        source,
        &dest_path,
        import_mode,
        Some(&prepared.source_snapshot),
        completed,
    )
    .await
    {
        Ok(file_result) => file_result,
        Err(error) if error.requires_manual_reconciliation() => return Err(error),
        Err(error) => return Ok(manual_import_failed_file(mapping, &error)),
    };
    let quality_label = parsed.quality.clone();
    let started_at = Utc::now();
    let imported_media_file_id = match file_result
        .insert_or_reuse_media_file(
            app,
            &crate::InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: path_to_stored_string(&dest_path),
                size_bytes: file_result.size_bytes as i64,
                announced_size_bytes: crate::canonical_scoring::persisted_announced_size_bytes(
                    file_result.size_bytes as i64,
                    release_evidence.announced_size_bytes(),
                ),
                role: crate::MediaFileRole::Primary,
                quality_label: quality_label.clone(),
                scene_name: Some(parsed.raw_title.clone()),
                release_group: parsed.release_group.clone(),
                source_type: crate::release_parser::parsed_release_source_type(parsed),
                resolution: quality_label,
                video_codec_parsed: parsed.video_codec,
                audio_codec_parsed: parsed.audio.as_ref().map(ToString::to_string),
                audio_channels_parsed: parsed.audio_channels.clone(),
                original_file_path: Some(path_to_stored_string(source)),
                grabbed_release_title: release_evidence.release_title(Some(source)),
                grabbed_at: Some(started_at.to_rfc3339()),
                edition: parsed.edition.clone(),
                release_listing_json: release_evidence.release_listing_json().map(str::to_string),
                ..Default::default()
            },
        )
        .await
    {
        Ok(persistence) => persistence.media_file_id,
        Err(error) => {
            let message = error.to_string();
            return Ok(manual_import_file_result(
                mapping,
                false,
                Some(path_to_stored_string(&dest_path)),
                Some(classify_manual_import_error(&error)),
                Some(message),
            ));
        }
    };

    if let Some(linked_episode_id) = linked_episode_id.as_deref() {
        app.services
            .library
            .media_files
            .set_media_file_roles_for_episode(
                &title.id,
                linked_episode_id,
                &imported_media_file_id,
                &[],
            )
            .await?;
    }

    crate::post_download_gate::persist_media_analysis_result(
        &app.services.library.media_files,
        &imported_media_file_id,
        &prepared.accepted,
    )
    .await?;
    if let Err(error) = crate::subtitles::reconcile_external_subtitles_for_media_file(
        app,
        &title.id,
        &imported_media_file_id,
        None,
        &dest_path,
    )
    .await
    {
        tracing::warn!(
            error = %error,
            title_id = %title.id,
            file_id = %imported_media_file_id,
            dest_path = %dest_path.display(),
            "failed to reconcile external subtitles after manual series movie import"
        );
    }
    maybe_trigger_subtitle_search(app, &title.id, &imported_media_file_id);
    if let Some(completed) = completed {
        let linked_episode_artifacts = linked_episode.iter().cloned().collect::<Vec<_>>();
        persist_file_import_artifact(
            app,
            import_id,
            completed,
            title.id.as_str(),
            source,
            "movie",
            "imported",
            None,
            Some(imported_media_file_id.as_str()),
            &linked_episode_artifacts,
        )
        .await?;
    }

    if let Err(error) =
        finalize_import_source_cleanup(app, import_mode, &file_result, &dest_path, completed).await
    {
        if error.requires_manual_reconciliation() {
            return Err(error);
        }
        let message = error.to_string();
        return Ok(manual_import_file_result(
            mapping,
            false,
            Some(path_to_stored_string(&dest_path)),
            Some(classify_manual_import_error(&error)),
            Some(message),
        ));
    }

    write_imported_media_nfo(
        app,
        title,
        &dest_path,
        Some(imported_media_file_id.as_str()),
        ImportedSidecar::SeriesMovie {
            movie: &link.movie,
            season_episode: season_episode.as_deref().unwrap_or_default(),
            after_season: link.after_season,
        },
        None,
    )
    .await;

    mark_wanted_completed_for_series_movie_link_in_slot(
        app,
        &title.id,
        series_movie_link_id,
        &profile_slot,
        false,
    )
    .await;
    spawn_post_processing(PostProcessingContext {
        app: app.clone(),
        actor: crate::domain_events::DomainEventActor::from(actor),
        title_id: title.id.clone(),
        title_name: title.name.clone(),
        facet: title.facet.clone(),
        dest_path: dest_path.clone(),
        year: title.year,
        imdb_id: title
            .external_ids
            .iter()
            .find(|external_id| external_id.source == "imdb")
            .map(|external_id| external_id.value.clone()),
        tvdb_id: title
            .external_ids
            .iter()
            .find(|external_id| external_id.source == "tvdb")
            .map(|external_id| external_id.value.clone()),
        season: None,
        episode: None,
        quality: parsed.quality.clone(),
    });

    Ok(with_container_truncation(
        manual_import_file_result(
            mapping,
            true,
            Some(path_to_stored_string(&dest_path)),
            None,
            None,
        ),
        container_truncation.map(|_| crate::MediaReason::ProbeContainerTruncated.code()),
        container_truncation.and_then(|truncation| truncation.declared_extent),
    ))
}

/// Execute a manual import: import each file with user-specified episode mappings.
pub async fn execute_manual_import(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title_id: &str,
    completed: Option<&CompletedDownload>,
    files: Vec<ManualImportFileMapping>,
    trusted_source_root: Option<PathBuf>,
) -> AppResult<Vec<ManualImportFileResult>> {
    let release_evidence = match completed {
        Some(completed) => {
            resolve_release_evidence_for_completed_download(app, completed, None).await?
        }
        None => ReleaseEvidence::DownloaderObservation {
            release_name: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        },
    };
    execute_manual_import_with_release_evidence(
        app,
        actor,
        import_id,
        title_id,
        completed,
        &release_evidence,
        files,
        trusted_source_root,
    )
    .await
}

#[expect(
    clippy::too_many_arguments,
    reason = "manual execution carries explicit user mappings, trusted root, and durable release evidence"
)]
pub(crate) async fn execute_manual_import_with_release_evidence(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title_id: &str,
    completed: Option<&CompletedDownload>,
    release_evidence: &ReleaseEvidence,
    files: Vec<ManualImportFileMapping>,
    trusted_source_root: Option<PathBuf>,
) -> AppResult<Vec<ManualImportFileResult>> {
    let run = run_manual_import_with_release_evidence(
        app,
        actor,
        import_id,
        title_id,
        completed,
        release_evidence,
        files,
        trusted_source_root,
    )
    .await?;
    match run.cleanup_retry {
        Some(error) => Err(error),
        None => Ok(run.results),
    }
}

/// One pass of a manual import: its file results and, when its files were
/// placed and cataloged but a source cleanup that holds no sources could not
/// finish, that cleanup's error. Such a pass waits for a retry; it is not a
/// failed import.
pub(crate) struct ManualImportRun {
    pub(crate) results: Vec<ManualImportFileResult>,
    pub(crate) cleanup_retry: Option<AppError>,
}

#[expect(
    clippy::too_many_arguments,
    reason = "manual execution carries explicit user mappings, trusted root, and durable release evidence"
)]
pub(crate) async fn run_manual_import_with_release_evidence(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title_id: &str,
    completed: Option<&CompletedDownload>,
    release_evidence: &ReleaseEvidence,
    files: Vec<ManualImportFileMapping>,
    trusted_source_root: Option<PathBuf>,
) -> AppResult<ManualImportRun> {
    let archive_source = trusted_source_root
        .as_deref()
        .is_some_and(crate::archive_extractor::is_owned_archive_workspace);
    // Every file of this import is gated on one observation of the client.
    let (result, cleanups) = crate::seeding_gate::with_import_seeding_observations(
        collect_deferred_import_source_cleanup(execute_manual_import_with_release_evidence_inner(
            app,
            actor,
            import_id,
            title_id,
            completed,
            release_evidence,
            files,
            trusted_source_root,
        )),
    )
    .await;
    let mut results = result?;
    let can_release = results
        .iter()
        .filter(|file| !file.skipped)
        .all(|file| file.success)
        && !results.iter().any(manual_file_has_scene_subtitle_hold);
    if can_release {
        let cleanup_succeeded =
            match complete_deferred_import_source_cleanup(app, import_id, cleanups, archive_source)
                .await
            {
                Ok(()) => true,
                // Ends the import needing reconciliation, with no hold recorded
                // that an operator could release.
                Err(DeferredCleanupFailure::NeedsReconciliation(error)) => return Err(error),
                // No sources are held, so nothing waits for a release: the files
                // are placed and cataloged, so the pass waits for a retry rather
                // than failing the import.
                Err(DeferredCleanupFailure::Failed(error)) => {
                    return Ok(ManualImportRun {
                        results,
                        cleanup_retry: Some(error),
                    });
                }
                Err(DeferredCleanupFailure::Held(_)) => false,
            };
        let hold_released = cleanup_succeeded
            && (!archive_source
                || app
                    .services
                    .workflow
                    .imports
                    .set_archive_processing_pending(import_id, false)
                    .await
                    .is_ok());
        if !hold_released {
            for file in results.iter_mut().filter(|file| file.success) {
                file.error_code = Some(ImportErrorCode::SceneSubtitlePending);
                file.error_message = Some(SCENE_SUBTITLE_PENDING_WARNING.into());
            }
            record_manual_hold_reason(
                app,
                import_id,
                archive_source,
                HeldSourcesReason::SourceCleanupIncomplete,
            )
            .await;
        }
    } else if results.iter().any(manual_file_has_scene_subtitle_hold) {
        record_manual_hold_reason(
            app,
            import_id,
            archive_source,
            HeldSourcesReason::SubtitlesPending,
        )
        .await;
    }
    // Any other hold keeps no recorded reason and is reported as unknown.
    Ok(ManualImportRun {
        results,
        cleanup_retry: None,
    })
}

async fn record_manual_hold_reason(
    app: &AppUseCase,
    import_id: &str,
    archive_source: bool,
    reason: HeldSourcesReason,
) {
    if archive_source
        && app
            .services
            .workflow
            .imports
            .record_archive_hold_reason(import_id, reason.as_str())
            .await
            .is_err()
    {
        tracing::warn!(import_id, "could not record why sources are held");
    }
}

/// The quality profile one mapping's file is imported for: the operator's
/// pick, else the download's own (main for a download Scryer did not grab).
fn manual_import_mapping_profile_slot<'a>(
    mapping: &'a ManualImportFileMapping,
    release_evidence: &'a ReleaseEvidence,
) -> &'a scryer_domain::ProfileSlot {
    mapping
        .profile_slot
        .as_ref()
        .unwrap_or_else(|| release_evidence.profile_slot())
}

/// Refuse a manual import that names a quality profile the title does not
/// keep, or has switched off, before any file is read or moved. Such a file
/// is never imported under the main profile instead. A request that names
/// only the main profile costs no read.
async fn ensure_manual_import_profile_slots_on_title(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
    files: &[ManualImportFileMapping],
) -> AppResult<()> {
    let named = files
        .iter()
        .map(|mapping| manual_import_mapping_profile_slot(mapping, release_evidence))
        .filter(|profile_slot| !profile_slot.is_main())
        .collect::<std::collections::BTreeSet<_>>();
    if named.is_empty() {
        return Ok(());
    }
    let kept = app
        .services
        .library
        .quality_profile_slots
        .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
        .await?
        .remove(&title.id)
        .unwrap_or_default();
    match named.into_iter().find(|profile_slot| {
        !kept
            .iter()
            .any(|slot| &slot.profile_slot() == *profile_slot)
    }) {
        Some(missing) => Err(AppError::validation_refused_with_facts(
            crate::ImportReason::QualityProfileNotOnTitle,
            "A file is mapped to a quality profile this title does not have.",
            vec![crate::RefusalFact::new(
                crate::error_reasons::import::PROFILE_SLOT_FACT,
                missing.as_str(),
            )],
        )),
        None => Ok(()),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "manual execution carries explicit user mappings, trusted root, and durable release evidence"
)]
async fn execute_manual_import_with_release_evidence_inner(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title_id: &str,
    completed: Option<&CompletedDownload>,
    release_evidence: &ReleaseEvidence,
    files: Vec<ManualImportFileMapping>,
    trusted_source_root: Option<PathBuf>,
) -> AppResult<Vec<ManualImportFileResult>> {
    // The download's workspace is not removed while this import reads it.
    let _workspace_reader = completed
        .map(|completed| crate::import::archive_extraction::read_download_workspace(app, completed))
        .transpose()?
        .flatten();
    if let Some(submission_title_id) = release_evidence.title_id()
        && submission_title_id != title_id
    {
        return Err(AppError::validation_refused(crate::ImportReason::ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload, "manual import title does not match the Scryer submission that grabbed this download"
                .to_string()));
    }
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(title_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::CatalogReason::TitleNotFound,
                format!("title not found: {}", title_id),
            )
        })?;
    app.require_library_permission(
        actor,
        &title.library_id,
        scryer_domain::LibraryPermission::ResolveImports,
    )
    .await?;
    // Manual imports do not pass through the completed-download dispatcher, so
    // they carry their own check (FR-084).
    let _location_guard = app
        .acquire_location_title_mutation(
            &crate::location::ownership_guard::MANUAL_IMPORT_ENTRY,
            &title.id,
        )
        .await?;
    let episode_ids = files
        .iter()
        .flat_map(manual_import_mapping_episode_ids)
        .collect::<Vec<_>>();
    let episode_titles = load_manual_import_episode_titles(app, &episode_ids).await?;
    for mapping in &files {
        for episode_id in manual_import_mapping_episode_ids(mapping) {
            check_manual_import_episode_target(&episode_titles, &title.id, Some(episode_id))?;
        }
        validate_manual_import_target_scope(
            app,
            &title.id,
            None,
            mapping.series_movie_link_id.as_deref(),
        )
        .await?;
    }
    ensure_manual_import_profile_slots_on_title(app, &title, release_evidence, &files).await?;
    let trusted_source_root = trusted_source_root.as_deref().ok_or_else(|| {
        AppError::validation_refused(
            crate::ImportReason::ManualImportSourceRootRequired,
            "manual import source root is required".to_string(),
        )
    })?;
    let disk = Disk::process();
    let trusted_source_root = disk
        .canonicalize(trusted_source_root)
        .await
        .map_err(|error| {
            let error = std::io::Error::from(error);
            manual_import_io_error(
                &error,
                format!(
                    "manual import source root is not accessible: {} ({error})",
                    trusted_source_root.display()
                ),
            )
        })?;
    let download_root = match completed {
        Some(download) => disk.canonicalize(&download.dest_dir).await.ok(),
        None => None,
    };

    let subtitle_roots = std::iter::once(trusted_source_root.clone())
        .chain(
            download_root
                .iter()
                .filter(|root| **root != trusted_source_root)
                .cloned(),
        )
        .collect::<Vec<_>>();
    let mut subtitle_failed = false;
    let mut subtitle_plan = if crate::archive_extractor::is_owned_archive_workspace(
        &trusted_source_root,
    ) {
        app.services
            .workflow
            .imports
            .set_archive_processing_pending(import_id, true)
            .await?;
        let discovery = async {
            let mut subtitle_videos = Vec::new();
            let replaced_sources =
                crate::archive_extractor::replaced_archive_sources(&trusted_source_root)?;
            for root in &subtitle_roots {
                let source = match completed {
                    Some(download) if download_root.as_ref() == Some(root) => {
                        ImportSource::of(download).at(root)
                    }
                    _ => ImportSource::from(root),
                };
                subtitle_videos.extend(
                    find_video_files(&source, listing_leaves_out_samples(&title.facet))?
                        .into_iter()
                        .filter(|video| !replaced_sources.contains(video))
                        .map(|video| (video.clone(), video)),
                );
            }
            subtitle_videos.sort();
            subtitle_videos.dedup();
            sidecars::SceneSubtitlePlan::discover_for_import(
                app,
                &title,
                import_id,
                &subtitle_videos,
                &subtitle_roots,
                &[],
            )
            .await
        }
        .await;
        match discovery {
            Ok(plan) => plan,
            Err(AppError::Canceled(message)) => return Err(AppError::Canceled(message)),
            Err(_) => {
                subtitle_failed = true;
                tracing::warn!(
                    import_id,
                    "manual scene subtitle discovery failed; preserving sources and continuing video import"
                );
                sidecars::SceneSubtitlePlan::default()
            }
        }
    } else {
        sidecars::SceneSubtitlePlan::default()
    };
    subtitle_plan.retain_sources(
        &files
            .iter()
            .map(|mapping| stored_path_to_path_buf(&mapping.file_path))
            .collect::<Vec<_>>(),
    );

    let title = app.title_for_naming(&title).await;
    let ImportPathSettings {
        media_root,
        rename_enabled,
        rename_template,
        folder_template,
        season_folder_template,
        specials_folder_template,
    } = resolve_import_paths(app, &title).await?;
    let full_folder_path = effective_title_folder_path(&media_root, &title, &folder_template, None);
    ensure_import_title_folder_available(app, &title, &full_folder_path).await?;
    let quality_profile =
        resolve_import_quality_profile(app, &title, &scryer_domain::ProfileSlot::main()).await?;
    // Added quality profiles a mapping names, resolved once each.
    let mut added_quality_profiles: HashMap<scryer_domain::ProfileSlot, crate::QualityProfile> =
        HashMap::new();
    let movie_primary_index = (crate::facet_definition(&title.facet).title_files
        == crate::TitleFiles::OnePrimary)
        .then(|| {
            std::iter::once(&trusted_source_root)
                .chain(download_root.iter())
                .filter_map(|root| select_manual_movie_primary(&files, &title.facet, root))
                .max_by_key(|&(index, size)| (size, std::cmp::Reverse(index)))
                .map(|(index, _)| index)
        })
        .flatten();

    let mut results = Vec::new();
    // Total bytes across every file this manual import brought in; stays `None`
    // until at least one file reports a size.
    let mut imported_size_bytes: Option<i64> = None;
    // Files this manual import landed as upgrades: the paths they
    // replaced elsewhere, and the destinations that were replaced in place.
    let mut upgrade_imported = false;
    let mut upgrade_deleted_paths: Vec<String> = Vec::new();
    let mut upgrade_in_place_paths: HashSet<String> = HashSet::new();
    // Indexes into `results` of files whose importer already emitted Import
    // Complete for them; the manual-level event covers only the rest.
    let mut self_notified_results: HashSet<usize> = HashSet::new();
    // Files the library already held: nothing was placed for them. Those that
    // got their release details from this import are reported as that.
    let mut present_results: HashSet<usize> = HashSet::new();
    let mut recorded_paths: Vec<String> = Vec::new();
    let mut recorded_episode_ids: Vec<String> = Vec::new();
    // How each file this manual import landed was placed, by its index into
    // `results`.
    let mut result_placements: HashMap<usize, scryer_domain::ImportFilePlacement> = HashMap::new();
    let placed_files =
        DownloadPlacedFiles::load_for_manual_import(app, import_id, completed).await?;
    let bad_files = crate::post_download_gate::TitleBadFiles::for_title(&title.id);

    for (mapping_index, mapping) in files.iter().enumerate() {
        let source = stored_path_to_path_buf(&mapping.file_path);
        let qualified = match qualify_manual_import_video_under_roots(
            &source,
            download_root.as_deref(),
            &trusted_source_root,
        )
        .await
        {
            Ok(Some(qualified)) => qualified,
            Ok(None) => {
                results.push(manual_import_file_result(
                    mapping,
                    false,
                    None,
                    Some(ImportErrorCode::PolicyMismatch),
                    Some("manual import candidate is no longer a valid video".to_string()),
                ));
                continue;
            }
            Err(err) => {
                results.push(manual_import_file_result(
                    mapping,
                    false,
                    None,
                    Some(if disk.follow(&source).await.exists() == Some(false) {
                        ImportErrorCode::FileNotFound
                    } else {
                        classify_manual_import_error(&err)
                    }),
                    Some(err.to_string()),
                ));
                continue;
            }
        };
        // Only a source this re-qualification content-probed as video carries
        // that proof into the import checks and destination naming.
        let content_qualified = qualified
            .video_facts
            .as_ref()
            .map(ContentQualifiedVideo::from_video_facts);
        let source = qualified.canonical_path;
        // A mapping may name the quality profile its file is kept for; with
        // none, the download's own profile (or main) holds, as before.
        let mapping_evidence = match mapping.profile_slot.as_ref() {
            Some(profile_slot) if profile_slot != release_evidence.profile_slot() => {
                std::borrow::Cow::Owned(release_evidence.for_profile_slot(profile_slot))
            }
            _ => std::borrow::Cow::Borrowed(release_evidence),
        };
        let release_evidence: &ReleaseEvidence = &mapping_evidence;

        let target = match manual_import_mapping_target(mapping, &title.facet) {
            Ok(target) => target,
            Err(error) if error.requires_manual_reconciliation() => return Err(error),
            Err(err) => {
                results.push(manual_import_file_result(
                    mapping,
                    false,
                    None,
                    Some(ImportErrorCode::Unknown),
                    Some(err.to_string()),
                ));
                continue;
            }
        };

        let mapped_episode_ids = match target {
            ManualImportMappingTarget::Episode(episode_ids) => episode_ids,
            ManualImportMappingTarget::Movie => {
                // Only the primary movie file is imported; the other mapped
                // videos are samples/extras and are recorded as skipped so they
                // neither reach the movie importer nor block completion.
                match movie_primary_index {
                    Some(primary_index) if primary_index == mapping_index => {}
                    Some(_) => {
                        results.push(manual_import_skipped_file_result(
                            mapping,
                            "skipped: not the primary movie file".to_string(),
                        ));
                        continue;
                    }
                    None => {
                        results.push(manual_import_file_result(
                            mapping,
                            false,
                            None,
                            Some(ImportErrorCode::PolicyMismatch),
                            Some(MANUAL_MOVIE_NO_PRIMARY_FILE.to_string()),
                        ));
                        continue;
                    }
                }
                // Reuse the canonical movie import rather than re-deriving
                // destination and naming here: a manually chosen file must land
                // exactly where the automatic path would have put it, or the
                // same movie ends up named two different ways depending on how
                // it was imported.
                // The canonical movie import derives naming and metadata from
                // the completed download, so it needs one. Every path that can
                // produce a Movie target today resolves the source download
                // first; report rather than unwrap, so a future caller without
                // one gets a message instead of a panic.
                let Some(completed) = completed else {
                    results.push(manual_import_file_result(
                        mapping,
                        false,
                        None,
                        Some(ImportErrorCode::Unknown),
                        Some(
                            "manual movie import requires the completed download context"
                                .to_string(),
                        ),
                    ));
                    continue;
                };
                let result = import_movie_download(
                    app,
                    actor,
                    &title,
                    import_id,
                    completed,
                    release_evidence,
                    // Manual import never asks srrdb: an operator already told
                    // Scryer what this file is.
                    std::slice::from_ref(&ImportVideoFile::physical(source.clone()).with_disc_selection(mapping.disc_selection.clone()).with_content_qualified(content_qualified)),
                    Utc::now(),
                    // An operator picked this file. The same bypass the manual
                    // episode path passes: no automatic sample rail, and no
                    // truth-verdict rejection that would blocklist their choice.
                    crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck,
                )
                .await;
                let file_result = match result {
                    Ok(import_result) => {
                        let success = import_result.dest_path.is_some()
                            && import_result.error_message.is_none();
                        // The movie import already sent its own Import Complete,
                        // upgrade flag and all, so this file stays out of the
                        // manual-level one below.
                        if success {
                            self_notified_results.insert(results.len());
                        }
                        with_movie_import_reason(
                            ManualImportFileResult {
                                source_fault: import_result.source_fault,
                                ..manual_import_file_result(
                                    mapping,
                                    success,
                                    import_result.dest_path,
                                    (!success).then_some(ImportErrorCode::Unknown),
                                    import_result.error_message,
                                )
                            },
                            import_result.reason_code.as_deref(),
                            import_result.declared_extent,
                        )
                    }
                    Err(error) if error.requires_manual_reconciliation() => return Err(error),
                    Err(error) => manual_import_failed_file(mapping, &error),
                };
                results.push(file_result);
                continue;
            }
            ManualImportMappingTarget::SeriesMovie(series_movie_link_id) => {
                let result = execute_manual_series_movie_import(
                    app,
                    actor,
                    import_id,
                    &title,
                    completed,
                    release_evidence,
                    &source,
                    content_qualified,
                    mapping,
                    series_movie_link_id,
                    &full_folder_path,
                    &season_folder_template,
                    &specials_folder_template,
                    rename_enabled,
                )
                .await?;
                results.push(result);
                continue;
            }
        };

        // Look up every episode this mapping covers. A well-named
        // multi-episode file (`S01E27E28`) maps to more than one, and each id
        // is resolved and scoped to the title here so one bad id fails that
        // file rather than the whole import.
        let mut mapped_episodes = Vec::with_capacity(mapped_episode_ids.len());
        let mut lookup_failure = None;
        for episode_id in &mapped_episode_ids {
            match app
                .services
                .catalog
                .shows
                .get_episode_by_id(episode_id)
                .await
            {
                Ok(Some(ep)) if ep.title_id == title.id => mapped_episodes.push(ep),
                Ok(Some(_)) => {
                    lookup_failure = Some((
                        ImportErrorCode::EpisodeNotFound,
                        format!("episode {episode_id} does not belong to title {}", title.id),
                    ));
                    break;
                }
                Ok(None) => {
                    lookup_failure = Some((
                        ImportErrorCode::EpisodeNotFound,
                        format!("episode not found: {episode_id}"),
                    ));
                    break;
                }
                Err(err) => {
                    lookup_failure = Some((
                        ImportErrorCode::EpisodeLookupFailed,
                        format!("episode lookup failed: {}", err),
                    ));
                    break;
                }
            }
        }
        if let Some((error_code, error_message)) = lookup_failure {
            results.push(manual_import_file_result(
                mapping,
                false,
                None,
                Some(error_code),
                Some(error_message),
            ));
            continue;
        }
        // One file lands under one season folder with one name, so a mapping
        // that spans seasons is an operator mistake rather than a
        // multi-episode file.
        if mapped_episodes
            .iter()
            .map(|episode| {
                episode
                    .season_number
                    .as_deref()
                    .map(str::trim)
                    .unwrap_or_default()
                    .to_string()
            })
            .collect::<std::collections::HashSet<_>>()
            .len()
            > 1
        {
            results.push(manual_import_file_result(
                mapping,
                false,
                None,
                Some(ImportErrorCode::PolicyMismatch),
                Some(
                    "manual import mapping cannot assign one file to episodes in different seasons"
                        .to_string(),
                ),
            ));
            continue;
        }
        let Some(episode) = mapped_episodes.first().cloned() else {
            results.push(manual_import_file_result(
                mapping,
                false,
                None,
                Some(ImportErrorCode::EpisodeNotFound),
                Some("manual import mapping resolved no episode target".to_string()),
            ));
            continue;
        };

        // Parse release metadata for quality/codec tokens. The operator's
        // mapping decides the episode; the parse still honours the multi-file
        // rule so the release-type/coverage facts it carries stay honest.
        let parsed = build_augmented_episode_import_metadata_for_title(
            &source,
            release_evidence,
            &title,
            files.len() > 1,
        );

        let season_num: u32 = episode
            .season_number
            .as_ref()
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        let ep_num_str = episode.episode_number.clone().unwrap_or_default();
        let target_episodes = if let Some(selection) = &mapping.disc_selection {
            let ids = selection
                .episode_mappings
                .iter()
                .flat_map(|mapping| mapping.episode_ids.iter().cloned())
                .collect::<Vec<_>>();
            let episodes = app.services.catalog.shows.get_episodes_by_ids(&ids).await?;
            if episodes.len() != ids.len() || episodes.iter().any(|item| item.title_id != title.id)
            {
                return Err(AppError::validation_refused(crate::ImportReason::MappedDiscEpisodeNoLongerBelongsImportTitle, "a mapped disc episode no longer belongs to the import title"));
            }
            episodes
        } else {
            mapped_episodes
        };
        let mapping_profile_slot = release_evidence.profile_slot();
        if !mapping_profile_slot.is_main()
            && !added_quality_profiles.contains_key(mapping_profile_slot)
        {
            match resolve_import_quality_profile(app, &title, mapping_profile_slot).await {
                Ok(profile) => {
                    added_quality_profiles.insert(mapping_profile_slot.clone(), profile);
                }
                Err(error) if error.requires_manual_reconciliation() => return Err(error),
                Err(error) => {
                    let message = error.to_string();
                    results.push(manual_import_file_result(
                        mapping,
                        false,
                        None,
                        Some(classify_manual_import_error(&error)),
                        Some(message),
                    ));
                    continue;
                }
            }
        }
        let mapping_quality_profile = added_quality_profiles
            .get(mapping_profile_slot)
            .unwrap_or(&quality_profile);
        match execute_resolved_episode_import(
            app,
            actor,
            &title,
            import_id,
            completed,
            rename_enabled && mapping.disc_selection.is_none(),
            &rename_template,
            &season_folder_template,
            &specials_folder_template,
            &full_folder_path,
            &source,
            content_qualified,
            &parsed,
            &target_episodes,
            &target_episodes,
            season_num,
            &ep_num_str,
            episode.absolute_number.as_deref(),
            episode.title.as_deref(),
            mapping_quality_profile,
            None,
            crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck,
            crate::import_decide::ImportOrigin::OperatorQueued,
            release_evidence.announced_size_bytes(),
            release_evidence.release_listing_json(),
            false,
            mapping.disc_selection.as_ref(),
            &placed_files,
            &bad_files,
            mapping_profile_slot,
            false,
            false,
        )
        .await
        {
            Ok(EpisodeImportOutcome::Imported {
                dest_path,
                imported_media_file_id,
                reason_code,
                size_bytes,
                source_cleanup,
                previous_path,
                placement,
                destination_permit: _destination_permit,
                container_truncation,
                ..
            }) => {
                if reason_code.as_deref() == Some("upgrade") {
                    upgrade_imported = true;
                    match previous_path {
                        Some(previous_path) => upgrade_deleted_paths.push(previous_path),
                        None => {
                            upgrade_in_place_paths.insert(dest_path.clone());
                        }
                    }
                }
                if let Some(completed) = completed {
                    persist_file_import_artifact(
                        app,
                        import_id,
                        completed,
                        title.id.as_str(),
                        &source,
                        "episode",
                        "imported",
                        reason_code.as_deref(),
                        imported_media_file_id.as_deref(),
                        &target_episodes,
                    )
                    .await?;
                }
                finalize_deferred_import_source_cleanup(
                    app,
                    source_cleanup.map(|guard| *guard),
                    &crate::stored_paths::stored_path_to_path_buf(&dest_path),
                    completed,
                )
                .await?;
                // An operator's manual import lands the same file the
                // automatic path would have, so it earns the same sidecar.
                // Additional files (samples, extras) are not the episode and
                // never get one, matching the automatic path.
                if reason_code.as_deref() != Some("additional_file") {
                    write_imported_media_nfo(
                        app,
                        &title,
                        &crate::stored_paths::stored_path_to_path_buf(&dest_path),
                        imported_media_file_id.as_deref(),
                        ImportedSidecar::Episodes(&target_episodes),
                        None,
                    )
                    .await;
                }
                if let Some(size_bytes) = size_bytes {
                    imported_size_bytes =
                        Some(imported_size_bytes.unwrap_or(0).saturating_add(size_bytes));
                }
                result_placements.insert(results.len(), placement);
                results.push(with_container_truncation(
                    manual_import_file_result(mapping, true, Some(dest_path), None, None),
                    container_truncation
                        .map(|_| crate::MediaReason::ProbeContainerTruncated.code()),
                    container_truncation.and_then(|truncation| truncation.declared_extent),
                ));
            }
            Ok(EpisodeImportOutcome::Skipped {
                message,
                reason_code,
                skip_reason,
                already_present_destination,
                declared_extent,
                source_fault,
                ..
            }) => {
                if episode_skip_is_already_present(skip_reason.as_ref()) {
                    // The identical file already sits at the destination (an
                    // earlier import landed it): the operator's mapping is
                    // satisfied, not failed. Record it like the automatic path
                    // so verification counts the unit and the tracked download
                    // finalizes as imported instead of re-offering an import
                    // that can never succeed.
                    if let Some(completed) = completed {
                        persist_file_import_artifact(
                            app,
                            import_id,
                            completed,
                            title.id.as_str(),
                            &source,
                            "episode",
                            "already_present",
                            reason_code.as_deref(),
                            already_present_destination
                                .as_ref()
                                .map(|present| present.media_file_id.as_str()),
                            &target_episodes,
                        )
                        .await?;
                    }
                    // No file was placed, so the import's own report leaves
                    // this one out.
                    present_results.insert(results.len());
                    if let Some(present) = already_present_destination
                        .as_ref()
                        .filter(|present| present.newly_recorded)
                    {
                        recorded_paths.push(present.path.clone());
                        append_unique_episode_ids(
                            &mut recorded_episode_ids,
                            &mapped_episode_ids
                                .iter()
                                .map(|id| id.to_string())
                                .collect::<Vec<_>>(),
                        );
                    }
                    results.push(manual_import_file_result(
                        mapping,
                        true,
                        already_present_destination.map(|present| present.path),
                        None,
                        None,
                    ));
                    continue;
                }
                results.push(with_container_truncation(
                    ManualImportFileResult {
                        source_fault,
                        ..manual_import_file_result(
                            mapping,
                            false,
                            None,
                            Some(manual_import_error_from_skip_reason(skip_reason.clone())),
                            Some(message),
                        )
                    },
                    reason_code.as_deref(),
                    declared_extent,
                ));
            }
            Ok(EpisodeImportOutcome::Ignored { message, .. }) => {
                // Automatic pack planning is never active for an operator's
                // explicit manual mapping. Keep this arm non-successful if a
                // future caller reaches it rather than turning it into a
                // manual ignore action.
                results.push(manual_import_file_result(
                    mapping,
                    false,
                    None,
                    Some(manual_import_error_from_skip_reason(None)),
                    Some(message),
                ));
            }
            Ok(EpisodeImportOutcome::Rejected { rejection, .. }) => {
                results.push(ManualImportFileResult {
                    source_fault: rejection.source_fault,
                    ..manual_import_file_result(
                        mapping,
                        false,
                        None,
                        Some(manual_import_error_from_skip_reason(
                            rejection.skip_reason.clone(),
                        )),
                        Some(rejection.message),
                    )
                });
            }
            Err(error) if error.requires_manual_reconciliation() => return Err(error),
            Err(err) => results.push(manual_import_failed_file(mapping, &err)),
        }
    }

    let mut delivered_sources = Vec::new();
    for result in &results {
        if result.success
            && let Some(destination) = result.dest_path.as_deref()
        {
            let delivery = subtitle_plan
                .deliver(
                    app,
                    &title.id,
                    &stored_path_to_path_buf(&result.file_path),
                    &stored_path_to_path_buf(destination),
                )
                .await;
            if delivery.is_ok() {
                delivered_sources.push(stored_path_to_path_buf(&result.file_path));
            } else {
                subtitle_failed = true;
                tracing::warn!(
                    import_id,
                    "manual scene subtitle delivery failed; imported video and sources preserved"
                );
            }
        }
    }

    if subtitle_failed
        || subtitle_plan.has_pending_sources(delivered_sources.iter().map(PathBuf::as_path))
    {
        for result in results.iter_mut().filter(|result| result.success) {
            result.error_code = Some(ImportErrorCode::SceneSubtitlePending);
            result.error_message = Some(SCENE_SUBTITLE_PENDING_WARNING.into());
        }
    }

    // Successful files the manual-level Import Complete still has to report.
    let manually_notified = || {
        results
            .iter()
            .enumerate()
            .filter(|(index, result)| {
                result.success
                    && !self_notified_results.contains(index)
                    && !present_results.contains(index)
            })
            .map(|(_, result)| result)
    };
    let imported_updates: Vec<scryer_domain::MediaPathUpdate> = upgrade_deleted_paths
        .into_iter()
        .map(deleted_media_update)
        .chain(
            manually_notified()
                .filter_map(|result| result.dest_path.clone())
                .map(|path| {
                    if upgrade_in_place_paths.contains(&path) {
                        modified_media_update(path)
                    } else {
                        created_media_update(path)
                    }
                }),
        )
        .collect();

    let success_count = results.iter().filter(|r| r.success).count();
    // The per-episode sidecars are written as each file lands, but the
    // series-level ones belong to the folder and are written once. A manual
    // import can be the first — or only — file a series ever receives, so it
    // owes them exactly as the automatic path does. Movies have no series
    // document; the movie sidecar is the per-file one already written above.
    if success_count > 0 && crate::facet_definition(&title.facet).has_episodes {
        let nfo_enabled = match app
            .resolve_nfo_write_on_import(Some(&title.library_id), &title.facet)
            .await
        {
            Ok(enabled) => enabled,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    title_id = %title.id,
                    "failed to resolve the NFO sidecar setting; no series sidecar written"
                );
                false
            }
        };
        write_series_sidecars(app, &title, &full_folder_path, nfo_enabled).await;
    }
    let (terminal_status, _, _) = manual_import_terminal_status_and_error(&results);
    let manually_notified_count = manually_notified().count();
    if manually_notified_count > 0 && terminal_status == ImportStatus::Completed {
        let mut episode_ids = Vec::new();
        for result in manually_notified() {
            for episode_id in &result.episode_ids {
                if !episode_ids.contains(episode_id) {
                    episode_ids.push(episode_id.clone());
                }
            }
        }
        app.append_domain_event(new_title_domain_event(
            actor,
            &title,
            DomainEventPayload::ImportCompleted(ImportCompletedEventData {
                title: title_context_snapshot(&title),
                media_updates: imported_updates,
                imported_count: manually_notified_count as i32,
                import_id: None,
                source_system: completed.map(|download| download.client_type.clone()),
                source_ref: completed.map(|download| download.download_client_item_id.clone()),
                source_title: release_evidence.release_title(
                    files
                        .first()
                        .map(|mapping| Path::new(mapping.file_path.as_str())),
                ),
                source_path: (files.len() == 1).then(|| files[0].file_path.clone()),
                dest_path: manually_notified()
                    .next()
                    .and_then(|result| result.dest_path.clone()),
                quality: None,
                episode_ids,
                size_bytes: imported_size_bytes,
                upgrade: upgrade_imported,
                file_placements: (0..results.len())
                    .filter(|index| {
                        results[*index].success && !self_notified_results.contains(index)
                    })
                    .filter_map(|index| result_placements.remove(&index))
                    .collect(),
                profile_slot: release_evidence.profile_slot().clone(),
            }),
        ))
        .await?;
    }
    if !recorded_paths.is_empty() {
        app.append_domain_event(new_title_domain_event(
            actor,
            &title,
            DomainEventPayload::MediaFileReleaseRecorded(MediaFileReleaseRecordedEventData {
                title: title_context_snapshot(&title),
                file_paths: recorded_paths,
                import_id: Some(import_id.to_string()),
                source_system: completed.map(|download| download.client_type.clone()),
                source_ref: completed.map(|download| download.download_client_item_id.clone()),
                source_title: release_evidence.release_title(
                    files
                        .first()
                        .map(|mapping| Path::new(mapping.file_path.as_str())),
                ),
                source_path: (files.len() == 1).then(|| files[0].file_path.clone()),
                quality: None,
                episode_ids: recorded_episode_ids,
                profile_slot: release_evidence.profile_slot().clone(),
            }),
        ))
        .await?;
    }

    Ok(results)
}

/// Backstop for a manual import whose record reached `Completed` but whose
/// tracked download was never terminalized (crash, dropped reply, restart).
///
/// Bounded three ways: the store query only returns records updated inside
/// the recovery window, `reconciled_import_ids` makes each record a one-time
/// decision per process, and the tracked-download runtime only marks a source
/// the client finished before the record completed and that is waiting on
/// import (a fresh download reusing an old item id is left alone). Busy or
/// not-yet-tracked sources are retried on a later tick without logging.
/// Per-process memory of what the recovery loop already decided about a
/// completed manual-import record, so a 2 s tick does not re-ask the tracked
/// download service the same question for 24 h.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ManualImportRecoveryMemo {
    /// Marked, already imported, or can never recover — never revisit.
    Settled,
    /// The tracked download was not known (not yet tracked, or its client
    /// history entry is gone); ask again after this instant, on a growing
    /// backoff.
    RetryAfter {
        next_check_at: DateTime<Utc>,
        attempts: u32,
    },
}

/// Backoff for an untracked record: a just-completed download may not be
/// tracked for a tick or two, but one whose history entry is gone will never
/// be, so the cadence grows quickly to the same cap the import retry uses.
fn manual_import_recovery_retry_delay(attempts: u32) -> chrono::Duration {
    crate::tracked_downloads::import_execution_retry_delay(attempts)
}

/// The completed manual imports in the recovery window the sweep still has
/// to look at, newest first, after forgetting memo entries that aged out of
/// the window. The window is read as ids alone; only records the memo does
/// not settle or defer are read in full, so an idle tick decodes no import
/// rows. `None` when the window could not be read.
async fn list_completed_manual_imports_needing_recovery(
    app: &AppUseCase,
    worker: &PollingWorker,
    memo: &mut HashMap<String, ManualImportRecoveryMemo>,
    now: DateTime<Utc>,
    updated_after: DateTime<Utc>,
) -> Option<Vec<scryer_domain::ImportRecord>> {
    let imports = &app.services.workflow.imports;
    let ids = match imports
        .list_completed_manual_import_ids(updated_after, MANUAL_IMPORT_RECOVERY_BATCH_SIZE)
        .await
    {
        Ok(Some(ids)) => ids,
        Ok(None) => {
            return match imports
                .list_completed_manual_imports(updated_after, MANUAL_IMPORT_RECOVERY_BATCH_SIZE)
                .await
            {
                Ok(records) => {
                    let live_ids = records
                        .iter()
                        .map(|record| record.id.as_str())
                        .collect::<HashSet<_>>();
                    memo.retain(|id, _| live_ids.contains(id.as_str()));
                    Some(records)
                }
                Err(error) => {
                    worker.warn_error("list_completed_manual_imports", &error);
                    None
                }
            };
        }
        Err(error) => {
            worker.warn_error("list_completed_manual_imports", &error);
            return None;
        }
    };
    // Records that aged out of the window never come back; forget them.
    let live_ids = ids.iter().map(String::as_str).collect::<HashSet<_>>();
    memo.retain(|id, _| live_ids.contains(id.as_str()));
    if app.runtime.acquisition.tracked_download_handle.is_none() {
        return Some(Vec::new());
    }
    let due = ids
        .iter()
        .filter(|id| match memo.get(id.as_str()) {
            Some(ManualImportRecoveryMemo::Settled) => false,
            Some(ManualImportRecoveryMemo::RetryAfter { next_check_at, .. }) => {
                *next_check_at <= now
            }
            None => true,
        })
        .cloned()
        .collect::<Vec<_>>();
    if due.is_empty() {
        return Some(Vec::new());
    }
    let mut by_id = match imports.get_imports_by_ids(&due).await {
        Ok(records) => records
            .into_iter()
            .map(|record| (record.id.clone(), record))
            .collect::<HashMap<_, _>>(),
        Err(error) => {
            worker.warn_error("list_completed_manual_imports", &error);
            return None;
        }
    };
    // A record that left the completed state between the two reads is no
    // longer in the window; the next tick forgets it like any other.
    Some(
        due.iter()
            .filter_map(|id| by_id.remove(id))
            .filter(|record| {
                record.import_type == ImportType::ManualImport
                    && record.status == ImportStatus::Completed
            })
            .collect(),
    )
}

async fn recover_completed_manual_imports(
    app: &AppUseCase,
    worker: &PollingWorker,
    memo: &mut HashMap<String, ManualImportRecoveryMemo>,
) {
    use crate::tracked_downloads::ManualImportRecoveryOutcome;

    let now = Utc::now();
    let updated_after = now - chrono::Duration::hours(MANUAL_IMPORT_RECOVERY_WINDOW_HOURS);
    let Some(records) =
        list_completed_manual_imports_needing_recovery(app, worker, memo, now, updated_after).await
    else {
        return;
    };
    let Some(handle) = app.runtime.acquisition.tracked_download_handle.as_ref() else {
        return;
    };

    for record in records {
        let attempts = match memo.get(&record.id) {
            Some(ManualImportRecoveryMemo::Settled) => continue,
            Some(ManualImportRecoveryMemo::RetryAfter {
                next_check_at,
                attempts,
            }) => {
                if *next_check_at > now {
                    continue;
                }
                *attempts
            }
            None => 0,
        };
        let Some(recovery) = completed_manual_import_recovery(&record) else {
            // Partial, malformed, or identity-less: it will never recover.
            memo.insert(record.id, ManualImportRecoveryMemo::Settled);
            continue;
        };
        let source_identity = recovery.source_identity;
        let canonical_download_id = match app
            .services
            .workflow
            .imports
            .canonical_download_id_for_import(&record.id)
            .await
        {
            Ok(canonical_download_id) => canonical_download_id,
            Err(error) => {
                worker.warn_error("recovered_manual_import_canonical_download_id", &error);
                None
            }
        };
        match handle
            .mark_imported_if_awaiting_import_for_download(
                source_identity.clone(),
                canonical_download_id,
                recovery.record_completed_at,
                recovery.proven_by_placement,
            )
            .await
        {
            Ok(ManualImportRecoveryOutcome::Marked) => {
                memo.insert(record.id, ManualImportRecoveryMemo::Settled);
                if let Err(error) = app
                    .services
                    .workflow
                    .imports
                    .delete_manual_import_selections_for_source(&source_identity)
                    .await
                {
                    worker.warn_error("cleanup_recovered_manual_import_selection", &error);
                }
            }
            Ok(ManualImportRecoveryOutcome::Unchanged) => {
                memo.insert(record.id, ManualImportRecoveryMemo::Settled);
            }
            Ok(ManualImportRecoveryOutcome::Untracked) => {
                let attempts = attempts.saturating_add(1);
                memo.insert(
                    record.id,
                    ManualImportRecoveryMemo::RetryAfter {
                        next_check_at: now + manual_import_recovery_retry_delay(attempts),
                        attempts,
                    },
                );
            }
            // Busy is momentary: ask again next tick.
            Ok(ManualImportRecoveryOutcome::Busy) => {}
            Err(error) => worker.warn_error("recover_completed_manual_import", &error),
        }
    }
}

struct CompletedManualImportRecovery {
    source_identity: ClientJobLocator,
    /// When the record reached `Completed`: `finished_at`, falling back to
    /// `updated_at`. Only a tracked download the client finished before this
    /// may be terminalized on the strength of the record.
    record_completed_at: DateTime<Utc>,
    /// The record placed a file copied from this very download, a disc
    /// import, which proves the import whatever the tracked row restored.
    proven_by_placement: bool,
}

fn import_record_completed_at(record: &ImportRecord) -> Option<DateTime<Utc>> {
    record
        .finished_at
        .as_deref()
        .into_iter()
        .chain(std::iter::once(record.updated_at.as_str()))
        .find_map(|value| {
            DateTime::parse_from_rfc3339(value.trim())
                .ok()
                .map(|value| value.with_timezone(&Utc))
        })
}

fn completed_manual_import_recovery(
    record: &ImportRecord,
) -> Option<CompletedManualImportRecovery> {
    if record.import_type != ImportType::ManualImport || record.status != ImportStatus::Completed {
        return None;
    }
    let result_json = record.result_json.as_deref()?;
    let Ok(result) = scryer_codec::json::from_str::<ManualImportExecutionResult>(result_json) else {
        return placed_disc_pick_recovery(record, result_json);
    };
    // Skipped mappings (movie samples/extras beside the primary) were never
    // attempted; only attempted mappings must have succeeded.
    let attempted = result
        .file_results
        .iter()
        .filter(|file| !file.skipped)
        .collect::<Vec<_>>();
    if result.import_id != record.id
        || result.status != ImportStatus::Completed
        || attempted.is_empty()
        || attempted
            .iter()
            .any(|file| !file.success || manual_file_has_scene_subtitle_hold(file))
        || !result
            .client_type
            .eq_ignore_ascii_case(&record.source_system)
        || result.download_client_item_id != record.source_ref
        || record.source_system.trim().is_empty()
        || record.source_ref.trim().is_empty()
    {
        return None;
    }
    let client_id = record
        .source_client_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    // Without a usable completion time the record cannot prove it predates the
    // tracked download's completion, so it cannot safely recover anything.
    let record_completed_at = import_record_completed_at(record)?;
    Some(CompletedManualImportRecovery {
        source_identity: ClientJobLocator::new(
            Some(client_id),
            &record.source_system,
            &record.source_ref,
        ),
        record_completed_at,
        proven_by_placement: false,
    })
}

/// A picked disc title is placed by the canonical movie import, which
/// records its own result on the manual record. A placed one, or one whose
/// movie already held the file this download placed, recovers its download
/// like any completed manual import.
fn placed_disc_pick_recovery(
    record: &ImportRecord,
    result_json: &str,
) -> Option<CompletedManualImportRecovery> {
    let result = scryer_codec::json::from_str::<ImportResult>(result_json).ok()?;
    let kept = scryer_codec::json::from_str::<serde_json::Value>(&record.payload_json)
        .is_ok_and(|payload| payload[crate::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY] == true);
    let placed = result.decision == ImportDecision::Imported
        || (result.skip_reason == Some(ImportSkipReason::AlreadyImported)
            && result.reason_code.as_deref().and_then(crate::ImportReason::parse)
                == Some(crate::ImportReason::IncumbentPlacedByThisDownload));
    if !kept
        || !placed
        || result.import_id != record.id
        || record.source_system.trim().is_empty()
        || record.source_ref.trim().is_empty()
    {
        return None;
    }
    let client_id = record
        .source_client_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(CompletedManualImportRecovery {
        source_identity: ClientJobLocator::new(
            Some(client_id),
            &record.source_system,
            &record.source_ref,
        ),
        record_completed_at: import_record_completed_at(record)?,
        proven_by_placement: true,
    })
}

struct QueuedManualImportOutcome {
    status: ImportStatus,
    result_json: Option<String>,
    files_imported_this_pass: usize,
    completed: Option<CompletedDownload>,
    title_id: Option<String>,
    expected_mapping_count: Option<usize>,
    prior_import_proven: bool,
    /// Set when the pass placed and cataloged its files but a source cleanup
    /// holding no sources could not finish: the import waits pending for a
    /// retry, counted from the previous attempt.
    cleanup_retry: Option<ManualCleanupRetry>,
}

/// A manual import pass whose files are placed and cataloged but whose source
/// cleanup could not finish, kept so the retry state can be written with the
/// attempt count the previous result carries.
struct ManualCleanupRetry {
    message: String,
    file_results: Vec<ManualImportFileResult>,
}

impl ManualCleanupRetry {
    /// The record's status and result after this many failed cleanup
    /// attempts. The files are placed and cataloged; only the source cleanup
    /// keeps failing, so once the limit is reached the import stops retrying
    /// and is left failed, coded, for the operator to look at.
    fn settle(
        &self,
        import_id: &str,
        payload: &ManualImportRequestPayload,
        retry_attempts: u32,
    ) -> (ImportStatus, Option<String>) {
        if retry_attempts >= MANUAL_IMPORT_CLEANUP_RETRY_LIMIT {
            (
                ImportStatus::Failed,
                self.retry_limit_result_json(import_id, payload, retry_attempts),
            )
        } else {
            (
                ImportStatus::Pending,
                self.pending_result_json(import_id, payload, retry_attempts),
            )
        }
    }

    fn pending_result_json(
        &self,
        import_id: &str,
        payload: &ManualImportRequestPayload,
        retry_attempts: u32,
    ) -> Option<String> {
        manual_import_pending_result_json(
            import_id,
            payload,
            self.message.clone(),
            false,
            retry_attempts,
            Some(Utc::now() + manual_import_recovery_retry_delay(retry_attempts)),
            self.file_results.clone(),
        )
    }

    /// The settled result once cleanup has failed
    /// [`MANUAL_IMPORT_CLEANUP_RETRY_LIMIT`] times: failed, never retried.
    fn retry_limit_result_json(
        &self,
        import_id: &str,
        payload: &ManualImportRequestPayload,
        retry_attempts: u32,
    ) -> Option<String> {
        scryer_codec::json::to_string(&ManualImportExecutionResult {
            import_id: import_id.to_string(),
            client_type: payload.client_type.clone(),
            download_client_item_id: payload.download_client_item_id.clone(),
            title_id: payload.title_id.clone(),
            status: ImportStatus::Failed,
            error_code: Some(ImportErrorCode::IoFailed),
            error_message: Some(format!(
                "{} (gave up after {retry_attempts} attempts)",
                self.message
            )),
            reason_code: Some(crate::ImportReason::RetryLimitReached.code().to_string()),
            requires_reconciliation: false,
            retry_attempts,
            next_retry_at: None,
            file_results: self.file_results.clone(),
            disc_copy_end: None,
            completed_at: Utc::now(),
        })
        .ok()
    }
}

/// Source-cleanup failures a manual import is retried through before it is
/// settled as failed.
const MANUAL_IMPORT_CLEANUP_RETRY_LIMIT: u32 = 6;

impl QueuedManualImportOutcome {
    fn source_unavailable(import_id: &str, payload: &ManualImportRequestPayload) -> Self {
        Self {
            status: ImportStatus::Failed,
            result_json: manual_import_source_failed_result_json(
                import_id,
                payload,
                MANUAL_IMPORT_SOURCE_UNAVAILABLE.to_string(),
            ),
            files_imported_this_pass: 0,
            completed: None,
            title_id: payload.title_id.clone(),
            expected_mapping_count: None,
            prior_import_proven: false,
            cleanup_retry: None,
        }
    }

    fn already_imported(import_id: &str, payload: &ManualImportRequestPayload) -> Self {
        let now = Utc::now();
        let result = scryer_domain::ImportResult {
            import_id: import_id.to_string(),
            decision: ImportDecision::Skipped,
            skip_reason: Some(ImportSkipReason::AlreadyImported),
            title_id: payload.title_id.clone(),
            source_system: Some(payload.client_type.clone()),
            source_ref: Some(payload.download_client_item_id.clone()),
            source_title: None,
            source_path: String::new(),
            dest_path: None,
            quality: None,
            episode_ids: Vec::new(),
            file_size_bytes: None,
            link_type: None,
            error_message: None,
            release_burned: false,
            release_refused: false,
            started_at: now,
            completed_at: now,
            upgrade: false,
            upgrade_previous_path: None,
            reason_code: None,
            needs_reconciliation: false,
            disc_copy_end: None,
            source_cleanup_failed: false,
            declared_extent: None,
            source_fault: None,
        };
        Self {
            status: ImportStatus::Skipped,
            result_json: scryer_codec::json::to_string(&result).ok(),
            files_imported_this_pass: 0,
            completed: None,
            title_id: payload.title_id.clone(),
            expected_mapping_count: None,
            prior_import_proven: true,
            cleanup_retry: None,
        }
    }
}

async fn execute_queued_manual_import_with_outcome(
    app: &AppUseCase,
    import_id: &str,
    payload: &ManualImportRequestPayload,
) -> AppResult<QueuedManualImportOutcome> {
    let start = job_run::ImportRunStart {
        job_key: crate::JobKey::ManualImport,
        trigger_source: crate::JobTriggerSource::Manual,
        owner_user_id: payload.requested_by_user_id.clone(),
        title_id: payload.title_id.clone(),
    };
    job_run::run_import_as_job(
        app,
        import_id,
        start,
        execute_queued_manual_import_pass(app, import_id, payload),
        |outcome: &AppResult<QueuedManualImportOutcome>| match outcome {
            Ok(outcome) => job_run::ImportRunEnd::from_manual(&outcome.status),
            Err(error) => job_run::ImportRunEnd::from_error(error),
        },
    )
    .await
}

async fn execute_queued_manual_import_pass(
    app: &AppUseCase,
    import_id: &str,
    payload: &ManualImportRequestPayload,
) -> AppResult<QueuedManualImportOutcome> {
    let outcome = execute_queued_manual_import_with_outcome_inner(app, import_id, payload).await;
    let preservation_pending = app
        .services
        .workflow
        .imports
        .get_import_by_id(import_id)
        .await
        .ok()
        .flatten()
        .and_then(|record| scryer_codec::json::from_str::<serde_json::Value>(&record.payload_json).ok())
        .is_none_or(|payload| payload["archive_processing_pending"].as_bool() == Some(true));
    if outcome
        .as_ref()
        .is_ok_and(|outcome| outcome.status == ImportStatus::Completed)
        && !preservation_pending
        && let Some(workspace_root) = payload.archive_workspace_root.as_deref()
    {
        let workspace_root = stored_path_to_path_buf(workspace_root);
        // A download's own workspace goes when the download settles, as an
        // automatic import's does; a selection's own goes with its import.
        if !crate::import::archive_extraction::is_download_workspace_path(&workspace_root) {
            crate::archive_extractor::cleanup_extracted_dir(&workspace_root).await;
        }
    }
    outcome
}

async fn execute_queued_manual_import_with_outcome_inner(
    app: &AppUseCase,
    import_id: &str,
    payload: &ManualImportRequestPayload,
) -> AppResult<QueuedManualImportOutcome> {
    let user_id = payload.requested_by_user_id.as_deref().ok_or_else(|| {
        AppError::validation_refused(
            crate::ImportReason::ManualImportRequestMissingActor,
            "manual import request is missing an actor",
        )
    })?;
    let owner = crate::WorkOwner::from_stored_user_id(Some(user_id))
        .with_limit(payload.requested_by_limit.clone());
    let actor = app.caller_for_work(&owner).await?.ok_or_else(|| {
        AppError::validation_refused(
            crate::ImportReason::ManualImportRequestActorNoLongerExists,
            "manual import request actor no longer exists",
        )
    })?;

    let Some(title_id) = payload
        .title_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
    else {
        return Ok(QueuedManualImportOutcome::source_unavailable(
            import_id, payload,
        ));
    };
    let Some(client_id) = payload
        .client_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
    else {
        return Ok(QueuedManualImportOutcome::source_unavailable(
            import_id, payload,
        ));
    };
    let client_type = payload.client_type.trim();
    let download_client_item_id = payload.download_client_item_id.trim();
    // The automatic import of this download takes the same source permit, so
    // the two never run against it at once: one waiting out its retry backoff
    // when the operator imports it by hand finds this import running, or this
    // one waits for it and then sees what it imported. The source comes before
    // the preparation permit, the order the automatic import uses.
    let (_source_permit, preparation_permit) = app
        .runtime
        .imports
        .execution_coordinator
        .acquire_source_then_preparation(client_id, client_type, download_client_item_id)
        .await;
    let authorized_source = match authorize_manual_import_source(
        app,
        &actor,
        client_id,
        client_type,
        download_client_item_id,
        title_id,
    )
    .await
    {
        Ok(source) => source,
        Err(_) => {
            return Ok(QueuedManualImportOutcome::source_unavailable(
                import_id, payload,
            ));
        }
    };
    if manual_import_source_was_already_imported(app, &authorized_source, import_id).await? {
        return Ok(QueuedManualImportOutcome::already_imported(
            import_id, payload,
        ));
    }
    let source_identity = authorized_source.identity;
    let completed = match resolve_authorized_manual_import_source(app, &source_identity).await {
        Ok(completed) => completed,
        Err(_) => {
            return Ok(QueuedManualImportOutcome::source_unavailable(
                import_id, payload,
            ));
        }
    };
    let release_evidence = match payload.release_evidence.clone() {
        Some(release_evidence) => release_evidence,
        None => resolve_release_evidence_for_completed_download(app, &completed, None).await?,
    };
    if let Some(submission_title_id) = release_evidence.title_id()
        && submission_title_id != title_id
    {
        return Err(AppError::validation_refused(crate::ImportReason::ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload, "manual import title does not match the Scryer submission that grabbed this download"
                .to_string()));
    }
    let trusted_source_root_result = match payload.trusted_source_root.as_deref() {
        Some(root) => {
            Disk::process()
                .canonicalize(stored_path_to_path_buf(root))
                .await
        }
        None => Disk::process().canonicalize(&completed.dest_dir).await,
    };
    let trusted_source_root = match trusted_source_root_result {
        Ok(root) => root,
        Err(_) => {
            return Ok(QueuedManualImportOutcome::source_unavailable(
                import_id, payload,
            ));
        }
    };
    if payload.files.is_empty() {
        return Ok(QueuedManualImportOutcome {
            status: ImportStatus::Failed,
            result_json: manual_import_result_json(
                import_id,
                payload,
                ImportStatus::Failed,
                Some(ImportErrorCode::Unknown),
                Some("manual import requires at least one queued file mapping".to_string()),
                Vec::new(),
            ),
            files_imported_this_pass: 0,
            completed: Some(completed),
            title_id: Some(title_id.to_string()),
            expected_mapping_count: None,
            prior_import_proven: false,
            cleanup_retry: None,
        });
    }

    drop(preparation_permit);
    app.update_import_status_and_notify(import_id, ImportStatus::Processing, None)
        .await?;

    let run = run_manual_import_with_release_evidence(
        app,
        &actor,
        import_id,
        title_id,
        Some(&completed),
        &release_evidence,
        payload.files.clone(),
        Some(trusted_source_root),
    )
    .await?;
    let results = run.results;
    if let Some(error) = run.cleanup_retry {
        tracing::warn!(
            import_id,
            title_id,
            error = %error,
            "manual import source cleanup could not finish; the import waits for a retry"
        );
        let retry = ManualCleanupRetry {
            message: format!("Source cleanup could not finish: {error}"),
            file_results: results,
        };
        return Ok(QueuedManualImportOutcome {
            status: ImportStatus::Pending,
            result_json: retry.pending_result_json(import_id, payload, 1),
            files_imported_this_pass: 0,
            completed: None,
            title_id: Some(title_id.to_string()),
            expected_mapping_count: Some(payload.files.len()),
            prior_import_proven: false,
            cleanup_retry: Some(retry),
        });
    }
    let files_imported_this_pass = results.iter().filter(|result| result.success).count();
    // Verification compares imported files against what the import attempted;
    // skipped mappings (movie samples/extras) were never expected to land.
    let expected_mapping_count = Some(results.iter().filter(|result| !result.skipped).count());
    let (status, error_code, error_message) = manual_import_terminal_status_and_error(&results);
    if status == ImportStatus::Failed {
        tracing::warn!(
            import_id,
            title_id,
            error_code = error_code.map(ImportErrorCode::as_str),
            error = error_message.as_deref(),
            "manual import failed"
        );
    }

    if status == ImportStatus::Completed
        && let Err(error) = app
            .services
            .workflow
            .imports
            .delete_manual_import_selections_for_source(&source_identity)
            .await
    {
        tracing::warn!(
            error = %error,
            item_id = %source_identity.item_id,
            "failed to clean up terminal manual-import selections"
        );
    }

    let result_json = manual_import_result_json(
        import_id,
        payload,
        status,
        error_code,
        error_message,
        results,
    );

    Ok(QueuedManualImportOutcome {
        status,
        result_json,
        files_imported_this_pass,
        completed: Some(completed),
        title_id: Some(title_id.to_string()),
        expected_mapping_count,
        prior_import_proven: false,
        cleanup_retry: None,
    })
}

pub async fn execute_queued_manual_import(
    app: &AppUseCase,
    import_id: &str,
    payload: &ManualImportRequestPayload,
) -> AppResult<(ImportStatus, Option<String>)> {
    let outcome = execute_queued_manual_import_with_outcome(app, import_id, payload).await;
    let outcome = outcome?;
    Ok((outcome.status, outcome.result_json))
}

#[cfg(all(test, unit_test_group = "2"))]
mod manual_archive_workspace_tests {
    use super::*;

    fn selection(workspace_root: &Path, trusted_root: &Path) -> crate::ManualImportSelection {
        crate::ManualImportSelection {
            id: "selection-1".to_string(),
            actor_user_id: "user-1".to_string(),
            title_id: "title-1".to_string(),
            source_identity: ClientJobLocator::new(Some("client-1"), "weaver", "item-1"),
            canonical_download_id: None,
            release_evidence_json: None,
            trusted_source_root: path_to_stored_string(trusted_root),
            archive_workspace_root: Some(path_to_stored_string(workspace_root)),
            candidates: Vec::new(),
        }
    }

    #[test]
    fn reuses_archive_workspace_only_when_it_matches_the_trusted_root() {
        let workspace = tempfile::tempdir().expect("workspace tempdir");
        let canonical_workspace =
            std::fs::canonicalize(workspace.path()).expect("canonical workspace root");
        let selection = selection(&canonical_workspace, &canonical_workspace);

        assert_eq!(
            reusable_manual_archive_workspace(&selection),
            Some((
                canonical_workspace.clone(),
                path_to_stored_string(&canonical_workspace),
            ))
        );
    }

    #[test]
    fn refuses_archive_workspace_when_it_differs_from_the_trusted_root() {
        let workspace = tempfile::tempdir().expect("workspace tempdir");
        let trusted = tempfile::tempdir().expect("trusted tempdir");
        let selection = selection(workspace.path(), trusted.path());

        assert!(reusable_manual_archive_workspace(&selection).is_none());
    }

    #[test]
    fn an_unreadable_source_keeps_the_permission_code_and_other_failures_stay_io() {
        let unreachable = |cause| PathReading::Unreachable {
            observed_at: chrono::Utc::now(),
            cause,
        };
        let code = |reading| {
            let error = followed_manual_import_entry(reading).unwrap_err();
            manual_import_io_error(&error, "invented".to_string()).reason()
        };
        assert_eq!(
            code(unreachable(reason::DISK_PERMISSION_DENIED)),
            Some(crate::ImportReason::PermissionDenied.code())
        );
        assert_eq!(
            code(unreachable(reason::DISK_TIMED_OUT)),
            Some(crate::ImportReason::IoFailed.code())
        );
        assert_eq!(
            code(PathReading::NotObserved),
            Some(crate::ImportReason::IoFailed.code())
        );
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod manual_preview_suggestion_tests {
    use super::*;

    fn episode_for_label(absolute_number: Option<&str>) -> scryer_domain::Episode {
        scryer_domain::Episode {
            layout: None,
            id: "episode-19".to_string(),
            title_id: "title-1".to_string(),
            collection_id: Some("season-1".to_string()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("19".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("provider label is not the import target".to_string()),
            title: Some("Episode Title".to_string()),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: absolute_number.map(str::to_string),
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        }
    }

    fn file_episode(stem: &str) -> Option<crate::ParsedEpisodeMetadata> {
        parse_release_metadata(stem).episode
    }

    #[test]
    fn manual_episode_label_names_the_absolute_number() {
        assert_eq!(
            manual_import_episode_label(&episode_for_label(Some("19"))),
            "S01E19 · Absolute 19 — Episode Title"
        );

        let mut decorated = episode_for_label(Some("19"));
        decorated.season_number = Some("Season 1".to_string());
        decorated.episode_number = Some("Episode 19".to_string());
        assert_eq!(
            manual_import_episode_label(&decorated),
            "S01E19 · Absolute 19 — Episode Title"
        );

        decorated.season_number = None;
        decorated.episode_number = None;
        assert_eq!(
            manual_import_episode_label(&decorated),
            "S??E?? · Absolute 19 — Episode Title"
        );
    }

    #[test]
    fn manual_absolute_match_label_names_the_matched_number_when_it_is_not_the_raw_one() {
        // Re:ZERO S01E51 carries raw absolute 53 but contiguous 51; a file
        // named `- 51` matched it on the contiguous scale.
        let mut episode = episode_for_label(Some("53"));
        episode.episode_number = Some("51".to_string());
        episode.contiguous_absolute_number = Some(51);
        assert_eq!(
            manual_import_absolute_match_label(&episode, 51),
            "S01E51 · Absolute 53 (file 51) — Episode Title"
        );
        assert_eq!(
            manual_import_absolute_match_label(&episode, 53),
            "S01E51 · Absolute 53 — Episode Title"
        );
        episode.title = None;
        assert_eq!(
            manual_import_absolute_match_label(&episode, 51),
            "S01E51 · Absolute 53 (file 51)"
        );
    }

    #[test]
    fn manual_episode_label_without_absolute_number_preserves_catalog_label() {
        assert_eq!(
            manual_import_episode_label(&episode_for_label(None)),
            "provider label is not the import target"
        );
    }

    fn suggestion(
        parsed_suggestion: Option<&str>,
        grabbed: &HashSet<String>,
        is_largest_video: bool,
        file_stem: &str,
    ) -> Option<String> {
        let episode = file_episode(file_stem);
        manual_episode_suggestion_for_grabbed_scope(
            parsed_suggestion.map(str::to_string),
            grabbed,
            manual_grabbed_episode_fallback_applies(is_largest_video, episode.as_ref()),
        )
    }

    #[test]
    fn largest_file_that_parses_to_a_different_episode_is_left_unselected() {
        let grabbed = HashSet::from(["episode-3".to_string()]);
        assert!(file_episode("Show.S01E04.720p.WEB-DL").is_some());

        assert_eq!(
            suggestion(Some("episode-4"), &grabbed, true, "Show.S01E04.720p.WEB-DL"),
            None,
            "a positive parse outside the grabbed scope must not be overridden"
        );
    }

    #[test]
    fn largest_file_without_an_episode_parse_starts_from_the_single_grabbed_episode() {
        let grabbed = HashSet::from(["episode-3".to_string()]);
        assert!(file_episode("4f8e2c7a91b6d3e0").is_none());

        assert_eq!(
            suggestion(None, &grabbed, true, "4f8e2c7a91b6d3e0").as_deref(),
            Some("episode-3")
        );
        assert_eq!(
            suggestion(None, &grabbed, false, "4f8e2c7a91b6d3e0"),
            None,
            "only the largest video inherits the grabbed episode"
        );
    }

    #[test]
    fn largest_file_with_an_unresolved_episode_parse_is_left_to_the_user() {
        // Parses to S01E99, which the catalog does not know (no parsed
        // suggestion), but the file still names an episode: do not guess.
        let grabbed = HashSet::from(["episode-3".to_string()]);
        assert!(file_episode("Show.S01E99.720p.WEB-DL").is_some());

        assert_eq!(
            suggestion(None, &grabbed, true, "Show.S01E99.720p.WEB-DL"),
            None
        );
    }

    #[test]
    fn parsed_suggestion_inside_the_grabbed_scope_always_stands() {
        let grabbed = HashSet::from(["episode-3".to_string(), "episode-4".to_string()]);

        assert_eq!(
            suggestion(
                Some("episode-4"),
                &grabbed,
                false,
                "Show.S01E04.720p.WEB-DL"
            )
            .as_deref(),
            Some("episode-4")
        );
        assert_eq!(
            suggestion(Some("episode-8"), &grabbed, true, "Show.S01E08.720p.WEB-DL"),
            None
        );
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod manual_import_recovery_tests {
    use super::*;

    fn completed_manual_import_record(client_type: &str, file_success: bool) -> ImportRecord {
        let id = "manual-import-1";
        let result = ManualImportExecutionResult {
            import_id: id.to_string(),
            client_type: client_type.to_string(),
            download_client_item_id: "download-1".to_string(),
            title_id: Some("title-1".to_string()),
            status: ImportStatus::Completed,
            error_code: None,
            error_message: None,
            reason_code: None,
            requires_reconciliation: false,
            retry_attempts: 0,
            next_retry_at: None,
            file_results: vec![ManualImportFileResult {
                file_path: "/downloads/episode.mkv".to_string(),
                episode_id: Some("episode-1".to_string()),
                episode_ids: vec!["episode-1".to_string()],
                series_movie_link_id: None,
                success: file_success,
                skipped: false,
                dest_path: file_success.then(|| "/library/episode.mkv".to_string()),
                error_code: None,
                error_message: None,
                declared_extent: None,
                source_fault: None,
                reason_code: None,
            }],
            disc_copy_end: None,
            completed_at: Utc::now(),
        };
        ImportRecord {
            id: id.to_string(),
            source_client_id: Some("client-1".to_string()),
            source_system: client_type.to_string(),
            source_ref: "download-1".to_string(),
            import_type: ImportType::ManualImport,
            status: ImportStatus::Completed,
            payload_json: "{}".to_string(),
            result_json: Some(serde_json::to_string(&result).expect("result JSON")),
            download_id: None,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            started_at: None,
            finished_at: None,
            created_at: "2026-08-17T00:00:00Z".to_string(),
            updated_at: "2026-08-17T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn completed_manual_import_recovery_uses_generic_client_identity() {
        for client_type in ["nzbget", "qbittorrent"] {
            let record = completed_manual_import_record(client_type, true);

            let recovery = completed_manual_import_recovery(&record)
                .expect("completed all-success record should recover");
            let identity = recovery.source_identity;

            assert_eq!(identity.client_id.as_deref(), Some("client-1"));
            assert_eq!(identity.client_type, client_type);
            assert_eq!(identity.item_id, "download-1");
        }
    }

    #[test]
    fn reconciliation_pending_manual_import_is_not_automatically_requeued() {
        let mut record = completed_manual_import_record("weaver", true);
        record.status = ImportStatus::Pending;
        let mut result = scryer_codec::json::from_str::<ManualImportExecutionResult>(
            record.result_json.as_deref().expect("result JSON"),
        )
        .expect("parse result JSON");
        result.status = ImportStatus::Pending;
        result.requires_reconciliation = true;
        result.error_message =
            Some("Manual reconciliation required: filesystem worker was terminated".to_string());
        record.result_json = Some(serde_json::to_string(&result).expect("result JSON"));

        assert!(manual_import_record_requires_reconciliation(&record));
    }

    /// The flag decides, never the sentence; the sentence is read only from
    /// a result written before the flag existed.
    #[test]
    fn reconciliation_is_read_from_its_flag_and_from_text_only_in_old_results() {
        let mut record = completed_manual_import_record("weaver", true);
        record.status = ImportStatus::Pending;
        let mut result = scryer_codec::json::from_str::<ManualImportExecutionResult>(
            record.result_json.as_deref().expect("result JSON"),
        )
        .expect("parse result JSON");
        result.status = ImportStatus::Pending;
        result.error_message =
            Some("Manual reconciliation required: filesystem worker was terminated".to_string());

        result.requires_reconciliation = false;
        record.result_json = Some(serde_json::to_string(&result).expect("result JSON"));
        assert!(!manual_import_record_requires_reconciliation(&record));

        result.requires_reconciliation = true;
        result.error_message = Some("a reworded sentence".to_string());
        record.result_json = Some(serde_json::to_string(&result).expect("result JSON"));
        assert!(manual_import_record_requires_reconciliation(&record));

        let mut old = serde_json::to_value(&result).expect("result value");
        old.as_object_mut()
            .expect("result object")
            .remove("requires_reconciliation");
        old["error_message"] =
            serde_json::json!("Manual reconciliation required: filesystem worker was terminated");
        record.result_json = Some(old.to_string());
        assert!(manual_import_record_requires_reconciliation(&record));
        old["error_message"] = serde_json::json!("Import evidence is temporarily unavailable");
        record.result_json = Some(old.to_string());
        assert!(!manual_import_record_requires_reconciliation(&record));
    }

    /// Every result the poller writes for a reconciliation sets the flag, so
    /// reading the flag alone keeps every current row's outcome.
    #[test]
    fn every_reconciliation_result_written_sets_the_flag() {
        let payload = ManualImportRequestPayload {
            requested_by_user_id: None,
            requested_by_limit: None,
            title_id: Some("title-1".to_string()),
            download_client_item_id: "download-1".to_string(),
            client_id: None,
            client_type: "weaver".to_string(),
            files: Vec::new(),
            selection_id: None,
            release_evidence: None,
            trusted_source_root: None,
            archive_workspace_root: None,
            requested_at: "2026-08-17T00:00:00Z".to_string(),
        };
        let json = manual_import_pending_result_json(
            "manual-import-1",
            &payload,
            "Manual reconciliation required: worker ended".to_string(),
            true,
            0,
            None,
            Vec::new(),
        )
        .expect("result JSON");
        let value = scryer_codec::json::from_str::<serde_json::Value>(&json).expect("JSON");
        assert_eq!(value["requires_reconciliation"], serde_json::json!(true));
    }

    /// A manual import whose source cleanup keeps failing is retried until the
    /// limit, then settled as failed with the retry-limit code, which the queue
    /// overlay carries as the attention code.
    #[test]
    fn manual_cleanup_retries_stop_at_the_retry_limit() {
        let payload = ManualImportRequestPayload {
            requested_by_user_id: None,
            requested_by_limit: None,
            title_id: Some("title-1".to_string()),
            download_client_item_id: "download-1".to_string(),
            client_id: None,
            client_type: "weaver".to_string(),
            files: Vec::new(),
            selection_id: None,
            release_evidence: None,
            trusted_source_root: None,
            archive_workspace_root: None,
            requested_at: "2026-08-17T00:00:00Z".to_string(),
        };
        let retry = ManualCleanupRetry {
            message: "Source cleanup could not finish: synthetic".to_string(),
            file_results: Vec::new(),
        };
        for attempt in 1..MANUAL_IMPORT_CLEANUP_RETRY_LIMIT {
            let (status, json) = retry.settle("manual-import-1", &payload, attempt);
            assert_eq!(status, ImportStatus::Pending, "attempt {attempt}");
            let result = scryer_codec::json::from_str::<ManualImportExecutionResult>(
                json.as_deref().expect("result JSON"),
            )
            .expect("parse result JSON");
            assert!(result.next_retry_at.is_some(), "attempt {attempt}");
            assert_eq!(result.reason_code, None, "attempt {attempt}");
        }

        let (status, json) = retry.settle(
            "manual-import-1",
            &payload,
            MANUAL_IMPORT_CLEANUP_RETRY_LIMIT,
        );
        assert_eq!(status, ImportStatus::Failed);
        let result = scryer_codec::json::from_str::<ManualImportExecutionResult>(
            json.as_deref().expect("result JSON"),
        )
        .expect("parse result JSON");
        assert_eq!(result.status, ImportStatus::Failed);
        assert_eq!(result.next_retry_at, None);
        assert_eq!(result.retry_attempts, MANUAL_IMPORT_CLEANUP_RETRY_LIMIT);
        assert_eq!(
            result.reason_code.as_deref(),
            Some(crate::ImportReason::RetryLimitReached.code())
        );

        let mut record = completed_manual_import_record("weaver", true);
        record.result_json = json;
        let overlay = crate::import_record_result_overlay(&record);
        assert_eq!(
            overlay.reason_code.as_deref(),
            Some(crate::ImportReason::RetryLimitReached.code())
        );
    }

    #[test]
    fn completed_manual_import_recovery_rejects_partial_failed_or_malformed_records() {
        let failed = completed_manual_import_record("nzbget", false);
        assert!(completed_manual_import_recovery(&failed).is_none());

        let mut empty = completed_manual_import_record("nzbget", true);
        let mut result = scryer_codec::json::from_str::<ManualImportExecutionResult>(
            empty.result_json.as_deref().expect("result JSON"),
        )
        .expect("parse result JSON");
        result.file_results.clear();
        empty.result_json = Some(serde_json::to_string(&result).expect("result JSON"));
        assert!(completed_manual_import_recovery(&empty).is_none());

        let mut malformed = completed_manual_import_record("nzbget", true);
        malformed.result_json = Some("not JSON".to_string());
        assert!(completed_manual_import_recovery(&malformed).is_none());

        let mut stale = completed_manual_import_record("nzbget", true);
        stale.source_client_id = Some(" ".to_string());
        assert!(completed_manual_import_recovery(&stale).is_none());
    }

    #[test]
    fn completed_manual_import_recovery_only_requires_the_queued_mappings() {
        let record = completed_manual_import_record("nzbget", true);
        assert!(completed_manual_import_recovery(&record).is_some());
    }

    #[test]
    fn completed_manual_import_recovery_dates_the_record_by_finished_at_then_updated_at() {
        let mut record = completed_manual_import_record("nzbget", true);
        record.updated_at = "2026-08-17T10:05:00+00:00".to_string();
        record.finished_at = Some("2026-08-17T10:00:00Z".to_string());
        assert_eq!(
            completed_manual_import_recovery(&record)
                .expect("recoverable")
                .record_completed_at,
            "2026-08-17T10:00:00Z"
                .parse::<DateTime<Utc>>()
                .expect("finished_at")
        );

        record.finished_at = None;
        assert_eq!(
            completed_manual_import_recovery(&record)
                .expect("recoverable")
                .record_completed_at,
            "2026-08-17T10:05:00Z"
                .parse::<DateTime<Utc>>()
                .expect("updated_at")
        );

        // A record that cannot be dated cannot prove it predates the tracked
        // download's completion; it is not recoverable.
        record.finished_at = Some("not a time".to_string());
        record.updated_at = "also not a time".to_string();
        assert!(completed_manual_import_recovery(&record).is_none());
    }

    fn skipped_movie_extra(path: &str) -> ManualImportFileResult {
        ManualImportFileResult {
            file_path: path.to_string(),
            episode_id: None,
            episode_ids: Vec::new(),
            series_movie_link_id: None,
            success: false,
            skipped: true,
            dest_path: None,
            error_code: None,
            error_message: Some("skipped: not the primary movie file".to_string()),
            declared_extent: None,
            source_fault: None,
            reason_code: None,
        }
    }

    #[test]
    fn completed_manual_import_recovery_ignores_skipped_movie_extras() {
        let mut record = completed_manual_import_record("qbittorrent", true);
        let mut result = scryer_codec::json::from_str::<ManualImportExecutionResult>(
            record.result_json.as_deref().expect("result JSON"),
        )
        .expect("parse result JSON");
        result
            .file_results
            .push(skipped_movie_extra("/downloads/sample.mkv"));
        result
            .file_results
            .push(skipped_movie_extra("/downloads/featurette.mkv"));
        record.result_json = Some(serde_json::to_string(&result).expect("result JSON"));

        assert!(
            completed_manual_import_recovery(&record).is_some(),
            "skipped extras beside a successful primary must not block recovery"
        );

        // Skipped mappings alone prove nothing was imported.
        let mut only_skipped = completed_manual_import_record("qbittorrent", true);
        let mut result = scryer_codec::json::from_str::<ManualImportExecutionResult>(
            only_skipped.result_json.as_deref().expect("result JSON"),
        )
        .expect("parse result JSON");
        result.file_results = vec![skipped_movie_extra("/downloads/sample.mkv")];
        only_skipped.result_json = Some(serde_json::to_string(&result).expect("result JSON"));
        assert!(completed_manual_import_recovery(&only_skipped).is_none());
    }

    #[test]
    fn manual_import_file_result_json_without_skipped_field_deserializes_as_attempted() {
        let legacy = serde_json::json!({
            "file_path": "/downloads/episode.mkv",
            "success": true,
            "dest_path": "/library/episode.mkv",
            "error_code": null,
            "error_message": null
        });
        let result: ManualImportFileResult =
            serde_json::from_value(legacy).expect("legacy result JSON should deserialize");
        assert!(!result.skipped);
        assert!(result.success);
    }

    fn attempted(path: &str, success: bool, message: Option<&str>) -> ManualImportFileResult {
        ManualImportFileResult {
            file_path: path.to_string(),
            episode_id: None,
            episode_ids: Vec::new(),
            series_movie_link_id: None,
            success,
            skipped: false,
            dest_path: success.then(|| format!("/library/{path}")),
            error_code: (!success).then_some(ImportErrorCode::PolicyMismatch),
            error_message: message.map(str::to_string),
            declared_extent: None,
            source_fault: None,
            reason_code: None,
        }
    }

    #[test]
    fn manual_import_terminal_status_retains_success_and_pending_subtitle_warning() {
        let results = [attempted(
            "movie.mkv",
            true,
            Some(SCENE_SUBTITLE_PENDING_WARNING),
        )];
        let (status, code, message) = manual_import_terminal_status_and_error(&results);
        assert_eq!(status, ImportStatus::Completed);
        assert_eq!(code, Some(ImportErrorCode::SceneSubtitlePending));
        assert_eq!(message.as_deref(), Some(SCENE_SUBTITLE_PENDING_WARNING));
        let mut record = completed_manual_import_record("qbittorrent", true);
        let mut result: ManualImportExecutionResult =
            scryer_codec::json::from_str(record.result_json.as_deref().unwrap()).unwrap();
        result.file_results = results.to_vec();
        record.result_json = Some(serde_json::to_string(&result).unwrap());
        assert!(completed_manual_import_recovery(&record).is_none());
    }

    #[test]
    fn manual_import_terminal_status_completes_when_every_attempted_mapping_succeeded() {
        let (status, code, message) = manual_import_terminal_status_and_error(&[
            attempted("movie.mkv", true, None),
            skipped_movie_extra("sample.mkv"),
            skipped_movie_extra("featurette.mkv"),
        ]);
        assert_eq!(status, ImportStatus::Completed);
        assert_eq!(code, None);
        assert_eq!(message, None);
    }

    #[test]
    fn manual_import_terminal_status_fails_on_any_attempted_failure_and_on_nothing_imported() {
        let (status, code, message) = manual_import_terminal_status_and_error(&[
            attempted("movie.mkv", true, None),
            attempted("other.mkv", false, Some("no space left on device")),
            skipped_movie_extra("sample.mkv"),
        ]);
        assert_eq!(status, ImportStatus::Failed);
        assert_eq!(code, Some(ImportErrorCode::PolicyMismatch));
        assert_eq!(message.as_deref(), Some("no space left on device"));

        let (status, code, message) =
            manual_import_terminal_status_and_error(&[skipped_movie_extra("sample.mkv")]);
        assert_eq!(status, ImportStatus::Failed);
        assert_eq!(code, Some(ImportErrorCode::Unknown));
        assert_eq!(
            message.as_deref(),
            Some("manual import did not import any file")
        );

        let (status, ..) = manual_import_terminal_status_and_error(&[]);
        assert_eq!(status, ImportStatus::Failed);
    }

    /// The canonical movie import's result for a disc title: not landed,
    /// with its reason code and message.
    fn disc_movie_result(reason_code: &str, message: &str) -> ManualImportFileResult {
        let mapping = ManualImportFileMapping {
            file_path: "/downloads/Disc/BDMV/STREAM/00001.m2ts".to_string(),
            episode_id: None,
            episode_ids: Vec::new(),
            series_movie_link_id: None,
            disc_selection: None,
            profile_slot: None,
        };
        with_movie_import_reason(
            manual_import_file_result(
                &mapping,
                false,
                None,
                Some(ImportErrorCode::Unknown),
                Some(message.to_string()),
            ),
            Some(reason_code),
            None,
        )
    }

    /// A disc title a disc job copies keeps `IMPORT_DISC_REMUX_QUEUED` and no
    /// error code; the import is skipped, not failed, and the queue overlay
    /// names the code.
    #[test]
    fn a_queued_disc_copy_is_skipped_with_its_reason_code() {
        let queued = disc_movie_result(
            crate::error_reasons::disc::DiscImportReason::RemuxQueued.code(),
            "a disc job copies the title",
        );
        assert_eq!(
            queued.reason_code.as_deref(),
            Some(crate::error_reasons::disc::DiscImportReason::RemuxQueued.code())
        );
        assert_eq!(queued.error_code, None);

        let results = [queued, skipped_movie_extra("sample.mkv")];
        let (status, code, message) = manual_import_terminal_status_and_error(&results);
        assert_eq!(status, ImportStatus::Skipped);
        assert_eq!(code, None);
        assert_eq!(message.as_deref(), Some("a disc job copies the title"));

        let mut record = completed_manual_import_record("qbittorrent", true);
        let mut result: ManualImportExecutionResult =
            scryer_codec::json::from_str(record.result_json.as_deref().unwrap()).unwrap();
        result.status = status;
        result.file_results = results.to_vec();
        record.status = status;
        record.result_json = Some(serde_json::to_string(&result).unwrap());
        assert_eq!(
            crate::import_record_result_overlay(&record)
                .reason_code
                .as_deref(),
            Some(crate::error_reasons::disc::DiscImportReason::RemuxQueued.code())
        );
        assert!(completed_manual_import_recovery(&record).is_none());

        // The stored result names the wait on its file only; another pick of
        // the kept download is refused by it.
        let kept = serde_json::json!({ crate::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY: true }).to_string();
        assert_eq!(
            crate::disc_pick_refusal(
                record.status,
                Some(&kept),
                record.result_json.as_deref(),
                false,
            )
            .and_then(|refusal| refusal.validation_reason().map(str::to_string))
            .as_deref(),
            Some(crate::error_reasons::disc::DiscImportReason::OtherTitleQueued.code())
        );
    }

    /// A disc hold keeps its own code and still fails the import; a real
    /// failure beside a queued copy fails it too.
    #[test]
    fn a_disc_hold_fails_with_its_reason_code() {
        for code in [
            crate::error_reasons::disc::DiscImportReason::TitleUnclear.code(),
            crate::error_reasons::disc::DiscImportReason::RequestedTitleMissing.code(),
        ] {
            let held = disc_movie_result(code, "the disc is held");
            assert_eq!(held.reason_code.as_deref(), Some(code));
            assert_eq!(held.error_code, Some(ImportErrorCode::Unknown));
            let (status, error_code, message) = manual_import_terminal_status_and_error(&[held]);
            assert_eq!(status, ImportStatus::Failed, "{code}");
            assert_eq!(error_code, Some(ImportErrorCode::Unknown));
            assert_eq!(message.as_deref(), Some("the disc is held"));
        }

        let (status, _, message) = manual_import_terminal_status_and_error(&[
            disc_movie_result(
                crate::error_reasons::disc::DiscImportReason::RemuxQueued.code(),
                "a disc job copies the title",
            ),
            attempted("other.mkv", false, Some("no space left on device")),
        ]);
        assert_eq!(status, ImportStatus::Failed);
        assert_eq!(message.as_deref(), Some("no space left on device"));

        // A code this release does not know is not carried.
        let unknown = disc_movie_result("SOMETHING_ELSE", "held");
        assert_eq!(unknown.reason_code, None);
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod manual_movie_primary_selection_tests {
    use super::*;

    fn write_video(dir: &Path, name: &str, len: u64) -> ManualImportFileMapping {
        let path = dir.join(name);
        let file = std::fs::File::create(&path).expect("create video");
        file.set_len(len).expect("size video");
        ManualImportFileMapping {
            file_path: path_to_stored_string(&path),
            disc_selection: None,
            episode_id: None,
            episode_ids: Vec::new(),
            series_movie_link_id: None,
            profile_slot: None,
        }
    }

    const PAST_SAMPLE_THRESHOLD: u64 = 64 * 1024 * 1024;

    #[test]
    fn movie_primary_is_the_largest_non_sample_mapping() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = std::fs::canonicalize(dir.path()).expect("canonical root");
        // Deliberately not the largest: a movie sample can be big, and a
        // trailer bigger than the film is a data error, not the primary.
        let sample = write_video(
            &root,
            "Movie.2024.1080p-sample.mkv",
            PAST_SAMPLE_THRESHOLD + 2,
        );
        let movie = write_video(&root, "Movie.2024.1080p.mkv", PAST_SAMPLE_THRESHOLD + 1);
        let featurette = write_video(&root, "Making.Of.mkv", 1024);
        let files = vec![sample, movie, featurette];

        assert_eq!(
            select_manual_movie_primary_index(&files, &MediaFacet::Movie, &root),
            Some(1)
        );
    }

    #[test]
    fn movie_primary_prefers_earliest_mapping_on_size_ties_and_ignores_missing_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = std::fs::canonicalize(dir.path()).expect("canonical root");
        let missing = ManualImportFileMapping {
            disc_selection: None,
            file_path: path_to_stored_string(root.join("gone.mkv")),
            episode_id: None,
            episode_ids: Vec::new(),
            series_movie_link_id: None,
            profile_slot: None,
        };
        let first = write_video(&root, "Movie.2024.1080p.mkv", PAST_SAMPLE_THRESHOLD);
        let second = write_video(&root, "Movie.2024.1080p.PROPER.mkv", PAST_SAMPLE_THRESHOLD);
        let files = vec![missing, first, second];

        assert_eq!(
            select_manual_movie_primary_index(&files, &MediaFacet::Movie, &root),
            Some(1)
        );
    }

    #[test]
    fn movie_primary_is_none_when_every_mapping_is_named_as_a_sample() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = std::fs::canonicalize(dir.path()).expect("canonical root");
        let named_sample = write_video(&root, "Movie.2024.sample.mkv", PAST_SAMPLE_THRESHOLD);
        let shouting_sample = write_video(&root, "Movie.2024.SAMPLE.Trailer.mkv", 1024);
        let files = vec![named_sample, shouting_sample];

        assert_eq!(
            select_manual_movie_primary_index(&files, &MediaFacet::Movie, &root),
            None
        );
    }

    #[test]
    fn movie_primary_accepts_a_small_normally_named_movie() {
        // The automatic movie path never size-filters; a short film, old
        // cartoon, or low-bitrate SD file well under the 50 MB heuristic must
        // stay importable by hand.
        let dir = tempfile::tempdir().expect("tempdir");
        let root = std::fs::canonicalize(dir.path()).expect("canonical root");
        const { assert!(1024 * 1024 < SAMPLE_SIZE_THRESHOLD) };
        let small_movie = write_video(&root, "Short.Film.1998.480p.DVDRip.mkv", 1024 * 1024);
        assert_eq!(
            std::fs::metadata(&small_movie.file_path).unwrap().len(),
            1024 * 1024
        );
        assert!(!is_sample_file(Path::new(&small_movie.file_path)));
        assert!(!is_sample_named_file(Path::new(&small_movie.file_path)));

        assert_eq!(
            select_manual_movie_primary_index(
                std::slice::from_ref(&small_movie),
                &MediaFacet::Movie,
                &root
            ),
            Some(0)
        );

        // A sample-named file beside a bigger main file is still not the primary.
        let sample = write_video(&root, "Short.Film.1998.480p.DVDRip-sample.mkv", 2048);
        let files = vec![sample, small_movie];
        assert_eq!(
            select_manual_movie_primary_index(&files, &MediaFacet::Movie, &root),
            Some(1)
        );
    }

    #[test]
    fn movie_primary_only_considers_mappings_that_address_the_movie() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = std::fs::canonicalize(dir.path()).expect("canonical root");
        let mut episode_mapping = write_video(&root, "Movie.2024.1080p.mkv", PAST_SAMPLE_THRESHOLD);
        episode_mapping.episode_id = Some("episode-1".to_string());
        let files = vec![episode_mapping];

        assert_eq!(
            select_manual_movie_primary_index(&files, &MediaFacet::Movie, &root),
            None
        );
    }
}

#[cfg(all(test, unix, unit_test_group = "2"))]
mod manual_source_validation_tests {
    use super::*;

    #[test]
    fn manual_import_source_validation_accepts_symlink_with_path_and_target_under_root() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("downloads");
        std::fs::create_dir_all(&root).expect("create root");
        let target = root.join("movie.mkv");
        std::fs::write(&target, b"video").expect("write target");
        let link = root.join("linked.mkv");
        std::os::unix::fs::symlink(&target, &link).expect("create symlink");
        let trusted_root = std::fs::canonicalize(&root).expect("canonical root");

        validate_manual_import_source_under_trusted_root(&link, &trusted_root)
            .expect("symlink inside root should validate");
    }

    #[test]
    fn manual_import_source_validation_rejects_symlink_path_outside_root() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("downloads");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&root).expect("create root");
        std::fs::create_dir_all(&outside).expect("create outside");
        let target = root.join("movie.mkv");
        std::fs::write(&target, b"video").expect("write target");
        let link = outside.join("linked.mkv");
        std::os::unix::fs::symlink(&target, &link).expect("create symlink");
        let trusted_root = std::fs::canonicalize(&root).expect("canonical root");

        let error = validate_manual_import_source_under_trusted_root(&link, &trusted_root)
            .expect_err("symlink path outside root should be rejected");

        assert_eq!(
            error.validation_reason().and_then(crate::ImportReason::parse),
            Some(crate::ImportReason::ManualImportFilePathOutsideTrustedSourceRoot)
        );
    }

    /// A mount-style download client leaves a link in its completed folder
    /// that points into a separate mount. The link sits under the root, so it
    /// is accepted, and it answers with the link's own location rather than
    /// the target, so the link is what reaches the importer.
    #[test]
    fn manual_import_source_validation_accepts_link_under_root_to_file_outside_root() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("downloads");
        let mount = dir.path().join("mount");
        std::fs::create_dir_all(&root).expect("create root");
        std::fs::create_dir_all(&mount).expect("create mount");
        let target = mount.join("Quiet.Harbor.2031.1080p.WEB-DL.mkv");
        std::fs::write(&target, b"video").expect("write target");
        let link = root.join("Quiet.Harbor.2031.1080p.WEB-DL.mkv");
        std::os::unix::fs::symlink(&target, &link).expect("create symlink");
        let trusted_root = std::fs::canonicalize(&root).expect("canonical root");

        let (path, len) = canonical_manual_import_source_with_metadata(&link, &trusted_root)
            .expect("link under root to a file outside it should validate");

        assert_eq!(
            path,
            trusted_root.join("Quiet.Harbor.2031.1080p.WEB-DL.mkv")
        );
        assert_eq!(len, 5);
        // The returned location validates again, as it does when a stored
        // selection is executed.
        assert_eq!(
            canonical_manual_import_source_with_metadata(&path, &trusted_root)
                .expect("returned location revalidates")
                .0,
            path
        );
    }

    #[test]
    fn manual_import_source_validation_rejects_regular_file_outside_root() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("downloads");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&root).expect("create root");
        std::fs::create_dir_all(&outside).expect("create outside");
        let file = outside.join("Quiet.Harbor.2031.1080p.WEB-DL.mkv");
        std::fs::write(&file, b"video").expect("write file");
        let trusted_root = std::fs::canonicalize(&root).expect("canonical root");

        let error = validate_manual_import_source_under_trusted_root(&file, &trusted_root)
            .expect_err("regular file outside root should be rejected");

        assert_eq!(
            error.validation_reason().and_then(crate::ImportReason::parse),
            Some(crate::ImportReason::ManualImportFilePathOutsideTrustedSourceRoot)
        );
    }

    #[test]
    fn manual_import_source_validation_rejects_link_under_root_to_directory_outside_root() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("downloads");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&root).expect("create root");
        std::fs::create_dir_all(&outside).expect("create outside");
        let link = root.join("Quiet.Harbor.2031.1080p.WEB-DL.mkv");
        std::os::unix::fs::symlink(&outside, &link).expect("create symlink");
        let trusted_root = std::fs::canonicalize(&root).expect("canonical root");

        let error = validate_manual_import_source_under_trusted_root(&link, &trusted_root)
            .expect_err("link to a directory outside root should be rejected");

        assert_eq!(
            error.validation_reason().and_then(crate::ImportReason::parse),
            Some(crate::ImportReason::ManualImportFileOutsideTrustedSourceRoot)
        );
    }

    #[test]
    fn manual_import_source_validation_rejects_dangling_link() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("downloads");
        std::fs::create_dir_all(&root).expect("create root");
        let link = root.join("Quiet.Harbor.2031.1080p.WEB-DL.mkv");
        std::os::unix::fs::symlink(dir.path().join("missing.mkv"), &link).expect("create symlink");
        let trusted_root = std::fs::canonicalize(&root).expect("canonical root");

        let error = validate_manual_import_source_under_trusted_root(&link, &trusted_root)
            .expect_err("dangling link should be rejected");

        assert_eq!(
            error.validation_reason().and_then(crate::ImportReason::parse),
            Some(crate::ImportReason::FileNotFound)
        );
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod reason_code_tests {
    use super::*;
    #[test]
    fn manual_import_classification_uses_native_kind_and_reason_after_rewording() {
        for (kind, expected, reason) in [
            (
                std::io::ErrorKind::NotFound,
                ImportErrorCode::FileNotFound,
                crate::ImportReason::FileNotFound.code(),
            ),
            (
                std::io::ErrorKind::PermissionDenied,
                ImportErrorCode::PermissionDenied,
                crate::ImportReason::PermissionDenied.code(),
            ),
            (
                std::io::ErrorKind::StorageFull,
                ImportErrorCode::DiskFull,
                crate::ImportReason::DiskFull.code(),
            ),
        ] {
            let native = std::io::Error::new(kind, "translated filesystem diagnostic");
            assert_eq!(classify_manual_import_io_error(&native), expected);
            assert_eq!(
                classify_manual_import_error(&manual_import_io_error(
                    &native,
                    "translated context".into()
                )),
                expected
            );
            assert_eq!(
                classify_manual_import_error(&AppError::RepositoryFailed {
                    reason,
                    message: "rewritten provider text".into()
                }),
                expected
            );
        }
        assert_eq!(
            classify_manual_import_error(&AppError::Repository(
                "permission denied and disk full are only prose".into()
            )),
            ImportErrorCode::IoFailed
        );
    }
}
