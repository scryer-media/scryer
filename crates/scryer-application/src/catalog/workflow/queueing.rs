const RECENT_QUEUE_PRIORITY_WINDOW_DAYS: i64 = 14;
fn wanted_item_candidates_for_submission_scope(
    title_id: &str,
    scope: &SubmissionScope,
    episodes: &[Episode],
) -> Vec<(AcquisitionScopeState, Option<String>)> {
    match scope {
        SubmissionScope::Orphan => Vec::new(),
        SubmissionScope::Title => vec![(
            AcquisitionScopeState {
                id: String::new(),
                title_id: title_id.to_string(),
                title_name: None,
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: None,
                collection_id: None,
                series_movie_link_id: None,
                season_number: None,
                episode_number: None,
                media_type: "movie".to_string(),
                last_search_at: None,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: None,
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: String::new(),
                updated_at: String::new(),
            },
            None,
        )],
        SubmissionScope::Episode { episode_id } => {
            let candidate = episodes
                .iter()
                .find(|episode| episode.id == *episode_id)
                .map(|episode| {
                    (
                        wanted_item_candidate_for_episode(title_id, episode),
                        episode.collection_id.clone(),
                    )
                })
                .unwrap_or_else(|| {
                    (
                        wanted_item_candidate_for_episode_id(title_id, episode_id, None, None),
                        None,
                    )
                });
            vec![candidate]
        }
        SubmissionScope::EpisodeSet { episode_ids } => episode_ids
            .iter()
            .map(|episode_id| {
                episodes
                    .iter()
                    .find(|episode| episode.id == *episode_id)
                    .map(|episode| {
                        (
                            wanted_item_candidate_for_episode(title_id, episode),
                            episode.collection_id.clone(),
                        )
                    })
                    .unwrap_or_else(|| {
                        (
                            wanted_item_candidate_for_episode_id(title_id, episode_id, None, None),
                            None,
                        )
                    })
            })
            .collect(),
        SubmissionScope::Collection { collection_id } => episodes
            .iter()
            .filter(|episode| episode.collection_id.as_deref() == Some(collection_id.as_str()))
            .map(|episode| {
                (
                    wanted_item_candidate_for_episode(title_id, episode),
                    episode.collection_id.clone(),
                )
            })
            .collect(),
        SubmissionScope::SeriesMovie {
            series_movie_link_id,
        } => vec![(
            AcquisitionScopeState {
                id: String::new(),
                title_id: title_id.to_string(),
                title_name: None,
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: None,
                collection_id: None,
                series_movie_link_id: Some(series_movie_link_id.clone()),
                season_number: None,
                episode_number: None,
                media_type: "series_movie".to_string(),
                last_search_at: None,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: None,
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: String::new(),
                updated_at: String::new(),
            },
            None,
        )],
    }
}
fn wanted_item_candidate_for_episode(title_id: &str, episode: &Episode) -> AcquisitionScopeState {
    wanted_item_candidate_for_episode_id(
        title_id,
        &episode.id,
        episode.collection_id.clone(),
        episode.season_number.clone(),
    )
}
fn wanted_item_candidate_for_episode_id(
    title_id: &str,
    episode_id: &str,
    collection_id: Option<String>,
    season_number: Option<String>,
) -> AcquisitionScopeState {
    AcquisitionScopeState {
        landed_bar: None,
        id: String::new(),
        title_id: title_id.to_string(),
        title_name: None,
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: Some(episode_id.to_string()),
        collection_id,
        series_movie_link_id: None,
        season_number,
        episode_number: None,
        media_type: "episode".to_string(),
        last_search_at: None,
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: String::new(),
        updated_at: String::new(),
    }
}
fn submission_for_scope(title_id: &str, scope: &SubmissionScope) -> DownloadSubmission {
    DownloadSubmission {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        title_id: title_id.to_string(),
        // Scope matching only; this submission is never persisted.
        release_size_bytes: None,
        facet: String::new(),
        download_client_id: None,
        download_client_type: String::new(),
        download_client_item_id: String::new(),
        source_hint: None,
        source_provider_id: None,
        source_provider_name: None,
        source_kind: None,
        source_title: None,
        info_hash: None,
        request_signature: None,
        purpose: DownloadSubmissionPurpose::Standard,
        scope: scope.clone(),
        release_listing_json: None,
        profile_slot: scryer_domain::ProfileSlot::main(),
    }
}
async fn episode_ids_for_queue_scope(app: &AppUseCase, scope: &SubmissionScope) -> Vec<String> {
    match scope {
        SubmissionScope::Episode { episode_id } => vec![episode_id.clone()],
        SubmissionScope::EpisodeSet { episode_ids } => episode_ids.clone(),
        SubmissionScope::Collection { collection_id } => app
            .services
            .catalog
            .shows
            .list_episodes_for_collection(collection_id)
            .await
            .map_or_default(|episodes| episodes.into_iter().map(|episode| episode.id).collect()),
        SubmissionScope::Title | SubmissionScope::SeriesMovie { .. } | SubmissionScope::Orphan => {
            Vec::new()
        }
    }
}
/// The episodes `wanted_item_candidates_for_submission_scope` needs for
/// `scope`: none for a scope that is not episode based, the named episodes of
/// this title for an episode scope, and every episode of the title for a
/// collection.
async fn episodes_for_grab_scope(
    app: &AppUseCase,
    title_id: &str,
    scope: &SubmissionScope,
) -> AppResult<Vec<Episode>> {
    let shows = &app.services.catalog.shows;
    let named = match scope {
        SubmissionScope::Title | SubmissionScope::SeriesMovie { .. } | SubmissionScope::Orphan => {
            return Ok(Vec::new());
        }
        SubmissionScope::Collection { .. } => return shows.list_episodes_for_title(title_id).await,
        SubmissionScope::Episode { episode_id } => {
            shows
                .get_episodes_by_ids(std::slice::from_ref(episode_id))
                .await?
        }
        SubmissionScope::EpisodeSet { episode_ids } => {
            shows.get_episodes_by_ids(episode_ids).await?
        }
    };
    Ok(named
        .into_iter()
        .filter(|episode| episode.title_id == title_id)
        .collect())
}
fn validate_manual_queue_purpose(
    purpose: DownloadSubmissionPurpose,
    title: &Title,
    scope: &SubmissionScope,
) -> AppResult<()> {
    if !purpose.is_additional_file() {
        return Ok(());
    }

    match scope {
        SubmissionScope::Title if crate::facet_definition(&title.facet).title_files == crate::TitleFiles::OnePrimary => Ok(()),
        SubmissionScope::Title => Err(AppError::validation_refused(crate::error_reasons::catalog::ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES, "additional-file title queueing supports only movie titles")),
        SubmissionScope::Episode { .. } => Ok(()),
        SubmissionScope::EpisodeSet { .. } => Err(AppError::validation_refused(crate::error_reasons::catalog::ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES, "additional-file queueing supports only title and single-episode scopes")),
        SubmissionScope::Collection { .. } => Err(AppError::validation_refused(crate::error_reasons::catalog::ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET, "additional-file queueing does not support collection scopes yet")),
        SubmissionScope::SeriesMovie { .. } => Ok(()),
        SubmissionScope::Orphan => Err(AppError::validation_refused(crate::error_reasons::catalog::ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE, "additional-file queueing requires a title or episode scope")),
    }
}
/// `Warning` blocks like any other live state: the download is still in the
/// client and — unlike a failure — is never cleaned up on its own, so treating
/// it as absent would leave the operator with two grabs for one release.
/// Sonarr's `QueueSpecification` skips only `FailedPending` for the same reason.
pub(crate) fn queue_state_blocks_submission(state: DownloadQueueState) -> bool {
    matches!(
        state,
        DownloadQueueState::Queued
            | DownloadQueueState::Downloading
            | DownloadQueueState::Paused
            | DownloadQueueState::Verifying
            | DownloadQueueState::Repairing
            | DownloadQueueState::Extracting
            | DownloadQueueState::ImportPending
            | DownloadQueueState::Warning
    )
}
/// Blocking a warned grab without letting it be replaced would be a dead end:
/// nothing else removes it, so the operator needs the swap.
fn queue_state_is_replaceable(state: DownloadQueueState) -> bool {
    matches!(
        state,
        DownloadQueueState::Queued
            | DownloadQueueState::Downloading
            | DownloadQueueState::Paused
            | DownloadQueueState::Warning
    )
}
pub(crate) fn queue_item_matches_submission(
    item: &DownloadQueueItem,
    submission: &DownloadSubmission,
) -> bool {
    item.download_client_item_id == submission.download_client_item_id
        && submission
            .download_client_id
            .as_deref()
            .map(|client_id| client_id == item.client_id)
            .unwrap_or(true)
}
impl AppUseCase {
    pub(crate) fn is_recent_for_queue_priority(&self, baseline_date: Option<&str>) -> Option<bool> {
        baseline_date.map(|_| {
            release_is_recent_for_queue_priority(baseline_date, RECENT_QUEUE_PRIORITY_WINDOW_DAYS)
        })
    }
}
impl AppUseCase {
    pub async fn list_title_release_blocklist(
        &self,
        actor: &User,
        title_id: &str,
        limit: usize,
    ) -> AppResult<Vec<TitleReleaseBlocklistEntry>> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::catalog::TITLE_NOT_FOUND, format!("title {}", title_id)))?;
        self.require_privileged_library_access(actor, &title.library_id)
            .await?;
        let entries = self
            .services
            .workflow
            .blocklist_repo
            .list_for_title(title_id, limit.clamp(1, 1_000))
            .await?;
        let bad_file_ids: Vec<String> = entries
            .iter()
            .filter(|entry| entry.content.is_some())
            .map(|entry| entry.id.clone())
            .collect();
        let bad_file_paths = if bad_file_ids.is_empty() {
            HashMap::new()
        } else {
            self.services
                .workflow
                .blocklist_repo
                .bad_file_paths(&bad_file_ids)
                .await?
        };
        Ok(entries
            .into_iter()
            .map(|entry| TitleReleaseBlocklistEntry {
                file_name: bad_file_paths
                    .get(&entry.id)
                    .map(|path| crate::stored_paths::stored_file_name(path)),
                id: entry.id,
                release_name: entry.release_name,
                error_message: entry.reason,
                attempted_at: entry.created_at,
                marked_bad_file: entry.content.is_some(),
                content_size_bytes: entry.content.as_ref().map(|content| content.size_bytes),
            })
            .collect())
    }
}
impl AppUseCase {
    /// Clears one blocked release, re-allowing it for the title immediately.
    ///
    /// One delete is the whole operation: the schema keys a block on its
    /// release, so there is no second row naming the same one to sweep up.
    /// Clearing a bad-file entry also takes the bad-file mark off the title's
    /// files and records the unmark on the reports it confirmed.
    pub async fn clear_title_release_blocklist_entry(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<()> {
        let entry = self
            .services
            .workflow
            .blocklist_repo
            .get(id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::catalog::BLOCKLIST_ENTRY_NOT_FOUND, format!("blocklist entry {id}")))?;
        self.require_title_permission(
            actor,
            &entry.title_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        self.remove_blocklist_entry_and_unmark(
            actor,
            &entry,
            scryer_domain::MediaIssueUnmarkRoute::BlocklistClear,
        )
        .await
    }
}
impl AppUseCase {
    #[expect(
        clippy::too_many_arguments,
        reason = "the signed assignment boundary carries identity, conflict policy, and explicit operator routing"
    )]
    pub async fn queue_indexer_search_assignment(
        &self,
        actor: &User,
        title_id: &str,
        candidate_token: &str,
        announced_size_bytes: Option<i64>,
        conflict_policy: SubmissionConflictPolicy,
        replacement: bool,
        purpose: DownloadSubmissionPurpose,
        mut routing: crate::IndexerGrabSelection,
    ) -> AppResult<QueueDownloadOutcome> {
        // A grab assigned to a title is gated like every other grab for that
        // title: `ManageTitles` on its library, checked below. Only the
        // title-less grab bypasses the libraries and needs system settings.
        routing.validate()?;
        if purpose.is_additional_file() && replacement {
            return Err(AppError::validation_refused(crate::error_reasons::catalog::ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA, "additional-file queueing cannot replace existing media"));
        }
        let verified = self
            .verify_release_candidate_token_with_listing(actor, title_id, candidate_token)
            .await?;
        let release_listing_json = self.listing_json_at_grab(verified.listing);
        let http_release = verified.http_release;
        let (queued_release, scope, profile_slot) =
            (verified.selection, verified.scope, verified.profile_slot);
        if announced_size_bytes.is_some_and(|size| queued_release.size_bytes != Some(size)) {
            return Err(AppError::validation_refused(crate::error_reasons::catalog::RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE, "release size does not match the signed candidate"));
        }
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::catalog::TITLE_NOT_FOUND, format!("title {title_id}")))?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let source_kind = queued_release
            .source_kind
            .ok_or_else(|| AppError::validation_refused(crate::error_reasons::catalog::RELEASE_NO_PROTOCOL, "release has no protocol"))?;
        let clients = self
            .services
            .integrations
            .download_client
            .indexer_grab_clients(&title, queued_release.indexer_id.as_deref(), source_kind)
            .await?;
        let selected = clients
            .iter()
            .find(|client| client.id == routing.client_id)
            .ok_or_else(|| {
                AppError::validation_refused(crate::error_reasons::catalog::DOWNLOAD_CLIENT_UNAVAILABLE, "selected download client is not eligible")
            })?;
        if routing.category.is_none() {
            routing.category = Some(match &selected.category {
                Some(category) => category.clone(),
                None => self.derive_download_category(&title.facet).await,
            });
        }
        if replacement {
            self.ensure_title_profile_slot_exists(&title, &profile_slot)
                .await?;
            self.blocklist_replaced_primary_release(&title, &scope, &profile_slot)
                .await;
        }
        let purpose = if replacement {
            DownloadSubmissionPurpose::ManualReplacement
        } else {
            purpose
        };
        let outcome = self
            .queue_manual_release_for_title_with_routing(
                actor,
                &title,
                queued_release.clone(),
                scope,
                conflict_policy,
                purpose,
                Some(routing),
                profile_slot,
                release_listing_json,
                http_release,
            )
            .await?;
        Ok(match outcome {
            QueueDownloadOutcome::Queued(mut queued) => {
                queued.queued_release = queued_release;
                QueueDownloadOutcome::Queued(queued)
            }
            other => other,
        })
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the manual queue inputs plus the grab-time listing snapshot"
    )]
    async fn queue_manual_release_for_title(
        &self,
        actor: &User,
        title: &Title,
        queued_release: QueuedReleaseSelection,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
        purpose: DownloadSubmissionPurpose,
        profile_slot: scryer_domain::ProfileSlot,
        release_listing_json: Option<String>,
        http_release: Option<scryer_plugin_sdk::PluginHttpRelease>,
    ) -> AppResult<QueueDownloadOutcome> {
        self.queue_manual_release_for_title_with_routing(
            actor,
            title,
            queued_release,
            scope,
            conflict_policy,
            purpose,
            None,
            profile_slot,
            release_listing_json,
            http_release,
        )
        .await
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "shared submission path retains the existing manual queue inputs plus optional operator routing"
    )]
    async fn queue_manual_release_for_title_with_routing(
        &self,
        actor: &User,
        title: &Title,
        queued_release: QueuedReleaseSelection,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
        purpose: DownloadSubmissionPurpose,
        routing: Option<crate::IndexerGrabSelection>,
        profile_slot: scryer_domain::ProfileSlot,
        release_listing_json: Option<String>,
        http_release: Option<scryer_plugin_sdk::PluginHttpRelease>,
    ) -> AppResult<QueueDownloadOutcome> {
        validate_manual_queue_purpose(purpose, title, &scope)?;
        self.ensure_title_profile_slot_exists(title, &profile_slot)
            .await?;
        let QueuedReleaseSelection {
            indexer_id,
            source_hint,
            source_kind,
            source_title,
            source_password,
            info_hash_hint,
            size_bytes,
            seeders,
        } = queued_release;
        let source_provider_name = if let Some(indexer_id) = indexer_id.as_deref() {
            self.services
                .integrations
                .indexer_configs
                .get_by_id(indexer_id)
                .await?
                .map(|config| config.name)
        } else {
            None
        };
        let source_hint_for_attempt = normalize_release_attempt_value(source_hint.as_deref());
        let source_title_for_attempt = normalize_release_attempt_value(source_title.as_deref());
        let request_signature = normalize_release_selection_signature(
            source_hint_for_attempt.as_deref(),
            source_title_for_attempt.as_deref(),
            source_kind,
        );
        let source_password = normalize_release_password(source_password.as_deref());
        let _ = self
            .services
            .workflow
            .release_attempts
            .record_release_attempt(
                Some(title.id.clone()),
                source_hint_for_attempt.clone(),
                source_title_for_attempt.clone(),
                ReleaseDownloadAttemptOutcome::Pending,
                None,
                source_password.clone(),
            )
            .await;

        let category = self.derive_download_category(&title.facet).await;
        let is_recent = self.is_recent_for_queue_priority(
            title
                .first_aired
                .as_deref()
                .or(title.digital_release_date.as_deref()),
        );
        let download_id = scryer_domain::download_identity::DownloadId::new();
        let job_result = self
            .submit_canonical_download(CanonicalDownloadSubmissionIntent {
                automatic: false,
                http_release,
                request: DownloadClientAddRequest {
                    http: None,
                    title: title.clone(),
                    search_facet: matches!(scope, SubmissionScope::SeriesMovie { .. })
                        .then_some(scryer_domain::MediaFacet::Movie),
                    purpose,
                    download_id: Some(download_id),
                    source_hint,
                    staged_nzb: None,
                    resolved_download_artifact: None,
                    source_kind,
                    source_title: source_title_for_attempt.clone(),
                    source_password: source_password.clone(),
                    category: routing
                        .as_ref()
                        .map(|value| value.category.clone())
                        .unwrap_or(Some(category)),
                    queue_priority: None,
                    download_directory: None,
                    release_title: None,
                    indexer_name: None,
                    indexer_id: indexer_id.clone(),
                    info_hash_hint: info_hash_hint.clone(),
                    seed_goal_ratio: None,
                    seed_goal_seconds: None,
                    seed_never_remove: false,
                    // Manual/interactive queueing carries a resolved source URL,
                    // not the indexer release object, so there is no `extra` map to
                    // read tracker minimums from on this path.
                    tracker_min_seed_ratio: None,
                    tracker_min_seed_time_minutes: None,
                    season_pack_seed_ratio: None,
                    season_pack_seed_time_minutes: None,
                    is_recent,
                    season_pack: matches!(
                        scope,
                        SubmissionScope::EpisodeSet { .. } | SubmissionScope::Collection { .. }
                    )
                    .then_some(true),
                    pinned_download_client_id: routing
                        .as_ref()
                        .map(|value| value.client_id.clone()),
                },
                scope: scope.clone(),
                conflict_policy,
                request_signature: request_signature.clone(),
                source_provider_name: source_provider_name.clone(),
                release_size_bytes: size_bytes,
                release_listing_json: release_listing_json.clone(),
                profile_slot: profile_slot.clone(),
            })
            .await;

        record_grab_submission_outcome(
            GrabTrigger::Manual,
            &title.facet,
            source_provider_name.as_deref(),
            &job_result,
        );

        let grab = match job_result {
            Ok(CanonicalDownloadSubmissionOutcome::Accepted(submission))
                if !submission.newly_submitted =>
            {
                return Ok(QueueDownloadOutcome::Queued(QueuedDownloadResult {
                    job_id: submission.grab.job_id,
                    queued_release: QueuedReleaseSelection {
                        indexer_id,
                        source_hint: source_hint_for_attempt,
                        source_kind,
                        source_title: source_title_for_attempt,
                        source_password,
                        info_hash_hint,
                        size_bytes,
                        seeders,
                    },
                    reused_existing: true,
                }));
            }
            Ok(CanonicalDownloadSubmissionOutcome::Deferred) => {
                return Err(AppError::validation_refused(
                    scryer_domain::download_reason::CLIENT_ITEM_MISSING,
                    "Automatic acquisition is deferred while a recent download is missing",
                ));
            }
            Ok(CanonicalDownloadSubmissionOutcome::Conflict(conflict)) => {
                return Ok(QueueDownloadOutcome::Conflict(conflict));
            }
            Ok(CanonicalDownloadSubmissionOutcome::HeldForOtherProfile) => {
                return Err(AppError::validation_refused(
                    crate::error_reasons::admission::HELD_FOR_OTHER_PROFILE,
                    "This release is already downloading for another quality profile of this title",
                ));
            }
            Ok(CanonicalDownloadSubmissionOutcome::Accepted(submitted)) => {
                let grab = submitted.grab.clone();
                self.record_indexer_grab(indexer_id.as_deref(), source_provider_name.as_deref());
                if source_title_for_attempt.is_none() {
                    // The persisted indexer release title is THE name the
                    // import parses at completion. Only the API/SDK
                    // `addTitle{sourceHint}` grab can omit it (candidate-token,
                    // best-release, RSS, pending, and auto-search grabs always
                    // carry one); the import then degrades to the client-
                    // reported release name, so leave a grab-time breadcrumb.
                    tracing::info!(
                        title_id = %title.id,
                        client_id = ?grab.client_id,
                        client_type = %grab.client_type,
                        download_client_item_id = %grab.job_id,
                        source_hint = ?source_hint_for_attempt
                            .as_deref()
                            .map(crate::url_redaction::RedactedUrl),
                        "queued download submission without a release title; import will parse the client-reported release name"
                    );
                }
                let submission_identity = ClientJobLocator::new(
                    grab.client_id.as_deref(),
                    &grab.client_type,
                    &grab.job_id,
                );
                let submission_actor = crate::domain_events::DomainEventActor::from(actor)
                    .into_download_submission_actor_snapshot();
                if let Err(error) = self
                    .services
                    .workflow
                    .download_submissions
                    .record_submission_actor_snapshot(&submission_identity, submission_actor)
                    .await
                {
                    tracing::warn!(
                        error = %error,
                        client_id = ?grab.client_id,
                        client_type = %grab.client_type,
                        download_client_item_id = %grab.job_id,
                        "download_submission_actor_snapshot_persistence_failed"
                    );
                }
                let _ = self
                    .services
                    .workflow
                    .release_attempts
                    .record_release_attempt(
                        Some(title.id.clone()),
                        source_hint_for_attempt.clone(),
                        source_title_for_attempt.clone(),
                        ReleaseDownloadAttemptOutcome::Success,
                        None,
                        source_password.clone(),
                    )
                    .await;
                tracing::debug!(
                    title_id = %title.id,
                    download_client_item_id = %grab.job_id,
                    stage = "release_attempt_recorded",
                    "grab queue stage"
                );
                grab
            }
            Err(error) => {
                if error.is_indexer_monthly_limit_refusal() {
                    // The indexer's monthly limit refused the grab before
                    // anything was sent. That is not a verdict on the release:
                    // no failed attempt, no blocklist entry, only the coded
                    // refusal for the caller.
                    return Err(error);
                }
                let source_gone = error.is_download_source_gone();
                let submit_unavailable = is_download_submit_unavailable_error(&error)
                    || error.is_download_submit_ambiguous()
                    || source_gone;
                let error_message = error.to_string();
                if source_gone {
                    tracing::info!(
                        release = ?source_title_for_attempt,
                        "operator download source gone; leaving it unblocked"
                    );
                }
                let _ = self
                    .services
                    .workflow
                    .release_attempts
                    .record_release_attempt(
                        Some(title.id.clone()),
                        source_hint_for_attempt.clone(),
                        source_title_for_attempt.clone(),
                        if submit_unavailable {
                            ReleaseDownloadAttemptOutcome::Pending
                        } else {
                            ReleaseDownloadAttemptOutcome::Failed
                        },
                        Some(error_message.clone()),
                        source_password,
                    )
                    .await;
                if !submit_unavailable && let Some(release_name) = source_title_for_attempt.clone()
                {
                    // The per-title blocklist entry is what search-time
                    // exclusion consults (and what the operator can remove);
                    // the Failed attempt above is the audit record.
                    let _ = self
                        .services
                        .workflow
                        .blocklist_repo
                        .block(&NewBlocklistEntry {
                            title_id: title.id.clone(),
                            release_name,
                            indexer_id: indexer_id.clone().unwrap_or_default(),
                            info_hash: info_hash_hint.clone(),
                            reason: Some(error_message.clone()),
                        })
                        .await;
                }
                return Err(error);
            }
        };

        let grabbed_episode_ids = episode_ids_for_queue_scope(self, &scope).await;
        // A grab without a release title still has a size, protocol, indexer
        // and client worth reporting; the empty title just parses to nothing.
        let release_facts = self
            .grabbed_release_facts(
                source_title_for_attempt.as_deref().unwrap_or_default(),
                None,
                size_bytes,
                source_kind,
                source_provider_name.clone(),
                grab.client_id.as_deref(),
            )
            .await
            .with_scoring(crate::quality::grab_scoring::from_listing(
                release_listing_json.as_deref(),
            ));
        if !purpose.is_additional_file() {
            let grabbed_at = Utc::now().to_rfc3339();
            let grabbed_release = serde_json::json!({
                "title": source_title_for_attempt,
                "score": release_facts.scoring.as_ref().map(|scoring| scoring.candidate_score),
                "grabbed_at": grabbed_at,
                "download_id": grab.download_id.unwrap_or(download_id),
                "source": "manual",
                "source_provider": source_provider_name,
                "release_listing_json": release_listing_json,
            })
            .to_string();
            let episodes = episodes_for_grab_scope(self, &title.id, &scope).await?;
            let candidates =
                wanted_item_candidates_for_submission_scope(&title.id, &scope, &episodes)
                    .into_iter()
                    .map(|(mut candidate, _)| {
                        candidate.id = Id::new().0;
                        candidate.profile_slot = profile_slot.clone();
                        candidate.created_at = grabbed_at.clone();
                        candidate.updated_at = grabbed_at.clone();
                        candidate
                    })
                    .collect::<Vec<_>>();
            self.services
                .workflow
                .acquisition_scope_states
                .ensure_acquisition_scopes_grabbed(&candidates, &grabbed_release)
                .await?;
        }
        tracing::debug!(
            title_id = %title.id,
            download_client_item_id = %grab.job_id,
            stage = "release_facts_resolved",
            "grab queue stage"
        );

        self.append_domain_event(new_title_domain_event(
            actor,
            title,
            DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                title: title_context_snapshot(title),
                source_title: source_title_for_attempt.clone(),
                source_hint: source_hint_for_attempt.clone(),
                source_provider: source_provider_name.clone(),
                download_id: Some(grab.job_id.clone()),
                episode_ids: grabbed_episode_ids,
                release_facts: Some(release_facts),
                profile_slot: profile_slot.clone(),
            }),
        ))
        .await?;
        tracing::debug!(
            title_id = %title.id,
            download_client_item_id = %grab.job_id,
            stage = "grab_event_appended",
            "grab queue stage"
        );

        Ok(QueueDownloadOutcome::Queued(QueuedDownloadResult {
            job_id: grab.job_id,
            queued_release: QueuedReleaseSelection {
                indexer_id,
                source_hint: source_hint_for_attempt,
                source_kind,
                source_title: source_title_for_attempt,
                source_password,
                info_hash_hint,
                size_bytes,
                seeders,
            },
            reused_existing: false,
        }))
    }
}
impl AppUseCase {
    pub async fn add_title_and_queue_download_with_outcome(
        &self,
        actor: &User,
        request: NewTitle,
        queued_release: QueuedReleaseSelection,
    ) -> AppResult<AddTitleAndQueueDownloadOutcome> {
        let library_id = scryer_domain::default_library_id_for_facet(&request.facet);
        self.add_title_and_queue_download_with_outcome_in_library(
            actor,
            request,
            library_id,
            queued_release,
        )
        .await
    }
}
impl AppUseCase {
    pub async fn add_title_and_queue_download_with_outcome_in_library(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
        queued_release: QueuedReleaseSelection,
    ) -> AppResult<AddTitleAndQueueDownloadOutcome> {
        self.add_title_and_queue_download_with_options_patch_outcome_in_library(
            actor,
            request,
            library_id,
            TitleOptionsPatch::default(),
            queued_release,
        )
        .await
    }

    pub async fn add_title_and_queue_download_with_options_patch_outcome_in_library(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
        options_patch: TitleOptionsPatch,
        queued_release: QueuedReleaseSelection,
    ) -> AppResult<AddTitleAndQueueDownloadOutcome> {
        let add_outcome = self
            .add_title_with_options_patch_outcome_in_library(
                actor,
                request,
                library_id,
                options_patch,
            )
            .await?;
        let title = add_outcome.title.clone();
        let queued = self
            .queue_manual_release_for_title(
                actor,
                &title,
                queued_release,
                SubmissionScope::Title,
                SubmissionConflictPolicy::Abort,
                DownloadSubmissionPurpose::OperatorQueued,
                scryer_domain::ProfileSlot::main(),
                // The caller hands over a resolved source, not an indexer listing.
                None,
                None,
            )
            .await?;
        let QueueDownloadOutcome::Queued(queued) = queued else {
            return Err(AppError::validation_refused(crate::error_reasons::catalog::DOWNLOAD_ALREADY_QUEUED_TITLE, "a download is already queued for this title"));
        };

        Ok(AddTitleAndQueueDownloadOutcome {
            title,
            metadata_hydration_state: add_outcome.metadata_hydration_state,
            reused_existing_title: add_outcome.reused_existing_title,
            download_job_id: queued.job_id,
            reused_queued_download: queued.reused_existing,
        })
    }
}
impl AppUseCase {
    pub async fn add_title_and_queue_download(
        &self,
        actor: &User,
        request: NewTitle,
        queued_release: QueuedReleaseSelection,
    ) -> AppResult<(Title, String)> {
        let outcome = self
            .add_title_and_queue_download_with_outcome(actor, request, queued_release)
            .await?;
        Ok((outcome.title, outcome.download_job_id))
    }
}
impl AppUseCase {
    pub async fn queue_existing_title_download(
        &self,
        actor: &User,
        title_id: &str,
        queued_release: QueuedReleaseSelection,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
    ) -> AppResult<QueueDownloadOutcome> {
        self.queue_existing_title_download_with_purpose(
            actor,
            title_id,
            queued_release,
            scope,
            conflict_policy,
            DownloadSubmissionPurpose::Standard,
        )
        .await
    }

    pub async fn queue_existing_title_download_with_purpose(
        &self,
        actor: &User,
        title_id: &str,
        queued_release: QueuedReleaseSelection,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
        purpose: DownloadSubmissionPurpose,
    ) -> AppResult<QueueDownloadOutcome> {
        self.queue_existing_title_download_with_listing(
            actor,
            title_id,
            queued_release,
            scope,
            conflict_policy,
            purpose,
            scryer_domain::ProfileSlot::main(),
            // The caller hands over a resolved source, not an indexer listing.
            None,
            None,
        )
        .await
    }

    /// The listing a token's ticket held, anchored at the grab instant: the
    /// facts are the offered ones, the capture time is when it was grabbed.
    fn listing_json_at_grab(&self, listing: Option<ReleaseListingSnapshot>) -> Option<String> {
        listing.map(|mut listing| {
            listing.captured_at = self.runtime.environment.now();
            if let Some(scoring) = listing.grab_scoring.as_mut() {
                scoring.decision_code = "manual_override".into();
            }
            listing.to_json_string()
        })
    }

    /// Queue a release for an existing title, persisting the listing snapshot
    /// captured by a caller that holds the indexer result.
    #[expect(
        clippy::too_many_arguments,
        reason = "the manual queue inputs plus the grab-time listing snapshot"
    )]
    async fn queue_existing_title_download_with_listing(
        &self,
        actor: &User,
        title_id: &str,
        queued_release: QueuedReleaseSelection,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
        purpose: DownloadSubmissionPurpose,
        profile_slot: scryer_domain::ProfileSlot,
        release_listing_json: Option<String>,
        http_release: Option<scryer_plugin_sdk::PluginHttpRelease>,
    ) -> AppResult<QueueDownloadOutcome> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::catalog::TITLE_NOT_FOUND, format!("title {}", title_id)))?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        self.queue_manual_release_for_title(
            actor,
            &title,
            queued_release,
            scope,
            conflict_policy,
            purpose,
            profile_slot,
            release_listing_json,
            http_release,
        )
        .await
    }
}
impl AppUseCase {
    /// Queue an operator-chosen replacement for a title/episode's existing primary
    /// file. On import the replacement always lands (it bypasses the required-audio
    /// gate and forces the upgrade, recycling the old primary, with a score boost),
    /// and the release that produced the current primary is blocklisted so it is not
    /// auto-re-downloaded over the manual pick.
    pub async fn queue_replacement_release(
        &self,
        actor: &User,
        title_id: &str,
        queued_release: QueuedReleaseSelection,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
    ) -> AppResult<QueueDownloadOutcome> {
        self.queue_replacement_release_with_listing(
            actor,
            title_id,
            queued_release,
            scope,
            conflict_policy,
            scryer_domain::ProfileSlot::main(),
            // The caller hands over a resolved source, not an indexer listing.
            None,
            None,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn queue_replacement_release_with_listing(
        &self,
        actor: &User,
        title_id: &str,
        queued_release: QueuedReleaseSelection,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
        profile_slot: scryer_domain::ProfileSlot,
        release_listing_json: Option<String>,
        http_release: Option<scryer_plugin_sdk::PluginHttpRelease>,
    ) -> AppResult<QueueDownloadOutcome> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::catalog::TITLE_NOT_FOUND, format!("title {}", title_id)))?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        self.ensure_title_profile_slot_exists(&title, &profile_slot)
            .await?;
        self.blocklist_replaced_primary_release(&title, &scope, &profile_slot)
            .await;
        self.queue_manual_release_for_title(
            actor,
            &title,
            queued_release,
            scope,
            conflict_policy,
            DownloadSubmissionPurpose::ManualReplacement,
            profile_slot,
            release_listing_json,
            http_release,
        )
        .await
    }

    /// Queue a replacement from a signed interactive-search candidate token (the
    /// release the operator chose from search results). Scope comes from the token.
    pub async fn queue_replacement_release_from_candidate_token(
        &self,
        actor: &User,
        title_id: &str,
        candidate_token: &str,
        conflict_policy: SubmissionConflictPolicy,
        announced_size_bytes: Option<i64>,
    ) -> AppResult<QueueDownloadOutcome> {
        let verified = self
            .verify_release_candidate_token_with_listing(actor, title_id, candidate_token)
            .await?;
        let release_listing_json = self.listing_json_at_grab(verified.listing);
        let http_release = verified.http_release;
        let (queued_release, signed_scope, profile_slot) =
            (verified.selection, verified.scope, verified.profile_slot);
        if let Some(announced_size_bytes) = announced_size_bytes
            && queued_release.size_bytes != Some(announced_size_bytes)
        {
            return Err(AppError::validation_refused(crate::error_reasons::catalog::RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE, "release size does not match the signed candidate"));
        }
        let outcome = self
            .queue_replacement_release_with_listing(
                actor,
                title_id,
                queued_release.clone(),
                signed_scope,
                conflict_policy,
                profile_slot,
                release_listing_json,
                http_release,
            )
            .await?;
        Ok(match outcome {
            QueueDownloadOutcome::Queued(mut queued) => {
                queued.queued_release = queued_release;
                QueueDownloadOutcome::Queued(queued)
            }
            QueueDownloadOutcome::Conflict(conflict) => QueueDownloadOutcome::Conflict(conflict),
        })
    }

    /// Blocklist the release(s) that produced the primary file(s) being replaced,
    /// so the auto-poller does not re-download them over a manual replacement.
    async fn blocklist_replaced_primary_release(
        &self,
        title: &Title,
        scope: &SubmissionScope,
        profile_slot: &scryer_domain::ProfileSlot,
    ) {
        let episode_ids = episode_ids_for_queue_scope(self, scope).await;
        let primary_files: Vec<crate::TitleMediaFile> = if episode_ids.is_empty() {
            self.services
                .library
                .media_files
                .list_media_files_for_title(&title.id)
                .await
                .unwrap_or_default()
                .into_iter()
                .filter(|file| file.role.is_primary() && file.profile_slot == *profile_slot)
                .collect()
        } else {
            self.services
                .library
                .media_files
                .list_live_media_files_for_episode_ids(&title.id, &episode_ids)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|scoped| scoped.media_file)
                .filter(|file| file.role.is_primary() && file.profile_slot == *profile_slot)
                .collect()
        };

        let mut seen = std::collections::HashSet::new();
        for file in primary_files {
            let Some(release_title) = file
                .grabbed_release_title
                .as_deref()
                .and_then(|value| normalize_release_attempt_value(Some(value)))
            else {
                continue;
            };
            if !seen.insert(release_title.to_ascii_lowercase()) {
                continue;
            }
            // The Failed release attempt is the audit record; the per-title
            // blocklist entry below is what search-time exclusion
            // (`is_release_blocklisted`) consults, so the old release is not
            // auto-re-grabbed over the manual replacement.
            let _ = self
                .services
                .workflow
                .release_attempts
                .record_release_attempt(
                    Some(title.id.clone()),
                    None,
                    Some(release_title.clone()),
                    ReleaseDownloadAttemptOutcome::Failed,
                    Some("manual_replacement".to_string()),
                    None,
                )
                .await;
            let _ = self
                .services
                .workflow
                .blocklist_repo
                // No indexer: the release name comes off a file on disk, whose
                // only recorded provenance is the indexer's display name. The
                // empty indexer blocks it everywhere, which is what a manual
                // replacement wants.
                .block(&crate::NewBlocklistEntry {
                    title_id: title.id.clone(),
                    release_name: release_title,
                    indexer_id: String::new(),
                    info_hash: None,
                    reason: Some("manual_replacement".to_string()),
                })
                .await;
        }
    }
}
impl AppUseCase {
    pub async fn queue_existing_title_download_from_candidate_token(
        &self,
        actor: &User,
        title_id: &str,
        candidate_token: &str,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
    ) -> AppResult<QueueDownloadOutcome> {
        self.queue_existing_title_download_from_candidate_token_with_purpose(
            actor,
            title_id,
            candidate_token,
            scope,
            conflict_policy,
            DownloadSubmissionPurpose::Standard,
            None,
        )
        .await
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the candidate token, caller scope, queue policy, purpose, and announced size are independently validated inputs"
    )]
    pub async fn queue_existing_title_download_from_candidate_token_with_purpose(
        &self,
        actor: &User,
        title_id: &str,
        candidate_token: &str,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
        purpose: DownloadSubmissionPurpose,
        announced_size_bytes: Option<i64>,
    ) -> AppResult<QueueDownloadOutcome> {
        let verified = self
            .verify_release_candidate_token_with_listing(actor, title_id, candidate_token)
            .await?;
        let release_listing_json = self.listing_json_at_grab(verified.listing);
        let http_release = verified.http_release;
        let (queued_release, signed_scope, profile_slot) =
            (verified.selection, verified.scope, verified.profile_slot);
        if let Some(announced_size_bytes) = announced_size_bytes
            && queued_release.size_bytes != Some(announced_size_bytes)
        {
            return Err(AppError::validation_refused(crate::error_reasons::catalog::RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE, "release size does not match the signed candidate"));
        }
        let outcome = self
            .queue_existing_title_download_with_listing(
                actor,
                title_id,
                queued_release.clone(),
                signed_scope,
                conflict_policy,
                purpose,
                profile_slot,
                release_listing_json,
                http_release,
            )
            .await?;
        let _ = scope;
        Ok(match outcome {
            QueueDownloadOutcome::Queued(mut queued) => {
                queued.queued_release = queued_release;
                QueueDownloadOutcome::Queued(queued)
            }
            QueueDownloadOutcome::Conflict(conflict) => QueueDownloadOutcome::Conflict(conflict),
        })
    }
}
impl AppUseCase {
    /// Ask the scorer to choose a release for this scope.
    ///
    /// Although an operator starts this action, the scorer—not the operator—
    /// selects the release, so its submission purpose remains `Standard` and
    /// import guard failures use the automatic convergence policy.
    pub async fn queue_best_release(
        &self,
        actor: &User,
        title_id: &str,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
    ) -> AppResult<QueueDownloadOutcome> {
        self.queue_best_release_in_slot(
            actor,
            title_id,
            scope,
            conflict_policy,
            &scryer_domain::ProfileSlot::main(),
        )
        .await
    }

    /// [`Self::queue_best_release`] for one of the title's quality profiles:
    /// the release is judged by that profile and grabbed under its key.
    pub(crate) async fn queue_best_release_in_slot(
        &self,
        actor: &User,
        title_id: &str,
        scope: SubmissionScope,
        conflict_policy: SubmissionConflictPolicy,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<QueueDownloadOutcome> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::catalog::TITLE_NOT_FOUND, format!("title {}", title_id)))?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        self.ensure_title_profile_slot_exists(&title, profile_slot)
            .await?;

        let (search_title, mut subject) = match &scope {
            SubmissionScope::Title | SubmissionScope::Orphan => (
                title.clone(),
                self.resolve_release_search_subject_for_title(&title)
                    .await?,
            ),
            SubmissionScope::Episode { episode_id } => {
                let episode = self
                    .services
                    .catalog
                    .shows
                    .get_episode_by_id(episode_id)
                    .await?
                    .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::catalog::EPISODE_NOT_FOUND, format!("episode {}", episode_id)))?;
                let season = episode.season_number.clone().ok_or_else(|| {
                    AppError::validation_refused(crate::error_reasons::catalog::EPISODE_MISSING_SEASON_NUMBER, "episode is missing season number")
                })?;
                let episode_number = episode.episode_number.clone().ok_or_else(|| {
                    AppError::validation_refused(crate::error_reasons::catalog::EPISODE_MISSING_EPISODE_NUMBER, "episode is missing episode number")
                })?;
                (
                    title.clone(),
                    self.resolve_release_search_subject_for_episode(
                        &title,
                        &season,
                        &episode_number,
                    )
                    .await?,
                )
            }
            SubmissionScope::EpisodeSet { .. } => {
                return Err(AppError::validation_refused(crate::error_reasons::catalog::BEST_RELEASE_SEARCH_UNSUPPORTED, "best-release search is not supported for multi-episode scopes"));
            }
            SubmissionScope::Collection { .. } => {
                return Err(AppError::validation_refused(crate::error_reasons::catalog::BEST_RELEASE_SEARCH_UNSUPPORTED, "best-release search is not supported for collection scopes"));
            }
            SubmissionScope::SeriesMovie {
                series_movie_link_id,
            } => {
                let link = self
                    .services
                    .catalog
                    .shows
                    .get_series_movie_link_by_id(series_movie_link_id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(crate::error_reasons::catalog::SERIES_MOVIE_LINK_NOT_FOUND, format!("series movie link {}", series_movie_link_id))
                    })?;
                self.resolve_release_search_subject_for_series_movie(&title, &link)
                    .await?
            }
        };

        subject.profile_slot = profile_slot.clone();

        let wanted = match &scope {
            SubmissionScope::Title => {
                self.resolve_or_create_wanted_state_row(
                    &profile_slot.scope_key(&format!("title:{}", title.id)),
                )
                .await?
            }
            SubmissionScope::Episode { episode_id } => {
                self.resolve_or_create_wanted_state_row(
                    &profile_slot.scope_key(&format!("episode:{episode_id}")),
                )
                .await?
            }
            SubmissionScope::SeriesMovie {
                series_movie_link_id,
            } => {
                self.resolve_or_create_wanted_state_row(
                    &profile_slot.scope_key(&format!("series_movie:{series_movie_link_id}")),
                )
                .await?
            }
            SubmissionScope::Orphan
            | SubmissionScope::EpisodeSet { .. }
            | SubmissionScope::Collection { .. } => None,
        };

        // One instant for the whole pass: candidates are scored against it and
        // whatever this call grabs or parks persists the listing captured at it.
        let now = self.runtime.environment.now();
        let results = self
            .search_and_evaluate_subject(
                &search_title,
                &subject,
                &actor.id,
                SearchMode::Auto,
                tokio_util::sync::CancellationToken::new(),
                now,
            )
            .await?;
        if let Some(candidate) = results
            .iter()
            .find(|candidate| candidate.auto_decision_code.as_deref() == Some("ambiguous_identity"))
            && let Some(wanted) = wanted.as_ref()
        {
            let candidate_score = candidate
                .quality_profile_decision
                .as_ref()
                .map_or_default(|decision| decision.preference_score);
            // The background lane records this verdict for every candidate it
            // walks; this lane does not, so record the one it parks so the
            // title's acquisition diagnostics explain the review row.
            crate::acquisition_workflow::record_release_decision(
                self,
                wanted,
                &title,
                candidate,
                crate::acquisition_release_search::ReleaseAutoDecisionCode::AmbiguousIdentity,
                None,
                &now,
            )
            .await;
            self.park_pending_release_for_review(
                wanted,
                &title,
                candidate,
                candidate_score,
                None,
                now,
            )
            .await;
        }
        let Some(best_index) = results
            .iter()
            .position(|candidate| candidate.auto_eligible == Some(true))
        else {
            return Err(AppError::NoAutoEligibleRelease {
                candidate_count: results.len(),
                reasons: summarize_auto_eligibility_reasons(&results),
            });
        };
        let best = results
            .into_iter()
            .nth(best_index)
            .expect("eligible release index came from results");
        let queue_scope = if matches!(
            &scope,
            SubmissionScope::Collection { .. } | SubmissionScope::SeriesMovie { .. }
        ) {
            scope
        } else if let Some(parsed) = best.parsed_release_metadata.as_ref() {
            let catalog_episodes = self
                .services
                .catalog
                .shows
                .list_episodes_for_title(&title.id)
                .await
                .unwrap_or_default();
            let catalog_collections = self
                .services
                .catalog
                .shows
                .list_collections_for_title(&title.id)
                .await
                .unwrap_or_default();
            let requested_episode = match &scope {
                SubmissionScope::Episode { episode_id } => catalog_episodes
                    .iter()
                    .find(|episode| episode.id == *episode_id),
                _ => None,
            };
            crate::acquisition_coverage::resolve_release_coverage(
                parsed,
                &catalog_episodes,
                &catalog_collections,
                requested_episode,
            )
            .submission_scope_or(&scope)
        } else {
            scope
        };

        let canonical_source = best.canonical_download_source();
        let release_listing_json = ReleaseListingSnapshot::json_for_candidate(&best, now);
        self.queue_existing_title_download_with_listing(
            actor,
            title_id,
            QueuedReleaseSelection {
                indexer_id: best.indexer_id.clone(),
                source_hint: canonical_source.as_ref().map(|(source, _)| source.clone()),
                source_kind: canonical_source
                    .as_ref()
                    .map(|(_, kind)| *kind)
                    .or(best.source_kind),
                source_title: Some(best.title.clone()),
                source_password: best.password_hint.clone(),
                info_hash_hint: best
                    .extra
                    .get("info_hash")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_string),
                size_bytes: best.size_bytes,
                seeders: crate::acquisition::seed_goals::seeders_from_extra(&best.extra),
            },
            queue_scope,
            conflict_policy,
            DownloadSubmissionPurpose::Standard,
            profile_slot.clone(),
            release_listing_json,
            best.http.clone(),
        )
        .await
    }
}
fn summarize_auto_eligibility_reasons(
    results: &[IndexerSearchResult],
) -> Vec<crate::AutoEligibilityReason> {
    let mut reasons = std::collections::BTreeMap::new();
    for candidate in results {
        let code = candidate
            .auto_decision_code
            .as_deref()
            .unwrap_or("unknown")
            .to_string();
        let summary = candidate
            .auto_decision_summary
            .as_deref()
            .unwrap_or("automatic eligibility was not evaluated")
            .to_string();
        // A quality veto is only actionable when the operator can see WHICH
        // rule fired ("required audio language" versus "resolution not in
        // profile"), so quality-blocked candidates group by their block codes
        // rather than collapsing into one anonymous bucket.
        let block_codes = if code == "quality_blocked" {
            candidate
                .quality_profile_decision
                .as_ref()
                .map_or_default(|decision| {
                    let mut codes = decision.block_codes.clone();
                    codes.sort();
                    codes.dedup();
                    codes
                })
        } else {
            Vec::new()
        };
        reasons
            .entry((code.clone(), block_codes.clone()))
            .and_modify(|reason: &mut crate::AutoEligibilityReason| reason.count += 1)
            .or_insert(crate::AutoEligibilityReason {
                code,
                summary,
                count: 1,
                block_codes,
            });
    }

    let mut reasons: Vec<_> = reasons.into_values().collect();
    reasons.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.code.cmp(&right.code))
    });
    reasons
}

fn normalize_release_attempt_value(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// Grab-time persistence of the indexer release title for the manual queue
#[cfg(test)]
mod auto_eligibility_reason_tests {
    use super::summarize_auto_eligibility_reasons;
    use crate::{IndexerSearchResult, QualityProfileDecision};

    fn rejected(code: &str, summary: &str, block_codes: &[&str]) -> IndexerSearchResult {
        IndexerSearchResult {
            http: None,
            indexer_id: None,
            source: "indexer-a".to_string(),
            title: "Silver.Horizon.2024.1080p.WEB-DL".to_string(),
            link: None,
            download_url: None,
            source_kind: None,
            size_bytes: None,
            published_at: None,
            thumbs_up: None,
            thumbs_down: None,
            indexer_languages: None,
            indexer_subtitles: None,
            indexer_grabs: None,
            password_hint: None,
            parsed_release_metadata: None,
            quality_profile_decision: Some(QualityProfileDecision {
                release_score: 0,
                scoring_log: Vec::new(),
                allowed: block_codes.is_empty(),
                block_codes: block_codes.iter().map(|code| code.to_string()).collect(),
                preference_score: 0,
                tier_index: None,
                size_fit_penalty: 0,
                revision_preference: 0,
                language: Default::default(),
                decision_pipeline: Default::default(),
                decided_by: None,
            }),
            extra: Default::default(),
            response_attributes: Default::default(),
            guid: None,
            info_url: None,
            provenance: None,
            candidate_token: None,
            queue_scope: None,
            coverage_scope: None,
            auto_eligible: Some(false),
            auto_decision_code: Some(code.to_string()),
            auto_decision_summary: Some(summary.to_string()),
            release_listing_json: None,
        }
    }

    /// The operator needs to see WHICH rule vetoed the releases, so
    /// quality-blocked candidates group by their sorted block codes instead of
    /// collapsing into one anonymous bucket; every other code stays a single
    /// entry with no block codes.
    #[test]
    fn quality_blocked_candidates_group_by_block_codes() {
        let quality = "quality profile blocked this release";
        let reasons = summarize_auto_eligibility_reasons(&[
            rejected(
                "quality_blocked",
                quality,
                &["managed_required_audio_missing"],
            ),
            rejected(
                "quality_blocked",
                quality,
                &["resolution_not_allowed", "managed_required_audio_missing"],
            ),
            rejected(
                "quality_blocked",
                quality,
                &["managed_required_audio_missing"],
            ),
            rejected(
                "title_mismatch",
                "release title does not match the target title",
                &[],
            ),
        ]);

        assert_eq!(
            reasons,
            vec![
                crate::AutoEligibilityReason {
                    code: "quality_blocked".to_string(),
                    summary: quality.to_string(),
                    count: 2,
                    block_codes: vec!["managed_required_audio_missing".to_string()],
                },
                crate::AutoEligibilityReason {
                    code: "quality_blocked".to_string(),
                    summary: quality.to_string(),
                    count: 1,
                    block_codes: vec![
                        "managed_required_audio_missing".to_string(),
                        "resolution_not_allowed".to_string(),
                    ],
                },
                crate::AutoEligibilityReason {
                    code: "title_mismatch".to_string(),
                    summary: "release title does not match the target title".to_string(),
                    count: 1,
                    block_codes: Vec::new(),
                },
            ]
        );
    }
}

/// path (`queue_manual_release_for_title`), which every interactive/API grab
/// funnels through. The best-release, RSS, pending-release, and auto-search
/// paths already assert their persisted `source_title` in `lib_tests`.
#[cfg(test)]
mod grab_time_release_title_tests {
    use crate::{
        AppResult, ClientJobLocator, DownloadSubmission, DownloadSubmissionRepository,
        QueuedReleaseSelection, SubmissionConflictPolicy, SubmissionScope,
    };
    use async_trait::async_trait;
    use scryer_domain::{MediaFacet, NewTitle};
    use std::sync::Arc;
    use tokio::sync::Mutex;

    #[derive(Default)]
    struct RecordingDownloadSubmissionRepo {
        rows: Arc<Mutex<Vec<DownloadSubmission>>>,
    }

    #[async_trait]
    impl DownloadSubmissionRepository for RecordingDownloadSubmissionRepo {
        async fn record_submission(&self, submission: DownloadSubmission) -> AppResult<()> {
            self.rows.lock().await.push(submission);
            Ok(())
        }

        async fn record_ambiguous_submission(
            &self,
            submission: DownloadSubmission,
        ) -> AppResult<()> {
            self.record_submission(submission).await
        }

        async fn record_submission_with_identity(
            &self,
            submission: DownloadSubmission,
            _: crate::DownloadSubmissionIdentity,
            _: Option<crate::PersistedSeedGoals>,
        ) -> AppResult<crate::CanonicalDownloadIdentityDisposition> {
            self.record_submission(submission).await?;
            Ok(crate::CanonicalDownloadIdentityDisposition::Requested)
        }

        async fn find_by_client_item_id(
            &self,
            identity: &ClientJobLocator,
        ) -> AppResult<Option<DownloadSubmission>> {
            Ok(self
                .rows
                .lock()
                .await
                .iter()
                .find(|row| ClientJobLocator::from_submission(row) == *identity)
                .cloned())
        }

        async fn list_for_client_items(
            &self,
            client_items: &[ClientJobLocator],
        ) -> AppResult<Vec<DownloadSubmission>> {
            Ok(self
                .rows
                .lock()
                .await
                .iter()
                .filter(|row| client_items.contains(&ClientJobLocator::from_submission(row)))
                .cloned()
                .collect())
        }

        async fn list_for_client_item_ids(
            &self,
            item_ids: &[String],
        ) -> AppResult<Vec<DownloadSubmission>> {
            Ok(self
                .rows
                .lock()
                .await
                .iter()
                .rev()
                .filter(|row| item_ids.contains(&row.download_client_item_id))
                .cloned()
                .collect())
        }

        async fn list_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadSubmission>> {
            Ok(self
                .rows
                .lock()
                .await
                .iter()
                .filter(|row| row.title_id == title_id)
                .cloned()
                .collect())
        }

        async fn find_by_title_and_request_signature(
            &self,
            title_id: &str,
            request_signature: &str,
            purpose: crate::DownloadSubmissionPurpose,
            scope: &SubmissionScope,
        ) -> AppResult<Option<DownloadSubmission>> {
            Ok(self
                .rows
                .lock()
                .await
                .iter()
                .find(|row| {
                    row.title_id == title_id
                        && row.request_signature.as_deref() == Some(request_signature)
                        && row.purpose == purpose
                        && &row.scope == scope
                })
                .cloned())
        }

        async fn delete_for_title(&self, title_id: &str) -> AppResult<()> {
            self.rows
                .lock()
                .await
                .retain(|row| row.title_id != title_id);
            Ok(())
        }

        async fn delete_by_client_item_id(&self, identity: &ClientJobLocator) -> AppResult<()> {
            self.rows
                .lock()
                .await
                .retain(|row| ClientJobLocator::from_submission(row) != *identity);
            Ok(())
        }

        async fn update_tracked_state(&self, _: &ClientJobLocator, _: &str) -> AppResult<()> {
            Ok(())
        }

        async fn get_tracked_state(&self, _: &ClientJobLocator) -> AppResult<Option<String>> {
            Ok(None)
        }
    }

    fn movie_request(name: &str) -> NewTitle {
        NewTitle {
            name: name.to_string(),
            facet: MediaFacet::Movie,
            monitored: true,
            tags: vec![],
            external_ids: vec![],
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn manual_queue_persists_the_indexer_release_title_on_the_submission_row() {
        let (base_app, user) = crate::lib_tests::bootstrap();
        let submissions = Arc::new(RecordingDownloadSubmissionRepo::default());
        let scope_states = crate::lib_tests::in_memory_acquisition_scope_states();
        let app = base_app.with_test_overrides(|services| {
            services
                .with_download_submissions(submissions.clone())
                .with_acquisition_scope_states(scope_states.clone())
        });
        let title = app
            .add_title(&user, movie_request("Paper Lantern"))
            .await
            .expect("create title");

        // The shape a candidate token / best-release selection arrives in.
        app.queue_existing_title_download(
            &user,
            &title.id,
            QueuedReleaseSelection {
                indexer_id: None,
                source_hint: Some("https://indexer.invalid/get/paper-lantern.nzb".to_string()),
                source_kind: None,
                source_title: Some("  Paper.Lantern.2012.1080p.WEB-DL-GRP  ".to_string()),
                source_password: None,
                info_hash_hint: None,
                size_bytes: Some(1_234_567),
                seeders: None,
            },
            SubmissionScope::Title,
            SubmissionConflictPolicy::Abort,
        )
        .await
        .expect("queue release");

        let rows = submissions.rows.lock().await.clone();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].title_id, title.id);
        assert_eq!(rows[0].scope, SubmissionScope::Title);
        assert_eq!(rows[0].release_size_bytes, Some(1_234_567));
        assert_eq!(
            rows[0].source_title.as_deref(),
            Some("Paper.Lantern.2012.1080p.WEB-DL-GRP"),
            "the indexer release title must be persisted (trimmed) at grab time"
        );
        let grabbed = scope_states
            .get_acquisition_scope_state_for_title(&title.id, None)
            .await
            .expect("read recorded grab")
            .expect("manual submission records its scope");
        assert_eq!(grabbed.status, crate::AcquisitionScopeStatus::Grabbed);
        let record: serde_json::Value = scryer_codec::json::from_str(
            grabbed.grabbed_release.as_deref().expect("recorded release"),
        ).expect("parse recorded release");
        assert_eq!(record["title"].as_str(), rows[0].source_title.as_deref());
        assert_eq!(record["download_id"].as_str(), Some(rows[0].download_id.to_string().as_str()));
    }

    #[tokio::test]
    async fn add_title_source_hint_only_grab_records_no_release_title() {
        // The API/SDK `addTitleAndQueueDownload{sourceHint}` path may omit the
        // release title; the row is still a non-orphan Scryer submission (the
        // import degrades only the parsed name, see ReleaseEvidence).
        let (base_app, user) = crate::lib_tests::bootstrap();
        let submissions = Arc::new(RecordingDownloadSubmissionRepo::default());
        let scope_states = crate::lib_tests::in_memory_acquisition_scope_states();
        let app = base_app.with_test_overrides(|services| {
            services
                .with_download_submissions(submissions.clone())
                .with_acquisition_scope_states(scope_states.clone())
        });

        let (title, _job_id) = app
            .add_title_and_queue_download(
                &user,
                movie_request("Harbor Lights"),
                QueuedReleaseSelection {
                    indexer_id: None,
                    source_hint: Some("https://indexer.invalid/get/harbor-lights.nzb".to_string()),
                    source_kind: None,
                    source_title: None,
                    source_password: None,
                    info_hash_hint: None,
                    size_bytes: None,
                    seeders: None,
                },
            )
            .await
            .expect("add title and queue");

        let rows = submissions.rows.lock().await.clone();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].title_id, title.id);
        assert_eq!(rows[0].scope, SubmissionScope::Title);
        assert_eq!(rows[0].source_title, None);
        assert!(crate::import_parameters::submission_has_scryer_origin(
            &rows[0]
        ));
        let grabbed = scope_states
            .get_acquisition_scope_state_for_title(&title.id, None)
            .await
            .expect("read recorded grab")
            .expect("source-only submission records its scope");
        assert_eq!(grabbed.status, crate::AcquisitionScopeStatus::Grabbed);
        let record: serde_json::Value = scryer_codec::json::from_str(
            grabbed.grabbed_release.as_deref().expect("recorded release"),
        ).expect("parse recorded release");
        assert!(record.get("title").expect("title field is recorded").is_null());
        assert_eq!(record["download_id"].as_str(), Some(rows[0].download_id.to_string().as_str()));
    }
}
