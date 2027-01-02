/// An automatic import left pending on a blocked download is not waiting on
/// anything: a retry moves the download out of the block first, and nothing
/// else picks it up again on its own. The row shows the block and its reason,
/// not a pending import, the same as the tracked projection does, whatever
/// status the block carries: a block restored after a restart reads as a
/// warning.
fn automatic_import_stopped_by_block(item: &DownloadQueueItem, record: &ImportRecord) -> bool {
    record.import_type != ImportType::ManualImport
        && record.status == ImportStatus::Pending
        && item.tracked_state == Some(TrackedDownloadState::ImportBlocked)
}

async fn enrich_queue_item_import_states(app: &AppUseCase, items: &mut [DownloadQueueItem]) {
    let import_sources = items
        .iter()
        .filter(|item| queue_item_import_state_eligible(item))
        .map(|item| {
            ClientJobLocator::new(
                Some(item.client_id.as_str()).filter(|value| !value.trim().is_empty()),
                &item.client_type,
                &item.download_client_item_id,
            )
        })
        .collect::<Vec<_>>();

    let delete_sources = items
        .iter()
        .map(|item| {
            (
                Some(item.client_id.clone()).filter(|value| !value.trim().is_empty()),
                item.client_type.clone(),
                item.download_client_item_id.clone(),
                is_history_download_state(&item.state),
            )
        })
        .collect::<Vec<_>>();

    let records = if import_sources.is_empty() {
        Vec::new()
    } else {
        match app
            .services
            .workflow
            .imports
            .list_imports_for_identities(&import_sources)
            .await
        {
            Ok(records) => records,
            Err(error) => {
                tracing::warn!(error = %error, "failed to batch-load import state for queue items");
                Vec::new()
            }
        }
    };
    let delete_commands = match app
        .services
        .workflow
        .download_queue_commands
        .list_latest_delete_commands_for_sources(&delete_sources, false)
        .await
    {
        Ok(commands) => commands,
        Err(error) => {
            tracing::warn!(
                error = %error,
                "failed to batch-load delete command state for queue items"
            );
            Vec::new()
        }
    };

    let mut manual_records = HashMap::new();
    let mut fallback_records = HashMap::new();
    let mut delete_records = HashMap::new();
    for record in records {
        let key = ClientJobLocator::new(
            record.source_client_id.as_deref(),
            &record.source_system,
            &record.source_ref,
        );
        if record.import_type == ImportType::ManualImport {
            manual_records.entry(key).or_insert(record);
        } else {
            fallback_records.entry(key).or_insert(record);
        }
    }
    for command in delete_commands {
        let key = (
            command.client_id.clone().unwrap_or_default(),
            command.client_type.clone(),
            command.download_client_item_id.clone(),
            command.is_history,
        );
        delete_records.entry(key).or_insert(command);
    }

    for item in items.iter_mut() {
        let import_key = ClientJobLocator::new(
            Some(item.client_id.as_str()).filter(|value| !value.trim().is_empty()),
            &item.client_type,
            &item.download_client_item_id,
        );
        let delete_key = (
            item.client_id.clone(),
            item.client_type.clone(),
            item.download_client_item_id.clone(),
            is_history_download_state(&item.state),
        );
        let legacy_delete_key = (
            String::new(),
            item.client_type.clone(),
            item.download_client_item_id.clone(),
            is_history_download_state(&item.state),
        );
        if queue_item_import_state_eligible(item) {
            if let Some(record) = manual_records.get(&import_key) {
                apply_import_record_to_queue_item(item, record);
            } else if let Some(record) = fallback_records.get(&import_key)
                && !automatic_import_stopped_by_block(item, record)
            {
                apply_import_record_to_queue_item(item, record);
            }
        }
        if let Some(command) = delete_records
            .get(&delete_key)
            .or_else(|| delete_records.get(&legacy_delete_key))
        {
            apply_delete_command_to_queue_item(item, command);
        }
    }
}
/// The files a pick of `selection` maps, with their targets.
fn manual_pick_files(
    selection: &crate::ManualImportSelection,
    mappings: Vec<crate::ManualImportCandidateMapping>,
) -> AppResult<Vec<crate::ManualImportFileMapping>> {
    let candidates = selection
        .candidates
        .iter()
        .map(|candidate| (candidate.id.as_str(), candidate))
        .collect::<HashMap<_, _>>();
    mappings
        .into_iter()
        .map(|mapping| {
            let candidate = candidates
                .get(mapping.candidate_id.as_str())
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::IntegrationReason::ManualImportCandidateUnavailable,
                        "manual import candidate is unavailable".to_string(),
                    )
                })?;
            Ok(crate::ManualImportFileMapping {
                file_path: candidate.canonical_path.clone(),
                episode_id: None,
                episode_ids: mapping.episode_ids,
                series_movie_link_id: mapping.series_movie_link_id,
                disc_selection: mapping.disc_selection,
                profile_slot: mapping.profile_slot,
            })
        })
        .collect()
}

impl AppUseCase {
    pub async fn queue_manual_import_selection(
        &self,
        actor: &User,
        selection_id: String,
        mappings: Vec<crate::ManualImportCandidateMapping>,
    ) -> AppResult<crate::QueuedManualImport> {
        let selection = self
            .services
            .workflow
            .imports
            .get_manual_import_selection(&selection_id, &actor.id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::IntegrationReason::ManualImportSelectionUnavailable,
                    "manual import selection is unavailable; reopen the import dialog".to_string(),
                )
            })?;
        // Validate AFTER loading the selection: whether a mapping needs an
        // explicit target depends on the title's facet (a movie has no
        // sub-target to name), and the facet is only knowable once the
        // selection identifies the title.
        let selection_title = self
            .services
            .catalog
            .titles
            .get_by_id(&selection.title_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::IntegrationReason::ManualImportSelectionTitleUnavailable,
                    "manual import selection title is unavailable".to_string(),
                )
            })?;
        crate::import_workflow::validate_manual_import_candidate_mapping_targets(
            &mappings,
            &selection_title.facet,
        )?;
        crate::import_workflow::validate_manual_import_candidate_mapping_scope(
            self,
            &selection.title_id,
            &mappings,
        )
        .await?;
        let source_identity = selection.source_identity.clone();
        let client_id = source_identity
            .client_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::IntegrationReason::DownloadUnavailable,
                    "download is no longer available for manual import".to_string(),
                )
            })?;
        let completed = crate::import_workflow::resolve_current_manual_import_source(
            self,
            actor,
            client_id,
            &source_identity.client_type,
            &source_identity.item_id,
            &selection.title_id,
        )
        .await
        .map_err(|_| {
            AppError::validation_refused(
                crate::IntegrationReason::DownloadUnavailable,
                "download is no longer available for manual import".to_string(),
            )
        })?;
        let release_evidence = match selection.release_evidence_json.as_deref() {
            Some(snapshot) => scryer_codec::json::from_str(snapshot).map_err(|error| {
                AppError::Repository(format!(
                    "manual import release-evidence snapshot is invalid: {error}"
                ))
            })?,
            None => {
                crate::import_workflow::resolve_release_evidence_for_completed_download(
                    self, &completed, None,
                )
                .await?
            }
        };
        if let Some(submission_title_id) = release_evidence.title_id()
            && submission_title_id != selection.title_id
        {
            return Err(AppError::validation_refused(crate::IntegrationReason::ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload, "manual import title does not match the Scryer submission that grabbed this download"
                    .to_string()));
        }
        let disk = crate::disk::Disk::process();
        let trusted_root = if selection.trusted_source_root.trim().is_empty() {
            disk.canonicalize(&completed.dest_dir).await
        } else {
            disk.canonicalize(crate::stored_paths::stored_path_to_path_buf(
                &selection.trusted_source_root,
            ))
            .await
        }
        .map_err(|_| {
            AppError::validation_refused(
                crate::IntegrationReason::ManualImportFilesUnavailable,
                "manual import files are no longer available".to_string(),
            )
        })?;
        let download_root = disk.canonicalize(&completed.dest_dir).await.ok();
        let download_source = download_root
            .as_deref()
            .map(|root| crate::import::source::ImportSource::for_hand_pick(&completed).at(root));
        let mapped_candidate_ids = mappings
            .iter()
            .map(|mapping| mapping.candidate_id.as_str())
            .collect::<std::collections::HashSet<_>>();
        let mapped_candidates = selection
            .candidates
            .iter()
            .filter(|candidate| mapped_candidate_ids.contains(candidate.id.as_str()))
            .collect::<Vec<_>>();
        drop(mapped_candidate_ids);
        // A pick that maps a file of a disc folder is a disc pick.
        let pick_is_disc = mapped_candidates.iter().any(|candidate| {
            let path = crate::stored_paths::stored_path_to_path_buf(&candidate.canonical_path);
            crate::import::disc_folder_pick::disc_folder_root(&path).is_some()
        });
        // A disc pick is copied by a transcode job: while the host turned
        // transcoding off it is refused before anything is queued or marked.
        if pick_is_disc {
            self.ensure_transcoding_allowed()?;
        }
        for candidate in mapped_candidates {
            let source = crate::stored_paths::stored_path_to_path_buf(&candidate.canonical_path);
            // A selection made before the client named the download's files
            // can hold another download's.
            if download_source.as_ref().is_some_and(|download| {
                source.starts_with(download.root()) && !download.owns(&source)
            }) {
                return Err(AppError::validation_refused(
                    crate::IntegrationReason::DownloadUnavailable,
                    "download is no longer available for manual import".to_string(),
                ));
            }
            let qualified = crate::import_workflow::qualify_manual_import_video_under_roots(
                &source,
                download_root.as_deref(),
                &trusted_root,
            )
            .await
            .map_err(|_| {
                AppError::validation_refused(
                    crate::IntegrationReason::DownloadUnavailable,
                    "download is no longer available for manual import".to_string(),
                )
            })?;
            if qualified.is_none() {
                return Err(AppError::validation_refused(
                    crate::IntegrationReason::DownloadUnavailable,
                    "download is no longer available for manual import".to_string(),
                ));
            }
        }

        // A disc import that placed its file, or waits for its copy, takes
        // no other pick: refused by its own code, never answered with the
        // import already queued. The queue's transaction decides it again.
        self.require_disc_pick_allowed(
            &source_identity,
            selection.canonical_download_id.as_ref(),
            pick_is_disc,
        )
        .await?;
        let active_manual_import = crate::import_workflow::find_active_manual_import_for_source(
            self,
            Some(client_id),
            &source_identity.client_type,
            &source_identity.item_id,
        )
        .await?;
        // Answered with the import already queued only when that one asks for
        // exactly this; one queued with other choices refuses it. The queue's
        // transaction decides it again.
        if let Some(existing) = active_manual_import.as_ref()
            && crate::import_workflow::manual_pick_is_queued(
                existing.status,
                Some(&existing.payload_json),
                existing.result_json.as_deref(),
                Some(&selection.title_id),
                &manual_pick_files(&selection, mappings.clone())?,
            )?
        {
            self.refresh_import_record_queue_snapshot(&existing.id)
                .await;
            return Ok(crate::QueuedManualImport {
                import_id: existing.id.clone(),
                source_identity,
            });
        }
        // Same gate the queue row's Manual Import button is drawn from, so the
        // UI rule and the server rule cannot drift. It is checked only when no
        // manual import is already in flight for this source: an in-flight one
        // is what makes the row read as importing, and re-queueing it (to
        // reconcile) has always been allowed.
        if active_manual_import.is_none() {
            self.require_manual_import_eligible_source(&source_identity)
                .await?;
        }

        let candidate_ids = mappings
            .iter()
            .map(|mapping| mapping.candidate_id.clone())
            .collect::<Vec<_>>();
        let selection = self
            .services
            .workflow
            .imports
            .consume_manual_import_selection(&selection_id, &actor.id, &candidate_ids)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::IntegrationReason::ManualImportSelectionChanged,
                    "manual import selection changed; reopen the import dialog".to_string(),
                )
            })?;
        let files = manual_pick_files(&selection, mappings)?;
        let source_identity = selection.source_identity.clone();
        let payload_json = scryer_codec::json::to_string(&crate::ManualImportRequestPayload {
            requested_by_user_id: Some(actor.id.clone()),
            requested_by_limit: crate::WorkOwner::of(actor).limit().cloned(),
            title_id: Some(selection.title_id.clone()),
            download_client_item_id: source_identity.item_id.clone(),
            client_id: source_identity.client_id.clone(),
            client_type: source_identity.client_type.clone(),
            files,
            requested_at: Utc::now().to_rfc3339(),
            selection_id: Some(selection.id),
            release_evidence: Some(release_evidence),
            trusted_source_root: Some(crate::stored_paths::path_to_stored_string(&trusted_root)),
            archive_workspace_root: selection.archive_workspace_root.clone(),
        })
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let import_id = self
            .services
            .workflow
            .imports
            .queue_import_request_with_identity_for_download(
                source_identity.clone(),
                ImportType::ManualImport.as_str().to_string(),
                payload_json,
                None,
                selection.canonical_download_id.as_ref(),
            )
            .await?;
        self.refresh_import_record_queue_snapshot(&import_id).await;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&selection.title_id)
            .await?;
        self.emit_import_requested_event(
            actor,
            title.as_ref(),
            source_identity.client_type.clone(),
            source_identity.item_id.clone(),
            scryer_domain::ImportRequestKind::Manual,
        )
        .await;
        Ok(crate::QueuedManualImport {
            import_id,
            source_identity,
        })
    }
}
impl AppUseCase {
    pub async fn trigger_manual_import(
        &self,
        actor: &User,
        completed: &CompletedDownload,
        override_title_id: Option<&str>,
    ) -> AppResult<scryer_domain::ImportResult> {
        self.trigger_manual_import_inner(actor, completed, override_title_id)
            .await
    }

    async fn trigger_manual_import_inner(
        &self,
        actor: &User,
        completed: &CompletedDownload,
        override_title_id: Option<&str>,
    ) -> AppResult<scryer_domain::ImportResult> {
        // If a title_id override is provided, inject it into the parameters
        let mut completed = completed.clone();
        if let Some(title_id) = override_title_id
            && !completed
                .parameters
                .iter()
                .any(|(k, _)| k == "*scryer_title_id")
        {
            completed
                .parameters
                .push(("*scryer_title_id".to_string(), title_id.to_string()));
        }
        self.require_completed_download_permission(
            actor,
            &completed,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;

        if let Some(title_id) = override_title_id {
            crate::import_workflow::import_completed_download_for_manual_review_with_title_override(
                self, actor, &completed, title_id, None,
            )
            .await
        } else {
            crate::import_workflow::import_completed_download_for_manual_review(
                self, actor, &completed,
            )
            .await
        }
    }
}
